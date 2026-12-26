use super::*;
use crate::land::{Land, N};
use std::f32::consts::TAU;

#[test]
fn der_grund_kennt_die_grenze_wie_feld_fuer_feld() {
    for saat in 1..7 {
        let mut w = Welt::neu(saat);
        for k in 0..3 {
            let n = w.land.gebiete.len();
            w.land.gebiete[(saat as usize * 5 + k * 3) % n].eigen = true;
            let g = w.grund_neu();
            for f in 0..N * N {
                let p = Land::ort(f);
                let eigen = |p: Ort| w.land.gebiete[w.land.gebiet(p)].eigen;
                let unser = eigen(p) || (0..8).any(|k| eigen([p[0] + 8. * (k as f32 * TAU / 8.).sin(), p[1] + 8. * (k as f32 * TAU / 8.).cos()]));
                assert!(unser == (g[f] != Grund::Fremd) || g[f] == Grund::Voll, "valley {saat} at {p:?}");
            }
        }
    }
}
