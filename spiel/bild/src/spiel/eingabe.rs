//! The mouse: what lies under it, and what a click does.
use crate::*;

/// So many seconds lie between seeing somebody and the click on them.
const HAND: f32 = 0.25;
impl Spiel {
    /// One step back: a sheet, then the tool, then the choice, then the open row of houses.
    pub(crate) fn zurueck(&mut self) {
        // Whatever the left hand still holds is dropped as well.
        (self.links, self.gedrueckt) = (false, None);
        if let Some(t) = &mut self.teile {
            t.kamera.zieht = false;
        }
        if self.messung.is_some() {
            self.messung_aus();
            return self.post.borrow_mut().push(Wunsch::Blatt(Some(Blatt::Titel)));
        }
        if self.blatt == Some(Blatt::Titel) {
            return;
        }
        if self.blatt.is_some() {
            self.post.borrow_mut().push(Wunsch::Blatt(None));
            return;
        }
        if self.modus == Modus::Schau && self.wahl == Wahl::Nichts {
            if self.gruppe.take().is_none() {
                return;
            }
        }
        if self.modus == Modus::Heer && self.hand_weg() {
            return;
        }
        if self.modus == Modus::Reihe(Art::Weg) {
            self.weg_fertig();
            return self.klick("swipe");
        }
        if self.modus == Modus::Zug && self.entwurf.zurueck() {
            return self.klick("swipe");
        }
        self.klick("swipe");
        (self.modus, self.wahl) = (Modus::Schau, Wahl::Nichts);
        self.linie.clear();
        self.pinsel.clear();
        self.dreh = None;
        if let Some(t) = &mut self.teile {
            t.tafel.sofort();
        }
    }
    pub(crate) fn klick(&mut self, was: &str) {
        if was.is_empty() {
            return;
        }
        if let Some(t) = &mut self.teile {
            t.ton.klick(was, 0.5);
        } else if let Some(a) = &mut self.auftritt {
            a.klick(was, 0.5);
        }
    }
    /// The first house on a line. The block of each sorts out most, then the walls and roofs themselves count.
    pub(crate) fn durch(&self, t: &Teile, a: Vector3, r: Vector3, felder: bool) -> (f32, Option<u32>) {
        let mut haus = (f32::MAX, None);
        let mut reihe = vec![];
        let laenge = (r.x * r.x + r.z * r.z).max(1e-8);
        for b in haeuser::nachbarn::alle(&self.welt) {
            // Reject distant plots in the ground plane before reading heights and rotating the ray.
            let m = b.art.plan().mass;
            let (x, z) = (b.ort[0] - a.x, b.ort[1] - a.z);
            let d = ((x * r.x + z * r.z) / laenge).clamp(0., 500.);
            let (dx, dz) = (x - d * r.x, z - d * r.z);
            if dx * dx + dz * dz > 0.25 * ((m[0] + 3.).powi(2) + (m[1] + 3.).powi(2)) {
                continue;
            }
            let form = t.haeuser.alle.get(&b.id);
            if b.zeltlager && form.is_none() {
                continue;
            }
            // Corn hides nobody.
            if !felder && (form.is_none() || matches!(b.art, Art::Acker | Art::Weide | Art::Weinberg | Art::Hopfengarten)) {
                continue;
            }
            let h = form.map_or(1., |h| h.plan.bau.hoehe) + 1.;
            let u = Vector3::new(b.ort[0], self.welt.land.y(b.ort) - 0.4, b.ort[1]);
            let (s, c) = b.dreh.sin_cos();
            let lok = |v: Vector3| Vector3::new(v.x * c - v.z * s, v.y, v.x * s + v.z * c);
            let (o, d) = (lok(a - u), lok(r));
            let (mut t0, mut t1) = (0f32, 500f32);
            let rand = if form.is_some() { 1.5 } else { 0. };
            for (o, d, lo, hi) in [(o.x, d.x, -m[0] / 2. - rand, m[0] / 2. + rand), (o.y, d.y, 0., h), (o.z, d.z, -m[1] / 2. - rand, m[1] / 2. + rand)] {
                let (p, q) = ((lo - o) / d, (hi - o) / d);
                (t0, t1) = (t0.max(p.min(q)), t1.min(p.max(q)));
            }
            if t0 < t1 {
                reihe.push((t0, b, form));
            }
        }
        // The nearest block first: behind a wall that was hit nothing needs to be looked at.
        reihe.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (t0, b, form) in reihe {
            if t0 >= haus.0 {
                break;
            }
            let wo = match form {
                Some(h) => h.trifft(a, r, if b.stufe > 0 { b.fortschritt().max(0.001) } else { b.fortschritt() }),
                None => Some(t0),
            };
            if let Some(w) = wo.filter(|w| *w < haus.0) {
                haus = (w, Some(b.id));
            }
        }
        haus
    }
    /// Which person or house is under the mouse.
    pub(crate) fn treffer(&self, t: &Teile) -> Wahl {
        self.ziel(t, None)
    }
    pub(crate) fn ziel(&self, t: &Teile, name: Option<&mut Option<benennen::Name>>) -> Wahl {
        if let Some(wahl) = zeichen_unter_maus(&self.blasen, self.maus, self.modus) {
            return wahl;
        }
        let k = &t.kamera.knoten;
        let auge = k.get_position();
        let durch = |a, r, felder| self.durch(t, a, r, felder);
        let (von, richtung) = (k.project_ray_origin(self.maus), k.project_ray_normal(self.maus));
        let boden = self.unter.map_or(f32::MAX, |u| u.distance_to(von));
        let mut strahl = benennen::Strahl::neu(von, richtung, boden + 0.15);
        if name.is_some() {
            strahl.suche(&self.welt, t);
        }
        // While the horn blows, both sides are outlined through the roofs, and what one sees one can point at.
        let horn = self.welt.gefecht();
        let kampf = |m: &regeln::Mensch| self.welt.gehoerter_dieb(m) || horn && m.drin.is_none() && (matches!(m.rolle, Rolle::Raeuber(_)) || self.welt.ist_wache(m));
        let nah = self
            .welt
            .leute
            .iter()
            .filter_map(|m| {
                let p = t.leute.ort(m.id)? + Vector3::new(0., 0.95, 0.);
                // Beside the eye the projection blows up, such a person is not on the screen.
                if p.distance_squared_to(auge) > 95. * 95. || !strahl.am_menschen(p) || !k.is_position_in_frustum(p) {
                    return None;
                }
                let halb = (k.unproject_position(p + Vector3::new(0., 0.85, 0.)) - k.unproject_position(p)).length().max(11.);
                let weit = |p: Vector3| ((k.unproject_position(p) - self.maus) / Vector2::new(halb * 0.62, halb * 1.1)).length();
                // Whoever walks has gone on by the time the finger is down, the more so the faster the days go by: a click where they just were counts too.
                let eben = Vector3::new(m.blick.sin(), 0., m.blick.cos()) * (m.tempo * self.welt.eile * HAND).min(1.6);
                let d = [0., 0.5, 1.].into_iter().map(|x| weit(p - eben * x)).fold(f32::MAX, f32::min);
                // Whoever stands behind a roof is not what one points at.
                let frei = || {
                    let r = p - auge;
                    durch(auge, formen::richtung(r, Vector3::UP), false).0 > r.length()
                };
                // In the corn half of somebody is hidden, there a near miss counts too.
                let feld = || self.welt.bauten.iter().any(|b| matches!(b.art, Art::Acker | Art::Weide | Art::Weinberg | Art::Hopfengarten) && b.drin(m.ort, 0.));
                (d < 1.6 && (kampf(m) || strahl.davor(p)) && (d < 1. || feld() || matches!(m.rolle, Rolle::Raeuber(_)) && kampf(m)) && (kampf(m) || frei())).then_some((d, m.id))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, id)) = nah {
            return Wahl::Mensch(id);
        }
        // Ox and covered wagon belong to the dealer who drives them.
        let wagen = self
            .welt
            .leute
            .iter()
            .filter(|m| matches!(m.rolle, Rolle::Haendler(_)))
            .filter_map(|m| m.zug.map(|z| (m.id, z)))
            .flat_map(|(id, z)| z.into_iter().zip([1.1f32, 1.7]).map(move |(o, r)| (id, o, r)));
        let getroffen = wagen
            .filter_map(|(id, o, r)| {
                let p = Vector3::new(o[0], self.welt.land.y(o) + 1., o[1]);
                if !k.is_position_in_frustum(p) || p.distance_to(auge) > 140. {
                    return None;
                }
                let halb = (k.unproject_position(p + Vector3::new(0., r, 0.)) - k.unproject_position(p)).length().max(12.);
                let d = (k.unproject_position(p) - self.maus).length();
                let s = p - auge;
                (d < halb && durch(auge, formen::richtung(s, Vector3::UP), false).0 > s.length() - r).then_some((d, id, r))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, id, r)) = getroffen {
            if let Some(name) = name {
                *name = Some(if r < 1.5 { benennen::wort("Ochse", "weide") } else { benennen::wort("Händlerwagen", "karre") });
            }
            return Wahl::Mensch(id);
        }
        let haus = durch(von, richtung, true);
        let am_feuer = || self.unter.is_some_and(|u| self.welt.feuerstelle().is_some_and(|f| abstand(f.ort, [u.x, u.z]) < 2.4));
        if let Some(name) = name {
            let familie = strahl.familie;
            *name = strahl.vor(haus.0);
            if let Some(id) = familie.filter(|_| name.is_some()) {
                return Wahl::Zelt(id);
            }
            if name.is_some() && !haus.1.and_then(|id| self.welt.bau(id)).is_some_and(|b| !b.fertig()) {
                // The fire itself belongs to the camp as much as the ground around it.
                return if am_feuer() { Wahl::Bau(self.welt.bauten[0].id) } else { Wahl::Nichts };
            }
        }
        let wessen = |id| if self.welt.bau(id).is_some() { Wahl::Bau(id) } else { Wahl::Nachbar(id) };
        if let Some(id) = haus.1.filter(|_| haus.0 < boden + 1.) {
            return wessen(id);
        }
        let Some(u) = self.unter else { return Wahl::Nichts };
        let o = [u.x, u.z];
        if am_feuer() {
            return Wahl::Bau(self.welt.bauten[0].id);
        }
        // The yard belongs to the house, and so does a site where nothing stands yet.
        let hof = haeuser::nachbarn::alle(&self.welt).filter(|b| !b.zeltlager).find(|b| {
            let (m, (s, c)) = (b.art.plan().mass, b.dreh.sin_cos());
            let (x, z) = (o[0] - b.ort[0], o[1] - b.ort[1]);
            (x * c - z * s).abs() < m[0] / 2. && (x * s + z * c).abs() < m[1] / 2.
        });
        if let Some(b) = hof {
            return wessen(b.id);
        }
        if let Some(i) = self.welt.ader_bei(o).filter(|&i| abstand(self.welt.adern[i].ort, o) < 3.5) {
            return Wahl::Ader(i);
        }
        let g = self.welt.land.gebiet(o);
        if !self.welt.land.gebiete[g].eigen {
            return Wahl::Gebiet(g);
        }
        Wahl::Platz(o)
    }
    /// Two fingers on a trackpad. A swipe belongs to where it began, and so does what still rolls on when the fingers are off:
    /// a list that closes does not push the valley along, and the valley does not turn pages.
    pub(crate) fn geste(&mut self, e: Gd<InputEvent>) {
        let hier = self.blatt.is_none() && self.bilder.is_none() && !self.ueber_tafel();
        let welt = self.wischt.filter(|w| w.0.elapsed().as_millis() < 200).map_or(hier, |w| w.1);
        self.wischt = Some((std::time::Instant::now(), welt));
        if welt
            && self.blatt.is_none()
            && let Some(t) = &mut self.teile
        {
            t.kamera.ereignis(&e, self.unter, false);
        }
        if (welt || hier)
            && let Some(mut v) = self.base().get_viewport()
        {
            v.set_input_as_handled();
        }
    }
    pub(crate) fn eingabe(&mut self, e: Gd<InputEvent>) {
        // Whoever rolls a list means the list: Godot hands on every turn of the wheel the list had no use for.
        let rad = e
            .clone()
            .try_cast::<InputEventMouseButton>()
            .is_ok_and(|b| matches!(b.get_button_index(), MouseButton::WHEEL_UP | MouseButton::WHEEL_DOWN | MouseButton::WHEEL_LEFT | MouseButton::WHEEL_RIGHT));
        if e.clone().try_cast::<InputEventGesture>().is_ok() || rad && (self.blatt.is_some() || self.ueber_tafel()) {
            return;
        }
        // A click belongs to where it went down; letting go over the world does not count.
        if let Ok(b) = e.clone().try_cast::<InputEventMouseButton>() {
            self.vermessen(true);
            // A tap on a trackpad arrives together with the way there: the spot is the one under the mouse now, not the one of the last picture.
            if let Some(t) = &self.teile {
                self.unter = t.kamera.boden(&self.welt, self.maus);
            }
            if b.is_pressed() && b.get_button_index() == MouseButton::LEFT {
                self.blatt_geschlossen = self.blatt.is_some();
            }
            // Beside an open sheet the click closes it and counts, only the title stays in front.
            let vorn = self.blatt.is_some_and(|b| matches!(b, Blatt::Titel | Blatt::Ende) || b.vorn());
            if self.blatt.is_some() && !vorn && self.bilder.is_none() && b.is_pressed() && matches!(b.get_button_index(), MouseButton::LEFT | MouseButton::RIGHT) {
                // Out of the pause it only goes back to the game: whoever closes it did not mean what stands behind.
                let pause = self.blatt == Some(Blatt::Menue);
                let buch = self.blatt == Some(Blatt::Hausbuch);
                (self.blatt, self.wahl) = (None, Wahl::Nichts);
                self.klick(if buch { "buchZu" } else { "tafelZu" });
                if pause {
                    (self.links, self.rechts) = (false, false);
                    return;
                }
            }
            let welt = self.bilder.is_none() && self.blatt.is_none();
            match (b.get_button_index(), b.is_pressed()) {
                (MouseButton::LEFT, true) => self.links = welt,
                (MouseButton::RIGHT, true) => self.rechts = welt,
                (MouseButton::LEFT, false) if !std::mem::take(&mut self.links) => {
                    (self.gedrueckt, self.fuehrung.rahmen) = (None, None);
                    if let Some(t) = &mut self.teile {
                        t.kamera.zieht = false;
                    }
                    return;
                }
                (MouseButton::RIGHT, false) if !std::mem::take(&mut self.rechts) => return,
                _ => {}
            }
        }
        if self.bilder.is_some() || self.blatt.is_some_and(|b| b == Blatt::Titel || b.vorn()) {
            return;
        }
        let malt = matches!(self.modus, Modus::Bau(_) | Modus::Reihe(_) | Modus::Revier(_)) && self.gedrueckt.is_some()
            || !self.pinsel.is_empty()
            || self.entwurf.greift.is_some()
            || self.fuehrung.rahmen.is_some();
        let unter = self.unter;
        let Some(t) = &mut self.teile else { return };
        t.kamera.ereignis(&e, unter, malt);
        let zieht = t.kamera.zieht;
        if let Ok(m) = e.clone().try_cast::<InputEventMouseMotion>() {
            // Holding the button and moving turns the house towards the mouse.
            if let (Some(p), Some(u), true) = (self.gedrueckt, unter, m.get_button_mask().is_set(MouseButtonMask::LEFT)) {
                if matches!(self.modus, Modus::Bau(_)) && abstand(p, [u.x, u.z]) > 2.2 {
                    self.dreh = Some((u.x - p[0]).atan2(u.z - p[1]));
                }
            }
            if let (Some(l), Some(u)) = (self.pinsel.last(), unter) {
                if abstand(*l, [u.x, u.z]) > 0.8 {
                    self.pinsel.push([u.x, u.z]);
                }
            }
            return;
        }
        let Ok(b) = e.try_cast::<InputEventMouseButton>() else { return };
        let ort = unter.map(|u| [u.x, u.z]);
        match (b.get_button_index(), b.is_pressed()) {
            (MouseButton::LEFT, true) => {
                if matches!(self.modus, Modus::Bau(_) | Modus::Reihe(_) | Modus::Revier(_)) {
                    self.gedrueckt = ort;
                }
                if self.modus == Modus::Heer {
                    self.fuehrung.rahmen = Some(self.maus);
                    self.fuehrung.anfang = ort.filter(|_| self.fuehrung.hand == tafel::Rottenhand::Linie);
                }
                if let (Modus::Zug, Some(o)) = (self.modus, ort) {
                    self.entwurf.fasse(o);
                }
                let strasse = self.modus == Modus::Reihe(Art::Weg);
                if let Some(o) = ort.filter(|_| strasse) {
                    self.pinsel = vec![o];
                }
                if let (Modus::Reihe(_), Some(o)) = (self.modus, ort.filter(|_| !strasse)) {
                    if self.linie.is_empty() {
                        self.linie.push(o);
                    }
                }
            }
            (MouseButton::LEFT, false) => {
                let gedrueckt = self.gedrueckt.take();
                self.los(gedrueckt, ort, zieht);
            }
            (MouseButton::RIGHT, false) if !zieht && !self.befiehl(ort) => self.zurueck(),
            _ => {}
        }
        if let Some(t) = &mut self.teile {
            t.tafel.sofort();
        }
    }
    /// Whether the mouse is on a panel. The slips above the houses belong to the world.
    pub(crate) fn ueber_tafel(&self) -> bool {
        let Some(k) = self.base().get_viewport().and_then(|v| v.gui_get_hovered_control()) else { return false };
        self.teile.as_ref().is_none_or(|t| !t.tafel.schwebe.is_ancestor_of(&k) && !t.tafel.platz.is_ancestor_of(&k))
    }
    /// Right click with somebody chosen: a guard goes there, everybody else works there.
    fn befiehl(&mut self, ort: Option<Ort>) -> bool {
        if self.modus == Modus::Heer && self.hand_weg() || self.rottenklick() {
            return true;
        }
        // Pointed at a robber it is an attack, not a walk.
        if matches!(self.modus, Modus::Schau | Modus::Wache)
            && let Some(z) = self.feind_unter_maus()
        {
            return self.angreifen(z);
        }
        // A tower in the choice sends its own guards.
        if let (Modus::Schau, Wahl::Bau(id), Some(o)) = (self.modus, self.wahl, ort) {
            if self.welt.bau(id).is_some_and(|b| b.art == Art::Wachturm && b.fertig()) && self.welt.haende(id) > 0 {
                self.stelle_auf(id, o);
                return true;
            }
        }
        let (Modus::Schau, Wahl::Mensch(id), Some(o)) = (self.modus, self.wahl, ort) else { return false };
        let Some(m) = self.welt.wer(id).filter(|m| m.rolle == Rolle::Dorf && m.tauglich()) else { return false };
        if self.welt.ist_wache(m) {
            self.schicke(vec![id], o);
            return true;
        }
        let Some(t) = self.leihe() else { return false };
        let wahl = self.treffer(&t);
        self.teile = t.zurueck();
        let Wahl::Bau(b) = wahl else { return false };
        if self.welt.bau(b).is_none_or(|b| b.stellen() == 0) {
            return false;
        }
        self.setze_um(id, b);
        true
    }
    /// The robber the mouse points at, or the one a step beside it: they do not stand still.
    pub(crate) fn feind_unter_maus(&mut self) -> Option<u32> {
        let t = self.leihe()?;
        let wahl = self.treffer(&t);
        let feind = |m: &&regeln::Mensch| matches!(m.rolle, Rolle::Raeuber(_)) && m.tot().is_none();
        let nah = || {
            let k = &t.kamera.knoten;
            let weit = |m: &regeln::Mensch| {
                let p = t.leute.ort(m.id).filter(|p| !k.is_position_behind(*p))? + Vector3::UP * 0.9;
                let handbreit = (k.unproject_position(p) - k.unproject_position(p + k.get_global_basis().col_a() * 1.3)).length();
                Some((k.unproject_position(p) - self.maus).length()).filter(|d| *d < handbreit.max(16.))
            };
            self.welt.leute.iter().filter(feind).filter_map(|m| Some((weit(m)?, m.id))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
        };
        let id = match wahl {
            Wahl::Mensch(id) if self.welt.wer(id).as_ref().is_some_and(feind) => Some(id),
            _ => nah(),
        };
        self.teile = t.zurueck();
        id
    }
    /// Those who are chosen go for him, otherwise everybody with a spear.
    pub(crate) fn angreifen(&mut self, z: u32) -> bool {
        let Some((ort, rolle)) = self.welt.wer(z).map(|m| (m.ort, m.rolle)) else { return false };
        let mut wer: Vec<u32> = match self.wahl {
            _ if self.modus == Modus::Wache => vec![],
            Wahl::Bau(b) => self.welt.leute.iter().filter(|m| m.arbeit == Some(b) && self.welt.ist_wache(m)).map(|m| m.id).collect(),
            Wahl::Mensch(id) => self.welt.wer(id).filter(|m| self.welt.ist_wache(m)).map(|m| m.id).into_iter().collect(),
            _ => vec![],
        };
        // With robbers in the street nobody walks off to a camp in the hills because of one click.
        if wer.is_empty() && self.welt.alarm() && matches!(rolle, Rolle::Raeuber(b) if self.welt.banden.iter().any(|x| x.id == b && x.lager.is_some())) {
            self.rufe("Wehre zuerst den Angriff im Dorf ab.");
            self.klick("fehler");
            return true;
        }
        if wer.is_empty() {
            wer = self.welt.dorf().filter(|m| self.welt.ist_wache(m)).map(|m| m.id).collect();
        }
        if wer.is_empty() {
            self.rufe("Für diesen Einsatz fehlt eine bewaffnete Wache.");
            self.klick("fehler");
            return true;
        }
        let bande = |f: fn(&regeln::kampf::Bande) -> bool| matches!(rolle, Rolle::Raeuber(b) if self.welt.banden.iter().any(|x| x.id == b && f(x)));
        let befehl = if bande(|b| b.dieb) {
            Befehl::Stellen(z)
        } else if bande(|b| b.rast && !b.verfolgt) {
            let Rolle::Raeuber(b) = rolle else { return false };
            Befehl::Nachsetzen(b, false)
        } else {
            Befehl::Greif(wer, z)
        };
        let gut = self.welt.befehl(befehl).is_ok();
        if gut {
            self.ziel = Some((ort, self.uhr));
            self.modus = Modus::Schau;
        }
        self.klick(if gut { "command" } else { "fehler" });
        true
    }
    pub(crate) fn faehnchen_unter_maus(&self) -> Option<Vec<u32>> {
        self.teile.as_ref().and_then(|t| t.truppe.faehnchen_bei(&t.kamera.knoten, self.maus)).map(<[u32]>::to_vec)
    }
    /// The red shield: everybody with a spear goes there.
    pub(crate) fn schild_getroffen(&mut self) -> bool {
        let Some(o) = self.schild.iter().find(|s| (s.1 - self.maus).length() < 40.).map(|s| s.2) else { return false };
        let ids: Vec<u32> = self.welt.dorf().filter(|m| self.welt.ist_wache(m)).map(|m| m.id).collect();
        if ids.is_empty() {
            self.rufe("Du brauchst dafür eine Wache mit einem Spieß.");
        } else {
            self.schicke(ids, o);
        }
        if let Some(t) = &mut self.teile {
            t.kamera.springe(o[0], o[1]);
        }
        true
    }
    /// Off to this place, or to the nearest dry one. Says so when nobody gets there.
    pub(crate) fn schicke(&mut self, ids: Vec<u32>, o: Ort) -> bool {
        match self.welt.postenplatz(o).and_then(|p| self.welt.befehl(Befehl::Wache(ids, Some(o))).map(|_| p)) {
            Ok(p) => {
                self.klick("command");
                self.ziel = Some((p, self.uhr));
                true
            }
            Err(n) => {
                self.klick("fehler");
                self.rufe(texte::nein(n));
                false
            }
        }
    }
    /// The guards of one tower take their stand here.
    pub(crate) fn stelle_auf(&mut self, turm: u32, o: Ort) {
        let ids: Vec<u32> = self.welt.leute.iter().filter(|m| m.arbeit == Some(turm)).map(|m| m.id).collect();
        self.schicke(ids, o);
    }
    /// The nearest free pair of hands comes to this place.
    pub(crate) fn einstellen(&mut self, id: u32) {
        let Some(ort) = self.welt.bau(id).map(|b| b.ort) else { return self.klick("fehler") };
        let frei = self.welt.dorf().filter(|m| m.arbeit.is_none() && m.tauglich() && !m.krank());
        let Some(m) = frei.min_by(|a, b| abstand(a.ort, ort).total_cmp(&abstand(b.ort, ort))).map(|m| m.id) else {
            self.rufe("Niemand ist frei. Zieh jemanden von einem anderen Arbeitsplatz ab.");
            self.post.borrow_mut().push(Wunsch::Blatt(Some(Blatt::Leute)));
            return;
        };
        self.setze_um(m, id);
    }
    /// With somebody chosen and the mouse on a house: who, where to, and whether one there would have to go.
    pub(crate) fn umsetzbar(&self) -> Option<(u32, u32, bool)> {
        let (Modus::Schau, Wahl::Mensch(id), Some(b)) = (self.modus, self.wahl, self.ueber) else { return None };
        let m = self.welt.wer(id).filter(|m| m.rolle == Rolle::Dorf && m.tauglich() && m.arbeit != Some(b) && !self.welt.ist_wache(m))?;
        let haende = self.welt.bau(b)?.stellen();
        (haende > 0).then(|| (m.id, b, self.welt.haende(b) >= haende))
    }
    pub(crate) fn setze_um(&mut self, mensch: u32, id: u32) -> bool {
        let Some(b) = self.welt.bau(id) else { return false };
        let (steht, ort) = (b.fertig(), b.ort);
        if b.stellen() == 0 {
            self.rufe("Hier kannst du niemanden zur Arbeit einteilen.");
            self.klick("fehler");
            return false;
        }
        let da: Vec<u32> = self.welt.dorf().filter(|m| m.arbeit == Some(id) && m.id != mensch).map(|m| m.id).collect();
        let gut = self.welt.befehl(Befehl::Umsetzen { mensch, bau: Some(id) });
        // Where it was full two have changed over, and one says so.
        let geht = da.into_iter().filter_map(|w| self.welt.wer(w)).find(|m| m.arbeit != Some(id));
        let tausch = geht.zip(self.welt.wer(mensch)).map(|(a, b)| format!("{} kommt, {} geht", b.name, a.name));
        match gut {
            Err(n) => self.rufe(texte::nein(n)),
            Ok(()) if tausch.is_some() => {
                self.ziel = Some((ort, self.uhr));
                self.rufe(&tausch.unwrap_or_default());
            }
            Ok(()) if !steht => self.rufe("Die Arbeit beginnt, sobald der Bau fertig ist."),
            Ok(()) => self.ziel = Some((ort, self.uhr)),
        }
        self.klick(if gut.is_ok() { "knopf" } else { "fehler" });
        gut.is_ok()
    }
    /// Whoever is asked whispers it on.
    pub(crate) fn zuhoeren(&mut self, w: Wahl) {
        let hier = |g: &regeln::nacht::Geruecht| match w {
            Wahl::Mensch(id) => g.mensch == id,
            Wahl::Bau(id) => self.welt.bau(id).is_some_and(|b| b.art == Art::Taverne),
            _ => false,
        };
        if self.welt.getuschel().is_some_and(hier) {
            let _ = self.welt.befehl(Befehl::Zuhoeren);
        }
    }
    /// Nobody else hears of this press.
    fn verschluckt(&self) {
        if let Some(mut v) = self.base().get_viewport() {
            v.set_input_as_handled();
        }
    }
    /// Whatever the mouse does, before a panel hears of it.
    pub(crate) fn anfassen(&mut self, e: Gd<InputEvent>) {
        self.still = 0.;
        self.probe.iter_mut().for_each(|p| p.kommt(&e));
        let drueckt = |e: &Gd<InputEvent>| {
            e.clone().try_cast::<InputEventMouseButton>().is_ok_and(|b| b.is_pressed())
                || e.clone().try_cast::<godot::classes::InputEventKey>().is_ok_and(|k| k.is_pressed() && !k.is_echo())
        };
        if self.auftritt.as_ref().is_some_and(|a| a.verabschiedet()) {
            // Whoever is in a hurry may go at once.
            if drueckt(&e) {
                self.base().get_tree().quit();
            }
            return;
        }
        // In the dark a click means: no opening, please.
        if let Some(d) = self.dunkel.as_mut().filter(|d| !d.hebt()) {
            d.eilig |= drueckt(&e);
            self.verschluckt();
            return;
        }
        // Wendelin falls silent, and the click still does what it was meant for.
        if let Some(a) = self.auftritt.as_mut().filter(|a| !a.laeuft() && drueckt(&e)) {
            a.still();
        }
        // The second half of a double click belongs to what was there before, not to the sheet that has just come.
        if self.uhr - self.blatt_seit < 0.6 && e.clone().try_cast::<InputEventMouseButton>().is_ok_and(|b| b.is_pressed() && b.is_double_click()) {
            self.verschluckt();
            return;
        }
        // Any button of the mouse, any key: enough of the opening.
        if self.auftritt.as_ref().is_some_and(|a| a.laeuft()) {
            if drueckt(&e) {
                if let Some(a) = &mut self.auftritt {
                    a.ueberspringe();
                }
                self.blatt_seit = self.uhr;
                self.verschluckt();
            }
            return;
        }
        // Behind the curtain there is nothing to click on.
        if self.hinter_vorhang() && self.vorhang.as_ref().is_some_and(|v| !v.titel) {
            if let Some(mut v) = self.base().get_viewport().filter(|_| e.clone().try_cast::<InputEventMouseMotion>().is_err()) {
                v.set_input_as_handled();
            }
            return;
        }
        // The second press may land on a newly built card. Keep Godot's double click across that rebuild.
        if let Ok(b) = e.clone().try_cast::<InputEventMouseButton>()
            && b.is_pressed()
            && b.get_button_index() == MouseButton::LEFT
        {
            self.fuehrung.doppelt = b.is_double_click();
        }
        if self.spur.is_some() && e.clone().try_cast::<InputEventMouseButton>().is_ok() {
            self.klick_um = Some((std::time::Instant::now(), profil::faden()));
        }
        if let Ok(m) = e.clone().try_cast::<InputEventMouse>() {
            (self.maus, self.maus_fort) = (m.get_position(), false);
        }
        if e.clone().try_cast::<InputEventGesture>().is_ok() {
            return self.geste(e);
        }
        if let Some(t) = self.teile.as_mut().filter(|_| e.clone().try_cast::<InputEventMouseButton>().is_ok_and(|b| b.is_pressed())) {
            t.tafel.hinweis_weg();
        }
        // Nobody needs the keyboard, but everybody tries this key: back, and from an empty table into the pause.
        if e.clone().try_cast::<godot::classes::InputEventKey>().is_ok_and(|k| k.is_pressed() && !k.is_echo() && k.get_keycode() == godot::global::Key::ESCAPE)
            && self.bilder.is_none()
        {
            let leer = self.blatt.is_none() && self.modus == Modus::Schau && self.wahl == Wahl::Nichts && self.gruppe.is_none() && self.messung.is_none();
            if leer {
                self.post.borrow_mut().push(Wunsch::Blatt(Some(Blatt::Menue)));
            } else {
                self.zurueck();
            }
            self.verschluckt();
            return;
        }
        // The right button closes what lies on top, wherever the mouse is.
        if e.try_cast::<InputEventMouseButton>().is_ok_and(|b| b.is_pressed() && b.get_button_index() == MouseButton::RIGHT) && self.bilder.is_none() {
            let Some(mut v) = self.base().get_viewport() else { return };
            if self.blatt.is_some() || self.messung.is_some() || v.gui_get_hovered_control().is_some() {
                v.set_input_as_handled();
                self.zurueck();
            }
        }
    }
}

/// Each sign ends at its tip. A building tool still aims at the ground.
fn zeichen_unter_maus(zeichen: &[(Vector2, f32, Wahl)], maus: Vector2, modus: Modus) -> Option<Wahl> {
    let trifft =
        |b: &&(Vector2, f32, Wahl)| (modus == Modus::Schau || matches!(b.2, Wahl::Mensch(_))) && (maus.x - b.0.x).abs() < b.1 * 0.5 && (0. ..b.1).contains(&(b.0.y - maus.y));
    zeichen.iter().filter(trifft).min_by(|a, b| (a.0.x - maus.x).abs().total_cmp(&(b.0.x - maus.x).abs())).map(|b| b.2)
}

#[test]
fn bauring_und_fehlende_ware_gehoeren_zur_baustelle() {
    let ziel = Wahl::Bau(42);
    let z = [(Vector2::new(100., 90.), 60., ziel), (Vector2::new(128., 90.), 30., ziel)];
    for maus in [Vector2::new(100., 60.), Vector2::new(138., 75.)] {
        assert_eq!(zeichen_unter_maus(&z, maus, Modus::Schau), Some(ziel));
        assert_eq!(zeichen_unter_maus(&z, maus, Modus::Bau(Art::Wohnhaus)), None);
    }
    assert_eq!(zeichen_unter_maus(&z, Vector2::new(138., 55.), Modus::Schau), None);
}
