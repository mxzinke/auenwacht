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
/// Three small dots for the life somebody has left, blue for ours and red for theirs, each with a dark rim for any ground.
fn punkte(noch: usize, feind: bool) -> Gd<Texture2D> {
    const N: usize = 96;
    let voll = if feind { [236., 62., 38.] } else { [96., 178., 255.] };
    let mut d = PackedByteArray::new();
    d.resize(N * N * 4);
    for (i, p) in d.as_mut_slice().chunks_exact_mut(4).enumerate() {
        let (x, y) = ((i % N) as f32 + 0.5, (i / N) as f32 + 0.5);
        for k in 0..3 {
            let r = (x - 17. - 31. * k as f32).hypot(y - 79.);
            let a = (16.5 - r).clamp(0., 1.);
            if a <= 0. {
                continue;
            }
            let innen = (11.5 - r).clamp(0., 1.);
            // Lit from above like the other signs.
            let licht = 1. + 0.22 * ((79. - y) / 11.).clamp(-1., 1.);
            let f = if k < noch { voll.map(|c| c * licht) } else { [74., 62., 54.] };
            let rand = [26., 18., 14.];
            for c in 0..3 {
                p[c] = (rand[c] + (f[c] - rand[c]) * innen).clamp(0., 255.) as u8;
            }
            p[3] = (255. * a * if k < noch { 1. } else { 0.85 }) as u8;
        }
    }
    let mut b = Image::create_from_data(N as i32, N as i32, false, image::Format::RGBA8, &d).unwrap();
    b.generate_mipmaps();
    ImageTexture::create_from_image(&b).unwrap().upcast()
}
/// The signs for the life of this one, or nothing if there is nothing to worry about.
pub fn leben(welt: &Welt, m: &Mensch, bilder: &mut HashMap<String, Option<Gd<Texture2D>>>) -> Option<Gd<Texture2D>> {
    let feind = matches!(m.rolle, Rolle::Raeuber(_)) && !welt.ist_dieb(m);
    if m.tot.is_some() || m.drin.is_some() || !feind && !welt.ist_wache(m) && m.wund == 0 || m.gegner.is_none() && m.leben > 0.97 {
        return None;
    }
    let noch = ((m.leben * 3.).ceil() as usize).clamp(1, 3);
    bilder.entry(format!("leben/{noch}{feind}")).or_insert_with(|| Some(punkte(noch, feind))).clone()
}
/// The free place for a round sign of this radius, as near as can be to where it would like to be.
pub fn freier_platz(wunsch: Vector2, r: f32, belegt: &[Rect2], rahmen: impl Fn(Vector2) -> bool) -> Vector2 {
    let frei = |p: Vector2| {
        rahmen(p)
            && belegt.iter().all(|b| {
                let q = Vector2::new(p.x.clamp(b.position.x, b.position.x + b.size.x), p.y.clamp(b.position.y, b.position.y + b.size.y));
                (q - p).length() >= r
            })
    };
    // Up is best, then a little to the side.
    (0..40)
        .flat_map(|k| {
            let weit = k as f32 * 14.;
            [0., 0.5, -0.5, 1., -1., 1.57, -1.57, 2.4, -2.4].map(|w: f32| wunsch + Vector2::new(w.sin(), -w.cos()) * weit)
        })
        .find(|&p| frei(p))
        .unwrap_or(wunsch)
}
