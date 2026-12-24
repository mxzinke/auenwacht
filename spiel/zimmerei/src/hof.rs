use super::*;
use std::f32::consts::{FRAC_PI_2, TAU};

pub fn hof(w: &mut Werk, bau: &mut Bau, art: Art) {
    if art == Fischer {
        return steg(w, bau);
    }
    let [b, t] = bau.mass;
    let gross = art == Lager;
    let h = if gross { 3.75 } else { 2.8 };
    let k = w.los.zw(0.61, 0.735);
    let a = b / 2. - 0.16;
    let e = t / 2. - 0.16;
    let farbe = HOLZ * w.los.zw(0.78, 1.08);
    if gross {
        w.block(0.077, Bruchstein, STEIN, -Y * 0.31, V(b, 0.98, t));
    } else {
        w.block(0.09, Erde, BODEN, -Y * 0.38, V(b, 0.84, t));
    }
    let boden = if gross { 0.18 } else { 0.04 };
    let n = if gross { 4 } else { 2 };
    for r in [-1., 1.] {
        let oben = V(r * a, h - 0.09, 0.);
        w.brett(
            0.373,
            EICHE,
            oben - Z * (e + 0.11),
            oben + Z * (e + 0.11),
            0.21,
        );
        for j in 0..=n {
            let ort = V(r * a, boden, e * (2. * j as f32 / n as f32 - 1.));
            if w.nah {
                w.block(
                    0.128,
                    Bruchstein,
                    STEIN,
                    ort + Y * 0.09,
                    V(0.32, 0.18, 0.32),
                );
            }
            w.brett(
                0.25 + 0.014 * j as f32,
                EICHE,
                ort + Y * (if w.nah { 0.18 } else { 0. }),
                ort + Y * (h - boden - 0.18),
                0.21,
            );
            if w.nah {
                let p = ort + Y * (h - boden - 0.19);
                for s in [-1., 1.] {
                    if (s < 0. && j > 0) || (s > 0. && j < n) {
                        w.brett(0.391, EICHE, p - Y * 0.72, p + Z * (0.71 * s), 0.129);
                    }
                }
                w.brett(
                    0.401,
                    EICHE,
                    p - Y * 0.77,
                    p - X * (0.76 * r) + Y * 0.12,
                    0.145,
                );
            }
        }
    }
    for j in 0..=n {
        if !w.nah && j != 0 && j != n {
            continue;
        }
        let p = V(0., h - 0.086, e * (2. * j as f32 / n as f32 - 1.));
        w.brett(0.383, EICHE, p - X * a, p + X * a, 0.18);
        if j == 0 || j == n {
            w.brett(0.46, EICHE, p, p + Y * (k * b / 2. + 0.08), 0.16);
            if w.nah {
                for r in [-1., 1.] {
                    w.brett(
                        0.47,
                        EICHE,
                        p,
                        p + V(0.51 * a * r, (b * 0.5 - 0.51 * a) * k + 0.15, 0.),
                        0.12,
                    );
                }
            }
        }
    }
    dach::dach(
        w,
        b,
        t,
        h,
        k,
        if gross { Ziegel } else { Schindel },
        if gross { ROT } else { farbe },
    );
    match art {
        Lager => lager(w, bau),
        Saege => saege(w, bau),
        _ => holzfaeller(w, bau),
    }
}

fn lager(w: &mut Werk, bau: &mut Bau) {
    for r in [-1., 1.] {
        for (j, name) in ["stamm", "brennholz", "bretter", "fisch", "kohl"]
            .iter()
            .enumerate()
        {
            let ort = V(r * 2.87, 0.18, j as f32 * 1.63 - 3.26);
            for i in 0..3 {
                let p = ort + Y * (0.15 + i as f32 * 0.81);
                w.block(
                    0.942 + i as f32 * 0.014,
                    Brett,
                    HOLZ,
                    p,
                    V(1.63, 0.109, 1.59),
                );
                bau.platz(name, p + Y * 0.055, r * FRAC_PI_2);
                if w.nah {
                    for s in [-1., 1.] {
                        w.block(
                            0.97,
                            Balken,
                            EICHE,
                            p + X * (0.799 * s) - Y * 0.051,
                            V(0.088, 0.143, 1.63),
                        );
                    }
                }
            }
            for s in [-1., 1.] {
                for z in [-1., 1.] {
                    let p = ort + X * (s * 0.699) + Z * (0.722 * z);
                    w.brett(0.931, EICHE, p, p + Y * 1.798, 0.098);
                }
            }
        }
    }
    w.block(
        1.,
        Bruchstein,
        STEIN,
        V(0., 0.049, 4.676),
        V(3.41, 0.098, 0.38),
    );
}

fn holzfaeller(w: &mut Werk, bau: &mut Bau) {
    let p = V(-0.54, 0.04, 0.91);
    w.rund(0.951, Balken, EICHE, p, p + Y * 0.57, 0.406);
    w.rund(0.953, Balken, HOLZ, p + Y * 0.57, p + Y * 0.601, 0.383);
    bau.platz("klotz", p + Y * 0.601, 0.);
    let m = V(0., 0.04, -1.23);
    for r in [-1., 1.] {
        w.brett(
            0.931,
            EICHE,
            m + V(-1.65, 0.082, r * 0.264),
            m + V(1.65, 0.082, r * 0.264),
            0.164,
        );
        for s in [-1., 1.] {
            let q = m + V(1.58 * s, 0., 0.264 * r);
            w.brett(0.943, EICHE, q, q + Y * 1.76, 0.133);
        }
    }
    bau.platz("stapel", m + Y * 0.164, 0.);
    if !w.nah {
        w.block(1., Eisen, METALL, p + Y * 0.66, V(0.158, 0.127, 0.071));
        return;
    }
    let griff = p + V(0.164, 0.724, 0.046);
    w.brett(1., HOLZ, griff, griff + V(0.707, 0.338, 0.), 0.057);
    w.block(1., Eisen, METALL, griff - Y * 0.056, V(0.158, 0.207, 0.071));
}
fn saege(w: &mut Werk, bau: &mut Bau) {
    let m = V(0., 0.04, 0.94);
    for r in [-1., 1.] {
        let p = m + X * (r * 0.93);
        for s in [-1., 1.] {
            let o = p + X * (0.068 * s);
            w.brett(
                0.931,
                EICHE,
                o + Z * (0.518 * s),
                o + V(0., 1.146, -0.295 * s),
                0.126,
            );
        }
        let q = p + Y * 0.732;
        if w.nah {
            w.rund(0.944, Eisen, METALL, q - X * 0.168, q + X * 0.168, 0.048);
        }
        w.brett(
            0.942,
            EICHE,
            m + V(-1.11, 0.245, 0.378 * r),
            m + V(1.11, 0.245, 0.378 * r),
            0.123,
        );
    }
    bau.platz("bock", m + Y * 0.866, 0.);
    for r in [-1., 1.] {
        let p = V(0.959 * r, 0.114, -1.31);
        w.brett(0.944, EICHE, p - Z * 0.753, p + Z * 0.753, 0.148);
    }
    bau.platz("stamm", V(0., 0.188, -1.728), 0.);
    bau.platz("bretter", V(0., 0.188, -0.996), 0.);
    let p = V(0., 0.678, 1.424);
    if !w.nah {
        w.block(1., Eisen, METALL, p, V(2., 0.176, 0.052));
        return;
    }
    for r in [-1., 1.] {
        let q = p + X * (0.902 * r) + Y * 0.126;
        w.balken(
            0.975,
            Eisen,
            METALL,
            q - Z * 0.574,
            q + Z * 0.077,
            0.048,
            0.048,
        );
        w.block(
            0.978,
            Eisen,
            METALL,
            q + Z * 0.074 + Y * 0.037,
            V(0.05, 0.126, 0.042),
        );
    }
    w.block(
        0.986,
        Eisen,
        V(0.35, 0.31, 0.248),
        p,
        V(1.948, 0.124, 0.026),
    );
    for r in [-1., 1.] {
        w.block(0.993, Balken, HOLZ, p + X * r, V(0.074, 0.537, 0.058));
    }
    w.block(1., Balken, EICHE, p + Y * 0.183, V(2., 0.069, 0.058));
}

fn steg(w: &mut Werk, bau: &mut Bau) {
    let [b, t] = bau.mass;
    let a = b / 2. - 0.192;
    for r in [-1., 1.] {
        for i in 0..4 {
            let p = V(a * r, 0., (t - 0.39) * (i as f32 / 3. - 0.5));
            let h = if i == 1 || i == 2 { 1.05 } else { 0.7 };
            w.rund(
                0.038 + 0.029 * i as f32,
                Balken,
                EICHE,
                p - Y * 0.8,
                p + Y * h,
                0.145,
            );
            if w.nah {
                for j in 0..3 {
                    let q = p + Y * (h - 0.2 + 0.037 * j as f32);
                    w.rund(0.939, Tuch, HOLZ, q, q + Y * 0.028, 0.155);
                }
            }
        }
        let p = V(r * (a - 0.154), 0.091, 0.);
        w.brett(0.187, EICHE, p - Z * t * 0.5, p + Z * t * 0.5, 0.198);
    }
    let n = if w.nah { 32 } else { 1 };
    for j in 0..n {
        let p = V(0., 0.242, t * ((j as f32 + 0.5) / n as f32 - 0.5));
        let c = HOLZ * w.los.zw(0.72, 1.21);
        w.block(
            0.261 + 0.327 * j as f32 / n as f32,
            Brett,
            c,
            p,
            V(b, 0.118, t / n as f32 - 0.009),
        );
    }
    let p = V(-a, 0.301, 0.);
    for r in [-1., 1.] {
        w.brett(
            0.646,
            EICHE,
            p + Z * r * 1.405,
            p + Z * r * 1.405 + Y * 2.06,
            0.095,
        );
    }
    let o = p + Y * 1.92;
    w.brett(0.682, EICHE, o - Z * 1.58, o + Z * 1.58, 0.081);
    for r in [-1., 1.] {
        for j in (-5..=11).step_by(if w.nah { 1 } else { 2 }) {
            let y = (j as f32 * 0.25 - 1.35).max(-1.35);
            let h = (j as f32 * 0.25).min(1.35);
            if h <= y {
                continue;
            }
            let knoten = |z: f32| o + Z * z + Y * ((z - j as f32 * 0.25) * 0.925) - X * (r * 0.008);
            let mut a = knoten(y);
            let mut b = knoten(h);
            a.2 *= r;
            b.2 *= r;
            w.brett(0.825, HOLZ, a, b, if w.nah { 0.014 } else { 0.027 });
        }
    }
    if w.nah {
        for j in -5..=5 {
            let q = o + Z * (j as f32 * 0.25);
            w.rund(0.863, Tuch, KALK, q - Y * 0.11, q + Y * 0.04, 0.052);
        }
    }
    let korb = V(0.78, 0.301, 2.32);
    w.rund(0.944, Brett, HOLZ, korb, korb + Y * 0.482, 0.302);
    if w.nah {
        for j in 0..21 {
            let (x, z) = (TAU * j as f32 / 21.).sin_cos();
            let p = korb + V(x, 0., z) * 0.305;
            w.brett(0.949, EICHE, p, p + Y * 0.475, 0.025);
        }
        for j in 0..5 {
            let p = korb + Y * (0.046 + 0.102 * j as f32);
            w.rund(0.965, Brett, HOLZ * 1.16, p, p + Y * 0.029, 0.328);
        }
    }
    w.rund(
        1.,
        Erde,
        BODEN * 0.22,
        korb + Y * 0.482,
        korb + Y * 0.49,
        0.269,
    );
    bau.platz("korb", korb + Y * 0.49, 0.);
    bau.platz("angeln", V(-0.282, 0.301, 3.151), 0.);
}
