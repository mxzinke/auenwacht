//! Sheets that stay: people, stores and market lie ready beside the picture, laid out and drawn, and only the rows that
//! have changed are written anew. A click pushes the sheet in, nothing more.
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
    fn richte(&mut self, w: &Werk, wer: &[&regeln::leute::Mensch], noch: &mut i32) {
        if self.zahl != Some(wer.len()) {
            self.zahl = Some(wer.len());
            self.titel.set_text(&format!("{} ({})", self.wort, wer.len()));
        }
        let soll: Vec<_> = wer.iter().map(|m| (m.id as u64, stempel(|h| (&m.name, m.gesicht, m.wer as u8).hash(h)))).collect();
        self.liste.richte(&soll, noch, |id| w.kopfplatz(wer.iter().find(|m| m.id as u64 == id).unwrap()).upcast());
    }
}
/// One dealer on the market: who he is, what he brings, what he lends, what he takes.
struct Stand {
    wer: u64,
    ganz: Gd<VBoxContainer>,
    kopf: Liste,
    kauf: Reihe,
    leihe: Liste,
    verkauf: Reihe,
}
/// The word, and beside it the tiles: what does not fit goes into a second row under the first.
struct Reihe {
    ganz: Gd<HBoxContainer>,
    wort: Option<(&'static str, Gd<Label>)>,
    liste: Liste,
}
impl Reihe {
    fn neu(w: &Werk) -> Self {
        let mut ganz = w.zeile(8);
        let mut f = HFlowContainer::new_alloc();
        f.add_theme_constant_override("h_separation", 8);
        f.add_theme_constant_override("v_separation", 8);
        f.set_h_size_flags(SizeFlags::EXPAND_FILL);
        f.set_mouse_filter(MouseFilter::IGNORE);
        ganz.add_child(&f);
        Self { ganz, wort: None, liste: Liste::neu(f.upcast()) }
    }
    fn heisst(&mut self, w: &Werk, wort: &'static str) {
        if self.wort.as_ref().is_some_and(|x| x.0 == wort) {
            return;
        }
        let l = w.schild(wort);
        self.ganz.add_child(&l);
        self.ganz.move_child(&l, 0);
        if let Some((_, mut alt)) = self.wort.replace((wort, l)) {
            self.ganz.remove_child(&alt);
            alt.queue_free();
        }
    }
}
impl Stand {
    fn neu(w: &Werk, wer: u64, luft: i32) -> Self {
        let mut ganz = w.stapel(luft);
        let [kopf, leihe] = [0; 2].map(|_| Liste::neu(w.stapel(0).upcast()));
        let [kauf, verkauf] = [0; 2].map(|_| Reihe::neu(w));
        ganz.add_child(&kopf.ort);
        ganz.add_child(&kauf.ganz);
        ganz.add_child(&leihe.ort);
        ganz.add_child(&verkauf.ganz);
        Self { wer, ganz, kopf, kauf, leihe, verkauf }
    }
    /// Still on his way: his goods can be ordered.
    fn erwartet(&mut self, w: &Werk, welt: &Welt, g: regeln::markt::Gast, tage: u32, noch: &mut i32) {
        self.kopf.richte(&[(0, stempel(|h| (welt.tag(), tage, welt.bestellsumme(g), welt.bestellsumme(g) > welt.taler).hash(h)))], noch, |_| w.gastkopf(welt, g, tage).upcast());
        let soll: Vec<_> = g.bringt().iter().filter(|x| gefragt(welt, x.0)).map(|&(x, _)| (x as u64, stempel(|h| (welt.bestellt[x as usize], welt.gezaehlt(x)[0], welt.bestellpreis(x)).hash(h)))).collect();
        self.kauf.heisst(w, "Bestellen");
        self.kauf.liste.richte(&soll, noch, |x| w.bestellkachel(welt, Ware::ALLE[x as usize]).upcast());
        self.leihe.ort.set_visible(false);
        // What he likes to buy, and how much of it stays here: settled the evening before.
        let soll: Vec<_> = g.will().iter().map(|&x| (x as u64, stempel(|h| (Self::kerbe(welt, x), welt.bestellpreis(x)).hash(h)))).collect();
        self.verkauf.heisst(w, "Verkaufen");
        self.verkauf.liste.richte(&soll, noch, |x| w.verkaufkachel(welt, None, Ware::ALLE[x as usize]).upcast());
    }
    fn kerbe(welt: &Welt, x: Ware) -> impl Hash + use<> {
        (welt.kerben[x as usize], welt.billig[x as usize], welt.bleibt_hier(x), welt.ziel(x), welt.gezaehlt(x)[0])
    }
    fn da(&mut self, w: &Werk, welt: &Welt, x: &regeln::markt::Haendler, noch: &mut i32) {
        let wer = welt.leute.iter().find(|m| m.rolle == Rolle::Haendler(x.id)).map(|m| m.id);
        self.kopf.richte(&[(0, stempel(|h| (x.taler, x.da, welt.tag(), wer).hash(h)))], noch, |_| w.haendlerkopf(welt, x).upcast());
        let gruende = |g: Ware, kauf| format!("{:?}", welt.preisgruende(x, g, kauf));
        let soll: Vec<_> = x
            .gast
            .bringt()
            .iter()
            .filter(|g| gefragt(welt, g.0) || x.wagen[g.0] > 0)
            .map(|&(g, _)| {
                let kosten = [1, 5].map(|n| (welt.gesamtpreis(x, g, n), welt.taler < welt.gesamtpreis(x, g, n)));
                (g as u64, stempel(|h| (x.wagen[g], x.da, welt.kaufpreis(x, g), kosten, gruende(g, true)).hash(h)))
            })
            .collect();
        self.kauf.heisst(w, "Kaufen");
        self.kauf.liste.richte(&soll, noch, |g| w.kaufkachel(welt, x, Ware::ALLE[g as usize]).upcast());
        let leiht = welt.leiht(x);
        let schuldet = x.gast == regeln::markt::Gast::Kornhaendler && welt.schuld > 0;
        self.leihe.ort.set_visible(leiht || schuldet);
        if leiht || schuldet {
            self.leihe.richte(&[(0, stempel(|h| (leiht, welt.schuld, welt.leihe(x)).hash(h)))], noch, |_| w.leihzeile(welt, x).upcast());
        }
        let soll: Vec<_> = x.gast.will().iter().map(|&g| (g as u64, stempel(|h| (Self::kerbe(welt, g), welt.erloes(x, g), gruende(g, false)).hash(h)))).collect();
        self.verkauf.heisst(w, "Verkaufen");
        self.verkauf.liste.richte(&soll, noch, |g| w.verkaufkachel(welt, Some(x), Ware::ALLE[g as usize]).upcast());
    }
}
/// Who stands on the market sheet: the dealers who are here, or else those who come next.
fn markt(w: &Werk, welt: &Welt, ort: &mut Gd<VBoxContainer>, staende: &mut Vec<Stand>, noch: &mut i32) {
    use regeln::markt::Gast;
    let mut gaeste: Vec<(Gast, u32)> = vec![];
    if welt.haendler.is_empty() {
        // Nobody here: who comes next, and what he shall bring.
        let heute = welt.tag() + (welt.stunde() >= 7.) as u32;
        for tag in (heute..heute + 9).filter(|t| t % 4 == 3) {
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
                let s = Stand::neu(w, wer, if wer >= GAST { 8 } else { 14 });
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
            Some(h) => s.da(w, welt, h, noch),
            None => s.erwartet(w, welt, gaeste[i].0, gaeste[i].1, noch),
        }
    }
}
enum Inhalt {
    Markt { taler: Gd<Label>, ort: Gd<VBoxContainer>, staende: Vec<Stand> },
    Leute { krank: Gruppe, frei: Gruppe, betriebe: Liste, kinder: Gruppe },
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
            let [krank, frei, kinder] = ["Krank", "Bauen und tragen", "Kinder"].map(|n| Gruppe::neu(w, n));
            // Two beside each other: the place, how it goes, and who is there.
            let g = w.raster(2, BOGENLUFT);
            s.add_child(&krank.ganz);
            s.add_child(&frei.ganz);
            s.add_child(&g);
            s.add_child(&kinder.ganz);
            (s.upcast(), Inhalt::Leute { krank, frei, betriebe: Liste::neu(g.upcast()), kinder })
        } else if blatt == Blatt::Markt {
            let s = w.stapel(14);
            (s.clone().upcast(), Inhalt::Markt { taler: taler.unwrap(), ort: s, staende: vec![] })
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
            Inhalt::Leute { krank, frei, betriebe, kinder } => {
                // Who needs help and who has time come first.
                let kranke: Vec<_> = welt.dorf().filter(|m| m.krank && m.tot.is_none()).collect();
                krank.ganz.set_visible(!kranke.is_empty());
                krank.richte(w, &kranke, noch);
                frei.richte(w, &welt.dorf().filter(|m| m.arbeit.is_none() && !m.krank && m.tot.is_none() && m.wer != Wer::Kind).collect::<Vec<_>>(), noch);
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
            Inhalt::Markt { taler, ort, staende } => {
                let zahl = welt.taler.to_string();
                if taler.get_text() != zahl.as_str() {
                    taler.set_text(&zahl);
                }
                markt(w, welt, ort, staende, noch);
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
                        (x as u64, stempel(|h| (welt.gezaehlt(x), welt.ziel(x), kommt, welt.bestellt[x as usize], welt.kerben[x as usize], welt.tag()).hash(h)))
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
                b.richte(&self.werk, welt, i32::MAX);
                if !b.offen {
                    b.rolle.0.set_v_scroll(0);
                }
                self.blattrolle = Some(b.rolle.clone());
                self.lesestand[1] = (0, 0, 0);
            }
            b.schiebe(auf);
        }
        if ruhig {
            let n = self.boegen.len();
            self.reihum = (self.reihum + 1) % n;
            self.boegen[self.reihum].richte(&self.werk, welt, 1);
        }
    }
}
