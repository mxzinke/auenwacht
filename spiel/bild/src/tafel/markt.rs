//! The market: what the trader brings, what the village sells, what is ordered.
use super::*;

/// Between the tiles on the market.
const KACHELLUFT: i32 = 8;
/// A tile on the market, when so many stand beside each other. It keeps this width whatever is written on it.
fn kachelbreite(je_reihe: i32) -> f32 {
    ((BLATTBREITE - ROLLBALKEN - (KACHELLUFT * (je_reihe - 1)) as f32) / je_reihe as f32).floor()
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
        // Who brings it, and whether he shall.
        if let Some(h) = welt.am_stand(w) {
            let wort = format!("{} bietet {} auf dem Markt an. Klick hier, um den Markt zu öffnen.", h.gast.name(), texte::stueck(h.wagen[w] as u32, w));
            z.add_child(&self.medaillon(bild("gesicht", texte::gastbild(h.gast)), 44., true, &wort, Wunsch::Blatt(Some(Blatt::Markt))));
        } else if let Some((tag, gast)) = welt.bringt_wann(w) {
            let da = welt.bestellt[w as usize];
            let wann = texte::in_tagen(tag.saturating_sub(welt.tag()));
            let k = if da > 0 {
                format!("{} soll {wann} {} liefern. Klick hier zum Abbestellen.", gast.name(), texte::stueck(da as u32, w))
            } else {
                format!("Bestell {} bei {} für etwa {} Taler. Die Lieferung kommt {wann}.", texte::stueck(4, w), gast.name(), (w.wert() + 1) * 4)
            };
            if da > 0 {
                z.add_child(&self.zahl(&format!("+{da}"), 18, false, "Bestellt"));
            }
            z.add_child(&self.medaillon(bild("gesicht", texte::gastbild(gast)), 44., da > 0, &k, Wunsch::Tu(Befehl::Bestelle(w, if da > 0 { 0 } else { 4 }))));
        }
        s.add_child(&z);
        // The notch: what lies above it goes to market.
        let k = welt.kerben[w as usize];
        let mut z = self.zeile(5);
        let setze = |n: Option<u16>| Wunsch::Tu(Befehl::Kerbe(w, n));
        let mut stand = self.knopf(
            bild("knopf", "markt"),
            34.,
            k.is_some(),
            if k.is_some() { "Nicht mehr verkaufen" } else { "Verkaufen, was übrig ist" },
            setze(if k.is_some() { None } else { Some((welt.ziel(w) as u16).max(4)) }),
        );
        // A dark stall: none of it goes to market.
        if k.is_none() {
            stand.set_modulate(Color::from_rgb(0.62, 0.6, 0.58));
        }
        z.add_child(&stand);
        match k {
            Some(k) => {
                z.add_child(&self.klein("−", setze(Some(k.saturating_sub(5)))));
                let mut l = self.zahl(&k.to_string(), 19, false, "Diesen Vorrat behältst du beim Verkauf.");
                l.set_custom_minimum_size(Vector2::new(30., 0.));
                l.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
                z.add_child(&l);
                z.add_child(&self.plus(k, 5, |n| setze(Some(n))));
            }
            None => {}
        }
        z.add_child(&self.luft());
        z.add_child(&self.buchknopf(34., crate::hausbuchtexte::Seite::Ware(w)));
        s.add_child(&z);
        r.add_child(&s);
        r.set_h_size_flags(SizeFlags::EXPAND_FILL);
        r.set_custom_minimum_size(Vector2::new(215., 0.));
        r
    }
    /// More of it, up to where counting ends.
    fn plus(&self, n: u16, um: u16, was: impl Fn(u16) -> Wunsch) -> Gd<Button> {
        let neu = mehr(n, um);
        let mut b = self.klein("+", was(neu));
        b.set_disabled(neu <= n);
        b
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
    /// The one tile for every trade: above the good, how much there is and its price, below what one can do about it.
    pub(super) fn handelskachel(&self, je_reihe: i32, oben: &Gd<HBoxContainer>, unten: &mut Gd<HBoxContainer>, geht: bool) -> Gd<PanelContainer> {
        let mut r = self.rahmen("sprechblase", 8.);
        r.set_custom_minimum_size(Vector2::new(kachelbreite(je_reihe), 0.));
        let mut v = self.stapel(4);
        v.add_child(oben);
        unten.set_alignment(box_container::AlignmentMode::CENTER);
        unten.set_custom_minimum_size(Vector2::new(0., 36.));
        v.add_child(&*unten);
        r.add_child(&v);
        if !geht {
            r.set_modulate(Color::from_rgba(1., 1., 1., 0.55));
        }
        r
    }
    pub(super) fn kaufkachel(&self, welt: &Welt, h: &regeln::markt::Haendler, w: Ware) -> Gd<PanelContainer> {
        let n = h.wagen[w];
        let mut k = self.zeile(4);
        for menge in [1, 5] {
            let mut b = self.klein(&format!("+{menge}"), Wunsch::Tu(Befehl::Kaufe { haendler: h.id, ware: w, menge }));
            b.hinweis(&format!("Du kaufst {} für {} Taler.", texte::stueck(menge as u32, w), welt.gesamtpreis(h, w, menge)));
            b.set_disabled(!h.da || n < menge || welt.taler < welt.gesamtpreis(h, w, menge));
            k.add_child(&b);
        }
        let (preis, gruende) = (welt.kaufpreis(h, w), welt.preisgruende(h, w, true));
        let mut o = self.angebot(w, n, preis, &gruende, true);
        o.zettel(w.name(), self.warenzettel(welt, w, Zusatz::preis(preis, &gruende, true)));
        self.handelskachel(5, &o, &mut k, n > 0)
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
    /// What he takes off our hands; the notch decides how much stays. Before he is here the usual price stands there.
    pub(super) fn verkaufkachel(&self, welt: &Welt, h: Option<&regeln::markt::Haendler>, w: Ware) -> Gd<PanelContainer> {
        let da = welt.gezaehlt(w)[0];
        let kerbe = welt.kerben[w as usize];
        let zahlt = h.map_or(welt.marktpreis(w), |h| welt.erloes(h, w));
        let gruende = h.map_or(vec![], |h| welt.preisgruende(h, w, false));
        let gilt = welt.kerbe_gilt(w).unwrap_or(0);
        let geht = da.saturating_sub(gilt);
        let billig = welt.billig[w as usize];
        let mager = zahlt < welt.mindestens(w);
        // He buys from the store only, what lies in the homes is not for sale.
        let mut o = self.angebot(w, da as u16, zahlt, &gruende, false);
        let mut mehr = Zusatz::preis(zahlt, &gruende, false);
        if let Some((b, x)) = self.saettigung(welt, w) {
            mehr.push(x);
            warum::preisbalken(&mut o, &b);
        }
        let setze = |n: Option<u16>| Wunsch::Tu(Befehl::Kerbe(w, n));
        let mut k = self.zeile(4);
        if let Some(n) = kerbe {
            // One by one below ten, then in fives.
            let ab = if n <= 10 { n.checked_sub(1) } else { Some(n - 5) };
            k.add_child(&self.klein("−", setze(ab)));
            let mut z = self.zeile(3);
            z.add_child(&self.bild(bild("grund", "vollesregal"), 26., ""));
            z.add_child(&self.text(&n.to_string(), 19, false));
            if w.wert() <= 1 || !(mager || billig) {
                z.add_child(&self.text("bleiben", 16, false));
            }
            self.sag(&z.clone().upcast(), &format!("Du behältst mindestens {n} Stück. An jedem Markttag steht der Überschuss zum Verkauf."));
            k.add_child(&z);
            k.add_child(&self.plus(n, if n < 10 { 1 } else { 5 }, |n| setze(Some(n))));
            if let Some((warum, menge)) = welt.bleibt_hier(w).filter(|b| b.1 > n as u32) {
                use regeln::markt::Bleibt;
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
                mehr.push(Zusatz::neu("knopf", "markt", if geht > 0 { format!("Du kannst {geht} Stück verkaufen.") } else { "Du hast keinen Überschuss zum Verkaufen.".into() }));
            }
        } else {
            // How many go is said before the click, and how many stay.
            let bleibt = (welt.ziel(w) as u16).min((da / 2) as u16);
            let weg = da.saturating_sub(bleibt as u32);
            let mut b = self.wortknopf(&if weg > 0 { format!("{weg} verkaufen") } else { "Verkaufen".into() }, 0., setze(Some(bleibt)));
            b.hinweis(&umbrich(&format!("Du gibst {weg} Stück zum Verkauf frei und behältst {bleibt}. Mit − und + änderst du die Reserve.")));
            b.set_custom_minimum_size(Vector2::new(96., 34.));
            b.add_theme_font_size_override("font_size", gross(16));
            b.set_disabled(zahlt == 0 || da == 0);
            k.add_child(&b);
        }
        o.zettel(w.name(), self.warenzettel(welt, w, mehr));
        // Cheap or not at all: only worth a switch while he pays too little.
        if kerbe.is_some() && w.wert() > 1 && (mager || billig) {
            let halb = (w.wert() + 1) / 2;
            let satz = if billig {
                format!("Du verkaufst ab {halb} Talern. Klick hier, um wieder den vollen Wert zu verlangen ({}).", w.wert())
            } else {
                format!("Du verlangst den vollen Wert ({}). Klick hier, um schon ab {halb} Talern zu verkaufen.", w.wert())
            };
            let mut b = self.klein("½", Wunsch::Tu(Befehl::Billig(w, !billig)));
            b.hinweis(&umbrich(&satz));
            if billig {
                b.add_theme_stylebox_override("normal", &rahmenkasten("knopf_an", 5.));
            } else {
                b.set_modulate(Color::from_rgba(1., 1., 1., 0.65));
            }
            k.add_child(&b);
        }
        let mut r = self.handelskachel(if SCHRIFT.get() > 1.1 { 3 } else { 4 }, &o, &mut k, h.is_none() || !mager);
        if kerbe.is_some() && geht > 0 && !mager {
            r.add_theme_stylebox_override("panel", &kasten("knopf_hell", 16.));
        }
        r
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
        // What the order will cost, red when the purse does not reach.
        let summe = welt.bestellsumme(g);
        if summe > 0 {
            let reicht = summe <= welt.taler;
            let satz = if reicht {
                "Hier siehst du den geschätzten Preis. Du zahlst bei Lieferung."
            } else {
                "Deine Taler reichen nicht für die ganze Bestellung. Du erhältst nur, was du bezahlen kannst."
            };
            let mut k = self.zeile(4);
            k.add_child(&self.bild(bild("knopf", "wunsch"), 26., ""));
            let mut l = self.text(&format!("−{summe}"), 22, false);
            if !reicht {
                l.add_theme_color_override("font_color", SCHLECHT);
            }
            k.add_child(&l);
            k.add_child(&self.bild(bild("ware", "taler"), 26., ""));
            self.sag(&k.clone().upcast(), satz);
            z.add_child(&k);
        }
        z
    }
    /// One of his goods, to order from.
    pub(super) fn bestellkachel(&self, welt: &Welt, w: Ware) -> Gd<PanelContainer> {
        let da = welt.bestellt[w as usize];
        // Our own stock, said to be ours.
        let hier = welt.gezaehlt(w)[0];
        let preis = welt.bestellpreis(w);
        let mut o = self.angebot(w, hier as u16, preis, &[], true);
        self.im_lager(&mut o);
        o.zettel(w.name(), self.warenzettel(welt, w, vec![Zusatz::neu("ware", "taler", format!("ungefähr {preis} je Stück"))]));
        let mut k = self.zeile(4);
        if let Some(n) = bogen::vorschlag(w).filter(|_| da == 0) {
            return self.vorschlagskachel(welt, w, n, &o, &mut k);
        }
        let setze = |n: u16| Wunsch::Tu(Befehl::Bestelle(w, n));
        let mut weniger = self.klein("−", setze(da.saturating_sub(1)));
        weniger.set_disabled(da == 0);
        k.add_child(&weniger);
        let mut l = self.zahl(&da.to_string(), 21, false, "Du bestellst diese Menge. Bei Lieferung erhältst du so viel, wie du bezahlen kannst.");
        l.set_custom_minimum_size(Vector2::new(34., 0.));
        l.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
        if da > 0 {
            l.add_theme_color_override("font_color", GUT);
        }
        k.add_child(&l);
        k.add_child(&self.plus(da, 1, setze));
        self.handelskachel(5, &o, &mut k, true)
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
        t.set_custom_minimum_size(Vector2::new(330., 0.));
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
            z.add_child(&self.balken(n_.abs() as f32 / groesste as f32, 150., 12., if n_ < 0 { SCHLECHT } else { WEISS }));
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
/// No store holds more. A number that has grown beyond it stays as it is, and only goes down.
const HOECHSTENS: u16 = 999;
fn mehr(n: u16, um: u16) -> u16 {
    n.saturating_add(um).min(HOECHSTENS.max(n))
}
/// 25: at the end of its range the plus set the number to nought.
#[test]
fn ein_plus_macht_nie_weniger() {
    for n in [0, 9, 10, 994, 995, 998, 999, 1000, 65_530, 65_531, 65_535] {
        for um in [1, 5] {
            assert!(mehr(n, um) >= n && mehr(n, um) <= HOECHSTENS.max(n), "{n} + {um} = {}", mehr(n, um));
        }
    }
    assert_eq!((mehr(3, 1), mehr(10, 5), mehr(997, 5)), (4, 15, 999));
}
