//! What trade and taxes give the lord to decide comes to him like any other question. anlass.rs knows what is on, what it costs and what
//! comes of it; here somebody is found who says so, and the director shows it when there is room.
use crate::anlass::{Anlass, Folge as Danach, Geschaeft};
use crate::dank::Zug;
use crate::gelegenheit::{Drang, Fall, Folge, Gelegenheit, Ruf, Weg};
use crate::leute::Rolle;
use crate::{Art::Marktplatz, Welt, abstand};

pub const POSTEN: Fall = Fall::Markt(0);
pub const NACHFRAGE: Fall = Fall::Markt(1);
pub const SCHULD: Fall = Fall::Markt(2);
/// Real seconds a dealer waits for an answer, at most.
const HAENDLER_WARTET: f32 = 240.;

impl Welt {
    /// Once a second: what is new waits for its turn, and what is over is taken back.
    pub(crate) fn handel_fragt(&mut self) {
        let da = self.anlaesse();
        let lebt = |g: &Gelegenheit| g.quelle.is_none_or(|q| da.iter().any(|a| a.id == q));
        self.regie.wartet.retain(lebt);
        while let Some(i) = self.regie.offen.iter().position(|g| !lebt(g)) {
            let g = self.regie.offen.remove(i);
            // The dealer drives home. A debt that is paid needs no more words.
            if let Some(q) = g.quelle.filter(|_| g.was == POSTEN) {
                self.anlass_vorbei(q);
                self.beschlossen(&g, None);
            }
        }
        for a in &da {
            if self.restposten(a.id) {
                continue;
            }
            if let Geschaeft::Schuld { taler, .. } = a.was {
                // Both the debt and the family's purse can change while they wait for a verdict.
                let wege = self.anlass_wege(a);
                if let Some(g) = self.regie.offen.iter_mut().chain(&mut self.regie.wartet).find(|g| g.quelle == Some(a.id)) {
                    g.wege[2] = zeichen(SCHULD, 2, &wege[2].preis, &wege[2].folgen);
                    if let Some((name, _)) = g.namen.split_once('|') {
                        g.namen = format!("{name}||0|0|{taler}|");
                    }
                    continue;
                }
            }
            if self.regie.offen.iter().chain(&self.regie.wartet).all(|g| g.quelle != Some(a.id)) {
                if let Some(g) = self.handelsfrage(a) {
                    self.anmelden(g);
                }
            }
        }
    }
    /// Who says it, and the signs beside every way. Nothing of it is booked from here: the answer goes back to where it came from.
    fn handelsfrage(&self, a: &Anlass) -> Option<Gelegenheit> {
        let name = |id: u32| self.partner(id).map_or(String::new(), |p| p.name.clone());
        let (was, wer, daten) = match a.was {
            Geschaeft::Posten { haendler, ware, menge, preis } => {
                (POSTEN, self.leute.iter().find(|m| m.rolle == Rolle::Haendler(haendler))?, format!("|{}|{menge}|{preis}|", ware as u8))
            }
            Geschaeft::Nachfrage { partner, feind, ware, mehr } => {
                let nah = self.dorf().filter(|m| self.ansprechbar(m) && !self.ist_wache(m)).min_by(|x, y| abstand(x.ort, a.ort).total_cmp(&abstand(y.ort, a.ort)))?;
                (NACHFRAGE, nah, format!("{}|{}|0|{mehr}|{}", name(partner), ware as u8, name(feind)))
            }
            Geschaeft::Schuld { taler, .. } => (SCHULD, self.schuldner()?, format!("|0|0|{taler}|")),
        };
        let ort = match a.was {
            Geschaeft::Posten { .. } => wer.ort,
            Geschaeft::Nachfrage { .. } if self.hat(Marktplatz) => a.ort,
            _ => self.bauten[0].tuer(),
        };
        let mut g = Gelegenheit::neu(was, wer.id).bei(ort).drang(Drang::Bald);
        g.quelle = Some(a.id);
        g.namen = format!("{}|{daten}", wer.name);
        if was == POSTEN {
            g = g.drang(Drang::Jetzt).frist(((a.bis - self.zeit) as f32).clamp(60., HAENDLER_WARTET));
        }
        g.wege = self.anlass_wege(a).iter().enumerate().map(|(k, w)| zeichen(was, k, &w.preis, &w.folgen)).collect();
        Some(g)
    }
    /// The question about it that is on the table, if there is one.
    pub(crate) fn frage_zu(&mut self, quelle: u32) -> Option<Gelegenheit> {
        self.regie.wartet.retain(|g| g.quelle != Some(quelle));
        let i = self.regie.offen.iter().position(|g| g.quelle == Some(quelle))?;
        Some(self.regie.offen.remove(i))
    }
}
fn zeichen(was: Fall, k: usize, preis: &[Zug], folgen: &[Danach]) -> Weg {
    let mut w = Weg::default();
    for z in preis {
        match *z {
            Zug::Taler(n) if n < 0 => w.taler -= n,
            Zug::Taler(n) => w.folgen.push(Folge::Taler(n)),
            Zug::Ware(x, n) => w.folgen.push(Folge::Ware(x, n)),
            Zug::Kopf(_) => {}
        }
    }
    w.folgen.extend(folgen.iter().filter_map(|f| if let Danach::Laune(n) = f { Some(Folge::DankAllen(crate::anlass::LAUNE * *n as f32)) } else { None }));
    if was == SCHULD {
        w.folgen.push(Folge::Ruf([Ruf::Mild, Ruf::Gerecht, Ruf::Streng][k.min(2)]));
    }
    w
}
