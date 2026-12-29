//! The road tools and their surfaces share a single toolbar, right above the themes.
use super::*;

impl Tafel {
    pub fn wegleiste(&mut self, a: Arbeit, decke: Decke, stein: bool, rueck: bool) {
        use Arbeit::*;
        let w = self.werk.clone();
        self.zug.setze(stempel(|h| ("Weg", a, decke, stein, rueck).hash(h)) | 1, || {
            let mut r = w.rahmen("schild", 12.);
            let mut z = w.zeile(3);
            let bruecke = a == Bruecke;
            for (i, (ordner, name, titel, an, tipp, tu, gesperrt)) in [
                ("knopf", "weg", "Ziehen", a == Ziehen, "Klicke Anfang und Ende an oder zieh mit der Maus.", Wunsch::Weg(Ziehen), false),
                ("knopf", "ausbau", "Ausbauen", a == Ausbauen, "Klicke auf einen Pfad oder zieh über mehrere Stücke.", Wunsch::Weg(Ausbauen), false),
                ("bau", "bruecke", "Brücke", bruecke, "Klicke auf den Bach.", Wunsch::Weg(Bruecke), false),
                ("knopf", "strasse_weg", "Entfernen", a == Entfernen, "Klicke auf einen Weg oder zieh über mehrere Stücke.", Wunsch::Weg(Entfernen), false),
                (
                    "bau",
                    "kiesweg",
                    if bruecke { "Holz" } else { "Kies" },
                    decke == Decke::Kies,
                    if bruecke { "Holzsteg mit Kiesweg" } else { texte::KIES },
                    Wunsch::Belag(Decke::Kies),
                    false,
                ),
                (
                    "bau",
                    "pflaster",
                    if bruecke { "Stein" } else { "Pflaster" },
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
                ("knopf", "zurueck", "Zurück", false, "Letztes Stück zurück", Wunsch::WegZurueck, !rueck),
                ("knopf", "ja", "Fertig", false, "Fertig", Wunsch::WegFertig, false),
            ]
            .into_iter()
            .enumerate()
            {
                if i == 4 || i == 6 {
                    let mut l = Control::new_alloc();
                    l.set_custom_minimum_size(Vector2::new(12., 0.));
                    z.add_child(&l);
                }
                let mut k = w.themenknopf(bild(ordner, name), titel, 66., an, gesperrt, tipp, tu);
                k.set_disabled(gesperrt);
                z.add_child(&k);
            }
            r.add_child(&z);
            Some(r.upcast())
        });
        self.widerruf.knoten.set_visible(false);
    }
}
