//! Lines on the ground: rings, borders, ways in the hand. They follow the hills.
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::*;
use godot::prelude::*;
use regeln::{Art, Bau, Ort, Welt};
use std::sync::mpsc::{Receiver, channel};

type Grenze = (Vec<bool>, Vec<Vec<Ort>>);
pub struct Zeichen {
    knoten: Gd<MeshInstance3D>,
    mesh: Gd<ArrayMesh>,
    ort: Vec<Vector3>,
    farbe: Vec<Color>,
    index: Vec<i32>,
    /// Whose land it was when the border was measured, and its lines.
    grenze: Grenze,
    vermesser: Option<Receiver<Grenze>>,
    leer: bool,
}
impl Zeichen {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut m = StandardMaterial3D::new_gd();
        m.set_shading_mode(base_material_3d::ShadingMode::UNSHADED);
        m.set_transparency(base_material_3d::Transparency::ALPHA);
        m.set_flag(base_material_3d::Flags::ALBEDO_FROM_VERTEX_COLOR, true);
        m.set_flag(base_material_3d::Flags::DISABLE_FOG, true);
        m.set_cull_mode(base_material_3d::CullMode::DISABLED);
        let mut knoten = MeshInstance3D::new_alloc();
        knoten.set_material_override(&m);
        knoten.set_cast_shadows_setting(Wurf::OFF);
        let mesh = ArrayMesh::new_gd();
        knoten.set_mesh(&mesh);
        eltern.add_child(&knoten);
        Self { knoten, mesh, ort: vec![], farbe: vec![], index: vec![], grenze: (vec![], vec![]), vermesser: None, leer: true }
    }
    pub fn band(&mut self, welt: &Welt, punkte: &[Ort], breit: f32, farbe: Color, zu: bool) {
        let n = punkte.len();
        if n < 2 {
            return;
        }
        let start = self.ort.len() as i32;
        for i in 0..n {
            let (a, b) = if zu { (punkte[(i + n - 1) % n], punkte[(i + 1) % n]) } else { (punkte[i.saturating_sub(1)], punkte[(i + 1).min(n - 1)]) };
            let d = Vector2::new(b[0] - a[0], b[1] - a[1]).try_normalized().unwrap_or(Vector2::RIGHT);
            for s in [-0.5, 0.5] {
                let p = [punkte[i][0] - d.y * breit * s, punkte[i][1] + d.x * breit * s];
                self.ort.push(Vector3::new(p[0], welt.land.y(p).max(0.) + 0.09, p[1]));
                self.farbe.push(farbe);
            }
        }
        for i in 0..if zu { n } else { n - 1 } {
            let (a, b) = (start + 2 * i as i32, start + 2 * ((i + 1) % n) as i32);
            self.index.extend([a, a + 1, b, b, a + 1, b + 1]);
        }
    }
    /// A line beside a line, `seite` metres off.
    pub fn neben(&mut self, welt: &Welt, z: &[Ort], seite: f32, breit: f32, farbe: Color) {
        let n = z.len();
        let rand: Vec<Ort> = (0..n)
            .map(|i| {
                let (a, b) = (z[i.saturating_sub(1)], z[(i + 1).min(n - 1)]);
                let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(0.01);
                [z[i][0] - (b[1] - a[1]) / l * seite, z[i][1] + (b[0] - a[0]) / l * seite]
            })
            .collect();
        self.band(welt, &rand, breit, farbe, false);
    }
    pub fn ring(&mut self, welt: &Welt, ort: Ort, r: f32, breit: f32, farbe: Color) {
        let n = (r * 5.).clamp(20., 160.) as usize;
        let p: Vec<Ort> = (0..n).map(|k| k as f32 / n as f32 * std::f32::consts::TAU).map(|w| [ort[0] + r * w.sin(), ort[1] + r * w.cos()]).collect();
        self.band(welt, &p, breit, farbe, true);
    }
    /// A veil that stands on the ground from a to b, thinner towards the top.
    pub fn vorhang(&mut self, welt: &Welt, a: Ort, b: Ort, hoch: f32, farbe: Color) {
        let n = (regeln::abstand(a, b) / 1.2).ceil().max(1.) as usize;
        let p: Vec<Ort> = (0..=n).map(|i| i as f32 / n as f32).map(|t| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]).collect();
        self.schleier(welt, &p, hoch, farbe);
        self.band(welt, &p, 1.3, Color { a: farbe.a * 0.55, ..farbe }, false);
    }
    /// The same round a tower.
    pub fn trommel(&mut self, welt: &Welt, o: Ort, r: f32, hoch: f32, farbe: Color) {
        let p: Vec<Ort> = (0..=18).map(|k| k as f32 / 18. * std::f32::consts::TAU).map(|w| [o[0] + r * w.sin(), o[1] + r * w.cos()]).collect();
        self.schleier(welt, &p, hoch, farbe);
        self.band(welt, &p, 0.3, farbe, false);
    }
    fn schleier(&mut self, welt: &Welt, punkte: &[Ort], hoch: f32, farbe: Color) {
        // Foot, top and the bright edge above.
        for (u, o, a, b) in [(0., hoch, 0.75, 0.35), (hoch, hoch + 0.2, 1., 1.)] {
            let start = self.ort.len() as i32;
            for p in punkte {
                let y = welt.land.y(*p).max(0.) + 0.05;
                self.ort.extend([Vector3::new(p[0], y + u, p[1]), Vector3::new(p[0], y + o, p[1])]);
                self.farbe.extend([Color { a: farbe.a * a, ..farbe }, Color { a: farbe.a * b, ..farbe }]);
            }
            for i in 0..punkte.len() as i32 - 1 {
                let q = start + 2 * i;
                self.index.extend([q, q + 1, q + 2, q + 2, q + 1, q + 3]);
            }
        }
    }
    pub fn viereck(&mut self, welt: &Welt, ort: Ort, dreh: f32, mass: [f32; 2], farbe: Color) {
        self.rahmen(welt, ort, dreh, mass, 0.16, farbe);
    }
    /// A tinted cloth over the ground, `n` by `n` fields of `feld` metres around `mitte`. The colour runs from corner to corner.
    pub fn tuch(&mut self, welt: &Welt, mitte: Ort, feld: f32, n: i32, farbe: impl Fn(Ort) -> Color) {
        let start = self.ort.len() as i32;
        for j in 0..=n {
            for i in 0..=n {
                let o = [mitte[0] + (i as f32 - n as f32 / 2.) * feld, mitte[1] + (j as f32 - n as f32 / 2.) * feld];
                self.ort.push(Vector3::new(o[0], welt.land.y(o).max(0.) + 0.22, o[1]));
                self.farbe.push(farbe(o));
            }
        }
        for j in 0..n {
            for i in 0..n {
                let a = start + j * (n + 1) + i;
                let vier = [a, a + 1, a + n + 1, a + n + 2];
                if vier.iter().any(|&k| self.farbe[k as usize].a > 0.004) {
                    self.index.extend([a, a + 1, a + n + 1, a + n + 1, a + 1, a + n + 2]);
                }
            }
        }
    }
    /// The line around a chosen house. The castle stands in a round.
    pub fn umriss(&mut self, welt: &Welt, b: &Bau, luft: f32, farbe: Color) {
        let mass = b.art.plan().mass;
        if b.art == Art::Burg {
            // Round the wall, and out round every tower that stands in it.
            let tuerme = zimmerei::burgtuerme(b.stufe);
            let r = |w: f32| {
                tuerme.iter().fold(mass[0] / 2. + luft / 2., |r, &([x, z], dick)| {
                    let (vor, quer) = (x * w.sin() + z * w.cos(), x * w.cos() - z * w.sin());
                    let halb = (dick + luft * 0.7).powi(2) - quer * quer;
                    if halb > 0. { r.max(vor + halb.sqrt()) } else { r }
                })
            };
            let p: Vec<Ort> = (0..180).map(|k| k as f32 * std::f32::consts::TAU / 180.).map(|w| b.welt([r(w) * w.sin(), r(w) * w.cos()])).collect();
            self.band(welt, &p, 0.16, farbe, true);
        } else {
            self.viereck(welt, b.ort, b.dreh, mass.map(|x| x + luft), farbe);
        }
    }
    /// A place one is meant to see from afar: a broad edge and a veil inside.
    /// Light rises from its edge and breathes, `hoch` metres.
    pub fn platz(&mut self, welt: &Welt, ort: Ort, dreh: f32, mass: [f32; 2], farbe: Color, hoch: f32) {
        let puls = 0.5 + 0.5 * (Time::singleton().get_ticks_msec() as f32 * 0.0032).sin();
        let mut rund = umlauf(ort, dreh, mass);
        rund.push(rund[0]);
        self.schleier(welt, &rund, hoch * (0.75 + 0.25 * puls), Color { a: farbe.a * (0.42 + 0.26 * puls), ..farbe });
        self.rahmen(welt, ort, dreh, mass, 0.34, farbe);
        let hauch = Color::from_rgba(farbe.r, farbe.g, farbe.b, farbe.a * (0.2 + 0.2 * puls));
        let n = (mass[1] / 1.).round().max(1.) as i32;
        let (s, c) = dreh.sin_cos();
        for k in 0..n {
            let z = ((k as f32 + 0.5) / n as f32 - 0.5) * mass[1];
            let p: Vec<Ort> = (0..=6).map(|i| (i as f32 / 6. - 0.5) * mass[0]).map(|x| [ort[0] + x * c + z * s, ort[1] - x * s + z * c]).collect();
            self.band(welt, &p, mass[1] / n as f32, hauch, false);
        }
    }
    fn rahmen(&mut self, welt: &Welt, ort: Ort, dreh: f32, mass: [f32; 2], breit: f32, farbe: Color) {
        self.band(welt, &umlauf(ort, dreh, mass), breit, farbe, true);
    }
    /// Finds the border anew when land was gained or lost, beside the game.
    pub fn vermessen(&mut self, welt: &Welt) {
        if let Some(neu) = self.vermesser.as_ref().and_then(|v| v.try_recv().ok()) {
            (self.grenze, self.vermesser) = (neu, None);
        }
        let gleich = self.grenze.0.len() == welt.land.gebiete.len() && self.grenze.0.iter().zip(&welt.land.gebiete).all(|(a, g)| *a == g.eigen);
        if gleich || self.vermesser.is_some() {
            return;
        }
        let land = welt.land.clone();
        let (hin, her) = channel();
        self.vermesser = Some(her);
        std::thread::spawn(move || hin.send((land.gebiete.iter().map(|g| g.eigen).collect(), umriss(&land))));
    }
    /// The rope around our land.
    pub fn grenze(&mut self, welt: &Welt, farbe: Color) {
        for s in self.grenze.1.clone() {
            let hauch = Color::from_rgba(farbe.r, farbe.g, farbe.b, farbe.a * 0.28);
            self.band(welt, &s, 1.1, hauch, false);
            self.band(welt, &s, 0.18, farbe, false);
            // Border stones, about every ten metres.
            let mut weg = 5.;
            for p in s.windows(2) {
                weg += regeln::abstand(p[0], p[1]);
                if weg > 10. && welt.land.y(p[1]) > 0.3 {
                    weg = 0.;
                    self.grenzstein(welt, p[1], (p[1][0] - p[0][0]).atan2(p[1][1] - p[0][1]));
                }
            }
        }
    }
    fn grenzstein(&mut self, welt: &Welt, o: Ort, dreh: f32) {
        let hell = welt.land.y(o);
        let (s, c) = dreh.sin_cos();
        let tag = 0.35 + 0.65 * (((welt.stunde() - 12.).abs() - 9.) / -3.).clamp(0., 1.);
        // Foot, shoulder and cap, wide to narrow.
        let ringe = [(0.20, -0.1), (0.17, 0.52), (0.10, 0.66)];
        for (nr, w) in ringe.windows(2).enumerate() {
            for k in 0..4 {
                let start = self.ort.len() as i32;
                let ecke = |k: usize, r: f32, h: f32| {
                    let (a, b) = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)][k % 4];
                    Vector3::new(o[0] + (a * c + b * s) * r, hell + h, o[1] + (b * c - a * s) * r)
                };
                self.ort.extend([ecke(k, w[0].0, w[0].1), ecke(k + 1, w[0].0, w[0].1), ecke(k + 1, w[1].0, w[1].1), ecke(k, w[1].0, w[1].1)]);
                let ton = ([0.62, 0.78, 0.92, 0.72][k] + 0.12 * nr as f32) * tag;
                self.farbe.extend([Color::from_rgb(0.86 * ton, 0.81 * ton, 0.72 * ton); 4]);
                self.index.extend([0, 1, 2, 0, 2, 3].map(|i| start + i));
            }
        }
        let start = self.ort.len() as i32;
        for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            self.ort.push(Vector3::new(o[0] + (a * c + b * s) * 0.10, hell + 0.66, o[1] + (b * c - a * s) * 0.10));
            self.farbe.push(Color::from_rgb(0.95 * tag, 0.90 * tag, 0.80 * tag));
        }
        self.index.extend([0, 1, 2, 0, 2, 3].map(|i| start + i));
    }
    /// Uploads what was drawn since the last picture.
    pub fn fertig(&mut self) {
        if self.index.is_empty() && self.leer {
            return;
        }
        self.mesh.clear_surfaces();
        self.leer = self.index.is_empty();
        if !self.leer {
            let mut f = VarArray::new();
            f.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
            f.set(ArrayType::VERTEX.ord() as usize, &PackedVector3Array::from(&self.ort[..]).to_variant());
            f.set(ArrayType::COLOR.ord() as usize, &PackedColorArray::from(&self.farbe[..]).to_variant());
            f.set(ArrayType::INDEX.ord() as usize, &PackedInt32Array::from(&self.index[..]).to_variant());
            self.mesh.add_surface_from_arrays(PrimitiveType::TRIANGLES, &f);
        }
        self.knoten.set_visible(!self.leer);
        self.ort.clear();
        self.farbe.clear();
        self.index.clear();
    }
}
/// Round the edge of a plot, six points a side.
fn umlauf(ort: Ort, dreh: f32, mass: [f32; 2]) -> Vec<Ort> {
    let (s, c) = dreh.sin_cos();
    let (w, t) = (mass[0] / 2., mass[1] / 2.);
    let ecken = [[-w, -t], [w, -t], [w, t], [-w, t]];
    (0..4)
        .flat_map(|i| (0..6).map(move |k| (i, k as f32 / 6.)))
        .map(|(i, f)| {
            let (a, b): ([f32; 2], [f32; 2]) = (ecken[i], ecken[(i + 1) % 4]);
            let q = [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f];
            [ort[0] + q[0] * c + q[1] * s, ort[1] - q[0] * s + q[1] * c]
        })
        .collect()
}
/// Where the border crosses the sides of a square it is drawn straight through.
fn umriss(land: &regeln::Land) -> Vec<Vec<Ort>> {
    let mut l = vec![];
    let hoch = |x: i32, z: i32| land.eigenes([x as f32 * 2., z as f32 * 2.]);
    let mut reihe: Vec<f32> = (-63..=63).map(|x| hoch(x, -63)).collect();
    for z in -63..63 {
        let naechste: Vec<f32> = (-63..=63).map(|x| hoch(x, z + 1)).collect();
        for x in -63..63 {
            let i = (x + 63) as usize;
            let ecken = [(x, z, reihe[i]), (x + 1, z, reihe[i + 1]), (x + 1, z + 1, naechste[i + 1]), (x, z + 1, naechste[i])];
            let mut punkte = vec![];
            for k in 0..4 {
                // The same end first from both squares, so that the ends meet.
                let (mut a, mut b) = (ecken[k], ecken[(k + 1) % 4]);
                if (a.2 > 0.) == (b.2 > 0.) {
                    continue;
                }
                if (b.0, b.1) < (a.0, a.1) {
                    std::mem::swap(&mut a, &mut b);
                }
                let t = a.2 / (a.2 - b.2);
                punkte.push([a.0 as f32 * 2. + (b.0 - a.0) as f32 * 2. * t, a.1 as f32 * 2. + (b.1 - a.1) as f32 * 2. * t]);
            }
            l.extend(punkte.chunks_exact(2).map(|p| [p[0], p[1]]));
        }
        reihe = naechste;
    }
    linien(l)
}
/// Joins the edges of the fields to long lines and rounds their steps off.
fn linien(kanten: Vec<[Ort; 2]>) -> Vec<Vec<Ort>> {
    let k = |p: Ort| ((p[0] * 64.).round() as i32, (p[1] * 64.).round() as i32);
    let mut an: std::collections::HashMap<(i32, i32), Vec<usize>> = Default::default();
    for (i, s) in kanten.iter().enumerate() {
        s.iter().for_each(|p| an.entry(k(*p)).or_default().push(i));
    }
    let mut frei = vec![true; kanten.len()];
    let mut alle = vec![];
    // Open ends first, what is left are circles.
    let mut anfang: Vec<(Ort, usize)> = kanten.iter().enumerate().flat_map(|(i, s)| s.map(|p| (p, i))).collect();
    anfang.sort_by_key(|(p, _)| (an[&k(*p)].len() == 2) as u8);
    for (p, i) in anfang {
        if !frei[i] {
            continue;
        }
        let (mut l, mut hier, mut naechste) = (vec![p], p, Some(i));
        while let Some(i) = naechste {
            frei[i] = false;
            hier = if k(kanten[i][0]) == k(hier) { kanten[i][1] } else { kanten[i][0] };
            l.push(hier);
            naechste = an[&k(hier)].iter().copied().find(|&j| frei[j]).filter(|_| an[&k(hier)].len() == 2);
        }
        let n = l.len();
        let rund = n > 3 && k(l[0]) == k(l[n - 1]);
        for _ in 0..6 {
            let alt = l.clone();
            for j in 0..n {
                let (a, b) = match j {
                    _ if (j == 0 || j == n - 1) && rund => (alt[n - 2], alt[1]),
                    _ if j == 0 || j == n - 1 => continue,
                    _ => (alt[j - 1], alt[j + 1]),
                };
                l[j] = [0, 1].map(|q| alt[j][q] * 0.5 + (a[q] + b[q]) * 0.25);
            }
        }
        alle.push(l);
    }
    alle
}
