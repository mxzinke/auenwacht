//! What a verdict on a quarrel leaves behind: at once a heart or a cloud over their heads, and some days later, once, it comes up again:
//! at the door of the collector, when the lord calls people up, at work, or between the two houses. It always says what it goes back to, and
//! there is a way out: help them the next time, see to what was behind it, or give a feast.
use crate::bauen::Art;
use crate::chronik::Danach;
use crate::faelle::Woran;
use crate::gelegenheit::{Fall, Gelegenheit};
use crate::leute::{Haltung, Mensch, Tun, Wirkung};
use crate::welt::Was;
use crate::{Ort, Ware, Welt};
use serde::{Deserialize, Serialize};

/// Days until it comes up by itself, if nobody has asked them for anything before; and until nobody speaks of it any more.
const VON_SELBST: u32 = 2;
/// And so many more, nobody knows how many.
const UNGEWISS: f32 = 3.;
/// Not every verdict has something like that. A judgement on an offence more often than one on a quarrel.
const KOMMT: [f32; 2] = [0.6, 0.85];
pub const VERJAEHRT: u32 = 7;
/// A verdict that moved a house less than this is nothing to remember.
const SPUERBAR: f32 = 0.1;
/// What a sulking house shows at the door this once.
const DREI_PFENNIGE: f32 = 0.3;
/// Real seconds a heart or a cloud hangs over a head.
const REGUNG: f64 = 16.;
/// A sulker sits so long over nothing.
const SITZT: f32 = 48.;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Wo {
    Tuer,
    Aufgebot,
    Arbeit,
    Familien,
}
/// Why it is forgotten.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Ausweg {
    Geholfen,
    Behoben,
    Fest,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Nachspiel {
    pub haus: u32,
    pub mensch: u32,
    /// The other house, and who of them was in it.
    pub andere: Option<(u32, u32)>,
    /// The names as the question had them.
    pub namen: String,
    /// Their own name. Whoever is just at something is not in the list of the people.
    #[serde(default)]
    pub name: String,
    pub was: Fall,
    pub froh: bool,
    pub woran: Option<Woran>,
    /// The day of the verdict, and how it has come up again.
    pub tag: u32,
    pub kam: Option<Wo>,
    /// Where it was about. There they come back to it.
    #[serde(default)]
    pub ort: Ort,
    /// They keep it to themselves; and the day on which it comes up by itself at the earliest.
    #[serde(default)]
    pub stumm: bool,
    #[serde(default)]
    pub ab: u32,
}
/// Over whose head a heart or a cloud hangs, and until when by `spielzeit`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Regung {
    pub mensch: u32,
    pub froh: bool,
    pub bis: f64,
}
fn tu(h: Haltung) -> Tun {
    Tun::Tu(h, crate::schritte::dauer(h), Wirkung::Nichts)
}
impl Welt {
    /// Whose heart is full right now, for all to see.
    pub fn regungen(&self) -> impl Iterator<Item = &Regung> {
        let jetzt = self.spielzeit();
        self.regie.regungen.iter().filter(move |r| r.bis > jetzt)
    }
    pub(crate) fn rege(&mut self, haus: u32, froh: bool) {
        let bis = self.spielzeit() + REGUNG;
        let wer: Vec<u32> = self.dorf().filter(|m| m.haushalt == haus && m.tot().is_none()).map(|m| m.id).collect();
        self.regie.regungen.retain(|r| r.bis > bis - REGUNG && !wer.contains(&r.mensch));
        self.regie.regungen.extend(wer.into_iter().map(|mensch| Regung { mensch, froh, bis }));
    }
    /// What this house still has in mind about a verdict of the lord.
    pub fn nachspiel(&self, haus: u32) -> Option<&Nachspiel> {
        self.regie.nachspiele.iter().find(|n| n.haus == haus && n.tag + VERJAEHRT > self.tag())
    }
    /// Right after the verdict.
    pub(crate) fn nachspiel_beginnt(&mut self, g: &Gelegenheit, wege: [f32; 2], folgt: bool) {
        if !matches!(g.was, Fall::Dorf(_) | Fall::Vergehen(_)) {
            return;
        }
        let haus = |w: &Self, id: Option<u32>| id.and_then(|i| w.wer(i)).map(|m| (m.haushalt, m.id));
        let beide = [haus(self, Some(g.mensch)), haus(self, g.zweiter)];
        let tag = self.tag();
        // One thing at most comes of it later: what the case itself has in store, the truth about the wrong one, or the house that took it harder.
        let vergehen = matches!(g.was, Fall::Vergehen(_));
        let folgt = folgt || vergehen && self.vergehen.irrtum.is_some();
        let laut = Some((wege[1].abs() > wege[0].abs()) as usize).filter(|_| !folgt && self.zufall.zahl() < KOMMT[vergehen as usize]);
        let ab = tag + VON_SELBST + (self.zufall.zahl() * UNGEWISS) as u32;
        for (k, wie) in wege.into_iter().enumerate() {
            let Some((haus, mensch)) = beide[k].filter(|_| wie.abs() >= SPUERBAR) else { continue };
            self.rege(haus, wie > 0.);
            self.regie.nachspiele.retain(|n| n.haus != haus);
            let andere = beide[1 - k].filter(|a| a.0 != haus);
            self.regie.nachspiele.push(Nachspiel {
                haus,
                mensch,
                andere,
                namen: g.namen.clone(),
                name: self.wer(mensch).map_or(String::new(), |m| m.name.clone()),
                was: g.was,
                froh: wie > 0.,
                woran: g.woran,
                tag,
                kam: None,
                ort: g.ort,
                stumm: laut != Some(k),
                ab,
            });
        }
    }
    /// It comes up again: said once, with what it goes back to.
    fn nachspiel_kommt(&mut self, haus: u32, wo: Wo) {
        let tag = self.tag();
        let Some(n) = self.regie.nachspiele.iter_mut().find(|n| n.haus == haus && !n.stumm && n.kam.is_none() && n.tag < tag) else { return };
        n.kam = Some(wo);
        let n = n.clone();
        let (er, ort) = self.nachspiel_wer(&n);
        self.rege(haus, n.froh);
        self.chronik_danach(|e| e.was == n.was && e.namen == n.namen, Danach::Wieder(wo, er.clone(), n.froh));
        let namen = format!("{er}|{}", n.namen);
        self.spricht(n.mensch, n.was, &namen, None, crate::vollzug::Sagt::Wieder(wo, n.froh));
        self.melde(Was::Nachspiel(n.was, wo, namen, n.froh), ort);
    }
    /// The collector may well stand at his own door.
    fn nachspiel_wer(&self, n: &Nachspiel) -> (String, Ort) {
        self.wer(n.mensch).map_or_else(|| (n.name.clone(), self.vor_der_tuer(n.haus)), |m| (m.name.clone(), m.ort))
    }
    fn nachspiel_offen(&self, haus: u32) -> Option<bool> {
        let tag = self.tag();
        // In a fight or a fire everybody has other things in mind.
        if self.regie_ruht() {
            return None;
        }
        self.regie.nachspiele.iter().find(|n| n.haus == haus && !n.stumm && n.kam.is_none() && n.tag < tag).map(|n| n.froh)
    }
    /// At the door: whoever was pleased shows all of it, and with the other one there are three pennies in the pot, this once.
    pub(crate) fn nachspiel_an_der_tuer(&mut self, haus: u32, zahlt: f32) -> f32 {
        let Some(froh) = self.nachspiel_offen(haus) else { return zahlt };
        self.nachspiel_kommt(haus, Wo::Tuer);
        if froh { 1. } else { zahlt.min(DREI_PFENNIGE) }
    }
    /// Whether they come when the lord calls, as long as they remember.
    pub(crate) fn nachspiel_wille(&self, haus: u32) -> Option<bool> {
        self.nachspiel(haus).map(|n| n.froh)
    }
    /// The lord has called people up, and these have come.
    pub(crate) fn nachspiel_aufgebot(&mut self, ids: &[u32]) {
        let da: Vec<u32> = ids.iter().filter_map(|&i| self.wer(i)).map(|m| m.haushalt).collect();
        let koennten: Vec<u32> = self.aufgebot().into_iter().filter_map(|i| self.wer(i)).map(|m| m.haushalt).collect();
        let dran = self.regie.nachspiele.iter().filter(|n| self.nachspiel_offen(n.haus).is_some());
        let wer = dran.filter(|n| if n.froh { da.contains(&n.haus) } else { !da.contains(&n.haus) && koennten.contains(&n.haus) }).map(|n| n.haus).next();
        if let Some(h) = wer {
            self.nachspiel_kommt(h, Wo::Aufgebot);
        }
    }
    /// Every hour: what is behind it may be gone, and if nobody has asked them for anything it comes up by itself.
    pub(crate) fn nachspiel_stunde(&mut self, h: u32) {
        let tag = self.tag();
        self.regie.nachspiele.retain(|n| n.tag + VERJAEHRT > tag);
        let behebbar = |w: Woran| matches!(w, Woran::Fehlt(_) | Woran::NurEins(_) | Woran::KeinDach | Woran::Voll | Woran::Knapp(..) | Woran::Hunger);
        let behoben: Vec<u32> = self
            .regie
            .nachspiele
            .iter()
            .filter(|n| !n.froh && n.tag < tag && n.woran.is_some_and(|w| behebbar(w) && !self.woran_gilt(w, n.haus, n.andere.map(|a| a.0))))
            .map(|n| n.haus)
            .collect();
        for h in behoben {
            self.nachspiel_vergessen(h, Ausweg::Behoben);
        }
        if !(8..18).contains(&h) || self.regie_ruht() {
            return;
        }
        // One a day is enough, and nobody can set the clock by it.
        let dran: Vec<Nachspiel> = self.regie.nachspiele.iter().filter(|n| !n.stumm && n.kam.is_none() && n.ab <= tag).cloned().collect();
        if dran.is_empty() || self.zufall.zahl() < 0.6 {
            return;
        }
        for mut n in dran {
            // Whoever has died since then has left it to the family, or it is over.
            if self.wer(n.mensch).is_none_or(|m| m.tot().is_some() || m.fort) {
                let Some(e) = self.erbe_im(n.haus, n.mensch) else { continue };
                self.regie.nachspiele.iter_mut().filter(|x| x.haus == n.haus).for_each(|x| x.mensch = e);
                let name = self.wer(e).map_or(String::new(), |m| m.name.clone());
                self.regie.nachspiele.iter_mut().filter(|x| x.haus == n.haus).for_each(|x| x.name = name.clone());
                n.mensch = e;
            }
            let frei = |w: &Self, id: u32| w.wer(id).is_some_and(|m| w.ansprechbar(m) && m.haltung != Haltung::Liegen);
            if !frei(self, n.mensch) {
                continue;
            }
            let bund = n.andere.map_or(0., |a| self.bund(n.haus, a.0));
            if let Some((_, z)) = n.andere.filter(|a| bund.abs() >= 0.2 && (bund > 0.) == n.froh && frei(self, a.1)) {
                self.familien_treffen(n.mensch, z, n.froh, n.ort);
                self.nachspiel_kommt(n.haus, Wo::Familien);
                return;
            }
            self.bei_der_arbeit(&n);
            self.nachspiel_kommt(n.haus, Wo::Arbeit);
            return;
        }
    }
    /// Where it was about, for all to see: a hug, or words and fists in the air, and each goes the other way.
    fn familien_treffen(&mut self, a: u32, b: u32, froh: bool, wo: Ort) {
        let (Some(x), Some(y)) = (self.wer(a).map(|m| m.ort), self.wer(b).map(|m| m.ort)) else { return };
        // Older saves do not know the place.
        let wo = if wo == [0.; 2] { [(x[0] + y[0]) / 2., (x[1] + y[1]) / 2.] } else { wo };
        let mitte = self.karte.nah_ort(wo).unwrap_or(x);
        let gegen = self.gegenueber(mitte, y);
        let tun = if froh { [Haltung::Winken, Haltung::Umarmen, Haltung::Lachen] } else { [Haltung::Rufen, Haltung::Zeigen, Haltung::Rufen] };
        let plan = |ich, er| vec![Tun::Geh(ich), Tun::Schau(er), tu(tun[0]), tu(tun[1]), tu(tun[2])];
        self.rufe(a, plan(mitte, gegen));
        self.rufe(b, plan(gegen, mitte));
    }
    /// The one sits down and lets the work be work. The other one carries an armful of wood to the lord.
    fn bei_der_arbeit(&mut self, n: &Nachspiel) {
        let Some((da, arbeit)) = self.wer(n.mensch).map(|m| (m.ort, m.arbeit)) else { return };
        if n.froh {
            let (ort, hin) = self.vor_der_burg(0.6);
            if self.rufe(n.mensch, vec![Tun::Geh(ort), Tun::Schau(hin), Tun::Tu(Haltung::Ablegen, 1.2, Wirkung::Fallen), tu(Haltung::Verbeugen), tu(Haltung::Winken)]) {
                self.mache(Ware::Brennholz, 1);
                if let Some(m) = self.leute.iter_mut().find(|m| m.id == n.mensch) {
                    m.traegt = Some((Ware::Brennholz, 1));
                }
            }
            return;
        }
        let platz = arbeit.and_then(|a| self.bau(a)).filter(|b| b.art != Art::Wachturm).map_or(da, |b| b.tuer());
        // Best of all where it was about, so that everybody knows what it is about.
        let platz = self.im_freien(if n.ort == [0.; 2] { platz } else { n.ort }, 0.9);
        self.rufe(n.mensch, vec![Tun::Geh(platz), tu(Haltung::Zeigen), tu(Haltung::Hinsetzen), Tun::Tu(Haltung::Sitzen, SITZT, Wirkung::Nichts), tu(Haltung::Aufstehen)]);
    }
    /// The grudge is off the table.
    pub(crate) fn nachspiel_vergessen(&mut self, haus: u32, wie: Ausweg) {
        let Some(i) = self.regie.nachspiele.iter().position(|n| n.haus == haus && !n.froh) else { return };
        let n = self.regie.nachspiele.remove(i);
        if let Some(h) = self.haushalte.iter_mut().find(|h| h.id == haus) {
            h.entscheidung(|h| h.dank = h.dank.max(0.));
        }
        if let Some((a, _)) = n.andere {
            let b = self.bund(haus, a);
            self.verbinde(haus, a, (-b).clamp(0., 0.3));
        }
        self.rege(haus, true);
        let (name, ort) = self.nachspiel_wer(&n);
        self.chronik_danach(|e| e.was == n.was && e.namen == n.namen, Danach::Vergessen(name.clone(), wie));
        self.melde(Was::Vergessen(n.was, name, wie), ort);
    }
    /// They have danced side by side. A feast of the lord makes up for everything, one that the calendar brings only for what has been said already.
    pub(crate) fn nachspiel_fest(&mut self, vom_herrn: bool) {
        let v: Vec<u32> = self.regie.nachspiele.iter().filter(|n| !n.froh && (vom_herrn || n.kam.is_some())).map(|n| n.haus).collect();
        v.into_iter().for_each(|h| self.nachspiel_vergessen(h, Ausweg::Fest));
    }
    /// Jumps, or raises a fist and goes off; two who are friends now fall into each other's arms.
    pub(crate) fn nach_dem_urteil(&mut self, g: &Gelegenheit, wege: [f32; 2], bund: f32) {
        let frei = |w: &Self, id: u32| w.wer(id).is_some_and(|m: &Mensch| w.nichts_vor(m));
        let arm = bund >= 0.2
            && g.zweiter.is_some_and(|z| frei(self, z) && frei(self, g.mensch) && self.wer(z).zip(self.wer(g.mensch)).is_some_and(|(a, b)| crate::abstand(a.ort, b.ort) < 6.));
        for (id, x) in [(Some(g.mensch), wege[0]), (g.zweiter, wege[1])] {
            let Some(id) = id.filter(|&id| frei(self, id)) else { continue };
            let mut p = vec![];
            if x > 0.05 {
                p.push(tu(Haltung::Jubeln));
            } else if x < -0.05 {
                p.extend([tu(Haltung::Rufen), tu(Haltung::Zeigen)]);
                p.extend(self.wer(id).map(|m| Tun::Geh(self.vor_der_tuer(m.haushalt))));
            } else {
                p.push(tu(Haltung::Verbeugen));
            }
            if arm && x > -0.05 {
                p.push(tu(Haltung::Umarmen));
            }
            self.rufe(id, p);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// A village in which the collector himself still has something to say about yesterday.
    fn groll() -> (Welt, Mensch) {
        let mut w = Welt::neu(3);
        w.ohne_vorfaelle = true;
        while w.tag() < 1 {
            w.schritt();
        }
        let m = w.dorf().find(|m| m.tauglich() && m.id != 0).unwrap().clone();
        let g = Gelegenheit::neu(Fall::Dorf(6), m.id);
        w.nachspiel_beginnt(&g, [-0.3, 0.], false);
        w.regie.nachspiele.iter_mut().for_each(|n| (n.stumm, n.tag) = (false, 0));
        w.dorfchronik.push(crate::chronik::Eintrag { tag: 0, was: g.was, weg: 0, namen: g.namen, koepfe: vec![], danach: vec![] });
        (w, m)
    }
    /// Whoever is just at something is not in the list of the people. It is said and written down all the same.
    #[test]
    fn der_eintreiber_steht_vor_der_eigenen_tuer() {
        let (mut w, m) = groll();
        let i = w.leute.iter().position(|x| x.id == m.id).unwrap();
        w.leute.remove(i);
        assert!(w.nachspiel_an_der_tuer(m.haushalt, 1.) <= DREI_PFENNIGE);
        assert_eq!(w.dorfchronik[0].danach, [Danach::Wieder(Wo::Tuer, m.name.clone(), false)]);
        assert!(w.sprueche().any(|s| s.mensch == m.id));
    }
    /// A good evening among neighbours does not make up for what the lord has done. His own help does.
    #[test]
    fn nur_eigene_hilfe_zaehlt() {
        let (mut w, m) = groll();
        w.danke(m.haushalt, 0.5);
        assert!(w.nachspiel(m.haushalt).is_some());
        w.geholfen(m.haushalt, 0.5);
        assert!(w.nachspiel(m.haushalt).is_none());
        assert!(matches!(w.dorfchronik[0].danach[..], [Danach::Vergessen(_, Ausweg::Geholfen)]));
    }
}
