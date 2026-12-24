//! A button whose hint is a little slip with pictures and numbers instead of a sentence.
use godot::classes::*;
use godot::prelude::*;
use std::rc::Rc;

pub type Zettel = Rc<dyn Fn() -> Gd<Control>>;
#[derive(GodotClass)]
#[class(base=Button, init, internal)]
pub struct Zettelknopf {
    base: Base<Button>,
    pub zettel: Option<Zettel>,
}
#[godot_api]
impl IButton for Zettelknopf {
    fn make_custom_tooltip(&self, _text: GString) -> Option<Gd<Object>> {
        self.zettel.as_ref().map(|z| z().upcast())
    }
}
