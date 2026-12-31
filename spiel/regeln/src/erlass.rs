//! Orders can be revoked. A meal already served, a promise made at the gate
//! and the morning after a feast are independent of the current list.
use crate::{
    Art, Ort, TAG, Ware, Welt,
    bauen::Nein,
    leute::{Haltung as H, Mensch, Tun, Wirkung},
    winterlage::Ration,
};
use Erlass::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, Serialize, Deserialize)]
pub enum Erlass {
    Sperrstunde,
    KleineRationen,
    Freibier,
    Waffenuebung,
    OffenesTor,
    Steuerfrei,
}
impl Erlass {
    pub const ALLE: [Self; 6] = [Sperrstunde, KleineRationen, Freibier, Waffenuebung, OffenesTor, Steuerfrei];
    pub fn name(self) -> &'static str {
        match self {
            Sperrstunde => "Sperrstunde",
            KleineRationen => "Kleine Rationen",
            Freibier => "Freibier am Feiertag",
            Waffenuebung => "Waffenübung",
            OffenesTor => "Offenes Tor",
            Steuerfrei => "Steuerfreie Neubürger",
        }
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Erlasse {
    ab: [Option<f64>; 6],
    wechsel: Vec<f64>,
    haerte: f32,
    // Earlier saves keyed the promise by surname, but kept the household id in its value.
    #[serde(skip_serializing)]
    ankunft: BTreeMap<String, (u32, u32)>,
    frei_bis: BTreeMap<u32, u32>,
    bier: Option<u32>,
    frueh_zu: Option<u32>,
    neid: Option<u32>,
    uebung: Option<u32>,
    teilnehmer: Vec<u32>,
    ruf: Option<(Erlass, bool)>,
    ausrufer: Option<u32>,
    glocke: Option<(Ort, f32)>,
}
impl Erlasse {
    pub fn an(&self, e: Erlass) -> bool {
        self.ab[e as usize].is_some()
    }
    pub fn anzahl(&self) -> usize {
        self.ab.iter().flatten().count()
    }
    fn erlass_gilt(&self, e: Erlass, jetzt: f64) -> bool {
        self.ab[e as usize].is_some_and(|ab| jetzt >= ab)
    }
    pub fn steuerfrei(&self, h: &crate::Haushalt, tag: u32) -> bool {
        self.frei_bis.get(&h.id).is_some_and(|&bis| tag < bis)
    }
    pub(crate) fn laune(&self, h: &crate::Haushalt, tag: u32, zeit: f64) -> f32 {
        let mut n = 0.;
        if self.frueh_zu == Some(tag) || self.erlass_gilt(Sperrstunde, zeit) {
            n -= 0.075;
        }
        if self.bier == Some(tag) {
            n += 0.18;
        }
        if (self.neid == Some(tag) || self.erlass_gilt(Steuerfrei, zeit)) && !self.steuerfrei(h, tag) {
            n -= 0.055;
        }
        n
    }
}
impl Welt {
    pub fn erlassplaetze(&self) -> usize {
        2 + self.bauten[0].stufe.min(4) as usize
    }
    pub fn erlass_gilt(&self, e: Erlass) -> bool {
        self.erlasse.erlass_gilt(e, self.uhr())
    }
    pub fn wartezeit(&self, e: Erlass) -> u32 {
        self.erlasse.ab[e as usize].map_or(0, |t| ((t - self.uhr()) * 24. / TAG as f64).max(0.).ceil() as u32)
    }
    pub fn wankelmuetig(&self) -> bool {
        self.erlasse.wechsel.iter().filter(|&&t| self.uhr() - t < TAG as f64).count() >= 3
    }
    pub(crate) fn verkuende(&mut self, e: Erlass) -> Result<(), Nein> {
        let an = !self.erlasse.an(e);
        if an && self.erlasse.anzahl() >= self.erlassplaetze() {
            return Err(Nein::Voll);
        }
        let jetzt = self.uhr();
        let a = &mut self.erlasse;
        a.wechsel.retain(|t| jetzt - *t < TAG as f64);
        if a.wechsel.len() >= 6 {
            a.wechsel.remove(0);
        }
        a.wechsel.push(jetzt);
        let stunden = if e == KleineRationen { 8 } else { 1 } + 4 * a.wechsel.len().saturating_sub(2);
        a.ab[e as usize] = an.then_some(jetzt + stunden as f64 * TAG as f64 / 24.);
        a.ruf = Some((e, an));
        Ok(())
    }
    pub fn praegt(&mut self, haerte: f32) {
        if haerte.is_finite() {
            self.erlasse.haerte = (self.strenge() + 0.1 * haerte.clamp(-1., 1.)).clamp(-1., 1.);
        }
    }
    pub fn strenge(&self) -> f32 {
        self.erlasse.haerte
    }
    pub fn fuehrung(&self) -> f32 {
        let s = self.strenge();
        s.signum() * (s.abs() - 0.15).max(0.) / 0.85
    }
    fn platzart(&self, art: Art) -> Option<&crate::Bau> {
        self.bauten.iter().find(|b| b.art == art && b.fertig() && !b.abriss())
    }
    pub fn prangerplatz(&self) -> Option<Ort> {
        Some(self.platzart(Art::Pranger)?.welt([0., -0.18]))
    }
    pub fn vergehen_faktor(&self) -> f32 {
        (1. - 0.25 * self.fuehrung().max(0.)) * if self.erlass_gilt(Sperrstunde) { 0.52 } else { 1. }
    }
    pub fn diebesgefahr(&self) -> f32 {
        self.vergehen_faktor() * if self.erlass_gilt(OffenesTor) { 1.55 } else { 1. }
    }
    pub(crate) fn ausgebildet(&mut self, wer: u32) {
        if self.erlasse.teilnehmer.contains(&wer) {
            self.erlasse.uebung = Some(self.tag());
            self.erlasse.teilnehmer.clear();
        }
    }
    pub fn truppenmut(&self, zwang: f32) -> f32 {
        let uebt = self.erlasse.uebung.is_some_and(|t| self.tag() < t + 7);
        (if uebt { 0.09 } else { 0. }) + 0.06 * (-self.fuehrung()).max(0.) * (1. - zwang.clamp(0., 1.))
    }
    pub fn arbeitserlass(&self) -> f32 {
        let kater = self.erlasse.bier == self.tag().checked_sub(1) && self.tag() > 0 && self.stunde() < 12.;
        1. + 0.065 * self.fuehrung() - if kater { 0.16 } else { 0. }
    }
    pub fn ration(&self) -> Ration {
        self.ration_bei(self.winter.ordnung.ration)
    }
    pub(crate) fn ration_bei(&self, wunsch: Ration) -> Ration {
        match wunsch {
            Ration::Voll if self.erlass_gilt(KleineRationen) => Ration::Knapp,
            r => r,
        }
    }
    pub(crate) fn bisherige_familien(&mut self) {
        for (id, bis) in std::mem::take(&mut self.erlasse.ankunft).into_values() {
            let noch_da = self.haushalt(id).is_some();
            self.erlasse.frei_bis.entry(id).or_insert(if noch_da { bis } else { 0 });
        }
        for h in &self.haushalte {
            self.erlasse.frei_bis.entry(h.id).or_default();
        }
    }
    pub(crate) fn neu_am_tor(&mut self, id: u32) {
        let bis = if self.erlass_gilt(Steuerfrei) { self.tag() + 4 } else { 0 };
        if let std::collections::btree_map::Entry::Vacant(e) = self.erlasse.frei_bis.entry(id) {
            e.insert(bis);
            if bis > 0 {
                self.erlasse.neid = Some(self.tag());
            }
        }
    }
    pub(crate) fn steuerfreiheit_beenden(&mut self, id: u32) {
        // Keep the id after departure so coming back never starts another term.
        self.erlasse.frei_bis.insert(id, 0);
    }
    pub fn zuzug_extra(&self) -> usize {
        self.erlass_gilt(OffenesTor) as usize + self.erlass_gilt(Steuerfrei) as usize
    }
    pub(crate) fn schankausfall(&self) -> i32 {
        if self.erlass_gilt(Sperrstunde) && self.hat(Art::Taverne) { 15 } else { 0 }
    }
    pub fn sperrstunde(&self) -> bool {
        self.erlass_gilt(Sperrstunde) && !(5.5..19.).contains(&self.stunde())
    }
    pub(crate) fn gassen_leeren(&self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        if !self.sperrstunde() || self.alarm() || self.ist_wache(m) || m.traegt().is_some() || m.fuhre != crate::leute::Fuhre::Hand {
            return false;
        }
        self.heimwaerts(m, p);
        p.push_back(Tun::Tu(H::Liegen, 20., Wirkung::Nichts));
        true
    }
    pub fn sicher_am_platz(&self) -> bool {
        !self.alarm() && !self.bauten.iter().any(|b| b.brand() > 0.) && !self.sperrstunde()
    }
    fn platzhelfer(&self, o: Ort) -> std::vec::IntoIter<u32> {
        let mut ids = self.helfer(o, &[]);
        ids.retain(|&id| !self.ist_sammler(id));
        ids.into_iter()
    }
    fn versammlung(&self) -> Ort {
        self.platzart(Art::Marktplatz).map_or_else(|| self.vor_der_burg(0.).0, |b| b.welt([0., 5.]))
    }
    // The rope hangs to the right of the little market bell (zimmerei/fest).
    // Without a square the bell is set up for the proclamation beside the fire.
    fn rufglocke(&self) -> (Ort, f32) {
        if let Some(b) = self.platzart(Art::Marktplatz) {
            return (b.welt([7.8, -7.6]), b.dreh - 0.6);
        }
        let o = self.versammlung();
        let d = self.feuerstelle().map_or(0., |f| (o[0] - f.ort[0]).atan2(o[1] - f.ort[1]));
        (crate::lagerstapel::von((o, d), [-0.71, -0.75]), d)
    }
    pub fn kleine_glocke(&self) -> Option<(Ort, f32)> {
        self.erlasse.glocke.filter(|_| !self.hat(Art::Marktplatz) || self.hat(Art::Glockenturm) || self.hat(Art::Stadtkirche))
    }
    pub fn ausrufer(&self) -> Option<&Mensch> {
        self.wer(self.erlasse.ausrufer?).filter(|m| matches!(m.haltung, H::Laeuten | H::Rufen))
    }
    pub(crate) fn erlass_sekunde(&mut self) {
        if let Some(id) = self.erlasse.ausrufer
            && self.wer(id).is_none_or(|m| !m.plan().iter().any(|t| matches!(t, Tun::Tu(H::Rufen, _, Wirkung::Nichts))))
        {
            self.erlasse.ausrufer = None;
            self.erlasse.glocke = None;
        }
        if self.erlasse.ruf.is_none() && (self.erlasse.bier == Some(self.tag()) || !self.erlasse.an(Freibier) || self.feiert().is_none()) {
            return;
        }
        if !(6. ..21.).contains(&self.stunde()) || !self.sicher_am_platz() {
            return;
        }
        if let Some((e, an)) = self.erlasse.ruf {
            let glocke = self.rufglocke();
            let bei = |x, z| crate::lagerstapel::von(glocke, [x, z]);
            let o = bei(0.71, 0.84);
            let mut leute = self.platzhelfer(o);
            let Some(id) = leute.next() else { return };
            let gut = matches!(e, Freibier | OffenesTor) == an && !self.wankelmuetig();
            self.rufe(id, vec![Tun::Geh(o), Tun::Schau(bei(0.71, 0.42)), tu(H::Laeuten, 6.6), Tun::Schau(bei(0., 3.)), tu(H::Rufen, 9.)]);
            self.erlasse.glocke = Some(glocke);
            self.erlasse.ausrufer = Some(id);
            self.erlasse.ruf = None;
            for (i, id) in leute.take(3).enumerate() {
                self.rufe(
                    id,
                    vec![Tun::Geh(bei((i as f32 - 1.) * 1.35, 3.35)), Tun::Schau(o), tu(H::Staunen, 7.), tu(if gut { H::Jubeln } else { H::OhrenZu }, 4.), tu(H::Reden, 5.)],
                );
            }
        } else if self.erlass_gilt(Freibier)
            && let Some(o) = self.feiert().and_then(|f| f.dinge.iter().find(|a| a.da && matches!(a.was, crate::fest::Festding::Tisch | crate::fest::Festding::Bude)).map(|a| a.ort))
        {
            self.freibier(o);
        }
    }
    fn freibier(&mut self, o: Ort) {
        let tag = self.tag();
        if self.erlasse.bier == Some(tag) {
            return;
        }
        let n = self.haushalte.len().div_ceil(4).max(1) as u16;
        let mut fehlt = n;
        let mut quellen = vec![];
        for (i, b) in self.bauten.iter().enumerate().filter(|(_, b)| b.fertig() && !b.abriss()) {
            let k = self.uebrig(b, Ware::Bier).min(fehlt);
            if k > 0 {
                quellen.push((i, k));
                fehlt -= k;
            }
            if fehlt == 0 {
                break;
            }
        }
        if fehlt > 0 {
            return;
        }
        for (i, k) in quellen {
            self.bauten[i].entnehmen(Ware::Bier, k);
        }
        self.verbrauche(Ware::Bier, n);
        self.erlasse.bier = Some(tag);
        for (i, id) in self.platzhelfer(o).take(4).enumerate() {
            let a = i as f32 * 1.57;
            self.rufe(id, vec![Tun::Geh([o[0] + 1.65 * a.sin(), o[1] + 1.65 * a.cos()]), Tun::Schau(o), tu(H::Anstossen, 6.), tu(H::Trinken, 16.), tu(H::Lachen, 6.)]);
        }
    }
    pub(crate) fn erlass_stunde(&mut self, h: u32) {
        if h == 18 && self.erlass_gilt(Sperrstunde) {
            self.erlasse.frueh_zu = Some(self.tag());
        }
        if h == 6 {
            self.erlasse.teilnehmer.clear();
            let streng = self.hat(Art::Pranger) as i32;
            let gut = self.hat(Art::Garten) as i32 + self.hat(Art::Festplatz) as i32;
            self.praegt((streng as f32 - 0.75 * gut as f32).clamp(-1., 1.) - 0.5 * self.strenge());
        }
        if !matches!(h, 10 | 13 | 18) || !self.sicher_am_platz() || self.feiert().is_some() {
            return;
        }
        match h {
            10 if self.erlass_gilt(Waffenuebung) && self.erlasse.uebung.is_none_or(|t| self.tag() >= t + 7) => {
                let o = self.versammlung();
                let leute = self.platzhelfer(o);
                if leute.len() < 2 {
                    return;
                }
                let n = if leute.len() >= 4 { 4 } else { 2 };
                self.erlasse.teilnehmer = leute.as_slice()[..n].to_vec();
                for (i, id) in leute.take(n).enumerate() {
                    let x = o[0] + (i / 2) as f32 * 2.6;
                    let z = if i % 2 == 0 { -0.9 } else { 0.9 };
                    let mut p = vec![Tun::Geh([x, o[1] + z]), Tun::Schau([x, o[1] - z]), tu(H::Stehen, 6.)];
                    for j in 0..28 {
                        p.push(tu(if (i + j) % 2 == 0 { H::Schlag } else { H::Abwehr }, 2.4));
                    }
                    p.push(Tun::Tu(H::Stehen, 0.5, Wirkung::Uebung));
                    self.rufe(id, p);
                }
            }
            13 if self.jahreszeit() != 3 && !self.regnet() => {
                if let Some(b) = self.platzart(Art::Garten) {
                    let sitze = [-1.25, 1.25].map(|x| (b.welt([x, -1.45]), b.welt([x, 1.])));
                    for (id, (o, blick)) in self.platzhelfer(b.ort).zip(sitze) {
                        self.rufe(id, vec![Tun::Geh(o), Tun::Schau(blick), tu(H::Hinsetzen, 1.85), tu(H::Sitzen, 24.), tu(H::Aufstehen, 1.6)]);
                    }
                }
            }
            18 if !self.regnet() => {
                if let Some(b) = self.platzart(Art::Festplatz) {
                    let o = b.ort;
                    for (id, p) in self.platzhelfer(o).zip([-0.8, 0.8].map(|x| b.welt([x, 0.]))) {
                        self.rufe(id, vec![Tun::Geh(p), Tun::Schau(o), tu(H::Tanzen, 32.)]);
                    }
                }
            }
            _ => {}
        }
    }
}
fn tu(h: H, d: f32) -> Tun {
    Tun::Tu(h, d, Wirkung::Nichts)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alte_zusage_uebernimmt_die_kennung() {
        let w = Welt::neu(3);
        let id = w.haushalte[0].id;
        let mut stand: serde_json::Value = serde_json::from_str(&w.speichern()).unwrap();
        stand["erlasse"].as_object_mut().unwrap().remove("frei_bis");
        stand["erlasse"]["ankunft"] = serde_json::json!({"Früherer Name": [id, 3]});
        let w = Welt::laden(&stand.to_string()).unwrap();
        assert!(w.erlasse.steuerfrei(&w.haushalte[0], 2));
        assert!(!w.erlasse.steuerfrei(&w.haushalte[0], 3));
    }

    #[test]
    fn gleicher_name_neue_familie_und_echte_rueckkehr() {
        let mut w = Welt::neu(3);
        w.verkuende(Steuerfrei).unwrap();
        w.zeit += 60.;
        w.familie_kommt(4);
        let mut fort = w.haushalte.last().unwrap().clone();
        assert!(w.erlasse.steuerfrei(&fort, w.tag()));
        w.leute.retain(|m| m.haushalt != fort.id);
        w.weggezogen(fort.id);
        let mut w = Welt::laden(&w.speichern()).unwrap();
        w.familie_kommt(4);
        let tag = w.tag();
        let neu = w.haushalte.last_mut().unwrap();
        neu.name.clone_from(&fort.name);
        assert!(w.erlasse.steuerfrei(neu, tag));
        fort.name.push_str(" II");
        w.haushalte.push(fort.clone());
        w.neu_am_tor(fort.id);
        assert!(!w.erlasse.steuerfrei(&fort, w.tag()));
    }
}
