//! What moves on the maypole: the wreath turns with the dancers and sways, the green top gives way to the wind, and eight long
//! ribbons run into the hands of those who dance (regeln/src/reigen.rs). The pole itself is a piece of the feast like all others.
use crate::aufbau::Aufbauten;
use crate::formen::{Stoffe, netz, richtung, sicht};
use crate::leute::Leute;
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::mesh::{ArrayType as A, PrimitiveType};
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::*;
use godot::prelude::*;
use regeln::Welt;
use regeln::fest::{Aufbau, Festding};
use regeln::reigen::BAENDER;
use std::collections::HashMap;
use std::f32::consts::TAU;
use zimmerei::{MAIGRUEN, MAIKRANZ, MAIRUND, SEIDE, Zier};

/// Height and breadth of the green that was left at the top.
const WIPFEL: [f32; 2] = [2.2, 0.28];
/// From here on one sees neither needles nor folds.
const NAH: f32 = 46.;
const WEIT: f32 = 170.;
/// How fast a ribbon is taken or let go, and how fast it drops, in parts a second.
const GRIFF: f32 = 2.2;
const FALL: f32 = 0.9;

struct Steht {
    kranz: Gd<Node3D>,
    teile: Vec<Gd<MeshInstance3D>>,
    wipfel: Gd<MeshInstance3D>,
    knoten: Gd<MultiMeshInstance3D>,
    baender: Gd<MultiMesh>,
    /// How firmly each ribbon is held, and where the hand was.
    griff: [(f32, Vector3); BAENDER as usize],
    faellt: f32,
    fortschritt: f32,
    /// How far wreath and top lean.
    neigt: Vector2,
    zeit: f32,
}
/// Flowers for the tables, green for the stage: they come when that stands and go before it is taken down.
const GRUENT: f32 = 0.45;
const TISCHHOCH: f32 = 1.087;
#[derive(Default)]
pub struct Maibaum {
    da: Option<Steht>,
    /// By piece of the feast: near, far, shadow, and how much of it is there.
    gruen: HashMap<usize, ([Gd<MeshInstance3D>; 3], f32)>,
    formen: HashMap<u8, [Gd<ArrayMesh>; 2]>,
    /// Has looked at the valley before.
    lief: bool,
}
/// A strip of cloth, one by one: the shader lays it from the wreath into the hand.
fn streifen() -> Gd<ArrayMesh> {
    const N: i32 = 22;
    let mut orte = PackedVector3Array::new();
    let mut ecken = PackedVector2Array::new();
    let mut kanten = PackedInt32Array::new();
    for j in 0..=N {
        for x in [0., 1.] {
            let t = j as f32 / N as f32;
            orte.push(Vector3::new(x - 0.5, -t, 0.));
            ecken.push(Vector2::new(x, t));
        }
        if j < N {
            [0, 1, 2, 1, 3, 2].iter().for_each(|k| kanten.push(j * 2 + k));
        }
    }
    let mut daten = VarArray::new();
    daten.resize(A::MAX.ord() as usize, &Variant::nil());
    let normale = PackedVector3Array::from(vec![Vector3::BACK; orte.len()]);
    daten.set(A::VERTEX.ord() as usize, &orte.to_variant());
    daten.set(A::NORMAL.ord() as usize, &normale.to_variant());
    daten.set(A::TEX_UV.ord() as usize, &ecken.to_variant());
    daten.set(A::INDEX.ord() as usize, &kanten.to_variant());
    let mut m = ArrayMesh::new_gd();
    m.add_surface_from_arrays(PrimitiveType::TRIANGLES, &daten);
    let mut stoff = ShaderMaterial::new_gd();
    stoff.set_shader(&load::<Shader>("res://shader/maiband.gdshader"));
    m.surface_set_material(0, &stoff);
    m
}
impl Steht {
    fn neu(eltern: &mut Gd<Node3D>, stoffe: &Stoffe) -> Self {
        let bau = zimmerei::ziere(Zier::Maikranz, 0);
        let [nah, fern] = [&bau.nah, &bau.fern].map(|n| netz(n, stoffe));
        let mut kranz = Node3D::new_alloc();
        kranz.set_name("Maikranz");
        let mut teile: Vec<_> = [(&nah, 0., NAH, Wurf::OFF), (&fern, NAH, WEIT, Wurf::OFF), (&fern, 0., 90., Wurf::SHADOWS_ONLY)]
            .into_iter()
            .map(|(form, von, bis, wurf)| {
                let mut m = MeshInstance3D::new_alloc();
                m.set_mesh(form);
                m.set_cast_shadows_setting(wurf);
                sicht(&m, von, bis);
                kranz.add_child(&m);
                m
            })
            .collect();
        crate::formen::eine_mitte(&mut teile[..2]);
        let mut wipfel = MeshInstance3D::new_alloc();
        wipfel.set_mesh(&landschaft::festtanne(WIPFEL[0], WIPFEL[1]));
        wipfel.set_cast_shadows_setting(Wurf::ON);
        // Cut and tied to a pole: it does not sway by itself like one with roots.
        wipfel.set_instance_shader_parameter("liegt", &Vector4::new(1., 0., 0., 0.).to_variant());
        sicht(&wipfel, 0., WEIT);
        let mut baender = MultiMesh::new_gd();
        baender.set_transform_format(TransformFormat::TRANSFORM_3D);
        baender.set_use_colors(true);
        baender.set_use_custom_data(true);
        baender.set_mesh(&streifen());
        baender.set_instance_count(BAENDER as i32);
        for nr in 0..BAENDER as usize {
            let c = SEIDE[(nr + 1) % 4] * 0.4;
            baender.set_instance_color(nr as i32, Color::from_rgb(c.0, c.1, c.2));
        }
        let mut knoten = MultiMeshInstance3D::new_alloc();
        knoten.set_multimesh(&baender);
        knoten.set_cast_shadows_setting(Wurf::ON);
        knoten.set_custom_aabb(Aabb::new(Vector3::new(-6., -6., -6.), Vector3::new(12., 8., 12.)));
        sicht(&knoten, 0., 110.);
        for k in [kranz.clone().upcast::<Node3D>(), wipfel.clone().upcast(), knoten.clone().upcast()] {
            eltern.add_child(&k);
        }
        Self { kranz, teile, wipfel, knoten, baender, griff: Default::default(), faellt: 0., fortschritt: 0., neigt: Vector2::ZERO, zeit: 0. }
    }
    fn weg(mut self) {
        self.kranz.queue_free();
        self.wipfel.queue_free();
        self.knoten.queue_free();
    }
    fn stelle(&mut self, welt: &Welt, a: &Aufbau, mast: Transform3D, wind: Vector2, leute: &Leute, dt: f32) {
        self.zeit += dt;
        let steht = a.stand >= 0.985;
        let (bis, t) = (crate::festplatz::teil(a), self.zeit);
        // Whoever comes to a pole that stands finds it hung.
        let k = if t <= dt { f32::MAX } else { dt };
        self.fortschritt += (bis - self.fortschritt).clamp(-k, k);
        self.faellt += (f32::from(steht) - self.faellt).clamp(-3. * k, FALL * k);
        for m in &mut self.teile {
            m.set_instance_shader_parameter("fortschritt", &self.fortschritt.to_variant());
        }
        self.wipfel.set_visible(self.fortschritt > 0.6);
        // It hangs by four ropes and gives way in a gust, a little late.
        let schwung = Vector2::new((t * 1.7).sin(), (t * 1.3 + 1.).sin()) * 0.25 * wind.length();
        self.neigt = self.neigt.lerp((wind + schwung).limit_length(Some(2.6)), 1. - (-2. * dt).exp());
        let kippt = |g: f32| {
            let l = self.neigt.length();
            let achse = richtung(mast.basis.transposed() * Vector3::new(self.neigt.y, 0., -self.neigt.x), Vector3::RIGHT);
            Basis::from_axis_angle(achse, l * g)
        };
        let pendelt = 0.05 * wind.length().min(2.) * (t * 0.37).sin();
        let dreh = Basis::from_axis_angle(Vector3::UP, a.bandwinkel(0) - a.dreh + pendelt);
        let am = |h: f32, b: Basis| mast * Transform3D::new(b, Vector3::UP * h);
        let kranz = am(MAIKRANZ, kippt(0.022) * dreh);
        self.kranz.set_transform(kranz);
        self.wipfel.set_transform(am(MAIGRUEN, kippt(0.035)));
        self.knoten.set_visible(self.faellt > 0.02);
        if !self.knoten.is_visible() {
            return;
        }
        self.knoten.set_position(mast.origin + Vector3::UP * MAIKRANZ);
        self.knoten.set_instance_shader_parameter("faellt", &self.faellt.to_variant());
        for nr in 0..BAENDER {
            let w = nr as f32 / BAENDER as f32 * TAU;
            let oben = kranz * Vector3::new(MAIRUND * w.sin(), -0.06, MAIRUND * w.cos());
            let faust = welt.leute.iter().find(|m| m.am_band() == Some(nr)).and_then(|m| leute.knochen(m.id, "fingers_l"));
            let (g, hand) = &mut self.griff[nr as usize];
            match faust {
                Some(f) => {
                    *hand = f.origin;
                    *g = (*g + GRIFF * dt).min(1.);
                }
                None => *g = (*g - GRIFF * dt).max(0.),
            }
            let (v, s) = (*hand - oben, *g * *g * (3. - 2. * *g));
            self.baender.set_instance_transform(nr as i32, Transform3D::new(Basis::IDENTITY, oben - self.knoten.get_position()));
            self.baender.set_instance_custom_data(nr as i32, Color::from_rgba(v.x, v.y, v.z, s));
        }
    }
}
impl Maibaum {
    /// What else there is in May.
    fn gruene(&mut self, welt: &Welt, eltern: &mut Gd<Node3D>, stoffe: &Stoffe, aufbau: &Aufbauten, dt: f32) {
        let dinge = welt.feier.as_ref().filter(|f| f.dinge.iter().any(|a| a.was == Festding::Maibaum)).map_or(&[][..], |f| &f.dinge);
        for (k, a) in dinge.iter().enumerate().filter(|(_, a)| a.fertig()) {
            let (bau, hoch, nah): (fn() -> zimmerei::Bau, _, _) = match a.was {
                Festding::Tisch => (zimmerei::maistrauss, TISCHHOCH, 24.),
                Festding::Buehne => (zimmerei::maibuehne, 0., NAH),
                _ => continue,
            };
            let Some(lage) = aufbau.fest(k).filter(|_| !self.gruen.contains_key(&k)) else { continue };
            let formen = self.formen.entry(a.was as u8).or_insert_with(|| {
                let b = bau();
                [&b.nah, &b.fern].map(|n| netz(n, stoffe))
            });
            // The coarse one throws the shadow.
            let teile = [(0, 0., nah, Wurf::OFF), (1, nah, WEIT, Wurf::OFF), (1, 0., 90., Wurf::SHADOWS_ONLY)].map(|(i, von, bis, wurf)| {
                let mut m = MeshInstance3D::new_alloc();
                m.set_mesh(&formen[i]);
                m.set_transform(lage * Transform3D::new(Basis::IDENTITY, Vector3::UP * hoch));
                m.set_cast_shadows_setting(wurf);
                sicht(&m, von, bis);
                eltern.add_child(&m);
                m
            });
            // Found standing, it is green already.
            self.gruen.insert(k, (teile, if self.lief { 0. } else { 1. }));
        }
        self.lief = true;
        self.gruen.retain(|k, (teile, da)| {
            let bleibt = dinge.get(*k).is_some_and(Aufbau::fertig);
            *da = (*da + if bleibt { GRUENT } else { -2. * GRUENT } * dt).min(1.);
            for m in teile.iter_mut() {
                m.set_instance_shader_parameter("fortschritt", &da.to_variant());
                if *da < 0. {
                    m.queue_free();
                }
            }
            *da >= 0.
        });
    }
    pub fn zeige(&mut self, welt: &Welt, eltern: &mut Gd<Node3D>, stoffe: &Stoffe, aufbau: &Aufbauten, leute: &Leute, natur: &landschaft::Landschaft, dt: f32) {
        self.gruene(welt, eltern, stoffe, aufbau, dt);
        let baum = welt.feier.iter().flat_map(|f| &f.dinge).enumerate().find(|(_, a)| a.was == Festding::Maibaum && a.stand > 0.3);
        let Some((a, mast)) = baum.and_then(|(k, a)| Some((a, aufbau.fest(k)?))) else {
            if let Some(s) = self.da.take() {
                s.weg();
            }
            return;
        };
        let [x, z] = natur.wetter().wind;
        let wind = Vector2::new(x, z) * (natur.brise(a.ort) / x.hypot(z).max(0.05));
        self.da.get_or_insert_with(|| Steht::neu(eltern, stoffe)).stelle(welt, a, mast, wind, leute, dt);
    }
}
