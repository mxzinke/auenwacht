//! Land that was paid for becomes ours when our own people have staked it out: three pennants, carried there and rammed in.
use crate::festbau::Festlast;
use crate::land::Land;
use crate::leute::{Haltung, Tun, Wirkung};
use crate::welt::Was;
use crate::{Ort, TAG, Welt, abstand};
use serde::{Deserialize, Serialize};

/// A stake with a pennant, once it stands.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Marke {
    pub ort: Ort,
    pub steht: bool,
}
const ZAHL: usize = 3;
/// Nobody waits longer than this for a deed that is paid for.
const GEDULD: f64 = 1.6 * TAG as f64;
impl Welt {
    /// Paid, but not staked out yet.
    pub fn zieht_aus(&self, g: usize) -> bool {
        self.land.gebiete.get(g).is_some_and(|x| !x.eigen && x.kauf.is_some())
    }
    pub(crate) fn auszug_beginnen(&mut self, g: usize) {
        let marken = self.marken_suchen(g);
        let x = &mut self.land.gebiete[g];
        (x.kauf, x.marken) = (Some(self.zeit), marken.into_iter().map(|ort| Marke { ort, steht: false }).collect());
        let (name, ort) = (x.name.clone(), x.marken.first().map_or(x.mitte, |m| m.ort));
        self.melde(Was::Auszug(name), ort);
        self.auszug_sekunde();
    }
    /// One where we come in, one as far from it as the land reaches, one in its middle.
    /// No pennant in a brook, not even at its edge.
    fn trocken(&self, p: Ort) -> bool {
        [[0., 0.], [1.4, 0.], [-1.4, 0.], [0., 1.4], [0., -1.4]].iter().all(|d| !self.land.im_bach([p[0] + d[0], p[1] + d[1]]))
    }
    fn marken_suchen(&self, g: usize) -> Vec<Ort> {
        let burg = self.bauten[0].tuer();
        let hin = self.karte.von_hier(burg);
        let mitte = self.land.gebiete[g].mitte;
        let frei = |f: usize| {
            let p = Land::ort(f);
            hin[f]
                && p[0].abs().max(p[1].abs()) < 116.
                && self.karte.gut(p)
                && self.land.gebiet(p) == g
                && self.land.y(p) > 0.5
                && self.trocken(p)
                && self.land.steil(p) < 0.5
                && self.land.baeume.iter().all(|b| abstand(b.ort, p) > 1.6)
                && self.bauten.iter().all(|b| !b.drin(p, 2.5))
        };
        // Every third field is close enough.
        let alle: Vec<Ort> = (0..hin.len()).filter(|f| f % crate::land::N % 3 == 0 && f / crate::land::N % 3 == 0 && frei(*f)).map(Land::ort).collect();
        let rand: Vec<Ort> =
            alle.iter().copied().filter(|p| [[5., 0.], [-5., 0.], [0., 5.], [0., -5.]].iter().any(|d| self.land.gebiet([p[0] + d[0], p[1] + d[1]]) != g)).collect();
        // A pennant is there to be seen: every tree close by counts like a detour.
        let dicht = |p: &Ort| self.land.baeume.iter().filter(|b| b.gefaellt.is_none() && abstand(b.ort, *p) < 8.).count() as f32 * 7.;
        let nah = |v: &[Ort], z: Ort| v.iter().map(|&p| (abstand(p, z) + dicht(&p), p)).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1);
        let mut v: Vec<Ort> = vec![];
        v.extend(nah(&rand, burg));
        v.extend(nah(&alle, mitte));
        // Not at the end of the world: whoever goes there wants to be back for supper.
        let gut = |p: &Ort| 2. * v.iter().map(|q| abstand(*p, *q)).fold(500., f32::min).min(34.) - 0.7 * abstand(*p, burg) - dicht(p);
        let dritte = rand.iter().filter(|p| v.iter().all(|q| abstand(**p, *q) > 16.)).map(|&p| (gut(&p), p)).max_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1);
        v.extend(dritte);
        v.dedup();
        v.truncate(ZAHL);
        v
    }
    /// Every second: does each pennant have somebody who carries it out?
    pub(crate) fn auszug_sekunde(&mut self) {
        for g in 0..self.land.gebiete.len() {
            let Some(seit) = self.land.gebiete[g].kauf.filter(|_| !self.land.gebiete[g].eigen) else { continue };
            let offen: Vec<(usize, Ort)> = self.land.gebiete[g].marken.iter().enumerate().filter(|(_, m)| !m.steht).map(|(k, m)| (k, m.ort)).collect();
            if offen.is_empty() || self.zeit - seit > GEDULD {
                self.land.gebiete[g].marken.retain(|m| m.steht);
                self.erwerben(g);
                continue;
            }
            // By day, and not while the bell rings. Whoever is on the way goes on.
            if !(6.5..17.5).contains(&self.stunde()) || self.alarm() {
                continue;
            }
            let burg = self.bauten[0].tuer();
            let auftrag = |t: &Tun| if let Tun::Tu(_, _, Wirkung::Marke(a, b)) = t { Some((*a, *b)) } else { None };
            let mut unterwegs: Vec<(u32, (u8, u8))> = self.leute.iter().filter(|m| m.tot.is_none()).filter_map(|m| Some((m.id, m.plan.iter().find_map(auftrag)?))).collect();
            for (k, ort) in offen {
                let mein = (g as u8, k as u8);
                if unterwegs.iter().any(|u| u.1 == mein) {
                    continue;
                }
                let schon: Vec<u32> = unterwegs.iter().map(|u| u.0).collect();
                let Some(id) = self.helfer(burg, &schon).into_iter().next() else { break };
                unterwegs.push((id, mein));
                let (platz, hin) = self.vor_der_burg(k as f32 * 1.3 - 1.3);
                let von = self.gegenueber(ort, platz);
                self.rufe(
                    id,
                    vec![
                        Tun::Geh(platz),
                        Tun::Tu(Haltung::Heben, 1.4, Wirkung::Festlast(Festlast::Stange)),
                        Tun::Schau(hin),
                        // The slowest is waited for, more or less.
                        Tun::Tu(Haltung::Stehen, 3. + 2. * (ZAHL - k) as f32, Wirkung::Nichts),
                        Tun::Geh(von),
                        Tun::Schau(ort),
                        Tun::Tu(Haltung::Ablegen, 1.4, Wirkung::Festweg),
                        Tun::Tu(Haltung::Graben, 12., Wirkung::Marke(mein.0, mein.1)),
                        Tun::Tu(Haltung::Graben, 3., Wirkung::Nichts),
                        Tun::Tu(Haltung::Jubeln, 3., Wirkung::Nichts),
                    ],
                );
            }
        }
    }
    pub(crate) fn marke_steht(&mut self, g: u8, k: u8) {
        if let Some(m) = self.land.gebiete.get_mut(g as usize).and_then(|x| x.marken.get_mut(k as usize)) {
            m.steht = true;
        }
    }
}
