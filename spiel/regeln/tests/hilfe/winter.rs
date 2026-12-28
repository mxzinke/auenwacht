//! How a lord keeps house in the winter: with foresight, by halves, or not at all.
use super::Suche;
use regeln::winterlage::{Drang, Ordnung, Ration, anlass};
use regeln::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wirt {
    /// Sees to stores in autumn, orders in time and answers what comes.
    Umsichtig,
    /// Has two woodcutters and does not hear the warnings. Orders late, and answers only what is urgent.
    Halb,
    /// Builds and builds with the one woodcutter who came by himself, and never looks at the date.
    Sorglos,
}
impl Wirt {
    pub const ALLE: [Wirt; 3] = [Wirt::Umsichtig, Wirt::Halb, Wirt::Sorglos];
    pub fn suche(self) -> Suche {
        let mut s = Suche::default();
        match self {
            Wirt::Umsichtig => (s.tuechtig, s.hacker) = (true, Some((9, true))),
            Wirt::Halb => s.hacker = Some((2, false)),
            Wirt::Sorglos => s.hacker = Some((1, false)),
        }
        s
    }
}
/// How many occasions were answered.
pub fn wirtschafte(w: &mut Welt, wirt: Wirt) -> usize {
    if wirt == Wirt::Sorglos {
        return 0;
    }
    let a = w.winteraussicht();
    // An order stands for a while: nobody turns the village about every ten seconds.
    let bedenkt = w.takt % 2700 == 0;
    if w.jahreszeit() == 3 && bedenkt {
        let ruf = if wirt == Wirt::Umsichtig { 0. } else { 1.5 };
        let fehlt = |x: f32, vor: f32| x < a.winter - vor;
        let soll = Ordnung {
            ration: match () {
                _ if a.essen < 1. && fehlt(a.essen, ruf) => Ration::Not,
                _ if fehlt(a.essen, ruf) => Ration::Knapp,
                _ => Ration::Voll,
            },
            kinder_zuerst: fehlt(a.holz, ruf),
            zusammen: wirt == Wirt::Umsichtig && fehlt(a.holz, 1.),
            halle: fehlt(a.holz, ruf + 1.),
        };
        if soll != w.winterordnung() {
            w.befehl(Befehl::Winterordnung(soll)).unwrap();
        }
    } else if bedenkt && w.winterordnung().ration != Ration::Voll && a.essen > 4. {
        w.befehl(Befehl::Winterordnung(Ordnung::default())).unwrap();
    }
    let mut n = 0;
    for o in w.winterlagen().to_vec() {
        let a = anlass(o.lage);
        if o.wahl.is_some() || wirt == Wirt::Halb && a.drang < Drang::Jetzt {
            continue;
        }
        if let Some(k) = (0..a.wege.len() as u8).find(|&k| w.winterweg_geht(&o, k)) {
            n += w.befehl(Befehl::Winterweg(o.id, k)).is_ok() as usize;
        }
    }
    n
}
