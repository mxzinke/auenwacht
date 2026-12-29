//! Being taken by the hand without noticing it. Not the steward teaches, the village does: somebody waves where something is
//! to be done, a sign glows there, and that is all. Every step is one thing in one's own village. Whoever is faster overtakes it,
//! whoever does something else is not reminded, and nothing here holds anything up. Only when a step has stood for `GEDULD`
//! the steward says one sentence about it, and never a second one. It ends with the first neighbour, an hour from the start.
use crate::bauen::Art::{self, *};
use crate::stunde::{STUNDE, WINKT};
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
    /// Appended for the bits of earlier saves. Offered while the first house goes up.
    Tempo,
}
impl Lehre {
    pub const ALLE: [Lehre; 17] = [
        Lehre::Feuer,
        Lehre::Holz,
        Lehre::Essen,
        Lehre::Haus,
        Lehre::Tempo,
        Lehre::Vergabe,
        Lehre::Dach,
        Lehre::Burgplatz,
        Lehre::Dieb,
        Lehre::Stein,
        Lehre::Saat,
        Lehre::Zweites,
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
/// So long a step stands before the steward says a word about it, in real seconds at the plain pace.
pub const GEDULD: f64 = 240.;
pub fn geduld(l: Lehre) -> f64 {
    match l {
        // The word about winter is all there is to it.
        Lehre::Winter | Lehre::Tempo => 0.,
        // He says good morning at once, and in the very beginning nobody searches for long.
        Lehre::Feuer => 3.,
        Lehre::Holz | Lehre::Essen | Lehre::Haus => 30.,
        _ => GEDULD,
    }
}
/// So long a sentence that asks for nothing stays.
const LESEZEIT: f64 = 25.;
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
    /// Where it could be done, updated when another building takes the spot.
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
    /// The player may already have discovered the fast buttons while the cart was arriving.
    pub fn tempo_gewaehlt(&mut self, tempo: f32) {
        if tempo > 1. {
            self.lehre_gelernt(Lehre::Tempo);
        }
    }
    fn zeit_zum_zuschauen(&self) -> bool {
        self.zimmern()
            && !self.baut
            && !self.alarm()
            && !self.bauten.iter().any(|b| b.brand > 0.)
            && self.offene_fragen() == 0
            && self.vorfall.is_none()
            && self.hausfrage().is_none()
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
            Lehre::Tausch | Lehre::Bote => self.besucher(l).and_then(wer).into_iter().collect(),
            Lehre::Turm => self.burgturm().map_or(vec![], |t| hier(t.0)),
            Lehre::Steuer | Lehre::Winter | Lehre::Tempo => vec![],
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
            g.angezuendet = true;
        }
        true
    }
    /// A village from before the village itself did the teaching: what is done is learned by itself, and switched off stays switched off.
    pub(crate) fn alte_lehren(&mut self) {
        self.alte_baurechte();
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
            Lehre::Tempo => !self.zimmern() && (g.lehren.kann(Lehre::Haus) || self.hat(Wohnhaus)) || alt(l) || g.lehren.seit(l).is_some() && !self.zeit_zum_zuschauen(),
            Lehre::Vergabe => self.haushalte.iter().any(|h| h.haus.is_some()),
            // Whoever says nothing has said nothing: the evening is over, and nobody is asked again.
            Lehre::Dach => self.dachbitte().is_none() && (g.lehren.seit(l).is_some() || self.tag() >= 2),
            Lehre::Burgplatz => self.burgbaustelle().is_some() || !self.lagerplatz(),
            Lehre::Dieb => self.dieb_war_da() || !self.lagerplatz(),
            Lehre::Stein => da(Berghuette),
            Lehre::Zweites => da(Uferhaus) && da(Bauernhof) || self.her(BEGINN) > 1.5 * STUNDE,
            Lehre::Saat => da(Acker) || self.her(BEGINN) > 1.5 * STUNDE,
            Lehre::Tausch => self.haendler_war_da(),
            Lehre::Turm => !self.lagerplatz() || self.turm_seit().is_some_and(|t| self.zeit - t > 0.5 * crate::TAG as f64),
            Lehre::Bote => self.bote_war_da(),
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
            Lehre::Holz => kann(Lehre::Feuer) && kann(Lehre::Haus) && !self.zimmern(),
            Lehre::Essen => kann(Lehre::Holz) && hell,
            Lehre::Haus => kann(Lehre::Feuer) && hell,
            Lehre::Tempo => kann(Lehre::Feuer) && self.zeit_zum_zuschauen(),
            Lehre::Vergabe => self.hausfrage().is_some(),
            Lehre::Dach => self.dachbitte().is_some(),
            Lehre::Burgplatz => tag >= 1 && hell && self.burg_naechstes() == Some(Burg),
            Lehre::Dieb => self.leute.iter().any(|m| self.gehoerter_dieb(m)),
            Lehre::Stein => self.erlaubt(Berghuette) && kann(Lehre::Essen) && hell,
            Lehre::Zweites => tag >= 1 && kann(Lehre::Stein) && hell,
            Lehre::Saat => hell && self.hat(Bauernhof),
            Lehre::Tausch => self.besucher(l).is_some(),
            Lehre::Turm => self.turm_seit().is_some(),
            Lehre::Bote => self.besucher(l).is_some(),
            Lehre::Steuer => g.lehren.seit(l).is_some(),
            Lehre::Winter => self.jahreszeit() == 2 && (6. ..12.).contains(&h),
        }
    }
    /// Even with the clock stopped, a fulfilled request and its sign go away at once.
    pub(crate) fn lehre_pruefen(&mut self, neu_gebaut: bool) {
        let Some((g, l)) = self.gruendung.as_ref().and_then(|g| Some((g, g.lehren.dran?))) else { return };
        if self.getan(l) {
            self.lehre_gelernt(l);
        } else if neu_gebaut && !g.lehren.orte.is_empty() {
            self.lehrorte_pruefen(l);
        }
    }
    /// An automatic workshop can take a place later, when the first load arrives.
    fn lehrorte_pruefen(&mut self, l: Lehre) {
        let Some(g) = &self.gruendung else { return };
        let frei = |&(a, o): &(Art, Ort)| {
            if a == Acker { self.anbauplaetze(a).iter().any(|p| p.0 == o) } else { (0..4).any(|k| self.grund_passt(a, o, k as f32 * std::f32::consts::FRAC_PI_4).is_ok()) }
        };
        if g.lehren.orte.iter().all(frei) {
            return;
        }
        // Keep the time already spent on this step. Nobody should wave at a site now taken.
        let orte = self.lehrorte(l);
        let lehren = &mut self.gruendung.as_mut().unwrap().lehren;
        lehren.winkt.retain(|(_, _, ziel)| orte.iter().any(|(_, o)| o == ziel));
        lehren.orte = orte;
    }
    /// Once a second: what has happened is learned, and the next thing gets its turn.
    pub(crate) fn einleitung_sekunde(&mut self) {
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
            if let Some(l) = dran {
                self.lehrorte_pruefen(l);
            }
            return self.wendelin_wartet();
        }
        (g.lehren.dran, g.lehren.offen, g.lehren.bemerkt) = (dran, zeit, false);
        let Some(l) = dran else { return g.lehren.winkt.clear() };
        let erstmals = g.lehren.seit(l).is_none();
        if erstmals {
            g.lehren.seit.push((l, zeit));
        }
        if l == Lehre::Tempo {
            g.lehren.orte.clear();
            g.lehren.winkt.clear();
            return self.wendelin_wartet();
        }
        let orte = self.lehrorte(l);
        // Whoever has waved once does not come again.
        let winkt = if erstmals && l != Lehre::Haus { self.winker(l, &orte) } else { vec![] };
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
        let tor = if art == Wohnhaus { self.karren().map_or(self.beim_herrn(), |k| k.ort) } else { self.bauten[0].welt([0., 22.]) };
        let baum = |o: Ort| self.land.baeume.iter().filter(|b| b.reif() && abstand(b.ort, o) < 14.).count();
        let weit = if matches!(art, Berghuette | Uferhaus) { 2600 } else { 1400 };
        let sucht = |streng: bool| {
            (0..weit)
                .map(|k| (k as f32 * 2.399, 8. + (k as f32).sqrt() * 2.1))
                .map(|(w, r)| [tor[0] + r * w.sin(), tor[1] + r * w.cos()])
                .filter(|&o| art != Forsthuette || baum(o) > 8)
                .filter(|&o| art != Wohnhaus || !streng || !self.land.baeume.iter().any(|b| b.gefaellt.is_none() && abstand(b.ort, o) < 6.8))
                .find(|&o| {
                    let dreht = |k: i32| k as f32 * std::f32::consts::FRAC_PI_4;
                    // A hut in the hills is there for the quarry beside it.
                    (0..4).map(dreht).any(|d| self.grund_passt(art, o, d).is_ok() && (!streng || art != Berghuette || self.taugt(art, o, d, Steinbruch)))
                })
        };
        if matches!(art, Berghuette | Wohnhaus) { sucht(true).or_else(|| sucht(false)) } else { sucht(false) }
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
                let id = self.helfer(ort, &weg).into_iter().find(|id| {
                    self.wer(*id).is_some_and(|m| {
                        m.traegt.is_none() && !m.plan.iter().any(|t| matches!(t, crate::leute::Tun::Tu(crate::leute::Haltung::Jubeln | crate::leute::Haltung::OhrenZu, _, _)))
                    })
                })?;
                weg.push(id);
                Some((id, ort, dorf))
            })
            .collect()
    }
}
