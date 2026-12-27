//! Wendelin's window: it comes down beside the menu in three heaves, he throws the shutters open, says his piece and pulls them shut again.
//! He is a painting and stays one: he breathes, sways and blinks, and only behind closed lids his face changes. That he talks the slip below him tells.
//! What he says, when, and with which face stands in klang/vogt.json, see klangwerk/vogt.py.
use crate::auftritt::{kette, malerei, stoff};
use crate::formen::lade;
use crate::wendelin;
use godot::classes::control::{FocusMode, MouseFilter};
use godot::classes::*;
use godot::prelude::*;
use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

/// When he is down, when the shutters are open and he begins, how long he stays afterwards and how long he needs to go.
const UNTEN: f32 = 1.05;
const REDET: f32 = 1.5;
const BLEIBT: f32 = 2.4;
/// Good night: from when to when the picture goes dark after the shutters were pulled.
const LISCHT: [f32; 2] = [0.46, 0.86];
const GEHT: f32 = 1.5;
/// The frame in its own measure, and the hole in it.
const RAHMEN: Vector2 = Vector2::new(600., 720.);
/// Shutters open, as wide as everything is.
const BREIT: f32 = 1060.;
/// How far the goose reaches up.
const GANS: f32 = 460.;

#[derive(serde::Deserialize)]
struct Zeile {
    dauer: f32,
    teile: Vec<(f32, String, String)>,
}
/// What he says at the first start, and at the ones after it. Up to where, and when the goose looks in with what.
#[derive(Clone, Copy)]
pub struct Rede {
    nr: &'static str,
    bis: f32,
    gans: Option<(f32, &'static str)>,
}
const fn rede(nr: &'static str) -> Rede {
    Rede { nr, bis: 99., gans: None }
}
const GRUESSE: [Rede; 8] = [
    Rede { gans: Some((3.75, "rede")), ..rede("01") },
    Rede { gans: Some((2.7, "rede")), ..rede("80") },
    Rede { gans: Some((3.6, "liste")), ..rede("88") },
    rede("27"),
    Rede { bis: 1.45, ..rede("32") },
    rede("87"),
    Rede { bis: 1.7, ..rede("33") },
    rede("79"),
];
/// The last word when somebody goes.
const GUTE_NACHT: Rede = Rede { bis: 2.36, ..rede("26") };
/// Whoever pokes him.
const GESTUPST: [Rede; 3] = [rede("75"), rede("89"), rede("33")];

pub struct Fenster {
    wurzel: Gd<Node2D>,
    haus: Gd<Node2D>,
    bild: Gd<ShaderMaterial>,
    laeden: [Gd<Node2D>; 2],
    ketten: [Gd<Line2D>; 2],
    gans: Gd<Node2D>,
    schnabel: Gd<Node2D>,
    papier: Gd<Node2D>,
    zettel: Gd<Sprite2D>,
    schrift: Gd<Label>,
    tafel: Gd<PanelContainer>,
    stimme: Gd<AudioStreamPlayer>,
    griff: Gd<Button>,
    gestupst: Rc<Cell<bool>>,
    zeilen: HashMap<String, Zeile>,
    miene: String,
    /// Since when the lids are on their way, and when they are the next time.
    blinzelt: f32,
    naechstes: f32,
    /// Since when he is here. And since when he speaks, that counts from the last line.
    seit: Option<f32>,
    wort: f32,
    rede: Rede,
    geht: Option<f32>,
    stupser: usize,
    /// He says good night: the window stands in the dark, and with the shutters it is over.
    nacht: bool,
    /// Which sounds have been made already.
    gemacht: usize,
    film: bool,
    /// The faces of the greeting: nobody blinks for as long as the disk takes.
    gesichter: Vec<Gd<Texture2D>>,
}
/// How long the lids take, and when they are closed.
const LIDSCHLAG: f32 = 0.19;
const GESCHLOSSEN: f32 = 0.08;
/// Where his eyes are in each of the pictures. When he is sad he looks down, there is nothing left to close.
fn augen(miene: &str) -> [[f32; 4]; 2] {
    match miene {
        "froh" => [[327., 180.5, 27.5, 8.5], [426., 196.5, 18.5, 8.5]],
        "beleidigt" => [[326., 180., 28., 11.], [424., 198., 20., 10.]],
        "besorgt" => [[323., 180., 27., 12.], [418., 193., 21., 12.]],
        "schelmisch" => [[328., 180., 26., 11.], [424., 200., 18., 7.]],
        "ernst" => [[325., 191., 24., 10.], [422., 199., 19., 9.5]],
        _ => [[329., 180.5, 28., 10.5], [426., 197.5, 17., 9.5]],
    }
}
fn weich(a: f32, e: f32, t: f32) -> f32 {
    let u = ((t - a) / (e - a)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}
fn tafelbild(name: &str, ort: Vector2) -> Gd<Sprite2D> {
    let mut s = Sprite2D::new_alloc();
    if let Some(t) = malerei(name) {
        s.set_texture(&t);
    }
    s.set_centered(false);
    s.set_position(ort);
    s
}
fn knoten(eltern: &mut Gd<Node2D>, ort: Vector2) -> Gd<Node2D> {
    let mut n = Node2D::new_alloc();
    n.set_position(ort);
    eltern.add_child(&n);
    n
}
impl Fenster {
    /// What it needs, so that another core can read it meanwhile.
    pub fn bestelle() {
        for name in wendelin::MIENEN {
            crate::formen::bestelle_eins(&format!("res://bilder/{}.webp", wendelin::bildname(name)));
        }
        for n in ["fenster", "laden", "gans", "gans_schnabel", "rede", "liste"] {
            crate::formen::bestelle_eins(&format!("res://bilder/{n}.webp"));
        }
    }
    pub fn neu(schicht: &mut Gd<CanvasLayer>) -> Self {
        let mut wurzel = Node2D::new_alloc();
        wurzel.set_visible(false);
        schicht.add_child(&wurzel);
        let ketten = [0, 1].map(|_| {
            let k = kette(Vector2::ZERO, Vector2::ONE, 13.);
            wurzel.add_child(&k);
            k
        });
        let mut haus = knoten(&mut wurzel, Vector2::ZERO);
        let bild = stoff("vogt");
        // Only what can be seen through the hole.
        let mut b = tafelbild("vogt_froh", Vector2::new(-240., 70.));
        b.set_region_enabled(true);
        b.set_region_rect(Rect2::new(Vector2::new(60., 40.), Vector2::new(530., 640.)));
        b.set_scale(Vector2::splat(0.905));
        b.set_material(&bild);
        haus.add_child(&b);
        haus.add_child(&tafelbild("fenster", Vector2::new(-300., 0.)));
        let laeden = [-1., 1.].map(|s: f32| {
            let mut l = knoten(&mut haus, Vector2::new(s * 231., 66.));
            l.add_child(&tafelbild("laden", Vector2::ZERO));
            l
        });
        // She stands on the floor and not in the window, it goes without her.
        let mut gans = Node2D::new_alloc();
        gans.set_visible(false);
        schicht.add_child(&gans);
        let mut schnabel = knoten(&mut gans, Vector2::new(124. - 222., 124. - 460.));
        schnabel.add_child(&tafelbild("gans_schnabel", -Vector2::new(124., 124.)));
        let mut papier = knoten(&mut gans, Vector2::new(92. - 222., 132. - 460.));
        let mut zettel = tafelbild("rede", Vector2::new(-262., -36.));
        zettel.set_scale(Vector2::splat(0.92));
        papier.add_child(&zettel);
        gans.add_child(&tafelbild("gans", Vector2::new(-222., -460.)));

        let mut tafel = PanelContainer::new_alloc();
        tafel.add_theme_stylebox_override("panel", &crate::tafel::kasten("sprechblase", 8.));
        tafel.set_mouse_filter(MouseFilter::IGNORE);
        let mut schrift = Label::new_alloc();
        schrift.add_theme_font_override("font", &crate::tafel::schrift("Alegreya", 560.));
        schrift.add_theme_font_size_override("font_size", 25);
        schrift.add_theme_color_override("font_color", Color::from_rgb(0.20, 0.10, 0.05));
        schrift.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
        tafel.add_child(&schrift);
        tafel.set_visible(false);
        schicht.add_child(&tafel);
        let mut stimme = AudioStreamPlayer::new_alloc();
        stimme.set_bus("Stimmen");
        schicht.add_child(&stimme);
        let mut griff = Button::new_alloc();
        griff.set_flat(true);
        griff.set_focus_mode(FocusMode::NONE);
        griff.set_modulate(Color::from_rgba(1., 1., 1., 0.));
        griff.set_visible(false);
        let gestupst = Rc::new(Cell::new(false));
        let g = gestupst.clone();
        griff.signals().pressed().connect(move || g.set(true));
        schicht.add_child(&griff);
        let zeilen = serde_json::from_str(&FileAccess::get_file_as_string("res://klang/vogt.json").to_string()).unwrap_or_default();
        Self {
            wurzel,
            haus,
            bild,
            laeden,
            ketten,
            gans,
            schnabel,
            papier,
            zettel,
            schrift,
            tafel,
            stimme,
            griff,
            gestupst,
            zeilen,
            miene: String::new(),
            blinzelt: 9.,
            naechstes: 2.6,
            seit: None,
            wort: 0.,
            rede: GRUESSE[0],
            geht: None,
            stupser: 0,
            nacht: false,
            gemacht: 0,
            film: Os::singleton().has_feature("movie"),
            gesichter: vec![],
        }
    }
    pub fn da(&self) -> bool {
        self.seit.is_some()
    }
    /// How much of the music has to make room for him.
    pub fn redet(&self) -> bool {
        self.seit.is_some_and(|t| t > UNTEN && self.geht.is_none() && t < self.wort + self.dauer())
    }
    fn dauer(&self) -> f32 {
        self.zeilen.get(self.rede.nr).map_or(0., |z| z.dauer.min(self.rede.bis))
    }
    /// Fetches whatever the greeting of this start needs.
    pub fn probe(&mut self, gruss: usize) {
        self.rede = GRUESSE[gruss % GRUESSE.len()];
        let mienen = self.zeilen.get(self.rede.nr).map_or(vec![], |z| z.teile.iter().map(|t| wendelin::bildname(&t.1)).collect());
        self.gesichter = mienen.iter().map(String::as_str).chain(self.rede.gans.map(|g| g.1)).filter_map(malerei).collect();
        self.lade_stimme();
    }
    /// Everything at once for picture `n` in the dark, or nothing of it.
    pub fn zeige_alles(&mut self, g: Vector2, n: Option<usize>) {
        if let Some(b) = n.and_then(|n| self.gesichter.get(n % self.gesichter.len().max(1))) {
            self.bild.set_shader_parameter("jetzt", &b.to_variant());
            self.wurzel.set_position(g * 0.5);
            self.gans.set_position(g * 0.5);
        }
        for mut k in [self.wurzel.clone().upcast::<CanvasItem>(), self.gans.clone().upcast(), self.tafel.clone().upcast()] {
            k.set_visible(n.is_some());
        }
    }
    /// The greeting of this start.
    pub fn komm(&mut self, gruss: usize) {
        if self.zeilen.is_empty() {
            return;
        }
        self.tritt_auf(GRUESSE[gruss % GRUESSE.len()], 0.);
    }
    /// 0 by day. At night a candle burns in his room, and the moon shines on frame and shutters.
    pub fn abend(&mut self, dunkel: f32) {
        if self.nacht || !self.da() {
            return;
        }
        self.bild.set_shader_parameter("kerze", &dunkel.to_variant());
        let mond = Color::from_rgb(1. - 0.52 * dunkel, 1. - 0.48 * dunkel, 1. - 0.32 * dunkel);
        self.haus.set_modulate(mond);
        self.gans.set_modulate(mond);
    }
    pub fn gute_nacht(&mut self) {
        self.nacht = true;
        self.stimme.set_bus("Master");
        self.bild.set_shader_parameter("kerze", &1f32.to_variant());
        self.haus.set_modulate(Color::from_rgb(0.95, 0.74, 0.52));
        for k in &mut self.ketten {
            k.set_visible(false);
        }
        // He is there already, only the shutters are still closed.
        self.tritt_auf(GUTE_NACHT, UNTEN - 0.12);
    }
    fn tritt_auf(&mut self, rede: Rede, seit: f32) {
        self.rede = rede;
        self.seit = Some(seit);
        self.wort = REDET;
        self.geht = None;
        self.gemacht = if self.nacht { 3 } else { 0 };
        self.miene = self.zeilen.get(self.rede.nr).map_or("vogt".into(), |z| z.teile[0].1.clone());
        (self.blinzelt, self.naechstes) = (9., 2.4);
        self.zeig_miene();
        if let Some(t) = self.rede.gans.and_then(|g| malerei(g.1)) {
            self.zettel.set_texture(&t);
        }
        self.lade_stimme();
    }
    fn lade_stimme(&mut self) {
        if let Some(s) = lade::<AudioStream>(&format!("res://klang/vogt_{}.mp3", self.rede.nr)) {
            self.stimme.set_stream(&s);
        }
    }
    fn zeig_miene(&mut self) {
        let name = wendelin::bildname(&self.miene);
        self.bild.set_shader_parameter("jetzt", &malerei(&name).to_variant());
        for (n, a) in ["links", "rechts"].iter().zip(augen(&self.miene)) {
            self.bild.set_shader_parameter(*n, &Vector4::new(a[0], a[1], a[2], a[3]).to_variant());
        }
    }
    /// Enough: he bites his tongue and pulls the shutters shut.
    pub fn still(&mut self) {
        if let (Some(t), None) = (self.seit, self.geht) {
            self.stimme.stop();
            self.geht = Some(t);
            self.gemacht = 9;
            if t < UNTEN + 0.3 {
                self.fort();
            }
        }
    }
    /// Away with him, the menu goes on to something else.
    pub fn fort(&mut self) {
        self.seit = None;
        self.stimme.stop();
        for mut n in [self.wurzel.clone().upcast::<CanvasItem>(), self.gans.clone().upcast(), self.tafel.clone().upcast(), self.griff.clone().upcast()] {
            n.set_visible(false);
        }
    }
    /// One picture further. Tells which sounds that makes and how loud.
    pub fn weiter(&mut self, g: Vector2, dt: f32) -> Vec<(&'static str, f32)> {
        let mut toene = Vec::new();
        let Some(t) = self.seit.map(|t| t + dt) else { return toene };
        self.seit = Some(t);
        let dauer = self.dauer();
        if self.gestupst.take() && !self.nacht && self.geht.is_none() && t > self.wort + dauer + 0.15 {
            self.rede = GESTUPST[self.stupser % GESTUPST.len()];
            self.stupser += 1;
            self.wort = t + 0.05;
            self.gemacht = 5;
            self.lade_stimme();
            toene.push(("knopf", 0.18));
        }
        let dauer = if self.gemacht == 5 { self.dauer() } else { dauer };
        if self.geht.is_none() && t > self.wort + dauer + if self.nacht { 0.12 } else { BLEIBT } {
            self.geht = Some(t);
        }
        let weg = self.geht.map_or(0., |a| t - a);
        if weg > if self.nacht { LISCHT[1] } else { GEHT } {
            self.fort();
            return toene;
        }
        // One after the other: three heaves, the shutters, the voice.
        let takt = [(0.02, Some(("clunk", 0.30))), (0.40, Some(("clunk", 0.24))), (0.78, Some(("knock", 0.34))), (1.22, Some(("knock", 0.42))), (self.wort, None)];
        while self.gemacht < takt.len() && t >= takt[self.gemacht].0 {
            toene.extend(takt[self.gemacht].1);
            self.gemacht += 1;
            if self.gemacht == takt.len() {
                self.stimme.play();
            }
        }
        if self.gemacht == 5 && self.stupser > 0 && t >= self.wort {
            self.gemacht = 6;
            self.stimme.play();
        }
        let s = t - self.wort;
        if s > self.rede.bis && self.stimme.is_playing() {
            self.stimme.stop();
        }
        if !self.film && self.stimme.is_playing() && s > 0.1 {
            let ab = self.stimme.get_playback_position() + AudioServer::singleton().get_time_since_last_mix() as f32 - s;
            self.wort -= ab * (dt * 4.).min(1.);
        }

        let k = (g.y * 0.60 / RAHMEN.y).min(g.x * 0.50 / BREIT);
        let ort = Vector2::new(g.x - BREIT * 0.5 * k - g.x * 0.012, g.y - RAHMEN.y * k - 92.);
        let ort = if self.nacht { Vector2::new(g.x * 0.5, (g.y - RAHMEN.y * k) * 0.5 - 24.) } else { ort };
        // Somebody lets the rope go by the arm's length.
        let ruck = |a: f32| weich(0., 0.26, t - a) + if t > a + 0.2 { 0.10 * (-9. * (t - a - 0.2)).exp() * ((t - a - 0.2) * 26.).sin() } else { 0. };
        let tief = 0.42 * ruck(0.02) + 0.33 * ruck(0.40) + 0.25 * ruck(0.78);
        let auf = weich(0.66, GEHT, weg);
        let hoch = (ort.y + RAHMEN.y * k + 30.) * (1. - tief + auf * auf) * if self.nacht { 0. } else { 1. };
        let pendel = if self.nacht { 0. } else { 1. } * (0.030 * (-0.9 * t).exp() * (t * 5.2).sin() + 0.003 * (t * 1.1).sin() + 0.02 * weich(0.6, 0.9, weg) * (weg * 6.).sin());
        self.wurzel.set_visible(true);
        self.wurzel.set_position(Vector2::new(ort.x, -200.));
        self.wurzel.set_rotation(pendel);
        let oben = ort.y + 200. - hoch;
        self.haus.set_position(Vector2::new(0., oben));
        self.haus.set_scale(Vector2::splat(k));
        for (l, x) in self.ketten.iter_mut().zip([-238., 238.]) {
            l.set_point_position(0, Vector2::new(x * k * 0.98, oben - g.y - 240.));
            l.set_point_position(1, Vector2::new(x * k, oben + 22. * k));
        }
        // Thrown open they bounce off the wall, pulled shut they clap.
        let offen = if self.geht.is_some() {
            1. - weich(0.05, 0.42, weg)
        } else {
            let u = ((t - 1.10) / 0.24).clamp(0., 1.);
            u * u - if u >= 1. { 0.13 * (-5. * (t - 1.34)).exp() * ((t - 1.34) * 13.).sin().abs() } else { 0. }
        };
        if self.geht.is_some() && weg - dt < 0.40 && weg >= 0.40 {
            toene.push(("knock", 0.40));
        }
        for (i, l) in self.laeden.iter_mut().enumerate() {
            let seite = if i == 0 { 1. } else { -1. };
            // The right one is a little late.
            let a = (offen - if self.geht.is_none() { i as f32 * 0.12 * (1. - offen) } else { 0. }).max(0.) * 2.92;
            let breit = a.cos();
            l.set_scale(Vector2::new(seite * breit * 0.965, 1. + 0.10 * a.sin()));
            l.set_position(Vector2::new(-seite * 231., 66. - 28. * a.sin()));
            let h = 0.62 + 0.38 * breit.abs() - if breit < 0. { 0. } else { 0.10 * a.sin() };
            l.set_modulate(Color::from_rgb(h, h, h));
        }

        if self.nacht {
            // Behind the closed shutters the candle goes out.
            self.wurzel.set_modulate(Color::from_rgba(1., 1., 1., 1. - weich(LISCHT[0], LISCHT[1] - 0.03, weg)));
        }

        // The face.
        let z = self.zeilen.get(self.rede.nr);
        let teil = z.and_then(|z| z.teile.iter().rev().find(|p| p.0 <= s.max(0.) + 0.12).cloned());
        if let Some((ab, miene, wort)) = teil {
            if miene != self.miene {
                if self.blinzelt > LIDSCHLAG {
                    self.blinzelt = 0.;
                } else if self.blinzelt >= GESCHLOSSEN {
                    // Even a long frame must show the new face with its eyes closed first.
                    self.blinzelt = GESCHLOSSEN - dt;
                    self.miene = miene;
                    self.zeig_miene();
                }
            }
            let zeigt = s > -0.05 && s < dauer + 0.9 && self.geht.is_none();
            self.tafel.set_visible(zeigt);
            if zeigt {
                if self.schrift.get_text() != GString::from(&wort) {
                    self.schrift.set_text(&wort);
                }
                let m = self.tafel.get_combined_minimum_size();
                let da = weich(0., 0.14, s - ab + 0.05);
                self.tafel.set_size(m);
                self.tafel.set_position(Vector2::new((ort.x - m.x * 0.5).min(g.x - m.x - 16.), ort.y + RAHMEN.y * k + 12. + 10. * (1. - da)).round());
            }
        }
        self.blinzelt += dt;
        self.naechstes -= dt;
        if self.naechstes < 0. && self.blinzelt > 0.5 {
            // Sometimes twice, and never by the clock.
            self.naechstes = if (t * 7.3).fract() > 0.7 { 0.55 } else { 2.1 + 2.6 * (t * 3.7).fract() };
            self.blinzelt = 0.;
        }
        let zu = if self.miene == "still" { 0. } else { weich(0., GESCHLOSSEN * 0.8, self.blinzelt) * (1. - weich(GESCHLOSSEN * 1.3, LIDSCHLAG, self.blinzelt)) };
        let neigung = 0.014 * (t * 0.9).sin() + 0.006 * (t * 2.3 + 1.).sin();
        let rueckt = Vector2::new(0.004 * (t * 0.7).cos(), 0.0035 * (t * 1.7).sin() + 0.5 * (1. - weich(1.08, 1.42, t)));
        for (n, w) in [("zu", zu), ("neigung", neigung), ("hell", offen.clamp(0., 1.))] {
            self.bild.set_shader_parameter(n, &w.to_variant());
        }
        self.bild.set_shader_parameter("rueckt", &rueckt.to_variant());

        // The goose. She has all the time in the world.
        let gans = self.rede.gans.map(|a| s - a.0).filter(|s| *s > 0.);
        self.gans.set_visible(gans.is_some());
        if let Some(u) = gans {
            let kommt = weich(0., 0.42, u) + 0.06 * (-6. * (u - 0.4).max(0.)).exp() * ((u - 0.4).max(0.) * 16.).sin() - weich(0.1, 0.5, weg);
            const BISS: [f32; 5] = [1.0, 1.42, 1.80, 2.22, 2.60];
            let mut rest = 1.;
            let mut klappt = 0.0f32;
            for b in BISS {
                rest -= 0.2 * weich(b, b + 0.10, u);
                klappt = klappt.max(weich(b - 0.16, b - 0.02, u) * (1. - weich(b, b + 0.09, u)));
                if u >= b && u - dt < b {
                    toene.push(("biss", 0.35));
                }
            }
            if u >= 0.25 && u - dt < 0.25 {
                toene.push(("geese", 0.09));
            }
            // Each time the beak closes again, a little less paper.
            for (at, laut) in [(2.78, 0.23), (3.26, 0.20), (3.75, 0.17), (4.23, 0.12)] {
                if u >= at && u - dt < at {
                    toene.push(("kauen", laut));
                }
            }
            // Afterwards she chews on it.
            if u > 2.75 {
                klappt = 0.30 * (0.5 + 0.5 * (u * 13.).sin()) * (1. - weich(4.2, 4.6, u));
            }
            // Her neck ends below the edge of the screen, whatever its shape.
            self.gans.set_scale(Vector2::splat(k));
            self.gans.set_position(Vector2::new(ort.x + 420. * k, g.y + 26. + (GANS * k + 40.) * (1. - kommt)));
            self.gans.set_rotation(0.035 * (u * 1.6).sin() - 0.05 * klappt - 0.03);
            self.schnabel.set_rotation(-0.26 * klappt - 0.03);
            self.papier.set_rotation(0.10 + 0.05 * (u * 5.).sin() - 0.12 * klappt);
            self.papier.set_scale(Vector2::new(rest.max(0.001), 0.45 + 0.55 * rest));
            self.papier.set_visible(rest > 0.02);
        }
        self.griff.set_visible(t > UNTEN && self.geht.is_none());
        self.griff.set_position(Vector2::new(ort.x - 230. * k, ort.y + 70. * k));
        self.griff.set_size(Vector2::new(460. * k, 560. * k));
        toene
    }
}
