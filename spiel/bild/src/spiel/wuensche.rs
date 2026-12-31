//! What the panels wish for, carried out in one place.
use crate::ablage::{Anlass, Fremd, Partie};
use crate::*;

impl Spiel {
    pub(crate) fn raten(&mut self) {
        let r = rat::rat(&self.welt);
        // Only the first of its kind is news; the third house is not.
        self.auftrag = r.art.filter(|a| self.welt.bauten.iter().all(|b| b.art != *a));
        if let Some(t) = &mut self.teile {
            t.tafel.vogt_sagt = Some((Spruch::Rat, 45.));
            t.tafel.aushang.zu();
            t.tafel.sofort();
        }
    }
    pub(crate) fn wuensche(&mut self) {
        if self.schreibt.as_ref().is_some_and(|s| s.is_finished()) {
            self.warte_auf_sicherung();
        }
        self.vermessen(false);
        self.netz_pflegen();
        if self.vermesser.is_some() {
            return;
        }
        if let Some(um) = self.abschied {
            // The words stay long enough to be read, and nobody clicks any more.
            self.post.borrow_mut().clear();
            if self.uhr >= um {
                self.base().get_tree().quit();
            }
            return;
        }
        // Whoever thinks that long has thought better of it.
        self.frage.take_if(|f| self.uhr - f.1 > 7.);
        self.will.take_if(|f| self.uhr - f.1 > 7.);
        let mut alle: Vec<Wunsch> = self.post.borrow_mut().drain(..).collect();
        if self.uhr - self.blatt_seit < 0.4 {
            alle.retain(|w| !matches!(w, Wunsch::Laden(_) | Wunsch::Neu(_) | Wunsch::Nochmal | Wunsch::Ohne));
        }
        if let Some(w) = alle.iter().find(|w| matches!(w, Wunsch::Nochmal | Wunsch::Ohne)).cloned() {
            alle = self.beantwortet(matches!(w, Wunsch::Ohne)).into_iter().collect();
        }
        let schon_gehoert = self.gleich.is_some();
        if let Some((w, noch)) = self.gleich.take() {
            if noch > 0 || !self.ist_vorgelesen() {
                self.gleich = Some((w, noch.saturating_sub(1)));
                return;
            }
            alle = vec![w];
        } else if let Some(w) = alle.iter().find(|w| matches!(w, Wunsch::Laden(_) | Wunsch::Neu(_) | Wunsch::Messen(_) | Wunsch::Grafik(_) | Wunsch::Kanten(_))).cloned() {
            // The village goes onto the shelf before anything falls over it: if that fails one is still in the middle of it.
            let warum = match w {
                Wunsch::Laden(i) => Some(Anlass::Laden(i)),
                Wunsch::Neu(_) => Some(Anlass::NeuesDorf),
                Wunsch::Messen(_) => Some(Anlass::Messen),
                _ => None,
            };
            if warum.is_some_and(|a| !self.verlasse(a, &w)) {
                return;
            }
            let mit_vorhang = self.sanft && !matches!(w, Wunsch::Grafik(_) | Wunsch::Kanten(_));
            if mit_vorhang {
                // Nobody waits for the town behind the title any more.
                self.umzug = None;
                self.vorhang_zu(matches!(w, Wunsch::Laden(_)));
                self.lies_vor(&w);
            } else if let Some(t) = &mut self.teile {
                t.tafel.moment(
                    match w {
                        Wunsch::Neu(_) => "Wir packen den Wagen",
                        Wunsch::Messen(_) => "Messen",
                        // Every surface is made anew for it, on a small machine that takes a while.
                        Wunsch::Grafik(_) | Wunsch::Kanten(_) => "Wir mischen neue Farben",
                        _ => "Wir fegen kurz durch",
                    },
                    ("lage", "wartet"),
                );
            }
            profil::lademarke(&format!("KLICK {w:?}"));
            self.gleich = Some((w, 1));
            if !mit_vorhang {
                self.klick("knopf");
            }
            return;
        }
        // What needs a village waits for it.
        if self.teile.is_none() {
            use Wunsch::*;
            let (jetzt, dann) = alle.into_iter().partition(|w| {
                matches!(
                    w,
                    Laden(_)
                        | Neu(_)
                        | Loeschen(_)
                        | Messen(_)
                        | Blatt(_)
                        | Buch(_)
                        | BuchZurueck
                        | Wuerfeln
                        | Ende
                        | Fenster(_)
                        | Reiter(_)
                        | Jahresblatt
                        | Vogt
                        | Zeichenfaden
                        | Ton(_)
                        | Musik(_)
                        | Stimmen(_)
                        | Schein
                        | Blut
                        | Beben
                        | Wischen
                        | Strom(_)
                        | Schrift(_)
                )
            });
            alle = jetzt;
            self.post.borrow_mut().extend::<Vec<_>>(dann);
        }
        if alle.is_empty() {
            return;
        }
        for w in alle {
            let mut laut = "knopf";
            let w = if let Wunsch::Ruf(w) = w {
                self.merke_rueckweg(&w);
                *w
            } else {
                w
            };
            match w {
                Wunsch::Ruf(_) | Wunsch::Nochmal | Wunsch::Ohne => {}
                Wunsch::Rueckweg => {
                    self.geh_rueckweg();
                    laut = "swipe";
                }
                Wunsch::Tu(ref b) if self.fragt_nach(b) => laut = "tafelAuf",
                Wunsch::Tu(b) => {
                    let handel = matches!(b, Befehl::Gebiet(_) | Befehl::Fuhre(_) | Befehl::Anlass(..));
                    let fuhre = matches!(b, Befehl::Fuhre(_)) && self.blatt != Some(Blatt::Markt);
                    let erlass = matches!(b, Befehl::Erlass(_));
                    let geht = self.welt.befehl(b);
                    if erlass && geht.is_ok() {
                        self.blatt = None;
                    }
                    // Anywhere but at the market an order needs a word.
                    let bestellt = self.welt.nachbarfuhre.da.as_ref().filter(|_| fuhre).map(|f| texte::fuhre_kommt(f.ware, f.menge, f.kommt.saturating_sub(self.welt.tag())));
                    if let (Ok(()), Some(s), Some(t)) = (&geht, bestellt, &mut self.teile) {
                        t.tafel.rufe(&s, self.maus);
                    }
                    if let (Err(n), Some(t)) = (geht, &mut self.teile) {
                        t.tafel.rufe(texte::nein(n), self.maus);
                    }
                    laut = if geht.is_err() {
                        "fehler"
                    } else if handel {
                        "taler"
                    } else {
                        "knopf"
                    };
                }
                Wunsch::Abriss(id) => laut = self.abreissen(id),
                Wunsch::Rotte(w) => laut = self.rottenwunsch(w),
                Wunsch::Raub(w) => laut = self.raubwunsch(w),
                Wunsch::Modus(Modus::Reihe(Art::Weg)) => self.weg_nehmen(strecke::Arbeit::Ziehen),
                Wunsch::Modus(m) => {
                    self.modus = m;
                    // He has said his piece, and the good places may lie behind it.
                    if let (Modus::Bau(_), Some(t)) = (m, &mut self.teile) {
                        t.tafel.vogt_sagt = None;
                    }
                    self.gruppe = self.gruppe.filter(|&g| tafel::passt_ins_fach(m, g));
                    self.blatt = None;
                    self.dreh = None;
                    self.linie.clear();
                    self.entwurf = if m == Modus::Zug { zug::Entwurf::neu(&self.welt) } else { Default::default() };
                    // Whoever told of the danger stays, and shows that the order stands.
                    let bleibt = m == Modus::Wache && matches!(self.wahl, Wahl::Mensch(_));
                    if !bleibt && !matches!(m, Modus::Revier(_) | Modus::Versetzen(_) | Modus::Posten(_)) {
                        self.wahl = Wahl::Nichts;
                    }
                    if m == Modus::Zug && self.welt.ring_fehlt() {
                        continue; // The drawing announces itself when it arrives.
                    }
                }
                Wunsch::BauHier(Art::Weg, o) => {
                    if !self.weg_auswahl(o, 6.) {
                        self.weg_nehmen(strecke::Arbeit::Ziehen);
                        self.weg.ansetzen(Some(o));
                    }
                }
                Wunsch::Hauptstrasse => {
                    let zuege = self.welt.hauptstrasse().to_vec();
                    if let Some(&o) = zuege.first().and_then(|z| z.get(z.len() / 2)) {
                        self.weg_nehmen(strecke::Arbeit::Ausbauen);
                        self.weg.auswahl = zuege;
                        self.suche(o);
                    }
                }
                Wunsch::Belag(d) => self.weg.decke = d,
                Wunsch::Weg(a) => self.weg_nehmen(a),
                Wunsch::WegZurueck => laut = self.weg_zurueck(),
                Wunsch::WegFertig => self.weg_fertig(),
                Wunsch::BauHier(Art::Mauer, o) => {
                    (self.modus, self.wahl) = (Modus::Zug, Wahl::Nichts);
                    self.entwurf = zug::Entwurf::neu(&self.welt);
                    self.entwurf.klick(&self.welt, o);
                }
                Wunsch::RingVorschlag => {
                    if self.entwurf.schlage_vor() {
                        laut = "entrollen";
                        self.blick_auf_ring();
                    } else {
                        laut = "fehler";
                    }
                }
                Wunsch::ZugZurueck => {
                    laut = "swipe";
                    if !self.entwurf.zurueck() {
                        self.modus = Modus::Schau;
                    }
                }
                Wunsch::ZugFertig => {
                    self.ziehe_mauer();
                    continue;
                }
                Wunsch::MauerWeg => laut = self.mauer_weg(),
                Wunsch::BauHier(a, o) if a.reihe() => {
                    (self.modus, self.wahl) = (Modus::Reihe(a), Wahl::Nichts);
                    self.linie = vec![o];
                }
                Wunsch::BauHier(a, o) => {
                    let (o, d, gut) = setze_hin(&self.welt, a, o, &[]);
                    if gut && self.welt.befehl(Befehl::Bau { art: a, ort: o, dreh: d }).is_ok() {
                        laut = "bauplatz";
                    } else {
                        laut = "fehler";
                    }
                    self.wahl = Wahl::Nichts;
                }
                Wunsch::Wahl(x) => {
                    self.zuhoeren(x);
                    self.wahl = x;
                    self.weglegen();
                    if x != Wahl::Nichts {
                        (self.blatt, self.gruppe) = (None, None);
                        self.zeig_hin(x);
                    }
                }
                Wunsch::Buch(s) => {
                    laut = if self.blatt == Some(Blatt::Hausbuch) { "seite" } else { "buchAuf" };
                    if self.blatt != Some(Blatt::Hausbuch) {
                        self.vor_dem_buch = Some((self.blatt, self.wahl));
                        self.buch.clear();
                    }
                    if self.buch.last() != Some(&s) {
                        self.buch.push(s);
                    }
                    (self.blatt, self.wahl, self.modus, self.gruppe) = (Some(Blatt::Hausbuch), Wahl::Nichts, Modus::Schau, None);
                    self.blatt_seit = self.uhr;
                }
                Wunsch::BuchZurueck => {
                    if self.buch.len() > 1 {
                        self.buch.pop();
                    }
                    laut = "seite";
                }
                // Whoever looked something up goes on where they were.
                Wunsch::Blatt(None) if self.blatt == Some(Blatt::Hausbuch) && self.vor_dem_buch.is_some() => {
                    (self.blatt, self.wahl) = self.vor_dem_buch.take().unwrap_or_default();
                    self.blatt_seit = self.uhr;
                    laut = "buchZu";
                }
                // The second click of a double click: the sheet is there already.
                Wunsch::Blatt(Some(b)) if self.blatt == Some(b) && b.vorn() => continue,
                Wunsch::Blatt(Some(Blatt::Titel)) if self.blatt != Some(Blatt::Titel) && !self.verlasse(Anlass::ZumAnfang, &w) => continue,
                Wunsch::Familien(_) | Wunsch::Blatt(_) => {
                    let (b, sortierung) = match w {
                        Wunsch::Familien(krank) => (Some(Blatt::Leute), Some(krank)),
                        Wunsch::Blatt(b) => (b, None),
                        _ => unreachable!(),
                    };
                    if let Some(t) = &mut self.teile {
                        t.tafel.familien(sortierung);
                    }
                    if sortierung.is_some() && self.blatt == b {
                        self.blatt = None;
                    }
                    laut = if self.blatt == Some(Blatt::Hausbuch) {
                        "buchZu"
                    } else if b.is_none() || b == self.blatt {
                        "tafelZu"
                    } else if b == Some(Blatt::Hausbuch) {
                        "buchAuf"
                    } else if matches!(b, Some(Blatt::Karte | Blatt::Tal(..))) {
                        "entrollen"
                    } else if self.blatt.is_some() && b.is_some_and(Blatt::vorn) {
                        "knopf"
                    } else {
                        "tafelAuf"
                    };
                    // Choosing a different row must not swallow the second click.
                    if !matches!(
                        (self.blatt, b),
                        (Some(Blatt::Laden(_)), Some(Blatt::Laden(_))) | (Some(Blatt::Frueher(..)), Some(Blatt::Frueher(..))) | (Some(Blatt::Tal(..)), Some(Blatt::Tal(..)))
                    ) {
                        self.blatt_seit = self.uhr;
                    }
                    self.vor_dem_buch = None;
                    if let Some(t) = &mut self.teile {
                        t.tafel.ruf_weg();
                    }
                    if matches!(self.blatt, Some(Blatt::Titel | Blatt::Ende)) && b.is_some_and(Blatt::vorn) {
                        self.tempo = -1.;
                    }
                    if self.blatt == Some(Blatt::Ungesichert) {
                        self.ungesichert = None;
                    }
                    let b = match (self.blatt, b) {
                        (Some(Blatt::Frueher(i, _) | Blatt::Loeschen(i, _) | Blatt::Tal(_, Some(i))), None) => Some(Blatt::Laden(Some(i))),
                        _ => b,
                    };
                    // What opened from the pause goes back there.
                    let b = if b.is_none() && self.tempo >= 0. && self.blatt.is_some_and(|b| b.vorn() && b != Blatt::Ungesichert) { Some(Blatt::Menue) } else { b };
                    if b == Some(Blatt::Hausbuch) && self.blatt != b {
                        self.schlage_auf();
                    }
                    self.blatt = if self.blatt == b { None } else { b };
                    self.gruppe = self.gruppe.filter(|_| b.is_none());
                    if b == Some(Blatt::Titel) && self.partie == Partie::Eigene {
                        // From here on it only lives in the picture.
                        (self.partie, self.verzichtet) = (Partie::Abgelegt, false);
                        self.tagt = self.sanft;
                        // The village stays as it is, and the morning brings no weather of its own.
                        if let Some(t) = self.teile.as_mut().filter(|_| self.tagt) {
                            t.natur.halte_wetter(Some(&self.welt));
                        }
                    }
                    if self.blatt.is_none() && self.tempo < 0. {
                        self.blatt = Some(Blatt::Titel);
                        self.tempo = 1.;
                    }
                    self.wahl = Wahl::Nichts;
                    self.modus = Modus::Schau;
                }
                Wunsch::Tempo(v) => {
                    self.tempo = v;
                    self.welt.tempo_gewaehlt(v);
                    self.mahnuhr = 0.;
                }
                Wunsch::Luecke => {
                    if let (Some(o), Some(t)) = (self.welt.luecke(), &mut self.teile) {
                        t.kamera.springe(o[0], o[1]);
                        t.kamera.soll.weit = t.kamera.soll.weit.clamp(26., 44.);
                        t.kamera.soll.neig = t.kamera.soll.neig.max(0.85);
                    }
                    self.post.borrow_mut().push(Wunsch::Modus(Modus::Zug));
                    continue;
                }
                Wunsch::Schwenk(o) => {
                    if let Some(t) = &mut self.teile {
                        t.kamera.springe(o[0], o[1]);
                    }
                    continue;
                }
                // Close enough to tell the faces.
                Wunsch::Nah(o) => {
                    self.blatt = None;
                    if let Some(t) = &mut self.teile {
                        t.kamera.soll.weit = t.kamera.soll.weit.clamp(17., 27.);
                    }
                    self.suche(o);
                }
                Wunsch::Hin(o) => {
                    (self.blatt, self.wahl) = (None, Wahl::Nichts);
                    self.weglegen();
                    if let Some(t) = &mut self.teile {
                        t.kamera.springe(o[0], o[1]);
                    }
                }
                // The panel stays open, there is still something to decide on it.
                Wunsch::Zeig(o) => {
                    if let Some(t) = &mut self.teile {
                        let o = t.truppe.feuer(&self.welt).map(|f| f.0).filter(|f| abstand(*f, o) < 20.).unwrap_or(o);
                        t.kamera.springe(o[0], o[1]);
                    }
                }
                Wunsch::Speichern(i) => {
                    // Only the second click moves the old save aside.
                    let gewarnt = self.sicher.take().is_some_and(|s| s.0 == i && self.uhr - s.1 < 7.);
                    laut = "fehler";
                    match ablage().fremd(i, &self.welt).filter(|_| !gewarnt) {
                        Some(fremd) => {
                            self.sicher = Some((i, self.uhr));
                            self.rufe(&match fremd {
                                Fremd::Dorf(k) => {
                                    format!("Auf Platz {i} liegt „{}“ ({}). Klick noch einmal, um den Stand beiseitezulegen.", k.name, texte::datum(k.tag))
                                }
                                Fremd::Unlesbar => "Dieser Spielstand lässt sich nicht lesen. Klick noch einmal, um ihn beiseitezulegen.".into(),
                            });
                        }
                        None => match self.sichere(Anlass::VonHand(i)) {
                            Ok(true) => {
                                self.blatt = None;
                                self.rufe(&format!("Du hast „{}“ auf Platz {i} gespeichert.", self.welt.ortsname().to_string()));
                                laut = "seal";
                            }
                            Ok(false) => self.rufe("Hier gibt es nichts zu sichern."),
                            Err(f) => self.rufe(&format!("Das Speichern ist fehlgeschlagen. {}", f.wort())),
                        },
                    }
                }
                Wunsch::Laden(i) => self.laden(i),
                Wunsch::Loeschen(dorf) => {
                    if !matches!(self.blatt, Some(Blatt::Loeschen(_,d)) if d == dorf) || self.uhr - self.blatt_seit < 0.4 {
                        continue;
                    }
                    match ablage().loesche(dorf) {
                        Ok(()) if ablage().zuletzt_gespielt().is_empty() => {
                            self.blatt = Some(Blatt::Titel);
                            self.tempo = 1.;
                        }
                        Ok(()) => self.blatt = Some(Blatt::Laden(None)),
                        Err(f) => self.rufe(f.wort()),
                    }
                }
                Wunsch::Neu(saat) => {
                    if let Err(grund) = ablage().raeume_tisch()
                        && !self.verzichtet
                    {
                        self.doch_nicht();
                        self.frage_nach(&w, grund);
                        continue;
                    }
                    let p = profil::lade("Tal würfeln");
                    let mut welt = self.hole_neues(saat);
                    drop(p);
                    welt.kennung = (Time::singleton().get_unix_time_from_system() * 1000.) as u64;
                    // As it stood on the card, written or thrown.
                    welt.name = tafel::taufname(saat);
                    // Even the first morning belongs on the shelf once the new village stands.
                    let sichern = !self.verzichtet;
                    self.beginne(welt, Partie::Eigene, move |s| {
                        if sichern {
                            s.sichere_nebenbei();
                        }
                    });
                }
                Wunsch::Wuerfeln => {
                    if let Some(Blatt::Tal(nr, _)) = &mut self.blatt {
                        *nr = 0;
                    }
                    // Seven steps on, still divisible: the gentle valley stays the first.
                    self.saat = (self.saat + 7 * ARTEN) % 3_000_000_000;
                    laut = "entrollen";
                }
                Wunsch::Ton(v) | Wunsch::Musik(v) | Wunsch::Stimmen(v) => {
                    let mut laut = ton::lautstaerken();
                    laut[match w {
                        Wunsch::Ton(_) => 0,
                        Wunsch::Musik(_) => 1,
                        _ => 2,
                    }] = v;
                    ["klang", "musik", "stimmen"].iter().zip(laut).for_each(|(n, l)| merke("ton", n, l));
                    self.einrichten();
                    if self.teile.is_none() {
                        // The opening is heard long before the town stands.
                        ton::pulte();
                    }
                    continue;
                }
                Wunsch::Schein => {
                    self.schein = !self.schein;
                    merke("bild", "schein", self.schein as u8 as f32);
                    if let Some(t) = &mut self.teile {
                        t.natur.gluehen(self.schein);
                    }
                }
                Wunsch::Messen(lang) => {
                    let da = self.gelesen.neu.take().map(|n| n.1);
                    if let Some(w) = da.or_else(|| Welt::laden(&FileAccess::get_file_as_string(messung::DORF).to_string()).ok()) {
                        // It stays the big town until a real village comes, also when the measuring is broken off.
                        self.beginne(w, Partie::Messstadt, move |s| {
                            s.messung = Some(messung::Messung::neu(lang));
                            if let Some(t) = &mut s.teile {
                                t.kamera.flug = 0.;
                                t.tafel.vogt_sagt = None;
                            }
                        });
                    } else {
                        self.doch_nicht();
                    }
                }
                Wunsch::Messdatei => messung::zeige_datei(),
                Wunsch::Jahresblatt => {
                    self.jahresblatt = !self.jahresblatt;
                    merke("spiel", "jahresblatt", self.jahresblatt as u8 as f32);
                }
                Wunsch::Zeichenfaden => {
                    self.zeichenfaden = !self.zeichenfaden;
                    zeichenfaden::setze(self.zeichenfaden);
                }
                Wunsch::Vogt => {
                    self.vogt = !self.vogt;
                    merke("spiel", "vogt", self.vogt as u8 as f32);
                }
                Wunsch::Burg => {
                    let b = &self.welt.bauten[0];
                    (self.blatt, self.wahl, self.modus) = (None, Wahl::Bau(b.id), Modus::Schau);
                    if let Some(t) = &mut self.teile {
                        t.kamera.heim(self.welt.feuerstelle().map_or(b.ort, |f| f.ort), b.dreh);
                    }
                }
                Wunsch::Ausblick(von, nach) => {
                    (self.blatt, self.wahl, self.modus) = (None, Wahl::Nichts, Modus::Schau);
                    if let Some(t) = &mut self.teile {
                        t.kamera.ausblick(&self.welt.land, von, nach);
                    }
                    if self.welt.lehre() == Some(regeln::einleitung::Lehre::Turm) {
                        let _ = self.welt.befehl(Befehl::Lehre { alle: false });
                    }
                }
                Wunsch::Wo(w) => {
                    self.kette = Some((w, 14.));
                    let mut orte: Vec<_> = self.welt.bauten.iter().filter(|b| b.lager()[w] > 0).map(|b| (b.lager()[w], b.id)).collect();
                    orte.sort_by(|a, b| b.cmp(a));
                    let jetzt = orte.iter().position(|o| self.wahl == Wahl::Bau(o.1)).map_or(0, |i| i + 1);
                    let Some(&(_, id)) = orte.get(jetzt % orte.len().max(1)) else {
                        self.klick("fehler");
                        continue;
                    };
                    self.blatt = None;
                    (self.wahl, self.modus) = (Wahl::Bau(id), Modus::Schau);
                    self.zeig_hin(self.wahl);
                }
                Wunsch::Blut => {
                    merke("bild", "blut", !will("blut") as u8 as f32);
                    self.einrichten();
                }
                Wunsch::Beben => {
                    merke("bild", "beben", !will("beben") as u8 as f32);
                    self.einrichten();
                }
                Wunsch::Strom(wann) => merke("bild", "akku", wann as f32),
                Wunsch::Wischen => {
                    merke("bild", "wischt_nah", !wischt_nah() as u8 as f32);
                    self.einrichten();
                }
                Wunsch::Schrift(i) => {
                    self.schrift = i;
                    merke("bild", "schrift", i as f32);
                    self.auf_dem_tisch(|t| t.schrift(i));
                }
                Wunsch::Grafik(i) => {
                    self.grafik = i;
                    merke("bild", "grafik", i as f32);
                    self.malweise();
                }
                Wunsch::Kanten(voll) => {
                    merke("bild", "volle_kanten", voll as u8 as f32);
                    self.malweise();
                }
                Wunsch::Fenster(i) => {
                    self.vollbild = None;
                    self.stelle_fenster(i);
                    merke("bild", "fenster", i as f32);
                }
                Wunsch::Reiter(i) => {
                    self.reiter = i;
                    laut = "seite";
                }
                Wunsch::Ende => {
                    if !self.verlasse(Anlass::Beenden, &w) {
                        continue;
                    }
                    let gesichert = !self.verzichtet && self.tisch().wohin(Anlass::Beenden).is_some();
                    self.partie = Partie::Abgelegt;
                    if self.gute_nacht(gesichert) {
                        return;
                    }
                    if !gesichert {
                        self.mach_feierabend();
                        self.base().get_tree().quit();
                        return;
                    }
                    self.abschied = Some(self.uhr + 1.4);
                    if let Some(t) = &mut self.teile {
                        t.tafel.moment("Dein Dorf ist gesichert", ("knopf", "speichern"));
                    }
                    self.klick("seal");
                    return;
                }
                Wunsch::Gruppe(g) => {
                    // The open sheet would cover the houses. A modal sheet keeps the click.
                    if self.blatt.is_some_and(|b| b.vorn() || matches!(b, Blatt::Titel | Blatt::Ende)) {
                        continue;
                    }
                    self.blatt = None;
                    self.gruppe = g;
                    if g.is_some() {
                        self.wahl = Wahl::Nichts;
                    }
                    self.weglegen();
                }
                Wunsch::Nachlesen(leute) => {
                    laut = "seite";
                    if let Some(t) = &mut self.teile {
                        t.tafel.aushang.blaettern(leute);
                    }
                }
                Wunsch::Nachlese => {
                    // Under an open sheet nobody would see it.
                    self.blatt = None;
                    if let Some(t) = &mut self.teile {
                        t.tafel.aushang.nachlesen();
                    }
                }
                Wunsch::Bodenschau => {
                    // The ground lies behind the open sheet.
                    self.bodenschau = !self.bodenschau || self.blatt.is_some();
                    self.blatt = None;
                }
                Wunsch::Rat => self.raten(),
                Wunsch::Sag(t) if t.is_empty() => {}
                Wunsch::Sag(t) => self.rufe(&t),
                Wunsch::Name(n) => {
                    if self.welt.befehl(Befehl::Name(n)).is_ok() {
                        continue;
                    }
                    laut = "fehler";
                }
                Wunsch::Klang(t) => laut = t,
                Wunsch::Einstellen(id) => {
                    self.einstellen(id);
                    continue;
                }
                Wunsch::Besiedeln(g) => {
                    (self.modus, self.wahl, self.blatt) = (Modus::Bau(Art::Vorposten), Wahl::Nichts, None);
                    if let Some(t) = &mut self.teile {
                        let m = self.welt.land.gebiete[g].mitte;
                        // Where a post can really stand, near the middle.
                        let o = (0..400)
                            .map(|k| (k as f32 * 2.399, (k as f32).sqrt() * 2.))
                            .map(|(a, l)| [m[0] + l * a.sin(), m[1] + l * a.cos()])
                            .find(|&o| self.welt.pruefe(Art::Vorposten, o, 0.).is_ok())
                            .unwrap_or(m);
                        t.kamera.springe(o[0], o[1]);
                    }
                }
                Wunsch::Erobern(g) => {
                    let ids: Vec<u32> = self.welt.dorf().filter(|m| self.welt.ist_wache(m)).map(|m| m.id).collect();
                    if let Some(o) = self.welt.land.gebiete[g].lager {
                        let _ = self.welt.befehl(Befehl::Wache(ids, Some(o)));
                        (self.wahl, self.blatt, self.ziel) = (Wahl::Nichts, None, Some((o, self.uhr)));
                        self.rufe("Die Wachen sind zu Fuß unterwegs.");
                        if let Some(t) = &mut self.teile {
                            t.kamera.springe(o[0], o[1]);
                        }
                        laut = "command";
                    }
                }
                Wunsch::Gelesen => {
                    // Read is not done: the step stays, only he is silent. What asks for nothing is over with it.
                    use regeln::einleitung::Lehre;
                    if matches!(self.welt.lehre(), Some(Lehre::Winter | Lehre::Steuer | Lehre::Tempo)) {
                        let _ = self.welt.befehl(Befehl::Lehre { alle: false });
                    }
                    if let Some(t) = &mut self.teile {
                        t.tafel.vogt_sagt = None;
                    }
                }
            }
            if !schon_gehoert {
                self.klick(laut);
            }
        }
        if let Some(t) = &mut self.teile {
            t.tafel.sofort();
        }
    }
    /// Opens the book where it helps: at what is chosen or in the hand, else where one last read, else at what Wendelin asks for.
    fn schlage_auf(&mut self) {
        let hier = match self.modus {
            Modus::Bau(a) | Modus::Reihe(a) => Some(Seite::Bau(a)),
            Modus::Zug => Some(Seite::Bau(Art::Mauer)),
            _ => tafel::seite_zu(&self.welt, self.wahl),
        };
        if let Some(s) = hier.or_else(|| self.buch.is_empty().then(|| rat::rat(&self.welt).art.map_or(Seite::Kapitel(Kapitel::Bauten), Seite::Bau))) {
            self.buch = vec![s];
        }
    }
}
