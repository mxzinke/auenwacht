//! The gate of another lord. It shuts when we come for him, four of ours take a trunk to it, and behind it waits in the yard whoever still
//! stands. Without a wall there is none of this.
use super::rotte::{Auftrag, Rotte, Stand, Truppenart};
use super::{Platz, Seite};
use crate::bauen::{Art, Bau};
use crate::leute::{Mensch, Rolle};
use crate::rammzug::Ramme;
use crate::ring::Torzu;
use crate::{Ort, Welt, abstand};

/// From the wall one sees them coming this far off.
pub(super) const VOR_DER_BURG: f32 = 82.;
/// With one of ours this near the leaves are shut, whoever is still outside.
const DICHT: f32 = 14.;
/// So far they wait for those of theirs who come running.
const HEIM: f32 = 40.;
/// Seconds until it is shut, and until it is open again.
const ZU: f32 = 2.6;
const AUF: f32 = 2.2;
/// Where the others stand while four swing the trunk: beside its way, and out of its swing.
const DANEBEN: Ort = [6., 9.5];

/// Is this within the line of the wall?
fn im_ring(b: &Bau, platz: &Platz, o: Ort) -> bool {
    let Some(burg) = b.burg.filter(|_| abstand(o, platz.ort) < 16.) else { return false };
    let p = platz.lokal(o);
    let u = burg.plan.umriss();
    (0..u.len())
        .filter(|&i| {
            let (a, b) = (u[i], u[(i + 1) % u.len()]);
            (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
        })
        .count()
        % 2
        == 1
}
/// Under the arch nobody is in yet.
fn im_bogen(b: &Bau, platz: &Platz, o: Ort) -> bool {
    let Some(burg) = b.burg else { return false };
    let (p, q) = (platz.lokal(o), burg.plan.umriss()[0]);
    p[0].abs() < q[0] + 0.3 && (p[1] - q[1]).abs() < 1.
}
pub(super) fn zu(tor: &Bau) -> bool {
    tor.haelt() && tor.wehr.as_ref().is_some_and(|w| w.offen < 0.5)
}
impl Welt {
    /// The gate of this lord, if he has a wall.
    pub fn burgtor(&self, nr: u8) -> Option<&Bau> {
        self.herrschaft(nr)?.dorf.bauten.iter().find(|b| b.art == Art::Tor)
    }
    /// This gate, ours or that of another lord.
    pub fn tor(&self, id: u32) -> Option<&Bau> {
        self.bau(id).or_else(|| self.fremder_bau(id).map(|b| b.1))
    }
    /// The gates of the other lords.
    pub fn burgtore(&self) -> impl Iterator<Item = &Bau> {
        self.herrschaften.liste.iter().flat_map(|h| &h.dorf.bauten).filter(|b| b.art == Art::Tor)
    }
    /// Within the wall of this lord.
    pub fn in_der_burg(&self, nr: u8, o: Ort) -> bool {
        self.burgtor(nr).is_some() && self.herrschaft(nr).is_some_and(|h| im_ring(&h.dorf.bauten[0], &h.platz, o))
    }
    /// The gate is shut, and he is on the wrong side of it.
    pub(super) fn ausgesperrt(&self, nr: u8, o: Ort) -> bool {
        self.burgtor(nr).is_some_and(zu) && !self.in_der_burg(nr, o)
    }
    /// A shut gate stands between these two: they are nothing to each other for now.
    pub(super) fn getrennt(&self, a: Ort, b: Ort) -> bool {
        self.herrschaften.liste.iter().any(|h| {
            abstand(a, h.platz.ort).min(abstand(b, h.platz.ort)) < 16.
                && self.burgtor(h.nr).is_some_and(zu)
                && im_ring(&h.dorf.bauten[0], &h.platz, a) != im_ring(&h.dorf.bauten[0], &h.platz, b)
        })
    }
    /// This Rotte of ours has come for the lord himself or his men, not for his barn.
    pub(super) fn will_hinein(&self, r: &Rotte, nr: u8) -> bool {
        r.seite == Seite::Wir
            && r.stand != Stand::Flieht
            && matches!(r.auftrag, Auftrag::Belagern(_) | Auftrag::Angreifen(_))
            && self.gegen(r.auftrag) == Some(nr)
            && self.im_raub(r.id).is_none()
    }
    /// Ours are before this castle or in it already.
    pub(super) fn belagert(&self, nr: u8) -> bool {
        let Some(tor) = self.burgtor(nr).filter(|_| self.feindlich(nr)) else { return false };
        let ort = self.herrschaften.liste[nr as usize].platz.ort;
        let nah = |r: &&Rotte| r.im_dienst() && (self.will_hinein(r, nr) || !tor.haelt() && r.auftrag != Auftrag::Zurueck) && abstand(self.rottenmitte(r), ort) < VOR_DER_BURG;
        self.unsere_rotten().any(|r| nah(&r))
    }
    /// The gate that is in the way of what this Rotte has been told.
    pub(super) fn tor_im_weg(&self, r: &Rotte) -> Option<&Bau> {
        let nr = self.gegen(r.auftrag).filter(|&nr| self.will_hinein(r, nr))?;
        let tor = self.burgtor(nr).filter(|t| zu(t))?;
        let drin = match r.auftrag {
            Auftrag::Angreifen(z) => self.wer(z).is_some_and(|m| self.in_der_burg(nr, m.ort)),
            _ => true,
        };
        drin.then_some(tor)
    }
    /// Their gate lies in splinters: from here on it is about the yard.
    pub(super) fn tor_gebrochen(&self, r: &Rotte) -> bool {
        self.gegen(r.auftrag).is_some_and(|nr| self.will_hinein(r, nr) && self.burgtor(nr).is_some_and(|t| !t.haelt()))
    }
    /// Beside the trunk, one Rotte on each side of it, and which way they look.
    pub(super) fn neben_der_ramme(&self, r: &Rotte, tor: &Bau) -> (Ort, f32) {
        let k = self.unsere_rotten().filter(|x| x.id < r.id && x.im_dienst()).count();
        let [x, z] = DANEBEN;
        let o = tor.welt([if k % 2 == 0 { x } else { -x }, z + (k / 2) as f32 * 4.]);
        (self.karte.nah(o).map_or(o, |f| self.land.ort(f)), tor.dreh + std::f32::consts::PI)
    }
    /// Which of the four at a ram this one is.
    pub(crate) fn rammhand(&self, id: u32) -> Option<(&Ramme, usize, u32)> {
        self.herrschaften.liste.iter().find_map(|h| {
            let r = h.dorf.ramme.as_ref()?;
            let k = r.rammer.iter().position(|&i| i == id && i != 0)?;
            Some((r, k, h.dorf.bauten.iter().find(|b| b.art == Art::Tor && b.haelt())?.id))
        })
    }
    /// One step of every gate over there.
    pub(crate) fn fremde_tore(&mut self, dt: f32) {
        for nr in 0..self.herrschaften.liste.len() {
            let d = &self.herrschaften.liste[nr].dorf;
            let Some(k) = d.bauten.iter().position(|b| b.art == Art::Tor && b.haelt()) else { continue };
            let ist = d.bauten[k].wehr.as_ref().unwrap().offen;
            if ist >= 1. && !self.feindlich(nr as u8) {
                continue;
            }
            let soll = self.tor_soll(nr as u8, &d.bauten[k], ist);
            let tor = &mut self.herrschaften.liste[nr].dorf.bauten[k];
            let w = tor.wehr.as_mut().unwrap();
            let offen = (ist + (soll - ist).clamp(-dt / ZU, dt / AUF)).clamp(0., 1.);
            w.offen = offen;
            if ist >= 1. && offen < 1. {
                // Whoever was on the way to the castle drops it and runs for a door.
                let rolle = Rolle::Nachbar(nr as u8);
                for m in self.leute.iter_mut().filter(|m| m.rolle == rolle && m.rotte.is_none() && m.drin.is_none() && m.tot().is_none() && m.gegner.is_none() && !m.auswaerts) {
                    m.plan_abbrechen();
                    m.pfad_verwerfen();
                }
            }
            if offen < crate::ring::WEIT {
                let zu = Torzu::neu(tor, offen);
                self.ring.tore.push(zu);
            }
        }
    }
    fn tor_soll(&self, nr: u8, tor: &Bau, ist: f32) -> f32 {
        let h = &self.herrschaften.liste[nr as usize];
        let ausfall = self
            .herrschaften
            .rotten
            .iter()
            .any(|r| r.seite == Seite::Herr(nr) && matches!(r.auftrag, Auftrag::Angreifen(_)) && r.stand != Stand::Flieht && self.rottenleute(r).next().is_some());
        if !h.dorf.da || ausfall || !self.belagert(nr) {
            return 1.;
        }
        let t = Torzu::neu(tor, ist);
        let (mut nah, mut kommt) = (false, false);
        for m in self.leute.iter().filter(|m| m.tot().is_none() && m.drin.is_none() && abstand(m.ort, tor.ort) < HEIM) {
            let [x, z] = t.lokal(m.ort);
            // Nobody gets a leaf in the back.
            if ist > 0.02 && x.abs() < 1.5 && z.abs() < 0.9 {
                return ist;
            }
            nah |= m.rolle == Rolle::Dorf && m.rotte.is_some() && abstand(m.ort, tor.ort) < DICHT;
            kommt |= m.rolle == Rolle::Nachbar(nr) && m.gegner.is_none() && z > 0. && m.rotte.and_then(|r| self.rotte(r)).is_some_and(|r| self.in_der_burg(nr, r.platz));
        }
        if nah || !kommt { 0. } else { 1. }
    }
    /// One step of every trunk of ours. The four nearest take it, once all of them stand before the gate.
    pub(crate) fn unsere_rammen(&mut self) {
        for nr in 0..self.herrschaften.liste.len() {
            if self.herrschaften.liste[nr].dorf.ramme.is_none() && !self.feindlich(nr as u8) {
                continue;
            }
            let Some((tor, ziel)) = self.burgtor(nr as u8).filter(|t| zu(t)).map(|t| ((t.id, t.ort), self.ramme_am_tor(t))) else {
                self.herrschaften.liste[nr].dorf.ramme = None;
                continue;
            };
            let dran = |r: &&Rotte| r.stand == Stand::Kaempft && r.art != Truppenart::Bogen && self.will_hinein(r, nr as u8) && self.tor_im_weg(r).is_some();
            let mut da: Vec<(f32, u32)> = self
                .unsere_rotten()
                .filter(dran)
                .flat_map(|r| self.rottenleute(r))
                .filter(|m| m.drin.is_none() && m.hoch <= 0. && m.traegt().is_none() && m.waffe_oder_gabel())
                .map(|m| (abstand(m.ort, tor.1), m.id))
                .collect();
            da.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let da: Vec<u32> = da.into_iter().map(|x| x.1).collect();
            let alt = self.herrschaften.liste[nr].dorf.ramme.take();
            if da.len() >= 2 {
                let mut r = alt.unwrap_or_default();
                r.mannschaft(&da);
                self.herrschaften.liste[nr].dorf.ramme = Some(self.rammschritt(r, tor.0, true, ziel));
            }
        }
    }
    /// Armed ones of this lord who stand in the yard, and ours who have got in.
    pub fn im_burghof(&self, nr: u8) -> (usize, usize) {
        let Some(h) = self.herrschaft(nr) else { return (0, 0) };
        let bogen = |o| h.dorf.bauten.first().is_some_and(|b| im_bogen(b, &h.platz, o));
        let drin = |m: &&Mensch| m.rotte.is_some() && m.tauglich() && m.drin.is_none() && self.in_der_burg(nr, m.ort) && !bogen(m.ort);
        self.leute.iter().filter(drin).fold((0, 0), |(sie, wir), m| match m.rolle {
            Rolle::Nachbar(h) if h == nr => (sie + 1, wir),
            Rolle::Dorf => (sie, wir + 1),
            _ => (sie, wir),
        })
    }
    /// After the fight somebody hangs it back on its hinges.
    pub(super) fn tor_flicken(&mut self, nr: usize) {
        if self.feindlich(nr as u8) {
            return;
        }
        let tor = self.herrschaften.liste[nr].dorf.bauten.iter_mut().filter(|b| b.art == Art::Tor).find_map(|b| b.wehr.as_mut());
        let Some(w) = tor.filter(|w| w.schaden > 0.) else { return };
        (w.schaden, w.offen) = (0., 1.);
        if std::mem::take(&mut w.bruch) {
            self.hof_geaendert();
        }
    }
}
