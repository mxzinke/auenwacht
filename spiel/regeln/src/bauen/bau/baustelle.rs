//! What stands and what has gone into it. The village accounts for deliveries and recovered goods.
use super::Bau;
use crate::{
    Art::*,
    Vorrat, Ware,
    bauen::{GRABEN, GRUBE, HOFMAUER},
};

impl Bau {
    pub fn fortschritt(&self) -> f32 {
        self.fortschritt
    }
    pub fn verbaut(&self) -> &Vorrat {
        &self.verbaut
    }
    pub fn abriss(&self) -> bool {
        self.abriss
    }
    pub fn abriss_beginnen(&mut self) {
        self.abriss = true;
    }
    pub fn abriss_absagen(&mut self) {
        self.abriss = false;
    }
    /// A road from the map is already paid for when the first stone comes out.
    pub(crate) fn strasse_aufnehmen(&mut self) {
        (self.fortschritt, self.abriss, self.verbaut) = (1., true, self.preis());
    }
    pub(crate) fn alles_verbauen(&mut self) {
        self.verbaut = self.preis();
    }
    pub(crate) fn fertigstellen(&mut self) {
        self.fortschritt = 1.;
        self.alles_verbauen();
    }
    pub(crate) fn ausbau_beginnen(&mut self) {
        self.fortschritt = 0.;
        self.verbaut = Vorrat::default();
    }
    pub(crate) fn kirchenteil_fertig(&mut self) -> bool {
        self.stufe += 1;
        self.verbaut = Vorrat::default();
        let ganz = self.stufe >= crate::kirche::TEILE;
        self.fortschritt = if ganz { 1. } else { 0. };
        ganz
    }
    /// A day in another village. True when the building has just been finished.
    pub(crate) fn fremder_bautag(&mut self, weiteres_haus: bool, im_bau: Option<f32>) -> bool {
        let war = self.fortschritt;
        self.fortschritt =
            if self.art == Wohnhaus && weiteres_haus { im_bau.unwrap_or(0.02).clamp(0.02, 0.99) } else { (war + if self.art == Wohnhaus { 1. } else { 0.15 }).min(1.) };
        self.fortschritt >= 1. && war < 1.
    }
    /// Return the old height and the limit for this step. The village levels the ground before the goods go into the walls.
    pub(crate) fn weiterbauen(&mut self, dt: f32) -> (f32, f32) {
        let deckel = self.dach.as_ref().filter(|d| self.fortschritt < d.von).map_or(1., |d| d.von).min(self.baubar());
        let alt = self.fortschritt;
        self.fortschritt = (alt + dt / self.muehe()).min(deckel);
        (alt, deckel)
    }
    pub(crate) fn dach_decken(&mut self, schnell: f32, dt: f32, deckel: f32) {
        self.fortschritt = (self.fortschritt + 2.4 * schnell * dt / self.muehe()).min(deckel).max(self.fortschritt);
    }
    pub(crate) fn abtragen(&mut self, dt: f32) {
        self.fortschritt = (self.fortschritt - dt * 2.5 / self.muehe()).max(0.);
    }
    /// For previews and tests. Leave the goods in the walls unless given a new tally.
    pub fn stelle_bau(&mut self, fortschritt: f32, verbaut: Option<Vorrat>) {
        self.fortschritt = fortschritt;
        if let Some(v) = verbaut {
            self.verbaut = v;
        }
    }
    pub(crate) fn hofmauer(&self) -> bool {
        matches!(self.art, Holzfaeller | Saege | Foerster | Steinbruch) && self.fortschritt > HOFMAUER
    }
    pub fn fertig(&self) -> bool {
        self.fortschritt >= 1. && !self.abriss
    }
    pub fn preis(&self) -> Vorrat {
        Vorrat::von(&self.posten())
    }
    /// How far the walls could rise with what lies here. A hole in the ground needs nothing but spades, so they dig before the first trunk is there.
    pub fn deckel(&self) -> f32 {
        let grube = self.stufe == 0
            && self.kirche.is_none()
            && self.wehr.is_none()
            && !self.art.burgteil()
            && !matches!(self.art, Weg | Acker | Weide | Hopfengarten | Weinberg)
            && !self.abriss;
        self.gedeckt().max(if grube { GRABEN } else { 0. })
    }
    fn gedeckt(&self) -> f32 {
        let (mut da, mut ganz) = (0, 0);
        let mut luecke = false;
        for &(w, n) in self.posten().iter() {
            ganz += n;
            let hier = (self.verbaut[w] + self.lager()[w]).min(n);
            if !luecke {
                da += hier;
            }
            luecke |= hier < n;
        }
        if ganz == 0 { 1. } else { da as f32 / ganz as f32 }
    }
    pub fn fehlt(&self, w: Ware) -> u16 {
        self.preis()[w].saturating_sub(self.verbaut[w] + self.lager()[w])
    }
    /// Puts into the walls what the progress has reached.
    pub(crate) fn verbauen(&mut self) -> Vorrat {
        let plan = self.posten();
        let ganz: u16 = plan.iter().map(|p| p.1).sum();
        let mut soll = (self.fortschritt * ganz as f32 - 1e-3).ceil().max(0.) as u16;
        let mut weg = Vorrat::default();
        for &(w, n) in plan.iter() {
            let t = n.min(soll);
            soll -= t;
            if t > self.verbaut[w] {
                let k = self.nimm_hoechstens(w, t - self.verbaut[w]);
                self.verbaut[w] += k;
                weg[w] += k;
            }
        }
        weg
    }
    /// Not one stone of it is set.
    pub fn unberuehrt(&self) -> bool {
        self.fortschritt <= 0. && self.verbaut.summe() == 0
    }
    /// Pegs, strings and a hole in the ground, but no wall yet.
    pub fn baugrube(&self) -> bool {
        self.fortschritt < GRUBE && self.stufe == 0 && self.kirche.is_none() && self.wehr.as_ref().is_none_or(|w| w.steht.is_none())
    }
    /// Takes out again what is built in, down to so many pieces, and tells what of it is still whole: two thirds of the wood can be used again.
    pub(crate) fn heraus(&mut self, bleibt: u16) -> Vec<Ware> {
        let mut heil = vec![];
        while self.verbaut.summe() > bleibt {
            let (w, _) = self.verbaut.paare().last().unwrap();
            self.verbaut[w] -= 1;
            if self.verbaut.summe() % 3 != 0 {
                self.einlagern(w, 1);
                heil.push(w);
            }
        }
        heil
    }
}

#[cfg(test)]
mod proben {
    use super::*;
    use crate::Ware::Bretter;
    #[test]
    fn ein_angefangener_abriss_laesst_sich_absagen() {
        let mut b = Bau::probe(Wohnhaus, [0.; 2], 0.);
        b.fertigstellen();
        assert!(b.fertig() && *b.verbaut() == b.preis());
        b.abriss_beginnen();
        assert!(!b.fertig() && b.abriss());
        b.abtragen(b.muehe() / 5.);
        assert!((b.fortschritt() - 0.5).abs() < 1e-6);
        b.abriss_absagen();
        assert!(!b.fertig() && !b.abriss());
        b.weiterbauen(b.muehe());
        assert!(b.fertig());
    }
    #[test]
    fn zwei_von_drei_brettern_bleiben_heil() {
        let mut b = Bau::probe(Wohnhaus, [0.; 2], 0.);
        b.stelle_bau(1., Some(Vorrat::von(&[(Bretter, 3)])));
        assert_eq!(b.heraus(0), vec![Bretter, Bretter]);
        assert_eq!((b.verbaut().summe(), b.lager()[Bretter]), (0, 2));
    }
}
