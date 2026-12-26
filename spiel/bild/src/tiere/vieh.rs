//! The breeding bull and his calves: the rules lead them, here they only get there smoothly. All are cut from the ox.
use super::*;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use regeln::bulle::{Gang, Lage};

/// His nose, seen from the bone of his head.
const NASE: Vector3 = Vector3::new(0., -0.335, 0.425);
/// The rope is tied a bit beside the thing it hangs on (leute/seil.gd).
const KNOTEN: Vector3 = Vector3::new(-0.34, 0.005, 0.02);
const BULLE: u32 = 0;

/// The same ox with buds where the horns will be. They are pieces of their own, the only ones that reach so high.
fn ohne_hoerner(alt: &Gd<Mesh>) -> Option<Gd<ArrayMesh>> {
    let mut neu = ArrayMesh::new_gd();
    for s in 0..alt.get_surface_count() {
        let mut felder = alt.surface_get_arrays(s);
        let mut p = felder.at(ArrayType::VERTEX.ord() as usize).try_to::<PackedVector3Array>().ok()?;
        let i = felder.at(ArrayType::INDEX.ord() as usize).try_to::<PackedInt32Array>().ok()?;
        // Seams split a point in two, the place holds them together.
        let mut nummer = HashMap::new();
        let mut ort = vec![];
        for v in p.as_slice() {
            let n = nummer.len();
            ort.push(*nummer.entry([v.x, v.y, v.z].map(|x| (x * 4000.).round() as i32)).or_insert(n));
        }
        let mut horn = vec![false; p.len() + 1];
        p.as_slice().iter().zip(&ort).filter(|(v, _)| v.y > 1.56).for_each(|(_, &o)| horn[o] = true);
        loop {
            let vorher = horn.clone();
            for d in i.as_slice().chunks(3).filter(|d| d.iter().any(|&k| vorher[ort[k as usize]])) {
                d.iter().for_each(|&k| horn[ort[k as usize]] = true);
            }
            if horn == vorher {
                break;
            }
        }
        for (v, _) in p.as_mut_slice().iter_mut().zip(&ort).filter(|(_, o)| horn[**o]) {
            let fuss = Vector3::new(0.09 * v.x.signum(), 1.45, 1.2);
            *v = fuss + (*v - fuss) * 0.3;
        }
        felder.set(ArrayType::VERTEX.ord() as usize, &p.to_variant());
        neu.add_surface_from_arrays(PrimitiveType::TRIANGLES, &felder);
    }
    Some(neu)
}
impl Tiere {
    fn rind(&mut self, id: u32, ort: Ort) -> Option<Tier> {
        let mut t = self.tier(Sorte::Ochse, None, id.wrapping_mul(977) + 1, id % 5, ort)?;
        let gestell = t.knoten.find_children_ex("*").type_("Skeleton3D").owned(false).done().iter_shared().next()?;
        let mut gestell = gestell.cast::<Skeleton3D>();
        let kopf = gestell.find_bone("ochse_head");
        // The bull is nearly black, the calves are what their mothers were.
        let fell = if id == BULLE { [0.125, 0.055, 0.035] } else { [[0.42, 0.15, 0.06], [0.68, 0.40, 0.18], [0.24, 0.12, 0.07]][id as usize % 3] };
        let mut netze: Vec<_> = t.knoten.find_children_ex("*").type_("MeshInstance3D").owned(false).done().iter_shared().map(|x| x.cast::<MeshInstance3D>()).collect();
        for x in &mut netze {
            x.set_instance_shader_parameter("fell", &Vector3::from_array(fell).to_variant());
            x.set_instance_shader_parameter("zeichnung", &(if id == BULLE { Vector3::new(0.55, 0.36, 0.22) } else { Vector3::new(1., 0.95, 0.87) }).to_variant());
        }
        if id == BULLE {
            t.groesse = 1.16;
            let brust = gestell.find_bone("ochse_chest");
            gestell.set_bone_pose_scale(brust, Vector3::new(1.16, 1.06, 1.04));
            let mut h = BoneAttachment3D::new_alloc();
            gestell.add_child(&h);
            h.set_bone_name("ochse_head");
            let mut form = TorusMesh::new_gd();
            (form.set_inner_radius(0.034), form.set_outer_radius(0.047));
            (form.set_rings(20), form.set_ring_segments(8));
            let mut gold = StandardMaterial3D::new_gd();
            gold.set_albedo(Color::from_rgb(0.83, 0.55, 0.17));
            (gold.set_metallic(0.55), gold.set_roughness(0.38));
            let mut ring = MeshInstance3D::new_alloc();
            ring.set_mesh(&form);
            ring.set_material_override(&gold);
            ring.set_transform(Transform3D::new(Basis::from_axis_angle(Vector3::RIGHT, 1.25), NASE));
            sicht(&ring, 0., 60.);
            h.add_child(&ring);
            let mut halter = MeshInstance3D::new_alloc();
            halter.set_name("Halter");
            halter.set_position(NASE - KNOTEN - Vector3::UP * 0.03);
            h.add_child(&halter);
        } else {
            t.groesse = 0.5;
            gestell.set_bone_pose_scale(kopf, Vector3::ONE * 1.24);
            for x in &mut netze {
                let Some(alt) = x.get_mesh() else { continue };
                let name = x.get_name().to_string().replace("_9", "_2");
                if !self.kaelber.contains_key(&name) {
                    let Some(neu) = ohne_hoerner(&alt) else { continue };
                    self.kaelber.insert(name.clone(), neu);
                }
                x.set_mesh(&self.kaelber[&name]);
            }
        }
        Some(t)
    }
    /// Whom the sheep and hens make room for, beside the people. The dogs bark at him when he is loose.
    pub(super) fn vieh_leute(welt: &Welt, leute: &mut Vec<(Ort, f32, Wer, u32, bool)>) {
        let v = &welt.vieh;
        let mut her = |g: &Gang, halb: f32, fremd: bool| {
            for k in [-1., 0., 1.] {
                leute.push(([g.ort[0] + k * halb * g.blick.sin(), g.ort[1] + k * halb * g.blick.cos()], g.tempo, Wer::Mann, u32::MAX, fremd && k == 0.));
            }
        };
        v.bulle.iter().for_each(|b| her(&b.gang, 1., b.lage == Lage::Los));
        v.kaelber.iter().for_each(|k| her(&k.gang, 0.4, false));
    }
    pub(super) fn vieh(&mut self, welt: &Welt, feld: &Blickfeld, tempo: f32, dt: f32) {
        let v = &welt.vieh;
        let da: Vec<(u32, &Gang, Option<Lage>)> = v.bulle.iter().map(|b| (BULLE, &b.gang, Some(b.lage))).chain(v.kaelber.iter().map(|k| (k.id, &k.gang, None))).collect();
        self.rinder.retain(|id, t| {
            let bleibt = da.iter().any(|d| d.0 == *id);
            if !bleibt {
                t.knoten.queue_free();
            }
            bleibt
        });
        for (id, g, lage) in da {
            if !self.rinder.contains_key(&id) {
                let Some(mut t) = self.rind(id, g.ort) else { continue };
                t.blick = g.blick;
                self.rinder.insert(id, t);
            }
            let mut t = self.rinder.remove(&id).unwrap();
            let (vorher, zeit) = (t.ort, dt * tempo);
            let z = [g.ort[0] - t.ort[0], g.ort[1] - t.ort[1]];
            let weit = z[0].hypot(z[1]);
            if weit > 9. {
                t.ort = g.ort;
            } else if weit > 0.004 {
                let k = (8. * zeit).min(4. * zeit / weit).min(1.);
                t.ort = [t.ort[0] + z[0] * k, t.ort[1] + z[1] * k];
            }
            let dreh = (g.blick - t.blick + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            t.blick += dreh * (7. * zeit).min(1.);
            let weg = abstand(vorher, t.ort);
            // He never stands about long: grass is grass, also in somebody's garden.
            t.noch -= zeit;
            let geht = weg > 0.00001 && (g.tempo > 0.05 || weit > 0.05);
            if geht || dreh.abs() > 0.12 {
                self.stelle(&mut t, "gehen");
                t.noch = 1.5;
            } else if lage.is_some_and(|l| matches!(l, Lage::Strick(_))) || welt.nacht() {
                self.stelle(&mut t, "stehen");
            } else if t.noch < 0. {
                let frisst = t.clip != "grasen" && welt.belaghoehe(t.ort) <= 0.;
                self.stelle(&mut t, if frisst { "grasen" } else { "stehen" });
                t.noch = if frisst { 9. + 8. * self.z() } else { 3. + 3. * self.z() };
            }
            if let Some(l) = lage {
                self.strick(&mut t, match l {
                    Lage::Strick(id) => Some(id),
                    _ => None,
                });
            }
            let p = Vector3::new(t.ort[0], welt.land.y(t.ort) + welt.belaghoehe(t.ort), t.ort[1]);
            let zeigt = t.frisch || feld.sieht(p, 2.4 * t.groesse, 260.) || feld.reihum(id);
            t.lage = Some((p, t.blick));
            if zeigt && t.steht != t.lage {
                t.steht = t.lage;
                let b = t.neige(welt, p, false, feld, zeit);
                t.knoten.set_transform(Transform3D::new(b * Basis::from_scale(Vector3::new(if id == BULLE { 1.14 } else { 1. }, 1., 1.) * t.groesse), p));
            }
            let takt = if t.clip == "gehen" { (weg / (0.93719 * t.groesse)).max(dreh.abs().min(0.3) * zeit * 2.) } else { zeit / t.groesse.sqrt() };
            t.zeigt = zeigt;
            t.v = if geht { weg / zeit.max(0.001) } else { 0. };
            t.tritt(welt, feld, zeit);
            t.bewege(takt, zeigt);
            self.rinder.insert(id, t);
        }
    }
    /// The rope from his ring into this hand.
    fn strick(&mut self, t: &mut Tier, hand: Option<u32>) {
        if self.am_strick == hand {
            return;
        }
        self.am_strick = hand;
        let Some(mut halter) = t.knoten.find_child_ex("Halter").owned(false).done().and_then(|h| h.try_cast::<MeshInstance3D>().ok()) else { return };
        halter.get_children().iter_shared().for_each(|mut k| k.queue_free());
        if let Some(id) = hand {
            crate::leute::seil(&mut halter, &format!("strick_{id}"));
        }
    }
    /// Where he is and where he looks, for the picture and for the ear.
    pub fn bulle(&self) -> Option<(Ort, f32)> {
        self.rinder.get(&BULLE).map(|t| (t.ort, t.blick))
    }
}
