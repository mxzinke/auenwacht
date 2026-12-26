//! Hints: what a button or a number means, on a slip beside it. Godot's own slip lies right under the mouse and so on
//! the very things one is choosing from; this one keeps to the side of the bar or panel it belongs to.
use godot::classes::*;
use godot::prelude::*;
use std::rc::Rc;

pub type Zettel = Rc<dyn Fn() -> Gd<Control>>;
/// A hint that is a little slip with pictures and numbers instead of a sentence; hangs on whatever it speaks of.
#[derive(GodotClass)]
#[class(no_init, base=RefCounted, internal)]
struct Gemalt {
    zettel: Zettel,
}
const MERK: &str = "hinweis";
const MERK_GEMALT: &str = "zettel";
/// What a thing says when the mouse rests on it.
pub trait Hinweis {
    fn hinweis(&mut self, was: &str);
    /// The same with pictures. The name tells one slip from the next.
    fn zettel(&mut self, name: &str, was: Zettel);
}
impl<T: Inherits<Control> + Inherits<godot::classes::Object>> Hinweis for Gd<T> {
    fn hinweis(&mut self, was: &str) {
        self.clone().upcast::<godot::classes::Object>().set_meta(MERK, &was.to_variant());
    }
    fn zettel(&mut self, name: &str, was: Zettel) {
        self.hinweis(name);
        self.clone().upcast::<godot::classes::Object>().set_meta(MERK_GEMALT, &Gd::from_object(Gemalt { zettel: was }).to_variant());
    }
}
pub fn lies(k: &Gd<Control>) -> String {
    if k.has_meta(MERK) { k.get_meta(MERK).to_string() } else { String::new() }
}
pub fn gemalt(k: &Gd<Control>) -> Option<Zettel> {
    k.has_meta(MERK_GEMALT).then(|| k.get_meta(MERK_GEMALT).to::<Gd<Gemalt>>().bind().zettel.clone())
}
/// The thing under the mouse that has something to say: itself, or what it lies in.
pub fn unter(k: Gd<Control>) -> Option<(Gd<Control>, String)> {
    let mut k = k;
    loop {
        let t = lies(&k);
        if !t.is_empty() {
            return Some((k, t));
        }
        if k.get_mouse_filter() == control::MouseFilter::STOP {
            return None;
        }
        k = k.get_parent()?.try_cast::<Control>().ok()?;
    }
}
