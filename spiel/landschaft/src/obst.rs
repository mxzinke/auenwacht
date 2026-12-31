//! Fruit trees and birches beside the houses, the lime tree on the market square. They belong to the picture alone: nobody fells them, and they give way when something is built.
use crate::form::OBST;
use regeln::{Art, Bau, Baum, Ort, TAG, Welt, Zufall, abstand, hof::Stueck};
use std::{cell::OnceCell, f32::consts::TAU};

/// Days until a freshly planted tree is grown.
const WACHSEN: f32 = 6.;
/// The broad crown.
const LINDE: u8 = 1;
/// At most so far from the wall, and so far from any tree of the wood.
const AUS: f32 = 10.;
const NAH: f32 = 3.2;
struct Hausbaum {
    haus: u32,
    baum: Baum,
    reif: f32,
    wuchs: f32,
}
#[derive(Default)]
pub struct Obst {
    baeume: Vec<Hausbaum>,
    kennung: Option<u64>,
    zeit: f64,
    grosse: Vec<(u32, Ort)>,
}

fn zahl(b: &Bau) -> usize {
    match b.art {
        Art::Bauernhof => 5,
        Art::Wohnhaus | Art::Uferhaus | Art::Muehle | Art::Taverne => 2,
        Art::Handwerkerhaus | Art::Forsthuette => 1,
        _ => 0,
    }
}
/// Nobody weaves or drinks in the leaves of an apple tree: the street before workshop and tavern stays open, as wide as a crown.
fn vor_der_front(b: &Bau, o: Ort) -> bool {
    let [w, t] = b.mass().map(|m| m / 2.);
    let (s, c) = b.dreh.sin_cos();
    let d = [o[0] - b.ort[0], o[1] - b.ort[1]];
    let (quer, vor) = (d[0] * c - d[1] * s, d[0] * s + d[1] * c);
    matches!(b.art, Art::Handwerkerhaus | Art::Taverne | Art::Gaestehaus) && quer.abs() < w + 2.5 && vor > 0. && vor < t + 6.5
}
/// What stands around while planting. A yard is worked out once, not for every tree and every try.
struct Umfeld<'a> {
    welt: &'a Welt,
    hoefe: Vec<OnceCell<Vec<Stueck>>>,
}
impl<'a> Umfeld<'a> {
    fn neu(welt: &'a Welt) -> Self {
        Self { welt, hoefe: vec![OnceCell::new(); welt.bauten.len()] }
    }
    /// The trees of the wood that anything planted at this house could come too close to.
    fn nachbarn(&self, haus: &Bau) -> Vec<Ort> {
        let m = haus.art.plan().mass;
        let weit = (m[0] * 0.62 + AUS).hypot(m[1] * 0.62 + AUS) + NAH;
        self.welt.land.baeume.iter().filter(|b| b.gefaellt.is_none() && abstand(b.ort, haus.ort) <= weit).map(|b| b.ort).collect()
    }
    fn frei(&self, haus: &Bau, nachbarn: &[Ort], o: Ort) -> bool {
        let land = &self.welt.land;
        let (tuer, d) = (haus.tuer(), [o[0] - haus.ort[0], o[1] - haus.ort[1]]);
        let vorn = [tuer[0] - haus.ort[0], tuer[1] - haus.ort[1]];
        // Not before the door, and never on the way to it.
        let weit = vorn[0].hypot(vorn[1]).max(0.1);
        let (vor, quer) = ((d[0] * vorn[0] + d[1] * vorn[1]) / weit, (d[0] * vorn[1] - d[1] * vorn[0]) / weit);
        let gegend = crate::karte::Gegend::von(land);
        let pfad = |x: f32, z: f32| gegend.feld([o[0] + x, o[1] + z]).is_none_or(|f| land.pfad[f] > 0.22 || land.belag[f] > 0);
        !(vor > 0. && quer.abs() < 3.2)
            && land.y(o) > 1.1
            && land.steil(o) < 0.4
            && !land.ist_fels(o)
            // High up the valley a brook can still run through the orchard. Leave the roots on the bank.
            && !land.im_bach(o)
            && !land.am_bach(o, 0.6)
            && ![(0., 0.), (1.2, 0.), (-1.2, 0.), (0., 1.2), (0., -1.2)].into_iter().any(|(x, z)| pfad(x, z))
            && nachbarn.iter().all(|&b| abstand(b, o) > NAH)
            && !self.verbaut(o)
    }
    fn verbaut(&self, o: Ort) -> bool {
        // Nor with its roots in a grave.
        self.welt.am_grab(o, 0.9)
            || self.welt.bauten.iter().zip(&self.hoefe).any(|(b, hof)| {
                // Nor in the cabbage, through the hen house or over a bench.
                let im_hof = || abstand(b.ort, o) < 20. && hof.get_or_init(|| self.welt.hof(b)).iter().any(|s| s.drin(o, 1.1));
                // The crown needs room beside a turret too.
                let am_turm = b.eckturm() && abstand(b.welt([3., 4.]), o) < 4.2;
                b.drin(o, if b.art == Art::Weg { 0.9 } else { 2.2 }) || am_turm || vor_der_front(b, o) || b.im_garten(o, 1.) || im_hof()
            })
    }
}

impl Obst {
    /// The trees as the wood draws them, after its own.
    pub fn baeume(&self) -> impl Iterator<Item = &Baum> {
        self.baeume.iter().map(|b| &b.baum)
    }
    /// The fruit trees that bear, and whose they are.
    pub fn grosse(&self) -> &[(u32, Ort)] {
        &self.grosse
    }
    pub fn zeige(&mut self, welt: &Welt, dt: f32) {
        let kennung = welt.bauten.iter().fold((welt.bauten.len() + (welt.graeber.len() + welt.fremde_graeber.len() << 20)) as u64, |k, b| {
            k.wrapping_mul(1099511628211) ^ (b.id as u64 * 2 + b.fertig() as u64)
        });
        let anfang = self.kennung.is_none();
        if self.kennung != Some(kennung) {
            self.kennung = Some(kennung);
            self.pflanze(welt, anfang);
        }
        let tage = if anfang { 0. } else { ((welt.zeit - self.zeit) / TAG as f64).max(0.) as f32 };
        self.zeit = welt.zeit;
        for b in &mut self.baeume {
            if let Some(t) = &mut b.baum.gefaellt {
                *t += dt;
                b.baum.arbeit = 2.2 - *t;
            } else if b.baum.wuchs < b.reif {
                // In steps, so that the wood need not touch them in every picture.
                b.wuchs += tage * b.reif / WACHSEN;
                if b.wuchs > b.baum.wuchs + 0.012 {
                    b.baum.wuchs = b.wuchs.min(b.reif);
                }
            }
        }
        self.baeume.retain(|b| b.baum.gefaellt.is_none_or(|t| t < 48.));
        self.grosse.clear();
        self.grosse.extend(self.baeume.iter().filter(|b| b.baum.form == OBST as u8 && b.baum.gefaellt.is_none() && b.baum.wuchs > 0.7).map(|b| (b.haus, b.baum.ort)));
    }
    fn pflanze(&mut self, welt: &Welt, gross: bool) {
        let um = Umfeld::neu(welt);
        for b in &mut self.baeume {
            // When the house goes, its trees stay: nobody fells what is in nobody's way.
            let haus = welt.bauten.iter().any(|h| h.id == b.haus && !h.abriss());
            if b.baum.gefaellt.is_none() && (!haus || b.baum.form != LINDE) && um.verbaut(b.baum.ort) {
                (b.baum.gefaellt, b.baum.sturz) = (Some(0.), b.baum.dreh);
            }
        }
        for h in welt.bauten.iter().filter(|b| b.fertig()) {
            let wuchs = |klein: f32, reif: f32| {
                if !gross {
                    return klein;
                }
                let tage = h.fertig_seit.map_or(WACHSEN, |t| ((welt.zeit - t) / TAG as f64).max(0.) as f32);
                (klein + tage * reif / WACHSEN).min(reif)
            };
            if h.art == Art::Marktplatz && !self.baeume.iter().any(|b| b.haus == h.id) {
                // Planted as a young tree, for the first market has to have its shade.
                let wuchs = wuchs(0.4, 0.8);
                self.baeume.push(Hausbaum { haus: h.id, baum: Baum::neu(h.welt(regeln::markt::LINDE), LINDE, h.dreh, wuchs), reif: 0.8, wuchs });
            }
            let soll = zahl(h);
            let mut z = Zufall(h.saat ^ 0x0b57);
            let hat = self.baeume.iter().filter(|b| b.haus == h.id && b.baum.gefaellt.is_none()).count();
            let m = h.art.plan().mass;
            let mut fehlt = soll.saturating_sub(hat);
            if fehlt == 0 {
                continue;
            }
            let nachbarn = um.nachbarn(h);
            // An orchard keeps to one side of the farm.
            let seite = z.zahl() * TAU;
            for i in 0..60 {
                if fehlt == 0 {
                    break;
                }
                let a = if soll > 2 { seite + z.zwischen(-1.1, 1.1) + (i / 15) as f32 * 1.6 } else { z.zahl() * TAU };
                let aus = z.zwischen(2.2, if soll > 2 { AUS } else { 4.6 });
                let p = h.welt([a.sin() * (m[0] * 0.62 + aus), a.cos() * (m[1] * 0.62 + aus)]);
                let (birke, k, dreh) = (soll <= 2 && z.zahl() < 0.4, z.zwischen(0.82, 1.08), z.zahl() * TAU);
                if self.baeume.iter().any(|b| abstand(b.baum.ort, p) < 3.9) || !um.frei(h, &nachbarn, p) {
                    continue;
                }
                let reif = if birke { 0.66 * k } else { k };
                let wuchs = wuchs(0.05, reif);
                self.baeume.push(Hausbaum { haus: h.id, baum: Baum::neu(p, if birke { 2 } else { OBST as u8 }, dreh, wuchs), reif, wuchs });
                fehlt -= 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn baeume_wachsen_und_weichen() {
        let mut w = Welt::neu(3);
        let mut o = Obst::default();
        o.zeige(&w, 0.);
        assert!(!o.baeume.is_empty() && o.baeume.iter().all(|b| b.baum.wuchs == b.reif && !Umfeld::neu(&w).verbaut(b.baum.ort)));
        assert!(o.baeume.iter().all(|b| b.baum.form == LINDE || !w.land.im_bach(b.baum.ort) && !w.land.am_bach(b.baum.ort, 0.6)));
        // A new house gets saplings, and they need their days.
        let alt = o.baeume.len();
        let weide = |p: &Ort| {
            let land = &w.land;
            land.y(*p) > 1.3 && land.steil(*p) < 0.2 && w.bauten.iter().all(|b| abstand(b.ort, *p) > 20.) && land.baeume.iter().all(|b| abstand(b.ort, *p) > 9.)
        };
        let platz = (0..3600).map(|i| [(i % 60) as f32 * 3. - 90., (i / 60) as f32 * 3. - 90.]).find(weide).unwrap();
        let id = w.stelle_hin(Art::Wohnhaus, platz, 0.);
        w.bau_mut(id).unwrap().stelle_bau(1., None);
        o.zeige(&w, 0.1);
        assert!(o.baeume.len() > alt && o.baeume.iter().filter(|b| b.haus == id).all(|b| b.baum.wuchs < 0.1));
        // A garden opened a day later must be as young as if the game had kept running.
        let seit = w.zeit;
        w.bau_mut(id).unwrap().fertig_seit = Some(seit);
        w.zeit += TAG as f64;
        o.zeige(&w, 0.1);
        let jung = |o: &Obst| o.baeume.iter().find(|b| b.haus == id).unwrap().baum.wuchs;
        let mut geladen = Obst::default();
        geladen.zeige(&w, 0.);
        assert!((jung(&geladen) - jung(&o)).abs() < 0.001);
        for _ in 0..40 {
            w.zeit += TAG as f64 / 5.;
            o.zeige(&w, 0.1);
        }
        assert!(o.baeume.iter().all(|b| b.baum.wuchs == b.reif));
        assert!(o.baeume.iter().all(|b| w.bauten.iter().all(|h| !h.im_garten(b.baum.ort, 0.5))));
        // Whoever builds on the spot fells the tree.
        let ort = o.baeume.iter().find(|b| b.haus == id).unwrap().baum.ort;
        w.stelle_hin(Art::Holzfaeller, ort, 0.);
        o.zeige(&w, 0.1);
        assert!(o.baeume.iter().any(|b| b.baum.ort == ort && b.baum.gefaellt.is_some()));
        for _ in 0..500 {
            o.zeige(&w, 0.1);
        }
        assert!(o.baeume.iter().all(|b| b.baum.ort != ort));
    }
}
