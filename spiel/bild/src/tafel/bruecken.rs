//! The road tools and their surfaces share a single toolbar.
use super::*;

impl Werk {
    pub(super) fn brueckenkarte(&self, breit: f32, px: f32) -> Gd<VBoxContainer> {
        let mut s = self.stapel(3);
        s.set_custom_minimum_size(Vector2::new(breit, 0.));
        let mut b = self.knopf(bild("bau", "bruecke"), px, false, "Brücke über einen Bach bauen", Wunsch::Weg(Arbeit::Bruecke));
        b.set_h_size_flags(SizeFlags::SHRINK_CENTER);
        s.add_child(&b);
        let mut l = self.titel("Brücke", 18, true);
        l.set_h_size_flags(SizeFlags::SHRINK_CENTER);
        s.add_child(&l);
        s
    }
}
impl Tafel {
    pub fn wegleiste(&mut self, a: Arbeit, decke: Decke, stein: bool, rueck: bool) {
        use Arbeit::*;
        let w = self.werk.clone();
        self.zug.setze(stempel(|h| ("Weg", a, decke, stein, rueck).hash(h)) | 1, || {
            let mut r = w.rahmen("schild", 12.);
            let mut z = w.zeile(5);
            let bruecke = a == Bruecke;
            for (i, (ordner, name, an, tipp, tu, gesperrt)) in [
                ("knopf", "weg", a == Ziehen, "Ziehen · Klicke Anfang und Ende an oder zieh mit der Maus.", Wunsch::Weg(Ziehen), false),
                ("knopf", "ausbau", a == Ausbauen, "Ausbauen · Klicke auf einen Pfad oder zieh über mehrere Stücke.", Wunsch::Weg(Ausbauen), false),
                ("bau", "bruecke", bruecke, "Brücke · Klicke auf den Bach.", Wunsch::Weg(Bruecke), false),
                ("knopf", "strasse_weg", a == Entfernen, "Entfernen · Klicke auf einen Weg oder zieh über mehrere Stücke.", Wunsch::Weg(Entfernen), false),
                ("bau", "kiesweg", decke == Decke::Kies, if bruecke { "Holzsteg mit Kiesweg" } else { texte::KIES }, Wunsch::Belag(Decke::Kies), false),
                (
                    "bau",
                    "pflaster",
                    decke == Decke::Pflaster,
                    if !stein {
                        "Pflaster und Steinbrücken ab dem Marktplatz"
                    } else if bruecke {
                        "Steinbrücke mit Pflasterweg"
                    } else {
                        texte::PFLASTER
                    },
                    Wunsch::Belag(Decke::Pflaster),
                    !stein,
                ),
                ("knopf", "zurueck", false, "Letztes Stück zurück", Wunsch::WegZurueck, !rueck),
                ("knopf", "ja", false, "Fertig", Wunsch::WegFertig, false),
            ]
            .into_iter()
            .enumerate()
            {
                if i == 4 || i == 6 {
                    let mut l = Control::new_alloc();
                    l.set_custom_minimum_size(Vector2::new(12., 0.));
                    z.add_child(&l);
                }
                let mut k = w.knopf(bild(ordner, name), 52., an, tipp, tu);
                if gesperrt {
                    k.set_disabled(true);
                    w.matt(&mut k);
                }
                z.add_child(&k);
            }
            r.add_child(&z);
            Some(r.upcast())
        });
        self.widerruf.knoten.set_visible(false);
    }
}
