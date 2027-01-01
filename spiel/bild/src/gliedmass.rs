//! A ruler for limbs, for the quick build only (order suche). At the end of every skeleton hangs a feeler that writes
//! down each bone as it is drawn, after the crossfade and after everything that corrects it. From picture to picture it
//! finds feet that slide, hands off the handle, joints and things that jump, and says who did what meanwhile.
use godot::classes::{ISkeletonModifier3D, Mesh, MeshInstance3D, Skeleton3D, SkeletonModifier3D};
use godot::prelude::*;
use std::collections::{BTreeMap, HashMap};

/// How long after a change of movement a fault belongs to the transition.
const UEBERGANG: f32 = 0.45;
/// Turned further than this while the foot was down, it belongs to the turn.
const DREHT: f32 = 0.12;

#[derive(GodotClass)]
#[class(base=SkeletonModifier3D, init, internal)]
pub struct Fuehler {
    base: Base<SkeletonModifier3D>,
    posen: Vec<Transform3D>,
    /// Where the skeleton stood then. Whoever asks finds it one step further on.
    welt: Transform3D,
    neu: bool,
}
#[godot_api]
impl ISkeletonModifier3D for Fuehler {
    fn process_modification(&mut self) {
        let Some(g) = self.base().get_skeleton() else { return };
        let welt = g.get_global_transform();
        self.posen.clear();
        self.posen.extend((0..g.get_bone_count()).map(|i| welt * g.get_bone_global_pose(i)));
        (self.welt, self.neu) = (welt, true);
    }
}
/// One body in one picture, as whoever owns it sees it.
pub struct Leib {
    /// People and beasts must not share a number.
    pub id: u64,
    pub name: String,
    pub clip: String,
    /// What the rules say about it.
    pub tut: String,
    pub gestell: Gd<Skeleton3D>,
    /// What is in the hands, by the name of its shape.
    pub dinge: Vec<Gd<MeshInstance3D>>,
    pub wurzel: Transform3D,
}
/// Which bones to look at, once for each kind of skeleton.
struct Plan {
    vater: Vec<i32>,
    fuesse: Vec<usize>,
    /// Length of each leg against that of a man.
    mass: Vec<f32>,
    /// Hand, and where the palm is from there.
    haende: Vec<(usize, Vector3)>,
    /// Bones of the body. Behind them come those for things.
    leib: usize,
    namen: Vec<String>,
}
struct Tritt {
    orte: Vec<Vector3>,
    blick: f32,
    /// Movement when the foot came down.
    clip: String,
    wechsel: bool,
    schritt: bool,
    leib: Vector3,
}
#[derive(Default)]
struct Spur {
    fuehler: Option<Gd<Fuehler>>,
    /// The last three pictures: every bone in the world, the root of the figure.
    alt: Vec<(Vec<Transform3D>, Transform3D)>,
    /// Shape, place in the world, as seen in the last three pictures.
    dinge: Vec<Vec<(i64, Transform3D)>>,
    clip: String,
    vorher: String,
    seit: f32,
    tief: Vec<f32>,
    tritt: Vec<Option<Tritt>>,
}
#[derive(Default)]
struct Zahlen {
    werte: Vec<f32>,
    schritt: bool,
    schlimm: Vec<(f32, String)>,
}
impl Zahlen {
    fn dazu(&mut self, w: f32, wo: impl FnOnce() -> String) {
        self.werte.push(w);
        if self.schlimm.len() < 2 || self.schlimm.iter().any(|s| s.0 < w) {
            self.schlimm.push((w, wo()));
            self.schlimm.sort_by(|a, b| b.0.total_cmp(&a.0));
            self.schlimm.truncate(2);
        }
    }
}
#[derive(Default)]
pub struct Gliedmass {
    spuren: HashMap<u64, Spur>,
    plaene: HashMap<String, Plan>,
    netze: HashMap<i64, Vec<[Vector3; 3]>>,
    rutscht: BTreeMap<String, Zahlen>,
    /// By movement, thing and hand: how far the palm is from it, held steady and while changing over.
    griffe: BTreeMap<(String, String, usize), [Zahlen; 2]>,
    gelenke: BTreeMap<String, Zahlen>,
    glieder: BTreeMap<String, Zahlen>,
    dinge: BTreeMap<String, Zahlen>,
    zeit: f32,
    bilder: u64,
}
fn plan(g: &Gd<Skeleton3D>) -> Plan {
    let n = g.get_bone_count();
    let namen: Vec<String> = (0..n).map(|i| g.get_bone_name(i).to_string()).collect();
    let such = |e: &str| namen.iter().position(|n| n.split_once('_').is_some_and(|x| x.1 == e));
    let fuesse = ["toes_l", "toes_r", "hoof_l", "hoof_r", "toe_l", "toe_r", "zehen_l", "zehen_r"].iter().filter_map(|e| such(e)).collect::<Vec<_>>();
    let mass = ["thigh_l", "thigh_r", "thigh_l", "thigh_r", "upper_l", "upper_r", "bein_l", "bein_r"]
        .iter()
        .zip(["toes", "toes", "hoof", "hoof", "toe", "toe", "zehen", "zehen"])
        .filter(|(_, e)| such(&format!("{e}_l")).is_some())
        .filter_map(|(o, _)| such(o))
        .map(|i| g.get_bone_global_rest(i as i32).origin.y / 0.93)
        .collect();
    let haende = [("hand_l", "fingers_l", 1.), ("hand_r", "fingers_r", -1.)]
        .iter()
        .filter_map(|(h, f, s)| {
            // The same frame as griff() in bewegung/gelenke.py.
            let (h, f) = (such(h)?, such(f)?);
            let l = g.get_bone_rest(f as i32).origin;
            let z = crate::formen::richtung(l, Vector3::BACK);
            let p = Vector3::new(0., 0.74, 0.66);
            let y = crate::formen::richtung(p - z * z.dot(p), Vector3::UP);
            Some((h, (y.cross(z) * (-0.019 * s) + z * 0.109) * (l.length() / 0.156)))
        })
        .collect();
    let leib = namen.iter().position(|n| n.ends_with("_ball_rot")).unwrap_or(n as usize);
    Plan { vater: (0..n).map(|i| g.get_bone_parent(i)).collect(), fuesse, mass, haende, leib, namen }
}
/// How far a point is from the skin of a thing.
fn abstand(p: Vector3, netz: &[[Vector3; 3]]) -> f32 {
    let mut best = f32::MAX;
    for [a, b, c] in netz {
        // Closest point on a triangle, after Ericson.
        let (ab, ac, ap) = (*b - *a, *c - *a, p - *a);
        let (d1, d2) = (ab.dot(ap), ac.dot(ap));
        let bp = p - *b;
        let (d3, d4) = (ab.dot(bp), ac.dot(bp));
        let cp = p - *c;
        let (d5, d6) = (ab.dot(cp), ac.dot(cp));
        let (va, vb, vc) = (d3 * d6 - d5 * d4, d5 * d2 - d1 * d6, d1 * d4 - d3 * d2);
        let q = if d1 <= 0. && d2 <= 0. {
            *a
        } else if d3 >= 0. && d4 <= d3 {
            *b
        } else if d6 >= 0. && d5 <= d6 {
            *c
        } else if vc <= 0. && d1 >= 0. && d3 <= 0. {
            *a + ab * (d1 / (d1 - d3))
        } else if vb <= 0. && d2 >= 0. && d6 <= 0. {
            *a + ac * (d2 / (d2 - d6))
        } else if va <= 0. && d4 - d3 >= 0. && d5 - d6 >= 0. {
            *b + (*c - *b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)))
        } else {
            let k = 1. / (va + vb + vc);
            *a + ab * (vb * k) + ac * (vc * k)
        };
        best = best.min(q.distance_squared_to(p));
    }
    best.sqrt()
}
fn netz(m: &Gd<Mesh>) -> Vec<[Vector3; 3]> {
    m.get_faces().as_slice().chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect()
}
/// The turn from one picture to the next as an axis times degrees.
fn drehung(a: &Basis, b: &Basis) -> Vector3 {
    let q = crate::formen::drehung(a).get_quaternion().inverse() * crate::formen::drehung(b).get_quaternion();
    let q = if q.w < 0. { -q } else { q };
    let v = Vector3::new(q.x, q.y, q.z);
    let s = v.length();
    if s < 1e-6 { Vector3::ZERO } else { v / s * (2. * s.atan2(q.w)).to_degrees() }
}
/// What stands out of the pictures before and after it: a jump, but not the start of a quick blow.
fn zacke(alt: Vector3, jetzt: Vector3, neu: Vector3) -> f32 {
    (jetzt - alt).length().min((jetzt - neu).length())
}
fn blick(t: &Transform3D) -> f32 {
    t.basis.col_c().x.atan2(t.basis.col_c().z)
}
fn bogen(a: f32) -> f32 {
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}
impl Gliedmass {
    /// Before anything moves on: everybody is as in the last picture.
    pub fn messen(&mut self, leiber: Vec<Leib>, uhr: f32, dt: f32) {
        if dt <= 0. {
            return;
        }
        self.zeit += dt;
        self.bilder += 1;
        // Those who were out of sight until now have to find their feet first.
        if (self.zeit - dt) < 2. && self.zeit >= 2. {
            (self.rutscht, self.griffe, self.gelenke, self.glieder, self.dinge) = Default::default();
        }
        let da: std::collections::HashSet<u64> = leiber.iter().map(|l| l.id).collect();
        self.spuren.retain(|id, s| {
            let bleibt = da.contains(id);
            if !bleibt && let Some(f) = s.fuehler.as_mut().filter(|f| f.is_instance_valid()) {
                f.queue_free();
            }
            bleibt
        });
        for l in leiber {
            self.leib(l, uhr, dt);
        }
    }
    fn leib(&mut self, mut l: Leib, uhr: f32, dt: f32) {
        let art = l.gestell.get_bone_name(0).to_string();
        let p = self.plaene.entry(art).or_insert_with(|| plan(&l.gestell));
        let s = self.spuren.entry(l.id).or_default();
        let hier = s.fuehler.as_ref().is_some_and(|f| f.is_instance_valid() && f.get_parent().is_some_and(|g| g.instance_id() == l.gestell.instance_id()));
        if !hier {
            let f = Fuehler::new_alloc();
            l.gestell.clone().add_child(&f);
            *s = Spur {
                fuehler: Some(f),
                seit: 9.,
                clip: l.clip.clone(),
                tief: p.fuesse.iter().map(|&i| l.gestell.get_bone_global_rest(i as i32).origin.y * l.wurzel.basis.col_b().length()).collect(),
                ..Default::default()
            };
            return;
        }
        let f = s.fuehler.as_mut().unwrap();
        // Whatever turns the head came later.
        if f.get_index() != l.gestell.get_child_count() - 1 {
            l.gestell.clone().move_child(&*f, -1);
        }
        let (posen, zurueck) = {
            let mut f = f.bind_mut();
            if !std::mem::take(&mut f.neu) {
                return;
            }
            (f.posen.clone(), f.welt * l.gestell.get_global_transform().affine_inverse())
        };
        if s.clip != l.clip {
            s.vorher = std::mem::replace(&mut s.clip, l.clip.clone());
            s.seit = 0.;
        } else {
            s.seit += dt;
        }
        let weich = s.seit < UEBERGANG;
        let was = if weich { format!("{} -> {}", s.vorher, s.clip) } else { s.clip.clone() };
        l.wurzel = zurueck * l.wurzel;
        let o = l.wurzel.origin;
        let wo = format!("{} [{:.1} {:.1}] {:.2}h {}", l.name, o.x, o.z, uhr, l.tut);
        // Feet.
        // In the air, on the belly, or on rungs and the boards of the tread wheel, which move: no ground to slide on.
        s.tritt.resize_with(p.fuesse.len(), || None);
        if ["_flattern", "_fliegen", "_auffliegen", "_liegen", "_steigen", "_absteigen"].iter().any(|x| s.clip.ends_with(x)) {
            s.tritt.fill_with(|| None);
        }
        let fuss = (0..l.gestell.get_child_count()).find_map(|i| l.gestell.get_child(i)?.try_cast::<crate::standfuss::Standfuss>().ok());
        for (k, &i) in p.fuesse.iter().enumerate() {
            let zeh = posen[i].origin;
            // Who leans with the slope has it under him all the same.
            // And on a slope every foot has ground of its own: over that it is high or low.
            let hoch = (zeh - o).dot(crate::formen::richtung(l.wurzel.basis.col_b(), Vector3::UP))
                - fuss.as_ref().map_or(0., |f| f.bind().grund.get(k).copied().unwrap_or(0.) - f.bind().hub);
            s.tief[k] = hoch.clamp(-0.05, s.tief[k] + 0.01 * dt);
            let mass = p.mass.get(k).copied().unwrap_or(1.) * l.wurzel.basis.col_b().length();
            // A sitting dog holds its paws higher than a walking one: that is not where the ground is.
            if let Some(f) = fuss.as_ref().filter(|f| f.bind().geht)
                && let Some(sohle) = f.bind().sohle()
            {
                s.tief[k] = s.tief[k].min(sohle * l.wurzel.basis.col_b().length() + 0.01 * mass);
            }
            let setzt = fuss.as_ref().is_some_and(|f| f.bind().setzt(k));
            // The feet of a child on a bench dangle.
            let baumelt = fuss.as_ref().is_some_and(|f| f.bind().hub > 0.12);
            let kontakt = fuss.as_ref().and_then(|f| f.bind().standphase(k));
            let unten = kontakt.unwrap_or(!setzt && !baumelt && hoch < s.tief[k] + 0.014 * mass.max(0.2));
            match (&mut s.tritt[k], unten) {
                (None, true) => s.tritt[k] = Some(Tritt { orte: vec![zeh], blick: blick(&l.wurzel), clip: s.clip.clone(), wechsel: weich, schritt: kontakt.is_some(), leib: o }),
                (Some(t), true) => {
                    t.orte.push(zeh);
                    t.wechsel |= weich;
                    t.schritt |= kontakt.is_some();
                    // Whoever stands for a minute gets a verdict now and then.
                    if t.orte.len() as f32 * dt > 3. {
                        let t = s.tritt[k].take().unwrap();
                        Self::urteil(&mut self.rutscht, t, &l, &wo, dt, 1);
                    }
                }
                (Some(_), false) => {
                    let t = s.tritt[k].take().unwrap();
                    Self::urteil(&mut self.rutscht, t, &l, &wo, dt, 2);
                }
                _ => {}
            }
        }
        // Hands on what they hold.
        let mut dinge = vec![];
        for d in l.dinge.iter().filter(|d| d.is_visible()) {
            let Some(m) = d.get_mesh() else { continue };
            let nr = m.instance_id().to_i64();
            let lage = zurueck * d.get_global_transform();
            dinge.push((nr, lage));
            let name = m.get_name().to_string();
            let name = if name.is_empty() { m.get_path().to_string() } else { name };
            let flaechen = self.netze.entry(nr).or_insert_with(|| netz(&m));
            if flaechen.is_empty() || lage.basis.determinant().abs() < 1e-9 {
                continue;
            }
            let um = lage.affine_inverse();
            let mass = lage.basis.col_a().length();
            for (h, (i, dazu)) in p.haende.iter().enumerate() {
                let weit = abstand(um * (posen[*i] * *dazu), flaechen) * mass;
                let e = self.griffe.entry((s.clip.clone(), name.clone(), h)).or_default();
                e[weich as usize].dazu(weit, || format!("{was} {wo}"));
            }
        }
        // Things come out of nothing, or go there.
        if let Some(v) = s.dinge.last() {
            for d in l.dinge.iter().filter(|d| d.is_visible() && d.get_transparency() < 0.5) {
                let Some(m) = d.get_mesh() else { continue };
                let nr = m.instance_id().to_i64();
                if !v.iter().any(|x| x.0 == nr) {
                    self.dinge.entry(format!("erscheint {} bei {}", m.get_name(), was)).or_default().dazu(0., || wo.clone());
                }
            }
        }
        // Jumps, seen from one picture later.
        s.alt.push((posen, l.wurzel));
        s.dinge.push(dinge);
        if s.alt.len() == 4 {
            let a = &s.alt;
            let mut arg = (0f32, 0usize);
            for i in 1..p.leib {
                let lokal = |k: usize| crate::formen::drehung(&a[k].0[p.vater[i].max(0) as usize].basis).transposed() * crate::formen::drehung(&a[k].0[i].basis);
                let b = [0, 1, 2, 3].map(lokal);
                let z = zacke(drehung(&b[0], &b[1]), drehung(&b[1], &b[2]), drehung(&b[2], &b[3]));
                if z > arg.0 {
                    arg = (z, i);
                }
            }
            let namen = &p.namen;
            self.gelenke.entry(was.clone()).or_default().dazu(arg.0, || format!("{} {wo}", namen[arg.1]));
            // The same for places, in the world: here a body shows that is put elsewhere.
            let mut arg = (0f32, 0usize);
            for i in 1..p.leib {
                let x = [0, 1, 2, 3].map(|k| a[k].0[i].origin);
                let z = zacke(x[1] - x[0], x[2] - x[1], x[3] - x[2]);
                if z > arg.0 {
                    arg = (z, i);
                }
            }
            self.glieder.entry(was.clone()).or_default().dazu(arg.0 * 100., || format!("{} {wo}", namen[arg.1]));
            for (nr, t) in &s.dinge[1] {
                let such = |k: usize| s.dinge[k].iter().find(|x| x.0 == *nr).map(|x| x.1.origin);
                if let (Some(x0), Some(x2), Some(x3)) = (such(0), such(2), such(3)) {
                    let z = zacke(t.origin - x0, x2 - t.origin, x3 - x2) * 100.;
                    if z > 4. {
                        let name = l.dinge.iter().filter_map(|d| d.get_mesh()).find(|m| m.instance_id().to_i64() == *nr).map_or(String::new(), |m| m.get_name().to_string());
                        self.dinge.entry(format!("springt {name} bei {was}")).or_default().dazu(z, || wo.clone());
                    }
                }
            }
            s.alt.remove(0);
            s.dinge.remove(0);
        }
    }
    fn urteil(aus: &mut BTreeMap<String, Zahlen>, t: Tritt, l: &Leib, wo: &str, dt: f32, rand: usize) {
        // Setting down and rolling off are no slipping: a thirtieth of a second at either end.
        // A running child may spend only two pictures on one shoe.
        let schritt = t.schritt;
        let rand = if schritt { 0 } else { rand };
        if t.orte.len() < (if schritt { 2 } else { 2 * rand + 3 }) {
            return;
        }
        let v = &t.orte[rand..t.orte.len() - rand];
        let flach = |a: Vector3, b: Vector3| (a.x - b.x).hypot(a.z - b.z);
        // A dancing foot may turn back to its starting point. Measure the full span
        // in world space, including touch-down and lift-off, even under two centimetres.
        let tanzt = t.clip.contains("tanz") || t.clip.contains("reigen");
        let weit = if tanzt || schritt {
            t.orte.iter().enumerate().flat_map(|(i, a)| t.orte[..i].iter().map(move |b| flach(*a, *b))).fold(0., f32::max)
        } else {
            v.iter().map(|x| flach(*x, v[0])).fold(0., f32::max)
        };
        let gedreht = bogen(blick(&l.wurzel) - t.blick);
        let gang = if t.clip != l.clip { format!("{} -> {}", t.clip, l.clip) } else { l.clip.clone() };
        let wie = if gedreht.abs() > DREHT {
            " dreht"
        } else if t.wechsel && t.clip == l.clip {
            " beginnt"
        } else {
            ""
        };
        let leib = flach(l.wurzel.origin, t.leib);
        let z = aus.entry(format!("{gang}{wie}")).or_default();
        z.schritt |= schritt;
        z.dazu(weit * 100., || format!("{:.2} s, gedreht {:.0}°, Leib {leib:.2} m, {wo}", v.len() as f32 * dt, gedreht.to_degrees()));
    }
    pub fn bericht(&mut self) -> Vec<String> {
        let mut aus = vec![format!("Gemessen {:.0} s, {} Bilder", self.zeit, self.bilder)];
        let teil = |v: &mut Vec<f32>, p: usize| {
            v.sort_by(f32::total_cmp);
            v[(v.len() * p / 100).min(v.len() - 1)]
        };
        for (name, z) in &self.rutscht {
            if z.schritt {
                let (cm, wo) = &z.schlimm[0];
                aus.push(format!("GANG {name}: {} Standphasen, höchstens {cm:.3} cm, {wo}", z.werte.len()));
            }
            if name.contains("tanz") || name.contains("reigen") {
                let (cm, wo) = &z.schlimm[0];
                aus.push(format!("TANZ {name}: {} Standphasen, höchstens {cm:.3} cm, {wo}", z.werte.len()));
            }
        }
        const TIERE: [&str; 9] = ["huhn", "hund", "katze", "schaf", "schwein", "ochse", "reh", "kraehe", "fuchs"];
        for (titel, z, mass) in
            [("FÜSSE rutschen (cm)", &mut self.rutscht, 2f32), ("GELENK springt (Grad)", &mut self.gelenke, 25.), ("GLIED springt (cm)", &mut self.glieder, 10.)]
        {
            for (wer, tier) in [("Leute", false), ("Tiere", true)] {
                let mut z: Vec<_> = z.iter_mut().filter(|z| TIERE.iter().any(|t| z.0.starts_with(t)) == tier).collect();
                let mut alle: Vec<f32> = z.iter().flat_map(|z| &z.1.werte).copied().collect();
                if alle.is_empty() {
                    continue;
                }
                // What is always quick is no jump when it is quick.
                let grenze = |v: &mut Vec<f32>| mass.max(if mass < 5. { 0. } else { (2.5 * teil(v, 50)).min(2. * mass) });
                let ueber: usize = z
                    .iter_mut()
                    .map(|z| {
                        let g = grenze(&mut z.1.werte);
                        z.1.werte.iter().filter(|w| **w > g).count()
                    })
                    .sum();
                aus.push(format!(
                    "{titel} {wer}: {} Mal, Mitte {:.1}, 95 von 100 unter {:.1}, 99 unter {:.1}, höchstens {:.1}; über {mass}: {ueber} ({:.2} %)",
                    alle.len(),
                    teil(&mut alle, 50),
                    teil(&mut alle, 95),
                    teil(&mut alle, 99),
                    alle[alle.len() - 1],
                    ueber as f32 * 100. / alle.len() as f32
                ));
                let mut z: Vec<_> = z
                    .into_iter()
                    .map(|(n, z)| {
                        let g = grenze(&mut z.werte);
                        (z.werte.iter().filter(|w| **w > g).count(), n, z)
                    })
                    .collect();
                z.sort_by_key(|x| std::cmp::Reverse(x.0));
                for (n, name, z) in z {
                    if n > 0 {
                        aus.push(format!(
                            "  {n:4} von {:5} {name}: Mitte {:.1}, 95: {:.1} | {:.1} {}",
                            z.werte.len(),
                            teil(&mut z.werte, 50),
                            teil(&mut z.werte, 95),
                            z.schlimm[0].0,
                            z.schlimm[0].1
                        ));
                    }
                }
            }
        }
        aus.push("GRIFFE (cm vom Ding; fest: in Ruhe, wechselt: im Übergang)".into());
        for ((clip, ding, h), z) in &mut self.griffe {
            let hand = ["links", "rechts"][*h];
            let mitte = if z[0].werte.is_empty() { continue } else { teil(&mut z[0].werte, 50) };
            // A hand that is mostly away from the thing does not hold it.
            if mitte > 0.05 {
                continue;
            }
            let fest = teil(&mut z[0].werte, 95) * 100.;
            let wechselt = if z[1].werte.is_empty() { 0. } else { teil(&mut z[1].werte, 95) * 100. };
            if fest > 3. || wechselt > 5. {
                let s = if fest > 3. { &z[0].schlimm[0] } else { &z[1].schlimm[0] };
                aus.push(format!("  {clip} {ding} {hand}: fest {:.1}, 95: {fest:.1}; wechselt 95: {wechselt:.1} | {:.1} {}", mitte * 100., s.0 * 100., s.1));
            }
        }
        // Held by nobody at all.
        let mut frei: BTreeMap<(&String, &String), f32> = BTreeMap::new();
        for ((clip, ding, _), z) in self.griffe.iter_mut().filter(|g| !g.1[0].werte.is_empty()) {
            let m = teil(&mut z[0].werte, 50);
            let e = frei.entry((clip, ding)).or_insert(f32::MAX);
            *e = e.min(m);
        }
        for ((clip, ding), m) in frei.into_iter().filter(|x| x.1 > 0.05) {
            aus.push(format!("  ohne Hand: {clip} {ding} {:.0} cm", m * 100.));
        }
        aus.push("DINGE".into());
        let mut v: Vec<_> = self.dinge.iter().collect();
        v.sort_by_key(|x| std::cmp::Reverse(x.1.werte.len()));
        for (name, z) in v.into_iter().take(40) {
            aus.push(format!("  {:4} {name} {:.0} | {}", z.werte.len(), z.schlimm[0].0, z.schlimm[0].1));
        }
        for s in self.spuren.values_mut() {
            if let Some(f) = s.fuehler.as_mut().filter(|f| f.is_instance_valid()) {
                f.queue_free();
            }
        }
        aus
    }
}
