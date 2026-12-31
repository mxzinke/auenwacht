//! The card in the corner and what stands beside it: what is chosen, the letters, the steward.
use super::*;

impl Tafel {
    pub(super) fn seite(&mut self, welt: &Welt, s: Stand2) {
        let w = self.werk.clone();
        self.raub_pflegen(welt, s.wahl);
        let st = match s.wahl {
            Wahl::Bau(id) => stempel(|h| {
                let Some(b) = welt.bau(id) else { return };
                welt.bauten.iter().filter(|x| x.an == Some(id)).for_each(|x| (x.art, x.fertig(), x.abriss()).hash(h));
                (1, id, b.lager().0, b.betrieb as u8, b.waffen, b.abriss(), bauprozent(b.fortschritt()), format!("{:?}{:?}", welt.lage(id), s.modus)).hash(h);
                (
                    b.wehr.as_ref().map(|x| ((x.schaden * 20.) as i32, x.bruch)),
                    b.wehr.as_ref().and(welt.ausbau()).map(|a| (a.0, a.1.paare().map(|(w, n)| (n, welt.gezaehlt(w)[0].min(n as u32))).collect::<Vec<_>>())),
                    b.wehr.is_some().then(|| (welt.ring.zu, welt.wehrfortschritt())),
                )
                    .hash(h);
                (s.frage == Some(id), welt.wird_abgerissen(id), s.will, b.weicht()).hash(h);
                if b.art == Art::Berghuette {
                    (crate::platzsuche::baustand(welt), welt.land.gestalt).hash(h);
                }
                if b.art == Art::Burg {
                    welt.burgbaustelle().map(|x| (bauprozent(x.fortschritt()), x.unberuehrt())).hash(h);
                    welt.fehlt_zum_haus().map(|a| a as u8).hash(h);
                    welt.bedingungen().iter().for_each(|x| ((x.ist / x.soll * 40.) as i32).hash(h));
                    let preis = Art::BURG[(b.stufe as usize).min(3)].plan().preis;
                    preis.iter().for_each(|&(w, n)| welt.gezaehlt(w)[0].min(n as u32).hash(h));
                }
                if b.wehr.is_some() {
                    welt.ausbau_haltbar().hash(h);
                }
                welt.bauten.iter().filter(|x| x.art.burgteil()).for_each(|x| (bauprozent(x.fortschritt()), x.unberuehrt()).hash(h));
                if let Some(k) = &b.kirche {
                    let angebot = welt.kirchenangebot();
                    let teuer = angebot.iter().map(|a| a.1).max().unwrap_or(0);
                    (b.stufe, k.bezahlt, k.kasten, k.kamen, k.opfer, k.wer, b.verbaut().0, angebot.len(), welt.taler.min(teuer)).hash(h);
                }
                welt.bauten.iter().filter(|x| x.art.vorhaben()).for_each(|x| (x.id, bauprozent(x.fortschritt())).hash(h));
                (welt.vorhaben().len(), welt.rang as u8, welt.meister_angebot(), welt.baumeister.da.as_ref().map(|g| (g.wer, g.bau, g.phase as u8))).hash(h);
                b.art
                    .eq(&Art::Weide)
                    .then(|| {
                        (
                            welt.vieh.bulle.as_ref().map(|x| (x.weide, x.lage == regeln::bulle::Lage::Los, (x.unruhe * 24.) as i32)),
                            welt.vieh.kaelber.len(),
                            welt.vieh.verdient,
                            welt.haende(id),
                        )
                    })
                    .hash(h);
                b.art.eq(&Art::Gaestehaus).then(|| (welt.herberge.naechte, welt.herberge.zimmer.iter().map(|z| (z.mensch, z.satt)).collect::<Vec<_>>())).hash(h);
                (welt.tag(), welt.zuerst == Some(id), b.reif, (b.wuchs * 20.) as i32, (b.geschirr() * 50.) as i32, warum::haltstempel(welt, b)).hash(h);
                welt.leute.iter().filter(|m| m.arbeit == Some(id)).for_each(|m| (m.id, m.fest).hash(h));
                welt.bitten.iter().for_each(|b| (b.id, b.stand as u8).hash(h));
                (welt.leumund().vor_allem(), welt.hausfrage().map(|f| f.paar), welt.burgturm().is_some_and(|t| t.1 >= 1.)).hash(h);
                klatschstempel(welt, h);
                welt.haushalte.iter().for_each(|x| beliebt::familie(x, h));
                (b.lehre, welt.bestohlen(id).map(|x| (x.ware as u8, x.menge)), welt.unbewaffnet(b), rat::auf_dem_weg(welt), welt.bestellt, welt.taler, welt.stunde() as i32)
                    .hash(h);
                (
                    welt.leute.iter().filter(|m| m.arbeit == Some(id) && m.posten.is_some()).count(),
                    welt.offen,
                    b.preis().paare().map(|(w, _)| welt.gezaehlt(w)[0] == 0).collect::<Vec<_>>(),
                )
                    .hash(h);
                if let Lage::Fehlt(w) | Lage::WartetBau(w) = welt.lage(id) {
                    rat::abhilfe(welt, w, 2).map(|r| r.text).hash(h);
                }
            }),
            Wahl::Zelt(id) => stempel(|h| {
                (6, id).hash(h);
                welt.dorf().filter(|m| m.haushalt == id && m.tot().is_none()).for_each(|m| m.id.hash(h));
            }),
            Wahl::Mensch(id) => stempel(|h| {
                let Some(m) = welt.wer(id) else { return };
                crate::kopfzeichen::erklaerung(welt, m).hash(h);
                klatschstempel(welt, h);
                (welt.hausfrage().map(|f| f.paar), welt.bitten.iter().filter(|b| b.mensch == id).map(|b| b.stand as u8).collect::<Vec<_>>()).hash(h);
                letztes_wort(welt, m).map(|x| x.zeit.to_bits()).hash(h);
                wehrtafel::raeuberstempel(welt, m, h);
                welt.baumeister.da.as_ref().filter(|g| g.mensch == id).map(|g| (g.bau, g.phase as u8)).hash(h);
                (2, id, (m.arbeit, welt.traegt_kind(m), welt.liegt_im_sterben(m)), m.krank(), m.traegt(), m.fest, m.tot().is_some(), format!("{:?}", s.modus)).hash(h);
                if let Some(f) = welt.haushalt(m.haushalt) {
                    beliebt::familie(f, h);
                }
                (m.posten.is_some(), welt.tag(), m.arbeit.and_then(|a| welt.bau(a)).map(|b| (b.lehre, b.lager()[Ware::Waffen]))).hash(h);
            }),
            Wahl::Ader(i) => stempel(|h| (3, i, welt.adern[i].auftrag, welt.adern[i].wissen as u8, welt.adern[i].menge / 10).hash(h)),
            Wahl::Gebiet(i) => stempel(|h| (4, i, landstempel(welt)).hash(h)),
            Wahl::Nachbar(id) => stempel(|h| {
                nachbartafel::nachbarstempel(welt, id, h);
                self.raubstempel(welt, h);
            }),
            _ => 1,
        };
        let raub = &self.raub;
        let (rolle, gelesen, wen) = (&mut self.rolle, &mut self.lesestand[0], format!("{:?}{}", s.wahl, raub.is_some()));
        // The same one as before, with something changed.
        let gleich = gelesen.0 == stempel(|h| wen.hash(h)) && rolle.is_some();
        if self.seite.stempel != st {
            if gleich && Input::singleton().is_mouse_button_pressed(godot::global::MouseButton::LEFT) {
                return;
            }
            *rolle = None;
        }
        let baue = || {
            let (name, innen): (String, Gd<Control>) = match s.wahl {
                Wahl::Bau(id) => (texte::bauname(welt.bau(id)?).into(), w.bautafel(welt, id, s)?.upcast()),
                Wahl::Zelt(id) => (format!("Familie {}", welt.haushalt(id)?.name), w.zeltfamilie(welt, id).upcast()),
                Wahl::Mensch(id) => (welt.wer(id)?.name.clone(), w.menschentafel(welt, id, s)?.upcast()),
                Wahl::Ader(i) => (welt.adern[i].was.name().into(), w.adertafel(welt, i).upcast()),
                Wahl::Gebiet(i) => (landtafel::gebietsname(welt, i).into(), w.gebietstafel(welt, i).upcast()),
                Wahl::Nachbar(id) => {
                    let name = &welt.herrschaft(welt.fremder_bau(id)?.0)?.name;
                    match raub {
                        Some(e) => (format!("Überfall auf {name}"), w.raubtafel(welt, e)?.upcast()),
                        None => (name.clone(), w.nachbartafel(welt, id)?.upcast()),
                    }
                }
                _ => return None,
            };
            let (kopf, _) = w.kopfbrett(&name, false, Some(Wunsch::Wahl(Wahl::Nichts)));
            w.buch_im_kopf(welt, &kopf, s.wahl);
            let mut l = ScrollContainer::new_alloc();
            l.set_horizontal_scroll_mode(scroll_container::ScrollMode::DISABLED);
            let mut innen = innen;
            innen.set_h_size_flags(SizeFlags::EXPAND_FILL);
            l.add_child(&innen);
            *rolle = Some((l.clone(), innen));
            merke(gelesen, stempel(|h| wen.hash(h)));
            Some(w.mit_kopf(&kopf, &l.upcast(), 22., 360. + 90. * (SCHRIFT.get() - 1.)).upcast())
        };
        if gleich { self.seite.erneuere(st, baue) } else { self.seite.setze(st, baue) }
    }
    pub(super) fn post(&mut self, welt: &Welt, blatt: bool) {
        self.vogt_sagt.take_if(|v| v.1 <= 0.);
        let mut faden = rat::rat(welt);
        let spruch = self.vogt_sagt.as_ref().filter(|_| !blatt && !self.aushang.liest()).map(|v| &v.0);
        // Keep the new trade beside his words until the first site appears.
        if let Some(Spruch::Neu(a)) = spruch
            && !faden.eilt
            && welt.bauten.iter().all(|b| b.art != *a)
        {
            faden = rat::neubau(*a, false);
        }
        if let Some(Spruch::Fels) = spruch {
            faden = rat::neubau(Art::Berghuette, true);
            faden.text = "Bei der Berghütte ist kein Platz für einen Steinbruch. Soll ich Euch zeigen, wo beides hinpasst?".into();
        }
        // He introduces himself in the morning, not after supper.
        if faden.art == Some(Art::Forsthuette) && welt.stunde() > 10. {
            faden.text = faden.text.replace("Gott zum Gruß, Herrschaft! Ich bin Wendelin, Euer Vogt.", "Da ist sie ja wieder, die Herrschaft!");
        }
        let sagt = spruch.map(|s| match s {
            Spruch::Rat | Spruch::Fels | Spruch::Neu(_) => faden.text.as_str(),
            Spruch::Baustelle(_, t) | Spruch::Abriss(t) => t.as_str(),
            Spruch::Freude(t) => *t,
        });
        let miene = wendelin::miene(spruch, &faden, welt.nacht(), welt.jahreszeit() == 3);
        let w = self.werk.clone();
        // Nothing slips away under the mouse, unless the click itself asked for it. A mouse left lying there does not silence him.
        if std::mem::take(&mut self.geruehrt) || self.ruht.1 > RUHT || !self.vogt.knoten.get_global_rect().contains_point(self.maus) {
            self.rede = sagt.map_or(80., |t| 110. + 40. * welt.lehre().is_some() as u8 as f32 + 31. * (umbrich(t).lines().count() as f32 * 1.35).ceil());
            // While the village teaches one can be done with it here.
            let lehre = sagt.is_some() && !faden.eilt && welt.lehre().is_some();
            // As long as the village teaches he keeps to himself what comes next, until he has remarked on it.
            let still = welt.wird_gelehrt() && !faden.eilt && welt.wendelin_bemerkt().is_none();
            let st = stempel(|h| (sagt, miene, &faden.text, &faden.warum, &faden.was, faden.eilt, (lehre, still)).hash(h));
            // Beside other words the next step would pass for the answer to them.
            let mit = sagt.map_or(!still, |t| t == faden.text);
            // How far the site is he speaks of: whoever waits wants to see it grow.
            let stand = match faden.tu {
                Wunsch::Wahl(Wahl::Bau(id)) => welt.bau(id).filter(|b| !b.fertig() && !b.abriss()).map(|b| bauprozent(b.fortschritt())),
                _ => None,
            };
            let st = stempel(|h| (st, stand).hash(h));
            self.vogt.setze(st | 1, || Some(w.vogt(miene, sagt, Some((&faden, stand)).filter(|_| mit), lehre).upcast()));
        }
        let g = self.wurzel.get_size();
        self.aushang.richte(&w, welt, self.maus, g.y - self.oben - 264. - self.rede, self.baut || self.aufstieg.is_some());
    }
    /// A house that is about to go: for a while one hand brings it all back.
    pub(super) fn widerruf(&mut self, welt: &Welt) {
        let w = self.werk.clone();
        let weg = welt.widerruf().filter(|x| welt.bau(x.0).is_some());
        let st = stempel(|h| weg.map(|x| (x.0, (x.1 * 60.) as i32)).hash(h));
        self.widerruf.setze(st | 1, || {
            let (id, rest) = weg?;
            let b = welt.bau(id)?;
            let mut r = w.rahmen("schild", 12.);
            let mut z = w.zeile(12);
            z.add_child(&w.bild(baubild(b.art), 52., b.art.name()));
            let mut s = w.stapel(6);
            s.set_alignment(godot::classes::box_container::AlignmentMode::CENTER);
            s.add_child(&w.verlust(welt, id, true));
            s.add_child(&w.balken(rest, 220., 12., WEISS));
            z.add_child(&s);
            z.add_child(&w.knopf(bild("knopf", "zurueck"), 52., false, "Halt! Es bleibt stehen", Wunsch::Abriss(id)));
            r.add_child(&z);
            Some(r.upcast())
        });
    }
    /// Back to what one was at before a slip led away: the picture of it, one click.
    pub(super) fn rueckweg(&mut self, welt: &Welt, s: Stand2) {
        let w = self.werk.clone();
        self.rueck.setze(stempel(|h| format!("{:?}", s.rueckweg).hash(h)) | 1, || {
            let (modus, wahl) = s.rueckweg?;
            let bau = |id: u32| welt.bau(id).map(|b| (baubild(b.art), texte::bauname(b).to_string()));
            let mensch = |id: u32| welt.wer(id).map(|m| (gesicht(m), m.name.clone()));
            let (t, name) = match (modus, wahl) {
                (Modus::Bau(a) | Modus::Reihe(a), _) => (baubild(a), a.name().to_string()),

                (Modus::Zug, _) => (baubild(Art::Mauer), Art::Mauer.name().to_string()),
                (Modus::Abriss, _) => (bild("knopf", "abriss"), "Abreißen".into()),
                (Modus::Wache | Modus::Posten(_), _) => (bild("knopf", "wache"), "Wache".into()),
                (Modus::Heer, _) => (crate::wappen::zeichen(zimmerei::heraldik::Rottenzeichen::Spiess, 46.), "Rotten".into()),
                (Modus::Versetzen(id), _) | (Modus::Schau, Wahl::Mensch(id)) => mensch(id)?,
                (Modus::Revier(id), _) | (Modus::Schau, Wahl::Bau(id)) => bau(id)?,
                _ => (bild("knopf", "karte"), String::new()),
            };
            let mut b = Button::new_alloc();
            w.verdrahte(&mut b, "schild", Wunsch::Rueckweg);
            b.hinweis("Zurück, wo du eben warst");
            let mut z = w.zeile(8);
            z.add_child(&w.bild(bild("knopf", "zurueck"), 38., ""));
            z.add_child(&w.bild(t, 46., ""));
            if !name.is_empty() {
                z.add_child(&w.text(&name, 19, true));
            }
            stumm(&z.clone().upcast());
            aushang::umschliesse(&mut b, &z, Vector2::new(32., 12.), 60. * SCHRIFT.get());
            z.set_anchors_and_offsets_preset_ex(LayoutPreset::FULL_RECT).margin(5).done();
            z.set_offset(Side::LEFT, 15.);
            z.set_offset(Side::RIGHT, -15.);
            for (art, hell) in [("normal", 1.), ("hover", 1.14), ("pressed", 1.25)] {
                let mut k = kasten("schild", 6.);
                k.set_modulate(Color::from_rgb(hell, hell, hell));
                b.add_theme_stylebox_override(art, &k);
            }
            Some(b.upcast())
        });
    }
    /// Whose arms, how many days, and the three answers with their price.
    pub(super) fn fehde(&mut self, welt: &Welt, blatt: bool) {
        use regeln::fehde::{Antwort as A, LOESEGELD, Stand};
        let w = self.werk.clone();
        let f = welt.fehde().filter(|f| !blatt && (f.pfahl || f.stand != Stand::Brief));
        let st = stempel(|h| {
            let Some(f) = f else { return };
            (f.herr as u8, f.stand as u8, f.antwort.map(|a| a as u8), welt.tag(), welt.suehne(), f.gewonnen, f.freunde.len(), welt.frieden_moeglich()).hash(h);
            [A::Suehne, A::Hilfe, A::Standhalten].map(|a| welt.fehde_geht(a)).hash(h);
            (f.stand == Stand::Lager).then(|| (wehrtafel::wachen(welt), welt.stunde() as i32, welt.banden.iter().find(|b| b.id == f.bande).map(|b| b.koepfe))).hash(h);
        });
        self.fehde.setze(st | 1, || {
            let f = f?;
            let mut r = w.rahmen(if f.stand == Stand::Lager { "schild_rot" } else { "schild" }, 12.);
            let mut t = w.stapel(9);
            let mut z = w.zeile(10);
            let hin = if matches!(f.stand, Stand::Lager | Stand::Sturm) {
                f.feld
            } else if f.stand == Stand::Friede {
                welt.festplatz()
            } else {
                welt.pfahlplatz().0
            };
            z.add_child(&w.knopf(bild("grund", WAPPEN[f.herr as usize]), 62., false, f.herr.name(), Wunsch::Nah(hin)));
            let mut s = w.stapel(3);
            s.add_child(&w.titel(f.herr.name(), 22, true));
            let mut k = w.zeile(7);
            match f.stand {
                Stand::Brief => {
                    let n = f.bis.saturating_sub(welt.tag());
                    let wort = if n == 0 { "Heute kommen seine Leute" } else { "Dann treffen die Angreifer vor dem Tor ein." };
                    k.add_child(&w.bild(bild("lage", "wartet"), 28., wort));
                    k.add_child(&w.zahl(&if n == 0 { "heute".into() } else { texte::in_tagen(n) }, 19, true, wort));
                }
                Stand::Lager => {
                    let n = welt.banden.iter().find(|b| b.id == f.bande).map_or(0, |b| b.koepfe);
                    let da = !f.freunde.is_empty();
                    let freund = f.freund.map(|h| (h, if da { f.freunde.len() } else { regeln::fehde::HELFER as usize }));
                    let weg = (!da).then_some(", noch unterwegs");
                    w.kraefte(&mut k, 30., (wehrtafel::wachen(welt), freund), weg, (n as usize, "fremd_soldat", "So viele Gegner lagern vor dem Dorf."));
                    let bis = (regeln::fehde::STURM as f32 - welt.stunde()).ceil().max(0.);
                    k.add_child(&w.bild(bild("lage", "wartet"), 28., "Die Gegner greifen bei Dunkelheit an."));
                    k.add_child(&w.zahl(&format!("{bis:.0} h"), 19, true, "Die Gegner greifen bei Dunkelheit an."));
                }
                Stand::Truhe => {
                    k.add_child(&w.bild(bild("ware", "taler"), 28., "Die Truhe steht zur Abholung vor der Burg."));
                    k.add_child(&w.bild(bild("knopf", "ja"), 24., "Die Truhe steht zur Abholung vor der Burg."));
                }
                Stand::Pfand => {
                    k.add_child(&w.bild(bild("ware", "taler"), 28., "Bis das Lösegeld eintrifft, fegt der Hauptmann den Burghof."));
                    k.add_child(&w.zahl(&format!("+{LOESEGELD}"), 20, true, "Bis das Lösegeld eintrifft, fegt der Hauptmann den Burghof."));
                }
                Stand::Friede => {
                    k.add_child(&w.bild(bild("knopf", "fest"), 32., "Die Fehde ist beigelegt. Heute wird gemeinsam gefeiert."));
                }
                Stand::Sturm => {
                    k.add_child(&w.bild(bild("knopf", "wache"), 30., "Sie kommen!"));
                }
                Stand::Besiegt => {
                    k.add_child(&w.bild(bild("grund", "wortbruch"), 30., "Nach der Niederlage steht das feindliche Banner vor deiner Burg."));
                }
            }
            s.add_child(&k);
            z.add_child(&s);
            t.add_child(&z);
            if matches!(f.stand, Stand::Brief | Stand::Lager) {
                if f.stand == Stand::Brief {
                    let mut l = w.satz(texte::fehdebrief(f), 17, 262.);
                    l.add_theme_color_override("font_color", Color::from_rgb(1., 0.95, 0.82));
                    t.add_child(&l);
                }
                let mut z = w.zeile(10);
                let freund = welt.fehdefreund().or(f.freund);
                let n = welt.suehne();
                let hilfe = match freund {
                    Some(h) if f.freund.is_some() || welt.fehde_geht(A::Hilfe) => {
                        format!("Bitte {} um fünf Helfer. Sie brauchen Essen und du verbrauchst einen Gefallen.", h.name())
                    }
                    Some(_) => "Die Helfer brauchen einen Tag für die Anreise und kämen zu spät.".into(),
                    None => "Keiner der Nachbarn ist dir wohlgesinnt genug, um Hilfe zu schicken.".into(),
                };
                for (a, b, zahl, wort) in [
                    (
                        A::Suehne,
                        bild("ware", "taler"),
                        format!("−{n}"),
                        if welt.taler >= n { "Zahle die Sühne, um die Fehde mit einem Fest zu beenden." } else { "Du hast zu wenig Taler für die Sühne." }.to_string(),
                    ),
                    (A::Hilfe, freund.map_or(bild("knopf", "leute"), |h| bild("grund", WAPPEN[h as usize])), format!("+{}", regeln::fehde::HELFER), hilfe),
                    (A::Standhalten, bild("knopf", "wache"), String::new(), "Die Wachen verteidigen das Dorf gegen den Angriff.".into()),
                ] {
                    if f.stand == Stand::Lager && a != A::Suehne {
                        continue;
                    }
                    let mut s: Gd<godot::classes::BoxContainer> = if f.stand == Stand::Lager { w.zeile(9).upcast() } else { w.stapel(2).upcast() };
                    let mut k = w.knopf(b, 62., false, &wort, Wunsch::Tu(Befehl::Fehde(a)));
                    if f.antwort == Some(a) || a == A::Hilfe && f.freund.is_some() {
                        w.bestellt(&mut k);
                    } else {
                        k.set_disabled(!welt.fehde_geht(a));
                    }
                    s.add_child(&k);
                    let mut l = w.zahl(&zahl, 18, true, &wort);
                    l.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
                    if a == A::Suehne && welt.taler < n {
                        l.add_theme_color_override("font_color", KNAPP);
                    }
                    s.add_child(&l);
                    if let (A::Hilfe, Some(h)) = (a, freund.filter(|_| f.freund.is_none())) {
                        s.add_child(&w.ansehen(1, true, &format!("Wenn du Hilfe anforderst, schuldest du {} einen Gefallen.", h.name())));
                    }
                    z.add_child(&s);
                }
                t.add_child(&z);
                if welt.frieden_moeglich() {
                    let b = w.wortknopf("Lieber ohne Fehden spielen", 262., Wunsch::Tu(Befehl::Frieden));
                    w.sag(&b.clone().upcast(), "Der Brief wird abgenommen, und in diesem Tal kommt nie wieder einer. Handel und Hochzeiten mit den Nachbarn bleiben.");
                    t.add_child(&b);
                }
            }
            r.add_child(&t);
            Some(r.upcast())
        });
    }
    /// The valley in the corner with what one looks at, and the buttons for overviews.
    pub(super) fn eckkarte(&mut self, welt: &Welt, s: Stand2) {
        let liest = self.aushang.liest();
        // Before the first house there is nothing to look up there yet.
        let anfang = welt.vor_dem_ersten_haus();
        let st = stempel(|h| {
            anfang.hash(h);
            (
                liest,
                kartenstand(),
                welt.lagerplatz(),
                welt.bauten.len(),
                welt.stunde() as i32 / 3,
                s.bodenschau,
                format!("{:?}", s.blatt),
                welt.land.gebiete.iter().filter(|g| g.eigen).count(),
                karte::gefordert(welt),
            )
                .hash(h)
        });
        let w = self.werk.clone();
        let gegend = Gegend::von(&welt.land);
        self.gegend = gegend;
        let (rahmen, streiter) = (&mut self.rahmen, &mut self.streiter);
        self.karte.setze(st, || {
            let mut z = w.zeile(5);
            let mut sp = w.stapel(1);
            sp.set_v_size_flags(SizeFlags::SHRINK_END);
            sp.add_child(&w.knopf(bild("knopf", "nachlese"), 38., liest, "Was war los?", Wunsch::Nachlese));
            sp.add_child(&w.knopf(bild("bau", "burg"), 38., false, if welt.lagerplatz() { "Zu den Zelten" } else { "Zur Burg" }, Wunsch::Burg));
            if !anfang {
                sp.add_child(&w.knopf(bild("knopf", "karte"), 38., s.blatt == Some(Blatt::Karte), "Ländereien", Wunsch::Blatt(Some(Blatt::Karte))));
                sp.add_child(&w.knopf(
                    bild("knopf", "boden"),
                    38.,
                    s.bodenschau,
                    "Zeigt, was der Boden hergibt. Gold ist guter Acker, Grün ist Wald, Violett Stein, Rot Eisen, Schwarz Kohle.",
                    Wunsch::Bodenschau,
                ));
                sp.add_child(&w.knopf(bild("knopf", "leute"), 38., s.blatt == Some(Blatt::Leute), "Leute", Wunsch::Blatt(Some(Blatt::Leute))));
            }
            sp.add_child(&w.knopf(
                bild("knopf", "buch"),
                38.,
                s.blatt == Some(Blatt::Hausbuch),
                "Schlag in Wendelins Hausbuch nach, wie etwas funktioniert.",
                Wunsch::Blatt(Some(Blatt::Hausbuch)),
            ));
            z.add_child(&sp);
            let mut r = w.rahmen("leiste", 10.);
            let mut b = w.bild(Some(landkarte(welt)), KARTE, "");
            b.set_mouse_filter(MouseFilter::STOP);
            b.set_clip_contents(true);
            karte::leuchten(welt, &b, KARTE);
            // Whose castle stands where, as far as somebody has seen it.
            for s in welt.land.orte.sitze.iter().filter(|s| welt.land.gebiete[s.gebiet].kenntnis > regeln::orte::Kenntnis::Unbekannt) {
                let Some(a) = crate::wappen::des_besitzers(welt, welt.land.besitzer(s.gebiet)) else { continue };
                let mut k = w.bild(crate::wappen::schild(a, 19.), 19., "");
                k.set_mouse_filter(MouseFilter::IGNORE);
                b.add_child(&k);
                k.set_size(Vector2::splat(19.));
                k.set_position((Vector2::from_array(gegend.auf_der_karte(s.burg.ort)) * KARTE - Vector2::splat(9.5)).round());
            }
            let mut p = Panel::new_alloc();
            let mut k = StyleBoxFlat::new_gd();
            k.set_draw_center(false);
            k.set_border_width_all(2);
            k.set_border_color(Color::from_rgb(1., 0.96, 0.82));
            p.add_theme_stylebox_override("panel", &k);
            p.set_mouse_filter(MouseFilter::IGNORE);
            let mut q = Control::new_alloc();
            q.set_mouse_filter(MouseFilter::IGNORE);
            b.add_child(&q);
            *streiter = Some(q);
            b.add_child(&p);
            *rahmen = Some(p);
            let post = w.post.clone();
            b.signals().gui_input().connect(move |e| {
                // The click itself counts, not only the pull.
                let links = |m: Gd<InputEventMouseButton>| m.is_pressed() && m.get_button_index() == godot::global::MouseButton::LEFT;
                let gedrueckt = e
                    .clone()
                    .try_cast::<InputEventMouseButton>()
                    .map_or_else(|e| e.try_cast::<InputEventMouse>().is_ok_and(|m| m.get_button_mask().is_set(godot::global::MouseButtonMask::LEFT)), links);
                if let (true, Ok(e)) = (gedrueckt, e.try_cast::<InputEventMouse>()) {
                    let p = e.get_position() / KARTE;
                    post.borrow_mut().push(Wunsch::Schwenk(gegend.im_land([p.x, p.y])));
                }
            });
            r.add_child(&b);
            z.add_child(&r);
            Some(z.upcast())
        });
    }
    /// While the horn blows: where they are, dark red, and where our guards are, blue; a ring where they strike. And
    /// where the fires burn at which our things lie.
    pub fn streiter(&mut self, welt: &Welt) {
        let Some(k) = &mut self.streiter else { return };
        let gegend = self.gegend;
        let puls = 0.5 + 0.5 * (Time::singleton().get_ticks_msec() as f32 * 0.005).sin();
        let mut wer: Vec<(Ort, Punkt)> = vec![];
        // Also whoever is already making off again: one wants to see that he goes.
        let gefecht = welt.gefecht();
        if !welt.banden.is_empty() {
            let ruht = |id: u32| welt.banden.iter().any(|b| b.id == id && b.ruht() && !b.verfolgt);
            let feind = |m: &regeln::Mensch| matches!(m.rolle, Rolle::Raeuber(b) if m.gegner.is_some() || !ruht(b)) && !welt.ist_dieb(m);
            wer.extend(
                welt.leute.iter().filter(|m| m.tot().is_none() && (feind(m) || gefecht && welt.ist_wache(m))).map(|m| (m.ort, if feind(m) { Punkt::Feind } else { Punkt::Wache })),
            );
        }
        if gefecht {
            wer.extend(welt.brennpunkte().into_iter().map(|b| (b.1, Punkt::Ziel)));
        }
        wer.extend(welt.banden.iter().filter(|b| b.rast && b.gemeldet && !b.verjagt && !b.entlassen).map(|b| (b.start, Punkt::Feuer)));
        wer.sort_by_key(|x| x.1 as u8);
        for i in wer.len() as i32..k.get_child_count() {
            k.get_child(i).unwrap().cast::<Control>().set_visible(false);
        }
        for (i, (o, art)) in wer.into_iter().enumerate() {
            let mut p = match (i < k.get_child_count() as usize).then(|| k.get_child(i as i32)).flatten() {
                Some(p) => p.cast::<Panel>(),
                None => {
                    let mut p = Panel::new_alloc();
                    p.set_mouse_filter(MouseFilter::IGNORE);
                    k.add_child(&p);
                    p
                }
            };
            // Only another kind needs another look.
            if !p.has_meta("art") || p.get_meta("art") != (art as u8).to_variant() {
                p.set_meta("art", &(art as u8).to_variant());
                let mut s = StyleBoxFlat::new_gd();
                s.set_bg_color(match art {
                    Punkt::Wache => Color::from_rgb(0.2, 0.5, 0.95),
                    Punkt::Feuer => Color::from_rgb(1., 0.55, 0.08),
                    _ => Color::from_rgb(0.56, 0.02, 0.03),
                });
                s.set_draw_center(art != Punkt::Ziel);
                s.set_corner_radius_all(16);
                s.set_border_width_all(if matches!(art, Punkt::Wache | Punkt::Feind) { 1 } else { 3 });
                s.set_border_color(if matches!(art, Punkt::Wache | Punkt::Feind) { Color::from_rgb(1., 0.95, 0.84) } else { Color::from_rgb(0.86, 0.05, 0.03) });
                p.add_theme_stylebox_override("panel", &s);
            }
            let gross = match art {
                Punkt::Ziel => 20. + 9. * puls,
                Punkt::Wache => 9.,
                Punkt::Feind => 11.,
                Punkt::Feuer => 14. + 3. * puls,
            };
            p.set_visible(true);
            p.set_size(Vector2::splat(gross));
            // Whoever comes over the rim of the map is seen at its rim.
            let q = Vector2::from_array(gegend.auf_der_karte(o)) * KARTE;
            p.set_position(Vector2::new(q.x.clamp(6., KARTE - 6.), q.y.clamp(6., KARTE - 6.)) - Vector2::splat(gross * 0.5));
        }
    }
}
impl Werk {
    /// The steward, what he says, and always the next sensible step: the reason, then the deed.
    pub(super) fn vogt(&self, miene: &str, sagt: Option<&str>, faden: Option<(&rat::Rat, Option<u8>)>, lehre: bool) -> Gd<HBoxContainer> {
        let mut z = self.zeile(-6);
        z.set_h_size_flags(SizeFlags::SHRINK_END);
        let mut b = self.rahmen("sprechblase", if sagt.is_some() { 14. } else { 6. });
        b.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        let mut v = self.stapel(8);
        if let Some(t) = sagt {
            v.add_child(&self.satz(t, 19, 290.));
        }
        if let Some((faden, stand)) = faden {
            // What stands above in full needs no second telling under the mouse.
            let stumm = rat::Rat { text: String::new(), ..faden.clone() };
            let faden = if sagt == Some(faden.text.as_str()) { &stumm } else { faden };
            let mut weg = self.zeile(8);
            let px = if sagt.is_some() { 48. } else { 42. };
            weg.set_h_size_flags(SizeFlags::SHRINK_END);
            weg.add_child(&self.bild(bild(faden.warum.0, &faden.warum.1), px, &faden.text));
            let tut = !matches!(faden.tu, Wunsch::Rat);
            if faden.was != faden.warum {
                weg.add_child(&self.text("→", 26, false));
                if tut {
                    let mut k = self.hilfe(faden, px + 10.);
                    if faden.eilt {
                        k.set_modulate(Color::from_rgb(1.25, 0.85, 0.72));
                    }
                    weg.add_child(&k);
                } else {
                    weg.add_child(&self.bild(bild(faden.was.0, &faden.was.1), px, &faden.text));
                }
            }
            v.add_child(&weg);
            if let Some(n) = stand {
                let mut b = self.balken(n as f32 / 100., 2. * px + 40., 10., WEISS);
                b.hinweis(&format!("Zu {n} % gebaut"));
                v.add_child(&b);
            }
        }
        if lehre {
            let mut l = self.zeile(6);
            l.add_child(&self.luft());
            l.add_child(&self.knopf(bild("knopf", "schliessen"), 32., false, "Ich kenne mich aus. Das Dorf winkt dann nicht mehr.", Wunsch::Tu(Befehl::Lehre { alle: true })));
            v.add_child(&l);
        }
        b.add_child(&v);
        if sagt.is_some() {
            let post = self.post.clone();
            b.signals().gui_input().connect(move |e| {
                if e.try_cast::<InputEventMouseButton>().is_ok_and(|e| e.is_pressed()) {
                    post.borrow_mut().push(Wunsch::Gelesen);
                }
            });
        }
        z.add_child(&b);
        let gross = sagt.is_some();
        let mut p = self.knopf(
            vogtbild(miene),
            if gross { 104. } else { 62. },
            false,
            if gross { "Danke, Wendelin." } else { "Was jetzt, Wendelin?" },
            if gross { Wunsch::Gelesen } else { Wunsch::Rat },
        );
        p.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        z.add_child(&p);
        z
    }
    /// The first step out of a shortage, as one button.
    pub(super) fn hilfe(&self, r: &rat::Rat, px: f32) -> Gd<Button> {
        // On a sheet full of heads the dealer's would pass for one of the hands: there the stall stands for him.
        let mut b = if r.was.0 != "gesicht" {
            self.knopf(bild(r.was.0, &r.was.1), px, false, &r.text, r.tu.clone())
        } else if px < 50. {
            self.knopf(bild("knopf", "markt"), px, false, &r.text, r.tu.clone())
        } else {
            self.medaillon(bild("gesicht", &r.was.1), px, false, &r.text, r.tu.clone())
        };
        leuchte(&mut b);
        b
    }
}
