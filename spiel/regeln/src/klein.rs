//! Many little stories, each told once: who has it, where, when, and what one sees happen after every answer.
//! The words stand in the same order in bild/src/geschichten.rs. Saves remember the numbers, so new ones go to the end.
use crate::bauen::Art::{self, Acker, Backstube, Fischer, Holzfaeller, Saege, Steinbruch};
use crate::leute::Haltung::{self, *};
use crate::{Ware, Ware::*};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wer {
    Alle,
    Mann,
    Frau,
    Kind,
    /// Somebody who works there.
    In(Art),
    /// The one who had the earlier story, or the other one in it.
    Wieder,
    Anderer,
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
    /// Spring, summer, autumn, winter.
    pub jahr: [bool; 4],
    pub regen: bool,
    pub nach: Option<Nach>,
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
const K: Klein = Klein { zeit: TAGS, wer: Wer::Alle, mit: Mit::Keiner, wo: Wo::Tuer, tun: [Reden, Zeigen], jahr: IMMER, regen: false, nach: None, antworten: &[] };
use Mit::{Haus, Kollege, Nachbar};
use Wer::{Anderer, Frau, In, Kind, Mann, Wieder};
use Wo::*;

pub(crate) const HAHN: u8 = 36;
const EIMER: &[S] = &[Eimer, Geh(Ihm), Guss, Aus, Tu(Lachen, 1.84)];

pub const KLEIN: &[Klein] = &[
    // 0 The cock that lives with the steward.
    Klein { zeit: TAGS, wer: Wieder, wo: Burg, tun: [Zeigen, Lachen], nach: Some(Nach(HAHN, &[2])), antworten: &[
        a(&[Renn(Brunnen), Tu(Fang, 2.), Renn(Burg), Tu(Fang, 2.), Aus, Tu(Staunen, 2.5)], &[], &[GUT]),
        a(&[Schau(Burg), Tu(Verbeugen, 2.4), Aus, Tu(Lachen, 1.84)], &[], &[FROH]),
    ], ..K },
    // 1 The cock that was soup.
    Klein { zeit: (8., 11.5), wer: Anderer, wo: Tuer, tun: [Strecken, Reden], nach: Some(Nach(HAHN, &[0])), antworten: &[
        kostet(2, a(&[Geh(Burg), Tu(Heben, 1.2), Geh(Tuer), Tu(Ablegen, 1.2), Aus, Tu(Jubeln, 2.4)], &[], &[GUT])),
        a(&[Geh(Drueben), Tu(Klopfen, 2.5), Tu(Rufen, 1.6), Aus, Tu(Rufen, 1.6)], &[], &[Folge { er: 0.1, dorf: -0.05, ..N }]),
    ], ..K },
    // 2 The cock that stayed.
    Klein { wer: Wieder, mit: Nachbar, wo: Drueben, tun: [Rufen, Zeigen], nach: Some(Nach(HAHN, &[1])), antworten: &[
        a(&[Tu(Stehen, 4.), Tu(Staunen, 2.5)], &[Geh(Ihm), Tu(Kneten, 3.), Aus, Tu(Lachen, 1.84)], &[BEIDE]),
        a(&[Tu(Rufen, 1.6), Tu(Rufen, 1.6), Aus, Tu(Zeigen, 3.26)], &[Tu(Rufen, 1.6), Tu(Zeigen, 3.26)], &[N]),
    ], ..K },
    // 3 The fence that moves.
    Klein { mit: Nachbar, wo: Beet, tun: [Zeigen, Reden], antworten: &[
        a(&[Tu(Heben, 1.2), Tu(Haemmern, 6.), Aus, Tu(Jubeln, 2.4)], &[Tu(Zeigen, 3.26), Tu(Reden, 5.)], &[IHN]),
        a(&[Tu(Haemmern, 6.), Aus, Tu(Zeigen, 3.26)], &[Tu(Haemmern, 6.), Tu(Zeigen, 3.26)], &[Folge { er: -0.1, sie: -0.1, dorf: 0.05, ..N }]),
    ], ..K },
    // 4 The ladder.
    Klein { mit: Nachbar, wo: Drueben, tun: [Klopfen, Reden], antworten: &[
        a(&[Tu(Winken, 2.45), Tu(Verbeugen, 2.4)], &[Geh(Tuer), Tu(Heben, 1.2), Geh(Ihm), Tu(Ablegen, 1.2), Aus, Tu(Zeigen, 3.26)], &[IHN]),
        kostet(1, a(&[Geh(Burg), Tu(Heben, 1.2), Aus, Tu(Lachen, 1.84)], &[Tu(Jubeln, 2.4)], &[BEIDE])),
    ], ..K },
    // 5 One shoe.
    Klein { wo: Brunnen, tun: [Suchen, Zeigen], antworten: &[
        a(&[Geh(Lager), Tu(Suchen, 4.5), Geh(Brunnen), Tu(Suchen, 3.), Tu(Staunen, 2.5), Aus, Tu(Lachen, 1.84)], &[], &[GUT]),
        a(&[Tu(Tanzen, 6.), Aus, Tu(Verbeugen, 2.4)], &[], &[GUT]),
    ], ..K },
    // 6 The pig walks out.
    Klein { wo: Tuer, tun: [Rufen, Weinen], antworten: &[
        a(&[Renn(Wald), Tu(Rufen, 1.6), Tu(Suchen, 4.5), Aus, Tu(Jubeln, 2.4)], &[Renn(Wald), Tu(Rufen, 1.6), Tu(Suchen, 4.5), Tu(Rufen, 1.6)], &[GUT]),
        a(&[Schau(Wald), Tu(Winken, 2.45), Aus, Tu(Winken, 2.45)], &[], &[SAUER]),
    ], ..K },
    // 7 And comes by for a visit.
    Klein { wer: Wieder, wo: Tuer, tun: [Zeigen, Staunen], nach: Some(Nach(AB + 6, &[1])), antworten: &[
        a(&[Geh(Beet), Tu(Haemmern, 6.), Aus, Tu(Jubeln, 2.4)], &[Geh(Ihm), Tu(Haemmern, 6.), Tu(Lachen, 1.84)], &[FROH]),
        a(&[Schau(Wald), Tu(Winken, 2.45), Tu(Verbeugen, 2.4), Aus], &[], &[GUT]),
    ], ..K },
    // 8 Baked by mistake.
    Klein { wer: In(Backstube), wo: Arbeit, tun: [Suchen, Reden], antworten: &[
        a(&[Tu(Kneten, 5.), Aus, Tu(Stehen, 2.)], &[Geh(Ihm), Tu(Essen, 6.), Tu(Lachen, 1.84)], &[GUT]),
        a(&[Tu(Rufen, 1.6), Alle(Staunen, 2.5), Tu(Verbeugen, 2.4), Aus], &[], &[Folge { er: -0.1, dorf: -0.03, ..N }]),
    ], ..K },
    // 9 The beard.
    Klein { wer: Mann, mit: Haus, wo: Brunnen, tun: [Reden, Zeigen], antworten: &[
        a(&[Schau(Brunnen), Tu(Schoepfen, 8.), Tu(Strecken, 3.7), Aus, Tu(Winken, 2.45)], &[Tu(Staunen, 2.5), Tu(Lachen, 1.84)], &[BEIDE]),
        a(&[Tu(Essen, 7.), Aus, Tu(Lachen, 1.84)], &[Tu(Staunen, 2.5)], &[IHN]),
    ], ..K },
    // 10 The frog that knows the weather.
    Klein { jahr: WARM, wo: Brunnen, tun: [Zeigen, Staunen], antworten: &[
        a(&[Tu(Suchen, 4.5), Tu(Zeigen, 3.26), Aus, Tu(Rufen, 1.6)], &[], &[FROH]),
        a(&[Tu(Verbeugen, 2.4), Aus, Tu(Lachen, 1.84)], &[], &[N]),
    ], ..K },
    // 11 A wish down the well.
    Klein { wer: Kind, wo: Brunnen, tun: [Suchen, Weinen], antworten: &[
        kostet(1, a(&[Tu(Jubeln, 2.4), Schau(Brunnen), Tu(Heben, 1.2), Tu(Suchen, 3.), Aus, Tu(Weinen, 5.)], &[], &[GUT])),
        a(&[Tu(Winken, 2.45), Tu(Jubeln, 2.4)], &[Geh(Brunnen), Tu(Schoepfen, 8.), Tu(Staunen, 2.5), Aus], &[t(1)]),
    ], ..K },
    // 12 The carved steward.
    Klein { mit: Nachbar, wo: Tuer, tun: [Zeigen, Reden], antworten: &[
        a(&[Tu(Haemmern, 8.), Aus, Tu(Zeigen, 3.26)], &[Tu(Lachen, 1.84), Tu(Verbeugen, 2.4)], &[GUT]),
        a(&[Tu(Zeigen, 3.26), Tu(Rufen, 1.6), Aus], &[Tu(Verbeugen, 2.4), Tu(Lachen, 1.84)], &[SIE]),
    ], ..K },
    // 13 One egg since Easter.
    Klein { mit: Nachbar, wo: Drueben, tun: [Klopfen, Zeigen], antworten: &[
        a(&[Tu(Winken, 2.45), Tu(Staunen, 2.5)], &[Geh(Tuer), Tu(Heben, 1.2), Geh(Ihm), Tu(Ablegen, 1.2), Aus, Tu(Verbeugen, 2.4)], &[IHN]),
        a(&[Tu(Reden, 5.), Tu(Zeigen, 3.26), Aus], &[Tu(Jubeln, 2.4)], &[SIE]),
    ], ..K },
    // 14 The tooth and the door.
    Klein { mit: Haus, wo: Tuer, tun: [Zeigen, Frieren], antworten: &[
        a(&[Tu(Frieren, 3.), Tu(Aufschrecken, 1.2), Aus, Tu(Jubeln, 2.4)], &[Geh(Ihm), Tu(Heben, 1.2), Tu(Lachen, 1.84)], &[GUT]),
        a(&[Tu(Musizieren, 5.), Aus, Tu(Lachen, 1.84)], &[Tu(Frieren, 3.)], &[N]),
    ], ..K },
    // 15 Granny and the full moon.
    Klein { zeit: ABENDS, wer: Kind, mit: Haus, wo: Tuer, tun: [Zeigen, Staunen], antworten: &[
        a(&[Tu(Winken, 2.45), Tu(Stehen, 4.), Aus, Tu(Jubeln, 2.4)], &[Tu(Zeigen, 3.26), Tu(Stehen, 4.)], &[GUT]),
        a(&[Tu(Lachen, 1.84), Tu(Zeigen, 3.26), Aus], &[Tu(Staunen, 5.), Tu(Tanzen, 5.)], &[FROH]),
    ], ..K },
    // 16 The hat in the wind.
    Klein { mit: Nachbar, wo: Tuer, tun: [Zeigen, Rufen], antworten: &[
        a(&[Renn(Wald), Tu(Suchen, 4.5), Tu(Fang, 2.), Aus, Tu(Lachen, 1.84)], &[Tu(Lachen, 1.84), Tu(Winken, 2.45)], &[GUT]),
        a(&[Tu(Winken, 2.45), Tu(Staunen, 2.5), Aus, Tu(Zeigen, 3.26)], &[Tu(Verbeugen, 2.4), Tu(Lachen, 1.84)], &[SIE]),
    ], ..K },
    // 17 The biggest cabbage.
    Klein { jahr: [false, true, true, false], wo: Beet, tun: [Zeigen, Verbeugen], antworten: &[
        a(&[Tu(Rufen, 1.6), Tu(Heben, 1.2), Alle(Staunen, 2.5), Tu(Verbeugen, 2.4), Aus], &[Geh(Ihm), Tu(Staunen, 2.5)], &[FROH]),
        a(&[Tu(Jaeten, 4.), Tu(Heben, 1.2), Geh(Tuer), Aus], &[], &[x(Kohl, 2)]),
    ], ..K },
    // 18 A race of snails.
    Klein { jahr: WARM, mit: Nachbar, wo: Brunnen, tun: [Suchen, Rufen], antworten: &[
        kostet(1, a(&[Tu(Suchen, 4.5), Tu(Rufen, 1.6), Aus, Tu(Jubeln, 2.4)], &[Tu(Suchen, 4.5), Tu(Rufen, 1.6)], &[t(2), N])),
        kostet(1, a(&[Tu(Suchen, 4.5), Tu(Rufen, 1.6), Aus], &[Tu(Suchen, 4.5), Tu(Rufen, 1.6), Tu(Jubeln, 2.4)], &[t(2), N])),
        a(&[Tu(Strecken, 3.7), Aus], &[Tu(Strecken, 3.7)], &[SAUER]),
    ], ..K },
    // 19 The hole in the bucket.
    Klein { mit: Haus, wo: Brunnen, tun: [Suchen, Reden], antworten: &[
        kostet(1, a(&[Geh(Burg), Tu(Heben, 1.2), Geh(Brunnen), Tu(Schoepfen, 6.), Aus], &[Tu(Lachen, 1.84)], &[BEIDE])),
        a(&[Tu(Suchen, 3.), Tu(Ablegen, 1.2), Tu(Schoepfen, 6.), Aus, Tu(Staunen, 2.5)], &[Tu(Zeigen, 3.26)], &[N]),
    ], ..K },
    // 20 The song one cannot lose.
    Klein { mit: Kollege, wo: Arbeit, tun: [Zeigen, Frieren], antworten: &[
        a(&[Tu(Tanzen, 6.), Aus, Tu(Lachen, 1.84)], &[Tu(Musizieren, 6.), Tu(Lachen, 1.84)], &[BEIDE]),
        a(&[Tu(Rufen, 1.6), Tu(Stehen, 4.), Aus, Tu(Frieren, 3.)], &[Tu(Verbeugen, 2.4)], &[IHN]),
    ], ..K },
    // 21 Three people, four apples.
    Klein { mit: Kollege, wo: Brunnen, tun: [Zeigen, Staunen], antworten: &[
        a(&[Geh(Burg), Tu(Ablegen, 1.2), Tu(Verbeugen, 2.4), Aus], &[Tu(Zeigen, 3.26), Tu(Staunen, 2.5)], &[FROH]),
        a(&[Tu(Heben, 1.2), Tu(Abschlagen, 0.5), Aus, Tu(Lachen, 1.84)], &[Tu(Stehen, 1.7), Tu(Aufschrecken, 1.2), Tu(Zeigen, 3.26)], &[IHN]),
    ], ..K },
    // 22 The bees have moved.
    Klein { jahr: [true, true, false, false], mit: Nachbar, wo: Tuer, tun: [Zeigen, Rufen], antworten: &[
        a(&[Tu(Zeigen, 3.26), Tu(Rufen, 1.6), Aus, Tu(Winken, 2.45)], &[Tu(Heben, 1.2), Tu(Aufschrecken, 1.2), Renn(Brunnen), Tu(Schoepfen, 6.)], &[SIE]),
        a(&[Tu(Stehen, 5.), Tu(Zeigen, 3.26), Aus], &[Tu(Frieren, 14.)], &[GUT]),
    ], ..K },
    // 23 The puddle.
    Klein { jahr: WARM, regen: true, wo: Tuer, tun: [Suchen, Staunen], antworten: &[
        a(&[Tu(Graben, 7.), Tu(Ablegen, 1.2), Aus, Tu(Verbeugen, 2.4)], &[Geh(Ihm), Tu(Graben, 7.)], &[GUT]),
        a(&[Tu(Suchen, 4.5), Tu(Suchen, 4.5), Tu(Staunen, 2.5), Aus], &[], &[N]),
    ], ..K },
    // 24 The snowman looks like somebody.
    Klein { jahr: KALT, wer: Kind, mit: Nachbar, wo: Brunnen, tun: [Zeigen, Spielen], antworten: &[
        a(&[Tu(Heben, 1.2), Tu(Spielen, 6.), Tu(Heben, 1.2), Aus, Tu(Jubeln, 2.4)], &[Tu(Heben, 1.2), Tu(Kneten, 6.), Tu(Lachen, 1.84)], &[FROH]),
        a(&[Tu(Heben, 1.2), Aus, Tu(Lachen, 1.84)], &[Tu(Staunen, 2.5), Tu(Zeigen, 3.26)], &[GUT]),
    ], ..K },
    // 25 Through the chimney.
    Klein { jahr: KALT, mit: Nachbar, wo: Tuer, tun: [Zeigen, Rufen], antworten: &[
        a(&[Tu(Heben, 1.2), Tu(Abschlagen, 0.5), Tu(Lachen, 1.84), Tu(Heben, 1.2), Tu(Abschlagen, 0.5), Aus], &[Tu(Aufschrecken, 1.2), Tu(Heben, 1.2), Tu(Abschlagen, 0.5), Tu(Lachen, 1.84)], &[BEIDE]),
        a(&[Tu(Verbeugen, 2.4), Tu(Reden, 5.), Aus], &[Tu(Verbeugen, 2.4)], &[N]),
    ], ..K },
    // 26 The pot is spent.
    Klein { wer: Wieder, wo: Burg, tun: [Verbeugen, Zeigen], nach: Some(Nach(1, &[2])), antworten: &[
        kostet(2, a(&[Geh(Burg), Tu(Heben, 1.2), Tu(Tanzen, 5.), Aus, Tu(Verbeugen, 2.4)], &[], &[GUT])),
        a(&[Tu(Tanzen, 5.), Aus, Alle(Lachen, 1.84)], &[], &[FROH]),
    ], ..K },
    // 27 The lid belongs to somebody.
    Klein { wer: Wieder, wo: Burg, tun: [Reden, Zeigen], nach: Some(Nach(1, &[0])), antworten: &[
        a(&[Tu(Heben, 1.2), Tu(Verbeugen, 2.4), Aus], &[], &[GUT]),
        a(&[Tu(Weinen, 5.), Aus, Tu(Reden, 5.)], &[], &[SAUER]),
    ], ..K },
    // 28 Half of the pot.
    Klein { wer: Wieder, mit: Haus, wo: Tuer, tun: [Zeigen, Reden], nach: Some(Nach(1, &[1])), antworten: &[
        a(&[Tu(Graben, 7.), Tu(Staunen, 2.5), Aus], &[Tu(Zeigen, 3.26), Tu(Lachen, 1.84)], &[BEIDE]),
        a(&[Tu(Verbeugen, 2.4), Aus], &[Tu(Jubeln, 2.4), Geh(Tuer)], &[SIE]),
    ], ..K },
    // 29 The captain has measured us.
    Klein { wer: Wieder, wo: Burg, tun: [Verbeugen, Zeigen], nach: Some(Nach(12, &[0])), antworten: &[
        a(&[Geh(Brunnen), Tu(Verbeugen, 2.4), Geh(Burg), Aus, Tu(Verbeugen, 2.4)], &[], &[GUT]),
        a(&[Geh(Wald), Tu(Ablegen, 1.2), Tu(Winken, 2.45), Aus], &[], &[GUT]),
    ], ..K },
    // 30 Lost on purpose.
    Klein { wer: Anderer, mit: Haus, wo: Tuer, tun: [Winken, Zeigen], jahr: WARM, nach: Some(Nach(0, &[0, 2])), antworten: &[
        a(&[Renn(Wald), Tu(Suchen, 4.5), Tu(Essen, 6.), Aus, Renn(Tuer)], &[Tu(Winken, 2.45)], &[GUT]),
        a(&[Tu(Weinen, 5.), Renn(Beet), Aus, Renn(Tuer)], &[Tu(Zeigen, 3.26)], &[SAUER]),
    ], ..K },
    // 31 Talks in her sleep, or he does.
    Klein { wer: Wieder, mit: Haus, wo: Tuer, tun: [Reden, Zeigen], nach: Some(Nach(4, &[0, 1])), antworten: &[
        a(&[Geh(Drueben), Tu(Verbeugen, 2.4), Tu(Reden, 5.), Tu(Staunen, 2.5), Aus], &[Tu(Staunen, 2.5)], &[GUT]),
        a(&[Tu(Lachen, 1.84), Umarme, Aus], &[Tu(Lachen, 1.84), Tu(Stehen, 5.)], &[BEIDE]),
    ], ..K },
    // 32 The ribbon of the winner.
    Klein { wer: Wieder, mit: Kollege, wo: Brunnen, tun: [Zeigen, Reden], nach: Some(Nach(2, &[0, 1])), antworten: &[
        a(&[Tu(Fang, 2.), Tu(Jubeln, 2.4), Aus], &[Tu(Stehen, 2.), Tu(Aufschrecken, 1.2), Tu(Lachen, 1.84)], &[IHN]),
        kostet(1, a(&[Geh(Burg), Tu(Heben, 1.2), Tu(Tanzen, 5.), Aus], &[Tu(Verbeugen, 2.4)], &[BEIDE])),
    ], ..K },
    // 33 Since the bucket.
    Klein { wer: Wieder, wo: Arbeit, tun: [Strecken, Zeigen], nach: Some(Nach(5, &[2])), antworten: &[
        a(&[Tu(Verbeugen, 2.4), Aus, Tu(Strecken, 3.7)], &[], &[N]),
        a(&[Tu(Staunen, 2.5), Tu(Lachen, 1.84), Aus], &[], &[GUT]),
    ], ..K },
    // 34 The tree that groaned.
    Klein { wer: In(Holzfaeller), wo: Wald, tun: [Staunen, Verbeugen], antworten: &[
        a(&[Tu(Verbeugen, 2.4), Tu(Strecken, 3.7), Aus], &[], &[N]),
        a(&[Tu(Reden, 5.), Tu(Reden, 5.), Tu(Verbeugen, 2.4), Aus, Tu(Winken, 2.45)], &[], &[GUT]),
    ], ..K },
    // 35 The big one winked.
    Klein { wer: In(Fischer), wo: Ufer, tun: [Zeigen, Staunen], antworten: &[
        a(&[Tu(Suchen, 4.5), Tu(Fang, 2.), Aus, Tu(Jubeln, 2.4)], &[], &[x(Fisch, 3), SAUER]),
        a(&[Tu(Winken, 2.45), Tu(Verbeugen, 2.4), Aus, Tu(Winken, 2.45)], &[], &[GUT]),
    ], ..K },
    // 36 Too short by now.
    Klein { wer: In(Saege), wo: Arbeit, tun: [Zeigen, Suchen], antworten: &[
        a(&[Tu(Haemmern, 7.), Aus, Tu(Staunen, 2.5)], &[], &[GUT]),
        a(&[Tu(Haemmern, 4.), Geh(Burg), Tu(Verbeugen, 2.4), Aus], &[], &[FROH]),
    ], ..K },
    // 37 The scarecrow is popular.
    Klein { jahr: WARM, wer: In(Acker), mit: Nachbar, wo: Arbeit, tun: [Zeigen, Rufen], antworten: &[
        a(&[Tu(Winken, 2.45), Tu(Stehen, 9.), Aus, Tu(Lachen, 1.84)], &[Tu(Lachen, 1.84)], &[GUT]),
        a(&[Tu(Kneten, 5.), Tu(Verbeugen, 2.4), Aus], &[Tu(Suchen, 4.5), Tu(Rufen, 1.6)], &[IHN]),
    ], ..K },
    // 38 The stone with a face.
    Klein { wer: In(Steinbruch), wo: Arbeit, tun: [Staunen, Zeigen], antworten: &[
        a(&[Tu(Heben, 1.2), Tu(Aufschrecken, 1.2), Aus], &[], &[N]),
        a(&[Tu(Heben, 1.2), Geh(Tuer), Tu(Ablegen, 1.2), Aus, Tu(Lachen, 1.84)], &[], &[FROH]),
    ], ..K },
    // 39 The barber is seven.
    Klein { wer: Kind, mit: Haus, wo: Burg, tun: [Lachen, Zeigen], antworten: &[
        a(&[Tu(Jubeln, 2.4), Alle(Aufschrecken, 1.2), Aus], &[Tu(Aufschrecken, 1.2), Tu(Frieren, 3.)], &[GUT]),
        a(&[Tu(Weinen, 5.), Aus], &[Tu(Heben, 1.2), Tu(Zeigen, 3.26)], &[SIE]),
    ], ..K },
    // 40 Ouch, said the wind.
    Klein { zeit: NACHTS, wo: Burg, tun: [Frieren, Zeigen], antworten: &[
        a(&[Tu(Frieren, 6.), Tu(Lachen, 1.84)], &[Geh(Burg), Tu(Klopfen, 2.5), Tu(Staunen, 2.5), Aus], &[GUT]),
        a(&[Schau(Burg), Tu(Rufen, 1.6), Tu(Staunen, 2.5), Aus, Renn(Tuer)], &[], &[N]),
    ], ..K },
    // 41 The moon is in the well.
    Klein { zeit: NACHTS, wo: Brunnen, tun: [Suchen, Staunen], antworten: &[
        a(&[Schau(Brunnen), Tu(Schoepfen, 9.), Tu(Jubeln, 2.4), Aus, Geh(Tuer)], &[], &[GUT]),
        a(&[Tu(Winken, 2.45), Tu(Strecken, 3.7), Aus, Geh(Tuer)], &[], &[N]),
    ], ..K },
    // 42 The wrong window.
    Klein { zeit: (20.5, 24.), wer: Mann, wo: Lager, tun: [Musizieren, Verbeugen], antworten: &[
        a(&[Tu(Musizieren, 9.), Tu(Verbeugen, 2.4), Aus], &[], &[N]),
        a(&[Geh(Drueben), Tu(Musizieren, 6.), Aus, Tu(Aufschrecken, 1.2)], &[], &[FROH]),
    ], ..K },
    // 43 Somebody under the bed.
    Klein { zeit: (20.5, 24.), wer: Kind, mit: Haus, wo: Tuer, tun: [Zeigen, Weinen], antworten: &[
        a(&[Tu(Frieren, 5.), Tu(Lachen, 1.84)], &[Tu(Suchen, 4.5), Tu(Lachen, 1.84), Aus], &[BEIDE]),
        a(&[Tu(Rufen, 1.6), Tu(Verbeugen, 2.4), Aus], &[Tu(Staunen, 2.5), Tu(Lachen, 1.84)], &[GUT]),
    ], ..K },
    // 44 One star is missing.
    Klein { zeit: NACHTS, wo: Beet, tun: [Zeigen, Staunen], antworten: &[
        a(&[Tu(Zeigen, 3.26), Tu(Staunen, 2.5), Tu(Zeigen, 3.26), Aus, Tu(Jubeln, 2.4)], &[], &[GUT]),
        a(&[Geh(Burg), Tu(Klopfen, 2.5), Tu(Rufen, 1.6), Aus], &[], &[FROH]),
    ], ..K },
    // 45 Woken by the stomach.
    Klein { zeit: NACHTS, wo: Tuer, tun: [Reden, Suchen], antworten: &[
        gibt(Fisch, 1, a(&[Geh(Lager), Tu(Heben, 1.2), Tu(Essen, 9.), Aus], &[], &[GUT])),
        a(&[Tu(Strecken, 3.7), Aus, Tu(Frieren, 3.)], &[], &[SAUER]),
    ], ..K },
    // 46 Washing after dark.
    Klein { zeit: ABENDS, jahr: WARM, wer: Frau, wo: Beet, tun: [Kneten, Zeigen], antworten: &[
        a(&[Tu(Kneten, 5.), Tu(Heben, 1.2), Aus, Tu(Lachen, 1.84)], &[], &[FROH]),
        a(&[Tu(Heben, 1.2), Geh(Tuer), Aus], &[], &[N]),
    ], ..K },
    // 47 The fox pretends.
    Klein { zeit: NACHTS, wo: Beet, tun: [Zeigen, Staunen], antworten: &[
        a(&[Renn(Beet2), Tu(Rufen, 1.6), Tu(Winken, 2.45), Aus], &[], &[GUT]),
        a(&[Tu(Stehen, 4.), Tu(Winken, 2.45), Aus], &[], &[N]),
    ], ..K },
    // 48 The whole house snores.
    Klein { zeit: NACHTS, mit: Haus, wo: Tuer, tun: [Zeigen, Frieren], antworten: &[
        a(&[Geh(Tuer), Tu(Heben, 1.2), Aus], &[Tu(Aufschrecken, 1.2), Tu(Reden, 5.)], &[GUT]),
        a(&[Tu(Musizieren, 8.), Aus, Tu(Verbeugen, 2.4)], &[Tu(Nickerchen, 14.)], &[FROH]),
    ], ..K },
    // 49 A letter with a hen.
    Klein { zeit: (19.5, 24.), mit: Nachbar, wo: Tuer, tun: [Zeigen, Staunen], antworten: &[
        a(&[Geh(Ihm), Tu(Verbeugen, 2.4), Tu(Ablegen, 1.2), Aus], &[Tu(Stehen, 4.), Tu(Staunen, 2.5), Tu(Jubeln, 2.4)], &[BEIDE]),
        a(&[Tu(Kneten, 5.), Tu(Zeigen, 3.26), Aus], &[Tu(Staunen, 2.5)], &[GUT]),
    ], ..K },
    // 50 Dreamt of fire.
    Klein { zeit: NACHTS, wo: Drueben, tun: [Suchen, Klopfen], antworten: &[
        a(&[Geh(Lager), Tu(Suchen, 3.), Geh(Tuer), Tu(Suchen, 3.), Aus, Tu(Strecken, 3.7)], &[], &[FROH]),
        a(&[Tu(Strecken, 3.7), Aus, Geh(Tuer)], &[], &[N]),
    ], ..K },
    // 51 Bent for a spoon.
    Klein { zeit: ABENDS, wo: Tuer, tun: [Suchen, Frieren], antworten: &[
        a(&[Tu(Suchen, 6.), Tu(Strecken, 3.7), Tu(Jubeln, 2.4)], &[Geh(Ihm), Tu(Heben, 1.2), Tu(Suchen, 6.), Aus], &[GUT]),
        a(&[Tu(Suchen, 5.), Tu(Essen, 7.), Aus], &[], &[SAUER]),
    ], ..K },
    // 52 A light in a jar.
    Klein { zeit: (20.5, 24.), jahr: [false, true, false, false], wer: Kind, wo: Beet, tun: [Fang, Staunen], antworten: &[
        a(&[Tu(Winken, 2.45), Tu(Jubeln, 2.4), Aus], &[], &[FROH]),
        a(&[Geh(Burg), Tu(Verbeugen, 2.4), Aus], &[], &[GUT]),
    ], ..K },
    // 53 The lake has manners.
    Klein { zeit: (20.5, 24.), wer: In(Fischer), wo: Ufer, tun: [Staunen, Zeigen], antworten: &[
        a(&[Tu(Rufen, 1.6), Tu(Staunen, 2.5), Aus, Tu(Lachen, 1.84)], &[], &[GUT]),
        a(&[Tu(Verbeugen, 2.4), Tu(Winken, 2.45), Aus], &[], &[N]),
    ], ..K },
    // 54 The dream about the steward.
    Klein { zeit: MORGENS, wo: Burg, tun: [Lachen, Zeigen], antworten: &[
        a(&[Tu(Reden, 5.), Tu(Lachen, 1.84), Alle(Lachen, 1.84), Aus], &[], &[FROH]),
        a(&[Tu(Verbeugen, 2.4), Aus, Tu(Lachen, 1.84)], &[], &[SAUER]),
    ], ..K },
    // 55 The left sock.
    Klein { zeit: MORGENS, mit: Haus, wo: Tuer, tun: [Suchen, Zeigen], antworten: &[
        a(&[Tu(Tanzen, 5.), Aus], &[Tu(Zeigen, 3.26), Tu(Lachen, 1.84)], &[SIE]),
        a(&[Tu(Zeigen, 3.26), Tu(Jubeln, 2.4)], &[Tu(Heben, 1.2), Tu(Ablegen, 1.2), Aus, Tu(Frieren, 5.)], &[IHN]),
    ], ..K },
    // 56 Good morning, hen.
    Klein { zeit: MORGENS, wer: Frau, wo: Beet, tun: [Suchen, Reden], antworten: &[
        a(&[Tu(Verbeugen, 2.4), Tu(Suchen, 3.), Tu(Jubeln, 2.4), Aus], &[], &[GUT]),
        a(&[Tu(Zeigen, 3.26), Tu(Rufen, 1.6), Aus], &[], &[N]),
    ], ..K },
    // 57 Two wake the same rooster.
    Klein { zeit: MORGENS, mit: Nachbar, wo: Brunnen, tun: [Strecken, Reden], antworten: &[
        a(&[Renn(Tuer), Tu(Jubeln, 2.4), Aus], &[Renn(Tuer), Tu(Zeigen, 3.26)], &[FROH]),
        a(&[Tu(Anstossen, 2.65), Tu(Trinken, 7.), Aus], &[Tu(Anstossen, 2.65), Tu(Trinken, 7.)], &[BEIDE]),
    ], ..K },
    // 58 The ghost is hungry.
    Klein { zeit: NACHTS, wo: Lager, tun: [Zeigen, Frieren], antworten: &[
        a(&[Tu(Verbeugen, 2.4), Tu(Rufen, 1.6), Tu(Staunen, 2.5), Aus], &[], &[GUT]),
        Antwort { a: &[Tu(Lachen, 1.84), Tu(Stehen, 14.)], b: EIMER, ..a(&[], &[], &[FROH]) },
    ], ..K },
    // 59 The stool counts as furniture.
    Klein { mit: Nachbar, wo: Tuer, tun: [Zeigen, Haemmern], antworten: &[
        a(&[Tu(Haemmern, 7.), Aus, Tu(Verbeugen, 2.4)], &[Tu(Zeigen, 3.26), Tu(Lachen, 1.84)], &[GUT]),
        a(&[Tu(Heben, 1.2), Geh(Ihm), Tu(Ablegen, 1.2), Aus], &[Tu(Staunen, 2.5), Tu(Verbeugen, 2.4)], &[SIE]),
    ], ..K },
    // 60 Who greets first.
    Klein { mit: Nachbar, wo: Brunnen, tun: [Winken, Stehen], antworten: &[
        a(&[Tu(Stehen, 3.), Tu(Verbeugen, 2.4), Aus], &[Tu(Verbeugen, 2.4), Tu(Lachen, 1.84)], &[BEIDE]),
        a(&[Tu(Winken, 2.45), Tu(Rufen, 1.6), Aus], &[Tu(Winken, 2.45), Tu(Rufen, 1.6)], &[N]),
    ], ..K },
    // 61 The cat has two homes.
    Klein { mit: Nachbar, wo: Drueben, tun: [Zeigen, Reden], antworten: &[
        a(&[Tu(Rufen, 1.6), Tu(Winken, 2.45), Tu(Stehen, 3.), Aus], &[Tu(Rufen, 1.6), Tu(Winken, 2.45)], &[FROH]),
        a(&[Tu(Reden, 5.), Tu(Verbeugen, 2.4), Aus], &[Tu(Reden, 5.), Tu(Verbeugen, 2.4)], &[BEIDE]),
    ], ..K },
];
