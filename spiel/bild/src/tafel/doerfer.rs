//! The village list and the earlier saves of just one village.
use super::*;
use crate::ablage::{Dorf, Kopf};

fn foto(k: &Kopf) -> Option<Gd<Texture2D>> {
    let daten = std::fs::read(crate::ablage().foto(k.dorf())).ok()?;
    if daten.len() != 192 * 120 * 3 {
        return None;
    }
    let b = Image::create_from_data(192, 120, false, image::Format::RGB8, &PackedByteArray::from(daten.as_slice()))?;
    Some(ImageTexture::create_from_image(&b)?.upcast())
}
impl Werk {
    pub(super) fn hauptknopf(&self, wort: &str, breit: f32, w: Wunsch) -> Gd<Button> {
        let mut b = self.schalter(wort, breit, true, "", w);
        b.set_custom_minimum_size(Vector2::new(breit, 58.));
        b.add_theme_font_override("font", &self.fett);
        b.add_theme_font_size_override("font_size", gross(25));
        b
    }
    fn dorfzeile(&self, i: u32, k: Option<&Kopf>, an: bool, frueher: bool, w: Wunsch) -> Gd<Button> {
        let mut z = self.zeile(18);
        let mut n = self.stapel(0);
        n.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        n.set_h_size_flags(SizeFlags::EXPAND_FILL);
        let mut bildchen = self.bild(
            match k {
                // A village's latest picture might show houses that were not there then.
                Some(k) if frueher => bild("rang", &k.rang),
                Some(k) => foto(k).or_else(|| bild("rang", &k.rang)),
                None => bild("grund", "trauer"),
            },
            76.,
            "",
        );
        bildchen.set_custom_minimum_size(Vector2::new(122., 76.));
        z.add_child(&bildchen);
        z.add_child(&n);
        if let Some(k) = k {
            n.add_child(&self.passend(self.titel(&k.name, 26, !an), 320.));
            n.add_child(&self.text(&format!("{}  ·  {} Einwohner", gross_anfang(&k.rang), k.leute), 18, !an));
            let mut datum = self.stapel(0);
            datum.set_v_size_flags(SizeFlags::SHRINK_CENTER);
            datum.set_custom_minimum_size(Vector2::new(194., 0.));
            datum.add_child(&self.text(&texte::datum(k.tag), 20, !an));
            if frueher {
                let ort = match i {
                    1..=3 => format!("Platz {i}"),
                    crate::ablage::GESTERN => "Vortag".into(),
                    _ => "Spielstand".into(),
                };
                datum.add_child(&self.text(&ort, 16, !an));
            }
            z.add_child(&datum);
        } else {
            let titel = if crate::ablage().kurzzettel(i).is_some() { "Diese Seite ist zerrissen" } else { "Wird gelesen …" };
            n.add_child(&self.titel(titel, 23, !an));
            n.add_child(&self.text(&crate::ablage().pfad(i).file_name().unwrap_or_default().to_string_lossy(), 17, !an));
        }
        let mut zeit = self.stapel(0);
        zeit.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        for (wort, px) in [(if frueher { "Gesichert" } else { "Zuletzt gespielt" }.into(), 16), (crate::wann(i), 19)] {
            let mut l = self.text(&wort, px, !an);
            l.set_horizontal_alignment(godot::global::HorizontalAlignment::RIGHT);
            zeit.add_child(&l);
        }
        z.add_child(&zeit);
        stumm(&z.clone().upcast());
        let mut b = self.zeilenknopf(&mut z, 892., w);
        if an {
            self.schmal(&mut b, true);
        }
        let post = self.post.clone();
        b.signals().gui_input().connect(move |e| {
            if e.try_cast::<InputEventMouseButton>().is_ok_and(|e| e.is_pressed() && e.is_double_click() && e.get_button_index() == godot::global::MouseButton::LEFT) {
                post.borrow_mut().push(Wunsch::Laden(i));
            }
        });
        b
    }
    pub(super) fn staende(&self, blatt: Blatt, titel: bool) -> Gd<VBoxContainer> {
        let regal = crate::ablage();
        let mut liste = regal.doerfer();
        let mut v = self.stapel(10);
        let (wahl, frueher) = match blatt {
            Blatt::Frueher(dorf, i) => {
                liste = liste
                    .iter()
                    .find(|d| d.platz == dorf || d.frueher.contains(&dorf))
                    .into_iter()
                    .flat_map(|d| &d.frueher)
                    .map(|&platz| Dorf { platz, kopf: regal.kurzzettel(platz).flatten(), frueher: vec![] })
                    .collect();
                (Some(i), Some(dorf))
            }
            Blatt::Laden(i) => (i, None),
            _ => unreachable!(),
        };
        let waehle = |i| Wunsch::Blatt(Some(frueher.map_or(Blatt::Laden(Some(i)), |d| Blatt::Frueher(d, i))));
        let nr = liste.iter().position(|d| Some(d.platz) == wahl).unwrap_or(0);
        let je = if SCHRIFT.get() > 1.2 { 4 } else { 5 };
        let seite = nr / je;
        for (j, d) in liste.iter().enumerate().skip(seite * je).take(je) {
            v.add_child(&self.dorfzeile(d.platz, d.kopf.as_ref(), nr == j, frueher.is_some(), waehle(d.platz)));
        }
        if liste.len() > je {
            let mut z = self.zeile(14);
            z.set_h_size_flags(SizeFlags::SHRINK_CENTER);
            let seiten = liste.len().div_ceil(je);
            let mut vor = self.wortknopf("‹", 64., waehle(liste[seite.saturating_sub(1) * je].platz));
            vor.set_disabled(seite == 0);
            z.add_child(&vor);
            z.add_child(&self.text(&format!("{} / {seiten}", seite + 1), 19, false));
            let mut nach = self.wortknopf("›", 64., waehle(liste[((seite + 1) * je).min(liste.len() - 1)].platz));
            nach.set_disabled(seite + 1 == seiten);
            z.add_child(&nach);
            v.add_child(&z);
        }
        let mut z = self.zeile(12);
        if let Some(d) = liste.get(nr) {
            if frueher.is_none() {
                if let Some(&i) = d.frueher.first() {
                    z.add_child(&self.wortknopf("Frühere Stände", 235., Wunsch::Blatt(Some(Blatt::Frueher(d.platz, i)))));
                }
            } else {
                z.add_child(&self.wortknopf("Zurück", 190., Wunsch::Blatt(None)));
            }
            z.add_child(&self.luft());
            z.add_child(&self.hauptknopf("Weiterspielen", 390., Wunsch::Laden(d.platz)));
        }
        v.add_child(&z);
        if frueher.is_none() {
            let mut z = self.zeile(12);
            if titel
                && let Some(d) = liste.get(nr)
                && let Some(k) = &d.kopf
            {
                let mut b = self.wortknopf("Löschen", 136., Wunsch::Blatt(Some(Blatt::Loeschen(d.platz, k.dorf()))));
                b.add_theme_font_size_override("font_size", gross(17));
                b.set_custom_minimum_size(Vector2::new(136., 38.));
                b.set_v_size_flags(SizeFlags::SHRINK_CENTER);
                z.add_child(&b);
            }
            z.add_child(&self.luft());
            z.add_child(&self.wortknopf("Neues Dorf", 390., Wunsch::Blatt(Some(Blatt::Tal(0, liste.get(nr).map(|d| d.platz))))));
            v.add_child(&z);
        }
        v
    }
    pub(super) fn loeschfrage(&self, i: u32, dorf: (u64, u64)) -> Gd<VBoxContainer> {
        let mut v = self.stapel(18);
        let Some(k) = crate::ablage().kurzzettel(i).flatten().filter(|k| k.dorf() == dorf) else { return v };
        let mut z = self.zeile(16);
        z.add_child(&self.bild(bild("grund", "fehlt"), 66., ""));
        z.add_child(&self.satz(&format!("Willst du „{}“ und alle früheren Stände dieses Dorfs löschen?", k.name), 22, 400.));
        v.add_child(&z);
        let mut z = self.zeile(14);
        z.add_child(&self.wortknopf("Abbrechen", 230., Wunsch::Blatt(None)));
        z.add_child(&self.luft());
        z.add_child(&self.wortknopf("Löschen", 212., Wunsch::Loeschen(dorf)));
        v.add_child(&z);
        v
    }
}
