//! What waits at a workplace until a hand takes it: the rods and baskets on the pier, the saw at its trestle.
use crate::formen::sicht;
use crate::haeuser::{Haeuser, geraet};
use crate::leute::{Leute, Ruhe};
use godot::classes::*;
use godot::prelude::*;
use regeln::leute::{Korb, Tun, Wirkung};
use regeln::werk::{FANGKORB, LEERGUT};
use regeln::{Art, Ware, Welt};
use std::collections::HashMap;

/// The empty baskets stand in each other.
const STAPEL: usize = 4;

struct Satz {
    knoten: Gd<Node3D>,
    lage: Transform3D,
    korb: Option<Gd<MeshInstance3D>>,
    fische: Vec<Gd<MeshInstance3D>>,
    leer: Vec<Gd<MeshInstance3D>>,
    geraete: Vec<(Ruhe, Gd<MeshInstance3D>)>,
}
pub struct Geraetschaft {
    wurzel: Gd<Node3D>,
    alle: HashMap<u32, Satz>,
}

pub fn stelle(k: &mut Gd<Node3D>, name: &str, t: Transform3D) -> Gd<MeshInstance3D> {
    let mut m = MeshInstance3D::new_alloc();
    if let Some(x) = geraet(name) {
        m.set_mesh(&x);
    }
    m.set_transform(t);
    sicht(&m, 0., 90.);
    k.add_child(&m);
    m
}
fn dreh(achse: Vector3, w: f32) -> Basis {
    Basis::from_axis_angle(achse, w)
}

impl Satz {
    fn neu(id: u32, art: Art, lage: Transform3D, plaetze: &[(&str, Vector3)], wurzel: &mut Gd<Node3D>) -> Self {
        let mut knoten = Node3D::new_alloc();
        knoten.set_transform(lage);
        wurzel.add_child(&knoten);
        let mut s = Satz { knoten, lage, korb: None, fische: vec![], leer: vec![], geraete: vec![] };
        for (name, ort) in plaetze {
            let (ding, t) = match *name {
                // In the fork, the butt on the planks behind it, the tip over the water.
                "rute" => {
                    let b = dreh(Vector3::RIGHT, 0.82);
                    ("angel", Transform3D::new(b, *ort - b.col_b() * 0.37))
                }
                // On its lower bar, the grip against the rail, the frame out into the room.
                "saegenlehne" => ("klobsaege", Transform3D::new(dreh(Vector3::BACK, 0.03) * Basis::from_cols(Vector3::DOWN, Vector3::FORWARD, Vector3::RIGHT), *ort)),
                // Leaning at the post, the blade up.
                "schieber" => {
                    let b = dreh(Vector3::BACK, 0.13) * dreh(Vector3::UP, 0.5);
                    ("schieber", Transform3D::new(b, *ort - b.col_b() * 0.74))
                }
                // On the horn of the anvil, its handle over the edge.
                "amboss" => ("schmiedehammer", Transform3D::new(dreh(Vector3::UP, 0.35) * dreh(Vector3::BACK, -std::f32::consts::FRAC_PI_2), *ort - Vector3::RIGHT * 0.42)),
                _ => continue,
            };
            let m = stelle(&mut s.knoten, ding, t);
            s.geraete.push((Ruhe { bau: id, geraet: ding, lage: lage * t }, m));
        }
        if art == Art::Fischer {
            let y = plaetze.iter().find(|p| p.0 == "angeln").map_or(0.3, |p| p.1.y) + 0.115;
            // Its middle lies beside its handle.
            let auf = |[x, z]: [f32; 2], y: f32, w: f32| {
                let b = dreh(Vector3::UP, w);
                Transform3D::new(b, Vector3::new(x, y, z) - b * Vector3::new(0.18, 0., 0.))
            };
            s.korb = Some(stelle(&mut s.knoten, "korb", auf(FANGKORB, y, std::f32::consts::PI)));
            for (dx, dz, w, hoch) in [(0., 0.05, 0.4, -0.05), (0., -0.05, 2.7, -0.015)] {
                let b = dreh(Vector3::UP, w) * Basis::from_scale(Vector3::ONE * 0.86);
                let m = Vector3::new(FANGKORB[0] + dx, y + hoch, FANGKORB[1] + dz);
                s.fische.push(stelle(&mut s.knoten, "fisch", Transform3D::new(b, m - b * Vector3::new(0.065, 0., 0.))));
            }
            for i in 0..STAPEL {
                s.leer.push(stelle(&mut s.knoten, "korb", auf(LEERGUT, y + 0.055 * i as f32, 0.07 * (i % 3) as f32)));
            }
        }
        s
    }
}

impl Geraetschaft {
    pub fn neu(wurzel: &mut Gd<Node3D>) -> Self {
        let mut k = Node3D::new_alloc();
        k.set_name("Geraetschaft");
        wurzel.add_child(&k);
        Self { wurzel: k, alle: HashMap::new() }
    }
    pub fn zeige(&mut self, welt: &Welt, haeuser: &Haeuser, leute: &mut Leute) {
        let steht =
            |id: &u32| welt.bau(*id).filter(|b| b.fertig() && matches!(b.art, Art::Fischer | Art::Saege | Art::Backstube | Art::Schmiede)).and_then(|_| haeuser.alle.get(id));
        self.alle.retain(|id, s| {
            let da = steht(id).is_some_and(|h| h.lage == s.lage);
            if !da {
                s.knoten.queue_free();
            }
            da
        });
        for b in &welt.bauten {
            if self.alle.contains_key(&b.id) {
                continue;
            }
            let Some(h) = steht(&b.id) else { continue };
            let plaetze: Vec<_> = h.plan.bau.plaetze.iter().map(|p| (p.name, Vector3::new(p.ort[0], p.ort[1], p.ort[2]))).collect();
            self.alle.insert(b.id, Satz::neu(b.id, b.art, h.lage, &plaetze, &mut self.wurzel));
        }
        leute.ruhe.clear();
        for (id, s) in &mut self.alle {
            let genommen = leute.genommen(*id);
            for (r, m) in &mut s.geraete {
                m.set_visible(!genommen.iter().any(|g| g.origin.distance_squared_to(r.lage.origin) < 0.01));
                leute.ruhe.push(r.clone());
            }
            let Some(b) = welt.bau(*id) else { continue };
            if let Some(k) = &mut s.korb {
                k.set_visible(b.korb > 0);
            }
            for (i, f) in s.fische.iter_mut().enumerate() {
                f.set_visible(b.korb as usize > i + 1);
            }
            // Whoever takes the full ones away has brought as many empty ones.
            let holt = welt.leute.iter().any(|m| {
                let mut p = m.plan().iter().filter_map(|t| if let Tun::Tu(h, _, Wirkung::Korb(i, k)) = t { Some((*h, *i, *k)) } else { None });
                p.next().is_some_and(|(h, i, k)| i == *id && (k == Korb::Leer || k == Korb::Holen && m.haltung == h))
            });
            let voll = b.lager()[Ware::Fisch] as usize + welt.dinge.iter().filter(|d| d.ware == Ware::Fisch && regeln::abstand(d.ort, b.ort) < 5.).count();
            let weg = voll + usize::from(b.korb > 0 || holt);
            for (i, k) in s.leer.iter_mut().enumerate() {
                k.set_visible(i == 0 || i + weg < STAPEL);
            }
        }
    }
}
