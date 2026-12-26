//! The whole state of a village and how time passes over it.
use crate::bauen::{Art, Art::*, Bau, Weise};
use crate::gebiet::Ader;
use crate::kampf::Bande;
use crate::land::{BURG, Land};
use crate::leute::{Fuhre, Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use crate::markt::Haendler;
use crate::weg::Karte;
use crate::wunsch::{Bitte, Rang};
use crate::{JAHRESZEIT, Ort, SCHRITT, TAG, Vorrat, WAREN, Ware, Ware::*, Zufall, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
/// The first morning, 7:24.
pub(crate) const BEGINN: f64 = (TAG * 7.4 / 24.) as f64;

/// Goods that lie in the open.
#[derive(Clone, Serialize, Deserialize)]
pub struct Ding {
    pub id: u32,
    pub ort: Ort,
    pub dreh: f32,
    pub ware: Ware,
    pub menge: u16,
    #[serde(default)]
    pub seit: f64,
    /// A trunk: 1 and the form of its tree, and 8 more for each log it lay further from the butt.
    #[serde(default)]
    pub holz: u8,
    /// How far above the ground it lies: fresh boards are still on the trestle.
    #[serde(default)]
    pub hoch: f32,
    #[serde(skip)]
    pub verplant: u16,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Haushalt {
    pub id: u32,
    pub name: String,
    /// Without a house of its own it sleeps in the hall of the castle.
    pub haus: Option<u32>,
    /// Days without bread, days without a fire.
    pub hunger: f32,
    /// The day of the last supper, counted from one.
    #[serde(default)]
    pub gegessen: u32,
    pub kalt: f32,
    /// What is left of the last log on the hearth, in loads.
    pub glut: f32,
    pub satt: f32,
    /// -1 miserable .. 1 glad, and why.
    pub laune: f32,
    pub gruende: Vec<(Grund, f32)>,
    /// What was eaten in the last days, for the wish of variety.
    pub speisen: Vec<Ware>,
    pub bier: f32,
    pub tuch: f32,
    pub versprechen: f32,
    /// Sent home from the gate with a no; fades with the days.
    #[serde(default)]
    pub abgewiesen: f32,
    pub trauer: f32,
    pub koffer: bool,
    /// The day the suitcase was packed, counted from one.
    #[serde(default)]
    pub gepackt: u32,
    pub seit: u32,
    /// Days a quarrel with the neighbours still lasts.
    #[serde(default)]
    pub zank: f32,
    /// What the last story left behind: thanks or a grudge.
    #[serde(default)]
    pub dank: f32,
    /// The baby, and the day the last one was born, counted from one.
    #[serde(default)]
    pub kind: Option<crate::leben::Saeugling>,
    #[serde(default)]
    pub geburt: u32,
    /// What they have asked for at the gate, and how often.
    #[serde(default)]
    pub gebeten: Vec<(crate::wunsch::Anliegen, u8)>,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Grund {
    Satt,
    Hunger,
    Warm,
    Kalt,
    Dach,
    KeinDach,
    Abwechslung,
    Eintoenig,
    Bier,
    KeinBier,
    KeinSold,
    Tuch,
    KeinTuch,
    Wort,
    Wortbruch,
    Abgewiesen,
    Fest,
    Trauer,
    Angst,
    Stolz,
    Sicher,
    Zank,
    Dank,
    Groll,
    Matsch,
    Strasse,
    /// The village has something to show.
    Schoen,
    /// Nobody has heard a word from the lord for days.
    Allein,
}
/// Something the picture tells the player about.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Meldung {
    pub zeit: f64,
    pub was: Was,
    pub ort: Ort,
    /// Which of several wordings.
    #[serde(default)]
    pub nr: u8,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Was {
    Fertig(Art),
    Zuzug(String, u32),
    /// Out of the hall into a house of their own.
    Umzug(String),
    Wegzug(String),
    Koffer(String),
    Krank(String),
    Tot(String, Tod),
    /// In so many houses the pot stays empty tonight, or the hearth is cold.
    Mangel(Ware, u32),
    /// The suitcase is unpacked again.
    Bleibt(String),
    /// Two brothers come to bury the dead.
    Brueder,
    /// Somebody comes for the children: who, and how many there are.
    Muhme(String, u32),
    Bitte(String),
    Gehalten(String),
    Gebrochen(String),
    Rang(Rang),
    /// The first guest has paid for his bed.
    Zeche(String, i32),
    /// A dealer has paid for his place on the square.
    Standgeld(i32),
    /// Which travelling master, and: 0 here, 1 something is on a roof, 2 off again, 3 off without wages.
    Meister(u8, u8),
    /// Which bull, and: 0 on the pasture, 1 off, 2 caught, 3 a calf; or 4 and how many calves are sold.
    Vieh(u8, u8),
    /// The wagon from the neighbours: on the road, or unloaded.
    Fuhre(Ware, u16, bool),
    Haendler(String),
    /// Thanks for a kept word, in thalers.
    Lohn(String, i32),
    HaendlerWeg(String),
    Verkauf(Ware, u16, i32),
    Ernte(Ware, u16),
    Raeuber(u16),
    Diebstahl(Ware, u16),
    /// Somebody sneaks between the houses.
    Schleicher,
    /// He runs, with nothing in his hands.
    Entwischt(String),
    /// A thief was caught, and left his purse.
    Erwischt(String, i32),
    Sieg(u16),
    /// A guard has had enough and limps home.
    Verwundet(String),
    /// Robbers were at the chest of the lord.
    Truhe(i32),
    /// The band sits in the wood with so many goods and thalers of ours; we have it back; it is over the hills.
    Geraubt(u16, i32),
    /// Those who were sent after them are home again, without it.
    Abgeblasen,
    /// So many of them come over the wall on another side.
    Leiter(u16),
    /// The morning after a night in which nothing was lost: so many robbers fell, so many ran.
    /// From saves before the reckoning below.
    Ueberstanden(u16, u16),
    /// How a raid went: so many fell, so many ran, and the loads and thalers that lie at their fire.
    Bilanz {
        tot: u16,
        fort: u16,
        am_tag: bool,
        im_wald: (u16, i32),
    },
    Zurueck(u16, i32),
    Verloren(u16, i32),
    /// This house burns; it is whole again.
    Brand(Art),
    Heil(Art),
    /// Somebody found a purse.
    Beute(i32),
    /// Somebody has seen fires in the wood, and what comes of it tonight.
    Feuerschein(String),
    /// In the morning the village stands at the graves of those who fell last night.
    Abschied(Vec<String>),
    /// What had been carried off lies in the camp.
    Hehlerware(u16),
    Gebiet(String),
    /// Three go and stake out what was bought.
    Auszug(String),
    /// Somebody has an idea what the thalers could be good for.
    Vorhaben(Art),
    /// The purse is up to it for the first time, the next pay day set aside.
    Bezahlbar(Art),
    Schuerfer(String, bool),
    /// The last basket of this vein.
    Versiegt(Ware),
    Fest,
    Neu(Art),
    /// The ring is closed, for the first time in this stage.
    Ring(u8),
    /// A gate or a piece of palisade gives way.
    Bruch(Art),
    /// So many stood before the wall and went home.
    Abgezogen(u16),
    /// So many robbers turned round with nothing: why, and who tells it.
    Umgekehrt(u16, crate::raub::Umkehr, String),
    Verdorben(Ware, u16),
    /// A dealer hands over what was ordered, and what it cost.
    Geliefert(Ware, u16, i32),
    /// This family takes in these children.
    Aufgenommen(String, String),
    Vorfall(crate::vorfall::Sache, String),
    /// How it ended, and with what number.
    Ausgang(crate::vorfall::Sache, String, i32),
    /// Something to look at in the night: which, and who.
    Szene(u8, String),
    /// What the plan of last evening has brought by noon.
    Geschafft(crate::nachtleben::Schwung, u32),
    /// The lord next door pays back.
    Gegengabe(i32),
    Gesund(String),
    /// What became of the promise to a lord.
    Auftrag(crate::herren::Herr, i32),
    /// Nothing above us but the sky and the emperor.
    Frei,
    /// From now on the guards want so many thalers a week.
    Soldbeginn(i32),
    /// He has got no pay, for so many weeks; and he will not come any more.
    Soldlos(String, u8),
    Abgedankt(String),
    /// Nobody has paid the masons, so many times in a row.
    Broeckelt(u8),
    /// A cradle, a child, first steps; grown up, with how many others; somebody old lies down.
    Wiege(String),
    Geboren(String, String),
    Laeuft(String),
    Erwachsen(String, u8),
    Muede(String),
    /// The geese leave early, and something has howled in the wood.
    Gaense,
    Woelfe,
    /// A lord has a feud with us, and how it goes.
    Fehde(crate::herren::Herr, crate::fehde::Kunde),
    /// The steward has a full page to read, and this is the new year.
    Jahr(u32),
    /// This part of the church stands; the first stranger has put so many thalers into its box; the town keeps its day.
    Kirche(crate::kirche::Abschnitt),
    Pilger(i32),
    Reichstag,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tod {
    Hunger,
    Kaelte,
    Kampf,
    /// In bed, after a long life.
    Alter,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Grab {
    pub ort: Ort,
    pub name: String,
    pub tag: u32,
    /// Whose it is, and whether they are still on the way.
    #[serde(default)]
    pub wer: u32,
    #[serde(default)]
    pub offen: bool,
}
/// What was stolen from where, and what made it easy.
#[derive(Clone, Serialize, Deserialize)]
pub struct Tat {
    pub dieb: u32,
    pub bau: u32,
    pub ware: Ware,
    pub menge: u16,
    pub tag: u32,
    pub warum: crate::nacht::Gruende,
    /// He got away with it. Until then he may still be caught.
    pub weg: bool,
}
/// Every good that ever was: made, bought, eaten, burnt, built in.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Buch {
    #[serde(deserialize_with = "crate::reihe")]
    pub rein: [i64; WAREN],
    #[serde(deserialize_with = "crate::reihe")]
    pub raus: [i64; WAREN],
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Welt {
    pub saat: u64,
    /// What the player calls the place; empty is Auenwacht.
    #[serde(default)]
    pub name: String,
    /// Tells two villages apart that began in the same valley under the same name; 0 in old saves.
    #[serde(default)]
    pub kennung: u64,
    pub zeit: f64,
    pub zufall: Zufall,
    pub land: Land,
    pub adern: Vec<Ader>,
    pub bauten: Vec<Bau>,
    pub leute: Vec<Mensch>,
    pub haushalte: Vec<Haushalt>,
    pub dinge: Vec<Ding>,
    /// Ram and ladders left before the wall.
    #[serde(default)]
    pub wracks: Vec<crate::wrack::Wrack>,
    #[serde(default)]
    pub reste: Vec<crate::wrack::Rest>,
    pub graeber: Vec<Grab>,
    pub haendler: Vec<Haendler>,
    #[serde(default)]
    pub staende: Vec<crate::markt::Stand>,
    /// The last year that had its market before Christmas, counted from one.
    #[serde(default)]
    pub weihnacht: u32,
    pub banden: Vec<Bande>,
    #[serde(default)]
    pub pfeile: Vec<crate::kampf::Pfeil>,
    #[serde(default)]
    pub tragen: Vec<crate::trage::Trage>,
    pub bitten: Vec<Bitte>,
    pub meldungen: VecDeque<Meldung>,
    /// Counts every message ever written, so that the picture finds the new ones.
    pub gemeldet: u64,
    pub taler: i32,
    /// The notch at the shelf: what stays here on market day.
    #[serde(deserialize_with = "crate::reihe")]
    pub kerben: [Option<u16>; WAREN],
    /// Goods the player lets go below their value.
    #[serde(default)]
    #[serde(deserialize_with = "crate::reihe")]
    pub billig: [bool; WAREN],
    #[serde(default)]
    pub plaene: crate::vorhaben::Plaene,
    #[serde(default)]
    pub herberge: crate::gasthaus::Herberge,
    #[serde(default)]
    pub baumeister: crate::meister::Baumeister,
    #[serde(default)]
    pub vieh: crate::bulle::Vieh,
    #[serde(default)]
    pub nachbarfuhre: crate::nachbarfuhre::Nachbarfuhre,
    #[serde(default)]
    pub leben: crate::leben::Leben,
    #[serde(default)]
    pub winter: crate::winter::Winter,
    #[serde(default)]
    pub fehden: crate::fehde::Fehden,
    #[serde(default)]
    pub jahrbuch: crate::jahr::Jahrbuch,
    #[serde(default)]
    pub pegel: crate::pegel::Pegel,
    #[serde(default)]
    pub kasse: crate::kasse::Kasse,
    /// What the next dealer who has it shall leave here.
    #[serde(default)]
    #[serde(deserialize_with = "crate::reihe")]
    pub bestellt: [u16; WAREN],
    /// Thalers a visit each dealer is used to turn over with us, the last visit counting half.
    #[serde(default)]
    pub kundschaft: [f32; 4],
    /// Loads of each good the valleys around have bought of us and not used up yet.
    #[serde(default)]
    #[serde(deserialize_with = "crate::reihe")]
    pub absatz: [f32; WAREN],
    #[serde(default)]
    pub taten: Vec<Tat>,
    /// Dealers of this market day and when each sets out.
    #[serde(default)]
    pub(crate) anreise: Vec<(crate::markt::Gast, f64)>,
    /// How far the row of new trades has come.
    pub offen: usize,
    /// Corn owed to the corn dealer, due at the great market.
    #[serde(default)]
    pub schuld: u16,
    /// Corn in saves from before he lent cabbage.
    #[serde(default = "korn")]
    pub schuldware: Ware,
    #[serde(default)]
    pub geliehen: Option<u32>,
    #[serde(default)]
    pub vorhaben: Option<crate::nacht::Vorhaben>,
    #[serde(default)]
    pub geruecht: Option<crate::nacht::Geruecht>,
    /// What a dealer pays more for on a certain day.
    #[serde(default)]
    pub gesucht: Option<(crate::markt::Gast, Ware, u32)>,
    /// The story that is going on, and when each last happened.
    #[serde(default)]
    pub vorfall: Option<crate::vorfall::Vorfall>,
    #[serde(default)]
    pub ohne_vorfaelle: bool,
    #[serde(default)]
    pub(crate) vorfaelle: Vec<(u8, u32)>,
    /// Every story that was told, and how it ended.
    #[serde(default)]
    pub(crate) chronik: Vec<crate::schritte::Akte>,
    /// Whose card lies open: as long as the player reads, nobody runs out of time.
    #[serde(skip)]
    pub liest: Option<u32>,
    /// The beasts and things the stories speak of.
    #[serde(default)]
    pub requisiten: Vec<crate::requisit::Requisit>,
    #[serde(default)]
    pub(crate) requisitenzahl: u32,
    /// The story that was told last: some of it goes on after its end.
    #[serde(default)]
    pub(crate) gespielt: Option<crate::vorfall::Vorfall>,
    /// What one may watch at night, and what there has been: which, in which words, when.
    #[serde(default)]
    pub szene: Option<crate::szene::Szene>,
    #[serde(default)]
    pub(crate) szenen: Vec<(u8, u8, u32)>,
    #[serde(default)]
    pub(crate) letzte_szene: f64,
    #[serde(default)]
    pub(crate) schwungrad: crate::szene::Schwungrad,
    #[serde(default)]
    pub(crate) letzter_anlass: f64,
    #[serde(default)]
    pub nachtgast: Option<crate::vorfall::Gastbett>,
    #[serde(default)]
    pub(crate) gegengabe: Option<(u32, i32)>,
    /// Hours of feast that are left.
    pub fest: f32,
    /// The feast that is planned or going on.
    #[serde(default)]
    pub feier: Option<crate::fest::Feier>,
    /// Since when the stage stands on the square.
    #[serde(default)]
    pub(crate) buehne: Option<f64>,
    pub rang: Rang,
    pub buch: Buch,
    /// The first hours come one thing at a time.
    pub gefuehrt: bool,
    /// Knows the trade: everything the rank allows may be built, asked for or not.
    #[serde(default)]
    pub kenner: bool,
    pub geschichte: Geschichte,
    /// Who asks for the newest trade at the gate, and will work there.
    #[serde(default)]
    pub meister: Vec<crate::wunsch::Meister>,
    /// Stories at the fire, and what the night has promised the morning.
    #[serde(default)]
    pub feuer: Option<crate::nachtleben::Feuer>,
    #[serde(default)]
    pub schwung: Option<(crate::nachtleben::Schwung, u32)>,
    /// Who sleeps longer, and on which day.
    #[serde(default)]
    pub(crate) verschlafen: Vec<(u32, u32)>,
    #[serde(default)]
    pub(crate) nachtposten: Vec<u32>,
    /// Guards the player has placed during this raid. They stay, whatever happens elsewhere.
    #[serde(default)]
    pub(crate) alarmposten: Vec<u32>,
    /// Purses that lie where robbers fell.
    #[serde(default)]
    pub beutel: Vec<crate::truppe::Beutel>,
    /// How the village has got ready for tonight.
    #[serde(default)]
    pub vorsorge: Option<crate::truppe::Vorsorge>,
    /// What the lord has called out in this fight, and whether the hurt go home early.
    #[serde(default)]
    pub kampfart: crate::gefecht::Kampfart,
    #[serde(default)]
    pub schonen: bool,
    /// The brothers who came to bury the dead, and who fetches the children.
    #[serde(default)]
    pub beistand: Vec<u32>,
    #[serde(default)]
    pub muhme: Option<crate::beistand::Muhme>,
    /// Until then burying goes before all work.
    #[serde(default)]
    pub begraben: f64,
    #[serde(default)]
    pub herren: crate::herren::Herren,
    #[serde(default)]
    pub(crate) abbrueche: Vec<crate::abbruch::Abbruch>,
    /// The site the player wants first.
    pub zuerst: Option<u32>,
    pub(crate) naechste: u32,
    /// The stage the masons take the whole wall to.
    #[serde(default)]
    pub wehrziel: u8,
    /// Walls came early, after the first bad night.
    #[serde(default)]
    pub wehr_frei: bool,
    /// Counts the changes of old saves.
    #[serde(default)]
    pub(crate) fassung: u8,
    /// Where the chapel stands and which way its door looks.
    #[serde(default)]
    pub(crate) kapelle: Option<(Ort, f32)>,
    /// Where strangers come from, if an old wall runs round the end of the road.
    #[serde(default)]
    pub(crate) einfahrt: Option<Ort>,
    #[serde(skip)]
    pub ring: crate::ring::Ring,
    /// Where a wall could go, until the next house changes that.
    #[serde(skip)]
    pub(crate) grund: std::sync::OnceLock<Vec<crate::ring::Grund>>,
    /// Saved with what each field cost when somebody last looked: a loaded village goes on along the same ways.
    #[serde(default, with = "crate::weg::gemerkt")]
    pub(crate) karte: Karte,
    #[serde(skip, default)]
    pub(crate) verkehr: crate::platz::Verkehr,
    /// The ways want to be worked out anew at the next step, also when the save falls in between.
    #[serde(default)]
    pub(crate) gelaende_neu: bool,
    /// The map as robbers see it, as long as no wall changes.
    #[serde(skip)]
    pub(crate) raub: std::sync::OnceLock<(u64, std::sync::Arc<Karte>)>,
    #[serde(skip, default)]
    pub(crate) baenke: Option<Vec<(Ort, crate::hof::Stueck)>>,
    #[serde(skip, default)]
    waende_neu: bool,
    /// What stands on the square only now and then: place, turn, size.
    #[serde(skip)]
    pub(crate) gestelle: Vec<(Ort, f32, [f32; 2])>,
    /// How wet the ground is, 0 to 1.
    #[serde(default = "trocken")]
    pub nass: f32,
    /// On a quiet bay. How thick it is elsewhere, eisdicke knows.
    #[serde(default)]
    pub eis: crate::wetter::Eis,
    #[serde(default)]
    pub bahn: Option<crate::eis::Bahn>,
    /// What it looked like when there was no room for one.
    #[serde(skip)]
    pub(crate) keine_bahn: u64,
    #[serde(skip)]
    pub(crate) ufer: (u32, Vec<(Ort, f32)>),
    #[serde(default)]
    pub(crate) bruecken: Vec<crate::strasse::Bruecke>,
    /// The main street as it should run, and how much of it is firm.
    #[serde(default)]
    pub(crate) hauptweg: (Vec<Vec<Ort>>, f32),
    /// The next one while it is being planned: the branch that is due, and those there are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) hauptplan: Option<(u8, Vec<Vec<Ort>>)>,
    /// Where a postern would help most: the ways still to be looked at, and what each wall has scored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) pfortenwahl: Option<(Vec<(Ort, Ort)>, Vec<(u32, f32)>)>,
    #[serde(skip, default)]
    pub(crate) stuempfe: Vec<usize>,
    #[serde(skip)]
    pub(crate) verplant: std::collections::HashMap<u32, (Vorrat, Vorrat)>,
}
/// Older saves do not know how wet it was.
fn trocken() -> f32 {
    -1.
}
/// What has happened once, for ranks and the first hours.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Geschichte {
    #[serde(deserialize_with = "crate::reihe")]
    pub gemacht: [u32; WAREN],
    pub winter_ohne_not: bool,
    pub not_im_winter: bool,
    pub feste: u32,
    pub tote: u32,
    pub letzter_ueberfall: u32,
    pub letztes_fest: u32,
    pub gewerk_seit: f64,
    #[serde(default)]
    pub letzter_dieb: u32,
    #[serde(default)]
    pub erwischt: u32,
    /// How often somebody has bought at one of our own stalls.
    #[serde(default)]
    pub marktkauf: u32,
    /// The day the town got its letter, counted from one.
    #[serde(default)]
    pub frei: u32,
    /// The ring was closed once.
    #[serde(default)]
    pub ring: bool,
    /// Raids so far, and how many in a row nobody has stood up to.
    #[serde(default)]
    pub ueberfaelle: u32,
    #[serde(default)]
    pub wehrlos: u32,
    /// The day on which raiders last went home with nothing.
    #[serde(default)]
    pub sieg: u32,
    /// How the last raid went, until somebody tells it: so many fell, so many ran.
    #[serde(default)]
    pub nachtwerk: Option<(u16, u16)>,
    /// It was in broad daylight.
    #[serde(default)]
    pub tagwerk: bool,
    /// The night in which the friends of those we have driven out come.
    #[serde(default)]
    pub rache: u32,
    /// Who fell since the last morning.
    #[serde(default)]
    pub gefallene: Vec<String>,
    /// The children who went along with their aunt.
    #[serde(default)]
    pub abgeholt: Vec<String>,
    /// What the robbers have carried off and not eaten yet.
    #[serde(default)]
    pub raubgut: Vec<(Ware, u16)>,
    /// The day of the last order from the castle, counted from one.
    #[serde(default)]
    pub befohlen: u32,
}
/// Hours of sunrise and sunset at this point of the year, from nought to one.
pub fn sonne_am(gang: f32) -> (f32, f32) {
    let s = ((gang - 0.125) * std::f32::consts::TAU).sin();
    (5.9 - s, 18.6 + s)
}
pub const NAMEN_M: [&str; 40] = [
    "Konrad",
    "Heinrich",
    "Ulrich",
    "Bertold",
    "Dietrich",
    "Gerold",
    "Hartmut",
    "Kuno",
    "Lambert",
    "Markwart",
    "Ortwin",
    "Ruprecht",
    "Sigbert",
    "Volkmar",
    "Wenzel",
    "Eckart",
    "Gunther",
    "Hannes",
    "Jost",
    "Klaus",
    "Lorenz",
    "Matthes",
    "Niklas",
    "Peter",
    "Rudolf",
    "Stoffel",
    "Till",
    "Veit",
    "Wolfram",
    "Albrecht",
    "Balthasar",
    "Clemens",
    "Diepold",
    "Emmerich",
    "Fritz",
    "Gottfried",
    "Hilmar",
    "Jakob",
    "Kaspar",
    "Leonhard",
];
pub const NAMEN_F: [&str; 40] = [
    "Adelheid",
    "Berta",
    "Cäcilie",
    "Dorothea",
    "Elsbeth",
    "Frieda",
    "Gertrud",
    "Hedwig",
    "Irmgard",
    "Jutta",
    "Kunigunde",
    "Lisbeth",
    "Mechthild",
    "Notburga",
    "Ottilie",
    "Richilde",
    "Sophia",
    "Trude",
    "Ursula",
    "Walburga",
    "Agnes",
    "Barbara",
    "Christina",
    "Demut",
    "Engel",
    "Gisela",
    "Hildegard",
    "Ida",
    "Katharina",
    "Luitgard",
    "Margarete",
    "Neidhild",
    "Petronella",
    "Roswitha",
    "Swanhild",
    "Thekla",
    "Uta",
    "Veronika",
    "Wiltrud",
    "Apollonia",
];
pub const FAMILIEN: [&str; 44] = [
    "Rabe",
    "Haberkorn",
    "Stoltz",
    "Birnbaum",
    "Kesselring",
    "Fuchs",
    "Wiesner",
    "Ziegler",
    "Moosbach",
    "Holzapfel",
    "Kranich",
    "Dachs",
    "Lindner",
    "Quast",
    "Rübsam",
    "Schimmel",
    "Tannhäuser",
    "Unkraut",
    "Vogel",
    "Wackernagel",
    "Ackermann",
    "Bärlauch",
    "Distel",
    "Eberle",
    "Feldhase",
    "Gansler",
    "Hopfer",
    "Igel",
    "Jungblut",
    "Krautwurst",
    "Löffler",
    "Mühlbach",
    "Nussbaum",
    "Ochsner",
    "Pfefferle",
    "Rauch",
    "Specht",
    "Trautwein",
    "Ulmer",
    "Veilchen",
    "Weidlich",
    "Zapf",
    "Kuckuck",
    "Hirschmann",
];
/// How many make up their minds in one step.
const BEDACHT: u32 = 12;
impl Welt {
    pub fn neu(saat: u64) -> Self {
        Self::gewuerfelt(saat).0
    }
    /// The village, and what was wrong with the valleys that were thrown before this one.
    pub fn gewuerfelt(saat: u64) -> (Self, Vec<&'static str>) {
        use crate::tal::{GRUNDTAELER, Riss};
        let mut warum = vec![];
        if saat >= GRUNDTAELER {
            // Thrown again until people can live there. The seed decides every throw, so it always ends with the same valley.
            for k in 0..400 {
                let w = Self::mit(Riss::wuerfeln(saat, k), saat);
                match w.unbewohnbar() {
                    None => return (w, warum),
                    Some(m) => warum.push(m),
                }
            }
        }
        (Self::mit(Riss::grundtal((saat % 3) as u8, saat), saat), warum)
    }
    /// A village at the start of its days, in the valley that was planned.
    pub(crate) fn mit(riss: crate::tal::Riss, saat: u64) -> Self {
        let adern = riss.adern.clone();
        let land = Land::aus(riss, saat);
        let mut w = Welt {
            saat,
            name: String::new(),
            zeit: BEGINN,
            zufall: Zufall(saat.wrapping_mul(0x2545f4914f6cdd1d) | 1),
            adern: vec![],
            land,
            bauten: vec![],
            leute: vec![],
            haushalte: vec![],
            dinge: vec![],
            wracks: vec![],
            reste: vec![],
            graeber: vec![],
            haendler: vec![],
            staende: vec![],
            weihnacht: 0,
            schuld: 0,
            schuldware: Ware::Korn,
            geliehen: None,
            banden: vec![],
            vorhaben: None,
            vorfall: None,
            ohne_vorfaelle: false,
            vorfaelle: vec![],
            chronik: vec![],
            liest: None,
            szene: None,
            szenen: vec![],
            letzte_szene: 0.,
            schwungrad: Default::default(),
            letzter_anlass: 0.,
            nachtgast: None,
            gegengabe: None,
            geruecht: None,
            gesucht: None,
            pfeile: vec![],
            beistand: vec![],
            muhme: None,
            begraben: 0.,
            tragen: vec![],
            bitten: vec![],
            meldungen: VecDeque::new(),
            gemeldet: 0,
            taler: 10,
            kerben: [None; WAREN],
            billig: [false; WAREN],
            plaene: Default::default(),
            leben: Default::default(),
            winter: Default::default(),
            fehden: Default::default(),
            jahrbuch: Default::default(),
            pegel: Default::default(),
            kasse: Default::default(),
            bestellt: [0; WAREN],
            kundschaft: [0.; 4],
            absatz: [0.; WAREN],
            anreise: vec![],
            taten: vec![],
            offen: 1,
            fest: 0.,
            feier: None,
            buehne: None,
            rang: Rang::Weiler,
            buch: Buch::default(),
            gefuehrt: true,
            kenner: false,
            geschichte: Geschichte::default(),
            meister: vec![],
            feuer: None,
            schwung: None,
            verschlafen: vec![],
            nachtposten: vec![],
            alarmposten: vec![],
            beutel: vec![],
            vorsorge: None,
            kampfart: Default::default(),
            schonen: false,
            abbrueche: vec![],
            herren: Default::default(),
            zuerst: None,
            naechste: 0,
            requisiten: vec![],
            requisitenzahl: 0,
            gespielt: None,
            wehrziel: 0,
            wehr_frei: false,
            fassung: 2,
            kapelle: None,
            einfahrt: None,
            ring: Default::default(),
            grund: Default::default(),
            karte: Karte::default(),
            verkehr: Default::default(),
            gelaende_neu: true,
            raub: Default::default(),
            waende_neu: true,
            gestelle: vec![],
            nass: -1.,
            kennung: 0,
            eis: Default::default(),
            bahn: None,
            keine_bahn: 0,
            ufer: (0, vec![]),
            bruecken: vec![],
            hauptweg: Default::default(),
            hauptplan: None,
            pfortenwahl: None,
            baenke: None,
            herberge: Default::default(),
            baumeister: Default::default(),
            vieh: Default::default(),
            nachbarfuhre: Default::default(),
            stuempfe: vec![],
            verplant: Default::default(),
        };
        w.adern_verteilen(&adern);
        w.setze(Burg, BURG, 0.12, None, true);
        // The same few houses around the well, in half of the valleys the other way round.
        let seite = |[x, z]: Ort, dreh: f32| if w.land.wesen.spiegel { ([2. * crate::hof::PLATZ[0] - x, z], -dreh) } else { ([x, z], dreh) };
        let haeuser = [([-15., -13.], 1.0), ([-16., 3.], 1.75), ([-3., 13.], 2.95), ([13., 3.], -1.8)].map(|(o, d)| seite(o, d));
        let (ort, dreh) = seite([15., -17.], -1.2);
        let lager = w.setze(Lager, ort, dreh, None, true);
        for (ort, dreh) in haeuser {
            w.setze(Wohnhaus, ort, dreh, None, true);
        }
        w.roden_ringsum();
        w.nach_dem_laden();
        w.kapelle_setzen();
        w.hof_geaendert();
        w.karte_pruefen();
        w.adern_erreichbar();
        for (k, n) in [4, 4, 5, 4, 3, 4].into_iter().enumerate() {
            let haus = w.bauten.get(k + 2).filter(|b| b.art == Wohnhaus).map(|b| b.id);
            w.familie(n, haus, None);
        }
        w.meister = w.meister_fuer(crate::wunsch::REIHE[1]).into_iter().collect();
        let start = [(Stamm, 20), (Brennholz, 14), (Bretter, 12), (Fisch, 6), (Kohl, 34)];
        for (ware, n) in start {
            w.bau_mut(lager).unwrap().lager[ware] = n;
            w.buch.rein[ware as usize] += n as i64;
        }
        let id = w.bauten[0].id;
        for (ware, n) in [(Kohl, 6), (Brennholz, 6), (Werkzeug, 3)] {
            w.bau_mut(id).unwrap().lager[ware] = n;
            w.buch.rein[ware as usize] += n as i64;
        }
        w.austreten();
        w
    }
    /// The village has stood for years: its ways are worn already.
    fn austreten(&mut self) {
        let mitte = crate::hof::PLATZ;
        let mut wege: Vec<(Ort, Ort, f32)> = self.bauten.iter().map(|b| (b.tuer(), mitte, if b.art == Wohnhaus { 0.8 } else { 1.25 })).collect();
        wege.push((self.bauten[0].tuer(), self.bauten[1].tuer(), 1.));
        wege.push((mitte, self.eingang(), 1.));
        for (a, b, breit) in wege {
            let Some(p) = self.karte.suche(a, b) else {
                continue;
            };
            for q in p.windows(2) {
                let l = abstand(q[0], q[1]);
                for k in 0..(l * 2.) as usize {
                    let t = k as f32 / (l * 2.);
                    let o = [q[0][0] + (q[1][0] - q[0][0]) * t, q[0][1] + (q[1][1] - q[0][1]) * t];
                    for (dx, dz) in [(0., 0.), (1., 0.), (-1., 0.), (0., 1.), (0., -1.)] {
                        self.land.tritt([o[0] + dx * breit, o[1] + dz * breit], 0.24);
                    }
                }
            }
        }
        for f in 0..crate::land::N * crate::land::N {
            let o = Land::ort(f);
            let r = abstand(o, mitte);
            if r < 5.5 {
                self.land.tritt(o, 0.75 * (1. - r / 6.5));
            }
        }
        self.gelaende_neu = true;
        self.karte_pruefen();
    }
    fn roden_ringsum(&mut self) {
        let bauten = std::mem::take(&mut self.bauten);
        self.land.baeume.retain(|b| !bauten.iter().any(|h| h.drin(b.ort, 2.5)));
        self.bauten = bauten;
    }
    /// No stump and no tree in a finished house or through what stands around it, in a wall that already stands a little or on the square, and none so close to it that stalls and wagons stand under the firs.
    pub(crate) fn stuempfe_weg(&mut self) {
        // Thousands of trees against hundreds of houses: first the cheap question. Farthest reaches the road before a gate.
        let steht = |h: &Bau| !h.art.burgteil() && (h.fertig() || h.wehr.is_some() && h.fortschritt > 0.1 || h.kirche.is_some() && h.stufe > 0);
        let hier: Vec<_> = self.bauten.iter().filter(|h| steht(h)).map(|h| (h.ort, h.mass()[0].hypot(h.mass()[1]) / 2. + if h.art == Tor { 9.5 } else { 5.5 }, h)).collect();
        let im_haus = |b: &crate::Baum| {
            hier.iter().any(|&(o, r, h)| {
                crate::platz::nah(o, b.ort, r)
                    && if h.wehr.is_some() { (h.fertig() || b.gefaellt.is_none()) && h.baum_stoert(b) } else { h.drin(b.ort, if h.art == Marktplatz { 4.5 } else { 0.6 }) }
            })
        };
        // Nobody sits on a bench with a trunk through it.
        let hof: Vec<_> = self
            .bauten
            .iter()
            .filter(|b| !b.art.wehr() && !b.art.reihe())
            .map(|b| (b.ort, self.hof(b)))
            .filter(|(_, s)| !s.is_empty())
            .map(|(o, s)| (o, s.iter().map(|s| abstand(o, s.ort) + s.was.mass()[0].hypot(s.was.mass()[1]) / 2. + 0.6).fold(0., f32::max), s))
            .collect();
        let im_hof = |b: &crate::Baum| hof.iter().any(|(o, r, s)| crate::platz::nah(*o, b.ort, *r) && s.iter().any(|s| s.drin(b.ort, 0.4)));
        let weg: Vec<bool> = self.land.baeume.iter().map(|b| !b.liegt() && (im_haus(b) || im_hof(b) || self.land.am_bach(b.ort, 0.6) || self.an_der_kapelle(b.ort, 1.8))).collect();
        if !weg.contains(&true) {
            return;
        }
        // Whoever has a tree in mind keeps the right one.
        let mut neu = vec![u32::MAX; weg.len()];
        let mut n = 0;
        for (i, w) in weg.iter().enumerate() {
            if !w {
                neu[i] = n;
                n += 1;
            }
        }
        for t in self.leute.iter_mut().flat_map(|m| m.plan.iter_mut()) {
            if let crate::leute::Tun::Tu(_, _, crate::leute::Wirkung::Baum(i) | crate::leute::Wirkung::Entasten(i, _) | crate::leute::Wirkung::Festtanne(i)) = t {
                *i = neu.get(*i as usize).copied().unwrap_or(u32::MAX);
            }
        }
        // Whose tree is gone has nothing to fell there.
        for i in 0..self.leute.len() {
            if self.leute[i].plan.iter().any(|t| matches!(t, crate::leute::Tun::Tu(_, _, crate::leute::Wirkung::Baum(u32::MAX)))) {
                let mut m = std::mem::take(&mut self.leute[i]);
                self.verwerfen(&mut m);
                self.leute[i] = m;
            }
        }
        let mut k = weg.into_iter();
        self.land.baeume.retain(|_| !k.next().unwrap());
        for i in &mut self.stuempfe {
            *i = neu[*i] as usize;
        }
        self.stuempfe.retain(|&i| i != u32::MAX as usize);
        self.gelaende_neu = true;
    }
    /// Robbers do not pitch their tents through a tree. In older valleys the wood still stood close around the fire.
    fn lager_lichten(&mut self) {
        let lager: Vec<Ort> = self.land.gebiete.iter().filter_map(|g| g.lager).chain(self.banden.iter().filter_map(|b| b.lager.map(|_| b.start))).collect();
        if self.leute.iter().flat_map(|m| m.plan.iter()).any(|t| matches!(t, crate::leute::Tun::Tu(_, _, crate::leute::Wirkung::Baum(_) | crate::leute::Wirkung::Festtanne(_)))) {
            // Somebody has a tree in mind, by its number. Next time.
            return;
        }
        let vorher = self.land.baeume.len();
        self.land.baeume.retain(|t| !lager.iter().any(|&l| abstand(t.ort, l) < crate::land::LAGERPLATZ));
        if self.land.baeume.len() != vorher {
            self.stuempfe = self.land.baeume.iter().enumerate().filter_map(|(i, b)| b.gefaellt.map(|_| i)).collect();
        }
    }
    /// Older saves have graves in the middle of a boulder.
    fn graeber_umbetten(&mut self) {
        for i in 0..self.graeber.len() {
            if !self.graeber[i].offen
                && self.land.ist_fels(self.graeber[i].ort)
                && let Some(o) = self.grabplatz()
            {
                self.graeber[i].ort = o;
            }
        }
    }
    /// Rebuilds what is not written into the save.
    pub fn nach_dem_laden(&mut self) {
        let faellig = std::mem::replace(&mut self.gelaende_neu, true);
        self.hof_geaendert();
        self.stuempfe = self.land.baeume.iter().enumerate().filter_map(|(i, b)| b.gefaellt.map(|_| i)).collect();
        self.verplant.clear();
        for d in &mut self.dinge {
            d.verplant = 0;
        }
        for i in 0..self.leute.len() {
            let plan = self.leute[i].plan.clone();
            self.merke(&plan, 1);
        }
        self.land.baeche();
        self.graeber_umbetten();
        self.land.eis_neu();
        self.land.strassen_nachtragen();
        let gemerkt = std::mem::take(&mut self.karte.kosten);
        let zertreten = (!self.land.buesche.is_empty()).then(|| std::mem::take(&mut self.land.zertreten));
        self.gestelle_pruefen();
        self.karte_pruefen();
        if faellig {
            self.wege_neu(&gemerkt);
        } else {
            self.karte.erinnern(gemerkt);
            if let Some(z) = zertreten {
                self.land.dickicht_erinnern(z);
            }
        }
        if self.nass < 0. {
            self.nass = crate::wetter::nass(self.zeit);
            self.bruecken_neu();
            self.hauptweg_neu();
        }
    }
    pub fn speichern(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
    pub fn laden(text: &str) -> Result<Self, String> {
        let mut w: Welt = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if w.land.wesen.leer() {
            w.land.wesen = crate::tal::Wesen::grundtal(w.land.tal);
        }
        let felder = crate::land::N * crate::land::N;
        if w.land.hoehe.len() != (crate::land::N + 1).pow(2) || w.land.fels.len() != felder || w.land.pfad.len() != felder || w.bauten.is_empty() {
            return Err("Spielstand unvollständig".into());
        }
        w.bauten.sort_by_key(|b| b.id);
        for b in w.bauten.iter_mut().filter(|b| b.art == Weg && b.zug.is_empty()) {
            (b.zug, b.decke) = (vec![b.welt([-2., 0.]), b.welt([2., 0.])], crate::Decke::Pflaster);
        }
        if w.fassung == 0 {
            w.fassung = 1;
            w.alte_mauern();
        }
        let alt = w.fassung < 2;
        if alt {
            w.fassung = 2;
            w.alte_lager();
            w.stuempfe_weg();
        }
        w.alte_stege();
        w.alte_schmiede();
        // Squares from before anybody thought of levelling them.
        for id in w.bauten.iter().filter(|b| b.art == crate::Art::Marktplatz && b.fertig()).map(|b| b.id).collect::<Vec<_>>() {
            w.ebne(id, 1.);
        }
        w.nach_dem_laden();
        if w.leute.iter().any(|m| m.tagwerk.tag == 0) {
            w.alte_plaetze();
            w.nach_dem_laden();
        }
        w.alte_einfahrt();
        // Only now it is known where one can walk.
        w.alte_tennen();
        w.posten_pruefen();
        if alt {
            if w.strassen_an_mauern() {
                w.bruecken_neu();
                w.hauptweg_neu();
            }
            w.kapelle_setzen();
            w.nach_dem_laden();
        }
        Ok(w)
    }
    /// A piece begun before there were three heats, at a place where the anvil stands by now: the smith steps to where he works today and turns to the anvil.
    fn alte_schmiede(&mut self) {
        for m in &mut self.leute {
            let bau = |t: &Tun| if let Tun::Tu(Haltung::Schmieden, _, Wirkung::Werkt(id) | Wirkung::Rezept(id)) = t { Some(*id) } else { None };
            let Some((i, id)) = m.plan.iter().enumerate().find_map(|(i, t)| bau(t).map(|id| (i, id))) else { continue };
            if i > 0 && matches!(m.plan[i - 1], Tun::Schau(_)) {
                continue;
            }
            let Some(b) = self.bauten.iter().find(|b| b.id == id && b.art == Schmiede) else { continue };
            let (platz, amboss) = (b.welt(Schmiede.werkplatz().unwrap().0), b.welt(crate::werk::AMBOSS));
            let hin = (amboss[0] - m.ort[0]).atan2(amboss[1] - m.ort[1]);
            if i > 0 || abstand(platz, m.ort) > 0.2 || (hin - m.blick).cos() < 0.99 {
                m.plan.insert(i, Tun::Schau(amboss));
                m.plan.insert(i, Tun::Geh(platz));
            }
        }
    }
    /// Robbers who lit their fire in the brook move to dry ground, everything they have with them.
    fn alte_lager(&mut self) {
        for g in 0..self.land.gebiete.len() {
            let Some(alt) = self.land.gebiete[g].lager else { continue };
            let neu = self.land.lagerplatz(alt);
            let bande = self.banden.iter().position(|b| b.lager == Some(g));
            let kampf = bande.is_some_and(|k| self.leute.iter().any(|m| m.rolle == Rolle::Raeuber(self.banden[k].id) && m.gegner.is_some()));
            if neu == alt || kampf {
                continue;
            }
            self.land.gebiete[g].lager = Some(neu);
            let Some(k) = bande else { continue };
            self.banden[k].start = neu;
            let id = self.banden[k].id;
            for m in self.leute.iter_mut().filter(|m| m.rolle == Rolle::Raeuber(id) && m.tot.is_none() && abstand(m.ort, alt) < 14.) {
                m.ort = [m.ort[0] + neu[0] - alt[0], m.ort[1] + neu[1] - alt[1]];
                m.pfad.clear();
                m.plan.clear();
            }
        }
    }
    /// Stages from before anybody asked for water under them: each moves out along its own line, with whoever stands on it.
    fn alte_stege(&mut self) {
        for i in 0..self.bauten.len() {
            let alt = self.bauten[i].clone();
            if alt.art != crate::Art::Fischer || self.land.nass(alt.ort) {
                continue;
            }
            let Some(ort) = (1..24).map(|k| alt.welt([0., k as f32 * 0.25])).find(|p| self.land.nass(*p)) else { continue };
            self.bauten[i].ort = ort;
            let mit = |p: &mut Ort| {
                if alt.drin(*p, 0.1) {
                    *p = [p[0] + ort[0] - alt.ort[0], p[1] + ort[1] - alt.ort[1]];
                }
            };
            for m in &mut self.leute {
                mit(&mut m.ort);
                m.pfad.clear();
                for t in &mut m.plan {
                    if let Tun::Geh(p) | Tun::Renn(p) | Tun::Schau(p) = t {
                        mit(p);
                    }
                }
            }
        }
    }
    // Time
    pub fn tag(&self) -> u32 {
        (self.zeit / TAG as f64) as u32
    }
    pub fn stunde(&self) -> f32 {
        ((self.zeit / TAG as f64).fract() * 24.) as f32
    }
    /// 0 spring, 1 summer, 2 autumn, 3 winter.
    pub fn jahreszeit(&self) -> u32 {
        self.tag() / JAHRESZEIT % 4
    }
    pub fn jahr(&self) -> u32 {
        self.tag() / (JAHRESZEIT * 4)
    }
    /// 0..1 through the year, the first day of spring is 0.
    pub fn jahresgang(&self) -> f32 {
        ((self.zeit / (TAG as f64 * JAHRESZEIT as f64 * 4.)).fract()) as f32
    }
    /// Hours of sunrise and sunset: six to ten minutes of night.
    pub fn sonne(&self) -> (f32, f32) {
        sonne_am(self.jahresgang())
    }
    pub fn nacht(&self) -> bool {
        let (auf, ab) = self.sonne();
        let h = self.stunde();
        h < auf || h > ab
    }
    pub fn arbeitszeit(&self) -> bool {
        let (auf, ab) = self.sonne();
        let h = self.stunde();
        h > auf.max(5.6) + 0.35 && h < ab.min(18.6) - 0.2
    }
    pub fn markttag(&self) -> bool {
        self.ist_markttag(self.tag())
    }
    pub fn ist_markttag(&self, tag: u32) -> bool {
        tag % 4 == 3
    }
    pub fn dorf(&self) -> impl Iterator<Item = &Mensch> {
        self.leute.iter().filter(|m| m.rolle == Rolle::Dorf)
    }
    /// Who lives here. Whoever still waits for a grave is mourned, not counted.
    pub fn einwohner(&self) -> usize {
        self.dorf().filter(|m| m.tot.is_none()).count()
    }
    pub fn melde(&mut self, was: Was, ort: Ort) {
        self.gemeldet += 1;
        if matches!(
            was,
            Was::Neu(_)
                | Was::Bitte(_)
                | Was::Haendler(_)
                | Was::Raeuber(_)
                | Was::Leiter(_)
                | Was::Schleicher
                | Was::Feuerschein(_)
                | Was::Rang(_)
                | Was::Vorfall(..)
                | Was::Koffer(_)
                | Was::Schuerfer(..)
        ) {
            self.anlass();
        }
        // In which words it is told.
        let nr = match &was {
            Was::Vorfall(s, _) | Was::Ausgang(s, ..) => self.akte(s.nummer()).map_or(0, |a| a.fassung + crate::schritte::MAL * a.mal),
            Was::Szene(..) => self.szene.as_ref().map_or(0, |s| s.fassung),
            Was::Bitte(_) => self.bitten.last().map_or(0, |b| b.mal),
            _ => 0,
        };
        self.notiere(&was, nr);
        self.meldungen.push_back(Meldung { zeit: self.zeit, was, ort, nr });
        if self.meldungen.len() > 60 {
            // Small talk goes first, or by the evening nobody finds the harvest any more. The newest stay as they are.
            let alt = self.meldungen.iter().take(30).position(|m| matches!(m.was, Was::Vorfall(..) | Was::Ausgang(..) | Was::Szene(..)));
            self.meldungen.remove(alt.unwrap_or(0));
        }
    }
    // Goods
    pub(crate) fn mache(&mut self, w: Ware, n: u16) {
        self.buch.rein[w as usize] += n as i64;
        self.geschichte.gemacht[w as usize] += n as u32;
    }
    pub(crate) fn verbrauche(&mut self, w: Ware, n: u16) {
        self.buch.raus[w as usize] += n as i64;
    }
    /// Every load that exists right now, wherever it is.
    pub fn alles(&self) -> [i64; WAREN] {
        let mut s = [0i64; WAREN];
        for b in &self.bauten {
            for (fach, n) in s.iter_mut().zip(b.lager.0) {
                *fach += n as i64;
            }
        }
        for m in &self.leute {
            if let Some((w, n)) = m.traegt {
                s[w as usize] += n as i64;
            }
        }
        for d in &self.dinge {
            s[d.ware as usize] += d.menge as i64;
        }
        for b in &self.banden {
            for (fach, n) in s.iter_mut().zip(b.hort.0) {
                *fach += n as i64;
            }
        }
        s
    }
    /// Nothing is conjured: what is there is what came in less what was used.
    pub fn bilanz(&self) -> Result<(), String> {
        let da = self.alles();
        for w in Ware::ALLE {
            let i = w as usize;
            if da[i] != self.buch.rein[i] - self.buch.raus[i] {
                return Err(format!("{}: {} da, {} erwartet", w.name(), da[i], self.buch.rein[i] - self.buch.raus[i]));
            }
        }
        Ok(())
    }
    /// Remembers which goods a plan will fetch and bring.
    pub(crate) fn merke(&mut self, plan: &VecDeque<Tun>, wie: i32) {
        for t in plan {
            self.merke_eins(t, wie);
        }
    }
    pub(crate) fn merke_eins(&mut self, t: &Tun, wie: i32) {
        let Tun::Tu(_, _, w) = t else { return };
        let (bei, ware, n, rein) = match *w {
            Wirkung::Nimm(s, w, n) => (s, w, n, false),
            Wirkung::Gib(s, w, n) => (s, w, n, true),
            _ => return,
        };
        let dazu = |alt: &mut u16| *alt = (*alt as i32 + wie * n as i32).max(0) as u16;
        match bei {
            Stelle::Bau(id) => {
                let v = self.verplant.entry(id).or_default();
                dazu(if rein { &mut v.1[ware] } else { &mut v.0[ware] });
            }
            Stelle::Ding(id) => {
                if let Some(d) = self.dinge.iter_mut().find(|d| d.id == id) {
                    dazu(&mut d.verplant);
                }
            }
        }
    }
    /// What nobody has laid claim to yet.
    pub(crate) fn uebrig(&self, b: &Bau, w: Ware) -> u16 {
        b.lager[w].saturating_sub(self.verplant.get(&b.id).map_or(0, |v| v.0[w]))
    }
    /// What is on its way there.
    pub fn kommt(&self, id: u32, w: Ware) -> u16 {
        self.verplant.get(&id).map_or(0, |v| v.1[w])
    }
    pub(crate) fn kommt_alles(&self, id: u32) -> u16 {
        self.verplant.get(&id).map_or(0, |v| v.1.summe())
    }
    /// Two trunks lie at the block then, one for each axe, and nobody clears the second away again.
    pub(crate) fn holz_knapp(&self) -> bool {
        self.jahreszeit() >= 2 && self.bestand(Brennholz) < self.holz_reicht()
    }
    /// May this good be taken out of this house by anybody?
    pub(crate) fn abgabe(&self, b: &Bau, w: Ware) -> bool {
        if b.abriss {
            return true;
        }
        if !b.fertig() || matches!(b.art, Wohnhaus | Taverne) {
            return false;
        }
        match b.art {
            // The post for the hole in the gate stays there.
            Mauer | Tor | Eckturm => b.wehr.as_ref().is_none_or(|w| w.schaden <= 0.),
            Wachturm if w == Waffen => b.betrieb == crate::bauen::Betrieb::Steht,
            // What lies on a stall is sold there, not cleared back into the store.
            Marktplatz => !self.fuer_den_markt(w) && !self.staende.iter().any(|s| s.ware == w),
            Holzfaeller => {
                w == Brennholz
                    || w == Stamm
                        && (b.betrieb == crate::bauen::Betrieb::Steht
                            || b.lager[Stamm] > 1 && (b.lager[Stamm] > 2 || !self.holz_knapp())
                            || self.bestand(Brennholz) >= self.ziel(Brennholz))
            }
            Schmiede => matches!(w, Werkzeug | Waffen),
            // The guests' supper.
            Gaestehaus => !crate::gasthaus::SPEISE.contains(&w),
            _ => match b.art.weise() {
                Weise::Werk(_, ein, _) => !ein.iter().any(|p| p.0 == w),
                _ => true,
            },
        }
    }
    /// The nearest place that has the good and may give it away.
    pub(crate) fn quelle(&self, von: Ort, w: Ware, n: u16, ausser: Option<u32>) -> Option<(Stelle, Ort, u16)> {
        // The one bolt of cloth for the market cross is not cut into shirts first.
        if matches!(w, Ware::Tuch | Ware::Eisen) {
            // The church takes a year: the smith cannot wait that long for his iron.
            let kirche = self.kirche().filter(|_| w == Ware::Eisen && self.bestand(Ware::Werkzeug) < 3).map_or(0, |b| b.fehlt(w).saturating_sub(self.kommt(b.id, w)));
            let am_bau = self.am_bau_fehlt(w).saturating_sub(kirche) as u32;
            if am_bau > 0 && self.bestand(w) <= am_bau && ausser.and_then(|id| self.bau(id)).is_none_or(|b| b.fertig()) {
                return None;
            }
        }
        let bauten =
            self.bauten.iter().filter(|b| b.lager[w] >= n && Some(b.id) != ausser && self.abgabe(b, w)).map(|b| (Stelle::Bau(b.id), self.griff(b, w).0, self.uebrig(b, w)));
        let dinge = self.dinge.iter().filter(|d| d.ware == w).map(|d| (Stelle::Ding(d.id), d.ort, d.menge.saturating_sub(d.verplant)));
        bauten.chain(dinge).filter(|q| q.2 >= n).min_by(|a, b| abstand(a.1, von).total_cmp(&abstand(b.1, von)))
    }
    /// Could this house have a piece of it fetched right now?
    pub fn zu_haben(&self, w: Ware, fuer: u32) -> bool {
        self.bau(fuer).is_some_and(|b| self.quelle(b.ort, w, 1, Some(fuer)).is_some())
    }
    /// The nearest store with room.
    pub(crate) fn senke(&self, von: Ort, w: Ware, n: u16) -> Option<(u32, Ort)> {
        self.bauten
            .iter()
            .filter(|b| b.fertig() && b.art.lager() && b.frei() >= n + self.kommt_alles(b.id))
            .map(|b| {
                // The cellar keeps food cool and is asked for it first.
                let naeher = if b.art == Keller {
                    // Boards need no cool place: they go there only when nothing else is near.
                    if w.essbar() { 0.3 } else { 3. }
                } else if b.art == Burg {
                    1.35
                } else {
                    1.
                };
                (b.id, b.tuer(), abstand(b.tuer(), von) * naeher)
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|p| (p.0, p.1))
    }
    /// Goods lie where one gets at them: not in the water nor under a house, except at a workplace one enters. A sheaf stays in the corn.
    pub(crate) fn legeplatz(&self, ort: Ort) -> Ort {
        // A stage that is not built yet is nothing but water.
        let traegt = |b: &Bau| b.art == Acker || b.art.begehbar() && (b.art != Art::Fischer || b.fertig());
        if self.karte.frei(ort) || self.bauten.iter().any(|b| traegt(b) && b.drin(ort, 1.)) {
            return ort;
        }
        self.karte.nah(ort).map_or(ort, Land::ort)
    }
    pub(crate) fn lege_hin(&mut self, ort: Ort, ware: Ware, menge: u16) {
        let ort = self.legeplatz(ort);
        self.naechste += 1;
        let dreh = self.zufall.zwischen(0., 6.28);
        self.dinge.push(Ding { id: self.naechste, ort, dreh, ware, menge, seit: self.zeit, holz: 0, hoch: 0., verplant: 0 });
    }
    // People
    pub(crate) fn familie(&mut self, koepfe: usize, haus: Option<u32>, von: Option<Ort>) -> u32 {
        self.naechste += 1;
        let id = self.naechste;
        let name = {
            let start = self.zufall.unter(FAMILIEN.len());
            (0..FAMILIEN.len()).map(|k| FAMILIEN[(start + k) % FAMILIEN.len()]).find(|n| !self.haushalte.iter().any(|h| h.name == *n)).unwrap_or(FAMILIEN[start])
        };
        self.haushalte.push(Haushalt {
            id,
            name: name.into(),
            haus,
            hunger: 0.,
            gegessen: 0,
            kalt: 0.,
            glut: 0.4,
            satt: 0.,
            laune: 0.2,
            gruende: vec![],
            speisen: vec![],
            bier: 0.,
            tuch: 0.,
            versprechen: 0.,
            abgewiesen: 0.,
            trauer: 0.,
            koffer: false,
            gepackt: 0,
            seit: self.tag(),
            zank: 0.,
            dank: 0.,
            kind: None,
            geburt: 0,
            gebeten: vec![],
        });
        let vor = haus.and_then(|h| self.bau(h)).or(self.bauten.first()).map_or([0.; 2], |b| b.tuer());
        for k in 0..koepfe {
            let wer = match k {
                0 => Wer::Mann,
                1 => Wer::Frau,
                2 if koepfe != 4 || self.zufall.zahl() < 0.35 => [Wer::Mann, Wer::Frau][self.zufall.unter(2)],
                _ => Wer::Kind,
            };
            let liste = match wer {
                Wer::Mann => &NAMEN_M,
                Wer::Frau => &NAMEN_F,
                Wer::Kind if self.zufall.zahl() < 0.5 => &NAMEN_M,
                _ => &NAMEN_F,
            };
            let start = self.zufall.unter(40);
            let vorname = (0..40).map(|i| liste[(start + i) % 40]).find(|n| !self.leute.iter().any(|m| m.name == *n)).unwrap_or(liste[start]);
            let um = self.zufall.zwischen(0., 6.28);
            let r = self.zufall.zwischen(0.5, 2.);
            let mitte = von.unwrap_or(vor);
            let ort = [mitte[0] + r * um.sin(), mitte[1] + r * um.cos()];
            // A face nobody has yet, or the one that is rarest here.
            let gesicht = {
                let (g, n) = (self.zufall.unter(64) as u8, crate::leute::koepfe(wer));
                let hat = |f: u8| self.leute.iter().filter(|m| m.wer == wer && m.gesicht % n == f % n).map(|m| 1 + 64 * (m.gesicht / n % 4 == f / n % 4) as u32).sum::<u32>();
                (0..4 * n).map(|k| (g + k) % (4 * n)).min_by_key(|&f| hat(f)).unwrap_or(g)
            };
            let neu = self.mensch(vorname, wer, id, Rolle::Dorf, ort, gesicht);
            if let Some(m) = self.leute.last_mut().filter(|m| von.is_some() && m.id == neu) {
                m.buendel = true;
            }
        }
        id
    }
    pub(crate) fn mensch(&mut self, name: &str, wer: Wer, haushalt: u32, rolle: Rolle, ort: Ort, gesicht: u8) -> u32 {
        self.naechste += 1;
        let ort = if self.frei_fuer(0, ort) { ort } else { self.daneben(self.naechste, ort).unwrap_or(ort) };
        let mut m = Mensch { id: self.naechste, name: name.into(), wer, haushalt, rolle, ort, gesicht, leben: 1., ..Mensch::default() };
        m.tagwerk.tag = self.tag() + 1;
        m.da = self.tag() + 1;
        self.leute.push(m);
        self.naechste
    }
    pub fn wer(&self, id: u32) -> Option<&Mensch> {
        self.leute.iter().find(|m| m.id == id)
    }
    pub fn haushalt(&self, id: u32) -> Option<&Haushalt> {
        self.haushalte.iter().find(|h| h.id == id)
    }
    /// The house a household sleeps in: its own or the castle.
    pub(crate) fn heim(&self, haushalt: u32) -> u32 {
        self.haushalt(haushalt).and_then(|h| h.haus).unwrap_or(self.bauten[0].id)
    }
    /// Can one stand here?
    pub fn karte_frei(&self, p: Ort) -> bool {
        self.karte.frei(p)
    }
    pub(crate) fn hof_geaendert(&mut self) {
        self.baenke = None;
        self.grund.take();
        self.waende_neu = true;
        self.gelaende_neu = true;
    }
    pub(crate) fn karte_pruefen(&mut self) {
        if self.gelaende_neu {
            self.gelaende_neu = false;
            if self.waende_neu {
                self.waende_neu = false;
                for i in 0..self.bauten.len() {
                    if self.bauten[i].abriss {
                        self.raeume_bau(self.bauten[i].id, false);
                    }
                }
                self.dickicht_neu();
                self.land.dickicht_pruefen();
                let mut alt = std::mem::take(&mut self.karte);
                alt.beet = self.beete();
                let mut wand = vec![false; crate::land::N * crate::land::N];
                self.waende_haeuser(&mut wand);
                let haeuser = wand.clone();
                self.wehr_waende(&mut wand);
                self.pfahl_waende(&mut wand);
                let vorher = alt.kosten.clone();
                self.karte = Karte::neu(&self.land, &wand, alt);
                self.karte.umzaeunt(&self.zaeune(), &self.arbeitsorte());
                let steht = |b: &&Bau| matches!(b.art, Art::Mauer | Art::Eckturm) && b.haelt() && b.wehr.as_ref().is_some_and(|w| !w.pforte);
                self.karte.ummauert(&self.bauten.iter().filter(steht).map(|b| (b.ort, b.dreh, [b.mass()[0] + 0.2, 0.2])).collect::<Vec<_>>());
                self.wege_neu(&vorher);
                self.ring_pruefen(&haeuser);
                // What lay on a stage that is gone now lies ashore.
                for i in 0..self.dinge.len() {
                    if self.land.nass(self.dinge[i].ort) {
                        self.dinge[i].ort = self.legeplatz(self.dinge[i].ort);
                    }
                }
                self.karte.pforten(self.bauten.iter().filter(|b| b.haelt() && b.wehr.as_ref().is_some_and(|w| w.pforte)).map(|b| b.ort).collect());
            } else {
                self.dickicht_neu();
                self.land.dickicht_pruefen();
                self.karte.auffrischen(&self.land);
            }
        }
        // Whoever asks looks whether it still fits; here it only makes room for a new one.
        if self.raub.get().is_some_and(|r| self.banden.is_empty() || (self.zeit * 10.).round() as u64 % 10 == 0 && r.0 != self.waende_wie()) {
            self.raub.take();
        }
    }
    /// Whoever is on a way that has just been built over looks for another one.
    fn wege_neu(&mut self, vorher: &[u8]) {
        let zu: Vec<bool> = vorher.iter().zip(&self.karte.kosten).map(|(a, b)| *a > 0 && *b == 0).collect();
        if !zu.contains(&true) {
            return;
        }
        let versperrt = |p: Ort| Land::feld(p).is_some_and(|f| zu.get(f) == Some(&true));
        // Who stands or works right there steps out first.
        for m in
            self.leute.iter_mut().filter(|m| m.pfad.is_empty() && m.drin.is_none() && m.hoch <= 0. && m.tot.is_none() && m.gegner.is_none() && m.hand.is_none() && versperrt(m.ort))
        {
            let frei = !matches!(m.plan.front(), None | Some(Tun::Geh(_) | Tun::Renn(_) | Tun::Tu(_, _, Wirkung::Bahre(_))));
            if let Some(o) = self.karte.nah(m.ort).filter(|_| frei && !self.bauten.iter().any(|b| b.art.begehbar() && b.drin(m.ort, 1.))) {
                m.plan.push_front(Tun::Geh(Land::ort(o)));
                m.seit = 0.;
            }
        }
        let quer = |mut von: Ort, pfad: &[Ort]| {
            pfad.iter().rev().any(|&z| {
                let n = (abstand(von, z) / 0.4).ceil().max(1.);
                let (a, b) = (std::mem::replace(&mut von, z), z);
                (1..=n as u32).any(|k| versperrt([a[0] + (b[0] - a[0]) * k as f32 / n, a[1] + (b[1] - a[1]) * k as f32 / n]))
            })
        };
        self.leute.iter_mut().filter(|m| quer(m.ort, &m.pfad)).for_each(|m| m.pfad.clear());
        self.tragen_neu(quer);
    }
    /// A tenth of a second.
    pub fn schritt(&mut self) {
        let vorher = (self.tag(), self.stunde());
        self.zeit += SCHRITT as f64;
        self.abbruch_schritt();
        self.gestelle_pruefen();
        self.karte_pruefen();
        for b in &mut self.bauten {
            b.ruhe += SCHRITT;
        }
        self.stuempfe.retain(|&i| {
            let b = &mut self.land.baeume[i];
            let Some(t) = &mut b.gefaellt else { return false };
            *t += SCHRITT;
            if b.arbeit <= 0. {
                b.arbeit = (b.arbeit - SCHRITT).max(crate::land::laengst());
            }
            true
        });
        let stunde = self.stunde();
        self.verkehr.erfasse(&self.leute);
        self.tore_schritt(SCHRITT);
        self.hauptweg_weiter();
        self.pforte_waehlen();
        let buehne = self.buehne();
        let lager: Vec<Ort> = self.bauten.iter().filter(|b| b.art == Art::Lager && b.fertig()).map(|b| b.tuer()).collect();
        let regen = self.regnet();
        let kommt_an = |m: &Mensch, z: Ort| lager.iter().any(|&t| crate::platz::nah(t, z, 0.01) && crate::platz::nah(t, m.ort, crate::platz::ANKUNFT));
        let mut bedacht = 0;
        for i in 0..self.leute.len() {
            // Walkers on a known route, sleepers and simple waits stay in place in the vector.
            let m = &mut self.leute[i];
            if m.tot.is_none() && m.gegner.is_none() && m.hand.is_none() {
                let wartet = match m.plan.front() {
                    Some(t @ (Tun::Geh(z) | Tun::Renn(z))) if !m.pfad.is_empty() && !m.steckt() && !kommt_an(m, *z) && !matches!(m.rolle, Rolle::Raeuber(_)) => {
                        let rennt = matches!(t, Tun::Renn(_));
                        let (vor, rest) = self.leute.split_at_mut(i);
                        let (m, nach) = rest.split_first_mut().unwrap();
                        let weg = crate::platz::Weg {
                            land: &mut self.land,
                            karte: &self.karte,
                            verkehr: &self.verkehr,
                            tore: &self.ring.tore,
                            vor,
                            nach,
                            nass: self.nass,
                            regen,
                            buehne,
                            nahe: ([0; crate::platz::UMSTEHENDE], 0),
                        };
                        m.seit += SCHRITT;
                        if Self::weitergehen(weg, m, rennt, SCHRITT, None, false) {
                            m.plan.pop_front();
                            m.seit = 0.;
                        }
                        continue;
                    }
                    Some(Tun::Bis(h, bis)) => *h == m.haltung && !crate::leute::ausgeschlafen(stunde, *bis),
                    Some(Tun::Tu(h, bis, Wirkung::Nichts)) => *h == m.haltung && m.seit + SCHRITT < *bis,
                    // Work that has begun and only takes its time.
                    Some(Tun::Tu(h, bis, w)) if *h == m.haltung && m.seit > 0. && m.seit + SCHRITT < *bis && *h != Haltung::Kaufen => match w.dauert(m.arbeit) {
                        Some(bank) => {
                            if let Some(b) = bank.and_then(|id| self.bauten.iter_mut().find(|b| b.id == id)) {
                                b.ruhe = 0.;
                            }
                            true
                        }
                        None => false,
                    },
                    _ => false,
                };
                if wartet {
                    m.seit += SCHRITT;
                    m.tempo = 0.;
                    continue;
                }
            }
            // When the bell rings, the whole village thinks at once: a few with every step, the others a moment later.
            if m.plan.is_empty() && m.rolle == Rolle::Dorf && m.tot.is_none() && m.gegner.is_none() && m.hand.is_none() {
                if bedacht == BEDACHT {
                    m.seit += SCHRITT;
                    m.tempo = 0.;
                    continue;
                }
                bedacht += 1;
            }
            let mut m = std::mem::take(m);
            self.mensch_schritt(&mut m, SCHRITT);
            self.leute[i] = m;
        }
        self.zuege_ziehen(SCHRITT);
        self.kirche_schritt(SCHRITT);
        self.vieh_schritt();
        self.kampf_schritt(SCHRITT);
        self.tragen_schritt();
        self.requisiten_schritt(SCHRITT);
        if (self.zeit * 10.).round() as u64 % 4 == 0 {
            self.platz_machen();
        }
        if self.leute.iter().any(|m| m.fort) {
            for m in self.leute.iter().filter(|m| m.fort).cloned().collect::<Vec<_>>() {
                self.merke(&m.plan, -1);
                self.mit_leeren_haenden(&m);
                if let Some((w, n)) = m.traegt {
                    self.verbrauche(w, n);
                    if matches!(m.rolle, Rolle::Raeuber(_)) {
                        let laut = !self.raeuber_rastet(&m);
                        self.gestohlen(m.id, m.ort, w, n, laut);
                    }
                }
            }
            let mut gegangen: Vec<u32> = self.dorf().filter(|m| m.fort && m.tot.is_none()).map(|m| m.haushalt).collect();
            let kinder: Vec<String> = self.dorf().filter(|m| m.fort && m.tot.is_none() && self.muhme.is_some()).map(|m| m.name.clone()).collect();
            self.geschichte.abgeholt.extend(kinder);
            self.leute.retain(|m| !m.fort);
            gegangen.dedup();
            gegangen.into_iter().for_each(|h| self.weggezogen(h));
            self.bitten_ohne();
            self.meister_ohne();
            // Nobody keeps after a man who has left the valley.
            let da: std::collections::HashSet<u32> = self.leute.iter().map(|m| m.id).collect();
            self.leute.iter_mut().filter(|m| m.ziel.is_some_and(|z| !da.contains(&z))).for_each(|m| m.ziel = None);
            let (leute, tag) = (&self.leute, self.tag());
            self.taten.retain(|t| if t.weg { t.tag + 4 > tag } else { leute.iter().any(|m| m.id == t.dieb) });
        }
        let jetzt = (self.tag(), self.stunde());
        // Once a second, once an hour, once a day.
        let takt = (self.zeit * 10.).round() as u64;
        self.ankunft_vorbereiten(takt);
        self.markt_vorbereiten(takt);
        if takt % 10 == 0 {
            self.nass = crate::wetter::nass(self.zeit);
            self.eis_sekunde(takt);
            self.verteile_arbeit();
            self.fertige_melden();
            self.ausliefern();
            self.vorfall_sekunde();
            self.szene_sekunde();
            self.requisiten_sekunde();
            self.fest_sekunde();
            self.auszug_sekunde();
            self.maurer_sekunde();
            self.herren_sekunde();
            self.fuhre_sekunde();
            self.fehde_sekunde();
            self.mehl_im_freien();
            self.wehr_sekunde();
            self.folgen();
            if takt % 50 == 0 {
                self.pflegen();
            }
        }
        if jetzt.1 as u32 != vorher.1 as u32 {
            self.stundenschlag(jetzt.1 as u32);
        }
    }
    fn stundenschlag(&mut self, h: u32) {
        // Paths and trees change slowly.
        self.gelaende_neu |= h % 4 == 0;
        match h {
            0 => {
                let mut z = self.zufall.clone();
                self.land.ein_tag(&mut z, &self.bauten);
                self.zufall = z;
                // What has sprouted where no tree may stand goes at once, not only when the save is loaded.
                self.stuempfe_weg();
                self.lager_lichten();
                self.verderben();
                self.felder_wachsen();
            }
            5 => {
                self.arbeitspforte();
                for id in self.bauten.iter().filter(|b| b.art == crate::Art::Bauernhof).map(|b| b.id).collect::<Vec<_>>() {
                    self.tenne_suchen(id);
                }
            }
            11 | 17 => self.arbeitspforte(),
            // Before the ranks are judged at four.
            15 => {
                self.hauptweg_planen();
                self.bruecken_neu();
            }
            7 => self.ofen_kalt(),
            20..=23 => self.abendessen(h),
            _ => {}
        }
        // By daylight, so that one sees them come.
        self.zuzug(h);
        self.beistand_stunde(h);
        self.wuensche_stunde(h);
        self.markt_stunde(h);
        self.gefahr_stunde();
        self.wunden_heilen();
        if h == 6 {
            self.feierabend_miliz();
        }
        self.nacht_stunde(h);
        self.pegel_stunde();
        self.nachtleben_stunde(h);
        self.herren_stunde(h);
        self.vorhaben_stunde(h);
        self.kasse_stunde(h);
        self.leben_stunde(h);
        self.winter_stunde(h);
        self.fehde_stunde(h);
        self.jahr_stunde(h);
        self.kirche_stunde(h);
        self.gasthaus_stunde(h);
        self.meister_stunde(h);
        self.vieh_stunde(h);
    }
    fn fertige_melden(&mut self) {
        let mut weg = vec![];
        for b in &self.bauten {
            if b.abriss && b.fortschritt <= 0. && b.lager.summe() == 0 {
                weg.push(b.id);
            }
        }
        if !weg.is_empty() {
            self.bauten_fort(&weg);
        }
        self.strassen_fertig();
        let neu: Vec<Ort> = self.bauten.iter().filter(|b| b.art == Vorposten && b.fertig()).map(|b| b.ort).collect();
        for o in neu {
            self.erwerben(self.land.gebiet(o));
        }
        self.einziehen();
    }
    /// Somebody dies or leaves: what they carried stays.
    /// Out of reach with it.
    pub(crate) fn gestohlen(&mut self, wer: u32, wo: Ort, w: Ware, n: u16, laut: bool) {
        let tag = self.tag();
        let bau = self.taten.iter_mut().find(|t| t.dieb == wer && !t.weg).map(|t| {
            (t.weg, t.tag) = (true, tag);
            t.bau
        });
        // One wants to see the shelf, not the edge of the wood.
        let ort = bau.and_then(|b| self.bau(b)).map_or(wo, |b| b.tuer());
        if laut {
            self.melde(Was::Diebstahl(w, n), ort);
        }
        // They live on it, but not that fast.
        self.geschichte.raubgut.push((w, n));
        let zuviel = self.geschichte.raubgut.len().saturating_sub(10);
        self.geschichte.raubgut.drain(..zuviel);
    }
    pub fn sterben(&mut self, id: u32, woran: Tod) {
        let Some(i) = self.leute.iter().position(|m| m.id == id) else { return };
        if self.leute[i].tot.is_some() {
            return;
        }
        if self.leute[i].hoch > 0. {
            let mut m = std::mem::take(&mut self.leute[i]);
            self.absprung(&mut m);
            self.leute[i] = m;
        }
        let m = self.leute[i].clone();
        self.hinterlaesst(&m);
        self.nachfolge(&m);
        let bahre = self.fall(&m);
        let im_haus = m.drin.and_then(|h| self.bau(h)).filter(|b| b.fertig() && !b.abriss).map(|b| b.id);
        let ort = bahre.grab;
        let plan = m.plan.clone();
        self.merke(&plan, -1);
        if let Some((w, n)) = m.traegt {
            self.lege_hin(m.ort, w, n);
        }
        let p = &mut self.leute[i];
        (p.traegt, p.arbeit, p.tot, p.haltung) = (None, None, Some(0.), Haltung::Tot);
        p.plan.clear();
        p.pfad.clear();
        p.fuhre = Fuhre::Hand;
        (p.ort, p.blick, p.seit, p.tempo, p.gegner) = (bahre.ursprung, bahre.blick, 0., 0., None);
        // Who dies in bed stays there until the stretcher comes.
        if m.rolle != Rolle::Dorf || woran == Tod::Kampf || im_haus.is_none() {
            p.drin = None;
        }
        p.bahre = Some(Box::new(bahre));
        if woran == Tod::Kampf && matches!(m.rolle, Rolle::Raeuber(_)) {
            self.erschrecken(&m);
        }
        if m.rolle == Rolle::Dorf {
            self.geschichte.tote += 1;
            if woran == Tod::Kampf {
                self.geschichte.gefallene.push(m.name.clone());
            }
            self.melde(Was::Tot(m.name.clone(), woran), m.ort);
            let tag = self.tag();
            self.graeber.push(Grab { ort, name: m.name, tag, wer: id, offen: true });
            if let Some(h) = self.haushalte.iter_mut().find(|h| h.id == m.haushalt) {
                h.trauer = if woran == Tod::Alter { 0.7 } else { 1. };
            }
            self.bitten_ohne();
        }
    }
}
fn korn() -> Ware {
    Ware::Korn
}
/// Where goods can lie: a house or the open ground.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Stelle {
    Bau(u32),
    Ding(u32),
}
