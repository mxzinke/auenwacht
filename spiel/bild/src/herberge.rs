//! What the guests of the guest house leave outside: boots before the doors, a light in them, and their bedding over the rail.
use crate::formen::{Stoffe, netz, sicht};
use crate::haeuser::Haus;
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::*;
use godot::prelude::*;
use zimmerei::gasthof::{DECKEN, HOCH, KAMMERN, WAND, bettzeug, herzlicht, kammertuer, stiefel};

#[derive(Default)]
pub struct Herberge {
    /// For each chamber the boots before it and the light in its door, made for the first guest.
    kammern: Vec<[Gd<MeshInstance3D>; 2]>,
    /// The quilts, and how much of each hangs down.
    betten: Vec<(Gd<MeshInstance3D>, f32)>,
}
fn haengen(haus: &mut Gd<Node3D>, form: &Gd<ArrayMesh>, ort: Vector3, weit: f32) -> Gd<MeshInstance3D> {
    let mut m = MeshInstance3D::new_alloc();
    m.set_mesh(form);
    m.set_position(ort);
    m.set_instance_shader_parameter("fortschritt", &1f32.to_variant());
    sicht(&m, 0., weit);
    haus.add_child(&m);
    m
}
/// Boots stand before every chamber somebody sleeps in, and a candle shines through the heart in its door. On dry days the
/// bedding airs over the rail.
pub fn zeige(welt: &regeln::Welt, h: &mut Haus, stoffe: &Stoffe, dt: f32) {
    let schlaeft = [0, 1, 2, 3].map(|k| welt.in_kammer(k));
    if h.herberge.kammern.is_empty() && schlaeft.contains(&true) {
        let (form, herz) = (netz(&stiefel(), stoffe), netz(&herzlicht(), stoffe));
        for (k, x) in KAMMERN.into_iter().enumerate() {
            let mut m = haengen(&mut h.knoten, &form, Vector3::new(x + 0.42, HOCH + 0.01, WAND + 0.2), 70.);
            m.set_rotation(Vector3::UP * (x * 7.).sin() * 0.5);
            let [x, y, z] = kammertuer(k);
            let mut l = haengen(&mut h.knoten, &herz, Vector3::new(x, y, z + 0.07), 260.);
            l.set_cast_shadows_setting(Wurf::OFF);
            crate::schein::dazu(&l, 0.);
            h.herberge.kammern.push([m, l]);
        }
    }
    let licht = h.licht.max(0.);
    for (k, ([m, l], da)) in h.herberge.kammern.iter_mut().zip(schlaeft).enumerate() {
        m.set_visible(da);
        // It closes again while somebody comes out.
        let an = da && licht > 0.03 && h.tueren.get(&(k as u8 + 1)).is_none_or(|t| t.zu());
        if l.is_visible() != an {
            l.set_visible(an);
            crate::schein::neu(l);
        }
        l.set_instance_shader_parameter("licht", &(0.3 * licht).to_variant());
    }
    let draussen = welt.bettzeug();
    let frisch = h.herberge.betten.is_empty();
    if frisch && draussen > 0 {
        for k in 0..DECKEN {
            let (ort, form) = bettzeug(k);
            let m = haengen(&mut h.knoten, &netz(&form, stoffe), Vector3::from_array(ort), 130.);
            h.herberge.betten.push((m, (draussen == DECKEN) as u8 as f32));
        }
    }
    for (k, (m, aus)) in h.herberge.betten.iter_mut().enumerate() {
        let soll = (k < draussen) as u8 as f32;
        if *aus == soll && !frisch {
            continue;
        }
        // It slides over the rail, and is drawn in again the same way.
        *aus += (soll - *aus).clamp(-0.9 * dt, 0.9 * dt);
        m.set_visible(*aus > 0.);
        let t = *aus * *aus * (3. - 2. * *aus);
        m.set_scale(Vector3::new(1., t.max(0.02), 1.));
    }
}
