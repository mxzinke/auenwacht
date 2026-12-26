//! A roof on fire: flames that eat their way along it, black smoke, light on the houses around, and the soot that stays until the boards are on.
use crate::aufbau::flammen;
use crate::haeuser::Haeuser;
use godot::classes::*;
use godot::prelude::*;
use regeln::{Bau, Welt};
use std::collections::HashMap;

const HERDE: usize = 5;
struct Brand {
    /// Hangs in the house, so it goes with it.
    knoten: Gd<Node3D>,
    herde: Vec<Gd<GpuParticles3D>>,
    rauch: Gd<GpuParticles3D>,
    lampe: Gd<OmniLight3D>,
    mitte: Vector3,
    /// What is drawn right now: how much fire, how much soot.
    glut: f32,
    russ: f32,
}
pub struct Braende {
    alle: HashMap<u32, Brand>,
    flamme: Gd<StandardMaterial3D>,
    uhr: f32,
}
impl Braende {
    pub fn neu() -> Self {
        // Not added to what is behind it: over snow that would be white.
        let mut flamme = crate::aufbau::flammenstoff();
        flamme.set_blend_mode(base_material_3d::BlendMode::MIX);
        flamme.set_albedo(Color::from_rgb(2.1, 1.5, 1.2));
        Self { alle: HashMap::new(), flamme, uhr: 0. }
    }
    pub fn zeige(&mut self, welt: &Welt, haeuser: &mut Haeuser, dt: f32) {
        self.uhr += dt;
        let brennt = |b: &&Bau| b.brand > 0. || b.schaden > 0.;
        for b in welt.bauten.iter().filter(brennt) {
            if self.alle.get(&b.id).is_none_or(|x| !x.knoten.is_instance_valid())
                && let Some(x) = self.lege(b, haeuser)
            {
                self.alle.insert(b.id, x);
            }
        }
        let uhr = self.uhr;
        self.alle.retain(|id, x| {
            let b = welt.bau(*id);
            if !x.knoten.is_instance_valid() {
                return false;
            }
            let (glut, schaden) = b.map_or((0., 0.), |b| (b.brand, b.schaden));
            // A bucket makes it duck, not vanish.
            x.glut += (glut - x.glut).clamp(-0.35 * dt, 0.25 * dt);
            let soll = if glut > 0. || schaden > 0. { 0.9 + 3.6 * schaden.max(glut * 0.3) } else { 0. };
            let russ = x.russ + (soll - x.russ).clamp(-1.2 * dt, 1.2 * dt);
            if (russ - x.russ).abs() > 0.0005 {
                x.russ = russ;
                haeuser.russ(*id, x.mitte, russ);
            }
            for (k, f) in x.herde.iter_mut().enumerate() {
                let teil = (x.glut * 1.5 * HERDE as f32 - k as f32).clamp(0., 1.);
                let an = teil > 0.12;
                if f.is_emitting() != an {
                    f.set_emitting(an);
                }
                f.set_scale(Vector3::ONE * (1.2 + 1.5 * teil * (0.6 + x.glut)));
            }
            let qualmt = x.glut > 0.03;
            if x.rauch.is_emitting() != qualmt {
                x.rauch.set_emitting(qualmt);
            }
            x.lampe.set_visible(x.glut > 0.02);
            x.lampe.set_param(light_3d::Param::ENERGY, 16. * x.glut.sqrt() * (1. + 0.14 * (uhr * 9.7).sin() + 0.1 * (uhr * 23.1).sin()));
            let bleibt = glut > 0. || schaden > 0. || x.glut > 0. || x.russ > 0.;
            if !bleibt {
                x.knoten.queue_free();
            }
            bleibt
        });
    }
    fn lege(&self, b: &Bau, haeuser: &Haeuser) -> Option<Brand> {
        let h = haeuser.alle.get(&b.id)?;
        let [breit, tief] = b.mass();
        // Down from above: where the roof is under these spots.
        let dach = |x: f32, z: f32| {
            let von = h.lage * Vector3::new(x, 30., z);
            let runter = crate::formen::richtung(h.lage.basis * Vector3::DOWN, Vector3::DOWN);
            h.trifft(von, runter, 1.).map(|t| Vector3::new(x, 30. - t, z))
        };
        let seite = if b.saat % 2 == 0 { 1. } else { -1. };
        let stellen = [[0.2, 0.18], [0.08, 0.24], [0.3, 0.1], [0.14, 0.05], [-0.06, 0.16]];
        let mut knoten = Node3D::new_alloc();
        let mut orte = vec![];
        for [x, z] in stellen {
            orte.extend(dach(x * breit * seite, z * tief));
        }
        let mitte = *orte.first()?;
        let mut herde = vec![];
        for o in orte.into_iter().take(HERDE) {
            let mut f = flammen(&self.flamme, &mut knoten, 0.);
            f.set_position(o + Vector3::UP * 0.1);
            f.set_amount(44);
            // Tongues, and redder than on a hearth.
            if let Some(mut q) = f.get_draw_pass_mesh(0).and_then(|q| q.try_cast::<QuadMesh>().ok()) {
                q.set_size(Vector2::new(0.36, 0.62));
            }
            if let Some(mut m) = f.get_process_material().and_then(|m| m.try_cast::<ParticleProcessMaterial>().ok()) {
                let mut lauf = Gradient::new_gd();
                lauf.set_color(0, Color::from_rgba(1., 0.75, 0.3, 0.));
                lauf.set_color(1, Color::from_rgba(0.12, 0.05, 0.03, 0.));
                lauf.add_point(0.12, Color::from_rgba(1., 0.62, 0.18, 0.95));
                lauf.add_point(0.45, Color::from_rgba(1., 0.3, 0.05, 0.8));
                lauf.add_point(0.8, Color::from_rgba(0.5, 0.09, 0.02, 0.4));
                let mut gt = GradientTexture1D::new_gd();
                gt.set_gradient(&lauf);
                m.set_color_ramp(&gt);
                m.set_param_min(particle_process_material::Parameter::ANGLE, -22.);
                m.set_param_max(particle_process_material::Parameter::ANGLE, 22.);
                m.set_param_max(particle_process_material::Parameter::INITIAL_LINEAR_VELOCITY, 2.1);
            }
            herde.push(f);
        }
        let rauch = haeuser.schornstein(&mut knoten, [mitte.x, mitte.y + 0.7, mitte.z]);
        if let Some(mut m) = rauch.get_process_material().and_then(|m| m.duplicate_resource().try_cast::<ParticleProcessMaterial>().ok()) {
            let mut lauf = Gradient::new_gd();
            lauf.set_color(0, Color::from_rgba(0.2, 0.13, 0.1, 0.));
            lauf.set_color(1, Color::from_rgba(0.3, 0.29, 0.3, 0.));
            lauf.add_point(0.08, Color::from_rgba(0.13, 0.1, 0.09, 0.75));
            lauf.add_point(0.5, Color::from_rgba(0.17, 0.16, 0.16, 0.5));
            let mut gt = GradientTexture1D::new_gd();
            gt.set_gradient(&lauf);
            m.set_color_ramp(&gt);
            m.set_param_max(particle_process_material::Parameter::INITIAL_LINEAR_VELOCITY, 1.9);
            m.set_param_max(particle_process_material::Parameter::SCALE, 1.7);
            rauch.clone().set_process_material(&m);
        }
        let lampe = crate::formen::lampe(&mut knoten, mitte + Vector3::UP * 1.4, 19., true);
        h.knoten.clone().add_child(&knoten);
        Some(Brand { knoten, herde, rauch, lampe, mitte, glut: 0., russ: 0. })
    }
}
