//! What the game draws over the valley: marks on the ground, signs over people, the words at the mouse.
use crate::zeichen::ton::*;
use crate::*;

/// So many buildings the oldest villages started with.
pub(crate) fn anfangsbauten() -> usize {
    static ZAHL: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *ZAHL.get_or_init(|| Welt::neu(1).bauten.len())
}
/// The yards and fields of the others, and the way from their castle down among the houses.
fn nachbarflaechen(welt: &Welt) -> impl Iterator<Item = Flaeche> + '_ {
    let hof = |b: &regeln::bauen::Bau| {
        let mass = b.art.plan().mass;
        let eine = |mass, art| Flaeche { ort: b.ort, dreh: b.dreh, mass, art };
        match b.art {
            Art::Acker | Art::Weide if b.fortschritt < 1. => vec![],
            Art::Acker => vec![eine(mass, Belag::Acker)],
            Art::Weide => vec![eine(mass, Belag::Weide)],
            Art::Burg => vec![eine([24.4; 2], Belag::Burghof)],
            Art::Mauer | Art::Tor | Art::Eckturm => vec![],
            _ => vec![eine(mass, Belag::Hof), eine([mass[0] + 3.2, mass[1] + 3.2], Belag::Saum), Flaeche { ort: b.tuer(), dreh: b.dreh, mass: [2.4, 2.6], art: Belag::Hof }],
        }
    };
    let weg = |h: &regeln::herrschaft::Herrschaft| Flaeche { ort: h.platz.welt([0., 21.]), dreh: h.platz.dreh, mass: [3.4, 17.], art: Belag::Gasse };
    welt.herrschaften.liste.iter().map(weg).chain(welt.fremde_bauten().flat_map(hof))
}
/// What lies on the ground: yards, fields, gardens, lanes.
pub(crate) fn flaechen(welt: &Welt) -> Vec<Flaeche> {
    let mut f = vec![];
    f.extend(crate::lagerplatz::hoefe(welt));
    for b in welt.bauten.iter().filter(|b| !crate::lagerplatz::statt_burg(welt, b)) {
        let mass = b.art.plan().mass;
        let art = match b.art {
            Art::Acker if b.fortschritt >= 1. => Belag::Acker,
            Art::Weide if b.fortschritt >= 1. => Belag::Weide,
            Art::Marktplatz => Belag::Markt,
            Art::Steinbruch | Art::Stollen => Belag::Bruch,
            Art::Fischer | Art::Tor | Art::Weg | Art::Mauer | Art::Eckturm => continue,
            Art::Burg => Belag::Burghof,
            _ => Belag::Hof,
        };
        // The castle has its wall around its court, and a yard of its own inside.
        let mass = if b.art == Art::Burg { [24.4; 2] } else { mass };
        f.push(Flaeche { ort: b.ort, dreh: b.dreh, mass, art });
        if art == Belag::Hof {
            f.push(Flaeche { ort: b.ort, dreh: b.dreh, mass: [mass[0] + 3.2, mass[1] + 3.2], art: Belag::Saum });
            f.push(Flaeche { ort: b.tuer(), dreh: b.dreh, mass: [2.4, 2.6], art: Belag::Hof });
        }
        // Dug over by hand, see Beete; the ground follows once half of it is done.
        if b.art == Art::Wohnhaus && welt.beet(b) > 0.5 {
            f.push(Flaeche { ort: b.garten([0., 0.]), dreh: b.dreh, mass: [4., 6.4], art: Belag::Beet });
        }
    }
    // Along the inside of the wall runs a lane, trodden by the masons and later by the guard.
    for b in welt.bauten.iter() {
        let Some(w) = &b.wehr else { continue };
        let (ort, mass) = if b.art == Art::Tor {
            (b.welt([0., -0.3]), [2.8, 6.4])
        } else if b.art == Art::Mauer {
            (b.welt([0., -0.95]), [abstand(w.a, w.b) + 1.2, 2.3])
        } else {
            (b.ort, [3.6, 3.6])
        };
        f.push(Flaeche { ort, dreh: b.dreh, mass, art: Belag::Gasse });
    }
    // Boulders before an arch would dam the brook: the masons rolled them away.
    for b in welt.bauten.iter().filter(|b| b.art == Art::Mauer) {
        let Some(w) = &b.wehr else { continue };
        let l = abstand(w.a, w.b);
        if (0..=6).any(|k| welt.land.bachspiegel(b.welt([l * (k as f32 / 6. - 0.5), 0.])).is_some()) {
            f.push(Flaeche { ort: b.ort, dreh: b.dreh, mass: [l + 1.5, 9.], art: Belag::Grab });
        }
    }
    f.extend(nachbarflaechen(welt));
    // Nothing blooms in the well.
    f.push(Flaeche { ort: regeln::hof::PLATZ, dreh: 0.4, mass: [1.7, 1.7], art: Belag::Hof });
    // Whoever tends the graves pulls out what grows and rolls away what lies on them.
    let (s, c) = welt.bauten[0].dreh.sin_cos();
    for g in welt.graeber.iter().chain(&welt.fremde_graeber).filter(|g| !g.offen || g.tiefe > 0.) {
        let platz = |l: f32, mass, art| Flaeche { ort: [g.ort[0] + l * s, g.ort[1] + l * c], dreh: welt.bauten[0].dreh, mass, art };
        f.push(platz(0.8, [1.5, 3.2], Belag::Grab));
        // Trodden bare by those who dug.
        if crate::grab::frisch(welt, g) {
            f.push(platz(1.2, [2.1, 2.9], Belag::Hof));
        }
    }
    f
}
impl Spiel {
    /// What the sheets need to know. Without a village the menu makes do with less.
    pub(crate) fn stand2(&self, t: Option<&Teile>) -> tafel::Stand2 {
        tafel::Stand2 {
            wahl: self.wahl,
            modus: self.modus,
            blatt: self.blatt,
            buch: (self.buch.last().copied().unwrap_or(Seite::Kapitel(Kapitel::Bauten)), self.buch.len() > 1),
            tempo: self.tempo,
            bodenschau: self.bodenschau,
            gruppe: self.gruppe,
            ton: t.map_or_else(|| ton::lautstaerken()[0], |t| t.ton.laut),
            musik: t.map_or_else(|| ton::lautstaerken()[1], |t| t.ton.musik_laut),
            blut: t.map_or_else(|| will("blut"), |t| t.wirkung.blut),
            beben: t.map_or_else(|| will("beben"), |t| t.kamera.bebt),
            wischt_nah: t.map_or_else(wischt_nah, |t| t.kamera.wischt_nah),
            akku: akku::da(),
            strom: strom_sparen(),
            schein: self.schein,
            vogt: self.vogt,
            zeichenfaden: self.zeichenfaden,
            jahr: self.jahresblatt,
            regen: t.is_some_and(|t| t.natur.wetter().regen > 0.3),
            saat: self.saat,
            frage: self.frage.map(|f| f.0),
            will: self.will.map(|f| f.0),
            stimmen: t.map_or_else(|| ton::lautstaerken()[2], |t| t.ton.stimmen_laut),
            // To ask the system for it takes a while, and only these two sheets show it.
            fenster: if matches!(self.blatt, Some(Blatt::Menue | Blatt::Einstellungen)) { self.fenster() } else { 0 },
            reiter: self.reiter,
            sicher: self.sicher.filter(|s| self.uhr - s.1 < 7.).map(|s| s.0),
            ungesichert: self.ungesichert.as_ref().map(|u| u.grund),
            schrift: self.schrift,
            grafik: self.grafik,
            volle_kanten: volle_kanten(),
            rueckweg: self.rueckweg.as_ref().map(|r| r.zeichen()),
        }
    }
    /// What cannot wait he says once by himself, not only when asked.
    pub(crate) fn mahnen(&mut self, t: &mut Teile, dt: f32) {
        self.mahnuhr -= dt;
        if self.mahnuhr > 0. || !self.vogt || self.blatt.is_some() || self.bilder.is_some() {
            return;
        }
        self.mahnuhr = 1.;
        let r = rat::rat(&self.welt);
        // Whoever is just placing something hears it afterwards.
        if self.modus.baut() && r.warum.1 != "raeuber" {
            return;
        }
        // Only one remark while the first house goes up, even if it was built from his advice.
        if self.welt.wendelin_bemerkt() == Some(regeln::einleitung::Lehre::Tempo) && self.gelehrt != self.welt.wendelin_bemerkt() {
            t.tafel.vogt_sagt.take_if(|v| matches!(v.0, Spruch::Rat | Spruch::Baustelle(Art::Wohnhaus, _)));
        }
        // A step that is done takes its words along.
        if self.welt.wendelin_bemerkt().is_none() && self.gelehrt.take().is_some() {
            t.tafel.vogt_sagt.take_if(|v| matches!(v.0, Spruch::Rat));
        }
        // For robbers he interrupts himself, for nothing else.
        if t.tafel.vogt_sagt.is_some() && (r.warum.1 != "raeuber" || self.gemahnt == "raeuber") {
            return;
        }
        // The village teaches. Only what has lain there for minutes he remarks on, once, and is silent again.
        let bemerkt = self.welt.wendelin_bemerkt();
        if bemerkt != self.gelehrt {
            self.gelehrt = bemerkt;
            if bemerkt.is_some() && !r.eilt {
                // His welcome stands until the fire burns: nobody reads it in passing.
                let lang = if bemerkt == Some(regeln::einleitung::Lehre::Feuer) { 900. } else { 30. };
                t.tafel.vogt_sagt = Some((Spruch::Rat, lang));
            }
        }
        // One evening, one word about the place.
        let abend = self.welt.tag() + (self.welt.stunde() > 12.) as u32;
        if !r.eilt && !self.welt.wird_gelehrt() && rat::nachts(&self.welt) && r.art.is_some() && self.nachtwort.is_none_or(|n| n < abend) && self.welt.vorfall_offen().is_none() {
            self.nachtwort = Some(abend);
            t.tafel.vogt_sagt = Some((Spruch::Rat, 30.));
        }
        let anlass = if r.eilt { r.warum.1.clone() } else { String::new() };
        if r.eilt && anlass != self.gemahnt {
            t.tafel.vogt_sagt = Some((Spruch::Rat, 30.));
            t.ton.klick("knock", 0.4);
        }
        self.gemahnt = anlass;
    }
    /// Sounds and words for what just happened.
    pub(crate) fn neuigkeiten(&mut self, t: &mut Teile) {
        let n = (self.welt.gemeldet - self.gemeldet).min(self.welt.meldungen.len() as u64) as usize;
        self.gemeldet = self.welt.gemeldet;
        // Once the thing stands there as a site he talks of the site.
        if let Some(a) = self.auftrag.filter(|a| self.welt.bauten.iter().any(|b| b.art == *a)) {
            self.auftrag = None;
            t.tafel.vogt_sagt = texte::baustelle(&self.welt, Some(a)).filter(|_| self.vogt).map(|t| (Spruch::Baustelle(a, t), 14.));
            if let Some(b) = self.welt.bauten.iter().rev().find(|b| b.art == a).filter(|b| t.tafel.vogt_sagt.is_some() && !frei_im_bild(t, &self.welt, b.ort)) {
                t.kamera.springe(b.ort[0], b.ort[1]);
            }
            t.tafel.sofort();
        }
        for m in self.welt.meldungen.iter().skip(self.welt.meldungen.len() - n) {
            let p = Vector3::new(m.ort[0], 3., m.ort[1]);
            match &m.was {
                // What the thalers are enough for now he says once, like a new trade.
                Was::Neu(a) | Was::Bezahlbar(a) => {
                    t.ton.klick("tafelAuf", 0.37);
                    let a = texte::grundlage(&self.welt, *a);
                    self.auftrag = Some(a);
                    if self.vogt && !self.welt.wird_gelehrt() {
                        t.tafel.vogt_sagt = Some((Spruch::Neu(a), 45.));
                    }
                }
                // What goes on by itself one sees and hears on the spot.
                Was::Vorfall(was, _) if was.von_allein() => {}
                Was::Vorfall(was, _) => {
                    use regeln::vorfall::Sache as S;
                    let (was, laut) = match was {
                        S::Fremder(_) | S::Nachbar | S::Tausch => ("dog", 0.4),
                        S::Herold => ("rider", 0.5),
                        S::Fund => ("taler", 0.45),
                        S::Hochzeit => ("bellSmall", 0.3),
                        _ => ("tafelAuf", 0.4),
                    };
                    t.ton.klick(was, laut);
                }
                Was::Beschluss(..) => t.ton.klick("seite", 0.27),
                Was::Frage(..) => t.ton.klick("tafelAuf", 0.3),
                Was::Bitte(_) => t.ton.klick("knock", 0.32),
                Was::Zuzug(..) => t.ton.bei("wheel", p, 0.33),
                Was::Fertig(a) => {
                    t.ton.bei("hammer", p, 0.36);
                    // What he said about the site is over with it.
                    t.tafel.vogt_sagt.take_if(|(s, _)| matches!(s, Spruch::Baustelle(art, _) if art == a));
                }
                Was::Rang(_) | Was::Frei | Was::Ernte(Ware::Korn, _) => {
                    let ernte = matches!(m.was, Was::Ernte(..));
                    // Only the first corn is a moment. Later it is just harvest.
                    if ernte && self.welt.geschichte.gemacht[Ware::Korn as usize] > 0 {
                        continue;
                    }
                    t.ton.klick("cheer", 0.5);
                    if let Was::Rang(r) = m.was {
                        t.tafel.aufstieg(r);
                        t.ton.bei("bell", p, 0.8);
                    }
                    if let Some(s) = texte::moment(&m.was).filter(|_| self.vogt) {
                        t.tafel.vogt_sagt = Some((Spruch::Freude(s), 14.));
                    }
                    // Whoever is just building or reading is not carried away.
                    if self.modus == Modus::Schau && self.wahl == Wahl::Nichts && self.blatt.is_none() && self.bilder.is_none() {
                        self.moment = 6.;
                        t.kamera.springe(m.ort[0], m.ort[1]);
                    }
                }
                Was::Kirche(_) => t.ton.bei("hurray", p, 0.5),
                Was::Meister(_, 1) => t.ton.bei("babble", p, 0.5),
                Was::Vieh(_, 0..=3) => t.ton.bei("cow", p, 0.6),
                Was::Meister(_, 0) => t.ton.bei("wheel", p, 0.6),
                Was::Reichstag => t.ton.klick("cheer", 0.5),
                Was::Raeuber(_) => {
                    t.ton.klick("horn", 0.8);
                    t.ton.sturmglocke();
                }
                Was::Fehde(_, k) => {
                    use regeln::fehde::Kunde as K;
                    match k {
                        K::Brief => t.ton.bei("seal", p, 0.45),
                        K::Lager(_) | K::Sturm => t.ton.klick("horn", 0.8),
                        K::Helfer => t.ton.klick("rider", 0.4),
                        K::Sieg | K::Friede => t.ton.klick("cheer", 0.5),
                        K::Besiegt => t.ton.klick("bell", 0.5),
                        K::Loesegeld(_) | K::Suehne(_) => t.ton.bei("coins", p, 0.7),
                        K::Hungrig => {}
                    }
                }
                Was::Jahr(_) => self.neues_jahr = true,
                Was::Haendler(_) => t.ton.bei("rider", p, 0.38),
                Was::Auftrag(_, 1) => t.ton.klick("seal", 0.35),
                Was::Verkauf(..) | Was::Standgeld(_) | Was::Abgabe(_) => t.ton.bei("taler", p, 0.33),
                Was::Tot(..) => t.ton.klick("bell", 0.6),
                Was::Ring(_) => t.ton.klick("cheer", 0.6),
                Was::Bruch(_) | Was::Hofoffen => t.ton.bei("thud", p, 1.),
                Was::Abgezogen(_) | Was::Umgekehrt(..) => t.ton.klick("hurray", 0.5),
                Was::Erwischt(..) => t.ton.bei("alarmdog", p, 1.),
                _ => {}
            }
        }
    }
    pub(crate) fn flaechen(&mut self, t: &mut Teile) {
        t.natur.flaechen(&flaechen(&self.welt));
    }
    /// What the one under the mouse is about, for which house or with whom.
    fn tut_gerade(&self) -> tafel::Hand {
        let Some(m) = self.ueber_wem.and_then(|id| self.welt.wer(id)) else { return tafel::Hand::Leer };
        let Some((zeichen, wort)) = texte::tut(&self.welt, m) else { return tafel::Hand::Leer };
        let z = self.welt.zweck(m);
        tafel::Hand::Tut(zeichen, wort, z.haus.and_then(|id| self.welt.bau(id)).map(|b| b.art), z.mensch)
    }
    /// The mouse says what a click would do.
    pub(crate) fn zeigen(&mut self, t: &mut Teile) {
        let zieht = t.kamera.zieht && Input::singleton().is_mouse_button_pressed(MouseButton::LEFT);
        // Over a panel the hand holds nothing.
        let frei =
            self.blatt.is_none() && self.bilder.is_none() && self.base().get_viewport().is_some_and(|v| v.gui_get_hovered_control().is_none()) && !t.tafel.auf_leiste(self.maus);
        let anbau = self.anbau_unter_maus();
        let bruecke = self.bruecke_zeigen(t, frei && !zieht);
        let (name, x, y) = match self.modus {
            _ if zieht => ("greifen", 16., 16.),
            _ if !frei && self.gedrueckt.is_none() => ("hand", 3., 3.),
            Modus::Bau(a) => match self.gedrueckt.or(self.unter.map(|u| [u.x, u.z])) {
                Some(o) if !self.hand(a, o).2 => ("nein", 16., 16.),
                _ => ("bauen", 6., 11.),
            },
            Modus::Zug if self.unter.is_some_and(|u| self.entwurf.greifbar([u.x, u.z])) => ("greifen", 16., 16.),
            Modus::Schau if anbau.is_some_and(|(_, weg)| !weg) => ("bauen", 6., 11.),
            Modus::Bruecke(_) if matches!(bruecke, tafel::Hand::Strasse(..)) => ("nein", 16., 16.),
            Modus::Bruecke(_) | Modus::Reihe(_) | Modus::Zug => ("bauen", 6., 11.),
            Modus::Schau if self.auf_strecke() => ("bauen", 6., 11.),
            Modus::Abriss => ("axt", 5., 6.),
            Modus::Schau | Modus::Wache | Modus::Posten(_) if t.truppe.faehnchen_bei(&t.kamera.knoten, self.maus).is_some() => ("greifen", 16., 16.),
            Modus::Heer => self.heerzeiger(t),
            Modus::Wache | Modus::Posten(_) => ("schwert", 3., 3.),
            Modus::Schau if self.schild.iter().any(|s| (s.1 - self.maus).length() < 40.) => ("schwert", 3., 3.),
            // A robber under the mouse is somebody to go for.
            Modus::Schau if self.welt.gefecht() && matches!(self.treffer(t), Wahl::Mensch(id) if self.welt.wer(id).is_some_and(|m| matches!(m.rolle, Rolle::Raeuber(_)))) => {
                ("schwert", 3., 3.)
            }
            _ => ("hand", 3., 3.),
        };
        // What the mouse passes over shows a sign, a click looks for itself. While the mouse rests a few times a second is enough.
        let maus = std::mem::replace(&mut self.zuletzt, self.maus);
        // At the very edge the hand pushes the map along and points at nothing.
        let g = t.tafel.wurzel.get_size();
        let am_rand = self.maus.x < 3. || self.maus.y < 3. || self.maus.x > g.x - 4. || self.maus.y > g.y - 4.;
        let ruhig = frei
            && !am_rand
            && self.modus == Modus::Schau
            && !self.rechts
            && !zieht
            && !self.auf_strecke()
            && !Input::singleton().is_mouse_button_pressed(MouseButton::MIDDLE)
            && benennen::steht(&t.kamera);
        if !ruhig {
            self.hinweis = Default::default();
        }
        if !ruhig && (name != "hand" || self.blatt.is_some() || self.modus == Modus::Heer || self.modus == Modus::Schau) {
            (self.ueber, self.ueber_wem) = (None, None);
        } else if maus != self.maus || self.bildzahl % 6 == 0 {
            let wahl = if ruhig {
                let (wahl, name) = self.benannt(t);
                self.hinweis.ruht(self.maus, self.uhr, name);
                wahl
            } else {
                self.treffer(t)
            };
            (self.ueber, self.ueber_wem) = match wahl {
                Wahl::Bau(b) => (Some(b), None),
                Wahl::Mensch(m) => (None, Some(m)),
                _ => (None, None),
            };
        }
        if !frei || zieht {
            self.ueber_wem = None;
        }
        let hand = match self.modus {
            _ if !frei || zieht => tafel::Hand::Leer,
            Modus::Schau if anbau.is_some() => self.anbau_preis(anbau.unwrap()),
            Modus::Heer => self.heerhand(),
            Modus::Bruecke(_) => bruecke,
            Modus::Bau(a) => {
                let ort = self.gedrueckt.or(self.unter.map(|u| [u.x, u.z]));
                let hand = ort.map(|o| self.hand(a, o));
                let sagt = hand.map(|h| self.auskunft(a, h));
                let art = |id: Option<u32>| id.and_then(|id| self.welt.bau(id)).map(|b| b.art);
                let nein = hand.zip(sagt.as_ref()).filter(|(h, _)| !h.2).map(|(_, s)| {
                    let (n, schuld) = s.nein.as_ref().map_or((regeln::bauen::Nein::Belegt, None), |h| (h.nein, h.bau));
                    (texte::grundzeichen(n, a, art(schuld)), texte::einwand(&self.welt, n, a))
                });
                // What the village will live on: here it is about when, not only about how much.
                let nein = nein.or_else(|| texte::erstes_essen(&self.welt, a).map(|t| (("grund", "satt".into()), t)));
                let ernte = hand.filter(|h| a == Art::Acker && h.2).map(|h| self.welt.garben(h.0).round() as u16);
                let haus = sagt.as_ref().and_then(|s| s.weg.as_ref()).and_then(|(id, z)| Some((art(Some(*id))?, regeln::strasse::laenge(z).round() as u32)));
                if let Some((haus, weit)) = haus {
                    tafel::Hand::Anbau(a.name(), self.preis(a, 1), haus, weit, ernte)
                } else {
                    tafel::Hand::Preis(a.name(), self.preis(a, 1), nein, ernte)
                }
            }
            _ if self.pinsel.len() > 1 => strecke::hand(&self.welt, &self.welt.freihand(&self.pinsel)),
            Modus::Reihe(Art::Weg) => match self.vorschau() {
                Some(z) => strecke::hand(&self.welt, &z),
                None => tafel::Hand::Leer,
            },
            Modus::Schau if self.auf_strecke() && matches!(self.treffer(t), Wahl::Platz(_) | Wahl::Mensch(_)) => {
                self.strecke.as_ref().map_or(tafel::Hand::Leer, |s| match s.angebot.hand() {
                    // The card beside the stretch says already what is in the way.
                    tafel::Hand::Strasse(m, preis, wie, _) if m > 0 => tafel::Hand::Strasse(m, preis, wie, None),
                    h => h,
                })
            }
            Modus::Reihe(a) => {
                let (mut n, mut nein) = (1, None);
                if let (Some(&l), Some(u)) = (self.linie.last(), self.unter) {
                    n = 0;
                    for p in self.welt.reihe(a, &[l, [u.x, u.z]]) {
                        match self.welt.pruefe(a, p.0, p.1) {
                            Ok(_) => n += 1,
                            Err(e) => nein = Some((texte::grundzeichen(e, a, None), texte::kurz(e).to_string())),
                        }
                    }
                }
                tafel::Hand::Preis(a.name(), self.preis(a, n), nein, None)
            }
            Modus::Zug if !self.entwurf.bereit || self.entwurf.greift.is_some() || self.entwurf.zug.as_ref().is_some_and(|z| z.nein.is_some()) => {
                let s = self.entwurf.stand(&self.welt);
                if s.meter > 0 { tafel::Hand::Zug(s) } else { tafel::Hand::Leer }
            }
            Modus::Versetzen(m) => tafel::Hand::Kopf(m),
            Modus::Abriss => match self.treffer(t) {
                Wahl::Bau(id) if self.welt.reissbar(id) => tafel::Hand::Abriss(id, self.frage.is_some_and(|f| f.0 == id)),
                _ => tafel::Hand::Leer,
            },
            Modus::Schau => match self.umsetzbar() {
                Some((m, b, voll)) => tafel::Hand::Umsetzen(m, b, voll),
                None if self.hinweis.wartet() => self.hinweis.hand(self.uhr).unwrap_or_default(),
                None => self.tut_gerade(),
            },
            _ => tafel::Hand::Leer,
        };
        t.tafel.halte(&self.welt, &hand, self.maus);
        if self.modus == Modus::Zug && self.entwurf.entrollt() {
            t.ton.klick("entrollen", 0.5);
            self.ring_ins_bild(&mut t.kamera);
        }
        let leiste = (self.modus == Modus::Zug && self.blatt.is_none()).then(|| self.entwurf.stand(&self.welt));
        if let Modus::Bruecke(d) = self.modus
            && self.blatt.is_none()
        {
            t.tafel.brueckenleiste(d, self.welt.pflaster_erlaubt());
        } else {
            t.tafel.zugleiste(leiste.as_ref());
        }
        self.heer_zeigen(t);
        if name == self.zeiger {
            return;
        }
        self.zeiger = name;
        if let Some(b) = formen::lade::<Texture2D>(&format!("res://tafel/zeiger/{name}_32.png")) {
            Input::singleton().set_custom_mouse_cursor_ex(&b).hotspot(Vector2::new(x, y)).done();
            // Over buttons it stays the same painted hand.
            if let Some(h) = formen::lade::<Texture2D>("res://tafel/zeiger/hand_32.png") {
                Input::singleton().set_custom_mouse_cursor_ex(&h).shape(input::CursorShape::POINTING_HAND).hotspot(Vector2::new(3., 3.)).done();
            }
        }
    }
    /// Wendelin says something in passing, unless he was told to be quiet.
    pub(crate) fn sagt(&mut self, was: String, dauer: f32) {
        if let Some(t) = self.teile.as_mut().filter(|_| self.vogt) {
            t.tafel.vogt_sagt = Some((Spruch::Abriss(was), dauer));
            t.tafel.sofort();
        }
    }
    pub(crate) fn zeichne(&mut self, t: &mut Teile) {
        let puls = 0.75 + 0.25 * (self.uhr * 3.4).sin();
        let hell = |c: Color| Color::from_rgba(c.r, c.g, c.b, c.a * puls);
        let gemalt = match self.modus {
            _ if self.pinsel.len() > 1 => Some(self.welt.freihand(&self.pinsel)),
            Modus::Reihe(Art::Weg) => self.vorschau(),
            _ => None,
        };
        let welt = &self.welt;
        let breit = welt.beste_decke().breite();
        if let Some(s) = &self.strecke {
            strecke::leuchte(&mut t.zeichen, welt, &s.zuege, breit, hell(BERNSTEIN), ROT);
        }
        if let Some(z) = gemalt {
            strecke::leuchte(&mut t.zeichen, welt, &[z], breit, GRUEN, ROT);
        }
        let unter = self.unter.map(|u| [u.x, u.z]);
        if let Some((o, k)) = self.ziel.map(|(o, t)| (o, 1. - (self.uhr - t) / 0.8)).filter(|z| z.1 > 0.) {
            t.zeichen.ring(welt, o, 0.5 + 1.1 * k, 0.22, Color { a: k, ..GOLD });
        }
        let art = match self.modus {
            Modus::Bau(a) => Some(a),
            _ => None,
        };
        // The house is in the hand at once; the places light up as soon as they are found.
        if self.plaetze_fuer.0 != art {
            (self.plaetze_fuer, self.plaetze) = ((art, 0), vec![]);
        }
        if let Some((neu, stand)) = art.and_then(|a| platzsuche::leuchtet(welt, a)).filter(|x| x.1 != self.plaetze_fuer.1) {
            let erst = std::mem::replace(&mut self.plaetze_fuer.1, stand) == 0;
            self.plaetze = neu.to_vec();
            // None of the good places well in the picture: over to the nearest, instead of glowing at the edge or behind a sheet.
            let sieht = |o: Ort| frei_im_bild(t, welt, o);
            let b = t.kamera.soll;
            // After the first house of several the view stays: the next one shall stand beside it.
            if erst
                && !self.plaetze.iter().any(|p| sieht(p.0))
                && let Some(&(o, _)) = self.plaetze.iter().min_by(|x, y| abstand(x.0, [b.x, b.z]).total_cmp(&abstand(y.0, [b.x, b.z])))
            {
                // Two that lie close together share the view.
                let zwei = self.plaetze.iter().map(|p| p.0).filter(|&p| p != o && abstand(p, o) < 32.).min_by(|x, y| abstand(*x, o).total_cmp(&abstand(*y, o)));
                let m = zwei.map_or(o, |p| [(o[0] + p[0]) / 2., (o[1] + p[1]) / 2.]);
                t.kamera.springe(m[0], m[1]);
            }
        }
        t.zeichen.vermessen(welt);
        t.zeichen.grenze(welt, self.modus != Modus::Schau || matches!(self.wahl, Wahl::Gebiet(_)) || self.bodenschau);
        let mut halten = None;
        match self.modus {
            Modus::Bau(a) => {
                let mass = a.plan().mass;
                for (o, d) in &self.plaetze {
                    t.zeichen.platz(welt, *o, *d, mass, hell(GLUT), if a.anbau() { 0.8 } else { 2.6 });
                }
                // Over a panel the hand holds nothing, and where nothing can stand only the red ground says so: no roof before people's faces.
                let frei = self.base().get_viewport().is_some_and(|v| v.gui_get_hovered_control().is_none());
                if let Some(o) = self.gedrueckt.or(unter.filter(|_| frei)) {
                    let p = profil::teil("Zeichen Hand");
                    let (o, d, gut) = self.hand(a, o);
                    let sagt = self.auskunft(a, (o, d, gut));
                    drop(p);
                    if gut {
                        t.zeichen.viereck(welt, o, d, mass, GRUEN);
                    } else {
                        // The plot in pale red, and strong only where it hurts.
                        t.zeichen.sperre(welt, o, d, mass, Color { a: 0.4, ..ROT });
                    }
                    if let Some(h) = &sagt.nein {
                        for p in &h.stellen {
                            t.zeichen.matte(welt, &[[p[0] - 0.5, p[1]], [p[0] + 0.5, p[1]]], 1., ROT);
                        }
                        // One spot alone gets a ring, or nobody finds it.
                        if let [p] = h.stellen[..] {
                            t.zeichen.ring(welt, p, 1.1, 0.25, hell(ROT));
                        }
                        if let Some(b) = h.bau.and_then(|id| welt.bau(id)) {
                            t.zeichen.umriss(welt, b, 0.4, ROT);
                        }
                    }
                    // Whom it belongs to, and the way somebody would walk.
                    if let Some((id, z)) = &sagt.weg {
                        t.zeichen.band(welt, z, 0.3, hell(GOLD), false);
                        if let Some(b) = welt.bau(*id) {
                            t.zeichen.umriss(welt, b, 0.6, GOLD);
                        }
                    }
                    if matches!(a, Art::Holzfaeller | Art::Foerster) {
                        t.zeichen.ring(welt, o, WEITE, 0.2, REVIER);
                    }
                    halten = gut.then_some((a, o, d));
                }
            }
            Modus::Reihe(a) => {
                if let Some(o) = unter.filter(|_| self.pinsel.len() < 2 && (a != Art::Weg || self.linie.is_empty())) {
                    match self.linie.last() {
                        Some(&l) => {
                            for (p, d) in welt.reihe(a, &[l, o]) {
                                t.zeichen.viereck(welt, p, d, a.plan().mass, if welt.pruefe(a, p, d).is_ok() { GRUEN } else { ROT });
                            }
                        }
                        None => t.zeichen.ring(welt, o, 0.8, 0.2, GRUEN),
                    }
                }
            }
            Modus::Zug => {
                let frei = self.base().get_viewport().is_some_and(|v| v.gui_get_hovered_control().is_none());
                let maus = unter.filter(|_| frei);
                if let Some(o) = maus {
                    self.entwurf.ziehe(&self.welt, o);
                }
                let p = profil::teil("Zug rechnen");
                self.entwurf.rechne(&self.welt, maus);
                drop(p);
                self.entwurf.zeichne(&self.welt, &mut t.zeichen, maus, self.uhr);
            }
            Modus::Revier(_) => {
                if let Some(o) = unter {
                    t.zeichen.ring(welt, o, WEITE, 0.35, hell(GRUEN));
                }
            }
            Modus::Wache | Modus::Posten(_) => {
                if let Some(o) = unter {
                    t.zeichen.ring(welt, o, 2.5, 0.3, hell(GOLD));
                }
            }
            Modus::Schau => {
                if let Some((b, voll)) = self.umsetzbar().and_then(|u| Some((welt.bau(u.1)?, u.2))) {
                    t.zeichen.viereck(welt, b.ort, b.dreh, b.art.plan().mass.map(|x| x + 1.), if voll { TAUSCH } else { hell(GOLD) });
                }
            }
            Modus::Versetzen(_) => {
                for b in welt.bauten.iter().filter(|b| b.stellen() > 0) {
                    let frei = welt.haende(b.id) < b.stellen();
                    // A full house takes one in too, for one who leaves.
                    let farbe = if !frei {
                        TAUSCH
                    } else if b.fertig() {
                        hell(GOLD)
                    } else {
                        BLASS
                    };
                    t.zeichen.viereck(welt, b.ort, b.dreh, b.art.plan().mass.map(|x| x + 1.), farbe);
                }
            }
            _ => {}
        }
        self.anbauten.zeichne(welt, t, self.modus, halten, self.maus);
        // A staked road is nothing but stakes: until the stones lie, a quiet line says it is coming.
        for b in welt.bauten.iter().filter(|b| b.art == Art::Weg && !b.abriss && b.fortschritt < 1.) {
            let l = regeln::strasse::laenge(&b.zug);
            let rest = regeln::strasse::teil(&b.zug, (l * b.fortschritt + 5. * (b.fortschritt > 0.) as u8 as f32).min(l), l);
            let kante = Color { a: 0.7, ..BLASS };
            if regeln::strasse::laenge(&rest) > 0.5 {
                for s in [-0.5, 0.5] {
                    t.zeichen.neben(welt, &rest, b.decke.breite() * s, 0.08, kante);
                }
            }
        }
        let p = profil::teil("Zeichen Halten");
        t.haeuser.halte(welt, halten);
        drop(p);
        // Here they strike: send the guard here.
        for o in welt
            .brennpunkte()
            .into_iter()
            .map(|b| b.1)
            .filter(|&o| t.tafel.wurzel.get_modulate().a > 0.5 && welt.bauten.iter().any(|b| b.art == Art::Tor && abstand(b.ort, o) < 0.1))
        {
            for (r, breit, a) in [(4.4 + 0.5 * puls, 0.16, 0.8), (5.4 + 0.9 * puls, 0.08, 0.4)] {
                t.zeichen.ring(welt, o, r, breit, Color { a, ..ROT });
            }
        }
        if let Some((w, noch)) = self.kette {
            let matt = noch.min(1.);
            for b in welt.bauten.iter().filter(|b| b.fertig()) {
                let (braucht, macht) = rat::kette(b, w);
                if braucht || macht {
                    let f = if macht { GOLD } else { BLAU };
                    t.zeichen.platz(welt, b.ort, b.dreh, b.art.plan().mass.map(|x| x + 1.2), Color { a: matt, ..f }, 1.2);
                }
            }
        }
        // Under the axe a house shows its red frame before the first click.
        let axt = match self.modus {
            Modus::Abriss => match self.treffer(t) {
                Wahl::Bau(id) if welt.reissbar(id) && self.frage.is_none_or(|f| f.0 != id) => Some((id, 0.95)),
                _ => None,
            },
            _ => None,
        };
        for (id, a) in self.frage.map(|f| (f.0, puls)).into_iter().chain(axt).chain(welt.widerruf().map(|w| (w.0, 0.5))) {
            if let Some(b) = welt.bau(id) {
                t.zeichen.viereck(welt, b.ort, b.dreh, b.art.plan().mass.map(|x| x + 1.4), Color { a, ..ROT });
            }
        }
        // Where the one under the mouse is going, thin on the ground, and the house it is for.
        if let Some(m) = self.ueber_wem.and_then(|id| welt.wer(id)).filter(|m| self.modus == Modus::Schau && m.tot.is_none()) {
            let z = welt.zweck(m);
            if let Some(ziel) = z.ziel.filter(|_| m.drin.is_none()) {
                let mut weg: Vec<Ort> = std::iter::once(m.ort).chain(m.pfad.iter().rev().copied()).collect();
                if m.pfad.is_empty() {
                    weg.push(ziel);
                }
                t.zeichen.band(welt, &weg, 0.1, GANG, false);
                t.zeichen.ring(welt, ziel, 0.4, 0.09, GANG);
            }
            if let Some(b) = z.haus.and_then(|id| welt.bau(id)).filter(|b| self.wahl != Wahl::Bau(b.id)) {
                t.zeichen.umriss(welt, b, 0.9, GANG);
            }
        }
        match self.wahl {
            Wahl::Bau(id) => {
                if let Some(b) = welt.bau(id) {
                    t.zeichen.umriss(welt, b, 0.9, GOLD);
                    if matches!(b.art, Art::Holzfaeller | Art::Foerster) && b.fertig() {
                        t.zeichen.ring(welt, b.revier, WEITE, 0.2, REVIER);
                    }
                }
            }
            Wahl::Mensch(id) => {
                if let Some(p) = t.leute.ort(id) {
                    if welt.reitet(id) {
                        t.zeichen.fussring(welt, Vector3::new(p.x, welt.land.y([p.x, p.z]), p.z), 1.15, 0.09, GOLD);
                    } else {
                        t.zeichen.fussring(welt, p, 0.55, 0.09, GOLD);
                    }
                    if let Some(b) = welt.wer(id).and_then(|m| m.arbeit).and_then(|a| welt.bau(a)) {
                        t.zeichen.umriss(welt, b, 0.9, Color { a: 0.5, ..GOLD });
                    }
                }
            }
            Wahl::Platz(o) if self.strecke.is_none() => t.zeichen.ring(welt, o, 0.9, 0.14, hell(GOLD)),
            Wahl::Nachbar(id) => {
                if let Some((_, b)) = welt.fremder_bau(id) {
                    t.zeichen.viereck(welt, b.ort, b.dreh, b.art.plan().mass.map(|x| x + 1.), GOLD);
                }
            }
            Wahl::Gebiet(g) => t.zeichen.gebiet(welt, g, hell(GOLD)),
            Wahl::Ader(i) => t.zeichen.ring(welt, welt.adern[i].ort, 3., 0.25, hell(GOLD)),
            _ => {}
        }
        self.heerzeichen(t, puls);
        let _p = profil::teil("Zeichen Netz");
        t.zeichen.fertig();
    }
    /// The suitcase, the empty bowl, ice at the eaves, the flask of the sick, and at last the ribbon of mourning.
    fn not_im_haus(&self, b: &regeln::bauen::Bau) -> Vec<(&'static str, f32)> {
        let w = &self.welt;
        let halle = b.id == w.bauten[0].id;
        let hier: Vec<_> = w.haushalte.iter().filter(|h| if halle { h.haus.is_none() } else { h.haus == Some(b.id) }).collect();
        let da = |f: &dyn Fn(&regeln::Haushalt) -> bool| hier.iter().any(|h| f(h));
        let mut v = vec![];
        if da(&|h| h.koffer) {
            v.push(("koffer", 46.));
        }
        if da(&|h| h.hunger > 0.) {
            v.push(("hunger", 36.));
        }
        if da(&|h| h.glut <= 0. && h.kalt > 0.15) {
            v.push(("eiszapfen", 36.));
        }
        if w.leute.iter().any(|m| m.krank && m.tot.is_none() && m.drin == Some(b.id) && hier.iter().any(|h| h.id == m.haushalt)) {
            v.push(("krank", 32.));
        }
        if v.is_empty() && da(&|h| h.trauer > 0.1) {
            v.push(("trauer", 32.));
        }
        v
    }
    /// Signs over houses that need something, wishes at the gate, veins of ore.
    pub(crate) fn schweben(&mut self, t: &mut Teile) {
        let k = t.kamera.knoten.clone();
        let gross = k.get_viewport().map_or(Vector2::ZERO, |v| v.get_visible_rect().size);
        let mut aus: Vec<(f32, (Vector2, Option<Gd<Texture2D>>, f32))> = vec![];
        let auge = k.get_position();
        let mut blasen = vec![];
        // Whoever looks for what the land yields looks from high above.
        let weit = if self.bodenschau { 260. } else { 130. };
        let mut setze = |p: Vector3, ordner: &str, name: &str, px: f32| {
            if k.is_position_behind(p) {
                return None;
            }
            let d = p.distance_to(auge);
            let q = k.unproject_position(p);
            if d < weit && q.x > -40. && q.y > 0. && q.x < gross.x + 40. && q.y < gross.y + 40. {
                let bild = t.hinweise.entry(format!("{ordner}/{name}")).or_insert_with(|| if ordner == "ring" { tafel::bauring(name) } else { tafel::bild(ordner, name) });
                let px = px * (42. / d).clamp(0.62, 1.25);
                aus.push((d, (q, bild.clone(), px)));
                return Some((q, px));
            }
            None
        };
        // What stands behind the eye or far off has no sign to show, and to ask how it goes there costs the most.
        let vorn = -k.get_global_transform().basis.col_c();
        for b in &self.welt.bauten {
            let hin = Vector3::new(b.ort[0] - auge.x, 0., b.ort[1] - auge.z);
            if hin.length_squared() > weit * weit || hin.x * vorn.x + hin.z * vorn.z < auge.y.max(0.) * vorn.y - 30. {
                continue;
            }
            let l = self.welt.lage(b.id);
            use regeln::bauen::Lage as L;
            let zeigt = matches!(l, L::WartetBau(_) | L::KeineHand | L::Fehlt(_) | L::Voll | L::KeinBaum | L::Steht);
            let h = t.haeuser.alle.get(&b.id).map_or(2., |h| h.plan.bau.hoehe * b.fortschritt.max(0.3));
            let mut p = Vector3::new(b.ort[0], self.welt.land.y(b.ort) + h + 0.6, b.ort[1]);
            if self.frage.is_some_and(|f| f.0 == b.id) || self.welt.wird_abgerissen(b.id) {
                setze(p + Vector3::new(0., 0.4, 0.), "knopf", "abriss", 92.);
                continue;
            }
            // Whatever is still being built says so, with a ring for how far it is. Where nothing moves a small sign beside it
            // says why: the good it lacks, a hand, or the moon.
            let baut = !b.fertig() && !b.art.reihe() && (b.kirche.is_none() || b.kirche_baut());
            if baut {
                use regeln::bauen::Warten;
                let ring = setze(p, "ring", &tafel::baustufe(b.fortschritt).to_string(), 60.);
                blasen.extend(ring.map(|(q, px)| (q, px, Wahl::Bau(b.id))));
                let grund = match self.welt.wartet_auf(b) {
                    Some(Warten::Ware(w)) => Some(("ware", tafel::schluessel(w.name()))),
                    Some(Warten::Haende) => Some(("lage", "keinehand".into())),
                    Some(Warten::Nacht) => Some(("lage", "feierabend".into())),
                    None if l == L::KeineHand => Some(("lage", "keinehand".into())),
                    None => None,
                };
                if let Some((ordner, name)) = grund {
                    // Metres to a pixel out there, so that it stays at the rim of the ring near and far.
                    let d = p.distance_to(auge);
                    let px = 60. * (42. / d).clamp(0.62, 1.25) * 2. * d * (k.get_fov().to_radians() / 2.).tan() / gross.y.max(1.);
                    let fehlt = setze(p + k.get_global_basis().col_a() * (0.46 * px), ordner, &name, 30.);
                    blasen.extend(fehlt.map(|(q, px)| (q, px, Wahl::Bau(b.id))));
                }
                p += Vector3::new(0., 2.4, 0.);
            }
            // The one site everybody goes to first.
            if self.welt.zuerst == Some(b.id) && b.fortschritt < 1. {
                setze(p, "knopf", "zuerst", 40.);
            }
            if let Some(a) = anbauumriss::fehlt(&self.welt, b) {
                setze(p, "bau", &tafel::schluessel(a.name()), 44.);
                setze(p, "grund", "anbau_fehlt", 44.);
                continue;
            }
            // No sign means that it runs. That enough lies in store, or who works there, one sees under the mouse.
            if !zeigt
                && !baut
                && self.ueber == Some(b.id)
                && let Some(n) = tafel::lagebild(l)
            {
                setze(p, "lage", n, 44.);
            }
            if zeigt && !baut && !b.art.reihe() {
                if let L::Fehlt(w) | L::WartetBau(w) = l {
                    setze(p, "ware", &tafel::schluessel(w.name()), 44.);
                } else if let Some(n) = tafel::lagebild(l) {
                    setze(p, "lage", n, 44.);
                }
            }
            if let Some((w, _)) = self.kette.filter(|k| b.fertig() && rat::kette(b, k.0) != (false, false)) {
                setze(p + Vector3::new(0., 0.8, 0.), "ware", &tafel::schluessel(w.name()), 50.);
            }
            if b.art == Art::Taverne && self.welt.getuschel().and_then(|g| self.welt.wer(g.mensch)).is_some_and(|m| m.drin == Some(b.id)) {
                setze(p, "knopf", "klatsch", 44.);
            }
            // Blunt axes: it goes on, but slowly.
            if !zeigt && self.welt.bremst(b) > 1. {
                let rechts = k.get_global_basis().col_a();
                // Beside the sign for how it goes, if that is there.
                let p = if self.ueber == Some(b.id) { p + rechts * 1.9 } else { p };
                setze(p, "ware", "werkzeug", 32.);
                setze(p + rechts * 0.55 + Vector3::new(0., 0.45, 0.), "grund", "fehlt", 17.);
            }
            // Guests upstairs, and nothing in the innkeeper's pots.
            if !zeigt && b.art == Art::Gaestehaus && !self.welt.herberge.zimmer.is_empty() && self.welt.kueche(b).1.is_some() {
                setze(p, "grund", "hunger", 36.);
            }
            // What is wrong under this roof hangs there side by side, before anybody has to count it.
            let not = self.not_im_haus(b);
            let rechts = k.get_global_basis().col_a();
            for (i, &(n, px)) in not.iter().enumerate() {
                let q = p + rechts * ((i as f32 - (not.len() as f32 - 1.) / 2.) * 1.5);
                setze(q, "grund", n, if self.ueber == Some(b.id) { px.max(44.) } else { px });
            }
            // Stolen from: the thief, and under the mouse the reasons in a row.
            if let Some(x) = self.welt.bestohlen(b.id) {
                let gruende = [(x.warum.voll, "vollesregal"), (x.warum.dunkel, "dunkel"), (x.warum.unbewacht, "unbewacht")];
                let da: Vec<_> = gruende.into_iter().filter(|g| g.0).map(|g| g.1).collect();
                let hoch = if zeigt { 2.6 } else { 0.6 };
                setze(p + Vector3::new(0., hoch, 0.), "knopf", "dieb", 42.);
                let rechts = k.get_global_basis().col_a();
                for (i, n) in da.iter().enumerate() {
                    let q = p + rechts * ((i as f32 - (da.len() as f32 - 1.) / 2.) * 1.7) + Vector3::new(0., hoch + 1.9, 0.);
                    setze(q, "grund", n, if self.ueber == Some(b.id) || self.wahl == Wahl::Bau(b.id) { 40. } else { 30. });
                }
            } else if b.lehre.is_some_and(|l| self.welt.tag() < l.1 + 2) && !zeigt && self.ueber != Some(b.id) {
                setze(p, "grund", "lehrling", 30.);
            }
        }
        // What the winter asks stands where it happens.
        for o in self.welt.winterlagen().iter().filter(|o| o.wahl.is_none()) {
            let hoch = if o.haus.is_some() { 5.2 } else { 2.6 };
            let (_, (ordner, name)) = texte::winterkopf(o.lage);
            setze(Vector3::new(o.ort[0], self.welt.land.y(o.ort) + hoch, o.ort[1]), ordner, name, 42.);
        }
        // Nobody looks after him, and he gets ideas.
        if let Some(b) = self.welt.vieh.bulle.as_ref().filter(|b| b.lage != regeln::bulle::Lage::Los && self.welt.haende(b.weide) == 0) {
            let o = b.gang.ort;
            let p = Vector3::new(o[0], self.welt.land.y(o) + 2.4, o[1]);
            let rechts = k.get_global_basis().col_a();
            setze(p, "gesicht", "bulle", 40.);
            setze(p + rechts * 0.8 + Vector3::new(0., 0.6, 0.), "lage", "keinehand", 24.);
        }
        // What the village is about right now glows: a sign where it could stand, and over those who want an answer.
        let gemeint = self.welt.gemeint();
        let puls = 1. + 0.13 * (self.uhr * 3.2).sin() as f32;
        let mut gluehen = vec![];
        for g in gemeint.iter().filter(|g| g.mensch.is_none() && self.modus == Modus::Schau) {
            use regeln::einleitung::Lehre;
            let (bild, tu) = match (self.welt.lehre(), g.art) {
                (Some(Lehre::Burgplatz), _) => (("bau", "burg".to_string()), Wunsch::Tu(Befehl::Burg)),
                (_, Some(a)) => (("bau", tafel::schluessel(a.name())), Wunsch::Modus(Modus::Bau(a))),
                (Some(Lehre::Turm), _) => (("knopf", "suche".to_string()), Wunsch::Ausblick(g.ort, self.welt.fremder_rauch().unwrap_or(g.ort))),
                (Some(Lehre::Feuer), _) => (("grund", "warm".to_string()), Wunsch::Tu(Befehl::Anzuenden)),
                _ => continue,
            };
            let hoch = if self.welt.lehre() == Some(Lehre::Turm) { 11. } else { 2.2 };
            let p = Vector3::new(g.ort[0], self.welt.land.y(g.ort) + hoch, g.ort[1]);
            gluehen.extend(setze(p, bild.0, &bild.1, 54. * puls).map(|(q, px)| (q, px, tu)));
        }
        // In the morning one sees what was decided the day before.
        for (tat, o) in self.welt.gestern() {
            use regeln::stunde::Tat;
            let (ordner, name) = match tat {
                Tat::Haus | Tat::Geholfen => ("grund", "dank"),
                Tat::Zelt => ("grund", "warm"),
                Tat::Wort => ("grund", "wort"),
                Tat::Gestohlen => ("grund", "fehlt"),
                Tat::Verjagt => ("grund", "sicher"),
                Tat::Getauscht => ("knopf", "markt"),
            };
            setze(Vector3::new(o[0], self.welt.land.y(o) + 3.4, o[1]), ordner, name, 34.);
        }
        let abend = self.welt.stunde() > 18.;
        let gezeigt = self.welt.gezeigt();
        // One thing at a time: while a step of the first hour is open, no other sign asks for a click.
        let griffe = if self.welt.lehre().is_some() { vec![] } else { rat::griffe(&self.welt) };
        // Glad or cross about what the lord has just said: the whole house shows it, and it goes with them.
        for r in self.welt.regungen() {
            let Some(mut p) = t.leute.ort(r.mensch).filter(|_| self.welt.wer(r.mensch).is_some_and(|m| m.drin.is_none())) else { continue };
            let rest = (r.bis - self.welt.spielzeit()) as f32;
            p.y += 2.1 + 0.12 * (self.uhr * 2.4 + r.mensch as f32).sin() as f32;
            setze(p, "grund", if r.froh { "dank" } else { "groll" }, 38. * (rest / 1.5).clamp(0.2, 1.));
        }
        for m in &self.welt.leute {
            let meister = self.welt.meister_wartet().find(|x| x.mensch == m.id);
            let gewerk = meister.map(|x| tafel::schluessel(x.art.name()));
            let griff;
            let zeichen = if let Some(g) = &gewerk {
                ("bau", g.as_str(), 46.)
            } else if let Some(froh) = self.welt.einzug_freut(m) {
                ("grund", if froh { "dank" } else { "groll" }, 42.)
            } else if self.welt.hausfrage().is_some_and(|f| f.paar.contains(&m.haushalt)) && self.welt.sprecher(m.haushalt) == Some(m.id) {
                ("bau", "wohnhaus", 44.)
            } else if (abend || self.welt.lagerplatz()) && self.welt.bitten.iter().any(|b| b.mensch == m.id && b.stand == Bittstand::Offen) {
                ("knopf", "wunsch", 42.)
            } else if let Some(v) = self.welt.vorfall_fragt().filter(|v| v.mensch == m.id) {
                ("knopf", tafel::antwort::blase(v.was), 44.)
            } else if let Some(g) = self.welt.gelegenheiten().iter().find(|g| g.mensch == m.id) {
                // The red one only for the last quarter of its time.
                ("knopf", if g.rest().is_some_and(|r| r.0 < 0.25 * r.1) { "anliegen" } else { "frage" }, 42.)
            } else if self.welt.getuschel().is_some_and(|g| g.mensch == m.id) {
                ("knopf", "klatsch", 40.)
            } else if self.welt.trotzt(m.id) {
                ("grund", "wortbruch", 42.)
            } else if self.welt.bitten.iter().any(|b| b.mensch == m.id && b.dank) {
                ("ware", "taler", 32.)
            } else if m.krank && m.tot.is_none() {
                ("grund", "krank", 30.)
            } else if matches!(m.rolle, Rolle::Haendler(_)) {
                ("knopf", "markt", 36.)
            } else if self.welt.gehoerter_dieb(m) {
                // The dogs know where he is, so does the lord. Pointed at he is plain to see.
                ("knopf", "dieb", if gezeigt { 44. } else { 34. })
            } else if let Some(h) = griffe.iter().find(|h| h.wer == m.id) {
                // Quieter than a question: it will also do without an answer.
                griff = rat::griffzeichen(&self.welt, h)[1].clone();
                (griff.0, griff.1.as_str(), 32.)
            } else if self.wahl == Wahl::Mensch(m.id) || self.unter.is_some_and(|u| abstand([u.x, u.z], m.ort) < 1.6) {
                // Under the mouse one sees what weighs on somebody.
                let lernt = m.arbeit.and_then(|a| self.welt.bau(a)).and_then(|b| b.lehre).is_some_and(|l| l.0 == m.id && self.welt.tag() < l.1 + 2);
                if self.welt.haushalt(m.haushalt).is_some_and(|h| h.trauer > 0.1) && m.rolle == Rolle::Dorf {
                    ("grund", "trauer", 34.)
                } else if lernt {
                    ("grund", "lehrling", 34.)
                } else {
                    continue;
                }
            } else {
                continue;
            };
            let Some(mut p) = t.leute.ort(m.id) else { continue };
            p.y += if m.wer == regeln::leute::Wer::Kind { 1.5 } else { 2. };
            // The sign over somebody belongs to them, whatever house stands behind it.
            let px = zeichen.2 * if gemeint.iter().any(|g| g.mensch == Some(m.id)) { puls } else { 1. };
            blasen.extend(setze(p, zeichen.0, zeichen.1, px).map(|(q, px)| (q, px, Wahl::Mensch(m.id))));
        }
        if self.modus == Modus::Zug {
            for o in self.entwurf.tore() {
                setze(Vector3::new(o[0], self.welt.land.y(o) + 6.2, o[1]), "bau", "tor", 46.);
            }
        }
        for a in self.welt.adern.iter().filter(|a| a.menge > 0 && (self.bodenschau || a.auftrag)) {
            let p = Vector3::new(a.ort[0], self.welt.land.y(a.ort) + 1.2, a.ort[1]);
            setze(p, "ware", &tafel::schluessel(a.was.name()), 48.);
        }
        if self.bodenschau {
            for (o, w) in &t.schau.zeichen {
                setze(Vector3::new(o[0], self.welt.land.y(*o) + 1.2, o[1]), "ware", &tafel::schluessel(w.name()), 58.);
            }
        }
        // How it stands with those who fight. What the shield must keep clear of: these signs, and the faces below.
        let mut belegt = vec![];
        if self.welt.gefecht() {
            let ruht = |b: u32| self.welt.banden.iter().any(|x| x.id == b && x.ruht() && !x.verfolgt);
            for m in &self.welt.leute {
                let kaempft = m.gegner.is_some() || matches!(m.rolle, Rolle::Raeuber(b) if !ruht(b)) || self.welt.ist_wache(m);
                let Some(p) = t.leute.ort(m.id).filter(|p| kaempft && !k.is_position_behind(*p)) else { continue };
                let kopf = k.unproject_position(p + Vector3::UP * 1.75);
                let hoch = (k.unproject_position(p) - kopf).length();
                let px = (hoch * 0.42).clamp(30., 46.);
                let bild = truppe::leben(&self.welt, m, &mut t.hinweise);
                let oben = if bild.is_some() { px * 0.5 + 8. } else { 0. };
                // Bow, spear and helmet reach above the head.
                let q = kopf - Vector2::new(0., hoch * 0.07 + 3.);
                if let Some(b) = bild {
                    aus.push((p.distance_to(auge), (q, Some(b), px)));
                }
                let breit = (hoch * 0.34).max(18.);
                belegt.push(Rect2::new(q - Vector2::new(breit, oben), Vector2::new(2. * breit, oben + hoch * 0.7)));
            }
        }
        aus.extend(self.heermarken(t));
        // Where the wall is threatened stands a shield. Out of sight, it waits at the edge of the picture on that side.
        let mut alarm: Vec<(u32, Vector2, Ort, usize)> = vec![];
        belegt.extend(t.tafel.verstellt());
        for (id, o, koepfe) in self.welt.brennpunkte() {
            // Over a gate it has to clear the roof, over people a good metre of air.
            let tor = self.welt.bauten.iter().any(|b| b.art == Art::Tor && abstand(b.ort, o) < 0.1);
            let p = Vector3::new(o[0], self.welt.land.y(o) + if tor { 7. } else { 3.3 }, o[1]);
            let mitte = gross / 2.;
            let mut q = k.unproject_position(p);
            if k.is_position_behind(p) {
                q = mitte - (q - mitte).normalized_or_zero() * gross.x;
            }
            // Room for the bars above and below and the messages on the right.
            let (oben, unten) = (Vector2::new(60., 210.), gross - Vector2::new(390., 130.));
            let m = (oben + unten) / 2.;
            let d = q - m;
            let halb = (unten - oben) / 2.;
            let zu = (d.x.abs() / halb.x).max(d.y.abs() / halb.y).max(1.);
            let an = m + d / zu;
            let an = if zu > 1. { an } else { an - Vector2::new(0., 42.) };
            // The bar in the middle is flat, there it may go higher.
            let platz = truppe::freier_platz(an, 50., &belegt, |p| {
                let y = if p.x > 380. && p.x < gross.x - 440. { if self.tempo == 0. { 165. } else { 120. } } else { oben.y };
                p.x > oben.x && p.x < unten.x && p.y > y && p.y < unten.y
            });
            // It glides, or it would jump with every step they take.
            let wo = self.schild.iter().find(|s| s.0 == id && (s.1 - platz).length() < 260.).map_or(platz, |s| s.1.lerp(platz, 0.14));
            // Two lots at two gates, two shields.
            belegt.push(Rect2::new(wo - Vector2::new(42., 42.), Vector2::new(84., 84.)));
            alarm.push((id, wo, o, koepfe));
        }
        aus.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut aus: Vec<_> = aus.into_iter().map(|a| a.1).collect();
        self.anbauten.zeichen(&self.welt, self.maus, &mut aus);
        t.tafel.schweben(&aus);
        // What is said over a head stands above the sign there.
        let mut worte = vec![];
        for s in self.welt.sprueche() {
            let Some(mut p) = t.leute.ort(s.mensch).filter(|_| self.welt.wer(s.mensch).is_some_and(|m| m.drin.is_none())) else { continue };
            p.y += 2.1;
            if k.is_position_behind(p) || p.distance_to(auge) > 90. {
                continue;
            }
            let q = k.unproject_position(p);
            if (0. ..gross.x).contains(&q.x) && (90. ..gross.y).contains(&q.y) {
                worte.push((s.mensch, q - Vector2::new(0., 44.), texte::spruch(s)));
            }
        }
        t.tafel.sprechen(&worte, gross);
        (self.blasen, self.gluehen) = (blasen, gluehen);
        t.tafel.warnen(&alarm.iter().map(|a| (a.1, a.3)).collect::<Vec<_>>());
        self.schild = alarm;
    }
}
