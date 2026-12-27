use super::*;
use std::f32::consts::{PI, TAU};

pub const SOHLE: f32 = 0.46;
pub const UNTEN: f32 = SOHLE + 0.18;
pub const TRAUFE: f32 = 3.52;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Feld {
    Strebe(f32),
    Wand,
    Tuer,
    Fenster,
}
#[derive(Clone, Copy, Debug)]
struct Fach {
    links: f32,
    rechts: f32,
    art: Feld,
}
impl Fach {
    fn mitte(self) -> f32 {
        (self.links + self.rechts) * 0.5
    }
    fn strebe(self, r: f32, unten: f32, oben: f32) -> [V; 4] {
        let (l, h) = (self.links, self.rechts);
        let (a, b) = if r > 0. { (l, h - 0.17) } else { (h - 0.17, l) };
        [V(a + 0.17, unten, 0.), V(b + 0.17, oben, 0.), V(b, oben, 0.), V(a, unten, 0.)]
    }
}
pub struct Wand {
    rand: f32,
    felder: Vec<Fach>,
    sohle: f32,
    traufe: f32,
    laden: V,
    /// Boards cover the gable, and it stands out this far over the wall.
    bretter: Option<f32>,
    balkon: bool,
    /// At which end a turret stands, 0 for none: there is no room for a shutter beside it.
    turm: f32,
}
impl Wand {
    pub fn neu(l: f32, seite: usize, variante: bool) -> Self {
        let rand = l / 2. - 0.14;
        let n = (rand * 2. / 1.2).round() as i32;
        let d = 2. * rand / n as f32;
        let tuer = if seite == 0 { if variante { n - 2 } else { 1 } } else { -1 };
        let felder = (0..n)
            .map(|j| {
                let art = if j == 0 {
                    Feld::Strebe(1.)
                } else if j == n - 1 {
                    Feld::Strebe(-1.)
                } else if j == tuer {
                    Feld::Tuer
                } else if (seite == 0 && (j == 1 && variante || j == n - 2 && !variante)) || (seite != 0 && (j == 1 || j == n - 2 && n >= 5)) || (n >= 7 && j == 3 && variante) {
                    Feld::Fenster
                } else {
                    Feld::Wand
                };
                let x = -rand + j as f32 * d;
                Fach { links: x + 0.09, rechts: x + d - 0.09, art }
            })
            .collect();
        Self { rand, felder, sohle: SOHLE, traufe: TRAUFE, laden: BLAU, bretter: None, balkon: false, turm: 0. }
    }
    /// An upper floor between two heights, without a door.
    pub fn stock(mut self, sohle: f32, traufe: f32) -> Self {
        (self.sohle, self.traufe) = (sohle, traufe);
        for f in &mut self.felder {
            if f.art == Feld::Tuer {
                f.art = Feld::Wand;
            }
        }
        self
    }
    pub fn laden(mut self, c: V) -> Self {
        self.laden = c;
        self
    }
    pub fn turm(mut self, ende: f32) -> Self {
        self.turm = ende;
        self
    }
    pub fn bretter(mut self, vor: f32, balkon: bool) -> Self {
        (self.bretter, self.balkon) = (Some(vor), balkon);
        self
    }
    pub fn tuer(&self) -> Option<f32> {
        self.felder.iter().find(|f| f.art == Feld::Tuer).map(|f| f.mitte())
    }
    pub fn fenster(&self) -> Option<f32> {
        self.felder.iter().find(|f| f.art == Feld::Fenster).map(|f| f.mitte())
    }
    pub fn stelle(&self, w: &mut Werk, giebel: bool, k: f32, s: Stoff, c: V, blumen: bool) {
        let a = self.rand;
        let (sohle, traufe) = (self.sohle, self.traufe);
        let (unten, oben) = (sohle + 0.18, traufe - 0.18);
        let brust = sohle + if sohle > SOHLE { 0.62 } else { 1.02 };
        let sturz = oben - 0.15 - if sohle > SOHLE { 0.05 } else { 0.43 };
        let ende = if giebel { a + 0.09 } else { a - 0.09 };
        for (f, y) in [(0.19, sohle), (0.37, oben)] {
            holz(w, f, -ende, ende, y, y + 0.18, false);
        }
        for (j, fach) in self.felder.iter().enumerate() {
            let Fach { links: l, rechts: r, art } = *fach;
            let f = j as f32 / self.felder.len() as f32;
            if j != 0 || giebel {
                holz(w, 0.24 + f * 0.09, l - 0.18, l, unten, oben, true);
            }
            let fuellung = |w: &mut Werk, lo, hi| gefach(w, 0.58 + 0.11 * f, s, c, l, r, lo, hi);
            match art {
                Feld::Strebe(richtung) => {
                    kantholz(w, 0.406, fach.strebe(richtung, unten, oben));
                    fuellung(w, unten, oben);
                }
                Feld::Wand => {
                    holz(w, 0.39, l, r, brust - 0.14, brust, false);
                    fuellung(w, unten, brust - 0.14);
                    fuellung(w, brust, oben);
                }
                Feld::Tuer | Feld::Fenster => {
                    holz(w, 0.412, l, r, sturz, sturz + 0.15, false);
                    fuellung(w, sturz + 0.15, oben);
                    if art == Feld::Tuer {
                        rundtuer(w, V(fach.mitte(), unten, 0.), r - l, sturz - unten);
                    } else {
                        holz(w, 0.395, l, r, brust - 0.14, brust, false);
                        fuellung(w, unten, brust - 0.14);
                        let eng = if j == 1 && self.turm < 0. || j + 2 == self.felder.len() && self.turm > 0. { self.turm } else { 0. };
                        fenster(w, fach.mitte(), brust, sturz, r - l, (self.felder.len() > 4).then_some(self.laden), blumen && (j == 1 || self.tuer().is_some()), eng);
                    }
                }
            }
        }
        if !giebel && !w.nah {
            for r in [-1., 1.] {
                w.tafel(0.325, Balken, EICHE, V(r * a, (traufe + sohle) / 2., 0.09), Y * ((traufe - sohle) / 2.), -X * 0.09);
            }
        }
        if giebel {
            holz(w, 0.325, a - 0.09, a + 0.09, unten, oben, true);
        }
        let (s, c) = if s == Bruchstein { (Putz, KALK) } else { (s, c) };
        if giebel {
            let y = traufe - TRAUFE;
            w.lokal(Y * y, X, |w| match self.bretter {
                Some(vor) => {
                    let pfosten: Vec<f32> = self.felder.iter().map(|f| f.links - 0.09).chain([a]).collect();
                    brettergiebel(w, a, k, vor, self.balkon, &pfosten)
                }
                None => giebelwand(w, a, k, s, c),
            });
        }
    }
}

pub fn holz(w: &mut Werk, f: f32, l: f32, r: f32, b: f32, h: f32, senkrecht: bool) {
    let mut p = [V(l, b, 0.), V(r, b, 0.), V(r, h, 0.), V(l, h, 0.)];
    if senkrecht {
        p.rotate_left(1);
    }
    kantholz(w, f, p);
}

// Keep both bearing surfaces flush. Chamfer only the two long edges.
fn kantholz(w: &mut Werk, f: f32, p: [V; 4]) {
    let tiefe = w.los.zw(0.087, 0.091);
    let c = EICHE * w.los.zw(0.82, 1.15);
    let z = Z * tiefe;
    if !w.nah {
        w.flaeche(f, Balken, c, &p.map(|v| v + z));
        for (i, j) in [(0, 1), (2, 3)] {
            w.flaeche(f, Balken, c, &[p[i] - z, p[j] - z, p[j] + z, p[i] + z]);
        }
        return;
    }
    let fase = (p[3] - p[0]).eins();
    let a = fase * w.los.zw(0.007, 0.015);
    let b = (p[2] - p[1]).eins() * w.los.zw(0.007, 0.015);
    let [l, r, o, u] = p;
    let front = [l + a + z, r + b + z, o - b + z, u - a + z];
    w.flaeche(f, Balken, c, &front);
    let e = z - Z * 0.012;
    for (i, j) in [(0, 1), (2, 3)] {
        let (x, y) = (p[i], p[j]);
        w.flaeche(f, Balken, c * 1.14, &[x + e, y + e, front[j]]);
        w.flaeche(f, Balken, c * 1.14, &[x + e, front[j], front[i]]);
        w.flaeche(f, Balken, c, &[x - z, y - z, y + e, x + e]);
    }
    w.flaeche(f, Balken, c, &[r - z, l - z, u - z, o - z]);
    for (i, j) in [(1, 2), (3, 0)] {
        let (x, y) = (p[i], p[j]);
        w.flaeche(f, Balken, c, &[x - z, y - z, y + e, front[j], front[i], x + e]);
    }
}
#[allow(clippy::too_many_arguments)]
pub fn gefach(w: &mut Werk, f: f32, s: Stoff, c: V, l: f32, r: f32, b: f32, h: f32) {
    let c = c * w.los.zw(0.94, 1.04);
    let m = V((l + r) * 0.5, (b + h) * 0.5, 0.065);
    let x = X * ((r - l) * 0.5);
    let y = Y * ((h - b) * 0.5);
    if s == Bruchstein {
        w.tafel(f, s, KALK * 0.53, m - Z * 0.012, x, y);
        if w.nah {
            let n = ((h - b) / 0.158).ceil() as i32;
            let d = (h - b) / n as f32;
            for i in 0..n {
                for j in 0..4 + i % 2 {
                    let a = (j as f32 - (i % 2) as f32 * 0.5).max(0.);
                    let e = (j as f32 + 1. - (i % 2) as f32 * 0.5).min(4.);
                    let ton = c * w.los.zw(0.63, 1.34);
                    w.tafel(f, Putz, ton, V(l + (r - l) * (a + e) / 8., b + d * (i as f32 + 0.5), 0.066), X * ((r - l) * (e - a) / 8. - 0.006), Y * (d / 2. - 0.006));
                }
            }
        } else {
            // Bricks and mortar in one tone.
            w.tafel(f, Putz, c * 0.92 + KALK * 0.53 * 0.08, m, x, y);
        }
        return;
    }
    if !w.nah || s == Brett {
        w.tafel(f, s, c, m, y, -x);
        return;
    }
    let p = [m - x - y, m + x - y, m + x + y, m - x + y];
    let q = p.map(|a| a + (m - a) * w.los.zw(0.018, 0.069) + Z * w.los.zw(0.001, 0.006));
    let mitte = m + Z * 0.006;
    for i in 0..4 {
        let j = (i + 1) % 4;
        w.flaeche(f, s, c * 0.8, &[p[i], p[j], q[j]]);
        w.flaeche(f, s, c * 0.92, &[q[j], q[i], p[i]]);
        w.flaeche(f, s, c, &[q[i], q[j], mitte]);
    }
}
fn giebelwand(w: &mut Werk, a: f32, k: f32, s: Stoff, c: V) {
    let h = TRAUFE;
    let spitze = h + (a + 0.14) * k;
    let br = 0.48;
    let kehl = (h + 1.53).min(spitze - 0.76 * k - 0.16);
    let e = (spitze - kehl) / k;
    let basis = a + 0.14;
    let p = |x, y| V(x, y, 0.061);
    for r in [-1., 1.] {
        let mut seite = [p(br * r, h), p(basis * r, h), p(e * r, kehl), p(br * r, kehl)];
        if r < 0. {
            seite.reverse();
        }
        w.flaeche(0.684, s, c, &seite);
        holz(w, 0.484, br * r + 0.07 * r - 0.07, br * r + 0.07 * r + 0.07, h, kehl, true);
    }
    w.flaeche(0.685, s, c, &[p(-e, kehl), p(e, kehl), p(0., spitze)]);
    let breite = e - 0.14 / k;
    kantholz(w, 0.49, [V(-e, kehl, 0.), V(e, kehl, 0.), V(breite, kehl + 0.14, 0.), V(-breite, kehl + 0.14, 0.)]);
    holz(w, 0.493, -0.076, 0.076, kehl + 0.14, spitze - 0.076 * k, true);
    holz(w, 0.484, -br, br, h + 0.21, h + 0.34, false);
    gefach(w, 0.645, s, c, -br, br, h, h + 0.21);
    fenster(w, 0., h + 0.34, kehl, br * 2., None, false, 0.);
}

/// A round-headed leaf of upright boards in a carved frame. `p` is the middle of the sill.
pub fn rundtuer(w: &mut Werk, p: V, breit: f32, hoch: f32) {
    let r = breit * 0.5 - 0.09;
    let h = hoch - r - 0.1;
    if w.achse.0 > 0.9 {
        w.blaetter.push(((w.ursprung + p).ort(), breit, hoch));
    }
    w.loch(p + Z * 0.005, r, h);
    w.tafel(0.93, Brett, HOLZ * 0.55, p + Y * (hoch * 0.5) + Z * 0.02, Y * (hoch * 0.5), -X * (breit * 0.5));
    fluegel(w, p, r, h);
    bogenrahmen(w, 0.945, Balken, EICHE * 1.25, p + Z * 0.02, r, h, 0.13, 0.12);
    if w.nah {
        w.block(0.962, Balken, HOLZ, p + V(0., h + r + 0.07, 0.08), V(0.2, 0.24, 0.2));
    }
}
/// The same leaf in a stone frame. `h` is the height of the straight part.
pub fn steintuer(w: &mut Werk, p: V, r: f32, h: f32) {
    w.blaetter.push(((w.ursprung + p).ort(), 2. * r + 0.18, h + r + 0.1));
    w.loch(p + Z * 0.006, r, h);
    fluegel(w, p, r, h);
    if w.nah {
        crate::burg::laibung(w, p, r, h, 9);
    }
}
/// The hall behind an open door, and the leaf alone with its hinges at the origin.
pub fn tuerfluegel(breit: f32, hoch: f32) -> [Vec<Netz>; 2] {
    let r = breit * 0.5 - 0.09;
    let h = hoch - r - 0.1;
    let neu = || Werk { netze: vec![], nah: true, los: Los(17), ursprung: X * 0., achse: X, blaetter: vec![], loecher: vec![], steht: vec![] };
    let (mut loch, mut blatt) = (neu(), neu());
    let n = 16;
    let mut ecken = vec![V(-r, 0., 0.), V(r, 0., 0.)];
    ecken.extend((0..=n).map(|i| {
        let (s, c) = (std::f32::consts::PI * i as f32 / n as f32).sin_cos();
        V(r * c, h + r * s, 0.)
    }));
    flur(&mut loch, &ecken);
    fluegel(&mut blatt, X * r, r, h);
    [loch.netze, blatt.netze]
}
/// What one sees through an open door: boards that run back into a dim hall, painted on the opening `rand`, its sill first.
/// The shut leaf is right behind it, so there is no room for a real one. Times the light, see tuer.rs in `bild`.
pub fn flur(w: &mut Werk, rand: &[V]) {
    let hoch = rand.iter().fold(0., |h: f32, p| h.max(p.1));
    let flucht = Y * (hoch * 0.4);
    let ring = |t: f32| rand.iter().map(|&p| flucht + (p - flucht) * t).collect::<Vec<_>>();
    let tiefen = [1., 0.8, 0.65, 0.54, 0.46];
    for (i, t) in tiefen.windows(2).enumerate() {
        let (a, b) = (ring(t[0]), ring(t[1]));
        let hell = 0.75f32.powi(i as i32);
        for k in 0..a.len() {
            let j = (k + 1) % a.len();
            // The floor catches the light from the street.
            let ton = if k == 0 { V(1.1, 1., 0.9) } else { V(0.36, 0.33, 0.3) } * hell;
            w.flaeche(1., Brett, ton, &[a[k], a[j], b[j], b[k]]);
        }
    }
    w.flaeche(1., Brett, V(0.17, 0.15, 0.13), &ring(tiefen[4]));
}
/// Boards, hinges and ring of a leaf of half width `r`.
pub fn fluegel(w: &mut Werk, p: V, r: f32, h: f32) {
    let ton = V(0.86, 0.4, 0.17);
    let n = if w.nah { 6 } else { 2 };
    let kante = |x: f32| h + (r * r - x * x).max(0.).sqrt();
    for i in 0..n {
        let x = |i: i32| r * (2. * i as f32 / n as f32 - 1.);
        let (a, b) = (x(i) + if w.nah { 0.006 } else { 0. }, x(i + 1));
        let c = ton * w.los.zw(0.84, 1.14);
        let mut ecken = vec![p + V(a, kante(a), 0.045), p + V(a, 0., 0.045), p + V(b, 0., 0.045), p + V(b, kante(b), 0.045)];
        if !w.nah {
            let m = (a + b) * 0.5;
            ecken.push(p + V(m * 1.2, kante(m * 1.2), 0.045));
        }
        w.flaeche(0.94, Brett, c, &ecken);
    }
    if !w.nah {
        return;
    }
    for y in [0.28, h - 0.12] {
        let rundum = [Z, X, -X, Y, -Y];
        w.seiten(0.96, Eisen, METALL, p + V(-r * 0.24, y, 0.055), V(r * 1.5, 0.055, 0.026), &rundum);
        w.seiten(0.96, Eisen, METALL * 1.5, p + V(r * 0.5, y, 0.062), V(0.09, 0.09, 0.03), &rundum);
    }
    w.rund(0.961, Eisen, KUPFER, p + V(r * 0.68, h * 0.55, 0.05), p + V(r * 0.68, h * 0.55, 0.1), 0.05);
}
/// Jambs and arch in one piece around an opening of half width `r`, straight up to `h`.
#[allow(clippy::too_many_arguments)]
pub fn bogenrahmen(w: &mut Werk, f: f32, s: Stoff, c: V, p: V, r: f32, h: f32, breit: f32, tief: f32) {
    if !w.nah {
        let n = 5;
        let mut ecken = vec![p + V(r + breit, 0., 0.018), p + V(r + breit, h, 0.018)];
        for i in 1..n {
            let (sn, cs) = (std::f32::consts::PI * i as f32 / n as f32).sin_cos();
            ecken.push(p + V((r + breit) * cs, h + (r + breit) * sn, 0.018));
        }
        ecken.extend([p + V(-r - breit, h, 0.018), p + V(-r - breit, 0., 0.018)]);
        w.flaeche(f, s, c, &ecken);
        return;
    }
    let ring = |m: V, d: V| [(0., 0.), (0., tief), (breit, tief * 0.86), (breit, 0.)].map(|(a, z)| p + m + d * (r + a) + Z * z);
    let mut ringe = vec![ring(X * 0., X)];
    for i in 0..=8 {
        let (sn, cs) = (std::f32::consts::PI * i as f32 / 8.).sin_cos();
        ringe.push(ring(Y * h, V(cs, sn, 0.)));
    }
    ringe.push(ring(X * 0., -X));
    for q in ringe.windows(2) {
        let ton = c * w.los.zw(0.92, 1.08);
        w.zug(f, s, ton, q, false);
    }
}
/// A tall window with a round head, set before the boards of a wall.
pub fn rundfenster(w: &mut Werk, p: V, r: f32, h: f32, rahmen: V, stein: bool) {
    let (s, breit) = if stein { (Bruchstein, 0.15) } else { (Balken, 0.115) };
    w.loch(p + Z * 0.012, r, h);
    bogenrahmen(w, 0.932, s, rahmen, p, r, h, breit, 0.12);
    let z = Z * 0.035;
    let m = p + Y * h + z;
    w.tafel(0.936, Glas, FENSTER, p + Y * (h * 0.5) + z, X * r, Y * (h * 0.5));
    let n = if w.nah { 8 } else { 4 };
    let d = |i: i32| {
        let (sn, cs) = (std::f32::consts::PI * i as f32 / n as f32).sin_cos();
        V(cs, sn, 0.) * r
    };
    for i in 0..n {
        w.flaeche(0.936, Glas, FENSTER, &[m, m + d(i), m + d(i + 1)]);
    }
    if w.nah {
        w.block(0.95, if stein { Bruchstein } else { Brett }, rahmen, p + V(0., -0.05, 0.08), V(r * 2. + 0.42, 0.1, 0.24));
        let c = if stein { HOLZ } else { rahmen };
        w.block(0.944, Balken, c, p + V(0., (h + r) * 0.5, 0.045), V(0.05, h + r, 0.05));
        for y in [h * 0.46, h] {
            w.block(0.945, Balken, c, p + V(0., y, 0.045), V(r * 2., 0.045, 0.045));
        }
        w.block(0.952, s, rahmen, p + V(0., h + r + breit * 0.5, 0.08), V(0.15, breit + 0.06, 0.15));
    } else {
        let c = if stein { HOLZ } else { rahmen };
        w.tafel(0.944, Balken, c, p + V(0., (h + r) * 0.5, 0.05), Y * ((h + r) * 0.5), X * -0.03);
        w.tafel(0.945, Balken, c, p + V(0., h * 0.72, 0.054), X * r, Y * 0.03);
    }
}
/// A carved bracket from the wall at `p` out under a beam.
pub fn knagge(w: &mut Werk, f: f32, c: V, p: V, aus: f32, hoch: f32, breit: f32) {
    let ring = |a: f32| {
        let (sn, cs) = (a * std::f32::consts::FRAC_PI_2).sin_cos();
        // The belly of the bracket and its back in the corner.
        let vorn = V(0., -hoch * (1. - sn), aus * (1. - cs));
        let bauch = vorn + V(0., -0.05, 0.05) * (a * 3.1416).sin();
        [V(-breit * 0.5, 0., 0.) + bauch, V(breit * 0.5, 0., 0.) + bauch, V(breit * 0.5, -hoch * 0.05, 0.), V(-breit * 0.5, -hoch * 0.05, 0.)].map(|v| p + v)
    };
    let n = if w.nah { 5 } else { 1 };
    for i in 0..n {
        let (a, b) = (ring(i as f32 / n as f32), ring((i + 1) as f32 / n as f32));
        w.aussen(f, Balken, c, [a[0], b[0], b[1], a[1]], (a[2] + a[3]) * 0.5 - Y * 0.02);
        for (i, j) in [(1, 2), (0, 3)] {
            let mut seite = [b[i], a[j], a[i]];
            if (a[j] - b[i]).kreuz(a[i] - b[i]).0 * (a[i].0 - p.0) < 0. {
                seite.reverse();
            }
            w.flaeche(f, Balken, c, &seite);
        }
    }
}
/// Upright boards with cut ends over the frame of the gable, a round window in the middle.
pub fn brettergiebel(w: &mut Werk, a: f32, k: f32, vor: f32, balkon: bool, pfosten: &[f32]) {
    let h = TRAUFE;
    let Some(platz) = bretterwand(w, a, k, vor, pfosten) else { return };
    let r = 0.46;
    let (von, lang) = if balkon { (0.1, platz - 0.36 - r) } else { (0.44, (platz - 0.7 - r).max(0.4)) };
    rundfenster(w, V(0., h + von, vor + 0.1), r, lang, HOLZ * 0.72, false);
    if !balkon && w.nah {
        blumenkasten(w, V(0., h + von - 0.16, vor + 0.3), 1.0);
    }
}
/// The boards alone. Tells how high the room between wall plate and collar is, if anything fits in there.
pub fn bretterwand(w: &mut Werk, a: f32, k: f32, vor: f32, pfosten: &[f32]) -> Option<f32> {
    let h = TRAUFE;
    let basis = a + 0.14;
    let spitze = h + basis * k;
    let z = Z * vor;
    let kehl = (h + 1.9).min(spitze - 0.9).max(h + 0.4);
    let e = (spitze - kehl) / k;
    // The truss carries the boards, sill and posts show until they are nailed on.
    if vor > 0.05 {
        w.block(0.451, Balken, EICHE * 1.1, V(0., h - 0.09, vor * 0.5 - 0.02), V(basis * 2., 0.18, vor + 0.22));
        for (i, &x) in pfosten.iter().enumerate() {
            if w.nah || i == 0 || i + 1 == pfosten.len() {
                knagge(w, 0.448, HOLZ * 0.72, V(x, h - 0.17, 0.08), vor + 0.04, 0.52, 0.15);
            }
        }
    }
    kantholz(w, 0.49, [V(-e, kehl, 0.) + z, V(e, kehl, 0.) + z, V(e - 0.14 / k, kehl + 0.14, 0.) + z, V(0.14 / k - e, kehl + 0.14, 0.) + z]);
    w.lokal(z, X, |w| {
        holz(w, 0.493, -0.076, 0.076, kehl + 0.14, spitze - 0.076 * k, true);
        for r in [-1., 1.] {
            holz(w, 0.484, 0.62 * r - 0.07, 0.62 * r + 0.07, h, kehl, true);
        }
    });
    let p = |x: f32, y: f32, d: f32| V(x, y, vor + d);
    let hinten = if w.nah { EICHE * 0.45 } else { GIEBEL };
    let d = if w.nah { 0.078 } else { 0.1 };
    for r in [-1., 1.] {
        let mut halb = [p(0., spitze, d), p(0., h, d), p(basis * r, h, d)];
        if r < 0. {
            halb.reverse();
            halb.rotate_right(1);
        }
        w.flaeche(0.66, Brett, hinten, &halb);
    }
    if w.nah {
        let n = (basis / 0.29).round() as i32;
        let b = basis / n as f32;
        for i in -n..n {
            let (l, r) = (i as f32 * b + 0.008, (i + 1) as f32 * b - 0.008);
            let oben = |x: f32| spitze - x.abs() * k;
            let u = h - w.los.zw(0.09, 0.13);
            let c = GIEBEL * w.los.zw(0.76, 1.13);
            let d = 0.1 + 0.014 * (i.rem_euclid(2)) as f32;
            let m = (l + r) * 0.5;
            let f = 0.665 + 0.03 * (i + n) as f32 / (2 * n) as f32;
            w.flaeche(f, Brett, c, &[p(l, oben(l), d), p(l, u, d), p(m - b * 0.2, u - 0.09, d), p(m + b * 0.2, u - 0.09, d), p(r, u, d), p(r, oben(r), d)]);
        }
        // A moulding ties the boards together, a carved sun sits in the point.
        w.block(0.70, Balken, HOLZ * 0.8, V(0., h + 0.05, vor + 0.13), V(basis * 2. - 0.1 / k, 0.13, 0.06));
        let m = V(0., kehl + 0.5, vor + 0.11);
        if spitze - kehl > 1. {
            w.rund(0.705, Balken, HOLZ * 0.8, m, m + Z * 0.05, 0.2);
            for i in 0..8 {
                let (sn, cs) = (i as f32 * std::f32::consts::PI / 4.).sin_cos();
                w.brett(0.706, HOLZ * 1.1, m + Z * 0.055, m + V(cs * 0.17, sn * 0.17, 0.055), 0.03);
            }
        }
    }
    (spitze - h >= 2.8).then_some(kehl - h)
}
/// Warm orange boards.
pub const GIEBEL: V = V(1.75, 0.72, 0.2);

/// A small balcony with sawn boards, its floor at `p`, the wall `vor` behind it.
pub fn balkon(w: &mut Werk, p: V, breit: f32, tief: f32, vor: f32) {
    let holzton = HOLZ * 0.85;
    w.block(0.455, Balken, EICHE, p + V(0., -0.09, (tief - vor) * 0.5), V(breit, 0.16, tief + vor));
    if w.nah {
        for i in 0..7 {
            let x = breit * ((i as f32 + 0.5) / 7. - 0.5);
            let ton = HOLZ * w.los.zw(0.8, 1.05);
            w.block(0.71, Brett, ton, p + V(x, 0.012, tief * 0.5 + 0.02), V(breit / 7. - 0.014, 0.035, tief + 0.07));
        }
    }
    for r in [-1., 1.] {
        knagge(w, 0.456, holzton * 0.8, p + V(r * (breit * 0.5 - 0.16), -0.16, -vor), tief * 0.8 + vor, 0.6, 0.17);
        w.pfahl(0.92, p + V(r * (breit * 0.5 - 0.06), 0., tief - 0.05), 0.98, 0.11);
        if w.nah {
            w.kranz(0.925, Balken, holzton, p + V(r * (breit * 0.5 - 0.06), 0.98, tief - 0.05), &[(0.04, 0.), (0.085, 0.05), (0.085, 0.1), (0., 0.19)], 8);
        }
    }
    let seiten =
        [(p + V(0., 0., tief - 0.05), X, breit - 0.12), (p + V(-breit * 0.5 + 0.06, 0., tief * 0.5), Z, tief - 0.1), (p + V(breit * 0.5 - 0.06, 0., tief * 0.5), -Z, tief - 0.1)];
    for (i, (m, u, l)) in seiten.into_iter().enumerate() {
        let hinten = i > 0;
        w.balken(0.93, Balken, holzton, m - u * (l * 0.5) + Y * 0.9, m + u * (l * 0.5) + Y * 0.9, 0.09, 0.12);
        w.balken(0.93, Balken, holzton, m - u * (l * 0.5) + Y * 0.14, m + u * (l * 0.5) + Y * 0.14, 0.07, 0.08);
        if !w.nah {
            w.tafel(0.935, Brett, GIEBEL * 0.8, m + Y * 0.52, u * (l * 0.5), Y * 0.34);
            w.tafel(0.935, Brett, GIEBEL * 0.7, m + Y * 0.52, -u * (l * 0.5), Y * 0.34);
            continue;
        }
        let n = (l / 0.21).round().max(2.) as i32;
        for j in 0..n {
            let b = l / n as f32 * 0.5;
            let o = m + u * (l * ((j as f32 + 0.5) / n as f32 - 0.5));
            let c = GIEBEL * w.los.zw(0.72, 0.95);
            let f = if hinten { 0.934 } else { 0.936 };
            // Sawn like a row of vases.
            for q in [(0.17, 0.92, 0.42, 0.98), (0.42, 0.98, 0.58, 0.5), (0.58, 0.5, 0.72, 0.9), (0.72, 0.9, 0.87, 0.6)] {
                let (y, r, h, t) = q;
                for s in [-1., 1.] {
                    let e = u * (s * b);
                    let d = Z * 0. + u.kreuz(Y) * (0.012 * s);
                    w.flaeche(f, Brett, c, &[o + e * t + Y * h + d, o - e * t + Y * h + d, o - e * r + Y * y + d, o + e * r + Y * y + d]);
                }
            }
        }
    }
    blumenkasten(w, p + V(0., 0.62, tief + 0.1), breit * 0.55);
}
/// Everything that blooms in it knows the seasons.
pub fn blumenkasten(w: &mut Werk, p: V, breite: f32) {
    if !w.nah {
        w.block(0.971, Brett, EICHE * 1.42, p - Z * 0.05, V(breite, 0.19, 0.4));
        w.pflanze(0, |w| {
            w.tafel(0.98, Pflanze, V(0.17, 0.3, 0.035), p + V(0., 0.17, 0.16), X * (breite * 0.5), Y * 0.1);
            w.tafel(0.98, Pflanze, V(0.6, 0.3, 0.03), p + V(0., 0.21, 0.165), X * (breite * 0.42), Y * 0.03);
        });
        return;
    }
    w.block(0.971, Brett, EICHE * 1.42, p, V(breite, 0.194, 0.25));
    w.block(0.975, Balken, HOLZ, p + Y * 0.077, V(breite + 0.034, 0.043, 0.28));
    for j in 0..13 {
        let a = p + X * ((breite - 0.17) * (j as f32 / 12. - 0.5)) + Y * 0.1 + Z * w.los.zw(-0.08, 0.095);
        let b = a + Y * w.los.zw(0.045, 0.23) + Z * w.los.zw(0.03, 0.14);
        let gruen = V(0.137, 0.297, 0.024) * w.los.zw(0.55, 1.34);
        w.pflanze(j, |w| {
            w.laub(a, b, gruen, 0.094);
            if j % 3 != 0 {
                w.laub(b - Y * 0.033, b + Y * 0.054, if j % 4 == 0 { V(1., 0.64, 0.04) } else { V(0.98, 0.095, 0.027) }, 0.056);
            }
        });
    }
}
/// `eng`: on this side stands a turret, so shutter, sill and box stay clear of it.
#[allow(clippy::too_many_arguments)]
pub fn fenster(w: &mut Werk, x: f32, b: f32, h: f32, breite: f32, laden: Option<V>, blumen: bool, eng: f32) {
    let m = V(x, (b + h) / 2., 0.018);
    let dx = breite / 2.;
    let dy = (h - b) / 2.;
    w.tafel(0.936, Glas, FENSTER, m, X * dx, Y * dy);
    if !w.nah {
        w.tafel(0.944, Balken, HOLZ, m + Z * 0.015, Y * dy, -X * 0.031);
        w.tafel(0.945, Balken, HOLZ, m + Z * 0.019, X * dx, Y * 0.031);
    }
    if w.nah {
        for r in [-1., 0., 1.] {
            let d = if r == 0. { 0.043 } else { 0.067 };
            w.block(0.944, Balken, HOLZ, m + X * ((dx - 0.033) * r) + Z * 0.036, V(d, h - b, 0.08));
            w.block(0.945, Balken, HOLZ, m + Y * ((dy - 0.033) * r) + Z * 0.024, V(breite - 0.13, d, 0.064));
        }
        w.block(0.95, Brett, HOLZ, V(x - eng * 0.05, b - 0.022, 0.14), V(breite + 0.21 - eng.abs() * 0.1, 0.075, 0.23));
    }
    if let Some(ton) = laden {
        for r in [-1., 1.].into_iter().filter(|r| r * eng <= 0.) {
            let p = m + X * ((dx * 1.5 + 0.055) * r) + Z * 0.121;
            if !w.nah {
                w.tafel(0.96, Brett, ton, p, Y * dy, -X * (dx * 0.48));
                continue;
            }
            w.kasten(0.956, Brett, ton, p, Y * dy, -X * (dx * 0.48), Z * 0.034);
            for j in [-1., 1.] {
                let scharnier = p + Y * ((dy - 0.135) * j) - X * (r * dx * 0.37);
                w.block(0.962, Eisen, METALL * 2.6, scharnier + Z * 0.085, V(0.168, 0.038, 0.022));
                w.block(0.961, Balken, ton * 1.36, p + Y * ((dy - 0.135) * j) + Z * 0.056, V(dx, 0.093, 0.044));
            }
        }
    }
    if blumen {
        blumenkasten(w, V(x - eng * 0.11, b - 0.082, 0.286), breite + 0.17 - eng.abs() * 0.22);
    }
}
impl Werk {
    /// A tuft from `a` to `b`: leaves if it is green, a blossom if not. Far away and very small a plain bud will do.
    pub fn laub(&mut self, a: V, b: V, c: V, r: f32) {
        if self.nah && r > 0.045 {
            let u = (b - a).eins();
            let e = u.kreuz(if u.0.abs() > 0.8 { Z } else { X }).eins();
            let g = u.kreuz(e);
            let lang = (b - a).lang();
            let gruen = c.1 > c.0 * 1.15;
            // From the place itself, so that nothing built afterwards changes.
            let dreh = (a.0 * 37. + a.2 * 53. + a.1 * 17.).rem_euclid(TAU);
            for k in 0..5 {
                let w = dreh + k as f32 * TAU / 5.;
                let d = e * w.cos() + g * w.sin();
                let t = u.kreuz(d);
                let wuchs = 0.8 + 0.35 * ((dreh * 7. + k as f32 * 2.3).sin() * 0.5 + 0.5);
                let c = c * (0.8 + 0.45 * ((dreh * 3. + k as f32 * 1.7).sin() * 0.5 + 0.5));
                let q = if gruen {
                    let m = a + u * (lang * 0.55 * wuchs) + d * (r * 0.62);
                    [a + d * (r * 0.06), m + t * (r * 0.4), a + u * (lang * wuchs) + d * (r * 1.3), m - t * (r * 0.4)]
                } else {
                    let m = b + d * (r * 0.72) + u * (r * 0.16);
                    [b, m + t * (r * 0.52), b + d * (r * 1.25 * wuchs) + u * (r * 0.3), m - t * (r * 0.52)]
                };
                self.flaeche(0.99, Pflanze, c, &q);
                self.flaeche(0.99, Pflanze, c * 0.8, &[q[3], q[2], q[1], q[0]]);
            }
            if gruen {
                return;
            }
            let (mitte, r) = (V(1.3, 0.75, 0.1), r * 0.3);
            for k in 0..4 {
                let p = |k: i32| b + (e * (k as f32 * PI * 0.5).cos() + g * (k as f32 * PI * 0.5).sin()) * r + u * (r * 0.3);
                self.flaeche(0.99, Pflanze, mitte, &[p(k), p(k + 1), b + u * (r * 1.3)]);
            }
            return;
        }
        let m = (a + b) * 0.5;
        let ring = [m + X * r, m - Z * r, m - X * r, m + Z * r];
        for i in 0..4 {
            let p = ring[i];
            let q = ring[(i + 1) % 4];
            self.flaeche(0.99, Pflanze, c, &[p, q, b]);
            self.flaeche(0.99, Pflanze, c, &[q, p, a]);
        }
    }
}

#[cfg(test)]
const OBEN: f32 = TRAUFE - 0.18;
#[test]
fn streben_sind_eingepasst() {
    for l in [5., 6., 6.15, 6.83, 7., 8.12, 8.66, 8.9] {
        for i in 0..4 {
            for variante in [true, false] {
                let wand = Wand::neu(l, i, variante);
                let mut paar = vec![];
                for fach in &wand.felder {
                    assert!((1.0..=1.4).contains(&(fach.rechts - fach.links + 0.18)));
                    let Feld::Strebe(r) = fach.art else { continue };
                    paar.push(r);
                    let p = fach.strebe(r, UNTEN, OBEN);
                    assert_eq!([p[0].1, p[3].1], [UNTEN; 2]);
                    assert_eq!([p[1].1, p[2].1], [OBEN; 2]);
                    for v in p {
                        assert!(v.0 >= fach.links - 1e-5 && v.0 <= fach.rechts + 1e-5 && v.0.abs() <= wand.rand);
                        assert!((UNTEN..=OBEN).contains(&v.1));
                    }
                    for offen in &wand.felder {
                        if matches!(offen.art, Feld::Fenster | Feld::Tuer) {
                            assert!(p.iter().all(|v| v.0 < offen.links) || p.iter().all(|v| v.0 > offen.rechts));
                        }
                    }
                }
                assert_eq!(paar, [1., -1.]);
            }
        }
    }
}
