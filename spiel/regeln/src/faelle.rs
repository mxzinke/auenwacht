//! What the people have among themselves: who comes, with whom, where, when it can happen, and what every way out costs and leaves behind.
//! Both sides have a point. The words stand under the same numbers in bild/src/texte/faelle.rs; saves remember them, so new ones go to the end.
use crate::bauen::Art::{self, *};
use crate::gelegenheit::{Fall, Folge, Gelegenheit, Ruf, Seite, Weg};
use crate::klein::Wo;
use crate::leute::{Mensch, Wer as Person};
use crate::wunsch::Rang;
use crate::{Ware, Ware::*, Welt, abstand};
use serde::{Deserialize, Serialize};

/// Never the same matter twice in a row.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Thema {
    Wasser,
    Laerm,
    Erbe,
    Grenze,
    Lehre,
    Liebe,
    Diebstahl,
    Schuld,
    Glaube,
    Land,
    Wetter,
    Arbeit,
    Kinder,
    Fremde,
    Handel,
    Vieh,
    Ehre,
    Haus,
    Wald,
    Fest,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wer {
    Alle,
    /// Somebody who works there.
    In(Art),
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mit {
    Keiner,
    /// From another house.
    Nachbar,
    /// From another house, and works there.
    In(Art),
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wenn {
    Hat(Art),
    Einwohner(usize),
    Zehnt,
    Ausschank,
    Ernte,
    Regen,
    Alt,
    Hell,
    AmBach,
    Tochter2,
    Ledig,
    /// So many loads in the stores.
    Da(Ware, u32),
    Taler(i32),
    /// Spring 0, summer 1, autumn 2, winter 3.
    Jahr(u32),
    NichtWinter,
    /// From this day on, counted from nought.
    Ab(u32),
    Nass,
    /// Between these hours, over midnight too.
    Uhr(f32, f32),
    Rang(Rang),
    Ruf(Ruf),
    /// Both live in houses; the one who comes lives in a tent.
    Haeuser,
    Zelt,
    /// The other one lives in a tent.
    Zelt2,
    /// Tents around a cart, before there is a castle; or that is behind us, and there is a well and a gate.
    ImLager,
    ImDorf,
    /// There is a child in the first house, or in the other one.
    Kind,
    Kind2,
    /// No scarecrow stands yet on the field where the one who comes works.
    OhneScheuche,
    /// The two houses do not talk to each other, or are friends.
    Feinde,
    Freunde,
}
/// What in the village is behind a quarrel: something one can see, and mostly something one can change.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Woran {
    /// The two doors stand close together.
    Nah,
    /// One of them has no roof of their own.
    KeinDach,
    /// Too many heads under one roof.
    Voll,
    /// There is none of these yet.
    Fehlt(Art),
    /// There is one of these, and too many who want it.
    NurEins(Art),
    /// They live right beside one.
    Bei(Art),
    /// Less than so many loads in store.
    Knapp(Ware, u16),
    /// The food does not last long.
    Hunger,
    /// More work than hands.
    Haende,
    /// The two cannot stand each other, or one was given what the other was not.
    Zwist,
    Freunde,
    Steuer,
    /// A levy on earnings is due at the next collection.
    Abgabe,
    /// Less in the chest than the lord wants to keep back.
    Ruecklage,
    /// The village is out of humour with the lord.
    Unmut,
    Krank,
    /// We have enough, and others come for it.
    Genug,
    /// They owe the lord thanks.
    Dank,
    /// What people say of the lord.
    Name,
    /// The season or the weather, see `wenn`.
    Zeit,
}
#[derive(Clone, Copy, Debug)]
pub struct W {
    pub taler: i32,
    pub ware: Option<(Ware, u16)>,
    pub folgen: &'static [Folge],
}
#[derive(Clone, Copy, Debug)]
pub struct Klage {
    pub thema: Thema,
    pub wer: Wer,
    pub mit: Mit,
    pub wo: Wo,
    pub wenn: &'static [Wenn],
    /// What in the village it comes of, the first of these that holds. Without any it never comes up by itself.
    pub woran: &'static [Woran],
    /// Only comes of another one, with the same people.
    pub danach: bool,
    /// Real seconds until it is too late; 0 if it does not hurry.
    pub frist: f32,
    pub wege: &'static [W],
    /// How they settle it without the lord, or what comes of doing nothing.
    pub sonst: &'static [Folge],
}
pub(crate) const fn er(x: f32) -> Folge {
    Folge::Dank(Seite::Er, x)
}
const fn sie(x: f32) -> Folge {
    Folge::Dank(Seite::Sie, x)
}
const fn dann(k: u8, tage: f32) -> Folge {
    Folge::Spaeter(Fall::Dorf(k), tage)
}
pub(crate) const fn w(folgen: &'static [Folge]) -> W {
    W { taler: 0, ware: None, folgen }
}
pub(crate) const fn kostet(taler: i32, w: W) -> W {
    W { taler, ..w }
}
pub(crate) const fn gibt(x: Ware, n: u16, w: W) -> W {
    W { ware: Some((x, n)), ..w }
}
use Folge::{Bund, DankAllen as Alle, Ruf as R, Taler as T, Ware as G};
use Ruf::*;
use Wenn::*;
const K: Klage = Klage { thema: Thema::Haus, wer: Wer::Alle, mit: Mit::Nachbar, wo: Wo::Hier, wenn: &[], woran: &[], danach: false, frist: 0., wege: &[], sonst: &[] };

/// Metres between two doors where every word is heard, and to a workshop whose noise comes in at the window.
const NAH: f32 = 17.;
const NEBENAN: f32 = 26.;
/// So many heads are too many for one room, and with fewer suppers than this in store everybody counts the loaves.
const VOLL: usize = 6;
pub(crate) const KNAPP: f32 = 7.;
/// From here on two houses pick a quarrel over nothing, and so much more thanks in one house than in the other is envied.
const ZWIST: f32 = 0.12;
const NEID: f32 = 0.25;

/// Small matters nobody goes to the lord with: where a bench stands, whose turn it is at the grindstone, who sits next to whom. The players
/// clicked them away. What is left has a price, a wrong or a danger to it.
#[rustfmt::skip]
pub const UNTER_SICH: &[u8] = &[
    0, 1, 2, 4, 5, 6, 8, 9, 10, 17, 22, 23, 25, 26, 29, 30, 32, 34, 35, 37, 39, 43, 44, 45, 51, 52, 53, 55, 57, 58,
    64, 67, 69, 72, 73, 74, 75, 76, 78, 79, 80, 81, 82, 85, 86, 87, 88, 89, 91, 92, 93, 94, 96, 97, 98, 99,
    100, 101, 102, 103, 104, 105, 106, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125,
    126, 127, 128, 129, 130, 131, 132, 133, 135, 136, 137, 138, 139, 140, 142,
];
/// Somebody cannot sleep because of it: these come by night and only then.
pub(crate) const NACHTS: Wenn = Uhr(22., 4.5);

// Those that others follow from.
pub const ZAUN2: u8 = 4;
pub const GESELLE: u8 = 10;
pub const MITGIFT: u8 = 12;
pub const SCHEITE2: u8 = 14;
pub const STUNDUNG: u8 = 16;
pub const RUECKZAHLUNG: u8 = 17;
pub const DOPPELBODEN: u8 = 19;
pub const FAMILIE2: u8 = 25;
pub const HONIG: u8 = 28;
pub const BECHER: u8 = 60;
pub const SPOTT: u8 = 71;
pub const WIEGE: u8 = 72;
/// The third answer puts up a scarecrow, and with one on the field nobody asks any more.
pub const KRAEHEN: u8 = 84;
pub const WOLFSNACHT: u8 = 95;
pub const HAUS: u8 = 77;
pub const ERNTEHILFE: u8 = 56;

pub const STEUERHILFE: u8 = 143;
pub const ESSE: u8 = 144;
pub const NACHTSOLD: u8 = 145;
pub const RUNDE: u8 = 148;
pub const MEHR_STEUER: u8 = 150;
pub const LESESTEINE: u8 = 151;
pub const ERBAXT: u8 = 152;

pub const FAELLE: &[Klage] = &[
    // 0 Both want their tent by the fire.
    Klage {
        thema: Thema::Haus,
        woran: &[Woran::KeinDach],
        wo: Wo::Burg,
        wenn: &[Zelt],
        wege: &[
            w(&[er(0.3), sie(-0.2), Bund(-0.3), R(Mild)]),
            w(&[er(-0.2), sie(0.2), Bund(-0.2), R(Gerecht)]),
            gibt(Brennholz, 3, w(&[er(0.2), sie(0.15), Bund(0.2), R(Freigebig)])),
        ],
        sonst: &[Bund(-0.2)],
        ..K
    },
    // 1 Chops wood before sunrise.
    Klage {
        thema: Thema::Laerm,
        woran: &[Woran::Nah, Woran::Zwist],
        wo: Wo::Drueben,
        wege: &[
            w(&[er(0.25), sie(-0.2), G(Brennholz, -2), R(Mild)]),
            w(&[er(-0.25), sie(0.2), G(Brennholz, 2), R(Streng)]),
            kostet(2, w(&[er(0.15), sie(0.05), Bund(0.2), R(Gerecht)])),
        ],
        sonst: &[Bund(-0.25)],
        ..K
    },
    // 2 The big pike.
    Klage {
        thema: Thema::Arbeit,
        woran: &[Woran::Hunger, Woran::Zwist],
        wer: Wer::In(Fischer),
        wo: Wo::Arbeit,
        wenn: &[Hat(Fischer)],
        wege: &[w(&[er(0.35), sie(-0.15), Bund(-0.15), R(Freigebig)]), w(&[er(-0.2), sie(0.2), Alle(0.06), G(Fisch, 3)])],
        sonst: &[G(Fisch, 1), Bund(-0.1)],
        ..K
    },
    // 3 The fence has moved.
    Klage {
        thema: Thema::Grenze,
        woran: &[Woran::Nah],
        wo: Wo::Tuer,
        wenn: &[Haeuser],
        wege: &[w(&[er(0.3), sie(-0.3), Bund(-0.3), R(Streng)]), w(&[er(-0.3), sie(0.25), Bund(-0.3)]), kostet(3, w(&[er(0.1), sie(0.05), Bund(0.15), R(Gerecht)]))],
        sonst: &[Bund(-0.35)],
        ..K
    },
    // 4 ... and moves again by night.
    Klage {
        thema: Thema::Grenze,
        woran: &[Woran::Nah],
        wo: Wo::Tuer,
        wege: &[w(&[er(0.25), sie(-0.4), T(3), R(Streng), Bund(-0.2)]), kostet(2, w(&[er(0.05), sie(0.1), Bund(0.5), R(Gerecht)])), w(&[er(-0.25), sie(0.2), R(Mild), Bund(-0.1)])],
        sonst: &[Bund(-0.4)],
        ..K
    },
    // 5 Who draws water first?
    Klage {
        thema: Thema::Wasser,
        woran: &[Woran::Fehlt(Brunnenhaus)],
        wo: Wo::Brunnen,
        wenn: &[ImDorf, Uhr(6., 12.)],
        wege: &[w(&[er(0.2), sie(-0.2), Bund(-0.15), R(Streng)]), w(&[er(-0.15), sie(0.15), R(Gerecht)]), gibt(Bretter, 2, w(&[er(0.15), sie(0.15), Alle(0.05), Bund(0.2)]))],
        sonst: &[Bund(-0.2)],
        ..K
    },
    // 6 Lye in the brook, and no fish bites.
    Klage {
        thema: Thema::Wasser,
        woran: &[Woran::NurEins(Fischer)],
        wer: Wer::In(Fischer),
        wo: Wo::Ufer,
        wenn: &[Hat(Fischer), NichtWinter],
        wege: &[
            w(&[er(0.25), sie(-0.25), G(Fisch, 2), Bund(-0.2)]),
            w(&[er(-0.25), sie(0.2), G(Fisch, -2), Bund(-0.2)]),
            gibt(Bretter, 3, w(&[er(0.15), sie(0.3), Bund(0.3), R(Freigebig)])),
        ],
        sonst: &[G(Fisch, -1), Bund(-0.2)],
        ..K
    },
    // 7 The old oak.
    Klage {
        thema: Thema::Wald,
        woran: &[Woran::Knapp(Stamm, 8)],
        wer: Wer::In(Holzfaeller),
        wo: Wo::Wald,
        wenn: &[Hat(Holzfaeller)],
        wege: &[w(&[er(0.2), sie(-0.3), G(Stamm, 2), Bund(-0.2)]), w(&[er(-0.2), sie(0.25), Alle(0.04), R(Mild)])],
        sonst: &[Bund(-0.15)],
        ..K
    },
    // 8 Two suitors for the last boards.
    Klage {
        thema: Thema::Haus,
        woran: &[Woran::Knapp(Bretter, 12)],
        wo: Wo::Lager,
        wenn: &[Haeuser, Da(Bretter, 6)],
        wege: &[
            gibt(Bretter, 3, w(&[er(0.35), sie(-0.2), Bund(-0.15), R(Gerecht)])),
            gibt(Bretter, 3, w(&[er(-0.25), sie(0.35), Bund(-0.15), R(Mild)])),
            w(&[er(-0.15), sie(-0.15), Bund(0.15), R(Geizig)]),
        ],
        sonst: &[Bund(-0.2)],
        ..K
    },
    // 9 The eldest wants to learn a trade, and is needed at home.
    Klage {
        thema: Thema::Lehre,
        woran: &[Woran::Haende],
        wo: Wo::Tuer,
        wenn: &[Kind],
        wege: &[
            w(&[er(-0.2), sie(0.35), Bund(0.15), dann(GESELLE, 2.5)]),
            w(&[er(0.25), sie(-0.25), Bund(-0.15)]),
            kostet(3, w(&[er(0.2), sie(0.2), Bund(0.1), R(Freigebig), dann(GESELLE, 3.)])),
        ],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 10 He can do it now: stay with the master, or a bench of his own?
    Klage {
        thema: Thema::Lehre,
        wo: Wo::Drueben,
        danach: true,
        wege: &[w(&[er(-0.15), sie(0.3), G(Bretter, 2), Bund(0.1)]), kostet(4, w(&[er(0.45), sie(-0.2), Bund(-0.1), R(Freigebig)]))],
        sonst: &[Bund(0.1)],
        ..K
    },
    // 11 They meet by the water, and nobody may know.
    Klage {
        thema: Thema::Liebe,
        woran: &[Woran::Nah],
        wo: Wo::Ufer,
        wenn: &[Uhr(9., 21.), Ledig],
        wege: &[
            w(&[er(0.35), sie(0.2), Alle(-0.06), Bund(0.2), R(Mild), dann(MITGIFT, 1.8)]),
            w(&[er(-0.1), sie(0.1), R(Gerecht), Bund(0.05)]),
            w(&[er(-0.35), sie(-0.25), Bund(-0.3), R(Streng)]),
        ],
        sonst: &[Bund(0.1), dann(MITGIFT, 2.5)],
        ..K
    },
    // 12 The parents want a dowry.
    Klage {
        thema: Thema::Liebe,
        wo: Wo::Tuer,
        wenn: &[Ledig],
        danach: true,
        wege: &[kostet(6, w(&[er(0.5), sie(0.5), Bund(0.6), R(Freigebig)])), w(&[er(0.3), sie(-0.2), Bund(0.2), R(Streng)]), w(&[er(-0.3), sie(0.1), Bund(-0.1), R(Geizig)])],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 13 Firewood is gone every night.
    Klage {
        thema: Thema::Diebstahl,
        woran: &[Woran::Knapp(Brennholz, 10)],
        wo: Wo::Drueben,
        wenn: &[Haeuser, Tochter2],
        wege: &[
            w(&[er(0.3), sie(-0.4), T(2), Bund(-0.4), R(Streng), dann(SCHEITE2, 2.)]),
            gibt(Brennholz, 3, w(&[er(0.1), sie(0.4), Bund(0.05), R(Mild), dann(SCHEITE2, 2.)])),
            w(&[er(0.15), sie(-0.1), Bund(0.25), R(Gerecht)]),
        ],
        sonst: &[Bund(-0.4), dann(SCHEITE2, 2.)],
        ..K
    },
    // 14 ... and again.
    Klage {
        thema: Thema::Diebstahl,
        wo: Wo::Lager,
        danach: true,
        wege: &[
            w(&[er(0.25), sie(-0.5), Bund(-0.3), Alle(0.04), R(Streng)]),
            gibt(Brennholz, 5, w(&[er(-0.1), sie(0.5), Bund(0.1), R(Freigebig)])),
            w(&[er(0.05), sie(-0.15), G(Brennholz, 4), Bund(0.2), R(Gerecht)]),
        ],
        sonst: &[G(Brennholz, -3), Bund(-0.3)],
        ..K
    },
    // 15 Lent and never seen again.
    Klage {
        thema: Thema::Schuld,
        woran: &[Woran::Steuer, Woran::Zwist],
        wo: Wo::Drueben,
        wenn: &[Haeuser, Ab(1)],
        wege: &[
            w(&[er(0.3), sie(-0.35), Bund(-0.3), R(Streng)]),
            w(&[er(-0.2), sie(0.25), R(Mild), dann(STUNDUNG, 2.)]),
            kostet(3, w(&[er(0.2), sie(0.3), Bund(0.2), R(Freigebig), dann(RUECKZAHLUNG, 2.5)])),
        ],
        sonst: &[Bund(-0.3), dann(STUNDUNG, 2.)],
        ..K
    },
    // 16 The time is up, and the purse is still empty.
    Klage {
        thema: Thema::Schuld,
        wo: Wo::Drueben,
        danach: true,
        wege: &[
            w(&[er(0.3), sie(-0.3), Bund(-0.2), R(Streng)]),
            w(&[er(0.1), sie(0.05), Bund(0.35), R(Gerecht), G(Brennholz, -1)]),
            w(&[er(-0.4), sie(0.35), Bund(-0.2), R(Mild)]),
        ],
        sonst: &[Bund(-0.3)],
        ..K
    },
    // 17 It comes back to the lord.
    Klage {
        thema: Thema::Schuld,
        wo: Wo::Burg,
        danach: true,
        wege: &[w(&[T(4), sie(0.05), R(Gerecht)]), w(&[er(-0.05), sie(0.4), Bund(0.15), R(Freigebig)])],
        sonst: &[T(4)],
        ..K
    },
    // 18 Aunt's chest.
    Klage {
        thema: Thema::Erbe,
        woran: &[Woran::Zwist],
        wo: Wo::Drueben,
        wenn: &[Haeuser],
        wege: &[
            w(&[er(0.35), sie(-0.35), Bund(-0.35), dann(DOPPELBODEN, 1.4)]),
            w(&[er(-0.35), sie(0.3), Bund(-0.35), dann(DOPPELBODEN, 1.4)]),
            w(&[er(-0.05), sie(-0.1), T(2), Bund(0.1), R(Gerecht)]),
        ],
        sonst: &[Bund(-0.4)],
        ..K
    },
    // 19 It has a false bottom.
    Klage {
        thema: Thema::Erbe,
        wo: Wo::Hier,
        danach: true,
        wege: &[w(&[er(0.35), sie(-0.35), Bund(-0.3)]), w(&[er(0.1), sie(0.25), Bund(0.5), R(Gerecht)]), w(&[er(-0.25), sie(-0.1), T(6), R(Geizig)])],
        sonst: &[Bund(-0.2)],
        ..K
    },
    // 20 Bad talk.
    Klage {
        thema: Thema::Ehre,
        woran: &[Woran::Zwist],
        wo: Wo::Brunnen,
        wege: &[
            w(&[er(0.35), sie(-0.35), Bund(-0.25), R(Streng), dann(SPOTT, 1.5)]),
            w(&[er(0.05), sie(0.05), Bund(0.3), R(Gerecht)]),
            w(&[er(-0.3), sie(0.15), Bund(-0.2), dann(SPOTT, 1.5)]),
        ],
        sonst: &[Bund(-0.35), dann(SPOTT, 1.5)],
        ..K
    },
    // 21 Hens in the seedlings.
    Klage {
        thema: Thema::Vieh,
        woran: &[Woran::Nah],
        wo: Wo::Tuer,
        wenn: &[Haeuser, Jahr(0)],
        wege: &[
            w(&[er(0.25), sie(-0.2), G(Kohl, 2), Bund(-0.1), R(Gerecht)]),
            gibt(Bretter, 2, w(&[er(0.2), sie(0.2), Bund(0.2), R(Freigebig)])),
            w(&[er(-0.25), sie(0.15), Bund(-0.25), R(Mild)]),
        ],
        sonst: &[G(Kohl, -1), Bund(-0.25)],
        ..K
    },
    // 22 An hour less today?
    Klage {
        thema: Thema::Arbeit,
        woran: &[Woran::Unmut],
        mit: Mit::Keiner,
        wo: Wo::Arbeit,
        wenn: &[Uhr(13., 17.)],
        wege: &[w(&[er(0.2), Alle(0.1), G(Brennholz, -3), R(Mild)]), w(&[er(-0.15), Alle(-0.04), G(Brennholz, 3), R(Streng)])],
        ..K
    },
    // 23 A cross by the way, or a roof over the bench.
    Klage {
        thema: Thema::Glaube,
        woran: &[Woran::Fehlt(Stadtkirche)],
        wo: Wo::Burg,
        wenn: &[ImDorf, Da(Bretter, 4)],
        wege: &[gibt(Bretter, 2, w(&[er(0.4), sie(-0.15), Alle(0.04)])), gibt(Bretter, 2, w(&[er(-0.2), sie(0.35), Alle(0.04)])), w(&[er(-0.15), sie(-0.1), R(Geizig)])],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 24 A wet family sits by the road.
    Klage {
        thema: Thema::Fremde,
        woran: &[Woran::Genug],
        wo: Wo::Burg,
        wenn: &[Da(Fisch, 3), Hell],
        frist: 170.,
        wege: &[
            gibt(Fisch, 3, w(&[er(0.3), sie(-0.1), R(Freigebig), dann(FAMILIE2, 2.)])),
            gibt(Brennholz, 1, w(&[er(0.1), sie(0.05), R(Gerecht)])),
            w(&[er(-0.3), sie(0.2), R(Geizig)]),
        ],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 25 They have not forgotten it.
    Klage {
        thema: Thema::Fremde,
        mit: Mit::Keiner,
        wo: Wo::Burg,
        danach: true,
        wege: &[w(&[T(6), er(-0.1)]), w(&[G(Wolle, 2), er(0.1)]), w(&[er(0.3), Alle(0.06), R(Freigebig)])],
        sonst: &[T(3)],
        ..K
    },
    // 26 A trunk across the brook.
    Klage {
        thema: Thema::Land,
        woran: &[Woran::Zeit],
        wo: Wo::Ufer,
        wenn: &[NichtWinter],
        wege: &[w(&[er(0.2), sie(-0.2), G(Stamm, 2), Bund(-0.1)]), w(&[er(-0.15), sie(0.25), Alle(0.05), Bund(-0.1)])],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 27 Wild bees.
    Klage {
        thema: Thema::Land,
        woran: &[Woran::Hunger],
        wo: Wo::Wald,
        wenn: &[NichtWinter],
        wege: &[w(&[er(0.25), sie(-0.2), T(4)]), w(&[er(-0.1), sie(0.3), R(Mild), dann(HONIG, 3.)])],
        sonst: &[er(0.05), Bund(-0.1)],
        ..K
    },
    // 28 The hives are full.
    Klage {
        thema: Thema::Handel,
        wo: Wo::Wald,
        danach: true,
        wege: &[w(&[T(8), er(-0.05), R(Geizig)]), w(&[er(0.2), sie(0.2), Alle(0.12), Bund(0.2), R(Freigebig)]), w(&[er(0.35), sie(-0.15), T(3), Bund(-0.2)])],
        sonst: &[Bund(0.1)],
        ..K
    },
    // 29 Berries this side of the border, or that side.
    Klage {
        thema: Thema::Land,
        woran: &[Woran::Hunger],
        wo: Wo::Wald,
        wenn: &[Jahr(1), Kind],
        wege: &[w(&[er(0.25), sie(-0.15), G(Kohl, 2), R(Mild)]), w(&[er(-0.2), sie(0.2), R(Streng)]), kostet(2, w(&[er(0.2), sie(0.1), Bund(0.1), R(Gerecht)]))],
        ..K
    },
    // 30 The fox was here.
    Klage {
        thema: Thema::Vieh,
        woran: &[Woran::Fehlt(Wachturm)],
        wo: Wo::Tuer,
        wenn: &[Haeuser],
        wege: &[w(&[er(0.3), sie(-0.2), Bund(-0.1), T(2)]), gibt(Bretter, 2, w(&[er(0.2), sie(0.25), Bund(0.15)])), w(&[er(-0.25), sie(0.1), R(Geizig)])],
        sonst: &[er(-0.02), Bund(-0.05)],
        ..K
    },
    // 31 A storm is coming: roofs or stores?
    Klage {
        thema: Thema::Wetter,
        woran: &[Woran::Zeit],
        wo: Wo::Lager,
        wenn: &[Haeuser, Jahr(2), Regen, Da(Korn, 2), Da(Bretter, 2)],
        frist: 150.,
        wege: &[w(&[er(0.3), sie(-0.2), G(Korn, -2)]), w(&[er(-0.25), sie(0.3), G(Bretter, -2)]), kostet(4, w(&[er(0.2), sie(0.2), Alle(0.05), R(Freigebig)]))],
        sonst: &[G(Bretter, -2), G(Korn, -2)],
        ..K
    },
    // 32 Frost tonight, and everything is just coming up.
    Klage {
        thema: Thema::Wetter,
        woran: &[Woran::Zeit],
        wo: Wo::Hier,
        wenn: &[Haeuser, Jahr(0), Uhr(14., 21.), Da(Brennholz, 6)],
        frist: 170.,
        wege: &[gibt(Brennholz, 4, w(&[er(0.3), sie(-0.15), G(Kohl, 3)])), w(&[er(-0.25), sie(0.2), R(Geizig)])],
        sonst: &[G(Kohl, -2)],
        ..K
    },
    // 33 The brook runs low.
    Klage {
        thema: Thema::Wasser,
        woran: &[Woran::Zeit],
        wo: Wo::Brunnen,
        wenn: &[Jahr(1), AmBach],
        wege: &[w(&[er(0.25), sie(-0.25), G(Kohl, 3), Bund(-0.2)]), w(&[er(-0.25), sie(0.25), Alle(0.04), Bund(-0.2)]), w(&[er(-0.05), sie(-0.05), Bund(0.2), R(Gerecht)])],
        sonst: &[G(Kohl, -2), Bund(-0.2)],
        ..K
    },
    // 34 The dog barks all night.
    Klage {
        thema: Thema::Laerm,
        woran: &[Woran::Nah],
        wo: Wo::Drueben,
        wenn: &[Haeuser, NACHTS],
        wege: &[w(&[er(0.25), sie(-0.25), Bund(-0.15)]), w(&[er(-0.2), sie(0.25), Alle(0.03)]), kostet(2, w(&[er(0.1), sie(0.15), Bund(0.2), R(Gerecht)]))],
        sonst: &[Bund(-0.2)],
        ..K
    },
    // 35 Practises the fiddle by night.
    Klage {
        thema: Thema::Laerm,
        woran: &[Woran::Nah],
        wo: Wo::Tuer,
        wenn: &[NACHTS],
        wege: &[w(&[er(0.25), sie(-0.3), R(Streng)]), w(&[er(-0.25), sie(0.3), Alle(0.05), R(Mild)]), w(&[er(0.05), sie(-0.05), Bund(0.15), R(Gerecht)])],
        sonst: &[Bund(-0.2)],
        ..K
    },
    // 36 Tavern against prayers.
    Klage {
        thema: Thema::Glaube,
        woran: &[Woran::Fehlt(Stadtkirche)],
        wer: Wer::Alle,
        mit: Mit::In(Taverne),
        wo: Wo::Taverne,
        wenn: &[Hat(Taverne), Hat(Kapelle)],
        wege: &[w(&[er(0.35), sie(-0.35), T(-3), Bund(-0.2), R(Streng)]), w(&[er(-0.35), sie(0.3), T(3), Bund(-0.2)]), w(&[er(0.1), sie(-0.05), Bund(0.2), R(Gerecht)])],
        sonst: &[Bund(-0.25)],
        ..K
    },
    // 37 Will the lord be godfather?
    Klage {
        thema: Thema::Kinder,
        woran: &[Woran::Dank],
        mit: Mit::Keiner,
        wo: Wo::Burg,
        wenn: &[Kind, Taler(5)],
        wege: &[kostet(4, w(&[er(0.6), Alle(0.04), R(Freigebig)])), w(&[er(0.2), Alle(-0.05), R(Mild)]), w(&[er(-0.2), R(Gerecht)])],
        ..K
    },
    // 38 Shall the children help, or play?
    Klage {
        thema: Thema::Kinder,
        woran: &[Woran::Haende],
        wo: Wo::Hier,
        wenn: &[Kind, Kind2],
        wege: &[w(&[er(0.2), sie(-0.25), G(Brennholz, 3), R(Streng)]), w(&[er(-0.2), sie(0.25), Alle(0.04), R(Mild)]), w(&[er(0.05), sie(0.05), G(Brennholz, 1), Bund(0.1)])],
        sonst: &[Bund(-0.15)],
        ..K
    },
    // 39 A broken pot.
    Klage {
        thema: Thema::Kinder,
        woran: &[Woran::Nah],
        wo: Wo::Tuer,
        wenn: &[Kind2],
        wege: &[
            w(&[er(0.25), sie(-0.25), Bund(-0.15), R(Streng)]),
            w(&[er(0.1), sie(-0.05), G(Brennholz, 2), Bund(0.15), R(Gerecht)]),
            kostet(2, w(&[er(0.2), sie(0.25), Bund(0.1), R(Freigebig)])),
        ],
        sonst: &[Bund(-0.25)],
        ..K
    },
    // 40 The miller grinds his own first.
    Klage {
        thema: Thema::Arbeit,
        woran: &[Woran::NurEins(Muehle)],
        mit: Mit::In(Muehle),
        wo: Wo::Drueben,
        wenn: &[Hat(Muehle)],
        wege: &[w(&[er(0.3), sie(-0.35), Bund(-0.2), R(Streng)]), w(&[er(-0.3), sie(0.3), G(Mehl, 2), Bund(-0.2)]), kostet(3, w(&[er(0.2), sie(0.05), Bund(0.15), R(Gerecht)]))],
        sonst: &[Bund(-0.3)],
        ..K
    },
    // 41 The loaves get smaller.
    Klage {
        thema: Thema::Handel,
        woran: &[Woran::Knapp(Korn, 10)],
        mit: Mit::In(Backstube),
        wo: Wo::Drueben,
        wenn: &[Hat(Backstube)],
        wege: &[
            w(&[er(0.2), sie(-0.3), Alle(0.05), G(Mehl, -2), R(Gerecht)]),
            w(&[er(-0.25), sie(0.25), G(Brot, 3), R(Geizig)]),
            gibt(Mehl, 2, w(&[er(0.2), sie(0.25), Bund(0.2), R(Freigebig)])),
        ],
        sonst: &[Bund(-0.25)],
        ..K
    },
    // 42 Sparks beside the thatch.
    Klage {
        thema: Thema::Haus,
        woran: &[Woran::Bei(Schmiede), Woran::Zwist],
        mit: Mit::In(Schmiede),
        wo: Wo::Drueben,
        wenn: &[Hat(Schmiede), Haeuser],
        wege: &[w(&[er(0.3), sie(-0.3), G(Werkzeug, -1), Bund(-0.2)]), w(&[er(-0.35), sie(0.25), G(Werkzeug, 1), Bund(-0.2)]), gibt(Stein, 3, w(&[er(0.25), sie(0.2), Bund(0.2)]))],
        sonst: &[Bund(-0.25)],
        ..K
    },
    // 43 The saw sings until dark.
    Klage {
        thema: Thema::Laerm,
        woran: &[Woran::Bei(Saege), Woran::Zwist],
        mit: Mit::In(Saege),
        wo: Wo::Drueben,
        wenn: &[Hat(Saege)],
        wege: &[w(&[er(0.25), sie(-0.2), G(Bretter, -2), R(Mild)]), w(&[er(-0.25), sie(0.2), G(Bretter, 2), R(Streng)])],
        sonst: &[Bund(-0.2)],
        ..K
    },
    // 44 Dust on the washing.
    Klage {
        thema: Thema::Arbeit,
        woran: &[Woran::Bei(Steinbruch), Woran::Zwist],
        mit: Mit::In(Steinbruch),
        wo: Wo::Drueben,
        wenn: &[Hat(Steinbruch)],
        wege: &[w(&[er(0.25), sie(-0.15), G(Stein, -2)]), w(&[er(-0.25), sie(0.15), G(Stein, 2), R(Streng)]), kostet(2, w(&[er(0.15), sie(0.2), Bund(0.2), R(Freigebig)]))],
        sonst: &[Bund(-0.2)],
        ..K
    },
    // 45 A short cut through the corn.
    Klage {
        thema: Thema::Grenze,
        woran: &[Woran::Zwist, Woran::Hunger],
        wer: Wer::In(Acker),
        wo: Wo::Arbeit,
        wenn: &[Hat(Acker), Jahr(1)],
        wege: &[w(&[er(0.25), sie(-0.2), G(Korn, 2), R(Streng)]), w(&[er(-0.25), sie(0.2), G(Korn, -1), R(Mild)]), gibt(Bretter, 2, w(&[er(0.15), sie(0.15), Bund(0.2)]))],
        sonst: &[G(Korn, -1), Bund(-0.2)],
        ..K
    },
    // 46 Fishes by night for his own pot.
    Klage {
        thema: Thema::Diebstahl,
        woran: &[Woran::Hunger, Woran::Zwist],
        wer: Wer::In(Fischer),
        wo: Wo::Ufer,
        wenn: &[Hat(Fischer), Ab(1), Kind2, NACHTS],
        wege: &[
            w(&[er(0.3), sie(-0.35), T(2), Bund(-0.3), R(Streng)]),
            w(&[er(-0.25), sie(0.3), G(Fisch, -1), R(Mild)]),
            w(&[er(0.05), sie(0.1), G(Fisch, 2), Bund(0.15), R(Gerecht)]),
        ],
        sonst: &[G(Fisch, -1), Bund(-0.25)],
        ..K
    },
    // 47 Young trees are no firewood.
    Klage {
        thema: Thema::Wald,
        woran: &[Woran::Knapp(Stamm, 8)],
        wer: Wer::In(Foerster),
        mit: Mit::Nachbar,
        wo: Wo::Wald,
        wenn: &[Hat(Foerster), Jahr(1)],
        wege: &[w(&[er(0.3), sie(-0.3), T(2), R(Streng)]), w(&[er(-0.3), sie(0.2), R(Mild)]), w(&[er(0.15), sie(-0.05), Bund(0.15), R(Gerecht)])],
        sonst: &[Bund(-0.25)],
        ..K
    },
    // 48 Asleep on the tower.
    Klage {
        thema: Thema::Arbeit,
        woran: &[Woran::Haende],
        mit: Mit::In(Wachturm),
        wo: Wo::Drueben,
        wenn: &[Hat(Wachturm), NACHTS],
        wege: &[w(&[er(0.2), sie(-0.4), T(3), R(Streng)]), w(&[er(-0.2), sie(0.3), R(Mild)]), gibt(Brennholz, 3, w(&[er(0.1), sie(0.25), Alle(0.04), R(Gerecht)]))],
        sonst: &[Bund(-0.2)],
        ..K
    },
    // 49 The best place on the square.
    Klage {
        thema: Thema::Handel,
        woran: &[Woran::NurEins(Marktplatz)],
        wo: Wo::Burg,
        wenn: &[Hat(Marktplatz)],
        wege: &[
            w(&[er(0.3), sie(-0.25), Bund(-0.2)]),
            w(&[er(-0.25), sie(0.3), Bund(-0.2)]),
            w(&[er(-0.1), sie(-0.1), T(4), R(Geizig)]),
            w(&[er(0.05), sie(0.05), Bund(0.15), R(Gerecht)]),
        ],
        sonst: &[Bund(-0.2)],
        ..K
    },
    // 50 Too old for the axe.
    Klage {
        thema: Thema::Arbeit,
        woran: &[Woran::Haende],
        wer: Wer::In(Holzfaeller),
        mit: Mit::Keiner,
        wo: Wo::Tuer,
        wenn: &[Ab(2), Alt],
        wege: &[gibt(Brennholz, 2, w(&[er(0.35), Alle(0.05), R(Mild)])), w(&[er(0.15), R(Gerecht)]), w(&[er(-0.35), R(Streng)])],
        ..K
    },
    // 51 Dance tonight, or sleep?
    Klage {
        thema: Thema::Fest,
        woran: &[Woran::Unmut, Woran::Fehlt(Taverne)],
        wo: Wo::Burg,
        wenn: &[Uhr(15., 20.), Da(Brennholz, 5), NichtWinter],
        frist: 200.,
        wege: &[gibt(Brennholz, 3, w(&[er(0.3), sie(-0.2), Alle(0.1), R(Freigebig)])), w(&[er(-0.2), sie(0.25), G(Brennholz, 2), R(Streng)])],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 52 What shall the brook be called?
    Klage {
        thema: Thema::Ehre,
        wo: Wo::Ufer,
        wege: &[w(&[er(0.35), sie(-0.2), Bund(-0.2)]), w(&[er(-0.2), sie(0.35), Bund(-0.2)]), kostet(2, w(&[er(0.05), sie(0.05), Alle(0.06), Bund(0.15)]))],
        sonst: &[Bund(-0.15)],
        ..K
    },
    // 53 One bench, two old quarrels: where shall it stand?
    Klage {
        thema: Thema::Haus,
        woran: &[Woran::Nah],
        wo: Wo::Tuer,
        wenn: &[Haeuser, Da(Bretter, 4), Jahr(1)],
        wege: &[
            gibt(Bretter, 2, w(&[er(0.3), sie(-0.2), Bund(-0.15)])),
            gibt(Bretter, 2, w(&[er(-0.2), sie(0.3), Bund(-0.15)])),
            gibt(Bretter, 4, w(&[er(0.2), sie(0.2), Bund(0.25), R(Freigebig)])),
        ],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 54 A pedlar's miracle oil.
    Klage {
        thema: Thema::Handel,
        woran: &[Woran::Zwist],
        wo: Wo::Brunnen,
        wenn: &[Haeuser, Ab(2)],
        wege: &[w(&[er(0.3), sie(-0.3), Bund(-0.2), R(Streng)]), w(&[er(-0.3), sie(0.2), Bund(-0.25)]), kostet(2, w(&[er(0.2), sie(0.15), Bund(0.15), R(Freigebig)]))],
        sonst: &[Bund(-0.3)],
        ..K
    },
    // 55 Apples over the fence.
    Klage {
        thema: Thema::Grenze,
        woran: &[Woran::Nah],
        wo: Wo::Tuer,
        wenn: &[Haeuser, Jahr(2)],
        wege: &[
            w(&[er(0.25), sie(-0.2), Bund(-0.2), R(Gerecht)]),
            w(&[er(-0.2), sie(0.25), Bund(-0.2), R(Streng)]),
            w(&[er(0.05), sie(0.05), Alle(0.08), Bund(0.05), R(Freigebig)]),
        ],
        sonst: &[Bund(-0.2)],
        ..K
    },
    // 56 Everybody into the harvest?
    Klage {
        thema: Thema::Arbeit,
        woran: &[Woran::Haende],
        wer: Wer::In(Acker),
        wo: Wo::Arbeit,
        wenn: &[Hat(Acker), Jahr(2), Ernte, Regen],
        frist: 200.,
        wege: &[
            w(&[er(0.35), sie(-0.25), G(Korn, 4), G(Bretter, -2)]),
            w(&[er(-0.3), sie(0.2), G(Bretter, 2), G(Korn, -2)]),
            kostet(4, w(&[er(0.25), sie(0.15), G(Korn, 2), R(Freigebig)])),
        ],
        sonst: &[G(Korn, -2)],
        ..K
    },
    // 57 Two families, one warm parlour.
    Klage {
        thema: Thema::Wetter,
        woran: &[Woran::Knapp(Brennholz, 12)],
        wo: Wo::Drueben,
        wenn: &[Haeuser, Jahr(3)],
        wege: &[w(&[er(0.3), sie(-0.2), G(Brennholz, 3), Bund(0.15)]), w(&[er(-0.25), sie(0.2), Bund(-0.15)]), gibt(Brennholz, 5, w(&[er(0.35), sie(0.15), R(Freigebig)]))],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 58 Who shovels the snow?
    Klage {
        thema: Thema::Wetter,
        woran: &[Woran::Zeit],
        wo: Wo::Hier,
        wenn: &[Jahr(3), Haeuser],
        wege: &[w(&[er(0.2), sie(-0.25), R(Streng)]), w(&[er(-0.05), sie(-0.05), Alle(0.05), Bund(0.1), R(Gerecht)]), kostet(3, w(&[er(0.2), sie(0.2), Alle(0.04), R(Freigebig)]))],
        sonst: &[Bund(-0.2)],
        ..K
    },
    // 59 Old walls behind the hill.
    Klage {
        thema: Thema::Land,
        woran: &[Woran::Knapp(Stein, 8)],
        wo: Wo::Burg,
        wenn: &[Ab(1), NichtWinter, Da(Fisch, 2)],
        wege: &[gibt(Fisch, 2, w(&[er(0.3), sie(-0.15), dann(BECHER, 1.2)])), w(&[er(-0.05), sie(-0.2), G(Stein, 5)]), w(&[er(-0.25), sie(0.3), R(Mild)])],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 60 A silver cup with a strange coat of arms.
    Klage {
        thema: Thema::Land,
        wo: Wo::Burg,
        danach: true,
        wege: &[w(&[er(0.1), sie(-0.2), T(9), R(Geizig)]), w(&[er(-0.2), sie(0.35), R(Gerecht)]), w(&[er(0.45), sie(-0.1), Bund(-0.15), R(Freigebig)])],
        sonst: &[er(0.05), Bund(-0.15)],
        ..K
    },
    // 61 They are afraid of the lord.
    Klage {
        thema: Thema::Ehre,
        woran: &[Woran::Name],
        mit: Mit::Keiner,
        wo: Wo::Burg,
        wenn: &[Ruf(Streng), Ab(1)],
        wege: &[gibt(Brennholz, 2, w(&[er(0.25), Alle(0.12), R(Mild), R(Mild)])), w(&[er(-0.15), G(Brennholz, 3), R(Streng)])],
        ..K
    },
    // 62 They dance on his nose.
    Klage {
        thema: Thema::Ehre,
        woran: &[Woran::Name],
        mit: Mit::Keiner,
        wo: Wo::Burg,
        wenn: &[Ruf(Mild), Ab(1)],
        wege: &[w(&[er(0.3), Alle(-0.06), G(Brennholz, 3), R(Streng), R(Streng)]), w(&[er(-0.2), Alle(0.05), G(Brennholz, -2), R(Mild)])],
        sonst: &[G(Brennholz, -2)],
        ..K
    },
    // 63 They say he counts every turnip.
    Klage {
        thema: Thema::Ehre,
        woran: &[Woran::Name],
        mit: Mit::Keiner,
        wo: Wo::Burg,
        wenn: &[Ruf(Geizig), Ab(1), Taler(8)],
        wege: &[kostet(6, w(&[er(0.2), Alle(0.18), R(Freigebig), R(Freigebig)])), w(&[er(-0.15), Alle(-0.04), R(Geizig)])],
        ..K
    },
    // 64 Now everybody stretches out a hand.
    Klage {
        thema: Thema::Ehre,
        woran: &[Woran::Name],
        mit: Mit::Nachbar,
        wo: Wo::Burg,
        wenn: &[Haeuser, Ruf(Freigebig), Ab(1), Taler(6)],
        wege: &[kostet(4, w(&[er(0.35), sie(-0.2), R(Freigebig)])), kostet(4, w(&[er(-0.2), sie(0.35), R(Freigebig)])), w(&[er(-0.2), sie(-0.2), Alle(0.04), R(Geizig)])],
        ..K
    },
    // 65 The next village wants his verdict.
    Klage {
        thema: Thema::Ehre,
        woran: &[Woran::Name],
        mit: Mit::Keiner,
        wo: Wo::Burg,
        wenn: &[Ruf(Gerecht), Ab(2)],
        wege: &[w(&[T(7), er(-0.05), Alle(-0.05)]), w(&[er(0.2), Alle(0.08), R(Gerecht)])],
        ..K
    },
    // 66 Not a word between them.
    Klage {
        thema: Thema::Ehre,
        woran: &[Woran::Zwist],
        wo: Wo::Brunnen,
        wenn: &[Feinde],
        wege: &[kostet(3, w(&[er(0.1), sie(0.1), Bund(0.7), R(Freigebig)])), w(&[er(-0.2), sie(-0.2), Bund(0.45), R(Streng)]), w(&[er(0.15), sie(0.15), Alle(-0.05), R(Mild)])],
        sonst: &[Bund(-0.1), Alle(-0.03)],
        ..K
    },
    // 67 Two friends want to put their stores together.
    Klage {
        thema: Thema::Haus,
        woran: &[Woran::Freunde],
        wo: Wo::Lager,
        wenn: &[Freunde],
        wege: &[gibt(Bretter, 3, w(&[er(0.3), sie(0.3), G(Kohl, 4), Alle(-0.03)])), w(&[er(-0.15), sie(-0.15), Alle(0.05), R(Gerecht)])],
        sonst: &[Bund(0.1)],
        ..K
    },
    // 68 Half portions?
    Klage {
        thema: Thema::Wetter,
        woran: &[Woran::Hunger],
        wo: Wo::Lager,
        wenn: &[Jahr(3)],
        wege: &[w(&[er(0.2), sie(-0.2), Alle(-0.05), R(Streng)]), w(&[er(-0.2), sie(0.2), Alle(0.06), R(Freigebig)])],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 69 An old soldier wants to stay until spring.
    Klage {
        thema: Thema::Fremde,
        woran: &[Woran::Genug],
        wo: Wo::Burg,
        wenn: &[Jahr(2), Hat(Tor)],
        frist: 200.,
        wege: &[
            gibt(Brennholz, 3, w(&[er(0.3), sie(-0.15), G(Fisch, 2), R(Freigebig)])),
            w(&[er(-0.2), sie(0.25), R(Streng)]),
            w(&[er(0.05), sie(-0.05), G(Brennholz, 2), R(Gerecht)]),
        ],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 70 The baker's child wants to go to sea.
    Klage {
        thema: Thema::Kinder,
        woran: &[Woran::Voll],
        mit: Mit::Nachbar,
        wo: Wo::Ufer,
        wenn: &[Kind, Ab(2)],
        wege: &[kostet(3, w(&[er(-0.2), sie(0.3), Bund(-0.1), R(Freigebig)])), w(&[er(0.25), sie(-0.2), Bund(-0.15), R(Streng)]), w(&[er(0.1), sie(0.05), Bund(0.15), R(Gerecht)])],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 71 A song about it goes round.
    Klage {
        thema: Thema::Ehre,
        wo: Wo::Brunnen,
        danach: true,
        wege: &[w(&[er(0.3), sie(-0.4), Bund(-0.2), R(Streng)]), w(&[er(-0.1), sie(0.15), Alle(0.05), Bund(0.35)]), w(&[er(-0.35), sie(0.2), Alle(0.04), R(Mild)])],
        sonst: &[Bund(-0.2)],
        ..K
    },
    // 72 Married, and where shall they live?
    Klage {
        thema: Thema::Liebe,
        woran: &[Woran::Voll],
        wo: Wo::Drueben,
        wege: &[w(&[er(0.3), sie(-0.2), Bund(0.05)]), w(&[er(-0.2), sie(0.3), Bund(0.05)]), gibt(Bretter, 4, w(&[er(0.3), sie(0.3), Bund(0.3), R(Freigebig)]))],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 73 The watering place is all mud.
    Klage {
        thema: Thema::Wasser,
        woran: &[Woran::Fehlt(Brunnenhaus)],
        wo: Wo::Brunnen,
        wenn: &[ImDorf, Nass],
        wege: &[gibt(Stein, 3, w(&[er(0.3), sie(0.05), Alle(0.05)])), gibt(Brennholz, 2, w(&[er(0.1), sie(0.15)])), w(&[er(-0.2), sie(0.05), R(Geizig)])],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 74 Snores through the canvas.
    Klage {
        thema: Thema::Laerm,
        woran: &[Woran::KeinDach],
        wo: Wo::Burg,
        wenn: &[Zelt, NACHTS],
        wege: &[w(&[er(0.25), sie(-0.25), Bund(-0.2), R(Streng)]), w(&[er(-0.15), sie(0.15), R(Mild)]), w(&[er(0.05), sie(-0.1), Bund(0.2), R(Gerecht)])],
        sonst: &[Bund(-0.15)],
        ..K
    },
    // 75 The first catch of the first days: smoke it, or eat it?
    Klage {
        thema: Thema::Handel,
        woran: &[Woran::Genug],
        wer: Wer::In(Fischer),
        wo: Wo::Arbeit,
        wenn: &[Hat(Fischer), Da(Fisch, 6)],
        wege: &[gibt(Fisch, 4, w(&[er(0.25), sie(-0.2), T(6)])), w(&[er(-0.2), sie(0.2), Alle(0.07), R(Freigebig)])],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 76 Fell on this side, or on that side of the slope?
    Klage {
        thema: Thema::Wald,
        woran: &[Woran::Knapp(Stamm, 8)],
        wer: Wer::In(Holzfaeller),
        wo: Wo::Arbeit,
        wenn: &[Hat(Holzfaeller)],
        wege: &[w(&[er(0.2), sie(-0.25), G(Stamm, 2), Bund(-0.15)]), w(&[er(-0.15), sie(0.25), G(Stamm, -1), R(Mild)])],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 77 Who gets the next house?
    Klage {
        thema: Thema::Haus,
        woran: &[Woran::KeinDach],
        wo: Wo::Burg,
        wenn: &[Zelt, Zelt2, Kind2],
        wege: &[w(&[er(0.35), sie(-0.3), Bund(-0.3), R(Gerecht)]), w(&[er(-0.3), sie(0.35), Bund(-0.3), R(Mild)]), kostet(2, w(&[er(-0.05), sie(-0.05), Bund(0.15), R(Gerecht)]))],
        sonst: &[Bund(-0.25)],
        ..K
    },
    // 78 The dung heap under the window.
    Klage {
        thema: Thema::Grenze,
        woran: &[Woran::Nah],
        wo: Wo::Drueben,
        wenn: &[Haeuser],
        wege: &[w(&[er(0.3), sie(-0.2), Bund(-0.1), R(Streng)]), w(&[er(-0.25), sie(0.15), R(Mild)]), gibt(Bretter, 3, w(&[er(0.15), sie(0.1), Bund(0.15)]))],
        sonst: &[Bund(-0.15)],
        ..K
    },
    // 79 Whose soup is it?
    Klage {
        thema: Thema::Ehre,
        woran: &[Woran::Zwist],
        wo: Wo::Hier,
        wenn: &[Da(Kohl, 4)],
        wege: &[
            gibt(Kohl, 2, w(&[er(0.1), sie(0.1), Alle(0.05), Bund(0.2)])),
            w(&[er(0.25), sie(-0.2), Bund(-0.1), R(Parteiisch)]),
            w(&[er(-0.2), sie(0.25), Bund(-0.1), R(Parteiisch)]),
        ],
        sonst: &[Bund(-0.15)],
        ..K
    },
    // 80 Linen on the meadow, or children?
    Klage {
        thema: Thema::Kinder,
        woran: &[Woran::Nah],
        wo: Wo::Hier,
        wenn: &[Kind2, NichtWinter],
        wege: &[w(&[er(0.25), sie(-0.2), Bund(-0.1), R(Streng)]), w(&[er(-0.2), sie(0.25), R(Mild)]), w(&[er(0.05), sie(0.05), Alle(-0.05), Bund(0.15), R(Gerecht)])],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 81 The teeth of the smallest one.
    Klage {
        thema: Thema::Laerm,
        woran: &[Woran::Nah],
        wo: Wo::Drueben,
        wenn: &[Kind2, NACHTS],
        wege: &[w(&[er(0.25), sie(-0.3), Bund(-0.2), R(Streng)]), w(&[er(-0.2), sie(0.25), R(Mild)]), w(&[er(-0.05), sie(0.2), Alle(-0.05), Bund(0.25)])],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 82 The borrowed saw.
    Klage {
        thema: Thema::Schuld,
        woran: &[Woran::Fehlt(Schmiede)],
        wo: Wo::Hier,
        wege: &[w(&[er(0.25), sie(-0.25), Bund(-0.15), R(Gerecht)]), w(&[er(-0.25), sie(0.2), R(Mild)]), kostet(2, w(&[er(0.2), sie(0.1), Bund(0.1), R(Freigebig)]))],
        sonst: &[Bund(-0.2)],
        ..K
    },
    // 83 A purse by the road.
    Klage {
        thema: Thema::Diebstahl,
        mit: Mit::Keiner,
        wo: Wo::Hier,
        wege: &[w(&[er(-0.1), Alle(0.06), R(Gerecht)]), w(&[er(0.3), Alle(-0.05), R(Mild)]), w(&[T(5), er(-0.25), R(Geizig)])],
        ..K
    },
    // 84 Crows on the field.
    Klage {
        thema: Thema::Land,
        woran: &[Woran::Zeit],
        wer: Wer::In(Acker),
        wo: Wo::Arbeit,
        wenn: &[Hat(Acker), Kind2, Jahr(0), OhneScheuche],
        wege: &[w(&[er(0.25), sie(-0.2), G(Kohl, 3), R(Streng)]), w(&[er(-0.2), sie(0.2), R(Mild)]), gibt(Brennholz, 2, w(&[er(0.15), sie(0.1), Bund(0.1), Folge::Eigen(0)]))],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 85 Ghost stories.
    Klage {
        thema: Thema::Fest,
        woran: &[Woran::Fehlt(Taverne)],
        wo: Wo::Hier,
        wenn: &[Kind, Uhr(14., 22.4)],
        wege: &[w(&[er(0.2), sie(-0.15), Alle(-0.05), R(Streng)]), w(&[er(-0.2), sie(0.2), Alle(0.05)]), w(&[er(0.1), sie(-0.05), Bund(0.1), R(Gerecht)])],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 86 Whose eggs are these?
    Klage {
        thema: Thema::Vieh,
        woran: &[Woran::Nah],
        wo: Wo::Drueben,
        wenn: &[Haeuser],
        wege: &[w(&[er(0.25), sie(-0.2), Bund(-0.05)]), w(&[er(-0.2), sie(0.25), Bund(-0.05)]), w(&[er(0.05), sie(0.05), Bund(0.15), R(Gerecht)])],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 87 Water from the other roof.
    Klage {
        thema: Thema::Haus,
        woran: &[Woran::Nah],
        wo: Wo::Drueben,
        wenn: &[Haeuser],
        wege: &[w(&[er(0.25), sie(-0.2), R(Streng)]), w(&[er(-0.2), sie(0.2), R(Mild)]), gibt(Bretter, 2, w(&[er(0.2), sie(0.1), Bund(0.15)]))],
        sonst: &[Bund(-0.15)],
        ..K
    },
    // 88 Rest in the heat of noon.
    Klage {
        thema: Thema::Arbeit,
        woran: &[Woran::Zeit],
        wo: Wo::Brunnen,
        wenn: &[Jahr(1), Uhr(8., 15.)],
        wege: &[w(&[er(0.25), sie(-0.1), Alle(0.05), G(Stamm, -2), R(Mild)]), w(&[er(-0.25), sie(0.15), R(Streng)]), w(&[er(0.05), sie(-0.15), Alle(0.02), R(Gerecht)])],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 89 Herbs instead of logs.
    Klage {
        thema: Thema::Arbeit,
        woran: &[Woran::Krank],
        wo: Wo::Wald,
        wenn: &[NichtWinter],
        wege: &[w(&[er(0.3), sie(-0.15), Alle(0.04), R(Mild)]), w(&[er(-0.2), sie(0.2), G(Brennholz, 3), R(Streng)]), w(&[er(0.1), sie(0.05), Bund(0.05)])],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 90 They say there is a curse on it.
    Klage {
        thema: Thema::Glaube,
        woran: &[Woran::Zwist],
        wo: Wo::Tuer,
        wenn: &[Haeuser],
        wege: &[
            w(&[er(0.25), sie(-0.2), Bund(-0.1), R(Streng)]),
            kostet(1, w(&[er(0.15), sie(0.2), Alle(0.03), Bund(0.05)])),
            gibt(Fisch, 2, w(&[er(0.3), sie(-0.05), Alle(0.05), R(Freigebig)])),
        ],
        sonst: &[Bund(-0.2)],
        ..K
    },
    // 91 Took the boat without a word.
    Klage {
        thema: Thema::Wasser,
        woran: &[Woran::NurEins(Fischer)],
        wer: Wer::In(Fischer),
        wo: Wo::Ufer,
        wenn: &[Hat(Fischer), NichtWinter],
        wege: &[w(&[er(0.2), sie(-0.2), G(Fisch, 2), R(Gerecht)]), w(&[er(-0.3), sie(0.15), Alle(0.06), R(Parteiisch)]), w(&[er(-0.05), sie(0.05), Bund(0.05), R(Mild)])],
        sonst: &[Bund(-0.15)],
        ..K
    },
    // 92 The tinker.
    Klage {
        thema: Thema::Fremde,
        woran: &[Woran::Fehlt(Schmiede)],
        mit: Mit::Keiner,
        wo: Wo::Burg,
        wenn: &[Taler(3), Da(Kohl, 3)],
        frist: 170.,
        wege: &[W { taler: 2, ..gibt(Kohl, 1, w(&[er(0.2), Alle(0.06), R(Freigebig)])) }, w(&[er(-0.15), R(Geizig)]), gibt(Kohl, 1, w(&[er(0.05), Alle(0.02), R(Gerecht)]))],
        ..K
    },
    // 93 Stone for boards.
    Klage {
        thema: Thema::Handel,
        woran: &[Woran::Knapp(Stein, 8)],
        mit: Mit::Keiner,
        wo: Wo::Ufer,
        wenn: &[Da(Bretter, 6), NichtWinter],
        frist: 170.,
        wege: &[gibt(Bretter, 4, w(&[G(Stein, 5), er(0.1), R(Gerecht)])), gibt(Bretter, 2, w(&[G(Stein, 4), er(-0.1), R(Geizig)])), w(&[er(-0.05), R(Mild)])],
        ..K
    },
    // 94 Mushrooms instead of work.
    Klage {
        thema: Thema::Wald,
        woran: &[Woran::Hunger],
        wo: Wo::Hier,
        wenn: &[Jahr(2), Uhr(5.6, 13.)],
        wege: &[w(&[er(0.2), sie(-0.2), Alle(0.05), G(Kohl, 3), G(Stamm, -2), R(Mild)]), w(&[er(-0.2), sie(0.2), R(Streng)]), w(&[er(0.05), sie(0.05), G(Kohl, 1), Bund(0.05)])],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 95 Wolves at night.
    Klage {
        thema: Thema::Wetter,
        woran: &[Woran::Fehlt(Wachturm)],
        wo: Wo::Wald,
        wenn: &[Da(Brennholz, 5), NACHTS],
        wege: &[gibt(Brennholz, 3, w(&[er(0.25), sie(-0.1), Alle(0.03), R(Freigebig)])), w(&[er(-0.2), sie(0.2), R(Geizig)]), w(&[er(0.1), sie(-0.1), Bund(0.15)])],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 96 The seat beside the lord.
    Klage {
        thema: Thema::Ehre,
        woran: &[Woran::Zwist],
        wo: Wo::Burg,
        wenn: &[Uhr(11., 22.4)],
        wege: &[w(&[er(0.25), sie(-0.2), Bund(-0.05), R(Parteiisch)]), w(&[er(-0.2), sie(0.25), Bund(-0.05), R(Parteiisch)]), w(&[er(-0.05), sie(-0.1), Alle(0.06), R(Gerecht)])],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 97 The cat in the store.
    Klage {
        thema: Thema::Vieh,
        woran: &[Woran::Genug],
        wo: Wo::Lager,
        wenn: &[Hat(Lager)],
        wege: &[w(&[er(0.2), sie(-0.2), G(Kohl, 2), R(Mild)]), w(&[er(-0.25), sie(0.2), R(Streng)]), gibt(Bretter, 1, w(&[er(0.15), sie(0.1), Bund(0.1)]))],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 98 The ladder that never came back.
    Klage {
        thema: Thema::Schuld,
        woran: &[Woran::Zwist],
        wo: Wo::Drueben,
        wenn: &[Haeuser],
        wege: &[
            w(&[er(0.25), sie(-0.2), Bund(-0.1), R(Streng)]),
            w(&[er(-0.2), sie(0.25), Bund(-0.05), R(Mild)]),
            gibt(Bretter, 2, w(&[er(0.2), sie(0.15), Bund(0.15), R(Freigebig)])),
        ],
        sonst: &[Bund(-0.15)],
        ..K
    },
    // 99 His goat has eaten my shirt.
    Klage {
        thema: Thema::Vieh,
        woran: &[Woran::Nah],
        wo: Wo::Drueben,
        wenn: &[Haeuser, NichtWinter],
        wege: &[w(&[er(0.3), sie(-0.25), Bund(-0.1), R(Streng)]), w(&[er(-0.25), sie(0.2), R(Mild)]), kostet(2, w(&[er(0.2), sie(0.1), Bund(0.1), R(Freigebig)]))],
        sonst: &[Bund(-0.15)],
        ..K
    },
    // 100 Storks on the roof.
    Klage {
        thema: Thema::Haus,
        woran: &[Woran::Nah],
        wo: Wo::Drueben,
        wenn: &[Haeuser, NichtWinter],
        wege: &[w(&[er(0.3), sie(-0.25), Alle(0.04), R(Mild)]), w(&[er(-0.3), sie(0.2), Alle(-0.04)]), gibt(Bretter, 2, w(&[er(0.2), sie(0.15), Alle(0.05), Bund(0.1)]))],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 101 A stray dog.
    Klage {
        thema: Thema::Vieh,
        woran: &[Woran::Fehlt(Wachturm)],
        wo: Wo::Hier,
        wenn: &[Haeuser],
        wege: &[w(&[er(0.3), sie(-0.2), Bund(-0.05), R(Mild)]), w(&[er(-0.3), sie(0.2), R(Streng)]), gibt(Bretter, 1, w(&[er(0.2), sie(0.05), Bund(0.05), R(Gerecht)]))],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 102 They want to swap their gardens.
    Klage {
        thema: Thema::Grenze,
        woran: &[Woran::Voll, Woran::Zwist],
        wo: Wo::Beet2,
        wenn: &[Haeuser, NichtWinter],
        wege: &[w(&[er(0.25), sie(-0.25), Bund(-0.15), R(Parteiisch)]), w(&[er(-0.2), sie(0.2), R(Gerecht)]), w(&[er(0.05), sie(-0.05), Bund(0.2)])],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 103 One whetstone and two blunt axes.
    Klage {
        thema: Thema::Arbeit,
        woran: &[Woran::Fehlt(Schmiede)],
        wo: Wo::Lager,
        wege: &[
            w(&[er(0.2), sie(-0.2), G(Stamm, 1), Bund(-0.05)]),
            w(&[er(-0.2), sie(0.2), G(Brennholz, 2), Bund(-0.05)]),
            kostet(2, w(&[er(0.15), sie(0.15), Bund(0.05), R(Freigebig)])),
        ],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 104 Soap or candles?
    Klage {
        thema: Thema::Arbeit,
        woran: &[Woran::Hunger],
        wo: Wo::Burg,
        wege: &[w(&[er(0.25), sie(-0.15), Alle(0.03), Bund(-0.05)]), w(&[er(-0.15), sie(0.25), G(Brennholz, 2), Bund(-0.05)]), w(&[er(-0.05), sie(-0.05), Bund(0.1), R(Gerecht)])],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 105 A pair of boots that fits both.
    Klage {
        thema: Thema::Handel,
        woran: &[Woran::Knapp(Tuch, 3)],
        wo: Wo::Burg,
        wege: &[w(&[er(0.3), sie(-0.2), Bund(-0.1)]), w(&[er(-0.2), sie(0.3), Bund(-0.1)]), w(&[er(-0.1), sie(-0.1), T(3), Alle(0.02), R(Geizig)])],
        sonst: &[Bund(-0.15)],
        ..K
    },
    // 106 A red house.
    Klage {
        thema: Thema::Haus,
        woran: &[Woran::Nah],
        wo: Wo::Tuer,
        wenn: &[Haeuser],
        wege: &[w(&[er(0.3), sie(-0.2), R(Mild)]), w(&[er(-0.25), sie(0.2), R(Streng)]), kostet(1, w(&[er(0.1), sie(0.1), Bund(0.1)]))],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 107 A quiet afternoon every week.
    Klage {
        thema: Thema::Glaube,
        woran: &[Woran::Unmut, Woran::Fehlt(Stadtkirche)],
        wo: Wo::Burg,
        wege: &[w(&[er(0.25), sie(-0.15), Alle(0.05), R(Mild)]), w(&[er(-0.25), sie(0.2), R(Streng)]), w(&[er(0.05), sie(0.05), Alle(0.02), Bund(0.05)])],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 108 The lost bet.
    Klage {
        thema: Thema::Ehre,
        woran: &[Woran::Zwist],
        wo: Wo::Brunnen,
        wege: &[w(&[er(0.2), sie(-0.25), Bund(-0.1), R(Gerecht)]), w(&[er(-0.2), sie(0.3), R(Mild)]), w(&[er(0.05), sie(0.05), Alle(-0.03), Bund(0.2)])],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 109 An evening choir.
    Klage {
        thema: Thema::Fest,
        woran: &[Woran::Fehlt(Taverne)],
        wo: Wo::Brunnen,
        wenn: &[ImDorf, Uhr(12., 22.4)],
        wege: &[w(&[er(0.25), sie(-0.15), Alle(0.05)]), w(&[er(-0.25), sie(0.2), Alle(-0.03), R(Streng)]), w(&[er(0.1), sie(0.05), Alle(-0.02), Bund(0.15)])],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 110 May the children sleep in the wood?
    Klage {
        thema: Thema::Kinder,
        woran: &[Woran::KeinDach, Woran::Voll],
        wo: Wo::Hier,
        wenn: &[Kind, NichtWinter],
        wege: &[w(&[er(-0.05), sie(-0.2), Alle(0.05), R(Mild)]), w(&[er(0.1), sie(0.15), Alle(-0.05), R(Streng)]), w(&[er(-0.1), sie(0.1), Alle(0.04), Bund(0.15)])],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 111 A swing for the children.
    Klage {
        thema: Thema::Kinder,
        woran: &[Woran::Unmut, Woran::Nah],
        wo: Wo::Drueben,
        wenn: &[Haeuser, Kind],
        wege: &[gibt(Bretter, 1, w(&[er(0.25), sie(-0.2), Alle(0.05)])), w(&[er(-0.2), sie(0.2), R(Streng)]), gibt(Bretter, 2, w(&[er(0.15), sie(0.1), Alle(0.03), Bund(0.05)]))],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 112 The brother is coming to stay.
    Klage {
        thema: Thema::Fremde,
        woran: &[Woran::Haende],
        wo: Wo::Tuer,
        wege: &[w(&[er(0.3), sie(-0.15), G(Kohl, -2), R(Freigebig)]), w(&[er(-0.3), sie(0.15), R(Streng)]), w(&[er(0.05), sie(0.05), G(Brennholz, 3), R(Gerecht)])],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 113 Off to see the mother.
    Klage {
        thema: Thema::Arbeit,
        woran: &[Woran::Unmut],
        wo: Wo::Hier,
        wege: &[w(&[er(0.3), sie(-0.2), Bund(-0.05), R(Mild)]), w(&[er(-0.3), sie(0.15), R(Streng)]), kostet(2, w(&[er(0.2), sie(0.2), Bund(0.05), R(Freigebig)]))],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 114 The horn at dawn.
    Klage {
        thema: Thema::Laerm,
        woran: &[Woran::Haende],
        wo: Wo::Burg,
        wenn: &[Haeuser],
        wege: &[w(&[er(0.2), sie(-0.25), G(Stamm, 2), R(Streng)]), w(&[er(-0.2), sie(0.2), R(Mild)]), w(&[er(0.05), sie(-0.05), Alle(0.03), Bund(0.05)])],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 115 A plank over the stream.
    Klage {
        thema: Thema::Wasser,
        woran: &[Woran::Fehlt(Fischer)],
        wo: Wo::Ufer,
        wenn: &[NichtWinter],
        wege: &[gibt(Bretter, 2, w(&[er(0.3), sie(-0.15), Alle(0.03)])), w(&[er(-0.2), sie(0.15), R(Geizig)]), gibt(Bretter, 3, w(&[er(0.2), sie(0.15), Alle(0.03), Bund(0.1)]))],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 116 One big pot, or salve for all?
    Klage {
        thema: Thema::Handel,
        woran: &[Woran::Krank],
        wo: Wo::Burg,
        wenn: &[Taler(3)],
        wege: &[kostet(3, w(&[er(0.3), sie(-0.2), Alle(0.05), Bund(-0.05)])), kostet(3, w(&[er(-0.2), sie(0.3), Alle(0.05), Bund(-0.05)])), w(&[er(-0.15), sie(-0.15), R(Geizig)])],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 117 Somebody is carving in secret.
    Klage {
        thema: Thema::Diebstahl,
        woran: &[Woran::Knapp(Bretter, 10)],
        wo: Wo::Lager,
        wenn: &[Haeuser],
        wege: &[
            w(&[er(0.25), sie(-0.3), Bund(-0.15), R(Streng)]),
            w(&[er(-0.1), sie(0.3), G(Bretter, -1), R(Mild)]),
            w(&[er(0.05), sie(-0.05), G(Brennholz, 2), Bund(0.1), R(Gerecht)]),
        ],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 118 Works sitting down.
    Klage {
        thema: Thema::Arbeit,
        woran: &[Woran::Haende, Woran::Zwist],
        wo: Wo::Ihm,
        wege: &[w(&[er(0.2), sie(-0.3), G(Stamm, 1), R(Streng)]), w(&[er(-0.15), sie(0.3), R(Mild)]), w(&[er(-0.05), sie(0.1), Bund(0.15), R(Gerecht)])],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 119 A light all night long.
    Klage {
        thema: Thema::Laerm,
        woran: &[Woran::Nah],
        wo: Wo::Drueben,
        wenn: &[NACHTS],
        wege: &[w(&[er(0.2), sie(-0.25), R(Streng)]), w(&[er(-0.2), sie(0.25), Bund(-0.05), R(Mild)]), gibt(Bretter, 1, w(&[er(0.15), sie(0.15), Bund(0.1)]))],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 120 Stories instead of work.
    Klage {
        thema: Thema::Arbeit,
        woran: &[Woran::Haende],
        wo: Wo::Brunnen,
        wenn: &[ImDorf, Uhr(7., 18.)],
        wege: &[w(&[er(0.2), sie(-0.25), G(Stamm, 1), R(Streng)]), w(&[er(-0.2), sie(0.25), Alle(0.05), G(Stamm, -1), R(Mild)]), w(&[er(0.05), sie(0.05), Alle(0.02), Bund(0.05)])],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 121 What goes on the shield at the entrance?
    Klage {
        thema: Thema::Ehre,
        woran: &[Woran::Zwist],
        wo: Wo::Burg,
        wenn: &[Da(Bretter, 2)],
        wege: &[
            gibt(Bretter, 1, w(&[er(0.3), sie(-0.15), Bund(-0.05), R(Parteiisch)])),
            gibt(Bretter, 1, w(&[er(-0.15), sie(0.3), Bund(-0.05), R(Parteiisch)])),
            gibt(Bretter, 2, w(&[er(0.05), sie(0.05), Alle(0.05), Bund(0.05)])),
            w(&[er(-0.1), sie(-0.1), R(Geizig)]),
        ],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 122 Water for the beds, or for the wash?
    Klage {
        thema: Thema::Wasser,
        woran: &[Woran::Fehlt(Brunnenhaus)],
        wo: Wo::Brunnen,
        wenn: &[Haeuser, NichtWinter],
        wege: &[w(&[er(0.2), sie(-0.2), G(Kohl, 2), Bund(-0.05)]), w(&[er(-0.2), sie(0.25), Alle(0.03), Bund(-0.05)]), w(&[er(-0.1), sie(-0.05), Bund(0.2), R(Gerecht)])],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 123 Walks and talks like the other one.
    Klage {
        thema: Thema::Ehre,
        woran: &[Woran::Zwist],
        wo: Wo::Hier,
        wege: &[w(&[er(0.2), sie(-0.25), Bund(-0.1), R(Streng)]), w(&[er(-0.25), sie(0.15), Alle(0.04), R(Mild)]), w(&[er(0.05), sie(-0.1), Bund(0.2), R(Gerecht)])],
        sonst: &[Bund(-0.15)],
        ..K
    },
    // 124 The nut tree nobody was to know of.
    Klage {
        thema: Thema::Wald,
        woran: &[Woran::Hunger],
        wo: Wo::Wald,
        wenn: &[Jahr(2)],
        wege: &[w(&[er(0.3), sie(-0.2), Alle(-0.03), Bund(-0.05)]), w(&[er(-0.25), sie(0.1), Alle(0.06), G(Kohl, 3), R(Gerecht)]), w(&[er(0.1), sie(0.15), Bund(0.15)])],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 125 An ice slide by the well.
    Klage {
        thema: Thema::Kinder,
        woran: &[Woran::Zeit],
        wo: Wo::Brunnen,
        wenn: &[Jahr(3), Kind],
        wege: &[w(&[er(0.2), sie(-0.25), Alle(0.05), R(Mild)]), w(&[er(-0.2), sie(0.2), R(Streng)]), w(&[er(0.05), sie(0.1), Alle(0.02), Bund(0.05)])],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 126 An evening in the warm.
    Klage {
        thema: Thema::Wetter,
        woran: &[Woran::Zeit],
        wo: Wo::Tuer,
        wenn: &[Haeuser, Jahr(3), Da(Brennholz, 6)],
        wege: &[gibt(Brennholz, 3, w(&[er(0.25), sie(-0.1), Alle(0.08), R(Freigebig)])), w(&[er(-0.2), sie(0.15), R(Geizig)]), w(&[er(0.05), sie(-0.1), Alle(0.04), Bund(0.1)])],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 127 Where shall the maypole stand?
    Klage {
        thema: Thema::Fest,
        woran: &[Woran::Zeit],
        wo: Wo::Burg,
        wenn: &[Jahr(0)],
        wege: &[w(&[er(0.25), sie(-0.2), Alle(0.05), G(Stamm, -1)]), w(&[er(-0.2), sie(0.2), G(Bretter, 2), R(Geizig)]), w(&[er(0.05), sie(0.1), Alle(0.02), Bund(0.1)])],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 128 Nobody has seen to the sick one.
    Klage {
        thema: Thema::Schuld,
        woran: &[Woran::Krank],
        wo: Wo::Brunnen,
        wege: &[w(&[er(0.2), sie(-0.2), Alle(0.04), R(Gerecht)]), w(&[er(-0.2), sie(0.15), R(Mild)]), gibt(Brennholz, 2, w(&[er(0.2), sie(0.1), Alle(0.02), R(Freigebig)]))],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 129 Fish smoked under the window.
    Klage {
        thema: Thema::Laerm,
        woran: &[Woran::Nah],
        wer: Wer::In(Fischer),
        wo: Wo::Drueben,
        wenn: &[Haeuser, Hat(Fischer)],
        wege: &[w(&[er(0.25), sie(-0.25), G(Fisch, 2), R(Parteiisch)]), w(&[er(-0.25), sie(0.2), G(Fisch, -1), R(Streng)]), gibt(Bretter, 2, w(&[er(0.2), sie(0.1), Bund(0.1)]))],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 130 Flowers in the field.
    Klage {
        thema: Thema::Vieh,
        woran: &[Woran::NurEins(Acker)],
        wer: Wer::In(Bauernhof),
        wo: Wo::Arbeit,
        wenn: &[Hat(Bauernhof)],
        wege: &[w(&[er(0.25), sie(-0.15), Bund(-0.05)]), w(&[er(-0.2), sie(0.25), Alle(0.03), Bund(-0.05)]), w(&[er(-0.15), sie(-0.15), G(Kohl, 3), R(Geizig)])],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 131 A hurt deer.
    Klage {
        thema: Thema::Wald,
        woran: &[Woran::Hunger],
        wo: Wo::Wald,
        wenn: &[NichtWinter],
        wege: &[w(&[er(0.25), sie(-0.2), Alle(0.03), R(Mild)]), w(&[er(-0.2), sie(0.2), G(Brennholz, 4), R(Streng)]), w(&[er(0.05), sie(0.05), G(Brennholz, 1), Bund(0.05)])],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 132 The one who counts everything.
    Klage {
        thema: Thema::Schuld,
        woran: &[Woran::Zwist, Woran::Hunger],
        wo: Wo::Lager,
        wenn: &[Hat(Lager)],
        wege: &[w(&[er(0.2), sie(-0.2), G(Kohl, 2), Bund(-0.05), R(Streng)]), w(&[er(-0.2), sie(0.2), Alle(0.04), R(Mild)]), w(&[er(-0.05), sie(0.05), Bund(0.1), R(Gerecht)])],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 133 Smoke in the middle of the night.
    Klage {
        thema: Thema::Haus,
        woran: &[Woran::Nah],
        wo: Wo::Drueben,
        wenn: &[Haeuser, NACHTS],
        wege: &[
            w(&[er(0.25), sie(-0.25), Alle(0.03), G(Brennholz, 1), R(Streng)]),
            w(&[er(-0.25), sie(0.2), R(Mild)]),
            gibt(Stein, 2, w(&[er(0.15), sie(0.2), Bund(0.1), R(Freigebig)])),
        ],
        sonst: &[Bund(-0.1)],
        ..K
    },
    // 134 Somebody knocks at midnight.
    Klage {
        thema: Thema::Fremde,
        woran: &[Woran::Genug],
        mit: Mit::Keiner,
        wo: Wo::Burg,
        wenn: &[ImDorf, Hat(Tor), NACHTS],
        frist: 120.,
        wege: &[w(&[er(-0.1), Alle(-0.03), T(2), R(Mild)]), gibt(Kohl, 1, w(&[er(0.15), Alle(0.02), R(Freigebig)])), w(&[er(0.1), Alle(0.03), R(Streng)])],
        ..K
    },
    // 135 Let the fire burn all night?
    Klage {
        thema: Thema::Fest,
        woran: &[Woran::KeinDach, Woran::Fehlt(Taverne)],
        wo: Wo::Burg,
        wenn: &[NACHTS, Da(Brennholz, 4)],
        wege: &[gibt(Brennholz, 2, w(&[er(0.25), sie(-0.15), Alle(0.04)])), w(&[er(-0.2), sie(0.2), R(Streng)]), w(&[er(0.05), sie(-0.05), Bund(0.15), R(Gerecht)])],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 136 A cow in the middle of the village.
    Klage {
        thema: Thema::Vieh,
        woran: &[Woran::Nah],
        wo: Wo::Brunnen,
        wenn: &[ImDorf, NACHTS, NichtWinter],
        wege: &[w(&[er(0.2), sie(-0.25), R(Streng)]), w(&[er(-0.25), sie(0.2), G(Kohl, 1), R(Mild)]), w(&[er(-0.05), sie(-0.05), Bund(0.25)])],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 137 It drips into the tent.
    Klage {
        thema: Thema::Wetter,
        woran: &[Woran::KeinDach],
        wo: Wo::Burg,
        wenn: &[ImLager, Zelt, Nass, Da(Kohl, 3)],
        wege: &[w(&[er(0.3), sie(-0.15), G(Kohl, -1), R(Mild)]), w(&[er(-0.25), sie(0.2), R(Streng)]), gibt(Brennholz, 2, w(&[er(0.25), sie(0.05), R(Freigebig)]))],
        ..K
    },
    // 138 The cart is of no use any more, or is it?
    Klage {
        thema: Thema::Arbeit,
        woran: &[Woran::Knapp(Bretter, 8)],
        wo: Wo::Burg,
        wenn: &[ImLager],
        wege: &[w(&[er(0.2), sie(-0.25), G(Bretter, 2)]), w(&[er(-0.15), sie(0.25)]), w(&[er(-0.05), sie(-0.05), Alle(0.04), Bund(0.15)])],
        ..K
    },
    // 139 Who watches the fire tonight?
    Klage {
        thema: Thema::Schuld,
        woran: &[Woran::Fehlt(Wachturm)],
        wo: Wo::Burg,
        wenn: &[ImLager, Ab(1), Uhr(15., 22.4)],
        wege: &[w(&[er(0.2), sie(-0.25)]), w(&[er(-0.25), sie(0.2)]), w(&[er(0.05), sie(0.05), G(Brennholz, 2), Alle(-0.06), R(Geizig)])],
        sonst: &[Bund(0.05)],
        ..K
    },
    // 140 The first house stands: a feast, or the next house?
    Klage {
        thema: Thema::Fest,
        woran: &[Woran::KeinDach],
        wo: Wo::Burg,
        wenn: &[ImLager, Hat(Wohnhaus), Zelt2, Da(Kohl, 3), Uhr(8., 20.)],
        wege: &[gibt(Kohl, 2, w(&[er(0.25), sie(-0.2), Alle(0.06), R(Freigebig)])), w(&[er(-0.2), sie(0.25), R(Gerecht)]), gibt(Kohl, 1, w(&[er(0.05), sie(0.1), Bund(0.2)]))],
        ..K
    },
    // 141 Somebody from the next village looks in.
    Klage {
        thema: Thema::Fremde,
        mit: Mit::Keiner,
        wo: Wo::Burg,
        wenn: &[ImLager, Uhr(7., 20.)],
        wege: &[gibt(Kohl, 1, w(&[er(0.15), Alle(0.04), R(Freigebig)])), w(&[er(-0.1), Alle(0.05), R(Streng)]), w(&[er(-0.15), G(Fisch, 2), R(Geizig)])],
        ..K
    },
    // 142 Where does the privy go?
    Klage {
        thema: Thema::Grenze,
        woran: &[Woran::KeinDach],
        wo: Wo::Hier,
        wenn: &[ImLager, Zelt],
        wege: &[w(&[er(0.25), sie(-0.2)]), w(&[er(-0.25), sie(0.2), Alle(0.02)]), kostet(2, w(&[er(0.05), sie(0.1), Bund(0.15)]))],
        sonst: &[Bund(-0.05)],
        ..K
    },
    // 143 A family with taxable wages asks for help with the levy.
    Klage {
        thema: Thema::Schuld,
        wo: Wo::Burg,
        wenn: &[Einwohner(30), Ab(5), Kind, Taler(2)],
        woran: &[Woran::Abgabe],
        wege: &[kostet(2, w(&[er(0.35), sie(-0.2), Bund(-0.2), R(Parteiisch)])), w(&[er(-0.25), sie(0.2), R(Streng)])],
        ..K
    },
    // 144 One bar at the anvil. The guard wants a spear, the smith wants tools.
    Klage {
        thema: Thema::Arbeit,
        wer: Wer::In(Schmiede),
        mit: Mit::In(Wachturm),
        wo: Wo::Arbeit,
        wenn: &[Hat(Schmiede), Hat(Wachturm), Da(Eisen, 1), Da(Brennholz, 1)],
        woran: &[Woran::Knapp(Waffen, 4)],
        wege: &[
            gibt(Eisen, 1, w(&[G(Brennholz, -1), G(Waffen, 1), er(-0.2), sie(0.3), R(Streng)])),
            gibt(Eisen, 1, w(&[G(Brennholz, -1), G(Werkzeug, 2), er(0.25), sie(-0.25), R(Mild)])),
            w(&[er(-0.2), sie(-0.2), Bund(0.2), R(Geizig)]),
        ],
        ..K
    },
    // 145 Two households, one tower. Who bears the cost of the night watch?
    Klage {
        thema: Thema::Ehre,
        wer: Wer::In(Wachturm),
        wo: Wo::Arbeit,
        wenn: &[Hat(Wachturm), Ab(6), NACHTS, Taler(3)],
        woran: &[Woran::NurEins(Wachturm)],
        wege: &[kostet(3, w(&[er(0.35), sie(-0.2), R(Freigebig)])), w(&[er(-0.3), sie(0.2), R(Geizig)])],
        ..K
    },
    // 146 Two trunks for the hearths or the saw.
    Klage {
        thema: Thema::Wald,
        wer: Wer::In(Holzfaeller),
        mit: Mit::In(Saege),
        wo: Wo::Arbeit,
        wenn: &[Einwohner(30), Ab(4), Da(Stamm, 2)],
        woran: &[Woran::Knapp(Brennholz, 36)],
        wege: &[gibt(Stamm, 2, w(&[G(Brennholz, 8), er(0.3), sie(-0.2), R(Mild)])), w(&[er(-0.2), sie(0.25), R(Streng)])],
        ..K
    },
    // 147 In a lean village, sell the fish or keep the catch?
    Klage {
        thema: Thema::Handel,
        wer: Wer::In(Fischer),
        wo: Wo::Arbeit,
        wenn: &[Hat(Marktplatz), Uhr(8., 17.), Da(Fisch, 4)],
        woran: &[Woran::Hunger],
        wege: &[gibt(Fisch, 4, w(&[T(10), er(0.25), sie(-0.3), Alle(-0.06), R(Geizig)])), w(&[er(-0.2), sie(0.25), R(Mild)])],
        ..K
    },
    // 148 The only inn. Who pays for a round?
    Klage {
        thema: Thema::Fest,
        wer: Wer::In(Taverne),
        wo: Wo::Arbeit,
        wenn: &[Hat(Taverne), Ausschank, Da(Bier, 1)],
        woran: &[Woran::NurEins(Taverne)],
        wege: &[
            gibt(Bier, 1, w(&[er(-0.35), sie(0.3), Alle(0.12), R(Freigebig)])),
            kostet(5, gibt(Bier, 1, w(&[er(0.25), sie(0.25), Alle(0.12), Bund(0.2), R(Gerecht)]))),
            w(&[er(0.15), sie(-0.25), R(Geizig)]),
        ],
        ..K
    },
    // 149 Grind flour or save the grain for the next brew.
    Klage {
        thema: Thema::Land,
        wer: Wer::In(Muehle),
        mit: Mit::In(Braukeller),
        wo: Wo::Arbeit,
        wenn: &[Einwohner(30), Hat(Braukeller), Da(Korn, 4)],
        woran: &[Woran::Knapp(Mehl, 5)],
        wege: &[
            gibt(Korn, 4, w(&[G(Mehl, 4), er(0.3), sie(-0.3), R(Streng)])),
            gibt(Korn, 2, w(&[G(Mehl, 2), er(0.2), sie(0.2), Bund(0.2), R(Gerecht)])),
            w(&[er(-0.2), sie(0.3), R(Mild)]),
        ],
        ..K
    },
    // 150 The chest has dipped below the reserve. Raise the tithe?
    Klage {
        thema: Thema::Schuld,
        wo: Wo::Burg,
        wenn: &[Einwohner(35), Ab(6), Zehnt],
        woran: &[Woran::Ruecklage],
        wege: &[w(&[er(0.25), sie(-0.25), Alle(-0.12), R(Streng)]), w(&[er(-0.2), sie(0.2), R(Mild)])],
        ..K
    },
    // 151 Loose stones in the quarry. Pay for extra hands, demand them, or leave the stones.
    Klage {
        thema: Thema::Arbeit,
        wer: Wer::In(Steinbruch),
        wo: Wo::Arbeit,
        wenn: &[Einwohner(35), Ab(6), Hat(Steinbruch)],
        woran: &[Woran::Knapp(Stein, 14), Woran::NurEins(Steinbruch)],
        wege: &[
            kostet(5, w(&[G(Stein, 3), er(0.25), sie(0.25), Bund(0.2), R(Gerecht)])),
            w(&[G(Stein, 3), er(0.15), sie(-0.35), Bund(-0.3), R(Streng)]),
            w(&[er(-0.2), sie(0.2), R(Mild)]),
        ],
        ..K
    },
    // 152 A private axe for the common store.
    Klage {
        thema: Thema::Erbe,
        wo: Wo::Tuer,
        wenn: &[Einwohner(40), Ab(8), Haeuser],
        woran: &[Woran::Knapp(Werkzeug, 8)],
        wege: &[
            kostet(6, w(&[G(Werkzeug, 1), er(0.25), sie(0.2), Bund(0.2), R(Gerecht)])),
            w(&[G(Werkzeug, 1), er(-0.4), sie(0.2), Bund(-0.4), R(Parteiisch)]),
            w(&[er(0.25), sie(-0.25), R(Mild)]),
        ],
        ..K
    },
];

impl Welt {
    /// Whether day, weather, stores and name allow it. What depends on the two people is asked with them.
    pub(crate) fn fall_passt(&self, f: &Klage) -> bool {
        self.umstaende(f, false)
    }
    fn umstaende(&self, f: &Klage, offen: bool) -> bool {
        f.wenn.iter().all(|w| match *w {
            // Once asked, having fewer goods rules out an answer, not the whole question.
            Da(..) | Taler(_) if offen => true,
            Hat(a) => self.hat(a),
            Einwohner(n) => self.einwohner() >= n,
            Zehnt => self.steuer.satz == crate::steuer::ZEHNT,
            Ausschank => !self.schankpause() && (17. ..crate::not::SPERRSTUNDE).contains(&self.stunde()),
            Ernte => self.bauten.iter().any(|b| b.fortschritt() > 0. && !b.fertig() && !b.abriss() && !b.art.offen()),
            // The rain they see coming must reach the village within three hours.
            Regen => (0..=6).any(|i| self.himmel().schuettet(self.uhr() + i as f64 * crate::TAG as f64 / 48.)),
            Hell => !self.nacht(),
            AmBach => !self.land.laeufe.is_empty() && !self.himmel().schuettet(self.uhr()),
            Da(w, n) => self.lieferbar(w) >= n,
            Taler(n) => self.taler >= n,
            Jahr(j) => self.jahreszeit() == j,
            NichtWinter => self.jahreszeit() != 3,
            Ab(t) => self.tag() >= t,
            Nass => self.regentag(),
            Uhr(a, b) => crate::schritte::zwischen(self.stunde(), (a, b)),
            Rang(r) => self.rang >= r,
            Ruf(r) => self.regie.leumund.gilt(r),
            ImLager => self.lagerplatz(),
            ImDorf => !self.lagerplatz(),
            Haeuser | Zelt | Zelt2 | Kind | Kind2 | Tochter2 | Ledig | Alt | OhneScheuche | Feinde | Freunde => true,
        })
    }
    fn paar_passt(&self, f: &Klage, a: &Mensch, b: Option<&Mensch>, acker: Option<u32>) -> bool {
        if f.wenn.contains(&Zelt) && f.wenn.contains(&Zelt2) {
            let wartet = |m: &Mensch| self.haushalt(m.haushalt).is_some_and(|h| h.sucht_dach() && !self.wartet_auf_haus(h.id));
            if self.regie.naechstes_haus.is_some() || !wartet(a) || !b.is_some_and(wartet) {
                return false;
            }
            // The one who speaks says how long they have been waiting, so nobody may have come before them.
            let seit = |m: &Mensch| self.haushalt(m.haushalt).map(|h| h.seit);
            if b.is_some_and(|b| seit(b) < seit(a)) {
                return false;
            }
        }
        let haus = |m: &Mensch| self.haushalt(m.haushalt).is_some_and(|h| h.haus.is_some());
        let kind = |m: &Mensch, tochter: bool| {
            self.dorf()
                .any(|x| x.haushalt == m.haushalt && x.wer == Person::Kind && x.tot().is_none() && !x.fort && (!tochter || crate::leben::ausgewachsen(&x.name) == Person::Frau))
        };
        let bund = b.map_or(0., |b| self.bund(a.haushalt, b.haushalt));
        f.wenn.iter().all(|w| match *w {
            Ledig => self.erwachsenes_kind(a) && b.is_some_and(|b| b.wer != a.wer && self.erwachsenes_kind(b)),
            Alt => a.alt(),
            Ernte => acker.is_none_or(|id| Some(id) == a.arbeit) && a.arbeit.and_then(|id| self.bau(id)).is_some_and(|b| b.art == Acker && b.fertig() && b.reif >= 4),
            Haeuser => haus(a) && b.is_none_or(haus),
            Zelt => !haus(a),
            Zelt2 => b.is_some_and(|b| !haus(b)),
            Kind => kind(a, false),
            Kind2 | Tochter2 => b.is_some_and(|m| kind(m, *w == Tochter2)),
            OhneScheuche => acker.or(a.arbeit).and_then(|id| self.bau(id)).is_some_and(|b| b.art == Acker && b.fertig() && !b.scheuche),
            Feinde => bund <= -crate::gelegenheit::FREUNDE,
            Freunde => bund >= crate::gelegenheit::FREUNDE,
            _ => true,
        })
    }
    /// What is behind it with these two, as the village stands now.
    pub(crate) fn fall_grund(&self, f: &Klage, a: &Mensch, b: Option<&Mensch>) -> Option<Woran> {
        f.woran.iter().copied().find(|w| self.woran_gilt(*w, a.haushalt, b.map(|b| b.haushalt)))
    }
    /// Still true? As soon as it is not, the grudge that came of it has no ground any more, see nachspiel.rs.
    pub(crate) fn woran_gilt(&self, w: Woran, a: u32, b: Option<u32>) -> bool {
        let tuer = |h: u32| self.bau(self.heim(h)).map(|b| b.tuer());
        let zahl = |a: Art| self.bauten.iter().filter(|b| b.art == a && b.fertig()).count();
        let ohne = |h: u32| self.haushalt(h).is_some_and(|h| h.haus.is_none());
        match w {
            Woran::Nah => b.is_some_and(|b| matches!((tuer(a), tuer(b)), (Some(x), Some(y)) if abstand(x, y) < NAH)),
            Woran::KeinDach => ohne(a) || b.is_some_and(ohne),
            Woran::Voll => self.dorf().filter(|m| m.haushalt == a && m.tot().is_none()).count() >= VOLL || self.wohnen_hier(self.heim(a)) > 1,
            Woran::Fehlt(a) => zahl(a) == 0,
            Woran::NurEins(a) => zahl(a) == 1,
            Woran::Bei(art) => tuer(a).is_some_and(|t| self.bauten.iter().any(|x| x.art == art && x.fertig() && abstand(x.ort, t) < NEBENAN)),
            Woran::Knapp(w, n) => self.bestand(w) < n as u32,
            Woran::Hunger => self.essen_reicht() < KNAPP,
            Woran::Haende => self.bauten.iter().any(|b| b.fertig() && b.art.plan().haende as usize > self.haende(b.id)),
            Woran::Zwist => b.is_some_and(|b| {
                let dank = |h: u32| self.haushalt(h).map_or(0., |h| h.dank());
                let zank = |h: u32| self.haushalt(h).is_some_and(|h| h.zank() > 0.);
                self.bund(a, b) <= -ZWIST || zank(a) && zank(b) || (dank(a) - dank(b)).abs() > NEID
            }),
            Woran::Freunde => b.is_some_and(|b| self.bund(a, b) >= crate::gelegenheit::FREUNDE),
            Woran::Abgabe => self.haushalt(a).is_some_and(|h| h.verdient() as i64 * self.steuer.satz as i64 >= 100 * crate::steuer::PFENNIG as i64),
            Woran::Ruecklage => self.taler < self.steuer.ruecklage,
            Woran::Steuer => self.steuer.satz > crate::steuer::ZEHNT,
            Woran::Unmut => self.beliebtheit() < 50.,
            Woran::Krank => self.dorf().any(|m| m.krank() && m.tot().is_none()),
            Woran::Genug => self.essen_reicht() >= KNAPP,
            Woran::Dank => self.haushalt(a).is_some_and(|h| h.dank() > crate::wirkt::MERKT),
            Woran::Name | Woran::Zeit => true,
        }
    }
    /// Recheck the people and the setting at the last possible moment, also for delayed questions.
    pub(crate) fn frage_gilt(&self, g: &Gelegenheit) -> bool {
        let Fall::Dorf(k) = g.was else { return true };
        let Some(f) = FAELLE.get(k as usize) else { return false };
        if UNTER_SICH.contains(&k) {
            return true;
        }
        if !self.ort_bleibt(g) || !self.grund_bleibt(k, g.mensch, g.zweiter) {
            return false;
        }
        let da = |id| self.wer(id).filter(|m| m.tauglich() && self.haushalt(m.haushalt).is_some_and(|h| !h.koffer()));
        let Some(a) = da(g.mensch) else { return false };
        let b = g.zweiter.and_then(da);
        // A collection or a change at the tax slider can settle these before the lord answers.
        if matches!(k, STEUERHILFE | MEHR_STEUER) && self.fall_grund(f, a, b).is_none() {
            return false;
        }
        if !self.umstaende(f, true) || !self.paar_passt(f, a, b, g.acker) {
            return false;
        }
        if g.acker.is_none()
            && let Wer::In(art) = f.wer
            && !self.arbeitet_in(a, art)
        {
            return false;
        }
        match f.mit {
            Mit::Keiner => true,
            Mit::Nachbar => b.is_some_and(|m| m.haushalt != a.haushalt),
            Mit::In(art) => b.is_some_and(|m| m.haushalt != a.haushalt && self.arbeitet_in(m, art)),
        }
    }
    fn arbeitet_in(&self, m: &Mensch, a: Art) -> bool {
        m.arbeit.and_then(|id| self.bau(id)).is_some_and(|b| b.art == a && b.fertig())
    }
    /// Looks for the two it could happen to right now. Faces one has not seen for long come first, then who is near.
    pub(crate) fn fall_besetzt(&mut self, k: u8) -> Option<Gelegenheit> {
        let f = &FAELLE[k as usize];
        let los = self.zufall.unter(1000);
        let eben = |m: &Mensch| self.regie.gesichter.iter().rev().position(|&x| x == m.id).map_or(0, |i| 9 - i.min(8));
        let mut v: Vec<&Mensch> = self
            .dorf()
            .filter(|m| self.ansprechbar(m) && self.haushalt(m.haushalt).is_some_and(|h| !h.koffer() && h.trauer() <= 0.3))
            .filter(|m| match f.wer {
                Wer::Alle => !self.ist_wache(m),
                Wer::In(a) => self.arbeitet_in(m, a),
            })
            .collect();
        v.sort_by_key(|m| (eben(m), (m.id as usize ^ los).wrapping_mul(2654435761) >> 7 & 1023));
        let (a, b) = v.into_iter().take(if self.lange_nichts() { 40 } else { 8 }).find_map(|m| {
            if f.mit == Mit::Keiner {
                return (self.paar_passt(f, m, None, None) && self.fall_grund(f, m, None).is_some()).then_some((m.id, None));
            }
            let andere = self.dorf().filter(|x| {
                x.haushalt != m.haushalt
                    && self.ansprechbar(x)
                    && self.haushalt(x.haushalt).is_some_and(|h| !h.koffer())
                    && match f.mit {
                        Mit::In(a) => self.arbeitet_in(x, a),
                        _ => !self.ist_wache(x),
                    }
                    && self.paar_passt(f, m, Some(x), None)
                    && self.fall_grund(f, m, Some(x)).is_some()
            });
            let z = andere.min_by(|x, y| (eben(x), abstand(m.ort, x.ort)).partial_cmp(&(eben(y), abstand(m.ort, y.ort))).unwrap())?;
            Some((m.id, Some(z.id)))
        })?;
        for id in [Some(a), b].into_iter().flatten() {
            self.regie.gesichter.push(id);
        }
        let zuviel = self.regie.gesichter.len().saturating_sub(16);
        self.regie.gesichter.drain(..zuviel);
        self.fall_mit(k, a, b)
    }
    /// The same with these two. None if it needs another one who is not there.
    pub(crate) fn fall_mit(&self, k: u8, a: u32, b: Option<u32>) -> Option<Gelegenheit> {
        let f = FAELLE.get(k as usize)?;
        let b = b.filter(|_| f.mit != Mit::Keiner);
        if f.mit != Mit::Keiner && b.is_none() {
            return None;
        }
        if !self.grund_bleibt(k, a, b) {
            return None;
        }
        let da = self.wer(a)?.ort;
        let ort = match k {
            3 => self.streitzaun(a)?,
            7 => self.alte_eiche(a)?,
            47 => self.land.baeume[self.jungwald(a)?[0]].ort,
            _ => self.wohin(a, b, da, f.wo).map_or(da, |x| x.0),
        };
        if k == 47 {
            self.pflanzplaetze(ort)?;
        }
        let mut g = Gelegenheit::neu(Fall::Dorf(k), a).bei(ort).sonst(f.sonst);
        if matches!(k, KRAEHEN | ERNTEHILFE) {
            g.acker = self.wer(a)?.arbeit;
        }
        g.zweiter = b;
        g.woran = self.wer(a).and_then(|m| self.fall_grund(f, m, b.and_then(|b| self.wer(b))));
        g.frist = (f.frist > 0.).then_some(f.frist);
        g.wege = f.wege.iter().map(|w| Weg { taler: w.taler, ware: w.ware, folgen: w.folgen.to_vec() }).collect();
        Some(g)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gelegenheit::Fall;
    /// A scarecrow stands on the field if the lord said so, and only then.
    #[test]
    fn die_vogelscheuche_steht_nur_nach_der_antwort() {
        for k in 0..3 {
            let mut w = Welt::neu(1);
            (w.ohne_vorfaelle, w.offen) = (true, 10);
            let o = (0..6000).map(|i| (22. + (i as f32).sqrt(), i as f32 * 2.399)).map(|(r, v)| [r * v.sin(), r * v.cos()]);
            let o = o.into_iter().find(|&[x, y]| (-10..=10).all(|k| (-10..=10).all(|q| w.karte_frei([x + q as f32, y + k as f32])))).unwrap();
            let acker = w.stelle_hin(Acker, o, 0.);
            w.nach_dem_laden();
            assert!(!w.bau(acker).unwrap().scheuche);
            let a = w.dorf().find(|m| m.tauglich()).unwrap().clone();
            let b = w.dorf().find(|m| m.haushalt != a.haushalt).unwrap().id;
            w.leute.iter_mut().find(|m| m.id == a.id).unwrap().arbeit = Some(acker);
            w.mache(Brennholz, 5);
            let mut g = w.fall_mit(KRAEHEN, a.id, Some(b)).unwrap();
            assert_eq!(g.was, Fall::Dorf(KRAEHEN));
            g.id = 1;
            w.regie.offen = vec![g];
            assert!(w.richte(1, k), "answer {k}");
            assert_eq!(w.bau(acker).unwrap().scheuche, k == 2, "answer {k}");
        }
    }
}
