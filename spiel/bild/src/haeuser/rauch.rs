//! Smoke, steam, and the picture that tears them apart. A new kind is one line in `FAHNEN`.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Qualm {
    Kamin,
    /// Over the fire of robbers: green wood, a column high above the trees that gives them away, by the moon as well.
    Saeule,
    /// Over a fire in the open that burns well.
    Feuer,
    /// Off a burning roof, seen from everywhere.
    Brand,
    /// Off charred beams, once the flames are out.
    Schwelt,
    /// From a kettle in the cold: gone before it is above the roof.
    Dampf,
    /// Out of the slats over a kettle that boils.
    Schwaden,
    /// Out of ashes that are nearly cold.
    Faden,
    /// From the pot on the counter of a booth: a wisp that hides nobody who sells.
    Kessel,
    /// Off the dung in the cold, a breath of it.
    Mist,
    /// Out of a village beyond the hills: only a column on the horizon.
    Fern,
}
pub(super) struct Fahne {
    was: Qualm,
    zahl: i32,
    /// How long a puff lives, how fast it rises, and how far it is thrown to the side.
    leben: f32,
    tempo: (f32, f32),
    streu: f32,
    /// How far round its place it begins.
    rund: f32,
    /// How wide a puff is at the end, and what part of that it has at first.
    gross: f32,
    jung: f32,
    /// What the shader makes of it: a column seen from afar, steam, soot; and how far the wind carries it (1: over a chimney).
    saeule: f32,
    dampf: f32,
    schwarz: f32,
    zug: f32,
    bis: f32,
    /// Colour and thickness while young and when it comes apart.
    farben: [[f32; 4]; 2],
}
const HELL: [[f32; 4]; 2] = [[0.6, 0.59, 0.6, 0.42], [0.75, 0.76, 0.8, 0.22]];
#[rustfmt::skip]
pub(super) const FAHNEN: [Fahne; 11] = [
    Fahne { was: Qualm::Kamin,   zahl: 52,  leben: 6.5, tempo: (0.82, 0.93), streu: 7.,  rund: 0.05, gross: 2.3, jung: 0.18, saeule: 0.,  dampf: 0., schwarz: 0.,  zug: 1.,   bis: 150., farben: HELL },
    Fahne { was: Qualm::Saeule,  zahl: 104, leben: 15., tempo: (1.64, 1.78), streu: 4.,  rund: 0.1, gross: 5.6, jung: 0.11, saeule: 1.,  dampf: 0., schwarz: 0.,  zug: 2.4,  bis: 320., farben: HELL },
    Fahne { was: Qualm::Feuer,   zahl: 64,  leben: 9.,  tempo: (1.3, 1.6),   streu: 7.,  rund: 0.25, gross: 3.8, jung: 0.16, saeule: 0.7,  dampf: 0., schwarz: 0.,  zug: 1.4,  bis: 220., farben: [[0.55, 0.52, 0.5, 0.32], [0.72, 0.72, 0.75, 0.2]] },
    Fahne { was: Qualm::Brand,   zahl: 90,  leben: 10., tempo: (1.7, 2.2),   streu: 8.,  rund: 0.9, gross: 5.,  jung: 0.24, saeule: 0.6, dampf: 0., schwarz: 1.,  zug: 1.8,  bis: 320., farben: [[0.10, 0.08, 0.07, 0.8], [0.20, 0.19, 0.19, 0.5]] },
    Fahne { was: Qualm::Schwelt, zahl: 38,  leben: 6.5, tempo: (0.6, 0.85),  streu: 14., rund: 1.5, gross: 2.5, jung: 0.2,  saeule: 0.3, dampf: 0., schwarz: 0.5, zug: 1.,   bis: 160., farben: [[0.42, 0.40, 0.40, 0.46], [0.60, 0.60, 0.62, 0.24]] },
    Fahne { was: Qualm::Dampf,   zahl: 26,  leben: 2.4, tempo: (0.45, 0.52), streu: 7.,  rund: 0.12, gross: 1.,  jung: 0.18, saeule: 0.,  dampf: 1., schwarz: 0.,  zug: 0.22, bis: 60.,  farben: HELL },
    Fahne { was: Qualm::Schwaden, zahl: 34, leben: 3.4, tempo: (0.5, 0.62), streu: 12.,  rund: 0.42, gross: 1.5,  jung: 0.24, saeule: 0.,  dampf: 1., schwarz: 0.,  zug: 0.5, bis: 90.,  farben: [[0.66, 0.65, 0.66, 0.34], [0.78, 0.79, 0.82, 0.16]] },
    Fahne { was: Qualm::Faden,   zahl: 26,  leben: 4.6, tempo: (0.42, 0.55), streu: 5.,  rund: 0.22, gross: 0.8, jung: 0.12, saeule: 0.,  dampf: 0., schwarz: 0.2, zug: 0.7,  bis: 70.,  farben: [[0.55, 0.54, 0.54, 0.2], [0.7, 0.7, 0.73, 0.07]] },
    Fahne { was: Qualm::Kessel,  zahl: 12,  leben: 1.7, tempo: (0.45, 0.52), streu: 7.,  rund: 0.12, gross: 0.42, jung: 0.18, saeule: 0.,  dampf: 1., schwarz: 0.,  zug: 0.22, bis: 60.,  farben: HELL },
    Fahne { was: Qualm::Mist,    zahl: 26,  leben: 2.4, tempo: (0.45, 0.52), streu: 7.,  rund: 0.12, gross: 1.,  jung: 0.18, saeule: 0.,  dampf: 1., schwarz: 0.,  zug: 0.22, bis: 60.,  farben: [[0.6, 0.59, 0.6, 0.13], [0.75, 0.76, 0.8, 0.07]] },
    Fahne { was: Qualm::Fern,    zahl: 70,  leben: 24., tempo: (1.7, 1.9),   streu: 3.,  rund: 0.8, gross: 12., jung: 0.16, saeule: 1.,  dampf: 0., schwarz: 0.,  zug: 2.4,  bis: 540., farben: HELL },
];
/// One material for each kind.
pub(super) fn qualmstoffe() -> [Gd<ShaderMaterial>; FAHNEN.len()] {
    let mut erster = ShaderMaterial::new_gd();
    erster.set_shader(&load::<Shader>("res://shader/rauch.gdshader"));
    erster.set_shader_parameter("rausch", &rausch().to_variant());
    FAHNEN.each_ref().map(|f| {
        let mut m = erster.duplicate_resource();
        for (name, wert) in [("saeule", f.saeule), ("dampf", f.dampf), ("schwarz", f.schwarz), ("zug", f.zug), ("weit", f.bis), ("hoch", f.leben * f.tempo.0)] {
            m.set_shader_parameter(name, &wert.to_variant());
        }
        m
    })
}
/// Lets it smoke or not. What is lit before our eyes begins with its first puff, of anything else the whole column is there.
/// Godot reckons only plumes that are in the picture.
pub fn qualme(r: &mut Gd<GpuParticles3D>, an: bool, frisch: bool) {
    if r.is_emitting() != an {
        if an {
            let voll = r.get_lifetime();
            let gesehen = frisch && r.get_viewport().and_then(|v| v.get_camera_3d()).is_some_and(|k| k.is_position_in_frustum(r.get_global_position()));
            r.set_pre_process_time(if gesehen { 0. } else { voll });
        }
        r.set_emitting(an);
    }
}
impl Haeuser {
    /// Not smoking yet, see `qualme`.
    pub fn qualm(&self, k: &mut Gd<Node3D>, was: Qualm, p: [f32; 3]) -> Gd<GpuParticles3D> {
        use particle_process_material::Parameter as P;
        let i = FAHNEN.iter().position(|f| f.was == was).unwrap_or(0);
        let f = &FAHNEN[i];
        let mut r = GpuParticles3D::new_alloc();
        r.set_amount(f.zahl);
        r.set_use_fixed_seed(true);
        r.set_seed(p[0].to_bits() ^ p[2].to_bits());
        // As far as a storm carries it.
        let (weit, hoch) = (13. * f.zug + f.gross, f.leben * f.tempo.1 + f.gross);
        r.set_visibility_aabb(Aabb::new(Vector3::new(-weit, -1., -weit), Vector3::new(2. * weit, hoch + 1., 2. * weit)));
        r.set_lifetime(f.leben as f64);
        // Half as many steps: it only drifts, and sometimes a whole column is reckoned at once.
        r.set_fixed_fps(15);
        let mut m = ParticleProcessMaterial::new_gd();
        m.set_direction(Vector3::UP);
        m.set_emission_shape(particle_process_material::EmissionShape::SPHERE);
        m.set_emission_sphere_radius(f.rund);
        m.set_spread(f.streu);
        m.set_param_min(P::INITIAL_LINEAR_VELOCITY, f.tempo.0);
        m.set_param_max(P::INITIAL_LINEAR_VELOCITY, f.tempo.1);
        // Where it drifts only the wind decides, in the shader.
        m.set_gravity(Vector3::new(0., 0.03, 0.));
        m.set_param_min(P::ANGLE, -180.);
        m.set_param_max(P::ANGLE, 180.);
        m.set_param_min(P::SCALE, 1.);
        m.set_param_max(P::SCALE, 1.75);
        let mut wuchs = Curve::new_gd();
        wuchs.add_point(Vector2::new(0., f.jung));
        wuchs.add_point(Vector2::new(1., 1.));
        let mut wt = CurveTexture::new_gd();
        wt.set_curve(&wuchs);
        m.set_param_texture(P::SCALE, &wt);
        let farbe = |c: [f32; 4], a: f32| Color::from_rgba(c[0], c[1], c[2], a);
        let [frueh, spaet] = f.farben;
        let mut lauf = Gradient::new_gd();
        lauf.set_color(0, farbe(frueh, 0.));
        lauf.set_color(1, farbe(spaet, 0.));
        lauf.add_point(0.12, farbe(frueh, frueh[3]));
        lauf.add_point(0.55, farbe(spaet, spaet[3]));
        let mut gt = GradientTexture1D::new_gd();
        gt.set_gradient(&lauf);
        m.set_color_ramp(&gt);
        r.set_process_material(&m);
        let mut q = QuadMesh::new_gd();
        q.set_size(Vector2::ONE * f.gross);
        q.set_material(&self.qualmstoffe[i]);
        r.set_draw_pass_mesh(0, &q);
        r.set_position(Vector3::new(p[0], p[1], p[2]));
        r.set_emitting(false);
        r.set_cast_shadows_setting(Wurf::OFF);
        sicht(&r, 0., f.bis);
        k.add_child(&r);
        r
    }
}
/// Clouds that repeat after one, from 0 to 1.
pub fn schlieren(x: f32, y: f32) -> f32 {
    let wuerfel = |i: i32, j: i32, n: i32| {
        let h = (i.rem_euclid(n) as u32).wrapping_mul(0x9e37_79b1) ^ (j.rem_euclid(n) as u32).wrapping_mul(0x85eb_ca77) ^ (n as u32).wrapping_mul(0xc2b2_ae3d);
        let h = (h ^ h >> 15).wrapping_mul(0x2c1b_3c6d);
        ((h ^ h >> 13) & 0xffff) as f32 / 65535.
    };
    let mut summe = 0.;
    for (n, k) in [(4, 0.5), (8, 0.27), (16, 0.15), (32, 0.08)] {
        let (u, v) = (x * n as f32, y * n as f32);
        let (i, j) = (u.floor(), v.floor());
        let [a, b] = [u - i, v - j].map(|t| t * t * (3. - 2. * t));
        let w = |di, dj| wuerfel(i as i32 + di, j as i32 + dj, n);
        summe += k * ((w(0, 0) * (1. - a) + w(1, 0) * a) * (1. - b) + (w(0, 1) * (1. - a) + w(1, 1) * a) * b);
    }
    ((summe - 0.5) * 1.55 + 0.5).clamp(0., 1.)
}
/// What smoke, steam and flour are torn apart with.
pub fn rausch() -> Gd<ImageTexture> {
    let n = 128;
    let mut d = PackedByteArray::new();
    d.resize(n * n);
    for (i, p) in d.as_mut_slice().iter_mut().enumerate() {
        *p = (255. * schlieren((i % n) as f32 / n as f32, (i / n) as f32 / n as f32)) as u8;
    }
    let mut b = Image::create_from_data(n as i32, n as i32, false, image::Format::L8, &d).unwrap();
    b.generate_mipmaps();
    ImageTexture::create_from_image(&b).unwrap()
}
/// A soft puff.
pub fn wolke() -> Gd<ImageTexture> {
    let n = 64;
    let mut d = PackedByteArray::new();
    d.resize(n * n * 4);
    for (i, p) in d.as_mut_slice().chunks_exact_mut(4).enumerate() {
        let (x, y) = ((i % n) as f32 / 31.5 - 1., (i / n) as f32 / 31.5 - 1.);
        // Torn at the rim and thin in places: a puff, not a ball.
        let grob = schlieren(x * 0.22 + 0.3, y * 0.22 + 0.6);
        let fein = schlieren(x * 0.5 + 0.1 + 0.3 * grob, y * 0.5);
        let a = (1.25 - 1.1 * x.hypot(y) - 1.1 * (grob - 0.5)).clamp(0., 1.) * (1. - x.hypot(y).powi(6)).max(0.);
        let a = ((a * (0.35 + 1.3 * fein) - 0.12) / 0.88).clamp(0., 1.);
        p.copy_from_slice(&[255, 255, 255, (255. * a * a * (3. - 2. * a)) as u8]);
    }
    let mut b = Image::create_from_data(n as i32, n as i32, false, image::Format::RGBA8, &d).unwrap();
    b.generate_mipmaps();
    ImageTexture::create_from_image(&b).unwrap()
}
