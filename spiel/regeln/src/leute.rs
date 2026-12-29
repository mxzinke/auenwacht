//! People: what they do all day, and every hand that moves a load.
mod arbeit;
mod bahre;
mod beiladung;
mod feierabend;
mod gang;
mod gegenueber;
mod plan;
mod schritt;
#[cfg(test)]
mod tests;
mod wirkung;
use crate::welt::Stelle;
use crate::{Ort, Ware, Ware::*};
pub use bahre::Bahre;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub enum Wer {
    #[default]
    Mann,
    Frau,
    Kind,
}
/// So many different heads there are.
pub fn koepfe(w: Wer) -> u8 {
    if w == Wer::Kind { 6 } else { 8 }
}
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub enum Rolle {
    #[default]
    Dorf,
    Haendler(u32),
    Raeuber(u32),
    /// Somebody from elsewhere with a wish of their own.
    Fremder,
    /// Lives with another lordship, see herrschaft.rs.
    Nachbar(u8),
}
/// What the body does; the picture has a movement for each.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub enum Haltung {
    #[default]
    Stehen,
    Gehen,
    Rennen,
    Reden,
    Faellen,
    Hacken,
    Saegen,
    Haemmern,
    Graben,
    Angeln,
    Fang,
    Scheren,
    Heben,
    Ablegen,
    Jaeten,
    Kneten,
    Schmieden,
    Sitzen,
    Essen,
    Liegen,
    Frieren,
    Spielen,
    Winken,
    Tanzen,
    Schlag,
    Abwehr,
    Getroffen,
    Tot,
    Schoepfen,
    Trinken,
    Saeen,
    Sicheln,
    Fegen,
    Trauern,
    Jubeln,
    Klopfen,
    Rufen,
    Kaufen,
    Schuss,
    Hinsetzen,
    Aufstehen,
    Strecken,
    Verkaufen,
    Anstossen,
    Musizieren,
    Jonglieren,
    /// Up a ladder, at work on the roof, down again.
    Steigen,
    Decken,
    Absteigen,
    /// Startled, both hands up.
    Erwischt,
    /// What makes a chat a chat.
    Lachen,
    Zeigen,
    /// Small stories.
    Verbeugen,
    Suchen,
    Weinen,
    Schlafwandeln,
    Umarmen,
    Nickerchen,
    Aufschrecken,
    Staunen,
    /// A bucket of water, well aimed.
    Giessen,
    /// On the knees, setting stones with a hammer.
    Pflastern,
    /// Four at a trunk, against a gate.
    Ramme,
    /// Tag, you're it.
    Abschlagen,
    /// On the ice: slides, lies there, gets up again; opens a hole.
    Schlittern,
    Hinfallen,
    Aufrappeln,
    Eishacken,
    /// At the baker's oven, with the long peel.
    Einschiessen,
    Ausbacken,
    /// From the chest, and what the others think of it.
    Singen,
    OhrenZu,
    /// The baker takes the loaves off the table with the peel, and lets the baked ones slide into the baskets.
    Aufnehmen,
    Abschieben,
    /// The iron in the coals with a hand on the bellows, and hissing in the trough.
    Gluehen,
    Abschrecken,
    /// The brewer beats out a sheaf over the tun. Casks and sacks are filled, at the brewer's and at the mill.
    Einmaischen,
    Abfuellen,
    /// With the pick: stone and ore.
    Brechen,
    /// A young tree is set into its hole and trodden in with the hands.
    Setzen,
    /// On the farm, with the flail and with the fork.
    Dreschen,
    Gabeln,
    /// Before the house of the craftsmen, the last two sitting on the bench.
    Weben,
    Naehen,
    Schustern,
    /// The yoke on or off, grease on an axle.
    Schirren,
    Schmieren,
    /// At the wheel of the crane in the quarry.
    Haspeln,
    /// At the crank of a well.
    Kurbeln,
    /// On the rope of the bell.
    Laeuten,
    /// A sheaf, at the end of a swath.
    Binden,
}
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub enum Fuhre {
    #[default]
    Hand,
    Karre,
    Ochse,
}
/// Whoever comes to bed after the hour of waking gets up again, instead of sleeping through to the next morning.
pub(crate) fn ausgeschlafen(jetzt: f32, bis: f32) -> bool {
    (jetzt - bis).rem_euclid(24.) < 10.
}
/// As far as this one walks for a bench instead of sitting down in the grass.
const BANKNAH: f32 = 12.;
impl Mensch {
    /// Between two throws, up and down the field: slowly, the cloth at the hip.
    pub fn saet(&self) -> bool {
        let halt = |t: &&Tun| matches!(t, Tun::Geh(_) | Tun::Tu(Haltung::Stehen | Haltung::Reden | Haltung::Suchen, _, Wirkung::Nichts));
        matches!(self.plan.front(), Some(Tun::Geh(_))) && matches!(self.plan.iter().find(|t| !halt(t)), Some(Tun::Tu(Haltung::Saeen, _, Wirkung::Feld(_))))
    }
    /// On a bench: whoever sits there gets up from it afterwards.
    pub fn auf_bank(&self) -> bool {
        matches!(self.haltung, Haltung::Sitzen | Haltung::Hinsetzen | Haltung::Aufstehen) || self.plan.iter().take(2).any(|t| matches!(t, Tun::Tu(Haltung::Aufstehen, ..)))
    }
    /// A trader in bed leaves ox and wagon behind his stall.
    pub fn wagen_steht(&self) -> bool {
        matches!(self.rolle, Rolle::Haendler(_)) && (self.drin.is_some() || self.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Rein(_) | Wirkung::Karre(_)))))
    }
}
/// What an angler does with the basket behind him.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Korb {
    /// Takes an empty one from the stack.
    Holen,
    /// Puts it down.
    Leer,
    /// Puts his catch into it.
    Fisch,
}
/// What comes of a piece of work when it is done.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Wirkung {
    /// Puts the thalers for a kept word on the lord's table.
    Lohn(u32),
    /// Takes his pay, if there is any; mortar for the castle.
    Sold,
    Unterhalt,
    /// The pay table is nailed together; the chest comes on it or off again.
    Zahltisch,
    Zahltruhe(bool),
    /// Asks for the tax at this door, takes the till from the market, brings the purse to the castle.
    Steuer(u32),
    Marktkasse,
    Steuerbeutel,
    /// So far is the cradle; 0 takes it up and carries it in.
    Wiege(f32),
    /// A step in a feud.
    Fehde(crate::fehde::Akt),
    /// Done with what one was sent for in the snow.
    Winter(u32),
    /// A pennant stands at the border: which land, which of its three.
    Marke(u8, u8),
    Bahre(u32),
    Ducken(Haltung, f32),
    Nichts,
    Kapellenbesuch(u32),
    /// A guest eats what the innkeeper has fetched, and pays in the morning.
    Abendbrot,
    /// The travelling master: puts his cart down and so on, see `meister_wirkt`; at work on a roof.
    Meister(u8),
    /// An armful from the neighbours' wagon.
    Abladen,
    /// The bull and the rope, see `vieh_wirkt`.
    Vieh(u8),
    Schmuck(u32),
    Zeche,
    /// What the place on the square costs this dealer.
    Standgeld(u32),
    Mittag,
    Abend,
    Pause,
    Nimm(Stelle, Ware, u16),
    Gib(Stelle, Ware, u16),
    /// A tree falls.
    Baum(u32),
    /// The lying one loses its boughs and becomes logs: up to which place along it.
    Entasten(u32, u8),
    Rezept(u32),
    /// A step on the way to it.
    Werkt(u32),
    Spalten(u32),
    Fang(u32),
    Korb(u32, Korb),
    Brocken(u32),
    Setzling(Ort),
    Feld(u32),
    Reben(u32, u8),
    Trauben(u32),
    Keltern(u32),
    /// One more thing of this yard stands, or is cleared away.
    Hof(u32, bool),
    Bauen(u32),
    /// Lays the roof up there.
    Decken(u32),
    /// Lets go of what is in the hands.
    Fallen,
    Abtragen(u32),
    Schuerfen(u32),
    Rein(u32),
    Karre(Fuhre),
    /// Backwards to this place with the cart in both hands.
    Zurueck(Ort),
    Fort,
    Zapfen(u32),
    Pfeil(u32),
    /// Hands the load to this dealer.
    Verkauf(u32, Ware, u16),
    /// Takes the buckets, or puts them down.
    Eimer(bool),
    /// Cheers with this neighbour, if they are free.
    Prost(u32),
    /// A word to this one, who turns round and answers for so many seconds.
    Anrede(u32, f32),
    /// Has come to watch this one at work, as long as there is something to see.
    Zusehen(u32),
    /// Takes this child by the hand until the errand is done.
    AnHand(u32),
    /// The other child is caught.
    Gefangen(u32),
    /// Does what this story needed.
    Tat(u32),
    /// Gives so many loads to this story.
    Uebergabe(u32, u16),
    /// Puts up a piece of this feast.
    Stellen(u32, u8),
    /// Takes a load of it away again when the feast is over.
    Abbauen(u32, u8),
    /// Takes this for the feast out of a house, or puts it back there.
    Festlast(crate::festbau::Festlast),
    /// A felled fir, whole, onto the shoulder.
    Festtanne(u32),
    Festweg,
    /// Works on this piece of the feast, raises its tree from this place, puts up a ladder there or takes it along.
    Festbau(u32, u8),
    Festheben(u32, u8, u8),
    Festleiter(u32, u8, u8, bool),
    /// Holds the torch to the great fire of this feast.
    Zuenden(u32),
    /// Dances round the maypole with this ribbon.
    Reigen(u32, u8, u8),
    Umarme(u32),
    /// Goes up to this one with open arms.
    Arme(u32),
    /// Now it shows how this story went.
    Aus(u32),
    /// Water comes down on this one.
    Nass(u32),
    /// Everybody near by does that now.
    Alle(Haltung, f32),
    Heile(u32),
    /// The trunk swings against this gate.
    Ramme(u32),
    /// An axe goes at this palisade.
    Hauen(u32),
    /// Leans the ladder against this piece of wall.
    Leiter(u32),
    /// Too much wall for too few robbers.
    Abzug,
    Flicken(u32),
    /// A blade from the side, into this one.
    Stoss(u32),
    /// Out of breath and bleeding a little: behind the others, then back again.
    Verschnaufen,
    /// The load goes behind a bush, there is more where that came from.
    Beiseite,
    /// A hand in the chest of the lord.
    Truhe,
    /// Shoulders as much of the hoard as goes on a back.
    Schultern,
    /// The torch is at this roof; a bucket for it; boards laid down at the wall, and nailed on.
    Brand(u32),
    Loeschen(u32),
    Ausbessern(u32, bool),
    /// This one hits back.
    Beule(u32),
    /// Walks in the wheel of the crane.
    Treten(u32),
    /// A coin for this church.
    Opfer(u32),
    /// Picks up this purse.
    Beutel(u32),
    /// An afternoon at the straw man.
    Uebung,
    /// Looks out from this watchtower or outpost, see ausguck.rs. For the rules he stands at its foot.
    Ausguck(u32),
    /// At the rope of this bell tower, see gelaeut.rs.
    Gelaeut(u32),
    /// Digs the grave of this one, and shovels it shut.
    Grab(u32),
    Zuschuetten(u32),
    /// The spear on the shoulder becomes his own, until he is sent home.
    Ruesten,
    /// Takes his share of what this raid is after.
    Beute(u32),
    /// Takes this ram apart, or this ladder.
    Zerlegen(u32, bool),
    /// What is left of a camp.
    Aufraeumen(u32),
    /// This hole at this stage is open for today.
    Eisloch(u32, u8),
    /// This becomes of that thing in the story.
    Requisit(u32, u8, crate::requisit::Akt),
    /// A grip on this farm, or on this field of it.
    Hofwerk(u32, crate::tenne::Griff),
    /// At the loom and on the bench before this house.
    Stube(u32, crate::stube::Kunst),
    /// Up on the line of this house, or down again.
    Waesche(u32, bool),
    Gespann(u32, crate::gespann::Schirr),
}
impl Wirkung {
    /// For what only shows once the time is up: the workplace that is in use meanwhile.
    pub(crate) fn dauert(&self, arbeit: Option<u32>) -> Option<Option<u32>> {
        use Wirkung::*;
        match *self {
            Bahre(_)
            | Grab(_)
            | Zuschuetten(_)
            | Ducken(..)
            | Bauen(_)
            | Treten(_)
            | Decken(_)
            | Abtragen(_)
            | Ramme(_)
            | Leiter(_)
            | Hauen(_)
            | Flicken(_)
            | Pfeil(_)
            | Entasten(..)
            | Festbau(..)
            | Festheben(..)
            | Gelaeut(_)
            | Reigen(..)
            | Gespann(_, crate::gespann::Schirr::Zurueck)
            | Zurueck(_)
            | Stube(..)
            | Schmuck(_) => None,
            Rezept(id) | Werkt(id) | Spalten(id) | Fang(id) | Brocken(id) | Feld(id) | Reben(id, _) | Trauben(id) | Keltern(id) | Zapfen(id) => Some(Some(id)),
            Baum(_) | Setzling(_) => Some(arbeit),
            _ => Some(None),
        }
    }
}
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Tun {
    Geh(Ort),
    Renn(Ort),
    Schau(Ort),
    Tu(Haltung, f32, Wirkung),
    /// Sleeps or waits inside until this hour.
    Bis(Haltung, f32),
    /// Up a ladder to this spot, or down to it.
    Steig(Ort, bool),
    /// Straight on over the boards of a wall.
    Gang(Ort),
    /// Straight over the ice, walking, running or sliding.
    Eis(Ort, Haltung),
}
/// So many days of food one family takes home from the market.
const KORB: u16 = 6;
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Tagwerk {
    pub(crate) tag: u32,
    auf: bool,
    pub arbeit: bool,
    pub(crate) mittag: bool,
    pause: bool,
    pub(crate) abend: bool,
    /// How often at the market today; whoever has bought something is done.
    #[serde(default)]
    markt: u8,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Mensch {
    #[serde(default)]
    pub tagwerk: Tagwerk,
    #[serde(default)]
    pub kapellentag: u32,
    #[serde(default)]
    pub bahre: Option<Box<Bahre>>,
    pub id: u32,
    pub name: String,
    pub wer: Wer,
    /// Which face, hair and clothes.
    pub gesicht: u8,
    pub haushalt: u32,
    pub rolle: Rolle,
    pub arbeit: Option<u32>,
    /// The player chose this post; nobody moves them away again.
    pub fest: bool,
    pub ort: Ort,
    pub blick: f32,
    pub haltung: Haltung,
    /// Seconds in this posture.
    pub seit: f32,
    /// Metres a second right now.
    pub tempo: f32,
    #[serde(default)]
    pub weicht: f32,
    /// Which way round the bush or the corner, 0 as long as none is chosen.
    #[serde(default)]
    pub seite: f32,
    /// Where one comes out of closed ground. Once chosen it stays.
    #[serde(default)]
    pub ausgang: Option<Ort>,
    /// Where the way was last looked for, and how often running from there: see `irrt`.
    #[serde(default)]
    pub gesucht: Option<(Ort, u8)>,
    /// Where this stretch began, the destination and how many steps without getting away.
    #[serde(default)]
    pub umweg: Option<(Ort, Ort, u16)>,
    /// For so many steps held up by a bench or a barrel table.
    #[serde(default)]
    pub am_holz: u8,
    #[serde(default)]
    pub stau: u16,
    #[serde(default)]
    pub rest: f32,
    pub drin: Option<u32>,
    pub traegt: Option<(Ware, u16)>,
    /// What tree the trunk on the shoulder comes from, see Ding.
    #[serde(default)]
    pub holz: u8,
    /// Something for a feast, no good of the village.
    #[serde(default)]
    pub festlast: Option<crate::festbau::Festlast>,
    pub fuhre: Fuhre,
    pub plan: VecDeque<Tun>,
    pub pfad: Vec<Ort>,
    pub krank: bool,
    /// Life in a fight, 1 whole.
    pub leben: f32,
    pub gegner: Option<u32>,
    pub schlag: f32,
    /// This blow gets through.
    #[serde(default)]
    pub sitzt: bool,
    #[serde(default)]
    pub stich: bool,
    /// Carries water home.
    #[serde(default)]
    pub eimer: bool,
    /// Only one bucket, and not meant for drinking.
    #[serde(default)]
    pub guss: bool,
    /// Who walks at the hand of whom: the child knows the grown-up and the other way round.
    #[serde(default)]
    pub hand: Option<u32>,
    /// The hands have met.
    #[serde(default)]
    pub gefasst: bool,
    /// Everything they own on the back: newcomers until they are through their door, and those who leave for good.
    #[serde(default)]
    pub buendel: bool,
    /// Where the ox and the wagon of whoever leads a team are.
    #[serde(default)]
    pub zug: Option<[Ort; 2]>,
    /// The ox walks on the rope without its wagon.
    #[serde(default)]
    pub lose: bool,
    /// Walks in their sleep.
    #[serde(default)]
    pub schlaf: bool,
    /// Where the guard was sent.
    pub posten: Option<Ort>,
    /// Whom the guard was sent after.
    #[serde(default)]
    pub ziel: Option<u32>,
    /// Hours in bed until a wound has closed.
    #[serde(default)]
    pub wund: u8,
    /// Seconds in which nobody gets hold of them, because they have just torn themselves away.
    #[serde(default)]
    pub loest: f32,
    /// On the way to where the lord has sent them: first there, then fight.
    #[serde(default)]
    pub marsch: bool,
    /// Afternoons at the straw man, and the day of the last one, counted from one.
    #[serde(default)]
    pub geuebt: u8,
    #[serde(default)]
    pub uebung: u32,
    /// Raids they have come through sword in hand.
    #[serde(default)]
    pub siege: u8,
    #[serde(default)]
    pub gekaempft: bool,
    /// The last pay day he was at, counted from one, and how often the purse was empty since.
    #[serde(default)]
    pub sold: u32,
    #[serde(default)]
    pub offen: u8,
    /// Came into the village, found their feet and was grown up on these days, counted from one; 0 unknown or not here.
    #[serde(default)]
    pub da: u32,
    #[serde(default)]
    pub laeuft: u32,
    #[serde(default)]
    pub gross: u32,
    /// Takes up a pitchfork when the horn blows this night: 0 for no.
    #[serde(default)]
    pub miliz: u32,
    /// The Rotte they belong to, and whether they carry a weapon of their own there.
    #[serde(default)]
    pub rotte: Option<u32>,
    #[serde(default)]
    pub waffe: bool,
    /// Leads a beast on a rope.
    #[serde(default)]
    pub treibt: bool,
    /// Has a long way before him and steps out, one of many.
    #[serde(default)]
    pub marschiert: bool,
    /// Belongs to another lord and is on an errand of his.
    #[serde(default)]
    pub auswaerts: bool,
    /// Sent by a lord who stands by us, with this march.
    #[serde(default)]
    pub hilft: Option<u32>,
    /// Carries this message, see `herrschaft::boten`.
    #[serde(default)]
    pub bote: Option<u32>,
    /// 0 on the ground, 1 on top of the wall, in between on a ladder.
    #[serde(default)]
    pub hoch: f32,
    /// Seconds since death.
    pub tot: Option<f32>,
    /// On the last stretch from the meeting place to cover. Survives a blocked path and a reload.
    #[serde(default)]
    pub abgang: bool,
    pub fort: bool,
}
pub(crate) type Plan = VecDeque<Tun>;
/// Seconds a whole gate stands four men and a trunk: of wood, of oak between stone.
/// Wood gives time to wake up and send the guards, stone holds nearly until the cock crows.
pub const TORHAELT: [f32; 2] = [150., 250.];
/// Seconds one axe needs for a piece of palisade.
const ZAUNHAELT: f32 = 320.;
/// Seconds for a trunk under the axe at the block, and the firewood it gives.
pub const SPALTEN: (f32, u16) = (42., 4);
/// Seconds for a tree, for a block in the quarry, for a basket in the mine.
pub const FAELLEN: f32 = 26.;
pub const BRECHEN: f32 = 78.;
pub const SCHUERFEN: f32 = 120.;
/// Seconds for a full basket of fish, and how many more it can take.
pub const ANGELN: [f32; 2] = [58., 14.];
/// So much longer one waits for a bite at the hole in the ice.
pub const WINTERGEDULD: f32 = 1.72;
/// How often the hook stays empty in cold open water.
pub const LEERER_HAKEN: f32 = 0.45;
/// Work takes so many times as long with a blunt tool, hungry or cold, and with the well house before the door.
pub const STUMPF: f32 = 1.6;
pub const ELEND: f32 = 1.5;
pub const AM_BRUNNEN: f32 = 0.8;
/// How many loads go on one cart, by hand or behind the ox.
pub fn fuhrlast(w: Ware, ochse: bool) -> u16 {
    if ochse { if matches!(w, Stamm | Stein | Korn) { 8 } else { 6 } } else { w.last() * 4 }
}
/// Construction loads, stacked in layers on the cart bed.
pub fn baufuhrlast(w: Ware, ochse: bool) -> u16 {
    match (w, ochse) {
        (Stein | Bretter, true) => 16,
        (Stein, false) => 8,
        (Stamm, true) | (Bretter, false) => 10,
        (Stamm, false) => 6,
        _ => fuhrlast(w, ochse),
    }
}
/// Hands that stay free to carry and to build, for so many families.
pub fn bleibt_frei(familien: usize) -> usize {
    1 + familien / 6
}
/// Where the child walks that is held by the left hand.
fn an_seite(a: &Mensch) -> Ort {
    let (s, c) = a.blick.sin_cos();
    [a.ort[0] + 0.585 * c, a.ort[1] - 0.585 * s]
}
/// What goes up on the shoulder takes longer than what the arms lift, and stone does too.
pub(crate) fn zeit_fuer(w: Ware) -> f32 {
    if matches!(w, Stamm | Stein | Bier | Wein | Korn | Mehl) { 1.8 } else { 1.2 }
}
/// Where the hands take a thing from the ground and put it down: to the right of the feet, and ahead of them.
fn griffweite(w: Ware) -> [f32; 2] {
    match w {
        Stamm | Bretter => [0.4, 0.],
        Korn | Mehl | Bier => [0.4, 0.27],
        _ => [0., 0.5],
    }
}
impl Mensch {
    pub(crate) fn frei(&self) -> bool {
        self.tauglich() && self.arbeit.is_none() && !self.fest && !self.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Bahre(_))))
    }
    /// A way was looked for from here. Again and again from the same spot means that each one found leads straight back to it.
    pub(crate) fn irrt(&mut self) -> bool {
        let (von, n) = match self.gesucht {
            Some((von, n)) if crate::abstand(von, self.ort) < 1.2 => (von, n.saturating_add(1)),
            _ => (self.ort, 1),
        };
        self.gesucht = Some((von, n));
        n > 5
    }
    /// The same without counting on.
    pub(crate) fn irrt_schon(&self) -> bool {
        self.gesucht.is_some_and(|(von, n)| n > 5 && crate::abstand(von, self.ort) < 1.2)
    }
    /// Changing corners, looking for another way and waiting for another wagon all reset
    /// the short count. None of them means the wagon has got away from this spot.
    pub(crate) fn fortschritt(&mut self) {
        let Some(Tun::Geh(z) | Tun::Renn(z)) = self.plan.front() else { return };
        let (von, ziel, n) = self.umweg.get_or_insert((self.ort, *z, 0));
        if *ziel != *z || crate::abstand(*von, self.ort) > 3. {
            (*von, *ziel, *n) = (self.ort, *z, 0);
        }
        *n = n.saturating_add(1);
    }
    /// A full minute circling one spot.
    pub(crate) fn kreist(&self) -> bool {
        self.umweg.is_some_and(|(_, _, n)| n >= 600)
    }
    pub(crate) fn steckt(&self) -> bool {
        // On the last stretch, give the wheels time to turn before choosing the same way again.
        self.fuhre == Fuhre::Hand && self.pfad.len() == 1 && self.stau > 110 || self.kreist()
    }
    pub fn tauglich(&self) -> bool {
        self.wer != Wer::Kind && self.tot.is_none() && !self.krank && self.wund == 0 && !self.fort
    }
}
pub(crate) fn drehen(blick: &mut f32, ziel: f32, weit: f32) -> bool {
    use std::f32::consts::{PI, TAU};
    let d = crate::rest(ziel - *blick + PI, TAU) - PI;
    if d.abs() <= weit {
        *blick = ziel;
        return true;
    }
    *blick += weit * d.signum();
    false
}
