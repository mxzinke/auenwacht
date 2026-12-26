//! The church of the town, the work of years: laying of the stone, choir, nave, tower, roof, bells.
//! What is done stays as it is while the next part grows beside it, and scaffolds come and go with each part.
use super::*;
use burg::torbogen;
use dach::{Dach, Feld, dachton};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use turm::{BLAUHOLZ, DACHROT, GOLD, HONIG, ROSTSTEIN, SAND, WERKSTEIN, quader, ringwand, rundum, steinton};

pub const MASS: [f32; 2] = [15., 22.];
/// Tower: half its width, where it begins and where it ends.
const T: f32 = 2.6;
const TV: f32 = 10.2;
const TH: f32 = 5.;
/// Nave: outer face of the high wall, of the aisles, and its far end.
const MS: f32 = 3.2;
const SS: f32 = 5.3;
const LH: f32 = -4.6;
/// Heights: eaves and top of the aisle roof, eaves of the nave.
const ST: f32 = 3.9;
const SO: f32 = 5.7;
const LT: f32 = 7.4;
const LK: f32 = 1.12;
/// Choir: half its width, where the round end begins, eaves of both.
const CS: f32 = 2.6;
const CH: f32 = -8.;
const CT: f32 = 6.;
const AT: f32 = 4.9;
/// The lodge of the masons in the corner beside the tower.
const HUETTE: V = V(-5.95, 0., 8.2);
/// The great wheel in the other corner: its hub and its radius.
const RAD: V = V(5.95, 1.95, 7.3);
const RADIUS: f32 = 1.72;
/// The hat of the tower.
const HUT: f32 = 4.4;
/// Dark blue slate for the few roofs that shall be blue.
const BLAUSCHIEFER: V = V(0.13, 0.24, 0.42);
/// Brighter than any window: the shader paints it in colours.
const BUNT: V = V(1.6, 1.7, 1.8);

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Abschnitt {
    Grundstein,
    Chor,
    Langhaus,
    Turm,
    Dach,
    Glocken,
}
use Abschnitt as A;

/// What was built so far, and what was decided on the way.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub struct Kirche {
    /// How many parts are done.
    pub stufe: u8,
    /// Cheap stones: nothing is quite straight.
    pub krumm: bool,
    /// The tower first, and one storey more of it.
    pub hoch: bool,
    /// Whose face spits the rain: nobody's, the master's, the steward's.
    pub gesicht: u8,
}
impl Kirche {
    pub fn folge(&self) -> [Abschnitt; 6] {
        let (a, b) = if self.hoch { (A::Turm, A::Dach) } else { (A::Dach, A::Turm) };
        [A::Grundstein, A::Chor, A::Langhaus, a, b, A::Glocken]
    }
    /// The part that is being built.
    pub fn jetzt(&self) -> Option<Abschnitt> {
        self.folge().get(self.stufe as usize).copied()
    }
    pub fn fertig(&self, a: Abschnitt) -> bool {
        self.folge().iter().take(self.stufe as usize).any(|x| *x == a)
    }
    /// Floor of the belfry and the eaves above it.
    fn stube(&self) -> (f32, f32) {
        let y = if self.hoch { 11.8 } else { 10. };
        (y, y + 2.8)
    }
    pub fn spitze(&self) -> f32 {
        self.stube().1 + 1.55 + 1.85 + HUT
    }
    /// How high the walls of the part in hand are, `f` of the way through it.
    pub fn krone(&self, f: f32) -> f32 {
        let (von, bis, zeit) = match self.jetzt() {
            Some(A::Chor) => (0.3, CT, 0.42),
            Some(A::Langhaus) => (0.3, LT, 0.42),
            Some(A::Turm) => (0.3, self.stube().1, 0.66),
            Some(A::Dach) => (LT, LT + 0.1, 0.1),
            Some(A::Glocken) => (self.stube().1, self.stube().1, 1.),
            _ => (0., 0.3, 0.6),
        };
        von + (bis - von) * (f / zeit).clamp(0., 1.)
    }
    /// The jib of the crane: its foot on the wall, its tip, and the spot on the ground below where the loads lie.
    pub fn ausleger(&self, f: f32) -> Option<([f32; 3], [f32; 3], [f32; 3])> {
        let y = self.krone(f);
        let (fuss, spitze) = match self.jetzt()? {
            A::Grundstein => return None,
            A::Chor => (V(CS - 0.3, y, LH - 0.5), V(CS + 2.1, y + 2.2, LH - 0.9)),
            A::Langhaus | A::Dach => (V(MS - 0.3, y, TH - 0.5), V(MS + 1.25, y + 2.3, TH + 1.15)),
            A::Turm | A::Glocken => (V(T - 0.4, y, TH + 1.6), V(T + 2.1, y + 2.2, TH + 1.1)),
        };
        Some((fuss.ort(), spitze.ort(), [spitze.0, 0., spitze.2]))
    }
}

/// Everything about one of these buildings at one moment.
pub fn kirche(k: Kirche) -> Bau {
    modell(MASS, Los(77), |w, bau| {
        bau.tuer = [0., MASS[1] / 2. + 1.2];
        for (i, a) in k.folge().into_iter().enumerate().take(k.stufe as usize + 1) {
            let vorher: Vec<usize> = w.netze.iter().map(|n| n.folge.len()).collect();
            w.los = Los(77 + a as u64 * 7919);
            w.los.zw(0., 1.);
            let fertig = i < k.stufe as usize;
            let lichter = bau.lichter.len();
            baue(w, bau, &k, a);
            if !fertig {
                // No lantern before there is a wall to hang it on.
                bau.lichter.truncate(lichter);
            }
            if !fertig {
                geruest(w, &k, a);
            }
            w.oeffnen();
            if k.krumm && matches!(a, A::Chor | A::Langhaus | A::Dach) {
                verbiege(w, &vorher);
            }
            let mut ende = 0f32;
            let neu = |w: &mut Werk, mach: &mut dyn FnMut(&mut f32)| {
                for (j, n) in w.netze.iter_mut().enumerate() {
                    n.folge[vorher.get(j).copied().unwrap_or(0)..].iter_mut().for_each(&mut *mach);
                }
            };
            neu(w, &mut |f| {
                *f = if fertig { *f * FERTIG } else { takt(a, *f) };
                ende = ende.max(*f);
            });
            if !fertig {
                neu(w, &mut |f| {
                    if *f >= ende {
                        *f = 1.;
                    }
                });
            }
        }
        if k.jetzt().is_none() {
            // Nothing grows any more, and still the last nail counts as the last.
            w.flaeche(1., Erde, SAND, &[V(0., -0.5, 0.), V(0.02, -0.5, 0.), V(0.02, -0.5, -0.02)]);
        }
    })
}
/// What is done appears before anything else. The order inside is kept, the snow asks for it.
pub const FERTIG: f32 = 0.0005;

/// How the time of a part is spread: walls take long, a roof goes quickly.
fn takt(a: Abschnitt, f: f32) -> f32 {
    let punkte: &[(f32, f32)] = match a {
        A::Turm => &[(0., 0.), (0.43, 0.66), (0.72, 0.8), (1., 1.)],
        A::Dach => &[(0., 0.), (0.43, 0.05), (0.57, 0.42), (0.72, 0.44), (0.92, 0.94), (1., 1.)],
        _ => return f.max(0.001),
    };
    let i = punkte.iter().rposition(|p| p.0 <= f).unwrap_or(0).min(punkte.len() - 2);
    let (p, q) = (punkte[i], punkte[i + 1]);
    (p.1 + (q.1 - p.1) * (f - p.0) / (q.0 - p.0)).clamp(0.001, 1.)
}
/// The boards that close the great arch of the choir until there is a nave behind them, and the straw on open walls.
/// They are taken away as soon as the next part starts.
pub fn kirche_notwand(k: Kirche) -> Option<Bau> {
    // The next part has not begun yet as long as nobody works on it, so it is asked for by its number.
    let (chor, offen) = (k.stufe == 2, k.fertig(A::Langhaus) && !k.fertig(A::Dach));
    (chor || offen).then(|| {
        modell(MASS, Los(5), |w, _| {
            if chor {
                w.lokal(Z * LH, X, |w| bretterwand(w, 1.75, 2.6));
            }
            if offen && !k.fertig(A::Turm) {
                w.lokal(Z * (TH + 0.02), X, |w| bretterwand(w, 1.7, 3.));
            }
            w.flaeche(1., Erde, SAND, &[V(0., -0.5, 0.), V(0.02, -0.5, 0.), V(0.02, -0.5, -0.02)]);
        })
    })
}
/// The scaffold of a part that has just been finished, on its own, to be taken down from the top.
pub fn kirche_geruest(k: Kirche) -> Option<Bau> {
    let vorher = Kirche { stufe: k.stufe.checked_sub(1)?, ..k };
    let a = vorher.jetzt()?;
    if a == A::Grundstein {
        return None;
    }
    Some(modell(MASS, Los(77), |w, _| {
        geruest(w, &vorher, a);
        let ende = w.netze.iter().flat_map(|n| &n.folge).copied().fold(0., f32::max);
        for f in w.netze.iter_mut().flat_map(|n| &mut n.folge) {
            *f = (*f / ende).clamp(0.02, 1.);
        }
    }))
}

fn baue(w: &mut Werk, bau: &mut Bau, k: &Kirche, a: Abschnitt) {
    match a {
        A::Grundstein => grundstein(w, bau),
        A::Chor => chor(w, bau, k),
        A::Langhaus => langhaus(w, bau, k),
        A::Turm => turm(w, bau, k),
        A::Dach => dachwerk(w, k),
        A::Glocken => glocken(w, bau, k),
    }
}

/// Bends what cheap stones have made: the choir leans, the walls swell, and no line is quite level.
fn verbiege(w: &mut Werk, ab: &[usize]) {
    for (j, n) in w.netze.iter_mut().enumerate() {
        for p in &mut n.ort[ab.get(j).copied().unwrap_or(0)..] {
            let y = p[1].max(0.);
            let hinten = ((TH - 1.5 - p[2]) / 6.).clamp(0., 1.);
            p[0] += hinten * (0.034 * y + 0.1 * (p[2] * 0.9 + 0.6).sin() * (y / 3.).min(1.));
            p[1] += hinten * 0.075 * (p[2] * 1.1 + p[0] * 0.8).sin() * (y / 3.).min(1.);
        }
    }
}

// Pieces

/// The stone of the walls. Dressed blocks are brighter, cheap ones are what the river left.
fn stein(k: &Kirche) -> V {
    if k.krumm { SAND * 0.95 } else { V(1.66, 1.25, 0.82) }
}
/// A height becomes a time between two times.
fn zeit(von: f32, bis: f32, unten: f32, oben: f32) -> impl Fn(f32) -> f32 + Copy {
    move |y| von + (bis - von) * ((y - unten) / (oben - unten)).clamp(0., 1.)
}
fn lagen(w: &Werk, von: f32, bis: f32) -> Vec<f32> {
    let n = ((bis - von) / if w.nah { 0.7 } else { 2.6 }).round().max(1.) as usize;
    (0..=n).map(|i| von + (bis - von) * i as f32 / n as f32).collect()
}
/// A straight wall in courses, its outer face in the plane of the frame, never hollow while it grows.
#[allow(clippy::too_many_arguments)]
fn wand(w: &mut Werk, f: &dyn Fn(f32) -> f32, c: V, von: f32, bis: f32, dick: f32, unten: f32, oben: f32) {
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
fn koerner(w: &mut Werk, k: &Kirche, f: &dyn Fn(f32) -> f32, von: f32, bis: f32, unten: f32, oben: f32, frei: &[(f32, f32)]) {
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
fn kante(w: &mut Werk, f: &dyn Fn(f32) -> f32, m: V, x: f32, z: f32, unten: f32, oben: f32) {
    if !w.nah {
        return;
    }
    let n = ((oben - unten) / 0.4).round().max(1.) as i32;
    let h = (oben - unten) / n as f32;
    for i in 0..n {
        let (l, q) = if i % 2 == 0 { (0.62, 0.36) } else { (0.36, 0.62) };
        let y = unten + h * (i as f32 + 0.5);
        let c = steinton(w);
        w.block(f(y) + 0.003, Erde, c, V(m.0 + x * (l * 0.5 - 0.05), y, m.2 + z * (q * 0.5 - 0.05)), V(l, h - 0.025, q));
    }
}
/// A band of dressed stone along a wall, with a slope on top that throws the rain off.
fn gesims(w: &mut Werk, f: f32, von: f32, bis: f32, y: f32, vor: f32) {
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
fn fries(w: &mut Werk, f: f32, c: V, von: f32, bis: f32, y: f32) {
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
fn pfeiler(w: &mut Werk, k: &Kirche, f: &dyn Fn(f32) -> f32, x: f32, b: f32, t: f32, h: f32) {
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
fn rippe(w: &mut Werk, f: f32, c: V, p: &[V], breit: f32, dick: f32) {
    for q in p.windows(2) {
        let quer = Z.kreuz(q[1] - q[0]).eins() * (breit * 0.5);
        let (a, b, v) = (q[0], q[1], Z * dick);
        w.flaeche(f, Erde, c, &[a - quer + v, b - quer + v, b + quer + v, a + quer + v]);
        w.flaeche(f, Erde, c * 0.7, &[a - quer, b - quer, b - quer + v, a - quer + v]);
        w.flaeche(f, Erde, c * 0.7, &[a + quer + v, b + quer + v, b + quer, a + quer]);
    }
}
fn bogenpunkt(m: V, r: f32, a: f32) -> V {
    let (s, c) = a.sin_cos();
    m + V(c * r, s * r, 0.)
}
/// A tall window: coloured panes, two lights under a ring, and a frame in two steps. `p` is the middle of the sill.
fn fenster(w: &mut Werk, p: V, r: f32, h: f32) {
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
fn auge(w: &mut Werk, p: V, r: f32) {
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
fn rosette(w: &mut Werk, p: V, r: f32) {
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
fn pult(w: &mut Werk, oben: V, unten: V, quer: V, s: Stoff, c: V) {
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

// The parts

/// Trenches and the first course of the whole plan, so that one sees how big it will be. And the lodge.
fn grundstein(w: &mut Werk, bau: &mut Bau) {
    let c = WERKSTEIN * 0.82;
    // The floor, trodden first, paved later.
    w.block(0.03, Erde, BODEN * 1.5, V(0., -0.96, (TH + LH) * 0.5), V(SS * 2. - 0.4, 2., TH - LH));
    w.block(0.03, Erde, BODEN * 1.5, V(0., -0.96, (CH + LH) * 0.5), V(CS * 2. - 0.4, 2., LH - CH));
    w.block(0.03, Erde, BODEN * 1.5, V(0., -0.96, (TH + TV) * 0.5), V(T * 2. - 0.4, 2., TV - TH));
    let sockel = |w: &mut Werk, f: f32, m: V, d: V| {
        w.block(f, Bruchstein, SAND * 0.9, V(m.0, -0.82, m.2), V(d.0 + 0.2, 2.1, d.2 + 0.2));
        w.block(f + 0.02, Erde, c, V(m.0, 0.26, m.2), V(d.0 + 0.12, 0.13, d.2 + 0.12));
    };
    let d = 0.8;
    // Round the outline, the choir first.
    let bogen = |w: &mut Werk, f: f32, s, c, p: &[(f32, f32)]| {
        let n = if w.nah { 16 } else { 6 };
        ringwand(w, (f, f), s, c, Z * CH, p, FRAC_PI_2, FRAC_PI_2 * 3., n)
    };
    bogen(w, 0.16, Bruchstein, SAND * 0.9, &[(CS + 0.1, -1.85), (CS + 0.1, 0.22), (CS - d, 0.22), (CS - d, -0.2)]);
    bogen(w, 0.18, Erde, c, &[(CS + 0.06, 0.2), (CS + 0.06, 0.325), (CS - d, 0.325), (CS - d, 0.2)]);
    for s in [-1., 1.] {
        sockel(w, 0.24, V(s * (CS - d * 0.5), 0., (CH + LH) * 0.5), V(d, 0., LH - CH));
        sockel(w, 0.34, V(s * (SS + CS - d) * 0.5, 0., LH + d * 0.5), V(SS - CS + d, 0., d));
        sockel(w, 0.42, V(s * (SS - d * 0.5), 0., (TH + LH) * 0.5), V(d, 0., TH - LH));
        sockel(w, 0.5, V(s * (SS + T) * 0.5, 0., TH - d * 0.5), V(SS - T, 0., d));
        sockel(w, 0.56, V(s * (T - d * 0.5), 0., (TH + TV) * 0.5), V(d, 0., TV - TH));
        sockel(w, 0.62, V(s * (T + 1.2) * 0.5, 0., TV - d * 0.5), V(T - 1.2, 0., d));
        for z in [-3.05, 0.2, 3.4] {
            sockel(w, 0.44, V(s * (SS + 0.2), 0., z + if z < 0. { 1.63 } else { 1.6 }), V(0.6, 0., 0.7));
        }
    }
    // The stone itself lies in the corner of the choir, and everybody may touch it.
    w.lokal(V(CS + 0.35, 0.2, LH - 0.45), X, |w| {
        w.block(0.72, Erde, WERKSTEIN * 1.12, Y * 0.22, V(0.95, 0.6, 0.7));
        if w.nah {
            w.block(0.73, Erde, WERKSTEIN, Y * 0.54, V(1.03, 0.07, 0.78));
            for (m, u) in [(Z * 0.352, X), (X * 0.477, -Z)] {
                w.lokal(m + Y * 0.24, u, |w| {
                    w.tafel(0.74, Eisen, GOLD, Z * 0.012, X * 0.03, Y * 0.17);
                    w.tafel(0.74, Eisen, GOLD, V(0., 0.05, 0.013), X * 0.12, Y * 0.03);
                });
            }
        }
    });
    huette(w, bau);
    // Paving before the tower, wide enough for a wedding.
    for i in 0..if w.nah { 26 } else { 0 } {
        let (x, z) = ((i % 9) as f32 - 4., (i / 9) as f32);
        let c = WERKSTEIN * w.los.zw(0.66, 0.86);
        let ruck = w.los.zw(-0.03, 0.03);
        w.block(0.9, Erde, c, V(x * 0.62 + ruck, -0.015, TV + 1.05 + z * 0.56), V(0.58, 0.1, 0.52));
    }
    w.block(0.89, Erde, WERKSTEIN * 0.6, V(0., -0.05, TV + 1.6), V(5.7, 0.09, 1.75));
    bau.platz("grundstein", V(CS + 0.35, 0.72, LH - 0.45), 0.);
}
/// Where the masons sit in the dry: posts, half a wall of boards, benches with stones on them.
fn huette(w: &mut Werk, bau: &mut Bau) {
    let (b, t, h) = (2.7, 4.6, 2.25);
    w.lokal(HUETTE, X, |w| {
        w.block(0.03, Erde, BODEN * 1.35, Y * -0.7, V(b + 0.3, 1.47, t + 0.3));
        for x in [-1., 1.] {
            for z in [-1., 0., 1.] {
                w.pfahl(0.2, V(x * (b * 0.5 - 0.08), -0.3, z * (t * 0.5 - 0.08)), h + 0.3, 0.17);
                if w.nah && z == 0. {
                    for s in [-1., 1.] {
                        w.brett(0.42, EICHE, V(x * (b * 0.5 - 0.08), h - 0.7, s * 0.05), V(x * (b * 0.5 - 0.08), h - 0.05, s * 0.7), 0.11);
                    }
                }
            }
            w.block(0.43, Balken, EICHE, V(x * (b * 0.5 - 0.08), h - 0.06, 0.), V(0.18, 0.18, t));
        }
        for z in [-1., 1.] {
            w.block(0.435, Balken, EICHE, V(0., h - 0.06, z * (t * 0.5 - 0.08)), V(b, 0.18, 0.18));
        }
        // Boards at the back and towards the church, open to the lane.
        let n = if w.nah { 9 } else { 1 };
        for i in 0..n {
            let l = b / n as f32;
            let c = HOLZ * w.los.zw(0.62, 0.9);
            w.block(0.6, Brett, c, V(-b * 0.5 + l * (i as f32 + 0.5), h * 0.5, -t * 0.5 + 0.03), V(l - 0.012, h, 0.06));
        }
        let n = if w.nah { 14 } else { 1 };
        for i in 0..n {
            let l = t / n as f32;
            let c = HOLZ * w.los.zw(0.6, 0.85);
            w.block(0.61, Brett, c, V(b * 0.5 - 0.03, 0.55, -t * 0.5 + l * (i as f32 + 0.5)), V(0.06, 1.1, l - 0.012));
        }
        for z in [-1., 1.] {
            w.lokal(Z * (z * (t * 0.5 - 0.02)), X * z, |w| w.flaeche(0.62, Brett, HOLZ * 0.8, &[V(-b * 0.5, h, 0.), V(b * 0.5, h, 0.), Y * (h + b * 0.36)]));
        }
        Dach::neu(b, t, h, 0.74).weit(0.32, 0.34).mit(1).decke(w, Schindel, GRAUHOLZ);
        // The sign of the lodge: a mallet and a square.
        if w.nah {
            w.lokal(V(0., h + 0.42, t * 0.5 + 0.02), X, |w| {
                w.block(0.94, Brett, BLAUHOLZ, Z * 0.03, V(0.62, 0.5, 0.05));
                w.balken(0.95, Eisen, GOLD, V(-0.16, -0.16, 0.07), V(0.1, 0.12, 0.07), 0.05, 0.03);
                w.balken(0.95, Eisen, GOLD, V(0.02, 0.17, 0.07), V(0.18, 0.05, 0.07), 0.12, 0.05);
                w.balken(0.95, Eisen, GOLD, V(-0.2, 0.16, 0.07), V(-0.2, -0.14, 0.07), 0.04, 0.03);
            });
        }
        for (i, z) in [-1.45, -0.05, 1.35].into_iter().enumerate() {
            let m = V(-0.35, 0., z);
            w.block(0.93, Balken, EICHE, m + Y * 0.24, V(0.52, 0.5, 0.6));
            w.block(0.935, Brett, HOLZ * 0.8, m + Y * 0.53, V(0.8, 0.09, 0.84));
            if w.nah {
                w.lokal(m + Y * 0.575, kreis(1.4 + i as f32 * 0.3), |w| match i {
                    // A block half squared, a capital, the drum of a column.
                    0 => {
                        w.block(0.96, Erde, WERKSTEIN, V(0., 0.17, 0.), V(0.62, 0.34, 0.36));
                        w.block(0.961, Bruchstein, SAND, V(0.06, 0.36, 0.), V(0.46, 0.06, 0.3));
                    }
                    1 => w.kranz(0.962, Erde, WERKSTEIN, X * 0., &[(0.15, 0.), (0.17, 0.12), (0.29, 0.3), (0.29, 0.4), (0., 0.4)], 8),
                    _ => w.kranz(0.963, Erde, WERKSTEIN * 0.95, X * 0., &[(0.25, 0.), (0.25, 0.42), (0., 0.42)], 12),
                });
            }
        }
        dorf::lampe(w, bau, V(-0.6, 1.72, t * 0.5 + 0.16));
    });
    let l = bau.lichter.last_mut().unwrap();
    (l[0], l[2]) = (l[0] + HUETTE.0, l[2] + HUETTE.2);
    for z in [-1.45, -0.05, 1.35] {
        bau.platz("bankeisen", HUETTE + V(-1.05, 0., z), FRAC_PI_2);
    }
}

fn chor(w: &mut Werk, bau: &mut Bau, k: &Kirche) {
    let c = stein(k);
    let (sicht, dick) = (0.32, 0.7);
    let f = zeit(0.03, 0.4, 0., CT);
    let l = (LH - CH) * 0.5;
    let m = (LH + CH) * 0.5;
    for s in [1f32, -1.] {
        w.lokal(V(s * CS, 0., m), Z * -s, |w| {
            wand(w, &f, c, -l, l, dick, sicht, CT);
            koerner(w, k, &f, -l, l, sicht, CT - 0.5, &[(0., 1.)]);
            fenster(w, V(0., 1.75, 0.), 0.52, 2.2);
            gesims(w, f(1.4) + 0.01, -l, l, 1.4, 0.12);
            fries(w, 0.405, c, -l, l, CT);
        });
        kante(w, &f, V(s * CS, 0., CH), -s, 1., sicht, CT);
    }
    // The round end, lower than the rest.
    let n = if w.nah { 18 } else { 6 };
    let r = CS - 0.08;
    let g = zeit(0.03, 0.34, 0., AT);
    for p in lagen(w, sicht, AT).windows(2) {
        let t = g(p[0]);
        ringwand(w, (t, t), Bruchstein, c, Z * CH, &[(r, p[0]), (r, p[1]), (r - dick, p[1]), (r - dick, p[0])], FRAC_PI_2, FRAC_PI_2 * 3., n);
    }
    let bank = |w: &mut Werk, f: f32, y: f32, aus: f32| {
        ringwand(w, (f, f), Erde, WERKSTEIN * 0.95, Z * CH, &[(r - 0.05, y - 0.12), (r + aus, y - 0.05), (r + aus, y + 0.05), (r - 0.05, y + 0.17)], FRAC_PI_2, FRAC_PI_2 * 3., n)
    };
    bank(w, g(1.4) + 0.01, 1.4, 0.12);
    bank(w, 0.35, AT - 0.08, 0.2);
    for i in 0..3 {
        rundum(w, Z * CH, PI + (i as f32 - 1.) * 0.98, r * if w.nah { 0.995 } else { 0.97 }, |w| fenster(w, Y * 1.7, 0.42, 1.75));
    }
    for i in 0..4 {
        rundum(w, Z * CH, PI + (i as f32 - 1.5) * 0.98, r - 0.06, |w| pfeiler(w, k, &g, 0., 0.5, 0.62, 3.5));
    }
    if w.nah {
        for i in 0..14 {
            let a = PI + (i as f32 - 6.5) * 0.21;
            rundum(w, Z * CH, a, r, |w| {
                let c = steinton(w);
                w.block(0.352, Erde, c, V(0., AT - 0.33, 0.05), V(0.18, 0.22, 0.24));
            });
        }
    }
    // Both ends of the straight part: a gable over the round one, and the great arch towards the nave.
    let (b, kk) = (CS * 2., 1.16);
    for (z, u) in [(CH, -1f32), (LH, 1.)] {
        w.lokal(Z * z, X * u, |w| {
            if u < 0. {
                wand(w, &f, c, -CS, CS, dick, AT - 0.8, CT);
            } else {
                let t = f(2.2);
                torbogen(w, t, 1.7, 2.6, CS, CT, -dick, 0.);
            }
            w.flaeche(0.42, Bruchstein, c, &[V(-CS, CT, 0.), V(CS, CT, 0.), Y * (CT + CS * kk)]);
            w.flaeche(0.42, Bruchstein, c * 0.8, &[V(CS, CT, -0.3), V(-CS, CT, -0.3), V(0., CT + CS * kk, -0.3)]);
            if u < 0. {
                auge(w, Y * (CT + 1.35), 0.34);
            }
        });
    }
    Dach::neu(b, LH - CH, CT, kk).weit(0.5, 0.42).mit(2).decke_bei(w, Z * m, Ziegel, DACHROT);
    // Half a hat over the round end.
    let (rand, hoch) = (r + 0.42, 2.7);
    let traufe = Z * CH + Y * AT;
    ringwand(w, (0.5, 0.5), Brett, EICHE, traufe, &[(0.3, -0.02), (rand - 0.04, -0.02), (rand - 0.02, 0.08)], FRAC_PI_2, FRAC_PI_2 * 3., n);
    if w.nah {
        for i in 0..=16 {
            rundum(w, traufe, FRAC_PI_2 + PI * i as f32 / 16., 0., |w| w.block(0.505, Balken, HOLZ * 0.8, V(0., -0.09, rand - 0.24), V(0.1, 0.13, 0.42)));
        }
        for i in 0..7 {
            let d = kreis(FRAC_PI_2 + PI * (i as f32 + 0.5) / 7.);
            let p = |t: f32| {
                let (a, y) = turm::schwung(t);
                traufe + d * (rand * a - 0.14) + Y * (hoch * y - 0.05)
            };
            w.brett(0.52, EICHE, p(0.02), p(0.4), 0.09);
            w.brett(0.52, EICHE, p(0.4), p(0.9), 0.09);
        }
    }
    let glocke = |t: f32| {
        let (a, y) = turm::schwung(t);
        (rand * a, hoch * y)
    };
    turm::haut(w, (0.725, 0.89), Schindel, BLAUSCHIEFER, traufe, &glocke, FRAC_PI_2, FRAC_PI_2 * 3., 0.42);
    bau.lichter.push([0., 3., CH - CS - 0.4]);
    // Cheap walls want a crutch.
    if k.krumm {
        for z in [CH + 0.7, LH - 0.8] {
            w.brett(0.97, EICHE, V(CS + 2.1, -0.3, z), V(CS + 0.25, 3.6, z), 0.24);
            w.block(0.965, Balken, EICHE, V(CS + 0.17, 3.6, z), V(0.12, 1., 0.34));
            w.block(0.96, Erde, STEIN, V(CS + 2.1, 0.02, z), V(0.6, 0.24, 0.6));
        }
    }
}
/// Upright boards in an arch, two rails across, and a small door for whoever carries the candles.
fn bretterwand(w: &mut Werk, r: f32, h: f32) {
    let n = if w.nah { 13 } else { 3 };
    for i in 0..n {
        let b = 2. * r / n as f32;
        let x = -r + b * (i as f32 + 0.5);
        let oben = h + (r * r - (x.abs() + b * 0.3).min(r).powi(2)).max(0.).sqrt();
        let c = HOLZ * w.los.zw(0.68, 1.05);
        w.block(0.3 + 0.6 * i as f32 / n as f32, Brett, c, V(x, oben * 0.5, 0.05), V(b - 0.015, oben, 0.06));
    }
    for y in [0.7, h] {
        w.block(0.95, Balken, EICHE, V(0., y, 0.12), V(2. * r - 0.1, 0.15, 0.1));
    }
    if w.nah {
        w.block(0.97, Brett, BLAUHOLZ, V(0.3, 0.98, 0.17), V(0.8, 1.8, 0.05));
        w.block(0.98, Eisen, METALL, V(0.6, 1., 0.21), V(0.07, 0.07, 0.06));
    }
}

fn langhaus(w: &mut Werk, bau: &mut Bau, k: &Kirche) {
    let c = stein(k);
    let (unten, dick) = (0.32, 0.6);
    let f = zeit(0.03, 0.4, 0., LT);
    let (l, m) = ((TH - LH) * 0.5, (TH + LH) * 0.5);
    let fenster_x = [-3.2, 0., 3.2];
    for s in [1f32, -1.] {
        // The aisle outside, three windows and the piers between them.
        w.lokal(V(s * SS, 0., m), Z * -s, |w| {
            wand(w, &f, c, -l, l, dick, unten, ST);
            koerner(w, k, &f, -l, l, unten, ST - 0.4, &fenster_x.map(|x| (x, 0.95)));
            for x in fenster_x {
                fenster(w, V(x, 1.3, 0.), 0.55, 1.35);
            }
            gesims(w, f(1.) + 0.01, -l, l, 0.98, 0.11);
            for (i, x) in [-l + 0.3, -1.6, 1.6, l - 0.3].into_iter().enumerate() {
                pfeiler(w, k, &f, x, 0.56, 0.62, 3.2);
                // Whoever has a face to give looks out over the piers in the middle.
                if k.gesicht > 0 && (i == 1 || i == 2) {
                    w.lokal(V(x, 3.62, 0.5), X, |w| fratze(w, 0.43, k.gesicht, 0.92));
                } else if k.gesicht == 0 && w.nah {
                    w.block(0.43, Erde, STEIN, V(x, 3.62, 0.4), V(0.2, 0.2, 0.85));
                }
            }
        });
        // The high wall: outside three round windows, inside the arches towards the aisle.
        w.lokal(V(s * MS, 0., m), Z * -s, |w| {
            wand(w, &f, c, -l, l, dick, unten, LT);
            koerner(w, k, &f, -l, l, SO, LT - 0.4, &fenster_x.map(|x| (x, 0.7)));
            gesims(w, f(SO) + 0.012, -l, l, SO + 0.16, 0.2);
            fries(w, 0.405, c, -l, l, LT);
            for x in fenster_x {
                auge(w, V(x, SO + 0.75, 0.), 0.4);
            }
        });
        w.lokal(V(s * (MS - dick), 0., m), Z * s, |w| {
            for x in fenster_x {
                nische(w, f(3.4) + 0.01, V(x, 0.3, 0.02), 1.12, 2.3);
            }
            for x in [-4.75, -1.6, 1.6, 4.75] {
                if w.nah {
                    w.kranz(f(2.) + 0.01, Erde, WERKSTEIN, V(x, 0.3, -0.04), &[(0.42, 0.), (0.34, 0.2), (0.3, 0.3), (0.3, 2.1), (0.42, 2.3), (0.42, 2.45), (0., 2.45)], 10);
                }
            }
        });
        // Ends of the aisle, half a gable each.
        for (z, u) in [(TH, 1f32), (LH, -1.)] {
            w.lokal(Z * z, X * u, |w| {
                let x = s * u;
                let (a, b) = if x > 0. { (MS - 0.65, SS) } else { (-SS, -MS + 0.65) };
                wand(w, &f, c, a, b, dick, unten, ST);
                let innen = V(x * (MS - 0.05), 0., 0.);
                let p = [V(x * SS, ST, 0.), innen + Y * ST, innen + Y * (SO - 0.06)];
                w.flaeche(0.41, Bruchstein, c, &if x > 0. { [p[1], p[0], p[2]] } else { p });
                if u > 0. {
                    fenster(w, V(x * 4.2, 1.45, 0.), 0.4, 1.2);
                    // A slope of dressed stones over the half gable.
                    let n = if w.nah { 6 } else { 1 };
                    for i in 0..n {
                        let q = |t: f32| V(x * (SS + 0.1), ST - 0.02, 0.) * (1. - t) + (innen + Y * SO) * t;
                        let c = steinton(w);
                        w.balken(0.42, Erde, c, q(i as f32 / n as f32), q((i as f32 + 0.97) / n as f32), 0.14, 0.34);
                    }
                }
            });
            kante(w, &f, V(s * SS, 0., z), -s, if z > 0. { -1. } else { 1. }, unten, ST);
        }
        pult(w, V(s * (MS + 0.02), SO + 0.02, m), V(s * (SS + 0.46), ST - 0.13, m), Z * (-s * (l - 0.32)), Ziegel, DACHROT * 0.94);
    }
    // The two ends of the nave. Boards fill the west gable, the tower or the roof will cover it.
    for (z, u) in [(TH, 1f32), (LH, -1.)] {
        w.lokal(Z * z, X * u, |w| {
            if u > 0. {
                torbogen(w, f(3.), 1.7, 3., MS, LT, -dick, 0.);
            } else {
                wand(w, &f, c, -MS, -CS + 0.3, dick, unten, LT);
                wand(w, &f, c, CS - 0.3, MS, dick, unten, LT);
                wand(w, &f, c, -CS + 0.3, CS - 0.3, dick, CT - 0.6, LT);
            }
        });
        for s in [-1., 1.] {
            kante(w, &f, V(s * MS, 0., z), -s, if z > 0. { -1. } else { 1. }, if z > 0. { ST } else { unten }, LT);
        }
    }
    // Slabs on the floor.
    w.tafel(0.62, Erde, WERKSTEIN * 0.62, V(0., 0.08, m), X * (MS - dick), Z * -(l - 0.1));
    if w.nah {
        for i in 0..8 {
            w.tafel(0.63, Erde, WERKSTEIN * if i % 2 == 0 { 0.78 } else { 0.7 }, V(0., 0.09, LH + 1.1 + i as f32 * 1.08), X * 0.7, Z * -0.5);
        }
    }
    for s in [-1., 1.] {
        dorf::lampe(w, bau, V(s * (SS - 1.9), 2.3, TH + 0.17));
    }
}
/// The dark of an arch one cannot walk through, in a frame of stones.
fn nische(w: &mut Werk, f: f32, p: V, r: f32, h: f32) {
    let m = p + Y * h;
    let n = if w.nah { 8 } else { 3 };
    let mut rand = vec![p - X * r, p + X * r];
    rand.extend((0..=n).map(|i| bogenpunkt(m, r, PI * i as f32 / n as f32)));
    w.flaeche(f, Erde, V(0.05, 0.04, 0.032), &rand);
    if w.nah {
        let bogen: Vec<_> = (0..=n).map(|i| bogenpunkt(m, r + 0.1, PI * i as f32 / n as f32)).collect();
        rippe(w, f + 0.002, WERKSTEIN * 0.9, &bogen, 0.24, 0.06);
    }
}

fn turm(w: &mut Werk, bau: &mut Bau, k: &Kirche) {
    let c = stein(k);
    let c = if k.krumm { c * 1.04 } else { c };
    let (stube, oben) = k.stube();
    let (unten, dick) = (0.32, 0.65);
    let m = Z * ((TH + TV) * 0.5);
    let f = zeit(0.02, 0.405, 0., oben);
    let gerade = Kirche { krumm: false, ..*k };
    // The ledges tell the storeys apart.
    let baender: Vec<f32> = if k.hoch { vec![4.3, 7.6, 9.7, stube] } else { vec![4.3, 7.7, stube] };
    w.lokal(m, X, |w| {
        for (i, u) in [X, -Z, -X, Z].into_iter().enumerate() {
            w.lokal(u.kreuz(Y) * T, u, |w| {
                if i == 0 {
                    torbogen(w, f(1.8), 1.05, 2., T, 3.4, -dick, 0.);
                    wand(w, &f, c, -T, T, dick, 3.4, stube);
                } else {
                    wand(w, &f, c, -T, T, dick, unten, stube);
                }
                let frei = [(0., if i == 0 { 1.5 } else { 0.55 })];
                koerner(w, k, &f, -T + 0.4, T - 0.4, if i == 0 { 4.6 } else { unten }, stube - 0.3, &frei);
                for &y in &baender {
                    gesims(w, f(y) + 0.008, -T - 0.05, T + 0.05, y, 0.17);
                }
                fries(w, f(stube) + 0.002, c, -T + 0.35, T - 0.35, stube - 0.13);
                match i {
                    0 => rosette(w, Y * 6.1, 1.12),
                    2 => {}
                    _ => {
                        fenster(w, Y * 5.2, 0.32, 1.2);
                        burg::bogen(w, Y * 2.1, 0.19, 0.8, false);
                    }
                }
                if k.hoch && i != 2 {
                    for x in [-0.55, 0.55] {
                        burg::bogen(w, V(x, 8.05, 0.), 0.27, 0.85, false);
                    }
                }
                // The belfry: one wide arch on every side, two lights in it.
                w.lokal(Y * stube, X, |w| {
                    let r = 1.12;
                    torbogen(w, f(stube + 0.6), r, 1.15, T, oben - stube, -dick, 0.);
                    w.block(f(stube + 0.4), Bruchstein, c, V(0., 0.24, -dick * 0.5), V(2. * r, 0.5, dick - 0.1));
                    gesims(w, f(stube + 0.5), -r - 0.1, r + 0.1, 0.5, 0.12);
                    let e = f(stube + 1.) + 0.004;
                    if w.nah {
                        w.kranz(e, Erde, WERKSTEIN, V(0., 0.5, -0.2), &[(0.16, 0.), (0.1, 0.12), (0.1, 0.86), (0.19, 1.02), (0.19, 1.12), (0., 1.12)], 8);
                        for s in [-1., 1.] {
                            let p: Vec<_> = (0..=6).map(|j| bogenpunkt(V(s * 0.55, 1.6, -0.27), 0.5, PI * j as f32 / 6.)).collect();
                            rippe(w, e + 0.004, WERKSTEIN, &p, 0.13, 0.2);
                        }
                        let p: Vec<_> = (0..=10).map(|j| bogenpunkt(V(0., 2.03, -0.25), 0.2, TAU * j as f32 / 10.)).collect();
                        rippe(w, e + 0.004, WERKSTEIN, &p, 0.1, 0.16);
                    } else {
                        w.block(e, Erde, WERKSTEIN, V(0., 1.2, -0.2), V(0.22, 1.6, 0.22));
                    }
                });
                giebel(w, oben);
            });
        }
        // Piers clasp the corners, the upper ones slimmer.
        for x in [-1f32, 1.] {
            for z in [-1f32, 1.] {
                let e = V(x * T, 0., z * T);
                for (b, u, o) in [(1.25, -0.4, 4.2), (0.98, 4.2, 7.8), (0.72, 7.8, stube - 0.55)] {
                    if z < 0. && o < LT {
                        continue;
                    }
                    for p in lagen(w, u, o).windows(2) {
                        w.block(f(p[0]), Bruchstein, c * 0.97, e + Y * ((p[0] + p[1]) * 0.5), V(b, p[1] - p[0], b));
                    }
                    let h = b * 0.5 + 0.05;
                    w.kranz(f(o) + 0.004, Erde, WERKSTEIN * 1.02, e + Y * o, &[(h * 1.414, -0.08), (h * 1.414, 0.03), (0.2, 0.5)], 4);
                    for (sx, sz) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                        // Only the edges one can see.
                        if sx * x > 0. || sz * z > 0. {
                            kante(w, &f, e + V(sx * b * 0.5, 0., sz * b * 0.5), -sx, -sz, u.max(unten), o - 0.08);
                        }
                    }
                }
                if k.gesicht > 0 {
                    let d = V(x, 0., z).eins();
                    w.lokal(e + d * 0.3 + Y * (stube - 0.32), Y.kreuz(d), |w| fratze(w, f(stube) + 0.01, k.gesicht, 1.35));
                }
            }
        }
        // Boards inside, so that nobody looks down a well.
        let mut y = 1.;
        while y < oben {
            w.block(f(y - 0.4).max(0.03), Brett, HOLZ * 0.7, Y * (y - 0.4), V(2. * T - 1.2, 0.12, 2. * T - 1.2));
            y += if w.nah { 1.4 } else { 4. };
        }
        w.block(f(stube) + 0.005, Brett, HOLZ * 0.8, Y * (stube + 0.35), V(2. * T - 1.2, 0.12, 2. * T - 1.2));
        if k.hoch {
            turmgang(w, 9.7);
        }
        // Two roofs cross, and out of the crossing grows the lantern with its hat.
        let (b, kk) = (T * 2., 1.08);
        for u in [X, Z] {
            w.lokal(X * 0., u, |w| Dach::neu(b, b, oben, kk).weit(0.5, 0.55).mit(2).decke(w, Ziegel, DACHROT));
        }
        let fuss = Y * (oben + 1.55);
        w.kranz(0.445, Balken, EICHE, fuss, &[(1.5, -1.3), (1.5, 0.02), (0., 0.02)], if w.nah { 10 } else { 7 });
        turm::stube(w, fuss, 1.55, 1.85, 8, 1, BLAUHOLZ, HONIG);
        turm::kegel(w, fuss + Y * 1.85, 2.16, HUT, Ziegel, DACHROT);
    });
    portal(w, bau, &gerade, m.2 + T);
    let y = k.stube().1 + 2.6;
    bau.lichter.push([0., y, m.2 + 1.9]);
}
/// The room of the watchman has a gallery all round, so that he can look for smoke.
fn turmgang(w: &mut Werk, y: f32) {
    let aus = T + 0.95;
    for (i, u) in [X, -Z, -X, Z].into_iter().enumerate() {
        w.lokal(u.kreuz(Y) * T, u, |w| {
            let l = aus;
            w.block(0.412, Brett, HOLZ * 0.85, V(0., y + 0.02, 0.5), V(2. * l, 0.12, 0.95));
            for (hoch, d) in [(0.95, 0.12), (0.5, 0.08)] {
                w.block(0.428, Balken, BLAUHOLZ, V(0., y + hoch, 0.89), V(2. * l - 0.1, d, 0.1));
            }
            let n = if w.nah { 6 } else { 2 };
            for j in 0..=n {
                let x = (l - 0.08) * (2. * j as f32 / n as f32 - 1.);
                w.block(0.422, Balken, EICHE, V(x, y + 0.5, 0.89), V(0.12, 0.95, 0.12));
                if w.nah && x.abs() < T {
                    w.brett(0.409, EICHE, V(x, y - 0.95, 0.02), V(x, y - 0.05, 0.85), 0.14);
                }
            }
            if i != 2 {
                w.block(0.93, Brett, HOLZ * 0.7, V(0., y + 0.95, 0.03), V(0.7, 1.75, 0.08));
            }
        });
    }
}
/// A gable of the tower: timber and plaster like every house in town, only higher up.
fn giebel(w: &mut Werk, oben: f32) {
    let (kk, z) = (1.08, 0.02);
    let h = T * kk;
    w.flaeche(0.46, Putz, HONIG, &[V(-T, oben - 0.02, -0.02), V(T, oben - 0.02, -0.02), Y * (oben + h)]);
    w.block(0.45, Balken, EICHE, V(0., oben + 0.05, z), V(2. * T + 0.1, 0.24, 0.22));
    let hoch = 1.1;
    let breit = (h - hoch) / kk;
    w.block(0.455, Balken, EICHE, V(0., oben + hoch, z), V(2. * breit, 0.17, 0.14));
    for s in [-1., 1.] {
        w.block(0.453, Balken, EICHE, V(s * 0.72, oben + hoch * 0.5 + 0.05, z), V(0.16, hoch - 0.2, 0.14));
        if w.nah {
            w.balken(0.454, Balken, EICHE, V(s * 1.95, oben + 0.15, z), V(s * 1.05, oben + hoch - 0.05, z), 0.14, 0.12);
        }
    }
    turm::fenster(w, V(0., oben + 0.24, 0.01), 0.78, 0.8, BLAUHOLZ);
    fachwerk::rundfenster(w, V(0., oben + hoch + 0.3, 0.), 0.2, 0.3, BLAUHOLZ, false);
}
/// The way in: a porch of stone with a gable, three steps, a door in blue and gold.
fn portal(w: &mut Werk, bau: &mut Bau, k: &Kirche, z: f32) {
    let c = stein(k);
    let vor = 0.62;
    w.lokal(Z * z, X, |w| {
        torbogen(w, 0.3, 1.22, 1.95, 1.95, 3.35, 0., vor);
        let giebel = [V(-2.08, 3.35, vor), V(2.08, 3.35, vor), V(0., 5.05, vor)];
        w.flaeche(0.33, Bruchstein, c, &giebel);
        for s in [-1f32, 1.] {
            let (a, b) = (V(s * 2.2, 3.28, 0.), V(0., 5.18, 0.));
            let n = if w.nah { 6 } else { 1 };
            for i in 0..n {
                let q = |t: f32| a + (b - a) * t + Z * (vor * 0.5 + 0.03);
                let c = steinton(w);
                w.balken(0.34, Erde, c, q(i as f32 / n as f32), q((i as f32 + 0.97) / n as f32), 0.16, vor + 0.2);
            }
            // Slim columns in the reveal.
            if w.nah {
                for (x, z) in [(1.12, vor - 0.1), (1.0, 0.22)] {
                    w.kranz(0.32, Erde, WERKSTEIN * 1.05, V(s * x, 0.28, z), &[(0.15, 0.), (0.09, 0.14), (0.085, 1.5), (0.15, 1.68), (0.15, 1.78), (0., 1.78)], 8);
                }
            }
            w.kranz(0.345, Erde, WERKSTEIN, V(s * 2.12, 3.42, vor * 0.5), &[(0.2, -0.1), (0.2, 0.42), (0.27, 0.5), (0., 1.15)], if w.nah { 8 } else { 4 });
        }
        w.kranz(0.35, Eisen, GOLD, V(0., 5.2, vor * 0.5), &[(0.1, 0.), (0.17, 0.12), (0.1, 0.27), (0., 0.4)], if w.nah { 8 } else { 4 });
        // The sun over the door.
        let o = V(0., 4.05, vor);
        if w.nah {
            for i in 0..12 {
                let a = TAU * i as f32 / 12.;
                w.tafel(0.955, Eisen, GOLD, bogenpunkt(o, 0.33, a) + Z * 0.03, bogenpunkt(X * 0., 0.09, a), bogenpunkt(X * 0., 0.026, a + FRAC_PI_2));
            }
        }
        w.rund(0.956, Eisen, GOLD, o, o + Z * 0.06, 0.2);
        // Leaves with a wicket in the right one.
        burg::bogen(w, V(0., 0.3, 0.02), 0.98, 1.72, true);
        // Glass over the door: at night the light falls on the steps.
        let o = V(0., 2.02, 0.07);
        let n = if w.nah { 8 } else { 3 };
        for i in 0..n {
            w.flaeche(0.95, Glas, BUNT, &[o, bogenpunkt(o, 0.93, PI * i as f32 / n as f32), bogenpunkt(o, 0.93, PI * (i + 1) as f32 / n as f32)]);
        }
        if w.nah {
            for i in 1..4 {
                rippe(w, 0.953, WERKSTEIN, &[bogenpunkt(o, 0.24, PI * i as f32 / 4.), bogenpunkt(o, 0.95, PI * i as f32 / 4.)], 0.06, 0.05);
            }
            let b: Vec<_> = (0..=6).map(|i| bogenpunkt(o, 0.24, PI * i as f32 / 6.)).collect();
            rippe(w, 0.954, WERKSTEIN, &b, 0.07, 0.06);
            w.block(0.952, Erde, WERKSTEIN, o, V(1.94, 0.12, 0.12));
        }
        if w.nah {
            for s in [-1., 1.] {
                for i in 0..3 {
                    let c = BLAUHOLZ * w.los.zw(0.85, 1.1);
                    w.block(0.95, Brett, c, V(s * (0.17 + i as f32 * 0.3), 1.2, 0.075), V(0.28, 1.7, 0.05));
                }
                for y in [0.62, 1.72] {
                    w.block(0.972, Eisen, GOLD * 0.55, V(s * 0.5, y, 0.115), V(0.85, 0.08, 0.03));
                }
                w.rund(0.974, Eisen, GOLD, V(s * 0.12, 1.2, 0.1), V(s * 0.12, 1.2, 0.17), 0.07);
            }
        }
        for j in 0..3 {
            let (t, y) = (0.34 * (3 - j) as f32, 0.1 * (j + 1) as f32);
            w.block(
                0.36 + 0.004 * j as f32,
                Erde,
                WERKSTEIN * if j % 2 == 0 { 0.92 } else { 1. },
                V(0., y * 0.5 - 0.1, vor + t * 0.5 - 0.35),
                V(3.1 + 0.3 * (3 - j) as f32, y + 0.2, t + 0.7),
            );
        }
        for s in [-1., 1.] {
            dorf::lampe(w, bau, V(s * 1.6, 2.3, vor + 0.17));
        }
    });
    for l in bau.lichter.iter_mut().rev().take(2) {
        l[2] += z;
    }
}

/// Rafters and tiles over the nave, and a small blue turret where nave and choir meet.
fn dachwerk(w: &mut Werk, _k: &Kirche) {
    let (l, m) = (TH - LH, (TH + LH) * 0.5);
    let b = MS * 2.;
    let spitze = LT + MS * LK;
    for (z, u) in [(TH - 0.03, 1f32), (LH, -1.)] {
        w.lokal(Z * z, X * u, |w| {
            w.flaeche(0.46, Putz, HONIG, &[V(-MS, LT, 0.), V(MS, LT, 0.), Y * spitze]);
            w.flaeche(0.46, Brett, HOLZ * 0.6, &[V(MS, LT, -0.1), V(-MS, LT, -0.1), V(0., spitze, -0.1)]);
            w.block(0.45, Balken, EICHE, V(0., LT + 0.06, 0.02), V(b, 0.24, 0.2));
            for (h, r) in [(1.25, 0.6), (2.35, 0.)] {
                let halb = (spitze - LT - h) / LK;
                w.block(0.455, Balken, EICHE, V(0., LT + h, 0.03), V(halb * 2., 0.17, 0.14));
                if w.nah && r > 0. {
                    for s in [-1., 1.] {
                        w.block(0.453, Balken, EICHE, V(s * 0.8, LT + h * 0.5 + 0.08, 0.03), V(0.16, h - 0.2, 0.14));
                        w.balken(0.454, Balken, EICHE, V(s * 2.5, LT + 0.2, 0.03), V(s * 1.5, LT + h - 0.05, 0.03), 0.15, 0.12);
                    }
                }
            }
            fachwerk::rundfenster(w, V(0., LT + 1.5, 0.), 0.22, 0.35, BLAUHOLZ, false);
        });
    }
    let form = Dach::neu(b, l, LT, LK).weit(0.55, 0.45).mit(0);
    let first = form.first();
    form.decke_bei(w, Z * m, Ziegel, DACHROT);
    // The turret for the small bell that calls people to work. It rides on the ridge, so it comes last.
    let vorher: Vec<usize> = w.netze.iter().map(|n| n.folge.len()).collect();
    let p = V(0., first - 0.55, LH + 1.35);
    let n = if w.nah { 8 } else { 6 };
    w.kranz(0.9, Brett, HOLZ * 0.8, p, &[(0.52, -0.2), (0.52, 1.1), (0.66, 1.18), (0.66, 1.26), (0., 1.26)], n);
    for i in 0..if w.nah { 6 } else { 4 } {
        let d = kreis(TAU * (i as f32 + 0.5) / if w.nah { 6. } else { 4. }) * 0.46;
        w.pfahl(0.905, p + d + Y * 1.2, 1.05, 0.1);
    }
    w.kranz(0.908, Balken, EICHE, p + Y * 2.2, &[(0.4, 0.), (0.55, 0.), (0.55, 0.12), (0., 0.12)], n);
    turm::bronze(w, 0.93, p + Y * 1.55, 0.24);
    turm::kegel(w, p + Y * 2.3, 0.86, 2.3, Schindel, BLAUSCHIEFER);
    let s = p + Y * (4.6 + 0.6);
    w.brett(0.98, GOLD, s - Y * 0.1, s + Y * 0.62, 0.055);
    w.block(0.99, Eisen, GOLD, s + Y * 0.38, V(0.34, 0.055, 0.055));
    for (j, n) in w.netze.iter_mut().enumerate() {
        let deckt = matches!(n.stoff, Schindel);
        // Finished tiles are known by their time, see `schnee`.
        n.folge[vorher.get(j).copied().unwrap_or(0)..].iter_mut().for_each(|f| {
            *f = if deckt {
                0.9 + (*f - 0.7) * 0.05
            } else if *f < 0.89 {
                0.895 + (*f - 0.4) * 0.01
            } else {
                0.91 + (*f - 0.89) * 0.8
            }
        });
    }
}

/// Bells in their frame, and everything that shines.
fn glocken(w: &mut Werk, bau: &mut Bau, k: &Kirche) {
    let (stube, oben) = k.stube();
    let m = Z * ((TH + TV) * 0.5);
    let y = stube + 0.42;
    w.lokal(m, X, |w| {
        for s in [-1., 1.] {
            for z in [-1., 1.] {
                w.block(0.1, Balken, EICHE, V(s * 1.62, y + 1.05, z * 0.75), V(0.2, 2.1, 0.2));
            }
            w.block(0.05, Balken, EICHE, V(s * 1.62, y + 0.08, 0.), V(0.24, 0.2, 2.6));
            w.block(0.16, Balken, EICHE, V(s * 1.62, y + 2.05, 0.), V(0.22, 0.22, 1.9));
            if w.nah {
                for z in [-1., 1.] {
                    w.brett(0.14, EICHE, V(s * 1.62, y + 0.2, z * 1.2), V(s * 1.62, y + 1.9, z * 0.1), 0.15);
                }
            }
        }
        w.block(0.18, Balken, EICHE, V(0., y + 2.05, 0.), V(0.2, 0.22, 1.9));
        for z in [-1., 1.] {
            w.block(0.2, Balken, EICHE, V(0., y + 2.05, z * 0.85), V(3.4, 0.2, 0.2));
        }
    });
    // Each swings about its own yoke. From afar they hang still.
    for (x, r) in [(-0.82, 0.66), (0.86, 0.5)] {
        let joch = m + V(x, y + 2., 0.);
        let glocke = |w: &mut Werk, p: V| {
            w.block(0.5, Balken, HOLZ * 0.8, p + Y * 0.04, V(0.7, 0.26, 0.26));
            turm::bronze(w, if x < 0. { 0.3 } else { 0.45 }, p - Y * (r * 2.3 + 0.06), r);
        };
        if w.nah {
            w.dreh(bau, joch, X, |w| glocke(w, X * 0.));
        } else {
            glocke(w, joch);
        }
    }
    let p = m + Y * (k.spitze() + 0.95);
    w.brett(0.6, METALL, p - Y * 0.3, p + Y * 0.95, 0.075);
    w.block(0.65, Eisen, GOLD, p + Y * 0.35, V(0.86, 0.12, 0.1));
    w.block(0.64, Eisen, GOLD, p + Y * 0.35, V(0.13, 0.86, 0.11));
    if w.nah {
        for (x, y) in [(-0.46, 0.35), (0.46, 0.35)] {
            w.rund(0.66, Eisen, GOLD, p + V(x, y, -0.07), p + V(x, y, 0.07), 0.12);
        }
    }
    wetterhahn::wetterhahn(w, p + Y * 0.95, X, 1.05);
    // Cloth beside the portal, blue and red as everywhere on feast days.
    for (s, c) in [(-1., BLAU), (1., OXID)] {
        burg::langbanner(w, m + V(s * 1.78, 7.45, T + 0.16), 0.72, 2.9, c);
    }
    // The gilded hand of a sundial: it has no works that could be wrong.
    w.lokal(m + X * (T + 0.02) + Y * (stube - 2.35), Z * -1., |w| {
        w.kranz_wand(0.8, 0.78);
        for i in if w.nah { 0..9 } else { 0..0 } {
            let a = PI + PI * i as f32 / 8.;
            w.tafel(0.85, Eisen, GOLD, bogenpunkt(Z * 0.07, 0.6, a), bogenpunkt(X * 0., 0.08, a), bogenpunkt(X * 0., 0.022, a + FRAC_PI_2));
        }
        w.brett(0.9, GOLD, Z * 0.05, V(0., -0.3, 0.45), 0.045);
    });
    for s in [-1., 1.] {
        w.lokal(V(s * 2.35, 0.03, TV + 1.35), X, |w| platz::zuber(w, X * 0., true));
    }
    let _ = oben;
}
impl Werk {
    /// A blue disc with a rim, flat on a wall.
    fn kranz_wand(&mut self, f: f32, r: f32) {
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
fn fratze(w: &mut Werk, f: f32, wer: u8, g: f32) {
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

// Scaffolds

/// Two rows of poles with boards on every lift, along a wall. The frame stands on the ground at the wall, z looks away from it.
fn ruestung(w: &mut Werk, f: &dyn Fn(f32) -> f32, von: f32, bis: f32, hoch: f32, weg: f32) {
    let n = ((bis - von) / 2.2).round().max(1.) as i32;
    let lift = 1.95;
    let k = (hoch / lift).ceil() as i32;
    let tief = 0.95;
    for i in 0..=n {
        let x = von + (bis - von) * i as f32 / n as f32;
        for z in [weg, weg + tief] {
            // Poles are lashed on as it climbs.
            for j in 0..k {
                let (u, o) = (lift * j as f32 - if j == 0 { 0.4 } else { 0.1 }, lift * (j + 1) as f32 + if j + 1 == k { 0.9 } else { 0.12 });
                let dx = if j % 2 == 0 { 0. } else { 0.1 };
                let c = HOLZ * w.los.zw(0.72, 0.95);
                w.brett(f(u.max(0.) - 1.2).max(0.01), c, V(x + dx, u, z), V(x + dx, o, z), 0.12);
                if w.nah && j > 0 {
                    for h in [-0.03, 0.04] {
                        w.rund(f(u - 1.2).max(0.012), Balken, STROH, V(x + 0.05, u + 0.12 + h, z - 0.03), V(x + 0.05, u + 0.15 + h, z - 0.03), 0.12);
                    }
                }
            }
        }
    }
    for j in 1..=k {
        let y = lift * j as f32 - 0.1;
        let t = f(y - 2.).max(0.015);
        for i in if w.nah { 0..=n } else { 0..=0 } {
            let x = von + (bis - von) * i as f32 / n as f32;
            w.brett(t, EICHE, V(x, y - 0.12, weg - 0.2), V(x, y - 0.12, weg + tief + 0.2), 0.1);
        }
        let m = if w.nah { 4 } else { 1 };
        for i in 0..m {
            let b = (tief - 0.1) / m as f32;
            let (l, r) = (von - w.los.zw(0.1, 0.35), bis + w.los.zw(0.1, 0.35));
            let c = HOLZ * w.los.zw(0.8, 1.15);
            w.block(t + 0.003, Brett, c, V((l + r) * 0.5, y, weg + 0.05 + b * (i as f32 + 0.5)), V(r - l, 0.055, b - 0.015));
        }
        w.brett(t + 0.004, HOLZ * 0.85, V(von - 0.15, y + 0.95, weg + tief), V(bis + 0.15, y + 0.95, weg + tief), 0.085);
        if w.nah {
            // Braces in turns, and a ladder from lift to lift.
            let s = if j % 2 == 0 { 1. } else { -1. };
            let (a, b) = if s > 0. { (von, bis) } else { (bis, von) };
            w.brett(t + 0.004, HOLZ * 0.75, V(a, y - lift + 0.1, weg + tief + 0.08), V(a + (b - a) * 0.5, y, weg + tief + 0.08), 0.08);
            let x = if s > 0. { bis - 0.6 } else { von + 0.6 };
            let (u, o) = (V(x - 0.35, y - lift + 0.05, weg + 0.45), V(x + 0.35, y + 0.75, weg + 0.45));
            for d in [-0.2, 0.2] {
                w.brett(t + 0.005, HOLZ, u + Z * d, o + Z * d, 0.055);
            }
            for i in 1..8 {
                let p = u + (o - u) * (i as f32 / 8.);
                w.brett(t + 0.006, HOLZ * 0.9, p - Z * 0.2, p + Z * 0.2, 0.04);
            }
        }
    }
}
fn geruest(w: &mut Werk, k: &Kirche, a: Abschnitt) {
    let m = Z * ((TH + TV) * 0.5);
    match a {
        A::Chor => {
            let f = zeit(0.03, 0.4, 0., CT);
            for s in [1f32, -1.] {
                w.lokal(V(s * CS, 0., (LH + CH) * 0.5), Z * -s, |w| ruestung(w, &f, -1.5, 1.5, 4.6, 0.42));
            }
            let g = zeit(0.03, 0.34, 0., AT);
            for i in [-1., 1.] {
                rundum(w, Z * CH, PI + i * 0.98, CS, |w| ruestung(w, &g, -1., 1., 3.6, 0.72));
            }
        }
        A::Langhaus => {
            let f = zeit(0.03, 0.22, 0., ST);
            for s in [1f32, -1.] {
                w.lokal(V(s * SS, 0., (TH + LH) * 0.5), Z * -s, |w| ruestung(w, &f, -4.4, 4.4, 3.4, 0.75));
            }
        }
        A::Turm => {
            let f = zeit(0.02, 0.405, 0., k.stube().1);
            for (i, u) in [X, -Z, -X, Z].into_iter().enumerate() {
                if i != 2 {
                    w.lokal(m + u.kreuz(Y) * T, u, |w| {
                        let l = if i == 0 { T + 0.9 } else { T - 0.9 };
                        w.lokal(
                            X * if i == 1 {
                                0.55
                            } else if i == 3 {
                                -0.55
                            } else {
                                0.
                            },
                            X,
                            |w| ruestung(w, &f, -l, l, k.stube().1 - 1., if i == 0 { 1.3 } else { 0.78 }),
                        );
                    });
                }
            }
        }
        A::Dach => {
            // On the aisle roofs only a walk of boards on brackets.
            for s in [1f32, -1.] {
                w.lokal(V(s * MS, SO + 0.15, (TH + LH) * 0.5), Z * -s, |w| {
                    for i in 0..=5 {
                        let x = -4.2 + 1.68 * i as f32;
                        w.brett(0.02, EICHE, V(x, 0.75, 0.), V(x, 0.75, 1.05), 0.1);
                        w.brett(0.02, EICHE, V(x, 0.1, 0.05), V(x, 0.72, 0.85), 0.09);
                    }
                    for i in 0..if w.nah { 3 } else { 1 } {
                        let c = HOLZ * w.los.zw(0.8, 1.1);
                        w.block(0.03, Brett, c, V(0., 0.83, 0.25 + 0.28 * i as f32), V(9., 0.055, if w.nah { 0.27 } else { 0.8 }));
                    }
                });
            }
        }
        _ => {}
    }
}

// The crane

/// The great wheel two men walk in, in its frame, with the drum the rope runs onto. It turns about x.
pub fn tretrad() -> Bau {
    modell([2.4, 3.8], Los(9), |w, bau| {
        for x in [-0.85, 0.85] {
            for s in [-1., 1.] {
                w.brett(0.3, EICHE, V(x, -0.4, s * 1.35), V(x, RAD.1 + 0.05, s * 0.1), 0.2);
            }
            w.block(0.2, Balken, EICHE, V(x, 0.1, 0.), V(0.22, 0.2, 3.4));
            w.block(0.5, Balken, EICHE, V(x, RAD.1, 0.), V(0.2, 0.34, 0.5));
            w.block(0.4, Balken, EICHE, V(x, 0.95, 0.), V(0.14, 0.16, 1.7));
        }
        for z in [-1.5, 1.5] {
            w.block(0.22, Balken, EICHE, V(0., 0.1, z), V(2., 0.18, 0.2));
        }
        let rad = |w: &mut Werk, m: V| {
            let n = if w.nah { 20 } else { 10 };
            let d = |i: i32, r: f32| {
                let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
                m + V(0., s * r, c * r)
            };
            for i in 0..n {
                let (a, b) = (d(i, RADIUS - 0.09), d(i + 1, RADIUS - 0.09));
                for x in [-0.55, 0.55] {
                    w.balken(1., Balken, HOLZ, a + X * x, b + X * x, 0.17, 0.1);
                    if i % (n / 5) == 0 {
                        w.brett(1., EICHE, m + X * x, a + X * x, 0.1);
                    }
                }
                let c = HOLZ * w.los.zw(0.75, 1.1);
                if w.nah {
                    // Boards to walk on, a lath on every one against slipping.
                    w.kasten(1., Brett, c, (a + b) * 0.5, X * 0.5, (b - a) * 0.48, (b - a).kreuz(X).eins() * -0.02);
                    w.brett(1., EICHE, a - (a - m).eins() * 0.05 - X * 0.48, a - (a - m).eins() * 0.05 + X * 0.48, 0.045);
                } else {
                    w.flaeche(1., Brett, c, &[a - X * 0.5, b - X * 0.5, b + X * 0.5, a + X * 0.5]);
                    w.flaeche(1., Brett, c * 0.7, &[a + X * 0.5, b + X * 0.5, b - X * 0.5, a - X * 0.5]);
                }
            }
            w.rund(1., Balken, EICHE, m - X * 0.98, m + X * 0.98, 0.14);
            for i in 0..if w.nah { 6 } else { 1 } {
                let x = -0.84 + if w.nah { 0.045 * i as f32 } else { 0.1 };
                w.rund(1., Tuch, STROH, m + X * (x + 0.0), m + X * (x + if w.nah { 0.04 } else { 0.25 }), 0.19);
            }
        };
        if w.nah {
            w.dreh(bau, Y * RAD.1, X, |w| rad(w, X * 0.));
        } else {
            rad(w, Y * RAD.1);
        }
        w.block(1., Balken, EICHE, V(0., 0.11, 0.), V(0.2, 0.18, 2.9));
    })
}
/// Where the wheel stands, and where the men in it have their feet.
pub const TRETRAD: [f32; 3] = [RAD.0, 0., RAD.2];
pub const TRITT: f32 = RAD.1 - RADIUS + 0.13;

/// The jib on top of the wall: a mast with a beam that leans out, `lang` metres to the side and `hoch` up.
pub fn ausleger(lang: f32, hoch: f32) -> Bau {
    modell([2. * lang, 1.6], Los(4), |w, _| {
        let spitze = V(0., hoch, lang);
        w.brett(0.5, EICHE, V(0., -0.5, 0.), V(0., hoch * 0.8, 0.), 0.24);
        w.brett(0.6, HOLZ, V(0., 0.15, 0.05), spitze, 0.2);
        w.brett(0.6, EICHE, V(0., hoch * 0.75, 0.), V(0., hoch * 0.86, lang * 0.8), 0.13);
        w.brett(0.7, EICHE, V(0., hoch * 0.75, 0.), V(0., 0.05, -1.25), 0.13);
        for s in [-1., 1.] {
            w.brett(0.55, EICHE, V(s * 0.85, -0.02, 0.), V(0., hoch * 0.45, 0.), 0.13);
        }
        w.block(0.5, Balken, EICHE, V(0., 0., 0.), V(2., 0.18, 0.2));
        w.block(0.5, Balken, EICHE, V(0., 0., -0.5), V(0.2, 0.18, 1.9));
        w.rund(1., Balken, METALL * 2., spitze - X * 0.09, spitze + X * 0.09, 0.2);
        if w.nah {
            for s in [-1., 1.] {
                w.block(0.9, Balken, EICHE, spitze + X * (s * 0.13), V(0.05, 0.42, 0.42));
            }
        }
    })
}
/// One metre of the rope, upwards.
pub fn kranseil() -> Bau {
    modell([0.1, 0.1], Los(1), |w, _| w.brett(1., STROH * 0.9, X * 0., Y, 0.045))
}
/// What hangs on the hook: a basket of stones, a dressed block, a beam, a bell. The origin is where the rope ends.
pub fn kranlast(sorte: u8) -> Bau {
    modell([1.6, 1.6], Los(sorte as u64 + 3), |w, _| {
        let seil = |w: &mut Werk, p: V| w.brett(1., STROH * 0.9, X * 0., p, 0.035);
        match sorte {
            0 => {
                w.kranz(1., Brett, HOLZ * 0.9, Y * -1.35, &[(0.3, 0.), (0.4, 0.42), (0.36, 0.42), (0.3, 0.3), (0., 0.3)], 10);
                for i in 0..if w.nah { 7 } else { 0 } {
                    let d = kreis(i as f32 * 2.4) * (0.06 + 0.03 * i as f32);
                    let c = steinton(w);
                    w.lokal(d + Y * (-0.95 + 0.02 * (i % 3) as f32), kreis(i as f32), |w| w.block(1., Bruchstein, c, X * 0., V(0.24, 0.17, 0.2)));
                }
                for i in 0..3 {
                    seil(w, kreis(TAU * i as f32 / 3.) * 0.37 - Y * 0.94);
                }
            }
            1 => {
                w.block(1., Erde, WERKSTEIN, Y * -1.1, V(0.85, 0.46, 0.5));
                for s in [-1., 1.] {
                    seil(w, V(s * 0.38, -0.86, 0.));
                    w.block(1., Eisen, METALL * 2., V(s * 0.4, -0.9, 0.), V(0.07, 0.16, 0.12));
                }
            }
            2 => {
                w.balken(1., Balken, EICHE * 1.2, V(-1.7, -1.15, 0.), V(1.7, -0.95, 0.), 0.24, 0.24);
                for s in [-1., 1.] {
                    seil(w, V(s * 0.6, -0.93 + s * 0.035, 0.));
                }
            }
            _ => {
                turm::bronze(w, 1., Y * -1.75, 0.66);
                seil(w, Y * -0.25);
            }
        }
        if w.nah {
            w.rund(1., Eisen, METALL * 2., Y * -0.05 - X * 0.03, Y * -0.05 + X * 0.03, 0.09);
        }
    })
}
/// Coloured panes on their long way, standing in a crate full of straw. It rests on the ground like all goods.
pub fn glaskiste() -> Bau {
    modell([0.5, 0.4], Los(21), |w, _| {
        for s in [-1., 1.] {
            for i in 0..2 {
                let c = HOLZ * w.los.zw(0.85, 1.1);
                w.block(1., Brett, c, V(0., 0.065 + 0.11 * i as f32, s * 0.15), V(0.46, 0.09, 0.025));
                w.block(1., Brett, c, V(s * 0.215, 0.065 + 0.11 * i as f32, 0.), V(0.025, 0.09, 0.28));
            }
            for t in [-1., 1.] {
                w.block(1., Balken, EICHE, V(s * 0.215, 0.13, t * 0.15), V(0.05, 0.26, 0.05));
            }
        }
        w.block(1., Brett, HOLZ * 0.8, Y * 0.015, V(0.44, 0.03, 0.3));
        w.block(1., Stroh, STROH, Y * 0.13, V(0.4, 0.13, 0.26));
        let glas = [V(0.1, 0.34, 0.62), V(0.62, 0.1, 0.07), V(0.78, 0.5, 0.06), V(0.1, 0.42, 0.24)];
        for i in 0..3 {
            w.lokal(V(0.02 * i as f32 - 0.02, 0.2, 0.08 * (i as f32 - 1.)), kreis(FRAC_PI_2 + 0.04 * i as f32 - 0.04), |w| {
                w.block(1., Eisen, METALL, Y * 0.1, V(0.34, 0.3, 0.014));
                for k in 0..12 {
                    let (x, y) = ((k % 3) as f32 - 1., (k / 3) as f32 - 1.5);
                    // Pale panes, and a coloured one here and there.
                    let c = if (k * 5 + i * 3) % 4 == 0 { glas[(k + i) % 4] * 1.3 } else { V(0.52, 0.66, 0.6) * w.los.zw(0.8, 1.1) };
                    w.block(1., Putz, c, V(x * 0.107, 0.1 + y * 0.071, 0.), V(0.094, 0.058, 0.024));
                }
            });
        }
        for i in 0..if w.nah { 9 } else { 0 } {
            let a = V(w.los.zw(-0.18, 0.18), 0.2, w.los.zw(-0.12, 0.12));
            w.brett(1., STROH * 1.1, a, a + kreis(i as f32 * 2.1) * 0.1 + Y * 0.02, 0.012);
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn alle() -> impl Iterator<Item = Kirche> {
        (0..=6).flat_map(|stufe| [(false, false, 1), (true, true, 2), (false, true, 0), (true, false, 1)].map(|(krumm, hoch, gesicht)| Kirche { stufe, krumm, hoch, gesicht }))
    }
    fn zahl(n: &[Netz]) -> usize {
        n.iter().map(|n| n.index.len() / 3).sum()
    }
    #[test]
    fn jeder_abschnitt_ist_ganz() {
        for k in alle() {
            let b = kirche(k);
            println!("{k:?}: {} nah, {} fern, {:.1} m", zahl(&b.nah), zahl(&b.fern), b.hoehe);
            assert!(zahl(&b.nah) <= 120000 && 5 * zahl(&b.fern) <= zahl(&b.nah), "{k:?}");
            for lod in [&b.nah, &b.fern] {
                let mut ende = 0f32;
                for n in lod {
                    let v = |i: u32| V(n.ort[i as usize][0], n.ort[i as usize][1], n.ort[i as usize][2]);
                    for &[x, y, z] in &n.ort {
                        assert!(x.abs() <= MASS[0] / 2. + 1. && z.abs() <= MASS[1] / 2. + 2.1 && y > -2.02, "{k:?} {:?} {x} {y} {z}", n.stoff);
                    }
                    assert!(n.normale.iter().flatten().chain(n.uv.iter().flatten()).all(|x| x.is_finite()), "{k:?} {:?}", n.stoff);
                    for d in n.index.as_chunks::<3>().0 {
                        let [a, b, c] = d.map(v);
                        let normal = (b - a).kreuz(c - a).eins();
                        let f = n.folge[d[0] as usize];
                        assert!(f > 0. && f <= 1.);
                        ende = ende.max(f);
                        for i in d {
                            let [x, y, z] = n.normale[*i as usize];
                            assert!(normal.punkt(V(x, y, z)) > 0.55, "{k:?} {:?} {a:?} {b:?} {c:?}", n.stoff);
                            assert_eq!(f, n.folge[*i as usize]);
                        }
                    }
                }
                assert_eq!(ende, 1.);
            }
            for achse in [X, -X, Y, -Y, Z, -Z] {
                let rand = |lod: &[Netz]| lod.iter().flat_map(|n| &n.ort).map(|p| V(p[0], p[1], p[2]).punkt(achse)).fold(f32::MIN, f32::max);
                let ab = (rand(&b.nah) - rand(&b.fern)).abs();
                assert!(ab < 0.45, "{k:?} {achse:?} {ab}");
            }
        }
    }
    /// What stood stays where it is when the next part begins, and higher the church only ever gets.
    #[test]
    fn fertiges_bleibt_stehen() {
        for (krumm, hoch) in [(false, false), (true, true)] {
            for stufe in 1..6 {
                let (a, b) = (Kirche { stufe, krumm, hoch, gesicht: 1 }, Kirche { stufe: stufe + 1, krumm, hoch, gesicht: 1 });
                let fertig = |k: Kirche| {
                    kirche(k)
                        .fern
                        .iter()
                        .flat_map(|n| n.ort.iter().zip(&n.folge).filter(|p| *p.1 < 0.001).map(|p| p.0.map(|x| (x * 100.) as i32)).collect::<Vec<_>>())
                        .collect::<std::collections::HashSet<_>>()
                };
                let (x, y) = (fertig(a), fertig(b));
                assert!(x.is_subset(&y) && y.len() > x.len(), "{a:?}");
            }
        }
    }
    #[test]
    fn die_burg_bleibt_hoeher() {
        let burg = burg_stufe(4, 0).hoehe;
        let mut hoch = [0.; 2];
        for (i, h) in [false, true].into_iter().enumerate() {
            hoch[i] = kirche(Kirche { stufe: 6, hoch: h, ..Default::default() }).hoehe;
            assert!(hoch[i] > 0.8 * burg && hoch[i] < burg + 0.4, "{} gegen {burg}", hoch[i]);
        }
        assert!(hoch[1] > hoch[0] + 1.7);
    }
    #[test]
    fn schnee_nur_auf_fertigen_daechern() {
        for stufe in 2..=6 {
            assert!(schnee::saum(&kirche(Kirche { stufe, ..Default::default() }).fern).is_some());
        }
    }
    #[test]
    fn geruest_und_kran() {
        for k in alle() {
            assert_eq!(kirche_geruest(k).is_some(), k.stufe > 1);
            for f in [0., 0.5, 1.] {
                if let Some((fuss, spitze, unten)) = k.ausleger(f) {
                    assert!(spitze[1] > fuss[1] + 1.5 && unten[1] == 0.);
                    assert!(unten[0].abs() < MASS[0] / 2. && unten[2].abs() < MASS[1] / 2.);
                }
            }
        }
        assert_eq!(tretrad().dreht.len(), 1);
        for i in 0..4 {
            assert!(zahl(&kranlast(i).nah) > 20);
        }
        ausleger(2., 2.);
    }
}
