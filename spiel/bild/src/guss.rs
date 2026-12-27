//! A bucket emptied at one go: the gush itself and the wet patch it leaves.
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::mesh::{ArrayCustomFormat, ArrayFormat, ArrayType, PrimitiveType};
use godot::classes::*;
use godot::obj::EngineBitfield;
use godot::prelude::*;
use regeln::Welt;
use regeln::leute::Haltung;

/// A burning roof is reached from this far, in metres.
const WEIT: f32 = 13.;
/// As long as anything of it is in the air.
const FLUG: f32 = 1.05;
const NASS: f32 = 0.4;
const TROCKNET: (f32, f32) = (25., 70.);

const NASSE_ERDE: Color = Color::from_rgb(0.04, 0.05, 0.06);

struct Fleck {
    bild: Gd<MeshInstance3D>,
    alter: f32,
    dicht: f32,
}
pub struct Guesse {
    wurzel: Gd<Node3D>,
    netz: Gd<ArrayMesh>,
    /// How long it is still in the air, and how long it has been.
    fliegt: Vec<(Gd<MeshInstance3D>, f32, f32)>,
    /// Where it burns right now.
    pub feuer: Vec<Vector3>,
    flecken: Vec<Fleck>,
    bild: crate::fleck::Sorte,
}
fn netz() -> Gd<ArrayMesh> {
    let mut ort = PackedVector3Array::new();
    let (mut uv, mut ecke) = (PackedVector2Array::new(), PackedVector2Array::new());
    let mut los = PackedColorArray::new();
    let mut art = PackedFloat32Array::new();
    let mut index = PackedInt32Array::new();
    let mut z = 7u32;
    let mut zahl = || {
        z = z.wrapping_mul(1664525).wrapping_add(1013904223);
        (z >> 8) as f32 / (1u32 << 24) as f32
    };
    let mut punkt = |u: Vector2, e: Vector2, c: Color, a: f32| {
        ort.push(Vector3::ZERO);
        uv.push(u);
        ecke.push(e);
        los.push(c);
        art.push(a);
    };
    let (quer, lang) = (14, 22);
    let mut n = 0;
    for blatt in 0..2 {
        for j in 0..=lang {
            for i in 0..=quer {
                let c = Color::from_rgba(zahl(), zahl(), zahl(), blatt as f32);
                // The second sheet a little narrower and behind the first.
                let (x, y) = (i as f32 / quer as f32, j as f32 / lang as f32);
                let u = if blatt == 0 { Vector2::new(x, y) } else { Vector2::new(0.16 + 0.62 * x, 0.12 + 0.88 * y) };
                punkt(u, Vector2::ZERO, c, 0.);
                if i < quer && j < lang {
                    let p = n + j * (quer + 1) + i;
                    let q = p + quer + 1;
                    index.extend([p, p + 1, q, p + 1, q + 1, q]);
                }
            }
        }
        n += (quer + 1) * (lang + 1);
    }
    for i in 0..210 {
        let u = Vector2::new(zahl(), zahl());
        let c = Color::from_rgba(zahl(), zahl(), zahl(), zahl());
        let art = if i < 140 { 1. } else { 2. };
        for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            punkt(u, Vector2::new(x, y), c, art);
        }
        index.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
        n += 4;
    }
    let mut felder = VarArray::new();
    felder.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    let mut setze = |k: ArrayType, v: Variant| felder.set(k.ord() as usize, &v);
    setze(ArrayType::VERTEX, ort.to_variant());
    setze(ArrayType::TEX_UV, uv.to_variant());
    setze(ArrayType::TEX_UV2, ecke.to_variant());
    setze(ArrayType::COLOR, los.to_variant());
    setze(ArrayType::CUSTOM0, art.to_variant());
    setze(ArrayType::INDEX, index.to_variant());
    let mut mesh = ArrayMesh::new_gd();
    let form = ArrayFormat::from_ord((ArrayCustomFormat::R_FLOAT.ord() as u64) << ArrayFormat::CUSTOM0_SHIFT.ord());
    mesh.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &felder).flags(form).done();
    let mut stoff = ShaderMaterial::new_gd();
    stoff.set_shader(&load::<Shader>("res://shader/schwall.gdshader"));
    mesh.surface_set_material(0, &stoff);
    mesh.set_custom_aabb(Aabb::new(Vector3::new(-1.5, -1.5, 0.), Vector3::new(3.5, 4., 4.5)));
    mesh
}
impl Guesse {
    pub fn neu(eltern: &mut Gd<Node3D>, bild: &Gd<ImageTexture>) -> Self {
        Self { wurzel: eltern.clone(), netz: netz(), fliegt: vec![], feuer: vec![], flecken: vec![], bild: crate::fleck::Sorte::neu(bild) }
    }
    pub fn wirf(&mut self, welt: &Welt, ort: Vector3, blick: f32) {
        let (s, c) = blick.sin_cos();
        let da = |vor: f32, quer: f32| [ort.x + vor * s + quer * c, ort.z + vor * c - quer * s];
        let vorn = |f: &Vector3| (f.x - ort.x) * s + (f.z - ort.z) * c;
        let weg = |f: &Vector3| Vector2::new(f.x - ort.x, f.z - ort.z).length();
        if let Some(f) = self.feuer.iter().filter(|f| vorn(f) > 0. && weg(f) < WEIT).min_by(|a, b| weg(a).total_cmp(&weg(b))) {
            self.wirf_hoch(ort, *f, weg(f));
            return;
        }
        // Whoever stands in the way gets it.
        let ziel = welt
            .leute
            .iter()
            .filter(|m| m.drin.is_none())
            .filter_map(|m| {
                let (x, z) = (m.ort[0] - ort.x, m.ort[1] - ort.z);
                let (vor, quer) = (x * s + z * c, x * c - z * s);
                (vor > 0.6 && vor < 2.4 && (quer - 0.1).abs() < 0.5).then_some((vor, matches!(m.haltung, Haltung::Liegen | Haltung::Nickerchen | Haltung::Sitzen | Haltung::Essen)))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let (wand, weit) = match ziel {
            Some((vor, false)) => (vor - 0.14, vor - 0.19),
            Some((vor, true)) => (9., vor),
            None => (9., 1.95),
        };
        let schwung = if wand < 9. { 1. } else { ((weit - 0.5) / 1.45).max(0.35) };
        let nass = da(weit, 0.12);
        let steigt = (welt.land.y(nass) - ort.y) / weit;
        let mut k = MeshInstance3D::new_alloc();
        k.set_mesh(&self.netz);
        k.set_transform(Transform3D::new(Basis::from_axis_angle(Vector3::UP, blick), ort));
        k.set_cast_shadows_setting(Wurf::OFF);
        k.set_instance_shader_parameter("wand", &wand.to_variant());
        k.set_instance_shader_parameter("schwung", &schwung.to_variant());
        k.set_instance_shader_parameter("steigt", &steigt.to_variant());
        self.wurzel.add_child(&k);
        self.fliegt.push((k, FLUG, 0.));
        for (o, gross, dicht, los) in [(nass, 1.75, 0.42, blick), (da(weit * 0.62, 0.02), 0.8, 0.27, blick + 2.)] {
            let wo = Transform3D::new(Basis::from_axis_angle(Vector3::UP, los), Vector3::new(o[0], welt.land.y(o), o[1]));
            // On the ground, not up the legs.
            let mut d = self.bild.lege(&mut self.wurzel, wo, Vector3::new(gross, 0.7, gross * 0.8), NASSE_ERDE, 0.4, 45.);
            d.set_visible(false);
            self.flecken.push(Fleck { bild: d, alter: 0., dicht });
        }
        while self.flecken.len() > 12 {
            self.flecken.remove(0).bild.queue_free();
        }
    }
    /// In a high arc onto the burning roof. The numbers are the means of `wurf` in the shader.
    fn wirf_hoch(&mut self, ort: Vector3, feuer: Vector3, weit: f32) {
        const UEBER: f32 = 0.7;
        let steigt = (19.6 * (feuer.y - ort.y - 0.86 + UEBER).max(0.3)).sqrt();
        let flug = steigt / 9.8 + (2. * UEBER / 9.8).sqrt();
        let mut k = MeshInstance3D::new_alloc();
        k.set_mesh(&self.netz);
        let blick = (feuer.x - ort.x).atan2(feuer.z - ort.z) - (0.55 * flug - 0.25).atan2(weit);
        k.set_transform(Transform3D::new(Basis::from_axis_angle(Vector3::UP, blick), ort));
        k.set_cast_shadows_setting(Wurf::OFF);
        k.set_custom_aabb(Aabb::new(Vector3::new(-3., -1., 0.), Vector3::new(6., feuer.y - ort.y + 4., weit + 3.)));
        k.set_instance_shader_parameter("wand", &(weit + 0.4).to_variant());
        k.set_instance_shader_parameter("schwung", &((weit - 0.5) / flug / 2.65).to_variant());
        k.set_instance_shader_parameter("hoch", &(steigt - 1.3).to_variant());
        self.wurzel.add_child(&k);
        self.fliegt.push((k, flug + 0.7, 0.));
    }
    pub fn zeige(&mut self, dt: f32) {
        self.fliegt.retain_mut(|(k, flug, zeit)| {
            *zeit += dt;
            k.set_instance_shader_parameter("zeit", &zeit.to_variant());
            if zeit > flug {
                k.queue_free();
            }
            zeit <= flug
        });
        self.flecken.retain_mut(|f| {
            f.alter += dt;
            let an = ((f.alter - NASS) / 0.35).clamp(0., 1.);
            let ab = ((TROCKNET.1 - f.alter) / (TROCKNET.1 - TROCKNET.0)).clamp(0., 1.);
            f.bild.set_visible(an > 0.);
            crate::fleck::faerbe(&mut f.bild, Color { a: f.dicht * an * ab, ..NASSE_ERDE });
            if ab <= 0. {
                f.bild.queue_free();
            }
            ab > 0.
        });
    }
}
