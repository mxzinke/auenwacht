//! Cloth that the wind takes: flags on a mast and long cloths on a wall. Drawn flat here, godot/shader/fahne.gdshaderinc moves it.
use super::*;

/// A flag on its mast. The mast itself is up to whoever hangs it.
pub struct Fahne {
    /// Along the wind and down the mast, in metres. The length counts in steps of ten centimetres, up to three metres.
    pub lang: f32,
    pub hoch: f32,
    /// How much narrower it is at its end, and how deep that end is cut, as a share of the length.
    pub spitz: f32,
    pub kerbe: f32,
    pub zeichen: Zeichen,
}
/// What is on it. Each has its own painter in fahne.gdshaderinc.
#[derive(Clone, Copy, PartialEq)]
pub enum Zeichen {
    /// The arms of the lord, gold on red.
    Wappen,
    /// The colour alone, with a strip of linen at the mast.
    Keines,
    /// The arms of another lord: which layer of the painted cloths, see `heraldik` and bild/src/wappen.rs.
    Gemalt(u8),
}
/// Kinds of the mark in u: 4 apart, the share along the cloth counts in between.
const MARKE: f32 = 32.;
const KEINES: f32 = 30.;
const BEHANG: f32 = 60.;
/// On a painted cloth v begins a little above ten for the first layer, above twenty for the second.
fn lage(t: Option<u8>) -> f32 {
    t.map_or(0., |t| 10. * (t as f32 + 1.) + 1.)
}

/// Gives the triangle laid last its marks. Cloth is shown at half scale (formen::schicht), they count whole.
fn marke(w: &mut Werk, art: f32, tafel: Option<u8>, uv: [[f32; 2]; 3]) {
    let n = w.netze.iter_mut().find(|n| matches!(n.stoff, Tuch | Pflanze)).unwrap();
    let ende = n.uv.len();
    n.uv[ende - 3..].copy_from_slice(&uv.map(|[u, v]| [2. * (MARKE + 4. * art + u), 2. * (v + lage(tafel))]));
}
impl Fahne {
    /// `p` is where its upper edge meets the mast.
    pub fn haenge(&self, w: &mut Werk, f: f32, p: V, c: V) {
        let (n, m) = if w.nah { ((self.lang * 8.).ceil() as usize, if self.zeichen == Zeichen::Keines { 2 } else { 5 }) } else { (4, 1) };
        let tafel = if let Zeichen::Gemalt(t) = self.zeichen { Some(t) } else { None };
        let art = (self.lang * 10.).round().clamp(1., 30.) - 1. + if self.zeichen == Zeichen::Keines { KEINES } else { 0. };
        // Always along x of the whole house, whichever way the tower is turned: the shader finds the mast from there.
        let mast = w.ursprung + w.achse * p.0 + Y * p.1 + w.achse.kreuz(Y) * p.2;
        let alt = (w.ursprung, w.achse);
        (w.ursprung, w.achse) = (mast, X);
        let punkt = |i: usize, j: usize| {
            let (u, v) = (i as f32 / n as f32, j as f32 / m as f32);
            // The notch eats into the last third only.
            let u = u - self.kerbe * ((u - 0.66) / 0.34).max(0.) * (1. - (v * 2. - 1.).abs());
            let h = self.hoch * (1. - self.spitz * u);
            // A pennant narrows towards its middle line, a little below, for it is heavy.
            (V(u * self.lang, -(self.hoch - h) * 0.3 - h * v, 0.), [u, v])
        };
        for i in 0..n {
            let c = if i == 0 && w.nah && self.zeichen == Zeichen::Keines { LEINEN } else { c };
            for j in 0..m {
                let (a, b) = (punkt(i, j), punkt(i + 1, j + 1));
                for e in [[a, punkt(i, j + 1), b], [a, b, punkt(i + 1, j)]] {
                    for d in [e, [e[2], e[1], e[0]]] {
                        w.flaeche(f, Tuch, c, &d.map(|q| q.0));
                        marke(w, art, tafel, d.map(|q| q.1));
                    }
                }
            }
        }
        (w.ursprung, w.achse) = alt;
    }
}
/// A long pennant in one colour, `l` metres.
pub fn wimpel(w: &mut Werk, p: V, l: f32, c: V) {
    Fahne { lang: l, hoch: 0.5 * l, spitz: 0.68, kerbe: 0., zeichen: Zeichen::Keines }.haenge(w, 0.996, p, c);
}
/// The lord's own on the keep.
pub fn banner(w: &mut Werk, p: V) {
    Fahne { lang: 2.2, hoch: 1.13, spitz: 0., kerbe: 0.18, zeichen: Zeichen::Wappen }.haenge(w, 0.993, p, OXID);
}
/// The same with the arms of another lord.
pub fn banner_von(w: &mut Werk, p: V, tafel: u8) {
    Fahne { lang: 2.2, hoch: 1.13, spitz: 0., kerbe: 0.12, zeichen: Zeichen::Gemalt(tafel) }.haenge(w, 0.993, p, LEINEN);
}
/// A mast that stands on its own, `hoch` metres, and flies the arms of a lord.
pub fn mast(w: &mut Werk, hoch: f32, tafel: u8) {
    w.rund(0.2, Balken, EICHE, -Y * 0.5, Y * hoch, 0.06);
    if w.nah {
        w.kranz(0.55, Balken, turm::GOLD * 0.7, Y * hoch, &[(0.05, 0.), (0.09, 0.08), (0., 0.2)], 8);
    }
    banner_von(w, Y * (hoch - 0.08), tafel);
}

/// A long cloth with a swallowtail and a tower on it, hung from a pole on a wall. `p` is the middle of its upper edge, z looks away from the wall.
pub fn langbanner(w: &mut Werk, p: V, b: f32, h: f32, c: V) {
    behang(w, p, b, h, c, None);
}
/// The same with the arms of another lord.
pub fn langbanner_von(w: &mut Werk, p: V, b: f32, h: f32, tafel: u8) {
    behang(w, p, b, h, LEINEN, Some(tafel));
}
fn behang(w: &mut Werk, p: V, b: f32, h: f32, c: V, tafel: Option<u8>) {
    let (n, m) = if w.nah { ((h * 6.).ceil() as usize, 4) } else { (2, 2) };
    let art = BEHANG + ((b - 0.5) * 10.).round().clamp(0., 6.);
    let punkt = |i: usize, j: usize| {
        let (t, x) = (i as f32 / n as f32, j as f32 / m as f32);
        // Its foot runs out into two points.
        let tief = h * t + b * 0.42 * t.powi(3) * (0.5 - (2. * (x - 0.5).abs() - 0.5).abs()) * 2.;
        (p + V((x - 0.5) * b * (1. - 0.05 * t), -tief, 0.05), [x, tief / b])
    };
    for i in 0..n {
        for j in 0..m {
            let (a, b, c2, d) = (punkt(i + 1, j), punkt(i + 1, j + 1), punkt(i, j + 1), punkt(i, j));
            // Straight down the middle of each point, or it would look torn.
            for e in if j % 2 == 0 { [[a, b, d], [b, c2, d]] } else { [[a, b, c2], [a, c2, d]] } {
                w.flaeche(0.97, Tuch, c, &e.map(|q| q.0));
                marke(w, art, tafel, e.map(|q| q.1));
            }
        }
    }
    if w.nah {
        w.rund(0.96, Balken, HOLZ, p + V(-b * 0.62, 0.02, 0.05), p + V(b * 0.62, 0.02, 0.05), 0.035);
        for x in [-0.56, 0.56] {
            w.block(0.955, Eisen, METALL, p + V(b * x, 0.02, 0.), V(0.04, 0.05, 0.16));
        }
    }
}
