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
    /// The neighbours' wagon: what it could bring and for how much, or where it is.
    fn fuhrzeile(&self, welt: &Welt) -> Gd<VBoxContainer> {
        let mut v = self.stapel(8);
        let mut z = self.zeile(10);
        z.add_child(&self.bild(bild("knopf", "karre"), 44., "Beim Nachbarn kannst du einen ganzen Wagen bestellen. Du zahlst sofort."));
        z.add_child(&self.titel("Fuhre vom Nachbarn", 24, false));
        v.add_child(&z);
        if let Some(f) = &welt.nachbarfuhre.da {
            let da = f.mensch.is_some();
            z.add_child(&self.bild(bild("lage", "wartet"), 26., if da { "Im Tal" } else { "Noch unterwegs" }));
            z.add_child(&self.text(&if da { "im Tal".into() } else { texte::in_tagen(f.kommt.saturating_sub(welt.tag())) }, 19, false));
            z.add_child(&self.luft());
            z.add_child(&self.posten_still(f.ware, f.menge, 38., false));
            if let Some(m) = f.mensch {
                z.add_child(&self.knopf(bild("knopf", "suche"), 40., false, "Wo ist er?", Wunsch::Wahl(Wahl::Mensch(m))));
            }
            return v;
        }
        z.add_child(&self.bild(bild("lage", "wartet"), 26., "So lange braucht er"));
        z.add_child(&self.text(&texte::in_tagen(regeln::nachbarfuhre::TAGE), 19, false));
        let (oben, mut kacheln) = self.kachelreihe("Bestellen und gleich bezahlen");
        for (w, n) in regeln::nachbarfuhre::LADUNG {
            let Some(preis) = welt.fuhrpreis(w) else { continue };
            let mut o = self.angebot(w, welt.gezaehlt(w)[0] as u16, preis, &[], true);
            self.im_lager(&mut o);
            let mut k = self.zeile(4);
            k.add_child(&self.zahl(&format!("+{n}"), 21, false, "So viel passt auf den Wagen"));
            let mut ja = self.knopf(
                bild("knopf", "ja"),
                34.,
                false,
                &format!("Du bestellst {} für {preis} Taler. Jede weitere Fuhre in dieser Jahreszeit wird teurer.", texte::stueck(n as u32, w)),
                Wunsch::Tu(Befehl::Fuhre(w)),
            );
            ja.set_disabled(preis > welt.taler);
            k.add_child(&ja);
            kacheln.add_child(&self.handelskachel(5, &o, Some(&mut k), preis <= welt.taler));
        }
        v.add_child(&oben);
        v
    }
}
/// One dealer on the market: who he is, what he brings, what he lends, what he takes.
struct Stand {
    wer: u64,
    ganz: Gd<VBoxContainer>,
    kopf: Liste,
    kauf: Liste,
    leihe: Liste,
    verkauf: Liste,
}
impl Stand {
    fn neu(w: &Werk, wer: u64, da: bool) -> Self {
        let mut ganz = w.stapel(if da { 10 } else { 8 });
        let [kopf, leihe] = [0; 2].map(|_| Liste::neu(w.stapel(0).upcast()));
        let [(oben, kauf), (unten, verkauf)] = ["Er bringt", "Er kauft"].map(|n| w.kachelreihe(n));
        let [kauf, verkauf] = [kauf, verkauf].map(|k| Liste::neu(k.upcast()));
        ganz.add_child(&kopf.ort);
        ganz.add_child(&oben);
        ganz.add_child(&leihe.ort);
        ganz.add_child(&unten);
        Self { wer, ganz, kopf, kauf, leihe, verkauf }
    }
    /// Here, or still on his way: then what he has for us is what we have asked him for.
    fn richte(&mut self, w: &Werk, welt: &Welt, g: regeln::markt::Gast, da: Option<&regeln::markt::Haendler>, tage: u32, noch: &mut i32) {
        let wer = da.and_then(|x| welt.leute.iter().find(|m| m.rolle == Rolle::Haendler(x.id))).map(|m| m.id);
        let st = stempel(|h| (da.map(|x| (x.taler, x.da)), welt.tag(), tage, wer).hash(h));
        self.kopf.richte(&[(0, st)], noch, |_| if let Some(x) = da { w.haendlerkopf(welt, x) } else { w.gastkopf(welt, g, tage) }.upcast());
        let gruende = |x: Ware, kauf| da.map(|h| format!("{:?}", welt.preisgruende(h, x, kauf)));
        let mut soll = vec![];
        soll.extend(g.bringt().iter().map(|b| b.0).filter(|&x| gefragt(welt, x) && da.map_or(welt.bestellt[x as usize], |h| h.wagen[x]) > 0).map(|x| {
            let n = (da.map(|h| (h.wagen[x], welt.kaufpreis(h, x))), welt.bestellt[x as usize], welt.gezaehlt(x));
            (x as u64, stempel(|h| (n, gruende(x, true)).hash(h)))
        }));
        self.kauf.richte(&soll, noch, |x| w.kaufkachel(welt, da, Ware::ALLE[x as usize]).upcast());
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
        self.verkauf.richte(&soll, noch, |x| w.verkaufkachel(welt, da, Ware::ALLE[x as usize]).upcast());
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
                if gaeste.len() < 3 && gaeste.iter().all(|x| x.0 != g) {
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
                let s = Stand::neu(w, wer, wer < GAST);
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
/// The upper half of the market sheet: the levers, the money, and what there is to decide.
struct Hebel {
    /// The hand is on the slider: nobody takes it away from under it.
    zieht: Rc<std::cell::Cell<bool>>,
    steuer: Liste,
    ruecklage: Liste,
    sperren: Liste,
    geld: Liste,
    anlaesse: Liste,
}
impl Hebel {
    fn neu(w: &Werk, ort: &mut Gd<VBoxContainer>) -> Self {
        let liste = || Liste::neu(w.stapel(0).upcast());
        let [steuer, ruecklage, sperren, geld] = [0; 4].map(|_| liste());
        let anlaesse = Liste::neu(w.stapel(8).upcast());
        let mut links = w.stapel(16);
        links.set_v_size_flags(SizeFlags::SHRINK_BEGIN);
        links.add_child(&steuer.ort);
        links.add_child(&ruecklage.ort);
        let mut waren = w.stapel(4);
        waren.add_child(&w.text("Verkauft wird, was übrig ist", 18, false));
        waren.add_child(&sperren.ort);
        links.add_child(&waren);
        let mut z = w.zeile(28);
        z.add_child(&links);
        z.add_child(&geld.ort);
        ort.add_child(&anlaesse.ort);
        ort.add_child(&z);
        Self { zieht: Default::default(), steuer, ruecklage, sperren, geld, anlaesse }
    }
    fn richte(&mut self, w: &Werk, welt: &Welt, noch: &mut i32) {
        let s = &welt.steuer;
        if !self.zieht.get() {
            let zieht = self.zieht.clone();
            self.steuer.richte(&[(0, stempel(|h| (s.satz, welt.tag()).hash(h)))], noch, |_| w.steuerregler(welt, &zieht).upcast());
        }
        let st = stempel(|h| (s.ruecklage, welt.taler.min(s.ruecklage), welt.taler < s.ruecklage).hash(h));
        self.ruecklage.richte(&[(0, st)], noch, |_| w.ruecklage(welt).upcast());
        let st = stempel(|h| verkaeuflich(welt).iter().for_each(|&x| (x as u8, welt.kerbe_gilt(x), welt.bestand(x), s.gesperrt[x as usize]).hash(h)));
        self.sperren.richte(&[(0, st)], noch, |_| w.sperren(welt).upcast());
        let st = stempel(|h| (welt.woche(), welt.zahltag_in(), welt.sold_gesamt(), welt.unterhalt(), welt.kassentage(), welt.sold_fehlt()).hash(h));
        self.geld.richte(&[(0, st)], noch, |_| w.beutel(welt).upcast());
        // Written anew once in a while: the time that is left runs out.
        let alle = welt.anlaesse();
        self.anlaesse.ort.set_visible(!alle.is_empty());
        let soll: Vec<_> = alle
            .iter()
            .map(|a| {
                let rest = ((a.bis - welt.zeit) / (a.bis - a.seit).max(1.) * 20.) as i32;
                let geht: Vec<bool> = welt.anlass_wege(a).iter().map(|x| x.geht).collect();
                (a.id as u64, stempel(|h| (rest, geht).hash(h)))
            })
            .collect();
        self.anlaesse.richte(&soll, noch, |id| w.anlass(welt, alle.iter().find(|a| a.id as u64 == id).unwrap()).upcast());
    }
}
enum Inhalt {
    Markt { taler: Gd<Label>, hebel: Box<Hebel>, ort: Gd<VBoxContainer>, staende: Vec<Stand>, fuhre: Liste },
    Leute { zuzug: Liste, krank: Gruppe, frei: Gruppe, sinn: Liste, betriebe: Liste, kinder: Gruppe },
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
            (s.upcast(), Inhalt::Leute { zuzug: Liste::neu(zuzug.upcast()), krank, frei, sinn: Liste::neu(sinn.upcast()), betriebe: Liste::neu(g.upcast()), kinder })
        } else if blatt == Blatt::Markt {
            let mut ganz = w.stapel(18);
            let hebel = Box::new(Hebel::neu(w, &mut ganz));
            let mut s = w.stapel(14);
            ganz.add_child(&s);
            let mut fuhre = Liste::neu(w.stapel(0).upcast());
            fuhre.ort.set_visible(false);
            s.add_child(&fuhre.ort);
            (ganz.upcast(), Inhalt::Markt { taler: taler.unwrap(), hebel, ort: s, staende: vec![], fuhre })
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
            Inhalt::Leute { zuzug, krank, frei, sinn, betriebe, kinder } => {
                zuzug.richte(&[(0, warum::zuzugstempel(welt))], noch, |_| w.zuzug(&warum::Ankunft::neu(welt)).upcast());
                sinn.richte(&[(0, stempel(|h| (warum::freie(welt), welt.haushalte.len()).hash(h)))], noch, |_| w.haendefrei(welt).upcast());
                // Who needs help and who has time come first.
                let kranke: Vec<_> = welt.dorf().filter(|m| m.krank && m.tot.is_none()).collect();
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
                kinder.richte(w, &welt.dorf().filter(|m| !m.krank && m.tot.is_none() && m.wer == Wer::Kind).collect::<Vec<_>>(), noch);
            }
            Inhalt::Markt { taler, hebel, ort, staende, fuhre } => {
                let zahl = welt.taler.to_string();
                if taler.get_text() != zahl.as_str() {
                    taler.set_text(&zahl);
                }
                hebel.richte(w, welt, noch);
                markt(w, welt, ort, staende, noch);
                // The dealers come first, below them what the neighbours have.
                let an = welt.rang >= regeln::wunsch::Rang::Dorf;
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
    pub(super) fn boegen_neu(&mut self) {
        self.boegen.drain(..).for_each(|mut b| b.ganz.queue_free());
        // It may still point into a sheet that has just gone.
        self.blattrolle = None;
        self.boegen = [Blatt::Leute, Blatt::Regal, Blatt::Markt].map(|b| Bogen::neu(&self.werk, b, &mut self.bogenort)).into();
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
