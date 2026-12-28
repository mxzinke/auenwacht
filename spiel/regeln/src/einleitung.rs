//! Being taken by the hand without noticing it. Not the steward teaches, the village does: somebody waves where something is
//! to be done, a sign glows there, and that is all. Every step is one thing in one's own village. Whoever is faster overtakes it,
//! whoever does something else is not reminded, and nothing here holds anything up. Only when a step has stood for `GEDULD`
//! the steward says one sentence about it, and never a second one. It ends with the first neighbour, an hour from the start.
use crate::bauen::Art::{self, *};
use crate::stunde::{STUNDE, WINKT};
use crate::vorfall::Sache;
use crate::welt::BEGINN;
use crate::wunsch::{Anliegen, Stand as Wort};
use crate::{Ort, Welt, abstand};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Lehre {
    /// Light the fire: a click does something.
    Feuer,
    /// A forester's hut, there where somebody waves.
    Holz,
    /// What the village lives on: a jetty or a field. The first way of one's own.
    Essen,
    /// The boards from the cart are enough for one house.
    Haus,
    /// Two families want it.
    Vergabe,
    /// Those in the tent ask for a roof. A word given counts.
    Dach,
    /// Pegs and string where the castle is to stand.
    Burgplatz,
    /// Somebody rustles at the cart.
    Dieb,
    /// The castle lacks stone.
    Stein,
    /// A farm, and a field while there is time to sow; or the jetty, for whoever began with the field.
    Zweites,
    Saat,
    /// A stranger halts at the fire: one deal.
    Tausch,
    /// Looking out from the first tower.
    Turm,
    /// The neighbour lacks something.
    Bote,
    /// What the market takes, once there is one. The market says when, see `lehre_faellig`.
    Steuer,
    /// In so many days it snows. Said once, on the first morning of autumn, long after the first hour.
    Winter,
}
impl Lehre {
    pub const ALLE: [Lehre; 16] = [
        Lehre::Feuer,
        Lehre::Holz,
        Lehre::Essen,
        Lehre::Haus,
        Lehre::Vergabe,
        Lehre::Dach,
        Lehre::Burgplatz,
        Lehre::Dieb,
        Lehre::Stein,
        Lehre::Zweites,
        Lehre::Saat,
        Lehre::Tausch,
        Lehre::Turm,
        Lehre::Bote,
        Lehre::Steuer,
        Lehre::Winter,
    ];
    /// Those of the first hour. The others come when their time has come, however long that takes.
    pub fn erste_stunde(self) -> bool {
        !matches!(self, Lehre::Steuer | Lehre::Winter)
    }
    /// Somebody stands there and wants an answer, or runs away with our supper: that goes before what can be built at any time.
    fn eilt(self) -> bool {
        matches!(self, Lehre::Vergabe | Lehre::Dach | Lehre::Dieb | Lehre::Tausch | Lehre::Turm | Lehre::Bote | Lehre::Winter)
    }
}
/// If nobody lights it, one of them does it himself, seconds after the start.
const VON_ALLEIN: f64 = 60.;
/// So long a step stands before the steward says a word about it, in real seconds at the plain pace.
pub const GEDULD: f64 = 240.;
pub fn geduld(l: Lehre) -> f64 {
    match l {
        // The word about winter is all there is to it.
        Lehre::Winter => 0.,
        // He says good morning at once, and in the very beginning nobody searches for long.
        Lehre::Feuer => 3.,
        Lehre::Holz | Lehre::Essen | Lehre::Haus => 30.,
        _ => GEDULD,
    }
}
/// So long a sentence that asks for nothing stays.
const LESEZEIT: f64 = 25.;
/// So long the jetty or the field may wait before the house is shown: at minute eight there shall be smoke from it.
const ZUERST: f64 = 80.;

/// Which of them are learned, and since when each has been open.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Lehren {
    /// One bit each, with room for more of them. The names in the file are new: the eight lessons before these had other bits.
    #[serde(default, rename = "gelernt")]
    fertig: u32,
    #[serde(default, rename = "schritt")]
    dran: Option<Lehre>,
    /// Those eight, only read: all bits set means that somebody has switched them off.
    #[serde(default, rename = "fertig", skip_serializing)]
    frueher: u16,
    /// When each came up for the first time.
    #[serde(default)]
    seit: Vec<(Lehre, f64)>,
    /// Since when the present one is open without a break, and whether the steward has remarked on it this time.
    #[serde(default)]
    offen: f64,
    #[serde(default)]
    bemerkt: bool,
    /// On which of them he has said his sentence, one bit each.
    #[serde(default)]
    gesagt: u32,
    /// Who waves for the present one, where, and which way they look.
    #[serde(default)]
    winkt: Vec<(u32, Ort, Ort)>,
    /// Where it could be done, found once when it came up.
    #[serde(default)]
    orte: Vec<(Art, Ort)>,
    /// Switched off by the player.
    #[serde(default)]
    aus: bool,
}
impl Lehren {
    pub(crate) fn kann(&self, l: Lehre) -> bool {
        self.fertig >> l as u8 & 1 == 1
    }
    fn gelernt(&mut self, l: Lehre) {
        self.fertig |= 1 << l as u8;
        if self.dran == Some(l) {
            self.dran = None;
        }
    }
    fn seit(&self, l: Lehre) -> Option<f64> {
        self.seit.iter().find(|s| s.0 == l).map(|s| s.1)
    }
}
/// What a step is about, for the picture to let it glow.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Gemeint {
    pub ort: Ort,
    /// Somebody one may click on.
    pub mensch: Option<u32>,
    /// What could be built right there.
    pub art: Option<Art>,
}
impl Welt {
    /// The step that is open right now.
    pub fn lehre(&self) -> Option<Lehre> {
        // Behind the title the clock stands, and somebody may have lit it all the same.
        self.gruendung.as_ref().and_then(|g| g.lehren.dran.filter(|&l| l != Lehre::Feuer || !g.angezuendet))
    }
    /// How many are learned.
    pub fn gelernt(&self) -> usize {
        self.gruendung.as_ref().map_or(Lehre::ALLE.len(), |g| Lehre::ALLE.into_iter().filter(|&l| g.lehren.kann(l)).count())
    }
    /// As long as the village teaches, the steward gives no advice of his own accord.
    pub fn wird_gelehrt(&self) -> bool {
        self.gruendung.as_ref().is_some_and(|g| !g.lehren.aus && Lehre::ALLE.into_iter().any(|l| l.erste_stunde() && !g.lehren.kann(l)))
    }
    /// The step has stood for so long that the steward says what he sees. Once each: whoever has heard it is not told again.
    pub fn wendelin_bemerkt(&self) -> Option<Lehre> {
        let g = self.gruendung.as_ref()?;
        g.lehren.dran.filter(|_| g.lehren.bemerkt)
    }
    /// Only what has been open for so long without a break counts: whoever has just answered somebody gets his time again.
    fn wendelin_wartet(&mut self) {
        let Some((g, l)) = self.gruendung.as_ref().and_then(|g| Some((g, g.lehren.dran?))) else { return };
        if g.lehren.gesagt >> l as u8 & 1 == 0 && self.her(g.lehren.offen) >= geduld(l) {
            let g = self.gruendung.as_mut().unwrap();
            g.lehren.gesagt |= 1 << l as u8;
            g.lehren.bemerkt = true;
        }
    }
    /// Where the present step is to be done, and by whom one is asked.
    pub fn gemeint(&self) -> Vec<Gemeint> {
        let Some((g, l)) = self.gruendung.as_ref().and_then(|g| Some((g, g.lehren.dran?))) else { return vec![] };
        let hier = |ort: Ort| vec![Gemeint { ort, mensch: None, art: None }];
        let wer = |id: u32| self.wer(id).map(|m| Gemeint { ort: m.ort, mensch: Some(id), art: None });
        match l {
            Lehre::Feuer => self.feuerstelle().map_or(vec![], |f| hier(f.ort)),
            Lehre::Holz | Lehre::Essen | Lehre::Haus | Lehre::Stein | Lehre::Zweites | Lehre::Saat => {
                g.lehren.orte.iter().map(|&(a, ort)| Gemeint { ort, mensch: None, art: Some(a) }).collect()
            }
            Lehre::Burgplatz => vec![Gemeint { ort: self.bauten[0].ort, mensch: None, art: Some(Burg) }],
            Lehre::Vergabe => self.hausfrage().map_or(vec![], |f| f.paar.into_iter().filter_map(|h| self.sprecher(h)).filter_map(wer).collect()),
            Lehre::Dach => self.dachbitte().and_then(wer).into_iter().collect(),
            Lehre::Dieb => self.leute.iter().filter(|m| self.gehoerter_dieb(m)).filter_map(|m| wer(m.id)).collect(),
            Lehre::Tausch | Lehre::Bote => self.vorfall_offen().and_then(|v| wer(v.mensch)).into_iter().collect(),
            Lehre::Turm => self.burgturm().map_or(vec![], |t| hier(t.0)),
            Lehre::Steuer | Lehre::Winter => vec![],
        }
    }
    /// Whoever speaks for a household: somebody who could also be working.
    pub fn sprecher(&self, haushalt: u32) -> Option<u32> {
        self.leute.iter().filter(|m| m.haushalt == haushalt && m.tauglich()).min_by_key(|m| (m.arbeit.is_some(), m.id)).map(|m| m.id)
    }
    fn dachbitte(&self) -> Option<u32> {
        self.bitten.iter().find(|b| b.was == Anliegen::Dach && b.stand == Wort::Offen).map(|b| b.mensch)
    }
    /// This step is over, or all of them.
    pub(crate) fn lehre_weiter(&mut self, alle: bool) -> bool {
        let Some(g) = &mut self.gruendung else { return false };
        let dran = g.lehren.dran;
        if alle {
            (g.lehren.fertig, g.lehren.dran, g.lehren.aus) = (u32::MAX, None, true);
            g.lehren.winkt.clear();
        } else if let Some(l) = dran {
            g.lehren.gelernt(l);
        } else {
            return false;
        }
        if dran == Some(Lehre::Feuer) || alle {
            self.anzuenden();
        }
        true
    }
    /// A village from before the village itself did the teaching: what is done is learned by itself, and switched off stays switched off.
    pub(crate) fn alte_lehren(&mut self) {
        if let Some(g) = &mut self.gruendung
            && std::mem::take(&mut g.lehren.frueher) == u16::MAX
        {
            (g.lehren.fertig, g.lehren.dran, g.lehren.aus) = (u32::MAX, None, true);
        }
    }
    /// The market, the calendar or whoever else has something to teach puts it into the row here. Learned is learned.
    pub fn lehre_faellig(&mut self, l: Lehre) {
        let jetzt = self.zeit;
        if let Some(g) = self.gruendung.as_mut().filter(|g| !g.lehren.kann(l) && g.lehren.seit(l).is_none()) {
            g.lehren.seit.push((l, jetzt));
        }
    }
    /// And takes it out again once the player has done it.
    pub fn lehre_gelernt(&mut self, l: Lehre) {
        if let Some(g) = &mut self.gruendung {
            g.lehren.gelernt(l);
        }
    }
    /// Those who wave right now.
    pub(crate) fn winkende(&self) -> Vec<(u32, Ort, Ort)> {
        let Some(g) = &self.gruendung else { return vec![] };
        let frisch = g.lehren.dran.and_then(|l| g.lehren.seit(l)).is_some_and(|t| self.her(t) < WINKT);
        if frisch { g.lehren.winkt.clone() } else { vec![] }
    }
    /// Has this happened, however it came about?
    fn getan(&self, l: Lehre) -> bool {
        let Some(g) = &self.gruendung else { return true };
        let da = |a| self.bauten.iter().any(|b| b.art == a);
        let alt = |l: Lehre| g.lehren.seit(l).is_some_and(|t| self.her(t) > LESEZEIT);
        match l {
            Lehre::Feuer => g.angezuendet,
            Lehre::Holz => da(Forsthuette),
            Lehre::Essen => da(Uferhaus) || da(Bauernhof),
            Lehre::Haus => da(Wohnhaus),
            Lehre::Vergabe => self.haushalte.iter().any(|h| h.haus.is_some()) || self.hausfrage().is_none() && g.lehren.seit(l).is_some(),
            // Whoever says nothing has said nothing: the evening is over, and nobody is asked again.
            Lehre::Dach => self.dachbitte().is_none() && (g.lehren.seit(l).is_some() || self.tag() >= 2),
            Lehre::Burgplatz => self.burgbaustelle().is_some() || !self.lagerplatz(),
            Lehre::Dieb => self.dieb_war_da() || !self.lagerplatz(),
            Lehre::Stein => da(Berghuette),
            Lehre::Zweites => da(Uferhaus) && da(Bauernhof) || self.her(BEGINN) > 1.5 * STUNDE,
            Lehre::Saat => da(Acker) || self.her(BEGINN) > 1.5 * STUNDE,
            Lehre::Tausch => self.haendler_war_da() || self.tag() > 4,
            Lehre::Turm => !self.lagerplatz() || self.turm_seit().is_some_and(|t| self.zeit - t > 0.5 * crate::TAG as f64),
            Lehre::Bote => self.bote_war_da() || self.tag() > 6,
            Lehre::Steuer => false,
            Lehre::Winter => self.jahreszeit() > 2 || alt(l),
        }
    }
    /// Is it time for it?
    fn an_der_zeit(&self, l: Lehre) -> bool {
        let Some(g) = &self.gruendung else { return false };
        let kann = |l| g.lehren.kann(l) || self.getan(l);
        let (tag, h) = (self.tag(), self.stunde());
        let hell = (5.8..19.).contains(&h);
        match l {
            Lehre::Feuer => true,
            Lehre::Holz => kann(Lehre::Feuer),
            Lehre::Essen => kann(Lehre::Holz) && hell,
            Lehre::Haus => kann(Lehre::Holz) && hell && (kann(Lehre::Essen) || g.lehren.seit(Lehre::Essen).is_some_and(|t| self.her(t) > ZUERST)),
            Lehre::Vergabe => self.hausfrage().is_some(),
            Lehre::Dach => self.dachbitte().is_some(),
            Lehre::Burgplatz => tag >= 1 && hell && self.burg_naechstes() == Some(Burg),
            Lehre::Dieb => self.leute.iter().any(|m| self.gehoerter_dieb(m)),
            Lehre::Stein => kann(Lehre::Burgplatz) && hell,
            Lehre::Zweites => tag >= 1 && kann(Lehre::Stein) && hell,
            Lehre::Saat => hell && self.hat(Bauernhof),
            Lehre::Tausch => self.vorfall_offen().is_some_and(|v| v.was == Sache::Tausch),
            Lehre::Turm => self.turm_seit().is_some(),
            Lehre::Bote => self.vorfall_offen().is_some_and(|v| v.was == Sache::Nachbar),
            Lehre::Steuer => g.lehren.seit(l).is_some(),
            Lehre::Winter => self.jahreszeit() == 2 && (6. ..12.).contains(&h),
        }
    }
    /// Once a second: what has happened is learned, and the next thing gets its turn.
    pub(crate) fn einleitung_sekunde(&mut self) {
        let Some(g) = &self.gruendung else { return };
        if !g.angezuendet && (self.her(BEGINN) > VON_ALLEIN || self.nacht()) {
            self.anzuenden();
        }
        let Some(g) = &self.gruendung else { return };
        if g.lehren.aus || Lehre::ALLE.into_iter().all(|l| g.lehren.kann(l)) {
            return;
        }
        let neu: Vec<Lehre> = Lehre::ALLE.into_iter().filter(|&l| !g.lehren.kann(l) && self.getan(l)).collect();
        let offen = |l: &Lehre| !g.lehren.kann(*l) && !neu.contains(l) && self.an_der_zeit(*l);
        // What is open already stays, unless somebody stands there who does not wait. The house goes before the jetty that waits.
        let eilig = Lehre::ALLE.into_iter().filter(|l| l.eilt()).find(offen);
        let bleibt = g.lehren.dran.filter(offen).filter(|l| *l != Lehre::Essen || !offen(&Lehre::Haus));
        let naechste = || [Lehre::Haus].into_iter().chain(Lehre::ALLE).find(offen);
        let dran = eilig.or(bleibt).or_else(naechste);
        let (zeit, wechsel) = (self.zeit, g.lehren.dran != dran);
        let g = self.gruendung.as_mut().unwrap();
        neu.into_iter().for_each(|l| g.lehren.gelernt(l));
        if !wechsel {
            return self.wendelin_wartet();
        }
        (g.lehren.dran, g.lehren.offen, g.lehren.bemerkt) = (dran, zeit, false);
        let Some(l) = dran else { return g.lehren.winkt.clear() };
        let erstmals = g.lehren.seit(l).is_none();
        if erstmals {
            g.lehren.seit.push((l, zeit));
        }
        let orte = self.lehrorte(l);
        // Whoever has waved once does not come again.
        let winkt = if erstmals { self.winker(l, &orte) } else { vec![] };
        let g = self.gruendung.as_mut().unwrap();
        (g.lehren.orte, g.lehren.winkt) = (orte, winkt.clone());
        for (id, ..) in winkt {
            self.rufe(id, vec![]);
        }
    }
    /// Good places for what this step is about, close to the camp.
    fn lehrorte(&self, l: Lehre) -> Vec<(Art, Ort)> {
        let arten: &[Art] = match l {
            Lehre::Holz => &[Forsthuette],
            Lehre::Essen => &[Uferhaus, Bauernhof],
            Lehre::Haus => &[Wohnhaus],
            Lehre::Stein => &[Berghuette],
            Lehre::Zweites if self.bauten.iter().any(|b| b.art == Bauernhof) => &[Uferhaus],
            Lehre::Zweites => &[Bauernhof],
            Lehre::Saat => return self.anbauplaetze(Acker).first().map(|p| (Acker, p.0)).into_iter().collect(),
            _ => return vec![],
        };
        arten.iter().filter_map(|&a| Some((a, self.guter_platz(a)?))).collect()
    }
    /// The nearest place before the gate where this house may stand, and where it is of use.
    fn guter_platz(&self, art: Art) -> Option<Ort> {
        let tor = self.bauten[0].welt([0., 22.]);
        let baum = |o: Ort| self.land.baeume.iter().filter(|b| b.reif() && abstand(b.ort, o) < 14.).count();
        let weit = if matches!(art, Berghuette | Uferhaus) { 2600 } else { 1400 };
        let sucht = |streng: bool| {
            (0..weit)
                .map(|k| (k as f32 * 2.399, 8. + (k as f32).sqrt() * 2.1))
                .map(|(w, r)| [tor[0] + r * w.sin(), tor[1] + r * w.cos()])
                .filter(|&o| art != Forsthuette || baum(o) > 8)
                .find(|&o| {
                    let dreht = |k: i32| k as f32 * std::f32::consts::FRAC_PI_4;
                    // A hut in the hills is there for the quarry beside it.
                    (0..4).map(dreht).any(|d| self.grund_passt(art, o, d).is_ok() && (!streng || self.taugt(art, o, d, Steinbruch)))
                })
        };
        if art == Berghuette { sucht(true).or_else(|| sucht(false)) } else { sucht(false) }
    }
    /// Who waves for it: one with free hands, at the place itself. For the house one of each family stands before it.
    fn winker(&self, l: Lehre, orte: &[(Art, Ort)]) -> Vec<(u32, Ort, Ort)> {
        let dorf = self.feuerstelle().map_or(self.bauten[0].tuer(), |f| f.ort);
        let frei = |o: Ort| self.karte.nah(o).map(|k| self.land.ort(k));
        if l == Lehre::Vergabe {
            let Some(f) = self.hausfrage() else { return vec![] };
            let Some(b) = self.bau(f.haus) else { return vec![] };
            let vorn = b.mass()[1] / 2. + 3.4;
            let platz = [-2.2, 2.2].map(|x| frei(b.welt([x, vorn])));
            return f.paar.into_iter().zip(platz).filter_map(|(h, o)| Some((self.sprecher(h)?, o?, b.ort))).collect();
        }
        let ziele: Vec<Ort> = if l == Lehre::Burgplatz { vec![self.bauten[0].tuer()] } else { orte.iter().map(|o| o.1).collect() };
        let mut weg: Vec<u32> = vec![];
        ziele
            .into_iter()
            .filter_map(|z| {
                // On the side of the village, not in the middle of what is to be built.
                let d = abstand(z, dorf).max(1.);
                let ort = frei([z[0] + (dorf[0] - z[0]) / d * 5., z[1] + (dorf[1] - z[1]) / d * 5.])?;
                let id = self.helfer(ort, &weg).into_iter().find(|id| self.wer(*id).is_some_and(|m| m.traegt.is_none()))?;
                weg.push(id);
                Some((id, ort, dorf))
            })
            .collect()
    }
}
