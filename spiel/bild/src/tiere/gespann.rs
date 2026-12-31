//! The ox before the cart.
use super::*;

/// Where the yoke lies, seen from the lower neck.
const JOCH: Vector3 = Vector3::new(0., 0.243, 0.03);

/// Between the traces it cannot look back at its wagon, however far round it is led: by how much it has to turn.
fn zurueck([o, w]: [Ort; 2], blick: f32, spiel: f32) -> f32 {
    let vorn = (o[0] - w[0]).atan2(o[1] - w[1]);
    let quer = (blick - vorn + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    quer.clamp(-spiel, spiel) - quer
}
/// At the market, before the inn and while it is unloaded the ox has time, and hay before it.
pub fn rastet(welt: &Welt, m: &Mensch) -> bool {
    let markt = |h: &regeln::markt::Haendler| h.da && m.rolle == Rolle::Haendler(h.id) && abstand(h.platz, m.ort) < 1.6;
    let laedt = m.rolle == Rolle::Fremder && m.haltung == Haltung::Ablegen;
    m.fuhre == Fuhre::Ochse && !m.lose && (m.wagen_steht() || m.drin.is_some() || laedt || welt.haendler.iter().any(markt))
}
/// From its breast to the middle of the heap it eats from.
pub const HEUWEIT: f32 = 1.4;
impl Tiere {
    /// Off the rope it is the ox of its stable again, the same one, and stays as it stands.
    pub(super) fn ausgespannt(&mut self, welt: &Welt) {
        let fertig: Vec<u32> = self.zug.keys().copied().filter(|id| !welt.wer(*id).is_some_and(|m| m.fuhre == Fuhre::Ochse)).collect();
        for id in fertig {
            let Some(mut t) = self.zug.remove(&id) else { continue };
            self.takt = 0.;
            let daheim = welt.bau(t.heim).is_some_and(|b| b.art == Art::Ochsenstall && abstand(t.ort, b.ort) < 14.);
            if !daheim || self.herde.iter().any(|x| x.heim == t.heim && x.sorte == Sorte::Ochse) {
                t.knoten.queue_free();
                continue;
            }
            if let Some(mut h) = t.napf.take().and_then(|j| j.get_parent()).and_then(|j| j.get_parent()) {
                h.queue_free();
            }
            (t.ziel, t.noch) = (None, 0.);
            self.herde.push(t);
        }
    }
    /// The ox walks behind the one who leads it.
    pub(super) fn gespanne(&mut self, welt: &Welt, feld: &Blickfeld, tempo: f32, dt: f32) {
        for m in welt.leute.iter().filter(|m| m.fuhre == Fuhre::Ochse) {
            if !self.zug.contains_key(&m.id) {
                // Out of the stable comes the one that stood there.
                let stall = m.arbeit.filter(|a| welt.bau(*a).is_some_and(|b| b.art == Art::Ochsenstall)).unwrap_or(m.id);
                let da = self.herde.iter().position(|t| t.sorte == Sorte::Ochse && t.heim == stall && abstand(t.ort, m.ort) < 16.);
                let neu = da.map(|i| self.herde.remove(i)).or_else(|| {
                    let (ort, blick) =
                        m.zug.map_or(([m.ort[0] - STRICK * m.blick.sin(), m.ort[1] - STRICK * m.blick.cos()], m.blick), |[o, w]| (o, (o[0] - w[0]).atan2(o[1] - w[1])));
                    self.tier(Sorte::Ochse, None, stall, 0, ort).map(|t| Tier { blick, ..t })
                });
                let Some(mut t) = neu else { continue };
                t.hunger.platz = None;
                t.hunger.weg.clear();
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
                    j.set_position(JOCH);
                    j.add_to_group(&format!("joch_{}", m.id));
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
            if let Some([o, w]) = m.zug {
                let z = [o[0] - t.ort[0], o[1] - t.ort[1]];
                let weit = z[0].hypot(z[1]);
                if weit > 9. {
                    (t.ort, t.blick) = (o, (o[0] - w[0]).atan2(o[1] - w[1]));
                } else if weit > 0.004 {
                    let k = (8. * dt * tempo).min(4. * dt * tempo / weit).min(1.);
                    t.ort = [t.ort[0] + z[0] * k, t.ort[1] + z[1] * k];
                }
            }
            let strecke = abstand(vorher, t.ort);
            // At the shaft it turns its back to the wagon.
            let schirrt = m.lose && matches!(m.plan().front(), Some(Tun::Tu(_, _, Wirkung::Gespann(_, Schirr::Zurueck | Schirr::An))));
            if let (true, Some([o, w])) = (schirrt, m.zug) {
                let soll = (o[0] - w[0]).atan2(o[1] - w[1]);
                let dreh = (soll - t.blick + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                t.blick += dreh.clamp(-1.7 * dt * tempo, 1.7 * dt * tempo);
            } else if (l > STRICK * 0.9 || m.lose && l > 1.2) && !m.wagen_steht() && strecke > 0.0005 {
                let mut w = d[0].atan2(d[1]);
                if let Some([o, wagen]) = m.zug.filter(|_| !m.lose) {
                    // Backing down a lane, the hand is behind the ox. Keep it facing along the shaft,
                    // allowing it to turn gradually as the step becomes a sidestep round the wagon.
                    let achse = [o[0] - wagen[0], o[1] - wagen[1]];
                    let schritt = [t.ort[0] - vorher[0], t.ort[1] - vorher[1]];
                    let vor = (achse[0] * schritt[0] + achse[1] * schritt[1]) / (abstand(o, wagen).max(0.01) * strecke);
                    let spiel = 1.1 * ((vor + 0.85) / 0.7).clamp(0., 1.);
                    w += zurueck([o, wagen], w, spiel);
                }
                let dreh = (w - t.blick + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                t.blick += dreh * (7. * dt * tempo).min(1.);
            }
            if let Some(z) = m.zug.filter(|_| !m.lose) {
                t.blick += zurueck(z, t.blick, 1.1).clamp(-3. * dt * tempo, 3. * dt * tempo);
            }
            // Backwards too.
            let vor = (t.ort[0] - vorher[0]) * t.blick.sin() + (t.ort[1] - vorher[1]) * t.blick.cos();
            let weg = strecke.copysign(vor);
            let geht = weg.abs() > 0.00001;
            t.v = weg.abs() / (dt * tempo).max(0.001);
            // Before the wagon it leans into the yoke.
            self.stelle(
                &mut t,
                if !geht && rastet(welt, m) && (5. ..22.).contains(&welt.stunde()) {
                    "grasen"
                } else if !geht {
                    "stehen"
                } else if m.lose {
                    "gehen"
                } else {
                    "ziehen"
                },
            );
            let p = Vector3::new(t.ort[0], welt.boden_hoehe(t.ort), t.ort[1]);
            let zeigt = t.frisch || feld.sieht(p, 2.2, 260.) || feld.reihum(m.id);
            t.lage = Some((p, t.blick));
            t.zeigt = zeigt;
            if zeigt && t.steht != t.lage {
                t.steht = t.lage;
                let b = t.neige(welt, p, false, feld, dt * tempo);
                t.knoten.set_transform(Transform3D::new(b, p));
            }
            t.tritt(welt, feld, dt * tempo);
            t.bewege(if geht { weg / Sorte::Ochse.tempo().0 } else { tempo * dt }, zeigt && (t.frisch || feld.regt(m.id, p, 1.7)));
            self.zug.insert(m.id, t);
        }
    }
    /// Where the ox of a carter stands, for the cart behind it.
    pub fn ochse(&self, id: u32) -> Option<(Ort, f32)> {
        self.zug.get(&id).map(|t| (t.ort, t.blick))
    }
}
