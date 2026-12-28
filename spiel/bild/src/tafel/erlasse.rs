//! One click on a card orders or revokes the rule. Its two sides are always visible.
use super::*;
use regeln::erlass::Erlass::{self, *};

pub(super) fn stempeln(w: &Welt, h: &mut impl Hasher) {
    (w.erlassplaetze(), w.wankelmuetig(), Erlass::ALLE.map(|e| (w.erlasse.an(e), w.wartezeit(e)))).hash(h);
}

pub(super) fn zeichen(k: &mut Gd<TextureRect>, welt: &Welt, krank: bool) {
    k.set_visible(!krank);
    let (zeichen, text) = if welt.fuehrung() > 0. {
        ("sicher", "Streng. Die Leute arbeiten schneller und stehlen seltener. Du bist weniger beliebt.")
    } else if welt.fuehrung() < 0. {
        ("dank", "Gütig. Du bist beliebter und Freiwillige halten länger stand. Die Arbeit dauert etwas länger.")
    } else {
        ("wort", "Ausgeglichen. Urteile, Pranger, Garten und Festplatz prägen das Dorf mit der Zeit.")
    };
    if let Some(t) = bild("grund", zeichen) {
        k.set_texture(&t);
    }
    k.set_mouse_filter(MouseFilter::PASS);
    k.hinweis(text);
}

type Motiv = (&'static str, &'static str);
struct Karte {
    bild: Motiv,
    gut: &'static [Motiv],
    schlecht: &'static [Motiv],
    vorteil: &'static str,
    nachteil: &'static str,
}
fn karte(e: Erlass) -> Karte {
    match e {
        Sperrstunde => Karte {
            bild: ("grund", "dunkel"),
            gut: &[("knopf", "dieb")],
            schlecht: &[("bau", "taverne"), ("grund", "groll")],
            vorteil: "Ab 19 Uhr sind die Gassen leer. Diebe haben es schwerer.",
            nachteil: "In der Taverne wird weniger ausgegeben und die Leute murren.",
        },
        KleineRationen => Karte {
            bild: ("ware", "brot"),
            gut: &[("grund", "vollesregal")],
            schlecht: &[("grund", "groll"), ("grund", "gesund")],
            vorteil: "Nach acht Stunden gibt es höchstens drei Viertel der üblichen Ration.",
            nachteil: "Die Leute werden schwächer und sind unzufriedener.",
        },
        Freibier => Karte {
            bild: ("ware", "bier"),
            gut: &[("grund", "dank")],
            schlecht: &[("ware", "bier"), ("ware", "werkzeug")],
            vorteil: "Beim nächsten Fest macht dich Freibier beliebter.",
            nachteil: "Je vier Familien brauchen ein Fass. Am nächsten Morgen arbeiten alle langsamer.",
        },
        Waffenuebung => Karte {
            bild: ("ware", "waffen"),
            gut: &[("knopf", "helm")],
            schlecht: &[("ware", "werkzeug")],
            vorteil: "Die Übung stärkt den Mut deiner Truppen für sieben Tage.",
            nachteil: "Jede Woche fehlen bis zu vier Leute für die Übung am Vormittag.",
        },
        OffenesTor => Karte {
            bild: ("bau", "tor"),
            gut: &[("knopf", "leute"), ("knopf", "karre")],
            schlecht: &[("knopf", "dieb")],
            vorteil: "Mehr Familien und Händler kommen ins Dorf.",
            nachteil: "Auch Diebe kommen leichter herein.",
        },
        Steuerfrei => Karte {
            bild: ("grund", "milde"),
            gut: &[("knopf", "leute")],
            schlecht: &[("ware", "taler"), ("grund", "groll")],
            vorteil: "Mehr Familien ziehen zu. Ihr erster Verdienst bleibt vier Tage steuerfrei.",
            nachteil: "Die Truhe füllt sich langsamer und die alten Familien ärgern sich.",
        },
    }
}
impl Werk {
    pub(super) fn erlassknopf(&self) -> Gd<Button> {
        let mut z = self.zeile(8);
        z.add_child(&self.bild(bild("knopf", "nachlese"), 34., ""));
        z.add_child(&self.text("Erlasse", 19, true));
        stumm(&z.clone().upcast());
        let mut k = self.zeilenknopf(&mut z, 0., Wunsch::Blatt(Some(Blatt::Erlasse)));
        k.hinweis("Erlasse für das ganze Dorf verkünden oder aufheben");
        k
    }
    pub(super) fn erlasse(&self, w: &Welt) -> Gd<VBoxContainer> {
        let mut s = self.stapel(10);
        let mut kopf = self.zeile(8);
        let n = w.erlasse.anzahl();
        let max = w.erlassplaetze();
        kopf.add_child(&self.text(&format!("{n} von {max} Plätzen belegt"), 19, false));
        kopf.add_child(&self.luft());
        kopf.add_child(&self.text(if w.wankelmuetig() { "Nach so viel Wechsel zögern die Leute." } else { "Jeder Burgausbau bringt einen Platz." }, 16, false));
        s.add_child(&kopf);
        let mut raster = self.raster(2, 9);
        for e in Erlass::ALLE {
            let k = karte(e);
            let an = w.erlasse.an(e);
            let voll = !an && n >= max;
            let tun = if voll {
                "Hebe erst einen Erlass auf."
            } else if an {
                "Klick zum Aufheben"
            } else {
                "Klick zum Verkünden"
            };
            let wunsch = if voll { Wunsch::Sag(tun.into()) } else { Wunsch::Tu(Befehl::Erlass(e)) };
            let mut z = self.zeile(9);
            z.add_child(&self.bild(bild(k.bild.0, k.bild.1), 54., ""));
            let mut v = self.stapel(4);
            let mut oben = self.zeile(5);
            let mut titel = self.text(e.name(), 20, !an);
            if an {
                titel.add_theme_color_override("font_color", Color::from_rgb(0.13, 0.055, 0.018));
            }
            oben.add_child(&titel);
            if an {
                oben.add_child(&self.luft());
                let rest = w.wartezeit(e);
                if rest == 0 {
                    oben.add_child(&self.bild(bild("knopf", "ja"), 28., ""));
                } else {
                    oben.add_child(&self.text(&format!("{rest} h"), 16, !an));
                }
            }
            v.add_child(&oben);
            let mut eff = self.zeile(5);
            for (gut, motive) in [(true, k.gut), (false, k.schlecht)] {
                if !gut {
                    eff.add_child(&self.luft());
                }
                let mut l = self.text(if gut { "+" } else { "−" }, 27, true);
                l.add_theme_color_override("font_color", if gut { Color::from_rgb(0.65, 1., 0.46) } else { Color::from_rgb(1., 0.55, 0.36) });
                eff.add_child(&l);
                for &(o, b) in motive {
                    eff.add_child(&self.bild(bild(o, b), 37., ""));
                }
            }
            if an {
                let mut grund = self.rahmen("knopf", 5.);
                grund.add_child(&eff);
                v.add_child(&grund);
            } else {
                v.add_child(&eff);
            }
            v.set_h_size_flags(SizeFlags::EXPAND_FILL);
            z.add_child(&v);
            stumm(&z.clone().upcast());
            let mut b = self.zeilenknopf(&mut z, 350., wunsch);
            if an {
                b.set_theme_type_variation("KnopfAn");
            }
            if voll {
                self.matt(&mut b);
            }
            b.zettel(
                e.name(),
                self.wahlzettel(tun, vec![Zusatz::neu(k.gut[0].0, k.gut[0].1, k.vorteil).wie(true), Zusatz::neu(k.schlecht[0].0, k.schlecht[0].1, k.nachteil).wie(false)]),
            );
            raster.add_child(&b);
        }
        s.add_child(&raster);
        s
    }
}
