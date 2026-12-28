//! Sheets of all arms and signs, to be looked at: cargo run --example wappen. Writes wappen.png and tuecher.png.
mod png;
use png::png;
use zimmerei::heraldik::*;

struct Bogen(usize, usize, Vec<u8>);
impl Bogen {
    fn neu(b: usize, h: usize) -> Self {
        Self(b, h, [201, 177, 137, 255].repeat(b * h))
    }
    fn klebe(&mut self, x: usize, y: usize, n: usize, bild: &[u8]) {
        for (i, p) in bild.chunks(4).enumerate() {
            let j = ((y + i / n) * self.0 + x + i % n) * 4;
            for k in 0..3 {
                self.2[j + k] = ((self.2[j + k] as u32 * (255 - p[3] as u32) + p[k] as u32 * p[3] as u32) / 255) as u8;
            }
        }
    }
}
fn main() -> std::io::Result<()> {
    let w = |f: usize, t: usize| Wappen { figur: f as u8, teilung: t as u8, tuch: [(f + t * 2) as u8 % 6, (f + t * 2 + 1 + (f + t) % 5) as u8 % 6] };
    let mut b = Bogen::neu(8 * 136, 4 * 136 + 60 + 136 + 40);
    for f in 0..8 {
        for t in 0..4 {
            b.klebe(f * 136 + 4, t * 136 + 4, 128, &schild(&w(f, t), 128));
            b.klebe(f * 136 + t * 30 + 6, 4 * 136 + 4, 24, &schild(&w(f, t), 24));
            b.klebe(f * 136 + t * 30 + 6, 4 * 136 + 32, 24, &schild(&w(f, (t + 1) % 4), 24));
        }
    }
    for (i, (_, z)) in Rottenzeichen::ALLE.into_iter().enumerate() {
        b.klebe(i * 90 + 4, 4 * 136 + 66, 84, &zeichen(z, 84));
        b.klebe(i * 90 + 14, 4 * 136 + 156, 24, &zeichen(z, 24));
        b.klebe(i * 90 + 44, 4 * 136 + 152, 32, &zeichen(z, 32));
    }
    std::fs::write("wappen.png", png(b.0, b.1, &b.2))?;
    let mut b = Bogen::neu(8 * 130, 3 * 130);
    for f in 0..8 {
        b.klebe(f * 130 + 1, 1, 128, &tuch(&Tuchbild::Herr(w(f, f % 4)), &FAHNE, 128));
        b.klebe(f * 130 + 1, 131, 128, &tuch(&Tuchbild::Herr(w(f, f % 4)), &BEHANG, 128));
        b.klebe(f * 130 + 1, 261, 128, &tuch(&Tuchbild::Wir(Rottenzeichen::ALLE[f].1), &FAHNE, 128));
    }
    std::fs::write("tuecher.png", png(b.0, b.1, &b.2))
}
