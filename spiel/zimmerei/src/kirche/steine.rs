//! What the masons put together a church from: walls, piers, windows, ribs, and the heads that spit the rain.
use super::*;

/// The stone of the walls. Dressed blocks are brighter, cheap ones are what the river left.
pub(super) fn stein(k: &Kirche) -> V {
    if k.krumm { SAND * 0.95 } else { V(1.66, 1.25, 0.82) }
}
/// A height becomes a time between two times.
pub(super) fn zeit(von: f32, bis: f32, unten: f32, oben: f32) -> impl Fn(f32) -> f32 + Copy {
    move |y| von + (bis - von) * ((y - unten) / (oben - unten)).clamp(0., 1.)
}
pub(super) fn lagen(w: &Werk, von: f32, bis: f32) -> Vec<f32> {
    let n = ((bis - von) / if w.nah { 0.7 } else { 2.6 }).round().max(1.) as usize;
    (0..=n).map(|i| von + (bis - von) * i as f32 / n as f32).collect()
}
/// A straight wall in courses, its outer face in the plane of the frame, never hollow while it grows.
#[allow(clippy::too_many_arguments)]
pub(super) fn wand(w: &mut Werk, f: &dyn Fn(f32) -> f32, c: V, von: f32, bis: f32, dick: f32, unten: f32, oben: f32) {
    let (m, h) = ((von + bis) * 0.5, (bis - von) * 0.5);
    for p in lagen(w, unten, oben).windows(2) {
        let (y, d, t) = ((p[0] + p[1]) * 0.5, (p[1] - p[0]) * 0.5, f(p[0]));
        // In short pieces, so that a crooked wall bends together with its windows.
        let n = (h * 2. / 1.5).ceil() as i32;
        for i in 0..n {
            let b = h / n as f32;
            w.tafel(t, Bruchstein, c, V(von + b * (2 * i + 1) as f32, y, 0.), X * b, Y * d);
        }
        w.tafel(t, Bruchstein, c * 0.8, V(m, y, -dick), X * -h, Y * d);
        for s in [-1., 1.] {
            w.tafel(t, Bruchstein, c * 0.95, V(m + s * h, y, -dick * 0.5), Z * (-s * dick * 0.5), Y * d);
        }
        w.tafel(t, Bruchstein, c * 0.72, V(m, p[1], -dick * 0.5), X * h, Z * (-dick * 0.5));
    }
}
/// Single stones that stand out of a straight wall, none of them at an opening.
#[allow(clippy::too_many_arguments)]
pub(super) fn koerner(w: &mut Werk, k: &Kirche, f: &dyn Fn(f32) -> f32, von: f32, bis: f32, unten: f32, oben: f32, frei: &[(f32, f32)]) {
    if !w.nah {
        return;
    }
    let n = ((bis - von) * (oben - unten) * if k.krumm { 1.5 } else { 0.8 }) as i32;
    for i in 0..n {
        let x = von + 0.3 + (bis - von - 0.6) * (i as f32 * 0.7549 + 0.3).fract();
        let y = unten + 0.2 + (oben - unten - 0.4) * (i as f32 * 0.5698 + 0.1).fract();
        let c = if k.krumm && i % 5 == 0 { ROSTSTEIN * 1.1 } else { steinton(w) * if k.krumm { 0.95 } else { 1.04 } };
        let (b, h) = if k.krumm { (w.los.zw(0.3, 0.62), w.los.zw(0.2, 0.4)) } else { (w.los.zw(0.44, 0.62), 0.27) };
        if frei.iter().any(|(m, r)| (x - m).abs() < r + b * 0.5) {
            continue;
        }
        quader(w, f(y) + 0.004, c, V(x, y, 0.), b, h, if k.krumm { 0.055 } else { 0.03 });
    }
}
/// Long and short stones up a corner. `x` and `z` say which way the walls run away from it.
#[allow(clippy::too_many_arguments)]
pub(super) fn kante(w: &mut Werk, f: &dyn Fn(f32) -> f32, m: V, x: f32, z: f32, unten: f32, oben: f32) {
    kante_schmal(w, f, m, x, z, unten, oben, 0.62);
}
/// The same on a slim pier: no stone longer than `lang`, or those of two corners would lie in one another and flicker.
#[allow(clippy::too_many_arguments)]
pub(super) fn kante_schmal(w: &mut Werk, f: &dyn Fn(f32) -> f32, m: V, x: f32, z: f32, unten: f32, oben: f32, lang: f32) {
    if !w.nah {
        return;
    }
    let n = ((oben - unten) / 0.4).round().max(1.) as i32;
    let h = (oben - unten) / n as f32;
    for i in 0..n {
        let (l, q) = if i % 2 == 0 { (lang.min(0.62), 0.36) } else { (0.36, lang.min(0.62)) };
        let y = unten + h * (i as f32 + 0.5);
        let c = steinton(w);
        w.block(f(y) + 0.003, Erde, c, V(m.0 + x * (l * 0.5 - 0.05), y, m.2 + z * (q * 0.5 - 0.05)), V(l, h - 0.025, q));
    }
}
/// A band of dressed stone along a wall, with a slope on top that throws the rain off.
pub(super) fn gesims(w: &mut Werk, f: f32, von: f32, bis: f32, y: f32, vor: f32) {
    let x = |s: f32| if s < 0. { von } else { bis };
    let p = |s: f32, y: f32, z: f32| V(x(s), y, z);
    let c = WERKSTEIN * 0.95;
    w.flaeche(f, Erde, c * 0.7, &[p(-1., y - 0.12, -0.05), p(1., y - 0.12, -0.05), p(1., y - 0.05, vor), p(-1., y - 0.05, vor)]);
    w.flaeche(f, Erde, c, &[p(-1., y - 0.05, vor), p(1., y - 0.05, vor), p(1., y + 0.05, vor), p(-1., y + 0.05, vor)]);
    w.flaeche(f, Erde, c * 1.08, &[p(-1., y + 0.05, vor), p(1., y + 0.05, vor), p(1., y + 0.17, -0.05), p(-1., y + 0.17, -0.05)]);
    if w.nah {
        for s in [-1., 1.] {
            let mut q = [p(s, y - 0.12, -0.05), p(s, y - 0.05, vor), p(s, y + 0.05, vor), p(s, y + 0.17, -0.05)];
            if s > 0. {
                q.reverse();
            }
            w.flaeche(f, Erde, c, &q);
        }
    }
}
/// Little round arches on corbels under the eaves.
pub(super) fn fries(w: &mut Werk, f: f32, c: V, von: f32, bis: f32, y: f32) {
    let vor = 0.16;
    if !w.nah {
        w.block(f, Bruchstein, c, V((von + bis) * 0.5, y - 0.1, 0.06), V(bis - von, 0.2, 0.2));
        return;
    }
    let n = ((bis - von) / 0.72).round().max(1.) as i32;
    let b = (bis - von) / n as f32;
    for i in 0..n {
        let m = von + b * (i as f32 + 0.5);
        let p = |j: i32| {
            let (s, c) = (PI * j as f32 / 6.).sin_cos();
            V(m + c * (b * 0.5 - 0.08), y - 0.36 + s * 0.24, vor)
        };
        for j in 0..6 {
            let (u, o) = (p(j), p(j + 1));
            w.flaeche(f, Bruchstein, c, &[u, V(u.0, y, vor), V(o.0, y, vor), o]);
            w.flaeche(f, Bruchstein, c * 0.5, &[u, o, o - Z * vor, u - Z * vor]);
        }
    }
    for i in 0..=n {
        let x = von + b * i as f32;
        let e = if i == 0 {
            0.04
        } else if i == n {
            -0.04
        } else {
            0.
        };
        w.tafel(f, Bruchstein, c, V(x + e, y - 0.18, vor), X * if e == 0. { 0.081 } else { 0.041 }, Y * 0.18);
        let s = steinton(w);
        w.block(f, Erde, s, V(x + e, y - 0.44, 0.08), V(if e == 0. { 0.2 } else { 0.12 }, 0.2, 0.22));
    }
}
/// A pier against the pressure of the vault: two steps, sloping caps, a small gable on its head.
#[allow(clippy::too_many_arguments)]
pub(super) fn pfeiler(w: &mut Werk, k: &Kirche, f: &dyn Fn(f32) -> f32, x: f32, b: f32, t: f32, h: f32) {
    let c = stein(k) * 0.97;
    let mitte = h * 0.55;
    for (u, o, t) in [(-0.4, mitte, t), (mitte, h, t * 0.6)] {
        for p in lagen(w, u, o).windows(2) {
            let (y, d) = ((p[0] + p[1]) * 0.5, (p[1] - p[0]) * 0.5);
            w.tafel(f(p[0]), Bruchstein, c, V(x, y, t), X * (b * 0.5), Y * d);
            for s in [-1., 1.] {
                w.tafel(f(p[0]), Bruchstein, c * 0.9, V(x + s * b * 0.5, y, t * 0.5), Z * (-s * t * 0.5), Y * d);
            }
            w.tafel(f(p[0]), Bruchstein, c * 0.7, V(x, p[1], t * 0.5), X * (b * 0.5), Z * (-t * 0.5));
        }
        if w.nah {
            let n = ((o - u.max(0.35)) / 0.4).round().max(1.) as i32;
            for i in 0..n {
                let y = u.max(0.35) + (o - u.max(0.35)) * (i as f32 + 0.5) / n as f32;
                for s in [-1., 1.] {
                    let l = if (i % 2 == 0) == (s > 0.) { 0.3 } else { 0.2 };
                    let c = steinton(w);
                    quader(w, f(y) + 0.003, c, V(x + s * (b * 0.5 - l * 0.5 + 0.02), y, t - 0.01), l, 0.37, 0.035);
                }
            }
        }
    }
    let zeit = f(h) + 0.008;
    let platte = |w: &mut Werk, a: V, b2: V, breit: f32| w.balken(zeit, Erde, WERKSTEIN * 0.96, a, b2, 0.1, breit);
    platte(w, V(x, mitte - 0.02, t + 0.05), V(x, mitte + t * 0.55, t * 0.55), b + 0.1);
    // The head: a stone saddle.
    let (r, y) = (b * 0.5 + 0.06, h);
    for s in [-1., 1.] {
        w.kasten(zeit, Erde, WERKSTEIN, V(x + s * r * 0.5, y + r * 0.55, t * 0.32), V(r * 0.5, -s * r * 0.5, 0.) * 1.08, V(s * 0.035, 0.035, 0.), Z * (s * s * (t * 0.32 + 0.05)));
    }
    w.flaeche(zeit, Bruchstein, c, &[V(x - r * 0.9, y, t * 0.6), V(x + r * 0.9, y, t * 0.6), V(x, y + r * 0.95, t * 0.6)]);
}
/// A ribbon of stone along a line on a wall, `breit` across it and standing out from `z` by `dick`.
pub(super) fn rippe(w: &mut Werk, f: f32, c: V, p: &[V], breit: f32, dick: f32) {
    for q in p.windows(2) {
        let quer = Z.kreuz(q[1] - q[0]).eins() * (breit * 0.5);
        let (a, b, v) = (q[0], q[1], Z * dick);
        w.flaeche(f, Erde, c, &[a - quer + v, b - quer + v, b + quer + v, a + quer + v]);
        w.flaeche(f, Erde, c * 0.7, &[a - quer, b - quer, b - quer + v, a - quer + v]);
        w.flaeche(f, Erde, c * 0.7, &[a + quer + v, b + quer + v, b + quer, a + quer]);
    }
}
pub(super) fn bogenpunkt(m: V, r: f32, a: f32) -> V {
    let (s, c) = a.sin_cos();
    m + V(c * r, s * r, 0.)
}
/// A tall window: coloured panes, two lights under a ring, and a frame in two steps. `p` is the middle of the sill.
pub(super) fn fenster(w: &mut Werk, p: V, r: f32, h: f32) {
    let p = p + Z * 0.016;
    let m = p + Y * h;
    w.loch(p + Z * 0.006, r, h);
    let glas = Z * 0.024;
    w.tafel(0.946, Glas, BUNT, p + Y * (h * 0.5) + glas, Y * (h * 0.5), X * -r);
    let n = if w.nah { 10 } else { 4 };
    let a = |i: i32| PI * i as f32 / n as f32;
    for i in 0..n {
        w.flaeche(0.946, Glas, BUNT, &[m + glas, bogenpunkt(m, r, a(i)) + glas, bogenpunkt(m, r, a(i + 1)) + glas]);
    }
    let ringe: &[(f32, f32, f32)] = if w.nah { &[(r - 0.02, r + 0.13, 0.1), (r + 0.13, r + 0.33, 0.17)] } else { &[(r, r + 0.32, 0.14)] };
    for &(u, o, z) in ringe {
        for i in 0..n {
            let c = if w.nah { steinton(w) * if i % 2 == 0 { 1.05 } else { 0.92 } } else { WERKSTEIN * 0.95 };
            let q = |r: f32, i: i32, z: f32| bogenpunkt(m, r, a(i)) + Z * z;
            w.flaeche(0.624, Erde, c, &[q(u, i, z), q(o, i, z), q(o, i + 1, z), q(u, i + 1, z)]);
            w.flaeche(0.624, Erde, c * 0.7, &[q(u, i, 0.), q(u, i, z), q(u, i + 1, z), q(u, i + 1, 0.)]);
            if w.nah {
                w.flaeche(0.624, Erde, c * 0.8, &[q(o, i, z), q(o, i, -0.03), q(o, i + 1, -0.03), q(o, i + 1, z)]);
            }
        }
        let k = if w.nah { (h / 0.42).round().max(1.) as i32 } else { 1 };
        for s in [-1., 1.] {
            for i in 0..k {
                let c = if w.nah { steinton(w) } else { WERKSTEIN * 0.95 };
                let l = o - u + if w.nah && o > r + 0.2 && i % 2 == 0 { 0.12 } else { 0. };
                turm::rahmenstein(w, 0.621, c, p + V(s * (u + l * 0.5), h * (i as f32 + 0.5) / k as f32, 0.), l, h / k as f32 - if w.nah { 0.015 } else { 0. }, z);
            }
        }
    }
    let c = WERKSTEIN;
    w.block(0.635, Erde, c, p - Y * 0.05, V(r * 2. + 0.7, 0.16, 0.42));
    if !w.nah {
        return;
    }
    // Tracery.
    let (d, z) = (0.03, 0.075);
    rippe(w, 0.952, c, &[p + Z * d, p + Y * h + Z * d], 0.085, z);
    let k = r * 0.5;
    for s in [-1., 1.] {
        let m = m + V(s * k, -0.02, d);
        let p: Vec<_> = (0..=6).map(|i| bogenpunkt(m, k - 0.02, PI * i as f32 / 6.)).collect();
        rippe(w, 0.953, c, &p, 0.07, z);
    }
    let o = m + V(0., r * 0.62, d);
    let p: Vec<_> = (0..=10).map(|i| bogenpunkt(o, r * 0.3, TAU * i as f32 / 10.)).collect();
    rippe(w, 0.954, c, &p, 0.065, z);
}
/// A round window with a ring of stones.
pub(super) fn auge(w: &mut Werk, p: V, r: f32) {
    let p = p + Z * 0.02;
    let q = r * std::f32::consts::FRAC_1_SQRT_2;
    w.tafel(0.94, Glas, BUNT, p + Z * 0.02, X * q, Y * q);
    let n = if w.nah { 12 } else { 6 };
    let d = |i: i32, r: f32, z: f32| bogenpunkt(p, r, TAU * i as f32 / n as f32) + Z * z;
    if w.nah {
        for i in 0..4 {
            let a = |j: i32| bogenpunkt(p, r, PI * (0.25 + 0.5 * i as f32 + 0.125 * j as f32)) + Z * 0.02;
            for j in 1..4 {
                w.flaeche(0.94, Glas, BUNT, &[a(0), a(j), a(j + 1)]);
            }
        }
    }
    for i in 0..n {
        let c = steinton(w);
        w.flaeche(0.61, Erde, c, &[d(i, r - 0.02, 0.12), d(i, r + 0.2, 0.12), d(i + 1, r + 0.2, 0.12), d(i + 1, r - 0.02, 0.12)]);
        w.flaeche(0.61, Erde, c * 0.7, &[d(i, r - 0.02, 0.), d(i, r - 0.02, 0.12), d(i + 1, r - 0.02, 0.12), d(i + 1, r - 0.02, 0.)]);
        if w.nah {
            w.flaeche(0.61, Erde, c * 0.8, &[d(i, r + 0.2, 0.12), d(i, r + 0.2, -0.03), d(i + 1, r + 0.2, -0.03), d(i + 1, r + 0.2, 0.12)]);
        }
    }
    if w.nah {
        for i in 0..2 {
            let a = PI * (0.5 * i as f32 + 0.25);
            rippe(w, 0.95, WERKSTEIN, &[bogenpunkt(p, r, a) + Z * 0.03, bogenpunkt(p, -r, a) + Z * 0.03], 0.06, 0.06);
        }
    }
}
/// The great wheel over the portal: petals of stone round an eye.
pub(super) fn rosette(w: &mut Werk, p: V, r: f32) {
    auge(w, p, r);
    if !w.nah {
        return;
    }
    let p = p + Z * 0.05;
    for i in 0..8 {
        let a = TAU * i as f32 / 8.;
        rippe(w, 0.951, WERKSTEIN, &[bogenpunkt(p, r * 0.26, a), bogenpunkt(p, r * 0.72, a)], 0.06, 0.07);
        let m = bogenpunkt(p, r * 0.74, a + TAU / 16.);
        let b: Vec<_> = (0..=5).map(|j| bogenpunkt(m, r * 0.27, a + TAU / 16. - FRAC_PI_2 + PI * j as f32 / 5.)).collect();
        rippe(w, 0.952, WERKSTEIN, &b, 0.055, 0.07);
    }
    let b: Vec<_> = (0..=10).map(|j| bogenpunkt(p, r * 0.24, TAU * j as f32 / 10.)).collect();
    rippe(w, 0.953, WERKSTEIN, &b, 0.07, 0.09);
}
/// A roof that leans against a wall: `oben` and `unten` are the middles of its edges, `quer` half its width.
pub(super) fn pult(w: &mut Werk, oben: V, unten: V, quer: V, s: Stoff, c: V) {
    let fall = unten - oben;
    let l = fall.lang() * 1.015;
    let hang = fall.kreuz(quer).eins();
    let ort = |g: f32, q: f32, hub: f32| {
        let t = g / l;
        // It sags a little, so the foot runs out gently like on the big roofs.
        let durch = 0.075 * fall.lang() * 4. * t * (1. - t);
        let n = (hang + fall.eins() * (0.3 * (t - 0.5))).eins();
        oben + fall * t + quer * q - hang * durch + n * hub
    };
    Feld { laenge: l, halb: quer.lang(), ort: &ort }.legen(w, s, dachton(s, c), true);
    let stufen: &[f32] = if w.nah { &[0., 0.25, 0.5, 0.75, 1.] } else { &[0., 0.5, 1.] };
    for p in stufen.windows(2) {
        let (a, b) = (p[0] * l, p[1] * l);
        w.flaeche(0.55, Brett, EICHE * 1.2, &[ort(a, -1., -0.03), ort(b, -1., -0.03), ort(b, 1., -0.03), ort(a, 1., -0.03)]);
        w.flaeche(0.55, Brett, HOLZ * 0.6, &[ort(a, 1., -0.09), ort(b, 1., -0.09), ort(b, -1., -0.09), ort(a, -1., -0.09)]);
        // Barge boards at both ends, and tiles along them.
        for r in [-1f32, 1.] {
            let ring = |g: f32| {
                let v = quer.eins() * (r * 0.05);
                [ort(g, r, -0.22) - v, ort(g, r, -0.22) + v, ort(g, r, 0.05) + v, ort(g, r, 0.05) - v]
            };
            w.zug(0.553, Balken, EICHE * 1.3, &[ring(a), ring(b)], false);
            if w.nah {
                let m = |g: f32| ort(g, r, 0.07) + quer.eins() * (r * 0.02);
                let ton = dachton(s, c) * w.los.zw(0.95, 1.2);
                w.rund(0.914, s, ton, m(a), m(b) + (m(b) - m(a)) * 0.03, 0.085);
            }
        }
    }
    let ab = |g: f32, hub: f32, q: f32| ort(g, q, hub);
    w.balken(0.551, Balken, EICHE * 1.3, ab(l - 0.03, -0.1, -1.), ab(l - 0.03, -0.1, 1.), 0.17, 0.07);
    if w.nah {
        let n = (quer.lang() * 2. / 0.8).round() as i32;
        for i in 0..=n {
            let q = 0.96 * (2. * i as f32 / n as f32 - 1.);
            for g in [(0.02, 0.5), (0.5, 0.97)] {
                w.brett(0.5, EICHE, ort(g.0 * l, q, -0.16), ort(g.1 * l, q, -0.16), 0.12);
            }
        }
    }
}

impl Werk {
    /// A blue disc with a rim, flat on a wall.
    pub(super) fn kranz_wand(&mut self, f: f32, r: f32) {
        let n = if self.nah { 20 } else { 8 };
        let p = |i: i32, r: f32| bogenpunkt(Z * 0.05, r, TAU * i as f32 / n as f32);
        for i in 0..n {
            self.flaeche(f, Putz, V(0.2, 0.42, 0.85), &[Z * 0.05, p(i, r), p(i + 1, r)]);
        }
        let rand: Vec<_> = (0..=n).map(|i| p(i, r) - Z * 0.05).collect();
        rippe(self, f, WERKSTEIN, &rand, 0.14, 0.1);
    }
}

/// A head that spits the rain into the street. One belongs to the master, moustache and flat cap, the other to the steward.
pub(super) fn fratze(w: &mut Werk, f: f32, wer: u8, g: f32) {
    let c = V(1.25, 1.02, 0.74);
    if !w.nah {
        w.block(f, Erde, c, V(0., 0., 0.22 * g), V(0.4, 0.44, 0.75) * g);
        return;
    }
    let q = |x: f32, y: f32, z: f32| V(x, y, z) * g;
    // Neck, skull and jaw, the mouth wide open.
    w.balken(f, Erde, c * 0.9, q(0., -0.05, -0.25), q(0., 0.02, 0.22), 0.34 * g, 0.32 * g);
    w.kranz(f, Erde, c, q(0., -0.02, 0.3), &[(0.16 * g, -0.06 * g), (0.23 * g, 0.05 * g), (0.24 * g, 0.16 * g), (0.17 * g, 0.28 * g), (0., 0.33 * g)], 10);
    w.kasten(f, Erde, c * 0.95, q(0., -0.17, 0.36), X * (0.16 * g), q(0., 0.045, -0.02), q(0., 0.03, 0.17));
    w.kasten(f, Erde, V(0.05, 0.035, 0.03), q(0., -0.09, 0.44), X * (0.12 * g), Y * (0.05 * g), Z * (0.06 * g));
    w.rund(f, Eisen, METALL * 1.8, q(0., -0.1, 0.3), q(0., -0.13, 0.78), 0.055 * g);
    for s in [-1., 1.] {
        // Bulging eyes, brows, ears.
        w.rund(f, Erde, c * 1.15, q(s * 0.1, 0.1, 0.44), q(s * 0.11, 0.1, 0.56), 0.065 * g);
        w.rund(f, Erde, V(0.08, 0.06, 0.05), q(s * 0.1, 0.09, 0.555), q(s * 0.1, 0.09, 0.575), 0.028 * g);
        w.balken(f, Erde, c * 0.85, q(s * 0.03, 0.17, 0.53), q(s * 0.2, 0.2, 0.47), 0.05 * g, 0.09 * g);
        w.kasten(f, Erde, c, q(s * 0.26, 0.06, 0.3), q(0.05 * s, 0.03, 0.), q(0., 0.1, 0.), q(0., 0., 0.04 * s * s));
    }
    if wer == 1 {
        // The master: a moustache wider than his face, a flat cap.
        w.balken(f, Erde, c, q(0., 0.08, 0.5), q(0., -0.01, 0.62), 0.1 * g, 0.09 * g);
        for s in [-1., 1.] {
            w.balken(f, Erde, c * 0.62, q(s * 0.01, -0.03, 0.57), q(s * 0.2, -0.07, 0.54), 0.085 * g, 0.08 * g);
            w.balken(f, Erde, c * 0.62, q(s * 0.18, -0.08, 0.54), q(s * 0.36, 0.06, 0.47), 0.06 * g, 0.06 * g);
        }
        w.kranz(f, Erde, c * 0.75, q(0., 0.22, 0.27), &[(0.2 * g, 0.), (0.34 * g, 0.04 * g), (0.34 * g, 0.1 * g), (0.12 * g, 0.16 * g), (0., 0.16 * g)], 10);
    } else {
        // The steward: a nose one could hang a coat on, a pointed hat with a feather.
        w.balken(f, Erde, c, q(0., 0.09, 0.48), q(0., -0.02, 0.82), 0.12 * g, 0.12 * g);
        w.rund(f, Erde, c * 1.05, q(0., -0.03, 0.74), q(0., -0.03, 0.86), 0.085 * g);
        w.kranz(f, Erde, c * 0.75, q(0., 0.2, 0.28), &[(0.2 * g, 0.), (0.36 * g, 0.05 * g), (0.22 * g, 0.09 * g), (0.13 * g, 0.3 * g), (0., 0.42 * g)], 10);
        w.balken(f, Erde, c * 1.1, q(0.22, 0.26, 0.25), q(0.36, 0.55, 0.02), 0.09 * g, 0.03 * g);
        w.kasten(f, Erde, c * 0.9, q(0., -0.26, 0.4), X * (0.1 * g), q(0., 0.06, 0.01), q(0., -0.01, 0.06));
    }
}
