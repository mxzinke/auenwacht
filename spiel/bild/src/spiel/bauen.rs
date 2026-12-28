//! What the hand holds and puts down: houses, rows, roads, walls, the axe.
use crate::*;

/// Where a house in the hand would stand, and for which question that is the answer.
pub(crate) type Handmerk = ((u32, Art, Ort, Option<f32>, usize), (Ort, f32, bool));
/// What the ground says to the house in the hand: what is in the way, or how one gets from there to the house it belongs to.
#[derive(Default)]
pub(crate) struct Auskunft {
    pub nein: Option<regeln::bauen::Hindernis>,
    pub weg: Option<(u32, Vec<Ort>)>,
}
impl Spiel {
    /// What so many pieces cost, and what of it is not there.
    pub(crate) fn preis(&self, a: Art, n: u16) -> Vec<(u8, u16, bool)> {
        if n == 0 {
            return vec![];
        }
        let preis = regeln::ring::kosten(a, self.welt.neue_stufe()).map_or(a.plan().preis, |k| k.0);
        let taler = (a.taler() > 0).then_some((u8::MAX, a.taler() as u16, false));
        preis.iter().map(|&(w, k)| (w as u8, k * n, self.welt.gezaehlt(w)[0] < (k * n) as u32)).chain(taler).collect()
    }
    /// Whoever turns to something else has no tool in the hand any more.
    pub(crate) fn weglegen(&mut self) {
        (self.modus, self.dreh, self.gedrueckt) = (Modus::Schau, None, None);
        self.linie.clear();
    }
    /// The proposal for a spot of ground goes once one has moved on.
    pub(crate) fn vorschlag_noch(&mut self, t: &Teile, wo: Option<Vector2>) {
        let (Wahl::Platz(o), Some(p)) = (self.wahl, wo) else { return };
        let b = t.kamera.soll;
        let g = t.tafel.wurzel.get_size();
        let weit = self.strecke.is_none() && abstand(o, [b.x, b.z]) > b.weit * 0.75;
        if weit || p.x < 0. || p.y < 0. || p.x > g.x || p.y > g.y {
            self.wahl = Wahl::Nichts;
            self.strecke = None;
        }
    }
    /// The button came up over the world.
    pub(crate) fn los(&mut self, gedrueckt: Option<Ort>, ort: Option<Ort>, zieht: bool) {
        let gemalt = std::mem::take(&mut self.pinsel);
        if zieht {
            self.fuehrung.rahmen = None;
        }
        if !zieht && self.modus == Modus::Schau && self.schild_getroffen() {
            return;
        }
        if !zieht
            && matches!(self.modus, Modus::Schau | Modus::Wache | Modus::Posten(_))
            && let Some(ids) = self.faehnchen_unter_maus()
        {
            // Back to the rounds.
            let _ = self.welt.befehl(Befehl::Wache(ids, None));
            return self.klick("command");
        }
        if !zieht && regeln::strasse::laenge(&gemalt) <= 3. && matches!(self.modus, Modus::Schau | Modus::Heer) && self.heerklick() {
            return;
        }
        // A line drawn by hand: a new road, or the glowing one goes on.
        if regeln::strasse::laenge(&gemalt) > 3. {
            match (&mut self.strecke, self.modus) {
                (Some(s), Modus::Schau) => s.weiter(&self.welt, &gemalt),
                _ => self.strecke = Some(strecke::Strecke::neu(&self.welt, vec![self.welt.freihand(&gemalt)], false)),
            }
            self.zeig_strecke(gemalt[gemalt.len() - 1]);
            return self.klick("knopf");
        }
        match self.modus {
            Modus::Bruecke(decke) if !zieht => {
                if let Some(p) = ort {
                    self.bruecke_bauen(p, decke);
                }
            }
            Modus::Reihe(Art::Weg) => {
                let Some(o) = ort else { return };
                if let Some(z) = self.vorschau() {
                    self.strecke = Some(strecke::Strecke::neu(&self.welt, vec![z], false));
                    self.zeig_strecke(o);
                } else {
                    self.linie = vec![o];
                }
                self.klick("knopf");
            }
            Modus::Bau(art) => {
                let Some(p) = gedrueckt else { return };
                let (o, d, gut) = self.hand(art, p);
                let gedreht = self.dreh.take().is_some();
                let befehl = if art == Art::Kapelle && self.welt.versetzbare_kapelle().is_some() { Befehl::KapelleVersetzen(o, d) } else { Befehl::Bau { art, ort: o, dreh: d } };
                if !gut || self.welt.befehl(befehl).is_err() {
                    // A click on somebody, or on a house, wants them and not the tool.
                    let Some(t) = self.leihe() else { return };
                    let wen = self.treffer(&t);
                    self.teile = t.zurueck();
                    if !gut && !gedreht && matches!(wen, Wahl::Mensch(_) | Wahl::Bau(_)) {
                        self.weglegen();
                        self.wahl = wen;
                        return self.klick("knopf");
                    }
                    // Why not stands beside the mouse already.
                    texte::vergeblich();
                    return self.klick("fehler");
                }
                self.klick("bauplatz");
                // Of fields and houses one wants several: they stay in the hand until the right button. Not the very first one:
                // whoever is still learning wants to see it being built.
                let erstes = self.welt.wird_gelehrt() && self.welt.bauten.iter().filter(|b| b.art == art).count() < 2;
                if erstes || !matches!(art, Art::Acker | Art::Wohnhaus) {
                    self.modus = Modus::Schau;
                }
            }
            Modus::Reihe(art) => {
                let Some(o) = ort else { return };
                let n = self.linie.len();
                if n > 0 && abstand(self.linie[n - 1], o) > 1.5 {
                    self.linie.push(o);
                    let p = self.linie[n - 1..].to_vec();
                    let gut = self.welt.befehl(Befehl::Reihe { art, punkte: p });
                    self.klick(if matches!(gut, Ok(()) | Err(regeln::bauen::Nein::Luecke)) { "stone" } else { "fehler" });
                    // Nothing at all: the reason hangs at the mouse. A gap is worth a word of its own.
                    if gut == Err(regeln::bauen::Nein::Luecke) {
                        self.rufe(texte::nein(regeln::bauen::Nein::Luecke));
                    }
                    if art == Art::Tor {
                        self.modus = Modus::Schau;
                        self.linie.clear();
                    }
                }
            }
            Modus::Revier(id) => {
                if let Some(o) = ort {
                    let gut = self.welt.befehl(Befehl::Revier(id, o)).is_ok();
                    self.klick(if gut { "knopf" } else { "fehler" });
                    if gut {
                        self.modus = Modus::Schau;
                    }
                }
            }
            Modus::Zug if self.entwurf.lass_los() => self.klick("knopf"),
            _ if zieht => {}
            Modus::Zug => {
                let Some(o) = ort else { return };
                let laut = if self.entwurf.klick(&self.welt, o) { "knopf" } else { "fehler" };
                self.klick(laut);
            }
            Modus::Posten(id) => {
                if let Some(o) = ort {
                    self.stelle_auf(id, o);
                    self.modus = Modus::Schau;
                }
            }
            Modus::Wache => {
                if let Some(z) = self.feind_unter_maus() {
                    self.angreifen(z);
                } else if let Some(o) = ort {
                    let ids: Vec<u32> = self.welt.dorf().filter(|m| self.welt.ist_wache(m)).map(|m| m.id).collect();
                    if self.schicke(ids, o) {
                        self.modus = Modus::Schau;
                    }
                }
            }
            modus => {
                if let Some((p, weg)) = self.anbau_unter_maus() {
                    let gut = self.welt.anbau_klick(p, weg);
                    return self.klick(if !gut {
                        "fehler"
                    } else if weg {
                        "swipe"
                    } else {
                        "bauplatz"
                    });
                }
                // What glows is what one means to click on.
                let hier = |g: &&(Vector2, f32, Wunsch)| (self.maus.x - g.0.x).abs() < g.1 * 0.6 && (-0.1 * g.1..1.1 * g.1).contains(&(g.0.y - self.maus.y));
                if let Some(tu) = self.gluehen.iter().find(hier).filter(|_| modus == Modus::Schau).map(|g| g.2.clone()) {
                    self.post.borrow_mut().push(tu);
                    return;
                }
                let Some(t) = self.leihe() else { return };
                let wahl = if modus == Modus::Schau && !self.auf_strecke() {
                    let (wahl, name) = self.benannt(&t);
                    self.hinweis.klick(self.maus, name);
                    wahl
                } else {
                    self.treffer(&t)
                };
                self.teile = t.zurueck();
                // Whoever turns to the village again has finished choosing.
                if modus == Modus::Schau {
                    self.gruppe = None;
                }
                // Whoever happens to walk along the glowing road does not catch the click meant for it.
                if modus == Modus::Schau && matches!(wahl, Wahl::Platz(_) | Wahl::Mensch(_)) && self.auf_strecke() {
                    let laut = self.lege_strasse(None);
                    return self.klick(laut);
                }
                let auswahl = if self.blatt_geschlossen { "" } else { "knopf" };
                if let (Modus::Schau, Wahl::Platz(o)) = (modus, wahl) {
                    if self.welt.erlaubt(Art::Weg) && self.pfad_bei(o, 1.7) {
                        self.zeig_strecke(o);
                        return self.klick(auswahl);
                    }
                    if self.strecke.take().is_some() {
                        self.wahl = Wahl::Nichts;
                        return self.klick(auswahl);
                    }
                }
                match (modus, wahl) {
                    (Modus::Abriss, Wahl::Bau(id)) => {
                        let laut = self.abreissen(id);
                        self.klick(laut);
                    }
                    (Modus::Versetzen(m), Wahl::Bau(id)) => {
                        if self.setze_um(m, id) {
                            self.modus = Modus::Schau;
                        }
                    }
                    // A road: which stretch, and what comes back, stands on its own card.
                    (Modus::Abriss, Wahl::Platz(o)) if self.pfad_bei(o, 1.7) && self.strecke.as_ref().is_some_and(|s| s.angebot.fest > 0) => {
                        self.zeig_strecke(o);
                        self.klick("knopf");
                    }
                    (Modus::Abriss, w) => {
                        self.strecke = None;
                        self.rufe(if matches!(w, Wahl::Mensch(_)) { "Wähle zum Abreißen ein Gebäude." } else { "Hier steht kein Gebäude zum Abreißen." });
                        self.klick("fehler");
                    }
                    (Modus::Versetzen(_), _) => self.klick("fehler"),
                    (_, w) => {
                        self.zuhoeren(w);
                        self.wahl = if matches!((w, self.wahl), (Wahl::Platz(_), Wahl::Bau(_) | Wahl::Mensch(_) | Wahl::Zelt(_) | Wahl::Platz(_) | Wahl::Ader(_) | Wahl::Gebiet(_)))
                        {
                            Wahl::Nichts
                        } else {
                            w
                        };
                        // In a fight one points at many, and the field has to stay in view.
                        if modus == Modus::Schau && !self.welt.gefecht() {
                            self.geh_mit(w);
                        }
                        self.klick(auswahl);
                    }
                }
            }
        }
    }
    /// Is the mouse on the road that glows?
    pub(crate) fn auf_strecke(&self) -> bool {
        self.strecke.as_ref().zip(self.unter).is_some_and(|(s, u)| s.weit([u.x, u.z]) < 2.)
    }
    /// Keeps the net at hand, so that a click on a trail need not wait for it. A trail is trodden slowly: every few seconds will do.
    pub(crate) fn netz_pflegen(&mut self) {
        if let Some(Ok(n)) = heil::bote(&mut self.netzbote, false) {
            self.netz.1 = n;
        }
        let stand = self.welt.land.stand + 1;
        if self.netzbote.is_some() || self.netz.0 == stand || self.netz.0 != 0 && (self.uhr - self.netz_uhr).abs() < 3. || !self.welt.erlaubt(Art::Weg) {
            return;
        }
        let grund = self.welt.wegegrund();
        let (hin, her) = std::sync::mpsc::channel();
        std::thread::spawn(move || hin.send(grund.netz()));
        (self.netz.0, self.netz_uhr, self.netzbote) = (stand, self.uhr, Some(her));
    }
    pub(crate) fn netz(&mut self) {
        if self.netz.0 == 0 {
            self.netz_pflegen();
        }
        if self.netz.1.kanten.is_empty()
            && let Some(Ok(n)) = heil::bote(&mut self.netzbote, true)
        {
            self.netz.1 = n;
        }
    }
    /// Picks the stretch of trail or road that runs past here.
    pub(crate) fn pfad_bei(&mut self, o: Ort, weit: f32) -> bool {
        self.netz();
        let z = self.welt.wegstueck(&self.netz.1, o).filter(|z| regeln::strasse::naechster(z, o).0 < weit);
        let da = z.is_some();
        if let Some(z) = z {
            self.strecke = Some(strecke::Strecke::neu(&self.welt, vec![z], false));
        }
        da
    }
    pub(crate) fn zeig_strecke(&mut self, o: Ort) {
        (self.modus, self.wahl) = (Modus::Schau, Wahl::Platz(o));
        self.linie.clear();
        self.zeig_hin(self.wahl);
    }
    /// With the road tool in hand: the way from the first click to here, or the trail under the mouse.
    pub(crate) fn vorschau(&mut self) -> Option<Vec<Ort>> {
        let u = self.unter.map(|u| [u.x, u.z])?;
        match self.linie.first() {
            Some(&l) => {
                if abstand(self.trasse.0, u) > 0.7 || self.trasse.1.is_empty() {
                    self.trasse = (u, self.welt.trasse(l, &[u]).unwrap_or_default());
                }
                Some(self.trasse.1.clone()).filter(|z| regeln::strasse::laenge(z) > 1.5)
            }
            None => {
                self.trasse.1.clear();
                self.netz();
                self.welt.wegstueck(&self.netz.1, u).filter(|z| regeln::strasse::naechster(z, u).0 < 1.7)
            }
        }
    }
    /// The glowing stretch is staked out. Returns the sound.
    pub(crate) fn lege_strasse(&mut self, decke: Option<regeln::Decke>) -> &'static str {
        let Some(s) = self.strecke.take() else { return "fehler" };
        self.wahl = Wahl::Nichts;
        let decke = decke.or(s.angebot.erste().map(|p| p.decke)).unwrap_or_default();
        match self.welt.befehl(Befehl::Strasse { zuege: s.zuege, decke }) {
            Ok(()) | Err(regeln::bauen::Nein::Luecke) => "stone",
            Err(n) => {
                self.rufe(texte::nein(n));
                "fehler"
            }
        }
    }
    /// The drawn line becomes a row of sites.
    /// Staking out a whole ring takes the rules several pictures: they do it on a copy, and time stands still meanwhile.
    pub(crate) fn ziehe_mauer(&mut self) {
        let e = &self.entwurf;
        if e.punkte.len() < 2 {
            return self.klick("fehler");
        }
        let befehl = Befehl::Zug { punkte: e.punkte.clone(), zu: e.zu };
        let mut welt = self.welt.clone();
        let (hin, her) = std::sync::mpsc::channel();
        self.vermesser = Some(her);
        let faellt = heil::faellt("Mauer");
        std::thread::spawn(move || {
            assert!(!faellt, "Mauer stolpert, weil eine Spur es so will");
            let wie = welt.befehl(befehl);
            hin.send((welt, wie))
        });
    }
    /// Takes over what the rules have worked out beside the game.
    pub(crate) fn vermessen(&mut self, warten: bool) {
        let (welt, wie) = match heil::bote(&mut self.vermesser, warten) {
            None => return,
            // Only the copy is lost. The village goes on as before, and the line still lies there.
            Some(Err(())) => {
                self.rufe("Die Mauer konnte nicht geplant werden. Zieh sie noch einmal.");
                return self.klick("fehler");
            }
            Some(Ok(da)) => da,
        };
        if let Err(n) = wie {
            // The bar says why already.
            if n == regeln::bauen::Nein::Luecke || self.entwurf.zug.as_ref().is_none_or(|z| z.nein.is_none()) {
                self.rufe(texte::nein(n));
            }
            if n != regeln::bauen::Nein::Luecke {
                return self.klick("fehler");
            }
        }
        self.klick("stone");
        let alt = std::mem::replace(&mut *self.welt, welt);
        std::thread::spawn(move || drop(alt));
        (self.modus, self.entwurf) = (Modus::Schau, Default::default());
    }
    /// What is only staked out goes at once; a wall that stands wants a second click.
    pub(crate) fn mauer_weg(&mut self) -> &'static str {
        let id = match self.wahl {
            Wahl::Bau(id) => id,
            _ => return "fehler",
        };
        if self.doppelt(id) {
            return "";
        }
        let gefragt = self.frage.take().is_some_and(|f| f.0 == id);
        let baut = self.welt.bauten.iter().any(|b| b.wehr.as_ref().is_some_and(|w| w.steht.is_none()) && b.fortschritt < 1. && !b.abriss);
        if !baut && !gefragt {
            self.frage = Some((id, self.uhr));
            self.fragt("Noch ein Klick und Ihr reißt die ganze Mauer samt Türmen ab. Ich schau so lang weg.".into());
            return "tafelAuf";
        }
        let _ = self.welt.befehl(Befehl::MauerWeg);
        self.wahl = Wahl::Nichts;
        "groan"
    }
    /// The second half of a double click is no answer to a question nobody has read yet.
    fn doppelt(&mut self, id: u32) -> bool {
        let alt = std::mem::replace(&mut self.axt, (id, self.uhr));
        alt.0 == id && self.uhr - alt.1 < 0.45
    }
    /// What is lived in or full wants a second click on the same house. Returns the sound.
    pub(crate) fn abreissen(&mut self, id: u32) -> &'static str {
        if self.doppelt(id) {
            return "";
        }
        if !self.welt.reissbar(id) {
            self.rufe(if self.welt.bau(id).is_some_and(|b| b.art == Art::Burg) { "Die Burg kannst du nicht abreißen." } else { "Dieses Gebäude kannst du nicht abreißen." });
            return "fehler";
        }
        let gefragt = self.frage.take().is_some_and(|f| f.0 == id);
        let steht = self.welt.bau(id).is_some_and(|b| !b.abriss) && !self.welt.wird_abgerissen(id);
        if steht && !gefragt && self.welt.will_frage(id) {
            self.frage = Some((id, self.uhr));
            self.fragt(texte::abriss_frage(&self.welt, id));
            return "tafelAuf";
        }
        let gut = self.welt.befehl(Befehl::Abriss(id));
        if let Err(n) = gut {
            self.rufe(texte::nein(n));
            return "fehler";
        }
        if self.welt.bau(id).is_some_and(|b| b.fertig()) {
            self.sagt(texte::abriss(&self.welt, id, !steht), 9.);
        }
        if steht { "groan" } else { "knopf" }
    }
    /// Something large asks once when a ware is missing or when it takes more than half of what lies there.
    pub(crate) fn fragt_nach(&mut self, b: &Befehl) -> bool {
        let w = &self.welt;
        let (was, preis) = match b {
            Befehl::Burg => (tafel::Vorsatz::Burg, w.burg_naechstes().map_or(vec![], |a| a.plan().preis.to_vec())),
            Befehl::Ausbau => (tafel::Vorsatz::Mauer, w.ausbau().map_or(vec![], |a| a.1.paare().collect())),
            Befehl::Kirche(k) => (tafel::Vorsatz::Kirche(*k), vec![]),
            _ => return false,
        };
        if self.will.take().is_some_and(|f| f.0 == was) {
            self.teile.iter_mut().for_each(|t| t.tafel.ruf_weg());
            return false;
        }
        let taler = w.kirchenangebot().into_iter().find(|a| matches!(b, Befehl::Kirche(k) if *k == a.0)).map_or(0, |a| a.1);
        let da = |x: Ware| w.gezaehlt(x)[0];
        let fehlt: Vec<String> = preis.iter().filter(|p| da(p.0) < p.1 as u32).map(|p| texte::stueck(p.1 as u32 - da(p.0), p.0)).collect();
        let viel: Vec<&str> = preis.iter().filter(|p| da(p.0) < 2 * p.1 as u32).map(|p| p.0.name()).chain((taler * 2 > w.taler).then_some("Taler")).collect();
        let wort = if !fehlt.is_empty() {
            format!("Für den Bau brauchst du noch {}. Klick noch einmal, um trotzdem anzufangen.", texte::und(&fehlt.iter().map(String::as_str).collect::<Vec<_>>()))
        } else if !viel.is_empty() {
            format!("Von diesen Vorräten verbrauchst du mehr als die Hälfte: {}. Klick zur Bestätigung noch einmal.", texte::und(&viel))
        } else {
            return false;
        };
        self.will = Some((was, self.uhr));
        self.rufe(&wort);
        true
    }
    /// Before the second click. When Wendelin is told to be quiet the question stands beside the mouse.
    fn fragt(&mut self, was: String) {
        if let Some(t) = &mut self.teile {
            t.tafel.aushang.zu();
        }
        if self.vogt { self.sagt(was, 9.) } else { self.rufe("Klick noch einmal, um den Abriss zu bestätigen.") }
    }
    /// Where the house in the hand would stand.
    pub(crate) fn hand(&self, art: Art, o: Ort) -> (Ort, f32, bool) {
        // Ground, pointer and price all ask in the same picture.
        let frage = (self.bildzahl, art, o, self.dreh, self.welt.bauten.len());
        if let Some(m) = self.handmerk.get().filter(|m| m.0 == frage) {
            return m.1;
        }
        let h = self.hand_neu(art, o);
        self.handmerk.set(Some((frage, h)));
        h
    }
    /// Asked by the sign at the mouse and by the ground in the same picture, and found out anew only when something has moved.
    pub(crate) fn auskunft(&self, art: Art, (o, d, gut): (Ort, f32, bool)) -> std::rc::Rc<Auskunft> {
        let frage = (art, o.map(f32::to_bits), d.to_bits(), gut, self.welt.bauten.len(), self.welt.land.gestalt);
        if let Some((f, a)) = &*self.auskunft.borrow()
            && *f == frage
        {
            return a.clone();
        }
        let a = std::rc::Rc::new(match art {
            Art::Tor => Auskunft::default(),
            _ if !gut => Auskunft { nein: self.welt.hindernis_bei(art, o, d), weg: None },
            _ if art.anbau() => Auskunft { nein: None, weg: self.welt.verbindung(art, o, d) },
            _ => Auskunft::default(),
        });
        *self.auskunft.borrow_mut() = Some((frage, a.clone()));
        a
    }
    fn hand_neu(&self, art: Art, o: Ort) -> (Ort, f32, bool) {
        if let Some(d) = self.dreh {
            return (o, d, self.welt.platz_in_der_hand(art, o, d));
        }
        if art == Art::Tor {
            return match self.welt.tor_moeglich(o) {
                Some((_, a, b, d, _)) => ([(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.], d, true),
                None => (o, 0., false),
            };
        }
        setze_hin(&self.welt, art, o, &self.plaetze)
    }
}
