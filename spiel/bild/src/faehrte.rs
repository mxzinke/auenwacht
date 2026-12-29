//! The footprints that lead away from an offence, on dry ground too. Nothing shines: one has to look.
use crate::fleck::{Sorte, liegt};
use godot::classes::{Image, ImageTexture, MeshInstance3D, image};
use godot::prelude::*;
use regeln::Welt;

/// A little larger than life, and how far off one can still make them out.
const GROSS: Vector3 = Vector3::new(0.21, 0.3, 0.44);
const FERN: f32 = 48.;
/// Damp earth.
const TON: Color = Color::from_rgba(0.42, 0.33, 0.26, 0.8);

pub struct Faehrte {
    wurzel: Gd<Node3D>,
    sorte: Sorte,
    drucke: Vec<Gd<MeshInstance3D>>,
    /// Whose trail lies there now.
    nr: u32,
}
impl Faehrte {
    pub fn neu(eltern: &Gd<Node3D>) -> Self {
        Self { wurzel: eltern.clone(), sorte: Sorte::neu(&sohle()), drucke: vec![], nr: 0 }
    }
    pub fn zeige(&mut self, welt: &Welt) {
        let v = welt.vergehen.offen.as_ref();
        let nr = v.map_or(0, |v| v.nr);
        if nr == self.nr {
            return;
        }
        self.nr = nr;
        self.drucke.drain(..).for_each(|mut d| d.queue_free());
        let Some(v) = v else { return };
        for (i, w) in v.spur.windows(2).enumerate() {
            let (dx, dz) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
            // Where the middle of the way is left out the next one lies far off. On stone and in water nothing stays.
            if dx.hypot(dz) > 1.5 || welt.land.im_bach(w[0]) || welt.belaghoehe(w[0]) > 0. {
                continue;
            }
            let blick = dx.atan2(dz);
            let s = if i % 2 == 0 { 0.12 } else { -0.12 };
            let o = [w[0][0] + s * blick.cos(), w[0][1] - s * blick.sin()];
            self.drucke.push(self.sorte.lege(&mut self.wurzel, liegt(welt, o, blick, 0.2), GROSS, TON, 0.4, FERN));
        }
    }
}
/// The sole of a shoe with its heel, the toes ahead.
fn sohle() -> Gd<ImageTexture> {
    let (b, h) = (48usize, 96usize);
    let mut d = PackedByteArray::new();
    d.resize(b * h * 4);
    for (i, p) in d.as_mut_slice().chunks_exact_mut(4).enumerate() {
        let (x, y) = ((i % b) as f32 / 23.5 - 1., (i / b) as f32 / 47.5 - 1.);
        let ei = |my: f32, rx: f32, ry: f32| 1. - (x / rx).hypot((y - my) / ry);
        let a = (ei(0.34, 0.80, 0.58).max(ei(-0.62, 0.62, 0.31)).max(ei(-0.15, 0.46, 0.5)) * 7.).clamp(0., 1.);
        p.copy_from_slice(&[255, 255, 255, (255. * a) as u8]);
    }
    let mut b = Image::create_from_data(b as i32, h as i32, false, image::Format::RGBA8, &d).unwrap();
    b.generate_mipmaps();
    ImageTexture::create_from_image(&b).unwrap()
}
