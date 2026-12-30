//! What a winter day asks of the lord: snow on a roof, ice in the well, tracks at the edge of the wood, a sick bed, no logs.
//! Every occasion is plain data: how pressing it is, how long it stays open, what one can do and what comes of it, also of doing
//! nothing. Where and when it fits says `lageplatz`. Nothing springs open and nothing waits for an answer: it stands in the world,
//! up to two at a time, and whoever lets it be only keeps the trouble.
use crate::bauen::Art::*;
use crate::leben::BETTEN;
use crate::leute::Haltung::{self, *};
use crate::leute::{Tun, Wer, Wirkung};
use crate::nachbarfuhre::Bestellung;
use crate::welt::Was;
use crate::wunsch::Rang;
use crate::{Ort, TAG, Ware, Ware::*, Welt, abstand};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash, Serialize, Deserialize)]
pub enum Lage {
    /// Half a metre of wet snow on somebody's roof.
    Schneelast,
    /// Ice in the well.
    Brunnen,
    /// Tracks of wolves near the last house, and nobody likes to go into the wood.
    Woelfe,
    /// Fewer logs than days of frost.
    Holz,
    /// Two families at one hearth, and one of them snores.
    Stube,
    Krank,
    /// The larder will not do, and the neighbour has a barn.
    Nachbar,
    /// Nobody gets along between the houses.
    Schneewege,
    Maeuse,
    /// One hearth is cold and there is nothing to burn.
    Kalt,
    /// The field sleeps, the farmers do not.
    Winterarbeit,
    /// The lake carries, and the fish are hungry.
    Eisfang,
    /// A long evening, and everybody sits alone.
    Lichtabend,
    /// Frost without snow: the way to the well is a mirror.
    Glatteis,
    /// The frost has got into the cabbage.
    Frostkohl,
    /// The ice is thin, and the children do not believe it.
    Duenneis,
    /// Soot in the chimney, and the smoke stays in the room.
    Russ,
    /// The snow lies so high on the pasture that the animals find nothing.
    Vieh,
    /// Old people are cold even beside the stove.
    Alte,
}
/// What pushes aside what.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Drang {
    /// Something to gain.
    Kann,
    Bald,
    /// It gets worse by the hour.
    Jetzt,
}
/// One consequence. An answer has several, silence too.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Folge {
    /// The roof gives way, as likely as that. Boards mend it, until then the house is cold.
    Bruch(f32),
    /// Props under the beams: no more trouble with this roof until spring.
    Gestuetzt,
    /// Somebody of this house falls ill, or of any house if it has none.
    Steckt(f32),
    /// The one in bed gets well.
    Genesen(f32),
    /// How the whole village takes it, and how this house does.
    Dorf(f32),
    Haus(f32),
    Zank(f32),
    /// So many loads more, laid down where it happens.
    Gibt(Ware, u16),
    /// Mice or frost were faster: this part of it, one in so many.
    Frisst(Ware, u16),
    /// Nobody fells a tree for so many hours.
    Waldruhe(f32),
    /// The ways are clear until it snows again, or half clear.
    Geraeumt(f32),
    /// Those who had moved together go back to their own hearth.
    Trennt,
    /// The family moves in with the nearest neighbour, or into the hall of the castle.
    Rueckt,
    /// The neighbour sends a wagon of cabbage and wants more back at the great market.
    Borgt,
    /// The lord next door notices.
    Gunst(i32),
    Taler(i32),
    /// Tools are mended.
    Geschirr(f32),
}
/// One way out of it: who goes, what they do there and for how many seconds, what it costs.
#[derive(Clone, Copy, Debug)]
pub struct Weg {
    pub haende: u8,
    /// The children do it.
    pub kinder: bool,
    pub tut: Haltung,
    pub dauer: f32,
    pub ware: Option<(Ware, u16)>,
    pub taler: i32,
    pub folgen: &'static [Folge],
}
#[derive(Clone, Copy, Debug)]
pub struct Anlass {
    pub lage: Lage,
    pub drang: Drang,
    /// Hours it stands open, and days before it comes again.
    pub frist: f32,
    pub ruht: u32,
    pub wege: &'static [Weg],
    pub stumm: &'static [Folge],
}
use Folge::*;
const W: Weg = Weg { haende: 0, kinder: false, tut: Stehen, dauer: 0., ware: None, taler: 0, folgen: &[] };
const fn geht(haende: u8, tut: Haltung, dauer: f32, folgen: &'static [Folge]) -> Weg {
    Weg { haende, tut, dauer, folgen, ..W }
}
const fn kostet(ware: Ware, n: u16, w: Weg) -> Weg {
    Weg { ware: Some((ware, n)), ..w }
}
/// All of them. The words stand in bild/src/texte/winter.rs.
pub const ANLAESSE: [Anlass; 19] = [
    Anlass {
        lage: Lage::Schneelast,
        drang: Drang::Jetzt,
        frist: 6.,
        ruht: 1,
        wege: &[geht(2, Fegen, 45., &[]), kostet(Stamm, 2, geht(1, Haemmern, 40., &[Gestuetzt]))],
        stumm: &[Bruch(0.6)],
    },
    Anlass {
        lage: Lage::Brunnen,
        drang: Drang::Bald,
        frist: 8.,
        ruht: 1,
        wege: &[kostet(Brennholz, 3, geht(1, Frieren, 25., &[Dorf(0.05)])), geht(2, Eishacken, 60., &[])],
        stumm: &[Steckt(0.3), Dorf(-0.05)],
    },
    Anlass {
        lage: Lage::Woelfe,
        drang: Drang::Bald,
        frist: 7.,
        ruht: 2,
        wege: &[kostet(Brennholz, 4, geht(1, Hacken, 25., &[Dorf(0.05)])), geht(3, Rufen, 70., &[]), Weg { folgen: &[Waldruhe(20.)], ..W }],
        stumm: &[Waldruhe(10.), Dorf(-0.1)],
    },
    Anlass {
        lage: Lage::Holz,
        drang: Drang::Jetzt,
        frist: 10.,
        ruht: 1,
        wege: &[kostet(Stamm, 3, geht(1, Hacken, 60., &[Gibt(Brennholz, 12)])), geht(4, Aufnehmen, 80., &[Gibt(Brennholz, 10), Steckt(0.25)])],
        stumm: &[],
    },
    Anlass {
        lage: Lage::Stube,
        drang: Drang::Bald,
        frist: 8.,
        ruht: 2,
        wege: &[kostet(Bier, 1, geht(1, Anstossen, 14., &[Haus(0.2)])), geht(1, Reden, 20., &[Haus(-0.05), Dorf(0.03)]), Weg { folgen: &[Trennt], ..W }],
        stumm: &[Zank(2.)],
    },
    Anlass {
        lage: Lage::Krank,
        drang: Drang::Jetzt,
        frist: 8.,
        ruht: 1,
        wege: &[kostet(Kohl, 2, geht(1, Klopfen, 8., &[Genesen(0.7), Haus(0.1)])), Weg { taler: 8, haende: 1, tut: Klopfen, dauer: 8., folgen: &[Genesen(1.)], ..W }],
        stumm: &[Steckt(0.4)],
    },
    Anlass {
        lage: Lage::Nachbar,
        drang: Drang::Bald,
        frist: 10.,
        ruht: 4,
        wege: &[Weg { folgen: &[Borgt], ..W }, geht(3, Heben, 40., &[Gibt(Kohl, 14), Gunst(-2), Steckt(0.2)]), Weg { folgen: &[Dorf(-0.05)], ..W }],
        stumm: &[],
    },
    Anlass {
        lage: Lage::Schneewege,
        drang: Drang::Kann,
        frist: 6.,
        ruht: 1,
        wege: &[geht(5, Fegen, 60., &[Geraeumt(1.)]), Weg { kinder: true, haende: 3, tut: Fegen, dauer: 50., folgen: &[Geraeumt(0.5), Dorf(0.05), Steckt(0.1)], ..W }],
        stumm: &[],
    },
    Anlass {
        lage: Lage::Maeuse,
        drang: Drang::Bald,
        frist: 8.,
        ruht: 2,
        wege: &[geht(2, Heben, 50., &[]), kostet(Korn, 3, geht(1, Fegen, 15., &[Dorf(0.1)]))],
        stumm: &[Frisst(Korn, 6)],
    },
    Anlass {
        lage: Lage::Kalt,
        drang: Drang::Jetzt,
        frist: 5.,
        ruht: 0,
        wege: &[Weg { folgen: &[Rueckt, Haus(0.15)], ..W }, kostet(Stamm, 1, geht(1, Hacken, 25., &[Gibt(Brennholz, 4)]))],
        stumm: &[],
    },
    Anlass {
        lage: Lage::Winterarbeit,
        drang: Drang::Kann,
        frist: 10.,
        ruht: 1,
        wege: &[geht(3, Weben, 60., &[Taler(6)]), geht(2, Schmieden, 60., &[Geschirr(0.35)]), geht(3, Aufnehmen, 70., &[Gibt(Brennholz, 6)])],
        stumm: &[],
    },
    Anlass {
        lage: Lage::Eisfang,
        drang: Drang::Kann,
        frist: 8.,
        ruht: 1,
        wege: &[geht(4, Heben, 80., &[Gibt(Fisch, 8)]), Weg { kinder: true, haende: 3, tut: Heben, dauer: 60., folgen: &[Gibt(Fisch, 3), Dorf(0.05), Steckt(0.1)], ..W }],
        stumm: &[],
    },
    Anlass {
        lage: Lage::Lichtabend,
        drang: Drang::Kann,
        frist: 5.,
        ruht: 1,
        wege: &[kostet(Bier, 2, geht(1, Anstossen, 20., &[Dorf(0.12)])), kostet(Wolle, 3, geht(3, Naehen, 70., &[Gibt(Tuch, 1), Dorf(0.03)])), Weg { folgen: &[Dorf(-0.03)], ..W }],
        stumm: &[],
    },
    Anlass {
        lage: Lage::Glatteis,
        drang: Drang::Bald,
        frist: 6.,
        ruht: 1,
        wege: &[geht(2, Fegen, 50., &[]), kostet(Brennholz, 2, geht(1, Frieren, 25., &[Dorf(0.05)]))],
        stumm: &[Steckt(0.35)],
    },
    Anlass {
        lage: Lage::Frostkohl,
        drang: Drang::Bald,
        frist: 8.,
        ruht: 2,
        wege: &[geht(2, Heben, 50., &[]), kostet(Kohl, 4, geht(1, Fegen, 15., &[Dorf(0.1)]))],
        stumm: &[Frisst(Kohl, 6)],
    },
    Anlass {
        lage: Lage::Duenneis,
        drang: Drang::Bald,
        frist: 6.,
        ruht: 2,
        wege: &[geht(1, Zeigen, 40., &[Dorf(0.05)]), Weg { folgen: &[Dorf(-0.05)], ..W }],
        stumm: &[Steckt(0.35)],
    },
    Anlass { lage: Lage::Russ, drang: Drang::Bald, frist: 7., ruht: 2, wege: &[geht(2, Fegen, 45., &[]), Weg { folgen: &[Haus(-0.12)], ..W }], stumm: &[Steckt(0.35)] },
    Anlass { lage: Lage::Vieh, drang: Drang::Bald, frist: 8., ruht: 2, wege: &[kostet(Korn, 2, geht(1, Saeen, 25., &[])), geht(3, Fegen, 60., &[])], stumm: &[Dorf(-0.08)] },
    Anlass {
        lage: Lage::Alte,
        drang: Drang::Bald,
        frist: 8.,
        ruht: 2,
        wege: &[kostet(Wolle, 1, geht(2, Naehen, 50., &[Haus(0.2)])), kostet(Brennholz, 2, geht(1, Klopfen, 8., &[Haus(0.1)])), geht(1, Reden, 40., &[Haus(0.05), Steckt(0.1)])],
        stumm: &[Steckt(0.3), Haus(-0.1)],
    },
];
pub fn anlass(l: Lage) -> &'static Anlass {
    ANLAESSE.iter().find(|a| a.lage == l).unwrap_or(&ANLAESSE[0])
}
/// Cabbage from the neighbour, and what he wants back.
pub const GELIEHEN: (u16, u16) = (18, 24);
/// So many wait for a word at the same time, and so many hours lie between two new ones.
pub const ZUGLEICH: usize = 2;
const ABSTAND: f64 = 1.;
/// Hours those who were sent may take before it is over.
const LAENGSTENS: f32 = 5.;

/// One of them as it stands in the world.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Offen {
    pub id: u32,
    pub lage: Lage,
    pub ort: Ort,
    pub haus: Option<u32>,
    pub mensch: Option<u32>,
    pub bis: f64,
    /// What was decided, and who is on it.
    #[serde(default)]
    pub wahl: Option<u8>,
    #[serde(default)]
    wer: Vec<u32>,
    #[serde(default)]
    fertig: u8,
}
/// How much everybody gets.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Hash, Serialize, Deserialize)]
pub enum Ration {
    #[default]
    Voll,
    Knapp,
    Not,
}
impl Ration {
    /// What is left of a full bowl.
    pub fn teil(self) -> f32 {
        [1., 0.75, 0.5][self as usize]
    }
}
/// What holds until the lord says otherwise.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct Ordnung {
    pub ration: Ration,
    /// Houses with children or somebody ill burn as they need, all others less.
    pub kinder_zuerst: bool,
    /// Small families share a hearth.
    pub zusammen: bool,
    /// Whoever has no fire comes into the hall of the castle.
    pub halle: bool,
}
/// What the others burn then, and how cold it stays with them.
const SPARSAM: f32 = 0.6;
pub const KUEHL: f32 = 0.4;
/// What a family burns at a hearth it shares.
const GETEILT: f32 = 0.5;
/// How far one moves with bed and pot.
const NAH: f32 = 70.;

impl Welt {
    /// What stands open and what is being done about it.
    pub fn brunnenfeuer(&self) -> Option<Ort> {
        self.winter.brunnen.1.filter(|_| self.zeit < self.winter.brunnen.0)
    }
    pub fn brunneneis(&self) -> f32 {
        if self.zeit < self.winter.brunnen.0 { 0. } else { self.eis.dick }
    }
    pub fn winterlagen(&self) -> &[Offen] {
        &self.winter.lagen
    }
    pub fn winterordnung(&self) -> Ordnung {
        self.winter.ordnung
    }
    /// How deep the fresh snow lies on the ways, 0 to 1.
    pub fn schneetief(&self) -> f32 {
        self.winter.tief
    }
    pub(crate) fn waldruhe(&self) -> bool {
        self.zeit < self.winter.waldruhe
    }
    /// How much of the usual this family burns.
    pub(crate) fn sparfeuer(&self, h: &crate::Haushalt) -> f32 {
        self.sparfeuer_bei(h, &self.winter.ordnung, &[])
    }
    /// The same if the lord ordered it like this and these families moved to those houses.
    fn sparfeuer_bei(&self, h: &crate::Haushalt, o: &Ordnung, paare: &[(u32, u32)]) -> f32 {
        let zieht = paare.iter().any(|p| p.0 == h.id || Some(p.1) == h.haus);
        let teilt = if zieht || h.unter.is_some() || self.haushalte.iter().any(|x| x.unter.is_some() && x.unter == h.haus) { GETEILT } else { 1. };
        let hat = |id: u32| self.leute.iter().any(|m| m.haushalt == id && m.tot().is_none() && (m.wer == Wer::Kind || m.krank()));
        let leck = if h.unter.is_none() && h.haus.and_then(|b| self.bau(b)).is_some_and(|b| b.schaden > 0.) { 1.5 } else { 1. };
        teilt * leck * if self.kuehl_bei(h, o) && !hat(h.id) { SPARSAM } else { 1. }
    }
    fn kuehl(&self, h: &crate::Haushalt) -> bool {
        self.kuehl_bei(h, &self.winter.ordnung)
    }
    fn kuehl_bei(&self, h: &crate::Haushalt, o: &Ordnung) -> bool {
        o.kinder_zuerst && self.jahreszeit() == 3 && h.kind.is_none()
    }
    /// It is cool there, but nobody freezes.
    pub(crate) fn bleibt_kuehl(&self, h: &crate::Haushalt) -> bool {
        self.kuehl(h) && self.sparfeuer(h) < GETEILT.max(SPARSAM) + 0.01 && h.unter.is_none()
    }
    /// From now on it is done like this. Not every family saves its first load on the same evening, but some do tonight.
    pub(crate) fn winter_ordnen(&mut self, o: Ordnung) {
        self.winter.ordnung = o;
        self.haushalte.iter_mut().filter(|h| h.gespart == 0.).for_each(|h| h.gespart = (h.id as f32 * 0.618).fract());
    }
    /// Loads for tonight: smaller helpings add up to a load that stays in store.
    pub(crate) fn kelle(&mut self, i: usize, voll: u16) -> u16 {
        let teil = self.ration().teil();
        let h = &mut self.haushalte[i];
        h.gespart += (1. - teil) * voll as f32;
        let weniger = (h.gespart as u16).min(voll);
        h.gespart -= weniger as f32;
        voll - weniger
    }
    /// Once a second: how deep it lies, and who has finished what he was sent for.
    pub(crate) fn winter_sekunde(&mut self) {
        let zeit = self.uhr();
        let frei = if self.zeit < self.winter.geraeumt.1 { 1. - self.winter.geraeumt.0 } else { 1. };
        self.winter.tief = self.himmel().schneetief(zeit) * frei;
        for i in (0..self.winter.lagen.len()).rev() {
            let o = self.winter.lagen[i].clone();
            let a = anlass(o.lage);
            let Some(k) = o.wahl else {
                let gilt = self.lage_steht(&o);
                if self.zeit > o.bis || !gilt {
                    self.winter.lagen.remove(i);
                    if gilt {
                        self.winter_traegt(&o, a.stumm);
                        self.melde(Was::Winter(o.lage, None), o.ort);
                    }
                }
                continue;
            };
            let weg = &a.wege[k as usize % a.wege.len()];
            // Called away in between or fallen ill: the others do it, and if nobody is left it was in vain.
            let dran = |id: &u32| self.wer(*id).is_some_and(|m| m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Winter(x)) if *x == o.id)));
            let noch = o.wer.iter().any(dran) && self.zeit < o.bis;
            if !noch {
                self.winter.lagen.remove(i);
                let folgen = if o.fertig > 0 || weg.haende == 0 { weg.folgen } else { a.stumm };
                if o.lage == Lage::Brunnen && o.fertig > 0 {
                    let feuer = (k == 0).then(|| self.im_freien([o.ort[0] + 2.8, o.ort[1]], 0.9));
                    self.winter.brunnen = (self.zeit + TAG as f64, feuer);
                }
                self.winter_traegt(&o, folgen);
                self.melde(Was::Winter(o.lage, (o.fertig > 0 || weg.haende == 0).then_some(k)), o.ort);
            }
        }
    }
    pub(crate) fn wintertat(&mut self, id: u32) {
        if let Some(o) = self.winter.lagen.iter_mut().find(|o| o.id == id) {
            o.fertig = o.fertig.saturating_add(1);
        }
    }
    /// The trouble may go by itself: the sick one gets up, the thaw comes.
    fn lage_steht(&self, o: &Offen) -> bool {
        if o.haus.is_some_and(|id| self.bau(id).is_none_or(|b| !b.fertig()))
            || o.mensch.is_some_and(|id| self.wer(id).is_none_or(|m| m.tot().is_some() || m.fort || Some(self.heim(m.haushalt)) != o.haus))
        {
            return false;
        }
        match o.lage {
            Lage::Brunnen => self.brunneneis() >= 5. && !self.hat(Brunnenhaus),
            Lage::Krank => o.mensch.and_then(|m| self.wer(m)).is_some_and(|m| m.krank() && m.tot().is_none()),
            Lage::Kalt => o.haus.is_some_and(|b| !self.hat_rauch(b)),
            Lage::Schneelast => o.haus.and_then(|b| self.bau(b)).is_some_and(|b| b.heil()),
            Lage::Stube => o.haus.is_some() && self.haushalte.iter().any(|h| h.unter == o.haus),
            Lage::Frostkohl => o.haus.and_then(|id| self.bau(id)).is_some_and(|b| b.lager[Kohl] > 0),
            Lage::Maeuse => o.haus.and_then(|id| self.bau(id)).is_some_and(|b| b.lager[Korn] > 0),
            Lage::Alte => o.mensch.and_then(|id| self.wer(id)).is_some_and(|m| !m.krank()),
            Lage::Winterarbeit => self.verschneite_aecker(),
            _ => true,
        }
    }
    fn verschneite_aecker(&self) -> bool {
        self.hat(Acker) && self.himmel().schneetief(self.uhr()) > 0.1
    }
    /// Every hour of the day: does something new come up, and who sleeps where tonight?
    pub(crate) fn winterlage_stunde(&mut self, h: u32) {
        if self.steht.is_some() {
            return;
        }
        if self.jahreszeit() != 3 {
            // With the thaw everybody goes home, and what was agreed for the winter is over. How much is in the bowl stays only
            // if the lord has set it himself.
            if self.im_jahr() == 0 && h == 6 {
                self.haushalte.iter_mut().for_each(|h| h.unter = None);
                let ration = if std::mem::take(&mut self.regie.knappe_schuesseln) { Ration::Voll } else { self.winter.ordnung.ration };
                self.winter.ordnung = Ordnung { ration, ..Default::default() };
                self.winter.gestuetzt.clear();
            }
            return;
        }
        self.quartiere(h == 16);
        if h == 17 {
            self.wetter_ansagen();
        }
        let wartet = self.winter.lagen.iter().filter(|o| o.wahl.is_none()).count();
        let eben = self.zeit - self.winter.letzte < ABSTAND * TAG as f64 / 24.;
        if self.ohne_vorfaelle || !(7..=19).contains(&h) || wartet >= ZUGLEICH || eben || self.alarm() || self.rang < Rang::Hofdorf {
            return;
        }
        let tag = self.tag();
        let ruht = |a: &&Anlass| {
            self.winter.lagen.iter().all(|o| o.lage != a.lage) && self.winter.zuletzt.iter().all(|z| z.0 != a.lage || z.1 + a.ruht.max((a.drang < Drang::Jetzt) as u32) < tag + 1)
        };
        // The more pressing first, and of these the one that has rested longest.
        let seit = |l: Lage| self.winter.zuletzt.iter().find(|z| z.0 == l).map_or(0, |z| z.1 + 1);
        let mut v: Vec<&Anlass> = ANLAESSE.iter().filter(ruht).collect();
        v.sort_by_key(|a| (std::cmp::Reverse(a.drang), seit(a.lage), (a.lage as u32 * 7 + tag * 5) % 11));
        let Some((a, (ort, haus, mensch))) = v.into_iter().find_map(|a| Some((a, self.lageplatz(a.lage)?))) else { return };
        self.naechste += 1;
        let o = Offen { id: self.naechste, lage: a.lage, ort, haus, mensch, bis: self.zeit + (a.frist * TAG / 24.) as f64, wahl: None, wer: vec![], fertig: 0 };
        // Where there is nothing to choose nobody is asked.
        if (0..a.wege.len() as u8).filter(|&k| self.winterweg_geht(&o, k)).count() == 0 {
            self.naechste -= 1;
            return;
        }
        self.winter.letzte = self.zeit;
        self.winter.zuletzt.retain(|z| z.0 != a.lage);
        self.winter.zuletzt.push((a.lage, tag));
        let ort = o.ort;
        self.winter.lagen.push(o);
        self.melde(Was::Winterlage(a.lage), ort);
        self.anlass();
    }
    /// Sharp frost or heavy snow in the coming night, told while there is still time to fetch wood.
    fn wetter_ansagen(&mut self) {
        let zeit = self.uhr();
        let himmel = self.himmel();
        let hoechstes = |f: fn(crate::wetter::Himmel, f64) -> f32| (0..15).map(|k| f(himmel, zeit + (k as f32 * TAG / 24.) as f64)).fold(0., f32::max);
        let (frost, schnee) = (hoechstes(crate::wetter::Himmel::kaelte), hoechstes(crate::wetter::Himmel::schneetief));
        let ort = self.bauten[0].tuer();
        if frost > 1.35 {
            self.melde(Was::Nachtwetter(false), ort);
        } else if schnee > 0.7 && self.himmel().schneetief(zeit) < 0.5 {
            self.melde(Was::Nachtwetter(true), ort);
        }
    }
    /// Whether it fits now, and where it is: the place, the house and the person it is about.
    fn lageplatz(&self, l: Lage) -> Option<(Ort, Option<u32>, Option<u32>)> {
        let tag = self.tag();
        let los = |n: usize, k: u32| (tag.wrapping_mul(2654435761).wrapping_add(k * 40503) >> 8) as usize % n.max(1);
        let vor = |id: u32| self.bau(id).map(|b| (b.tuer(), Some(id), None));
        let fuettert = self.dorf().filter(|m| m.haltung != Tot).count().max(1) as f32;
        match l {
            Lage::Schneelast => {
                let hat = |b: &&crate::Bau| {
                    b.fertig() && !b.abriss && b.heil() && !b.art.wehr() && !b.art.offen() && !b.art.burgteil() && !matches!(b.art, Burg | Weg | Marktplatz) && b.dach.is_some()
                };
                let v: Vec<u32> = self.bauten.iter().filter(hat).map(|b| b.id).filter(|b| !self.winter.gestuetzt.contains(b)).collect();
                (self.himmel().schneetief(self.uhr()) >= 0.55 && !v.is_empty()).then(|| vor(v[los(v.len(), 1)])).flatten()
            }
            Lage::Brunnen => {
                let c = crate::hof::PLATZ;
                let verbaut = self.bauten.iter().any(|b| b.id != self.bauten[0].id && (b.drin(c, 0.5) || b.im_garten(c, 0.3)));
                (self.brunneneis() >= 5. && !verbaut && !self.hat(Brunnenhaus) && self.himmel().kaelte(self.uhr()) > 1.).then_some((c, None, None))
            }
            Lage::Woelfe => {
                let f = &self.winter.faehrte;
                let holt = self.bauten.iter().any(|b| b.art == Holzfaeller && self.haende(b.id) > 0);
                (!f.is_empty() && holt).then(|| (f[f.len() / 2], None, None))
            }
            Lage::Holz => {
                let a = self.winteraussicht();
                let b = self.bauten.iter().find(|b| b.art == Holzfaeller && b.fertig()).or_else(|| self.bauten.iter().find(|b| b.art == Lager && b.fertig()))?;
                (a.holz < a.winter && a.holz < 3.).then_some((b.tuer(), None, None))
            }
            Lage::Stube => {
                let h = self
                    .haushalte
                    .iter()
                    .filter(|h| h.unter.is_some_and(|b| b != self.bauten[0].id))
                    .nth(los(3, 2) % 2)
                    .or_else(|| self.haushalte.iter().find(|h| h.unter.is_some()))?;
                vor(h.unter?)
            }
            Lage::Krank => {
                let m = self.dorf().find(|m| m.krank() && m.tot().is_none() && m.wund() == 0)?;
                let b = self.heim(m.haushalt);
                Some((self.bau(b)?.tuer(), Some(b), Some(m.id)))
            }
            Lage::Nachbar => {
                let a = self.winteraussicht();
                let frei = self.schuld == 0 && self.nachbarfuhre.da.is_none();
                (frei && a.essen < a.winter + 1. && a.essen < 5. && fuettert > 8.).then(|| (self.eingang(), None, None))
            }
            Lage::Schneewege => (self.schneetief() > 0.65).then(|| (crate::hof::PLATZ, None, None)),
            Lage::Maeuse => {
                let b = self.bauten.iter().filter(|b| matches!(b.art, Lager | Muehle | Bauernhof) && b.fertig()).max_by_key(|b| b.lager[Korn])?;
                (b.lager[Korn] >= 12).then_some((b.tuer(), Some(b.id), None))
            }
            Lage::Kalt => {
                let h = self
                    .haushalte
                    .iter()
                    .find(|h| h.kalt > 0.3 && h.unter.is_none() && h.haus.is_some() && !self.winter.lagen.iter().any(|o| o.haus == h.haus) && self.ohne_feuer(h))?;
                vor(h.haus?)
            }
            Lage::Eisfang => {
                let b = self.bauten.iter().find(|b| b.art == Fischer && b.fertig() && self.eis_haelt(b.eisloch(0), TAG / 3.))?;
                vor(b.id)
            }
            // Only when the lights go on, and where there is something to share out.
            Lage::Lichtabend => {
                let b = self.bauten.iter().find(|b| b.art == Taverne && b.fertig()).unwrap_or(&self.bauten[0]);
                (self.stunde() >= 14.5 && (self.greifbar_im_lager(Bier) >= 2 || self.greifbar_im_lager(Wolle) >= 3)).then(|| (b.tuer(), Some(b.id), None))
            }
            Lage::Glatteis => {
                let ort = self.bauten.iter().find(|b| b.art == Marktplatz && b.fertig()).map_or(crate::hof::PLATZ, |b| b.tuer());
                (self.himmel().kaelte(self.uhr()) > 1.1 && self.schneetief() < 0.4).then_some((ort, None, None))
            }
            Lage::Frostkohl => {
                let b = self.bauten.iter().filter(|b| matches!(b.art, Lager | Burg) && b.fertig()).max_by_key(|b| b.lager[Kohl])?;
                (b.lager[Kohl] >= 16 && self.himmel().kaelte(self.uhr()) > 1.1).then_some((b.tuer(), Some(b.id), None))
            }
            Lage::Duenneis => {
                let kinder = self.dorf().filter(|m| m.wer == Wer::Kind && m.tot().is_none() && !m.krank()).count();
                let b = self.bauten.iter().find(|b| b.art == Fischer && b.fertig() && !self.eis_haelt(b.eisloch(0), 0.))?;
                (kinder >= 2 && self.eis.dick >= 2.).then_some((b.tuer(), None, None))
            }
            Lage::Russ => {
                let v: Vec<u32> =
                    self.haushalte.iter().filter(|h| h.unter.is_none() && h.glut > 0.).filter_map(|h| h.haus).filter(|&b| self.bau(b).is_some_and(|b| b.heil())).collect();
                (!v.is_empty()).then(|| vor(v[los(v.len(), 3)])).flatten()
            }
            Lage::Vieh => {
                let b = self.bauten.iter().find(|b| b.art == Weide && b.fertig())?;
                (self.himmel().schneetief(self.uhr()) >= 0.45).then(|| vor(b.id)).flatten()
            }
            Lage::Alte => {
                let v: Vec<&crate::Mensch> = self.dorf().filter(|m| m.id != 0 && m.alt() && !m.krank() && m.tot().is_none()).collect();
                let m = v.get(los(v.len(), 4)).filter(|_| self.himmel().kaelte(self.uhr()) > 1.)?;
                let b = self.heim(m.haushalt);
                Some((self.bau(b)?.tuer(), Some(b), Some(m.id)))
            }
            Lage::Winterarbeit => {
                if !self.verschneite_aecker() {
                    return None;
                }
                let b = self.bauten.iter().find(|b| b.art == Bauernhof && b.fertig())?;
                vor(b.id)
            }
        }
    }
    /// Whether this way is open: hands, goods, thalers.
    pub fn winterweg_geht(&self, o: &Offen, k: u8) -> bool {
        if !self.lage_steht(o) {
            return false;
        }
        let Some(w) = anlass(o.lage).wege.get(k as usize) else { return false };
        let da = w.ware.is_none_or(|(x, n)| self.greifbar_im_lager(x) >= n as u32) && self.taler >= w.taler;
        let platz = !w.folgen.contains(&Rueckt) || o.haus.is_some_and(|h| self.obdach(h).is_some());
        let wagen = !w.folgen.contains(&Borgt) || self.schuld == 0 && self.nachbarfuhre.da.is_none();
        da && platz && wagen && self.winterhelfer(o.ort, w).len() >= (w.haende as usize).min(1)
    }
    /// What the stores can give at once.
    fn greifbar_im_lager(&self, w: Ware) -> u32 {
        self.bauten.iter().filter(|b| b.fertig() && b.art.lager()).map(|b| self.uebrig(b, w) as u32).sum()
    }
    fn winterhelfer(&self, ort: Ort, w: &Weg) -> Vec<u32> {
        if !w.kinder {
            let mut v = self.helfer(ort, &[]);
            v.truncate(w.haende as usize);
            return v;
        }
        let spielt = |m: &&crate::Mensch| m.wer == Wer::Kind && !m.krank() && m.tot().is_none() && Self::rufbar(m) && !Self::beauftragt(m);
        self.dorf().filter(spielt).map(|m| m.id).take(w.haende as usize).collect()
    }
    /// The lord has decided. Those who are nearest and free go and do it.
    pub(crate) fn winter_entscheide(&mut self, id: u32, k: u8) -> bool {
        let Some(i) = self.winter.lagen.iter().position(|o| o.id == id && o.wahl.is_none()) else { return false };
        let o = self.winter.lagen[i].clone();
        if !self.winterweg_geht(&o, k) {
            return false;
        }
        let w = anlass(o.lage).wege[k as usize];
        if w.taler > 0 {
            self.bucht(crate::kasse::Posten::Einkauf, -w.taler);
        }
        let mut gerufen = vec![];
        for (n, wer) in self.winterhelfer(o.ort, &w).into_iter().enumerate() {
            let mut p = vec![];
            // What it takes is fetched from the store first.
            if n == 0
                && let Some((x, menge)) = w.ware
            {
                let lager = self.bauten.iter().filter(|b| b.fertig() && b.art.lager() && self.uebrig(b, x) > 0);
                if let Some(b) = lager.min_by(|a, b| abstand(a.ort, o.ort).total_cmp(&abstand(b.ort, o.ort))) {
                    p.extend([Tun::Geh(b.tuer()), Tun::Schau(b.ort), Tun::Tu(Heben, 1.4, Wirkung::Nichts)]);
                }
                self.nimm_irgendwo(x, menge);
            }
            let s = n as f32 * 2.1;
            let platz = self.im_freien([o.ort[0] + 1.2 * s.sin(), o.ort[1] + 1.2 * s.cos()], 0.5);
            let hin = o.haus.and_then(|b| self.bau(b)).map_or(o.ort, |b| b.ort);
            p.extend([Tun::Geh(platz), Tun::Schau(hin), Tun::Tu(w.tut, w.dauer, Wirkung::Winter(o.id))]);
            if self.rufe(wer, p) {
                gerufen.push(wer);
            }
        }
        let bis = self.zeit + (LAENGSTENS * TAG / 24.) as f64;
        let o = &mut self.winter.lagen[i];
        (o.wahl, o.wer, o.bis) = (Some(k), gerufen, bis);
        true
    }
    fn winter_traegt(&mut self, o: &Offen, folgen: &[Folge]) {
        let familie = |w: &Welt| match o.mensch.and_then(|m| w.wer(m)) {
            Some(m) => vec![m.haushalt],
            None => w.haushalte.iter().filter(|h| Some(w.heim(h.id)) == o.haus).map(|h| h.id).collect(),
        };
        for &f in folgen {
            match f {
                Bruch(p) => {
                    if self.zufall.zahl() < p
                        && let Some(b) = o.haus.and_then(|b| self.bau_mut(b))
                    {
                        b.schaden = b.schaden.max(0.24);
                        self.melde(Was::Dachbruch, o.ort);
                    }
                }
                Gestuetzt => self.winter.gestuetzt.extend(o.haus),
                Steckt(p) => {
                    if self.zufall.zahl() < p {
                        let hier = familie(self);
                        let v: Vec<u32> =
                            self.dorf().filter(|m| !m.krank() && m.tot().is_none() && m.id != 0 && (hier.is_empty() || hier.contains(&m.haushalt))).map(|m| m.id).collect();
                        if !v.is_empty() {
                            let id = v[self.zufall.unter(v.len())];
                            self.erkranken(id);
                        }
                    }
                }
                Genesen(p) => {
                    if self.zufall.zahl() < p
                        && let Some(m) = self.leute.iter_mut().find(|m| Some(m.id) == o.mensch)
                    {
                        m.genesen();
                        let (name, ort) = (m.name.clone(), m.ort);
                        self.melde(Was::Gesund(name), ort);
                    }
                }
                Dorf(wie) => self.haushalte.iter_mut().for_each(|h| h.dank = (h.dank + wie).clamp(-1., 1.)),
                Haus(wie) => familie(self).into_iter().for_each(|h| self.geholfen(h, wie)),
                Zank(tage) => {
                    let v = familie(self);
                    self.haushalte.iter_mut().filter(|h| v.contains(&h.id)).for_each(|h| h.zank = h.zank.max(tage));
                }
                Gibt(w, n) => {
                    self.buch.rein[w as usize] += n as i64;
                    let mut rest = n;
                    while rest > 0 {
                        let k = rest.min(w.last().max(2));
                        self.lege_dazu(o.ort, w, k);
                        rest -= k;
                    }
                }
                Frisst(was, einer) => {
                    let n = o.haus.and_then(|b| self.bau(b)).map_or(0, |b| self.uebrig(b, was) / einer);
                    if n > 0
                        && let Some(b) = o.haus.and_then(|b| self.bau_mut(b))
                    {
                        b.lager[was] -= n;
                        self.verbrauche(was, n);
                        self.melde(Was::Verdorben(was, n), o.ort);
                    }
                }
                Waldruhe(stunden) => self.winter.waldruhe = self.zeit + (stunden * TAG / 24.) as f64,
                Geraeumt(ganz) => {
                    // Until the next snow falls on it, and never longer than two days.
                    let neu = (1..48).find(|&k| self.himmel().faellt(self.uhr() + (k as f32 * TAG / 24.) as f64)).unwrap_or(48);
                    self.winter.geraeumt = (ganz, self.zeit + ((neu + 3) as f32 * TAG / 24.) as f64);
                }
                Trennt => {
                    self.haushalte.iter_mut().filter(|h| h.unter.is_some() && h.unter == o.haus).for_each(|h| h.unter = None);
                    self.winter.getrennt = self.tag() + 2;
                }
                Rueckt => {
                    let zu = o.haus.and_then(|b| self.obdach(b));
                    for h in self.haushalte.iter().filter(|h| h.haus == o.haus && h.haus.is_some()).map(|h| h.id).collect::<Vec<_>>() {
                        zu.into_iter().for_each(|zu| self.umquartieren(h, zu));
                    }
                }
                Borgt => {
                    let (menge, zurueck) = GELIEHEN;
                    self.nachbarfuhre.da = Some(Bestellung::geborgt(Kohl, menge, self.tag() + 1));
                    (self.schuld, self.schuldware) = (zurueck, Kohl);
                    self.geliehen = Some(self.jahr());
                }
                Gunst(wie) => {
                    let h = crate::herren::Herr::ALLE.into_iter().min_by_key(|h| self.herren.gunst[*h as usize]).unwrap_or(crate::herren::Herr::ALLE[0]);
                    let g = &mut self.herren.gunst[h as usize];
                    *g = (*g + wie).clamp(-3, 5);
                }
                Taler(n) => self.bucht(crate::kasse::Posten::Dank, n),
                Geschirr(wie) => self.bauten.iter_mut().filter(|b| b.fertig()).for_each(|b| b.geschirr = (b.geschirr + wie).min(1.)),
            }
        }
    }
    fn erkranken(&mut self, id: u32) {
        let Some(m) = self.leute.iter_mut().find(|m| m.id == id) else { return };
        m.erkranken();
        let (name, ort) = (m.name.clone(), m.ort);
        self.melde(Was::Krank(name), ort);
    }
    // Who sleeps where
    fn koepfe_unter(&self, haus: u32) -> usize {
        self.dorf().filter(|m| m.tot().is_none() && self.heim(m.haushalt) == haus).count()
    }
    /// The nearest warm hearth with room for those of this house, else the hall of the castle.
    fn obdach(&self, haus: u32) -> Option<u32> {
        let b = self.bau(haus)?;
        let n = self.koepfe_unter(haus);
        let burg = self.bauten[0].id;
        let warm = |x: &&crate::Bau| {
            x.id != haus
                && x.art == Wohnhaus
                && x.fertig()
                && x.heil()
                && abstand(x.ort, b.ort) < NAH
                && self.hat_rauch(x.id)
                && self.koepfe_unter(x.id) + n <= BETTEN + 2
                && !self.glimmt_nur(x.id)
        };
        let nah = self.bauten.iter().filter(warm).min_by(|p, q| abstand(p.ort, b.ort).total_cmp(&abstand(q.ort, b.ort)));
        // A camp has no hall.
        nah.map(|b| b.id).or((!self.lagerplatz()).then_some(burg)).filter(|&z| z != haus)
    }
    /// The family takes what it can carry along and sleeps there from now on.
    fn umquartieren(&mut self, h: u32, zu: u32) {
        let alt = self.heim(h);
        if alt == zu || self.bau(zu).is_none() {
            return;
        }
        if let Some(x) = self.haushalte.iter_mut().find(|x| x.id == h) {
            x.unter = Some(zu);
        }
        let Some((tuer, lager)) = self.bau(alt).map(|b| (b.tuer(), b.lager.clone())) else { return };
        let leute: Vec<u32> = self.dorf().filter(|m| m.haushalt == h && m.tauglich() && !self.ist_wache(m)).map(|m| m.id).collect();
        let waren = Ware::ESSEN.into_iter().chain([Brennholz]).filter(|&w| lager[w] > 0).collect::<Vec<_>>();
        for (id, w) in leute.into_iter().zip(waren) {
            let n = lager[w].min(w.last());
            let mut p = std::collections::VecDeque::new();
            self.hole(&mut p, crate::welt::Stelle::Bau(alt), tuer, w, n);
            self.bringe(&mut p, zu, w, n);
            self.rufe(id, p.into());
        }
    }
    /// Once a day, before supper, families move together as agreed; every hour it is seen to that nobody lives with somebody who is gone.
    fn quartiere(&mut self, abend: bool) {
        let burg = self.bauten[0].id;
        let ord = self.winter.ordnung;
        let steht = |w: &Welt, b: u32| b == burg || w.bau(b).is_some_and(|x| x.fertig() && !x.abriss && w.haushalte.iter().any(|h| h.haus == Some(b) && h.unter.is_none()));
        for i in 0..self.haushalte.len() {
            if self.haushalte[i].unter.is_some_and(|b| !steht(self, b)) {
                self.haushalte[i].unter = None;
            }
        }
        if !abend || self.alarm() {
            return;
        }
        if ord.halle && !self.lagerplatz() {
            let kalt: Vec<u32> =
                self.haushalte.iter().filter(|h| h.haus.is_some() && h.unter.is_none() && !h.koffer && (h.kalt > 0.3 || self.ohne_feuer(h))).map(|h| h.id).collect();
            kalt.into_iter().for_each(|h| self.umquartieren(h, burg));
        } else {
            // The hall is closed again: whoever has a hearth of their own goes back to it, unless it is cold there.
            let zurueck: Vec<u32> = self.haushalte.iter().filter(|h| h.unter == Some(burg) && self.gibt_es(h.id, &[Kohle, Brennholz])).map(|h| h.id).collect();
            self.haushalte.iter_mut().filter(|h| zurueck.contains(&h.id)).for_each(|h| h.unter = None);
        }
        if !ord.zusammen {
            // Whoever fled a cold hearth stays until there is wood again.
            let zurueck: Vec<u32> =
                self.haushalte.iter().filter(|h| h.unter.is_some_and(|b| b != burg) && h.kalt <= 0. && self.gibt_es(h.id, &[Kohle, Brennholz])).map(|h| h.id).collect();
            self.haushalte.iter_mut().filter(|h| zurueck.contains(&h.id)).for_each(|h| h.unter = None);
            return;
        }
        if self.tag() < self.winter.getrennt {
            return;
        }
        for (h, haus) in self.zusammenziehen() {
            self.umquartieren(h, haus);
        }
    }
    /// Who would move to whom: the smallest families first, each to the nearest one that has room and has not moved itself.
    fn zusammenziehen(&self) -> Vec<(u32, u32)> {
        let kopf = |h: u32| self.dorf().filter(|m| m.haushalt == h && m.tot().is_none()).count();
        let mut klein: Vec<(usize, u32, u32)> = self.haushalte.iter().filter(|h| h.unter.is_none() && !h.koffer).filter_map(|h| Some((kopf(h.id), h.id, h.haus?))).collect();
        klein.sort();
        let mut v: Vec<(u32, u32)> = vec![];
        for &(n, h, haus) in &klein {
            let voll = |b: u32| self.haushalte.iter().any(|x| x.unter == Some(b)) || v.iter().any(|p| p.1 == b);
            let fort = |h: u32| v.iter().any(|p| p.0 == h);
            if voll(haus) || fort(h) {
                continue;
            }
            let Some(ort) = self.bau(haus).map(|b| b.ort) else { continue };
            let frei = |x: &&(usize, u32, u32)| x.1 != h && x.0 + n <= BETTEN + 2 && !voll(x.2) && !fort(x.1);
            let nah = |x: &(usize, u32, u32)| self.bau(x.2).map_or(f32::MAX, |b| abstand(b.ort, ort));
            let wirt = klein.iter().filter(frei).filter(|x| nah(x) < NAH).min_by(|a, b| nah(a).total_cmp(&nah(b))).map(|x| x.2);
            v.extend(wirt.map(|z| (h, z)));
        }
        v
    }
}
/// How long it lasts, in days from now, against how long the winter does.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Aussicht {
    pub essen: f32,
    pub holz: f32,
    /// Until the first day of spring.
    pub winter: f32,
}
/// What one angler brings home on a winter day, and how many loaves come of a load of corn. Rather too little: nobody is told of food that does not come.
const FANG: f32 = 0.6;
const LAIB: f32 = 1.;
/// Nobody looks further than that.
const WEIT: f32 = crate::kalender::JAHR as f32;
impl Welt {
    /// The one picture of the winter: food and firewood last until then, the winter until then.
    pub fn winteraussicht(&self) -> Aussicht {
        self.winteraussicht_bei(self.winter.ordnung)
    }
    /// The same if the lord ordered it like this.
    pub fn winteraussicht_bei(&self, o: Ordnung) -> Aussicht {
        let winter = crate::kalender::JAHR as f32 * (1. - self.jahresgang());
        let teil = self.ration_bei(o.ration).teil();
        let isst: f32 = self.haushalte.iter().map(|h| self.portion(h.id) as f32).sum::<f32>() * teil;
        let angler: usize = self.bauten.iter().filter(|b| b.art == Fischer && b.fertig() && b.betrieb != crate::bauen::Betrieb::Steht).map(|b| self.haende(b.id)).sum();
        let korn = self.backvorrat(|w| self.vorrat(crate::pegel::Fach::Ware(w))) as f32 * LAIB;
        let da = self.vorrat(crate::pegel::Fach::Essen) as f32 + korn;
        let weg = isst - angler as f32 * FANG;
        let essen = if weg <= 0. { WEIT } else { (da / weg).min(WEIT) };
        let paare = if o.zusammen && !self.winter.ordnung.zusammen { self.zusammenziehen() } else { vec![] };
        let feuer = self.haushalte.iter().map(|h| self.sparfeuer_bei(h, &o, &paare) * if h.tuch > 0. { 0.5 } else { 1. }).sum();
        Aussicht { essen, holz: self.brennt_noch(winter, feuer), winter }
    }
}
