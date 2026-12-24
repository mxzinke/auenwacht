//! What stands only for a while: market stalls, the feast, masons' yards, robbers' camps.
//! It is put up piece by piece and taken down the same way.
use crate::formen::{Stoffe, lage, netz, sicht};
use crate::haeuser::{Haeuser, wolke};
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::*;
use godot::prelude::*;
use regeln::markt::Gast;
use regeln::{Art, Ort, Ware, Welt};
use std::collections::HashMap;
use zimmerei::Zier;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Was {
    Stand(u8),
    Zier(Zier),
}
struct Soll {
    was: Was,
    saat: u64,
    ort: Ort,
    dreh: f32,
    /// Seconds until it stands, and how far it may grow.
    zeit: f32,
    bis: f32,
}
struct Stueck {
    knoten: Gd<Node3D>,
    teile: Vec<Gd<MeshInstance3D>>,
    raeder: Vec<(Gd<MeshInstance3D>, Vector3)>,
    lampen: Vec<Gd<OmniLight3D>>,
    feuer: Vec<Gd<GpuParticles3D>>,
    brennt: bool,
    steht: f32,
    ziel: f32,
    zeit: f32,
    licht: f32,
}
pub struct Aufbauten {
    wurzel: Gd<Node3D>,
    formen: HashMap<(Was, u64), zimmerei::Bau>,
    alle: HashMap<u64, Stueck>,
    flamme: Gd<StandardMaterial3D>,
    takt: f32,
    zeit: f32,
}
const QUER: f32 = std::f32::consts::FRAC_PI_2;

fn sorte(g: Gast) -> u8 {
    match g {
        Gast::Kraemer => 5,
        Gast::Salzfuhrmann => 0,
        Gast::Tuchhaendlerin => 4,
        Gast::Kornhaendler => 2,
    }
}
fn soll(welt: &Welt) -> Vec<(u64, Soll)> {
    let mut v = vec![];
    let mut her = |id: u64, was: Was, saat: u64, ort: Ort, dreh: f32, zeit: f32, bis: f32| v.push((id, Soll { was, saat, ort, dreh, zeit, bis }));
    for h in welt.haendler.iter().filter(|h| h.da) {
        let dreh = (h.blick[0] - h.platz[0]).atan2(h.blick[1] - h.platz[1]);
        let o = [h.platz[0] + 0.372 * dreh.sin(), h.platz[1] + 0.372 * dreh.cos()];
        her(1 << 40 | h.id as u64, Was::Stand(sorte(h.gast)), h.id as u64, o, dreh, 9., 1.);
    }
    for s in welt.staende.iter().filter(|s| s.da) {
        let dreh = (s.blick[0] - s.platz[0]).atan2(s.blick[1] - s.platz[1]);
        let n = match s.ware {
            Ware::Brot => 1,
            Ware::Kohl => 2,
            Ware::Bier => 3,
            Ware::Tuch => 4,
            Ware::Werkzeug => 5,
            _ => 0,
        };
        let o = [s.platz[0] + 0.372 * dreh.sin(), s.platz[1] + 0.372 * dreh.cos()];
        her(6 << 40 | s.ware as u64, Was::Stand(n), welt.tag() as u64 + s.ware as u64, o, dreh, 9., 1.);
    }
    if let Some(m) = welt.bauten.iter().find(|b| b.art == Art::Marktplatz && b.fertig()) {
        let mut am = |nr: u64, z: Zier, p: Ort, dreh: f32, zeit: f32| her(2 << 40 | nr, Was::Zier(z), nr, m.welt(p), m.dreh + dreh, zeit, 1.);
        am(0, Zier::Marktglocke, [7.8, -7.6], -0.6, 6.);
        if welt.haendler.iter().any(|h| h.da) || welt.jahrmarkt() || welt.fest > 0. {
            for (k, p) in [[-8., 8.], [8., 8.], [-8., -8.]].into_iter().enumerate() {
                am(1 + k as u64, Zier::Marktfaehnchen, p, 0.4 * k as f32, 5.);
            }
        }
        if let Some((o, d)) = welt.buehne() {
            am(12, Zier::Lichterkette, [0., 8.4], 0., 10.);
            am(13, Zier::Lichterkette, [8.4, 0.], QUER, 10.);
            am(14, Zier::Lichterkette, [-8.4, 0.], QUER, 10.);
            for (nr, z, w, r, zeit) in [(9, Zier::Maibaum, 0.56, 7.2, 14.), (10, Zier::Fasstisch, -0.56, 7.4, 4.), (11, Zier::Fasstisch, 2.6, 7.2, 4.)] {
                her(2 << 40 | nr, Was::Zier(z), nr, m.neben_buehne(w, r), 0.3 * nr as f32, zeit, 1.);
            }
            her(2 << 40 | 8, Was::Zier(Zier::Buehne), 0, o, d, 16., 1.);
        }
    }
    for b in welt.bauten.iter().filter(|b| b.art.burgteil()) {
        for (k, z, p, d) in [(0, Zier::Kran, [0.4, -0.6], 0.), (1, Zier::Kalkgrube, [-3.4, 1.4], 0.2), (2, Zier::Bretterstapel, [4.2, 1.6], 1.2)] {
            her(3 << 40 | (b.id as u64) << 4 | k, Was::Zier(z), k, b.welt(p), b.dreh + d, 20., (b.deckel().max(b.fortschritt) * 6.).min(1.));
        }
    }
    // A scaffold along the back wall of whatever is big enough.
    for b in welt.bauten.iter().filter(|b| b.fortschritt > 0.16 && b.fortschritt < 0.94 && !b.abriss && !b.art.offen()) {
        let m = b.art.plan().mass;
        if m[0] * m[1] >= 60. {
            her(4 << 40 | b.id as u64, Was::Zier(Zier::Geruest), b.saat, b.welt([0., -m[1] / 2. - 0.9]), b.dreh + std::f32::consts::PI, 14., 1.);
        }
    }
    for b in welt.banden.iter().filter(|b| b.lager.is_some()) {
        let mut um = |nr: u64, z: Zier, w: f32, r: f32| {
            her(5 << 40 | (b.id as u64) << 4 | nr, Was::Zier(z), nr, [b.start[0] + r * w.sin(), b.start[1] + r * w.cos()], w + std::f32::consts::PI, 8., 1.)
        };
        um(0, Zier::Lagerfeuer, 0., 0.);
        for (k, w) in regeln::kampf::STAEMME.into_iter().enumerate() {
            um(1 + k as u64, Zier::Sitzstamm, w, regeln::kampf::STAMMKREIS);
        }
        for (k, w) in [1.6f32, 3.7, 5.7].into_iter().enumerate().take(1 + b.koepfe as usize / 2) {
            um(4 + k as u64, Zier::Zelt, w, 5.1);
        }
        um(8, Zier::Beutehaufen, 4.7, 4.4);
    }
    v
}
impl Aufbauten {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Aufbauten");
        eltern.add_child(&wurzel);
        let mut f = StandardMaterial3D::new_gd();
        f.set_transparency(base_material_3d::Transparency::ALPHA);
        f.set_blend_mode(base_material_3d::BlendMode::ADD);
        f.set_shading_mode(base_material_3d::ShadingMode::UNSHADED);
        f.set_billboard_mode(base_material_3d::BillboardMode::PARTICLES);
        f.set_flag(base_material_3d::Flags::ALBEDO_FROM_VERTEX_COLOR, true);
        f.set_texture(base_material_3d::TextureParam::ALBEDO, &wolke());
        Self { wurzel, formen: HashMap::new(), alle: HashMap::new(), flamme: f, takt: 0., zeit: 0. }
    }
    fn stelle(&mut self, welt: &Welt, s: &Soll, haeuser: &Haeuser, stoffe: &Stoffe, sofort: bool) -> Stueck {
        let saat = s.saat % 3;
        let bau = self.formen.entry((s.was, saat)).or_insert_with(|| match s.was {
            Was::Stand(n) => zimmerei::stand(n, saat),
            Was::Zier(z) => zimmerei::ziere(z, saat),
        });
        let mut k = Node3D::new_alloc();
        let [a, b] = bau.mass.map(|m| m * 0.45);
        let (si, c) = s.dreh.sin_cos();
        let ecke = |x: f32, z: f32| welt.land.y([s.ort[0] + x * c + z * si, s.ort[1] - x * si + z * c]);
        // Stands level, so that no post hangs in the air.
        let y = [ecke(0., 0.), ecke(a, b), ecke(-a, b), ecke(a, -b), ecke(-a, -b)].into_iter().fold(0., |t, y| t + y / 5.);
        k.set_transform(lage(s.ort, y + 0.02, s.dreh));
        let (nah, fern) = (netz(&bau.nah, stoffe), netz(&bau.fern, stoffe));
        let mut teile = vec![];
        for (mesh, von, bis, wurf) in [(&nah, 0., 42., Wurf::OFF), (&fern, 42., 170., Wurf::OFF), (&fern, 0., 90., Wurf::SHADOWS_ONLY)] {
            let mut m = MeshInstance3D::new_alloc();
            m.set_mesh(mesh);
            m.set_cast_shadows_setting(wurf);
            sicht(&m, von, bis);
            k.add_child(&m);
            teile.push(m);
        }
        let v = |p: [f32; 3]| Vector3::new(p[0], p[1], p[2]);
        let raeder = bau
            .dreht
            .iter()
            .map(|d| {
                let mut m = MeshInstance3D::new_alloc();
                m.set_mesh(&netz(&d.netz, stoffe));
                m.set_position(v(d.ort));
                sicht(&m, 0., 90.);
                k.add_child(&m);
                teile.push(m.clone());
                (m, v(d.achse).normalized())
            })
            .collect();
        let brennt = s.was == Was::Zier(Zier::Lagerfeuer);
        // A string of lights needs two lamps, not eight.
        let n = bau.lichter.len();
        let lampen = (0..n.min(2))
            .map(|i| {
                let mut o = OmniLight3D::new_alloc();
                o.set_color(Color::from_rgb(1., if brennt { 0.52 } else { 0.64 }, if brennt { 0.2 } else { 0.32 }));
                o.set_param(light_3d::Param::RANGE, if brennt { 11. } else { 7. });
                o.set_param(light_3d::Param::ATTENUATION, 1.2);
                o.set_position(v(bau.lichter[(i * 2 + 1) * n / (2 * n.min(2))]));
                o.set_visible(false);
                k.add_child(&o);
                o
            })
            .collect();
        let mut feuer: Vec<_> = bau.rauch.iter().map(|p| haeuser.schornstein(&mut k, *p)).collect();
        if brennt {
            feuer.push(flammen(&self.flamme, &mut k));
            if let Some(mut s) = crate::formen::lade::<AudioStreamMp3>("res://klang/bonfire.mp3") {
                s.set_loop(true);
                let mut t = AudioStreamPlayer3D::new_alloc();
                t.set_bus("Klang");
                t.set_stream(&s);
                t.set_unit_size(4.);
                t.set_max_distance(45.);
                t.set_autoplay(true);
                k.add_child(&t);
            }
        }
        self.wurzel.add_child(&k);
        Stueck { knoten: k, teile, raeder, lampen, feuer, brennt, steht: if sofort { 1. } else { 0. }, ziel: 0., zeit: s.zeit, licht: -1. }
    }
    pub fn zeige(&mut self, welt: &Welt, haeuser: &Haeuser, abend: f32, tempo: f32, dt: f32) {
        self.takt -= dt;
        self.zeit += dt;
        if self.takt <= 0. {
            let anfang = self.alle.is_empty() && self.zeit < 0.5;
            self.takt = 0.4;
            for s in self.alle.values_mut() {
                s.ziel = 0.;
            }
            for (id, s) in soll(welt) {
                if !self.alle.contains_key(&id) {
                    let mut neu = self.stelle(welt, &s, haeuser, &haeuser.stoffe, anfang);
                    zeige_bis(&mut neu.teile, neu.steht);
                    self.alle.insert(id, neu);
                }
                self.alle.get_mut(&id).unwrap().ziel = s.bis;
            }
        }
        self.alle.retain(|_, s| {
            if s.steht != s.ziel {
                let k = dt * tempo / s.zeit;
                s.steht += (s.ziel - s.steht).clamp(-k * 1.4, k);
                zeige_bis(&mut s.teile, s.steht);
                if s.steht <= 0. && s.ziel <= 0. {
                    s.knoten.queue_free();
                    return false;
                }
            }
            let an = s.steht > 0.9;
            let hell = if !an {
                0.
            } else if s.brennt {
                // Fire burns by day too, and never still.
                (0.35 + 1.1 * abend) * (1. + 0.13 * (self.zeit * 9.7).sin() + 0.09 * (self.zeit * 23.1).sin())
            } else {
                abend
            };
            if (hell - s.licht).abs() > 0.015 {
                s.licht = hell;
                for l in &mut s.lampen {
                    l.set_visible(hell > 0.03);
                    l.set_param(light_3d::Param::ENERGY, 1.9 * hell);
                }
                for t in &mut s.teile {
                    t.set_instance_shader_parameter("licht", &hell.min(1.).to_variant());
                }
            }
            for f in &mut s.feuer {
                if f.is_emitting() != an {
                    f.set_emitting(an);
                }
            }
            for (r, achse) in &mut s.raeder {
                if an {
                    r.rotate_object_local(*achse, 0.35 * dt * tempo);
                }
            }
            true
        });
    }
}
fn zeige_bis(teile: &mut [Gd<MeshInstance3D>], f: f32) {
    for t in teile {
        t.set_instance_shader_parameter("fortschritt", &f.to_variant());
    }
}
fn flammen(stoff: &Gd<StandardMaterial3D>, k: &mut Gd<Node3D>) -> Gd<GpuParticles3D> {
    use particle_process_material::Parameter as P;
    let mut r = GpuParticles3D::new_alloc();
    r.set_amount(26);
    r.set_lifetime(0.75);
    let mut m = ParticleProcessMaterial::new_gd();
    m.set_emission_shape(particle_process_material::EmissionShape::SPHERE);
    m.set_emission_sphere_radius(0.2);
    m.set_direction(Vector3::UP);
    m.set_spread(12.);
    m.set_param_min(P::INITIAL_LINEAR_VELOCITY, 0.7);
    m.set_param_max(P::INITIAL_LINEAR_VELOCITY, 1.5);
    m.set_gravity(Vector3::new(0.1, 0.6, 0.05));
    m.set_param_min(P::ANGLE, -180.);
    m.set_param_max(P::ANGLE, 180.);
    m.set_param_min(P::SCALE, 0.6);
    m.set_param_max(P::SCALE, 1.1);
    let mut wuchs = Curve::new_gd();
    wuchs.add_point(Vector2::new(0., 1.));
    wuchs.add_point(Vector2::new(1., 0.15));
    let mut wt = CurveTexture::new_gd();
    wt.set_curve(&wuchs);
    m.set_param_texture(P::SCALE, &wt);
    let mut lauf = Gradient::new_gd();
    lauf.set_color(0, Color::from_rgba(1., 0.62, 0.2, 0.));
    lauf.set_color(1, Color::from_rgba(0.75, 0.1, 0.02, 0.));
    lauf.add_point(0.15, Color::from_rgba(1., 0.7, 0.26, 0.85));
    lauf.add_point(0.6, Color::from_rgba(1., 0.33, 0.06, 0.5));
    let mut gt = GradientTexture1D::new_gd();
    gt.set_gradient(&lauf);
    m.set_color_ramp(&gt);
    r.set_process_material(&m);
    let mut q = QuadMesh::new_gd();
    q.set_size(Vector2::new(0.42, 0.5));
    q.set_material(stoff);
    r.set_draw_pass_mesh(0, &q);
    r.set_position(Vector3::new(0., 0.22, 0.));
    r.set_emitting(false);
    r.set_cast_shadows_setting(Wurf::OFF);
    sicht(&r, 0., 90.);
    k.add_child(&r);
    r
}
