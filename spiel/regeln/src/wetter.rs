//! When it rains, and how long the ground stays wet. It follows from the clock, so nothing of it is saved.
use crate::{JAHRESZEIT, TAG};

fn stufe(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// Smooth fronts by the hour, also across midnight.
pub fn front(h: f32) -> f32 {
    stufe(0.53, 0.94, (0.157 * h - 1.).sin() * 0.62 + (0.37 * h + 1.).cos() * 0.31 + (h * 0.888).sin() * 0.22)
}
/// What is still wet from the last hours.
pub fn feucht(h: f32) -> f32 {
    (1..=16).fold(front(h), |film, i| {
        let vor = i as f32 * 0.25;
        film.max(front(h - vor) * stufe(4., 0., vor))
    })
}
/// The great market still stands under coloured leaves, the first night of winter brings the snow.
pub fn winter(jahr: f32) -> f32 {
    stufe(0.742, 0.8, jahr) * stufe(1., 0.94, jahr)
}
/// Mud, 0 to 1. Frozen ground is firm.
pub fn nass(zeit: f64) -> f32 {
    let tage = zeit / TAG as f64;
    let jahr = (tage / (JAHRESZEIT as f64 * 4.)).fract() as f32;
    feucht((tage * 24.) as f32) * (1. - winter(jahr))
}
