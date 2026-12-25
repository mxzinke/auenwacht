//! What one hears: every blow at its place, the valley around it, music rarely.
use crate::formen::lade;
use crate::kamera::Kamera;
use crate::leute::Schlag;

use godot::classes::*;
use godot::prelude::*;
use regeln::{Art, Welt};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
struct Schnitt {
    file: String,
    cuts: Vec<[f32; 2]>,
}
#[derive(Deserialize, Default)]
struct Buch {
    #[serde(default)]
    shots: HashMap<String, Schnitt>,
}
struct Stimme {
    knoten: Gd<AudioStreamPlayer3D>,
    rest: f32,
}
pub struct Ton {
    buch: Buch,
    dateien: HashMap<String, Gd<AudioStream>>,
    stimmen: Vec<Stimme>,
    knoepfe: Gd<AudioStreamPlayer>,
    knopf_rest: f32,
    betten: Vec<(&'static str, Gd<AudioStreamPlayer>, f32)>,
    musik: Gd<AudioStreamPlayer>,
    stueck: &'static str,
    musikpause: f32,
    pub laut: f32,
    pub musik_laut: f32,
    los: u32,
    naechster_ruf: f32,
    naechstes_eis: f32,
    /// Seconds until each of the bells strikes again.
    laeuten: [f32; 2],
    stunde: i32,
    hofklang: f32,
    raeuber: usize,
}
const BETTEN: [&str; 9] = ["wind", "gale", "leaves", "dawn", "birds", "crickets", "rain", "lake", "murmur"];
fn db(x: f32) -> f32 {
    if x < 0.0005 { -80. } else { 20. * x.log10() }
}
fn bus(name: &str) {
    let mut s = AudioServer::singleton();
    if s.get_bus_index(name) < 0 {
        s.add_bus();
        let i = s.get_bus_count() - 1;
        s.set_bus_name(i, name);
        s.set_bus_send(i, "Master");
    }
}
impl Ton {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        bus("Klang");
        bus("Musik");
        let buch: Buch = serde_json::from_str(&FileAccess::get_file_as_string("res://klang/sounds.json").to_string()).unwrap_or_default();
        let mut dateien = HashMap::new();
        for s in buch.shots.values() {
            if !dateien.contains_key(&s.file) {
                if let Some(t) = lade::<AudioStream>(&format!("res://klang/{}.mp3", s.file)) {
                    dateien.insert(s.file.clone(), t);
                }
            }
        }
        let stimmen = (0..18)
            .map(|_| {
                let mut k = AudioStreamPlayer3D::new_alloc();
                k.set_bus("Klang");
                k.set_unit_size(9.);
                k.set_max_distance(85.);
                k.set_attenuation_filter_cutoff_hz(6500.);
                eltern.add_child(&k);
                Stimme { knoten: k, rest: 0. }
            })
            .collect();
        let mut flach = |b: &str| {
            let mut k = AudioStreamPlayer::new_alloc();
            k.set_bus(b);
            eltern.add_child(&k);
            k
        };
        let knoepfe = flach("Klang");
        let musik = flach("Musik");
        let betten = BETTEN
            .into_iter()
            .filter_map(|n| {
                let s = lade::<AudioStreamMp3>(&format!("res://klang/{n}.mp3"))?;
                s.clone().set_loop(true);
                let mut k = flach("Klang");
                k.set_stream(&s);
                k.set_volume_db(-80.);
                Some((n, k, 0.))
            })
            .collect();
        Self {
            buch,
            dateien,
            stimmen,
            knoepfe,
            knopf_rest: 0.,
            betten,
            musik,
            stueck: "",
            musikpause: 6.,
            laut: 0.8,
            musik_laut: 0.5,
            los: 7,
            naechster_ruf: 5.,
            naechstes_eis: 9.,
            laeuten: [0.; 2],
            stunde: -1,
            hofklang: 1.,
            raeuber: 0,
        }
    }
    fn zufall(&mut self) -> f32 {
        self.los = self.los.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.los >> 8) as f32 / (1u32 << 24) as f32
    }
    pub fn regeln(&self) {
        let mut s = AudioServer::singleton();
        for (n, l) in [("Klang", self.laut), ("Musik", self.musik_laut)] {
            let i = s.get_bus_index(n);
            s.set_bus_volume_db(i, db(l * l));
        }
    }
    fn schnitt(&mut self, was: &str) -> Option<(Gd<AudioStream>, f32, f32)> {
        let z = self.zufall();
        let s = self.buch.shots.get(was)?;
        let [von, dauer] = s.cuts[((z * s.cuts.len() as f32) as usize).min(s.cuts.len() - 1)];
        Some((self.dateien.get(&s.file)?.clone(), von, dauer))
    }
    /// The answer to a click, in the same picture.
    pub fn klick(&mut self, was: &str, laut: f32) {
        let Some((s, von, dauer)) = self.schnitt(was) else { return };
        self.knoepfe.set_stream(&s);
        self.knoepfe.set_volume_db(db(laut));
        self.knoepfe.play_ex().from_position(von).done();
        self.knopf_rest = dauer;
    }
    pub fn bei(&mut self, was: &str, ort: Vector3, laut: f32) {
        let z = self.zufall();
        self.ton_bei(was, ort, laut, 0.95 + 0.1 * z);
    }
    fn ton_bei(&mut self, was: &str, ort: Vector3, laut: f32, hoehe: f32) {
        let Some((s, von, dauer)) = self.schnitt(was) else { return };
        let Some(k) = self.stimmen.iter_mut().find(|k| k.rest <= 0.) else { return };
        k.rest = dauer;
        k.knoten.set_position(ort);
        k.knoten.set_stream(&s);
        k.knoten.set_volume_db(db(laut));
        k.knoten.set_pitch_scale(hoehe);
        k.knoten.play_ex().from_position(von).done();
    }
    /// What a workplace sounds like while somebody is at it.
    fn hoefe(&mut self, welt: &Welt, mitte: regeln::Ort, h: f32, dt: f32) {
        self.hofklang -= dt;
        if self.hofklang > 0. {
            return;
        }
        self.hofklang = 0.7 + 1.3 * self.zufall();
        let mut quellen: Vec<(&str, regeln::Ort, f32)> = vec![];
        for b in welt.bauten.iter().filter(|b| b.fertig() && regeln::abstand(b.ort, mitte) < 42.) {
            let laeuft = b.ruhe < 8.;
            let was: &[(&str, f32)] = match b.art {
                Art::Muehle if laeuft => &[("grind", 0.35), ("creak", 0.3)],
                Art::Backstube if laeuft => &[("dough", 0.3), ("oven", 0.35)],
                Art::Braukeller if laeuft => &[("mash", 0.35), ("roll", 0.25)],
                Art::Saege if laeuft => &[("frameSaw", 0.4)],
                Art::Stollen if laeuft => &[("ore", 0.35)],
                Art::Weide => &[("sheep", 0.3), ("flockBell", 0.25)],
                Art::Ochsenstall => &[("cow", 0.25)],
                Art::Taverne if (17. ..23.2).contains(&h) => &[("taproom", 0.5), ("mugs", 0.45), ("babble", 0.4)],
                _ => continue,
            };
            let k = (self.zufall() * was.len() as f32) as usize % was.len();
            quellen.push((was[k].0, b.ort, was[k].1));
        }
        for m in welt.leute.iter().filter(|m| m.fuhre == regeln::leute::Fuhre::Ochse && m.tempo > 0. && regeln::abstand(m.ort, mitte) < 30.) {
            quellen.push(("hoof", m.ort, 0.3));
        }
        if quellen.is_empty() {
            return;
        }
        let (was, ort, laut) = quellen[(self.zufall() * quellen.len() as f32) as usize % quellen.len()];
        // The animals sleep at night.
        if (h < 5.5 || h > 21.) && matches!(was, "sheep" | "flockBell" | "cow") {
            return;
        }
        self.bei(was, Vector3::new(ort[0], welt.land.y(ort) + 1.5, ort[1]), laut);
    }
    pub fn zeige(&mut self, welt: &Welt, wetter: landschaft::Wetter, kamera: &Kamera, schlaege: &[Schlag], tempo: f32, dt: f32) {
        for s in &mut self.stimmen {
            if s.rest > 0. {
                s.rest -= dt;
                if s.rest <= 0. {
                    s.knoten.stop();
                }
            }
        }
        if self.knopf_rest > 0. {
            self.knopf_rest -= dt;
            if self.knopf_rest <= 0. {
                self.knoepfe.stop();
            }
        }
        let auge = kamera.knoten.get_position();
        for s in schlaege.iter().filter(|s| s.ort.distance_to(auge) < 75.) {
            let (was, laut) = match s.was {
                "axt" => ("chop", 0.9),
                "spalten" => ("chop", 0.7),
                "saege" => ("saw", 0.4),
                "hammer" => ("hammer", 0.7),
                "amboss" => ("anvil", 0.55),
                "stein" => ("stone", 0.4),
                "fels" => (["stoneCut", "stone"][(self.zufall() * 1.6) as usize % 2], 0.45),
                "balg" => ("bellows", 0.45),
                "zisch" => ("quench", 0.6),
                "dreschen" => ("swipe", 0.35),
                "kelle" => ("splash", 0.18),
                "spaten" => ("coal", 0.25),
                "eis" => ("stoneCut", 0.4),
                "plumps" => ("thud", 0.35),
                "huhn" => ("hen", 0.35),
                "hund" => ("dog", 0.6),
                "gaense" => ("geese", 0.5),
                "hieb" => ("swipe", 0.5),
                "stroh" => ("swipe", 0.3),
                "bogen" => ("arrow", 0.7),
                "boden" => ("boltHit", 0.3),
                "schild" => (["shield", "sword"][(self.zufall() * 2.) as usize % 2], 0.85),
                "wunde" => ("boltHit", 0.8),
                "baum" => ("thud", 1.),
                "ramme" => ("thud", 1.3),
                "eimer" => ("splash", 0.3),
                "guss" => ("splash", 0.9),
                "sichel" | "besen" => ("swipe", 0.12),
                "ruf" => ("babble", 0.6),
                "jubel" => ("hurray", 0.25),
                "muenze" => ("coins", 0.3),
                _ => continue,
            };
            self.bei(was, s.ort, laut);
        }
        // The valley: what is loud depends on hour, season, weather and height.
        let b = kamera.ist;
        let (auf, ab) = welt.sonne();
        let h = welt.stunde();
        let nacht = ((auf - h).max(h - ab) / 1.2 + 0.4).clamp(0., 1.);
        let frueh = (1. - ((h - auf - 0.7) / 1.6).abs()).clamp(0., 1.);
        let hoch = ((b.weit - 12.) / 90.).clamp(0., 1.);
        let j = welt.jahreszeit() as usize;
        let wald = (welt.land.baeume.iter().filter(|x| regeln::abstand(x.ort, [b.x, b.z]) < 26.).count() as f32 / 40.).min(1.);
        let wasser = (0..16).filter(|k| welt.land.nass([b.x + 18. * (*k as f32 * 0.39).sin(), b.z + 18. * (*k as f32 * 0.39).cos()])).count() as f32 / 16.;
        // A brook is heard before it is seen, but only close by.
        let bach = welt.land.laeufe.iter().flatten().map(|q| regeln::abstand([q[0], q[1]], [b.x, b.z])).fold(99., f32::min);
        let bach = (1. - bach / 20.).max(0.) * (1. - hoch) * (1. - wetter.schnee);
        let markt = welt.haendler.iter().any(|h| h.da) && regeln::abstand(welt.bau(welt.marktort()).map_or([0.; 2], |b| b.ort), [b.x, b.z]) < 40.;
        let leben = [1., 0.8, 0.35, 0.06][j] * (1. - 0.7 * hoch);
        let still = if tempo == 0. { 0.5 } else { 1. };
        for (n, k, ist) in &mut self.betten {
            let soll = still
                * match *n {
                    "wind" => 0.05 + 0.07 * hoch,
                    "gale" => 0.12 * (wetter.regen * 0.5 + wetter.schnee * 0.35),
                    "leaves" => 0.1 * wald * [0.8, 0.8, 1., 0.][j],
                    "dawn" => 0.1 * frueh * leben,
                    "birds" => 0.08 * (1. - nacht) * (1. - frueh) * leben * (0.45 + 0.55 * wald) * (1. - 0.8 * wetter.regen),
                    "crickets" => 0.075 * (nacht * 1.4 - 0.3).clamp(0., 1.) * [0.4, 1., 0.45, 0.][j] * (1. - wetter.regen),
                    "rain" => 0.16 * wetter.regen.powf(0.8),
                    "lake" => (0.1 * wasser * (1. - 0.6 * hoch) * (1. - welt.eis.dick / 12.).clamp(0.06, 1.)).max(0.09 * bach),
                    _ => {
                        if markt {
                            0.12 * (1. - hoch)
                        } else {
                            0.
                        }
                    }
                };
            *ist += (soll - *ist) * (dt * 0.9).min(1.);
            let hoerbar = *ist > 0.002;
            if hoerbar != k.is_playing() {
                if hoerbar { k.play() } else { k.stop() }
            }
            if hoerbar {
                k.set_volume_db(db(*ist * 2.2));
            }
        }
        // Single callers out of the wood.
        self.naechster_ruf -= dt * still;
        if self.naechster_ruf < 0. {
            // In a hard winter the wood howls, and every dog has an answer.
            let heult = nacht > 0.7 && welt.jahreszeit() == 3 && welt.strenger_winter();
            self.naechster_ruf = if heult { 9. + 9. * self.zufall() } else { 5. + 14. * self.zufall() };
            let z = self.zufall();
            let (w, r) = (self.zufall() * 6.28, 22. + 20. * self.zufall());
            let ort = Vector3::new(b.x + r * w.sin(), 9., b.z + r * w.cos());
            let ruf = if nacht > 0.7 {
                if j == 0 && z < 0.4 {
                    "nightingale"
                } else if j == 3 && z < if heult { 0.75 } else { 0.2 } {
                    "howl"
                } else {
                    "owl"
                }
            } else if frueh > 0.2 && z < 0.4 {
                "rooster"
            } else {
                match (j, (z * 4.) as i32) {
                    (3, _) | (2, 0..=2) => "crow",
                    (0, 0 | 1) => "blackbird",
                    (0 | 1, 2) => "songbird",
                    (_, 3) => "woodpecker",
                    _ => "hen",
                }
            };
            self.bei(ruf, ort, if ruf == "howl" && heult { 0.6 } else { 0.35 });
            if heult && ruf == "howl" && self.zufall() < 0.5 {
                self.bei("dog", Vector3::new(b.x - 14. * w.sin(), 1., b.z - 14. * w.cos()), 0.3);
            }
        }
        // The lake talks in its sleep: now and then while it freezes, a lot when it breaks up.
        self.naechstes_eis -= dt * still;
        if self.naechstes_eis < 0. {
            let bricht = welt.eis.tau > 0.12;
            self.naechstes_eis = if bricht { 7. + 12. * self.zufall() } else { 16. + 34. * self.zufall() };
            let (w, r) = (self.zufall() * 6.28, 12. + 26. * self.zufall());
            let ort = [b.x + r * w.sin(), b.z + r * w.cos()];
            if welt.eis.dick > 5. && welt.eisdicke(ort) > 1. && welt.land.y(ort) < -0.3 {
                let was = if self.zufall() < if bricht { 0.5 } else { 0.25 } { "iceCreak" } else { "iceCrack" };
                self.bei(was, Vector3::new(ort[0], 0., ort[1]), if bricht { 0.4 } else { 0.28 });
            }
        }
        self.hoefe(welt, [b.x, b.z], h, dt * still);
        // The bell of the castle at noon and in the evening.
        if h as i32 != self.stunde {
            self.stunde = h as i32;
            // The market is opened and closed by its own bell.
            if let Some(m) = welt.bauten.iter().find(|m| m.art == Art::Marktplatz && m.fertig() && welt.markttag() && matches!(self.stunde, 8 | 17)) {
                // From its tower it reaches much further.
                let (o, y, laut) = welt.bauten.iter().find(|b| b.art == Art::Glockenturm && b.fertig()).map_or((m.welt([7.8, -7.6]), 3., 0.7), |b| (b.ort, 8., 1.));
                let (o, y, laut) = welt.kirche().filter(|b| b.fertig()).map_or((o, y, laut), |b| (b.welt([0., 7.6]), 12., 1.));
                self.bei("bell", Vector3::new(o[0], y, o[1]), laut);
            }
            if (self.stunde == 12 || self.stunde == 18) && !welt.laeutet() {
                if let Some(b) = welt.bauten.iter().find(|b| b.art == Art::Burg) {
                    self.bei("bellSmall", Vector3::new(b.ort[0], 14., b.ort[1]), 0.8);
                }
            }
        }
        // The two big ones of the church, each with its own beat, so that they never quite agree.
        if let Some(b) = welt.kirche().filter(|_| welt.laeutet()) {
            let o = b.welt([0., 7.6]);
            for (k, (takt, hoehe, laut)) in [(2.1, 0.7, 1.), (1.6, 0.94, 0.7)].into_iter().enumerate() {
                self.laeuten[k] -= dt;
                if self.laeuten[k] < 0. {
                    self.laeuten[k] = takt;
                    self.ton_bei("bell", Vector3::new(o[0], 13., o[1]), laut, hoehe);
                }
            }
        } else {
            self.laeuten = [0., 0.7];
        }
        // Robbers in the valley: the horn from the tower.
        let r = welt
            .leute
            .iter()
            .filter(|m| matches!(m.rolle, regeln::leute::Rolle::Raeuber(_)) && m.tot.is_none() && !welt.ist_dieb(m) && regeln::abstand(m.ort, regeln::hof::PLATZ) < 70.)
            .count();
        if r > 0 && self.raeuber == 0 {
            if let Some(t) = welt.bauten.iter().find(|b| b.art == Art::Wachturm && b.fertig()) {
                self.bei("horn", Vector3::new(t.ort[0], 9., t.ort[1]), 1.);
            }
        }
        self.raeuber = r;
        // Music comes and goes; between the pieces belongs the valley.
        let kampf = !welt.banden.is_empty() && welt.leute.iter().any(|m| m.gegner.is_some());
        let soll = if kampf {
            "kampf"
        } else if welt.fest > 0. {
            "fest"
        } else if self.musik.is_playing() && self.stueck != "kampf" {
            self.stueck
        } else if j == 3 {
            "winter"
        } else {
            match h {
                h if h < auf || h > ab + 1. => "nacht",
                h if h < 9. => "morgen",
                h if h > 17. => "abend",
                _ => ["bach", "werktag", "wanderung"][welt.tag() as usize % 3],
            }
        };
        self.musikpause -= dt;
        if soll != self.stueck && (kampf || soll == "fest") || !self.musik.is_playing() && self.musikpause < 0. {
            self.stueck = soll;
            self.musikpause = 0.;
            if let Some(s) = lade::<AudioStream>(&format!("res://musik/{soll}.mp3")) {
                self.musik.set_stream(&s);
                self.musik.play();
                self.musikpause = s.get_length() as f32 + 70.;
            }
        }
    }
}
