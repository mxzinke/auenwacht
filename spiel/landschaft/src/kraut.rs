use crate::{
    Belag, Flaeche,
    boden::{Boden, wild},
    form::{brocken, bruchholz, busch, feld, karte, krone, radial},
    netz::Netz,
    stoff,
    wald::{ort, pflanzung},
};
use godot::{
    classes::{ArrayMesh, MultiMesh, Texture2D},
    prelude::*,
};
use regeln::{Land, Welt, Zufall, land::rauschen};
use std::f32::consts::TAU;

struct Gruppe {
    kacheln: u64,
    mitte: Vector3,
    anzeigen: Gd<MultiMesh>,
    daten: PackedFloat32Array,
    seerosen: bool,
}
/// What grows on and around one plot.
struct Beet {
    flaeche: Flaeche,
    knoten: Gd<Node3D>,
    gruppen: Vec<Gruppe>,
}
pub struct Kraut {
    frost: bool,
    gruppen: Vec<Gruppe>,
    beete: Vec<Beet>,
    /// Plots that still wait to be planted, a few in every picture.
    offen: Vec<Flaeche>,
    feld: Gd<Node3D>,
    buendel: Vec<Gd<ArrayMesh>>,
}

const BUSCH: usize = 0;
const STEIN: usize = 1;
const HALM: usize = 2;
const WEISS: usize = 3;
const FARN: usize = 4;
const KORN: usize = 5;
const SCHILF: usize = 6;
const SEEROSE: usize = 7;
const KOHL: usize = 8;
const GELB: usize = 9;
const JUNGKORN: usize = 10;
const HOLZ: usize = 11;
const GRAS: usize = 12;
const RISPEN: usize = 13;
const MOHN: usize = 14;
const FELS: usize = 15;
const BLOCK: usize = 16;
const BOHNE: usize = 17;
const FLOR: usize = 18;
/// From afar a head of cabbage is a rosette of eight triangles.
const KOHLFERN: usize = 19;
const ARTEN: usize = 20;
/// Where the heads change into rosettes and the corn into every third, broader sheaf.
const FERN: [f32; 2] = [60., 114.];
/// Farther than the eye ever is.
const WEIT: f32 = 300.;

fn form(art: usize) -> Netz {
    let mut n = Netz::default();
    let (x, y, z) = (Vector3::RIGHT, Vector3::UP, Vector3::BACK);
    let hell = Color::from_rgba(1., 1., 1., 1.);
    let mut w = Zufall(0x51f3 + art as u64);
    // Cards crossing at the root, leaning outwards.
    let mut kreuz = |n: &mut Netz, art: usize, zahl: usize, breit: f32, hoch: f32, ton: Color| {
        for i in 0..zahl {
            let a = i as f32 * std::f32::consts::PI / zahl as f32 + 0.3;
            let d = radial(a);
            let quer = d.cross(y);
            let auf = y + d * 0.12 * if i % 2 == 0 { 1. } else { -1. };
            karte(n, art, auf * hoch * 0.49 + d * w.zwischen(-0.06, 0.06), quer * breit, auf * hoch, y, ton);
        }
    };
    match art {
        BUSCH => {
            let ballen = [(-0.42, 0.34, 0.12, 0.50), (0.05, 0.50, -0.06, 0.62), (0.52, 0.28, 0.16, 0.44), (0.1, 0.24, 0.5, 0.40)]
                .map(|(x, h, z, r)| (Vector3::new(x, h, z), Vector3::new(r, r * 0.86, r)));
            krone(&mut n, feld::BUSCH, &ballen, 38, 0.60, Color::from_rgba(0.100, 0.160, 0.034, 1.), &mut Zufall(77));
        }
        STEIN => return brocken(311, 1, 9),
        FELS => return brocken(90217, 2, 16),
        BLOCK => return brocken(4471, 2, 13),
        HOLZ => bruchholz(&mut n),
        HALM => {
            // Seven tapered, arching blades with an independent curl.
            for i in 0..7 {
                let d = radial(i as f32 * 2.4 + w.zwischen(-0.4, 0.4));
                let quer = d.cross(y);
                let (h, weit) = (w.zwischen(0.15, 0.33), w.zwischen(0.05, 0.17));
                let start = radial(w.zahl() * 6.28) * w.zwischen(0.02, 0.15) - y * 0.03;
                let knick = start + d * weit * 0.4 + y * h * 0.66;
                let ende = start + d * weit * 1.3 + y * h + quer * w.zwischen(-0.05, 0.05);
                let farbe = Color::from_rgb(w.zwischen(0.90, 1.14), 1., w.zwischen(0.8, 1.1));
                let a = n.punkt(start - quer * 0.024, y, farbe, Vector2::ZERO);
                n.punkt(start + quer * 0.024, y, farbe, Vector2::ZERO);
                n.punkt(knick + quer * 0.021, y, farbe, Vector2::new(0.62, 0.));
                n.punkt(knick - quer * 0.021, y, farbe, Vector2::new(0.62, 0.));
                n.punkt(ende, y, farbe, Vector2::RIGHT);
                n.viereck(a, a + 1, a + 2, a + 3);
                n.dreieck(a + 3, a + 2, a + 4);
            }
        }
        WEISS => kreuz(&mut n, feld::WEISS, 2, 0.74, 0.66, hell),
        GELB => kreuz(&mut n, feld::GELB, 2, 0.70, 0.62, hell),
        MOHN => kreuz(&mut n, feld::MOHN, 2, 0.78, 0.70, hell),
        GRAS => kreuz(&mut n, feld::GRAS, 2, 1.05, 0.84, hell),
        RISPEN => kreuz(&mut n, feld::RISPEN, 2, 1.10, 1.08, hell),
        KORN | JUNGKORN => {
            let ton = if art == KORN { hell } else { Color::from_rgba(1., 1., 1., 0.) };
            kreuz(&mut n, feld::AEHREN, 2, 0.96, 1.02, ton);
            // Heavy ears bow over: seen from above they close the field, where upright stalks are thin lines.
            // They all lean along the furrow, so the rows stay apart.
            for (h, seit) in [(0.34, 0.10), (0.20, -0.09)] {
                let auf = y * 0.52 + z * 0.80 + x * seit;
                karte(&mut n, feld::AEHREN, y * h + auf * 0.40 - z * 0.22 + x * seit, x * 0.58, auf, y, ton);
            }
        }
        SCHILF => kreuz(&mut n, feld::SCHILF, 3, 1.15, 1.45, hell),
        FARN => {
            for i in 0..3 {
                let d = radial(i as f32 * 2.094);
                let auf = (y * 0.72 + d * 0.62) * 0.78;
                karte(&mut n, feld::FARN, auf * 0.46, d.cross(y) * 1.05, auf, y, hell);
            }
        }
        BOHNE => {
            // Runners up a pole, head high. No alpha: planted, not wild.
            let gruen = Color::from_rgba(0.105, 0.185, 0.036, 0.);
            for i in 0..6 {
                let t = i as f32 / 5.;
                let p = y * (0.24 + 1.08 * t) + radial(i as f32 * 2.4) * 0.10 * (1. - 0.6 * t);
                busch(&mut n, feld::BUSCH, p, (y * 0.8 + radial(i as f32 * 2.4)).normalized(), 0.52 - 0.20 * t, w.zwischen(-0.9, 0.9), gruen);
            }
        }
        FLOR => {
            for (i, art) in [feld::WEISS, feld::MOHN, feld::GELB, feld::WEISS].into_iter().enumerate() {
                let p = radial(i as f32 * 1.7) * 0.17 * i as f32;
                let d = radial(i as f32 * 1.1 + 0.4);
                karte(&mut n, art, p + y * 0.26, d * 0.56, y * 0.56 + d.cross(y) * 0.22, y, Color::from_rgba(1., 1., 1., 0.));
            }
        }
        KOHLFERN => {
            let mitte = n.punkt(y * 0.27, y, Color::from_rgb(1.18, 1.2, 1.14), Vector2::new(0.375, 0.375));
            for i in 0..=8 {
                let d = radial(i as f32 * TAU / 8.);
                let k = n.punkt(d * if i % 2 == 0 { 0.36 } else { 0.27 } + y * 0.11, y, Color::from_rgb(0.74, 0.74, 0.74), Vector2::new(0.375 + d.x * 0.07, 0.375 + d.z * 0.07));
                if i > 0 {
                    n.dreieck(mitte, k - 1, k);
                }
            }
        }
        SEEROSE => karte(&mut n, feld::SEEROSE, y * 0.027, x * 1.7, z * -1.7, y, hell),
        _ => {
            // A cabbage: a firm round head in a wreath of open leaves.
            for i in 0..9 {
                let a = i as f32 * 2.4;
                let d = radial(a);
                let quer = d.cross(y);
                let innen = i >= 5;
                let (weit, hoch, breit) = if innen { (0.17, 0.27, 0.27) } else { (0.36, 0.15, 0.36) };
                let mut k = 0;
                for (t, u, h, b) in [(-0.46, 0.10, 0.02, 0.5), (0., 0.72, 0.62, 1.), (0.46, if innen { 0.35 } else { 1.15 }, 1.12, 0.72)] {
                    for s in [-0.5, 0.5] {
                        let p = d * weit * u + y * (hoch * h + 0.02) + quer * s * breit * b;
                        let ton = if innen { 1.18 } else { 0.86 } * (0.74 + 0.4 * (t + 0.46));
                        k = n.punkt(p, (y + d * 0.5 + quer * s).normalized(), Color::from_rgb(ton, ton, ton), Vector2::new(0.375 + s * b * 0.235, 0.375 - t * 0.25));
                    }
                    if t > -0.4 {
                        n.viereck(k - 3, k - 2, k, k - 1);
                    }
                }
            }
            let r = 0.155;
            let mitte = y * 0.165;
            for i in 0..4 {
                for j in 0..=8 {
                    let (w, h) = (j as f32 / 8. * std::f32::consts::TAU, i as f32 / 3. * 1.75);
                    let d = radial(w) * h.sin() + y * h.cos();
                    let ton = 0.95 + 0.42 * d.y;
                    let k = n.punkt(mitte + d * r, d, Color::from_rgb(ton, ton * 1.02, ton * 0.96), Vector2::new(0.375 + d.x * 0.09, 0.40 + d.z * 0.09));
                    if i > 0 && j > 0 {
                        n.viereck(k - 10, k - 9, k, k - 1);
                    }
                }
            }
        }
    }
    n
}

fn pflanze(gruppen: &mut Vec<Gruppe>, eltern: &mut Gd<Node3D>, netz: &Gd<ArrayMesh>, mitte: Vector3, orte: &[Transform3D], von: f32, bis: f32) {
    if orte.is_empty() {
        return;
    }
    let (mut m, mut k) = pflanzung(eltern, netz, mitte, orte.len(), false, bis);
    k.set_visibility_range_begin(von);
    let mut daten = Vec::with_capacity(orte.len() * 12);
    for o in orte {
        for j in 0..3 {
            daten.extend(o.basis.rows[j].to_array());
            daten.push((o.origin - mitte).to_array()[j]);
        }
    }
    let daten = PackedFloat32Array::from(daten.as_slice());
    m.set_buffer(&daten);
    let kacheln = orte.iter().fold(0, |bits, t| bits | crate::boden::Aenderung::kachel([t.origin.x, t.origin.z]));
    gruppen.push(Gruppe { kacheln, mitte, anzeigen: m, daten, seerosen: false });
}

fn halm(ort: Vector3, a: f32, k: f32, h: f32) -> Transform3D {
    Transform3D::new(Basis::from_axis_angle(Vector3::UP, a) * Basis::from_scale(Vector3::new(k, h, k)), ort)
}

impl Kraut {
    pub fn neu(eltern: &mut Gd<Node3D>, welt: &Welt, boden: &mut Boden) -> Self {
        let land = &welt.land;
        let mut m = stoff("kraut", &["blatt"]);
        boden.binde(&mut m);
        let mut fels = stoff("fels", &["gestein"]);
        boden.binde(&mut fels);
        let mut gras = stoff("halm", &[]);
        boden.binde(&mut gras);
        let mut holz = stoff("bruchholz", &["borke"]);
        boden.binde(&mut holz);
        let buendel: Vec<_> = (0..ARTEN)
            .map(|a| {
                form(a).fertig(match a {
                    STEIN | FELS | BLOCK => &fels,
                    HALM => &gras,
                    HOLZ => &holz,
                    _ => &m,
                })
            })
            .collect();
        let feld = Node3D::new_alloc();
        eltern.add_child(&feld);
        let bunt = load::<Texture2D>("res://natur/feld.png").get_image().unwrap();
        // The ground paints its flowers by the same field.
        let sorte = |p: [f32; 2]| {
            let [u, v] = p.map(|v| ((v * 0.011 + 0.2).rem_euclid(1.) * 1023.) as i32);
            let g = bunt.get_pixel(u, v).g;
            if g > 0.57 { GELB } else if g < 0.41 { MOHN } else { WEISS }
        };
        let lager: Vec<_> = welt.land.gebiete.iter().filter_map(|g| g.lager).collect();
        let mut gruppen = vec![];
        let mut z = Zufall(0x82e713fee14177);
        for i in -8..8 {
            for j in -8..8 {
                let x = i as f32 * 16.;
                let v = j as f32 * 16.;
                let mitte = ort(land, [x + 8., v + 8.]);
                let mut orte: [Vec<Transform3D>; ARTEN] = Default::default();
                for _ in 0..1500 {
                    let p = [x + z.zahl() * 16., v + z.zahl() * 16.];
                    // Tussocks stand together, between them the grass is short.
                    let horst = ((rauschen(p[0] / 2.3, p[1] / 2.3, 9107) - 0.5) * 4.).clamp(0., 1.);
                    let pos = ort(land, p);
                    if pos.y > 0.62 && !land.ist_fels(p) && boden.wald(p) < 0.5 && !(land.tal == 2 && (boden.rinne(p) || land.im_bach(p))) {
                        orte[HALM].push(halm(pos, z.zahl() * TAU, z.zwischen(0.95, 1.5) + 0.5 * horst, z.zwischen(0.8, 1.3) + 0.85 * horst));
                    }
                }
                for _ in 0..490 {
                    let p = [x + z.zahl() * 16., v + z.zahl() * 16.];
                    let mut pos = ort(land, p);
                    let y = pos.y;
                    let insel = rauschen(p[0] * 0.28, p[1] * 0.28, 417);
                    let wurf = z.zahl();
                    let wald = boden.wald(p);
                    let [blume, hoch] = wild(land, p);
                    let (art, k) = if y < -0.40 {
                        if y < -1.17 || insel < 0.58 || wurf > 0.16 {
                            continue;
                        }
                        pos.y = 0.;
                        (SEEROSE, z.zwischen(0.45, 0.95))
                    } else if y < 0.30 {
                        // Belts of reed with open shore between them.
                        let guertel = rauschen(p[0] * 0.09, p[1] * 0.09, 418);
                        if guertel > 0.47 && wurf < 0.85 {
                            (SCHILF, z.zwischen(0.70, 1.35))
                        } else if wurf < 0.10 {
                            (STEIN, z.zwischen(0.10, 0.42))
                        } else {
                            continue;
                        }
                    } else if land.ist_fels(p) {
                        if wurf < 0.022 {
                            (if insel > 0.5 { FELS } else { BLOCK }, z.zwischen(1.1, 2.5))
                        } else if wurf < 0.075 {
                            (STEIN, z.zwischen(0.14, 0.62))
                        } else if wurf < 0.12 {
                            (GRAS, z.zwischen(0.45, 0.85))
                        } else if wurf < 0.13 {
                            (BUSCH, z.zwischen(0.5, 0.9))
                        } else {
                            continue;
                        }
                    } else if y < 0.62 {
                        if wurf < 0.05 {
                            (STEIN, z.zwischen(0.10, 0.45))
                        } else if wurf < 0.22 {
                            (GRAS, z.zwischen(0.5, 1.0))
                        } else {
                            continue;
                        }
                    // What has leaves keeps its whole width out of the water.
                    } else if land.tal == 2 && (boden.rinne(p) || land.am_bach(p, 0.6)) {
                        if wurf < 0.30 { (STEIN, z.zwischen(0.10, 0.36)) } else { continue }
                    } else if wald > 0.45 {
                        if wurf < 0.003 && land.steil(p) < 0.19 {
                            (HOLZ, z.zwischen(0.62, 1.31))
                        } else if wurf < 0.085 {
                            (FARN, z.zwischen(0.62, 1.25))
                        } else if wurf < 0.099 {
                            (BUSCH, z.zwischen(0.55, 1.1))
                        } else if wurf < 0.105 {
                            (if insel > 0.5 { FELS } else { STEIN }, z.zwischen(0.35, 0.9))
                        } else {
                            continue;
                        }
                    } else if wald > 0.10 && wurf < 0.055 {
                        // The edge of the wood is a hem of bushes and fern.
                        if wurf < 0.030 { (BUSCH, z.zwischen(0.7, 1.55)) } else { (FARN, z.zwischen(0.6, 1.1)) }
                    } else if wurf < 0.0018 && insel > 0.55 {
                        (if insel > 0.68 { FELS } else { BLOCK }, z.zwischen(0.7, 1.7))
                    } else if wurf < 0.0060 && insel > 0.5 {
                        (BUSCH, z.zwischen(0.7, 1.45))
                    } else if land.tal == 2 && y > 4. && wurf < 0.02 && insel > 0.37 {
                        (STEIN, z.zwischen(0.12, 0.72))
                    } else if wurf < 0.46 * blume {
                        (sorte(p), z.zwischen(0.62, 1.12))
                    } else if wurf < 0.46 * blume + 0.40 * hoch {
                        if insel > 0.78 { (RISPEN, z.zwischen(0.50, 0.85)) } else { (GRAS, z.zwischen(0.60, 1.15)) }
                    } else if wurf > 0.965 - 0.05 * insel {
                        // Daisies and tufts on the green, wherever nobody walks.
                        (if insel > 0.56 { sorte(p) } else { GRAS }, z.zwischen(0.38, 0.72))
                    } else {
                        continue;
                    };
                    if matches!(art, FELS | BLOCK) {
                        // Rubble and tufts gather around the big ones.
                        for i in 0..6 {
                            let q = pos + radial(z.zahl() * TAU) * k * z.zwischen(0.95, 1.7);
                            let q = ort(land, [q.x, q.z]);
                            let r = z.zwischen(0.14, 0.42) * k.min(1.4);
                            if q.y > 0.21 {
                                orte[if i < 3 { STEIN } else { GRAS }].push(halm(q, z.zahl() * TAU, if i < 3 { r } else { 0.4 + r }, if i < 3 { r } else { 0.4 + r }));
                            }
                        }
                    }
                    if art == BUSCH {
                        for _ in 0..2 {
                            let q = pos + radial(z.zahl() * TAU) * k * z.zwischen(0.8, 1.3);
                            let q = ort(land, [q.x, q.z]);
                            let r = k * z.zwischen(0.45, 0.8);
                            orte[BUSCH].push(halm(q, z.zahl() * TAU, r, r));
                            boden.abdunkeln(q, r * 1.05, 0.52);
                        }
                    }
                    match art {
                        BUSCH => boden.abdunkeln(pos, k * 1.15, 0.60),
                        STEIN | FELS | BLOCK => boden.abdunkeln(pos, k * 1.30, 0.62),
                        FARN | SCHILF => boden.abdunkeln(pos, k * 0.45, 0.25),
                        _ => (),
                    }
                    let h = if matches!(art, FELS | BLOCK) { z.zwischen(0.75, 1.35) } else { z.zwischen(0.8, 1.15) };
                    let mut t = halm(pos, z.zahl() * TAU, k, k * h);
                    if art == HOLZ {
                        // A trunk lies on the ground with both ends.
                        let x = t.basis.col_a() / k;
                        let hoch = |s: f32| ort(land, [pos.x + x.x * s * k, pos.z + x.z * s * k]);
                        let (a, b) = (hoch(-1.3), hoch(1.1));
                        let lang = (b - a).normalized();
                        let quer = lang.cross(Vector3::UP).normalized();
                        t.basis = Basis::from_cols(lang * k, quer.cross(lang) * k, quer * k);
                        t.origin.y = a.y + (b.y - a.y) * 0.54;
                        (-1..=1).for_each(|i| boden.abdunkeln(t.origin + lang * k * i as f32 * 0.9, k * 0.5, 0.5));
                    }
                    orte[art].push(t);
                }
                // Out of the middle of the rock rise crags: slabs leaning on each other, all along the same strike.
                for (a, b) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                    let p = [x + 8. * a as f32 + z.zwischen(1.5, 6.5), v + 8. * b as f32 + z.zwischen(1.5, 6.5)];
                    let streich = 0.7 + 1.1 * rauschen(p[0] / 40., p[1] / 40., 5113);
                    let tief = |r: f32| (0..8).all(|k| land.ist_fels([p[0] + r * (k as f32 * 0.785).sin(), p[1] + r * (k as f32 * 0.785).cos()]));
                    let (gross, zahl) = if tief(5.5) { (1., 6) } else if tief(3.) { (0.6, 4) } else { continue };
                    for i in 0..zahl {
                        let l = (i as f32 - (zahl - 1) as f32 / 2.) * 1.5 * gross;
                        let q = ort(land, [p[0], p[1]]) + radial(streich) * l + radial(streich + 1.57) * z.zwischen(-0.9, 0.9) * gross;
                        let q = ort(land, [q.x, q.z]);
                        // Highest in the middle, tapering off to both ends.
                        let k = gross * z.zwischen(1.7, 2.6) * (1. - 0.12 * l.abs() / gross);
                        if !(0..4).all(|j| land.ist_fels([q.x + k * (j as f32 * 1.571).sin(), q.z + k * (j as f32 * 1.571).cos()])) {
                            continue;
                        }
                        let art = if i % 2 == 0 { FELS } else { BLOCK };
                        orte[art].push(halm(q - Vector3::UP * 0.25 * k, streich + 1.57 + z.zwischen(-0.25, 0.25), k, k * z.zwischen(1.0, 1.75)));
                        boden.abdunkeln(q, k * 1.25, 0.6);
                    }
                }
                // Broken field boundaries follow the contours between the ponds.
                if land.tal == 1 {
                    for l in 0..15 {
                        let u = x + l as f32 * (16. / 15.);
                        let w = v + 8. + (u * 0.093 + v).sin() * 2.2 + v.sin() * 2.35 + z.zwischen(-0.6, 0.6);
                        let q = ort(land, [u, w]);
                        if q.y < 0.8 || q.y > 4.7 || land.ist_fels([u, w]) || rauschen(u * 0.083, v, 336) < 0.60 {
                            continue;
                        }
                        let k = z.zwischen(0.55, 1.45);
                        orte[BUSCH].push(halm(q, z.zahl() * TAU, k, k * z.zwischen(0.9, 1.3)));
                        boden.abdunkeln(q, k, 0.5);
                        for _ in 0..3 {
                            let p = ort(land, [u + z.zahl(), w + z.zwischen(-1.3, 1.3)]);
                            orte[if z.zahl() < 0.6 { GRAS } else { WEISS }].push(halm(p, z.zahl() * TAU, k * 0.7, k * 0.7));
                        }
                    }
                }
                // Nobody pitches a tent among boulders.
                for a in [FELS, BLOCK, STEIN, BUSCH] {
                    orte[a].retain(|t| lager.iter().all(|&l| regeln::abstand(l, [t.origin.x, t.origin.z]) > 6.5 + t.basis.col_a().length()));
                }
                for (a, liste) in orte.iter().enumerate() {
                    let bis = match a {
                        FELS | BLOCK => 260.,
                        BUSCH => 150.,
                        SCHILF | SEEROSE => 120.,
                        STEIN => 85.,
                        HALM => 62.,
                        GRAS | RISPEN => 90.,
                        _ => 78.,
                    };
                    let vorher = gruppen.len();
                    pflanze(&mut gruppen, eltern, &buendel[a], mitte, liste, 0., bis);
                    gruppen[vorher..].iter_mut().for_each(|g| g.seerosen = a == SEEROSE);
                }
            }
        }
        // Angular clumps of outcrop, clustered along short seams.
        for ader in &welt.adern {
            let mitte = ort(land, ader.ort);
            let mut brocken = Vec::new();
            for j in 0..7 {
                let a = z.zahl() * std::f32::consts::TAU;
                let p = mitte + radial(a) * z.zwischen(0.35, 4.9);
                for i in 0..6 {
                    let q = p + radial(a + 1.1) * (i as f32 - 2.) * 0.38 + radial(z.zahl() * std::f32::consts::TAU) * 0.46;
                    let k = z.zwischen(0.23, 0.87) * (1. - 0.08 * j as f32);
                    let pos = ort(land, [q.x, q.z]);
                    brocken.push(halm(pos, a, k, k * z.zwischen(0.65, 1.43)));
                }
            }
            pflanze(&mut gruppen, eltern, &buendel[STEIN], mitte, &brocken, 0., 105.);
        }
        boden.flaechen(&[], &[]);
        Self { feld, buendel, beete: vec![], offen: vec![], gruppen, frost: false }
    }
    /// Water lilies go down with the ice and come up again once it is gone.
    pub fn frost(&mut self, eis: f32) {
        let weg = if self.frost { eis > 0. } else { eis > 6. };
        if weg != self.frost {
            self.frost = weg;
            for g in self.gruppen.iter_mut().filter(|g| g.seerosen) {
                g.anzeigen.set_visible_instance_count(if weg { 0 } else { -1 });
            }
        }
    }
    pub fn ebnen(&mut self, land: &Land, a: &crate::boden::Aenderung) {
        for g in self.gruppen.iter_mut().chain(self.beete.iter_mut().flat_map(|b| &mut b.gruppen)) {
            if a.kacheln & g.kacheln == 0 {
                continue;
            }
            let mut neu = false;
            for t in g.daten.as_mut_slice().chunks_exact_mut(12) {
                let p = [g.mitte.x + t[3], g.mitte.z + t[11]];
                if a.hier(p) {
                    let h = land.y(p);
                    if h < 0. && (g.mitte.y + t[7]).abs() < 0.0001 {
                        continue;
                    }
                    t[7] = h - g.mitte.y;
                    neu = true;
                }
            }
            if neu {
                g.anzeigen.set_buffer(&g.daten);
            }
        }
    }
    /// These plots there shall be. What stays as it is keeps its plants.
    pub fn felder(&mut self, liste: &[Flaeche]) {
        let mut da = vec![false; self.beete.len()];
        self.offen.clear();
        for f in liste {
            match self.beete.iter().enumerate().position(|(i, b)| !da[i] && b.flaeche == *f) {
                Some(i) => da[i] = true,
                None => self.offen.push(*f),
            }
        }
        let mut da = da.into_iter();
        let offen = &self.offen;
        self.beete.retain_mut(|b| {
            // The old crop stands until the new one is there.
            let bleibt = da.next().unwrap() || offen.iter().any(|f| b.flaeche.wo(f));
            if !bleibt {
                b.knoten.queue_free();
            }
            bleibt
        });
    }
    /// Plants some of the waiting plots, at the start all of them.
    pub fn ruht(&self) -> bool {
        self.offen.is_empty()
    }
    pub fn weiter(&mut self, land: &Land) {
        let mut frei = if self.beete.is_empty() { usize::MAX } else { 700 };
        while frei > 0 && !self.offen.is_empty() {
            let f = self.offen.remove(0);
            let mut knoten = Node3D::new_alloc();
            self.feld.add_child(&knoten);
            let mut gruppen = vec![];
            self.bepflanze(land, &f, &mut knoten, &mut gruppen);
            let zahl: usize = gruppen.iter().map(|g| g.daten.len() / 12).sum();
            if let Some(i) = self.beete.iter().position(|b| b.flaeche != f && b.flaeche.wo(&f)) {
                self.beete.swap_remove(i).knoten.queue_free();
            }
            self.beete.push(Beet { flaeche: f, knoten, gruppen });
            frei = frei.saturating_sub(zahl.max(1));
        }
    }
    fn bepflanze(&self, land: &Land, f: &Flaeche, feld: &mut Gd<Node3D>, gruppen: &mut Vec<Gruppe>) {
        let (s, c) = f.dreh.sin_cos();
        if matches!(f.art, Belag::Hof | Belag::Weide | Belag::Markt | Belag::Beet { .. } | Belag::Acker { .. }) {
            let mut z = Zufall(0x43f81ef8 + f.ort[0].to_bits() as u64);
            let mut rand: [Vec<Transform3D>; 3] = Default::default();
            let [x, v] = f.mass.map(|m| m * 0.5);
            for seite in [-1., 1.] {
                for quer in [true, false] {
                    let (l, b) = if quer { (x, v) } else { (v, x) };
                    let mut u = -l;
                    while u < l {
                        let a = seite * (b + z.zwischen(0.27, 0.91));
                        let (i, j) = if quer { (u, a) } else { (a, u) };
                        let p = ort(land, [f.ort[0] + i * c + j * s, f.ort[1] + j * c - i * s]);
                        let k = z.zwischen(0.34, 0.78);
                        let gruppe = if z.zahl() < 0.82 { 0 } else { 1 + z.unter(2) };
                        rand[gruppe].push(halm(p, z.zahl() * std::f32::consts::TAU, k, k));
                        u += z.zwischen(0.23, 0.69);
                    }
                }
            }
            for (j, a) in [GRAS, WEISS, GELB].into_iter().enumerate() {
                pflanze(gruppen, feld, &self.buendel[a], ort(land, f.ort), &rand[j], 0., if matches!(f.art, Belag::Beet { .. }) { 130. } else { 80. });
            }
        }
        let (art, wuchs, schritt) = match f.art {
            // Until the sowing is done there is nothing but soil.
            Belag::Acker { wuchs, reif } => (if reif { KORN } else { JUNGKORN }, if reif { wuchs } else { (wuchs - 0.24) / 0.76 }, 0.36),
            Belag::Beet { wuchs } => (KOHL, wuchs, 0.58),
            Belag::Weide => (GRAS, 0.67, 1.24),
            _ => return,
        };
        if wuchs <= 0.01 {
            return;
        }
        let mut orte = vec![];
        let mut z = Zufall(0xfeba30143172);
        let [x, v] = f.mass.map(|m| m * 0.5 - 0.25);
        if matches!(f.art, Belag::Weide) {
            for _ in 0..(x * v * 1.6) as usize {
                let (a, b) = (z.zwischen(-x, x), z.zwischen(-v, v));
                let p = ort(land, [f.ort[0] + a * c + b * s, f.ort[1] + b * c - a * s]);
                let k = z.zwischen(0.30, 0.62);
                orte.push(halm(p, z.zahl() * 6.28, k, k));
            }
            pflanze(gruppen, feld, &self.buendel[art], ort(land, f.ort), &orte, 0., 170.);
            return;
        }
        // Beds keep clear rows, corn closes to one field.
        let weit = if art == KOHL { 0.65 } else { 0.47 };
        let reihen = (x / weit).floor() as i32;
        // A row of beans, one of flowers, cabbage in between, and no two gardens in the same order.
        let garten = matches!(f.art, Belag::Beet { .. });
        let los = (f.ort[0] * 7.3 + f.ort[1] * 3.1).abs() as i32;
        let mut bunt: [Vec<Transform3D>; 2] = Default::default();
        for i in -reihen..=reihen {
            let mut b = -v;
            let reihe = if garten { (i + reihen + los).rem_euclid(5) } else { 0 };
            while b < v {
                let a = i as f32 * weit + if art == KOHL { z.zwischen(-0.04, 0.04) } else { z.zwischen(-0.12, 0.12) };
                let p = ort(land, [f.ort[0] + a * c + b * s, f.ort[1] + b * c - a * s]);
                let k = z.zwischen(0.8, 1.19) * (0.12 + wuchs * 0.88);
                // Corn stands along the furrows, so the rows also read from above.
                let dreht = if art == KOHL { z.zahl() * std::f32::consts::TAU } else { f.dreh + z.zwischen(-0.24, 0.24) };
                match reihe {
                    1 => bunt[0].push(halm(p, dreht, 0.75 + 0.25 * k, k)),
                    3 => bunt[1].push(halm(p, dreht, 0.6 + 0.4 * k, k)),
                    _ => orte.push(halm(p, dreht, if art == KOHL { k } else { 1. }, k)),
                }
                b += schritt * z.zwischen(0.82, 1.18);
            }
        }
        let mitte = ort(land, f.ort);
        // The same bed near and far: only what one plant is made of changes, never whether it is there.
        if art == KOHL {
            pflanze(gruppen, feld, &self.buendel[KOHL], mitte, &orte, 0., FERN[0]);
            pflanze(gruppen, feld, &self.buendel[KOHLFERN], mitte, &orte, FERN[0], WEIT);
        } else {
            let garben: Vec<_> = orte.iter().step_by(3).map(|t| Transform3D::new(t.basis * Basis::from_scale(Vector3::new(1.9, 1.05, 1.7)), t.origin)).collect();
            pflanze(gruppen, feld, &self.buendel[art], mitte, &orte, 0., FERN[1]);
            pflanze(gruppen, feld, &self.buendel[art], mitte, &garben, FERN[1], WEIT);
        }
        for (a, orte) in [BOHNE, FLOR].into_iter().zip(&bunt) {
            pflanze(gruppen, feld, &self.buendel[a], mitte, orte, 0., WEIT);
        }
    }
}
