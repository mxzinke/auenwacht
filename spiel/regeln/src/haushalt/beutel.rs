use super::Haushalt;
use crate::{
    erlass::Erlasse,
    steuer::{PFENNIG, STEUERTAGE},
};

impl Haushalt {
    pub fn beutel(&self) -> i32 {
        self.beutel
    }
    pub fn verdient(&self) -> i32 {
        self.verdient
    }
    pub fn schuldet(&self) -> i32 {
        self.schuldet
    }
    pub fn saeumig(&self) -> u8 {
        self.saeumig
    }
    pub fn besteuert(&self) -> u32 {
        self.besteuert
    }
    pub fn gestundet(&self) -> u32 {
        self.gestundet
    }

    pub(crate) fn mitgift(&mut self, pfennig: i32, tag: u32) {
        self.beutel = pfennig;
        // Not all of them on the same day.
        self.besteuert = tag.saturating_sub(self.id % STEUERTAGE);
    }
    pub(crate) fn lohn(&mut self, pfennig: i32, erlasse: &Erlasse, tag: u32) {
        self.beutel += pfennig;
        if !erlasse.steuerfrei(self, tag) {
            self.verdient += pfennig;
        }
    }
    /// Money changing hands without counting as earnings.
    pub(crate) fn umbuchen(&mut self, pfennig: i32) {
        self.beutel += pfennig;
    }
    pub(crate) fn ausgeben(&mut self, pfennig: i32) {
        self.beutel -= pfennig;
    }
    pub(crate) fn taler_zahlen(&mut self, taler: i32) -> i32 {
        let n = taler.min(self.beutel / PFENNIG).max(0);
        self.ausgeben(n * PFENNIG);
        n
    }
    pub(crate) fn busse_zahlen(&mut self, pfennig: i32) -> i32 {
        let n = pfennig.min(self.beutel).max(0);
        self.ausgeben(n);
        n
    }
    /// The collector has taken what the purse could spare.
    pub(crate) fn steuer_abrechnen(&mut self, tag: u32, soll: i32, gezahlt: i32) {
        let wartet = tag < self.gestundet;
        self.schuldet += soll - gezahlt - if wartet { 0 } else { self.schuldet };
        (self.verdient, self.besteuert) = (0, tag);
        if self.schuldet >= PFENNIG && !wartet {
            self.saeumig = self.saeumig.saturating_add(1);
        } else if !wartet {
            // The word was kept, and that is remembered on both sides.
            if self.gestundet > 0 {
                (self.gestundet, self.dank) = (0, (self.dank + 0.2).min(1.));
            }
            self.saeumig = 0;
        }
    }
    pub(crate) fn teilerlass(&mut self, rest: i32) {
        self.schuldet = rest;
    }
    pub(crate) fn schulden_beglichen(&mut self) {
        self.saeumig = 0;
        self.schuldet = 0;
    }
    pub(crate) fn aufschub(&mut self, bis: u32) {
        self.saeumig = 0;
        self.gestundet = bis;
    }
    pub fn beutel_leeren(&mut self) {
        self.beutel = 0;
    }
    /// For trying out tax rounds and debts.
    pub fn stelle_beutel(&mut self, beutel: i32, verdient: i32, schuldet: i32, besteuert: u32) {
        (self.beutel, self.verdient, self.schuldet, self.besteuert) = (beutel, verdient, schuldet, besteuert);
    }
}

#[cfg(test)]
mod proben {
    use super::*;

    #[test]
    fn die_busse_kostet_auch_die_letzten_pfennige() {
        let mut h = Haushalt::neu(1, "Berg", None, 0);
        h.mitgift(172, 5);
        h.lohn(80, &Erlasse::default(), 5);
        assert_eq!(h.taler_zahlen(3), 2);
        assert_eq!(h.busse_zahlen(70), 52);
        assert_eq!((h.beutel(), h.verdient()), (0, 80));
    }

    #[test]
    fn waehrend_des_aufschubs_bleibt_die_alte_schuld_stehen() {
        let mut h = Haushalt::neu(1, "Berg", None, 0);
        h.steuer_abrechnen(1, 200, 0);
        assert_eq!(h.saeumig(), 1);
        h.aufschub(9);
        h.lohn(1000, &Erlasse::default(), 4);
        h.ausgeben(80);
        h.steuer_abrechnen(5, 100, 80);
        assert_eq!((h.schuldet(), h.saeumig(), h.besteuert(), h.verdient()), (220, 0, 5, 0));
        h.ausgeben(220);
        h.steuer_abrechnen(9, 220, 220);
        assert_eq!((h.schuldet(), h.gestundet(), h.dank), (0, 0, 0.2));
    }
}
