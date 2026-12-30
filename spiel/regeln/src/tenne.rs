//! What there is to do on a farm once the corn is in: thresh what was gleaned, feed the hens, turn the dung.
//! None of it makes or uses up a good of the village. It is the farm's own seed and straw.
use crate::festbau::Festlast;
use crate::hof::{Stueck, Zeug};
use crate::leute::{Haltung, Mensch, Tun, Wer, Wirkung};
use crate::natur::Natur;
use crate::{Art::*, Bau, Ort, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// So many sheaves stand at the back of the floor, and so many are gleaned on one field.
pub const STOCK: u8 = 12;
pub const NACHLESE: u8 = 3;
/// Seconds two flails need for what lies there.
const DRUSCH: f32 = 45.;
/// So often a day a floor is laid.
const RUNDEN: u8 = 2;
/// Middle of what is threshed, the two who strike, and where one stands to lay it, sweep it and take it up.
pub const MITTE: Ort = [0., 0.35];
pub const DRESCHER: [Ort; 2] = [[1.72, 0.35], [-1.72, 0.35]];
const DAVOR: Ort = [0., 1.45];
/// The sheaves along the back: their middle, and how deep.
pub const REIHE: (f32, f32) = (-1.5, 0.8);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Default, Debug, Serialize, Deserialize)]
pub enum Lage {
    #[default]
    Leer,
    Eine,
    Zwei,
    /// The straw is loose, the grain under it.
    Stroh,
    Korn,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Tenne {
    /// Sheaves at the back of the floor. On a field: how many have been gleaned from it.
    pub garben: u8,
    /// Where the floor lies, once there was room for it.
    pub ort: Option<(Ort, f32)>,
    pub lage: Lage,
    /// The day of the last round, counted from one, and how many there were.
    tag: u32,
    runden: u8,
    /// On which day somebody fed the hens, turned the dung, brought hay to the sheep.
    pub(crate) huehner: u32,
    mist: u32,
    heu: u32,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Griff {
    /// A sheaf off the stubble, onto the pile, off the pile, onto the floor.
    Lies,
    Stell,
    Nimm,
    Leg,
    Drisch,
    /// Waits at the other end until the first one strikes, and joins in.
    Dazu,
    Stroh,
    Korn,
    Huehner,
    Mist,
    Heu,
}
impl Festlast {
    /// Belongs to a farm or a workshop and to no feast.
    pub fn vom_hof(self) -> bool {
        matches!(self, Festlast::Garbe | Festlast::Stroh | Festlast::Korn | Festlast::Teppich | Festlast::Waesche)
    }
}
/// Where the hay for the flock lies in winter, on the pasture.
pub const HEUPLATZ: Ort = [-1.4, 2.2];
impl Welt {
    /// The flock has hay before it: what came today, or what is left of yesterday.
    pub fn heu_liegt(&self, weide: &Bau) -> bool {
        !Natur::Weidegras.zeit_im_jahr(self.uhr()) && weide.an.and_then(|id| self.bau(id)).and_then(|h| h.tenne.as_ref()).is_some_and(|t| t.heu > 0 && t.heu >= self.tag())
    }
    pub fn tenne(&self, b: &Bau) -> Option<Stueck> {
        b.tenne.as_ref()?.ort?;
        if b.hof_steht != crate::bauen::ALLES {
            return None;
        }
        self.hof(b).into_iter().find(|s| s.was == Zeug::Tenne)
    }
    /// Old games have brought in their harvest already.
    pub(crate) fn alte_tennen(&mut self) {
        let voll = self.im_jahr() >= crate::kalender::ERNTE;
        for i in 0..self.bauten.len() {
            if self.bauten[i].tenne.is_some() {
                continue;
            }
            let id = self.bauten[i].id;
            let felder = self.bauten.iter().filter(|a| a.art == Acker && a.an == Some(id) && a.fertig()).count() as u8;
            let garben = if voll && self.bauten[i].art == Bauernhof { (felder * NACHLESE).min(STOCK) } else { 0 };
            self.bauten[i].tenne = Some(Tenne { garben, ..Default::default() });
            let steht = self.bauten[i].hof_steht;
            self.tenne_suchen(id);
            self.bauten[i].hof_steht = steht;
        }
        self.karte_pruefen();
    }
    /// The farm this one works for, or helps on because it is near.
    fn eigener_hof(&self, m: &Mensch) -> Option<&Bau> {
        let am_feld = m.arbeit.and_then(|a| self.bau(a)).filter(|b| matches!(b.art, Acker | Weide)).and_then(|b| b.an);
        let hof = |b: &&Bau| b.art == Bauernhof && b.fertig();
        if m.arbeit.is_some() {
            return am_feld.and_then(|id| self.bau(id)).filter(hof);
        }
        let von = self.bau(self.heim(m.haushalt))?.ort;
        self.bauten.iter().filter(hof).map(|b| (abstand(b.ort, von), b)).filter(|x| x.0 < 45.).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
    }
    pub(crate) fn hofwerkt(&self, id: u32, was: &[Griff]) -> Option<&Mensch> {
        self.leute.iter().find(|x| x.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Hofwerk(i, g)) if *i == id && was.contains(g))))
    }
    /// Along the stubble for what the sickle has left, before it is dug over.
    pub(crate) fn nachlese(&mut self, b: &Bau, p: &mut VecDeque<Tun>) -> bool {
        let gelesen = b.tenne.as_ref().map_or(0, |t| t.garben);
        if b.art != Acker || b.reif > 0 || b.garben == 0 || gelesen >= NACHLESE || !(1..=2).contains(&self.jahreszeit()) {
            return false;
        }
        let Some(hof) = b.an.and_then(|id| self.bau(id)).filter(|h| h.fertig() && h.tenne.as_ref().is_some_and(|t| t.garben < STOCK)).cloned() else { return false };
        let Some(s) = self.tenne(&hof) else { return false };
        let mass = b.art.plan().mass;
        for k in 0..2 {
            let q = [self.zufall.zwischen(-0.38, 0.38) * mass[0], self.zufall.zwischen(-0.38, 0.38) * mass[1]];
            p.extend([Tun::Geh(b.welt(q)), Tun::Schau(b.welt([q[0] * 0.5, q[1] * 0.5])), Tun::Tu(Haltung::Jaeten, 8., Wirkung::Nichts)]);
            if k == 1 {
                p.push_back(Tun::Tu(Haltung::Heben, 1.2, Wirkung::Hofwerk(b.id, Griff::Lies)));
            }
        }
        let (o, z) = am_stapel(&s, hof.tenne.as_ref().unwrap().garben);
        p.extend([Tun::Geh(o), Tun::Schau(z), Tun::Tu(Haltung::Ablegen, 1.4, Wirkung::Hofwerk(hof.id, Griff::Stell))]);
        true
    }
    /// The next thing to do in the yard.
    pub(crate) fn hoftag(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        // On market day whoever is free belongs on the square.
        if m.wer == Wer::Kind || m.traegt().is_some() || m.arbeit.is_none() && self.fremder_markt() {
            return false;
        }
        let Some(b) = self.eigener_hof(m).cloned() else { return false };
        let t = b.tenne.clone().unwrap_or_default();
        let (id, h, heute) = (b.id, self.stunde(), self.tag() + 1);
        let vorn = b.art.plan().mass[1] / 2.;
        let tu = |h, d, g| Tun::Tu(h, d, Wirkung::Hofwerk(id, g));
        let frei = |o: Ort| self.karte.frei(o) && self.frei_fuer(m.id, o);
        if h < 13. && t.huehner != heute && self.hofwerkt(id, &[Griff::Huehner]).is_none() {
            // They eat in front of the house, and come when they are called.
            let o = b.welt([-0.4, vorn + 1.1]);
            if frei(o) {
                p.extend([
                    Tun::Geh(b.tuer()),
                    Tun::Geh(o),
                    Tun::Schau(b.welt([-0.4, vorn + 3.])),
                    Tun::Tu(Haltung::Rufen, 2.6, Wirkung::Nichts),
                    tu(Haltung::Saeen, 11., Griff::Huehner),
                ]);
                return true;
            }
        }
        if !self.himmel().faellt(self.uhr()) && self.im_jahr() >= crate::kalender::ERNTE && (7. ..16.).contains(&h) && self.dreschen(m, &b, &t, p) {
            return true;
        }
        let hof = self.hof(&b);
        if t.mist != heute && h < 15. && self.hofwerkt(id, &[Griff::Mist]).is_none() {
            if let Some(s) = hof.iter().find(|s| s.was == Zeug::Misthaufen) {
                let mut seiten = [[0., 1.75], [0., -1.75], [1.75, 0.], [-1.75, 0.]].map(|q| s.welt(q)).into_iter().filter(|&o| frei(o));
                if let Some(o) = seiten.next() {
                    p.extend([Tun::Geh(o), Tun::Schau(s.ort), Tun::Tu(Haltung::Gabeln, 13.6, Wirkung::Nichts)]);
                    p.extend(seiten.next().map(Tun::Geh));
                    p.extend([Tun::Schau(s.ort), tu(Haltung::Gabeln, 10.2, Griff::Mist)]);
                    return true;
                }
            }
        }
        self.heu_bringen(m, &b, p)
    }
    /// Nothing else to do: then the yard is swept, the hay is turned, or the hens get another handful.
    pub(crate) fn hofrunde(&self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        if m.wer == Wer::Kind || m.traegt().is_some() || self.fremder_markt() || self.himmel().faellt(self.uhr()) || !(7. ..19.).contains(&self.stunde()) {
            return false;
        }
        let Some(b) = self.eigener_hof(m) else { return false };
        let vorn = b.art.plan().mass[1] / 2.;
        let frei = |o: &Ort| self.karte.frei(*o) && self.frei_fuer(m.id, *o);
        let hof = self.hof(b);
        let fegt =
            || [[1.9, 1.5], [-2.4, 1.6], [2.9, 3.]].map(|q| b.welt([q[0], vorn + q[1]])).into_iter().find(frei).map(|o| (o, b.welt([-0.4, vorn + 2.2]), Haltung::Fegen, 13.));
        let heu = || self.am_heu(m, &hof).map(|(o, z)| (o, z, Haltung::Gabeln, 13.6));
        let koerner = || Some(b.welt([-0.4, vorn + 1.1])).filter(frei).map(|o| (o, b.welt([-0.4, vorn + 3.]), Haltung::Saeen, 11.));
        let dran = (self.stunde() * 2.) as u32 + m.id;
        // Every other round one has earned a rest.
        let was = match dran % 6 {
            0 => fegt().or_else(heu),
            2 => heu().or_else(fegt),
            4 if self.nacht() => None,
            4 => koerner().or_else(fegt),
            _ => None,
        };
        let Some((o, z, h, d)) = was else { return false };
        p.extend([Tun::Geh(o), Tun::Schau(z), Tun::Tu(h, d, Wirkung::Nichts), Tun::Tu(Haltung::Strecken, 3.7, Wirkung::Nichts), Tun::Tu(h, d, Wirkung::Nichts)]);
        true
    }
    /// An armful for the flock, once a day while snow lies on the grass.
    pub(crate) fn heu_bringen(&self, m: &Mensch, hof: &Bau, p: &mut VecDeque<Tun>) -> bool {
        let id = hof.id;
        if Natur::Weidegras.zeit_im_jahr(self.uhr()) || hof.tenne.as_ref().is_some_and(|t| t.heu == self.tag() + 1) || self.hofwerkt(id, &[Griff::Heu]).is_some() {
            return false;
        }
        let Some(w) = self.bauten.iter().find(|w| w.art == Weide && w.an == Some(id) && w.fertig()) else { return false };
        // Where no stack found room in the yard it comes from the loft.
        let (o, z) = self.am_heu(m, &self.hof(hof)).unwrap_or((hof.tuer(), hof.ort));
        p.extend([
            Tun::Geh(o),
            Tun::Schau(z),
            Tun::Tu(Haltung::Heben, 1.4, Wirkung::Festlast(Festlast::Stroh)),
            Tun::Geh(w.welt([HEUPLATZ[0] + 0.7, HEUPLATZ[1] + 0.7])),
            Tun::Schau(w.welt(HEUPLATZ)),
        ]);
        p.extend([Tun::Tu(Haltung::Ablegen, 1.4, Wirkung::Hofwerk(id, Griff::Heu)), Tun::Tu(Haltung::Stehen, 6., Wirkung::Nichts)]);
        true
    }
    /// Beside one of the haystacks, and the middle of it.
    fn am_heu(&self, m: &Mensch, hof: &[Stueck]) -> Option<(Ort, Ort)> {
        let seiten = |s: &Stueck| [[0., 1.6], [1.6, 0.], [0., -1.6], [-1.6, 0.]].map(|q| (s.welt(q), s.ort));
        hof.iter().filter(|s| s.was == Zeug::Heuhaufen).flat_map(seiten).find(|(o, _)| self.karte.frei(*o) && self.frei_fuer(m.id, *o))
    }
    fn dreschen(&self, m: &Mensch, b: &Bau, t: &Tenne, p: &mut VecDeque<Tun>) -> bool {
        use Griff::*;
        let Some(s) = self.tenne(b) else { return false };
        let id = b.id;
        let tu = |h, d, g| Tun::Tu(h, d, Wirkung::Hofwerk(id, g));
        let mitte = s.welt(MITTE);
        if let Some(x) = self.hofwerkt(id, &[Drisch]) {
            // Two make the beat. While the first is still on the way there is nothing to wait for.
            let o = s.welt(DRESCHER[1]);
            if abstand(x.ort, mitte) > 6. || self.hofwerkt(id, &[Dazu]).is_some() || !self.karte.frei(o) || !self.frei_fuer(m.id, o) {
                return false;
            }
            p.extend([Tun::Geh(o), Tun::Schau(mitte), tu(Haltung::Stehen, 1., Dazu)]);
            return true;
        }
        let neu = t.lage == Lage::Leer;
        let runden = if t.tag == self.tag() + 1 { t.runden } else { 0 };
        if neu && (t.garben < 2 || runden >= RUNDEN) || self.hofwerkt(id, &[Nimm, Leg, Stroh, Korn]).is_some() {
            return false;
        }
        let [platz, _] = DRESCHER.map(|q| s.welt(q));
        let davor = s.welt(DAVOR);
        if !self.karte.frei(platz) || !self.karte.frei(davor) {
            return false;
        }
        let legen = match t.lage {
            Lage::Leer => 2,
            Lage::Eine => t.garben.min(1),
            _ => 0,
        };
        for k in 0..legen {
            let (o, z) = am_stapel(&s, t.garben - 1 - k);
            p.extend([Tun::Geh(o), Tun::Schau(z), tu(Haltung::Heben, 1.2, Nimm), Tun::Geh(davor), Tun::Schau(mitte), tu(Haltung::Ablegen, 1.4, Leg)]);
        }
        if t.lage <= Lage::Zwei {
            p.extend([Tun::Geh(platz), Tun::Schau(mitte), tu(Haltung::Dreschen, DRUSCH, Drisch)]);
        }
        if t.lage <= Lage::Stroh {
            // Shaken out with the fork, then the straw goes to the stack.
            p.extend([Tun::Geh(platz), Tun::Schau(mitte), Tun::Tu(Haltung::Gabeln, 10.2, Wirkung::Nichts), Tun::Geh(davor), Tun::Schau(mitte), tu(Haltung::Heben, 1.4, Stroh)]);
            let (o, z) = self.am_heu(m, &self.hof(b)).unwrap_or((b.tuer(), b.ort));
            p.extend([Tun::Geh(o), Tun::Schau(z), Tun::Tu(Haltung::Ablegen, 1.4, Wirkung::Festweg)]);
        }
        p.extend([Tun::Geh(davor), Tun::Schau(mitte), Tun::Tu(Haltung::Fegen, 8.6, Wirkung::Nichts), tu(Haltung::Heben, 1.4, Korn)]);
        p.extend([Tun::Geh(b.tuer()), Tun::Schau(b.ort), Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(id)), Tun::Tu(Haltung::Ablegen, 1.4, Wirkung::Festweg)]);
        true
    }
    pub(crate) fn hofwerk(&mut self, m: &mut Mensch, id: u32, g: Griff) {
        let heute = self.tag() + 1;
        if g == Griff::Dazu {
            // Until the last blow of the other one.
            let wer = self.hofwerkt(id, &[Griff::Drisch]).filter(|x| x.id != m.id);
            let Some(wer) = wer else { return };
            let rest = match wer.plan.front() {
                Some(Tun::Tu(Haltung::Dreschen, d, _)) if wer.haltung == Haltung::Dreschen => Some(d - wer.seit),
                _ => None,
            };
            match rest {
                Some(t) if t > 3. => m.plan.push_back(Tun::Tu(Haltung::Dreschen, t, Wirkung::Nichts)),
                Some(_) => {}
                None => m.plan.push_back(Tun::Tu(Haltung::Stehen, 1., Wirkung::Hofwerk(id, Griff::Dazu))),
            }
            return;
        }
        let Some(b) = self.bau_mut(id) else { return };
        let t = b.tenne.get_or_insert_default();
        match g {
            Griff::Lies => {
                t.garben += 1;
                m.festlast_nehmen(Some(Festlast::Garbe));
            }
            Griff::Stell => {
                if m.festlast_abgeben().is_some() {
                    t.garben = (t.garben + 1).min(STOCK);
                }
            }
            Griff::Nimm if t.garben > 0 => {
                t.garben -= 1;
                m.festlast_nehmen(Some(Festlast::Garbe));
            }
            Griff::Leg => {
                if m.festlast_abgeben().is_some() {
                    t.lage = if t.lage == Lage::Leer { Lage::Eine } else { Lage::Zwei };
                }
            }
            Griff::Drisch => {
                t.lage = Lage::Stroh;
                t.runden = if t.tag == heute { t.runden + 1 } else { 1 };
                t.tag = heute;
            }
            Griff::Stroh if t.lage == Lage::Stroh => {
                t.lage = Lage::Korn;
                m.festlast_nehmen(Some(Festlast::Stroh));
            }
            Griff::Korn if t.lage == Lage::Korn => {
                t.lage = Lage::Leer;
                m.festlast_nehmen(Some(Festlast::Korn));
            }
            Griff::Huehner => t.huehner = heute,
            Griff::Mist => t.mist = heute,
            Griff::Heu => {
                t.heu = heute;
                m.festlast_abgeben();
            }
            _ => {}
        }
    }
    /// Half a beat apart, whoever stands at the other end.
    pub fn drischt_dagegen(&self, m: &Mensch) -> bool {
        m.plan.front().is_some_and(|t| matches!(t, Tun::Tu(Haltung::Dreschen, _, Wirkung::Nichts)))
    }
    /// What was in the hands when the horn blew goes to the next barn.
    pub(crate) fn hoflast_weg(&self, m: &Mensch, p: &mut VecDeque<Tun>) {
        let art = if m.festlast() == Some(Festlast::Teppich) { crate::Art::Handwerkerhaus } else { Bauernhof };
        let hof = self.bauten.iter().filter(|b| b.art == art && b.fertig()).min_by(|a, b| abstand(a.ort, m.ort).total_cmp(&abstand(b.ort, m.ort)));
        let hof = if m.festlast() == Some(Festlast::Waesche) { self.bau(self.heim(m.haushalt)) } else { hof };
        if let Some(b) = hof {
            p.extend([Tun::Geh(b.tuer()), Tun::Schau(b.ort)]);
        }
        p.push_back(Tun::Tu(Haltung::Ablegen, 1.4, Wirkung::Festweg));
    }
}
/// Where the sheaf with this number stands, seen from the floor.
pub fn garbe(k: u8) -> (Ort, f32) {
    let n = STOCK / 2;
    ([((k % n) as f32 - (n - 1) as f32 / 2.) * 0.7, REIHE.0 + if k < n { -0.14 } else { 0.2 }], (k * 7 % 5) as f32 * 0.2 - 0.4)
}
/// Before that sheaf, and the sheaf itself.
fn am_stapel(s: &Stueck, k: u8) -> (Ort, Ort) {
    let x = garbe(k).0[0];
    (s.welt([x, REIHE.0 + REIHE.1 / 2. + 0.55]), s.welt([x, REIHE.0]))
}
