//! What the game asks the shelf for, see `ablage`: saving, fetching, and what the player hears when it fails.
use crate::ablage::{Ablage, Anlass, Fehler, Partie, Tisch, ausgestorben};
use crate::*;

/// The shelf of this player. A trace that is played back in the finished game gets one of its own: it may change the day, and with that would save over real villages.
/// The tools bring a folder for the data anyway.
pub(crate) fn ablage() -> &'static Ablage {
    static HIER: std::sync::OnceLock<Ablage> = std::sync::OnceLock::new();
    HIER.get_or_init(|| {
        let werkzeug = cfg!(werkzeug) || std::env::var_os("AUENWACHT_LADEZEIT").is_some();
        let wo = if !werkzeug && nachgespielt(std::env::args()) { "user://nachgespielt" } else { "user://" };
        let ordner = std::path::PathBuf::from(ProjectSettings::singleton().globalize_path(wo).to_string());
        let _ = std::fs::create_dir_all(&ordner);
        Ablage::neu(ordner)
    })
}
/// Whether this start plays back what somebody else has recorded.
pub(crate) fn nachgespielt(args: impl IntoIterator<Item = String>) -> bool {
    args.into_iter().any(|a| matches!(a.as_str(), "--spur" | "--stand"))
}
/// "26.12.2026 14:03", as the clock on the wall had it.
pub(crate) fn wann(i: u32) -> String {
    let zeit = ablage().zeit(i).and_then(|z| z.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs() as i64);
    let d = Time::singleton().get_datetime_dict_from_unix_time(zeit + Time::singleton().get_time_zone_from_system().get("bias").map_or(0, |b| b.to::<i64>()) * 60);
    let k = |k: &str| d.get(k).map_or(0, |v| v.to::<i64>());
    format!("{}.{}.{}  {:02}:{:02}", k("day"), k("month"), k("year"), k("hour"), k("minute"))
}
/// Something was asked for, but the village could not be saved before.
pub(crate) struct Ungesichert {
    wunsch: Wunsch,
    pub grund: Fehler,
}
impl Spiel {
    pub(crate) fn tisch(&self) -> Tisch {
        // Behind the curtain the one before lies on the shelf already, and nobody has touched it since.
        let unterwegs = matches!(self.gleich, Some((Wunsch::Laden(_) | Wunsch::Neu(_) | Wunsch::Messen(_), _)));
        Tisch { partie: self.partie, leer: ausgestorben(&self.welt), zerbrochen: self.welt.zerbrochen(), unterwegs }
    }
    fn blickzettel(&self) -> String {
        self.teile.as_ref().map_or_else(|| self.merkzettel.clone(), |t| t.kamera.merkzettel())
    }
    /// The small photograph follows the village, wherever its saves move.
    fn dorfbild(&self) {
        if self.teile.is_none() || self.partie != Partie::Eigene {
            return;
        }
        let dorf = (self.welt.saat, self.welt.kennung);
        landschaft::linse::foto(Some(Box::new(move |daten, gross| {
            let (w, h) = (gross.x as usize, gross.y as usize);
            if w < 384 || h < 240 || daten.len() != w * h * 8 {
                return;
            }
            let daten = daten.to_vec();
            std::thread::spawn(move || {
                // Sample only the middle 16:10 rectangle. No Godot objects go to the writer.
                let (links, oben) = ((w - 384) / 2, (h - 240) / 2);
                // Linear half floats. Average four samples, roll off highlights and convert to display brightness.
                let licht = |n: u16| if n == 0 || n >= 0x7c00 { 0. } else { f32::from_bits(((n as u32) << 13) + (112 << 23)) };
                let mut rgb = Vec::with_capacity(192 * 120 * 3);
                for y in 0..120 {
                    for x in 0..192 {
                        let p = (oben + 2 * y) * w + links + 2 * x;
                        for c in 0..3 {
                            let l = [p, p + 1, p + w, p + w + 1]
                                .into_iter()
                                .map(|i| {
                                    let b = i * 8 + c * 2;
                                    licht(u16::from_ne_bytes([daten[b], daten[b + 1]]))
                                })
                                .sum::<f32>()
                                * 0.25;
                            rgb.push((255. * (l / (l + 0.9)).sqrt()) as u8);
                        }
                    }
                }
                ablage().lege_foto_ab(dorf, &rgb);
            });
        })));
    }
    /// Saves, if there is something to save. True: it lies on the shelf now.
    pub(crate) fn sichere(&mut self, warum: Anlass) -> Result<bool, Fehler> {
        self.vermessen(true);
        self.warte_auf_sicherung();
        let Some(i) = self.tisch().wohin(warum) else { return Ok(false) };
        let schont = if let Anlass::Laden(j) = warum { Some(j) } else { None };
        ablage().sichere(i, &self.welt, &self.blickzettel(), schont)?;
        self.dorfbild();
        Ok(true)
    }
    /// Before anything that takes the village off the table. False: it could not be saved, the player stays in it and is asked.
    pub(crate) fn verlasse(&mut self, warum: Anlass, wunsch: &Wunsch) -> bool {
        if self.verzichtet {
            return true;
        }
        match self.sichere(warum) {
            Ok(_) => true,
            Err(grund) => {
                self.frage_nach(wunsch, grund);
                false
            }
        }
    }
    pub(crate) fn frage_nach(&mut self, wunsch: &Wunsch, grund: Fehler) {
        if self.blatt == Some(Blatt::Titel) {
            self.tempo = -1.;
        }
        self.ungesichert = Some(Ungesichert { wunsch: wunsch.clone(), grund });
        (self.blatt, self.blatt_seit, self.verzichtet) = (Some(Blatt::Ungesichert), self.uhr, false);
        self.klick("fehler");
        self.auf_dem_tisch(|t| t.sofort());
    }
    /// The answer to that question: once more, or without saving. What was asked for then has its turn.
    pub(crate) fn beantwortet(&mut self, ohne: bool) -> Option<Wunsch> {
        let u = self.ungesichert.take()?;
        self.verzichtet = ohne;
        // The sheet goes. If it fails again it comes back.
        self.blatt = if self.tempo < 0. { Some(Blatt::Titel) } else { None };
        self.tempo = self.tempo.abs();
        self.blatt_seit = -9.;
        Some(u.wunsch)
    }
    /// Closing the window is no reason to lose an evening. True: the game may go.
    pub(crate) fn fenster_zu(&mut self) -> bool {
        // Behind a curtain the sheet waits until it lifts.
        let gut = self.verlasse(Anlass::Beenden, &Wunsch::Ende);
        // The game is gone before the photograph would come back.
        landschaft::linse::foto(None);
        godot_print!("Fenster zu, gesichert: {gut}");
        gut
    }
    /// `danach`: what is left to do once the village stands.
    pub(crate) fn beginne(&mut self, welt: Welt, partie: Partie, danach: impl FnOnce(&mut Self) + 'static) {
        self.welt.uebernimm(welt);
        self.neues_dorf(partie);
        self.blatt = None;
        self.tempo = 1.;
        self.ziehe_um(move |s| {
            if let Some(t) = &mut s.teile {
                t.kamera.fliege_ein();
            }
            if s.vogt {
                s.raten();
            }
            danach(s);
        });
    }
    /// Another village is on the table: nothing that was known about the last one holds.
    pub(crate) fn neues_dorf(&mut self, partie: Partie) {
        landschaft::linse::foto(None);
        (self.partie, self.verzichtet, self.ungesichert) = (partie, false, None);
        // Whatever the rank allows may be built from the first day on. The steward only advises.
        if partie == Partie::Eigene {
            self.welt.alles_baubar();
        }
        self.merkzettel.clear();
        self.weg.neu(&self.welt);
        self.pinsel.clear();
        (self.netz, self.netzbote, self.vermesser) = (Default::default(), None, None);
        self.nachtwort = None;
        (self.plaetze, self.plaetze_fuer) = (vec![], (None, 0));
        self.handmerk.set(None);
        self.eben = None;
        *self.auskunft.borrow_mut() = None;
        tafel::neues_dorf();
        platzsuche::neues_dorf();
    }
    /// The save of every new day is written beside the game, so that midnight does not jerk.
    pub(crate) fn sichere_nebenbei(&mut self) {
        let Some(i) = self.tisch().wohin(Anlass::NeuerTag) else { return };
        if self.schreibt.is_some() {
            // `wuensche` collects the writer once it has finished. Let `umblaettern` retry next frame.
            self.sicherung = self.welt.tag().wrapping_sub(1);
            return;
        }
        let (welt, blick, regal) = (self.welt.clone(), self.blickzettel(), ablage());
        self.schreibt = Some(std::thread::spawn(move || regal.sichere(i, &welt, &blick, None)));
    }
    /// Nobody touches the saves while one is being written.
    pub(crate) fn warte_auf_sicherung(&mut self) {
        if let Some(s) = self.schreibt.take() {
            match s.join().unwrap_or(Err(Fehler::Anders)) {
                Ok(()) => self.dorfbild(),
                Err(f) => self.rufe(&format!("Das Dorf ist nicht gesichert. {}", f.wort())),
            }
        }
    }
    pub(crate) fn laden(&mut self, i: u32) {
        self.warte_auf_sicherung();
        let p = profil::lade("Stand lesen");
        let gelesen = self.hole_stand(i);
        drop(p);
        let w = match gelesen {
            Ok(w) => w,
            Err(e) => {
                godot_warn!("dorf-{i}.json: {e}");
                self.doch_nicht();
                return self.rufe("Dieser Spielstand lässt sich nicht laden. Wähle einen anderen.");
            }
        };
        let blick = ablage().kopf(i).map_or(String::new(), |k| k.blick);
        // It takes its place at once and not when it stands: until then it would lie nowhere but in memory.
        if let Err(grund) = ablage().hole_an_den_tisch(i, &w)
            && !self.verzichtet
        {
            self.doch_nicht();
            return self.frage_nach(&Wunsch::Laden(i), grund);
        }
        let wieder = blick.clone();
        self.beginne(w, Partie::Eigene, move |s| {
            if let Some(t) = s.teile.as_mut().filter(|_| !wieder.is_empty()) {
                t.kamera.erinnere(&wieder);
                t.kamera.fliege_ein();
            }
        });
        self.merkzettel = blick;
    }
    /// The last picture has been drawn: nothing moves any more, and nothing sounds.
    pub(crate) fn mach_feierabend(&mut self) {
        self.feierabend = true;
        if self.verstummt.is_some() {
            return;
        }
        self.verstummt = Some(std::time::Instant::now());
        for art in ["AudioStreamPlayer", "AudioStreamPlayer3D"] {
            for mut k in self.base().find_children_ex("*").type_(art).owned(false).done().iter_shared() {
                k.call("stop", &[]);
            }
        }
    }
    /// Wendelin has the last word, if somebody is there to hear it.
    pub(crate) fn gute_nacht(&mut self, gesichert: bool) -> bool {
        let sanft = self.sanft && (self.spur.is_none() || Os::singleton().has_feature("movie"));
        let vogt = self.vogt;
        let Some(a) = self.auftritt.as_mut().filter(|_| sanft && vogt) else { return false };
        a.abschied(gesichert);
        true
    }
}

#[test]
fn eine_nachgespielte_spur_bekommt_ein_eigenes_brett() {
    let spielt = |a: &[&str]| nachgespielt(a.iter().map(|a| a.to_string()));
    assert!(spielt(&["auenwacht", "--", "--stand", "fremd.json", "--spur", "fremd.txt"]) && spielt(&["auenwacht", "--", "--spur", "x"]));
    assert!(!spielt(&["auenwacht"]) && !spielt(&["auenwacht", "--", "--auftritt-kurz"]));
}
