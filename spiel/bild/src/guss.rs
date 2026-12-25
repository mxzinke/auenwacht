//! A bucket emptied at one go: the gush itself and the wet patch it leaves.
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::mesh::{ArrayCustomFormat, ArrayFormat, ArrayType, PrimitiveType};
use godot::classes::*;
use godot::obj::EngineBitfield;
use godot::prelude::*;
use regeln::Welt;
use regeln::leute::Haltung;

/// As long as anything of it is in the air.
const FLUG: f32 = 1.05;
const NASS: f32 = 0.4;
const TROCKNET: (f32, f32) = (25., 70.);

struct Fleck {
    bild: Gd<Decal>,
    alter: f32,
    dicht: f32,
}
pub struct Guesse {
    wurzel: Gd<Node3D>,
    netz: Gd<ArrayMesh>,
    fliegt: Vec<(Gd<MeshInstance3D>, f32)>,
    flecken: Vec<Fleck>,
    bild: Gd<ImageTexture>,
    glanz: Gd<ImageTexture>,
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
    pub fn neu(eltern: &mut Gd<Node3D>, bild: Gd<ImageTexture>) -> Self {
        // Wet earth and wet stone shine.
        let mut b = Image::create_empty(4, 4, false, image::Format::RGBA8).unwrap();
        b.fill(Color::from_rgba(1., 0.22, 0., 1.));
        let glanz = ImageTexture::create_from_image(&b).unwrap();
        Self { wurzel: eltern.clone(), netz: netz(), fliegt: vec![], flecken: vec![], bild, glanz }
    }
    pub fn wirf(&mut self, welt: &Welt, ort: Vector3, blick: f32) {
        let (s, c) = blick.sin_cos();
        let da = |vor: f32, quer: f32| [ort.x + vor * s + quer * c, ort.z + vor * c - quer * s];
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
        self.fliegt.push((k, 0.));
        for (o, gross, dicht, los) in [(nass, 1.75, 0.42, blick), (da(weit * 0.62, 0.02), 0.8, 0.27, blick + 2.)] {
            let mut d = Decal::new_alloc();
            d.set_texture(decal::DecalTexture::ALBEDO, &self.bild);
            d.set_texture(decal::DecalTexture::ORM, &self.glanz);
            d.set_size(Vector3::new(gross, 0.7, gross * 0.8));
            d.set_position(Vector3::new(o[0], welt.land.y(o), o[1]));
            d.set_rotation(Vector3::new(0., los, 0.));
            // On the ground, not up the legs.
            d.set_normal_fade(0.4);
            d.set_enable_distance_fade(true);
            d.set_distance_fade_begin(45.);
            d.set_visible(false);
            self.wurzel.add_child(&d);
            self.flecken.push(Fleck { bild: d, alter: 0., dicht });
        }
        while self.flecken.len() > 12 {
            self.flecken.remove(0).bild.queue_free();
        }
    }
    pub fn zeige(&mut self, dt: f32) {
        self.fliegt.retain_mut(|(k, zeit)| {
            *zeit += dt;
            k.set_instance_shader_parameter("zeit", &zeit.to_variant());
            if *zeit > FLUG {
                k.queue_free();
            }
            *zeit <= FLUG
        });
        self.flecken.retain_mut(|f| {
            f.alter += dt;
            let an = ((f.alter - NASS) / 0.35).clamp(0., 1.);
            let ab = ((TROCKNET.1 - f.alter) / (TROCKNET.1 - TROCKNET.0)).clamp(0., 1.);
            f.bild.set_visible(an > 0.);
            f.bild.set_modulate(Color::from_rgba(0.05, 0.05, 0.035, f.dicht * an * ab));
            if ab <= 0. {
                f.bild.queue_free();
            }
            ab > 0.
        });
    }
}
