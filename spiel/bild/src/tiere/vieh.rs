//! The breeding bull and his calves: the rules lead them, here they only get there smoothly.
use super::*;
use regeln::bulle::{Gang, Lage};

/// Where the ring hangs, seen from the tip of his nose.
const RING: Vector3 = Vector3::new(0., -0.035, 0.012);
/// The rope is tied a bit beside the thing it hangs on (leute/seil.gd).
const KNOTEN: Vector3 = Vector3::new(-0.34, 0.005, 0.02);
const BULLE: u32 = 0;

impl Tiere {
    fn rind(&mut self, id: u32, ort: Ort) -> Option<Tier> {
        let wuchs = if id == BULLE { Wuchs::Mann } else { Wuchs::Jung };
        let mut t = self.tier_als(Sorte::Ochse, wuchs, id.wrapping_mul(977) + 1, id % 5, ort)?;
        if id == BULLE {
            let nase = self.nasen.get(&(Sorte::Ochse, wuchs)).copied().unwrap_or_default() + RING;
            let mut h = BoneAttachment3D::new_alloc();
            t.gestell.add_child(&h);
            h.set_bone_name("ochse_head");
            let mut form = TorusMesh::new_gd();
            (form.set_inner_radius(0.034), form.set_outer_radius(0.047));
            (form.set_rings(20), form.set_ring_segments(8));
            let mut gold = StandardMaterial3D::new_gd();
            gold.set_albedo(Color::from_rgb(0.83, 0.55, 0.17));
            (gold.set_metallic(0.55), gold.set_roughness(0.38));
            let mut ring = MeshInstance3D::new_alloc();
            ring.set_mesh(&form);
            ring.set_material_override(&gold);
            crate::lampen::bescheint(&mut ring);
            ring.set_transform(Transform3D::new(Basis::from_axis_angle(Vector3::RIGHT, 1.25), nase));
            sicht(&ring, 0., 60.);
            h.add_child(&ring);
            let mut halter = MeshInstance3D::new_alloc();
            halter.set_name("Halter");
            halter.set_position(nase - KNOTEN - Vector3::UP * 0.03);
            h.add_child(&halter);
        }
        Some(t)
    }
    /// Whom the sheep and hens make room for, beside the people. The dogs bark at him when he is loose.
    pub(super) fn vieh_leute(welt: &Welt, leute: &mut Vec<(Ort, f32, Wer, u32, bool)>) {
        let v = &welt.vieh;
        let mut her = |g: &Gang, halb: f32, fremd: bool| {
            for k in [-1., 0., 1.] {
                leute.push(([g.ort[0] + k * halb * g.blick.sin(), g.ort[1] + k * halb * g.blick.cos()], g.tempo, Wer::Mann, u32::MAX, fremd && k == 0.));
            }
        };
        v.bulle.iter().for_each(|b| her(&b.gang, 1., b.lage == Lage::Los));
        v.kaelber.iter().for_each(|k| her(&k.gang, 0.4, false));
    }
    pub(super) fn vieh(&mut self, welt: &Welt, feld: &Blickfeld, tempo: f32, dt: f32) {
        let v = &welt.vieh;
        let da: Vec<(u32, &Gang, Option<Lage>)> = v.bulle.iter().map(|b| (BULLE, &b.gang, Some(b.lage))).chain(v.kaelber.iter().map(|k| (k.id, &k.gang, None))).collect();
        self.rinder.retain(|id, t| {
            let bleibt = da.iter().any(|d| d.0 == *id);
            if !bleibt {
                t.knoten.queue_free();
            }
            bleibt
        });
        for (id, g, lage) in da {
            if !self.rinder.contains_key(&id) {
                let Some(mut t) = self.rind(id, g.ort) else { continue };
                t.blick = g.blick;
                self.rinder.insert(id, t);
            }
            let mut t = self.rinder.remove(&id).unwrap();
            let (vorher, zeit) = (t.ort, dt * tempo);
            let z = [g.ort[0] - t.ort[0], g.ort[1] - t.ort[1]];
            let weit = z[0].hypot(z[1]);
            if weit > 9. {
                t.ort = g.ort;
            } else if t.steif > 0. {
                // First up, then away.
                t.steif -= zeit;
            } else if weit > 0.004 {
                let k = (8. * zeit).min(4. * zeit / weit).min(1.);
                t.ort = [t.ort[0] + z[0] * k, t.ort[1] + z[1] * k];
            }
            let dreh = (g.blick - t.blick + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            t.blick += dreh * (7. * zeit).min(1.);
            let weg = abstand(vorher, t.ort);
            // He never stands about long: grass is grass, also in somebody's garden.
            t.noch -= zeit;
            let geht = weg > 0.00001 && (g.tempo > 0.05 || weit > 0.05);
            // Nobody lies while something burns or fights near by.
            let wach = was_schreckt(&self.gefahren, Sorte::Ochse, t.ort, false).is_some();
            let muss = (weit > 0.05 || wach) && t.clip == "liegen";
            if geht || dreh.abs() > 0.12 {
                self.stelle(&mut t, "gehen");
                t.noch = 1.5;
            } else if muss || lage.is_some_and(|l| matches!(l, Lage::Strick(_))) {
                self.stelle(&mut t, "stehen");
            } else if wach {
                self.stelle(&mut t, "stehen");
            } else if welt.nacht() {
                // They lie down one after the other, on grass and not on the road.
                if t.noch < 0. && t.clip != "liegen" && lage.is_none_or(|l| l == Lage::Weide) {
                    let ruht = t.clip == "stehen";
                    self.stelle(&mut t, if ruht { "liegen" } else { "stehen" });
                    t.noch = 2. + 6. * self.z();
                }
            } else if t.noch < 0. {
                // Nobody grazes on snow.
                let frisst = t.clip != "grasen" && welt.belaghoehe(t.ort) <= 0. && Natur::Weidegras.zeit_im_jahr(welt.uhr());
                self.stelle(&mut t, if frisst { "grasen" } else { "stehen" });
                t.noch = if frisst { 9. + 8. * self.z() } else { 3. + 3. * self.z() };
            }
            if let Some(l) = lage {
                self.strick(
                    &mut t,
                    match l {
                        Lage::Strick(id) => Some(id),
                        _ => None,
                    },
                );
            }
            let p = Vector3::new(t.ort[0], welt.boden_hoehe(t.ort), t.ort[1]);
            let zeigt = t.frisch || feld.sieht(p, 2.4 * t.groesse, 260.) || feld.reihum(id);
            t.lage = Some((p, t.blick));
            if zeigt && t.steht != t.lage {
                t.steht = t.lage;
                let b = t.neige(welt, p, false, feld, zeit);
                t.knoten.set_transform(Transform3D::new(b * Basis::from_scale(Vector3::ONE * t.groesse), p));
            }
            let takt = if t.clip == "gehen" { (weg / (Sorte::Ochse.tempo().0 * t.groesse)).max(dreh.abs().min(0.3) * zeit * 2.) } else { zeit / t.groesse.sqrt() };
            t.zeigt = zeigt;
            t.v = if geht { weg / zeit.max(0.001) } else { 0. };
            t.tritt(welt, feld, zeit);
            t.bewege(takt, zeigt);
            self.rinder.insert(id, t);
        }
    }
    /// The rope from his ring into this hand.
    fn strick(&mut self, t: &mut Tier, hand: Option<u32>) {
        if self.am_strick == hand {
            return;
        }
        self.am_strick = hand;
        let Some(mut halter) = t.knoten.find_child_ex("Halter").owned(false).done().and_then(|h| h.try_cast::<MeshInstance3D>().ok()) else { return };
        halter.get_children().iter_shared().for_each(|mut k| k.queue_free());
        if let Some(id) = hand {
            crate::leute::seil(&mut halter, &format!("strick_{id}"));
        }
    }
}
