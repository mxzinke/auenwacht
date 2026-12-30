//! What one hears: every blow at its place, the valley around it, music rarely.
mod musik;
use crate::formen::lade;
use crate::kamera::Kamera;
use crate::leute::Schlag;

use godot::classes::*;
use godot::prelude::*;
use regeln::kalender::um;
use regeln::natur::kurve;
use regeln::{Art, Welt};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
struct Schnitt {
    file: String,
    cuts: Vec<[f32; 2]>,
    #[serde(skip)]
    zuletzt: Option<usize>,
}
#[derive(Deserialize, Default)]
pub(crate) struct Buch {
    #[serde(default)]
    shots: HashMap<String, Schnitt>,
}
impl Buch {
    pub(crate) fn lies() -> Self {
        serde_json::from_str(&FileAccess::get_file_as_string("res://klang/sounds.json").to_string()).unwrap_or_default()
    }
    /// One of the recordings of this sound: in which file, from where, how long.
    pub(crate) fn schnitt(&mut self, was: &str, zufall: f32) -> Option<(&str, f32, f32)> {
        let s = self.shots.get_mut(was)?;
        // Draw from all takes except the one just heard.
        let n = s.cuts.len();
        let frei = n - usize::from(n > 1 && s.zuletzt.is_some());
        let mut i = (zufall * frei as f32) as usize;
        if n > 1 && s.zuletzt.is_some_and(|k| i >= k) {
            i += 1;
        }
        let [von, dauer] = *s.cuts.get(i)?;
        // Stop the longer rooster take before the hens answer (klangwerk/auftritt.py).
        let dauer = if was == "rooster" { dauer.min(2.065) } else { dauer };
        s.zuletzt = Some(i);
        Some((&s.file, von, dauer))
    }
}
struct Stimme {
    knoten: Gd<AudioStreamPlayer3D>,
    rest: f32,
    /// How much of it reaches the ear. When all voices are taken, the faintest gives way.
    zu_hoeren: f32,
}
/// What stands in the way of a sound: the box of a building in its own measure.
struct Klotz {
    nach_innen: Transform3D,
    halb: Vector2,
    hoch: f32,
}
impl Klotz {
    /// Metres that the way from one place to the other runs through it. Whoever works inside is not hidden by it.
    fn dicke(&self, von: Vector3, nach: Vector3) -> f32 {
        let (a, b) = (self.nach_innen * von, self.nach_innen * nach);
        if a.x.abs() < self.halb.x + 0.4 && a.z.abs() < self.halb.y + 0.4 {
            return 0.;
        }
        let d = b - a;
        let (mut ein, mut aus) = (0f32, 1f32);
        for (o, r, tief, hoch) in [(a.x, d.x, -self.halb.x, self.halb.x), (a.y, d.y, -2., self.hoch), (a.z, d.z, -self.halb.y, self.halb.y)] {
            if r.abs() < 1e-5 {
                if o < tief || o > hoch {
                    return 0.;
                }
                continue;
            }
            let (t, u) = ((tief - o) / r, (hoch - o) / r);
            ein = ein.max(t.min(u));
            aus = aus.min(t.max(u));
        }
        (aus - ein).max(0.) * d.length()
    }
}
/// How much the houses swallow on the way, 0 to 1.
fn gedaempft(kloetze: &[Klotz], von: Vector3, nach: Vector3) -> f32 {
    1. - (-kloetze.iter().map(|k| k.dicke(von, nach)).sum::<f32>() / 4.).exp()
}
/// How much stands around a place: 0 in the meadow, 1 in a yard with walls on all sides.
fn umbaut(kloetze: &[Klotz], ort: Vector3) -> f32 {
    let nah: Vec<&Klotz> = kloetze.iter().filter(|k| (k.nach_innen * ort).length() < 11. + k.halb.length()).collect();
    let trifft = |k: usize| {
        let a = k as f32 * std::f32::consts::TAU / 16.;
        nah.iter().any(|h| h.dicke(ort, ort + Vector3::new(a.sin(), 0.05, a.cos()) * 9.) > 0.2)
    };
    (0..16).filter(|&k| trifft(k)).count() as f32 / 16.
}
/// The ear sits on the way from the place in view up to the eye, the lower the closer one looks.
/// What is on the screen then lies in front of it, as wide to the ears as to the eyes.
fn ohr(ziel: Vector3, auge: Vector3) -> Vector3 {
    let d = auge - ziel;
    ziel + d.normalized_or_zero() * (2.5 + 0.3 * (d.length() - 14.).max(0.)).min(d.length().max(1.))
}
/// Where the sound goes: into the open, into a lane, into a yard, or out over the valley, which answers.
const RAEUME: [&str; 4] = ["Frei", "Gasse", "Hof", "Tal"];
/// The same rooms once more for whoever talks, shouts or cheers: they have a loudness of their own.
const STIMMRAEUME: [&str; 4] = ["Stimme Frei", "Stimme Gasse", "Stimme Hof", "Stimme Tal"];
fn ist_stimme(was: &str) -> bool {
    matches!(was, "babble" | "hurray" | "cheer" | "command" | "taproom" | "murmur")
}
fn raum(was: &str, eng: f32, schnee: f32) -> &'static str {
    if matches!(was, "bell" | "bellSmall" | "horn" | "howl") || was == "thud" && eng < 0.2 {
        return "Tal";
    }
    // Snow swallows every echo.
    match eng * (1. - 0.6 * schnee) {
        e if e < 0.22 => "Frei",
        e if e < 0.5 => "Gasse",
        _ => "Hof",
    }
}
pub struct Ton {
    buch: Buch,
    dateien: HashMap<String, Gd<AudioStream>>,
    stimmen: Vec<Stimme>,
    knoepfe: Gd<AudioStreamPlayer>,
    knopf_rest: f32,
    /// A cheer that belongs to no place.
    rufe: Gd<AudioStreamPlayer>,
    ruf_rest: f32,
    betten: Vec<(&'static str, Gd<AudioStreamPlayer>, f32)>,
    musik: Gd<AudioStreamPlayer>,
    folge: musik::Folge,
    pub laut: f32,
    pub stimmen_laut: f32,
    pub musik_laut: f32,
    los: u32,
    naechster_ruf: f32,
    hahn: Option<Morgenruf>,
    /// What sounded just now, and how long nothing like it may.
    eben: Schlagpause,
    naechstes_eis: f32,
    /// Seconds until each of the bells strikes again.
    laeuten: [f32; 2],
    /// Strokes of the alarm bell still to come, and seconds until the next.
    sturm: (u8, f32),
    stunde: i32,
    ausruf: Option<u32>,
    hofklang: f32,
    /// How many throw up their arms right now, and how long ago the village last shouted.
    eifer: f32,
    seit_jubel: f32,
    raeuber: usize,
    ohr: Gd<AudioListener3D>,
    kloetze: Vec<Klotz>,
    /// Seconds until it looks again what has been built.
    kloetze_alt: f32,
    schnee: f32,
}
/// Seconds between two shouts, if something great has happened, and if a crowd only throws up its arms.
const MOMENTPAUSE: f32 = 12.;
const MENGENPAUSE: f32 = 120.;
/// So many together are a crowd. One alone lifts the arms without a sound.
const MENGE: f32 = 5.;
fn ist_jubel(was: &str) -> bool {
    matches!(was, "hurray" | "cheer")
}
/// Beyond this nothing is heard, in metres from the ear.
const WEITE: f32 = 85.;
const BETTEN: [&str; 9] = ["wind", "gale", "leaves", "dawn", "birds", "crickets", "rain", "lake", "murmur"];
pub(crate) fn db(x: f32) -> f32 {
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
fn raeume() {
    let mut s = AudioServer::singleton();
    if s.get_bus_effect_count(0) == 0 {
        // A feast, a storm and the bells together stay below what the speakers take.
        let mut e = AudioEffectHardLimiter::new_gd();
        e.set_ceiling_db(-1.);
        s.add_bus_effect(0, &e);
    }
    for (name, n, ziel) in RAEUME.map(|n| (n, n, "Klang")).into_iter().chain(STIMMRAEUME.into_iter().zip(RAEUME).map(|(s, n)| (s, n, "Stimmen"))) {
        if s.get_bus_index(name) >= 0 {
            continue;
        }
        bus(name);
        let i = s.get_bus_index(name);
        s.set_bus_send(i, ziel);
        if n == "Tal" {
            // The far slope answers, and a little later the one behind it.
            let mut e = AudioEffectDelay::new_gd();
            e.set_tap1_active(true);
            e.set_tap1_delay_ms(340.);
            e.set_tap1_level_db(-15.);
            e.set_tap1_pan(-0.4);
            e.set_tap2_active(true);
            e.set_tap2_delay_ms(610.);
            e.set_tap2_level_db(-21.);
            e.set_tap2_pan(0.5);
            s.add_bus_effect(i, &e);
        }
        let (gross, nass) = match n {
            "Gasse" => (0.22, 0.13),
            "Hof" => (0.38, 0.2),
            "Tal" => (0.75, 0.1),
            _ => continue,
        };
        let mut e = AudioEffectReverb::new_gd();
        e.set_room_size(gross);
        e.set_damping(0.62);
        e.set_wet(nass);
        e.set_dry(1.);
        e.set_hpf(0.12);
        e.set_predelay_msec(if n == "Tal" { 90. } else { 14. });
        e.set_predelay_feedback(0.);
        s.add_bus_effect(i, &e);
    }
}
/// Sounds, music and voices as the player has set them. Who has turned the sounds down before there was a slider for voices meant these too.
pub fn lautstaerken() -> [f32; 3] {
    let [klang, musik, stimmen] = ["klang", "musik", "stimmen"].map(|n| crate::einstellung("ton", n));
    [klang.unwrap_or(0.8), musik.unwrap_or(0.5), stimmen.or(klang).unwrap_or(0.8)]
}
/// The desks for sounds and music, as loud as the player has set them. Before there is a village the opening already needs them.
pub(crate) fn pulte() {
    let mut s = AudioServer::singleton();
    for (n, l) in ["Klang", "Musik", "Stimmen"].into_iter().zip(lautstaerken()) {
        bus(n);
        let i = s.get_bus_index(n);
        s.set_bus_volume_db(i, db(l * l));
    }
}
/// A hammer in the cobbler's shop and a builder's hammer use the same recording.
/// Count the sounds that reach the listener, in real seconds, regardless of the number of simulation steps.
#[derive(Default)]
struct Schlagpause {
    eben: Vec<(&'static str, f32)>,
    abstand: f32,
    rufpause: f32,
    rufe: [f32; 4],
}
impl Schlagpause {
    fn tick(&mut self, dt: f32) {
        self.abstand = (self.abstand - dt).max(0.);
        self.rufpause = (self.rufpause - dt).max(0.);
        self.eben.retain_mut(|(_, noch)| {
            *noch -= dt;
            *noch > 0.
        });
    }
    fn hoerbar(&mut self, was: &'static str, tempo: f32) -> bool {
        // A minimum gap alone would still quadruple rare calls. Count every other call at double
        // speed, every fourth at fourfold speed, separately for each voice and starting with the first.
        let stimme = ["babble", "dog", "hen", "geese"].iter().position(|&s| s == was);
        if let Some(i) = stimme {
            let rest = &mut self.rufe[i];
            if tempo <= 1. {
                *rest = 0.;
            } else if *rest > 0. {
                *rest -= 1. / tempo;
                return false;
            }
        } else if tempo <= 1. {
            return true;
        }
        // A call lasts up to two seconds. Let it finish even if the player changes speed.
        let ruf = stimme.is_some();
        let schlag = !ruf && was != "bell";
        if schlag && self.abstand > 0. || ruf && self.rufpause > 0. || self.eben.iter().any(|(klang, _)| *klang == was) {
            return false;
        }
        if schlag {
            self.abstand = 0.08;
        }
        let pause = if let Some(i) = stimme {
            self.rufe[i] += 1. - 1. / tempo.max(1.);
            self.rufpause = 0.25;
            2.2
        } else if was == "bell" {
            0.9 * (0.5 + 0.35 * tempo)
        } else {
            0.24 * (0.5 + 0.35 * tempo)
        };
        self.eben.push((was, pause));
        true
    }
}
// Only a crossing of sunrise counts. Loading a midday save, pausing, or turning the
// clock back over this morning must not start another call.
#[derive(Default)]
struct Morgenruf {
    davor: Option<bool>,
    zuletzt: Option<u32>,
}
impl Morgenruf {
    fn faellig(&mut self, tag: u32, stunde: f32, auf: f32, tempo: f32) -> bool {
        let vorher = self.davor.replace(stunde < auf);
        vorher == Some(true) && (auf..auf + 0.5).contains(&stunde) && self.zuletzt.is_none_or(|t| tag.saturating_sub(t) >= if tempo >= 2. { 2 } else { 1 })
    }
}
impl Ton {
    pub fn neu(eltern: &mut Gd<Node3D>, schaustadt: bool) -> Self {
        let [laut, musik_laut, stimmen_laut] = lautstaerken();
        bus("Klang");
        bus("Musik");
        bus("Stimmen");
        raeume();
        let mut ohr = AudioListener3D::new_alloc();
        eltern.add_child(&ohr);
        ohr.make_current();
        let buch = Buch::lies();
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
                k.set_unit_size(8.);
                k.set_panning_strength(1.7);
                k.set_max_distance(WEITE);
                eltern.add_child(&k);
                Stimme { knoten: k, rest: 0., zu_hoeren: 0. }
            })
            .collect();
        let mut flach = |b: &str| {
            let mut k = AudioStreamPlayer::new_alloc();
            k.set_bus(b);
            eltern.add_child(&k);
            k
        };
        let knoepfe = flach("Klang");
        let rufe = flach("Stimmen");
        let musik = flach("Musik");
        let betten = BETTEN
            .into_iter()
            .filter_map(|n| {
                let s = lade::<AudioStreamMp3>(&format!("res://klang/{n}.mp3"))?;
                s.clone().set_loop(true);
                let mut k = flach(if ist_stimme(n) { "Stimmen" } else { "Klang" });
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
            rufe,
            ruf_rest: 0.,
            knopf_rest: 0.,
            betten,
            musik,
            folge: musik::Folge::neu(),
            laut,
            stimmen_laut,
            musik_laut,
            los: 7,
            naechster_ruf: 5.,
            hahn: (!schaustadt).then(Morgenruf::default),
            eben: Schlagpause::default(),
            naechstes_eis: 9.,
            laeuten: [0.; 2],
            sturm: (0, 0.),
            stunde: -1,
            ausruf: None,
            hofklang: 1.,
            eifer: 0.,
            seit_jubel: 999.,
            raeuber: 0,
            ohr,
            kloetze: vec![],
            kloetze_alt: 0.,
            schnee: 0.,
        }
    }
    fn zufall(&mut self) -> f32 {
        self.los = self.los.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.los >> 8) as f32 / (1u32 << 24) as f32
    }
    pub fn regeln(&self) {
        let mut s = AudioServer::singleton();
        for (n, l) in [("Klang", self.laut), ("Stimmen", self.stimmen_laut), ("Musik", self.musik_laut)] {
            let i = s.get_bus_index(n);
            s.set_bus_volume_db(i, db(l * l));
        }
    }
    fn schnitt(&mut self, was: &str) -> Option<(Gd<AudioStream>, f32, f32)> {
        let z = self.zufall();
        let (datei, von, dauer) = self.buch.schnitt(was, z)?;
        Some((self.dateien.get(datei)?.clone(), von, dauer))
    }
    /// Whether the village may shout again; if so, it does.
    fn jubelt(&mut self, pause: f32) -> bool {
        let darf = self.seit_jubel > pause;
        if darf {
            self.seit_jubel = 0.;
        }
        darf
    }
    /// Robbers: the bell of the castle, seven strokes in a hurry.
    pub fn sturmglocke(&mut self) {
        self.sturm = (7, 0.9);
    }
    /// The answer to a click, in the same picture.
    pub fn klick(&mut self, was: &str, laut: f32) {
        if ist_jubel(was) && !self.jubelt(MOMENTPAUSE) {
            return;
        }
        let Some((s, von, dauer)) = self.schnitt(was) else { return };
        let (k, rest) = if ist_stimme(was) { (&mut self.rufe, &mut self.ruf_rest) } else { (&mut self.knoepfe, &mut self.knopf_rest) };
        k.set_stream(&s);
        k.set_volume_db(db(laut));
        k.play_ex().from_position(von).done();
        *rest = dauer;
    }
    pub fn bei(&mut self, was: &str, ort: Vector3, laut: f32) {
        if ist_jubel(was) && !self.jubelt(MOMENTPAUSE) {
            return;
        }
        let z = self.zufall();
        self.ton_bei(was, ort, laut, 0.95 + 0.1 * z);
    }
    fn ton_bei(&mut self, was: &str, ort: Vector3, laut: f32, hoehe: f32) {
        if matches!(was, "hen" | "geese") && crate::auftritt::morgenruhe() {
            return;
        }
        let ohr = self.ohr.get_position();
        let weg = ort.distance_to(ohr);
        if weg > WEITE {
            return;
        }
        let zu = gedaempft(&self.kloetze, ort, ohr);
        let laut = laut * (1. - 0.55 * zu);
        let zu_hoeren = laut * (8. / weg.max(8.));
        let Some((s, von, dauer)) = self.schnitt(was) else { return };
        let frei = self.stimmen.iter().position(|k| k.rest <= 0.);
        let Some(i) = frei.or_else(|| {
            (0..self.stimmen.len()).min_by(|&a, &b| self.stimmen[a].zu_hoeren.total_cmp(&self.stimmen[b].zu_hoeren)).filter(|&i| self.stimmen[i].zu_hoeren < zu_hoeren)
        }) else {
            return;
        };
        let raum = raum(was, umbaut(&self.kloetze, ort), self.schnee);
        let k = &mut self.stimmen[i];
        k.rest = dauer / hoehe;
        k.zu_hoeren = zu_hoeren;
        k.knoten.set_position(ort);
        k.knoten.set_bus(if ist_stimme(was) { STIMMRAEUME[RAEUME.iter().position(|r| *r == raum).unwrap_or(0)] } else { raum });
        // Air takes the highs with the distance, a house takes most of what is left.
        k.knoten.set_attenuation_filter_db(-24.);
        k.knoten.set_attenuation_filter_cutoff_hz(((700. + 17000. / (1. + (weg / 12.).powf(1.4))) * (1. - 0.85 * zu)).max(240.));
        k.knoten.set_stream(&s);
        k.knoten.set_volume_db(db(laut));
        k.knoten.set_pitch_scale(hoehe);
        k.knoten.play_ex().from_position(von).done();
    }
    /// Turns the head to where one looks, and knows what has been built.
    fn hoere(&mut self, welt: &Welt, haeuser: &crate::haeuser::Haeuser, kamera: &Kamera, dt: f32) {
        let b = kamera.ist;
        let ziel = Vector3::new(b.x, welt.land.y([b.x, b.z]).max(0.), b.z);
        self.ohr.set_transform(Transform3D::new(kamera.knoten.get_transform().basis, ohr(ziel, kamera.knoten.get_position())));
        self.kloetze_alt -= dt;
        if self.kloetze_alt < 0. {
            self.kloetze_alt = 2.;
            self.kloetze = haeuser.kloetze(welt).map(|(lage, [x, z], hoch)| Klotz { nach_innen: lage.affine_inverse(), halb: Vector2::new(x / 2., z / 2.), hoch }).collect();
        }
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
            // What has its own beat comes with the strokes, see `zeige`. Here is only what somebody just now keeps going.
            let tut = |was: regeln::leute::Haltung| welt.leute.iter().any(|m| m.arbeit == Some(b.id) && m.haltung == was);
            let was: &[(&str, f32)] = match b.art {
                Art::Muehle if tut(regeln::leute::Haltung::Kneten) => &[("grind", 0.35), ("creak", 0.3)],
                Art::Backstube if laeuft => &[("oven", 0.35)],
                Art::Braukeller if tut(regeln::leute::Haltung::Abfuellen) => &[("roll", 0.25)],
                // Deep in the mountain, and heard from its mouth.
                Art::Stollen if tut(regeln::leute::Haltung::Graben) => &[("ore", 0.35)],
                Art::Weide => &[("sheep", 0.3), ("flockBell", 0.25)],
                Art::Ochsenstall => &[("cow", 0.25)],
                Art::Gaestehaus if !welt.herberge.zimmer.is_empty() && (17. ..21.5).contains(&h) => &[("mugs", 0.25), ("babble", 0.2)],
                Art::Bauernhof => &[("pig", 0.22), ("hen", 0.25)],
                Art::Taverne if (17. ..23.2).contains(&h) => &[("taproom", 0.5), ("mugs", 0.45), ("babble", 0.4)],
                _ => continue,
            };
            let k = (self.zufall() * was.len() as f32) as usize % was.len();
            quellen.push((was[k].0, b.ort, was[k].1));
        }
        for m in welt.leute.iter().filter(|m| m.fuhre == regeln::leute::Fuhre::Ochse && m.tempo > 0. && regeln::abstand(m.ort, mitte) < 30.) {
            quellen.push(("hoof", m.ort, 0.3));
        }
        // A feast is talk and mugs, from all round the place.
        if welt.feiert().is_some() && regeln::abstand(welt.festplatz(), mitte) < 42. {
            let o = welt.festplatz();
            for (was, laut) in [("babble", 0.4), ("babble", 0.3), ("mugs", 0.25)] {
                let (w, r) = (self.zufall() * std::f32::consts::TAU, 3. + 6. * self.zufall());
                quellen.push((was, [o[0] + r * w.sin(), o[1] + r * w.cos()], laut));
            }
        }
        for g in welt.vieh.bulle.iter().map(|b| &b.gang).chain(welt.vieh.kaelber.iter().map(|k| &k.gang)).filter(|g| regeln::abstand(g.ort, mitte) < 42.) {
            quellen.push((if g.tempo > 0. { "hoof" } else { "cow" }, g.ort, 0.3));
        }
        if quellen.is_empty() {
            return;
        }
        let (was, ort, laut) = quellen[(self.zufall() * quellen.len() as f32) as usize % quellen.len()];
        // The animals sleep at night.
        if (h < 5.5 || h > 21.) && matches!(was, "sheep" | "flockBell" | "cow" | "pig" | "hen") {
            return;
        }
        self.bei(was, Vector3::new(ort[0], welt.land.y(ort) + 1.5, ort[1]), laut);
    }
    pub fn zeige(&mut self, welt: &Welt, haeuser: &crate::haeuser::Haeuser, (wetter, brise): (landschaft::Wetter, f32), kamera: &Kamera, schlaege: &[Schlag], tempo: f32, dt: f32) {
        for s in &mut self.stimmen {
            if s.rest > 0. {
                s.rest -= dt;
                if s.rest <= 0. {
                    s.knoten.stop();
                }
            }
        }
        for (k, rest) in [(&mut self.knoepfe, &mut self.knopf_rest), (&mut self.rufe, &mut self.ruf_rest)] {
            if *rest > 0. {
                *rest -= dt;
                if *rest <= 0. {
                    k.stop();
                }
            }
        }
        self.schnee = wetter.schnee;
        self.hoere(welt, haeuser, kamera, dt);
        self.eben.tick(dt);
        self.seit_jubel += dt;
        self.eifer *= (-dt / 1.5).exp();
        for s in schlaege {
            if s.was == "jubel" {
                self.eifer += 1.;
                if self.eifer >= MENGE && self.seit_jubel > MENGENPAUSE {
                    self.bei("hurray", s.ort, 0.3);
                }
                continue;
            }
            if s.ort.distance_squared_to(self.ohr.get_position()) > WEITE * WEITE {
                continue;
            }
            let (was, laut) = match s.was {
                "glocke" => ("bell", 1.),
                "axt" => ("chop", 0.9),
                "spalten" => ("chop", 0.7),
                "saege" => ("saw", 0.4),
                "hammer" | "stemmen" => ("hammer", 0.7),
                "amboss" | "amboss_matt" => ("anvil", 0.55),
                "stein" => ("stone", 0.4),
                "fels" | "abbruch" => (["stoneCut", "stone"][(self.zufall() * 1.6) as usize % 2], 0.45),
                "balg" => ("bellows", 0.45),
                "zisch" => ("quench", 0.6),
                "loescht" => ("quench", 0.9),
                "dreschen" | "gabel" => ("swipe", 0.35),
                "flegel" => ("thud", 0.3),
                "webt" => ("thud", 0.12),
                "haspel" => ("creak", 0.22),
                "leisten" => ("hammer", 0.18),
                "teig" => ("dough", 0.35),
                "maische" => ("mash", 0.3),
                "schieber" => ("oven", 0.3),
                "kelle" => ("splash", 0.18),
                "spaten" => ("coal", 0.25),
                "schippe" => ("coal", 0.18),
                "eis" => ("stoneCut", 0.4),
                "plumps" => ("thud", 0.35),
                "huhn" => ("hen", 0.35),
                "hund" => ("dog", 0.6),
                "gaense" => ("geese", 0.5),
                "hieb" => ("swipe", 0.5),
                "stroh" => ("swipe", 0.3),
                "bogen" => ("arrow", 0.7),
                "boden" => ("boltHit", 0.3),
                "pfeil" => ("boltHit", 0.7),
                "wasser" => ("splash", 0.25),
                "schild_holz" => ("shield", 0.85),
                "schild_eisen" | "schild_feuer" => ("sword", 0.8),
                // The blade finds nothing: only the air is heard.
                "vorbei" => ("swipe", 0.8),
                "wunde" => ("boltHit", 0.9),
                "ausfall" => ("thud", 0.07),
                "sturz" => ("thud", 0.7),
                "klirrt" => (["clunk", "sword"][(self.zufall() * 1.4) as usize % 2], 0.3),
                "baum" => ("thud", 1.),
                "ramme" => ("thud", 1.3),
                "torstoss" => ("creak", 0.9),
                "torknarrt" => ("creak", 0.45),
                "torzu" => ("thud", 0.6),
                "torbruch" => ("thud", 1.6),
                "eimer" => ("splash", 0.3),
                "platsch" => ("splash", 0.35),
                "guss" => ("splash", 0.9),
                "sichel" | "besen" => ("swipe", 0.12),
                "ruf" => ("babble", 0.6),
                "muenze" => ("coins", 0.3),
                _ => continue,
            };
            if self.eben.hoerbar(was, tempo) {
                if s.was == "torbruch" && tempo <= 1. {
                    self.bei("creak", s.ort, 1.4);
                }
                if was == "bell" {
                    // Cast bronze has one pitch.
                    self.ton_bei(was, s.ort, laut, 1.);
                } else {
                    self.bei(was, s.ort, laut);
                }
            }
        }
        // The valley: what is loud depends on hour, season, weather and height.
        let b = kamera.ist;
        let (auf, ab) = welt.sonne();
        let h = welt.stunde();
        let nacht = ((auf - h).max(h - ab) / 1.2 + 0.4).clamp(0., 1.);
        let frueh = (1. - ((h - auf - 0.7) / 1.6).abs()).clamp(0., 1.);
        let hoch = ((b.weit - 12.) / 90.).clamp(0., 1.);
        let j = welt.jahreszeit() as usize;
        let gang = welt.jahresgang();
        let wald = (welt.land.baeume.iter().filter(|x| regeln::abstand(x.ort, [b.x, b.z]) < 26.).count() as f32 / 40.).min(1.);
        let wasser = (0..16).filter(|k| welt.land.nass([b.x + 18. * (*k as f32 * 0.39).sin(), b.z + 18. * (*k as f32 * 0.39).cos()])).count() as f32 / 16.;
        // A brook is heard before it is seen, but only close by.
        let bach = welt.land.laeufe.iter().flatten().map(|q| regeln::abstand([q[0], q[1]], [b.x, b.z])).fold(99., f32::min);
        let bach = bach.min(welt.land.wesen.zum_fluss([b.x, b.z]).max(0.));
        let bach = (1. - bach / 20.).max(0.) * (1. - hoch) * (1. - wetter.schnee);
        let markt = welt.haendler.iter().any(|h| h.da) && regeln::abstand(welt.bau(welt.marktort()).map_or([0.; 2], |b| b.ort), [b.x, b.z]) < 40.
            || welt.feiert().is_some() && regeln::abstand(welt.festplatz(), [b.x, b.z]) < 40.;
        // The great choir from March to June, then they moult, and in winter only the tits are left.
        let leben = kurve(&[0.6, 0.85, 1., 1., 1., 0.85, 0.6, 0.45, 0.4, 0.35, 0.28, 0.15, 0.06, 0.05, 0.06, 0.2], welt.uhr()) * (1. - 0.7 * hoch);
        let still = if tempo == 0. { 0.5 } else { 1. };
        for (n, k, ist) in &mut self.betten {
            let soll = still
                * match *n {
                    // It swells with every gust that goes over the place one looks at.
                    "wind" => (0.05 + 0.07 * hoch) * (0.45 + 0.9 * brise).min(1.7),
                    "gale" => 0.075 * ((brise - 0.9) / 1.3).clamp(0., 1.) + 0.02 * wetter.schnee,
                    "leaves" => 0.1 * (0.5 + 0.8 * brise).min(1.7) * wald * kurve(&[0., 0.3, 0.7, 0.8, 0.8, 0.8, 0.8, 0.8, 0.9, 1., 1., 0.6, 0., 0., 0., 0.], welt.uhr()),
                    "dawn" | "birds" if crate::auftritt::morgenruhe() => 0.,
                    "dawn" => 0.1 * frueh * leben,
                    "birds" => 0.08 * (1. - nacht) * (1. - frueh) * leben * (0.45 + 0.55 * wald) * (1. - 0.8 * wetter.regen),
                    "crickets" => {
                        0.075 * (nacht * 1.4 - 0.3).clamp(0., 1.) * kurve(&[0., 0., 0., 0.35, 0.8, 1., 1., 1., 0.8, 0.35, 0., 0., 0., 0., 0., 0.], welt.uhr()) * (1. - wetter.regen)
                    }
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
                k.set_volume_db(db(*ist * 3.4));
            }
        }
        // Hens live in occupied houses, farms and ox sheds (tiere::bestand).
        // Take the nearest yard, preferring a farm when it is only a little further.
        if let Some(hahn) = &mut self.hahn
            && hahn.faellig(welt.tag(), h, auf, tempo)
        {
            let ohr = self.ohr.get_position();
            let hof = welt
                .bauten
                .iter()
                .filter(|b| b.fertig() && (matches!(b.art, Art::Bauernhof | Art::Ochsenstall) || b.art == Art::Wohnhaus && welt.haushalte.iter().any(|h| h.haus == Some(b.id))))
                .map(|b| {
                    let ort = Vector3::new(b.ort[0], welt.land.y(b.ort) + 2.1, b.ort[1]);
                    (ort, ort.distance_to(ohr) + if b.art == Art::Bauernhof { 0. } else { 8. })
                })
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((ort, _)) = hof {
                hahn.zuletzt = Some(welt.tag());
                self.ton_bei("rooster", ort, 1.2, 1.);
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
                if (um(4, 16)..um(6, 10)).contains(&gang) && z < 0.4 {
                    "nightingale"
                } else if j == 3 && z < if heult { 0.75 } else { 0.2 } {
                    "howl"
                } else {
                    "owl"
                }
            } else {
                match (j, (z * 4.) as i32) {
                    (3, _) | (2, 0..=2) => "crow",
                    (_, 3) => "woodpecker",
                    // Nobody sings in the rain.
                    _ if wetter.regen > 0.4 => "crow",
                    (_, 0 | 1) if gang < um(7, 16) => "blackbird",
                    _ => "songbird",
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
        let ruf = welt.ausrufer().filter(|m| m.haltung == regeln::leute::Haltung::Laeuten);
        if let Some(m) = ruf.filter(|m| Some(m.id) != self.ausruf) {
            self.bei("bell", Vector3::new(m.ort[0], welt.land.y(m.ort) + 1.6, m.ort[1]), 0.8);
        }
        self.ausruf = ruf.map(|m| m.id);
        // The bell of the castle at noon and in the evening.
        if h as i32 != self.stunde {
            self.stunde = h as i32;
            // The market is opened and closed by a bell: whoever is at the rope of the tower rings it, that one sounds as it swings.
            // Else the church strikes, else the small one on the market, which stands there only as long as there is no bigger one.
            let turm = welt.glockenlaeuter().is_some();
            let markt = welt.bauten.iter().find(|m| m.art == Art::Marktplatz && m.fertig() && matches!(self.stunde, 8 | 17)).filter(|_| !turm);
            if let Some(m) = markt {
                let kirche = welt.kirche().filter(|b| b.fertig()).map(|b| (b.welt([0., 7.6]), 12., 1.));
                if let Some((o, y, laut)) = kirche.or_else(|| (!welt.hat(Art::Glockenturm)).then(|| (m.welt([7.8, -7.6]), 3., 0.7))) {
                    self.bei("bell", Vector3::new(o[0], y, o[1]), laut);
                }
            }
            if (self.stunde == 12 || self.stunde == 18) && !welt.laeutet() {
                // From the turret on the church, once it is there: one sees it swing. The castle leaves it to the tower.
                let dach = welt.kirche().filter(|b| b.steht(regeln::kirche::Abschnitt::Dach)).map(|b| b.welt([0., -3.2]));
                let burg = || welt.bauten.iter().find(|b| b.art == Art::Burg && !turm).map(|b| b.ort);
                if let Some(o) = dach.or_else(burg) {
                    self.bei("bellSmall", Vector3::new(o[0], 14., o[1]), 0.8);
                }
            }
        }
        // The two big ones of the church, each with its own beat, so that they never quite agree.
        if let Some(b) = welt.kirche().filter(|_| welt.laeutet()) {
            let o = b.welt([0., 7.6]);
            for (k, (hoehe, laut)) in [(0.7, 1.), (0.94, 0.7)].into_iter().enumerate() {
                self.laeuten[k] -= dt;
                if self.laeuten[k] < 0. {
                    self.laeuten[k] += crate::kirche::schlaege(k).1;
                    self.ton_bei("bell", Vector3::new(o[0], 13., o[1]), laut, hoehe);
                }
            }
        } else {
            self.laeuten = [0, 1].map(|k| crate::kirche::schlaege(k).0);
        }
        // The storm bell, struck in a hurry.
        if self.sturm.0 > 0 {
            self.sturm.1 -= dt;
            if self.sturm.1 < 0. {
                self.sturm = (self.sturm.0 - 1, if self.sturm.0 % 2 == 0 { 0.34 } else { 0.46 });
                // From the watchtower, where one sees it swing.
                let turm = welt.bauten.iter().find(|b| b.art == Art::Wachturm && b.fertig());
                if let Some(b) = turm.or(welt.bauten.first()) {
                    let hoehe = if self.sturm.0 % 2 == 0 { 1. } else { 1.12 };
                    self.ton_bei("bellSmall", Vector3::new(b.ort[0], 12., b.ort[1]), 1., hoehe);
                }
            }
        }
        // Robbers in the valley: the horn from the tower.
        let r = welt
            .leute
            .iter()
            .filter(|m| matches!(m.rolle, regeln::leute::Rolle::Raeuber(_)) && m.tot().is_none() && !welt.ist_dieb(m) && regeln::abstand(m.ort, regeln::hof::PLATZ) < 70.)
            .count();
        if r > 0 && self.raeuber == 0 {
            if let Some(t) = welt.bauten.iter().find(|b| b.art == Art::Wachturm && b.fertig()) {
                self.bei("horn", Vector3::new(t.ort[0], 9., t.ort[1]), 1.);
            }
        }
        self.raeuber = r;
        self.folge.spiele(&mut self.musik, welt, dt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rufe_brauchen_bei_jedem_tempo_gleich_viel_zeit() {
        let rufe = |tempo: usize, abstand: f32| {
            let mut p = Schlagpause::default();
            (0..600 * tempo)
                .filter(|_| {
                    p.tick(abstand / tempo as f32);
                    p.hoerbar("babble", tempo as f32)
                })
                .count()
        };
        for tempo in [1, 2, 4] {
            assert_eq!(rufe(tempo, 12.), 600);
            assert!((8..=10).contains(&rufe(tempo, 1. / 30.)));
        }
        let mut p = Schlagpause::default();
        assert!(p.hoerbar("dog", 1.));
        assert!(!p.hoerbar("hen", 4.));
        p.tick(0.3);
        assert!(p.hoerbar("hen", 4.));
        assert!(!p.hoerbar("dog", 4.));
    }
    #[test]
    fn im_eiltempo_schlagen_nicht_alle_auf_einmal() {
        let mut p = Schlagpause::default();
        assert!(p.hoerbar("hammer", 4.));
        assert!(!p.hoerbar("sword", 4.));
        p.tick(0.1);
        assert!(p.hoerbar("sword", 4.));
        p.tick(0.1);
        assert!(!p.hoerbar("hammer", 4.));
        assert!(p.hoerbar("bell", 4.));
        p.tick(0.3);
        assert!(p.hoerbar("hammer", 4.));
        assert!(p.hoerbar("hammer", 1.));
    }
    fn haus(x: f32, z: f32) -> Klotz {
        Klotz { nach_innen: Transform3D::new(Basis::IDENTITY, Vector3::new(-x, 0., -z)), halb: Vector2::new(3., 3.), hoch: 6. }
    }
    #[test]
    fn haeuser_daempfen_und_gassen_hallen() {
        let ohr = Vector3::new(0., 4., 0.);
        let dorf = [haus(10., 0.)];
        assert_eq!(gedaempft(&dorf, Vector3::new(0., 1.3, 20.), ohr), 0.);
        assert!(gedaempft(&dorf, Vector3::new(20., 1.3, 0.), ohr) > 0.6, "hinter dem Haus");
        assert!(gedaempft(&dorf, Vector3::new(10., 1.3, 0.), ohr) == 0., "wer drin arbeitet, ist zu hören");
        assert!(gedaempft(&dorf, Vector3::new(20., 1.3, 0.), Vector3::new(0., 40., 0.)) < 0.05, "von oben ist der Weg frei");
        let gasse: Vec<Klotz> = (-2..=2).flat_map(|k| [haus(-5., k as f32 * 6.), haus(5., k as f32 * 6.)]).collect();
        let (offen, eng) = (umbaut(&gasse, Vector3::new(60., 1., 0.)), umbaut(&gasse, Vector3::new(0., 1., 0.)));
        assert!(offen == 0. && eng > 0.6, "{offen} {eng}");
        assert_eq!((raum("hammer", offen, 0.), raum("hammer", eng, 0.), raum("bell", eng, 0.)), ("Frei", "Hof", "Tal"));
    }
    #[test]
    fn das_ohr_kommt_mit_der_kamera_herunter() {
        let ziel = Vector3::ZERO;
        let weit = |m: f32| ohr(ziel, Vector3::new(0., 0.6, 0.8) * m).length();
        assert!((weit(10.) - 2.5).abs() < 0.01 && weit(45.) > 11. && weit(45.) < 13. && weit(150.) < 44.);
    }
    /// Whatever the code asks for by name has to lie in the book of cuts.
    #[test]
    fn jeder_klang_ist_da() {
        let buch: Buch = {
            // The server that runs the checks has the sources only.
            let Ok(t) = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../godot/klang/sounds.json")) else { return };
            serde_json::from_str(&t).unwrap()
        };
        for quelle in [include_str!("lib.rs"), include_str!("ton.rs"), include_str!("auftritt.rs")] {
            for ruf in [".bei(\"", ".klick(\""] {
                for rest in quelle.split(ruf).skip(1) {
                    let was = rest.split('"').next().unwrap();
                    assert!(was.contains(',') || was.is_empty() || buch.shots.contains_key(was), "{was} fehlt");
                }
            }
        }
    }

    #[test]
    fn dem_hahn_genuegt_ein_ruf_bei_sonnenaufgang() {
        for tempo in [1., 2., 4.] {
            let mut hahn = Morgenruf::default();
            assert!(!hahn.faellig(0, 6.1, 6., tempo));
            let mut tage = vec![];
            for tag in 1..=6 {
                let auf = 7. - tag as f32 * 0.3;
                assert!(!hahn.faellig(tag, auf - 0.1, auf, tempo));
                if hahn.faellig(tag, auf, auf, tempo) {
                    tage.push(tag);
                    hahn.zuletzt = Some(tag);
                }
                assert!(!hahn.faellig(tag, auf + 0.01, auf, tempo));
                assert!(!hahn.faellig(tag, auf - 0.01, auf, tempo));
                assert!(!hahn.faellig(tag, auf + 0.02, auf, tempo));
            }
            assert_eq!(tage, if tempo == 1. { vec![1, 2, 3, 4, 5, 6] } else { vec![1, 3, 5] });
        }
    }
}
