//! Carts on their way and at rest: pushed by hand or drawn behind an ox. The forms are in zimmerei::zier, the ways in regeln::karren.
//! Each wheel turns by the ground it covers, forwards and backwards, the load lies packed on the bed, and the fists have the shafts.
use crate::formen::{Stoffe, lage, netz, richtung, sicht};
use crate::haeuser::{Haeuser, geraet, warenbild};
use crate::hof::{FERN, Hoefe};
use crate::tiere::Tiere;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::*;
use godot::prelude::*;
use regeln::leute::{Fuhre, Haltung, Mensch, Rolle, Tun, Wirkung};
use regeln::{Art, Ort, Ware, Welt, abstand};
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI};
use zimmerei::{Zier, ziere};

/// What lies on a cart: one kind, or a few of a trader's, each on its own part of the bed.
type Fracht = [Option<(Ware, u16)>; 3];
/// What the picture has to know of a cart besides its form. One more kind is one more line, and one more arm in `art_von`.
#[derive(Clone, Copy)]
struct Sorte {
    zier: Zier,
    /// Where the axles are, along the cart, and how far the wheels stand to both sides.
    achsen: &'static [f32],
    spur: f32,
    /// Where it touches the ground at rest besides the wheels.
    stuetze: Option<f32>,
    /// The middle of the bed, with the height of its boards; half its width and length; the upper edge of the end boards.
    bett: [f32; 2],
    halb: [f32; 2],
    bord: f32,
}
const SORTEN: [Sorte; 3] = [
    Sorte { zier: Zier::Handkarren, achsen: &[-0.725], spur: 0.573, stuetze: Some(-0.32), bett: [0.62, -0.725], halb: [0.37, 0.5], bord: 1.235 },
    Sorte { zier: Zier::Ochsenkarren, achsen: &[-0.266, -1.436], spur: 0.851, stuetze: None, bett: [0.79, -0.851], halb: [0.645, 1.03], bord: 1.41 },
    Sorte { zier: Zier::Haendlerwagen, achsen: &[-0.266, -1.436], spur: 0.851, stuetze: None, bett: [0.79, -0.851], halb: [0.645, 1.03], bord: 1.41 },
];
/// A load is no higher than this above the boards: the pusher has to look over it.
const HOCH: f32 = 1.05;
/// The hub of the hand cart, and the place on the shafts where the hands are.
const ACHSE: Vector3 = Vector3::new(0., 0.389, -0.725);
const HOLM: Vector3 = Vector3::new(0., 0.734, 0.8);
/// The fists of somebody who stands there and holds it level, up and ahead.
const FAEUSTE: Vector2 = Vector2::new(0.76, 0.4);
/// From the pusher to the origin of his cart.
const VORAUS: f32 = 1.19;
/// The end of the shaft, seen from the wagon.
const JOCH: Vector3 = Vector3::new(0., 0.735, 0.86);
/// The cart of the travelling master among the parked ones, and what lies on it.
const WANDERER: (u32, usize) = (u32::MAX, 0);
const WERKZEUG: (Ware, u16) = (Ware::Bretter, 3);

fn sorte(z: Zier) -> &'static Sorte {
    SORTEN.iter().find(|s| s.zier == z).unwrap_or(&SORTEN[0])
}
fn art_von(m: &Mensch) -> Zier {
    match (m.fuhre, m.rolle) {
        (Fuhre::Karre, _) => Zier::Handkarren,
        (_, Rolle::Haendler(_)) => Zier::Haendlerwagen,
        _ => Zier::Ochsenkarren,
    }
}

/// What a trader has under his canvas: of most kinds he has little, three of them fill the wagon.
fn wagen_von(welt: &Welt, h: u32) -> Fracht {
    let Some(h) = welt.haendler.iter().find(|x| x.id == h) else { return Fracht::default() };
    let mut v: Vec<(Ware, u16)> = Ware::ALLE.iter().map(|&w| (w, h.wagen[w])).filter(|x| x.1 > 0).collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.1));
    let mut v = v.into_iter();
    std::array::from_fn(|_| v.next())
}

struct Rad {
    knoten: Gd<MeshInstance3D>,
    ort: Vector3,
    achse: Vector3,
    winkel: f32,
    /// Where its hub was in the last picture.
    war: Option<Vector3>,
}
struct Karren {
    zier: Zier,
    knoten: Gd<Node3D>,
    raeder: Vec<Rad>,
    /// Carries the load, which slides when the cart is tipped: one child for each kind.
    bett: Gd<Node3D>,
    geladen: Fracht,
    /// Lies on the shaft while the ox is in its stable.
    joch: Option<Gd<MeshInstance3D>>,
    /// Where the fists were in the last picture, and how far the shafts still are from them after the last change of grip.
    griff: Vector2,
    fehlt: Vector2,
    /// Middle and direction.
    ort: Ort,
    blick: f32,
    neigt: f32,
    /// How far it has rolled, for the jolts.
    weg: f32,
    /// On its way from the shed to the yoke.
    rollt: bool,
    /// Let go, it comes down on its legs: from where to where, and how far that is.
    sinkt: Option<(Transform3D, Transform3D, f32)>,
}
struct Form {
    netze: [Gd<ArrayMesh>; 2],
    raeder: Vec<(Gd<ArrayMesh>, Vector3, Vector3)>,
}
pub struct Wagen {
    wurzel: Gd<Node3D>,
    formen: HashMap<(Zier, u32), Form>,
    /// On their way, by whoever leads them.
    unterwegs: HashMap<u32, Karren>,
    /// At rest, by shed and place in it.
    steht: HashMap<(u32, usize), Karren>,
}

/// The ground under feet and wheels, with the floor of a cart shed and the ramp before it, and the flags of the store with their step.
pub fn grund(welt: &Welt, haeuser: &Haeuser, o: Ort) -> f32 {
    let boden = welt.boden_hoehe(o);
    let mut da = welt.bauten.iter().filter(|b| matches!(b.art, Art::Karrenschuppen | Art::Lager) && b.fertig() && abstand(b.ort, o) < 9.);
    da.find_map(|b| {
        let l = haeuser.alle.get(&b.id)?.lage;
        let p = l.affine_inverse() * Vector3::new(o[0], boden, o[1]);
        let [x, z] = b.art.plan().mass.map(|m| m / 2.);
        let y = if b.art == Art::Lager {
            let rand = (x - p.x.abs()).min(z - p.z.abs());
            let stufe = if p.x.abs() < zimmerei::STUFE[0] && p.z > 0. { zimmerei::STUFE[1] } else { 0. };
            // A wheel is not on a step at once, it climbs over the edge.
            let rauf = |weit: f32| weich(weit / 0.16 + 0.5);
            Some((zimmerei::STEINBODEN * rauf(rand)).max(stufe * rauf(z + 0.36 - p.z))).filter(|y| *y > 0.)
        } else if p.x.abs() < x && p.z.abs() < z {
            Some(zimmerei::DIELE)
        } else {
            zimmerei::auffahrt([p.x, p.z])
        }?;
        Some(boden.max(l.origin.y + y))
    })
    .unwrap_or(boden)
}
fn weich(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// Angle of a cart that is tipped up over its wheels, as the hands go in bewegung/folgen.py.
fn gekippt(u: f32) -> f32 {
    let q = [(0.1, 0.), (0.42, 1.), (0.5, 0.86), (0.58, 1.), (0.68, 0.97), (1., 0.)]
        .windows(2)
        .find(|w| u <= w[1].0)
        .map_or(0., |w| w[0].1 + (w[1].1 - w[0].1) * weich((u - w[0].0) / (w[1].0 - w[0].0)));
    0.02 + 0.36 * q
}
/// The load leaves the bed over its open front and stays on the ground while the cart comes down again.
fn rutscht(u: f32, winkel: f32) -> Transform3D {
    let (raus, faellt) = (weich((u - 0.3) / 0.36), weich((u - 0.46) / 0.2));
    let rad = Vector3::new(0., 0., ACHSE.z);
    let dreh =
        Transform3D::new(Basis::IDENTITY, rad) * Transform3D::new(Basis::from_axis_angle(Vector3::RIGHT, winkel * faellt), Vector3::ZERO) * Transform3D::new(Basis::IDENTITY, -rad);
    dreh * Transform3D::new(Basis::IDENTITY, Vector3::new(0., -0.62 * faellt, -1.25 * raus))
}
/// Mean height under a pair of wheels, and how far the ground leans there to the right of the cart.
fn unter(s: &Sorte, o: Ort, dreh: f32, grund: &dyn Fn(Ort) -> f32) -> (f32, f32) {
    let (si, co) = dreh.sin_cos();
    let y = |q: f32| grund([o[0] + q * co, o[1] - q * si]);
    let (r, l) = (y(s.spur), y(-s.spur));
    ((r + l) / 2., ((r - l) / (2. * s.spur)).atan().clamp(-0.3, 0.3))
}
/// Where a cart stands with nobody at it: on its wheels, and the hand cart on its legs besides. `w`: the way it goes.
fn aufgestellt(s: &Sorte, o: Ort, w: f32, grund: &dyn Fn(Ort) -> f32) -> Transform3D {
    let dreh = if s.stuetze.is_some() { w + PI } else { w };
    let (si, co) = dreh.sin_cos();
    let punkte = [s.achsen[0], *s.achsen.get(1).or(s.stuetze.as_ref()).unwrap_or(&s.achsen[0])];
    let [(a, qa), (b, qb)] = punkte.map(|z| unter(s, [o[0] + z * si, o[1] + z * co], dreh, grund));
    let steil = (a - b) / (punkte[0] - punkte[1]);
    let mut t = lage(o, a - steil * punkte[0], dreh);
    t.basis = t.basis * Basis::from_axis_angle(Vector3::RIGHT, -steil.atan()) * Basis::from_axis_angle(Vector3::BACK, (qa + qb) / 2.);
    t
}
/// A number from 0 to 1 that is always the same for the same piece.
fn los(i: usize) -> f32 {
    (i * 37 % 11) as f32 / 11.
}
/// Logs: side by side between the posts on the end boards, the next ones in the gaps, a little further out where nobody walks.
fn gestapelt(s: &Sorte, k: Aabb, n: usize) -> Vec<Transform3D> {
    let m = k.size;
    let quer = m.x > m.z;
    // The stubs of the branches do not count.
    let dick = m.y.min(m.x).min(m.z) * 0.88;
    let unten = ((2. * s.halb[0] + 0.08) / dick) as usize;
    let mut v = vec![];
    for lage in 0..2 {
        let reihe = unten.saturating_sub(lage).min(n - v.len());
        for i in 0..reihe {
            let wo = Vector3::new(
                (i as f32 - (unten - lage - 1) as f32 / 2.) * dick,
                s.bord + m.y / 2. + 0.85 * dick * lage as f32,
                s.bett[1] - 0.12 + (los(3 * v.len() + 1) - 0.5) * 0.16,
            );
            let dreh = Basis::from_axis_angle(Vector3::UP, if quer { FRAC_PI_2 } else { 0. } + if v.len() % 2 == 1 { PI } else { 0. } + (los(v.len()) - 0.5) * 0.03);
            v.push(Transform3D::new(dreh, wo - dreh * k.center()));
        }
    }
    v
}
/// Where up to `n` pieces lie that are as big as `k`: side by side and one behind the other, then the next layer.
/// Wares that are added later find their places by themselves.
fn gepackt(s: &Sorte, k: Aabb, lang: bool, ware: Ware, n: usize) -> Vec<Transform3D> {
    let [hx, hz] = s.halb;
    let m = k.size;
    let gedreht = |d: bool| if d { (m.z, m.x) } else { (m.x, m.z) };
    // A little into each other goes with sacks and baskets.
    let raster = |d: bool| {
        let (x, z) = gedreht(d);
        let zahl = |platz: f32, dick: f32| ((2. * platz * 1.12 / dick) as usize).max(1);
        let (nx, nz) = (zahl(hx, x), if lang { 1 } else { zahl(hz, z) });
        let ort = move |i: usize, zahl: usize, platz: f32, dick: f32| {
            let schritt = if zahl > 1 { (dick * 1.03).min((2. * platz - dick).max(0.) / (zahl - 1) as f32) } else { 0. };
            (i as f32 - (zahl - 1) as f32 / 2.) * schritt
        };
        let mut v = vec![];
        for j in 0..nz {
            v.extend((0..nx).map(|i| [ort(i, nx, hx, x), ort(j, nz, hz, z)]));
        }
        v
    };
    // Round things that are too wide for two rows stand in a zigzag.
    let zickzack = || {
        let dick = (m.x + m.z) / 2. * 0.96;
        let quer = (2. * hx - dick).clamp(0., dick);
        // Clear of the last one and of the one before it on the same side.
        let schritt = (dick * dick - quer * quer).sqrt().max(dick / 2.);
        let zahl = 1 + ((2. * hz * 1.05 - dick) / schritt).max(0.) as usize;
        (0..zahl).map(|i| [quer * (0.5 - (i % 2) as f32), (i as f32 - (zahl - 1) as f32 / 2.) * schritt]).collect::<Vec<_>>()
    };
    let laengs = if lang { m.x > m.z } else { raster(true).len() > raster(false).len() };
    let mut flach = raster(laengs);
    if !lang && m.y > 0.2 && (0.75..1.34).contains(&(m.x / m.z)) {
        let z = zickzack();
        if z.len() > flach.len() {
            flach = z;
        }
    }
    let lagen = ((HOCH - if lang { s.bord - s.bett[0] } else { 0. }) / m.y).max(1.) as usize;
    let mitte = k.center();
    let voll = flach.len();
    let n = n.min(voll * lagen);
    (0..n)
        .map(|i| {
            let (lage, dort) = (i / voll, i % voll);
            // A layer that does not get full is heaped up in the middle.
            let rest = (n - lage * voll).min(voll);
            let mut v = flach.clone();
            if rest < voll {
                v.sort_by(|a, b| (a[1].abs() + a[0].abs() * 0.1).total_cmp(&(b[1].abs() + b[0].abs() * 0.1)));
                // Whatever lies on a gap is held on both sides.
                if rest == 1 {
                    v[0] = [0., v[0][1]];
                }
            }
            let [x, z] = v[dort];
            let krumm = (los(i + ware as usize) - 0.5) * if lang { 0.05 } else { 0.16 };
            // Every other one lies the other way round.
            let um = if (i + lage) % 2 == 1 && !lang { PI } else { 0. };
            let dreh = Basis::from_axis_angle(Vector3::UP, if laengs { FRAC_PI_2 } else { 0. } + um + krumm);
            let boden = if lang { s.bord } else { s.bett[0] };
            let soll = Vector3::new(x, boden + m.y * (0.5 + 0.97 * lage as f32), s.bett[1] + z + (los(i * 3 + 1) - 0.5) * if lang { 0.14 } else { 0.03 });
            Transform3D::new(dreh, soll - dreh * mitte)
        })
        .collect()
}

impl Karren {
    /// Puts on the bed what is carried.
    fn laden(&mut self, fracht: Fracht) {
        if self.geladen == fracht {
            return;
        }
        self.geladen = fracht;
        self.bett.get_children().iter_shared().for_each(|mut k| k.queue_free());
        let s = sorte(self.zier);
        let teile = fracht.iter().flatten().count() as f32;
        for (i, &(w, n)) in fracht.iter().flatten().enumerate() {
            let Some(mesh) = geraet(warenbild(w)) else { continue };
            let teil = Sorte { halb: [s.halb[0], s.halb[1] / teile], bett: [s.bett[0], s.bett[1] + ((i as f32 + 0.5) / teile * 2. - 1.) * s.halb[1]], ..*s };
            let k = mesh.get_aabb();
            // Longer than the bed: it lies on the end boards and looks out behind and in front.
            let lang = k.size.x.max(k.size.z) > 2. * s.halb[1] + 0.12;
            let v = if lang && k.size.y > 0.2 { gestapelt(s, k, n as usize) } else { gepackt(if lang { s } else { &teil }, k, lang, w, n as usize) };
            let mut mm = MultiMesh::new_gd();
            mm.set_transform_format(TransformFormat::TRANSFORM_3D);
            mm.set_mesh(&mesh);
            mm.set_instance_count(v.len() as i32);
            v.into_iter().enumerate().for_each(|(i, t)| mm.set_instance_transform(i as i32, t));
            let mut m = MultiMeshInstance3D::new_alloc();
            m.set_multimesh(&mm);
            sicht(&m, 0., 110.);
            self.bett.add_child(&m);
        }
    }
    /// Moves it there, and turns each wheel by as much ground as it has covered itself.
    fn stelle(&mut self, t: Transform3D) {
        let neigt = t.basis.col_c().y.clamp(-1., 1.).asin();
        for r in &mut self.raeder {
            let hier = t * r.ort;
            let d = r.war.map_or(Vector3::ZERO, |w| hier - w);
            r.war = Some(hier);
            // Tipped over its hubs the cart turns, its wheels stand.
            r.winkel += neigt - self.neigt;
            if d.length_squared() < 1. {
                r.winkel += d.dot(t.basis * r.achse.cross(Vector3::UP)) / r.ort.y.max(0.2);
            }
            r.winkel = r.winkel.rem_euclid(std::f32::consts::TAU);
            r.knoten.set_basis(Basis::from_axis_angle(r.achse, r.winkel));
        }
        self.neigt = neigt;
        self.ort = [t.origin.x, t.origin.z];
        self.knoten.set_transform(t);
    }
    /// Behind the ox the shaft reaches from the axle to the yoke; the cart swings in behind.
    fn gezogen(&mut self, m: &Mensch, (o, b): (Ort, f32), grund: &dyn Fn(Ort) -> f32, dt: f32) -> Transform3D {
        let joch = [o[0] - 0.75 * b.sin(), o[1] - 0.75 * b.cos()];
        // The rules lead the wagon round posts and fences.
        if let Some([_, w]) = m.zug.filter(|_| !self.rollt && m.tempo > 0.) {
            let u = if abstand(w, self.ort) > 9. { 1. } else { (8. * dt).min(1.) };
            self.ort = [0, 1].map(|i| self.ort[i] + (w[i] - self.ort[i]) * u);
        }
        let d = [joch[0] - self.ort[0], joch[1] - self.ort[1]];
        let l = d[0].hypot(d[1]).max(0.01);
        self.blick = d[0].atan2(d[1]);
        // Fresh from the shed it rolls up to the yoke.
        let r = if self.rollt && l < 9. { (l - 3. * dt).max(1.474) } else { 1.474 };
        self.rollt &= r > 1.474;
        aufgestellt(sorte(self.zier), [joch[0] - d[0] / l * r, joch[1] - d[1] / l * r], self.blick, grund)
    }
    /// The fists have the shafts, and the wheels find the ground ahead of them, uphill and down.
    fn geschoben(&mut self, p: Vector3, b: f32, faeuste: Option<Vector2>, grund: &dyn Fn(Ort) -> f32, dt: f32) -> Transform3D {
        let s = sorte(self.zier);
        let soll = faeuste.unwrap_or(FAEUSTE);
        // Hands that let go here and take hold there leave the cart behind for a moment, otherwise it hangs on them.
        if (soll - self.griff).length() > 0.05 + 2.5 * dt {
            self.fehlt += self.griff - soll;
        }
        self.griff = soll;
        self.fehlt *= (-9. * dt).exp();
        let griff = soll + self.fehlt;
        let (si, co) = b.sin_cos();
        let arm = Vector2::new(HOLM.y - ACHSE.y, HOLM.z - ACHSE.z);
        let hand = p.y + griff.x;
        let (mut vor, mut y, mut quer) = (arm.y, 0., 0.);
        for _ in 0..3 {
            let l = griff.y + vor;
            (y, quer) = unter(s, [p.x + l * si, p.z + l * co], b + PI, grund);
            y += ACHSE.y;
            vor = (arm.length_squared() - (hand - y).powi(2)).max(0.5).sqrt();
        }
        let l = griff.y + vor;
        self.blick = b;
        // Clods and stones: a little of each wheel for itself.
        let holpert = ((self.weg * 5.3).sin() + (self.weg * 13.1).sin()) * 0.004;
        let mut t = lage([p.x, p.z], 0., b + PI);
        t.basis = t.basis * Basis::from_axis_angle(Vector3::RIGHT, arm.x.atan2(arm.y) - (hand - y).atan2(vor)) * Basis::from_axis_angle(Vector3::BACK, quer + holpert);
        t.origin = Vector3::new(p.x + l * si, y, p.z + l * co) - t.basis * ACHSE;
        t
    }
}

impl Wagen {
    pub fn neu(wurzel: &Gd<Node3D>) -> Self {
        Self { wurzel: wurzel.clone(), formen: HashMap::new(), unterwegs: HashMap::new(), steht: HashMap::new() }
    }
    fn baue(&mut self, zier: Zier, saat: u32, stoffe: &Stoffe, (ort, blick): (Ort, f32)) -> Karren {
        let form = self.formen.entry((zier, saat % 3)).or_insert_with(|| {
            let bau = ziere(zier, saat as u64 % 3);
            let raeder = bau.dreht.iter().map(|d| (netz(&d.netz, stoffe), Vector3::from_array(d.ort), richtung(Vector3::from_array(d.achse), Vector3::RIGHT))).collect();
            Form { netze: [netz(&bau.nah, stoffe), netz(&bau.fern, stoffe)], raeder }
        });
        let mut k = Node3D::new_alloc();
        Hoefe::paar(&mut k, [&form.netze[0], &form.netze[1]], FERN);
        let raeder = form
            .raeder
            .iter()
            .enumerate()
            .map(|(i, (n, ort, achse))| {
                let mut r = MeshInstance3D::new_alloc();
                r.set_mesh(n);
                r.set_position(*ort);
                sicht(&r, 0., 150.);
                k.add_child(&r);
                Rad { knoten: r, ort: *ort, achse: *achse, winkel: (saat as f32 * 1.7 + i as f32 * 2.3) % 6., war: None }
            })
            .collect();
        let bett = Node3D::new_alloc();
        k.add_child(&bett);
        let joch = geraet("joch").filter(|_| zier == Zier::Ochsenkarren).map(|mesh| {
            let mut j = MeshInstance3D::new_alloc();
            j.set_mesh(&mesh);
            j.set_transform(Transform3D::new(Basis::from_axis_angle(Vector3::RIGHT, FRAC_PI_2), JOCH));
            j.set_visible(false);
            sicht(&j, 0., 110.);
            k.add_child(&j);
            j
        });
        self.wurzel.add_child(&k);
        let rest = Vector2::ZERO;
        Karren { zier, knoten: k, raeder, bett, geladen: Fracht::default(), joch, griff: rest, fehlt: rest, ort, blick, neigt: 0., weg: 0., rollt: false, sinkt: None }
    }
    /// The wheels of every cart on its way, each where it touches the ground.
    pub fn raeder(&self, mut f: impl FnMut(crate::abdruck::Laeufer)) {
        for (id, k) in &self.unterwegs {
            let t = k.knoten.get_transform();
            // Behind an ox the hind wheels run in the tracks of the front ones.
            let hinten = k.raeder.iter().map(|r| r.ort.z).fold(f32::MAX, f32::min);
            for r in k.raeder.iter().filter(|r| r.ort.z < hinten + 0.1) {
                let ort = t * r.ort - Vector3::UP * r.ort.y;
                f(crate::abdruck::Laeufer {
                    wer: 1 << 40 | (*id as u64) << 1 | (r.ort.x < 0.) as u64,
                    sohle: crate::abdruck::Sohle::Rad,
                    gross: 1.,
                    ort,
                    blick: k.blick,
                    genau: false,
                });
            }
        }
    }
    /// Where a cart belongs in its shed: its origin and the way it looks.
    fn stand(welt: &Welt, b: &regeln::Bau, k: usize) -> (Ort, f32) {
        if b.art == Art::Karrenschuppen {
            let [hier, blick] = b.karrenbucht(k);
            let w = (blick[0] - hier[0]).atan2(blick[1] - hier[1]);
            // The hand cart stands in front of its pusher, the wagon behind the ox.
            ([hier[0] + VORAUS * w.sin(), hier[1] + VORAUS * w.cos()], w)
        } else {
            let [ochse, wagen] = welt.deichsel(b);
            (wagen, (ochse[0] - wagen[0]).atan2(ochse[1] - wagen[1]))
        }
    }
    /// Under a roof nothing gets wet and no snow falls.
    fn trocken(k: &mut Karren, ja: bool) {
        for mut m in k.knoten.find_children_ex("*").type_("GeometryInstance3D").owned(false).done().iter_shared().filter_map(|m| m.try_cast::<GeometryInstance3D>().ok()) {
            // The wares ask for one of them, whatever is built of timber for the other.
            m.set_instance_shader_parameter("trocken", &f32::from(ja).to_variant());
            m.set_instance_shader_parameter("schirm", &if ja { 9f32 } else { -99. }.to_variant());
        }
    }
    /// Whose way with the cart is over leaves it where it belongs.
    fn abstellen(&mut self, welt: &Welt, grund: &dyn Fn(Ort) -> f32) {
        let faehrt = |id: u32, k: &Karren| welt.wer(id).is_some_and(|m| m.fuhre != Fuhre::Hand && !m.lose && (k.zier == Zier::Handkarren) == (m.fuhre == Fuhre::Karre));
        let weg: Vec<u32> = self.unterwegs.iter().filter(|(id, k)| !faehrt(**id, k)).map(|(id, _)| *id).collect();
        for id in weg {
            let Some(mut k) = self.unterwegs.remove(&id) else { continue };
            let schuppen = if k.zier == Zier::Handkarren { Art::Karrenschuppen } else { Art::Ochsenstall };
            let da = welt.bauten.iter().filter(|b| b.fertig() && b.art == schuppen && k.zier != Zier::Haendlerwagen && abstand(b.ort, k.ort) < 16.);
            let frei = da.flat_map(|b| (0..b.karrenzahl()).map(move |n| (b, n))).filter(|(b, n)| !self.steht.contains_key(&(b.id, *n)));
            let weit = |(b, n): &(&regeln::Bau, usize)| abstand(Self::stand(welt, b, *n).0, k.ort);
            let Some((b, n)) = frei.min_by(|x, y| weit(x).total_cmp(&weit(y))) else {
                k.knoten.queue_free();
                continue;
            };
            k.laden(Fracht::default());
            if let Some(mut seil) = k.knoten.try_get_node_as::<Node>("Seil") {
                seil.queue_free();
            }
            if let Some(j) = &mut k.joch {
                j.set_visible(true);
            }
            if k.zier == Zier::Handkarren {
                let (o, w) = Self::stand(welt, b, n);
                k.sinkt = Some((k.knoten.get_transform(), aufgestellt(sorte(k.zier), o, w, grund), 0.));
                Self::trocken(&mut k, true);
            }
            self.steht.insert((b.id, n), k);
        }
    }
    /// Everything that stands in the sheds.
    fn parken(&mut self, welt: &Welt, stoffe: &Stoffe, grund: &dyn Fn(Ort) -> f32, dt: f32) {
        // After loading, a shed whose carter has the day off shows its cart as well.
        for b in welt.bauten.iter().filter(|b| b.fertig()) {
            for n in 0..b.karrenzahl() {
                if self.steht.contains_key(&(b.id, n)) || welt.karre_unterwegs(b, n) {
                    continue;
                }
                let art = if b.art == Art::Karrenschuppen { Zier::Handkarren } else { Zier::Ochsenkarren };
                let (o, w) = Self::stand(welt, b, n);
                let mut k = self.baue(art, b.id + n as u32, stoffe, (o, w));
                k.stelle(aufgestellt(sorte(art), o, w, grund));
                if let Some(j) = &mut k.joch {
                    j.set_visible(true);
                }
                Self::trocken(&mut k, art == Zier::Handkarren);
                self.steht.insert((b.id, n), k);
            }
        }
        // The travelling master leaves his beside the site for as long as he stays, and nobody touches it.
        if let Some((o, w)) = welt.baumeister.da.as_ref().and_then(|g| g.karren).filter(|_| !self.steht.contains_key(&WANDERER)) {
            let vorn = [o[0] + VORAUS * w.sin(), o[1] + VORAUS * w.cos()];
            let mut k = self.baue(Zier::Handkarren, 0, stoffe, (vorn, w));
            k.stelle(aufgestellt(sorte(Zier::Handkarren), vorn, w, grund));
            k.laden([Some(WERKZEUG), None, None]);
            self.steht.insert(WANDERER, k);
        }
        self.steht.retain(|(id, n), k| {
            let da = if *id == WANDERER.0 { welt.baumeister.da.is_some() } else { welt.bau(*id).is_some_and(|b| b.fertig() && *n < b.karrenzahl()) };
            if !da {
                k.knoten.queue_free();
            }
            if let Some((von, bis, t)) = k.sinkt {
                let t = t + dt / 0.55;
                k.stelle(crate::formen::dazwischen(&von, &bis, weich(t)));
                k.sinkt = (t < 1.).then_some((von, bis, t));
            }
            da
        });
    }
    /// The cart for somebody who has just taken hold of one: the nearest that stands there, else a new one.
    fn nimm(&mut self, welt: &Welt, m: &Mensch, stoffe: &Stoffe, ochse: Option<(Ort, f32)>) -> Karren {
        let art = art_von(m);
        let weit = |k: &Karren| abstand(k.ort, m.ort);
        let da = self.steht.iter().filter(|(_, k)| k.zier == art && weit(k) < 9.).min_by(|x, y| weit(x.1).total_cmp(&weit(y.1))).map(|(id, _)| *id);
        let mut k = match da.and_then(|id| self.steht.remove(&id)) {
            Some(k) => Karren { rollt: true, sinkt: None, ..k },
            None => {
                let (o, b) = ochse.unwrap_or((m.ort, m.blick));
                self.baue(art, m.id, stoffe, ([o[0] - 2.3 * b.sin(), o[1] - 2.3 * b.cos()], b))
            }
        };
        // The carter's own place stays empty as long as he is out, even if he has taken hold far away from it.
        if let Some(b) = m.arbeit.and_then(|b| welt.bau(b))
            && let Some(mut k) = self.steht.remove(&(b.id, welt.welche_bucht(b, m.id)))
        {
            k.knoten.queue_free();
        }
        // The shafts come up from where they rest.
        k.griff = Vector2::new(HOLM.y, VORAUS - HOLM.z);
        k.fehlt = Vector2::ZERO;
        if let Some(j) = &mut k.joch {
            j.set_visible(false);
        }
        if m.fuhre == Fuhre::Ochse {
            crate::leute::seil(&mut k.knoten, &format!("joch_{}", m.id));
        }
        Self::trocken(&mut k, false);
        k
    }
    pub fn zeige(&mut self, welt: &Welt, haeuser: &Haeuser, tiere: &Tiere, leute: &crate::leute::Leute, dt: f32) {
        let grund = |o: Ort| grund(welt, haeuser, o);
        self.abstellen(welt, &grund);
        for m in welt.leute.iter().filter(|m| m.fuhre != Fuhre::Hand && !m.lose) {
            let ochse = tiere.ochse(m.id);
            if !self.unterwegs.contains_key(&m.id) {
                let k = self.nimm(welt, m, &haeuser.stoffe, ochse);
                self.unterwegs.insert(m.id, k);
            }
            let Some(k) = self.unterwegs.get_mut(&m.id) else { continue };
            // Taking on, the goods come into sight in front of the cart as soon as it is tipped.
            let kippt = leute.kippt(m.id).filter(|_| m.fuhre == Fuhre::Karre && m.haltung != Haltung::Stehen).map(|u| (u, m.traegt.is_none()));
            let traegt = m.traegt.or_else(|| match m.plan.front() {
                Some(Tun::Tu(Haltung::Heben, _, Wirkung::Nimm(_, w, n))) if kippt.is_some_and(|k| k.0 > 0.44) => Some((*w, *n)),
                _ if welt.ist_meister(m.id) => Some(WERKZEUG),
                _ => None,
            });
            k.bett.set_transform(kippt.map_or(Transform3D::IDENTITY, |(u, holt)| rutscht(if holt { 1. - u } else { u }, gekippt(u))));
            let alt = k.ort;
            let t = match ochse.filter(|_| m.fuhre == Fuhre::Ochse) {
                Some(o) => k.gezogen(m, o, &grund, dt),
                None => {
                    let p = leute.ort(m.id).unwrap_or(Vector3::new(m.ort[0], grund(m.ort), m.ort[1]));
                    k.geschoben(p, leute.blick(m.id).unwrap_or(m.blick), leute.faeuste(m.id), &grund, dt)
                }
            };
            k.stelle(t);
            k.weg = (k.weg + abstand(alt, k.ort)) % 1000.;
            k.laden(match m.rolle {
                Rolle::Haendler(h) => wagen_von(welt, h),
                _ => [traegt, None, None],
            });
        }
        self.parken(welt, &haeuser.stoffe, &grund, dt);
    }
}

#[test]
fn die_ladung_liegt_auf_dem_wagen() {
    // Footprints as they come out of the workshop: sack, basket, boulder, bale, spears, plank, log.
    let kisten = [[0.36, 0.48, 0.38], [0.48, 0.39, 0.46], [0.46, 0.24, 0.32], [0.44, 0.3, 0.34], [0.52, 0.14, 0.28], [1.34, 0.06, 0.2], [0.27, 0.27, 2.4]];
    for (s, m) in SORTEN.iter().flat_map(|s| kisten.map(|m| (s, m))) {
        let k = Aabb::new(Vector3::new(0.1, -0.05, -0.3), Vector3::from_array(m));
        let lang = m[0].max(m[2]) > 2. * s.halb[1] + 0.12;
        for n in [1, 4, 8, 16] {
            let v = if lang && m[1] > 0.2 { gestapelt(s, k, n) } else { gepackt(s, k, lang, Ware::Korn, n) };
            assert!(!v.is_empty() && v.len() >= n.min(4), "{:?} {m:?} {n}: nur {}", s.zier, v.len());
            for (i, t) in v.iter().enumerate() {
                let b = *t * k;
                assert!(b.position.x > -s.halb[0] - 0.1 && b.end().x < s.halb[0] + 0.1, "{:?} {m:?} steckt in der Bordwand: {b:?}", s.zier);
                assert!(b.position.y > s.bett[0] - 0.01, "{:?} {m:?} steckt im Boden", s.zier);
                for u in &v[..i] {
                    let d = (*t * k.center() - *u * k.center()).abs();
                    assert!(d.length() > 0.55 * m[1].min(m[0].min(m[2])), "{:?} {m:?}: zwei liegen ineinander", s.zier);
                }
            }
        }
    }
}
/// Left and right are the same in the rules, in the workshop and in the picture.
#[test]
fn die_buchten_passen_zum_schuppen() {
    assert_eq!((regeln::karren::BUCHT, regeln::karren::EINGESTELLT), (zimmerei::BUCHT, zimmerei::EINGESTELLT));
    assert!((regeln::karren::RAD - VORAUS + ACHSE.z).abs() < 0.01);
}
