//! What is laid before the player has weight: a sheet falls the last bit onto the table, turned a little, and lies still. It answers in the same picture as the click.
use crate::tafel::Blatt;
use godot::classes::Control;
use godot::prelude::*;

const DAUER: f32 = 0.24;

#[derive(Default)]
pub struct Gewicht {
    blatt: Option<Blatt>,
    seit: f32,
    dreht: f32,
}
impl Gewicht {
    pub fn weiter(&mut self, blatt: Option<Blatt>, dt: f32) {
        // A long picture, because the sheet had to be made first, does not eat up its fall.
        self.seit += dt.min(0.034);
        if blatt != self.blatt {
            self.seit = 0.;
            self.dreht = if self.dreht > 0. { -1. } else { 1. };
            self.blatt = blatt;
        }
    }
    /// True for one picture after it lies still.
    pub fn faellt(&self) -> bool {
        self.seit < DAUER + 0.07 && self.blatt.is_some()
    }
    pub fn stelle(&self, k: &mut Gd<Control>) {
        let u = (self.seit / DAUER).min(1.);
        let hoch = if self.blatt == Some(Blatt::Titel) || u >= 1. {
            0.
        } else {
            // Down in the first half, then it gives a little.
            let f = (u / 0.55).min(1.);
            (1. - f * f) - 0.13 * ((u - 0.55).max(0.) / 0.45 * std::f32::consts::PI).sin()
        };
        let g = k.get_size();
        k.set_pivot_offset(g * Vector2::new(0.5, 0.35));
        k.set_scale(Vector2::splat(1. + 0.055 * hoch));
        k.set_rotation(0.013 * hoch * self.dreht);
        k.set_modulate(Color::from_rgba(1., 1., 1., 1. - 0.45 * hoch.max(0.)));
    }
}
