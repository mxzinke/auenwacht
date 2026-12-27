//! The guest house: a big roof, a stone ground floor and before the upper one an open gallery with a stair to the
//! street. Every chamber has its own door out there, so that one sees who sleeps in which.
use super::*;
use fachwerk::Wand;
use std::f32::consts::PI;
use turm::WERKSTEIN;

pub const MASS: [f32; 2] = [11., 9.];
/// Middle of the four chamber doors along the front, from the stair onwards.
pub const KAMMERN: [f32; 4] = [0.425, -1.225, -2.875, -4.525];
/// Height of the boards of the gallery, and the line one walks on.
pub const HOCH: f32 = 2.9;
pub const MITTE: f32 = 3.72;
/// The front wall. Before it is the gallery, below that a place to sit.
pub const WAND: f32 = 3.;
/// The stair runs along the front, from here at the bottom to there at the top.
pub const TREPPE: [f32; 2] = [4.7, 1.3];
/// Paving under the gallery.
const PFLASTER: f32 = 0.04;
const VORN: f32 = 4.3;
const FELD: f32 = 1.65;
const LINKS: f32 = -5.35;
const TRAUFE: f32 = 5.52;
const STUFEN: i32 = 13;

/// Every guest finds his door again by its colour.
const FARBEN: [V; 4] = [V(0.62, 0.075, 0.035), V(0.05, 0.27, 0.42), V(1.15, 0.62, 0.09), V(0.09, 0.3, 0.12)];

pub fn gasthof(w: &mut Werk, bau: &mut Bau) {
    let [b, t] = bau.mass;
    let mitte = (WAND - t / 2.) / 2.;
    let tiefe = WAND + t / 2.;
    let boden = HOCH - 0.02;
    let k = 0.98;
    // Ground floor of rubble, a paved strip before it.
    w.block(0.09, Bruchstein, STEIN * 0.92, V(0., -0.2, mitte), V(b - 0.05, 1.2, tiefe - 0.05));
    w.block(0.12, Erde, WERKSTEIN * 0.74, V(0., PFLASTER - 0.4, (WAND + t / 2.) / 2.), V(b, 0.8, t / 2. - WAND));
    let h = boden - 0.12;
    for j in 0..3 {
        let d = (h - 0.4) / 3.;
        w.block(0.156 + j as f32 * 0.008, Bruchstein, STEIN, V(0., 0.4 + d * (j as f32 + 0.5), mitte), V(b - 0.1, d, tiefe - 0.1));
    }
    w.lokal(Z * mitte, X, |w| haus::ecksteine(w, b - 0.06, tiefe - 0.06, h));
    let stein = STEIN * 1.42;
    let tuer = KAMMERN[1];
    w.lokal(Z * (WAND - 0.05), X, |w| {
        let p = V(tuer, PFLASTER + 0.05, 0.);
        fachwerk::bogenrahmen(w, 0.33, Bruchstein, stein, p - Y * 0.08, 0.68, 1.5, 0.24, 0.1);
        fachwerk::rundtuer(w, p, 1.32, 2.1);
        for x in [-3.7, 0.55] {
            fachwerk::rundfenster(w, V(x, 1.12, 0.), 0.42, 0.56, stein, true);
        }
    });
    for (u, d, orte) in [(-X, tiefe, &[-3.6, -0.4, 2.8][..]), (-Z, b, &[-2.2, 1.2]), (Z, b, &[-1.2, 2.2])] {
        w.lokal(Z * mitte + u.kreuz(Y) * (d / 2. - 0.05), u, |w| {
            for &x in orte {
                fachwerk::rundfenster(w, V(x, 1.2, 0.), 0.34, 0.5, stein, true);
            }
        });
    }
    w.block(0.182, Balken, EICHE, V(0., boden - 0.09, mitte), V(b, 0.18, tiefe));
    // The upper floor: chambers to the gallery, the rest as with other houses.
    let kalk = haus::CREME;
    for (i, u) in [-Z, -X, Z].into_iter().enumerate() {
        let (l, d) = if i == 1 { (b, tiefe) } else { (tiefe, b) };
        let wand = Wand::neu(l, i + 1, true).laden(haus::ROST).stock(boden, TRAUFE).bretter(0.09, false).turm(if i == 0 { -1. } else { 0. });
        w.lokal(Z * mitte + u.kreuz(Y) * (d / 2. - 0.14), u, |w| wand.stelle(w, i != 1, k, Putz, kalk, false));
    }
    let ecke = LINKS + 4. * FELD;
    // It keeps clear of its own ends for a corner post: here it goes on into that of the last chamber.
    let rechts = b / 2. - ecke + 0.14;
    let wand = Wand::neu(rechts, 1, true).laden(haus::ROST).stock(boden, TRAUFE).turm(1.);
    w.lokal(V((b - rechts) / 2., 0., WAND - 0.14), X, |w| wand.stelle(w, false, k, Putz, kalk, true));
    w.lokal(Z * (WAND - 0.14), X, |w| kammern(w, kalk));
    for x in KAMMERN {
        bau.platz("kammer", V(x, HOCH, WAND), 0.);
    }
    let first = b + 0.18;
    let form = dach::Dach::neu(tiefe, first, TRAUFE, k).weit(0.72, 0.4).mit(2);
    let ton = V(ROT.0 * 1.18, ROT.1 * 1.75, ROT.2 * 1.3);
    let turm = ecke::Durchlass { m: V(b / 2. - 0.08, 0., WAND - 0.08), r: 0.92, n: 8 };
    ecke::mit_durchlass(w, Some(turm), |w| w.lokal(Z * mitte, -Z, |w| form.decke(w, Ziegel, ton)));
    dachdecker::plane(w, bau, -Z, first, &form);
    w.lokal(V(0., TRAUFE - fachwerk::TRAUFE, mitte), -Z, |w| {
        haus::giebel(w, tiefe, k, -1., Ziegel, ton, haus::Giebel { halb: 1.1, hoch: 0.95, aussen: 0.37, laengs: KAMMERN[1] - FELD / 2., fenster: 0.42 });
    });
    let decke = ecke::Decke { form: &form, achse: -Z, um: Z * mitte };
    ecke::erker(w, turm, decke, boden + 0.5, TRAUFE - 0.1, 2.8, dach::dachton(Ziegel, ton));
    laube(w);
    treppe(w);
    for (x, y, z, b) in [(-2.4, 0.85, -0.9, 0.84), (2.6, 0.7, 0.8, 0.7)] {
        dorf::kamin(w, bau, V(x, TRAUFE + tiefe * k * 0.5 + y, mitte + z), b);
        w.lokal(Z * mitte, -Z, |w| form.kragen(w, V(-z, 0., x), b, Ziegel));
    }
    dorf::lampe(w, bau, V(tuer + 1.02, 2.12, WAND + 0.23));
    bau.tuer = [tuer, t / 2. + 0.6];
}
/// Four doors side by side, each with a little window.
fn kammern(w: &mut Werk, putz: V) {
    let (unten, oben) = (HOCH, TRAUFE - 0.18);
    let rechts = LINKS + 4. * FELD;
    fachwerk::holz(w, 0.19, LINKS - 0.1, rechts + 0.09, HOCH - 0.02, HOCH + 0.1, false);
    fachwerk::holz(w, 0.37, LINKS - 0.1, rechts + 0.09, oben, TRAUFE, false);
    fachwerk::holz(w, 0.32, rechts - 0.09, rechts + 0.12, unten, oben, true);
    for i in 0..4 {
        let l = LINKS + i as f32 * FELD;
        let (a, e) = (l + 0.09, l + FELD - 0.09);
        fachwerk::holz(w, 0.25 + 0.02 * i as f32, l - 0.09, a, unten, oben, true);
        let sturz = unten + 2.02;
        fachwerk::holz(w, 0.4, a, e, sturz, sturz + 0.13, false);
        fachwerk::gefach(w, 0.6, Putz, putz, a, e, sturz + 0.13, oben);
        // The door hangs in the middle of its bay, the window beside it.
        let m = l + FELD / 2.;
        let halb = HALB;
        for s in [-1., 1.] {
            fachwerk::holz(w, 0.33, m + s * (halb + 0.05) - 0.05, m + s * (halb + 0.05) + 0.05, unten + 0.1, sturz, true);
        }
        let c = FARBEN[3 - i];
        w.lokal(V(m, unten + 0.04, 0.05), X, |w| {
            blatt(w, c);
        });
        for (von, bis) in [(a, m - halb - 0.1), (m + halb + 0.1, e)] {
            fachwerk::gefach(w, 0.62, Putz, putz, von, bis, unten + 0.1, sturz);
        }
    }
}
/// Half as wide as a chamber door, and how high it is.
const HALB: f32 = 0.42;
const BLATT: f32 = 1.96;
/// The leaf of a chamber door, the middle of its sill at the origin.
fn blatt(w: &mut Werk, c: V) {
    let halb = HALB;
    w.tafel(0.93, Brett, c * 0.4, V(0., 0.98, 0.), Y * 0.98, -X * halb);
    let n = if w.nah { 5 } else { 1 };
    for j in 0..n {
        let d = 2. * (halb - 0.03) / n as f32;
        let x = (j as f32 + 0.5) * d - halb + 0.03;
        let c = c * w.los.zw(0.86, 1.12);
        w.tafel(0.94, Brett, c, V(x, 0.97, 0.03), Y * 0.95, -X * (d * 0.5 - 0.006));
    }
    if w.nah {
        for y in [0.35, 1.6] {
            w.block(0.955, Eisen, METALL, V(-0.12, y, 0.045), V(0.5, 0.05, 0.025));
        }
        herz(w, 0.956, Erde, V(0.05, 0.035, 0.02), 0.036);
        w.rund(0.957, Eisen, KUPFER, V(0.28, 0.98, 0.03), V(0.28, 0.98, 0.09), 0.04);
    }
}
/// The heart sawn out of the leaf, `z` before it.
fn herz(w: &mut Werk, wann: f32, stoff: Stoff, c: V, z: f32) {
    let mut rand: Vec<V> = (0..18)
        .map(|j| {
            let t = PI * j as f32 / 9.;
            let (s, k) = (t.sin(), t.cos());
            V(0.0085 * 16. * s * s * s, 1.33 + 0.0085 * (13. * k - 5. * (2. * t).cos() - 2. * (3. * t).cos() - (4. * t).cos()), z)
        })
        .rev()
        .collect();
    // From the notch every other corner can be seen.
    rand.rotate_right(1);
    w.flaeche(wann, stoff, c, &rand);
}
/// A candle behind it: somebody is in.
pub fn herzlicht() -> Vec<Netz> {
    let mut w = lose();
    herz(&mut w, 1., Glas, V(1., 0.8, 0.5), 0.041);
    w.netze
}
pub(super) fn lose() -> Werk {
    Werk { netze: vec![], nah: true, los: Los(17), ursprung: X * 0., achse: X, blaetter: vec![], loecher: vec![], steht: vec![] }
}
/// The dark behind the open door of chamber `k`, its middle at the sill, and the leaf with its hinges at the origin.
pub fn kammerfluegel(k: usize) -> [Vec<Netz>; 2] {
    let (mut loch, mut fluegel) = (lose(), lose());
    fachwerk::flur(&mut loch, &[X * -HALB, X * HALB, V(HALB, BLATT, 0.), V(-HALB, BLATT, 0.)]);
    fluegel.lokal(V(HALB, 0., 0.035), X, |w| blatt(w, FARBEN[k]));
    [loch.netze, fluegel.netze]
}
/// Where that door hangs: the middle of its sill.
pub fn kammertuer(k: usize) -> [f32; 3] {
    [KAMMERN[k], HOCH + 0.04, WAND - 0.09]
}
/// A pair of boots, put out for the night. One of them has fallen over, one of them always does.
pub fn stiefel() -> Vec<Netz> {
    let mut w = lose();
    let leder = V(0.2, 0.085, 0.035);
    for (i, x) in [-0.1f32, 0.1].into_iter().enumerate() {
        w.lokal(V(x, 0., 0.), V(1., 0., 0.12 * x.signum()).eins(), |w| {
            let r = if i == 0 { 0. } else { 1. };
            let dreh = |p: V| if r == 0. { p } else { V(p.1 + 0.02, 0.055 - p.0, p.2) };
            let ring = |y: f32, r: f32| (0..=8).map(|j| dreh(kreis(PI * j as f32 / 4.) * r + Y * y)).collect::<Vec<_>>();
            w.zug_offen(1., Brett, leder, &[ring(0.02, 0.055), ring(0.12, 0.06), ring(0.3, 0.072)]);
            w.zug_offen(1., Brett, leder * 1.9, &[ring(0.26, 0.078), ring(0.31, 0.08)]);
            let fuss = [V(-0.05, 0., -0.06), V(0.05, 0., -0.06), V(0.05, 0.09, -0.06), V(-0.05, 0.09, -0.06)];
            let spitze = [V(-0.045, 0., 0.17), V(0.045, 0., 0.17), V(0.03, 0.05, 0.17), V(-0.03, 0.05, 0.17)];
            w.zug(1., Brett, leder * 1.2, &[fuss.map(dreh), spitze.map(dreh)], false);
        });
    }
    w.netze
}
/// Middle of a bay of the gallery, from the left.
fn feld(i: i32) -> f32 {
    LINKS + (i as f32 + 0.5) * FELD
}
/// Posts, boards and rail of the gallery.
fn laube(w: &mut Werk) {
    let rechts = LINKS + 4. * FELD;
    let (lang, m) = (rechts - LINKS, (rechts + LINKS) / 2.);
    let ton = HOLZ * 0.8;
    for i in 0..5 {
        let x = LINKS + i as f32 * FELD;
        w.block(0.22, Balken, EICHE * 1.1, V(x, (HOCH - 0.2 + PFLASTER) / 2., VORN), V(0.2, HOCH - 0.2 - PFLASTER, 0.2));
        w.block(0.3, Balken, EICHE, V(x, HOCH - 0.16, (WAND + VORN) / 2.), V(0.16, 0.18, VORN - WAND + 0.3));
        if w.nah {
            w.block(0.21, Erde, WERKSTEIN, V(x, PFLASTER + 0.11, VORN), V(0.34, 0.22, 0.34));
            // Arched braces to both sides.
            for s in [-1., 1.] {
                if (i == 0 && s < 0.) || (i == 4 && s > 0.) {
                    continue;
                }
                let ringe: Vec<[V; 4]> = (0..=7)
                    .map(|j| {
                        let (sn, cs) = (j as f32 / 7. * PI / 2.).sin_cos();
                        let aus = V(-s * cs, sn, 0.);
                        let m = V(x + s * 0.82, HOCH - 0.98, VORN);
                        [(0.685, -0.055), (0.795, -0.055), (0.795, 0.055), (0.685, 0.055)].map(|(r, z)| m + aus * r + Z * z)
                    })
                    .collect();
                w.zug(0.32, Balken, ton, &ringe, false);
            }
        }
        // The rail posts, and a knob on each.
        w.pfahl(0.9, V(x, HOCH, VORN), 1.02, 0.12);
        if w.nah {
            w.kranz(0.925, Balken, ton, V(x, HOCH + 1.02, VORN), &[(0.04, 0.), (0.09, 0.05), (0.09, 0.1), (0., 0.2)], 8);
        }
    }
    w.block(0.31, Balken, EICHE * 1.2, V(m, HOCH - 0.13, VORN), V(lang + 0.24, 0.2, 0.18));
    let n = if w.nah { 26 } else { 1 };
    for i in 0..n {
        let d = lang / n as f32;
        let c = HOLZ * w.los.zw(0.66, 0.92);
        w.block(0.45, Brett, c, V(LINKS + d * (i as f32 + 0.5), HOCH - 0.02, (WAND + VORN + 0.12) / 2.), V(d - 0.012, 0.045, VORN - WAND + 0.12));
    }
    w.lokal(V(m, HOCH, VORN), X, |w| gelaender(w, lang));
    w.lokal(V(LINKS, HOCH, (WAND + VORN) / 2.), -Z, |w| gelaender(w, VORN - WAND - 0.1));
    fachwerk::blumenkasten(w, V(feld(2), HOCH + 0.72, VORN + 0.2), 1.2);
    // Somewhere to sit below, and what the innkeeper pours.
    let p = V(feld(0) + 0.1, PFLASTER, MITTE + 0.05);
    dorf::tisch(w, p, 1.9);
    weberei::krug(w, p + V(0.1, 0.935, -0.12));
    for (x, z) in [(-0.32, 0.12), (0.46, 0.05), (-0.58, -0.2)] {
        becher(w, p + V(x, 0.935, z));
    }
    dorf::bank(w, p - Z * 0.5, 1.9);
    for (x, z) in [(2.35, 3.35), (1.75, 3.3)] {
        fass(w, V(x, PFLASTER, z));
    }
    // Where the stair comes up a tall post carries the sign.
    w.pfahl(0.9, V(rechts, HOCH, VORN), 2.3, 0.13);
}
/// A turned cup.
fn becher(w: &mut Werk, p: V) {
    let n = if w.nah { 10 } else { 4 };
    w.kranz(0.989, Brett, HOLZ * 1.1, p, &[(0.03, 0.), (0.036, 0.05), (0.043, 0.1), (0.037, 0.1), (0.028, 0.03), (0., 0.03)], n);
}
fn fass(w: &mut Werk, p: V) {
    let n = if w.nah { 12 } else { 6 };
    w.kranz(0.95, Brett, HOLZ * 0.72, p, &[(0.24, 0.), (0.3, 0.2), (0.31, 0.4), (0.3, 0.6), (0.24, 0.8), (0.23, 0.77), (0., 0.77)], n);
    if w.nah {
        for y in [0.13, 0.62] {
            w.kranz(0.96, Eisen, METALL * 1.6, p, &[(0.27, y), (0.305, y + 0.01), (0.31, y + 0.06), (0.27, y + 0.07)], n);
        }
    }
}
/// Handrail and sawn boards around the origin, seen from both sides.
fn gelaender(w: &mut Werk, l: f32) {
    let ton = HOLZ * 0.85;
    w.balken(0.93, Balken, ton, V(-l / 2., 0.93, 0.), V(l / 2., 0.93, 0.), 0.08, 0.13);
    w.balken(0.93, Balken, ton, V(-l / 2., 0.13, 0.), V(l / 2., 0.13, 0.), 0.07, 0.08);
    let n = if w.nah { (l / 0.2).round() as i32 } else { 1 };
    let d = l / n as f32;
    for i in 0..n {
        let m = V(d * (i as f32 + 0.5) - l / 2., 0.53, 0.);
        let c = fachwerk::GIEBEL * w.los.zw(0.6, 0.82);
        for s in [-1., 1.] {
            if !w.nah {
                w.tafel(0.935, Brett, c, m + Z * (0.01 * s), X * (s * d / 2.), Y * 0.35);
                continue;
            }
            // A slim waist, like a row of skittles.
            let q = |x: f32, y: f32| m + V(x * s * d, y, 0.012 * s);
            for (u, a, o, e) in [(-0.35, 0.44, -0.1, 0.44), (-0.1, 0.44, 0.08, 0.24), (0.08, 0.24, 0.2, 0.42), (0.2, 0.42, 0.35, 0.34)] {
                w.flaeche(0.936, Brett, c, &[q(-a, u), q(a, u), q(e, o), q(-e, o)]);
            }
        }
    }
}
/// The bedding, in the order in which it is put out to air: where on the rail, how wide, and its stripes. The innkeeper
/// hangs one over it at each place where she sweeps, see `regeln::gasthaus`.
const BETTEN: [(i32, f32, f32, [V; 2]); 3] =
    [(3, -0.2, 0.86, [V(1.9, 1.02, 0.16), V(0.62, 0.075, 0.035)]), (1, 0., 1.2, [V(0.13, 0.36, 0.72), haus::CREME]), (0, -0.12, 1.05, [V(1.05, 0.1, 0.05), haus::CREME])];
/// How many there are.
pub const DECKEN: usize = BETTEN.len();
/// Where quilt `k` lies on the rail, and the quilt itself with that place at its origin.
pub fn bettzeug(k: usize) -> ([f32; 3], Vec<Netz>) {
    let (i, daneben, b, farben) = BETTEN[k];
    let mut w = lose();
    decke(&mut w, b, k as f32, farben);
    ([feld(i) + daneben, HOCH + 0.97, VORN], w.netze)
}
/// A quilt over the rail, thick and striped. In front it lifts a little in the wind, behind it the rail holds it.
fn decke(w: &mut Werk, b: f32, nr: f32, farben: [V; 2]) {
    // From the hem in front over the rail and down behind.
    const ZUG: [(f32, f32); 9] = [(0.13, -0.78), (0.15, -0.5), (0.14, -0.3), (0.12, -0.12), (0.11, 0.02), (0.05, 0.07), (-0.05, 0.07), (-0.11, 0.02), (-0.13, -0.42)];
    const STREIFEN: usize = 7;
    let d = b / STREIFEN as f32;
    let ecke = |i: usize, j: usize| {
        let (z, y) = ZUG[j];
        let welle = 0.022 * (i as f32 * 2.4 + nr * 1.9).sin();
        V(i as f32 * d - b / 2., y + welle * 0.84, z + welle * if j == 0 { 1.4 } else { 0.7 })
    };
    for i in 0..STREIFEN {
        let c = farben[i % 2];
        let mut bahn = |w: &mut Werk, von: usize, bis: usize| {
            for j in von..bis {
                w.flaeche(1., Tuch, c, &[ecke(i, j), ecke(i + 1, j), ecke(i + 1, j + 1), ecke(i, j + 1)]);
            }
        };
        let vorher = w.netze.iter().map(|n| n.uv.len()).sum::<usize>();
        w.lose_vorn(0.02, |w| {
            bahn(w, 0, 4);
            // Its underside, where it stands off the rail.
            for j in 0..4 {
                let innen = |i: usize, j: usize| ecke(i, j) - Z * 0.02;
                w.flaeche(1., Tuch, c * 0.5, &[innen(i, j), innen(i, j + 1), innen(i + 1, j + 1), innen(i + 1, j)]);
            }
        });
        // Down is heavier than an awning.
        w.netze.iter_mut().for_each(|n| n.uv.iter_mut().skip(vorher).for_each(|u| u[1] *= 0.4));
        bahn(w, 4, 8);
    }
}
fn treppe(w: &mut Werk) {
    let [von, bis] = TREPPE;
    let (s, h) = ((bis - von) / STUFEN as f32, (HOCH - PFLASTER) / STUFEN as f32);
    let p = |j: f32, z: f32| V(von + s * j, PFLASTER + h * j, z);
    let (innen, aussen) = (WAND + 0.2, VORN);
    let ton = HOLZ * 0.8;
    for z in [innen, aussen] {
        w.balken(0.33, Balken, EICHE * 1.15, p(-0.3, z) + Y * 0.02, p(STUFEN as f32, z) - Y * 0.1, 0.27, 0.09);
    }
    for j in 0..STUFEN {
        if w.nah || j % 4 == 0 {
            let m = p(j as f32 + 0.5, (innen + aussen) / 2.) + Y * (h * 0.5 - 0.025);
            let c = HOLZ * w.los.zw(0.7, 0.95);
            w.block(0.46 + 0.005 * j as f32, Brett, c, m, V(s.abs() + 0.05, 0.05, aussen - innen - 0.06));
        }
    }
    if !w.nah {
        w.tafel(0.5, Brett, HOLZ * 0.8, p(STUFEN as f32 / 2., (innen + aussen) / 2.) - Y * 0.03, (p(STUFEN as f32, 0.) - p(0., 0.)) * -0.5, Z * (-(aussen - innen) / 2.));
    }
    let mut j = 0.5;
    while j < STUFEN as f32 - 1. {
        w.pfahl(0.9, p(j, aussen), if j < 1. { 1.12 } else { 0.98 }, if j < 1. { 0.15 } else { 0.09 });
        j += if w.nah { 3. } else { 6. };
    }
    w.balken(0.93, Balken, ton, p(0.5, aussen) + Y * 0.94, p(STUFEN as f32, aussen) + Y * 0.94, 0.08, 0.12);
    w.balken(0.93, Balken, ton, p(0.5, aussen) + Y * 0.5, p(STUFEN as f32, aussen) + Y * 0.5, 0.07, 0.06);
    if w.nah {
        let k = p(0.5, aussen) + Y * 1.12;
        w.kranz(0.93, Balken, ton, k, &[(0.05, 0.), (0.12, 0.07), (0.12, 0.14), (0., 0.26)], 8);
    }
}
