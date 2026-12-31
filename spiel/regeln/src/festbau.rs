//! A feast is put up by hands: they fetch poles, boards and garlands from the houses round about, hammer, climb the
//! ladder, and raise the tree together. Afterwards everything goes back the same way. What stands there is `stand`.
use crate::bauen::{Art::*, Bau};
use crate::fest::{Aufbau, Feier, Festding};
use crate::festzeit::{Festzeit, festzeit};
use crate::leute::{Haltung, Mensch, Tun, Wirkung};
use crate::{Ort, TAG, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// What one pair of hands carries to a feast. None of it is a good of the village, it lies in lofts and sheds all year.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Festlast {
    Balken,
    Bretter,
    Tuch,
    Stange,
    Kranz,
    Kette,
    Fass,
    Holz,
    Leiter,
    /// No feast: a sheaf, an armful of straw and a sack of seed, on a farm.
    Garbe,
    Stroh,
    Korn,
    /// Fresh from the loom.
    Teppich,
    /// A basket of linen, for the line behind the house.
    Waesche,
    /// The lord's thalers, on pay day.
    Truhe,
    Wiege,
    /// The colours of a lord on a pole.
    Banner,
    /// A whole fir by its butt over the shoulder, the top drags behind.
    Tanne,
    /// Stars, apples, candles; or what is laid at the foot of the crown.
    Korb,
    /// One length of the maypole, peeled.
    Mast,
}
use Festlast::*;
/// So long before it begins the first ones start, in hours: on a meadow, and on a square with its stage.
pub(crate) const VORLAUF: [f32; 2] = [3.6, 7.5];
/// What is left after that stands there until the morning.
const WACH: std::ops::Range<f32> = 6.2..23.7;
/// Up to here the tree is put together lying down, from here on it is raised.
pub const LIEGT: f32 = 0.7;
/// Up to here the crown of the harvest is bound on the ground, from here on it goes up on its rope.
pub const HUB: f32 = 0.8;
/// Its wreath holds the top off the ground.
const SCHRAEG: f32 = 0.262;
/// Height of the feet on the ladder.
const SPROSSE: f32 = 2.35;
const EPS: f32 = 1e-3;

impl Festding {
    /// Load by load, in the order they are built in.
    pub fn lasten(self) -> &'static [Festlast] {
        match self {
            Festding::Buehne => &[Balken, Balken, Bretter, Bretter, Tuch],
            Festding::Maibaum => &[Mast, Mast, Mast, Kranz],
            Festding::Kette => &[Stange, Stange, Kette],
            Festding::Feuer => &[Holz],
            Festding::Stamm | Festding::Laterne => &[Stange],
            Festding::Tisch => &[Fass],
            Festding::Fahne => &[Balken],
            Festding::Grossfeuer => &[Holz, Holz, Holz, Holz],
            Festding::Kranzpfahl => &[Stange, Kranz],
            Festding::Krone => &[Stange, Garbe, Kranz],
            Festding::Gaben => &[Garbe, Korb],
            Festding::Tanne => &[Tanne, Korb, Korb],
            Festding::Bude => &[Balken, Bretter, Bretter, Kranz],
        }
    }
    /// Put together lying down and raised by several.
    pub fn baum(self) -> bool {
        matches!(self, Festding::Maibaum | Festding::Tanne)
    }
    /// Seconds of work for one, without the carrying.
    fn muehe(self) -> f32 {
        match self {
            Festding::Buehne => 56.,
            Festding::Maibaum => 40.,
            Festding::Kette | Festding::Tanne => 24.,
            Festding::Bude => 26.,
            Festding::Krone => 22.,
            Festding::Grossfeuer => 14.,
            _ => 5.,
        }
    }
    /// So many get in nobody's way at it.
    fn haende(self) -> usize {
        match self {
            Festding::Buehne => 4,
            Festding::Maibaum => 3,
            Festding::Tanne => 3,
            Festding::Kette | Festding::Bude | Festding::Grossfeuer => 2,
            _ => 1,
        }
    }
    /// How far it gets with so many loads, from the ground.
    fn deckel(self, n: u8) -> f32 {
        let n = n as f32;
        match self {
            Festding::Buehne => (n / 5.).min(0.8),
            Festding::Maibaum | Festding::Tanne => LIEGT * n / self.lasten().len() as f32,
            Festding::Kette => n.min(2.) / 3.,
            _ => n / self.lasten().len() as f32,
        }
    }
    /// How many loads are part of it at this stage.
    pub fn verbaut(self, stand: f32) -> u8 {
        let n = match self {
            Festding::Maibaum | Festding::Tanne => stand.min(LIEGT) / LIEGT * self.lasten().len() as f32,
            _ => stand * self.lasten().len() as f32,
        };
        (n - 4. * EPS).ceil().max(0.) as u8
    }
}
/// How far the tree leans, from upright.
pub fn neigung(stand: f32) -> f32 {
    let u = ((stand - LIEGT) / (1. - LIEGT)).clamp(0., 1.);
    (FRAC_PI_2 - SCHRAEG) * (1. - u * u * (3. - 2. * u))
}
/// How far the crown of the harvest has gone up on its rope: 0 on the ground, 1 at the end of the arm.
pub fn hochgezogen(stand: f32) -> f32 {
    let u = ((stand - HUB) / (1. - HUB)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}
/// Where the second end of a chain of lights is: 1 on the ground, 0 up at its post.
pub fn haengt(stand: f32) -> f32 {
    1. - ((stand - 5. / 6.) * 6.).clamp(0., 1.)
}
/// Whoever raises the tree has it on his shoulder and walks towards its foot.
fn hebeplatz(a: &Aufbau, k: u8) -> Ort {
    let auf = FRAC_PI_2 - neigung(a.stand);
    let vorn = k < 2;
    let u = 1. - neigung(a.stand) / (FRAC_PI_2 - SCHRAEG);
    // From below the boughs of a fir nobody gets closer.
    let nah = if a.was == Festding::Tanne { [1.75, 1.45] } else { [1.15, 0.62] };
    let r = ((if vorn { 3.7 } else { 2.5 }) * auf.cos()).min(1.42 / auf.tan().max(0.01)).max(nah[!vorn as usize]);
    // Beside the peeled trunk, not under it: the head wants room.
    let neben = if a.was == Festding::Tanne { 0.27 } else { 0.36 };
    let quer = (if vorn { neben } else { neben + 0.27 * u }) * if k % 2 == 0 { 1. } else { -1. };
    let (s, c) = a.dreh.sin_cos();
    [a.ort[0] + r * s + quer * c, a.ort[1] + r * c - quer * s]
}
impl Aufbau {
    pub(crate) fn neu(was: Festding, ort: Ort, dreh: f32) -> Self {
        Self { was, ort, dreh, da: false, geholt: 0, stand: 0., leiter: None, reigen: 0. }
    }
    pub fn fertig(&self) -> bool {
        self.stand >= 1. - EPS
    }
    /// Behind the counter of a booth.
    pub fn innen(&self) -> Ort {
        self.welt([0.1, -0.2])
    }
    /// A booth is closed at the back and on one side, so that nobody takes the short cut past the kettle. The seller comes in by the open one.
    pub(crate) fn bretterwaende(&self) -> Vec<(Ort, f32, Ort)> {
        if self.was != Festding::Bude {
            return vec![];
        }
        // Thicker to the outside than the boards are, for the shoulders of whoever runs along them.
        vec![(self.welt([0., -1.05]), self.dreh, [3.1, 0.4]), (self.welt([-1.6, 0.]), self.dreh + FRAC_PI_2, [1.75, 0.4])]
    }
    /// Where one stands with a mug, and what one looks at.
    pub(crate) fn theke(&self) -> Vec<(Ort, Ort)> {
        match self.was {
            Festding::Tisch => (0..6).map(|k| k as f32 * TAU / 6.).map(|w| (self.welt([1.35 * w.sin(), 1.35 * w.cos()]), self.ort)).collect(),
            Festding::Bude => [0., -0.85, 0.85].into_iter().flat_map(|x| [([x, 1.72], x), ([x * 1.4 + 0.4, 2.6], x)]).map(|(p, x)| (self.welt(p), self.welt([x, 0.6]))).collect(),
            _ => vec![],
        }
    }
    /// How far it is from here to where it will stand, whatever is there of it by now.
    pub(crate) fn weit_weg(&self, p: Ort) -> f32 {
        let (o, m) = match self.was {
            Festding::Buehne => ([0., 0.45], [4.7, 5.]),
            Festding::Kette => ([0., 0.], [7.9, 0.4]),
            Festding::Stamm => ([0., 0.], [1.7, 0.6]),
            Festding::Fahne | Festding::Laterne => ([0., 0.], [0.4, 0.4]),
            _ => ([0., 0.], [1.5, 1.5]),
        };
        crate::platz::abstand_kasten(p, &(self.welt(o), self.dreh, m)).1
    }
    /// From its frame to the valley.
    pub fn welt(&self, p: Ort) -> Ort {
        let (s, c) = self.dreh.sin_cos();
        [self.ort[0] + p[0] * c + p[1] * s, self.ort[1] - p[0] * s + p[1] * c]
    }
    /// And back into it.
    fn eigen(&self, p: Ort) -> Ort {
        let ((s, c), [x, z]) = (self.dreh.sin_cos(), [p[0] - self.ort[0], p[1] - self.ort[1]]);
        [x * c - z * s, x * s + z * c]
    }
    /// Which ladder the next step needs.
    fn steigt(&self, ab: bool) -> Option<u8> {
        let n = self.was.lasten().len() as u8;
        let zwischen = |a: f32, b: f32| if ab { self.stand > a + EPS && self.stand <= b + EPS } else { self.geholt == n && self.stand >= a - EPS && self.stand < b - EPS };
        match self.was {
            Festding::Kette if zwischen(4. / 6., 5. / 6.) => Some(0),
            Festding::Kette if zwischen(5. / 6., 1.) => Some(1),
            Festding::Buehne if zwischen(0.8, 1.) => Some(0),
            _ => None,
        }
    }
    /// Foot of a ladder, where one stands on it, and what is done up there.
    pub fn leiterplatz(&self, k: u8) -> [Ort; 3] {
        if self.was == Festding::Buehne {
            return [[1.2, -2.88], [1.2, -1.9], [1.2, -1.3]].map(|p| self.welt(p));
        }
        let x: f32 = if k == 0 { -3.758 } else { 3.758 };
        // From the outside, so that the chain hangs free.
        let r = x.signum();
        [[x + 1.58 * r, 0.], [x + 0.6 * r, 0.], [x, 0.]].map(|p| self.welt(p))
    }
}
fn tu(h: Haltung, t: f32, w: Wirkung) -> Tun {
    Tun::Tu(h, t, w)
}
impl Welt {
    /// There is a feast to come or going on; what is still being cleared away is none.
    pub fn fest_steht_an(&self) -> bool {
        self.feier.as_ref().is_some_and(|f| !f.raeumt)
    }
    pub(crate) fn festwach(&self) -> bool {
        WACH.contains(&self.stunde())
    }
    pub(crate) fn vorlauf(&self) -> f64 {
        (VORLAUF[self.buehnenplatz().is_some() as usize] / 24. * TAG) as f64
    }
    /// Stage, chains and barrels on a market square, and whatever belongs to the season.
    pub(crate) fn marktbau(&self, zeit: Festzeit) -> Option<Vec<Aufbau>> {
        let m = self.bauten.iter().find(|b| b.art == Marktplatz && b.fertig())?;
        let (o, w) = self.buehnenplatz()?;
        // The crown swings a metre before its post, and that far it keeps from the stage.
        let (w0, r0) = if zeit == Festzeit::Ernte { (0.633, 7.44) } else { (0.56, 7.2) };
        let baum = m.neben_buehne(self.land.strasse(), w0, r0);
        let mitte = self.festmitte_ding(zeit, baum);
        let mut v = vec![Aufbau::neu(Festding::Buehne, o, w)];
        if mitte != Festding::Maibaum {
            v.push(Aufbau::neu(mitte, baum, if mitte.baum() { self.baumlage(baum, o, &[]) } else { w }));
        }
        if let Some(was) = zeit.beiwerk() {
            for (w2, r) in if was == Festding::Gaben { [(0.489, 7.02), (0.794, 7.85)] } else { [(-0.42, 6.3), (0.95, 7.)] } {
                v.push(Aufbau::neu(was, m.neben_buehne(self.land.strasse(), w2, r), w));
            }
        }
        // Between bench, scales, cross and lime tree (platz::markt).
        for (p, d) in [([0., 8.4], 0.), ([8.4, -1.95], FRAC_PI_2), ([-7.45, 1.13], -1.146)] {
            v.push(Aufbau::neu(Festding::Kette, m.welt(p), m.dreh + d));
        }
        for (k, w, r) in [(10., -0.56, 7.4), (11., 2.6, 7.2)] {
            // Leave room to pass the bench even with somebody sitting on it.
            let ort = |r| m.neben_buehne(self.land.strasse(), w, r);
            let mut o = ort(r);
            if zeit.tisch() == Festding::Tisch {
                let baenke = self.marktbaenke(m);
                if let Some(q) = (0..=4).map(|k| ort(r - k as f32 * 0.3)).find(|&q| baenke.iter().all(|b| b.abstand(q) > crate::sitz::TISCHRAND + 0.8)) {
                    o = q;
                }
            }
            let zur_mitte = (m.ort[0] - o[0]).atan2(m.ort[1] - o[1]);
            v.push(Aufbau::neu(zeit.tisch(), o, if zeit.tisch() == Festding::Tisch { 0.3 * k } else { zur_mitte }));
        }
        if mitte == Festding::Grossfeuer {
            v[1].ort = self.feuerplatz(m, &[&v[..1], &v[2..]].concat());
        }
        if mitte == Festding::Maibaum {
            // Last, so that nothing stands in the way of the dance.
            let ort = self.maiplatz(|w, r| m.neben_buehne(self.land.strasse(), w, r), &v);
            v.insert(1, Aufbau::neu(mitte, ort, self.baumlage(ort, o, &v)));
        }
        Some(v)
    }
    /// Without a fir in the wood there is a fire instead.
    pub(crate) fn festmitte_ding(&self, zeit: Festzeit, o: Ort) -> Festding {
        match zeit.mitte() {
            Festding::Tanne if self.festtanne(o).is_none() => Festding::Feuer,
            was => was,
        }
    }
    /// The fir that is felled for the square: grown, not far, with room to fall and a way to it.
    fn festtanne(&self, o: Ort) -> Option<usize> {
        let mut v: Vec<(f32, usize)> = (self.land.baeume.iter().enumerate())
            .filter(|(i, b)| b.form >= 3 && b.reif() && !self.belegt(*i as u32))
            .map(|(i, b)| (abstand(b.ort, o), i))
            .filter(|x| (14. ..110.).contains(&x.0))
            .collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v.into_iter().take(12).map(|x| x.1).find(|&i| self.faellbar(self.land.baeume[i].ort) && self.karte.suche(o, self.land.baeume[i].ort).is_some())
    }
    /// Out into the wood with an axe, and back with the whole tree over the shoulder.
    fn hole_tanne(&self, m: &Mensch, p: &mut VecDeque<Tun>, o: Ort) -> bool {
        let Some(i) = self.festtanne(o) else { return false };
        let mut q = VecDeque::new();
        if !self.faelle(m, i, 16., &mut q) {
            return false;
        }
        // Only down with it: boughs and top are what it is wanted for.
        let ab = q.iter().position(|t| matches!(t, Tun::Tu(_, _, Wirkung::Baum(_)))).map_or(0, |k| k + 1);
        q.truncate(ab);
        p.extend(q);
        p.extend([tu(Haltung::Stehen, 2.6, Wirkung::Nichts), tu(Haltung::Heben, 2.2, Wirkung::Festtanne(i as u32))]);
        true
    }
    /// The butt is on the shoulder. What is left is the stump.
    pub(crate) fn festtanne_auf(&mut self, m: &mut Mensch, i: u32) -> bool {
        let Some(b) = self.land.baeume.get_mut(i as usize).filter(|b| b.liegt()) else { return false };
        b.arbeit = crate::land::laengst();
        m.festlast_nehmen(Some(Tanne));
        self.gelaende_neu = true;
        true
    }
    /// Which way there is room for a tree of seven metres on the ground, away from this spot.
    pub(crate) fn baumlage(&self, o: Ort, weg: Ort, dinge: &[Aufbau]) -> f32 {
        let wert = |w: f32| {
            let p = |r: f32, q: f32| [o[0] + r * w.sin() + q * w.cos(), o[1] + r * w.cos() - q * w.sin()];
            // The maypole is longer than a fir and comes last, when the places of the others are taken.
            let frei = [(1.5, 0.), (2.5, -0.8), (2.5, 0.8), (3.7, -0.8), (3.7, 0.8), (5.2, -1.4), (5.2, 0.), (5.2, 1.4), (6.8, 0.), (8.2, 0.)]
                .iter()
                .take(if dinge.is_empty() { 9 } else { 10 })
                .map(|x| p(x.0, x.1))
                .filter(|&q| self.karte.frei(q) && dinge.iter().all(|a| a.weit_weg(q) > 0.3))
                .count();
            frei as f32 + if abstand(p(3.5, 0.), weg) > 5. { 3. } else { 0. }
        };
        (0..16).map(|k| k as f32 / 16. * TAU).max_by(|a, b| wert(*a).total_cmp(&wert(*b))).unwrap_or(0.)
    }
    /// Where this load lies the rest of the year: in one of the nearest houses.
    pub(crate) fn festlager(&self, o: Ort, nr: usize) -> &Bau {
        let nahe = self.feier.as_ref().map_or(&[][..], |f| &f.lager);
        let v: Vec<&Bau> = nahe.iter().filter_map(|l| self.bau(l.0)).filter(|b| b.fertig()).collect();
        v.get(nr % v.len().max(1))
            .copied()
            .unwrap_or_else(|| self.bauten.iter().filter(|b| b.fertig()).min_by(|a, b| abstand(a.tuer(), o).total_cmp(&abstand(b.tuer(), o))).unwrap_or(&self.bauten[0]))
    }
    /// The four nearest houses on foot: behind a row of gables the next door can be a long way off.
    fn festhaeuser(&self, o: Ort) -> Vec<(u32, f32)> {
        let mut v: Vec<&Bau> = self.bauten.iter().filter(|b| b.fertig() && matches!(b.art, Wohnhaus | Lager | Burg | Taverne) && self.karte.frei(b.tuer())).collect();
        let luft = |b: &Bau| abstand(b.tuer(), o);
        v.sort_by(|a, b| luft(a).total_cmp(&luft(b)));
        let mut gut: Vec<(u32, f32)> = vec![];
        for b in v {
            if gut.len() == 4 && gut[3].1 <= luft(b) {
                break;
            }
            let Some(p) = self.karte.suche(b.tuer(), o) else { continue };
            gut.push((b.id, p.windows(2).map(|p| abstand(p[0], p[1])).sum()));
            gut.sort_by(|a, b| a.1.total_cmp(&b.1));
            gut.truncate(4);
        }
        gut
    }
    /// Foot and height of the ladder somebody of the feast stands on here.
    pub(crate) fn festleiter(&self, p: Ort) -> Option<(Ort, f32)> {
        self.feier.iter().flat_map(|f| &f.dinge).find_map(|a| {
            let [fuss, oben, _] = a.leiterplatz(a.leiter?);
            (crate::ring::zur_strecke(p, fuss, oben).0 < 0.3).then(|| (fuss, self.land.y(fuss) + SPROSSE))
        })
    }
    /// How many are on it already, or on the way.
    fn dabei(&self, id: u32, k: usize, was: impl Fn(&Wirkung) -> bool) -> usize {
        let meint = |w: &Wirkung| match *w {
            Wirkung::Stellen(i, j) | Wirkung::Festbau(i, j) | Wirkung::Festheben(i, j, _) | Wirkung::Abbauen(i, j) | Wirkung::Festleiter(i, j, ..) => i == id && j as usize == k,
            _ => false,
        };
        self.leute.iter().filter(|m| m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, w) if meint(w) && was(w)))).count()
    }
    /// Nobody takes a stage apart in the dark: whatever needs a ladder on the square waits for the morning.
    fn dran(&self, f: &Feier, a: &Aufbau) -> bool {
        // The last dancers lower the maypole together before June. It needs no ladder.
        !f.baut_ab()
            || f.kalt(a, self.zeit)
                && (self.stunde() < 20.
                    || f.dinge.iter().all(|x| x.was != Festding::Buehne)
                    || matches!(a.was, Festding::Tisch | Festding::Bude)
                    || a.was == Festding::Maibaum && festzeit(self.tag() + 1) != Festzeit::Mai)
    }
    /// Once a second, before and after a feast: enough hands, not more than needed.
    pub(crate) fn trupp_rufen(&mut self, f: &Feier) {
        let lager = if f.lager.is_empty() { self.festhaeuser(f.ort) } else { f.lager.clone() };
        // There and back with a load, and a hand's breadth of time to put it down.
        let gang = 6. + 1.6 * lager.iter().map(|l| l.1).sum::<f32>() / lager.len().max(1) as f32;
        let mut trupp: Vec<u32> = f.trupp.iter().copied().filter(|&i| self.wer(i).is_some_and(|m| m.tauglich() && !self.trotzt(i))).collect();
        let offen: f32 = f
            .dinge
            .iter()
            .filter(|a| self.dran(f, a))
            .map(|a| {
                let n = a.was.lasten().len() as f32;
                if f.baut_ab() { a.stand * a.was.muehe() * 0.6 + a.geholt as f32 * gang } else { (1. - a.stand) * a.was.muehe() + (n - a.geholt as f32) * gang }
            })
            .sum();
        let zeit = if f.baut_ab() { 30. } else { -self.her(f.ab) as f32 * 0.7 };
        let gross = self.dorf().filter(|m| m.tauglich()).count();
        let will = (offen / zeit.max(30.)).ceil().clamp(2., 14.) as usize;
        // In the evening whoever is still there takes something along, by day the village has other work too.
        let abends = f.baut_ab() && self.stunde() > 20.;
        // A hamlet can spare fewer: half of it at the maypole means nobody builds.
        let teil = if self.einwohner() < crate::fest::KLEIN { gross * 2 / 5 } else { gross / 2 };
        let will = will.min(if abends { gross } else { teil.clamp(2, 10) });
        if trupp.len() < will && offen > 0. {
            let aus: Vec<u32> =
                trupp.iter().copied().chain(f.paar.iter().flat_map(|p| [p.0, p.1])).chain(self.vorfall.iter().flat_map(|v| [Some(v.mensch), v.zweiter]).flatten()).collect();
            let neu: Vec<u32> = self
                .helfer(f.ort, &aus)
                .into_iter()
                .filter(|&i| {
                    // Who is angry with the lord does not hang up garlands for him.
                    !self.trotzt(i)
                        && self
                            .wer(i)
                            .is_some_and(|m| !self.am_hackklotz(m) && if abends { m.drin.is_none() && abstand(m.ort, f.ort) < 30. } else { m.drin.is_none() || !self.nacht() })
                })
                .take(will - trupp.len())
                .collect();
            for id in neu {
                if self.rufe(id, vec![]) {
                    trupp.push(id);
                }
            }
        }
        if let Some(f) = &mut self.feier {
            (f.trupp, f.lager) = (trupp, lager);
        }
    }
    /// Things from saves of an earlier day, the stage once nobody is in the way of it, and the end of it all.
    pub(crate) fn festbau_sekunde(&mut self) {
        let buehne = self.buehne.is_some();
        let neu = if self.feier.as_ref().is_some_and(|f| f.laeuft && f.dinge.is_empty()) { self.marktbau(festzeit(self.tag())) } else { None };
        let Some(f) = &mut self.feier else { return };
        if let Some(neu) = neu {
            f.dinge = neu;
            f.dinge.iter_mut().for_each(|a| a.da = buehne);
        }
        for a in &mut f.dinge {
            if a.da && a.geholt == 0 {
                (a.geholt, a.stand) = (a.was.lasten().len() as u8, 1.);
            }
        }
        // The first boards are there, nobody new walks across. Whoever still stands where the stage goes: one step aside, please.
        // Not whoever is on an errand there, that one is gone in a moment anyway.
        let Some(a) = f.dinge.iter().find(|a| a.was == Festding::Buehne && a.geholt > 0 && a.stand <= 0.).copied() else { return };
        for (id, p) in self.bauplatz_leute(&a) {
            let hin = [[p[0], 3.4], [3.5f32.copysign(p[0]), p[1]]].map(|p| a.welt(p)).into_iter().find(|&q| self.karte.frei(q));
            if let Some(hin) = hin.filter(|_| self.wer(id).is_some_and(|m| m.pfad().is_empty() && Self::rufbar(m) && !Self::beauftragt(m))) {
                self.rufe(id, vec![Tun::Geh(hin)]);
            }
        }
    }
    /// Who stands where the stage goes, and where there.
    fn bauplatz_leute(&self, a: &Aufbau) -> Vec<(u32, Ort)> {
        self.leute.iter().filter(|m| m.drin.is_none()).map(|m| (m.id, a.eigen(m.ort))).filter(|(_, p)| p[0].abs() < 2.75 && p[1] > -1.9 && p[1] < 2.6).collect()
    }
    /// The next thing to do for one of the helpers. False if there is nothing left for these hands.
    pub(crate) fn festgriff(&mut self, m: &mut Mensch, p: &mut VecDeque<Tun>) -> bool {
        let Some(f) = self.feier.clone().filter(|f| f.trupp.contains(&m.id)) else { return false };
        let frueh = f.baut_ab() || self.zeit >= f.ab - self.vorlauf();
        // What is left at midnight stands there until the morning.
        let wach = !f.baut_ab() || self.festwach();
        if !frueh || !wach || self.alarm() || m.krank() || self.bedroht(m.ort, 14.).is_some() {
            return false;
        }
        // Once the feast is on, flute and juggler play, and the others drive in the nails.
        if self.fest > 0. && !f.baut_ab() && m.festlast().is_none() && self.spielleute_mit(Some(m)).contains(&Some(m.id)) {
            return false;
        }
        let ab = f.baut_ab();
        let mit_leiter = m.festlast() == Some(Leiter);
        let leitern = |k: usize| self.dabei(f.id, k, |w| matches!(w, Wirkung::Festleiter(..)));
        // Up the ladder first: that is what the others wait for.
        let hoch = f.dinge.iter().enumerate().filter(|(k, a)| (a.steigt(ab).is_some() && self.dran(&f, a) || a.leiter.is_some()) && leitern(*k) == 0);
        if let Some((k, a)) = hoch.min_by(|x, y| abstand(x.1.ort, m.ort).total_cmp(&abstand(y.1.ort, m.ort))) {
            let (id, k8) = (f.id, k as u8);
            let ziel = a.steigt(ab);
            let nr = a.leiter.or(ziel).unwrap_or(0);
            let [fuss, oben, dort] = a.leiterplatz(nr);
            if a.leiter.is_none() && !mit_leiter {
                self.hole_last(m, p, a.ort, k, Leiter);
            }
            p.extend([Tun::Geh(fuss), Tun::Schau(dort)]);
            if a.leiter.is_none() {
                p.push_back(tu(Haltung::Ablegen, 1.8, Wirkung::Festleiter(id, k8, nr, true)));
            }
            if ziel == Some(nr) {
                p.extend([Tun::Steig(oben, true), Tun::Schau(dort), tu(Haltung::Klopfen, 9., Wirkung::Festbau(id, k8)), Tun::Steig(fuss, false), Tun::Schau(dort)]);
            }
            p.push_back(tu(Haltung::Heben, 1.8, Wirkung::Festleiter(id, k8, nr, false)));
            return true;
        }
        if m.festlast().is_some() {
            self.festlast_weg(m, p);
            return true;
        }
        let mut wahl: Vec<(f32, usize, u8)> = vec![];
        for (k, a) in f.dinge.iter().enumerate().filter(|(_, a)| self.dran(&f, a)) {
            let n = a.was.lasten().len() as u8;
            let weit = abstand(a.ort, m.ort) * 0.5 + 3. * k as f32;
            let baut = self.dabei(f.id, k, |w| matches!(w, Wirkung::Festbau(..)));
            let ebenerdig = if ab { a.stand > EPS && a.steigt(true).is_none() } else { a.stand < a.was.deckel(a.geholt) - EPS };
            let baum = a.was.baum() && if ab { a.stand > LIEGT + EPS } else { a.geholt == n && a.stand >= LIEGT - EPS && !a.fertig() };
            if baum {
                let heben = self.dabei(f.id, k, |w| matches!(w, Wirkung::Festheben(..)));
                if heben < 4 {
                    wahl.push((weit - 60., k, 2));
                }
            } else if ebenerdig && baut < a.was.haende() && (a.was != Festding::Buehne || a.stand > 0. || self.bauplatz_leute(a).is_empty()) {
                wahl.push((weit, k, 1));
            }
            let geht = self.dabei(f.id, k, |w| matches!(w, Wirkung::Stellen(..) | Wirkung::Abbauen(..))) as u8;
            let trage = if ab { a.geholt.saturating_sub(a.was.verbaut(a.stand)) > geht } else { a.geholt + geht < n };
            // Stars and candles wait for the tree, or they would be taken for it.
            let erst = !ab && a.was == Festding::Tanne && a.geholt == 0 && geht > 0;
            if trage && !erst {
                wahl.push((weit + if ab { 0. } else { 12. }, k, 0));
            }
        }
        let Some(&(_, k, was)) = wahl.iter().min_by(|a, b| a.0.total_cmp(&b.0)) else { return false };
        let a = f.dinge[k];
        let (id, k8) = (f.id, k as u8);
        match was {
            2 => {
                let belegt = |s: u8| self.leute.iter().any(|x| x.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Festheben(i, j, q)) if *i == id && *j == k8 && *q == s)));
                let s = (0..4).find(|&s| !belegt(s)).unwrap_or(0);
                p.extend([Tun::Geh(hebeplatz(&a, s)), Tun::Schau(a.ort), tu(Haltung::Stehen, 60., Wirkung::Festheben(id, k8, s))]);
            }
            1 => {
                let (hin, dort) = self.festplatz_fuer(m, &a, self.dabei(id, k, |w| matches!(w, Wirkung::Festbau(..))), ab);
                let h = match a.was {
                    // A post is wedged with stones at its foot, on the knees.
                    Festding::Laterne | Festding::Fahne => Haltung::Pflastern,
                    Festding::Krone | Festding::Kranzpfahl if a.stand < 1. / a.was.lasten().len() as f32 - EPS || ab && a.stand <= 1. / a.was.lasten().len() as f32 + EPS => {
                        Haltung::Pflastern
                    }
                    Festding::Krone if a.zieht(ab) => Haltung::Schoepfen,
                    Festding::Krone => Haltung::Jaeten,
                    Festding::Feuer | Festding::Stamm | Festding::Tisch => Haltung::Jaeten,
                    Festding::Tanne | Festding::Gaben | Festding::Grossfeuer => Haltung::Jaeten,
                    // At the wreath one stands, at the trunk one kneels.
                    Festding::Maibaum if a.verbaut_fast() => Haltung::Klopfen,
                    Festding::Maibaum => Haltung::Pflastern,
                    _ => Haltung::Haemmern,
                };
                p.extend([Tun::Geh(hin), Tun::Schau(dort), tu(h, 9., Wirkung::Festbau(id, k8))]);
            }
            _ if ab => {
                let hin = self.neben(m, &a, a.geholt);
                p.extend([Tun::Geh(hin), Tun::Schau(a.ort), tu(Haltung::Heben, 1.4, Wirkung::Abbauen(id, k8))]);
                self.trage_heim(p, a.ort, k + a.geholt as usize - 1, a.was.lasten()[a.geholt as usize - 1]);
            }
            _ => {
                let nr = (a.geholt as usize + self.dabei(id, k, |w| matches!(w, Wirkung::Stellen(..)))).min(a.was.lasten().len() - 1);
                let was = a.was.lasten()[nr];
                if was != Tanne || m.festlast().is_some() || !self.hole_tanne(m, p, a.ort) {
                    self.hole_last(m, p, a.ort, k + nr, was);
                }
                let hin = self.neben(m, &a, nr as u8 + 1);
                p.extend([Tun::Geh(hin), Tun::Schau(a.ort), tu(Haltung::Ablegen, 1.4, Wirkung::Stellen(id, k8))]);
            }
        }
        true
    }
    fn hole_last(&self, m: &Mensch, p: &mut VecDeque<Tun>, o: Ort, nr: usize, was: Festlast) {
        let b = self.festlager(o, nr);
        if m.festlast().is_none() {
            p.extend([Tun::Geh(b.tuer()), Tun::Schau(b.ort), tu(Haltung::Heben, 1.4, Wirkung::Festlast(was))]);
        }
    }
    fn trage_heim(&self, p: &mut VecDeque<Tun>, o: Ort, nr: usize, was: Festlast) {
        // Nobody wants a whole fir in his parlour: it goes to the woodcutter.
        let holz = || {
            let v = self.bauten.iter().filter(|b| was == Tanne && b.art == Holzfaeller && b.fertig() && abstand(b.tuer(), o) < 120.);
            v.min_by(|a, b| abstand(a.tuer(), o).total_cmp(&abstand(b.tuer(), o))).filter(|b| self.karte.suche(o, b.tuer()).is_some())
        };
        let b = holz().unwrap_or_else(|| self.festlager(o, nr));
        p.extend([Tun::Geh(b.tuer()), Tun::Schau(b.ort), tu(Haltung::Ablegen, 1.4, Wirkung::Festweg)]);
    }
    /// The feast went on without it, or there was an alarm: back to where it came from.
    pub(crate) fn festlast_weg(&self, m: &Mensch, p: &mut VecDeque<Tun>) {
        if m.festlast().is_some_and(Festlast::vom_hof) {
            return self.hoflast_weg(m, p);
        }
        self.trage_heim(p, m.ort, 0, m.festlast().unwrap_or(Korb));
    }
    /// Where a load is put down beside what it is for.
    pub fn ablage(&self, a: &Aufbau, nr: u8) -> Ort {
        let (w, r) = match a.was {
            Festding::Buehne => (a.dreh + if nr % 2 == 0 { FRAC_PI_2 } else { -FRAC_PI_2 }, 3.),
            Festding::Maibaum => (a.dreh + PI + 0.5 * (nr as f32 - 2.), 1.1),
            Festding::Kette => (a.dreh + if nr % 2 == 0 { FRAC_PI_2 } else { -FRAC_PI_2 }, 3.),
            Festding::Bude => (a.dreh + [0.5, -0.5, PI, 0.][nr as usize % 4], 2.),
            Festding::Tanne if nr > 1 => (a.dreh + 1.2 * if nr % 2 == 0 { 1. } else { -1. }, 2.2),
            // Not on its ring of stones.
            Festding::Grossfeuer => (a.dreh + 1.6 * nr as f32, 1.6),
            // Behind the post, in front the crown is bound.
            Festding::Krone => (a.dreh + PI + 0.75 * (nr as f32 - 2.), 1.3),
            // Sheaf and basket side by side, not one in the other.
            Festding::Gaben => (a.dreh + if nr % 2 == 0 { 0.7 } else { -0.7 }, 0.75),
            _ => return a.ort,
        };
        [a.ort[0] + r * w.sin(), a.ort[1] + r * w.cos()]
    }
    fn neben(&self, m: &Mensch, a: &Aufbau, nr: u8) -> Ort {
        let o = self.ablage(a, nr);
        let von = (m.ort[0] - o[0]).atan2(m.ort[1] - o[1]);
        let platz = |k: usize| {
            let w = von + ((k + 1) / 2) as f32 * if k % 2 == 0 { 0.5 } else { -0.5 };
            [o[0] + 1.2 * w.sin(), o[1] + 1.2 * w.cos()]
        };
        (0..12).map(platz).find(|&q| self.karte.frei(q) && self.frei_fuer(m.id, q)).unwrap_or(platz(0))
    }
    /// Where one kneels at it, and what one looks at.
    fn festplatz_fuer(&self, m: &Mensch, a: &Aufbau, nr: usize, ab: bool) -> (Ort, Ort) {
        let stellen: Vec<[Ort; 2]> = match a.was {
            Festding::Buehne => vec![
                [[3.15, 0.5], [2.3, 0.5]],
                [[-3.15, 0.5], [-2.3, 0.5]],
                [[1.7, 2.5], [1.7, 1.4]],
                [[-1.7, 2.5], [-1.7, 1.4]],
                [[3.15, -0.8], [2.3, -0.8]],
                [[-3.15, -0.8], [-2.3, -0.8]],
            ],
            Festding::Maibaum if a.verbaut_fast() => vec![[[1.95, 5.1], [1.3, 5.1]], [[-1.95, 5.1], [-1.3, 5.1]], [[0.9, 3.4], [0., 3.4]]],
            Festding::Maibaum => vec![[[0.85, 1.2], [0., 1.2]], [[-0.85, 2.8], [0., 2.8]], [[0.85, 4.2], [0., 4.2]]],
            Festding::Tanne => vec![[[1.75, 1.5], [0., 1.5]], [[-1.6, 2.6], [0., 2.6]], [[1.2, 4.2], [0., 4.2]], [[-1.2, 4.6], [0., 4.6]]],
            Festding::Bude => vec![[[1.9, 0.2], [1.3, 0.2]], [[-1.9, 0.2], [-1.3, 0.2]], [[0.3, 1.5], [0.3, 0.7]], [[-0.3, -1.6], [-0.3, -0.8]]],
            Festding::Kette => {
                let x = if a.stand < 1. / 3. - EPS { -3.758 } else { 3.758 };
                vec![[[x, 0.9], [x, 0.]], [[x, -0.9], [x, 0.]]]
            }
            // The rope comes down behind the post, where on the market a bench stands to one side.
            Festding::Krone if a.zieht(ab) => {
                vec![[[-1.25, -1.08], [0., 0.]], [[-1.6, -0.4], [0., 0.]], [[0., -1.65], [0., 0.]], [[0.8, -1.45], [0., 0.]], [[1.5, -0.7], [0., 0.]]]
            }
            Festding::Krone if a.stand > 1. / 3. - EPS => {
                vec![[[1.1, 1.1], [0., 1.]], [[-1.1, 1.1], [0., 1.]], [[0., 2.15], [0., 1.]], [[0.8, 1.8], [0., 1.]], [[-0.8, 1.8], [0., 1.]]]
            }
            _ => {
                let w = (m.ort[0] - a.ort[0]).atan2(m.ort[1] - a.ort[1]) - a.dreh;
                let r = if matches!(a.was, Festding::Laterne | Festding::Fahne | Festding::Krone | Festding::Kranzpfahl) { 0.85 } else { 1.25 };
                (0..6).map(|k| w + k as f32).map(|w| [[r * w.sin(), r * w.cos()], [0., 0.]]).collect()
            }
        };
        let gut = |x: &&[Ort; 2]| self.karte.frei(a.welt(x[0])) && self.feste_baenke().iter().all(|b| b.abstand(a.welt(x[0])) > 0.38) && self.frei_fuer(m.id, a.welt(x[0]));
        let x = stellen.iter().find(gut).unwrap_or(&stellen[nr % stellen.len()]);
        (a.welt(x[0]), a.welt(x[1]))
    }
    /// While hands are at it. True ends it early.
    pub(crate) fn festbau(&mut self, m: &Mensch, id: u32, k: u8, dt: f32) -> bool {
        let buehne = self.buehne.is_some();
        let Some(f) = self.feier.as_mut().filter(|f| f.id == id) else { return true };
        let ab = f.baut_ab();
        let Some(a) = f.dinge.get_mut(k as usize) else { return true };
        if ab && buehne && a.was == Festding::Buehne {
            return false;
        }
        let v = dt / a.was.muehe();
        if m.hoch > 0. {
            let Some(nr) = a.leiter.filter(|&l| a.steigt(ab) == Some(l)) else { return true };
            let (von, bis) = if a.was == Festding::Buehne { (0.8, 1.) } else { ((4. + nr as f32) / 6., (5. + nr as f32) / 6.) };
            let v = dt * (bis - von) / 7.;
            a.stand = if ab { (a.stand - v).max(von) } else { (a.stand + v).min(bis) };
            return a.stand == if ab { von } else { bis };
        }
        if ab {
            if a.steigt(true).is_some() || a.was.baum() && a.stand > LIEGT + EPS {
                return true;
            }
            // Down with the crown first, then it is taken apart, with other hands and from another place.
            let bis = if a.was == Festding::Krone && a.zieht(true) { HUB } else { 0. };
            a.stand = (a.stand - v * 1.7).max(bis);
            return a.stand <= bis;
        }
        // The helper waits for passers-by to step aside before righting the barrel.
        if a.was == Festding::Tisch
            && a.stand == 0.
            && self.leute.iter().chain([m]).any(|x| x.id != 0 && x.drin.is_none() && x.tot().is_none() && x.hoch <= 0. && abstand(x.ort, a.ort) < crate::sitz::TISCHRAND)
        {
            return false;
        }
        let mut deckel = a.was.deckel(a.geholt);
        if a.was == Festding::Krone {
            deckel = [1. / 3., HUB].into_iter().find(|&x| a.stand < x - EPS).unwrap_or(1.).min(deckel);
        }
        a.stand = (a.stand + v).min(deckel).max(a.stand);
        a.stand >= deckel - EPS
    }
    /// The trunk on several shoulders. Nobody starts alone, but nobody waits for ever either.
    pub(crate) fn festheben(&mut self, m: &mut Mensch, id: u32, k: u8, platz: u8, dt: f32) -> bool {
        let dran = |x: &Mensch| matches!(x.plan().front(), Some(Tun::Tu(_, _, Wirkung::Festheben(i, j, _))) if *i == id && *j == k);
        let n = 1 + self.leute.iter().filter(|x| x.id != m.id && dran(x)).count();
        let Some(f) = self.feier.as_mut().filter(|f| f.id == id) else { return true };
        let ab = f.baut_ab();
        let Some(a) = f.dinge.get_mut(k as usize) else { return true };
        if if ab { a.stand <= LIEGT + EPS } else { a.fertig() } {
            // Whoever comes late to a tree that is down already must not dress it again.
            a.stand = if ab { a.stand.min(LIEGT) } else { 1. };
            return true;
        }
        let begonnen = (LIEGT + 2. * EPS..1. - 2. * EPS).contains(&a.stand);
        if begonnen || n >= 4 || n >= 2 && m.seit > 9. || m.seit > 24. {
            let v = dt * (1. - LIEGT) / (11. * n as f32) * (0.4 + 0.15 * n as f32);
            a.stand = (a.stand + if ab { -v } else { v }).clamp(LIEGT, 1.);
        }
        let ziel = hebeplatz(a, platz);
        let d = abstand(m.ort, ziel);
        if d > 0.001 {
            let s = (0.9 * dt / d).min(1.);
            m.ort = [m.ort[0] + (ziel[0] - m.ort[0]) * s, m.ort[1] + (ziel[1] - m.ort[1]) * s];
            m.tempo = d * s / dt;
        }
        let w = (a.ort[0] - m.ort[0]).atan2(a.ort[1] - m.ort[1]);
        crate::leute::drehen(&mut m.blick, w, dt * 3.);
        false
    }
    /// How high the trunk is where this one stands under it, for the hands.
    pub fn stammhoehe(&self, m: &Mensch) -> Option<f32> {
        let a = self.hebt(m)?;
        Some(abstand(m.ort, a.ort) * (FRAC_PI_2 - neigung(a.stand)).tan())
    }
    /// The tree this one has in hand just now.
    pub fn hebt(&self, m: &Mensch) -> Option<&Aufbau> {
        let Some(Tun::Tu(_, _, Wirkung::Festheben(id, k, _))) = m.plan().front() else { return None };
        self.feier.as_ref().filter(|f| f.id == *id)?.dinge.get(*k as usize)
    }
    /// A load has arrived. Barrels do not come up under somebody's feet.
    pub(crate) fn stell_hin(&mut self, m: &mut Mensch, id: u32, k: u8) -> bool {
        let Some(a) = self.feier.as_mut().filter(|f| f.id == id && !f.baut_ab()).and_then(|f| f.dinge.get_mut(k as usize)) else { return false };
        if m.festlast_abgeben().is_none() || a.geholt as usize >= a.was.lasten().len() {
            return false;
        }
        a.geholt += 1;
        a.da = true;
        true
    }
    pub(crate) fn bau_ab(&mut self, m: &mut Mensch, id: u32, k: u8) -> bool {
        let Some(f) = self.feier.as_mut().filter(|f| f.id == id) else { return false };
        let last = f.dinge.get(k as usize).and_then(|a| f.last(a, a.geholt.checked_sub(1)?));
        let Some(a) = f.dinge.get_mut(k as usize) else { return false };
        if a.geholt <= a.was.verbaut(a.stand) || m.festlast().is_some() {
            return false;
        }
        a.geholt -= 1;
        a.da = a.geholt > 0;
        m.festlast_nehmen(last);
        true
    }
    pub(crate) fn leiter_um(&mut self, m: &mut Mensch, id: u32, k: u8, nr: u8, hin: bool) -> bool {
        let Some(a) = self.feier.as_mut().filter(|f| f.id == id).and_then(|f| f.dinge.get_mut(k as usize)) else { return false };
        if hin == a.leiter.is_some() || hin != (m.festlast() == Some(Leiter)) {
            return false;
        }
        if hin {
            a.leiter = Some(nr);
            m.festlast_abgeben();
        } else {
            a.leiter = None;
            m.festlast_nehmen(Some(Leiter));
        }
        true
    }
    /// What stands in the way of others.
    pub(crate) fn festgestelle(&self) -> Vec<(Ort, f32, [f32; 2])> {
        let mut v = vec![];
        for a in self.feier.iter().flat_map(|f| &f.dinge).filter(|a| a.da) {
            let l = match a.was {
                Festding::Buehne => {
                    // Half a field's diagonal more, so that no free field reaches under the boards.
                    v.push((a.welt([0., 1.95]), a.dreh, [2.3, 1.]));
                    [5.3, 3.6]
                }
                Festding::Maibaum => {
                    if a.stand > EPS && a.stand < LIEGT - 2. * EPS {
                        v.push((a.welt([0., 3.4]), a.dreh, [0.3, 6.]));
                    }
                    [0.4, 0.4]
                }
                // As wide as its lowest boughs.
                Festding::Tanne if a.fertig() => [3.5, 3.5],
                Festding::Tanne => {
                    if a.stand < LIEGT - 2. * EPS {
                        v.push((a.welt([0., 3.2]), a.dreh, [1.6, 4.6]));
                    }
                    [0.4, 0.4]
                }
                Festding::Bude => {
                    // Only the counter, as at any stall, or nobody could get behind it.
                    v.push((a.welt([0., 0.72]), a.dreh, [2.1, 0.7]));
                    continue;
                }
                Festding::Kette => continue,
                // Whoever lights it reaches over the stones, once it burns nobody comes so near.
                Festding::Grossfeuer => [2.4, 2.4],
                Festding::Gaben => [1.1, 1.],
                Festding::Krone => {
                    // Its ribbons hang down to the heads.
                    if a.stand > 1. / 3. + EPS {
                        v.push((a.welt([0., 1.]), a.dreh, [1.2, 1.2]));
                    }
                    [0.3, 0.3]
                }
                Festding::Kranzpfahl => [0.3, 0.3],
                Festding::Feuer => [1.2, 1.2],
                Festding::Stamm => [1.7, 0.3],
                // The path clears the tabletop, not just the barrel below it.
                Festding::Tisch => [1.5, 1.5],
                Festding::Fahne | Festding::Laterne => [0.3, 0.3],
            };
            v.push((a.ort, a.dreh, l));
        }
        v
    }
}
impl Aufbau {
    /// The crown is bound: somebody at the rope.
    fn zieht(&self, ab: bool) -> bool {
        if ab { self.stand > HUB + EPS } else { self.stand > HUB - EPS }
    }
    /// The trunk is whole, now the wreath.
    fn verbaut_fast(&self) -> bool {
        self.stand > LIEGT * 0.74
    }
}

#[test]
fn dauerlauf_das_fass_wird_erst_aufgerichtet_wenn_platz_ist() {
    let mut w = Welt::neu(2);
    w.stelle_hin(Marktplatz, [-34., 26.], 0.);
    w.zeit = (5.0 + 17.5 / 24.) * TAG as f64;
    w.feste(crate::fest::Anlass::Rang);
    let f = w.feier.as_mut().unwrap();
    let k = f.dinge.iter().position(|a| a.was == Festding::Tisch).unwrap();
    let (id, o) = (f.id, f.dinge[k].ort);
    f.dinge[k].geholt = 1;
    let mut m = w.leute[1].clone();
    m.ort = [o[0] + 1.25, o[1]];
    let x = &mut w.leute[0];
    (x.ort, x.drin, x.haltung) = (o, None, Haltung::Stehen);
    for _ in 0..10 {
        let vorher = w.leute[0].ort;
        w.festbau(&m, id, k as u8, crate::SCHRITT);
        if abstand(vorher, o) < crate::sitz::TISCHRAND {
            assert_eq!(w.feier.as_ref().unwrap().dinge[k].stand, 0.);
        }
        w.neben_die_bank();
        assert!(abstand(vorher, w.leute[0].ort) < 0.21);
    }
    assert!(w.feier.unwrap().dinge[k].stand > 0.);
}
