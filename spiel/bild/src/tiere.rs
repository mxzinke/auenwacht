//! Beasts. They belong to the picture, not to the rules, but each has its reasons:
//! hunger, rest, shyness, curiosity, and the evening that calls them home.
use crate::blickfeld::Blickfeld;
use crate::formen::sicht;
use crate::leute::Schlag;
use godot::classes::animation::LoopMode;
use godot::classes::animation_mixer::AnimationCallbackModeProcess;
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::*;
use godot::prelude::*;
use regeln::gespann::Schirr;
use regeln::leute::{Fuhre, Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use regeln::natur::Natur;
use regeln::{Art, Ort, Ware, Welt, abstand};
use std::collections::HashMap;

mod vieh;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Sorte {
    Huhn,
    Hund,
    Katze,
    Schaf,
    Schwein,
    Ochse,
    Reh,
    Kraehe,
    /// Only ever comes for a story.
    Fuchs,
}
/// From the hand on the rope to the middle of the ox. Its nose is 1.7 m ahead of that.
const STRICK: f32 = regeln::STRICK;
impl Sorte {
    const ALLE: [Sorte; 9] = [Sorte::Huhn, Sorte::Hund, Sorte::Katze, Sorte::Schaf, Sorte::Schwein, Sorte::Ochse, Sorte::Reh, Sorte::Kraehe, Sorte::Fuchs];
    fn name(self) -> &'static str {
        ["huhn", "hund", "katze", "schaf", "schwein", "ochse", "reh", "kraehe", "fuchs"][self as usize]
    }
    /// Metres from the ground to the back of the head, for a crow from wing to wing.
    fn hoch(self) -> f32 {
        [0.45, 0.65, 0.4, 0.85, 0.8, 1.5, 1.1, 0.7, 0.5][self as usize]
    }
    /// Metres a second of the two ways to move, as the feet are drawn.
    fn tempo(self) -> (f32, f32) {
        [(0.49452, 1.45), (0.75257, 3.26424), (0.37596, 1.6), (0.76192, 1.5), (0.63977, 1.4), (0.93719, 0.93719), (1.28578, 6.14), (0.72174, 4.42105), (0.60067, 2.53643)]
            [self as usize]
    }
}
/// What sets one apart from its kind: the cock among the hens, the young, the buck.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Wuchs {
    Gross,
    Mann,
    Jung,
}
impl Wuchs {
    const ALLE: [Wuchs; 3] = [Wuchs::Gross, Wuchs::Mann, Wuchs::Jung];
    fn von(sorte: Sorte, hof: Option<Art>, nr: u32) -> Self {
        match (sorte, hof) {
            (Sorte::Huhn, Some(Art::Bauernhof)) if nr == 0 => Wuchs::Mann,
            (Sorte::Reh, _) if nr % 3 == 0 => Wuchs::Mann,
            (Sorte::Huhn, _) if nr >= KUEKEN => Wuchs::Jung,
            (Sorte::Schaf, _) if nr >= LAMM => Wuchs::Jung,
            (Sorte::Schwein, _) if nr >= FERKEL => Wuchs::Jung,
            _ => Wuchs::Gross,
        }
    }
    /// Name of its meshes in tiere.glb; empty for the plain ones.
    fn name(self, sorte: Sorte) -> &'static str {
        match (self, sorte) {
            (Wuchs::Mann, Sorte::Huhn) => "hahn",
            (Wuchs::Mann, Sorte::Reh) => "bock",
            (Wuchs::Jung, Sorte::Huhn) => "kueken",
            (Wuchs::Jung, Sorte::Schaf) => "lamm",
            (Wuchs::Jung, Sorte::Schwein) => "ferkel",
            _ => "",
        }
    }
    fn mass(self, sorte: Sorte) -> f32 {
        match (self, sorte) {
            (Wuchs::Jung, Sorte::Huhn) => 0.40,
            (Wuchs::Jung, Sorte::Schwein) => 0.44,
            (Wuchs::Jung, _) => 0.58,
            (Wuchs::Mann, Sorte::Huhn) => 1.12,
            _ => 1.,
        }
    }
}
/// Where the water stands on a pasture.
const TROG: Ort = [3.756, 3.583];
// From this number on they are the young of the house.
const KUEKEN: u32 = 6;
const LAMM: u32 = 6;
const FERKEL: u32 = 2;
/// Dye of the coat and of the markings, as factors on the paint. The first is the commonest.
fn faerbung(sorte: Sorte, wuchs: Wuchs, los: u32) -> [[f32; 3]; 2] {
    const HELL: [f32; 3] = [1., 0.95, 0.87];
    let v: &[[[f32; 3]; 2]] = match (sorte, wuchs) {
        (Sorte::Huhn, Wuchs::Jung) => &[[[1.; 3]; 2], [[1.; 3], [0.72, 0.58, 0.44]]],
        (Sorte::Huhn, Wuchs::Mann) => &[[[0.55, 0.15, 0.05], [1.; 3]]],
        (Sorte::Huhn, _) => {
            &[[[0.62, 0.21, 0.06], [1.; 3]], [[1.05, 0.98, 0.84], [1.; 3]], [[0.34, 0.12, 0.045], [1.; 3]], [[0.085, 0.082, 0.085], [1.; 3]], [[0.78, 0.44, 0.15], [1.; 3]]]
        }
        (Sorte::Hund, _) => {
            &[[[0.62, 0.33, 0.14], HELL], [[0.12, 0.10, 0.09], HELL], [[0.86, 0.62, 0.34], HELL], [[0.40, 0.36, 0.33], HELL], [[0.36, 0.15, 0.06], [0.95, 0.72, 0.46]]]
        }
        (Sorte::Katze, _) => &[[[0.46, 0.36, 0.27], HELL], [[0.86, 0.40, 0.12], HELL], [[0.40, 0.42, 0.45], [1.; 3]], [[0.10, 0.09, 0.09], [1.; 3]], [[0.95, 0.80, 0.60], HELL]],
        (Sorte::Schaf, _) => &[
            [[1.; 3], [1.; 3]],
            [[1., 0.97, 0.90], [0.20, 0.155, 0.13]],
            [[0.98, 0.93, 0.82], [0.92, 0.80, 0.66]],
            [[1.; 3], [0.13, 0.11, 0.105]],
            [[0.46, 0.33, 0.23], [0.26, 0.17, 0.12]],
        ],
        (Sorte::Schwein, Wuchs::Jung) => &[[[0.50, 0.27, 0.13], [1., 0.86, 0.66]], [[0.40, 0.21, 0.10], [1., 0.82, 0.60]], [[0.64, 0.38, 0.20], [1., 0.90, 0.74]]],
        (Sorte::Schwein, _) => &[[[0.27, 0.14, 0.075], [1., 0.9, 0.82]], [[0.10, 0.088, 0.085], [1., 0.88, 0.80]], [[0.52, 0.26, 0.11], [1., 0.92, 0.82]]],
        (Sorte::Ochse, _) => &[[[0.36, 0.115, 0.045], HELL], [[0.12, 0.075, 0.055], HELL], [[0.62, 0.36, 0.15], HELL]],
        (Sorte::Reh, _) => &[[[0.44, 0.215, 0.098], HELL], [[0.36, 0.19, 0.10], HELL]],
        (Sorte::Fuchs, _) => &[[[0.66, 0.225, 0.055], [1., 0.97, 0.92]]],
        (Sorte::Kraehe, _) => &[[[0.055, 0.058, 0.075], [1.; 3]], [[0.055, 0.058, 0.075], [1.; 3]], [[0.40, 0.41, 0.44], [1.; 3]]],
    };
    v[los as usize % v.len()]
}
#[derive(Clone, Copy)]
struct Futter {
    stand: Ort,
    blick: f32,
    ding: Option<(&'static str, Ort)>,
}

struct Hunger {
    wert: f32,
    platz: Option<Futter>,
    weg: Vec<Ort>,
    pause: f32,
}
impl Hunger {
    fn neu(sorte: Sorte, heim: u32, nr: u32) -> Self {
        // Stagger the first meal without disturbing the flock's random stream.
        let teil = (heim.wrapping_mul(337).wrapping_add(nr * 593 + sorte as u32 * 157)) % 997;
        Self { wert: teil as f32 * 0.00081, platz: None, weg: vec![], pause: 0. }
    }
    fn zeit(&mut self, sorte: Sorte, dt: f32) {
        let mahlzeiten = match sorte {
            Sorte::Hund | Sorte::Katze => 3.,
            Sorte::Schaf | Sorte::Reh | Sorte::Huhn => 9.,
            _ => 5.,
        };
        self.wert = (self.wert + dt * 0.65 * mahlzeiten / regeln::TAG).min(1.);
        self.pause = (self.pause - dt).max(0.);
    }
    fn friss(&mut self, sorte: Sorte, dt: f32) {
        let dauer = match sorte {
            Sorte::Schaf | Sorte::Reh | Sorte::Ochse => 19.,
            Sorte::Huhn | Sorte::Kraehe => 9.,
            _ => 12.,
        };
        self.wert = (self.wert - dt * 0.65 / dauer).max(0.);
        if self.wert <= 0.10 {
            self.platz = None;
            self.weg.clear();
        }
    }
}

/// Who stands in another beast is shoved out of it: the light one gives way, equals share. Metres a second.
fn schub(herde: &[Tier], leute: &[(Ort, f32, Wer, u32, bool)]) -> Vec<Option<Ort>> {
    // Half the length between two circles, their radius, and who yields to whom.
    let leib = |s: Sorte| match s {
        Sorte::Huhn => (0.11, 0.2, 0),
        Sorte::Katze => (0.12, 0.15, 1),
        Sorte::Hund | Sorte::Fuchs => (0.3, 0.2, 2),
        Sorte::Schaf | Sorte::Reh => (0.32, 0.27, 3),
        Sorte::Schwein => (0.36, 0.28, 4),
        Sorte::Ochse => (0.75, 0.45, 5),
        Sorte::Kraehe => (0., 0.12, 0),
    };
    let da: Vec<_> = herde.iter().enumerate().filter(|(_, t)| t.sichtbar && t.hoch <= 0.).map(|(i, t)| (i, t.ort)).collect();
    (0..herde.len())
        .map(|i| {
            let t = &herde[i];
            if !t.sichtbar || t.hoch > 0. {
                return None;
            }
            let leib = |t: &Tier| match (leib(t.sorte), t.wuchs) {
                ((l, r, _), Wuchs::Jung) => (l * t.groesse, r * t.groesse, 0),
                (x, _) => x,
            };
            let (l, r, rang) = leib(t);
            let mut aus = [0f32; 2];
            for &(j, o) in &da {
                if (o[0] - t.ort[0]).abs() > 2.4 || (o[1] - t.ort[1]).abs() > 2.4 || j == i {
                    continue;
                }
                let n = &herde[j];
                let (ln, rn, rangn) = leib(n);
                // Whoever is under way goes round the one that eats or rests.
                let (geht, steht) = (t.ziel.is_some(), n.ziel.is_none());
                if if geht == steht { !geht } else { rang > rangn } {
                    continue;
                }
                // On the very same spot the shoves cancel out: each leaves its own way.
                if abstand(t.ort, n.ort) < 0.05 {
                    aus = [(i as f32 * 2.4).sin(), (i as f32 * 2.4).cos()];
                }
                for (a, b) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)] {
                    let p = [t.ort[0] + a * l * t.blick.sin(), t.ort[1] + a * l * t.blick.cos()];
                    let q = [n.ort[0] + b * ln * n.blick.sin(), n.ort[1] + b * ln * n.blick.cos()];
                    let (d, soll) = (abstand(p, q).max(0.02), (r + rn) * 0.95);
                    if d < soll {
                        let k = (soll - d) * if rang == rangn && geht != steht { 1.5 } else { 3. } / d;
                        aus = [aus[0] + (p[0] - q[0]) * k, aus[1] + (p[1] - q[1]) * k];
                    }
                }
            }
            // People do not get out of the way of a beast, it gets out of theirs.
            let mut eilt = 0.7;
            for (o, ..) in leute.iter().filter(|m| (m.0[0] - t.ort[0]).abs() < 1.6 && (m.0[1] - t.ort[1]).abs() < 1.6) {
                let (s, c) = t.blick.sin_cos();
                let laengs = ((o[0] - t.ort[0]) * s + (o[1] - t.ort[1]) * c).clamp(-l, l);
                let p = [t.ort[0] + laengs * s, t.ort[1] + laengs * c];
                let (d, soll) = (abstand(p, *o), r + 0.2);
                if d < soll {
                    // Astride of it: out to the side.
                    let hin = if d > 0.03 { [(p[0] - o[0]) / d, (p[1] - o[1]) / d] } else { [c, -s] };
                    aus = [aus[0] + hin[0] * (soll - d) * 8., aus[1] + hin[1] * (soll - d) * 8.];
                    eilt = 1.5;
                }
            }
            let w = aus[0].hypot(aus[1]);
            (w > 0.02).then(|| aus.map(|x| x * (eilt / w).min(1.)))
        })
        .collect()
}
/// May a beast step from where it is to there? Out of a spot that is shut on the map of ways it may, but not into a wall.
fn tritt(welt: &Welt, t: &Tier, nach: Ort) -> bool {
    let rand = match t.sorte {
        Sorte::Huhn | Sorte::Katze => 0.15,
        _ => 0.5 * t.groesse,
    };
    let wand = || welt.bauten.iter().any(|b| b.fertig() && !b.art.offen() && !b.art.reihe() && b.drin(nach, rand) && abstand(b.ort, nach) < abstand(b.ort, t.ort));
    welt.karte_frei(nach) || !welt.karte_frei(t.ort) && !wand()
}
/// The door is the way of the people: animals keep to its other side.
fn neben_der_tuer(b: &regeln::Bau) -> f32 {
    let (t, m) = (b.tuer(), b.ort);
    let (s, c) = b.dreh.sin_cos();
    if (t[0] - m[0]) * c - (t[1] - m[1]) * s > 0. { -1. } else { 1. }
}
/// Where hens and dog spend the night: at coop or kennel, else against the wall beside the door.
fn nachtlager(welt: &Welt, b: &regeln::Bau, sorte: Sorte, nr: u32) -> Ort {
    let q = (nr % 4) as f32 * 0.42 - 0.63;
    let heim = if sorte == Sorte::Hund { regeln::hof::Zeug::Hundehuette } else { regeln::hof::Zeug::Huehnerstall };
    let vor = |s: &regeln::hof::Stueck, x: f32| (4..18).map(|k| s.welt([x, s.was.mass()[1] / 2. + k as f32 * 0.1])).find(|&p| welt.karte_frei(p));
    let eigen = |b: &regeln::Bau| welt.hof(b).into_iter().find(|s| s.was == heim);
    // Hens without a coop of their own go to the neighbours'.
    let nachbar = || {
        let mut v: Vec<_> = welt.bauten.iter().filter(|n| sorte == Sorte::Huhn && matches!(n.art, Art::Wohnhaus | Art::Bauernhof) && abstand(n.ort, b.ort) < 32.).collect();
        v.sort_by(|p, q| abstand(p.ort, b.ort).total_cmp(&abstand(q.ort, b.ort)));
        v.into_iter().find_map(eigen)
    };
    match eigen(b).or_else(nachbar).and_then(|s| vor(&s, if sorte == Sorte::Hund { 0.35 } else { q })) {
        Some(p) => p,
        None => b.welt([neben_der_tuer(b) * 1.3 + q, b.art.plan().mass[1] * 0.5 + 0.75]),
    }
}
// Stand behind the muzzle. Both pigs share a trough.
fn am_haus(sorte: Sorte, b: &regeln::Bau, nr: u32, groesse: f32) -> Option<Futter> {
    let vorn = b.art.plan().mass[1] * 0.5;
    let (ding, x, z, weite) = match sorte {
        Sorte::Schwein if nr >= FERKEL => return None,
        Sorte::Schwein => ("futtertrog", -2.9, vorn + 1.75, 0.655),
        Sorte::Hund => ("napf", if b.art == Art::Bauernhof { 0.75 } else { neben_der_tuer(b) * 0.36 }, vorn + 1.53, 0.50),
        Sorte::Katze => ("fischrest", neben_der_tuer(b) * 1.45, vorn + 1.38, 0.235),
        Sorte::Ochse => return Some(Futter { stand: b.welt([-0.53, -0.21]), blick: b.dreh + std::f32::consts::PI + 0.355, ding: None }),
        _ => return None,
    };
    let seite = if sorte == Sorte::Schwein { nr as f32 * 0.92 - 0.46 } else { 0. };
    Some(Futter { stand: b.welt([x + seite, z + weite * groesse]), blick: b.dreh + std::f32::consts::PI, ding: (nr == 0).then(|| (ding, b.welt([x, z]))) })
}

fn futterplatz(welt: &Welt, t: &Tier) -> Option<Futter> {
    let ort = t.ort;
    let platz = |stand| Some(Futter { stand, blick: t.blick, ding: None });
    match t.sorte {
        Sorte::Schaf => {
            let b = welt.bau(t.heim)?;
            // Nobody grazes on snow: round the hay, or wait until some is brought.
            if !Natur::Weidegras.zeit_im_jahr(welt.zeit) {
                let (s, c) = ((t.nr % 8) as f32 * 0.785 + 0.2).sin_cos();
                let [x, z] = regeln::tenne::HEUPLATZ;
                let (heu, stand) = (b.welt([x, z]), b.welt([x + 1.45 * s, z + 1.45 * c]));
                return welt.heu_liegt(b).then(|| Futter { stand, blick: (heu[0] - stand[0]).atan2(heu[1] - stand[1]), ding: None });
            }
            platz(if b.drin(ort, -0.45) { ort } else { b.welt([2., -2.]) })
        }
        Sorte::Huhn => {
            let b = welt.bau(t.heim)?;
            let z = b.art.plan().mass[1] * 0.5;
            (0..10).map(|i| b.welt([((t.nr + i) % 5) as f32 * 0.91 - 1.82, z + 2.35 + (i / 5) as f32])).find(|&p| welt.karte_frei(p)).and_then(platz)
        }
        Sorte::Reh => (welt.karte_frei(ort) && welt.bauten.iter().all(|b| abstand(b.ort, ort) > 20.)).then(|| platz(ort)).flatten(),
        Sorte::Kraehe => {
            let feld = welt.bauten.iter().filter(|b| b.art == Art::Acker && b.fertig()).min_by(|a, b| abstand(ort, a.ort).total_cmp(&abstand(ort, b.ort)));
            platz(feld.map_or(ort, |b| b.welt([((t.nr * 3) % 7) as f32 - 3., (t.nr % 5) as f32 - 2.])))
        }
        _ => am_haus(t.sorte, welt.bau(t.heim)?, t.nr, t.groesse),
    }
}

/// The nearest person who does something an animal is curious about.
fn reiz(welt: &Welt, ort: Ort, weit: f32, was: impl Fn(&Mensch) -> bool) -> Option<Ort> {
    let nah = welt.leute.iter().filter(|m| m.drin.is_none() && m.tot.is_none() && abstand(m.ort, ort) < weit && was(m));
    nah.map(|m| m.ort).min_by(|a, b| abstand(*a, ort).total_cmp(&abstand(*b, ort)))
}
fn gerade(von: Ort, ziel: Ort, frei: impl Fn(Ort) -> bool) -> bool {
    let n = (abstand(von, ziel) * 3.).ceil() as usize;
    (1..=n).all(|i| {
        let q = i as f32 / n as f32;
        frei([von[0] + (ziel[0] - von[0]) * q, von[1] + (ziel[1] - von[1]) * q])
    })
}
// Only look for a detour when the direct return is blocked.
fn futterweg(von: Ort, ziel: Ort, frei: impl Fn(Ort) -> bool) -> Vec<Ort> {
    if gerade(von, ziel, &frei) {
        return vec![ziel];
    }
    let (Some(start), Some(ende)) = (regeln::Land::feld(von), regeln::Land::feld(ziel)) else { return vec![] };
    // Where each spot was reached from. Several beasts get hungry in the same picture, and a table with hashing took milliseconds each.
    const LEER: u32 = u32::MAX;
    let mut her = vec![LEER; regeln::land::N * regeln::land::N];
    her[start] = start as u32;
    let mut zahl = 1;
    let mut offen = std::collections::VecDeque::from([start]);
    while let Some(i) = offen.pop_front() {
        if i == ende {
            let mut weg = vec![ziel];
            let mut j = her[i] as usize;
            while j != start {
                weg.push(regeln::Land::ort(j));
                j = her[j] as usize;
            }
            return weg;
        }
        if zahl > 4096 {
            break;
        }
        let [x, z] = regeln::Land::ort(i);
        for p in [[x + 1., z], [x - 1., z], [x, z + 1.], [x, z - 1.]] {
            let Some(j) = regeln::Land::feld(p) else { continue };
            if her[j] == LEER && frei(p) {
                her[j] = i as u32;
                zahl += 1;
                offen.push_back(j);
            }
        }
    }
    vec![]
}

struct Tier {
    hunger: Hunger,
    napf: Option<Gd<MeshInstance3D>>,
    flug: f32,
    sorte: Sorte,
    wuchs: Wuchs,
    /// The house it belongs to, 0 for the wild ones.
    heim: u32,
    knoten: Gd<Node3D>,
    spieler: Gd<AnimationPlayer>,
    gestell: Gd<Skeleton3D>,
    ort: Ort,
    hoch: f32,
    blick: f32,
    ziel: Option<Ort>,
    flattert: bool,
    eilig: bool,
    clip: &'static str,
    /// Seconds until it thinks again.
    noch: f32,
    schreck: f32,
    sichtbar: bool,
    groesse: f32,
    lage: Option<(Vector3, f32)>,
    steht: Option<(Vector3, f32)>,
    /// Nose up on the way up, nose down on the way down.
    neigt: f32,
    /// Where it last asked, the ground there, and the step of a house.
    grund: Option<(Ort, f32, Option<f32>)>,
    /// How far the movement is behind, and whether it must show now.
    offen: f32,
    frisch: bool,
    nr: u32,
    /// Metres a second just now: it sets out and slows down like a body with weight.
    v: f32,
    /// Shoved aside, metres a second.
    stoss: Ort,
    /// Drawn in this picture.
    zeigt: bool,
    fuesse: Gd<crate::standfuss::Standfuss>,
    /// How thick its coat was drawn last.
    wolle: f32,
}
pub struct Tiere {
    wolle: Vec<(u32, u32, Ort, Ort)>,
    wurzel: Gd<Node3D>,
    vorlagen: HashMap<(Sorte, Wuchs), Gd<Node3D>>,
    /// Where the mothers are, for the young.
    muetter: Vec<(u32, Sorte, Ort)>,
    herde: Vec<Tier>,
    /// Oxen in front of a cart, by who leads them.
    zug: HashMap<u32, Tier>,
    /// Where the last ox was unhitched.
    heimkehr: Option<(Ort, f32)>,
    /// Those in a story, by their number there. The rules lead them.
    gaeste: HashMap<u32, Tier>,
    /// The bull and the calves, their meshes, and who has him on the rope.
    rinder: HashMap<u32, Tier>,
    kaelber: HashMap<String, Gd<ArrayMesh>>,
    am_strick: Option<u32>,
    los: u64,
    /// Metres a second for which each gait is drawn.
    gaenge: HashMap<(Sorte, &'static str), f32>,
    gezaehlt: usize,
    takt: f32,
}
impl Tier {
    /// The coat of a sheep grows through the year and is off after the shears.
    fn scheren(&mut self, welt: &Welt) {
        if self.sorte != Sorte::Schaf || self.wuchs == Wuchs::Jung {
            return;
        }
        let Some(b) = welt.bau(self.heim) else { return };
        let dick = welt.wolle(b, self.nr);
        if (dick - self.wolle).abs() < 0.02 {
            return;
        }
        self.wolle = dick;
        for x in self.knoten.find_children_ex("*").type_("MeshInstance3D").owned(false).done().iter_shared() {
            x.cast::<MeshInstance3D>().set_instance_shader_parameter("wolle", &(0.06 * dick - 0.028).to_variant());
        }
    }
    fn bewege(&mut self, dt: f32, zeigt: bool) {
        self.offen += dt;
        if zeigt && (self.offen != 0. || self.frisch || self.fuesse.is_active() && self.fuesse.bind().dt > 0.) {
            crate::formen::regen(&mut self.spieler, &mut self.gestell, self.offen);
            (self.offen, self.frisch) = (0., false);
        }
    }
}
impl Tier {
    /// Four legs go with the slope: the back lies along the ground under it.
    fn neige(&mut self, welt: &Welt, p: Vector3, eben: bool, feld: &Blickfeld, zeit: f32) -> Basis {
        let soll =
            if eben || self.sorte.hoch() < 0.5 && self.sorte != Sorte::Katze || matches!(self.sorte, Sorte::Kraehe) || !feld.alle && p.distance_squared_to(feld.auge) > 90. * 90. {
                0.
            } else {
                let l = 0.42 * self.sorte.hoch() * self.groesse;
                let (s, c) = self.blick.sin_cos();
                let y = |k: f32| welt.boden_hoehe([p.x + k * s, p.z + k * c]);
                ((y(l) - y(-l)) / (2. * l)).atan().clamp(-0.5, 0.5)
            };
        self.neigt += (soll - self.neigt) * if self.frisch { 1. } else { 1. - (-7. * zeit).exp() };
        let b = Basis::from_axis_angle(Vector3::UP, self.blick) * Basis::from_axis_angle(Vector3::RIGHT, -self.neigt);
        self.fuesse.bind_mut().eben = b.col_b();
        b
    }
    /// Feet stay where they are set down, as far as an eye can follow them.
    fn tritt(&mut self, welt: &Welt, feld: &Blickfeld, dt: f32) {
        let nah = self.zeigt && (feld.alle || self.knoten.get_position().distance_squared_to(feld.auge) < 24. * 24.);
        if self.fuesse.is_active() != nah {
            self.fuesse.set_active(nah);
            self.fuesse.bind_mut().vergiss();
        }
        if nah {
            let mut b = self.fuesse.bind_mut();
            b.an = self.hoch <= 0. && !matches!(self.clip, "liegen" | "fliegen" | "auffliegen" | "flattern" | "geschoren_werden" | "fliehen");
            b.geht = matches!(self.clip, "gehen" | "traben" | "rennen") && self.v > 0.35 * self.sorte.tempo().0;
            b.dt += dt;
            let o = self.knoten.get_position();
            b.auf(|p| welt.boden_hoehe(p), o);
        }
    }
}
// One of each kind, for every village the same.
thread_local!(static VORLAGEN: std::cell::RefCell<Option<HashMap<(Sorte, Wuchs), Gd<Node3D>>>> = const { std::cell::RefCell::new(None) });
pub fn vergiss() {
    for (_, k) in VORLAGEN.take().into_iter().flatten() {
        k.free();
    }
}
fn gaenge() -> HashMap<(Sorte, &'static str), f32> {
    let buch: serde_json::Value = serde_json::from_str(&FileAccess::get_file_as_string("res://leute/tiere.json").to_string()).unwrap_or_default();
    let tempo = |s: Sorte, c: &str| buch["clips"][format!("{}_{c}", s.name())]["tempo"].as_f64().filter(|t| *t > 0.);
    Sorte::ALLE.into_iter().flat_map(|s| ["gehen", "traben", "rennen", "fliehen"].map(|c| (s, c))).filter_map(|(s, c)| Some(((s, c), tempo(s, c)? as f32))).collect()
}
fn vorlagen() -> HashMap<(Sorte, Wuchs), Gd<Node3D>> {
    let mut aus = HashMap::new();
    let mut stoffe: HashMap<String, Gd<ShaderMaterial>> = HashMap::new();
    let Some(szene) = crate::formen::szene("tiere") else { return aus };
    let mut wache = crate::formen::Wache::default();
    for s in Sorte::ALLE {
        let k = wache.nimm(szene.instantiate_as::<Node3D>());
        landschaft::atem::atme();
        for x in Sorte::ALLE {
            if x != s {
                if let Some(n) = k.try_get_node_as::<Node>(x.name()) {
                    n.free();
                }
            }
        }
        for sp in k.find_children_ex("*").type_("AnimationPlayer").owned(false).done().iter_shared() {
            let mut sp = sp.cast::<AnimationPlayer>();
            let Some(alt) = sp.get_animation_library("") else { continue };
            let mut neu = AnimationLibrary::new_gd();
            for n in alt.get_animation_list().iter_shared().filter(|n| n.to_string().starts_with(s.name())) {
                let Some(mut a) = alt.get_animation(&n).and_then(|a| a.duplicate_resource().try_cast::<Animation>().ok()) else { continue };
                for t in (0..a.get_track_count()).rev() {
                    if !a.track_get_path(t).to_string().starts_with(s.name()) {
                        a.remove_track(t);
                    }
                }
                a.set_loop_mode(if n.to_string().ends_with("auffliegen") { LoopMode::NONE } else { LoopMode::LINEAR });
                let kurz = n.to_string()[s.name().len() + 1..].to_string();
                neu.add_animation(&kurz, &a);
            }
            sp.remove_animation_library("");
            sp.add_animation_library("", &neu);
            sp.set_callback_mode_process(AnimationCallbackModeProcess::MANUAL);
        }
        k.find_children_ex("Pfote").owned(false).done().iter_shared().for_each(|x| x.free());
        crate::formen::gelenke_ruhen(&k);
        let mut netze = vec![];
        for x in k.find_children_ex("*").type_("MeshInstance3D").owned(false).done().iter_shared() {
            let mut x = x.cast::<MeshInstance3D>();
            let l = x.get_name().to_string().rsplit('_').next().and_then(|l| l.parse::<usize>().ok()).unwrap_or(0);
            let gross = matches!(s, Sorte::Ochse | Sorte::Reh | Sorte::Schaf | Sorte::Schwein);
            let weiten = if gross { [(0., 13.), (13., 40.), (40., 260.)] } else { [(0., 8.), (8., 24.), (24., 75.)] };
            let (von, bis) = weiten[l.min(2)];
            sicht(&x, von, bis + 0.3);
            // From close by the plainest mesh throws the shadow; small ones far away need none.
            x.set_cast_shadows_setting(if l == 1 || l == 2 && gross { Wurf::ON } else { Wurf::OFF });
            if let Some(m) = x.get_active_material(0).and_then(|m| m.try_cast::<BaseMaterial3D>().ok()) {
                let stoff = stoffe.entry(m.get_name().to_string()).or_insert_with(|| {
                    let mut f = ShaderMaterial::new_gd();
                    f.set_shader(&load::<Shader>("res://shader/fell.gdshader"));
                    f.set_shader_parameter("tuch", &m.get_texture(base_material_3d::TextureParam::ALBEDO).to_variant());
                    f.set_shader_parameter("relief", &m.get_texture(base_material_3d::TextureParam::NORMAL).to_variant());
                    f
                });
                x.set_material_override(&*stoff);
            }
            if l == 2 {
                let mut w = x.duplicate_node();
                w.set_name(&x.get_name().to_string().replace("_2", "_9"));
                w.set_cast_shadows_setting(Wurf::SHADOWS_ONLY);
                sicht(&w, 0., weiten[0].1 + 0.3);
                x.get_parent().unwrap().add_child(&w);
                netze.push(w);
            }
            netze.push(x);
        }
        // Room for every posture. Else Godot measures each piece on the bones, in every picture.
        if let Some(um) = netze.iter().filter_map(|x| x.get_mesh()).map(|m| m.get_aabb()).reduce(|a, b| a.merge(b)) {
            let um = um.grow(um.size.length() * 0.3);
            netze.iter_mut().for_each(|x| x.set_custom_aabb(um));
        }
        // Else a copy would load the whole ark again.
        let mut k = k;
        k.set_scene_file_path("");
        for w in Wuchs::ALLE.into_iter().filter(|w| *w == Wuchs::Gross || !w.name(s).is_empty()) {
            landschaft::atem::atme();
            let v = wache.nimm(k.duplicate_node());
            for x in v.find_children_ex("*").type_("MeshInstance3D").owned(false).done().iter_shared() {
                // KIND_[VARIANT_]STEP
                let name = x.get_name().to_string();
                let teile: Vec<_> = name.split('_').collect();
                if (if teile.len() > 2 { teile[1] } else { "" }) != w.name(s) {
                    x.free();
                }
            }
            aus.insert((s, w), v);
        }
        k.free();
    }
    wache.abloesen();
    aus
}
/// How far a point lies from the way between two others.
fn neben(p: Ort, a: Ort, b: Ort) -> f32 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let k = (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-4)).clamp(0., 1.);
    abstand(p, [a[0] + d[0] * k, a[1] + d[1] * k])
}
/// Whether the way of a sheep would end in the trough or lead through it.
fn am_trog(b: &regeln::Bau, von: Ort, nach: Ort) -> bool {
    let trog = b.welt(TROG);
    abstand(nach, trog) < 1.3 || abstand(von, trog) > 1.3 && neben(trog, von, nach) < 1.3
}
/// What lives at a house: the poorer the house, the fewer.
fn soll(welt: &Welt) -> Vec<(u32, Sorte, u32)> {
    let mut v = vec![];
    // Young ones are born in spring and grown by autumn.
    let jung = |n: Natur, zahl: u32| if n.zeit_im_jahr(welt.zeit) { zahl } else { 0 };
    for b in welt.bauten.iter().filter(|b| b.fertig()) {
        let mut her = |s: Sorte, n: u32| (0..n).for_each(|i| v.push((b.id, s, i)));
        match b.art {
            Art::Wohnhaus if welt.haushalte.iter().any(|h| h.haus == Some(b.id)) => {
                her(Sorte::Huhn, 2 + (b.id % 3));
                match b.id % 5 {
                    0 | 3 => her(Sorte::Katze, 1),
                    1 => her(Sorte::Hund, 1),
                    _ => {}
                }
            }
            Art::Bauernhof => {
                her(Sorte::Huhn, KUEKEN + jung(Natur::Kueken, 3));
                her(Sorte::Schwein, FERKEL + jung(Natur::Ferkel, 3));
                her(Sorte::Hund, 1);
            }
            Art::Weide => her(Sorte::Schaf, LAMM + jung(Natur::Lamm, 2)),
            Art::Ochsenstall if welt.haende(b.id) == 0 || !welt.leute.iter().any(|m| m.arbeit == Some(b.id) && m.fuhre == Fuhre::Ochse) => {
                her(Sorte::Huhn, 2);
                her(Sorte::Ochse, 1)
            }
            Art::Ochsenstall => her(Sorte::Huhn, 2),
            _ => {}
        }
    }
    v
}
impl Tiere {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Tiere");
        eltern.add_child(&wurzel);
        Self {
            gaenge: gaenge(),
            gaeste: HashMap::new(),
            rinder: HashMap::new(),
            kaelber: HashMap::new(),
            am_strick: None,
            heimkehr: None,
            wolle: vec![],
            wurzel,
            vorlagen: VORLAGEN.with_borrow(Clone::clone).unwrap_or_else(|| {
                let v = vorlagen();
                VORLAGEN.set(Some(v.clone()));
                v
            }),
            muetter: vec![],
            herde: vec![],
            zug: HashMap::new(),
            los: 0x9e37_79b9_7f4a_7c15,
            gezaehlt: 0,
            takt: 0.,
        }
    }
    fn z(&mut self) -> f32 {
        self.los ^= self.los << 13;
        self.los ^= self.los >> 7;
        self.los ^= self.los << 17;
        (self.los >> 40) as f32 / (1u64 << 24) as f32
    }
    fn tier(&mut self, sorte: Sorte, hof: Option<Art>, heim: u32, nr: u32, ort: Ort) -> Option<Tier> {
        let wuchs = Wuchs::von(sorte, hof, nr);
        let k = self.vorlagen.get(&(sorte, wuchs))?.duplicate_node();
        // The same beast keeps its colour from day to day.
        let los = heim.wrapping_mul(2_654_435_761).wrapping_add(nr.wrapping_mul(40_503)) >> 7;
        let [fell, zeichnung] = faerbung(sorte, wuchs, los);
        for x in k.find_children_ex("*").type_("MeshInstance3D").owned(false).done().iter_shared() {
            let mut x = x.cast::<MeshInstance3D>();
            x.set_instance_shader_parameter("fell", &Vector3::from_array(fell).to_variant());
            x.set_instance_shader_parameter("zeichnung", &Vector3::from_array(zeichnung).to_variant());
            x.set_instance_shader_parameter("wer", &((los % 97) as f32).to_variant());
        }
        let spieler = k.find_children_ex("*").type_("AnimationPlayer").owned(false).done().iter_shared().next()?.cast::<AnimationPlayer>();
        let gestell = k.find_children_ex("*").type_("Skeleton3D").owned(false).done().iter_shared().next()?.cast::<Skeleton3D>();
        // No two of a flock are the same size.
        let g = 0.9 + 0.2 * self.z();
        let groesse = if sorte == Sorte::Ochse { 1. } else { g * wuchs.mass(sorte) };
        self.wurzel.add_child(&k);
        let mut fuesse = crate::standfuss::Standfuss::new_alloc();
        if let Some(g) = k.find_children_ex("*").type_("Skeleton3D").owned(false).done().iter_shared().next() {
            let mut g = g.cast::<Skeleton3D>();
            fuesse.bind_mut().beine(&g);
            g.add_child(&fuesse);
        }
        fuesse.set_active(false);
        Some(Tier {
            hunger: Hunger::neu(sorte, heim, nr),
            napf: None,
            flug: 0.,
            sorte,
            wuchs,
            heim,
            knoten: k,
            spieler,
            gestell,
            ort,
            hoch: 0.,
            blick: self.z() * 6.3,
            ziel: None,
            flattert: false,
            eilig: false,
            clip: "",
            noch: self.z() * 2.,
            schreck: 0.,
            sichtbar: true,
            groesse,
            lage: None,
            steht: None,
            neigt: 0.,
            grund: None,
            offen: 0.,
            frisch: true,
            nr,
            v: 0.,
            stoss: [0.; 2],
            zeigt: false,
            fuesse,
            wolle: f32::NAN,
        })
    }
    /// Turns on its feet towards somebody; true as long as that takes.
    fn wendet(&mut self, t: &mut Tier, ort: Ort, dt: f32) -> bool {
        let w = (ort[0] - t.ort[0]).atan2(ort[1] - t.ort[1]);
        let dreh = (w - t.blick + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        if dreh.abs() < 0.35 {
            return false;
        }
        t.blick += dreh.clamp(-3.2 * dt, 3.2 * dt);
        t.noch = 0.;
        self.stelle(t, if matches!(t.sorte, Sorte::Katze | Sorte::Kraehe) { "sitzen" } else { "stehen" });
        true
    }
    /// For recorded games: everybody gets hungry now, and where one of a kind is, best while it eats.
    pub fn hungrig(&mut self) {
        for t in &mut self.herde {
            (t.hunger.wert, t.hunger.pause) = (1., 0.);
        }
    }
    /// Kind, home, place, height over the ground and whether it shows, for the search for faults.
    #[cfg(werkzeug)]
    pub fn lagen(&self) -> impl Iterator<Item = (&'static str, u32, Ort, f32, bool)> + '_ {
        self.herde.iter().chain(self.zug.values()).map(|t| (t.sorte.name(), t.heim, t.ort, t.knoten.get_position().y, t.sichtbar))
    }
    /// Those close to the eye, for gliedmass.rs.
    #[cfg(werkzeug)]
    pub fn leiber(&self, auge: Option<Vector3>) -> Vec<crate::gliedmass::Leib> {
        let nah = |t: &&Tier| t.sichtbar && t.zeigt && !t.clip.is_empty() && t.hoch <= 0. && auge.is_none_or(|a| t.knoten.get_position().distance_to(a) < 26.);
        self.herde
            .iter()
            .chain(self.zug.values())
            .filter(nah)
            .filter_map(|t| {
                let gestell = t.knoten.find_children_ex("*").type_("Skeleton3D").owned(false).done().iter_shared().next()?.cast::<Skeleton3D>();
                Some(crate::gliedmass::Leib {
                    id: t.knoten.instance_id().to_i64() as u64,
                    name: format!("{} {} von {}", t.sorte.name(), t.nr, t.heim),
                    clip: format!("{}_{}", t.sorte.name(), t.clip),
                    tut: format!("Ziel {:.1?}{}", t.ziel, if t.eilig { " eilig" } else { "" }),
                    gestell,
                    dinge: vec![],
                    wurzel: t.knoten.get_global_transform(),
                })
            })
            .collect()
    }
    pub fn finde(&self, sorte: &str, nach: Ort) -> Option<(Ort, f32)> {
        let frisst = |t: &Tier| matches!(t.clip, "fressen" | "picken" | "grasen");
        let v = self.herde.iter().filter(|t| t.sorte.name() == sorte);
        v.min_by(|a, b| (abstand(a.ort, nach) + !frisst(a) as u8 as f32 * 500.).total_cmp(&(abstand(b.ort, nach) + !frisst(b) as u8 as f32 * 500.))).map(|t| (t.ort, t.blick))
    }
    /// Who is missing comes out of the house, who has no house any more goes.
    fn zaehle(&mut self, welt: &Welt) {
        let v = soll(welt);
        self.herde.retain(|t| {
            let bleibt = t.heim == 0 || v.iter().any(|(h, s, n)| *h == t.heim && *s == t.sorte && *n == t.nr)
                // A lamb does not vanish while somebody looks at it.
                || t.zeigt && t.sichtbar && Wuchs::von(t.sorte, welt.bau(t.heim).map(|b| b.art), t.nr) == Wuchs::Jung && welt.bau(t.heim).is_some();
            if !bleibt {
                if let Some(mut ding) = t.napf.clone() {
                    ding.queue_free();
                }
                t.knoten.clone().queue_free();
            }
            bleibt
        });
        for (heim, s, n) in v {
            if self.herde.iter().any(|t| t.heim == heim && t.sorte == s && t.nr == n) {
                continue;
            }
            landschaft::atem::atme();
            let Some(b) = welt.bau(heim) else { continue };
            let p = if s == Sorte::Schaf {
                // Each on its own spot of the pasture.
                let (m, (sin, cos), r) = (b.art.plan().mass, (n as f32 * 2.399 + 0.6).sin_cos(), ((n % 7) as f32 / 7. + 0.1).sqrt() * 0.42);
                let p = [sin * r * (m[0] - 1.5), cos * r * (m[1] - 1.5)];
                b.welt(if abstand(p, TROG) < 1.4 { [p[0] - 2.2, p[1]] } else { p })
            } else {
                // Spread over the yard, not in a heap before the door.
                let vorn = b.art.plan().mass[1] * 0.5;
                let (trog, dinge) = (b.welt([-2.9, vorn + 1.75]), welt.hof(b));
                let andere: Vec<Ort> = self.herde.iter().map(|t| t.ort).filter(|o| abstand(*o, b.ort) < 20.).collect();
                let leer = |p: &Ort| abstand(*p, trog) > 1.6 && !dinge.iter().any(|d| d.drin(*p, 0.5)) && !welt.bauten.iter().any(|n| n.id != b.id && n.drin(*p, 0.5));
                let platz = |p: &Ort| andere.iter().map(|o| abstand(*o, *p)).fold(1.5, f32::min);
                // The roomiest of the free spots. A yard shut in by houses has none on the map of ways, there an empty one will do.
                let v: Vec<Ort> = (0..40).map(|_| b.welt([self.z() * 7. - 3.5, vorn + 1.4 + self.z() * 3.4])).filter(leer).collect();
                let bester = |v: &mut dyn Iterator<Item = Ort>| v.max_by(|p, q| platz(p).total_cmp(&platz(q)));
                bester(&mut v.iter().copied().filter(|p| welt.karte_frei(*p))).or_else(|| bester(&mut v.iter().copied())).unwrap_or(b.tuer())
            };
            // The ox unhitched at the stable is the same one that then stands there.
            let zurueck = self.heimkehr.filter(|h| s == Sorte::Ochse && abstand(h.0, b.ort) < 14.);
            let p = if s == Sorte::Ochse { zurueck.map_or(Welt::ochsenplatz(b), |h| h.0) } else { p };
            // After dark hens and pigs are in already, whoever loads a village at midnight finds none about.
            let schlaeft = matches!(s, Sorte::Huhn | Sorte::Schwein) && welt.nacht();
            let p = if schlaeft { nachtlager(welt, b, s, n) } else { p };
            if let Some(mut t) = self.tier(s, Some(b.art), heim, n, p) {
                if schlaeft {
                    t.noch = 200.;
                }
                if let Some((_, blick)) = zurueck {
                    t.blick = blick;
                    self.heimkehr = None;
                }
                if let Some((name, ort)) = am_haus(s, b, n, t.groesse).and_then(|f| f.ding) {
                    if let Some(mesh) = crate::haeuser::geraet(name) {
                        let mut ding = MeshInstance3D::new_alloc();
                        ding.set_mesh(&mesh);
                        ding.set_position(Vector3::new(ort[0], welt.land.y(ort), ort[1]));
                        ding.set_rotation(Vector3::UP * b.dreh);
                        sicht(&ding, 0., 45.);
                        self.wurzel.add_child(&ding);
                        t.napf = Some(ding);
                    }
                }
                self.herde.push(t);
            }
        }
        // Deer in the deep wood and crows where nobody walks.
        for (s, anzahl) in [(Sorte::Reh, 6), (Sorte::Kraehe, 7)] {
            for n in self.herde.iter().filter(|t| t.sorte == s && t.heim == 0).count() as u32..anzahl {
                // Deer stand in threes.
                let trupp = self.herde.iter().filter(|t| t.sorte == s).nth((n / 3 * 3) as usize).filter(|_| s == Sorte::Reh && n % 3 > 0).map(|t| t.ort);
                let o = (0..40).map(|_| [self.z() * 190. - 95., self.z() * 190. - 95.]).find(|&o| welt.karte_frei(o) && welt.bauten.iter().all(|b| abstand(b.ort, o) > 40.));
                let o = trupp.map(|o| [o[0] + self.z() * 5. - 2.5, o[1] + self.z() * 5. - 2.5]).or(o);
                if let Some(t) = o.and_then(|o| self.tier(s, None, 0, n, o)) {
                    self.herde.push(t);
                }
            }
        }
        // Three crows have found out where crumbs fall: they live on the market square.
        if let Some(m) = welt.bauten.iter().find(|b| b.art == Art::Marktplatz && b.fertig()) {
            for n in self.herde.iter().filter(|t| t.sorte == Sorte::Kraehe && t.heim == m.id).count() as u32..3 {
                // Around the well, not in it.
                let (w, r) = (self.z() * 6.283, 2.6 + 4. * self.z());
                let o = m.welt([r * w.sin(), r * w.cos()]);
                if let Some(t) = self.tier(Sorte::Kraehe, None, m.id, 100 + n, o) {
                    self.herde.push(t);
                }
            }
        }
    }
    pub fn zeige(&mut self, welt: &Welt, haeuser: &crate::haeuser::Haeuser, feld: &Blickfeld, tempo: f32, dt: f32, schlaege: &mut Vec<Schlag>) {
        self.takt -= dt;
        let n = welt.bauten.iter().filter(|b| b.fertig()).count() + welt.haushalte.len() * 1000;
        if n != self.gezaehlt || self.takt < 0. {
            (self.gezaehlt, self.takt) = (n, 4.);
            self.zaehle(welt);
        }
        crate::heil::mit(self, |s| &mut s.herde, |s, herde| s.treibe(herde, welt, haeuser, feld, tempo, dt, schlaege));
        self.gespanne(welt, feld, tempo, dt);
        self.vieh(welt, feld, tempo, dt);
    }
    /// The herd is taken out meanwhile, for each of them also looks at the others.
    #[allow(clippy::too_many_arguments)]
    fn treibe(&mut self, herde: &mut Vec<Tier>, welt: &Welt, haeuser: &crate::haeuser::Haeuser, feld: &Blickfeld, tempo: f32, dt: f32, schlaege: &mut Vec<Schlag>) {
        let auge = feld.auge;
        let nacht = welt.nacht();
        let nass = regeln::wetter::faellt(welt.zeit);
        let mut leute: Vec<(Ort, f32, Wer, u32, bool)> = welt
            .leute
            .iter()
            .filter(|m| m.drin.is_none() && m.tot.is_none())
            .map(|m| (m.ort, m.tempo, m.wer, m.haushalt, matches!(m.rolle, Rolle::Raeuber(_) | Rolle::Haendler(_))))
            .collect();
        Self::vieh_leute(welt, &mut leute);
        let zeit = dt * tempo;
        // Where the flock stands or is heading: wool needs room.
        self.wolle.clear();
        self.wolle.extend(herde.iter().filter(|t| t.sorte == Sorte::Schaf).map(|t| (t.heim, t.nr, t.ort, t.ziel.unwrap_or(t.ort))));
        self.muetter.clear();
        self.muetter.extend(herde.iter().filter(|t| t.nr == 1).map(|t| (t.heim, t.sorte, t.ort)));
        let schub = schub(herde, &leute);
        for (i, t) in herde.iter_mut().enumerate() {
            let fern = Vector3::new(t.ort[0], 1., t.ort[1]).distance_to(auge);
            // Hens sleep in their house, pigs too, and hens do not care for wet feathers.
            let nacht = nacht || nass && t.sorte == Sorte::Huhn;
            let drin = nacht && matches!(t.sorte, Sorte::Huhn | Sorte::Schwein) && t.ziel.is_none() && t.noch > 100.;
            let da = !drin && (feld.alle || fern < if matches!(t.sorte, Sorte::Huhn | Sorte::Katze | Sorte::Kraehe) { 80. } else { 160. });
            if da != t.sichtbar {
                t.sichtbar = da;
                t.knoten.set_visible(da);
                t.frisch = true;
                if da && !t.clip.is_empty() { t.spieler.play() } else { t.spieler.pause() }
            }
            let von = t.ort;
            let (soll, kurz) = (schub[i].unwrap_or([0.; 2]), zeit.min(0.1));
            t.stoss = [0, 1].map(|k| t.stoss[k] + (soll[k] - t.stoss[k]) * (1. - (-7. * kurz).exp()));
            if t.stoss[0].hypot(t.stoss[1]) > 0.02 {
                let p = [t.ort[0] + t.stoss[0] * kurz, t.ort[1] + t.stoss[1] * kurz];
                if tritt(welt, t, p) {
                    t.ort = p;
                }
            }
            t.hunger.zeit(t.sorte, zeit);
            if !nacht && t.noch > 100. {
                t.noch = 0.;
            }
            t.scheren(welt);
            let schur = (t.sorte == Sorte::Schaf).then(|| welt.bau(t.heim)).flatten().filter(|b| b.reif > 0 && t.nr == u32::from(b.reif - 1) % 6);
            if let Some(b) = schur {
                t.hunger.platz = None;
                t.hunger.weg.clear();
                let (_, ziel) = b.werk().unwrap();
                let schert = welt.leute.iter().any(|m| m.arbeit == Some(t.heim) && m.haltung == regeln::Haltung::Scheren && m.traegt.is_none());
                if schert || abstand(t.ort, ziel) < 0.14 || t.lage.is_none() {
                    t.ort = ziel;
                    t.blick = b.dreh + std::f32::consts::FRAC_PI_2;
                    t.ziel = None;
                    t.noch = 0.;
                    let clip = if schert && t.spieler.has_animation("geschoren_werden") { "geschoren_werden" } else { "stehen" };
                    self.stelle(t, clip);
                } else {
                    t.ziel = Some(ziel);
                    self.lebe(t, welt, &leute, nacht, zeit, schlaege, true);
                }
            } else {
                self.lebe(t, welt, &leute, nacht, zeit, schlaege, false);
            }
            if !t.sichtbar {
                continue;
            }
            let klettert = matches!(t.sorte, Sorte::Huhn | Sorte::Hund | Sorte::Katze | Sorte::Schwein);
            // Whoever stays where it is asks now and then what it stands on, whoever walks each time.
            if t.grund.is_none_or(|g| g.0 != t.ort) || feld.reihum(t.heim * 5 + t.nr) {
                let y = welt.land.y(t.ort) + welt.belaghoehe(t.ort);
                let stufe = if klettert { crate::tuer::stufe(welt, haeuser, t.ort) } else { None };
                t.grund = Some((t.ort, y, stufe));
            }
            let (_, y, stufe) = t.grund.unwrap();
            let mut y = y + t.hoch;
            if t.hoch <= 0. && klettert {
                y = stufe.map_or(y, |s| y.max(s));
                // From step to step in a hop, not in a jerk.
                y = t.lage.map_or(y, |l| if (l.0.y - y).abs() < 1. { y.clamp(l.0.y - 2.5 * zeit, l.0.y + 2.5 * zeit) } else { y });
            }
            let p = Vector3::new(t.ort[0], y, t.ort[1]);
            t.lage = Some((p, t.blick));
            let zeigt = t.frisch || feld.sieht(p, 1.6, 260.) || feld.reihum(t.heim * 5 + t.nr);
            t.zeigt = zeigt;
            if zeigt && t.steht != t.lage {
                t.steht = t.lage;
                let b = t.neige(welt, p, t.hoch > 0. || stufe.is_some(), feld, zeit);
                t.knoten.set_transform(Transform3D::new(b * Basis::from_scale(Vector3::ONE * t.groesse), p));
            }
            // Match measured ground speed, including size and slowing into a turn.
            let schritt = self.gaenge.get(&(t.sorte, t.clip)).copied().unwrap_or(0.);
            let takt = if schritt > 0. && dt > 0. {
                abstand(von, t.ort) / (dt * t.groesse * schritt)
            } else if t.sorte == Sorte::Kraehe {
                tempo
            } else {
                tempo * (0.92 + 0.03 * (t.nr % 5) as f32) / t.groesse.sqrt()
            };
            t.tritt(welt, feld, zeit);
            t.bewege(takt * dt, zeigt && (t.frisch || feld.regt(t.heim * 5 + t.nr, p, t.sorte.hoch() * t.groesse)));
        }
    }
    fn mahlzeit(&mut self, t: &mut Tier, welt: &Welt, dt: f32) -> bool {
        if t.hunger.platz.is_none() {
            if t.hunger.wert < 0.75 || t.hunger.pause > 0. {
                return false;
            }
            let Some(platz) = futterplatz(welt, t) else {
                t.hunger.pause = 3.;
                return false;
            };
            t.hunger.platz = Some(platz);
            t.ziel = None;
            t.eilig = false;
            t.noch = 0.;
        }
        let futter = t.hunger.platz.unwrap();
        if abstand(t.ort, futter.stand) > 0.105 || t.hoch > 0. {
            if t.ziel.is_none() {
                if t.hunger.weg.is_empty() {
                    t.hunger.weg = match t.sorte {
                        Sorte::Kraehe | Sorte::Schaf | Sorte::Ochse => vec![futter.stand],
                        _ => futterweg(t.ort, futter.stand, |p| welt.karte_frei(p)),
                    };
                }
                t.ziel = t.hunger.weg.pop();
                if t.ziel.is_none() {
                    t.hunger.platz = None;
                    t.hunger.pause = 6.;
                    return false;
                }
                t.eilig = t.sorte == Sorte::Hund && abstand(t.ort, futter.stand) > 5.;
            }
            return false;
        }
        t.ziel = None;
        t.eilig = false;
        let dreh = (futter.blick - t.blick + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        t.blick += dreh.clamp(-3.2 * dt, 3.2 * dt);
        if dreh.abs() > 0.12 {
            self.stelle(
                t,
                match t.sorte {
                    Sorte::Katze | Sorte::Kraehe => "sitzen",
                    _ => "stehen",
                },
            );
            return true;
        }
        let clip = match t.sorte {
            Sorte::Hund | Sorte::Katze | Sorte::Schwein | Sorte::Fuchs => "fressen",
            Sorte::Huhn | Sorte::Kraehe => "picken",
            Sorte::Reh => "aesen",
            Sorte::Schaf | Sorte::Ochse => "grasen",
        };
        self.stelle(t, clip);
        t.hunger.friss(t.sorte, dt);
        true
    }
    fn lebe(&mut self, t: &mut Tier, welt: &Welt, leute: &[(Ort, f32, Wer, u32, bool)], nacht: bool, dt: f32, schlaege: &mut Vec<Schlag>, schur: bool) {
        if dt <= 0. {
            return;
        }
        t.noch -= dt;
        t.schreck = (t.schreck - dt).max(0.);
        let heim = welt.bau(t.heim);
        // Shyness first: each kind keeps its distance.
        let scheu = match t.sorte {
            Sorte::Huhn => 1.15,
            Sorte::Reh => 17.,
            Sorte::Kraehe => 6.,
            Sorte::Katze => 0.7,
            // Sheep let one come close, and trot off only before one steps on them.
            Sorte::Schaf if !schur => 1.35,
            _ => 0.,
        };
        if scheu > 0. && t.schreck <= 0. {
            if let Some(l) = leute.iter().filter(|l| l.1 > 0.2 || t.sorte == Sorte::Reh).find(|l| {
                let x = l.0[0] - t.ort[0];
                let z = l.0[1] - t.ort[1];
                x * x + z * z < scheu * scheu
            }) {
                let w = (t.ort[0] - l.0[0]).atan2(t.ort[1] - l.0[1]) + (self.z() - 0.5) * 1.1;
                if t.sorte == Sorte::Schaf {
                    // Within the fence, not into another, and rather to the side than ahead of the feet.
                    let ziel = heim.and_then(|b| {
                        [0., 0.8, -0.8, 1.5, -1.5, 2.2, -2.2].into_iter().map(|d| [t.ort[0] + 1.7 * (w + d).sin(), t.ort[1] + 1.7 * (w + d).cos()]).find(|&p| {
                            b.drin(p, -0.6)
                                && !am_trog(b, t.ort, p)
                                && leute.iter().all(|m| neben(m.0, t.ort, p) > 0.6 || abstand(m.0, t.ort) < 0.6)
                                && self.wolle.iter().all(|w| w.1 == t.nr && w.0 == t.heim || abstand(w.3, p) > 1.1)
                        })
                    });
                    t.schreck = 1.2;
                    if ziel.is_some() {
                        t.hunger.platz = None;
                        t.hunger.weg.clear();
                        (t.ziel, t.eilig) = (ziel, true);
                    }
                    return self.lebe(t, welt, &[], nacht, dt, schlaege, false);
                }
                let r = match t.sorte {
                    Sorte::Reh => 26.,
                    Sorte::Kraehe => 34.,
                    _ => 1.6,
                };
                t.ziel = Some([(t.ort[0] + r * w.sin()).clamp(-112., 112.), (t.ort[1] + r * w.cos()).clamp(-112., 112.)]);
                t.hunger.platz = None;
                t.hunger.weg.clear();
                t.eilig = true;
                t.schreck = if t.sorte == Sorte::Huhn { 1.4 } else { 5. };
                // From a stroller a hen just runs out of the way. Whoever comes running makes the feathers fly.
                t.flattert = l.1 > 1.8 || abstand(l.0, t.ort) < 0.5;
                if t.sorte == Sorte::Huhn && self.z() < if t.flattert { 0.6 } else { 0.15 } {
                    schlaege.push(Schlag { was: "huhn", ort: Vector3::new(t.ort[0], 0.3, t.ort[1]), blick: 0. });
                }
            }
        }
        if nacht && t.hunger.platz.take().is_some() {
            t.hunger.weg.clear();
            t.ziel = None;
            t.eilig = false;
        }
        if !nacht && !schur && t.schreck <= 0. && self.mahlzeit(t, welt, dt) {
            return;
        }
        if let Some(z) = t.ziel {
            let d = [z[0] - t.ort[0], z[1] - t.ort[1]];
            let l = d[0].hypot(d[1]);
            let (geh, renn) = t.sorte.tempo();
            if t.sorte == Sorte::Kraehe {
                t.flug += dt;
            }
            let start = t.sorte == Sorte::Kraehe && t.flug < 1.15;
            let v = if start {
                geh
            } else if t.eilig || t.sorte == Sorte::Kraehe {
                renn
            } else {
                geh
            };
            // Crows take to the air and come down again.
            if t.sorte == Sorte::Kraehe && !start {
                let soll = (l * 0.47 - 0.716 * t.groesse).min(5.8);
                t.hoch += (soll - t.hoch).clamp(-2.2 * dt, 3.4 * dt);
            }
            let futter = t.hunger.platz.is_some();
            if l < v * dt + 0.08 {
                t.flug = 0.;
                (t.ziel, t.eilig, t.hoch) = (None, false, 0.);
                t.noch = 0.;
            } else {
                let w = d[0].atan2(d[1]);
                let dreh = (w - t.blick + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                // The light ones turn on the spot, the heavy ones take their time. The last bit goes slower.
                let flink = match t.sorte {
                    _ if t.eilig => 7.5,
                    Sorte::Huhn | Sorte::Katze | Sorte::Hund => 4.,
                    Sorte::Reh => 1.9,
                    _ => 1.5,
                } * (dreh.abs() / 0.3 + 0.12).min(1.);
                t.blick += dreh.clamp(-flink * dt, flink * dt);
                let v = if t.sorte == Sorte::Kraehe {
                    v * (1. - dreh.abs() * 0.45).max(0.1)
                } else {
                    let zieht = if t.eilig { 7. } else { 1.6 } * (0.4 + geh);
                    let bremst = if t.hunger.weg.is_empty() { (2. * zieht * l).sqrt().max(0.25 * geh) } else { v };
                    let soll = if dreh.abs() > 1.15 { 0. } else { v * (1. - dreh.abs() * 0.6).max(0.1) }.min(bremst);
                    t.v += (soll - t.v).clamp(-2. * zieht * dt, zieht * dt);
                    t.v
                };
                let n = [t.ort[0] + v * dt * t.blick.sin(), t.ort[1] + v * dt * t.blick.cos()];
                let gast = matches!(t.sorte, Sorte::Schaf | Sorte::Kraehe | Sorte::Ochse);
                if gast || tritt(welt, t, n) {
                    t.ort = n;
                } else {
                    if futter {
                        t.hunger.weg.clear();
                        t.hunger.platz = None;
                        t.hunger.pause = 2.;
                    }
                    (t.ziel, t.noch) = (None, 0.3 + self.z());
                    // Cats do not stand about.
                    self.stelle(t, if t.sorte == Sorte::Katze { "sitzen" } else { "stehen" });
                    return;
                }
            }
            // At which speed which gait: a walk, a trot, a run.
            let schnell = |c: &'static str| self.gaenge.get(&(t.sorte, c)).map_or(f32::MAX, |g| g * t.groesse);
            let trab = schnell("traben") * if t.clip == "traben" { 0.5 } else { 0.62 };
            let lauf = if t.sorte == Sorte::Hund || t.sorte == Sorte::Katze { schnell("rennen") * if t.clip == "rennen" { 0.62 } else { 0.72 } } else { f32::MAX };
            let c = match t.sorte {
                Sorte::Huhn if t.eilig && t.flattert => "flattern",
                Sorte::Huhn if t.v > schnell("rennen") * if t.clip == "rennen" { 0.45 } else { 0.6 } => "rennen",
                Sorte::Reh if t.eilig => "fliehen",
                Sorte::Kraehe if start => "auffliegen",
                Sorte::Kraehe => "fliegen",
                _ if t.v > lauf => "rennen",
                _ if t.v > trab => "traben",
                _ => "gehen",
            };
            self.stelle(t, c);
            return;
        }
        t.v = 0.;
        if t.noch > 0. {
            return;
        }
        // Then what it wants: food, rest, company.
        let z = self.z();
        // The young keep close to their mother and run after her.
        if t.wuchs == Wuchs::Jung && !nacht {
            if let Some(m) = self.muetter.iter().find(|m| m.0 == t.heim && m.1 == t.sorte).map(|m| m.2) {
                let nah = if t.sorte == Sorte::Schaf { 1.7 } else { 1.0 };
                if abstand(m, t.ort) > nah * 1.6 {
                    let w = t.nr as f32 * 2.1 + z;
                    let p = [m[0] + nah * w.sin(), m[1] + nah * w.cos()];
                    if if t.sorte == Sorte::Schaf { heim.is_some_and(|b| b.drin(p, -0.45) && !am_trog(b, t.ort, p)) } else { welt.karte_frei(p) } {
                        t.ziel = Some(p);
                        return;
                    }
                }
            }
        }
        let rast = |a: f32, b: f32| a + b * z;
        let (cx, cz) = heim.map_or((t.ort[0], t.ort[1]), |b| (b.ort[0], b.ort[1]));
        let um = |s: &mut Self, r0: f32, r1: f32| {
            let (w, r) = (s.z() * 6.283, r0 + (r1 - r0) * s.z());
            let p = [cx + r * w.sin(), cz + r * w.cos()];
            // A ford is a way through the water, no place to scratch about.
            (welt.karte_frei(p) && !welt.land.am_bach(p, 0.2)).then_some(p)
        };
        match t.sorte {
            Sorte::Huhn | Sorte::Schwein if nacht => {
                let lager = heim.map_or(t.ort, |b| nachtlager(welt, b, t.sorte, t.nr));
                let weg = (abstand(lager, t.ort) > 0.9).then(|| futterweg(t.ort, lager, |p| welt.karte_frei(p)).pop()).flatten();
                if weg.is_some() {
                    t.ziel = weg;
                } else {
                    t.noch = 200.;
                }
            }
            // Where grain falls the hens are not far.
            Sorte::Huhn
                if z < 0.5
                    && let Some(p) = reiz(welt, t.ort, 9., |m| matches!(m.haltung, Haltung::Dreschen | Haltung::Saeen | Haltung::Fegen)) =>
            {
                if abstand(p, t.ort) > 2.6 {
                    let w = t.nr as f32 * 2.4 + z;
                    t.ziel = futterweg(t.ort, [p[0] + 1.7 * w.sin(), p[1] + 1.7 * w.cos()], |p| tritt(welt, t, p)).pop();
                    t.noch = 0.5;
                } else {
                    self.stelle(t, "picken");
                    t.noch = rast(2., 3.);
                }
            }
            Sorte::Huhn => {
                if t.noch < -90. || z < 0.42 {
                    let kurz = [t.ort[0] + self.z() * 3. - 1.5, t.ort[1] + self.z() * 3. - 1.5];
                    t.ziel = if abstand(kurz, [cx, cz]) < 9. && self.z() < 0.8 && welt.karte_frei(kurz) { Some(kurz) } else { um(self, 4., 7.5) };
                    t.noch = 0.5;
                } else {
                    self.stelle(t, "stehen");
                    t.noch = rast(2., 5.);
                }
            }
            Sorte::Hund => {
                // A stranger is an event.
                if let Some(l) = leute.iter().find(|l| l.4 && abstand(l.0, t.ort) < 16.) {
                    if abstand(l.0, t.ort) > 4. {
                        let r = 3. / abstand(l.0, t.ort);
                        t.ziel = Some([l.0[0] + (t.ort[0] - l.0[0]) * r, l.0[1] + (t.ort[1] - l.0[1]) * r]);
                        t.eilig = true;
                    } else {
                        if self.wendet(t, l.0, dt) {
                            return;
                        }
                        self.stelle(t, "bellen");
                        t.noch = 3.7;
                        schlaege.push(Schlag { was: "hund", ort: Vector3::new(t.ort[0], 0.5, t.ort[1]), blick: 0. });
                    }
                    return;
                }
                let lager = heim.map_or(t.ort, |b| nachtlager(welt, b, t.sorte, t.nr));
                if nacht {
                    let weg = (abstand(lager, t.ort) > 0.9).then(|| futterweg(t.ort, lager, |p| welt.karte_frei(p)).pop()).flatten();
                    if weg.is_some() {
                        t.ziel = weg;
                    } else {
                        self.stelle(t, "liegen");
                        t.noch = 9.;
                    }
                    return;
                }
                // Children of the house are the best company, then whoever lives there.
                let meine: Vec<u32> = welt.haushalte.iter().filter(|h| h.haus == Some(t.heim)).map(|h| h.id).collect();
                let freund = leute
                    .iter()
                    .filter(|l| meine.contains(&l.3))
                    .min_by(|a, b| ((a.2 != Wer::Kind) as u8 as f32 * 20. + abstand(a.0, t.ort)).total_cmp(&((b.2 != Wer::Kind) as u8 as f32 * 20. + abstand(b.0, t.ort))));
                match freund.filter(|l| abstand(l.0, t.ort) < 45. && self.z() < 0.85) {
                    Some(l) if abstand(l.0, t.ort) > 2.6 => {
                        let seite = if t.nr % 2 == 0 { 1.1 } else { -1.1 };
                        let frei = |p| tritt(welt, t, p);
                        let weg = futterweg(t.ort, [l.0[0] + seite, l.0[1] + 0.6], frei);
                        // Round the houses, each time as far as the eye reaches.
                        t.ziel = weg.iter().copied().find(|&p| gerade(t.ort, p, frei)).or(weg.last().copied());
                        t.eilig = abstand(l.0, t.ort) > 4.5 || l.1 > 1.1;
                        t.noch = 0.2;
                        if t.ziel.is_none() {
                            self.stelle(t, "sitzen");
                            t.noch = rast(3., 4.);
                        }
                    }
                    Some(l) => {
                        if self.wendet(t, l.0, dt) {
                            return;
                        }
                        self.stelle(t, if z < 0.5 { "sitzen" } else { "stehen" });
                        t.noch = rast(1., 2.5);
                    }
                    None if abstand(lager, t.ort) > 7. => {
                        t.ziel = futterweg(t.ort, lager, |p| welt.karte_frei(p)).pop();
                        t.noch = 0.3;
                    }
                    None => {
                        self.stelle(t, if z < 0.6 { "liegen" } else { "sitzen" });
                        t.noch = rast(8., 14.);
                    }
                }
            }
            // Fish going by, or somebody angling: a cat sees to that.
            Sorte::Katze
                if !nacht
                    && z < 0.8
                    && let Some(p) = reiz(welt, t.ort, 14., |m| m.haltung == Haltung::Angeln || m.traegt.is_some_and(|x| x.0 == Ware::Fisch)) =>
            {
                let l = abstand(p, t.ort);
                let hin = (l > 2.).then(|| futterweg(t.ort, [p[0] + (t.ort[0] - p[0]) * 1.3 / l, p[1] + (t.ort[1] - p[1]) * 1.3 / l], |p| tritt(welt, t, p)).pop()).flatten();
                if hin.is_some() {
                    (t.ziel, t.noch) = (hin, 0.2);
                } else if !self.wendet(t, p, dt) {
                    self.stelle(t, "sitzen");
                    t.noch = rast(1.5, 3.);
                }
            }
            Sorte::Katze => {
                if z < 0.35 {
                    t.ziel = um(self, 3.5, 11.);
                } else {
                    self.stelle(t, if z < 0.7 { "sitzen" } else { "liegen" });
                    t.noch = rast(9., 18.);
                }
            }
            Sorte::Schaf => {
                if z < 0.35 && !nacht {
                    if let Some(b) = heim {
                        let m = b.art.plan().mass;
                        let p = b.welt([(self.z() - 0.5) * (m[0] - 2.2), (self.z() - 0.5) * (m[1] - 2.2)]);
                        // Nobody lies in the grass that is wanted, nobody crosses the way there.
                        let eng = neben(b.ort, t.ort, p) < 1.55 && abstand(t.ort, b.ort) > 1.55
                            || abstand(p, b.ort) < 1.9
                            || am_trog(b, t.ort, p)
                            || self.wolle.iter().filter(|w| w.0 == t.heim && w.1 != t.nr).any(|w| abstand(w.3, p) < 1.9 || neben(w.2, t.ort, p) < 1.3 && abstand(w.2, t.ort) > 1.3);
                        if eng {
                            t.noch = 0.6;
                        } else {
                            t.ziel = Some(p);
                            if let Some(w) = self.wolle.iter_mut().find(|w| w.0 == t.heim && w.1 == t.nr) {
                                w.3 = p;
                            }
                        }
                    }
                } else {
                    self.stelle(t, "stehen");
                    t.noch = rast(5., 9.);
                }
            }
            Sorte::Schwein => {
                if z < 0.3 {
                    t.ziel = um(self, 5., 9.);
                } else {
                    self.stelle(t, if z < 0.75 { "wuehlen" } else { "stehen" });
                    t.noch = rast(4., 7.);
                }
            }
            Sorte::Fuchs => {}
            Sorte::Ochse => {
                if let Some(b) = heim {
                    let p = Welt::ochsenplatz(b);
                    if abstand(p, t.ort) > 0.7 {
                        t.ziel = Some(p);
                    }
                }
                self.stelle(t, "stehen");
                t.noch = rast(6., 9.);
            }
            // Not yet close enough to run from, but better to keep an eye on.
            Sorte::Reh if let Some(l) = leute.iter().map(|l| l.0).filter(|&l| abstand(l, t.ort) < 32.).min_by(|a, b| abstand(*a, t.ort).total_cmp(&abstand(*b, t.ort))) => {
                if !self.wendet(t, l, dt) {
                    self.stelle(t, "aufmerken");
                    t.noch = rast(2., 3.);
                }
            }
            Sorte::Reh => {
                if z < 0.3 {
                    let p = [t.ort[0] + self.z() * 14. - 7., t.ort[1] + self.z() * 14. - 7.];
                    if welt.karte_frei(p) && welt.bauten.iter().all(|b| abstand(b.ort, p) > 20.) {
                        t.ziel = Some(p);
                    }
                    t.noch = 1.;
                } else {
                    self.stelle(t, if z < 0.72 { "stehen" } else { "aufmerken" });
                    t.noch = rast(3., 6.);
                }
            }
            // On their square they hop from crumb to crumb, as long as nobody comes near. A market day drives them to the roofs of the wood.
            Sorte::Kraehe if heim.is_some() => {
                let frei = |p: Ort| leute.iter().all(|l| abstand(l.0, p) > 8.);
                match um(self, 2.6, 7.5).filter(|p| z < 0.4 && !nacht && frei(*p)) {
                    Some(p) => (t.ziel, t.eilig) = (Some(p), true),
                    None => {
                        self.stelle(t, if z < 0.8 && !nacht { "picken" } else { "sitzen" });
                        t.noch = rast(3., 6.);
                    }
                }
            }
            Sorte::Kraehe => {
                if z < 0.12 && !nacht {
                    // Fields are where the food is.
                    let feld: Vec<Ort> = welt.bauten.iter().filter(|b| b.art == Art::Acker).map(|b| b.ort).collect();
                    let p =
                        if feld.is_empty() || self.z() < 0.5 { [self.z() * 170. - 85., self.z() * 170. - 85.] } else { feld[(self.z() * feld.len() as f32) as usize % feld.len()] };
                    if !welt.land.nass(p) {
                        t.ziel = Some([p[0] + self.z() * 6. - 3., p[1] + self.z() * 6. - 3.]);
                        t.eilig = true;
                    }
                } else {
                    self.stelle(t, "sitzen");
                    t.noch = rast(4., 8.);
                }
            }
        }
    }
    fn stelle(&mut self, t: &mut Tier, clip: &'static str) {
        if t.clip == clip {
            return;
        }
        if t.spieler.has_animation(clip) {
            let takt = matches!(t.clip, "gehen" | "traben" | "rennen").then(|| t.spieler.get_current_animation_position() / t.spieler.get_current_animation_length().max(0.01));
            t.spieler.play_ex().name(clip).custom_blend(if t.clip.is_empty() { 0. } else { 0.3 }).done();
            (t.offen, t.frisch) = (0., true);
            const GAENGE: [&str; 3] = ["gehen", "traben", "rennen"];
            if GAENGE.contains(&clip) {
                // From gait to gait the same foot goes on.
                if let Some(takt) = takt {
                    let l = t.spieler.get_current_animation_length();
                    t.spieler.seek(takt * l);
                }
            } else if !matches!(clip, "fliegen" | "auffliegen" | "fliehen" | "flattern") {
                let l = t.spieler.get_current_animation_length();
                t.spieler.seek(self.z() as f64 * l * 0.9);
            }
            if !t.sichtbar {
                t.spieler.pause();
            }
        }
        t.clip = clip;
    }
    /// The ox walks behind the one who leads it.
    fn gespanne(&mut self, welt: &Welt, feld: &Blickfeld, tempo: f32, dt: f32) {
        self.zug.retain(|id, t| {
            let da = welt.wer(*id).is_some_and(|m| m.fuhre == Fuhre::Ochse);
            if !da {
                self.heimkehr = Some((t.ort, t.blick));
                self.takt = 0.;
                t.knoten.clone().queue_free();
            }
            da
        });
        for m in welt.leute.iter().filter(|m| m.fuhre == Fuhre::Ochse) {
            if !self.zug.contains_key(&m.id) {
                // Out of the stable comes the one that stood there.
                let da = self.herde.iter().find(|t| t.sorte == Sorte::Ochse && abstand(t.ort, m.ort) < 8.).map(|t| (t.ort, t.blick));
                let (ort, blick) =
                    da.or(m.zug.map(|[o, w]| (o, (o[0] - w[0]).atan2(o[1] - w[1])))).unwrap_or(([m.ort[0] - STRICK * m.blick.sin(), m.ort[1] - STRICK * m.blick.cos()], m.blick));
                // It keeps the coat it had in the stable.
                let stall = m.arbeit.filter(|a| welt.bau(*a).is_some_and(|b| b.art == Art::Ochsenstall)).unwrap_or(m.id);
                let Some(mut t) = self.tier(Sorte::Ochse, None, stall, 0, ort) else { continue };
                t.blick = blick;
                self.takt = 0.;
                // The yoke lies on the neck and nods with it.
                if let (Some(k), Some(joch)) = (t.knoten.find_children_ex("*").type_("Skeleton3D").owned(false).done().iter_shared().next(), crate::haeuser::geraet("joch")) {
                    let mut h = BoneAttachment3D::new_alloc();
                    k.cast::<Skeleton3D>().add_child(&h);
                    h.set_bone_name("ochse_neck1");
                    let mut j = MeshInstance3D::new_alloc();
                    let mut holz = MeshInstance3D::new_alloc();
                    holz.set_mesh(&joch);
                    sicht(&holz, 0., 110.);
                    j.add_child(&holz);
                    t.napf = Some(holz);
                    j.set_position(Vector3::new(0., 0.234, 0.019));
                    sicht(&j, 0., 110.);
                    h.add_child(&j);
                    crate::leute::seil(&mut j, &format!("strick_{}", m.id));
                }
                self.zug.insert(m.id, t);
            }
            let mut t = self.zug.remove(&m.id).unwrap();
            if let Some(joch) = t.napf.as_mut().filter(|j| j.is_visible() == m.lose) {
                joch.set_visible(!m.lose);
            }
            // Drawn along on a rope: it turns towards the hand that leads it.
            let d = [m.ort[0] - t.ort[0], m.ort[1] - t.ort[1]];
            let l = d[0].hypot(d[1]).max(0.01);
            let vorher = t.ort;
            // Where it goes the rules say, they know every fence. Here it only gets there smoothly.
            if let Some([o, _]) = m.zug {
                let z = [o[0] - t.ort[0], o[1] - t.ort[1]];
                let weit = z[0].hypot(z[1]);
                if weit > 9. {
                    t.ort = o;
                } else if weit > 0.004 {
                    let k = (8. * dt * tempo).min(4. * dt * tempo / weit).min(1.);
                    t.ort = [t.ort[0] + z[0] * k, t.ort[1] + z[1] * k];
                }
            }
            // At the shaft it turns its back to the wagon.
            let schirrt = m.lose && matches!(m.plan.front(), Some(Tun::Tu(_, _, Wirkung::Gespann(_, Schirr::Zurueck | Schirr::An))));
            if let (true, Some([o, w])) = (schirrt, m.zug) {
                let soll = (o[0] - w[0]).atan2(o[1] - w[1]);
                let dreh = (soll - t.blick + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                t.blick += dreh.clamp(-1.7 * dt * tempo, 1.7 * dt * tempo);
            } else if (l > STRICK * 0.9 || m.lose && l > 1.2) && !m.wagen_steht() && abstand(vorher, t.ort) > 0.0005 {
                let w = d[0].atan2(d[1]);
                let dreh = (w - t.blick + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                t.blick += dreh * (7. * dt * tempo).min(1.);
            }
            // Backwards too.
            let vor = (t.ort[0] - vorher[0]) * t.blick.sin() + (t.ort[1] - vorher[1]) * t.blick.cos();
            let weg = abstand(vorher, t.ort).copysign(vor);
            let geht = weg.abs() > 0.00001;
            t.v = weg.abs() / (dt * tempo).max(0.001);
            self.stelle(&mut t, if geht { "gehen" } else { "stehen" });
            let p = Vector3::new(t.ort[0], welt.land.y(t.ort) + welt.belaghoehe(t.ort), t.ort[1]);
            let zeigt = t.frisch || feld.sieht(p, 2.2, 260.) || feld.reihum(m.id);
            t.lage = Some((p, t.blick));
            t.zeigt = zeigt;
            if zeigt && t.steht != t.lage {
                t.steht = t.lage;
                let b = t.neige(welt, p, false, feld, dt * tempo);
                t.knoten.set_transform(Transform3D::new(b, p));
            }
            t.tritt(welt, feld, dt * tempo);
            t.bewege(if geht { weg / 0.93719 } else { tempo * dt }, zeigt && (t.frisch || feld.regt(m.id, p, 1.7)));
            self.zug.insert(m.id, t);
        }
    }
    /// Where the ox of a carter stands, for the cart behind it.
    pub fn ochse(&self, id: u32) -> Option<(Ort, f32)> {
        self.zug.get(&id).map(|t| (t.ort, t.blick))
    }
    /// Keeps only these of the guests.
    pub fn gaeste(&mut self, da: &[u32]) {
        self.gaeste.retain(|id, t| {
            if !da.contains(id) {
                t.knoten.queue_free();
            }
            da.contains(id)
        });
    }
    pub fn gast_weg(&mut self, id: u32) {
        if let Some(t) = self.gaeste.get_mut(&id) {
            t.sichtbar = false;
            t.knoten.set_visible(false);
        }
    }
    /// One of a story, `weg` metres further than in the last picture.
    #[allow(clippy::too_many_arguments)]
    pub fn gast(&mut self, id: u32, was: regeln::requisit::Zutat, lage: Transform3D, clip: &'static str, weg: f32, zeit: f32, gross: f32, welt: &Welt, feld: &Blickfeld) {
        use regeln::requisit::Zutat as Z;
        if !self.gaeste.contains_key(&id) {
            let (sorte, hof, nr) = match was {
                Z::Fuchs => (Sorte::Fuchs, None, 0),
                Z::Schwein => (Sorte::Schwein, None, 1),
                Z::Schaf => (Sorte::Schaf, None, 1),
                Z::Hund => (Sorte::Hund, None, 0),
                Z::Katze => (Sorte::Katze, None, 0),
                Z::Hahn => (Sorte::Huhn, Some(Art::Bauernhof), 0),
                Z::Huhn => (Sorte::Huhn, None, 1),
                _ => (Sorte::Kraehe, None, 0),
            };
            let Some(t) = self.tier(sorte, hof, id, nr, [lage.origin.x, lage.origin.z]) else { return };
            self.gaeste.insert(id, t);
        }
        let Some(mut t) = self.gaeste.remove(&id) else { return };
        let zeigt = t.frisch || !t.sichtbar || feld.sieht(lage.origin, 1.6, 170.);
        if !t.sichtbar {
            (t.sichtbar, t.frisch) = (true, true);
            t.knoten.set_visible(true);
            t.spieler.play();
        }
        self.stelle(&mut t, clip);
        let vor = lage.basis.col_c();
        t.lage = Some((lage.origin, vor.x.atan2(vor.z)));
        if zeigt {
            t.knoten.set_transform(lage * Transform3D::new(Basis::from_scale(Vector3::ONE * t.groesse * gross.clamp(0.05, 1.)), Vector3::ZERO));
        }
        let schritt = match clip {
            "gehen" => t.sorte.tempo().0,
            "rennen" => t.sorte.tempo().1,
            _ => 0.,
        };
        t.zeigt = zeigt;
        t.v = weg / zeit.max(0.001);
        t.tritt(welt, feld, zeit);
        t.bewege(if schritt > 0. { weg / (schritt * t.groesse) } else { zeit / t.groesse.sqrt() }, zeigt);
        self.gaeste.insert(id, t);
    }
    /// The head of a guest, and where he looks.
    pub fn kopf(&self, id: u32) -> Option<(Vector3, f32)> {
        let t = self.gaeste.get(&id).filter(|t| t.sichtbar)?;
        let k = t.knoten.find_children_ex("*").type_("Skeleton3D").owned(false).done().iter_shared().next()?.cast::<Skeleton3D>();
        let i = ["head", "kopf"].iter().map(|n| k.find_bone(&format!("{}_{n}", t.sorte.name()))).find(|i| *i >= 0)?;
        Some((k.get_global_transform() * k.get_bone_global_pose(i).origin, t.lage?.1))
    }
}
