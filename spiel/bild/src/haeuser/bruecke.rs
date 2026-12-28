//! The same ghost as a house, but bent to fit both banks.
use super::*;
use regeln::strasse::Bruecke;

impl Haeuser {
    pub(super) fn vorschaustoff(&self) -> [Gd<ShaderMaterial>; 2] {
        let mut m = ShaderMaterial::new_gd();
        m.set_shader(&load::<Shader>("res://shader/vorschau.gdshader"));
        m.set_shader_parameter("bild", &self.stoffe.bild());
        let mut tiefe = ShaderMaterial::new_gd();
        tiefe.set_shader(&load::<Shader>("res://shader/vorschau_tiefe.gdshader"));
        // Over the lines on the ground, see zeichen.rs.
        tiefe.set_render_priority(4);
        m.set_render_priority(5);
        tiefe.set_next_pass(&m);
        [tiefe, m]
    }

    pub fn halte_bruecke(&mut self, welt: &Welt, neu: Option<Bruecke>) {
        if self.steg.as_ref().map(|s| s.0) == neu {
            return;
        }
        if let Some((_, mut k)) = self.steg.take() {
            k.queue_free();
        }
        let Some(b) = neu else { return };
        let ort = [0, 1].map(|i| (b.von[i] + b.nach[i]) / 2.);
        let dreh = (b.nach[0] - b.von[0]).atan2(b.nach[1] - b.von[1]);
        let bau = crate::aufbau::brueckenform(welt, b, ort);
        let mut k = MeshInstance3D::new_alloc();
        k.set_mesh(&netz(&bau.nah, &self.stoffe));
        k.set_material_override(&self.vorschaustoff()[0]);
        k.set_cast_shadows_setting(Wurf::OFF);
        k.set_transform(lage(ort, (b.hoch[0] + b.hoch[1]) / 2., dreh));
        let mut rand = MeshInstance3D::new_alloc();
        rand.set_mesh(&netz(&bau.fern, &self.stoffe));
        rand.set_material_override(self.vorschaurand.as_ref());
        rand.set_cast_shadows_setting(Wurf::OFF);
        k.add_child(&rand);
        self.wurzel.add_child(&k);
        self.steg = Some((b, k));
    }
}
