//! Local coordinates in the same frame as the carpenter's models.
use crate::leute::{Korb, Tun, Wirkung};
use crate::land::LANG;
use crate::welt::Stelle;
use crate::{Art, Art::*, Bau, Haltung, Mensch, Ort, Ware, Ware::*, Welt, abstand};
use std::collections::VecDeque;

impl Art {
    /// Feet and point of contact, in metres.
    pub fn werkplatz(self) -> Option<(Ort, Ort)> {
        Some(match self {
            Holzfaeller => ([0.3, 0.6], [0.3, -0.455]),
            Saege => ([0., 0.2], [0., -0.48]),
            Schmiede => ([0., 1.2], [0., 0.2]),
            Backstube => ([-1.11, 3.04], [-1.11, 2.33]),
            Salzerei => ([-0.785, 0.3], [-1.32, 0.3]),
            Braukeller => ([0., 1.5], [0., 0.75]),
            Weide => ([0., 0.68], [0., 0.]),
            Steinbruch => ([-2.292, 0.02], [-2.292, -0.913]),
            _ => return None,
        })
    }
}
/// Top of the trestle in the saw pit's yard.
pub const BOCKHOCH: f32 = 0.79;
/// Behind the two anglers, and where the empty baskets are stacked.
pub const FANGKORB: Ort = [0.169, 2.76];
pub const LEERGUT: Ort = [-0.93, 2.2];
/// So far before the feet the hands set down a basket.
const VOR: f32 = 0.48;
/// Fish that fill a basket.
pub const KORBVOLL: u8 = 3;

impl Bau {
    pub fn werk(&self) -> Option<(Ort, Ort)> {
        self.art.werkplatz().map(|(o, z)| (self.welt(o), self.welt(z)))
    }
    /// In front of the oven's mouth, a peel's length away.
    pub fn backofen(&self) -> Option<(Ort, Ort)> {
        (self.art == Backstube).then(|| (self.welt([0.26, 3.2]), self.welt([0.26, 1.4])))
    }
    /// Where to put down the goods and where to collect them again.
    pub fn ausgabe(&self, w: Ware) -> Option<(Ort, Ort)> {
        let (q, z) = match (self.art, w) {
            (Fischer, Fisch) => ([0.78, 1.62], [0.78, 2.32]),
            (Weide, Wolle) => ([-3.74, -1.06], [-3.74, -1.778]),
            (Acker, Korn) => ([0., 6.35], [0., 7.07]),
            (Saege, Bretter) => ([1.28, -0.996], [0.58, -0.996]),
            (Holzfaeller, Brennholz) => ([-0.86, -0.51], [-0.86, -1.23]),
            (Schmiede, Werkzeug | Waffen) => ([-1.34, 2.68], [-1.34, 1.942]),
            (Backstube, Brot) => ([-0.35, 3.04], [-0.35, 2.33]),
            (Muehle, Mehl) => ([1.565, 3.71], [1.565, 2.981]),
            (Salzerei, Salzfisch) => ([1., -0.9], [1., -1.648]),
            (Braukeller, Bier) => ([1.2, 1.39], [1.256, 0.693]),
            (Steinbruch, Stein) => ([-3.02, -0.913], [-2.292, -0.913]),
            (Stollen, Eisen) => ([0.92, 1.946], [0., 1.946]),
            (Stollen, Kohle) => ([-2.32, 2.85], [-2.32, 2.122]),
            _ => return None,
        };
        Some((self.welt(q), self.welt(z)))
    }
}
impl Welt {
    pub(crate) fn ertrag(&mut self, m: &mut Mensch, id: u32, w: Ware, n: u16) {
        let b = self.bau(id).unwrap();
        let (o, z) = b.ausgabe(w).unwrap_or((b.tuer(), b.ort));
        let hand = w.last().min(n);
        let z_bock = b.werk().map_or(b.ort, |w| w.1);
        let b = b.clone();
        self.mache(w, n);
        m.traegt = Some((w, hand));
        let mut p = VecDeque::new();
        let ablegen = |n, p: &mut VecDeque<Tun>| {
            p.push_back(Tun::Geh(o));
            p.push_back(Tun::Schau(z));
            p.push_back(Tun::Tu(Haltung::Ablegen, 1.4, Wirkung::Gib(Stelle::Bau(id), w, n)));
        };
        if b.art == Saege {
            // The boards lie on the trestle where the trunk was: turn along them and take them on the shoulder.
            let quer = b.dreh + std::f32::consts::FRAC_PI_2;
            self.lege_hin(z_bock, w, n);
            let d = self.dinge.last_mut().unwrap();
            (d.dreh, d.hoch) = (quer, BOCKHOCH);
            let id = d.id;
            m.traegt = None;
            for k in [hand, n - hand] {
                if k > 0 {
                    self.hole(&mut p, Stelle::Ding(id), z_bock, w, k);
                    ablegen(k, &mut p);
                }
            }
            self.reserviere(m, &mut p);
            self.merke(&p, 1);
            m.plan.extend(p);
            return;
        }
        ablegen(hand, &mut p);
        if n > hand {
            // The rest waits at the workplace for the second trip.
            self.lege_hin(m.ort, w, n - hand);
            let d = self.dinge.last().unwrap();
            self.hole(&mut p, Stelle::Ding(d.id), d.ort, w, n - hand);
            ablegen(n - hand, &mut p);
        }
        self.reserviere(m, &mut p);
        self.merke(&p, 1);
        m.plan.extend(p);
    }

    /// Turns round and puts the fish into the basket. Nobody carries an empty basket for a single one.
    pub(crate) fn in_den_korb(&mut self, m: &mut Mensch, id: u32) {
        let z = self.bau(id).unwrap().welt(FANGKORB);
        m.plan.extend([Tun::Schau(z), Tun::Tu(Haltung::Ablegen, 1.2, Wirkung::Korb(id, Korb::Fisch))]);
    }
    pub(crate) fn korb(&mut self, m: &mut Mensch, id: u32, was: Korb) {
        let Some(b) = self.bau_mut(id) else { return };
        match was {
            Korb::Holen => {}
            Korb::Leer => b.korb = b.korb.max(1),
            Korb::Fisch => {
                b.korb = b.korb.max(1) + 1;
                if b.korb <= KORBVOLL {
                    return;
                }
                b.korb = 0;
                let z = b.welt(FANGKORB);
                self.mache(Fisch, 1);
                self.lege_hin(z, Fisch, 1);
                let d = self.dinge.last_mut().unwrap();
                // Its open side towards the one who fills it.
                d.dreh = (m.ort[0] - z[0]).atan2(m.ort[1] - z[1]);
                let ding = d.id;
                let mut p = VecDeque::new();
                self.hole(&mut p, Stelle::Ding(ding), z, Fisch, 1);
                let (o, hin) = self.bau(id).unwrap().ausgabe(Fisch).unwrap();
                p.extend([Tun::Geh(o), Tun::Schau(hin), Tun::Tu(Haltung::Ablegen, 1.4, Wirkung::Gib(Stelle::Bau(id), Fisch, 1))]);
                self.reserviere(m, &mut p);
                self.merke(&p, 1);
                m.plan.extend(p);
            }
        }
    }
    /// An empty basket from the stack, if none stands ready.
    pub(crate) fn leerer_korb(&self, b: &Bau, p: &mut VecDeque<Tun>) {
        let geholt = self.leute.iter().any(|x| x.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Korb(i, Korb::Leer)) if *i == b.id)));
        if b.korb > 0 || geholt {
            return;
        }
        let [x, z] = LEERGUT;
        p.extend([Tun::Geh(b.welt([x + VOR, z])), Tun::Schau(b.welt(LEERGUT)), Tun::Tu(Haltung::Heben, 1.2, Wirkung::Korb(b.id, Korb::Holen))]);
        let [x, z] = FANGKORB;
        p.extend([Tun::Geh(b.welt([x, z - VOR])), Tun::Schau(b.welt(FANGKORB)), Tun::Tu(Haltung::Ablegen, 1.2, Wirkung::Korb(b.id, Korb::Leer))]);
    }

    /// The two axe contacts of the 3.4 s loop, rounded up to a simulation step. A tree that lies there already is only cut up.
    pub(crate) fn faelle(&self, m: &Mensch, i: usize, dauer: f32, p: &mut VecDeque<Tun>) -> bool {
        let b = &self.land.baeume[i];
        let o = b.ort;
        if b.liegt() {
            return self.zerlege(m, i, p);
        }
        // Cutting it up and the steps along it belong to the same piece of work.
        let dauer = (dauer - b.muehe() - 7.).max(6.);
        let a = (o[0] - m.ort[0]).atan2(o[1] - m.ort[1]);
        let frei = self.umkreis(m.id, o, 0.95);
        // Walls on all sides, as on a plot between houses: then it comes down piece by piece.
        let eng = !self.faellbar(o);
        for k in 0..32 {
            let w = a + ((k + 1) / 2) as f32 * if k % 2 == 0 { 1. } else { -1. } * std::f32::consts::TAU / 32.;
            let (s, c) = w.sin_cos();
            let punkt = |r: f32| [o[0] + r * s, o[1] + r * c];
            if !frei(punkt(-0.95)) || !eng && !self.fall_frei(o, w) {
                continue;
            }
            let takt = (dauer / 3.4).floor() * 3.4;
            let schlag = [1.14, 2.96, 4.54].into_iter().map(|t| takt + t).find(|&t| t >= dauer).unwrap();
            p.push_back(Tun::Geh(punkt(-0.95)));
            p.push_back(Tun::Schau(o));
            p.push_back(Tun::Tu(Haltung::Faellen, schlag, Wirkung::Baum(i as u32)));
            // Lets it come to rest first, then walks round the stump and not through it.
            p.push_back(Tun::Tu(Haltung::Stehen, 1.9, Wirkung::Nichts));
            let mut liegend = b.clone();
            (liegend.gefaellt, liegend.sturz, liegend.arbeit) = (Some(0.), w, b.muehe());
            self.am_liegenden(m, i, &liegend, p);
            return true;
        }
        false
    }
    fn zerlege(&self, m: &Mensch, i: usize, p: &mut VecDeque<Tun>) -> bool {
        self.am_liegenden(m, i, &self.land.baeume[i], p);
        true
    }
    /// Along the lying tree with the axe: first off with the boughs, then it is cut into logs.
    fn am_liegenden(&self, m: &Mensch, i: usize, b: &crate::Baum, p: &mut VecDeque<Tun>) {
        let (s, c) = b.sturz.sin_cos();
        let neben = |r: f32, q: f32| [b.ort[0] + r * s + q * c, b.ort[1] + r * c - q * s];
        // Where the cuts are, or in the middle of what is only brushwood.
        let platz = |k: usize| if b.stamm() == 0 { 0.9 } else { b.absprung() + (LANG + 0.05) * (k as f32 + 1.) - if k == 0 { 0.3 } else { 0. } };
        let gut = |q: f32| (0..b.hiebe().len()).all(|k| self.karte.frei(neben(platz(k), q)) && self.frei_fuer(m.id, neben(platz(k), q)));
        let seite = [1., -1.].into_iter().find(|&q| gut(q));
        let schon = b.muehe() - b.arbeit;
        let Some(seite) = seite else {
            // Wedged in between houses: then all of it from one place beside it, or from the butt, where he felled it.
            let mitte = b.absprung() + b.stamm().max(1) as f32 * LANG / 2.;
            let frei = |&(r, q): &(f32, f32)| self.karte.frei(neben(r, q)) && self.frei_fuer(m.id, neben(r, q));
            let (r, q) = [0., 0.7, -0.7, 1.4, -1.4].iter().flat_map(|&d| [(mitte + d, 1.05), (mitte + d, -1.05)]).find(frei).unwrap_or((-0.95, 0.));
            p.push_back(Tun::Geh(neben(r, q)));
            p.push_back(Tun::Schau(if q == 0. { b.ort } else { neben(r, 0.) }));
            p.push_back(Tun::Tu(Haltung::Hacken, 99., Wirkung::Entasten(i as u32, b.hiebe().len() as u8 - 1)));
            return;
        };
        // The tree itself knows when a place is done. The last one stays as long as it lies there: called away with
        // the very last stroke still to do, nobody would ever finish it, and everybody would come for it first.
        let letzte = b.hiebe().len() - 1;
        for k in b.abschnitte().enumerate().filter(|x| x.1 > schon + 0.05 || x.0 == letzte).map(|x| x.0) {
            if k == 0 {
                p.push_back(Tun::Geh(neben(0.2, 1.05 * seite)));
            }
            p.push_back(Tun::Geh(neben(platz(k), seite)));
            p.push_back(Tun::Schau(neben(platz(k), 0.)));
            p.push_back(Tun::Tu(Haltung::Hacken, 99., Wirkung::Entasten(i as u32, k as u8)));
        }
    }
    /// One place on the lying tree is done. After the last one the logs are there.
    pub(crate) fn entastet(&mut self, i: u32) -> bool {
        let Some(b) = self.land.baeume.get_mut(i as usize).filter(|b| b.liegt()) else { return false };
        if b.arbeit > 0.05 {
            return true;
        }
        b.arbeit = 0.;
        let b = b.clone();
        let n = b.stamm();
        if n == 0 {
            return true;
        }
        self.mache(Stamm, n);
        // On a plot the trunk stays where it is wanted.
        for j in 0..n {
            let hier = self.bauten.iter().find(|h| !h.fertig() && !h.abriss && h.drin(b.stueck(j), 1.3) && h.fehlt(Stamm) > self.kommt(h.id, Stamm)).map(|h| h.id);
            if let Some(h) = hier.and_then(|id| self.bau_mut(id)) {
                h.lager[Stamm] += 1;
                h.stapelt(b.form + 1);
                continue;
            }
            // One on whom a house stands by now would never be fetched.
            let ort = Some(b.stueck(j)).filter(|&o| self.karte.frei(o)).unwrap_or(b.stueck(0));
            self.lege_hin(ort, Stamm, 1);
            let d = self.dinge.last_mut().unwrap();
            (d.dreh, d.holz) = (b.sturz, b.form + 1 + 8 * j as u8);
        }
        true
    }
    pub(crate) fn faellbar(&self, o: Ort) -> bool {
        (0..32).any(|k| self.fall_frei(o, k as f32 * std::f32::consts::TAU / 32.))
    }
    pub(crate) fn fall_frei(&self, o: Ort, w: f32) -> bool {
        let (s, c) = w.sin_cos();
        !self.bauten.iter().any(|b| {
            b.fortschritt > 0.
                && !matches!(b.art, Weg | Acker | Weide | Marktplatz)
                && abstand(b.ort, o) < 28.
                && (0..=20).any(|k| b.drin([o[0] + s * k as f32 * 0.5, o[1] + c * k as f32 * 0.5], 0.35))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn faellen_beim_hieb_an_der_huette_vorbei() {
        let mut w = Welt::neu(1);
        w.leute.truncate(1);
        w.leute[0].ort = [25., 19.];
        let o = [25., 21.];
        w.stelle_hin(Wohnhaus, [25., 28.], 0.);
        let i = w.land.baeume.len();
        w.land.baeume.push(crate::Baum { ort: o, wuchs: 1., dreh: 0., form: 0, gefaellt: None, sturz: 0., arbeit: crate::land::laengst() });
        let mut p = VecDeque::new();
        assert!(!w.fall_frei(o, 0.));
        assert!(w.faelle(&w.leute[0], i, 26., &mut p));
        w.leute[0].plan = p;
        for _ in 0..600 {
            let hieb = w.leute[0].seit + crate::SCHRITT;
            w.schritt();
            let b = &w.land.baeume[i];
            if b.gefaellt.is_some() {
                let m = &w.leute[0];
                assert_eq!(m.haltung, Haltung::Faellen);
                assert!([1.14, 2.96].iter().any(|t| (0. ..=crate::SCHRITT).contains(&(hieb % 3.4 - t))));
                assert!(w.fall_frei(o, b.sturz));
                assert!(abstand(o, [m.ort[0] + 0.95 * b.sturz.sin(), m.ort[1] + 0.95 * b.sturz.cos()]) < 0.01);
                w.bilanz().unwrap();
                return;
            }
        }
        panic!("Baum steht noch");
    }
    /// Called away with the very last stroke still to do: the next one gives it, and the village does not stand before that tree for ever.
    #[test]
    fn auch_der_letzte_hieb_wird_noch_getan() {
        let mut w = Welt::neu(1);
        w.ohne_vorfaelle = true;
        w.zeit = 8. * 45.;
        let i = w.naechster_baum([20., 10.], [20., 10.]).unwrap();
        let b = &mut w.land.baeume[i];
        (b.gefaellt, b.sturz, b.arbeit) = (Some(100.), 1., 0.04);
        w.stuempfe.push(i);
        for _ in 0..3000 {
            w.schritt();
        }
        assert!(!w.land.baeume[i].liegt(), "it still lies there");
        w.bilanz().unwrap();
    }
    #[test]
    fn kein_stumpf_schlaegt_auf_einer_baustelle_aus() {
        let mut w = Welt::neu(1);
        let id = w.stelle_hin(Wohnhaus, [25., 28.], 0.);
        w.bau_mut(id).unwrap().fortschritt = 0.2;
        let baum = |ort| crate::Baum { ort, wuchs: 1., dreh: 0., form: 0, gefaellt: Some(crate::TAG * 6.), sturz: 0., arbeit: crate::land::laengst() };
        let i = w.land.baeume.len();
        w.land.baeume.extend([baum([25., 28.]), baum([25., 40.])]);
        let bauten = w.bauten.clone();
        w.land.ein_tag(&mut crate::Zufall(1), &bauten);
        assert!(w.land.baeume[i].gefaellt.is_some() && w.land.baeume[i + 1].gefaellt.is_none());
        // An old game may have one there already: it comes down, and the house gets finished.
        w.land.baeume[i].gefaellt = None;
        for _ in 0..(1.5 * crate::TAG / crate::SCHRITT) as u32 {
            w.schritt();
        }
        assert!(!w.land.baeume.iter().any(|b| b.gefaellt.is_none() && b.ort == [25., 28.]) && w.bau(id).unwrap().fortschritt > 0.2);
        w.bilanz().unwrap();
    }
}
