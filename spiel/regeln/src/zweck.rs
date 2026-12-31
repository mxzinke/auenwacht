//! What somebody is about, for which house, and where the next steps lead. Read off the plan and nothing else, so it is never a guess:
//! whoever has no purpose here has none in the rules either.
use crate::bauen::Art;
use crate::festbau::Festlast;
use crate::leute::{Fuhre, Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use crate::welt::Stelle;
use crate::{Ort, Ware, Welt, abstand};
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tat {
    Kaempft,
    /// On the tower, on the wall, on the round.
    Wacht,
    /// In bed, sick or hurt.
    Krank,
    Schlaeft,
    Isst,
    /// Has it on the shoulder, on the cart or behind the ox.
    Bringt(Ware),
    /// Is on the way to it.
    Holt(Ware),
    Kauft(Ware),
    Wasser,
    Waesche,
    /// Cart or ox out of the shed, or back into it.
    Gespann,
    Baut,
    Reisst,
    /// A trade, by what the hands do.
    Arbeitet(Haltung),
    /// Yard, garden, broom, needle: what is always there to do at home.
    Haus(Haltung),
    Feiert,
    Trauert,
    Trinkt,
    Musiziert,
    Plaudert,
    /// At the stalls, with no need of anything.
    Bummelt,
    SchautZu,
    /// On the bench.
    Ruht,
    /// Waits for the rain to pass.
    Stellt,
    Heim,
    Spielt,
    /// Stands at the gate of the castle with a wish.
    Bittet,
    /// Part of a story, or an errand for the lord.
    Auftrag,
    /// From door to door for the lord, or with the purse to the castle.
    Steuer,
    /// Stands or marches with a Rotte.
    Dient,
    Reist,
    /// Nothing one could name.
    Nichts,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Zweck {
    pub tat: Tat,
    pub haus: Option<u32>,
    pub mensch: Option<u32>,
    /// Where the feet go next, as long as they are not there yet.
    pub ziel: Option<Ort>,
}
/// Closer than that one is there.
const DA: f32 = 1.5;
/// From here one still watches what somebody does.
const SICHT: f32 = 4.5;

/// Work one stops for: in the open, and something moves.
pub(crate) fn sehenswert(h: Haltung) -> bool {
    use Haltung::*;
    matches!(
        h,
        Hacken | Saegen | Haemmern | Schmieden | Kneten | Pflastern | Decken | Dreschen | Weben | Scheren | Brechen | Einmaischen | Schirren | Angeln | Musizieren | Jonglieren
    )
}
/// Not everything that is no good of the village is for a feast.
fn buerde(l: Festlast) -> Tat {
    match l {
        Festlast::Waesche => Tat::Waesche,
        Festlast::Garbe | Festlast::Stroh | Festlast::Korn => Tat::Haus(Haltung::Gabeln),
        Festlast::Teppich => Tat::Haus(Haltung::Weben),
        Festlast::Truhe | Festlast::Wiege => Tat::Auftrag,
        _ => Tat::Feiert,
    }
}
/// What a single step is for. None for the small things in between.
fn schritt(t: &Tun, m: &Mensch) -> Option<(Tat, Option<u32>, Option<u32>)> {
    use Wirkung as W;
    let &Tun::Tu(h, _, w) = t else {
        return match t {
            Tun::Bis(Haltung::Liegen, _) => Some((Tat::Schlaeft, None, None)),
            Tun::Eis(_, Haltung::Schlittern) => Some((Tat::Spielt, None, None)),
            _ => None,
        };
    };
    let haus = |t: Tat, id: u32| Some((t, Some(id), None));
    let nur = |t: Tat| Some((t, None, None));
    match w {
        W::Nimm(..) | W::Gib(..) | W::Rein(_) => None,
        W::Verkauf(_, w, _) => nur(Tat::Bringt(w)),
        W::Bauen(id) | W::Decken(id) | W::Ausbessern(id, _) | W::Flicken(id) => haus(Tat::Baut, id),
        W::Abtragen(id) => haus(Tat::Reisst, id),
        W::Hof(id, auf) => haus(if auf { Tat::Baut } else { Tat::Reisst }, id),
        W::Rezept(id) | W::Werkt(id) | W::Spalten(id) | W::Fang(id) | W::Brocken(id) | W::Treten(id) | W::Eisloch(id, _) | W::Korb(id, _) => haus(Tat::Arbeitet(h), id),
        W::Baum(_) | W::Entasten(..) | W::Setzling(_) | W::Schuerfen(_) => Some((Tat::Arbeitet(h), m.arbeit, None)),
        W::Reben(id, _) | W::Trauben(id) | W::Keltern(id) => haus(Tat::Haus(h), id),
        W::Feld(id) => haus(if m.arbeit == Some(id) { Tat::Arbeitet(h) } else { Tat::Haus(h) }, id),
        W::Hofwerk(id, _) | W::Stube(id, _) => haus(Tat::Haus(h), id),
        W::Waesche(id, _) => haus(Tat::Waesche, id),
        W::Gespann(id, _) => haus(Tat::Gespann, id),
        W::Karre(_) | W::Zurueck(_) => nur(Tat::Gespann),
        W::Eimer(_) => nur(Tat::Wasser),
        W::Steuer(_) | W::Marktkasse | W::Steuerbeutel => nur(Tat::Steuer),
        W::Ruesten | W::Beute(_) => nur(Tat::Dient),
        W::Mittag | W::Abend | W::Abendbrot => nur(Tat::Isst),
        W::Zapfen(id) => haus(Tat::Trinkt, id),
        W::Prost(id) => Some((Tat::Trinkt, None, Some(id))),
        W::Zusehen(id) => Some((Tat::SchautZu, None, Some(id))),
        W::Pause => nur(Tat::Ruht),
        W::Anrede(id, _) => Some((Tat::Plaudert, None, Some(id))),
        W::Gefangen(_) => nur(Tat::Spielt),
        W::Ausguck(id) => haus(Tat::Wacht, id),
        W::Uebung | W::Sold | W::Loeschen(_) => nur(Tat::Wacht),
        W::Pfeil(_) | W::Stoss(_) | W::Ramme(_) | W::Hauen(_) | W::Leiter(_) | W::Verschnaufen | W::Ducken(..) => nur(Tat::Kaempft),
        W::Grab(_) | W::Zuschuetten(_) | W::Bahre(_) => nur(Tat::Trauert),
        W::Schmuck(_) | W::Stellen(..) | W::Abbauen(..) | W::Festtanne(_) | W::Festbau(..) | W::Festheben(..) | W::Festleiter(..) | W::Zuenden(_) | W::Reigen(..) => {
            nur(Tat::Feiert)
        }
        W::Festlast(l) => nur(buerde(l)),
        W::Festweg => m.festlast().and_then(|l| nur(buerde(l))),
        W::Fort => nur(Tat::Reist),
        W::Nichts | W::Zeche | W::Fallen | W::AnHand(_) => match h {
            // The neighbours' people do for the eye what ours do for the store.
            Haltung::Scheren | Haltung::Sicheln | Haltung::Graben | Haltung::Heben | Haltung::Haemmern if matches!(m.rolle, Rolle::Nachbar(_)) => nur(Tat::Arbeitet(h)),
            Haltung::Kurbeln | Haltung::Schoepfen => nur(Tat::Wasser),
            Haltung::Liegen => nur(Tat::Schlaeft),
            Haltung::Essen => nur(Tat::Isst),
            Haltung::Trinken | Haltung::Anstossen => nur(Tat::Trinkt),
            Haltung::Musizieren | Haltung::Jonglieren => nur(Tat::Musiziert),
            Haltung::Trauern | Haltung::Weinen => nur(Tat::Trauert),
            Haltung::Tanzen | Haltung::Jubeln | Haltung::Singen => nur(Tat::Feiert),
            Haltung::Reden | Haltung::Lachen => nur(Tat::Plaudert),
            Haltung::Sitzen | Haltung::Hinsetzen | Haltung::Nickerchen => nur(Tat::Ruht),
            Haltung::Spielen | Haltung::Schlittern | Haltung::Abschlagen => nur(Tat::Spielt),
            Haltung::Verkaufen => nur(Tat::Arbeitet(h)),
            // Up to the roof or the boards, and down again when the work there is done.
            Haltung::Steigen | Haltung::Absteigen => nur(Tat::Baut),
            Haltung::Jaeten | Haltung::Fegen | Haltung::Hacken | Haltung::Saeen | Haltung::Gabeln | Haltung::Naehen | Haltung::Schustern | Haltung::Klopfen | Haltung::Weben => {
                nur(Tat::Haus(h))
            }
            _ => None,
        },
        _ => nur(Tat::Auftrag),
    }
}
fn plan_ende(plan: &VecDeque<Tun>) -> Option<Ort> {
    plan.iter().rev().find_map(|t| if let Tun::Geh(o) = t { Some(*o) } else { None })
}
impl Welt {
    /// What this one does and where they are bound for.
    pub fn zweck(&self, m: &Mensch) -> Zweck {
        self.zweck_mit(m, m.plan())
    }
    /// The same for a plan somebody only thinks of.
    pub(crate) fn zweck_von(&self, m: &Mensch, plan: &VecDeque<Tun>) -> Tat {
        self.zweck_mit(m, plan).tat
    }
    fn zweck_mit(&self, m: &Mensch, plan: &VecDeque<Tun>) -> Zweck {
        let ziel = plan.iter().take_while(|t| !matches!(t, Tun::Tu(..) | Tun::Bis(..))).find_map(|t| match t {
            Tun::Geh(o) | Tun::Renn(o) | Tun::Gang(o) | Tun::Steig(o, _) | Tun::Eis(o, _) => Some(*o),
            _ => None,
        });
        let ziel = ziel.filter(|&o| m.drin.is_some() || abstand(o, m.ort) > DA);
        let aus = |tat: Tat, haus: Option<u32>, mensch: Option<u32>| Zweck { tat, haus, mensch, ziel };
        if m.tot().is_some() {
            return aus(Tat::Nichts, None, None);
        }
        if m.gegner.is_some() {
            return aus(Tat::Kaempft, None, m.gegner);
        }
        if m.rolle != Rolle::Dorf {
            return self.zweck_fremder(m, plan, ziel);
        }
        let heim = self.heim(m.haushalt);
        if m.krank() || m.wund() > 0 {
            return aus(Tat::Krank, Some(heim), None);
        }
        let rotte = m.rotte.and_then(|r| self.rotte(r));
        if rotte.is_some_and(|r| r.im_dienst()) {
            return aus(Tat::Dient, None, None);
        }
        // Goods come first: what is in the hand says more than the hand.
        let wohin = plan.iter().find_map(|t| match t {
            Tun::Tu(_, _, Wirkung::Gib(Stelle::Bau(id), ..)) => Some(*id),
            _ => None,
        });
        if let Some((w, _)) = m.traegt() {
            return aus(Tat::Bringt(w), wohin, None);
        }
        for t in plan {
            if let &Tun::Tu(h, _, Wirkung::Nimm(_, w, _)) = t {
                return aus(if h == Haltung::Kaufen { Tat::Kauft(w) } else { Tat::Holt(w) }, wohin, None);
            }
            let Some((tat, haus, mensch)) = schritt(t, m) else { continue };
            let tat = match tat {
                Tat::Haus(_) if haus.is_none() => return aus(tat, Some(heim), None),
                // The same word at a stall is a stroll over the market, unless there is somebody to talk to.
                Tat::Plaudert if mensch.is_none() && self.am_stand_schaut(m, plan, t) => Tat::Bummelt,
                t => t,
            };
            return aus(tat, haus, mensch);
        }
        if m.eimer() {
            return aus(Tat::Wasser, Some(heim), None);
        }
        if let Some(l) = m.festlast() {
            return aus(buerde(l), None, None);
        }
        if m.fuhre != Fuhre::Hand {
            return aus(Tat::Gespann, m.arbeit, None);
        }
        if m.rolle == Rolle::Dorf && (m.posten.is_some() || self.ist_wache(m)) {
            return aus(Tat::Wacht, m.arbeit, None);
        }
        let rein = plan.iter().find_map(|t| if let Tun::Tu(_, _, Wirkung::Rein(id)) = t { Some(*id) } else { None });
        if let Some(id) = rein {
            return aus(if id == heim { Tat::Heim } else { Tat::Auftrag }, Some(id), None);
        }
        if self.am_tor(m) && m.wer != Wer::Kind && abstand(plan_ende(plan).unwrap_or(m.ort), self.bauten[0].tuer()) < 9. {
            return aus(Tat::Bittet, Some(self.bauten[0].id), None);
        }
        let steht = plan.iter().find_map(|t| if let Tun::Geh(o) = t { Some(*o) } else { None }).unwrap_or(m.ort);
        if rotte.is_some_and(|r| abstand(r.sammelplatz, steht) < 12.) {
            return aus(Tat::Dient, None, None);
        }
        // The one with the sign over the head waits for the lord, wherever that is.
        if self.vorfall_offen().is_some_and(|v| v.mensch == m.id) {
            return aus(Tat::Bittet, None, None);
        }
        // Whoever stands and looks looks at something: somebody at work, or not.
        let blick = plan.iter().find_map(|t| if let Tun::Schau(o) = t { Some(*o) } else { None });
        let hin = blick.unwrap_or([steht[0] + 2.7 * m.blick.sin(), steht[1] + 2.7 * m.blick.cos()]);
        let schafft = |x: &&Mensch| x.id != m.id && x.drin.is_none() && x.tot().is_none() && sehenswert(x.haltung) && abstand(x.ort, steht) < SICHT && abstand(x.ort, hin) < 2.;
        if let Some(x) = self.leute.iter().find(schafft) {
            return aus(Tat::SchautZu, None, Some(x.id));
        }
        let redet = |x: &&Mensch| {
            x.id != m.id
                && x.id != 0
                && x.drin.is_none()
                && x.tot().is_none()
                && x.tempo <= 0.
                && abstand(x.ort, m.ort) < 2.3
                && matches!(x.haltung, Haltung::Reden | Haltung::Lachen | Haltung::Zeigen)
        };
        if matches!(m.haltung, Haltung::Stehen | Haltung::Zeigen)
            && ziel.is_none()
            && let Some(x) = self.leute.iter().find(redet)
        {
            return aus(Tat::Plaudert, None, Some(x.id));
        }
        if matches!(m.haltung, Haltung::Sitzen | Haltung::Aufstehen) && ziel.is_none() {
            return aus(Tat::Ruht, None, None);
        }
        if m.drin == Some(heim) {
            return aus(Tat::Heim, Some(heim), None);
        }
        if self.regnet() && self.unter_dach(steht) {
            return aus(Tat::Stellt, None, None);
        }
        aus(if m.wer == Wer::Kind { Tat::Spielt } else { Tat::Nichts }, None, None)
    }
    /// Whoever is not of the village: their doors are none of ours. Of a robber nothing is said, he may be one in disguise.
    fn zweck_fremder(&self, m: &Mensch, plan: &VecDeque<Tun>, ziel: Option<Ort>) -> Zweck {
        let aus = |tat: Tat, mensch: Option<u32>| Zweck { tat, haus: None, mensch, ziel };
        if m.krank() || m.wund() > 0 {
            return aus(Tat::Krank, None);
        }
        if let Some((w, _)) = m.traegt().filter(|_| !matches!(m.rolle, Rolle::Raeuber(_))) {
            return aus(Tat::Bringt(w), None);
        }
        let tat = plan.iter().find_map(|t| schritt(t, m)).map(|x| (x.0, x.2));
        match m.rolle {
            Rolle::Raeuber(_) => aus(Tat::Nichts, None),
            Rolle::Nachbar(_) if m.rotte.and_then(|r| self.rotte(r)).is_some_and(|r| r.im_dienst()) => aus(Tat::Dient, None),
            Rolle::Nachbar(_) => {
                let rein = plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Rein(_))));
                let sonst = if m.rotte.is_some() {
                    Tat::Dient
                } else if rein {
                    Tat::Heim
                } else {
                    Tat::Nichts
                };
                tat.map_or(aus(sonst, None), |(t, x)| aus(t, x))
            }
            _ => tat.filter(|x| x.0 != Tat::Auftrag).map_or(aus(Tat::Reist, None), |(t, x)| aus(t, x)),
        }
    }
    /// A word over the counter instead of one with a neighbour.
    fn am_stand_schaut(&self, m: &Mensch, plan: &VecDeque<Tun>, bei: &Tun) -> bool {
        let mut o = m.ort;
        for t in plan {
            if std::ptr::eq(t, bei) {
                break;
            }
            if let Tun::Geh(z) = t {
                o = *z;
            }
        }
        self.staende.iter().map(|s| s.platz).chain(self.haendler.iter().filter(|h| h.da).map(|h| h.platz)).any(|p| abstand(p, o) < 2.8)
    }
    /// Under the eaves of a house.
    fn unter_dach(&self, o: Ort) -> bool {
        self.bauten.iter().any(|b| b.fertig() && !matches!(b.art, Art::Acker | Art::Weide | Art::Weg | Art::Marktplatz) && b.drin(o, 0.8))
    }
}
