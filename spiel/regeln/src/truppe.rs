//! What makes a guard more than a spear: orders in the middle of a fight, wounds, practice, armour. And what a night costs or brings.
use crate::bauen::Art::*;
use crate::ereignis::Ereignis;
use crate::kampf::{HIEB, SCHNEID, TREFFER};
use crate::leute::{Haltung, Mensch, Rolle, Tun, Wirkung};
use crate::welt::{Stelle, Was};
use crate::{Ort, Ware::*, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Below this a guard breaks away and limps home.
pub const WUND: f32 = 0.3;
/// Hours in bed until they are whole again.
pub const BETT: u8 = 24;
/// Afternoons at the straw man until nothing more is to be learnt there.
pub const GEUEBT: u8 = 4;
/// Robbers who are left in peace come so often each.
const GAENGE: u16 = 3;

/// What part of the thalers a robber gets hold of at the chest: a castle that has grown hides it better.
pub fn truhengriff(stufe: u8) -> f32 {
    0.25 - 0.03 * stufe as f32
}
/// A purse in the grass, until somebody finds it by daylight.
#[derive(Clone, Serialize, Deserialize)]
pub struct Beutel {
    pub id: u32,
    pub ort: Ort,
    pub taler: i32,
}
/// What the village does on the evening somebody has seen fires in the wood. One of them, and each costs something.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Vorsorge {
    /// Four take up pitchforks tonight and sleep long tomorrow.
    Mistgabeln,
    /// The dearest goods are carried into the castle, by hands that are missing elsewhere.
    Burg,
    /// Pots and lids at every window: some of them lose heart, and nobody gets any sleep.
    Topfdeckel,
}
fn tu(h: Haltung, t: f32) -> Tun {
    Tun::Tu(h, t, Wirkung::Nichts)
}

impl Welt {
    /// The place of a guard in the rack of the tower, from one.
    fn platz_im_gestell(&self, m: &Mensch) -> u16 {
        self.leute.iter().filter(|x| x.arbeit == m.arbeit && x.id < m.id).count() as u16 + 1
    }
    /// Has a spear, or fights with whatever comes to hand.
    pub fn bewaffnet(&self, m: &Mensch) -> bool {
        m.waffe || self.ist_freund(m) || self.turm_von(m).is_some_and(|b| self.platz_im_gestell(m) <= b.lager()[Waffen])
    }
    /// Helmet and mail: what lies in the rack beyond the spears.
    pub fn geruestet(&self, m: &Mensch) -> bool {
        self.turm_von(m).is_some_and(|b| b.lager()[Waffen] >= self.haende(b.id) as u16 + self.platz_im_gestell(m))
    }
    fn turm_von(&self, m: &Mensch) -> Option<&crate::Bau> {
        m.arbeit.and_then(|a| self.bau(a)).filter(|b| b.art == Wachturm)
    }
    /// How many weapons a tower asks for: a spear each, and armour each if the lord wants that.
    pub fn gestell_soll(&self, turm: &crate::Bau) -> u16 {
        self.haende(turm.id) as u16 * if turm.waffen { 2 } else { 1 }
    }
    pub(crate) fn treffsicher(&self, m: &Mensch) -> f32 {
        0.52 + 0.1 * m.geuebt as f32 / GEUEBT as f32 + 0.02 * m.siege.min(3) as f32
    }
    /// One of a pair lets go; the other gets a blow for nothing.
    pub(crate) fn loesen(&mut self, i: usize) {
        let Some(g) = self.leute[i].gegner.take() else { return };
        let m = &mut self.leute[i];
        (m.haltung, m.seit, m.loest) = (Haltung::Stehen, 0., 3.);
        let Some(j) = self.leute.iter().position(|x| x.id == g && x.tot().is_none()) else { return };
        let sitzt = self.zufall.zahl() < 0.5;
        let kraft = self.staerke(&self.leute[j]) * self.schutzhemd(&self.leute[i]);
        let ich = self.leute[i].id;
        let z = &mut self.leute[j];
        if z.gegner == Some(ich) {
            z.gegner = None;
            z.vorziehen(tu(Haltung::Schlag, HIEB));
            z.seit = 0.;
        }
        if sitzt {
            // It may hurt, but it never kills the one who runs.
            let m = &mut self.leute[i];
            m.gestreift(0.2 * kraft);
        }
    }
    /// What gets through helmet and mail.
    pub(crate) fn schutzhemd(&self, m: &Mensch) -> f32 {
        if self.geruestet(m) { 0.62 } else { 1. }
    }
    /// After a hit: whoever can still walk and is not surrounded breaks away.
    pub(crate) fn verwundet(&mut self, i: usize) {
        let m = &self.leute[i];
        if m.rolle == Rolle::Dorf && self.schonen && (WUND..crate::gefecht::BLUTET).contains(&m.leben()) && self.verschnaufen(i) {
            return;
        }
        let m = &self.leute[i];
        let nachbar = if let Rolle::Nachbar(h) = m.rolle { Some(h) } else { None };
        if m.rolle != Rolle::Dorf && nachbar.is_none() && !self.ist_freund(m) || m.leben() <= 0. || m.leben() >= WUND || m.hoch > 0.5 || m.tot().is_some() {
            return;
        }
        let (ort, gegner, name) = (m.ort, m.gegner, m.name.clone());
        // One who only stands by his comrade does not close the way.
        if self.gegner_fuer(m).filter(|f| Some(f.id) != gegner && f.gegner.is_none() && abstand(f.ort, ort) < 2.6).count() > 1 {
            return;
        }
        if let Some(g) = self.leute[i].gegner.take()
            && let Some(z) = self.leute.iter_mut().find(|x| x.id == g)
        {
            (z.gegner, z.haltung, z.seit) = (None, Haltung::Stehen, 0.);
            z.plan_abbrechen();
            z.pfad_verwerfen();
        }
        let mut m = std::mem::take(&mut self.leute[i]);
        self.verwerfen(&mut m);
        m.ins_bett();
        (m.loest, m.ziel, m.posten, m.miliz) = (6., None, None, 0);
        (m.haltung, m.schlag) = (Haltung::Stehen, 0.);
        let burg = nachbar.and_then(|h| self.herrschaft(h)).and_then(|h| h.dorf.bauten.first());
        if let Some(b) = burg.or_else(|| self.bau(self.heim(m.haushalt))) {
            m.einplanen([Tun::Renn(b.tuer()), Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(b.id))]);
        }
        self.leute[i] = m;
        if nachbar.is_some() {
            return;
        }
        self.melde(Was::Verwundet(name), ort);
    }
    /// Wounds close with the hours, in bed faster than on the feet.
    pub(crate) fn wunden_heilen(&mut self) {
        for m in self.leute.iter_mut().filter(|m| m.tot().is_none() && m.gegner.is_none()) {
            m.heilstunde();
        }
    }
    /// These guards go for exactly this one, whoever else is near.
    pub(crate) fn greife_an(&mut self, ids: &[u32], ziel: u32) -> bool {
        if !self.leute.iter().any(|f| f.id == ziel && f.tot().is_none() && matches!(f.rolle, Rolle::Raeuber(_))) {
            return false;
        }
        let mut wer = false;
        for i in 0..self.leute.len() {
            let m = &self.leute[i];
            if !ids.contains(&m.id) || !self.ist_wache(m) {
                continue;
            }
            wer = true;
            if self.leute[i].gegner == Some(ziel) {
                continue;
            }
            self.loesen(i);
            let m = &mut self.leute[i];
            (m.ziel, m.posten, m.marsch) = (Some(ziel), None, false);
            m.loest = m.loest.min(1.);
            self.neu_planen(i);
        }
        wer
    }
    /// Whatever they are at, they think again. Not on a ladder.
    pub(crate) fn neu_planen(&mut self, i: usize) {
        if self.leute[i].hoch > 0. {
            return;
        }
        let plan = self.leute[i].plan_abbrechen();
        self.merke(&plan, -1);
        self.leute[i].pfad_verwerfen();
        self.leute[i].drin = None;
    }
    /// Keeps after the one the lord has pointed at. Two may strike at the same man, one of them from the side.
    pub(crate) fn auf_ihn(&mut self, m: &mut Mensch, p: &mut VecDeque<Tun>) -> bool {
        let Some(id) = m.ziel else { return false };
        let Some((f, belegt)) = self.leute.iter().find(|x| x.id == id && x.tot().is_none() && !x.fort).map(|x| (x.ort, x.gegner.is_some())) else {
            m.ziel = None;
            return false;
        };
        if let Some(d) = self.leute.iter().find(|x| x.id == id && self.ist_dieb(x)) {
            return self.ihm_nach(m, d, p);
        }
        let d = abstand(m.ort, f);
        if self.schuetze(m) && (4.5..19.).contains(&d) && self.sicht(m.ort, f) {
            p.extend([Tun::Schau(f), Tun::Tu(Haltung::Schuss, crate::kampf::LOSLASSEN, Wirkung::Pfeil(id)), tu(Haltung::Schuss, 0.85), tu(Haltung::Stehen, 0.4)]);
            return true;
        }
        if belegt && d < 1.75 && self.schlagbahn(m.ort, f) {
            Self::von_der_seite(f, id, 0.8, p);
            return true;
        }
        let a = (m.ort[0] - f[0]).atan2(m.ort[1] - f[1]);
        let platz = (0..12)
            .map(|k| a + ((k + 1) / 2) as f32 * if k % 2 == 0 { 0.52 } else { -0.52 })
            .map(|w| [f[0] + 1.4 * w.sin(), f[1] + 1.4 * w.cos()])
            .find(|&q| self.karte.frei(q) && !self.land.im_weg(q, 0.25) && self.frei_fuer(m.id, q) && self.schlagbahn(q, f));
        p.push_back(Tun::Renn(platz.unwrap_or(f)));
        true
    }
    pub(crate) fn von_der_seite(f: Ort, id: u32, pause: f32, p: &mut VecDeque<Tun>) {
        p.extend([Tun::Schau(f), Tun::Tu(Haltung::Schlag, TREFFER, Wirkung::Stoss(id)), tu(Haltung::Schlag, HIEB - TREFFER), tu(Haltung::Stehen, pause)]);
    }
    /// The blade from the side has arrived.
    pub(crate) fn stoss(&mut self, m: &Mensch, ziel: u32) {
        let (kraft, wucht) = (self.staerke(m), self.wucht(m));
        let (treffer, glueck) = (self.zufall.zahl() < self.treffsicher(m) + 0.15, self.zufall.zahl());
        let Some(z) = self.leute.iter_mut().find(|x| x.id == ziel && x.tot().is_none() && abstand(x.ort, m.ort) < 2.1) else { return };
        if !treffer {
            return;
        }
        // In passing, and past a comrade's shoulder: half as hard as face to face, unless it is ordered.
        let halb = if m.ziel == Some(ziel) { 1. } else { 0.5 };
        if z.getroffen(SCHNEID * kraft * wucht * halb * (0.7 + 0.6 * glueck)) {
            self.sterben(ziel, crate::welt::Tod::Kampf);
        }
    }
    pub(crate) fn verfolgung_hoert(&mut self, e: &Ereignis) {
        let Ereignis::Ausgetragen { da, .. } = e else { return };
        for m in &mut self.leute {
            m.ziel = m.ziel.filter(|z| da.contains(z));
        }
    }
    /// While they run after somebody he runs too: look again where he is.
    pub(crate) fn hinterher(&mut self) {
        for i in 0..self.leute.len() {
            let m = &self.leute[i];
            let (Some(z), None, Some(Tun::Renn(o))) = (m.ziel, m.gegner, m.plan().front()) else { continue };
            if self.wer(z).is_none_or(|f| f.tot().is_some() || !self.ist_dieb(f) && abstand(f.ort, *o) > 2.2) {
                self.neu_planen(i);
            }
        }
    }

    // Loot

    /// Whether anybody has stood in the way of this band.
    pub(crate) fn ungestoert(&self, bande: u32) -> bool {
        self.banden.iter().any(|b| b.id == bande && !b.gegenwehr && !b.flieht && b.beute < b.koepfe * GAENGE) && !self.schont() && !(4.5..20.).contains(&self.stunde())
    }
    /// Puts the load down at the edge of the wood and goes back for more.
    pub(crate) fn beiseite(&mut self, m: &mut Mensch) {
        let Rolle::Raeuber(b) = m.rolle else { return };
        let Some((w, n)) = m.hergeben() else { return };
        if self.banden.iter().any(|x| x.id == b && self.rastbar(x.start)) {
            return self.zum_hort(m, b, w, n);
        }
        self.verbrauche(w, n);
        self.gestohlen(m.id, m.ort, w, n, true);
        if let Some(b) = self.banden.iter_mut().find(|x| x.id == b) {
            b.beute += 1;
        }
    }
    /// One of them knows where the lord keeps his chest.
    pub(crate) fn an_die_truhe(&self, m: &Mensch, b: &crate::kampf::Bande, p: &mut VecDeque<Tun>) -> bool {
        // Whoever plans is not in the list himself.
        let erster = self.leute.iter().all(|x| x.rolle != m.rolle || x.tot().is_some() || x.id >= m.id);
        // One chest a night: what two lots carry off together hurts too much.
        let leer = self.banden.iter().any(|x| x.id != b.id && x.lager.is_none() && !x.dieb && x.truhe != 0);
        if !erster || leer || b.truhe > 0 || b.koepfe < 4 || self.taler < 15 || self.schont() || self.vorsorge == Some(Vorsorge::Burg) {
            return false;
        }
        let burg = &self.bauten[0];
        p.extend([Tun::Geh(burg.tuer()), Tun::Schau(burg.ort), Tun::Tu(Haltung::Heben, 6., Wirkung::Truhe)]);
        true
    }
    pub(crate) fn truhe_auf(&mut self, m: &Mensch) {
        let Rolle::Raeuber(b) = m.rolle else { return };
        // The richer, the more; a castle that has grown hides it better.
        let n = (self.taler as f32 * truhengriff(self.bauten[0].stufe)) as i32;
        let Some(b) = self.banden.iter_mut().find(|x| x.id == b && x.truhe == 0) else { return };
        if n > 0 {
            (b.truhe, b.traeger) = (n, m.id);
            self.bucht(crate::kasse::Posten::Dank, -n);
            self.melde(Was::Truhe(n), self.bauten[0].tuer());
        }
    }
    /// What falls out of the belt of a robber: his purse, the lord's own thalers if he had them, and now and then a spear.
    pub(crate) fn beutel_hoert(&mut self, e: &Ereignis) {
        let Ereignis::Gestorben { mensch: m, ursprung, blick, .. } = e else { return };
        let Rolle::Raeuber(b) = m.rolle else { return };
        let mut taler = 3 + self.zufall.unter(4) as i32;
        if let Some(b) = self.banden.iter_mut().find(|x| x.id == b && x.traeger == m.id) {
            taler += std::mem::take(&mut b.truhe).max(0);
            // Nobody goes there twice.
            b.truhe = -1;
        }
        self.naechste += 1;
        // Beside the body, for his weapon falls to the other side. Where somebody can bend down for it, not behind a fence.
        let (s, c) = blick.sin_cos();
        let neben = |quer: f32, hin: f32| [ursprung[0] + quer * c - hin * s, ursprung[1] - quer * s - hin * c];
        let ort = [[0.95, 0.35], [0.95, 1.], [-1., 0.35], [-1., 1.], [0., -0.8]].map(|[q, h]| neben(q, h)).into_iter().find(|&o| self.karte.gut(o));
        let ort = ort.or_else(|| self.karte.nah_ort(m.ort)).unwrap_or(m.ort);
        self.beutel.push(Beutel { id: self.naechste, ort, taler });
        if m.id % 2 == 0 {
            self.buch.rein[Waffen as usize] += 1;
            let daneben = Some(neben(1., 1.6)).filter(|&o| self.karte.gut(o)).unwrap_or(m.ort);
            self.lege_dazu(daneben, Waffen, 1);
        }
    }
    /// By daylight somebody bends down for it.
    pub(crate) fn beutel_plan(&self, p: &mut VecDeque<Tun>) -> bool {
        for b in &self.beutel {
            let was = Wirkung::Beutel(b.id);
            if self.leute.iter().any(|n| n.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, w) if *w == was))) {
                continue;
            }
            // Fallen into a bed or against a trunk, it is still within reach from beside it.
            let ringsum = (0..16).map(|k| (0.6 + 0.4 * (k / 8) as f32, k as f32 * std::f32::consts::FRAC_PI_4)).map(|(r, a)| [b.ort[0] + r * a.sin(), b.ort[1] + r * a.cos()]);
            let nah = || self.karte.nah_ort(b.ort).filter(|&o| abstand(o, b.ort) < 6.);
            let Some(o) = std::iter::once(b.ort).chain(ringsum).find(|&o| self.karte.ohne_beet(o)).or_else(nah) else { continue };
            p.push_back(Tun::Geh(o));
            p.extend((o != b.ort).then_some(Tun::Schau(b.ort)));
            p.push_back(Tun::Tu(Haltung::Heben, 1.2, was));
            return true;
        }
        false
    }
    pub(crate) fn beutel_auf(&mut self, id: u32, ort: Ort) {
        let Some(k) = self.beutel.iter().position(|b| b.id == id) else { return };
        let b = self.beutel.remove(k);
        self.bucht(crate::kasse::Posten::Dank, b.taler);
        self.melde(Was::Beute(b.taler), ort);
    }
    /// The band is gone, one way or the other. The village remembers how it went.
    pub(crate) fn nach_dem_kampf(&mut self, gefallen: usize, gegenwehr: bool, beute: u16) {
        self.geschichte.wehrlos = if gegenwehr || beute == 0 { 0 } else { self.geschichte.wehrlos + 1 };
        if gefallen > 0 && beute == 0 {
            self.geschichte.sieg = self.tag();
        }
        let mut zerbrochen = vec![];
        for i in 0..self.leute.len() {
            let m = &mut self.leute[i];
            if std::mem::take(&mut m.gekaempft) && m.tot().is_none() && gefallen > 0 {
                m.siege = m.siege.saturating_add(1);
                zerbrochen.extend(m.arbeit);
            }
        }
        // Shafts splinter: the smith has something to do again.
        for turm in zerbrochen {
            if self.zufall.zahl() < 0.3
                && let Some(b) = self.bau_mut(turm).filter(|b| b.lager()[Waffen] > 0)
            {
                b.entnehmen(Waffen, 1);
                self.verbrauche(Waffen, 1);
            }
        }
        // A round for everybody on the next evening.
        if gefallen > 1
            && self.feier.is_none()
            && let Some(b) = self.bauten.iter_mut().find(|b| b.lager()[Bier] > 0)
        {
            b.entnehmen(Bier, 1);
            self.verbrauche(Bier, 1);
            self.feste_feiern(crate::fest::Anlass::Sieg);
        }
    }

    // The straw man

    /// Where one stands before the straw man of a tower, and where he is.
    pub fn strohmann(&self, turm: &crate::Bau) -> Option<[Ort; 2]> {
        let s = self.hof(turm).into_iter().find(|s| s.was == crate::hof::Zeug::Strohmann)?;
        Some([s.welt([0., 1.35]), s.ort])
    }
    /// Whoever still has something to learn today, and where he does it.
    pub(crate) fn will_ueben(&self, m: &Mensch) -> Option<[Ort; 2]> {
        let will = m.geuebt < GEUEBT && m.uebung != self.tag() + 1 && (14. ..17.).contains(&self.stunde()) && self.bewaffnet(m);
        self.turm_von(m).filter(|_| will).and_then(|b| self.strohmann(b))
    }
    /// In the afternoon, when nothing else is on, they poke at straw.
    pub(crate) fn ueben(&self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        let Some([vor, puppe]) = self.will_ueben(m) else { return false };
        if !self.frei_fuer(m.id, vor) || self.leute.iter().any(|x| x.id != m.id && x.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Uebung)))) {
            return false;
        }
        p.extend([Tun::Geh(vor), Tun::Schau(puppe)]);
        for k in 0..7 {
            p.extend([tu(Haltung::Schlag, HIEB), tu(Haltung::Stehen, if k == 3 { 2.2 } else { 0.7 })]);
        }
        p.push_back(Tun::Tu(Haltung::Stehen, 0.5, Wirkung::Uebung));
        true
    }

    // The evening before

    /// Whether the village can still get ready for tonight.
    pub fn vorsorge_moeglich(&self) -> bool {
        self.vorsorge.is_none()
            && self.vorhaben.as_ref().is_some_and(|v| v.koepfe > 0)
            && matches!(self.gehoertes().or(self.getuschel()).map(|g| &g.was), Some(crate::nacht::Klatsch::Raeuber(..)))
    }
    /// How tonight would probably end if the village did this now, from 0 to 1. Nothing where nobody would fight.
    pub fn aussicht_heute(&self, was: Vorsorge) -> Option<f32> {
        let v = self.vorhaben.as_ref()?;
        let wachen: Vec<f32> = self.dorf().filter(|m| self.ist_wache(m)).map(|m| self.staerke(m)).collect();
        let gabeln = if was == Vorsorge::Mistgabeln { self.mutige(4).len() } else { 0 };
        let (n, kraft) = ((wachen.len() + gabeln) as f32, wachen.iter().sum::<f32>() + gabeln as f32 * 0.45);
        let sie = if was == Vorsorge::Topfdeckel { self.nach_dem_laerm() } else { v.koepfe } as f32;
        (n > 0.).then(|| if self.feige(v.koepfe) && n >= 2. { 0.95 } else { n * kraft / (n * kraft + sie * sie * 0.62) })
    }
    /// So many still come when the whole village bangs its lids.
    pub fn nach_dem_laerm(&self) -> u16 {
        self.vorhaben.as_ref().map_or(0, |v| v.koepfe.saturating_sub(2).max(2).min(v.koepfe))
    }
    /// Whether tonight one of them would look for the chest.
    pub fn truhe_lockt(&self) -> bool {
        self.vorhaben.as_ref().is_some_and(|v| v.koepfe >= 4) && self.taler >= 15 && !self.schont()
    }
    /// Who would take up a pitchfork: so many who are grown, whole, not a guard already, the strongest names first.
    pub(crate) fn mutige(&self, wie_viele: usize) -> Vec<u32> {
        let mut v: Vec<_> = self
            .dorf()
            .filter(|m| m.id != 0 && m.tauglich() && !self.ist_wache(m) && m.fuhre == crate::leute::Fuhre::Hand && self.haushalt(m.haushalt).is_none_or(|h| !h.koffer()))
            .map(|m| (m.siege == 0, m.id.wrapping_mul(7919) % 1009, m.id))
            .collect();
        v.sort_unstable();
        v.into_iter().map(|x| x.2).take(wie_viele).collect()
    }
    pub(crate) fn vorsorgen(&mut self, was: Vorsorge) -> bool {
        if !self.vorsorge_moeglich() {
            return false;
        }
        let morgen = self.tag() + 1;
        match was {
            Vorsorge::Mistgabeln => {
                let ids = self.mutige(4);
                if ids.len() < 2 {
                    return false;
                }
                for m in self.leute.iter_mut().filter(|m| ids.contains(&m.id)) {
                    m.miliz = morgen;
                }
                self.verschlafen.extend(ids.into_iter().map(|i| (i, morgen)));
            }
            Vorsorge::Burg => {
                if !self.in_die_burg() {
                    return false;
                }
            }
            Vorsorge::Topfdeckel => {
                let n = self.nach_dem_laerm();
                if let Some(v) = &mut self.vorhaben {
                    v.koepfe = n;
                }
                let alle: Vec<u32> = self.dorf().filter(|m| m.tauglich()).map(|m| m.id).collect();
                self.verschlafen.extend(alle.into_iter().filter(|i| i % 2 == 0).map(|i| (i, morgen)));
            }
        }
        self.vorsorge = Some(was);
        true
    }
    /// Six pairs of hands, two ways each, the dearest first.
    fn in_die_burg(&mut self) -> bool {
        let burg = self.bauten[0].id;
        let traeger = self.mutige(6);
        let mut wer = false;
        for id in traeger {
            let Some(i) = self.leute.iter().position(|m| m.id == id && m.traegt().is_none() && m.drin.is_none() && m.hand.is_none()) else { continue };
            let mut m = std::mem::take(&mut self.leute[i]);
            self.verwerfen(&mut m);
            let mut p = VecDeque::new();
            for _ in 0..2 {
                let gut = self
                    .bauten
                    .iter()
                    .filter(|b| b.fertig() && !matches!(b.art, Wohnhaus | Burg | Wachturm | Marktplatz))
                    .flat_map(|b| b.lager().paare().map(move |(w, _)| (b, w)))
                    .filter(|(_, w)| !matches!(w, Stamm | Stein | Brennholz | Bretter | Korn))
                    .map(|(b, w)| (w.wert() * 100 - abstand(b.ort, m.ort) as i32, self.uebrig(b, w), b.id, b.tuer(), w))
                    .filter(|x| x.1 > 0)
                    .max_by_key(|x| (x.0, x.2));
                let Some((_, n, bau, tuer, w)) = gut else { break };
                let n = n.min(w.last());
                let mut hin = VecDeque::new();
                self.hole(&mut hin, Stelle::Bau(bau), tuer, w, n);
                self.bringe(&mut hin, burg, w, n);
                self.merke(&hin, 1);
                p.extend(hin);
            }
            wer |= !p.is_empty();
            m.neuer_plan(p);
            self.leute[i] = m;
        }
        wer
    }
    /// The forks go back to the dung.
    pub(crate) fn feierabend_miliz(&mut self) {
        self.vorsorge = None;
        // Whoever is after the loot at this hour goes on: the day has only begun.
        let jagd = self.verfolgung();
        for m in self.leute.iter_mut().filter(|m| !(jagd && m.posten.is_some())) {
            m.miliz = 0;
        }
    }
}
