use crate::{
    Belag, Flaeche,
    boden::Boden,
    form::{karte, krone, radial},
    netz::Netz,
    stoff,
    wald::{ort, satz},
};
use godot::{classes::ArrayMesh, prelude::*};
use regeln::{Land, Welt, Zufall, land::rauschen};

pub struct Kraut {
    feld: Gd<Node3D>,
    buendel: Vec<Gd<ArrayMesh>>,
}

fn form(art: usize) -> Netz {
    let mut n = Netz::default();
    let y = Vector3::UP;
    let x = Vector3::RIGHT;
    let z = Vector3::BACK;
    let gruen = Color::from_rgba(0.65, 0.82, 0.51, 0.86);
    let hell = Color::from_rgba(1., 1., 1., 0.86);
    let farbe = match art {
        4 => gruen,
        10 => Color::from_rgba(0.34, 0.61, 0.29, 0.86),
        0 => Color::from_rgba(0.45, 0.64, 0.28, 0.86),
        _ => hell,
    };
    match art {
        0 => {
            for (j, (x, y, z, r)) in [(-0.42, 0.32, 0.12, 0.49), (0., 0.43, 0., 0.58), (0.5, 0.2, 0.19, 0.41)].into_iter().enumerate() {
                krone(&mut n, Vector3::new(x, y, z), r, j as f32 * 2.4, farbe, 1);
            }
        }
        1 => {
            let mut z = Zufall(457281);
            let e = 9;
            for (j, (h, r)) in [(-0.41, 0.87), (0.14, 1.), (0.57, 0.81), (0.81, 0.39), (0.9, 0.01)].into_iter().enumerate() {
                for i in 0..=e {
                    let d = radial(i as f32 * std::f32::consts::TAU / e as f32);
                    let p = d * r * z.zwischen(0.83, 1.14) + y * (h + z.zwischen(-0.09, 0.09));
                    let nor = (d * r + y * (h - 0.09) * 1.8).normalized();
                    let k = n.punkt(p, nor, hell, Vector2::new(-1., 0.));
                    if j > 0 && i > 0 {
                        n.viereck(k - e - 2, k - e - 1, k, k - 1);
                    }
                }
            }
        }
        2 => {
            // Four tapered, arching blades with an independent curl.
            for (i, (h, r)) in [(0.23, 0.17), (0.14, 0.21), (0.31, 0.085), (0.19, 0.155)].into_iter().enumerate() {
                let d = radial(i as f32 * 2.4);
                let quer = d.cross(y);
                let start = d * 0.024 - y * 0.035;
                let knick = d * (r * 0.46) + y * h * 0.71;
                let ende = d * (r + 0.058) + y * h + quer * 0.034;
                let farbe = Color::from_rgb(0.94 + i as f32 * 0.061, 1., 0.9);
                let a = n.punkt(start - quer * 0.015, y, farbe, Vector2::ZERO);
                n.punkt(start + quer * 0.015, y, farbe, Vector2::ZERO);
                n.punkt(knick + quer * 0.022, y, farbe, Vector2::new(0.62, 0.));
                n.punkt(knick - quer * 0.022, y, farbe, Vector2::new(0.62, 0.));
                n.punkt(ende, y, farbe, Vector2::RIGHT);
                n.viereck(a, a + 1, a + 2, a + 3);
                n.dreieck(a + 3, a + 2, a + 4);
            }
        }
        3 | 4 | 9 => {
            let (h, b) = if art == 4 { (0.57, 0.54) } else { (0.44, 0.43) };
            for i in 0..3 {
                let d = radial(i as f32 * 2.094);
                let richtung = y * h + d * (0.25 + 0.06 * i as f32);
                karte(&mut n, art, richtung * 0.44, d.cross(y) * b, richtung, y, farbe);
            }
        }
        7 => karte(&mut n, 7, y * 0.027, x, z, y, hell),
        8 => {
            karte(&mut n, 8, y * 0.14, x, z, y, gruen);
            for i in 0..4 {
                let d = radial(i as f32 * 1.57);
                karte(&mut n, 8, y * 0.28 + d * 0.12, d.cross(y) * 0.74, d * 0.45 + y * 0.6, y - d * 0.3, hell);
            }
        }
        _ => {
            let (h, b) = match art {
                6 => (1.31, 0.97),
                _ => (1.15, 0.56),
            };
            for i in 0..if art == 5 || art == 10 { 3 } else { 2 } {
                let d = radial(i as f32 * 1.53);
                karte(&mut n, if art == 10 { 5 } else { art }, y * h * 0.43, d * b, (y + d.cross(y) * 0.15) * h, y, farbe);
            }
        }
    }
    n
}

fn pflanze(eltern: &mut Gd<Node3D>, netz: &Gd<ArrayMesh>, mitte: Vector3, orte: &[Transform3D], bis: f32) {
    if orte.is_empty() {
        return;
    }
    let mut m = satz(eltern, netz, mitte, orte.len(), false, bis);
    let mut daten = Vec::with_capacity(orte.len() * 12);
    for o in orte {
        for j in 0..3 {
            daten.extend(o.basis.rows[j].to_array());
            daten.push((o.origin - mitte).to_array()[j]);
        }
    }
    m.set_buffer(&PackedFloat32Array::from(daten.as_slice()));
}

fn halm(ort: Vector3, a: f32, k: f32, h: f32) -> Transform3D {
    Transform3D::new(Basis::from_axis_angle(Vector3::UP, a) * Basis::from_scale(Vector3::new(k, h, k)), ort)
}

impl Kraut {
    pub fn neu(eltern: &mut Gd<Node3D>, welt: &Welt, boden: &mut Boden) -> Self {
        let land = &welt.land;
        let mut m = stoff("kraut", &["blatt", "windbild", "kies"]);
        boden.binde(&mut m);
        let mut gras = stoff("halm", &["wiese", "windbild"]);
        boden.binde(&mut gras);
        let buendel: Vec<_> = (0..=10).map(|a| form(a).fertig(if a == 2 { &gras } else { &m })).collect();
        let feld = Node3D::new_alloc();
        eltern.add_child(&feld);
        let mut z = Zufall(0x82e713fee14177);
        for i in -8..8 {
            for j in -8..8 {
                let x = i as f32 * 16.;
                let v = j as f32 * 16.;
                let mitte = ort(land, [x + 8., v + 8.]);
                let mut orte: [Vec<Transform3D>; 10] = Default::default();
                for _ in 0..490 {
                    let u = x + z.zahl() * 16.;
                    let w = v + z.zahl() * 16.;
                    let p = [u, w];
                    let mut pos = ort(land, p);
                    let y = pos.y;
                    let insel = rauschen(u * 0.28, w * 0.28, 417);
                    let wurf = z.zahl();
                    let (art, k) = if y < -0.22 {
                        if y < -1.17 || insel < 0.56 || wurf > 0.49 {
                            continue;
                        }
                        pos.y = 0.;
                        (7, z.zwischen(0.26, 0.57))
                    } else if land.ist_fels(p) || y < 0.55 {
                        if y < 0.31 && insel > 0.33 && wurf < 0.67 {
                            (6, z.zwischen(0.72, 1.55))
                        } else if wurf < 0.38 {
                            (1, z.zwischen(0.11, if y > 0.53 { 1.95 } else { 0.78 }))
                        } else {
                            continue;
                        }
                    } else if wurf < 0.0038 && insel > 0.67 {
                        (0, z.zwischen(0.69, 1.38))
                    } else if wurf < 0.009 && insel > 0.67 {
                        (1, z.zwischen(0.24, 0.82))
                    } else if insel > 0.61 && wurf < 0.44 {
                        (if insel > 0.69 { 9 } else { 3 }, z.zwischen(0.58, 1.07))
                    } else if insel < 0.27 && wurf < 0.16 {
                        (4, z.zwischen(0.81, 1.41))
                    } else if insel > 0.28 {
                        (2, z.zwischen(0.39, 1.34))
                    } else {
                        continue;
                    };
                    if art == 0 {
                        let q = pos + radial(z.zahl() * std::f32::consts::TAU) * k * 1.1;
                        let p = ort(land, [q.x, q.z]);
                        orte[0].push(halm(p, z.zahl() * 5., k * 0.62, k * 0.66));
                        boden.abdunkeln(p, k * 0.93, 0.73);
                    }
                    match art {
                        0 | 1 => boden.abdunkeln(pos, k * 1.28, 0.86),
                        2 => boden.abdunkeln(pos, k * 0.19, 0.14),
                        3 | 4 | 6 | 9 => boden.abdunkeln(pos, k * 0.28, 0.27),
                        _ => (),
                    }
                    orte[art].push(halm(pos, z.zahl() * std::f32::consts::TAU, k, k * z.zwischen(0.63, 1.29)));
                }
                for (a, liste) in orte.iter().enumerate() {
                    let bis = [73., 100., 25., 59., 37., 0., 77., 60., 0., 58.][a];
                    pflanze(eltern, &buendel[a], mitte, liste, bis);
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
            pflanze(eltern, &buendel[1], mitte, &brocken, 105.);
        }
        boden.flaechen(&[], &[]);
        Self { feld, buendel }
    }
    pub fn felder(&mut self, land: &Land, liste: &[Flaeche]) {
        for mut k in self.feld.get_children().iter_shared() {
            k.queue_free();
        }
        for f in liste {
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
                            let k = z.zwischen(0.44, 1.22);
                            let gruppe = if z.zahl() < 0.76 { 0 } else { 1 + z.unter(2) };
                            rand[gruppe].push(halm(p, z.zahl() * std::f32::consts::TAU, k, k));
                            u += z.zwischen(0.23, 0.69);
                        }
                    }
                }
                for (j, a) in [2, 3, 9].into_iter().enumerate() {
                    pflanze(&mut self.feld, &self.buendel[a], ort(land, f.ort), &rand[j], 46.);
                }
            }
            let (art, wuchs, schritt) = match f.art {
                Belag::Acker { wuchs, reif } => (if reif { 5 } else { 10 }, wuchs, 0.29),
                Belag::Beet { wuchs } => (8, wuchs, 0.61),
                Belag::Weide => (3, 0.67, 1.24),
                _ => continue,
            };
            if wuchs <= 0.01 {
                continue;
            }
            let mut orte = vec![];
            let mut z = Zufall(0xfeba30143172);
            let [x, v] = f.mass.map(|m| m * 0.5 - 0.25);
            let reihen = (x / 0.65).floor() as i32;
            for i in -reihen..=reihen {
                let mut b = -v;
                while b < v {
                    let a = i as f32 * 0.65 + z.zwischen(-0.04, 0.04);
                    let p = ort(land, [f.ort[0] + a * c + b * s, f.ort[1] + b * c - a * s]);
                    let k = z.zwischen(0.8, 1.19) * (0.12 + wuchs * 0.88);
                    orte.push(halm(p, z.zahl() * std::f32::consts::TAU, if art == 8 { k * 0.62 } else { 1. }, k));
                    b += schritt;
                }
            }
            pflanze(&mut self.feld, &self.buendel[art], ort(land, f.ort), &orte, 114.);
        }
    }
}
