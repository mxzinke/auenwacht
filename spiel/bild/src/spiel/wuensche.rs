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
        } else if let Some(w) =
            alle.iter().find(|w| matches!(w, Wunsch::Laden(_) | Wunsch::Weiter | Wunsch::Neu(_) | Wunsch::Messen(_) | Wunsch::Grafik(_) | Wunsch::Kanten(_))).cloned()
        {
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
                self.vorhang_zu(matches!(w, Wunsch::Laden(_) | Wunsch::Weiter));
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
                        | Weiter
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
                    let handel = matches!(b, Befehl::Kaufe { .. } | Befehl::Gebiet(_));
                    // At the market the order stands beside the button. Anywhere else it needs a word.
                    let bestellt = if let Befehl::Bestelle(x, n @ 1..) = b {
                        self.welt.bringt_wann(x).filter(|_| self.blatt != Some(Blatt::Markt)).map(|(tag, _)| texte::bestellt(x, n, tag.saturating_sub(self.welt.tag())))
                    } else {
                        None
                    };
                    let handel = handel || matches!(b, Befehl::Fuhre(_));
                    if matches!(b, Befehl::Bestelle(..)) {
                        tafel::bogen::schlage_vor(None);
                    }
                    // What was bought need not have a place of its own in the bar: say where it went.
                    let bestellt = bestellt.or(if let Befehl::Kaufe { ware, menge, .. } = b { Some(format!("+{menge} {}, ins Lager", ware.name())) } else { None });
                    let fuhre = matches!(b, Befehl::Fuhre(_)) && self.blatt != Some(Blatt::Markt);
                    let geht = self.welt.befehl(b);
                    let bestellt = bestellt
                        .or_else(|| self.welt.nachbarfuhre.da.as_ref().filter(|_| fuhre).map(|f| texte::fuhre_kommt(f.ware, f.menge, f.kommt.saturating_sub(self.welt.tag()))));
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
                // The trail is already there, it only wants stones.
                Wunsch::BauHier(Art::Weg, o) => {
                    self.blatt = None;
                    let ziele: Vec<Ort> = self.welt.hauptstrasse().iter().flatten().copied().collect();
                    if self.pfad_bei(o, 6.) {
                        self.zeig_strecke(o);
                    } else if let Some(z) = self.welt.trasse(o, &ziele) {
                        self.strecke = Some(strecke::Strecke::neu(&self.welt, vec![z], false));
                        self.zeig_strecke(o);
                    } else {
                        (self.modus, self.wahl) = (Modus::Reihe(Art::Weg), Wahl::Nichts);
                        self.linie = vec![o];
                    }
                }
                Wunsch::Hauptstrasse => {
                    self.blatt = None;
                    let zuege = self.welt.hauptstrasse().to_vec();
                    let punkte: Vec<Ort> = zuege.iter().flatten().copied().collect();
                    if !punkte.is_empty() {
                        let mitte = [0, 1].map(|k| punkte.iter().map(|p| p[k]).sum::<f32>() / punkte.len() as f32);
                        let o = punkte.iter().copied().min_by(|a, b| abstand(*a, mitte).total_cmp(&abstand(*b, mitte))).unwrap();
                        self.strecke = Some(strecke::Strecke::neu(&self.welt, zuege, true));
                        self.zeig_strecke(o);
                    }
                }
                Wunsch::Strasse(d) => laut = self.lege_strasse(Some(d)),
                Wunsch::Rueckbau => {
                    let mut gut = false;
                    for z in self.strecke.take().map_or(vec![], |s| s.zuege) {
                        gut |= self.welt.befehl(Befehl::Rueckbau(z)).is_ok();
                    }
                    self.wahl = Wahl::Nichts;
                    laut = if gut { "stone" } else { "fehler" };
                }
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
                        self.blatt = None;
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
                Wunsch::Blatt(b) => {
                    laut = if self.blatt == Some(Blatt::Hausbuch) {
                        "buchZu"
                    } else if b.is_none() || b == self.blatt {
                        "tafelZu"
                    } else if b == Some(Blatt::Hausbuch) {
                        "buchAuf"
                    } else if matches!(b, Some(Blatt::Karte | Blatt::Tal)) {
                        "entrollen"
                    } else if self.blatt.is_some() && b.is_some_and(Blatt::vorn) {
                        "knopf"
                    } else {
                        "tafelAuf"
                    };
                    tafel::bogen::schlage_vor(None);
                    self.blatt_seit = self.uhr;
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
                Wunsch::Tempo(v) => self.tempo = v,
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
                    // Only the second click writes over another village, or over one nobody can read.
                    let gewarnt = self.sicher.take().is_some_and(|s| s.0 == i && self.uhr - s.1 < 7.);
                    laut = "fehler";
                    match ablage().fremd(i, &self.welt).filter(|_| !gewarnt) {
                        Some(fremd) => {
                            self.sicher = Some((i, self.uhr));
                            self.rufe(&match fremd {
                                Fremd::Dorf(k) => {
                                    format!("„{}“ ({}), Einwohnerzahl {}. Mit dem nächsten Klick überschreibst du diesen Spielstand.", k.name, texte::datum(k.tag), k.leute)
                                }
                                Fremd::Unlesbar => "Dieser Spielstand lässt sich nicht lesen. Mit dem nächsten Klick überschreibst du ihn.".into(),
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
                Wunsch::Weiter => {
                    // The latest that can still be read. What cannot is left alone.
                    let da = ablage().zuletzt_gespielt();
                    let gut = self.gelesen.stand.as_ref().map(|s| s.0);
                    if let Some(i) = gut.or_else(|| da.iter().copied().find(|&i| ablage().lies(i).is_ok())).or(da.first().copied()) {
                        self.laden(i);
                    } else {
                        self.doch_nicht();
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
                    self.beginne(welt, Partie::Eigene, |_| ());
                }
                Wunsch::Wuerfeln => {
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
                        t.kamera.heim(b.ort, b.dreh);
                    }
                }
                Wunsch::Ausblick(von, nach) => {
                    (self.blatt, self.wahl, self.modus) = (None, Wahl::Nichts, Modus::Schau);
                    if let Some(t) = &mut self.teile {
                        t.kamera.ausblick(von, nach);
                    }
                    if self.welt.lehre() == Some(regeln::einleitung::Lehre::Turm) {
                        let _ = self.welt.befehl(Befehl::Lehre { alle: false });
                    }
                }
                Wunsch::Wo(w) => {
                    self.kette = Some((w, 14.));
                    let mut orte: Vec<_> = self.welt.bauten.iter().filter(|b| b.lager[w] > 0).map(|b| (b.lager[w], b.id)).collect();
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
                    self.gruppe = g;
                    if g.is_some() {
                        self.wahl = Wahl::Nichts;
                    }
                    if let Some(m) = g.and_then(|g| tafel::vorwahl(&self.welt, g)) {
                        self.post.borrow_mut().push(Wunsch::Modus(m));
                        continue;
                    }
                    self.weglegen();
                }
                Wunsch::Nachlesen(leute) => {
                    laut = "seite";
                    if let Some(t) = &mut self.teile {
                        t.tafel.aushang.blaettern(leute);
                    }
                }
                Wunsch::Vorschlag(x, n) => {
                    tafel::bogen::schlage_vor(Some((x, tafel::bogen::reicht(&self.welt, x, n))));
                    if self.blatt != Some(Blatt::Markt) {
                        (self.blatt, self.blatt_seit, self.vor_dem_buch) = (Some(Blatt::Markt), self.uhr, None);
                        (self.wahl, self.modus, self.gruppe) = (Wahl::Nichts, Modus::Schau, None);
                        laut = "tafelAuf";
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
                    if matches!(self.welt.lehre(), Some(Lehre::Winter | Lehre::Steuer)) {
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
