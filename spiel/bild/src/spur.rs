//! Plays back mouse work from a file, for tests: one order a line.
//!   ziehhalt X Y X2 Y2 | lasslos X2 Y2 (a picture mid-drag)
//!   warte N | klick X Y | doppel X Y | rechts X Y | zeiger X Y | zieh X Y X2 Y2 | dreh X Y X2 Y2 | rad N X Y
//!   welt X Z (click on a spot of the valley) | malt X Z X Z … (draws a line over these spots) | haus NAME | knopf TEXT | bild FILE | tempo V | ende
//! For films: film (gliding, visible mouse) | still | ohne | los (the film begins) | fahrt SECONDS X Z TURN DISTANCE TILT [X Z TURN DISTANCE TILT …] | begleite WORD N (_ for a space) | bis WORD [@ X Z RADIUS] | vor SECONDS WORD [@ X Z RADIUS]
use crate::kamera::Blick;
use godot::classes::*;
use godot::global::{MouseButton, MouseButtonMask};
use godot::prelude::*;
use std::collections::VecDeque;

pub struct Spur {
    pub zeilen: VecDeque<Vec<String>>,
    pub warte: i32,
    /// The orders count in the units of the sheets, the mouse in pixels of the window.
    pub mass: f32,
    pub ereignisse: VecDeque<Gd<InputEvent>>,
    /// For films the mouse glides and can be seen.
    pub film: bool,
    /// Goes on while the town behind the title is still being built, as somebody in a hurry would.
    pub eilig: bool,
    /// Whether the machine may rest while nothing moves: 0 never, 1 as in the game, 2 as in the background.
    pub rast: u8,
    pub maus: Vector2,
}
impl Spur {
    pub fn neu(pfad: &str) -> Option<Self> {
        let t = std::fs::read_to_string(pfad).ok()?;
        let mut zeilen: VecDeque<_> = t.lines().map(|l| l.split_whitespace().map(String::from).collect::<Vec<_>>()).filter(|l| !l.is_empty() && !l[0].starts_with('#')).collect();
        // eilig, as the first line: goes on while the town behind the title is still being built.
        let eilig = zeilen.pop_front_if(|z| z[0] == "eilig").is_some();
        Some(Self { zeilen, warte: 20, mass: 1., ereignisse: VecDeque::new(), film: false, eilig, rast: 0, maus: Vector2::new(900., 520.) })
    }
    /// The next order, once the last one has had its effect.
    pub fn naechste(&mut self) -> Option<Vec<String>> {
        if let Some(e) = self.ereignisse.pop_front() {
            if let Ok(m) = e.clone().try_cast::<InputEventMouseMotion>() {
                self.maus = m.get_position() / self.mass;
            }
            Input::singleton().parse_input_event(&e);
            return None;
        }
        self.warte -= 1;
        if self.warte > 0 {
            return None;
        }
        self.warte = 4;
        let l = self.zeilen.pop_front()?;
        let z = |i: usize| l.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.);
        let p = Vector2::new(z(1), z(2));
        match l[0].as_str() {
            "warte" => self.warte = z(1) as i32,
            "zeiger" if self.film => self.gleite(p),
            "zeiger" => self.bewege(p, Vector2::ZERO, MouseButtonMask::default()),
            "film" => self.film = true,
            "klick" => self.klick(p, MouseButton::LEFT),
            "rechts" => self.klick(p, MouseButton::RIGHT),
            "doppel" => {
                self.klick(p, MouseButton::LEFT);
                self.taste(p, MouseButton::LEFT, true);
                self.taste(p, MouseButton::LEFT, false);
                let n = self.ereignisse.len();
                if let Ok(mut e) = self.ereignisse[n - 2].clone().try_cast::<InputEventMouseButton>() {
                    e.set_double_click(true);
                }
            }
            "lasslos" => self.taste(p, MouseButton::LEFT, false),
            "zieh" | "ziehhalt" | "dreh" => {
                let (knopf, maske) = if l[0] != "dreh" { (MouseButton::LEFT, MouseButtonMask::LEFT) } else { (MouseButton::RIGHT, MouseButtonMask::RIGHT) };
                let q = Vector2::new(z(3), z(4));
                if self.film {
                    self.gleite(p);
                }
                self.bewege(p, Vector2::ZERO, MouseButtonMask::default());
                self.taste(p, knopf, true);
                let n = if self.film { (p.distance_to(q) / 14.).clamp(12., 60.) as i32 } else { 8 };
                let weich = |k: i32| p.lerp(q, sanft(k as f32 / n as f32));
                for k in 1..=n {
                    self.bewege(weich(k), weich(k) - weich(k - 1), maske);
                }
                if l[0] != "ziehhalt" {
                    self.taste(q, knopf, false);
                }
            }
            // wisch X Y DX DY [N]: two fingers, this far in points. spreiz X Y FACTOR [N]: apart or together. In N bits.
            "wisch" | "spreiz" => {
                self.bewege(p, Vector2::ZERO, MouseButtonMask::default());
                let wisch = l[0] == "wisch";
                let n = z(if wisch { 5 } else { 4 }).max(1.);
                for _ in 0..n as i32 {
                    let mut e: Gd<InputEventGesture> = if wisch {
                        let mut g = InputEventPanGesture::new_gd();
                        g.set_delta(Vector2::new(-z(3), -z(4)) / n);
                        g.upcast()
                    } else {
                        let mut g = InputEventMagnifyGesture::new_gd();
                        g.set_factor(z(3).powf(1. / n));
                        g.upcast()
                    };
                    e.set_position(p * self.mass);
                    self.ereignisse.push_back(e.upcast());
                }
            }
            "rad" => {
                let q = Vector2::new(z(2), z(3));
                if self.film {
                    self.gleite(q);
                }
                self.bewege(q, Vector2::ZERO, MouseButtonMask::default());
                for _ in 0..z(1).abs() as i32 {
                    let rad = if z(1) > 0. { MouseButton::WHEEL_UP } else { MouseButton::WHEEL_DOWN };
                    self.taste(q, rad, true);
                    self.taste(q, rad, false);
                    for _ in 0..if self.film { 3 } else { 0 } {
                        self.bewege(q, Vector2::ZERO, MouseButtonMask::default());
                    }
                }
            }
            _ => return Some(l),
        }
        None
    }
    /// The hand takes its way and rests a moment before it does something.
    fn gleite(&mut self, p: Vector2) {
        let von = self.maus;
        let n = (von.distance_to(p) / 26.).clamp(4., 26.) as i32;
        for k in 1..=n + 5 {
            self.bewege(von.lerp(p, sanft((k as f32 / n as f32).min(1.))), Vector2::ZERO, MouseButtonMask::default());
        }
    }
    /// Draws a line with the button held down.
    pub fn male(&mut self, punkte: &[Vector2]) {
        let Some((&a, &e)) = punkte.first().zip(punkte.last()) else { return };
        self.gleite(a);
        self.taste(a, MouseButton::LEFT, true);
        let (mut da, mut rest) = (a, 0.);
        for p in punkte.windows(2) {
            let l = p[0].distance_to(p[1]).max(0.1);
            while rest < l {
                let q = p[0].lerp(p[1], rest / l);
                self.bewege(q, q - da, MouseButtonMask::LEFT);
                (da, rest) = (q, rest + 9.);
            }
            rest -= l;
        }
        self.bewege(e, e - da, MouseButtonMask::LEFT);
        self.taste(e, MouseButton::LEFT, false);
    }
    pub fn klick(&mut self, p: Vector2, b: MouseButton) {
        if self.film {
            self.gleite(p);
        }
        self.bewege(p, Vector2::ZERO, MouseButtonMask::default());
        self.bewege(p, Vector2::ZERO, MouseButtonMask::default());
        self.taste(p, b, true);
        self.taste(p, b, false);
    }
    fn bewege(&mut self, p: Vector2, d: Vector2, maske: MouseButtonMask) {
        let mut e = InputEventMouseMotion::new_gd();
        e.set_position(p * self.mass);
        e.set_global_position(p * self.mass);
        e.set_relative(d * self.mass);
        e.set_button_mask(maske);
        self.ereignisse.push_back(e.upcast());
    }
    fn taste(&mut self, p: Vector2, b: MouseButton, an: bool) {
        let mut e = InputEventMouseButton::new_gd();
        e.set_position(p * self.mass);
        e.set_global_position(p * self.mass);
        e.set_button_index(b);
        e.set_pressed(an);
        e.set_factor(1.);
        // A real mouse says with the press which button is down.
        if an && matches!(b, MouseButton::LEFT | MouseButton::RIGHT) {
            e.set_button_mask(if b == MouseButton::LEFT { MouseButtonMask::LEFT } else { MouseButtonMask::RIGHT });
        }
        self.ereignisse.push_back(e.upcast());
    }
}
fn sanft(t: f32) -> f32 {
    t * t * (3. - 2. * t)
}
/// A flight of the camera through several views, soft at both ends and round in between.
pub struct Flug {
    pub punkte: Vec<Blick>,
    pub um: f32,
    pub dauer: f32,
}
impl Flug {
    /// Moves on and says where the eye is now.
    pub fn weiter(&mut self, dt: f32) -> Blick {
        self.um = (self.um + dt / self.dauer).min(1.);
        // Constant speed but for the first and the last fifth.
        let (t, r) = (self.um, 0.2);
        let weg = |t: f32| if t < r { t * t / (2. * r) } else { t - r / 2. };
        let k = if t > 1. - r { 1. - weg(1. - t) / (1. - r) } else { weg(t) / (1. - r) };
        let n = self.punkte.len() - 1;
        let i = ((k * n as f32) as usize).min(n - 1);
        let t = k * n as f32 - i as f32;
        let p = |j: isize| self.punkte[(i as isize + j).clamp(0, n as isize) as usize];
        let (a, b, c, d) = (p(-1), p(0), p(1), p(2));
        let m = |f: fn(&Blick) -> f32| {
            let (a, b, c, d) = (f(&a), f(&b), f(&c), f(&d));
            b + 0.5 * t * (c - a + t * (2. * a - 5. * b + 4. * c - d + t * (3. * (b - c) + d - a)))
        };
        Blick { x: m(|b| b.x), z: m(|b| b.z), weit: m(|b| b.weit), dreh: m(|b| b.dreh), neig: m(|b| b.neig) }
    }
}
/// The middle of the button whose text or hint starts with these words.
pub fn finde(wurzel: &Gd<Control>, text: &str) -> Option<Vector2> {
    let text = text.to_lowercase();
    wurzel.find_children_ex("*").type_("BaseButton").owned(false).done().iter_shared().find_map(|n| {
        let k = n.cast::<Control>();
        let wort = n_text(&k).to_lowercase();
        (k.is_visible_in_tree()
            && k.get_global_rect().center().y > -crate::tafel::bogen::FERN / 2.
            && (wort.starts_with(&text) || crate::zettel::lies(&k).to_lowercase().starts_with(&text)))
        .then(|| k.get_global_rect().center())
    })
}
fn n_text(k: &Gd<Control>) -> String {
    k.clone().try_cast::<Button>().map_or(String::new(), |b| b.get_text().to_string())
}
