//! What a guard has on him while the hands are free: the shield on the back, the bow across it, the quiver at the hip.
use super::*;
use std::f32::consts::PI;

/// One piece, where it hangs, and how far it is there.
pub(super) struct Stueck {
    was: &'static str,
    an: Gd<BoneAttachment3D>,
    ding: Gd<MeshInstance3D>,
    lage: Transform3D,
    /// Out of the hand it comes from here, seen from its bone.
    von: Option<Transform3D>,
    zeit: f32,
    da: f32,
}
/// What hangs where: bone, place beside its joint, turned about the upright, tilted to the side.
const PLATZ: [(&str, &str, [f32; 3], [f32; 2]); 4] = [
    ("schild", "chest", [0., -0.02, -0.066], [PI, 0.]),
    ("fassdeckel", "chest", [0., -0.02, -0.066], [PI, 0.]),
    ("bogen", "chest", [0., -0.06, -0.2], [PI, 0.62]),
    ("koecher", "pelvis", [-0.215, -0.02, -0.115], [0., 0.2]),
];
const WECHSEL: f32 = 0.34;
impl Stueck {
    fn neu(was: &'static str, art: &str, gestell: &mut Gd<Skeleton3D>) -> Option<Self> {
        let &(_, knochen, [x, y, z], [um, schief]) = PLATZ.iter().find(|p| p.0 == was)?;
        let (mesh, knochen) = (geraet(was)?, format!("{art}_{knochen}"));
        let ruhe = gestell.get_bone_global_rest(Some(gestell.find_bone(&knochen)).filter(|i| *i >= 0)?);
        let dreh = Basis::from_axis_angle(Vector3::BACK, schief) * Basis::from_axis_angle(Vector3::UP, um);
        // A woman's back is less deep.
        let z = z + if art == "frau" { 0.018 } else { 0. };
        let lage = ruhe.affine_inverse() * Transform3D::new(dreh, ruhe.origin + Vector3::new(x, y, z));
        let mut ding = MeshInstance3D::new_alloc();
        ding.set_mesh(&mesh);
        if was == "bogen" {
            let mut s = sehne(&mut ding);
            spannen(&mut s, AM_HOLZ);
        }
        let mut an = BoneAttachment3D::new_alloc();
        gestell.add_child(&an);
        an.set_bone_name(&knochen);
        ding.set_transform(lage);
        sicht(&ding, 0., 60.);
        an.add_child(&ding);
        Some(Self { was, an, ding, lage, von: None, zeit: 0., da: 0. })
    }
}
/// The middle of a string nobody draws, seen from the grip of the bow.
const RUHT: Vector3 = Vector3::new(0., 0.05, -0.193);
/// On the back it lies slack along the wood: taut it would go through shoulder and hip.
const AM_HOLZ: Vector3 = Vector3::new(0., 0., -0.03);
pub(super) type Sehne = [Gd<MeshInstance3D>; 2];
fn sehne(bogen: &mut Gd<MeshInstance3D>) -> Sehne {
    let mut faden = CylinderMesh::new_gd();
    faden.set_top_radius(0.0034);
    faden.set_bottom_radius(0.0034);
    faden.set_height(1.);
    faden.set_radial_segments(5);
    faden.set_rings(0);
    let mut hanf = StandardMaterial3D::new_gd();
    hanf.set_albedo(Color::from_rgb(0.78, 0.7, 0.54));
    faden.set_material(&hanf);
    [(); 2].map(|_| {
        let mut x = MeshInstance3D::new_alloc();
        x.set_mesh(&faden);
        x.set_cast_shadows_setting(Wurf::OFF);
        sicht(&x, 0., 30.);
        bogen.add_child(&x);
        x
    })
}
/// From both tips of the bow to the nock.
fn spannen(sehne: &mut Sehne, nocke: Vector3) {
    for (x, seite) in sehne.iter_mut().zip([1., -1.]) {
        let ende = Vector3::new(0., 0.67 * seite, -0.193);
        let weg = (nocke - ende) * seite;
        let quer = crate::formen::richtung(Vector3::RIGHT.cross(weg), Vector3::BACK);
        x.set_transform(Transform3D::new(Basis::from_cols(Vector3::RIGHT, weg, quer), (nocke + ende) * 0.5));
    }
}
/// Between back and hand it swings wide, past the left arm and not through it.
pub(super) fn aussenrum(von: &Transform3D, bis: &Transform3D, t: f32, links: Vector3) -> Transform3D {
    let mut x = dazwischen(von, bis, t * t * (3. - 2. * t));
    x.origin += links * 0.3 * (PI * t).sin();
    x
}
/// Lid or shield: the hand calls both the same.
fn heisst(was: &str) -> &str {
    if was == "fassdeckel" { "schild" } else { was }
}
impl Figur {
    /// Where that piece hangs just now, if this one has it on him.
    pub(super) fn haengt(&self, was: &str) -> Option<Transform3D> {
        self.wehrzeug.iter().find(|s| heisst(s.was) == was).map(|s| s.an.get_global_transform() * s.lage)
    }
    /// The string goes with the arrow and springs back when it is gone.
    pub(super) fn sehne_folgt(&mut self, c: &Clip) {
        let da = self.ding2.is_visible() && c.zusatz.as_ref().is_some_and(|z| z.geraet == "bogen");
        if da && self.sehne.is_none() {
            self.sehne = Some(sehne(&mut self.ding2));
        }
        let Some(s) = &mut self.sehne else { return };
        if s[0].is_visible() != da {
            s.iter_mut().for_each(|x| x.set_visible(da));
        }
        if !da {
            return;
        }
        let los = if self.haelt != "pfeil" {
            1.
        } else if self.clip.ends_with("_schuss") {
            ((self.seit - LOSLASSEN) / 0.06).clamp(0., 1.)
        } else {
            0.
        };
        let hand = self.ding2.get_global_transform().affine_inverse() * self.ding.get_global_transform().origin;
        // On its way to the string the hand does not pull at it yet.
        let greift = hand.z < -0.15 && hand.x.abs() < 0.12 && (hand.y - RUHT.y).abs() < 0.2;
        spannen(s, if greift { hand.lerp(RUHT, los) } else { RUHT });
    }
    /// Before the other hand takes what this movement needs.
    pub(super) fn wehrzeug(&mut self, m: &Mensch, u: &Umstand, c: &Clip, haelt: &str, dt: f32) {
        let liegt = m.tot.is_some() || m.schlaf || m.bahre.is_some() || matches!(m.haltung, Haltung::Liegen | Haltung::Nickerchen);
        let soll: &[&'static str] = match () {
            _ if !u.dienst || liegt => &[],
            _ if u.welt.schuetze(m) => &["bogen", "koecher"],
            _ if u.welt.bewaffnet(m) => &["schild"],
            _ => &["fassdeckel"],
        };
        for was in soll {
            if !self.wehrzeug.iter().any(|s| s.was == *was)
                && let Some(mut s) = Stueck::neu(was, u.art, &mut self.gestell)
            {
                // Who is seen for the first time has it on already.
                s.da = if self.frisch { 1. } else { 0. };
                self.wehrzeug.push(s);
            }
        }
        let (blende, hand) = (self.blende, self.ding2.get_global_transform());
        self.wehrzeug.retain_mut(|s| {
            let name = heisst(s.was);
            if haelt == name || c.zusatz.as_ref().is_some_and(|z| z.geraet == name) {
                s.ding.hide();
                (s.zeit, s.da, s.von) = (0., 1., None);
                return true;
            }
            let bleibt = soll.contains(&s.was);
            if !s.ding.is_visible() {
                // What the dead let go of lies beside them already.
                if !bleibt {
                    s.an.queue_free();
                    return false;
                }
                s.von = Some(s.an.get_global_transform().affine_inverse() * hand);
                s.ding.show();
            }
            s.da = (s.da + if bleibt { dt } else { -dt } / WECHSEL).clamp(0., 1.);
            s.ding.set_transparency((1. - s.da).max(blende));
            if let Some(von) = s.von {
                s.zeit = (s.zeit + dt / WECHSEL).min(1.);
                s.ding.set_transform(aussenrum(&von, &s.lage, s.zeit, Vector3::RIGHT));
                if s.zeit >= 1. {
                    s.von = None;
                }
            }
            if !bleibt && s.da <= 0. {
                s.an.queue_free();
                return false;
            }
            true
        });
    }
}
