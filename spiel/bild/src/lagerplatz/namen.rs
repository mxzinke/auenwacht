use super::*;

impl Lagerplatz {
    pub fn benenne(&self, r: &mut crate::benennen::Strahl, welt: &Welt) {
        use crate::benennen::{ware, wort};
        for z in self.zelte.iter().filter(|z| z.fort == 0.) {
            let herr = z.wer == HERR;
            let [x, tiefe] = if herr { regeln::lagerstapel::HERRENZELT } else { regeln::lagerstapel::ZELT };
            let h = (if herr { 2.8 } else { 2.3 }) * (1. - z.faellt).max(0.1);
            let familie = if herr {
                None
            } else {
                let Some(h) = welt.haushalt(z.wer) else { continue };
                Some(h)
            };
            for i in 0..4 {
                let mut t = z.lage;
                t.origin += t.basis * Vector3::UP * h * (i as f32 / 4.);
                r.zelt(t, [x * (0.9 - i as f32 * 0.19), h / 4., tiefe * 0.87], familie);
            }
        }
        let Some(k) = &self.wagen else { return };
        let mut t = k.lage;
        t.origin += t.basis * Vector3::new(0., 0., -0.85);
        r.ding(t, [1.95, 1.04, 2.55], || wort("Karren\nWird abgebaut, sobald die Burg steht", "karre"));
        // The cover arches over the two chests. The other half stays open for the load.
        let mut plane = k.lage;
        plane.origin += plane.basis * Vector3::new(0., 1.4, -0.27);
        r.ding(plane, [1.44, 0.96, 1.12], || wort("Karren\nWird abgebaut, sobald die Burg steht", "karre"));
        for x in [-0.335, 0.335] {
            let mut kiste = k.lage;
            kiste.origin += kiste.basis * Vector3::new(x, 0.74, -0.25);
            r.ding(kiste, [0.65, 0.64, 0.76], || crate::benennen::zier(Zier::Kiste));
        }
        for (&w, stapel) in &k.waren {
            for &(t, k, n) in stapel {
                r.kasten(t, k, || ware(w, n));
            }
        }
    }
}
