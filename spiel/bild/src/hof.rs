//! Yards, carts and graves: everything that is neither house nor good.
use crate::formen::{Stoffe, lage, netz, sicht};
use crate::haeuser::{Haeuser, geraet, in_reihe, warenbild};
use crate::spuren::{Umstand, scheite, spuren};
use crate::tiere::Tiere;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::*;
use godot::prelude::*;
use regeln::hof::{Stueck, Zeug};
use regeln::leute::{Fuhre, Haltung, Rolle, Tun, Wirkung};
use regeln::{Art, Ort, Ware, Welt, abstand};
use std::collections::HashMap;
use zimmerei::{Netz, Spur, Zier, spur, ziere};

const FERN: f32 = 38.;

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
}
struct Karren {
    knoten: Gd<Node3D>,
    ladung: Gd<MultiMesh>,
    /// Carries the load, which slides when the cart is tipped.
    bett: Gd<MultiMeshInstance3D>,
    /// How far the shafts are lifted.
    hebt: f32,
    raeder: Vec<(Gd<MeshInstance3D>, Vector3, f32)>,
    geladen: Option<(Ware, u16)>,
    /// Middle and direction of a cart behind an ox.
    ort: Ort,
    blick: f32,
    zier: Zier,
    /// On its way from the shed to the yoke.
    rollt: bool,
}
fn weich(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// Angle of a cart that is tipped up over its wheels, as the hands go in bewegung/folgen.py.
fn gekippt(u: f32) -> (f32, f32) {
    let q = [(0.1, 0.), (0.42, 1.), (0.5, 0.86), (0.58, 1.), (0.68, 0.97), (1., 0.)].windows(2).find(|w| u <= w[1].0).map_or(0., |w| w[0].1 + (w[1].1 - w[0].1) * weich((u - w[0].0) / (w[1].0 - w[0].0)));
    (0.02 + 0.36 * q, q)
}
/// The load leaves the bed over its open front and stays on the ground while the cart comes down again.
fn rutscht(u: f32, winkel: f32) -> Transform3D {
    let (raus, faellt) = (weich((u - 0.3) / 0.36), weich((u - 0.46) / 0.2));
    let rad = Vector3::new(0., 0., -0.725);
    let dreh = Transform3D::new(Basis::IDENTITY, rad) * Transform3D::new(Basis::from_axis_angle(Vector3::RIGHT, winkel * faellt), Vector3::ZERO) * Transform3D::new(Basis::IDENTITY, -rad);
    dreh * Transform3D::new(Basis::IDENTITY, Vector3::new(0., -0.62 * faellt, -1.25 * raus))
}
pub struct Hoefe {
    wurzel: Gd<Node3D>,
    bau: HashMap<(Zier, u64), zimmerei::Bau>,
    spuren: HashMap<(Spur, u64), zimmerei::Bau>,
    /// Houses that are looked at next, a few per frame.
    schau: Vec<u32>,
    /// Yards to compare after something was built or paved.
    offen: Vec<u32>,
    takt: f32,
    alle: HashMap<u32, Hof>,
    karren: HashMap<u32, Karren>,
    /// Carts at rest, by shed.
    geparkt: HashMap<u32, Karren>,
    /// The pot in the ground and who dug it up.
    fund: Option<Fund>,
    graeber: Option<(usize, Gd<MeshInstance3D>)>,
    stand: (usize, usize, u32),
}
fn zier(z: Zeug) -> Zier {
    match z {
        Zeug::Brunnen => Zier::Brunnen,
        Zeug::Flechtzaun => Zier::Flechtzaun,
        Zeug::Lattenzaun => Zier::Lattenzaun,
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
        h.normale.extend(n.normale.iter().map(|p| (t.basis * Vector3::new(p[0], p[1], p[2])).normalized().to_array()));
        h.uv.extend(&n.uv);
        h.farbe.extend(&n.farbe);
        h.folge.extend(n.folge.iter().map(|f| folge.0 + (folge.1 - folge.0) * f));
        h.index.extend(n.index.iter().map(|i| i + v));
    }
}
fn abdruck(v: &[(Spur, Transform3D)], b: &regeln::bauen::Bau, um: Umstand) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    v.iter().for_each(|s| s.0.hash(&mut h));
    if b.art == Art::Wohnhaus {
        (scheite(b), um.waesche).hash(&mut h);
    }
    h.finish()
}
struct Fund {
    wer: u32,
    topf: Gd<Node3D>,
    muenzen: Gd<Node3D>,
    erde: Gd<Node3D>,
    lage: Transform3D,
    zeit: f32,
}
impl Hoefe {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Hoefe");
        eltern.add_child(&wurzel);
        Self {
            wurzel,
            bau: HashMap::new(),
            spuren: HashMap::new(),
            schau: vec![],
            offen: vec![],
            takt: 0.,
            alle: HashMap::new(),
            karren: HashMap::new(),
            geparkt: HashMap::new(),
            graeber: None,
            fund: None,
            stand: (0, 0, 0),
        }
    }
    fn stueck(&mut self, z: Zier, saat: u64) -> &zimmerei::Bau {
        self.bau.entry((z, saat % 3)).or_insert_with(|| ziere(z, saat % 3))
    }
    fn paar(&self, k: &mut Gd<Node3D>, nah: &[Netz], fern: &[Netz], stoffe: &Stoffe) -> Vec<Gd<MeshInstance3D>> {
        let mut v = vec![];
        for (n, von, bis) in [(nah, 0., FERN), (fern, FERN, 150.)] {
            let mut m = MeshInstance3D::new_alloc();
            m.set_mesh(&netz(n, stoffe));
            sicht(&m, von, bis);
            k.add_child(&m);
            v.push(m);
        }
        crate::formen::eine_mitte(&mut v);
        v
    }
    pub fn zeige(&mut self, welt: &Welt, haeuser: &mut Haeuser, tiere: &Tiere, leute: &crate::leute::Leute, abend: f32, regen: f32, dt: f32) {
        let fertig = welt.bauten.iter().filter(|b| b.fertig()).count();
        let um = Umstand::neu(welt, regen);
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
            if self.alle.get(&id).is_some_and(|x| x.spur != abdruck(&spuren(welt, b, h, um), b, um)) {
                self.baue(welt, haeuser, um, Some(id));
                break;
            }
        }
        let stoffe = &haeuser.stoffe;
        for (id, h) in &mut self.alle {
            let soll = welt.bau(*id).map_or(0., |b| if b.abriss { h.steht.min(welt.hof_stand(b).0) } else if b.hof_steht == regeln::bauen::ALLES { h.von as f32 } else { welt.hof_stand(b).0 });
            if soll != h.steht {
                h.steht += (soll - h.steht).clamp(-1.2 * dt, 0.8 * dt);
                for m in &mut h.netze {
                    m.set_instance_shader_parameter("fortschritt", &(h.steht / h.von as f32).to_variant());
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
                }
            }
        }
        // Who is still on the way has no cross yet.
        let zu = welt.graeber.iter().filter(|g| !g.offen).count();
        if self.graeber.as_ref().map_or(0, |g| g.0) != zu {
            if let Some((_, mut k)) = self.graeber.take() {
                k.queue_free();
            }
            let mut n = vec![];
            for (i, g) in welt.graeber.iter().enumerate().filter(|g| !g.1.offen) {
                let t = lage(g.ort, welt.land.y(g.ort) - 0.03 * (i % 3) as f32, welt.bauten[0].dreh + 0.08 * ((i * 7 % 5) as f32 - 2.));
                let b = self.stueck(Zier::Grabkreuz, i as u64);
                dazu(&mut n, &b.nah, t, (0., 0.));
            }
            let mut m = MeshInstance3D::new_alloc();
            m.set_mesh(&netz(&n, stoffe));
            sicht(&m, 0., 130.);
            self.wurzel.add_child(&m);
            self.graeber = Some((zu, m));
        }
        self.fund(welt, leute, dt);
        self.fahren(welt, stoffe, tiere, leute, dt);
    }
    /// A jug full of coins, half in the earth, until the finder picks it up and tucks it under his smock.
    fn fund(&mut self, welt: &Welt, leute: &crate::leute::Leute, dt: f32) {
        use regeln::{leute::Haltung, vorfall::Sache};
        let offen = welt.vorfall.as_ref().filter(|v| v.was == Sache::Fund).map(|v| v.mensch);
        if let Some(f) = &mut self.fund {
            if offen == Some(f.wer) {
                return;
            }
            f.zeit += dt;
            let hebt = welt.wer(f.wer).filter(|m| m.haltung == Haltung::Heben).map(|m| m.seit);
            if let (Some(p), Some(b)) = (leute.ort(f.wer), leute.blick(f.wer)) {
                // The hands close at the bottom of the lift. After it the jug goes to the belt.
                let weich = |x: f32| x.clamp(0., 1.).powi(2) * (3. - 2. * x.clamp(0., 1.));
                let (u, weg) = hebt.map_or((1., weich((f.zeit - 1.2) / 0.4)), |s| (weich((s - 0.5) / 0.65), 0.));
                let vorn = 0.42 - 0.26 * weg;
                let brust = Vector3::new(p.x + vorn * b.sin(), p.y + 0.92, p.z + vorn * b.cos());
                f.topf.set_transform(Transform3D::new(f.lage.basis * (1. - 0.75 * weg), f.lage.origin.lerp(brust, u)));
                f.topf.set_visible(weg < 1.);
                // The loose coins go into the jug first.
                let lose = 1. - weich(hebt.map_or(1., |s| s / 0.5));
                f.muenzen.set_scale(Vector3::ONE * lose.max(0.01));
                f.muenzen.set_visible(lose > 0.);
            }
            f.erde.set_position(f.lage.origin - Vector3::new(0., 0.02 * (f.zeit - 2.).max(0.), 0.));
            if f.zeit > 9. {
                f.topf.queue_free();
                f.erde.queue_free();
                self.fund = None;
            }
            return;
        }
        let Some(wer) = offen else { return };
        let (Some(p), Some(b)) = (leute.ort(wer), leute.blick(wer)) else { return };
        let (mut topf, mut muenzen, mut erde) = (Node3D::new_alloc(), Node3D::new_alloc(), Node3D::new_alloc());
        let dazu = |k: &mut Gd<Node3D>, name: &str, t: Transform3D| {
            let mut m = MeshInstance3D::new_alloc();
            if let Some(g) = geraet(name) {
                m.set_mesh(&g);
            }
            m.set_transform(t);
            sicht(&m, 0., 80.);
            k.add_child(&m);
        };
        let schief = |x: f32, y: f32, gross: f32| Basis::from_euler(EulerOrder::YXZ, Vector3::new(x, y, 0.2)) * gross;
        dazu(&mut topf, "krug", Transform3D::new(schief(0.7, 0.6, 2.1), Vector3::new(-0.14, 0.1, 0.)));
        for i in 0..5 {
            let w = i as f32 * 1.257;
            dazu(&mut erde, "erde", Transform3D::new(schief(1.5, w, 1.5), Vector3::new(0.27 * w.sin(), 0.01, 0.24 * w.cos())));
        }
        for i in 0..11 {
            let (w, r) = (i as f32 * 2.4, 0.1 + 0.03 * i as f32);
            dazu(&mut muenzen, "muenze", Transform3D::new(schief(1.45 + 0.2 * w.sin(), w, 1.6), Vector3::new(0.1 + r * w.sin(), 0.05, 0.1 + r * w.cos())));
        }
        let (s, c) = b.sin_cos();
        // Beside a stump, not inside it.
        let vorn = [p.x + 0.7 * s, p.z + 0.7 * c];
        let stumpf = welt.land.baeume.iter().any(|t| abstand(t.ort, vorn) < 0.9);
        let o = if stumpf { [p.x - 0.62 * c + 0.2 * s, p.z + 0.62 * s + 0.2 * c] } else { vorn };
        topf.add_child(&muenzen);
        let lage = lage(o, welt.land.y(o), b);
        for k in [&mut topf, &mut erde] {
            k.set_transform(lage);
            self.wurzel.add_child(&*k);
        }
        self.fund = Some(Fund { wer, topf, muenzen, erde, lage, zeit: 0. });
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
    }
    fn baue(&mut self, welt: &Welt, haeuser: &mut Haeuser, um: Umstand, nur: Option<u32>) {
        use std::hash::{Hash, Hasher};
        self.raeume(welt);
        let anfang = self.alle.is_empty();
        let mut gestapelt = std::mem::take(&mut haeuser.gestapelt);
        let stoffe = &haeuser.stoffe;
        for b in welt.bauten.iter().filter(|b| (b.fertig() || b.abriss && b.hof_steht > 0) && nur.is_none_or(|n| n == b.id)) {
            let v: Vec<Stueck> = welt.hof_soll(b);
            let mut h = std::hash::DefaultHasher::new();
            v.iter().for_each(|s| (s.was, s.ort[0].to_bits(), s.ort[1].to_bits()).hash(&mut h));
            let neu = h.finish();
            let reste = haeuser.alle.get(&b.id).map_or(vec![], |h| spuren(welt, b, h, um));
            let abdruck = abdruck(&reste, b, um);
            if self.alle.get(&b.id).is_some_and(|h| h.stand == neu && h.spur == abdruck)
                || v.is_empty() && reste.is_empty() && !self.alle.contains_key(&b.id) && b.art != Art::Fischer
            {
                continue;
            }
            let (soll, von) = welt.hof_stand(b);
            let von = von.max(1);
            let mut steht = if anfang || soll >= von as f32 { soll } else { 0. };
            if let Some(h) = self.alle.remove(&b.id) {
                h.knoten.clone().queue_free();
                steht = h.steht;
            }
            let null = lage(b.ort, welt.land.y(b.ort), b.dreh);
            let zurueck = null.affine_inverse();
            let (mut nah, mut fern, mut lichter) = (vec![], vec![], vec![]);
            // What belongs to the castle stands all over the valley: each place counts its own distance.
            let mut orte: Vec<(regeln::Ort, Vec<Netz>, Vec<Netz>)> = vec![];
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
                        gestapelt.insert(b.id);
                        Some(Spur::Holz(scheite(b)))
                    }
                    Zeug::Waescheleine if !um.waesche => Some(Spur::Leine),
                    _ => None,
                };
                let bau = match ersatz {
                    Some(r) => self.rest(r, b.saat),
                    None => self.stueck(z, b.saat + i as u64 / 3),
                };
                let folge = (i as f32 / von as f32, (i + 1) as f32 / von as f32);
                let (nah, fern) = if b.art == Art::Burg {
                    let k = orte.iter().position(|o| abstand(o.0, s.ort) < 14.).unwrap_or_else(|| {
                        orte.push((s.ort, vec![], vec![]));
                        orte.len() - 1
                    });
                    let o = &mut orte[k];
                    (&mut o.1, &mut o.2)
                } else {
                    (&mut nah, &mut fern)
                };
                dazu(nah, &bau.nah, t, folge);
                dazu(fern, &bau.fern, t, folge);
                lichter.extend(bau.lichter.iter().map(|p| t * Vector3::new(p[0], p[1], p[2])));
            }
            for (s, t) in reste {
                let bau = self.rest(s, b.saat);
                // The yard hangs on the ground at its middle, the house a little above.
                let t = zurueck * haeuser.alle[&b.id].lage * t;
                dazu(&mut nah, &bau.nah, t, (0.5, 0.95));
                dazu(&mut fern, &bau.fern, t, (0.5, 0.95));
            }
            if b.art == Art::Fischer {
                // The boat rocks nowhere, it is tied to the stage.
                let bau = self.stueck(Zier::Ruderboot, 0);
                let m = b.art.plan().mass;
                // It lies beside the stage where the water is deepest, or drawn up on the bank.
                let grund = |x: f32, z: f32| {
                    [[0., -2.1], [0., -1.], [0., 0.], [0., 1.], [0., 2.1], [0.5, 0.], [-0.5, 0.]].map(|d| null * Vector3::new(x + d[0], 0., z + d[1])).map(|p| welt.land.y([p.x, p.z])).into_iter().fold(f32::MIN, f32::max)
                };
                let plaetze = [1., -1.].into_iter().flat_map(|s| (0..8).map(move |i| (s * (m[0] / 2. + 1.1), m[1] / 2. - 2.2 + i as f32 * 0.5)));
                let (x, z) = plaetze.min_by(|a, b| (grund(a.0, a.1).max(-0.15) + a.1 * 0.01).total_cmp(&(grund(b.0, b.1).max(-0.15) + b.1 * 0.01))).unwrap();
                let mut t = Transform3D::new(Basis::from_axis_angle(Vector3::UP, 0.12), Vector3::new(x, 0., z));
                t.origin.y = 0.12f32.max(grund(x, z) + 0.24) - null.origin.y;
                dazu(&mut nah, &bau.nah, t, (0., 0.));
                dazu(&mut fern, &bau.fern, t, (0., 0.));
            }
            let mut k = Node3D::new_alloc();
            k.set_transform(null);
            let mut netze = self.paar(&mut k, &nah, &fern, stoffe);
            for (_, nah, fern) in &orte {
                netze.extend(self.paar(&mut k, nah, fern, stoffe));
            }
            for m in &mut netze {
                m.set_instance_shader_parameter("fortschritt", &(steht / von as f32).to_variant());
            }
            let lampen = lichter.into_iter().map(|p| crate::formen::lampe(&mut k, p, 7.5, false)).collect();
            self.wurzel.add_child(&k);
            self.alle.insert(b.id, Hof { knoten: k, stand: neu, spur: abdruck, lampen, netze, licht: -1., steht, von });
        }
        haeuser.gestapelt = gestapelt;
    }
    fn rest(&mut self, s: Spur, saat: u64) -> &zimmerei::Bau {
        self.spuren.entry((s, saat % 3)).or_insert_with(|| spur(s, saat % 3))
    }
    fn karren_bauen(&mut self, art: Zier, id: u32, stoffe: &Stoffe, start: (Ort, f32)) -> Karren {
        let bau = self.stueck(art, id as u64);
        let (nah, fern) = (bau.nah.clone(), bau.fern.clone());
        let dreht: Vec<_> = bau.dreht.iter().map(|d| (d.netz.clone(), Vector3::from_array(d.ort), Vector3::from_array(d.achse).normalized())).collect();
        let mut k = Node3D::new_alloc();
        self.paar(&mut k, &nah, &fern, stoffe);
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
        self.wurzel.add_child(&k);
        Karren { knoten: k, ladung: mm, bett: mk, hebt: 0.02, raeder, geladen: None, ort: start.0, blick: start.1, zier: art, rollt: false }
    }
    /// Carts: pushed by hand, or drawn behind an ox.
    fn fahren(&mut self, welt: &Welt, stoffe: &Stoffe, tiere: &Tiere, leute: &crate::leute::Leute, dt: f32) {
        // Unhitched at the shed the cart stays there until it is wanted again.
        let schuppen = |z: Zier| if z == Zier::Handkarren { Art::Karrenschuppen } else { Art::Ochsenstall };
        let weg: Vec<u32> = self
            .karren
            .iter()
            .filter(|(id, k)| !welt.wer(**id).is_some_and(|m| m.fuhre != Fuhre::Hand && (k.zier == Zier::Handkarren) == (m.fuhre == Fuhre::Karre)))
            .map(|(id, _)| *id)
            .collect();
        for id in weg {
            let mut k = self.karren.remove(&id).unwrap();
            let stall = welt.bauten.iter().find(|b| b.fertig() && b.art == schuppen(k.zier) && abstand(b.ort, k.ort) < 16. && !self.geparkt.contains_key(&b.id));
            match stall.filter(|_| k.zier != Zier::Haendlerwagen) {
                Some(b) => {
                    k.ladung.set_instance_count(0);
                    k.geladen = None;
                    self.geparkt.insert(b.id, k);
                }
                None => k.knoten.queue_free(),
            }
        }
        self.geparkt.retain(|id, k| {
            let da = welt.bau(*id).is_some_and(|b| b.fertig());
            if !da {
                k.knoten.queue_free();
            }
            da
        });
        // After loading, a shed whose carter has the day off shows its cart as well.
        for b in welt.bauten.iter().filter(|b| b.fertig() && matches!(b.art, Art::Karrenschuppen | Art::Ochsenstall)) {
            if self.geparkt.contains_key(&b.id) || welt.leute.iter().any(|m| m.arbeit == Some(b.id) && m.fuhre != Fuhre::Hand) {
                continue;
            }
            let art = if b.art == Art::Karrenschuppen { Zier::Handkarren } else { Zier::Ochsenkarren };
            let [_, o, z] = welt.stellplatz(b);
            let w = (z[0] - o[0]).atan2(z[1] - o[1]);
            // The hand cart stands in front of its pusher, the wagon behind the ox.
            let ort = if art == Zier::Handkarren { [o[0] + 1.19 * w.sin(), o[1] + 1.19 * w.cos()] } else { [o[0] - 3.6 * w.sin(), o[1] - 3.6 * w.cos()] };
            let mut k = self.karren_bauen(art, b.id, stoffe, (ort, w));
            k.knoten.set_transform(lage(ort, welt.land.y(ort), if art == Zier::Handkarren { w + std::f32::consts::PI } else { w }));
            self.geparkt.insert(b.id, k);
        }
        for m in welt.leute.iter().filter(|m| m.fuhre != Fuhre::Hand) {
            let art = match (m.fuhre, m.rolle) {
                (Fuhre::Karre, _) => Zier::Handkarren,
                (_, Rolle::Haendler(_)) => Zier::Haendlerwagen,
                _ => Zier::Ochsenkarren,
            };
            let ochse = tiere.ochse(m.id);
            if !self.karren.contains_key(&m.id) {
                let nah = |k: &Karren| k.zier == art && abstand(k.ort, m.ort) < 9.;
                let k = match self.geparkt.iter().find(|(_, k)| nah(k)).map(|(id, _)| *id) {
                    Some(id) => Karren { rollt: true, ..self.geparkt.remove(&id).unwrap() },
                    None => {
                        let start =
                            ochse.map_or(([m.ort[0] - 2.3 * m.blick.sin(), m.ort[1] - 2.3 * m.blick.cos()], m.blick), |(o, b)| ([o[0] - 2.3 * b.sin(), o[1] - 2.3 * b.cos()], b));
                        self.karren_bauen(art, m.id, stoffe, start)
                    }
                };
                self.karren.insert(m.id, k);
            }
            let k = self.karren.get_mut(&m.id).unwrap();
            let alt = k.ort;
            // Taking on, the goods come into sight in front of the cart as soon as it is tipped.
            let kippt = leute.kippt(m.id).filter(|_| m.fuhre == Fuhre::Karre && m.haltung != Haltung::Stehen).map(|u| (u, m.traegt.is_none()));
            let traegt = m.traegt.or_else(|| match m.plan.front() {
                Some(Tun::Tu(Haltung::Heben, _, Wirkung::Nimm(_, w, n))) if kippt.is_some_and(|k| k.0 > 0.44) => Some((*w, *n)),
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
                    // The grips are at the hands, the load in front.
                    let (s, c) = b.sin_cos();
                    k.ort = [p.x + 1.19 * s, p.z + 1.19 * c];
                    k.blick = b;
                    let (v, h) = (grund([k.ort[0] + 0.72 * s, k.ort[1] + 0.72 * c]), p.y);
                    let mut t = lage(k.ort, 0., b + std::f32::consts::PI);
                    // Standing, it rests on its legs; rolling, the grips are lifted.
                    let ruht = if m.tempo > 0.05 { 0.07 } else { 0.02 };
                    k.hebt = kippt.map_or(k.hebt + (ruht - k.hebt).clamp(-0.3 * dt, 0.3 * dt), |(u, _)| gekippt(u).0);
                    let hebt = k.hebt;
                    let hang = ((v - h) / 1.95).atan();
                    t.basis = t.basis * Basis::from_axis_angle(Vector3::RIGHT, hang - hebt);
                    t.origin.y = v - (t.basis * Vector3::new(0., 0., -0.725)).y;
                    t
                }
            };
            k.knoten.set_transform(t);
            let weg = abstand(alt, k.ort).min(0.5) * if ochse.is_some() { 1. } else { -1. };
            for (r, achse, halb) in &mut k.raeder {
                r.rotate_object_local(*achse, weg / *halb);
            }
            if k.geladen != traegt {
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
                for i in 0..n {
                    // Long goods lie along the cart; the trunk is modelled along its length already.
                    let mut q = laengs * in_reihe(traegt.unwrap().0, i as usize);
                    if ware == Some(regeln::Ware::Stamm) {
                        q = q * laengs.affine_inverse() * Transform3D::new(Basis::IDENTITY, Vector3::new(0., 0.12, 0.29));
                    }
                    let reihe = if hand { 0. } else { (i / 6) as f32 * 0.9 - 0.45 };
                    q.origin += boden + Vector3::new(0., 0., if lang { 0. } else { reihe });
                    k.ladung.set_instance_transform(i, q);
                }
            }
        }
    }
}
