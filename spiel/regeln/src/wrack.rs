//! What a band leaves before the wall: the ram and the ladders. It lies there until somebody takes it apart for timber.
use crate::leute::{Haltung, Mensch, Tun, Wirkung};
use crate::{Ort, Ware, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Clone, Serialize, Deserialize)]
pub struct Wrack {
    /// The same number as the band, so that the picture knows it again.
    pub id: u32,
    /// The ram, otherwise a ladder.
    pub ramme: bool,
    pub ort: Ort,
    pub dreh: f32,
    /// The piece of wall on which the ladder still leans.
    pub mauer: Option<u32>,
}
/// Where a band has sat: cold ashes, two logs, perhaps tents.
#[derive(Clone, Serialize, Deserialize)]
pub struct Rest {
    pub id: u32,
    pub ort: Ort,
    pub zelte: u8,
}
/// Half the length of the trunk.
const HALB: f32 = 2.3;

impl Welt {
    /// Where ram and ladder of a band are right now: in their hands, or where they were let go.
    pub(crate) fn geraet_merken(&mut self) {
        if self.banden.iter().all(|b| b.tor.is_none() || b.flieht) {
            return;
        }
        let rammt = self.leute.iter().filter(|m| m.haltung == Haltung::Ramme).count() > 1;
        let traeger = self.lasttraeger().map(|t| {
            let m = self.wer(t?)?;
            (m.gegner.is_none() && matches!(m.haltung, Haltung::Gehen | Haltung::Rennen | Haltung::Stehen)).then_some((m.ort, m.blick))
        });
        if let Some(l) = traeger[2]
            && let Some(b) = self.banden.iter_mut().find(|b| b.zweite && b.stuermt())
        {
            b.geraet[1] = Some(l);
        }
        // Only one band at a time brings a ram, as in `lasttraeger`.
        let Some(k) = self.banden.iter().position(|b| b.lager.is_none() && !b.dieb && !b.flieht && !b.zweite && b.tor.is_some_and(|t| self.bau(t).is_some())) else { return };
        let tor = self.bau(self.banden[k].tor.unwrap()).unwrap();
        let s = self.aussen(tor);
        let dreh = tor.dreh + if s > 0. { std::f32::consts::PI } else { 0. };
        let am_tor = |z: f32| (tor.welt([0., s * z]), dreh);
        let ruht = (self.zeit * 10.).round() as u64 % 5 == 0;
        let ramme = if rammt {
            am_tor(2.75)
        } else if let Some(t) = traeger[0] {
            t
        } else {
            let (o, w) = self.banden[k].geraet[0].unwrap_or(am_tor(2.9));
            (if ruht { self.liegeplatz(o, w) } else { o }, w)
        };
        let b = &mut self.banden[k];
        b.geraet[0] = Some(ramme);
        if traeger[1].is_some() {
            b.geraet[1] = traeger[1];
        }
    }
    /// Beside trunks and the fallen, never on them.
    fn liegeplatz(&self, o: Ort, w: f32) -> Ort {
        let (s, c) = w.sin_cos();
        let mut dinge: Vec<(Ort, f32)> = self.land.baeume.iter().filter(|b| b.gefaellt.is_none() && abstand(b.ort, o) < 9.).map(|b| (b.ort, 0.6)).collect();
        for m in self.leute.iter().filter(|m| m.tot.is_some() && abstand(m.ort, o) < 9.) {
            dinge.extend((0..8).map(|k| k as f32 * 0.25).map(|r| ([m.ort[0] - r * m.blick.sin(), m.ort[1] - r * m.blick.cos()], 0.62)));
        }
        let frei = |x: f32| {
            dinge.iter().all(|&(p, r)| {
                let d = [p[0] - o[0], p[1] - o[1]];
                (d[0] * s + d[1] * c).abs() > HALB + r || (d[0] * c - d[1] * s - x).abs() > r
            })
        };
        let x = (0..19).map(|k| ((k + 1) / 2) as f32 * if k % 2 == 0 { -0.35 } else { 0.35 }).find(|&x| frei(x)).unwrap_or(0.);
        [o[0] + x * c, o[1] - x * s]
    }
    /// The band runs or is no more: what they brought stays.
    pub(crate) fn hinterlassen(&mut self, bande: u32) {
        let Some(k) = self.banden.iter().position(|b| b.id == bande) else { return };
        let [ramme, leiter] = std::mem::take(&mut self.banden[k].geraet);
        // The last of them may have fallen across it.
        let ramme = ramme.map(|(o, w)| (self.liegeplatz(o, w), w));
        let lehnt = self.banden[k].leiter.take().and_then(|l| self.bau(l)).filter(|w| w.wehr.is_some());
        let leiter = match lehnt {
            Some(w) => Some((w.welt([0., self.aussen(w) * 2.05]), w.dreh, Some(w.id))),
            None => leiter.map(|(o, w)| (o, w, None)),
        };
        self.wracks.extend(ramme.map(|(ort, dreh)| Wrack { id: bande, ramme: true, ort, dreh, mauer: None }));
        self.wracks.extend(leiter.map(|(ort, dreh, mauer)| Wrack { id: bande, ramme: false, ort, dreh, mauer }));
    }
    /// The fire goes out, the logs stay.
    pub(crate) fn feuer_aus_im_wald(&mut self, b: &crate::kampf::Bande) {
        if b.dieb || b.lager.is_none() && !b.rast && !self.rastbar(b.start) {
            return;
        }
        let zelte = if b.lager.is_some() { (1 + b.koepfe as u8 / 2).min(3) } else { 0 };
        self.reste.push(Rest { id: b.id, ort: b.start, zelte });
    }
    /// Neither in the fire nor on a log nor in the tent of a camp.
    pub(crate) fn lagerfrei(&self, o: Ort) -> bool {
        let ruhend = self.banden.iter().filter(|b| b.ruht()).map(|b| (b.start, if b.lager.is_some() { 1 + b.koepfe as usize / 2 } else { 0 }));
        let mut nah = ruhend.chain(self.reste.iter().map(|r| (r.ort, r.zelte as usize))).filter(|x| abstand(x.0, o) < 8.).peekable();
        nah.peek().is_none()
            || nah.all(|(f, zelte)| {
                use crate::kampf::{STAMMKREIS, ZELTE, ZELTKREIS};
                let d = [o[0] - f[0], o[1] - f[1]];
                let stamm = |w: f32| {
                    let (s, c) = w.sin_cos();
                    (d[0] * s + d[1] * c - STAMMKREIS).abs() < 0.55 && (d[0] * c - d[1] * s).abs() < 1.5
                };
                let zelt = |w: f32| abstand(o, [f[0] + ZELTKREIS * w.sin(), f[1] + ZELTKREIS * w.cos()]) < 1.9;
                abstand(o, f) > 1.2 && !self.lagerstaemme(f).into_iter().any(stamm) && !ZELTE.into_iter().take(zelte).any(zelt)
            })
    }
    /// By day, when all is quiet, one pair of hands turns it into timber.
    pub(crate) fn wrack_plan(&self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        if self.wracks.is_empty() && self.reste.is_empty() || self.alarm() || !(6. ..18.5).contains(&self.stunde()) {
            return false;
        }
        for x in &self.wracks {
            let was = Wirkung::Zerlegen(x.id, x.ramme);
            if self.leute.iter().any(|n| n.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, w) if *w == was))) {
                continue;
            }
            // Beside the trunk, or before the foot of the ladder.
            let (s, c) = x.dreh.sin_cos();
            let quer = [0.75, -0.75, 1.3, -1.3].into_iter().flat_map(|q| [0., 0.8, -0.8].map(|l| [x.ort[0] + q * c + l * s, x.ort[1] - q * s + l * c]));
            let Some(o) = quer.into_iter().find(|&o| self.karte.frei(o) && self.frei_fuer(m.id, o)) else { continue };
            let (h, d) = if x.mauer.is_some() { (Haltung::Haemmern, 8.) } else { (Haltung::Pflastern, if x.ramme { 18. } else { 8. }) };
            let l = abstand(o, x.ort).max(0.1);
            let hin = if x.mauer.is_some() { x.ort } else { [o[0] + (x.ort[0] - o[0]) / l * 3., o[1] + (x.ort[1] - o[1]) / l * 3.] };
            p.extend([Tun::Geh(o), Tun::Schau(hin), Tun::Tu(h, d, was)]);
            return true;
        }
        for x in &self.reste {
            let was = Wirkung::Aufraeumen(x.id);
            // Not with others of that trade about, and not before the last one has been carried home.
            if self.feinde().any(|f| abstand(f.ort, x.ort) < 60.) || self.leute.iter().any(|n| n.tot.is_some() && abstand(n.ort, x.ort) < 30. || n.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, w) if *w == was))) {
                continue;
            }
            let w = self.lagerstaemme(x.ort)[0];
            let Some(o) = [3., 3.4].map(|r| [x.ort[0] + r * w.sin(), x.ort[1] + r * w.cos()]).into_iter().find(|&o| self.karte.frei(o) && self.frei_fuer(m.id, o)) else { continue };
            p.extend([Tun::Geh(o), Tun::Schau(x.ort), Tun::Tu(Haltung::Pflastern, 14. + 8. * x.zelte as f32, was)]);
            return true;
        }
        false
    }
    /// Firewood out of the logs, boards out of the tent poles.
    pub(crate) fn abgebaut(&mut self, id: u32) -> bool {
        let Some(k) = self.reste.iter().position(|x| x.id == id) else { return false };
        let x = self.reste.remove(k);
        for (w, n, d) in [(Ware::Brennholz, 2, 1.), (Ware::Bretter, x.zelte as u16, -1.)] {
            if n > 0 {
                self.buch.rein[w as usize] += n as i64;
                self.lege_hin([x.ort[0] + d, x.ort[1]], w, n);
            }
        }
        true
    }
    pub(crate) fn zerlegt(&mut self, id: u32, ramme: bool) -> bool {
        let Some(k) = self.wracks.iter().position(|x| x.id == id && x.ramme == ramme) else { return false };
        let x = self.wracks.remove(k);
        let (w, n) = if ramme { (Ware::Stamm, 2) } else { (Ware::Brennholz, 1) };
        self.buch.rein[w as usize] += n as i64;
        self.lege_hin(x.ort, w, n);
        // The timber lies the way the trunk lay.
        self.dinge.last_mut().unwrap().dreh = x.dreh;
        true
    }
}
