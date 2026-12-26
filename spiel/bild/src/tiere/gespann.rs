//! The ox before the cart.
use super::*;

impl Tiere {
    /// The ox walks behind the one who leads it.
    pub(super) fn gespanne(&mut self, welt: &Welt, feld: &Blickfeld, tempo: f32, dt: f32) {
        self.zug.retain(|id, t| {
            let da = welt.wer(*id).is_some_and(|m| m.fuhre == Fuhre::Ochse);
            if !da {
                self.heimkehr = Some((t.ort, t.blick));
                self.takt = 0.;
                t.knoten.clone().queue_free();
            }
            da
        });
        for m in welt.leute.iter().filter(|m| m.fuhre == Fuhre::Ochse) {
            if !self.zug.contains_key(&m.id) {
                // Out of the stable comes the one that stood there.
                let da = self.herde.iter().find(|t| t.sorte == Sorte::Ochse && abstand(t.ort, m.ort) < 8.).map(|t| (t.ort, t.blick));
                let (ort, blick) =
                    da.or(m.zug.map(|[o, w]| (o, (o[0] - w[0]).atan2(o[1] - w[1])))).unwrap_or(([m.ort[0] - STRICK * m.blick.sin(), m.ort[1] - STRICK * m.blick.cos()], m.blick));
                // It keeps the coat it had in the stable.
                let stall = m.arbeit.filter(|a| welt.bau(*a).is_some_and(|b| b.art == Art::Ochsenstall)).unwrap_or(m.id);
                let Some(mut t) = self.tier(Sorte::Ochse, None, stall, 0, ort) else { continue };
                t.blick = blick;
                self.takt = 0.;
                // The yoke lies on the neck and nods with it.
                if let (Some(k), Some(joch)) = (t.knoten.find_children_ex("*").type_("Skeleton3D").owned(false).done().iter_shared().next(), crate::haeuser::geraet("joch")) {
                    let mut h = BoneAttachment3D::new_alloc();
                    k.cast::<Skeleton3D>().add_child(&h);
                    h.set_bone_name("ochse_neck1");
                    let mut j = MeshInstance3D::new_alloc();
                    let mut holz = MeshInstance3D::new_alloc();
                    holz.set_mesh(&joch);
                    sicht(&holz, 0., 110.);
                    j.add_child(&holz);
                    t.napf = Some(holz);
                    j.set_position(Vector3::new(0., 0.234, 0.019));
                    sicht(&j, 0., 110.);
                    h.add_child(&j);
                    crate::leute::seil(&mut j, &format!("strick_{}", m.id));
                }
                self.zug.insert(m.id, t);
            }
            let mut t = self.zug.remove(&m.id).unwrap();
            if let Some(joch) = t.napf.as_mut().filter(|j| j.is_visible() == m.lose) {
                joch.set_visible(!m.lose);
            }
            // Drawn along on a rope: it turns towards the hand that leads it.
            let d = [m.ort[0] - t.ort[0], m.ort[1] - t.ort[1]];
            let l = d[0].hypot(d[1]).max(0.01);
            let vorher = t.ort;
            // Where it goes the rules say, they know every fence. Here it only gets there smoothly.
            if let Some([o, _]) = m.zug {
                let z = [o[0] - t.ort[0], o[1] - t.ort[1]];
                let weit = z[0].hypot(z[1]);
                if weit > 9. {
                    t.ort = o;
                } else if weit > 0.004 {
                    let k = (8. * dt * tempo).min(4. * dt * tempo / weit).min(1.);
                    t.ort = [t.ort[0] + z[0] * k, t.ort[1] + z[1] * k];
                }
            }
            // At the shaft it turns its back to the wagon.
            let schirrt = m.lose && matches!(m.plan.front(), Some(Tun::Tu(_, _, Wirkung::Gespann(_, Schirr::Zurueck | Schirr::An))));
            if let (true, Some([o, w])) = (schirrt, m.zug) {
                let soll = (o[0] - w[0]).atan2(o[1] - w[1]);
                let dreh = (soll - t.blick + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                t.blick += dreh.clamp(-1.7 * dt * tempo, 1.7 * dt * tempo);
            } else if (l > STRICK * 0.9 || m.lose && l > 1.2) && !m.wagen_steht() && abstand(vorher, t.ort) > 0.0005 {
                let w = d[0].atan2(d[1]);
                let dreh = (w - t.blick + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                t.blick += dreh * (7. * dt * tempo).min(1.);
            }
            // Backwards too.
            let vor = (t.ort[0] - vorher[0]) * t.blick.sin() + (t.ort[1] - vorher[1]) * t.blick.cos();
            let weg = abstand(vorher, t.ort).copysign(vor);
            let geht = weg.abs() > 0.00001;
            t.v = weg.abs() / (dt * tempo).max(0.001);
            self.stelle(&mut t, if geht { "gehen" } else { "stehen" });
            let p = Vector3::new(t.ort[0], welt.land.y(t.ort) + welt.belaghoehe(t.ort), t.ort[1]);
            let zeigt = t.frisch || feld.sieht(p, 2.2, 260.) || feld.reihum(m.id);
            t.lage = Some((p, t.blick));
            t.zeigt = zeigt;
            if zeigt && t.steht != t.lage {
                t.steht = t.lage;
                let b = t.neige(welt, p, false, feld, dt * tempo);
                t.knoten.set_transform(Transform3D::new(b, p));
            }
            t.tritt(welt, feld, dt * tempo);
            t.bewege(if geht { weg / 0.93719 } else { tempo * dt }, zeigt && (t.frisch || feld.regt(m.id, p, 1.7)));
            self.zug.insert(m.id, t);
        }
    }
    /// Where the ox of a carter stands, for the cart behind it.
    pub fn ochse(&self, id: u32) -> Option<(Ort, f32)> {
        self.zug.get(&id).map(|t| (t.ort, t.blick))
    }
}
