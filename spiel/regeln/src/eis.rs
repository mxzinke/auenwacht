//! The lake in winter: where it freezes first, whom it carries, and what people do on it.
use crate::bauen::Art::*;
use crate::land::{BURG, Land, rauschen};
use crate::leute::{Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use crate::{Ort, SCHRITT, TAG, Welt, abstand, wetter};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Centimetres that carry whoever walks there, with some to spare.
pub const TRAEGT: f32 = 8.;
/// Rotten ice carries nobody, however thick it is.
pub const MORSCH: f32 = 0.2;
/// Where current or spring keep the water open.
const OFFEN: f32 = 40.;
type Plan = VecDeque<Tun>;

/// The slide of the children.
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Bahn {
    /// The last step on land, where the run begins, where the longest slide ends.
    pub ufer: Ort,
    pub an: Ort,
    pub aus: Ort,
    /// To this side lies the bank; there one walks back.
    pub seite: Ort,
    /// How polished it is, 0 to 1. Fresh snow covers it.
    pub glatt: f32,
}
impl Bahn {
    /// Metres along the slide and beside it, to the bank.
    pub fn punkt(&self, l: f32, quer: f32) -> Ort {
        let ganz = abstand(self.an, self.aus);
        let d = [(self.aus[0] - self.an[0]) / ganz, (self.aus[1] - self.an[1]) / ganz];
        [self.an[0] + d[0] * l + self.seite[0] * quer, self.an[1] + d[1] * l + self.seite[1] * quer]
    }
    fn lage(&self, p: Ort) -> (f32, f32) {
        let ganz = abstand(self.an, self.aus);
        let d = [(self.aus[0] - self.an[0]) / ganz, (self.aus[1] - self.an[1]) / ganz];
        let v = [p[0] - self.an[0], p[1] - self.an[1]];
        (v[0] * d[0] + v[1] * d[1], v[0] * self.seite[0] + v[1] * self.seite[1])
    }
    fn drauf(&self, p: Ort) -> bool {
        let (l, q) = self.lage(p);
        (0.4..LANG + 0.6).contains(&l) && q.abs() < 0.6
    }
}
/// Metres of the slide, and of the run in front of it.
const LANG: f32 = 9.;
const ANLAUF: f32 = 2.6;

fn stufe(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// Metres from the middle of a ford, those along the river count less than half.
fn strom_der_furt([ax, az, bx, bz, _]: [f32; 5], p: Ort) -> f32 {
    let l = (bx - ax).hypot(bz - az).max(0.1);
    let v = [(bx - ax) / l, (bz - az) / l];
    let d = [p[0] - (ax + bx) / 2., p[1] - (az + bz) / 2.];
    (d[0] * v[0] + d[1] * v[1]).hypot(0.45 * (d[0] * v[1] - d[1] * v[0]))
}
impl Land {
    /// By how many centimetres the ice of every field lags behind that of a quiet bay.
    /// It starts at the bank, bays come first, the middle last. Where a brook runs in, or a spring rises, it stays open.
    pub(crate) fn eis_neu(&mut self) {
        let n = self.n();
        let see = crate::raster::verteilt(self.felder(), |i| self.y(self.ort(i)) < 0.);
        let mut weit: Vec<f32> = see.iter().map(|&s| if s { 99. } else { 0. }).collect();
        let mut zieh = |i: usize, vor: [(isize, f32); 4]| {
            if (1..n - 1).contains(&(i % n)) && (1..n - 1).contains(&(i / n)) {
                weit[i] = vor.iter().map(|&(d, l)| weit[(i as isize + d) as usize] + l).fold(weit[i], f32::min);
            }
        };
        let n = n as isize;
        (0..self.felder()).for_each(|i| zieh(i, [(-1, 1.), (-n, 1.), (-n - 1, 1.414), (-n + 1, 1.414)]));
        (0..self.felder()).rev().for_each(|i| zieh(i, [(1, 1.), (n, 1.), (n + 1, 1.414), (n - 1, 1.414)]));
        let mut quellen: Vec<Ort> = (0..self.felder())
            .filter(|&i| see[i] && weit[i] < 1.5 && (-2..=2).any(|a: isize| (-2..=2).any(|b: isize| self.bach.get((i as isize + a * n + b) as usize).is_some_and(|b| *b > 100))))
            .map(|f| self.ort(f))
            .collect();
        if self.bachlauf > 1 {
            // The bed itself lies below the lake near its mouth: only where it ends does it run in.
            quellen = self.laeufe.iter().filter_map(|l| l.last()).map(|q| [q[0], q[1]]).filter(|&p| self.y(p) < 0.2).collect();
        }
        if quellen.is_empty() && self.wesen.furten.is_empty() {
            // No brook in sight: a spring, on the far side from the castle.
            quellen.extend(
                (0..self.felder()).filter(|&i| see[i] && (5. ..7.5).contains(&weit[i])).map(|f| self.ort(f)).max_by(|a, b| abstand(*a, BURG).total_cmp(&abstand(*b, BURG))),
            );
        }
        // The small round ponds of a thrown valley would show how the distance is counted.
        let wild = if self.wesen.einfahrt.is_some() { 6.5 } else { 2.4 };
        self.eis = crate::raster::verteilt(self.felder(), |i| {
            if !see[i] {
                return 0.;
            }
            let p = self.ort(i);
            let ufer = (0..24).filter(|k| {
                let (w, r) = (*k as f32 * 0.785, 5. * (1 + k / 8) as f32);
                self.feld([p[0] + r * w.sin(), p[1] + r * w.cos()]).is_none_or(|f| !see[f])
            });
            let bucht = stufe(0.25, 0.7, ufer.count() as f32 / 24.);
            let still = 17.5 * stufe(2.5, 18., weit[i]) * (1.12 - 0.6 * bucht) + wild * (rauschen(p[0] / 8., p[1] / 8., 911) - 0.4);
            // In a thrown valley the open water frays out, a round hole would look punched.
            let fransen = if self.wesen.einfahrt.is_some() { 5.5 * (rauschen(p[0] / 4., p[1] / 4., 914) - 0.45) } else { 0. };
            let strom = fransen + quellen.iter().map(|q| abstand(*q, p)).fold(99., f32::min);
            // The current over a ford never freezes over, it keeps a ragged tongue open up and down the river.
            let furt = self.wesen.furten.iter().map(|&f| strom_der_furt(f, p)).fold(99., f32::min) + 7. * (rauschen(p[0] / 5., p[1] / 5., 913) - 0.5);
            let offen = (1. - stufe(1.5, if self.bachlauf > 1 { 5.5 } else { 7.5 }, strom + 1.5 * (rauschen(p[0] / 3., p[1] / 3., 912) - 0.5))).max(1. - stufe(3.5, 9., furt));
            still.max(0.) + OFFEN * offen
        })
        .into();
    }
    pub fn eisverzug(&self, p: Ort) -> f32 {
        let q = self.raster.ab_ecke(p).map(|k| k - 0.5);
        let (i, j) = (q[0].floor(), q[1].floor());
        let (a, b) = (q[0] - i, q[1] - j);
        let h = |x: f32, y: f32| {
            let k = |v: f32| v.clamp(0., self.n() as f32 - 1.) as usize;
            self.eis.get(k(j + y) * self.n() + k(i + x)).copied().unwrap_or(0.)
        };
        (h(0., 0.) * (1. - a) + h(1., 0.) * a) * (1. - b) + (h(0., 1.) * (1. - a) + h(1., 1.) * a) * b
    }
}
impl Welt {
    /// Centimetres of ice at a spot of the lake.
    pub fn eisdicke(&self, p: Ort) -> f32 {
        (self.eis.dick - self.land.eisverzug(p)).max(0.)
    }
    /// Carries now and for so many more seconds.
    pub fn eis_haelt(&self, p: Ort, noch: f32) -> bool {
        let v = self.land.eisverzug(p);
        let gut = |e: wetter::Eis| e.dick - v >= TRAEGT && e.tau < MORSCH;
        gut(self.eis) && (noch <= 0. || gut(self.eis_um(self.zeit + noch as f64)))
    }
    /// Out on the lake with nothing but ice under the feet. Not whoever cuts a corner of the bank on his way
    /// somewhere, as in summer, nor the anglers at their stage.
    pub fn auf_dem_eis(&self, m: &Mensch) -> bool {
        m.drin.is_none()
            && m.hoch <= 0.
            && self.land.y(m.ort) < 0.
            && !self.karte.frei(m.ort)
            // A child running to the bank has yet to step onto the ice.
            && !matches!(m.plan().front(), Some(Tun::Geh(_) | Tun::Renn(_)))
            && (self.eis.dick > 0. || m.plan().iter().any(|t| matches!(t, Tun::Eis(..))))
            && !self.bauten.iter().any(|b| b.art == Fischer && b.drin(m.ort, 2.))
            && !self.bruecken.iter().any(|b| b.hoehe(m.ort).is_some())
    }
    /// The holes at the stages: where, whether open, and whether a pick has been at it.
    /// Thin ice the lines keep open by themselves, later each hole freezes over in the night.
    pub fn eisloecher(&self) -> impl Iterator<Item = (Ort, bool, bool)> + '_ {
        let tag = self.tag() + 1;
        // On his way down to open it.
        let hackt = |m: &Mensch| m.plan().iter().any(|t| matches!(t, Tun::Tu(Haltung::Eishacken, ..)));
        self.bauten.iter().filter(|b| b.art == Fischer && b.fertig()).flat_map(move |b| {
            (0..2).filter_map(move |i| {
                let ort = b.eisloch(i);
                // Whoever stands there holds his line into water, and draws a fish from it, whatever the hour has done to the ice.
                let sitz = b.welt([ANGLER[i], 3.151]);
                if self.eisdicke(ort) >= 0.6 && self.leute.iter().any(|m| abstand(m.ort, sitz) < 0.6 && !hackt(m)) {
                    return Some((ort, true, b.loch[i] > 0));
                }
                // In the thaw the floes go their own way, holes and all.
                let trocken = self.eisdicke(ort) < 0.6 || self.eis.tau > 0.45 || b.loch[i] == 0 && (self.haende(b.id) <= i || self.eis.dick >= TRAEGT + 4.);
                (!trocken).then(|| (ort, b.loch[i] == tag || !self.eis_haelt(ort, 0.), b.loch[i] > 0))
            })
        })
    }
    pub(crate) fn eis_sekunde(&mut self, takt: u64) {
        self.eis = self.eis_um(self.uhr());
        if self.eis.dick <= 0. {
            if self.bahn.take().is_some() {
                self.bauten.iter_mut().for_each(|b| b.loch = [0; 2]);
            }
        } else {
            if self.bahn.is_none() && takt.is_multiple_of(120) {
                self.bahn = self.bahn_suchen();
            }
            let schnee = self.himmel().front(self.uhr() / TAG as f64 * 24.);
            if let Some(b) = &mut self.bahn {
                b.glatt = (b.glatt - 0.0004 - 0.004 * schnee).max(0.);
            }
        }
        for i in 0..self.leute.len() {
            let m = &self.leute[i];
            if m.id == 0 || m.tot().is_some() || m.hand.is_some() || !self.auf_dem_eis(m) {
                continue;
            }
            let geht = matches!(m.plan().front(), Some(Tun::Eis(..))) && m.plan().len() == 1;
            if self.eis_haelt(m.ort, 25.) && !self.alarm() || geht && self.eisdicke(m.ort) > 0. {
                continue;
            }
            let Some(ufer) = self.karte.nah_ort(m.ort) else { continue };
            let weg = self.eisdicke(m.ort) <= 0.;
            if weg && !m.plan().iter().any(|t| matches!(t, Tun::Eis(..))) {
                continue;
            }
            let mut m = std::mem::take(&mut self.leute[i]);
            self.verwerfen(&mut m);
            // The ice is gone at once only if somebody has turned the clock.
            if weg {
                m.ort = ufer;
            } else {
                m.einplanen([Tun::Eis(ufer, Haltung::Gehen)]);
            }
            self.leute[i] = m;
        }
    }
    /// A straight stretch close to the bank and to the houses, away from stages and open water.
    fn bahn_suchen(&mut self) -> Option<Bahn> {
        // The bank only changes with the shape of the ground.
        if self.ufer.1.is_empty() || self.ufer.0 != self.land.gestalt {
            let nah = |o: Ort| (o, abstand(o, crate::hof::PLATZ));
            self.ufer =
                (self.land.gestalt, (0..self.land.felder()).map(|f| nah(self.land.ort(f))).filter(|&(o, weit)| weit <= 95. && (0.15..0.9).contains(&self.land.y(o))).collect());
        }
        let ufer: Vec<(Ort, f32)> = self.ufer.1.iter().copied().filter(|u| self.karte.gut(u.0)).collect();
        // Where there was no room and nothing has changed there is none now.
        let mut wie = self.land.gestalt as u64;
        let mut misch = |x: f32| wie = (wie.rotate_left(23) ^ x.to_bits() as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        ufer.iter().for_each(|(o, _)| o.iter().for_each(|&x| misch(x)));
        for b in &self.bauten {
            [b.ort, b.mass(), [b.dreh, b.decke.breite()]].iter().chain(&b.zug).flatten().for_each(|&x| misch(x));
        }
        if self.keine_bahn == wie {
            return None;
        }
        let gut = self.bahn_am(&ufer);
        self.keine_bahn = if gut.is_none() { wie } else { 0 };
        gut
    }
    fn bahn_am(&self, ufer: &[(Ort, f32)]) -> Option<Bahn> {
        let mut gut: Option<(f32, Bahn)> = None;
        for &(ufer, weit) in ufer {
            if gut.as_ref().is_some_and(|g| weit >= g.0) {
                continue;
            }
            // No house further off than this reaches the slide: 4.5 to the edge of the ice, 10.2 along it, 25 for the house.
            let nahe: Vec<&crate::Bau> = self.bauten.iter().filter(|b| (b.ort[0] - ufer[0]).abs().max((b.ort[1] - ufer[1]).abs()) < 40.).collect();
            for k in 0..16 {
                let (s, c) = (k as f32 * std::f32::consts::TAU / 16.).sin_cos();
                let an = (3..9).map(|r| [ufer[0] + s * r as f32 * 0.5, ufer[1] + c * r as f32 * 0.5]).find(|p| self.land.y(*p) < -0.3);
                let Some(an) = an else { continue };
                for j in 0..16 {
                    let (s, c) = (j as f32 * std::f32::consts::TAU / 16.).sin_cos();
                    let passt = |l: f32, q: f32| {
                        let p = [an[0] + s * l + c * q, an[1] + c * l - s * q];
                        self.land.y(p) < -0.15 && self.land.eisverzug(p) < 6.5 && !nahe.iter().any(|b| b.drin(p, 4.))
                    };
                    if !(0..=10).all(|l| [-1.5, 0., 1.5].iter().all(|&q| passt(l as f32, q))) {
                        continue;
                    }
                    let hin = |q: f32| self.land.eisverzug([an[0] + s * 5. + c * q, an[1] + c * 5. - s * q]);
                    let q = if hin(2.5) < hin(-2.5) { 1. } else { -1. };
                    gut = Some((weit, Bahn { ufer, an, aus: [an[0] + s * LANG, an[1] + c * LANG], seite: [c * q, -s * q], glatt: 0. }));
                    break;
                }
                if gut.as_ref().is_some_and(|g| g.0 == weit) {
                    break;
                }
            }
        }
        gut.map(|g| g.1)
    }
    /// Somebody else runs, slides or sits on it.
    fn bahn_besetzt(&self, wer: u32) -> bool {
        let Some(b) = &self.bahn else { return true };
        self.leute.iter().any(|x| {
            x.id != wer
                && x.id != 0
                && (matches!(x.plan().front(), Some(Tun::Eis(_, Haltung::Rennen | Haltung::Schlittern))) && x.haltung != Haltung::Stehen
                    || b.drauf(x.ort) && self.land.y(x.ort) < 0.)
        })
    }
    /// Is there still time for a few rounds before the ice, the light or the robbers say no?
    fn bahn_frei(&self) -> bool {
        let Some(b) = &self.bahn else { return false };
        let h = self.stunde();
        let (auf, ab) = self.sonne();
        h > auf + 0.6 && h < ab - 2.8 && !self.alarm() && [b.an, b.aus, b.punkt(LANG, 1.5)].iter().all(|&p| self.eis_haelt(p, 200.))
    }
    fn auf_der_bahn(&self) -> usize {
        self.leute.iter().filter(|x| x.plan().iter().any(|t| matches!(t, Tun::Eis(_, Haltung::Schlittern)))).count()
    }
    /// Over to the lake, run up, slide, fall or not, walk back beside the slide, and again.
    pub(crate) fn schlittern(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        if m.rolle != Rolle::Dorf || m.krank() || !self.bahn_frei() || self.auf_der_bahn() >= if self.rutschtag() { 9 } else { 5 } {
            return false;
        }
        let b = self.bahn.clone().unwrap();
        let tu = |h, t| Tun::Tu(h, t, Wirkung::Nichts);
        let gross = m.wer != Wer::Kind;
        p.push_back(if gross || self.zufall.zahl() < 0.4 { Tun::Geh(b.ufer) } else { Tun::Renn(b.ufer) });
        // Everybody waits in a place of their own.
        let platz = |k: u32| b.punkt(-0.5 - 0.6 * (k / 2) as f32, 0.55 + 0.6 * (k % 2) as f32);
        // Whoever stands there already before the last run has no way there in the plan any more.
        let vergeben = |o: Ort| {
            self.leute
                .iter()
                .any(|x| x.id != m.id && (x.drin.is_none() && abstand(x.ort, o) < 0.3 || x.plan().iter().any(|t| matches!(t, Tun::Eis(z, Haltung::Gehen) if abstand(*z, o) < 0.1))))
        };
        // On a day when all go sliding there are nine.
        let k = (0..6).map(|i| (m.id + i) % 6).chain(6..10).find(|&k| !vergeben(platz(k))).unwrap_or(0);
        let warten = platz(k);
        for _ in 0..if gross { 1 } else { 2 + self.zufall.unter(3) } {
            p.push_back(Tun::Eis(warten, Haltung::Gehen));
            p.push_back(Tun::Schau(b.aus));
            p.push_back(if gross || k < 2 { tu(Haltung::Stehen, 1.2) } else { tu(Haltung::Spielen, 1.6) });
            // The run waits until the slide is free.
            p.push_back(Tun::Eis(b.an, Haltung::Rennen));
            p.push_back(Tun::Eis(b.punkt(ANLAUF, 0.), Haltung::Rennen));
            let weit = self.zufall.zwischen(ANLAUF + 3.4, LANG);
            p.push_back(Tun::Eis(b.punkt(weit, 0.), Haltung::Schlittern));
            let z = self.zufall.zahl();
            if z < if gross { 0.6 } else { 0.24 } {
                p.push_back(tu(Haltung::Hinfallen, if gross { 2.2 } else { 3.1 }));
                p.push_back(tu(Haltung::Aufrappeln, 1.7));
            }
            p.push_back(Tun::Eis(b.punkt(weit - 0.6, 1.5), Haltung::Gehen));
            if z > 0.7 {
                p.push_back(tu(Haltung::Jubeln, 2.4));
            }
        }
        p.push_back(Tun::Eis(b.punkt(0., 1.2), Haltung::Gehen));
        p.push_back(Tun::Eis(b.ufer, Haltung::Gehen));
        true
    }
    /// Grown-ups stand on the bank, marvel, scold, laugh. One of them has to try it himself.
    pub(crate) fn am_eis(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        let rutscht = self.rutschtag();
        if self.auf_der_bahn() == 0 && !rutscht || !self.bahn_frei() || self.zufall.zahl() > if rutscht { 0.8 } else { 0.4 } {
            return false;
        }
        let b = self.bahn.clone().unwrap();
        let mitte = b.punkt(5., 0.);
        if self
            .leute
            .iter()
            .filter(|x| x.wer != Wer::Kind && (abstand(x.ort, mitte) < 11. || x.plan().iter().any(|t| matches!(t, Tun::Geh(z) if abstand(*z, mitte) < 11.))))
            .count()
            >= 4
        {
            return false;
        }
        if self.zufall.zahl() < if rutscht { 0.6 } else { 0.22 } {
            return self.schlittern(m, p);
        }
        let l = self.zufall.zwischen(0., LANG);
        let Some(ort) = (4..22).map(|k| b.punkt(l, k as f32 * 0.5)).find(|&o| self.land.y(o) > 0.2 && self.karte.gut(o)) else { return false };
        let tu = |h, t| Tun::Tu(h, t, Wirkung::Nichts);
        p.push_back(Tun::Geh(ort));
        p.push_back(Tun::Schau(mitte));
        match self.zufall.unter(4) {
            0 => p.extend([tu(Haltung::Stehen, 5.), tu(Haltung::Rufen, 5.28), tu(Haltung::Stehen, 4.), tu(Haltung::Rufen, 2.64), tu(Haltung::Stehen, 6.)]),
            1 => p.extend([tu(Haltung::Stehen, 6.), tu(Haltung::Zeigen, 3.26), tu(Haltung::Lachen, 1.84), tu(Haltung::Stehen, 7.)]),
            2 => p.extend([tu(Haltung::Staunen, 2.5), tu(Haltung::Stehen, 8.), tu(Haltung::Lachen, 1.84), tu(Haltung::Stehen, 6.)]),
            _ => p.extend([tu(Haltung::Stehen, 7.), tu(Haltung::Winken, 3.), tu(Haltung::Stehen, 8.)]),
        }
        true
    }
    /// A step of whoever is out there. True when the spot is reached.
    pub(crate) fn eisschritt(&mut self, m: &mut Mensch, z: Ort, h: Haltung, dt: f32) -> bool {
        // One after the other: whoever has not begun to run waits.
        if h == Haltung::Rennen && m.haltung != Haltung::Rennen && self.bahn_besetzt(m.id) {
            Self::haltung(m, Haltung::Stehen);
            if m.seit > 25. {
                m.plan_abbrechen();
                m.pfad_verwerfen();
                if let Some(b) = &self.bahn {
                    m.einplanen([Tun::Eis(b.ufer, Haltung::Gehen)]);
                }
            }
            return false;
        }
        Self::haltung(m, h);
        let d = abstand(m.ort, z);
        let ziel = (z[0] - m.ort[0]).atan2(z[1] - m.ort[1]);
        let v = match h {
            Haltung::Schlittern => (2. * 0.62 * d).sqrt().min(2.9) + 0.12,
            Haltung::Rennen => 2.6,
            // Down the steps of a stage one feels for each tread.
            _ if self.bauten.iter().any(|b| b.auf_der_stiege(m.ort)) => 0.5,
            // Small steps out here.
            _ => 0.95,
        };
        if d > 0.15
            && !crate::leute::drehen(&mut m.blick, ziel, dt * 6.)
            && h != Haltung::Schlittern
            && (crate::rest(ziel - m.blick + std::f32::consts::PI, std::f32::consts::TAU) - std::f32::consts::PI).abs() > 1.
        {
            Self::haltung(m, Haltung::Stehen);
            return false;
        }
        m.tempo = v;
        if h == Haltung::Schlittern
            && let Some(b) = &mut self.bahn
        {
            b.glatt = (b.glatt + 0.02 * SCHRITT).min(1.);
        }
        if d <= v * dt {
            m.ort = z;
            return true;
        }
        let k = v * dt / d;
        m.ort = [m.ort[0] + (z[0] - m.ort[0]) * k, m.ort[1] + (z[1] - m.ort[1]) * k];
        false
    }
}
impl crate::Bau {
    /// Where the float of the one or the other angler lies.
    pub fn eisloch(&self, i: usize) -> Ort {
        self.welt([ANGLER[i], 5.3])
    }
    fn auf_der_stiege(&self, p: Ort) -> bool {
        let [x, oben, unten] = crate::werk::STIEGE;
        self.art == Fischer && abstand(p, self.welt([x, (oben + unten) / 2.])) < (unten - oben) / 2.
    }
}
/// The two seats at the end of a stage.
/// An arm's length and a rod apart: at 0.9 m the one pulled his catch through the other.
pub(crate) const ANGLER: [f32; 2] = [-0.55, 0.75];

#[test]
fn dauerlauf_erst_am_ufer_beginnt_der_eisweg() {
    let w = Welt::neu(2);
    let ort = (-120..120)
        .flat_map(|x| (-120..120).map(move |y| [x as f32, y as f32]))
        .find(|&p| w.land.y(p) < -0.5 && !w.karte.frei(p) && !w.bauten.iter().any(|b| b.drin(p, 2.)))
        .unwrap();
    let mut m = Mensch::am(0, ort);
    m.neuer_plan([Tun::Renn([0., 0.]), Tun::Eis(ort, Haltung::Gehen)].into());
    assert!(!w.auf_dem_eis(&m));
    m.schritt_erledigt();
    assert!(w.auf_dem_eis(&m));
}
