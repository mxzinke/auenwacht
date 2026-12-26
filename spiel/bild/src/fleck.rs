//! Stains, prints and cracks laid over what stands there already: a box, and what lies in it gets the picture from above.
//! Godot's own decals change only the colour before the sun falls on it, and our surfaces reckon the light of the sky themselves.
use godot::classes::{BoxMesh, MeshInstance3D, Shader, ShaderMaterial, Texture2D, geometry_instance_3d::ShadowCastingSetting};
use godot::prelude::*;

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
