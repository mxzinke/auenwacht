//! Wells: the one of the village, the one under six posts on the market and that of the castle, each with a windlass, and the
//! running water of the well house. What moves (drum, rope, bucket, water, ice) is set in by bild::brunnen.
use super::*;
use std::f32::consts::{PI, TAU};
use turm::{BLAUHOLZ, DACHROT, SAND, WERKSTEIN, rundum, steinton};

/// What makes one well differ from the next, in metres from the middle of its foot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Masse {
    /// How high the shaft stands above the ground.
    pub fuss: f32,
    /// The shaft: its radius, how high up to the slabs, and the water in it. These two count from the foot.
    pub r: f32,
    pub hoch: f32,
    pub wasser: f32,
    /// Half the way between the posts of the windlass, and how far out the crank is gripped. 0: the water runs by itself.
    pub pfosten: f32,
    pub kurbel: f32,
    /// Radius and height of the eaves over it, for what the water mirrors.
    pub traufe: [f32; 2],
}
pub const DORF: Masse = Masse { fuss: 0., r: 1.12, hoch: 0.84, wasser: 0.1, pfosten: 0.98, kurbel: 1.7, traufe: [1.6, 2.6] };
pub const MARKT: Masse = Masse { fuss: 0., r: 1.36, hoch: 0.88, wasser: 0.1, pfosten: 1.16, kurbel: 1.93, traufe: [1.92, 2.95] };
pub const BURG: Masse = Masse { fuss: 0., r: 0.93, hoch: 0.72, wasser: 0.1, pfosten: 0.8, kurbel: 1.1, traufe: [1.1, 2.2] };
pub const HAUS: Masse = Masse { fuss: 0.3, r: 1.2, hoch: 0.72, wasser: 0.7, pfosten: 0., kurbel: 0., traufe: [2.7, 2.75] };
/// A hole with a kerb of logs, before anybody has a mason. Hands and bucket find everything where it is at the stone one.
pub const LOCH: Masse = Masse { hoch: 0.36, traufe: [0.2, 2.5], ..DORF };
impl Masse {
    /// Where the slabs of the rim end inside.
    pub fn innen(&self) -> f32 {
        self.r - 0.42
    }
}
/// The windlass is the same everywhere, or the hands would not find it: how high its axle lies, how long the arm of the crank is, and
/// how far out the rope runs on the drum. Also in bewegung/arbeit.py (KURBEL).
pub const ACHSE: f32 = 1.28;
pub const ARM: f32 = 0.2;
pub const TROMMEL: f32 = 0.13;

/// A round shaft of single stones with a rim of slabs. It darkens towards the water.
pub fn becken(w: &mut Werk, m: Masse) {
    let Masse { r, hoch: h, wasser, .. } = m;
    let o = X * 0.;
    let n = if w.nah { 24 } else { 8 };
    w.kranz(0.137, Bruchstein, SAND * 0.6, o, &[(r - 0.03, -0.8), (r - 0.03, h), (r - 0.34, h)], n);
    // The ground of the valley closes it at the bottom, so the depth is in the light: every course gets less of it.
    let tief = h + 0.12 - wasser;
    let zahl = (tief / 0.18).ceil() as i32;
    for k in 0..zahl {
        let y = |k: i32| h + 0.12 - tief * k as f32 / zahl as f32;
        let i = r - 0.36 - 0.012 * k as f32;
        w.kranz(0.138, Bruchstein, SAND * (0.8 * (-2.3 * (h + 0.12 - y(k + 1))).exp()), o, &[(i, y(k)), (i - 0.012, y(k + 1) - 0.02)], n);
    }
    // From afar this is all the water there is, near by the one that moves lies over it.
    let i = r - 0.4;
    w.kranz(0.181, Erde, V(0.03, 0.075, 0.09), o, &[(i, wasser - 0.03), (0., wasser - 0.03)], n);
    if !w.nah {
        w.kranz(0.15, Erde, WERKSTEIN * 0.85, o, &[(r, -0.1), (r, h), (r + 0.07, h), (r + 0.07, h + 0.14), (r - 0.4, h + 0.14), (r - 0.4, h)], n);
        return;
    }
    let zahl = (r * 10.).round();
    for reihe in 0..3 {
        let hoch = h / 3.;
        for i in 0..zahl as i32 {
            let a = TAU * (i as f32 + reihe as f32 * 0.5) / zahl;
            let c = steinton(w);
            let b = TAU * r / zahl * w.los.zw(0.86, 0.95);
            rundum(w, o, a, r - 0.02, |w| turm::quader(w, 0.14 + 0.01 * reihe as f32, c, Y * (hoch * (reihe as f32 + 0.5)), b, hoch - 0.03, 0.05));
        }
    }
    // The rim: trapezoid slabs with a worn edge.
    let zahl = (r * 7.).round() as i32;
    for i in 0..zahl {
        let c = steinton(w) * 1.05;
        let y = h + w.los.zw(0.125, 0.15);
        let (a, b) = (kreis(TAU * (i as f32 + 0.02) / zahl as f32), kreis(TAU * (i as f32 + 0.98) / zahl as f32));
        let (aussen, innen) = (r + 0.1, r - 0.42);
        let oben = |d: V, r: f32| d * r + Y * y;
        let unten = |d: V, r: f32| d * r + Y * (h - 0.01);
        w.flaeche(0.17, Erde, c, &[oben(a, aussen - 0.03), oben(b, aussen - 0.03), oben(b, innen + 0.03), oben(a, innen + 0.03)]);
        let kante = |d: V, r: f32| d * r + Y * (y - 0.035);
        w.flaeche(0.17, Erde, c, &[kante(a, aussen), kante(b, aussen), oben(b, aussen - 0.03), oben(a, aussen - 0.03)]);
        w.flaeche(0.17, Erde, c * 0.9, &[unten(a, aussen), unten(b, aussen), kante(b, aussen), kante(a, aussen)]);
        w.flaeche(0.17, Erde, c * 0.9, &[unten(b, innen), unten(a, innen), oben(a, innen + 0.03), oben(b, innen + 0.03)]);
        w.flaeche(0.17, Erde, c * 0.6, &[unten(a, aussen), oben(a, aussen - 0.03), oben(a, innen + 0.03), unten(a, innen)]);
        w.flaeche(0.17, Erde, c * 0.6, &[unten(b, innen), oben(b, innen + 0.03), oben(b, aussen - 0.03), unten(b, aussen)]);
    }
}

/// A coopered bucket with iron hoops. Its bail has fallen to one side.
pub fn eimer(w: &mut Werk, f: f32, p: V, g: f32) {
    let n = if w.nah { 10 } else { 5 };
    w.kranz(f, Brett, HOLZ, p, &[(0., 0.), (0.13 * g, 0.), (0.16 * g, 0.3 * g), (0.13 * g, 0.3 * g), (0.11 * g, 0.05 * g), (0., 0.05 * g)], n);
    if w.nah {
        for y in [0.06, 0.22] {
            let r = (0.135 + 0.1 * y) * g;
            w.kranz(f + 0.002, Eisen, METALL * 1.6, p, &[(r + 0.004, y * g), (r + 0.012, (y + 0.03) * g)], n);
        }
        // To another side with every bucket.
        let vorn = kreis((p.0 * 7. + p.2 * 11.).sin() * PI);
        let quer = Y.kreuz(vorn);
        let bogen = |i: i32| {
            let (s, c) = (PI * i as f32 / 8.).sin_cos();
            p + (quer * (0.17 * c) + vorn * (0.176 * s) + Y * (0.275 - 0.075 * s)) * g
        };
        for i in 0..8 {
            w.brett(f + 0.003, METALL * 1.8, bogen(i), bogen(i + 1), 0.013);
        }
    }
}
/// The same, full to three fingers below its rim.
pub fn voller_eimer(w: &mut Werk, f: f32, p: V, g: f32) {
    eimer(w, f, p, g);
    w.wasser(|w| w.kranz(f + 0.001, Erde, V(0.1, 0.17, 0.2), p, &[(0.125 * g, 0.25 * g), (0., 0.25 * g)], if w.nah { 10 } else { 5 }));
}

/// The four pipes of the well house: radius and height where one leaves the column, bends down and ends.
pub const ROHR: [[f32; 2]; 3] = [[0.17, 1.66], [0.4, 1.68], [0.5, 1.6]];

/// One metre of the rope between drum and bucket, upwards. Of the same hemp as what is wound on the drum.
pub fn seil() -> Bau {
    modell([0.1, 0.1], Los(1), |w, _| w.rund(1., Tuch, STROH * 1.05, X * 0., Y, 0.016))
}
/// The drum on its axle with rope and crank, around the middle of its axle. It turns about X; the hook with its bucket hangs on -Z.
pub fn winde(m: Masse) -> Bau {
    modell([0.6, 0.6], Los(9), |w, _| {
        let (a, b) = (-m.pfosten - 0.16, m.kurbel - 0.2);
        w.rund(0.401, Balken, HOLZ, X * a, X * b, 0.066);
        w.rund(0.42, Balken, HOLZ * 0.9, X * -0.27, X * 0.27, 0.105);
        // The turns that are never let down.
        w.rund(0.45, Tuch, STROH, X * -0.2, X * 0.2, 0.118);
        if w.nah {
            for j in -5..=5 {
                let p = X * (j as f32 * 0.036);
                w.rund(0.452, Tuch, STROH * if j % 2 == 0 { 1.1 } else { 0.98 }, p - X * 0.015, p + X * 0.015, TROMMEL);
            }
            for x in [-m.pfosten + 0.12, -m.pfosten - 0.12, m.pfosten - 0.12, m.pfosten + 0.12, b - 0.07] {
                w.rund(0.46, Eisen, METALL * 1.6, X * (x - 0.012), X * (x + 0.012), 0.071);
            }
        }
        // Down is where it comes to rest.
        w.balken(0.47, Balken, EICHE, X * (b - 0.03) + Y * 0.09, X * (b - 0.03) - Y * (ARM + 0.05), 0.075, 0.05);
        w.rund(0.48, Balken, HOLZ, X * (b - 0.05) - Y * ARM, X * (m.kurbel + 0.2) - Y * ARM, 0.021);
        if w.nah {
            w.rund(0.481, Eisen, METALL * 1.6, X * (m.kurbel + 0.19) - Y * ARM, X * (m.kurbel + 0.205) - Y * ARM, 0.028);
        }
    })
}

pub fn dorfbrunnen(w: &mut Werk) {
    let m = DORF;
    becken(w, m);
    let oben = 2.62;
    for r in [-1., 1.] {
        let x = r * m.pfosten;
        w.pfahl(0.275, X * x + Y * 0.9, oben - 0.9, 0.17);
        w.brett(0.4, EICHE, V(x, oben - 0.07, -0.72), V(x, oben - 0.07, 0.72), 0.15);
        if w.nah {
            schuh(w, V(x, m.hoch + 0.14, 0.), 0.17);
            for s in [-1., 1.] {
                w.brett(0.405, EICHE, V(x, oben - 0.62, 0.), V(x, oben - 0.1, s * 0.5), 0.1);
            }
            w.block(0.41, Balken, EICHE, V(0., oben - 0.04, r * 0.58), V(2.2, 0.13, 0.13));
        }
    }
    w.block(0.402, Balken, EICHE, Y * SEILHOCH, V(2.1, 0.14, 0.15));
    rolle(w);
    turm::kegel(w, Y * (oben + 0.1), 1.6, 1.55, Ziegel, DACHROT);
    if w.nah {
        voller_eimer(w, 0.97, V(-0.5, 0., 1.42), 1.15);
    }
}
/// How they draw water in the first weeks: a hole in the ground, logs laid round it, and a beam on two posts for the drum.
pub fn wasserloch(w: &mut Werk) {
    const NASS: V = V(0.3, 0.2, 0.12);
    let (m, o) = (LOCH, X * 0.);
    let (i, oben, n) = (m.innen() + 0.04, m.hoch + 0.02, if w.nah { 20 } else { 8 });
    // Trodden and wet all round.
    w.kranz(0.05, Erde, NASS * 1.3, o, &[(1.62, -0.12), (1.4, 0.035), (0.6, 0.05)], n);
    // Earth behind the logs, and down to the water ever less light.
    w.kranz(0.1, Erde, NASS, o, &[(0.93, 0.), (0.93, oben - 0.04), (i, oben)], n);
    for k in 0..3 {
        let y = |k: i32| oben - (oben - m.wasser) * k as f32 / 3.;
        w.kranz(0.12, Erde, NASS * (1. - 0.28 * k as f32), o, &[(i - 0.012 * k as f32, y(k)), (i - 0.012 * (k + 1) as f32, y(k + 1) - 0.02)], n);
    }
    w.kranz(0.13, Erde, V(0.03, 0.075, 0.09), o, &[(i, m.wasser - 0.03), (0., m.wasser - 0.03)], n);
    // The logs lie across each other at the corners, like those of a cabin.
    for k in 0..3 {
        for r in [-1., 1.] {
            let (ton, dick) = (w.los.zw(0.85, 1.1), w.los.zw(0.078, 0.088));
            let lang = w.los.zw(1.04, 1.16);
            let y = 0.08 + 0.16 * k as f32;
            w.rund(0.2 + 0.05 * k as f32, Balken, HOLZ * ton, V(-lang, y, r * 0.86), V(lang, y, r * 0.86), dick);
            if k < 2 {
                w.rund(0.22 + 0.05 * k as f32, Balken, HOLZ * (1.9 - ton), V(r * 0.86, y + 0.08, -lang), V(r * 0.86, y + 0.08, lang), dick);
            }
        }
    }
    for r in [-1., 1.] {
        let x = r * m.pfosten;
        w.rund(0.4, Balken, EICHE, V(x, -0.3, 0.), V(x, SEILHOCH + 0.12, 0.), 0.075);
        w.rund(0.42, Balken, EICHE, V(x, -0.1, 0.8), V(x, 1.7, 0.03), 0.045);
        if w.nah {
            // Tied, not nailed.
            w.rund(0.61, Tuch, STROH, V(x, SEILHOCH - 0.1, 0.), V(x, SEILHOCH + 0.07, 0.), 0.092);
        }
    }
    w.rund(0.6, Balken, HOLZ * 0.9, V(-1.22, SEILHOCH, 0.), V(1.22, SEILHOCH, 0.), 0.07);
    // Worn round where a rope runs over it.
    w.rund(0.606, Balken, HOLZ, V(-0.12, SEILHOCH, 0.), V(0.12, SEILHOCH, 0.), 0.112);
    if w.nah {
        voller_eimer(w, 0.97, V(-0.5, 0.03, 1.36), 1.15);
    }
}
/// Where the beam lies over the middle. In a fire they let their own ropes run over it, see "brunnen" in godot/leute/seil.gd.
const SEILHOCH: f32 = 2.59;
/// So that no rope saws the beam through.
fn rolle(w: &mut Werk) {
    w.rund(0.406, Eisen, METALL * 1.4, V(-0.06, SEILHOCH, 0.), V(0.06, SEILHOCH, 0.), 0.112);
}
/// The foot of a post in iron, bolted to the slab it stands on.
fn schuh(w: &mut Werk, p: V, dick: f32) {
    let d = dick + 0.022;
    w.block(0.28, Eisen, METALL * 1.5, p + Y * 0.07, V(d, 0.14, d));
    w.block(0.281, Eisen, METALL * 1.5, p + Y * 0.008, V(d + 0.09, 0.016, d + 0.02));
}

/// Six posts on a big basin, a bell-shaped roof, and a goose of gold that has seen it all.
pub fn marktbrunnen(w: &mut Werk, bau: &mut Bau) {
    let o = X * 0.;
    // Slabs all round, level with the pavement: there one stands and puts the buckets down.
    w.kranz(0.12, Erde, WERKSTEIN * 0.8, o, &[(1.74, -0.3), (1.74, 0.036), (1.72, 0.046), (1., 0.046)], if w.nah { 26 } else { 8 });
    let m = MARKT;
    bau.platz("brunnen", o, 0.);
    becken(w, m);
    let (r, oben) = (m.pfosten, 2.94);
    for i in 0..6 {
        let a = TAU * (i as f32 + 1.5) / 6.;
        let d = kreis(a) * r;
        rundum(w, o, a, r, |w| {
            w.block(0.275, Balken, EICHE, Y * (0.9 + (oben - 0.9) * 0.5), V(0.16, oben - 0.9, 0.16));
            if w.nah {
                w.block(0.28, Erde, WERKSTEIN, Y * 1.07, V(0.27, 0.14, 0.27));
                w.block(0.282, Balken, BLAUHOLZ, Y * 1.96, V(0.2, 0.09, 0.2));
            }
        });
        let e = kreis(a + PI / 3.) * r;
        w.brett(0.4, BLAUHOLZ, d + Y * (oben - 0.08), e + Y * (oben - 0.08), 0.17);
        if w.nah {
            // Curved braces make an arch in every bay.
            for (von, bis) in [(d, e), (e, d)] {
                let p = |t: f32| von + (bis - von) * (0.5 * t) + Y * (oben - 0.95 + 0.82 * (t * PI * 0.5).sin());
                for k in 0..3 {
                    w.brett(0.41, EICHE, p(k as f32 / 3.), p((k + 1) as f32 / 3.), 0.09);
                }
            }
        }
    }
    // The axle reaches out as far as the crank: a strut from the post carries it there.
    let lager = m.kurbel - 0.34;
    w.brett(0.41, EICHE, V(r, 1.78, 0.), V(lager, ACHSE + 0.1, 0.), 0.085);
    w.block(0.411, Balken, EICHE, V(lager, ACHSE, 0.), V(0.085, 0.3, 0.19));
    w.block(0.402, Balken, EICHE, Y * SEILHOCH, V(2. * r, 0.14, 0.15));
    rolle(w);
    turm::kegel(w, Y * (oben + 0.1), 1.92, 2., Ziegel, DACHROT);
    let p = Y * (oben + 2.1 + 0.72);
    w.brett(0.953, METALL, p - Y * 0.15, p + Y * 0.12, 0.035);
    wetterhahn::wetterhahn(w, p + Y * 0.12, 0.86);
    if w.nah {
        voller_eimer(w, 0.97, kreis(-2.) * 1.7 + Y * 0.046, 1.1);
        eimer(w, 0.972, kreis(-1.78) * 1.7 + Y * 0.046, 1.);
    }
    dorf::lampe(w, bau, V(1.16, 2.252, 0.52));
}
