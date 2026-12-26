//! The book of a village on the table: under a strap and the seal of the watch. The seal breaks, the lid falls open, and beneath it lies the map.
use crate::auftritt::malerei;
use godot::classes::*;
use godot::prelude::*;

/// When the wax breaks, and when the lid lies open. The same as in klangwerk/auftritt.py.
const BRICHT: f32 = 0.18;
const AUF: (f32, f32) = (0.44, 1.10);
const DECKEL: f32 = 760.;

pub struct Buch {
    wurzel: Gd<Node2D>,
    deckel: Gd<Node2D>,
    band: [Gd<Sprite2D>; 2],
    wachs: [Gd<Sprite2D>; 2],
    kruemel: Vec<(Gd<Polygon2D>, Vector2, f32)>,
}
fn weich(a: f32, e: f32, t: f32) -> f32 {
    let u = ((t - a) / (e - a)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}
fn mittig(name: &str) -> Gd<Sprite2D> {
    let mut s = Sprite2D::new_alloc();
    if let Some(t) = malerei(name) {
        s.set_texture(&t);
    }
    s
}
impl Buch {
    pub fn neu(eltern: &mut Gd<Control>) -> Self {
        let mut wurzel = Node2D::new_alloc();
        eltern.add_child(&wurzel);
        // The lid hangs at its left edge.
        let mut deckel = Node2D::new_alloc();
        wurzel.add_child(&deckel);
        let mut leder = mittig("buch");
        leder.set_position(Vector2::new(DECKEL * 0.5, 0.));
        deckel.add_child(&leder);
        let band = [-1., 1.].map(|s: f32| {
            let mut b = mittig("buchband");
            b.set_scale(Vector2::new(1., -s));
            wurzel.add_child(&b);
            b
        });
        let mut z = 0.31f32;
        let mut los = || {
            z = (z * 97.13 + 0.271).fract();
            z
        };
        let kruemel = (0..16)
            .map(|_| {
                let mut p = Polygon2D::new_alloc();
                let r = 3. + 7. * los() * los();
                let ecken: PackedVector2Array = (0..5).map(|i| Vector2::from_angle(i as f32 * 1.2566 + 0.7 * los()) * r).collect();
                p.set_polygon(&ecken);
                let h = 0.55 + 0.5 * los();
                p.set_color(Color::from_rgb(0.62 * h, 0.07 * h, 0.05 * h));
                wurzel.add_child(&p);
                (p, Vector2::new(los() * 2. - 1., los() * -1.1 + 0.15) * 420., los() * 12. - 6.)
            })
            .collect();
        let wachs = ["siegel_links", "siegel_rechts"].map(|n| {
            let s = mittig(n);
            wurzel.add_child(&s);
            s
        });
        Self { wurzel, deckel, band, wachs, kruemel }
    }
    /// `t` seconds after it was laid down, over a sheet of this side and middle.
    pub fn stelle(&mut self, t: f32, mitte: Vector2, seite: f32) {
        let k = seite * 1.045 / DECKEL;
        // It lands on the table.
        let fall = 1. + 0.05 * (1. - weich(0., 0.10, t));
        self.wurzel.set_position(mitte);
        self.wurzel.set_scale(Vector2::splat(k * fall));
        let a = weich(AUF.0, AUF.1, t).powf(1.35) * std::f32::consts::PI * 0.985;
        let rand = -DECKEL * 0.5;
        // Swung up it comes nearer to the eye: larger, and its free edge higher.
        self.deckel.set_position(Vector2::new(rand, -26. * a.sin()));
        self.deckel.set_transform(Transform2D::from_cols(Vector2::new(a.cos(), -0.20 * a.sin()), Vector2::new(0., 1. + 0.07 * a.sin()), Vector2::new(rand, -20. * a.sin())));
        let h = if a.cos() > 0. { 1. - 0.35 * a.sin() } else { 0.30 + 0.12 * -a.cos() };
        self.deckel.set_modulate(Color::from_rgb(h, h * 0.97, h * 0.93));
        let s = (t - BRICHT).max(0.);
        let weg = 1. - weich(0.45, 0.72, s);
        for (i, b) in self.band.iter_mut().enumerate() {
            let r = if i == 0 { -1. } else { 1. };
            // Under strain it jumps away as soon as nothing holds it.
            let zug = s * 160. + s * s * 3300.;
            b.set_position(Vector2::new(r * 14. * s, r * (190. + zug)));
            b.set_rotation(r * 0.35 * s);
            b.set_visible(s < 0.7);
        }
        let zittert = if t < BRICHT { 0.012 * (t * 190.).sin() * weich(0.06, BRICHT, t) } else { 0. };
        for (i, w) in self.wachs.iter_mut().enumerate() {
            let r = if i == 0 { -1. } else { 1. };
            w.set_position(Vector2::new(r * (430. * s), -170. * s + 1500. * s * s));
            w.set_rotation(zittert + r * (3.6 * s));
            w.set_scale(Vector2::splat(0.98 + 0.35 * s));
            w.set_modulate(Color::from_rgba(1., 1., 1., weg));
        }
        for (p, v, d) in &mut self.kruemel {
            p.set_visible(s > 0. && weg > 0.);
            p.set_position(*v * (s + 0.05) + Vector2::new(0., 1300. * s * s));
            p.set_rotation(*d * s);
        }
    }
}
