//! What hangs over the valley itself: words at the mouse, the thing in the hand, the little menu on the ground.
use super::*;

/// Why not: a sign and two or three words.
pub type Einwand = (rat::Zeichen, String);
/// What the hand holds beside the tool itself.
#[derive(Clone, PartialEq, Hash, Default)]
pub enum Hand {
    #[default]
    Leer,
    Name(crate::benennen::Name),
    /// What it is, the price, why not, and what a field would bear.
    Preis(&'static str, Vec<(u8, u16, bool)>, Option<Einwand>, Option<u16>),
    /// The same for a workshop: the house it belongs to and how many metres it is to there.
    Anbau(&'static str, Vec<(u8, u16, bool)>, Art, u32, Option<u16>),
    Kopf(u32),
    /// What somebody is doing, for which house or with whom.
    Tut(rat::Zeichen, String, Option<Art>, Option<u32>),
    /// Somebody chosen and a house under the mouse: the right button sends them there, perhaps in exchange for another.
    Umsetzen(u32, u32, bool),
    /// A road: metres, price, how much faster on foot and on wheels.
    Strasse(u32, Vec<(u8, u16, bool)>, [i32; 2], Option<String>),
    Zug(Zugstand),
    /// The house under the axe, and whether it was asked already.
    Abriss(u32, bool),
    /// What the chosen troops would do here, against whom and how that would end in per cent, and whether one more click starts a feud.
    Rotte(Vorhaben, Option<(u8, u8)>, bool),
    /// Why they do not go there.
    Verwehrt(&'static str),
}
/// What belongs on this spot, the houses still missing first.
/// What one has clicked on where nothing stands, and whether it is a way.
pub(super) fn boden(welt: &Welt, o: Ort) -> (rat::Zeichen, String, bool) {
    let ringsum = |r: f32, was: &dyn Fn(Ort) -> bool| was(o) || (0..12).any(|k| was([o[0] + r * (k as f32 * 0.5236).sin(), o[1] + r * (k as f32 * 0.5236).cos()]));
    let baeume = |r: f32| welt.land.baeume.iter().filter(move |b| b.gefaellt.is_none() && regeln::abstand(b.ort, o) < r);
    let gegend = Gegend::von(&welt.land);
    if welt.land.trampelpfad(o) {
        return (("knopf", "schuh".into()), "Trampelpfad".into(), true);
    }
    if gegend.feld(o).is_some_and(|f| welt.land.belag[f] != 0) {
        return (("bau", "weg".into()), "Weg".into(), true);
    }
    if gegend.feld(o).is_some_and(|f| welt.land.pfad[f] > 0.3) && baeume(2.2).next().is_none() {
        return (("knopf", "schuh".into()), "Platz".into(), false);
    }
    if ringsum(1.5, &|p| welt.land.ist_fels(p)) {
        return (rat::warenbild(Ware::Stein), "Fels".into(), false);
    }
    if baeume(2.2).next().is_some() || baeume(9.).count() > 4 {
        let reif = baeume(14.).filter(|b| b.reif()).count();
        return (rat::warenbild(Ware::Stamm), format!("Wald, {}", texte::stueck(reif as u32, Ware::Stamm)), false);
    }
    if welt.land.y(o) < 0. {
        return (rat::warenbild(Ware::Fisch), if welt.eisdicke(o) > 0. { "Eis" } else { "Wasser" }.into(), false);
    }
    if ringsum(3., &|p| welt.land.nass(p)) {
        return (rat::warenbild(Ware::Fisch), "Ufer".into(), false);
    }
    (("knopf", "boden".into()), "Wiese".into(), false)
}
/// What could stand on a spot. Trying every house takes several pictures' time, so it goes bit by bit, once for each spot.
#[derive(Default)]
pub(super) struct Passend {
    pub(super) wo: Ort,
    pub(super) stand: u64,
    geprueft: usize,
    pub(super) gut: Vec<(i32, Art)>,
    pub(super) fertig: Option<Vec<Art>>,
}
impl Passend {
    /// None until all houses are tried. When the village has changed meanwhile the old answer holds until the new one is there.
    fn fuer(&mut self, welt: &Welt, o: Ort) -> Option<Vec<Art>> {
        let stand = crate::platzsuche::stempel(welt);
        if self.wo != o {
            *self = Self { wo: o, stand, ..Self::default() };
        } else if self.stand != stand {
            (self.stand, self.geprueft) = (stand, 0);
            self.gut.clear();
        }
        if self.geprueft == REIHE.len() {
            return self.fertig.clone();
        }
        let wald = welt.land.baeume.iter().filter(|b| b.reif() && regeln::abstand(b.ort, o) < 14.).count();
        let fels = (0..12).any(|k| welt.land.ist_fels([o[0] + 9. * (k as f32 * 0.52).sin(), o[1] + 9. * (k as f32 * 0.52).cos()]));
        let seit = crate::profil::faden();
        while self.geprueft < REIHE.len() && crate::profil::faden() - seit < 3. {
            let a = REIHE[self.geprueft];
            self.geprueft += 1;
            if !welt.erlaubt(a) || a.reihe() || !crate::setze_hin(welt, a, o, &[]).2 {
                continue;
            }
            let gut = match a {
                Art::Forsthuette | Art::Holzfaeller | Art::Foerster => wald > 6,
                Art::Berghuette | Art::Steinbruch | Art::Stollen => fels,
                Art::Uferhaus | Art::Fischer => true,
                _ => wald <= 6 && !fels,
            };
            let da = welt.bauten.iter().any(|b| b.art == a);
            self.gut.push((!gut as i32 * 2 + da as i32, a));
        }
        if self.geprueft == REIHE.len() {
            let mut alle = self.gut.clone();
            alle.sort_by_key(|a| a.0);
            // What does not belong here stays on the building sheet.
            alle.retain(|a| a.0 < 2);
            self.fertig = Some(alle.into_iter().map(|a| a.1).take(8).collect());
        }
        self.fertig.clone()
    }
}
impl Tafel {
    /// After a click nobody needs the hint any more, until the mouse moves on to something else.
    pub fn hinweis_weg(&mut self) {
        if let Some(mut k) = self.hinweis.2.take() {
            k.queue_free();
        }
        self.hinweis.1 = f32::MIN;
    }
    /// The slip beside whatever the mouse rests on.
    pub(super) fn hinweisen(&mut self, dt: f32) {
        let sicht = self.wurzel.get_viewport();
        let hier = sicht.as_ref().and_then(|v| v.gui_get_hovered_control());
        // A panel was written anew under a mouse that rests: Godot only notices when it is told, and the slip waits for that.
        let tafeln = [&self.seite, &self.vorrat, &self.rang, &self.uhr, &self.leiste, &self.vogt, &self.fehde, &self.zuege, &self.kampf, &self.trupp, &self.karte];
        if hier.is_none() && tafeln.iter().any(|e| e.knoten.is_visible() && e.knoten.get_global_rect().contains_point(self.maus)) {
            self.verdutzt = self.verdutzt.saturating_add(1);
            if self.verdutzt < 4 {
                let mut e = InputEventMouseMotion::new_gd();
                e.set_position(self.maus);
                e.set_global_position(self.maus);
                sicht.unwrap().call_deferred("push_input", &[e.to_variant(), true.to_variant()]);
                return;
            }
        } else {
            self.verdutzt = 0;
        }
        let Some((k, wort)) = hier.and_then(zettel::unter) else {
            self.hinweis_weg();
            self.hinweis.0.clear();
            return;
        };
        // A newly drawn number can have the same title but different reasons.
        if self.hinweis.0 != wort || self.hinweis.3 != Some(k.instance_id()) {
            self.hinweis.3 = Some(k.instance_id());
            // From one to the next it goes on without a pause.
            let offen = self.hinweis.2.is_some();
            self.hinweis_weg();
            (self.hinweis.0, self.hinweis.1) = (wort, if offen { 1. } else { 0. });
        }
        self.hinweis.1 += dt;
        if self.hinweis.1 < 0.25 || self.hinweis.2.is_some() {
            return;
        }
        // One at a time: what was called out for the last thing goes.
        self.ruf_weg();
        let gemalt = zettel::gemalt(&k);
        let gross = gemalt.is_some();
        let innen = gemalt.map_or_else(|| self.werk.wortzettel(&self.hinweis.0), |z| z());
        let mut r = self.werk.rahmen("sprechblase", 10.);
        r.add_child(&innen);
        stumm(&r.clone().upcast());
        self.wurzel.add_child(&r);
        r.reset_size();
        let (g, b, z) = (r.get_combined_minimum_size(), self.wurzel.get_size(), k.get_global_rect());
        let hier = |e: &Ecke| e.knoten.is_ancestor_of(&k).then(|| e.knoten.get_global_rect());
        let mitte = z.center() - g / 2.;
        let p = if let Some(f) = hier(&self.leiste) {
            Vector2::new(mitte.x, f.position.y - g.y - 6.)
        } else if let Some(f) = [&self.rang, &self.vorrat, &self.uhr].into_iter().find_map(hier) {
            // The steward goes on talking beside it.
            let vogt = self.vogt.knoten.get_global_rect();
            let bis = if self.vogt.knoten.get_child_count() > 0 && z.center().x < vogt.position.x { vogt.position.x - g.x - 10. } else { f32::MAX };
            Vector2::new(mitte.x.min(bis), f.end().y + 6.)
        } else if let Some(f) = hier(&self.karte) {
            Vector2::new(f.position.x - g.x - 6., mitte.y)
        } else if let Some(f) = hier(&self.seite) {
            Vector2::new(f.end().x + 6., mitte.y)
        } else if gross && z.end().x + g.x + 24. < b.x {
            // A big slip stands beside its tile: the buttons below belong to it and stay free.
            Vector2::new(z.end().x + 16., z.position.y - 12.)
        } else if gross && z.position.x > g.x + 24. {
            Vector2::new(z.position.x - g.x - 16., z.position.y - 12.)
        } else if z.end().y + g.y + 14. < b.y {
            // On a sheet the number one is changing stands above its buttons.
            Vector2::new(mitte.x, z.end().y + 6.)
        } else {
            Vector2::new(mitte.x, z.position.y - g.y - 6.)
        };
        r.set_position(Vector2::new(p.x.min(b.x - g.x - 8.).max(8.), p.y.min(b.y - g.y - 8.).max(8.)).round());
        self.hinweis.2 = Some(r.upcast());
    }
    /// What was called out over the last sheet has no business on the next.
    pub fn ruf_weg(&mut self) {
        if let Some((mut k, _)) = self.ruf.take() {
            k.queue_free();
        }
    }
    /// Says beside the mouse why something does not go.
    pub fn rufe(&mut self, was: &str, wo: Vector2) {
        self.ruf_weg();
        let w = self.werk.clone();
        let mut r = PanelContainer::new_alloc();
        r.add_theme_stylebox_override("panel", &schildchen());
        r.set_mouse_filter(MouseFilter::IGNORE);
        r.add_child(&w.text(&umbrich(was), 19, true));
        self.wurzel.add_child(&r);
        r.reset_size();
        let (g, k) = (self.wurzel.get_size(), r.get_size());
        // Never over the little map and its buttons.
        let rechts = if wo.y > g.y - 290. { g.x - 330. } else { g.x - 8. };
        r.set_position(Vector2::new((wo.x + 18.).min(rechts - k.x), (wo.y - k.y - 6.).max(8.)));
        self.ruf = Some((r, 1.6 + was.chars().count() as f32 * 0.045));
    }
    /// Price, reason or face right beside the mouse, as long as the hand is full.
    pub fn halte(&mut self, welt: &Welt, was: &Hand, wo: Vector2) {
        let w = self.werk.clone();
        let st = match was {
            Hand::Leer => 1,
            Hand::Abriss(id, _) => stempel(|h| (was, format!("{:?}", welt.abriss_folgen(*id))).hash(h)) | 2,
            _ => stempel(|h| was.hash(h)) | 2,
        };
        self.hand.setze(st, || {
            // Nothing is made before it is sure to be hung up: a row left behind stays until the end.
            let da = match was {
                Hand::Leer => false,
                Hand::Kopf(id) => welt.wer(*id).is_some(),
                Hand::Umsetzen(id, b, _) => welt.wer(*id).is_some() && welt.bau(*b).is_some(),
                _ => true,
            };
            if !da {
                return None;
            }
            let mut z = w.zeile(10);
            match was {
                Hand::Leer => {}
                Hand::Name(((ordner, bildname), was)) => {
                    z.add_child(&w.bild(bild(ordner, bildname), 26., ""));
                    z.add_child(&w.text(was, 17, true));
                }
                Hand::Preis(name, preis, ..) | Hand::Anbau(name, preis, ..) => {
                    z.add_child(&w.titel(name, 19, true));
                    for &(x, n, fehlt) in preis {
                        let Some(&ware) = Ware::ALLE.get(x as usize) else {
                            // Not a ware: the master's thalers.
                            z.add_child(&w.bild(bild("ware", "taler"), 26., ""));
                            z.add_child(&w.text(&n.to_string(), 18, true));
                            continue;
                        };
                        let p = w.posten_still(ware, n, 26., true);
                        if fehlt {
                            knapp(&p);
                        }
                        z.add_child(&p);
                    }
                    if let Hand::Preis(_, _, Some(((ordner, name), wort)), _) = was {
                        z.add_child(&w.bild(bild(ordner, name), 34., ""));
                        z.add_child(&w.text(wort, 17, true));
                    }
                    if let Hand::Anbau(_, _, haus, weit, _) = was {
                        z.add_child(&w.bild(baubild(*haus), 34., ""));
                        z.add_child(&w.bild(bild("knopf", "schuh"), 24., ""));
                        z.add_child(&w.text(&format!("{weit} m"), 18, true));
                    }
                    if let Hand::Preis(.., Some(n)) | Hand::Anbau(.., Some(n)) = was {
                        z.add_child(&w.text("→", 19, true));
                        z.add_child(&w.posten_still(Ware::Korn, *n, 30., true));
                    }
                }
                Hand::Strasse(m, preis, schnell, nein) => {
                    if *m > 0 {
                        z.add_child(&w.text(&format!("{m} m"), 19, true));
                        for &(x, n, fehlt) in preis {
                            let p = w.posten_still(Ware::ALLE[x as usize], n, 26., true);
                            if fehlt {
                                knapp(&p);
                            }
                            z.add_child(&p);
                        }
                        z.add_child(&w.schneller(*schnell, 24., true));
                    }
                    if let Some(n) = nein {
                        z.add_child(&w.text(n, 17, true));
                    }
                }
                Hand::Abriss(id, gefragt) => {
                    z.add_child(&w.verlust(welt, *id, true));
                    if *gefragt {
                        z.add_child(&w.text("Noch ein Klick", 19, true));
                    }
                }
                Hand::Zug(s) => {
                    w.zugzahlen(&mut z, s, true);
                    if let Some(n) = &s.nein {
                        z.add_child(&w.text(n, 17, true));
                    }
                }
                Hand::Umsetzen(id, b, voll) => {
                    z.add_child(&w.bild(bild("knopf", "rechts"), 34., ""));
                    z.add_child(&w.bild(gesicht(welt.wer(*id)?), 46., ""));
                    z.add_child(&w.text(if *voll { "↔" } else { "→" }, 22, true));
                    z.add_child(&w.bild(baubild(welt.bau(*b)?.art), 46., ""));
                }
                Hand::Rotte(was, gegen, ernst) => {
                    use zimmerei::heraldik::Rottenzeichen as Z;
                    let plaetze;
                    let (zeichen, wort) = match was {
                        Vorhaben::Wehr(oben, unten) => {
                            plaetze = format!("{oben} oben, {unten} dahinter");
                            (wappen::zeichen(Z::Stellung, 34.), plaetze.as_str())
                        }
                        Vorhaben::Halten => (wappen::zeichen(Z::Haelt, 34.), "Hier aufstellen"),
                        Vorhaben::Angreifen => (wappen::zeichen(Z::Kaempft, 34.), "Angreifen"),
                        Vorhaben::Belagern => (wappen::zeichen(Z::Stellung, 34.), "Belagern"),
                        Vorhaben::Pluendern => (bild("knopf", "karre"), "Plündern"),
                    };
                    z.add_child(&w.bild(zeichen, 34., ""));
                    z.add_child(&w.text(wort, 18, true));
                    if let Some((h, prozent)) = gegen.and_then(|(nr, p)| Some((welt.herrschaft(nr)?, p))) {
                        z.add_child(&w.bild(wappen::schild(wappen::von(&h.wappen), 34.), 34., ""));
                        let p = prozent as f32 / 100.;
                        let mut k = w.balken(p, 90., 12., if p < 0.45 { KNAPP } else { WEISS });
                        k.set_v_size_flags(SizeFlags::SHRINK_CENTER);
                        z.add_child(&k);
                    }
                    if *ernst {
                        z.add_child(&w.text("Noch ein Klick, und ihr seid Feinde", 18, true));
                    }
                }
                Hand::Verwehrt(wort) => {
                    z.add_child(&w.bild(bild("knopf", "nein"), 30., ""));
                    z.add_child(&w.text(wort, 17, true));
                }
                Hand::Kopf(id) => z.add_child(&w.bild(gesicht(welt.wer(*id)?), 50., "")),
                Hand::Tut((ordner, name), wort, haus, wen) => {
                    z.add_child(&w.bild(bild(ordner, name), 34., ""));
                    z.add_child(&w.text(wort, 17, true));
                    if let Some(p) = haus.map(baubild).or_else(|| Some(gesicht(welt.wer((*wen)?)?))) {
                        z.add_child(&w.text("→", 19, true));
                        z.add_child(&w.bild(p, 38., ""));
                    }
                }
            }
            let mut r = PanelContainer::new_alloc();
            r.add_theme_stylebox_override("panel", &schildchen());
            if matches!(was, Hand::Kopf(_)) {
                r.add_theme_stylebox_override("panel", &StyleBoxEmpty::new_gd());
            }
            stumm(&r.clone().upcast());
            stumm(&z.clone().upcast());
            r.add_child(&z);
            Some(r.upcast())
        });
        if *was != Hand::Leer {
            self.hand.knoten.reset_size();
            let (g, k) = (self.wurzel.get_size(), self.hand.knoten.get_size());
            self.hand.knoten.set_position(Vector2::new((wo.x + 24.).min(g.x - k.x - 6.), (wo.y + 24.).min(g.y - k.y - 6.)));
        }
    }
    /// Whatever takes a moment says so before it begins.
    pub fn moment(&mut self, was: &str, (ordner, name): (&str, &str)) {
        let w = self.werk.clone();
        let mut r = w.rahmen("schild", 20.);
        let mut z = w.zeile(14);
        z.add_child(&w.bild(bild(ordner, name), 44., ""));
        z.add_child(&w.titel(was, 28, true));
        r.add_child(&z);
        self.schleier.set_visible(true);
        self.mitte.stempel = 0;
        leeren(&self.mitte.knoten);
        self.mitte.knoten.add_child(&r);
        self.takt = 9.;
    }
    /// While it is being measured nobody should think that the game hangs: how long it still takes.
    pub fn messzeit(&mut self, rest: Option<f32>) {
        let Some(s) = rest.map(|r| r.ceil() as i32) else {
            if let Some((mut k, ..)) = self.messuhr.take() {
                k.queue_free();
            }
            return;
        };
        let w = self.werk.clone();
        let oben = self.oben + LUFT;
        let (k, l, da) = self.messuhr.get_or_insert_with(|| {
            let mut mitte = CenterContainer::new_alloc();
            mitte.set_mouse_filter(MouseFilter::IGNORE);
            mitte.set_anchors_and_offsets_preset(LayoutPreset::TOP_WIDE);
            let mut r = w.rahmen("schild", 12.);
            let l = w.titel("", 24, true);
            r.add_child(&l);
            mitte.add_child(&r);
            self.wurzel.add_child(&mitte);
            (mitte.upcast(), l, -1)
        });
        if k.get_offset(Side::TOP) != oben {
            k.set_offset(Side::TOP, oben);
        }
        if *da != s {
            *da = s;
            l.set_text(&format!("Es wird gemessen, noch {}:{:02}", s / 60, s % 60));
        }
    }
    /// What may stand on this spot, right beside the mouse.
    pub fn platzmenue(&mut self, welt: &Welt, wahl: Wahl, strasse: Option<&Angebot>, wo: Option<Vector2>) {
        let boden = match wahl {
            Wahl::Platz(o) if strasse.is_none() => Some(boden(welt, o)),
            _ => None,
        };
        let arten = match wahl {
            // Where everybody walks nobody builds a house.
            Wahl::Platz(o) if boden.as_ref().is_some_and(|b| !b.2) => self.passend.fuer(welt, o),
            _ => Some(vec![]),
        };
        // Still trying: the ring on the ground shows already, the card comes when it is whole.
        let boden = boden.filter(|_| arten.is_some());
        let arten = arten.unwrap_or_default();
        let st = stempel(|h| {
            arten.iter().for_each(|a| (*a as u8).hash(h));
            boden.hash(h);
            strasse.hash(h);
        }) | 1;
        if st != self.platz_stempel {
            self.platz_stempel = st;
            leeren(&self.platz);
            if let Some(s) = strasse {
                self.platz.add_child(&self.werk.strassenkarte(s));
            } else if let (Wahl::Platz(o), Some((zeichen, was, _))) = (wahl, boden) {
                let w = self.werk.clone();
                let mut r = w.rahmen("tafel", 17.);
                let mut s = w.stapel(6);
                let mut kopf = w.zeile(8);
                kopf.add_child(&w.bild(bild(zeichen.0, &zeichen.1), 26., ""));
                kopf.add_child(&w.text(&was, 19, false));
                // The frame's post on the right would touch the last letter.
                let mut luft = Control::new_alloc();
                luft.set_custom_minimum_size(Vector2::new(4., 0.));
                kopf.add_child(&luft);
                s.add_child(&kopf);
                if !arten.is_empty() {
                    let mut g = w.raster(4.min(arten.len() as i32), 5);
                    for a in arten {
                        g.add_child(&w.bauknopf(welt, a, 66., false, Wunsch::BauHier(a, o)));
                    }
                    s.add_child(&g);
                }
                r.add_child(&s);
                self.platz.add_child(&r);
            }
        }
        if let (Some(p), Some(k)) = (wo, self.platz.get_children().iter_shared().next()) {
            let gr = self.wurzel.get_size();
            let k = k.cast::<Control>().get_size();
            let mut o = Vector2::new((p.x + 14.).min(gr.x - k.x - 8.), (p.y - k.y - 12.).max(110.));
            // The steward's words hang there, he does not step aside.
            if o.x + k.x > gr.x - 450. && o.y < 400. {
                o.x = (p.x - k.x - 14.).min(gr.x - 450. - k.x).max(8.);
            }
            self.platz.set_position(o);
        }
    }
    /// Signs that float over houses and heads.
    pub fn schweben(&mut self, zeichen: &[(Vector2, Option<Gd<Texture2D>>, f32)]) {
        while self.schwebend.len() < zeichen.len() {
            let r = self.werk.bild(None, 10., "");
            self.schwebe.add_child(&r);
            self.schwebend.push(r);
        }
        for (i, r) in self.schwebend.iter_mut().enumerate() {
            let Some((p, t, px)) = zeichen.get(i) else {
                r.set_visible(false);
                continue;
            };
            r.set_visible(true);
            if r.get_texture() != *t {
                r.set_texture(t.as_ref());
            }
            r.set_custom_minimum_size(Vector2::ZERO);
            r.set_size(Vector2::new(*px, *px));
            r.set_position(*p - Vector2::new(px / 2., *px));
        }
    }
    /// What hangs over the picture already: a shield that calls for help stands beside it, never behind it.
    pub fn verstellt(&self) -> Vec<Rect2> {
        let da = |k: &Gd<Control>| k.is_visible_in_tree().then(|| k.get_global_rect()).filter(|r| r.size.x > 1. && r.size.y > 1.);
        [&self.kampf, &self.halt, &self.vogt, &self.seite].into_iter().filter_map(|e| da(&e.knoten.clone().upcast())).chain(self.aushang.orte()).collect()
    }
    /// A shield on red that breathes, at this spot of the picture.
    pub fn warnen(&mut self, wo: &[(Vector2, usize)]) {
        for p in self.warnung.iter_mut().skip(wo.len()) {
            p.set_visible(false);
        }
        while self.warnung.len() < wo.len() {
            let mut p = Panel::new_alloc();
            let mut rot = StyleBoxFlat::new_gd();
            rot.set_bg_color(Color::from_rgb(0.72, 0.09, 0.06));
            rot.set_border_color(Color::from_rgb(1., 0.82, 0.45));
            rot.set_border_width_all(4);
            rot.set_corner_radius_all(38);
            rot.set_shadow_color(Color::from_rgba(1., 0.15, 0.05, 0.5));
            rot.set_shadow_size(10);
            p.add_theme_stylebox_override("panel", &rot);
            p.set_mouse_filter(MouseFilter::IGNORE);
            p.set_size(Vector2::new(76., 76.));
            p.set_pivot_offset(Vector2::new(38., 38.));
            let mut b = self.werk.bild(bild("knopf", "wache"), 48., "");
            b.set_position(Vector2::new(14., 14.));
            p.add_child(&b);
            let mut n = self.werk.text("", 22, true);
            n.set_name("zahl");
            n.set_position(Vector2::new(52., 44.));
            p.add_child(&n);
            self.schwebe.add_child(&p);
            self.warnung.push(p);
        }
        let puls = (Time::singleton().get_ticks_msec() as f32 * 0.005).sin();
        for (p, (wo, koepfe)) in self.warnung.iter_mut().zip(wo) {
            p.set_visible(true);
            if let Some(mut n) = p.try_get_node_as::<Label>("zahl") {
                n.set_text(&koepfe.to_string());
            }
            p.set_scale(Vector2::ONE * (1. + 0.09 * puls));
            p.set_position(*wo - Vector2::new(38., 38.));
        }
    }
}
impl Werk {
    /// What can become of the glowing stretch: gravel, stone, the whole main street, or grass again.
    fn strassenkarte(&self, s: &Angebot) -> Gd<PanelContainer> {
        let w = self;
        let mut r = w.rahmen("tafel", 15.);
        let mut z = w.zeile(8);
        // The main street counts only what it still lacks, so each price says for how many metres.
        let meter = |n: u32| {
            let mut m = w.text(&format!("{n} m"), 16, false);
            m.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
            m
        };
        for (p, name, titel) in [(&s.kies, "kiesweg", "Kiesweg"), (&s.pflaster, "pflaster", "Pflasterstraße")] {
            let Some(p) = p else { continue };
            let mut v = w.stapel(3);
            let zu = {
                let (w, p, text) = (w.clone(), p.clone(), if name == "pflaster" { texte::PFLASTER } else { texte::KIES });
                move || {
                    let mut v = w.stapel(5);
                    v.add_child(&w.titel(titel, 21, false));
                    v.add_child(&w.text(&umbrich(text), 17, false));
                    v.add_child(&w.schneller(p.trocken, 28., false));
                    let mut n = w.zeile(6);
                    n.add_child(&w.text("Bei Regen", 17, false));
                    n.add_child(&w.schneller(p.nass, 28., false));
                    v.add_child(&n);
                    v.upcast()
                }
            };
            v.add_child(&w.knopf_mit(bild("bau", name), 74., p.erste, titel, Rc::new(zu), Wunsch::Strasse(p.decke)));
            v.add_child(&w.preiszeile(&p.preis));
            v.add_child(&meter(p.meter));
            z.add_child(&v);
        }
        if let Some(p) = &s.haupt {
            let mut v = w.stapel(3);
            v.add_child(&w.knopf(bild("bau", "hauptstrasse"), 74., false, texte::HAUPTSTRASSE, Wunsch::Hauptstrasse));
            v.add_child(&w.preiszeile(&p.preis));
            v.add_child(&meter(p.meter));
            z.add_child(&v);
        }
        if s.fest > 0 {
            let mut v = w.stapel(3);
            v.add_child(&w.knopf(bild("knopf", "strasse_weg"), 52., false, "Entferne den Weg. Die meisten Steine bekommst du zurück.", Wunsch::Rueckbau));
            v.add_child(&meter(s.fest));
            z.add_child(&v);
        }
        // Length and use stand at the pointer.
        let mut alles = w.stapel(5);
        alles.add_child(&z);
        if let Some(n) = &s.nein {
            let mut t = w.satz(n, 16, 150.);
            t.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
            alles.add_child(&t);
        }
        r.add_child(&alles);
        r
    }
}
