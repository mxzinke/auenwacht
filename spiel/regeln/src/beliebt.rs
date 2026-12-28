//! What it is worth to be liked, and what it costs not to be: who pays honestly, who comes along when the lord calls, who has had enough.
//! Every family for itself. Hands and moods, no signs.
use crate::leute::{Mensch, Wer};
use crate::welt::{Grund, Haushalt};
use crate::wirkt::MERKT;
use crate::{Art::Brunnenhaus, Welt};

/// So many evenings in a row below `VERDROSSEN` until a family has had enough, and above `WIEDER_GUT` it is forgotten.
const GENUG: u8 = 5;
const VERDROSSEN: f32 = -0.2;
const WIEDER_GUT: f32 = -0.1;
/// Below this they hide so much that the collector notices.
pub const VERSTECKT: f32 = 0.8;
/// Nearer than this to the castle an enemy needs no persuasion: then everybody comes.
const NOT: f32 = 110.;
/// What is held against the lord by a family whose people were made to come, and what it does to the heart of the troop if all of them were.
const ZWANG: f32 = 0.4;
const UNWILLIG: f32 = 0.35;
/// From so many people on they expect more than a full bowl, and at the second number twice as much.
const ANSPRUCH: [f32; 2] = [40., 100.];

/// The mood as a number from 0 to 100.
pub fn punkte(laune: f32) -> f32 {
    (laune.clamp(-1., 1.) + 1.) * 50.
}
fn kurve(x: f32, p: &[(f32, f32)]) -> f32 {
    match p.iter().position(|q| x < q.0) {
        Some(0) => p[0].1,
        Some(i) => p[i - 1].1 + (p[i].1 - p[i - 1].1) * (x - p[i - 1].0) / (p[i].0 - p[i - 1].0),
        None => p[p.len() - 1].1,
    }
}
/// How much of what is due a family of this mood shows at the door.
fn zahlwille(laune: f32) -> f32 {
    kurve(laune, &[(-1., 0.1), (-0.6, 0.35), (-0.2, 0.7), (0.4, 1.)])
}
/// How many of a hundred would take up a spear without being told twice.
fn mut_zum_dienst(laune: f32) -> f32 {
    kurve(laune, &[(-1., 0.), (-0.6, 0.1), (-0.2, 0.5), (0.4, 1.)])
}
/// How heavy the small things weigh, in a hamlet and in a town.
pub(crate) fn anspruch(leute: usize) -> f32 {
    1. + ((leute as f32 - ANSPRUCH[0]) / (ANSPRUCH[1] - ANSPRUCH[0])).clamp(0., 1.)
}
impl Haushalt {
    /// Whom the lord has helped pays, whoever holds something against him keeps half of it behind the oven.
    fn zahlt_bei(&self, laune: f32) -> f32 {
        if self.dank > MERKT {
            1.
        } else if self.dank < -MERKT {
            zahlwille(laune).min(0.5)
        } else {
            zahlwille(laune)
        }
    }
    pub fn zahlt(&self) -> f32 {
        self.zahlt_bei(self.laune)
    }
    fn zieht_mit(&self, mensch: u32) -> bool {
        if self.dank.abs() > MERKT {
            return self.dank > 0.;
        }
        // The same ones every time, so that nobody changes his mind from one look to the next.
        (mensch.wrapping_mul(7919) % 1009) as f32 / 1009. < mut_zum_dienst(self.laune)
    }
    /// Out of humour for so long that they look for another lord.
    pub fn hat_genug(&self) -> bool {
        self.verdrossen >= GENUG && self.laune < WIEDER_GUT
    }
}
impl Welt {
    fn mittel(&self, f: impl Fn(&Haushalt) -> f32) -> f32 {
        if self.haushalte.is_empty() { 0. } else { self.haushalte.iter().map(f).sum::<f32>() / self.haushalte.len() as f32 }
    }
    /// From 0 to 100.
    pub fn beliebtheit(&self) -> f32 {
        punkte(self.mittel(|h| h.laune))
    }
    /// Where it is going, in points: what weighs on them today has not all arrived yet.
    pub fn beliebtheit_zieht(&self) -> f32 {
        50. * self.mittel(|h| if h.gruende.is_empty() { 0. } else { h.gruende.iter().map(|g| g.1).sum::<f32>().clamp(-1., 1.) - h.laune })
    }
    /// What lifts and what presses the whole village, in points, the heaviest first.
    pub fn beliebt_weil(&self) -> Vec<(Grund, f32)> {
        let mut v: Vec<(Grund, f32)> = vec![];
        for g in self.haushalte.iter().flat_map(|h| &h.gruende) {
            match v.iter_mut().find(|x| x.0 == g.0) {
                Some(x) => x.1 += g.1,
                None => v.push(*g),
            }
        }
        let n = self.haushalte.len().max(1) as f32;
        v.iter_mut().for_each(|x| x.1 *= 50. / n);
        v.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
        v
    }
    /// How well a family is, from 0 to 100. It falls with the first empty bowl, days before anybody lies in bed.
    pub fn wohlauf(&self, h: &Haushalt) -> f32 {
        let (mut n, mut krank) = (0, 0);
        for m in self.dorf().filter(|m| m.haushalt == h.id && m.tot.is_none()) {
            (n, krank) = (n + 1, krank + (m.krank || m.wund > 0) as u32);
        }
        let brunnen = self.einwohner() >= ANSPRUCH[0] as usize && !self.hat(Brunnenhaus);
        (100. - 17. * h.hunger.min(2.) - 17. * h.kalt.min(2.) - 45. * krank as f32 / n.max(1) as f32 - if brunnen { 10. } else { 0. }).max(0.)
    }
    pub fn gesundheit(&self) -> f32 {
        self.mittel(|h| self.wohlauf(h))
    }
    /// Families that show the collector less than they have.
    pub fn verschweigen(&self) -> impl Iterator<Item = &Haushalt> {
        self.haushalte.iter().filter(|h| h.zahlt() < VERSTECKT)
    }
    /// How honest the whole village would be after the tax has gone from the rate they feel to this one.
    pub(crate) fn zahlt_im_schnitt(&self, anders: f32) -> f32 {
        if self.haushalte.is_empty() { 1. } else { self.mittel(|h| h.zahlt_bei(h.laune + anders)) }
    }
    /// Would come without being told twice.
    pub fn kommt_gern(&self, m: &Mensch) -> bool {
        self.haushalt(m.haushalt).is_none_or(|h| h.zieht_mit(m.id))
    }
    /// The enemy is at the door: nobody asks then who is liked.
    pub fn alle_wehren_sich(&self) -> bool {
        self.alarm() || self.bedroht(self.bauten[0].ort, NOT).is_some()
    }
    /// So many of those who could come do so of their own accord.
    pub fn freiwillige(&self) -> usize {
        let v = self.aufgebot();
        if self.alle_wehren_sich() { v.len() } else { v.iter().filter_map(|&i| self.wer(i)).filter(|m| self.kommt_gern(m)).count() }
    }
    /// Those among them who do not want to are made to: their families remember it. The share of them.
    pub(crate) fn zwingen(&mut self, ids: &[u32]) -> f32 {
        if self.alle_wehren_sich() || ids.is_empty() {
            return 0.;
        }
        let unwillig: Vec<u32> = ids.iter().filter_map(|&i| self.wer(i)).filter(|m| !self.kommt_gern(m)).map(|m| m.haushalt).collect();
        for h in self.haushalte.iter_mut().filter(|h| unwillig.contains(&h.id)) {
            h.dank = (h.dank.min(0.) - ZWANG).max(-1.);
        }
        if !unwillig.is_empty() {
            self.launen();
        }
        unwillig.len() as f32 / ids.len() as f32
    }
    pub(crate) fn unwillig(teil: f32) -> f32 {
        UNWILLIG * teil
    }
    /// Once an evening.
    pub(crate) fn verdruss(&mut self) {
        for h in &mut self.haushalte {
            if h.laune < VERDROSSEN {
                h.verdrossen = h.verdrossen.saturating_add(1);
            } else if h.laune >= WIEDER_GUT {
                h.verdrossen = 0;
            }
        }
    }
    /// The unhappiest first, and only a few at a time: a village empties slowly.
    pub(crate) fn geht_aus_unmut(&self, h: &Haushalt) -> bool {
        h.hat_genug()
            && self.haushalte.iter().filter(|x| x.koffer).count() < 1 + self.haushalte.len() / 15
            && self.dorf().any(|m| m.haushalt == h.id && m.wer != Wer::Kind)
            && self.haushalte.iter().filter(|x| x.hat_genug() && !x.koffer).all(|x| x.laune >= h.laune)
    }
}
