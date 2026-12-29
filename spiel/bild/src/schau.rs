//! What the land yields, painted onto the ground itself: grain gold, wood green, stone lilac, ore red and black. What is only guessed stays pale.
use godot::classes::image::Format;
use godot::classes::{Image, ImageTexture, RenderingServer};
use godot::prelude::*;
use landschaft::karte::Gegend;
use regeln::gebiet::Wissen;
use regeln::{Ort, Ware, Welt, abstand};

/// So many points each way: every second field is enough, in a wide land every fourth. The ground blends them.
fn punkte(n: usize) -> usize {
    (n / 2).min(256)
}
const KORN: [f32; 3] = [0.95, 0.60, 0.06];
const HOLZ: [f32; 3] = [0.02, 0.34, 0.10];
/// Not blue: that would be water.
const STEIN: [f32; 3] = [0.56, 0.40, 0.78];
const EISEN: [f32; 3] = [0.80, 0.07, 0.02];
const KOHLE: [f32; 3] = [0.03, 0.02, 0.05];
const SALZ: [f32; 3] = [0.88, 0.92, 1.];
/// How far a vein colours the ground.
const HOF: f32 = 11.;
/// So much of the surroundings has to be of the kind before it gets a sign.
const FLECK: f32 = 0.45;

pub(crate) fn weinfarbe(land: &regeln::Land, o: Ort) -> [u8; 4] {
    match land.weinlage(o).ertrag() {
        Ok(_) if land.nass(o) || land.ist_fels(o) => [0; 4],
        Ok(9) => [22, 185, 56, 192],
        Ok(7) => [189, 213, 59, 164],
        Ok(_) => [231, 167, 80, 144],
        Err(_) => [0; 4],
    }
}

pub struct Schau {
    bild: Gd<ImageTexture>,
    stempel: Option<(bool, u64)>,
    stark: f32,
    /// The best places, so that a colour has a name.
    pub zeichen: Vec<(Ort, Ware)>,
}
impl Schau {
    pub fn neu() -> Self {
        let leer = Image::create_empty(4, 4, false, Format::RGBA8).unwrap();
        let bild = ImageTexture::create_from_image(&leer).unwrap();
        RenderingServer::singleton().global_shader_parameter_set("schaubild", &bild.to_variant());
        Self { bild, stempel: None, stark: 0., zeichen: vec![] }
    }
    pub fn zeige(&mut self, welt: &Welt, an: bool, wein: bool, dt: f32) {
        let an = an || wein;
        if an {
            let mut st = welt.land.baeume.len() as u64 / 6 + welt.saat.wrapping_mul(1009);
            for a in &welt.adern {
                st = st.wrapping_mul(31).wrapping_add(a.wissen as u64 + 4 * (a.menge > 0) as u64 + 8 * a.was as u64);
            }
            let st = (wein, if wein { welt.saat.wrapping_mul(1009).wrapping_add(welt.land.gestalt as u64) } else { st });
            if self.stempel != Some(st) {
                self.stempel = Some(st);
                if wein { self.haenge(welt) } else { self.male(welt) }
            }
        }
        let soll = an as u8 as f32;
        if self.stark != soll {
            self.stark += (soll - self.stark) * (1. - (-6. * dt).exp());
            if (soll - self.stark).abs() < 0.01 {
                self.stark = soll;
            }
            RenderingServer::singleton().global_shader_parameter_set("bodenschau", &self.stark.to_variant());
        }
    }
    fn haenge(&mut self, welt: &Welt) {
        self.zeichen.clear();
        let land = &welt.land;
        let g = Gegend::von(land);
        let s = g.n.min(768);
        let je = g.n as f32 / s as f32;
        let mut d = Vec::with_capacity(s * s * 4);
        for k in 0..s * s {
            let o = [0, 1].map(|a| g.ecke[a] + ([k % s, k / s][a] as f32 + 0.5) * je);
            d.extend(weinfarbe(land, o));
        }
        self.bild.set_image(&Image::create_from_data(s as i32, s as i32, false, Format::RGBA8, &PackedByteArray::from(d)).unwrap());
    }
    fn male(&mut self, welt: &Welt) {
        let land = &welt.land;
        let g = Gegend::von(land);
        let (n, s) = (g.n, punkte(g.n));
        let je = (n / s) as f32;
        let ort = |k: usize| [0, 1].map(|a| [k % s, k / s][a] as f32 * je + g.ecke[a] + 0.5);
        let trocken: Vec<bool> = (0..s * s).map(|k| !land.nass(ort(k))).collect();
        let mut wald = vec![0f32; s * s];
        for b in land.baeume.iter().filter(|b| b.gefaellt.is_none()) {
            let [x, z] = g.ab_ecke(b.ort).map(|v| ((v / je).max(0.) as usize).min(s - 1));
            // As many as there would be on two metres.
            wald[z * s + x] += 4. / (je * je);
        }
        let wald: Vec<f32> = weich(&weich(&wald, s), s).iter().map(|v| ((v - 0.035) / 0.07).clamp(0., 1.)).collect();
        let fels: Vec<f32> = (0..s * s).map(|k| land.ist_fels(ort(k)) as u8 as f32).collect();
        let fels: Vec<f32> = weich(&fels, s).iter().map(|v| (v * 1.8).min(1.)).collect();
        let korn: Vec<f32> = (0..s * s).map(|k| ((welt.boden(ort(k)) - 0.72) / 0.45).clamp(0., 1.)).collect();
        let mut d = vec![0u8; s * s * 4];
        for k in (0..s * s).filter(|&k| trocken[k]) {
            // Nothing special is drained of colour a little, so that the rest speaks.
            let (mut c, mut a) = ([0.30f32, 0.29, 0.27], 0.45f32);
            let mut drauf = |f: [f32; 3], w: f32| {
                for i in 0..3 {
                    c[i] += (f[i] - c[i]) * w;
                }
                a = a.max(w);
            };
            drauf(HOLZ, wald[k] * 0.9);
            // Trees can be felled, good earth stays.
            drauf(KORN, korn[k] * (1. - 0.3 * wald[k]));
            drauf(STEIN, fels[k]);
            let o = ort(k);
            for x in welt.adern.iter().filter(|x| x.menge > 0) {
                let r = abstand(o, x.ort) / HOF;
                if r < 1. {
                    let sicher = [0.42, 0.7, 1.][x.wissen as usize];
                    // Guessed veins are a pale spot, known ones have a rim.
                    let rand = if x.wissen == Wissen::Sicher { 1. } else { 1. - r * r * 0.5 };
                    let farbe = match x.was {
                        Ware::Kohle => KOHLE,
                        Ware::Salz => SALZ,
                        _ => EISEN,
                    };
                    drauf(farbe, ((1. - r) * 5.).min(1.) * sicher * rand);
                }
            }
            for i in 0..3 {
                d[k * 4 + i] = (c[i].powf(1. / 2.2) * 255.) as u8;
            }
            d[k * 4 + 3] = (a * 255.) as u8;
        }
        self.bild.set_image(&Image::create_from_data(s as i32, s as i32, false, Format::RGBA8, &PackedByteArray::from(d)).unwrap());
        // The middle of every patch, never two signs of a kind close together.
        self.zeichen.clear();
        for (was, werte) in [(Ware::Korn, &korn), (Ware::Stamm, &wald), (Ware::Stein, &fels)] {
            let breit = weich(&weich(&weich(werte, s), s), s);
            let mut gut: Vec<usize> = (0..s * s).filter(|&k| trocken[k] && k % 3 == 0 && breit[k] > FLECK).collect();
            gut.sort_by(|&a, &b| breit[b].total_cmp(&breit[a]));
            for o in gut.into_iter().map(ort) {
                if self.zeichen.iter().all(|z| abstand(z.0, o) > if z.1 == was { 44. } else { 9. }) {
                    self.zeichen.push((o, was));
                }
            }
        }
    }
}
/// Mean over five by five.
fn weich(v: &[f32], s: usize) -> Vec<f32> {
    let reihe =
        |v: &[f32], je: usize| -> Vec<f32> { (0..s * s).map(|k| (0..5).filter_map(|i| (k + i * je).checked_sub(2 * je)).filter_map(|j| v.get(j)).sum::<f32>() / 5.).collect() };
    reihe(&reihe(v, 1), s)
}
