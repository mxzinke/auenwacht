//! The young tree on its way from the nursery into the wood: in the arms, beside the hole, and at last in it.
use super::*;
use zimmerei::wald::BALLEN;

#[derive(Clone, Copy, PartialEq)]
enum Wo {
    Arm,
    Daneben,
    Loch,
}
pub(super) struct Setzling {
    ballen: Gd<MeshInstance3D>,
    wo: Wo,
    seit: f32,
    von: Transform3D,
    ist: Transform3D,
}
/// Where the tree is that this one plants next, and the place meant for it. As long as there is weeding to do it still grows in its bed.
fn wo(m: &Mensch) -> Option<(Wo, Ort)> {
    let ort = m.plan().iter().find_map(|t| if let Tun::Tu(_, _, Wirkung::Setzling(o)) = t { Some(*o) } else { None })?;
    let jaetet = m.haltung == Haltung::Jaeten || m.plan().iter().any(|t| matches!(t, Tun::Tu(Haltung::Jaeten, ..)));
    (!jaetet && m.drin.is_none() && m.tot().is_none()).then_some(match m.haltung {
        Haltung::Graben => (Wo::Daneben, ort),
        Haltung::Setzen => (Wo::Loch, ort),
        _ => (Wo::Arm, ort),
    })
}
pub(super) fn traegt(m: &Mensch) -> bool {
    m.wer != Wer::Kind && matches!(m.haltung, Haltung::Gehen | Haltung::Stehen) && matches!(wo(m), Some((Wo::Arm, _)))
}
impl Leute {
    /// Moves the trees along and says where each stands, by its foot.
    pub fn setzlinge(&mut self, welt: &Welt, dt: f32) -> Vec<(Transform3D, regeln::Baum)> {
        let mut alt = std::mem::take(&mut self.setzlinge);
        let mut junge = vec![];
        for m in &welt.leute {
            let Some((wo, ort)) = wo(m) else { continue };
            let Some((p, blick, _)) = self.figuren.get(&m.id).and_then(|f| f.lage) else { continue };
            let baum = regeln::Baum::setzling_fuer(ort);
            let auf = |b: Basis, [x, z]: Ort, tief: f32| Transform3D::new(b, Vector3::new(x, welt.land.y([x, z]) - tief, z));
            let soll = match wo {
                // The stem leans over one shoulder, so that there is something to be seen of the way.
                Wo::Arm => {
                    let b = Basis::from_axis_angle(Vector3::UP, blick);
                    Transform3D::new(b * Basis::from_axis_angle(Vector3::BACK, -0.42), p + b * Vector3::new(-0.05, 0.8, 0.3))
                }
                Wo::Daneben => {
                    let (s, c) = blick.sin_cos();
                    let b = Basis::from_axis_angle(Vector3::new(s, 0., c), -0.12);
                    auf(b, [ort[0] + 0.62 * c - 0.1 * s, ort[1] - 0.62 * s - 0.1 * c], 0.01)
                }
                Wo::Loch => auf(Basis::from_axis_angle(Vector3::UP, baum.dreh), ort, BALLEN),
            };
            let mut s = alt.remove(&m.id).unwrap_or_else(|| {
                let mut ballen = MeshInstance3D::new_alloc();
                ballen.set_mesh(&crate::formen::netz(&zimmerei::wald::ballen(), &crate::formen::Stoffe::gemerkt()));
                sicht(&ballen, 0., 60.);
                self.wurzel.add_child(&ballen);
                // Up from the ground, where it stood ready.
                let von = if wo == Wo::Arm { Transform3D { origin: Vector3::new(soll.origin.x, p.y, soll.origin.z), ..soll } } else { soll };
                Setzling { ballen, wo, seit: 0., von, ist: von }
            });
            if s.wo != wo {
                (s.wo, s.seit, s.von) = (wo, 0., s.ist);
            }
            s.seit = (s.seit + dt / 0.7).min(1.);
            s.ist = dazwischen(&s.von, &soll, s.seit * s.seit * (3. - 2. * s.seit));
            s.ballen.set_transform(s.ist);
            junge.push((s.ist.translated_local(Vector3::UP * BALLEN), baum));
            self.setzlinge.insert(m.id, s);
        }
        alt.into_values().for_each(|mut s| s.ballen.queue_free());
        junge
    }
}
