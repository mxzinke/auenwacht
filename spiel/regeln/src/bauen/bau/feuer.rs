//! Fire and damage to a building. The village sends the bucket line and the carpenters.
use super::Bau;
use crate::raub::{JE_BRETT, VERBRANNT};

/// A bucket takes this much off a fire.
const EIMER: f32 = 0.24;

impl Bau {
    pub fn brand(&self) -> f32 {
        self.brand
    }
    pub fn schaden(&self) -> f32 {
        self.schaden
    }
    pub(crate) fn bretter(&self) -> u16 {
        self.bretter
    }
    /// Neither burning nor burnt.
    pub fn heil(&self) -> bool {
        self.brand <= 0. && self.schaden <= 0.
    }
    pub(crate) fn anzuenden(&mut self) {
        self.brand = 0.25;
    }
    pub(crate) fn in_flammen_aufgehen(&mut self) {
        self.brand = 1.;
    }
    /// Half a second at home. Rain can take the last ember just below zero.
    pub(crate) fn brennen(&mut self, nass: bool) {
        let dt = 0.5;
        self.brand = (self.brand + dt * if nass { -1. / 90. } else { 1. / 65. }).min(1.);
        self.schaden = (self.schaden + dt * self.brand / 95.).min(VERBRANNT);
        if self.schaden >= VERBRANNT {
            self.brand = 0.;
        }
    }
    /// A whole second in another village, where rain and buckets count alike.
    pub(crate) fn fremder_brand(&mut self, geloescht: bool) {
        self.brand = (self.brand + if geloescht { -1. / 45. } else { 1. / 65. }).min(1.);
        self.schaden = (self.schaden + self.brand / 95.).min(VERBRANNT);
        if self.brand <= 0. || self.schaden >= VERBRANNT {
            self.brand = 0.;
        }
    }
    /// True if this bucket put the fire out.
    pub(crate) fn loeschen(&mut self) -> bool {
        self.brand -= EIMER;
        if self.brand <= 0. {
            self.brand = 0.;
            return true;
        }
        false
    }
    pub(crate) fn dachbruch(&mut self) {
        self.schaden = self.schaden.max(0.24);
    }
    pub(crate) fn bretter_ablegen(&mut self, n: u16) {
        self.bretter += n;
    }
    /// True if the last hole is patched.
    pub(crate) fn ausbessern(&mut self) -> bool {
        let n = self.bretter();
        self.bretter = 0;
        self.schaden -= if n > 0 { n as f32 * JE_BRETT } else { 0.12 };
        if self.schaden < 0.02 {
            self.schaden = 0.;
            return true;
        }
        false
    }
    pub(crate) fn fremd_ausbessern(&mut self) {
        if self.brand <= 0. && self.schaden > 0. {
            self.schaden = (self.schaden - 0.2).max(0.);
        }
    }
    /// For trying out a fire and its aftermath.
    pub fn stelle_brand(&mut self, brand: f32, schaden: f32) {
        (self.brand, self.schaden) = (brand, schaden);
    }
}

#[cfg(test)]
mod proben {
    use super::*;
    use crate::Art;

    #[test]
    fn erst_der_zweite_eimer_loescht_die_fackel() {
        let mut b = Bau::probe(Art::Wohnhaus, [0.; 2], 0.);
        b.anzuenden();
        assert!(!b.loeschen() && b.brand() > 0.);
        assert!(b.loeschen() && b.heil());
    }
    #[test]
    fn der_letzte_regentropfen_wirkt_auch_auf_den_schaden() {
        let mut b = Bau::probe(Art::Wohnhaus, [0.; 2], 0.);
        b.stelle_brand(0.001, 0.5);
        let mut fremd = b.clone();
        b.brennen(true);
        fremd.fremder_brand(true);
        assert!(b.brand() < 0. && b.schaden() < 0.5);
        assert!(fremd.brand() == 0. && fremd.schaden() < b.schaden());
    }
    #[test]
    fn erst_beim_haemmern_verschwinden_die_bretter() {
        let mut b = Bau::probe(Art::Wohnhaus, [0.; 2], 0.);
        b.dachbruch();
        b.bretter_ablegen(1);
        assert_eq!((b.bretter(), b.schaden()), (1, 0.24));
        assert!(b.ausbessern() && b.heil() && b.bretter() == 0);
    }
}
