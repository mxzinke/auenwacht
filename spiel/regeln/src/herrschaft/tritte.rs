//! The ways the feet of their villages have worn. Nobody walks there while nobody looks, so they follow from where the doors are.
use crate::bauen::Art::*;
use crate::{Ort, Welt, abstand};
use std::collections::BTreeMap;

/// Metres between two steps of a way.
const SCHRITT: f32 = 0.6;
/// So far the way out of the village can be seen before it is lost in the grass.
const HINAUS: f32 = 52.;

/// A way as it grows: each step knows the one before it, and how many doors lie behind it.
struct Tritt {
    ort: Ort,
    vor: usize,
    tueren: f32,
}
impl Welt {
    /// The fields under the ways of this village and how worn they are, 0 to 1. From the gate of the castle they branch from door to door:
    /// everybody goes the shortest way to where somebody has gone before.
    pub fn fremde_tritte(&self, nr: u8) -> Vec<(usize, f32)> {
        let Some(h) = self.herrschaft(nr) else { return vec![] };
        let Some(burg) = h.dorf.bauten.first() else { return vec![] };
        let tor = burg.tuer();
        let mut baum = vec![Tritt { ort: tor, vor: 0, tueren: 0. }];
        // The way to us leaves the village, and most of them walk on it first.
        let hinaus = self.bauten.first().and_then(|b| self.karte.suche(tor, b.tuer())).unwrap_or_default();
        self.tritt(&mut baum, 0, &hinaus, |t| (3. * (1.2 - t / HINAUS)).min(2.4), HINAUS);
        let mut haeuser: Vec<_> = h.dorf.bauten[1..].iter().filter(|b| b.wehr.is_none() && b.fortschritt() > 0.).collect();
        haeuser.sort_by(|a, b| abstand(a.tuer(), tor).total_cmp(&abstand(b.tuer(), tor)));
        for b in haeuser {
            let o = b.tuer();
            let k = (0..baum.len()).min_by(|&i, &j| abstand(baum[i].ort, o).total_cmp(&abstand(baum[j].ort, o))).unwrap();
            let mut weg = self.karte.suche(baum[k].ort, o).unwrap_or_default();
            // To a field one goes as far as its edge.
            if matches!(b.art, Acker | Weide) {
                weg.truncate(weg.iter().position(|&p| b.drin(p, 0.4)).unwrap_or(weg.len()));
            }
            self.tritt(&mut baum, k, &weg, |_| 1., f32::MAX);
        }
        let mut felder = BTreeMap::<usize, f32>::new();
        for t in &baum {
            if let Some(f) = self.land.feld(t.ort) {
                let g = felder.entry(f).or_default();
                *g = g.max((0.26 + 0.11 * t.tueren.sqrt() * t.tueren.min(1.)).min(0.66));
            }
        }
        felder.into_iter().collect()
    }
    /// Lays one way from step `k` on. `last`: how much it is used at this many metres.
    fn tritt(&self, baum: &mut Vec<Tritt>, k: usize, weg: &[Ort], last: impl Fn(f32) -> f32, bis: f32) {
        let (mut vor, mut da, mut weit) = (k, baum[k].ort, 0.);
        'weg: for &ziel in weg {
            while abstand(da, ziel) > 0.05 {
                let t = (SCHRITT / abstand(da, ziel)).min(1.);
                da = [da[0] + (ziel[0] - da[0]) * t, da[1] + (ziel[1] - da[1]) * t];
                weit += SCHRITT;
                if weit > bis {
                    break 'weg;
                }
                baum.push(Tritt { ort: da, vor, tueren: last(weit) });
                vor = baum.len() - 1;
            }
        }
        // Whoever comes from here walks on what was there before.
        let mut i = k;
        while bis == f32::MAX && i != baum[i].vor {
            baum[i].tueren += 1.;
            i = baum[i].vor;
        }
    }
}
#[test]
fn von_jeder_tuer_fuehrt_ein_pfad_zum_tor() {
    let mut w = Welt::gross(5003);
    if w.herrschaften.liste.is_empty() {
        w.sitze_beziehen(false);
    }
    for h in &w.herrschaften.liste {
        let anfang = std::time::Instant::now();
        let v = w.fremde_tritte(h.nr);
        println!("TRITTE {} {} Felder in {:.1?}", h.name, v.len(), anfang.elapsed());
        assert!(v.iter().all(|x| (0. ..0.7).contains(&x.1)));
        // They hang together: whoever starts at the gate and stays on them reaches every house.
        let n = w.land.raster.n();
        let da: std::collections::HashSet<usize> = v.iter().map(|x| x.0).collect();
        let tor = w.land.feld(h.dorf.bauten[0].tuer()).unwrap();
        let (mut offen, mut war) = (vec![tor], std::collections::HashSet::from([tor]));
        while let Some(f) = offen.pop() {
            for g in [f - 1, f + 1, f - n, f + n, f - n - 1, f - n + 1, f + n - 1, f + n + 1] {
                if da.contains(&g) && war.insert(g) {
                    offen.push(g);
                }
            }
        }
        assert_eq!(war.len(), da.len(), "{}", h.name);
        let heim = h.dorf.bauten.iter().filter(|b| b.art == Wohnhaus);
        let nah = heim.clone().filter(|b| war.iter().any(|&f| abstand(w.land.ort(f), b.tuer()) < 2.)).count();
        assert!(nah * 10 >= heim.count() * 9, "{}: {nah}", h.name);
    }
}
