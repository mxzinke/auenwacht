//! What two do together: hold hands, dance, buy and sell.
use super::*;

impl Leute {
    /// Two who hold hands step in time.
    pub(super) fn gleichschritt(&mut self, welt: &Welt) {
        for k in welt.leute.iter().filter(|k| k.gefasst && k.tempo > 0.) {
            let Some(g) = k.hand.and_then(|g| self.figuren.get(&g)).filter(|g| g.clip.ends_with("kind_an_hand")) else { continue };
            let t = g.spieler.get_current_animation_position() + g.offen as f64;
            if let Some(f) = self.figuren.get_mut(&k.id).filter(|f| f.clip.ends_with("kind_an_hand")) {
                if (f.spieler.get_current_animation_position() + f.offen as f64 - t).abs() > 0.05 {
                    f.spieler.seek(t);
                    (f.offen, f.frisch) = (0., true);
                }
            }
        }
    }
}
/// Who trades with whom at a stall: seconds into it, and the goods.
pub(super) fn handelspaare(welt: &Welt) -> HashMap<u32, (f32, Option<Ware>)> {
    let mut handel = HashMap::new();
    for k in welt.leute.iter().filter(|k| k.haltung == Haltung::Kaufen && k.drin.is_none()) {
        let schaut = |a: &Mensch, b: &Mensch| (b.ort[0] - a.ort[0]) * a.blick.sin() + (b.ort[1] - a.ort[1]) * a.blick.cos() > 1.12;
        if let Some(v) = welt
            .leute
            .iter()
            .find(|v| v.haltung == Haltung::Verkaufen && v.drin.is_none() && !handel.contains_key(&v.id) && regeln::abstand(k.ort, v.ort) < 1.62 && schaut(k, v) && schaut(v, k))
        {
            let zeit = k.seit.min(v.seit);
            let ware = match k.plan.front() {
                Some(Tun::Tu(Haltung::Kaufen, _, Wirkung::Nimm(_, w, _))) => Some(*w),
                _ => None,
            };
            handel.insert(v.id, (zeit, ware));
            handel.insert(k.id, (zeit, ware));
        }
    }
    handel
}
pub(super) struct Tanz {
    pub(super) ort: Vector3,
    pub(super) blick: f32,
    pub(super) clip: &'static str,
    pub(super) seit: f32,
}

pub(super) fn tanzpaare(welt: &Welt) -> HashMap<u32, Tanz> {
    let mut paare = HashMap::new();
    let mut leute: Vec<_> =
        welt.leute.iter().filter(|m| m.haltung == Haltung::Tanzen && m.am_band().is_none() && m.drin.is_none() && m.wer != Wer::Kind && m.tot.is_none()).collect();
    // Existing couples have priority over new arrivals.
    leute.sort_by(|a, b| b.seit.total_cmp(&a.seit).then(a.id.cmp(&b.id)));
    for (i, &a) in leute.iter().enumerate() {
        if paare.contains_key(&a.id) {
            continue;
        }
        for &b in &leute[i + 1..] {
            let d = regeln::abstand(a.ort, b.ort);
            if !(0.64..=1.07).contains(&d) || paare.contains_key(&b.id) {
                continue;
            }
            let delta = Vector3::new(b.ort[0] - a.ort[0], 0., b.ort[1] - a.ort[1]) / d;
            let y = hoehe_tanz(welt, a) - hoehe_tanz(welt, b);
            if y.abs() > 0.038 {
                continue;
            }
            let ort = delta * ((d - 0.85) * 0.5) - Vector3::UP * (y * 0.5);
            let seit = a.seit.min(b.seit);
            paare.insert(a.id, Tanz { ort, blick: delta.x.atan2(delta.z), clip: "paartanz", seit });
            paare.insert(b.id, Tanz { ort: -ort, blick: (-delta.x).atan2(-delta.z), clip: "paartanz_2", seit });
            break;
        }
    }
    paare
}

pub(super) fn hoehe_tanz(welt: &Welt, m: &Mensch) -> f32 {
    welt.land.y(m.ort) + welt.belaghoehe(m.ort)
}
