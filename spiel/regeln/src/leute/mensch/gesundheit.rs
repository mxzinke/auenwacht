//! Ill, wounded, dead: the body of one of the people. What follows from it for the village, the messages, the empty place
//! at work or the grave, is up to `Welt`.
use super::*;
use crate::truppe::BETT;

impl Mensch {
    pub fn krank(&self) -> bool {
        self.krank
    }
    /// Hours in bed until a wound has closed.
    pub fn wund(&self) -> u8 {
        self.wund
    }
    /// Life in a fight, 1 whole.
    pub fn leben(&self) -> f32 {
        self.leben
    }
    /// Seconds since death.
    pub fn tot(&self) -> Option<f32> {
        self.tot
    }
    pub fn tauglich(&self) -> bool {
        self.wer != Wer::Kind && self.tot.is_none() && !self.krank && self.wund == 0 && !self.fort
    }
    /// Newly made, whole and sound.
    pub(crate) fn gesund(mut self) -> Self {
        (self.krank, self.wund, self.leben, self.tot) = (false, 0, 1., None);
        self
    }
    pub fn erkranken(&mut self) {
        self.krank = true;
    }
    pub fn genesen(&mut self) {
        self.krank = false;
    }
    /// A blow or an arrow. True: it was the last one.
    pub(crate) fn getroffen(&mut self, wie: f32) -> bool {
        self.leben -= wie;
        self.leben <= 0.
    }
    /// It may hurt, but it never kills.
    pub(crate) fn gestreift(&mut self, wie: f32) {
        self.leben = (self.leben - wie).max(0.05);
    }
    /// A sore head: not much left in him, and a day in bed.
    pub(crate) fn beule(&mut self) {
        self.leben = self.leben.min(0.35);
        self.ins_bett();
    }
    /// The wound wants a day of rest.
    pub fn ins_bett(&mut self) {
        self.wund = BETT;
    }
    /// Gets his breath back in the middle of a fight.
    pub(crate) fn verschnaufen(&mut self, wie: f32) {
        self.leben = (self.leben + wie).min(1.);
    }
    /// An hour without a fight: wounds close, in bed faster than on the feet.
    pub(crate) fn heilstunde(&mut self) {
        if self.wund > 0 {
            self.wund -= 1;
            self.leben = self.leben.max(1. - self.wund as f32 / BETT as f32);
        } else {
            self.verschnaufen(1. / 16.);
        }
    }
    /// Lets go of everything and lies down for good. The village hears of it afterwards.
    pub fn verscheiden(&mut self) {
        (self.traegt, self.arbeit, self.tot, self.haltung) = (None, None, Some(0.), Haltung::Tot);
        self.waffe = false;
        self.plan_abbrechen();
        self.pfad_verwerfen();
        self.fuhre = Fuhre::Hand;
        (self.seit, self.tempo, self.gegner) = (0., 0., None);
    }
    /// The dead have time too. True: he is dead.
    pub(crate) fn ruht(&mut self, dt: f32) -> bool {
        let Some(t) = &mut self.tot else { return false };
        *t += dt;
        self.seit += dt;
        true
    }
    /// For trying out a fight: so much life is left.
    pub fn stelle_leben(&mut self, leben: f32) {
        self.leben = leben;
    }
}

#[cfg(test)]
mod proben {
    use super::*;
    fn mann() -> Mensch {
        Mensch::default().gesund()
    }
    #[test]
    fn eine_wunde_schliesst_sich_in_einem_tag_im_bett() {
        let mut m = mann();
        m.wer = Wer::Mann;
        assert!(m.tauglich());
        m.beule();
        assert!(!m.tauglich() && m.leben() == 0.35 && m.wund() == BETT);
        (0..BETT).for_each(|_| m.heilstunde());
        assert!(m.tauglich() && m.leben() == 1.);
    }
    #[test]
    fn ein_streifschuss_bringt_niemanden_um_ein_treffer_schon() {
        let mut m = mann();
        (0..20).for_each(|_| m.gestreift(0.3));
        assert!(m.leben() > 0.);
        m.verschnaufen(2.);
        assert!(m.leben() == 1. && !m.getroffen(0.4) && m.getroffen(0.7));
    }
    #[test]
    fn wer_stirbt_laesst_alles_fallen() {
        let mut m = mann();
        (m.traegt, m.arbeit, m.gegner) = (Some((Ware::Stamm, 1)), Some(3), Some(4));
        m.waffe = true;
        m.einplanen([Tun::Geh([1., 1.])]);
        assert!(!m.ruht(1.));
        m.verscheiden();
        assert!(!m.waffe && m.traegt.is_none() && m.arbeit.is_none() && m.gegner.is_none() && m.plan().is_empty() && m.haltung == Haltung::Tot);
        assert!(m.ruht(2.) && m.tot() == Some(2.) && !m.tauglich());
    }
}
