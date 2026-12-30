//! The stretcher comes out of a house, fetches the fallen and goes back where it came from.
use crate::leute::{Bahre, Haltung, Mensch, Rolle, Tun, Wirkung, drehen};
use crate::{Ort, SCHRITT, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

/// Half the way from hand to hand along the poles.
pub const HOLM: f32 = 1.15;
/// The stretcher stands this far beside the fallen, and beside the grave.
const SEITE: f32 = 0.78;
/// One lifts, two steps to the side, one sets down.
pub const UMBETTEN: f32 = 3.6;
const HEBEN: f32 = 1.4;
const TEMPO: f32 = 0.95;
/// Seconds until those with work come as well: two hours of the village.
const NOTFALLS: f32 = 90.;
/// So long the dead lie in peace. Then burying goes before all work, and nobody has to order it.
const RUHE: f32 = 60.;
/// How high the cloth lies above the ground, down and up.
pub const LIEGT: f32 = 0.06;
pub const TRAEGT: f32 = 0.8;

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub enum Wohin {
    #[default]
    Haus,
    Toter,
    Grab,
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Stufe {
    /// The bearers go into the house for it.
    Holen,
    Heben(Wohin),
    Tragen(Wohin),
    Senken(Wohin),
    /// From the ground onto the cloth, and from the cloth into the grave.
    Umbetten(Wohin),
    Trauern,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Trage {
    pub id: u32,
    pub haus: u32,
    pub ort: Ort,
    /// The direction the bearers walk in.
    pub blick: f32,
    /// The pillow is in front.
    pub um: bool,
    /// 0 on the ground, 1 in the hands.
    pub hub: f32,
    /// Out of the house, for everybody to see.
    pub da: bool,
    /// Fetched or carried, and whether they lie on it.
    pub wen: Option<u32>,
    pub auf: bool,
    /// In front and behind.
    pub helfer: Option<[u32; 2]>,
    pfad: Vec<Ort>,
    /// How it is to lie at the goal.
    ziel: (Ort, f32),
    pub stufe: Stufe,
    pub seit: f32,
    /// Where the body goes sideways, as a direction.
    quer: Ort,
}
pub fn weich(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn vor(o: Ort, w: f32, l: f32) -> Ort {
    [o[0] + l * w.sin(), o[1] + l * w.cos()]
}
fn bogen(a: f32) -> f32 {
    (a + PI).rem_euclid(2. * PI) - PI
}
impl Trage {
    pub fn ende(&self, k: usize) -> Ort {
        vor(self.ort, self.blick, [HOLM, -HOLM][k])
    }
    pub fn hoehe(&self) -> f32 {
        LIEGT + (TRAEGT - LIEGT) * weich(self.hub)
    }
    /// What this bearer does with the hands: 0 squatting to 1 upright, or the time in moving the body and whether it goes to the left.
    pub fn griff(&self, id: u32) -> Option<(f32, Option<(f32, bool)>)> {
        let k = self.helfer?.iter().position(|&h| h == id)?;
        match self.stufe {
            Stufe::Heben(_) | Stufe::Senken(_) => Some((self.hub, None)),
            Stufe::Umbetten(_) => {
                // The one in front looks back.
                let w = self.blick + if k == 0 { PI } else { 0. };
                Some((0., Some((self.seit, self.quer[0] * w.cos() - self.quer[1] * w.sin() > 0.))))
            }
            _ => None,
        }
    }
    fn weiter(&mut self, s: Stufe) {
        (self.stufe, self.seit) = (s, 0.);
    }
}
fn traegt(m: &Mensch, id: u32) -> bool {
    m.tauglich() && m.gegner.is_none() && m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Bahre(i)) if *i == id))
}
fn bereit(m: &Mensch) -> bool {
    matches!(m.plan.front(), Some(Tun::Tu(_, _, Wirkung::Bahre(_))))
}
impl Welt {
    fn traeger(&mut self, wer: u32, plan: Vec<Tun>, id: u32) {
        if let Some(i) = self.leute.iter().position(|m| m.id == wer) {
            // What they were about to fetch or bring is free for others again.
            let alt = std::mem::take(&mut self.leute[i].plan);
            self.merke(&alt, -1);
            let m = &mut self.leute[i];
            m.pfad_verwerfen();
            m.plan = plan.into();
            m.plan.push_back(Tun::Tu(Haltung::Stehen, 0., Wirkung::Bahre(id)));
        }
    }
    /// Hands at both ends, looking where the poles point.
    fn an_die_holme(&mut self, t: &Trage) {
        for (k, id) in t.helfer.into_iter().flatten().enumerate() {
            let o = t.ende(k);
            self.traeger(id, vec![Tun::Geh(o), Tun::Schau(vor(o, t.blick, 1.))], t.id);
        }
    }
    /// At head and feet, looking at each other.
    fn an_den_leib(&mut self, t: &Trage, mitte: Ort) {
        for (k, id) in t.helfer.into_iter().flatten().enumerate() {
            let o = vor(mitte, t.blick, [HOLM, -HOLM][k]);
            self.traeger(id, vec![Tun::Geh(o), Tun::Schau(mitte)], t.id);
        }
    }
    /// The way to the goal, the last metres straight along the poles.
    fn trageweg(&self, t: &mut Trage, wohin: Wohin) -> bool {
        // Out of a house first straight on, until the hands behind are through the door as well.
        let heraus = self.bau(t.haus).filter(|_| t.stufe == Stufe::Holen).map(|b| [0.4, 2. * HOLM + 0.6].map(|l| vor(b.tuer(), b.dreh, l)));
        let heraus = heraus.filter(|&[a, z]| self.karte.frei(z) && self.schlagbahn(a, z)).map(|h| h[1]);
        let start = heraus.unwrap_or(t.ort);
        let (mitte, achsen): (Ort, Vec<(f32, bool, Ort)>) = match wohin {
            Wohin::Haus => {
                let Some(b) = self.bau(t.haus).or_else(|| self.haus_nahe(t.ort)) else { return false };
                t.haus = b.id;
                // Straight in, until the last hand is through the door.
                (vor(b.tuer(), b.dreh, -HOLM), vec![(b.dreh + PI, t.um, [0.; 2])])
            }
            _ => {
                let Some(m) = t.wen.and_then(|id| self.wer(id)) else { return false };
                let Some(b) = &m.bahre else { return false };
                let (o, w) = if wohin == Wohin::Grab {
                    (self.am_kopf(b.grab, [0., crate::grab::MITTE]), self.bauten[0].dreh)
                } else if m.ort == b.ursprung {
                    (b.mitte(), b.blick)
                } else {
                    (m.ort, m.blick)
                };
                let mut v = vec![];
                for (s, um) in [(0., false), (PI, true)] {
                    for k in [1., -1.] {
                        // At the grave the next place in the row, not the last one's bed.
                        if wohin == Wohin::Grab && (k < 0. || um != t.um) {
                            continue;
                        }
                        v.push((w + s, um, [k * SEITE * w.cos(), -k * SEITE * w.sin()]));
                    }
                }
                (o, v)
            }
        };
        let mut beste: Option<(f32, Vec<Ort>, (Ort, f32), bool, Ort)> = None;
        for (w, um, q) in achsen {
            let platz = [mitte[0] + q[0], mitte[1] + q[1]];
            let anlauf = vor(platz, w, -3.4);
            let haus = wohin == Wohin::Haus;
            let offen = haus || [HOLM, -HOLM].iter().all(|&s| self.karte.frei(vor(platz, w, s)));
            let frei = self.karte.frei(anlauf) && self.schlagbahn(anlauf, if haus { vor(platz, w, -HOLM) } else { platz });
            // Alone at the wrong end is better than not at all.
            // Not on the legs of the next one who lies there, if the other side is free.
            let auf_wem = self.leute.iter().filter(|m| m.tot().is_some() && Some(m.id) != t.wen && abstand(m.ort, platz) < 4.).any(|m| {
                (0..5).any(|i| {
                    let l = vor(m.ort, m.blick, -0.4 * i as f32);
                    [-0.9, -0.3, 0.3, 0.9].iter().any(|&s| abstand(vor(platz, w, s), l) < 0.5)
                })
            });
            let strafe = if offen { 0. } else { 60. } + if frei { 0. } else { 30. } + if auf_wem { 20. } else { 0. };
            let ziel = if frei { anlauf } else { vor(platz, w, -HOLM) };
            let Some(mut p) = self.karte.suche(start, ziel) else { continue };
            let lang = p.windows(2).map(|z| abstand(z[0], z[1])).sum::<f32>() + strafe;
            if beste.as_ref().is_some_and(|b| b.0 <= lang) {
                continue;
            }
            if abstand(start, platz) < 3. && abstand(start, ziel) < 3. {
                p.clear();
            }
            p.push(vor(platz, w, HOLM));
            p.reverse();
            beste = Some((lang, p, (platz, w), um, q));
        }
        let Some((_, p, ziel, um, q)) = beste else { return false };
        (t.pfad, t.ziel) = (p, ziel);
        t.pfad.extend(heraus);
        if !t.auf && wohin != Wohin::Haus {
            t.um = um;
        }
        // From the ground onto the cloth, or from the cloth to the grave.
        t.quer = if wohin == Wohin::Grab { [-q[0] / SEITE, -q[1] / SEITE] } else { [q[0] / SEITE, q[1] / SEITE] };
        // Whoever is nearer to the goal walks in front.
        if t.da {
            let o = t.pfad.iter().rev().copied().find(|&o| abstand(o, t.ort) > 1.6).unwrap_or(t.ziel.0);
            if bogen((o[0] - t.ort[0]).atan2(o[1] - t.ort[1]) - t.blick).abs() > PI * 0.55 {
                t.blick = bogen(t.blick + PI);
                t.um = !t.um;
                if let Some(h) = &mut t.helfer {
                    h.swap(0, 1)
                }
            }
        }
        true
    }
    /// The nearest roof somebody lives or works under.
    pub(crate) fn haus_nahe(&self, o: Ort) -> Option<&crate::bauen::Bau> {
        use crate::Art::*;
        self.bauten
            .iter()
            .filter(|b| {
                b.fertig() && !b.abriss() && !matches!(b.art, Marktplatz | Acker | Weide | Weg | Mauer | Tor | Fischer | Stollen | Steinbruch | Saege | Holzfaeller | Wachturm)
            })
            .filter(|b| self.karte.frei(b.tuer()) && self.schlagbahn(b.tuer(), vor(b.tuer(), b.dreh, 2.)))
            .min_by(|a, b| abstand(a.tuer(), o).total_cmp(&abstand(b.tuer(), o)))
    }
    /// Two pairs of hands: the family first, then who is free, and when nobody comes for hours whoever has work.
    fn zwei_traeger(&self, o: Ort, wen: Option<u32>) -> Option<[u32; 2]> {
        let toter = wen.and_then(|id| self.wer(id));
        // An empty stretcher in the grass has waited long enough.
        let (familie, wartet) = toter.map_or((0, 2. * NOTFALLS), |m| (m.haushalt, m.tot().unwrap_or(0.)));
        let wartet = if toter.is_some() && wartet > RUHE { wartet.max(3. * NOTFALLS + 1.) } else { wartet };
        let erzaehlt = |id: u32| {
            self.vorfall.as_ref().is_some_and(|v| v.mensch == id || v.zweiter == Some(id)) || self.szene.as_ref().is_some_and(|s| s.mensch == id || s.zweiter == Some(id))
        };
        let mut v: Vec<_> = self
            .leute
            .iter()
            .filter(|x| x.id != 0 && (x.rolle == Rolle::Dorf || self.beistand.contains(&x.id)) && x.tauglich() && Self::rufbar(x) && !x.schlaf)
            .filter(|x| !x.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Bahre(_) | Wirkung::Ducken(..)))))
            .filter_map(|x| {
                let koffer = self.haushalt(x.haushalt).is_some_and(|h| h.koffer());
                let ruht = x.plan.iter().all(|t| matches!(t, Tun::Geh(_) | Tun::Schau(_) | Tun::Tu(_, _, Wirkung::Nichts) | Tun::Bis(..)));
                let gruppe = match () {
                    _ if self.ist_wache(x) => (wartet > NOTFALLS && !self.alarm()).then_some(4),
                    _ if x.arbeit.is_none() && ruht && !koffer => Some((x.haushalt != familie) as u8),
                    _ if erzaehlt(x.id) => None,
                    _ if x.haushalt == familie && x.rolle == Rolle::Dorf => Some(0),
                    _ if koffer => (wartet > 3. * NOTFALLS).then_some(3),
                    _ => (wartet > NOTFALLS).then_some(2),
                }?;
                Some((gruppe, abstand(x.ort, o), x.id))
            })
            .collect();
        v.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        if let [a, b, ..] = v[..] { Some([a.2, b.2]) } else { None }
    }
    /// Nobody has come for these yet, the nearest first. Who died in bed is fetched by a stretcher that comes out of that very house.
    pub(crate) fn liegt_da(&self, o: Ort, drinnen: bool) -> Option<u32> {
        self.leute
            .iter()
            .filter(|m| {
                m.tot().is_some_and(|t| t > 4.)
                    // Their own people see to those who lie before their own doors.
                    && !(matches!(m.rolle, Rolle::Nachbar(_)) && self.herrschaften.liste.iter().any(|h| abstand(h.platz.ort, m.ort) < 90.))
                    && m.bahre.is_some()
                    && !m.fort
                    && (drinnen || m.drin.is_none())
                    && !self.tragen.iter().any(|t| t.wen == Some(m.id))
                    && self.bedroht(m.ort, 12.).is_none()
            })
            .min_by(|a, b| abstand(a.ort, o).total_cmp(&abstand(b.ort, o)))
            .map(|m| m.id)
    }
    /// Laid down where it was, the feet are the new mark.
    pub(crate) fn hinlegen(m: &mut Mensch) {
        if let Some(b) = &mut m.bahre
            && m.ort != b.ursprung
        {
            (b.ursprung, b.blick) = (vor(m.ort, m.blick, Bahre::MITTE), m.blick);
            m.ort = b.ursprung;
            b.hub = 0.;
        }
    }
    pub(crate) fn tragen_schritt(&mut self) {
        if self.takt % 20 == 0 {
            self.tragen_besetzen();
            self.graeber_pflegen();
        }
        let unterwegs: Vec<(u32, bool, Ort)> = self.tragen.iter().filter(|t| t.da && t.helfer.is_some()).map(|t| (t.id, matches!(t.stufe, Stufe::Tragen(_)), t.ort)).collect();
        // The list stays in place meanwhile: each sees whom the others are already fetching.
        let mut i = 0;
        while i < self.tragen.len() {
            let t = &mut self.tragen[i].clone();
            // Two stretchers on one road go one behind the other; who is lifting or setting down comes first.
            let (s, c) = t.blick.sin_cos();
            let wartet = matches!(t.stufe, Stufe::Tragen(_))
                && unterwegs.iter().any(|&(id, geht, o)| id != t.id && (id < t.id || !geht) && abstand(o, t.ort) < 3.4 && (o[0] - t.ort[0]) * s + (o[1] - t.ort[1]) * c > -0.6);
            if wartet {
                for i in t.helfer.into_iter().flatten() {
                    if let Some(m) = self.leute.iter_mut().find(|m| m.id == i && m.haltung == Haltung::Gehen && traegt(m, t.id)) {
                        (m.haltung, m.seit, m.tempo) = (Haltung::Stehen, 0., 0.);
                    }
                }
            }
            if wartet || self.trage_schritt(t) {
                self.tragen[i] = t.clone();
                i += 1;
            } else {
                self.tragen.remove(i);
            }
        }
    }
    fn tragen_besetzen(&mut self) {
        // One that was left lying comes first.
        for i in 0..self.tragen.len() {
            let mut t = self.tragen[i].clone();
            if t.helfer.is_some() || self.bedroht(t.ort, 12.).is_some() {
                continue;
            }
            let Some(h) = self.zwei_traeger(t.ort, t.wen.or_else(|| self.liegt_da(t.ort, false))) else { return };
            t.helfer = Some(h);
            self.trage_weiter(&mut t);
            self.tragen[i] = t;
        }
        if self.tragen.len() >= 3 {
            return;
        }
        let Some(m) = self.liegt_da(self.bauten[0].ort, true).and_then(|id| self.wer(id)) else { return };
        let (wen, o) = (m.id, m.ort);
        let Some(b) = m.drin.and_then(|h| self.bau(h)).or_else(|| self.haus_nahe(o)) else { return };
        let (haus, tuer, dreh) = (b.id, b.tuer(), b.dreh);
        let Some(h) = self.zwei_traeger(tuer, Some(wen)) else { return };
        self.naechste += 1;
        let t = Trage {
            id: self.naechste,
            haus,
            ort: vor(tuer, dreh, -HOLM),
            blick: dreh,
            um: false,
            hub: 1.,
            da: false,
            wen: Some(wen),
            auf: false,
            helfer: Some(h),
            pfad: vec![],
            ziel: (tuer, dreh),
            stufe: Stufe::Holen,
            seit: 0.,
            quer: [0.; 2],
        };
        for id in h {
            self.traeger(id, vec![Tun::Geh(tuer), Tun::Tu(Haltung::Stehen, 0.3, Wirkung::Rein(haus))], t.id);
        }
        // Meanwhile a third one digs.
        if let Some(plan) = self.grab_offen(Some(wen)).filter(|_| !self.alarm())
            && let Some([wer, _]) = self.zwei_traeger(tuer, Some(wen))
        {
            self.traeger(wer, plan, t.id);
        }
        self.tragen.push(t);
    }
    /// What comes next for one that stands on the ground, with two at hand.
    fn trage_weiter(&mut self, t: &mut Trage) {
        if t.wen.is_some_and(|id| self.wer(id).is_none_or(|m| m.fort)) {
            (t.wen, t.auf) = (None, false);
        }
        if t.wen.is_none() {
            t.wen = self.liegt_da(t.ort, false);
        }
        let wohin = match (t.wen, t.auf) {
            (Some(_), true) => Wohin::Grab,
            (Some(_), false) => Wohin::Toter,
            _ => Wohin::Haus,
        };
        t.hub = 0.;
        if self.trageweg(t, wohin) {
            self.an_die_holme(t);
            t.weiter(Stufe::Heben(wohin));
        } else {
            // No way there: let go and try again later.
            self.loslassen(t);
        }
    }
    /// Something has just been built across the way of a stretcher: another one, or down with it for now.
    pub(crate) fn tragen_neu(&mut self, quer: impl Fn(Ort, &[Ort]) -> bool) {
        for i in 0..self.tragen.len() {
            let Stufe::Tragen(w) = self.tragen[i].stufe else { continue };
            if !quer(self.tragen[i].ende(0), &self.tragen[i].pfad) {
                continue;
            }
            let mut t = self.tragen[i].clone();
            if !self.trageweg(&mut t, w) {
                self.loslassen(&mut t);
            }
            self.tragen[i] = t;
        }
    }
    fn loslassen(&mut self, t: &mut Trage) {
        for id in t.helfer.take().into_iter().flatten() {
            if let Some(m) = self.leute.iter_mut().find(|m| m.id == id && m.plan.iter().any(|x| matches!(x, Tun::Tu(_, _, Wirkung::Bahre(i)) if *i == t.id))) {
                m.plan.retain(|t| matches!(t, Tun::Tu(_, _, Wirkung::Ducken(..))));
                m.pfad_verwerfen();
            }
        }
        t.hub = 0.;
        if let Some(m) = t.wen.and_then(|id| self.leute.iter_mut().find(|m| m.id == id)) {
            if t.auf {
                m.bahre.as_mut().unwrap().hub = LIEGT / TRAEGT;
            } else {
                Self::hinlegen(m);
            }
        }
    }
    /// False when it is back in its house.
    fn trage_schritt(&mut self, t: &mut Trage) -> bool {
        let dt = SCHRITT;
        t.seit += dt;
        let Some(ids) = t.helfer else { return true };
        let [Some(a), Some(z)] = ids.map(|id| self.leute.iter().position(|x| x.id == id && traegt(x, t.id))) else {
            self.loslassen(t);
            return t.da;
        };
        if [a, z].iter().any(|&i| matches!(self.leute[i].plan.front(), Some(Tun::Tu(_, _, Wirkung::Ducken(..))))) {
            self.loslassen(t);
            return t.da;
        }
        if ![a, z].iter().all(|&i| bereit(&self.leute[i])) {
            for i in [a, z] {
                let m = &mut self.leute[i];
                if bereit(m) && m.haltung != Haltung::Stehen {
                    (m.haltung, m.seit, m.tempo) = (Haltung::Stehen, 0., 0.);
                }
            }
            t.seit = 0.;
            return true;
        }
        let haltung;
        let mut tempo = [0.; 2];
        match t.stufe {
            Stufe::Holen => {
                let bett = t.wen.and_then(|id| self.leute.iter().position(|m| m.id == id && m.drin == Some(t.haus)));
                // Two breaths until it is down from the rafters, some more until somebody lies on it.
                if t.seit < if bett.is_some() { 2.5 + UMBETTEN } else { 2.5 } {
                    return true;
                }
                let wohin = if bett.is_some() { Wohin::Grab } else { Wohin::Toter };
                if !t.wen.is_some_and(|id| self.wer(id).is_some()) || !self.trageweg(t, wohin) {
                    self.loslassen(t);
                    return false;
                }
                if let Some(i) = bett {
                    self.leute[i].drin = None;
                    t.auf = true;
                }
                t.da = true;
                self.leute[a].drin = None;
                t.weiter(Stufe::Tragen(wohin));
                haltung = Haltung::Gehen;
            }
            Stufe::Heben(w) => {
                haltung = Haltung::Heben;
                t.hub = (t.hub + dt / HEBEN).min(1.);
                if t.hub >= 1. {
                    t.weiter(Stufe::Tragen(w));
                }
            }
            Stufe::Tragen(w) => {
                haltung = Haltung::Gehen;
                let [mut v, mut h] = [t.ende(0), t.ende(1)];
                let alt = [v, h];
                let mut rest = TEMPO * dt;
                while let Some(&o) = t.pfad.last() {
                    let d = abstand(o, v);
                    if d > rest {
                        v = [v[0] + (o[0] - v[0]) * rest / d, v[1] + (o[1] - v[1]) * rest / d];
                        break;
                    }
                    (v, rest) = (o, rest - d);
                    t.pfad.pop();
                }
                // The one behind is drawn along, no pole swings sideways.
                let d = abstand(v, h).max(0.01);
                h = [v[0] + (h[0] - v[0]) * 2. * HOLM / d, v[1] + (h[1] - v[1]) * 2. * HOLM / d];
                t.blick = (v[0] - h[0]).atan2(v[1] - h[1]);
                t.ort = [(v[0] + h[0]) * 0.5, (v[1] + h[1]) * 0.5];
                tempo = [abstand(v, alt[0]) / dt, abstand(h, alt[1]) / dt];
                if let Some(b) = self.bau(t.haus) {
                    let (tuer, dreh, haus) = (b.tuer(), b.dreh, b.id);
                    for (i, o) in [(a, v), (z, h)] {
                        let draussen = (o[0] - tuer[0]) * dreh.sin() + (o[1] - tuer[1]) * dreh.cos() > -0.3;
                        let m = &mut self.leute[i];
                        if w == Wohin::Haus && !draussen && abstand(o, tuer) < 4. {
                            m.drin = Some(haus);
                        } else if m.drin == Some(haus) && draussen {
                            m.drin = None;
                        }
                    }
                }
                if t.pfad.is_empty() {
                    if w == Wohin::Haus {
                        let tuer = self.bau(t.haus).map(|b| b.tuer());
                        for i in [a, z] {
                            let m = &mut self.leute[i];
                            (m.haltung, m.tempo, m.seit) = (Haltung::Stehen, 0., 0.);
                            // Inside nobody sees it; outside they stand where they let go.
                            if m.drin.is_some() {
                                m.ort = tuer.unwrap_or(m.ort);
                            }
                            m.plan = [Tun::Tu(Haltung::Stehen, 2., Wirkung::Nichts)].into();
                        }
                        return false;
                    }
                    if w == Wohin::Grab
                        && let Some(g) = t.wen.and_then(|id| self.grab_von(id))
                    {
                        g.tiefe = 1.;
                    }
                    t.weiter(Stufe::Senken(w));
                }
            }
            Stufe::Senken(w) => {
                // The last hand's breadth with small steps, then down.
                let (d, s) = (abstand(t.ort, t.ziel.0), bogen(t.ziel.1 - t.blick));
                if t.hub >= 1. && (d > 0.01 || s.abs() > 0.01) && t.seit < 6. {
                    let alt = [t.ende(0), t.ende(1)];
                    let l = (0.3 * dt).min(d);
                    if d > 0.001 {
                        t.ort = [t.ort[0] + (t.ziel.0[0] - t.ort[0]) * l / d, t.ort[1] + (t.ziel.0[1] - t.ort[1]) * l / d];
                    }
                    drehen(&mut t.blick, t.ziel.1, 0.26 * dt);
                    tempo = [abstand(t.ende(0), alt[0]) / dt, abstand(t.ende(1), alt[1]) / dt];
                    haltung = Haltung::Gehen;
                } else {
                    haltung = Haltung::Ablegen;
                    t.hub = (t.hub - dt / HEBEN).max(0.);
                    if t.hub <= 0. {
                        t.weiter(Stufe::Umbetten(w));
                        let von = if w == Wohin::Toter {
                            self.wer(t.wen.unwrap()).map(|m| if m.bahre.as_ref().is_some_and(|b| b.ursprung == m.ort) { m.bahre.as_ref().unwrap().mitte() } else { m.ort })
                        } else {
                            Some(t.ort)
                        };
                        self.an_den_leib(t, von.unwrap_or(t.ort));
                        self.auflage(t);
                        return true;
                    }
                }
            }
            Stufe::Umbetten(w) => {
                let Some(i) = t.wen.and_then(|id| self.leute.iter().position(|m| m.id == id)) else {
                    self.trage_weiter(t);
                    return true;
                };
                // The path can end a step short of the head or feet, especially off the road.
                // Take that last step together before reaching down.
                if t.seit <= dt {
                    let m = &self.leute[i];
                    let mitte = m.bahre.as_deref().filter(|b| w == Wohin::Toter && m.ort == b.ursprung).map_or(m.ort, Bahre::mitte);
                    let mut bereit = true;
                    for (i, s) in [(a, HOLM), (z, -HOLM)] {
                        let x = &mut self.leute[i];
                        let o = vor(mitte, t.blick, s);
                        let d = abstand(o, x.ort);
                        if d > TEMPO * dt {
                            let k = TEMPO * dt / d;
                            x.ort = [0, 1].map(|j| x.ort[j] + (o[j] - x.ort[j]) * k);
                            x.tempo = TEMPO;
                            x.haltung = Haltung::Gehen;
                            bereit = false;
                        }
                    }
                    if !bereit {
                        t.seit = 0.;
                        return true;
                    }
                }
                let ab = weich((t.seit - 1.2) / 1.2) * SEITE;
                let m = &mut self.leute[i];
                let b = m.bahre.as_mut().unwrap();
                if w == Wohin::Toter {
                    if t.seit <= dt * 1.5 && m.ort == b.ursprung {
                        (m.ort, m.blick) = (b.mitte(), b.blick);
                    }
                    // Straight onto the cloth, wherever exactly it stands.
                    let rest = [t.ort[0] - m.ort[0], t.ort[1] - m.ort[1]];
                    let w = |s: f32| weich((s - 1.2) / 1.2);
                    let k = ((w(t.seit) - w(t.seit - dt)) / (1. - w(t.seit - dt)).max(1e-4)).clamp(0., 1.);
                    m.ort = [m.ort[0] + rest[0] * k, m.ort[1] + rest[1] * k];
                } else {
                    m.ort = [t.ort[0] + t.quer[0] * ab, t.ort[1] + t.quer[1] * ab];
                }
                let auf = weich((t.seit - 0.55) / 0.6) * weich((UMBETTEN - 0.35 - t.seit) / 0.8);
                let grund = if w == Wohin::Toter {
                    LIEGT * weich((t.seit - 1.2) / 1.)
                } else if t.seit < 1.6 {
                    LIEGT
                } else {
                    -0.4 * weich((t.seit - 2.4) / 0.9)
                };
                b.hub = (0.001 + grund + 0.34 * auf) / TRAEGT;
                let mitte = m.ort;
                for (i, s) in [(a, HOLM), (z, -HOLM)] {
                    let x = &mut self.leute[i];
                    (x.ort, x.blick) = (vor(mitte, t.blick, s), if s > 0. { bogen(t.blick + PI) } else { t.blick });
                }
                haltung = Haltung::Heben;
                if t.seit >= UMBETTEN {
                    if w == Wohin::Toter {
                        t.auf = true;
                        self.trage_weiter(t);
                    } else {
                        let id = self.leute[i].id;
                        self.leute[i].fort = true;
                        (t.wen, t.auf) = (None, false);
                        for (k, plan) in self.am_offenen_grab(id, ids).into_iter().enumerate() {
                            self.traeger(ids[k], plan, t.id);
                        }
                        t.weiter(Stufe::Trauern);
                    }
                    self.auflage(t);
                    return true;
                }
            }
            Stufe::Trauern => {
                self.trage_weiter(t);
                return true;
            }
        }
        for (k, i) in [a, z].into_iter().enumerate() {
            let x = &mut self.leute[i];
            if !matches!(t.stufe, Stufe::Umbetten(_)) && t.da {
                (x.ort, x.blick) = (t.ende(k), t.blick);
            }
            x.tempo = tempo[k];
            if x.haltung != haltung {
                (x.haltung, x.seit) = (haltung, 0.);
            }
        }
        self.auflage(t);
        true
    }
    /// Who lies on it goes along.
    fn auflage(&mut self, t: &Trage) {
        if t.auf
            && !matches!(t.stufe, Stufe::Umbetten(_))
            && let Some(m) = t.wen.and_then(|id| self.leute.iter_mut().find(|m| m.id == id))
        {
            (m.ort, m.blick) = (t.ort, bogen(t.blick + if t.um { PI } else { 0. }));
            m.bahre.as_mut().unwrap().hub = t.hoehe() / TRAEGT;
        }
    }
}

#[test]
fn dauerlauf_traeger_gehen_den_letzten_meter() {
    let mut w = Welt::neu(1);
    let mut leute = w.dorf().filter(|m| m.tauglich()).map(|m| m.id).take(3).collect::<Vec<_>>();
    let wen = leute.pop().unwrap();
    let ids = [leute[0], leute[1]];
    let mut t = Trage {
        id: 4488,
        haus: w.bauten[0].id,
        ort: [0., 0.],
        blick: 0.,
        um: false,
        hub: 0.,
        da: true,
        wen: Some(wen),
        auf: false,
        helfer: Some(ids),
        pfad: vec![],
        ziel: ([0.; 2], 0.),
        stufe: Stufe::Umbetten(Wohin::Toter),
        seit: 0.,
        quer: [1., 0.],
    };
    let m = w.leute.iter_mut().find(|m| m.id == wen).unwrap();
    m.ort = [0., Bahre::MITTE];
    m.bahre = Some(Box::new(Bahre { wache: false, ursprung: m.ort, blick: 0., weg: vec![], hub: 0., grab: [0.; 2] }));
    for (id, s) in ids.into_iter().zip([HOLM, -HOLM]) {
        let x = w.leute.iter_mut().find(|m| m.id == id).unwrap();
        x.ort = [1., s];
        x.plan = [Tun::Tu(Haltung::Stehen, 0., Wirkung::Bahre(t.id))].into();
    }
    for _ in 0..20 {
        let vorher = ids.map(|id| w.wer(id).unwrap().ort);
        assert!(w.trage_schritt(&mut t));
        for (id, o) in ids.into_iter().zip(vorher) {
            assert!(abstand(o, w.wer(id).unwrap().ort) < 0.2);
        }
        if t.seit > 0. {
            assert_eq!(w.wer(ids[0]).unwrap().ort, [0., HOLM]);
            return;
        }
    }
    panic!("still waiting");
}
