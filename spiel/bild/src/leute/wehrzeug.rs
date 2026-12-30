//! What a guard has on him while the hands are free: the shield on the back, the bow across it, the quiver at the hip.
use super::*;
use std::f32::consts::PI;

/// One piece, where it hangs, and how far it is there.
pub(super) struct Stueck {
    was: &'static str,
    an: Gd<BoneAttachment3D>,
    ding: Gd<MeshInstance3D>,
    da: f32,
}
const WECHSEL: f32 = 0.34;
impl Stueck {
    pub(super) fn entferne(mut self) {
        self.an.queue_free();
    }
    fn neu(was: &'static str, art: &str, gestell: &mut Gd<Skeleton3D>, sitz: Sitz) -> Option<Self> {
        // The grips rest against the coat. The bow bends away from the back.
        let (knochen, ort, um, schief) = match was {
            "koecher" => ("pelvis", Vector3::new(-sitz.lampe.x - 0.048, 0., -0.113), 0., 0.2),
            "bogen" => ("chest", Vector3::new(0., -0.02, -sitz.ruecken - 0.022), 0., 0.62),
            _ => ("chest", Vector3::new(0., -0.02, -sitz.ruecken - 0.016), PI, 0.),
        };
        let (mesh, knochen) = (geraet(was)?, format!("{art}_{knochen}"));
        let ruhe = gestell.get_bone_global_rest(Some(gestell.find_bone(&knochen)).filter(|i| *i >= 0)?);
        let dreh = Basis::from_axis_angle(Vector3::BACK, schief) * Basis::from_axis_angle(Vector3::UP, um);
        let lage = ruhe.affine_inverse() * Transform3D::new(dreh, ruhe.origin + ort);
        let mut ding = MeshInstance3D::new_alloc();
        ding.set_mesh(&mesh);
        if was == "bogen" {
            crate::sehne::Sehne::an(&mut ding).am_holz();
        }
        let mut an = BoneAttachment3D::new_alloc();
        gestell.add_child(&an);
        an.set_bone_name(&knochen);
        ding.set_transform(lage);
        sicht(&ding, 0., 60.);
        an.add_child(&ding);
        Some(Self { was, an, ding, da: 0. })
    }
}
/// Lid or shield: the hand calls both the same.
fn heisst(was: &str) -> &str {
    if was == "fassdeckel" { "schild" } else { was }
}
impl Figur {
    /// Before the other hand takes what this movement needs.
    pub(super) fn wehrzeug(&mut self, m: &Mensch, u: &Umstand, c: &Clip, haelt: &str, dt: f32) {
        let liegt = m.tot().is_some() || m.schlaf || m.bahre.is_some() || matches!(m.haltung, Haltung::Liegen | Haltung::Nickerchen);
        let soll: &[&'static str] = match () {
            _ if !u.dienst || liegt => &[],
            _ if u.welt.schuetze(m) => &["bogen", "koecher"],
            _ if u.welt.bewaffnet(m) => &["schild"],
            _ => &["fassdeckel"],
        };
        for was in soll {
            if !self.wehrzeug.iter().any(|s| s.was == *was)
                && let Some(mut s) = Stueck::neu(was, u.art, &mut self.gestell, self.stufen.sitz)
            {
                // Who is seen for the first time has it on already.
                s.da = if self.frisch { 1. } else { 0. };
                self.wehrzeug.push(s);
            }
        }
        let blende = self.blende;
        self.wehrzeug.retain_mut(|s| {
            let name = heisst(s.was);
            if haelt == name || c.zusatz.as_ref().is_some_and(|z| z.geraet == name) {
                s.ding.hide();
                s.da = 1.;
                return true;
            }
            let bleibt = soll.contains(&s.was);
            if !s.ding.is_visible() {
                // What the dead let go of lies beside them already.
                if !bleibt {
                    s.an.queue_free();
                    return false;
                }
                s.da = 0.8;
                s.ding.show();
            }
            s.da = (s.da + if bleibt { dt } else { -dt } / WECHSEL).clamp(0., 1.);
            s.ding.set_transparency((1. - s.da).max(blende));
            if !bleibt && s.da <= 0. {
                s.an.queue_free();
                return false;
            }
            true
        });
    }
}
