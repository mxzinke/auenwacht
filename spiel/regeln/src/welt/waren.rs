//! Goods: what is there, what is promised, where it goes.
use super::{Ding, Stelle, Welt};
use crate::bauen::{Art, Art::*, Bau, Weise};
use crate::ereignis::Ereignis;
use crate::leute::{Tun, Wirkung};
use crate::{Ort, WAREN, Ware, Ware::*, abstand};
use std::collections::VecDeque;

impl Welt {
    pub(crate) fn waffe_hoert(&mut self, e: &Ereignis) {
        use crate::leute::Rolle;
        match e {
            Ereignis::Gestorben { mensch: m, .. } if m.waffe => {
                // A spear in the grass belongs to whoever picks it up.
                self.buch.rein[Waffen as usize] += (m.rolle != Rolle::Dorf) as i64;
                self.lege_dazu(m.ort, Waffen, 1);
            }
            Ereignis::Fortgegangen { mensch: m } if m.waffe && m.rolle == Rolle::Dorf => self.verbrauche(Waffen, 1),
            _ => {}
        }
    }
    pub(crate) fn plan_hoert(&mut self, e: &Ereignis) {
        let (Ereignis::Gestorben { mensch, .. } | Ereignis::Fortgegangen { mensch }) = e else { return };
        self.merke(mensch.plan(), -1);
    }
    pub(crate) fn last_hoert(&mut self, e: &Ereignis) {
        match e {
            Ereignis::Gestorben { mensch: m, .. } => {
                if let Some((w, n)) = m.traegt() {
                    self.lege_dazu(m.ort, w, n);
                }
            }
            Ereignis::Fortgegangen { mensch: m } => {
                if let Some((w, n)) = m.traegt() {
                    self.verbrauche(w, n);
                }
            }
            _ => {}
        }
    }
    // Goods
    pub(crate) fn mache(&mut self, w: Ware, n: u16) {
        self.buch.rein[w as usize] += n as i64;
        self.geschichte.gemacht[w as usize] += n as u32;
    }
    pub(crate) fn verbrauche(&mut self, w: Ware, n: u16) {
        self.buch.raus[w as usize] += n as i64;
    }
    /// Every load that exists right now, wherever it is.
    pub fn alles(&self) -> [i64; WAREN] {
        let mut s = [0i64; WAREN];
        for b in &self.bauten {
            for (fach, n) in s.iter_mut().zip(b.lager().0) {
                *fach += n as i64;
            }
        }
        for m in &self.leute {
            if let Some((w, n)) = m.traegt() {
                s[w as usize] += n as i64;
            }
            // What the others carry is in their book, not in ours.
            s[Waffen as usize] += (m.waffe && m.rolle == crate::leute::Rolle::Dorf) as i64;
        }
        for d in &self.dinge {
            s[d.ware as usize] += d.menge as i64;
        }
        for b in &self.banden {
            for (fach, n) in s.iter_mut().zip(b.hort.0) {
                *fach += n as i64;
            }
        }
        s
    }
    /// Nothing is conjured: what is there is what came in less what was used.
    pub fn bilanz(&self) -> Result<(), String> {
        let da = self.alles();
        for w in Ware::ALLE {
            let i = w as usize;
            if da[i] != self.buch.rein[i] - self.buch.raus[i] {
                return Err(format!("{}: {} da, {} erwartet", w.name(), da[i], self.buch.rein[i] - self.buch.raus[i]));
            }
        }
        Ok(())
    }
    /// Remembers which goods a plan will fetch and bring.
    pub(crate) fn merke(&mut self, plan: &VecDeque<Tun>, wie: i32) {
        for t in plan {
            self.merke_eins(t, wie);
        }
    }
    pub(crate) fn merke_eins(&mut self, t: &Tun, wie: i32) {
        let Tun::Tu(_, _, w) = t else { return };
        let (bei, ware, n, rein) = match *w {
            Wirkung::Nimm(s, w, n) => (s, w, n, false),
            Wirkung::Gib(s, w, n) => (s, w, n, true),
            _ => return,
        };
        let dazu = |alt: &mut u16| *alt = (*alt as i32 + wie * n as i32).max(0) as u16;
        match bei {
            Stelle::Bau(id) => {
                let v = self.verplant.entry(id).or_default();
                dazu(if rein { &mut v.1[ware] } else { &mut v.0[ware] });
            }
            Stelle::Ding(id) => {
                if let Some(d) = self.dinge.iter_mut().find(|d| d.id == id) {
                    dazu(&mut d.verplant);
                }
            }
        }
    }
    /// What nobody has laid claim to yet.
    pub(crate) fn uebrig(&self, b: &Bau, w: Ware) -> u16 {
        b.lager()[w].saturating_sub(self.verplant.get(&b.id).map_or(0, |v| v.0[w]))
    }
    /// What is on its way there.
    pub fn kommt(&self, id: u32, w: Ware) -> u16 {
        self.verplant.get(&id).map_or(0, |v| v.1[w])
    }
    pub(crate) fn kommt_alles(&self, id: u32) -> u16 {
        self.verplant.get(&id).map_or(0, |v| v.1.summe())
    }
    /// Two trunks lie at the block then, one for each axe, and nobody clears the second away again.
    pub(crate) fn holz_knapp(&self) -> bool {
        self.jahreszeit() >= 2 && self.bestand(Brennholz) < self.holz_reicht()
    }
    /// May this good be taken out of this house by anybody?
    pub(crate) fn abgabe(&self, b: &Bau, w: Ware) -> bool {
        if b.abriss() {
            return true;
        }
        if !b.fertig() || b.art == Taverne || b.art == Wohnhaus && self.bewohnt(b.id) {
            return false;
        }
        match b.art {
            // The post for the hole in the gate stays there.
            Mauer | Tor | Eckturm => b.wehr.as_ref().is_none_or(|w| w.schaden <= 0.),
            Wachturm if w == Waffen => b.betrieb == crate::bauen::Betrieb::Steht,
            // What lies on a stall is sold there, not cleared back into the store.
            Marktplatz => !self.fuer_den_markt(w) && !self.staende.iter().any(|s| s.ware == w),
            Holzfaeller => {
                w == Brennholz
                    || w == Stamm
                        && (b.betrieb == crate::bauen::Betrieb::Steht
                            || b.lager()[Stamm] > 1 && (b.lager()[Stamm] > 2 || !self.holz_knapp())
                            || self.bestand(Brennholz) >= self.ziel(Brennholz))
            }
            Braukeller if w == Hopfen => b.betrieb == crate::bauen::Betrieb::Steht,
            Schmiede => matches!(w, Werkzeug | Waffen),
            // The guests' supper.
            Gaestehaus => !crate::gasthaus::SPEISE.contains(&w),
            _ => match b.art.weise() {
                Weise::Werk(_, ein, _) => !ein.iter().any(|p| p.0 == w),
                _ => true,
            },
        }
    }
    /// The nearest place that has the good and may give it away.
    pub(crate) fn quelle(&self, von: Ort, w: Ware, n: u16, ausser: Option<u32>) -> Option<(Stelle, Ort, u16)> {
        // The one bolt of cloth for the market cross is not cut into shirts first.
        if matches!(w, Ware::Tuch | Ware::Eisen) {
            // The church takes a year: the smith cannot wait that long for his iron.
            let kirche = self.kirche().filter(|_| w == Ware::Eisen && self.bestand(Ware::Werkzeug) < 3).map_or(0, |b| b.fehlt(w).saturating_sub(self.kommt(b.id, w)));
            let am_bau = self.am_bau_fehlt(w).saturating_sub(kirche) as u32;
            if am_bau > 0 && self.bestand(w) <= am_bau && ausser.and_then(|id| self.bau(id)).is_none_or(|b| b.fertig()) {
                return None;
            }
        }
        let bauten =
            self.bauten.iter().filter(|b| b.lager()[w] >= n && Some(b.id) != ausser && self.abgabe(b, w)).map(|b| (Stelle::Bau(b.id), self.griff(b, w).0, self.uebrig(b, w)));
        let dinge = self.dinge.iter().filter(|d| d.ware == w && self.karte.greifbar(d.ort)).map(|d| (Stelle::Ding(d.id), d.ort, d.menge.saturating_sub(d.verplant)));
        bauten.chain(dinge).filter(|q| q.2 >= n).min_by(|a, b| abstand(a.1, von).total_cmp(&abstand(b.1, von)))
    }
    /// Could this house have a piece of it fetched right now?
    pub fn zu_haben(&self, w: Ware, fuer: u32) -> bool {
        self.bau(fuer).is_some_and(|b| self.quelle(b.ort, w, 1, Some(fuer)).is_some())
    }
    /// The nearest store with room.
    pub(crate) fn senke(&self, von: Ort, w: Ware, n: u16) -> Option<(u32, Ort)> {
        self.bauten
            .iter()
            .filter(|b| b.fertig() && b.art.lager() && b.frei() >= n + self.kommt_alles(b.id))
            .map(|b| {
                // The cellar keeps food cool and is asked for it first.
                let naeher = if b.art == Keller {
                    // Boards need no cool place: they go there only when nothing else is near.
                    if w.essbar() { 0.3 } else { 3. }
                } else if b.art == Burg {
                    1.35
                } else {
                    1.
                };
                (b.id, b.tuer(), abstand(b.tuer(), von) * naeher)
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|p| (p.0, p.1))
    }
    /// Goods lie where one gets at them: not in the water nor under a house, except at a workplace one enters. A sheaf stays in the corn.
    pub(crate) fn legeplatz(&self, ort: Ort) -> Ort {
        // A stage that is not built yet is nothing but water.
        let traegt = |b: &Bau| b.art == Acker || b.art.begehbar() && (b.art != Art::Fischer || b.fertig());
        if self.bauten.iter().any(|b| traegt(b) && b.drin(ort, 1.)) {
            return ort;
        }
        // One walks along the wet bank and over the ice, but what lies there is in the water by and by.
        let gut = |o: &Ort| self.karte.frei(*o) && !self.land.nass(*o);
        if gut(&ort) {
            return ort;
        }
        let nah = self.karte.nah_ort(ort).unwrap_or(ort);
        // On this side of walls and fences, a few steps up the bank.
        let rings =
            (1..=16).flat_map(|r| (0..16).map(move |k| (r as f32 * 0.5, k as f32 * std::f32::consts::TAU / 16.))).map(|(r, w)| [nah[0] + r * w.sin(), nah[1] + r * w.cos()]);
        std::iter::once(nah).chain(rings).find(|o| gut(o) && self.karte.sieht(nah, *o)).unwrap_or(nah)
    }
    pub(crate) fn lege_hin(&mut self, ort: Ort, ware: Ware, menge: u16) {
        let ort = self.legeplatz(ort);
        self.naechste += 1;
        let dreh = self.zufall.zwischen(0., 6.28);
        self.dinge.push(Ding { id: self.naechste, ort, dreh, ware, menge, seit: self.zeit, holz: 0, hoch: 0., verplant: 0 });
    }
    /// Set down where something may lie already: the same goes onto one heap, other things stand beside it, not inside.
    pub(crate) fn lege_dazu(&mut self, ort: Ort, ware: Ware, menge: u16) {
        let ort = self.legeplatz(ort);
        if ware == Ware::Stamm {
            return self.lege_hin(ort, ware, menge);
        }
        if let Some(d) = self.dinge.iter_mut().find(|d| d.ware == ware && d.hoch == 0. && abstand(d.ort, ort) < 1.5 && self.karte.sieht(ort, d.ort)) {
            d.menge += menge;
            return;
        }
        let rings = (2..5).flat_map(|r| (0..8).map(move |k| (r as f32 * 0.5, k as f32 * std::f32::consts::FRAC_PI_4))).map(|(r, w)| [ort[0] + r * w.sin(), ort[1] + r * w.cos()]);
        let platz = |o: &Ort| self.dinge.iter().all(|d| abstand(d.ort, *o) > 0.95);
        let neben = |o: &Ort| self.karte.frei(*o) && !self.land.nass(*o) && self.karte.sieht(ort, *o);
        let ort = if platz(&ort) { ort } else { rings.into_iter().find(|o| platz(o) && neben(o)).unwrap_or(ort) };
        self.lege_hin(ort, ware, menge);
    }
}

/// A trunk felled on the bank comes to lie on dry ground, not in the brook once the ice has gone.
#[test]
fn abgelegtes_liegt_im_trockenen() {
    let w = Welt::neu(4);
    let (mut ufer, mut nass) = (0, vec![]);
    for k in 0..62_500 {
        let o = [(k % 250) as f32 * 0.9 - 112., (k / 250) as f32 * 0.9 - 112.];
        if w.land.nass(o) && w.karte.frei(o) {
            ufer += 1;
            let da = w.legeplatz(o);
            if w.land.nass(da) {
                nass.push((o, da));
            }
        }
    }
    assert!(ufer > 10 && nass.is_empty(), "{ufer} Orte am Ufer, im Wasser {}: {nass:?}", nass.len());
}
/// What is unloaded piece by piece at a place becomes one heap a kind, and no heap stands in another.
#[test]
fn abgelegtes_liegt_nicht_ineinander() {
    let mut w = Welt::neu(4);
    let ort = w.bauten[0].tuer();
    for k in 0..60 {
        w.lege_dazu(ort, [Ware::Kohl, Ware::Waffen, Ware::Salz, Ware::Brot][k % 4], 1);
    }
    let da: Vec<_> = w.dinge.iter().filter(|d| abstand(d.ort, ort) < 5. && d.menge == 15).map(|d| d.ort).collect();
    assert_eq!(da.len(), 4, "{da:?}");
    assert!((0..4).all(|i| (0..i).all(|k| abstand(da[i], da[k]) > 0.9)), "{da:?}");
}
/// A house goes up over a lost sword: it lies beside the wall then, where somebody finds it.
#[test]
fn unter_keinem_haus_liegt_ware() {
    let mut w = Welt::neu(4);
    let ort = w.bauten.iter().find(|b| b.art == Burg).unwrap().welt([0., 30.]);
    let ort = w.karte.nah_ort(ort).unwrap();
    w.lege_hin(ort, Ware::Waffen, 1);
    let id = w.setze(Wohnhaus, ort, 0., None, true);
    w.hof_geaendert();
    w.karte_pruefen();
    let da = w.dinge.last().unwrap().ort;
    assert!(!w.bau(id).unwrap().drin(da, 0.) && w.karte.frei(da), "{ort:?} -> {da:?}");
}
