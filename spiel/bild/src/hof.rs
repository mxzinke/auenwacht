//! Yards and graves: everything that is neither house nor good. The carts are in karren.rs.
use crate::formen::{Einsaetze, Rohflaeche, lage, netz, rohnetz, sicht};
use crate::haeuser::{Haeuser, Qualm, nachbarn::haus, qualme};
use crate::spuren::{Umstand, scheite, spuren};
use crate::tiere::Tiere;
use godot::classes::*;
use godot::prelude::*;
use regeln::hof::{Stueck, Zeug};
use regeln::{Art, Welt};
use std::collections::HashMap;
use std::sync::{Arc, mpsc};
use zimmerei::{Netz, Spur, Zier, spur, ziere};

pub const FERN: f32 = 38.;

struct Hof {
    mitte: Vector3,
    radius: f32,
    dinge: Vec<crate::benennen::Hofteil>,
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
    dinge: Vec<crate::benennen::Hofteil>,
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
    graeber: crate::grab::Graeber,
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
    pub wagen: crate::karren::Wagen,
    stand: (usize, usize, u32),
    /// The fruit trees that bear, and whose they are.
    obst: Vec<(u32, regeln::Ort)>,
    /// Seconds until the paved fields are counted again: in a wide land there are a million to ask.
    zaehlt: f32,
}
pub(crate) fn zier(z: Zeug) -> Zier {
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
pub(crate) fn dazu(haufen: &mut Vec<Netz>, teile: &[Netz], t: Transform3D, folge: (f32, f32)) {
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
            graeber: crate::grab::Graeber::neu(&mut wurzel),
            wagen: crate::karren::Wagen::neu(&wurzel),
            wurzel,
            kommt: HashMap::new(),
            bau: HashMap::new(),
            spuren: HashMap::new(),
            schau: vec![],
            offen: vec![],
            takt: 0.,
            alle: HashMap::new(),
            stand: (0, 0, 0),
            obst: vec![],
            zaehlt: 0.,
        }
    }
    fn stueck(&mut self, z: Zier, saat: u64) -> Arc<zimmerei::Bau> {
        self.bau.entry((z, saat % 3)).or_insert_with(|| Arc::new(ziere(z, saat % 3))).clone()
    }
    pub fn paar(k: &mut Gd<Node3D>, netze: [&Gd<ArrayMesh>; 2], grenze: f32) -> Vec<Gd<MeshInstance3D>> {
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
    pub fn zeige(&mut self, welt: &Welt, haeuser: &mut Haeuser, tiere: &Tiere, leute: &crate::leute::Leute, obst: &[(u32, regeln::Ort)], abend: f32, tempo: f32, dt: f32) {
        if self.obst != obst {
            self.obst = obst.to_vec();
        }
        // Which ones, not how many: the next village may have just as many houses.
        let (alle, fertig) = haeuser.mit_hof(welt).fold((0usize, 0), |n, b| (n.0.wrapping_add((b.id as usize + 1).wrapping_mul(0x9E37_79B9)), n.1 + b.fertig() as usize));
        let um = Umstand::neu(welt);
        self.zaehlt -= dt;
        let mut belegt = self.stand.2;
        if self.zaehlt <= 0. || self.alle.is_empty() {
            (self.zaehlt, belegt) = (0.7, welt.land.belag.iter().filter(|b| **b > 0).count() as u32);
        }
        let stand = (alle, fertig, belegt);
        if stand != self.stand {
            self.stand = stand;
            if self.alle.is_empty() {
                self.baue(welt, haeuser, um, None);
            } else {
                self.raeume(welt, haeuser);
                self.offen = haeuser.mit_hof(welt).filter(|b| b.fertig()).map(|b| b.id).collect();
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
            let (Some(b), Some(h)) = (haus(welt, id), haeuser.alle.get(&id)) else { continue };
            if !self.kommt.contains_key(&id) && self.alle.get(&id).is_some_and(|x| x.spur != abdruck(&spuren(welt, b, h, um, &self.obst), b)) {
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
            let soll = haus(welt, *id).map_or(0., |b| {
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
        self.graeber.zeige(welt, stoffe);
        self.wagen.zeige(welt, haeuser, tiere, leute, abend, tempo * dt, dt);
    }
    /// The yards of houses that are gone go too.
    fn raeume(&mut self, welt: &Welt, haeuser: &Haeuser) {
        // Of the others only while one is near.
        let nah: std::collections::HashSet<u32> = haeuser.mit_hof(welt).map(|b| b.id).collect();
        self.alle.retain(|id, h| {
            // A condemned house keeps its yard until somebody has cleared it.
            let bleibt = haus(welt, *id).filter(|_| nah.contains(id)).is_some_and(|b| b.fertig() || b.abriss && h.steht > 0.);
            if !bleibt {
                h.knoten.queue_free();
            }
            bleibt
        });
        self.kommt.retain(|id, _| haus(welt, *id).filter(|_| nah.contains(id)).is_some_and(|b| b.fertig() || b.abriss && b.hof_steht > 0));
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
            let Some(b) = haus(welt, id) else { continue };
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
            let mitte = k.null.origin;
            let radius = k.dinge.iter().map(|d| d.reichweite(mitte)).fold(0., f32::max);
            self.alle.insert(id, Hof { mitte, radius, dinge: k.dinge, knoten, stand: k.stand, spur: k.spur, lampen, netze, licht: -1., steht, von, puppen, dampf });
        }
    }
    fn baue(&mut self, welt: &Welt, haeuser: &mut Haeuser, um: Umstand, nur: Option<u32>) {
        use std::hash::{Hash, Hasher};
        self.raeume(welt, haeuser);
        let anfang = self.alle.is_empty();
        for b in haeuser.mit_hof(welt).filter(|b| (b.fertig() || b.abriss && b.hof_steht > 0) && nur.is_none_or(|n| n == b.id)) {
            landschaft::atem::atme();
            let p = landschaft::profil::teil("Hof Soll");
            let v: Vec<Stueck> = welt.hof_soll(b);
            drop(p);
            let mut h = std::hash::DefaultHasher::new();
            b.zeltlager.hash(&mut h);
            v.iter().for_each(|s| (s.was, s.ort[0].to_bits(), s.ort[1].to_bits()).hash(&mut h));
            let neu = h.finish();
            let reste = haeuser.alle.get(&b.id).filter(|_| b.fertig()).map_or(vec![], |h| spuren(welt, b, h, um, &self.obst));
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
            let mut teile = Vec::with_capacity(v.len());
            // Where two lengths of fence meet stands one post, not two.
            let mut pfosten: Vec<(Vector3, f32, Transform3D, f32)> = vec![];
            for (i, s) in v.iter().enumerate() {
                let z = if b.zeltlager && s.was == Zeug::Brunnen { Zier::Wasserloch } else { zier(s.was) };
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
                teile.push(crate::benennen::Hofteil::neu(s.was, null * t, &bau));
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
                teile.push(crate::benennen::Hofteil::spur(s, null * t, &bau));
                dinge.push((bau, t, (0.5, 0.95)));
            }
            eigen.insert(0, Haufen { dinge, wo: Transform3D::IDENTITY, grenze: FERN });
            let (hin, her) = mpsc::channel();
            FAEDEN.with(|f| f.los(move || drop(hin.send(rechne(eigen)))));
            self.kommt.insert(b.id, Kommt { dinge: teile, her, da: None, einsatz: Einsaetze::default(), stand: neu, spur: abdruck, null, lichter, dampf, haengt, puppen });
        }
        if anfang {
            self.nimm(welt, haeuser, true);
        }
    }
    fn rest(&mut self, s: Spur, saat: u64) -> Arc<zimmerei::Bau> {
        self.spuren.entry((s, saat % 3)).or_insert_with(|| Arc::new(spur(s, saat % 3))).clone()
    }
}

impl Hoefe {
    pub fn benenne(&self, r: &mut crate::benennen::Strahl, w: &Welt) {
        for (id, h) in &self.alle {
            if !r.nah(h.mitte, h.radius) {
                continue;
            }
            for (i, s) in h.dinge.iter().enumerate() {
                if !s.sichtbar(i, h.steht, h.von as f32) {
                    continue;
                }
                s.benenne(r, || w.bau(*id));
            }
        }
    }
}
