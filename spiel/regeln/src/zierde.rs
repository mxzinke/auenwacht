//! What gathers along a paved road by itself: lanterns, benches, flowers, guard stones, a bit of fence.
//! It follows from the roads and houses alone, so nothing of it is saved.
use crate::land::Land;
use crate::strasse::{Decke, laenge, naechster, punkt};
use crate::{Art, Ort, Welt, abstand};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Zierde {
    Laterne,
    Bank,
    Blumen,
    Prellstein,
    Zaun,
}
#[derive(Clone, Copy, Debug)]
pub struct AmWeg {
    /// Follows from the place, so that a new road elsewhere moves nothing.
    pub id: u64,
    pub was: Zierde,
    pub ort: Ort,
    /// It faces the road.
    pub dreh: f32,
}
const SCHRITT: f32 = 6.5;

fn los(p: Ort) -> u64 {
    let n = ((p[0] * 2.).round() as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ ((p[1] * 2.).round() as i64 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    let n = (n ^ (n >> 31)).wrapping_mul(0xD6E8_FEB8_6659_FD93);
    n ^ (n >> 32)
}
impl Welt {
    /// Is there room for something `r` wide beside the road?
    fn am_rand_frei(&self, p: Ort, r: f32) -> bool {
        let rund = [[0., 0.], [r, 0.], [-r, 0.], [0., r], [0., -r]].map(|d: Ort| [p[0] + d[0], p[1] + d[1]]);
        rund.iter().all(|&q| self.strasse_frei(q).is_ok() && self.land.fest(q) == 0 && !self.land.im_bach(q) && Land::feld(q).is_some_and(|f| self.land.pfad[f] < 0.38))
            && !self
                .bauten
                .iter()
                .any(|b| b.drin(p, r) || b.art != Art::Weg && abstand(b.tuer(), p) < 1.6 + r || b.art == Art::Weg && naechster(&b.zug, p).0 < b.decke.breite() / 2. + r)
            && !self.bruecken().iter().any(|b| naechster(&[b.von, b.nach], p).0 < 2.8 + r)
            && !self.land.baeume.iter().any(|b| abstand(b.ort, p) < 0.7 + r)
    }
    pub fn zierde(&self) -> Vec<AmWeg> {
        let mut aus: Vec<AmWeg> = vec![];
        let ecken: Vec<Ort> = self
            .bauten
            .iter()
            .filter(|b| b.fertig() && !b.art.reihe() && !b.art.offen() && b.art != Art::Burg && !b.art.burgteil())
            .flat_map(|b| {
                let m = b.art.plan().mass;
                [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)].map(|(x, z)| b.welt([x * (m[0] / 2. + 0.28), z * (m[1] / 2. + 0.28)]))
            })
            .collect();
        for s in self.land.strassen.iter().filter(|s| s.decke == Decke::Pflaster) {
            let l = laenge(&s.punkte);
            // Wheels cut corners: a stone keeps them off the wall.
            for &e in &ecken {
                let (d, _) = naechster(&s.punkte, e);
                let frei = d - s.decke.breite() / 2.;
                if (0.1..0.9).contains(&frei) && self.land.fest(e) == 0 && aus.iter().all(|a| abstand(a.ort, e) > 0.8) {
                    aus.push(AmWeg { id: los(e), was: Zierde::Prellstein, ort: e, dreh: (los(e) % 6) as f32 });
                }
            }
            for i in 0..(l / SCHRITT) as usize {
                let (m, dreh) = punkt(&s.punkte, (i as f32 + 0.5) * SCHRITT);
                let n = los(m);
                let seite = if n & 1 == 0 { 1. } else { -1. };
                for seite in [seite, -seite] {
                    let quer = dreh + seite * std::f32::consts::FRAC_PI_2;
                    let am = |ab: f32, laengs: f32| {
                        let w = s.decke.breite() / 2. + ab;
                        [m[0] + quer.sin() * w + dreh.sin() * laengs, m[1] + quer.cos() * w + dreh.cos() * laengs]
                    };
                    let schon = |p: Ort, was: Zierde| aus.iter().any(|a| abstand(a.ort, p) < if a.was == was { if was == Zierde::Laterne { 11.5 } else { 16. } } else { 2.4 });
                    let licht = am(0.62, 0.);
                    let blick = quer + std::f32::consts::PI;
                    if !schon(licht, Zierde::Laterne) && self.am_rand_frei(licht, 0.3) {
                        aus.push(AmWeg { id: los(licht), was: Zierde::Laterne, ort: licht, dreh: blick });
                        break;
                    }
                    let (was, ab, r) = match (n >> 8) % 10 {
                        0..=2 => (Zierde::Bank, 0.85, 0.75),
                        3..=5 => (Zierde::Blumen, 0.75, 0.42),
                        6 => (Zierde::Zaun, 1.05, 0.9),
                        _ => break,
                    };
                    let p = am(ab, 0.);
                    if schon(p, was) || !self.am_rand_frei(p, r) {
                        continue;
                    }
                    aus.push(AmWeg { id: los(p), was, ort: p, dreh: blick });
                    if was == Zierde::Zaun {
                        for k in [-2., 2., 4.] {
                            let q = am(ab, k);
                            if self.am_rand_frei(q, r) && (naechster(&s.punkte, q).0 - s.decke.breite() / 2. - ab).abs() < 0.12 && aus.iter().all(|a| abstand(a.ort, q) > 1.9) {
                                aus.push(AmWeg { id: los(q), was, ort: q, dreh: blick });
                            }
                        }
                    }
                    break;
                }
            }
        }
        aus
    }
}
