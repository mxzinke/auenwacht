//! The hoop some children own: it rolls beside them when they run, hangs from the hand when they walk, and leans by them when they sit.
use godot::classes::{CylinderMesh, MeshInstance3D, Node3D, StandardMaterial3D, TorusMesh};
use godot::prelude::*;
use regeln::leute::Fuhre;
use regeln::{Haltung, Mensch, Wer};

const RADIUS: f32 = 0.235;

pub struct Reif {
    ring: Gd<MeshInstance3D>,
    stock: Gd<MeshInstance3D>,
    /// 1 while it runs on the ground, 0 while it hangs from the hand.
    rollt: f32,
    dreh: f32,
}
/// Whether this child has one along just now.
pub fn hat(m: &Mensch, haende_voll: bool) -> bool {
    use Haltung::*;
    m.wer == Wer::Kind
        && m.id % 3 == 0
        && !haende_voll
        && m.zuflucht().is_none()
        && m.tot().is_none()
        && m.hand.is_none()
        && !m.gefasst
        && m.traegt().is_none()
        && m.festlast().is_none()
        && m.fuhre == Fuhre::Hand
        && m.hoch <= 0.
        && !matches!(m.haltung, Liegen | Nickerchen | Umarmen | Essen | Trauern | Tanzen | Abschlagen | Hinfallen | Aufrappeln | Heben | Ablegen)
}
impl Reif {
    pub fn neu(knoten: &mut Gd<Node3D>) -> Reif {
        let mut stoff = StandardMaterial3D::new_gd();
        stoff.set_albedo(Color::from_rgb(0.42, 0.27, 0.13));
        stoff.set_roughness(0.72);
        let mut form = TorusMesh::new_gd();
        form.set_inner_radius(RADIUS - 0.028);
        form.set_outer_radius(RADIUS);
        form.set_rings(40);
        form.set_ring_segments(7);
        let mut stab = CylinderMesh::new_gd();
        stab.set_top_radius(0.006);
        stab.set_bottom_radius(0.008);
        stab.set_height(1.);
        stab.set_radial_segments(6);
        stab.set_rings(0);
        let mut ding = |form: &Gd<godot::classes::Mesh>, weit: f32| {
            let mut o = MeshInstance3D::new_alloc();
            o.set_mesh(form);
            o.set_material_override(&stoff);
            crate::lampen::bescheint(&mut o);
            o.set_visibility_range_end(weit);
            knoten.add_child(&o);
            o
        };
        Reif { ring: ding(&form.upcast(), 70.), stock: ding(&stab.upcast(), 40.), rollt: 0., dreh: 0. }
    }
    /// Release both pieces in world space. They no longer follow the running child.
    pub fn fallen_lassen(self, welt: &regeln::Welt) {
        use godot::classes::tween::{EaseType, TransitionType};
        for (mut teil, winkel, hoehe) in [(self.ring, 0., 0.024), (self.stock, std::f32::consts::FRAC_PI_2, 0.012)] {
            let stand = teil.get_global_transform();
            teil.set_as_top_level(true);
            teil.set_global_transform(stand);
            let mut ziel = stand.origin;
            ziel.y = welt.boden_hoehe([ziel.x, ziel.z]) + hoehe;
            let mut dreh = teil.get_rotation();
            dreh.x = 0.;
            dreh.z = winkel;
            let mut t = teil.create_tween();
            t.tween_property(&teil, "position", &ziel.to_variant(), 0.38).set_trans(TransitionType::QUAD).set_ease(EaseType::IN);
            t.parallel().tween_property(&teil, "rotation", &dreh.to_variant(), 0.38);
            t.tween_interval(5.);
            t.tween_callback(&teil.callable("queue_free"));
        }
    }
    pub fn weg(mut self) {
        self.ring.queue_free();
        self.stock.queue_free();
    }
    /// `hand` is the right hand and everything is in the figure's own space, where +Z is ahead and the right is at -X.
    pub fn stelle(&mut self, hand: Vector3, m: &Mensch, dt: f32) {
        let rennt = m.haltung == Haltung::Rennen && m.tempo > 0.05;
        self.rollt = (self.rollt + if rennt { dt * 3.2 } else { -dt * 2.4 }).clamp(0., 1.);
        if rennt {
            self.dreh = (self.dreh + m.tempo.max(1.) * dt / RADIUS) % std::f32::consts::TAU;
        }
        let q = self.rollt * self.rollt * (3. - 2. * self.rollt);
        // It wobbles a little as it runs.
        let wackelt = 0.07 * (self.dreh * 0.5).sin();
        let laeuft = Vector3::new(-0.3 + 0.03 * (self.dreh * 0.5).cos(), RADIUS, 0.42);
        let sitzt = matches!(m.haltung, Haltung::Sitzen | Haltung::Hinsetzen);
        let (haengt, neigt) = if sitzt { (Vector3::new(-0.36, RADIUS - 0.03 - m_hub(m), 0.05), 0.24) } else { (hand + Vector3::new(-0.02, -(RADIUS - 0.02), 0.), 0.05) };
        let ort = haengt.lerp(laeuft, q);
        // The torus lies flat: up on its edge, then along with the way.
        let steht = Basis::from_axis_angle(Vector3::BACK, std::f32::consts::FRAC_PI_2 + neigt * (1. - q) + wackelt * q);
        self.ring.set_transform(Transform3D::new(steht * Basis::from_axis_angle(Vector3::UP, -self.dreh), ort));
        // The stick reaches from the hand to the back of the hoop; when it does not run they are held together.
        let (von, bis) = if sitzt {
            (Vector3::new(-0.42, 0.012 - m_hub(m), -0.1), Vector3::new(-0.36, 0.012 - m_hub(m), 0.24))
        } else {
            (hand, (hand + Vector3::new(-0.03, -0.32, 0.03)).lerp(laeuft + Vector3::new(0.012, 0.14, -0.2), q))
        };
        let strecke = bis - von;
        let lang = strecke.length().max(0.05);
        let y = strecke / lang;
        let x = y.cross(Vector3::BACK).try_normalized().unwrap_or(Vector3::RIGHT);
        let b = Basis::from_cols(x, y * lang, x.cross(y));
        self.stock.set_transform(Transform3D::new(b, (von + bis) * 0.5));
    }
}
/// Sitting children are lifted onto the bench.
fn m_hub(m: &Mensch) -> f32 {
    if matches!(m.haltung, Haltung::Hinsetzen | Haltung::Sitzen) { 0.18 } else { 0. }
}

#[test]
fn auf_der_flucht_bleibt_der_reifen_liegen() {
    use regeln::leute::{Tun, Wirkung};
    let mut w = regeln::Welt::neu(1);
    let m = &mut w.leute[0];
    m.id = 27;
    m.wer = Wer::Kind;
    m.haltung = Haltung::Rennen;
    m.neuer_plan([Tun::Renn([2., 7.])].into());
    assert!(hat(m, false));
    m.einplanen([Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Rein(53))]);
    assert!(!hat(m, false));
}
