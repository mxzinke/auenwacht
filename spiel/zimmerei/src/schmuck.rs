//! What a travelling master leaves on a roof. Made for itself and put on the finished house, so that it can grow there.
use super::*;
use dach::{Dach, LATTE};
use std::f32::consts::PI;
use turm::GOLD;

/// The big roof of a house: its shape, and where its local x points.
#[derive(Clone, Debug, PartialEq)]
pub struct Form {
    pub(super) dach: Dach,
    achse: [f32; 3],
    /// Thatch is thicker than tiles.
    bett: f32,
    /// The floor its height is counted from.
    pub(super) boden: f32,
}
/// How many masters are on the road.
pub const ARTEN: u8 = 3;
const MENNIGE: V = V(0.62, 0.075, 0.035);
const GRUEN: V = V(0.07, 0.26, 0.13);

/// Near and far picture of what master `wer` puts on the roof of this house. None if it has no big one.
pub fn schmuck(bau: &Bau, wer: u8) -> Option<[Vec<Netz>; 2]> {
    let form = bau.form.as_ref()?;
    let achse = V(form.achse[0], form.achse[1], form.achse[2]);
    // Dormers, chimneys and turrets: no tile goes through them.
    let hoch = Hindernis::neu(&bau.nah, if wer == 1 { form.boden + form.dach.h } else { f32::MAX });
    Some([true, false].map(|nah| {
        let mut w = Werk { netze: vec![], nah, los: Los(5 + wer as u64), ursprung: X * 0., achse: X, blaetter: vec![], loecher: vec![], steht: vec![] };
        w.lokal(Y * form.boden, achse, |w| match wer {
            0 => drachen(w, &form.dach, form.bett),
            1 => herzen(w, &form.dach, form.bett, &hoch),
            _ => reiter(w, &form.dach),
        });
        if wer == 2 {
            // He builds everything by eye. The further up, the worse.
            let fuss = form.boden + form.dach.first() - 0.5;
            for p in w.netze.iter_mut().flat_map(|n| &mut n.ort) {
                let h = (p[1] - fuss).max(0.);
                let v = achse * (0.1 * h + 0.035 * h * h);
                *p = [p[0] + v.0, p[1] - 0.03 * h * h, p[2] + v.2];
            }
        }
        w.netze
    }))
}
/// Everything over the eaves, in a grid seen from above.
struct Hindernis(std::collections::HashMap<(i32, i32), Vec<[V; 3]>>);
impl Hindernis {
    fn neu(netze: &[Netz], ab: f32) -> Self {
        let mut m = std::collections::HashMap::<_, Vec<_>>::new();
        for n in netze {
            for d in n.index.as_chunks::<3>().0 {
                let e = d.map(|i| n.ort[i as usize]).map(|[x, y, z]| V(x, y, z));
                if e.iter().all(|p| p.1 < ab) {
                    continue;
                }
                let feld = |k: fn(&V) -> f32, g: fn(f32, f32) -> f32| e.iter().map(k).reduce(g).unwrap().floor() as i32;
                for i in feld(|p| p.0, f32::min)..=feld(|p| p.0, f32::max) {
                    for j in feld(|p| p.2, f32::min)..=feld(|p| p.2, f32::max) {
                        m.entry((i, j)).or_default().push(e);
                    }
                }
            }
        }
        Self(m)
    }
    /// Is there something over this point?
    fn ueber(&self, p: V) -> bool {
        self.0.get(&(p.0.floor() as i32, p.2.floor() as i32)).is_some_and(|v| {
            v.iter().any(|[a, b, c]| {
                let n = (*b - *a).kreuz(*c - *a).1;
                if n.abs() < 1e-7 {
                    return false;
                }
                let (u, v) = ((p - *a).kreuz(*c - *a).1 / n, (*b - *a).kreuz(p - *a).1 / n);
                u >= 0. && v >= 0. && u + v <= 1. && a.1 + u * (b.1 - a.1) + v * (c.1 - a.1) > p.1 + 0.12
            })
        })
    }
}
/// Two dragons look out from the ends of the ridge, and a carved comb runs between them.
fn drachen(w: &mut Werk, d: &Dach, bett: f32) {
    let (oben, ende) = (d.first() + LATTE + 0.02 + bett, d.tiefe(0.));
    for r in [-1., 1.] {
        w.lokal(V(0., oben, r * ende), Z * r, |w| {
            // Along +x out over the street.
            let hals: [(f32, f32, f32); 9] = [
                (-1.1, 0.02, 0.13),
                (-0.45, 0.07, 0.17),
                (0.02, 0.24, 0.17),
                (0.28, 0.58, 0.15),
                (0.3, 0.95, 0.135),
                (0.38, 1.24, 0.15),
                (0.6, 1.37, 0.165),
                (0.86, 1.3, 0.12),
                (1.12, 1.22, 0.085),
            ];
            let ring = |i: usize| {
                let (x, y, g) = hals[i];
                let (a, b) = (hals[i.max(1) - 1], hals[(i + 1).min(8)]);
                let lauf = V(b.0 - a.0, b.1 - a.1, 0.).eins();
                let quer = V(-lauf.1, lauf.0, 0.);
                (0..=8).map(|j| V(x, y, 0.) + quer * (g * (PI * j as f32 / 4.).cos()) + Z * (g * 0.72 * (PI * j as f32 / 4.).sin())).collect::<Vec<_>>()
            };
            let n = if w.nah { 1 } else { 2 };
            let teile: Vec<_> = (0..9).step_by(n).map(ring).collect();
            for (k, paar) in teile.windows(2).enumerate() {
                let c = if k * n % 2 == 0 { MENNIGE } else { MENNIGE * 0.8 };
                w.zug_offen(0.1 + 0.08 * (k * n) as f32, Brett, c, paar);
            }
            // The nose is closed by a snout with a grin below it.
            w.block(0.75, Brett, MENNIGE * 1.1, V(1.13, 1.23, 0.), V(0.1, 0.15, 0.15));
            w.balken(0.76, Brett, MENNIGE * 0.7, V(0.6, 1.17, 0.), V(1.02, 1.0, 0.), 0.07, 0.17);
            w.balken(0.8, Tuch, V(1.3, 0.12, 0.05), V(0.75, 1.13, 0.), V(1.28, 1.07, 0.), 0.03, 0.08);
            for s in [-1., 1.] {
                w.rund(0.82, Eisen, GOLD, V(0.68, 1.43, s * 0.08), V(0.71, 1.44, s * 0.15), 0.055);
                w.balken(0.85, Eisen, GOLD * 0.8, V(0.52, 1.46, s * 0.09), V(0.2, 1.72, s * 0.16), 0.055, 0.055);
            }
            // Mane.
            for (i, &(x, y, g)) in hals[1..7].iter().enumerate() {
                let a = hals[i];
                let l = V(x - a.0, y - a.1, 0.).eins();
                let q = V(-l.1, l.0, 0.);
                let p = V(x, y, 0.) + q * (g * 0.8);
                w.zacke(0.3 + 0.08 * i as f32, GOLD, p - l * 0.13, p + l * 0.1, p + q * 0.27 - l * 0.16);
            }
        });
    }
    let n = ((2. * ende - 2.6) / 0.42).floor().max(1.) as i32;
    for i in 0..=n {
        let z = (i as f32 / n as f32 - 0.5) * (2. * ende - 2.6);
        let (hoch, c) = if i % 2 == 0 { (0.42, GOLD) } else { (0.3, GRUEN * 1.6) };
        w.lokal(V(0., oben, z), Z, |w| w.zacke(0.9 + 0.08 * i as f32 / n as f32, c, X * -0.17 - Y * 0.06, X * 0.17 - Y * 0.06, Y * hoch));
    }
}
/// Glazed tiles all over the roof: diamonds along eaves and ridge, and a heart wherever there is room for a whole one.
fn herzen(w: &mut Werk, d: &Dach, bett: f32, hoch_ist: &Hindernis) {
    let linie = d.linie();
    let ganz = linie[8][2];
    let tief = d.tiefe(0.5);
    let (breit, hoch) = (0.24, 0.3);
    let (reihen, spalten) = (((ganz - 0.5) / hoch) as i32, (tief / breit) as i32 - 1);
    let blau = dach::dachton(Ziegel, V(0.055, 0.17, 0.34));
    let creme = dach::dachton(Ziegel, V(0.8, 0.66, 0.42));
    // Rows from the top, each with half its width in tiles. The lobes of a heart leave the middle free.
    let herz = [(2., 0.5), (2.5, 0.), (3., 0.), (2.5, 0.), (2., 0.), (0.5, 0.), (0., 0.)];
    let raute = [(0., 0.), (0.5, 0.), (1., 0.), (0.5, 0.), (0., 0.)];
    for r in [-1., 1.] {
        // The six corners of the tile in row `j`, `x` tiles from the middle. Rows are counted from the ridge.
        let ziegel = |j: i32, x: f32| {
            let (l, x) = (0.34 + j as f32 * hoch, x * breit);
            let p = |l: f32, x: f32, hub: f32| d.punkt(&linie, r, l, -r * x / tief, LATTE + bett + hub);
            let (a, b) = (x - breit * 0.47, x + breit * 0.47);
            [
                p(l, a, 0.075),
                p(l + hoch * 0.8, a, 0.115),
                p(l + hoch * 1.04, x - breit * 0.22, 0.12),
                p(l + hoch * 1.04, x + breit * 0.22, 0.12),
                p(l + hoch * 0.8, b, 0.115),
                p(l, b, 0.075),
            ]
        };
        let (ursprung, achse) = (w.ursprung, w.achse);
        let frei = |e: &[V; 6]| [0, 2, 3, 5].iter().all(|&k| !hoch_ist.ueber(ursprung + achse * e[k].0 + Y * e[k].1 + achse.kreuz(Y) * e[k].2));
        let mut belegt = std::collections::HashSet::new();
        // All of the figure with its top in row `oben`, or nothing: no half hearts beside a dormer.
        let mut lege = |w: &mut Werk, form: &[(f32, f32)], oben: i32, mitte: i32, farbe: &dyn Fn(i32, f32) -> V| {
            let mut alle = vec![];
            for (i, &(halb, luecke)) in form.iter().enumerate() {
                let mut x = -halb;
                while x <= halb {
                    if x.abs() >= luecke {
                        alle.push((oben + i as i32, mitte as f32 + x, farbe(i as i32, x)));
                    }
                    x += 1.;
                }
            }
            let platz = |&(j, x, _): &(i32, f32, V)| (0..reihen).contains(&j) && x.abs() < spalten as f32 && !belegt.contains(&(j, (x * 2.) as i32)) && frei(&ziegel(j, x));
            if !alle.iter().all(platz) {
                return false;
            }
            for (j, x, c) in alle {
                belegt.extend((-2..=2).flat_map(|a| (-3..=3).map(move |b| (j + a, (x * 2.) as i32 + b))));
                let mut e = ziegel(j, x).to_vec();
                if r > 0. {
                    e.reverse();
                }
                // Laid from the eaves upwards, one side after the other.
                let f = 0.04 + 0.46 * (r + 1.) * 0.5 + 0.46 * (1. - j as f32 / reihen as f32);
                let c = c * w.los.zw(0.85, 1.15);
                w.flaeche(f.min(0.98), Ziegel, c, &e);
            }
            true
        };
        let rot = |_: i32, _: f32| MENNIGE * 1.7;
        // As near as possible to a quarter from each end and half-way up.
        let hoehe = (reihen - 7) / 4 * 2;
        for seite in [-0.5, 0.5] {
            let soll = (seite * spalten as f32) as i32;
            let mut orte: Vec<_> = (-spalten..=spalten).flat_map(|x| [0, 2, -2].map(|h| (hoehe + h, x))).filter(|o| (o.1 as f32 * seite) >= 0.).collect();
            orte.sort_by_key(|o| (o.1 - soll).abs() * 2 + (o.0 - hoehe).abs());
            let _ = orte.into_iter().any(|(h, x)| lege(w, &herz, h, x, &rot));
        }
        let blume = |i: i32, x: f32| if i == 2 && x == 0. { creme } else { blau };
        for oben in [0, (reihen - 5) / 2 * 2] {
            for i in -9..=9 {
                lege(w, &raute, oben, i * 7, &blume);
            }
        }
    }
}
/// A turret on the ridge with a bell, a hat and a cock. It is not straight, and it is not meant to be.
fn reiter(w: &mut Werk, d: &Dach) {
    let fuss = d.first() - 0.55;
    let m = V(0., fuss, d.tiefe(0.) - 1.95);
    let r = 0.62;
    let n = if w.nah { 12 } else { 6 };
    w.kranz(0.12, Schindel, V(0.1, 0.25, 0.5), m, &[(r + 0.62, -0.1), (r + 0.26, 0.75), (r + 0.06, 1.0), (0., 1.0)], n);
    let b = m + Y * 0.92;
    for i in 0..6 {
        let k = kreis(PI * (i as f32 + 0.5) / 3.) * (r - 0.1);
        w.brett(0.25 + 0.03 * i as f32, EICHE * 1.2, b + k, b + k + Y * 1.12, 0.13);
        let k2 = kreis(PI * (i as f32 + 1.5) / 3.) * (r - 0.1);
        w.brett(0.42, HOLZ, b + k + Y * 0.36, b + k2 + Y * 0.36, 0.08);
    }
    w.brett(0.5, EICHE, b + X * -r + Y * 1.02, b + X * r + Y * 1.02, 0.1);
    turm::bronze(w, 0.6, b + Y * 0.4, 0.24);
    let oben = b + Y * 1.08;
    // Not `turm::kegel`: that one belongs to the time in which houses grow.
    let hut = [(r + 0.3, -0.05), (r + 0.12, 0.2), (0.42, 0.62), (0.24, 1.15), (0.1, 1.75), (0.03, 2.2)];
    for (i, p) in hut.windows(2).enumerate() {
        w.kranz(0.65 + 0.05 * i as f32, Schindel, if i % 2 == 0 { MENNIGE * 1.1 } else { V(1.1, 0.75, 0.3) }, oben, &[(p[0].0, p[0].1), (p[1].0, p[1].1)], n);
    }
    w.kranz(0.64, Brett, HOLZ * 0.6, oben, &[(0., -0.05), (r + 0.3, -0.05)], n);
    w.brett(0.92, METALL, oben + Y * 2.1, oben + Y * 2.75, 0.05);
    wetterhahn::wetterhahn(w, oben + Y * 2.7, X, 0.95);
}
impl Form {
    pub(super) fn neu(dach: &Dach, achse: V, stroh: bool) -> Self {
        Self { dach: dach.clone(), achse: achse.ort(), bett: if stroh { 0.2 } else { 0. }, boden: 0. }
    }
}
impl Werk {
    /// A carved tooth: broad at `a` to `b`, ending at `spitze`, both sides painted.
    fn zacke(&mut self, f: f32, c: V, a: V, b: V, spitze: V) {
        let dick = (b - a).kreuz(spitze - a).eins() * 0.035;
        let m = (a + b) * 0.5;
        let bauch = |s: f32| m + (spitze - m) * 0.45 + (b - a) * (s * 0.52);
        let rand = [a, b, bauch(1.), spitze, bauch(-1.)];
        self.flaeche(f, Brett, c, &rand.map(|p| p + dick));
        let mut hinten = rand.map(|p| p - dick);
        hinten.reverse();
        self.flaeche(f, Brett, c, &hinten);
        for i in 0..5 {
            let (p, q) = (rand[i], rand[(i + 1) % 5]);
            self.flaeche(f, Brett, c * 0.8, &[p + dick, p - dick, q - dick, q + dick]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Every roof a master may climb can carry what he brings, and it grows from nothing to the whole.
    #[test]
    fn auf_jedes_dach_passt_jeder_schmuck() {
        for art in Art::ALLE {
            let bau = baue(art, 3);
            assert_eq!(bau.form.is_some(), bau.dachdecker.is_some(), "{art:?}");
            for wer in (0..ARTEN).filter(|_| bau.form.is_some()) {
                for netze in schmuck(&bau, wer).unwrap() {
                    let folge: Vec<f32> = netze.iter().flat_map(|n| &n.folge).copied().collect();
                    assert!(folge.len() > 60 && folge.iter().all(|f| (0. ..1.).contains(f)), "{art:?} {wer} {}", folge.len());
                    let (von, bis) = folge.iter().fold((1f32, 0f32), |a, f| (a.0.min(*f), a.1.max(*f)));
                    assert!(bis - von > 0.4, "{art:?} {wer} {von} {bis}");
                    // It sits on the roof, not in the air and not in the parlour.
                    let first = bau.form.as_ref().unwrap().boden + bau.form.as_ref().unwrap().dach.first();
                    let oben = netze.iter().flat_map(|n| &n.ort).map(|p| p[1]).fold(0., f32::max);
                    assert!((first - 0.6..first + 5.).contains(&oben), "{art:?} {wer} {oben} {first}");
                }
            }
        }
    }
}
