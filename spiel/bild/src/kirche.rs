//! What moves at the church while it is being built: the wheel of the crane, its rope and loads, the ladders of the masons, and later the bells.
use crate::formen::{Stoffe, netz, sicht};
use godot::classes::{MeshInstance3D, Node3D};
use godot::prelude::*;
use regeln::bauen::Bau;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// How far above the ground the hook hangs when the load stands on it, for each kind of load.
const HAKEN: [f32; 4] = [1.4, 1.36, 1.3, 1.78];
/// The rope runs onto a drum of this radius.
const TROMMEL: f32 = 0.3;

/// Which church the carpenters have to build.
pub fn modell(b: &Bau) -> zimmerei::Kirche {
    let k = b.kirche.clone().unwrap_or_default();
    zimmerei::Kirche { stufe: b.stufe, krumm: k.krumm, hoch: k.hoch, gesicht: k.gesicht }
}
/// The same as one number, and back.
pub fn schluessel(k: zimmerei::Kirche) -> u64 {
    k.stufe as u64 | (k.krumm as u64) << 3 | (k.hoch as u64) << 4 | (k.gesicht as u64) << 5
}
pub fn aus_schluessel(s: u64) -> zimmerei::Kirche {
    zimmerei::Kirche { stufe: (s & 7) as u8, krumm: s >> 3 & 1 == 1, hoch: s >> 4 & 1 == 1, gesicht: (s >> 5 & 3) as u8 }
}
fn v(p: [f32; 3]) -> Vector3 {
    Vector3::from_array(p)
}
/// Between two points, with its own y along the way; the mesh is one metre long.
pub fn spanne(von: Vector3, nach: Vector3) -> Transform3D {
    let l = (nach - von).length().max(0.01);
    let y = (nach - von) / l;
    let x = if y.y.abs() > 0.99 { Vector3::RIGHT } else { crate::formen::richtung(Vector3::UP.cross(y), Vector3::RIGHT) };
    Transform3D::new(Basis::from_cols(x, y * l, x.cross(y)), von)
}
pub struct Kran {
    modell: zimmerei::Kirche,
    rad: Gd<MeshInstance3D>,
    arm: Option<Gd<Node3D>>,
    /// From the drum to the tip, and from there down to the hook.
    seile: [Gd<MeshInstance3D>; 2],
    lasten: Vec<Gd<MeshInstance3D>>,
    leitern: Vec<(Gd<MeshInstance3D>, f32)>,
    winkel: f32,
    hoch: f32,
    pendel: f32,
}
impl Kran {
    pub fn neu(k: &mut Gd<Node3D>, b: &Bau, stoffe: &Stoffe) -> Self {
        let m = modell(b);
        let mut stelle = |netze: &[zimmerei::Netz], wo: Vector3, weit: f32| {
            let mut x = MeshInstance3D::new_alloc();
            x.set_mesh(&netz(netze, stoffe));
            x.set_position(wo);
            x.set_instance_shader_parameter("fortschritt", &1f32.to_variant());
            sicht(&x, 0., weit);
            k.add_child(&x);
            x
        };
        let rad = zimmerei::tretrad();
        let fuss = v(zimmerei::TRETRAD);
        stelle(&rad.nah, fuss, 320.);
        let rad = stelle(&rad.dreht[0].netz, fuss + v(rad.dreht[0].ort), 320.);
        let seil = zimmerei::kranseil();
        let seile = [0, 1].map(|_| stelle(&seil.nah, Vector3::ZERO, 200.));
        let lasten = (0..4).map(|i| stelle(&zimmerei::kranlast(i).nah, Vector3::ZERO, 260.)).collect();
        let arm = m.ausleger(0.).map(|(fuss, spitze, _)| {
            let d = v(spitze) - v(fuss);
            let lang = Vector2::new(d.x, d.z).length();
            let mut a = stelle(&zimmerei::ausleger(lang, d.y).nah, v(fuss), 320.);
            a.set_rotation(Vector3::new(0., d.x.atan2(d.z), 0.));
            a.upcast::<Node3D>()
        });
        Self { modell: m, rad, arm, seile, lasten, leitern: vec![], winkel: 0., hoch: 0., pendel: 0. }
    }
    pub fn zeige(&mut self, k: &mut Gd<Node3D>, b: &Bau, stoffe: &Stoffe, tempo: f32, dt: f32) {
        let Some(kb) = &b.kirche else { return };
        self.leitern(k, b, stoffe);
        let Some((fuss, spitze, _)) = self.modell.ausleger(b.fortschritt()) else {
            self.seile.iter_mut().chain(&mut self.lasten).for_each(|s| s.set_visible(false));
            return;
        };
        let (fuss, spitze) = (v(fuss), v(spitze));
        if let Some(a) = &mut self.arm {
            a.set_position(fuss);
        }
        // The rules count in tenths of a second, the hook glides.
        let soll = kb.hub * (spitze.y - HAKEN[kb.haken.unwrap_or(0) as usize & 3] - 0.35).max(0.5);
        let vorher = self.hoch;
        self.hoch += (soll - self.hoch) * (1. - (-9. * dt * tempo).exp());
        // Down it runs by itself: then the drum is loose and the wheel rests.
        if kb.haken.is_some() {
            self.winkel = (self.winkel + (self.hoch - vorher).max(0.) / TROMMEL).rem_euclid(TAU);
        }
        self.rad.set_rotation(Vector3::new(self.winkel, 0., 0.));
        self.pendel = (self.pendel + dt * tempo) % 1000.;
        let last = kb.haken.map(|h| h as usize & 3);
        let y = self.hoch + HAKEN[last.unwrap_or(0)];
        let frei = (spitze.y - y).max(0.1);
        // The longer the rope, the slower and wider it swings; on the ground nothing does.
        let weit = 0.05 * (self.hoch / 1.5).clamp(0., 1.) * frei.min(6.) / 6.;
        let w = (9.81f32 / frei).sqrt() * self.pendel;
        let haken = Vector3::new(spitze.x + weit * frei * w.sin(), y, spitze.z + 0.6 * weit * frei * (w * 0.93).cos());
        let trommel = v(zimmerei::TRETRAD) + Vector3::UP * 1.95;
        for (s, (a, z)) in self.seile.iter_mut().zip([(trommel, spitze), (spitze, haken)]) {
            s.set_visible(b.kirche_baut());
            s.set_transform(spanne(a, z));
        }
        for (i, l) in self.lasten.iter_mut().enumerate() {
            let da = last == Some(i);
            if l.is_visible() != da {
                l.set_visible(da);
            }
            if da {
                let dreh = Basis::from_axis_angle(Vector3::UP, 0.35 * (self.pendel * 0.37).sin() * (self.hoch / 2.).min(1.) + if i == 2 { FRAC_PI_2 } else { 0. });
                l.set_transform(Transform3D::new(dreh, haken));
            }
        }
    }
    /// One for each mason, as long as it takes to the boards he stands on.
    fn leitern(&mut self, k: &mut Gd<Node3D>, b: &Bau, stoffe: &Stoffe) {
        let boden = b.kirchenboden().unwrap_or(0.);
        let da = if boden > 0. { regeln::kirche::leitern(b.abschnitt().unwrap()).to_vec() } else { vec![] };
        if da.len() == self.leitern.len() && self.leitern.iter().all(|l| l.1 == boden) {
            return;
        }
        self.leitern.drain(..).for_each(|(mut l, _)| l.queue_free());
        for (fuss, platz, _) in da {
            let (u, o) = leiter(fuss, platz, boden);
            let hoch = crate::formen::richtung(o - u, Vector3::UP);
            let aussen = crate::formen::richtung(Vector3::new(fuss[0] - platz[0], 0., fuss[1] - platz[1]), Vector3::BACK);
            let quer = crate::formen::richtung(Vector3::UP.cross(aussen), Vector3::RIGHT);
            let mut m = MeshInstance3D::new_alloc();
            m.set_mesh(&netz(&zimmerei::leiter((o - u).length() + 0.9).nah, stoffe));
            m.set_transform(Transform3D::new(Basis::from_cols(quer, hoch, quer.cross(hoch)), u));
            m.set_instance_shader_parameter("fortschritt", &1f32.to_variant());
            sicht(&m, 0., 150.);
            k.add_child(&m);
            self.leitern.push((m, boden));
        }
    }
}
/// Foot and head of the ladder in the frame of the church: it leans at the edge of the boards.
pub fn leiter(fuss: [f32; 2], platz: [f32; 2], boden: f32) -> (Vector3, Vector3) {
    let (u, p) = (Vector3::new(fuss[0], 0., fuss[1]), Vector3::new(platz[0], 0., platz[1]));
    (u, p + crate::formen::richtung(u - p, Vector3::BACK) * 0.56 + Vector3::UP * boden)
}
/// The two big bells and the small one in the turret on the ridge: radians a second, the start of the swing, how far it goes.
const LAEUTEN: [(f32, f32, f32); 3] = [(1.5, 0., 0.62), (1.96, 1., 0.62), (4.3, 0.4, 0.4)];
/// For each of the big ones the first stroke and the time from one to the next, as one sees it swing.
pub fn schlaege(nr: usize) -> (f32, f32) {
    let (w, ab, _) = LAEUTEN[nr];
    ((FRAC_PI_2 - ab) / w, PI / w)
}
/// How the bell at this place of the church hangs. `schwung` is how far they have been rung up, `zeit` how long.
pub fn glocke(ort: Vector3, schwung: f32, zeit: f32) -> f32 {
    let (w, ab, weit) = LAEUTEN[if ort.z < 0. { 2 } else { (ort.x > 0.) as usize }];
    weit * schwung * (zeit * w + ab).sin()
}
/// The small one calls people to work, to table and home again, as soon as it hangs there. How far it is rung up just now.
pub fn kleine_glocke(b: &Bau, stunde: f32) -> f32 {
    if !b.steht(regeln::kirche::Abschnitt::Dach) {
        return 0.;
    }
    // Seconds since the full hour, at a day of eighteen minutes.
    let seit = |h: f32| (stunde - h) * regeln::TAG as f32 / 24.;
    [6., 12., 18.].map(seit).into_iter().filter(|s| (0. ..20.).contains(s)).map(|s| s.min(1.) * (-0.5 * (s - 7.).max(0.)).exp()).fold(0., f32::max)
}
