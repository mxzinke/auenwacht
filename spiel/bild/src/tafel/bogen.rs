//! Sheets that stay: people, stores and market lie ready beside the picture, laid out and drawn, and only the rows that
//! have changed are written anew. A click pushes the sheet in, nothing more.
use super::markt::verkaeuflich;
use super::*;

/// One place in a list: whose it is, the state it was written in, and the thing itself.
struct Zeile {
    wer: u64,
    stempel: u64,
    knoten: Gd<Control>,
}
struct Liste {
    ort: Gd<Control>,
    zeilen: Vec<Zeile>,
}
impl Liste {
    fn neu(ort: Gd<Control>) -> Self {
        Self { ort, zeilen: vec![] }
    }
    /// Brings the places into this order, writing at most `noch` of them anew.
    fn richte(&mut self, soll: &[(u64, u64)], noch: &mut i32, mut baue: impl FnMut(u64) -> Gd<Control>) {
        let ort = &mut self.ort;
        self.zeilen.retain_mut(|z| {
            let bleibt = soll.iter().any(|s| s.0 == z.wer);
            if !bleibt {
                ort.remove_child(&z.knoten);
                z.knoten.queue_free();
            }
            bleibt
        });
        for &(wer, stempel) in soll {
            let alt = self.zeilen.iter().position(|z| z.wer == wer);
            if alt.is_some_and(|i| self.zeilen[i].stempel == stempel) {
                continue;
            }
            // Below zero it counts what has to wait.
            *noch -= 1;
            if *noch < 0 {
                continue;
            }
            let knoten = baue(wer);
            ort.add_child(&knoten);
            let neu = Zeile { wer, stempel, knoten };
            if let Some(i) = alt {
                let mut z = std::mem::replace(&mut self.zeilen[i], neu);
                ort.move_child(&self.zeilen[i].knoten, i as i32);
                ort.remove_child(&z.knoten);
                z.knoten.queue_free();
            } else {
                self.zeilen.push(neu);
            }
        }
        let platz = |z: &Zeile| soll.iter().position(|s| s.0 == z.wer);
        if !self.zeilen.is_sorted_by_key(platz) {
            self.zeilen.sort_by_key(platz);
            for (i, z) in self.zeilen.iter().enumerate() {
                ort.move_child(&z.knoten, i as i32);
            }
        }
    }
}
/// Faces under a heading.
struct Gruppe {
    ganz: Gd<VBoxContainer>,
    titel: Gd<Label>,
    wort: &'static str,
    zahl: Option<usize>,
    liste: Liste,
}
impl Gruppe {
    fn neu(w: &Werk, wort: &'static str) -> Self {
        let mut ganz = w.stapel(6);
        let titel = w.titel("", 22, false);
        ganz.add_child(&titel);
        let g = w.raster(kopfspalten(), 6);
        ganz.add_child(&g);
        Self { ganz, titel, wort, zahl: None, liste: Liste::neu(g.upcast()) }
    }
    /// Something beside the heading.
    fn sinn(&self, was: &Gd<HBoxContainer>) {
        let (mut ganz, titel) = (self.ganz.clone(), self.titel.clone());
        let mut z = HBoxContainer::new_alloc();
        z.add_theme_constant_override("separation", 24);
        ganz.remove_child(&titel);
        z.add_child(&titel);
        z.add_child(was);
        ganz.add_child(&z);
        ganz.move_child(&z, 0);
    }
    fn richte(&mut self, w: &Werk, wer: &[&regeln::leute::Mensch], noch: &mut i32) {
        if self.zahl != Some(wer.len()) {
            self.zahl = Some(wer.len());
            self.titel.set_text(&format!("{} ({})", self.wort, wer.len()));
        }
        let soll: Vec<_> = wer.iter().map(|m| (m.id as u64, stempel(|h| (&m.name, m.gesicht, m.wer as u8).hash(h)))).collect();
        self.liste.richte(&soll, noch, |id| w.kopfplatz(wer.iter().find(|m| m.id as u64 == id).unwrap()).upcast());
    }
}
impl Werk {
    /// The neighbours' wagon in one row: what it could bring and for how much, or where it is.
    fn fuhrzeile(&self, welt: &Welt) -> Gd<PanelContainer> {
        let (mut r, mut f, mut z) = (self.rahmen("sprechblase", 6.), self.reihen(), self.zeile(4));
        let da = welt.nachbarfuhre.da.as_ref();
        let kommt = da.map_or(regeln::nachbarfuhre::TAGE, |f| f.kommt.saturating_sub(welt.tag()));
        let im_tal = da.is_some_and(|f| f.mensch.is_some());
        z.add_child(&self.bild(bild("lage", "wartet"), 20., if da.is_some() { "So weit ist der Wagen." } else { "So lange braucht der Wagen bis zu uns." }));
        z.add_child(&self.text(&if im_tal { "im Tal".into() } else { texte::in_tagen(kommt) }, 17, false));
        let karre = self.bild(bild("knopf", "karre"), 48., "Beim Nachbarn kannst du einen ganzen Wagen bestellen. Du zahlst sofort.");
        f.add_child(&self.standkopf(&karre.upcast(), "Fuhre vom Nachbarn", &z));
        if let Some(x) = da {
            f.add_child(&self.posten_still(x.ware, x.menge, 38., false));
            if let Some(m) = x.mensch {
                f.add_child(&self.knopf(bild("knopf", "suche"), 40., false, "Wo ist er?", Wunsch::Wahl(Wahl::Mensch(m))));
            }
        } else {
            let (gruppe, mut zellen) = self.warengruppe("bringt");
            zellen.add_theme_constant_override("separation", 20);
            for (w, n) in regeln::nachbarfuhre::LADUNG {
                if let Some(preis) = welt.fuhrpreis(w) {
                    zellen.add_child(&self.fuhrzelle(welt, w, n, preis));
                }
            }
            f.add_child(&gruppe);
        }
        r.add_child(&f);
        r
    }
    /// Groups beside each other, and below each other only where the letters are large.
    fn reihen(&self) -> Gd<HFlowContainer> {
        let mut f = HFlowContainer::new_alloc();
        f.add_theme_constant_override("h_separation", 16);
        f.add_theme_constant_override("v_separation", 4);
        f.set_mouse_filter(MouseFilter::IGNORE);
        f
    }
}
/// One dealer on the market: who he is, what he brings, what he lends, what he takes.
struct Stand {
    wer: u64,
    ganz: Gd<PanelContainer>,
    kopf: Liste,
    bringt: Gd<HBoxContainer>,
    kauf: Liste,
    leihe: Liste,
    verkauf: Liste,
}
impl Stand {
    fn neu(w: &Werk, wer: u64) -> Self {
        let (mut ganz, mut v, mut f) = (w.rahmen("sprechblase", 6.), w.stapel(4), w.reihen());
        let [kopf, leihe] = [0; 2].map(|_| Liste::neu(w.stapel(0).upcast()));
        let [(bringt, kauf), (nimmt, verkauf)] = ["bringt", "kauft"].map(|n| w.warengruppe(n));
        let [kauf, verkauf] = [kauf, verkauf].map(|k| Liste::neu(k.upcast()));
        f.add_child(&kopf.ort);
        f.add_child(&bringt);
        f.add_child(&nimmt);
        v.add_child(&f);
        v.add_child(&leihe.ort);
        ganz.add_child(&v);
        Self { wer, ganz, kopf, bringt, kauf, leihe, verkauf }
    }
    /// Here, or still on his way: then what he has for us is what we have asked him for.
    fn richte(&mut self, w: &Werk, welt: &Welt, g: regeln::markt::Gast, da: Option<&regeln::markt::Haendler>, tage: u32, noch: &mut i32) {
        let wer = da.and_then(|x| welt.leute.iter().find(|m| m.rolle == Rolle::Haendler(x.id))).map(|m| m.id);
        let st = stempel(|h| (da.map(|x| (x.taler, x.da)), welt.tag(), tage, wer).hash(h));
        self.kopf.richte(&[(0, st)], noch, |_| w.haendlerkopf(welt, g, da, tage).upcast());
        let gruende = |x: Ware, kauf| da.map(|h| format!("{:?}", welt.preisgruende(h, x, kauf)));
        let mut soll = vec![];
        soll.extend(g.bringt().iter().map(|b| b.0).filter(|&x| gefragt(welt, x) && da.map_or(welt.bestellt[x as usize], |h| h.wagen[x]) > 0).map(|x| {
            let n = (da.map(|h| (h.wagen[x], welt.kaufpreis(h, x))), welt.bestellt[x as usize], welt.gezaehlt(x));
            (x as u64, stempel(|h| (n, gruende(x, true)).hash(h)))
        }));
        self.bringt.set_visible(!soll.is_empty());
        self.kauf.richte(&soll, noch, |x| w.kaufzelle(welt, da, Ware::ALLE[x as usize]).upcast());
        let leiht = da.is_some_and(|x| welt.leiht(x));
        let schuldet = da.is_some() && g == regeln::markt::Gast::Kornhaendler && welt.schuld > 0;
        self.leihe.ort.set_visible(leiht || schuldet);
        if let Some(x) = da.filter(|_| leiht || schuldet) {
            self.leihe.richte(&[(0, stempel(|h| (leiht, welt.schuld, welt.leihe(x)).hash(h)))], noch, |_| w.leihzeile(welt, x).upcast());
        }
        let mut soll = vec![];
        soll.extend(g.will().iter().map(|&x| {
            let stand = (welt.druck(x).map(|d| (d * 8.) as i32), welt.kerbe_gilt(x), welt.steuer.gesperrt[x as usize], welt.bleibt_hier(x), welt.gezaehlt(x));
            (x as u64, stempel(|h| (stand, da.map_or(welt.marktpreis(x), |h| welt.erloes(h, x)), gruende(x, false)).hash(h)))
        }));
        self.verkauf.richte(&soll, noch, |x| w.verkaufzelle(welt, da, Ware::ALLE[x as usize]).upcast());
    }
}
/// Who stands on the market sheet: the dealers who are here, or else those who come next.
fn markt(w: &Werk, welt: &Welt, ort: &mut Gd<VBoxContainer>, staende: &mut Vec<Stand>, noch: &mut i32) {
    use regeln::markt::Gast;
    let mut gaeste: Vec<(Gast, u32)> = vec![];
    if welt.haendler.is_empty() {
        // Nobody here: who comes next, and what he shall bring.
        let heute = welt.tag() + (welt.stunde() >= 7.) as u32;
        for tag in heute..heute + 2 * regeln::markt::SPANNE {
            for g in welt.gaeste(tag) {
                if gaeste.len() < 2 && gaeste.iter().all(|x| x.0 != g) {
                    gaeste.push((g, tag - welt.tag()));
                }
            }
        }
    }
    const GAST: u64 = 1 << 40;
    let soll: Vec<u64> = welt.haendler.iter().map(|h| h.id as u64).chain(gaeste.iter().map(|g| GAST + g.0 as u64)).collect();
    if !staende.iter().map(|s| s.wer).eq(soll.iter().copied()) {
        let mut alt = std::mem::take(staende);
        for (i, &wer) in soll.iter().enumerate() {
            let s = alt.iter().position(|s| s.wer == wer).map(|i| alt.swap_remove(i)).unwrap_or_else(|| {
                let s = Stand::neu(w, wer);
                ort.add_child(&s.ganz);
                s
            });
            ort.move_child(&s.ganz, i as i32);
            staende.push(s);
        }
        for mut s in alt {
            ort.remove_child(&s.ganz);
            s.ganz.queue_free();
        }
    }
    for (i, s) in staende.iter_mut().enumerate() {
        match welt.haendler.get(i) {
            Some(h) => s.richte(w, welt, h.gast, Some(h), 0, noch),
            None => s.richte(w, welt, gaeste[i].0, None, gaeste[i].1, noch),
        }
    }
}
/// What there is to decide: about a family's tax at the chest, everything else at the market.
struct Anlaesse {
    schuld: bool,
    liste: Liste,
}
impl Anlaesse {
    fn neu(w: &Werk, schuld: bool, ort: &mut Gd<VBoxContainer>) -> Self {
        let g = w.raster(2, 12);
        ort.add_child(&g);
        Self { schuld, liste: Liste::neu(g.upcast()) }
    }
    fn richte(&mut self, w: &Werk, welt: &Welt, noch: &mut i32) {
        let alle: Vec<_> = welt.anlaesse().into_iter().filter(|a| super::markt::um_schuld(a) == self.schuld).collect();
        self.liste.ort.set_visible(!alle.is_empty());
        // Written anew once in a while: the time that is left runs out.
        let soll: Vec<_> = alle
            .iter()
            .map(|a| {
                let rest = ((a.bis - welt.zeit) / (a.bis - a.seit).max(1.) * 20.) as i32;
                let geht: Vec<bool> = welt.anlass_wege(a).iter().map(|x| x.geht).collect();
                (a.id as u64, stempel(|h| (rest, geht).hash(h)))
            })
            .collect();
        self.liste.richte(&soll, noch, |id| w.anlass(welt, alle.iter().find(|a| a.id as u64 == id).unwrap()).upcast());
    }
}
/// The sheet of the chest: the tax and what stays, and beside it where the money came from and where it goes.
struct Hebel {
    /// The hand is on the slider: nobody takes it away from under it.
    zieht: Rc<std::cell::Cell<bool>>,
    steuer: Liste,
    ruecklage: Liste,
    /// Yesterday's money and the next pay day. Without any of it the levers have the sheet for themselves.
    rechts: Gd<VBoxContainer>,
    anlaesse: Anlaesse,
    gestern: Liste,
    einsammler: Liste,
    zahltag: Liste,
}
impl Hebel {
    fn neu(w: &Werk, ort: &mut Gd<VBoxContainer>) -> Self {
        let liste = || Liste::neu(w.stapel(0).upcast());
        let [steuer, ruecklage, gestern, einsammler, zahltag] = [0; 5].map(|_| liste());
        let anlaesse = Anlaesse::neu(w, true, ort);
        let mut links = w.stapel(16);
        links.set_v_size_flags(SizeFlags::SHRINK_BEGIN);
        links.set_h_size_flags(SizeFlags::EXPAND_FILL);
        links.add_child(&steuer.ort);
        links.add_child(&einsammler.ort);
        links.add_child(&ruecklage.ort);
        let mut z = w.zeile(28);
        z.add_child(&links);
        let mut rechts = w.stapel(12);
        rechts.set_v_size_flags(SizeFlags::SHRINK_BEGIN);
        rechts.set_custom_minimum_size(Vector2::new(super::markt::HALB, 0.));
        for l in [&gestern, &zahltag] {
            rechts.add_child(&l.ort);
        }
        z.add_child(&rechts);
        ort.add_child(&z);
        Self { zieht: Default::default(), steuer, ruecklage, rechts, anlaesse, gestern, einsammler, zahltag }
    }
    fn richte(&mut self, w: &Werk, welt: &Welt, noch: &mut i32) {
        let s = &welt.steuer;
        if !self.zieht.get() {
            let zieht = self.zieht.clone();
            self.steuer.richte(
                &[(
                    0,
                    stempel(|h| {
                        (s.satz, s.gefuehlt.to_bits(), welt.steuerbasis(), welt.einwohner()).hash(h);
                        for f in &welt.haushalte {
                            (f.id, &f.name, f.laune().to_bits(), f.dank().to_bits()).hash(h);
                        }
                    }),
                )],
                noch,
                |_| w.steuerregler(welt, &zieht).upcast(),
            );
        }
        let st = stempel(|h| (s.ruecklage, welt.taler.min(s.ruecklage), welt.taler < s.ruecklage).hash(h));
        self.ruecklage.richte(&[(0, st)], noch, |_| w.ruecklage(welt).upcast());
        let eins = |da: bool, st: u64| if da { vec![(0, st)] } else { vec![] };
        let gestern = welt.kasse_gestern();
        let soll = eins(gestern.is_some(), stempel(|h| gestern.hash(h)));
        self.gestern.richte(&soll, noch, |_| w.gestern(&gestern.unwrap()).upcast());
        let geht = |s: &regeln::steuer::Sammler| (s.mensch, s.geld / regeln::steuer::PFENNIG, s.haeuser.len(), s.markt);
        let soll = eins(!s.sammler.is_empty(), stempel(|h| s.sammler.iter().map(geht).for_each(|x| x.hash(h))));
        self.einsammler.richte(&soll, noch, |_| w.einsammler(welt).upcast());
        let soll = eins(welt.zahlt_sold(), stempel(|h| (welt.zahltag_in(), welt.sold_gesamt(), welt.unterhalt(), welt.sold_fehlt()).hash(h)));
        self.zahltag.richte(&soll, noch, |_| w.zahltag(welt).upcast());
        for (l, da) in [(&mut self.gestern, gestern.is_some()), (&mut self.einsammler, !s.sammler.is_empty()), (&mut self.zahltag, welt.zahlt_sold())] {
            l.ort.set_visible(da);
        }
        self.rechts.set_visible(gestern.is_some() || welt.zahlt_sold());
        self.anlaesse.richte(w, welt, noch);
    }
}
/// The same scroll as the occupations. The two ways in choose which households come first.
struct Familien {
    art: Gd<TextureRect>,
    krank: Option<bool>,
    arbeit: Gd<VBoxContainer>,
    ganz: Gd<VBoxContainer>,
    titel: Gd<Label>,
    liste: Liste,
}
impl Familien {
    fn neu(w: &Werk, arbeit: Gd<VBoxContainer>) -> (Gd<Control>, Box<Self>) {
        let mut innen = w.stapel(0);
        let mut ganz = w.stapel(12);
        let mut kopf = w.zeile(10);
        let titel = w.titel("", 22, false);
        kopf.add_child(&titel);
        kopf.add_child(&w.luft());
        let art = w.bild(bild("grund", "wort"), 30., "");
        kopf.add_child(&art);
        kopf.add_child(&w.wortknopf("Beliebtheit", 150., Wunsch::Familien(false)));
        kopf.add_child(&w.wortknopf("Gesundheit", 150., Wunsch::Familien(true)));
        ganz.add_child(&kopf);
        let g = w.raster(if SCHRIFT.get() > 1.1 { 2 } else { 3 }, BOGENLUFT);
        ganz.add_child(&g);
        ganz.set_visible(false);
        innen.add_child(&arbeit);
        innen.add_child(&ganz);
        (innen.upcast(), Box::new(Self { art, krank: None, arbeit, ganz, titel, liste: Liste::neu(g.upcast()) }))
    }
    fn zeige(&mut self, krank: Option<bool>) {
        self.krank = krank;
        self.arbeit.set_visible(krank.is_none());
        self.ganz.set_visible(krank.is_some());
    }
    fn richte(&mut self, w: &Werk, welt: &Welt, krank: bool, noch: &mut i32) {
        let d = welt.dorfstand();
        erlasse::zeichen(&mut self.art, welt, krank);
        self.titel.set_text(if d.familien == 0 {
            "Hier wohnt noch keine Familie."
        } else if krank {
            "Familien mit der niedrigsten Gesundheit zuerst"
        } else {
            "Unzufriedene Familien zuerst"
        });
        let mut reihe: Vec<_> = welt.haushalte.iter().collect();
        let wert = |f: &regeln::Haushalt| if krank { d.haeuser[&f.id].gesundheit } else { f.laune() };
        reihe.sort_by(|a, b| wert(a).total_cmp(&wert(b)));
        let mut namen = std::collections::HashMap::new();
        for m in welt.dorf().filter(|m| m.tot().is_none()) {
            namen.entry(m.haushalt).or_insert_with(Vec::new).push(m);
        }
        let soll: Vec<_> = reihe
            .iter()
            .map(|f| {
                let b = &d.haeuser[&f.id];
                (
                    f.id as u64,
                    stempel(|h| {
                        beliebt::familie(f, h);
                        (b.gesundheit.round() as i32, b.krank, b.wund, f.hunger() > 0., f.kalt() > 0.3, d.brunnen_fehlt, f.zahlt() < regeln::beliebt::VERSTECKT).hash(h);
                        for m in namen.get(&f.id).into_iter().flatten() {
                            (m.id, &m.name, m.gesicht, m.wer as u8).hash(h);
                        }
                    }),
                )
            })
            .collect();
        self.liste.richte(&soll, noch, |id| {
            let f = welt.haushalt(id as u32).unwrap();
            let b = &d.haeuser[&f.id];
            let mut r = w.rahmen("sprechblase", 8.);
            r.set_h_size_flags(SizeFlags::EXPAND_FILL);
            let mut s = w.familienansicht(f, namen.get(&f.id).map(Vec::as_slice).unwrap_or_default());
            let mut z = w.zeile(4);
            let mag = regeln::beliebt::punkte(f.laune());
            for (zeichen, n, wort) in [(if mag < 40. { "groll" } else { "dank" }, mag, "Beliebtheit"), ("gesund", b.gesundheit, "Gesundheit")] {
                z.add_child(&w.bild(bild("grund", zeichen), 21., wort));
                z.add_child(&w.zahl(&format!("{n:.0}"), 17, false, wort));
            }
            if f.zahlt() < regeln::beliebt::VERSTECKT {
                z.add_child(&w.bild(bild("ware", "taler"), 21., "Die Familie versteckt Geld vor dem Eintreiber."));
            }
            for (ja, zeichen, wort) in [
                (b.krank > 0, "krank", "Jemand ist krank."),
                (b.wund > 0, "krank", "Jemand ist verwundet."),
                (f.hunger() > 0., "hunger", "Die Familie hungert."),
                (f.kalt() > 0.3, "kalt", "Die Familie friert."),
            ] {
                if ja {
                    z.add_child(&w.bild(bild("grund", zeichen), 21., wort));
                }
            }
            if d.brunnen_fehlt {
                z.add_child(&w.bild(bild("bau", "brunnenhaus"), 21., "Ein Brunnenhaus schützt vor Krankheiten."));
            }
            if let Some(id) = f.haus {
                z.add_child(&w.luft());
                z.add_child(&w.knopf(bild("bau", "wohnhaus"), 31., false, "Zum Wohnhaus", Wunsch::Wahl(Wahl::Bau(id))));
            }
            s.add_child(&z);
            r.add_child(&s);
            r.upcast()
        });
    }
}
enum Inhalt {
    Truhe { taler: Gd<Label>, hebel: Box<Hebel> },
    Markt { taler: Gd<Label>, anlaesse: Anlaesse, sperren: Liste, ort: Gd<VBoxContainer>, staende: Vec<Stand>, fuhre: Liste },
    Leute { familien: Box<Familien>, zuzug: Liste, krank: Gruppe, frei: Gruppe, sinn: Liste, betriebe: Liste, kinder: Gruppe },
    Regal { taler: Gd<Label>, waren: Liste },
}
pub(super) struct Bogen {
    blatt: Blatt,
    /// The layer it lies on. While the sheet is closed, this one waits far above the picture.
    ganz: Gd<Control>,
    pub ecke: Gd<Control>,
    offen: bool,
    pub rolle: (Gd<ScrollContainer>, Gd<Control>),
    inhalt: Inhalt,
    /// Every row has been written, and none has to wait long.
    voll: bool,
}
/// How far above the picture the closed sheets lie.
pub const FERN: f32 = 20_000.;
impl Bogen {
    /// The empty sheet, put aside.
    pub fn neu(w: &Werk, blatt: Blatt, ort: &mut Gd<Control>) -> Self {
        let mut ganz = ganzflaeche(ort);
        let mut ecke = Ecke::neu(&mut ganz, LayoutPreset::CENTER_TOP, 0., 0.).knoten;
        let (kopf, taler) = w.blattkopf(blatt, false);
        let mut l = ScrollContainer::new_alloc();
        l.set_horizontal_scroll_mode(scroll_container::ScrollMode::DISABLED);
        ecke.add_child(&w.mit_kopf(&kopf, &l.clone().upcast(), 28., 0.));
        let (mut innen, inhalt): (Gd<Control>, _) = if blatt == Blatt::Leute {
            let mut s = w.stapel(14);
            let [krank, frei, kinder] = ["Krank", "Träger und Bauhelfer", "Kinder"].map(|n| Gruppe::neu(w, n));
            // Who comes next, or what keeps them away; and beside the free hands what they are for.
            let [zuzug, sinn] = [0; 2].map(|_| w.zeile(0));
            s.add_child(&zuzug);
            frei.sinn(&sinn);
            // Two beside each other: the place, how it goes, and who is there.
            let g = w.raster(2, BOGENLUFT);
            s.add_child(&krank.ganz);
            s.add_child(&frei.ganz);
            s.add_child(&g);
            s.add_child(&kinder.ganz);
            let (innen, familien) = Familien::neu(w, s);
            (innen, Inhalt::Leute { familien, zuzug: Liste::neu(zuzug.upcast()), krank, frei, sinn: Liste::neu(sinn.upcast()), betriebe: Liste::neu(g.upcast()), kinder })
        } else if blatt == Blatt::Markt {
            let mut ganz = w.stapel(18);
            let anlaesse = Anlaesse::neu(w, false, &mut ganz);
            let mut s = w.stapel(6);
            ganz.add_child(&s);
            let mut fuhre = Liste::neu(w.stapel(0).upcast());
            fuhre.ort.set_visible(false);
            s.add_child(&fuhre.ort);
            let sperren = Liste::neu(w.stapel(0).upcast());
            let mut waren = w.stapel(6);
            waren.add_child(&w.titel("Das verkaufen wir", 21, false));
            waren.add_child(&sperren.ort);
            ganz.add_child(&waren);
            (ganz.upcast(), Inhalt::Markt { taler: taler.unwrap(), anlaesse, sperren, ort: s, staende: vec![], fuhre })
        } else if blatt == Blatt::Truhe {
            let mut ganz = w.stapel(18);
            let hebel = Box::new(Hebel::neu(w, &mut ganz));
            (ganz.upcast(), Inhalt::Truhe { taler: taler.unwrap(), hebel })
        } else {
            let g = w.raster(4, BOGENLUFT);
            (g.clone().upcast(), Inhalt::Regal { taler: taler.unwrap(), waren: Liste::neu(g.upcast()) })
        };
        innen.set_custom_minimum_size(Vector2::new(BLATTBREITE - ROLLBALKEN, 0.));
        l.add_child(&innen);
        let mut b = Self { blatt, ganz, ecke, offen: true, rolle: (l, innen), inhalt, voll: false };
        b.schiebe(false);
        b
    }
    /// Into the picture or out of it. Hidden things Godot would lay out and draw only at the click, all of them at once;
    /// so it stays visible, but far away and clear as glass, which costs nothing.
    fn schiebe(&mut self, auf: bool) {
        if self.offen != auf {
            self.offen = auf;
            self.ganz.set_position(Vector2::new(0., if auf { 0. } else { -FERN }));
            self.ganz.set_modulate(Color::from_rgba(1., 1., 1., auf as u8 as f32));
        }
    }
    /// Compares the rows with the village and writes at most `noch` of them anew.
    pub fn richte(&mut self, w: &Werk, welt: &Welt, mut noch: i32) {
        use regeln::leute::Wer;
        let noch = &mut noch;
        match &mut self.inhalt {
            Inhalt::Leute { familien, zuzug, krank, frei, sinn, betriebe, kinder } => {
                if let Some(gesund) = familien.krank {
                    familien.richte(w, welt, gesund, noch);
                    self.voll = *noch >= 0;
                    return;
                }
                zuzug.richte(&[(0, warum::zuzugstempel(welt))], noch, |_| w.zuzug(&warum::Ankunft::neu(welt)).upcast());
                sinn.richte(&[(0, stempel(|h| (warum::freie(welt), welt.haushalte.len()).hash(h)))], noch, |_| w.haendefrei(welt).upcast());
                // Who needs help and who has time come first.
                let kranke: Vec<_> = welt.dorf().filter(|m| m.krank() && m.tot().is_none()).collect();
                krank.ganz.set_visible(!kranke.is_empty());
                krank.richte(w, &kranke, noch);
                frei.richte(w, &warum::freie_leute(welt).collect::<Vec<_>>(), noch);
                let haeuser = welt.bauten.iter().filter(|b| b.fertig() && b.art.plan().haende > 0);
                let soll: Vec<_> = haeuser
                    .map(|b| {
                        let st = stempel(|h| {
                            format!("{:?}{:?}", b.art, welt.lage(b.id)).hash(h);
                            welt.leute.iter().filter(|m| m.arbeit == Some(b.id)).for_each(|m| (m.id, &m.name, m.gesicht).hash(h));
                        });
                        (b.id as u64, st)
                    })
                    .collect();
                betriebe.richte(&soll, noch, |id| w.betriebszeile(welt, welt.bau(id as u32).unwrap()).upcast());
                kinder.richte(w, &welt.dorf().filter(|m| !m.krank() && m.tot().is_none() && m.wer == Wer::Kind).collect::<Vec<_>>(), noch);
            }
            Inhalt::Truhe { taler, hebel } => {
                let zahl = welt.taler.to_string();
                if taler.get_text() != zahl.as_str() {
                    taler.set_text(&zahl);
                }
                hebel.richte(w, welt, noch);
            }
            Inhalt::Markt { taler, anlaesse, sperren, ort, staende, fuhre } => {
                let zahl = welt.taler.to_string();
                if taler.get_text() != zahl.as_str() {
                    taler.set_text(&zahl);
                }
                anlaesse.richte(w, welt, noch);
                let st = stempel(|h| {
                    verkaeuflich(welt).iter().for_each(|&x| (x as u8, welt.kerbe_gilt(x), welt.bestand(x), welt.steuer.gesperrt[x as usize]).hash(h));
                });
                sperren.richte(&[(0, st)], noch, |_| w.sperren(welt).upcast());
                markt(w, welt, ort, staende, noch);
                // The dealers come first, below them what the neighbours have.
                let an = welt.fuhrleute();
                fuhre.ort.set_visible(an);
                if an {
                    let da = welt.nachbarfuhre.da.as_ref().map(|f| (f.ware as u8, f.menge, f.kommt, f.mensch));
                    let preise = regeln::nachbarfuhre::LADUNG.map(|x| welt.fuhrpreis(x.0).map(|p| (p, p <= welt.taler, welt.gezaehlt(x.0)[0])));
                    fuhre.richte(&[(0, stempel(|h| (da, preise, welt.tag()).hash(h)))], noch, |_| w.fuhrzeile(welt).upcast());
                    ort.move_child(&fuhre.ort, -1);
                }
            }
            Inhalt::Regal { taler, waren } => {
                let zahl = welt.taler.to_string();
                if taler.get_text() != zahl.as_str() {
                    taler.set_text(&zahl);
                }
                let soll: Vec<_> = Ware::ALLE
                    .iter()
                    .filter(|&&x| gefragt(welt, x))
                    .map(|&x| {
                        let kommt = welt.bringt_wann(x).map(|(tag, gast)| (tag, gast.name(), welt.am_stand(x).map(|h| h.wagen[x])));
                        (
                            x as u64,
                            stempel(|h| {
                                (
                                    welt.gezaehlt(x),
                                    welt.ziel(x),
                                    (welt.richtung(Fach::Ware(x)), welt.reicht_tage(Fach::Ware(x))),
                                    kommt,
                                    welt.bestellt[x as usize],
                                    (welt.kerbe_gilt(x), welt.steuer.gesperrt[x as usize]),
                                    welt.tag(),
                                )
                                    .hash(h)
                            }),
                        )
                    })
                    .collect();
                waren.richte(&soll, noch, |x| w.warenplatz(welt, Ware::ALLE[x as usize]).upcast());
            }
        }
        // A few rows can wait for their turn. When a new day has changed them all, a row in every picture catches up.
        self.voll = *noch >= 0 || self.voll && *noch > -4;
    }
}
/// Glass is for the church alone: before it nobody has to know that there is any.
fn gefragt(welt: &Welt, w: Ware) -> bool {
    w != Ware::Glas || welt.kirche().is_some() || welt.bestand(w) > 0
}
impl Tafel {
    pub(crate) fn familien(&mut self, gesund: Option<bool>) {
        for b in &mut self.boegen {
            if let Inhalt::Leute { familien, .. } = &mut b.inhalt {
                if familien.krank != gesund {
                    b.voll = false;
                }
                familien.zeige(gesund);
                b.rolle.0.set_v_scroll(0);
            }
        }
    }
    pub(super) fn boegen_neu(&mut self) {
        self.boegen.drain(..).for_each(|mut b| b.ganz.queue_free());
        // It may still point into a sheet that has just gone.
        self.blattrolle = None;
        self.boegen = [Blatt::Leute, Blatt::Regal, Blatt::Markt, Blatt::Truhe].map(|b| Bogen::neu(&self.werk, b, &mut self.bogenort)).into();
    }
    /// After the start the sheets fill up a row in every picture.
    pub(super) fn boegen_fuellen(&mut self, welt: &Welt) {
        if let Some(b) = self.boegen.iter_mut().find(|b| !b.voll) {
            b.richte(&self.werk, welt, 1);
        }
    }
    /// Shows the sheet that is asked for. While none lies open they are kept up to date, a row now and then.
    pub(super) fn boegen(&mut self, welt: &Welt, blatt: Option<Blatt>, ruhig: bool) {
        for b in &mut self.boegen {
            let auf = blatt == Some(b.blatt);
            if auf {
                // Asked for right after loading it is still empty: the top rows come at once, the others within the next pictures.
                b.richte(&self.werk, welt, if b.voll { i32::MAX } else { 9 });
                if !b.voll {
                    self.takt = 0.;
                }
                if !b.offen {
                    b.rolle.0.set_v_scroll(0);
                }
                self.blattrolle = Some(b.rolle.clone());
                self.lesestand[1] = (0, 0, 0);
            }
            b.schiebe(auf);
        }
        if ruhig && !crate::profil::genug() {
            let n = self.boegen.len();
            self.reihum = (self.reihum + 1) % n;
            self.boegen[self.reihum].richte(&self.werk, welt, 1);
        }
    }
}
