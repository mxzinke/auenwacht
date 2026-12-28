//! Dark figures round the fire of a band that is still to come.
use super::*;

impl Leute {
    /// Dark figures round the fire of the band that is still to come: two on each log, the others stand behind them.
    pub fn lagern(&mut self, welt: &Welt, bande: Option<(Ort, u16)>, auge: Vector3) {
        let Some((o, n)) = bande.filter(|b| Vector3::new(b.0[0], welt.land.y(b.0), b.0[1]).distance_to(auge) < 170.) else {
            self.gestalten.drain(..).for_each(|mut f| f.knoten.queue_free());
            return;
        };
        if self.gestalten.is_empty() {
            use regeln::kampf::STAMMKREIS;
            let staemme = welt.lagerstaemme(o);
            for k in 0..n.min(7) as usize {
                let sitzt = k < 4;
                let (w, r, q) = if sitzt {
                    (staemme[k % 2], STAMMKREIS - 0.15, if k < 2 { -0.56 } else { 0.56 })
                } else {
                    (staemme[k % 2] + 1.25 + 0.55 * (k / 2) as f32, 1.9 + 0.35 * (k % 3) as f32, 0.)
                };
                let (s, c) = w.sin_cos();
                let p = [o[0] + r * s + q * c, o[1] + r * c - q * s];
                if !welt.karte_frei(p) && !sitzt {
                    continue;
                }
                let m = Mensch { id: 4_000_000_000 + k as u32, wer: Wer::Mann, gesicht: 100 + (k as u8 * 5) % 16, rolle: Rolle::Raeuber(0), ort: p, ..Default::default() };
                let kleid = RAEUBERKLEID[k % 5];
                let Some(mut f) = self.figur(&m, &Tracht { kleid, ..Default::default() }) else { continue };
                let clip = if sitzt { ["mann_sitzen", "mann_sitzen_trinken", "mann_sitzen_reden"][k % 3] } else { "mann_stehen" };
                f.spieler.play_ex().name(clip).done();
                f.spieler.seek(k as f64 * 0.73);
                f.ding.set_visible(false);
                let (p, y, blick) = if sitzt {
                    let b = welt.stamm([o[0] + STAMMKREIS * s, o[1] + STAMMKREIS * c], w + std::f32::consts::PI);
                    let (p, y) = b.sitz(-q, Wer::Mann, welt.boden_hoehe(p), 0.);
                    (p, y, b.dreh)
                } else {
                    (p, welt.boden_hoehe(p), (o[0] - p[0]).atan2(o[1] - p[1]))
                };
                f.knoten.set_transform(Transform3D::new(Basis::from_axis_angle(Vector3::UP, blick), Vector3::new(p[0], y, p[1])));
                self.gestalten.push(f);
            }
        }
        for f in &mut self.gestalten {
            let weit = f.knoten.get_position().distance_to(auge);
            f.stufen.stelle(weit);
        }
    }
}
