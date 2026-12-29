//! A small pair of roofs with their goods, also on the card before the house stands.
use super::*;
use regeln::bauen::anbauten::daneben;

impl Werk {
    pub(super) fn anbaukarte(&self, karte: &mut Gd<VBoxContainer>, a: Art, hell: bool) {
        if daneben(a).is_empty() {
            return;
        }
        let mut z = self.zeile(5);
        z.set_alignment(box_container::AlignmentMode::CENTER);
        z.add_child(&self.text("+", 20, hell));
        for &art in daneben(a) {
            let b = self.bild(baubild(art), 38., art.name());
            if let Some((ordner, name)) = gibt(art) {
                eckzeichen(&b.clone().upcast(), bild(ordner, name), 23., Vector2::new(19., 18.));
            }
            z.add_child(&b);
        }
        karte.add_child(&z);
    }

    pub(super) fn anbaureihe(&self, welt: &Welt, b: &regeln::Bau, s: Stand2) -> Option<Gd<VBoxContainer>> {
        if b.art == Art::Weinberg && welt.kelter_nah(b) {
            return None;
        }
        let wichtig = daneben(b.art);
        let an: Vec<Art> =
            REIHE.into_iter().chain([Art::Hopfengarten, Art::Kelter]).filter(|a| a.anbau() && (welt.erlaubt(*a) || wichtig.contains(a)) && a.plan().an.contains(&b.art)).collect();
        if an.is_empty() {
            return None;
        }
        let mut tafel = self.stapel(4);
        tafel.add_child(&self.titel("Gehört daneben", 17, false));
        let mut z = self.raster(3, 7);
        for a in an {
            let hell = s.modus == Modus::Bau(a);
            let mut k = self.bauknopf(welt, a, 60., hell, Wunsch::Modus(if hell { Modus::Schau } else { Modus::Bau(a) }));
            if welt.bauten.iter().any(|x| x.an == Some(b.id) && x.art == a && x.fertig()) {
                eckzeichen(&k.clone().upcast(), bild("knopf", "ja"), 24., Vector2::new(37., -2.));
            } else if !welt.erlaubt(a) || !b.fertig() {
                k.set_disabled(true);
                self.matt(&mut k);
            } else if a != Art::Hopfengarten && !welt.genug_daneben(b.id, a) && !welt.kommt_von_allein(a) {
                leuchte(&mut k);
            }
            z.add_child(&k);
        }
        tafel.add_child(&z);
        if welt.fels_verbaut(b.id) {
            tafel.add_child(&self.satz("Neben dieser Hütte ist kein Platz für einen Steinbruch.", 17, 290.));
            tafel.add_child(&self.wortknopf("Platz für beide zeigen", 260., rat::baue(Art::Berghuette)));
        }
        Some(tafel)
    }
}

/// A single red brush stroke. The dark edge keeps it visible over straw and snow.
pub(super) fn fehlstrich() -> Option<Gd<Texture2D>> {
    let mut d = PackedByteArray::new();
    d.resize(64 * 64 * 4);
    for (i, p) in d.as_mut_slice().chunks_exact_mut(4).enumerate() {
        let (x, y) = ((i % 64) as f32 - 31.5, (i / 64) as f32 - 31.5);
        let quer = (x + y) * 0.707;
        let ende = ((x - y).abs() * 0.707 - 33.).max(0.);
        let rand = quer.hypot(ende);
        let farbe = if rand > 6. {
            [0, 0, 0, 0]
        } else if rand > 4. {
            [69, 23, 10, 245]
        } else if quer < -2. {
            [255, 163, 92, 255]
        } else {
            [208, 39, 19, 255]
        };
        p.copy_from_slice(&farbe);
    }
    let mut b = Image::create_from_data(64, 64, false, image::Format::RGBA8, &d)?;
    b.generate_mipmaps();
    Some(ImageTexture::create_from_image(&b)?.upcast())
}
