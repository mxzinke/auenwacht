//! The whole state of a village and how time passes over it.
mod anfang;
mod laden;
mod pruefung;
mod takt;
mod waren;
use crate::bauen::{Art, Bau};
use crate::gebiet::Ader;
use crate::kampf::Bande;
use crate::land::Land;
use crate::leute::{Fuhre, Haltung, Mensch, Rolle};
use crate::markt::Haendler;
use crate::weg::Karte;
use crate::wunsch::{Bitte, Rang};
use crate::{Ort, TAG, Vorrat, WAREN, Ware, Zufall, kalender};
pub use anfang::{FAMILIEN, NAMEN_F, NAMEN_M};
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
    /// The house it has moved to for the winter, to share a fire: a neighbour's, or the hall of the castle.
    #[serde(default)]
    pub unter: Option<u32>,
    /// What the smaller helpings have saved, in loads.
    #[serde(default)]
    pub gespart: f32,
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
    /// Once the first has left, the others follow even if the mood turns.
    #[serde(default)]
    pub zieht_fort: bool,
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
    /// What is in the purse, in pennies: a hundred to the thaler. See steuer.rs.
    #[serde(default)]
    pub beutel: i32,
    /// Earned since somebody last came for the tax, what of it is still owed, and how often it was not there.
    #[serde(default)]
    pub verdient: i32,
    #[serde(default)]
    pub schuldet: i32,
    #[serde(default)]
    pub saeumig: u8,
    /// Evenings in a row on which they were out of humour. See beliebt.rs.
    #[serde(default)]
    pub verdrossen: u8,
    /// The day the tax was last collected here, counted from one, and until when it may wait.
    #[serde(default)]
    pub besteuert: u32,
    #[serde(default)]
    pub gestundet: u32,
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
    /// The tax takes more than the tithe, or less.
    Steuer,
    Milde,
    Erlass,
    Fuehrung,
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
    /// Of the lordship with this number and name; `u8::MAX` and none where it is about nobody but us.
    Herrschaft(u8, String, crate::herrschaft::Kunde),
    /// Two of the others, by name: the first one marches on the second; and whether he has beaten him.
    Herrenzug(String, String),
    Herrenkrieg(String, String, bool),
    /// A free hamlet asks for help, for tomorrow this lord comes; it has been robbed of so many thalers; we have saved it, and now it is
    /// ours or not yet.
    Weilerruf(String, String),
    Weilerraub(String, i32),
    Weiler(String, bool),
    /// One of them has bought this piece of free land.
    Herrenland(String, String),
    /// Who has died in which house, and who follows. Or nobody does, and it falls to us, for we have married into it.
    NeuerHerr(String, String, String),
    Erbschaft(String, String),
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
    /// They come for the dead alone: this winter the monastery has nothing left to give.
    BruederLeer,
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
    /// The purse from the doors, or the till from the market, has come to the castle.
    Abgabe(i32),
    /// Robbers have taken it off whoever carried it.
    Beutelraub(String, i32),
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
    /// The first tower of the castle stands, of wood.
    Turm,
    /// The ring is closed, for the first time in this stage.
    Ring(u8),
    /// A gate or a piece of palisade gives way.
    Bruch(Art),
    /// The gate of another lord is broken.
    Hofoffen,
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
    /// Something to decide, and whose it is; how it was decided, or None if they saw to it themselves.
    Frage(crate::gelegenheit::Fall, String),
    Beschluss(crate::gelegenheit::Fall, String, Option<u8>),
    /// An old verdict comes up again: which, where, with whom, and whether they are glad of it.
    Nachspiel(crate::gelegenheit::Fall, crate::nachspiel::Wo, String, bool),
    /// The grudge is forgotten, and why.
    Vergessen(crate::gelegenheit::Fall, String, crate::nachspiel::Ausweg),
    Vergehen(crate::vergehen::Kunde, String),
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
    /// Something the winter asks stands open.
    Winterlage(crate::winterlage::Lage),
    /// How one of the troubles of the winter ended: with this way out of it, or left alone.
    Winter(crate::winterlage::Lage, Option<u8>),
    /// The roof has given way under the snow.
    Dachbruch,
    /// Tonight it freezes hard, or snows heavily.
    Nachtwetter(bool),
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
    /// How far it is dug, and how far it is filled again.
    #[serde(default)]
    pub tiefe: f32,
    #[serde(default)]
    pub zu: f32,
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
    /// Steps made so far. Legs and hands go by them, the calendar goes by `zeit`, which hurries at night: see `uhrgang`.
    #[serde(default)]
    pub takt: u64,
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
    /// Robbers lie apart, under a stone without a name.
    #[serde(default)]
    pub fremde_graeber: Vec<Grab>,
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
    #[serde(default)]
    pub erlasse: crate::erlass::Erlasse,
    #[serde(default)]
    pub steuer: crate::steuer::Steuer,
    #[serde(default)]
    pub handel: crate::anlass::Handel,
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
    /// Whether the last completed brew included hops.
    #[serde(default)]
    pub gehopft: bool,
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
    /// How many times faster than life the days go by just now, chosen by the player. Only the patience between two questions asks for it.
    #[serde(skip)]
    pub eile: f32,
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
    /// Nobody around ever sends a letter of feud. Chosen at the founding.
    #[serde(default)]
    pub friedlich: bool,
    /// Knows the trade: everything the rank allows may be built, asked for or not.
    #[serde(default)]
    pub kenner: bool,
    /// Always this moment of this day, see `uhr`. Belongs to the picture behind the title and to no village somebody plays.
    #[serde(skip)]
    pub steht: Option<f64>,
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
    /// How it began, if it began with a camp.
    #[serde(default)]
    pub gruendung: Option<crate::gruendung::Gruendung>,
    /// What has already come by itself or by hand, see `folgt`: nobody puts it up a second time.
    #[serde(default)]
    pub gefolgt: Vec<crate::Art>,
    /// Wendelin has pointed out the missing quarry, even after reloading.
    #[serde(default)]
    pub(crate) fels_gemeldet: bool,
    /// The winter would be too long for the wood that is here: until spring none of it is sold.
    #[serde(default)]
    pub holz_bleibt: bool,
    /// What waits for a word of the lord, what was decided, and what people say of him.
    #[serde(default)]
    pub regie: crate::regisseur::Regie,
    /// What our own people get up to, see vergehen.rs.
    #[serde(default)]
    pub vergehen: crate::vergehen::Buch,
    /// What the lord has decided, for leafing back.
    #[serde(default)]
    pub dorfchronik: Vec<crate::chronik::Eintrag>,
    /// The lord has a house in his hands: nobody comes with a question. The picture sets it.
    #[serde(skip)]
    pub baut: bool,
    #[serde(default)]
    pub herren: crate::herren::Herren,
    /// The other lordships and every Rotte, ours too. Empty in saves from before there were any.
    #[serde(default)]
    pub herrschaften: crate::herrschaft::Herrschaften,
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
    /// Only older saves kept the village chapel apart from the buildings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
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
    #[serde(default, with = "crate::knapp::karte")]
    pub(crate) karte: Karte,
    #[serde(skip, default)]
    pub(crate) verkehr: crate::platz::Verkehr,
    /// The ways want to be worked out anew at the next step, also when the save falls in between.
    #[serde(default)]
    pub(crate) gelaende_neu: bool,
    /// The map as robbers see it, as long as no wall changes.
    #[serde(skip)]
    pub(crate) raub: std::sync::OnceLock<(u64, std::sync::Arc<Karte>)>,
    #[serde(skip)]
    pub(crate) sitzholz: std::sync::OnceLock<Vec<crate::sitz::Bank>>,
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub weinfeste: Vec<u32>,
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
    /// Since when somebody is on the way to the monastery.
    #[serde(default)]
    pub bote: Option<f64>,
    /// The day on which the brothers last brought bread and wood, counted from one.
    #[serde(default)]
    pub gaben: u32,
}
/// Hours of sunrise and sunset at this point of the year, from nought to one. Supper falls into the last light.
pub fn sonne_am(gang: f32) -> (f32, f32) {
    let s = ((gang - 0.125) * std::f32::consts::TAU).sin();
    (5.4 - s, 19.8 + s)
}
/// Seconds in front of the screen from sunset to sunrise, in every season. The rest of the eighteen minutes is daylight.
pub const NACHT: f64 = 120.;
/// How many seconds the calendar goes on in one second of steps: faster than the legs by night, slower by day.
pub fn gang_um(zeit: f64) -> f64 {
    let (auf, ab) = sonne_am(jahresgang_um(zeit));
    let h = stunde_um(zeit);
    let dunkel = (24. - ab + auf) as f64 / 24.;
    let tag = TAG as f64;
    if h < auf || h > ab { dunkel * tag / NACHT } else { (1. - dunkel) * tag / (tag - NACHT) }
}
/// The same moment counted in seconds of steps. Whole days are equally long either way.
fn echt_um(zeit: f64) -> f64 {
    let (auf, ab) = sonne_am(jahresgang_um(zeit));
    let (auf, ab, h) = (auf as f64, ab as f64, (zeit / TAG as f64).fract() * 24.);
    let (nachts, tags) = (NACHT / (24. - ab + auf), (TAG as f64 - NACHT) / (ab - auf));
    (zeit / TAG as f64).floor() * TAG as f64 + h.min(auf) * nachts + (h.min(ab) - auf).max(0.) * tags + (h - ab).max(0.) * nachts
}
/// The time by the calendar so many seconds of steps after this one, or before it.
pub fn verschoben(zeit: f64, sekunden: f64) -> f64 {
    let n = sekunden.abs().ceil().max(1.);
    (0..n as u32).fold(zeit, |z, _| z + sekunden / n * gang_um(z))
}
/// The hour of the day at this time.
pub fn stunde_um(zeit: f64) -> f32 {
    ((zeit / TAG as f64).fract() * 24.) as f32
}
/// The point of the year at this time, from nought to one.
pub fn jahresgang_um(zeit: f64) -> f32 {
    kalender::gang(zeit)
}
impl Welt {
    // Time
    /// The clock of sun, weather and calendar. Behind the title it stands, while everybody goes on with what they do.
    pub fn uhr(&self) -> f64 {
        self.steht.unwrap_or(self.zeit)
    }
    /// How fast the calendar goes just now. A night in which something happens takes as long as that needs: robbers have to walk
    /// here, and a feast is danced to its end.
    pub fn uhrgang(&self) -> f64 {
        let g = gang_um(self.zeit);
        if g > 1. && self.wach() { 1. } else { g }
    }
    /// Seconds of steps since then. Whatever measures patience asks here: the player's does not hurry with the moon.
    pub fn her(&self, seit: f64) -> f64 {
        echt_um(self.zeit) - echt_um(seit)
    }
    /// The time by the calendar in so many seconds of steps.
    pub(crate) fn spaeter(&self, sekunden: f64) -> f64 {
        verschoben(self.zeit, sekunden)
    }
    /// Something goes on in the dark that nobody should miss.
    pub fn wach(&self) -> bool {
        // They dance, and afterwards carry everything home: until one in the night, what lies about then waits for the morning.
        self.fest > 0.
            || !(1. ..12.).contains(&self.stunde()) && self.feier.as_ref().is_some_and(|f| f.raeumt)
            || self.alarm()
            || self.raub_vor_ort()
            || self.banden.iter().any(|b| b.lager.is_none() && b.herr.is_none() && !b.haust() && (!b.rast || b.gemeldet))
            || self.vorfall.as_ref().is_some_and(|v| v.was.nachts())
    }
    pub fn tag(&self) -> u32 {
        (self.uhr() / TAG as f64) as u32
    }
    pub fn stunde(&self) -> f32 {
        stunde_um(self.uhr())
    }
    /// 0 spring, 1 summer, 2 autumn, 3 winter.
    pub fn jahreszeit(&self) -> u32 {
        kalender::jahreszeit(self.tag())
    }
    /// Years since the founding. A new one begins with spring.
    pub fn jahr(&self) -> u32 {
        kalender::jahr(self.tag())
    }
    pub fn datum(&self) -> kalender::Datum {
        kalender::Datum::von(self.tag())
    }
    /// Day of the year, 0 on the first of spring.
    pub fn im_jahr(&self) -> u32 {
        kalender::im_jahr(self.tag())
    }
    /// 0..1 through the year, the first of March is 0.
    pub fn jahresgang(&self) -> f32 {
        jahresgang_um(self.uhr())
    }
    /// Hours of sunrise and sunset.
    pub fn sonne(&self) -> (f32, f32) {
        sonne_am(self.jahresgang())
    }
    pub fn nacht(&self) -> bool {
        let (auf, ab) = self.sonne();
        let h = self.stunde();
        h < auf || h > ab
    }
    /// From when to when they work. The evening light is their own, and in winter they stop an hour earlier.
    pub fn werkstunden(&self) -> (f32, f32) {
        let (auf, ab) = self.sonne();
        (auf.max(5.6) + 0.35, (ab - 1.4).min(18.4))
    }
    pub fn arbeitszeit(&self) -> bool {
        let (ab, bis) = self.werkstunden();
        let h = self.stunde();
        h > ab && h < bis
    }
    /// One of them is here, or on the way since daybreak. A market there is every day.
    pub fn fremder_markt(&self) -> bool {
        !self.haendler.is_empty() || !self.anreise.is_empty()
    }
    /// A stranger's wagon comes on that day.
    pub fn haendlertag(&self, tag: u32) -> bool {
        !self.gaeste(tag).is_empty()
    }
    pub fn dorf(&self) -> impl Iterator<Item = &Mensch> {
        self.leute.iter().filter(|m| m.rolle == Rolle::Dorf)
    }
    /// Who lives here. Whoever still waits for a grave is mourned, not counted.
    pub fn einwohner(&self) -> usize {
        self.dorf().filter(|m| m.tot.is_none()).count() + usize::from(self.regie.reise.is_some())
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
            let alt = self.meldungen.iter().take(30).position(|m| matches!(m.was, Was::Vorfall(..) | Was::Ausgang(..) | Was::Szene(..) | Was::Frage(..) | Was::Beschluss(..)));
            self.meldungen.remove(alt.unwrap_or(0));
        }
    }
    pub fn wer(&self, id: u32) -> Option<&Mensch> {
        self.leute.iter().find(|m| m.id == id)
    }
    pub fn haushalt(&self, id: u32) -> Option<&Haushalt> {
        self.haushalte.iter().find(|h| h.id == id)
    }
    /// The house a household sleeps in: where it has moved for the winter, its own, or the castle.
    pub fn heim(&self, haushalt: u32) -> u32 {
        self.haushalt(haushalt).and_then(|h| h.unter.or(h.haus)).unwrap_or(self.bauten[0].id)
    }
    /// So many families keep their supper on this shelf.
    pub(crate) fn wohnen_hier(&self, haus: u32) -> u16 {
        self.haushalte.iter().filter(|h| self.heim(h.id) == haus).count().max(1) as u16
    }
    /// Can one stand here?
    pub fn karte_frei(&self, p: Ort) -> bool {
        self.karte.frei(p)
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
        if let Some(k) = self.karren() {
            self.merke_entschieden(crate::stunde::Tat::Gestohlen, k.ort);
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
        let bahre = self.fall(&m);
        self.hinterlaesst(&m, &bahre);
        self.rotte_verliert(&m);
        self.fremder_tot(&m);
        if m.waffe {
            // A spear in the grass belongs to whoever picks it up.
            self.buch.rein[Ware::Waffen as usize] += (m.rolle != Rolle::Dorf) as i64;
            self.lege_dazu(m.ort, Ware::Waffen, 1);
            self.leute[i].waffe = false;
        }
        self.nachfolge(&m);
        let im_haus = m.drin.and_then(|h| self.bau(h)).filter(|b| b.fertig() && !b.abriss).map(|b| b.id);
        let ort = bahre.grab;
        let plan = m.plan.clone();
        self.merke(&plan, -1);
        if let Some((w, n)) = m.traegt {
            self.lege_dazu(m.ort, w, n);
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
        self.grab_bestellen(&m, ort);
        if m.rolle == Rolle::Dorf {
            self.geschichte.tote += 1;
            if woran == Tod::Kampf {
                self.geschichte.gefallene.push(m.name.clone());
            }
            self.melde(Was::Tot(m.name.clone(), woran), m.ort);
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
