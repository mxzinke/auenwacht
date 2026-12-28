//! A crossing in the road drawer and the two materials at hand.
use super::*;

impl Werk {
    pub(super) fn brueckenkarte(&self, modus: Modus, breit: f32, px: f32) -> Gd<VBoxContainer> {
        let mut s = self.stapel(3);
        s.set_custom_minimum_size(Vector2::new(breit, 0.));
        let m = if matches!(modus, Modus::Bruecke(_)) { modus } else { Modus::Bruecke(Decke::Kies) };
        let mut b = self.knopf(bild("bau", "bruecke"), px, modus == m, "Brücke über einen Bach bauen", Wunsch::Modus(m));
        b.set_h_size_flags(SizeFlags::SHRINK_CENTER);
        s.add_child(&b);
        let mut l = self.titel("Brücke", 18, true);
        l.set_h_size_flags(SizeFlags::SHRINK_CENTER);
        s.add_child(&l);
        s
    }
}
impl Tafel {
    pub fn brueckenleiste(&mut self, decke: Decke, stein: bool) {
        let w = self.werk.clone();
        self.zug.setze(stempel(|h| ("Brücke", decke, stein).hash(h)) | 1, || {
            let mut r = w.rahmen("schild", 12.);
            let mut z = w.zeile(10);
            for (d, bildname, tipp) in [(Decke::Kies, "bretter", "Holzsteg mit Kiesweg"), (Decke::Pflaster, "stein", "Steinbrücke mit Pflasterweg")] {
                let gesperrt = d == Decke::Pflaster && !stein;
                let mut k = w.knopf(bild("ware", bildname), 56., d == decke, if gesperrt { "Steinbrücke ab dem Marktplatz" } else { tipp }, Wunsch::Modus(Modus::Bruecke(d)));
                if gesperrt {
                    k.set_disabled(true);
                    w.matt(&mut k);
                }
                z.add_child(&k);
            }
            z.add_child(&w.knopf(bild("knopf", "schliessen"), 42., false, "Zurück", Wunsch::Modus(Modus::Schau)));
            r.add_child(&z);
            Some(r.upcast())
        });
        self.widerruf.knoten.set_visible(false);
    }
}
