//! What stands around the houses: fences, sheds, wood stacks, the well.
//! It is in the way like everything else, so the rules know it.
use crate::bauen::{ALLES, Art, Art::*, Bau, Nein};
use crate::leute::{Haltung, Mensch, Tun, Wirkung};
use crate::{Ort, Welt, abstand};
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Zeug {
    Brunnen,
    Flechtzaun,
    Lattenzaun,
    Bank,
    Holzstoss,
    Huehnerstall,
    Hundehuette,
    Waescheleine,
    Bienenkorb,
    Fass,
    Kiste,
    Heuhaufen,
    Laterne,
    Wegweiser,
    Kapellchen,
    Strohmann,
    /// The threshing floor, with the sheaves along its back, and the dung heap.
    Tenne,
    Misthaufen,
    /// Beside the rack of a home, for kindling.
    Hackklotz,
}
use Zeug::*;
impl Zeug {
    /// Width and depth on the ground.
    pub fn mass(self) -> [f32; 2] {
        match self {
            Brunnen => [2.5, 2.5],
            Flechtzaun | Lattenzaun => [2., 0.22],
            Bank => [1.95, 0.53],
            Holzstoss => [2.1, 0.85],
            Huehnerstall => [2.4, 2.3],
            Hundehuette => [1.2, 1.5],
            Waescheleine => [4.6, 0.7],
            Bienenkorb => [0.9, 0.9],
            Fass => [0.87, 0.87],
            Kiste => [0.94, 0.73],
            Heuhaufen => [1.8, 1.8],
            Laterne => [0.5, 0.5],
            Wegweiser => [0.6, 0.6],
            Kapellchen => [3.5, 4.9],
            Strohmann => [0.7, 0.6],
            Tenne => [4.6, 3.8],
            Misthaufen => [2., 1.8],
            Hackklotz => [0.6, 0.6],
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Stueck {
    pub was: Zeug,
    pub ort: Ort,
    pub dreh: f32,
}
impl Stueck {
    pub fn welt(&self, p: Ort) -> Ort {
        let (s, c) = self.dreh.sin_cos();
        [self.ort[0] + p[0] * c + p[1] * s, self.ort[1] - p[0] * s + p[1] * c]
    }
    pub fn drin(&self, p: Ort, rand: f32) -> bool {
        let (s, c) = self.dreh.sin_cos();
        let d = [p[0] - self.ort[0], p[1] - self.ort[1]];
        let m = self.was.mass();
        (d[0] * c - d[1] * s).abs() <= m[0] / 2. + rand && (d[0] * s + d[1] * c).abs() <= m[1] / 2. + rand
    }
}
impl Bau {
    /// On which side of the door goods without a shelf stand in a row.
    pub fn reihe(&self) -> f32 {
        let (t, (s, c)) = (self.tuer(), self.dreh.sin_cos());
        if self.wehr.is_none() && (t[0] - self.ort[0]) * c - (t[1] - self.ort[1]) * s > 0.5 { -1. } else { 1. }
    }
}
impl Bau {
    /// On a high base the steps before the door reach far into the street, with a rail on either side. Middle and size of the
    /// upper ones; the lowest stay free, there the way to the door begins.
    fn lange_treppe(&self) -> Option<(Ort, [f32; 2])> {
        let (t, (s, c), vorn) = (self.tuer(), self.dreh.sin_cos(), self.mass()[1] / 2.);
        let d = [t[0] - self.ort[0], t[1] - self.ort[1]];
        let tief = d[0] * s + d[1] * c - vorn - 0.2;
        (self.art == Wohnhaus && self.fertig() && tief > 1.).then(|| ([d[0] * c - d[1] * s, vorn + tief / 2.], [1.6, tief]))
    }
    /// Two homes in three have a bench under the window.
    pub fn hausbank(&self) -> bool {
        self.art == Wohnhaus && (self.saat / 11 + self.id as u64) % 3 != 2
    }
}
impl crate::Art {
    /// Trestle, heap and boards under a roof on posts.
    pub(crate) fn gestelle(self) -> &'static [(Ort, [f32; 2])] {
        match self {
            // The trunk lies out over its trestles: with less than a field between its rims one passed right through it.
            Saege => &[([0.22, -0.48], [2.45, 0.9]), ([0., -1.95], [2.6, 0.5]), ([1.5, 1.3], [0.3, 1.9]), ([-1.5, 1.33], [0.45, 1.8]), ([1.62, -0.55], [0.35, 1.3])],
            Holzfaeller => &[([1.5, -0.75], [0.45, 1.8]), ([-1.5, 1.4], [0.4, 0.6]), ([-1.3, -1.4], [0.95, 0.65]), ([-1.3, 0.4], [0.5, 0.95])],
            // The bench at the back wall.
            Foerster => &[([-0.1, -1.5], [2., 0.5])],
            // The foot of the crane, the dressed blocks and the table, the raw ones and the one in work, and the rock on two sides.
            Steinbruch => &[
                ([1.562, -0.79], [2.3, 2.22]),
                ([3.72, -0.34], [0.62, 1.66]),
                ([2.37, 2.85], [2.52, 0.7]),
                ([3.65, 1.42], [0.8, 1.3]),
                ([0.1, 3.3], [1.3, 0.9]),
                ([3.75, 2.35], [0.5, 0.5]),
                ([-4.2, 0.8], [1.6, 6.4]),
                ([-1.2, -4.15], [6.6, 1.3]),
                // The stones under the hook.
                ([-2.37, -0.83], [1., 0.95]),
            ],
            // What bild::hausrat puts into the corners, whichever order it is.
            Salzerei => &[([-1.2, -1.7], [1.2, 0.5]), ([1.4, -1.72], [0.6, 0.55]), ([-1.35, 1.65], [0.7, 0.6])],
            Stollen => &[([-1.55, 1.45], [0.4, 1.7])],
            // The table before the oven: customers went right through it.
            Backstube => &[([-1.1, 3.083], [1.6, 0.95])],
            Ochsenstall => &[([1.6, -2.85], [1.3, 0.65]), ([2.05, -0.1], [0.4, 1.3])],
            _ => &[],
        }
    }
    /// What stands before the front: tables with their benches, the heap of hay, dressed stones, the first goods of the row.
    /// Middle and size, seen from the side of the goods.
    pub(crate) fn vorbau(self) -> &'static [(f32, f32, [f32; 2])] {
        match self {
            Taverne => &[(-3.13, 6.92, [2.25, 1.9]), (3.13, 6.92, [2.25, 1.9])],
            // Their doors are on the right, so the goods lie on the left.
            // The loom stands across, so its posts are closed one by one.
            Handwerkerhaus => &[(2.8, 5.97, [1.35, 0.85]), (-0.55, 6.02, [0.1, 0.95]), (-0.85, 6.45, [0.5, 0.5]), (-0.2, 5.6, [0.5, 0.5])],
            Bauernhof => &[(0.74, 7.41, [1.5, 1.5])],
            Berghuette => &[(3.95, 2.35, [0.8, 2.1])],
            // The firewood.
            Schmiede | Braukeller => &[(1.7, 3.75, [1.5, 0.5])],
            Lager => &[(2.58, 5.25, [2.2, 0.7])],
            Wohnhaus => &[(2.08, 5.2, [2.2, 0.6])],
            // The trunks lie a little nearer to the door than that: whoever comes for them has to get at it.
            Holzfaeller => &[(2.1, 2.75, [1.9, 0.6])],
            _ => &[],
        }
    }
    /// What leans against the walls, as bild::spuren puts it there: the side, how far from its
    /// middle, and how big.
    fn angelehnt(self) -> &'static [(f32, f32, [f32; 2])] {
        match self {
            Schmiede => &[(-1., 0.9, [0.5, 1.]), (1., -1.1, [0.6, 0.8])],
            Holzfaeller => &[(1., 0.2, [0.6, 0.9])],
            Backstube => &[(-1., 0.1, [0.6, 0.9])],
            Braukeller => &[(1., 0.4, [0.6, 0.9])],
            Salzerei => &[(1., 0.6, [0.5, 0.6])],
            _ => &[],
        }
    }
}
/// Half the garden of a house, along the wall and away from it.
pub const BEET: [f32; 2] = [2.1, 3.3];
/// Where the bees stand in it: from its middle away from the house, and behind.
const KORB: [f32; 2] = [1.3, 0.8 - BEET[1]];
/// The square where everybody passes.
pub const PLATZ: Ort = [-1., -5.];

impl Bau {
    pub fn hat_garten(&self) -> bool {
        self.art == Wohnhaus && !self.gartenlos
    }
    /// One garden in four keeps bees, in the corner behind the house and away from it.
    pub fn bienenbank(&self) -> Option<Ort> {
        let (l, m) = (if self.saat % 2 == 0 { 1. } else { -1. }, self.art.plan().mass);
        (self.hat_garten() && self.saat / 7 % 4 == 3).then(|| self.welt([l * (m[0] / 2. + 2.6 + KORB[0]), KORB[1]]))
    }
    /// Is a point in the garden of this house?
    pub fn im_garten(&self, p: Ort, rand: f32) -> bool {
        if !self.hat_garten() {
            return false;
        }
        let m = self.garten([0., 0.]);
        let (s, c) = self.dreh.sin_cos();
        let d = [p[0] - m[0], p[1] - m[1]];
        (d[0] * c - d[1] * s).abs() <= BEET[0] + rand && (d[0] * s + d[1] * c).abs() <= BEET[1] + rand
    }
}
impl Welt {
    pub(crate) fn beete(&self) -> Vec<usize> {
        let nah = |b: &Bau| {
            let m = b.garten([0., 0.]);
            (0..100).map(move |k| [m[0] + (k % 10) as f32 - 4.5, m[1] + (k / 10) as f32 - 4.5])
        };
        self.bauten.iter().filter(|b| b.hat_garten()).flat_map(|b| nah(b).filter_map(|p| self.land.feld(p)).filter(|&f| b.im_garten(self.land.ort(f), 0.2))).collect()
    }
    /// Is there room for the garden on the side the house has it?
    pub(crate) fn garten_passt(&self, b: &Bau) -> bool {
        (0..35).map(|k| ((k % 5) as f32 / 4. - 0.5, (k / 5) as f32 / 6. - 0.5)).all(|(x, z)| {
            let p = b.garten([x, z]);
            self.land.feld(p).is_some()
                && self.land.y(p) > 0.25
                && !self.land.ist_fels(p)
                && self.land.fest(p) == 0
                && !self.land.im_bach(p)
                && !self.geweiht(p, 0.8)
                && abstand(p, PLATZ) > 4.
                && !self.bauten.iter().any(|h| h.id != b.id && !h.weicht() && (h.drin(p, 0.5) || h.im_garten(p, 0.2)))
        })
    }
    /// Everything that stands around a finished house.
    pub fn hof(&self, b: &Bau) -> Vec<Stueck> {
        if b.fertig() { self.hof_soll(b) } else { vec![] }
    }
    /// What of it lies this near. Where the pieces would stand is cheap to ask, whether they do is not.
    pub(crate) fn hof_bei(&self, b: &Bau, o: Ort, weit: f32) -> Vec<Stueck> {
        let nah = |s: &Stueck| abstand(s.ort, o) < weit;
        // The castle's signpost and chapel stand elsewhere.
        if !b.fertig() || b.art != Burg && !Self::hof_roh(b).iter().any(nah) {
            return vec![];
        }
        self.hof_soll(b).into_iter().filter(nah).collect()
    }
    /// How much of the yard is there, the piece somebody works on in parts, and of how many. The garden is the last one.
    pub fn hof_stand(&self, b: &Bau) -> (f32, usize) {
        let n = self.hof_soll(b).len() + b.hat_garten() as usize;
        if b.hof_steht == ALLES && !b.abriss {
            return (n as f32, n);
        }
        let da = (b.hof_steht as usize).min(n) as f32;
        let teil = |m: &crate::leute::Mensch| match m.plan.front() {
            Some(Tun::Tu(h, dauer, Wirkung::Hof(id, auf))) if *id == b.id && m.haltung == *h => {
                let t = (m.seit / dauer.max(0.1)).clamp(0., 1.);
                Some(if *auf { t } else { -t })
            }
            _ => None,
        };
        ((da + self.leute.iter().find_map(teil).unwrap_or(0.)).clamp(0., n as f32), n)
    }
    /// How much of the garden is dug.
    pub fn beet(&self, b: &Bau) -> f32 {
        if !b.hat_garten() || b.fortschritt < 1. && !b.abriss {
            return 0.;
        }
        // Finished long ago, as nearly all are: no need to look what stands around the house.
        if b.hof_steht == ALLES && !b.abriss {
            return 1.;
        }
        let (da, n) = self.hof_stand(b);
        (da + 1. - n as f32).clamp(0., 1.)
    }
    /// Who has built a house sets up the fence as well, and digs the garden. Before a house goes, its yard is cleared.
    pub(crate) fn hof_plan(&mut self, m: &Mensch, p: &mut VecDeque<Tun>, eigen: Option<u32>) -> bool {
        let dran = |x: &Mensch, id: u32| x.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Hof(i, _)) if *i == id));
        let offen = |b: &&Bau| {
            let zu_tun = if b.abriss { b.hof_steht > 0 } else { b.fertig() && b.hof_steht != ALLES };
            zu_tun && b.wehr.is_none() && b.art != Weg && eigen.is_none_or(|e| e == b.id) && !self.leute.iter().any(|x| dran(x, b.id))
        };
        let Some(b) = self.bauten.iter().filter(offen).min_by(|a, b| abstand(a.ort, m.ort).total_cmp(&abstand(b.ort, m.ort))) else { return false };
        let (id, auf) = (b.id, !b.abriss);
        let v = self.hof_soll(b);
        let n = v.len() + b.hat_garten() as usize;
        let da = (b.hof_steht as usize).min(n);
        if da == if auf { n } else { 0 } {
            self.bau_mut(id).unwrap().hof_steht = if auf { ALLES } else { 0 };
            return false;
        }
        let k = if auf { da } else { da - 1 };
        let (orte, ziel, was) = match v.get(k) {
            Some(s) => {
                let r = s.was.mass()[1] / 2. + 0.55;
                (vec![s.welt([0., r]), s.welt([0., -r]), s.welt([0.6, r + 0.3]), s.welt([-0.6, -r - 0.3])], s.ort, if auf { Haltung::Haemmern } else { Haltung::Heben })
            }
            None => (vec![b.garten([0.1, 0.2]), b.garten([-0.1, -0.2]), b.garten([0., 0.4])], b.garten([0., 0.]), Haltung::Graben),
        };
        let dauer = if !auf {
            2.
        } else if was == Haltung::Graben {
            14.
        } else {
            5.
        };
        let Some(o) = orte.into_iter().find(|&o| self.karte.frei(o) && self.frei_fuer(m.id, o)) else {
            // Hemmed in on all sides: then it is done from the next place, and nobody waits for it.
            self.hof_getan(id, auf);
            return false;
        };
        p.push_back(Tun::Geh(o));
        p.push_back(Tun::Schau(ziel));
        p.push_back(Tun::Tu(was, dauer, Wirkung::Hof(id, auf)));
        true
    }
    pub(crate) fn hof_getan(&mut self, id: u32, auf: bool) {
        // Taken back in between: what stands stays.
        let Some(n) = self.bau(id).filter(|b| auf || b.abriss).map(|b| self.hof_stand(b).1) else { return };
        let b = self.bau_mut(id).unwrap();
        let da = (b.hof_steht as usize).min(n);
        b.hof_steht = match auf {
            true if da + 1 >= n => ALLES,
            true => da as u8 + 1,
            false => da.saturating_sub(1) as u8,
        };
    }
    /// Everything that would like to stand around a house.
    fn hof_roh(b: &Bau) -> Vec<Stueck> {
        let mut v = vec![];
        let m = b.art.plan().mass;
        let (w, t) = (m[0] / 2., m[1] / 2.);
        // The side without a garden.
        let l = if b.saat % 2 == 0 { -1. } else { 1. };
        let mut her = |was: Zeug, x: f32, z: f32, dreh: f32| v.push(Stueck { was, ort: b.welt([x, z]), dreh: b.dreh + dreh });
        const QUER: f32 = std::f32::consts::FRAC_PI_2;
        let nr = b.saat / 7;
        match b.art {
            Wohnhaus => {
                let g = -l * (w + 2.6);
                let zaun = if nr % 2 == 0 { Flechtzaun } else { Lattenzaun };
                for k in 0..3 {
                    her(zaun, g - l * BEET[0], -2.2 + 2.2 * k as f32, QUER);
                }
                for k in 0..2 {
                    her(zaun, g + (k as f32 - 0.5) * 2., -BEET[1], 0.);
                }
                // The gate stays open towards the street.
                her(zaun, g - l * 1.1, BEET[1], 0.);
                her(Holzstoss, l * (w + 0.55), -0.6, QUER);
                match nr % 4 {
                    // At a corner behind the house, off the windows: here or there, wherever there is room.
                    0 | 2 => [l, -l].into_iter().for_each(|l| her(Huehnerstall, l * (w + 0.2), -t - 1.9, std::f32::consts::PI)),
                    1 => her(Waescheleine, 0., -t - 1.6, 0.),
                    _ => her(Bienenkorb, g - l * KORB[0], KORB[1], 0.),
                }
                if b.id % 5 == 1 {
                    her(Hundehuette, l * (w + 0.9), t - 0.9, l * QUER);
                }
                if b.hausbank() {
                    her(Bank, 0.5 * b.reihe(), t + 0.36, 0.);
                }
                her(Hackklotz, l * (w + 0.5), 1.15, l * QUER);
                if nr % 3 == 0 {
                    her(Fass, l * (w + 0.5), t - 0.4 - (b.id % 5 == 1) as u8 as f32 * 1.8, 0.);
                }
            }
            // On one side or the other, wherever nobody has to squeeze past.
            Wachturm => [w + 1.5, -w - 1.5].into_iter().for_each(|x| her(Strohmann, x, 0.6, if x > 0. { QUER } else { -QUER })),
            Bauernhof => {
                her(Heuhaufen, w + 1.3, -1.6, 0.);
                her(Heuhaufen, w + 1.5, 0.6, 0.);
                her(Huehnerstall, -w - 1.6, -t + 1.6, -QUER);
                her(Hundehuette, -w - 0.9, t - 0.8, -QUER);
                her(Holzstoss, -w - 0.6, 0.4, QUER);
                [[-w - 1.6, -2.1], [-1.8, -t - 1.5], [2., -t - 1.5], [w + 1.5, -3.6], [w + 1.5, 3.4], [-w - 1.6, 3.4]].into_iter().for_each(|[x, z]| her(Misthaufen, x, z, 0.));
                if let Some((ort, dreh)) = b.tenne.as_ref().and_then(|t| t.ort) {
                    v.push(Stueck { was: Tenne, ort, dreh });
                }
            }
            Forsthuette => {
                her(Holzstoss, w + 0.55, -0.9, QUER);
                her(Holzstoss, w + 0.55, 1.3, QUER);
                her(Fass, -w - 0.55, t - 0.6, 0.);
            }
            Lager => {
                her(Kiste, w + 0.6, t - 0.8, 0.2);
                her(Kiste, w + 0.7, t - 1.9, -0.1);
                her(Fass, w + 0.6, 0.2, 0.);
            }
            Taverne => {
                her(Bank, -w - 0.6, 0.6, -QUER);
                her(Bank, -w - 0.6, -1.7, -QUER);
                her(Fass, w + 0.55, t - 0.6, 0.);
                her(Fass, w + 0.55, t - 1.6, 0.);
                her(Laterne, -w - 0.3, t + 0.7, 0.);
            }
            Gaestehaus => her(Bank, -3.75, t + 0.42, 0.),
            Handwerkerhaus | Berghuette | Uferhaus => {
                her(Kiste, w + 0.6, t - 0.9, 0.1);
                her(Holzstoss, -w - 0.55, 0., QUER);
                her(Bank, if b.art == Handwerkerhaus { -1.05 } else { -w + 1.2 }, t + 0.36, 0.);
            }
            Burg => {
                v.push(Stueck { was: Brunnen, ort: PLATZ, dreh: crate::brunnen::DREH });
                // Water is why they stopped here; in the camp it is only a hole with logs round it, see `wasserloch`. Everything else comes with the castle.
                if b.zeltlager {
                    return v;
                }
                v.push(Stueck { was: Laterne, ort: [PLATZ[0] + 2.6, PLATZ[1] + 1.6], dreh: 0.9 });
                for w in [2.35f32, 3.75, 5.3] {
                    let o = [PLATZ[0] + 3.7 * w.sin(), PLATZ[1] + 3.7 * w.cos()];
                    v.push(Stueck { was: Bank, ort: o, dreh: w + std::f32::consts::PI });
                }
                let o = crate::markt::STRASSE;
                v.push(Stueck { was: Wegweiser, ort: [o[0] + 2.4, o[1] - 1.], dreh: 0.5 });
            }
            _ => {}
        }
        v
    }
    /// Nothing stands in another house, in the water or in front of a door.
    fn steht_frei<'a>(&self, b: &Bau, s: &Stueck, mut nahe: impl Iterator<Item = &'a Bau>) -> bool {
        let m = s.was.mass();
        self.land.y(s.ort) > 0.2
            && !self.land.ist_fels(s.ort)
            // Nobody lays boards over the trough of the pigs.
            && (s.was != Tenne || !s.drin(b.welt(b.sautrog()), 0.9))
            && self.land.feld(s.ort).is_some()
            // Round the well there is room to stand.
            && (b.art == Burg || abstand(s.ort, PLATZ) > m[0] / 2. + 1.9)
            && [[0., 0.], [-0.5, -0.5], [0.5, -0.5], [-0.5, 0.5], [0.5, 0.5]].iter().all(|k| self.land.fest(s.welt([k[0] * m[0], k[1] * m[1]])) == 0)
            && !self.geweiht(s.ort, 0.6)
            && nahe.all(|h| {
                // Where a field has its fence the garden needs none.
                if matches!(s.was, Flechtzaun | Lattenzaun) && matches!(h.art, Acker | Weide) && h.fertig() && h.zaun_daneben(s) {
                    return false;
                }
                if h.id != b.id && s.was == Strohmann && h.art != Weg && h.drin(s.ort, 2.6) {
                    return false;
                }
                h.id == b.id
                    // Even the castle and its door fit within this box.
                    || (h.ort[0] - s.ort[0]).abs() > 22. || (h.ort[1] - s.ort[1]).abs() > 22.
                    || !h.drin(s.ort, m[0].max(m[1]) / 2. + 0.2)
                        && !h.im_garten(s.ort, m[1] / 2. + 0.1)
                        && (h.art == Weg || abstand(h.tuer(), s.ort) > m[0].max(m[1]) / 2. + 0.8)
            })
    }
    /// Looks for a level place for the threshing floor of this farm, the nearest to its door, and stays with it as long as nothing is built there.
    pub fn tenne_suchen(&mut self, id: u32) {
        let Some(b) = self.bau(id).filter(|b| b.art == Bauernhof && b.fertig() && !b.abriss).cloned() else { return };
        let v = self.hof_soll(&b);
        if v.iter().any(|s| s.was == Tenne) {
            return;
        }
        let mut wahl = vec![];
        for (x, z, q) in (0..19 * 19 * 2).map(|k| ((k % 19) as f32 * 1.5 - 13.5, (k / 19 % 19) as f32 * 1.5 - 13.5, k / (19 * 19))) {
            let s = Stueck { was: Tenne, ort: b.welt([x, z]), dreh: b.dreh + q as f32 * std::f32::consts::FRAC_PI_2 };
            // Rather beside the house than behind it.
            wahl.push((abstand(s.ort, b.tuer()) + if z < -3. { 3. } else { 0. } + q as f32 * 0.7, s));
        }
        wahl.sort_by(|a, b| a.0.total_cmp(&b.0));
        let nahe: Vec<&Bau> = self.bauten.iter().filter(|h| abstand(h.ort, b.ort) < 45.).collect();
        let rand =
            |s: &Stueck, r: f32| (0..20).map(|k| [(k % 5) as f32 / 4. - 0.5, (k / 5) as f32 / 3. - 0.5]).map(|q| s.welt([q[0] * (4.6 + r), q[1] * (3.8 + r)])).collect::<Vec<_>>();
        let gut = |s: &Stueck| {
            let ecken = rand(s, 0.5);
            // The wide door stays free, and so does everything else in the yard.
            abstand(s.ort, b.tuer()) > 4.2
                && !ecken.iter().any(|&p| nahe.iter().any(|h| h.drin(p, 0.1)) || v.iter().any(|x| x.drin(p, 0.15)) || !self.karte.frei(p))
                && self.eben(s)
                && self.steht_frei(&b, s, nahe.iter().copied())
        };
        let ort = wahl.iter().map(|x| x.1).find(gut).map(|s| (s.ort, s.dreh));
        let n = v.len() as u8;
        let b = self.bau_mut(id).unwrap();
        b.tenne.get_or_insert_default().ort = ort;
        // Somebody has to lay the boards first.
        if ort.is_some() && b.hof_steht == ALLES {
            b.hof_steht = n;
        }
        self.hof_geaendert();
    }
    /// A floor to thresh on hardly slopes.
    fn eben(&self, s: &Stueck) -> bool {
        let y = [[-2.2, -1.8], [2.2, -1.8], [-2.2, 1.8], [2.2, 1.8]].map(|q| self.land.y(s.welt(q)));
        y.iter().fold(f32::MIN, |a, b| a.max(*b)) - y.iter().fold(f32::MAX, |a, b| a.min(*b)) < 0.75
    }
    /// The same, whether the house is finished or about to go.
    pub fn hof_soll(&self, b: &Bau) -> Vec<Stueck> {
        let mut v = Self::hof_roh(b);
        if let Some(o) = self.land.wesen.einfahrt {
            // The signpost stands where the road really comes in, beside it and facing it.
            for s in v.iter_mut().filter(|s| s.was == Wegweiser) {
                let l = o[0].hypot(o[1]);
                let quer = [o[1] / l, -o[0] / l];
                (s.ort, s.dreh) = ([o[0] + 2.6 * quer[0], o[1] + 2.6 * quer[1]], o[0].atan2(o[1]) + 0.9);
            }
        }
        // Only what is near can be in the way.
        let mut rand = [f32::MAX, f32::MIN, f32::MAX, f32::MIN];
        for s in &v {
            rand = [rand[0].min(s.ort[0]), rand[1].max(s.ort[0]), rand[2].min(s.ort[1]), rand[3].max(s.ort[1])];
        }
        let nahe = |o: Ort| o[0] > rand[0] - 23. && o[0] < rand[1] + 23. && o[1] > rand[2] - 23. && o[1] < rand[3] + 23.;
        let nahe: Vec<&Bau> = self.bauten.iter().chain(self.fremde_bauten()).filter(|h| nahe(h.ort)).collect();
        // Of these one is enough, at the first place that will do.
        let mut da = vec![];
        let mut einmal = |s: &Stueck| {
            !matches!(s.was, Strohmann | Huehnerstall | Tenne | Misthaufen)
                || !da.contains(&s.was) && {
                    da.push(s.was);
                    true
                }
        };
        if b.art == Burg {
            v.extend(self.kapelle());
        }
        v.retain(|s| s.was == Kapellchen || self.steht_frei(b, s, nahe.iter().copied()) && einmal(s));
        // The hens' ladder leads into the open, not through a fence or against a wall: the coop turns until it does.
        for s in v.iter_mut().filter(|s| s.was == Huehnerstall) {
            let frei = |s: &Stueck| {
                [[-0.3, 1.4], [0.3, 1.4], [-0.3, 2.5], [0.3, 2.5]]
                    .iter()
                    .map(|&p| s.welt(p))
                    .all(|p| !self.land.ist_fels(p) && self.land.y(p) > 0.2 && !nahe.iter().any(|h| h.drin(p, 0.15) || h.im_garten(p, 0.15)))
            };
            let mut t = *s;
            for q in [0., 1., -1., 2.] {
                t.dreh = s.dreh + q * std::f32::consts::FRAC_PI_2;
                if frei(&t) {
                    *s = t;
                    break;
                }
            }
        }
        v
    }
    /// The fences of its garden of which this is true. Asking that first is cheap, whether they stand is not.
    pub(crate) fn gartenzaun<'a>(&'a self, b: &'a Bau, nah: impl Fn(&Stueck) -> bool + 'a) -> impl Iterator<Item = Stueck> + 'a {
        let v = if b.art == Wohnhaus && b.fertig() { Self::hof_roh(b) } else { vec![] };
        v.into_iter().filter(move |s| matches!(s.was, Flechtzaun | Lattenzaun) && nah(s) && self.steht_frei(b, s, self.bauten.iter()))
    }
    /// Sits with a table before the chest: nobody can lean forward there.
    pub fn am_tisch(&self, ort: Ort) -> bool {
        self.bauten.iter().any(|b| b.tischbaenke().any(|t| abstand(t, ort) < 0.8))
    }
    /// The nearest free seat on a bench, and the way it faces.
    pub(crate) fn sitzplatz(&mut self, wer: u32, um: Ort, weit: f32) -> Option<(Ort, Ort)> {
        if self.baenke.is_none() {
            let dinge: Vec<Stueck> = self.bauten.iter().flat_map(|b| self.hof(b)).filter(|s| s.was != Bank).collect();
            self.baenke = Some(
                self.bauten
                    .iter()
                    .filter(|b| matches!(b.art, Burg | Taverne | Gaestehaus | Handwerkerhaus | Berghuette | Uferhaus | Wohnhaus))
                    .flat_map(|b| {
                        // The outer benches at the tables of the tavern belong to its walls.
                        let tische = b.tischbaenke().map(|ort| Stueck { was: Bank, ort, dreh: b.dreh + std::f32::consts::PI });
                        self.hof(b)
                            .into_iter()
                            .filter(|s| s.was == Bank && ![-0.47, 0.47].iter().any(|&q| dinge.iter().any(|d| d.drin(s.welt([q, 0.3]), 0.2))))
                            .chain(tische)
                            .map(move |s| (b.ort, s))
                    })
                    .collect(),
            );
        }
        let baenke = self.baenke.as_ref().unwrap().iter().filter(|(o, s)| abstand(*o, um) < weit + 12. && abstand(s.ort, um) < weit).map(|(_, s)| s);
        let plaetze = baenke.flat_map(|s| {
            let (si, c) = s.dreh.sin_cos();
            [-0.47f32, 0.47].map(|q| {
                let o = [s.ort[0] + q * c + 0.15 * si, s.ort[1] - q * si + 0.15 * c];
                (o, [o[0] + 4. * si, o[1] + 4. * c])
            })
        });
        let mut nah = None;
        let mut bis = f32::INFINITY;
        for p in plaetze {
            let d = abstand(p.0, um);
            // In an alley between two houses a bench may be walled in by the loom: nobody climbs over it to sit down.
            let hin = || self.karte.nah_ort(p.0).is_some_and(|f| abstand(f, p.0) < 2. && !self.karte.am_zaun(p.0, f));
            if d < bis && self.frei_fuer(wer, p.0) && hin() {
                nah = Some(p);
                bis = d;
            }
        }
        nah
    }
    /// Every fence of field and garden, and the parapets of the bridges.
    pub fn zaeune(&self) -> Vec<(Ort, f32, Ort)> {
        let feld = self.bauten.iter().filter(|b| b.fertig() && matches!(b.art, Acker | Weide)).flat_map(|b| b.feldzaun());
        let garten = self.bauten.iter().flat_map(|b| self.hof(b)).filter(|s| matches!(s.was, Lattenzaun | Flechtzaun)).map(|s| (s.ort, s.dreh, s.was.mass()));
        // What stands in an open workshop is no fence, but nobody walks through it either.
        let bock = self.bauten.iter().filter(|b| b.fertig()).flat_map(|b| b.art.gestelle().iter().map(|&(o, mass)| (b.welt(o), b.dreh, mass)));
        // From the bench behind it the nearest free field may lie on the far side of the loom.
        let webstuhl = self.bauten.iter().filter(|b| b.fertig() && b.art == Handwerkerhaus).map(|b| (b.welt(crate::stube::WEBSTUHL), b.dreh + crate::stube::WEBBLICK, [1.2, 0.16]));
        let buden = self.feier.iter().flat_map(|f| &f.dinge).filter(|a| a.da).flat_map(|a| a.bretterwaende());
        let gelaender = self.bruecken().iter().flat_map(|b| b.gelaender());
        feld.chain(garten).chain(bock).chain(webstuhl).chain(buden).chain(gelaender).chain(self.lagerzaeune()).collect()
    }
    /// Takes the fields away on which something of a yard stands.
    pub(crate) fn hofwaende(&self, w: &mut [bool]) {
        for b in &self.bauten {
            if b.fertig() && matches!(b.art, Acker | Weide) {
                for (o, winkel, mass) in b.feldzaun() {
                    self.land.raster.wand(w, o, winkel, mass, 0.45);
                }
            }
            for &(x, z, mass) in b.fertig().then(|| b.art.vorbau()).unwrap_or_default() {
                self.land.raster.wand(w, b.welt([x * b.reihe(), z]), b.dreh, mass, 0.36);
            }
            if let Some((o, mass)) = b.lange_treppe() {
                self.land.raster.wand(w, b.welt(o), b.dreh, mass, 0.05);
            }
            // The tub of flowers or the pumpkins on the inner side of the door (bild::spuren).
            if b.art == Wohnhaus && b.fertig() {
                let (t, (s, c)) = (b.tuer(), b.dreh.sin_cos());
                let x = (t[0] - b.ort[0]) * c - (t[1] - b.ort[1]) * s;
                self.land.raster.wand(w, b.welt([x - x.signum() * 1.13, b.mass()[1] / 2. + 0.32]), b.dreh, [0.6, 0.6], 0.2);
            }
            for &(seite, z, mass) in b.fertig().then(|| b.art.angelehnt()).unwrap_or_default() {
                self.land.raster.wand(w, b.welt([seite * (b.mass()[0] / 2. + 0.28), z]), b.dreh, mass, 0.2);
            }
            for &(o, mass) in b.fertig().then(|| b.art.gestelle()).unwrap_or_default() {
                // The ways between them are narrower than a field: only what is covered by it is closed.
                self.land.raster.wand(w, b.welt(o), b.dreh, mass, 0.05);
            }
            for s in self.hof(b) {
                if s.was == Tenne {
                    // One walks over the floor, but not through the sheaves.
                    let (z, tief) = crate::tenne::REIHE;
                    self.land.raster.wand(w, s.welt([0., z]), s.dreh, [s.was.mass()[0], tief], 0.36);
                    continue;
                }
                // Half a field and a bit: along the seam of two rows of fields a fence would close none of them.
                self.land.raster.wand(w, s.ort, s.dreh, s.was.mass(), if matches!(s.was, Lattenzaun | Flechtzaun) { 0.51 - s.was.mass()[1] * 0.5 } else { 0.36 });
            }
        }
        debug_assert!(w.len() == self.land.felder());
    }
    /// Would a new house stand in a garden, on the square or on a yard?
    pub(crate) fn im_weg(&self, art: Art, p: Ort, nahe: &[&Bau]) -> Option<Nein> {
        if abstand(p, PLATZ) < if art == Weg { 1.4 } else { 4.4 } {
            Some(Nein::Brunnen)
        } else if self.geweiht(p, 0.9) {
            Some(Nein::Kapelle)
        } else {
            nahe.iter().any(|b| b.im_garten(p, 0.05)).then_some(Nein::Garten)
        }
    }
}

impl Bau {
    /// Does the fence of this field already run where that stretch would stand, or that stretch end in it?
    fn zaun_daneben(&self, s: &Stueck) -> bool {
        let m = self.mass();
        if abstand(self.ort, s.ort) > m[0].hypot(m[1]) / 2. + 3. {
            return false;
        }
        let enden = [-1., 1.].map(|q| s.welt([q, 0.]));
        enden.iter().any(|&p| self.drin(p, 0.12))
            || self.feldzaun()[..5].iter().any(|&(o, dreh, [l, _])| {
                let (si, c) = dreh.sin_cos();
                let d = [s.ort[0] - o[0], s.ort[1] - o[1]];
                (s.dreh - dreh).sin().abs() < 0.35 && (d[0] * si + d[1] * c).abs() < 1.15 && (d[0] * c - d[1] * si).abs() < l / 2. + 0.3
            })
    }
    /// Where the pigs of this farm are fed, before the house.
    pub fn sautrog(&self) -> Ort {
        [-2.9, self.art.plan().mass[1] * 0.5 + 1.75]
    }
    /// The gate is in the middle of the front and as wide as two panels.
    pub(crate) fn feldzaun(&self) -> [(Ort, f32, Ort); 7] {
        let [w, t] = self.art.plan().mass.map(|x| x * 0.5 - 0.078);
        let quer = self.dreh + std::f32::consts::FRAC_PI_2;
        let n = (self.art.plan().mass[0] / 2.) as u32;
        let feld = 2. * w / n as f32;
        let halb = w - feld;
        [
            (self.welt([0., -t]), self.dreh, [2. * w, 0.16]),
            (self.welt([-w, 0.]), quer, [2. * t, 0.16]),
            (self.welt([w, 0.]), quer, [2. * t, 0.16]),
            (self.welt([halb * 0.5 - w, t]), self.dreh, [halb, 0.16]),
            (self.welt([w - halb * 0.5, t]), self.dreh, [halb, 0.16]),
            (self.welt([-1.945, t - 0.97]), quer, [1.931, 0.16]),
            (self.welt([1.945, t - 0.97]), quer, [1.931, 0.16]),
        ]
    }
}
