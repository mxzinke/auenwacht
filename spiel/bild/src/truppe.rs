//! What one must see of guards and robbers when it gets serious: their light, and what a night leaves behind.
use crate::leute::Leute;
use godot::classes::decal::DecalTexture;
use godot::classes::light_3d::Param;
use godot::classes::*;
use godot::prelude::*;
use regeln::leute::Rolle;
use regeln::{Mensch, Ort, Welt, abstand};
use std::collections::HashMap;

/// So many lamps are real, for the fights first and then for those nearest to the eye. The others only paint the ground.
const LAMPEN: usize = 4;

struct Lampe {
    licht: Gd<OmniLight3D>,
    /// Whose lantern it is, and how far it has been turned up.
    wer: Option<u32>,
    kraft: f32,
}
/// Somebody with a lantern.
struct Quelle {
    ort: Vector3,
    boden: Vector3,
    weit: f32,
    kampf: bool,
}
pub struct Truppe {
    wurzel: Gd<Node3D>,
    lampen: Vec<Lampe>,
    /// The painted glow on the ground, by guard, and how strong it is.
    scheine: HashMap<u32, (Gd<Decal>, f32)>,
    schein: Gd<GradientTexture2D>,
    zeit: f32,
}
/// Bright in the middle, gone at the rim.
fn hof() -> Gd<GradientTexture2D> {
    let mut g = Gradient::new_gd();
    g.set_color(0, Color::from_rgb(1., 0.62, 0.3));
    g.set_color(1, Color::from_rgba(0., 0., 0., 0.));
    g.add_point(0.3, Color::from_rgba(0.62, 0.34, 0.14, 0.62));
    g.add_point(0.65, Color::from_rgba(0.16, 0.075, 0.025, 0.16));
    let mut t = GradientTexture2D::new_gd();
    t.set_gradient(&g);
    t.set_fill(gradient_texture_2d::Fill::RADIAL);
    t.set_fill_from(Vector2::new(0.5, 0.5));
    t.set_fill_to(Vector2::new(1., 0.5));
    (t.set_width(128), t.set_height(128));
    t
}
impl Truppe {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Truppe");
        eltern.add_child(&wurzel);
        let lampen = (0..LAMPEN)
            .map(|_| {
                let mut licht = OmniLight3D::new_alloc();
                // Paler than a flame, or the blue of the guards would turn grey in it.
                licht.set_color(Color::from_rgb(1., 0.8, 0.56));
                licht.set_param(Param::ATTENUATION, 0.9);
                licht.set_visible(false);
                wurzel.add_child(&licht);
                Lampe { licht, wer: None, kraft: 0. }
            })
            .collect();
        Self { wurzel, lampen, scheine: HashMap::new(), schein: hof(), zeit: 0. }
    }
    pub fn zeige(&mut self, welt: &Welt, leute: &Leute, auge: Vector3, nacht: f32, dt: f32) {
        self.zeit += dt;
        self.leuchten(welt, leute, auge, nacht, dt);
    }
    fn leuchten(&mut self, welt: &Welt, leute: &Leute, auge: Vector3, nacht: f32, dt: f32) {
        let mut quellen: HashMap<u32, Quelle> = HashMap::new();
        for (id, ort) in leute.laternen() {
            let Some(p) = leute.ort(id) else { continue };
            // A fight stands in the light: from above and between the two both faces are lit.
            let gegner = welt.wer(id).and_then(|m| m.gegner).and_then(|g| leute.ort(g));
            quellen.insert(id, match gegner {
                Some(g) => Quelle { ort: (p + g) * 0.5 + Vector3::UP * 2.1, boden: (p + g) * 0.5, weit: 8.5, kampf: true },
                None => Quelle { ort: ort + Vector3::UP * 0.5, boden: p, weit: 6.5, kampf: false },
            });
        }
        let mut reihe: Vec<_> = quellen.iter().map(|(id, q)| (!q.kampf, q.ort.distance_to(auge), *id)).filter(|r| r.1 < 90.).collect();
        reihe.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        // Two fights side by side share a lamp.
        let mut dran: Vec<u32> = vec![];
        for (_, _, id) in reihe {
            if dran.len() < LAMPEN && dran.iter().all(|d| quellen[d].ort.distance_to(quellen[&id].ort) > 2.6) {
                dran.push(id);
            }
        }
        for l in &mut self.lampen {
            let gilt = l.wer.is_some_and(|w| dran.contains(&w));
            l.kraft = (l.kraft + if gilt { 3. } else { -4. } * dt).clamp(0., 1.);
            if gilt {
                dran.retain(|d| Some(*d) != l.wer);
            } else if l.kraft <= 0. {
                l.wer = None;
            }
        }
        for l in &mut self.lampen {
            if l.wer.is_none() {
                l.wer = dran.pop();
                if let Some(q) = l.wer.and_then(|w| quellen.get(&w)) {
                    l.licht.set_position(q.ort);
                }
            }
            let q = l.wer.and_then(|w| quellen.get(&w));
            if let Some(q) = q {
                // From the belt up between the two it glides.
                let alt = l.licht.get_position();
                l.licht.set_position(alt.lerp(q.ort, 1. - (-9. * dt).exp()));
                l.licht.set_param(Param::RANGE, q.weit);
            }
            let an = l.kraft * nacht > 0.01;
            if l.licht.is_visible() != an {
                l.licht.set_visible(an);
            }
            if an {
                let t = self.zeit + l.wer.unwrap_or(0) as f32;
                let flackert = 1. + 0.05 * (t * 9.1).sin() + 0.04 * (t * 23.7).sin();
                l.licht.set_param(Param::ENERGY, 1.5 * l.kraft * nacht * flackert);
            }
        }
        for (id, q) in &quellen {
            let (d, kraft) = self.scheine.entry(*id).or_insert_with(|| {
                let mut d = Decal::new_alloc();
                d.set_texture(DecalTexture::ALBEDO, &self.schein);
                d.set_texture(DecalTexture::EMISSION, &self.schein);
                d.set_albedo_mix(0.);
                d.set_normal_fade(0.35);
                d.set_enable_distance_fade(true);
                d.set_distance_fade_begin(80.);
                d.set_distance_fade_length(30.);
                self.wurzel.add_child(&d);
                (d, 0.)
            });
            *kraft = (*kraft + 3. * dt).min(1.);
            d.set_size(Vector3::new(q.weit * 1.05, 2.4, q.weit * 1.05));
            let alt = d.get_position();
            d.set_position(if *kraft > 3.5 * dt { alt.lerp(q.boden, 1. - (-12. * dt).exp()) } else { q.boden });
            d.set_emission_energy(if q.kampf { 0.5 } else { 0.3 } * *kraft * nacht);
        }
        self.scheine.retain(|id, (d, kraft)| {
            if !quellen.contains_key(id) {
                *kraft -= 3. * dt;
                d.set_emission_energy(0.3 * kraft.max(0.) * nacht);
            }
            let da = *kraft > 0.;
            if !da {
                d.queue_free();
            }
            da
        });
    }
}
