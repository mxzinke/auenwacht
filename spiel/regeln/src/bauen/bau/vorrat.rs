//! Goods in one building. The village keeps the books.
use super::{Bau, Vorrat, Ware};

impl Bau {
    pub fn lager(&self) -> &Vorrat {
        &self.lager
    }
    pub(crate) fn anfangsvorrat(&mut self, ware: Ware, anzahl: u16) {
        self.lager[ware] = anzahl;
    }
    pub fn einlagern(&mut self, ware: Ware, anzahl: u16) {
        self.lager[ware] += anzahl;
    }
    /// The caller has already counted the goods.
    pub fn entnehmen(&mut self, ware: Ware, anzahl: u16) {
        self.lager[ware] -= anzahl;
    }
    pub fn nimm_hoechstens(&mut self, ware: Ware, anzahl: u16) -> u16 {
        self.lager.nimm(ware, anzahl)
    }
    pub fn lager_raeumen(&mut self) -> Vorrat {
        std::mem::take(&mut self.lager)
    }
    /// For trying out a given stock.
    pub fn stelle_lager(&mut self, ware: Ware, anzahl: u16) {
        self.lager[ware] = anzahl;
    }
}

#[cfg(test)]
mod proben {
    use super::*;
    use crate::{
        Art,
        Ware::{Bretter, Stamm},
    };

    #[test]
    fn hoechstens_so_viel_wie_da_ist() {
        let mut b = Bau::probe(Art::Lager, [0.; 2], 0.);
        b.einlagern(Stamm, 5);
        b.entnehmen(Stamm, 2);
        assert_eq!(b.nimm_hoechstens(Stamm, 1), 1);
        assert_eq!(b.nimm_hoechstens(Stamm, 4), 2);
        assert_eq!(b.lager()[Stamm], 0);
    }
    #[test]
    fn beim_raeumen_kommt_alles_mit() {
        let mut b = Bau::probe(Art::Lager, [0.; 2], 0.);
        b.anfangsvorrat(Stamm, 3);
        b.einlagern(Bretter, 2);
        let rest = b.lager_raeumen();
        assert_eq!((rest[Stamm], rest[Bretter]), (3, 2));
        assert_eq!(b.lager().summe(), 0);
    }
}
