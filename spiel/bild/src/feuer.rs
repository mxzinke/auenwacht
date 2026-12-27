//! Whatever burns in the open or in a hearth: flames with sparks (flamme.gdshader) and the embers under them (glut.gdshader).
//! A new kind of fire is one line in `ARTEN`.
use crate::formen::sicht;
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::mesh::{ArrayCustomFormat, ArrayFormat, ArrayType, PrimitiveType};
use godot::classes::*;
use godot::obj::EngineBitfield;
use godot::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Brennt {
    /// Oven, kettle and forge.
    Herd,
    /// Under the pot of a camp, or in the middle of a feast.
    Lager,
    Korb,
    Fackel,
    /// The great fire of midsummer.
    Gross,
    /// One of the places where a roof burns.
    Dach,
}
struct Art {
    was: Brennt,
    zungen: usize,
    /// How far its feet stand from the middle, along and across.
    weit: [f32; 2],
    /// How high and how broad the largest tongue is. In the middle it is `mitte` times as high.
    hoch: f32,
    breit: f32,
    mitte: f32,
    /// How much higher the middle one stands than those at the rim: up the poles that lean together.
    steil: f32,
    funken: usize,
    /// How much of wind and rain gets to it, and how far it leans with what it sits on.
    frei: f32,
    neigt: f32,
    /// How far it is seen.
    bis: f32,
    /// How large the bed of embers under it is: along, up, across. The shape itself is 1.04 by 0.11 by 0.34 m.
    bett: Option<[f32; 3]>,
}
#[rustfmt::skip]
const ARTEN: [Art; 6] = [
    Art { was: Brennt::Herd,   zungen: 7,  weit: [0.36, 0.10], hoch: 0.34, breit: 0.12, mitte: 1.2, steil: 0.,   funken: 0,  frei: 0.,  neigt: 0., bis: 60.,  bett: Some([1., 1.2, 1.]) },
    Art { was: Brennt::Lager,  zungen: 13, weit: [0.30, 0.30], hoch: 0.80, breit: 0.17, mitte: 0.6, steil: 0.,   funken: 10, frei: 1.,  neigt: 0., bis: 120., bett: Some([0.66, 1.7, 2.0]) },
    Art { was: Brennt::Korb,   zungen: 8,  weit: [0.13, 0.13], hoch: 0.70, breit: 0.15, mitte: 1.2, steil: 0.,   funken: 7,  frei: 1.,  neigt: 0., bis: 120., bett: Some([0.28, 0.9, 0.85]) },
    Art { was: Brennt::Fackel, zungen: 5,  weit: [0.03, 0.03], hoch: 0.36, breit: 0.09, mitte: 1.2, steil: 0.,   funken: 5,  frei: 1.,  neigt: 1., bis: 160., bett: None },
    Art { was: Brennt::Gross,  zungen: 26, weit: [0.62, 0.62], hoch: 2.60, breit: 0.42, mitte: 1.4, steil: 1.25, funken: 34, frei: 1.,  neigt: 0., bis: 260., bett: Some([1.25, 1.9, 3.8]) },
    Art { was: Brennt::Dach,   zungen: 8,  weit: [0.60, 0.50], hoch: 1.65, breit: 0.31, mitte: 1.5, steil: 0.,   funken: 9,  frei: 1.,  neigt: 0., bis: 320., bett: None },
];
/// Steps a tongue is bent in.
const STUFEN: usize = 5;

fn netz(a: &Art, stoff: &Gd<ShaderMaterial>) -> Gd<ArrayMesh> {
    let (mut ort, mut uv, mut rang) = (PackedVector3Array::new(), PackedVector2Array::new(), PackedVector2Array::new());
    let (mut werte, mut index) = (PackedFloat32Array::new(), PackedInt32Array::new());
    for i in 0..a.zungen + a.funken {
        let funke = i >= a.zungen;
        let k = if funke { i - a.zungen } else { i } as f32;
        let n = if funke { a.funken } else { a.zungen } as f32;
        // Spread like the seeds of a sunflower, the first in the middle.
        let (r, w) = ((k / n).sqrt(), k * 2.399);
        let nr = (0.37 + (i as f32) * 0.618).fract();
        let fuss = Vector3::new(a.weit[0] * r * w.cos(), a.steil * (1. - r), a.weit[1] * r * w.sin());
        let hoch = a.hoch * if funke { 1.5 } else { (a.mitte + (1. - a.mitte) * r) * (0.62 + 0.38 * nr) };
        let breit = if funke { 0.006 + 0.0025 * a.hoch } else { a.breit * (0.75 + 0.5 * nr) };
        let stufen = if funke { 1 } else { STUFEN };
        let erste = ort.len() as i32;
        for s in 0..=stufen {
            for x in [-1., 1.] {
                ort.push(fuss);
                uv.push(Vector2::new(x, s as f32 / stufen as f32));
                rang.push(Vector2::new(r, 0.));
                werte.extend([nr, hoch, breit, f32::from(funke)]);
            }
        }
        for s in 0..stufen as i32 {
            let e = erste + 2 * s;
            index.extend([e, e + 1, e + 2, e + 1, e + 3, e + 2]);
        }
    }
    let mut felder = VarArray::new();
    felder.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    let mut setze = |k: ArrayType, v: Variant| felder.set(k.ord() as usize, &v);
    setze(ArrayType::VERTEX, ort.to_variant());
    setze(ArrayType::TEX_UV, uv.to_variant());
    setze(ArrayType::TEX_UV2, rang.to_variant());
    setze(ArrayType::CUSTOM0, werte.to_variant());
    setze(ArrayType::INDEX, index.to_variant());
    let mut mesh = ArrayMesh::new_gd();
    let form = ArrayFormat::from_ord((ArrayCustomFormat::RGBA_FLOAT.ord() as u64) << ArrayFormat::CUSTOM0_SHIFT.ord());
    mesh.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &felder).flags(form).done();
    mesh.surface_set_material(0, stoff);
    // As far as a storm carries the sparks.
    let w = a.weit[0] + a.hoch + 1.5 * a.frei;
    mesh.set_custom_aabb(Aabb::new(Vector3::new(-w, -0.2, -w), Vector3::new(2. * w, 2.6 * a.hoch + a.steil + 0.4, 2. * w)));
    mesh
}

/// Shapes and materials, once for all fires of one keeper.
pub struct Vorrat {
    flamme: Gd<ShaderMaterial>,
    glut: Gd<ShaderMaterial>,
    netze: [Option<Gd<ArrayMesh>>; ARTEN.len()],
    fleck: crate::fleck::Sorte,
    glutbett: Option<Gd<ArrayMesh>>,
}
/// The embers of an oven lie in a strip. Stretched to a wide round bed they would be slabs, so several strips lie side by side.
fn rund(form: &Gd<Mesh>, breit: f32) -> Gd<ArrayMesh> {
    let n = breit.ceil();
    let mut s = SurfaceTool::new_gd();
    for i in 0..n as i32 {
        let u = (i as f32 + 0.5) / n * 2. - 1.;
        let wo = Basis::from_scale(Vector3::new((1. - u * u).sqrt(), 1.2 - 0.5 * u.abs(), 1.25 / n));
        let dreh = Basis::from_axis_angle(Vector3::UP, std::f32::consts::PI * (i % 2) as f32);
        s.append_from(form, 0, Transform3D::new(wo * dreh, Vector3::new(0.03 * (i as f32 * 2.7).sin(), 0., 0.17 * u)));
    }
    s.commit().unwrap_or_default()
}
/// Scorched ground: soot in the middle, singed in rags at the rim.
fn brandfleck() -> Gd<ImageTexture> {
    let n = 96usize;
    let mut d = PackedByteArray::new();
    d.resize(n * n * 4);
    for (i, p) in d.as_mut_slice().chunks_exact_mut(4).enumerate() {
        let (x, y) = ((i % n) as f32 / 47.5 - 1., (i / n) as f32 / 47.5 - 1.);
        let grob = crate::haeuser::schlieren(x * 0.5 + 0.5, y * 0.5 + 0.5);
        let a = ((0.98 - x.hypot(y) + 0.8 * (grob - 0.5)) / 0.5).clamp(0., 1.) * ((1. - x.hypot(y)) * 8.).clamp(0., 1.);
        p.copy_from_slice(&[255, 255, 255, (255. * a * a * (3. - 2. * a)) as u8]);
    }
    let mut b = Image::create_from_data(n as i32, n as i32, false, image::Format::RGBA8, &d).unwrap();
    b.generate_mipmaps();
    ImageTexture::create_from_image(&b).unwrap()
}
const RUSS: Color = Color::from_rgb(0.17, 0.14, 0.125);
impl Vorrat {
    pub fn neu() -> Self {
        let stoff = |name: &str| {
            let mut m = ShaderMaterial::new_gd();
            m.set_shader(&load::<Shader>(&format!("res://shader/{name}.gdshader")));
            m
        };
        let mut flamme = stoff("flamme");
        flamme.set_shader_parameter("rausch", &crate::haeuser::rausch().to_variant());
        // Over the smoke that comes out of it.
        flamme.set_render_priority(2);
        Self { flamme, glut: stoff("glut"), netze: Default::default(), fleck: crate::fleck::Sorte::neu(&brandfleck()), glutbett: None }
    }
    /// The ground a fire has burnt black, and the snow it has melted.
    pub fn brandstelle(&self, k: &mut Gd<Node3D>, wo: Transform3D, gross: f32) -> Gd<MeshInstance3D> {
        self.fleck.lege(k, wo, Vector3::new(gross, 0.9, gross), RUSS, 0., 90.)
    }
    /// Out at first. `mass`: how much the bed is stretched to fit what it lies in.
    pub fn lege(&mut self, k: &mut Gd<Node3D>, was: Brennt, ort: Vector3, mass: Vector3) -> Feuer {
        let i = ARTEN.iter().position(|a| a.was == was).unwrap_or(0);
        let a = &ARTEN[i];
        let bett = a.bett.and_then(|[x, y, z]| {
            let mut m = MeshInstance3D::new_alloc();
            let form = crate::haeuser::geraet("brotglut")?;
            m.set_mesh(&if z > 3. { self.glutbett.get_or_insert_with(|| rund(&form, z)).clone().upcast() } else { form });
            m.set_material_override(&self.glut);
            m.set_transform(Transform3D::new(Basis::from_scale(Vector3::new(x, y, z) * mass), ort));
            m.set_cast_shadows_setting(Wurf::OFF);
            m.set_instance_shader_parameter("glut", &0f32.to_variant());
            sicht(&m, 0., a.bis);
            k.add_child(&m);
            Some(m)
        });
        let mut lohe = MeshInstance3D::new_alloc();
        lohe.set_mesh(&*self.netze[i].get_or_insert_with(|| netz(a, &self.flamme)));
        lohe.set_position(ort + Vector3::UP * if bett.is_some() { 0.03 } else { 0. });
        lohe.set_cast_shadows_setting(Wurf::OFF);
        lohe.set_visible(false);
        sicht(&lohe, 0., a.bis);
        k.add_child(&lohe);
        Feuer { bett, lohe, stand: [0.; 2], art: Vector2::new(a.frei, a.neigt) }
    }
}
pub struct Feuer {
    bett: Option<Gd<MeshInstance3D>>,
    pub lohe: Gd<MeshInstance3D>,
    /// What is drawn right now: flames, embers.
    stand: [f32; 2],
    art: Vector2,
}
impl Feuer {
    pub fn zeige(&mut self, lohe: f32, glut: f32) {
        if self.stand[0] != lohe {
            self.stand[0] = lohe;
            self.lohe.set_visible(lohe > 0.01);
            self.lohe.set_instance_shader_parameter("lohe", &Vector3::new(lohe, self.art.x, self.art.y).to_variant());
        }
        if self.stand[1] != glut
            && let Some(b) = &mut self.bett
        {
            self.stand[1] = glut;
            b.set_instance_shader_parameter("glut", &glut.to_variant());
        }
    }
    /// Neither under fresh wood nor on ashes that somebody has begun to carry away.
    pub fn kohle(&mut self, da: bool) {
        if let Some(b) = self.bett.as_mut().filter(|b| b.is_visible() != da) {
            b.set_visible(da);
        }
    }
}
/// Grass grows over a burnt place: 1 fresh, 0 gone.
pub fn verblasst(m: &mut Gd<MeshInstance3D>, dicht: f32) {
    crate::fleck::faerbe(m, Color { a: dicht, ..RUSS });
}
/// How bright its light is just now, around 1. `wo` keeps two fires from beating in step.
pub fn flackern(zeit: f32, wo: f32) -> f32 {
    let t = zeit + wo * 1.7;
    1. + 0.09 * (t * 9.7).sin() * (t * 5.3 + 1.).sin() + 0.08 * (t * 7.3).sin() + 0.05 * (t * 23.1).sin()
}
