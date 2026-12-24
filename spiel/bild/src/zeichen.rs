//! Lines on the ground: rings, borders, ways in the hand. They follow the hills.
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::*;
use godot::prelude::*;
use regeln::{Ort, Welt};

pub struct Zeichen {
    knoten: Gd<MeshInstance3D>,
    mesh: Gd<ArrayMesh>,
    ort: Vec<Vector3>,
    farbe: Vec<Color>,
    index: Vec<i32>,
    grenze: (Vec<bool>, Vec<Vec<Ort>>),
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
        Self { knoten, mesh, ort: vec![], farbe: vec![], index: vec![], grenze: (vec![], vec![]), leer: true }
    }
    fn band(&mut self, welt: &Welt, punkte: &[Ort], breit: f32, farbe: Color, zu: bool) {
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
    pub fn ring(&mut self, welt: &Welt, ort: Ort, r: f32, breit: f32, farbe: Color) {
        let n = (r * 5.).clamp(20., 160.) as usize;
        let p: Vec<Ort> = (0..n).map(|k| k as f32 / n as f32 * std::f32::consts::TAU).map(|w| [ort[0] + r * w.sin(), ort[1] + r * w.cos()]).collect();
        self.band(welt, &p, breit, farbe, true);
    }
    pub fn viereck(&mut self, welt: &Welt, ort: Ort, dreh: f32, mass: [f32; 2], farbe: Color) {
        self.rahmen(welt, ort, dreh, mass, 0.16, farbe);
    }
    /// A place one is meant to see from afar: a broad edge and a veil inside.
    pub fn platz(&mut self, welt: &Welt, ort: Ort, dreh: f32, mass: [f32; 2], farbe: Color) {
        self.rahmen(welt, ort, dreh, mass, 0.34, farbe);
        let hauch = Color::from_rgba(farbe.r, farbe.g, farbe.b, farbe.a * 0.28);
        let n = (mass[1] / 1.).round().max(1.) as i32;
        let (s, c) = dreh.sin_cos();
        for k in 0..n {
            let z = ((k as f32 + 0.5) / n as f32 - 0.5) * mass[1];
            let p: Vec<Ort> = (0..=6).map(|i| (i as f32 / 6. - 0.5) * mass[0]).map(|x| [ort[0] + x * c + z * s, ort[1] - x * s + z * c]).collect();
            self.band(welt, &p, mass[1] / n as f32, hauch, false);
        }
    }
    fn rahmen(&mut self, welt: &Welt, ort: Ort, dreh: f32, mass: [f32; 2], breit: f32, farbe: Color) {
        let (s, c) = dreh.sin_cos();
        let (w, t) = (mass[0] / 2., mass[1] / 2.);
        let ecken = [[-w, -t], [w, -t], [w, t], [-w, t]];
        let p: Vec<Ort> = (0..4)
            .flat_map(|i| (0..6).map(move |k| (i, k as f32 / 6.)))
            .map(|(i, f)| {
                let (a, b): ([f32; 2], [f32; 2]) = (ecken[i], ecken[(i + 1) % 4]);
                let q = [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f];
                [ort[0] + q[0] * c + q[1] * s, ort[1] - q[0] * s + q[1] * c]
            })
            .collect();
        self.band(welt, &p, breit, farbe, true);
    }
    /// The rope around our land.
    pub fn grenze(&mut self, welt: &Welt, farbe: Color) {
        let eigen: Vec<bool> = welt.land.gebiete.iter().map(|g| g.eigen).collect();
        if self.grenze.0 != eigen {
            let mut l = vec![];
            let mein = |x: i32, z: i32| {
                let o = [x as f32 * 2. + 1., z as f32 * 2. + 1.];
                eigen[welt.land.gebiet(o)] && !welt.land.nass(o)
            };
            for z in -63..63 {
                for x in -63..63 {
                    let m = mein(x, z);
                    let (a, b) = (x as f32 * 2. + 2., z as f32 * 2. + 2.);
                    if m != mein(x + 1, z) {
                        l.push([[a, b - 2.], [a, b]]);
                    }
                    if m != mein(x, z + 1) {
                        l.push([[a - 2., b], [a, b]]);
                    }
                }
            }
            self.grenze = (eigen, linien(l));
        }
        for s in self.grenze.1.clone() {
            self.band(welt, &s, 0.22, farbe, false);
        }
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
/// Joins the edges of the fields to long lines and rounds their steps off.
fn linien(kanten: Vec<[Ort; 2]>) -> Vec<Vec<Ort>> {
    let k = |p: Ort| (p[0] as i32, p[1] as i32);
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
