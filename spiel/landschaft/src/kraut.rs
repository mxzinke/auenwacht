use crate::{
    Belag, Flaeche,
    boden::{Boden, sohle, wild},
    form::{BEMALT, brocken, bruchholz, feld, karte, krone, radial},
    netz::Netz,
    stoff,
    wald::{ort, pflanzung},
};
use godot::{
    classes::{ArrayMesh, MultiMesh, Texture2D},
    prelude::*,
};
use regeln::{Land, Welt, Zufall, land::rauschen};
use std::f32::consts::{PI, TAU};

struct Gruppe {
    kacheln: u64,
    mitte: Vector3,
    anzeigen: Gd<MultiMesh>,
    daten: PackedFloat32Array,
    /// Numbers to a plant: its place, on the meadow also its kind.
    zahlen: usize,
    seerosen: bool,
    halme: bool,
    im_wasser: bool,
    steine: bool,
}
/// What grows on and around one plot.
struct Beet {
    flaeche: Flaeche,
    knoten: Gd<Node3D>,
    gruppen: Vec<Gruppe>,
}
pub struct Kraut {
    frost: bool,
    weiss: bool,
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
const SCHILF: usize = 5;
const SEEROSE: usize = 6;
const GELB: usize = 7;
const HOLZ: usize = 8;
const GRAS: usize = 9;
const RISPEN: usize = 10;
const MOHN: usize = 11;
const FELS: usize = 12;
const BLOCK: usize = 13;
const ARTEN: usize = 14;
/// The same blades from further off, a corner less on either side.
const HALM_FERN: usize = ARTEN;
/// Up to here the middle of a square shows the whole blades.
const NAH: f32 = 36.;
/// One form for all that stands on the meadow: the shader cuts it to the kind of each plant.
const WIESE: usize = ARTEN + 1;
/// Kind, picture, width and height.
const WIESENARTEN: [(usize, usize, f32, f32); 5] =
    [(WEISS, feld::WEISS, 0.74, 0.66), (GELB, feld::GELB, 0.70, 0.62), (MOHN, feld::MOHN, 0.78, 0.70), (GRAS, feld::GRAS, 1.05, 0.84), (RISPEN, feld::RISPEN, 1.10, 1.08)];
/// Metres to a square, and how many squares there are from the middle of the valley to its edge.
/// The dense blades keep half of it, they change their form with the distance.
const KACHEL: f32 = 32.;
const WEIT: usize = 4;

fn zufall(art: usize) -> Zufall {
    Zufall(0x51f3 + art as u64)
}
/// How far the two cards of a plant stand off its root.
fn versatz(art: usize) -> [f32; 2] {
    let mut w = zufall(art);
    [0; 2].map(|_| w.zwischen(-0.06, 0.06))
}

fn form(art: usize) -> Netz {
    let mut n = Netz::default();
    let (x, y, z) = (Vector3::RIGHT, Vector3::UP, Vector3::BACK);
    let hell = Color::from_rgba(1., 1., 1., 1.);
    let mut w = zufall(art);
    // Cards crossing at the root, leaning outwards.
    let mut kreuz = |n: &mut Netz, art: usize, zahl: usize, breit: f32, hoch: f32, ton: Color| {
        for i in 0..zahl {
            let a = i as f32 * PI / zahl as f32 + 0.3;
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
        HALM | HALM_FERN => {
            let mut w = zufall(HALM);
            // Seven tapered, arching blades with an independent curl.
            for i in 0..7 {
                let d = radial(i as f32 * 2.4 + w.zwischen(-0.4, 0.4));
                let quer = d.cross(y);
                let (h, weit) = (w.zwischen(0.15, 0.33), w.zwischen(0.05, 0.17));
                let start = radial(w.zahl() * 6.28) * w.zwischen(0.02, 0.15) - y * 0.03;
                let knick = start + d * weit * 0.4 + y * h * 0.66;
                let ende = start + d * weit * 1.3 + y * h + quer * w.zwischen(-0.05, 0.05);
                let farbe = Color::from_rgb(w.zwischen(0.90, 1.14), 1., w.zwischen(0.8, 1.1));
                if art == HALM_FERN {
                    // As much green as the bent one, in a single stroke.
                    let a = n.punkt(start - quer * 0.031, y, farbe, Vector2::ZERO);
                    n.punkt(start + quer * 0.031, y, farbe, Vector2::ZERO);
                    n.punkt(ende, y, farbe, Vector2::RIGHT);
                    n.dreieck(a, a + 1, a + 2);
                    continue;
                }
                let a = n.punkt(start - quer * 0.024, y, farbe, Vector2::ZERO);
                n.punkt(start + quer * 0.024, y, farbe, Vector2::ZERO);
                n.punkt(knick + quer * 0.021, y, farbe, Vector2::new(0.62, 0.));
                n.punkt(knick - quer * 0.021, y, farbe, Vector2::new(0.62, 0.));
                n.punkt(ende, y, farbe, Vector2::RIGHT);
                n.viereck(a, a + 1, a + 2, a + 3);
                n.dreieck(a + 3, a + 2, a + 4);
            }
        }
        WIESE => {
            // Corners and direction are for the shader. It stands there as the biggest of them, so nothing is culled too early.
            for i in 0..2 {
                let d = radial(i as f32 * PI / 2. + 0.3);
                let neigt = Color::from_rgba(1., 1., 1., 1. - i as f32);
                let mut e = 0;
                for (u, v) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
                    e = n.punkt(d.cross(y) * 1.1 * (u - 0.5) + y * 1.08 * v, d, neigt, Vector2::new(u, v));
                }
                n.viereck(e - 3, e - 2, e - 1, e);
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
        SEEROSE => karte(&mut n, feld::SEEROSE, y * 0.027, x * 1.7, z * -1.7, y, hell),
        _ => unreachable!(),
    }
    n
}

/// Some places and what stands there: 0 for the form itself, else the picture its cards are cut to.
type Sorte<'a> = (usize, &'a [Transform3D]);

fn pflanze(gruppen: &mut Vec<Gruppe>, eltern: &mut Gd<Node3D>, netz: &Gd<ArrayMesh>, mitte: Vector3, sorten: &[Sorte], von: f32, bis: f32) {
    let zahl: usize = sorten.iter().map(|s| s.1.len()).sum();
    if zahl == 0 {
        return;
    }
    let bunt = sorten.iter().any(|s| s.0 != 0);
    let (mut m, mut k) = pflanzung(eltern, netz, mitte, if bunt { 0 } else { zahl }, false, bis);
    if bunt {
        m.set_use_custom_data(true);
        m.set_instance_count(zahl as i32);
    }
    k.set_visibility_range_begin(von);
    let zahlen = if bunt { 16 } else { 12 };
    let mut daten = Vec::with_capacity(zahl * zahlen);
    let mut kacheln = 0;
    for (bild, orte) in sorten {
        for o in *orte {
            for j in 0..3 {
                daten.extend(o.basis.rows[j].to_array());
                daten.push((o.origin - mitte).to_array()[j]);
            }
            if bunt {
                daten.extend([*bild as f32, 0., 0., 0.]);
            }
            kacheln |= crate::boden::Aenderung::kachel([o.origin.x, o.origin.z]);
        }
    }
    let daten = PackedFloat32Array::from(daten.as_slice());
    m.set_buffer(&daten);
    gruppen.push(Gruppe { kacheln, mitte, anzeigen: m, daten, zahlen, seerosen: false, halme: false, im_wasser: false, steine: false });
}
/// All kinds of the meadow in one stroke.
fn wiese<'a>(orte: &'a [Vec<Transform3D>; ARTEN]) -> [Sorte<'a>; 5] {
    WIESENARTEN.map(|(art, bild, ..)| (bild, orte[art].as_slice()))
}

fn halm(ort: Vector3, a: f32, k: f32, h: f32) -> Transform3D {
    Transform3D::new(Basis::from_axis_angle(Vector3::UP, a) * Basis::from_scale(Vector3::new(k, h, k)), ort)
}

impl Kraut {
    pub fn neu(eltern: &mut Gd<Node3D>, welt: &Welt, boden: &mut Boden) -> Self {
        let land = &welt.land;
        let mut m = stoff("kraut", &["blatt"]);
        boden.binde(&mut m);
        let mut wuchs = [Vector4::ZERO; 16];
        for (art, bild, breit, hoch) in WIESENARTEN {
            let [a, b] = versatz(art);
            wuchs[bild] = Vector4::new(breit, hoch, a, b);
        }
        m.set_shader_parameter("wuchs", &PackedVector4Array::from(wuchs.as_slice()).to_variant());
        m.set_shader_parameter("zuschnitt", &PackedVector4Array::from(BEMALT.map(|[l, u, r, o]| Vector4::new(l, u, r, o)).as_slice()).to_variant());
        let mut fels = stoff("fels", &["gestein", "gesteinshang"]);
        boden.binde(&mut fels);
        let mut gras = stoff("halm", &[]);
        boden.binde(&mut gras);
        let mut holz = stoff("bruchholz", &["borke"]);
        boden.binde(&mut holz);
        // The kinds of the meadow share one.
        let einzeln = |a: usize| WIESENARTEN.iter().all(|w| w.0 != a);
        static FORMEN: std::sync::OnceLock<Vec<Netz>> = std::sync::OnceLock::new();
        if FORMEN.get().is_none() {
            let _ = FORMEN.set(crate::atem::viele(&(0..=WIESE).collect::<Vec<_>>(), |a| if einzeln(*a) { form(*a) } else { Netz::default() }));
        }
        let buendel: Vec<_> = (0..=WIESE)
            .map(|a| {
                if !einzeln(a) {
                    return ArrayMesh::new_gd();
                }
                crate::atem::atme();
                FORMEN.get().unwrap()[a].fertig(match a {
                    STEIN | FELS | BLOCK => &fels,
                    HALM | HALM_FERN => &gras,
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
            if g > 0.57 {
                GELB
            } else if g < 0.41 {
                MOHN
            } else {
                WEISS
            }
        };
        let lager: Vec<_> = welt.land.gebiete.iter().filter_map(|g| g.lager).collect();
        let (bach, geroell) = (crate::boden::hat_bach(land), land.talart() == regeln::tal::Talart::Steingrund);
        // Reed keeps clear of where a brook runs in, and lilies of the current.
        let frei = |p: [f32; 2]| !land.furt(p) && land.laeufe.iter().filter_map(|l| l.last()).all(|q| regeln::abstand([q[0], q[1]], p) > 3.6);
        let mut gruppen = vec![];
        let mut z = Zufall(0x82e713fee14177);
        let mut gross: [[Vec<Transform3D>; ARTEN]; 4 * WEIT * WEIT] = std::array::from_fn(|_| Default::default());
        for i in -8..8 {
            for j in -8..8 {
                let x = i as f32 * 16.;
                let v = j as f32 * 16.;
                let mitte = ort(land, [x + 8., v + 8.]);
                let mut orte: [Vec<Transform3D>; ARTEN] = Default::default();
                crate::atem::atme();
                for _ in 0..1500 {
                    let p = [x + z.zahl() * 16., v + z.zahl() * 16.];
                    // Tussocks stand together, between them the grass is short.
                    let horst = ((rauschen(p[0] / 2.3, p[1] / 2.3, 9107) - 0.5) * 4.).clamp(0., 1.);
                    let pos = ort(land, p);
                    if pos.y > 0.62 && !land.ist_fels(p) && boden.wald(p) < 0.5 && !(bach && (boden.rinne(p) || land.im_bach(p))) {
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
                        // Whole carpets of lilies in a sheltered corner, and a boulder that once rolled down the bank.
                        if y > -0.75 && rauschen(p[0] / 6., p[1] / 6., 419) > 0.62 && wurf > 0.985 && frei(p) {
                            pos.y = sohle(p, y) - 0.1;
                            (if insel > 0.5 { FELS } else { BLOCK }, z.zwischen(0.45, 0.95))
                        } else if y > -1.45 && insel > if land.wesen.fluss.is_empty() || land.wesen.zum_fluss(p) > 2. { 0.56 } else { 0.70 } && wurf < 0.24 {
                            pos.y = 0.;
                            (SEEROSE, z.zwischen(0.35, 1.05))
                        } else if y > -0.62 && rauschen(p[0] * 0.09, p[1] * 0.09, 418) > 0.55 && wurf < 0.6 && frei(p) {
                            pos.y = sohle(p, y);
                            (SCHILF, z.zwischen(0.85, 1.45))
                        } else if y > -0.8 && wurf < 0.05 {
                            pos.y = sohle(p, y);
                            (STEIN, z.zwischen(0.15, 0.5))
                        } else {
                            continue;
                        }
                    } else if y < 0.30 {
                        pos.y = sohle(p, y);
                        // Belts of reed with open shore between them.
                        let guertel = rauschen(p[0] * 0.09, p[1] * 0.09, 418);
                        if guertel > 0.47 && wurf < 0.85 && frei(p) {
                            (SCHILF, z.zwischen(0.70, 1.35))
                        } else if wurf < 0.10 {
                            (STEIN, z.zwischen(0.10, 0.42))
                        } else {
                            continue;
                        }
                    } else if land.ist_fels(p) {
                        if wurf < 0.022 {
                            (if insel > 0.5 { FELS } else { BLOCK }, z.zwischen(1.1, 2.5))
                        } else if wurf < if insel > 0.5 { 0.062 } else { 0.03 } {
                            (STEIN, z.zwischen(0.3, 1.2))
                        } else if wurf < 0.12 {
                            (GRAS, z.zwischen(0.45, 0.85))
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
                    } else if bach && (boden.rinne(p) || land.am_bach(p, 0.6)) {
                        if wurf < 0.30 { (STEIN, z.zwischen(0.10, 0.36)) } else { continue }
                    } else if wald > 0.45 {
                        if wurf < 0.003 && land.steil(p) < 0.19 {
                            (HOLZ, z.zwischen(0.62, 1.31))
                        } else if wurf < 0.085 {
                            (FARN, z.zwischen(0.62, 1.25))
                        } else if (0.099..0.105).contains(&wurf) {
                            (if insel > 0.5 { FELS } else { STEIN }, z.zwischen(0.35, 0.9))
                        } else {
                            continue;
                        }
                    } else if wald > 0.10 && wurf < 0.055 {
                        // The edge of the wood is a hem of fern, and of the bushes that the rules put there.
                        if wurf < 0.030 {
                            continue;
                        }
                        (FARN, z.zwischen(0.6, 1.1))
                    } else if wurf < 0.0018 && insel > 0.55 {
                        (if insel > 0.68 { FELS } else { BLOCK }, z.zwischen(0.7, 1.7))
                    } else if geroell && y > 4. && wurf < 0.02 && insel > 0.37 {
                        (STEIN, z.zwischen(0.12, 0.72))
                    } else if wurf < 0.62 * blume {
                        (sorte(p), z.zwischen(0.62, 1.12))
                    } else if wurf < 0.62 * blume + 0.40 * hoch {
                        if insel > 0.78 { (RISPEN, z.zwischen(0.50, 0.85)) } else { (GRAS, z.zwischen(0.60, 1.15)) }
                    } else if wurf > 0.965 - 0.05 * insel {
                        // Daisies and tufts on the green, wherever nobody walks.
                        (if insel > 0.56 { sorte(p) } else { GRAS }, z.zwischen(0.38, 0.72))
                    } else {
                        continue;
                    };
                    // No boulder grows through a trunk or its stump.
                    let platz = if art == HOLZ { 1.4 * k } else { 0.4 + 0.8 * k };
                    if matches!(art, STEIN | FELS | BLOCK | HOLZ) && k > 0.3 && land.baeume.iter().any(|b| regeln::abstand(b.ort, p) < platz) {
                        continue;
                    }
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
                    match art {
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
                    let (gross, zahl) = if tief(5.5) {
                        (1., 6)
                    } else if tief(3.) {
                        (0.6, 4)
                    } else {
                        continue;
                    };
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
                for b in land.buesche.iter().filter(|b| b.0[0] >= x && b.0[0] < x + 16. && b.0[1] >= v && b.0[1] < v + 16.) {
                    let &regeln::dickicht::Busch(p, k, hoch, dreh) = b;
                    orte[BUSCH].push(halm(ort(land, p), dreh, k, k * hoch));
                    boden.abdunkeln(ort(land, p), k * 1.1, 0.56);
                }
                // Nobody pitches a tent among boulders.
                for a in [FELS, BLOCK, STEIN] {
                    orte[a].retain(|t| lager.iter().all(|&l| regeln::abstand(l, [t.origin.x, t.origin.z]) > 6.5 + t.basis.col_a().length()));
                }
                let halme = [(0, orte[HALM].as_slice())];
                let vorher = gruppen.len();
                pflanze(&mut gruppen, eltern, &buendel[HALM], mitte, &halme, 0., NAH);
                pflanze(&mut gruppen, eltern, &buendel[HALM_FERN], mitte, &halme, NAH, 62.);
                gruppen[vorher..].iter_mut().for_each(|g| g.halme = true);
                orte[HALM].clear();
                let [a, b] = [x, v].map(|v| (v / KACHEL).floor() as i32 + WEIT as i32);
                for (alle, neu) in gross[a as usize * 2 * WEIT + b as usize].iter_mut().zip(&mut orte) {
                    alle.append(neu);
                }
            }
        }
        for (i, orte) in gross.iter().enumerate() {
            crate::atem::atme();
            let [x, v] = [i / (2 * WEIT), i % (2 * WEIT)].map(|k| (k as f32 - WEIT as f32 + 0.5) * KACHEL);
            let mitte = ort(land, [x, v]);
            pflanze(&mut gruppen, eltern, &buendel[WIESE], mitte, &wiese(orte), 0., 101.);
            for (a, bis) in [(FELS, 271.), (BLOCK, 271.), (BUSCH, 161.), (SCHILF, 201.), (SEEROSE, 201.), (STEIN, 96.), (FARN, 89.), (HOLZ, 89.)] {
                let vorher = gruppen.len();
                pflanze(&mut gruppen, eltern, &buendel[a], mitte, &[(0, &orte[a])], 0., bis);
                gruppen[vorher..].iter_mut().for_each(|g| (g.seerosen, g.im_wasser, g.steine) = (a == SEEROSE, matches!(a, SEEROSE | SCHILF), matches!(a, STEIN | FELS | BLOCK)));
            }
        }
        // Angular clumps of outcrop, clustered along short seams.
        for ader in &welt.adern {
            let mitte = ort(land, ader.ort);
            let mut brocken = Vec::new();
            for j in 0..7 {
                let a = z.zahl() * TAU;
                let p = mitte + radial(a) * z.zwischen(0.35, 4.9);
                for i in 0..6 {
                    let q = p + radial(a + 1.1) * (i as f32 - 2.) * 0.38 + radial(z.zahl() * TAU) * 0.46;
                    let k = z.zwischen(0.23, 0.87) * (1. - 0.08 * j as f32);
                    let pos = ort(land, [q.x, q.z]);
                    brocken.push(halm(pos, a, k, k * z.zwischen(0.65, 1.43)));
                }
            }
            pflanze(&mut gruppen, eltern, &buendel[STEIN], mitte, &[(0, &brocken)], 0., 105.);
        }
        crate::atem::atme();
        boden.flaechen(&[], &[]);
        Self { feld, buendel, beete: vec![], offen: vec![], gruppen, frost: false, weiss: false }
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
    /// Whoever builds a stage cuts the reed there, and where the boat lies beside it.
    pub fn am_steg(&mut self, stege: &[Flaeche]) {
        self.raeume(stege, |g| g.im_wasser, |_| [2.5, 1.2]);
    }
    /// Boulders get rolled away before the boards of a threshing floor are laid.
    pub fn an_der_tenne(&mut self, tennen: &[Flaeche]) {
        self.raeume(tennen, |g| g.steine, |gross| [gross * 1.1 + 0.2; 2]);
    }
    /// Takes away what stands on these plots or as near to them as `rand` says for something of this size.
    fn raeume(&mut self, plaetze: &[Flaeche], welche: impl Fn(&Gruppe) -> bool, rand: impl Fn(f32) -> [f32; 2]) {
        for g in self.gruppen.iter_mut().filter(|g| welche(g)) {
            let mut neu = false;
            for t in g.daten.as_mut_slice().chunks_exact_mut(g.zahlen) {
                let (x, z) = (g.mitte.x + t[3], g.mitte.z + t[11]);
                let steht = t[0] != 0. || t[2] != 0.;
                let rand = rand(t[0].hypot(t[8]));
                if steht
                    && plaetze.iter().any(|f| {
                        let (s, c) = f.dreh.sin_cos();
                        let (dx, dz) = (x - f.ort[0], z - f.ort[1]);
                        (dx * c - dz * s).abs() < f.mass[0] / 2. + rand[0] && (dx * s + dz * c).abs() < f.mass[1] / 2. + rand[1]
                    })
                {
                    for i in [0, 1, 2, 4, 5, 6, 8, 9, 10] {
                        t[i] = 0.;
                    }
                    neu = true;
                }
            }
            if neu {
                g.anzeigen.set_buffer(&g.daten);
            }
        }
    }
    /// Under deep snow no blade looks out, see halm.gdshader: then none is drawn.
    pub fn verschneit(&mut self, schnee: f32) {
        let weg = schnee >= 0.9;
        if weg != self.weiss {
            self.weiss = weg;
            for g in self.gruppen.iter_mut().filter(|g| g.halme) {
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
            for t in g.daten.as_mut_slice().chunks_exact_mut(g.zahlen) {
                let p = [g.mitte.x + t[3], g.mitte.z + t[11]];
                if a.hier(p) {
                    let h = sohle(p, land.y(p));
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
            crate::atem::atme();
            let mut knoten = Node3D::new_alloc();
            self.feld.add_child(&knoten);
            let mut gruppen = vec![];
            self.bepflanze(land, &f, &mut knoten, &mut gruppen);
            let zahl: usize = gruppen.iter().map(|g| g.daten.len() / g.zahlen).sum();
            if let Some(i) = self.beete.iter().position(|b| b.flaeche != f && b.flaeche.wo(&f)) {
                self.beete.swap_remove(i).knoten.queue_free();
            }
            self.beete.push(Beet { flaeche: f, knoten, gruppen });
            frei = frei.saturating_sub(zahl.max(1));
        }
    }
    fn bepflanze(&self, land: &Land, f: &Flaeche, knoten: &mut Gd<Node3D>, gruppen: &mut Vec<Gruppe>) {
        let (s, c) = f.dreh.sin_cos();
        if matches!(f.art, Belag::Hof | Belag::Weide | Belag::Markt | Belag::Beet | Belag::Acker) {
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
                        rand[gruppe].push(halm(p, z.zahl() * TAU, k, k));
                        u += z.zwischen(0.23, 0.69);
                    }
                }
            }
            let sorten = [(feld::GRAS, rand[0].as_slice()), (feld::WEISS, &rand[1]), (feld::GELB, &rand[2])];
            pflanze(gruppen, knoten, &self.buendel[WIESE], ort(land, f.ort), &sorten, 0., if f.art == Belag::Beet { 130. } else { 80. });
        }
        if f.art != Belag::Weide {
            return;
        }
        let mut orte = vec![];
        let mut z = Zufall(0xfeba30143172);
        let [x, v] = f.mass.map(|m| m * 0.5 - 0.25);
        for _ in 0..(x * v * 1.6) as usize {
            let (a, b) = (z.zwischen(-x, x), z.zwischen(-v, v));
            let p = ort(land, [f.ort[0] + a * c + b * s, f.ort[1] + b * c - a * s]);
            let k = z.zwischen(0.30, 0.62);
            orte.push(halm(p, z.zahl() * 6.28, k, k));
        }
        pflanze(gruppen, knoten, &self.buendel[WIESE], ort(land, f.ort), &[(feld::GRAS, &orte)], 0., 170.);
    }
}
