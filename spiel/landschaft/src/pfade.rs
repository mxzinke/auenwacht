//! From footsteps on single fields to winding bands of sand: smooths the trodden map along its own course.
use crate::karte::{Gegend, KACHEL};

/// The map of the ways has two points a metre.
pub const M: usize = 2;
/// So many fields around it have a say in how a tile looks.
pub const RAND: usize = 24;

/// Centre, turn and size of a house.
pub type Haus = ([f32; 2], f32, [f32; 2]);
/// Some tiles that lie together, and everything around them that shows on them.
pub struct Fenster {
    kacheln: Vec<usize>,
    gegend: Gegend,
    /// The first field of the window and how many it has.
    von: [usize; 2],
    mass: [usize; 2],
    pfad: Vec<f32>,
    /// 0 sand, 1 gravel, 2 paving.
    belag: Vec<u8>,
    /// How dark it is under the trees, and rock and brooks.
    wald: Vec<f32>,
    fels: Vec<f32>,
    haeuser: Vec<Haus>,
    /// Flowers and tall grass where nobody lives.
    wild: Vec<[f32; 3]>,
    /// Contact shade, two points a metre.
    schatten: Vec<u8>,
}
/// One tile of both maps.
#[derive(Clone)]
pub struct Teil {
    pub kachel: usize,
    /// Red: how far inside a path, green: contact shade, blue: forest, alpha: rock and brooks.
    pub wege: Vec<u8>,
    /// Red: worn grass, green: near houses, blue: flowers, alpha: tall grass.
    pub garten: Vec<u8>,
}
impl Fenster {
    #[allow(clippy::too_many_arguments)]
    pub fn neu(gegend: Gegend, kacheln: Vec<usize>, pfad: &[f32], belag: &[u8], daten: &[u8], haeuser: &[Haus], wild: &[[f32; 3]], schatten: &[u8]) -> Self {
        let n = gegend.n;
        let breit = n / KACHEL;
        let spanne = |k: fn(usize, usize) -> usize| {
            let l = kacheln.iter().map(|&i| k(i, breit));
            let (a, b) = (l.clone().min().unwrap_or(0) * KACHEL, (l.max().unwrap_or(0) + 1) * KACHEL);
            (a.saturating_sub(RAND), (b + RAND).min(n))
        };
        let ((x0, x1), (z0, z1)) = (spanne(|i, b| i % b), spanne(|i, b| i / b));
        fn aus<T: Copy>(d: &[T], b: usize, [x0, x1, z0, z1]: [usize; 4]) -> Vec<T> {
            (z0..z1).flat_map(|z| &d[z * b + x0..z * b + x1]).copied().collect()
        }
        let hier = [x0, x1, z0, z1];
        let kanal = |k: usize| (z0..z1).flat_map(|z| (x0..x1).map(move |x| f32::from(daten[4 * (z * n + x) + k]))).collect();
        let nah = |(o, _, m): &&Haus| {
            let (r, [x, z]) = (m[0].hypot(m[1]) / 2. + 16., gegend.ab_ecke(*o));
            x + r > x0 as f32 && x - r < x1 as f32 && z + r > z0 as f32 && z - r < z1 as f32
        };
        // Slabs in the grass lie bare where no foot has brought earth, and look less of a rock than the cliffs.
        let mut fels: Vec<f32> = kanal(3);
        let platten = (z0..z1).flat_map(|z| (x0..x1).map(move |x| wild[z * n + x][2]));
        fels.iter_mut().zip(platten).filter(|(_, p)| *p > 0.).for_each(|(f, p)| *f = f.max(p * 150.));
        Self {
            gegend,
            von: [x0, z0],
            mass: [x1 - x0, z1 - z0],
            pfad: aus(pfad, n, hier),
            belag: aus(belag, n, hier),
            wald: kanal(2),
            fels,
            haeuser: haeuser.iter().filter(nah).copied().collect(),
            wild: aus(wild, n, hier),
            schatten: aus(schatten, n * M, hier.map(|v| v * M)),
            kacheln,
        }
    }
}

fn stufe(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn weich(a: &[f32], n: usize, s: f32) -> Vec<f32> {
    let r = (2.6 * s).ceil() as usize;
    let mut kern: Vec<f32> = (0..=2 * r).map(|i| (-(i as f32 - r as f32).powi(2) / (2. * s * s)).exp()).collect();
    let summe: f32 = kern.iter().sum();
    kern.iter_mut().for_each(|k| *k /= summe);
    let mut quer = vec![0.; a.len()];
    let mut aus = vec![0.; a.len()];
    let mut breit = Vec::with_capacity(n + 2 * r);
    for (von, nach) in a.chunks_exact(n).zip(quer.chunks_exact_mut(n)) {
        if von.iter().all(|v| *v == 0.) {
            continue;
        }
        // Beyond the edge it goes on as at the edge.
        breit.clear();
        breit.extend(std::iter::repeat_n(von[0], r).chain(von.iter().copied()).chain(std::iter::repeat_n(von[n - 1], r)));
        for (k, reihe) in kern.iter().zip(breit.windows(n)) {
            nach.iter_mut().zip(reihe).for_each(|(z, v)| *z += k * v);
        }
    }
    let voll: Vec<bool> = quer.chunks_exact(n).map(|z| z.iter().any(|v| *v != 0.)).collect();
    for (y, nach) in aus.chunks_exact_mut(n).enumerate() {
        for (i, k) in kern.iter().enumerate() {
            let z = (y + i).saturating_sub(r).min(voll.len() - 1);
            if voll[z] {
                nach.iter_mut().zip(&quer[z * n..][..n]).for_each(|(z, v)| *z += k * v);
            }
        }
    }
    aus
}

/// Paints the tiles of one window.
pub fn male(q: &Fenster) -> Vec<Teil> {
    let [n, hoch] = q.mass;
    let probe = |a: &[f32], x: f32, y: f32| {
        let (x, y) = (x.clamp(0., n as f32 - 1.001), y.clamp(0., hoch as f32 - 1.001));
        let (i, j) = (x as usize, y as usize);
        let (u, v) = (x - i as f32, y - j as f32);
        let k = j * n + i;
        (a[k] * (1. - u) + a[k + 1] * u) * (1. - v) + (a[k + n] * (1. - u) + a[k + n + 1] * u) * v
    };
    let (wald, fels) = (weich(&q.wald, n, 1.), weich(&q.fels, n, 0.9));
    let spur = weich(&q.pfad, n, 0.8);
    let form = weich(&q.pfad, n, 1.2);
    let umfeld = weich(&q.pfad, n, 5.);
    let belag = weich(&q.belag.iter().map(|b| f32::from(*b > 0)).collect::<Vec<_>>(), n, 0.9);
    // The structure tensor tells which way a trail runs.
    let steigung = |f: fn(f32, f32) -> f32| {
        let mut a = vec![0.; n * hoch];
        for y in 1..hoch - 1 {
            for x in 1..n - 1 {
                let i = y * n + x;
                a[i] = f((form[i + 1] - form[i - 1]) * 0.5, (form[i + n] - form[i - n]) * 0.5);
            }
        }
        weich(&a, n, 2.)
    };
    let (xx, xy, yy) = (steigung(|x, _| x * x), steigung(|x, y| x * y), steigung(|_, y| y * y));
    let lauf: Vec<[f32; 2]> = (0..n * hoch)
        .map(|i| {
            // Where nobody walks no way has a course.
            if xx[i] == 0. && yy[i] == 0. {
                return [0., 1.];
            }
            let w = 0.5 * (2. * xy[i]).atan2(xx[i] - yy[i]) + std::f32::consts::FRAC_PI_2;
            [w.cos(), w.sin()]
        })
        .collect();
    let gewicht: [f32; 8] = std::array::from_fn(|k| (-((k + 1) as f32 / 5.).powi(2)).exp());
    let weg = |i: usize, j: usize| {
        // Where a point of the finer map lies on the coarser ones.
        let [x, y] = [i, j].map(|v| (v as f32 + 0.5) / M as f32 - 0.5);
        let mut p = [0, q.schatten[j * n * M + i], probe(&wald, x, y) as u8, probe(&fels, x, y) as u8];
        let rund = probe(&umfeld, x, y);
        if rund < 0.004 && probe(&belag, x, y) < 0.004 {
            return p;
        }
        // Average along the trail, so that steps of the grid and gaps between feet close.
        let (mut s, mut g, mut summe) = (probe(&spur, x, y), probe(&belag, x, y), 1.);
        for sinn in [1., -1.] {
            let (mut u, mut v) = (x, y);
            let mut alt: Option<[f32; 2]> = None;
            for w in gewicht {
                let [mut a, mut b] = lauf[((v + 0.5).clamp(0., hoch as f32 - 1.) as usize) * n + (u + 0.5).clamp(0., n as f32 - 1.) as usize];
                let um = alt.map_or(sinn, |d| if a * d[0] + b * d[1] < 0. { -1. } else { 1. });
                (a, b) = (a * um, b * um);
                alt = Some([a, b]);
                (u, v) = (u + a * 0.7, v + b * 0.7);
                s += w * probe(&spur, u, v);
                g += w * probe(&belag, u, v);
                summe += w;
            }
        }
        (s, g) = (s / summe, g / summe);
        // What counts is being walked on more than the ground beside it.
        let vorn = s / (rund + 0.085);
        let band = stufe(0.035, 0.26, s) * stufe(0.62, 1.45, vorn);
        p[0] = (255. * band.max(stufe(0.25, 0.75, g))) as u8;
        p
    };
    let matt = weich(&q.pfad, n, 2.4);
    let mut nah = vec![0f32; n * hoch];
    for (ort, dreh, mass) in &q.haeuser {
        let (s, c) = dreh.sin_cos();
        let o = q.gegend.in_feldern(*ort);
        let [x, z] = [0, 1].map(|k| o[k] - q.von[k] as f32);
        let r = mass[0].hypot(mass[1]) * 0.5 + 15.;
        for j in (z - r).max(0.) as usize..=((z + r).max(0.) as usize).min(hoch - 1) {
            for i in (x - r).max(0.) as usize..=((x + r).max(0.) as usize).min(n - 1) {
                let (u, v) = (i as f32 - x, j as f32 - z);
                let a = ((u * c - v * s).abs() - mass[0] * 0.5).max(0.);
                let b = ((v * c + u * s).abs() - mass[1] * 0.5).max(0.);
                let k = &mut nah[j * n + i];
                *k = k.max(stufe(14., 3., a.hypot(b)));
            }
        }
    }
    let garten = |i: usize, j: usize| {
        let i = j * n + i;
        let frei = 1. - nah[i];
        [
            (255. * stufe(0.03, 0.42, matt[i])) as u8,
            (255. * nah[i]) as u8,
            (255. * q.wild[i][0] * (0.55 + 0.45 * frei) * (1. - stufe(0.06, 0.3, matt[i]))) as u8,
            (255. * q.wild[i][1] * frei * (1. - stufe(0.03, 0.2, matt[i]))) as u8,
        ]
    };
    q.kacheln
        .iter()
        .map(|&k| {
            let b = q.gegend.n / KACHEL;
            let [x, z] = [0, 1].map(|i| [k % b, k / b][i] * KACHEL - q.von[i]);
            let feld =
                |mal: usize, tu: &dyn Fn(usize, usize) -> [u8; 4]| (z * mal..(z + KACHEL) * mal).flat_map(|j| (x * mal..(x + KACHEL) * mal).flat_map(move |i| tu(i, j))).collect();
            Teil { kachel: k, wege: feld(M, &weg), garten: feld(1, &garten) }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::karte::alle;
    const TAL: Gegend = Gegend::TAL;
    const N: usize = TAL.n;
    struct Quelle {
        pfad: Vec<f32>,
        belag: Vec<u8>,
        daten: Vec<u8>,
        haeuser: Vec<Haus>,
        schatten: Vec<u8>,
    }
    fn quelle() -> Quelle {
        Quelle { pfad: vec![0.; N * N], belag: vec![0; N * N], daten: vec![0; N * N * 4], haeuser: vec![], schatten: vec![0; N * N * M * M] }
    }
    impl Quelle {
        fn fenster(&self, kacheln: Vec<usize>) -> Fenster {
            Fenster::neu(TAL, kacheln, &self.pfad, &self.belag, &self.daten, &self.haeuser, &vec![[1., 1., 0.]; N * N], &self.schatten)
        }
        fn ganz(&self) -> [Vec<u8>; 2] {
            let (mut wege, mut garten) = (vec![0; N * N * M * M * 4], vec![0; N * N * 4]);
            for t in male(&self.fenster(alle(N).into_iter().collect())) {
                for (d, m, ziel) in [(&t.wege, M, &mut wege), (&t.garten, 1, &mut garten)] {
                    let b = N / KACHEL;
                    for (z, reihe) in d.chunks_exact(KACHEL * m * 4).enumerate() {
                        let ab = ((t.kachel / b * KACHEL * m + z) * N * m + t.kachel % b * KACHEL * m) * 4;
                        ziel[ab..ab + reihe.len()].copy_from_slice(reihe);
                    }
                }
            }
            [wege, garten]
        }
    }
    #[test]
    fn stufen_werden_zum_band() {
        let mut q = quelle();
        // Steps and a gap, the way feet leave them on the grid.
        for i in 60..180 {
            if i % 9 != 0 {
                q.pfad[(40 + i / 2) * N + i] = 0.5;
            }
        }
        let [wege, _] = q.ganz();
        let band = |x: f32, y: f32| wege[(((y + 0.5) * 2.) as usize * N * M + ((x + 0.5) * 2.) as usize) * 4];
        for i in 75..165 {
            // From here on the ground shader paints it solid, whatever its ragged edge does.
            assert!(band(i as f32, 40. + i as f32 / 2. - 0.25) > 128, "{i}");
            assert_eq!(band(i as f32, 48. + i as f32 / 2.), 0);
        }
    }
    #[test]
    fn eine_kachel_allein_sieht_aus_wie_im_ganzen() {
        let mut q = quelle();
        (0..N * N).for_each(|i| (q.daten[i * 4 + 2], q.daten[i * 4 + 3]) = ((i * 7 % 251) as u8, (i % 13 == 0) as u8 * 200));
        (0..4000).for_each(|i| q.pfad[i * 71 % (N * N)] = 0.7);
        (90..170).for_each(|i| q.belag[i * N + i] = 1);
        q.haeuser.push(([-3., 5.], 0.4, [8., 6.]));
        let ganz = male(&q.fenster(alle(N).into_iter().collect()));
        for k in [0, 27, 28, 36, 63] {
            let allein = male(&q.fenster(vec![k]));
            let mit = ganz.iter().find(|t| t.kachel == k).unwrap();
            let weit = |a: &[u8], b: &[u8]| a.iter().zip(b).map(|(a, b)| a.abs_diff(*b)).max().unwrap();
            assert!(weit(&allein[0].wege, &mit.wege) <= 1 && weit(&allein[0].garten, &mit.garten) <= 1, "Kachel {k}");
        }
        // And whatever changes near it reaches no further than the tiles that are painted again.
        q.pfad[100 * N + 100] += 0.3;
        let neu = male(&q.fenster(alle(N).into_iter().collect()));
        let anders: Vec<_> = neu.iter().zip(&ganz).filter(|(a, b)| a.wege != b.wege || a.garten != b.garten).map(|(a, _)| a.kachel).collect();
        let gemalt: Vec<_> = TAL.um(TAL.kachelmitte(27), KACHEL as f32 / 2. + RAND as f32 - 1.).collect();
        assert!(!anders.is_empty() && anders.iter().all(|k| gemalt.contains(k)), "{anders:?}");
    }
    #[test]
    fn wiese_ohne_leute_bleibt_wiese() {
        let mut q = quelle();
        q.haeuser.push(([0., 0.], 0.4, [8., 6.]));
        let [wege, garten] = q.ganz();
        assert!(wege.iter().all(|v| *v == 0));
        let g = |x: usize, y: usize| &garten[(y * N + x) * 4..][..4];
        assert!(g(128, 128)[1] > 250 && g(128, 128)[3] == 0);
        assert!(g(190, 128)[1] == 0 && g(190, 128)[3] == 255);
    }
}
