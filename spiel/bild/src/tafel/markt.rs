//! The market: the three things the lord has a say in, where the thalers come from and where they go, what there is to decide,
//! and who stands there with what. It runs by itself.
use super::*;
use regeln::anlass::{Anlass, Folge, Geschaeft};
use regeln::dank::Zug;
use regeln::markt::Gast;
use regeln::steuer::HOECHSTSATZ;
use std::cell::Cell;

/// Between the tiles on the market.
const KACHELLUFT: i32 = 8;
/// A tile on the market, when so many stand beside each other. It keeps this width whatever is written on it.
fn kachelbreite(je_reihe: i32) -> f32 {
    ((BLATTBREITE - ROLLBALKEN - (KACHELLUFT * (je_reihe - 1)) as f32) / je_reihe as f32).floor()
}
/// Half of the sheet, for the levers on the left and the money on the right.
const HALB: f32 = (BLATTBREITE - ROLLBALKEN - 28.) / 2.;
/// What somebody who comes to us would buy, each good once.
pub(super) fn verkaeuflich(welt: &Welt) -> Vec<Ware> {
    let gaeste = [Gast::Kraemer, Gast::Salzfuhrmann, Gast::Tuchhaendlerin, Gast::Kornhaendler];
    let will = |w: &Ware| gaeste.iter().any(|g| g.will().contains(w));
    Ware::ALLE.into_iter().filter(will).filter(|&w| welt.bestand(w) > 0 || welt.steuer.gesperrt[w as usize]).collect()
}
/// The next step of the reserve: tens while it is small.
fn stufe(n: i32, hinauf: bool) -> i32 {
    let um = if n + hinauf as i32 > 100 { 50 } else { 10 };
    if hinauf { (n / um + 1) * um } else { ((n - 1).max(0) / um) * um }
}
impl Werk {
    pub(super) fn warenplatz(&self, welt: &Welt, w: Ware) -> Gd<PanelContainer> {
        let mut r = self.rahmen("sprechblase", 9.);
        let mut s = self.stapel(5);
        let mut z = self.zeile(5);
        let mut wo = self.zeile(8);
        let [n, haus] = welt.gezaehlt(w);
        let mut mehr = vec![];
        if let (Some(n), Some(t)) = (pfeilname(welt.richtung(Fach::Ware(w))), pfeilwort(welt, Fach::Ware(w))) {
            mehr.push(Zusatz::neu("grund", n, t));
        }
        mehr.push(Zusatz::neu("knopf", "karte", "Klick zeigt, wo es liegt"));
        wo.zettel(w.name(), self.warenzettel(welt, w, mehr));
        let b = self.bild(ware(w), 46., "");
        pfeil(&b.clone().upcast(), 46., welt.richtung(Fach::Ware(w)));
        wo.add_child(&b);
        let mut v = self.stapel(1);
        v.add_child(&self.text(&(n + haus).to_string(), 26, false));
        v.add_child(&self.balken(
            (n + haus) as f32 / welt.ziel(w).max(1) as f32,
            if welt.bestellt[w as usize] > 0 { 40. } else { 60. },
            10.,
            if (n + haus) * 4 < welt.ziel(w) { Color::from_rgb(1.6, 0.6, 0.45) } else { WEISS },
        ));
        wo.add_child(&v);
        self.fuehrt(&mut wo, w);
        z.add_child(&wo);
        z.add_child(&self.luft());
        // Who brings it, and how much of it.
        if let Some(h) = welt.am_stand(w) {
            let wort = format!("{} bietet {} auf dem Markt an. Klick hier, um den Markt zu öffnen.", h.gast.name(), texte::stueck(h.wagen[w] as u32, w));
            z.add_child(&self.medaillon(bild("gesicht", texte::gastbild(h.gast)), 44., true, &wort, Wunsch::Blatt(Some(Blatt::Markt))));
        } else if let Some((tag, gast)) = welt.bringt_wann(w).filter(|_| welt.bestellt[w as usize] > 0) {
            let da = welt.bestellt[w as usize];
            let wort = format!("{} bringt {} {} mit.", gast.name(), texte::in_tagen(tag.saturating_sub(welt.tag())), texte::stueck(da as u32, w));
            z.add_child(&self.zahl(&format!("+{da}"), 18, false, &wort));
            z.add_child(&self.bild(bild("gesicht", texte::gastbild(gast)), 40., &wort));
        }
        s.add_child(&z);
        let mut z = self.zeile(5);
        if verkaeuflich(welt).contains(&w) {
            z.add_child(&self.sperrknopf(welt, w, 34.));
            let frei = welt.kerbe_gilt(w).map_or(0, |k| welt.bestand(w).saturating_sub(k));
            if frei > 0 {
                z.add_child(&self.zahl(&format!("−{frei}"), 18, false, "So viel haben wir übrig und verkaufen es."));
            }
        }
        z.add_child(&self.luft());
        z.add_child(&self.buchknopf(34., crate::hausbuchtexte::Seite::Ware(w)));
        s.add_child(&z);
        r.add_child(&s);
        r.set_h_size_flags(SizeFlags::EXPAND_FILL);
        r.set_custom_minimum_size(Vector2::new(215., 0.));
        r
    }
    /// A stall that is lit or dark: whether we sell any of it at all.
    fn sperrknopf(&self, welt: &Welt, w: Ware, px: f32) -> Gd<Button> {
        let zu = welt.steuer.gesperrt[w as usize];
        let wort = if zu { "Davon wird nichts verkauft. Klick hier, um es wieder zu erlauben." } else { "Was wir übrig haben, wird verkauft. Klick hier, um alles zu behalten." };
        let mut b = self.knopf(bild("knopf", "markt"), px, !zu, &umbrich(wort), Wunsch::Tu(Befehl::Sperre(w, !zu)));
        if zu {
            b.set_modulate(Color::from_rgb(0.62, 0.6, 0.58));
        }
        b
    }
    // The levers
    /// The tax: while the hand is still on the slider it already says what this rate brings a day and how people will take it.
    pub(super) fn steuerregler(&self, welt: &Welt, zieht: &Rc<Cell<bool>>) -> Gd<VBoxContainer> {
        let satz = welt.steuer.satz;
        let schau: Rc<Vec<_>> = Rc::new((0..=HOECHSTSATZ).map(|n| welt.steuer_vorschau(n)).collect());
        let mut v = self.stapel(8);
        v.set_custom_minimum_size(Vector2::new(HALB, 0.));
        let mut z = self.zeile(12);
        z.add_child(&self.bild(bild("grund", "steuer"), 48., "So viel von jedem Verdienst und von jedem Handel kommt in deine Truhe."));
        let mut s = HSlider::new_alloc();
        s.set_max(HOECHSTSATZ as f64);
        s.set_step(1.);
        s.set_value(satz as f64);
        // The wheel belongs to the sheet.
        s.set_scrollable(false);
        s.set_custom_minimum_size(Vector2::new(190., 38.));
        s.set_h_size_flags(SizeFlags::EXPAND_FILL);
        s.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        s.set_default_cursor_shape(control::CursorShape::POINTING_HAND);
        s.set_focus_mode(control::FocusMode::NONE);
        z.add_child(&s);
        let mut prozent = self.titel("", 30, false);
        prozent.set_custom_minimum_size(Vector2::new(84. * SCHRIFT.get(), 0.));
        prozent.set_horizontal_alignment(godot::global::HorizontalAlignment::RIGHT);
        z.add_child(&prozent);
        v.add_child(&z);
        // What comes of it: thalers a day, and a bar of faces from grim to glad.
        let mut z = self.zeile(8);
        z.add_child(&self.bild(bild("ware", "taler"), 34., "So viel wird wohl am Tag in die Truhe kommen."));
        let mut taler = self.zahl("", 24, false, "So viel wird wohl am Tag in die Truhe kommen.");
        taler.set_custom_minimum_size(Vector2::new(64. * SCHRIFT.get(), 0.));
        z.add_child(&taler);
        z.add_child(&self.text("am Tag", 18, false));
        z.add_child(&self.luft());
        const SAGT: &str = "So werden die Leute über die Steuer denken, wenn sie sich ein paar Tage daran gewöhnt haben.";
        z.add_child(&self.bild(bild("grund", "groll"), 30., SAGT));
        let mut laune = self.messer(0., 110., 14., WEISS, SAGT);
        z.add_child(&laune);
        z.add_child(&self.bild(bild("grund", "dank"), 30., SAGT));
        v.add_child(&z);
        let mut zeige = {
            let schau = schau.clone();
            move |n: usize| {
                let Some(x) = schau.get(n) else { return };
                prozent.set_text(&format!("{n} %"));
                taler.set_text(&format!("+{:.0}", x.taler));
                laune.set_value((0.62 + 0.6 * x.laune).clamp(0.02, 1.) as f64);
                laune.set_modulate(launenfarbe(x.laune));
            }
        };
        zeige(satz as usize);
        let (post, haelt) = (self.post.clone(), zieht.clone());
        s.signals().value_changed().connect(move |n| {
            zeige(n.round() as usize);
            // A click beside the grip is meant at once, pulling only where the hand lets go.
            if !haelt.get() {
                post.borrow_mut().push(Wunsch::Tu(Befehl::Steuersatz(n.round() as u8)));
            }
        });
        let haelt = zieht.clone();
        s.signals().drag_started().connect(move || haelt.set(true));
        let (post, haelt, griff) = (self.post.clone(), zieht.clone(), s.clone());
        s.signals().drag_ended().connect(move |_| {
            haelt.set(false);
            post.borrow_mut().push(Wunsch::Tu(Befehl::Steuersatz(griff.get_value().round() as u8)));
        });
        v
    }
    /// How much stays in the chest whatever is needed.
    pub(super) fn ruecklage(&self, welt: &Welt) -> Gd<HBoxContainer> {
        let n = welt.steuer.ruecklage;
        const SAGT: &str = "So viele Taler bleiben in der Truhe. Vom Rest werden Waffen und Baustoffe gekauft, und bei Not auch Essen und Holz.";
        let mut z = self.zeile(10);
        z.add_child(&self.bild(bild("bau", "burg"), 44., SAGT));
        z.add_child(&self.text("bleibt", 18, false));
        let mut ab = self.klein("−", Wunsch::Tu(Befehl::Ruecklage(stufe(n, false))));
        ab.set_disabled(n == 0);
        z.add_child(&ab);
        let mut l = self.zahl(&n.to_string(), 24, false, SAGT);
        l.set_custom_minimum_size(Vector2::new(56. * SCHRIFT.get(), 0.));
        l.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
        z.add_child(&l);
        z.add_child(&self.klein("+", Wunsch::Tu(Befehl::Ruecklage(stufe(n, true)))));
        z.add_child(&self.bild(bild("ware", "taler"), 30., SAGT));
        z.add_child(&self.messer(
            if n > 0 { welt.taler as f32 / n as f32 } else { 1. },
            90.,
            12.,
            if welt.taler < n { Color::from_rgb(1.6, 0.6, 0.45) } else { WEISS },
            if welt.taler < n { "In der Truhe liegt weniger. Bis sie wieder voll genug ist, kaufen wir nur bei Hunger und Kälte ein." } else { "In der Truhe liegt genug." },
        ));
        z
    }
    /// Every good somebody buys of us: how many go, and whether they may.
    pub(super) fn sperren(&self, welt: &Welt) -> Gd<HFlowContainer> {
        let mut k = HFlowContainer::new_alloc();
        k.add_theme_constant_override("h_separation", 10);
        k.add_theme_constant_override("v_separation", 8);
        k.set_custom_minimum_size(Vector2::new(HALB, 0.));
        k.set_mouse_filter(MouseFilter::IGNORE);
        for w in verkaeuflich(welt) {
            let zu = welt.steuer.gesperrt[w as usize];
            let frei = welt.kerbe_gilt(w).map_or(0, |k| welt.bestand(w).saturating_sub(k));
            let mut z = self.zeile(4);
            let mut b = self.knopf(ware(w), 40., !zu, "", Wunsch::Tu(Befehl::Sperre(w, !zu)));
            let wort = if zu {
                "Davon wird nichts verkauft. Klick hier, um es wieder zu erlauben.".to_string()
            } else if frei > 0 {
                format!("Wir haben {} übrig und verkaufen sie. Klick hier, um alles zu behalten.", texte::stueck(frei, w))
            } else {
                "Davon haben wir gerade nichts übrig. Klick hier, wenn auch später nichts verkauft werden soll.".into()
            };
            b.hinweis(&format!("{}\n{}", w.name(), umbrich(&wort)));
            if zu {
                fehlzeichen(&b.clone().upcast(), 40.);
                b.set_modulate(Color::from_rgb(0.72, 0.68, 0.66));
            }
            z.add_child(&b);
            let mut l = self.text(&if zu { "–".into() } else { frei.to_string() }, 18, false);
            l.set_custom_minimum_size(Vector2::new(26. * SCHRIFT.get(), 0.));
            z.add_child(&l);
            k.add_child(&z);
        }
        k
    }
    // What there is to decide
    /// Who has something to ask, what it is, and every way to go on with what it costs and brings.
    pub(super) fn anlass(&self, welt: &Welt, a: &Anlass) -> Gd<PanelContainer> {
        let mut r = self.rahmen("sprechblase", 9.);
        let mut z = self.zeile(14);
        let gesicht_ = match a.was {
            Geschaeft::Posten { haendler, .. } => welt.haendler.iter().find(|h| h.id == haendler).and_then(|h| bild("gesicht", texte::gastbild(h.gast))),
            Geschaeft::Nachfrage { partner, .. } => welt.partner(partner).and_then(|p| p.herr).map_or_else(|| bild("knopf", "leute"), |h| bild("grund", WAPPEN[h as usize])),
            Geschaeft::Schuld { haushalt, .. } => welt.dorf().find(|m| m.haushalt == haushalt && m.wer != regeln::leute::Wer::Kind).and_then(gesicht),
        };
        z.add_child(&self.bild(gesicht_, 60., ""));
        let mut v = self.stapel(6);
        v.set_h_size_flags(SizeFlags::EXPAND_FILL);
        v.add_child(&self.satz(&texte::handelsanlass(welt, a), 18, 330.));
        // The time that is left, as a bar that runs out.
        let rest = ((a.bis - welt.zeit) / (a.bis - a.seit).max(1.)) as f32;
        v.add_child(&self.messer(rest, 200., 8., if rest < 0.3 { Color::from_rgb(1.6, 0.6, 0.45) } else { WEISS }, "So lange hast du noch Zeit."));
        z.add_child(&v);
        for (k, weg) in welt.anlass_wege(a).into_iter().enumerate() {
            let (o, n, wort) = texte::anlassweg(&a.was, k);
            let mut s = self.stapel(2);
            s.set_v_size_flags(SizeFlags::SHRINK_CENTER);
            let mut b = self.knopf(bild(o, n), 54., false, &umbrich(wort), Wunsch::Tu(Befehl::Anlass(a.id, k as u8)));
            b.set_disabled(!weg.geht);
            s.add_child(&b);
            let mut p = self.zeile(4);
            p.set_alignment(box_container::AlignmentMode::CENTER);
            p.set_custom_minimum_size(Vector2::new(74., 24.));
            for x in &weg.preis {
                let (b, n) = match *x {
                    Zug::Taler(n) => (bild("ware", "taler"), n),
                    Zug::Ware(w, n) => (ware(w), n),
                    Zug::Kopf(n) => (bild("knopf", "leute"), n),
                };
                p.add_child(&self.bild(b, 22., ""));
                p.add_child(&self.text(&if n < 0 { format!("−{}", -n) } else { format!("+{n}") }, 16, false));
            }
            for f in &weg.folgen {
                let zeichen = match *f {
                    Folge::Gunst(wer, n) => welt.partner(wer).and_then(|p| p.herr).map(|h| (bild("grund", WAPPEN[h as usize]), n)),
                    Folge::Laune(n) => Some((bild("grund", if n > 0 { "dank" } else { "groll" }), 0)),
                    Folge::Preis(w, n, _) => Some((ware(w), n)),
                    Folge::Aufschub(n) => Some((bild("lage", "wartet"), n as i32)),
                    Folge::Bleibt(..) | Folge::Vorrat(_) => None,
                };
                if let Some((b, n)) = zeichen {
                    p.add_child(&self.bild(b, 22., ""));
                    if n != 0 {
                        p.add_child(&self.text(&if n < 0 { format!("−{}", -n) } else { format!("+{n}") }, 16, false));
                    }
                }
            }
            s.add_child(&p);
            z.add_child(&s);
        }
        r.add_child(&z);
        r
    }
    /// A dealer who is here: his face and his purse.
    pub(super) fn haendlerkopf(&self, welt: &Welt, h: &regeln::markt::Haendler) -> Gd<HBoxContainer> {
        let mut z = self.zeile(10);
        let wer = welt.leute.iter().find(|m| m.rolle == Rolle::Haendler(h.id));
        z.add_child(&self.medaillon(
            bild("gesicht", texte::gastbild(h.gast)),
            56.,
            false,
            texte::haendler(h.gast, welt.tag()),
            wer.map_or(Wunsch::Sag(h.gast.name().into()), |m| Wunsch::Wahl(Wahl::Mensch(m.id))),
        ));
        z.add_child(&self.titel(h.gast.name(), 24, false));
        z.add_child(&self.bild(bild("ware", "taler"), 28., "Der Händler kauft nur, solange er noch Taler hat."));
        z.add_child(&self.zahl(&h.taler.to_string(), 20, false, "Der Händler kauft nur, solange er noch Taler hat."));
        if !h.da {
            z.add_child(&self.bild(bild("lage", "wartet"), 28., "Der Händler ist noch unterwegs."));
        }
        z
    }
    /// The one tile for every trade: the good, how many of it, and its price. There is nothing to press on it.
    fn schaukachel(&self, je_reihe: i32, oben: &Gd<HBoxContainer>, geht: bool) -> Gd<PanelContainer> {
        self.handelskachel(je_reihe, oben, None, geht)
    }
    /// The same with something to do below.
    pub(super) fn handelskachel(&self, je_reihe: i32, oben: &Gd<HBoxContainer>, unten: Option<&mut Gd<HBoxContainer>>, geht: bool) -> Gd<PanelContainer> {
        let mut r = self.rahmen("sprechblase", 8.);
        r.set_custom_minimum_size(Vector2::new(kachelbreite(je_reihe), 0.));
        let mut v = self.stapel(4);
        v.add_child(oben);
        if let Some(unten) = unten {
            unten.set_alignment(box_container::AlignmentMode::CENTER);
            unten.set_custom_minimum_size(Vector2::new(0., 36.));
            v.add_child(&*unten);
        }
        r.add_child(&v);
        if !geht {
            r.set_modulate(Color::from_rgba(1., 1., 1., 0.55));
        }
        r
    }
    /// What he has on the wagon, what one costs, and how many of them are for us.
    pub(super) fn kaufkachel(&self, welt: &Welt, h: Option<&regeln::markt::Haendler>, w: Ware) -> Gd<PanelContainer> {
        let bestellt = welt.bestellt[w as usize];
        let (preis, gruende) = h.map_or((welt.bestellpreis(w), vec![]), |h| (welt.kaufpreis(h, w), welt.preisgruende(h, w, true)));
        let mut o = self.angebot(w, h.map_or(bestellt, |h| h.wagen[w]), preis, &gruende, true);
        let mut mehr = Zusatz::preis(preis, &gruende, true);
        if bestellt > 0 {
            mehr.push(Zusatz::neu("knopf", "karre", format!("{bestellt} davon brauchen wir")));
        }
        o.zettel(w.name(), self.warenzettel(welt, w, mehr));
        self.schaukachel(5, &o, h.is_none() || h.is_some_and(|h| h.wagen[w] > 0))
    }
    pub(super) fn leihzeile(&self, welt: &Welt, h: &regeln::markt::Haendler) -> Gd<HBoxContainer> {
        let mut z = self.zeile(8);
        if welt.leiht(h) {
            let (n, dann) = welt.leihe(h);
            let mut b = self.wortknopf(&format!("{} leihen", texte::stueck(n as u32, Ware::Kohl)), 0., Wunsch::Tu(Befehl::Leihen(h.id)));
            b.hinweis("Im Winter kannst du einmal Kohl leihen, wenn das Essen knapp wird.");
            z.add_child(&b);
            z.add_child(&self.text(&format!("Zum Jahrmarkt musst du {dann} Körbe Kohl zurückgeben."), 18, false));
        } else {
            z.add_child(&self.posten(welt.schuldware, welt.schuld, 34., false));
            z.add_child(&self.text("Diese Menge musst du am Jahrmarkt zurückgeben.", 18, false));
        }
        z
    }
    /// What he takes off our hands, and how many we can spare. Before he is here the usual price stands there.
    pub(super) fn verkaufkachel(&self, welt: &Welt, h: Option<&regeln::markt::Haendler>, w: Ware) -> Gd<PanelContainer> {
        use regeln::markt::Bleibt;
        let zahlt = h.map_or(welt.marktpreis(w), |h| welt.erloes(h, w));
        let gruende = h.map_or(vec![], |h| welt.preisgruende(h, w, false));
        let geht = welt.kerbe_gilt(w).map_or(0, |k| welt.bestand(w).saturating_sub(k));
        let mager = zahlt < welt.mindestens(w);
        let mut o = self.angebot(w, geht as u16, zahlt, &gruende, false);
        let mut mehr = Zusatz::preis(zahlt, &gruende, false);
        if let Some((b, x)) = self.saettigung(welt, w) {
            mehr.push(x);
            warum::preisbalken(&mut o, &b);
        }
        if welt.steuer.gesperrt[w as usize] {
            mehr.push(Zusatz { gut: Some(false), ..Zusatz::neu("knopf", "nein", "Du hast den Verkauf gesperrt.") });
        } else if let Some((warum, menge)) = welt.bleibt_hier(w) {
            let (ordner, name, satz) = match warum {
                Bleibt::Bau => ("knopf", "bauen", format!("Für Baustellen behalten wir {menge} Stück zurück.")),
                Bleibt::Hunger => ("grund", "hunger", "Weil Familien hungern, behalten wir Essen zurück.".into()),
                Bleibt::Frost => ("grund", "kalt", "Weil Familien frieren, behalten wir Brennholz zurück.".into()),
                Bleibt::Winter => ("zeit", "winter", "Bis zum Frühling behalten wir Brennholz zurück, sonst reicht es nicht.".into()),
            };
            halt_oben(&mut o, &self.bild(bild(ordner, name), 24., &satz));
        } else if mager {
            mehr.push(Zusatz { gut: Some(false), ..Zusatz::neu("knopf", "markt", "unter Wert, bleibt da") });
        } else {
            mehr.push(Zusatz::neu("knopf", "markt", if geht > 0 { format!("Wir haben {geht} Stück übrig.") } else { "Davon haben wir nichts übrig.".into() }));
        }
        o.zettel(w.name(), self.warenzettel(welt, w, mehr));
        self.schaukachel(5, &o, geht > 0 && !mager)
    }
    /// Tiles beside each other, as many as fit, under the word for them.
    pub(super) fn kachelreihe(&self, wort: &str) -> (Gd<VBoxContainer>, Gd<HFlowContainer>) {
        let mut v = self.stapel(2);
        v.add_child(&self.text(wort, 18, false));
        let mut k = HFlowContainer::new_alloc();
        k.add_theme_constant_override("h_separation", KACHELLUFT);
        k.add_theme_constant_override("v_separation", KACHELLUFT);
        k.set_mouse_filter(MouseFilter::IGNORE);
        v.add_child(&k);
        (v, k)
    }
    /// A dealer who is still on his way: face, day, and what he likes to buy.
    pub(super) fn gastkopf(&self, welt: &Welt, g: regeln::markt::Gast, tage: u32) -> Gd<HBoxContainer> {
        let mut z = self.zeile(10);
        z.add_child(&self.bild(bild("gesicht", texte::gastbild(g)), 56., texte::haendler(g, welt.tag() + tage)));
        z.add_child(&self.titel(g.name(), 24, false));
        z.add_child(&self.bild(bild("lage", "wartet"), 26., "Noch unterwegs"));
        z.add_child(&self.text(&texte::in_tagen(tage), 19, false));
        z.add_child(&self.luft());
        z
    }
    /// The bar above counts the homes as well, the market does not.
    pub(super) fn im_lager(&self, o: &mut Gd<HBoxContainer>) {
        let b = self.bild(bild("grund", "vollesregal"), 20., "In unseren Lagern, ohne das in den Häusern");
        o.add_child(&b);
        o.move_child(&b, 1);
    }
    /// How much there is of a good and what one load costs. The rest stands on the slip.
    pub(super) fn angebot(&self, w: Ware, n: u16, preis: i32, gruende: &[(regeln::markt::Preisgrund, i32)], kauf: bool) -> Gd<HBoxContainer> {
        let mut z = self.posten_still(w, n, 38., false);
        z.set_mouse_filter(MouseFilter::STOP);
        z.add_child(&self.luft());
        if preis > 0 {
            // Green is good for us, red is not.
            z.add_child(&self.bild(bild("ware", "taler"), 24., ""));
            let mut l = self.text(&preis.to_string(), 19, false);
            let summe: i32 = gruende.iter().map(|x| x.1).sum::<i32>() * if kauf { -1 } else { 1 };
            if summe != 0 {
                l.add_theme_color_override("font_color", if summe > 0 { GUT } else { SCHLECHT });
            }
            z.add_child(&l);
        } else {
            z.add_child(&self.text("hat genug", 16, false));
        }
        z
    }
    /// What came in and what went out, per day, and what the next pay day takes.
    pub(super) fn beutel(&self, welt: &Welt) -> Gd<VBoxContainer> {
        use regeln::kasse::Posten as P;
        let mut t = self.stapel(10);
        t.set_custom_minimum_size(Vector2::new(HALB, 0.));
        let (w, tage) = (welt.woche(), welt.kassentage());
        let amtag = |n: i32| (n as f32 / tage as f32).round() as i32;
        let farbe = |mut l: Gd<Label>, n: i32| {
            l.add_theme_color_override("font_color", if n < 0 { SCHLECHT } else { GUT });
            l
        };
        let zeichen = |n: i32| if n < 0 { format!("−{}", -n) } else { format!("+{n}") };
        for p in P::ALLE {
            let (o, n, was) = match p {
                P::Zehnt => ("bau", "wohnhaus", "Steuer von den Häusern"),
                P::Markt => ("knopf", "markt", "Dein Anteil am Handel und Standgeld"),
                P::Hilfe => ("ware", "brot", "Essen und Holz für das Dorf"),
                P::Abgaben => ("rang", "burg", "Abgaben anderer Dörfer"),
                P::Verkauf => ("knopf", "markt", "Zeche aus dem Gästehaus"),
                P::Herren => ("rang", "burg", "Lohn der Nachbarn"),
                P::Dank => ("grund", "dank", "Dank und Funde"),
                P::Einkauf => ("knopf", "karre", "Eingekauft"),
                P::Bauen => ("knopf", "karte", "Land und Meister"),
                P::Sold => ("knopf", "wache", "Sold der Wache"),
                P::Burg => ("bau", "burg", "Ziegel und Mörtel für die Burg"),
            };
            let n_ = w[p as usize];
            if n_ == 0 {
                continue;
            }
            let mut z = self.zeile(10);
            let b = if p == P::Herren { bild("knopf", "helm") } else { bild(o, n) };
            z.add_child(&self.bild(b, 38., was));
            // As long as the sum is large against the largest.
            let groesste = w.iter().map(|n| n.abs()).max().unwrap_or(1).max(1);
            z.add_child(&self.balken(n_.abs() as f32 / groesste as f32, 220., 14., if n_ < 0 { SCHLECHT } else { WEISS }));
            z.add_child(&self.luft());
            z.add_child(&farbe(self.zahl(&zeichen(amtag(n_)), 20, false, was), n_));
            t.add_child(&z);
        }
        let summe: i32 = w.iter().sum();
        let mut z = self.zeile(8);
        z.add_child(&self.bild(bild("ware", "taler"), 38., "Taler"));
        z.add_child(&self.text("am Tag", 18, false));
        z.add_child(&self.luft());
        z.add_child(&farbe(self.titel(&zeichen(amtag(summe)), 28, false), summe));
        t.add_child(&self.streifen(&z, summe < 0));
        if welt.zahlt_sold() {
            let (sold, burg) = (welt.sold_gesamt(), welt.unterhalt());
            let fehlt = welt.sold_fehlt() > 0;
            let mut z = self.zeile(7);
            z.add_child(&self.bild(bild("lage", "wartet"), 28., "Zahltag"));
            z.add_child(&self.zahl(&texte::in_tagen(welt.zahltag_in()), 18, false, "Zahltag"));
            z.add_child(&self.luft());
            for (o, n, preis, was) in [("knopf", "wache", sold, "Sold der Wache"), ("bau", "burg", burg, "Ziegel und Mörtel für die Burg")] {
                z.add_child(&self.bild(bild(o, n), 30., was));
                let mut l = self.zahl(&preis.to_string(), 18, false, was);
                if fehlt {
                    l.add_theme_color_override("font_color", SCHLECHT);
                }
                z.add_child(&l);
            }
            if fehlt && welt.unterhalt_ruf() {
                z.add_child(&self.ansehen(1, false, "Der Burgunterhalt ist wieder ausgefallen. Das schadet deinem Ansehen bei den Nachbarn."));
            }
            t.add_child(&self.streifen(&z, fehlt));
        }
        t
    }
}
/// The steps go up and down to the same numbers, and never below nothing.
#[test]
fn die_ruecklage_geht_auf_und_ab() {
    let mut n = 0;
    let mut v = vec![];
    for _ in 0..13 {
        assert_eq!(stufe(stufe(n, true), false), n);
        n = stufe(n, true);
        v.push(n);
    }
    assert_eq!(v, [10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 150, 200, 250]);
    assert_eq!((stufe(0, false), stufe(7, false), stufe(7, true)), (0, 0, 10));
}
/// Whatever the hand does, the tithe is the point from which on people begin to mind.
#[test]
fn der_regler_zeigt_den_zehnt() {
    use regeln::steuer::ZEHNT;
    let laune = |n| Welt::neu(1).steuer_vorschau(n).laune;
    assert!(laune(ZEHNT) == 0. && laune(ZEHNT - 1) > 0. && laune(ZEHNT + 1) < 0.);
}
