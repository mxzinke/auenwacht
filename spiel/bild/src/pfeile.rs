//! Arrows: in the air with a pale streak behind them, in the turf, in whoever they have hit, and pulled out at his feet.
use crate::formen::{richtung, sicht};
use crate::leute::Leute;
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::*;
use godot::prelude::*;
use regeln::kampf::{PFEILE, Pfeil};
use regeln::{Ort, SCHRITT, Welt};

/// From the nock to the point.
const LANG: f32 = 0.73;
/// How high the bow of the flight is against its length, for one that hits and one that comes down behind.
const BOGEN: [f32; 2] = [0.07, 0.1];
/// Flatter than this none sticks in the turf, or the grass swallows it.
const STEIL: f32 = 0.62;
/// So long is the streak, in metres.
const SCHWEIF: f32 = 2.2;

/// Where an arrow goes in that hits nobody, and whether that is water.
pub fn grund(welt: &Welt, o: Ort) -> (f32, bool) {
    let y = welt.land.y(o);
    let eis = y < 0. && welt.eisdicke(o) > 0.;
    (if y < 0. { 0. } else { y }, y < 0. && !eis || welt.land.im_bach(o))
}
pub struct Pfeile {
    alle: Gd<MultiMesh>,
    schweife: Gd<MultiMesh>,
}
fn schar(wurzel: &mut Gd<Node3D>, mesh: &Gd<Mesh>, zahl: usize, schatten: Wurf, bis: f32) -> Gd<MultiMesh> {
    let mut m = MultiMesh::new_gd();
    m.set_transform_format(multi_mesh::TransformFormat::TRANSFORM_3D);
    m.set_mesh(mesh);
    m.set_instance_count(zahl as i32);
    m.set_visible_instance_count(0);
    let mut k = MultiMeshInstance3D::new_alloc();
    k.set_multimesh(&m);
    k.set_cast_shadows_setting(schatten);
    // They are spread over the whole land, and how far it is to one box round all of them says nothing in a wide one.
    let bis = if landschaft::karte::ueberall().size.x > 300. { 0. } else { bis };
    // No higher than they fly: it is what the shadows are measured by.
    let ganz = landschaft::karte::ueberall();
    k.set_custom_aabb(Aabb::new(Vector3::new(ganz.position.x, -10., ganz.position.z), Vector3::new(ganz.size.x, 90., ganz.size.z)));
    sicht(&k, 0., bis);
    wurzel.add_child(&k);
    m
}
impl Pfeile {
    pub fn neu(wurzel: &mut Gd<Node3D>) -> Self {
        let mut stoff = ShaderMaterial::new_gd();
        stoff.set_shader(&load::<Shader>("res://shader/schweif.gdshader"));
        let mut streif = QuadMesh::new_gd();
        streif.set_material(&stoff);
        let leer = || BoxMesh::new_gd().upcast::<Mesh>();
        let pfeil = crate::haeuser::geraet("pfeil").map_or_else(leer, |m| m.upcast());
        Self { alle: schar(wurzel, &pfeil, PFEILE, Wurf::ON, 0.), schweife: schar(wurzel, &streif.upcast(), 32, Wurf::OFF, 0.) }
    }
    /// Without blood nobody stays down, and nobody walks off with an arrow in him.
    pub fn zeige(&mut self, welt: &Welt, leute: &Leute, anteil: f32, blut: bool) {
        let (mut n, mut fliegt) = (0, 0);
        for p in welt.pfeile.iter().rev().filter(|p| p.seit >= 0.).take(PFEILE) {
            let seit = p.seit + SCHRITT * anteil - p.flug;
            let lage = if seit < 0. {
                let t = flug(welt, leute, p, ((seit + p.flug) / p.flug.max(0.05)).clamp(0., 1.));
                if fliegt < self.schweife.get_instance_count() {
                    let lang = SCHWEIF.min(26. * (seit + p.flug));
                    self.schweife.set_instance_transform(fliegt, Transform3D::new(t.basis * Basis::from_scale(Vector3::new(1., 1., lang)), t.origin));
                    fliegt += 1;
                }
                Some(t)
            } else if p.im.is_none() || p.sitzt {
                let fest = if let Some(im) = p.im { im_leib(welt, leute, p, im).filter(|_| blut) } else { im_boden(welt, leute, p) };
                fest.map(|t| zittert(t, seit))
            } else {
                // Pulled out and dropped.
                let mut t = crate::fleck::liegt(welt, p.nach, p.von[0] * 7. + p.nach[1] * 3., 0.35);
                t.origin += t.basis * Vector3::new(0., 0.022, -LANG / 2.);
                Some(t)
            };
            if let Some(t) = lage {
                self.alle.set_instance_transform(n, t);
                n += 1;
            }
        }
        self.alle.set_visible_instance_count(n);
        self.schweife.set_visible_instance_count(fliegt);
    }
}
/// The point is here, and it flies that way.
fn spitze(p: Vector3, r: Vector3) -> Transform3D {
    let quer = richtung(Vector3::UP.cross(r), Vector3::RIGHT);
    Transform3D::new(Basis::from_cols(quer, r.cross(quer), r), p - r * LANG)
}
/// A flat bow, and the last of it leads to wherever he stands now.
fn flug(welt: &Welt, leute: &Leute, p: &Pfeil, t: f32) -> Transform3D {
    let hand = Vector3::new(p.von[0], welt.land.y(p.von) + p.hoch + 1.45, p.von[1]);
    let mann = leute.ort(p.ziel).filter(|_| p.sitzt).map(|o| o + Vector3::UP * 1.2);
    let b = mann.unwrap_or_else(|| Vector3::new(p.nach[0], grund(welt, p.nach).0 + if p.sitzt { 1.2 } else { 0. }, p.nach[1]));
    // It leaves the string an arm's length before him, not out of his back.
    let a = hand + (b - hand).limit_length(Some(LANG + 0.2));
    let hoch = BOGEN[!p.sitzt as usize] * a.distance_to(b);
    let ort = |t: f32| a.lerp(b, t) + Vector3::UP * (4. * hoch * t * (1. - t));
    spitze(ort(t), richtung(ort(t + 0.02) - ort(t - 0.02), Vector3::BACK))
}
fn im_boden(welt: &Welt, leute: &Leute, p: &Pfeil) -> Option<Transform3D> {
    // Water closes over it.
    if grund(welt, p.nach).1 {
        return None;
    }
    let t = flug(welt, leute, p, 1.);
    let mut r = t.basis.col_c();
    let punkt = t.origin + r * (LANG + 0.12);
    r.y = r.y.min(-STEIL * r.x.hypot(r.z));
    Some(spitze(punkt, richtung(r, Vector3::DOWN)))
}
/// It moves with the chest it has gone into.
fn im_leib(welt: &Welt, leute: &Leute, p: &Pfeil, im: f32) -> Option<Transform3D> {
    let (brust, hoch) = leute.brust(p.ziel)?;
    // No two in the same spot. On his back he has it in front of him, not under him.
    let streut = |k: f32| (p.von[0] * k + p.von[1] * 3.7 + p.flug * 31.).sin();
    let liegt = welt.wer(p.ziel).is_some_and(|m| m.tot().is_some_and(|t| t > 0.4));
    let w = (im + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    let w = if liegt { w.clamp(-0.7, 0.7) } else { w } + 0.16 * streut(5.3);
    let her = Vector3::new(w.sin(), 0.16 + 0.1 * streut(2.9), w.cos());
    Some(brust * spitze(Vector3::new(0.09 * streut(7.1), hoch + 0.03 + 0.07 * streut(4.1), 0.) + her * 0.05, -richtung(her, Vector3::BACK)))
}
/// The shaft shivers for a moment after it has gone in.
fn zittert(t: Transform3D, seit: f32) -> Transform3D {
    if seit > 0.6 {
        return t;
    }
    let punkt = t.origin + t.basis.col_c() * LANG;
    let dreh = Basis::from_axis_angle(Vector3::RIGHT, 0.09 * (-8. * seit).exp() * (62. * seit).sin());
    let b = t.basis * dreh;
    Transform3D::new(b, punkt - b.col_c() * LANG)
}
