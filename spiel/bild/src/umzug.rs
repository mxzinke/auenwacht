//! From one village to the next. Everything that stands in it is built in short breaths, see landschaft::atem:
//! the picture goes on meanwhile, a curtain moves before it, and the menu answers.
//! Traces and pictures from the command line get it all at once, so that they count the same pictures as ever.
use super::*;
use ablage::{LAUFENDES, Partie, VORIGES};
use landschaft::atem::{Arbeit, atme, bild_malen, warte, weit};
use std::cell::RefCell;
use std::rc::Rc;
use vorhang::Vorhang;

/// What a picture may spend on the village behind the curtain, in milliseconds. While the opening runs it stays below a sixtieth.
const HAPPEN: f64 = 26.;
const HAPPEN_AUFTRITT: f64 = 11.;
/// In the dark nothing moves that could stutter.
const HAPPEN_DUNKEL: f64 = 200.;
/// So many pictures of the finished town are drawn in the dark, and so many seconds it waits for stragglers.
const WARM: u32 = 5;
/// Nothing of the opening is seen before all of it is there. Only if something never comes to rest it begins all the same.
const NACHZUEGLER: f32 = 40.;
/// Where a picture takes long anyway, because chip or cores are busy, the village gets as much of the time again, up to here. Otherwise it would be all pictures and no village.
const GROSSER_HAPPEN: f64 = 60.;
/// Two pictures in a row slower than this: nothing moves smoothly here any more, and with small bites the village would take minutes. Then it gets half as much as a picture takes, up to that.
const ZAEH: (f64, f64) = (200., 250.);
fn happen(bild: f64, davor: f64, mindestens: f64) -> f64 {
    (bild * 0.5).clamp(mindestens, if bild.min(davor) > ZAEH.0 { ZAEH.1 } else { GROSSER_HAPPEN.min(mindestens * 2.4).max(mindestens) })
}
/// How much of the way the cart has gone when everything stands, but this machine has yet to learn how to draw it.
const BAUEN: f32 = 0.55;
type Fertig = (Welt, Teile, Option<Beiwagen>);
type Danach = Box<dyn FnOnce(&mut Spiel)>;

pub struct Umzug {
    arbeit: Arbeit<Fertig>,
    /// The sheets come first: over the picture of the town the menu is already there.
    tafel: Rc<RefCell<Option<Tafel>>>,
    /// When the last share of work ended.
    zuletzt: std::time::Instant,
    /// How long the picture before the last one took, in milliseconds.
    davor: f64,
    danach: Option<Danach>,
    /// What somebody has to be told as soon as there is a sheet to write it on.
    ruft: Option<String>,
}
/// Read or thrown beside the game, before anything of the old village is touched.
#[derive(Default)]
pub struct Vorgelesen {
    /// Which place on the shelf, and what lay there.
    pub stand: Option<(u32, Result<Welt, String>)>,
    pub neu: Option<(u64, Welt)>,
    karte: Vec<u8>,
}
fn lade<T>(name: &'static str, tu: impl FnOnce() -> T) -> T {
    let _p = profil::lade(name);
    tu()
}
/// Takes down leaf after leaf. The whole at once would stand still for a while.
fn raeume(mut k: Weg, tief: usize) {
    if tief > 0 {
        for x in k.0.get_children().iter_shared() {
            k.0.remove_child(&x);
            raeume(Weg(x), tief - 1);
            atme();
        }
    }
}
/// Has been taken out of the picture and belongs to nobody any more: it goes, also if the work breaks off before its turn.
struct Weg(Gd<Node>);
impl Drop for Weg {
    fn drop(&mut self) {
        if self.0.is_instance_valid() {
            self.0.clone().free();
        }
    }
}

/// Godot works out ahead of time how to draw something new, but only once a picture of its world has been asked for, and only for what a picture has needed before:
/// contact shade, shadows, smoothed edges. All that would come at once in the first picture of the village, for many seconds on a new machine.
/// So a tiny picture runs along while it is being built. Its eye sees none of the things, and each of them is worked out beside the game as soon as it stands.
/// It draws only when Godot has nothing left to do from before: its own work for a picture stands in the same queue, and the picture would wait behind all of it.
pub struct Beiwagen {
    fenster: Gd<SubViewport>,
    auge: Gd<Camera3D>,
    mischer: formen::Mischer,
    bilder: u32,
    fahrten: u8,
}
impl Beiwagen {
    fn neu(b: &mut Gd<Node3D>) -> Self {
        let wie = b.get_viewport().map_or(Msaa::DISABLED, |v| v.get_msaa_3d());
        let mut klein = SubViewport::new_alloc();
        klein.set_size(Vector2i::new(32, 32));
        klein.set_msaa_3d(wie);
        klein.set_update_mode(sub_viewport::UpdateMode::ALWAYS);
        let mut auge = Camera3D::new_alloc();
        auge.set_cull_mask(0);
        let mut luft = Environment::new_gd();
        luft.set_glow_enabled(true);
        auge.set_environment(&luft);
        auge.set_compositor(&Compositor::new_gd());
        klein.add_child(&auge);
        b.add_child(&klein);
        Self { fenster: klein, auge, mischer: Default::default(), bilder: 0, fahrten: 0 }
    }
    /// From now on under the sky of the village.
    fn himmel(&mut self) {
        self.auge.set_environment(Gd::null_arg());
    }
    fn einmal(&mut self) {
        self.fenster.set_update_mode(sub_viewport::UpdateMode::ONCE);
        self.mischer = Default::default();
        self.fahrten += 1;
    }
    /// Until Godot has translated everything it knows.
    fn ruhe(&mut self) {
        let _p = profil::lade("Farben abwarten");
        self.mischer = Default::default();
        warte(|| self.mischer.fertig());
    }
    /// Shows it all that has been built so far.
    fn fahre(&mut self) {
        self.ruhe();
        self.einmal();
        bild_malen();
    }
    /// The same when the village lives already, but behind the curtain: a picture or two for everybody to come out, then one more trip. True once all of it can be drawn.
    fn nachzug(&mut self) -> bool {
        self.bilder += 1;
        if self.bilder < 3 || !self.mischer.fertig() {
            return false;
        }
        if self.fahrten == 0 {
            self.einmal();
            return false;
        }
        true
    }
}
impl Drop for Beiwagen {
    fn drop(&mut self) {
        if self.fenster.is_instance_valid() {
            self.fenster.queue_free();
        }
    }
}

impl Spiel {
    /// Builds the whole picture anew, for a new or loaded village, at once.
    pub(crate) fn buehne(&mut self) {
        let mut u = self.baustelle(self.welt.clone(), None, false);
        let fertig = loop {
            if let Some(f) = u.arbeit.weiter(1e9) {
                break f;
            }
        };
        self.zieh_ein(fertig.1);
    }
    /// The same behind the curtain if somebody is watching. `danach` comes when the village stands.
    pub(crate) fn ziehe_um(&mut self, danach: impl FnOnce(&mut Self) + 'static) {
        if !self.sanft {
            self.buehne();
            return danach(self);
        }
        self.vorhang_zu(false);
        let u = self.baustelle(self.welt.clone(), None, true);
        self.umzug = Some(Umzug { danach: Some(Box::new(danach)), ..u });
    }
    /// The town behind the title, right after the start: its picture first.
    pub(crate) fn titelstadt(&mut self) {
        let verdeckt = self.auftritt.is_none() && !Os::singleton().has_feature("movie");
        let bild = lade("Titelbild", || Vorhang::titel(verdeckt));
        self.haenge(bild);
        lade("Auftritt aufhängen", || self.oeffne());
        let text = FileAccess::get_file_as_bytes("res://titel.json").to_vec();
        let kommt = std::thread::spawn(move || std::str::from_utf8(&text).map_err(|e| e.to_string()).and_then(|t| Welt::laden(t)));
        self.partie = Partie::Schaustadt;
        self.umzug = Some(self.baustelle(self.welt.clone(), Some(kommt), true));
    }
    /// The opening, once after the start. Later only the board comes down again.
    fn oeffne(&mut self) {
        if self.auftritt.is_none() {
            let war_da = einstellung("spiel", "starts").unwrap_or(0.);
            merke("spiel", "starts", war_da + 1.);
            // The night and the morning belong to every start. Whoever is in a hurry clicks.
            let kurz = std::env::args().any(|a| a == "--auftritt-kurz");
            let mut a = auftritt::Auftritt::neu(kurz, war_da as usize);
            self.base_mut().add_child(&a.schicht());
            if Os::singleton().has_feature("movie") {
                a.los();
            } else {
                let d = dunkel::Dunkel::neu(self.kalt);
                self.base_mut().add_child(&d.schicht());
                self.dunkel = Some(d);
                self.vorhang.iter_mut().for_each(|v| v.schau(false));
            }
            self.auftritt = Some(a);
        }
    }
    /// Everything is read, built and drawn once before the opening begins, and that then has the machine to itself.
    pub(crate) fn im_dunkeln(&mut self, g: Vector2, dt: f32) {
        let Some(mut d) = self.dunkel.take() else { return };
        if d.hebt() {
            self.dunkel = d.vergeht(dt).then_some(d);
            return;
        }
        let farben = if self.kalt { 1. - (1. - BAUEN) * (-self.farbzeit / 25.).exp() } else { 0.95 };
        let anteil = match &self.umzug {
            Some(u) => u.arbeit.anteil() * if self.kalt { BAUEN } else { 0.9 },
            None if self.beiwagen.is_some() => farben,
            None => 1.,
        };
        d.weiter(g, anteil, dt);
        if self.umzug.is_none() && self.beiwagen.is_none() {
            d.gewartet += dt;
            if let Some(v) = &mut self.vorhang {
                lade("Titelbild", || v.male());
            }
            // What only a village needs later is fetched here as well, not while somebody watches the morning.
            let offen = formen::farbe_nachholen();
            if d.ruhig(formen::ausgerechnet()) && !offen && self.laderuhe() || d.gewartet > NACHZUEGLER {
                d.bilder += 1;
            }
            if d.bilder == WARM {
                self.vorhang.iter_mut().for_each(|v| v.schau(true));
                // The rehearsal needs no town: until the morning has come the painting covers it anyway.
                if let Some(mut v) = self.base().get_viewport() {
                    v.set_disable_3d(true);
                }
            }
            if d.bilder > WARM
                && let Some(a) = &mut self.auftritt
                && a.probe(g, (d.bilder - WARM - 1) as usize)
            {
                profil::lademarke("AUFTRITT");
                a.los();
                if d.eilig {
                    a.ueberspringe();
                }
                d.hebe();
            }
        }
        self.dunkel = Some(d);
    }
    /// Whether the opening hides the finished town completely. Then the town rests.
    pub(crate) fn verdeckt(&self) -> bool {
        self.dunkel.as_ref().is_none_or(|d| d.hebt()) && self.vorhang.as_ref().is_some_and(|v| v.titel && v.zu()) && self.auftritt.as_ref().is_some_and(|a| !a.hell())
    }
    /// Nothing came of the wish: back to what was there before.
    pub(crate) fn doch_nicht(&mut self) {
        self.verzichtet = false;
        if let Some(t) = &mut self.teile {
            t.tafel.sofort();
            if let Some(v) = &mut self.vorhang {
                v.auf();
            }
            return;
        }
        self.blatt = Some(Blatt::Titel);
        self.titelstadt();
    }
    fn haenge(&mut self, mut v: Vorhang) {
        self.base_mut().add_child(&v.schicht());
        // Only in the window does it know how big it is. Without this its first picture is black.
        v.stelle();
        self.vorhang = Some(v);
    }
    pub(crate) fn vorhang_zu(&mut self, buch: bool) {
        if self.vorhang.as_ref().is_none_or(|v| v.titel || !v.zu()) {
            let mut v = Vorhang::karte(buch);
            if self.kalt {
                v.erstes_mal();
            }
            self.haenge(v);
        }
    }
    /// Whether the player sees nothing of the village yet, and it nothing of him.
    pub(crate) fn hinter_vorhang(&self) -> bool {
        self.vorhang.as_ref().is_some_and(|v| v.zu())
    }
    fn baustelle(&mut self, welt: Welt, kommt: Option<std::thread::JoinHandle<Result<Welt, String>>>, sanft: bool) -> Umzug {
        // Half a village goes the same way as a whole one.
        (self.umzug, self.beiwagen) = (None, None);
        let alt = self.fundbuero.abschied(&mut self.teile);
        self.bildzahl = 0;
        #[cfg(werkzeug)]
        haeuser::vergiss();
        let bleibt = [self.vorhang.as_ref().map(|v| v.schicht()), self.auftritt.as_ref().map(|a| a.schicht()), self.dunkel.as_ref().map(|d| d.schicht())];
        let kinder: Vec<_> = self.base().get_children().iter_shared().filter(|k| !bleibt.iter().flatten().any(|b| b == k) && !k.is_queued_for_deletion()).map(Weg).collect();
        for k in &kinder {
            self.base_mut().remove_child(&k.0);
        }
        let mut b: Gd<Node3D> = Node3D::new_alloc();
        self.base_mut().add_child(&b);
        self.malweise();
        if sanft && let Some(mut v) = self.base().get_viewport() {
            v.set_disable_3d(true);
        }
        let tafeln = Rc::new(RefCell::new(None));
        let (post, schrift, titel, tisch, kalt) = (self.post.clone(), self.schrift, self.blatt == Some(Blatt::Titel), tafeln.clone(), self.kalt);
        let arbeit = Arbeit::neu(move || {
            let ganz = profil::lade("Bühne");
            let schaustadt = kommt.is_some();
            // At once, not at the end of the frame: two villages at a time are more than the card has room for, and the second one lost its well.
            lade("Altes abbauen", || {
                drop(alt);
                // A curtain that was let go in the same picture is gone by now.
                kinder.into_iter().filter(|k| k.0.is_instance_valid()).for_each(|k| raeume(k, 3));
            });
            let mut beiwagen = sanft.then(|| Beiwagen::neu(&mut b));
            if schaustadt {
                lade("Erstes Bild", || (0..2).for_each(|_| bild_malen()));
            }
            beiwagen.iter_mut().for_each(|w| w.fenster.set_update_mode(sub_viewport::UpdateMode::DISABLED));
            tafel::schriftgroesse(schrift);
            let mut tafel = lade("Tafel", || Tafel::neu(&mut b, post));
            let welt = match kommt {
                Some(k) => {
                    // The menu does not need the town.
                    tisch.replace(Some(tafel));
                    profil::lademarke("MENÜ");
                    warte(|| k.is_finished());
                    let w = k.join().unwrap_or_else(|_| Err("abgebrochen".into())).unwrap_or_else(|e| {
                        godot_warn!("{e}");
                        welt
                    });
                    tafel = tisch.take().expect("the sheets lie on the table");
                    w
                }
                None => welt,
            };
            tafel.vergiss(&welt);
            tisch.replace(Some(tafel));
            // Beside the ground the other cores already work on the houses.
            let zimmerleute = sanft.then(|| haeuser::vorarbeit(&welt));
            weit(0.04);
            let mut natur = lade("Landschaft", || {
                Landschaft::neu(&mut b, &welt, || {
                    let Some(w) = &mut beiwagen else { return };
                    w.himmel();
                    if !kalt {
                        // Everything has been translated on an earlier day and is only read again: nobody has to stand back.
                        w.einmal();
                        bild_malen();
                        return lade("Farben bestellen", || formen::farben_bestellen(schaustadt));
                    }
                    // Every new thing waits for its own shader, and that one for all that stand before it: so first the sky, then all shaders, and only then the village.
                    w.fahre();
                    lade("Farben bestellen", || formen::farben_bestellen(schaustadt));
                    warte(formen::figuren_gelesen);
                    w.ruhe();
                })
            });
            weit(0.34);
            lade("Bilder", tafel::vorrat_an_bildern);
            let mut kamera = kamera::Kamera::neu(&mut b);
            if titel {
                (kamera.soll, kamera.ist) = (TITELBLICK, TITELBLICK);
            }
            kamera.stelle(&welt);
            atme();
            let ton = lade("Ton", || ton::Ton::neu(&mut b));
            atme();
            let wirkung = lade("Wirkung", || wirkung::Wirkung::neu(&mut b));
            let gewitter = lade("Gewitter", || gewitter::Gewitter::neu(&mut b));
            let lampen = lampen::Lampen::neu(&welt.land);
            atme();
            let mut haeuser = lade("Häuser", || haeuser::Haeuser::neu(&mut b));
            weit(0.42);
            let mut leute = lade("Leute", || leute::Leute::neu(&mut b));
            weit(0.52);
            let mut tiere = lade("Tiere", || tiere::Tiere::neu(&mut b));
            weit(0.56);
            let requisiten = lade("Requisiten", || requisiten::Requisiten::neu(&mut b));
            let mut hoefe = lade("Höfe", || hof::Hoefe::neu(&mut b));
            atme();
            let brunnen = lade("Brunnen", || brunnen::Brunnenwerk::neu(&mut b));
            let eisloecher = lade("Eislöcher", || eisloch::Eisloecher::neu(&mut b));
            let boote = lade("Boote", || boote::Boote::neu(&mut b, &haeuser.stoffe));
            let gruben = lade("Gruben", || grube::Gruben::neu(&mut b));
            let geraetschaft = lade("Gerätschaft", || geraetschaft::Geraetschaft::neu(&mut b));
            let gewerke = lade("Gewerke", || gewerk::Gewerke::neu(&mut b));
            atme();
            let mut aufbau = lade("Aufbauten", || aufbau::Aufbauten::neu(&mut b));
            let lager = lade("Lagerplatz", || lagerplatz::Lagerplatz::neu(&mut b));
            let fest = lade("Festplatz", || festplatz::Festplatz::neu(&mut b));
            let winter = lade("Winterzeichen", || winterzeichen::Winterzeichen::neu(&mut b));
            atme();
            let belagerung = lade("Belagerung", || wehr::Belagerung::neu(&mut b));
            let truppe = lade("Truppe", || truppe::Truppe::neu(&mut b));
            let zeichen = lade("Zeichen", || zeichen::Zeichen::neu(&mut b));
            // Everybody takes their places. In the first picture all of it would come at once.
            if let Some(z) = zimmerleute {
                atme();
                natur.flaechen(&flaechen(&welt));
                lade("Erster Boden", || natur.zeige(&welt, welt.uhr(), &kamera.knoten, 0.001));
                weit(0.60);
                atme();
                let abend = abend(&welt);
                haeuser.bringe(z);
                lade("Erste Häuser", || haeuser.zeige(&welt, abend, 0., 0.001));
                weit(0.80);
                let feld = blickfeld::Blickfeld::neu(&kamera.knoten, natur.sonne(), 0, 0.001);
                lade("Erste Leute", || leute.zeige(&welt, &haeuser, 0., abend, 0., 0.001, will("blut"), &feld));
                weit(0.88);
                atme();
                lade("Erste Tiere", || tiere.zeige(&welt, &haeuser, &feld, 0., 0.001, &mut leute.schlaege));
                weit(0.92);
                atme();
                lade("Erste Höfe", || hoefe.zeige(&welt, &mut haeuser, &tiere, &leute, natur.obst(), abend, 0., 0.001));
                weit(0.97);
                atme();
                lade("Erster Aufbau", || aufbau.zeige(&welt, &haeuser, truppe.feuer(&welt), abend, &Default::default(), 0., 0.001));
                atme();
                lade("Speicher holen", formen::speicher_holen);
                weit(1.);
                atme();
            }
            lade("Bestellungen", formen::bestellungen_abholen);
            let tafel = tisch.take().expect("the sheets lie on the table");
            let t = Teile {
                natur,
                haeuser,
                leute,
                tiere,
                requisiten,
                hoefe,
                brunnen,
                eisloecher,
                boote,
                gruben,
                geraetschaft,
                gewerke,
                aufbau,
                lager,
                braende: brand::Braende::neu(),
                fest,
                winter,
                wirkung,
                gewitter,
                lampen,
                belagerung,
                truppe,
                kamera,
                tafel,
                ton,
                zeichen,
                schau: schau::Schau::neu(),
                hinweise: Default::default(),
            };
            drop(ganz);
            (welt, t, beiwagen)
        });
        Umzug { arbeit, tafel: tafeln, zuletzt: std::time::Instant::now(), davor: 0., danach: None, ruft: None }
    }
    fn zieh_ein(&mut self, teile: Teile) {
        self.teile = Some(teile);
        self.einrichten();
        self.gemeldet = self.welt.gemeldet;
        self.sicherung = self.welt.tag();
        self.vorbei = false;
        (self.wahl, self.modus, self.rest) = (Wahl::Nichts, Modus::Schau, 0.);
        self.malweise();
    }

    /// Once a picture. True: this one belongs to the move, the village has no part in it.
    pub(crate) fn unterwegs(&mut self, dt: f32) -> bool {
        if self.umzug.is_none() {
            // Whoever waits for a village on its way out of a file sees the curtain already.
            if self.vorgelesen.is_none() && self.gleich.is_none() {
                self.vorhang_auf(dt);
            } else if let Some(v) = &mut self.vorhang {
                v.weiter(0., dt);
            }
            return false;
        }
        self.uhr += dt;
        let mindestens = if self.dunkel.is_some() {
            HAPPEN_DUNKEL
        } else if self.auftritt.as_ref().is_some_and(|a| a.laeuft()) {
            HAPPEN_AUFTRITT
        } else {
            HAPPEN
        };
        let fertig = heil::teil("Umzug", || {
            self.umzug.as_mut().and_then(|u| {
                let bild = u.zuletzt.elapsed().as_secs_f64() * 1e3;
                let fertig = u.arbeit.weiter(happen(bild, std::mem::replace(&mut u.davor, bild), mindestens));
                u.zuletzt = std::time::Instant::now();
                fertig
            })
        });
        let Some(fertig) = fertig else {
            // Nothing but this village is lost. Another one can still be asked for.
            self.umzug = None;
            self.dreidimensional();
            self.vorhang = None;
            self.blatt = Some(Blatt::Titel);
            self.titelstadt();
            return true;
        };
        if let (Some(v), Some(u)) = (&mut self.vorhang, &self.umzug) {
            v.weiter(u.arbeit.anteil() * if self.kalt { BAUEN } else { 1. }, dt);
        }
        if let Some((welt, teile, mut beiwagen)) = fertig {
            let danach = self.umzug.take().and_then(|u| u.danach);
            *self.welt = welt;
            if danach.is_none() {
                // The town behind the title has only been read by now.
                self.neues_dorf(self.partie);
            }
            self.zieh_ein(teile);
            if let Some(w) = &mut beiwagen {
                w.fahrten = 0;
            }
            self.beiwagen = beiwagen;
            self.titel_seit = self.uhr;
            profil::lademarke("STEHT");
            if let Some(d) = danach {
                d(self);
            }
            return true;
        }
        // Over the picture of the town the menu works like any other time.
        if self.vorhang.as_ref().is_some_and(|v| v.titel) {
            heil::teil("Wünsche", || self.wuensche());
            let stand = self.stand2(None);
            let (maus, tafel) = (self.maus, self.umzug.as_ref().map(|u| u.tafel.clone()));
            if let Some(tafel) = tafel
                && let Some(t) = tafel.borrow_mut().as_mut()
            {
                t.maus = maus;
                t.zeige(&self.welt, stand, "", dt);
                if let Some(was) = self.umzug.as_mut().and_then(|u| u.ruft.take()) {
                    t.rufe(&was, maus);
                }
            }
            self.spiele_vor();
        }
        true
    }
    /// One picture of the opening: only the sheets are alive.
    pub(crate) fn nur_menue(&mut self, dt: f32) {
        self.uhr += dt;
        heil::teil("Wünsche", || self.wuensche());
        let stand = self.stand2(self.teile.as_ref());
        if let Some(t) = &mut self.teile {
            t.tafel.maus = self.maus;
            t.tafel.zeige(&self.welt, stand, "", dt);
        }
        if let Some(v) = &mut self.vorhang {
            v.weiter(1., dt);
        }
        self.spiele_vor();
    }
    /// A trace in a hurry: of all its orders only buttons and `stand laden` mean anything before the town stands.
    fn spiele_vor(&mut self) {
        if self.dunkel.as_ref().is_some_and(|d| !d.hebt()) {
            return;
        }
        let mass = self.base().get_window().map_or(1., |f| f.get_content_scale_factor());
        let Some(s) = self.spur.as_mut().filter(|s| s.eilig) else { return };
        s.mass = mass;
        let Some(z) = s.naechste() else { return };
        if z[0] == "stand"
            && let Some(i) = z.get(2).and_then(|i| i.parse().ok())
        {
            self.post.borrow_mut().push(Wunsch::Laden(i));
        }
        if z[0] != "knopf" {
            return;
        }
        let wort = z[1..].join(" ");
        let mut wo = None;
        self.auf_dem_tisch(|t| wo = spur::finde(&t.wurzel, &wort));
        match (wo, &mut self.spur) {
            (Some(p), Some(s)) => s.klick(p, MouseButton::LEFT),
            _ => godot_print!("SPUR findet nicht: {wort}"),
        }
    }
    fn dreidimensional(&mut self) {
        if let Some(mut v) = self.base().get_viewport() {
            v.set_disable_3d(false);
        }
    }
    fn vorhang_auf(&mut self, dt: f32) {
        if let Some(w) = &mut self.beiwagen {
            if w.nachzug() {
                self.beiwagen = None;
                self.dreidimensional();
                profil::lademarke("FARBEN DA");
                formen::farben_uebrig(&self.base().clone().upcast());
                if std::mem::take(&mut self.kalt) {
                    formen::farben_gemischt();
                }
                self.farbzeit = 0.;
            } else {
                self.farbzeit += dt;
            }
            if let Some(v) = &mut self.vorhang {
                // Nobody knows how much there is still to do. The cart goes on, ever more slowly, but it does not arrive too early.
                v.weiter(if self.kalt { 1. - (1. - BAUEN) * (-self.farbzeit / 25.).exp() } else { 1. }, dt);
            }
            return;
        }
        let Some(mut v) = self.vorhang.take() else {
            formen::farbe_nachholen();
            return;
        };
        let h = self.welt.stunde();
        // Rain clouds are grey also by day.
        let trueb = self.teile.as_ref().map_or(0., |t| t.natur.wetter().regen.min(1.));
        v.tag = ((h - 5.) / 2.).min((21. - h) / 2.).clamp(0., 1.) * (1. - 0.45 * trueb);
        let (zu, ruht) = (v.zu(), self.laderuhe());
        if v.titel && zu && self.auftritt.as_ref().is_some_and(|a| !a.hell()) {
            v.weiter(1., dt);
            self.vorhang = Some(v);
            return;
        }
        // The opening had the machine to itself, now the town moves on.
        if zu {
            self.dreidimensional();
        }
        if v.hebe(ruht, dt) {
            if zu && !v.zu() {
                profil::lademarke("VORHANG AUF");
                // The flight over the valley begins when somebody sees it.
                if let Some(t) = self.teile.as_mut().filter(|t| !v.titel && t.kamera.flug > 0.) {
                    t.kamera.fliege_ein();
                }
            }
            if v.titel {
                // The eye rests as long as painting and town lie over each other, or everything would be seen twice.
                self.titel_seit = self.uhr;
            }
            self.vorhang = Some(v);
        }
    }
    /// The sheets, also while there is no village yet.
    pub(crate) fn auf_dem_tisch(&mut self, tu: impl FnOnce(&mut Tafel)) {
        if let Some(t) = &mut self.teile {
            tu(&mut t.tafel);
        } else if let Some(t) = self.umzug.as_ref().map(|u| u.tafel.clone())
            && let Some(t) = t.borrow_mut().as_mut()
        {
            tu(t);
        }
    }
    /// A word to the player, also if the sheet for it has yet to be made.
    pub(crate) fn rufe(&mut self, was: &str) {
        texte::vergeblich();
        let (maus, mut gesagt) = (self.maus, false);
        self.auf_dem_tisch(|t| {
            t.rufe(was, maus);
            gesagt = true;
        });
        if let Some(u) = self.umzug.as_mut().filter(|_| !gesagt) {
            u.ruft = Some(was.into());
        }
    }
    /// Has everything that takes long read beside the game. Then the wish comes back, see `wuensche`.
    pub(crate) fn lies_vor(&mut self, w: &Wunsch) {
        if !self.sanft {
            return;
        }
        self.warte_auf_sicherung();
        self.vorgelesen = match *w {
            Wunsch::Laden(_) | Wunsch::Weiter => {
                let da = if let Wunsch::Laden(i) = *w { vec![i] } else { ablage().zuletzt_gespielt() };
                Some(std::thread::spawn(move || {
                    let lies = |i| profil::nebenher("Stand lesen", || ablage().lies(i));
                    // The latest that can be read, else what is wrong with the latest.
                    let mut stand = None;
                    for i in da {
                        let w = lies(i);
                        let gut = w.is_ok();
                        if gut || stand.is_none() {
                            stand = Some((i, w));
                        }
                        if gut {
                            break;
                        }
                    }
                    let karte = stand.as_ref().and_then(|s| s.1.as_ref().ok()).map_or(vec![], |w| profil::nebenher("Karte malen", || tafel::karte_von(w)));
                    // Who lies there now: asked here, so that nobody has to wait for it later.
                    let _ = [LAUFENDES, VORIGES].map(|i| ablage().kopf(i));
                    Vorgelesen { stand, neu: None, karte }
                }))
            }
            Wunsch::Neu(saat) => {
                let wie = tafel::aufbruch(saat);
                Some(std::thread::spawn(move || {
                    let welt = profil::nebenher("Tal würfeln", || crate::neues_land(saat, &wie));
                    let karte = profil::nebenher("Karte malen", || tafel::karte_von(&welt));
                    ablage().kopf(LAUFENDES);
                    Vorgelesen { stand: None, neu: Some((saat, welt)), karte }
                }))
            }
            // The big town to measure in lies in the parcel. Only Godot can open that, the rest goes beside the game.
            Wunsch::Messen(_) => {
                let text = FileAccess::get_file_as_string(messung::DORF).to_string();
                Some(std::thread::spawn(move || {
                    let neu = profil::nebenher("Stand lesen", || Welt::laden(&text).ok()).map(|w| (w.saat, w));
                    let karte = neu.as_ref().map_or(vec![], |n| profil::nebenher("Karte malen", || tafel::karte_von(&n.1)));
                    Vorgelesen { stand: None, neu, karte }
                }))
            }
            _ => None,
        };
    }
    /// The village in this place, read already or read now.
    pub(crate) fn hole_stand(&mut self, i: u32) -> Result<Welt, String> {
        match self.gelesen.stand.take() {
            Some((k, w)) if k == i => w,
            _ => ablage().lies(i),
        }
    }
    pub(crate) fn hole_neues(&mut self, saat: u64) -> Welt {
        match self.gelesen.neu.take() {
            Some((s, w)) if s == saat => w,
            _ => crate::neues_land(saat, &tafel::aufbruch(saat)),
        }
    }
    /// Whether the thread that reads is through; then what it found is at hand, and the map on the table.
    pub(crate) fn ist_vorgelesen(&mut self) -> bool {
        if self.vorgelesen.as_ref().is_some_and(|v| !v.is_finished()) {
            return false;
        }
        if let Some(v) = self.vorgelesen.take() {
            self.gelesen = v.join().unwrap_or_default();
            let karte = std::mem::take(&mut self.gelesen.karte);
            if let Some(w) = self.gelesen.stand.as_ref().and_then(|s| s.1.as_ref().ok()).or(self.gelesen.neu.as_ref().map(|n| &n.1)).filter(|_| !karte.is_empty()) {
                tafel::halte_bereit(w, &karte);
            }
            if let Some(v) = self.vorhang.as_mut().filter(|_| !karte.is_empty()) {
                v.zeichne(&tafel::als_bild(&karte));
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grosse_happen_nur_wenn_es_ohnehin_stockt() {
        assert_eq!(happen(16., 16., HAPPEN), HAPPEN);
        assert_eq!(happen(100., 100., HAPPEN), 50.);
        // One slow picture alone is no reason.
        assert_eq!(happen(600., 16., HAPPEN), GROSSER_HAPPEN);
        assert_eq!(happen(400., 600., HAPPEN), 200.);
        assert_eq!(happen(3000., 3000., HAPPEN), ZAEH.1);
        // In the dark a bite is larger than any other, only a crawling machine gets more.
        assert_eq!(happen(16., 16., HAPPEN_DUNKEL), HAPPEN_DUNKEL);
        assert_eq!(happen(900., 900., HAPPEN_DUNKEL), ZAEH.1);
    }
}
