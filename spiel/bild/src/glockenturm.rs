//! The bell of the tower: it swings because somebody pulls its rope (regeln/src/gelaeut.rs), sounds when the clapper meets the rim,
//! and startles the pigeons. Its parts are built in zimmerei/src/glockenturm.rs.
use crate::leute::Schlag;
use crate::tauben::Tauben;
use godot::classes::MeshInstance3D;
use godot::prelude::*;
use regeln::gelaeut::ZUG;
use regeln::{Bau, Welt};
use std::f32::consts::TAU;
use zimmerei::glockenturm::{GLOCKE_NR, KLOEPPEL_NR, LAEUTRAD, SEIL_NR};

/// How far the rope goes down from the middle of a pull. Also in `laeuten` in bewegung/arbeit.py.
const HUB: f32 = 0.25;
/// As far as the clapper can move inside.
const SPIEL: f32 = 0.43;
/// How soon it is rung up, and how slowly it comes to rest.
const AUF: f32 = 0.55;
const AB: f32 = 0.16;
/// Two strokes closer than that are one to the ear, however fast the days go by.
const DICHT: f32 = 0.28;

pub struct Glockenturm {
    /// Seconds into the pulls, and how far it swings, 1 as far as it goes.
    zeit: f32,
    schwung: f32,
    /// How firmly the rope is held.
    griff: f32,
    liegt_an: bool,
    seit_schlag: f32,
    pub(crate) tauben: Tauben,
}
type Teil = (Gd<MeshInstance3D>, Vector3);
fn stelle(teile: &mut [Teil], nr: usize, ort: Vector3, winkel: f32) {
    if let Some((m, achse)) = teile.get_mut(nr) {
        m.set_transform(Transform3D::new(Basis::from_axis_angle(*achse, winkel), ort));
    }
}
impl Glockenturm {
    pub fn neu(k: &mut Gd<Node3D>, saat: u64) -> Self {
        Self { zeit: 0., schwung: 0., griff: 0., liegt_an: false, seit_schlag: 9., tauben: Tauben::neu(k, saat) }
    }
    /// `teile` as in `Bau::dreht`, each with its axle. `dt` of the game, `echt` of the clock on the wall.
    pub fn zeige(&mut self, teile: &mut [Teil], orte: [Vector3; 2], lage: &Transform3D, welt: &Welt, b: &Bau, [dt, echt]: [f32; 2]) -> Option<Schlag> {
        let zieht = welt.zieht_am_seil(b);
        self.zeit += dt;
        if let Some(t) = zieht {
            // The rules go in steps, the picture runs on in between.
            if (self.zeit - t).abs() > 0.15 {
                self.zeit = t;
            }
        }
        let zu = |von: f32, soll: f32, eile: f32| von + (soll - von) * (1. - (-eile * dt).exp());
        self.schwung = zu(self.schwung, zieht.is_some() as u8 as f32, if zieht.is_some() { AUF } else { AB });
        self.griff = zu(self.griff, zieht.is_some() as u8 as f32, 5.);
        self.seit_schlag += echt;
        self.tauben.zeige(welt, self.schwung > 0.3 && zieht.is_some() || crate::tiere::unruhe(welt, b.ort), dt);
        if self.schwung < 0.004 && zieht.is_none() {
            return None;
        }
        let w = TAU * self.zeit / ZUG;
        // In the first pulls there is slack in the rope: the hands go all the way, the bell does not yet.
        let zug = -HUB * w.cos() * self.schwung.max(self.griff);
        let winkel = -HUB / LAEUTRAD * w.cos() * self.schwung;
        // The clapper is late and lies at the rim until the bell has turned back.
        let schlaegt = -1.75 * self.schwung * (w - 0.4).cos();
        let [achse, zapfen] = orte;
        stelle(teile, GLOCKE_NR, achse, winkel);
        let innen = Transform3D::new(Basis::from_axis_angle(teile[GLOCKE_NR].1, winkel), achse) * (zapfen - achse);
        stelle(teile, KLOEPPEL_NR, innen, winkel + SPIEL * schlaegt.clamp(-1., 1.));
        stelle(teile, SEIL_NR, Vector3::DOWN * zug, 0.);
        let liegt_an = schlaegt.abs() >= 1.;
        let schlug = liegt_an && !std::mem::replace(&mut self.liegt_an, liegt_an);
        (schlug && self.seit_schlag > DICHT).then(|| {
            self.seit_schlag = 0.;
            Schlag { was: "glocke", ort: *lage * achse, blick: b.dreh }
        })
    }
}
