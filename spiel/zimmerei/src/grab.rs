//! A grave from the open pit to the green mound: earth, the sign at its head, and what somebody has laid on it.
//! All of it lies from the foot of the sign towards +z.
use super::*;

const ERDE: V = V(0.40, 0.27, 0.16);
/// The meadow in spring, summer, autumn and winter.
const RASEN: [V; 4] = [V(0.12, 0.32, 0.045), V(0.15, 0.32, 0.045), V(0.36, 0.35, 0.07), V(0.3, 0.32, 0.09)];
/// Half the pit and half the mound, and where their middle lies.
const HALB: [f32; 2] = [0.4, 0.93];
const MITTE: f32 = 1.12;

/// A soft heap over [-1, 1] squared: where a point lies, and its tone.
fn haufen(w: &mut Werk, [n, m]: [usize; 2], punkt: impl Fn(f32, f32) -> V, ton: impl Fn(f32, f32, &mut Los) -> V) {
    let p = |i: usize, j: usize| (i as f32 / n as f32 * 2. - 1., j as f32 / m as f32 * 2. - 1.);
    let normale = |(u, v): (f32, f32)| {
        const D: f32 = 0.02;
        let (x, z) = (punkt((u + D).min(1.), v) - punkt((u - D).max(-1.), v), punkt(u, (v + D).min(1.)) - punkt(u, (v - D).max(-1.)));
        let k = z.kreuz(x);
        if k.lang() > 1e-7 { k.eins() } else { Y }
    };
    let toene: Vec<Vec<V>> = (0..=m).map(|j| (0..=n).map(|i| p(i, j)).map(|(u, v)| ton(u, v, &mut w.los)).collect()).collect();
    for j in 0..m {
        for i in 0..n {
            let ecken = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)];
            let q = ecken.map(|(i, j)| p(i, j));
            w.gebogen(0.5, Erde, ERDE, &q.map(|(u, v)| punkt(u, v)), &q.map(normale), 0.);
            w.toene(Erde, &ecken.map(|(i, j)| toene[j][i]));
        }
    }
}
/// Clods that rolled off the spade.
fn schollen(w: &mut Werk, n: usize, wo: impl Fn(&mut Los) -> V) {
    for _ in 0..n {
        let p = wo(&mut w.los);
        let r = w.los.zw(0.03, 0.07);
        let ton = ERDE * w.los.zw(0.8, 1.1);
        w.kranz(0.5, Erde, ton, p, &[(r, -0.03), (r * 0.8, r * 0.7), (0., r)], 5);
    }
}
/// The mound. It settles, and turf takes it over week by week: 0 fresh, 3 green.
pub fn grabhuegel(alter: u8, saat: u64, jahreszeit: usize) -> Bau {
    modell([0.9, 2.], Los(saat * 31 + 5), |w, _| {
        let gruen = alter.min(3) as f32 / 3.;
        let hoch = 0.32 - 0.13 * gruen;
        let nm = if w.nah { [8, 14] } else { [4, 6] };
        let (a, b) = (w.los.zw(0., 6.), w.los.zw(0., 6.));
        let punkt = |u: f32, v: f32| {
            // Rounded at both ends.
            let rund = (1. - v.powi(4)).max(0.).sqrt();
            let k = ((1. - u * u).max(0.) * rund).max(0.);
            let welle = 0.02 * (5. * u + a).sin() * (7. * v + b).sin() * k;
            V(u * (HALB[0] * rund + 0.03), -0.06 + (hoch + 0.06) * k.sqrt() + welle, MITTE + v * HALB[1])
        };
        // Turf creeps up from the foot, the crown stays bare longest.
        let decke = |w: &mut Werk| {
            haufen(w, nm, punkt, |u, v, los| {
                let rand = u.abs().max(v.abs());
                let g = (gruen * 1.6 - 0.6 * (1. - rand) + los.zw(-0.2, 0.2) * gruen).clamp(0., 1.);
                (ERDE * (1. - g) + RASEN[jahreszeit % 4] * g) * los.zw(0.88, 1.1)
            })
        };
        // Snow does not stay on earth that has just been turned.
        if alter == 0 {
            w.geschuettet(Erde, decke)
        } else {
            decke(w)
        }
        if !w.nah {
            return;
        }
        for _ in 0..(gruen * 90.) as usize {
            let (u, v) = (w.los.zw(-0.95, 0.95), w.los.zw(-0.95, 0.95));
            if gruen < 0.9 && u.abs().max(v.abs()) < 0.9 - gruen * 0.8 {
                continue;
            }
            let h = w.los.zw(0.09, 0.19);
            platz::rasen(w, punkt(u, v) - Y * 0.02, h);
        }
        if alter < 2 {
            schollen(w, 7, |l| V(l.zw(-0.55, 0.55), 0., l.zw(0.3, 2.)));
        }
    })
}
/// The open pit: a trodden rim, and inside it is dark. Nothing is cut out of the meadow, the floor lies a hand above it.
pub fn grube(saat: u64) -> Bau {
    modell([1.1, 2.2], Los(saat * 17 + 3), |w, _| {
        let n = if w.nah { 28 } else { 12 };
        let los: Vec<f32> = (0..n).map(|_| w.los.zw(-1., 1.)).collect();
        let ring = |weit: f32, y: f32, rauh: f32| -> Vec<V> {
            (0..n)
                .map(|i| {
                    let (s, c) = (i as f32 / n as f32 * std::f32::consts::TAU).sin_cos();
                    // A rectangle with worn corners.
                    let eck = |x: f32| x.signum() * x.abs().powf(0.35);
                    let q = weit + rauh * los[i] * 0.04;
                    V(eck(s) * (HALB[0] - 0.05 + q), y + rauh * los[(i * 7) % n] * 0.018, MITTE + eck(c) * (HALB[1] + q))
                })
                .collect()
        };
        let ringe = [(0.26, -0.06, 1., ERDE * 1.05), (0.09, 0.17, 1., ERDE * 1.12), (0.01, 0.15, 0.6, ERDE * 0.7), (-0.04, 0.08, 0.2, ERDE * 0.16)];
        let zuege: Vec<_> = ringe.iter().map(|r| (ring(r.0, r.1, r.2), r.3)).collect();
        w.geschuettet(Erde, |w| {
            for paar in zuege.windows(2) {
                for i in 0..n {
                    let k = (i + 1) % n;
                    let p = [paar[0].0[i], paar[0].0[k], paar[1].0[k], paar[1].0[i]];
                    w.flaeche(0.5, Erde, ERDE, &p);
                    w.toene(Erde, &[paar[0].1, paar[0].1, paar[1].1, paar[1].1]);
                }
            }
            // In rings, so that it can follow the meadow.
            let mitte = V(0., 0.08, MITTE);
            for (a, b) in [(1., 0.6), (0.6, 0.3), (0.3, 0.)] {
                for i in 0..n {
                    let [p, q] = [i, (i + 1) % n].map(|i| zuege[3].0[i] - mitte);
                    let ecken = [mitte + p * a, mitte + q * a, mitte + q * b, mitte + p * b];
                    w.flaeche(0.5, Erde, ERDE * 0.12, &ecken[..if b > 0. { 4 } else { 3 }]);
                }
            }
        });
        if w.nah {
            schollen(w, 8, |l| V(l.zw(0.45, 0.62) * if l.zw(0., 1.) < 0.5 { -1. } else { 1. }, 0., l.zw(0.2, 2.1)));
        }
    })
}
/// What came out of it, beside it at -x.
pub fn aushub(saat: u64) -> Bau {
    modell([1.4, 2.2], Los(saat * 23 + 11), |w, _| {
        let nm = if w.nah { [7, 11] } else { [4, 5] };
        let a = w.los.zw(0., 6.);
        let punkt = |u: f32, v: f32| {
            let k = ((1. - u * u).max(0.) * (1. - v * v).max(0.)).sqrt();
            V(-0.82 + u * 0.3 * (1. - 0.3 * v * v), -0.05 + 0.5 * k * (1. + 0.16 * (4. * v + a).sin()), MITTE + v * 0.74)
        };
        w.geschuettet(Erde, |w| haufen(w, nm, punkt, |_, _, los| ERDE * los.zw(0.8, 1.14)));
        if w.nah {
            schollen(w, 9, |l| V(l.zw(-1.2, -0.5), 0., l.zw(0.3, 2.)));
        }
    })
}
/// The spade in the heap while nobody has it in hand.
pub fn grabspaten() -> Bau {
    modell([0.3, 0.3], Los(1), |w, _| {
        let (fuss, kopf) = (V(-0.8, 0.28, MITTE + 0.2), V(-0.95, 1.32, MITTE + 0.28));
        w.rund(0.5, Balken, HOLZ * 0.8, fuss, kopf, 0.02);
        w.rund(0.5, Balken, HOLZ * 0.7, kopf - Z * 0.08, kopf + Z * 0.08, 0.018);
        let auf = (kopf - fuss).eins();
        w.kasten(0.5, Eisen, METALL * 3.5, fuss - auf * 0.08, Z * 0.09, auf * 0.13, auf.kreuz(Z) * 0.012);
    })
}
type Form = fn(&mut Werk);
/// The signs at the head of a grave, picked by its number. Another kind is another line.
const ZEICHEN: [Form; 5] = [kreuz, dachkreuz, totenbrett, feldstein, eisenkreuz];
pub(crate) fn zeichen(w: &mut Werk, saat: u64) {
    ZEICHEN[saat as usize % ZEICHEN.len()](w);
}
fn stein_am_fuss(w: &mut Werk) {
    if w.nah {
        w.kranz(0.111, Bruchstein, STEIN, X * 0., &[(0.197, -0.233), (0.191, 0.1), (0.136, 0.17), (0., 0.171)], 8);
    }
}
fn kreuz(w: &mut Werk) {
    w.pfahl(0.264, -Y * 0.23, 1.4, 0.115);
    stein_am_fuss(w);
    w.block(0.457, Balken, EICHE, Y * 0.86, V(0.72, 0.115, 0.1));
    if w.nah {
        // Tied, not nailed.
        for s in [-1., 1.] {
            let (a, b) = (V(-0.09 * s, 0.78, 0.075), V(0.09 * s, 0.94, 0.075));
            w.rund(0.6, Tuch, STROH * 0.8, a, b, 0.016);
        }
    }
}
fn dachkreuz(w: &mut Werk) {
    w.pfahl(0.264, -Y * 0.23, 1.42, 0.1);
    stein_am_fuss(w);
    w.block(0.457, Balken, EICHE, Y * 0.8, V(0.6, 0.1, 0.09));
    // Two boards keep the rain off it.
    for s in [-1., 1.] {
        let (oben, unten) = (V(0., 1.3, 0.), V(0.46 * s, 0.94, 0.));
        let lang = unten - oben;
        w.kasten(0.6, Brett, HOLZ * 0.75, (oben + unten) * 0.5, lang * 0.5, Z * 0.13, lang.eins().kreuz(Z) * 0.017);
    }
}
fn totenbrett(w: &mut Werk) {
    let n = if w.nah { 8 } else { 3 };
    // A board with a round head, and in it a painted cross.
    let rand: Vec<V> = [V(-0.2, -0.2, 0.), V(0.2, -0.2, 0.)]
        .into_iter()
        .chain((0..=n).map(|i| {
            let (s, c) = (i as f32 / n as f32 * std::f32::consts::PI).sin_cos();
            V(0.2 * c, 0.98 + 0.22 * s, 0.)
        }))
        .collect();
    let holz = HOLZ * 0.66;
    w.flaeche(0.4, Brett, holz, &rand.iter().map(|&p| p + Z * 0.03).collect::<Vec<_>>());
    w.flaeche(0.4, Brett, holz, &rand.iter().rev().map(|&p| p - Z * 0.03).collect::<Vec<_>>());
    for (i, &a) in rand.iter().enumerate() {
        let b = rand[(i + 1) % rand.len()];
        w.flaeche(0.4, Brett, holz * 0.8, &[a + Z * 0.03, a - Z * 0.03, b - Z * 0.03, b + Z * 0.03]);
    }
    if w.nah {
        for s in [-1., 1.] {
            w.block(0.7, Brett, LEINEN * 0.8, V(0., 0.9, 0.033 * s), V(0.045, 0.4, 0.012));
            w.block(0.7, Brett, LEINEN * 0.8, V(0., 0.97, 0.033 * s), V(0.23, 0.045, 0.012));
        }
    }
}
fn feldstein(w: &mut Werk) {
    // Broad below, a shoulder, a rounded head; nobody has squared it.
    let profil = [(0.27, -0.2), (0.265, 0.2), (0.23, 0.5), (0.13, 0.66), (0., 0.69)];
    let n = if w.nah { 10 } else { 6 };
    let von = w.netze.iter().map(|n| (n.stoff, n.ort.len())).collect::<Vec<_>>();
    w.kranz(0.3, Bruchstein, STEIN * 0.82, X * 0., &profil, n);
    // Flat as a slab.
    for netz in &mut w.netze {
        let ab = von.iter().find(|v| v.0 == netz.stoff).map_or(0, |v| v.1);
        for p in &mut netz.ort[ab..] {
            p[2] *= 0.45;
        }
    }
    if w.nah {
        w.block(0.5, Bruchstein, STEIN * 0.45, V(0., 0.36, 0.105), V(0.035, 0.26, 0.02));
        w.block(0.5, Bruchstein, STEIN * 0.45, V(0., 0.41, 0.105), V(0.16, 0.035, 0.02));
    }
}
fn eisenkreuz(w: &mut Werk) {
    // Wrought by the smith, on a stone.
    let eisen = METALL * 2.2;
    w.kranz(0.111, Bruchstein, STEIN, X * 0., &[(0.24, -0.2), (0.22, 0.2), (0.15, 0.27), (0., 0.275)], if w.nah { 9 } else { 5 });
    w.rund(0.4, Eisen, eisen, Y * 0.2, Y * 1.22, 0.022);
    w.rund(0.5, Eisen, eisen, V(-0.27, 0.9, 0.), V(0.27, 0.9, 0.), 0.02);
    if !w.nah {
        return;
    }
    for p in [Y * 1.24, V(-0.28, 0.9, 0.), V(0.28, 0.9, 0.)] {
        w.kranz(0.6, Eisen, eisen, p, &[(0., -0.035), (0.034, 0.), (0., 0.035)], 6);
    }
    // A ring round the middle, and a scroll in each corner.
    let ring = |a: f32| V(0.13 * a.sin(), 0.9 + 0.13 * a.cos(), 0.);
    for i in 0..14 {
        let a = |i: i32| i as f32 / 14. * std::f32::consts::TAU;
        w.rund(0.6, Eisen, eisen, ring(a(i)), ring(a(i + 1)), 0.012);
    }
}
/// What lies on a grave that is still mourned: flowers in spring and summer, a straw wreath with berries in autumn,
/// fir and a small light in winter.
pub fn grabgabe(jahreszeit: usize, saat: u64) -> Bau {
    modell([0.6, 0.6], Los(saat * 7 + 1), |w, _| {
        let p = V(0.02, 0.27, 0.62);
        let (gruen, tupfen): (V, &[V]) = match jahreszeit {
            0 => (V(0.2, 0.42, 0.09), &[V(1.9, 1.5, 0.25), V(1.7, 1.6, 1.4), V(0.75, 0.45, 1.1)]),
            1 => (V(0.17, 0.36, 0.08), &[V(1.5, 0.22, 0.16), V(1.8, 1.7, 1.5), V(0.4, 0.55, 1.5)]),
            2 => (STROH * 0.55, &[V(0.95, 0.1, 0.05), V(1.2, 0.5, 0.08)]),
            _ => (V(0.08, 0.22, 0.08), &[V(0.85, 0.07, 0.05)]),
        };
        let n = if w.nah { 16 } else { 6 };
        let auf = |a: f32, r: f32, y: f32| p + V(r * a.sin(), y - 0.12 * r * r, r * a.cos());
        for i in 0..n {
            let a = |i: usize| i as f32 / n as f32 * std::f32::consts::TAU;
            let c = gruen * w.los.zw(0.8, 1.2);
            w.rund(0.9, Tuch, c, auf(a(i), 0.17, 0.), auf(a(i + 1), 0.17, 0.), 0.04);
            if w.nah {
                let (b, r) = (a(i) + w.los.zw(-0.1, 0.1), w.los.zw(0.14, 0.2));
                let q = auf(b, r, 0.035);
                w.kranz(0.95, Tuch, tupfen[i % tupfen.len()], q, &[(0.014, 0.), (0.026, 0.014), (0., 0.026)], 5);
            }
        }
    })
}
