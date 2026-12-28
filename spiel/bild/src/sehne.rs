//! The string of a bow, from notch to notch and over the nock of the arrow that is being drawn.
use crate::merk::{Merk, Merken as _};
use godot::classes::*;
use godot::prelude::*;

/// Where the string runs while nobody pulls it: behind the grip, between the notches (0, ±0.67, -0.193) of `bogen`.
const RUHE: Vector3 = Vector3::new(0., 0., -0.193);
/// On somebody's back it lies slack along the wood: taut it would go through shoulder and hip.
const AM_HOLZ: Vector3 = Vector3::new(0., 0., -0.03);

pub struct Sehne {
    knoten: Gd<MeshInstance3D>,
    zug: Vector3,
}
thread_local!(static FORM: Merk<Option<Gd<QuadMesh>>> = const { Merk::neu(None) });
fn form() -> Gd<QuadMesh> {
    FORM.with_borrow_mut(|f| {
        f.take_if(|m| !m.is_instance_valid());
        f.get_or_insert_with(|| {
            let mut stoff = ShaderMaterial::new_gd();
            stoff.set_shader(&load::<Shader>("res://shader/sehne.gdshader"));
            let mut m = QuadMesh::new_gd();
            m.set_subdivide_width(1);
            m.set_material(&stoff);
            m
        })
        .clone()
    })
}
impl Sehne {
    pub fn an(bogen: &mut Gd<MeshInstance3D>) -> Self {
        let mut knoten = MeshInstance3D::new_alloc();
        knoten.set_mesh(&form());
        knoten.set_custom_aabb(Aabb::new(Vector3::new(-0.2, -0.7, -0.9), Vector3::new(0.4, 1.4, 1.)));
        knoten.set_cast_shadows_setting(geometry_instance_3d::ShadowCastingSetting::OFF);
        crate::formen::sicht(&knoten, 0., 45.);
        bogen.add_child(&knoten);
        Self { knoten, zug: RUHE }
    }
    /// `nocke`: the end of the arrow as the bow sees it, as long as one holds it. `los`: seconds since it was let go.
    pub fn zeige(&mut self, nocke: Option<Vector3>, los: f32) {
        let zug = match nocke.filter(|n| n.z < RUHE.z && n.z > -1. && n.x.hypot(n.y) < 0.22) {
            Some(n) => n,
            None if (0. ..0.5).contains(&los) => RUHE + Vector3::FORWARD * (0.05 * (-11. * los).exp() * (95. * los).cos()),
            None => RUHE,
        };
        self.setze(zug);
    }
    pub fn am_holz(&mut self) {
        self.setze(AM_HOLZ);
    }
    fn setze(&mut self, zug: Vector3) {
        if zug.distance_squared_to(self.zug) > 1e-6 {
            self.zug = zug;
            self.knoten.set_instance_shader_parameter("zug", &zug.to_variant());
        }
    }
    pub fn sichtbar(&mut self, an: bool) {
        if self.knoten.is_visible() != an {
            self.knoten.set_visible(an);
        }
    }
}
