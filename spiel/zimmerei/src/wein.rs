//! Simple stand-ins. The positions of all fifteen vines come from the rules.
use super::*;

pub fn berg(mass: [f32; 2], stock: fn(u8) -> [f32; 2]) -> Bau {
    modell(mass, Los(21), |w, bau| {
        bau.stufen = vec![(0.05, "Reihen"), (0.25, "Pfähle"), (0.8, "Schnüre")];
        let fuss = |i| {
            let [x, z] = stock(i);
            V(x, 0., z)
        };
        for i in 0..15 {
            let p = fuss(i);
            w.rund(0.1 + 0.04 * i as f32, Balken, EICHE, p - Y * 0.3, p + Y * 1.65, 0.065);
            if i % 5 != 0 {
                for h in [0.7, 1.42] {
                    w.rund(0.8, Balken, HOLZ, fuss(i - 1) + Y * h, p + Y * h, 0.022);
                }
            }
            for j in 0..9 {
                let v = p + X * ((j % 3) as f32 - 1.) * 0.48 + Y * (0.6 + (j / 3) as f32 * 0.37);
                let d = if j % 2 == 0 { Z } else { -Z };
                w.pflanze(j / 3 * 2, |w| w.laub(v, v + Y * 0.26 + d * 0.17, V(0.19, 0.39, 0.045), 0.38));
            }
            w.pflanze([1, 3, 6, 11, 14][i as usize % 5], |w| {
                w.kranz(1., Pflanze, V(0.24, 0.05, 0.28), p + Z * 0.28 + X * 0.2, &[(0., 0.58), (0.14, 0.82), (0.1, 0.93), (0., 0.97)], 6);
            });
        }
    })
}

/// The brewer's open shed without his guild sign.
pub fn kelter(saat: u64) -> Bau {
    modell([5., 6.], Los(saat), |w, bau| {
        platz::sockel(w, Braukeller, 5., 6.);
        gewerbe::baue(w, bau, Braukeller);
    })
}
