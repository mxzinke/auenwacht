//! The pattern of the ground, painted beforehand in a few pictures around one place. So far only to measure what that would save.
use godot::classes::{
    ArrayMesh, Camera3D, Image, MeshInstance3D, Node3D, RenderingServer, Shader, ShaderMaterial, SubViewport, Texture2DArray, camera_3d::ProjectionType, image::Format,
    sub_viewport::UpdateMode,
};
use godot::prelude::*;

const BREIT: i32 = 2048;

pub struct Bodenbild {
    fenster: Vec<Gd<SubViewport>>,
    /// Pictures until it is painted.
    noch: u8,
    mitte: [f32; 2],
    weiten: [f32; 3],
}
impl Bodenbild {
    /// Every width gets a camera of its own high above, in a small world with nothing but the ground.
    pub fn neu(eltern: &mut Gd<Node3D>, netze: &[Gd<ArrayMesh>], erde: &Gd<ShaderMaterial>, mitte: [f32; 2], weiten: [f32; 3], immer: bool) -> Self {
        let mut stoff = erde.duplicate_resource();
        stoff.set_shader(&load::<Shader>("res://natur/boden_malen.gdshader"));
        let fenster = weiten
            .iter()
            .map(|weit| {
                let mut f = SubViewport::new_alloc();
                f.set_size(Vector2i::new(BREIT, BREIT));
                f.set_use_own_world_3d(true);
                f.set_update_mode(if immer { UpdateMode::ALWAYS } else { UpdateMode::ONCE });
                let mut auge = Camera3D::new_alloc();
                auge.set_projection(ProjectionType::ORTHOGONAL);
                auge.set_size(*weit);
                auge.set_far(120.);
                // North is up in the picture.
                auge.set_transform(Transform3D::new(Basis::from_axis_angle(Vector3::RIGHT, -std::f32::consts::FRAC_PI_2), Vector3::new(mitte[0], 60., mitte[1])));
                f.add_child(&auge);
                for n in netze {
                    let mut m = MeshInstance3D::new_alloc();
                    m.set_mesh(n);
                    m.set_material_override(&stoff);
                    f.add_child(&m);
                }
                eltern.add_child(&f);
                f
            })
            .collect();
        Self { fenster, noch: 40, mitte, weiten }
    }
    /// Once they are painted, the ground gets them. True when that is done.
    pub fn weiter(&mut self, erde: &mut Gd<ShaderMaterial>) -> bool {
        self.noch = self.noch.saturating_sub(1);
        if self.noch != 1 {
            return self.noch == 0;
        }
        let bilder: Array<Gd<Image>> = self
            .fenster
            .iter()
            .filter_map(|f| {
                let mut b = f.get_texture()?.get_image()?;
                b.convert(Format::RGBA8);
                b.generate_mipmaps();
                Some(b)
            })
            .collect();
        let mut alle = Texture2DArray::new_gd();
        alle.create_from_images(&bilder);
        let [a, b, c] = self.weiten;
        erde.set_shader_parameter("bodenbild", &alle.to_variant());
        erde.set_shader_parameter("mitte", &Vector2::from_array(self.mitte).to_variant());
        erde.set_shader_parameter("weiten", &Vector4::new(a, b, c, 0.).to_variant());
        erde.set_shader(&load::<Shader>("res://natur/boden_bild.gdshader"));
        godot_print!("SPUR Bodenbild steht, {} MB", RenderingServer::singleton().get_rendering_info(godot::classes::rendering_server::RenderingInfo::VIDEO_MEM_USED) / 1_000_000);
        true
    }
    pub fn weg(self) {
        self.fenster.into_iter().for_each(|mut f| f.queue_free());
    }
}
