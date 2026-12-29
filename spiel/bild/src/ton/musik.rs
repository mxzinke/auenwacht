//! A separate draw for every occasion. The music keeps real time, even at fourfold speed.
use super::{db, lade};
use godot::classes::{AudioStream, AudioStreamPlayer};
use regeln::festzeit::{Festzeit, festzeit};
use regeln::welt::Was;
use regeln::{Welt, Zufall, kalender};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Lage {
    Morgen,
    Tag,
    Abend,
    Nacht,
    Winter,
    Fest,
    Gefahr,
    Kampf,
}
use Lage::*;

impl Lage {
    fn tageszeit(tag: u32, h: f32, (auf, ab): (f32, f32)) -> Self {
        if kalender::jahreszeit(tag) == 3 {
            Winter
        } else if h < auf || h > ab + 1. {
            Nacht
        } else if h < 9. {
            Morgen
        } else if h > 17. {
            Abend
        } else {
            Tag
        }
    }

    fn jetzt(welt: &Welt) -> Self {
        if !welt.banden.is_empty() && welt.leute.iter().any(|m| m.gegner.is_some()) {
            Kampf
        } else if welt.banden.iter().any(|b| b.verkuendet && b.stuermt()) || welt.fehde().is_some_and(|f| f.stand == regeln::fehde::Stand::Lager) {
            Gefahr
        } else if welt.fest > 0. {
            Fest
        } else {
            Self::tageszeit(welt.tag(), welt.stunde(), welt.sonne())
        }
    }

    fn liste(self, tag: u32) -> Vec<&'static str> {
        match self {
            Morgen => vec!["morgen", "tau", "osthang"],
            Tag => {
                let mut tagwerk = vec!["bach", "werktag", "wanderung", "rad"];
                if let Some(&stueck) = ["bluete", "heumond", "garben"].get(kalender::jahreszeit(tag) as usize) {
                    tagwerk.push(stueck);
                }
                tagwerk
            }
            Abend => vec!["abend", "heimweg", "ofen"],
            Nacht => vec!["nacht", "wache", "sternfall"],
            Winter => {
                let mut winter = vec!["winter", "reif", "spur"];
                if festzeit(tag) == Festzeit::Weihnacht {
                    winter.push("metten");
                }
                winter
            }
            Fest => vec!["fest", "saltarello", "reigen"],
            Gefahr => vec!["gefahr", "fehde"],
            Kampf => vec!["kampf", "bruecke"],
        }
    }
}

fn ausgang(was: &Was) -> Option<&'static str> {
    use regeln::{fehde::Kunde as F, herrschaft::Kunde as H};
    match was {
        Was::Sieg(_) | Was::Fehde(_, F::Sieg) | Was::Herrschaft(_, _, H::Besiegt | H::Abgewehrt(_)) => Some("sieg"),
        Was::Verloren(..) | Was::Fehde(_, F::Besiegt) | Was::Herrschaft(_, _, H::Forderung(_)) => Some("fall"),
        _ => None,
    }
}

pub(super) struct Folge {
    zufall: Zufall,
    gehoert: HashMap<Lage, Vec<&'static str>>,
    zuletzt: &'static str,
    gemeldet: Option<u64>,
    schluss: Option<&'static str>,
    lage: Option<Lage>,
    pause: f32,
    pegel: f32,
}

enum Schritt {
    Weiter,
    Pegel(f32),
    Ende,
    Anfangen(&'static str),
}

impl Folge {
    pub(super) fn neu() -> Self {
        let saat = std::env::var("AUENWACHT_MUSIKSAAT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or_else(|| SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos() as u64);
        Self::mit_saat(saat)
    }

    fn mit_saat(saat: u64) -> Self {
        Self { zufall: Zufall(saat.wrapping_mul(0x9e3779b97f4a7c15).max(1)), gehoert: HashMap::new(), zuletzt: "", gemeldet: None, schluss: None, lage: None, pause: 6., pegel: 1. }
    }

    fn ziehe(&mut self, lage: Lage, tag: u32) -> &'static str {
        // Remember the common pieces across a change of season, even if a different fifth one joins them.
        let mut frei = lage.liste(tag);
        let gehoert = self.gehoert.entry(lage).or_default();
        if frei.iter().all(|n| gehoert.contains(n)) {
            let ende = gehoert.last().copied();
            gehoert.clear();
            frei.retain(|n| Some(*n) != ende);
        }
        frei.retain(|n| !gehoert.contains(n) && *n != self.zuletzt);
        let name = frei[self.zufall.unter(frei.len())];
        gehoert.push(name);
        name
    }

    fn weiter(&mut self, lage: Lage, tag: u32, spielt: bool, dt: f32) -> Schritt {
        // Don't restart the battle at every brief break between blows.
        let lage = if lage == Gefahr && self.lage == Some(Kampf) && spielt { Kampf } else { lage };
        let eilig = matches!(lage, Kampf | Gefahr | Fest) && Some(lage) != self.lage;
        let vorbei = matches!(self.lage, Some(Kampf | Gefahr)) && !matches!(lage, Kampf | Gefahr);
        if spielt {
            if !eilig && !vorbei && self.schluss.is_none() {
                if self.pegel == 1. {
                    return Schritt::Weiter;
                }
                // A short-lived alarm may be over before the music has died away.
                self.pegel = (self.pegel + dt / 1.5).min(1.);
                return Schritt::Pegel(self.pegel);
            }
            self.pegel = (self.pegel - dt / 1.5).max(0.);
            if self.pegel > 0. {
                return Schritt::Pegel(self.pegel);
            }
        }
        self.lage = Some(lage);
        self.pegel = 1.;
        self.pause -= dt;
        let name = if let Some(name) = self.schluss.take() {
            name
        } else if eilig || self.pause <= 0. {
            self.ziehe(lage, tag)
        } else {
            return if spielt { Schritt::Ende } else { Schritt::Weiter };
        };
        self.zuletzt = name;
        self.pause = self.zufall.zwischen(45., 120.);
        Schritt::Anfangen(name)
    }

    pub(super) fn spiele(&mut self, spieler: &mut AudioStreamPlayer, welt: &Welt, dt: f32) {
        // Only new reports count. Loading a saved game must never sound a victory again.
        let bisher = self.gemeldet.replace(welt.gemeldet);
        let neu = bisher.map_or(0, |n| welt.gemeldet.saturating_sub(n));
        if crate::auftritt::musiziert() {
            self.pause = self.pause.max(25.);
            return;
        }
        let lage = Lage::jetzt(welt);
        if matches!(lage, Kampf | Gefahr) {
            self.schluss = None;
        } else if neu > 0
            && let Some(name) = welt.meldungen.iter().rev().take(neu as usize).find_map(|m| ausgang(&m.was)).filter(|n| *n != self.zuletzt)
        {
            self.schluss = Some(name);
        }
        match self.weiter(lage, welt.tag(), spieler.is_playing(), dt) {
            Schritt::Weiter => {}
            Schritt::Pegel(pegel) => spieler.set_volume_db(db(pegel * pegel)),
            Schritt::Ende => spieler.stop(),
            Schritt::Anfangen(name) => {
                spieler.stop();
                if let Some(s) = lade::<AudioStream>(&format!("res://musik/{name}.mp3")) {
                    spieler.set_stream(&s);
                    spieler.set_volume_db(0.);
                    spieler.play();
                    #[cfg(werkzeug)]
                    if std::env::var_os("AUENWACHT_MUSIKSAAT").is_some() {
                        godot::global::godot_print!("MUSIK {name} {:.1}s", s.get_length());
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use regeln::welt::{jahresgang_um, sonne_am, stunde_um, verschoben};
    use std::collections::HashSet;

    #[test]
    fn zwei_stunden_musik() {
        // Both runs use the same music clock. Only the village runs four times as fast.
        for tempo in [1., 4.] {
            for saat in 1..=16 {
                let mut folge = Folge::mit_saat(saat);
                let mut durchlauf = HashMap::<Lage, HashSet<&str>>::new();
                let mut zeit = 0.;
                let mut ende = 0;
                let mut zuletzt = "";
                let mut anzahl = 0;
                for sekunde in 0..7200 {
                    let tag = (zeit / regeln::TAG as f64) as u32;
                    let lage = Lage::tageszeit(tag, stunde_um(zeit), sonne_am(jahresgang_um(zeit)));
                    if let Schritt::Anfangen(name) = folge.weiter(lage, tag, sekunde < ende, 1.) {
                        assert_ne!(name, zuletzt);
                        if !zuletzt.is_empty() {
                            assert!((44..=120).contains(&(sekunde - ende)));
                        }
                        let liste = lage.liste(tag);
                        assert!(liste.contains(&name));
                        let bisher = durchlauf.entry(lage).or_default();
                        if liste.iter().all(|n| bisher.contains(n)) {
                            bisher.clear();
                        }
                        assert!(bisher.insert(name), "{lage:?} {tag} {name}");
                        match name {
                            "bluete" => assert_eq!(kalender::jahreszeit(tag), 0),
                            "heumond" => assert_eq!(kalender::jahreszeit(tag), 1),
                            "garben" => assert_eq!(kalender::jahreszeit(tag), 2),
                            "metten" => assert_eq!(festzeit(tag), Festzeit::Weihnacht),
                            "winter" | "reif" | "spur" => assert_eq!(kalender::jahreszeit(tag), 3),
                            _ => {}
                        }
                        zuletzt = name;
                        ende = sekunde + 90;
                        anzahl += 1;
                    }
                    zeit = verschoben(zeit, tempo);
                }
                assert!(anzahl >= 34);
                if tempo == 4. {
                    assert!(durchlauf.contains_key(&Winter));
                }
            }
        }
    }

    #[test]
    fn jedes_stueck_einmal_und_nie_zweimal_hintereinander() {
        let dezember = kalender::im_jahre(1, kalender::am(12, 24));
        let januar = kalender::im_jahre(1, kalender::am(1, 20));
        assert!(Winter.liste(dezember).contains(&"metten"));
        assert!(!Winter.liste(januar).contains(&"metten"));
        for lage in [Morgen, Tag, Abend, Nacht, Winter, Fest, Gefahr, Kampf] {
            let tag = if lage == Winter { dezember } else { 0 };
            let liste = lage.liste(tag);
            let mut anfaenge = HashSet::new();
            for saat in 1..=64 {
                let mut f = Folge::mit_saat(saat);
                let mut vorher = "";
                for runde in 0..4 {
                    let mut gehoert = HashSet::new();
                    for i in 0..liste.len() {
                        let Schritt::Anfangen(name) = f.weiter(lage, tag, false, 121.) else { panic!() };
                        assert_ne!(name, vorher);
                        vorher = name;
                        assert!(liste.contains(&name) && gehoert.insert(name));
                        if runde == 0 && i == 0 {
                            anfaenge.insert(name);
                        }
                    }
                }
            }
            assert_eq!(anfaenge.len(), liste.len());
        }
    }

    #[test]
    fn abgebrochener_alarm_verstummt_nicht() {
        let mut f = Folge::mit_saat(9);
        assert!(matches!(f.weiter(Tag, 0, false, 6.), Schritt::Anfangen(_)));
        assert!(matches!(f.weiter(Gefahr, 0, true, 0.75), Schritt::Pegel(0.5)));
        assert!(matches!(f.weiter(Tag, 0, true, 0.75), Schritt::Pegel(1.)));
        assert!(matches!(f.weiter(Tag, 0, true, 0.75), Schritt::Weiter));
        assert_eq!(ausgang(&Was::Verloren(3, 10)), Some("fall"));
    }

    #[test]
    fn fest_und_kampf_blenden_aus() {
        let mut f = Folge::mit_saat(5);
        assert!(matches!(f.weiter(Tag, 0, false, 6.), Schritt::Anfangen(_)));
        for lage in [Fest, Gefahr, Kampf] {
            assert!(matches!(f.weiter(lage, 0, true, 0.75), Schritt::Pegel(0.5)));
            let Schritt::Anfangen(name) = f.weiter(lage, 0, true, 0.75) else { panic!() };
            assert!(lage.liste(0).contains(&name));
            assert!(matches!(f.weiter(lage, 0, true, 0.1), Schritt::Weiter));
        }
        f.schluss = ausgang(&Was::Sieg(3));
        assert!(matches!(f.weiter(Tag, 0, true, 1.), Schritt::Pegel(_)));
        assert!(matches!(f.weiter(Tag, 0, true, 1.), Schritt::Anfangen("sieg")));
        assert!(matches!(f.weiter(Tag, 0, false, 1.), Schritt::Weiter));
    }
}
