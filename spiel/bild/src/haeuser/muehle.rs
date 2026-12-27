//! What moves on a mill: the cap that looks into the wind, the sails before it, and how much cloth they carry.
//! The shapes come from zimmerei/src/muehle.rs, haus.gdshader turns the cap (`kappe`) and rolls up the cloth (`bluete`).
use super::*;
use landschaft::Landschaft;
use regeln::{Bau, bauen::fluegel_tief};
use std::f32::consts::{PI, TAU};

/// Radians a second: what the winch at the tail pole does, and the sails in a good breeze.
const WINDE: f32 = 0.06;
const UMLAUF: f32 = 0.75;
/// From this wind on the miller takes his cloth in, from the second one on he grinds with the bare lattice.
const REFFT: [f32; 2] = [1.35, 1.9];
/// So long after the last sack the cloth is rolled up.
const RASTET: f32 = 60.;
/// The way round is looked at in steps like this.
const SCHRITT: f32 = PI / 36.;

#[derive(Default)]
pub(super) struct Triebwerk {
    /// Where the cap looks from the door, and how far it can turn there from before something stands in the way of the sails.
    kappe: f32,
    spiel: [f32; 2],
    dreht: bool,
    phase: f32,
    tuch: f32,
    schaut: f32,
    stempel: u64,
}
impl Triebwerk {
    /// How far it is from here to where the wind comes from, or as near to it as the neighbours let the sails pass.
    fn weg(&self, luv: f32) -> f32 {
        let [links, rechts] = self.spiel;
        if links + rechts >= TAU - 0.01 {
            return bogen(luv - self.kappe);
        }
        let ziel = bogen(luv);
        let ziel = if (-links..=rechts).contains(&ziel) {
            ziel
        } else if bogen(ziel - rechts).abs() < bogen(ziel + links).abs() {
            rechts
        } else {
            -links
        };
        ziel - self.kappe
    }
}
/// The same angle between half a turn to the left and to the right.
fn bogen(w: f32) -> f32 {
    (w + PI).rem_euclid(TAU) - PI
}
/// How far the cap can turn to the left and to the right of the door, until a sail would strike something. `frei` knows for each place
/// under the sails, how deep they come down there.
fn spielraum(b: &Bau, frei: impl Fn([f32; 2], f32) -> bool) -> [f32; 2] {
    let passt = |w: f32| {
        let (s, c) = w.sin_cos();
        (-8..=8).all(|k| {
            let x = k as f32 / 8. * regeln::bauen::RUTE;
            [-0.35, 0.35].map(|d| zimmerei::FLUEGEL_VOR + d).iter().all(|vor| frei(b.welt([x * c + vor * s, vor * c - x * s]), fluegel_tief(x)))
        })
    };
    let weit = [-1., 1.].map(|r| (1..=36).take_while(|&k| passt(r * k as f32 * SCHRITT)).count() as f32 * SCHRITT);
    if weit.iter().any(|w| *w >= PI - 0.01) { [PI; 2] } else { weit }
}
/// How high a roof is over this place of its plan, 0 beside it.
fn dachhoehe(bau: &zimmerei::Bau, x: f32, z: f32) -> f32 {
    let mut hoch = 0f32;
    for n in &bau.fern {
        for d in n.index.as_chunks::<3>().0 {
            let [a, b, c] = d.map(|i| n.ort[i as usize]);
            let k = |p: [f32; 3], q: [f32; 3]| (q[0] - p[0]) * (z - p[2]) - (q[2] - p[2]) * (x - p[0]);
            let (r, s, t) = (k(b, c), k(c, a), k(a, b));
            let summe = r + s + t;
            if (r >= 0. && s >= 0. && t >= 0. || r <= 0. && s <= 0. && t <= 0.) && summe != 0. {
                hoch = hoch.max((a[1] * r + b[1] * s + c[1] * t) / summe);
            }
        }
    }
    hoch
}
impl Haeuser {
    /// `dt` in the time of the valley.
    pub fn muehlen(&mut self, welt: &Welt, natur: &Landschaft, dt: f32) {
        for b in welt.bauten.iter().filter(|b| b.art == Art::Muehle) {
            let Some(h) = self.alle.get(&b.id) else { continue };
            let faellig = b.fertig() && h.muehle.as_ref().is_none_or(|m| m.schaut <= 0.);
            let um = faellig.then(|| self.umkreis(welt, natur, b, h));
            if let Some(h) = self.alle.get_mut(&b.id) {
                h.treibe(b, natur, um.flatten(), dt);
            }
        }
    }
    /// What the sails can reach from here, unless nothing has changed round the mill: a stamp of it, and how far the cap can turn.
    fn umkreis(&self, welt: &Welt, natur: &Landschaft, b: &Bau, h: &Haus) -> Option<(u64, [f32; 2])> {
        use std::hash::{Hash, Hasher};
        let flach = |a: Art| matches!(a, Art::Weg | Art::Weide | Art::Acker | Art::Marktplatz);
        let nachbarn: Vec<_> =
            welt.bauten.iter().filter(|x| x.id != b.id && !flach(x.art) && regeln::abstand(x.ort, b.ort) < 30.).filter_map(|x| Some((x, self.alle.get(&x.id)?))).collect();
        let kronen = natur.kronen(welt, b.ort, 12.);
        let mut stempel = std::hash::DefaultHasher::new();
        welt.land.gestalt.hash(&mut stempel);
        nachbarn.iter().for_each(|(x, _)| (x.id, x.stufe, x.fertig()).hash(&mut stempel));
        kronen.iter().for_each(|(o, r, _)| [o[0], o[1], *r].map(|x| (x * 4.) as i32).hash(&mut stempel));
        let stempel = stempel.finish();
        if h.muehle.as_ref().is_some_and(|m| m.stempel == stempel) {
            return None;
        }
        let null = h.lage.origin.y;
        let spiel = spielraum(b, |p, tief| {
            let y = null + tief;
            // A man walks upright below.
            welt.land.y(p) + 1.9 < y
                && nachbarn.iter().filter(|(x, _)| x.drin(p, 1.2)).all(|(_, h)| {
                    let q = h.lage.affine_inverse() * Vector3::new(p[0], 0., p[1]);
                    h.lage.origin.y + dachhoehe(&h.plan.bau, q.x, q.z) + 0.25 < y
                })
                && kronen.iter().all(|&(o, r, hoch)| {
                    // Widest at two thirds of its height, round above.
                    let (d, fuss) = (regeln::abstand(o, p) / r.max(0.1), welt.land.y(o));
                    d > 1. || fuss + (hoch - fuss) * (0.62 + 0.38 * (1. - d * d).sqrt()) < y
                })
        });
        Some((stempel, spiel))
    }
}
impl Haus {
    fn treibe(&mut self, b: &Bau, natur: &Landschaft, um: Option<(u64, [f32; 2])>, dt: f32) {
        // One that was here before we came, not one that is built before our eyes: that one looks over its door until it grinds.
        let da = self.muehle.is_none() && b.fertig();
        let m = self.muehle.get_or_insert_default();
        m.schaut = if m.schaut > 0. { m.schaut - dt } else { 20. };
        if let Some(neu) = um {
            (m.stempel, m.spiel) = neu;
        }
        let [x, z] = natur.wetter().wind;
        let mahlt = b.fertig() && b.ruhe < 20.;
        // The sails look at where the wind comes from.
        let weg = if b.fertig() { m.weg((-x).atan2(-z) - b.dreh) } else { 0. };
        let schraeg = bogen((-x).atan2(-z) - b.dreh - m.kappe).cos();
        let soll = if mahlt { UMLAUF * (0.55 + 0.75 * natur.brise(b.ort)).clamp(0.6, 1.7) * schraeg.max(0.4) } else { 0. };
        let tuch = if b.fertig() && b.ruhe < RASTET { ((REFFT[1] - x.hypot(z)) / (REFFT[1] - REFFT[0])).clamp(0., 1.) } else { 0. };
        if da {
            // Whoever comes into the valley finds it at work.
            (m.kappe, m.tuch, self.schwung) = (m.kappe + weg, tuch, soll);
        } else {
            m.dreht = mahlt && weg.abs() > if m.dreht { 0.02 } else { 0.2 };
            if m.dreht {
                m.kappe += weg.clamp(-WINDE * dt, WINDE * dt);
            }
            m.tuch += (tuch - m.tuch).clamp(-0.12 * dt, 0.12 * dt);
            self.schwung += (soll - self.schwung) * (dt * 0.35).min(1.);
        }
        m.phase = (m.phase + self.schwung * dt) % TAU;
        let kappe = Basis::from_axis_angle(Vector3::UP, m.kappe);
        for ((r, achse), (_, ort, _)) in self.raeder.iter_mut().zip(&self.plan.dreht) {
            let eigen = if *achse == Vector3::BACK { Basis::from_axis_angle(*achse, m.phase) } else { Basis::IDENTITY };
            let t = Transform3D::new(kappe * eigen, kappe * *ort);
            if r.get_transform() != t {
                r.set_transform(t);
            }
        }
        // Going round they shake off the snow.
        let schirm = if natur.wetter().schnee > 0. && self.schwung > 0.05 { 99f32 } else { -99. }.to_variant();
        if self.teile[3].get_instance_shader_parameter("schirm") != schirm {
            self.teile[3].set_instance_shader_parameter("schirm", &schirm);
        }
        let zahl = Vector2::new(zimmerei::KAPPE_AB, m.kappe).to_variant();
        if self.teile[0].get_instance_shader_parameter("kappe") != zahl {
            self.teile[..3].iter_mut().for_each(|t| t.set_instance_shader_parameter("kappe", &zahl));
        }
        if let Some(s) = &mut self.schnee {
            s.set_basis(kappe);
        }
        let tuch = m.tuch.to_variant();
        if self.teile[3].get_instance_shader_parameter("bluete") != tuch {
            self.teile[3].set_instance_shader_parameter("bluete", &tuch);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn werk(spiel: [f32; 2], kappe: f32) -> Triebwerk {
        Triebwerk { spiel, kappe, ..Default::default() }
    }
    /// All round it takes the short way, with a roof on one side it never sweeps across that.
    #[test]
    fn die_kappe_geht_nie_durchs_dach() {
        assert!((werk([PI; 2], 3.).weg(-3.) - (TAU - 6.)).abs() < 1e-3);
        for k in 0..72 {
            let luv = k as f32 * TAU / 72.;
            for kappe in [-0.5, 0., 1.] {
                let m = werk([0.5, 1.], kappe);
                assert!((-0.501..=1.001).contains(&(kappe + m.weg(luv))), "{luv} {kappe}");
            }
        }
        for (luv, weg) in [(0.7, 0.7), (1.4, 1.), (-1.4, -0.5)] {
            assert!((werk([0.5, 1.], 0.).weg(luv) - weg).abs() < 1e-3, "{luv}");
        }
    }
}
