//! The glow around lit windows and lanterns: all of them in one draw, wherever in the valley they hang.
use crate::formen::Stoffe;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{ArrayMesh, MeshInstance3D, MultiMesh, MultiMeshInstance3D, QuadMesh, geometry_instance_3d::ShadowCastingSetting as Wurf};
use godot::prelude::*;
use std::cell::RefCell;

/// Where a mesh keeps its glows: middle, outward direction (its length counts for a lantern: how large the glow is), step of building, number of the window. Eight numbers each.
const MERKE: &str = "schein";
const JE: usize = 8;
/// Stands for the number: not a window but a lantern, it shines to all sides.
pub const LATERNE: f32 = -1.;

pub struct Fleck {
    pub mitte: Vector3,
    pub aussen: Vector3,
    pub folge: f32,
    /// See `formen::fensterlicht`.
    pub los: f32,
}
pub fn zahlen(f: &[Fleck]) -> Vec<f32> {
    f.iter().flat_map(|f| [f.mitte.x, f.mitte.y, f.mitte.z, f.aussen.x, f.aussen.y, f.aussen.z, f.folge, f.los]).collect()
}
pub fn merke(mesh: &mut Gd<ArrayMesh>, zahlen: &[f32]) {
    if !zahlen.is_empty() {
        mesh.set_meta(MERKE, &PackedFloat32Array::from(zahlen).to_variant());
    }
}
struct Quelle {
    knoten: Gd<MeshInstance3D>,
    flecken: Vec<f32>,
    bis: f32,
    /// What it gave when it was last looked at, nothing while dark.
    zahlen: Vec<f32>,
}
thread_local! {
    static QUELLEN: RefCell<Vec<Quelle>> = const { RefCell::new(vec![]) };
    /// Whose light has changed since the last picture.
    static NEU: RefCell<Vec<InstanceId>> = const { RefCell::new(vec![]) };
}
/// Something with windows has been put up. It glows once its `licht` is on. `bis`: how far it is seen, 0 for ever.
pub fn dazu(knoten: &Gd<MeshInstance3D>, bis: f32) {
    let Some(mesh) = knoten.get_mesh().filter(|m| m.has_meta(MERKE)) else { return };
    let Ok(z) = mesh.get_meta(MERKE).try_to::<PackedFloat32Array>() else { return };
    QUELLEN.with(|q| q.borrow_mut().push(Quelle { knoten: knoten.clone(), flecken: z.to_vec(), bis, zahlen: vec![] }));
    neu(knoten);
}
/// `licht` or `fortschritt` of something that glows has changed.
pub fn neu(knoten: &Gd<MeshInstance3D>) {
    NEU.with(|n| n.borrow_mut().push(knoten.instance_id()));
}
/// The sixteen numbers of one glow: three rows of its place, then lantern, light and how far it is seen.
fn fleck(wo: &Transform3D, f: &[f32], licht: f32, bis: f32) -> [f32; 16] {
    let (mitte, aussen, laterne) = (Vector3::new(f[0], f[1], f[2]), Vector3::new(f[3], f[4], f[5]), f[7] == LATERNE);
    // A lantern turns its glow to the eye, see schein.gdshader.
    let r = if laterne { 0.86 * aussen.length() } else { 1.45 };
    let (x, y, z) = (wo.basis * (Vector3::UP.cross(aussen) * r), wo.basis * (Vector3::UP * r), wo.basis * aussen);
    let o = *wo * if laterne { mitte } else { mitte + aussen * 0.14 };
    [x.x, y.x, z.x, o.x, x.y, y.y, z.y, o.y, x.z, y.z, z.z, o.z, f32::from(laterne), licht, if bis > 0. { bis } else { 1e9 }, 0.]
}
pub struct Schein {
    knoten: Gd<MultiMeshInstance3D>,
    netz: Gd<MultiMesh>,
    platz: usize,
}
impl Schein {
    pub fn neu(wurzel: &mut Gd<Node3D>, stoffe: &Stoffe) -> Self {
        let mut tafel = QuadMesh::new_gd();
        tafel.set_size(Vector2::new(2., 2.));
        tafel.set_material(&stoffe.schein);
        let mut netz = MultiMesh::new_gd();
        netz.set_transform_format(TransformFormat::TRANSFORM_3D);
        netz.set_use_custom_data(true);
        netz.set_mesh(&tafel);
        let mut knoten = MultiMeshInstance3D::new_alloc();
        knoten.set_name("Schein");
        knoten.set_multimesh(&netz);
        knoten.set_cast_shadows_setting(Wurf::OFF);
        // They hang all over the valley, one box around them would always be in sight anyway.
        knoten.set_custom_aabb(Aabb::new(Vector3::new(-600., -100., -600.), Vector3::new(1200., 300., 1200.)));
        knoten.set_visible(false);
        wurzel.add_child(&knoten);
        Self { knoten, netz, platz: 0 }
    }
    /// Once a picture, after everybody has set their lights.
    pub fn zeige(&mut self) {
        QUELLEN.with(|q| {
            let q = &mut *q.borrow_mut();
            let mut anders = false;
            // Whoever shone and is gone or hidden takes the glow along at once.
            q.retain_mut(|q| {
                let da = q.knoten.is_instance_valid();
                if !q.zahlen.is_empty() && !(da && q.knoten.is_visible_in_tree()) {
                    q.zahlen.clear();
                    anders = true;
                }
                da
            });
            let neu = NEU.take();
            for q in q.iter_mut().filter(|q| !neu.is_empty() && neu.contains(&q.knoten.instance_id_unchecked())) {
                let wert = |n: &str, sonst: f32| q.knoten.get_instance_shader_parameter(n).try_to::<f32>().unwrap_or(sonst);
                let licht = wert("licht", 0.);
                // Only houses keep lanterns and windows apart.
                let laterne = Some(wert("laterne", -1.)).filter(|l| *l >= 0.).unwrap_or(licht);
                anders |= !q.zahlen.is_empty();
                q.zahlen.clear();
                if licht.max(laterne) >= 0.01 && q.knoten.is_visible_in_tree() {
                    let (steht, wo) = (wert("fortschritt", 1.), q.knoten.get_global_transform());
                    q.zahlen.extend(
                        q.flecken
                            .as_chunks::<JE>()
                            .0
                            .iter()
                            .filter(|f| f[6] <= steht + 0.0005)
                            .filter_map(|f| {
                                let hell = if f[7] == LATERNE { laterne } else { crate::formen::fensterlicht(licht, f[7], wo.origin) };
                                (hell >= 0.01).then(|| fleck(&wo, f, hell, q.bis))
                            })
                            .flatten(),
                    );
                    anders = true;
                }
            }
            if !anders {
                return;
            }
            let mut daten: Vec<f32> = q.iter().flat_map(|q| &q.zahlen).copied().collect();
            let n = daten.len() / 16;
            self.knoten.set_visible(n > 0);
            if n == 0 {
                return;
            }
            if n > self.platz {
                self.platz = n.next_power_of_two();
                self.netz.set_instance_count(self.platz as i32);
            }
            daten.resize(self.platz * 16, 0.);
            self.netz.set_buffer(&PackedFloat32Array::from(&daten[..]));
            self.netz.set_visible_instance_count(n as i32);
        });
    }
}
#[cfg(test)]
mod proben {
    use super::*;
    #[test]
    fn der_schein_steht_vor_dem_fenster() {
        let wo = Transform3D::new(Basis::from_axis_angle(Vector3::UP, std::f32::consts::FRAC_PI_2), Vector3::new(10., 2., 5.));
        let z = zahlen(&[Fleck { mitte: Vector3::new(0., 1., 3.), aussen: Vector3::BACK, folge: 0.5, los: 0.3 }]);
        assert_eq!(z.len(), JE);
        let f = fleck(&wo, &z, 0.7, 0.);
        let nah = |a: f32, b: f32| assert!((a - b).abs() < 1e-4, "{a} statt {b}: {f:?}");
        // Turned by a quarter the wall faces +x.
        nah(f[3], 13.14);
        nah(f[7], 3.);
        nah(f[11], 5.);
        nah(f[5], 1.45);
        nah(f[13], 0.7);
        assert!(f[14] > 1e6);
    }
}
