//! Heads turn to whoever one talks to, and now and then after somebody who passes.
use super::*;
use godot::builtin::Vector3Axis;
use godot::classes::LookAtModifier3D;
use godot::classes::skeleton_modifier_3d::BoneAxis;

/// Further off nobody can tell where they look.
const NAH: f32 = 17.;

#[derive(Default)]
pub struct Blicke {
    koepfe: HashMap<u32, Kopf>,
}
struct Kopf {
    dreher: Gd<LookAtModifier3D>,
    ziel: Gd<Node3D>,
    gestell: InstanceId,
    stark: f32,
    ort: Vector3,
    /// Who was looked at last, and how much of the nod to them is still to come.
    wen: u32,
    nickt: f32,
}
/// Down and up again takes so long.
const NICKEN: f32 = 0.75;
/// Eyes above the ground.
fn augen(m: &Mensch) -> f32 {
    let hoch = match m.wer {
        Wer::Mann => 1.6,
        Wer::Frau => 1.47,
        Wer::Kind => 1.04,
    };
    if matches!(m.haltung, Haltung::Sitzen | Haltung::Jaeten) { hoch * 0.68 } else { hoch }
}
fn spricht(m: &Mensch, f: &Figur) -> bool {
    f.clip.contains("_sitzen_reden") || matches!(m.haltung, Haltung::Reden | Haltung::Lachen | Haltung::Kaufen | Haltung::Verkaufen | Haltung::Winken | Haltung::Anstossen)
}
/// How far to the side and behind somebody still turns the head: on a bench the neighbour sits beside one.
fn seitwaerts(m: &Mensch) -> f32 {
    if m.haltung == Haltung::Sitzen { -0.25 } else { 0.25 }
}
/// Mug or spoon on the way to the mouth and back: the head keeps still until then, or it goes past the lips.
fn am_mund(f: &Figur) -> bool {
    (f.clip.ends_with("_trinken") || f.clip.contains("_essen")) && {
        let u = f.seit / f.spieler.get_current_animation_length().max(0.1) as f32;
        (0.08..0.8).contains(&u.fract())
    }
}
/// How much of n lies before m, from -1 to 1.
fn vor(m: &Mensch, d: Vector3) -> f32 {
    let (s, c) = m.blick.sin_cos();
    (d.x * s + d.z * c) / (d.x * d.x + d.z * d.z).sqrt().max(0.01)
}
fn frei(m: &Mensch, f: &Figur) -> bool {
    m.tot().is_none()
        && m.gegner.is_none()
        && m.drin.is_none()
        && (spricht(m, f) || matches!(m.haltung, Haltung::Staunen | Haltung::Stehen | Haltung::Gehen | Haltung::Sitzen | Haltung::Trinken | Haltung::Essen | Haltung::Fegen))
}
impl Blicke {
    pub(super) fn zeige(&mut self, welt: &Welt, figuren: &HashMap<u32, Figur>, auge: Vector3, dt: f32) {
        // Whoever looks out from a tower is not where the rules have him.
        let nah = |f: &Figur| f.sichtbar && f.ausguck.is_none() && f.jetzt.distance_to(auge) < NAH;
        self.koepfe.retain(|id, k| {
            let da = k.dreher.is_instance_valid() && figuren.get(id).is_some_and(|f| f.gestell.instance_id() == k.gestell && nah(f));
            if !da && k.dreher.is_instance_valid() {
                k.dreher.queue_free();
            }
            da
        });
        let hier: Vec<(&Mensch, &Figur)> = welt.leute.iter().filter_map(|m| figuren.get(&m.id).filter(|f| nah(f)).map(|f| (m, f))).collect();
        let regnet = welt.regnet();
        for (m, f) in &hier {
            // Everybody has a rhythm of their own.
            let takt = welt.zeit * 0.24 + m.id as f64 * 0.37;
            let schaut_um = (takt.floor() as i64 * 7919 + m.id as i64 * 104729).rem_euclid(100) < 45;
            let redet = spricht(m, f);
            let wen = frei(m, f)
                .then(|| {
                    let wert = |(n, g): &&(&Mensch, &Figur)| {
                        let d = g.jetzt - f.jetzt;
                        let l = (d.x * d.x + d.z * d.z).sqrt();
                        let vorn = vor(m, d);
                        // Whoever is spoken to looks at the one who speaks, the rest of the time only now and then.
                        let sagt = l < 2.8 && spricht(n, g) && vor(n, -d) > seitwaerts(n);
                        let gut = (redet || schaut_um || sagt && m.haltung != Haltung::Gehen)
                            && n.id != m.id
                            && n.tot().is_none()
                            && (0.45..3.4).contains(&l)
                            && vorn > seitwaerts(m)
                            && d.y.abs() < 1.2;
                        // The one who answers comes before the one who happens to stand nearer.
                        gut.then_some(l - vorn - if sagt { 1.2 } else { 0. })
                    };
                    hier.iter().filter_map(|x| wert(&x).map(|w| (w, x))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
                })
                .flatten();
            // Caught in the rain without a hood: chin on the chest, eyes on the ground ahead.
            let duckt = regnet && wen.is_none() && m.haltung == Haltung::Gehen && m.drin.is_none() && m.tot().is_none() && !f.tracht.regen && !f.tracht.winter;
            let vor = f.jetzt + Vector3::new(m.blick.sin(), 0., m.blick.cos()) * 1.5 + Vector3::UP * augen(m);
            if wen.is_none() && !duckt && !self.koepfe.contains_key(&m.id) {
                continue;
            }
            let k = self.koepfe.entry(m.id).or_insert_with(|| {
                let mut dreher = LookAtModifier3D::new_alloc();
                f.gestell.clone().add_child(&dreher);
                dreher.set_bone_name(&format!("{}_head", sorte(m)));
                dreher.set_forward_axis(BoneAxis::PLUS_Z);
                dreher.set_primary_rotation_axis(Vector3Axis::Y);
                dreher.set_use_angle_limitation(true);
                dreher.set_primary_limit_angle(2.2);
                dreher.set_secondary_limit_angle(0.8);
                let mut ziel = Node3D::new_alloc();
                ziel.set_name("Ziel");
                ziel.set_as_top_level(true);
                dreher.add_child(&ziel);
                dreher.set_target_node("Ziel");
                dreher.set_influence(0.);
                Kopf { dreher, ziel, gestell: f.gestell.instance_id(), stark: 0., ort: vor, wen: 0, nickt: 0. }
            });
            if let Some((n, g)) = wen {
                // Neighbours who meet on the way nod to each other, once. Children stare.
                if k.wen != n.id
                    && k.stark < 0.3
                    && m.wer != Wer::Kind
                    && n.wer != Wer::Kind
                    && (m.haltung == Haltung::Gehen || n.haltung == Haltung::Gehen)
                    && !redet
                    && (m.id + n.id) % 3 != 0
                {
                    // Not before the head has come round.
                    k.nickt = NICKEN + 0.35;
                }
                k.wen = n.id;
                let soll = g.jetzt + Vector3::UP * augen(n);
                k.ort = if k.stark < 0.02 { soll } else { k.ort + (soll - k.ort) * (1. - (-6. * dt).exp()) };
            }
            if duckt {
                let soll = vor - Vector3::UP * 1.15;
                k.ort = if k.stark < 0.02 { soll } else { k.ort + (soll - k.ort) * (1. - (-6. * dt).exp()) };
            }
            let soll = if duckt {
                0.75
            } else if wen.is_none() || am_mund(f) {
                0.
            } else if redet {
                0.8
            } else {
                0.62
            };
            k.stark += (soll - k.stark) * (1. - (-3.6 * dt).exp());
            k.dreher.set_active(k.stark > 0.01);
            k.dreher.set_influence(k.stark);
            k.nickt = (k.nickt - dt).max(0.);
            let tief = (k.nickt / NICKEN * std::f32::consts::PI).sin().max(0.) * (k.nickt < NICKEN) as u8 as f32;
            let weit = Vector3::new(k.ort.x - f.jetzt.x, 0., k.ort.z - f.jetzt.z).length();
            k.ziel.set_global_position(k.ort - Vector3::UP * (0.34 * weit * tief));
        }
    }
}
