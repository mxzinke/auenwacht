//! What one person carries. The village keeps track of where it comes from and where it goes.
use super::*;
use crate::festbau::Festlast;

impl Mensch {
    pub fn traegt(&self) -> Option<(Ware, u16)> {
        self.traegt
    }
    pub fn holz(&self) -> u8 {
        self.holz
    }
    pub fn festlast(&self) -> Option<Festlast> {
        self.festlast
    }
    pub fn eimer(&self) -> bool {
        self.eimer
    }
    pub fn guss(&self) -> bool {
        self.guss
    }
    pub fn aufnehmen(&mut self, w: Ware, n: u16) {
        self.traegt = Some((w, n));
    }
    pub(crate) fn aufladen(&mut self, w: Ware, n: u16, holz: u8) {
        self.holz = holz;
        self.aufnehmen(w, n);
    }
    /// The wood is still needed when the log goes on the pile.
    pub fn hergeben(&mut self) -> Option<(Ware, u16)> {
        self.traegt.take()
    }
    pub(crate) fn teil_hergeben(&mut self, k: u16) {
        if let Some((w, n)) = self.traegt {
            let rest = n - k;
            self.traegt = (rest > 0).then_some((w, rest));
        }
    }
    pub(crate) fn festlast_nehmen(&mut self, last: Option<Festlast>) {
        self.festlast = last;
    }
    pub(crate) fn festlast_abgeben(&mut self) -> Option<Festlast> {
        self.festlast.take()
    }
    /// The purpose of the water is known before the bucket is picked up.
    pub fn zum_giessen(&mut self, guss: bool) {
        self.guss = guss;
    }
    pub(crate) fn eimer_nehmen(&mut self) {
        self.eimer = true;
    }
    pub(crate) fn eimer_abstellen(&mut self) {
        (self.eimer, self.guss) = (false, false);
    }
    /// The alarm interrupts the errand, but the purpose still matters.
    pub fn eimer_verlieren(&mut self) {
        self.eimer = false;
    }
}

#[cfg(test)]
mod proben {
    use super::*;
    #[test]
    fn die_holzart_bleibt_bis_zum_stapeln_bekannt() {
        let mut m = Mensch::default();
        m.aufladen(Ware::Stamm, 4, 7);
        m.teil_hergeben(3);
        assert_eq!(m.hergeben(), Some((Ware::Stamm, 1)));
        assert_eq!(m.holz(), 7);
        assert!(m.traegt().is_none());
        m.aufnehmen(Ware::Brot, 2);
        m.teil_hergeben(2);
        assert!(m.traegt().is_none() && m.holz() == 7);
    }
    #[test]
    fn erst_beim_abstellen_endet_der_guss() {
        let mut m = Mensch::default();
        m.zum_giessen(true);
        m.eimer_nehmen();
        assert!(m.eimer() && m.guss());
        m.eimer_verlieren();
        assert!(!m.eimer() && m.guss());
        m.eimer_nehmen();
        m.eimer_abstellen();
        assert!(!m.eimer() && !m.guss());
    }
    #[test]
    fn die_festlast_ist_keine_ware() {
        let mut m = Mensch::default();
        m.festlast_nehmen(Some(Festlast::Garbe));
        assert!(m.traegt().is_none());
        assert_eq!(m.festlast_abgeben(), Some(Festlast::Garbe));
        assert!(m.festlast().is_none());
    }
}
