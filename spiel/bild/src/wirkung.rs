//! Splinters, sparks, dust, water and blood: what flies when something is hit.
use crate::haeuser::wolke;
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::gpu_particles_3d::TransformAlign;
use godot::classes::particle_process_material::Parameter as P;
use godot::classes::*;
use godot::prelude::*;
use regeln::Welt;

// Shared with flug.gdshader and stieben.gdshader.
enum Staub {
    Weg,
    Mehl,
    Atem,
    Schnee,
    Glut,
    Spritzer,
    Tropfen,
    Falter,
    Saegemehl,
    Kampf,
    Dampf,
    /// Falls out of a slide, close enough for one stream.
    Mehlfall,
}

struct Stoss {
    name: &'static str,
    /// With the time left until the last particle is gone.
    knoten: Vec<(Gd<GpuParticles3D>, f32)>,
    dauer: f32,
    naechster: usize,
}
pub struct Wirkung {
    arten: Vec<Stoss>,
    pub flecken: crate::fleck::Flecken,
    pub abdruecke: crate::abdruck::Abdruecke,
    faehrte: crate::faehrte::Faehrte,
    pfeile: crate::pfeile::Pfeile,
    pub blut: bool,
    /// How wet the ground is, and how white.
    boden: [f32; 2],
    los: u32,
    rest: f32,
    takt: u32,
    flug: Gd<GpuParticles3D>,
    schatten: Gd<MultiMesh>,
    pub guesse: crate::guss::Guesse,
    spaene: crate::spaene::Spaene,
}
struct Art {
    name: &'static str,
    farbe: Color,
    zahl: i32,
    dauer: f64,
    groesse: f32,
    tempo: (f32, f32),
    streu: f32,
    faellt: f32,
    leuchtet: f32,
    weich: bool,
    /// Drops and sparks: small round quads drawn out along their flight.
    nass: bool,
}
const fn art(name: &'static str, farbe: [f32; 4], zahl: i32, dauer: f64, groesse: f32, tempo: (f32, f32), streu: f32, faellt: f32) -> Art {
    Art { name, farbe: Color::from_rgba(farbe[0], farbe[1], farbe[2], farbe[3]), zahl, dauer, groesse, tempo, streu, faellt, leuchtet: 0., weich: false, nass: false }
}
const ARTEN: [Art; 22] = [
    art("laub", [0.46, 0.63, 0.16, 1.], 16, 1.38, 0.10, (1.3, 3.2), 63., -3.8),
    art("herbstlaub", [0.77, 0.43, 0.11, 1.], 16, 1.38, 0.10, (1.3, 3.2), 63., -3.8),
    // Steel on steel, and what an edge tears out of a shield. A dozen each, but large enough to be seen from the wall.
    Art { leuchtet: 3.4, nass: true, ..art("klirr", [1., 0.58, 0.2, 1.], 12, 0.38, 0.011, (1.8, 5.2), 62., -8.) },
    art("fetzen", [0.72, 0.53, 0.31, 1.], 10, 0.85, 0.045, (1.2, 3.2), 50., -9.),
    // Long slivers off the planks of a gate, thrown wide past the head of the ram.
    art("spreissel", [0.7, 0.47, 0.26, 1.], 12, 1., 0.042, (2., 5.2), 78., -9.),
    art("halm", [0.92, 0.72, 0.32, 1.], 16, 1.1, 0.012, (0.7, 2.1), 62., -5.),
    art("span", [0.8, 0.6, 0.36, 1.], 9, 0.8, 0.036, (0.9, 2.2), 34., -9.),
    Art { leuchtet: 2.6, nass: true, ..art("funke", [1., 0.42, 0.08, 1.], 32, 0.4, 0.005, (1.4, 4.8), 58., -7.) },
    Art { weich: true, ..art("staub", [0.66, 0.56, 0.42, 0.35], 7, 1.6, 0.5, (0.2, 0.8), 80., 0.1) },
    // Little clouds: before a broom and under a saw.
    Art { weich: true, ..art("kehricht", [0.6, 0.5, 0.36, 0.22], 6, 0.9, 0.24, (0.15, 0.5), 60., 0.05) },
    Art { weich: true, ..art("schnee", [0.93, 0.96, 1., 0.55], 9, 0.7, 0.12, (0.4, 1.3), 55., -2.5) },
    Art { weich: true, ..art("saegemehl", [0.86, 0.68, 0.42, 0.5], 9, 0.45, 0.07, (0.2, 0.7), 40., -5.) },
    Art { weich: true, ..art("mehl", [0.96, 0.94, 0.88, 0.3], 5, 0.8, 0.16, (0.1, 0.45), 75., -0.1) },
    art("erde", [0.3, 0.2, 0.12, 1.], 9, 0.8, 0.05, (1., 2.2), 35., -9.),
    Art { weich: true, ..art("dampf", [0.93, 0.95, 0.97, 0.34], 16, 2.2, 0.42, (0.35, 1.), 42., 0.35) },
    Art { weich: true, ..art("schwaden", [0.9, 0.92, 0.94, 0.42], 12, 3.2, 1.3, (0.5, 1.6), 38., 0.5) },
    art("korn", [0.93, 0.7, 0.3, 1.], 26, 0.55, 0.016, (0.3, 1.1), 85., -7.),
    // Fresh from the break stone is paler than the face it comes from.
    art("splitter", [0.8, 0.76, 0.68, 1.], 14, 0.75, 0.046, (0.9, 2.8), 48., -9.),
    Art { weich: true, ..art("steinstaub", [0.7, 0.66, 0.58, 0.2], 7, 1.1, 0.26, (0.3, 1.1), 70., 0.02) },
    Art { nass: true, ..art("wasser", [0.62, 0.76, 0.86, 0.75], 16, 0.6, 0.026, (0.8, 1.9), 45., -9.) },
    art("eis", [0.82, 0.92, 0.97, 0.95], 14, 0.8, 0.045, (1.2, 2.8), 42., -9.),
    Art { nass: true, ..art("blut", [0.2, 0.006, 0.006, 1.], 22, 0.65, 0.016, (0.5, 3.), 24., -9.) },
];
/// A leaf with a pale midrib or a round drop with a soft rim and a bright side.
fn flugbild(laub: bool) -> Gd<ImageTexture> {
    let n = 32;
    let mut d = PackedByteArray::new();
    d.resize(n * n * 4);
    for (i, p) in d.as_mut_slice().chunks_exact_mut(4).enumerate() {
        let (x, y) = ((i % n) as f32 / 15.5 - 1., (i / n) as f32 / 15.5 - 1.);
        let (hell, a) = if laub {
            let rand = 1. - x * x - y.abs();
            (215. + 32. * y + 38. * (1. - y.abs() * 12.).max(0.), (rand * 12.).clamp(0., 1.))
        } else {
            (205. + 50. * (1. - 2. * (x + 0.35).hypot(y + 0.35)).clamp(0., 1.), ((1. - x.hypot(y)) * 3.5).clamp(0., 1.))
        };
        p.copy_from_slice(&[hell as u8, hell as u8, hell as u8, (255. * a) as u8]);
    }
    let mut b = Image::create_from_data(n as i32, n as i32, false, godot::classes::image::Format::RGBA8, &d).unwrap();
    b.generate_mipmaps();
    ImageTexture::create_from_image(&b).unwrap()
}
impl Wirkung {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Wirkung");
        eltern.add_child(&wurzel);
        let puff = wolke();
        let (tropfen, blatt) = (flugbild(false), flugbild(true));
        let mut flug = GpuParticles3D::new_alloc();
        flug.set_amount(1024);
        flug.set_lifetime(2.6);
        flug.set_fixed_fps(30);
        flug.set_emitting(false);
        flug.set_visibility_aabb(Aabb::new(Vector3::splat(-142.), Vector3::splat(284.)));
        flug.set_cast_shadows_setting(Wurf::OFF);
        let mut prozess = ShaderMaterial::new_gd();
        prozess.set_shader(&load::<Shader>("res://shader/flug.gdshader"));
        flug.set_process_material(&prozess);
        let mut staub = ShaderMaterial::new_gd();
        staub.set_shader(&load::<Shader>("res://shader/stieben.gdshader"));
        // Before a tree dust is painted after its leaves, or they would swallow it.
        staub.set_render_priority(1);
        staub.set_shader_parameter("rausch", &crate::haeuser::rausch().to_variant());
        let mut flocke = QuadMesh::new_gd();
        flocke.set_material(&staub);
        flug.set_draw_pass_mesh(0, &flocke);
        wurzel.add_child(&flug);
        let arten = ARTEN
            .iter()
            .map(|a| {
                let mut m = ParticleProcessMaterial::new_gd();
                m.set_direction(if a.name == "schwaden" { Vector3::UP } else { Vector3::new(0., 0.75, 1.) });
                m.set_spread(a.streu);
                m.set_param_min(P::INITIAL_LINEAR_VELOCITY, a.tempo.0);
                m.set_param_max(P::INITIAL_LINEAR_VELOCITY, a.tempo.1);
                m.set_gravity(Vector3::new(0., a.faellt, 0.));
                m.set_param_min(P::SCALE, 0.5);
                m.set_param_max(P::SCALE, 1.5);
                m.set_param_min(P::ANGLE, -180.);
                m.set_param_max(P::ANGLE, 180.);
                let laub = matches!(a.name, "laub" | "herbstlaub");
                if laub {
                    m.set_param_min(P::ANGULAR_VELOCITY, -360.);
                    m.set_param_max(P::ANGULAR_VELOCITY, 360.);
                }
                let mut g = Gradient::new_gd();
                g.set_color(0, a.farbe);
                g.set_color(1, Color::from_rgba(a.farbe.r, a.farbe.g, a.farbe.b, 0.));
                g.add_point(0.7, a.farbe);
                let mut gt = GradientTexture1D::new_gd();
                gt.set_gradient(&g);
                m.set_color_ramp(&gt);
                let mut s = StandardMaterial3D::new_gd();
                s.set_flag(base_material_3d::Flags::ALBEDO_FROM_VERTEX_COLOR, true);
                s.set_flag(base_material_3d::Flags::SRGB_VERTEX_COLOR, !a.nass && a.leuchtet == 0.);
                s.set_billboard_mode(base_material_3d::BillboardMode::PARTICLES);
                s.set_cull_mode(base_material_3d::CullMode::DISABLED);
                if a.nass {
                    s.set_billboard_mode(base_material_3d::BillboardMode::DISABLED);
                    s.set_roughness(0.15);
                }
                if a.weich || a.nass {
                    s.set_transparency(base_material_3d::Transparency::ALPHA);
                    s.set_texture(base_material_3d::TextureParam::ALBEDO, if a.nass { &tropfen } else { &puff });
                } else {
                    s.set_transparency(base_material_3d::Transparency::ALPHA_SCISSOR);
                    if laub {
                        s.set_texture(base_material_3d::TextureParam::ALBEDO, &blatt);
                    }
                }
                if a.leuchtet > 0. {
                    s.set_shading_mode(base_material_3d::ShadingMode::UNSHADED);
                    s.set_albedo(Color::from_rgb(a.leuchtet, a.leuchtet, a.leuchtet));
                }
                let mut q = QuadMesh::new_gd();
                q.set_size(Vector2::new(
                    a.groesse,
                    a.groesse
                        * if a.weich {
                            1.
                        } else if a.leuchtet > 0. {
                            8.
                        } else if a.name == "halm" {
                            9.
                        } else if a.nass {
                            2.2
                        } else {
                            0.6
                        },
                ));
                q.set_material(&s);
                // Torn wood runs out into a point, broken stone has three corners.
                let mut spitz = PrismMesh::new_gd();
                let lang = if a.name == "splitter" { [0.8, 0.5] } else { [7., 0.04] };
                spitz.set_size(Vector3::new(1., lang[0], lang[1]) * a.groesse);
                spitz.set_left_to_right(0.2);
                spitz.set_material(&s);
                let form: Gd<Mesh> = if matches!(a.name, "spreissel" | "splitter") { spitz.upcast() } else { q.upcast() };
                let knoten = (0..5)
                    .map(|i| {
                        let mut k = GpuParticles3D::new_alloc();
                        k.set_use_fixed_seed(true);
                        k.set_seed(i + 1);
                        k.set_amount(a.zahl);
                        k.set_lifetime(a.dauer);
                        k.set_one_shot(true);
                        k.set_explosiveness_ratio(0.94);
                        k.set_process_material(&m);
                        k.set_draw_pass_mesh(0, &form);
                        if a.nass {
                            k.set_transform_align(TransformAlign::Z_BILLBOARD_Y_TO_VELOCITY);
                        }
                        k.set_emitting(false);
                        k.set_cast_shadows_setting(Wurf::OFF);
                        crate::formen::sicht(&k, 0., 60.);
                        wurzel.add_child(&k);
                        (k, 0.)
                    })
                    .collect();
                Stoss { name: a.name, knoten, dauer: a.dauer as f32, naechster: 0 }
            })
            .collect();
        let pfeile = crate::pfeile::Pfeile::neu(&mut wurzel);
        let mut stoff = ShaderMaterial::new_gd();
        stoff.set_shader(&load::<Shader>("res://shader/tritt.gdshader"));
        let mut boden = PlaneMesh::new_gd();
        boden.set_size(Vector2::new(1.17, 0.88));
        boden.set_material(&stoff);
        let mut schatten = MultiMesh::new_gd();
        schatten.set_transform_format(multi_mesh::TransformFormat::TRANSFORM_3D);
        schatten.set_mesh(&boden);
        schatten.set_instance_count(192);
        schatten.set_visible_instance_count(0);
        let mut fuss = MultiMeshInstance3D::new_alloc();
        fuss.set_multimesh(&schatten);
        fuss.set_cast_shadows_setting(Wurf::OFF);
        wurzel.add_child(&fuss);
        let spaene = crate::spaene::Spaene::neu(&mut wurzel);
        let guesse = crate::guss::Guesse::neu(&wurzel);
        let flecken = crate::fleck::Flecken::neu(&wurzel);
        let abdruecke = crate::abdruck::Abdruecke::neu(&mut wurzel, crate::abdruck::ZAHL);
        let faehrte = crate::faehrte::Faehrte::neu(&wurzel);
        Self { flug, takt: 0, rest: 0., schatten, arten, pfeile, flecken, abdruecke, faehrte, guesse, spaene, blut: true, boden: [0.; 2], los: 7 }
    }
    // Only the emitters live on the CPU. The GPU integrates and retires the particles.
    fn sende(&mut self, art: Staub, p: Vector3, v: Vector3, dauer: f32, breite: f32) {
        use gpu_particles_3d::EmitFlags as F;
        let daten = Color::from_rgba(art as u32 as f32, 0., dauer, breite);
        self.flug.emit_particle(Transform3D::new(Basis::IDENTITY, p), v, Color::WHITE, daten, F::POSITION | F::VELOCITY | F::CUSTOM);
    }
    fn spritze(&mut self, p: Vector3) {
        for _ in 0..7 {
            let v = Vector3::new(self.z() - 0.5, 1.1 + self.z() * 1.35, self.z() - 0.5);
            self.sende(Staub::Spritzer, p, v, v.y * 0.209, 0.032);
        }
    }
    /// A foot, a hoof or a wheel comes down in the ford, `wucht` 1 is a man. Low and wide, and a ragged ring round the place.
    fn watet(&mut self, p: Vector3, wucht: f32) {
        for i in 0..(3. + 17. * wucht) as u32 {
            let a = (i as f32 + self.z()) * 2.4;
            let (weg, hoch) = (0.35 + 0.5 * self.z(), (1.1 + self.z()) * (0.7 + 0.4 * wucht));
            let v = Vector3::new(a.sin() * weg, hoch, a.cos() * weg);
            let o = p + Vector3::new(a.sin(), 0., a.cos()) * 0.07 * wucht;
            let gross = 0.024 + 0.014 * wucht * self.z();
            self.sende(Staub::Spritzer, o, v, hoch * 0.209, gross);
        }
    }
    fn schwimmer(&self, bei: Vector3) -> Option<Vector3> {
        let alle = self.flug.get_tree().get_nodes_in_group("schwimmer");
        let orte = alle.iter_shared().filter_map(|n| n.try_cast::<Node3D>().ok()).filter(|n| n.is_visible_in_tree()).map(|n| n.get_global_position());
        orte.map(|o| (Vector3::new(o.x - bei.x, 0., o.z - bei.z).length_squared(), o)).filter(|(weit, _)| *weit < 0.5).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, o)| o)
    }
    /// Off every eave, in strings while it pours, and a drop now and then until all is dry.
    fn tropfe(&mut self, welt: &Welt, wetter: &landschaft::Wetter, lage: Transform3D, traufe: &[Vector3], sichtbar: &dyn Fn(Vector3) -> bool) {
        let laeuft = traufe.len() as f32 * (0.05 * wetter.regen + 0.004 * wetter.nass) * (wetter.nass > 0.12) as u8 as f32;
        for _ in 0..(laeuft + self.z()).min(7.) as usize {
            let i = (self.z() * traufe.len() as f32) as usize;
            if let Some(&ort) = traufe.get(i) {
                let p = lage * ort;
                if sichtbar(p) {
                    let unten = welt.land.y([p.x, p.z]);
                    self.sende(Staub::Tropfen, p, Vector3::DOWN * 0.2, ((p.y - unten).max(0.1) / 4.91).sqrt(), 0.021 + 0.012 * wetter.regen);
                    if self.z() < 0.4 {
                        let v = Vector3::new(self.z() - 0.5, 0.7 + 0.8 * self.z(), self.z() - 0.5);
                        self.sende(Staub::Spritzer, Vector3::new(p.x, unten + 0.03, p.z), v, v.y * 0.209, 0.026);
                    }
                }
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn umfeld(
        &mut self,
        welt: &Welt,
        leute: &crate::leute::Leute,
        tiere: &crate::tiere::Tiere,
        haeuser: &crate::haeuser::Haeuser,
        aufbau: &crate::aufbau::Aufbauten,
        kamera: &Gd<Camera3D>,
        wetter: landschaft::Wetter,
        dt: f32,
    ) {
        use regeln::leute::{Fuhre, Haltung};
        use regeln::natur::Natur;
        self.boden(welt, leute, kamera);
        self.boden = [wetter.nass, wetter.schnee];
        self.rest += dt;
        if self.rest < 0.10 {
            return;
        }
        self.rest %= 0.10;
        self.takt = self.takt.wrapping_add(1);
        let auge = kamera.get_global_position();
        let sichtbar = |p: Vector3| p.distance_squared_to(auge) < 39. * 39. && kamera.is_position_in_frustum(p);
        let trocken = wetter.nass < 0.17 && wetter.schnee < 0.12;
        // On cold mornings and evenings one sees it from October on.
        let winter = welt.jahreszeit() == 3 || welt.es_gibt(Natur::Frost) && !(9. ..18.).contains(&welt.stunde());
        let falter = welt.nacht() && welt.es_gibt(Natur::Muecke) && wetter.regen < 0.14 && wetter.wind[0].hypot(wetter.wind[1]) < 1.1;
        if winter {
            // The larger the beast, the slower it breathes and the bigger the cloud.
            for (wer, ort, hin, hoch) in tiere.nasen(auge, 39.) {
                let zug = 16 + (hoch * 14.) as u32;
                if self.takt.wrapping_add(wer.wrapping_mul(13)) % zug < 2 + (hoch * 2.) as u32 && kamera.is_position_in_frustum(ort) {
                    self.sende(Staub::Atem, ort + hin * 0.05 * hoch, hin * 0.65 * hoch.min(1.) + Vector3::UP * 0.1, 0.55 + 0.35 * hoch, 0.05 + 0.15 * hoch);
                }
            }
        }
        for m in &welt.leute {
            let Some(p) = leute.ort(m.id).filter(|p| sichtbar(*p)) else { continue };
            let lauf = self.takt.wrapping_add(m.id.wrapping_mul(13));
            let (s, c) = leute.blick(m.id).unwrap_or(m.blick).sin_cos();
            let vor = Vector3::new(s, 0., c);
            if winter && lauf % 29 < 2 && !matches!(m.haltung, Haltung::Liegen | Haltung::Tot) {
                // From the mouth, wherever the head is just now, and on the way it is looking.
                if let Some(k) = leute.kopf(m.id) {
                    let hin = crate::formen::richtung(k.basis * Vector3::BACK, vor);
                    self.sende(Staub::Atem, k.origin + k.basis * Vector3::UP * 0.05 + hin * 0.2, hin * 0.5 + vor * (0.1 + m.tempo) + Vector3::UP * 0.12, 0.68, 0.145);
                }
            }
            // Whoever drags himself away leaves a trail.
            if self.blut && m.tempo > 0.25 && lauf % 4 == 0 && m.tot().is_none() && m.hoch <= 0. && leute.blutet(m.id) > 0.5 {
                let (gross, dreh, quer) = (0.3 + 0.3 * self.z(), self.z() * 6.28, 0.3 * (self.z() - 0.5));
                self.flecken.lege(welt, crate::fleck::Stoff::Tropfblut, [p.x + quer * c, p.z - quer * s], [gross; 2], dreh, 0.9);
            }
            // Hot wine, from the first evening of the market on. Beer does not steam because the evening is cold.
            if m.haltung == Haltung::Trinken
                && lauf % 4 == 0
                && (welt.jahreszeit() == 3 || welt.feier.as_ref().is_some_and(|f| f.zeit == Some(regeln::festzeit::Festzeit::Weihnacht)))
                && let Some(k) = leute.kopf(m.id)
            {
                let (r, hoch) = (0.1 + 0.05 * self.z(), 0.34 + 0.12 * self.z());
                self.sende(Staub::Atem, k.origin + vor * 0.3 - Vector3::UP * 0.08, Vector3::new(0.04, hoch, 0.), 1.5, r);
            }
            if trocken && m.tempo > 0.25 && lauf % 2 == 0 && welt.land.trampelpfad(m.ort) && !welt.land.im_bach(m.ort) && !welt.land.nass(m.ort) {
                let zug = match m.fuhre {
                    Fuhre::Hand => -0.18,
                    Fuhre::Karre => 1.23,
                    Fuhre::Ochse => -2.25,
                };
                let breit = if m.fuhre == Fuhre::Hand { 0.095 } else { 0.47 };
                let mut q = p + vor * zug + Vector3::new(c, 0., -s) * if lauf % 4 == 0 { breit } else { -breit };
                q.y = welt.boden_hoehe([q.x, q.z]) + 0.09;
                self.sende(Staub::Weg, q, Vector3::UP * 0.12 - vor * 0.10, 1.25, 0.3 + breit * 0.64);
            }
            if m.haltung == Haltung::Angeln && lauf % 90 == 0 {
                // Where the float lies, not where a rod of average length would end.
                let mut q = p + vor * 1.8;
                if let Some(s) = self.schwimmer(q) {
                    q = s;
                }
                if welt.land.y([q.x, q.z]) < 0. && welt.eisdicke([q.x, q.z]) <= 0. {
                    q.y = 0.02;
                    self.spritze(q);
                }
            }
        }
        let tut = |id: u32, was: Haltung| welt.leute.iter().any(|m| m.arbeit == Some(id) && m.haltung == was);
        for b in welt.bauten.iter().filter(|b| b.fertig()) {
            let Some(h) = haeuser.alle.get(&b.id) else { continue };
            if h.lage.origin.distance_squared_to(auge) > 49. * 49. {
                continue;
            }
            let bau = &h.plan.bau;
            if b.ruhe < 20. {
                for platz in &bau.plaetze {
                    let p = h.lage * Vector3::from_array(platz.ort);
                    if !sichtbar(p) {
                        continue;
                    }
                    match (b.art, platz.name) {
                        (regeln::Art::Backstube, "ofen") if self.takt % 5 == 0 => {
                            let v = h.lage.basis * Vector3::new(self.z() - 0.5, 0.5 + 0.6 * self.z(), 0.4 * self.z());
                            let ort = p + h.lage.basis * Vector3::new((self.z() - 0.5) * 0.6, 0.06, 0.1);
                            let r = 0.014 + self.z() * 0.012;
                            self.sende(Staub::Glut, ort, v, 0.6, r);
                        }
                        (regeln::Art::Backstube, "tisch") if self.takt % 2 == 0 => {
                            // The sack is emptied before the dough lies there.
                            if welt.leute.iter().any(|m| m.arbeit == Some(b.id) && m.haltung == Haltung::Kneten && m.seit < 0.7) {
                                let v = h.lage.basis * Vector3::new(0.5 * self.z() - 0.25, 0.1 + 0.25 * self.z(), 0.4 * self.z() - 0.25);
                                let r = 0.09 + 0.08 * self.z();
                                self.sende(Staub::Mehl, p, v, 1., r);
                            }
                        }
                        (regeln::Art::Schmiede, "esse") => {
                            // The bellows drive them up in a bunch, in between one crackles now and then.
                            let zieht = welt.leute.iter().find(|m| m.arbeit == Some(b.id) && m.haltung == Haltung::Gluehen);
                            let stark = zieht.and_then(|m| leute.zeit(m.id)).map_or(0., crate::gewerk::blaest);
                            let zahl = if stark > 0.15 { 1 + (3. * stark) as u32 } else { (self.takt % 12 == 0) as u32 };
                            for _ in 0..zahl {
                                let v = Vector3::new(self.z() - 0.5, 0.7 + (0.5 + 1.1 * stark) * self.z(), self.z() - 0.5);
                                let ort = p + h.lage.basis * Vector3::new((self.z() - 0.5) * 0.5, 0.05, (self.z() - 0.5) * 0.24);
                                let (dauer, r) = (0.35 + 0.6 * self.z(), 0.006 + 0.008 * self.z());
                                self.sende(Staub::Glut, ort, v, dauer, r);
                            }
                        }
                        // The trough goes on steaming for a while after the hiss.
                        (regeln::Art::Schmiede, "trog")
                            if welt.leute.iter().any(|m| m.arbeit == Some(b.id) && m.haltung == Haltung::Abschrecken && (1. ..4.6).contains(&m.seit)) =>
                        {
                            let ort = p + h.lage.basis * Vector3::new((self.z() - 0.5) * 0.26, 0.04, (self.z() - 0.5) * 0.5);
                            let (v, r) = (Vector3::new(0., 0.35 + 0.3 * self.z(), 0.), 0.12 + 0.1 * self.z());
                            self.sende(Staub::Dampf, ort, v, 1.6, r);
                        }
                        (regeln::Art::Braukeller, "bottich") if self.z() < 0.6 => {
                            // Thin wisps over the mash, not a cloud: one still sees who stirs.
                            let ort = p + Vector3::new((self.z() - 0.5) * 0.5, 0.55, (self.z() - 0.5) * 0.5);
                            let (v, r) = (Vector3::new(0.05, 0.3 + 0.2 * self.z(), 0.), 0.13 + 0.1 * self.z());
                            self.sende(Staub::Dampf, ort, v, 1.9, r);
                        }
                        (regeln::Art::Muehle, "rutsche") if tut(b.id, Haltung::Abfuellen) => {
                            let zum = h.lage.basis * Vector3::new(0.32, -0.5, 0.15);
                            for i in 0..36 {
                                // What has left the slide since the last time is already that far down.
                                let t = 0.1 * (i as f32 + self.z()) / 36.;
                                let w = Vector3::new(self.z() - 0.5, 0., self.z() - 0.5) * 0.07;
                                let v = zum + w * 0.6;
                                let r = 0.016 + 0.014 * self.z();
                                self.sende(Staub::Mehlfall, p + Vector3::UP * 0.05 + w + v * t - Vector3::UP * 4.9 * t * t, v - Vector3::UP * 9.8 * t, 0.34 - t, r);
                            }
                            if self.takt % 6 == 0 {
                                self.sende(Staub::Mehl, p + zum * 0.3, Vector3::UP * 0.12, 0.9, 0.11);
                            }
                        }
                        // While the stones turn, flour hangs in the hatch above the slide.
                        (regeln::Art::Muehle, "rutsche") if self.takt % 3 == 0 && tut(b.id, Haltung::Kneten) => {
                            let luke = h.lage * Vector3::new(2.64 + 0.2 * self.z(), 2.3 + 0.2 * self.z(), 1.27 + 0.2 * self.z());
                            let v = h.lage.basis * Vector3::new(0.22, 0.1 * self.z(), 0.1);
                            let r = 0.22 + 0.16 * self.z();
                            self.sende(Staub::Mehl, luke, v, 1.7, r);
                        }
                        (regeln::Art::Salzerei, "lake") if welt.leute.iter().any(|m| m.arbeit == Some(b.id) && crate::gewerk::platscht(m, 0.1)) => self.spritze(p),
                        (regeln::Art::Saege, "bock") => {
                            // It trickles from under the trunk where the teeth are, while they go down.
                            let saeger = welt.leute.iter().find(|m| m.arbeit == Some(b.id) && regeln::werk::saegt(m).is_some_and(|s| s.1 > 0.));
                            let Some((q, zeit)) = saeger.and_then(|m| Some((leute.ort(m.id)?, leute.zeit(m.id)?))) else { continue };
                            if (zeit * 3. / 4.2).fract() > 0.55 {
                                continue;
                            }
                            let ort = q + h.lage.basis * Vector3::new(0.09, 0.71, -0.68);
                            for _ in 0..9 {
                                let v = h.lage.basis * Vector3::new(0.35 * self.z() - 0.3, -0.5 * self.z(), 0.5 * self.z() - 0.25);
                                let o = ort + Vector3::UP * (0.12 * self.z() - 0.07);
                                self.sende(Staub::Saegemehl, o, v, 0.36, 0.015);
                            }
                        }
                        _ => {}
                    }
                }
            }
            self.tropfe(welt, &wetter, h.lage, &h.plan.traufe, &sichtbar);
        }
        for (lage, traufe) in aufbau.traufen() {
            self.tropfe(welt, &wetter, lage, traufe, &sichtbar);
        }
        if falter {
            for (i, p) in crate::lampen::kerzen(auge, 39.).into_iter().enumerate() {
                if (self.takt as usize + i) % 9 == 0 && sichtbar(p) {
                    self.falter(p)
                }
            }
        }
        if wetter.schnee > 0.6 && self.takt % 4 == 0 {
            let mut anzahl = 0;
            let start = (self.takt as usize * 47) % welt.land.baeume.len().max(1);
            for b in welt.land.baeume.iter().cycle().skip(start).take(160) {
                if b.gefaellt.is_some() || b.form < 3 || b.wuchs < 0.5 {
                    continue;
                }
                let [x, z] = b.ort;
                let p = Vector3::new(x, welt.land.y(b.ort) + 4.8 * b.wuchs, z);
                if !sichtbar(p) {
                    continue;
                }
                let a = self.z() * std::f32::consts::TAU;
                let ort = p + Vector3::new(a.sin(), 0., a.cos()) * 1.68 * b.wuchs;
                for i in 0..4 {
                    self.sende(Staub::Schnee, ort, Vector3::DOWN * (0.25 + i as f32 * 0.27), 1.78, 0.44);
                }
                anzahl += 1;
                if anzahl >= 2 {
                    break;
                }
            }
        }
    }
    /// The crown hits first. On a slope even the next clod may be well above the stump.
    pub fn aufschlag(&mut self, welt: &Welt, b: &regeln::Baum) {
        let lang = landschaft::baumhoehe(b);
        let jahr = welt.jahresgang();
        let kahl = b.form < 3 && !(0.08..0.74).contains(&jahr);
        let laub = if b.form < 3 && jahr > 0.55 { "herbstlaub" } else { "laub" };
        for (i, teil) in [0.17, 0.36, 0.58, 0.76, 0.91].into_iter().enumerate() {
            let [x, z] = b.am_stamm(lang * teil);
            let hier = Vector3::new(x, welt.land.y([x, z]) + 0.09, z);
            let seitlich = b.sturz + std::f32::consts::FRAC_PI_2 * if i % 2 == 0 { 1. } else { -1. };
            self.wirbel(welt, hier, seitlich, 6, 1.45);
            self.wirf("erde", hier, seitlich);
            if i < 2 {
                self.wirf_teil("spreissel", hier, seitlich, 0.42);
            } else if !kahl {
                self.wirf(laub, hier + Vector3::UP * 0.46, seitlich);
            }
        }
    }
    /// What a hard step or a fall throws up: dust, or water and snow where it lies.
    fn wirbel(&mut self, welt: &Welt, o: Vector3, blick: f32, zahl: u32, wucht: f32) {
        // Grass holds the ground together: over a meadow hangs no cloud.
        let wiese = !welt.land.trampelpfad([o.x, o.z]) && landschaft::karte::Gegend::von(&welt.land).feld([o.x, o.z]).is_some_and(|f| welt.land.belag[f] == 0);
        let [nass, schnee] = self.boden;
        for i in 0..zahl {
            let w = blick + (i as f32 / zahl as f32 - 0.5) * if zahl > 6 { 6.28 } else { 2.4 } + 0.5 * (self.z() - 0.5);
            let weg = Vector3::new(w.sin(), 0., w.cos()) * wucht * (0.6 + 0.8 * self.z());
            let p = o + weg * 0.12 + Vector3::UP * 0.07;
            if schnee > 0.15 {
                self.sende(Staub::Schnee, p, weg * 0.5 + Vector3::UP * 0.5, 0.8, 0.22);
            } else if nass > 0.25 {
                let v = weg + Vector3::UP * (0.9 + 0.8 * self.z());
                self.sende(Staub::Spritzer, p, v, v.y * 0.209, 0.035);
            } else {
                let halb = if wiese { 0.6 } else { 1. };
                let (dauer, breit) = ((0.7 + 0.6 * self.z()) * halb, (0.2 + 0.16 * self.z() * wucht) * halb);
                self.sende(Staub::Kampf, p, weg * 1.5 + Vector3::UP * 0.35 * wucht, dauer, breit);
            }
        }
    }
    fn falter(&mut self, p: Vector3) {
        let asc = Vector3::UP * (self.z() - 0.5) * 0.18;
        self.sende(Staub::Falter, p, asc, 2.4, 0.085);
    }
    fn boden(&mut self, welt: &Welt, leute: &crate::leute::Leute, kamera: &Gd<Camera3D>) {
        let auge = kamera.get_global_position();
        let mut n = 0;
        for m in &welt.leute {
            let Some(p) = leute.ort(m.id) else { continue };
            if p.distance_squared_to(auge) > 68. * 68. || !kamera.is_position_in_frustum(p) || Welt::oben(m) {
                continue;
            }
            let mut lage = crate::fleck::liegt(welt, [p.x, p.z], 0., 0.4);
            lage.origin.y += 0.026;
            self.schatten.set_instance_transform(n, lage);
            n += 1;
            if n == 192 {
                break;
            }
        }
        self.schatten.set_visible_instance_count(n);
    }
    fn z(&mut self) -> f32 {
        self.los = self.los.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.los >> 8) as f32 / (1u32 << 24) as f32
    }
    fn wirf(&mut self, was: &str, ort: Vector3, blick: f32) {
        self.wirf_teil(was, ort, blick, 1.);
    }
    /// Only this share of what usually flies.
    fn wirf_teil(&mut self, was: &str, ort: Vector3, blick: f32, teil: f32) {
        let Some(a) = self.arten.iter_mut().find(|a| a.name == was) else { return };
        let n = a.knoten.len();
        a.naechster = (a.naechster + 1) % n;
        let (k, rest) = &mut a.knoten[a.naechster];
        *rest = a.dauer * 1.2;
        k.show();
        k.set_transform(Transform3D::new(Basis::from_axis_angle(Vector3::UP, blick), ort));
        k.set_amount_ratio(teil);
        k.restart();
        k.set_emitting(true);
    }
    pub fn zeige(&mut self, welt: &Welt, leute: &crate::leute::Leute, anteil: f32, tempo: f32, dt: f32) {
        self.flug.set_speed_scale(tempo as f64);
        self.pfeile.zeige(welt, leute, anteil, self.blut);
        use std::f32::consts::PI;
        for a in &mut self.arten {
            for (k, rest) in &mut a.knoten {
                k.set_speed_scale(tempo.max(0.001) as f64);
                // After a long frame the engine stops a burst before its time and leaves it hanging in the air.
                if *rest > 0. {
                    *rest -= dt * tempo;
                    if *rest <= 0. {
                        k.hide();
                    }
                }
            }
        }
        for s in &leute.schlaege {
            self.spaene.fallen(welt, s.was, s.ort, s.blick);
            let vor = |r: f32, h: f32| s.ort + Vector3::new(r * s.blick.sin(), h, r * s.blick.cos());
            match s.was {
                // Chips fly aside, past the one who strikes.
                "axt" => self.wirf("span", vor(0.95, 0.75), s.blick + PI * 0.62),
                "spalten" => self.wirf("span", vor(1.055, 0.601), s.blick),
                // At the edge of the chisel, along the beam.
                "stemmen" => self.wirf_teil("span", vor(0.62, 0.82), s.blick + PI * 0.5, 0.6),
                "saege" => self.wirf("saegemehl", vor(0.68, 0.42), s.blick + PI / 2.),
                "amboss" => self.wirf("funke", vor(0.98, 0.9), s.blick),
                "amboss_matt" => self.wirf_teil("funke", vor(0.98, 0.9), s.blick, 0.3),
                "spaten" => self.wirf("erde", vor(0.7, 0.1), s.blick),
                "eis" => self.wirf("eis", vor(0.8, 0.05), s.blick + PI),
                "fels" => {
                    self.wirf("splitter", vor(1., 0.56), s.blick + PI);
                    self.wirf("steinstaub", vor(0.98, 0.54), s.blick + PI);
                }
                // Plaster and splinters come down from higher up.
                "abbruch" => {
                    self.wirf("steinstaub", vor(0.88, 0.7), s.blick + PI);
                    let hoch = 0.2 + self.z();
                    self.wirf("spreissel", vor(1., hoch), s.blick + PI);
                    for _ in 0..5 {
                        let (quer, hoch) = (1.6 * (self.z() - 0.5), 0.9 + 1.5 * self.z());
                        let p = vor(1.05, hoch) + Vector3::new(s.blick.cos(), 0., -s.blick.sin()) * quer;
                        let v = Vector3::new(-s.blick.sin() * 0.35, -0.5, -s.blick.cos() * 0.35);
                        self.sende(Staub::Kampf, p, v, 1.5, 0.45);
                    }
                }
                "zisch" => {
                    self.wirf("dampf", vor(0.95, 0.5), s.blick);
                    self.wirf("wasser", vor(0.95, 0.5), s.blick);
                }
                // A bucket into the flames: most of it comes back as steam.
                "loescht" => {
                    for k in 0..3 {
                        let weg = Vector3::new(self.z() - 0.5, 0.4 * k as f32, self.z() - 0.5);
                        self.wirf("schwaden", s.ort + weg * 0.6, 2.1 * k as f32);
                    }
                }
                "flegel" => {
                    self.wirf("halm", vor(1.7, 0.12), s.blick);
                    self.wirf("korn", vor(1.65, 0.1), s.blick);
                }
                "gabel" => self.wirf("halm", vor(1.35, 0.3), s.blick),
                "dreschen" => self.wirf("korn", vor(0.68, 0.72), s.blick),
                "stein" => self.wirf("staub", vor(0.6, 0.08), s.blick),
                "teig" => self.wirf("mehl", vor(0.5, 0.97), s.blick),
                "eimer" => self.wirf("wasser", vor(1.1, 0.85), s.blick),
                // The bucket of a windlass on the water.
                "platsch" => self.wirf("wasser", s.ort, s.blick),
                "guss" => self.guesse.wirf(welt, &mut self.flecken, s.ort, s.blick),
                // Nothing dusts in the wet.
                "besen" if self.boden.iter().any(|b| *b > 0.3) && !welt.bauten.iter().any(|b| !b.art.offen() && b.drin([s.ort.x, s.ort.z], 0.4)) => {}
                "besen" => self.wirf("kehricht", vor(0.8, 0.1), s.blick),
                "schippe" => self.wirf("schnee", vor(1.15, 0.12), s.blick),
                "sichel" => self.wirf_teil("halm", vor(0.65, 0.35), s.blick - 0.5, 0.4),
                "stroh" => self.wirf("halm", vor(1.12, 1.2), s.blick + PI),
                // Off the iron the sparks fly back past the one who strikes, the wood goes to both sides.
                "schild_eisen" => {
                    self.wirf("klirr", vor(0.55, 1.28), s.blick);
                    self.wirf("fetzen", vor(0.52, 1.22), s.blick + 0.6);
                }
                "schild_holz" => self.wirf("fetzen", vor(0.52, 1.25), s.blick - 0.3),
                "schild_feuer" => {
                    self.wirf("klirr", vor(0.5, 1.45), s.blick);
                    self.wirf("klirr", vor(0.45, 1.6), s.blick + PI / 2.);
                }
                // Splinters fly back at those who push, and dust comes out of every joint of the gate.
                "torstoss" | "torbruch" => {
                    let bricht = s.was == "torbruch";
                    for k in 0..if bricht { 4 } else { 1 } {
                        let seite = Vector3::new(s.blick.cos(), 0., -s.blick.sin()) * (0.6 * k as f32 - 0.9);
                        self.wirf(
                            "spreissel",
                            s.ort + Vector3::UP * (0.1 + 0.3 * k as f32) + if bricht { seite } else { Vector3::ZERO },
                            s.blick + if bricht && k % 2 == 0 { 0. } else { PI },
                        );
                    }
                    let n = if bricht { 16 } else { 6 };
                    for k in 0..n {
                        let quer = (k as f32 / (n - 1) as f32 - 0.5) * if bricht { 2.3 } else { 0.35 };
                        let hoch = if bricht { 0.35 + 1.1 * self.z() } else { 0.24 * (self.z() - 0.5) };
                        let p = s.ort + Vector3::new(quer * s.blick.cos(), hoch, -quer * s.blick.sin());
                        let v = Vector3::new(-s.blick.sin() * 0.7, -0.3, -s.blick.cos() * 0.7);
                        self.sende(Staub::Kampf, p, v, if bricht { 1.3 } else { 0.75 }, 0.5);
                    }
                }
                "boden" => {
                    self.wirf("erde", s.ort, s.blick);
                    self.wirbel(welt, s.ort, s.blick, 3, 0.6);
                }
                // Shut: what lay on the sill is swept up to both sides.
                "torzu" => (0..2).for_each(|k| self.wirbel(welt, s.ort, s.blick + PI * k as f32, 4, 0.5)),
                "ausfall" => self.wirbel(welt, s.ort, s.blick, 5, 0.8),
                "sturz" => self.wirbel(welt, s.ort, s.blick, 12, 1.5),
                "klirrt" => self.wirbel(welt, s.ort, s.blick, 3, 0.4),
                "pfeil" if self.blut => {
                    self.wirf("blut", vor(-0.14, 1.25), s.blick + PI);
                    self.klecks([s.ort.x, s.ort.z], 0.3, welt);
                }
                "wasser" => {
                    self.wirf("wasser", s.ort, s.blick);
                    self.spritze(s.ort);
                }
                "wunde" if self.blut => {
                    // It goes where the blade goes, aside, and not back at the one who strikes.
                    let w = s.blick + if self.z() < 0.5 { 1. } else { -1. } * (0.7 + 0.7 * self.z());
                    self.wirf("blut", vor(0.16, 1.25), w);
                    let (r, g) = (0.4 + 0.6 * self.z(), 0.35 + 0.4 * self.z());
                    self.klecks([s.ort.x + r * w.sin(), s.ort.z + r * w.cos()], g, welt);
                }
                _ => {}
            }
        }
        self.guesse.zeige(dt * tempo);
    }
    /// Prints, stains and chips: who walks where, and what the weather leaves of it.
    #[allow(clippy::too_many_arguments)]
    pub fn spuren(
        &mut self,
        welt: &Welt,
        haeuser: &crate::haeuser::Haeuser,
        leute: &mut crate::leute::Leute,
        tiere: &mut crate::tiere::Tiere,
        hoefe: &crate::hof::Hoefe,
        wetter: landschaft::Wetter,
        fallend: f32,
        dt: f32,
    ) {
        self.flecken.zeige(wetter, fallend, self.blut, dt);
        self.spaene.zeige(wetter, fallend, dt);
        self.faehrte.zeige(welt);
        let weich = self.abdruecke.vergehe(wetter, fallend, dt);
        if dt > 0. {
            let a = &mut self.abdruecke;
            // Whoever wades leaves no prints but splashes.
            let mut geht = |l: crate::abdruck::Laeufer, f: &[(Vector3, f32)]| {
                if weich || welt.land.im_bach([l.ort.x, l.ort.z]) || welt.land.nass([l.ort.x, l.ort.z]) {
                    a.geht(welt, haeuser, wetter, l, f);
                }
            };
            leute.laeufer(welt, &mut geht);
            tiere.laeufer(&mut geht);
            hoefe.wagen.raeder(|l| geht(l, &[]));
        }
        for (p, wucht) in std::mem::take(&mut self.abdruecke.platscht) {
            self.watet(p, wucht);
        }
    }
    /// Blood on the ground; under the fallen a large stain.
    pub fn klecks(&mut self, o: regeln::Ort, gross: f32, welt: &Welt) {
        if self.blut {
            let dreh = self.z() * 6.28;
            self.flecken.lege(welt, crate::fleck::Stoff::Blut, o, [gross; 2], dreh, 1.);
        }
    }
}
