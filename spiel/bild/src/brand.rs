//! A roof on fire: flames that eat their way along it, black smoke, light on the houses around, and the soot that stays until the boards are on.
use crate::feuer::{Brennt, Feuer, Vorrat, flackern};
use crate::formen::{netz, richtung, sicht};
use crate::haeuser::{Haeuser, Qualm, qualme};
use godot::classes::*;
use godot::prelude::*;
use regeln::{Art, Bau, Welt};
use std::collections::HashMap;

/// Where it burns, in halves of the house along and across, in the order in which it spreads: up to the ridge, over it, along it.
/// The third number: how high. Highest in the middle, licking low along the rim.
const HERDE: [[f32; 3]; 8] =
    [[0.3, 0.22, 1.15], [0.14, 0.36, 0.8], [0.46, 0.1, 0.9], [0.12, 0.04, 1.2], [0.42, 0.42, 0.6], [0.3, -0.16, 0.95], [-0.06, 0.2, 0.65], [0.1, -0.34, 0.6]];
/// So long it smoulders after the last flame, in seconds.
const SCHWELT: f32 = 70.;

struct Brand {
    /// Hangs in the house, so it goes with it.
    knoten: Gd<Node3D>,
    herde: Vec<(Feuer, f32)>,
    rauch: Gd<GpuParticles3D>,
    schwaden: Gd<GpuParticles3D>,
    lampe: Gd<OmniLight3D>,
    mitte: Vector3,
    /// The hole in the roof and the boards over it, and how much had burnt when it went out.
    loch: Option<[Gd<MeshInstance3D>; 2]>,
    tief: f32,
    /// A large roof burns with larger flames.
    gross: f32,
    /// What is drawn right now: how much fire, how much soot.
    glut: f32,
    russ: f32,
    /// What the rules said last, and for how long it has been out.
    soll: f32,
    aus: f32,
}
pub struct Braende {
    alle: HashMap<u32, Brand>,
    vorrat: Vorrat,
    uhr: f32,
}
impl Braende {
    pub fn neu() -> Self {
        Self { alle: HashMap::new(), vorrat: Vorrat::neu(), uhr: 0. }
    }
    /// Where the buckets have to go.
    pub fn orte(&self) -> impl Iterator<Item = Vector3> {
        self.alle.values().filter(|x| x.glut > 0.02).map(|x| x.knoten.get_global_transform() * x.mitte)
    }
    /// Gives back where a bucket has just gone into the flames.
    pub fn zeige(&mut self, welt: &Welt, haeuser: &mut Haeuser, dt: f32) -> Vec<Vector3> {
        self.uhr += dt;
        let brennt = |b: &&Bau| b.brand() > 0. || b.schaden() > 0.;
        for b in welt.bauten.iter().filter(brennt) {
            if self.alle.get(&b.id).is_none_or(|x| !x.knoten.is_instance_valid())
                && let Some(mut x) = lege(&mut self.vorrat, b, haeuser)
            {
                // A roof that broke under the snow never burned: nothing glows there.
                if b.brand() <= 0. {
                    x.aus = SCHWELT;
                }
                self.alle.insert(b.id, x);
            }
        }
        let uhr = self.uhr;
        let mut zischt = vec![];
        self.alle.retain(|id, x| {
            let b = welt.bau(*id);
            if !x.knoten.is_instance_valid() {
                return false;
            }
            let (glut, schaden) = b.map_or((0., 0.), |b| (b.brand(), b.schaden()));
            if x.soll - glut > 0.1 {
                zischt.push(x.knoten.get_global_transform() * x.mitte);
            }
            x.soll = glut;
            // A bucket makes it duck, not vanish.
            x.glut += (glut - x.glut).clamp(-0.35 * dt, 0.25 * dt);
            x.aus = if glut > 0. { 0. } else { x.aus + dt };
            let soll = if glut > 0. || schaden > 0. { 0.9 + 3.6 * schaden.max(glut * 0.6) } else { 0. };
            // The rim glows on for a while.
            let glimmt = x.glut.max(0.5 * (1. - x.aus / SCHWELT)).clamp(0., 1.);
            let schwelt = schaden > 0. && x.aus < SCHWELT;
            let russ = x.russ + (soll - x.russ).clamp(-1.2 * dt, 1.2 * dt);
            if (russ - x.russ).abs() > 0.0005 || schwelt || x.glut > 0. {
                x.russ = russ;
                haeuser.russ(*id, x.mitte, russ, if schaden > 0. || x.glut > 0. { glimmt } else { 0. });
            }
            x.tief = x.tief.max(schaden);
            if let Some(l) = &mut x.loch {
                let zu = if schaden > 0. { 1. - schaden / x.tief } else { 0. };
                for (m, bis) in l.iter_mut().zip([if schaden > 0. { x.tief * 1.3 - 0.15 } else { 0. }, zu]) {
                    m.set_visible(bis > 0.05);
                    m.set_instance_shader_parameter("fortschritt", &bis.to_variant());
                }
            }
            for (k, (f, hoch)) in x.herde.iter_mut().enumerate() {
                // One place after the other catches, and each grows.
                let teil = (x.glut * 1.4 * HERDE.len() as f32 - k as f32).clamp(0., 1.);
                f.zeige(teil * (0.55 + 0.45 * x.glut), 0.);
                f.lohe.set_scale(Vector3::ONE * x.gross * *hoch * (0.75 + 1.05 * x.glut));
            }
            qualme(&mut x.rauch, x.glut > 0.03, true);
            qualme(&mut x.schwaden, x.glut <= 0.03 && schwelt, true);
            x.lampe.set_visible(x.glut > 0.02);
            x.lampe.set_param(light_3d::Param::ENERGY, 38. * x.glut.max(0.).sqrt() * flackern(uhr, *id as f32));
            let bleibt = glut > 0. || schaden > 0. || x.glut > 0. || x.russ > 0.;
            if !bleibt {
                x.knoten.queue_free();
            }
            bleibt
        });
        zischt
    }
}
fn lege(vorrat: &mut Vorrat, b: &Bau, haeuser: &Haeuser) -> Option<Brand> {
    let h = haeuser.alle.get(&b.id)?;
    let [breit, tief] = b.mass();
    // Down from above: where the roof is under these spots.
    let dach = |x: f32, z: f32| {
        let von = h.lage * Vector3::new(x, 30., z);
        let runter = richtung(h.lage.basis * Vector3::DOWN, Vector3::DOWN);
        h.trifft(von, runter, 1.).map(|t| Vector3::new(x, 30. - t, z))
    };
    // The baker's roof is over the table in front. What lies behind it is the oven, and that is brick.
    let ofen = b.art == Art::Backstube;
    let (seite, vorn) = (if b.saat % 2 == 0 { 1. } else { -1. }, if b.saat % 3 == 0 { -1. } else { 1. });
    let mut knoten = Node3D::new_alloc();
    let mut herde = vec![];
    let mut mitte: Option<Vector3> = None;
    let mut loch = None;
    for [x, z, hoch] in HERDE {
        let (x, z) = (0.5 * x * breit * seite, tief * if ofen { 0.25 + 0.3 * (z - 0.1) } else { 0.5 * z * vorn });
        let Some(o) = dach(x, z) else { continue };
        // Bricks do not burn: nearly everything around a chimney lies far below its top.
        if [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]].iter().filter_map(|d| dach(x + d[0], z + d[1])).filter(|p| p.y < o.y - 0.8).count() > 2 {
            continue;
        }
        // Its feet stand on the slope. Beside a chimney or an edge the ground of it is not to be trusted.
        let auf = match (dach(x + 0.3, z), dach(x - 0.3, z), dach(x, z + 0.3), dach(x, z - 0.3)) {
            (Some(a), Some(b), Some(c), Some(d)) => richtung((c - d).cross(a - b), Vector3::UP),
            _ => Vector3::UP,
        };
        let auf = if auf.y > 0.45 { auf } else { Vector3::UP };
        mitte.get_or_insert(o);
        // A hole wants a piece of roof as flat as a board.
        if loch.is_none() && auf != Vector3::UP {
            let eben = |i: i32| {
                let v = Vector3::new((i as f32 * 0.785).sin(), 0., (i as f32 * 0.785).cos()) * 1.05;
                dach(o.x + v.x, o.z + v.z).is_some_and(|p| (p - o).dot(auf).abs() < 0.14)
            };
            if !ofen && (0..8).all(eben) {
                let ab = richtung(auf * auf.y - Vector3::UP, Vector3::BACK);
                loch = Some(Transform3D::new(Basis::from_cols(auf.cross(ab), auf, ab), o));
            }
        }
        let mut f = vorrat.lege(&mut knoten, Brennt::Dach, o - auf * 0.05, Vector3::ONE);
        f.lohe.set_basis(Basis::from_quaternion(Quaternion::from_rotation_arc(Vector3::UP, auf)));
        herde.push((f, hoch));
    }
    let Some(mitte) = mitte else {
        knoten.free();
        return None;
    };
    let rauch = haeuser.qualm(&mut knoten, Qualm::Brand, [mitte.x, mitte.y + 0.9, mitte.z]);
    let schwaden = haeuser.qualm(&mut knoten, Qualm::Schwelt, [mitte.x, mitte.y + 0.1, mitte.z]);
    let mut lampe = crate::formen::lampe(&mut knoten, mitte + Vector3::UP * 1.8, 30., true);
    // It lights the whole quarter, also for whoever looks from the other end of the valley.
    lampe.set_param(light_3d::Param::ATTENUATION, 1.1);
    lampe.set_distance_fade_begin(150.);
    let mut loch = loch.map(|t| {
        zimmerei::brandloch(b.saat).map(|form| {
            let mut m = MeshInstance3D::new_alloc();
            m.set_mesh(&netz(&form.nah, &haeuser.stoffe));
            m.set_transform(t);
            m.set_visible(false);
            sicht(&m, 0., 130.);
            knoten.add_child(&m);
            m
        })
    });
    // It snows onto the boards, into the hole it falls.
    if let Some([m, _]) = &mut loch {
        m.set_instance_shader_parameter("schirm", &99f32.to_variant());
    }
    h.knoten.clone().add_child(&knoten);
    // Whoever loads a village finds old damage cold.
    Some(Brand {
        knoten,
        herde,
        loch,
        tief: 0.,
        rauch,
        schwaden,
        lampe,
        mitte,
        gross: ((breit * tief).sqrt() / 6.5).clamp(0.85, 1.5),
        glut: 0.,
        russ: 0.,
        soll: b.brand(),
        aus: if b.brand() > 0. { 0. } else { SCHWELT },
    })
}
