//! The small heads for the panels, painted from the figures themselves.
use super::*;

/// Paints the small heads for the panels from the figures themselves:
/// godot --path godot --resolution 256x256 res://gesichter.tscn -- DIR
/// or a thing of the carpenter for a sign, on plain green:  … -- DIR wiege
#[derive(GodotClass)]
#[class(base=Node3D, init)]
struct Gesichter {
    base: Base<Node3D>,
    leute: Option<Leute>,
    reihe: Vec<(String, Mensch)>,
    figur: Option<Figur>,
    bild: i32,
    aus: String,
}
#[godot_api]
impl INode3D for Gesichter {
    fn ready(&mut self) {
        self.aus = Os::singleton().get_cmdline_user_args().get(0).map_or("/tmp".into(), |a| a.to_string());
        let mut b = Node3D::new_alloc();
        self.base_mut().add_child(&b);
        let mut l = DirectionalLight3D::new_alloc();
        l.set_rotation_degrees(Vector3::new(-32., 38., 0.));
        l.set_color(Color::from_rgb(1., 0.94, 0.82));
        l.set_param(light_3d::Param::ENERGY, 1.5);
        b.add_child(&l);
        landschaft::licht::atelier(l.get_basis().col_c(), Vector3::new(0.39, 0.45, 0.66));
        let mut u = Environment::new_gd();
        u.set_background(environment::BgMode::COLOR);
        u.set_bg_color(Color::from_rgb(0.80, 0.68, 0.47));
        u.set_ambient_source(environment::AmbientSource::COLOR);
        u.set_ambient_light_color(Color::from_rgb(0.75, 0.8, 0.95));
        u.set_ambient_light_energy(0.75);
        let mut w = WorldEnvironment::new_alloc();
        w.set_environment(&u);
        b.add_child(&w);
        let mut k = Camera3D::new_alloc();
        k.set_fov(20.);
        b.add_child(&k);
        k.make_current();
        if Os::singleton().get_cmdline_user_args().get(1).is_some() {
            u.set_bg_color(Color::from_rgb(0., 1., 0.));
            let mut m = MeshInstance3D::new_alloc();
            m.set_mesh(&crate::formen::netz(&zimmerei::ziere(zimmerei::Zier::Wiege, 0).nah, &crate::formen::Stoffe::neu()));
            b.add_child(&m);
            k.set_position(Vector3::new(1.9, 1.5, 2.2));
            k.look_at(Vector3::new(0., 0.24, 0.));
            return;
        }
        self.leute = Some(Leute::neu(&mut b));
        for (wer, n, name) in [(Wer::Mann, 4, "mann"), (Wer::Frau, 4, "frau"), (Wer::Kind, 2, "kind")] {
            for g in 0..n {
                self.reihe.push((format!("{name}{g}"), Mensch { wer, gesicht: g, ..Default::default() }));
            }
        }
        for (g, wer, name) in [(50, Wer::Mann, "wache"), (100, Wer::Mann, "raeuber"), (150, Wer::Mann, "haendler"), (151, Wer::Frau, "haendlerin")] {
            self.reihe.push((name.into(), Mensch { wer, gesicht: g, ..Default::default() }));
        }
    }
    fn exit_tree(&mut self) {
        self.figur = None;
        self.leute = None;
    }
    fn process(&mut self, dt: f64) {
        let Some(l) = &mut self.leute else {
            self.bild += 1;
            if self.bild == 30 {
                let bild = self.base().get_viewport().and_then(|v| v.get_texture()).and_then(|t| t.get_image());
                let _ = bild.map(|b| b.save_png(&format!("{}/ding.png", self.aus)));
                self.base().get_tree().quit();
            }
            return;
        };
        if let Some(f) = &mut self.figur {
            crate::formen::regen(&mut f.spieler, &mut f.gestell, dt as f32);
        }
        self.bild += 1;
        if self.bild % 16 == 1 {
            if let Some(mut f) = self.figur.take() {
                f.knoten.set_visible(false);
                f.knoten.queue_free();
            }
            let Some((_, m)) = self.reihe.last() else {
                self.base().get_tree().quit();
                return;
            };
            let kleid = ["", "wache", "raeuber", "kraemer"][(m.gesicht / 50) as usize];
            let mut f = l.figur(m, &Tracht { kleid, ..Default::default() }).unwrap();
            f.stufen.stelle(1.);
            let art = sorte(m);
            f.spieler.play_ex().name(&format!("{art}_stehen")).done();
            f.ding.set_visible(false);
            f.knoten.set_rotation(Vector3::new(0., 0.35, 0.));
            self.figur = Some(f);
        }
        let Some(f) = &self.figur else { return };
        let art = sorte(&self.reihe.last().unwrap().1);
        let i = f.gestell.find_bone(&format!("{art}_head"));
        let kopf = if i >= 0 { (f.gestell.get_global_transform() * f.gestell.get_bone_global_pose(i)).origin } else { Vector3::new(0., 1.6, 0.) };
        let Some(v) = self.base().get_viewport() else { return };
        if let Some(mut k) = v.get_camera_3d() {
            let z = Vector3::new(0.02, kopf.y - 0.115, 0.);
            k.look_at_from_position(z + Vector3::new(0., 0.06, 1.3), z);
        }
        if self.bild % 16 == 0 {
            let (name, _) = self.reihe.pop().unwrap();
            if let Some(b) = v.get_texture().and_then(|t| t.get_image()) {
                b.save_png(&format!("{}/{name}.png", self.aus));
            }
        }
    }
}
