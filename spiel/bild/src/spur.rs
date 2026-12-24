//! Plays back mouse work from a file, for tests: one order a line.
//!   warte N | klick X Y | rechts X Y | zeiger X Y | zieh X Y X2 Y2 | dreh X Y X2 Y2 | rad N X Y
//!   bis POSTURE N: waits until somebody does that, N pictures at most
//!   welt X Z (click on a spot of the valley) | haus NAME | knopf TEXT | bild FILE | tempo V | sage | ende
use godot::classes::*;
use godot::global::{MouseButton, MouseButtonMask};
use godot::prelude::*;
use std::collections::VecDeque;

pub struct Spur {
    pub zeilen: VecDeque<Vec<String>>,
    pub warte: i32,
    /// The orders count in the units of the sheets, the mouse in pixels of the window.
    pub mass: f32,
    ereignisse: VecDeque<Gd<InputEvent>>,
    /// For films the mouse glides and can be seen.
    pub film: bool,
    pub maus: Vector2,
    /// Waits for this posture.
    pub bis: Option<String>,
}
impl Spur {
    pub fn neu(pfad: &str) -> Option<Self> {
        let t = std::fs::read_to_string(pfad).ok()?;
        let zeilen = t.lines().map(|l| l.split_whitespace().map(String::from).collect::<Vec<_>>()).filter(|l| !l.is_empty() && !l[0].starts_with('#')).collect();
        Some(Self { zeilen, warte: 20, mass: 1., ereignisse: VecDeque::new(), film: false, maus: Vector2::new(900., 520.), bis: None })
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
        self.bis = None;
        let l = self.zeilen.pop_front()?;
        let z = |i: usize| l.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.);
        let p = Vector2::new(z(1), z(2));
        match l[0].as_str() {
            "warte" => self.warte = z(1) as i32,
            "bis" => {
                self.bis = l.get(1).cloned();
                self.warte = z(2) as i32;
            }
            "zeiger" if self.film => {
                let von = self.maus;
                for k in 1..=24 {
                    let t = k as f32 / 24.;
                    self.bewege(von.lerp(p, t * t * (3. - 2. * t)), Vector2::ZERO, MouseButtonMask::default());
                }
            }
            "zeiger" => self.bewege(p, Vector2::ZERO, MouseButtonMask::default()),
            "film" => self.film = true,
            "klick" => self.klick(p, MouseButton::LEFT),
            "rechts" => self.klick(p, MouseButton::RIGHT),
            "zieh" | "dreh" => {
                let (knopf, maske) = if l[0] == "zieh" { (MouseButton::LEFT, MouseButtonMask::LEFT) } else { (MouseButton::RIGHT, MouseButtonMask::RIGHT) };
                let q = Vector2::new(z(3), z(4));
                self.bewege(p, Vector2::ZERO, MouseButtonMask::default());
                self.taste(p, knopf, true);
                for k in 1..=8 {
                    self.bewege(p.lerp(q, k as f32 / 8.), (q - p) / 8., maske);
                }
                self.taste(q, knopf, false);
            }
            "rad" => {
                let q = Vector2::new(z(2), z(3));
                self.bewege(q, Vector2::ZERO, MouseButtonMask::default());
                for _ in 0..z(1).abs() as i32 {
                    let rad = if z(1) > 0. { MouseButton::WHEEL_UP } else { MouseButton::WHEEL_DOWN };
                    self.taste(q, rad, true);
                    self.taste(q, rad, false);
                }
            }
            _ => return Some(l),
        }
        None
    }
    pub fn klick(&mut self, p: Vector2, b: MouseButton) {
        if self.film {
            let von = self.maus;
            let n = (von.distance_to(p) / 26.).clamp(4., 26.) as i32;
            for k in 1..=n + 5 {
                let t = (k as f32 / n as f32).min(1.);
                self.bewege(von.lerp(p, t * t * (3. - 2. * t)), Vector2::ZERO, MouseButtonMask::default());
            }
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
        self.ereignisse.push_back(e.upcast());
    }
}
/// The middle of the button whose text or hint starts with these words.
pub fn finde(wurzel: &Gd<Control>, text: &str) -> Option<Vector2> {
    let text = text.to_lowercase();
    wurzel.find_children_ex("*").type_("BaseButton").owned(false).done().iter_shared().find_map(|n| {
        let k = n.cast::<Control>();
        let wort = n_text(&k).to_lowercase();
        (k.is_visible_in_tree() && k.get_global_rect().center().y > -crate::tafel::bogen::FERN / 2. && (wort.starts_with(&text) || k.get_tooltip_text().to_string().to_lowercase().starts_with(&text))).then(|| k.get_global_rect().center())
    })
}
fn n_text(k: &Gd<Control>) -> String {
    k.clone().try_cast::<Button>().map_or(String::new(), |b| b.get_text().to_string())
}
