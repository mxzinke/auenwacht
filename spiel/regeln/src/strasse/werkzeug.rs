//! Geometry and quantities shared between the road tool and the order it places.
use super::*;

impl Welt {
    /// An existing road or doorway takes precedence over a trodden trail.
    pub fn weganschluss(&self, netz: &Wegenetz, p: Ort) -> Option<Ort> {
        if let Some(q) = self.anschluss_bei(p) {
            return Some(q);
        }
        let ((_, s), z) = netz.kanten.iter().map(|(_, _, z)| (naechster(z, p), z)).filter(|x| x.0.0 < 1.6).min_by(|a, b| a.0.0.total_cmp(&b.0.0))?;
        let l = laenge(z);
        let s = if s < 1.5 {
            0.
        } else if l - s < 1.5 {
            l
        } else {
            s
        };
        Some(punkt(z, s).0)
    }
    /// Only the player's route prefers to go around trees. The main street keeps its course.
    pub fn handwege(&self, von: Ort) -> impl FnMut(Ort) -> Vec<Ort> + '_ {
        let mut g = self.gelaende();
        for b in self.land.baeume.iter().filter(|b| b.gefaellt.is_none()) {
            if let Some(f) = self.land.feld(b.ort) {
                g.zu[f] = true;
            }
        }
        move |nach| {
            let mut z = self.trasse_mit(&mut g, von, &[nach]).unwrap_or_else(|| gleichmaessig(&[von, nach], 1.));
            if let Some(p) = z.last_mut() {
                *p = nach;
            }
            z
        }
    }
    pub fn wegbruecken(&self, v: &Vorschlag) -> Vec<Bruecke> {
        let mut aus = vec![];
        for z in &v.neu {
            self.land.querungen(z, Some(v.decke), &mut aus);
        }
        aus
    }
    pub(super) fn abtrag(&self, zug: &[Ort], decke: Decke) -> Vec<Vec<Ort>> {
        let hier = |p: Ort| self.land.strassen.iter().any(|s| s.decke == decke && naechster(&s.punkte, p).0 < 0.7);
        ohne(&gleichmaessig(zug, 1.), |p| !hier(p))
    }
    pub fn weg_ertrag(&self, zuege: &[Vec<Ort>]) -> (f32, Vorrat) {
        let mut ertrag = Vorrat::default();
        let mut meter = 0.;
        for zug in zuege {
            for decke in [Decke::Pflaster, Decke::Kies] {
                for z in self.abtrag(zug, decke) {
                    meter += laenge(&z);
                    for t in self.stuecke(&z) {
                        let preis = Vorrat::von(&kosten(laenge(&t), decke, self.ueber_bach(&t)));
                        preis.abriss_ertrag(&mut ertrag);
                    }
                }
            }
        }
        (meter, ertrag)
    }
}

impl Wegenetz {
    /// Smooth the raster steps once while preparing the network for the mouse.
    pub fn glaetten(&mut self) {
        for (_, _, z) in &mut self.kanten {
            *z = rund(z, 8, |_| true);
        }
    }
}
