//! A person: how they are, what they tell, what the neighbours say.
use super::*;

pub(super) const LEHRLING: &str = "Die Wache ist noch in der Ausbildung und trifft seltener.";
pub(super) fn klatschstempel(welt: &Welt, h: &mut impl std::hash::Hasher) {
    if let Some(v) = &welt.vorfall {
        (v.id, v.stand as u8, v.punkte, (0..3).map(|k| welt.wahl_moeglich(k)).collect::<Vec<_>>()).hash(h);
    }
    welt.meister_wartet().for_each(|x| (x.mensch, x.art as u8).hash(h));
    rat::griffe(welt).hash(h);
    for x in welt.bitten.iter().filter(|x| x.still && x.stand == regeln::wunsch::Stand::Versprochen) {
        (x.id, x.besorgt, welt.bitte_menge(x)).hash(h);
    }
    for g in welt.gelegenheiten() {
        if g.was == regeln::handelsfrage::SCHULD {
            g.namen.hash(h);
            welt.steuer.fall.map(|id| welt.pfaendbar(id)).hash(h);
        }
        (g.id, (0..g.wege.len() as u8).map(|k| welt.weg_moeglich(g, k)).collect::<Vec<_>>(), g.rest().map(|r| (12. * r.0 / r.1) as u8)).hash(h);
    }
    botentafel::stempel(welt, h);
    let Some(g) = welt.gehoertes() else { return };
    (g.mensch, g.tag, welt.runde_moeglich()).hash(h);
    let wachen = || welt.dorf().filter(|m| welt.ist_wache(m));
    (welt.vorsorge.map(|v| v as u8), welt.vorsorge_moeglich(), welt.vorhaben.is_some(), wachen().count(), wachen().any(|m| m.posten.is_some())).hash(h);
    match g.was {
        regeln::nacht::Klatsch::Ader(i) => welt.adern[i as usize].auftrag.hash(h),
        regeln::nacht::Klatsch::Markt(_, w, _) => welt.steuer.gesperrt[w as usize].hash(h),
        _ => {}
    }
}
/// So long an answer stands there, in seconds of the village.
const ANTWORT: f64 = 25.;
/// Whether this news tells how the story of somebody by this name ended.
pub(super) fn geht_um(w: &Was, name: &str) -> bool {
    matches!(w, Was::Ausgang(_, n, _) | Was::Beschluss(_, n, _) if n.split('|').any(|n| n == name))
}
pub(super) fn letztes_wort<'a>(welt: &'a Welt, m: &regeln::leute::Mensch) -> Option<&'a regeln::welt::Meldung> {
    welt.meldungen.iter().rev().take_while(|x| welt.zeit - x.zeit < ANTWORT).find(|x| geht_um(&x.was, &m.name))
}
impl Werk {
    /// What was stolen last night and why it was so easy; each reason is the way to its cure.
    pub(super) fn tatort(&self, welt: &Welt, x: &regeln::welt::Tat) -> Gd<PanelContainer> {
        let mut z = self.zeile(8);
        z.add_child(&self.bild(bild("gesicht", "dieb"), 46., "Hier war letzte Nacht ein Dieb."));
        let p = self.posten(x.ware, format!("−{}", x.menge), 34., false);
        rot(&p);
        z.add_child(&p);
        z.add_child(&self.luft());
        let hell = |a: Art| Wunsch::Modus(Modus::Bau(if welt.erlaubt(a) { a } else { Art::Wohnhaus }));
        let wachen: Vec<u32> = welt.dorf().filter(|m| welt.ist_wache(m)).map(|m| m.id).collect();
        if x.warum.voll {
            z.add_child(&self.knopf(bild("grund", "vollesregal"), 46., false, texte::VOLL, hell(Art::Lager)));
        }
        if x.warum.dunkel {
            z.add_child(&self.knopf(bild("grund", "dunkel"), 46., false, texte::DUNKEL, hell(Art::Wachturm)));
        }
        if x.warum.unbewacht {
            let (tu, wort) = match welt.bau(x.bau).filter(|_| !wachen.is_empty()) {
                Some(b) => (Wunsch::Tu(Befehl::Wache(wachen, Some(b.tuer()))), format!("{} Klick stellt sie hierher.", texte::UNBEWACHT)),
                None => (hell(Art::Wachturm), texte::UNBEWACHT.to_string()),
            };
            z.add_child(&self.knopf(bild("grund", "unbewacht"), 46., false, &wort, tu));
        }
        self.streifen(&z, true)
    }
    /// Two families want the one house: whoever is chosen moves in, the others may have to wait.
    pub(super) fn vergabe(&self, welt: &Welt, familien: &[u32]) -> Gd<VBoxContainer> {
        let mut s = self.stapel(8);
        for h in familien.iter().filter_map(|&h| welt.haushalt(h)) {
            let mut z = self.zeile(6);
            for m in welt.leute.iter().filter(|m| m.haushalt == h.id && m.tot().is_none()).take(5) {
                z.add_child(&self.bild(gesicht(m), 38., &m.name));
            }
            s.add_child(&z);
            let mut b = self.wortknopf(&format!("Das Haus bekommt Familie {}", h.name), 290., Wunsch::Tu(Befehl::Vergib(h.id)));
            self.sag(&b.clone().upcast(), "Diese Familie zieht hier ein. Ist kein zweites Haus frei, bleibt die andere verärgert im Zelt.");
            b.set_h_size_flags(SizeFlags::SHRINK_BEGIN);
            s.add_child(&b);
        }
        s
    }
    pub(super) fn zeltfamilie(&self, welt: &Welt, id: u32) -> Gd<VBoxContainer> {
        let mut s = self.stapel(8);
        for m in welt.dorf().filter(|m| m.haushalt == id && m.tot().is_none()) {
            let mut z = self.zeile(8);
            z.add_child(&self.medaillon(gesicht(m), 40., false, &m.name, Wunsch::Wahl(Wahl::Mensch(m.id))));
            z.add_child(&self.text(&m.name, 18, false));
            s.add_child(&z);
        }
        s.add_child(&self.wortknopf("Wohnhaus bauen", 225., Wunsch::Modus(Modus::Bau(Art::Wohnhaus))));
        s
    }
    pub(super) fn menschentafel(&self, welt: &Welt, id: u32, s: Stand2) -> Option<Gd<VBoxContainer>> {
        let m = welt.wer(id)?;
        let mut t = self.stapel(11);
        let mut r = self.stapel(8);
        let mut z = self.zeile(8);
        let arbeit = m.arbeit.and_then(|a| welt.bau(a));
        let wort = match (m.rolle, arbeit) {
            (Rolle::Dorf, Some(b)) => {
                z.add_child(&self.knopf(baubild(b.art), 44., false, "Zum Arbeitsplatz", Wunsch::Wahl(Wahl::Bau(b.id))));
                b.art.name()
            }
            (Rolle::Dorf, None) if m.wer == regeln::leute::Wer::Kind => "Kind",
            (Rolle::Dorf, None) => "Baut und trägt",
            (Rolle::Haendler(h), _) => {
                if welt.haendler.iter().any(|x| x.id == h && x.gast == regeln::markt::Gast::Tuchhaendlerin) {
                    "Händlerin"
                } else {
                    "Händler"
                }
            }
            (Rolle::Raeuber(b), _) => {
                if welt.banden.iter().any(|x| x.id == b && x.dieb) {
                    "Beruflich unterwegs"
                } else {
                    "Räuber"
                }
            }
            (Rolle::Fremder, _) if m.gesicht == regeln::bulle::KOPF => "Viehhändler",
            (Rolle::Fremder, _) if welt.ist_meister(m.id) => {
                if m.wer == regeln::leute::Wer::Frau {
                    "Baumeisterin"
                } else {
                    "Baumeister"
                }
            }
            (Rolle::Fremder, _) => "Nicht von hier",
            (Rolle::Nachbar(h), _) => welt.herrschaft(h).map_or("Nicht von hier", |h| h.name.as_str()),
        };
        z.add_child(&self.text(wort, 18, false));
        // Mood works: whoever is content gets more done.
        let lust = ((welt.arbeitslust(m) - 1.) * 100.).round() as i32;
        // On a tower mood makes no difference.
        if arbeit.is_some_and(|b| b.art != Art::Wachturm) && m.rolle == Rolle::Dorf && lust != 0 {
            let mut l = self.text(&if lust > 0 { format!("+{lust} %") } else { format!("−{} %", -lust) }, 16, false);
            l.add_theme_color_override("font_color", if lust > 0 { GUT } else { SCHLECHT });
            self.sag(
                &l.clone().upcast(),
                if lust > 0 { "Schafft mehr am Tag, weil daheim die Stimmung gut ist" } else { "Schafft weniger am Tag, weil daheim die Stimmung schlecht ist" },
            );
            z.add_child(&l);
        }
        r.add_child(&z);
        if let Some(b) = texte::beiname(m.siege, m.id).filter(|_| m.rolle == Rolle::Dorf) {
            r.add_child(&self.satz(b, 15, 230.));
        }
        let heim = welt.haushalt(m.haushalt).filter(|_| m.rolle == Rolle::Dorf);
        let mut z = self.zeile(8);
        if let Some((w, n)) = m.traegt() {
            z.add_child(&self.posten(w, n, 32., false));
        }
        if m.krank() {
            z.add_child(&self.bild(bild("grund", "krank"), 34., "Bei Krankheit helfen Essen und Wärme."));
        }
        if let Some(k) = heim.and_then(|h| h.kind.as_ref()).filter(|_| welt.traegt_kind(m)) {
            z.add_child(&self.bild(bild("grund", "wiege"), 34., &format!("{} schläft auf dem Rücken. Bitte leise.", k.name)));
        }
        if welt.liegt_im_sterben(m) {
            z.add_child(&self.bild(bild("grund", "trauer"), 34., "Diese Person ist alt und müde."));
        }
        if heim.is_some_and(|h| h.trauer() > 0.1) {
            z.add_child(&self.bild(bild("grund", "trauer"), 34., "Die Trauer dauert ein paar Tage."));
        }
        if arbeit.and_then(|b| b.lehre).is_some_and(|l| l.0 == id && welt.tag() < l.1 + 2) {
            z.add_child(&self.bild(bild("grund", "lehrling"), 34., LEHRLING));
        }
        if arbeit.is_some_and(|b| b.art == Art::Wachturm) {
            let hat = welt.bewaffnet(m);
            let mut p = self.bild(
                ware(Ware::Waffen),
                34.,
                if hat { "Diese Wache ist mit einem Spieß ausgerüstet." } else { "Der Wache fehlt ein Spieß. Schau am Turm nach der Lieferung." },
            );
            if !hat {
                p.set_self_modulate(Color::from_rgba(1., 1., 1., 0.55));
                fehlzeichen(&p.clone().upcast(), 34.);
            }
            z.add_child(&p);
            let fest = welt.geruestet(m);
            let mut p = self.bild(bild("knopf", "helm"), 34., if fest { "Trägt Helm und Kettenhemd" } else { "Diese Wache hat keine Rüstung. Am Turm kannst du eine bestellen." });
            if !fest {
                p.set_self_modulate(Color::from_rgba(1., 1., 1., 0.35));
            }
            z.add_child(&p);
            let wort = "Die Wache trifft mit jeder Übung am Turm besser.";
            z.add_child(&self.bild(bild("knopf", "wache"), 34., wort));
            z.add_child(&self.zahl(&format!("{}/{}", m.geuebt, regeln::truppe::GEUEBT), 18, false, wort));
        }
        if z.get_child_count() > 0 {
            r.add_child(&z);
        } else {
            z.free();
        }
        t.add_child(&self.kopf(gesicht(m), &r));
        for ((ordner, name), wort) in crate::kopfzeichen::erklaerung(welt, m) {
            let mut zeile = self.zeile(8);
            if !name.is_empty() {
                zeile.add_child(&self.bild(bild(ordner, &name), 30., ""));
            }
            zeile.add_child(&self.satz(&wort, 17, 246.));
            t.add_child(&zeile);
        }
        if let Some(z) = welt.baumeister.da.as_ref().filter(|g| g.mensch == id).and_then(|_| self.meisterzeile(welt, None, false)) {
            t.add_child(&z);
        }
        if let Some(v) = &welt.vorfall {
            if let Some(b) = self.geschichte(welt, v, id) {
                t.add_child(&b);
                return Some(t);
            }
        }
        if let Some(b) = self.botenfrage(welt, id) {
            t.add_child(&b);
            return Some(t);
        }
        if let Some(g) = welt.gelegenheit_von(id) {
            t.add_child(&self.frage(welt, g, id));
            // One can still trade with a dealer who has a question.
            if matches!(m.rolle, Rolle::Haendler(_)) {
                t.add_child(&self.wortknopf("Handeln", 260., Wunsch::Blatt(Some(Blatt::Markt))));
            }
            return Some(t);
        }
        if let Some(f) = welt.hausfrage().filter(|f| f.paar.contains(&m.haushalt) && m.rolle == Rolle::Dorf) {
            t.add_child(&self.satz(texte::hauswunsch(m.id), 17, 290.));
            t.add_child(&self.vergabe(welt, &f.paar));
            return Some(t);
        }
        // At the fire one asks the lord himself, not the castle.
        if let Some(x) = welt.bitten.iter().find(|x| x.mensch == id && x.stand == regeln::wunsch::Stand::Offen) {
            t.add_child(&self.bittsteller(welt, x));
            return Some(t);
        }
        if let Some(x) = welt.bitten.iter().find(|x| x.mensch == id && x.still && x.stand == regeln::wunsch::Stand::Versprochen) {
            t.add_child(&self.bittsteller(welt, x));
        }
        if let Some(x) = welt.meister_wartet().find(|x| x.mensch == id) {
            let mut r = self.rahmen("sprechblase", 11.);
            let mut s = self.stapel(8);
            s.add_child(&self.satz(texte::meister(x.art), 17, 262.));
            let a = texte::grundlage(welt, x.art);
            let mut z = self.zeile(10);
            z.add_child(&self.bauknopf(welt, a, 66., false, rat::baue(a)));
            z.add_child(&self.text(a.name(), 20, false));
            s.add_child(&z);
            r.add_child(&s);
            t.add_child(&r);
            return Some(t);
        }
        if let Some(g) = welt.gehoertes().filter(|g| g.mensch == id) {
            t.add_child(&self.klatsch(welt, g, s.modus));
            return Some(t);
        }
        if let Rolle::Haendler(_) = m.rolle {
            if let Some(h) = welt.haendler.iter().find(|h| m.rolle == Rolle::Haendler(h.id)) {
                t.add_child(&self.satz(texte::haendler(h.gast, welt.tag()), 17, 290.));
                // What lies on his wagon, each with a word on what it is good for.
                let mut z = self.zeile(9);
                for &(w, _) in h.gast.bringt().iter().filter(|x| h.wagen[x.0] > 0) {
                    z.add_child(&self.posten(w, h.wagen[w], 32., false));
                }
                t.add_child(&z);
            }
            t.add_child(&self.wortknopf("Zum Markt", 260., Wunsch::Blatt(Some(Blatt::Markt))));
            return Some(t);
        }
        if let Some(z) = self.diebestafel(welt, m) {
            t.add_child(&self.satz(&texte::denkt(welt, m, s.regen), 17, 290.));
            t.add_child(&z);
            return Some(t);
        }
        if let Rolle::Raeuber(b) = m.rolle
            && m.gegner.is_none()
            && let Some(x) = self.beutetafel(welt, b)
        {
            t.add_child(&self.satz(&texte::denkt(welt, m, s.regen), 17, 290.));
            t.add_child(&x);
            return Some(t);
        }
        // Who fights has no time for the weather.
        if welt.alarm() && welt.ist_wache(m) || m.wund() > 0 || m.gegner.is_some() {
            let mut z = self.zeile(9);
            z.add_child(&self.bild(
                bild("grund", if m.wund() > 0 { "krank" } else { "sicher" }),
                34.,
                if m.wund() > 0 { "Die Verwundung braucht einen Tag Bettruhe." } else { "So viel geht noch" },
            ));
            z.add_child(&self.balken(m.leben().max(0.), 150., 15., if m.leben() < 0.45 { KNAPP } else { WEISS }));
            if let Some(g) = m.gegner.or(m.ziel).and_then(|g| welt.wer(g)) {
                z.add_child(&self.bild(bild("gesicht", "raeuber"), 38., "Der Gegner"));
                z.add_child(&self.balken(g.leben().max(0.), 60., 11., KNAPP));
            }
            t.add_child(&z);
            if m.wund() == 0 {
                t.add_child(&self.satz(texte::im_kampf(m.id), 17, 290.));
                return Some(t);
            }
        }
        match self.nachwort(welt, m).or_else(|| self.griffwort(welt, id)) {
            Some(z) => t.add_child(&z),
            None => t.add_child(&self.satz(&texte::denkt(welt, m, s.regen), 17, 290.)),
        }
        if let Rolle::Nachbar(nr) = m.rolle
            && let Some(h) = welt.herrschaft(nr)
            && let Some(b) = h.dorf.bauten.first()
        {
            let mut z = self.zeile(8);
            z.add_child(&self.knopf(wappen::schild(wappen::von(&h.wappen), 56.), 56., false, &format!("Mehr über {}", h.name), Wunsch::Wahl(Wahl::Nachbar(b.id))));
            t.add_child(&z);
        }
        if let Some(h) = heim {
            let mut z = self.zeile(8);
            if let Some(b) = h.haus {
                z.add_child(&self.knopf(bild("bau", "wohnhaus"), 44., false, "Nach Hause", Wunsch::Wahl(Wahl::Bau(b))));
            }
            let mut k = self.familienkopf(h);
            k.set_h_size_flags(SizeFlags::EXPAND_FILL);
            z.add_child(&k);
            t.add_child(&z);
            t.add_child(&self.gruende(h));
            if let Some(z) = self.von_neulich(welt, h.id) {
                t.add_child(&z);
            }
        }
        if m.tauglich() && m.rolle == Rolle::Dorf {
            let mut z = self.zeile(6);
            let an = s.modus == Modus::Versetzen(id);
            z.add_child(&self.knopf(
                bild("knopf", "leute"),
                48.,
                an,
                "Klick auf das Gebäude für den neuen Arbeitsplatz. Du kannst es auch direkt rechts anklicken.",
                Wunsch::Modus(if an { Modus::Schau } else { Modus::Versetzen(id) }),
            ));
            if m.arbeit.is_some() {
                z.add_child(&self.knopf(
                    bild("lage", "steht"),
                    48.,
                    false,
                    "Gib die Person für Bauarbeiten und Transporte frei.",
                    Wunsch::Tu(Befehl::Umsetzen { mensch: id, bau: None }),
                ));
            }
            if m.posten.is_some() && welt.ist_wache(m) {
                z.add_child(&self.knopf(bild("knopf", "zurueck"), 48., false, "Zurück auf die Runde", Wunsch::Tu(Befehl::Wache(vec![id], None))));
            }
            t.add_child(&z);
        }
        Some(t)
    }
    /// Something worth doing right now, and the button that does it.
    fn griffwort(&self, welt: &Welt, id: u32) -> Option<Gd<PanelContainer>> {
        let h = rat::griffe(welt).into_iter().find(|h| h.wer == id)?;
        let (wort, knopf) = texte::handgriff(welt, &h);
        let mut r = self.rahmen("sprechblase", 11.);
        let mut t = self.stapel(8);
        t.add_child(&self.satz(&wort, 17, 262.));
        let mut z = self.zeile(8);
        z.add_child(&self.wortknopf(knopf, 186., Wunsch::Tu(h.befehl())));
        for (ordner, name) in rat::griffzeichen(welt, &h) {
            z.add_child(&self.bild(bild(ordner, &name), 32., ""));
        }
        t.add_child(&z);
        r.add_child(&t);
        Some(r)
    }
    /// What came of it, right where one has just decided.
    fn nachwort(&self, welt: &Welt, m: &regeln::leute::Mensch) -> Option<Gd<PanelContainer>> {
        let (ordner, name, wort, _) = texte::meldung_hier(letztes_wort(welt, m)?, welt)?;
        let mut r = self.rahmen("sprechblase", 11.);
        let mut z = self.zeile(10);
        z.add_child(&self.bild(bild(ordner, &name), 40., ""));
        let mut l = self.satz(&wort, 18, 212.);
        l.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        z.add_child(&l);
        r.add_child(&z);
        Some(r)
    }
    /// What this one has on their mind, and the answers with what they cost.
    pub(super) fn geschichte(&self, welt: &Welt, v: &regeln::vorfall::Vorfall, id: u32) -> Option<Gd<PanelContainer>> {
        use regeln::vorfall::{Sache, Stand as S};
        let zweiter = v.zweiter == Some(id);
        let kind = v.was == Sache::Verlaufen && zweiter && v.stand != S::Heim;
        if v.mensch != id && !zweiter || !kind && v.stand != S::Offen && (v.was != Sache::Wette || v.stand != S::Laeuft) {
            return None;
        }
        let mut r = self.rahmen("sprechblase", 11.);
        let mut t = self.stapel(8);
        t.add_child(&self.satz(&texte::erzaehlt(welt, v, zweiter), 17, 262.));
        if v.stand == S::Laeuft && !kind {
            // The bet is on: who is ahead?
            for (k, m) in [Some(v.mensch), v.zweiter].into_iter().flatten().enumerate() {
                let Some(m) = welt.wer(m) else { continue };
                let mut z = self.zeile(8);
                z.add_child(&self.kopfknopf(m, 46., false, &m.name));
                let mut l = self.text(&m.name, 17, false);
                l.set_custom_minimum_size(Vector2::new(120., 0.));
                z.add_child(&l);
                z.add_child(&self.text(&v.punkte[k].to_string(), 24, false));
                if v.wahl == Some(k as u8) {
                    z.add_child(&self.bild(bild("ware", "taler"), 28., "Darauf hast du gesetzt"));
                }
                t.add_child(&z);
            }
            r.add_child(&t);
            return Some(r);
        }
        // Nothing to decide: one only listens, and they go on by themselves.
        if v.was.von_allein() && !kind {
            r.add_child(&t);
            return Some(r);
        }
        for (k, wort) in texte::antworten(welt, v, zweiter) {
            let mut z = self.zeile(8);
            let mut b = self.wortknopf(&wort, 186., Wunsch::Tu(Befehl::Entscheide(k)));
            b.set_disabled(!welt.wahl_moeglich(k));
            z.add_child(&b);
            // Who begins earlier tomorrow, and at what.
            if v.was == Sache::Morgenplan {
                let was = format!("Fangen morgen früh über eine Stunde eher an: {}", ["alle im Wald", "alle, die Essen holen", "alle auf dem Bau"][k as usize % 3]);
                for (o, n) in [("zeit", "sonnenuhr"), [("ware", "stamm"), ("ware", "fisch"), ("knopf", "bauen")][k as usize % 3]] {
                    z.add_child(&self.bild(bild(o, n), 32., &was));
                }
            }
            // What it costs and brings, as far as anybody can know.
            for (zug, sicher) in welt.zuege(v, k) {
                self.zugzeichen(&mut z, zug, sicher);
            }
            z.add_child(&self.luft());
            self.nachhall(welt, v, k, &mut z);
            t.add_child(&z);
        }
        r.add_child(&t);
        Some(r)
    }
    /// Something to decide: what both of them say, and every way with its price and with what it leaves behind.
    fn frage(&self, welt: &Welt, g: &regeln::gelegenheit::Gelegenheit, id: u32) -> Gd<PanelContainer> {
        let mut r = self.rahmen("sprechblase", 11.);
        let mut t = self.stapel(6);
        // Whoever was clicked speaks first, the other one gets a word in as well.
        let ich = g.zweiter == Some(id);
        // Two who have a lot to say get a wider sheet, or the last answer would slip out of it.
        let zeichen = texte::frage_sagt(g, ich).chars().count() + if g.zweiter.is_some() { texte::frage_sagt(g, !ich).chars().count() } else { 0 };
        let breit = if zeichen > 130 { 346. } else { 282. };
        t.add_child(&self.satz(&texte::frage_sagt(g, ich), 17, breit));
        let anderer = if ich { Some(g.mensch) } else { g.zweiter };
        if let Some(m) = anderer.and_then(|a| welt.wer(a)) {
            let mut z = self.zeile(8);
            z.add_child(&self.kopfknopf(m, 42., false, &m.name));
            z.add_child(&self.satz(&texte::frage_sagt(g, !ich), 16, breit - 50.));
            t.add_child(&z);
        }
        if let Some(w) = g.woran {
            t.add_child(&self.woran(w));
        }
        // A verdict has two speakers and six choices. Keep all six together, with the effects under the mouse.
        let urteil = matches!(g.was, regeln::gelegenheit::Fall::Vergehen(regeln::vergehen::URTEIL..=regeln::vergehen::ROCK));
        let mut paare = urteil.then(|| self.raster(2, 8));
        if let Some(z) = &paare {
            t.add_child(z);
        }
        for (k, weg) in g.wege.iter().enumerate() {
            let mut wort = texte::wegwort(g, k);
            if urteil && weg.taler > 0 {
                wort.push_str(&format!(" · {} Taler", weg.taler));
            }
            let mut b = self.wortknopf(&wort, if urteil { 169. } else { breit }, Wunsch::Tu(Befehl::Urteil { frage: g.id, weg: k as u8 }));
            b.set_disabled(!welt.weg_moeglich(g, k as u8));
            if let Some(z) = &mut paare {
                b.add_theme_font_size_override("font_size", (16. * SCHRIFT.get()) as i32);
                b.zettel(&wort, self.urteilszettel(welt, g, k));
                b.set_h_size_flags(SizeFlags::EXPAND_FILL);
                z.add_child(&b);
                continue;
            }
            b.set_custom_minimum_size(Vector2::new(breit, 40. * SCHRIFT.get().sqrt()));
            // A way and what it does belong together.
            let mut s = self.stapel(2);
            t.add_child(&s);
            s.add_child(&b);
            let mut z = self.zeile(8);
            // Whom the lord could point at: a click goes there, for a look at how they behave.
            if let Some(m) = welt.verdaechtig(g, k) {
                z.add_child(&self.kopfknopf(m, 42., false, &m.name));
            }
            for zug in g.wege[k].zuege() {
                self.zugzeichen(&mut z, zug, true);
            }
            self.nachhallzeichen(welt, &welt.weg_nachhall(g, k), k as u8, &mut z);
            self.bandzeichen(&g.wege[k], &mut z);
            self.handelszeichen(welt, g, k, &mut z);
            if z.get_child_count() > 1 {
                s.add_child(&z);
            } else {
                z.free();
            }
        }
        if let Some((rest, ganz)) = g.rest() {
            let mut z = self.zeile(8);
            z.add_child(&self.bild(bild("zeit", "sonnenuhr"), 28., "Es eilt. Danach regeln es die Leute ohne dich."));
            z.add_child(&self.balken(rest / ganz, 180., 11., if rest < 0.25 * ganz { KNAPP } else { WEISS }));
            t.add_child(&z);
        }
        r.add_child(&t);
        r
    }
    /// The three lords and what they think of us, and what we have promised one of them.
    pub(super) fn nachbarn(&self, welt: &Welt) -> Gd<VBoxContainer> {
        use regeln::herren::{SCHICKT, SCHUETZT, Ziel};
        let mut t = self.stapel(8);
        let mut z = self.zeile(12);
        for h in welt.herren_da() {
            let g = welt.herrengunst(h);
            let name = welt.herr_haus(h);
            let wappen = crate::wappen::von_herrn(welt, h).and_then(|w| crate::wappen::schild(w, 26.)).or_else(|| bild("grund", WAPPEN[h as usize]));
            let mut s = self.stapel(3);
            s.set_custom_minimum_size(Vector2::new(104. * SCHRIFT.get(), 0.));
            let mut k = self.zeile(5);
            k.add_child(&self.bild(wappen, 26., ""));
            k.add_child(&self.text(name, 16, false));
            s.add_child(&k);
            s.add_child(&self.balken(g.max(0) as f32 / 5., 92., 10., if g < 0 { SCHLECHT } else { WEISS }));
            let was = match g {
                ..0 => "Der Nachbar ist verärgert. Hilf ihm beim nächsten Auftrag.",
                0 => "Kennt uns kaum",
                _ if g >= SCHUETZT => "Der Nachbar schickt Familien und hält Räuber zurück.",
                _ if g >= SCHICKT => "Schickt uns Familien",
                _ => "Grüßt schon",
            };
            self.sag(&s.clone().upcast(), &format!("{name}: {g} von 5. {was}"));
            z.add_child(&s);
        }
        t.add_child(&z);
        if let Some(a) = &welt.herren.auftrag {
            let mut z = self.zeile(8);
            let (ordner, name) = match a.ziel {
                Ziel::Waren(w, _) => ("ware", schluessel(w.name())),
                Ziel::Fest => ("knopf", "fest".into()),
                Ziel::Lager(_) => ("knopf", "wache".into()),
                Ziel::Burg(_) => ("bau", "burg".into()),
            };
            z.add_child(&self.bild(bild(ordner, &name), 38., &texte::herrenwunsch(welt, a)));
            if let Ziel::Waren(_, n) = a.ziel {
                z.add_child(&self.balken(a.gebracht as f32 / n as f32, 90., 12., WEISS));
                z.add_child(&self.zahl(&format!("{}/{n}", a.gebracht), 17, false, "So viel liegt schon vor der Burg"));
            } else {
                z.add_child(&self.text(welt.herr_haus(a.herr), 17, false));
            }
            z.add_child(&self.luft());
            z.add_child(&self.bild(bild("lage", "wartet"), 26., "So lange haben wir Zeit"));
            z.add_child(&self.zahl(&texte::in_tagen(a.bis.saturating_sub(welt.tag())), 17, false, "So lange haben wir Zeit"));
            z.add_child(&self.bild(bild("ware", "taler"), 26., "Taler"));
            z.add_child(&self.text(&format!("+{}", a.taler), 17, false));
            t.add_child(&self.streifen(&z, false));
        }
        t
    }
    /// All guards to where the next click goes; a tick once they stand or walk there.
    fn wache_hin(&self, welt: &Welt, modus: Modus) -> Gd<Button> {
        let wachen: Vec<_> = welt.dorf().filter(|m| welt.ist_wache(m)).collect();
        let an = modus == Modus::Wache;
        let steht = wachen.iter().any(|m| m.posten.is_some());
        let text = if wachen.is_empty() {
            "Du brauchst Wachen für diesen Einsatz. Besetze einen Wachturm."
        } else if an {
            "Klick jetzt auf die gewünschte Stelle."
        } else if steht {
            "Die Wachen stehen auf ihrem Posten. Klick noch einmal, um sie zu versetzen."
        } else {
            "Klick auf die Stelle, zu der du die Wache schicken willst."
        };
        let mut b = self.knopf(bild("knopf", "wache"), 46., an, text, Wunsch::Modus(if an { Modus::Schau } else { Modus::Wache }));
        b.set_disabled(wachen.is_empty());
        if steht {
            wehrtafel::hakt(self, &b);
        }
        b
    }
    /// What was whispered, and what one can do about it at once.
    pub(super) fn klatsch(&self, welt: &Welt, g: &regeln::nacht::Geruecht, modus: Modus) -> Gd<PanelContainer> {
        use regeln::nacht::{Klatsch as K, Urteil};
        let mut r = self.rahmen("sprechblase", 11.);
        let mut t = self.stapel(9);
        let mut z = self.zeile(9);
        if let Some(m) = welt.wer(g.mensch) {
            z.add_child(&self.kopfknopf(m, 50., false, &g.name));
        }
        let mut satz = self.satz(&texte::klatsch(welt, &g.was), 17, 235.);
        satz.set_h_size_flags(SizeFlags::EXPAND_FILL);
        z.add_child(&satz);
        t.add_child(&z);
        let mut z = self.zeile(8);
        match &g.was {
            K::Ader(i) => {
                let a = &welt.adern[*i as usize];
                z.add_child(&self.bild(ware(a.was), 40., a.was.name()));
                z.add_child(&self.knopf(bild("knopf", "karte"), 46., false, "Zeig mir das", Wunsch::Hin(a.ort)));
                z.add_child(&self.knopf(bild("knopf", "schuerfer"), 46., a.auftrag, "Schürfer schicken", Wunsch::Tu(Befehl::Schuerfen(*i))));
            }
            K::Markt(_, w, _) => {
                z.add_child(&self.bild(ware(*w), 40., w.name()));
                z.add_child(&self.bild(bild("ware", "taler"), 26., ""));
                z.add_child(&self.text(&format!("+{}", regeln::nacht::DRINGEND), 20, false));
                let zu = welt.steuer.gesperrt[*w as usize];
                let wort = if zu { "Verkauf erlauben" } else { "Was wir übrig haben, wird verkauft" };
                z.add_child(&self.knopf(bild("knopf", "markt"), 46., !zu, wort, Wunsch::Tu(Befehl::Sperre(*w, !zu))));
            }
            K::Raeuber(ort, n) => {
                z.add_child(&self.bild(bild("gesicht", "raeuber"), 42., "Räuber"));
                z.add_child(&self.text(&format!("{n}"), 21, false));
                z.add_child(&self.knopf(bild("knopf", "karte"), 46., false, "Von dort kommen sie", Wunsch::Zeig(*ort)));
                z.add_child(&self.wache_hin(welt, modus));
                if welt.vorsorge_moeglich() || welt.vorsorge.is_some() {
                    use regeln::truppe::Vorsorge as V;
                    let mut v = self.zeile(8);
                    let fort = welt.vorhaben.as_ref().map_or(0, |v| v.koepfe) - welt.nach_dem_laerm();
                    let laerm = ["Der Lärm vertreibt keinen Räuber", "Der Lärm vertreibt einen Räuber", "Der Lärm vertreibt zwei Räuber"][fort.min(2) as usize];
                    let schont = welt.schont();
                    let feige = welt.vorhaben.as_ref().is_some_and(|v| welt.feige(v.koepfe));
                    for (was, b, text) in [
                        (
                            V::Mistgabeln,
                            bild("knopf", "leute"),
                            if feige {
                                "Bis zu vier Leute können die Räuber mit Mistgabeln abschrecken. Morgen schlafen die Helfer länger.".into()
                            } else {
                                "Bis zu vier Leute helfen nachts mit Mistgabeln im Kampf. Am Morgen stehen sie später auf.".into()
                            },
                        ),
                        (
                            V::Burg,
                            bild("bau", "burg"),
                            format!(
                                "Sechs Leute sollen die wertvollsten Waren in die Burg bringen.{}",
                                if welt.truhe_lockt() { " Auch die Truhe ist dann geschützt." } else { "" }
                            ),
                        ),
                        (
                            V::Topfdeckel,
                            bild("knopf", "ton"),
                            format!("{laerm}{}. Die Topfdeckel halten das Dorf wach.", if schont { "" } else { " und hält die Fackelträger fern" }),
                        ),
                    ] {
                        let mut k = self.knopf(b, 54., false, &text, Wunsch::Tu(Befehl::Vorsorge(was)));
                        let offen = welt.vorsorge_moeglich();
                        if welt.vorsorge == Some(was) {
                            self.bestellt(&mut k);
                            v.add_child(&k);
                        } else {
                            v.add_child(&self.wagnis(k, welt.aussicht_heute(was).filter(|_| offen && was != V::Burg), offen));
                        }
                    }
                    t.add_child(&z);
                    t.add_child(&v);
                    r.add_child(&t);
                    return r;
                }
            }
            K::Dieb => {
                z.add_child(&self.bild(bild("knopf", "dieb"), 46., "Wenn der Hund bellt, kannst du Wachen dorthin schicken."));
                z.add_child(&self.wache_hin(welt, modus));
            }
            K::Zank(a, b, _) => {
                let mut runde = self.knopf(bild("ware", "bier"), 48., false, "Eine Runde für beide", Wunsch::Tu(Befehl::Schlichten(Urteil::Runde)));
                runde.set_disabled(!welt.runde_moeglich());
                z.add_child(&runde);
                for x in [*a, *b] {
                    if let Some(h) = welt.haushalt(x) {
                        z.add_child(&self.wortknopf(&h.name, 0., Wunsch::Tu(Befehl::Schlichten(Urteil::Recht(x)))));
                    }
                }
            }
        }
        t.add_child(&z);
        r.add_child(&t);
        r
    }
    /// A face with its name in the list of people.
    pub(super) fn kopfplatz(&self, m: &regeln::leute::Mensch) -> Gd<VBoxContainer> {
        let mut k = self.stapel(0);
        // The name stands below; the slip only tells what does not fit there.
        let vorname = m.name.split(' ').next().unwrap_or("");
        let mut b = self.kopfknopf(m, 64., false, if m.name == vorname { "" } else { &m.name });
        b.set_h_size_flags(SizeFlags::SHRINK_CENTER);
        k.add_child(&b);
        // The first name is enough under a face.
        let breit = kopfbreite();
        let mut n = self.passend(self.text(vorname, 16, false), breit);
        n.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
        n.set_custom_minimum_size(Vector2::new(breit, 0.));
        // The name belongs to the face and answers like it.
        n.set_mouse_filter(MouseFilter::STOP);
        n.set_default_cursor_shape(control::CursorShape::POINTING_HAND);
        let (post, id) = (self.post.clone(), m.id);
        n.signals().gui_input().connect(move |e| {
            if e.try_cast::<InputEventMouseButton>().is_ok_and(|e| e.is_pressed() && e.get_button_index() == godot::global::MouseButton::LEFT) {
                post.borrow_mut().push(Wunsch::Wahl(Wahl::Mensch(id)));
            }
        });
        k.add_child(&n);
        k
    }
}
