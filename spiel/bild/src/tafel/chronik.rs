//! The village chronicle, for leafing back: what was decided and what became of it, the newest on top.
use super::*;
use godot::classes::{ScrollContainer, scroll_container};
use regeln::chronik::Eintrag;

const BREIT: f32 = 470.;
const HOCH: f32 = 430.;

pub(super) fn stempeln(welt: &Welt, h: &mut impl Hasher) {
    (welt.dorfchronik.len(), welt.dorfchronik.last().map(|e| e.tag), welt.dorfchronik.iter().map(|e| e.danach.len()).sum::<usize>()).hash(h);
}
impl Werk {
    pub(super) fn chronikblatt(&self, welt: &Welt) -> (Gd<ScrollContainer>, Gd<Control>) {
        let breit = BREIT * SCHRIFT.get().sqrt();
        let mut t = self.stapel(10);
        t.set_custom_minimum_size(Vector2::new(breit, 0.));
        let mut monat = None;
        for e in welt.dorfchronik.iter().rev() {
            let d = regeln::kalender::Datum::von(e.tag);
            if monat.replace((d.jahr, d.monat)) != Some((d.jahr, d.monat)) {
                t.add_child(&self.tagesstrich(format!("{} {}", d.monatsname(), d.jahr)));
            }
            t.add_child(&self.chronikzeile(e, breit));
        }
        if welt.dorfchronik.is_empty() {
            t.add_child(&self.satz("Noch steht hier nichts. Deine wichtigen Entscheidungen werden hier aufgeschrieben.", 17, breit - 20.));
        }
        let mut l = ScrollContainer::new_alloc();
        l.set_horizontal_scroll_mode(scroll_container::ScrollMode::DISABLED);
        l.set_custom_minimum_size(Vector2::new(breit + 18., if welt.dorfchronik.len() > 3 { HOCH } else { 0. }));
        if welt.dorfchronik.len() <= 3 {
            l.set_vertical_scroll_mode(scroll_container::ScrollMode::DISABLED);
        }
        l.add_child(&t);
        (l, t.upcast())
    }
    fn chronikzeile(&self, e: &Eintrag, breit: f32) -> Gd<HBoxContainer> {
        let [was, weg, ganz] = texte::chronikworte(e);
        let (ordner, name) = texte::chronikzeichen(e.was);
        let mut z = self.zeile(9);
        z.add_child(&self.bild(bild(ordner, name), 34., ""));
        let mut k = self.zeile(2);
        for &(wer, g) in e.koepfe.iter().take(2) {
            k.add_child(&self.bild(bilder::bildnis(wer, g), 40., ""));
        }
        k.set_custom_minimum_size(Vector2::new(82., 0.));
        z.add_child(&k);
        let mut s = self.stapel(2);
        let platz = breit - 150.;
        s.add_child(&self.satz(&was, 17, platz));
        let mut a = self.zeile(5);
        a.add_child(&self.bild(bild("knopf", "ja"), 20., ""));
        a.add_child(&self.satz(&weg, 15, platz - 26.));
        s.add_child(&a);
        for d in &e.danach {
            let (froh, wort) = texte::chronikfolge(d);
            let mut a = self.zeile(5);
            a.add_child(&self.bild(bild("grund", if froh { "dank" } else { "groll" }), 20., ""));
            a.add_child(&self.satz(&wort, 15, platz - 26.));
            s.add_child(&a);
        }
        z.add_child(&s);
        self.sag(&z.clone().upcast(), &ganz);
        z
    }
}
