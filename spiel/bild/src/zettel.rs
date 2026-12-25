//! Hints: what a button or a number means, on a slip beside it. Godot's own slip lies right under the mouse and so on
//! the very things one is choosing from; this one keeps to the side of the bar or panel it belongs to.
use godot::classes::*;
use godot::prelude::*;
use std::rc::Rc;

pub type Zettel = Rc<dyn Fn() -> Gd<Control>>;
/// A button whose hint is a little slip with pictures and numbers instead of a sentence.
#[derive(GodotClass)]
#[class(base=Button, init, internal)]
pub struct Zettelknopf {
    base: Base<Button>,
    pub zettel: Option<Zettel>,
}
const MERK: &str = "hinweis";
/// What a thing says when the mouse rests on it.
pub trait Hinweis {
    fn hinweis(&mut self, was: &str);
}
impl<T: Inherits<Control> + Inherits<godot::classes::Object>> Hinweis for Gd<T> {
    fn hinweis(&mut self, was: &str) {
        self.clone().upcast::<godot::classes::Object>().set_meta(MERK, &was.to_variant());
    }
}
pub fn lies(k: &Gd<Control>) -> String {
    if k.has_meta(MERK) { k.get_meta(MERK).to_string() } else { String::new() }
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
