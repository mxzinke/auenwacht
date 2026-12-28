//! The winter on one sheet: how far food and firewood reach, what the lord has ordered, and what stands open today.
use super::*;
use regeln::kalender::{self, Datum};
use regeln::winterlage::{Aussicht, Folge, Lage, Offen, Ordnung, Ration, Weg, anlass};

const BREIT: f32 = 470.;

/// From the first day of autumn until the thaw, and as long as the helpings are small.
pub(super) fn sorgt(welt: &Welt) -> bool {
    welt.jahreszeit() >= 2 || welt.winterordnung().ration != Ration::Voll
}
/// Everything that is written on it.
pub(super) fn stempeln(welt: &Welt, h: &mut impl std::hash::Hasher) {
    let a = welt.winteraussicht();
    (welt.tag(), welt.ration(), (a.essen * 4.) as i32, (a.holz * 4.) as i32, welt.winterordnung()).hash(h);
    for o in welt.winterlagen() {
        (o.id, o.wahl, rest(welt, o), (0..anlass(o.lage).wege.len() as u8).map(|k| o.wahl.is_none() && welt.winterweg_geht(o, k)).collect::<Vec<_>>()).hash(h);
    }
}
/// Hours that are left for it.
fn rest(welt: &Welt, o: &Offen) -> i32 {
    ((o.bis - welt.zeit) / regeln::TAG as f64 * 24.).ceil().max(0.) as i32
}
/// Until when it lasts, or that it lasts the winter through.
fn bis(welt: &Welt, tage: f32, a: &Aussicht) -> (String, bool) {
    if tage >= a.winter { ("über den Winter".into(), true) } else { (format!("bis {}", Datum::von((welt.uhr() / regeln::TAG as f64 + tage as f64) as u32).kurz()), false) }
}
fn fruehling(welt: &Welt) -> String {
    Datum::von(kalender::naechster(welt.tag() + 1, 0)).kurz()
}
impl Werk {
    /// The same in one line for the bar at the top.
    pub(super) fn winterzeile(&self, welt: &Welt) -> Gd<Button> {
        let a = welt.winteraussicht();
        let mut z = self.zeile(6);
        for (w, tage) in [(Ware::Brot, a.essen), (Ware::Brennholz, a.holz)] {
            let gut = tage >= a.winter;
            z.add_child(&self.bild(ware(w), if schmal() { 20. } else { 24. }, ""));
            // Days are shorter than a month, and easier to weigh.
            let tage = tage.floor() as i32;
            let wort = match tage {
                _ if gut => "reicht".into(),
                0 => "bis heute".into(),
                1 => "1 Tag".into(),
                n => format!("{n} Tage"),
            };
            let mut l = self.text(&wort, 15, true);
            if !gut {
                l.add_theme_color_override("font_color", KNAPP);
            }
            z.add_child(&l);
        }
        stumm(&z.clone().upcast());
        let mut b = self.zeilenknopf(&mut z, 0., Wunsch::Blatt(Some(Blatt::Winter)));
        let satz = |was: &str, tage: f32| {
            let (wort, gut) = bis(welt, tage, &a);
            if gut { format!("{was} reicht über den Winter.") } else { format!("{was} reicht {wort}.") }
        };
        b.hinweis(&umbrich(&format!(
            "{}\n{}\nDer Winter dauert bis {}.\nKlick zeigt, was du im Winter bestimmen kannst.",
            satz("Das Essen", a.essen),
            satz("Das Brennholz", a.holz),
            fruehling(welt)
        )));
        b
    }
    pub(super) fn winterblatt(&self, welt: &Welt) -> Gd<VBoxContainer> {
        let mut t = self.stapel(12);
        t.set_custom_minimum_size(Vector2::new(BREIT, 0.));
        let a = welt.winteraussicht();
        // The one picture: both bars end where the winter ends, or before.
        for (w, tage, was) in [
            (Ware::Brot, a.essen, "So lange reicht das Essen, wenn alle essen wie heute."),
            (Ware::Brennholz, a.holz, "So lange reicht das Brennholz, wenn alle heizen wie heute."),
        ] {
            let mut z = self.zeile(10);
            let (wort, gut) = bis(welt, tage, &a);
            z.add_child(&self.bild(ware(w), 40., was));
            z.add_child(&self.balken(tage / a.winter.max(0.1), 230., 18., if gut { GUT } else { SCHLECHT }));
            let mut l = self.zahl(&wort, 18, false, was);
            l.add_theme_color_override("font_color", if gut { GUT } else { SCHLECHT });
            z.add_child(&l);
            t.add_child(&z);
        }
        let mut z = self.zeile(10);
        z.add_child(&self.bild(bild("zeit", "winter"), 40., "Winter"));
        z.add_child(&self.text(&format!("Der Winter dauert bis {}.", fruehling(welt)), 18, false));
        t.add_child(&z);
        t.add_child(&self.ordnungszeilen(welt));
        for o in welt.winterlagen() {
            t.add_child(&self.lagezeile(welt, o));
        }
        t
    }
    /// How much longer it would last, ordered like this. What is ordered already shows until when.
    fn dann(&self, welt: &Welt, o: Ordnung, was: fn(&Aussicht) -> f32, ding: &str) -> Gd<Label> {
        let (a, jetzt) = (welt.winteraussicht_bei(o), welt.winteraussicht());
        let (wort, gut) = bis(welt, was(&a), &a);
        let mehr = was(&a) - was(&jetzt);
        let (wort, sinn, gut) = if gut {
            ("reicht".into(), format!("Damit reicht {ding} über den Winter."), true)
        } else if o == welt.winterordnung() {
            (wort.clone(), format!("Damit reicht {ding} {wort}."), false)
        } else if mehr < 1. / 48. {
            ("+0 h".into(), "Das hilft uns zurzeit nicht.".into(), false)
        } else if mehr < 1. {
            (format!("+{:.0} h", mehr * 24.), format!("Damit reicht {ding} ein paar Stunden länger."), true)
        } else {
            let n = mehr.round();
            (format!("+{n} {}", if n < 2. { "Tag" } else { "Tage" }), format!("Damit reicht {ding} länger, nämlich {wort}."), true)
        };
        let mut l = self.zahl(&wort, 16, false, &sinn);
        l.add_theme_color_override("font_color", if gut { GUT } else { SCHLECHT });
        l
    }
    fn ordnungszeilen(&self, welt: &Welt) -> Gd<VBoxContainer> {
        let o = welt.winterordnung();
        let tu = |o: Ordnung| Wunsch::Tu(Befehl::Winterordnung(o));
        let mut t = self.stapel(8);
        let mut z = self.zeile(8);
        z.add_child(&self.bild(bild("grund", "satt"), 38., "So viel bekommt jeder zu essen."));
        for r in [Ration::Voll, Ration::Knapp, Ration::Not] {
            let (wort, sinn) = texte::ration(r);
            let neu = Ordnung { ration: r, ..o };
            let mut s = self.stapel(2);
            let gesperrt = r == Ration::Voll && welt.erlass_gilt(regeln::erlass::Erlass::KleineRationen);
            let klick = if gesperrt { Wunsch::Blatt(Some(Blatt::Erlasse)) } else { tu(neu) };
            s.add_child(&self.schalter(wort, 118., welt.ration() == r, if gesperrt { "Hebe zuerst den Erlass für kleine Rationen auf." } else { sinn }, klick));
            let mut l = self.dann(welt, neu, |a| a.essen, "das Essen");
            l.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
            s.add_child(&l);
            z.add_child(&s);
        }
        t.add_child(&z);
        if welt.jahreszeit() == 3 {
            for (zeichen, (wort, sinn), an, neu) in [
                (bild("grund", "wiege"), texte::KINDER, o.kinder_zuerst, Ordnung { kinder_zuerst: !o.kinder_zuerst, ..o }),
                (bild("grund", "warm"), texte::ZUSAMMEN, o.zusammen, Ordnung { zusammen: !o.zusammen, ..o }),
                (bild("bau", "burg"), texte::HALLE, o.halle, Ordnung { halle: !o.halle, ..o }),
            ] {
                // A camp has no hall.
                if wort == texte::HALLE.0 && welt.lagerplatz() {
                    continue;
                }
                let mut z = self.zeile(8);
                z.add_child(&self.bild(zeichen, 38., sinn));
                z.add_child(&self.schalter(wort, 240., an, sinn, tu(neu)));
                // The hall saves no wood.
                if wort != texte::HALLE.0 {
                    let mit = if an { o } else { neu };
                    z.add_child(&self.bild(ware(Ware::Brennholz), 26., "So lange reicht das Brennholz damit."));
                    z.add_child(&self.dann(welt, mit, |a| a.holz, "das Brennholz"));
                }
                t.add_child(&z);
            }
        }
        t
    }
    /// One occasion: what it is, where, how long there is time, and the ways out with their price.
    fn lagezeile(&self, welt: &Welt, o: &Offen) -> Gd<PanelContainer> {
        let mut r = self.rahmen("sprechblase", 11.);
        let mut t = self.stapel(8);
        let (_, (ordner, name)) = texte::winterkopf(o.lage);
        let mut z = self.zeile(9);
        z.add_child(&self.knopf(bild(ordner, name), 48., false, "Zeig mir das", Wunsch::Hin(o.ort)));
        let mut s = self.satz(&texte::winterlage(welt, o), 17, 300.);
        s.set_h_size_flags(SizeFlags::EXPAND_FILL);
        z.add_child(&s);
        let wort = if o.wahl.is_some() { "Daran wird gerade gearbeitet." } else { "So viel Zeit bleibt dafür." };
        z.add_child(&self.bild(bild("lage", if o.wahl.is_some() { "arbeitet" } else { "wartet" }), 26., wort));
        if o.wahl.is_none() {
            z.add_child(&self.zahl(&format!("{} h", rest(welt, o)), 17, false, wort));
        }
        t.add_child(&z);
        for (k, w) in anlass(o.lage).wege.iter().enumerate().filter(|x| o.wahl.is_none_or(|w| w as usize == x.0)) {
            let k = k as u8;
            let mut z = self.zeile(7);
            let mut b = self.wortknopf(texte::winterweg(o.lage, k).0, 236., Wunsch::Tu(Befehl::Winterweg(o.id, k)));
            b.set_disabled(o.wahl.is_some() || !welt.winterweg_geht(o, k));
            z.add_child(&b);
            self.preis(o.lage, w, &mut z);
            t.add_child(&z);
        }
        r.add_child(&t);
        r
    }
    /// Who goes, what it costs, what it brings and what it may bring.
    fn preis(&self, lage: Lage, w: &Weg, z: &mut Gd<HBoxContainer>) {
        let mut paar = |t: Option<Gd<Texture2D>>, zahl: String, gut: Option<bool>, sinn: &str| {
            z.add_child(&self.bild(t, 28., sinn));
            if !zahl.is_empty() {
                let mut l = self.zahl(&zahl, 17, false, sinn);
                if let Some(gut) = gut {
                    l.add_theme_color_override("font_color", if gut { GUT } else { SCHLECHT });
                }
                z.add_child(&l);
            }
        };
        if w.haende > 0 {
            let kinder = "So viele Kinder helfen mit.";
            paar(
                if w.kinder { bild("gesicht", "kind1") } else { bild("knopf", "leute") },
                w.haende.to_string(),
                None,
                if w.kinder { kinder } else { "So viele Leute gehen dafür von ihrer Arbeit weg." },
            );
        }
        if let Some((x, n)) = w.ware {
            paar(ware(x), format!("−{n}"), Some(false), x.name());
        }
        if w.taler > 0 {
            paar(bild("ware", "taler"), format!("−{}", w.taler), Some(false), "Taler");
        }
        for f in w.folgen {
            match *f {
                Folge::Gibt(x, n) => paar(ware(x), format!("+{n}"), Some(true), x.name()),
                Folge::Taler(n) => paar(bild("ware", "taler"), format!("+{n}"), Some(true), "Taler"),
                Folge::Borgt => {
                    paar(ware(Ware::Kohl), format!("+{}", regeln::winterlage::GELIEHEN.0), Some(true), "So viel leiht uns der Nachbar.");
                    paar(bild("lage", "wartet"), format!("−{}", regeln::winterlage::GELIEHEN.1), Some(false), "So viel möchte er zum Jahrmarkt zurückhaben.");
                }
                Folge::Steckt(_) => paar(bild("grund", "krank"), "?".into(), Some(false), "Dabei kann jemand krank werden."),
                Folge::Genesen(p) => {
                    paar(bild("grund", "satt"), if p < 1. { "?" } else { "" }.into(), Some(true), if p < 1. { "Das hilft meistens." } else { "Das hilft sicher." })
                }
                Folge::Gestuetzt => paar(bild("knopf", "ja"), String::new(), None, "Dieses Dach hält dann bis zum Frühling."),
                Folge::Waldruhe(_) => paar(bild("ware", "stamm"), "−".into(), Some(false), "Solange wird kein Baum gefällt."),
                Folge::Geraeumt(g) => paar(
                    bild("knopf", "schuh"),
                    "+".into(),
                    Some(true),
                    if g < 1. { "Auf schmalen Wegen kommt man etwas besser voran." } else { "Auf freien Wegen kommen alle wieder schnell voran." },
                ),
                Folge::Gunst(n) => paar(bild("grund", "groll"), format!("−{}", n.abs()), Some(false), "Der Nachbar merkt es und ist verärgert."),
                Folge::Geschirr(_) => paar(ware(Ware::Werkzeug), "+".into(), Some(true), "Alle Betriebe arbeiten wieder mit gutem Werkzeug."),
                Folge::Rueckt => paar(bild("grund", "warm"), String::new(), None, "Beim Nachbarn oder in der Burghalle ist es warm."),
                Folge::Trennt => paar(ware(Ware::Brennholz), "−".into(), Some(false), "Zwei Öfen brauchen mehr Brennholz als einer."),
                Folge::Dorf(n) | Folge::Haus(n) if n.abs() >= 0.05 => {
                    paar(bild("grund", if n > 0. { "dank" } else { "groll" }), String::new(), None, if n > 0. { "Das freut die Leute." } else { "Das gefällt den Leuten nicht." })
                }
                _ => {}
            }
        }
        // Letting it be is a way too, and has its own price.
        if lage == Lage::Nachbar && w.ware.is_none() && w.haende == 0 && !w.folgen.contains(&Folge::Borgt) {
            paar(bild("grund", "hunger"), String::new(), None, "Das Essen bleibt knapp.");
        }
    }
}
