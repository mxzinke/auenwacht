//! What a story speaks of is there to be seen: the beasts and things in it, where they come from and where they go.
//! Nothing appears before somebody's eyes. Beasts walk in from the wood or out of a door, things come in a hand.
use crate::hof::PLATZ;
use crate::klein::{KLEIN, Wo};
use crate::leute::{Haltung, Mensch, Tun, Wirkung};
use crate::vorfall::{Sache, Vorfall};
use crate::{Ort, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::f32::consts::{FRAC_PI_2, PI};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Zutat {
    // Those that walk
    Fuchs,
    Schwein,
    Schaf,
    Hund,
    Katze,
    Hahn,
    Huhn,
    Kraehe,
    Igel,
    Maus,
    Frosch,
    Bienen,
    Gluehwurm,
    // Things
    Rennbrett,
    Ei,
    Schuh,
    Muetze,
    Hut,
    Leiter,
    Trog,
    Napf,
    Laib,
    Muenze,
    Klotz,
    Holzvogt,
    Holzmann,
    Kaese,
    Riesenkohl,
    Kohl,
    Eimer,
    Apfel,
    Schemel,
    /// The second one, with four legs.
    Schemel4,
    Schneemann,
    Schneekopf,
    Schneeball,
    Topf,
    Topfhut,
    Federtopf,
    Deckel,
    Loch,
    Pfuetze,
    Brief,
    Buchseite,
    Band,
    Fisch,
    Brett,
    Brettchen,
    Loeffel,
    Steinkopf,
    Knochen,
    Zuber,
    Hemd,
    /// The glow-worm in it is one of the walkers.
    Glas,
    Socke,
    Kissen,
    Zaun,
    Axt,
    Hammer,
    Faden,
    /// Drawn with a stick: nothing yet, a tree, a fish, a house.
    Plan,
    Planbaum,
    Planfisch,
    Planhaus,
    /// The moon in the water of the well.
    Mond,
    Blasen,
    Muenztopf,
    Riesenloeffel,
}
use Zutat::*;
impl Zutat {
    pub fn lebt(self) -> bool {
        self as u8 <= Gluehwurm as u8
    }
    pub fn fliegt(self) -> bool {
        matches!(self, Kraehe | Bienen | Gluehwurm)
    }
    /// Metres a second, at ease and in a hurry.
    fn tempo(self) -> [f32; 2] {
        match self {
            Fuchs => [0.7, 2.9],
            Hund => [0.8, 3.2],
            Schwein => [0.7, 1.5],
            Schaf => [0.7, 1.6],
            Katze => [0.45, 1.2],
            Hahn | Huhn => [0.45, 1.5],
            Igel => [0.28, 0.6],
            Maus => [0.7, 1.9],
            Frosch => [0.5, 0.9],
            _ => [1.6, 3.4],
        }
    }
    /// Fits a pocket: nobody has to go home for it.
    fn klein(self) -> bool {
        matches!(
            self,
            Ei | Schuh
                | Hemd
                | Kaese
                | Muenze
                | Brief
                | Buchseite
                | Band
                | Loeffel
                | Knochen
                | Socke
                | Glas
                | Schneeball
                | Hut
                | Muetze
                | Apfel
                | Fisch
                | Brettchen
                | Laib
                | Faden
                | Deckel
        )
    }
    /// Stays till everybody sleeps, then the weather has it.
    fn bleibt(self) -> bool {
        matches!(self, Schneemann | Schneekopf | Loch | Zaun | Pfuetze | Steinkopf | Brief | Plan | Planbaum | Planfisch | Planhaus)
    }
    /// Seconds until something that grows has its size.
    fn waechst(self) -> f32 {
        match self {
            Riesenkohl => 26.,
            Schneemann | Pfuetze => 22.,
            Loch | Zaun => 9.,
            Schemel | Schemel4 | Holzvogt | Holzmann => 1.2,
            Steinkopf | Plan => 12.,
            _ => 3.,
        }
    }
}
/// What it does while nobody has a hand on it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Regung {
    #[default]
    Ruht,
    Frisst,
    /// The fox, over his page.
    Liest,
    /// Crows, barks, croaks, grunts.
    Ruft,
    Sitzt,
    /// The hedgehog.
    Rollt,
    /// Turns its back on everybody.
    Schmollt,
    /// The snails are off.
    Rennt,
    /// Out of the water and in again.
    Springt,
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Bei {
    Boden,
    Hand(u32),
    Kopf(u32),
    /// On the head of another one of the cast, or in its mouth.
    Auf(u32),
}
/// Through the air.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Flug {
    pub von: [f32; 3],
    pub nach: [f32; 3],
    pub seit: f32,
    pub dauer: f32,
    pub bogen: f32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Requisit {
    pub id: u32,
    pub was: Zutat,
    /// Which story or scene, and which in its cast.
    pub nr: u32,
    pub i: u8,
    pub ort: Ort,
    /// Above the ground.
    pub hoch: f32,
    pub blick: f32,
    pub tempo: f32,
    pub bei: Bei,
    pub regung: Regung,
    /// Seconds since that began.
    pub seit: f32,
    /// Grown so far, and how far it shall.
    pub gross: f32,
    soll: f32,
    pub flug: Option<Flug>,
    /// The rest of the way, the next corner last.
    weg: Vec<Ort>,
    eilt: bool,
    folgt: Option<u32>,
    /// Where it came from and goes back to.
    heim: Ort,
    /// Gone once it is there.
    geht: bool,
    /// Who looks after it.
    wessen: u32,
    fort: bool,
    /// When somebody last was sent to put it away.
    gerufen: f64,
    /// Where it settles after the flight.
    danach: Option<Bei>,
    /// How far each of the two snails is.
    pub lauf: [f32; 2],
    /// Which of them wins.
    pub sieger: u8,
}
/// Where it comes from.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Her {
    /// In the pocket, or in the hand all along.
    Hand,
    /// Fetched from home before the story begins.
    Heim,
    /// Out of the door of the first, or of the other one, of the castle or of the nearest house.
    Stall,
    Stall2,
    Vogt,
    Hof,
    /// From behind it.
    Hinten,
    Wald,
    /// Up out of the well.
    Tiefe,
    /// Grows where it is, slowly.
    Da,
}
/// Where it is while everybody waits for the answer.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Platz {
    Hand,
    Hand2,
    Kopf,
    Kopf2,
    /// So far away, and so far round from where the first one looks.
    Vorn(f32, f32),
    /// At the heels of the first one.
    Mit,
    /// On the way to the wood.
    Fern(f32),
    /// On the rim of the well, so far round.
    Rand(f32),
    Auf(u8),
    /// Up in the nearest tree.
    Baum,
    /// Out on the water.
    Wasser,
    /// At the scarecrow, so far round.
    Scheuche(f32),
    /// Down in the well.
    Brunnen,
    /// Between a head and the door.
    Tuer,
}
#[derive(Clone, Copy, Debug)]
pub struct Auftritt {
    pub was: Zutat,
    pub her: Her,
    pub platz: Platz,
    pub regung: Regung,
    /// Only comes with an answer.
    pub spaeter: bool,
}
/// What becomes of it at the end of a gesture.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Akt {
    /// Into the hand, out of the pocket if it was nowhere yet.
    Nimm,
    Leg,
    /// Into the hand of the other one.
    Gib,
    Kopf,
    Kopf2,
    Auf(u8),
    /// Eaten, burnt, or left inside.
    Fort,
    /// Home, as fast as it can, or at ease.
    Flieht,
    Geht,
    Folgt,
    Zum(Ziel),
    /// Goes there for good.
    Ab(Ziel),
    /// Out of the hand and off to there.
    Huepf(Ziel),
    /// Its turn has come: from where it lives to where it belongs.
    Kommt,
    Wird(Zutat),
    Tut(Regung),
    /// Begins to be there, bit by bit.
    Waechst,
    Dreh,
    Wirf(Ziel),
    /// Out of a window, at this one.
    Trifft,
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Ziel {
    /// The other one, or the first.
    Ihm,
    Ich,
    Brunnen,
    Burg,
    Wald,
    See,
    Tuer,
    Drueben,
    Lager,
    /// Another one of the cast.
    Ding(u8),
}
/// How high the rim of the well is, and how far from its middle.
const RAND: [f32; 2] = [0.98, 0.95];
/// In what direction one of its two posts stands, the other one across.
const PFOSTEN: f32 = 1.97;

const fn x(was: Zutat, her: Her, platz: Platz, regung: Regung) -> Auftritt {
    Auftritt { was, her, platz, regung, spaeter: false }
}
const fn dann(was: Zutat, her: Her, platz: Platz, regung: Regung) -> Auftritt {
    Auftritt { spaeter: true, ..x(was, her, platz, regung) }
}
/// Everybody and everything one has to see while this story is told.
pub fn besetzung(was: Sache, fassung: u8) -> &'static [Auftritt] {
    use Regung::*;
    match (was, fassung) {
        (Sache::Klein(k), _) => KLEIN.get(k as usize).map_or(&[], |k| k.dinge),
        (Sache::Verlaufen, 0) => const { &[x(Hund, Her::Stall, Platz::Mit, Sitzt)] },
        (Sache::Fund, _) => const { &[x(Loch, Her::Da, Platz::Vorn(0.85, 0.), Ruht), x(Muenztopf, Her::Da, Platz::Vorn(0.6, 0.9), Ruht)] },
        (Sache::Hochzeit, 1) => const { &[x(Fisch, Her::Hand, Platz::Hand, Ruht)] },
        (Sache::Nachtsuche, 2) => const { &[dann(Schaf, Her::Hinten, Platz::Vorn(1.6, 0.), Ruht)] },
        (Sache::Zecher, 2) => const { &[dann(Schuh, Her::Hof, Platz::Vorn(1., 0.), Ruht)] },
        (Sache::Morgenplan, 4) => const { &[x(Plan, Her::Da, Platz::Vorn(0.95, 0.), Ruht)] },
        (Sache::Raschelt, 0 | 3) => const { &[dann(Fuchs, Her::Hof, Platz::Vorn(0.5, 0.), Ruht), dann(Laib, Her::Hand, Platz::Auf(0), Ruht)] },
        (Sache::Raschelt, 1) => const { &[dann(Igel, Her::Hof, Platz::Vorn(1.2, 0.), Rollt)] },
        (Sache::Raschelt, 4) => const { &[dann(Igel, Her::Hof, Platz::Vorn(1.2, 0.), Rollt), x(Kohl, Her::Hand, Platz::Hand, Ruht)] },
        (Sache::Einkauf, 1) => const { &[x(Hut, Her::Hand, Platz::Kopf, Ruht)] },
        (Sache::Hahn, _) => const { &[x(Zutat::Hahn, Her::Stall2, Platz::Vorn(2.2, 0.8), Ruft)] },
        _ => &[],
    }
}
/// The same for a scene of the night.
pub fn szenenbild(nr: u8, fassung: u8) -> &'static [Auftritt] {
    match (nr, fassung) {
        (crate::szene::AUFRUF, 3) => const { &[x(Axt, Her::Hand, Platz::Hand, Regung::Ruht)] },
        (crate::szene::AUFRUF, 4) => const { &[x(Topf, Her::Hand, Platz::Hand, Regung::Ruht)] },
        (crate::szene::AUFRUF, 5) => const { &[x(Leiter, Her::Hand, Platz::Hand, Regung::Ruht)] },
        (crate::szene::AUFRUF, 8) => const { &[x(Hammer, Her::Hand, Platz::Hand, Regung::Ruht)] },
        _ => crate::szene::BILDER.get(nr as usize).map_or(&[], |b| b.dinge),
    }
}
/// Numbers above this belong to scenes, which have none of their own.
const SZENEN: u32 = 1 << 31;

impl Welt {
    /// Everything one has to see for this story, as it is now.
    pub fn requisiten_von(&self, nr: u32) -> impl Iterator<Item = &Requisit> {
        self.requisiten.iter().filter(move |r| r.nr == nr && !r.fort)
    }
    fn requisit(&mut self, nr: u32, i: u8) -> Option<&mut Requisit> {
        self.requisiten.iter_mut().rev().find(|r| r.nr == nr && r.i == i && !r.fort)
    }
    fn stelle_auf(&mut self, was: Zutat, nr: u32, i: u8, ort: Ort, wessen: u32) -> &mut Requisit {
        self.requisitenzahl += 1;
        let id = self.requisitenzahl;
        self.requisiten.push(Requisit {
            id,
            was,
            nr,
            i,
            ort,
            hoch: 0.,
            blick: id as f32 * 2.4,
            tempo: 0.,
            bei: Bei::Boden,
            regung: Regung::Ruht,
            seit: 0.,
            gross: 1.,
            soll: 1.,
            flug: None,
            weg: vec![],
            eilt: false,
            folgt: None,
            heim: ort,
            geht: false,
            wessen,
            fort: false,
            gerufen: 0.,
            danach: None,
            lauf: [0.; 2],
            sieger: 0,
        });
        self.requisiten.last_mut().unwrap()
    }
    /// Something lies there and tells a tale, until that tale is over.
    pub(crate) fn spur_legen(&mut self, was: Zutat, nr: u32, i: u8, ort: Ort) {
        self.stelle_auf(was, nr, i, ort, 0);
    }
    /// A number for the things of a scene.
    pub(crate) fn szenennummer(&mut self) -> u32 {
        self.requisitenzahl += 1;
        SZENEN | self.requisitenzahl
    }
    /// The nearest tree that is no longer in the village, as one walks: not round the whole castle.
    fn waldsaum(&self, o: Ort, ab: f32) -> Ort {
        let baum = self.land.baeume.iter().filter(|b| b.reif() && abstand(b.ort, o) > ab && self.bauten.iter().all(|h| abstand(h.ort, b.ort) > 9.));
        let mut nah: Vec<_> = baum.map(|b| (abstand(b.ort, o), b.ort)).collect();
        nah.sort_by(|a, b| a.0.total_cmp(&b.0));
        let weit = |z: Ort| self.karte.suche(o, z).map_or(f32::MAX, |w| w.iter().fold((0., o), |(l, a), &b| (l + abstand(a, b), b)).0);
        // One of them a few steps on may lie on the near side of the wall.
        let mut ziele: Vec<_> = nah.iter().step_by(4).take(6).map(|b| self.karte.nah_ort(b.1).unwrap_or(b.1)).map(|z| (weit(z), z)).collect();
        ziele.sort_by(|a, b| a.0.total_cmp(&b.0));
        ziele.first().map_or([o[0] + 30., o[1]], |z| z.1)
    }
    fn seewaerts(&self, von: Ort) -> Ort {
        let ring = (0..900).map(|i| [von[0] + (i as f32).sqrt() * 1.2 * (i as f32 * 2.399).sin(), von[1] + (i as f32).sqrt() * 1.2 * (i as f32 * 2.399).cos()]);
        let tief = |o: &Ort| (0..6).all(|j| self.land.nass([o[0] + 0.9 * (j as f32 * 1.047).sin(), o[1] + 0.9 * (j as f32 * 1.047).cos()]));
        ring.clone().find(tief).or_else(|| ring.clone().find(|o| self.land.nass(*o))).unwrap_or(von)
    }
    /// A free spot on the ground, seen from `o` in direction `w`.
    fn fleck(&self, o: Ort, w: f32, weit: f32) -> Ort {
        let da = |d: f32, r: f32| [o[0] + r * (w + d).sin(), o[1] + r * (w + d).cos()];
        let frei = |p: &Ort| {
            self.karte.frei(*p)
                && self.bauten.iter().all(|b| !b.drin(*p, 0.35))
                && self.requisiten.iter().all(|r| r.bei != Bei::Boden || r.weg.is_empty() && abstand(r.ort, *p) > 0.4)
        };
        let mut orte = [1., 0.8, 1.35].iter().flat_map(|k| [0., 0.45, -0.45, 0.9, -0.9, 1.4, -1.4, 2., -2., 2.7, -2.7].map(|d| da(d, weit * k))).filter(frei);
        // Among the baskets beside a door nobody would see it.
        let erster = orte.next();
        erster.into_iter().chain(orte).find(|p| !self.bauten.iter().any(|b| b.vor_der_wand(*p))).or(erster).unwrap_or(da(0., weit))
    }
    /// The nearest field where somebody has put up a scarecrow.
    pub(crate) fn scheuche(&self, o: Ort) -> Option<Ort> {
        let b = self.bauten.iter().filter(|b| b.fertig() && b.scheuche).min_by(|a, b| abstand(a.ort, o).total_cmp(&abstand(b.ort, o)))?;
        Some(b.welt([3.347, 2.473]))
    }
    /// Where it belongs, how high, and in or on whom.
    fn platz_fuer(&self, a: &Auftritt, nr: u32, erster: u32, zweiter: Option<u32>, ort: Ort, hin: Ort) -> (Ort, f32, Bei) {
        let z = zweiter.unwrap_or(erster);
        let brunnen = |w: f32, r: f32| [PLATZ[0] + r * w.sin(), PLATZ[1] + r * w.cos()];
        match a.platz {
            Platz::Hand | Platz::Tuer => (ort, 0., Bei::Hand(erster)),
            Platz::Hand2 => (ort, 0., Bei::Hand(z)),
            Platz::Kopf => (ort, 0., Bei::Kopf(erster)),
            Platz::Kopf2 => (ort, 0., Bei::Kopf(z)),
            Platz::Vorn(weit, dreh) => (self.fleck(ort, (hin[0] - ort[0]).atan2(hin[1] - ort[1]) + dreh, weit), 0., Bei::Boden),
            Platz::Mit => (self.wer(erster).map_or(ort, |m| m.ort), 0., Bei::Boden),
            Platz::Fern(weit) => {
                let w = self.waldsaum(ort, weit + 6.);
                let mut gut = ort;
                for o in self.karte.suche(ort, w).unwrap_or_default() {
                    let d = abstand(gut, o).max(0.01);
                    let noch = weit - abstand(ort, gut);
                    if noch <= 0. {
                        break;
                    }
                    let q = (noch / d).min(1.);
                    gut = [gut[0] + (o[0] - gut[0]) * q, gut[1] + (o[1] - gut[1]) * q];
                }
                (self.karte.nah_ort(gut).unwrap_or(gut), 0., Bei::Boden)
            }
            Platz::Rand(w) => {
                let w = (ort[0] - PLATZ[0]).atan2(ort[1] - PLATZ[1]) + w;
                // Nobody sits in a post: they all move up a little.
                let d = (w - PFOSTEN + FRAC_PI_2).rem_euclid(PI) - FRAC_PI_2;
                (brunnen(w + 0.4 * (0.8 - d.abs()).max(0.) * d.signum(), RAND[1]), RAND[0], Bei::Boden)
            }
            Platz::Brunnen => (PLATZ, 0.46, Bei::Boden),
            Platz::Auf(i) => (ort, 0., self.requisiten.iter().rev().find(|r| r.nr == nr && r.i == i).map_or(Bei::Boden, |r| Bei::Auf(r.id))),
            Platz::Baum => {
                // Not the one they stand under, if there is another one.
                let weit = |b: &crate::land::Baum| abstand(b.ort, ort) + if abstand(b.ort, ort) < 2.6 { 9. } else { 0. };
                let b = self.land.baeume.iter().filter(|b| b.reif()).min_by(|a, b| weit(a).total_cmp(&weit(b))).map_or(ort, |b| b.ort);
                let d = abstand(b, ort).max(0.1);
                // On the near side, where the lowest boughs end.
                ([b[0] + (ort[0] - b[0]) / d * 1.0, b[1] + (ort[1] - b[1]) / d * 1.0], 2.15, Bei::Boden)
            }
            Platz::Wasser => (self.seewaerts(ort), 0., Bei::Boden),
            Platz::Scheuche(w) => {
                let s = self.scheuche(ort).unwrap_or(ort);
                ([s[0] + 0.85 * w.sin(), s[1] + 0.85 * w.cos()], 0., Bei::Boden)
            }
        }
    }
    fn tuer_von(&self, haushalt: u32) -> Ort {
        self.bau(self.heim(haushalt)).map_or(self.bauten[0].tuer(), |b| b.tuer())
    }
    fn haustuer(&self, mensch: u32) -> Ort {
        self.wer(mensch).map_or(self.bauten[0].tuer(), |m| self.tuer_von(m.haushalt))
    }
    /// The cast sets out as soon as the story has begun.
    pub(crate) fn requisiten_kommen(&mut self, v: &Vorfall) {
        self.gespielt = Some(v.clone());
        let (ort, hin) = self.schauplatz(v);
        self.auftreten(besetzung(v.was, v.fassung), v.id, v.mensch, v.zweiter, ort, hin);
    }
    /// Where the one stands who tells it, and where they look.
    pub(crate) fn schauplatz(&self, v: &Vorfall) -> (Ort, Ort) {
        let tuer = |id: u32| {
            let (o, t) = (self.vor_der_tuer(self.wer(id).map_or(0, |m| m.haushalt)), self.haustuer(id));
            (o, [2. * o[0] - t[0], 2. * o[1] - t[1]])
        };
        match v.was {
            Sache::Klein(k) => (v.ort, self.wohin(v.mensch, v.zweiter, v.ort, KLEIN[k as usize].wo).map_or(PLATZ, |x| x.1)),
            Sache::Verlaufen | Sache::Raschelt => tuer(v.mensch),
            Sache::Hahn => tuer(v.zweiter.unwrap_or(v.mensch)),
            Sache::Fund => (v.ort, self.wer(v.mensch).map_or(PLATZ, |m| [v.ort[0] + m.blick.sin(), v.ort[1] + m.blick.cos()])),
            _ => (v.ort, self.bauten[0].tuer()),
        }
    }
    pub(crate) fn auftreten(&mut self, dinge: &[Auftritt], nr: u32, erster: u32, zweiter: Option<u32>, ort: Ort, hin: Ort) {
        for (i, a) in dinge.iter().enumerate() {
            let i = i as u8;
            if a.her != Her::Heim && !a.spaeter {
                let Some(da) = self.wer(erster).cloned() else { return };
                self.erscheine(a, nr, i, &da, erster, zweiter, ort, hin);
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn erscheine(&mut self, a: &Auftritt, nr: u32, i: u8, da: &Mensch, erster: u32, zweiter: Option<u32>, ort: Ort, hin: Ort) {
        let (platz, hoch, bei) = self.platz_fuer(a, nr, erster, zweiter, ort, hin);
        // Whoever does something right now is not in the village for that moment.
        let von = match a.her {
            Her::Stall => self.tuer_von(da.haushalt),
            Her::Stall2 => self.haustuer(zweiter.unwrap_or(erster)),
            Her::Vogt => self.bauten[0].tuer(),
            Her::Hof => self.haus_nahe(ort).unwrap_or(&self.bauten[0]).tuer(),
            Her::Hinten => {
                let b = self.haus_nahe(ort).unwrap_or(&self.bauten[0]);
                let o = b.welt([0., -b.art.plan().mass[1] / 2. - 1.4]);
                self.karte.nah_ort(o).unwrap_or(o)
            }
            Her::Wald => self.waldsaum(ort, 20.),
            Her::Tiefe => PLATZ,
            _ => platz,
        };
        let weg = if a.was.lebt() && !a.was.fliegt() && matches!(a.her, Her::Stall | Her::Stall2 | Her::Vogt | Her::Hof | Her::Hinten | Her::Wald) && bei == Bei::Boden {
            self.karte.suche(von, platz).unwrap_or(vec![platz])
        } else {
            vec![]
        };
        let hand = da.ort;
        // Uninvited guests do not live in the store.
        let heim = if a.her == Her::Hof && matches!(a.was, Fuchs | Igel) { self.waldsaum(ort, 20.) } else { von };
        let r = self.stelle_auf(a.was, nr, i, von, erster);
        r.heim = heim;
        (r.bei, r.regung) = (bei, a.regung);
        r.folgt = (a.platz == Platz::Mit).then_some(erster);
        r.hoch = hoch;
        match a.her {
            Her::Da => (r.gross, r.soll) = (0., 1.),
            Her::Tiefe => r.flug = Some(Flug { von: [von[0], -0.4, von[1]], nach: [platz[0], hoch, platz[1]], seit: 0., dauer: 0.9, bogen: 0.5 }),
            // Those with wings come down in one long glide.
            Her::Wald if a.was.fliegt() => {
                let d = abstand(von, platz);
                r.hoch = 5.;
                let sinkt = if bei == Bei::Boden { hoch } else { 1.75 };
                r.flug = Some(Flug { von: [von[0], 5., von[1]], nach: [platz[0], sinkt, platz[1]], seit: 0., dauer: d / 5.5, bogen: 1.5 });
                (r.bei, r.danach) = (Bei::Boden, (bei != Bei::Boden).then_some(bei));
            }
            // It has to be carried there first, or is on a head.
            Her::Hand => {
                (r.ort, r.bei) = (
                    hand,
                    if bei == Bei::Boden && a.platz == Platz::Baum {
                        Bei::Kopf(erster)
                    } else if bei == Bei::Boden {
                        Bei::Hand(erster)
                    } else {
                        bei
                    },
                )
            }
            _ if !weg.is_empty() => {
                r.weg = weg.into_iter().rev().collect();
                r.eilt = abstand(von, platz) > 7.;
            }
            _ => {}
        }
    }
    /// Something the first one still has to do so that all is there: fetch it, or put it down.
    pub(crate) fn aufbau(&self, v: &Vorfall, m: &Mensch) -> Option<Vec<Tun>> {
        let hin = v.ort;
        for (i, a) in besetzung(v.was, v.fassung).iter().enumerate() {
            let i = i as u8;
            if a.spaeter {
                continue;
            }
            let r = self.requisiten.iter().find(|r| r.nr == v.id && r.i == i);
            match (a.her, r) {
                (Her::Heim, None) => {
                    let b = self.bau(self.heim(m.haushalt)).unwrap_or(&self.bauten[0]);
                    return Some(vec![
                        Tun::Geh(b.tuer()),
                        Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(b.id)),
                        Tun::Tu(Haltung::Stehen, 1.5, Wirkung::Requisit(v.id, i, Akt::Nimm)),
                    ]);
                }
                (Her::Heim | Her::Hand, Some(r)) if r.bei == Bei::Hand(m.id) && !matches!(a.platz, Platz::Hand | Platz::Tuer) => {
                    let da = self.platz_fuer(a, v.id, v.mensch, v.zweiter, hin, self.schauplatz(v).1).0;
                    let vor = self.fleck(da, (m.ort[0] - da[0]).atan2(m.ort[1] - da[1]), 0.6);
                    let akt = match a.platz {
                        Platz::Kopf => Akt::Kopf,
                        Platz::Kopf2 => Akt::Kopf2,
                        Platz::Hand2 => Akt::Gib,
                        _ => Akt::Leg,
                    };
                    let mut p = if akt == Akt::Leg && abstand(m.ort, da) > 0.95 { vec![Tun::Geh(vor)] } else { vec![] };
                    p.extend([Tun::Schau(da), Tun::Tu(if akt == Akt::Leg { Haltung::Ablegen } else { Haltung::Heben }, 1.2, Wirkung::Requisit(v.id, i, akt))]);
                    return Some(p);
                }
                // The wind takes it as soon as everybody looks.
                (Her::Hand, Some(r)) if r.bei == Bei::Kopf(m.id) && a.platz == Platz::Baum => {
                    return Some(vec![Tun::Tu(Haltung::Stehen, 1., Wirkung::Requisit(v.id, i, Akt::Wirf(Ziel::Wald)))]);
                }
                _ => {}
            }
        }
        None
    }
    /// Whether all is where it belongs, so that the story can be told.
    pub(crate) fn requisiten_da(&self, v: &Vorfall) -> bool {
        besetzung(v.was, v.fassung).iter().enumerate().all(|(i, a)| {
            a.spaeter
                || self.requisiten.iter().any(|r| {
                    let trocken = !matches!(r.bei, Bei::Hand(_)) || matches!(a.platz, Platz::Hand | Platz::Hand2 | Platz::Tuer);
                    r.nr == v.id
                        && r.i == i as u8
                        && (r.weg.is_empty() || r.folgt.is_some() && self.wer(v.mensch).is_some_and(|m| abstand(m.ort, r.ort) < 4.))
                        && r.flug.is_none()
                        && r.gross > r.soll - 0.1
                        && trocken
                        && (a.platz != Platz::Baum || r.bei == Bei::Boden)
                })
        })
    }
    /// What one looks at: the first thing that stands somewhere.
    pub(crate) fn blickfang(&self, nr: u32) -> Option<Ort> {
        self.requisiten_von(nr).find(|r| r.bei == Bei::Boden && r.weg.is_empty()).map(|r| r.ort)
    }
    pub(crate) fn requisit_ort(&self, nr: u32, i: u8) -> Option<Ort> {
        self.requisiten.iter().rev().find(|r| r.nr == nr && r.i == i && !r.fort).map(|r| r.ort)
    }
    pub(crate) fn requisit_tut(&mut self, m: &Mensch, nr: u32, i: u8, akt: Akt) {
        let v = self.vorfall.as_ref().or(self.gespielt.as_ref()).filter(|v| v.id == nr).cloned();
        // Whose story it is and who else is in it, also after its end.
        let paar = v.as_ref().map(|v| (v.mensch, v.zweiter)).or(self.szene.as_ref().filter(|s| s.requisiten == nr).map(|s| (s.mensch, s.zweiter)));
        let erster = paar.map_or(m.id, |p| p.0);
        let anderer = paar.and_then(|(a, z)| if m.id == a { z } else { Some(a) });
        if self.requisit(nr, i).is_none() {
            let dinge = v.as_ref().map(|v| besetzung(v.was, v.fassung)).or(self.szene.as_ref().filter(|s| s.requisiten == nr).map(|s| szenenbild(s.nr, s.fassung)));
            let Some(a) = dinge.and_then(|d| d.get(i as usize)).copied() else { return };
            let vorn = [m.ort[0] + m.blick.sin(), m.ort[1] + m.blick.cos()];
            match akt {
                Akt::Nimm | Akt::Gib | Akt::Kopf | Akt::Kopf2 | Akt::Auf(_) | Akt::Wirf(_) | Akt::Huepf(_) => {
                    let r = self.stelle_auf(a.was, nr, i, m.ort, m.id);
                    r.bei = Bei::Hand(m.id);
                    r.hoch = 1.1;
                }
                Akt::Flieht | Akt::Geht if a.her == Her::Hof => {
                    // Out of the door it was behind, and past everybody.
                    let ort = v.as_ref().map_or(m.ort, |v| v.ort);
                    let (von, wald) = (self.haus_nahe(ort).unwrap_or(&self.bauten[0]).tuer(), self.waldsaum(ort, 20.));
                    self.stelle_auf(a.was, nr, i, von, erster).heim = wald;
                }
                Akt::Trifft => {
                    let von = self.haus_nahe(m.ort).unwrap_or(&self.bauten[0]).tuer();
                    let r = self.stelle_auf(a.was, nr, i, von, erster);
                    r.flug = Some(Flug {
                        von: [von[0], 2.1, von[1]],
                        nach: [m.ort[0] + 0.2 * m.blick.sin(), 1.4, m.ort[1] + 0.2 * m.blick.cos()],
                        seit: 0.,
                        dauer: (abstand(von, m.ort) / 9.).max(0.4),
                        bogen: 0.6,
                    });
                    r.hoch = 2.1;
                    return;
                }
                Akt::Waechst | Akt::Kommt => return self.erscheine(&a, nr, i, m, erster, anderer, m.ort, vorn),
                _ => return,
            }
        }
        let ziel = |w: &Welt, z: Ziel, von: Ort| match z {
            Ziel::Ihm => anderer.and_then(|a| w.wer(a)).map_or(m.ort, |x| x.ort),
            Ziel::Ich => m.ort,
            Ziel::Brunnen => PLATZ,
            Ziel::Burg => w.bauten[0].tuer(),
            Ziel::Wald => w.waldsaum(von, 14.),
            Ziel::See => w.seewaerts(von),
            Ziel::Tuer => w.tuer_von(m.haushalt),
            Ziel::Drueben => anderer.map_or(m.ort, |a| w.haustuer(a)),
            Ziel::Lager => w
                .bauten
                .iter()
                .filter(|b| b.fertig() && b.art == crate::Art::Lager)
                .map(|b| b.tuer())
                .min_by(|a, b| abstand(*a, von).total_cmp(&abstand(*b, von)))
                .unwrap_or(w.bauten[0].tuer()),
            Ziel::Ding(k) => w.requisit_ort(nr, k).unwrap_or(von),
        };
        let Some(r) = self.requisit(nr, i) else { return };
        let (hier, was, lebt) = (r.ort, r.was, r.was.lebt());
        let vorn = [m.ort[0] + 0.62 * m.blick.sin(), m.ort[1] + 0.62 * m.blick.cos()];
        let vorn = if self.karte.frei(vorn) { vorn } else { self.fleck(m.ort, m.blick, 0.62) };
        let gehoert = v
            .as_ref()
            .filter(|v| akt == Akt::Leg && v.stand == crate::vorfall::Stand::Kommt)
            .and_then(|v| Some(self.platz_fuer(besetzung(v.was, v.fassung).get(i as usize)?, nr, v.mensch, v.zweiter, v.ort, self.schauplatz(v).1)));
        let daheim = [self.tuer_von(m.haushalt), self.bauten[0].tuer()].into_iter().min_by(|a, b| abstand(*a, m.ort).total_cmp(&abstand(*b, m.ort))).unwrap();
        let nr_auf = if let Akt::Auf(k) = akt { self.requisiten.iter().rev().find(|x| x.nr == nr && x.i == k && !x.fort).map(|x| x.id) } else { None };
        let von = match akt {
            Akt::Wirf(_) | Akt::Huepf(_) => [m.ort[0] + 0.3 * m.blick.sin(), 1.5, m.ort[1] + 0.3 * m.blick.cos()],
            _ => [0.; 3],
        };
        let weg = match akt {
            Akt::Zum(z) | Akt::Ab(z) | Akt::Huepf(z) => {
                let o = ziel(self, z, hier);
                self.karte.suche(hier, if matches!(z, Ziel::Ihm | Ziel::Ich | Ziel::Ding(_)) { self.fleck(o, (hier[0] - o[0]).atan2(hier[1] - o[1]), 0.9) } else { o })
            }
            Akt::Flieht | Akt::Geht => {
                let h = self.requisit(nr, i).unwrap().heim;
                if was.fliegt() || was == Frosch { None } else { self.karte.suche(hier, h) }
            }
            _ => None,
        };
        let wurf = match akt {
            Akt::Wirf(Ziel::Wald) => {
                let a = Auftritt { was, her: Her::Hand, platz: Platz::Baum, regung: Regung::Ruht, spaeter: false };
                let (o, h, _) = self.platz_fuer(&a, nr, m.id, None, m.ort, m.ort);
                Some([o[0], h, o[1]])
            }
            Akt::Wirf(z) => {
                let o = ziel(self, z, m.ort);
                Some([o[0], if matches!(z, Ziel::Ihm | Ziel::Ich) { 1.35 } else { 0. }, o[1]])
            }
            Akt::Huepf(_) => Some([vorn[0], 0., vorn[1]]),
            Akt::Flieht | Akt::Geht if was == Frosch => Some([PLATZ[0], -0.5, PLATZ[1]]),
            Akt::Flieht | Akt::Geht if was.fliegt() => {
                let o = self.waldsaum(hier, 20.);
                Some([o[0], 5.5, o[1]])
            }
            _ => None,
        };
        let r = self.requisit(nr, i).unwrap();
        let geregt = |r: &mut Requisit, g: Regung| (r.regung, r.seit) = (g, 0.);
        match akt {
            Akt::Nimm => {
                (r.bei, r.wessen, r.flug, r.folgt) = (Bei::Hand(m.id), m.id, None, None);
                r.weg.clear();
            }
            Akt::Leg => {
                let (o, h, _) = gehoert.unwrap_or((vorn, 0., Bei::Boden));
                (r.bei, r.ort, r.hoch) = (Bei::Boden, o, h);
                r.blick = m.blick + if lebt { PI } else { 0. };
                if lebt {
                    // Here it lives from now on.
                    r.heim = daheim;
                }
                geregt(r, Regung::Ruht);
            }
            Akt::Gib => {
                if let Some(a) = anderer {
                    (r.bei, r.wessen) = (Bei::Hand(a), a);
                }
            }
            Akt::Kopf => (r.bei, r.wessen) = (Bei::Kopf(m.id), m.id),
            Akt::Kopf2 => {
                if let Some(a) = anderer {
                    (r.bei, r.wessen) = (Bei::Kopf(a), a);
                }
            }
            Akt::Auf(_) => {
                if let Some(k) = nr_auf {
                    r.bei = Bei::Auf(k);
                }
            }
            // Light and bubbles fade.
            Akt::Fort if matches!(r.was, Mond | Blasen) => r.soll = 0.,
            Akt::Fort => r.fort = true,
            Akt::Folgt => {
                (r.folgt, r.heim, r.wessen) = (Some(m.id), daheim, m.id);
                geregt(r, Regung::Ruht);
            }
            Akt::Wird(x) => (r.was, r.seit) = (x, 0.),
            Akt::Tut(g) => geregt(r, g),
            Akt::Trifft => {}
            Akt::Dreh => r.blick += PI,
            Akt::Waechst | Akt::Kommt => r.soll = 1.,
            Akt::Zum(_) | Akt::Ab(_) | Akt::Huepf(_) | Akt::Flieht | Akt::Geht | Akt::Wirf(_) => {
                geregt(r, Regung::Ruht);
                (r.folgt, r.geht) = (None, matches!(akt, Akt::Flieht | Akt::Geht | Akt::Ab(_) | Akt::Huepf(_)));
                r.eilt = matches!(akt, Akt::Flieht | Akt::Zum(_) | Akt::Huepf(_));
                // Out of a hand it does not start on the ground.
                let hoch = if r.bei == Bei::Boden { r.hoch } else { 1.1 };
                if let Some(n) = wurf {
                    let von = if matches!(akt, Akt::Wirf(_) | Akt::Huepf(_)) { von } else { [hier[0], hoch, hier[1]] };
                    let d = abstand([von[0], von[2]], [n[0], n[2]]);
                    // A hat sails, a snowball does not.
                    let schnell = if was == Hut {
                        5.
                    } else if was.fliegt() {
                        4.5
                    } else {
                        9.
                    };
                    r.flug = Some(Flug { von, nach: n, seit: 0., dauer: (d / schnell).max(0.55), bogen: if was == Hut { 2.2 } else { 0.35 + d * 0.06 } });
                    r.bei = Bei::Boden;
                    // What falls into water or bursts on somebody is gone.
                    r.geht |= matches!(akt, Akt::Wirf(Ziel::Brunnen | Ziel::See)) || was == Schneeball;
                }
                if let Some(w) = weg {
                    r.bei = Bei::Boden;
                    r.weg = w.into_iter().rev().collect();
                }
            }
        }
    }
    /// Every tenth of a second: they walk, fly and grow.
    pub(crate) fn requisiten_schritt(&mut self, dt: f32) {
        if self.requisiten.is_empty() {
            return;
        }
        for k in 0..self.requisiten.len() {
            let mut r = self.requisiten[k].clone();
            r.seit += dt;
            r.tempo = 0.;
            let t = r.was.waechst();
            // What goes takes its time as well.
            r.gross = if r.gross < r.soll { (r.gross + dt / t).min(r.soll) } else { (r.gross - dt / if r.was.klein() { 0.4 } else { t }).max(r.soll) };
            r.fort |= r.gross <= 0. && r.soll <= 0.;
            match r.bei {
                Bei::Hand(id) | Bei::Kopf(id) => match self.wer(id) {
                    Some(m) => (r.ort, r.blick, r.tempo) = (m.ort, m.blick, m.tempo),
                    None => (r.bei, r.hoch) = (Bei::Boden, 0.),
                },
                Bei::Auf(id) => match self.requisiten.iter().find(|x| x.id == id && !x.fort) {
                    Some(x) => (r.ort, r.blick) = (x.ort, x.blick),
                    None => r.fort = true,
                },
                Bei::Boden => {}
            }
            if let Some(f) = &mut r.flug {
                f.seit += dt;
                let q = (f.seit / f.dauer).min(1.);
                let vorher = r.ort;
                r.ort = [f.von[0] + (f.nach[0] - f.von[0]) * q, f.von[2] + (f.nach[2] - f.von[2]) * q];
                r.hoch = f.von[1] + (f.nach[1] - f.von[1]) * q + f.bogen * 4. * q * (1. - q);
                r.tempo = abstand(vorher, r.ort) / dt;
                if r.tempo > 0.2 {
                    r.blick = (f.nach[0] - f.von[0]).atan2(f.nach[2] - f.von[2]);
                }
                if q >= 1. {
                    r.flug = None;
                    r.fort |= r.geht && r.weg.is_empty();
                    r.bei = r.danach.take().unwrap_or(r.bei);
                    if r.was.lebt() && !r.was.fliegt() && r.hoch < 0.1 || r.was == Schuh || r.was == Apfel {
                        r.hoch = 0.;
                    }
                }
            }
            if let Some(m) = r.folgt.and_then(|id| self.wer(id)) {
                let d = abstand(m.ort, r.ort);
                let offen = self.vorfall.as_ref().is_some_and(|v| v.id == r.nr);
                if offen && m.drin.is_some() {
                    r.weg.clear();
                } else if m.drin.is_some() && d < 1.8 {
                    // In at the same door.
                    r.fort = true;
                } else if d > 1.7 && r.weg.is_empty() {
                    let hinter = [m.ort[0] - 1.1 * m.blick.sin(), m.ort[1] - 1.1 * m.blick.cos()];
                    r.weg = self.karte.suche(r.ort, if d < 4. { m.ort } else { hinter }).unwrap_or_default().into_iter().rev().collect();
                    r.eilt = d > 3.;
                } else if d < 1.2 {
                    r.weg.clear();
                }
            }
            if let (Some(&z), Bei::Boden, None) = (r.weg.last(), r.bei, &r.flug) {
                let d = abstand(r.ort, z);
                let rest = d + r.weg.windows(2).map(|w| abstand(w[0], w[1])).sum::<f32>();
                let [ruhig, schnell] = r.was.tempo();
                // The last bit nobody runs, unless something is behind them.
                let v = if r.eilt && (rest > 2.5 || r.geht) { schnell } else { ruhig };
                let schritt = v * dt;
                let ziel = (z[0] - r.ort[0]).atan2(z[1] - r.ort[1]);
                if d > 0.02 {
                    crate::leute::drehen(&mut r.blick, ziel, dt * 7.);
                }
                r.tempo = v;
                if d <= schritt {
                    r.ort = z;
                    r.weg.pop();
                    if r.weg.is_empty() {
                        (r.seit, r.eilt) = (0., false);
                        r.fort |= r.geht;
                    }
                } else {
                    r.ort = [r.ort[0] + (z[0] - r.ort[0]) / d * schritt, r.ort[1] + (z[1] - r.ort[1]) / d * schritt];
                }
            } else if r.bei == Bei::Boden
                && r.was.lebt()
                && r.flug.is_none()
                && r.folgt.is_none()
                && let Some(m) = self.wer(r.wessen).filter(|m| m.drin.is_none() && abstand(m.ort, r.ort) < 9.)
            {
                // They face whoever talks about them; the fox has his page, the sulking one his back.
                let napf = self
                    .requisiten
                    .iter()
                    .filter(|x| r.regung == Regung::Frisst && x.nr == r.nr && matches!(x.was, Trog | Napf) && x.bei == Bei::Boden)
                    .min_by(|a, b| abstand(a.ort, r.ort).total_cmp(&abstand(b.ort, r.ort)));
                let zu = (m.ort[0] - r.ort[0]).atan2(m.ort[1] - r.ort[1]);
                let w = match r.regung {
                    Regung::Schmollt => zu + PI,
                    Regung::Liest => zu + 0.9,
                    Regung::Frisst if napf.is_some() => napf.map_or(zu, |x| (x.ort[0] - r.ort[0]).atan2(x.ort[1] - r.ort[1])),
                    _ => zu + 0.35 * ((r.id * 7 % 5) as f32 - 2.),
                };
                crate::leute::drehen(&mut r.blick, w, dt * 2.);
            }
            if r.regung == Regung::Rennt && r.lauf[0].max(r.lauf[1]) < 1. {
                for j in 0..2 {
                    // Neither of them hurries all the time.
                    let laune = 1. + 0.8 * (r.seit * (1.3 + 0.4 * j as f32) + j as f32 * 2.).sin();
                    let endspurt = if j == r.sieger as usize { 1.12 } else { 0.86 };
                    r.lauf[j] = (r.lauf[j] + dt / 6.4 * laune * endspurt).min(if j == r.sieger as usize { 1. } else { 0.93 });
                }
            }
            if r.was == Zutat::Fuchs && r.fort && r.bei == Bei::Boden && !self.ausser_sicht(r.ort) {
                (r.geht, r.fort, r.soll) = (true, false, 1.);
            }
            self.requisiten[k] = r;
        }
        self.requisiten.retain(|r| !r.fort);
    }
    /// Once a second, when a story is over: everything goes back to where it came from.
    pub(crate) fn requisiten_sekunde(&mut self) {
        let mut laufend: Vec<u32> = self.vorfall.iter().map(|v| v.id).chain(self.szene.iter().map(|s| s.requisiten)).chain(self.spurnummer()).collect();
        // Somebody is still at it.
        laufend.extend(self.leute.iter().flat_map(|m| m.plan()).filter_map(|t| if let Tun::Tu(_, _, Wirkung::Requisit(nr, ..)) = t { Some(*nr) } else { None }));
        let nachts = crate::schritte::zwischen(self.stunde(), (2.8, 3.4));
        for k in 0..self.requisiten.len() {
            let r = self.requisiten[k].clone();
            // The fox may have lost its way, or the tree at the end of it.
            if r.was == Zutat::Fuchs && r.bei == Bei::Boden && r.geht && r.weg.is_empty() && r.flug.is_none() {
                if self.ausser_sicht(r.ort) {
                    self.requisiten[k].fort = true;
                } else if let Some(z) = self.schlupfloch(r.ort, false)
                    && let Some(weg) = self.karte.suche(r.ort, z)
                {
                    self.requisiten[k].weg = weg.into_iter().rev().collect();
                }
                continue;
            }
            if laufend.contains(&r.nr) || r.geht || r.soll <= 0. || r.flug.is_some() {
                continue;
            }
            if let Some(m) = r.folgt.and_then(|id| self.wer(id)) {
                // It goes along until there is a door, but not to work.
                let (drin, zeit) = (m.drin.is_some(), self.zeit);
                let r = &mut self.requisiten[k];
                if r.gerufen == 0. {
                    r.gerufen = zeit;
                }
                if drin || zeit - r.gerufen > 60. {
                    (r.folgt, r.gerufen) = (None, 0.);
                }
                continue;
            }
            if r.was.lebt() && !matches!(r.bei, Bei::Hand(_)) && r.gerufen == 0. {
                // One look more before it goes.
                self.requisiten[k].gerufen = self.zeit;
                continue;
            }
            if r.was.lebt() && !matches!(r.bei, Bei::Hand(_)) && self.her(r.gerufen) < 7. {
                continue;
            }
            if r.was.lebt() {
                let Some(m) = self.wer(r.wessen).or(self.leute.first()).cloned() else { continue };
                if let Bei::Hand(id) = r.bei {
                    // Whoever carries it goes home with it, and inside.
                    self.requisit_heim(k, id);
                } else {
                    self.requisit_tut(&m, r.nr, r.i, Akt::Geht);
                    // No way home: then at least away from here.
                    let zeit = self.zeit;
                    if let Some(r) = self.requisiten.get_mut(k).filter(|r| r.was != Zutat::Fuchs && r.weg.is_empty() && r.flug.is_none()) {
                        (r.geht, r.soll) = (false, if zeit - r.gerufen > 40. { 0. } else { r.soll });
                    }
                }
                continue;
            }
            if r.was.bleibt() && r.bei == Bei::Boden {
                if nachts || r.was == Pfuetze && self.nass < 0.2 {
                    self.requisiten[k].soll = 0.;
                }
                continue;
            }
            if r.gerufen == 0. && !r.was.klein() {
                // First they finish what they are doing with it.
                let seit = self.spaeter(if r.bei == Bei::Boden { -34. } else { 0. });
                self.requisiten[k].gerufen = seit;
                continue;
            }
            match r.bei {
                Bei::Hand(id) | Bei::Kopf(id) => match self.wer(id).map(|m| (m.drin.is_some(), m.haltung)) {
                    Some((true, _)) => self.requisiten[k].fort = true,
                    // A pocket is quickly found.
                    Some((_, h)) if r.was.klein() && !matches!(r.bei, Bei::Kopf(_)) && !matches!(h, Haltung::Heben | Haltung::Ablegen) => self.requisiten[k].soll = 0.,
                    Some(_) => self.requisit_heim(k, id),
                    None => {}
                },
                Bei::Auf(_) => {}
                Bei::Boden => {
                    if r.gross < 1. || self.her(r.gerufen) < 40. || matches!(r.was, Mond | Blasen | Faden) || r.hoch > 1.5 {
                        if matches!(r.was, Mond | Blasen | Faden) {
                            self.requisiten[k].soll = 0.;
                        } else if r.hoch > 1.5 {
                            // The next gust takes it further.
                            let w = self.waldsaum(r.ort, 22.);
                            let x = &mut self.requisiten[k];
                            x.flug = Some(Flug { von: [r.ort[0], r.hoch, r.ort[1]], nach: [w[0], 5., w[1]], seit: 0., dauer: abstand(r.ort, w) / 5., bogen: 3. });
                            x.geht = true;
                        }
                        continue;
                    }
                    self.requisiten[k].gerufen = self.zeit;
                    // The one it belongs to puts it away, or whoever has a hand free.
                    let mut wer = vec![r.wessen];
                    wer.extend(self.helfer(r.ort, &[]));
                    let vor = self.fleck(r.ort, r.blick + 0.7, 0.62);
                    let plan = vec![Tun::Geh(vor), Tun::Schau(r.ort), Tun::Tu(Haltung::Heben, 1.2, Wirkung::Requisit(r.nr, r.i, Akt::Nimm))];
                    if self.banden.iter().all(|b| b.lager.is_some()) {
                        let frei = |w: &Welt, id: u32| {
                            w.wer(id).is_some_and(|m| {
                                Self::rufbar(m)
                                    && !Self::beauftragt(m)
                                    && !m.krank()
                                    && !w.ist_wache(m)
                                    && !w.am_tor(m)
                                    && w.vorfall.as_ref().is_none_or(|v| v.mensch != id && v.zweiter != Some(id))
                            })
                        };
                        for id in wer.into_iter().take(6) {
                            if frei(self, id) && self.rufe(id, plan.clone()) {
                                break;
                            }
                        }
                    }
                }
            }
        }
        self.requisiten.retain(|r| !r.fort);
    }
    /// Home with it, and it stays inside.
    fn requisit_heim(&mut self, k: usize, id: u32) {
        let (nr, i, seit) = (self.requisiten[k].nr, self.requisiten[k].i, self.requisiten[k].gerufen);
        if self.her(seit) < 6. {
            return;
        }
        self.requisiten[k].gerufen = self.zeit;
        let Some(m) = self.wer(id).filter(|m| !Self::beauftragt(m)) else { return };
        let b = self.bau(self.heim(m.haushalt)).unwrap_or(&self.bauten[0]);
        let plan = vec![Tun::Geh(b.tuer()), Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(b.id)), Tun::Tu(Haltung::Stehen, 1.5, Wirkung::Requisit(nr, i, Akt::Fort))];
        self.rufe(id, plan);
    }
    /// Where the thing with this number is, for a step towards it.
    pub(crate) fn wo_requisit(&self, m: &Mensch, nr: u32, i: u8) -> Option<(Ort, Ort)> {
        let o = self.requisit_ort(nr, i)?;
        let hin = self.fleck(o, (m.ort[0] - o[0]).atan2(m.ort[1] - o[1]), 0.75);
        // Birds behind a fence with the gate on the far side: one talks to them from here.
        let vogel = self.requisiten.iter().any(|r| r.nr == nr && r.i == i && r.was.fliegt());
        let weg = self.karte.suche(m.ort, hin).map_or(f32::MAX, |p| p.iter().fold((0., m.ort), |(l, a), &b| (l + abstand(a, b), b)).0);
        Some((if vogel && weg > 30. && abstand(m.ort, o) < 12. { m.ort } else { hin }, o))
    }
}
/// The house one goes into at this place.
pub(crate) fn haus_dort(w: &Welt, m: &Mensch, anderer: Option<u32>, wo: Wo) -> u32 {
    let heim = |h: u32| w.heim(h);
    match wo {
        Wo::Burg => w.bauten[0].id,
        Wo::Lager => w
            .bauten
            .iter()
            .filter(|b| b.fertig() && b.art == crate::Art::Lager)
            .min_by(|a, b| abstand(a.ort, m.ort).total_cmp(&abstand(b.ort, m.ort)))
            .map_or(w.bauten[0].id, |b| b.id),
        Wo::Drueben => anderer.and_then(|a| w.wer(a)).map_or(heim(m.haushalt), |x| heim(x.haushalt)),
        _ => heim(m.haushalt),
    }
}

#[test]
fn der_fuchs_laeuft_auch_ohne_seinen_baum_weiter() {
    let mut w = Welt::neu(97);
    w.karte_pruefen();
    let o = w.bauten[0].tuer();
    let r = w.stelle_auf(Zutat::Fuchs, 77, 0, o, 0);
    (r.geht, r.weg) = (true, vec![o]);
    let id = r.id;
    let mut vorher = o;
    for i in 0..3600 {
        w.requisiten_schritt(crate::SCHRITT);
        if i % 10 == 0 {
            w.requisiten_sekunde();
        }
        let Some(r) = w.requisiten.iter().find(|r| r.id == id) else {
            assert!(w.ausser_sicht(vorher));
            return;
        };
        assert!(abstand(r.ort, vorher) < 0.5);
        vorher = r.ort;
    }
    panic!("Der Fuchs steht noch bei {vorher:?}");
}
