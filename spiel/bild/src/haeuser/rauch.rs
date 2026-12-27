//! Smoke, steam, and the picture that tears them apart.
use super::*;

/// How old smoke over a roof gets, in seconds.
pub(super) const RAUCH_LEBT: f64 = 6.5;

impl Haeuser {
    pub fn schornstein(&self, k: &mut Gd<Node3D>, p: [f32; 3]) -> Gd<GpuParticles3D> {
        self.rauch(k, p, false)
    }
    /// What rises from a kettle in the cold: gone before it is above the roof.
    pub fn dampf(&self, k: &mut Gd<Node3D>, p: [f32; 3]) -> Gd<GpuParticles3D> {
        let mut r = self.rauch(k, p, false);
        r.set_amount(26);
        r.set_lifetime(2.4);
        r.set_scale(Vector3::new(0.42, 0.55, 0.42));
        if let Some(mut q) = r.get_draw_pass_mesh(0) {
            q.surface_set_material(0, &self.dampfstoff);
        }
        sicht(&r, 0., 60.);
        r
    }
    /// Smoke over a fire of robbers: green wood, a column high above the trees that gives them away, by the moon as well.
    pub fn rauchsaeule(&self, k: &mut Gd<Node3D>, p: [f32; 3]) -> Gd<GpuParticles3D> {
        self.rauch(k, p, true)
    }
    fn rauch(&self, k: &mut Gd<Node3D>, p: [f32; 3], saeule: bool) -> Gd<GpuParticles3D> {
        let mut r = GpuParticles3D::new_alloc();
        r.set_amount(if saeule { 104 } else { 52 });
        r.set_use_fixed_seed(true);
        r.set_seed(p[0].to_bits() ^ p[2].to_bits());
        let (weit, hoch, leben) = if saeule { (24., 38., 15.) } else { (10., 11., RAUCH_LEBT) };
        r.set_visibility_aabb(Aabb::new(Vector3::new(-weit, -1., -weit), Vector3::new(2. * weit, hoch + 1., 2. * weit)));
        r.set_lifetime(leben);
        // Half as many steps: it only drifts, and a whole column is reckoned at once when a chimney comes into view, see `zeige`.
        if !saeule {
            r.set_fixed_fps(15);
        }
        r.set_pre_process_time(if saeule { 14. } else { 3.2 });
        let mut m = ParticleProcessMaterial::new_gd();
        m.set_direction(Vector3::UP);
        m.set_spread(if saeule { 4. } else { 7. });
        m.set_param_min(particle_process_material::Parameter::INITIAL_LINEAR_VELOCITY, if saeule { 1.64 } else { 0.82 });
        m.set_param_max(particle_process_material::Parameter::INITIAL_LINEAR_VELOCITY, if saeule { 1.78 } else { 0.93 });
        m.set_gravity(if saeule { Vector3::new(0.03, 0., 0.02) } else { Vector3::new(0.16, 0.03, 0.09) });
        m.set_param_min(particle_process_material::Parameter::ANGLE, -180.);
        m.set_param_max(particle_process_material::Parameter::ANGLE, 180.);
        m.set_param_min(particle_process_material::Parameter::SCALE, 1.);
        m.set_param_max(particle_process_material::Parameter::SCALE, 1.75);
        let mut wuchs = Curve::new_gd();
        wuchs.add_point(Vector2::new(0., if saeule { 0.11 } else { 0.18 }));
        wuchs.add_point(Vector2::new(1., 1.));
        let mut wt = CurveTexture::new_gd();
        wt.set_curve(&wuchs);
        m.set_param_texture(particle_process_material::Parameter::SCALE, &wt);
        let mut lauf = Gradient::new_gd();
        lauf.set_color(0, Color::from_rgba(0.62, 0.6, 0.6, 0.));
        lauf.set_color(1, Color::from_rgba(0.8, 0.82, 0.86, 0.));
        lauf.add_point(0.12, Color::from_rgba(0.6, 0.59, 0.6, 0.42));
        lauf.add_point(0.55, Color::from_rgba(0.75, 0.76, 0.8, 0.22));
        let mut gt = GradientTexture1D::new_gd();
        gt.set_gradient(&lauf);
        m.set_color_ramp(&gt);
        r.set_process_material(&m);
        let mut q = QuadMesh::new_gd();
        q.set_size(Vector2::ONE * if saeule { 5.6 } else { 2.3 });
        q.set_material(if saeule { &self.saeulenstoff } else { &self.rauchstoff });
        r.set_draw_pass_mesh(0, &q);
        r.set_position(Vector3::new(p[0], p[1], p[2]));
        r.set_emitting(false);
        r.set_cast_shadows_setting(Wurf::OFF);
        sicht(&r, 0., if saeule { 320. } else { 150. });
        k.add_child(&r);
        r
    }
}
/// Clouds that repeat after one, from 0 to 1.
pub(super) fn schlieren(x: f32, y: f32) -> f32 {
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
