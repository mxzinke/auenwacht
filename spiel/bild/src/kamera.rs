//! The eye: mouse and trackpad only, always smooth, never through a hill.
use godot::classes::*;
use godot::global::{MouseButton, MouseButtonMask};
use godot::prelude::*;
use regeln::{Ort, Welt};

/// From here a whole town fits into the picture with its wall.
pub const STADT: f32 = 195.;
/// In a wide land one rises until a good part of it lies below.
fn weitest(halb: f32) -> f32 {
    halb.max(STADT)
}
/// How far the eye sees. A valley and the hills around it end before that.
fn sicht(halb: f32) -> f32 {
    560. + (halb - 128.) * 1.8
}
/// How quickly the eye reaches the place it is sent to, and how quickly it goes along with a hand. Per second.
const GELASSEN: f32 = 14.;
const FEST: f32 = 60.;
/// To the other end of the land one travels instead of leaping, or nobody would know afterwards where he came from.
/// At most so quickly that the eye can follow, per second like the two above.
fn reise(ist: &Blick, soll: &Blick) -> f32 {
    let fern = (soll.x - ist.x).hypot(soll.z - ist.z);
    (240. + 7. * ist.weit) / fern.max(1.)
}
/// Metres on the ground for one of 900 parts of the picture's height, for each metre of distance: what one has taken hold of stays under the hand.
const GRIFF: f32 = 0.00072;
#[derive(Clone, Copy)]
pub struct Blick {
    pub x: f32,
    pub z: f32,
    pub weit: f32,
    pub dreh: f32,
    pub neig: f32,
}
pub struct Kamera {
    pub knoten: Gd<Camera3D>,
    pub ist: Blick,
    pub soll: Blick,
    /// How far the mouse is from where the button went down. A hand that trembles on a trackpad is not yet pulling.
    gezogen: Vector2,
    pub zieht: bool,
    /// Whoever was clicked on, or what they said: the picture goes along with them until the hand moves it or it is sent elsewhere.
    pub bei: Option<u32>,
    /// Seconds left in which the hand counts as being on the picture, and how closely the eye follows it.
    gefuehrt: f32,
    folgt: f32,
    /// Two fingers bring the picture nearer instead of moving it: for a Magic Mouse, which cannot pinch.
    pub wischt_nah: bool,
    hebt: f32,
    steigt: f32,
    /// Where the eye was a moment ago and which way it goes, in metres a second.
    vorher: Vector3,
    eilt: Vector3,
    /// How far the wood opens before a spot under trees, 0 to 1.
    /// Seconds left of the flight into the valley.
    pub flug: f32,
    /// Recorded close-ups look under the roofs too.
    pub unterdach: bool,
    /// Height above the ground of whoever is looked at up on the wall.
    oben: f32,
    /// The feet of whoever is watched: on a roof, a stage, a ladder.
    pub fuesse: Option<f32>,
    /// For tests: this far above the ground, whoever stands there.
    pub hoch: Option<f32>,
    /// One's own tilt, and the steeper one a jump to somebody has borrowed.
    gekippt: Option<(f32, f32)>,
    /// From the middle of the land to its edge.
    halb: f32,
    /// Heavy things that happen close by go through the picture once: nod and roll, each with its speed.
    beben: [[f32; 2]; 2],
    /// Not everybody bears that.
    pub bebt: bool,
}
impl Kamera {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut k = Camera3D::new_alloc();
        k.set_fov(36.);
        k.set_near(0.3);
        k.set_far(560.);
        eltern.add_child(&k);
        k.make_current();
        let b = Blick { x: 0., z: -17., weit: 60., dreh: 0.35, neig: 0.6 };
        Self {
            knoten: k,
            ist: b,
            soll: b,
            gezogen: Vector2::ZERO,
            zieht: false,
            bei: None,
            gefuehrt: 0.,
            folgt: GELASSEN,
            wischt_nah: false,
            hebt: 0.,
            steigt: 0.,
            vorher: Vector3::ZERO,
            eilt: Vector3::ZERO,
            flug: 0.,
            unterdach: false,
            oben: 0.,
            fuesse: None,
            hoch: None,
            gekippt: None,
            halb: 128.,
            beben: [[0.; 2]; 2],
            bebt: true,
        }
    }
    /// Something heavy lands at this place, 1 is a ram against the gate. From afar one only sees it.
    pub fn trifft(&mut self, ort: Vector3, kraft: f32) {
        let zu = ort - self.knoten.get_position();
        let nah = (10. / zu.length().max(6.)).powf(1.4);
        if !self.bebt || nah < 0.06 {
            return;
        }
        // It rolls away from the side it came from.
        let quer = zu.dot(self.knoten.get_global_basis().col_a()) / zu.length().max(1.);
        self.beben[0][1] -= 0.27 * kraft * nah;
        self.beben[1][1] += 0.16 * kraft * nah * if quer < 0. { -1. } else { 1. };
    }
    /// Two springs that ring out within half a second.
    fn schwinge(&mut self, dt: f32) {
        let n = (dt.min(0.1) * 240.).ceil().max(1.);
        for (k, [x, v]) in self.beben.iter_mut().enumerate() {
            let w = [33., 25.][k];
            for _ in 0..n as u32 {
                *v += (-w * w * *x - 0.56 * w * *v) * dt.min(0.1) / n;
                *x += *v * dt.min(0.1) / n;
            }
            if x.abs() < 2e-5 && v.abs() < 1e-3 {
                (*x, *v) = (0., 0.);
            }
        }
    }
    /// A village begins: from above the valley down to the people.
    pub fn fliege_ein(&mut self) {
        self.ist = Blick { weit: 118., dreh: self.soll.dreh + 0.7, neig: 0.95, ..self.soll };
        self.flug = 4.;
    }
    pub fn springe(&mut self, x: f32, z: f32) {
        (self.soll.x, self.soll.z, self.bei) = (x, z, None);
    }
    /// One step further beside whoever is followed. Turning and coming closer stay with the hand.
    pub fn geh_mit(&mut self, o: Ort) {
        (self.soll.x, self.soll.z) = (o[0], o[1]);
    }
    /// How steeply one must look down until nothing stands before somebody, given the line from them to the eye: one's own tilt, and the one it takes.
    /// Never turns, or one loses north with every message.
    pub fn freier_blick(&self, frei: impl Fn(Vector3) -> bool) -> (f32, f32) {
        let b = self.soll;
        let (s, c) = b.dreh.sin_cos();
        // From the last time one was only borrowed the steep look: back to one's own first.
        let eigen = self.gekippt.filter(|g| g.1 == b.neig).map_or(b.neig, |g| g.0);
        let sieht = |n: &f32| frei(Vector3::new(s * n.cos(), n.sin(), c * n.cos()));
        let steil = std::iter::successors(Some(eigen), |n| Some(n + 0.12)).take_while(|n| *n <= eigen.max(1.3)).find(sieht);
        // Under a roof nothing helps, there the outline must do.
        (eigen, steil.unwrap_or(eigen))
    }
    pub fn hin_zu(&mut self, o: Ort, neig: (f32, f32)) {
        self.springe(o[0], o[1]);
        self.soll.neig = neig.1;
        self.gekippt = Some(neig);
    }
    /// Where one stood when the village was left, as a line in the notes of a save.
    pub fn merkzettel(&self) -> String {
        let b = self.soll;
        [b.x, b.z, b.weit, b.dreh, b.neig].map(|x| format!("{x:.3}")).join(" ")
    }
    pub fn erinnere(&mut self, zeile: &str) {
        let z: Vec<f32> = zeile.split(' ').filter_map(|x| x.parse().ok()).filter(|x: &f32| x.is_finite()).collect();
        if let [x, y, weit, dreh, neig] = z[..] {
            // How far one may go is up to the land, see `zeige`.
            self.soll = Blick { x, z: y, weit: weit.max(5.), dreh, neig: neig.clamp(0.2, 1.35) };
        }
    }
    /// From up on the tower at this place, far out to that one. The eye stands at its rail, so that no post is before it.
    pub fn ausblick(&mut self, land: &regeln::Land, von: Ort, nach: Ort) {
        use std::f32::consts::{PI, TAU};
        const WEIT: f32 = 85.;
        const RAND: f32 = 3.5;
        const HOCH: f32 = 11.;
        let (x, z) = (nach[0] - von[0], nach[1] - von[1]);
        let l = x.hypot(z).max(1.);
        let hin = [von[0] + x / l * (WEIT + RAND), von[1] + z / l * (WEIT + RAND)];
        self.springe(hin[0], hin[1]);
        let hoch = land.y(von).max(0.) + HOCH - land.y(hin).max(0.);
        (self.soll.weit, self.soll.neig) = (WEIT, (hoch / WEIT).clamp(0.09, 0.5).asin());
        self.soll.dreh += ((-x).atan2(-z) - self.soll.dreh + PI).rem_euclid(TAU) - PI;
    }
    /// The whole castle, seen from before its gate.
    pub fn heim(&mut self, burg: Ort, dreh: f32) {
        self.springe(burg[0], burg[1]);
        (self.soll.weit, self.soll.neig) = (46., 0.6);
        self.vor(dreh);
    }
    /// Before a door, a little from the side, by the shorter turn.
    fn vor(&mut self, dreh: f32) {
        use std::f32::consts::{PI, TAU};
        self.soll.dreh += (dreh + 0.45 - self.soll.dreh + PI).rem_euclid(TAU) - PI;
    }
    pub fn zoomen(&mut self, f: f32, unter: Option<Vector3>) {
        let alt = self.soll.weit;
        self.soll.weit = (alt * f).clamp(5., weitest(self.halb));
        // Towards the place under the mouse.
        if let Some(p) = unter {
            let k = 1. - self.soll.weit / alt;
            self.soll.x += (p.x - self.soll.x) * k;
            self.soll.z += (p.z - self.soll.z) * k;
        }
        // Close to the ground one looks at the people, from afar at the map.
        let t = ((self.soll.weit / 5.).ln() / 24f32.ln()).clamp(0., 1.);
        let ziel = 0.32 + 0.62 * t;
        self.soll.neig += (ziel - self.soll.neig) * (1. - 0.82f32.powf(f.ln().abs() / 0.13));
    }
    fn schiebe(&mut self, dx: f32, dy: f32) {
        self.bei = None;
        let k = self.soll.weit * GRIFF;
        let (s, c) = self.soll.dreh.sin_cos();
        let dy = dy / self.soll.neig.sin().max(0.45);
        self.soll.x -= (dx * c + dy * s) * k;
        self.soll.z -= (-dx * s + dy * c) * k;
    }
    /// The hand is on the picture: it goes along at once. On its way somewhere else it does not jump the rest.
    fn fuehre(&mut self) {
        let (i, s) = (self.ist, self.soll);
        if self.gefuehrt <= 0. && (i.x - s.x).hypot(i.z - s.z) < 0.02 * s.weit && (i.weit / s.weit - 1.).abs() < 0.02 {
            self.folgt = FEST;
        }
        (self.gefuehrt, self.flug) = (0.12, 0.);
    }
    fn drehe(&mut self, w: Vector2) {
        self.soll.dreh -= w.x * 0.0055;
        self.soll.neig = (self.soll.neig + w.y * 0.004).clamp(0.2, 1.35);
    }
    pub fn ereignis(&mut self, e: &Gd<InputEvent>, unter: Option<Vector3>, malt: bool) {
        let fenster = 900. / self.knoten.get_viewport().map_or(900., |v| v.get_visible_rect().size.y);
        if let Ok(m) = e.clone().try_cast::<InputEventMouseMotion>() {
            let mut w = m.get_relative() * fenster;
            let maske = m.get_button_mask();
            let rechts = maske.is_set(MouseButtonMask::RIGHT);
            // The wheel button moves the map even with a house in the hand.
            let links = maske.is_set(MouseButtonMask::LEFT) && !malt || maske.is_set(MouseButtonMask::MIDDLE);
            if (rechts || links) && !self.zieht {
                self.gezogen += w;
                self.zieht = self.gezogen.length() > 5.;
                // The first bit counts as well, or the ground would lag behind the hand by it.
                w = self.gezogen;
            }
            if self.zieht && (rechts || links) {
                self.fuehre();
                if rechts { self.drehe(w) } else { self.schiebe(w.x, w.y) }
            }
        } else if let Ok(b) = e.clone().try_cast::<InputEventMouseButton>() {
            // One notch is 1. A Mac counts them up when the wheel spins fast, and down to a hair for a smooth one.
            let f = Some(b.get_factor()).filter(|f| *f > 0.).map_or(1., |f| f.clamp(0.02, 3.));
            match b.get_button_index() {
                MouseButton::WHEEL_UP if b.is_pressed() => self.rolle(-0.13 * f, unter),
                MouseButton::WHEEL_DOWN if b.is_pressed() => self.rolle(0.13 * f, unter),
                MouseButton::LEFT | MouseButton::RIGHT | MouseButton::MIDDLE if b.is_pressed() => {
                    self.gezogen = Vector2::ZERO;
                    self.zieht = false;
                }
                _ => {}
            }
        } else if let Ok(g) = e.clone().try_cast::<InputEventPanGesture>() {
            // Two fingers. Godot says it in points of the screen, whatever the window makes of them, and the other way round: what the system calls natural stays natural.
            let punkt = DisplayServer::singleton().screen_get_max_scale() / self.knoten.get_window().map_or(1., |f| f.get_content_scale_factor()).max(0.1);
            let w = -g.get_delta() * punkt * fenster;
            self.fuehre();
            if g.is_alt_pressed() {
                self.drehe(w);
            } else if self.wischt_nah != g.is_command_or_control_pressed() {
                self.zoomen((-w.y * 0.005).exp(), unter);
            } else {
                self.schiebe(w.x, w.y);
            }
        } else if let Ok(g) = e.clone().try_cast::<InputEventMagnifyGesture>() {
            self.fuehre();
            self.zoomen(1. / g.get_factor().clamp(0.2, 5.), unter);
        }
    }
    fn rolle(&mut self, wie: f32, unter: Option<Vector3>) {
        self.flug = 0.;
        self.zoomen(wie.exp(), unter);
    }
    pub fn zeige(&mut self, welt: &Welt, dt: f32, maus: Option<Vector2>, dach: impl Fn(Ort) -> f32, hindernis: impl Fn(Ort) -> f32) {
        self.schwinge(dt);
        // The edge of the picture pushes.
        if let Some(m) = maus {
            let g = self.knoten.get_viewport().unwrap().get_visible_rect().size;
            let rand = |a: f32, l: f32| {
                if a < 3. {
                    1.
                } else if a > l - 4. {
                    -1.
                } else {
                    0.
                }
            };
            let (dx, dy) = (rand(m.x, g.x), rand(m.y, g.y));
            if (dx != 0. || dy != 0.) && m.x >= 0. && m.y >= 0. && m.x <= g.x && m.y <= g.y {
                self.schiebe(dx * 775. * dt, dy * 775. * dt);
            }
        }
        let halb = welt.land.n() as f32 / 2.;
        if halb != self.halb {
            self.halb = halb;
            self.knoten.set_far(sicht(halb));
        }
        self.soll.weit = self.soll.weit.min(weitest(halb));
        [self.soll.x, self.soll.z] = welt.land.raster.klemme([self.soll.x, self.soll.z], 16.);
        self.flug = (self.flug - dt).max(0.);
        self.gefuehrt -= dt;
        self.folgt += (if self.gefuehrt > 0. { FEST } else { GELASSEN } - self.folgt) * (1. - (-12. * dt).exp());
        let t = 1. - (-if self.flug > 0. { 1.1 + (4. - self.flug) * 0.5 } else { self.folgt.min(reise(&self.ist, &self.soll)) } * dt).exp();
        let m = |a: f32, b: f32| a + (b - a) * t;
        let (i, s) = (self.ist, self.soll);
        self.ist = Blick { x: m(i.x, s.x), z: m(i.z, s.z), weit: m(i.weit, s.weit), dreh: m(i.dreh, s.dreh), neig: m(i.neig, s.neig) };
        let wer = welt.leute.iter().filter(|w| s.weit < 16. && w.hoch > 0.2 && w.drin.is_none() && (w.ort[0] - s.x).hypot(w.ort[1] - s.z) < 0.9);
        let gang = wer.map(|w| (welt.gang_y(w.ort) - welt.land.y(w.ort).max(0.)) * w.hoch).fold(0f32, f32::max);
        let oben = self.fuesse.take().map_or(gang, |y| (y - welt.land.y([s.x, s.z]).max(0.)).max(0.));
        let oben = self.hoch.unwrap_or(oben);
        self.oben += (oben - self.oben) * (1. - (-6. * dt).exp());
        // Over the roofs, never through them.
        let ort = self.ort(welt);
        // Near an open workshop the line of sight can pass under the eaves.
        let nah = self.ist.weit < 10.;
        let ziel = self.ziel(welt);
        let offen = welt.bauten.iter().find(|b| nah && self.ist.neig < 0.36 && b.art.werkplatz().is_some() && b.drin([ziel.x, ziel.z], 0.));
        let rand = if nah { 0.3 } else { 2.2 };
        if dt > 0. {
            let v = (ort - self.vorher) / dt;
            // A leap to another place is no movement.
            let v = if v.length() > 260. { Vector3::ZERO } else { v.limit_length(Some(30.)) };
            self.eilt += (v - self.eilt) * (1. - (-8. * dt).exp());
        }
        self.vorher = ort;
        // Beyond the map the hills rise steeply: the eye stays above them too.
        let berg = |p: Vector3| if welt.land.raster.zum_rand([p.x, p.z]) < 2. { landschaft::draussen(&welt.land, p.x, p.z) + 3. } else { 0. };
        let hoch_ueber = |ort: Vector3| {
            (0..9)
                .map(|k| if k == 0 { ort } else { ort + Vector3::new((k as f32 * 0.785).sin(), 0., (k as f32 * 0.785).cos()) * rand })
                .map(|p| hindernis([p.x, p.z]).max(berg(p)))
                .fold(0., f32::max)
        };
        // And high enough to see the spot one looks at.
        let frei = |ort: Vector3, ziel: Vector3| {
            (2..15).map(|k| k as f32 / 20.).fold(0f32, |h, t| {
                let p = ort.lerp(ziel, t);
                if offen.is_some_and(|b| b.drin([p.x, p.z], 0.4)) {
                    return h;
                }
                let d = dach([p.x, p.z]).max(berg(p));
                if d > 0. { h.max((d + 0.2 - p.y) / (1. - t)) } else { h }
            })
        };
        // Close by the spot counts, from further off the calm of the picture: who is hidden there shows as an outline.
        let steil = 1.1 - 0.4 * ((self.ist.weit - 10.) / 14.).clamp(0., 1.);
        // Roofs begin at an edge: whoever moves climbs before it is reached.
        let fehlt = if self.unterdach {
            0.
        } else {
            [0., 0.22, 0.45].into_iter().filter(|&s| s == 0. || self.eilt.length() > 0.6).fold(0f32, |h, s| {
                let weiter = Vector3::new(self.eilt.x, 0., self.eilt.z) * s;
                h.max(hoch_ueber(ort + weiter) + 0.9 - ort.y).max(frei(ort + weiter, ziel + weiter).min(self.ist.weit * steil))
            })
        };
        // A spring without a swing: it starts gently, and sinks slower than it climbs.
        let w = if fehlt > self.hebt { 9. } else { 4. };
        let (x, e) = (self.hebt - fehlt, (-w * dt).exp());
        let u = (self.steigt + w * x) * dt;
        self.steigt = (self.steigt - w * u) * e;
        self.hebt = (fehlt + (x + u) * e).max(0.);
        self.stelle(welt);
    }
    fn ort(&self, welt: &Welt) -> Vector3 {
        let b = self.ist;
        let r = Vector3::new(b.dreh.sin() * b.neig.cos(), b.neig.sin(), b.dreh.cos() * b.neig.cos());
        self.ziel(welt) + r * b.weit
    }
    fn ziel(&self, welt: &Welt) -> Vector3 {
        Vector3::new(self.ist.x, welt.land.y([self.ist.x, self.ist.z]).max(0.) + 0.9 + self.oben, self.ist.z)
    }
    pub fn stelle(&mut self, welt: &Welt) {
        let mut ort = self.ort(welt);
        ort.y = ort.y.max(welt.land.y([ort.x, ort.z]).max(0.) + 1.2) + self.hebt;
        let ziel = self.ziel(welt);
        self.knoten.look_at_from_position(ort, ziel);
        if self.beben != [[0.; 2]; 2] {
            self.knoten.rotate_object_local(Vector3::RIGHT, self.beben[0][0]);
            self.knoten.rotate_object_local(Vector3::BACK, self.beben[1][0]);
        }
        // Far things soften, as in a model village.
        let weit = ort.distance_to(ziel);
        let (ab, lang) = (weit * 1.75 + 5., weit * 3.4 + 12.);
        // Looked at from above, even the upper rim of the picture lies too near to soften by half a pixel: then nobody has to work it out.
        let rand = (self.knoten.get_fov() * 0.5).to_radians().tan();
        let r = self.knoten.get_global_basis().col_c();
        let (sinkt, quer) = (r.y, r.x.hypot(r.z));
        let an = sinkt <= rand * quer || ort.y / (sinkt - rand * quer) > ab + 0.14 * lang;
        // The lowest row in which the ground may lie that far off, even where it falls away.
        let hoch = (sinkt - (ort.y + 6.) / ab) / (rand * quer).max(0.01);
        // In front of it the roofs that stand between the eye and what it looks at. The lowest ray of the picture meets their ridges first.
        let vorn = weit * 0.55;
        let first = (ort.y - welt.land.y([ort.x, ort.z]).max(0.) - 13.).max(0.) / (sinkt + rand * quer).max(0.01);
        let (vorn, unten) = if first < vorn * 0.9 { (vorn, 1.) } else { (0., 0.) };
        let anteil = if an { (0.5 - 0.5 * hoch).clamp(0., 1.) } else { 0. };
        let weite =
            (an || vorn > 0.).then(|| landschaft::linse::Weite { ab, bis: ab + lang, vorn, anteil: anteil.max(unten), nah: self.knoten.get_near(), fern: self.knoten.get_far() });
        landschaft::linse::stelle(weite.filter(|_| self.knoten.get_attributes().is_none()));
    }
    /// Where the mouse touches the ground.
    pub fn boden(&self, welt: &Welt, maus: Vector2) -> Option<Vector3> {
        let (a, r) = (self.knoten.project_ray_origin(maus), self.knoten.project_ray_normal(maus));
        let ueber = |t: f32| {
            let p = a + r * t;
            p.y - welt.land.y([p.x, p.z]).max(0.)
        };
        let (mut t, mut vorher) = (0., 0.);
        while t < self.knoten.get_far() {
            let h = ueber(t);
            if h <= 0. {
                let (mut u, mut o) = (vorher, t);
                for _ in 0..14 {
                    let m = (u + o) / 2.;
                    if ueber(m) > 0. { u = m } else { o = m }
                }
                return Some(a + r * o);
            }
            vorher = t;
            // High above it no hill rises that fast.
            t += (h * 0.6).clamp(0.4, (h * 0.25).max(2.));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// From end to end of a wide land takes a breath, in one's own village nobody waits.
    #[test]
    fn eine_reise_dauert_und_ein_schritt_nicht() {
        let dauer = |fern: f32, weit: f32| {
            let soll = Blick { x: fern, z: 0., weit, dreh: 0., neig: 0.7 };
            let (mut ist, mut t) = (Blick { x: 0., ..soll }, 0f32);
            while soll.x - ist.x > 2. {
                ist.x += (soll.x - ist.x) * (1. - (-GELASSEN.min(reise(&ist, &soll)) / 60.).exp());
                t += 1. / 60.;
            }
            t
        };
        assert!((1.2..3.).contains(&dauer(1000., 40.)), "{}", dauer(1000., 40.));
        assert!(dauer(60., 40.) < 0.4);
    }
}
