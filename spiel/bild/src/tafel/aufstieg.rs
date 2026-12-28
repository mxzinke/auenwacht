//! The village gets a new name: for a few breaths that is the only thing on the table.
use super::*;

/// How long it hangs, and how long it takes to come and to go.
const STEHT: f32 = 8.;
const KOMMT: f32 = 0.45;
const GEHT: f32 = 0.7;

/// The board in the upper third, and for how long it has hung there.
pub struct Aufstieg {
    knoten: Gd<Control>,
    schild: Gd<Control>,
    strahlen: Gd<Control>,
    uhr: f32,
}
impl Tafel {
    /// Shown as soon as no sheet lies over the village.
    pub fn aufstieg(&mut self, r: regeln::wunsch::Rang) {
        self.steigt = Some(r);
    }
    /// Old coat of arms, new coat of arms, the name, and which houses one may build from now on.
    fn haenge_auf(&mut self, welt: &Welt, r: regeln::wunsch::Rang) {
        self.aufstieg_weg();
        let w = self.werk.clone();
        let mut knoten = ganzflaeche(&mut self.wurzel);
        knoten.set_mouse_filter(MouseFilter::IGNORE);
        let mut rahmen = w.rahmen("schild", 24.);
        let mut s = w.stapel(10);
        let mut z = w.zeile(26);
        z.set_alignment(box_container::AlignmentMode::CENTER);
        let wappen = |r: regeln::wunsch::Rang| bild("rang", &schluessel(r.name()));
        let mitte = |k: &mut Gd<TextureRect>| k.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        if let Some(&alt) = (r as usize).checked_sub(1).and_then(|i| regeln::wunsch::Rang::ALLE.get(i)) {
            let mut k = w.bild(wappen(alt), 70., "");
            k.set_modulate(Color::from_rgba(0.8, 0.8, 0.85, 0.75));
            mitte(&mut k);
            z.add_child(&k);
            z.add_child(&w.text("→", 34, true));
        }
        let mut k = w.bild(wappen(r), 150., "");
        mitte(&mut k);
        z.add_child(&k);
        let mut t = w.stapel(2);
        t.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        t.add_child(&w.text(welt.ortsname(), 22, true));
        t.add_child(&w.titel(r.name(), 50, true));
        z.add_child(&t);
        s.add_child(&z);
        let neu: Vec<Art> = REIHE.into_iter().chain(Art::BURG).filter(|a| a.ab() == r && (welt.baustufe().is_none() || a.burgteil())).collect();
        if !neu.is_empty() {
            let mut z = w.zeile(12);
            z.set_alignment(box_container::AlignmentMode::CENTER);
            for a in neu.into_iter().take(8) {
                z.add_child(&w.bild(baubild(a), 58., ""));
            }
            s.add_child(&z);
        }
        rahmen.add_child(&s);
        stumm(&rahmen.clone().upcast());
        let strahlen = strahlenkranz();
        knoten.add_child(&strahlen);
        knoten.add_child(&rahmen);
        self.aufstieg = Some(Aufstieg { knoten, schild: rahmen.upcast(), strahlen, uhr: 0. });
    }
    fn aufstieg_weg(&mut self) {
        if let Some(mut a) = self.aufstieg.take()
            && a.knoten.is_instance_valid()
        {
            a.knoten.queue_free();
        }
    }
    /// Every picture. It comes with a small swing and goes by itself, nobody has to click it away.
    pub(super) fn aufsteigen(&mut self, welt: &Welt, verdeckt: bool, dt: f32) {
        if !verdeckt && let Some(r) = self.steigt.take() {
            self.haenge_auf(welt, r);
        }
        let Some(a) = &mut self.aufstieg else { return };
        if a.knoten.is_instance_valid() {
            a.knoten.set_visible(!verdeckt);
        }
        if verdeckt {
            return;
        }
        a.uhr += dt;
        if a.uhr > STEHT || !a.knoten.is_instance_valid() {
            return self.aufstieg_weg();
        }
        let (g, k) = (self.wurzel.get_size(), a.schild.get_combined_minimum_size());
        let x = (a.uhr / KOMMT).min(1.);
        // Past its size and back.
        let mass = 1. + 0.16 * (x * std::f32::consts::PI).sin() - 0.45 * (1. - x).powi(2);
        let da = x.min(((STEHT - a.uhr) / GEHT).clamp(0., 1.));
        a.schild.set_size(k);
        a.schild.set_pivot_offset(k / 2.);
        a.schild.set_scale(Vector2::splat(mass));
        let mut oben = (g.y * 0.34 - k.y / 2.).max(self.oben + 56.);
        // Not over what Wendelin says to it.
        let rede = self.vogt.knoten.get_global_rect();
        if self.vogt.knoten.get_child_count() > 0 && rede.position.x < (g.x + k.x) / 2. + 12. {
            oben = oben.max(rede.end().y + 14.);
        }
        a.schild.set_position(Vector2::new((g.x - k.x) / 2., oben).round());
        a.strahlen.set_position(Vector2::new(g.x / 2., oben + k.y / 2.));
        a.strahlen.set_rotation(a.uhr * 0.12);
        a.strahlen.set_scale(Vector2::splat(k.x / 2. * (0.6 + 0.4 * x)));
        a.knoten.set_modulate(Color::from_rgba(1., 1., 1., da));
    }
}
/// Rays of gold behind the board, one unit wide, brightest where they start.
fn strahlenkranz() -> Gd<Control> {
    let mut c = Control::new_alloc();
    c.set_mouse_filter(MouseFilter::IGNORE);
    let n = 18;
    for i in 0..n {
        let w = i as f32 / n as f32 * std::f32::consts::TAU;
        let breit = if i % 2 == 0 { 0.1 } else { 0.055 };
        let weit = if i % 2 == 0 { 1.35 } else { 1.12 };
        let p = |w: f32, r: f32| Vector2::new(r * w.cos(), r * w.sin());
        let mut s = Polygon2D::new_alloc();
        s.set_polygon(&PackedVector2Array::from([Vector2::ZERO, p(w - breit, weit), p(w + breit, weit)]));
        let gold = |a: f32| Color::from_rgba(1., 0.83, 0.42, a);
        s.set_vertex_colors(&PackedColorArray::from([gold(0.75), gold(0.), gold(0.)]));
        c.add_child(&s);
    }
    c
}
