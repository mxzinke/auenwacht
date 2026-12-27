//! The crane of the quarry: rope, hook and load between the drum and the end of the jib (zimmerei::bruch), and its wheel.
//! Wheel and hook are one: it never turns without the rope running, nor the other way round.
use crate::formen::{Stoffe, netz, sicht};
use crate::haeuser::{geraet, in_reihe};
use godot::classes::MeshInstance3D;
use godot::prelude::*;
use regeln::leute::{Tun, Wirkung};
use regeln::welt::Stelle;
use regeln::werk::{HASPEL, HUBZEIT};
use regeln::{Bau, Haltung, Ware, Welt};
use std::f32::consts::{FRAC_PI_2, TAU};
use zimmerei::SCHLINGE;

/// The drum with the rope on it. One round for the two times the wheel is gripped anew.
const TROMMEL: f32 = 0.18;
const ROLLE: f32 = 0.165;
/// The end of the rope when the stone in the sling lies on the floor.
const UNTEN: f32 = SCHLINGE + 0.02;
/// Where the stone lies that was just put down before the pile.
const HINGELEGT: [f32; 2] = [-2.1, -0.91];

/// What somebody is doing with it, and for how long.
enum Griff {
    /// Lays a stone under the hook.
    Legt,
    /// It lies in the sling, he is on his way to the wheel.
    Liegt,
    Hebt(f32),
    Senkt(f32),
}
fn griff(welt: &Welt, b: &Bau) -> Option<Griff> {
    welt.leute.iter().filter(|m| m.arbeit == Some(b.id)).find_map(|m| {
        let hier = |w: &Wirkung| matches!(w, Wirkung::Werkt(id) if *id == b.id);
        if m.plan.iter().any(|t| matches!(t, Tun::Tu(Haltung::Haspeln, _, w) if hier(w))) {
            if m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Gib(Stelle::Bau(id), Ware::Stein, _)) if *id == b.id)) {
                return (m.haltung == Haltung::Ablegen).then_some(Griff::Legt);
            }
            return Some(if m.haltung == Haltung::Haspeln { Griff::Hebt(m.seit) } else { Griff::Liegt });
        }
        let senkt = matches!(m.plan.front(), Some(Tun::Tu(Haltung::Stehen, _, w)) if hier(w)) && regeln::abstand(m.ort, b.welt(HASPEL.0)) < 0.4;
        senkt.then(|| Griff::Senkt(if m.haltung == Haltung::Stehen { m.seit } else { 0. }))
    })
}
/// The stone in the sling is in the books already, but not on the pile.
pub fn am_haken(welt: &Welt, b: &Bau) -> bool {
    matches!(griff(welt, b), Some(Griff::Liegt | Griff::Hebt(_) | Griff::Senkt(_)))
}
fn weich(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
pub struct Bruchkran {
    seile: [Gd<MeshInstance3D>; 2],
    haken: Gd<MeshInstance3D>,
    /// The sling, and the stone in it.
    last: [Gd<MeshInstance3D>; 2],
    trommel: Vector3,
    rolle: Vector3,
    stapel: Vector3,
    /// Where the rope ends.
    ort: Vector3,
    /// How far across it hangs from under the sheave, for the swing when a load leaves the ground.
    pendel: f32,
}
impl Bruchkran {
    pub fn neu(k: &mut Gd<Node3D>, bau: &zimmerei::Bau, stoffe: &Stoffe) -> Self {
        let mut stelle = |mesh: Option<Gd<godot::classes::Mesh>>| {
            let mut x = MeshInstance3D::new_alloc();
            if let Some(m) = mesh {
                x.set_mesh(&m);
            }
            x.set_instance_shader_parameter("fortschritt", &1f32.to_variant());
            x.set_visible(false);
            sicht(&x, 0., 260.);
            k.add_child(&x);
            x
        };
        let mut eigen = |b: zimmerei::Bau| stelle(Some(netz(&b.nah, stoffe).upcast()));
        let seile = [0, 1].map(|_| eigen(zimmerei::kranseil()));
        let (haken, schlinge) = (eigen(zimmerei::bruchhaken()), eigen(zimmerei::schlinge()));
        let last = [schlinge, stelle(geraet("stein"))];
        let platz = |name: &str| bau.plaetze.iter().find(|p| p.name == name).map_or(Vector3::ZERO, |p| Vector3::from_array(p.ort));
        let rolle = platz("rolle");
        Self { seile, haken, last, trommel: platz("trommel"), rolle, stapel: platz("stein"), ort: Vector3::new(rolle.x - ROLLE, 1.4, rolle.z), pendel: 0. }
    }
    /// `rad`: the wheel with its drum. `wind` in metres per second as the shaders have it.
    pub fn zeige(&mut self, rad: Option<&mut Gd<MeshInstance3D>>, welt: &Welt, b: &Bau, wind: [f32; 2], dt: f32) {
        let da = b.fertig();
        for s in self.seile.iter_mut().chain([&mut self.haken]).filter(|s| s.is_visible() != da) {
            s.set_visible(da);
        }
        let griff = griff(welt, b).filter(|_| da);
        let haengt = matches!(griff, Some(Griff::Liegt | Griff::Hebt(_) | Griff::Senkt(_)));
        self.last.iter_mut().filter(|l| l.is_visible() != haengt).for_each(|l| l.set_visible(haengt));
        if !da {
            return;
        }
        self.pendel = (self.pendel + dt) % 1000.;
        let lot = Vector3::new(self.rolle.x - ROLLE, 0., self.rolle.z);
        let vorn = Vector3::new(HINGELEGT[0], 0., HINGELEGT[1]);
        let n = b.lager[Ware::Stein] as usize;
        let fach = in_reihe(Ware::Stein, n.saturating_sub(1).min(crate::haeuser::haufenhoehe(Ware::Stein) - 1));
        let platz = self.stapel + fach.origin;
        let oben = UNTEN + TAU * TROMMEL;
        // Free it swings about, the longer the rope the slower, and wider in the wind.
        let frei = (self.rolle.y - self.ort.y).max(0.5);
        let (kraft, w) = (wind[0].hypot(wind[1]).min(3.), (9.81 / frei).sqrt() * self.pendel);
        let weht = |weit: f32| Vector3::new(weit * w.sin(), 0., 0.7 * weit * (0.93 * w).cos());
        let (soll, eilig) = match griff {
            Some(Griff::Legt) => (vorn + Vector3::UP * UNTEN, 3.),
            Some(Griff::Liegt) => (vorn + Vector3::UP * UNTEN, 9.),
            Some(Griff::Hebt(t)) => {
                // Off the ground it swings in under the sheave and past it.
                let schwung = (-0.7 * t).exp() * ((9.81 / frei).sqrt() * t).cos();
                (lot + (vorn - lot) * schwung + Vector3::UP * (UNTEN + (oben - UNTEN) * (t / HUBZEIT).min(1.)), 30.)
            }
            Some(Griff::Senkt(t)) => {
                let u = weich(t / 0.95);
                let ziel = Vector3::new(platz.x, platz.y - 0.02 + UNTEN, platz.z);
                (lot.lerp(ziel, u) + Vector3::UP * (oben - oben * u), 30.)
            }
            None => {
                let auf = if n == 0 { 0. } else { fach.origin.y + 0.24 };
                (lot + Vector3::UP * (auf + 0.95) + weht(0.02 + 0.05 * kraft), 1.5)
            }
        };
        self.ort = self.ort.lerp(soll, 1. - (-eilig * dt).exp());
        if let Some(rad) = rad {
            rad.set_rotation(Vector3::new(0., 0., (UNTEN - self.ort.y) / TROMMEL));
        }
        // Tangents: off the top of the drum, over the sheave, down on its far side.
        let weg = crate::formen::richtung(self.rolle - self.trommel, Vector3::UP);
        let quer = Vector3::new(weg.y, -weg.x, 0.);
        let spitze = self.rolle + Vector3::LEFT * ROLLE;
        self.seile[0].set_transform(crate::kirche::spanne(self.trommel + quer * TROMMEL, self.rolle + quer * ROLLE));
        self.seile[1].set_transform(crate::kirche::spanne(spitze, self.ort));
        self.haken.set_position(self.ort);
        if haengt {
            // It was put down lengthwise before his feet and turns into its place on the pile.
            let hingelegt = Basis::from_axis_angle(Vector3::UP, -FRAC_PI_2);
            let u = match griff {
                Some(Griff::Hebt(t)) => 0.75 * weich((t - 0.8) / 3.5),
                Some(Griff::Senkt(t)) => 0.75 + 0.25 * weich(t / 0.8),
                _ => 0.,
            };
            let blick = |b: &Basis| b.col_c().x.atan2(b.col_c().z);
            let (von, nach) = (blick(&hingelegt), blick(&fach.basis));
            // The shorter way round: a stone looks the same from both ends.
            let d = (nach - von + FRAC_PI_2).rem_euclid(TAU / 2.) - FRAC_PI_2;
            let dreh = Basis::from_axis_angle(Vector3::UP, von + d * u);
            self.last[0].set_transform(Transform3D::new(dreh, self.ort));
            self.last[1].set_transform(Transform3D::new(dreh, self.ort - Vector3::UP * SCHLINGE));
        }
    }
}
