//! What lies in heaps on a farm: hay in stacks and in the crib, dung behind the house.
use super::*;
use std::f32::consts::{PI, TAU};

/// Fresh from the meadow it is a little greener than straw.
const HEU: V = V(0.93, 0.6, 0.21);

/// A kind of haystack: how far it reaches, how high it is, how lumpy, how far its top leans over, and what belongs to it.
struct Art {
    weit: f32,
    hoch: f32,
    beule: f32,
    neigt: f32,
    profil: &'static [(f32, f32)],
    dazu: Dazu,
}
#[derive(PartialEq)]
enum Dazu {
    /// The pole it was stacked around.
    Stange,
    /// Somebody left the fork in it.
    Gabel,
    /// Ropes with stones at their ends, against the wind.
    Seile,
}
/// Share of the reach and of the height, from the foot to the top.
const SPITZ: &[(f32, f32)] = &[(1.03, -0.17), (1., 0.05), (0.93, 0.2), (0.8, 0.38), (0.62, 0.57), (0.41, 0.75), (0.2, 0.91), (0., 1.)];
const RUND: &[(f32, f32)] = &[(1.02, -0.2), (1., 0.06), (0.95, 0.28), (0.85, 0.5), (0.69, 0.7), (0.47, 0.86), (0.23, 0.96), (0., 1.)];
/// One more line here is one more kind of stack.
const ARTEN: [Art; 3] = [
    Art { weit: 0.84, hoch: 1.5, beule: 0.09, neigt: 0.07, profil: SPITZ, dazu: Dazu::Stange },
    Art { weit: 0.87, hoch: 0.98, beule: 0.13, neigt: 0.1, profil: RUND, dazu: Dazu::Gabel },
    Art { weit: 0.84, hoch: 1.24, beule: 0.1, neigt: 0.06, profil: RUND, dazu: Dazu::Seile },
];

/// A heap that nobody has turned on a wheel.
struct Huegel {
    p: V,
    x: f32,
    z: f32,
    hoch: f32,
    beule: f32,
    /// Lumps as big as a fork carries.
    grob: f32,
    neigt: V,
    /// 2 is an ellipse, more fills the corners of a box.
    eck: f32,
    profil: &'static [(f32, f32)],
    los: [f32; 4],
}
impl Huegel {
    /// The skin at an angle and at a share of the way up.
    fn punkt(&self, a: f32, t: f32) -> V {
        let q = t.clamp(0., 1.) * (self.profil.len() - 1) as f32;
        let k = (q as usize).min(self.profil.len() - 2);
        let (von, bis, u) = (self.profil[k], self.profil[k + 1], q - k as f32);
        let (r, y) = (von.0 + (bis.0 - von.0) * u, von.1 + (bis.1 - von.1) * u);
        let l = &self.los;
        let wirr = 0.45 * (2. * a + l[0] + 2.2 * t).sin() + 0.34 * (3. * a + l[1] - 3.1 * t).sin() + 0.21 * (5. * a + l[2] + 5. * t).sin();
        let (s, c) = a.sin_cos();
        let bogen = (s.abs().powf(self.eck) + c.abs().powf(self.eck)).powf(-1. / self.eck);
        let r = r * bogen * (1. + self.beule * wirr);
        let hebt = 1. + self.beule * 0.7 * (2. * a + l[3]).sin() * (1. - t);
        let grob = self.grob * ((5. * a + l[2] + 9. * t).sin() * (3. * a - l[1] - 13. * t).cos() + 0.5 * (8. * a - 11. * t + l[0]).sin()) * (1. - t * t) * (t * 5.).min(1.);
        let (r, y) = (r + 0.7 * grob * bogen, y + grob * 0.8 * t.min(0.6));
        self.p + V(s * r * self.x, y * self.hoch * hebt, c * r * self.z) + self.neigt * (t * t)
    }
    fn normale(&self, a: f32, t: f32) -> V {
        let e = 0.04;
        let quer = self.punkt(a + e, t) - self.punkt(a - e, t);
        let n = quer.kreuz(self.punkt(a, t + e) - self.punkt(a, t - e));
        if n.lang() < 1e-5 || t > 0.985 { Y } else { n.eins() }
    }
    /// The skin itself, `ton` for each angle and height.
    fn haut(&self, w: &mut Werk, f: f32, s: Stoff, ton: impl Fn(f32, f32) -> V) {
        let n = if !w.nah {
            8
        } else if self.grob > 0. {
            30
        } else {
            20
        };
        let fein = if w.nah && self.grob > 0. { 2 } else { 1 };
        let m = if w.nah { fein * (self.profil.len() - 1) } else { (self.profil.len() - 1) / 2 };
        for i in 0..n {
            for k in 0..m {
                let a = |i: usize| TAU * i as f32 / n as f32;
                let t = |k: usize| k as f32 / m as f32;
                let mut e = vec![(i, k), (i + 1, k), (i + 1, k + 1)];
                if k + 1 < m {
                    e.push((i, k + 1));
                }
                // Four corners need not be flat, where the hay fills a box they are not.
                for d in 2..e.len() {
                    let e = [e[0], e[d - 1], e[d]];
                    let p = e.map(|(i, k)| self.punkt(a(i), t(k)));
                    let flach = (p[1] - p[0]).kreuz(p[2] - p[0]).eins();
                    let weich = e.map(|(i, k)| {
                        let v = self.normale(a(i), t(k));
                        if v.punkt(flach) < 0.75 { (v + flach * 1.5).eins() } else { v }
                    });
                    w.gebogen(f, s, X, &p, &weich, 0.);
                    if s != Erde {
                        // The stalks run downhill.
                        let um = 0.8 * (self.x + self.z);
                        w.bild(s, &e.map(|(i, k)| [self.punkt(a(i), t(k)).1 * 0.9 + i as f32 * 0.23, a(i) * um]));
                    }
                    w.toene(s, &e.map(|(i, k)| ton(a(i), t(k))));
                }
            }
        }
    }
    /// Loose wisps on the skin between two heights, each combed downhill and lifting at its end.
    fn wische(&self, w: &mut Werk, f: f32, s: Stoff, anzahl: usize, [tief, hoch]: [f32; 2], [lang, breit]: [f32; 2], c: V) {
        for j in 0..anzahl {
            let a = j as f32 * 2.39996 + w.los.zw(-0.2, 0.2);
            let t = tief + (hoch - tief) * ((j as f32 + 0.5) / anzahl as f32).powf(1.25);
            let (p, n) = (self.punkt(a, t), self.normale(a, t));
            let ab = self.punkt(a, t - 0.06) - self.punkt(a, t + 0.02);
            let quer = n.kreuz(ab).eins();
            let d = (ab.eins() + quer * w.los.zw(-0.55, 0.55)).eins();
            let (l, b) = (lang * w.los.zw(0.6, 1.25), breit * w.los.zw(0.6, 1.3));
            // It leaves the skin where that bends away below it.
            let ende = p + d * l + n * w.los.zw(0.015, 0.07);
            let (hell, gruen) = (w.los.zw(0.78, 1.3), w.los.zw(0.94, 1.08));
            wisch(w, f, s, V(c.0 * hell, c.1 * hell * gruen, c.2 * hell), [p + n * 0.006, p + d * (l * 0.5) + n * 0.024, ende], n, b);
        }
    }
}
/// One wisp from its root over its middle to its tip, seen from `n`.
fn wisch(w: &mut Werk, f: f32, s: Stoff, c: V, [a, m, e]: [V; 3], n: V, b: f32) {
    let quer = n.kreuz(e - a).eins() * (b * 0.5);
    let l = (e - a).lang();
    let unten = [a - quer * 0.5, m - quer, m + quer, a + quer * 0.5];
    w.gebogen(f, s, c, &unten, &gebeugt(&unten, n), 0.);
    w.bild(s, &[[0., 0.], [l * 0.45, 0.], [l * 0.45, b], [0., b]]);
    let spitze = [m - quer, e, m + quer];
    w.gebogen(f, s, c * 1.12, &spitze, &gebeugt(&spitze, n), 0.);
    w.bild(s, &[[l * 0.45, 0.], [l * 0.9, b * 0.5], [l * 0.45, b]]);
}
/// The light of the skin below, but never against the face itself.
fn gebeugt(p: &[V], n: V) -> Vec<V> {
    let flach = (p[1] - p[0]).kreuz(p[2] - p[0]).eins();
    vec![if flach.punkt(n) < 0.8 { (flach * 1.5 + n).eins() } else { n }; p.len()]
}
/// A haystack, `art` any number.
pub fn haufen(w: &mut Werk, p: V, f: f32, art: usize) {
    let k = &ARTEN[art % ARTEN.len()];
    // Near and far are the same heap, whatever was built before.
    let mut gleich = Los(art as u64 * 7919 + 5);
    let los: [f32; 4] = std::array::from_fn(|_| gleich.zw(0., TAU));
    let nach = kreis(los[3]) * k.neigt;
    let h = Huegel { p, x: k.weit, z: k.weit, hoch: k.hoch, beule: k.beule, grob: 0., neigt: nach, eck: 2., profil: k.profil, los };
    // Darker at the foot, where the damp climbs up.
    let fern = if w.nah { 0.92 } else { 1.05 };
    w.geschuettet(Stroh, |w| h.haut(w, f, Stroh, |a, t| HEU * ((0.7 + 0.42 * (t * 2.2).min(1.) + 0.07 * (7. * a + 9. * t).sin()) * fern)));
    let oben = h.punkt(0., 1.);
    match k.dazu {
        Dazu::Stange => w.balken(f, Balken, EICHE * 1.3, oben - Y * 0.2, oben + V(0.015, 0.17, 0.01), 0.055, 0.055),
        Dazu::Gabel => {
            let (a, t) = (los[0], 0.62);
            let fuss = h.punkt(a, t) - h.normale(a, t) * 0.12;
            let d = (kreis(a) * 0.5 + Y).eins();
            w.balken(f, Balken, HOLZ * 1.1, fuss, fuss + d * 1.05, 0.034, 0.034);
        }
        Dazu::Seile => {}
    }
    if !w.nah {
        return;
    }
    w.geschuettet(Stroh, |w| h.wische(w, f, Stroh, 96, [0.12, 0.97], [0.3, 0.075], HEU * 1.12));
    if k.dazu == Dazu::Seile {
        for (i, a) in [los[1], los[1] + 1.75].into_iter().enumerate() {
            let punkt = |s: f32| {
                // Over the top and down the other side.
                let (a, t) = if s < 0. { (a, 1. + s) } else { (a + PI, 1. - s) };
                h.punkt(a, t) + h.normale(a, t) * (0.022 + 0.012 * i as f32)
            };
            let enden = [-0.78, 0.74];
            for j in 0..14 {
                let s = |j: usize| enden[0] + (enden[1] - enden[0]) * j as f32 / 14.;
                w.balken(f, Tuch, STROH * 0.34, punkt(s(j)), punkt(s(j + 1)), 0.028, 0.028);
            }
            for s in enden {
                let q = punkt(s);
                let c = STEIN * w.los.zw(0.4, 0.55);
                w.kranz(f, Bruchstein, c, q - Y * 0.13, &[(0., -0.03), (0.075, 0.02), (0.085, 0.08), (0.04, 0.14), (0., 0.15)], 7);
            }
        }
    }
    // What the fork has dropped lies around it.
    for j in 0..34 {
        let u = kreis(j as f32 * 2.4);
        let r = k.weit * (0.98 + 0.12 * w.los.zw(0., 1.).powi(2));
        let q = kreis(w.los.zw(0., TAU)) * w.los.zw(0.06, 0.13);
        let m = p + u * r.min(0.88) + Y * w.los.zw(0.012, 0.03);
        let (ton, hebt) = (STROH * w.los.zw(0.8, 1.3), Y * w.los.zw(0., 0.03));
        w.brett(f, ton, m - q, m + q + hebt, 0.011);
    }
}
/// Hay that fills a trough up to its rim and hangs over it. `p` is the middle of the bottom, x and z half its inner size.
pub fn krippe(w: &mut Werk, p: V, [x, z]: [f32; 2], rand: f32) {
    let los: [f32; 4] = std::array::from_fn(|_| w.los.zw(0., TAU));
    let h = Huegel { p: p + Y * (rand - 0.13), x, z, hoch: 0.34, beule: 0.1, grob: 0., neigt: X * 0., eck: 9., profil: RUND, los };
    w.geschuettet(Stroh, |w| h.haut(w, 1., Stroh, |a, t| HEU * (0.62 + 0.5 * t + 0.06 * (5. * a + 8. * t).sin())));
    if !w.nah {
        return;
    }
    w.geschuettet(Stroh, |w| h.wische(w, 1., Stroh, 70, [0.3, 0.99], [0.26, 0.06], HEU * 1.15));
    for j in 0..26 {
        // Pulled out by a muzzle and left hanging.
        let s = if j % 3 == 0 { -1. } else { 1. };
        let m = p + V(w.los.zw(-0.92, 0.92) * x, rand + w.los.zw(0.01, 0.05), s * z * 0.9);
        let aus = V(w.los.zw(-0.1, 0.1), w.los.zw(-0.13, 0.02), s * w.los.zw(0.08, 0.17));
        let ton = STROH * w.los.zw(0.9, 1.4);
        w.brett(1., ton, m - aus * 0.7 + Y * 0.05, m + aus, 0.011);
    }
}
/// Straw and dung from the stable between two boards. It is warm inside: snow does not stay on it (`Werk::geschuettet`), and on a cold
/// morning it steams, see bild::hof.
pub fn mist(w: &mut Werk) {
    const MIST: V = V(0.27, 0.15, 0.066);
    let los: [f32; 4] = std::array::from_fn(|_| w.los.zw(0., TAU));
    let h = Huegel { p: V(0.03, 0., 0.02), x: 0.84, z: 0.78, hoch: 0.62, beule: 0.2, grob: 0.13, neigt: V(0.06, 0., -0.08), eck: 2.6, profil: RUND, los };
    w.geschuettet(Erde, |w| h.haut(w, 0.4, Erde, |a, t| MIST * (0.8 + 0.35 * t + 0.2 * (3. * a + 11. * t).sin() * (4. * a - 5. * t).cos())));
    if !w.nah {
        return;
    }
    for (a, e) in [(V(-0.98, 0., -0.84), V(0.98, 0., -0.84)), (V(0.96, 0., -0.86), V(0.96, 0., 0.4))] {
        for k in 0..2 {
            let ton = HOLZ * w.los.zw(0.62, 0.8);
            w.balken(0.2, Brett, ton, a + Y * (0.12 + 0.24 * k as f32), e + Y * (0.13 + 0.24 * k as f32), 0.22, 0.05);
        }
        w.pfahl(0.2, a - Y * 0.2, 0.78, 0.09);
        w.pfahl(0.2, e - Y * 0.2, 0.74, 0.09);
    }
    // Forkfuls that have not yet sunk in, and some that rolled down.
    w.geschuettet(Erde, |w| {
        for j in 0..16 {
            let a = j as f32 * 2.4 + 0.7;
            let t = if j < 6 { 0.04 } else { w.los.zw(0.2, 0.95) };
            let q = h.punkt(a, t) - Y * 0.02;
            let r = w.los.zw(0.07, 0.15);
            let c = MIST * w.los.zw(0.7, 1.5);
            w.kranz(0.7, Erde, c, q, &[(r, -0.04), (r * 0.9, r * 0.22), (r * 0.5, r * 0.42), (0., r * 0.48)], 6);
        }
    });
    // Yesterday's litter is still bright, the older has taken the colour of the rest.
    w.gewischt(|w| {
        h.wische(w, 0.9, Brett, 46, [0.1, 0.75], [0.2, 0.05], STROH * 0.42);
        h.wische(w, 1., Brett, 44, [0.62, 1.], [0.24, 0.05], STROH * 0.86);
        for _ in 0..34 {
            let (a, t) = (w.los.zw(0., TAU), w.los.zw(0.25, 1.));
            let q = h.punkt(a, t) + h.normale(a, t) * 0.012;
            let d = (kreis(w.los.zw(0., TAU)) + Y * w.los.zw(-0.2, 0.5)).eins() * w.los.zw(0.05, 0.13);
            let ton = STROH * w.los.zw(0.5, 1.15);
            w.balken(1., Brett, ton, q - d, q + d, 0.012, 0.012);
        }
    });
}
/// Where the steam comes out of the dung.
pub const DAMPF: [f32; 3] = [0.06, 0.6, -0.04];
