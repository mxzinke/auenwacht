//! Many little stories, each told once: who has it, where, when, and what one sees happen after every answer.
//! Whatever the words speak of as being there stands in `dinge`; a test holds them to it.
//! The words stand in the same order in bild/src/geschichten.rs. Saves remember the numbers, so new ones go to the end.
use crate::bauen::Art::{self, Acker, Backstube, Fischer, Holzfaeller, Saege, Steinbruch};
use crate::leute::Haltung::{self, *};
use crate::natur::Natur;
use crate::requisit::{
    Akt::{self, *},
    Auftritt,
    Her::{self, *},
    Platz::{self, Auf as Am, Baum, Kopf as Obenauf, Kopf2 as Obenauf2, Rand, Scheuche, Vorn, Wasser},
    Regung::{self, *},
    Ziel, Zutat,
};
use crate::{Ware, Ware::*};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wer {
    Alle,
    Mann,
    Frau,
    Kind,
    /// With a beard, so that something can hang in it.
    Baertig,
    /// Somebody who works there.
    In(Art),
    /// The one who had the earlier story, or the other one in it.
    Wieder,
    Anderer,
    /// Nobody from here: comes up the road through the snow.
    Wanderer,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mit {
    Keiner,
    Nachbar,
    /// Grown up, from the same house.
    Haus,
    Kollege,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wo {
    Hier,
    Tuer,
    /// At the door of the other one, or of the nearest neighbour.
    Drueben,
    Burg,
    Brunnen,
    Arbeit,
    Lager,
    Taverne,
    Beet,
    /// The garden of the other one.
    Beet2,
    Wald,
    Ufer,
    /// Beside the other one of the two.
    Ihm,
    /// Beside this one of the things in the story.
    Zu(u8),
}
/// What one after the other is done once the answer is given.
#[derive(Clone, Copy, Debug)]
pub enum S {
    Geh(Wo),
    Renn(Wo),
    Schau(Wo),
    Tu(Haltung, f32),
    /// Fetches a bucket from the nearest house, and empties it over the other one.
    Eimer,
    Guss,
    Umarme,
    /// Now it shows how it went.
    Aus,
    /// Everybody near by does.
    Alle(Haltung, f32),
    /// This becomes of the thing with this number, at the end of the last gesture.
    D(u8, Akt),
    /// The same, but only if it ends this way.
    Nur(u8, u8, Akt),
    /// Goes in there and comes out with it, or leaves it inside.
    Hol(Wo, u8),
    Bring(Wo, u8),
}
use S::*;
#[derive(Clone, Copy, Debug)]
pub struct Folge {
    pub taler: i32,
    pub ware: Option<(Ware, i32)>,
    pub er: f32,
    pub sie: f32,
    pub dorf: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Antwort {
    pub taler: i32,
    pub ware: Option<(Ware, u16)>,
    /// What the one with the story does, and what the other one or a helper.
    pub a: &'static [S],
    pub b: &'static [S],
    /// How it may end, equally likely.
    pub aus: &'static [Folge],
}
/// What the winter asks, once each and never two within two days.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Frage {
    /// Warm parlours, or logs for later.
    Holz,
    /// A bed until he has thawed, or for good.
    Quartier,
    /// Fish or fun.
    Eis,
    /// The tax is not there: let go, given time, or taken. Asked at any time of the year, see steuer.rs.
    Steuer,
}
/// Only after this story ended with one of these answers.
#[derive(Clone, Copy, Debug)]
pub struct Nach(pub u8, pub &'static [u8]);
#[derive(Clone, Copy, Debug)]
pub struct Klein {
    pub zeit: (f32, f32),
    pub wer: Wer,
    pub mit: Mit,
    pub wo: Wo,
    pub tun: [Haltung; 2],
    /// What the other one does all the time, if not this and that.
    pub dazu: Option<Haltung>,
    /// Everything the words speak of as if it were there.
    pub dinge: &'static [Auftritt],
    /// Spring, summer, autumn, winter.
    pub jahr: [bool; 4],
    /// What has to be about besides the things in it, see natur.rs.
    pub natur: &'static [Natur],
    pub regen: bool,
    /// Only a town has such troubles.
    pub stadt: bool,
    pub nach: Option<Nach>,
    /// The winter wants to know, see winterfrage.rs.
    pub frage: Option<Frage>,
    pub antworten: &'static [Antwort],
}
/// Numbers of stories in the chronicle.
pub const AB: u8 = 100;
/// Nobody listened.
pub const STUMM: u8 = 99;

const N: Folge = Folge { taler: 0, ware: None, er: 0., sie: 0., dorf: 0. };
const GUT: Folge = Folge { er: 0.3, ..N };
const FROH: Folge = Folge { er: 0.2, sie: 0.1, dorf: 0.08, ..N };
const BEIDE: Folge = Folge { er: 0.25, sie: 0.25, ..N };
const SAUER: Folge = Folge { er: -0.2, ..N };
const IHN: Folge = Folge { er: 0.25, sie: -0.2, ..N };
const SIE: Folge = Folge { er: -0.2, sie: 0.25, ..N };
const fn t(taler: i32) -> Folge {
    Folge { taler, ..GUT }
}
const fn x(ware: Ware, n: i32) -> Folge {
    Folge { ware: Some((ware, n)), ..GUT }
}
const fn a(a: &'static [S], b: &'static [S], aus: &'static [Folge]) -> Antwort {
    Antwort { taler: 0, ware: None, a, b, aus }
}
const fn kostet(n: i32, x: Antwort) -> Antwort {
    Antwort { taler: n, ..x }
}
const fn gibt(w: Ware, n: u16, x: Antwort) -> Antwort {
    Antwort { ware: Some((w, n)), ..x }
}
const IMMER: [bool; 4] = [true; 4];
const WARM: [bool; 4] = [true, true, true, false];
const KALT: [bool; 4] = [false, false, false, true];
const TAGS: (f32, f32) = (7.5, 17.);
const ABENDS: (f32, f32) = (18.4, 22.6);
const NACHTS: (f32, f32) = (21.6, 4.4);
const MORGENS: (f32, f32) = (4.2, 8.5);
const K: Klein = Klein {
    zeit: TAGS,
    wer: Wer::Alle,
    mit: Mit::Keiner,
    wo: Wo::Tuer,
    tun: [Reden, Zeigen],
    dazu: None,
    dinge: &[],
    jahr: IMMER,
    natur: &[],
    regen: false,
    stadt: false,
    nach: None,
    frage: None,
    antworten: &[],
};
const fn d(was: Zutat, her: Her, platz: Platz, regung: Regung) -> Auftritt {
    Auftritt { was, her, platz, regung, spaeter: false }
}
/// Only comes with an answer.
const fn dann(was: Zutat, her: Her, platz: Platz, regung: Regung) -> Auftritt {
    Auftritt { was, her, platz, regung, spaeter: true }
}
use Mit::{Haus, Kollege, Nachbar};
use Wer::{Anderer, Baertig, Frau, In, Kind, Mann, Wanderer, Wieder};
use Wo::Wald;
use Wo::*;

pub(crate) const HAHN: u8 = 36;
const EIMER: &[S] = &[Eimer, Geh(Ihm), Guss, Aus, Tu(Lachen, 1.84)];

pub const KLEIN: &[Klein] = &[
    // 0 The cock that lives with the steward.
    Klein {
        zeit: TAGS,
        wer: Wieder,
        wo: Burg,
        tun: [Zeigen, Lachen],
        dinge: &[d(Zutat::Hahn, Vogt, Vorn(1.5, 0.6), Ruht), d(Zutat::Muetze, Vogt, Am(0), Ruht), d(Zutat::Ei, Her::Hand, Platz::Hand, Ruht)],
        nach: Some(Nach(HAHN, &[2])),
        antworten: &[
            a(&[Tu(Rufen, 1.6), D(0, Zum(Ziel::Brunnen)), Renn(Brunnen), Tu(Fang, 2.), D(1, Nimm), Bring(Burg, 1), D(2, Akt::Fort), Aus, Geh(Burg), Tu(Staunen, 2.5)], &[], &[GUT]),
            a(&[Tu(Essen, 6.), D(2, Akt::Fort), Schau(Burg), Tu(Verbeugen, 2.4), Aus, Tu(Lachen, 1.84)], &[], &[FROH]),
        ],
        ..K
    },
    // 1 The cock that was soup.
    Klein {
        zeit: (8., 11.5),
        wer: Anderer,
        wo: Tuer,
        tun: [Strecken, Reden],
        dinge: &[dann(Zutat::Hahn, Her::Hand, Platz::Hand, Ruht)],
        nach: Some(Nach(HAHN, &[0])),
        antworten: &[
            kostet(2, a(&[Hol(Burg, 0), Geh(Tuer), Tu(Ablegen, 1.2), D(0, Leg), Tu(Stehen, 1.), D(0, Tut(Ruft)), Aus, Tu(Jubeln, 2.4)], &[], &[GUT])),
            a(&[Geh(Drueben), Tu(Klopfen, 2.5), Tu(Rufen, 1.6), Aus, Tu(Rufen, 1.6)], &[], &[Folge { er: 0.1, dorf: -0.05, ..N }]),
        ],
        ..K
    },
    // 2 The cock that stayed.
    Klein {
        wer: Wieder,
        mit: Nachbar,
        wo: Drueben,
        tun: [Rufen, Zeigen],
        dinge: &[d(Zutat::Hahn, Stall, Vorn(1.9, 1.3), Ruft), dann(Zutat::Kaese, Her::Hand, Platz::Hand, Ruht)],
        nach: Some(Nach(HAHN, &[1])),
        antworten: &[
            a(&[Tu(Stehen, 4.), Tu(Staunen, 2.5)], &[Geh(Ihm), Tu(Heben, 1.2), D(1, Nimm), Aus, Tu(Essen, 5.), D(1, Akt::Fort), Tu(Lachen, 1.84)], &[BEIDE]),
            a(&[Tu(Rufen, 1.6), Tu(Rufen, 1.6), Aus, Tu(Zeigen, 3.26)], &[Tu(Rufen, 1.6), Tu(Zeigen, 3.26)], &[N]),
        ],
        ..K
    },
    // 3 The fence that moves.
    Klein {
        mit: Nachbar,
        wo: Beet,
        tun: [Zeigen, Reden],
        dinge: &[
            d(Zutat::Zaun, Da, Vorn(1.1, 0.), Ruht),
            d(Zutat::Schuh, Her::Hand, Platz::Hand, Ruht),
            dann(Zutat::Zaun, Da, Vorn(1.5, 0.75), Ruht),
            dann(Zutat::Huhn, Stall, Vorn(1.3, 0.4), Ruht),
        ],
        antworten: &[
            a(&[Tu(Heben, 1.2), Tu(Haemmern, 6.), Aus, Tu(Jubeln, 2.4)], &[Tu(Zeigen, 3.26), Tu(Reden, 5.)], &[IHN]),
            a(
                &[Tu(Haemmern, 2.), D(2, Waechst), Tu(Haemmern, 5.), D(3, Kommt), Tu(Haemmern, 5.), Aus, Tu(Zeigen, 3.26)],
                &[Tu(Haemmern, 12.), Tu(Zeigen, 3.26)],
                &[Folge { er: -0.1, sie: -0.1, dorf: 0.05, ..N }],
            ),
        ],
        ..K
    },
    // 4 The ladder.
    Klein {
        natur: &[Natur::NichtWinter],
        mit: Nachbar,
        wo: Drueben,
        tun: [Klopfen, Reden],
        dinge: &[dann(Zutat::Leiter, Her::Hand, Platz::Hand, Ruht)],
        antworten: &[
            a(&[Tu(Winken, 2.45), Tu(Stehen, 9.), Tu(Verbeugen, 2.4)], &[Hol(Tuer, 0), Geh(Ihm), Tu(Reden, 1.2), D(0, Gib), Aus, Tu(Winken, 2.45)], &[IHN]),
            kostet(1, a(&[Hol(Burg, 0), Geh(Burg), Aus, Tu(Stehen, 3.)], &[Tu(Jubeln, 2.4)], &[BEIDE])),
        ],
        ..K
    },
    // 5 One shoe.
    Klein {
        wo: Brunnen,
        tun: [Suchen, Zeigen],
        dinge: &[d(Zutat::Schuh, Her::Hand, Platz::Hand, Ruht)],
        antworten: &[
            a(&[Geh(Lager), Tu(Suchen, 4.5), Geh(Brunnen), Tu(Suchen, 3.), Tu(Staunen, 2.5), Aus, Tu(Lachen, 1.84)], &[], &[GUT]),
            a(&[Tu(Tanzen, 3.), Alle(Tanzen, 7.), Tu(Tanzen, 6.), Aus, Tu(Verbeugen, 2.4)], &[], &[GUT]),
        ],
        ..K
    },
    // 6 The pig walks out.
    Klein {
        wo: Tuer,
        tun: [Rufen, Weinen],
        dinge: &[d(Zutat::Schwein, Stall, Platz::Fern(9.), Ruht)],
        antworten: &[
            a(
                &[Renn(Zu(0)), Tu(Rufen, 1.6), Tu(Winken, 2.45), D(0, Folgt), Geh(Tuer), Tu(Stehen, 5.), Aus, Tu(Jubeln, 2.4)],
                &[Renn(Zu(0)), Tu(Rufen, 1.6), Tu(Zeigen, 3.26), Tu(Rufen, 1.6)],
                &[GUT],
            ),
            a(&[Schau(Zu(0)), Tu(Winken, 2.45), D(0, Ab(Ziel::Wald)), Tu(Stehen, 3.), Aus, Tu(Winken, 2.45)], &[], &[SAUER]),
        ],
        ..K
    },
    // 7 And comes by for a visit.
    Klein {
        natur: &[Natur::NichtFruehling],
        wer: Wieder,
        wo: Tuer,
        tun: [Zeigen, Staunen],
        dinge: &[d(Zutat::Schwein, Her::Wald, Vorn(1.9, 0.9), Ruht), d(Zutat::Schwein, Her::Wald, Vorn(1.9, -0.9), Ruht), dann(Zutat::Trog, Her::Hand, Platz::Hand, Ruht)],
        nach: Some(Nach(AB + 6, &[1])),
        antworten: &[
            a(
                &[
                    Hol(Tuer, 2),
                    Geh(Tuer),
                    Tu(Ablegen, 1.2),
                    D(2, Leg),
                    D(0, Zum(Ziel::Ding(2))),
                    D(1, Zum(Ziel::Ding(2))),
                    Tu(Rufen, 1.6),
                    D(0, Tut(Frisst)),
                    D(1, Tut(Frisst)),
                    Tu(Stehen, 9.),
                    Aus,
                    Tu(Jubeln, 2.4),
                ],
                &[Geh(Ihm), Tu(Staunen, 2.5), Tu(Stehen, 9.), Tu(Lachen, 1.84)],
                &[FROH],
            ),
            a(&[Schau(Zu(0)), Tu(Winken, 2.45), D(0, Ab(Ziel::Wald)), D(1, Ab(Ziel::Wald)), Tu(Verbeugen, 2.4), Aus], &[], &[GUT]),
        ],
        ..K
    },
    // 8 Baked by mistake.
    Klein {
        wer: In(Backstube),
        wo: Arbeit,
        tun: [Suchen, Reden],
        dinge: &[d(Zutat::Laib, Her::Hand, Platz::Hand, Ruht), dann(Zutat::Maus, Her::Hand, Platz::Hand, Ruht)],
        antworten: &[
            a(&[Tu(Suchen, 4.5), Tu(Reden, 3.), D(1, Huepf(Ziel::Lager)), Tu(Aufschrecken, 1.2), Aus, Tu(Zeigen, 3.26)], &[Geh(Ihm), Tu(Staunen, 5.), Tu(Lachen, 1.84)], &[GUT]),
            a(&[Tu(Rufen, 1.6), Alle(Staunen, 2.5), Tu(Verbeugen, 2.4), Aus], &[], &[Folge { er: -0.1, dorf: -0.03, ..N }]),
        ],
        ..K
    },
    // 9 The beard.
    Klein {
        natur: &[Natur::NichtWinter],
        wer: Baertig,
        mit: Haus,
        wo: Brunnen,
        tun: [Reden, Zeigen],
        antworten: &[
            a(&[Schau(Brunnen), Tu(Schoepfen, 8.), Tu(Strecken, 3.7), Aus, Tu(Winken, 2.45)], &[Tu(Staunen, 2.5), Tu(Lachen, 1.84)], &[BEIDE]),
            a(&[Tu(Essen, 7.), Aus, Tu(Lachen, 1.84)], &[Tu(Staunen, 2.5)], &[IHN]),
        ],
        ..K
    },
    // 10 The frog that knows the weather.
    Klein {
        jahr: WARM,
        wo: Brunnen,
        tun: [Zeigen, Staunen],
        dinge: &[d(Zutat::Frosch, Tiefe, Rand(0.75), Ruft), dann(Zutat::Frosch, Tiefe, Rand(-0.7), Ruft)],
        antworten: &[
            a(&[Tu(Suchen, 4.5), Tu(Zeigen, 3.26), Aus, Tu(Rufen, 1.6)], &[], &[FROH]),
            a(&[Tu(Verbeugen, 2.4), D(1, Kommt), Tu(Staunen, 2.5), Tu(Zeigen, 3.26), Aus, Tu(Lachen, 1.84)], &[], &[N]),
        ],
        ..K
    },
    // 11 A wish down the well.
    Klein {
        natur: &[Natur::Frosch],
        wer: Kind,
        wo: Brunnen,
        tun: [Suchen, Weinen],
        dinge: &[dann(Zutat::Muenze, Her::Hand, Platz::Hand, Ruht), dann(Zutat::Frosch, Tiefe, Rand(0.6), Ruht)],
        antworten: &[
            kostet(
                1,
                a(&[Tu(Jubeln, 2.4), D(0, Nimm), Schau(Brunnen), Tu(Stehen, 1.), Tu(Abschlagen, 0.5), D(0, Wirf(Ziel::Brunnen)), Tu(Suchen, 3.), Aus, Tu(Weinen, 5.)], &[], &[GUT]),
            ),
            a(
                &[Tu(Winken, 2.45), Tu(Jubeln, 2.4), Tu(Stehen, 12.)],
                &[Geh(Brunnen), Tu(Schoepfen, 8.), D(1, Kommt), Tu(Staunen, 2.5), Tu(Fang, 2.), D(1, Nimm), Geh(Ihm), Tu(Stehen, 0.8), D(1, Gib), Aus, Tu(Lachen, 1.84)],
                &[t(1)],
            ),
        ],
        ..K
    },
    // 12 The carved steward.
    Klein {
        mit: Nachbar,
        wo: Tuer,
        tun: [Zeigen, Reden],
        dinge: &[dann(Zutat::Klotz, Her::Hand, Platz::Hand, Ruht)],
        antworten: &[
            a(
                &[Hol(Tuer, 0), Geh(Tuer), Tu(Ablegen, 1.2), D(0, Leg), Tu(Haemmern, 6.), D(0, Wird(Zutat::Holzvogt)), Tu(Haemmern, 4.), Aus, Tu(Zeigen, 3.26)],
                &[Tu(Lachen, 1.84), Tu(Verbeugen, 2.4)],
                &[GUT],
            ),
            a(
                &[Hol(Tuer, 0), Geh(Tuer), Tu(Ablegen, 1.2), D(0, Leg), Tu(Haemmern, 6.), D(0, Wird(Zutat::Holzmann)), Tu(Haemmern, 4.), Aus, Tu(Zeigen, 3.26)],
                &[Tu(Verbeugen, 2.4), Tu(Lachen, 1.84)],
                &[SIE],
            ),
        ],
        ..K
    },
    // 13 One egg since Easter.
    Klein {
        natur: &[Natur::NichtFruehling],
        mit: Nachbar,
        wo: Drueben,
        tun: [Klopfen, Zeigen],
        dinge: &[dann(Zutat::Huhn, Her::Hand, Platz::Hand, Ruht), dann(Zutat::Ei, Her::Hand, Platz::Hand, Ruht)],
        antworten: &[
            a(&[Tu(Winken, 2.45), Tu(Stehen, 9.), Tu(Staunen, 2.5)], &[Hol(Tuer, 0), Geh(Ihm), Tu(Reden, 1.2), D(0, Gib), Aus, Tu(Verbeugen, 2.4)], &[IHN]),
            a(&[Tu(Zeigen, 3.26), Tu(Stehen, 9.), Tu(Staunen, 2.5)], &[Hol(Tuer, 1), Geh(Ihm), Tu(Reden, 1.2), D(1, Gib), Aus, Tu(Jubeln, 2.4)], &[SIE]),
        ],
        ..K
    },
    // 14 The tooth and the door.
    Klein {
        mit: Haus,
        wo: Tuer,
        tun: [Zeigen, Frieren],
        dinge: &[d(Zutat::Faden, Her::Hand, Platz::Tuer, Ruht)],
        antworten: &[
            a(&[Tu(Frieren, 3.), Tu(Aufschrecken, 1.2), D(0, Akt::Fort), Aus, Tu(Jubeln, 2.4)], &[Geh(Ihm), Tu(Heben, 1.2), Tu(Lachen, 1.84)], &[GUT]),
            a(&[Tu(Singen, 8.), Aus, Tu(Lachen, 1.84)], &[Tu(OhrenZu, 8.)], &[N]),
        ],
        ..K
    },
    // 15 Granny and the full moon.
    Klein {
        natur: &[Natur::Sterne],
        zeit: ABENDS,
        wer: Kind,
        mit: Haus,
        wo: Tuer,
        tun: [Zeigen, Staunen],
        antworten: &[
            a(&[Tu(Winken, 2.45), Tu(Stehen, 4.), Aus, Tu(Jubeln, 2.4)], &[Tu(Zeigen, 3.26), Tu(Stehen, 4.)], &[GUT]),
            a(&[Tu(Lachen, 1.84), Tu(Zeigen, 3.26), Aus], &[Tu(Staunen, 5.), Tu(Tanzen, 5.)], &[FROH]),
        ],
        ..K
    },
    // 16 The hat in the wind.
    Klein {
        mit: Nachbar,
        wo: Wald,
        tun: [Zeigen, Rufen],
        dinge: &[d(Zutat::Hut, Her::Hand, Baum, Ruht), dann(Zutat::Topf, Her::Hand, Platz::Hand, Ruht)],
        antworten: &[
            a(&[Renn(Zu(0)), Tu(Rufen, 1.6), Tu(Fang, 2.), D(0, Nimm), Tu(Stehen, 0.8), D(0, Akt::Kopf), Aus, Tu(Lachen, 1.84)], &[Tu(Lachen, 1.84), Tu(Winken, 2.45)], &[GUT]),
            a(&[Tu(Winken, 2.45), Hol(Tuer, 1), D(1, Akt::Kopf), Geh(Tuer), Tu(Staunen, 2.5), Aus, Tu(Zeigen, 3.26)], &[Tu(Verbeugen, 2.4), Tu(Lachen, 1.84)], &[SIE]),
        ],
        ..K
    },
    // 17 The biggest cabbage.
    Klein {
        jahr: [false, true, true, false],
        wo: Beet,
        tun: [Zeigen, Verbeugen],
        dinge: &[d(Zutat::Riesenkohl, Da, Vorn(1.05, 0.), Ruht)],
        antworten: &[
            a(&[Tu(Rufen, 1.6), Alle(Staunen, 2.5), Tu(Zeigen, 3.26), Tu(Verbeugen, 2.4), Aus], &[Geh(Ihm), Tu(Staunen, 2.5)], &[FROH]),
            a(&[Tu(Jaeten, 4.), D(0, Nimm), Bring(Lager, 0), Aus], &[], &[x(Kohl, 2)]),
        ],
        ..K
    },
    // 18 A race of snails.
    Klein {
        natur: &[Natur::Schnecke],
        jahr: WARM,
        mit: Nachbar,
        wo: Brunnen,
        tun: [Suchen, Rufen],
        dinge: &[d(Zutat::Rennbrett, Her::Hand, Vorn(0.8, 2.4), Ruht)],
        antworten: &[
            kostet(
                1,
                a(
                    &[Tu(Rufen, 1.6), D(0, Tut(Rennt)), Schau(Zu(0)), Tu(Staunen, 2.5), Tu(Rufen, 1.6), Tu(Staunen, 2.5), Tu(Rufen, 1.6), Aus, Tu(Jubeln, 2.4)],
                    &[Schau(Zu(0)), Tu(Staunen, 2.5), Tu(Rufen, 1.6), Tu(Rufen, 1.6), Tu(Staunen, 2.5)],
                    &[t(2), N],
                ),
            ),
            kostet(
                1,
                a(
                    &[Tu(Rufen, 1.6), D(0, Tut(Rennt)), Schau(Zu(0)), Tu(Staunen, 2.5), Tu(Rufen, 1.6), Tu(Staunen, 2.5), Tu(Rufen, 1.6), Aus],
                    &[Schau(Zu(0)), Tu(Staunen, 2.5), Tu(Rufen, 1.6), Tu(Rufen, 1.6), Tu(Staunen, 2.5), Tu(Jubeln, 2.4)],
                    &[t(2), N],
                ),
            ),
            a(&[Tu(Strecken, 3.7), Aus], &[Tu(Strecken, 3.7)], &[SAUER]),
        ],
        ..K
    },
    // 19 The hole in the bucket.
    Klein {
        mit: Haus,
        wo: Brunnen,
        tun: [Zeigen, Reden],
        dinge: &[d(Zutat::Eimer, Her::Hand, Platz::Hand, Ruht), dann(Zutat::Eimer, Her::Hand, Platz::Hand, Ruht)],
        antworten: &[
            kostet(1, a(&[Tu(Ablegen, 1.2), D(0, Leg), Hol(Burg, 1), Geh(Brunnen), Tu(Jubeln, 2.4), Aus], &[Tu(Lachen, 1.84)], &[BEIDE])),
            a(&[Tu(Reden, 3.), Aus, Tu(Staunen, 2.5)], &[Tu(Zeigen, 3.26)], &[N]),
        ],
        ..K
    },
    // 20 The song one cannot lose.
    Klein {
        mit: Kollege,
        wo: Arbeit,
        tun: [OhrenZu, Zeigen],
        dazu: Some(Singen),
        antworten: &[
            a(&[Tu(Singen, 9.), Aus, Tu(Lachen, 1.84)], &[Tu(Singen, 9.), Tu(Lachen, 1.84)], &[BEIDE]),
            a(&[Tu(Rufen, 1.6), Tu(OhrenZu, 5.), Aus, Tu(OhrenZu, 4.)], &[Tu(Verbeugen, 2.4), Tu(Singen, 9.)], &[IHN]),
        ],
        ..K
    },
    // 21 Three people, four apples.
    Klein {
        mit: Kollege,
        wo: Brunnen,
        tun: [Zeigen, Staunen],
        dinge: &[d(Zutat::Apfel, Her::Hand, Rand(0.55), Ruht), d(Zutat::Apfel, Her::Hand, Rand(0.72), Ruht), d(Zutat::Apfel, Her::Hand, Rand(0.89), Ruht)],
        antworten: &[
            a(&[Schau(Zu(2)), Tu(Heben, 1.2), D(2, Nimm), Bring(Burg, 2), Geh(Burg), Tu(Verbeugen, 2.4), Aus], &[Tu(Zeigen, 3.26), Tu(Staunen, 2.5)], &[FROH]),
            a(
                &[Schau(Zu(2)), Tu(Heben, 0.6), D(2, Nimm), Aus, Tu(Lachen, 1.84), Tu(Essen, 6.), D(2, Akt::Fort)],
                &[Tu(Stehen, 0.6), Tu(Aufschrecken, 1.2), Tu(Zeigen, 3.26)],
                &[IHN],
            ),
        ],
        ..K
    },
    // 22 The bees have moved.
    Klein {
        jahr: [true, true, false, false],
        mit: Nachbar,
        wo: Tuer,
        tun: [Zeigen, Stehen],
        dazu: Some(Stehen),
        dinge: &[d(Zutat::Bienen, Her::Wald, Obenauf2, Ruht)],
        antworten: &[
            a(
                &[Tu(Zeigen, 3.26), Tu(Rufen, 1.6), Tu(Stehen, 8.), Aus, Tu(Winken, 2.45)],
                &[Tu(Aufschrecken, 1.2), Renn(Brunnen), Tu(Schoepfen, 4.), D(0, Akt::Flieht), Tu(Schoepfen, 3.), Tu(Strecken, 3.7)],
                &[SIE],
            ),
            a(&[Tu(Stehen, 5.), D(0, Akt::Geht), Tu(Zeigen, 3.26), Aus], &[Tu(Stehen, 14.)], &[GUT]),
        ],
        ..K
    },
    // 23 The puddle.
    Klein {
        jahr: WARM,
        regen: true,
        wo: Tuer,
        tun: [Suchen, Staunen],
        dinge: &[d(Zutat::Pfuetze, Da, Vorn(1.3, 2.6), Ruht), dann(Zutat::Schemel, Da, Vorn(1.1, 0.35), Ruht), dann(Zutat::Schemel4, Da, Vorn(1.2, -0.45), Ruht)],
        antworten: &[
            a(&[Schau(Zu(0)), Tu(Graben, 5.), D(1, Waechst), Tu(Graben, 4.), D(2, Waechst), Tu(Staunen, 2.5), Aus, Tu(Verbeugen, 2.4)], &[Geh(Ihm), Tu(Graben, 7.)], &[GUT]),
            a(&[Schau(Zu(0)), Tu(Suchen, 4.5), Tu(Suchen, 4.5), Tu(Staunen, 2.5), Aus], &[], &[N]),
        ],
        ..K
    },
    // 24 The snowman looks like somebody.
    Klein {
        jahr: KALT,
        wer: Kind,
        mit: Nachbar,
        wo: Brunnen,
        tun: [Zeigen, Spielen],
        dinge: &[d(Zutat::Schneemann, Da, Vorn(1.1, 2.4), Ruht), dann(Zutat::Schneekopf, Her::Hand, Platz::Hand, Ruht)],
        antworten: &[
            a(&[Tu(Spielen, 5.), D(1, Nimm), Geh(Zu(0)), Tu(Heben, 1.2), D(1, Akt::Auf(0)), Aus, Tu(Jubeln, 2.4)], &[Tu(Zeigen, 3.26), Tu(Lachen, 1.84)], &[FROH]),
            a(&[Tu(Winken, 2.45), Aus, Tu(Lachen, 1.84)], &[Tu(Staunen, 2.5), Tu(Zeigen, 3.26)], &[GUT]),
        ],
        ..K
    },
    // 25 Through the chimney.
    Klein {
        jahr: KALT,
        mit: Nachbar,
        wo: Tuer,
        tun: [Zeigen, Rufen],
        dinge: &[
            dann(Zutat::Schneeball, Her::Hand, Platz::Hand, Ruht),
            dann(Zutat::Schneeball, Her::Hand, Platz::Hand, Ruht),
            dann(Zutat::Schneeball, Her::Hand, Platz::Hand, Ruht),
            dann(Zutat::Schneeball, Her::Hand, Platz::Hand, Ruht),
        ],
        antworten: &[
            a(
                &[
                    Tu(Heben, 1.2),
                    D(0, Nimm),
                    Schau(Ihm),
                    Tu(Abschlagen, 0.5),
                    D(0, Wirf(Ziel::Ihm)),
                    Tu(Lachen, 1.84),
                    Tu(Heben, 1.2),
                    D(1, Nimm),
                    Tu(Abschlagen, 0.5),
                    D(1, Wirf(Ziel::Ihm)),
                    Tu(Stehen, 1.),
                    Aus,
                ],
                &[
                    Tu(Stehen, 2.2),
                    Tu(Aufschrecken, 1.2),
                    Tu(Heben, 1.2),
                    D(2, Nimm),
                    Schau(Ihm),
                    Tu(Abschlagen, 0.5),
                    D(2, Wirf(Ziel::Ihm)),
                    Tu(Heben, 1.2),
                    D(3, Nimm),
                    Tu(Abschlagen, 0.5),
                    D(3, Wirf(Ziel::Ihm)),
                    Tu(Lachen, 1.84),
                ],
                &[BEIDE],
            ),
            a(&[Tu(Verbeugen, 2.4), Tu(Reden, 5.), Aus], &[Tu(Verbeugen, 2.4)], &[N]),
        ],
        ..K
    },
    // 26 The pot is spent.
    Klein {
        wer: Wieder,
        wo: Burg,
        tun: [Verbeugen, Zeigen],
        dinge: &[d(Zutat::Topfhut, Her::Hand, Platz::Hand, Ruht)],
        nach: Some(Nach(1, &[2])),
        antworten: &[
            kostet(2, a(&[Geh(Burg), Tu(Heben, 1.2), D(0, Wird(Zutat::Federtopf)), Tu(Tanzen, 5.), Aus, Tu(Verbeugen, 2.4)], &[], &[GUT])),
            a(&[Tu(Tanzen, 5.), Aus, Alle(Lachen, 1.84)], &[], &[FROH]),
        ],
        ..K
    },
    // 27 The lid belongs to somebody.
    Klein {
        wer: Wieder,
        wo: Burg,
        tun: [Reden, Zeigen],
        dinge: &[d(Zutat::Deckel, Her::Hand, Platz::Hand, Ruht)],
        nach: Some(Nach(1, &[0])),
        antworten: &[a(&[Tu(Stehen, 3.), Tu(Verbeugen, 2.4), Aus], &[], &[GUT]), a(&[Tu(Weinen, 5.), Aus, Tu(Reden, 5.)], &[], &[SAUER])],
        ..K
    },
    // 28 Half of the pot.
    Klein {
        natur: &[Natur::WeicherBoden],
        wer: Wieder,
        mit: Haus,
        wo: Tuer,
        tun: [Zeigen, Reden],
        dinge: &[dann(Zutat::Loch, Da, Vorn(0.85, 0.), Ruht)],
        nach: Some(Nach(1, &[1])),
        antworten: &[
            a(&[Tu(Graben, 3.), D(0, Waechst), Tu(Graben, 8.), Tu(Staunen, 2.5), Aus], &[Tu(Zeigen, 3.26), Tu(Lachen, 1.84)], &[BEIDE]),
            a(&[Tu(Verbeugen, 2.4), Aus], &[Tu(Jubeln, 2.4), Geh(Tuer)], &[SIE]),
        ],
        ..K
    },
    // 29 The captain has measured us.
    Klein {
        wer: Wieder,
        wo: Burg,
        tun: [Verbeugen, Zeigen],
        dinge: &[dann(Zutat::Brief, Her::Hand, Platz::Hand, Ruht)],
        nach: Some(Nach(12, &[0])),
        antworten: &[
            a(&[Geh(Brunnen), Tu(Verbeugen, 2.4), Aus, Tu(Stehen, 14.)], &[], &[GUT]),
            a(&[Tu(Stehen, 1.), D(0, Nimm), Geh(Wo::Wald), Tu(Ablegen, 1.2), D(0, Leg), Tu(Winken, 2.45), Aus], &[], &[GUT]),
        ],
        ..K
    },
    // 30 Lost on purpose.
    Klein {
        natur: &[Natur::Beeren],
        wer: Anderer,
        mit: Haus,
        wo: Tuer,
        tun: [Winken, Zeigen],
        jahr: WARM,
        nach: Some(Nach(0, &[0, 2])),
        antworten: &[
            a(&[Renn(Wald), Tu(Suchen, 4.5), Tu(Essen, 6.), Aus, Renn(Tuer)], &[Tu(Winken, 2.45)], &[GUT]),
            a(&[Tu(Weinen, 5.), Renn(Beet), Aus, Renn(Tuer)], &[Tu(Zeigen, 3.26)], &[SAUER]),
        ],
        ..K
    },
    // 31 Talks in her sleep, or he does.
    Klein {
        natur: &[Natur::Weidegras],
        wer: Wieder,
        mit: Haus,
        wo: Tuer,
        tun: [Reden, Zeigen],
        dinge: &[d(Zutat::Schaf, Her::Wald, Vorn(2.2, 2.6), Frisst)],
        nach: Some(Nach(4, &[0, 1])),
        antworten: &[
            a(&[Geh(Zu(0)), D(0, Tut(Ruht)), Tu(Verbeugen, 2.4), Tu(Reden, 5.), Tu(Staunen, 2.5), Aus], &[Tu(Staunen, 2.5)], &[GUT]),
            a(&[Tu(Lachen, 1.84), Umarme, Aus], &[Tu(Lachen, 1.84), Tu(Stehen, 5.)], &[BEIDE]),
        ],
        ..K
    },
    // 32 The ribbon of the winner.
    Klein {
        wer: Wieder,
        mit: Kollege,
        wo: Brunnen,
        tun: [Zeigen, Reden],
        dinge: &[d(Zutat::Band, Her::Hand, Obenauf2, Ruht), dann(Zutat::Band, Her::Hand, Platz::Hand, Ruht)],
        nach: Some(Nach(2, &[0, 1])),
        antworten: &[
            a(&[Geh(Ihm), Tu(Fang, 2.), D(0, Nimm), Tu(Jubeln, 2.4), Aus], &[Tu(Stehen, 3.), Tu(Aufschrecken, 1.2), Tu(Lachen, 1.84)], &[IHN]),
            kostet(1, a(&[Hol(Burg, 1), Geh(Burg), Tu(Tanzen, 5.), Aus], &[Tu(Verbeugen, 2.4)], &[BEIDE])),
        ],
        ..K
    },
    // 33 Since the bucket.
    Klein {
        wer: Wieder,
        wo: Arbeit,
        tun: [Strecken, Zeigen],
        dinge: &[d(Zutat::Hut, Her::Hand, Obenauf, Ruht), d(Zutat::Eimer, Her::Hand, Vorn(1.1, 0.5), Ruht)],
        nach: Some(Nach(5, &[2])),
        antworten: &[a(&[Schau(Zu(1)), Tu(Zeigen, 3.26), Tu(Rufen, 1.6), Aus, Tu(Strecken, 3.7)], &[], &[N]), a(&[Tu(Staunen, 2.5), Tu(Lachen, 1.84), Aus], &[], &[GUT])],
        ..K
    },
    // 34 The tree that groaned.
    Klein {
        wer: In(Holzfaeller),
        wo: Wald,
        tun: [Staunen, Verbeugen],
        antworten: &[a(&[Tu(Verbeugen, 2.4), Tu(Strecken, 3.7), Aus], &[], &[N]), a(&[Tu(Reden, 5.), Tu(Reden, 5.), Tu(Verbeugen, 2.4), Aus, Tu(Winken, 2.45)], &[], &[GUT])],
        ..K
    },
    // 35 The big one winked.
    Klein {
        natur: &[Natur::OffenesWasser],
        wer: In(Fischer),
        wo: Ufer,
        tun: [Zeigen, Staunen],
        dinge: &[d(Zutat::Fisch, Da, Wasser, Springt)],
        antworten: &[
            a(&[Tu(Suchen, 4.5), D(0, Tut(Ruht)), Tu(Fang, 2.), Nur(0, 0, Nimm), Aus, Tu(Jubeln, 2.4)], &[], &[x(Fisch, 3), SAUER]),
            a(&[Tu(Winken, 2.45), Tu(Verbeugen, 2.4), Aus, Tu(Winken, 2.45)], &[], &[GUT]),
        ],
        ..K
    },
    // 36 Too short by now.
    Klein {
        wer: In(Saege),
        wo: Arbeit,
        tun: [Zeigen, Staunen],
        dinge: &[d(Zutat::Brett, Her::Hand, Platz::Hand, Ruht)],
        antworten: &[
            a(&[Tu(Ablegen, 1.2), D(0, Leg), Tu(Haemmern, 5.), D(0, Wird(Zutat::Brettchen)), Tu(Heben, 1.2), D(0, Nimm), Aus, Tu(Staunen, 2.5)], &[], &[GUT]),
            a(&[Tu(Ablegen, 1.2), D(0, Leg), Tu(Haemmern, 5.), D(0, Wird(Zutat::Riesenloeffel)), Tu(Heben, 1.2), D(0, Nimm), Geh(Burg), Tu(Verbeugen, 2.4), Aus], &[], &[FROH]),
        ],
        ..K
    },
    // 37 The scarecrow is popular.
    Klein {
        jahr: WARM,
        wer: In(Acker),
        mit: Nachbar,
        wo: Arbeit,
        tun: [Zeigen, Rufen],
        dinge: &[d(Zutat::Kraehe, Her::Wald, Scheuche(0.3), Ruht), d(Zutat::Kraehe, Her::Wald, Scheuche(2.2), Ruht), d(Zutat::Kraehe, Her::Wald, Scheuche(4.4), Ruht)],
        antworten: &[
            a(&[Geh(Zu(0)), Tu(Winken, 2.45), Tu(Stehen, 9.), Aus, Tu(Lachen, 1.84)], &[Tu(Lachen, 1.84)], &[GUT]),
            a(
                &[Geh(Zu(0)), Tu(Heben, 1.2), Tu(Reden, 3.), D(0, Akt::Flieht), D(1, Akt::Flieht), D(2, Akt::Flieht), Tu(Verbeugen, 2.4), Aus],
                &[Tu(Staunen, 2.5), Tu(Stehen, 8.), Tu(Aufschrecken, 1.2)],
                &[IHN],
            ),
        ],
        ..K
    },
    // 38 The stone with a face.
    Klein {
        wer: In(Steinbruch),
        wo: Arbeit,
        tun: [Staunen, Zeigen],
        dinge: &[d(Zutat::Steinkopf, Da, Vorn(0.95, 0.), Ruht)],
        antworten: &[
            a(&[Tu(Heben, 1.2), D(0, Akt::Dreh), Tu(Aufschrecken, 1.2), Aus], &[], &[N]),
            a(&[Tu(Heben, 1.2), D(0, Nimm), Geh(Tuer), Tu(Ablegen, 1.2), D(0, Leg), Aus, Tu(Lachen, 1.84)], &[], &[FROH]),
        ],
        ..K
    },
    // 39 The barber is seven.
    Klein {
        wer: Kind,
        mit: Haus,
        wo: Burg,
        tun: [Lachen, Zeigen],
        dinge: &[d(Zutat::Topf, Her::Hand, Obenauf2, Ruht)],
        antworten: &[
            a(
                &[Geh(Ihm), Tu(Rufen, 1.6), Tu(Heben, 1.2), D(0, Nimm), Tu(Stehen, 0.5), Alle(Lachen, 1.84), Tu(Jubeln, 2.4), Aus],
                &[Tu(Stehen, 6.), Tu(Aufschrecken, 1.2), Tu(Staunen, 2.5)],
                &[GUT],
            ),
            a(&[Tu(Zeigen, 3.26), Tu(Lachen, 1.84), Aus], &[Tu(Verbeugen, 2.4), Tu(Tanzen, 5.)], &[SIE]),
        ],
        ..K
    },
    // 40 Ouch, said the wind.
    Klein {
        zeit: NACHTS,
        wo: Burg,
        natur: &[Natur::Burgmauern],
        tun: [Frieren, Zeigen],
        antworten: &[
            a(&[Tu(Frieren, 6.), Tu(Lachen, 1.84)], &[Geh(Burg), Tu(Klopfen, 2.5), Tu(Staunen, 2.5), Aus], &[GUT]),
            a(&[Schau(Burg), Tu(Rufen, 1.6), Tu(Staunen, 2.5), Aus, Renn(Tuer)], &[], &[N]),
        ],
        ..K
    },
    // 41 The moon is in the well.
    Klein {
        zeit: NACHTS,
        wo: Brunnen,
        tun: [Suchen, Staunen],
        dinge: &[d(Zutat::Mond, Da, Platz::Brunnen, Ruht)],
        antworten: &[
            a(&[Schau(Brunnen), Tu(Schoepfen, 9.), D(0, Akt::Fort), Tu(Jubeln, 2.4), Aus, Geh(Tuer)], &[], &[GUT]),
            a(&[Tu(Winken, 2.45), Tu(Strecken, 3.7), Aus, Geh(Tuer)], &[], &[N]),
        ],
        ..K
    },
    // 42 The wrong window.
    Klein {
        zeit: (20.5, 24.),
        wer: Mann,
        wo: Lager,
        tun: [Singen, Verbeugen],
        antworten: &[a(&[Tu(Singen, 9.), Tu(Verbeugen, 2.4), Aus], &[], &[N]), a(&[Geh(Drueben), Tu(Singen, 7.), Aus, Tu(Aufschrecken, 1.2)], &[], &[FROH])],
        ..K
    },
    // 43 Somebody under the bed.
    Klein {
        zeit: (20.5, 24.),
        wer: Kind,
        mit: Haus,
        wo: Tuer,
        tun: [Zeigen, Weinen],
        dinge: &[dann(Zutat::Hund, Stall, Vorn(1.3, 2.4), Sitzt), dann(Zutat::Knochen, Her::Hand, Am(0), Ruht)],
        antworten: &[
            a(&[Tu(Frieren, 5.), Tu(Stehen, 3.), Tu(Lachen, 1.84)], &[Tu(Suchen, 4.5), D(0, Kommt), Tu(Staunen, 2.5), Tu(Lachen, 1.84), Aus], &[BEIDE]),
            a(&[Tu(Rufen, 1.6), D(0, Kommt), D(1, Kommt), Tu(Stehen, 4.), Tu(Verbeugen, 2.4), Aus], &[Tu(Staunen, 5.), Tu(Lachen, 1.84)], &[GUT]),
        ],
        ..K
    },
    // 44 One star is missing.
    Klein {
        natur: &[Natur::Sterne],
        zeit: NACHTS,
        wo: Beet,
        tun: [Zeigen, Staunen],
        antworten: &[
            a(&[Tu(Zeigen, 3.26), Tu(Staunen, 2.5), Tu(Zeigen, 3.26), Aus, Tu(Jubeln, 2.4)], &[], &[GUT]),
            a(&[Geh(Burg), Tu(Klopfen, 2.5), Tu(Rufen, 1.6), Aus], &[], &[FROH]),
        ],
        ..K
    },
    // 45 Woken by the stomach.
    Klein {
        zeit: NACHTS,
        wo: Tuer,
        tun: [Reden, Suchen],
        dinge: &[dann(Zutat::Fisch, Her::Hand, Platz::Hand, Ruht)],
        antworten: &[
            gibt(Fisch, 1, a(&[Hol(Lager, 0), Geh(Lager), Tu(Essen, 9.), D(0, Akt::Fort), Aus], &[], &[GUT])),
            a(&[Tu(Strecken, 3.7), Aus, Tu(Frieren, 3.)], &[], &[SAUER]),
        ],
        ..K
    },
    // 46 Washing after dark.
    Klein {
        zeit: ABENDS,
        jahr: WARM,
        wer: Frau,
        wo: Beet,
        tun: [Jaeten, Zeigen],
        dinge: &[d(Zutat::Zuber, Heim, Vorn(0.72, 0.), Ruht), dann(Zutat::Hemd, Her::Hand, Platz::Hand, Ruht)],
        antworten: &[
            a(&[Schau(Zu(0)), Tu(Jaeten, 5.), D(1, Nimm), Tu(Staunen, 2.5), Aus, Tu(Lachen, 1.84)], &[], &[FROH]),
            a(&[Schau(Zu(0)), Tu(Heben, 1.2), D(0, Nimm), Bring(Tuer, 0), Aus], &[], &[N]),
        ],
        ..K
    },
    // 47 The fox pretends.
    Klein {
        zeit: NACHTS,
        wo: Beet,
        tun: [Zeigen, Staunen],
        dinge: &[d(Zutat::Fuchs, Her::Wald, Vorn(3.4, 0.), Liest), d(Zutat::Buchseite, Her::Wald, Am(0), Ruht)],
        antworten: &[
            a(&[Tu(Rufen, 1.6), D(0, Akt::Flieht), Renn(Zu(0)), Tu(Rufen, 1.6), Tu(Winken, 2.45), Aus], &[], &[GUT]),
            a(&[Schau(Zu(0)), Tu(Verbeugen, 2.4), Tu(Stehen, 6.), Tu(Staunen, 2.5), Aus], &[], &[N]),
        ],
        ..K
    },
    // 48 The whole house snores.
    Klein {
        zeit: NACHTS,
        mit: Haus,
        wo: Tuer,
        tun: [Zeigen, Frieren],
        antworten: &[
            a(&[Geh(Tuer), Tu(Heben, 1.2), Aus], &[Tu(Aufschrecken, 1.2), Tu(Reden, 5.)], &[GUT]),
            a(&[Tu(Musizieren, 8.), Aus, Tu(Verbeugen, 2.4)], &[Tu(Nickerchen, 14.)], &[FROH]),
        ],
        ..K
    },
    // 49 A letter with a hen.
    Klein {
        zeit: (19.5, 24.),
        mit: Nachbar,
        wo: Tuer,
        tun: [Zeigen, Staunen],
        dinge: &[d(Zutat::Brief, Her::Hand, Platz::Hand, Ruht)],
        antworten: &[
            a(&[Geh(Ihm), Tu(Verbeugen, 2.4), Tu(Stehen, 0.8), D(0, Gib), Aus], &[Tu(Stehen, 4.), Tu(Staunen, 2.5), Tu(Jubeln, 2.4)], &[BEIDE]),
            a(&[Tu(Staunen, 2.5), Tu(Reden, 5.), Tu(Zeigen, 3.26), Aus], &[Tu(Staunen, 2.5)], &[GUT]),
        ],
        ..K
    },
    // 50 Dreamt of fire.
    Klein {
        zeit: NACHTS,
        wo: Drueben,
        tun: [Suchen, Klopfen],
        antworten: &[a(&[Geh(Lager), Tu(Suchen, 3.), Geh(Tuer), Tu(Suchen, 3.), Aus, Tu(Strecken, 3.7)], &[], &[FROH]), a(&[Tu(Strecken, 3.7), Aus, Geh(Tuer)], &[], &[N])],
        ..K
    },
    // 51 Bent for a spoon.
    Klein {
        zeit: ABENDS,
        wo: Tuer,
        tun: [Suchen, Frieren],
        dinge: &[d(Zutat::Loeffel, Her::Hand, Vorn(0.5, 2.6), Ruht), dann(Zutat::Katze, Stall, Vorn(1., 2.), Sitzt)],
        antworten: &[
            a(&[Tu(Suchen, 6.), Tu(Strecken, 3.7), Tu(Jubeln, 2.4)], &[Geh(Ihm), Tu(Heben, 1.2), Tu(Suchen, 6.), Aus], &[GUT]),
            a(&[Tu(Suchen, 3.), D(1, Kommt), Tu(Suchen, 5.), Tu(Essen, 7.), Aus], &[], &[SAUER]),
        ],
        ..K
    },
    // 52 A light in a jar.
    Klein {
        zeit: (20.5, 24.),
        jahr: [false, true, false, false],
        wer: Kind,
        wo: Beet,
        tun: [Zeigen, Staunen],
        dinge: &[d(Zutat::Glas, Her::Hand, Platz::Hand, Ruht), d(Zutat::Gluehwurm, Her::Hand, Am(0), Ruht)],
        antworten: &[a(&[Tu(Winken, 2.45), D(1, Akt::Geht), Tu(Jubeln, 2.4), Aus], &[], &[FROH]), a(&[Geh(Burg), Tu(Verbeugen, 2.4), Aus], &[], &[GUT])],
        ..K
    },
    // 53 The lake has manners.
    Klein {
        zeit: (20.5, 24.),
        wer: In(Fischer),
        wo: Ufer,
        tun: [Staunen, Zeigen],
        dinge: &[d(Zutat::Blasen, Da, Wasser, Ruht)],
        antworten: &[a(&[Tu(Rufen, 1.6), Tu(Staunen, 2.5), D(0, Akt::Fort), Aus, Tu(Lachen, 1.84)], &[], &[GUT]), a(&[Tu(Verbeugen, 2.4), Tu(Winken, 2.45), Aus], &[], &[N])],
        ..K
    },
    // 54 The dream about the steward.
    Klein {
        zeit: MORGENS,
        wo: Burg,
        tun: [Lachen, Zeigen],
        dinge: &[dann(Zutat::Apfel, Her::Hand, Platz::Hand, Ruht)],
        antworten: &[
            a(&[Tu(Reden, 5.), Tu(Lachen, 1.84), Alle(Lachen, 1.84), Tu(Stehen, 1.), D(0, Nimm), Tu(Ablegen, 1.2), D(0, Leg), Aus, Tu(Verbeugen, 2.4)], &[], &[FROH]),
            a(&[Tu(Verbeugen, 2.4), Aus, Tu(Lachen, 1.84)], &[], &[SAUER]),
        ],
        ..K
    },
    // 55 The left sock.
    Klein {
        zeit: MORGENS,
        mit: Haus,
        wo: Tuer,
        tun: [Suchen, Zeigen],
        dinge: &[dann(Zutat::Socke, Her::Hand, Platz::Hand, Ruht)],
        antworten: &[
            a(&[Tu(Tanzen, 5.), Aus], &[Tu(Zeigen, 3.26), Tu(Lachen, 1.84)], &[SIE]),
            a(&[Tu(Zeigen, 3.26), Tu(Stehen, 5.), Tu(Jubeln, 2.4)], &[Tu(Suchen, 3.), D(0, Nimm), Geh(Ihm), Tu(Stehen, 0.8), D(0, Gib), Aus, Tu(Frieren, 5.)], &[IHN]),
        ],
        ..K
    },
    // 56 Good morning, hen.
    Klein {
        zeit: MORGENS,
        wer: Frau,
        wo: Beet,
        tun: [Suchen, Reden],
        dinge: &[d(Zutat::Huhn, Stall, Vorn(1.3, 0.), Schmollt), d(Zutat::Huhn, Stall, Vorn(1.7, 0.7), Ruht), d(Zutat::Huhn, Stall, Vorn(1.7, -0.7), Ruht)],
        antworten: &[
            a(&[Schau(Zu(0)), Tu(Verbeugen, 2.4), D(0, Tut(Frisst)), Tu(Suchen, 3.), Tu(Jubeln, 2.4), Aus], &[], &[GUT]),
            a(&[Schau(Zu(0)), Tu(Zeigen, 3.26), D(1, Tut(Schmollt)), D(2, Tut(Schmollt)), Tu(Rufen, 1.6), Aus], &[], &[N]),
        ],
        ..K
    },
    // 57 Two wake the same rooster.
    Klein {
        zeit: MORGENS,
        mit: Nachbar,
        wo: Brunnen,
        tun: [Strecken, Reden],
        dinge: &[d(Zutat::Hahn, Stall2, Vorn(1.8, 2.3), Schmollt)],
        antworten: &[
            a(&[Renn(Tuer), Tu(Jubeln, 2.4), Aus], &[Renn(Tuer), Tu(Zeigen, 3.26)], &[FROH]),
            a(&[Tu(Anstossen, 2.65), Tu(Trinken, 7.), Aus], &[Tu(Anstossen, 2.65), Tu(Trinken, 7.)], &[BEIDE]),
        ],
        ..K
    },
    // 58 The ghost is hungry.
    Klein {
        zeit: NACHTS,
        wo: Lager,
        tun: [Zeigen, Frieren],
        antworten: &[
            a(&[Tu(Verbeugen, 2.4), Tu(Rufen, 1.6), Tu(Staunen, 2.5), Aus], &[], &[GUT]),
            Antwort { a: &[Tu(Lachen, 1.84), Tu(Stehen, 14.)], b: EIMER, ..a(&[], &[], &[FROH]) },
        ],
        ..K
    },
    // 59 The stool counts as furniture.
    Klein {
        mit: Nachbar,
        wo: Tuer,
        tun: [Zeigen, Staunen],
        dinge: &[d(Zutat::Schemel, Heim, Vorn(1., 2.5), Ruht), dann(Zutat::Schemel4, Da, Vorn(0.75, 0.), Ruht)],
        antworten: &[
            a(&[Tu(Haemmern, 5.), D(1, Waechst), Tu(Haemmern, 4.), Aus, Tu(Verbeugen, 2.4)], &[Tu(Zeigen, 3.26), Tu(Lachen, 1.84)], &[GUT]),
            a(&[Schau(Zu(0)), Tu(Heben, 1.2), D(0, Nimm), Geh(Ihm), Tu(Stehen, 0.8), D(0, Gib), Aus], &[Tu(Staunen, 5.), Tu(Verbeugen, 2.4)], &[SIE]),
        ],
        ..K
    },
    // 60 Who greets first.
    Klein {
        mit: Nachbar,
        wo: Brunnen,
        tun: [Winken, Stehen],
        antworten: &[
            a(&[Tu(Stehen, 3.), Tu(Verbeugen, 2.4), Aus], &[Tu(Verbeugen, 2.4), Tu(Lachen, 1.84)], &[BEIDE]),
            a(&[Tu(Winken, 2.45), Tu(Rufen, 1.6), Aus], &[Tu(Winken, 2.45), Tu(Rufen, 1.6)], &[N]),
        ],
        ..K
    },
    // 61 The cat has two homes.
    Klein {
        mit: Nachbar,
        wo: Drueben,
        tun: [Zeigen, Reden],
        dinge: &[d(Zutat::Katze, Stall, Vorn(1.3, 2.6), Sitzt), d(Zutat::Napf, Her::Hand, Vorn(1.1, 1.8), Ruht), d(Zutat::Napf, Her::Hand, Vorn(1.1, -1.8), Ruht)],
        antworten: &[
            a(&[Tu(Rufen, 1.6), Tu(Winken, 2.45), D(0, Ab(Ziel::Burg)), Tu(Staunen, 5.), Aus], &[Tu(Rufen, 1.6), Tu(Winken, 2.45), Tu(Staunen, 5.)], &[FROH]),
            a(&[Tu(Reden, 5.), D(0, Zum(Ziel::Ding(1))), Tu(Verbeugen, 2.4), D(0, Tut(Frisst)), Aus], &[Tu(Reden, 5.), Tu(Verbeugen, 2.4)], &[BEIDE]),
        ],
        ..K
    },
    // 62 The town has grown round the house.
    Klein {
        stadt: true,
        mit: Nachbar,
        wo: Brunnen,
        tun: [Suchen, Staunen],
        dinge: &[dann(Zutat::Brett, Her::Hand, Platz::Hand, Ruht)],
        antworten: &[
            a(&[Geh(Tuer), Tu(Staunen, 2.5), Aus, Tu(Jubeln, 2.4)], &[Tu(Zeigen, 3.26), Tu(Winken, 2.45), Tu(Lachen, 1.84)], &[GUT]),
            a(&[Hol(Burg, 0), Geh(Tuer), Tu(Ablegen, 1.2), D(0, Leg), Tu(Haemmern, 5.), Aus, Tu(Zeigen, 3.26)], &[Tu(Zeigen, 3.26), Tu(Lachen, 1.84)], &[FROH]),
        ],
        ..K
    },
    // 63 Who goes first.
    Klein {
        stadt: true,
        mit: Nachbar,
        wo: Lager,
        tun: [Zeigen, Stehen],
        dazu: Some(Zeigen),
        antworten: &[
            a(&[Tu(Winken, 2.45), Geh(Brunnen), Tu(Stehen, 2.), Aus, Tu(Staunen, 2.5)], &[Tu(Winken, 2.45), Tu(Stehen, 2.), Tu(Staunen, 2.5)], &[N]),
            a(
                &[Tu(Verbeugen, 2.4), Tu(Stehen, 1.), Tu(Verbeugen, 2.4), Tu(Staunen, 2.5)],
                &[Tu(Verbeugen, 2.4), Tu(Verbeugen, 2.4), Tu(Suchen, 6.), Aus, Tu(Strecken, 3.7)],
                &[SIE],
            ),
        ],
        ..K
    },
    // 64 A lane of one's own.
    Klein {
        stadt: true,
        wo: Tuer,
        tun: [Zeigen, Reden],
        dinge: &[d(Zutat::Brett, Her::Hand, Platz::Hand, Ruht)],
        antworten: &[
            a(&[Tu(Ablegen, 1.2), D(0, Leg), Tu(Haemmern, 6.), Aus, Tu(Jubeln, 2.4)], &[], &[GUT]),
            a(&[Tu(Ablegen, 1.2), D(0, Leg), Tu(Haemmern, 6.), Tu(Verbeugen, 2.4), Aus, Tu(Lachen, 1.84)], &[], &[FROH]),
        ],
        ..K
    },
    // 65 The guide.
    Klein {
        stadt: true,
        mit: Nachbar,
        wo: Burg,
        tun: [Zeigen, Reden],
        dazu: Some(Staunen),
        antworten: &[
            kostet(
                1,
                a(
                    &[Tu(Zeigen, 3.26), Schau(Brunnen), Tu(Zeigen, 3.26), Schau(Burg), Tu(Zeigen, 3.26), Tu(Verbeugen, 2.4), Aus],
                    &[Tu(Staunen, 5.), Schau(Brunnen), Tu(Staunen, 5.), Tu(Lachen, 1.84)],
                    &[BEIDE],
                ),
            ),
            a(&[Tu(Rufen, 1.6), Alle(Staunen, 2.5), Tu(Zeigen, 3.26), Alle(Lachen, 1.84), Tu(Verbeugen, 2.4), Aus], &[Tu(Staunen, 2.5), Tu(Lachen, 1.84)], &[FROH]),
        ],
        ..K
    },
    // 66 All is asleep.
    Klein {
        stadt: true,
        zeit: (20.5, 24.),
        mit: Nachbar,
        wo: Drueben,
        tun: [Rufen, Winken],
        antworten: &[
            a(&[Tu(Verbeugen, 2.4), Tu(Reden, 6.), Aus], &[Tu(Staunen, 5.), Tu(Suchen, 3.)], &[SIE]),
            a(&[Tu(Rufen, 1.6), Alle(Staunen, 2.5), Tu(Rufen, 1.6), Aus, Tu(Verbeugen, 2.4)], &[Tu(Staunen, 2.5), Tu(Jubeln, 2.4)], &[FROH]),
        ],
        ..K
    },
    // 67 Crows for pigeons.
    Klein {
        stadt: true,
        wo: Brunnen,
        tun: [Zeigen, Rufen],
        dinge: &[d(Zutat::Kraehe, Her::Wald, Vorn(1.4, 0.4), Frisst), d(Zutat::Kraehe, Her::Wald, Vorn(1.9, -0.4), Frisst), d(Zutat::Kraehe, Her::Wald, Vorn(2.3, 0.2), Ruht)],
        antworten: &[
            a(&[Tu(Rufen, 1.6), D(0, Tut(Ruft)), Tu(Winken, 2.45), D(1, Tut(Ruft)), D(2, Tut(Ruft)), Tu(Staunen, 2.5), Aus, Tu(Jubeln, 2.4)], &[], &[GUT]),
            a(&[Tu(Rufen, 1.6), D(0, Akt::Geht), D(1, Akt::Geht), D(2, Akt::Geht), Tu(Staunen, 2.5), Tu(Winken, 2.45), Aus], &[], &[N]),
        ],
        ..K
    },
    // 68 A queue.
    Klein {
        stadt: true,
        mit: Nachbar,
        wo: Burg,
        tun: [Stehen, Reden],
        dazu: Some(Stehen),
        dinge: &[dann(Zutat::Laib, Her::Hand, Platz::Hand, Ruht)],
        antworten: &[
            gibt(Brot, 1, a(&[Hol(Burg, 0), Geh(Burg), Tu(Verbeugen, 2.4), Aus, Tu(Essen, 6.), D(0, Akt::Fort)], &[Tu(Staunen, 2.5), Tu(Stehen, 8.), Tu(Staunen, 2.5)], &[GUT])),
            a(&[Tu(Staunen, 2.5), Tu(Verbeugen, 2.4), Aus, Tu(Winken, 2.45)], &[Tu(Staunen, 2.5), Tu(Weinen, 5.)], &[N]),
        ],
        ..K
    },
    // 69 The monument.
    Klein {
        stadt: true,
        wo: Brunnen,
        tun: [Zeigen, Stehen],
        dinge: &[dann(Zutat::Kraehe, Her::Wald, Obenauf, Ruht), dann(Zutat::Brett, Her::Hand, Platz::Hand, Ruht)],
        antworten: &[
            a(&[Tu(Zeigen, 3.26), D(0, Kommt), Tu(Stehen, 14.), Aus, Tu(Stehen, 5.), D(0, Akt::Geht), Tu(Strecken, 3.7)], &[], &[FROH]),
            a(&[Hol(Burg, 1), Geh(Brunnen), Tu(Ablegen, 1.2), D(1, Leg), Tu(Haemmern, 4.), Tu(Verbeugen, 2.4), Aus], &[], &[GUT]),
        ],
        ..K
    },
    // 70 Number one.
    Klein {
        stadt: true,
        mit: Nachbar,
        wo: Drueben,
        tun: [Zeigen, Reden],
        dinge: &[d(Zutat::Brett, Her::Hand, Platz::Hand, Ruht)],
        antworten: &[
            a(&[Tu(Zeigen, 3.26), Tu(Ablegen, 1.2), D(0, Leg), Tu(Haemmern, 5.), Aus, Tu(Lachen, 1.84)], &[Tu(Suchen, 4.5), Tu(Zeigen, 3.26), Tu(Staunen, 5.)], &[SIE]),
            a(&[Tu(Ablegen, 1.2), D(0, Leg), Tu(Haemmern, 5.), Tu(Verbeugen, 2.4), Aus], &[Tu(Verbeugen, 2.4), Tu(Lachen, 1.84)], &[BEIDE]),
        ],
        ..K
    },
    // 71 People in towns do not greet.
    Klein {
        stadt: true,
        mit: Nachbar,
        wo: Tuer,
        tun: [Reden, Stehen],
        dazu: Some(Winken),
        dinge: &[d(Zutat::Hut, Her::Hand, Obenauf, Ruht)],
        antworten: &[
            a(&[Tu(Heben, 1.2), D(0, Nimm), Tu(Strecken, 3.7), D(0, Akt::Kopf), Tu(Verbeugen, 2.4), Aus], &[Tu(Staunen, 2.5), Tu(Winken, 2.45), Tu(Lachen, 1.84)], &[BEIDE]),
            a(&[Tu(Heben, 1.2), D(0, Nimm), Geh(Ihm), Tu(Stehen, 0.8), D(0, Gib), Aus, Tu(Winken, 2.45)], &[Tu(Staunen, 5.), D(0, Akt::Kopf), Tu(Stehen, 3.)], &[SIE]),
        ],
        ..K
    },
    // 72 The crow misses its monument.
    Klein {
        stadt: true,
        wer: Wieder,
        wo: Brunnen,
        tun: [Zeigen, Staunen],
        dinge: &[d(Zutat::Kraehe, Her::Wald, Vorn(1.3, 0.4), Ruft)],
        nach: Some(Nach(AB + 69, &[0])),
        antworten: &[
            a(&[Tu(Verbeugen, 2.4), D(0, Tut(Frisst)), Tu(Stehen, 10.), Aus, Tu(Lachen, 1.84)], &[], &[FROH]),
            a(&[Tu(Reden, 5.), D(0, Akt::Geht), Tu(Staunen, 2.5), Aus, Tu(Winken, 2.45)], &[], &[GUT]),
        ],
        ..K
    },
    // 73 How many logs tonight.
    Klein {
        jahr: KALT,
        mit: Nachbar,
        wo: Lager,
        tun: [Frieren, Zeigen],
        frage: Some(Frage::Holz),
        antworten: &[
            a(&[Tu(Jubeln, 2.4), Tu(Heben, 1.2), Alle(Jubeln, 2.4), Tu(Tanzen, 5.), Aus], &[Tu(Lachen, 1.84), Tu(Heben, 1.2), Tu(Tanzen, 5.)], &[Folge { dorf: 0.22, ..N }]),
            a(&[Tu(Zeigen, 3.26), Alle(Frieren, 5.), Tu(Reden, 5.), Tu(Verbeugen, 2.4), Aus], &[Tu(Frieren, 6.), Tu(Staunen, 2.5)], &[Folge { dorf: -0.12, ..N }]),
        ],
        ..K
    },
    // 74 Somebody has thawed at the gate.
    Klein {
        zeit: (7.5, 14.),
        jahr: KALT,
        wer: Wanderer,
        wo: Burg,
        tun: [Frieren, Verbeugen],
        frage: Some(Frage::Quartier),
        antworten: &[
            a(&[Tu(Jubeln, 2.4), Tu(Verbeugen, 2.4), Aus, Tu(Lachen, 1.84)], &[], &[N]),
            a(&[Tu(Verbeugen, 2.4), Tu(Winken, 2.45), Aus], &[], &[Folge { dorf: 0.12, ..N }]),
        ],
        ..K
    },
    // 75 The ice holds. He has tried it.
    Klein {
        jahr: KALT,
        wer: In(Fischer),
        wo: Ufer,
        tun: [Zeigen, Frieren],
        frage: Some(Frage::Eis),
        antworten: &[
            gibt(Brennholz, crate::winterfrage::EISFEUER, a(&[Tu(Heben, 1.2), Tu(Ablegen, 1.2), Tu(Jubeln, 2.4), Aus], &[], &[GUT])),
            a(&[Tu(Rufen, 1.6), Alle(Jubeln, 2.4), Tu(Lachen, 1.84), Aus, Tu(Tanzen, 5.)], &[], &[Folge { dorf: 0.15, ..N }]),
        ],
        ..K
    },
    // 76 The purse is empty, and the tax is due.
    Klein {
        wo: Burg,
        tun: [Verbeugen, Reden],
        frage: Some(Frage::Steuer),
        antworten: &[
            a(&[Tu(Jubeln, 2.4), Tu(Verbeugen, 2.4), Aus], &[], &[Folge { er: 0.6, dorf: 0.06, ..N }]),
            a(&[Tu(Verbeugen, 2.4), Tu(Winken, 2.45), Aus], &[], &[Folge { er: 0.15, ..N }]),
            a(&[Tu(Weinen, 4.), Aus, Geh(Tuer)], &[], &[Folge { er: -0.9, dorf: -0.12, ..N }]),
        ],
        ..K
    },
];

/// Below this nobody notices a mood, see wirkt.rs.
const MERKLICH: f32 = 0.04;
/// What an answer brings on average: thalers, goods, him, her, the village.
fn bilanz(a: &Antwort) -> [f32; 5] {
    let n = a.aus.len().max(1) as f32;
    let im_mittel = |f: &dyn Fn(&Folge) -> f32| a.aus.iter().map(f).sum::<f32>() / n;
    let ware = |w: Ware, n: i32| (w.wert() * n) as f32;
    [
        im_mittel(&|f| f.taler as f32) - a.taler as f32,
        im_mittel(&|f| f.ware.map_or(0., |(w, n)| ware(w, n))) - a.ware.map_or(0., |(w, n)| ware(w, n as i32)),
        im_mittel(&|f| f.er),
        im_mittel(&|f| f.sie),
        im_mittel(&|f| f.dorf),
    ]
}
/// So many answers are left once those are gone that are nowhere better than another one.
fn echte_wege(b: &[[f32; 5]]) -> usize {
    let schlaegt = |a: &[f32; 5], x: &[f32; 5]| a.iter().zip(x).all(|(a, x)| a >= x);
    let mut v: Vec<[f32; 5]> = vec![];
    for x in b {
        if !v.contains(x) && !b.iter().any(|a| a != x && schlaegt(a, x)) {
            v.push(*x);
        }
    }
    v.len()
}
/// Whether it has two ways worth going, a price, and something that comes of it later. Without all three it is only to smile at.
pub fn gewicht(k: u8) -> [bool; 3] {
    let x = &KLEIN[k as usize];
    // For the winter the numbers stand in winterfrage.rs.
    if x.frage.is_some() {
        return [true; 3];
    }
    let b: Vec<_> = x.antworten.iter().map(bilanz).collect();
    let kostet = x.antworten.iter().any(|a| a.taler > 0 || a.ware.is_some());
    let kraenkt = b.iter().any(|b| b[2..].iter().any(|w| *w < -MERKLICH));
    let folge = KLEIN.iter().any(|y| y.nach.is_some_and(|n| n.0 == AB + k));
    [echte_wege(&b) > 1, kostet || kraenkt, folge]
}
