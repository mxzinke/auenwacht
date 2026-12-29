//! The clips in bewegung/voegel.py cover the first and last 0.716 m of flight.
use super::*;

pub(super) const ABFLUG: f32 = 0.92;
const LANDUNG: f32 = 0.96;
const KONTAKT: f32 = LANDUNG * 0.625;
const SCHLAG: f32 = 0.57;
const HUPF: f32 = 0.42;

pub(super) fn luft(clip: &str) -> bool {
    matches!(clip, "auffliegen" | "fliegen" | "gleiten" | "landen")
}

/// Crouch with the feet planted, then push off. Leave room for the flare even on a short flight.
pub(super) fn abheben(seit: f32, weit: f32, tempo: f32) -> f32 {
    (tempo * ((seit / ABFLUG - 0.20) / 0.80).clamp(0., 1.)).min(weit / ABFLUG)
}

pub(super) fn schwingen(seit: f32, steigt: bool, kurve: f32, weit: f32) -> &'static str {
    // At cruising height alternate three pairs of beats with one glide. On approach hold the wings open.
    if !steigt && kurve.abs() < 0.45 && (weit < 6. || (seit - ABFLUG) % (5. * SCHLAG) >= 3. * SCHLAG) { "gleiten" } else { "fliegen" }
}

/// Fraction of the remaining way in this frame, at constant deceleration up to touchdown.
fn bremsen(seit: f32, dt: f32) -> f32 {
    let rest = (KONTAKT - seit).max(dt);
    1. - (1. - dt / rest).powi(2)
}

impl Tiere {
    /// A step or a hop between crumbs, a flight to distant places and branches or when startled.
    /// Returns false while the normal flight over the roofs takes over.
    pub(super) fn am_boden(&mut self, t: &mut Tier, welt: &Welt, z: Ort, dt: f32) -> bool {
        let l = abstand(t.ort, z);
        let oben = t.wipfel.filter(|w| w.0 == z).map_or(0., |w| w.1);
        let in_der_luft = luft(t.clip) && t.flug > 0.;
        if !in_der_luft && oben == 0. && t.ast == 0. && l <= 5. && t.schreck <= 0. && gerade(t.ort, z, |p| tritt(welt, &self.mauern, t, p) && !welt.land.nass(p)) {
            if l <= 0.08 {
                (t.ziel, t.eilig, t.v, t.noch, t.flug) = (None, false, 0., 0., 0.);
                self.stelle(t, "sitzen");
                return true;
            }
            // Turn first and finish each hop before walking the last few steps.
            let w = (z[0] - t.ort[0]).atan2(z[1] - t.ort[1]);
            let dreh = (w - t.blick + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            t.blick += dreh.clamp(-4. * dt, 4. * dt);
            let huepft = dreh.abs() < 0.12 && (l > 1.2 || t.clip == "huepfen" && t.flug < HUPF);
            let clip = if huepft { "huepfen" } else { "gehen" };
            t.flug = if huepft { t.flug % HUPF + dt } else { 0. };
            t.v = if dreh.abs() > 0.12 { 0. } else { self.gaenge.get(&(Sorte::Kraehe, clip)).copied().unwrap_or(Sorte::Kraehe.tempo().0) * t.groesse };
            let k = (t.v * dt / l).min(1.);
            t.ort = [0, 1].map(|i| t.ort[i] + k * (z[i] - t.ort[i]));
            self.stelle(t, clip);
            return true;
        }

        t.v = 0.;
        let anflug = l <= 0.5 * KONTAKT * Sorte::Kraehe.tempo().1 && (t.hoch - oben).abs() < 0.8;
        if in_der_luft && (t.clip == "landen" && l < 2. || t.flug >= ABFLUG && anflug) {
            if t.clip != "landen" {
                t.flug = 0.;
                self.stelle(t, "landen");
            }
            let k = bremsen(t.flug, dt);
            t.ort = [0, 1].map(|i| t.ort[i] + k * (z[i] - t.ort[i]));
            t.hoch += (oben - t.hoch) * k;
            t.flug += dt;
            if k >= 1. {
                (t.ort, t.hoch, t.ast) = (z, oben, oben);
                (t.ziel, t.eilig, t.wipfel) = (None, false, None);
                // Fold the wings before turning to a meal or the next crumb.
                t.steif = (LANDUNG - t.flug).max(0.);
                (t.flug, t.noch) = (0., 0.);
            }
            return true;
        }
        t.flug = if !in_der_luft {
            dt
        } else if t.clip == "landen" {
            ABFLUG
        } else {
            t.flug + dt
        };
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kraehe_huepft_und_fliegt_im_takt_der_bilder() {
        let buch: serde_json::Value = serde_json::from_str(include_str!("../../../godot/leute/tiere.json")).unwrap();
        for (name, dauer, schleife) in
            [("huepfen", HUPF, true), ("auffliegen", ABFLUG, false), ("fliegen", SCHLAG, true), ("gleiten", 2. * SCHLAG, true), ("landen", LANDUNG, false)]
        {
            let clip = &buch["clips"][format!("kraehe_{name}")];
            assert_eq!(clip["dauer"].as_f64().unwrap() as f32, dauer, "{name}");
            assert_eq!(clip["schleife"], schleife, "{name}");
        }
    }

    #[test]
    fn kraehe_stoesst_ab_schlaegt_beim_steigen_und_gleitet() {
        let v = Sorte::Kraehe.tempo().1;
        assert_eq!(abheben(0.2 * ABFLUG, 10., v), 0.);
        assert_eq!(abheben(ABFLUG, 10., v), v);
        let gleitzeit = ABFLUG + 4. * SCHLAG;
        assert_eq!(schwingen(gleitzeit, false, 0., 20.), "gleiten");
        assert_eq!(schwingen(gleitzeit, true, 0., 20.), "fliegen");
        assert_eq!(schwingen(gleitzeit, false, 1., 20.), "fliegen");
        assert_eq!(schwingen(ABFLUG, false, 0., 4.), "gleiten");
    }

    #[test]
    fn kraehe_bremst_bis_die_fuesse_aufsetzen() {
        for dt in [1. / 120., 1. / 30., 0.071, 0.2] {
            let (mut seit, mut l, mut v) = (0., 0.5 * KONTAKT * Sorte::Kraehe.tempo().1, Sorte::Kraehe.tempo().1);
            while l > 0. {
                assert!(seit < KONTAKT);
                let weg = l * bremsen(seit, dt);
                assert!(weg > 0. && weg / dt < v);
                v = weg / dt;
                l -= weg;
                seit += dt;
            }
            assert!((seit - KONTAKT).abs() <= dt + 1e-5);
        }
    }
}
