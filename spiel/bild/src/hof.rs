//! Yards, carts and graves: everything that is neither house nor good.
use crate::formen::{Einsaetze, Rohflaeche, Stoffe, lage, netz, rohnetz, sicht};
use crate::haeuser::{Haeuser, Qualm, geraet, in_reihe, qualme, warenbild};
use crate::spuren::{Umstand, scheite, spuren};
use crate::tiere::Tiere;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::*;
use godot::prelude::*;
use regeln::hof::{Stueck, Zeug};
use regeln::leute::{Fuhre, Haltung, Rolle, Tun, Wirkung};
use regeln::{Art, Ort, Ware, Welt, abstand};
use std::collections::HashMap;
use std::sync::{Arc, mpsc};
use zimmerei::{Netz, Spur, Zier, spur, ziere};

const FERN: f32 = 38.;
/// The tufts on the graves show further than anything in a yard.
const GRASIG: f32 = 65.;
/// The cart of the travelling master among the parked ones, and what lies on it.
const WANDERER: u32 = u32::MAX;
const WERKZEUG: (Ware, u16) = (Ware::Bretter, 3);

struct Hof {
    knoten: Gd<Node3D>,
    stand: u64,
    /// The traces of the residents that went into this yard.
    spur: u64,
    lampen: Vec<Gd<OmniLight3D>>,
    netze: Vec<Gd<MeshInstance3D>>,
    licht: f32,
    /// How many of its pieces are on the screen, and of how many.
    steht: f32,
    von: usize,
    puppen: Vec<Puppe>,
    /// Over the dung, when it is cold.
    dampf: Vec<Gd<GpuParticles3D>>,
}
/// A straw man on his post: what hits him makes him nod, and he comes to rest again.
struct Puppe {
    knoten: Gd<Node3D>,
    ruhe: Transform3D,
    /// Across the last thrust, in the frame of the yard, and seconds since then.
    achse: Vector3,
    seit: f32,
}
impl Puppe {
    /// Degrees of a post in the ground, not of a spring: one can see it, no more.
    const NICKT: f32 = 0.15;
    const RUHT: f32 = 2.2;
    fn zeige(&mut self, null: &Transform3D, stiche: &[(Vector3, f32)], dt: f32) {
        let hier = *null * self.ruhe.origin;
        if let Some((_, blick)) = stiche.iter().find(|s| Vector2::new(s.0.x - hier.x, s.0.z - hier.z).length() < 1.9) {
            self.achse = crate::formen::richtung(null.basis.inverse() * Vector3::new(blick.cos(), 0., -blick.sin()), Vector3::RIGHT);
            self.seit = 0.;
        }
        if self.seit >= Self::RUHT {
            return;
        }
        self.seit += dt;
        let t = self.seit.min(Self::RUHT);
        let w = Self::NICKT * (-2.3 * t).exp() * (1. - t / Self::RUHT) * (t * std::f32::consts::TAU / 0.62).sin();
        self.knoten.set_transform(Transform3D::new(Basis::from_axis_angle(self.achse, w) * self.ruhe.basis, self.ruhe.origin));
    }
}
/// The end of the shaft, seen from the wagon.
const JOCH: Vector3 = Vector3::new(0., 0.735, 0.86);
struct Karren {
    knoten: Gd<Node3D>,
    ladung: Gd<MultiMesh>,
    /// What a trader has on his wagon, heap by heap.
    auslage: (Vec<(Ware, u16)>, Vec<Gd<MultiMeshInstance3D>>),
    laterne: Option<Wagenlaterne>,
    /// Before the ox while it stands, and how much of it is there.
    heu: Option<Heu>,
    /// Carries the load, which slides when the cart is tipped.
    bett: Gd<MultiMeshInstance3D>,
    /// How far the shafts are lifted.
    /// Where the grips of the shafts are, against the one who holds them: up and ahead.
    griff: Vector2,
    raeder: Vec<(Gd<MeshInstance3D>, Vector3, f32)>,
    /// Lies on the shaft while the ox is in its stable.
    joch: Gd<MeshInstance3D>,
    geladen: Option<(Ware, u16)>,
    /// Middle and direction of a cart behind an ox.
    ort: Ort,
    blick: f32,
    zier: Zier,
    /// On its way from the shed to the yoke.
    rollt: bool,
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
fn weich(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// Angle of a cart that is tipped up over its wheels, as the hands go in bewegung/folgen.py.
fn gekippt(u: f32) -> (f32, f32) {
    let q = [(0.1, 0.), (0.42, 1.), (0.5, 0.86), (0.58, 1.), (0.68, 0.97), (1., 0.)]
        .windows(2)
        .find(|w| u <= w[1].0)
        .map_or(0., |w| w[0].1 + (w[1].1 - w[0].1) * weich((u - w[0].0) / (w[1].0 - w[0].0)));
    (0.02 + 0.36 * q, q)
}
/// The load leaves the bed over its open front and stays on the ground while the cart comes down again.
fn rutscht(u: f32, winkel: f32) -> Transform3D {
    let (raus, faellt) = (weich((u - 0.3) / 0.36), weich((u - 0.46) / 0.2));
    let rad = Vector3::new(0., 0., -0.725);
    let dreh =
        Transform3D::new(Basis::IDENTITY, rad) * Transform3D::new(Basis::from_axis_angle(Vector3::RIGHT, winkel * faellt), Vector3::ZERO) * Transform3D::new(Basis::IDENTITY, -rad);
    dreh * Transform3D::new(Basis::IDENTITY, Vector3::new(0., -0.62 * faellt, -1.25 * raus))
}
type Arbeit = Box<dyn FnOnce() + Send>;
/// Two helpers beside the game. A whole village takes in its washing at the same hour, that is no reason for thirty threads.
struct Faeden(mpsc::Sender<Arbeit>);
impl Faeden {
    fn neu() -> Self {
        let (hin, her) = mpsc::channel::<Arbeit>();
        let her = Arc::new(std::sync::Mutex::new(her));
        for _ in 0..2 {
            let her = her.clone();
            std::thread::spawn(move || {
                while let Ok(a) = {
                    let h = her.lock().unwrap_or_else(|e| e.into_inner());
                    h.recv()
                } {
                    // One yard that cannot be worked out is no reason to lose the helper.
                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(a));
                }
            });
        }
        Self(hin)
    }
    fn los(&self, a: impl FnOnce() + Send + 'static) {
        let _ = self.0.send(Box::new(a));
    }
}
thread_local!(static FAEDEN: Faeden = Faeden::neu());
/// One thing of a yard: its form, where it stands, and when it goes up.
type Ding = (Arc<zimmerei::Bau>, Transform3D, (f32, f32));
/// What is drawn in one go, seen from its own middle, and from where on the far picture will do.
struct Haufen {
    dinge: Vec<Ding>,
    wo: Transform3D,
    grenze: f32,
}
/// The same in numbers for Godot, near and far.
type Gerechnet = Vec<(Transform3D, f32, [Vec<Rohflaeche>; 2])>;
fn rechne(haufen: Vec<Haufen>) -> Gerechnet {
    let haufen_in = |h: &Haufen, fern: bool| {
        let mut n = vec![];
        h.dinge.iter().for_each(|(b, t, folge)| dazu(&mut n, if fern { &b.fern } else { &b.nah }, *t, *folge));
        rohnetz(&n)
    };
    haufen.iter().map(|h| (h.wo, h.grenze, [haufen_in(h, false), haufen_in(h, true)])).collect()
}
/// A yard on the way: worked out beside the game, then handed to Godot piece by piece.
struct Kommt {
    her: mpsc::Receiver<Gerechnet>,
    da: Option<Gerechnet>,
    einsatz: Einsaetze,
    stand: u64,
    spur: u64,
    null: Transform3D,
    lichter: Vec<Vector3>,
    dampf: Vec<Vector3>,
    /// Which of the heaps are straw men.
    puppen: Vec<usize>,
    haengt: Vec<(Arc<zimmerei::Bau>, Transform3D)>,
}
pub struct Hoefe {
    wurzel: Gd<Node3D>,
    kommt: HashMap<u32, Kommt>,
    bau: HashMap<(Zier, u64), Arc<zimmerei::Bau>>,
    spuren: HashMap<(Spur, u64), Arc<zimmerei::Bau>>,
    /// Houses that are looked at next, a few per frame.
    schau: Vec<u32>,
    /// Yards to compare after something was built or paved.
    offen: Vec<u32>,
    takt: f32,
    alle: HashMap<u32, Hof>,
    karren: HashMap<u32, Karren>,
    /// Carts at rest, by shed.
    geparkt: HashMap<u32, Karren>,
    graeber: Option<(usize, Gd<Node3D>)>,
    stand: (usize, usize, u32),
}
fn zier(z: Zeug) -> Zier {
    match z {
        Zeug::Brunnen => Zier::Brunnen,
        Zeug::Flechtzaun => Zier::Flechtfeld,
        Zeug::Lattenzaun => Zier::Lattenfeld,
        Zeug::Bank => Zier::Bank,
        Zeug::Holzstoss => Zier::Holzstoss,
        Zeug::Huehnerstall => Zier::Huehnerstall,
        Zeug::Hundehuette => Zier::Hundehuette,
        Zeug::Waescheleine => Zier::Waescheleine,
        Zeug::Bienenkorb => Zier::Bienenkorb,
        Zeug::Fass => Zier::Fass,
        Zeug::Kiste => Zier::Kiste,
        Zeug::Heuhaufen => Zier::Heuhaufen,
        Zeug::Laterne => Zier::Laterne,
        Zeug::Wegweiser => Zier::Wegweiser,
        Zeug::Kapellchen => Zier::Kapellchen,
        Zeug::Strohmann => Zier::Strohmann,
        Zeug::Tenne => Zier::Tenne,
        Zeug::Misthaufen => Zier::Misthaufen,
        // Drawn as a trace, see below.
        Zeug::Hackklotz => Zier::Kiste,
    }
}
/// Adds a piece, turned and moved, to a heap of plain numbers: one yard, one draw.
/// Between `folge.0` and `folge.1` it goes up part by part.
fn dazu(haufen: &mut Vec<Netz>, teile: &[Netz], t: Transform3D, folge: (f32, f32)) {
    for n in teile.iter().filter(|n| !n.index.is_empty()) {
        let i = haufen.iter().position(|h| h.stoff == n.stoff).unwrap_or_else(|| {
            haufen.push(Netz { stoff: n.stoff, ort: vec![], normale: vec![], uv: vec![], farbe: vec![], folge: vec![], index: vec![] });
            haufen.len() - 1
        });
        let h = &mut haufen[i];
        let v = h.ort.len() as u32;
        h.ort.extend(n.ort.iter().map(|p| (t * Vector3::new(p[0], p[1], p[2])).to_array()));
        h.normale.extend(n.normale.iter().map(|p| crate::formen::richtung(t.basis * Vector3::new(p[0], p[1], p[2]), Vector3::UP).to_array()));
        h.uv.extend(&n.uv);
        h.farbe.extend(&n.farbe);
        h.folge.extend(n.folge.iter().map(|f| folge.0 + (folge.1 - folge.0) * f));
        h.index.extend(n.index.iter().map(|i| i + v));
    }
}
fn abdruck(v: &[(Spur, Transform3D)], b: &regeln::bauen::Bau) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    v.iter().for_each(|s| s.0.hash(&mut h));
    if b.art == Art::Wohnhaus {
        (scheite(b), b.waesche).hash(&mut h);
    }
    h.finish()
}
impl Hoefe {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Hoefe");
        eltern.add_child(&wurzel);
        Self {
            wurzel,
            kommt: HashMap::new(),
            bau: HashMap::new(),
            spuren: HashMap::new(),
            schau: vec![],
            offen: vec![],
            takt: 0.,
            alle: HashMap::new(),
            karren: HashMap::new(),
            geparkt: HashMap::new(),
            graeber: None,
            stand: (0, 0, 0),
        }
    }
    fn stueck(&mut self, z: Zier, saat: u64) -> Arc<zimmerei::Bau> {
        // The wagon of a trader is known by its cover, not by chance.
        let saat = saat % if z == Zier::Haendlerwagen { zimmerei::PLANENARTEN } else { 3 };
        self.bau.entry((z, saat)).or_insert_with(|| Arc::new(ziere(z, saat))).clone()
    }
    fn paar(k: &mut Gd<Node3D>, netze: [&Gd<ArrayMesh>; 2], grenze: f32) -> Vec<Gd<MeshInstance3D>> {
        let mut v = vec![];
        for (n, von, bis) in [(netze[0], 0., grenze), (netze[1], grenze, 150f32.max(4. * grenze))] {
            let mut m = MeshInstance3D::new_alloc();
            m.set_mesh(n);
            sicht(&m, von, bis);
            k.add_child(&m);
            v.push(m);
        }
        crate::formen::eine_mitte(&mut v);
        crate::schein::dazu(&v[0], 150f32.max(4. * grenze));
        v
    }
    pub fn zeige(&mut self, welt: &Welt, haeuser: &mut Haeuser, tiere: &Tiere, leute: &crate::leute::Leute, abend: f32, tempo: f32, dt: f32) {
        let fertig = welt.bauten.iter().filter(|b| b.fertig()).count();
        let um = Umstand::neu(welt);
        let stand = (welt.bauten.len(), fertig, welt.land.belag.iter().filter(|b| **b > 0).count() as u32);
        if stand != self.stand {
            self.stand = stand;
            if self.alle.is_empty() {
                self.baue(welt, haeuser, um, None);
            } else {
                self.raeume(welt);
                self.offen = welt.bauten.iter().filter(|b| b.fertig()).map(|b| b.id).collect();
            }
        }
        // The youngest first, there the new things lie.
        for _ in 0..4 {
            if self.offen.is_empty() || landschaft::profil::genug() {
                break;
            }
            let Some(id) = self.offen.pop() else { break };
            self.baue(welt, haeuser, um, Some(id));
        }
        // One yard after the other, so that nobody notices the work.
        self.takt -= dt;
        if self.schau.is_empty() && self.takt <= 0. {
            self.takt = 1.;
            self.schau = self.alle.keys().copied().collect();
        }
        for _ in 0..4 {
            if self.schau.is_empty() || landschaft::profil::genug() {
                break;
            }
            let Some(id) = self.schau.pop() else { break };
            let (Some(b), Some(h)) = (welt.bau(id), haeuser.alle.get(&id)) else { continue };
            if !self.kommt.contains_key(&id) && self.alle.get(&id).is_some_and(|x| x.spur != abdruck(&spuren(welt, b, h, um), b)) {
                self.baue(welt, haeuser, um, Some(id));
                break;
            }
        }
        self.nimm(welt, haeuser, false);
        let stoffe = &haeuser.stoffe;
        let stiche: Vec<_> = leute.schlaege.iter().filter(|s| s.was == "stroh").map(|s| (s.ort, s.blick)).collect();
        // One sees it steam all day in winter, else only while the morning is cool, less and less until the sun is up.
        let stunde = welt.stunde();
        let kalt = match welt.jahreszeit() {
            3 => 1.,
            1 => (7. - stunde).clamp(0., 1.),
            _ => (10. - stunde).max(stunde - 20.).clamp(0., 1.),
        };
        let kamera = self.wurzel.get_viewport().and_then(|v| v.get_camera_3d()).map(|k| k.get_global_position());
        for (id, h) in &mut self.alle {
            for d in &mut h.dampf {
                let steigt = kalt > 0. && h.steht >= h.von as f32 && kamera.is_some_and(|k| d.get_global_position().distance_squared_to(k) < 70. * 70.);
                qualme(d, steigt, false);
                // Nor may an old cloud hang there until somebody looks.
                if d.is_visible() != steigt {
                    d.set_visible(steigt);
                }
                if steigt && (d.get_amount_ratio() - kalt).abs() > 0.04 {
                    d.set_amount_ratio(kalt);
                }
            }
            if !h.puppen.is_empty() {
                let null = h.knoten.get_transform();
                h.puppen.iter_mut().for_each(|p| p.zeige(&null, &stiche, dt * tempo));
            }
            let soll = welt.bau(*id).map_or(0., |b| {
                if b.abriss {
                    h.steht.min(welt.hof_stand(b).0)
                } else if b.hof_steht == regeln::bauen::ALLES {
                    h.von as f32
                } else {
                    welt.hof_stand(b).0
                }
            });
            if soll != h.steht {
                h.steht += (soll - h.steht).clamp(-1.2 * dt, 0.8 * dt);
                for m in &mut h.netze {
                    m.set_instance_shader_parameter("fortschritt", &(h.steht / h.von as f32).to_variant());
                    crate::schein::neu(m);
                }
            }
            if (abend - h.licht).abs() > 0.02 {
                h.licht = abend;
                for l in &mut h.lampen {
                    l.set_visible(abend > 0.03 && h.steht >= h.von as f32);
                    l.set_param(light_3d::Param::ENERGY, 8.6 * abend);
                }
                for m in &mut h.netze {
                    m.set_instance_shader_parameter("licht", &abend.to_variant());
                    crate::schein::neu(m);
                }
            }
        }
        // Who is still on the way has no cross yet.
        let alter = |g: &regeln::welt::Grab| match welt.tag().saturating_sub(g.tag) {
            0..3 => 0u8,
            3..7 => 1,
            7..12 => 2,
            _ => 3,
        };
        // It is all made anew when one of the mounds has got a little greener.
        let zu = welt.graeber.iter().filter(|g| !g.offen).map(|g| 4 + alter(g) as usize).sum::<usize>();
        if self.graeber.as_ref().map_or(0, |g| g.0) != zu {
            if let Some((_, mut k)) = self.graeber.take() {
                k.queue_free();
            }
            let netze = [true, false].map(|nah| {
                let form = |b: &zimmerei::Bau| if nah { b.nah.clone() } else { b.fern.clone() };
                let mut n = vec![];
                for (i, g) in welt.graeber.iter().enumerate().filter(|g| !g.1.offen) {
                    let t = lage(g.ort, welt.land.y(g.ort) - 0.03 * (i % 3) as f32, welt.bauten[0].dreh + 0.08 * ((i * 7 % 5) as f32 - 2.));
                    let b = self.stueck(Zier::Grabkreuz, i as u64);
                    dazu(&mut n, &form(&b), t, (0., 0.));
                    // The mound lies on the slope as it is.
                    let von: Vec<usize> = n.iter().map(|x: &Netz| x.ort.len()).collect();
                    dazu(&mut n, &form(&zimmerei::grabhuegel(alter(g), i as u64)), t, (0., 0.));
                    for (k, x) in n.iter_mut().enumerate() {
                        for p in &mut x.ort[von.get(k).copied().unwrap_or(0)..] {
                            p[1] += welt.land.y([p[0], p[2]]) - t.origin.y;
                        }
                    }
                }
                netz(&n, stoffe)
            });
            let mut m = Node3D::new_alloc();
            Self::paar(&mut m, [&netze[0], &netze[1]], GRASIG);
            self.wurzel.add_child(&m);
            self.graeber = Some((zu, m));
        }
        self.fahren(welt, stoffe, tiere, leute, abend, tempo * dt, dt);
    }
    /// The yards of houses that are gone go too.
    fn raeume(&mut self, welt: &Welt) {
        self.alle.retain(|id, h| {
            // A condemned house keeps its yard until somebody has cleared it.
            let bleibt = welt.bau(*id).is_some_and(|b| b.fertig() || b.abriss && h.steht > 0.);
            if !bleibt {
                h.knoten.queue_free();
            }
            bleibt
        });
        self.kommt.retain(|id, _| welt.bau(*id).is_some_and(|b| b.fertig() || b.abriss && b.hof_steht > 0));
    }
    /// Hands over what has been worked out, one mesh after the other, and lets the new yard take the place of the old one.
    fn nimm(&mut self, welt: &Welt, haeuser: &Haeuser, alles: bool) {
        let stoffe = &haeuser.stoffe;
        let mut da = vec![];
        for (id, k) in &mut self.kommt {
            if k.da.is_none() {
                k.da = if alles {
                    use std::sync::mpsc::TryRecvError::*;
                    let mut da = None;
                    landschaft::atem::warte(|| match k.her.try_recv() {
                        Ok(roh) => {
                            da = Some(roh);
                            true
                        }
                        Err(Disconnected) => true,
                        Err(Empty) => false,
                    });
                    da
                } else {
                    k.her.try_recv().ok()
                };
            }
            let Some(roh) = &k.da else { continue };
            let _p = landschaft::profil::teil("Hof Netze");
            let formen: Vec<&[Rohflaeche]> = roh.iter().flat_map(|r| [&r.2[0][..], &r.2[1][..]]).collect();
            if alles {
                k.einsatz.sofort(&formen, stoffe);
                landschaft::atem::atme();
                da.push(*id);
            } else if !landschaft::profil::genug() && k.einsatz.weiter(&formen, stoffe) {
                da.push(*id);
            }
            if !alles {
                break;
            }
        }
        for id in da {
            let k = self.kommt.remove(&id).unwrap();
            let Some(b) = welt.bau(id) else { continue };
            let (soll, von) = welt.hof_stand(b);
            let von = von.max(1);
            let mut steht = if alles || soll >= von as f32 { soll } else { 0. };
            if let Some(h) = self.alle.remove(&id) {
                h.knoten.clone().queue_free();
                steht = h.steht.min(von as f32);
            }
            let mut knoten = Node3D::new_alloc();
            knoten.set_transform(k.null);
            let (mut netze, mut puppen) = (vec![], vec![]);
            for (i, (wo, grenze, _)) in k.da.unwrap().into_iter().enumerate() {
                let mut e = Node3D::new_alloc();
                e.set_transform(wo);
                netze.extend(Self::paar(&mut e, [&k.einsatz.netze[2 * i], &k.einsatz.netze[2 * i + 1]], grenze));
                knoten.add_child(&e);
                if k.puppen.contains(&i) {
                    puppen.push(Puppe { knoten: e, ruhe: wo, achse: Vector3::RIGHT, seit: Puppe::RUHT });
                }
            }
            for (bau, wo) in k.haengt {
                let mut e = Node3D::new_alloc();
                e.set_transform(wo);
                for d in &bau.dreht {
                    let mut m = MeshInstance3D::new_alloc();
                    m.set_mesh(&netz(&d.netz, stoffe));
                    m.set_position(Vector3::from_array(d.ort));
                    sicht(&m, 0., FERN);
                    e.add_child(&m);
                    crate::schein::dazu(&m, 150.);
                    crate::lampen::haengt(&m);
                    netze.push(m);
                }
                knoten.add_child(&e);
            }
            for m in &mut netze {
                m.set_instance_shader_parameter("fortschritt", &(steht / von as f32).to_variant());
            }
            let lampen = k.lichter.into_iter().map(|p| crate::formen::laterne(&mut knoten, p, p, 7.5)).collect();
            let dampf = k.dampf.iter().map(|p| haeuser.qualm(&mut knoten, Qualm::Mist, p.to_array())).collect();
            self.wurzel.add_child(&knoten);
            self.alle.insert(id, Hof { knoten, stand: k.stand, spur: k.spur, lampen, netze, licht: -1., steht, von, puppen, dampf });
        }
    }
    fn baue(&mut self, welt: &Welt, haeuser: &mut Haeuser, um: Umstand, nur: Option<u32>) {
        use std::hash::{Hash, Hasher};
        self.raeume(welt);
        let anfang = self.alle.is_empty();
        for b in welt.bauten.iter().filter(|b| (b.fertig() || b.abriss && b.hof_steht > 0) && nur.is_none_or(|n| n == b.id)) {
            landschaft::atem::atme();
            let p = landschaft::profil::teil("Hof Soll");
            let v: Vec<Stueck> = welt.hof_soll(b);
            drop(p);
            let mut h = std::hash::DefaultHasher::new();
            v.iter().for_each(|s| (s.was, s.ort[0].to_bits(), s.ort[1].to_bits()).hash(&mut h));
            let neu = h.finish();
            let reste = haeuser.alle.get(&b.id).map_or(vec![], |h| spuren(welt, b, h, um));
            let abdruck = abdruck(&reste, b);
            let schon = self.kommt.get(&b.id).map(|k| (k.stand, k.spur)).or_else(|| self.alle.get(&b.id).map(|h| (h.stand, h.spur)));
            if schon == Some((neu, abdruck)) || v.is_empty() && reste.is_empty() && !self.alle.contains_key(&b.id) {
                continue;
            }
            let von = welt.hof_stand(b).1.max(1);
            let null = lage(b.ort, welt.land.y(b.ort), b.dreh);
            let zurueck = null.affine_inverse();
            let (mut dinge, mut lichter, mut haengt, mut eigen, mut puppen) = (vec![], vec![], vec![], vec![], vec![]);
            let mut dampf = vec![];
            // Where two lengths of fence meet stands one post, not two.
            let mut pfosten: Vec<(Vector3, f32, Transform3D, f32)> = vec![];
            for (i, s) in v.iter().enumerate() {
                let z = zier(s.was);
                // Long things follow the slope.
                let m = s.was.mass();
                let (si, co) = s.dreh.sin_cos();
                let y = |q: f32| welt.land.y([s.ort[0] + q * co, s.ort[1] - q * si]);
                let hang = ((y(m[0] / 2.) - y(-m[0] / 2.)) / m[0]).atan();
                let neigt = if matches!(s.was, Zeug::Flechtzaun | Zeug::Lattenzaun) { hang } else { 0. };
                let mut t = zurueck * lage(s.ort, (y(m[0] / 2.) + y(-m[0] / 2.)) / 2. - 0.02, s.dreh);
                t.basis = t.basis * Basis::from_axis_angle(Vector3::BACK, neigt);
                // The rack at a home shows what is in stock, the line is bare at night.
                let ersatz = match s.was {
                    Zeug::Holzstoss if b.art == Art::Wohnhaus => {
                        haeuser.gestapelt.insert(b.id);
                        Some(Spur::Holz(scheite(b)))
                    }
                    Zeug::Waescheleine if !b.waesche => Some(Spur::Leine),
                    Zeug::Hackklotz => Some(Spur::Klotz),
                    _ => None,
                };
                let bau = match ersatz {
                    Some(r) => self.rest(r, b.saat),
                    // Two stacks side by side are never the same.
                    None => self.stueck(z, b.saat + if s.was == Zeug::Heuhaufen { i as u64 } else { i as u64 / 3 }),
                };
                let folge = (i as f32 / von as f32, (i + 1) as f32 / von as f32);
                if matches!(s.was, Zeug::Flechtzaun | Zeug::Lattenzaun) {
                    for r in [-1., 1.] {
                        let p = t * Vector3::new(r * m[0] / 2., 0., 0.);
                        match pfosten.iter_mut().find(|x| (x.0 / x.1 - p).length() < 0.5) {
                            Some(x) => (x.0, x.1) = (x.0 + p, x.1 + 1.),
                            None => pfosten.push((p, 1., t, i as f32 / von as f32)),
                        }
                    }
                }
                if b.art == Art::Burg {
                    // What belongs to the castle stands all over the village: each thing is far or near for itself.
                    let grenze = if s.was == Zeug::Kapellchen { 2. * FERN } else { FERN };
                    eigen.push(Haufen { dinge: vec![(bau.clone(), Transform3D::IDENTITY, folge)], wo: t, grenze });
                } else if s.was == Zeug::Strohmann {
                    eigen.push(Haufen { dinge: vec![(bau.clone(), Transform3D::IDENTITY, folge)], wo: t, grenze: FERN });
                    // The rest of the yard goes before them.
                    puppen.push(eigen.len());
                } else {
                    let mut bau = bau.clone();
                    if s.was == Zeug::Tenne {
                        // The boards lie on the slope as it is.
                        let mitte = (null * t.origin).y;
                        let form = Arc::make_mut(&mut bau);
                        for p in form.nah.iter_mut().chain(&mut form.fern).flat_map(|x| &mut x.ort) {
                            let q = null * (t * Vector3::from_array(*p));
                            p[1] += welt.land.y([q.x, q.z]) - mitte;
                        }
                    }
                    dinge.push((bau, t, folge));
                }
                if s.was == Zeug::Misthaufen {
                    dampf.push(t * Vector3::from_array(zimmerei::MISTDAMPF));
                }
                if s.was == Zeug::Laterne {
                    haengt.push((bau.clone(), t));
                }
                lichter.extend(bau.lichter.iter().map(|p| t * Vector3::new(p[0], p[1], p[2])));
            }
            for (p, n, t, wann) in pfosten {
                let bau = self.stueck(Zier::Zaunpfosten, 0);
                let t = Transform3D { basis: t.basis, origin: p / n };
                let folge = (wann, wann + 1. / von as f32);
                dinge.push((bau, t, folge));
            }
            for (s, t) in reste {
                let bau = self.rest(s, b.saat);
                // The yard hangs on the ground at its middle, the house a little above.
                let t = zurueck * haeuser.alle[&b.id].lage * t;
                dinge.push((bau, t, (0.5, 0.95)));
            }
            eigen.insert(0, Haufen { dinge, wo: Transform3D::IDENTITY, grenze: FERN });
            let (hin, her) = mpsc::channel();
            FAEDEN.with(|f| f.los(move || drop(hin.send(rechne(eigen)))));
            self.kommt.insert(b.id, Kommt { her, da: None, einsatz: Einsaetze::default(), stand: neu, spur: abdruck, null, lichter, dampf, haengt, puppen });
        }
        if anfang {
            self.nimm(welt, haeuser, true);
        }
    }
    fn rest(&mut self, s: Spur, saat: u64) -> Arc<zimmerei::Bau> {
        self.spuren.entry((s, saat % 3)).or_insert_with(|| Arc::new(spur(s, saat % 3))).clone()
    }
    fn karren_bauen(&mut self, art: Zier, saat: u64, stoffe: &Stoffe, start: (Ort, f32)) -> Karren {
        let bau = self.stueck(art, saat);
        let (nah, fern) = (bau.nah.clone(), bau.fern.clone());
        let dreht: Vec<_> = bau.dreht.iter().map(|d| (d.netz.clone(), Vector3::from_array(d.ort), crate::formen::richtung(Vector3::from_array(d.achse), Vector3::UP))).collect();
        let mut k = Node3D::new_alloc();
        Self::paar(&mut k, [&netz(&nah, stoffe), &netz(&fern, stoffe)], FERN);
        let raeder = dreht
            .into_iter()
            .map(|(n, ort, achse)| {
                let mut r = MeshInstance3D::new_alloc();
                r.set_mesh(&netz(&n, stoffe));
                r.set_position(ort);
                sicht(&r, 0., 150.);
                k.add_child(&r);
                (r, achse, ort.y.max(0.2))
            })
            .collect();
        let mut mm = MultiMesh::new_gd();
        mm.set_transform_format(TransformFormat::TRANSFORM_3D);
        let mut mk = MultiMeshInstance3D::new_alloc();
        mk.set_multimesh(&mm);
        sicht(&mk, 0., 110.);
        k.add_child(&mk);
        let mut joch = MeshInstance3D::new_alloc();
        if let Some(mesh) = geraet("joch").filter(|_| art == Zier::Ochsenkarren) {
            joch.set_mesh(&mesh);
        }
        joch.set_transform(Transform3D::new(Basis::from_axis_angle(Vector3::RIGHT, std::f32::consts::FRAC_PI_2), JOCH));
        joch.set_visible(false);
        sicht(&joch, 0., 110.);
        k.add_child(&joch);
        let laterne = (art != Zier::Handkarren).then(|| Wagenlaterne::neu(&mut k)).flatten();
        self.wurzel.add_child(&k);
        Karren {
            joch,
            laterne,
            auslage: (vec![], vec![]),
            heu: None,
            knoten: k,
            ladung: mm,
            bett: mk,
            griff: Vector2::ZERO,
            raeder,
            geladen: None,
            ort: start.0,
            blick: start.1,
            zier: art,
            rollt: false,
        }
    }
    /// The wheels of every cart on its way, each where it touches the ground.
    pub fn raeder(&self, mut f: impl FnMut(crate::abdruck::Laeufer)) {
        for (id, k) in &self.karren {
            let t = k.knoten.get_transform();
            // Behind an ox the hind wheels run in the tracks of the front ones.
            let hinten = k.raeder.iter().map(|r| r.0.get_position().z).fold(f32::MAX, f32::min);
            let Some((r, _, halb)) = k.raeder.iter().find(|r| r.0.get_position().z < hinten + 0.1) else { continue };
            // Both wheels turn on one axle, and its hubs stand out a little.
            let quer = r.get_mesh().map_or(0.5, |n| n.get_aabb().end().x - 0.07);
            for seite in 0..2 {
                let ort = t * (r.get_position() + Vector3::RIGHT * quer * (1. - 2. * seite as f32)) - Vector3::UP * *halb;
                f(crate::abdruck::Laeufer { wer: 1 << 40 | (*id as u64) << 1 | seite, sohle: crate::abdruck::Sohle::Rad, gross: 1., ort, blick: k.blick, genau: false });
            }
        }
    }
    /// Carts: pushed by hand, or drawn behind an ox.
    fn fahren(&mut self, welt: &Welt, stoffe: &Stoffe, tiere: &Tiere, leute: &crate::leute::Leute, abend: f32, spielt: f32, dt: f32) {
        // Unhitched at the shed the cart stays there until it is wanted again.
        let schuppen = |z: Zier| if z == Zier::Handkarren { Art::Karrenschuppen } else { Art::Ochsenstall };
        let weg: Vec<u32> = self
            .karren
            .iter()
            .filter(|(id, k)| !welt.wer(**id).is_some_and(|m| m.fuhre != Fuhre::Hand && !m.lose && (k.zier == Zier::Handkarren) == (m.fuhre == Fuhre::Karre)))
            .map(|(id, _)| *id)
            .collect();
        for id in weg {
            let mut k = self.karren.remove(&id).unwrap();
            if let Some(mut h) = k.heu.take() {
                h.knoten.queue_free();
            }
            let stall = welt.bauten.iter().find(|b| b.fertig() && b.art == schuppen(k.zier) && abstand(b.ort, k.ort) < 16. && !self.geparkt.contains_key(&b.id));
            match stall.filter(|_| k.zier != Zier::Haendlerwagen) {
                Some(b) => {
                    k.ladung.set_instance_count(0);
                    k.geladen = None;
                    if let Some(mut seil) = k.knoten.try_get_node_as::<Node>("Seil") {
                        seil.queue_free();
                    }
                    k.joch.set_visible(true);
                    self.geparkt.insert(b.id, k);
                }
                None => k.knoten.queue_free(),
            }
        }
        self.geparkt.retain(|id, k| {
            let da = if *id == WANDERER { welt.baumeister.da.is_some() } else { welt.bau(*id).is_some_and(|b| b.fertig()) };
            if !da {
                k.knoten.queue_free();
            }
            da
        });
        // After loading, a shed whose carter has the day off shows its cart as well.
        for b in welt.bauten.iter().filter(|b| b.fertig() && matches!(b.art, Art::Karrenschuppen | Art::Ochsenstall)) {
            if self.geparkt.contains_key(&b.id) || welt.leute.iter().any(|m| m.arbeit == Some(b.id) && m.fuhre != Fuhre::Hand && !m.lose) {
                continue;
            }
            let art = if b.art == Art::Karrenschuppen { Zier::Handkarren } else { Zier::Ochsenkarren };
            let [_, o, z] = welt.stellplatz(b);
            let [ochse, wagen] = welt.deichsel(b);
            let w = if art == Zier::Handkarren { (z[0] - o[0]).atan2(z[1] - o[1]) } else { (ochse[0] - wagen[0]).atan2(ochse[1] - wagen[1]) };
            // The hand cart stands in front of its pusher, the wagon behind the ox.
            let ort = if art == Zier::Handkarren { [o[0] + 1.19 * w.sin(), o[1] + 1.19 * w.cos()] } else { wagen };
            let mut k = self.karren_bauen(art, b.id as u64, stoffe, (ort, w));
            k.knoten.set_transform(lage(ort, welt.land.y(ort), if art == Zier::Handkarren { w + std::f32::consts::PI } else { w }));
            k.joch.set_visible(true);
            self.geparkt.insert(b.id, k);
        }
        // The travelling master leaves his beside the site for as long as he stays, and nobody touches it.
        if let Some((ort, w)) = welt.baumeister.da.as_ref().and_then(|g| g.karren).filter(|_| !self.geparkt.contains_key(&WANDERER)) {
            let vorn = [ort[0] + 1.19 * w.sin(), ort[1] + 1.19 * w.cos()];
            let mut k = self.karren_bauen(Zier::Handkarren, WANDERER as u64, stoffe, (vorn, w));
            k.knoten.set_transform(lage(vorn, welt.land.y(vorn), w + std::f32::consts::PI));
            laden(&mut k, Some(WERKZEUG));
            self.geparkt.insert(WANDERER, k);
        }
        let heu = self.stueck(Zier::Futterheu, 0);
        for m in welt.leute.iter().filter(|m| m.fuhre != Fuhre::Hand && !m.lose) {
            let art = match (m.fuhre, m.rolle) {
                (Fuhre::Karre, _) => Zier::Handkarren,
                (_, Rolle::Haendler(_)) => Zier::Haendlerwagen,
                _ => Zier::Ochsenkarren,
            };
            let ochse = tiere.ochse(m.id);
            if !self.karren.contains_key(&m.id) {
                let nah = |k: &Karren| k.zier == art && abstand(k.ort, m.ort) < 9.;
                let mut k = match self.geparkt.iter().find(|(_, k)| nah(k)).map(|(id, _)| *id) {
                    Some(id) => Karren { rollt: true, ..self.geparkt.remove(&id).unwrap() },
                    None => {
                        let start =
                            ochse.map_or(([m.ort[0] - 2.3 * m.blick.sin(), m.ort[1] - 2.3 * m.blick.cos()], m.blick), |(o, b)| ([o[0] - 2.3 * b.sin(), o[1] - 2.3 * b.cos()], b));
                        self.karren_bauen(art, if art == Zier::Haendlerwagen { gast(welt, m) as u64 } else { m.id as u64 }, stoffe, start)
                    }
                };
                if m.fuhre == Fuhre::Ochse {
                    crate::leute::seil(&mut k.knoten, &format!("joch_{}", m.id));
                }
                self.karren.insert(m.id, k);
            }
            let k = self.karren.get_mut(&m.id).unwrap();
            if k.joch.is_visible() {
                k.joch.set_visible(false);
            }
            let alt = k.ort;
            // Taking on, the goods come into sight in front of the cart as soon as it is tipped.
            let kippt = leute.kippt(m.id).filter(|_| m.fuhre == Fuhre::Karre && m.haltung != Haltung::Stehen).map(|u| (u, m.traegt.is_none()));
            let traegt = m.traegt.or_else(|| match m.plan.front() {
                Some(Tun::Tu(Haltung::Heben, _, Wirkung::Nimm(_, w, n))) if kippt.is_some_and(|k| k.0 > 0.44) => Some((*w, *n)),
                _ if welt.ist_meister(m.id) => Some(WERKZEUG),
                _ => None,
            });
            k.bett.set_transform(kippt.map_or(Transform3D::IDENTITY, |(u, holt)| rutscht(if holt { 1. - u } else { u }, gekippt(u).0)));
            let grund = |o: Ort| welt.land.y(o);
            let t = match ochse {
                Some((o, b)) if m.fuhre == Fuhre::Ochse => {
                    // The shaft reaches from the axle to the yoke; the cart swings in behind.
                    let joch = [o[0] - 0.75 * b.sin(), o[1] - 0.75 * b.cos()];
                    // The rules lead the wagon round posts and fences.
                    if let Some([_, w]) = m.zug.filter(|_| !k.rollt && m.tempo > 0.) {
                        let u = if abstand(w, k.ort) > 9. { 1. } else { (8. * dt).min(1.) };
                        k.ort = [k.ort[0] + (w[0] - k.ort[0]) * u, k.ort[1] + (w[1] - k.ort[1]) * u];
                    }
                    let d = [joch[0] - k.ort[0], joch[1] - k.ort[1]];
                    let l = d[0].hypot(d[1]).max(0.01);
                    let w = d[0].atan2(d[1]);
                    k.blick = w;
                    // Fresh from the shed it rolls up to the yoke.
                    let r = if k.rollt && l < 9. { (l - 3. * dt).max(1.474) } else { 1.474 };
                    k.rollt &= r > 1.474;
                    k.ort = [joch[0] - d[0] / l * r, joch[1] - d[1] / l * r];
                    let (s, c) = k.blick.sin_cos();
                    let (v, h) = (grund([k.ort[0] - 0.27 * s, k.ort[1] - 0.27 * c]), grund([k.ort[0] - 1.44 * s, k.ort[1] - 1.44 * c]));
                    let mut t = lage(k.ort, v + (v - h) * 0.23, k.blick);
                    t.basis = t.basis * Basis::from_axis_angle(Vector3::RIGHT, -((v - h) / 1.17).atan());
                    t
                }
                _ => {
                    let p = leute.ort(m.id).unwrap_or(Vector3::new(m.ort[0], 0., m.ort[1]));
                    let b = leute.blick(m.id).unwrap_or(m.blick);
                    // The fists have the shafts, and the wheel finds the ground ahead of them, uphill and down. Left alone it stands on its legs.
                    let (s, c) = b.sin_cos();
                    let soll = leute.faeuste(m.id).unwrap_or(Vector2::new(0.76, 0.4));
                    k.griff = if k.griff == Vector2::ZERO { soll } else { k.griff.lerp(soll, (14. * dt).min(1.)) };
                    const ACHSE: Vector3 = Vector3::new(0., 0.389, -0.725);
                    // A hand's breadth before the end of the shafts.
                    const HOLM: Vector3 = Vector3::new(0., 0.734, 0.8);
                    let arm = Vector2::new(HOLM.y - ACHSE.y, HOLM.z - ACHSE.z);
                    let hand = p.y + k.griff.x;
                    let (mut vor, mut y) = (arm.y, 0.);
                    for _ in 0..3 {
                        let l = k.griff.y + vor;
                        y = grund([p.x + l * s, p.z + l * c]) + ACHSE.y;
                        vor = (arm.length_squared() - (hand - y).powi(2)).max(0.5).sqrt();
                    }
                    let l = k.griff.y + vor;
                    let neigt = arm.x.atan2(arm.y) - (hand - y).atan2(vor);
                    k.blick = b;
                    let mut t = lage([p.x, p.z], 0., b + std::f32::consts::PI);
                    t.basis = t.basis * Basis::from_axis_angle(Vector3::RIGHT, neigt);
                    t.origin = Vector3::new(p.x + l * s, y, p.z + l * c) - t.basis * ACHSE;
                    k.ort = [t.origin.x, t.origin.z];
                    t
                }
            };
            k.knoten.set_transform(t);
            let weg = abstand(alt, k.ort).min(0.5) * if ochse.is_some() { 1. } else { -1. };
            for (r, achse, halb) in &mut k.raeder {
                r.rotate_object_local(*achse, weg / *halb);
            }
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
                let mut h = Node3D::new_alloc();
                Self::paar(&mut h, [&netz(&heu.nah, stoffe), &netz(&heu.fern, stoffe)], FERN);
                h.set_transform(lage(ort, welt.land.y(ort) + welt.belaghoehe(ort), b));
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
        for k in self.geparkt.values_mut() {
            if let Some(l) = &mut k.laterne {
                l.zeige(0., 0., dt);
            }
        }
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
            let mut q = in_reihe(w, i);
            q.origin = Vector3::new([-0.33, 0.33][p % 2], 0.8 + (i % hoch) as f32 * hoehe * 0.86, -1.6 + 0.5 * (p / 2) as f32) + (q.origin - in_reihe(w, 0).origin) * Vector3::UP;
            q.origin.y += in_reihe(w, 0).origin.y;
            lagen.push(q);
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
fn laden(k: &mut Karren, traegt: Option<(regeln::Ware, u16)>) {
    if k.geladen == traegt {
        return;
    }
    k.geladen = traegt;
    let n = traegt.map_or(0, |t| t.1.min(12)) as i32;
    k.ladung.set_instance_count(0);
    if let Some(mesh) = traegt.and_then(|t| geraet(warenbild(t.0))) {
        k.ladung.set_mesh(&mesh);
    }
    k.ladung.set_instance_count(n);
    let hand = k.zier == Zier::Handkarren;
    let ware = traegt.map(|t| t.0);
    // What is longer than the bed lies on its end boards.
    let lang = matches!(ware, Some(regeln::Ware::Stamm | regeln::Ware::Bretter));
    let boden = if hand { Vector3::new(0., if lang { 1.24 } else { 0.62 }, -0.72) } else { Vector3::new(0., 0.79, -0.85) };
    let laengs = Transform3D::new(Basis::from_axis_angle(Vector3::UP, std::f32::consts::FRAC_PI_2), Vector3::ZERO);
    // Whatever is not laid in layers anyway comes four and four, and then one on the other.
    let einzeln = ware.is_some_and(|w| !lang && w != Ware::Brennholz);
    let hoch = k.ladung.get_mesh().map_or(0., |m| m.get_aabb().size.y) * 0.86;
    let je = if hand { 4 } else { 8 };
    for i in 0..n {
        let (w, nr) = (traegt.unwrap().0, i as usize);
        if einzeln {
            let mut q = in_reihe(w, nr);
            // From its place in the pile to that on the bed.
            q.origin -= Vector3::new([-0.24, 0.24][nr % 2], 0., [0., 0.45][nr / 2 % 2]);
            let laengs = (nr % je / 2) as f32 * 0.5 - 0.125 * je as f32 + 0.25;
            q.origin += boden + Vector3::new([-0.24, 0.24][nr % 2] * if hand { 0.9 } else { 1.35 }, (nr / je) as f32 * hoch, laengs);
            k.ladung.set_instance_transform(i, q);
            continue;
        }
        // Long goods lie along the cart.
        let mut q = laengs * in_reihe(w, nr);
        let reihe = if hand { 0. } else { (i / 6) as f32 * 0.9 - 0.45 };
        q.origin += boden + Vector3::new(0., 0., if lang { 0. } else { reihe });
        k.ladung.set_instance_transform(i, q);
    }
}
