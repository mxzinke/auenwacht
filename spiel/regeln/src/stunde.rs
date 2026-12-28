//! What happens in the first hour of a village that begins with a cart, whether anybody is being taught or not: two families
//! want the one house, somebody rustles at the cart in the second night, a stranger halts at the fire with an offer, the first
//! tower of the castle stands, and a neighbour sends word. Every one of these can be left alone: then only the chance is gone.
use crate::bauen::Art::*;
use crate::gruendung::Gruendung;
use crate::lagerstapel::{ZELT, von};
use crate::leute::{Haltung, Mensch, Tun, Wirkung};
use crate::vorfall::{Sache, Vorfall};
use crate::welt::{BEGINN, Was};
use crate::{Ort, Ware, Ware::*, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// So long it is the first hour.
pub const STUNDE: f64 = 3600.;
/// Wood alone carries the castle this far, see `Burg` in art.rs: then its first tower stands, and what is missing is stone.
pub const TURM: f32 = 0.5;
/// Where it stands, seen from the middle of the castle.
const TURMPLATZ: Ort = [-8.2, 7.6];
/// Stories by chance in this hour, besides those told here. Six are enough for one evening.
const GESCHICHTEN: u8 = 3;
/// Somebody waves so long, then there is work to do. The sign stays.
pub(crate) const WINKT: f64 = 55.;
/// What a trader puts down for our goods: one of these two.
const ANGEBOTE: [[Ware; 2]; 3] = [[Stein, Korn], [Stein, Salzfisch], [Werkzeug, Stein]];
/// What he takes is worth so much.
const TAUSCHWERT: i32 = 16;

/// The one house, and who of the two gets it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Hausfrage {
    pub haus: u32,
    /// The two households.
    pub paar: [u32; 2],
    pub(crate) wer: Option<u32>,
}
/// What was decided yesterday, to be seen this morning where it happened.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Tat {
    /// This family got the house, and that one sleeps in the tent beside it.
    Haus,
    Zelt,
    Wort,
    Gestohlen,
    Verjagt,
    Getauscht,
    Geholfen,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Stunde {
    haus: Option<Hausfrage>,
    /// Since when the first tower of the castle stands.
    turm: Option<f64>,
    dieb: bool,
    tausch: bool,
    bote: bool,
    geschichten: u8,
    taten: Vec<(u32, Tat, Ort)>,
}
impl Welt {
    /// The first hour of a village that began with a cart.
    pub fn erste_stunde(&self) -> bool {
        self.gruendung.is_some() && self.her(BEGINN) < STUNDE
    }
    fn erstes(&self) -> Option<&Stunde> {
        self.gruendung.as_ref().map(|g| &g.stunde)
    }
    fn erstes_mut(&mut self) -> Option<&mut Stunde> {
        self.gruendung.as_mut().map(|g| &mut g.stunde)
    }
    /// What was decided the day before and shows this morning.
    pub fn gestern(&self) -> Vec<(Tat, Ort)> {
        let (tag, h) = (self.tag(), self.stunde());
        let morgens = (5.5..10.).contains(&h);
        self.erstes().filter(|_| morgens).map_or(vec![], |s| s.taten.iter().filter(|t| t.0 + 1 == tag).map(|t| (t.1, t.2)).collect())
    }
    pub(crate) fn merke_entschieden(&mut self, was: Tat, ort: Ort) {
        // What happens after midnight belongs to the evening before.
        let tag = if self.stunde() < 5.5 { self.tag().saturating_sub(1) } else { self.tag() };
        if let Some(s) = self.erstes_mut() {
            s.taten.retain(|t| t.0 + 1 >= tag);
            s.taten.push((tag, was, ort));
        }
    }
    /// Once a second.
    pub(crate) fn stunde_sekunde(&mut self) {
        if self.gruendung.is_none() {
            return;
        }
        self.hausfrage_stellen();
        self.turm_steht();
        self.besuch();
    }

    // Who gets the house

    /// Two families want the same house, and nobody has said yet whose it is.
    pub fn hausfrage(&self) -> Option<Hausfrage> {
        let f = self.erstes()?.haus.filter(|f| f.wer.is_none())?;
        let ohne = |h: u32| self.haushalt(h).is_some_and(|h| h.haus.is_none() && !h.koffer);
        (self.bau(f.haus).is_some_and(|b| !b.abriss) && f.paar.iter().all(|&h| ohne(h))).then_some(f)
    }
    /// To whom this house was promised.
    pub(crate) fn vergeben_an(&self, haus: u32) -> Option<u32> {
        self.erstes()?.haus.filter(|f| f.haus == haus)?.wer
    }
    fn hausfrage_stellen(&mut self) {
        if !self.lagerplatz() || self.erstes().is_none_or(|s| s.haus.is_some_and(|f| self.bau(f.haus).is_some())) {
            return;
        }
        let Some(haus) = self.bauten.iter().find(|b| b.art == Wohnhaus && !b.fertig() && !b.abriss).map(|b| b.id) else { return };
        if self.haushalte.iter().any(|h| h.haus.is_some()) {
            return;
        }
        let mut ohne = self.haushalte.iter().filter(|h| !h.koffer && !self.nur_kinder(h.id)).map(|h| h.id);
        let (Some(a), Some(b)) = (ohne.next(), ohne.next()) else { return };
        drop(ohne);
        self.anlass();
        self.erstes_mut().unwrap().haus = Some(Hausfrage { haus, paar: [a, b], wer: None });
    }
    /// This family gets it. The other one is not angry, but it wants to be near: it moves its tent beside the house.
    pub(crate) fn vergib(&mut self, haushalt: u32) -> bool {
        let Some(f) = self.hausfrage().filter(|f| f.paar.contains(&haushalt)) else { return false };
        let andere = if f.paar[0] == haushalt { f.paar[1] } else { f.paar[0] };
        self.erstes_mut().unwrap().haus = Some(Hausfrage { wer: Some(haushalt), ..f });
        self.danke(haushalt, 0.5);
        let ort = self.bau(f.haus).map_or([0.; 2], |b| b.tuer());
        self.merke_entschieden(Tat::Haus, ort);
        if let Some(o) = self.zelt_neben(andere, f.haus) {
            self.merke_entschieden(Tat::Zelt, o);
        }
        true
    }
    /// A dry and level spot a few steps from the house, where a tent blocks nobody's way. If there is none, it stays where it is.
    fn zelt_neben(&mut self, haushalt: u32, haus: u32) -> Option<Ort> {
        let b = self.bau(haus)?;
        let mitte = b.ort;
        let gut = |o: Ort, d: f32| {
            let (mut tief, mut hoch) = (f32::MAX, f32::MIN);
            let frei = (0..49).all(|i| {
                let p = von((o, d), [((i % 7) as f32 / 6. - 0.5) * (ZELT[0] + 2.4), ((i / 7) as f32 / 6. - 0.5) * (ZELT[1] + 3.)]);
                let y = self.land.y(p);
                (tief, hoch) = (tief.min(y), hoch.max(y));
                self.land.feld(p).is_some()
                    && y > 0.5
                    && self.karte.frei(p)
                    && !self.land.ist_fels(p)
                    && !self.land.am_bach(p, 0.8)
                    && self.land.fest(p) == 0
                    && !self.im_lager(p)
                    && !self.bauten.iter().any(|b| !b.zeltlager && (b.drin(p, 1.4) || b.im_garten(p, 0.4)))
            });
            // Nobody lives before the gate of the castle that is to come.
            let burg = &self.bauten[0];
            frei && hoch - tief < 1.1 && !burg.drin(o, 5.) && !self.land.baeume.iter().any(|b| b.gefaellt.is_none() && abstand(b.ort, o) < 3.6)
        };
        let (ort, dreh) = (0..5)
            .flat_map(|r| (0..24).map(move |w| (9.5 + r as f32 * 1.6, w as f32 * std::f32::consts::TAU / 24.)))
            .map(|(r, w)| [mitte[0] + r * w.sin(), mitte[1] + r * w.cos()])
            .map(|o| (o, (mitte[0] - o[0]).atan2(mitte[1] - o[1])))
            .find(|&(o, d)| gut(o, d))?;
        self.gruendung.as_mut()?.umziehen(haushalt, (ort, dreh)).then(|| self.hof_geaendert())?;
        Some(ort)
    }

    /// What everybody lends a hand with first, as long as the player has not said otherwise: the one house, the saw that makes
    /// boards for all the others, the first food of our own, the roof for the second family, and from the third day on the tower.
    pub(crate) fn erst_dies(&self) -> Option<u32> {
        if !self.erste_stunde() || !self.lagerplatz() {
            return None;
        }
        let offen = |arten: &[crate::Art]| self.bauten.iter().find(|b| arten.contains(&b.art) && !b.fertig() && !b.abriss).map(|b| b.id);
        let haeuser = self.bauten.iter().filter(|b| b.art == Wohnhaus && b.fertig()).count();
        let turm = || self.burgbaustelle().filter(|_| self.tag() >= 2 && self.turm_seit().is_none()).map(|b| b.id);
        let wenn = |ja: bool, arten: &[crate::Art]| if ja { offen(arten) } else { None };
        wenn(haeuser == 0, &[Wohnhaus])
            .or_else(|| offen(&[Forsthuette, Holzfaeller, Saege]))
            // The field feeds nobody before autumn, the jetty does so the next day.
            .or_else(|| wenn(!self.hat(Fischer), &[Uferhaus, Fischer]))
            .or_else(|| wenn(!self.hat(Fischer) && !self.hat(Acker), &[Bauernhof, Acker]))
            .or_else(|| wenn(haeuser == 1, &[Wohnhaus]))
            .or_else(turm)
    }
    /// On the first evening they go on hammering until the first family has its roof.
    pub(crate) fn haus_am_abend(&self) -> Option<u32> {
        let abend = self.tag() == 0 && (17. ..22.5).contains(&self.stunde());
        self.erst_dies().filter(|&id| abend && self.bau(id).is_some_and(|b| b.art == Wohnhaus))
    }

    // The first tower

    /// The wooden tower of the castle: where it stands, and how far it is, 0 to 1. Gone once the castle itself stands.
    pub fn burgturm(&self) -> Option<(Ort, f32)> {
        self.erstes()?;
        let b = self.burgbaustelle()?;
        Some((b.welt(TURMPLATZ), (b.fortschritt / TURM).min(1.)))
    }
    /// It stands, and one sees far from up there.
    pub fn turm_seit(&self) -> Option<f64> {
        self.erstes()?.turm
    }
    fn turm_steht(&mut self) {
        let Some((ort, wie)) = self.burgturm() else { return };
        if wie < 0.998 || self.turm_seit().is_some() {
            return;
        }
        let jetzt = self.zeit;
        self.erstes_mut().unwrap().turm = Some(jetzt);
        self.anlass();
        self.melde(Was::Turm, ort);
        self.feste_feiern(crate::fest::Anlass::Turm);
        // The first one there points at what he has seen.
        let fuss = self.im_freien(ort, 3.4);
        let dort = self.fremder_rauch().unwrap_or([0., 0.]);
        if let Some(&id) = self.helfer(ort, &[]).first() {
            let tu = |h, d| Tun::Tu(h, d, Wirkung::Nichts);
            self.rufe(id, vec![Tun::Geh(fuss), Tun::Schau(dort), tu(Haltung::Staunen, 2.5), tu(Haltung::Zeigen, 3.26), tu(Haltung::Rufen, 1.6), tu(Haltung::Zeigen, 3.26)]);
        }
    }
    /// Smoke of a village that is not ours, seen from the tower: a spot far out, beyond the edge of the valley.
    pub fn fremder_rauch(&self) -> Option<Ort> {
        self.turm_seit()?;
        let burg = self.bauten[0].ort;
        let fern = self.land.gebiete.iter().filter(|g| !g.eigen).max_by(|a, b| abstand(a.mitte, burg).total_cmp(&abstand(b.mitte, burg)))?.mitte;
        let l = abstand(fern, burg).max(1.);
        Some([burg[0] + (fern[0] - burg[0]) / l * 260., burg[1] + (fern[1] - burg[1]) / l * 260.])
    }

    // Who comes by

    /// In the second night somebody comes for the cart. True once, at dusk.
    pub(crate) fn nacht_am_karren(&mut self) -> bool {
        let faellig = self.lagerplatz() && self.tag() >= 1 && self.erstes().is_some_and(|s| !s.dieb) && !self.ohne_vorfaelle;
        if faellig {
            self.erstes_mut().unwrap().dieb = true;
        }
        faellig
    }
    /// He has been here, whatever came of it.
    pub(crate) fn dieb_war_da(&self) -> bool {
        self.erstes().is_some_and(|s| s.dieb) && !self.leute.iter().any(|m| self.ist_dieb(m)) && self.vorhaben.is_none()
    }
    /// The trader at the fire on the third day, and the neighbour's messenger at the end of the hour.
    fn besuch(&mut self) {
        let (tag, h) = (self.tag(), self.stunde());
        if tag < 2 || self.ohne_vorfaelle || self.vorfall.is_some() || self.banden.iter().any(|b| b.lager.is_none()) || !(self.takt / 10).is_multiple_of(5) {
            return;
        }
        let Some(s) = self.erstes() else { return };
        let (tausch, bote) = (s.tausch, s.bote);
        if !tausch && self.lagerplatz() && (6.8..14.).contains(&h) {
            let kommt = self.beginne(Sache::Tausch);
            self.erstes_mut().unwrap().tausch = kommt;
        } else if !bote && self.her(BEGINN) > STUNDE - 420. && (8.2..14.).contains(&h) {
            let kommt = self.beginne(Sache::Nachbar);
            self.erstes_mut().unwrap().bote = kommt;
        }
    }
    pub(crate) fn haendler_war_da(&self) -> bool {
        self.erstes().is_some_and(|s| s.tausch) && self.vorfall.as_ref().is_none_or(|v| v.was != Sache::Tausch)
    }
    pub(crate) fn bote_war_da(&self) -> bool {
        self.erstes().is_some_and(|s| s.bote) && self.vorfall.as_ref().is_none_or(|v| v.was != Sache::Nachbar)
    }
    /// In the first hour only stories that go on another day, few of them, and none while somebody is due.
    pub(crate) fn passt_in_die_stunde(&self, s: Sache) -> bool {
        if !self.erste_stunde() {
            return true;
        }
        let Some(x) = self.erstes() else { return true };
        let geht_weiter = matches!(s, Sache::Klein(k) if crate::klein::KLEIN.iter().any(|x| x.nach.is_some_and(|n| n.0 == crate::klein::AB + k)));
        let (tag, h) = (self.tag(), self.stunde());
        let gleich = !x.tausch && tag == 2 && (5. ..14.).contains(&h) || !x.bote && self.her(BEGINN) > STUNDE - 600.;
        geht_weiter && x.geschichten < GESCHICHTEN && !gleich
    }
    pub(crate) fn zufall_erzaehlt(&mut self) {
        let jetzt = self.erste_stunde();
        if let Some(s) = self.erstes_mut().filter(|_| jetzt) {
            s.geschichten += 1;
        }
    }

    // The trader

    /// He wants what lies here in plenty, and has two things of which we may choose one.
    pub(crate) fn tauschangebot(&self) -> Option<((Ware, u16), u16)> {
        let (w, da) = [Brennholz, Stamm, Bretter, Fisch, Salzfisch, Kohl]
            .into_iter()
            .map(|w| (w, self.bestand(w)))
            .filter(|&(w, n)| n >= if w.essbar() { 10 } else { 5 })
            .max_by_key(|&(w, n)| n as i32 * w.wert() - if w.essbar() { 12 } else { 0 })?;
        let n = (TAUSCHWERT / w.wert()).clamp(2, da as i32 / 2) as u16;
        let hof = self.bauten.iter().any(|b| b.art == Bauernhof);
        let k = if self.essen_reicht() < 4. {
            1
        } else if hof {
            0
        } else {
            2
        };
        Some(((w, n), k))
    }
    /// What he gives for this answer.
    pub fn tauschware(&self, v: &Vorfall, k: u8) -> Option<(Ware, u16)> {
        let (w, n) = v.ware.filter(|_| v.was == Sache::Tausch && k < 2)?;
        let gibt = ANGEBOTE[v.zahl as usize % ANGEBOTE.len()][k as usize];
        Some((gibt, ((n as i32 * w.wert() + gibt.wert() / 2) / gibt.wert()).max(1) as u16))
    }
    /// Our goods lie on his cart: his lie beside it, as many as were paid for.
    pub(crate) fn getauscht(&mut self) {
        let Some(v) = self.vorfall.clone() else { return };
        let voll = v.ware.map_or(1, |w| w.1).max(1);
        if let Some((w, n)) = v.wahl.and_then(|k| self.tauschware(&v, k)) {
            let n = (n * v.gebracht.min(voll)).div_ceil(voll);
            if n > 0 {
                self.buch.rein[w as usize] += n as i64;
                self.lege_dazu([v.ort[0] + 1.2, v.ort[1] + 0.8], w, n);
                self.merke_entschieden(Tat::Getauscht, v.ort);
            }
        }
        let tu = |h, d| Tun::Tu(h, d, Wirkung::Nichts);
        self.rufe(v.mensch, vec![tu(Haltung::Verbeugen, 2.4), tu(Haltung::Winken, 2.45)]);
        self.ausgang(v.was, v.name, (v.gebracht >= voll) as i32, v.ort);
    }

    // Who waves

    /// Somebody stands where something is to be done and waves, for a while. Whoever carries something finishes that first.
    pub(crate) fn winker_plan(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        let Some((_, ort, blick)) = self.winkende().into_iter().find(|w| w.0 == m.id) else { return false };
        if m.traegt.is_some() || m.krank || !(6. ..20.5).contains(&self.stunde()) || self.alarm() {
            return false;
        }
        if abstand(m.ort, ort) > 0.8 {
            p.push_back(Tun::Geh(ort));
        }
        p.push_back(Tun::Schau(blick));
        let was = if self.zufall.zahl() < 0.6 { (Haltung::Winken, 2.45) } else { (Haltung::Stehen, 3.) };
        p.push_back(Tun::Tu(was.0, was.1, Wirkung::Nichts));
        true
    }
}
impl Gruendung {
    /// The tent of this family stands here from now on, and its old place is free for others.
    fn umziehen(&mut self, haushalt: u32, platz: (Ort, f32)) -> bool {
        let neu = self.plaetze.len() as u8;
        let Some(x) = self.belegt.iter_mut().find(|x| x.0 == haushalt) else { return false };
        x.1 = neu;
        self.plaetze.push(platz);
        true
    }
}

/// So long after the start, in real minutes at the plain pace: every step is a tenth of a second, however fast the night goes.
pub fn minuten(w: &Welt) -> f64 {
    (w.takt as f64 / 10. - BEGINN) / 60.
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::gruendung::Aufbruch;

    /// The tent beside the house shuts nobody in, neither those in it nor those in the house.
    #[test]
    fn neben_dem_haus_bleibt_ein_weg() {
        let mut daneben = 0;
        for saat in 0..30 {
            let mut w = Welt::gegruendet(saat, &Aufbruch::vorschlag(saat));
            let tor = w.bauten[0].welt([0., 26.]);
            let platz = (0..900)
                .map(|k| (k as f32 * 2.399, (k as f32).sqrt() * 1.6))
                .map(|(a, r)| [tor[0] + r * a.sin(), tor[1] + r * a.cos()])
                .find(|&o| w.pruefe(Wohnhaus, o, 0.4).is_ok());
            let haus = w.setze(Wohnhaus, platz.unwrap(), 0.4, None, false);
            for _ in 0..30 {
                w.schritt();
            }
            let f = w.hausfrage().unwrap();
            assert_eq!(f.haus, haus);
            let vorher = w.zelte();
            assert!(w.vergib(f.paar[0]));
            daneben += (w.zelte() != vorher) as u32;
            for _ in 0..10 {
                w.schritt();
            }
            let karren = w.lagergriff(Kohl).unwrap().0;
            let tuer = w.bau(haus).unwrap().tuer();
            for z in w.zelte() {
                let vor = w.zelteingang(z.haushalt).unwrap().0;
                for nach in [karren, tuer] {
                    let (a, b) = (w.karte.nah(vor).map(|k| w.land.ort(k)), w.karte.nah(nach).map(|k| w.land.ort(k)));
                    assert!(a.zip(b).is_some_and(|(a, b)| abstand(a, vor) < 1.5 && w.karte.suche(a, b).is_some()), "Saat {saat}: Vor dem Zelt von {} ist kein Weg", z.haushalt);
                }
            }
        }
        assert!(daneben >= 22, "Nur {daneben} von 30 Zelten finden Platz neben dem Haus");
    }
}
