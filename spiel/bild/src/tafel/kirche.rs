//! The church and its master builder.
use super::*;

impl Werk {
    /// The travelling master: what he costs and does, or that he is here. With `bau` only if it is about this site,
    /// without `kopf` where his face is already to be seen.
    pub(super) fn meisterzeile(&self, welt: &Welt, bau: Option<u32>, kopf: bool) -> Option<Gd<PanelContainer>> {
        use regeln::meister::{HANDGELD, MEISTER, Phase, TAGELOHN};
        let da = welt.baumeister.da.as_ref();
        let angebot = welt.meister_angebot().filter(|(_, id)| bau.is_none_or(|b| b == *id));
        // Nothing to say: then no row either, for nobody would ever free it.
        if da.map_or(angebot.is_none(), |g| welt.wer(g.mensch).is_none() || bau.is_some_and(|b| b != g.bau)) {
            return None;
        }
        let mut z = self.zeile(9);
        let taler = |s: &Self| s.bild(bild("ware", "taler"), 28., "Kostet Taler");
        let wirkt = |s: &Self, z: &mut Gd<HBoxContainer>, wer: u8| {
            z.add_child(&s.bild(bild("knopf", "tempo15"), 34., "Mit dem Baumeister geht die Arbeit an dieser Baustelle doppelt so schnell."));
            z.add_child(&s.bild(
                bild("bau", &format!("zierde{wer}")),
                38.,
                &format!("Der Meister hinterlässt diesen Dachschmuck: {}. Er lockt Reisende an und hebt die Stimmung.", texte::schmuckname(wer)),
            ));
        };
        if let Some(g) = da {
            let m = welt.wer(g.mensch)?;
            if kopf {
                z.add_child(&self.kopfknopf(m, 52., false, &m.name));
            }
            if g.phase == Phase::Baut {
                z.add_child(&taler(self));
                let mut l = self.zahl(&format!("−{TAGELOHN}"), 19, false, "Der Meister bekommt jeden Morgen Lohn. Bleibt der Lohn aus, geht er.");
                if welt.taler < TAGELOHN {
                    l.add_theme_color_override("font_color", SCHLECHT);
                }
                z.add_child(&l);
            }
            if let Some(b) = welt.bau(g.bau).filter(|_| bau.is_none()) {
                z.add_child(&self.knopf(baubild(b.art), 46., false, b.art.name(), Wunsch::Wahl(Wahl::Bau(b.id))));
            }
            wirkt(self, &mut z, g.wer);
            return Some(self.streifen(&z, false));
        }
        let (wer, id) = angebot?;
        let (name, reich) = (MEISTER[wer as usize].0, welt.taler >= HANDGELD);
        let tu = if reich { Wunsch::Tu(Befehl::Baumeister) } else { Wunsch::Sag(format!("{name} verlangt {HANDGELD} Taler Handgeld. Du hast {}.", welt.taler)) };
        let mut kopf = self.medaillon(bild("gesicht", &texte::meisterbild(wer)), 58., false, &format!("Für {name} ist ein Bett frei. Du kannst den Baumeister anwerben."), tu);
        if !reich {
            self.matt(&mut kopf);
        }
        z.add_child(&kopf);
        z.add_child(&taler(self));
        let mut l = self.zahl(&if reich { HANDGELD.to_string() } else { format!("{}/{HANDGELD}", welt.taler.max(0)) }, 21, false, "Handgeld, sofort");
        if !reich {
            l.add_theme_color_override("font_color", SCHLECHT);
        }
        z.add_child(&l);
        z.add_child(&self.zahl(&format!("+{TAGELOHN}"), 17, false, "Jeden Morgen dazu, solange der Bau dauert"));
        z.add_child(&self.text("→", 24, false));
        if let Some(b) = welt.bau(id).filter(|_| bau.is_none()) {
            z.add_child(&self.knopf(baubild(b.art), 40., false, b.art.name(), Wunsch::Wahl(Wahl::Bau(b.id))));
        }
        wirkt(self, &mut z, wer);
        Some(self.streifen(&z, false))
    }
    /// The six parts of the church in their order: what stands, what is being built, what is still to come.
    pub(super) fn kirchenteile(&self, b: &regeln::bauen::Bau, px: f32) -> Gd<HBoxContainer> {
        let mut z = self.zeile(4);
        let Some(k) = &b.kirche else { return z };
        for (i, a) in k.folge().into_iter().enumerate() {
            let (da, dran) = (i < b.stufe as usize, i == b.stufe as usize);
            let mut v = self.stapel(3);
            let mut p = self.bild(bild("bau", kirchenbild(a)), px, texte::kirchenteil(a).0);
            if !da {
                p.set_modulate(if dran { Color::from_rgba(1., 1., 1., 0.75) } else { Color::from_rgba(0.4, 0.38, 0.36, 0.4) });
            }
            v.add_child(&p);
            v.add_child(&self.balken(
                if da {
                    1.
                } else if dran {
                    b.fortschritt()
                } else {
                    0.
                },
                px,
                7.,
                if da { GUT } else { WEISS },
            ));
            z.add_child(&v);
        }
        z
    }
    /// The church: how far it is, what the master wants to know, who is at work, and what it already does for us.
    pub(super) fn kirchentafel(&self, welt: &Welt, b: &regeln::bauen::Bau, s: Stand2) -> Gd<VBoxContainer> {
        use regeln::kirche::Abschnitt as A;
        let k = b.kirche.as_ref().unwrap();
        let mut t = self.stapel(11);
        let mut r = self.stapel(7);
        let baut = b.kirche_baut();
        if let Some(a) = b.abschnitt() {
            let mut z = self.zeile(8);
            // Before the third part he has not decided himself which it will be.
            z.add_child(&self.titel(if baut || b.stufe != 3 { texte::kirchenteil(a).0 } else { "Turm oder Dach?" }, 21, false));
            z.add_child(&self.luft());
            if baut {
                z.add_child(&self.zahl(&format!("{} %", bauprozent(b.fortschritt())), 17, false, "So viel steht schon"));
            }
            r.add_child(&z);
        } else {
            r.add_child(&self.zahl(
                &format!("{} Tage, {} Taler", k.fertig.saturating_sub(k.beginn).max(1), k.gekostet),
                18,
                false,
                "So lange hat es gedauert, so viel hat es gekostet",
            ));
        }
        r.add_child(&self.kirchenteile(b, 33.));
        t.add_child(&self.kopf(baubild(b.art), &r));
        let angebot = welt.kirchenangebot();
        if !angebot.is_empty() {
            let mut rahmen = self.rahmen("sprechblase", 10.);
            let mut v = self.stapel(8);
            let mut z = self.zeile(9);
            if let Some(m) = k.wer.and_then(|w| welt.wer(w)) {
                z.add_child(&self.kopfknopf(m, 54., false, &m.name));
            }
            let mut satz = self.satz(texte::baumeister(b), 17, 222.);
            satz.set_h_size_flags(SizeFlags::EXPAND_FILL);
            z.add_child(&satz);
            v.add_child(&z);
            if k.kasten > 0 {
                let mut z = self.zeile(7);
                let was = "Die Spenden der Leute sind schon vom Preis abgezogen.";
                z.add_child(&self.bild(bild("knopf", "leute"), 27., was));
                z.add_child(&self.bild(bild("ware", "taler"), 25., was));
                z.add_child(&self.zahl(&format!("−{}", k.kasten), 18, false, was));
                v.add_child(&z);
            }
            for (wahl, preis) in angebot {
                let reich = welt.taler >= preis;
                let (wort, folgen) = texte::kirchenwahl(wahl);
                let mut z = self.zeile(7);
                let mut knopf = self.schalter(wort, 158., s.will == Some(Vorsatz::Kirche(wahl)), "", Wunsch::Tu(Befehl::Kirche(wahl)));
                knopf.set_disabled(!reich);
                z.add_child(&knopf);
                z.add_child(&self.bild(bild("ware", "taler"), 25., "Die Rate für diesen Teil"));
                let mut l = self.zahl(&if reich { preis.to_string() } else { format!("{}/{preis}", welt.taler.max(0)) }, 18, false, "Die Rate für diesen Teil");
                if !reich {
                    l.add_theme_color_override("font_color", SCHLECHT);
                }
                z.add_child(&l);
                for (o, n, sagt) in folgen {
                    z.add_child(&self.bild(bild(o, n), 27., sagt));
                }
                v.add_child(&z);
            }
            rahmen.add_child(&v);
            t.add_child(&rahmen);
        }
        if baut {
            let z = self.raster(3, 12);
            self.baustoffe(&z, welt, b, 32.);
            t.add_child(&z);
            if let Lage::WartetBau(w) = welt.lage(b.id)
                && let Some(h) = rat::abhilfe(welt, w, 2).filter(|_| welt.baustoff_fehlt(b))
            {
                let mut z = self.zeile(8);
                z.add_child(&self.bild(ware(w), 34., &texte::ware(w)));
                z.add_child(&self.text("fehlt", 18, false));
                z.add_child(&self.luft());
                z.add_child(&self.hilfe(&h, 46.));
                t.add_child(&z);
            }
            t.add_child(&self.haendereihe(welt, b.id, s.modus, 33.));
        }
        if b.nutzt() {
            let mut z = self.zeile(8);
            z.add_child(&self.bild(bild("grund", "dank"), 30., "Die Kirche hebt die Stimmung der Leute im Vorbeigehen."));
            if b.nutzbar() {
                z.add_child(&self.bild(bild("grund", "sicher"), 30., "Bei einem Überfall suchen Kinder hinter den dicken Kirchenmauern Schutz."));
            }
            if b.steht(A::Glocken) {
                z.add_child(&self.bild(bild("bau", "glockenturm"), 30., "Die Glocken läuten morgens und abends um sechs, mittags und bei einem Überfall."));
            }
            z.add_child(&self.luft());
            z.add_child(&self.bild(bild("gesicht", "fremd_pilger"), 30., "So viele Pilger waren schon da"));
            z.add_child(&self.zahl(&k.kamen.to_string(), 18, false, "So viele Pilger waren schon da"));
            z.add_child(&self.bild(bild("ware", "taler"), 26., "So viel lag im Kasten an der Tür"));
            z.add_child(&self.zahl(&format!("+{}", k.opfer), 18, false, "So viel lag im Kasten an der Tür"));
            t.add_child(&z);
        }
        if !b.fertig() {
            let mut z = self.zeile(8);
            if baut {
                z.add_child(&self.knopf(bild("knopf", "zuerst"), 46., welt.zuerst == Some(b.id), "Diese Baustelle zuerst", Wunsch::Tu(Befehl::Zuerst(b.id))));
            }
            z.add_child(&self.luft());
            z.add_child(&self.bild(bild("ware", "taler"), 24., "So viel hat sie bisher gekostet"));
            z.add_child(&self.zahl(&k.gekostet.to_string(), 17, false, "So viel hat sie bisher gekostet"));
            if b.stufe == 0 {
                let hinweis = if b.fortschritt() <= 0. {
                    "Wenn du jetzt absagst, bekommst du die Taler zurück."
                } else {
                    "Der Grundstein ist schon in Arbeit. Bei einer Absage bekommst du keine Taler zurück."
                };
                z.add_child(&self.knopf(bild("knopf", "abriss"), 46., false, hinweis, Wunsch::Abriss(b.id)));
            }
            t.add_child(&z);
        }
        t
    }
}
