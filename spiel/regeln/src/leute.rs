//! People: what they do all day, and every hand that moves a load.
use crate::bauen::{Art::*, Bau, Betrieb, HOFMAUER, Lage, Weise};
use crate::eis::ANGLER;
use crate::welt::Stelle;
use crate::{Ort, Ware, Ware::*, Welt, abstand};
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
    /// So far is the cradle; 0 takes it up and carries it in.
    Wiege(f32),
    /// A step in a feud.
    Fehde(crate::fehde::Akt),
    /// A pennant stands at the border: which land, which of its three.
    Marke(u8, u8),
    Bahre(u32),
    Ducken(Haltung, f32),
    Nichts,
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
            | Ducken(..)
            | Bauen(_)
            | Treten(_)
            | Decken(_)
            | Abtragen(_)
            | Ramme(_)
            | Hauen(_)
            | Flicken(_)
            | Pfeil(_)
            | Entasten(..)
            | Festbau(..)
            | Festheben(..)
            | Gespann(_, crate::gespann::Schirr::Zurueck)
            | Schmuck(_) => None,
            Rezept(id) | Werkt(id) | Spalten(id) | Fang(id) | Brocken(id) | Feld(id) | Zapfen(id) => Some(Some(id)),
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
    mittag: bool,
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
    /// 0 on the ground, 1 on top of the wall, in between on a ladder.
    #[serde(default)]
    pub hoch: f32,
    /// Seconds since death.
    pub tot: Option<f32>,
    pub fort: bool,
}
type Plan = VecDeque<Tun>;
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
/// Hands that stay free to carry and to build, for so many families.
pub fn bleibt_frei(familien: usize) -> usize {
    1 + familien / 6
}

/// Where the child walks that is held by the left hand.
fn an_seite(a: &Mensch) -> Ort {
    let (s, c) = a.blick.sin_cos();
    [a.ort[0] + 0.585 * c, a.ort[1] - 0.585 * s]
}
fn zeit_fuer(w: Ware) -> f32 {
    if matches!(w, Stamm | Stein | Bier | Wein) { 1.8 } else { 1.2 }
}
impl Welt {
    /// Old saves could have two axes swinging at one block. Replan before drawing.
    pub(crate) fn alte_plaetze(&mut self) {
        let h = self.stunde();
        for i in 0..self.leute.len() {
            if self.leute[i].tagwerk.tag != 0 {
                continue;
            }
            let mut m = std::mem::take(&mut self.leute[i]);
            m.tagwerk = Tagwerk { tag: self.tag() + 1, auf: h >= 8., mittag: h >= 13., abend: h >= 20., arbeit: h >= 12., ..Default::default() };
            let arbeit = m.plan.iter().any(|t| {
                matches!(
                    t,
                    Tun::Tu(
                        Haltung::Faellen
                            | Haltung::Schmieden
                            | Haltung::Hacken
                            | Haltung::Saegen
                            | Haltung::Kneten
                            | Haltung::Angeln
                            | Haltung::Schoepfen
                            | Haltung::Kaufen
                            | Haltung::Jaeten,
                        ..
                    )
                )
            });
            let doppelt = m.drin.is_none()
                && m.gegner.is_none()
                && m.tot.is_none()
                && m.hand.is_none()
                && self.leute[..i].iter().any(|x| x.tot.is_none() && x.drin.is_none() && abstand(x.ort, m.ort) < 0.7);
            if doppelt || arbeit && m.traegt.is_none() {
                m.plan.clear();
                m.pfad.clear();
                Self::haltung(&mut m, Haltung::Stehen);
                if doppelt && let Some(o) = self.daneben(m.id, m.ort) {
                    m.ort = o;
                }
            } else {
                let mut p = m.plan.clone();
                self.reserviere(&m, &mut p);
                if p.front() != m.plan.front() {
                    m.pfad.clear();
                }
                m.plan = p;
            }
            self.leute[i] = m;
        }
    }
    pub(crate) fn mensch_schritt(&mut self, m: &mut Mensch, dt: f32) {
        if let Some(t) = &mut m.tot {
            *t += dt;
            m.seit += dt;
            self.bestatten(m);
            return;
        }
        if let Some(&Tun::Tu(_, _, Wirkung::Bahre(id))) = m.plan.front() {
            if self.tragen.iter().any(|t| t.id == id && t.helfer.is_some_and(|ids| ids.contains(&m.id))) {
                m.seit += dt;
                return;
            }
            m.plan.pop_front();
        }
        if let Some(&Tun::Tu(_, _, Wirkung::Ducken(h, seit))) = m.plan.front() {
            if self.bedroht(m.ort, 4.).is_some() {
                m.seit += dt;
                return;
            }
            m.plan.pop_front();
            (m.haltung, m.seit) = (h, seit);
        }
        m.seit += dt;
        if m.gegner.is_some() {
            return;
        }
        if let (Wer::Kind, Some(e)) = (m.wer, m.hand) {
            if self.an_der_hand(m, e, dt) {
                return;
            }
            (m.hand, m.gefasst) = (None, false);
        }
        if self.raeuber_haengt(m) {
            self.verwerfen(m);
        }
        if m.plan.is_empty() {
            m.hand = None;
            // The buckets go home first, wherever the errand ended.
            let heim = self.bau(self.heim(m.haushalt)).map(|b| (b.id, b.tuer()));
            let mut neu = match heim {
                Some((id, t)) if m.eimer && m.drin.is_none() && self.zufall.zahl() < 0.97 => {
                    [Tun::Geh(t), Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(id)), Tun::Tu(Haltung::Stehen, 1.5, Wirkung::Eimer(false))].into()
                }
                _ => {
                    (m.eimer, m.guss) = (false, false);
                    let mut p = self.plane(m);
                    self.zufahrt(m, &mut p);
                    p
                }
            };
            if m.hoch <= 0. {
                self.reserviere(m, &mut neu);
            }
            // Nobody falls onto a bench or jumps up from it.
            if let Some(i) = neu.iter().position(|t| matches!(t, Tun::Tu(Haltung::Sitzen, ..))) {
                neu.insert(i + 1, Tun::Tu(Haltung::Aufstehen, 1.6, Wirkung::Nichts));
                neu.insert(i, Tun::Tu(Haltung::Hinsetzen, 1.85, Wirkung::Nichts));
            }
            self.merke(&neu, 1);
            m.plan = neu;
            m.pfad.clear();
            // Going where one is already is no pastime: it would be planned again and again, in mid stride.
            if m.plan.is_empty() || m.drin.is_none() && m.plan.iter().all(|t| matches!(t, Tun::Schau(_)) || matches!(t, Tun::Geh(z) | Tun::Renn(z) if abstand(*z, m.ort) < 0.01)) {
                m.plan.push_back(Tun::Tu(Haltung::Stehen, 2., Wirkung::Nichts));
            }
        }
        // Interrupted between the rungs one climbs on, down to the grass.
        if m.hoch > 0. && m.hoch < 1. && !matches!(m.plan[0], Tun::Steig(..) | Tun::Gang(_)) && self.laube(m.ort).is_none() {
            m.plan.push_front(Tun::Steig(self.innenfuss(m.ort), false));
        }
        // Whoever is up there comes down the ladder first.
        if m.hoch > 0. && matches!(m.plan[0], Tun::Geh(_) | Tun::Renn(_)) {
            match self.laubenweg(m.ort).or_else(|| self.hinab(m.ort).filter(|_| m.hoch >= 1.)) {
                Some(p) => p.into_iter().rev().for_each(|t| m.plan.push_front(t)),
                None => self.absprung(m),
            }
        }
        self.an_die_rampe(m);
        let tun = m.plan[0].clone();
        let mut fertig = false;
        match tun {
            Tun::Geh(z) | Tun::Renn(z) => {
                if m.pfad.is_empty() {
                    if m.drin.is_none() && abstand(m.ort, z) < 0.01 {
                        fertig = true;
                    } else {
                        // Someone inside steps out at the door.
                        if let Some(b) = m.drin.take().and_then(|id| self.bau(id)) {
                            m.ort = b.tuer();
                            if self.leute.iter().any(|n| n.id != 0 && n.drin.is_none() && abstand(n.ort, m.ort) < 0.6) {
                                m.ort = self.daneben(m.id, m.ort).unwrap_or(m.ort);
                            }
                        }
                        // Onto a stage and off it only at the bank, never across the corner of the water or its thin ice.
                        let steg = [m.ort, z].map(|p| self.bauten.iter().find(|b| b.art == Fischer && b.drin(p, 0.3) && self.land.nass(p)).map(|b| (b.id, b.tuer())));
                        let direkt = self.bretter(z) <= 0. && self.bauten.iter().any(|b| b.art.begehbar() && b.drin(m.ort, 1.) && b.drin(z, 1.)) && steg[0] == steg[1];
                        match if direkt {
                            Some(vec![m.ort, z])
                        } else if self.ist_dieb(m) && !matches!(tun, Tun::Renn(_)) {
                            self.schleichweg(m.ort, z)
                        } else if let Some(p) = self.raeuberweg(m, z) {
                            Some(p)
                        } else {
                            let [ab, auf] = steg.map(|s| s.map(|s| s.1));
                            self.treppenweg(ab.unwrap_or(m.ort), auf.unwrap_or(z), m.fuhre != Fuhre::Hand).map(|mut p| {
                                if ab.is_some() {
                                    p.insert(0, m.ort);
                                }
                                p.extend(auf.map(|_| z));
                                p
                            })
                        } {
                            Some(mut p) => {
                                p.reverse();
                                // The last step may lead under a roof or into a bed of cabbage, for whoever has something to do there.
                                // Into the water it leads only from a stage.
                                let ende = p[0];
                                let hin = crate::platz::muessig(m.plan.iter().skip(1)) && self.bretter(z) <= 0.;
                                if !hin && abstand(ende, z) > 0.1 && abstand(ende, z) < 9. && (!self.land.nass(z) || steg[1].is_some()) {
                                    p.insert(0, z);
                                }
                                p.pop();
                                m.pfad = p;
                                m.weicht = 0.;
                                if m.pfad.is_empty() {
                                    m.pfad.push(if hin { ende } else { z });
                                }
                                // The way ends where one stands already: stay a moment, or the same plan comes again with every step.
                                if hin && m.plan.len() == 1 && abstand(m.ort, ende) < 0.01 {
                                    m.pfad.clear();
                                    m.plan[0] = Tun::Tu(Haltung::Stehen, 2., Wirkung::Nichts);
                                    Self::haltung(m, Haltung::Stehen);
                                }
                                (m.stau, m.rest) = if m.rest < 0. { (27, abstand(m.ort, m.pfad[m.pfad.len() - 1])) } else { (0, f32::MAX) };
                            }
                            None => {
                                self.verwerfen(m);
                                m.plan.push_back(Tun::Tu(Haltung::Stehen, 3., Wirkung::Nichts));
                                return;
                            }
                        }
                    }
                }
                if !fertig && !m.pfad.is_empty() {
                    fertig = self.gehe(m, matches!(tun, Tun::Renn(_)), dt);
                    // In a story one stops beside whoever stands there and goes on with it.
                    if !fertig && m.pfad.len() == 1 && m.stau > 12 && abstand(m.ort, z) < 1.4 && self.erzaehlt(m) {
                        m.pfad.clear();
                        fertig = true;
                    }
                    // Someone stands in the last step and stays there: think again.
                    if !fertig && m.steckt() {
                        self.verwerfen(m);
                        m.plan.push_back(Tun::Tu(Haltung::Stehen, 1., Wirkung::Nichts));
                        return;
                    }
                }
            }
            Tun::Schau(z) => {
                let ziel = (z[0] - m.ort[0]).atan2(z[1] - m.ort[1]);
                // What one wanted to look at for a while lies behind this wall.
                if matches!(m.plan.get(1), Some(Tun::Tu(Haltung::Stehen | Haltung::Staunen | Haltung::Spielen, d, Wirkung::Nichts)) if *d > 2.)
                    && let Some(z) = self.freie_sicht(m, ziel)
                {
                    m.plan[0] = Tun::Schau(z);
                    return;
                }
                let vorher = m.blick;
                fertig = self.umdrehen(m, ziel, dt);
                // Who faces it already goes on as before, without a twitch in between.
                if !fertig || (m.blick - vorher).abs() > 0.1 {
                    Self::haltung(m, Haltung::Stehen);
                }
            }
            Tun::Tu(h, dauer, wirkung) => {
                if let (Haltung::Kaufen, Wirkung::Nimm(Stelle::Bau(id), w, _)) = (h, wirkung)
                    && (!self.bau(id).is_some_and(|b| b.fertig() && b.lager[w] > 0)
                        || !self.staende.iter().any(|s| s.offen(self.zeit) && s.ware == w && abstand(s.platz, m.ort) < 3.))
                {
                    self.verwerfen(m);
                    m.plan.push_back(Tun::Tu(Haltung::Reden, 5., Wirkung::Nichts));
                    return;
                }
                // A stall has gone up or come down on the way: the pile lies elsewhere now.
                if let (Haltung::Ablegen, Wirkung::Gib(Stelle::Bau(id), w, _)) = (h, wirkung)
                    && m.haltung != h
                    && let Some(b) = self.bau(id).filter(|b| b.art == Marktplatz && self.stapel(b, w).is_some())
                    && let (hier, dort) = self.griff(b, w)
                    && abstand(m.ort, dort) > 1.6
                {
                    m.plan.push_front(Tun::Schau(dort));
                    m.plan.push_front(Tun::Geh(hier));
                    m.seit = 0.;
                    return;
                }
                // Nobody passes the time with his nose to a wall.
                if m.haltung != h
                    && dauer > 4.
                    && matches!(h, Haltung::Stehen | Haltung::Reden | Haltung::Spielen | Haltung::Trinken | Haltung::Essen)
                    && matches!(wirkung, Wirkung::Nichts | Wirkung::Mittag)
                    && let Some(z) = self.freie_sicht(m, m.blick)
                {
                    m.plan.push_front(Tun::Schau(z));
                    m.seit = 0.;
                    return;
                }
                Self::haltung(m, h);
                if matches!(
                    h,
                    Haltung::Fegen
                        | Haltung::Heben
                        | Haltung::Ablegen
                        | Haltung::Verkaufen
                        | Haltung::Faellen
                        | Haltung::Hacken
                        | Haltung::Saegen
                        | Haltung::Haemmern
                        | Haltung::Graben
                        | Haltung::Angeln
                        | Haltung::Jaeten
                        | Haltung::Kneten
                        | Haltung::Schmieden
                        | Haltung::Brechen
                        | Haltung::Dreschen
                        | Haltung::Gabeln
                        | Haltung::Weben
                        | Haltung::Naehen
                        | Haltung::Schustern
                        | Haltung::Schirren
                        | Haltung::Schmieren
                        | Haltung::Setzen
                        | Haltung::Einmaischen
                        | Haltung::Gluehen
                        | Haltung::Scheren
                        | Haltung::Sicheln
                        | Haltung::Saeen
                        | Haltung::Schoepfen
                ) {
                    m.tagwerk.arbeit = true
                }
                if matches!(h, Haltung::Reden | Haltung::Sitzen | Haltung::Trinken | Haltung::Tanzen) && m.drin.is_none() {
                    m.tagwerk.pause = true
                }
                fertig = m.seit >= dauer || self.waehrend(m, wirkung, dt);
                if fertig && !self.wirke(m, wirkung) {
                    self.verwerfen(m);
                    return;
                }
                if fertig && matches!(wirkung, Wirkung::Baum(_) | Wirkung::Brocken(_) | Wirkung::Fang(_)) {
                    self.vorfall_zaehlt(m.id);
                }
            }
            Tun::Steig(z, auf) => {
                Self::haltung(m, if auf { Haltung::Steigen } else { Haltung::Absteigen });
                let ziel = if auf { 1. } else { 0. };
                let hoch = (self.gang_y(z) - self.land.y(z)).clamp(1.2, 4.5);
                let (weit, rest) = (crate::bauen::KLETTERT * dt / hoch, (ziel - m.hoch).abs());
                // Both ways one faces the rungs.
                let (a, b) = if auf { (m.ort, z) } else { (z, m.ort) };
                if abstand(a, b) > 0.05 {
                    drehen(&mut m.blick, (b[0] - a[0]).atan2(b[1] - a[1]), dt * 5.);
                }
                if rest <= weit {
                    (m.hoch, m.ort, fertig) = (ziel, z, true);
                } else {
                    let k = weit / rest;
                    m.hoch += (ziel - m.hoch) * k;
                    m.ort = [m.ort[0] + (z[0] - m.ort[0]) * k, m.ort[1] + (z[1] - m.ort[1]) * k];
                }
            }
            Tun::Gang(z) => {
                m.drin = None;
                let eilt = self.alarm();
                Self::haltung(m, if eilt { Haltung::Rennen } else { Haltung::Gehen });
                let d = abstand(m.ort, z);
                let v = if eilt { 2.4 } else { 1.25 };
                m.tempo = v;
                if d <= v * dt {
                    (m.ort, fertig) = (z, true);
                } else {
                    drehen(&mut m.blick, (z[0] - m.ort[0]).atan2(z[1] - m.ort[1]), dt * 7.);
                    let k = v * dt / d;
                    m.ort = [m.ort[0] + (z[0] - m.ort[0]) * k, m.ort[1] + (z[1] - m.ort[1]) * k];
                }
                // Onto the stair of the guest house one simply walks.
                if let Some((_, hoch)) = self.laube(m.ort) {
                    m.hoch = hoch;
                }
            }
            Tun::Eis(z, h) => {
                let vorher = m.plan.len();
                fertig = self.eisschritt(m, z, h, dt);
                if m.plan.len() != vorher {
                    return;
                }
            }
            Tun::Bis(h, stunde) => {
                Self::haltung(m, h);
                fertig = ausgeschlafen(self.stunde(), stunde);
            }
        }
        if fertig {
            if let Some(t) = m.plan.pop_front() {
                self.merke_eins(&t, -1);
            }
            m.seit = 0.;
        }
    }
    /// The child runs up, takes the hand and keeps to the side of the grown-up.
    fn an_der_hand(&self, m: &mut Mensch, e: u32, dt: f32) -> bool {
        let Some(a) = self.wer(e).filter(|a| a.hand == Some(m.id) && a.drin.is_none() && a.tot.is_none()) else { return false };
        let z = an_seite(a);
        let d = abstand(m.ort, z);
        if d < 0.12 || m.gefasst && d < 0.6 {
            // Where the grown-up only turns, the child walks round on its own feet.
            let k = ((a.tempo + 1.5) * dt / d.max(0.001)).min(1.);
            let geht = a.haltung == Haltung::Gehen || d * k > 0.03;
            Self::haltung(m, if geht { Haltung::Gehen } else { Haltung::Stehen });
            m.ort = [m.ort[0] + (z[0] - m.ort[0]) * k, m.ort[1] + (z[1] - m.ort[1]) * k];
            drehen(&mut m.blick, a.blick, dt * 4.);
            m.gefasst = true;
            m.tempo = if geht { a.tempo.max(d * k / dt) } else { 0. };
        } else {
            m.gefasst = false;
            let v = if d > 0.8 { 2.3 } else { 1.3 };
            Self::haltung(m, if d > 0.8 { Haltung::Rennen } else { Haltung::Gehen });
            m.tempo = v;
            let k = (v * dt / d).min(1.);
            drehen(&mut m.blick, (z[0] - m.ort[0]).atan2(z[1] - m.ort[1]), dt * 4.);
            m.ort = [m.ort[0] + (z[0] - m.ort[0]) * k, m.ort[1] + (z[1] - m.ort[1]) * k];
        }
        true
    }
    pub(crate) fn haltung(m: &mut Mensch, h: Haltung) {
        if m.haltung != h {
            m.haltung = h;
            m.seit = 0.;
        }
        m.tempo = 0.;
    }
    /// Has a part in the scene or the story that is just going on, or is on the way to help in it.
    pub(crate) fn erzaehlt(&self, m: &Mensch) -> bool {
        self.szene.as_ref().is_some_and(|s| s.mensch == m.id || s.zweiter == Some(m.id))
            || self.vorfall.as_ref().is_some_and(|v| v.mensch == m.id || v.zweiter == Some(m.id))
            || m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Tat(_))))
    }
    /// Gives up the plan and everything promised with it.
    pub(crate) fn verwerfen(&mut self, m: &mut Mensch) {
        let plan = std::mem::take(&mut m.plan);
        self.merke(&plan, -1);
        m.pfad.clear();
        m.seit = 0.;
    }
    fn gehe(&mut self, m: &mut Mensch, rennt: bool, dt: f32) -> bool {
        let kind = m.hand.and_then(|k| self.wer(k)).map(|k| k.ort);
        let dieb = self.ist_dieb(m);
        let buehne = self.buehne();
        let weg = crate::platz::Weg {
            land: &mut self.land,
            karte: &self.karte,
            verkehr: &self.verkehr,
            tore: &self.ring.tore,
            vor: &self.leute,
            nach: &[],
            nass: self.nass,
            regen: crate::wetter::schuettet(self.zeit),
            buehne,
            nahe: ([0; crate::platz::UMSTEHENDE], 0),
        };
        let fertig = Self::weitergehen(weg, m, rennt, dt, kind, dieb);
        if let Some(k) = m.hand {
            // The one who leads keeps away from the stalls, so that the child does not walk along in the cloth.
            let quer = |r: f32| [m.ort[0] + r * m.blick.cos(), m.ort[1] - r * m.blick.sin()];
            if m.tempo > 0. && self.an_der_bude(quer(0.585)) && self.karte.frei(quer(-0.45)) {
                m.ort = quer(-0.4 * dt);
            }
            let (z, blick) = (an_seite(m), m.blick);
            if let Some(k) = self.leute.iter_mut().find(|x| x.id == k && x.gefasst) {
                (k.ort, k.blick) = (z, blick);
            }
        }
        fertig
    }
    /// Turns on the spot, long timber only once nobody stands in its sweep.
    fn umdrehen(&mut self, m: &mut Mensch, ziel: f32, dt: f32) -> bool {
        use std::f32::consts::{PI, TAU};
        let buehne = self.buehne();
        let weit = dt * if m.hand.is_some() { 1.6 } else { crate::platz::wendig(m) };
        let mut weg = crate::platz::Weg {
            land: &mut self.land,
            karte: &self.karte,
            verkehr: &self.verkehr,
            tore: &self.ring.tore,
            vor: &self.leute,
            nach: &[],
            nass: self.nass,
            regen: crate::wetter::schuettet(self.zeit),
            buehne,
            nahe: ([0; crate::platz::UMSTEHENDE], 0),
        };
        let d = crate::rest(ziel - m.blick + PI, TAU) - PI;
        weg.umsehen(m);
        // The other way round if this side is taken, and after three seconds they have had their warning.
        m.stau = if m.seit > 3. { 40 } else { 0 };
        if weg.wende(m, d.clamp(-weit, weit)) == 0. && d.abs() > 1.6 {
            weg.wende(m, -weit * d.signum());
        }
        m.stau = 0;
        (crate::rest(ziel - m.blick + PI, TAU) - PI).abs() < 0.001
    }
    /// Where to look instead, if there is a wall right in front.
    fn freie_sicht(&self, m: &Mensch, blick: f32) -> Option<Ort> {
        if m.drin.is_some() || m.hand.is_some() || m.gefasst || m.rolle != Rolle::Dorf || self.vorfall.as_ref().is_some_and(|v| v.mensch == m.id || v.zweiter == Some(m.id)) {
            return None;
        }
        let vor = |w: f32, r: f32| [m.ort[0] + r * w.sin(), m.ort[1] + r * w.cos()];
        let nah: Vec<_> = self.bauten.iter().filter(|b| !b.art.offen() && b.drin(m.ort, 2.2)).collect();
        let offen = |w: f32| [0.5, 1., 1.6, 2.1].iter().all(|&r| nah.iter().all(|b| !b.in_der_wand(vor(w, r), 0.)));
        if nah.is_empty() || [0.5, 1.].iter().all(|&r| nah.iter().all(|b| !b.in_der_wand(vor(blick, r), 0.))) {
            return None;
        }
        (1..=12).map(|k| blick + (k / 2) as f32 * if k % 2 == 0 { 0.52 } else { -0.52 }).find(|&w| offen(w)).map(|w| vor(w, 5.))
    }
    pub(crate) fn weitergehen(mut weg: crate::platz::Weg<'_>, m: &mut Mensch, rennt: bool, dt: f32, kind: Option<Ort>, dieb: bool) -> bool {
        let Some(&(mut z)) = m.pfad.last() else { return true };
        // Past a corner without a stop.
        if m.pfad.len() > 1 && abstand(m.ort, z) < 0.12f32.max(m.tempo * dt * 1.1) {
            m.pfad.pop();
            m.rest = f32::MAX;
            z = m.pfad[m.pfad.len() - 1];
        }
        // The gate is shut: knock, and wait for the leaf to give way.
        if let Some(t) = weg.tore.iter().find(|t| t.haelt_auf(m.ort, z)) {
            let platz = t.klopfplatz(m.ort);
            let d = abstand(m.ort, platz);
            let mut frei = m.fuhre == Fuhre::Hand;
            // The nearest one knocks: two who each wait for the other to step back stand there until the morning.
            weg.nachbarn(platz, 0.72, |n| frei &= n.id == m.id || n.tot.is_some() || abstand(n.ort, platz) > 0.72f32.min(d));
            m.stau = 0;
            if frei && d > 0.05 {
                let k = (1.1 * dt / d).min(1.);
                Self::haltung(m, Haltung::Gehen);
                drehen(&mut m.blick, (platz[0] - m.ort[0]).atan2(platz[1] - m.ort[1]), dt * 5.);
                m.ort = [0, 1].map(|i| m.ort[i] + (platz[i] - m.ort[i]) * k);
                m.tempo = 1.1;
                return false;
            }
            m.tempo = 0.;
            Self::haltung(m, if frei { Haltung::Klopfen } else { Haltung::Stehen });
            drehen(&mut m.blick, t.blick(m.ort), dt * 5.);
            return false;
        }
        // Long timber is turned round slowly, and then carried briskly.
        let last = m.traegt.map_or(1., |(w, _)| match w {
            Stamm => 0.8,
            Bretter => 0.98,
            Stein | Bier | Wein => 0.72,
            _ => 0.88,
        });
        let grund = match m.wer {
            Wer::Mann => 1.55,
            Wer::Frau => 1.5,
            Wer::Kind => 1.35,
        };
        let (pfad, hang, fest) = crate::Land::feld(m.ort).map_or((0., 1., 0), |f| (weg.land.pfad[f], 1. / (1. + 0.9 * weg.karte.steigung(f)), weg.land.belag[f]));
        let karre = m.fuhre != Fuhre::Hand;
        let mut v = grund * if karre { 0.86 } else { last } * hang * crate::strasse::schwung(pfad, fest, karre, weg.nass);
        // Shoulders up and through.
        if weg.regen && !karre && !rennt && kind.is_none() && m.rolle == Rolle::Dorf {
            v *= 1.16;
        }
        if rennt {
            v *= if m.wer == Wer::Kind { 2.1 } else { 2.03 };
        }
        if m.krank {
            v *= 0.5;
        } else if m.wund > 0 {
            v *= 0.72;
        }
        if !rennt && dieb {
            // On tiptoe in, in a hurry out.
            v = if m.traegt.is_some() { 1.7 } else { 1.05 };
        }
        // Behind another wagon one stays behind it.
        if karre && weg.kolonne(m) {
            Self::haltung(m, Haltung::Stehen);
            (m.stau, m.rest) = (0, f32::MAX);
            return false;
        }
        // Short legs set the pace.
        if let Some(k) = kind {
            v = if abstand(k, m.ort) > 1.3 { 0.3 } else { v.min(1.15) };
        }
        if m.schlaf {
            v = 0.6;
        }
        Self::haltung(
            m,
            if m.schlaf {
                Haltung::Schlafwandeln
            } else if rennt {
                Haltung::Rennen
            } else {
                Haltung::Gehen
            },
        );
        let d = abstand(m.ort, z);
        // First turn, then stride: nobody sets out backwards, and nobody turns on the foot that carries him.
        if d > 0.3 && kind.is_none() {
            let vorn = ((z[0] - m.ort[0]) * m.blick.sin() + (z[1] - m.ort[1]) * m.blick.cos()) / d;
            // Whoever runs to a fight has no time for that.
            v *= if karre || rennt && m.wer != Wer::Kind {
                (0.35 + 1.1 * vorn).clamp(0.12, 1.)
            } else if vorn < 0.5 && m.stau < 12 {
                0.02
            } else {
                (0.35 + 1.1 * vorn).clamp(0.3, 1.)
            };
        }
        m.tempo = v;
        let schritt = v * dt;
        let vorher = m.ort;
        let mut seitlich = false;
        // How far the feet take the trunk round within this step.
        let mut wende = dt * if kind.is_some() { 1.6 } else { crate::platz::wendig(m) };
        if d <= schritt {
            m.rest = f32::MAX;
            m.stau = 0;
            // Even the last inch does not lead over the rim of the stage: here is near enough.
            m.ort = weg.an_den_brettern(m.ort, z);
            m.pfad.pop();
        } else {
            // The first step of a way just found is taken as it was found, or two searches would answer each other for ever.
            let gesucht = m.rest == f32::MAX;
            if d < m.rest - 0.18 || m.rest == 0. {
                m.rest = d;
                // Whoever had to push through a crowd keeps on for a good metre, or it closes again at once.
                m.stau = if m.stau > crate::platz::DURCH { m.stau.saturating_sub(5) } else { 0 };
            } else {
                m.stau = m.stau.saturating_add(if m.stau == crate::platz::DURCH { 30 } else { 1 })
            }
            weg.umsehen(m);
            let (p, nah) = weg.ausweichen(m, z, d, schritt, dt);
            // In a crowd one keeps one's eyes on the goal and squeezes past sideways.
            seitlich = m.stau >= 6 && !karre && kind.is_none() && {
                let hin = (p[0] - m.ort[0]).atan2(p[1] - m.ort[1]) - m.blick;
                hin.cos() < 0.6
            };
            let p = if seitlich {
                [0, 1].map(|k| m.ort[k] + (p[k] - m.ort[k]) * 0.55)
            } else if kind.is_none() && d > 0.3 {
                weg.schreite(m, p, schritt, &mut wende)
            } else {
                p
            };
            // Nobody walks a basket into a face: one waits, and then sidles round.
            let p = if nah.wer && m.stau <= crate::platz::DURCH && weg.trifft(m, p, m.blick) {
                seitlich = true;
                weg.ausweg(m, z, schritt)
            } else {
                p
            };
            let p = if m.fuhre == Fuhre::Hand && m.stau <= crate::platz::DURCH { weg.am_wagen(m, p) } else { p };
            // Round the bush and along the wall, never through.
            let p = if nah.was && m.fuhre != Fuhre::Ochse && m.stau <= crate::platz::DURCH {
                if m.stau == 0 {
                    m.seite = 0.;
                }
                let q = weg.land.aussen(m.ort, p, z, &mut m.seite, m.stau < 15);
                // Led aside, the trunk turns along first, and the feet do not slide.
                let q = if q != p && !seitlich && !karre && kind.is_none() && d > 0.3 { weg.schreite(m, q, schritt, &mut wende) } else { q };
                if weg.karte.frei(q) || !weg.karte.frei(p) { q } else { m.ort }
            } else {
                p
            };
            // Shoved off the line, the straight way may now lead through a wall: look for another. A corner may still be brushed.
            // Between bush and wall one gets past with patience, a new search would only lead back to the start; so it would on a stage.
            let steg = weg.land.nass(z) || weg.land.nass(m.ort);
            let weiter = [p[0] + (z[0] - p[0]) * 0.4 / d, p[1] + (z[1] - p[1]) * 0.4 / d];
            if !gesucht
                && !steg
                && m.stau <= crate::platz::DURCH
                && weg.karte.frei(m.ort)
                && weg.karte.frei(z)
                && !weg.karte.frei(p)
                && !weg.karte.frei(weiter)
                && !weg.land.am_geraet(p)
            {
                m.pfad.clear();
                return false;
            }
            // Squeezed over the corner of a house by the crowd, one gets out again step by step instead of ever deeper in.
            let drin = kind.is_none() && !weg.karte.frei(m.ort) && !weg.karte.frei(p) && weg.karte.frei(z);
            // Deep inside, every step makes another field the nearest: whoever chose anew each time added one way out to the other and stood there.
            let raus = if drin && m.ausgang == Some(z) { Some(z) } else { drin.then(|| weg.karte.nah(m.ort)).flatten().map(crate::land::Land::ort) };
            // The corner itself is in the way: straight on leads right through the house. A mere brush does not count, or one goes to and fro between the same two spots.
            let quer = || (1..=(d / 0.2) as usize).filter(|&k| !weg.karte.frei([0, 1].map(|i| m.ort[i] + (z[i] - m.ort[i]) * 0.2 * k as f32 / d))).count() > 7;
            if let Some(o) = raus.filter(|&o| !gesucht && !steg && m.stau <= crate::platz::DURCH && !weg.karte.sieht(o, z) && quer()) {
                // First out into the open, and the way from there: one looked for from in here is the same straight line again.
                if let Some(neu) = weg.karte.suche(o, z) {
                    m.pfad.pop();
                    m.pfad.extend(neu.into_iter().rev());
                    m.ausgang = m.pfad.last().copied();
                    m.rest = f32::MAX;
                } else {
                    m.pfad.clear();
                }
                return false;
            }
            let p = raus.filter(|&o| weg.karte.sieht(o, z)).map_or(p, |o| {
                let l = abstand(o, m.ort).max(0.01);
                let q = [0, 1].map(|k| p[k] + (o[k] - m.ort[k]) / l * (0.6 * schritt).min(l));
                // That turns the step, it does not make it longer: on the run along a wall one would leap otherwise.
                let k = (schritt / abstand(q, m.ort).max(0.01)).min(1.);
                [0, 1].map(|i| m.ort[i] + (q[i] - m.ort[i]) * k)
            });
            // Whoever finds no other way for all his pushing hops down in the end.
            m.ort = if m.stau > crate::platz::DURCH + 20 { p } else { weg.an_den_brettern(m.ort, p) };
            // Held up at the stage, one looks for its steps again instead of pushing against the boards.
            let weiter = m.pfad.iter().rev().nth((m.pfad.len() > 1 && weg.karte.frei(z)) as usize);
            if (26..crate::platz::DURCH).contains(&m.stau) && weiter.is_some_and(|w| weg.ueber_den_rand(m.ort, *w)) {
                m.pfad.clear();
                return false;
            }
            // Beside the way after making room, with a fence between here and the next corner: a new way from here, at once.
            // A new way starts with 27. If that one does not help either, patience runs on, or one stands there for ever.
            if m.stau < 27 && m.stau % 8 == 3 && abstand(m.ort, vorher) < 0.01 && weg.karte.am_zaun(m.ort, z) && !weg.karte.am_zaun(m.ort, m.ort) {
                m.pfad.clear();
                m.rest = -1.;
                return false;
            }
            // No corner is cut on the steps of the stage.
            let danach = m.pfad.len().checked_sub(2).map(|k| m.pfad[k]);
            if let Some(n) = danach.filter(|n| weg.karte.frei(z) && (d < 0.72 && abstand(m.ort, z) > d - schritt * 0.4 && !weg.karte.am_zaun(m.ort, *n) || m.stau > 25)) {
                // The next corner, or a new way if a house stands between.
                if m.stau > 25 && !weg.karte.sieht(m.ort, n) {
                    // Not every time: if that is no better one is allowed through after a while, see `aussen`.
                    if m.stau % 100 == 26 {
                        m.pfad.clear();
                        m.rest = -1.;
                    }
                    return false;
                }
                m.pfad.pop();
                // Given up is not got there: patience runs on.
                m.rest = if m.stau > 25 { abstand(m.ort, n) } else { f32::MAX };
            } else if m.pfad.len() > 1 && m.stau > if karre { 60 } else { 100 } {
                // A wagon now stands on the way, or a stall: nobody circles round a corner that is gone.
                m.pfad.clear();
                return false;
            }
        }
        let soll = schritt;
        let schritt = abstand(vorher, m.ort);
        if schritt > 0.002 || m.pfad.last() == Some(&z) {
            // The trunk follows the feet, not every single step; whoever is held up keeps looking where he wants to go.
            let ziel = if schritt > soll * 0.3 && !seitlich { (m.ort[0] - vorher[0]).atan2(m.ort[1] - vorher[1]) } else { (z[0] - m.ort[0]).atan2(z[1] - m.ort[1]) };
            let bogen = crate::rest(ziel - m.blick + std::f32::consts::PI, std::f32::consts::TAU) - std::f32::consts::PI;
            weg.wende(m, bogen.clamp(-wende, wende) * if kind.is_some() { 1. } else { (bogen.abs() * 2.).min(1.) });
        }
        m.tempo = schritt / dt;
        // One walker leaves next to nothing, a hundred leave a path.
        weg.land.tritt(m.ort, dt * 0.0042 * if m.fuhre == Fuhre::Hand { 1. } else { 2.5 });
        m.pfad.is_empty()
    }
    /// Work that grows with every second. True ends it early.
    fn waehrend(&mut self, m: &mut Mensch, w: Wirkung, dt: f32) -> bool {
        match w {
            Wirkung::Gespann(id, crate::gespann::Schirr::Zurueck) => self.rueckwaerts(m, id, dt),
            Wirkung::Bauen(id) => {
                let dt = dt * self.meister_treibt(id);
                let Some(b) = self.bau_mut(id) else { return true };
                if b.fortschritt >= 1. {
                    return true;
                }
                // The roof is the work of the one on the roof.
                if b.dach.as_ref().is_some_and(|d| d.offen(b.fortschritt)) {
                    return true;
                }
                let deckel = b.dach.as_ref().filter(|d| b.fortschritt < d.von).map_or(1., |d| d.von).min(b.baubar());
                let alt = b.fortschritt;
                b.fortschritt = (alt + dt / b.muehe()).min(deckel);
                // The square is dug level in a few goes, before the first stone lies.
                if (b.art == Marktplatz || b.kirche.is_some() && b.stufe == 0) && alt < 0.13 && (alt * 40.) as u32 != (b.fortschritt * 40.) as u32 {
                    let teil = if b.fortschritt >= 0.125 { 1. } else { 0.35 };
                    self.ebne(id, teil);
                }
                let Some(b) = self.bau_mut(id) else { return true };
                b.ruhe = 0.;
                // Now comes the fence. Older saves think it stands already.
                if b.fortschritt >= 1. && b.hof_steht == crate::bauen::ALLES {
                    b.hof_steht = 0;
                }
                let weg = b.verbauen();
                let voll = b.fortschritt >= deckel;
                let mauer = b.hofmauer() && alt <= HOFMAUER;
                // From here on its walls stand in the way.
                let steht = alt <= HOFMAUER && b.fortschritt > HOFMAUER;
                let (fertig, art, tuer) = (b.fortschritt >= 1., b.art, b.tuer());
                for (w, n) in weg.paare() {
                    self.verbrauche(w, n);
                }
                self.gelaende_neu |= steht;
                if fertig && art == Stadtkirche {
                    self.abschnitt_fertig(id);
                    return true;
                }
                if mauer {
                    self.hof_geaendert();
                }
                if fertig && art.wehr() {
                    self.wehr_fertig(id);
                    self.meister_einsetzen(m, id, art);
                    self.stuempfe_weg();
                } else if fertig {
                    self.melde(crate::welt::Was::Fertig(art), tuer);
                    self.andere_haelfte(art);
                    self.meister_einsetzen(m, id, art);
                    self.hof_geaendert();
                    self.stuempfe_weg();
                    if art.burgteil() {
                        // The yard is cleared, its stones stand in the castle.
                        self.bauten_fort(&[id]);
                        self.bauten[0].stufe += 1;
                    }
                }
                voll
            }
            Wirkung::Schmuck(id) => self.schmueckt(m, id, dt),
            Wirkung::Treten(id) => self.treten(id, dt),
            Wirkung::Decken(id) => {
                let schnell = self.meister_treibt(id);
                let Some(b) = self.bau_mut(id) else { return true };
                let Some(d) = b.dach.clone() else { return true };
                let deckel = b.deckel().min(d.bis);
                // First over the roof to the place, then the hammer.
                if m.seit * crate::bauen::KLETTERT > d.wege[d.stelle(b.fortschritt)] {
                    b.fortschritt = (b.fortschritt + 2.4 * schnell * dt / b.muehe()).min(deckel).max(b.fortschritt);
                }
                b.ruhe = 0.;
                let fertig = b.fortschritt >= deckel - 1e-4 || b.abriss;
                let weg = b.verbauen();
                let heim = (d.hoch + d.wege[d.stelle(b.fortschritt)]) / crate::bauen::KLETTERT;
                for (w, n) in weg.paare() {
                    self.verbrauche(w, n);
                }
                if let Some(Tun::Tu(Haltung::Absteigen, t, _)) = m.plan.get_mut(1) {
                    *t = heim;
                }
                fertig
            }
            Wirkung::Abtragen(id) => {
                // Taken back while the hammer was in the air: the house stays as it is.
                let Some(b) = self.bau_mut(id).filter(|b| b.abriss) else { return true };
                let (stand, alt) = (b.hofmauer(), b.fortschritt);
                b.fortschritt = (b.fortschritt - dt * 2.5 / b.muehe()).max(0.);
                let faellt = alt > HOFMAUER && b.fortschritt <= HOFMAUER;
                b.ruhe = 0.;
                let mauer = stand != b.hofmauer();
                // Two thirds of the wood can be used again.
                let ganz: u16 = b.preis().summe();
                let bleibt = (b.fortschritt * ganz as f32).ceil() as u16;
                let mut neu = vec![];
                while b.verbaut.summe() > bleibt {
                    let (w, _) = b.verbaut.paare().last().unwrap();
                    b.verbaut[w] -= 1;
                    if b.verbaut.summe() % 3 != 0 {
                        b.lager[w] += 1;
                        neu.push(w);
                    }
                }
                let fertig = b.fortschritt <= 0.;
                for w in neu {
                    self.buch.rein[w as usize] += 1;
                }
                self.gelaende_neu |= faellt;
                if mauer {
                    self.hof_geaendert();
                }
                fertig
            }
            Wirkung::Festbau(id, k) => self.festbau(m, id, k, dt),
            Wirkung::Festheben(id, k, platz) => self.festheben(m, id, k, platz, dt),
            // Nobody swings a trunk alone.
            Wirkung::Ramme(_) if m.seit > 1.2 && !self.leute.iter().any(|x| x.id != 0 && x.id != m.id && x.haltung == Haltung::Ramme) => true,
            Wirkung::Ramme(id) => self.beschaedigen(id, dt / (4. * TORHAELT[self.bau(id).map_or(0, |b| b.steht_als().min(1)) as usize])),
            Wirkung::Hauen(id) => self.beschaedigen(id, dt / ZAUNHAELT),
            Wirkung::Flicken(id) => {
                let Some(b) = self.bau_mut(id) else { return true };
                b.ruhe = 0.;
                let w = b.wehr.as_mut().unwrap();
                w.schaden = (w.schaden - dt / 40.).max(0.);
                w.schaden <= 0.
            }
            Wirkung::Rezept(id) | Wirkung::Werkt(id) | Wirkung::Spalten(id) | Wirkung::Fang(id) | Wirkung::Brocken(id) | Wirkung::Feld(id) | Wirkung::Zapfen(id) => {
                if let Some(b) = self.bau_mut(id) {
                    b.ruhe = 0.;
                }
                false
            }
            Wirkung::Pfeil(ziel) => {
                // The bow follows the one it is meant for.
                if let Some(z) = self.leute.iter().find(|x| x.id == ziel && x.tot.is_none()) {
                    let w = (z.ort[0] - m.ort[0]).atan2(z.ort[1] - m.ort[1]);
                    drehen(&mut m.blick, w, dt * 3.);
                }
                false
            }
            Wirkung::Baum(_) | Wirkung::Entasten(..) | Wirkung::Setzling(_) => {
                let mut fertig = false;
                if let Wirkung::Entasten(i, bis) = w {
                    // Somebody else was quicker, or the tree is gone.
                    let Some(b) = self.land.baeume.get_mut(i as usize).filter(|b| b.liegt()) else { return true };
                    b.arbeit = (b.arbeit - dt).max(0.01);
                    let offen = b.muehe() - b.abschnitte().nth(bis as usize).unwrap_or(0.);
                    fertig = b.arbeit <= offen + 0.02;
                }
                if let Some(b) = m.arbeit.and_then(|id| self.bau_mut(id)) {
                    b.ruhe = 0.;
                }
                fertig
            }
            _ => false,
        }
    }
    /// On a ladder or a roof.
    pub fn oben(m: &Mensch) -> bool {
        m.hoch > 0. || matches!(m.haltung, Haltung::Steigen | Haltung::Decken | Haltung::Absteigen)
    }
    /// The result of finished work. False if it came to nothing.
    fn wirke(&mut self, m: &mut Mensch, w: Wirkung) -> bool {
        match w {
            Wirkung::Mittag => m.tagwerk.mittag = true,
            Wirkung::Abend => {
                m.tagwerk.abend = true;
                self.setzt_sich(m);
            }
            Wirkung::Pause => m.tagwerk.pause = true,
            Wirkung::Bahre(_)
            | Wirkung::Ducken(..)
            | Wirkung::Nichts
            | Wirkung::Werkt(_)
            | Wirkung::Bauen(_)
            | Wirkung::Treten(_)
            | Wirkung::Decken(_)
            | Wirkung::Abtragen(_)
            | Wirkung::Ramme(_)
            | Wirkung::Hauen(_)
            | Wirkung::Schmuck(_) => {}
            Wirkung::Opfer(id) => self.opfer(id, m.id),
            Wirkung::Leiter(id) => {
                if let Rolle::Raeuber(b) = m.rolle
                    && let Some(b) = self.banden.iter_mut().find(|x| x.id == b)
                {
                    b.leiter = Some(id);
                }
            }
            Wirkung::Abzug => {
                if let Rolle::Raeuber(b) = m.rolle
                    && self.banden.iter().any(|x| x.id == b && !x.flieht)
                {
                    let k = self.banden.iter().position(|x| x.id == b).unwrap();
                    if self.banden[k].dieb {
                        self.hinterlassen(b);
                        self.banden[k].flieht = true;
                        self.melde(crate::welt::Was::Abgezogen(1), m.ort);
                    } else {
                        self.umkehren(k, crate::raub::Umkehr::Mauer, m.ort);
                    }
                }
            }
            Wirkung::Flicken(id) => self.geflickt(id),
            Wirkung::Zerlegen(id, ramme) => return self.zerlegt(id, ramme),
            Wirkung::Aufraeumen(id) => return self.abgebaut(id),
            Wirkung::Hof(id, auf) => self.hof_getan(id, auf),
            Wirkung::Fallen => {
                if let Some((w, n)) = m.traegt.take() {
                    // Where the hands put it, not under the own feet.
                    let vorn = [m.ort[0] + 0.5 * m.blick.sin(), m.ort[1] + 0.5 * m.blick.cos()];
                    self.lege_hin(if self.karte.frei(vorn) { vorn } else { m.ort }, w, n);
                }
            }
            Wirkung::Pfeil(ziel) => self.schiesse(m, ziel),
            Wirkung::Eimer(da) => (m.eimer, m.guss) = (da, m.guss && da),
            Wirkung::Tat(id) => {
                // The poured bucket is still in his hands.
                (m.hand, m.gefasst, m.eimer) = (None, false, m.eimer && m.guss);
                self.tat(id, Some(m));
            }
            Wirkung::Uebergabe(id, _) => self.uebergabe(m, id),
            Wirkung::Stellen(id, k) => return self.stell_hin(m, id, k),
            Wirkung::Festlast(l) => m.festlast = Some(l),
            Wirkung::Festtanne(i) => return self.festtanne_auf(m, i),
            Wirkung::Festweg => m.festlast = None,
            Wirkung::Hofwerk(id, g) => self.hofwerk(m, id, g),
            Wirkung::Stube(id, k) => self.stubenwerk(m, id, k),
            Wirkung::Waesche(id, auf) => self.waesche_wirkt(m, id, auf),
            Wirkung::Gespann(id, s) => self.schirrt(m, id, s),
            Wirkung::Festbau(..) | Wirkung::Festheben(..) => {}
            Wirkung::Festleiter(id, k, nr, hin) => return self.leiter_um(m, id, k, nr, hin),
            Wirkung::Abbauen(id, k) => return self.bau_ab(m, id, k),
            Wirkung::Umarme(id) => self.umarme(m, id),
            Wirkung::Arme(id) => self.arme(m, id),
            Wirkung::Aus(id) => self.klein_aus(Some(m), id),
            Wirkung::Nass(id) => self.nass_gemacht(id),
            Wirkung::Alle(h, t) => self.alle_nahen(m, h, t),
            Wirkung::Requisit(nr, i, akt) => self.requisit_tut(m, nr, i, akt),
            Wirkung::Heile(id) => self.heile(id),
            Wirkung::Lohn(id) => self.lohn(id),
            Wirkung::Sold => self.auszahlen(m),
            Wirkung::Unterhalt => self.unterhalten(),
            Wirkung::Wiege(k) => self.wiege_steht(m, k),
            Wirkung::Fehde(a) => self.fehde_akt(m, a),
            Wirkung::Zahltisch => self.kasse.tisch = true,
            Wirkung::Zahltruhe(da) => {
                self.kasse.truhe = da;
                m.festlast = (!da).then_some(crate::festbau::Festlast::Truhe);
            }
            Wirkung::Gefangen(id) => {
                let (ich, w) = (m.ort, self.zufall.zwischen(-0.6, 0.6));
                if let Some(k) = self.leute.iter_mut().find(|k| {
                    k.id == id
                        && k.drin.is_none()
                        && k.hand.is_none()
                        && abstand(k.ort, ich) < 1.
                        && matches!(k.plan.front(), Some(Tun::Tu(Haltung::Spielen | Haltung::Stehen | Haltung::Staunen, _, Wirkung::Nichts)))
                }) {
                    let w = w + (k.ort[0] - ich[0]).atan2(k.ort[1] - ich[1]);
                    let ziel = [k.ort[0] + 4.5 * w.sin(), k.ort[1] + 4.5 * w.cos()];
                    k.plan.clear();
                    k.plan.push_back(Tun::Schau(ich));
                    k.plan.push_back(Tun::Tu(Haltung::Lachen, 0.9, Wirkung::Nichts));
                    if self.karte.frei(ziel) {
                        k.plan.push_back(Tun::Renn(ziel));
                    }
                    k.plan.push_back(Tun::Tu(Haltung::Spielen, 4., Wirkung::Nichts));
                }
            }
            Wirkung::AnHand(id) => {
                let Some(i) = self.leute.iter().position(|k| k.id == id && k.hand.is_none() && k.drin.is_none() && abstand(k.ort, m.ort) < 4.) else { return true };
                let mut k = std::mem::take(&mut self.leute[i]);
                self.verwerfen(&mut k);
                k.hand = Some(m.id);
                m.hand = Some(id);
                self.leute[i] = k;
            }
            Wirkung::Anrede(id, zeit) => {
                let ort = m.ort;
                // Whoever plays a part in a story sticks to it.
                if self.vorfall.as_ref().is_some_and(|v| v.mensch == id || v.zweiter == Some(id)) || self.szene.as_ref().is_some_and(|s| s.mensch == id || s.zweiter == Some(id)) {
                    return false;
                }
                let werktag = self.arbeitszeit();
                let Some(z) = self.leute.iter_mut().find(|x| x.id == id) else { return false };
                let frei = z.tot.is_none() && z.drin.is_none() && z.gegner.is_none() && z.hand.is_none() && z.pfad.is_empty() && z.traegt.is_none() && z.fuhre == Fuhre::Hand;
                let steht = matches!(z.haltung, Haltung::Stehen | Haltung::Reden | Haltung::Staunen | Haltung::Strecken | Haltung::Zeigen)
                    && z.plan.iter().all(|t| matches!(t, Tun::Tu(_, _, Wirkung::Nichts) | Tun::Schau(_)));
                // Gone already: nobody talks to the air.
                if z.drin.is_some() || z.tot.is_some() || abstand(z.ort, ort) > 2.8 {
                    while matches!(m.plan.get(1), Some(Tun::Tu(Haltung::Reden | Haltung::Lachen | Haltung::Zeigen, _, Wirkung::Nichts))) {
                        m.plan.remove(1);
                    }
                    return false;
                }
                // In the middle of a gesture nobody spins round.
                if frei && steht && abstand(z.ort, ort) < 2.8 && !matches!(z.plan.front(), Some(Tun::Tu(Haltung::Strecken | Haltung::Zeigen, ..))) {
                    // At work one answers without staying longer than one would have.
                    let eigen: f32 = z.plan.iter().map(|t| if let Tun::Tu(_, d, _) = t { *d } else { 0. }).sum::<f32>() - z.seit - 2.4;
                    let rest = if werktag { eigen.min(zeit) } else { zeit - 1.5 };
                    if rest < 1.5 {
                        return false;
                    }
                    z.plan = [
                        Tun::Schau(ort),
                        Tun::Tu(Haltung::Stehen, 1.4, Wirkung::Nichts),
                        Tun::Tu(Haltung::Reden, rest, Wirkung::Nichts),
                        Tun::Tu(Haltung::Stehen, 1., Wirkung::Nichts),
                    ]
                    .into();
                    z.seit = 0.;
                }
            }
            Wirkung::Prost(id) => {
                let Some(i) = self.leute.iter().position(|x| x.id == id) else { return false };
                let z = &self.leute[i];
                let d = abstand(z.ort, m.ort);
                let frei = z.tot.is_none() && z.drin.is_none() && z.gegner.is_none() && z.pfad.is_empty() && z.plan.len() < 3;
                if !frei || !(0.7..1.8).contains(&d) || z.plan.iter().any(|t| !matches!(t, Tun::Tu(_, _, Wirkung::Nichts) | Tun::Schau(_))) {
                    return false;
                }
                // Face to face, at the length of two arms, in the same moment.
                let (rx, rz) = ((z.ort[0] - m.ort[0]) / d, (z.ort[1] - m.ort[1]) / d);
                let ort = [z.ort[0] - rx * 1.1, z.ort[1] - rz * 1.1];
                if !self.frei_fuer(m.id, ort) {
                    return false;
                }
                let (hin, her) = (rx.atan2(rz), (-rx).atan2(-rz));
                // The second try is good enough or not at all.
                let nochmal = matches!(m.plan.front(), Some(Tun::Tu(_, d, _)) if *d > 0.5);
                let schief = |a: f32, b: f32| (a - b).cos() < if nochmal { 0.8 } else { 0.95 };
                let (steht, z) = (schief(m.blick, hin), &mut self.leute[i]);
                if steht || schief(z.blick, her) || abstand(m.ort, ort) > if nochmal { 0.25 } else { 0.1 } {
                    if nochmal {
                        return false;
                    }
                    // First the last step and a look at each other.
                    z.plan = [Tun::Schau(ort), Tun::Tu(Haltung::Stehen, 4., Wirkung::Nichts)].into();
                    let blick = z.ort;
                    for t in [Tun::Tu(Haltung::Stehen, 0.6, Wirkung::Prost(id)), Tun::Schau(blick), Tun::Geh(ort)] {
                        m.plan.insert(1, t);
                    }
                    return true;
                }
                z.plan = VecDeque::from([Tun::Tu(Haltung::Anstossen, 2.65, Wirkung::Nichts), Tun::Tu(Haltung::Trinken, 7., Wirkung::Nichts)]);
                (z.haltung, z.seit) = (Haltung::Anstossen, 0.);
            }
            Wirkung::Nimm(Stelle::Bau(id), w, n) => {
                let Some(b) = self.bau_mut(id) else { return false };
                let n = b.lager.nimm(w, n);
                if n == 0 {
                    return false;
                }
                m.holz = if w == Stamm { b.oberster() } else { 0 };
                m.traegt = Some((w, n));
                if m.haltung == Haltung::Kaufen {
                    self.geschichte.marktkauf += 1;
                }
                if matches!(m.rolle, Rolle::Raeuber(_)) {
                    self.merke_tat(m.id, id, w, n);
                }
            }
            Wirkung::Nimm(Stelle::Ding(id), w, n) => {
                let Some(i) = self.dinge.iter().position(|d| d.id == id && d.ware == w) else { return false };
                let n = n.min(self.dinge[i].menge);
                m.holz = self.dinge[i].holz;
                self.dinge[i].menge -= n;
                if self.dinge[i].menge == 0 {
                    self.dinge.swap_remove(i);
                }
                m.traegt = Some((w, n));
            }
            Wirkung::Gib(s, _, _) => {
                let Some((w, n)) = m.traegt.take() else { return false };
                match s {
                    Stelle::Bau(id) if self.bau(id).is_some_and(|b| b.fertig() || b.fehlt(w) > 0) => {
                        if w == Bier && id == self.heim(m.haushalt) && self.bau(id).unwrap().art == Wohnhaus {
                            self.verbrauche(w, n);
                            self.ausschenken(m.haushalt);
                        } else {
                            let b = self.bau_mut(id).unwrap();
                            b.lager[w] += n;
                            if w == Stamm {
                                b.stapelt(m.holz);
                            }
                        }
                    }
                    _ => {
                        self.lege_hin(m.ort, w, n);
                        if w == Stamm {
                            self.dinge.last_mut().unwrap().holz = m.holz;
                        }
                        return false;
                    }
                }
            }
            Wirkung::Verkauf(id, _, _) => {
                let Some((w, n)) = m.traegt.take() else { return false };
                let rest = n - self.verkaufe(id, w, n);
                if rest > 0 {
                    m.traegt = Some((w, rest));
                }
            }
            Wirkung::Baum(i) => {
                if !self.land.baeume.get(i as usize).is_some_and(|b| self.fall_frei(b.ort, m.blick) || !self.faellbar(b.ort)) {
                    return false;
                }
                let Some(b) = self.land.baeume.get_mut(i as usize).filter(|b| b.gefaellt.is_none()) else { return false };
                (b.gefaellt, b.sturz) = (Some(0.), m.blick);
                b.arbeit = b.muehe();
                self.stuempfe.push(i as usize);
                self.gelaende_neu = true;
            }
            Wirkung::Entasten(i, _) => return self.entastet(i),
            Wirkung::Rezept(id) => {
                let Some((_, ein, aus)) = self.bau(id).and_then(|b| b.rezept()) else { return false };
                let b = self.bau_mut(id).unwrap();
                if ein.iter().any(|(w, n)| b.lager[*w] < *n) {
                    return false;
                }
                b.geschirr -= 0.02;
                for &(w, n) in ein {
                    b.lager[w] -= n;
                }
                for &(w, n) in ein {
                    self.verbrauche(w, n);
                }
                let &[(w, n)] = aus else { unreachable!() };
                self.ertrag(m, id, w, n);
            }
            Wirkung::Spalten(id) => {
                let Some(b) = self.bau_mut(id).filter(|b| b.lager[Stamm] > 0) else { return false };
                b.lager[Stamm] -= 1;
                b.geschirr -= 0.015;
                self.verbrauche(Stamm, 1);
                self.ertrag(m, id, Brennholz, SPALTEN.1);
            }
            Wirkung::Fang(id) => {
                // Through the hole they bite when one waits long enough, in cold open water not always.
                let kalt = self.jahreszeit() == 3 && !self.bau(id).is_some_and(|b| b.loch.contains(&(self.tag() + 1)));
                let n = if kalt && self.zufall.zahl() < LEERER_HAKEN { 0 } else { 1 };
                if let Some(b) = self.bau_mut(id) {
                    b.geschirr -= 0.01 / crate::werk::KORBVOLL as f32;
                    if n > 0 {
                        self.in_den_korb(m, id);
                    }
                }
            }
            Wirkung::Korb(id, was) => self.korb(m, id, was),
            Wirkung::Eisloch(id, i) => {
                let tag = self.tag() + 1;
                if let Some(b) = self.bau_mut(id) {
                    b.loch[i as usize] = tag;
                }
            }
            Wirkung::Brocken(id) => {
                if self.bau(id).is_some_and(Bau::stapel_voll) {
                    return false;
                }
                let Some(was) = self.brocken(id) else { return false };
                let b = self.bau_mut(id).unwrap();
                b.geschirr -= 0.015;
                self.ertrag(m, id, was, 1);
            }
            Wirkung::Setzling(ort) => {
                // Somebody staked out a house here while he was digging.
                if self.bauten.iter().any(|h| h.drin(ort, 3.)) {
                    return false;
                }
                let form = [0, 1, 2, 3, 4][self.zufall.unter(5)];
                let dreh = self.zufall.zwischen(0., 6.28);
                if let Some(b) = self.land.baeume.iter_mut().find(|b| b.gefaellt.is_some() && abstand(b.ort, ort) < 1.) {
                    (b.gefaellt, b.wuchs, b.form) = (None, crate::land::SETZLING, form);
                } else {
                    self.land.baeume.push(crate::Baum { ort, form, dreh, wuchs: crate::land::SETZLING, gefaellt: None, sturz: 0., arbeit: crate::land::laengst() });
                }
            }
            Wirkung::Feld(id) => self.feldarbeit(m, id),
            Wirkung::Schuerfen(a) => self.schuerfen(a),
            Wirkung::Marke(g, k) => self.marke_steht(g, k),
            Wirkung::Rein(id) => {
                m.drin = Some(id);
                m.buendel = false;
            }
            Wirkung::Abendbrot => self.abendbrot(m),
            Wirkung::Zeche => self.bezahlen(m),
            Wirkung::Standgeld(id) => self.standgeld_zahlen(id, m.ort),
            Wirkung::Meister(was) => self.meister_wirkt(m, was),
            Wirkung::Vieh(was) => self.vieh_wirkt(m, was),
            Wirkung::Abladen => self.fuhre_abladen(m),
            Wirkung::Karre(f) => m.fuhre = f,
            Wirkung::Fort => m.fort = true,
            Wirkung::Stoss(z) => self.stoss(m, z),
            Wirkung::Verschnaufen => (m.leben, m.loest) = ((m.leben + crate::gefecht::ATEMPAUSE).min(1.), 0.),
            Wirkung::Beiseite => self.beiseite(m),
            Wirkung::Truhe => self.truhe_auf(m),
            Wirkung::Schultern => self.schultern(m),
            Wirkung::Brand(id) => self.angezuendet(m, id),
            Wirkung::Loeschen(id) => self.geloescht(id),
            Wirkung::Ausbessern(id, legt) => return self.ausgebessert(m, id, legt),
            Wirkung::Beule(d) => self.beule(m, d),
            Wirkung::Beutel(id) => self.beutel_auf(id, m.ort),
            Wirkung::Uebung => {
                m.geuebt = (m.geuebt + 1).min(crate::truppe::GEUEBT);
                m.uebung = self.tag() + 1;
            }
            Wirkung::Zapfen(id) => {
                if let Some(b) = self.bau_mut(id).filter(|b| b.lager[Bier] > 0) {
                    b.lager[Bier] -= 1;
                    self.verbrauche(Bier, 1);
                    self.ausschenken(m.haushalt);
                }
            }
        }
        true
    }

    // Plans

    pub(crate) fn hole(&self, plan: &mut Plan, von: Stelle, ort: Ort, w: Ware, n: u16) {
        if let Stelle::Bau(id) = von
            && let Some(b) = self.bau(id)
        {
            let (o, z) = b.ausgabe(w).filter(|_| b.fertig()).unwrap_or((ort, self.stapel(b, w).map_or(b.ort, |s| s.0)));
            plan.push_back(Tun::Geh(o));
            plan.push_back(Tun::Schau(z));
        } else if let Stelle::Ding(id) = von
            && let Some(d) = self.dinge.iter().find(|d| d.id == id && (d.holz > 0 || d.hoch > 0.))
        {
            // Beside the log and along it, so that it goes up on the right shoulder. A trestle has feet that stand out.
            let r = if d.hoch > 0. { 0.62 } else { 0.41 };
            let neben = |a: f32| [d.ort[0] + r * a.cos(), d.ort[1] - r * a.sin()];
            let w = [d.dreh, d.dreh + std::f32::consts::PI].into_iter().find(|&a| self.karte.frei(neben(a))).unwrap_or(d.dreh);
            let o = neben(w);
            plan.push_back(Tun::Geh(o));
            plan.push_back(Tun::Schau([o[0] + 2. * w.sin(), o[1] + 2. * w.cos()]));
        } else if let Stelle::Ding(id) = von
            && let Some(d) = self.dinge.iter().find(|d| d.id == id && d.ware == Fisch)
        {
            // A basket is lifted from before the feet.
            let vor = |a: f32| [d.ort[0] + 0.48 * a.sin(), d.ort[1] + 0.48 * a.cos()];
            let w = (0..8).map(|k| d.dreh + k as f32 * std::f32::consts::FRAC_PI_4).find(|&a| self.karte.frei(vor(a))).unwrap_or(d.dreh);
            plan.push_back(Tun::Geh(vor(w)));
            plan.push_back(Tun::Schau(d.ort));
        } else {
            // A house may have gone up over it since: from the edge one still reaches it.
            let o = self.legeplatz(ort);
            plan.push_back(Tun::Geh(o));
            if o != ort {
                plan.push_back(Tun::Schau(ort));
            }
        }
        // From the trestle nobody has to bend down.
        let hoch = matches!(von, Stelle::Ding(id) if self.dinge.iter().any(|d| d.id == id && d.hoch > 0.));
        plan.push_back(Tun::Tu(Haltung::Heben, if hoch { 0.6 } else { zeit_fuer(w) }, Wirkung::Nimm(von, w, n)));
    }
    pub(crate) fn bringe(&self, plan: &mut Plan, id: u32, w: Ware, n: u16) {
        let Some(b) = self.bau(id) else { return };
        let (hier, dort) = self.griff(b, w);
        plan.push_back(Tun::Geh(hier));
        plan.push_back(Tun::Schau(dort));
        plan.push_back(Tun::Tu(Haltung::Ablegen, zeit_fuer(w), Wirkung::Gib(Stelle::Bau(id), w, n)));
    }
    pub(crate) fn heimwaerts(&self, m: &Mensch, plan: &mut Plan) {
        let id = self.heim(m.haushalt);
        if m.drin != Some(id) {
            if let Some(b) = self.bau(id) {
                plan.push_back(Tun::Geh(b.tuer()));
                plan.push_back(Tun::Schau(b.ort));
                plan.push_back(Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(id)));
            }
        }
    }
    pub(crate) fn wagen_heim(&self, m: &Mensch) -> Plan {
        let art = if m.fuhre == Fuhre::Ochse { Ochsenstall } else { Karrenschuppen };
        let stall = self.bauten.iter().filter(|b| b.art == art && b.fertig()).min_by_key(|b| (m.arbeit != Some(b.id), abstand(b.ort, m.ort) as i32));
        let mut p = Plan::new();
        if let Some(b) = stall {
            let [vor, hier, blick] = self.stellplatz(b);
            if !m.lose {
                p.extend([Tun::Geh(vor), Tun::Geh(hier), Tun::Schau(blick)]);
            }
            if m.fuhre == Fuhre::Ochse {
                self.ausspannen(m, b, &mut p);
                return p;
            }
        }
        p.push_back(Tun::Tu(Haltung::Stehen, 1.5, Wirkung::Karre(Fuhre::Hand)));
        p
    }
    /// Beside the door of the shed, handles outwards: the approach, the spot, the way one looks there.
    pub fn stellplatz(&self, b: &Bau) -> [Ort; 3] {
        let [x, z] = b.art.plan().mass.map(|d| d / 2.);
        // Spare wheels lean at the cart shed, the cart stops short of them.
        let z = if b.art == Karrenschuppen { z + 0.95 } else { z };
        let platz = |q: f32, r: f32| [b.welt([q, z + 4.6]), b.welt([q, z + r]), b.welt([q, 0.])];
        let seiten = [x - 0.7, 0.7 - x];
        let t = b.tuer();
        if let Some(p) = seiten.map(|q| platz(q, 2.2)).into_iter().find(|p| self.karte.frei(p[0]) && self.karte.sieht(t, p[1]) && self.karte.sieht(p[1], p[0])) {
            return p;
        }
        // A wall or a neighbour stands close in front: what is left on this side of it, and be it the doorstep.
        let eng = [2.2, 1.6, 1.1].into_iter().flat_map(|r| [seiten[0], seiten[1], 0.].map(|q| platz(q, r)));
        let [_, hier, blick] = eng.into_iter().find(|p| self.karte.frei(p[1]) && self.karte.sieht(t, p[1])).unwrap_or([t, t, b.ort]);
        [hier, hier, blick]
    }
    /// With a cart one comes straight up to a door and stops before the step: the cart fits in between, the ox stands clear of porch and benches.
    fn zufahrt(&self, m: &Mensch, p: &mut Plan) {
        if m.fuhre == Fuhre::Hand || m.rolle != Rolle::Dorf {
            return;
        }
        let mut i = 0;
        while i < p.len() {
            if let Tun::Geh(x) = p[i]
                && let Some(b) = self.bauten.iter().find(|b| b.fertig() && !matches!(b.art, Marktplatz | Acker | Weide | Weg) && abstand(b.tuer(), x) < 1.)
            {
                let l = abstand(x, b.ort).max(0.1);
                let vor = |r: f32| [x[0] + (x[0] - b.ort[0]) / l * r, x[1] + (x[1] - b.ort[1]) / l * r];
                // The cart goes ahead of its pusher.
                if let Some(a) = if m.fuhre == Fuhre::Karre { [2.35, 2., 1.6] } else { [1.6; 3] }.map(vor).into_iter().find(|&a| self.karte.frei(a)) {
                    p[i] = Tun::Geh(a);
                }
                if m.fuhre == Fuhre::Ochse
                    && let Some(a) = [7.5, 6., 4.5].map(vor).into_iter().find(|&a| self.karte.frei(a))
                {
                    p.insert(i, Tun::Geh(a));
                    i += 1;
                }
            }
            // Wherever else one stops: not with the cart in the wall.
            if let (&Tun::Geh(x), Fuhre::Karre, false) = (&p[i], m.fuhre, matches!(p.get(i + 1), Some(Tun::Geh(_)))) {
                p[i] = Tun::Geh(self.karrenplatz(x, if let Some(Tun::Schau(z)) = p.get(i + 1) { Some(*z) } else { None }));
            }
            i += 1;
        }
    }
    fn plane(&mut self, m: &mut Mensch) -> Plan {
        let mut p = Plan::new();
        if m.hoch > 0. && self.laube(m.ort).is_none() {
            self.oben_plan(m, &mut p);
            return p;
        }
        match m.rolle {
            Rolle::Haendler(id) => return self.haendler_plan(m, id),
            Rolle::Raeuber(id) => return self.raeuber_plan(m, id),
            Rolle::Fremder => return self.fremder_plan(m),
            Rolle::Dorf => {}
        }
        if self.muhme.is_some() && m.traegt.is_none() && self.zur_muhme(m, &mut p) {
            return p;
        }
        // The horn: the load down, then off. Supper has to wait.
        if self.ist_wache(m) && m.fuhre == Fuhre::Hand && !m.buendel && (self.alarm() || self.im_zug(m) || self.bedroht(m.ort, 16.).is_some()) && self.ans_werk(m, &mut p) {
            return p;
        }
        if let Some((w, n)) = m.traegt {
            // Whatever went wrong, the load goes to a store or stays where it is.
            match self.senke(m.ort, w, n) {
                Some((id, _)) => self.bringe(&mut p, id, w, n),
                None => p.push_back(Tun::Tu(Haltung::Ablegen, 1.2, Wirkung::Gib(Stelle::Ding(0), w, n))),
            }
            return p;
        }
        if m.festlast.is_some() && !self.festgriff(m, &mut p) {
            self.festlast_weg(m, &mut p);
        }
        if !p.is_empty() {
            return p;
        }
        // Cart and ox go back to their shed before supper, not along to the dance.
        if m.fuhre != Fuhre::Hand && (!self.arbeitszeit() || m.krank || self.feiert().is_some()) {
            return self.wagen_heim(m);
        }
        if self.haushalt(m.haushalt).is_some_and(|h| h.koffer) && self.auszug(m, &mut p) {
            m.buendel = true;
            return p;
        }
        // First the bundle has to come off the back.
        if m.buendel && !m.krank {
            self.heimwaerts(m, &mut p);
            return p;
        }
        // Nobody steps out while they are at the door.
        if m.drin.is_some() && !self.ist_wache(m) && self.bleibt_drin(m) {
            p.push_back(Tun::Tu(Haltung::Stehen, 6., Wirkung::Nichts));
            return p;
        }
        if m.krank || m.wund > 0 || self.liegt_im_sterben(m) {
            self.heimwaerts(m, &mut p);
            p.push_back(Tun::Tu(Haltung::Liegen, 60., Wirkung::Nichts));
            return p;
        }
        if self.stand_ab(m, &mut p) || self.fang_plan(m, &mut p) || self.vorfall_plan(m, &mut p) || self.fest_plan(m, &mut p) || self.dank_plan(m, &mut p) {
            return p;
        }
        let h = self.stunde();
        let (auf, _) = self.sonne();
        let wache = self.ist_wache(m);
        if !wache {
            m.posten = None;
        }
        if wache && self.sold_plan(m, &mut p) {
            return p;
        }
        // An order goes before supper.
        if wache && (h < 11. || m.marsch || m.ziel.is_some() || self.bedroht(m.ort, 14.).is_some()) && self.wach_plan(m, &mut p) {
            return p;
        }
        if self.fruehschicht(m, &mut p) {
            return p;
        }
        let laune = (m.id % 7) as f32 * 0.09;
        // Spread the same half hour over individual ticks instead of seven groups.
        let aufbruch = (m.id.wrapping_mul(37) % 244) as f32 * crate::SCHRITT * 24. / crate::TAG;
        let werk = m.arbeit.and_then(|a| self.bau(a)).map(|b| b.art);
        let baeckt = werk == Some(Backstube);
        let morgens = if baeckt { crate::nachtleben::BACKZEIT } else { auf.max(5.6) - if werk == Some(Fischer) { 1. } else { 0. } } + aufbruch + self.weckzeit(m);
        // Whoever sits at the tavern stays a little longer.
        let zecht = m.wer != Wer::Kind
            && (21. ..crate::not::SPERRSTUNDE).contains(&h)
            && self.bauten.iter().any(|b| b.art == Taverne && b.lager[Bier] > 0 && (m.drin == Some(b.id) || abstand(b.tuer(), m.ort) < 7.));
        let nacht = h < morgens || h > if baeckt { 20.6 } else { 21.6 } + laune && !zecht;
        if m.wer != Wer::Kind && h >= morgens {
            if m.tagwerk.tag != self.tag() + 1 {
                m.tagwerk = Tagwerk { tag: self.tag() + 1, ..Default::default() };
            }
            if !m.tagwerk.auf {
                // Tried once: where the garden leaves no spot for it, the day begins all the same.
                m.tagwerk.auf = true;
                if m.drin.is_some() {
                    let b = self.bau(self.heim(m.haushalt)).unwrap();
                    p.push_back(Tun::Geh(b.welt([0., b.art.plan().mass[1] / 2. + 1.9])));
                }
                // Neighbours come out at the same bell: one stretches at once, one after a while, one looks what the weather does.
                let art = (m.id as usize * 7 + self.tag() as usize) % 5;
                p.push_back(Tun::Tu(Haltung::Stehen, 0.3 + art as f32 * 0.7, Wirkung::Nichts));
                p.push_back(if art % 2 == 1 { Tun::Tu(Haltung::Staunen, 2.5, Wirkung::Nichts) } else { Tun::Tu(Haltung::Strecken, 3.7, Wirkung::Nichts) });
                return p;
            }
            if (12. + laune * 0.4..18.).contains(&h) && !m.tagwerk.mittag {
                // Whoever would sit down to it takes a bench, if one is near. The others stand.
                let setzt = m.fuhre == Fuhre::Hand && m.traegt.is_none() && m.drin.is_none() && self.jahreszeit() != 3 && crate::wetter::nass(self.zeit) < 0.1 && m.id % 4 != 0;
                if let Some((o, blick)) = setzt.then(|| self.sitzplatz(m.id, m.ort, BANKNAH)).flatten() {
                    p.extend([Tun::Geh(o), Tun::Schau(blick), Tun::Tu(Haltung::Hinsetzen, 1.85, Wirkung::Nichts)]);
                    p.push_back(Tun::Tu(Haltung::Essen, 16. + laune * 12., Wirkung::Mittag));
                    p.push_back(Tun::Tu(Haltung::Aufstehen, 1.6, Wirkung::Nichts));
                    if !m.tagwerk.pause {
                        p.push_back(Tun::Geh([0, 1].map(|k| o[k] + (blick[k] - o[k]) * 0.2)));
                        p.push_back(Tun::Tu(Haltung::Stehen, 6., Wirkung::Pause));
                    }
                    return p;
                }
                // With rain or snow in the bowl it tastes better against a wall.
                let trocken = if self.regnet() || self.jahreszeit() == 3 { self.dachkante(m, 24.) } else { None }
                    .filter(|_| m.fuhre == Fuhre::Hand && m.traegt.is_none() && m.drin.is_none());
                // On dry ground one eats where somebody eats already.
                let dabei = (trocken.is_none() && !self.regnet() && m.fuhre == Fuhre::Hand && m.traegt.is_none() && m.drin.is_none()).then(|| self.beim_essen(m)).flatten();
                match trocken.or(dabei.map(|(o, bei)| (o, bei, None))) {
                    Some((o, hinaus, wer)) => p.extend([Tun::Geh(o), Tun::Schau(wer.map_or(hinaus, |w| w.1))]),
                    None => p.extend(self.abseits(m).map(Tun::Geh)),
                }
                p.push_back(Tun::Tu(Haltung::Essen, 16. + laune * 12., Wirkung::Mittag));
                if !m.tagwerk.pause {
                    p.push_back(Tun::Tu(Haltung::Stehen, 6., Wirkung::Pause));
                }
                return p;
            }
            if h >= 18.9 && !m.tagwerk.abend {
                self.heimwaerts(m, &mut p);
                p.push_back(Tun::Tu(Haltung::Essen, 30., Wirkung::Abend));
                return p;
            }
            if wache && self.wach_plan(m, &mut p) {
                return p;
            }
        }
        if self.spaetschicht(m, &mut p) || self.am_feuer(m, nacht, &mut p) {
            return p;
        }
        if nacht {
            self.heimwaerts(m, &mut p);
            p.push_back(Tun::Bis(Haltung::Liegen, morgens.rem_euclid(24.)));
            return p;
        }
        if m.wer == Wer::Kind {
            self.kinderplan(m, &mut p);
            return p;
        }
        let frei = m.arbeit.is_none();
        if self.stand_plan(m, &mut p) {
            return p;
        }
        // Everybody has a while off to go to the market.
        // Carters see to the dealers first and buy for themselves in the afternoon.
        let ab = if m.arbeit.and_then(|a| self.bau(a)).is_some_and(|b| matches!(b.art.weise(), Weise::Fuhre)) { 13. } else { 9.2 };
        if self.markttag()
            && m.fuhre == Fuhre::Hand
            && m.tagwerk.markt < if self.markt_trocken() { 3 } else { 2 }
            && (ab + (m.id * 5 % 13) as f32 * if ab > 10. { 0.15 } else { 0.4 }..15.6).contains(&h)
            && self.marktgang(m, &mut p)
        {
            m.tagwerk.markt += if p.iter().any(|t| matches!(t, Tun::Tu(Haltung::Kaufen, ..))) { 2 } else { 1 };
            return p;
        }
        // Whoever hungers or freezes looks after the family first.
        let not = self.haushalt(m.haushalt).is_some_and(|h| h.hunger >= 1. || h.kalt >= 1.);
        // In the afternoon somebody sees to the supper, whatever else there is to do.
        let leer = m.fuhre == Fuhre::Hand && (h >= 14. && self.regal_leer(m.haushalt) || self.ofen_leer(m.haushalt));
        // Before dawn the oven comes first, the errands have time until it is light.
        let ofen = baeckt && h < auf.max(5.6) && m.arbeit.and_then(|a| self.bau(a)).is_some_and(|b| self.hindernis(b).is_none());
        if !ofen && m.fuhre == Fuhre::Hand && self.wort_holen(m, &mut p) {
            return p;
        }
        // Before the others have emptied the barrel, and before the last log is carried.
        if h >= 17. && m.traegt.is_none() && m.fuhre == Fuhre::Hand && self.wort_bier(m) && self.schankplatz(m, &mut p) {
            return p;
        }
        if (frei || not || leer || !self.arbeitszeit()) && !ofen && self.besorgung(m, &mut p) {
            return p;
        }
        if self.arbeitszeit() && !(baeckt && self.ausgebacken()) || h < 12. && h > morgens && !frei {
            if let Some(b) = m.arbeit.and_then(|id| self.bau(id)).cloned() {
                if b.betrieb != Betrieb::Steht && b.heil() && self.tag() >= b.kalt_bis && self.werktag(m, &b, &mut p) {
                    if b.kalt_bis > 0 {
                        self.anlernen(m.id, &b, &mut p);
                    }
                    self.arbeitspause(m, &b, &mut p);
                    return p;
                }
            }
            // Between two harvests there is the yard.
            let am_feld = m.arbeit.and_then(|a| self.bau(a)).is_some_and(|b| matches!(b.art, Acker | Weide));
            if am_feld && m.fuhre == Fuhre::Hand && self.arbeitszeit() && self.hoftag(m, &mut p) {
                return p;
            }
            // No load far and wide: a breather first, then home with the cart.
            if m.fuhre != Fuhre::Hand {
                if self.zufall.zahl() < 0.7 {
                    p.extend(self.abseits(m).map(Tun::Geh));
                    p.push_back(Tun::Tu([Haltung::Stehen, Haltung::Trinken][self.zufall.unter(2)], 7., Wirkung::Nichts));
                    return p;
                }
                return self.wagen_heim(m);
            }
            if self.arbeitszeit() && (self.wagenpflege(m, false, &mut p) || self.helfen(m, &mut p) || self.wagenpflege(m, true, &mut p)) {
                return p;
            }
        }
        if m.fuhre == Fuhre::Hand && self.arbeitszeit() && (self.hoftag(m, &mut p) || self.stubentag(m, &mut p)) {
            return p;
        }
        if frei && h < 12. && self.bauschwung() && self.bauhilfe(m, &mut p) {
            return p;
        }
        // A last load and the last nails before supper, even at dusk.
        if frei && (17. ..18.9).contains(&h) && !self.arbeitszeit() && self.bauhilfe(m, &mut p) {
            return p;
        }
        if !m.tagwerk.arbeit && h >= 8. {
            let b = self.bau(self.heim(m.haushalt)).unwrap();
            p.push_back(Tun::Geh(self.fegeplatz(m.id, b)));
            p.push_back(Tun::Schau(b.tuer()));
            p.push_back(Tun::Tu(Haltung::Fegen, 13., Wirkung::Nichts));
            return p;
        }
        self.musse(m, &mut p);
        p
    }
    /// Fetches food, firewood, tools or cloth for the own house.
    pub(crate) fn besorgung(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        let id = self.heim(m.haushalt);
        let Some(b) = self.bau(id) else { return false };
        // Families in the hall of the castle keep a common shelf.
        let viele = if b.art == Wohnhaus { 1 } else { self.haushalte.iter().filter(|h| h.haus.is_none()).count() as u16 };
        let kommt = |w: Ware| self.kommt(id, w);
        let essen: u16 = b.lager.essen() + Ware::ESSEN.iter().map(|&w| kommt(w)).sum::<u16>();
        let holz = b.lager.waerme() + kommt(Brennholz) + 3 * kommt(Kohle);
        let vorrat = if self.jahreszeit() >= 2 { 5 } else { 3 };
        let mut wunsch: Vec<Ware> = vec![];
        // On market day the basket waits for the stalls, as long as there is supper in the house.
        let wartet = self.markttag() && (6. ..15.).contains(&self.stunde()) && essen >= viele && self.staende.iter().any(|s| s.ware.essbar());
        if essen < 3 * viele && !wartet {
            // What spoils comes first, unless it was on the table twice already.
            let zuletzt = self.haushalt(m.haushalt).and_then(|h| h.speisen.last().copied().filter(|w| w.haltbar().is_none() || h.speisen.iter().rev().nth(1) == Some(w)));
            wunsch.extend(Ware::ESSEN.iter().filter(|w| Some(**w) != zuletzt));
            wunsch.extend(zuletzt);
        }
        if holz < vorrat * viele {
            // A cold hearth cannot wait for the third fish.
            let vorn = if self.ofen_leer(m.haushalt) { 0 } else { wunsch.len() };
            wunsch.splice(vorn..vorn, [Kohle, Brennholz]);
        }
        let hh = self.haushalt(m.haushalt);
        if self.einwohner() >= 60 && hh.is_some_and(|h| h.tuch <= 0.) && b.lager[Tuch] + kommt(Tuch) == 0 {
            wunsch.push(Tuch);
        }
        let von = b.tuer();
        if !wunsch.is_empty()
            && self.staende.iter().any(|s| s.offen(self.zeit) && wunsch.contains(&s.ware) && self.bau(self.marktort()).is_some_and(|b| self.uebrig(b, s.ware) > 0))
            && self.marktgang(m, p)
        {
            return true;
        }
        for w in wunsch {
            if let Some((s, ort, da)) = self.quelle(von, w, 1, Some(id)) {
                let n = da.min(w.last()).min(if w.essbar() { (3 * viele - essen).min(3) } else { 4 });
                self.hole(p, s, ort, w, n);
                self.bringe(p, id, w, n);
                return true;
            }
        }
        false
    }
    /// A day at the own workplace.
    pub(crate) fn werktag(&mut self, m: &mut Mensch, b: &Bau, p: &mut Plan) -> bool {
        let id = b.id;
        if b.kirche.is_some() {
            return self.kirchentag(m, b, p);
        }
        // A new tool when the old one is done. The smith makes his own as he goes: sent for one, he would do nothing else.
        let stumpf = self.stumpf(b);
        if stumpf {
            if b.lager[Werkzeug] > 0 {
                // It lies there, so one goes there for it.
                if !b.drin(m.ort, 3.) {
                    p.push_back(Tun::Geh(b.tuer()));
                    p.push_back(Tun::Tu(Haltung::Heben, 1.2, Wirkung::Nichts));
                    return true;
                }
                let x = self.bau_mut(id).unwrap();
                x.lager[Werkzeug] -= 1;
                x.geschirr = 1.;
                self.verbrauche(Werkzeug, 1);
            } else if let Some(heim) = self.bau(self.heim(m.haushalt)).filter(|h| h.art == Wohnhaus && self.uebrig(h, Werkzeug) > 0 && self.kommt(id, Werkzeug) == 0) {
                self.hole(p, Stelle::Bau(heim.id), heim.tuer(), Werkzeug, 1);
                self.bringe(p, id, Werkzeug, 1);
                return true;
            } else if let Some((s, ort, _)) = self.quelle(b.ort, Werkzeug, 1, Some(id)).filter(|_| self.kommt(id, Werkzeug) == 0) {
                self.hole(p, s, ort, Werkzeug, 1);
                self.bringe(p, id, Werkzeug, 1);
                return true;
            }
        }
        let zaeh = self.bremst(b) * if self.haushalt(m.haushalt).is_some_and(|h| h.hunger >= 1. || h.kalt >= 1.) { ELEND } else { 1. };
        let platz = |q: Ort| b.welt(q);
        if matches!(b.art.weise(), Weise::Fuhre) {
            return self.fuhrwerk(m, b, p);
        }
        if b.stapel_voll() {
            return false;
        }
        // Full shelves go to the store first.
        let voll = b.art.platz() / 2;
        if let Some((w, n)) = Ware::ALLE
            .into_iter()
            .filter(|&w| b.lager[w] >= voll.max(w.last()) && (w != Werkzeug || b.art == Schmiede))
            .filter(|&w| self.abgabe(b, w))
            .map(|w| (w, self.uebrig(b, w)))
            .find(|x| x.1 >= voll.max(x.0.last()))
        {
            if let Some((z, _)) = self.senke(b.ort, w, w.last()) {
                self.hole(p, Stelle::Bau(id), b.tuer(), w, n.min(w.last()));
                self.bringe(p, z, w, n.min(w.last()));
                return true;
            }
        }
        // Even after the last tree falls the cutter can split stored trunks.
        let mut kahl = false;
        if b.art == Holzfaeller && self.naechster_baum(b.revier, b.ort).is_none() {
            if let Some(o) = self.waldrand(b.ort) {
                self.bau_mut(id).unwrap().revier = o;
            } else {
                kahl = true;
            }
        }
        if !kahl
            && !matches!(b.art.weise(), Weise::Acker | Weise::Weide | Weise::Ausschank | Weise::Herberge)
            && let Some(lage) = self.hindernis(b)
        {
            return matches!(lage, Lage::Fehlt(Korn | Mehl)) && self.erntegang(m, b, p);
        }
        match b.art.weise() {
            Weise::Werk(..) => {
                let (dauer, ein, _) = b.rezept().unwrap();
                for &(w, n) in ein {
                    if b.lager[w] >= n {
                        continue;
                    }
                    if self.saege_wartet(b) {
                        return false;
                    }
                    let Some((s, ort, da)) = self.quelle(b.ort, w, 1, Some(id)) else { return false };
                    let n = da.min(w.last().max(n)).min(b.frei().max(1));
                    self.hole(p, s, ort, w, n);
                    self.bringe(p, id, w, n);
                    return true;
                }
                // Good water at hand: dough and mash need no second start.
                let zaeh = if matches!(b.art, Backstube | Braukeller) && self.hat(Brunnenhaus) { zaeh * AM_BRUNNEN } else { zaeh };
                if let Some((o, z)) = b.werk() {
                    if !self.frei_fuer(m.id, o) {
                        return false;
                    }
                    if !matches!(b.art, Braukeller | Saege) {
                        self.hinein(m, b, p);
                        p.push_back(Tun::Geh(o));
                        p.push_back(Tun::Schau(z));
                    }
                } else if b.art != Muehle {
                    p.push_back(Tun::Geh(b.tuer()));
                    p.push_back(Tun::Schau(b.ort));
                    p.push_back(Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(id)));
                }
                p.extend(b.griffe(dauer, zaeh, Wirkung::Rezept(id)));
            }
            Weise::Wald => {
                // In the warm half of the year a house that waits for its trunks goes before the woodpile, most of all in the first days.
                let vorrat = self.haushalte.len() as u32 * if self.tag() < 4 { 1 } else { 3 };
                let bau_wartet = self.jahreszeit() < 2 && self.bestand(Brennholz) >= vorrat && self.am_bau_fehlt(Stamm) > 0;
                let holz_fehlt = self.bestand(Brennholz) < self.ziel(Brennholz) && !bau_wartet;
                let stamm_fehlt = self.bestand(Stamm) < self.ziel(Stamm);
                // With trunks to spare in the store nobody goes to the wood first, nor while the woodpile is low.
                // Then one splits while the other brings the next trunk. Not in spring: the first farm waits for its trunks, and
                // a field sown a day late feeds nobody in winter.
                let knapp = self.holz_knapp();
                if (kahl || !stamm_fehlt || knapp) && holz_fehlt && b.lager[Stamm] + self.kommt(id, Stamm) < 1 + knapp as u16 && b.frei() >= 4 {
                    if let Some((s, ort, _)) = self.quelle(b.ort, Stamm, 1, Some(id)) {
                        self.hole(p, s, ort, Stamm, 1);
                        self.bringe(p, id, Stamm, 1);
                        return true;
                    }
                }
                if holz_fehlt && self.uebrig(b, Stamm) > 0 && b.frei() >= 4 && (kahl || knapp || m.id % 2 == 0 || b.lager[Stamm] > 1 || !stamm_fehlt) {
                    let (o, z) = b.werk().unwrap();
                    if !self.frei_fuer(m.id, o) {
                        return false;
                    }
                    p.push_back(Tun::Geh(o));
                    p.push_back(Tun::Schau(z));
                    p.push_back(Tun::Tu(Haltung::Hacken, SPALTEN.0 * zaeh, Wirkung::Spalten(id)));
                    return true;
                }
                // Trunks that already lie there are fetched before another tree falls.
                let liegt = self
                    .dinge
                    .iter()
                    .filter(|d| d.ware == Stamm && d.menge > d.verplant)
                    .min_by(|x, y| abstand(x.ort, m.ort).total_cmp(&abstand(y.ort, m.ort)))
                    // From a far wood others carry, and the axe goes on.
                    .filter(|d| !(self.weit_im_wald(d.ort) && self.ruecker(m.id) && self.dinge.iter().filter(|x| x.ware == Stamm && x.menge > x.verplant).count() < 5));
                if let Some(d) = liegt {
                    let (did, dort) = (d.id, d.ort);
                    let hier = holz_fehlt && b.lager[Stamm] + self.kommt(id, Stamm) < 3;
                    let ziel = if hier {
                        Some(id)
                    } else if let Some(h) = self.holzplatz(dort) {
                        self.stapel_platz(h).then_some(h.id)
                    } else {
                        self.senke(dort, Stamm, 1).map(|s| s.0)
                    };
                    let Some(ziel) = ziel else { return false };
                    self.hole(p, Stelle::Ding(did), dort, Stamm, 1);
                    self.bringe(p, ziel, Stamm, 1);
                    return true;
                }
                let Some(i) = self.naechster_baum(b.revier, m.ort) else { return false };
                return self.faelle(m, i, FAELLEN * zaeh / 1.15, p);
            }
            Weise::Pflanzen => {
                let ziel = self
                    .land
                    .baeume
                    .iter()
                    .filter(|t| {
                        t.gefaellt.is_some_and(|g| g > 20.)
                            && abstand(t.ort, b.revier) < crate::bauen::REVIER
                            && !self.bauten.iter().any(|h| h.drin(t.ort, 3.))
                            && !self.land.am_bach(t.ort, 0.9)
                    })
                    .map(|t| t.ort)
                    .min_by(|x, y| abstand(*x, m.ort).total_cmp(&abstand(*y, m.ort)));
                // Nothing to replant: a few tries for an open spot, otherwise there is other work.
                let ort = ziel.or_else(|| {
                    (0..12).find_map(|_| {
                        let (w, r) = (self.zufall.zwischen(0., 6.28), self.zufall.zwischen(2., 30.));
                        let o = [b.revier[0] + r * w.sin(), b.revier[1] + r * w.cos()];
                        let eng = self.land.baeume.iter().any(|t| abstand(t.ort, o) < 3.)
                            || self.bauten.iter().any(|h| h.drin(o, 4.))
                            || self.land.am_bach(o, 0.9)
                            || self.an_der_kapelle(o, 3.);
                        (!eng && self.karte.frei(o) && self.land.pfad[crate::Land::feld(o).unwrap()] <= 0.15).then_some(o)
                    })
                });
                let Some(ort) = ort else { return false };
                // On the way past the nursery the beds are weeded and what is big enough comes along.
                let (beet, sieht) = crate::werk::BAUMSCHULE;
                if abstand(m.ort, platz(beet)) < 12. && self.frei_fuer(m.id, platz(beet)) {
                    // Round the beds or between them, not across.
                    let um = [platz([0.05, -0.7]), platz([0.05, 2.2])];
                    let hinten = |o: Ort| abstand(o, um[0]) < abstand(o, um[1]);
                    p.extend(um.into_iter().filter(|_| hinten(m.ort)).map(Tun::Geh));
                    p.extend([Tun::Geh(platz(beet)), Tun::Schau(platz(sieht)), Tun::Tu(Haltung::Jaeten, 7., Wirkung::Werkt(id))]);
                    p.extend(um.into_iter().rev().filter(|_| hinten(ort)).map(Tun::Geh));
                }
                p.push_back(Tun::Geh([ort[0] + 0.7, ort[1]]));
                p.push_back(Tun::Schau(ort));
                p.push_back(Tun::Tu(Haltung::Graben, 12. * zaeh, Wirkung::Werkt(id)));
                p.push_back(Tun::Tu(Haltung::Setzen, 6., Wirkung::Setzling(ort)));
            }
            Weise::Angeln => {
                let Some(i) = (0..2).find(|&i| self.frei_fuer(m.id, platz([ANGLER[i], 3.151]))) else { return false };
                let x = ANGLER[i];
                self.leerer_korb(b, p);
                p.push_back(Tun::Geh(platz([x, 3.151])));
                let loch = b.eisloch(i);
                let eis = self.eis_haelt(loch, 90.);
                if eis && b.loch[i] != self.tag() + 1 {
                    // Overnight it has frozen over: down onto the ice and open it again.
                    p.push_back(Tun::Eis(platz([x, 4.5]), Haltung::Gehen));
                    p.push_back(Tun::Schau(loch));
                    p.push_back(Tun::Tu(Haltung::Eishacken, 12.8 * zaeh, Wirkung::Eisloch(id, i as u8)));
                    p.push_back(Tun::Eis(platz([x, 3.151]), Haltung::Gehen));
                }
                p.push_back(Tun::Schau(platz([x, 12.])));
                let geduld = match eis {
                    false => 1.,
                    true if self.eisfeuer().is_empty() => WINTERGEDULD,
                    // They come to see what is burning up there.
                    true => crate::winterfrage::LICHT,
                };
                p.push_back(Tun::Tu(Haltung::Angeln, (ANGELN[0] + ANGELN[1] * self.zufall.zahl()) * zaeh * geduld / crate::werk::KORBVOLL as f32 - 2.5, Wirkung::Nichts));
                p.push_back(Tun::Tu(Haltung::Fang, 2.5, Wirkung::Fang(id)));
            }
            Weise::Bruch => {
                let Some((o, z)) = crate::werk::BRUCHPLATZ.into_iter().find(|&(a, _)| self.frei_fuer(m.id, platz(a))) else { return false };
                p.extend([Tun::Geh(platz(o)), Tun::Schau(platz(z))]);
                p.extend(b.griffe(BRECHEN, zaeh, Wirkung::Brocken(id)));
            }
            Weise::Stollen => {
                p.extend(b.griffe(SCHUERFEN, zaeh, Wirkung::Brocken(id)));
                let [erste, zweite] = crate::werk::HALDE;
                if !self.frei_fuer(m.id, platz(erste.0)) {
                    for t in p.iter_mut() {
                        match t {
                            Tun::Geh(o) if *o == platz(erste.0) => *o = platz(zweite.0),
                            Tun::Schau(o) if *o == platz(erste.1) => *o = platz(zweite.1),
                            _ => {}
                        }
                    }
                }
            }
            Weise::Acker | Weise::Weide => return self.feldtag(m, b, p),
            Weise::Herberge => return self.herbergsarbeit(m, b, p),
            Weise::Ausschank => {
                if b.lager[Bier] + self.kommt(id, Bier) < 6 {
                    if let Some((s, ort, _)) = self.quelle(b.ort, Bier, 1, Some(id)) {
                        self.hole(p, s, ort, Bier, 1);
                        self.bringe(p, id, Bier, 1);
                        return true;
                    }
                }
                // With beer enough she sweeps before the door, if she is there anyway. Otherwise others need her more.
                let (steht, sieht) = crate::werk::SCHWELLE;
                if abstand(m.ort, platz(steht)) > 15. || self.zufall.zahl() > 0.4 || !self.frei_fuer(m.id, platz(steht)) {
                    return false;
                }
                p.extend([Tun::Geh(platz(steht)), Tun::Schau(platz(sieht)), Tun::Tu(Haltung::Fegen, 14., Wirkung::Werkt(id))]);
            }
            _ => return false,
        }
        true
    }
    /// Past the furniture to the place of work, as far as it is still ahead.
    fn hinein(&self, m: &Mensch, b: &Bau, p: &mut Plan) {
        let Some((o, _)) = b.werk() else { return };
        let weit = abstand(m.ort, o);
        p.extend(b.art.gang().0.iter().map(|&q| b.welt(q)).filter(|&q| abstand(q, o) < weit).map(Tun::Geh));
    }
    pub(crate) fn naechster_baum(&self, revier: Ort, von: Ort) -> Option<usize> {
        let mut beste = None;
        let mut weit = f32::INFINITY;
        for (i, b) in self.land.baeume.iter().enumerate() {
            if (b.reif() || b.liegt()) && (b.ort[0] - revier[0]).abs() < crate::bauen::REVIER && abstand(b.ort, revier) < crate::bauen::REVIER {
                // One that lies there already is finished first.
                let d = abstand(b.ort, von) - if b.liegt() { 100. } else { 0. };
                if d < weit && self.land.gebiete[self.land.gebiet(b.ort)].eigen && !self.belegt(i as u32) && (b.liegt() || self.faellbar(b.ort)) {
                    beste = Some(i);
                    weit = d;
                }
            }
        }
        beste
    }
    pub(crate) fn belegt(&self, baum: u32) -> bool {
        self.leute.iter().any(|m| {
            m.haltung != Haltung::Tot && m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Baum(i) | Wirkung::Entasten(i, _) | Wirkung::Festtanne(i)) if *i == baum))
        })
    }
    /// Idle hands carry, build and clear away.
    fn bauhilfe(&mut self, m: &mut Mensch, p: &mut Plan) -> bool {
        // What was battered in the night comes first, before the next one knocks.
        if self.flicken(m, p) || self.ausbessern(m, p) || self.wrack_plan(m, p) || !self.alarm() && (6. ..18.5).contains(&self.stunde()) && self.beutel_plan(p) {
            return true;
        }
        // Before a house goes, its fences and sheds are cleared.
        if self.bauten.iter().any(|b| b.abriss && b.hof_steht > 0) && self.hof_plan(m, p, None) {
            return true;
        }
        // Building sites, the oldest first; of a long wall only a few pieces at a time.
        let zuerst = self.zuerst.and_then(|id| self.bauten.iter().find(|b| b.id == id)).filter(|b| !b.fertig());
        let haus = self.bauten.iter().filter(|b| !b.fertig() && Some(b.id) != self.zuerst && !b.art.wehr() && (b.kirche.is_none() || b.abriss));
        let wehr = self.bauten.iter().filter(|b| b.wehr.is_some() && !b.fertig() && Some(b.id) != self.zuerst).take(crate::ring::ZUGLEICH);
        // One site nobody gets to must not hold up all the others.
        // The church has its own people; the others only carry for it, and last of all. Taking one down is everybody's work.
        let kirche = self.kirche().filter(|b| b.kirche_baut() && Some(b.id) != self.zuerst);
        for b in zuerst.into_iter().chain(haus).chain(wehr).chain(kirche).filter(|b| self.erreichbar(b)) {
            if b.abriss {
                if b.fortschritt > 0. {
                    if self.baue(m, b, p, Wirkung::Abtragen(b.id)) {
                        return true;
                    }
                    continue;
                }
                // No store has room for it: the other sites go on all the same.
                if let Some((w, n)) = b.lager.paare().map(|(w, _)| (w, self.uebrig(b, w))).find(|x| x.1 > 0)
                    && self.schaffe(m, Stelle::Bau(b.id), b.tuer(), w, n, None, p)
                {
                    return true;
                }
                continue;
            }
            // Trees on the plot come down first and become part of the house. Meanwhile the others bring the rest.
            let baeume: Vec<usize> = self.zu_roden(b).collect();
            if baeume.iter().any(|&i| !self.belegt(i as u32) && self.faelle(m, i, 24., p)) {
                return true;
            }
            let bauer = self.leute.iter().filter(|x| x.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Bauen(i)) if *i == b.id))).count();
            // Even a fraction of a stroke needs one builder to finish it.
            let bereit = baeume.is_empty() && b.fortschritt < b.deckel() - if bauer == 0 { 0. } else { 1e-3 };
            // Nobody carries trunks to where they still stand.
            let steht: u16 = baeume.iter().map(|&i| self.land.baeume[i].stamm()).sum();
            for &(w, _) in b.posten().iter() {
                let fehlt = b.fehlt(w).saturating_sub(self.kommt(b.id, w) + if w == Stamm { steht } else { 0 });
                if fehlt == 0 || bereit && bauer == 0 || self.mauer_wartet(b, w) {
                    continue;
                }
                if let Some((s, ort, da)) = self.quelle(b.ort, w, 1, Some(b.id)) {
                    let n = da.min(fehlt).min(w.last());
                    self.hole(p, s, ort, w, n);
                    self.bringe(p, b.id, w, n);
                    return true;
                }
            }
            if let Some(d) = b.dach.as_ref().filter(|d| d.offen(b.fortschritt)) {
                let oben = |x: &Mensch| x.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Decken(i)) if *i == b.id));
                if bereit && !self.leute.iter().any(oben) {
                    p.push_back(Tun::Geh(d.fuss));
                    p.push_back(Tun::Schau(d.blick));
                    p.push_back(Tun::Tu(Haltung::Steigen, d.hoch / crate::bauen::STEIGT, Wirkung::Nichts));
                    p.push_back(Tun::Tu(Haltung::Decken, 75., Wirkung::Decken(b.id)));
                    p.push_back(Tun::Tu(Haltung::Absteigen, d.hoch / crate::bauen::KLETTERT, Wirkung::Nichts));
                    return true;
                }
                continue;
            }
            if b.kirche.is_none() && bereit && bauer < b.bauplaetze() && self.baue(m, b, p, Wirkung::Bauen(b.id)) {
                return true;
            }
        }
        self.notschlag(m, p) || self.verwaister_stamm(m, p)
    }
    /// A tree that was felled and then left lying: whoever has nothing to do cuts it up.
    fn verwaister_stamm(&self, m: &Mensch, p: &mut Plan) -> bool {
        let i = self.stuempfe.iter().copied().filter(|&i| self.land.baeume[i].liegt() && self.land.baeume[i].gefaellt > Some(90.) && !self.belegt(i as u32)).min();
        i.is_some_and(|i| self.faelle(m, i, 0., p))
    }
    /// The last trunk is gone, a site waits for one, and no woodcutter is there to help:
    /// then somebody takes the old axe and fells a single tree, slowly. No village is ever stuck.
    fn notschlag(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        // Looking for a tree is dear: everybody gets a turn now and then, not at every thought.
        if !(self.zeit as u32 / 8 + m.id).is_multiple_of(6) {
            return false;
        }
        let axt = |b: &Bau| b.art == Holzfaeller && b.fertig() && b.betrieb != Betrieb::Steht && self.haende(b.id) > 0;
        if self.bauten.iter().any(axt) || self.leute.iter().any(|x| x.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Baum(_) | Wirkung::Entasten(..))))) {
            return false;
        }
        // Boards count as well, as long as a saw waits for the trunk.
        let saege = self.bestand(Bretter) == 0 && self.bauten.iter().any(|b| b.art == Saege && b.fertig());
        let Some(ort) = self.bauten.iter().find(|b| !b.fertig() && !b.abriss && (b.fehlt(Stamm) > 0 || saege && b.fehlt(Bretter) > 0)).map(|b| b.ort) else { return false };
        if self.quelle(ort, Stamm, 1, None).is_some() || self.leute.iter().any(|x| matches!(x.traegt, Some((Stamm, _)))) {
            return false;
        }
        let baum = self.naechster_baum(ort, m.ort).or_else(|| self.waldrand(ort).and_then(|o| self.naechster_baum(o, m.ort)));
        baum.is_some_and(|i| self.faelle(m, i, 60., p))
    }
    fn helfen(&mut self, m: &mut Mensch, p: &mut Plan) -> bool {
        // The dealers leave in the evening, the building site stays.
        if self.vorfall_traegt(p)
            || self.fest_traegt(p)
            || self.auftrag_traegt(p)
            || self.markt_plan(Ware::last, true, p)
            || self.stand_fuellen(p)
            || self.holzruecken(m, Stamm.last(), p)
            || self.bauhilfe(m, p)
            || self.schuerfer_plan(m, p)
        {
            return true;
        }
        // Garden work in its season.
        let heim = self.haushalt(m.haushalt).and_then(|h| h.haus);
        if self.garten_plan(m, p) {
            return true;
        }
        // Workshops that wait for something.
        for b in self.bauten.iter().filter(|b| b.fertig() && b.betrieb != Betrieb::Steht) {
            let Some((_, ein, aus)) = b.rezept() else { continue };
            if !b.heil()
                || self.tag() < b.kalt_bis
                || self.haende(b.id) == 0
                || self.saege_wartet(b)
                || b.betrieb == Betrieb::Bedarf && self.bestand(aus[0].0) >= self.ziel(aus[0].0)
            {
                continue;
            }
            // What is on its way takes its place already, and one round of goods must still fit.
            let platz = b.frei() > self.kommt_alles(b.id) + aus[0].1.max(4);
            for &(w, n) in ein.iter().filter(|_| platz) {
                if b.lager[w] + self.kommt(b.id, w) < n * 2 + 1 {
                    if let Some((s, ort, da)) = self.quelle(b.ort, w, 1, Some(b.id)) {
                        let k = da.min(w.last());
                        let id = b.id;
                        self.hole(p, s, ort, w, k);
                        self.bringe(p, id, w, k);
                        return true;
                    }
                }
            }
        }
        // Finished goods and trunks in the wood.
        let mut gut: Option<(f32, Stelle, Ort, Ware, u16)> = None;
        for b in self.bauten.iter().filter(|b| b.fertig() && !b.art.lager()) {
            for (w, _) in b.lager.paare() {
                if !self.abgabe(b, w) {
                    continue;
                }
                let n = self.uebrig(b, w);
                if n == 0 || n < w.last() && b.ruhe < 60. && !w.essbar() || !self.handlast(b, w, n) {
                    continue;
                }
                let d = abstand(b.ort, m.ort) - n as f32 * 3.;
                if gut.is_none_or(|g| d < g.0) {
                    gut = Some((d, Stelle::Bau(b.id), b.tuer(), w, n));
                }
            }
        }
        for d in self.dinge.iter().filter(|d| d.menge > d.verplant) {
            let l = abstand(d.ort, m.ort);
            if gut.is_none_or(|g| l < g.0) {
                gut = Some((l, Stelle::Ding(d.id), d.ort, d.ware, d.menge - d.verplant));
            }
        }
        if let Some((_, s, ort, w, n)) = gut {
            return self.schaffe(m, s, ort, w, n, None, p);
        }
        // Fences and the garden bed are for idle hands, one's own yard first.
        heim.is_some() && self.hof_plan(m, p, heim) || self.hof_plan(m, p, None)
    }
    /// From somewhere to the nearest store.
    pub(crate) fn schaffe(&self, _m: &Mensch, s: Stelle, ort: Ort, w: Ware, da: u16, last: Option<u16>, p: &mut Plan) -> bool {
        let n = da.min(last.unwrap_or(w.last()));
        let platz = if matches!(s, Stelle::Ding(_)) && w == Stamm { self.holzplatz(ort) } else { None };
        let ziel = if let Some(b) = platz { self.stapel_platz(b).then_some(b.id) } else { self.senke(ort, w, n).map(|s| s.0) };
        let Some(id) = ziel else { return false };
        self.hole(p, s, ort, w, n);
        self.bringe(p, id, w, n);
        true
    }
    pub(crate) fn baue(&self, m: &Mensch, b: &Bau, p: &mut Plan, was: Wirkung) -> bool {
        if b.art == Weg {
            return self.pflastere(m, b, p, was);
        }
        // Dig at the edge; beams are cut on trestles beside it, never under the scaffold behind the house.
        let graben = b.fortschritt < 0.14 && !b.abriss;
        let weg = if graben { 0.55 } else { 1.2 };
        let geruest = !graben && !b.art.offen() && b.art.plan().mass.iter().product::<f32>() >= 60.;
        let [x, z] = b.mass().map(|d| d / 2.);
        let frei = self.umkreis(m.id, b.ort, x.hypot(z) + weg);
        let mut plaetze: Vec<(Ort, Ort)> = [-0.62, 0., 0.62]
            .into_iter()
            .flat_map(|q| [([x + weg, q * z], [x, q * z]), ([-x - weg, q * z], [-x, q * z]), ([q * x, z + weg], [q * x, z]), ([q * x, -z - weg], [q * x, -z])])
            .filter(|(o, _)| !geruest || o[1] > -z)
            .map(|(o, z)| (b.welt(o), b.welt(z)))
            .collect();
        // A stage is built from the bank.
        if plaetze.iter().any(|p| !self.land.nass(p.0)) {
            plaetze.retain(|p| !self.land.nass(p.0));
        }
        // At the end of a piece of wall stands the next one: whoever works in there comes out on the wrong side.
        if plaetze.iter().any(|p| self.karte.frei(p.0)) {
            plaetze.retain(|p| self.karte.frei(p.0));
        }
        let Some((steht, ziel)) = plaetze
            .into_iter()
            .filter(|&(o, _)| abstand(m.ort, o) > 1. && frei(o))
            .min_by(|a, b| (!self.karte.gut(a.0), abstand(m.ort, a.0)).partial_cmp(&(!self.karte.gut(b.0), abstand(m.ort, b.0))).unwrap())
        else {
            return false;
        };
        p.push_back(Tun::Geh(steht));
        p.push_back(Tun::Schau(ziel));
        p.push_back(Tun::Tu(if graben { Haltung::Graben } else { Haltung::Haemmern }, 14. + (m.id % 9) as f32, was));
        true
    }
    /// At the end of the road that grows: one on the knees sets the stones, one with the spade makes the bed for them.
    fn pflastere(&self, m: &Mensch, b: &Bau, p: &mut Plan, was: Wirkung) -> bool {
        let da = |x: &Mensch| x.id != m.id && x.plan.iter().any(|t| matches!(t, Tun::Tu(h, _, Wirkung::Bauen(i) | Wirkung::Abtragen(i)) if *i == b.id && *h == Haltung::Pflastern));
        let kniet = b.decke == crate::Decke::Pflaster && !b.abriss && !self.leute.iter().any(da);
        let (o, d) = b.front();
        let (s, c) = d.sin_cos();
        let frei = self.umkreis(m.id, o, 3.);
        let vor = if kniet {
            -0.35
        } else if b.abriss {
            -0.9
        } else {
            1.5
        };
        let seite = if m.id % 2 == 0 { 0.7 } else { -0.7 };
        let platz = [seite, 0., -seite, 1.3 * seite].map(|q| [o[0] + s * vor + c * q, o[1] + c * vor - s * q]);
        let Some(steht) = platz.into_iter().find(|&q| frei(q)) else { return false };
        // Along the road, the spade towards the bed.
        let blick = if kniet {
            1.
        } else if b.abriss {
            1.
        } else {
            -1.
        };
        p.push_back(Tun::Geh(steht));
        p.push_back(Tun::Schau([steht[0] + 2. * blick * s, steht[1] + 2. * blick * c]));
        p.push_back(Tun::Tu(if kniet { Haltung::Pflastern } else { Haltung::Graben }, 12. + (m.id % 5) as f32, was));
        true
    }
    /// Cart and ox: many loads of the same good at once.
    fn fuhrwerk(&self, m: &Mensch, b: &Bau, p: &mut Plan) -> bool {
        let ochse = b.art == Ochsenstall;
        let soll = if ochse { Fuhre::Ochse } else { Fuhre::Karre };
        if m.fuhre == soll && !m.lose {
            return self.ladung(m, ochse, p);
        }
        // Nobody harnesses an ox to stand about with it.
        let da = self.ladung(m, ochse, &mut Plan::new());
        if da && ochse {
            self.anspannen(m, b, p);
        } else if da {
            let [_, hier, blick] = self.stellplatz(b);
            p.extend([Tun::Geh(hier), Tun::Schau(blick), Tun::Tu(Haltung::Stehen, 2.5, Wirkung::Karre(soll))]);
        }
        da
    }
    fn ladung(&self, m: &Mensch, ochse: bool, p: &mut Plan) -> bool {
        let last = |w: Ware| fuhrlast(w, ochse);
        // On market day to the dealers and back with what was bought, before anything that can wait until tomorrow.
        if self.markt_plan(last, false, p) {
            return true;
        }
        if self.holzruecken(m, last(Stamm), p) {
            return true;
        }
        let da = |d: &&crate::Ding| d.menge.saturating_sub(d.verplant);
        if let Some(d) = self.dinge.iter().filter(|d| d.ware != Stamm && da(d) >= 2 * d.ware.last()).min_by(|a, b| abstand(a.ort, m.ort).total_cmp(&abstand(b.ort, m.ort)))
            && self.schaffe(m, Stelle::Ding(d.id), d.ort, d.ware, da(&d), Some(last(d.ware)), p)
        {
            return true;
        }
        // Sites with a big gap, then the fullest workshop.
        let kirche = |s: &&Bau| s.kirche.is_some();
        for s in self.bauten.iter().filter(|s| !kirche(s)).chain(self.bauten.iter().filter(kirche)).filter(|s| !s.fertig() && !s.abriss && self.erreichbar(s)) {
            for &(w, _) in s.posten().iter() {
                let fehlt = s.fehlt(w).saturating_sub(self.kommt(s.id, w));
                if fehlt < 2 || self.mauer_wartet(s, w) {
                    continue;
                }
                if let Some((q, ort, da)) = self.quelle(s.ort, w, 2, Some(s.id)) {
                    let n = da.min(fehlt).min(last(w));
                    let id = s.id;
                    self.hole(p, q, ort, w, n);
                    self.bringe(p, id, w, n);
                    return true;
                }
            }
        }
        let gut = self
            .bauten
            .iter()
            .filter(|s| s.fertig() && !s.art.lager())
            .flat_map(|s| s.lager.paare().map(move |(w, _)| (s, w)))
            .filter(|(s, w)| self.abgabe(s, *w))
            .map(|(s, w)| (self.uebrig(s, w), s.id, s.tuer(), w))
            .filter(|x| x.0 >= 2 || x.0 == 1 && matches!(x.3, Stein | Stamm))
            .max_by_key(|x| (matches!(x.3, Stein | Stamm), x.0));
        let Some((n, id, ort, w)) = gut else { return false };
        // Reserve the cart's space. Only what has actually arrived by pickup time is loaded.
        let n = if matches!(w, Stein | Stamm) && self.bau(id).is_some_and(|b| b.lager[w] == n) { last(w) } else { n };
        self.schaffe(m, Stelle::Bau(id), ort, w, n, Some(last(w)), p)
    }
    /// A firm road leads to the square: one goes once more, and stays longer.
    pub fn markt_trocken(&self) -> bool {
        let Some(b) = self.bauten.iter().find(|b| b.art == Marktplatz && b.fertig()) else { return false };
        (0..32).any(|k| {
            let w = k as f32 * std::f32::consts::TAU / 32.;
            self.land.fest([b.ort[0] + 9.8 * w.sin(), b.ort[1] + 9.8 * w.cos()]) > 0
        })
    }
    /// Along to one of the stalls for a look and a word.
    fn marktgang(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        let id = self.heim(m.haushalt);
        let Some(heim) = self.bau(id) else { return false };
        let markt = self.marktort();
        let viele = if heim.art == Wohnhaus { 1 } else { self.haushalte.iter().filter(|h| h.haus.is_none()).count() as u16 };
        let essen = heim.lager.essen() + Ware::ESSEN.iter().map(|&w| self.kommt(id, w)).sum::<u16>();
        let braucht = |w: Ware| {
            let hh = self.haushalt(m.haushalt);
            match w {
                Bier => heim.art == Wohnhaus && hh.is_some_and(|h| h.bier < 0.8) && self.kommt(id, Bier) == 0,
                Tuch => heim.art == Wohnhaus && hh.is_some_and(|h| h.tuch < 0.4) && heim.lager[Tuch] + self.kommt(id, Tuch) == 0,
                Werkzeug => {
                    heim.art == Wohnhaus
                        && heim.lager[Werkzeug] + self.kommt(id, Werkzeug) == 0
                        && self
                            .leute
                            .iter()
                            .chain([m])
                            .any(|x| x.haushalt == m.haushalt && x.arbeit.and_then(|a| self.bau(a)).is_some_and(|b| b.geschirr <= 0. && b.art != Schmiede))
                }
                // Food for the days until the next market, and what nobody has at home smells best. On other days a fresh loaf or two.
                _ if !self.markttag() => w.essbar() && essen < 3 * viele,
                _ => w.essbar() && essen < if heim.lager[w] == 0 { 2 * KORB } else { KORB } * viele,
            }
        };
        let mut buden: Vec<_> = self
            .staende
            .iter()
            .filter(|s| s.offen(self.zeit) && s.wer != Some(m.id))
            .map(|s| {
                let da = self.bau(markt).is_some_and(|b| b.art == Marktplatz && self.uebrig(b, s.ware) > 0);
                (s.platz, s.blick, (da && braucht(s.ware)).then_some(s.ware))
            })
            .collect();
        if buden.iter().any(|b| b.2.is_some()) {
            buden.retain(|b| b.2.is_some())
        } else if !self.markttag() && !self.am_markt_daheim(m) {
            // Just to look, nobody crosses the village on a day like any other.
            return false;
        } else {
            buden.extend(self.haendler.iter().filter(|h| h.da).map(|h| (h.platz, h.blick, None)))
        }
        if buden.is_empty() {
            return false;
        }
        // Whoever finds a stall crowded goes to the next one, or waits a step behind.
        let erste = self.zufall.unter(buden.len());
        let frei = (0..buden.len()).map(|i| buden[(erste + i) % buden.len()]).find_map(|(o, b, ware)| {
            let l = abstand(o, b).max(0.1);
            let v = [(b[0] - o[0]) / l, (b[1] - o[1]) / l];
            [(0., 1.5), (-0.91, 1.5), (0.91, 1.5), (-0.46, 2.4), (0.46, 2.4)]
                .map(|(q, t)| [o[0] + v[0] * t - v[1] * q, o[1] + v[1] * t + v[0] * q])
                .into_iter()
                .take(if ware.is_some() { 5 } else { 3 })
                .find(|&q| self.frei_fuer(m.id, q))
                // The child stands on that side, and at the corner post it would hang in the cloth.
                .map(|q| (o, b, ware, q, (q[0] - o[0]) * -v[1] + (q[1] - o[1]) * v[0] < 0.7))
        });
        let Some((o, b, ware, platz, zu_zweit)) = frei else { return false };
        // The little ones come along, by the hand.
        if m.wer != Wer::Kind && p.is_empty() && zu_zweit {
            let kind = self
                .leute
                .iter()
                .filter(|k| k.wer == Wer::Kind && k.haushalt == m.haushalt && k.hand.is_none() && k.drin.is_none() && !k.krank)
                .map(|k| (abstand(k.ort, m.ort), k.id, k.ort));
            if let Some((d, id, ort)) = kind.filter(|k| k.0 < 45.).min_by(|a, b| a.0.total_cmp(&b.0)) {
                let k = ((d - 1.) / d.max(0.1)).max(0.);
                p.push_back(Tun::Geh([m.ort[0] + (ort[0] - m.ort[0]) * k, m.ort[1] + (ort[1] - m.ort[1]) * k]));
                p.push_back(Tun::Tu(Haltung::Winken, 1.2, Wirkung::AnHand(id)));
                p.push_back(Tun::Tu(Haltung::Stehen, 1.4, Wirkung::Nichts));
            }
        }
        // First a look at what the others have, and a word with whoever stands there too.
        let wer = self.dorf().filter(|x| {
            x.id != 0 && x.id != m.id && x.drin.is_none() && x.tot.is_none() && matches!(x.haltung, Haltung::Stehen | Haltung::Reden | Haltung::Lachen | Haltung::Zeigen)
        });
        let wer = wer.map(|x| (abstand(x.ort, b), x.ort, x.id)).filter(|x| x.0 < 9. && abstand(x.1, m.ort) > 0.95).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| (x.1, x.2));
        if let Some((z, id)) = wer.filter(|_| self.zufall.zahl() < 0.6) {
            let k = 0.95 / abstand(z, m.ort);
            let hier = [z[0] + (m.ort[0] - z[0]) * k, z[1] + (m.ort[1] - z[1]) * k];
            if self.karte.frei(hier) && self.frei_fuer(m.id, hier) {
                p.push_back(Tun::Geh(hier));
                p.push_back(Tun::Schau(z));
                let t = self.zufall.zwischen(4., 9.);
                p.push_back(Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Anrede(id, t)));
                p.push_back(Tun::Tu(Haltung::Reden, t, Wirkung::Nichts));
                p.push_back(if self.zufall.zahl() < 0.5 { Tun::Tu(Haltung::Lachen, 1.84, Wirkung::Nichts) } else { Tun::Tu(Haltung::Zeigen, 3.26, Wirkung::Nichts) });
            }
        }
        p.push_back(Tun::Geh(platz));
        p.push_back(Tun::Schau(o));
        p.push_back(Tun::Tu(Haltung::Stehen, 3., Wirkung::Nichts));
        if let Some(w) = ware {
            let da = self.bau(markt).map_or(1, |b| self.uebrig(b, w));
            let n = if w.essbar() { da.min(2) } else { 1 };
            p.push_back(Tun::Tu(Haltung::Kaufen, 5.6, Wirkung::Nimm(Stelle::Bau(markt), w, n)));
            self.bringe(p, id, w, n);
        } else {
            p.push_back(Tun::Tu(Haltung::Reden, 5.6, Wirkung::Nichts));
        }
        true
    }
    fn musse(&mut self, m: &mut Mensch, p: &mut Plan) {
        let abends = self.stunde() > 17.;
        if self.vor_dem_tor(m, p) {
            return;
        }
        // The wash comes in before anybody looks for a dry spot.
        if self.regnet() && (m.wer == Wer::Frau && m.fuhre == Fuhre::Hand && self.waesche(m, p) || self.unterstellen(m, p)) {
            return;
        }
        if self.aufspielen(m, p) || self.weihnachtsmarkt(m, p) {
            return;
        }
        if self.bewirten(m, p) || self.schankplatz(m, p) || self.matt(m, p) {
            return;
        }
        // When the tap runs dry, the news still goes round in the yard.
        if m.wer != Wer::Kind && !self.bauten.iter().any(|b| b.art == Taverne && b.fertig() && b.lager[Bier] > 0) {
            self.tuscheln(m);
        }
        if self.bahn.is_some() && self.am_eis(m, p) {
            return;
        }
        // The dead are not forgotten the next day.
        if self.haushalt(m.haushalt).is_some_and(|h| h.trauer > 0.2) && self.zufall.zahl() < 0.35 {
            if let Some(g) = self.graeber.last().map(|g| g.ort) {
                p.push_back(Tun::Geh([g[0] + self.zufall.zwischen(-1.2, 1.2), g[1] + 1.7]));
                p.push_back(Tun::Schau(g));
                p.push_back(Tun::Tu(Haltung::Trauern, 27., Wirkung::Nichts));
                return;
            }
        }
        // Where a stall is up one looks what there is.
        if self.zufall.zahl() < if self.markttag() { 0.5 } else { 0.28 } && self.marktgang(m, p) {
            return;
        }
        if self.zufall.zahl() < 0.9 && self.zeitvertreib(m, p) {
            return;
        }
        // The well is where one meets, then the own door, the store, the castle.
        let ziele = [self.bauten[0].id, self.heim(m.haushalt), self.bauten[1.min(self.bauten.len() - 1)].id];
        // On days without a market its square belongs to whoever has time: the bench, the well, a chat.
        let markt = self.marktleben(m.ort);
        let mitte = match (self.zufall.unter(6), markt) {
            (3 | 4, Some(o)) => o,
            (k @ 0..=2, _) => self.bau(ziele[k]).unwrap().tuer(),
            _ => crate::hof::PLATZ,
        };
        if m.id % 3 != 0 || abends {
            let platz = if Some(mitte) == markt { self.sitzplatz(m.id, mitte, 11.) } else { None }.or_else(|| self.sitzplatz(m.id, m.ort, 24.));
            if self.setze_hin(platz, 21., p) {
                return;
            }
        }
        let r = 5.;
        // Not into the well.
        let innen = if mitte == crate::hof::PLATZ || Some(mitte) == markt { 2.3 } else { 1. };
        let (w, l) = (self.zufall.zwischen(0., 6.28), self.zufall.zwischen(innen, r));
        let o = [mitte[0] + l * w.sin(), mitte[1] + l * w.cos()];
        p.push_back(Tun::Geh(o));
        let t = self.zufall.zwischen(8., 20.);
        self.umsehen(m, o, mitte, t, p);
    }
    /// The middle of the market square, for whoever lives within a short walk, on a day without strangers and by daylight.
    pub(crate) fn marktleben(&self, von: Ort) -> Option<Ort> {
        let frei = !self.markttag() && (7. ..20.).contains(&self.stunde()) && self.feier.is_none() && !self.haendler.iter().any(|h| h.da);
        self.bauten.iter().find(|b| b.art == Marktplatz && b.fertig() && frei && abstand(b.ort, von) < 70.).map(|b| b.ort)
    }
    pub fn regnet(&self) -> bool {
        crate::wetter::schuettet(self.zeit)
    }
    /// A dry spot against the wall of a house near by, with the way one looks out from there. Rather beside somebody who waits already.
    fn dachkante(&self, m: &Mensch, weit: f32) -> Option<(Ort, Ort, Option<(u32, Ort)>)> {
        let mut wahl = vec![];
        for b in self.bauten.iter().filter(|b| b.fertig() && matches!(b.art, Wohnhaus | Lager | Taverne | Backstube | Muehle) && abstand(b.ort, m.ort) < weit) {
            let [mx, mz] = b.art.plan().mass;
            for x in [-1.5, 1.5, -2.3, 2.3].into_iter().filter(|x: &f32| x.abs() < mx / 2. - 0.3) {
                let o = b.welt([x, mz / 2. + 0.5]);
                if self.karte.frei(o) && self.frei_fuer(m.id, o) {
                    let da = self
                        .dorf()
                        .filter(|x| x.id != m.id && x.id != 0 && x.drin.is_none() && x.tempo == 0. && (0.7..2.6).contains(&abstand(x.ort, o)))
                        .map(|x| (x.id, x.ort))
                        .next();
                    wahl.push((abstand(o, m.ort) - if da.is_some() { 9. } else { 0. }, o, b.welt([x, mz / 2. + 5.]), da));
                }
            }
        }
        wahl.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| (x.1, x.2, x.3))
    }
    /// It pours: whoever has nothing to do stays in, goes in, or waits under the eaves and talks about the weather.
    fn unterstellen(&mut self, m: &mut Mensch, p: &mut Plan) -> bool {
        // Puddles are what rain is for.
        if m.wer == Wer::Kind {
            return false;
        }
        // While there is work to be had, a short look at the sky does.
        let kurz = if self.arbeitszeit() { 0.45 } else { 1. };
        if m.drin.is_some() {
            let t = kurz * self.zufall.zwischen(12., 26.);
            p.push_back(Tun::Tu(Haltung::Stehen, t, Wirkung::Nichts));
            return true;
        }
        if (m.id + self.tag()) % 3 != 0
            && let Some((o, hinaus, wer)) = self.dachkante(m, 30.)
        {
            p.extend([Tun::Geh(o), Tun::Schau(wer.map_or(hinaus, |w| w.1))]);
            let t = kurz * self.zufall.zwischen(6., 13.);
            if let Some((id, _)) = wer {
                p.push_back(Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Anrede(id, t)));
                p.push_back(Tun::Tu(Haltung::Reden, t, Wirkung::Nichts));
                p.push_back(Tun::Schau(hinaus));
                p.push_back(Tun::Tu(Haltung::Staunen, 2.5, Wirkung::Nichts));
            } else {
                p.push_back(Tun::Tu(Haltung::Stehen, t, Wirkung::Nichts));
                p.push_back(Tun::Tu(if m.id % 2 == 0 { Haltung::Staunen } else { Haltung::Zeigen }, 2.5, Wirkung::Nichts));
                p.push_back(Tun::Tu(Haltung::Stehen, t, Wirkung::Nichts));
            }
            return true;
        }
        let heim = self.heim(m.haushalt);
        let Some(tuer) = self.bau(heim).map(|b| b.tuer()) else { return false };
        let t = kurz * self.zufall.zwischen(16., 30.);
        p.extend([Tun::Geh(tuer), Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(heim)), Tun::Tu(Haltung::Stehen, t, Wirkung::Nichts)]);
        true
    }
    /// Nobody stares ahead for long: a look at the place, at somebody passing, a stretch, up to the castle.
    pub(crate) fn umsehen(&self, m: &Mensch, o: Ort, mitte: Ort, zeit: f32, p: &mut Plan) {
        let wer = self
            .dorf()
            .filter(|x| x.id != m.id && x.id != 0 && x.drin.is_none() && (2. ..14.).contains(&abstand(x.ort, o)))
            .min_by(|a, b| abstand(a.ort, o).total_cmp(&abstand(b.ort, o)));
        let ziele = [Some(mitte), wer.map(|x| x.ort), Some(self.bauten[0].ort)];
        let n = (zeit / 5.).ceil().max(1.);
        for (k, z) in ziele.into_iter().flatten().cycle().take(n as usize).enumerate() {
            if abstand(z, o) > 0.5 {
                p.push_back(Tun::Schau(z));
            }
            let was = match (m.id as usize + k) % 5 {
                1 if m.wer != Wer::Kind => Haltung::Strecken,
                3 => Haltung::Staunen,
                _ => Haltung::Stehen,
            };
            let dauer = match was {
                Haltung::Strecken => 3.7,
                Haltung::Staunen => 2.5,
                _ => zeit / n,
            };
            p.push_back(Tun::Tu(was, dauer, Wirkung::Nichts));
        }
    }
    /// Over to a bench, and down onto it.
    /// A place beside somebody who eats out of doors, off the way, and where they sit.
    fn beim_essen(&self, m: &Mensch) -> Option<(Ort, Ort)> {
        let isst = |x: &&Mensch| {
            x.id != m.id
                && x.drin.is_none()
                && !x.auf_bank()
                && abstand(x.ort, m.ort) < 16.
                && matches!(x.plan.front(), Some(Tun::Tu(Haltung::Essen, d, Wirkung::Mittag)) if d - x.seit > 8.)
        };
        let x = self.dorf().filter(isst).min_by(|a, b| abstand(a.ort, m.ort).total_cmp(&abstand(b.ort, m.ort)))?;
        // Three make a circle, more stand in the way.
        if self.dorf().filter(|y| y.haltung == Haltung::Essen && abstand(y.ort, x.ort) < 1.8).count() > 2 {
            return None;
        }
        self.neben_wem(m, x.ort).map(|o| (o, x.ort))
    }
    /// A free place face to face with whoever is there, rather on this side.
    fn neben_wem(&self, m: &Mensch, ort: Ort) -> Option<Ort> {
        let w = (m.ort[0] - ort[0]).atan2(m.ort[1] - ort[1]);
        [0., 0.7, -0.7, 1.4, -1.4]
            .map(|q| [ort[0] + 1.15 * (w + q).sin(), ort[1] + 1.15 * (w + q).cos()])
            .into_iter()
            .find(|o| self.karte.gut(*o) && self.frei_fuer(m.id, *o) && self.karte.sieht(*o, ort))
    }
    pub(crate) fn setze_hin(&mut self, platz: Option<(Ort, Ort)>, zeit: f32, p: &mut Plan) -> bool {
        let Some((o, blick)) = platz else { return false };
        p.push_back(Tun::Geh(o));
        p.push_back(Tun::Schau(blick));
        p.push_back(Tun::Tu(Haltung::Sitzen, zeit * self.zufall.zwischen(0.7, 1.6), Wirkung::Nichts));
        true
    }
    /// The one in the village who plays the flute; the second best juggles.
    pub fn spielleute(&self) -> [Option<u32>; 2] {
        self.spielleute_mit(None)
    }
    /// Whoever is planning right now is not in the list and has to be named.
    pub(crate) fn spielleute_mit(&self, ich: Option<&Mensch>) -> [Option<u32>; 2] {
        let mut v: Vec<(u32, u32)> = self.dorf().chain(ich).filter(|m| m.id != 0 && m.tauglich() && !self.ist_wache(m)).map(|m| (m.id.wrapping_mul(7919) % 1009, m.id)).collect();
        v.sort();
        [v.first().map(|x| x.1), v.get(1).map(|x| x.1)]
    }
    /// Music in front of the tavern when the day is done.
    fn aufspielen(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        if !(17.5..22.8).contains(&self.stunde()) || self.spielleute_mit(Some(m))[0] != Some(m.id) {
            return false;
        }
        let Some(b) = self.bauten.iter().find(|b| b.art == Taverne && b.fertig()) else { return false };
        let (t, o) = (b.tuer(), b.ort);
        let l = abstand(t, o).max(0.1);
        let v = [(t[0] - o[0]) / l, (t[1] - o[1]) / l];
        let ort = [t[0] + v[0] * 1.3 + v[1] * 1.6, t[1] + v[1] * 1.3 - v[0] * 1.6];
        if abstand(m.ort, ort) > 0.5 {
            p.push_back(Tun::Geh(ort));
        }
        p.push_back(Tun::Schau([ort[0] + v[0] * 3., ort[1] + v[1] * 3.]));
        p.push_back(Tun::Tu(Haltung::Musizieren, 38.4, Wirkung::Nichts));
        true
    }
    fn kinderplan(&mut self, m: &mut Mensch, p: &mut Plan) {
        let h = self.stunde();
        if (18.9..20.).contains(&h) || h > 20.6 {
            self.heimwaerts(m, p);
            p.push_back(Tun::Tu(if h > 20.6 { Haltung::Liegen } else { Haltung::Essen }, 30., Wirkung::Nichts));
            return;
        }
        if self.matt(m, p) {
            return;
        }
        if self.bahn.is_some() && (self.rutschtag() || self.zufall.zahl() < 0.6) && self.schlittern(m, p) {
            return;
        }
        if self.zufall.zahl() < 0.16 {
            let platz = self.sitzplatz(m.id, m.ort, 18.);
            if self.setze_hin(platz, 15., p) {
                return;
            }
        }
        let heim = self.bau(self.heim(m.haushalt)).map_or(m.ort, |b| b.tuer());
        // Children follow whatever is going on: another child, a site, the stage at the lake.
        let anderes = self
            .dorf()
            .filter(|x| x.wer == Wer::Kind && x.id != 0 && x.id != m.id && x.drin.is_none() && x.tot.is_none())
            .map(|x| x.ort)
            .min_by(|a, b| abstand(*a, m.ort).total_cmp(&abstand(*b, m.ort)));
        // Who stands about playing within reach gets caught.
        let faengt = self
            .dorf()
            .filter(|x| x.wer == Wer::Kind && x.id != 0 && x.id != m.id && x.drin.is_none() && (1.8..12.).contains(&abstand(x.ort, m.ort)))
            .filter(|x| matches!(x.plan.front(), Some(Tun::Tu(Haltung::Spielen, d, Wirkung::Nichts)) if d - x.seit > abstand(x.ort, m.ort) / 2.5 + 0.8))
            // Close to a wall the nearest free ground may lie behind it.
            .map(|x| {
                let t = 0.7 / abstand(x.ort, m.ort);
                (x.id, x.ort, [0, 1].map(|k| x.ort[k] + (m.ort[k] - x.ort[k]) * t))
            })
            .filter(|x| self.karte.frei(x.2))
            .min_by(|a, b| abstand(a.1, m.ort).total_cmp(&abstand(b.1, m.ort)));
        let baustelle = self.bauten.iter().filter(|b| !b.fertig()).map(|b| b.welt([b.art.plan().mass[0] / 2. + 3.5, 2.])).find(|o| !self.zu_weit(m, *o));
        let platz = self.spielplatz(m);
        let mitte = match (self.zufall.unter(8), anderes.filter(|o| !self.zu_weit(m, *o)), baustelle) {
            (0..=2, Some(o), _) => o,
            (3, _, Some(o)) => o,
            (4, ..) => heim,
            _ => platz,
        };
        // Nothing is as good as market day.
        let mitte = match self.haendler.iter().find(|h| h.da).map(|h| h.blick).or_else(|| self.staende.iter().find(|s| s.da).map(|s| s.blick)) {
            Some(o) if (self.markttag() || self.am_markt_daheim(m)) && self.zufall.zahl() < 0.6 => o,
            _ => mitte,
        };
        let (w, l) = (self.zufall.zwischen(0., 6.28), self.zufall.zwischen(0.8, 7.));
        let ziel = [mitte[0] + l * w.sin(), mitte[1] + l * w.cos()];
        // Not out onto the lake, whether it is water or ice.
        // And not into a wall, or the round begins on whichever side one comes out.
        let ziel = if !self.karte.frei(ziel) { self.karte.nah(ziel).map_or(heim, crate::Land::ort) } else { ziel };
        p.push_back(if self.zufall.zahl() < 0.5 { Tun::Renn(ziel) } else { Tun::Geh(ziel) });
        let t = self.zufall.zwischen(5., 16.);
        match self.zufall.unter(4) {
            0 => self.umsehen(m, ziel, mitte, t, p),
            // Hopping on the spot is for company. Alone one runs a round or two.
            1 | 2 if faengt.is_some() => {
                let (id, o, neben) = faengt.unwrap();
                p.clear();
                p.push_back(Tun::Renn(neben));
                p.push_back(Tun::Schau(o));
                p.push_back(Tun::Tu(Haltung::Abschlagen, 0.5, Wirkung::Gefangen(id)));
                p.push_back(Tun::Tu(Haltung::Abschlagen, 0.5, Wirkung::Nichts));
                let w = (m.ort[0] - o[0]).atan2(m.ort[1] - o[1]) + self.zufall.zwischen(-0.8, 0.8);
                let fort = [o[0] + 5. * w.sin(), o[1] + 5. * w.cos()];
                if self.karte.frei(fort) {
                    p.push_back(Tun::Renn(fort));
                }
                p.push_back(Tun::Tu(Haltung::Spielen, 4., Wirkung::Nichts));
            }
            1 | 2 if anderes.is_some_and(|o| abstand(o, ziel) < 5.) => {
                p.push_back(Tun::Schau(anderes.unwrap()));
                p.push_back(Tun::Tu(Haltung::Spielen, t.min(9.), Wirkung::Nichts));
            }
            _ => {
                let r = self.zufall.zwischen(1.8, 3.4);
                let mut hier = ziel;
                for k in 1..4 + self.zufall.unter(4) {
                    let a = w + k as f32 * 1.5;
                    let o = [ziel[0] + r * (a.sin() - w.sin()), ziel[1] + r * (a.cos() - w.cos())];
                    if self.karte.frei(o) && self.karte.sieht(hier, o) {
                        hier = o;
                        p.push_back(Tun::Renn(o));
                    }
                }
                p.push_back(Tun::Tu(Haltung::Spielen, 2.6, Wirkung::Nichts));
            }
        }
    }
    /// Everybody out. `fort`: it is gone altogether, so nobody comes to tear it down or to fetch something either.
    pub(crate) fn raeume_bau(&mut self, id: u32, fort: bool) {
        use Wirkung::*;
        for i in 0..self.leute.len() {
            let m = &mut self.leute[i];
            let dort = m.arbeit == Some(id);
            if dort {
                m.arbeit = None;
                m.fest = false;
            }
            if dort
                || m.drin == Some(id)
                || m.plan.iter().any(|t| {
                    matches!(t,
                Tun::Tu(_, _, Rezept(a) | Werkt(a) | Spalten(a) | Fang(a) | Brocken(a) | Feld(a) | Bauen(a)
                    | Treten(a) | Decken(a) | Rein(a) | Zapfen(a) | Flicken(a) | Gib(Stelle::Bau(a), _, _)) if *a == id)
                        || fort && matches!(t, Tun::Tu(_, _, Abtragen(a) | Eisloch(a, _) | Nimm(Stelle::Bau(a), ..)) if *a == id)
                })
            {
                let bett = m.drin == Some(id) && m.tot.is_some();
                if m.drin == Some(id) {
                    m.drin = None;
                }
                let mut m = std::mem::take(m);
                // Carried out before the roof comes down, each to a place of their own.
                if bett {
                    let neu = self.fall(&m);
                    (m.ort, m.blick) = (neu.ursprung, neu.blick);
                    if let Some(b) = &mut m.bahre {
                        (b.ursprung, b.blick, b.weg) = (neu.ursprung, neu.blick, neu.weg);
                    }
                }
                self.verwerfen(&mut m);
                self.leute[i] = m;
            }
        }
    }
    pub(crate) fn nachfolge(&mut self, m: &Mensch) {
        let Some(id) = m.arbeit else { return };
        if m.rolle != Rolle::Dorf || self.leute.iter().any(|x| x.id != m.id && x.arbeit == Some(id) && x.tauglich()) {
            return;
        }
        let morgen = self.tag() + 1;
        if let Some(b) = self.bau_mut(id).filter(|b| b.art != Wachturm) {
            b.kalt_bis = morgen;
            b.lehre = None;
            b.ruhe = 999.;
        }
    }
    fn anlernen(&mut self, wer: u32, b: &Bau, p: &mut Plan) {
        use Wirkung::*;
        let Some(i) = p.iter().position(|t| matches!(t, Tun::Tu(h, _, Rezept(_) | Werkt(_) | Feld(_) | Spalten(_) | Baum(_) | Brocken(_) | Setzling(_) | Fang(_)) if !matches!(h, Haltung::Heben | Haltung::Ablegen | Haltung::Gluehen | Haltung::Einmaischen))) else { return };
        let tag = self.tag();
        let betrieb = self.bau_mut(b.id).unwrap();
        let (lehrling, beginn) = *betrieb.lehre.get_or_insert((wer, tag));
        if tag >= beginn + 2 {
            betrieb.lehre = None;
            betrieb.kalt_bis = 0;
            return;
        }
        if wer != lehrling {
            return;
        }
        let Tun::Tu(h, d, w) = p[i] else { return };
        let dauer = if tag == beginn { 12. } else { 6. };
        if matches!(w, Rezept(_) | Werkt(_) | Spalten(_) | Brocken(_)) {
            p[i] = Tun::Tu(h, d * 0.6, w);
            p.insert(i, Tun::Tu(Haltung::Suchen, dauer, Nichts));
            p.insert(i, Tun::Tu(h, d * 0.6, Nichts));
        } else {
            // Keep the last swing and the lifting of the catch uninterrupted.
            let k = if matches!(w, Fang(_)) { i.saturating_sub(1) } else { i };
            p.insert(k, Tun::Tu(Haltung::Suchen, dauer, Nichts));
        }
    }
    /// Empty posts are filled by whoever is free and lives nearest.
    pub(crate) fn verteile_arbeit(&mut self) {
        let ids: Vec<u32> = self.bauten.iter().map(|b| b.id).collect();
        for m in &mut self.leute {
            if m.arbeit.is_some_and(|a| !ids.contains(&a)) {
                m.arbeit = None;
                m.fest = false;
            }
        }
        let mut stellen: Vec<(u32, Ort, usize)> = vec![];
        let kirche = self.kirche().map(|b| b.id);
        for b in self.bauten.iter().filter(|b| (b.fertig() || b.kirche_baut()) && b.betrieb != Betrieb::Steht) {
            if self.tag() < b.kalt_bis || b.art == Wachturm && self.sold_offen() {
                continue;
            }
            let soll = b.stellen();
            if soll == 0 {
                continue;
            }
            let ist = self.haende(b.id);
            if soll > ist {
                stellen.push((b.id, b.ort, ist));
            }
        }
        let tag = self.tag();
        // One hand for every place first, so that nothing stands still altogether. The church asks who is left.
        stellen.sort_by_key(|s| (Some(s.0) == kirche, s.2));
        for (id, ort, _) in stellen {
            let frei = self.dorf().filter(|m| m.frei()).count();
            // A few hands must stay free to carry and to build.
            let bleibt = bleibt_frei(self.haushalte.len());
            let am_bau = Some(id) == kirche;
            if am_bau && frei <= bleibt + self.haushalte.len() / 12 {
                break;
            }
            // Bread comes before towers: who bakes or mines is taken from the lodge if there is nobody else.
            let vom_bau = frei <= bleibt;
            if vom_bau && (kirche.is_none() || !self.dorf().any(|m| m.arbeit == kirche && !m.fest)) {
                continue;
            }
            let wohnt = |m: &Mensch| self.bau(self.heim(m.haushalt)).map_or(0., |b| abstand(b.ort, ort));
            // Whoever keeps a stall today has his hands full until the evening.
            let am_stand = |m: &Mensch| self.staende.iter().any(|s| s.wer == Some(m.id));
            let kann = |m: &&Mensch| if vom_bau { m.arbeit == kirche && !m.fest && m.tauglich() } else { m.frei() };
            let wer =
                self.dorf().filter(kann).min_by(|a, b| am_stand(a).cmp(&am_stand(b)).then(b.neuling(tag).cmp(&a.neuling(tag))).then(wohnt(a).total_cmp(&wohnt(b)))).map(|m| m.id);
            if let Some(m) = wer.and_then(|w| self.leute.iter_mut().find(|m| m.id == w)) {
                m.arbeit = Some(id);
                // Whoever has just grown up begins as an apprentice.
                if m.neuling(tag)
                    && let Some(b) = self.bau_mut(id).filter(|b| b.lehre.is_none() && b.art != Wachturm)
                {
                    b.lehre = wer.map(|w| (w, tag));
                }
            }
        }
        // No thalers, no work; and fewer places in one part than in the other.
        if let Some((id, soll)) = self.kirche().map(|b| (b.id, b.stellen())) {
            let zuviel = self.haende(id).saturating_sub(soll);
            for m in self.leute.iter_mut().filter(|m| m.arbeit == Some(id)).take(zuviel) {
                (m.arbeit, m.fest) = (None, false);
            }
        }
        // A closed workplace lets its people go.
        let zu: Vec<u32> = self.bauten.iter().filter(|b| b.betrieb == Betrieb::Steht || b.abriss).map(|b| b.id).collect();
        for m in &mut self.leute {
            if m.arbeit.is_some_and(|a| zu.contains(&a)) {
                (m.arbeit, m.fest) = (None, false);
            }
        }
    }
}
impl Mensch {
    fn frei(&self) -> bool {
        self.tauglich() && self.arbeit.is_none() && !self.fest && !self.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Bahre(_))))
    }

    /// Six seconds on the spot on the last stretch, and two more in which he was allowed to push through.
    pub(crate) fn steckt(&self) -> bool {
        self.pfad.len() == 1 && self.stau > 110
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

/// How the fallen lies, and where to.
#[derive(Clone, Serialize, Deserialize)]
pub struct Bahre {
    #[serde(default)]
    pub wache: bool,
    pub ursprung: Ort,
    pub blick: f32,
    pub weg: Vec<Ort>,
    /// Height above the ground, 1 in the hands of the bearers.
    pub hub: f32,
    pub grab: Ort,
}
impl Bahre {
    /// From the feet of the fallen to the centre of the stretcher.
    pub const MITTE: f32 = 0.81;
    /// The centre of the body where it fell.
    pub fn mitte(&self) -> Ort {
        [self.ursprung[0] - Self::MITTE * self.blick.sin(), self.ursprung[1] - Self::MITTE * self.blick.cos()]
    }
}
/// From the feet to the crown of somebody who lies there.
const LAENGE: f32 = 1.8;
impl Welt {
    pub(crate) fn fall(&self, m: &Mensch) -> Bahre {
        let mut o = m.drin.and_then(|id| self.bau(id)).map_or(m.ort, |b| b.tuer());
        if !self.karte.frei(o)
            && let Some(f) = self.karte.nah(o)
        {
            o = crate::Land::ort(f)
        }
        // Head to toe on the grass, never where somebody lies already.
        let kopf = |o: Ort, w: f32| [o[0] - w.sin() * LAENGE, o[1] - w.cos() * LAENGE];
        let andere: Vec<(Ort, Ort)> = self
            .leute
            .iter()
            .filter(|n| n.id != m.id && n.tot.is_some() && n.drin.is_none())
            .map(|n| match &n.bahre {
                Some(b) if b.ursprung == n.ort => (n.ort, kopf(n.ort, n.blick)),
                _ => (
                    [n.ort[0] + n.blick.sin() * LAENGE / 2., n.ort[1] + n.blick.cos() * LAENGE / 2.],
                    [n.ort[0] - n.blick.sin() * LAENGE / 2., n.ort[1] - n.blick.cos() * LAENGE / 2.],
                ),
            })
            .collect();
        let allein = |o: Ort, z: Ort| {
            (0..=4).all(|k| {
                let p = [0, 1].map(|i| o[i] + (z[i] - o[i]) * k as f32 / 4.);
                andere.iter().all(|a| crate::ring::zur_strecke(p, a.0, a.1).0 > 0.75)
            })
        };
        let blick = |o: Ort| {
            (0..32).map(|k| m.blick + ((k + 1) / 2) as f32 * if k % 2 == 0 { 1. } else { -1. } * std::f32::consts::TAU / 32.).find(|&w| {
                let z = kopf(o, w);
                self.schlagbahn(o, z)
                    && self.karte.frei(z)
                    && allein(o, z)
                    && self.leute.iter().all(|n| n.id == m.id || n.drin.is_some() || n.tot.is_some() || abstand(n.ort, z) > 0.65)
            })
        };
        let (o, blick) = std::iter::once(o)
            .chain(
                (1..=8)
                    .flat_map(|r| (0..4 * r).map(move |k| (r as f32 * 0.8, k as f32 / (4 * r) as f32 * std::f32::consts::TAU)))
                    .map(|(r, w)| [o[0] + r * w.sin(), o[1] + r * w.cos()]),
            )
            .filter(|&p| p == o || self.karte.gut(p) && self.schlagbahn(o, p))
            .find_map(|p| Some((p, blick(p)?)))
            .unwrap_or((o, m.blick));
        let grab = if m.rolle == Rolle::Dorf {
            self.grabplatz().unwrap_or_else(|| self.reihengrab(self.graeber.len() as u32))
        } else {
            self.bauten[0].welt([11. + (m.id % 5) as f32 * 1.5, -17. - (m.id / 5 % 3) as f32 * 2.6])
        };
        let weg = self.karte.suche(o, grab).unwrap_or_default();
        Bahre { wache: self.ist_wache(m), ursprung: o, blick, weg, grab, hub: 0. }
    }
    fn reihengrab(&self, k: u32) -> Ort {
        self.bauten[0].welt([-11. + (k % 9) as f32 * 1.5, -17. - (k / 9) as f32 * 2.6])
    }
    /// Nobody is buried in a rock, under a trunk or on top of somebody else. The mound reaches two metres towards the castle.
    pub(crate) fn grabplatz(&self) -> Option<Ort> {
        let gut = |o: &Ort| {
            let (s, c) = self.bauten[0].dreh.sin_cos();
            let p = |x: f32, z: f32| [o[0] + x * c + z * s, o[1] - x * s + z * c];
            [[0., 0.], [0.6, 0.], [-0.6, 0.], [0., -1.], [0.4, 1.], [-0.4, 1.], [0., 2.]]
                .iter()
                .map(|q| p(q[0], q[1]))
                .all(|p| !self.land.ist_fels(p) && !self.land.nass(p) && !self.land.im_bach(p) && !self.an_der_kapelle(p, 0.5))
                && !self.land.baeume.iter().any(|b| b.gefaellt.is_none() && abstand(b.ort, p(0., 0.8)) < 1.6)
                && !self.bauten.iter().any(|b| b.drin(*o, 0.8) || b.drin(p(0., 1.8), 0.4))
                && self.graeber.iter().all(|g| abstand(g.ort, *o) > 0.8)
        };
        let alle = || (0..90).map(|k| self.reihengrab(k)).filter(gut);
        // The bushes are left alone as long as there is room beside them.
        let (s, c) = self.bauten[0].dreh.sin_cos();
        alle().find(|o| !self.land.busch_nah([o[0] + 0.8 * s, o[1] + 0.8 * c], 1.2)).or_else(|| alle().next())
    }
    /// Carried by somebody who is no longer there: down it goes.
    pub(crate) fn bestatten(&mut self, m: &mut Mensch) {
        let Some(b) = &m.bahre else {
            m.bahre = Some(Box::new(self.fall(m)));
            return;
        };
        if b.hub > 0. && !self.tragen.iter().any(|t| t.wen == Some(m.id)) {
            Self::hinlegen(m);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Right beside a wall the place next to somebody lies on closed ground, and the way there led round to the other side and through it.
    #[test]
    fn gefangen_wird_nur_wo_man_stehen_kann() {
        let mut w = Welt::neu(1);
        let m = [21., 21.];
        w.stelle_hin(crate::Art::Mauer, m, 0.785);
        w.nach_dem_laden();
        let kinder: Vec<usize> = (0..w.leute.len()).filter(|&i| w.leute[i].wer == Wer::Kind && w.leute[i].id != 0).take(2).collect();
        let [a, b] = kinder[..] else { panic!("no two children") };
        w.leute.iter_mut().filter(|x| x.wer == Wer::Kind).for_each(|x| x.drin = Some(0));
        w.zeit = 10. * 45.;
        let mut faengt = 0;
        for k in 0..400 {
            let o = [m[0] + (k % 20) as f32 * 0.25 - 2.5, m[1] + (k / 20) as f32 * 0.25 - 2.5];
            for (i, ort) in [(a, o), (b, [o[0] + 3., o[1] - 3.])] {
                let x = &mut w.leute[i];
                (x.ort, x.drin) = (ort, None);
                x.plan = [Tun::Tu(Haltung::Spielen, 99., Wirkung::Nichts)].into();
            }
            let mut ich = w.leute[b].clone();
            let mut p = Plan::default();
            w.kinderplan(&mut ich, &mut p);
            if p.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Gefangen(_)))) {
                let Some(Tun::Renn(z)) = p.front() else { panic!("{p:?}") };
                assert!(w.karte.frei(*z), "{z:?} neben {o:?}");
                faengt += 1;
            }
        }
        assert!(faengt > 20, "{faengt}");
    }
    /// A round of running beside the town wall stays on one side of it.
    #[test]
    fn keine_runde_fuehrt_durch_die_mauer() {
        let mut w = Welt::neu(1);
        let m = [21., 21.];
        for x in [-5., 0., 5.] {
            w.stelle_hin(crate::Art::Mauer, [m[0] + x, m[1]], 0.);
        }
        // Children stay within call of their door.
        let haus = w.stelle_hin(crate::Art::Wohnhaus, [m[0], m[1] + 16.], std::f32::consts::PI);
        w.haushalte.iter_mut().for_each(|h| h.haus = Some(haus));
        w.nach_dem_laden();
        w.zeit = 10. * 45.;
        let i = w.leute.iter().position(|x| x.wer == Wer::Kind && x.id != 0).unwrap();
        w.leute.iter_mut().filter(|x| x.wer == Wer::Kind).for_each(|x| x.drin = Some(0));
        let anderes = w.leute.iter().rposition(|x| x.wer == Wer::Kind && x.id != 0).unwrap();
        assert_ne!(i, anderes);
        (w.leute[anderes].ort, w.leute[anderes].drin) = ([m[0], m[1] + 2.], None);
        let mut runden = 0;
        for _ in 0..2000 {
            let mut ich = w.leute[i].clone();
            (ich.ort, ich.drin) = ([m[0] + 8., m[1] + 6.], None);
            let mut p = Plan::default();
            w.kinderplan(&mut ich, &mut p);
            let z: Vec<Ort> = p.iter().filter_map(|t| if let Tun::Renn(z) | Tun::Geh(z) = t { Some(*z) } else { None }).collect();
            if !matches!(p.back(), Some(Tun::Tu(Haltung::Spielen, d, Wirkung::Nichts)) if *d == 2.6) || abstand(z[0], m) > 6. {
                continue;
            }
            runden += 1;
            for o in &z {
                assert!(w.karte.frei(*o) && (o[1] > m[1]) == (z[0][1] > m[1]), "{o:?} in {z:?}");
            }
        }
        assert!(runden > 20, "{runden}");
    }
    #[test]
    fn zu_zweit_ins_grab() {
        let mut w = Welt::neu(1);
        w.leute.retain(|m| m.tauglich());
        w.leute.truncate(3);
        let id = w.leute[0].id;
        for (i, m) in w.leute.iter_mut().enumerate() {
            m.ort = [22. + i as f32 * 2., 16.];
            m.plan = [Tun::Tu(Haltung::Stehen, 1000., Wirkung::Nichts)].into();
            m.krank = i > 0;
        }
        w.sterben(id, crate::welt::Tod::Kampf);
        for _ in 0..910 {
            w.schritt()
        }
        assert!(w.wer(id).is_some());
        for m in &mut w.leute[1..] {
            m.krank = false;
        }
        let (mut getragen, mut vorher) = (false, None);
        for _ in 0..4500 {
            w.schritt();
            // It comes through a door, moves no faster than legs do, and goes home through a door.
            let t = w.tragen.first().filter(|t| t.da).map(|t| (t.ort, t.haus));
            match (vorher, t) {
                (None, Some((o, haus))) | (Some((o, haus)), None) => assert!(abstand(o, w.bau(haus).unwrap().tuer()) < 1.4, "aus dem Nichts"),
                (Some((a, _)), Some((o, _))) => assert!(abstand(a, o) < 0.15),
                _ => {}
            }
            if getragen && t.is_none() {
                break;
            }
            vorher = t;
            let Some(t) = w.tragen.first().filter(|t| t.auf && t.hub >= 1.) else { continue };
            let [a, z] = t.helfer.unwrap().map(|x| w.wer(x).unwrap());
            assert!((abstand(a.ort, z.ort) - 2.3).abs() < 0.01);
            assert!(abstand(w.wer(id).unwrap().ort, t.ort) < 0.01);
            if !getragen {
                getragen = true;
                assert!(w.graeber[0].offen);
                w = Welt::laden(&w.speichern()).unwrap();
            }
        }
        assert!(getragen && w.wer(id).is_none() && w.tragen.is_empty());
        assert!(w.graeber.len() == 1 && !w.graeber[0].offen);
        w.bilanz().unwrap();
    }
    /// For a chat with somebody behind the town wall one stood in the middle of it.
    #[test]
    fn durch_die_mauer_plaudert_keiner() {
        let mut w = Welt::neu(1);
        w.zeit = 0.45 * crate::TAG as f64;
        let m = [21., 21.];
        for x in [-5., 0., 5.] {
            w.stelle_hin(crate::Art::Mauer, [m[0] + x, m[1]], 0.);
        }
        w.schritt();
        let [a, b] = [0, 1].map(|k| w.dorf().filter(|m| m.id != 0 && m.wer != Wer::Kind).nth(k).unwrap().id);
        for x in w.leute.iter_mut() {
            (x.ort, x.drin, x.haltung) = if x.id == b { ([m[0], m[1] - 1.3], None, Haltung::Stehen) } else { ([-60., -60.], Some(0), Haltung::Stehen) };
        }
        let i = w.leute.iter().position(|m| m.id == a).unwrap();
        for _ in 0..60 {
            let (mut ich, mut p) = (std::mem::take(&mut w.leute[i]), Plan::default());
            (ich.ort, ich.drin) = ([m[0] + 0.4, m[1] + 4.], None);
            w.musse(&mut ich, &mut p);
            w.leute[i] = ich;
            let plaudert = p.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Anrede(..))));
            if let (true, Some(Tun::Geh(z))) = (plaudert, p.front()) {
                assert!(w.karte.frei(*z) && w.karte.sieht(*z, w.wer(b).unwrap().ort), "{z:?}");
            }
        }
    }
    /// The crowd has pushed somebody over the corner of a house, and the straight way on leads through the parlour.
    #[test]
    fn um_die_hausecke_und_nicht_durch() {
        let mut w = Welt::neu(1);
        w.zeit = 0.4 * crate::TAG as f64;
        let b = w.bauten.iter().find(|b| b.art == Wohnhaus).unwrap().clone();
        let [x, z] = b.mass().map(|l| l / 2.);
        let id = w.leute.iter().find(|m| m.id != 0 && m.wer == Wer::Mann).unwrap().id;
        for (k, ecke) in [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]].into_iter().enumerate() {
            let mut w = w.clone();
            let ziel = b.welt([-ecke[0] * (x + 2.5), ecke[1] * (z - 2.5)]);
            let ziel = w.karte.nah(ziel).map(crate::Land::ort).unwrap();
            w.leute.retain(|m| m.id == 0 || m.id == id);
            let m = w.leute.last_mut().unwrap();
            (m.ort, m.drin, m.rest, m.arbeit) = (b.welt([ecke[0] * (x - 0.3), ecke[1] * (z - 0.6)]), None, 50., None);
            m.plan = [Tun::Geh(ziel), Tun::Tu(Haltung::Stehen, 90., Wirkung::Nichts)].into();
            m.pfad = vec![ziel];
            let mut tief = 0;
            for _ in 0..120 {
                w.schritt();
                tief += b.drin(w.wer(id).unwrap().ort, -0.9) as u32;
            }
            let ort = w.wer(id).unwrap().ort;
            assert!(tief == 0 && !b.drin(ort, 0.) && abstand(ort, b.ort) > 1., "{k}: {tief} Schritte im Haus, {ort:?} nach {ziel:?}");
        }
    }
    /// From the closed ground at a corner the way found is the same straight line through the house, however often one looks.
    #[test]
    fn an_der_hausecke_haengt_keiner_fest() {
        let mut w = Welt::neu(1);
        w.zeit = 0.4 * crate::TAG as f64;
        w.stelle_hin(Braukeller, [37.69728, -2.6552067], -1.9004909);
        w.nach_dem_laden();
        let id = w.leute.iter().find(|m| m.id != 0 && m.wer == Wer::Mann).unwrap().id;
        w.leute.retain(|m| m.id == 0 || m.id == id);
        let ziel = [41.04229, -1.9147899];
        let (mut fest, mut zahl) = (Vec::new(), 0);
        for von in (0..8).flat_map(|i| (0..8).map(move |j| [39.3 + 0.1 * i as f32, -5. + 0.1 * j as f32])) {
            if w.karte.frei(von) {
                continue;
            }
            zahl += 1;
            let mut w = w.clone();
            let m = w.leute.last_mut().unwrap();
            (m.ort, m.drin, m.rest, m.arbeit, m.pfad) = (von, None, 0., None, vec![ziel]);
            m.plan = [Tun::Renn(ziel), Tun::Tu(Haltung::Stehen, 90., Wirkung::Nichts)].into();
            let da = (0..100).any(|_| {
                w.schritt();
                abstand(w.wer(id).unwrap().ort, ziel) < 0.3
            });
            if !da {
                fest.push((von, w.wer(id).unwrap().ort));
            }
        }
        assert!(zahl > 20 && fest.is_empty(), "{} von {zahl} hängen fest: {fest:?}", fest.len());
    }
    /// The town wall runs close past the shed: whoever fetches the cart must not stand in the wall or beyond it.
    #[test]
    fn der_karren_steht_diesseits_der_mauer() {
        for vor in [2., 2.6, 3.2, 3.8, 4.4, 5., 5.6, 6.2] {
            let mut w = Welt::neu(1);
            let id = w.stelle_hin(Karrenschuppen, [16., -15.], 0.);
            let b = w.bau(id).unwrap().clone();
            let tief = b.mass()[1] / 2.;
            for x in [-10., -5., 0., 5., 10.] {
                w.stelle_hin(crate::Art::Mauer, b.welt([x, tief + vor]), 0.);
            }
            w.nach_dem_laden();
            let b = w.bau(id).unwrap();
            for platz in &w.stellplatz(b)[..2] {
                let lang = w.karte.suche(b.tuer(), *platz).map(|p| p.iter().fold((0., b.tuer()), |(l, a), &o| (l + abstand(a, o), o)).0);
                assert!(w.karte.frei(*platz) && lang.is_some_and(|l| l < 7.), "Mauer {vor} m vor dem Schuppen: {platz:?}, {lang:?} m von der Tür {:?}", b.tuer());
            }
        }
    }
    /// A house is marked out right on top of him: he picks one way out and takes it.
    #[test]
    fn aus_dem_neuen_haus_findet_jeder_hinaus() {
        let mut w = Welt::neu(1);
        w.zeit = 0.4 * crate::TAG as f64;
        let id = w.leute.iter().find(|m| m.id != 0 && m.wer == Wer::Mann).unwrap().id;
        w.leute.retain(|m| m.id == 0 || m.id == id);
        let haus = [22., 24.];
        let b = w.stelle_hin(Wohnhaus, haus, 2.01);
        w.bau_mut(b).unwrap().fortschritt = 0.;
        w.nach_dem_laden();
        let (mut fest, mut zahl, mut lang) = (Vec::new(), 0, 0);
        for von in (0..441).map(|i| [haus[0] + (i % 21) as f32 * 0.5 - 5., haus[1] + (i / 21) as f32 * 0.5 - 5.]).filter(|&o| !w.karte.frei(o)) {
            for ziel in (0..4).map(|k| k as f32 * 1.57 + 0.3).map(|a| [haus[0] + 11. * a.sin(), haus[1] + 11. * a.cos()]).filter(|&o| w.karte.gut(o)) {
                zahl += 1;
                let mut w = w.clone();
                let m = w.leute.last_mut().unwrap();
                (m.ort, m.drin, m.rest, m.arbeit, m.pfad) = (von, None, 0., None, vec![ziel]);
                m.plan = [Tun::Geh(ziel), Tun::Tu(Haltung::Stehen, 90., Wirkung::Nichts)].into();
                let mut still = 0;
                let frei = (0..200).any(|_| {
                    let vorher = w.wer(id).unwrap().ort;
                    w.schritt();
                    let m = w.wer(id).unwrap();
                    lang = lang.max(m.pfad.len());
                    still += (abstand(m.ort, vorher) < 0.003) as u32;
                    w.karte.frei(m.ort)
                });
                if !frei || still > 40 {
                    fest.push((von, ziel, w.wer(id).unwrap().ort, still));
                }
            }
        }
        assert!(zahl > 600 && fest.is_empty() && lang < 12, "{} von {zahl} hängen fest, längster Weg {lang}: {fest:?}", fest.len());
    }
    /// The sawyer stands at his trestle, and past him others go: made room for, one stood askew before the trestle and looked for the same way every second, for ever.
    #[test]
    fn am_saegebock_kommt_jeder_vorbei() {
        let mut w = Welt::neu(1);
        w.zeit = 0.4 * crate::TAG as f64;
        w.leute.truncate(2);
        // Where the trestle lies between the fields matters, so whole fields only.
        let frei = |o: Ort| (-6..=6).all(|x| (-6..=11).all(|y| w.karte.gut([o[0] + x as f32, o[1] + y as f32])));
        let o = (0..3600).map(|k| [(k % 60) as f32 - 30.5, (k / 60) as f32 - 30.5]).filter(|o| o[0].hypot(o[1]) > 18.).find(|&o| frei(o)).unwrap();
        let bei = |x: f32, y: f32| [o[0] + x, o[1] + y];
        w.stelle_hin(Saege, bei(0.044418, -0.268803), 1.6);
        w.nach_dem_laden();
        let (a, id) = (w.leute[0].id, w.leute[1].id);
        (w.leute[0].ort, w.leute[0].drin, w.leute[0].arbeit) = (bei(0.24435, -0.274006), None, None);
        w.leute[0].plan = [Tun::Tu(Haltung::Saegen, 999., Wirkung::Nichts)].into();
        let (mut fest, mut zahl) = (Vec::new(), 0);
        for (k, q) in (0..9).flat_map(|k| (0..9).map(move |q| (k, q))) {
            let (von, ziel) = (bei(-0.4 + 0.05 * k as f32, -1.6 + 0.05 * q as f32), bei(0., 9.));
            if !w.karte.frei(von) || !w.karte.gut(ziel) {
                continue;
            }
            zahl += 1;
            let mut w = w.clone();
            let m = &mut w.leute[1];
            (m.ort, m.drin, m.rest, m.arbeit, m.blick) = (von, None, 0., None, 0.);
            m.pfad.clear();
            m.plan = [Tun::Geh(ziel), Tun::Tu(Haltung::Stehen, 90., Wirkung::Nichts)].into();
            let (mut still, mut lang) = (0, 0);
            for _ in 0..250 {
                let vorher = w.wer(id).unwrap().ort;
                w.schritt();
                let m = w.wer(id).unwrap();
                if m.haltung != Haltung::Gehen {
                    break;
                }
                still = if abstand(m.ort, vorher) < 0.003 { still + 1 } else { 0 };
                lang = lang.max(still);
            }
            if lang > 70 {
                fest.push((von, ziel, w.wer(id).unwrap().ort, lang));
            }
        }
        assert!(w.wer(a).is_some() && zahl > 40 && fest.is_empty(), "{} von {zahl} hängen fest: {fest:?}", fest.len());
    }
    /// One piece of a wall is still to be built, and more come to help than have room beside it.
    #[test]
    fn keiner_mauert_im_nachbarstueck() {
        let mut w = Welt::neu(1);
        let m = [21., 21.];
        let ids = [-5., 0., 5.].map(|x| w.stelle_hin(crate::Art::Mauer, [m[0] + x, m[1]], 0.));
        let b = w.bau_mut(ids[1]).unwrap();
        (b.fortschritt, b.stufe) = (0.5, 1);
        b.wehr.as_mut().unwrap().steht = None;
        w.nach_dem_laden();
        w.leute.iter_mut().for_each(|x| (x.ort, x.drin) = ([-60., -60.], Some(0)));
        let b = w.bau(ids[1]).unwrap().clone();
        let mut da = 0;
        for i in 0..w.leute.len() {
            let mut ich = w.leute[i].clone();
            (ich.ort, ich.drin) = ([m[0] + 9., m[1] + 3.], None);
            let mut p = Plan::default();
            if !w.baue(&ich, &b, &mut p, Wirkung::Bauen(b.id)) {
                break;
            }
            let Some(Tun::Geh(z)) = p.front().cloned() else { panic!() };
            assert!(w.karte.frei(z), "{da}: {z:?}");
            (w.leute[i].ort, w.leute[i].drin) = (z, None);
            da += 1;
        }
        assert!(da >= 3, "{da}");
    }
    #[test]
    fn nach_dem_baecker() {
        let mut w = Welt::neu(1);
        let id = w.stelle_hin(Backstube, [24., 12.], 0.);
        let m = w.leute.iter_mut().find(|m| m.tauglich()).unwrap();
        m.arbeit = Some(id);
        let (wer, hh) = (m.id, m.haushalt);
        w.sterben(wer, crate::welt::Tod::Kampf);
        assert!(w.haushalt(hh).unwrap().trauer > 0.);
        let nachfolger = w.dorf().find(|m| m.tauglich()).unwrap().id;
        w.befehl(crate::Befehl::Umsetzen { mensch: nachfolger, bau: Some(id) }).unwrap();
        w.bau_mut(id).unwrap().betrieb = Betrieb::Immer;
        w.bau_mut(id).unwrap().lager[Mehl] = 12;
        w.buch.rein[Mehl as usize] += 12;
        let mut pausen = [0.; 4];
        let mut teig = [0.; 4];
        for i in 0..38300 {
            w.schritt();
            let tag = w.tag() as usize;
            if tag > 3 {
                break;
            }
            if i % 100 == 0 {
                w.bilanz().unwrap()
            }
            if i == 29000 {
                w.bau_mut(id).unwrap().lager[Mehl] += 4;
                w.buch.rein[Mehl as usize] += 4;
            }
            if i == 4000 {
                w = Welt::laden(&w.speichern()).unwrap();
            }
            if tag == 0 {
                assert_eq!(w.geschichte.gemacht[Brot as usize], 0);
            }
            let m = w.wer(nachfolger).unwrap();
            if m.haltung == Haltung::Suchen && m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Rezept(_)))) {
                pausen[tag] += crate::SCHRITT;
            }
            if m.haltung == Haltung::Kneten {
                teig[tag] += crate::SCHRITT;
            }
        }
        assert_eq!(teig[0], 0.);
        assert!(pausen[1] > 10. && pausen[2] > 5. && pausen[3] == 0. && teig[3] > 0., "{pausen:?} {teig:?}");
    }
    /// The wheel of a barrow stops before the stones round the floor of a saw.
    #[test]
    fn die_karre_haelt_vor_dem_saegesockel() {
        let mut w = Welt::neu(1);
        w.land.baeume.clear();
        let id = w.stelle_hin(Saege, [25., 26.], 0.4);
        w.schritt();
        let b = w.bau(id).unwrap().clone();
        for x in [b.tuer(), b.welt([3.4, 1.]), b.welt([-3.4, -1.])] {
            let o = w.karrenplatz(x, Some(b.ort));
            let l = abstand(o, b.ort);
            let rad = [0, 1].map(|k| o[k] + (b.ort[k] - o[k]) / l * 1.91);
            let frei = crate::platz::abstand_kasten(rad, &(b.ort, b.dreh, b.mass())).1;
            assert!(frei > 0.5, "das Rad steht {frei:.2} m vor dem Boden");
            assert!(crate::platz::abstand_kasten(o, &(b.ort, b.dreh, b.mass())).1 < 2.8, "zu weit weg");
        }
    }
    #[test]
    fn am_stand_nur_kaufen_was_da_ist() {
        let mut w = Welt::neu(1);
        let id = w.stelle_hin(Marktplatz, [24., 12.], 0.);
        let mut m = w.leute.remove(0);
        let heim = w.heim(m.haushalt);
        w.staende.push(crate::markt::Stand { ware: Brot, platz: [24., 17.8], blick: [24., 12.], wer: None, da: true, ab: 0. });
        w.leute.clear();
        let mut p = Plan::new();
        // Just to look one comes from this far on market day only.
        assert!(!w.marktgang(&m, &mut p));
        let jetzt = std::mem::replace(&mut w.zeit, 3.4 * crate::TAG as f64);
        assert!(w.marktgang(&m, &mut p));
        w.zeit = jetzt;
        assert!(p.iter().any(|t| matches!(t, Tun::Tu(Haltung::Reden, ..))));
        assert!(!p.iter().any(|t| matches!(t, Tun::Tu(Haltung::Kaufen, ..))));
        w.bau_mut(id).unwrap().lager[Brot] = 1;
        w.bau_mut(heim).unwrap().lager[Kohl] = 2;
        w.buch.rein[Brot as usize] += 1;
        w.buch.rein[Kohl as usize] += 2;
        // Nobody buys at a stall that is still being put up.
        p.clear();
        w.staende[0].ab = w.zeit + 5.;
        w.marktgang(&m, &mut p);
        assert!(!p.iter().any(|t| matches!(t, Tun::Tu(Haltung::Kaufen, ..))));
        w.staende[0].ab = 0.;
        p.clear();
        assert!(w.marktgang(&m, &mut p));
        w.merke(&p, 1);
        assert_eq!(w.uebrig(w.bau(id).unwrap(), Brot), 0);
        m.plan = p;
        w.leute.push(m);
        let mut hand = false;
        for _ in 0..1200 {
            w.schritt();
            w.bilanz().unwrap();
            if w.leute[0].traegt == Some((Brot, 1)) {
                hand = true;
                assert_eq!(w.bau(id).unwrap().lager[Brot] + w.bau(heim).unwrap().lager[Brot], 0);
            }
            if w.bau(heim).unwrap().lager[Brot] > 0 {
                break;
            }
        }
        assert!(hand);
        assert_eq!(w.bau(heim).unwrap().lager[Brot], 1);
        let m = w.leute.remove(0);
        let mut p = Plan::new();
        w.besorgung(&m, &mut p);
        assert!(!p.iter().any(|t| matches!(t,Tun::Tu(_,_,Wirkung::Nimm(_,w,_)) if w.essbar())));
    }
}
