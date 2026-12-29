//! The other lordships of the land. They keep the same books as we do, remember what one did to them, and have people one can meet.
//! Far away a village is a page of numbers, written once a day. Near us it is made of the same houses and people as ours.
pub mod abhaengig;
pub mod anschluss;
mod aufgebot;
mod beistand;
mod besetzen;
mod beute;
pub mod boten;
pub mod buch;
pub mod burgplan;
pub mod dorf;
pub mod eroberung;
pub mod gedaechtnis;
mod haus;
mod heerweg;
mod hirn;
pub mod hochzeit;
pub mod krieg;
mod nachbar;
pub mod platz;
mod raubzug;
pub mod rotte;
mod schuetzen;
pub mod schutz;
pub mod sinn;
pub mod tor;
mod tritte;
mod ueberfall;
pub mod vertrag;
mod waffenruhe;
pub mod wesen;
pub mod ziele;
pub mod zug;
use crate::{Ort, Welt, Zufall};
use buch::Kontobuch;
use gedaechtnis::{Gedaechtnis, Tat};
use platz::Platz;
use serde::{Deserialize, Serialize};

/// More of them do not fit into one land.
pub const MEISTE: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub enum Seite {
    #[default]
    Wir,
    Herr(u8),
}
/// What is worth telling about them. The number of the lordship stands beside it.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Kunde {
    /// Our people stand before theirs, and nobody can say any more it was a walk.
    Feindlich,
    /// Theirs run; ours run.
    Geschlagen,
    Gewichen,
    /// A raid of ours stands within sight and waits for a word; has been seen; has them at its heels; is home with goods for so many
    /// thalers, or without.
    InSicht,
    /// Somebody on the way has seen them and does not know yet what to think of it.
    Hirte,
    Bemerkt,
    Verfolgt,
    Heimgekehrt(i32),
    /// They get ready to come to us, at about this hour; they have thought better of it; they are here, so many; they have gone with
    /// goods for so many thalers, or with nothing and so many dead.
    Ruestet(u8),
    Abgesagt,
    Angriff(u16),
    Beraubt(i32),
    Abgewehrt(u16),
    /// One of their messengers stands before the castle with this; one of ours is back, and they have said yes or no.
    Bote(vertrag::Angebot),
    Antwort(vertrag::Angebot, bool),
    /// The tribute of this season, below zero if it was ours; and that we could not pay it.
    Tribut(i32),
    Zahlungslos,
    /// So many of theirs have lost their roof and ask for one of ours.
    Fluechtlinge(u16),
    /// Their village is in our hands and they ask what we want; it is ours; it seethes there; they have thrown us out; a cart of theirs
    /// has brought so many thalers.
    Besiegt,
    Eingenommen,
    Gaert,
    Aufstand,
    Abgabe(i32),
    /// So many of theirs have come to stand by us; and they ask the same of us, for tomorrow somebody comes for them.
    Helfer(u16),
    Hilferuf,
    /// We have lost, and they want so many thalers or land.
    Forderung(i32),
    /// What he had asked for is done, or we have not kept our word.
    Auftrag(bool),
    /// One of the great aims is reached.
    Ziel(ziele::Grossziel),
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Herrschaft {
    pub nr: u8,
    /// The name of the house and of its village.
    pub name: String,
    pub wappen: wesen::Wappen,
    pub haus: wesen::Haus,
    pub wesen: wesen::Wesen,
    pub platz: Platz,
    pub gebiete: Vec<usize>,
    pub buch: Kontobuch,
    pub gedaechtnis: Gedaechtnis,
    pub dorf: dorf::Dorf,
    /// Until then, in seconds of the world, their people and ours go for each other on sight.
    #[serde(default)]
    pub offen_bis: f64,
    /// Before this day he does nothing hostile.
    #[serde(default)]
    pub naechste_tat: u32,
    /// And before this one he sends nobody to us.
    #[serde(default)]
    pub naechster_bote: u32,
    /// Seconds our people have held their square, and whether they have given in.
    #[serde(default)]
    pub bedraengt: f32,
    #[serde(default)]
    pub besiegt: bool,
    /// It belongs to us, and a bailiff looks after it.
    #[serde(default)]
    pub vogtei: Option<eroberung::Vogtei>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Herrschaften {
    pub liste: Vec<Herrschaft>,
    /// Chosen at the start: they trade, marry and quarrel, but never attack.
    pub friedlich: bool,
    /// Ours and theirs. Theirs only as long as somebody is near enough to see them.
    pub rotten: Vec<rotte::Rotte>,
    pub zuege: Vec<zug::Zug>,
    /// Houses we have married into, those that left us their land, and to whom we pay.
    pub ehen: Vec<u8>,
    pub geerbt: Vec<u8>,
    pub zahlt_an: Option<u8>,
    pub erreicht: Vec<ziele::Grossziel>,
    /// Their own dice and numbers: a land without them plays exactly as it did before there were any.
    zufall: Zufall,
    naechste: u32,
    /// Who has done us wrong, and until which day nobody would blame us for taking land for it.
    pub ansprueche: Vec<(u8, u32)>,
    pub vertraege: Vec<vertrag::Vertrag>,
    pub boten: Vec<boten::Bote>,
    pub forderung: Option<eroberung::Forderung>,
    pub weiler: Vec<schutz::Weilerstand>,
    #[serde(default)]
    pub anschluss: anschluss::Anschluss,
    #[serde(default)]
    pub handel: Vec<abhaengig::Bindung>,
    /// The way from our gate to each of them, see `heerweg`.
    #[serde(skip)]
    pub(crate) wege: Vec<Vec<Ort>>,
    /// And from one of them to the other, the lower number first.
    #[serde(skip)]
    pub(crate) querwege: Vec<(u8, u8, Vec<Ort>)>,
    /// Where the player looks. The picture says so; there the people are real.
    #[serde(skip)]
    pub schaut: Option<Ort>,
}
impl Default for Herrschaften {
    fn default() -> Self {
        Self {
            liste: vec![],
            friedlich: false,
            rotten: vec![],
            zuege: vec![],
            ehen: vec![],
            geerbt: vec![],
            zahlt_an: None,
            erreicht: vec![],
            zufall: Zufall(1),
            naechste: 0,
            ansprueche: vec![],
            vertraege: vec![],
            boten: vec![],
            forderung: None,
            weiler: vec![],
            anschluss: Default::default(),
            handel: vec![],
            wege: vec![],
            querwege: vec![],
            schaut: None,
        }
    }
}
impl Herrschaften {
    pub(crate) fn wuerfel(&mut self) -> &mut Zufall {
        &mut self.zufall
    }
    fn nummer(&mut self) -> u32 {
        self.naechste += 1;
        self.naechste
    }
}
impl Welt {
    pub fn herrschaft(&self, nr: u8) -> Option<&Herrschaft> {
        self.herrschaften.liste.get(nr as usize)
    }
    /// At the beginning of a game: a lordship for each of these places. Older saves and the small valley have none.
    pub fn herrschaften_gruenden(&mut self, plaetze: &[Platz], friedlich: bool) {
        let mut z = Zufall(self.saat.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x5bd1_e995 | 1);
        let versatz = z.unter(60);
        let alle = plaetze.len().min(MEISTE);
        let tag = self.tag();
        self.herrschaften = Herrschaften { friedlich, ..Default::default() };
        for (nr, p) in plaetze.iter().take(MEISTE).enumerate() {
            let g = wesen::geburt(&mut z, nr, alle, versatz, p.strich);
            let koepfe = z.zwischen(24., 40.);
            let mut gedaechtnis = Gedaechtnis::default();
            if let Some(f) = g.wesen.erbfeind {
                gedaechtnis.merke(f, Tat::Erbfeind, 1., tag, 0.);
            }
            self.herrschaften.liste.push(Herrschaft {
                nr: nr as u8,
                name: g.name.into(),
                wappen: g.wappen,
                haus: g.haus,
                wesen: g.wesen,
                platz: p.clone(),
                gebiete: p.gebiete.clone(),
                buch: Kontobuch::beginn(koepfe, &g.wesen),
                gedaechtnis,
                dorf: Default::default(),
                offen_bis: 0.,
                naechste_tat: tag + 2 + z.unter(4) as u32,
                naechster_bote: tag + 1 + z.unter(4) as u32,
                bedraengt: 0.,
                besiegt: false,
                vogtei: None,
            });
        }
        self.herrschaften.zufall = z;
        for nr in 0..alle {
            self.dorf_roden(nr);
            self.dorf_waechst(nr, true);
        }
        if alle > 0 {
            self.nach_dem_laden();
        }
    }
    /// The lords of a wide land move into their seats: named, needy and rich as the land has it. A small valley has none.
    pub fn sitze_beziehen(&mut self, friedlich: bool) {
        let sitze: Vec<_> = self.land.orte.sitze.iter().skip(1).take(MEISTE).cloned().collect();
        let gebiete = |b| (0..self.land.gebiete.len()).filter(|&g| self.land.besitzer(g) == b).collect();
        let plaetze: Vec<Platz> =
            sitze.iter().map(|s| Platz { ort: s.burg.ort, dreh: s.burg.dreh, strich: s.boden, gebiete: gebiete(s.besitzer), dorf: Some(s.dorf.ort) }).collect();
        self.herrschaften_gruenden(&plaetze, friedlich);
        for (h, s) in self.herrschaften.liste.iter_mut().zip(sitze) {
            (h.name, h.wesen.mangel, h.wesen.ueberfluss) = (s.name, s.mangel, s.ueberfluss);
        }
    }
    /// Trial land for tests and for measuring: our own village on level ground, with nothing but grass around it and one hill, if wanted.
    #[doc(hidden)]
    pub fn probeland(saat: u64, huegel: Option<Ort>) -> Self {
        let mut w = Welt::neu(saat);
        w.ohne_vorfaelle = true;
        w.wehr_frei = true;
        w.land.wesen.furten.clear();
        w.land.laeufe.clear();
        let raster = w.land.raster;
        for (k, h) in w.land.hoehe.iter_mut().enumerate() {
            let o = raster.eckpunkt(k);
            *h = 2. + huegel.map_or(0., |b| 4. * (-crate::abstand(o, b).powi(2) / 180.).exp());
        }
        w.land.fels.fill(false);
        w.land.baeume.clear();
        w.land.buesche.truncate(1);
        w.land.buesche.iter_mut().for_each(|b| b.0 = [-120., -120.]);
        w.adern.clear();
        w.land.gebiete.iter_mut().for_each(|g| g.lager = None);
        w.karte = Default::default();
        w.nach_dem_laden();
        w
    }
    /// What one of them thinks of somebody, -10 to 10.
    pub fn gunst_von(&self, nr: u8, zu: Seite) -> f32 {
        self.herrschaft(nr).map_or(0., |h| h.gedaechtnis.gunst(zu, self.tag(), h.wesen.gedaechtnis))
    }
    /// And why, if there is one thing that stands out.
    pub fn gunst_grund(&self, nr: u8, zu: Seite) -> Option<Tat> {
        self.herrschaft(nr)?.gedaechtnis.grund(zu, self.tag(), self.herrschaft(nr)?.wesen.gedaechtnis)
    }
    pub(crate) fn tat_merken(&mut self, nr: u8, von: Seite, was: Tat, mass: f32) {
        let tag = self.tag();
        if let Some(h) = self.herrschaften.liste.get_mut(nr as usize) {
            h.gedaechtnis.merke(von, was, mass, tag, h.wesen.gedaechtnis);
        }
    }
    /// Whose messenger stood before us, of him we know where he lives.
    pub(crate) fn hoert_von(&mut self, nr: u8) {
        if let Some(g) = self.land.orte.sitze.iter().find(|s| s.besitzer == nr as crate::orte::Besitzer + 2).map(|s| s.gebiet) {
            let k = &mut self.land.gebiete[g].kenntnis;
            *k = (*k).max(crate::orte::Kenntnis::Gesehen);
        }
    }
    /// Whether their armed people and ours go for each other.
    pub fn feindlich(&self, nr: u8) -> bool {
        self.herrschaft(nr).is_some_and(|h| h.offen_bis > self.zeit)
    }
    pub(crate) fn irgendwo_feindlich(&self) -> bool {
        self.herrschaften.liste.iter().any(|h| h.offen_bis > self.zeit)
    }
    /// At five in the morning, before anybody is up.
    pub(crate) fn herrschaften_tag(&mut self) {
        self.anschluss_tag();
        if self.herrschaften.liste.is_empty() {
            return;
        }
        let (tag, jahreszeit) = (self.tag(), self.jahreszeit() as usize);
        for nr in 0..self.herrschaften.liste.len() {
            let sorge = self.feindlich(nr as u8) as u8 as f32;
            let h = &mut self.herrschaften.liste[nr];
            h.buch.ein_tag(&h.wesen, buch::Tag { jahreszeit, strich: h.platz.strich, sorge });
            h.gedaechtnis.vergiss(tag, h.wesen.gedaechtnis);
            self.handel_tag(nr as u8);
            self.dorf_waechst(nr, false);
        }
        self.haeuser_tag();
        self.vertraege_tag();
        self.vogteien_tag();
        self.landkauf_tag();
        self.neid_tag();
        self.wege_merken(Some(tag as usize % self.herrschaften.liste.len()));
        for nr in 0..self.herrschaften.liste.len() {
            self.sinnen(nr as u8);
            self.boten_sinnen(nr as u8);
        }
        self.boten_unter_sich();
        self.grosse_ziele_pruefen();
        self.nachbarn_fragen();
    }
}
