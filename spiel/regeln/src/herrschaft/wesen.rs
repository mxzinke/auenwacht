//! Who they are: name, arms, family, and eight traits. Each of the traits shows in what they do.
use super::Seite;
use super::platz::Landstrich;
use crate::leute::Wer;
use crate::welt::{NAMEN_F, NAMEN_M};
use crate::{Ware, Zufall};
use serde::{Deserialize, Serialize};

/// What they want from life.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub enum Trachten {
    Land,
    Taler,
    Ansehen,
    #[default]
    Ruhe,
}
/// How they make war, if they make it.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub enum Kriegsart {
    /// By night after the cattle, and off again.
    #[default]
    Viehdieb,
    /// Slowly, with everything, before the gate.
    Belagerer,
    /// With letters and drums, and rarely in earnest.
    Droher,
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Wesen {
    pub ueberfluss: Ware,
    pub mangel: Ware,
    pub ziel: Trachten,
    /// 0 waits until nothing can go wrong, 1 tries it with half the chance.
    pub wagemut: f32,
    /// 0 forgets in a season, 1 in years.
    pub gedaechtnis: f32,
    /// How much a promise is worth.
    pub wort: f32,
    pub kriegsart: Kriegsart,
    pub erbfeind: Option<Seite>,
}
/// The figure on the shield, drawn by the picture.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub enum Figur {
    #[default]
    Hirsch,
    Rabe,
    Fisch,
    Eiche,
    Rad,
    Stern,
    Widder,
    Turm,
}
impl Figur {
    pub const ALLE: [Figur; 8] = [Figur::Hirsch, Figur::Rabe, Figur::Fisch, Figur::Eiche, Figur::Rad, Figur::Stern, Figur::Widder, Figur::Turm];
}
/// How the field is divided.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub enum Teilung {
    #[default]
    Ganz,
    Gespalten,
    Geteilt,
    Schraeg,
}
/// The cloths of the picture, none of them the blue of the player.
pub const TUECHER: [&str; 6] = ["rot", "gruen", "gelb", "violett", "schwarz", "weiss"];
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub struct Wappen {
    pub figur: Figur,
    pub teilung: Teilung,
    /// Two of `TUECHER`, the first one is the coat of their people.
    pub tuch: [u8; 2],
}
#[derive(Clone, PartialEq, Default, Debug, Serialize, Deserialize)]
pub struct Person {
    pub name: String,
    pub wer: Wer,
    pub gesicht: u8,
    pub alter: u8,
    /// Married away, to whom.
    pub vergeben: Option<Seite>,
}
/// The lord, wife or husband, and at most three children. The eldest inherits.
#[derive(Clone, PartialEq, Default, Debug, Serialize, Deserialize)]
pub struct Haus {
    pub herr: Person,
    pub gatte: Option<Person>,
    pub kinder: Vec<Person>,
}
impl Haus {
    /// Who follows: the eldest child that has not married away.
    pub fn erbe(&self) -> Option<&Person> {
        self.kinder.iter().filter(|k| k.vergeben.is_none()).max_by_key(|k| k.alter)
    }
}
/// Names of houses, as they stand on a map.
const HAEUSER: [&str; 12] =
    ["Falkenried", "Rabenstein", "Eschenau", "Birkenfels", "Moorhausen", "Lindach", "Hohenwart", "Steinbrück", "Wolfstann", "Erlengrund", "Kranichsee", "Dornburg"];

pub(super) struct Geburt {
    pub name: &'static str,
    pub wappen: Wappen,
    pub haus: Haus,
    pub wesen: Wesen,
}
/// Number `nr` of `alle` lordships. Neighbours never get the same aim, figure or cloth.
pub(super) fn geburt(z: &mut Zufall, nr: usize, alle: usize, versatz: usize, strich: Landstrich) -> Geburt {
    let mensch = |z: &mut Zufall, wer: Wer, alter: u8| {
        let mann = wer == Wer::Mann || wer == Wer::Kind && z.zahl() < 0.5;
        let name = if mann { NAMEN_M[z.unter(NAMEN_M.len())] } else { NAMEN_F[z.unter(NAMEN_F.len())] };
        // A child keeps whether it is a girl or a boy for the day it is grown.
        let wer = if alter < 14 {
            Wer::Kind
        } else if mann {
            Wer::Mann
        } else {
            Wer::Frau
        };
        Person { name: name.into(), wer, gesicht: z.unter(crate::leute::koepfe(wer) as usize) as u8, alter, vergeben: None }
    };
    let name = HAEUSER[(versatz + nr * 5) % HAEUSER.len()];
    let frau = z.zahl() < 0.4;
    let alter = 30 + z.unter(30) as u8;
    let (selbst, andere) = if frau { (Wer::Frau, Wer::Mann) } else { (Wer::Mann, Wer::Frau) };
    let herr = mensch(z, selbst, alter);
    let gatte = (z.zahl() < 0.8).then(|| mensch(z, andere, alter.saturating_sub(4)));
    let kinder = (0..z.unter(4)).map(|k| mensch(z, Wer::Kind, (alter - 22).saturating_sub(3 * k as u8).max(1))).collect();
    let figur = Figur::ALLE[(versatz + nr * 3) % Figur::ALLE.len()];
    let tuch = (versatz + nr) % TUECHER.len();
    let wappen = Wappen {
        figur,
        teilung: [Teilung::Ganz, Teilung::Gespalten, Teilung::Geteilt, Teilung::Schraeg][z.unter(4)],
        tuch: [tuch as u8, ((tuch + 2 + z.unter(3)) % TUECHER.len()) as u8],
    };
    let [ueberfluss, mangel] = strich.waren();
    let ziel = [Trachten::Land, Trachten::Taler, Trachten::Ansehen, Trachten::Ruhe][(versatz + nr) % 4];
    let kriegsart = [Kriegsart::Viehdieb, Kriegsart::Belagerer, Kriegsart::Droher][(versatz / 4 + nr) % 3];
    // Two of them have hated each other since anybody can remember.
    let erbfeind = (alle > 2 && nr < 2).then(|| Seite::Herr(1 - nr as u8));
    let wesen = Wesen { ueberfluss, mangel, ziel, wagemut: z.zwischen(0.15, 0.95), gedaechtnis: z.zahl(), wort: z.zwischen(0.2, 1.), kriegsart, erbfeind };
    Geburt { name, wappen, haus: Haus { herr, gatte, kinder }, wesen }
}
