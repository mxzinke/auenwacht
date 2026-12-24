//! Sheets that stay: people and stores lie ready behind the picture, and only the rows that have changed are written anew.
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
    fn richte(&mut self, soll: &[(u64, u64)], noch: &mut u32, mut baue: impl FnMut(u64) -> Gd<Control>) {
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
            if *noch == 0 || alt.is_some_and(|i| self.zeilen[i].stempel == stempel) {
                continue;
            }
            *noch -= 1;
            let knoten = baue(wer);
            ort.add_child(&knoten);
            // Hidden things are measured only when they show. Better now, row by row, than all of them at the click.
            knoten.get_combined_minimum_size();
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
        let g = w.raster(9, 6);
        ganz.add_child(&g);
        Self { ganz, titel, wort, zahl: None, liste: Liste::neu(g.upcast()) }
    }
    fn richte(&mut self, w: &Werk, wer: &[&regeln::leute::Mensch], noch: &mut u32) {
        if self.zahl != Some(wer.len()) {
            self.zahl = Some(wer.len());
            self.titel.set_text(&format!("{} ({})", self.wort, wer.len()));
        }
        let soll: Vec<_> = wer.iter().map(|m| (m.id as u64, stempel(|h| (&m.name, m.gesicht, m.wer as u8).hash(h)))).collect();
        self.liste.richte(&soll, noch, |id| w.kopfplatz(wer.iter().find(|m| m.id as u64 == id).unwrap()).upcast());
    }
}
enum Inhalt {
    Leute { krank: Gruppe, frei: Gruppe, betriebe: Liste, kinder: Gruppe },
    Regal { taler: Gd<Label>, waren: Liste },
}
pub(super) struct Bogen {
    blatt: Blatt,
    pub ganz: Gd<PanelContainer>,
    pub rolle: (Gd<ScrollContainer>, Gd<Control>),
    inhalt: Inhalt,
    /// Every row has been written at least once.
    voll: bool,
}
impl Bogen {
    /// The empty sheet, hidden.
    pub fn neu(w: &Werk, blatt: Blatt, ort: &mut Gd<Control>) -> Self {
        let mut r = w.rahmen("tafel", 28.);
        r.set_visible(false);
        ort.add_child(&r);
        let mut sp = w.stapel(14);
        r.add_child(&sp);
        let (kopf, taler) = w.blattkopf(blatt);
        sp.add_child(&kopf);
        let mut l = ScrollContainer::new_alloc();
        l.set_horizontal_scroll_mode(scroll_container::ScrollMode::DISABLED);
        sp.add_child(&l);
        let (innen, inhalt): (Gd<Control>, _) = if blatt == Blatt::Leute {
            let mut s = w.stapel(14);
            s.set_custom_minimum_size(Vector2::new(900., 0.));
            let [krank, frei, kinder] = ["Krank", "Bauen und tragen", "Kinder"].map(|n| Gruppe::neu(w, n));
            // Two beside each other: the place, how it goes, and who is there.
            let g = w.raster(2, 12);
            s.add_child(&krank.ganz);
            s.add_child(&frei.ganz);
            s.add_child(&g);
            s.add_child(&kinder.ganz);
            (s.upcast(), Inhalt::Leute { krank, frei, betriebe: Liste::neu(g.upcast()), kinder })
        } else {
            let g = w.raster(4, 12);
            (g.clone().upcast(), Inhalt::Regal { taler: taler.unwrap(), waren: Liste::neu(g.upcast()) })
        };
        l.add_child(&innen);
        Self { blatt, ganz: r, rolle: (l, innen), inhalt, voll: false }
    }
    /// Compares the rows with the village and writes at most `noch` of them anew.
    pub fn richte(&mut self, w: &Werk, welt: &Welt, mut noch: u32) {
        use regeln::leute::Wer;
        let noch = &mut noch;
        match &mut self.inhalt {
            Inhalt::Leute { krank, frei, betriebe, kinder } => {
                // Who needs help and who has time come first.
                let kranke: Vec<_> = welt.dorf().filter(|m| m.krank).collect();
                krank.ganz.set_visible(!kranke.is_empty());
                krank.richte(w, &kranke, noch);
                frei.richte(w, &welt.dorf().filter(|m| m.arbeit.is_none() && !m.krank && m.wer != Wer::Kind).collect::<Vec<_>>(), noch);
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
                kinder.richte(w, &welt.dorf().filter(|m| !m.krank && m.wer == Wer::Kind).collect::<Vec<_>>(), noch);
            }
            Inhalt::Regal { taler, waren } => {
                let zahl = welt.taler.to_string();
                if taler.get_text() != zahl.as_str() {
                    taler.set_text(&zahl);
                }
                let soll: Vec<_> = Ware::ALLE
                    .iter()
                    .map(|&x| {
                        let kommt = welt.bringt_wann(x).map(|(tag, gast)| (tag, gast.name()));
                        (x as u64, stempel(|h| (welt.bestand(x), welt.ziel(x), kommt, welt.bestellt[x as usize], welt.kerben[x as usize], welt.tag()).hash(h)))
                    })
                    .collect();
                waren.richte(&soll, noch, |x| w.warenplatz(welt, Ware::ALLE[x as usize]).upcast());
            }
        }
        self.voll |= *noch > 0;
    }
}
impl Tafel {
    pub(super) fn boegen_neu(&mut self) {
        self.boegen.drain(..).for_each(|b| b.ganz.clone().queue_free());
        self.boegen = [Blatt::Leute, Blatt::Regal].map(|b| Bogen::neu(&self.werk, b, &mut self.bogenort)).into();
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
                b.richte(&self.werk, welt, u32::MAX);
                if !b.ganz.is_visible() {
                    b.rolle.0.set_v_scroll(0);
                    b.ganz.set_visible(true);
                }
                self.blattrolle = Some(b.rolle.clone());
                self.lesestand[1] = (0, 0, 0);
            } else if b.ganz.is_visible() {
                b.ganz.set_visible(false);
            }
        }
        if ruhig {
            let n = self.boegen.len();
            self.reihum = (self.reihum + 1) % n;
            self.boegen[self.reihum].richte(&self.werk, welt, 1);
        }
    }
}
