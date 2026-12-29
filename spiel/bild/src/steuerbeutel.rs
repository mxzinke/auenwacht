//! The purse of whoever collects the tax: at his belt on the way, in his hand at the door, and fuller with every house.
use crate::leute::Leute;
use godot::classes::*;
use godot::prelude::*;
use regeln::Welt;
use regeln::leute::{Tun, Wirkung};
use std::collections::HashMap;

/// So many pennies fill it to the brim, and so long a coin falls.
const VOLL: f32 = 4000.;
const FALL: f32 = 0.45;

struct Beutel {
    knoten: Gd<Node3D>,
    muenze: Gd<MeshInstance3D>,
    geld: i32,
    /// 0 at the belt, 1 in the hand.
    hand: f32,
    faellt: Option<f32>,
}
#[derive(Default)]
pub struct Steuerbeutel(HashMap<u32, Beutel>);

/// How large it is with so much in it.
fn dick(geld: i32) -> f32 {
    0.75 + 0.45 * (geld as f32 / VOLL).clamp(0., 1.).sqrt()
}
fn neu(wurzel: &mut Gd<Node3D>, geld: i32, hand: f32) -> Beutel {
    let mut knoten = Node3D::new_alloc();
    let teil = |name: &str| {
        let mut m = MeshInstance3D::new_alloc();
        if let Some(mesh) = crate::haeuser::geraet(name) {
            m.set_mesh(&mesh);
        }
        crate::formen::sicht(&m, 0., 60.);
        m
    };
    let mut muenze = teil("muenze");
    muenze.hide();
    knoten.add_child(&teil("beutel"));
    knoten.add_child(&muenze);
    knoten.hide();
    wurzel.add_child(&knoten);
    Beutel { knoten, muenze, geld, hand, faellt: None }
}
impl Steuerbeutel {
    pub fn zeige(&mut self, wurzel: &mut Gd<Node3D>, welt: &Welt, leute: &Leute, dt: f32) {
        self.0.retain(|id, b| {
            let da = welt.ist_sammler(*id);
            if !da {
                b.knoten.queue_free();
            }
            da
        });
        for s in &welt.steuer.sammler {
            let Some(m) = welt.leute.iter().find(|m| m.id == s.mensch) else { continue };
            let nimmt = matches!(m.plan.front(), Some(Tun::Tu(_, _, Wirkung::Steuer(_) | Wirkung::Marktkasse | Wirkung::Steuerbeutel)));
            // A save may open in the middle of collecting at a door.
            let schon = if nimmt { (m.seit * 2.5).clamp(0., 1.) } else { 0. };
            let b = self.0.entry(m.id).or_insert_with(|| neu(wurzel, s.geld, schon));
            let (Some(huefte), Some(hand)) = (leute.huefte(m.id), leute.linke_faust(m.id)) else {
                b.knoten.hide();
                b.geld = s.geld;
                b.hand = schon;
                b.faellt = None;
                continue;
            };
            if s.geld > b.geld {
                b.faellt = Some(0.);
            }
            b.geld = s.geld;
            // He takes it from the belt while they talk, and only puts it back once the coin is in.
            let nimmt = b.faellt.is_some() || nimmt;
            b.hand = (b.hand + if nimmt { dt } else { -dt } * 2.5).clamp(0., 1.);
            let t = b.hand * b.hand * (3. - 2. * b.hand);
            // It hangs down by its own weight, however he turns and bends.
            // The rope around the mouth is 11 cm from the axis. Keep the fist at the rim, clear of the falling coin.
            let dreh = Basis::from_axis_angle(Vector3::UP, leute.blick(m.id).unwrap_or(m.blick));
            let rand = dreh * Vector3::new(0.10, -0.07, 0.) * dick(b.geld);
            let ort = huefte.lerp(hand + rand, t);
            b.knoten.set_transform(Transform3D::new(dreh.scaled(Vector3::ONE * dick(b.geld)), ort));
            b.knoten.show();
            b.faellt = b.faellt.map(|f| f + dt).filter(|f| *f < FALL);
            match b.faellt {
                Some(f) => {
                    let k = f / FALL;
                    b.muenze.set_transform(Transform3D::new(Basis::from_axis_angle(Vector3::RIGHT, k * 9.), Vector3::new(0., 0.3 * (1. - k * k), 0.)));
                    b.muenze.show();
                }
                None => b.muenze.hide(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn der_beutel_wird_voller_aber_nie_riesig() {
        assert!(dick(0) < dick(500) && dick(500) < dick(4000));
        assert!(dick(i32::MAX) <= 1.2 && dick(-5) >= 0.75);
    }
}
