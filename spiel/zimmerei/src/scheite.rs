//! Firewood in a rack: split logs, bark to one side and the pale heart to the other, with a round one here and there.
use super::*;

/// How high one row lies on the other.
pub const LAGE: f32 = 0.172;

/// `lagen` rows between two posts, the lowest on `p`, along x and `breit` wide. They go up from `f` to `f` + 0.5 of the work.
pub fn stapel(w: &mut Werk, p: V, breit: f32, lagen: usize, f: f32) {
    if !w.nah {
        if lagen > 0 {
            let h = lagen as f32 * LAGE;
            w.block(f, Balken, HOLZ * 0.72, p + Y * (h * 0.5), V(breit, h, 0.76));
        }
        return;
    }
    for lage in 0..lagen {
        let y = LAGE * lage as f32;
        let f = f + 0.5 * lage as f32 / lagen as f32;
        let mut x = -0.5 * breit;
        let mut auf = lage % 2 == 0;
        let mut rund = w.los.zw(0., 1.) < 0.5;
        while x < 0.5 * breit - 0.09 {
            let l = w.los.zw(0.31, 0.42);
            let schief = X * w.los.zw(-0.012, 0.012);
            let rinde = EICHE * w.los.zw(0.8, 1.5);
            if rund {
                let r = w.los.zw(0.072, 0.086);
                let m = p + V(x + r, y + r, 0.);
                w.rund(f, Balken, rinde, m - Z * l - schief, m + Z * l + schief, r);
                x += 2. * r + 0.004;
            } else {
                let holz = HOLZ * w.los.zw(1., 1.5);
                let b = w.los.zw(0.092, 0.112);
                // Heart up or heart down, so that one lies between its neighbours.
                let (herz, s) = if auf { (LAGE - 0.006, -1.) } else { (0.004, 1.) };
                spalt(w, f, p + V(x + b * 0.5 + 0.022, y + herz, 0.), s, l, schief, [holz, rinde]);
                x += b;
                auf = !auf;
            }
            rund = !rund && w.los.zw(0., 1.) < 0.22;
        }
    }
}
/// A sixth of a log with its heart at `m`, the bark below it (`s` = -1) or above.
fn spalt(w: &mut Werk, f: f32, m: V, s: f32, l: f32, schief: V, [holz, rinde]: [V; 2]) {
    let (r, halb) = (LAGE * w.los.zw(0.92, 1.0), w.los.zw(0.48, 0.6));
    let bogen: Vec<V> = (0..4).map(|i| -halb + 2. * halb * i as f32 / 3.).map(|a| V(a.sin() * r, s * a.cos() * r, 0.)).collect();
    let ring: Vec<V> = std::iter::once(X * 0.).chain(bogen).collect();
    let (vorn, hinten) = (m + Z * l + schief, m - Z * l - schief);
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        let c = if i == 0 || i + 1 == ring.len() { holz * 0.9 } else { rinde };
        let q = [vorn + a, hinten + a, hinten + b, vorn + b];
        w.flaeche(f, Balken, c, &if s < 0. { q } else { [q[3], q[2], q[1], q[0]] });
    }
    let mut kopf: Vec<V> = ring.iter().map(|&q| vorn + q).collect();
    let mut ende: Vec<V> = ring.iter().map(|&q| hinten + q).collect();
    if s > 0. {
        kopf.reverse()
    } else {
        ende.reverse()
    };
    // The rings run around the heart, so that corner may not be the first: `hirnholz` takes its direction from there.
    for (mut p, o) in [(kopf, vorn), (ende, hinten)] {
        if (p[0] - o).lang() < 1e-4 {
            p.rotate_left(1);
        }
        w.hirnholz(f, holz * 1.1, &p, o);
    }
}
