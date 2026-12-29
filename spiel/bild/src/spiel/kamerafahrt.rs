//! Where the camera is sent: to a house, to a face, over the new wall.
use crate::*;

impl Spiel {
    pub(crate) fn zeig_hin(&mut self, w: Wahl) {
        let nah = self.teile.as_ref().is_some_and(|t| t.kamera.soll.weit < 24.);
        let ort = match w {
            // Close by one wants to see the door and who works there, not the roof.
            Wahl::Bau(id) => self.welt.bau(id).map(|b| {
                if b.zeltlager {
                    self.welt.beim_herrn()
                } else if nah && b.art != Art::Fischer {
                    [(b.tuer()[0] + b.ort[0]) / 2., (b.tuer()[1] + b.ort[1]) / 2.]
                } else {
                    b.ort
                }
            }),
            Wahl::Mensch(id) => self.welt.wer(id).map(|m| m.ort),
            Wahl::Gebiet(i) => Some(self.welt.land.gebiete[i].mitte),
            Wahl::Ader(i) => Some(self.welt.adern[i].ort),
            _ => None,
        };
        if let (Wahl::Mensch(_), Some(o)) = (w, ort) {
            // Not out of the beams of the gate.
            if let Some(t) = self.teile.as_mut().filter(|_| abstand(o, self.welt.bauten[0].tuer()) < 7.) {
                t.kamera.soll.weit = t.kamera.soll.weit.max(15.);
            }
            self.suche(o);
            return self.geh_mit(w);
        }
        if let (Some(o), Some(t)) = (ort, &mut self.teile) {
            if abstand(o, [t.kamera.soll.x, t.kamera.soll.z]) > t.kamera.soll.weit * 0.45 {
                t.kamera.springe(o[0], o[1]);
                // Coming from a close look at a face, the eye would stand inside the walls of a big house.
                if let Wahl::Bau(id) = w {
                    let m = self.welt.bau(id).map_or([0.; 2], |b| b.mass());
                    t.kamera.soll.weit = t.kamera.soll.weit.max(1.5 * m[0].max(m[1]));
                }
            }
        }
    }
    /// From now on the camera goes along with them.
    pub(crate) fn geh_mit(&mut self, w: Wahl) {
        if let (Wahl::Mensch(id), Some(t)) = (w, &mut self.teile) {
            t.kamera.bei = Some(id);
        }
    }
    /// Over to somebody, so that nothing stands before them.
    pub(crate) fn suche(&mut self, o: Ort) {
        let Some(mut t) = self.leihe() else { return };
        let von = Vector3::new(o[0], self.welt.boden_hoehe(o).max(0.) + 1.1, o[1]);
        let weit = t.kamera.soll.weit;
        let neig = t.kamera.freier_blick(|r| self.durch(&t, von, r, false).0 > weit);
        t.kamera.hin_zu(o, neig);
        self.teile = t.zurueck();
    }
    /// All of it comes into the picture, seen from where one stands.
    pub(crate) fn blick_auf_ring(&mut self) {
        if let Some(mut t) = self.leihe() {
            self.ring_ins_bild(&mut t.kamera);
            self.teile = t.zurueck();
        }
    }
    pub(crate) fn ring_ins_bild(&self, k: &mut kamera::Kamera) {
        let p = &self.entwurf.punkte;
        let n = p.len().max(1) as f32;
        let m = p.iter().fold([0f32; 2], |s, p| [s[0] + p[0] / n, s[1] + p[1] / n]);
        let weit = p.iter().map(|p| abstand(*p, m)).fold(0f32, f32::max);
        k.springe(m[0], m[1]);
        k.soll.weit = k.soll.weit.max(weit * 2.7).min(kamera::STADT);
        k.soll.neig = k.soll.neig.max(0.85);
    }
    /// The camera at the side of whoever is followed.
    pub(crate) fn begleiten(&mut self, dt: f32) {
        let Some(mut b) = self.beobachter.take() else { return };
        // Behind a closed door there is nothing to see.
        for _ in 0..600 {
            if b.werkstatt || self.welt.wer(b.id).is_none_or(|m| m.drin.is_none()) {
                break;
            }
            self.welt.schritt();
        }
        let sicht = self.base().get_viewport();
        if let (Some(t), Some(m), Some(sicht)) = (&mut self.teile, self.welt.wer(b.id), sicht) {
            let p = t.leute.ort(m.id);
            let o = p.map_or(m.ort, |p| [p.x, p.z]);
            t.kamera.fuesse = p.map(|p| p.y).filter(|_| !(b.werkstatt && b.bleibt));
            let k = t.kamera.soll;
            let dach = |p| t.haeuser.dach(&self.welt, p);
            if !b.bleibt && !b.steht && beobachten::stoert(&self.welt, dach, o, k.dreh, k.weit, k.neig) > 49. {
                let ziel = beobachten::freie_seite(&self.welt, dach, o, k.dreh, k.weit, k.neig);
                t.kamera.soll.dreh += (ziel - k.dreh).clamp(-1.6 * dt, 1.6 * dt);
            }
            if b.werkstatt {
                // The workshop stays in view, whoever comes and goes.
                if let Some(o) = t.tiere.naechstes(&b.tier, [k.x, k.z]) {
                    (t.kamera.soll.x, t.kamera.soll.z) = (o[0], o[1]);
                }
            } else if !b.steht {
                (t.kamera.soll.x, t.kamera.soll.z) = (o[0], o[1]);
            } else if let Some(r) = self.welt.requisiten.iter().rev().find(|r| r.tempo > 0. || r.flug.is_some() || matches!(r.bei, regeln::requisit::Bei::Hand(_)))
                && abstand(r.ort, [k.x, k.z]) > 1.1
            {
                // It stands until something is carried off.
                t.kamera.springe(r.ort[0], r.ort[1]);
                t.kamera.soll = kamera::Blick { x: r.ort[0], z: r.ort[1], dreh: beobachten::freie_seite(&self.welt, dach, r.ort, k.dreh, k.weit, k.neig), ..k };
                t.kamera.ist = t.kamera.soll;
            }
            if b.knipsen(&self.welt, &sicht, dt) {
                return;
            }
        } else {
            return;
        }
        self.beobachter = Some(b);
    }
}
