//! What others want to know of the figures.
use super::*;

impl Leute {
    /// How far somebody is with tipping up a cart, 0 to 1.
    pub fn kippt(&self, id: u32) -> Option<f32> {
        let f = self.figuren.get(&id).filter(|f| f.clip.ends_with("_kippen"))?;
        Some((f.seit / self.buch.clips.get(&f.clip)?.dauer).min(1.))
    }
    /// Houses whose door is open just now.
    pub fn tueren(&self, welt: &Welt, haeuser: &Haeuser) -> std::collections::HashSet<(u32, u8)> {
        let mut auf = crate::tuer::offene(self.figuren.values().filter_map(|f| f.gang.as_ref()));
        // A stretcher needs it open until the last hand is through.
        auf.extend(welt.tragen.iter().filter(|t| t.da).filter_map(|t| (regeln::abstand(t.ort, welt.bau(t.haus)?.tuer()) < regeln::trage::HOLM + 0.5).then_some((t.haus, 0))));
        crate::tuer::im_turm(welt, haeuser, &mut auf);
        auf
    }
    /// Which places of a house are empty, because their tool is in use or on its way.
    pub fn genommen(&self, bau: u32) -> Vec<Transform3D> {
        let f = self.figuren.values();
        f.flat_map(|f| f.ruhe.iter().chain(f.ablegen.iter().filter_map(|a| a.ruhe.as_ref()))).filter(|r| r.bau == bau).map(|r| r.lage).collect()
    }
    /// Where the trunk is between two steps, which way it points and how far it is lifted.
    pub fn ramme(&self) -> Option<(regeln::Ort, f32, f32)> {
        let [a, z] = self.ramme;
        let z = z?;
        let a = a.filter(|a| regeln::abstand(a.0, z.0) < 1.).unwrap_or(z);
        let t = self.anteil;
        let bogen = (z.1 - a.1 + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        Some(([0, 1].map(|k| a.0[k] + (z.0[k] - a.0[k]) * t), a.1 + bogen * t, a.2 + (z.2 - a.2) * t))
    }
    /// The ladders that are coming up against a wall.
    pub fn stellt(&self) -> &[Option<(regeln::sturmleiter::Sturmleiter, f32, f32)>; 2] {
        &self.stellt
    }
    pub fn traeger(&self) -> [Option<Transform3D>; 2] {
        self.traegt
    }
    /// Whoever carries a light while the horn blows, and where it is.
    pub fn laternen(&self) -> impl Iterator<Item = (u32, Vector3)> {
        self.figuren.iter().filter(|(_, f)| f.sichtbar).filter_map(|(id, f)| Some((*id, f.flamme?)))
    }
    /// Toes in the world and hands on the body, for the ruler.
    pub fn glieder(&self, id: u32) -> Option<crate::beobachten::Glieder> {
        let f = self.figuren.get(&id).filter(|f| f.sichtbar && !f.clip.is_empty())?;
        let art = f.clip.split('_').next()?;
        let ort = |n: &str| match f.gestell.find_bone(&format!("{art}_{n}")) {
            i if i >= 0 => f.gestell.get_bone_global_pose(i).origin,
            _ => Vector3::ZERO,
        };
        let welt = f.gestell.get_global_transform();
        Some(crate::beobachten::Glieder {
            zehen: if f.fuesse.is_active() {
                let b = f.fuesse.bind();
                [b.zehen[0], b.zehen[1]]
            } else {
                ["toes_l", "toes_r"].map(|n| welt * ort(n))
            },
            haende: ["hand_l", "hand_r"].map(ort),
            ort: f.knoten.get_position(),
            clip: f.clip.clone(),
            nah: f.fuesse.is_active(),
        })
    }
    /// Everybody close enough to be measured, for gliedmass.rs.
    #[cfg(werkzeug)]
    pub fn leiber(&self, welt: &Welt) -> Vec<crate::gliedmass::Leib> {
        let nah = |m: &&Mensch| m.tot.is_none();
        welt.leute
            .iter()
            .filter(nah)
            .filter_map(|m| self.figuren.get(&m.id).filter(|f| f.sichtbar && f.zeigt && !f.clip.is_empty() && f.fuesse.is_active()).map(|f| (m, f)))
            .map(|(m, f)| crate::gliedmass::Leib {
                id: m.id as u64,
                name: format!("{} {}", m.id, m.name),
                clip: f.clip.clone(),
                tut: format!("{:?} {:.2} m/s {:?} dann {:?}{}", m.haltung, m.tempo, m.traegt, m.plan.front(), if f.gang.is_some() { " in der Tür" } else { "" }),
                gestell: f.gestell.clone(),
                dinge: [&f.ding, &f.ding2].into_iter().chain(f.dritte.as_ref().map(|d| &d.1)).cloned().collect(),
                wurzel: f.knoten.get_global_transform(),
            })
            .collect()
    }
    /// The sixteen nearest to the eye, for the bushes they push through.
    pub fn gaenger(&self, auge: Vector3) {
        let mut nah: Vec<(f32, Vector3)> =
            self.figuren.values().filter(|f| f.sichtbar).filter_map(|f| f.lage).map(|l| (l.0.distance_squared_to(auge), l.0)).filter(|n| n.0 < 45. * 45.).collect();
        nah.sort_by(|a, b| a.0.total_cmp(&b.0));
        let platz = |i: usize| nah.get(i).map_or([1e6; 2], |n| [n.1.x, n.1.z]);
        for (k, name) in ["gaenger", "gaenger2"].into_iter().enumerate() {
            let c = [0, 1, 2, 3].map(|j| {
                let (a, b) = (platz(8 * k + 2 * j), platz(8 * k + 2 * j + 1));
                Vector4::new(a[0], a[1], b[0], b[1])
            });
            RenderingServer::singleton().global_shader_parameter_set(name, &Projection::from_cols(c[0], c[1], c[2], c[3]).to_variant());
        }
    }
    /// A bone of somebody who is to be seen, in the world.
    pub fn knochen(&self, id: u32, name: &str) -> Option<Transform3D> {
        let f = self.figuren.get(&id).filter(|f| f.sichtbar && !f.clip.is_empty())?;
        let i = f.gestell.find_bone(&format!("{}_{name}", f.clip.split('_').next()?));
        (i >= 0).then(|| f.gestell.get_global_transform() * f.gestell.get_bone_global_pose(i))
    }
    pub fn clip(&self, id: u32) -> &str {
        self.figuren.get(&id).map_or("", |f| &f.clip)
    }
    /// A lantern, a shield, a pair of tongs.
    pub fn links_voll(&self, id: u32) -> bool {
        self.figuren.get(&id).is_some_and(|f| f.ding2.is_visible())
    }
    /// Seconds into the movement one sees, for whatever has to keep step with the hands.
    pub fn zeit(&self, id: u32) -> Option<f32> {
        self.figuren.get(&id).filter(|f| f.sichtbar).map(|f| f.seit)
    }
    pub fn blick(&self, id: u32) -> Option<f32> {
        self.figuren.get(&id).filter(|f| f.sichtbar).and_then(|f| f.lage.map(|l| l.1))
    }
    /// The skull, and how it is turned.
    pub fn kopf(&self, id: u32) -> Option<Transform3D> {
        let f = self.figuren.get(&id).filter(|f| f.sichtbar && !f.clip.is_empty())?;
        let i = f.gestell.find_bone(&format!("{}_head", f.clip.split('_').next()?));
        (i >= 0).then(|| f.gestell.get_global_transform() * f.gestell.get_bone_global_pose(i))
    }
    /// From the body as it was drawn, upright and looking along +Z, to where the chest is now, and how high that is on it.
    pub fn brust(&self, id: u32) -> Option<(Transform3D, f32)> {
        let f = self.figuren.get(&id).filter(|f| f.sichtbar && !f.clip.is_empty())?;
        let i = f.gestell.find_bone(&format!("{}_chest", f.clip.split('_').next()?));
        let ruhe = (i >= 0).then(|| f.gestell.get_bone_global_rest(i))?;
        Some((f.gestell.get_global_transform() * f.gestell.get_bone_global_pose(i) * ruhe.affine_inverse(), ruhe.origin.y))
    }
    /// The same grip as for the watchman's lantern, measured from the wrist of this body.
    pub fn linke_faust(&self, id: u32) -> Option<Vector3> {
        let art = self.clip(id).split('_').next()?;
        let griff = self.buch.clips.get(&format!("{art}_wache_stehen"))?.zusatz.as_ref()?.ort;
        Some(self.knochen(id, "hand_l")? * Vector3::from_array(griff))
    }
    /// In front of the left hip, where a purse hangs.
    pub fn huefte(&self, id: u32) -> Option<Vector3> {
        let f = self.figuren.get(&id).filter(|f| f.sichtbar && !f.clip.is_empty())?;
        let i = f.gestell.find_bone(&format!("{}_pelvis", f.clip.split('_').next()?));
        let ruhe = (i >= 0).then(|| f.gestell.get_bone_global_rest(i))?;
        let am_leib = f.gestell.get_bone_global_pose(i) * ruhe.affine_inverse();
        Some(f.gestell.get_global_transform() * (am_leib * (ruhe.origin + Vector3::new(0.2, 0.05, 0.09))))
    }
    /// How much of his blood is on his clothes, 0 to 1.
    pub fn blutet(&self, id: u32) -> f32 {
        self.figuren.get(&id).and_then(|f| f.blutig.ist).unwrap_or(0.)
    }
    /// Where the two fists are that hold a cart: how high and how far ahead of the body.
    pub fn faeuste(&self, id: u32) -> Option<Vector2> {
        let f = self.figuren.get(&id).filter(|f| f.sichtbar && (f.clip.ends_with("_schieben") || f.clip.ends_with("_kippen")))?;
        let art = f.clip.split('_').next()?;
        let [l, r] = ["l", "r"].map(|s| f.gestell.find_bone(&format!("{art}_fingers_{s}")));
        (l >= 0 && r >= 0).then(|| {
            let o = (f.gestell.get_bone_global_pose(l).origin + f.gestell.get_bone_global_pose(r).origin) * 0.5;
            Vector2::new(o.y + 0.012, o.z - 0.022)
        })
    }
    /// Everybody who walks out of doors, and what their feet have done.
    pub fn laeufer(&mut self, welt: &Welt, mut f: impl FnMut(crate::abdruck::Laeufer, &[(Vector3, f32)])) {
        for m in welt.leute.iter().filter(|m| m.drin.is_none() && m.tot.is_none() && m.hoch <= 0. && m.bahre.is_none() && !Welt::oben(m)) {
            let Some(g) = self.figuren.get_mut(&m.id).filter(|g| g.sichtbar && g.neigt == 0.) else { continue };
            let Some((ort, blick, _)) = g.lage else { continue };
            let gross = match m.wer {
                Wer::Mann => 1.,
                Wer::Frau => 0.9,
                Wer::Kind => 0.7,
            };
            let genau = g.fuesse.is_active();
            let tritte = if genau { std::mem::take(&mut g.fuesse.bind_mut().tritte) } else { vec![] };
            f(crate::abdruck::Laeufer { wer: m.id as u64, sohle: crate::abdruck::Sohle::Schuh, gross, ort, blick, genau }, &tritte);
        }
    }
    pub fn ort(&self, id: u32) -> Option<Vector3> {
        self.figuren.get(&id).filter(|f| f.sichtbar).and_then(|f| f.lage.map(|l| l.0))
    }
}
