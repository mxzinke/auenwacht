//! Animals in a story, led by the rules.
use super::*;

impl Tiere {
    /// Keeps only these of the guests.
    pub fn gaeste(&mut self, da: &[u32]) {
        self.gaeste.retain(|id, t| {
            if !da.contains(id) {
                t.knoten.queue_free();
            }
            da.contains(id)
        });
    }
    pub fn gast_weg(&mut self, id: u32) {
        if let Some(t) = self.gaeste.get_mut(&id) {
            t.sichtbar = false;
            t.lage = None;
            t.hoch = 0.;
            t.knoten.set_visible(false);
        }
    }
    /// One of a story, `weg` metres further than in the last picture.
    #[allow(clippy::too_many_arguments)]
    pub fn gast(
        &mut self,
        id: u32,
        was: regeln::requisit::Zutat,
        mut lage: Transform3D,
        am_boden: bool,
        clip: &'static str,
        mut weg: f32,
        zeit: f32,
        gross: f32,
        welt: &Welt,
        feld: &Blickfeld,
    ) {
        use regeln::requisit::Zutat as Z;
        if !self.gaeste.contains_key(&id) {
            let (sorte, hof, nr) = match was {
                Z::Fuchs => (Sorte::Fuchs, None, 0),
                Z::Schwein => (Sorte::Schwein, None, 1),
                Z::Schaf => (Sorte::Schaf, None, 1),
                Z::Hund => (Sorte::Hund, None, 0),
                Z::Katze => (Sorte::Katze, None, 0),
                Z::Hahn => (Sorte::Huhn, Some(Art::Bauernhof), 0),
                Z::Huhn => (Sorte::Huhn, None, 1),
                _ => (Sorte::Kraehe, None, 0),
            };
            let Some(t) = self.tier(sorte, hof, id, nr, [lage.origin.x, lage.origin.z]) else { return };
            self.gaeste.insert(id, t);
        }
        let Some(mut t) = self.gaeste.remove(&id) else { return };
        let zeigt = t.frisch || !t.sichtbar || feld.sieht(lage.origin, 1.6, 170.);
        if !t.sichtbar {
            (t.sichtbar, t.frisch) = (true, true);
            t.knoten.set_visible(true);
            t.spieler.play();
        }
        self.stelle(&mut t, clip);
        let vor = lage.basis.col_c();
        let (von, sah) = (t.ort, t.blick);
        let frei = am_boden && t.sorte.frei() && t.hoch == 0.;
        (t.ort, t.blick, t.hoch) = ([lage.origin.x, lage.origin.z], vor.x.atan2(vor.z), if am_boden { 0. } else { 1. });
        // Only a beast on its own feet can step aside. Leave one being lifted in the hands.
        if frei {
            if t.lage.is_some() {
                let d = (t.blick - sah).sin().atan2((t.blick - sah).cos());
                t.blick = sah + d.clamp(-4. * zeit, 4. * zeit);
                let l = abstand(von, t.ort);
                if l > 3.5 * zeit {
                    t.ort = [0, 1].map(|i| von[i] + (t.ort[i] - von[i]) * 3.5 * zeit / l);
                }
            }
            self.nachbarn.weiche(&mut t, &self.mauern.hof, welt, von, sah, zeit);
            weg = if t.lage.is_some() { abstand(t.ort, von) } else { 0. };
            let y = welt.boden_hoehe(t.ort);
            let y = t.lage.map_or(y, |l| y.clamp(l.0.y - 2.5 * zeit, l.0.y + 2.5 * zeit));
            lage = Transform3D::new(Basis::from_axis_angle(Vector3::UP, t.blick), Vector3::new(t.ort[0], y, t.ort[1]));
        }
        t.lage = Some((lage.origin, t.blick));
        if zeigt {
            t.knoten.set_transform(lage * Transform3D::new(Basis::from_scale(Vector3::ONE * t.groesse * gross.clamp(0.05, 1.)), Vector3::ZERO));
        }
        let schritt = match clip {
            "gehen" => t.sorte.tempo().0,
            "rennen" => t.sorte.tempo().1,
            _ => 0.,
        };
        t.zeigt = zeigt;
        t.v = weg / zeit.max(0.001);
        t.tritt(welt, feld, zeit);
        t.bewege(if schritt > 0. { weg / (schritt * t.groesse) } else { zeit / t.groesse.sqrt() }, zeigt);
        self.gaeste.insert(id, t);
    }
    /// The head of a guest, and where he looks.
    pub fn kopf(&self, id: u32) -> Option<(Vector3, f32)> {
        let t = self.gaeste.get(&id).filter(|t| t.sichtbar)?;
        let k = t.knoten.find_children_ex("*").type_("Skeleton3D").owned(false).done().iter_shared().next()?.cast::<Skeleton3D>();
        let i = ["head", "kopf"].iter().map(|n| k.find_bone(&format!("{}_{n}", t.sorte.name()))).find(|i| *i >= 0)?;
        Some((k.get_global_transform() * k.get_bone_global_pose(i).origin, t.lage?.1))
    }
}
