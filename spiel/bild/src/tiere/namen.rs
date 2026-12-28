use super::*;

impl Tiere {
    pub fn benenne(&self, r: &mut crate::benennen::Strahl) {
        for t in self.herde.iter().chain(self.zug.values()).filter(|t| t.sichtbar) {
            let Some((p, blick)) = t.steht else { continue };
            r.tier(p, blick, t.sorte, t.wuchs, t.groesse);
        }
    }
}

impl crate::benennen::Strahl {
    fn tier(&mut self, p: Vector3, blick: f32, sorte: Sorte, wuchs: Wuchs, gross: f32) {
        use Sorte::*;
        let h = sorte.hoch() * gross;
        if !self.nah(p, 2. * h) {
            return;
        }
        let lage = Transform3D::new(Basis::from_axis_angle(Vector3::UP, blick), p);
        let m = if sorte == Kraehe { [h, h * 0.7, h] } else { [h * 0.72, h * 1.1, h * 1.63] };
        self.ding(lage, m, || {
            let name = match (sorte, wuchs) {
                (Huhn, Wuchs::Mann) => "Hahn",
                (Huhn, Wuchs::Jung) => "Küken",
                (Huhn, _) => "Huhn",
                (Hund, _) => "Hund",
                (Katze, _) => "Katze",
                (Schaf, Wuchs::Jung) => "Lamm",
                (Schaf, _) => "Schaf",
                (Schwein, Wuchs::Jung) => "Ferkel",
                (Schwein, _) => "Schwein",
                (Ochse, _) => "Ochse",
                (Reh, Wuchs::Mann) => "Rehbock",
                (Reh, _) => "Reh",
                (Kraehe, _) => "Krähe",
                (Fuchs, _) => "Fuchs",
            };
            crate::benennen::wort(name, if matches!(sorte, Reh | Kraehe | Fuchs) { "setzling" } else { "weide" })
        });
    }
}
#[test]
fn namen_der_tiere_am_ort() {
    use Sorte::*;
    use Wuchs::*;
    for (s, w, n) in [
        (Huhn, Gross, "Huhn"),
        (Huhn, Mann, "Hahn"),
        (Huhn, Jung, "Küken"),
        (Hund, Gross, "Hund"),
        (Katze, Gross, "Katze"),
        (Schaf, Gross, "Schaf"),
        (Schaf, Jung, "Lamm"),
        (Schwein, Gross, "Schwein"),
        (Schwein, Jung, "Ferkel"),
        (Ochse, Gross, "Ochse"),
        (Reh, Gross, "Reh"),
        (Reh, Mann, "Rehbock"),
        (Kraehe, Gross, "Krähe"),
        (Fuchs, Gross, "Fuchs"),
    ] {
        let p = Vector3::new(8., 3., 5.);
        let mut r = crate::benennen::Strahl::neu(p + Vector3::UP * 6., Vector3::DOWN, 10.);
        r.tier(p, 0.8, s, w, 1.);
        assert_eq!(r.vor(10.).unwrap().1, n);
    }
}
