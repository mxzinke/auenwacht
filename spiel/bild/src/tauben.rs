//! Pigeons on the ledge of the bell tower. They sit, preen and look about, and when the bell begins they are off, round the tower
//! until it is quiet again. A flock is one mesh drawn a few times; wings, heads and legs move in taube.gdshader.
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::mesh::{ArrayType as A, PrimitiveType};
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::*;
use godot::prelude::*;
use regeln::Welt;
use std::f32::consts::{PI, TAU};
use zimmerei::glockenturm::{BODEN, TAUBENRAND};

/// Where they sit: angle round the tower and how far out, between the posts and away from the rope.
const SITZE: [[f32; 2]; 11] = [[-0.24, 0.02], [0.05, -0.03], [0.21, 0.03], [0.92, 0.], [1.18, 0.03], [2.0, 0.02], [2.3, -0.02], [2.93, 0.03], [3.12, 0.], [4.02, 0.02], [4.38, 0.]];
/// What they wear, as factors on the paint. Most are blue-grey. Another one is a line here.
const GEFIEDER: [[f32; 3]; 6] = [[1.; 3], [0.92, 0.94, 0.98], [1.12, 1.1, 1.08], [0.62, 0.63, 0.68], [1.5, 0.86, 0.66], [2.1, 2., 1.86]];
/// Larger than life by so much, or nobody would see them from above.
const GROSS: f32 = 1.2;
/// Seconds until one is out of the way of posts and eaves, and as long to come back in.
const AUFFLUG: f32 = 2.4;
/// From here on one does not see them any more.
const WEIT: f32 = 140.;

struct Taube {
    sitz: Vector3,
    winkel: f32,
    los: f32,
    /// Seconds since the flock rose, less than 0 while this one has not noticed yet. None: it sits.
    fliegt: Option<f32>,
    dauer: f32,
}
pub struct Tauben {
    schar: Gd<MultiMesh>,
    alle: Vec<Taube>,
    geschreckt: bool,
    /// Seconds until they feel like a round of their own.
    lust: f32,
    los: u32,
    /// Whether they sleep, as the picture has it.
    schlaf: f32,
}
fn weich(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
impl Tauben {
    pub fn neu(k: &mut Gd<Node3D>, saat: u64) -> Self {
        let mut schar = MultiMesh::new_gd();
        schar.set_transform_format(TransformFormat::TRANSFORM_3D);
        schar.set_use_colors(true);
        schar.set_use_custom_data(true);
        schar.set_mesh(&form());
        schar.set_instance_count(SITZE.len() as i32);
        let mut knoten = MultiMeshInstance3D::new_alloc();
        knoten.set_multimesh(&schar);
        knoten.set_cast_shadows_setting(Wurf::ON);
        knoten.set_custom_aabb(Aabb::new(Vector3::new(-9., 5., -9.), Vector3::new(18., 13., 18.)));
        crate::formen::sicht(&knoten, 0., WEIT);
        k.add_child(&knoten);
        let mut s = Self { schar, alle: vec![], geschreckt: false, lust: 40., los: saat as u32 | 1, schlaf: -1. };
        for (i, [a, r]) in SITZE.into_iter().enumerate() {
            let los = s.zufall();
            let c = GEFIEDER[(los * 9.) as usize % GEFIEDER.len()];
            s.schar.set_instance_color(i as i32, Color::from_rgb(c[0], c[1], c[2]));
            let r = TAUBENRAND + r;
            // Tails to the bell, more or less.
            s.alle.push(Taube { sitz: Vector3::new(r * a.sin(), BODEN, r * a.cos()), winkel: a, los, fliegt: None, dauer: 0. });
            s.setze(i);
        }
        s
    }
    fn zufall(&mut self) -> f32 {
        self.los = self.los.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.los >> 8) as f32 / (1 << 24) as f32
    }
    /// Down on its place. The shader does the rest by its number: `x` wings, `y` sleep, `z` its number, `w` the beat.
    fn setze(&mut self, i: usize) {
        let t = &self.alle[i];
        let blick = t.winkel + (t.los - 0.5) * 2.2;
        let b = Basis::from_axis_angle(Vector3::UP, blick).scaled(Vector3::ONE * GROSS * (0.94 + 0.12 * t.los));
        self.schar.set_instance_transform(i as i32, Transform3D::new(b, t.sitz));
        self.schar.set_instance_custom_data(i as i32, Color::from_rgba(0., self.schlaf.max(0.), t.los, 0.));
    }
    fn auf(&mut self, dauer: f32, zoegert: f32) {
        for i in 0..self.alle.len() {
            let (z, d) = (self.zufall(), self.zufall());
            if self.alle[i].fliegt.is_none() {
                (self.alle[i].fliegt, self.alle[i].dauer) = (Some(-zoegert * z), dauer * (1. + 0.25 * d));
            }
        }
    }
    /// Where one is `t` seconds after it rose: off its place outwards and only then up, round the tower a few times, and in again where it came out.
    fn bahn(t: f32, x: &Taube) -> Vector3 {
        let runden = (x.dauer / 6.5).round().max(1.) * if x.dauer > 0. { 1. } else { 0. };
        let a = x.winkel + TAU * runden * weich_an(t / x.dauer);
        let weit = 6.2 + 1.5 * (0.7 * t + 9. * x.los).sin() + 1.3 * (x.los - 0.5);
        let hoch = 5.4 + 1.1 * (0.43 * t + 5. * x.los).sin() + 2.2 * (x.los * 7.3).fract();
        let draussen = weich(t / AUFFLUG).min(weich((x.dauer - t) / (1.3 * AUFFLUG)));
        let r = x.sitz.x.hypot(x.sitz.z);
        let r = r + (weit - r) * draussen;
        Vector3::new(r * a.sin(), x.sitz.y + hoch * draussen.powf(1.5), r * a.cos())
    }
    pub fn zeige(&mut self, welt: &Welt, laut: bool, dt: f32) {
        let h = welt.stunde();
        let schlaf = (h < 5.2 || h > 20.5) as u8 as f32;
        if laut && !self.geschreckt {
            self.auf(24., 0.9);
        }
        self.geschreckt = laut;
        self.lust -= dt;
        if self.lust < 0. {
            self.lust = 70. + 120. * self.zufall();
            // Nobody flies for fun at night or in the wet.
            if (7. ..18.5).contains(&h) && !welt.himmel().faellt(welt.zeit) {
                self.auf(13., 1.8);
            }
        }
        if schlaf != self.schlaf {
            self.schlaf = schlaf;
            (0..self.alle.len()).filter(|&i| self.alle[i].fliegt.is_none()).collect::<Vec<_>>().into_iter().for_each(|i| self.setze(i));
        }
        for i in 0..self.alle.len() {
            let Some(t) = self.alle[i].fliegt.as_mut() else { continue };
            *t += dt;
            let t = *t;
            if t < 0. {
                continue;
            }
            let x = &self.alle[i];
            if t >= x.dauer {
                self.alle[i].fliegt = None;
                self.setze(i);
                continue;
            }
            let (p, q) = (Self::bahn(t, x), Self::bahn(t + 0.06, x));
            let vor = crate::formen::richtung(q - p, Vector3::BACK);
            let flach = crate::formen::richtung(Vector3::new(vor.x, 0., vor.z), Vector3::BACK);
            // Upright when it brakes, and leaning into the bend.
            let (rauf, heim) = (1. - weich(t / 1.2), 1. - weich((x.dauer - t) / 1.6));
            let sitzt = Basis::from_axis_angle(Vector3::UP, x.winkel + (x.los - 0.5) * 2.2);
            let quer = Vector3::UP.cross(flach);
            let neigt = -(vor.y.clamp(-0.5, 0.7) * 0.7 + 0.5 * heim);
            let b = Basis::from_axis_angle(quer, neigt) * Basis::from_axis_angle(flach, -0.35 * (1. - rauf.max(heim))) * Basis::from_cols(quer, Vector3::UP, flach);
            let da = weich(t / 0.35).min(weich((x.dauer - t) / 0.45));
            let b = Transform3D::new(b, p);
            let b = crate::formen::dazwischen(&Transform3D::new(sitzt, p), &b, da);
            let gross = Vector3::ONE * GROSS * (0.94 + 0.12 * x.los);
            // They glide when they are up and going down a little.
            let gleitet = weich(((0.9 * t + 11. * x.los).sin() - 0.45) * 4.) * (1. - rauf.max(heim));
            let schlag = (t * (5.6 + 0.8 * x.los) + x.los).fract();
            self.schar.set_instance_transform(i as i32, Transform3D::new(b.basis * Basis::from_scale(gross), b.origin));
            self.schar.set_instance_custom_data(i as i32, Color::from_rgba(da * (1. - 0.75 * gleitet), 0., x.los, schlag));
        }
    }
}
/// From rest into an even pace and back to rest, 0 to 1.
fn weich_an(x: f32) -> f32 {
    const R: f32 = 0.12;
    let x = x.clamp(0., 1.);
    let v = 1. / (1. - R);
    if x < R {
        v * x * x / (2. * R)
    } else if x > 1. - R {
        1. - v * (1. - x) * (1. - x) / (2. * R)
    } else {
        v * (x - R / 2.)
    }
}

/// Corners for the mesh. `teil` says what moves it: x 1 head, 2 legs, 3 wing, 4 folded wing; y how far along; z which side.
#[derive(Default)]
struct Netz {
    ort: PackedVector3Array,
    normale: PackedVector3Array,
    farbe: PackedColorArray,
    uv: PackedVector2Array,
    uv2: PackedVector2Array,
    kante: PackedInt32Array,
}
impl Netz {
    fn ecke(&mut self, p: Vector3, n: Vector3, c: [f32; 3], teil: [f32; 3]) -> i32 {
        self.ort.push(p);
        self.normale.push(crate::formen::richtung(n, Vector3::UP));
        self.farbe.push(Color::from_rgb(c[0], c[1], c[2]));
        self.uv.push(Vector2::new(teil[0], teil[1]));
        self.uv2.push(Vector2::new(teil[2], 0.));
        self.ort.len() as i32 - 1
    }
    /// A skin over rings along z: middle height, half width, half height. `malt` knows ring and angle, 0 is the back.
    fn schlauch(&mut self, ringe: &[[f32; 4]], n: i32, teil: f32, malt: impl Fn(usize, f32) -> [f32; 3]) {
        let ab = self.ort.len() as i32;
        for (i, &[z, y, b, h]) in ringe.iter().enumerate() {
            let (v, z2) = (ringe[i.saturating_sub(1)], ringe[(i + 1).min(ringe.len() - 1)]);
            let steil = (z2[2] - v[2]) / (z2[0] - v[0]).abs().max(1e-3) * (z2[0] - v[0]).signum();
            for j in 0..n {
                let a = TAU * j as f32 / n as f32;
                let (s, c) = a.sin_cos();
                self.ecke(Vector3::new(b * s, y + h * c, z), Vector3::new(s / b.max(0.004), c / h.max(0.004), -steil / b.max(0.02)), malt(i, a), [teil, 0., 0.]);
                if i > 0 {
                    let (k, l) = (ab + (i as i32 - 1) * n, ab + i as i32 * n);
                    let j2 = (j + 1) % n;
                    [k + j, l + j, k + j2, k + j2, l + j, l + j2].into_iter().for_each(|e| self.kante.push(e));
                }
            }
        }
    }
}
/// Beak to +z, feet on 0, a third of a metre long.
fn form() -> Gd<ArrayMesh> {
    const BLAU: [f32; 3] = [0.30, 0.34, 0.42];
    const HELL: [f32; 3] = [0.43, 0.47, 0.54];
    const DUNKEL: [f32; 3] = [0.085, 0.095, 0.13];
    const BINDE: [f32; 3] = [0.03, 0.03, 0.04];
    const ROT: [f32; 3] = [0.55, 0.12, 0.09];
    let mut n = Netz::default();
    // Tail, rump, back, breast, neck.
    let rumpf = [
        [-0.205, 0.088, 0.03, 0.004],
        [-0.17, 0.092, 0.034, 0.009],
        [-0.12, 0.1, 0.034, 0.017],
        [-0.075, 0.105, 0.045, 0.034],
        [-0.02, 0.107, 0.059, 0.051],
        [0.035, 0.112, 0.061, 0.056],
        [0.075, 0.124, 0.05, 0.051],
        [0.1, 0.146, 0.034, 0.037],
    ];
    n.schlauch(&rumpf, 12, 0., |i, a| match i {
        0 => BINDE,
        1 => BLAU,
        // The white rump shows when they fly up.
        2 | 3 if a.cos() > 0.2 => [0.72, 0.74, 0.76],
        2..=5 => HELL,
        _ => BLAU,
    });
    let hals = [
        [0.085, 0.13, 0.04, 0.045],
        [0.098, 0.165, 0.026, 0.029],
        [0.104, 0.19, 0.0225, 0.025],
        [0.112, 0.212, 0.024, 0.0245],
        [0.126, 0.215, 0.021, 0.02],
        [0.139, 0.211, 0.011, 0.011],
    ];
    // Green and purple round the neck.
    n.schlauch(&hals, 10, 1., |i, a| match i {
        0 => {
            if a.cos() > 0. {
                [0.17, 0.12, 0.27]
            } else {
                [0.22, 0.15, 0.25]
            }
        }
        1 => [0.05, 0.21, 0.15],
        _ => DUNKEL,
    });
    n.schlauch(
        &[[0.135, 0.211, 0.0075, 0.007], [0.152, 0.206, 0.005, 0.0045], [0.162, 0.201, 0.001, 0.001]],
        6,
        1.,
        |i, _| if i == 0 { [0.6, 0.58, 0.55] } else { [0.12, 0.1, 0.1] },
    );
    for s in [-1., 1.] {
        // The eye, a dark bead in an orange ring.
        for (r, x, c) in [(0.0062, 0.0232, [0.75, 0.22, 0.03]), (0.0036, 0.0242, [0.01; 3])] {
            let m = Vector3::new(s * x, 0.216, 0.118);
            let e: Vec<i32> = (0..6)
                .map(|k| {
                    let (a, b) = (TAU * k as f32 / 6.).sin_cos();
                    n.ecke(m + Vector3::new(-s * 0.001, a * r, b * r), Vector3::RIGHT * s, c, [1., 0., 0.])
                })
                .collect();
            for k in 1..5 {
                [e[0], e[k], e[k + 1]].into_iter().for_each(|k| n.kante.push(k));
            }
        }
        // Legs, and three toes in front and one behind.
        let fuss = Vector3::new(s * 0.024, 0.003, 0.012);
        let mut stab = |a: Vector3, b: Vector3, r: f32| {
            let u = crate::formen::richtung(b - a, Vector3::UP);
            let x = crate::formen::richtung(u.cross(Vector3::new(0.3, 0.2, 1.)), Vector3::RIGHT);
            let y = u.cross(x);
            let e: Vec<[i32; 2]> = (0..3)
                .map(|k| {
                    let (p, q) = (TAU * k as f32 / 3.).sin_cos();
                    let d = x * p + y * q;
                    [a, b].map(|o| n.ecke(o + d * r, d, ROT, [2., 0., 0.]))
                })
                .collect();
            for k in 0..3 {
                let (a, b) = (e[k], e[(k + 1) % 3]);
                [a[0], b[0], a[1], a[1], b[0], b[1]].into_iter().for_each(|k| n.kante.push(k));
            }
        };
        stab(fuss, Vector3::new(s * 0.026, 0.07, -0.004), 0.0045);
        for a in [-0.55f32, 0., 0.55, PI] {
            stab(fuss, fuss + Vector3::new(a.sin(), -0.02, a.cos()) * if a > 1. { 0.018 } else { 0.03 }, 0.0032);
        }
        // Folded it lies along the side with two dark bars, its tip crosses over the tail.
        let zu = [
            [0.07, 0.128, 0.052, 0.02],
            [0.045, 0.128, 0.066, 0.036],
            [0., 0.122, 0.068, 0.041],
            [-0.03, 0.118, 0.063, 0.037],
            [-0.045, 0.116, 0.06, 0.034],
            [-0.065, 0.113, 0.055, 0.03],
            [-0.08, 0.111, 0.05, 0.026],
            [-0.12, 0.106, 0.036, 0.016],
            [-0.165, 0.102, 0.018, 0.006],
        ];
        let mut reihe = vec![];
        for (i, &[z, y, x, h]) in zu.iter().enumerate() {
            let c = match i {
                4 | 6 => BINDE,
                7 | 8 => DUNKEL,
                _ => HELL,
            };
            let e = [-1., -0.4, 0.4, 1.].map(|k: f32| {
                let aus = (1. - 0.42 * k * k) * if k > 0.9 { 0.86 } else { 1. };
                n.ecke(Vector3::new(s * (x * aus + 0.003), y + h * k, z), Vector3::new(s, 0.7 * k, 0.), c, [4., 0., s])
            });
            reihe.push(e);
            if i > 0 {
                let (a, b) = (reihe[i - 1], e);
                for k in 0..3 {
                    [a[k], a[k + 1], b[k], b[k], a[k + 1], b[k + 1]].into_iter().for_each(|e| n.kante.push(e));
                }
            }
        }
        // Spread: from the shoulder to the tip, leading and trailing edge.
        let auf = [[0., 0.065, -0.055], [0.06, 0.078, -0.07], [0.13, 0.085, -0.07], [0.19, 0.07, -0.062], [0.25, 0.03, -0.07], [0.3, -0.03, -0.085], [0.33, -0.085, -0.1]];
        let mut reihe: Vec<[i32; 4]> = vec![];
        for (i, &[l, v, h]) in auf.iter().enumerate() {
            let e = [0., 0.45, 0.72, 1.].map(|k: f32| {
                let c = if k == 0.72 {
                    if i < 5 { BINDE } else { DUNKEL }
                } else if i > 4 {
                    DUNKEL
                } else if k == 1. {
                    BLAU
                } else {
                    HELL
                };
                let p = Vector3::new(s * (0.03 + l), 0.135 - 0.012 * k, v + (h - v) * k);
                n.ecke(p, Vector3::UP, c, [3., l / 0.33, s])
            });
            if let Some(a) = reihe.last() {
                for k in 0..3 {
                    [a[k], e[k], a[k + 1], a[k + 1], e[k], e[k + 1]].into_iter().for_each(|e| n.kante.push(e));
                }
            }
            reihe.push(e);
        }
    }
    let mut daten = VarArray::new();
    daten.resize(A::MAX.ord() as usize, &Variant::nil());
    daten.set(A::VERTEX.ord() as usize, &n.ort.to_variant());
    daten.set(A::NORMAL.ord() as usize, &n.normale.to_variant());
    daten.set(A::COLOR.ord() as usize, &n.farbe.to_variant());
    daten.set(A::TEX_UV.ord() as usize, &n.uv.to_variant());
    daten.set(A::TEX_UV2.ord() as usize, &n.uv2.to_variant());
    daten.set(A::INDEX.ord() as usize, &n.kante.to_variant());
    let mut m = ArrayMesh::new_gd();
    m.add_surface_from_arrays(PrimitiveType::TRIANGLES, &daten);
    let mut stoff = ShaderMaterial::new_gd();
    stoff.set_shader(&load::<Shader>("res://shader/taube.gdshader"));
    m.surface_set_material(0, &stoff);
    m
}
#[cfg(test)]
mod proben {
    use super::*;
    /// Out past the eaves and in again, never through roof or post.
    #[test]
    fn keine_fliegt_durchs_dach() {
        for (i, [a, r]) in SITZE.into_iter().enumerate() {
            let r = TAUBENRAND + r;
            for dauer in [13., 24., 29.] {
                let x = Taube { sitz: Vector3::new(r * a.sin(), BODEN, r * a.cos()), winkel: a, los: i as f32 / 11., fliegt: None, dauer };
                for k in 0..=(dauer * 20.) as i32 {
                    let p = Tauben::bahn(k as f32 / 20., &x);
                    let weit = p.x.hypot(p.z);
                    assert!(weit > 2.7 || p.y < BODEN + 1.9, "Taube {i} nach {:.1} s unter dem Dach: {weit:.2} {:.2}", k as f32 / 20., p.y);
                    assert!(weit > r - 0.01, "Taube {i} fliegt durch die Glocke");
                }
                assert!(Tauben::bahn(dauer, &x).distance_to(x.sitz) < 0.05, "Taube {i} landet daneben");
            }
        }
    }
}

impl Tauben {
    pub fn benenne(&self, r: &mut crate::benennen::Strahl, t: Transform3D) {
        for x in &self.alle {
            let p = x.fliegt.filter(|&s| s >= 0.).map_or(x.sitz, |s| Self::bahn(s, x));
            r.ding(Transform3D::new(t.basis, t * p), [0.48, 0.38, 0.5], || crate::benennen::wort("Taube", "weide"));
        }
    }
}
