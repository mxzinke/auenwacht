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
        let wichtig = daneben(b.art);
        let an: Vec<Art> = REIHE.into_iter().filter(|a| a.anbau() && (welt.erlaubt(*a) || wichtig.contains(a)) && a.plan().an.contains(&b.art)).collect();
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
            } else if !welt.hat_daneben(b.id, a) && !welt.kommt_von_allein(a) {
                leuchte(&mut k);
            }
            z.add_child(&k);
        }
        tafel.add_child(&z);
        Some(tafel)
    }
}
