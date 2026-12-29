// Orthographic depth of the game's own trees for werkzeug/studio. The same geometry,
// billboard orientation, leaf coverage and short-distance form as natur/baum.gdshaderinc.
#![allow(dead_code)]
#[path = "../landschaft/src/form.rs"]
mod form;
mod netz {
    include!("../landschaft/src/netz.rs");

    impl Netz {
        pub fn oben(&self, n: usize, blatt: &[u8]) -> Vec<u8> {
            let breite = ((blatt.len() / 4) as f32).sqrt() as usize;
            let mut bild = vec![0u8; n * n * 4];
            let punkt = |i: i32| {
                let i = i as usize;
                let mut p = self.orte[i];
                let mut e = self.ecken[i];
                let mut c = self.farben[i].g;
                if let Some(q) = self.ziele.get(i).filter(|q| q.w != 0.) {
                    p += Vector3::new(q.x, q.y, q.z);
                    let k = q.w.abs() - if q.w.abs() > 2. { 3. } else { 1. };
                    c *= 1. + k;
                    if e.x < 9. {
                        e = e.rotated(k * 4.) * crate::form::TEIL;
                    }
                }
                if e.x < 9. {
                    p.x += e.x;
                    p.z -= e.y;
                }
                let s = n as f32 / 12.;
                [p.x * s + 0.5 * n as f32, p.z * s + 0.5 * n as f32, p.y, self.uv[i].x, self.uv[i].y, c, self.normalen[i].y]
            };
            for tri in self.kanten.chunks_exact(3) {
                let [a, b, c] = [punkt(tri[0]), punkt(tri[1]), punkt(tri[2])];
                let d = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
                if d.abs() < 0.0001 {
                    continue;
                }
                let range = |i: usize| a[i].min(b[i]).min(c[i]) as usize..(a[i].max(b[i]).max(c[i]).ceil() as usize).min(n);
                for y in range(1) {
                    for x in range(0) {
                        let (u, v) = (x as f32 + 0.5 - a[0], y as f32 + 0.5 - a[1]);
                        let j = ((c[1] - a[1]) * u - (c[0] - a[0]) * v) / d;
                        let k = ((b[0] - a[0]) * v - (b[1] - a[1]) * u) / d;
                        if j < 0. || k < 0. || j + k > 1. {
                            continue;
                        }
                        let interp = |i: usize| a[i] * (1. - j - k) + b[i] * j + c[i] * k;
                        let hoch = (interp(2) * 16.) as u8;
                        let at = (y * n + x) * 4;
                        if hoch <= bild[at] {
                            continue;
                        }
                        let uv = |i| (interp(i) * breite as f32) as usize;
                        let laub = if (0.0..1.0).contains(&interp(3)) && (0.0..1.0).contains(&interp(4)) {
                            let o = (uv(4) * breite + uv(3)) * 4;
                            if blatt[o + 3] < 92 {
                                continue;
                            }
                            blatt[o + 1]
                        } else {
                            0
                        };
                        bild[at..at + 4].copy_from_slice(&[hoch, laub, (interp(5) * 190.) as u8, (interp(6) * 127. + 128.) as u8]);
                    }
                }
            }
            bild
        }
    }
}
fn main() {
    use std::io::Write;
    let ort = std::path::PathBuf::from(std::env::args().nth(1).unwrap());
    let blatt = std::fs::read(ort.join("blatt.rgba")).unwrap();
    let mut aus = std::fs::File::create(ort.join("kronen.rgba")).unwrap();
    for art in 0..5 {
        for v in 0..3 {
            aus.write_all(&form::baum(art, v, 0).oben(640, &blatt)).unwrap();
        }
    }
}
