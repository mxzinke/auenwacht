//! Where the wood actually stands. The destination of a walk is in front of it.
//! Only the sitting animation moves the hips back over the board.
use crate::nachtleben::{STAEMME, STAMMKREIS};
use crate::{
    Art, Bau, Haltung, Mensch, Ort, Welt, Wer, Zierde, abstand,
    fest::{Feier, Festding},
    hof::Zeug,
    leute::Tun,
};
use std::f32::consts::PI;

pub const MARKT: [(f32, f32, f32); 3] = [(8.4, -4.2, -PI * 0.36), (-0.9, -8.75, 0.), (0.7, 8.75, PI)];

/// So many steps held up at the same log, and one steps over it.
pub(crate) const DRUEBER: u8 = 25;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holz {
    Hof,
    Weg,
    Markt,
    Tisch,
    Gasthaus,
    Garten,
    Festplatz,
    Stamm,
    Klotz,
}
#[derive(Clone, Copy, Debug)]
pub struct Bank {
    pub art: Holz,
    pub ort: Ort,
    pub dreh: f32,
    pub oben: f32,
    pub halb: Ort,
    pub bereit: bool,
    pub(crate) zugang: bool,
    achsen: Ort,
}

impl Bank {
    pub fn neu(art: Holz, ort: Ort, dreh: f32, boden: f32) -> Self {
        let (halb, hoehe) = match art {
            Holz::Hof | Holz::Weg => ([0.978, 0.26], 0.518),
            Holz::Markt => ([0.9, 0.21], 0.485),
            Holz::Tisch => ([1.1225, 0.2335], 0.5135),
            Holz::Gasthaus => ([0.95, 0.2335], 0.5135),
            Holz::Garten => ([1., 0.2335], 0.5135),
            Holz::Festplatz => ([0.91, 0.2335], 0.5735),
            Holz::Stamm => ([0.95, 0.276], 0.51),
            Holz::Klotz => ([0.25, 0.25], 0.512),
        };
        let (s, c) = dreh.sin_cos();
        Self { art, ort, dreh, oben: boden + hoehe, halb, bereit: true, zugang: true, achsen: [s, c] }
    }
    pub fn welt(&self, x: f32, z: f32) -> Ort {
        let [s, c] = self.achsen;
        [self.ort[0] + x * c + z * s, self.ort[1] - x * s + z * c]
    }
    pub fn lokal(&self, p: Ort) -> Ort {
        let [s, c] = self.achsen;
        let [x, z] = [p[0] - self.ort[0], p[1] - self.ort[1]];
        [x * c - z * s, x * s + z * c]
    }
    pub fn abstand(&self, p: Ort) -> f32 {
        crate::platz::kasten_abstand([p[0] - self.ort[0], p[1] - self.ort[1]], self.achsen, self.halb).1
    }
    fn nah(&self, p: Ort) -> bool {
        (p[0] - self.ort[0]).abs() < 1.65 && (p[1] - self.ort[1]).abs() < 1.65
    }
    // A seat from an older save may still be 15 cm forward of the centre.
    pub fn platz(&self, p: Ort) -> Option<f32> {
        if !self.bereit || !self.nah(p) {
            return None;
        }
        let [x, z] = self.lokal(p);
        (x.abs() <= self.halb[0] + 0.08 && (-0.12..=0.69).contains(&z)).then(|| if self.art == Holz::Klotz { 0. } else { x.clamp(-self.halb[0] + 0.29, self.halb[0] - 0.29) })
    }
    pub fn stand(&self, x: f32) -> Ort {
        self.welt(x, self.halb[1] + 0.215)
    }
    pub fn sitz(&self, x: f32, wer: Wer, boden: f32, q: f32) -> (Ort, f32) {
        // The feet tuck in before the hips rise (bewegung/alltag.py).
        let weich = |u: f32| {
            let u = u.clamp(0., 1.);
            u * u * (3. - 2. * u)
        };
        let vorwaerts = weich((q - 0.045) / 0.28);
        let auf = weich((q - 0.29) / 0.51);
        // Under the pelvis, measured on the sitting pose (including the tunic).
        let (hoch, vor) = match wer {
            Wer::Mann => (0.403, 0.14),
            Wer::Frau => (0.355, 0.225),
            Wer::Kind => (0.25, 0.182),
        };
        let tiefe = self.halb[1] - 0.25 + vor;
        let y = self.oben - hoch;
        let druck = if wer == Wer::Kind { 0.034 } else { 0.02 };
        let hebt = druck * weich(q / 0.22) * (1. - auf);
        (self.welt(x, tiefe + vorwaerts * (self.halb[1] + 0.215 - tiefe)), y + (boden - y) * auf + hebt)
    }
    /// Only for drawing. The walking path clears the whole bench. Above the knees the
    /// guest has to keep to its front edge, under the overhang of the tavern table.
    pub fn an_der_tischkante(&self, p: Ort) -> Ort {
        if self.art != Holz::Tisch || !self.nah(p) {
            return p;
        }
        let [x, z] = self.lokal(p);
        // zimmerei/dorf: 80.2 cm from the bench to the middle of the table, 42.65 cm of board.
        // Leave the guest almost 15 cm to the rim. Ease out past the end of the board.
        if !(0.23..=0.802).contains(&z) {
            return p;
        }
        let frei = ((x.abs() - 1.085) / 0.26).clamp(0., 1.);
        self.welt(x, 0.23 + frei * (z - 0.23))
    }
    pub fn ausweichen(&self, p: Ort, rand: f32) -> Ort {
        if !self.nah(p) {
            return p;
        }
        let (n, d) = crate::platz::kasten_abstand([p[0] - self.ort[0], p[1] - self.ort[1]], self.achsen, self.halb);
        if d >= rand { p } else { [p[0] + n[0] * (rand - d), p[1] + n[1] * (rand - d)] }
    }
}
// The top of the barrel table has a radius of 76.3 cm. Allow room
// for the torso as well, including on the first frame of an older save.
pub(crate) const TISCHRAND: f32 = 1.04;
fn fasstische(f: Option<&Feier>) -> impl Iterator<Item = Ort> + '_ {
    f.into_iter().flat_map(|f| &f.dinge).filter(|a| a.was == Festding::Tisch && a.stand > 0.).map(|a| a.ort)
}

impl Welt {
    pub fn isst_am_boden(&self, m: &Mensch, nass: bool) -> bool {
        m.fuhre == crate::leute::Fuhre::Hand && self.jahreszeit() != 3 && m.id % 4 != 0 && !nass && !am_fasstisch(self.feier.as_ref(), m.ort)
    }
}
fn am_fasstisch(f: Option<&Feier>, p: Ort) -> bool {
    fasstische(f).any(|o| abstand(o, p) < 1.9)
}
fn freiraum(h: Haltung, f: Option<&Feier>, p: Ort) -> f32 {
    match h {
        Haltung::Essen if !am_fasstisch(f, p) => 0.55,
        Haltung::Tanzen | Haltung::Spielen => 0.38,
        _ => 0.19,
    }
}
fn neben_dem_tisch(f: Option<&Feier>, baenke: &[Bank], p: Ort, vorab: bool) -> Option<(Ort, Ort, bool)> {
    let f = f?;
    let t = f.dinge.iter().find(|a| a.was == Festding::Tisch && (a.stand > 0. || vorab && a.geholt > 0 && !f.baut_ab()) && abstand(a.ort, p) < TISCHRAND)?;
    let o = t.ort;
    // In the narrow gap between table and bench, move round the rim
    // instead of pushing the guest back into the plank.
    let w = (p[0] - o[0]).atan2(p[1] - o[1]);
    for i in 0..24 {
        let a = w + ((i + 1) / 2) as f32 * (PI / 12.).copysign(if i % 2 == 0 { 1. } else { -1. });
        let q = [o[0] + 1.05 * a.sin(), o[1] + 1.05 * a.cos()];
        if baenke.iter().all(|b| b.abstand(q) >= 0.19) && fasstische(Some(f)).all(|t| abstand(t, q) >= TISCHRAND) {
            return Some((q, o, t.stand == 0.));
        }
    }
    None
}
pub fn sitz_am_fest<'a>(holz: &'a [Bank], m: &Mensch, f: Option<&Feier>) -> Option<(&'a Bank, f32)> {
    platz(holz, m.ort).filter(|(b, x)| fasstische(f).all(|o| abstand(o, b.stand(*x)) >= TISCHRAND && abstand(o, b.sitz(*x, m.wer, 0., 0.).0) >= TISCHRAND))
}
pub fn draussen(baenke: &[Bank], mut p: Ort, h: Haltung, f: Option<&Feier>) -> Ort {
    let rand = freiraum(h, f, p);
    for b in baenke {
        p = b.an_der_tischkante(b.ausweichen(p, rand));
    }
    neben_dem_tisch(f, baenke, p, false).map_or(p, |x| x.0)
}
pub fn phase(m: &Mensch, anteil: f32) -> f32 {
    let t = (m.seit - (1. - anteil) * crate::SCHRITT).max(0.);
    let dauer = match m.plan().front() {
        Some(Tun::Tu(h, d, _)) if *h == m.haltung => *d,
        // The last tick removes the action and resets its clock. The posture stays until the next tick.
        _ => return 1.,
    };
    (t / dauer.max(0.01)).min(1.)
}
pub fn sitzend(m: &Mensch) -> bool {
    matches!(m.haltung, Haltung::Sitzen | Haltung::Hinsetzen | Haltung::Aufstehen | Haltung::Naehen | Haltung::Schustern) || m.haltung == Haltung::Essen && m.auf_bank()
}
pub fn platz(baenke: &[Bank], p: Ort) -> Option<(&Bank, f32)> {
    baenke.iter().filter_map(|b| Some((b, b.platz(p)?))).min_by(|a, b| abstand(a.0.ort, p).total_cmp(&abstand(b.0.ort, p)))
}

impl Welt {
    pub fn ebene(&self, ort: Ort, dreh: f32, mass: Ort) -> f32 {
        let [a, b] = mass.map(|m| m * 0.45);
        let (si, c) = dreh.sin_cos();
        [[0., 0.], [a, b], [-a, b], [a, -b], [-a, -b]].iter().map(|[x, z]| self.land.y([ort[0] + x * c + z * si, ort[1] - x * si + z * c]) / 5.).sum::<f32>() + 0.02
    }
    pub fn stamm(&self, o: Ort, w: f32) -> Bank {
        Bank::neu(Holz::Stamm, o, w, self.ebene(o, w, [1.9, 0.56]))
    }
    pub fn marktbaenke(&self, b: &Bau) -> [Bank; 3] {
        let y = self.land.boden_unter(b.art, b.ort, b.dreh) + 0.03;
        MARKT.map(|(x, z, a)| Bank::neu(Holz::Markt, b.welt([x, z]), b.dreh + a, y))
    }
    pub fn feste_baenke(&self) -> &[Bank] {
        self.sitzholz.get_or_init(|| {
            let mut v = vec![];
            let mut dinge = vec![];
            for b in self.bauten.iter().filter(|b| b.fertig() || b.abriss() && b.hof_steht > 0) {
                for s in self.hof_soll(b).into_iter().take(b.hof_steht as usize) {
                    if s.was != Zeug::Bank {
                        dinge.push(s);
                        continue;
                    }

                    let r = s.was.mass()[0] * 0.5;
                    let y = (self.land.y(s.welt([r, 0.])) + self.land.y(s.welt([-r, 0.]))) * 0.5 - 0.02;
                    v.push(Bank { zugang: !b.abriss(), ..Bank::neu(Holz::Hof, s.ort, s.dreh, y) });
                }
                match b.art {
                    Art::Marktplatz => v.extend(self.marktbaenke(b)),
                    Art::Taverne => {
                        let y = self.land.boden_unter(b.art, b.ort, b.dreh);
                        for o in b.tischbaenke() {
                            v.push(Bank::neu(Holz::Tisch, o, b.dreh + PI, y));
                            let (s, c) = b.dreh.sin_cos();
                            v.push(Bank { zugang: false, ..Bank::neu(Holz::Tisch, [o[0] - 1.604 * s, o[1] - 1.604 * c], b.dreh, y) });
                        }
                    }
                    // The two benches of each, as in zimmerei/dorfplatz.rs.
                    Art::Garten | Art::Festplatz => {
                        let y = self.land.boden_unter(b.art, b.ort, b.dreh);
                        let (art, x, z) = if b.art == Art::Garten { (Holz::Garten, 1.25, -1.45) } else { (Holz::Festplatz, 1.85, -2.61) };
                        v.extend([-x, x].map(|x| Bank::neu(art, b.welt([x, z]), b.dreh, y)));
                    }
                    Art::Gaestehaus => {
                        v.push(Bank { zugang: false, ..Bank::neu(Holz::Gasthaus, b.welt([-4.425, 3.27]), b.dreh, self.land.boden_unter(b.art, b.ort, b.dreh) + 0.04) })
                    }
                    _ => {}
                }
            }
            // A loom or a chest may block access to a bench. It is still an obstacle.
            for bank in v.iter_mut().filter(|b| b.art == Holz::Hof && b.zugang) {
                bank.zugang = ![-0.47, 0.47].iter().any(|&x| dinge.iter().any(|d| d.drin(bank.welt(x, 0.3), 0.2)));
            }
            for z in self.zierde().into_iter().filter(|z| z.was == Zierde::Bank) {
                v.push(Bank::neu(Holz::Weg, z.ort, z.dreh, self.ebene(z.ort, z.dreh, [1.956, 0.528])));
            }
            v
        })
    }
    pub fn sitzbaenke(&self) -> Vec<Bank> {
        let mut v = self.feste_baenke().to_vec();
        if let Some(f) = self.feuerstelle() {
            for (lang, p, w) in sitzholz(f.ort, &self.feuersitze()) {
                v.push(if lang { self.stamm(p, w) } else { Bank::neu(Holz::Klotz, p, w, self.ebene(p, w, [0.56, 0.56])) });
            }
        }
        if let Some(f) = &self.feier {
            for a in f.dinge.iter().filter(|a| a.was == Festding::Stamm && a.stand > 0.) {
                let mut b = self.stamm(a.ort, a.dreh);
                b.bereit = a.fertig() && !f.baut_ab();
                v.push(b);
            }
        }
        let mut kreis = |p: Ort, w: f32, r: f32| v.push(self.stamm([p[0] + r * w.sin(), p[1] + r * w.cos()], w + PI));
        if let Some(f) = &self.feuer {
            for w in STAEMME {
                kreis(f.ort, w, STAMMKREIS)
            }
        }
        for o in self.banden.iter().filter(|b| b.lager.is_some() || !b.dieb && self.rastbar(b.start)).map(|b| b.start).chain(self.reste.iter().map(|r| r.ort)) {
            for w in self.lagerstaemme(o) {
                kreis(o, w, crate::kampf::STAMMKREIS)
            }
        }
        v
    }
}
/// What they sit on: a log for two who sit side by side, a log or a block for whoever sits alone. A log (true) or a block, where, and its turn.
/// The wood lies a hand's breadth behind the seat, as at every other fire.
pub fn sitzholz(feuer: Ort, sitze: &[(Ort, f32)]) -> Vec<(bool, Ort, f32)> {
    let hinter = |p: Ort, w: f32| [p[0] - 0.15 * w.sin(), p[1] - 0.15 * w.cos()];
    if sitze.is_empty() {
        return STAEMME.into_iter().map(|w| (true, [feuer[0] + STAMMKREIS * w.sin(), feuer[1] + STAMMKREIS * w.cos()], w + PI)).collect();
    }
    let mut v = vec![];
    let mut k = 0;
    while k < sitze.len() {
        let (p, w) = sitze[k];
        match sitze.get(k + 1) {
            Some(&(q, _)) if abstand(p, q) < 1.3 => {
                let m = [(p[0] + q[0]) * 0.5, (p[1] + q[1]) * 0.5];
                let w = (feuer[0] - m[0]).atan2(feuer[1] - m[1]);
                v.push((true, hinter(m, w), w));
                k += 2;
            }
            _ => {
                v.push((k % 3 == 0, hinter(p, w), w));
                k += 1;
            }
        }
    }
    v
}

impl Welt {
    /// A walk ends in front of the bench. Reserve that point too, including
    /// for the old plans that still specify the middle of the plank.
    pub(crate) fn vor_die_bank(&self, plan: &mut std::collections::VecDeque<Tun>) {
        for i in 0..plan.len() {
            let Tun::Geh(p) = plan[i] else { continue };
            if !matches!(plan.iter().skip(i + 1).find(|t| !matches!(t, Tun::Schau(_))), Some(Tun::Tu(Haltung::Hinsetzen | Haltung::Sitzen, ..))) {
                continue;
            }
            let holz = self.sitzbaenke();
            if let Some((b, x)) = platz(&holz, p) {
                plan[i] = Tun::Geh(b.stand(x));
                if matches!(plan.get(i + 1), Some(Tun::Schau(_))) {
                    plan[i + 1] = Tun::Schau(b.welt(x, 4.));
                }
            }
        }
    }
    /// Even after a shove or a change of plans nobody stands in a plank.
    pub(crate) fn neben_die_bank(&mut self) {
        let holz = self.sitzbaenke();
        let mut besetzt = vec![];
        for m in &mut self.leute {
            if m.drin.is_some() || m.tot().is_some() || m.hoch > 0. || m.bahre.is_some() {
                continue;
            }
            if sitzend(m) {
                if let Some((b, x)) = sitz_am_fest(&holz, m, self.feier.as_ref()) {
                    let p = b.stand(x);
                    if !besetzt.iter().any(|&a| abstand(a, p) < 0.56) {
                        besetzt.push(p);
                        m.ort = p;
                        m.blick = b.dreh;
                        continue;
                    }
                }
                // A log may have gone while the guest was on the way.
                if m.auf_bank() {
                    m.haltung = Haltung::Stehen;
                    while matches!(m.plan().front(), Some(Tun::Tu(Haltung::Hinsetzen | Haltung::Aufstehen | Haltung::Sitzen, _, crate::leute::Wirkung::Nichts))) {
                        m.schritt_erledigt();
                    }
                    // Preserve supper and its effect when only the seat goes.
                    for t in m.schritte_aendern() {
                        match t {
                            Tun::Tu(h @ Haltung::Sitzen, ..) => *h = Haltung::Essen,
                            Tun::Tu(h @ (Haltung::Naehen | Haltung::Schustern), ..) => *h = Haltung::Stehen,
                            Tun::Tu(Haltung::Essen, ..) => {}
                            Tun::Tu(h @ Haltung::Aufstehen, d, _) => {
                                *h = Haltung::Stehen;
                                *d = 0.;
                                break;
                            }
                            _ => break,
                        }
                    }
                    m.seit = 0.;
                }
            }
            let rand = freiraum(m.haltung, self.feier.as_ref(), m.ort);
            let gehalten = m.am_holz();
            let kaempft = m.rotte.is_some() || m.gegner.is_some() || matches!(m.rolle, crate::leute::Rolle::Nachbar(_)) && m.waffe_oder_gabel();
            for b in &holz {
                let p = b.ausweichen(m.ort, rand);
                if p == m.ort {
                    continue;
                }
                // Who is on his way into a fight steps over a log and does not look for the way round it.
                if kaempft && !m.pfad().is_empty() {
                    continue;
                }
                let vorher = m.ort;
                // A walker stepping over a bench is still over the wood just past
                // its centre. Let him finish the step instead of ejecting him at once.
                let weit = abstand(vorher, p);
                let hoechstens = if kaempft {
                    9.
                } else if m.am_holz() > DRUEBER && !m.pfad().is_empty() {
                    0.12
                } else {
                    0.12 + (-b.abstand(vorher)).max(0.)
                };
                m.ort = [0, 1].map(|i| vorher[i] + (p[i] - vorher[i]) * (hoechstens / weit).min(1.));
                let Some(z) = m.pfad().last().copied() else { continue };
                // A waypoint in the wood is reached at its edge. Otherwise
                // go past the nearer end instead of pushing against it.
                if b.abstand(z) < 0.19 {
                    m.ecke_verlegen(p);
                    continue;
                }
                let ([x, y], [u, v]) = (b.lokal(p), b.lokal(z));
                let quer = y * v < 0. && x.abs() < b.halb[0] + 0.18;
                // Straight at the end of it, with the whole length still to go.
                let laengs = y.abs() < b.halb[1] && u * x < 0.;
                if !quer && !laengs {
                    continue;
                }
                // Two and a half seconds at the same log: somebody sits beside the end, or there is no room. Then one steps over it.
                m.an_der_bank();
                if m.am_holz() > DRUEBER {
                    m.ort = vorher;
                    continue;
                }
                // Approach a seat from its own end. The other end may lead straight into a seated neighbour
                // who pushes the walker back behind the bench, round the same two corners again and again.
                let sitz = b.platz(z).filter(|s| *s != 0.);
                if !quer && sitz.is_none() {
                    continue;
                }
                let e = sitz.unwrap_or(x + 0.15 * u);
                let ecke = |e: f32, s: f32| b.welt((b.halb[0] + 0.29).copysign(e), (b.halb[1] + 0.25).copysign(s));
                // Still on his way round this very log: nobody sends him a second time.
                let ecken = [ecke(1., 1.), ecke(1., -1.), ecke(-1., 1.), ecke(-1., -1.)];
                if m.pfad().iter().any(|&o| ecken.iter().any(|&k| abstand(o, k) < 0.05)) {
                    continue;
                }
                // Round both corners of an end: straight from the first to a seat leads back into the wood.
                let wege = [[ecke(e, y), ecke(e, v)], [ecke(-e, y), ecke(-e, v)]];
                let offen = |o: Ort| self.karte.frei(o) && holz.iter().all(|x| x.abstand(o) > 0.19) && fasstische(self.feier.as_ref()).all(|t| abstand(t, o) > TISCHRAND);
                if !quer {
                    // Starting at the opposite end, turn behind the bench before walking along its back.
                    let weg = [ecke(x, -v), ecke(e, -v), ecke(e, v)];
                    if weg.iter().all(|&o| offen(o)) {
                        m.um_das_holz(weg);
                    }
                } else if let Some([hier, dort]) = wege.into_iter().find(|w| w.iter().all(|&o| offen(o))) {
                    m.um_das_holz([hier, dort]);
                }
            }
            if let Some((frei, o, vorab)) = neben_dem_tisch(self.feier.as_ref(), &holz, m.ort, true) {
                // Make room for the barrel while it is still on its side.
                let d = abstand(m.ort, frei);
                if vorab && d > 0.2 {
                    m.ort = [0, 1].map(|i| m.ort[i] + (frei[i] - m.ort[i]) * 0.2 / d);
                } else {
                    m.ort = frei;
                }
                if let Some(z) = m.pfad().last().copied() {
                    if abstand(z, o) < TISCHRAND {
                        m.ecke_verlegen(frei);
                    } else {
                        // Walk round the barrel even on a path straight through its centre.
                        let [x, y] = [frei[0] - o[0], frei[1] - o[1]];
                        // More than a second at the same rim: somebody stands on this side. Then round the other one, and all the way.
                        m.am_fass();
                        let seite = 0.63f32.copysign(y * (z[0] - o[0]) - x * (z[1] - o[1])) * if m.am_holz() > 12 { -1. } else { 1. };
                        let q = [frei[0] + y * seite, frei[1] - x * seite];
                        if self.karte.frei(q) && holz.iter().all(|b| b.abstand(q) > 0.19) {
                            m.zwischenziel(q);
                        }
                    }
                }
            }
            m.am_holz_vorbei(gehalten);
        }
    }
}

#[test]
fn ueber_die_bank_ohne_sprung_auf_der_anderen_seite() {
    let mut w = Welt::neu(5);
    w.stelle_hin(Art::Taverne, [-33., 55.], 2.65);
    let bank = w.sitzbaenke().into_iter().find(|b| b.art == Holz::Tisch).unwrap();
    let m = &mut w.leute[0];
    m.drin = None;
    m.haltung = Haltung::Gehen;
    for _ in 0..30 {
        m.an_der_bank();
    }
    m.pfad_nehmen(vec![bank.welt(0., 2.)]);
    m.ort = bank.welt(0., -0.13);
    for k in 0..3 {
        let vorher = w.leute[0].ort;
        w.leute[0].ort = bank.welt(0., bank.lokal(vorher)[1] + 0.14);
        w.neben_die_bank();
        assert!(abstand(vorher, w.leute[0].ort) < 0.27, "Schritt {k}");
    }
    assert!(bank.abstand(w.leute[0].ort) > 0.18);
}

#[test]
fn der_letzte_takt_an_der_bank_spult_nicht_zurueck() {
    for h in [Haltung::Hinsetzen, Haltung::Aufstehen] {
        let mut m = Mensch::default();
        m.haltung = h;
        m.einplanen([Tun::Tu(h, 1.6, crate::leute::Wirkung::Nichts)]);
        assert_eq!(phase(&m, 1.), 0.);
        m.seit = 0.8;
        assert_eq!(phase(&m, 1.), 0.5);
        m.schritt_erledigt();
        m.seit = 0.;
        assert_eq!(phase(&m, 0.), 1.);
        assert_eq!(phase(&m, 1.), 1.);
    }
}

#[test]
fn am_besetzten_stamm_kommt_man_auf_den_freien_platz() {
    use crate::leute::Wirkung;
    let mut w = Welt::neu(3);
    w.ohne_vorfaelle = true;
    let (g, feuer) = w.land.gebiete.iter().enumerate().find_map(|(i, g)| Some((i, g.lager?))).unwrap();
    w.bande(feuer, 2, Some(g));
    let bank = w.sitzbaenke().into_iter().find(|b| abstand(b.ort, feuer) < 3.).unwrap();
    for x in [-0.56, 0.56] {
        for von in [bank.welt(x, -0.45), bank.welt(1.95f32.copysign(x), 0.25)] {
            let mut w = w.clone();
            let sitzen = Tun::Tu(Haltung::Sitzen, 60., Wirkung::Nichts);
            let mut leute = w.leute.iter_mut().rev();
            let (kommt, sitzt) = (leute.next().unwrap(), leute.next().unwrap());
            (sitzt.ort, sitzt.blick, sitzt.haltung) = (bank.stand(x), bank.dreh, Haltung::Sitzen);
            sitzt.neuer_plan([sitzen.clone()].into());
            // Seen from behind the occupied place, the shorter way round leads straight into the neighbour.
            let ziel = bank.stand(-x);
            (kommt.ort, kommt.blick) = (von, bank.dreh);
            kommt.pfad_nehmen(vec![ziel]);
            kommt.neuer_plan([Tun::Geh(ziel), Tun::Schau(feuer), Tun::Tu(Haltung::Hinsetzen, 1.85, Wirkung::Nichts), sitzen].into());
            let id = kommt.id;
            for _ in 0..200 {
                w.schritt();
            }
            let m = w.wer(id).unwrap();
            assert!(m.haltung == Haltung::Sitzen && abstand(m.ort, ziel) < 0.1, "Von {von:?}: {:?} bei {:?}, Weg {:?}", m.haltung, m.ort, m.pfad());
        }
    }
}

#[test]
fn wer_vom_platz_gerufen_wird_steht_erst_auf() {
    use crate::leute::Wirkung;
    for weg in [Tun::Geh([6., 6.]), Tun::Tu(Haltung::Winken, 2.45, Wirkung::Nichts)] {
        let mut w = Welt::neu(3);
        w.ohne_vorfaelle = true;
        let bank = w.sitzbaenke().into_iter().next().unwrap();
        let id = w.dorf().find(|m| m.tauglich()).unwrap().id;
        let m = w.leute.iter_mut().find(|m| m.id == id).unwrap();
        (m.ort, m.blick, m.haltung) = (bank.stand(0.47), bank.dreh, Haltung::Sitzen);
        m.neuer_plan([Tun::Tu(Haltung::Sitzen, 60., Wirkung::Nichts)].into());
        w.schritt();
        assert!(w.rufe(id, vec![weg]));
        w.schritt();
        assert_eq!(w.wer(id).unwrap().haltung, Haltung::Aufstehen);
    }
}
