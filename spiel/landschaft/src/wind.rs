//! The one wind of the valley: where it blows, how far it has come, and its gusts. natur/wind.gdshaderinc hands it to all that moves in it.
use godot::classes::RenderingServer;
use godot::prelude::*;
use regeln::wetter::Himmel;

/// The storms come from the north west, so do rain and snow: haus.gdshader weathers the walls on that side (`luv`).
const WOHIN: f32 = 0.99;

/// Where it blows and how hard at this hour: 0.6 a breeze, 2.2 a storm. It freshens before the rain is there and veers around the north west.
pub fn weht(himmel: Himmel, t: f64) -> [f32; 2] {
    let front = himmel.front(t).max(0.8 * himmel.front(t + 0.7));
    let t = (t + himmel.versatz()) as f32;
    let kraft = 0.6 + 0.24 * (t * 0.63).sin() + 1.4 * front;
    let dreht = 1.05 * (t * 0.069).sin() + 0.45 * (t * 0.173 + 1.).sin();
    let (z, x) = (WOHIN + dreht * (1. - 0.6 * front)).sin_cos();
    [kraft * x, kraft * z]
}

/// How far the wind has carried the air since the start.
#[derive(Default)]
pub struct Weg([f64; 2]);
impl Weg {
    /// It goes on in the time of the picture, like waves and smoke: at five times the speed nothing races over the meadow.
    pub fn weiter(&mut self, wind: [f32; 2], dt: f32) {
        (0..2).for_each(|i| self.0[i] += (wind[i] * dt) as f64);
        RenderingServer::singleton().global_shader_parameter_set("windweg", &Vector2::new(self.0[0] as f32, self.0[1] as f32).to_variant());
    }
    /// The gust at this place, 0 to 1: `stoss` in wind.gdshaderinc, for what is not painted.
    pub fn stoss(&self, p: [f32; 2]) -> f32 {
        let [x, y] = [0, 1].map(|i| (p[i] - self.0[i] as f32 * 3.) * 0.11);
        let a = (x + 1.4 * (y * 0.63 + 1.).sin()).sin() * (y * 1.17 + 1.2 * (x * 0.57).sin()).sin();
        (0.5 + 0.62 * a + 0.22 * (x * 2.3 - y * 1.1 + a).sin() * (y * 2.9 + x * 0.7).sin()).clamp(0., 1.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const H: Himmel = Himmel(1);
    fn staerke([x, z]: [f32; 2]) -> f32 {
        x.hypot(z)
    }
    /// From one picture to the next nothing jumps, and it never dies down altogether: flags and smoke need to know where to.
    #[test]
    fn dreht_und_frischt_sachte() {
        for i in 0..40_000 {
            let t = i as f64 * 0.02;
            let (a, b) = (weht(H, t), weht(H, t + 0.02));
            assert!((0.3..2.3).contains(&staerke(a)), "{t}: {a:?}");
            assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 0.12, "{t}: {a:?} {b:?}");
        }
    }
    /// The wind is there before the rain, and rain comes from the weather side.
    #[test]
    fn regen_kommt_von_der_wetterseite() {
        for i in 1..20_000 {
            let t = i as f64 * 0.05;
            let w = weht(H, t);
            if H.front(t) > 0.9 {
                assert!(staerke(w) > 1.6 && w[0] * 0.62 + w[1] * 0.94 > 0.3 * staerke(w), "{t}: {w:?}");
            }
            if H.front(t) == 0. && H.front(t + 0.7) > 0.8 {
                assert!(staerke(w) > 1.2, "{t}: {w:?}");
            }
        }
    }
    /// Gusts and lulls take turns, neither of them for long.
    #[test]
    fn boeen_wechseln() {
        let mut weg = Weg::default();
        let v: Vec<_> = (0..4000)
            .map(|_| {
                (weg.0[0] += 0.06, weg.0[1] += 0.02);
                weg.stoss([12., -30.])
            })
            .collect();
        assert!(v.iter().filter(|x| **x > 0.7).count() > 600 && v.iter().filter(|x| **x < 0.3).count() > 600);
    }
}
