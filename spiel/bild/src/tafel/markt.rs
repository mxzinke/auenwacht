//! Two sheets that both fill the chest. The chest: the tax, what stays in it, where the thalers come from and where they go.
//! The market: who stands there with what, what there is to decide, and what we sell. It runs by itself.
use super::*;
use regeln::anlass::{Anlass, Folge, Geschaeft};
use regeln::dank::Zug;
use regeln::markt::Gast;
use regeln::steuer::HOECHSTSATZ;
use std::cell::Cell;

/// Half of the sheet, for the levers on the left, and on the right for what is up and where the money went.
pub(super) const HALB: f32 = (BLATTBREITE - ROLLBALKEN - 28.) / 2.;
/// What somebody who comes to us would buy, each good once.
pub(super) fn verkaeuflich(welt: &Welt) -> Vec<Ware> {
    let gaeste = [Gast::Kraemer, Gast::Salzfuhrmann, Gast::Tuchhaendlerin, Gast::Kornhaendler];
    let will = |w: &Ware| gaeste.iter().any(|g| g.will().contains(w));
    Ware::ALLE.into_iter().filter(will).filter(|&w| welt.bestand(w) > 0 || welt.steuer.gesperrt[w as usize]).collect()
}
/// A family that cannot pay its tax: that is about the chest, not about the market.
pub(super) fn um_schuld(a: &Anlass) -> bool {
    matches!(a.was, Geschaeft::Schuld { .. })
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
        z.add_child(&self.bild(bild("knopf", "leute"), 46., "Je weiter der Regler links steht, desto mehr bleibt den Leuten, und das freut sie."));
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
        z.add_child(&self.bild(bild("knopf", "truhe"), 46., "Bei hohen Steuern verstecken die Leute Geld. Dann kann trotz höherem Satz weniger in die Truhe kommen."));
        let mut prozent = self.titel("", 30, false);
        prozent.set_custom_minimum_size(Vector2::new(76. * SCHRIFT.get(), 0.));
        prozent.set_horizontal_alignment(godot::global::HorizontalAlignment::RIGHT);
        z.add_child(&prozent);
        v.add_child(&z);
        // What comes of it: thalers a day, and a bar of faces from grim to glad.
        let mut z = self.zeile(8);
        const BRINGT: &str = "So viel wird die Steuer in den nächsten Tagen wohl einbringen. Was gestern wirklich kam und ging, steht rechts daneben.";
        z.add_child(&self.bild(bild("ware", "taler"), 30., BRINGT));
        z.add_child(&self.text("etwa", 17, false));
        let mut taler = self.zahl("", 24, false, BRINGT);
        taler.set_custom_minimum_size(Vector2::new(54. * SCHRIFT.get(), 0.));
        z.add_child(&taler);
        z.add_child(&self.text("am Tag", 17, false));
        z.add_child(&self.luft());
        const SAGT: &str = "Der neue Satz gilt sofort. Für die Stimmung zählt jeden Morgen der höchste Satz seit dem letzten Morgen.";
        z.add_child(&self.bild(bild("grund", "groll"), 30., SAGT));
        let mut laune = self.messer(0., 90., 14., WEISS, SAGT);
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
        if let Some(z) = self.verschwiegen(welt) {
            v.add_child(&z);
        }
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
        const SAGT: &str = "So viele Taler lassen wir immer in der Truhe liegen. Nur wenn jemand hungert oder friert, geben wir auch davon etwas aus.";
        let mut z = self.zeile(10);
        z.add_child(&self.bild(bild("knopf", "truhe"), 46., SAGT));
        z.add_child(&self.text("behalten", 18, false));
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
        k.set_custom_minimum_size(Vector2::new(BLATTBREITE - ROLLBALKEN, 0.));
        k.set_mouse_filter(MouseFilter::IGNORE);
        let waren = verkaeuflich(welt);
        if waren.is_empty() {
            k.add_child(&self.text("Noch haben wir nichts zu verkaufen.", 18, false));
        }
        for w in waren {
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
        let mut ganz = self.stapel(6);
        let mut z = self.zeile(12);
        let gesicht_ = match a.was {
            Geschaeft::Posten { haendler, .. } => welt.haendler.iter().find(|h| h.id == haendler).and_then(|h| bild("gesicht", texte::gastbild(h.gast))),
            Geschaeft::Nachfrage { partner, .. } => welt.partner(partner).and_then(|p| p.herr).map_or_else(|| bild("knopf", "leute"), |h| bild("grund", WAPPEN[h as usize])),
            Geschaeft::Schuld { haushalt, .. } => welt.dorf().find(|m| m.haushalt == haushalt && m.wer != regeln::leute::Wer::Kind).and_then(gesicht),
        };
        z.add_child(&self.bild(gesicht_, 56., ""));
        let mut v = self.stapel(6);
        v.set_h_size_flags(SizeFlags::EXPAND_FILL);
        v.add_child(&self.satz(&texte::handelsanlass(welt, a), 18, 260.));
        // The time that is left, as a bar that runs out.
        let rest = ((a.bis - welt.zeit) / (a.bis - a.seit).max(1.)) as f32;
        v.add_child(&self.messer(rest, 200., 8., if rest < 0.3 { Color::from_rgb(1.6, 0.6, 0.45) } else { WEISS }, "So lange hast du noch Zeit."));
        z.add_child(&v);
        ganz.add_child(&z);
        let mut z = self.zeile(14);
        z.set_alignment(box_container::AlignmentMode::CENTER);
        for (k, weg) in welt.anlass_wege(a).into_iter().enumerate() {
            let (o, n, wort) = texte::anlassweg(&a.was, k);
            let mut s = self.stapel(2);
            s.set_v_size_flags(SizeFlags::SHRINK_CENTER);
            let mut b = self.knopf(bild(o, n), 48., false, &umbrich(wort), Wunsch::Tu(Befehl::Anlass(a.id, k as u8)));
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
        ganz.add_child(&z);
        r.add_child(&ganz);
        r
    }
    /// Who it is, and below the name what there is to say in a word: how much he has in his purse, or when he comes.
    pub(super) fn standkopf(&self, gesicht: &Gd<Control>, name: &str, darunter: &Gd<HBoxContainer>) -> Gd<HBoxContainer> {
        let mut z = self.zeile(8);
        // One below the other they all begin at the same edge.
        z.set_custom_minimum_size(Vector2::new(56. + 124. * SCHRIFT.get(), 0.));
        z.add_child(gesicht);
        let mut v = self.stapel(0);
        v.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        let mut n = self.passend(self.titel(name, 17, false), 122. * SCHRIFT.get());
        n.set_h_size_flags(SizeFlags::SHRINK_BEGIN);
        v.add_child(&n);
        v.add_child(darunter);
        z.add_child(&v);
        z
    }
    pub(super) fn haendlerkopf(&self, welt: &Welt, g: Gast, da: Option<&regeln::markt::Haendler>, tage: u32) -> Gd<HBoxContainer> {
        let wer = da.and_then(|h| welt.leute.iter().find(|m| m.rolle == Rolle::Haendler(h.id)));
        let tu = wer.map_or(Wunsch::Sag(g.name().into()), |m| Wunsch::Wahl(Wahl::Mensch(m.id)));
        let gesicht = self.medaillon(bild("gesicht", texte::gastbild(g)), 48., false, texte::haendler(g, welt.tag() + tage), tu);
        let mut z = self.zeile(4);
        if let Some(h) = da {
            const HAT: &str = "So viele Taler hat der Händler noch dabei. Mehr kann er uns heute nicht bezahlen.";
            z.add_child(&self.bild(bild("ware", "taler"), 20., HAT));
            z.add_child(&self.zahl(&h.taler.to_string(), 17, false, HAT));
        }
        if da.is_none_or(|h| !h.da) {
            z.add_child(&self.bild(bild("lage", "wartet"), 20., "Der Händler ist noch unterwegs."));
        }
        if da.is_none() {
            z.add_child(&self.text(&texte::in_tagen(tage), 17, false));
        }
        self.standkopf(&gesicht.upcast(), g.name(), &z)
    }
    /// One good at a stall: its picture, below it what a load costs. How many there are and why it costs that stands on the slip.
    fn warenzelle(&self, w: Ware, preis: i32, summe: i32, geht: bool) -> (Gd<VBoxContainer>, Gd<TextureRect>) {
        let mut v = self.stapel(0);
        v.set_mouse_filter(MouseFilter::STOP);
        v.set_custom_minimum_size(Vector2::new(46. * SCHRIFT.get(), 0.));
        let mut b = self.bild(ware(w), 34., "");
        b.set_h_size_flags(SizeFlags::SHRINK_CENTER);
        v.add_child(&b);
        v.add_child(&self.stueckpreis(preis, summe));
        if !geht {
            v.set_modulate(Color::from_rgba(1., 1., 1., 0.5));
        }
        (v, b)
    }
    /// A small coin and a number. Green is good for us, red is not.
    fn stueckpreis(&self, preis: i32, summe: i32) -> Gd<HBoxContainer> {
        let mut z = self.zeile(2);
        z.set_alignment(box_container::AlignmentMode::CENTER);
        if preis <= 0 {
            z.add_child(&self.text("–", 16, false));
            return z;
        }
        z.add_child(&self.bild(bild("ware", "taler"), 15., ""));
        let mut l = self.text(&preis.to_string(), 16, false);
        if summe != 0 {
            l.add_theme_color_override("font_color", if summe > 0 { GUT } else { SCHLECHT });
        }
        z.add_child(&l);
        z
    }
    /// A word and the goods it speaks of, side by side.
    pub(super) fn warengruppe(&self, wort: &str) -> (Gd<HBoxContainer>, Gd<HBoxContainer>) {
        let (mut z, k) = (self.zeile(6), self.zeile(2));
        z.add_child(&self.text(wort, 17, false));
        z.add_child(&k);
        (z, k)
    }
    /// What he has on the wagon and what one costs. Before he is here it is what we have asked him for.
    pub(super) fn kaufzelle(&self, welt: &Welt, h: Option<&regeln::markt::Haendler>, w: Ware) -> Gd<VBoxContainer> {
        let bestellt = welt.bestellt[w as usize];
        let (preis, gruende) = h.map_or((welt.bestellpreis(w), vec![]), |h| (welt.kaufpreis(h, w), welt.preisgruende(h, w, true)));
        let (mut o, _) = self.warenzelle(w, preis, -gruende.iter().map(|x| x.1).sum::<i32>(), h.is_none_or(|h| h.wagen[w] > 0));
        let mut mehr = Zusatz::preis(preis, &gruende, true);
        if let Some(h) = h {
            mehr.push(Zusatz::neu("knopf", "karre", format!("{} hat er dabei", h.wagen[w])));
        }
        if bestellt > 0 {
            mehr.push(Zusatz::neu("bau", "lager", format!("{bestellt} davon brauchen wir")));
        }
        o.zettel(w.name(), self.warenzettel(welt, w, mehr));
        o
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
    /// What he takes off our hands. Pale is what we have nothing of to spare, or what stays here for a reason, and then the reason stands beside it.
    pub(super) fn verkaufzelle(&self, welt: &Welt, h: Option<&regeln::markt::Haendler>, w: Ware) -> Gd<VBoxContainer> {
        use regeln::markt::Bleibt;
        let zahlt = h.map_or(welt.marktpreis(w), |h| welt.erloes(h, w));
        let gruende = h.map_or(vec![], |h| welt.preisgruende(h, w, false));
        let geht = welt.kerbe_gilt(w).map_or(0, |k| welt.bestand(w).saturating_sub(k));
        let mager = zahlt < welt.mindestens(w);
        let (mut o, b) = self.warenzelle(w, zahlt, gruende.iter().map(|x| x.1).sum(), geht > 0 && !mager);
        let mut mehr = Zusatz::preis(zahlt, &gruende, false);
        mehr.extend(self.saettigung(welt, w));
        if welt.steuer.gesperrt[w as usize] {
            mehr.push(Zusatz { gut: Some(false), ..Zusatz::neu("knopf", "nein", "Du hast den Verkauf gesperrt.") });
            fehlzeichen(&b.upcast(), 34.);
        } else if let Some((warum, menge)) = welt.bleibt_hier(w) {
            let (ordner, name, satz) = match warum {
                Bleibt::Bau => ("knopf", "bauen", format!("Für Baustellen behalten wir {menge} Stück zurück.")),
                Bleibt::Hunger => ("grund", "hunger", "Weil Familien hungern, behalten wir Essen zurück.".into()),
                Bleibt::Frost => ("grund", "kalt", "Weil Familien frieren, behalten wir Brennholz zurück.".into()),
                Bleibt::Winter => ("zeit", "winter", "Bis zum Frühling behalten wir Brennholz zurück, sonst reicht es nicht.".into()),
            };
            mehr.push(Zusatz::neu(ordner, name, satz));
            eckzeichen(&b.upcast(), bild(ordner, name), 18., Vector2::new(22., -2.));
        } else if mager {
            mehr.push(Zusatz { gut: Some(false), ..Zusatz::neu("knopf", "markt", "So wenig ist uns zu wenig, das behalten wir lieber.") });
        } else {
            mehr.push(Zusatz::neu("knopf", "markt", if geht > 0 { format!("Wir haben {geht} Stück übrig.") } else { "Davon haben wir nichts übrig.".into() }));
        }
        o.zettel(w.name(), self.warenzettel(welt, w, mehr));
        o
    }
    /// A whole wagon from the neighbours: the button is the good, below it how much that is and what it costs.
    pub(super) fn fuhrzelle(&self, welt: &Welt, w: Ware, n: u16, preis: i32) -> Gd<VBoxContainer> {
        let mut v = self.stapel(0);
        v.set_custom_minimum_size(Vector2::new(74. * SCHRIFT.get(), 0.));
        let wort = format!("Du bestellst {} für {preis} Taler. Jede weitere Fuhre in dieser Jahreszeit wird teurer.", texte::stueck(n as u32, w));
        let mut b = self.knopf(ware(w), 40., false, &wort, Wunsch::Tu(Befehl::Fuhre(w)));
        b.set_h_size_flags(SizeFlags::SHRINK_CENTER);
        b.set_disabled(preis > welt.taler);
        v.add_child(&b);
        let mut z = self.zeile(4);
        z.set_alignment(box_container::AlignmentMode::CENTER);
        z.add_child(&self.text(&format!("{n} für"), 15, false));
        z.add_child(&self.stueckpreis(preis, if preis > welt.taler { -1 } else { 0 }));
        v.add_child(&z);
        v
    }
    /// What came in yesterday and what went out, a bar for each, and what was left of it in the end.
    pub(super) fn gestern(&self, w: &[i32; regeln::kasse::POSTEN]) -> Gd<VBoxContainer> {
        use regeln::kasse::Posten as P;
        let mut t = self.stapel(3);
        let farbe = |mut l: Gd<Label>, n: i32| {
            l.add_theme_color_override("font_color", if n < 0 { SCHLECHT } else { GUT });
            l
        };
        let zeichen = |n: i32| if n < 0 { format!("−{}", -n) } else { format!("+{n}") };
        let summe: i32 = w.iter().sum();
        let mut z = self.zeile(8);
        z.add_child(&self.titel("Gestern", 21, false));
        z.add_child(&self.luft());
        z.add_child(&self.bild(bild("ware", "taler"), 28., "So viel war gestern am Ende mehr oder weniger in der Truhe."));
        z.add_child(&farbe(self.titel(&zeichen(summe), 24, false), summe));
        t.add_child(&z);
        // As long as the sum is large against the largest.
        let groesste = w.iter().map(|n| n.abs()).max().unwrap_or(1).max(1);
        // What came first, then what went, the most of each on top.
        let mut alle: Vec<P> = P::ALLE.into_iter().filter(|&p| w[p as usize] != 0).collect();
        alle.sort_by_key(|&p| (w[p as usize] < 0, -w[p as usize].abs()));
        for p in alle {
            let (o, n, was) = match p {
                P::Zehnt => ("bau", "wohnhaus", "Steuer von den Häusern"),
                P::Markt => ("knopf", "markt", "Dein Anteil am Handel und Standgeld"),
                P::Hilfe => ("ware", "brot", "Essen und Holz für das Dorf"),
                P::Abgaben => ("rang", "burg", "Abgaben anderer Dörfer"),
                P::Verkauf => ("bau", "gaestehaus", "Zeche aus dem Gästehaus"),
                P::Herren => ("knopf", "helm", "Von den Nachbarn und an sie"),
                P::Dank => ("grund", "dank", "Dank und Funde"),
                P::Einkauf => ("knopf", "karre", "Eingekauft"),
                P::Bauen => ("knopf", "karte", "Land und Meister"),
                P::Sold => ("knopf", "wache", "Sold der Wache"),
                P::Burg => ("bau", "burg", "Ziegel und Mörtel für die Burg"),
            };
            let n_ = w[p as usize];
            let mut z = self.zeile(10);
            z.add_child(&self.bild(bild(o, n), 28., was));
            z.add_child(&self.messer(n_.abs() as f32 / groesste as f32, 250., 12., if n_ < 0 { SCHLECHT } else { WEISS }, was));
            z.add_child(&self.luft());
            z.add_child(&farbe(self.zahl(&zeichen(n_), 18, false, was), n_));
            t.add_child(&z);
        }
        t
    }
    /// Who is out with the lord's purse just now, how much is in it, and at how many doors he still has to knock.
    pub(super) fn einsammler(&self, welt: &Welt) -> Gd<HFlowContainer> {
        let mut k = HFlowContainer::new_alloc();
        k.add_theme_constant_override("h_separation", 16);
        k.set_mouse_filter(MouseFilter::IGNORE);
        for s in &welt.steuer.sammler {
            let Some(m) = welt.wer(s.mensch) else { continue };
            let mut z = self.zeile(5);
            let wort = if s.markt {
                format!("{} holt gerade deinen Anteil vom Markt. Wollen wir mal schauen?", m.name)
            } else {
                format!("{} sammelt gerade die Steuer ein. Wollen wir mal schauen?", m.name)
            };
            z.add_child(&self.medaillon(gesicht(m), 44., false, &wort, Wunsch::Wahl(Wahl::Mensch(m.id))));
            const BEUTEL: &str = "So viel ist schon im Beutel. In die Truhe kommt es erst, wenn der Beutel in der Burg ist.";
            z.add_child(&self.bild(bild("ware", "taler"), 24., BEUTEL));
            z.add_child(&self.zahl(&(s.geld / regeln::steuer::PFENNIG).to_string(), 18, false, BEUTEL));
            if !s.haeuser.is_empty() {
                const TUEREN: &str = "An so vielen Türen wird heute noch geklopft.";
                z.add_child(&self.bild(bild("bau", "wohnhaus"), 26., TUEREN));
                z.add_child(&self.zahl(&s.haeuser.len().to_string(), 18, false, TUEREN));
            }
            k.add_child(&z);
        }
        k
    }
    /// What the next pay day takes.
    pub(super) fn zahltag(&self, welt: &Welt) -> Gd<PanelContainer> {
        let (sold, burg) = (welt.sold_gesamt(), welt.unterhalt());
        let soll = sold + burg;
        let bereit = welt.taler.min(soll);
        let fehlt = bereit < soll;
        let mut z = self.zeile(7);
        z.add_child(&self.bild(bild("lage", "wartet"), 26., "Zahltag"));
        z.add_child(&self.zahl(&texte::in_tagen(welt.zahltag_in()), 18, false, "Zahltag"));
        z.add_child(&self.luft());
        for (o, n, preis, was) in [("knopf", "wache", sold, "Sold der Wache"), ("bau", "burg", burg, "Ziegel und Mörtel für die Burg")] {
            z.add_child(&self.bild(bild(o, n), 28., was));
            let mut l = self.zahl(&preis.to_string(), 18, false, was);
            if fehlt {
                l.add_theme_color_override("font_color", SCHLECHT);
            }
            z.add_child(&l);
        }
        const RESERVE: &str = "Rücklage für den Zahltag";
        z.add_child(&self.bild(bild("knopf", "truhe"), 28., RESERVE));
        let mut l = self.zahl(&format!("{bereit}/{soll}"), 18, false, RESERVE);
        if fehlt {
            l.add_theme_color_override("font_color", SCHLECHT);
        }
        z.add_child(&l);
        if fehlt && welt.unterhalt_ruf() {
            z.add_child(&self.ansehen(1, false, "Der Burgunterhalt ist wieder ausgefallen. Das schadet deinem Ansehen bei den Nachbarn."));
        }
        self.streifen(&z, fehlt)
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
