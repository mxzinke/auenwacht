//! A house: its people, its stores, what leans on it, and what the walls can take.
use super::*;

impl Werk {
    /// What a site needs and how much of it lies there. Red, if the village has none left to bring.
    pub(super) fn baustoffe<T: Inherits<Node>>(&self, z: &Gd<T>, welt: &Welt, b: &regeln::bauen::Bau, px: f32) {
        for &(w, n) in b.posten().iter() {
            let da = b.verbaut()[w] + b.lager()[w];
            let p = self.posten(w, format!("{da}/{n}"), px, false);
            if da < n && welt.gezaehlt(w)[0] == 0 {
                knapp(&p);
            }
            z.clone().upcast::<Node>().add_child(&p);
        }
    }
    /// A price in goods against what lies in the stores.
    pub(super) fn preisposten(&self, z: &Gd<HBoxContainer>, welt: &Welt, preis: impl IntoIterator<Item = (Ware, u16)>) {
        for (w, n) in preis {
            let da = welt.gezaehlt(w)[0];
            let p = self.posten(w, format!("{}/{n}", da.min(n as u32)), 30., false);
            if da < n as u32 {
                knapp(&p);
            }
            z.clone().add_child(&p);
        }
    }
    /// What the dealer will bring, when, and what it will cost.
    fn bestellung(&self, welt: &Welt, w: Ware) -> Option<Gd<HBoxContainer>> {
        let (tag, gast) = welt.bringt_wann(w)?;
        let n = welt.bestellt[w as usize];
        if n == 0 {
            return None;
        }
        let preis = welt.bestellpreis(w) * n as i32;
        let wann = texte::in_tagen(tag.saturating_sub(welt.tag()));
        let wort = format!("{} bringt {wann} {} mit. Das kostet etwa {preis} Taler aus der Truhe.", gast.name(), texte::stueck(n as u32, w));
        let mut z = self.zeile(8);
        z.add_child(&self.medaillon(bild("gesicht", texte::gastbild(gast)), 48., welt.am_stand(w).is_some(), &wort, Wunsch::Blatt(Some(Blatt::Markt))));
        z.add_child(&self.posten(w, format!("+{n}"), 30., false));
        let mut p = self.zeile(3);
        p.add_child(&self.bild(bild("ware", "taler"), 26., ""));
        let mut l = self.text(&preis.to_string(), 18, false);
        let arm = preis > welt.taler - welt.steuer.ruecklage;
        if arm {
            l.add_theme_color_override("font_color", SCHLECHT);
        }
        p.add_child(&l);
        self.sag(
            &p.clone().upcast(),
            if arm { "Dafür liegt nicht genug in der Truhe. Ein Teil bleibt als Rücklage immer drin." } else { "Das zahlst du, wenn der Händler da ist." },
        );
        z.add_child(&p);
        z.add_child(&self.text(&wann, 16, false));
        Some(z)
    }
    pub(super) fn haendereihe(&self, welt: &Welt, id: u32, modus: Modus, px: f32) -> Gd<GridContainer> {
        let voll = welt.bau(id).map_or(0, |b| b.stellen());
        let mut z = self.raster(if voll > 6 { 8 } else { 6 }, 6);
        let da: Vec<_> = welt.leute.iter().filter(|m| m.arbeit == Some(id)).collect();
        for m in &da {
            z.add_child(&self.kopfknopf(m, px, modus == Modus::Versetzen(m.id), &m.name));
        }
        for _ in da.len()..voll {
            // An empty place: one click brings the nearest free pair of hands.
            let mut b = self.knopf(bild("lage", "keinehand"), px, false, "Hier ist ein Arbeitsplatz frei. Klick hier, um jemanden einzuteilen.", Wunsch::Einstellen(id));
            b.set_modulate(Color::from_rgba(1., 1., 1., 0.85));
            z.add_child(&b);
        }
        z
    }
    fn lagerreihe(&self, lager: &regeln::Vorrat, spalten: i32) -> Gd<GridContainer> {
        let mut g = self.raster(spalten, 8);
        for (w, n) in lager.paare().filter(|p| p.1 > 0) {
            g.add_child(&self.posten(w, n, 30., false));
        }
        g
    }
    /// A piece of the wall speaks for all of it: closed or not, how sound, what comes next.
    fn wehrtafel(&self, welt: &Welt, b: &regeln::bauen::Bau, s: Stand2) -> Gd<VBoxContainer> {
        let w = b.wehr.as_ref().unwrap();
        let mut t = self.stapel(12);
        let mut r = self.stapel(8);
        let mut z = self.zeile(8);
        let (steht, alle) = welt.wehrfortschritt();
        if welt.ring.zu {
            z.add_child(&self.bild(bild("knopf", "ring"), 38., "Die Mauer ist geschlossen. Diebe und kleine Banden kehren oft um."));
            z.add_child(&self.text("Rundum zu", 18, false));
        } else if steht < alle {
            z.add_child(&self.bild(bild("lage", "bau"), 32., "Stück für Stück, vom Tor aus"));
            z.add_child(&self.text(&format!("{steht}/{alle}"), 18, false));
        } else {
            z.add_child(&self.knopf(bild("grund", "unbewacht"), 42., false, "Zeig die Lücke in der Mauer.", Wunsch::Luecke));
            z.add_child(&self.text("Noch offen", 18, false));
        }
        r.add_child(&z);
        if b.fortschritt() < 1. {
            let mut k = self.zeile(8);
            k.add_child(&self.balken(b.fortschritt(), 150., 14., WEISS));
            k.add_child(&self.zahl(
                &format!("{} %", bauprozent(b.fortschritt())),
                16,
                false,
                if w.steht.is_some() { "Der Balken zeigt den Umbau. Die alte Mauer bleibt bis zur Fertigstellung stehen." } else { "So viel steht schon" },
            ));
            r.add_child(&k);
        } else if w.schaden > 0.02 || w.bruch {
            let mut k = self.zeile(8);
            k.add_child(&self.bild(
                bild("grund", "angst"),
                30.,
                if w.bruch { "Bis zur Reparatur können Angreifer hier durch." } else { "Die Mauer ist beschädigt. Die Leute reparieren sie selbstständig." },
            ));
            k.add_child(&self.messer(
                1. - w.schaden,
                140.,
                13.,
                if w.bruch { Color::from_rgb(1.7, 0.45, 0.4) } else { Color::from_rgb(1.4, 0.9, 0.5) },
                "So heil ist dieses Stück",
            ));
            r.add_child(&k);
        }
        t.add_child(&self.kopf(wehrbild(b.art, b.steht_als()), &r));
        if b.fortschritt() < 1. {
            let z = self.zeile(14);
            self.baustoffe(&z, welt, b, 34.);
            t.add_child(&z);
        }
        if steht < alle && welt.ring.zu {
            let mut z = self.zeile(9);
            z.add_child(&self.bild(bild("knopf", "ausbau"), 38., "Die alte Mauer bleibt stehen, bis der jeweilige Abschnitt fertig ist."));
            z.add_child(&self.balken(steht as f32 / alle.max(1) as f32, 150., 13., WEISS));
            z.add_child(&self.zahl(&format!("{steht}/{alle}"), 17, false, "So viele Stücke sind schon fertig"));
            if welt.ausbau_haltbar() {
                z.add_child(&self.luft());
                z.add_child(&self.knopf(bild("knopf", "zurueck"), 46., false, ABBLASEN, Wunsch::Tu(Befehl::AusbauHalt)));
            }
            t.add_child(&z);
        } else if steht < alle && welt.ausbau_haltbar() {
            let mut z = self.zeile(9);
            z.add_child(&self.bild(bild("knopf", "ausbau"), 38., "Der Ausbau ist beauftragt und hat noch nicht begonnen."));
            z.add_child(&self.luft());
            z.add_child(&self.knopf(bild("knopf", "zurueck"), 46., false, ABBLASEN, Wunsch::Tu(Befehl::AusbauHalt)));
            t.add_child(&z);
        } else if let Some((stufe, preis, tage)) = welt.ausbau() {
            t.add_child(&self.titel(if stufe == 1 { "In Stein" } else { "Dach für die Wache" }, 20, false));
            let mut z = self.zeile(9);
            z.add_child(&self.knopf(
                bild("knopf", "ausbau"),
                56.,
                s.will == Some(Vorsatz::Mauer),
                if stufe == 1 { "Du ersetzt die Palisade abschnittsweise durch eine Steinmauer." } else { "Mit Brettern baust du die Steinmauer zum überdachten Wehrgang aus." },
                Wunsch::Tu(Befehl::Ausbau),
            ));
            self.preisposten(&z, welt, preis.paare());
            z.add_child(&self.bild(bild("lage", "wartet"), 28., "Tage, bis alles fertig ist"));
            z.add_child(&self.zahl(&format!("{:.0}", tage.ceil()), 18, false, "Tage, bis alles fertig ist"));
            t.add_child(&z);
            t.add_child(&self.wirkt(&mauerwirkung(welt, stufe)));
        }
        let mut z = self.zeile(6);
        if b.fortschritt() < 1. {
            z.add_child(&self.knopf(bild("knopf", "zuerst"), 46., welt.zuerst == Some(b.id), "Dieses Stück zuerst", Wunsch::Tu(Befehl::Zuerst(b.id))));
        }
        if b.art == Art::Mauer && welt.tor_moeglich(b.ort).is_some() {
            z.add_child(&self.knopf(bild("bau", "tor"), 46., false, "Hier ein Tor", Wunsch::Tu(Befehl::Bau { art: Art::Tor, ort: b.ort, dreh: b.dreh })));
        }
        z.add_child(&self.luft());
        let baut = steht < alle && !welt.ring.zu;
        z.add_child(&self.knopf(
            bild("knopf", "mauer_weg"),
            46.,
            s.frage == Some(b.id),
            if baut { "Brich nur die unfertigen Abschnitte ab." } else { "Du reißt die ganze Mauer ab. Für einzelne Abschnitte nimm unten das rote Kreuz." },
            Wunsch::MauerWeg,
        ));
        t.add_child(&z);
        t
    }
    pub(super) fn bautafel(&self, welt: &Welt, id: u32, s: Stand2) -> Option<Gd<VBoxContainer>> {
        let b = welt.bau(id)?;
        if b.wehr.is_some() && !b.abriss() {
            return Some(self.wehrtafel(welt, b, s));
        }
        if b.kirche.is_some() && !b.abriss() {
            return Some(self.kirchentafel(welt, b, s));
        }
        let lage = welt.lage(id);
        let mut t = self.stapel(12);
        if b.art == Art::Burg {
            t.add_child(&self.erlassknopf());
        }
        let mut r = self.stapel(8);
        let mut z = self.zeile(7);
        let raeumen = b.abriss() && b.fortschritt() <= 0. && b.lager().summe() > 0;
        if b.abriss() {
            z.add_child(&self.bild(bild("knopf", "abriss"), 30., "Die Leute bringen das gerettete Material ins Lager."));
            z.add_child(&self.text(if raeumen { "Wird geräumt" } else { "Wird abgetragen" }, 18, false));
        } else if let Lage::Fehlt(w) | Lage::WartetBau(w) = lage {
            z.add_child(&self.bild(bild("lage", "wartet"), 30., texte::lage(lage)));
            z.add_child(&self.bild(ware(w), 34., &texte::ware(w)));
            z.add_child(&self.text("fehlt", 18, false));
            let hilft = if b.fertig() || welt.baustoff_fehlt(b) { rat::abhilfe(welt, w, 2).filter(|_| b.art != Art::Wachturm) } else { None };
            if let Some(h) = hilft {
                z.add_child(&self.luft());
                z.add_child(&self.hilfe(&h, 46.));
            }
        } else if let Some(l) = lagebild(lage) {
            let (wort, warum) = texte::brandlage(b).filter(|_| lage == Lage::Kaputt).unwrap_or((texte::lage_um(lage, welt.stunde()), texte::lage_warum(lage)));
            z.add_child(&self.bild(bild("lage", l), 30., warum));
            z.add_child(&self.text(wort, 18, false));
            let eimer = welt.dorf().filter(|m| m.guss()).count();
            if b.brand() > 0. && eimer > 0 {
                z.add_child(&self.luft());
                z.add_child(&self.bild(bild("knopf", "leute"), 30., "So viele laufen mit Eimern"));
                z.add_child(&self.zahl(&eimer.to_string(), 18, false, "So viele laufen mit Eimern"));
            }
        }
        if z.get_child_count() > 0 {
            r.add_child(&z);
        } else {
            z.free();
        }
        if !b.fertig() {
            if raeumen {
                r.add_child(&self.text("Noch abzuholen", 16, false));
            } else {
                let mut k = self.zeile(8);
                k.add_child(&self.balken(b.fortschritt(), 170., 14., WEISS));
                k.add_child(&self.zahl(&format!("{} %", bauprozent(b.fortschritt())), 16, false, if b.abriss() { "So viel steht noch" } else { "So viel steht schon" }));
                r.add_child(&k);
            }
            t.add_child(&self.kopf(baubild(b.art), &r));
            let mut k = self.zeile(8);
            if b.abriss() {
                if b.lager().summe() > 0 {
                    t.add_child(&self.lagerreihe(b.lager(), 4));
                }
                k.add_child(&self.knopf(bild("knopf", "zurueck"), 48., false, "Doch stehen lassen", Wunsch::Abriss(id)));
                t.add_child(&k);
                return Some(t);
            }
            if let Some((ort, _)) = welt.burgturm().filter(|x| b.art == Art::Burg && x.1 >= 1.) {
                let nach = welt.fremder_rauch().unwrap_or(ort);
                t.add_child(&self.satz("Der hölzerne Turm steht schon. Von oben sieht man über das ganze Tal hinaus.", 17, 290.));
                t.add_child(&self.wortknopf("Mit hinaufsehen", 260., Wunsch::Ausblick(ort, nach)));
            }
            let z = self.zeile(14);
            self.baustoffe(&z, welt, b, 34.);
            t.add_child(&z);
            if let Some(z) = self.meisterzeile(welt, Some(id), true) {
                t.add_child(&z);
            }
            if !regeln::bauen::anbauten::daneben(b.art).is_empty()
                && let Some(a) = self.anbaureihe(welt, b, s)
            {
                t.add_child(&a);
            }
            k.add_child(&self.knopf(bild("knopf", "zuerst"), 48., welt.zuerst == Some(id), "Diese Baustelle zuerst", Wunsch::Tu(Befehl::Zuerst(id))));
            // Nobody chose this place: it goes into the hand, and where it is put down it stays.
            if b.weicht() {
                k.add_child(&self.knopf(bild("knopf", "rechts"), 48., s.modus == Modus::Bau(b.art), "Lieber woanders hinstellen", rat::baue(b.art)));
            }
            k.add_child(&self.luft());
            k.add_child(&self.knopf(bild("knopf", "abriss"), 48., false, "Bau absagen und Holz retten", Wunsch::Abriss(id)));
            t.add_child(&k);
            return Some(t);
        }
        if b.art == Art::Kapelle {
            r.add_child(&self.satz(texte::wozu(b.art), 17, 290.));
        }
        // Who lives here and how they are, or who works here, or what could lean here.
        let mut familien = welt.haushalte.iter().filter(|h| if b.art == Art::Burg { h.haus.is_none() } else { h.haus == Some(id) }).peekable();
        let mut anbau = self.anbaureihe(welt, b, s);
        if b.art == Art::Wohnhaus {
            if let Some(f) = welt.hausfrage().filter(|f| f.haus == id) {
                r.add_child(&self.vergabe(welt, &f.paar));
            } else if let Some(h) = familien.next() {
                r.add_child(&self.haushalt(welt, h));
            } else {
                r.add_child(&self.ankommen(&warum::Ankunft::neu(welt)));
            }
        }
        if b.art.plan().haende > 0 {
            r.add_child(&self.haendereihe(welt, id, s.modus, 50.));
        }
        if b.art.lager() {
            let (n, platz) = (b.lager().summe(), b.raum());
            let mut z = self.zeile(8);
            // Without the shelf nobody knows what is counted here.
            z.add_child(&self.bild(bild("grund", "vollesregal"), 34., "Der Vorrat hier drin"));
            z.add_child(&self.messer(
                n as f32 / platz as f32,
                104.,
                13.,
                if n + 8 > platz { Color::from_rgb(1.6, 0.6, 0.45) } else { Color::from_rgb(1.1, 0.95, 0.6) },
                "Der Balken zeigt, wie voll das Lager ist. Ein weiteres Lager oder ein Keller schafft Platz.",
            ));
            z.add_child(&self.zahl(&format!("{n}/{platz}"), 17, false, "So viel liegt hier, so viel passt hinein"));
            r.add_child(&z);
        }
        // Whoever stacks more than the carters fetch puts the axe down.
        if let Some(w) = match b.art {
            Art::Holzfaeller => Some(Ware::Stamm),
            Art::Steinbruch => Some(Ware::Stein),
            _ => None,
        }
        .filter(|_| b.fertig())
        {
            let (n, platz) = (b.lager()[w], regeln::auskunft::STAPEL);
            let wort = "Ist der Hof voll, ruht die Arbeit, bis die Waren abgeholt werden.";
            let mut z = self.zeile(6);
            z.add_child(&self.bild(ware(w), 28., wort));
            z.add_child(&self.messer(
                (n as f32 / platz as f32).min(1.),
                100.,
                12.,
                if n >= platz { Color::from_rgb(1.6, 0.6, 0.45) } else { Color::from_rgb(1.1, 0.95, 0.6) },
                wort,
            ));
            z.add_child(&self.zahl(&format!("{n}/{platz}"), 17, false, wort));
            r.add_child(&z);
        }
        if r.get_child_count() == 0 {
            match anbau.take() {
                Some(a) => r.add_child(&a),
                None => r.add_child(&self.satz(texte::wozu(b.art), 17, 210.)),
            }
        }
        t.add_child(&self.kopf(baubild(b.art), &r));
        if let Some(x) = welt.bestohlen(id) {
            t.add_child(&self.tatort(welt, x));
        }
        if let Some((wer, beginn)) = b.lehre.filter(|x| welt.tag() < x.1 + 2) {
            let mut z = self.zeile(9);
            z.add_child(&self.bild(bild("grund", "lehrling"), 36., LEHRLING));
            if let Some(m) = welt.wer(wer) {
                z.add_child(&self.kopfknopf(m, 42., false, &m.name));
            }
            let n = welt.tag() - beginn;
            z.add_child(&self.balken((n as f32 + 0.5) / 2., 110., 12., Color::from_rgb(1.2, 1., 0.5)));
            z.add_child(&self.zahl(&format!("{}/2", n + 1), 17, false, "Nach der Einarbeitung läuft die Arbeit wieder im gewohnten Tempo."));
            t.add_child(&self.streifen(&z, false));
        }
        if b.art == Art::Burg {
            for x in welt.bitten.iter().filter(|x| matches!(x.stand, Stand::Offen | Stand::Versprochen)) {
                t.add_child(&self.bittsteller(welt, x));
            }
        }
        if b.art == Art::Burg {
            if let Some(r) = welt.leumund().vor_allem() {
                let mut z = self.zeile(8);
                z.add_child(&self.bild(bild("knopf", "klatsch"), 34., "Das kommt von dem, was du entschieden hast. Mit neuen Urteilen ändert es sich."));
                z.add_child(&self.satz(&format!("Die Leute sagen: Unser Burgherr ist {}.", texte::ruf(r)), 17, 250.));
                t.add_child(&self.streifen(&z, false));
            }
        }
        if b.art == Art::Burg && welt.rang >= regeln::wunsch::Rang::Marktflecken {
            t.add_child(&self.nachbarn(welt));
        }
        if b.art == Art::Burg && !b.zeltlager {
            self.vorhaben(welt, &mut t);
        }
        if b.art == Art::Gaestehaus && b.fertig() {
            self.kammern(welt, &mut t);
        }
        if b.art == Art::Taverne {
            if let Some(g) = welt.gehoertes() {
                t.add_child(&self.klatsch(welt, g, s.modus));
            }
        }
        if b.art == Art::Burg {
            let art = if b.zeltlager { Art::Burg } else { Art::BURG[(b.stufe as usize).min(3)] };
            if let Some(site) = welt.burgbaustelle().or_else(|| welt.bauten.iter().find(|x| x.art.burgteil())) {
                let mut z = self.zeile(9);
                z.add_child(&self.knopf(bild("bau", "burg"), 46., false, site.art.name(), Wunsch::Wahl(Wahl::Bau(site.id))));
                let neu = site.unberuehrt();
                z.add_child(&self.balken(site.fortschritt(), if neu { 140. } else { 190. }, 14., WEISS));
                z.add_child(&self.zahl(&format!("{} %", bauprozent(site.fortschritt())), 16, false, "So viel steht schon"));
                if neu {
                    z.add_child(&self.luft());
                    z.add_child(&self.knopf(bild("knopf", "zurueck"), 46., false, ABBLASEN, Wunsch::Abriss(site.id)));
                }
                t.add_child(&z);
            } else if welt.burg_naechstes().is_some() {
                t.add_child(&self.titel(&if b.zeltlager { "Platz für die Burg wählen".to_string() } else { format!("Ausbau: {}", art.name()) }, 20, false));
                let mut z = self.zeile(9);
                z.add_child(&self.bauknopf(welt, art, 52., s.will == Some(Vorsatz::Burg), if b.zeltlager { Wunsch::Modus(Modus::Bau(art)) } else { Wunsch::Tu(Befehl::Burg) }));
                self.preisposten(&z, welt, art.plan().preis.iter().copied());
                t.add_child(&z);
                t.add_child(&self.wirkt(&if b.zeltlager { burgfolgen() } else { burgwirkung(welt) }));
            } else if b.zeltlager {
                if welt.baustufe().is_none() {
                    t.add_child(&self.rangweg(welt, "Burg", regeln::wunsch::Rang::Hofdorf));
                } else if welt.bau_frei(Art::Burg) {
                    let mut z = self.zeile(8);
                    z.add_child(&self.bild(bild("bau", "wohnhaus"), 34., ""));
                    z.add_child(&self.satz("Zuerst braucht eine Familie ein Dach.", 17, 250.));
                    t.add_child(&z);
                } else {
                    t.add_child(&self.leuteweg(welt, Art::Burg));
                }
            }
            if b.stufe < 4 && !b.zeltlager {
                t.add_child(&self.burgweg(welt, b.stufe as usize));
            }
        }
        for h in familien {
            t.add_child(&self.haushalt(welt, h));
        }
        if let Some(a) = anbau {
            t.add_child(&a);
        }
        if b.art == Art::Wachturm {
            t.add_child(&self.wehr(welt, b, s.modus));
        }
        if b.art == Art::Marktplatz {
            let mut z = self.zeile(8);
            let heute = welt.tag() + (welt.stunde() >= 7. && welt.haendler.is_empty()) as u32;
            if let Some(tag) = (heute..heute + 2 * regeln::markt::SPANNE).find(|&t| welt.haendlertag(t)) {
                for g in welt.gaeste(tag) {
                    z.add_child(&self.medaillon(bild("gesicht", texte::gastbild(g)), 50., false, g.name(), Wunsch::Blatt(Some(Blatt::Markt))));
                }
                z.add_child(&self.zahl(&texte::in_tagen(tag - welt.tag()), 19, false, "Dann kommt der nächste Händler"));
            }
            z.add_child(&self.luft());
            z.add_child(&self.wortknopf("Zum Markt", 170., Wunsch::Blatt(Some(Blatt::Markt))));
            t.add_child(&z);
        }
        if let Some((_, ein, aus)) = b.rezept() {
            let mut z = self.zeile(9);
            for &(w, n) in ein {
                z.add_child(&self.posten(w, n, 36., false));
            }
            z.add_child(&self.text("→", 30, false));
            for &(w, n) in aus {
                z.add_child(&self.posten(w, n, 36., false));
            }
            t.add_child(&z);
        }
        if let Some(z) = self.schmiedet_fuer(welt, b) {
            t.add_child(&z);
        }
        // How long the tools last, and once they are nearly done what helps.
        if b.fertig() && b.art.abnutzung().is_some() {
            let mut z = self.geschirr(welt, b);
            let schmied = welt.bauten.iter().any(|x| x.art == Art::Schmiede && !x.waffen && welt.lage(x.id) == Lage::Arbeitet);
            if b.geschirr() < 0.35 && welt.erlaubt(Art::Schmiede) && welt.bestand(Ware::Werkzeug) == 0 && !schmied {
                if let Some(o) = self.bestellung(welt, Ware::Werkzeug) {
                    t.add_child(&z);
                    z = o;
                }
            }
            t.add_child(&z);
        }
        if b.art == Art::Weinberg {
            let lage = welt.land.weinlage(b.ort);
            let n = lage.ertrag().unwrap_or(0);
            let text = if b.reif > 0 {
                format!("Noch {} {} zu lesen.", b.reif, if b.reif == 1 { "Korb" } else { "Körbe" })
            } else if welt.im_jahr() >= regeln::wein::LESE && b.garben > 0 {
                "Die Lese ist vorbei.".into()
            } else {
                match b.wein.herbste {
                    0 => "Im ersten Herbst tragen die Reben noch nicht.".into(),
                    1 => "Im zweiten Herbst gibt es die erste kleine Lese.".into(),
                    _ => format!("In einem guten Jahr etwa {n} Fässer."),
                }
            };
            let mut z = self.zeile(8);
            z.add_child(&self.bild(ware(Ware::Wein), 32., ""));
            z.add_child(&self.messer(b.wuchs, 140., 15., Color::from_rgb(1.2, 1., 0.5), "So weit sind die Reben gewachsen."));
            let schnitt = b.wein.schnitt.count_ones();
            z.add_child(&self.zahl(&format!("{schnitt}/3"), 18, false, "So viele Reihen wurden im Frühjahr geschnitten."));
            t.add_child(&z);
            t.add_child(&self.satz(&text, 17, 290.));
            if !welt.kelter_nah(b) {
                t.add_child(&self.satz("Zur Lese im Oktober fehlt uns eine Kelter in der Nähe.", 17, 290.));
            } else if b.reif > 0 && welt.kelter_am(b).is_none() {
                t.add_child(&self.satz("Die Kelter nimmt gerade keine Trauben an.", 17, 290.));
            }
        }
        if b.art == Art::Kelter {
            let n = b.wein.trauben;
            if n > 0 {
                let text = if n == 1 { "Ein Korb Trauben wartet.".into() } else { format!("{n} Körbe Trauben warten.") };
                t.add_child(&self.satz(&text, 17, 290.));
            }
            let n = b.wein.most;
            if n > 0 {
                let text = if n == 1 { "Ein Fass reift bis März.".into() } else { format!("{n} Fässer reifen bis März.") };
                t.add_child(&self.satz(&text, 17, 290.));
            } else if b.wein.trauben == 0 {
                t.add_child(&self.satz("Im Oktober bringen die Leute die Trauben vom Hang.", 17, 290.));
            }
        }
        if matches!(b.art, Art::Acker | Art::Weide | Art::Hopfengarten) {
            let (w, wachstum, ernte) = match b.art {
                Art::Hopfengarten => (Ware::Hopfen, "Im September werden die Dolden gepflückt.", "So viel Hopfen hängt noch an den Stangen."),
                Art::Weide => (Ware::Wolle, "Der Balken zeigt, wie weit die Wolle nachgewachsen ist. Im Mai beginnt die Schur.", "So viel Wolle bringt die Schur noch."),
                _ => (Ware::Korn, "So weit ist das Korn", "Das Korn ist reif für die Ernte."),
            };
            let mut z = self.zeile(8);
            z.add_child(&self.bild(ware(w), 32., ""));
            z.add_child(&self.messer(b.wuchs, 160., 15., Color::from_rgb(1.2, 1., 0.5), wachstum));
            if b.reif > 0 {
                z.add_child(&self.zahl(&b.reif.to_string(), 20, false, ernte));
            } else if b.art == Art::Acker {
                let (wort, mehr) = match welt.saat_fuer(b) {
                    n if !b.besaet() && n > 0 => (format!("Saat {}", texte::in_tagen(n)), "Die Leute säen bis zum Frühsommer und im Herbst."),
                    _ if b.besaet() => (format!("{} {}", (welt.garben(b.ort)) as i32, texte::in_tagen(welt.ernte_in())), "Die nächste Ernte, wenn der Acker gut gepflegt wird"),
                    _ => (format!("bis {:.0}", welt.garben(b.ort)), "So viel trägt der Boden hier im Jahr"),
                };
                z.add_child(&self.zahl(&wort, 18, false, mehr));
            }
            t.add_child(&z);
            if b.art == Art::Hopfengarten {
                let bedarf = welt.hopfen_am_tag();
                let da = welt.gezaehlt(Ware::Hopfen)[0];
                let tage = if bedarf > 0. { (da as f32 / bedarf) as u32 } else { 0 };
                let wort = if bedarf == 0. {
                    "Zurzeit braut niemand.".into()
                } else if da == 0 {
                    "Kein Hopfen auf Vorrat.".into()
                } else if tage >= welt.bis_hopfenernte() {
                    "Reicht bis zur Ernte.".into()
                } else if tage == 0 {
                    "Reicht nur noch heute.".into()
                } else if tage == 1 {
                    "Reicht bis morgen.".into()
                } else {
                    format!("Reicht bis {}.", regeln::kalender::Datum::von(welt.tag() + tage).monatsname())
                };
                t.add_child(&self.zahl(&wort, 18, false, "So lange reicht der Hopfen, wenn der Brauer so weiterbraut."));
            }
        }
        if let Some(z) = self.bullenzeile(welt, id) {
            t.add_child(&z);
        }
        if b.lager().summe() > 0 && b.art != Art::Wachturm {
            t.add_child(&self.lagerreihe(b.lager(), 5));
        }
        let mut z = self.zeile(6);
        if b.art.plan().haende > 0 && b.art != Art::Wachturm {
            for (x, n, wort) in [
                (Betrieb::Steht, "steht", "Steht still"),
                (Betrieb::Bedarf, "genug", "Der Betrieb arbeitet, bis der Vorrat reicht."),
                (Betrieb::Immer, "arbeitet", "Arbeitet immer"),
            ] {
                z.add_child(&self.wahlknopf(bild("lage", n), 46., b.betrieb == x, wort, Wunsch::Tu(Befehl::Betrieb(id, x))));
            }
        }
        if b.art == Art::Schmiede {
            z.add_child(&self.spalt(8.));
            z.add_child(&self.wahlknopf(ware(Ware::Werkzeug), 46., !b.waffen, "Werkzeug schmieden", Wunsch::Tu(Befehl::Waffen(id, false))));
            z.add_child(&self.wahlknopf(ware(Ware::Waffen), 46., b.waffen, "Waffen schmieden", Wunsch::Tu(Befehl::Waffen(id, true))));
        }
        if matches!(b.art, Art::Holzfaeller | Art::Foerster) {
            let an = s.modus == Modus::Revier(id);
            z.add_child(&self.spalt(8.));
            z.add_child(&self.knopf(bild("knopf", "karte"), 46., an, "Woanders im Wald arbeiten", Wunsch::Modus(if an { Modus::Schau } else { Modus::Revier(id) })));
        }
        if b.art == Art::Kapelle && welt.versetzbare_kapelle() == Some(id) {
            z.add_child(&self.knopf(bild("knopf", "rechts"), 46., s.modus == Modus::Bau(b.art), "Kapelle versetzen und am neuen Platz wieder aufbauen", rat::baue(b.art)));
        }
        if b.art != Art::Burg {
            z.add_child(&self.luft());
            if welt.wird_abgerissen(id) {
                z.add_child(&self.knopf(bild("knopf", "zurueck"), 46., false, "Doch stehen lassen", Wunsch::Abriss(id)));
            } else {
                z.add_child(&self.knopf(bild("knopf", "abriss"), 46., s.frage == Some(id), "Dieses Haus abreißen", Wunsch::Abriss(id)));
            }
            // Above the buttons: the hammer stays under the mouse for the second click.
            if s.frage == Some(id) {
                t.add_child(&self.verlust(welt, id, false));
            }
            t.add_child(&z);
        } else {
            z.free();
        }
        Some(t)
    }
    /// What tearing down costs and gives: heads that lose their roof, hands that lose their work, goods that come back.
    pub(super) fn verlust(&self, welt: &Welt, id: u32, hell: bool) -> Gd<HBoxContainer> {
        let f = welt.abriss_folgen(id);
        let mut z = self.zeile(12);
        for (n, ordner, name, was) in [
            (f.leute, "knopf", "leute", "So viele Menschen verlieren ihr Zuhause."),
            (f.haende, "lage", "keinehand", "So viele Menschen verlieren ihren Arbeitsplatz."),
            (f.anbauten, "knopf", "bauen", "Das fällt mit"),
        ] {
            if n > 0 {
                let mut k = self.zeile(3);
                k.add_child(&self.bild(bild(ordner, name), 30., was));
                k.add_child(&self.zahl(&format!("−{n}"), 19, hell, was));
                z.add_child(&k);
            }
        }
        for (w, n) in f.zurueck.paare() {
            z.add_child(&self.posten_still(w, format!("+{n}"), 28., hell));
        }
        z
    }
    /// Spears in the rack for the guards of a tower, and where the guards stand.
    pub(super) fn wehr(&self, welt: &Welt, b: &regeln::bauen::Bau, modus: Modus) -> Gd<VBoxContainer> {
        let mut s = self.stapel(8);
        let mut z = self.zeile(8);
        let (da, soll) = (b.lager()[Ware::Waffen].min(b.art.plan().haende as u16), b.art.plan().haende);
        let p = self.posten_still(Ware::Waffen, format!("{da}/{soll}"), 38., false);
        self.sag(&p.clone().upcast(), "Die Wachen im Turm brauchen Spieße. Ohne Waffen müssen sie mit bloßen Händen kämpfen.");
        let bar = welt.unbewaffnet(b) > 0;
        if bar {
            knapp(&p);
        }
        z.add_child(&p);
        // No more than are missing here.
        let fehlt = welt.unbewaffnet(b);
        let bestellt = welt.bestellt[Ware::Waffen as usize];
        let weg = rat::auf_dem_weg(welt).min(fehlt);
        let kommt = (weg + bestellt).min(fehlt);
        if kommt > 0 {
            let wort = match welt.bringt_wann(Ware::Waffen) {
                _ if weg > 0 => format!("Die Wache kann noch {weg} Stück aus dem Vorrat oder aus Lieferungen bekommen."),
                Some((tag, _)) => format!("Der Händler kann {} bis zu {kommt} Spieße für den Turm mitbringen.", texte::in_tagen(tag.saturating_sub(welt.tag()))),
                None => format!("{kommt} fehlen noch"),
            };
            let mut k = self.zeile(3);
            let mut l = self.zahl(&format!("+{kommt}"), 20, false, &wort);
            l.add_theme_color_override("font_color", GUT);
            k.add_child(&l);
            k.add_child(&self.bild(bild("knopf", if weg > 0 { "schuh" } else { "markt" }), 28., &wort));
            z.add_child(&k);
        }
        z.add_child(&self.luft());
        let ids: Vec<u32> = welt.leute.iter().filter(|m| m.arbeit == Some(b.id)).map(|m| m.id).collect();
        let alle = ids.clone();
        if welt.leute.iter().any(|m| m.arbeit == Some(b.id) && m.posten.is_some()) {
            z.add_child(&self.knopf(bild("knopf", "zurueck"), 46., false, "Zurück auf die Runde", Wunsch::Tu(Befehl::Wache(ids, None))));
        }
        // Twice the weapons: a spear and a shirt of mail each.
        let ruestung = (b.lager()[Ware::Waffen] as usize).saturating_sub(alle.len()).min(alle.len());
        let geht = b.waffen || welt.bauten.iter().any(|x| x.art == Art::Schmiede && x.fertig());
        if !geht {
            let mut k = self.knopf(bild("knopf", "helm"), 46., false, "Für Rüstungen brauchst du eine Schmiede.", Wunsch::Rat);
            k.set_disabled(true);
            k.set_modulate(Color::from_rgba(1., 1., 1., 0.45));
            z.add_child(&k);
        } else {
            let text = format!("Die Rüstung braucht zusätzliches Eisen. Bisher tragen {ruestung} von {} Wachen eine Rüstung.", alle.len());
            if b.waffen || ruestung > 0 {
                let mut l = self.text(&format!("{ruestung}/{}", alle.len()), 18, false);
                l.set_v_size_flags(SizeFlags::SHRINK_CENTER);
                z.add_child(&l);
            }
            z.add_child(&self.knopf(bild("knopf", "helm"), 46., b.waffen, &text, Wunsch::Tu(Befehl::Waffen(b.id, !b.waffen))));
        }
        let an = modus == Modus::Posten(b.id);
        z.add_child(&self.knopf(
            bild("knopf", "wache"),
            46.,
            an,
            "Klick auf die Stelle, an der die Wache stehen soll.",
            Wunsch::Modus(if an { Modus::Schau } else { Modus::Posten(b.id) }),
        ));
        s.add_child(&z);
        let n = welt.spiesse_fehlen();
        if bar && n > 0 || bestellt > 0 {
            if let Some(o) = self.bestellung(welt, Ware::Waffen) {
                s.add_child(&self.streifen(&o, bar));
            }
            if let Some(x) = welt.bauten.iter().find(|x| x.art == Art::Schmiede && x.fertig()) {
                let mut z = self.zeile(8);
                z.add_child(&self.knopf(bild("bau", "schmiede"), 46., x.waffen, "Der Schmied macht Waffen", Wunsch::Tu(Befehl::Waffen(x.id, !x.waffen))));
                for w in [Ware::Eisen, Ware::Brennholz] {
                    let p = self.posten(w, welt.gezaehlt(w)[0], 28., false);
                    if welt.gezaehlt(w)[0] == 0 {
                        knapp(&p);
                    }
                    z.add_child(&p);
                }
                s.add_child(&z);
            }
        }
        s
    }
    /// The bull of this pasture: his mood, his calves and what they have brought.
    fn bullenzeile(&self, welt: &Welt, id: u32) -> Option<Gd<PanelContainer>> {
        use regeln::bulle::{Lage, NAMEN, REIF};
        let b = welt.vieh.bulle.as_ref().filter(|b| b.weide == id)?;
        let mut z = self.zeile(9);
        let name = NAMEN[b.name as usize % NAMEN.len()];
        let [x, y] = b.gang.ort;
        z.add_child(&self.medaillon(bild("gesicht", "bulle"), 56., false, &format!("Klick hier, um zu {name} zu springen."), Wunsch::Zeig([x, y])));
        let allein = welt.haende(id) == 0;
        let los = b.lage == Lage::Los;
        let sagt = if los {
            "Der Bulle ist ausgebrochen. Du kannst ihn einfangen lassen."
        } else if allein {
            "Ohne Hirten wird der Bulle fünfmal so schnell unruhig."
        } else {
            "Wenn der Balken leer ist, läuft der Bulle weg."
        };
        let laune = if los { 0. } else { 1. - b.unruhe.clamp(0., 1.) };
        z.add_child(&self.messer(laune.max(0.03), 96., 13., if laune < 0.3 { Color::from_rgb(1.7, 0.45, 0.4) } else { Color::from_rgb(1.2, 1., 0.5) }, sagt));
        if allein {
            z.add_child(&self.bild(bild("lage", "keinehand"), 30., sagt));
            let mut l = self.zahl(&format!("×{}", regeln::bulle::ALLEIN), 18, false, sagt);
            l.add_theme_color_override("font_color", SCHLECHT);
            z.add_child(&l);
        }
        let gross = welt.vieh.kaelber.iter().filter(|k| welt.tag() >= k.tag + REIF).count();
        z.add_child(&self.bild(bild("gesicht", "kalb"), 40., "Die Kühe der Bauernhöfe können bis zu drei Kälber auf der Weide haben."));
        z.add_child(&self.zahl(&format!("{}/3", welt.vieh.kaelber.len()), 19, false, &format!("Groß genug für den Händler: {gross}")));
        z.add_child(&self.bild(bild("ware", "taler"), 26., "Für Kälber bekommen"));
        z.add_child(&self.zahl(&format!("+{}", welt.vieh.verdient), 19, false, "Für Kälber bekommen"));
        Some(self.streifen(&z, los))
    }
    /// The place, how it goes there, and at the right who works there.
    pub(super) fn betriebszeile(&self, welt: &Welt, b: &regeln::bauen::Bau) -> Gd<PanelContainer> {
        let mut r = self.rahmen("sprechblase", 9.);
        let breit = (BLATTBREITE - ROLLBALKEN - BOGENLUFT as f32) / 2.;
        r.set_custom_minimum_size(Vector2::new(breit, 0.));
        let mut z = self.zeile(10);
        z.add_child(&self.knopf(baubild(b.art), 58., false, "Zum Haus", Wunsch::Wahl(Wahl::Bau(b.id))));
        let haende = b.art.plan().haende as f32;
        let platz = breit - 36. - 58. - 30. - haende * 52. + 6.;
        let mut n = self.stapel(2);
        n.set_custom_minimum_size(Vector2::new(platz, 0.));
        n.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        n.add_child(&self.passend(self.titel(b.art.name(), 20, false), platz));
        let lage = welt.lage(b.id);
        let mut k = self.zeile(5);
        // What grows by itself has no bench: there the sheaf says how far it is.
        let (zeichen, wort) = match lage {
            Lage::KeineHand => (bild("lage", "keinehand"), "Niemand da"),
            Lage::Waechst if b.art == Art::Weide => (ware(Ware::Wolle), "Weidet"),
            Lage::Waechst | Lage::Ruht | Lage::Bewohnt => (ware(Ware::Korn), if b.wuchs > 0.05 { "Wächst" } else { "Ruht" }),
            l => (lagebild(l).and_then(|n| bild("lage", n)), texte::lage_um(l, welt.stunde())),
        };
        let (wort, warum) = texte::brandlage(b).filter(|_| lage == Lage::Kaputt).unwrap_or((wort, texte::lage_warum(lage)));
        k.add_child(&self.bild(zeichen, 24., if warum.is_empty() { wort } else { warum }));
        k.add_child(&self.passend(self.text(wort, 16, false), platz - 29.));
        n.add_child(&k);
        z.add_child(&n);
        z.add_child(&self.luft());
        z.add_child(&self.haendereihe(welt, b.id, Modus::Schau, 46.));
        r.add_child(&z);
        r
    }
}
