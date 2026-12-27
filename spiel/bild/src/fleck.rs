//! Stains, prints and cracks laid over what stands there already: a box, and what lies in it gets the picture from above.
//! Godot's own decals change only the colour before the sun falls on it, and our surfaces reckon the light of the sky themselves.
use godot::classes::{BoxMesh, MeshInstance3D, Shader, ShaderMaterial, Texture2D, geometry_instance_3d::ShadowCastingSetting};
use godot::classes::{Image, ImageTexture, image};
use godot::prelude::*;
use landschaft::Wetter;
use regeln::{Ort, Welt};

pub struct Sorte {
    netz: Gd<BoxMesh>,
    stoff: Gd<ShaderMaterial>,
}
impl Sorte {
    pub fn neu(bild: &Gd<impl Inherits<Texture2D>>) -> Self {
        let mut netz = BoxMesh::new_gd();
        netz.set_size(Vector3::ONE);
        let mut stoff = ShaderMaterial::new_gd();
        stoff.set_shader(&load::<Shader>("res://shader/fleck.gdshader"));
        stoff.set_shader_parameter("bild", &bild.to_variant());
        // Before water and smoke, which pass over it.
        stoff.set_render_priority(-20);
        Self { netz, stoff }
    }
    /// On trunks. All that grows is painted with the clear things, and later than what lies on the ground.
    pub fn auf_rinde(mut self) -> Self {
        self.stoff.set_render_priority(1);
        self
    }
    /// `ton`: what becomes of white ground, and how thick it lies. `steil`: from which slant on it no longer holds.
    pub fn lege(&self, eltern: &mut Gd<Node3D>, wo: Transform3D, gross: Vector3, ton: Color, steil: f32, fern: f32) -> Gd<MeshInstance3D> {
        let mut m = MeshInstance3D::new_alloc();
        m.set_mesh(&self.netz);
        m.set_material_override(&self.stoff);
        m.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        m.set_transform(Transform3D::new(wo.basis * Basis::from_scale(gross), wo.origin));
        m.set_instance_shader_parameter("steil", &steil.to_variant());
        m.set_instance_shader_parameter("fern", &fern.to_variant());
        faerbe(&mut m, ton);
        eltern.add_child(&m);
        m
    }
}
pub fn faerbe(m: &mut Gd<MeshInstance3D>, ton: Color) {
    m.set_instance_shader_parameter("ton", &Vector4::new(ton.r, ton.g, ton.b, ton.a).to_variant());
}
/// Flat on the ground here, turned like this, leaning with the slope over so many metres to each side.
pub fn liegt(welt: &Welt, o: Ort, dreh: f32, weit: f32) -> Transform3D {
    let y = |x: f32, z: f32| welt.boden_hoehe([o[0] + x, o[1] + z]);
    let oben = crate::formen::richtung(Vector3::new(y(-weit, 0.) - y(weit, 0.), 2. * weit, y(0., -weit) - y(0., weit)), Vector3::UP);
    // Beside a kerb or a bridge it would stand on edge.
    let oben = if oben.y > 0.75 { oben } else { Vector3::UP };
    let b = Basis::from_quaternion(Quaternion::from_rotation_arc(Vector3::UP, oben)) * Basis::from_axis_angle(Vector3::UP, dreh);
    Transform3D::new(b, Vector3::new(o[0], y(0., 0.), o[1]))
}

/// What is spilled. Another one: a line here and one in `STOFFE`.
#[derive(Clone, Copy, PartialEq)]
pub enum Stoff {
    Blut,
    Wasser,
    /// What drips from somebody on his way home.
    Tropfblut,
}
struct Sud {
    /// What becomes of the colour below: on grass, wood and earth, and on snow.
    ton: [f32; 3],
    im_schnee: [f32; 3],
    /// How much darker it is by the time it begins to dry away.
    dunkelt: f32,
    /// Seconds until it is there, and until it is dry: from, for how long.
    kommt: (f32, f32),
    geht: (f32, f32),
    /// So many times as fast in heavy rain, and under falling snow.
    wascht: f32,
    verschneit: f32,
    fern: f32,
    /// More of it at one time look like the floor of a butcher.
    zahl: usize,
}
const STOFFE: [Sud; 3] = [
    Sud { ton: [0.80, 0.05, 0.05], im_schnee: [0.70, 0.09, 0.0], dunkelt: 0.45, kommt: (0., 0.5), geht: (150., 90.), wascht: 5., verschneit: 4., fern: 55., zahl: 40 },
    Sud { ton: [0.04, 0.05, 0.06], im_schnee: [0.48, 0.56, 0.66], dunkelt: 0., kommt: (0.4, 0.35), geht: (25., 45.), wascht: 0.4, verschneit: 2., fern: 45., zahl: 12 },
    Sud { ton: [0.80, 0.05, 0.05], im_schnee: [0.70, 0.09, 0.0], dunkelt: 0.45, kommt: (0., 0.3), geht: (70., 60.), wascht: 5., verschneit: 4., fern: 35., zahl: 48 },
];
struct Fleck {
    bild: Gd<MeshInstance3D>,
    stoff: Stoff,
    alter: f32,
    dicht: f32,
}
pub struct Flecken {
    wurzel: Gd<Node3D>,
    alle: Vec<Fleck>,
    sorte: Sorte,
}
impl Flecken {
    pub fn neu(eltern: &Gd<Node3D>) -> Self {
        Self { wurzel: eltern.clone(), alle: vec![], sorte: Sorte::neu(&fleckbild()) }
    }
    /// `gross`: metres across and along. Into water it is gone at once.
    pub fn lege(&mut self, welt: &Welt, stoff: Stoff, o: Ort, gross: [f32; 2], dreh: f32, dicht: f32) {
        if welt.boden_hoehe(o) < 0.02 || welt.land.im_bach(o) {
            return;
        }
        let s = &STOFFE[stoff as usize];
        if self.alle.iter().filter(|f| f.stoff == stoff).count() >= s.zahl
            && let Some(i) = self.alle.iter().position(|f| f.stoff == stoff)
        {
            self.alle.remove(i).bild.queue_free();
        }
        // Thin: it lies on the ground, not on the legs and the chest of those above.
        let mut lage = liegt(welt, o, dreh, gross[0] * 0.4);
        lage.origin -= lage.basis.col_b() * 0.08;
        let bild = self.sorte.lege(&mut self.wurzel, lage, Vector3::new(gross[0], 0.3, gross[1]), Color::from_rgba(1., 1., 1., 0.), 0.4, s.fern);
        self.alle.push(Fleck { bild, stoff, alter: 0., dicht });
    }
    /// Time dries it, the rain takes it and the snow covers it. `fallend`: how much comes down just now.
    pub fn zeige(&mut self, wetter: Wetter, fallend: f32, blut: bool, dt: f32) {
        self.alle.retain_mut(|f| {
            let s = &STOFFE[f.stoff as usize];
            f.alter += dt * if f.alter < s.kommt.0 + s.kommt.1 { 1. } else { 1. + fallend * if wetter.schnee > 0.3 { s.verschneit } else { s.wascht } };
            let an = ((f.alter - s.kommt.0) / s.kommt.1).clamp(0., 1.);
            let ab = ((s.geht.0 + s.geht.1 - f.alter) / s.geht.1).clamp(0., 1.);
            let da = ab > 0. && (blut || f.stoff == Stoff::Wasser);
            if !da {
                f.bild.queue_free();
                return false;
            }
            f.bild.set_visible(an > 0.);
            let weiss = (wetter.schnee * 1.6 - 0.4).clamp(0., 1.);
            let alt = 1. - s.dunkelt * (f.alter / s.geht.0).min(1.);
            let [r, g, b] = [0, 1, 2].map(|k| s.ton[k] + (s.im_schnee[k] - s.ton[k]) * weiss).map(|t| t * alt);
            faerbe(&mut f.bild, Color::from_rgba(r, g, b, f.dicht * an * ab));
            true
        });
    }
}
/// An uneven stain with drops around it.
fn fleckbild() -> Gd<ImageTexture> {
    let n = 96usize;
    let mut d = PackedByteArray::new();
    d.resize(n * n * 4);
    let tropfen: Vec<(f32, f32, f32)> = (0..16)
        .map(|i| {
            let (w, r) = (i as f32 * 2.4, 0.5 + 0.38 * ((i * 7 % 11) as f32 / 11.));
            (r * w.sin(), r * w.cos(), 0.025 + 0.045 * ((i * 5 % 7) as f32 / 7.))
        })
        .collect();
    for (i, p) in d.as_mut_slice().chunks_exact_mut(4).enumerate() {
        let (x, y) = ((i % n) as f32 / 47.5 - 1., (i / n) as f32 / 47.5 - 1.);
        let w = x.atan2(y);
        let rand = 0.44 + 0.07 * (w * 3. + 1.).sin() + 0.05 * (w * 7.).cos() + 0.03 * (w * 13. + 2.).sin();
        let mut a = ((rand - x.hypot(y)) / 0.05).clamp(0., 1.);
        for t in &tropfen {
            a = a.max(((t.2 - (x - t.0).hypot(y - t.1)) / 0.02).clamp(0., 1.));
        }
        p.copy_from_slice(&[255, 255, 255, (235. * a) as u8]);
    }
    let mut b = Image::create_from_data(n as i32, n as i32, false, image::Format::RGBA8, &d).unwrap();
    b.generate_mipmaps();
    ImageTexture::create_from_image(&b).unwrap()
}
