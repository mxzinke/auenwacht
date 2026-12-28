//! What the bar at the top says under the mouse: not a list of sentences but a small slip, the thing itself large at the head,
//! how it goes with an arrow, and below a line what it is made of, with bars to compare.
use super::*;

const BREIT: f32 = 250.;

impl Werk {
    /// The thing, its name and how much of it there is.
    fn zettelkopf(&self, zeichen: Option<Gd<Texture2D>>, name: &str, menge: &str) -> Gd<HBoxContainer> {
        let mut z = self.zeile(10);
        z.set_custom_minimum_size(Vector2::new(BREIT * SCHRIFT.get(), 0.));
        z.add_child(&self.bild(zeichen, 44., ""));
        z.add_child(&self.titel(name, 23, false));
        z.add_child(&self.luft());
        z.add_child(&self.titel(menge, 27, false));
        z
    }
    fn zettelstrich(&self) -> Gd<ColorRect> {
        let mut s = ColorRect::new_alloc();
        s.set_color(Color::from_rgba(0.35, 0.2, 0.1, 0.35));
        s.set_custom_minimum_size(Vector2::new(0., 2.));
        s.set_mouse_filter(MouseFilter::IGNORE);
        s
    }
    /// What a click does, small and pale, always last.
    fn zettelfuss(&self, wort: &str) -> Gd<Label> {
        let mut l = self.text(wort, 15, false);
        l.set_modulate(Color::from_rgba(1., 1., 1., 0.65));
        l
    }
    fn zettelpfeil(&self, welt: &Welt, f: Fach) -> Option<Zusatz> {
        let r = welt.richtung(f);
        let wort = gross_anfang(&pfeilwort(welt, f)?);
        let z = Zusatz::neu("grund", pfeilname(r).unwrap_or("gleich"), wort);
        Some(if r == 0 { z } else { z.wie(r > 0) })
    }
    /// One good of the bar: where it lies, how it goes, and what the sites still want of it.
    pub(super) fn vorratszettel(&self, welt: &Welt, w: Ware, mehr: Vec<Zusatz>) -> Zettel {
        let (ich, [lager, haus]) = (self.clone(), welt.gezaehlt(w));
        let geht = self.zettelpfeil(welt, Fach::Ware(w));
        Rc::new(move || {
            let mut s = ich.stapel(7);
            s.add_child(&ich.zettelkopf(ware(w), w.name(), &(lager + haus).to_string()));
            geht.iter().filter(|g| g.bild.1 != "gleich").for_each(|g| s.add_child(&ich.zusatz(g)));
            s.add_child(&ich.zettelstrich());
            let mut z = ich.zeile(6);
            for (a, n, wort) in [("lager", lager, "im Lager"), ("wohnhaus", haus, "in Häusern")] {
                if n > 0 || a == "lager" {
                    z.add_child(&ich.bild(bild("bau", a), 30., ""));
                    z.add_child(&ich.text(&format!("{n} {wort}"), 17, false));
                    z.add_child(&ich.spalt(8.));
                }
            }
            s.add_child(&z);
            mehr.iter().for_each(|x| s.add_child(&ich.zusatz(x)));
            s.add_child(&ich.zettelfuss("Klick zeigt, wo es liegt"));
            s.upcast()
        })
    }
    /// All there is to eat, the most of it first, each with a bar.
    pub(super) fn essenszettel(&self, welt: &Welt) -> Zettel {
        let ich = self.clone();
        let mut alle: Vec<(Ware, u32)> = Ware::ESSEN.iter().map(|&x| (x, welt.gezaehlt(x).iter().sum())).collect();
        let haus: u32 = Ware::ESSEN.iter().map(|&x| welt.gezaehlt(x)[1]).sum();
        let ganz: u32 = alle.iter().map(|x| x.1).sum();
        alle.retain(|x| x.1 > 0);
        alle.sort_by_key(|x| std::cmp::Reverse(x.1));
        let geht = self.zettelpfeil(welt, Fach::Essen);
        Rc::new(move || {
            let mut s = ich.stapel(7);
            s.add_child(&ich.zettelkopf(ware(Ware::Brot), "Essen", &ganz.to_string()));
            geht.iter().for_each(|g| s.add_child(&if g.bild.1 == "gleich" { ich.zeile_nur_wort(&g.wort) } else { ich.zusatz(g) }));
            s.add_child(&ich.zettelstrich());
            let meist = alle.first().map_or(1, |x| x.1).max(1);
            for &(w, n) in &alle {
                let mut z = ich.zeile(8);
                z.add_child(&ich.bild(ware(w), 32., ""));
                let mut l = ich.text(w.name(), 17, false);
                l.set_custom_minimum_size(Vector2::new(84. * SCHRIFT.get(), 0.));
                z.add_child(&l);
                let mut b = ich.balken(n as f32 / meist as f32, 80., 10., WEISS);
                b.set_v_size_flags(SizeFlags::SHRINK_CENTER);
                z.add_child(&b);
                z.add_child(&ich.luft());
                z.add_child(&ich.text(&n.to_string(), 19, false));
                s.add_child(&z);
            }
            if haus > 0 {
                s.add_child(&ich.zusatz(&Zusatz::neu("bau", "wohnhaus", format!("Davon liegen {haus} schon in den Häusern"))));
            }
            s.upcast()
        })
    }
    fn zeile_nur_wort(&self, wort: &str) -> Gd<HBoxContainer> {
        let mut z = self.zeile(0);
        z.add_child(&self.text(wort, 17, false));
        z
    }
    /// The chest: what yesterday brought, the tax, and what is due next.
    pub(super) fn talerzettel(&self, welt: &Welt) -> Zettel {
        let (ich, taler, satz) = (self.clone(), welt.taler, welt.steuer.satz);
        let mut zeilen = vec![];
        if let Some(g) = welt.kasse_gestern() {
            let n: i32 = g.iter().sum();
            zeilen.push(Zusatz::neu("ware", "taler", if n < 0 { format!("Gestern −{}", -n) } else { format!("Gestern +{n}") }).wie(n >= 0));
        }
        zeilen.push(Zusatz::neu("grund", "steuer", format!("{satz} % Steuer")));
        if welt.zahlt_sold() {
            let (wann, fehlt) = (texte::in_tagen(welt.zahltag_in()), welt.sold_fehlt());
            let ganz = welt.sold_gesamt() + welt.unterhalt();
            zeilen.push(if fehlt > 0 {
                Zusatz::neu("lage", "wartet", format!("Sold {wann}, uns fehlen noch {fehlt}")).wie(false)
            } else {
                Zusatz::neu("lage", "wartet", format!("Zahltag {wann}, {ganz} Taler"))
            });
        }
        Rc::new(move || {
            let mut s = ich.stapel(7);
            s.add_child(&ich.zettelkopf(bild("ware", "taler"), "Taler", &taler.to_string()));
            s.add_child(&ich.zettelstrich());
            zeilen.iter().for_each(|x| s.add_child(&ich.zusatz(x)));
            s.add_child(&ich.zettelfuss("Klick öffnet Steuern und Truhe"));
            s.upcast()
        })
    }
    /// A hint of several lines: what it is as a heading, the rest smaller below.
    pub(super) fn wortzettel(&self, wort: &str) -> Gd<Control> {
        let Some((kopf, rest)) = wort.split_once('\n').filter(|(k, r)| k.chars().count() <= 24 && !k.ends_with(['.', '!', '?', ',']) && !r.trim().is_empty()) else {
            return self.text(wort, 18, false).upcast();
        };
        let mut s = self.stapel(4);
        s.add_child(&self.titel(kopf, 21, false));
        s.add_child(&self.text(rest, 17, false));
        s.upcast()
    }
}
