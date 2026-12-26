//! The saves on the disk: writing, reading, and the short note the list of saves shows.
use crate::*;

pub(crate) fn stand_pfad(i: u32) -> String {
    format!("user://dorf-{i}.json")
}
/// Where the running village goes when another one begins.
pub(crate) const VORIGES: u32 = 4;
pub(crate) fn gibt_es(i: u32) -> bool {
    FileAccess::file_exists(&stand_pfad(i))
}
pub(crate) fn lies_stand(i: u32) -> Option<Welt> {
    gibt_es(i).then(|| Welt::laden(&FileAccess::get_file_as_string(&stand_pfad(i)).to_string()).map_err(|e| godot_warn!("{e}")).ok()).flatten()
}
fn kurz_pfad(i: u32) -> String {
    format!("user://dorf-{i}.kurz")
}
/// What the list of saves shows, without reading the whole village.
pub(crate) struct Kurz {
    pub name: String,
    pub rang: String,
    pub leute: usize,
    pub jahr: u32,
    pub wann: String,
    /// Which valley. Two villages may bear the same name.
    pub saat: Option<u64>,
    pub tag: Option<u32>,
    pub kennung: u64,
}
impl Kurz {
    /// "Sommer, Jahr 2", as on the sundial.
    pub fn datum(&self) -> String {
        match self.tag {
            Some(t) => format!("{} {}, Jahr {}", texte::JAHRESZEIT[(t / 4 % 4) as usize], t % 4 + 1, self.jahr),
            None => format!("Jahr {}", self.jahr),
        }
    }
}
fn kurzfassung(w: &Welt, blick: &str) -> String {
    format!("{}\n{}\n{}\n{}\n{blick}\n{}", w.ortsname(), tafel::schluessel(w.rang.name()), w.einwohner(), w.jahr() + 1, w.saat) + &format!("\n{}\n{}", w.tag(), w.kennung)
}
pub(crate) fn kurz(i: u32) -> Option<Kurz> {
    if !gibt_es(i) {
        return None;
    }
    let zeit = FileAccess::get_modified_time(&stand_pfad(i));
    // A save from before the lists had notes gets its note now.
    if !FileAccess::file_exists(&kurz_pfad(i)) || FileAccess::get_modified_time(&kurz_pfad(i)) + 5 < zeit {
        let text = kurzfassung(&lies_stand(i)?, "");
        FileAccess::open(&kurz_pfad(i), file_access::ModeFlags::WRITE)?.store_string(&text);
    }
    let text = FileAccess::get_file_as_string(&kurz_pfad(i)).to_string();
    let mut z = text.lines();
    let d = Time::singleton().get_datetime_dict_from_unix_time(zeit as i64 + Time::singleton().get_time_zone_from_system().get("bias").map_or(0, |b| b.to::<i64>()) * 60);
    let k = |k: &str| d.get(k).map_or(0, |v| v.to::<i64>());
    Some(Kurz {
        name: z.next()?.into(),
        rang: z.next()?.into(),
        leute: z.next()?.parse().ok()?,
        jahr: z.next()?.parse().ok()?,
        wann: format!("{}.{}. {:02}:{:02}", k("day"), k("month"), k("hour"), k("minute")),
        saat: z.nth(1).and_then(|s| s.parse().ok()),
        tag: z.next().and_then(|s| s.parse().ok()),
        kennung: z.next().and_then(|s| s.parse().ok()).unwrap_or(0),
    })
}
pub(crate) fn staende_stempel() -> u64 {
    (0..=VORIGES).map(|i| FileAccess::get_modified_time(&stand_pfad(i)) as u64 * (i as u64 + 1)).sum()
}
impl Spiel {
    /// A village of one's own is on the table, not the town behind the title.
    pub(crate) fn spielt(&self) -> bool {
        !self.schaustadt && !self.blatt.is_some_and(|b| b == Blatt::Titel || b.vorn() && self.tempo < 0.) && self.bilder.is_none() && self.messung.is_none()
    }
    /// `danach`: what is left to do once the village stands.
    pub(crate) fn beginne(&mut self, welt: Welt, danach: impl FnOnce(&mut Self) + 'static) {
        *self.welt = welt;
        self.geladen = None;
        self.merkzettel.clear();
        (self.netz, self.netzbote) = (Default::default(), None);
        self.schaustadt = false;
        self.blatt = None;
        self.tempo = 1.;
        (self.vor_der_nacht, self.nachtwort) = (None, None);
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
    /// The save of every new day is written beside the game, so that midnight does not jerk.
    pub(crate) fn sichere_nebenbei(&mut self) {
        self.warte_auf_sicherung();
        let echt = |p: &str| ProjectSettings::singleton().globalize_path(p).to_string();
        let (ziel, kurz, welt) = (echt(&stand_pfad(0)), echt(&kurz_pfad(0)), self.welt.clone());
        let blick = self.teile.as_ref().map_or(String::new(), |t| t.kamera.merkzettel());
        self.schreibt = Some(std::thread::spawn(move || {
            let neben = format!("{ziel}.neu");
            let gut = std::fs::write(&neben, welt.speichern()).and_then(|_| std::fs::rename(&neben, &ziel));
            if gut.is_ok() {
                let _ = std::fs::write(kurz, kurzfassung(&welt, &blick));
            }
            gut.is_ok()
        }));
    }
    /// Nobody touches the saves while one is being written.
    pub(crate) fn warte_auf_sicherung(&mut self) {
        if let Some(s) = self.schreibt.take()
            && !s.join().unwrap_or(false)
        {
            self.rufe("Das Dorf ließ sich nicht sichern. Ist die Platte voll?");
        }
    }
    pub(crate) fn speichern(&mut self, i: u32) -> bool {
        self.vermessen(true);
        self.warte_auf_sicherung();
        // First beside, then in place: a crash never eats the old save.
        let (ziel, neben) = (stand_pfad(i), format!("{}.neu", stand_pfad(i)));
        let Some(mut f) = FileAccess::open(&neben, file_access::ModeFlags::WRITE) else { return false };
        let gut = f.store_string(&self.welt.speichern());
        f.close();
        let gut = gut && DirAccess::rename_absolute(&neben, &ziel) == godot::global::Error::OK;
        // Noted once, for the saves are written over.
        if gut && self.welt.tag() + 1 >= KENNERTAG && einstellung("spiel", "kenner").is_none() {
            merke("spiel", "kenner", 1.);
        }
        if let Some(mut f) = FileAccess::open(&kurz_pfad(i), file_access::ModeFlags::WRITE).filter(|_| gut) {
            let blick = self.teile.as_ref().map_or(self.merkzettel.clone(), |t| t.kamera.merkzettel());
            f.store_string(&kurzfassung(&self.welt, &blick));
        }
        gut
    }
    pub(crate) fn laden(&mut self, i: u32) {
        self.warte_auf_sicherung();
        let p = profil::lade("Stand lesen");
        let gelesen = self.hole_stand(i);
        drop(p);
        if gelesen.is_none() {
            self.doch_nicht();
            self.rufe("Den Spielstand kann ich nicht lesen. Nimm einen anderen.");
        }
        if let Some(w) = gelesen {
            let zettel = FileAccess::get_file_as_string(&kurz_pfad(i)).to_string();
            // Out of the middle of a game: that one goes onto the shelf as it stands now, not as it stood at midnight.
            // Only looked at and not played on: it still lies where it came from, and the shelf keeps the one before.
            let nur_geschaut = self.spielt() && self.geladen.is_some_and(|g| self.welt.zeit - g.0 < 60. && self.welt.bauten.len() == g.1);
            let lief = !nur_geschaut && self.spielt() && !self.vorbei && self.angefangen() && self.speichern(VORIGES);
            if !lief && !nur_geschaut && i > 0 && self.laufender().is_some_and(|alt| alt.0 != w.saat) {
                self.beiseite();
            }
            let blick = zettel.lines().nth(4).unwrap_or_default().to_string();
            self.beginne(w, move |s| {
                s.geladen = (1..VORIGES).contains(&i).then_some((s.welt.zeit, s.welt.bauten.len()));
                if let (Some(t), Some(zeile)) = (&mut s.teile, zettel.lines().nth(4)) {
                    t.kamera.erinnere(zeile);
                    t.kamera.fliege_ein();
                }
                // Back from the shelf: it is the running village again.
                if i != VORIGES {
                    s.sichere_nebenbei();
                } else if s.speichern(0) && !lief && lies_stand(VORIGES).is_some_and(|w| w.saat == s.welt.saat) {
                    DirAccess::remove_absolute(&stand_pfad(VORIGES));
                }
            });
            self.merkzettel = blick;
        }
    }
    /// All places with a village in them, the latest first.
    pub(crate) fn zuletzt_gespielt(&self) -> Vec<u32> {
        let mut da: Vec<u32> = (0..=VORIGES).filter(|&i| gibt_es(i)).collect();
        da.sort_by_key(|&i| std::cmp::Reverse(FileAccess::get_modified_time(&stand_pfad(i))));
        da
    }
    fn angefangen(&self) -> bool {
        self.welt.tag() > 0 || self.welt.bauten.len() > anfangsbauten()
    }
    /// The running village steps aside for another one, nothing is lost.
    pub(crate) fn beiseite(&mut self) {
        self.warte_auf_sicherung();
        // One where nobody ever built anything is not worth keeping.
        if self.laufender().is_some_and(|w| w.1 > 0 || w.2 > anfangsbauten()) {
            DirAccess::rename_absolute(&stand_pfad(0), &stand_pfad(VORIGES));
            DirAccess::rename_absolute(&kurz_pfad(0), &kurz_pfad(VORIGES));
        }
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
