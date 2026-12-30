use super::{Grund, Haushalt};
use crate::{
    wirkt::VERBLASST,
    wunsch::{ABSAGE, WORT},
};

impl Haushalt {
    pub fn laune(&self) -> f32 {
        self.laune
    }
    pub fn gruende(&self) -> &[(Grund, f32)] {
        &self.gruende
    }
    pub fn verdrossen(&self) -> u8 {
        self.verdrossen
    }
    pub fn dank(&self) -> f32 {
        self.dank
    }
    pub fn trauer(&self) -> f32 {
        self.trauer
    }
    pub fn zank(&self) -> f32 {
        self.zank
    }
    pub fn versprechen(&self) -> f32 {
        self.versprechen
    }
    pub fn abgewiesen(&self) -> f32 {
        self.abgewiesen
    }

    pub fn gruende_festhalten(&mut self, gruende: Vec<(Grund, f32)>) {
        self.gruende = gruende;
    }
    pub(crate) fn laune_aendern(&mut self, wie: f32) {
        self.laune = (self.laune + wie).clamp(-1., 1.);
    }
    pub(crate) fn heimkehr_vom_raubzug(&mut self, ausgang: f32, brand: f32) {
        self.laune = (self.laune + ausgang - brand).clamp(-1., 1.);
    }
    pub(crate) fn dach_in_sicht(&mut self, druck: f32) {
        self.laune = (self.laune + Grund::Dach.wiegt(1.) - druck).min(1.);
    }
    pub(crate) fn abendlaune(&mut self, ziel: f32) {
        self.laune = (self.laune + (ziel - self.laune) * 0.6).clamp(-1., 1.);
    }
    pub(crate) fn verdruss_zaehlen(&mut self) {
        self.verdrossen = self.verdrossen.saturating_add(1);
    }
    pub(crate) fn besaenftigen(&mut self) {
        self.verdrossen = 0;
    }

    pub(crate) fn dank_oder_groll(&mut self, wie: f32) {
        self.dank = (self.dank + wie).clamp(-1., self.dank.max(1.));
    }
    /// More thanks than one can feel for a favour, as after a birth, are not taken back by the next good turn.
    pub(crate) fn danken(&mut self, wie: f32) {
        self.dank = (self.dank + wie).min(self.dank.max(1.));
    }
    pub(crate) fn niederlage(&mut self) {
        self.dank = (self.dank - 0.2).max(-1.);
    }
    pub(crate) fn gezwungen(&mut self, zwang: f32) {
        self.dank = (self.dank.min(0.) - zwang).max(-1.);
    }
    pub(crate) fn verzeihen(&mut self) {
        self.dank = self.dank.max(0.);
    }
    pub(crate) fn geburtsfreude(&mut self) {
        self.dank = self.dank.max(0.) + 0.8;
    }

    /// A second loss never makes the first one lighter.
    pub fn trauern(&mut self, wie: f32) {
        self.trauer = self.trauer.max(wie);
    }
    pub fn streiten(&mut self, tage: f32) {
        self.zank = tage;
    }
    pub(crate) fn streit_verlaengern(&mut self, tage: f32) {
        self.zank = self.zank.max(tage);
    }
    pub(crate) fn streittag_vorbei(&mut self) {
        self.zank = (self.zank - 1.).max(0.);
    }
    pub fn wort_gehalten(&mut self, gut: bool) {
        self.versprechen = if gut { 1. } else { -1. };
    }
    pub(crate) fn absage(&mut self) {
        self.abgewiesen = 1.;
    }
    pub(crate) fn verblassen(&mut self, trost: f32) {
        self.trauer = (self.trauer - trost).max(0.);
        self.versprechen *= WORT.0;
        self.abgewiesen *= ABSAGE.0;
        self.dank *= VERBLASST;
    }
    /// For trying out moods without passing another evening.
    pub fn stelle_stimmung(&mut self, laune: f32, dank: f32, verdrossen: u8) {
        (self.laune, self.dank, self.verdrossen) = (laune, dank, verdrossen);
    }
}

#[cfg(test)]
mod proben {
    use super::*;

    #[test]
    fn geburtsfreude_kann_ueber_eins_hinausgehen() {
        let mut h = Haushalt::neu(1, "Berg", None, 0);
        h.danken(0.7);
        h.geburtsfreude();
        assert_eq!(h.dank(), 1.5);
        h.niederlage();
        assert_eq!(h.dank(), 1.3);
        h.danken(0.2);
        assert_eq!(h.dank(), 1.3);
        h.dank_oder_groll(0.1);
        assert_eq!(h.dank(), 1.3);
        h.dank_oder_groll(-0.5);
        h.danken(0.7);
        assert_eq!(h.dank(), 1.);
    }

    #[test]
    fn ein_zweiter_tod_macht_den_ersten_nicht_leichter() {
        let mut h = Haushalt::neu(1, "Berg", None, 0);
        h.trauern(1.);
        h.trauern(0.7);
        assert_eq!(h.trauer(), 1.);
    }

    #[test]
    fn ein_versprechen_wirkt_sofort_aber_nur_einmal() {
        let mut h = Haushalt::neu(1, "Berg", None, 0);
        let vorher = h.laune();
        h.entscheidung(|h| h.wort_gehalten(true));
        let danach = h.laune();
        assert!(danach > vorher);
        h.entscheidung(|h| h.wort_gehalten(true));
        assert_eq!(h.laune(), danach);
    }

    #[test]
    fn ein_abend_lindert_die_trauer_der_zank_bleibt_bis_mitternacht() {
        let mut h = Haushalt::neu(1, "Berg", None, 0);
        h.trauern(1.);
        h.streiten(3.);
        h.streit_verlaengern(2.);
        h.wort_gehalten(false);
        h.absage();
        h.verblassen(0.25);
        assert_eq!((h.trauer(), h.zank(), h.versprechen(), h.abgewiesen()), (0.75, 3., -WORT.0, ABSAGE.0));
        h.streittag_vorbei();
        assert_eq!(h.zank(), 2.);
    }
}
