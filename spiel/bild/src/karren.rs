//! Carts on their way and at rest: pushed by hand or drawn behind an ox. The forms are in zimmerei::zier, the ways in regeln::karren.
//! Each wheel turns by the ground it covers, forwards and backwards, the load lies packed on the bed, and the fists have the shafts.
use crate::formen::{Stoffe, lage, netz, richtung, sicht};
use crate::haeuser::{Bett, Haeuser, auf_dem_wagen, geraet, in_reihe, warenbild};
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

/// What the picture has to know of a cart besides its form. One more kind is one more line, and one more arm in `art_von`.
#[derive(Clone, Copy)]
struct Sorte {
    zier: Zier,
    /// Where the axles are, along the cart, and how far the wheels stand to both sides.
    achsen: &'static [f32],
    spur: f32,
    /// Where it touches the ground at rest besides the wheels.
    stuetze: Option<f32>,
    /// The middle of the floor between the boards as `zimmerei::zier::wagen` builds them, and what room there is above it.
    boden: Vector3,
    bett: Bett,
}
const SORTEN: [Sorte; 3] = [
    Sorte { zier: Zier::Handkarren, achsen: &[-0.725], spur: 0.573, stuetze: Some(-0.32), boden: Vector3::new(0., 0.617, -0.725), bett: [0.74, 1.02, 1.05] },
    Sorte { zier: Zier::Ochsenkarren, achsen: &[-0.266, -1.436], spur: 0.851, stuetze: None, boden: Vector3::new(0., 0.79, -0.851), bett: [1.3, 2.08, 1.25] },
    Sorte { zier: Zier::Haendlerwagen, achsen: &[-0.266, -1.436], spur: 0.851, stuetze: None, boden: Vector3::new(0., 0.79, -0.851), bett: [1.3, 2.08, 1.25] },
];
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
    /// The load, which slides when the cart is tipped.
    ladung: Gd<MultiMesh>,
    bett: Gd<MultiMeshInstance3D>,
    geladen: Option<(Ware, u16)>,
    /// What a trader has on his wagon, heap by heap.
    auslage: (Vec<(Ware, u16)>, Vec<Gd<MultiMeshInstance3D>>),
    laterne: Option<Wagenlaterne>,
    /// Before the ox while it stands, and how much of it is there.
    heu: Option<Heu>,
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
/// Thrown down before the ox. It eats of it, and what is left when the wagon has gone lies a while longer.
struct Heu {
    knoten: Gd<Node3D>,
    menge: f32,
    liegt: bool,
}
/// On its arm beside the driver's end of the bed.
struct Wagenlaterne {
    knoten: Gd<MeshInstance3D>,
    glas: Gd<MeshInstance3D>,
    licht: Gd<OmniLight3D>,
    schwung: f32,
}
impl Wagenlaterne {
    fn neu(k: &mut Gd<Node3D>) -> Option<Self> {
        let mut knoten = MeshInstance3D::new_alloc();
        knoten.set_mesh(&geraet("laterne")?);
        knoten.set_position(Vector3::from_array(zimmerei::LATERNENARM));
        sicht(&knoten, 0., 90.);
        let (mut glas, licht) = (crate::leute::nachtglas(), crate::leute::nachtlaterne());
        glas.set_visible(false);
        knoten.add_child(&glas);
        knoten.add_child(&licht);
        k.add_child(&knoten);
        Some(Self { knoten, glas, licht, schwung: 0. })
    }
    /// It swings with the road below the wheels, and hangs still when they do.
    fn zeige(&mut self, hell: f32, weg: f32, dt: f32) {
        self.schwung += (weg / dt.max(0.001) - self.schwung) * (2. * dt).min(1.);
        self.knoten.set_rotation(if self.schwung > 0.01 {
            let t = godot::classes::Time::singleton().get_ticks_msec() as f32 * 0.001;
            Vector3::new(0.11 * (t * 4.9).sin(), 0., 0.08 * (t * 3.7).sin()) * self.schwung.min(1.)
        } else {
            Vector3::ZERO
        });
        let an = hell > 0.03;
        if an != self.glas.is_visible() {
            self.glas.set_visible(an);
            self.licht.set_visible(an);
        }
        if an {
            self.licht.set_param(light_3d::Param::ENERGY, 2.2 * hell);
        }
    }
}
pub struct Wagen {
    wurzel: Gd<Node3D>,
    formen: HashMap<(Zier, u64), Form>,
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
/// An ox cart nobody is going to move, for whoever draws it himself.
pub fn abgestellt(o: Ort, w: f32, grund: &dyn Fn(Ort) -> f32) -> Transform3D {
    aufgestellt(sorte(Zier::Ochsenkarren), o, w, grund)
}
impl Karren {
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
    fn baue(&mut self, zier: Zier, saat: u64, stoffe: &Stoffe, (ort, blick): (Ort, f32)) -> Karren {
        // The wagon of a trader is known by its cover, not by chance.
        let saat = saat % if zier == Zier::Haendlerwagen { zimmerei::PLANENARTEN } else { 3 };
        let form = self.formen.entry((zier, saat)).or_insert_with(|| {
            let bau = ziere(zier, saat);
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
        let mut ladung = MultiMesh::new_gd();
        ladung.set_transform_format(TransformFormat::TRANSFORM_3D);
        let mut bett = MultiMeshInstance3D::new_alloc();
        bett.set_multimesh(&ladung);
        sicht(&bett, 0., 110.);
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
        let laterne = (zier != Zier::Handkarren).then(|| Wagenlaterne::neu(&mut k)).flatten();
        self.wurzel.add_child(&k);
        let rest = Vector2::ZERO;
        Karren {
            zier,
            knoten: k,
            raeder,
            ladung,
            bett,
            geladen: None,
            auslage: (vec![], vec![]),
            laterne,
            heu: None,
            joch,
            griff: rest,
            fehlt: rest,
            ort,
            blick,
            neigt: 0.,
            weg: 0.,
            rollt: false,
            sinkt: None,
        }
    }
    /// The wheels of every cart on its way, each where it touches the ground.
    pub fn raeder(&self, mut f: impl FnMut(crate::abdruck::Laeufer)) {
        for (id, k) in &self.unterwegs {
            let t = k.knoten.get_transform();
            // Behind an ox the hind wheels run in the tracks of the front ones: those only splash.
            let hinten = k.raeder.iter().map(|r| r.ort.z).fold(f32::MAX, f32::min);
            for r in &k.raeder {
                let vorn = r.ort.z >= hinten + 0.1;
                let ort = t * r.ort - Vector3::UP * r.ort.y;
                f(crate::abdruck::Laeufer {
                    wer: 1 << 40 | (*id as u64) << 2 | (vorn as u64) << 1 | (r.ort.x < 0.) as u64,
                    sohle: crate::abdruck::Sohle::Rad,
                    gross: 1.,
                    ort,
                    blick: k.blick,
                    genau: vorn,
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
            if let Some(mut h) = k.heu.take() {
                h.knoten.queue_free();
            }
            if let Some(l) = &mut k.laterne {
                l.zeige(0., 0., 1.);
            }
            let schuppen = if k.zier == Zier::Handkarren { Art::Karrenschuppen } else { Art::Ochsenstall };
            let da = welt.bauten.iter().filter(|b| b.fertig() && b.art == schuppen && k.zier != Zier::Haendlerwagen && abstand(b.ort, k.ort) < 16.);
            let frei = da.flat_map(|b| (0..b.karrenzahl()).map(move |n| (b, n))).filter(|(b, n)| !self.steht.contains_key(&(b.id, *n)));
            let weit = |(b, n): &(&regeln::Bau, usize)| abstand(Self::stand(welt, b, *n).0, k.ort);
            let Some((b, n)) = frei.min_by(|x, y| weit(x).total_cmp(&weit(y))) else {
                k.knoten.queue_free();
                continue;
            };
            laden(&mut k, None);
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
                let mut k = self.baue(art, b.id as u64 + n as u64, stoffe, (o, w));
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
            laden(&mut k, Some(WERKZEUG));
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
                self.baue(art, if art == Zier::Haendlerwagen { gast(welt, m) as u64 } else { m.id as u64 }, stoffe, ([o[0] - 2.3 * b.sin(), o[1] - 2.3 * b.cos()], b))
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
    pub fn zeige(&mut self, welt: &Welt, haeuser: &Haeuser, tiere: &Tiere, leute: &crate::leute::Leute, abend: f32, spielt: f32, dt: f32) {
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
            let kippt = leute.kippt(m.id).filter(|_| m.fuhre == Fuhre::Karre && m.haltung != Haltung::Stehen).map(|u| (u, m.traegt().is_none()));
            let traegt = m.traegt().or_else(|| match m.plan().front() {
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
            let weg = abstand(alt, k.ort);
            k.weg = (k.weg + weg) % 1000.;
            laden(k, traegt);
            if let Rolle::Haendler(id) = m.rolle {
                match welt.haendler.iter().find(|h| h.id == id) {
                    Some(h) => auslegen(k, &h.wagen),
                    // On the road home it is still on there, and after loading half of what such a one brings.
                    None if k.auslage.0.is_empty() => {
                        let mut rest = regeln::Vorrat::default();
                        regeln::markt::Gast::ALLE.into_iter().find(|g| *g as usize == gast(welt, m)).into_iter().flat_map(|g| g.bringt()).for_each(|&(w, n)| rest[w] = n / 2);
                        auslegen(k, &rest);
                    }
                    None => {}
                }
            }
            let rastet = ochse.filter(|_| crate::tiere::rastet(welt, m));
            if k.heu.is_none()
                && let Some((o, b)) = rastet
            {
                let ort = [o[0] + crate::tiere::HEUWEIT * b.sin(), o[1] + crate::tiere::HEUWEIT * b.cos()];
                let (heu, mut h) = (ziere(Zier::Futterheu, 0), Node3D::new_alloc());
                Hoefe::paar(&mut h, [&netz(&heu.nah, &haeuser.stoffe), &netz(&heu.fern, &haeuser.stoffe)], FERN);
                h.set_transform(lage(ort, welt.boden_hoehe(ort), b));
                self.wurzel.add_child(&h);
                k.heu = Some(Heu { knoten: h, menge: 0.02, liegt: false });
            }
            if let Some(h) = &mut k.heu {
                h.menge += spielt
                    * match (rastet.is_some(), h.liegt) {
                        (true, false) => 0.5,
                        (true, true) if h.menge > 0.4 => -0.0012,
                        (true, true) => 0.,
                        _ => -0.03,
                    };
                h.liegt |= h.menge >= 1.;
                if h.menge <= 0.01 {
                    h.knoten.queue_free();
                    k.heu = None;
                } else {
                    let v = Vector3::new(h.menge.sqrt(), h.menge, h.menge.sqrt()) * 0.9;
                    if (h.knoten.get_scale() - v).length() > 0.004 {
                        h.knoten.set_scale(v);
                    }
                }
            }
            if let Some(l) = &mut k.laterne {
                // He puts it out before he goes to bed.
                l.zeige(if m.drin.is_none() { abend } else { 0. }, weg, spielt);
            }
        }
        self.parken(welt, &haeuser.stoffe, &grund, dt);
    }
}

/// Whose wagon it is, even when he has left the market and is on the road.
fn gast(welt: &Welt, m: &regeln::leute::Mensch) -> usize {
    match m.rolle {
        Rolle::Haendler(id) => welt.haendler.iter().find(|h| h.id == id).map_or(m.gesicht.saturating_sub(200) as usize, |h| h.gast as usize),
        _ => 0,
    }
}
/// The goods below the cover: a heap for each kind, higher the more there is of it.
fn auslegen(k: &mut Karren, wagen: &regeln::Vorrat) {
    // Two sides and four lengths, and what is long goes on top.
    const PLAETZE: usize = 8;
    let lang = |w: Ware| matches!(w, Ware::Stamm | Ware::Bretter);
    // One thing for three loads, two high at most, so that all of it finds its place.
    let da: Vec<(Ware, u16)> = Ware::ALLE.into_iter().filter(|w| wagen[*w] > 0).map(|w| (w, wagen[w].div_ceil(3).min(if lang(w) { 4 } else { 6 }))).collect();
    if k.auslage.0 == da {
        return;
    }
    k.auslage.1.drain(..).for_each(|mut m| m.queue_free());
    let oben = da.iter().any(|x| lang(x.0));
    let (mut platz, hoch) = (0, if oben { 1 } else { 2 });
    for &(w, n) in &da {
        let Some(mesh) = geraet(warenbild(w)) else { continue };
        let n = n as usize;
        let hoehe = mesh.get_aabb().size.y;
        let mut lagen = vec![];
        for i in 0..n {
            if lang(w) {
                let mut q = Transform3D::new(Basis::from_axis_angle(Vector3::UP, std::f32::consts::FRAC_PI_2), Vector3::ZERO) * in_reihe(w, i);
                q.origin += Vector3::new(0., 1.24, -0.85);
                lagen.push(q);
                continue;
            }
            let p = platz + i / hoch;
            if p >= PLAETZE {
                break;
            }
            // Only turned as in a pile: its height is counted here.
            let y = 0.8 + in_reihe(w, 0).origin.y + (i % hoch) as f32 * hoehe * 0.86;
            lagen.push(Transform3D::new(in_reihe(w, i).basis, Vector3::new([-0.33, 0.33][p % 2], y, -1.6 + 0.5 * (p / 2) as f32)));
        }
        if !lang(w) {
            platz += n.div_ceil(hoch);
        }
        let mut mm = MultiMesh::new_gd();
        mm.set_transform_format(TransformFormat::TRANSFORM_3D);
        mm.set_mesh(&mesh);
        mm.set_instance_count(lagen.len() as i32);
        lagen.iter().enumerate().for_each(|(i, t)| mm.set_instance_transform(i as i32, *t));
        let mut mk = MultiMeshInstance3D::new_alloc();
        mk.set_multimesh(&mm);
        sicht(&mk, 0., 60.);
        k.knoten.add_child(&mk);
        k.auslage.1.push(mk);
    }
    k.auslage.0 = da;
}
/// Puts on the bed of the cart what its driver carries.
fn laden(k: &mut Karren, traegt: Option<(Ware, u16)>) {
    if k.geladen == traegt {
        return;
    }
    k.geladen = traegt;
    k.ladung.set_instance_count(0);
    let Some((ware, n)) = traegt else { return };
    let Some(mesh) = geraet(warenbild(ware)) else { return };
    k.ladung.set_mesh(&mesh);
    let s = sorte(k.zier);
    let plaetze = auf_dem_wagen(ware, mesh.get_aabb(), s.bett, n as usize);
    k.ladung.set_instance_count(plaetze.len() as i32);
    for (i, mut t) in plaetze.into_iter().enumerate() {
        t.origin += s.boden;
        k.ladung.set_instance_transform(i as i32, t);
    }
}
/// Left and right are the same in the rules, in the workshop and in the picture.
#[test]
fn die_buchten_passen_zum_schuppen() {
    assert_eq!((regeln::karren::BUCHT, regeln::karren::EINGESTELLT), (zimmerei::BUCHT, zimmerei::EINGESTELLT));
    assert!((regeln::karren::RAD - VORAUS + ACHSE.z).abs() < 0.01);
}

impl Wagen {
    pub fn benenne(&self, r: &mut crate::benennen::Strahl) {
        for k in self.unterwegs.values().chain(self.steht.values()) {
            let mut t = k.knoten.get_transform();
            let klein = k.zier == Zier::Handkarren;
            t.origin -= t.basis * Vector3::BACK * if klein { 0.72 } else { 0.85 };
            let (name, m) = match k.zier {
                Zier::Handkarren => ("Handkarren", [1.25, 1.05, 1.45]),
                Zier::Haendlerwagen => ("Händlerwagen", [1.95, 2.5, 2.7]),
                _ => ("Ochsenkarren", [1.95, 1.55, 2.55]),
            };
            r.ding(t, m, || crate::benennen::wort(name, "karre"));
        }
    }
}
