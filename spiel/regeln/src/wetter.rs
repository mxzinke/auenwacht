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
/// It comes down right now, hard enough to pull up a hood. In the cold it is snow, that is another matter.
pub fn schuettet(zeit: f64) -> bool {
    let tage = zeit / TAG as f64;
    let jahr = (tage / (JAHRESZEIT as f64 * 4.)).fract() as f32;
    front((tage * 24.) as f32) * (1. - winter(jahr)) > 0.35
}
/// Rain or snow: nothing that has to stay dry lies in the open.
pub fn faellt(zeit: f64) -> bool {
    front((zeit / TAG as f64 * 24.) as f32) > 0.35
}
/// Lightning, 0 to 1: some fronts of the warm months bring it, others are only wet.
pub fn gewitter(zeit: f64) -> f32 {
    let tage = zeit / TAG as f64;
    let jahr = (tage / (JAHRESZEIT as f64 * 4.)).fract() as f32;
    let h = (tage * 24.) as f32;
    front(h) * stufe(0.12, 0.2, jahr) * stufe(0.64, 0.56, jahr) * stufe(-0.1, 0.25, (h * 0.0831 + 0.4).sin())
}
/// Ice on a quiet bay: centimetres, and how much of it the thaw has eaten, 0 to 1.
#[derive(Clone, Copy, Default, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Eis {
    pub dick: f32,
    pub tau: f32,
}
/// Frost adds up hour by hour. The first centimetres come quickly, under thick ice the water hardly notices the cold.
/// Clear nights count more than snow clouds and noon. Like the mud it follows from the clock alone.
/// In a hard winter it freezes `hart` times as fast.
pub fn eis(zeit: f64, hart: f32) -> Eis {
    let jahr = JAHRESZEIT as f64 * 4. * 24.;
    let jetzt = zeit / TAG as f64 * 24.;
    let h = jetzt.rem_euclid(jahr);
    let ab = 0.742 * jahr;
    let seit = if h >= ab {
        h - ab
    } else if h < 40. * hart as f64 && jetzt >= jahr {
        h + jahr - ab
    } else {
        return Eis::default();
    };
    let (mut frost, mut weg) = (0f32, 0f32);
    for i in 0..seit.ceil() as u32 {
        let teil = (seit - i as f64).min(1.) as f32;
        let t = jetzt - seit + i as f64 + 0.5;
        let j = (t / jahr).fract() as f32;
        let kalt = winter(j);
        let mittag = ((t % 24. - 14.) as f32 * std::f32::consts::TAU / 24.).cos();
        frost += hart * teil * kalt * (1. - 0.3 * mittag) * (1. - 0.4 * front(t as f32));
        if !(0.2..0.9).contains(&j) {
            weg += teil * (1. - kalt) * 0.62 * (1. + 0.5 * mittag);
        }
    }
    let ganz = (8.5 * frost).sqrt();
    if weg >= ganz { Eis::default() } else { Eis { dick: ganz - weg, tau: weg / ganz } }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A handful of storms in a warm year, none in the snow, and never without rain.
    #[test]
    fn gewitter_gehoeren_in_den_sommer() {
        let jahr = (JAHRESZEIT * 4) as usize;
        for j in 0..6 {
            let (mut zahl, mut an) = (0, false);
            for i in 0..jahr * 96 {
                let zeit = (j * jahr) as f64 * TAG as f64 + i as f64 * TAG as f64 / 96.;
                let g = gewitter(zeit);
                assert!(g == 0. || schuettet(zeit) || g < 0.36);
                let teil = i as f32 / (jahr * 96) as f32;
                assert!(g == 0. || (0.1..0.65).contains(&teil));
                zahl += (g > 0.5 && !an) as u32;
                an = g > 0.5;
            }
            assert!((1..=6).contains(&zahl), "Jahr {j}: {zahl}");
        }
    }
}
