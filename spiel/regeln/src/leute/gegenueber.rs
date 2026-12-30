//! Nobody talks, laughs or lifts his mug to the air: who speaks turns to somebody, who stands idle turns to listen, and two mugs go up together.
use super::{Haltung, Mensch, Rolle, Tun, Wirkung};
use crate::{Ort, Welt, abstand};

/// Whom one can talk to without raising the voice.
const HOERWEITE: f32 = 2.8;
/// Before a crowd one speaks louder.
const PUBLIKUM: f32 = 6.;
/// Longer than this nobody waits with a full mug.
const GLEICH: f32 = 0.5;
/// What one says to what the other said.
const ANTWORT: f32 = 3.5;
/// So often one looks round for somebody to talk to.
const WARTET: f32 = 1.5;
/// How long a laugh is.
const LACHER: f32 = 1.84;

/// How much of o lies before m, from -1 to 1.
fn vor(m: &Mensch, o: Ort) -> f32 {
    ((o[0] - m.ort[0]) * m.blick.sin() + (o[1] - m.ort[1]) * m.blick.cos()) / abstand(m.ort, o).max(0.01)
}
/// Stands about, and for how much longer.
fn muessig(m: &Mensch) -> Option<f32> {
    match m.plan.front() {
        Some(Tun::Tu(h @ (Haltung::Stehen | Haltung::Staunen), d, Wirkung::Nichts)) if *h == m.haltung && m.rolle != Rolle::Fremder && m.hand.is_none() && !m.gefasst => {
            Some(d - m.seit)
        }
        _ => None,
    }
}
/// Puts something before the rest of the plan. What has been done of the posture is done.
fn davor(m: &mut Mensch, tun: impl DoubleEndedIterator<Item = Tun>) {
    if let Some(Tun::Tu(_, d, _)) = m.plan.front_mut() {
        *d = (*d - m.seit).max(0.1);
    }
    tun.rev().for_each(|t| m.plan.push_front(t));
    m.seit = 0.;
}
impl Welt {
    /// Before a word, a laugh or a toast, and every second while one talks. True: something else comes first now.
    pub(super) fn gegenueber_sucht(&mut self, m: &mut Mensch, h: Haltung, dauer: f32, dt: f32) -> bool {
        let anfang = m.haltung != h || m.seit < dt * 1.5;
        let jede_sekunde = h == Haltung::Reden && m.seit as u32 != (m.seit - dt).max(0.) as u32;
        if !(anfang || jede_sekunde) || m.drin.is_some() || m.hand.is_some() || m.gefasst {
            return false;
        }
        match h {
            Haltung::Anstossen if anfang => self.stoesst_an(m),
            Haltung::Reden | Haltung::Lachen if !self.erzaehlt(m) => self.redet_mit(m, h, dauer, anfang),
            _ => false,
        }
    }
    fn redet_mit(&mut self, m: &mut Mensch, h: Haltung, dauer: f32, anfang: bool) -> bool {
        // Behind a stall one does not turn one's back on it.
        let vorn = if matches!(m.rolle, Rolle::Haendler(_)) { 0.2 } else { -1. };
        let wert = |x: &Mensch| {
            let (d, v) = (abstand(x.ort, m.ort), vor(m, x.ort));
            let da = x.id != 0
                && x.id != m.id
                && x.drin.is_none()
                && x.tot().is_none()
                && x.gegner.is_none()
                && !x.schlaf
                && x.tempo <= 0.
                && (x.hoch - m.hoch).abs() < 0.3
                && !matches!(x.haltung, Haltung::Liegen | Haltung::Nickerchen | Haltung::Steigen | Haltung::Absteigen | Haltung::Decken);
            (da && (d < HOERWEITE && v >= vorn || d < PUBLIKUM && v > 0.5 && self.karte.sieht(m.ort, x.ort)))
                .then(|| d - 1.2 * v - if muessig(x).is_some() || x.haltung == Haltung::Reden { 0.6 } else { 0. })
        };
        // Who steps aside for a cart is still there.
        if !anfang && self.leute.iter().any(|x| x.id != 0 && x.id != m.id && x.drin.is_none() && x.tot().is_none() && abstand(x.ort, m.ort) < HOERWEITE) {
            return false;
        }
        let wer = (0..self.leute.len()).filter_map(|i| wert(&self.leute[i]).map(|w| (w, i))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1);
        let Some(i) = wer else {
            // Nobody there, or gone: he stands and thinks his part, and begins once somebody comes.
            m.tagwerk.pause = true;
            let rest = dauer - if anfang { 0. } else { m.seit } - WARTET;
            m.plan[0] = Tun::Tu(h, rest, Wirkung::Nichts);
            if rest < 1. {
                m.plan.pop_front();
            }
            m.plan.push_front(Tun::Tu(Haltung::Stehen, WARTET, Wirkung::Nichts));
            m.seit = 0.;
            return true;
        };
        if !anfang {
            return false;
        }
        let o = self.leute[i].ort;
        if vor(m, o) < 0.8 && abstand(m.ort, o) < HOERWEITE {
            m.plan.push_front(Tun::Schau(o));
            m.seit = 0.;
            return true;
        }
        let frei = |w: &Welt, x: &Mensch, laenger: f32| muessig(x).is_some_and(|r| r > laenger) && !w.erzaehlt(x) && !w.ist_wache(x) && abstand(x.ort, m.ort) < HOERWEITE;
        let x = &self.leute[i];
        if h == Haltung::Reden
            && let Some(r) = muessig(x).filter(|r| *r > ANTWORT + 1.5 && frei(self, x, 0.))
        {
            // He hears it out and has something to say to that, in the time he would have stood about anyway.
            let hoert = dauer.min(r - ANTWORT) * 0.9;
            davor(&mut self.leute[i], [Tun::Schau(m.ort), Tun::Tu(Haltung::Stehen, hoert, Wirkung::Nichts), Tun::Tu(Haltung::Reden, ANTWORT, Wirkung::Nichts)].into_iter());
            if let Some(Tun::Tu(_, d, _)) = self.leute[i].plan.get_mut(3) {
                *d = (r - hoert - ANTWORT).max(0.5);
            }
        } else if frei(self, x, 1.) && vor(x, m.ort) < 0.7 {
            davor(&mut self.leute[i], [Tun::Schau(m.ort)].into_iter());
        } else if h == Haltung::Lachen {
            // One laughs, and the others cannot help it.
            for i in 0..self.leute.len() {
                let x = &self.leute[i];
                if x.id != 0 && x.id != m.id && x.drin.is_none() && frei(self, x, LACHER + 0.5) && vor(x, m.ort) > 0.4 {
                    let spaeter = 0.2 + (x.id % 4) as f32 * 0.15;
                    davor(&mut self.leute[i], [Tun::Tu(Haltung::Stehen, spaeter, Wirkung::Nichts), Tun::Tu(Haltung::Lachen, LACHER, Wirkung::Nichts)].into_iter());
                }
            }
        }
        false
    }
    /// Both mugs in the same moment. Whoever has nobody to drink to just drinks.
    fn stoesst_an(&mut self, m: &mut Mensch) -> bool {
        // Whether he has a toast before him, and how long it takes until then.
        let bis = |x: &Mensch| {
            let k = x.plan.iter().take(4).position(|t| matches!(t, Tun::Tu(Haltung::Anstossen, _, Wirkung::Nichts)))?;
            let zeit = x.plan.iter().take(k).map(|t| if let Tun::Tu(_, d, _) = t { *d } else { 1. }).sum::<f32>();
            Some((k, (zeit - x.seit).max(0.)))
        };
        let da = |x: &&Mensch| x.id != 0 && x.id != m.id && x.drin.is_none() && x.tot().is_none() && x.gegner.is_none() && (0.5..2.2).contains(&abstand(x.ort, m.ort));
        if self.leute.iter().filter(da).any(|x| x.haltung == Haltung::Anstossen && x.seit < 0.35) {
            return false;
        }
        let naechster =
            self.leute.iter().filter(da).filter(|x| x.haltung != Haltung::Anstossen).filter_map(|x| bis(x).map(|(k, t)| (t, k, x.id))).min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((zeit, k, id)) = naechster else {
            // Who has a mug in hand just now is drawn in.
            let dabei = |x: &&mut Mensch| {
                da(&&**x) && x.rolle != Rolle::Fremder && !x.auf_bank() && x.plan.iter().any(|t| matches!(t, Tun::Tu(Haltung::Trinken, ..))) && {
                    matches!(x.plan.front(), Some(Tun::Tu(Haltung::Trinken | Haltung::Reden | Haltung::Stehen, d, Wirkung::Nichts)) if d - x.seit > 0.5)
                }
            };
            if let Some(x) = self.leute.iter_mut().filter(dabei).min_by(|a, b| abstand(a.ort, m.ort).total_cmp(&abstand(b.ort, m.ort))) {
                davor(x, [Tun::Schau(m.ort), Tun::Tu(Haltung::Anstossen, 2.65, Wirkung::Nichts)].into_iter());
                m.plan.push_front(Tun::Tu(Haltung::Stehen, 0.3, Wirkung::Nichts));
                m.seit = 0.;
                return true;
            }
            m.plan[0] = Tun::Tu(Haltung::Trinken, 3.21, Wirkung::Nichts);
            m.seit = 0.;
            return true;
        };
        let Some(x) = self.leute.iter_mut().find(|x| x.id == id) else { return false };
        if vor(m, x.ort) < 0.9 {
            m.plan.push_front(Tun::Schau(x.ort));
            m.seit = 0.;
            return true;
        }
        if zeit > GLEICH || vor(x, m.ort) < 0.9 {
            if zeit <= GLEICH {
                x.plan.drain(..k);
                x.plan.push_front(Tun::Schau(m.ort));
                x.seit = 0.;
            }
            m.plan.push_front(Tun::Tu(Haltung::Stehen, 0.3, Wirkung::Nichts));
            m.seit = 0.;
            return true;
        }
        x.plan.drain(..k);
        (x.haltung, x.seit) = (Haltung::Anstossen, 0.);
        false
    }
}
