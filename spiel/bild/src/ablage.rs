//! The shelf with the saves, and the one place that decides whether, where and as whose village anything is written.
//! Godot has no part in it, so every accident can be tried out, see the tests in ablage/proben.rs.
//!
//! Nothing is ever written over in place: first beside it, then renamed. Whoever comes onto the table waits in `TAUSCH` until the
//! one before him has moved, so that at every moment each village lies in some file. `raeume_auf` finishes what a crash left half done.
mod doerfer;
pub use doerfer::Dorf;
use regeln::Welt;
use std::collections::HashMap;
use std::fs;
use std::io::{self, ErrorKind, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

/// The running village.
pub const LAUFENDES: u32 = 0;
/// Where it goes when another one begins.
pub const VORIGES: u32 = 4;
/// Keep all numbered places available, including the old 5..100.
pub const GESTERN: u32 = u32::MAX - 1;
const WARTET: u32 = u32::MAX;
const TAUSCH: &str = "dorf-tausch.json";
/// Two states of one village no further apart than this are the same.
const EBEN: f64 = 60.;

/// Whose village is on the table.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Partie {
    /// The town behind the title.
    #[default]
    Schaustadt,
    /// The big town for measuring, up to the next real village.
    Messstadt,
    Eigene,
    /// One's own, but it lies on the shelf already. What still moves of it is only a picture behind the title.
    Abgelegt,
}
/// Why somebody asks whether to save.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Anlass {
    NeuerTag,
    ZumAnfang,
    Beenden,
    Messen,
    NeuesDorf,
    /// The village in this place is about to be fetched.
    Laden(u32),
    VonHand(u32),
}
/// All that counts for the decision.
#[derive(Clone, Copy, Debug)]
pub struct Tisch {
    pub partie: Partie,
    /// See `ausgestorben`.
    pub leer: bool,
    /// The rules broke off in the middle of a step, see `nebenan`. Half a step is no village to keep.
    pub zerbrochen: bool,
    /// It has been put away already, and behind the curtain another one is being fetched.
    pub unterwegs: bool,
}
impl Tisch {
    /// The place this village is written to now. None: there is nothing to save, or it must not be.
    pub fn wohin(self, warum: Anlass) -> Option<u32> {
        if self.partie != Partie::Eigene || self.leer || self.zerbrochen || self.unterwegs {
            return None;
        }
        Some(match warum {
            Anlass::VonHand(i) => i,
            // Somebody wants back to this morning: that must still lie there afterwards.
            Anlass::Laden(LAUFENDES) => VORIGES,
            _ => LAUFENDES,
        })
    }
}
/// The last one is dead or gone. Nobody keeps an empty village over a living one.
pub fn ausgestorben(w: &Welt) -> bool {
    w.zeit > 60. && w.einwohner() == 0
}

/// Why something could not be written.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fehler {
    Besetzt,
    Voll,
    Verboten,
    Anders,
}
impl Fehler {
    pub fn wort(self) -> &'static str {
        match self {
            Fehler::Besetzt => "Ein anderes Spiel benutzt gerade die Spielstände.",
            Fehler::Voll => "Die Platte ist voll.",
            Fehler::Verboten => "In den Ordner mit den Spielständen darf ich nichts schreiben.",
            Fehler::Anders => "Die Platte macht nicht mit.",
        }
    }
}
impl From<io::Error> for Fehler {
    fn from(e: io::Error) -> Self {
        match e.kind() {
            ErrorKind::StorageFull | ErrorKind::QuotaExceeded | ErrorKind::FileTooLarge => Fehler::Voll,
            ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem => Fehler::Verboten,
            _ => Fehler::Anders,
        }
    }
}

/// When a file was written and how long it is. A note only counts for the very file it was made for.
type Stempel = (u64, u64);
fn stempel(p: &Path) -> Option<Stempel> {
    let m = fs::metadata(p).ok()?;
    Some((m.modified().ok()?.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64), m.len()))
}
/// Older notes know only the calendar, not which version can actually read the village.
fn fassung() -> String {
    format!("1404/{}", Welt::STAND_FASSUNG)
}
/// What there is to know about a saved village without reading all of it.
#[derive(Clone, PartialEq, Debug)]
pub struct Kopf {
    pub name: String,
    pub rang: String,
    pub leute: usize,
    pub jahr: u32,
    /// Where the camera stood.
    pub blick: String,
    pub saat: u64,
    pub tag: u32,
    /// Villages from before there was one have 0.
    pub kennung: u64,
    pub zeit: f64,
    pub bauten: usize,
}
impl Kopf {
    pub fn von(w: &Welt, blick: &str) -> Self {
        let zeile = |s: &str| s.replace('\n', " ");
        Self {
            name: zeile(w.ortsname()),
            rang: crate::tafel::schluessel(w.rang.name()),
            leute: w.einwohner(),
            jahr: w.jahr() + 1,
            blick: zeile(blick),
            saat: w.saat,
            tag: w.tag(),
            kennung: w.kennung,
            zeit: w.zeit,
            // A camp counts like the few houses of older villages, so that `begonnen` means the same for both.
            bauten: w.bauten.len() + if w.gruendung.is_some() { crate::anfangsbauten() - 1 } else { 0 },
        }
    }
    fn zettel(&self, st: Stempel) -> String {
        let Self { name, rang, leute, jahr, blick, saat, tag, kennung, zeit, bauten } = self;
        format!("{name}\n{rang}\n{leute}\n{jahr}\n{blick}\n{saat}\n{tag}\n{kennung}\n{zeit}\n{bauten}\n{} {}\n{}\n", st.0, st.1, fassung())
    }
    /// None if the note is torn, from an older game, or made for another file.
    fn lies(zettel: &str, st: Stempel) -> Option<Self> {
        let z: Vec<&str> = zettel.lines().collect();
        let [name, rang, leute, jahr, blick, saat, tag, kennung, zeit, bauten, fuer, version] = z[..] else { return None };
        (version == fassung()).then_some(())?;
        (fuer == format!("{} {}", st.0, st.1)).then_some(())?;
        Some(Self {
            name: name.into(),
            rang: rang.into(),
            leute: leute.parse().ok()?,
            jahr: jahr.parse().ok()?,
            blick: blick.into(),
            saat: saat.parse().ok()?,
            tag: tag.parse().ok()?,
            kennung: kennung.parse().ok()?,
            zeit: zeit.parse().ok()?,
            bauten: bauten.parse().ok()?,
        })
    }
    fn dieselbe_partie(&self, k: &Kopf) -> bool {
        (self.saat, self.kennung) == (k.saat, k.kennung)
    }
    fn derselbe_stand(&self, k: &Kopf) -> bool {
        self.dieselbe_partie(k) && (self.zeit - k.zeit).abs() < EBEN && self.bauten == k.bauten
    }
    /// Somebody has built or slept there. Before that a village is not worth keeping.
    pub fn begonnen(&self) -> bool {
        self.tag > 0 || self.bauten > crate::anfangsbauten()
    }
}
/// What a click on a taken place would write over.
pub enum Fremd {
    Dorf(Kopf),
    Unlesbar,
}

#[derive(Clone)]
pub struct Ablage {
    ordner: PathBuf,
    /// The file stays locked for this game, even between two saves. The OS releases it on a crash.
    schloss: Arc<Mutex<Option<fs::File>>>,
    /// What each place holds, as long as its file stays the same. None: it cannot be read.
    gelesen: Arc<Mutex<HashMap<u32, (Stempel, Option<Kopf>)>>>,
    prueft: Arc<std::sync::atomic::AtomicBool>,
    /// So many more steps on the disk, then the current goes off.
    #[cfg(test)]
    strom: Arc<std::sync::atomic::AtomicI32>,
}
impl Ablage {
    pub fn neu(ordner: PathBuf) -> Self {
        Self {
            ordner,
            schloss: Arc::default(),
            gelesen: Arc::default(),
            prueft: Arc::default(),
            #[cfg(test)]
            strom: Arc::new(i32::MAX.into()),
        }
    }
    /// One writer for the entire shelf. Another game may still read it and try again later.
    fn schreibrecht(&self) -> Result<MutexGuard<'_, Option<fs::File>>, Fehler> {
        self.schreibrecht_mit(fs::File::try_lock)
    }
    fn schreibrecht_mit(&self, sperre: impl FnOnce(&fs::File) -> Result<(), fs::TryLockError>) -> Result<MutexGuard<'_, Option<fs::File>>, Fehler> {
        // A note or photograph from this game may be finishing. Only a different
        // process should make the player see "another game is using these saves".
        let schloss = self.schloss.lock().unwrap_or_else(|e| e.into_inner());
        self.sperre(schloss, sperre)
    }
    fn sperre<'a>(
        &self,
        mut schloss: MutexGuard<'a, Option<fs::File>>,
        sperre: impl FnOnce(&fs::File) -> Result<(), fs::TryLockError>,
    ) -> Result<MutexGuard<'a, Option<fs::File>>, Fehler> {
        if schloss.is_none() {
            let f = fs::File::options().write(true).create(true).truncate(false).open(self.ordner.join("dorf.lock"))?;
            // Some filesystems cannot lock at all. Only a competing writer should prevent saving there.
            if let Err(fs::TryLockError::WouldBlock) = sperre(&f) {
                return Err(Fehler::Besetzt);
            }
            *schloss = Some(f);
        }
        Ok(schloss)
    }
    pub fn pfad(&self, i: u32) -> PathBuf {
        match i {
            GESTERN => self.ordner.join("dorf-gestern.json"),
            WARTET => self.tausch(),
            _ => self.ordner.join(format!("dorf-{i}.json")),
        }
    }
    fn zettel(&self, i: u32) -> PathBuf {
        self.pfad(i).with_extension("kurz")
    }
    fn tausch(&self) -> PathBuf {
        self.ordner.join(TAUSCH)
    }
    pub fn gibt_es(&self, i: u32) -> bool {
        self.pfad(i).exists()
    }
    /// All places with something in them, in the order of the list.
    pub fn belegt(&self) -> Vec<u32> {
        let nummer = |n: &str| n.strip_prefix("dorf-")?.strip_suffix(".json")?.parse::<u32>().ok();
        let mut da: Vec<u32> = fs::read_dir(&self.ordner).into_iter().flatten().flatten().filter_map(|e| nummer(e.file_name().to_str()?)).filter(|&i| i < GESTERN).collect();
        da.sort_unstable();
        da
    }
    /// The same, the latest first.
    pub fn zuletzt_gespielt(&self) -> Vec<u32> {
        let mut da = self.belegt();
        // A crash can leave yesterday alone, or a pending exchange on a read-only shelf.
        da.extend([GESTERN, WARTET].into_iter().filter(|&i| self.gibt_es(i)));
        da.sort_by_cached_key(|&i| std::cmp::Reverse(self.zeit(i)));
        da
    }
    pub fn zeit(&self, i: u32) -> Option<SystemTime> {
        fs::metadata(self.pfad(i)).ok()?.modified().ok()
    }
    /// Changes with every file on the shelf.
    pub fn stempel(&self) -> u64 {
        crate::tafel::stempel(|h| {
            use std::hash::Hash;
            let gelesen = self.gemerkt();
            for i in self.belegt().into_iter().chain([GESTERN, WARTET]) {
                let st = stempel(&self.pfad(i));
                (i, st, gelesen.get(&i).filter(|g| Some(g.0) == st).map(|g| g.1.is_some())).hash(h);
            }
            self.prueft.load(std::sync::atomic::Ordering::Relaxed).hash(h);
        })
    }
    fn gemerkt(&self) -> MutexGuard<'_, HashMap<u32, (Stempel, Option<Kopf>)>> {
        self.gelesen.lock().unwrap_or_else(|e| e.into_inner())
    }
    /// Even a file that brings the rules to a halt is only one that cannot be read.
    pub fn lies(&self, i: u32) -> Result<Welt, String> {
        let st = stempel(&self.pfad(i));
        let zettel = fs::read_to_string(self.zettel(i)).unwrap_or_default();
        self.lies_mit_kopf(i, st, &zettel).map(|(welt, _)| welt)
    }
    /// Reading the village already gives us everything for the list. Never rebuild a whole land twice for a missing note.
    fn lies_mit_kopf(&self, i: u32, st: Option<Stempel>, zettel: &str) -> Result<(Welt, Kopf), String> {
        let w = fs::read_to_string(self.pfad(i)).map_err(|e| e.to_string()).and_then(|t| lies_text(&t));
        let w = w.inspect_err(|_| {
            if let Some(st) = st {
                self.gemerkt().insert(i, (st, None));
            }
        })?;
        let k = Kopf::von(&w, zettel.lines().nth(4).unwrap_or_default());
        if let Some(st) = st {
            // The writer may already have put another village here while this one was read.
            if Kopf::lies(zettel, st).as_ref() != Some(&k)
                // May be reading inside a transaction. Repairing a note can wait.
                && let Ok(recht) = self.schloss.try_lock()
                && let Ok(_recht) = self.sperre(recht, fs::File::try_lock)
                && stempel(&self.pfad(i)) == Some(st)
            {
                self.beschrifte(i, &k);
            }
            self.gemerkt().insert(i, (st, Some(k.clone())));
        }
        Ok((w, k))
    }
    /// From the note beside it. Without one that fits, the village itself is read, once.
    pub fn kopf(&self, i: u32) -> Option<Kopf> {
        let st = stempel(&self.pfad(i))?;
        if let Some(k) = self.kurzzettel(i) {
            return k;
        }
        let zettel = fs::read_to_string(self.zettel(i)).unwrap_or_default();
        self.lies_mit_kopf(i, Some(st), &zettel).ok().map(|(_, k)| k)
    }
    /// The note is a help, not a save: without it the village is read instead.
    fn beschrifte(&self, i: u32, k: &Kopf) {
        if let Some(st) = stempel(&self.pfad(i)) {
            let _ = self.schreibe(&self.zettel(i), k.zettel(st).as_bytes());
            self.gemerkt().insert(i, (st, Some(k.clone())));
        }
    }
    /// Another village, or a later day of this one, that a save by hand would write over.
    pub fn fremd(&self, i: u32, w: &Welt) -> Option<Fremd> {
        if !self.gibt_es(i) {
            return None;
        }
        let Some(k) = self.kopf(i) else { return Some(Fremd::Unlesbar) };
        (!k.dieselbe_partie(&Kopf::von(w, "")) || k.tag > w.tag()).then_some(Fremd::Dorf(k))
    }

    /// The only way a village gets onto the shelf. `schont`: this place is about to be fetched and must stay as it is.
    pub fn sichere(&self, i: u32, w: &Welt, blick: &str, schont: Option<u32>) -> Result<(), Fehler> {
        let _recht = self.schreibrecht()?;
        let k = Kopf::von(w, blick);
        if i == VORIGES && !self.lohnt(&k, None) {
            return Ok(());
        }
        let text = w.speichern();
        // Better the save of this morning than one nobody can open.
        if !Welt::stand_in_ordnung(&text) {
            return Err(Fehler::Anders);
        }
        if i == LAUFENDES {
            return self.an_den_tisch(text.as_bytes(), &k, Kommt::VomTisch, schont).map(|_| ());
        }
        // Preserve a displaced manual save even if it is the only copy of a village.
        // Leave the slot intact until the replacement itself is durable.
        if self.pfad(i).try_exists()? && (i == VORIGES || self.kopf(i).is_none_or(|alt| !alt.dieselbe_partie(&k) || alt.tag > k.tag)) {
            let hin = self.freier_platz()?;
            self.kopie(i, hin)?;
        }
        self.schreibe(&self.pfad(i), text.as_bytes())?;
        self.beschrifte(i, &k);
        Ok(())
    }
    /// The village from place `i` becomes the running one. That one goes where the village before lies, if it is worth it.
    pub fn hole_an_den_tisch(&self, i: u32, w: &Welt) -> Result<(), Fehler> {
        if i == LAUFENDES {
            return Ok(());
        }
        let _recht = self.schreibrecht()?;
        let k = Kopf::von(w, &self.kopf(i).map_or(String::new(), |k| k.blick));
        let text = fs::read(self.pfad(i))?;
        let vorher = stempel(&self.pfad(i));
        let belegt = self.an_den_tisch(&text, &k, Kommt::VomBrett(i), None)?;
        // It has moved. Where the other one has not taken its place already, an empty place is left.
        if i >= VORIGES && i != WARTET && belegt != Some(i) && stempel(&self.pfad(i)) == vorher {
            let _ = self.schritt(|| fs::remove_file(self.pfad(i)));
            let _ = self.schritt(|| fs::remove_file(self.zettel(i)));
        }
        Ok(())
    }
    /// A new village begins: the running one steps aside, if it is worth it.
    pub fn raeume_tisch(&self) -> Result<(), Fehler> {
        let _recht = self.schreibrecht()?;
        self.tausch_beenden()?;
        match self.kopf(LAUFENDES) {
            None if self.gibt_es(LAUFENDES) => self.unlesbares_beiseite(LAUFENDES),
            Some(k) if self.lohnt(&k, Some(LAUFENDES)) => self.schiebe(VORIGES, false),
            _ => Ok(()),
        }
    }
    /// After a crash in the middle of an exchange: whoever still waits gets his place.
    pub fn raeume_auf(&self) -> Result<(), Fehler> {
        let _recht = self.schreibrecht()?;
        self.tausch_beenden()
    }
    fn tausch_beenden(&self) -> Result<(), Fehler> {
        let text = match fs::read(self.tausch()) {
            Ok(t) => t,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e.into()),
        };
        let Some(w) = std::str::from_utf8(&text).ok().and_then(|t| lies_text(t).ok()) else {
            let hin = self.freier_platz()?;
            self.schritt(|| fs::rename(self.tausch(), self.pfad(hin)))?;
            self.ordner_sichern();
            return Ok(());
        };
        // The crash lost the request that told us which village was about to be fetched.
        // Only displace the previous one if an exact copy of it is waiting in TAUSCH.
        let schont = (self.gibt_es(VORIGES) && !fs::read(self.pfad(VORIGES)).is_ok_and(|da| da == text)).then_some(VORIGES);
        self.ruecke_nach(&Kopf::von(&w, ""), Kommt::VomBrett(if schont.is_none() { VORIGES } else { WARTET }), schont).map(|_| ()).map_err(|(f, _)| f)
    }

    fn an_den_tisch(&self, text: &[u8], k: &Kopf, kommt: Kommt, schont: Option<u32>) -> Result<Option<u32>, Fehler> {
        // Somebody may still be waiting there from the last time.
        self.tausch_beenden()?;
        self.schreibe(&self.tausch(), text)?;
        self.ruecke_nach(k, kommt, schont).map_err(|(f, bewegt)| {
            // Nothing has moved: the village still lies where it came from.
            if !bewegt {
                let _ = self.schritt(|| fs::remove_file(self.tausch()));
            }
            f
        })
    }
    /// Who waits in `TAUSCH` takes the first place, after whoever sits there has moved. Returns the place he moved to, or on failure whether he had moved already.
    fn ruecke_nach(&self, k: &Kopf, kommt: Kommt, schont: Option<u32>) -> Result<Option<u32>, (Fehler, bool)> {
        let vorher = self.kopf(LAUFENDES);
        let weicht = match &vorher {
            None if self.gibt_es(LAUFENDES) => Some(self.freier_platz().map_err(|f| (f, false))?),
            Some(alt) if self.weicht(alt, k, kommt) => Some(if schont == Some(VORIGES) { self.freier_platz().map_err(|f| (f, false))? } else { VORIGES }),
            _ => None,
        };
        if let Some(hin) = weicht {
            // During an exchange the fetched file may already be safe under TAUSCH.
            let geholt = kommt == Kommt::VomBrett(hin);
            self.schiebe(hin, geholt).map_err(|f| (f, false))?;
        } else if vorher.is_some_and(|alt| alt.dieselbe_partie(k)) && kommt == Kommt::VomTisch && schont != Some(GESTERN) {
            self.behalte_gestern(k).map_err(|f| (f, false))?;
        }
        self.schritt(|| fs::rename(self.tausch(), self.pfad(LAUFENDES))).map_err(|e| (e.into(), weicht.is_some()))?;
        self.ordner_sichern();
        self.beschrifte(LAUFENDES, k);
        Ok(weicht)
    }
    /// One extra name for the old file, no second write of the world on drives with hard links.
    fn kopie(&self, von: u32, nach: u32) -> Result<(), Fehler> {
        match self.schritt(|| fs::hard_link(self.pfad(von), self.pfad(nach))) {
            Err(e) if matches!(e.kind(), ErrorKind::Unsupported | ErrorKind::PermissionDenied) => self.schreibe(&self.pfad(nach), &fs::read(self.pfad(von))?)?,
            r => r?,
        }
        self.gemerkt().remove(&nach);
        let _ = self.schritt(|| fs::remove_file(self.zettel(nach)));
        if self.schritt(|| fs::hard_link(self.zettel(von), self.zettel(nach))).is_err()
            && let Some(k) = self.kopf(von)
        {
            self.beschrifte(nach, &k);
        }
        self.ordner_sichern();
        Ok(())
    }
    fn behalte_gestern(&self, k: &Kopf) -> Result<(), Fehler> {
        if self.pfad(GESTERN).try_exists()? {
            if self.kopf(GESTERN).is_some_and(|alt| alt.dieselbe_partie(k)) {
                self.schritt(|| fs::remove_file(self.pfad(GESTERN)))?;
            } else {
                self.verlege(GESTERN, self.freier_platz()?)?;
            }
        }
        self.kopie(LAUFENDES, GESTERN)
    }
    /// Whether the village in the first place has to be kept when `neu` comes: not if it only is an earlier day of the same one.
    fn weicht(&self, alt: &Kopf, neu: &Kopf, kommt: Kommt) -> bool {
        // A regular save of this village may take its place. Loading another day is different.
        if kommt == Kommt::VomTisch && alt.dieselbe_partie(neu) && alt.zeit <= neu.zeit + EBEN {
            return false;
        }
        // Keep even the first morning when it is the only file of a village.
        !alt.begonnen() || self.lohnt(alt, Some(LAUFENDES))
    }
    /// Begun, and not lying in another place as well.
    fn lohnt(&self, k: &Kopf, ausser: Option<u32>) -> bool {
        k.begonnen() && !(LAUFENDES..=VORIGES).any(|i| Some(i) != ausser && self.kopf(i).is_some_and(|da| da.derselbe_stand(k)))
    }
    /// From the first place to this one, with its note.
    fn schiebe(&self, nach: u32, geholt: bool) -> Result<(), Fehler> {
        if !geholt && self.pfad(nach).try_exists()? {
            self.verlege(nach, self.freier_platz()?)?;
        }
        self.verlege(LAUFENDES, nach)
    }
    fn unlesbares_beiseite(&self, i: u32) -> Result<(), Fehler> {
        if self.gibt_es(i) && self.kopf(i).is_none() { self.verlege(i, self.freier_platz()?) } else { Ok(()) }
    }
    fn verlege(&self, von: u32, nach: u32) -> Result<(), Fehler> {
        // An interrupted move may leave the destination without a note, never with the old one.
        if self.zettel(nach).try_exists()? {
            self.schritt(|| fs::remove_file(self.zettel(nach)))?;
        }
        self.schritt(|| fs::rename(self.pfad(von), self.pfad(nach)))?;
        // Two files can have identical timestamps and lengths, but different contents.
        self.gemerkt().retain(|&i, _| i != von && i != nach);
        let _ = self.schritt(|| fs::rename(self.zettel(von), self.zettel(nach)));
        self.ordner_sichern();
        Ok(())
    }
    fn freier_platz(&self) -> Result<u32, Fehler> {
        for i in VORIGES + 1..GESTERN {
            if !self.pfad(i).try_exists()? {
                return Ok(i);
            }
        }
        Err(Fehler::Voll)
    }
    /// Persist the name too where possible. The file is already synced and in place, so never abort an exchange over this.
    fn ordner_sichern(&self) {
        #[cfg(unix)]
        let _ = self.schritt(|| fs::File::open(&self.ordner)?.sync_all());
    }
    /// Beside it, onto the disk, and only then in place.
    fn schreibe(&self, ziel: &Path, inhalt: &[u8]) -> Result<(), Fehler> {
        schreibe_mit(ziel, inhalt.len(), |f| f.write_all(inhalt), |tu| self.schritt(tu))?;
        if ziel.extension().is_some_and(|e| e == "json") {
            self.ordner_sichern();
        }
        Ok(())
    }
    /// Every touch of the disk goes through here, so that a test can cut the current between any two.
    fn schritt(&self, tu: impl FnOnce() -> io::Result<()>) -> io::Result<()> {
        #[cfg(test)]
        if self.strom.fetch_sub(1, std::sync::atomic::Ordering::Relaxed) <= 0 {
            return Err(io::Error::other("kein Strom"));
        }
        tu()
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Kommt {
    VomTisch,
    VomBrett(u32),
}
fn lies_text(text: &str) -> Result<Welt, String> {
    catch_unwind(AssertUnwindSafe(|| Welt::laden(text))).unwrap_or_else(|_| Err("Spielstand unbrauchbar".into()))
}
fn schreibe_mit(
    ziel: &Path,
    laenge: usize,
    schreibe: impl Fn(&mut fs::File) -> io::Result<()>,
    schritt: impl Fn(&mut dyn FnMut() -> io::Result<()>) -> io::Result<()>,
) -> io::Result<()> {
    let mut neben = ziel.as_os_str().to_owned();
    neben.push(".neu");
    let neben = PathBuf::from(neben);
    let gut = schritt(&mut || {
        // A crash can leave the temporary name pointing to anything. Never truncate its target.
        match fs::remove_file(&neben) {
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(e),
            _ => {}
        }
        let mut f = fs::File::create_new(&neben)?;
        schreibe(&mut f)?;
        f.sync_all()?;
        if f.metadata()?.len() == laenge as u64 { Ok(()) } else { Err(ErrorKind::WriteZero.into()) }
    })
    .and_then(|_| schritt(&mut || fs::rename(&neben, ziel)));
    if gut.is_err() {
        let _ = schritt(&mut || fs::remove_file(&neben));
    }
    gut
}
/// For everything else that must not be torn, like the settings.
pub fn schreibe(ziel: &Path, inhalt: &[u8]) -> io::Result<()> {
    schreibe_mit(ziel, inhalt.len(), |f| f.write_all(inhalt), |tu| tu())
}

#[cfg(test)]
mod proben;
