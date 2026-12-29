//! The church of the town: the work of a year or two. Paid in parts, built by a lodge of its own, and every part is of use as soon as it stands.
use crate::bauen::{Bau, KLETTERT};
use crate::fest::Anlass;
use crate::leute::{Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use crate::welt::{Stelle, Was};
use crate::wunsch::Rang;
use crate::{Art::*, Ort, Vorrat, Ware, Ware::*, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::VecDeque;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

pub const BAUMEISTER: &str = "Baumeister Lotrecht";
/// The face of a man who has never liked a wall.
pub const MEISTERKOPF: u8 = 211;
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Abschnitt {
    Grundstein,
    Chor,
    Langhaus,
    Turm,
    Dach,
    Glocken,
}
use Abschnitt as A;
/// What the lord answers when the master asks. Every answer shows on the building for ever.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Wahl {
    Weiter,
    /// Dressed stone from far away, or what lies about here.
    GuterStein,
    KrummerStein,
    /// Whose face spits the rain.
    MeinGesicht,
    Vogtgesicht,
    /// One storey more and the roof later, or the roof first.
    HoherTurm,
    ErstDach,
}
/// How the work stands.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Kirchenbau {
    /// Parts that are paid for.
    pub bezahlt: u8,
    pub krumm: bool,
    pub hoch: bool,
    /// 0 nobody's, 1 the master's, 2 the steward's.
    pub gesicht: u8,
    /// Share of the goods of this part the crane has brought up.
    pub oben: f32,
    /// How high the hook hangs, 0 to 1, and what is on it.
    pub hub: f32,
    pub haken: Option<u8>,
    /// What still stands of the scaffold round the part before.
    pub geruest: f32,
    /// Days, counted from one: first stone, last bell, last part.
    pub beginn: u32,
    pub fertig: u32,
    pub zuletzt: u32,
    /// All the thalers it has cost.
    pub gekostet: i32,
    pub wer: Option<u32>,
    pub pilger: Vec<u32>,
    pub kamen: u32,
    pub opfer: i32,
    /// What our own people have put aside for the next part.
    pub kasten: i32,
}
impl Default for Kirchenbau {
    fn default() -> Self {
        Self {
            bezahlt: 1,
            krumm: false,
            hoch: false,
            gesicht: 0,
            oben: 0.,
            hub: 0.,
            haken: None,
            geruest: 0.,
            beginn: 0,
            fertig: 0,
            zuletzt: 0,
            gekostet: 0,
            wer: None,
            pilger: vec![],
            kamen: 0,
            opfer: 0,
            kasten: 0,
        }
    }
}
pub const TEILE: u8 = 6;
/// More the people do not collect: the rest is for the lord to pay.
const HALB: i32 = 200;
/// Metres a second one man in the wheel makes of it.
const ZUG: f32 = 0.11;
const NIEDER: f32 = 0.6;
/// Half a day until the last pole of a scaffold is down.
const ABBAU: f32 = 420.;
/// The rate for the first stone; the master comes for it.
pub const GRUNDSTEIN: i32 = 100;
/// The day of the year on which an imperial town keeps its feast: the last of summer.
pub const REICHSTAG: u32 = crate::kalender::am(8, 24);

/// What the master wants for the next part, and what there is to choose.
pub fn raten(teil: Option<Abschnitt>, stufe: u8) -> Vec<(Wahl, i32)> {
    match teil {
        Some(A::Chor) => vec![(Wahl::GuterStein, 550), (Wahl::KrummerStein, 400)],
        Some(A::Langhaus) => vec![(Wahl::MeinGesicht, 500), (Wahl::Vogtgesicht, 500)],
        // Which of the two comes next is the question itself.
        Some(_) if stufe == 3 => vec![(Wahl::HoherTurm, 600), (Wahl::ErstDach, 300)],
        Some(A::Dach) => vec![(Wahl::Weiter, 300)],
        Some(A::Turm) => vec![(Wahl::Weiter, 450)],
        Some(A::Glocken) => vec![(Wahl::Weiter, 250)],
        _ => vec![],
    }
}
impl Kirchenbau {
    pub(crate) fn neu(tag: u32, fertig: bool) -> Self {
        let k = Self { beginn: tag, gekostet: GRUNDSTEIN, ..Self::default() };
        if fertig { Self { bezahlt: TEILE, fertig: tag, zuletzt: tag, ..k } } else { k }
    }
    pub fn folge(&self) -> [Abschnitt; TEILE as usize] {
        let (a, b) = if self.hoch { (A::Turm, A::Dach) } else { (A::Dach, A::Turm) };
        [A::Grundstein, A::Chor, A::Langhaus, a, b, A::Glocken]
    }
    /// Metres from the ground to where the masons are, `f` of the way through a part.
    pub fn krone(&self, a: Abschnitt, f: f32) -> f32 {
        let stube = if self.hoch { 14.6 } else { 12.8 };
        let (von, bis, zeit) = match a {
            A::Grundstein => (0., 0.3, 0.6),
            A::Chor => (0.3, 6., 0.42),
            A::Langhaus => (0.3, 7.4, 0.42),
            A::Turm => (0.3, stube, 0.66),
            A::Dach => (7.4, 7.5, 0.1),
            A::Glocken => (stube, stube, 1.),
        };
        von + (bis - von) * (f / zeit).clamp(0., 1.)
    }
    /// How high the boards are the masons stand on. Nothing as long as they reach it from the ground.
    pub fn boden(&self, a: Abschnitt, f: f32) -> Option<f32> {
        const LAGE: f32 = 1.95;
        let y = self.krone(a, f);
        match a {
            A::Grundstein | A::Glocken => None,
            A::Dach => Some(6.71),
            // The scaffold goes up the aisles, what is above them they reach from there.
            _ => (y > 1.7).then(|| LAGE * ((y - 1.2) / LAGE).floor().clamp(1., if a == A::Langhaus { 2. } else { 9. }) - 0.07),
        }
    }
    fn posten(&self, a: Abschnitt) -> Vec<(Ware, u16)> {
        match a {
            A::Grundstein => vec![(Stein, 20), (Stamm, 6), (Bretter, 8)],
            // What lies about in the fields fills a wall as well.
            A::Chor => vec![(Stein, if self.krumm { 30 } else { 40 }), (Stamm, 10), (Bretter, 14), (Eisen, 2), (Glas, 8)],
            A::Langhaus => vec![(Stein, if self.krumm { 42 } else { 54 }), (Stamm, 14), (Bretter, 16), (Eisen, 4), (Glas, 12)],
            A::Turm => vec![(Stein, if self.hoch { 78 } else { 58 }), (Stamm, 18), (Bretter, 20), (Eisen, 4), (Glas, 4)],
            A::Dach => vec![(Stamm, 24), (Bretter, 32), (Stein, 10), (Eisen, 4)],
            A::Glocken => vec![(Stamm, 4), (Eisen, 12), (Glas, 6)],
        }
    }
    /// Loads the crane divides a part into. Of bells there are not so many, but they are heavy.
    fn huebe(a: Abschnitt) -> f32 {
        if a == A::Glocken { 9. } else { 20. }
    }
    fn muehe(&self, a: Abschnitt) -> f32 {
        let m = match a {
            A::Grundstein => 2400.,
            A::Chor => 7200.,
            A::Langhaus => 8000.,
            A::Turm => 8600. + if self.hoch { 2000. } else { 0. },
            A::Dach => 5200.,
            A::Glocken => 3200.,
        };
        // Whoever will look down from the eaves for ever does not dawdle.
        if self.gesicht == 1 && !matches!(a, A::Grundstein | A::Chor) { m * 0.88 } else { m }
    }
}
/// Where a mason climbs: the foot of the ladder, his place on the boards, and where he looks. In the frame of the church.
/// He looks along the boards: they are too narrow for the stone he dresses to lie between him and the wall.
pub fn leitern(a: Abschnitt) -> [(Ort, Ort, Ort); 4] {
    let vier = |x: f32, o: f32, z: [f32; 2]| [(1., z[0]), (-1., z[0]), (1., z[1]), (-1., z[1])].map(|(s, z)| ([s * x, z], [s * o, z], [s * o, z + 3.]));
    match a {
        A::Chor => {
            let [a, b, ..] = vier(5., 3.5, [-6.3, -6.3]);
            let rund = |s: f32| ([4.7 * s, -11.1], [3.1 * s, -10.05], [4.75 * s, -7.55]);
            [a, b, rund(1.), rund(-1.)]
        }
        A::Langhaus => vier(8., 6.5, [-2.4, 1.2]),
        A::Dach => vier(8., 3.8, [-2.4, 1.2]),
        // The door stays free, and so do the ladders at both ends of the boards.
        _ => [(-3., -2.3), (-1.6, -1.), (1.6, 0.6), (3., 2.)].map(|(u, o)| ([u, 13.5], [o, 11.95], [o + 3., 11.95])),
    }
}
/// The benches of the masons, the lime pit, and the two treads in the wheel, each with where one looks.
pub const BANKEISEN: [(Ort, Ort); 3] = [([-7., 6.75], [-5., 6.75]), ([-7., 8.15], [-5., 8.15]), ([-7., 9.55], [-5., 9.55])];
pub const KALKGRUBE: Ort = [-5.6, -8.4];
/// Close to the edge, so that the rake reaches into the lime.
const RUEHRT: (Ort, Ort) = ([-5.39, -7.34], KALKGRUBE);
pub const TRITTE: [(Ort, Ort); 2] = [([5.67, 7.3], [5.67, 11.]), ([6.23, 7.3], [6.23, 11.])];

impl Bau {
    /// The part that is being built, or waits for its thalers.
    pub fn abschnitt(&self) -> Option<Abschnitt> {
        self.kirche.as_ref().filter(|_| !self.fertig())?.folge().get(self.stufe as usize).copied()
    }
    /// The part is paid for: the lodge is at work.
    pub fn kirche_baut(&self) -> bool {
        self.abschnitt().is_some() && !self.abriss && self.kirche.as_ref().is_some_and(|k| k.bezahlt > self.stufe)
    }
    /// Is this part of the church done?
    pub fn steht(&self, a: Abschnitt) -> bool {
        self.kirche.as_ref().is_some_and(|k| k.folge()[..self.stufe.min(TEILE) as usize].contains(&a))
    }
    /// The tower stands, or its walls have begun to.
    pub fn im_turm(&self) -> bool {
        self.steht(A::Turm) || self.kirche_baut() && self.abschnitt() == Some(A::Turm)
    }
    /// Choir and more: people pray there, however much is still missing.
    pub fn nutzt(&self) -> bool {
        self.steht(A::Chor)
    }
    /// Has a door one can close behind oneself.
    pub fn nutzbar(&self) -> bool {
        self.steht(A::Langhaus)
    }
    pub(crate) fn kirchenposten(&self) -> Cow<'static, [(Ware, u16)]> {
        match (&self.kirche, self.abschnitt()) {
            (Some(k), Some(a)) if self.kirche_baut() => k.posten(a).into(),
            _ => vec![].into(),
        }
    }
    pub(crate) fn kirchenmuehe(&self) -> f32 {
        self.kirche.as_ref().zip(self.abschnitt()).map_or(1., |(k, a)| k.muehe(a))
    }
    /// How far one can build with what lies up there, not only with what lies here.
    pub fn baubar(&self) -> f32 {
        match &self.kirche {
            Some(_) if self.fertig() => 1.,
            Some(_) if !self.kirche_baut() => self.fortschritt,
            Some(k) if self.stufe > 0 => self.deckel().min(k.oben).max(self.fortschritt),
            _ => self.deckel(),
        }
    }
    /// Something lies at the foot of the crane, or already hangs on it.
    pub fn kran_ruft(&self) -> bool {
        self.stufe > 0
            && self.kirche_baut()
            && self
                .kirche
                .as_ref()
                .zip(self.abschnitt())
                .is_some_and(|(k, a)| k.haken.is_some() || k.oben < 1. && self.deckel() >= (k.oben + 1. / Kirchenbau::huebe(a)).min(1.) - 1e-3)
    }
    /// Which kind of load comes next.
    fn naechste_last(&self) -> u8 {
        let Some((k, a)) = self.kirche.as_ref().zip(self.abschnitt()) else { return 0 };
        let nr = (k.oben * Kirchenbau::huebe(a)).round() as u32;
        if a == A::Glocken {
            return if nr == 3 || nr == 6 { 3 } else { 2 - (nr % 3 == 0) as u8 * 2 };
        }
        let posten = k.posten(a);
        let ganz: u16 = posten.iter().map(|p| p.1).sum();
        let mut bis = k.oben * ganz as f32;
        for (w, n) in posten {
            if bis < n as f32 {
                return match w {
                    Stamm | Bretter => 2,
                    Stein => (nr % 2) as u8,
                    _ => 0,
                };
            }
            bis -= n as f32;
        }
        0
    }
    /// Hands the lodge has room for.
    pub fn stellen(&self) -> usize {
        match self.abschnitt() {
            _ if self.kirche.is_none() => self.art.plan().haende as usize,
            Some(A::Grundstein) if self.kirche_baut() => 10,
            Some(A::Glocken) if self.kirche_baut() => 8,
            Some(_) if self.kirche_baut() => 16,
            _ => 0,
        }
    }
    /// The masons burn their own lime as long as there is a wall to set: where, and how it is turned.
    pub fn kalkgrube(&self) -> Option<(Ort, f32)> {
        (self.kirche.is_some() && self.stufe > 0 && !self.fertig() && !self.abriss).then(|| (self.welt(KALKGRUBE), self.dreh + 0.2))
    }
    /// Walls nobody walks through: the middle, the turn and the size of each box. A church is no box.
    pub fn kaesten(&self) -> Vec<(Ort, f32, Ort)> {
        if self.burg_ohne_mauer() {
            return vec![];
        }
        if let Some(b) = self.burg {
            return b.kaesten(self);
        }
        let Some(_) = self.kirche else { return vec![(self.ort, self.dreh, self.mass())] };
        let mut v = vec![([0., 0.2], [11.6, 9.8]), ([0., -7.6], [6.2, 5.8]), ([-5.55, 8.2], [1.9, 4.7])];
        v.extend(self.im_turm().then_some(([0., 7.7], [6.2, 5.4])));
        v.extend((!self.fertig()).then_some(([5.95, 7.3], [2.2, 3.7])));
        let mut v: Vec<_> = v.into_iter().map(|(o, m)| (self.welt(o), self.dreh, m)).collect();
        // Nobody walks through the lime.
        v.extend(self.kalkgrube().map(|(o, dreh)| (o, dreh, [2.2, 1.6])));
        v
    }
    /// In its walls, not only on its plot.
    pub fn in_der_wand(&self, p: Ort, rand: f32) -> bool {
        if self.kirche.is_none() && self.burg.is_none() || !self.drin(p, rand) {
            return self.drin(p, rand);
        }
        self.kaesten().into_iter().any(|(o, d, m)| {
            let ((s, c), v) = (d.sin_cos(), [p[0] - o[0], p[1] - o[1]]);
            (v[0] * c - v[1] * s).abs() <= m[0] / 2. + rand && (v[0] * s + v[1] * c).abs() <= m[1] / 2. + rand
        })
    }
    /// Where the masons stand on their boards: foot of the ladder, place, and where they look.
    pub fn leitern(&self) -> Vec<(Ort, Ort, Ort)> {
        match self.abschnitt() {
            Some(a) if self.kirche_baut() && !matches!(a, A::Grundstein | A::Glocken) => leitern(a).map(|(a, b, c)| (self.welt(a), self.welt(b), self.welt(c))).into(),
            _ => vec![],
        }
    }
    /// Height of the boards under the masons of this part.
    pub fn kirchenboden(&self) -> Option<f32> {
        let a = self.abschnitt().filter(|_| self.kirche_baut())?;
        self.kirche.as_ref()?.boden(a, self.fortschritt)
    }
    /// How much a church does for the eye, for the mood of everybody.
    pub(crate) fn kirchenglanz(&self) -> f32 {
        let vogt = self.kirche.as_ref().is_some_and(|k| k.gesicht == 2) && self.steht(A::Langhaus);
        [0., 0., 0.03, 0.06, 0.08, 0.1, 0.15][self.stufe.min(TEILE) as usize] + if vogt { 0.03 } else { 0. }
    }
}
fn tu(h: Haltung, t: f32) -> Tun {
    Tun::Tu(h, t, Wirkung::Nichts)
}
impl Welt {
    pub fn kirche(&self) -> Option<&Bau> {
        self.bauten.iter().find(|b| b.kirche.is_some())
    }
    fn kirchenbau(&mut self) -> Option<(&mut Bau, Option<Abschnitt>)> {
        let b = self.bauten.iter_mut().find(|b| b.kirche.is_some())?;
        let a = b.abschnitt();
        Some((b, a))
    }
    /// What the master asks for the next part: every answer with its price. Nothing while he builds.
    pub fn kirchenangebot(&self) -> Vec<(Wahl, i32)> {
        let Some(b) = self.kirche().filter(|b| b.stufe > 0 && !b.kirche_baut() && !b.abriss) else { return vec![] };
        let kasten = b.kirche.as_ref().map_or(0, |k| k.kasten);
        self.kirchenraten().into_iter().map(|(w, n)| (w, (n - kasten).max(0))).collect()
    }
    fn kirchenraten(&self) -> Vec<(Wahl, i32)> {
        self.kirche().map_or(vec![], |b| raten(b.abschnitt(), b.stufe))
    }
    pub(crate) fn kirche_weiter(&mut self, wahl: Wahl) -> Result<(), crate::bauen::Nein> {
        use crate::bauen::Nein;
        let preis = self.kirchenangebot().into_iter().find(|a| a.0 == wahl).ok_or(Nein::Gesperrt)?.1;
        if self.taler < preis {
            return Err(Nein::Taler);
        }
        let ganz = self.kirchenraten().into_iter().find(|a| a.0 == wahl).map_or(preis, |a| a.1);
        self.bucht(crate::kasse::Posten::Bauen, -preis);
        let (b, _) = self.kirchenbau().unwrap();
        let k = b.kirche.as_mut().unwrap();
        match wahl {
            Wahl::KrummerStein => k.krumm = true,
            Wahl::MeinGesicht => k.gesicht = 1,
            Wahl::Vogtgesicht => k.gesicht = 2,
            Wahl::HoherTurm => k.hoch = true,
            _ => {}
        }
        k.bezahlt = b.stufe + 1;
        k.gekostet += ganz;
        k.kasten -= ganz - preis;
        b.ruhe = 0.;
        let turm = b.abschnitt() == Some(A::Turm);
        self.kirche_bestellt();
        if turm {
            // Its walls take the place where the door has been.
            self.hof_geaendert();
        }
        Ok(())
    }
    /// What nobody here makes the master orders himself, as long as it is missing.
    pub(crate) fn kirche_bestellt(&mut self) {
        let Some(b) = self.kirche().filter(|b| b.kirche_baut()) else { return };
        for (w, fehlt) in [Glas, Eisen].map(|w| (w, b.fehlt(w).saturating_sub(self.kommt(b.id, w) + self.bestand(w).min(99) as u16))) {
            let n = &mut self.bestellt[w as usize];
            *n = (*n).max(fehlt);
        }
    }
    /// One part stands. The next one waits for its thalers.
    pub(crate) fn abschnitt_fertig(&mut self, id: u32) {
        let tag = self.tag() + 1;
        let Some(b) = self.bau_mut(id) else { return };
        // All of it is built, so the house itself says it wants for nothing.
        let Some(a) = b.kirche.as_ref().and_then(|k| k.folge().get(b.stufe as usize).copied()) else { return };
        b.stufe += 1;
        b.verbaut = Vorrat::default();
        let ganz = b.stufe >= TEILE;
        b.fortschritt = if ganz { 1. } else { 0. };
        let ort = b.tuer();
        let k = b.kirche.as_mut().unwrap();
        (k.oben, k.hub, k.haken, k.zuletzt) = (0., 0., None, tag);
        k.geruest = if matches!(a, A::Grundstein | A::Glocken) { 0. } else { 1. };
        if ganz {
            k.fertig = tag;
        }
        self.hof_geaendert();
        self.stuempfe_weg();
        self.melde(Was::Kirche(a), ort);
        // A stone laid with music, and bells that ring for the first time.
        if a == A::Grundstein || ganz {
            self.feste_feiern(if ganz { Anlass::Kirchweihe } else { Anlass::Grundstein });
        }
        if ganz {
            self.herren_staunen();
        }
    }
    /// Ten times a second: the hook comes down, the old scaffold as well.
    pub(crate) fn kirche_schritt(&mut self, dt: f32) {
        let tags = self.arbeitszeit();
        let Some((b, a)) = self.kirchenbau() else { return };
        let (f, k) = (b.fortschritt, b.kirche.as_mut().unwrap());
        if k.geruest > 0. && tags {
            k.geruest = (k.geruest - dt / ABBAU).max(0.);
        }
        if k.haken.is_none() && k.hub > 0. {
            let hoch = a.map_or(6., |a| k.krone(a, f)).max(1.5);
            k.hub = (k.hub - NIEDER * dt / hoch).max(0.);
        }
    }
    /// One more second of one man in the wheel. True when there is nothing left to lift.
    pub(crate) fn treten(&mut self, id: u32, dt: f32) -> bool {
        let Some(b) = self.bau_mut(id) else { return true };
        let (ruft, last, f, a) = (b.kran_ruft(), b.naechste_last(), b.fortschritt, b.abschnitt());
        b.ruhe = 0.;
        let (Some(k), Some(a)) = (b.kirche.as_mut(), a) else { return true };
        if k.haken.is_none() {
            if k.hub <= 0. && ruft {
                k.haken = Some(last);
            }
            return !ruft && k.hub <= 0.;
        }
        k.hub += ZUG * dt / k.krone(a, f).max(1.5);
        if k.hub >= 1. {
            (k.hub, k.haken, k.oben) = (1., None, (k.oben + 1. / Kirchenbau::huebe(a)).min(1.));
            if k.oben > 1. - 0.5 / Kirchenbau::huebe(a) {
                k.oben = 1.;
            }
        }
        false
    }
    /// A day in the lodge: the wheel first, then what is missing here, then stone on stone.
    pub(crate) fn kirchentag(&mut self, m: &Mensch, b: &Bau, p: &mut VecDeque<Tun>) -> bool {
        if !b.kirche_baut() {
            return false;
        }
        let id = b.id;
        if let Some(i) = self.zu_roden(b).find(|&i| !self.belegt(i as u32)) {
            return self.faelle(m, i, 24., p);
        }
        if self.zu_roden(b).next().is_some() {
            return false;
        }
        let zahl = |f: &dyn Fn(&Wirkung) -> bool| self.leute.iter().filter(|x| x.id != m.id && x.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, w) if f(w)))).count();
        let platz = |(o, z): (Ort, Ort)| (b.welt(o), b.welt(z));
        let hin = |p: &mut VecDeque<Tun>, (o, z): (Ort, Ort)| p.extend([Tun::Geh(o), Tun::Schau(z)]);
        let frei = |o: Ort| self.frei_fuer(m.id, o);
        if b.kran_ruft()
            && zahl(&|w| *w == Wirkung::Treten(id)) < 2
            && let Some(o) = TRITTE.map(platz).into_iter().find(|o| frei(o.0))
        {
            hin(p, o);
            p.push_back(Tun::Tu(Haltung::Gehen, 26. + (m.id % 7) as f32, Wirkung::Treten(id)));
            return true;
        }
        let baut = zahl(&|w| *w == Wirkung::Bauen(id));
        let bereit = b.fortschritt < b.baubar() - if baut == 0 { 0. } else { 1e-3 };
        let traegt = zahl(&|w| matches!(w, Wirkung::Gib(Stelle::Bau(x), ..) if *x == id));
        let viele = self.haende(id);
        if !bereit || traegt * 3 < viele {
            for &(w, _) in b.posten().iter() {
                let fehlt = b.fehlt(w).saturating_sub(self.kommt(id, w));
                if fehlt > 0
                    && let Some((s, ort, da)) = self.quelle(b.ort, w, 1, Some(id))
                {
                    let n = da.min(fehlt).min(w.last());
                    self.hole(p, s, ort, w, n);
                    self.bringe(p, id, w, n);
                    return true;
                }
            }
        }
        let steine = b.lager[Stein] > 0 || b.verbaut[Stein] > 0;
        if !bereit {
            // Nothing to set, but always something to dress.
            let Some(o) = BANKEISEN.map(platz).into_iter().find(|o| frei(o.0)).filter(|_| steine) else { return false };
            hin(p, o);
            p.push_back(tu(Haltung::Haemmern, 22.));
            return true;
        }
        let dauer = 18. + (m.id % 9) as f32;
        let werk = Wirkung::Bauen(id);
        // Two dress stones for every one who sets them, and one stirs.
        let am_stein = BANKEISEN.map(platz).into_iter().filter(|o| !frei(o.0)).count();
        if steine
            && am_stein < (1 + baut).min(3)
            && let Some(o) = BANKEISEN.map(platz).into_iter().find(|o| frei(o.0))
        {
            hin(p, o);
            p.push_back(Tun::Tu(Haltung::Haemmern, dauer, werk));
            return true;
        }
        if b.stufe > 0 && b.abschnitt() != Some(A::Dach) && b.abschnitt() != Some(A::Glocken) && frei(platz(RUEHRT).0) {
            hin(p, platz(RUEHRT));
            p.push_back(Tun::Tu(Haltung::Kneten, dauer, werk));
            return true;
        }
        if b.abschnitt() == Some(A::Grundstein) {
            return baut < 9 && self.baue(m, b, p, werk);
        }
        if b.abschnitt() == Some(A::Glocken) {
            // Up in the tower, behind the door.
            p.extend([Tun::Geh(b.tuer()), Tun::Schau(b.ort), Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(id)), Tun::Tu(Haltung::Haemmern, 40., werk)]);
            return true;
        }
        let auf = b.leitern().into_iter().find(|l| frei(l.0));
        if let Some((fuss, platz, wand)) = auf {
            let Some(boden) = b.kirchenboden() else {
                // The first courses are laid from the ground.
                p.extend([Tun::Geh(if frei(platz) { platz } else { fuss }), Tun::Schau(wand), Tun::Tu(Haltung::Haemmern, dauer, werk)]);
                return true;
            };
            let zeit = (boden.hypot(1.) + abstand(fuss, platz)) / KLETTERT;
            p.extend([Tun::Geh(fuss), Tun::Schau(platz), tu(Haltung::Steigen, zeit), Tun::Tu(Haltung::Decken, 45. + dauer, werk), tu(Haltung::Absteigen, zeit)]);
            return true;
        }
        false
    }
    /// Once an hour: the master is there as long as he is needed, and strangers come to look and to give.
    pub(crate) fn kirche_stunde(&mut self, h: u32) {
        let Some(b) = self.kirche() else { return };
        // For one that comes down again he is needed no more than for one that is done.
        let (id, stufe, fertig, k) = (b.id, b.stufe, b.fertig() || b.abriss, b.kirche.clone().unwrap());
        self.kirche_bestellt();
        let da = |w: &Welt, id: u32| w.leute.iter().any(|m| m.id == id && m.tot.is_none() && !m.fort);
        if !fertig && (7..18).contains(&h) && k.wer.is_none_or(|w| !da(self, w)) {
            let von = self.eingang();
            let wer = self.mensch(BAUMEISTER, Wer::Mann, 0, Rolle::Fremder, von, MEISTERKOPF);
            self.bau_mut(id).unwrap().kirche.as_mut().unwrap().wer = Some(wer);
        }
        // Who is content has something left over for it, one house after the other.
        if h == 18 && !fertig && stufe > 0 {
            let tag = self.tag() as usize;
            let gibt = self.haushalte.iter().enumerate().filter(|(i, x)| (i + tag) % 3 == 0 && x.haus.is_some() && x.laune > 0.2).count() as i32;
            let k = self.bau_mut(id).unwrap().kirche.as_mut().unwrap();
            k.kasten = (k.kasten + gibt).min(HALB);
        }
        let mut pilger = k.pilger;
        pilger.retain(|&p| da(self, p));
        if stufe >= 2 && (8..15).contains(&h) && !self.alarm() && self.jahreszeit() != 3 {
            let feiertag = self.reichstag();
            // The higher the tower, the further off they see it. And a crooked choir is a thing one has to have seen.
            let am_tag = [0., 0., 1., 1.5, 2., 2.5, 5.][stufe as usize] + k.krumm as u8 as f32 * 0.5 + (k.hoch && stufe > 3) as u8 as f32 + if feiertag { 6. } else { 0. };
            if pilger.len() < 6 && self.zufall.zahl() < am_tag / 7. {
                let von = self.eingang();
                let frau = self.zufall.zahl() < 0.5;
                let wer = self.mensch(if frau { "Pilgerin" } else { "Pilger" }, if frau { Wer::Frau } else { Wer::Mann }, 0, Rolle::Fremder, von, 61 + (self.naechste % 7) as u8);
                pilger.push(wer);
            }
        }
        self.bau_mut(id).unwrap().kirche.as_mut().unwrap().pilger = pilger;
        if h == 9 && self.reichstag() {
            self.feste_feiern(Anlass::Reichstag);
            let ort = self.bauten[0].tuer();
            self.melde(Was::Reichstag, ort);
        }
    }
    /// Once a year an imperial town celebrates that it is one.
    pub fn reichstag(&self) -> bool {
        self.rang >= Rang::Reichsstadt && self.im_jahr() == REICHSTAG
    }
    /// What the master and the pilgrims do.
    pub(crate) fn kirchengast_plan(&mut self, m: &Mensch) -> Option<VecDeque<Tun>> {
        let b = self.kirche()?.clone();
        let k = b.kirche.as_ref()?;
        let h = self.stunde();
        let mut p = VecDeque::new();
        if k.wer == Some(m.id) {
            if b.fertig() {
                // One look back, longer than any other.
                let weit = b.welt([4., 20.]);
                if abstand(m.ort, b.tuer()) > 14. {
                    return None;
                }
                p.extend([
                    Tun::Geh(self.karte.nah_ort(weit).unwrap_or(weit)),
                    Tun::Schau(b.ort),
                    tu(Haltung::Staunen, 5.),
                    tu(Haltung::Verbeugen, 2.4),
                    Tun::Geh(self.eingang()),
                    Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Fort),
                ]);
                return Some(p);
            }
            if !(6.3..20.).contains(&h) {
                let bett =
                    self.bauten.iter().find(|b| b.fertig() && b.art == Gaestekammer).or(self.bauten.iter().find(|b| b.fertig() && b.art == Taverne)).unwrap_or(&self.bauten[0]);
                if m.drin.is_none() {
                    p.extend([Tun::Geh(bett.tuer()), Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(bett.id))]);
                }
                p.push_back(Tun::Bis(Haltung::Liegen, 6.4));
                return Some(p);
            }
            if !b.kirche_baut() {
                // He stands where the lord has to pass, and waits for an answer.
                let burg = &self.bauten[0];
                let l = burg.art.plan().mass[1] / 2.;
                let (o, z) = (burg.welt([-4.6, l + 2.8]), burg.welt([0., l]));
                if abstand(m.ort, o) > 1.2 {
                    p.push_back(Tun::Geh(o));
                }
                let was = [Haltung::Winken, Haltung::Stehen, Haltung::Zeigen, Haltung::Reden][self.zufall.unter(4)];
                p.extend([Tun::Schau(z), tu(was, 4. + self.zufall.zwischen(0., 3.))]);
                return Some(p);
            }
            // From one corner to the other, and nowhere is it straight enough.
            let orte = [[-3.2, 12.6], [3.4, 14.6], [9., 4.], [8.9, -5.], [2., -13.], [-8.8, -5.], [-9., 5.5]];
            let o = b.welt(orte[self.zufall.unter(orte.len())]);
            let o = self.karte.nah_ort(o).unwrap_or(o);
            let was = [Haltung::Zeigen, Haltung::Suchen, Haltung::Rufen, Haltung::Zeigen, Haltung::Staunen, Haltung::Reden][self.zufall.unter(6)];
            p.extend([Tun::Geh(o), Tun::Schau(b.ort), tu(was, if was == Haltung::Rufen { 1.8 } else { 6. }), tu(Haltung::Stehen, 3.)]);
            return Some(p);
        }
        if !k.pilger.contains(&m.id) {
            return None;
        }
        let w = self.zufall.zwischen(-2.4, 2.4);
        let vor = b.welt([w, if b.im_turm() { 14.8 } else { 9.6 }]);
        p.extend([
            Tun::Geh(vor),
            Tun::Schau(b.ort),
            tu(Haltung::Staunen, 5.),
            tu(Haltung::Zeigen, 3.),
            tu(Haltung::Verbeugen, 2.4),
            Tun::Tu(Haltung::Kaufen, 2., Wirkung::Opfer(b.id)),
        ]);
        if b.steht(A::Langhaus) && b.steht(A::Dach) {
            p.extend([Tun::Geh(b.tuer()), Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(b.id)), tu(Haltung::Stehen, 40.)]);
        }
        Some(p)
    }
    /// A coin into the box at the door, more when there is more to see.
    pub(crate) fn opfer(&mut self, id: u32, wer: u32) {
        let gabe = 2 + self.zufall.unter(3) as i32;
        let Some(b) = self.bau_mut(id) else { return };
        let (gabe, ort) = (gabe + b.stufe as i32 / 2, b.tuer());
        let Some(k) = b.kirche.as_mut() else { return };
        k.pilger.retain(|p| *p != wer);
        k.kamen += 1;
        k.opfer += gabe;
        let erster = k.kamen == 1;
        self.bucht(crate::kasse::Posten::Dank, gabe);
        if erster {
            self.melde(Was::Pilger(gabe), ort);
        }
    }
    /// The big bells: at six, at noon and at six again, and long when robbers come.
    pub fn laeutet(&self) -> bool {
        let steht = self.kirche().is_some_and(|b| b.fertig());
        let h = self.stunde();
        let kurz = |t: f32| (t..t + 0.5).contains(&h);
        steht && (kurz(6.) || kurz(12.) || kurz(18.) || self.banden.iter().any(|b| b.stuermt()) || self.reichstag() && (9. ..10.).contains(&h))
    }
    /// Good places for so big a thing: near the market, but it may be further off.
    pub fn kirchenplaetze(&self) -> Vec<(Ort, f32)> {
        let m = self.bauten.iter().find(|b| b.art == Marktplatz && b.fertig()).unwrap_or(&self.bauten[0]).ort;
        let mut v: Vec<(Ort, f32)> = vec![];
        // Its door towards the market if it can be, and inside the wall if there is room.
        let richtungen = [0., FRAC_PI_4, -FRAC_PI_4, FRAC_PI_2, -FRAC_PI_2, 3. * FRAC_PI_4, -3. * FRAC_PI_4, PI];
        for drinnen in [true, false] {
            if drinnen && !self.ring.zu {
                continue;
            }
            for k in 0..1500 {
                let (w, r) = (k as f32 * 2.399, 16. + (k as f32).sqrt() * 2.6);
                let o = [m[0] + r * w.sin(), m[1] + r * w.cos()];
                if drinnen && !self.drinnen(o) || v.iter().any(|p| abstand(p.0, o) < 14.) {
                    continue;
                }
                let zum_markt = (m[0] - o[0]).atan2(m[1] - o[1]);
                if let Some(d) = richtungen.map(|d| zum_markt + d).into_iter().find(|d| self.pruefe(Stadtkirche, o, *d).is_ok()) {
                    v.push((o, d));
                    if v.len() == 4 {
                        return v;
                    }
                }
            }
        }
        v
    }
    /// No room anywhere: what would have to go so that it fits after all, the least there is, and where it would stand then.
    /// A field before a house, and never the wall, the castle or what the town is proud of.
    pub fn kirche_im_weg(&self) -> Option<(Vec<u32>, (Ort, f32))> {
        let wert = |b: &Bau| match b.art {
            _ if b.abriss || self.wird_abgerissen(b.id) => 0,
            Acker | Weide => 2,
            Wohnhaus => 5,
            a if a.reihe() || a.wehr() || a.vorhaben() || a.burgteil() => 99,
            Burg | Vorposten | Marktplatz | Steinbruch | Stollen | Lager => 99,
            _ => 7,
        };
        let m = self.bauten.iter().find(|b| b.art == Marktplatz && b.fertig()).unwrap_or(&self.bauten[0]).ort;
        let [w, t] = Stadtkirche.plan().mass.map(|x| x / 2. + 1.2);
        let mut v: Vec<(f32, Vec<u32>, Ort, f32)> = vec![];
        for k in 0..6000 {
            let (a, r) = (k as f32 * 2.399, 16. + (k as f32).sqrt() * 2.6);
            let o = [m[0] + r * a.sin(), m[1] + r * a.cos()];
            let unser = |p: Ort| self.land.feld(p).is_some() && self.land.gebiete[self.land.gebiet(p)].eigen;
            if !unser(o) {
                continue;
            }
            let zum_markt = (m[0] - o[0]).atan2(m[1] - o[1]);
            for dreh in [0., FRAC_PI_4, -FRAC_PI_4, FRAC_PI_2].map(|d| zum_markt + d) {
                let probe = Bau { ort: o, dreh, ..self.leer(Stadtkirche) };
                let punkte = || (0..35).map(|i| probe.welt([w * ((i % 5) as f32 / 2. - 1.), t * ((i / 5) as f32 / 3. - 1.)]));
                let (tief, hoch) = punkte().map(|p| self.land.y(p)).fold((f32::MAX, f32::MIN), |(a, b), y| (a.min(y), b.max(y)));
                if tief < 0.2 || hoch - tief > 4.5 || !punkte().all(unser) {
                    continue;
                }
                let stoert: Vec<&Bau> =
                    self.bauten.iter().filter(|b| abstand(b.ort, o) < 40. && (b.dach_zu_nah(&probe) || punkte().any(|p| b.drin(p, 0.) || b.im_garten(p, 0.3)))).collect();
                let preis: u32 = stoert.iter().map(|b| wert(b)).sum();
                if preis < 20 {
                    v.push((preis as f32 + r / 60., stoert.iter().map(|b| b.id).collect(), o, dreh));
                }
            }
        }
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        // The first ones that hold when the houses are really gone.
        v.into_iter().take(60).find_map(|(_, ids, o, dreh)| {
            let mut leer = self.clone();
            let fort: Vec<u32> = ids.iter().flat_map(|&i| self.mit_anbauten(i)).collect();
            leer.bauten.retain(|b| !fort.contains(&b.id));
            (!ids.is_empty() && leer.pruefe(Stadtkirche, o, dreh).is_ok()).then_some((ids, (o, dreh)))
        })
    }
}
