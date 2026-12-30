use super::Haushalt;
use crate::{
    Ware,
    not::{DARBT, ERHOLT, HUNGERT, KNURRT, TUCH},
    winterlage::Ration,
};
impl Haushalt {
    pub fn hunger(&self) -> f32 {
        self.hunger
    }
    pub fn kalt(&self) -> f32 {
        self.kalt
    }
    pub fn glut(&self) -> f32 {
        self.glut
    }
    pub fn gespart(&self) -> f32 {
        self.gespart
    }
    pub fn gegessen(&self) -> u32 {
        self.gegessen
    }

    pub(crate) fn sparen_beginnen(&mut self) {
        if self.gespart == 0. {
            self.gespart = (self.id as f32 * 0.618).fract();
        }
    }
    pub(crate) fn kelle(&mut self, voll: u16, teil: f32) -> u16 {
        self.gespart += (1. - teil) * voll as f32;
        let weniger = (self.gespart as u16).min(voll);
        self.gespart -= weniger as f32;
        voll - weniger
    }
    pub(crate) fn essen_faellt_aus(&mut self, heute: u32) {
        self.gegessen = heute;
    }
    pub(crate) fn abendessen(&mut self, heute: u32, ration: Ration, da: u16, soll: u16, speise: Vec<Ware>) {
        self.gegessen = heute;
        self.speisen.extend(speise);
        let zuviel = self.speisen.len().saturating_sub(4);
        self.speisen.drain(..zuviel);
        if da >= soll {
            // Smaller helpings leave a hole in the stomach, half ones a larger one every day.
            self.hunger = match ration {
                Ration::Voll => (self.hunger - ERHOLT).max(0.),
                Ration::Knapp => (self.hunger - 0.5 * ERHOLT).max(KNURRT),
                Ration::Not if self.hunger > DARBT => self.hunger - 0.25 * ERHOLT,
                Ration::Not => (self.hunger + 0.35).min(DARBT),
            };
        } else {
            self.hunger += HUNGERT - 0.5 * da as f32 / soll.max(1) as f32;
        }
    }
    pub(crate) fn einziehen(&mut self, haus: u32) {
        self.haus = Some(haus);
        self.glut = self.glut.max(0.5);
    }
    /// True if the fire needs fuel. Carry any shortfall until the end of the hour.
    pub(crate) fn feuer_brennt_ab(&mut self, bedarf: f32) -> bool {
        self.glut -= bedarf * if self.tuch > 0. { 0.5 } else { 1. };
        self.glut <= 0.
    }
    pub(crate) fn nachlegen(&mut self, waerme: f32) {
        self.glut += waerme;
    }
    pub(crate) fn ofenstunde(&mut self, kuehl: bool, biss: f32, taut: f32) {
        self.tuch = (self.tuch - 1. / (24. * TUCH as f32)).max(0.);
        self.glut = self.glut.max(0.);
        self.kalt = match self.glut > 0. {
            true if kuehl => (self.kalt - taut).max(crate::winterlage::KUEHL.min(self.kalt + biss)),
            true => (self.kalt - taut).max(0.),
            false => self.kalt + biss,
        };
    }
    pub fn feuer_loeschen(&mut self) {
        self.glut = 0.;
    }
    /// For trying out hunger and cold.
    pub fn stelle_not(&mut self, hunger: f32, kalt: f32) {
        (self.hunger, self.kalt) = (hunger, kalt);
    }
}

#[cfg(test)]
mod proben {
    use super::*;

    #[test]
    fn ein_leerer_teller_ist_etwas_anderes_als_ein_abend_ausser_haus() {
        let mut h = Haushalt::neu(1, "Berg", None, 0);
        h.abendessen(1, Ration::Voll, 0, 1, vec![]);
        assert_eq!(h.hunger(), HUNGERT);
        h.essen_faellt_aus(2);
        assert_eq!((h.gegessen(), h.hunger()), (2, HUNGERT));
        h.abendessen(3, Ration::Voll, 1, 1, vec![Ware::Brot]);
        assert_eq!((h.gegessen(), h.hunger()), (3, 0.));
    }

    #[test]
    fn zwei_halbe_portionen_sparen_eine_ladung() {
        let mut h = Haushalt::neu(1, "Berg", None, 0);
        assert_eq!(h.kelle(1, 0.5), 1);
        assert_eq!(h.gespart(), 0.5);
        h.sparen_beginnen();
        assert_eq!(h.kelle(1, 0.5), 0);
        assert_eq!(h.gespart(), 0.);
    }

    #[test]
    fn beim_nachlegen_zaehlt_der_bedarf_der_ganzen_stunde() {
        let mut h = Haushalt::neu(1, "Berg", None, 0);
        assert!(h.feuer_brennt_ab(0.5));
        h.ofenstunde(false, 0.25, 0.5);
        assert_eq!((h.glut(), h.kalt()), (0., 0.25));
        assert!(h.feuer_brennt_ab(0.5));
        h.nachlegen(1.);
        h.ofenstunde(false, 0.25, 0.5);
        assert_eq!((h.glut(), h.kalt()), (0.5, 0.));
    }
}
