use super::Bau;

impl Bau {
    pub fn geschirr(&self) -> f32 {
        self.geschirr
    }
    pub(crate) fn nutze_ab(&mut self, arbeit: f32) {
        self.geschirr -= arbeit * self.art.abnutzung().unwrap_or(0.);
    }
    pub(crate) fn werkzeug_ersetzen(&mut self) {
        self.geschirr = 1.;
    }
    pub(crate) fn werkzeug_zerbrechen(&mut self) {
        self.geschirr = 0.;
    }
    pub(crate) fn nachschaerfen(&mut self, wie: f32) {
        self.geschirr = (self.geschirr + wie).min(1.);
    }
    /// For trying out work with worn tools.
    pub fn stelle_geschirr(&mut self, geschirr: f32) {
        self.geschirr = geschirr;
    }
}

#[test]
fn ein_stumpfes_werkzeug_kann_sich_weiter_abnutzen() {
    let mut b = Bau::probe(crate::Art::Saege, [0.; 2], 0.);
    b.werkzeug_zerbrechen();
    b.nutze_ab(1.);
    assert_eq!(b.geschirr(), -0.02);
    b.nachschaerfen(0.35);
    assert_eq!(b.geschirr(), 0.35 - 0.02);
    b.nachschaerfen(1.);
    assert_eq!(b.geschirr(), 1.);
    b.nutze_ab(1.);
    b.werkzeug_ersetzen();
    assert_eq!(b.geschirr(), 1.);
}
