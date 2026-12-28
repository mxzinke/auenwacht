use super::*;

impl Brunnenwerk {
    pub fn benenne(&self, r: &mut crate::benennen::Strahl) {
        let Some(b) = self.alle.get(&DORF) else { return };
        r.brunnen(b.lage, b.masse, b.eis >= 1.);
    }
}
impl crate::benennen::Strahl {
    pub fn brunnen(&mut self, lage: Transform3D, m: Brunnenmasse, eis: bool) {
        let name = || crate::benennen::dorfbrunnen(eis);
        self.ding(lage, [2. * m.r, m.hoch + 0.12, 2. * m.r], name);
        self.ding(lage, [2. * m.kurbel, ACHSE + 0.24, 0.42], name);
        if m != WASSERLOCH {
            let mut dach = lage;
            dach.origin.y += m.traufe[1] - 0.2;
            self.ding(dach, [2. * m.traufe[0], 1.3, 2. * m.traufe[0]], name);
            for seite in [-1., 1.] {
                let mut pfahl = lage;
                pfahl.origin += pfahl.basis * Vector3::RIGHT * (seite * m.pfosten);
                self.ding(pfahl, [0.25, m.traufe[1], 0.25], name);
            }
        }
    }
}
