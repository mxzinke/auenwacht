//! Graves: where there is room for one, the hands that dig and fill it, and what keeps off it.
use crate::ereignis::Ereignis;
use crate::leute::{Haltung, Mensch, Rolle, Tun, Wirkung};
use crate::welt::Grab;
use crate::{Ort, Welt, abstand};
use std::collections::VecDeque;

/// Seconds with the spade: open, and shut again.
const GRABEN: f32 = 22.;
const ZUSCHUETTEN: f32 = 9.;
/// Where the body goes, and where one stands with the spade, from the foot of the sign towards the castle.
pub const MITTE: f32 = 1.2;
const FUSSENDE: f32 = 2.38;
/// From row to row: whoever stands at the foot with the spade does not stand in the sign of the next.
const REIHE: f32 = 3.4;
/// So many graves of strangers are kept.
const FREMDE: usize = 15;

impl Welt {
    /// A point in the frame of a grave: beside it, and from its sign towards the castle.
    pub fn am_kopf(&self, grab: Ort, [x, z]: Ort) -> Ort {
        let (s, c) = self.bauten[0].dreh.sin_cos();
        [grab[0] + x * c + z * s, grab[1] - x * s + z * c]
    }
    /// So close to a grave, dug or not.
    pub fn am_grab(&self, p: Ort, rand: f32) -> bool {
        let (s, c) = self.bauten[0].dreh.sin_cos();
        self.graeber.iter().chain(&self.fremde_graeber).any(|g| {
            let d = [p[0] - g.ort[0], p[1] - g.ort[1]];
            (d[0] * c - d[1] * s).abs() < 0.45 + rand && (-0.3 - rand..2.1 + rand).contains(&(d[0] * s + d[1] * c))
        })
    }
    /// The graves: nobody builds, fences, plants or paves there.
    pub(crate) fn geweiht(&self, p: Ort, rand: f32) -> bool {
        self.am_grab(p, rand.min(0.5))
    }
    /// Rows behind the castle, ours on one side and strangers on the other.
    pub(crate) fn reihengrab(&self, k: u32, fremd: bool) -> Ort {
        let (x, breit) = if fremd { (11., 5) } else { (-11., 9) };
        self.bauten[0].welt([x + (k % breit) as f32 * 1.5, -17. - (k / breit) as f32 * REIHE])
    }
    /// Nobody is buried in a rock, under a trunk, in a bed of cabbage, under a road or on top of somebody else.
    pub(crate) fn grabplatz(&self, fremd: bool) -> Option<Ort> {
        let grund = |p: Ort| !self.land.ist_fels(p) && !self.land.nass(p) && !self.land.im_bach(p) && self.land.fest(p) == 0;
        let gut = |o: &Ort| {
            let p = |x: f32, z: f32| self.am_kopf(*o, [x, z]);
            [[0., 0.], [0.6, 0.], [-0.6, 0.], [0., -1.], [0.6, 1.], [-0.6, 1.], [0., 2.], [0., 2.5]].iter().all(|q| {
                let q = p(q[0], q[1]);
                grund(q) && self.karte.frei(q) && !self.bauten.iter().any(|b| b.im_garten(q, 0.3) || b.im_fluegel(q, 0.5))
            }) && !self.land.baeume.iter().any(|b| b.gefaellt.is_none() && abstand(b.ort, p(0., 0.8)) < 1.6)
                && !self.bauten.iter().any(|b| b.drin(*o, 0.8) || b.drin(p(0., 1.8), 0.4))
                && [[0., -0.5], [-0.9, 1.], [0.9, 1.], [0., 0.], [0., 1.], [0., 2.4]].iter().all(|q| !self.am_grab(p(q[0], q[1]), 0.05))
        };
        let alle = || (0..if fremd { 60 } else { 180 }).map(|k| self.reihengrab(k, fremd)).filter(gut);
        // The bushes are left alone as long as there is room beside them.
        alle().find(|o| !self.land.busch_nah(self.am_kopf(*o, [0., 0.8]), 1.2)).or_else(|| alle().next())
    }
    /// Old villages have built over their graves, and long ago a rock could lie on one: those move to the next free place.
    pub(crate) fn graeber_umbetten(&mut self) {
        for i in 0..self.graeber.len() {
            let g = &self.graeber[i];
            let im_weg = |p: Ort| {
                self.land.ist_fels(p)
                    || self.land.baeume.iter().any(|b| b.gefaellt.is_none() && abstand(b.ort, p) < 0.6)
                    || self.land.fest(p) > 0
                    || self.bauten.iter().any(|b| !matches!(b.art, crate::Art::Burg | crate::Art::Weide) && b.drin(p, 0.1) || b.im_garten(p, 0.1))
            };
            if !g.offen
                && [[0., 0.], [0.35, 1.], [-0.35, 1.], [0., 1.9]].iter().any(|&q| im_weg(self.am_kopf(g.ort, q)))
                && let Some(o) = self.grabplatz(false)
            {
                self.graeber[i].ort = o;
            }
        }
    }
    /// A place is kept for whoever has just died.
    pub(crate) fn grab_hoert(&mut self, e: &Ereignis) {
        let Ereignis::Gestorben { mensch: m, grab, .. } = e else { return };
        let g = Grab { ort: *grab, name: m.name.clone(), tag: self.tag(), wer: m.id, offen: true, tiefe: 0., zu: 0. };
        if m.rolle == Rolle::Dorf {
            self.graeber.push(g);
        } else {
            if self.fremde_graeber.len() >= FREMDE {
                self.fremde_graeber.remove(0);
            }
            self.fremde_graeber.push(g);
        }
    }
    pub(crate) fn grab_von(&mut self, wer: u32) -> Option<&mut Grab> {
        self.graeber.iter_mut().chain(&mut self.fremde_graeber).find(|g| g.wer == wer && g.offen)
    }
    /// Idle hands dig it before the stretcher comes. If nobody has, it is open by then all the same.
    pub(crate) fn grab_plan(&self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        if self.alarm() || !(5. ..21.).contains(&self.stunde()) {
            return false;
        }
        let Some(plan) = self.grab_offen(None).filter(|p| matches!(p[0], Tun::Geh(o) if self.frei_fuer(m.id, o))) else { return false };
        p.extend(plan);
        true
    }
    /// Done with the spade he makes room at the foot for the two who bring the body.
    fn vom_grab(&self, grab: Ort) -> Option<Tun> {
        let platz = [[-1.6, 2.75], [1.6, 2.75], [-2.4, 1.2], [2.4, 1.2]].map(|p| self.am_kopf(grab, p));
        platz.into_iter().find(|&o| self.karte.frei(o) && !self.am_grab(o, 0.1)).map(Tun::Geh)
    }
    /// What there is to dig for this one, or for anybody, where nobody is at it yet.
    pub(crate) fn grab_offen(&self, wen: Option<u32>) -> Option<Vec<Tun>> {
        self.graeber.iter().chain(&self.fremde_graeber).filter(|g| g.offen && g.tiefe < 1. && wen.is_none_or(|w| w == g.wer) && self.wer(g.wer).is_some()).find_map(|g| {
            let was = Wirkung::Grab(g.wer);
            let o = self.am_kopf(g.ort, [0., FUSSENDE]);
            let schon = self.leute.iter().any(|n| n.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, w) if *w == was)));
            (!schon && self.karte.frei(o)).then(|| [Tun::Geh(o), Tun::Schau(g.ort), Tun::Tu(Haltung::Graben, 2. * GRABEN, was)].into_iter().chain(self.vom_grab(g.ort)).collect())
        })
    }
    pub(crate) fn grab_graben(&mut self, wer: u32, dt: f32) -> bool {
        self.grab_von(wer).is_none_or(|g| {
            g.tiefe = (g.tiefe + dt / GRABEN).min(1.);
            g.tiefe >= 1.
        })
    }
    pub(crate) fn grab_zuschuetten(&mut self, wer: u32, dt: f32) -> bool {
        self.grab_von(wer).is_none_or(|g| {
            g.zu += dt / ZUSCHUETTEN;
            g.offen = g.zu < 1.;
            !g.offen
        })
    }
    /// The body is in it: the one at the foot shovels, the other steps back from where the sign will stand.
    pub(crate) fn am_offenen_grab(&mut self, wer: u32, traeger: [u32; 2]) -> [Vec<Tun>; 2] {
        let trauert = |t: f32| Tun::Tu(Haltung::Trauern, t, Wirkung::Nichts);
        let Some(o) = self.grab_von(wer).map(|g| g.ort) else { return [vec![trauert(4.5)], vec![trauert(4.5)]] };
        let (kopf, fuss) = (self.am_kopf(o, [0., -0.75]), self.am_kopf(o, [0., FUSSENDE]));
        let weit = |id: u32| self.wer(id).map_or(0., |m| abstand(m.ort, fuss));
        let unten = (weit(traeger[1]) < weit(traeger[0])) as usize;
        [0, 1].map(|k| {
            if k == unten {
                vec![Tun::Geh(fuss), Tun::Schau(o), Tun::Tu(Haltung::Graben, 2. * ZUSCHUETTEN, Wirkung::Zuschuetten(wer)), trauert(4.5)]
            } else {
                vec![Tun::Geh(kopf), Tun::Schau(fuss), trauert(ZUSCHUETTEN + 4.5)]
            }
        })
    }
    /// Called away with the spade in the earth: somebody finishes it, and what never became a grave is none.
    pub(crate) fn graeber_pflegen(&mut self) {
        if !self.graeber.iter().chain(&self.fremde_graeber).any(|g| g.offen) {
            return;
        }
        let leute = &self.leute;
        let noch = |g: &Grab| leute.iter().any(|m| m.id == g.wer || m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Zuschuetten(w)) if *w == g.wer)));
        self.graeber.iter_mut().filter(|g| g.offen && !noch(g)).for_each(|g| g.offen = false);
        self.fremde_graeber.iter_mut().filter(|g| g.zu > 0. && g.offen && !noch(g)).for_each(|g| g.offen = false);
        self.fremde_graeber.retain(|g| !g.offen || noch(g));
    }
}
