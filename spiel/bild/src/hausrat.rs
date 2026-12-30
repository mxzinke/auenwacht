//! What stands about in a workshop: baskets, sacks, a fork at the wall. Each house of a trade has it in another order.
//! One order is one shape in one material, shared by all houses that have it, so that a workshop costs one draw and the engine puts equal ones together.
use crate::formen::sicht;
use crate::haeuser::{Haus, geraet};
use godot::classes::{ArrayMesh, MeshInstance3D, ShaderMaterial, SurfaceTool, mesh};
use godot::prelude::*;
use regeln::{Art, Welt};
use std::collections::HashMap;

/// So far away nobody misses a bucket.
const WEIT: f32 = 48.;
/// Name, middle on the ground and height of the lowest point, turn, tilt forwards and sideways in degrees, size.
type Ding = (&'static str, [f32; 3], [f32; 3], f32);

/// The orders of a trade, in the frame of the house. What stands on the ground here is in regeln::hof::gestelle too.
fn anordnungen(art: Art) -> &'static [&'static [Ding]] {
    match art {
        Art::Salzerei => &[
            &[
                ("fass", [-1.45, 0.013, -1.72], [20., 0., 0.], 1.7),
                ("fass", [-0.86, 0.013, -1.8], [80., 0., 0.], 1.45),
                ("fassdeckel", [-1.1, 0.013, -1.42], [10., -68., 0.], 1.1),
                ("fischkiste", [1.36, 0.013, -1.72], [84., 0., 0.], 1.15),
                ("fischkiste", [1.36, 0.15, -1.7], [96., 0., 0.], 1.15),
                ("fischkiste", [1.33, 0.287, -1.73], [80., 0., 0.], 1.15),
                ("korb_fisch", [-1.45, 0.013, 1.5], [30., 0., 0.], 1.3),
                ("korb_fisch", [-1.1, 0.013, 1.82], [115., 0., 0.], 1.2),
                ("eimer", [-1.55, 0.013, 1.88], [40., 0., 0.], 0.85),
                ("besen", [-1.62, 0.013, -0.5], [90., 0., -7.], 1.),
            ],
            &[
                ("fischkiste", [-1.36, 0.013, -1.68], [8., 0., 0.], 1.3),
                ("korb_fisch", [-0.75, 0.013, -1.75], [70., 0., 0.], 1.25),
                ("salz", [-1.5, 0.013, 1.5], [15., 0., 0.], 1.2),
                ("salz", [-1.1, 0.013, 1.75], [70., 0., 0.], 1.1),
                ("fass", [1.42, 0.013, -1.75], [40., 0., 0.], 1.6),
                ("eimer", [1.5, 0.013, -1.1], [20., 0., 0.], 0.85),
                ("schemel4", [1.55, 0.013, -0.42], [50., 0., 0.], 1.2),
                ("spaten", [-1.6, 0.013, -0.85], [90., 0., -9.], 1.05),
            ],
            &[
                ("fischkiste", [-1.4, 0.013, -1.7], [5., 0., 0.], 1.2),
                ("fischkiste", [-1.38, 0.155, -1.7], [-6., 0., 0.], 1.2),
                ("korb_fisch", [-0.7, 0.013, -1.78], [120., 0., 0.], 1.3),
                ("fass", [-1.42, 0.013, 1.55], [70., 0., 0.], 1.75),
                ("fassdeckel", [-1.42, 0.8, 1.55], [0., -90., 0.], 0.62),
                ("eimer", [-0.98, 0.013, 1.78], [60., 0., 0.], 0.85),
                ("fass", [1.4, 0.013, -1.72], [84., 90., 0.], 1.4),
                ("besen", [1.68, 0.013, -1.2], [90., 0., 8.], 1.),
                ("salz", [-1.55, 0.013, -0.62], [80., 0., 0.], 1.15),
            ],
        ],
        Art::Ochsenstall => &[
            &[
                ("joch", [0.35, 1.45, -3.13], [0., 0., 0.], 1.),
                ("strick", [1.15, 0.95, -3.17], [0., 0., 3.], 1.),
                ("strick", [1.19, 1.05, -3.17], [40., 0., -2.], 0.9),
                ("hufeisen", [-0.55, 1.95, -3.18], [0., 90., 0.], 1.5),
                ("mistgabel", [2.12, 0.013, -0.3], [90., 0., -6.], 0.92),
                ("besen", [2.13, 0.013, -0.75], [80., 0., -7.], 1.),
                ("mehl", [1.85, 0.013, -2.75], [100., 0., 0.], 1.35),
                ("mehl", [1.42, 0.013, -2.95], [10., 0., 0.], 1.3),
                ("strohbund", [1.0, 0.013, -2.85], [15., 0., 0.], 1.1),
                ("eimer", [1.95, 0.013, 0.25], [30., 0., 0.], 0.95),
            ],
            &[
                ("strohbund", [1.8, 0.013, -2.8], [80., 0., 0.], 1.25),
                ("strohbund", [1.78, 0.45, -2.78], [98., 0., 0.], 1.15),
                ("strohbund", [1.15, 0.013, -2.92], [10., 0., 0.], 1.15),
                ("joch", [2.21, 0.93, -1.35], [90., 0., 0.], 1.),
                ("mistgabel", [-0.1, 0.013, -3.1], [0., -5., 3.], 0.92),
                ("schaufel", [0.25, 0.013, -3.1], [0., -6., -3.], 1.15),
                ("schemel4", [1.9, 0.013, 0.2], [40., 0., 0.], 1.15),
                ("eimer", [1.95, 0.013, -0.35], [70., 0., 0.], 0.95),
                ("hufeisen", [0.75, 1.9, -3.18], [0., 90., 0.], 1.5),
            ],
            &[
                ("fass", [1.9, 0.013, -2.85], [30., 0., 0.], 1.8),
                ("schmiertopf", [1.9, 0.82, -2.85], [0., 0., 0.], 1.2),
                ("korn", [1.35, 0.013, -2.95], [60., 0., 0.], 1.2),
                ("joch", [0.2, 1.5, -3.13], [0., 0., 0.], 1.),
                ("strick", [-0.75, 1.0, -3.17], [0., 0., 2.], 1.),
                ("mistgabel", [2.12, 0.013, -0.9], [90., 0., -6.], 0.92),
                ("korb", [1.95, 0.013, 0.2], [100., 0., 0.], 1.25),
                ("besen", [2.13, 0.013, -0.45], [80., 0., -7.], 1.),
            ],
        ],
        Art::Saege => &[
            &[
                ("saege", [1.66, 0.04, -1.0], [90., -78., 6.], 1.05),
                ("eimer", [1.62, 0.04, -0.35], [20., 0., 0.], 0.85),
                ("korb", [1.55, 0.04, -0.75], [140., 0., 0.], 1.25),
                ("axt", [-1.66, 0.04, 0.24], [90., 0., 8.], 1.05),
                ("schemel5", [1.6, 0.04, 0.05], [70., 0., 0.], 1.1),
            ],
            &[
                ("besen", [1.72, 0.04, -0.95], [90., 0., -7.], 1.),
                ("saegestamm", [1.62, 0.04, -0.75], [90., 0., 0.], 0.62),
                ("saegestamm", [1.6, 0.19, -0.7], [87., 0., 0.], 0.58),
                ("kluepfel", [1.6, 0.04, 0.12], [30., 90., 0.], 1.1),
                ("krug", [-1.66, 0.04, 0.24], [200., 0., 0.], 1.1),
            ],
            &[
                ("korb", [1.6, 0.04, -0.95], [40., 0., 0.], 1.35),
                ("spaten", [1.73, 0.04, -0.5], [90., 0., -8.], 1.05),
                ("eimer", [1.6, 0.04, -0.1], [80., 0., 0.], 0.9),
                ("axt", [1.74, 0.04, -0.2], [90., 0., -9.], 1.05),
            ],
        ],
        // Leaning on the posts of the shelter, clear of the beds and of the bench at the back.
        Art::Foerster => &[
            &[
                ("spaten", [1.63, 0.013, -0.87], [90., 0., 9.], 1.05),
                ("hacke", [1.62, 0.013, -1.4], [90., 0., -8.], 1.05),
                ("eimer", [1.3, 0.013, -0.66], [20., 0., 0.], 1.),
                ("korb", [-1.5, 0.013, -0.85], [75., 0., 0.], 1.2),
                ("besen", [-1.63, 0.013, -1.4], [-90., 0., 8.], 1.),
            ],
            &[
                ("hacke", [-1.63, 0.013, -0.87], [-90., 0., -8.], 1.05),
                ("spaten", [-1.63, 0.013, -1.41], [-90., 0., 9.], 1.05),
                ("eimer", [-1.24, 0.013, -0.68], [70., 0., 0.], 1.),
                ("korb", [1.2, 0.013, -0.9], [20., 0., 0.], 1.2),
                ("sack", [1.4, 0.013, -1.4], [90., 0., 0.], 1.),
            ],
        ],
        Art::Holzfaeller => &[
            &[
                ("axt", [1.8, 0.04, -0.24], [90., 0., 8.], 1.1),
                ("saege", [1.565, 0.06, 0.], [90., -80., 90.], 1.05),
                ("brennholz", [1.45, 0.04, -1.5], [90., 0., 0.], 1.1),
                ("brennholz", [1.5, 0.27, -1.48], [84., 0., 0.], 1.),
                ("krug", [1.6, 0.04, -0.6], [30., 0., 0.], 1.1),
                ("korb", [-1.5, 0.04, 1.35], [60., 0., 0.], 1.3),
                ("saegestamm", [-0.05, 0.04, -1.54], [2., 0., 0.], 0.62),
                ("saegestamm", [0.04, 0.04, -1.71], [-1., 0., 0.], 0.64),
                ("saegestamm", [0.0, 0.17, -1.63], [1., 0., 0.], 0.6),
            ],
            &[
                ("saegestamm", [1.55, 0.04, -0.6], [90., 0., 0.], 0.75),
                ("saegestamm", [1.32, 0.04, -0.65], [92., 0., 0.], 0.72),
                ("saegestamm", [1.44, 0.22, -0.6], [88., 0., 0.], 0.72),
                ("axt", [-1.8, 0.04, 1.6], [90., 0., 8.], 1.1),
                ("klotz", [-1.4, 0.04, 1.55], [15., 0., 0.], 1.2),
                ("klotz", [-1.5, 0.04, -1.5], [70., 0., 0.], 1.3),
                ("klotz", [-1.08, 0.04, -1.55], [10., 0., 0.], 1.15),
                ("brennholz", [-1.4, 0.04, -1.08], [0., 0., 0.], 1.1),
            ],
            &[
                ("klotz", [1.45, 0.04, -1.4], [0., 0., 0.], 1.3),
                ("klotz", [1.5, 0.04, -0.98], [40., 0., 0.], 1.15),
                ("kluepfel", [1.45, 0.61, -1.4], [70., 90., 0.], 1.1),
                ("korb", [1.5, 0.04, -0.4], [100., 0., 0.], 1.35),
                ("besen", [-1.84, 0.04, 1.55], [90., 0., 7.], 1.),
                ("schemel4", [-1.35, 0.04, 1.5], [20., 0., 0.], 1.1),
                ("brennholz", [-1.4, 0.04, -1.5], [0., 0., 0.], 1.15),
                ("brennholz", [-1.38, 0.04, -1.2], [4., 0., 0.], 1.1),
                ("brennholz", [-1.36, 0.28, -1.36], [-3., 0., 0.], 1.1),
            ],
        ],
        // On the racks along both walls. The bays between them belong to the two carts.
        Art::Karrenschuppen => &[
            &[
                ("fass", [2.15, 0.606, -1.9], [0., 90., 0.], 1.7),
                ("fass", [2.15, 0.606, -1.05], [0., 90., 0.], 1.7),
                ("klotz", [2.3, 0.606, -0.2], [90., 90., 0.], 1.3),
                ("klotz", [2.02, 0.606, -0.18], [84., 90., 0.], 1.2),
                ("axt", [2.1, 0.606, 0.45], [80., 90., 90.], 1.),
                ("schmiertopf", [1.92, 0.606, 0.85], [0., 0., 0.], 1.3),
                ("schmiedehammer", [2.25, 0.606, 1.1], [60., 90., 0.], 1.),
                ("strick", [-0.05, 1.05, -2.62], [0., 0., 3.], 1.1),
                ("strick", [0.03, 1.15, -2.62], [40., 0., -2.], 1.),
                ("schaufel", [0.12, 0.013, -2.55], [0., -6., 3.], 1.15),
                ("eimer", [-2.35, 0.013, 2.3], [40., 0., 0.], 0.9),
            ],
            &[
                ("tragbretter", [2.1, 0.606, -0.7], [2., 0., 0.], 1.25),
                ("tragbretter", [2.12, 0.746, -0.75], [-3., 0., 0.], 1.2),
                ("leiter", [2.6, 0.85, -0.6], [0., 0., 90.], 1.),
                ("fischkiste", [2.12, 0.606, 1.0], [80., 0., 0.], 1.2),
                ("hufeisen", [0.05, 1.85, -2.62], [0., 90., 0.], 1.5),
                ("besen", [-0.05, 0.013, -2.55], [0., -6., 0.], 1.),
                ("schmiertopf", [-2.35, 0.013, 2.3], [0., 0., 0.], 1.3),
            ],
        ],
        // Along the open side left of the hearth, and on pegs in the beam over the fire. The smith works on the other side.
        Art::Schmiede => &[
            &[
                ("kohle", [-1.98, 0.013, -1.95], [15., 0., 0.], 1.15),
                ("kohle", [-1.95, 0.013, -1.4], [80., 0., 0.], 1.1),
                ("schaufel", [-1.735, 0.013, -0.95], [90., 0., 9.], 1.1),
                ("eimer", [-1.92, 0.013, -0.35], [30., 0., 0.], 0.95),
                ("zange", [-1.3, 1.78, -0.42], [0., 90., 0.], 1.),
                ("zange", [-1.05, 1.8, -0.42], [0., 90., 4.], 1.),
                ("hufeisen", [-0.75, 2.24, -0.412], [0., 90., 0.], 1.4),
                ("hufeisen", [-0.5, 2.24, -0.412], [0., 90., 0.], 1.4),
            ],
            &[
                ("brennholz", [-1.98, 0.013, -1.9], [90., 0., 0.], 1.1),
                ("brennholz", [-1.98, 0.26, -1.88], [86., 0., 0.], 1.05),
                ("kohle", [-1.96, 0.013, -1.2], [40., 0., 0.], 1.15),
                ("besen", [-1.735, 0.013, -0.75], [90., 0., 8.], 1.),
                ("schemel4", [-1.92, 0.013, -0.05], [35., 0., 0.], 1.1),
                ("zange", [-1.35, 1.78, -0.42], [0., 90., -4.], 1.),
                ("stemmeisen", [-1.1, 1.95, -0.42], [0., 180., 0.], 1.2),
                ("stemmeisen", [-0.95, 1.93, -0.42], [0., 180., 5.], 1.2),
                ("hufeisen", [-0.65, 2.24, -0.412], [0., 90., 0.], 1.4),
            ],
        ],
        Art::Steinbruch => &[
            &[
                ("kluepfel", [1.75, 0.96, 2.8], [35., 90., 0.], 1.15),
                ("stemmeisen", [2.05, 0.96, 2.95], [70., 90., 0.], 1.2),
                ("stemmeisen", [2.15, 0.96, 2.8], [95., 90., 0.], 1.2),
                ("krug", [3.2, 0.96, 2.8], [120., 0., 0.], 1.1),
                ("spitzhacke", [3.45, 0.013, 2.6], [90., 0., 14.], 1.1),
                ("eimer", [3.75, 0.013, 2.3], [20., 0., 0.], 0.95),
                ("korb", [-3.0, 0.013, 3.9], [30., 0., 0.], 1.3),
                ("schaufel", [3.6, 0.013, 0.65], [90., 0., -7.], 1.2),
            ],
            &[
                ("schmiedehammer", [1.8, 0.96, 2.85], [60., 90., 0.], 1.),
                ("stemmeisen", [2.3, 0.96, 2.9], [80., 90., 0.], 1.2),
                ("schuessel", [3.1, 0.96, 2.9], [10., 0., 0.], 1.1),
                ("korb", [3.8, 0.013, 2.4], [60., 0., 0.], 1.4),
                ("hacke", [3.86, 0.013, 0.65], [90., 0., -7.], 1.15),
                ("spitzhacke", [3.55, 0.013, 0.66], [90., 0., -9.], 1.1),
                ("eimer", [-0.9, 0.013, 4.0], [20., 0., 0.], 0.95),
            ],
        ],
        Art::Stollen => &[
            &[
                ("spitzhacke", [-1.6, 0., 0.75], [90., 0., 9.], 1.1),
                ("schaufel", [-1.62, 0., 1.05], [90., 0., 8.], 1.15),
                ("erzkorb", [-1.5, 0., 1.65], [30., 0., 0.], 1.15),
                ("eimer", [-1.45, 0., 2.2], [70., 0., 0.], 0.95),
            ],
            &[
                ("erzkorb", [-1.5, 0., 0.9], [70., 0., 0.], 1.2),
                ("erzkorb", [-1.62, 0., 1.4], [10., 0., 0.], 1.1),
                ("schmiedehammer", [-1.4, 0., 2.0], [60., 90., 0.], 1.05),
                ("spitzhacke", [-1.55, 0., 2.05], [40., 88., 0.], 1.1),
            ],
        ],
        _ => &[],
    }
}
/// Does the sky look on it?
fn offen(art: Art) -> bool {
    matches!(art, Art::Steinbruch | Art::Stollen)
}
fn form(dinge: &[Ding]) -> Option<Gd<ArrayMesh>> {
    let mut f = SurfaceTool::new_gd();
    let mut stoff = None;
    for &(name, [x, y, z], w, gross) in dinge {
        let Some(m) = geraet(if name == "schaufel" { "spaten" } else { name }) else { continue };
        let [dreh, vor, quer] = w.map(f32::to_radians);
        let b = Basis::from_axis_angle(Vector3::UP, dreh)
            * Basis::from_axis_angle(Vector3::RIGHT, vor)
            * Basis::from_axis_angle(Vector3::BACK, quer)
            * Basis::from_scale(Vector3::ONE * gross);
        for s in 0..m.get_surface_count() {
            let Some(d) = m.surface_get_material(s).and_then(|d| d.try_cast::<ShaderMaterial>().ok()) else { continue };
            // By what it really is, not by the box round it: a leaning fork would hang in the air.
            let Ok(ecken) = m.surface_get_arrays(s).at(mesh::ArrayType::VERTEX.ord() as usize).try_to::<PackedVector3Array>() else { continue };
            let (mut von, mut bis) = (Vector3::ONE * f32::MAX, Vector3::ONE * f32::MIN);
            for p in ecken.as_slice() {
                let p = b * *p;
                von = von.coord_min(p);
                bis = bis.coord_max(p);
            }
            let t = Transform3D::new(b, Vector3::new(x - (von.x + bis.x) * 0.5, y - von.y, z - (von.z + bis.z) * 0.5));
            f.append_from(&m, s, t);
            stoff.get_or_insert(d);
        }
    }
    let n = f.commit()?;
    n.clone().surface_set_material(0, &stoff?);
    Some(n)
}

#[derive(Default)]
pub struct Hausrat {
    formen: HashMap<(Art, usize), Option<Gd<ArrayMesh>>>,
    steht: HashMap<u32, Gd<MeshInstance3D>>,
}
impl Hausrat {
    pub fn zeige(&mut self, welt: &Welt, haeuser: &HashMap<u32, Haus>, wurzel: &mut Gd<Node3D>) {
        self.steht.retain(|id, k| {
            let da = welt.bau(*id).is_some_and(|b| b.fertig() && !b.abriss());
            if !da {
                k.queue_free();
            }
            da
        });
        for b in welt.bauten.iter().filter(|b| b.fertig() && !b.abriss()) {
            let n = anordnungen(b.art).len();
            if n == 0 || self.steht.contains_key(&b.id) {
                continue;
            }
            let Some(h) = haeuser.get(&b.id) else { continue };
            // One after the other in the order they were built: neighbours differ, and what stands keeps what it has.
            let nr = welt.bauten.iter().filter(|x| x.art == b.art && x.id < b.id).count() % n;
            let Some(form) = self.formen.entry((b.art, nr)).or_insert_with(|| form(anordnungen(b.art)[nr])).clone() else { continue };
            let mut k = MeshInstance3D::new_alloc();
            k.set_mesh(&form);
            k.set_transform(h.lage);
            k.set_instance_shader_parameter("trocken", &f32::from(!offen(b.art)).to_variant());
            sicht(&k, 0., WEIT);
            wurzel.add_child(&k);
            self.steht.insert(b.id, k);
            // One in a frame: nobody shall notice the work.
            break;
        }
    }
}
