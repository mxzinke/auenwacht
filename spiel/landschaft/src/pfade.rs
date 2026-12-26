//! From footsteps on single fields to winding bands of sand: smooths the trodden map along its own course.
use regeln::N;
use std::sync::Arc;

/// The map of the ways has two points a metre.
pub const FEIN: usize = 2;
pub const M: usize = N * FEIN;

#[derive(Clone)]
pub struct Quelle {
    pub pfad: Vec<f32>,
    /// 0 sand, 1 gravel, 2 paving.
    pub belag: Vec<u8>,
    /// Blue: forest, alpha: rock and brooks.
    pub daten: Vec<u8>,
    /// Centre, turn and size of the houses.
    pub haeuser: Vec<([f32; 2], f32, [f32; 2])>,
    /// Flowers and tall grass where nobody lives.
    pub wild: Arc<Vec<[f32; 2]>>,
    /// Forest and rock as they were painted last, as long as no tree has come or gone since.
    pub grund: Option<Arc<Vec<[u8; 2]>>>,
}
pub struct Karten {
    pub grund: Arc<Vec<[u8; 2]>>,
    pub wege: Vec<u8>,
    pub garten: Vec<u8>,
}

fn stufe(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub fn weich(a: &[f32], s: f32) -> Vec<f32> {
    let r = (2.6 * s).ceil() as usize;
    let mut kern: Vec<f32> = (0..=2 * r).map(|i| (-(i as f32 - r as f32).powi(2) / (2. * s * s)).exp()).collect();
    let summe: f32 = kern.iter().sum();
    kern.iter_mut().for_each(|k| *k /= summe);
    let mut quer = vec![0.; N * N];
    let mut aus = vec![0.; N * N];
    let mut breit = Vec::with_capacity(N + 2 * r);
    for (von, nach) in a.chunks_exact(N).zip(quer.chunks_exact_mut(N)) {
        if von.iter().all(|v| *v == 0.) {
            continue;
        }
        // Beyond the edge it goes on as at the edge.
        breit.clear();
        breit.extend(std::iter::repeat_n(von[0], r).chain(von.iter().copied()).chain(std::iter::repeat_n(von[N - 1], r)));
        for (k, reihe) in kern.iter().zip(breit.windows(N)) {
            nach.iter_mut().zip(reihe).for_each(|(z, v)| *z += k * v);
        }
    }
    let voll: Vec<bool> = quer.chunks_exact(N).map(|z| z.iter().any(|v| *v != 0.)).collect();
    for (y, nach) in aus.chunks_exact_mut(N).enumerate() {
        for (i, k) in kern.iter().enumerate() {
            let z = (y + i).saturating_sub(r).min(N - 1);
            if voll[z] {
                nach.iter_mut().zip(&quer[z * N..][..N]).for_each(|(z, v)| *z += k * v);
            }
        }
    }
    aus
}
fn probe(a: &[f32], x: f32, y: f32) -> f32 {
    let (x, y) = (x.clamp(0., N as f32 - 1.001), y.clamp(0., N as f32 - 1.001));
    let (i, j) = (x as usize, y as usize);
    let (u, v) = (x - i as f32, y - j as f32);
    let k = j * N + i;
    (a[k] * (1. - u) + a[k + 1] * u) * (1. - v) + (a[k + N] * (1. - u) + a[k + N + 1] * u) * v
}

/// Where a point of the finer map lies on the coarser ones.
fn stelle(i: usize) -> (f32, f32) {
    (((i % M) as f32 + 0.5) / FEIN as f32 - 0.5, ((i / M) as f32 + 0.5) / FEIN as f32 - 0.5)
}
fn grund(daten: &[u8]) -> Vec<[u8; 2]> {
    let kanal = |k: usize, s: f32| weich(&daten.iter().skip(k).step_by(4).map(|v| f32::from(*v)).collect::<Vec<_>>(), s);
    let (wald, fels) = (kanal(2, 1.), kanal(3, 0.9));
    (0..M * M).map(stelle).map(|(x, y)| [probe(&wald, x, y) as u8, probe(&fels, x, y) as u8]).collect()
}
pub fn karten(q: &Quelle) -> Karten {
    let spur = weich(&q.pfad, 0.8);
    let form = weich(&q.pfad, 1.2);
    let umfeld = weich(&q.pfad, 5.);
    let belag = weich(&q.belag.iter().map(|b| f32::from(*b > 0)).collect::<Vec<_>>(), 0.9);
    // The structure tensor tells which way a trail runs.
    let steigung = |f: fn(f32, f32) -> f32| {
        let mut a = vec![0.; N * N];
        for y in 1..N - 1 {
            for x in 1..N - 1 {
                let i = y * N + x;
                a[i] = f((form[i + 1] - form[i - 1]) * 0.5, (form[i + N] - form[i - N]) * 0.5);
            }
        }
        weich(&a, 2.)
    };
    let (xx, xy, yy) = (steigung(|x, _| x * x), steigung(|x, y| x * y), steigung(|_, y| y * y));
    let lauf: Vec<[f32; 2]> = (0..N * N)
        .map(|i| {
            // Where nobody walks no way has a course.
            if xx[i] == 0. && yy[i] == 0. {
                return [0., 1.];
            }
            let w = 0.5 * (2. * xy[i]).atan2(xx[i] - yy[i]) + std::f32::consts::FRAC_PI_2;
            [w.cos(), w.sin()]
        })
        .collect();
    let grund = q.grund.clone().unwrap_or_else(|| Arc::new(grund(&q.daten)));
    let gewicht: [f32; 8] = std::array::from_fn(|k| (-((k + 1) as f32 / 5.).powi(2)).exp());
    let mut wege = vec![0; M * M * 4];
    for (i, p) in wege.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        [p[2], p[3]] = grund[i];
        let (x, y) = stelle(i);
        let rund = probe(&umfeld, x, y);
        if rund < 0.004 && probe(&belag, x, y) < 0.004 {
            continue;
        }
        // Average along the trail, so that steps of the grid and gaps between feet close.
        let (mut s, mut g, mut n) = (probe(&spur, x, y), probe(&belag, x, y), 1.);
        for sinn in [1., -1.] {
            let (mut u, mut v) = (x, y);
            let mut alt: Option<[f32; 2]> = None;
            for w in gewicht {
                let [mut a, mut b] = lauf[((v + 0.5).clamp(0., N as f32 - 1.) as usize) * N + (u + 0.5).clamp(0., N as f32 - 1.) as usize];
                let um = alt.map_or(sinn, |d| if a * d[0] + b * d[1] < 0. { -1. } else { 1. });
                (a, b) = (a * um, b * um);
                alt = Some([a, b]);
                (u, v) = (u + a * 0.7, v + b * 0.7);
                s += w * probe(&spur, u, v);
                g += w * probe(&belag, u, v);
                n += w;
            }
        }
        (s, g) = (s / n, g / n);
        // What counts is being walked on more than the ground beside it.
        let vorn = s / (rund + 0.085);
        let band = stufe(0.035, 0.26, s) * stufe(0.62, 1.45, vorn);
        p[0] = (255. * band.max(stufe(0.25, 0.75, g))) as u8;
        p[1] = (255. * g) as u8;
    }
    let matt = weich(&q.pfad, 2.4);
    let mut garten = vec![0; N * N * 4];
    let mut nah = vec![0f32; N * N];
    for (ort, dreh, mass) in &q.haeuser {
        let (s, c) = dreh.sin_cos();
        let [x, z] = ort.map(|v| v + N as f32 * 0.5 - 0.5);
        let r = mass[0].hypot(mass[1]) * 0.5 + 15.;
        for j in (z - r).max(0.) as usize..=((z + r).max(0.) as usize).min(N - 1) {
            for i in (x - r).max(0.) as usize..=((x + r).max(0.) as usize).min(N - 1) {
                let (u, v) = (i as f32 - x, j as f32 - z);
                let a = ((u * c - v * s).abs() - mass[0] * 0.5).max(0.);
                let b = ((v * c + u * s).abs() - mass[1] * 0.5).max(0.);
                let k = &mut nah[j * N + i];
                *k = k.max(stufe(14., 3., a.hypot(b)));
            }
        }
    }
    for (i, p) in garten.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let frei = 1. - nah[i];
        p[0] = (255. * stufe(0.03, 0.42, matt[i])) as u8;
        p[1] = (255. * nah[i]) as u8;
        p[2] = (255. * q.wild[i][0] * (0.55 + 0.45 * frei) * (1. - stufe(0.06, 0.3, matt[i]))) as u8;
        p[3] = (255. * q.wild[i][1] * frei * (1. - stufe(0.03, 0.2, matt[i]))) as u8;
    }
    Karten { grund, wege, garten }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quelle() -> Quelle {
        Quelle { pfad: vec![0.; N * N], belag: vec![0; N * N], daten: vec![0; N * N * 4], haeuser: vec![], wild: Arc::new(vec![[1., 1.]; N * N]), grund: None }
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
        let k = karten(&q);
        let band = |x: f32, y: f32| k.wege[(((y + 0.5) * 2.) as usize * M + ((x + 0.5) * 2.) as usize) * 4];
        for i in 75..165 {
            // From here on the ground shader paints it solid, whatever its ragged edge does.
            assert!(band(i as f32, 40. + i as f32 / 2. - 0.25) > 128, "{i}");
            assert_eq!(band(i as f32, 48. + i as f32 / 2.), 0);
        }
    }
    #[test]
    fn was_unveraendert_ist_wird_nicht_neu_gemalt() {
        let mut q = quelle();
        (0..N * N).for_each(|i| q.daten[i * 4 + 2] = (i * 7 % 251) as u8);
        (0..900).for_each(|i| q.pfad[i * 71 % (N * N)] = 0.7);
        let k = karten(&q);
        let noch = karten(&Quelle { grund: Some(k.grund.clone()), ..q });
        assert!(k.wege == noch.wege && k.garten == noch.garten);
    }
    #[test]
    fn wiese_ohne_leute_bleibt_wiese() {
        let mut q = quelle();
        q.haeuser.push(([0., 0.], 0.4, [8., 6.]));
        let k = karten(&q);
        assert!(k.wege.iter().all(|v| *v == 0));
        let g = |x: usize, y: usize| &k.garten[(y * N + x) * 4..][..4];
        assert!(g(128, 128)[1] > 250 && g(128, 128)[3] == 0);
        assert!(g(190, 128)[1] == 0 && g(190, 128)[3] == 255);
    }
}
