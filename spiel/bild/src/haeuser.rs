//! Houses as they grow, and every good that lies in or before them.
use crate::formen::{Einsaetze, Rohflaeche, Stoffe, einsetzen, lade, lage, netz, rohnetz, rohschatten, sicht};
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::*;
use godot::prelude::*;
use regeln::{Art, Ware, Welt};
use std::collections::HashMap;

/// From this distance the coarse shape is enough.
const FERN: f32 = 88.;

pub struct Haus {
    pub knoten: Gd<Node3D>,
    /// Made when somebody first goes through it.
    pub tueren: HashMap<u8, crate::tuer::Tuer>,
    /// The boots before the chambers of the guest house, and the light in their doors.
    pub stiefel: Vec<[Gd<MeshInstance3D>; 2]>,
    teile: Vec<Gd<MeshInstance3D>>,
    schnee: Option<Gd<MeshInstance3D>>,
    /// The snow of the eaves is still to come.
    saum_offen: bool,
    heizt: bool,
    pub plan: std::rc::Rc<Form>,
    pub lage: Transform3D,
    fortschritt: f32,
    pub licht: f32,
    bluete: f32,
    lampen: Vec<Gd<OmniLight3D>>,
    rauch: Vec<Gd<GpuParticles3D>>,
    raeder: Vec<(Gd<MeshInstance3D>, Vector3)>,
    schwung: f32,
    stufe: u64,
    weg: Option<Gd<MeshInstance3D>>,
    /// Leans at the eaves while the roof is laid.
    leiter: Option<Gd<MeshInstance3D>>,
    /// What a travelling master has put on the roof: whose it is, the meshes, how much of it shows.
    schmuck: Option<(u8, Vec<Gd<MeshInstance3D>>, f32)>,
    /// The older stage of a wall, until the new one has grown round it.
    alt: Vec<Gd<MeshInstance3D>>,
    /// The scaffold round the part of the church that has just been finished, how much of it still stands, and the crane.
    geruest: Option<(Gd<MeshInstance3D>, f32)>,
    kran: Option<crate::kirche::Kran>,
    /// How far a little door is open.
    auf: f32,
    /// The damage it had, so that a new blow can be seen.
    wunde: f32,
}
impl Haus {
    /// How far along the ray the first wall or roof stands, only what is already built.
    pub fn trifft(&self, a: Vector3, r: Vector3, fortschritt: f32) -> Option<f32> {
        let innen = self.lage.affine_inverse();
        let (o, d) = (innen * a, innen.basis * r);
        let mut nah = f32::MAX;
        for n in &self.plan.bau.fern {
            for i in n.index.chunks_exact(3) {
                if n.folge.get(i[0] as usize).is_some_and(|f| *f > fortschritt) {
                    continue;
                }
                let [p, q, s] = [i[0], i[1], i[2]].map(|i| Vector3::from_array(n.ort[i as usize]));
                let (e, f) = (q - p, s - p);
                let h = d.cross(f);
                let det = e.dot(h);
                if det.abs() < 1e-9 {
                    continue;
                }
                let v = o - p;
                let u = v.dot(h) / det;
                let g = v.cross(e);
                let w = d.dot(g) / det;
                let t = f.dot(g) / det;
                if u >= 0. && w >= 0. && u + w <= 1. && t > 0.05 && t < nah {
                    nah = t;
                }
            }
        }
        (nah < f32::MAX).then_some(nah)
    }
}
/// The snow along the eaves. Finding the open edges takes long, so it is done beside the game.
enum Saum {
    Kommt(std::sync::mpsc::Receiver<Option<zimmerei::Netz>>),
    Da(Option<Gd<ArrayMesh>>),
}
/// One after the other, in a thread of its own.
fn saum_nebenher(netze: Vec<zimmerei::Netz>) -> std::sync::mpsc::Receiver<Option<zimmerei::Netz>> {
    type Auftrag = (Vec<zimmerei::Netz>, std::sync::mpsc::Sender<Option<zimmerei::Netz>>);
    static WERKSTATT: std::sync::OnceLock<std::sync::mpsc::Sender<Auftrag>> = std::sync::OnceLock::new();
    let (hin, her) = std::sync::mpsc::channel();
    let werkstatt = WERKSTATT.get_or_init(|| {
        let (hin, her) = std::sync::mpsc::channel::<Auftrag>();
        std::thread::spawn(move || her.iter().for_each(|(n, zurueck)| drop(zurueck.send(zimmerei::schnee::saum(&n)))));
        hin
    });
    let _ = werkstatt.send((netze, hin));
    her
}
pub struct Form {
    scheiben: Vec<crate::formen::Scheibe>,
    pub bau: zimmerei::Bau,
    /// For a castle: how high it is over each metre of its ground.
    hoehen: (usize, Vec<f32>),
    pub traufe: Vec<Vector3>,
    saum: std::cell::RefCell<Saum>,
    nah: Gd<ArrayMesh>,
    fern: Gd<ArrayMesh>,
    schatten: Gd<ArrayMesh>,
    dreht: Vec<(Gd<ArrayMesh>, Vector3, Vector3)>,
    weg: Option<Gd<ArrayMesh>>,
    geruest: Option<Gd<ArrayMesh>>,
}
/// All of a shape that can be worked out without Godot.
struct Rohform {
    scheiben: Vec<crate::formen::Scheibe>,
    traufe: Vec<Vector3>,
    nah: Vec<Rohflaeche>,
    fern: Vec<Rohflaeche>,
    schatten: Vec<Rohflaeche>,
    dreht: Vec<(Vec<Rohflaeche>, Vector3, Vector3)>,
    weg: Option<Vec<Rohflaeche>>,
    geruest: Option<Vec<Rohflaeche>>,
    bau: zimmerei::Bau,
    hoehen: (usize, Vec<f32>),
}
impl Rohform {
    fn neu(art: Art, saat: u64) -> Self {
        let mut weg = None;
        if art == Art::Stadtkirche {
            let k = crate::kirche::aus_schluessel(saat);
            let bau = zimmerei::kirche(k);
            let hoehen = bau.hoehen();
            let geruest = zimmerei::kirche_geruest(k).map(|g| rohnetz(&g.nah));
            return Self { hoehen, geruest, ..Self::gebaut(bau, zimmerei::kirche_notwand(k).map(|n| n.nah), true) };
        }
        let bau = match art {
            // While the masons are at work only what the next stage keeps.
            Art::Burg if saat >= UMBAU => {
                let (mut alt, neu) = (zimmerei::burg_stufe((saat - UMBAU) as u8, 0), zimmerei::burg_stufe((saat - UMBAU) as u8 + 1, 0));
                alt.nah = schnitt(&neu.nah, alt.nah, true);
                alt.fern = schnitt(&neu.fern, alt.fern, true);
                let bleibt = |v: &[[f32; 3]], p: &[f32; 3]| v.iter().any(|q| (0..3).all(|k| (p[k] - q[k]).abs() < 0.05));
                alt.rauch.retain(|p| bleibt(&neu.rauch, p));
                alt.lichter.retain(|p| bleibt(&neu.lichter, p));
                alt
            }
            Art::Burg => zimmerei::burg_stufe(saat as u8, 0),
            // What the next stage has and this one has not.
            _ if art.burgteil() => {
                let stufe = Art::BURG.iter().position(|a| *a == art).unwrap_or(0) as u8;
                let (alt, mut neu) = (zimmerei::burg_stufe(stufe, 0), zimmerei::burg_stufe(stufe + 1, 0));
                weg = Some(schnitt(&neu.nah, alt.nah.clone(), false));
                (neu.nah, neu.fern) = (schnitt(&alt.nah, neu.nah, false), schnitt(&alt.fern, neu.fern, false));
                (neu.lichter, neu.rauch, neu.dreht) = (vec![], vec![], vec![]);
                neu
            }
            _ => {
                let (art, los) = (zart(art).unwrap(), saat % 8 * 7919 + art as u64);
                if matches!(art, zimmerei::Art::Acker | zimmerei::Art::Weide) {
                    return Self::aus(zimmerei::baue_ohne(art, los, (saat >> 8) as u32), weg);
                }
                let mut bau = zimmerei::baue(art, los);
                bau.schmiege(schmal(saat >> 8));
                bau
            }
        };
        let hoehen = if art == Art::Burg || art.burgteil() { bau.hoehen() } else { Default::default() };
        Self { hoehen, ..Self::gebaut(bau, weg, true) }
    }
    /// A fence goes up and down with the ground, post by post. What has legs or a roof stays in shape and follows as a whole.
    fn am_hang(welt: &Welt, b: &regeln::bauen::Bau, ohne: u32) -> Self {
        let mut bau = zimmerei::baue_ohne(zart(b.art).unwrap(), b.saat % 8 * 7919 + b.art as u64, ohne);
        let null = boden(welt, b.art, b.ort, b.dreh);
        let y = |p: [f32; 2]| welt.land.y(b.welt(p)) - null;
        let starr: Vec<([f32; 2], [f32; 2], f32)> = if b.art == Art::Weide {
            vec![
                ([-3.514, -4.044], [2., 2.75], [[-1.5, -2.2], [1.5, -2.2], [-1.5, 2.2], [1.5, 2.2]].map(|d| y([d[0] - 3.514, d[1] - 4.044])).into_iter().fold(f32::MAX, f32::min)),
                ([3.756, 3.583], [1.3, 1.3], y([3.756, 3.583])),
            ]
        } else {
            vec![([3.347, 2.473], [1.2, 1.2], y([3.347, 2.473]))]
        };
        let hub = |x: f32, z: f32| starr.iter().find(|(m, r, _)| (x - m[0]).abs() < r[0] && (z - m[1]).abs() < r[1]).map_or_else(|| y([x, z]), |s| s.2);
        for n in bau.nah.iter_mut().chain(&mut bau.fern) {
            for p in &mut n.ort {
                p[1] += hub(p[0], p[2]);
            }
        }
        for p in &mut bau.plaetze {
            p.ort[1] += hub(p.ort[0], p.ort[2]);
        }
        Self::aus(bau, None)
    }
    fn aus(bau: zimmerei::Bau, weg: Option<Vec<zimmerei::Netz>>) -> Self {
        Self::gebaut(bau, weg, false)
    }
    /// `fest`: worked out beside the game, so there is time to find out what nobody sees of it.
    fn gebaut(bau: zimmerei::Bau, weg: Option<Vec<zimmerei::Netz>>, fest: bool) -> Self {
        let v = |a: [f32; 3]| Vector3::from_array(a);
        let dreht = bau.dreht.iter().map(|d| (rohnetz(&d.netz), v(d.ort), crate::formen::richtung(v(d.achse), Vector3::UP))).collect();
        let scheiben = bau.nah.iter().filter(|n| n.stoff == zimmerei::Stoff::Glas).flat_map(crate::formen::scheiben).filter(|s| s.mitte.y < 3.25).collect();
        // Find the lowest exposed roof lip once per model.
        let dach = bau
            .fern
            .iter()
            .filter(|n| matches!(n.stoff, zimmerei::Stoff::Schindel | zimmerei::Stoff::Ziegel | zimmerei::Stoff::Stroh))
            .flat_map(|n| n.ort.iter().zip(&n.normale))
            .filter(|(p, n)| p[1] > 1.8 && n[1] > 0.31);
        let tief = dach.clone().map(|(p, _)| p[1]).fold(f32::MAX, f32::min);
        let traufe = dach.filter(|(p, _)| p[1] < tief + 0.12).map(|(p, n)| v(*p) + v(*n) * 0.07).collect();
        Self {
            scheiben,
            traufe,
            nah: if fest { crate::formen::rohnetz_haus(&bau.nah) } else { rohnetz(&bau.nah) },
            fern: rohnetz(&bau.fern),
            schatten: rohschatten(&bau.fern),
            dreht,
            weg: weg.map(|w| rohnetz(&w)),
            geruest: None,
            bau,
            hoehen: Default::default(),
        }
    }
}
pub struct Haeuser {
    /// The gate under the ram, and the seconds since the last blow.
    pub rammstoss: Option<(u32, f32)>,
    pub schein: crate::schein::Schein,
    karte: Gd<ImageTexture>,
    wurzel: Gd<Node3D>,
    pub stoffe: Stoffe,
    formen: HashMap<(Art, u64), std::rc::Rc<Form>>,
    /// Shapes on their way from the workshop.
    werkstatt: HashMap<(Art, u64), std::sync::mpsc::Receiver<Rohform>>,
    /// Those that have arrived and are handed to Godot, one mesh in each picture.
    halb: HashMap<(Art, u64), (Rohform, Einsaetze)>,
    /// Worked out all at once while a village loads.
    vorrat: HashMap<(Art, u64), Rohform>,
    /// The piece of a wall that is being handed over, for which site and stage.
    mauerstueck: Option<((u32, u64), (Rohform, Einsaetze))>,
    pub alle: HashMap<u32, Haus>,
    /// Homes whose firewood stands in a rack beside the wall.
    pub gestapelt: std::collections::HashSet<u32>,
    waren: Waren,
    hausrat: crate::hausrat::Hausrat,
    rauchstoff: Gd<ShaderMaterial>,
    saeulenstoff: Gd<ShaderMaterial>,
    dampfstoff: Gd<ShaderMaterial>,
    schneestoff: Gd<ShaderMaterial>,
    vorschau: Option<(Art, Gd<MeshInstance3D>, Gd<ShaderMaterial>)>,
    takt: f32,
    /// The next map of the light on the ground, and whether it is out of date again.
    maler: (Option<std::sync::mpsc::Receiver<Vec<u8>>>, bool),
    plan: Plan,
}
/// What decides about the shapes of houses besides their kind.
#[derive(Default)]
struct Plan {
    wehr: (u64, HashMap<u32, (zimmerei::Wehrbau, u64)>),
    /// Where everything stands, whose roof has to be narrower for a neighbour and which field shares a fence.
    eng: (u64, HashMap<u32, u64>),
    /// Fields and pastures on uneven ground, and how it lies there. Asked again when the ground has moved.
    haenge: ((u32, usize), HashMap<u32, u64>),
}
impl Plan {
    fn frisch(&mut self, welt: &Welt) {
        let stempel = crate::wehr::stempel(welt);
        if self.wehr.0 != stempel {
            let _p = landschaft::profil::teil("Haus Gestalt");
            let karte = welt.bauten.iter().filter(|b| b.wehr.is_some()).map(|b| {
                let g = crate::wehr::gestalt(welt, b, b.stufe);
                (b.id, (g, crate::wehr::schluessel(&g, b.wehr.as_ref().and_then(|w| w.steht))))
            });
            self.wehr = (stempel, karte.collect());
        }
        // Whoever gets a close neighbour shortens the roof on that side.
        let orte = welt.bauten.iter().fold(welt.bauten.len() as u64, |h, b| {
            (h ^ b.id as u64).wrapping_mul(0x100000001b3) ^ (b.ort[0].to_bits() as u64) << 16 ^ b.ort[1].to_bits() as u64 ^ (b.dreh.to_bits() as u64) << 24 ^ b.fertig() as u64
        });
        if self.eng.0 != orte {
            let daecher = welt.enge_dachraender().into_iter().map(|(id, u)| (id, packe(u)));
            self.eng = (orte, daecher.chain(welt.doppelte_zaeune().into_iter().map(|(id, z)| (id, z as u64))).collect());
        }
        let gelaende = (welt.land.gestalt, welt.bauten.len());
        if self.haenge.0 != gelaende {
            let zaeune = welt.bauten.iter().filter(|b| matches!(b.art, Art::Acker | Art::Weide));
            self.haenge = (gelaende, zaeune.map(|b| (b.id, hang(welt, b))).filter(|h| h.1 > 0).collect());
        }
    }
}
/// The shapes a village needs that are the same everywhere, each once.
fn verschieden(welt: &Welt, plan: &Plan) -> Vec<(Art, u64)> {
    let umbau = welt.bauten.iter().any(|b| b.art.burgteil());
    let offen = welt
        .bauten
        .iter()
        .filter(|b| b.kirche.is_none() && b.art != Art::Stadtkirche && zart(b.art).is_some() && !plan.wehr.1.contains_key(&b.id) && !plan.haenge.1.contains_key(&b.id));
    let mut wer: Vec<_> = offen
        .map(|b| {
            let eng = plan.eng.1.get(&b.id).copied().unwrap_or(0) << 8;
            schluessel(b.art, if b.art == Art::Burg { b.stufe as u64 + if umbau { UMBAU } else { eng } } else { b.saat % 8 + eng })
        })
        .collect();
    let mut da = std::collections::HashSet::new();
    wer.retain(|k| da.insert(*k));
    wer
}
/// The houses of a village, worked out on the other cores while the ground is still being laid.
pub struct Vorarbeit(std::thread::JoinHandle<HashMap<(Art, u64), Rohform>>);
pub fn vorarbeit(welt: &Welt) -> Vorarbeit {
    let welt = welt.clone();
    Vorarbeit(std::thread::spawn(move || {
        let mut plan = Plan::default();
        plan.frisch(&welt);
        landschaft::atem::viele(&verschieden(&welt, &plan), |&k| (k, Rohform::neu(k.0, k.1))).into_iter().collect()
    }))
}
/// Has the usual houses worked out once, for the file that comes with the game: the town behind the title, the first valleys, and every kind in all its seeds.
pub fn vorrat_anlegen(titel: &str) {
    let mut wer: Vec<_> = Art::ALLE
        .into_iter()
        .filter(|a| zart(*a).is_some() && !matches!(a, Art::Burg | Art::Stadtkirche) && !a.burgteil())
        .flat_map(|a| (0..8).map(move |s| schluessel(a, s)))
        .collect();
    wer.extend(Art::BURG.iter().map(|a| schluessel(*a, 0)));
    wer.extend((0..=Art::BURG.len() as u64).map(|s| schluessel(Art::Burg, s)));
    for w in Welt::laden(titel).into_iter().chain((0..3).map(Welt::neu)) {
        let mut plan = Plan::default();
        plan.frisch(&w);
        wer.extend(verschieden(&w, &plan));
    }
    let mut da = std::collections::HashSet::new();
    wer.retain(|k| da.insert(*k));
    landschaft::atem::viele(&wer, |k| drop(Rohform::neu(k.0, k.1)));
}
/// One key for all houses of the same shape.
fn schluessel(art: Art, saat: u64) -> (Art, u64) {
    (art, if matches!(art, Art::Burg | Art::Stadtkirche) { saat } else { saat % 8 + (saat >> 8 << 8) })
}
/// Overhangs of a roof in steps of ten centimetres, one byte for each side, 0 where nothing limits it.
fn packe(u: [f32; 4]) -> u64 {
    u.iter().enumerate().map(|(k, x)| ((x * 10.).floor() as u64 + 1) << (8 * k)).sum()
}
fn schmal(p: u64) -> [Option<f32>; 4] {
    [0, 1, 2, 3].map(|k| (p >> (8 * k)) & 255).map(|x| (x > 0).then(|| (x - 1) as f32 / 10.))
}
/// How the ground lies along a fence, 0 if it is level.
fn hang(welt: &Welt, b: &regeln::bauen::Bau) -> u64 {
    use std::hash::Hasher;
    let [x, z] = b.art.plan().mass.map(|m| m / 2.);
    let null = boden(welt, b.art, b.ort, b.dreh);
    let punkte = (-4..=4).flat_map(|k| [[-x, z * k as f32 / 4.], [x, z * k as f32 / 4.], [x * k as f32 / 4., -z], [x * k as f32 / 4., z]]);
    let h: Vec<i32> = punkte.map(|p| ((welt.land.y(b.welt(p)) - null) * 20.).round() as i32).collect();
    if h.iter().all(|h| h.abs() < 2) {
        return 0;
    }
    let mut s = std::hash::DefaultHasher::new();
    h.iter().for_each(|h| s.write_i32(*h));
    s.finish() | 1 << 63
}
// Low windows cast their long pools into the same map, including the mullions.
fn lichtkarte(fenster: &[(Vector3, Vector3, f32)], n: usize) -> Vec<u8> {
    let r = n as f32 / regeln::N as f32;
    let rand = 4.75 * r;
    let mut karte = vec![0u8; n * n];
    for &(p, d, hell) in fenster {
        let x = p.x * r + 0.5 * n as f32 - 0.5;
        let y = p.z * r + 0.5 * n as f32 - 0.5;
        for j in (y - rand) as usize..=((y + rand) as usize).min(n - 1) {
            for i in (x - rand) as usize..=((x + rand) as usize).min(n - 1) {
                let u = (i as f32 - x) / r;
                let v = (j as f32 - y) / r;
                let z = d.x * u + d.z * v;
                if !(0. ..4.6).contains(&z) {
                    continue;
                }
                let q = (d.z * u - d.x * v + 0.11 * z).abs() / (0.48 + 0.18 * z);
                let kern = (1. - (z - 1.96).powi(2) * 0.20).max(0.);
                let licht = (1. - q * q * 0.38).max(0.) * kern;
                let quer = ((z - 1.83).abs() * 4.8).min(1.);
                let kreuz = 0.45 + 0.55 * quer * (q * 5.).min(1.);
                let a = &mut karte[j * n + i];
                *a = a.saturating_add((licht * licht * kreuz * hell * 196.) as u8);
            }
        }
    }
    karte
}

fn zart(a: Art) -> Option<zimmerei::Art> {
    use zimmerei::Art as Z;
    Some(match a {
        Art::Burg => Z::Burg,
        Art::Lager => Z::Lager,
        Art::Wohnhaus => Z::Wohnhaus,
        Art::Forsthuette => Z::Forsthuette,
        Art::Uferhaus => Z::Uferhaus,
        Art::Bauernhof => Z::Bauernhof,
        Art::Berghuette => Z::Berghuette,
        Art::Muehle => Z::Muehle,
        Art::Handwerkerhaus => Z::Handwerkerhaus,
        Art::Marktplatz => Z::Marktplatz,
        Art::Taverne => Z::Taverne,
        Art::Wachturm => Z::Wachturm,
        Art::Holzfaeller => Z::Holzfaeller,
        Art::Saege => Z::Saege,
        Art::Foerster => Z::Foerster,
        Art::Fischer => Z::Fischer,
        Art::Salzerei => Z::Salzerei,
        Art::Acker => Z::Acker,
        Art::Weide => Z::Weide,
        Art::Ochsenstall => Z::Ochsenstall,
        Art::Vorposten => Z::Vorposten,
        Art::Backstube => Z::Backstube,
        Art::Steinbruch => Z::Steinbruch,
        Art::Stollen => Z::Stollen,
        Art::Schmiede => Z::Schmiede,
        Art::Keller => Z::Keller,
        Art::Braukeller => Z::Braukeller,
        Art::Gaestekammer => Z::Gaestekammer,
        Art::Karrenschuppen => Z::Karrenschuppen,
        Art::Mauer => Z::Mauer,
        Art::Tor => Z::Tor,
        Art::Eckturm => Z::Eckturm,
        Art::Brunnenhaus => Z::Brunnenhaus,
        Art::Gaestehaus => Z::Gaestehaus,
        Art::Glockenturm => Z::Glockenturm,
        Art::Marktkreuz => Z::Marktkreuz,
        Art::Stadtkirche | Art::Weg | Art::Bergfried | Art::Palas | Art::Rundtuerme | Art::Stadtburg => return None,
    })
}
/// The ground under a house.
pub fn boden(welt: &Welt, art: Art, ort: [f32; 2], dreh: f32) -> f32 {
    welt.land.boden_unter(art, ort, dreh)
}
impl Haus {
    /// Ladder and places in the valley: foot, eaves, and the knees of the roofer with the way they face.
    /// A finished house gets something on its roof that was not in the plan.
    fn schmuecken(&mut self, wer: u8, stoffe: &Stoffe) {
        for mut t in self.schmuck.take().into_iter().flat_map(|x| x.1) {
            t.queue_free();
        }
        let Some([nah, fern]) = zimmerei::schmuck::schmuck(&self.plan.bau, wer) else { return };
        let mut teile = vec![];
        for (mesh, von, bis, wurf) in
            [(netz(&nah, stoffe), 0., FERN, Wurf::OFF), (netz(&fern, stoffe), FERN, 0., Wurf::OFF), (einsetzen(&rohschatten(&fern), stoffe), 0., 0., Wurf::SHADOWS_ONLY)]
        {
            let mut m = MeshInstance3D::new_alloc();
            m.set_mesh(&mesh);
            m.set_cast_shadows_setting(wurf);
            sicht(&m, von, bis);
            self.knoten.add_child(&m);
            teile.push(m);
        }
        // Tiles laid on tiles throw no shadow worth it, and under snow only the shadow would show.
        teile[2].set_visible(wer != 1);
        crate::formen::eine_mitte(&mut teile[..2]);
        self.schmuck = Some((wer, teile, -1.));
    }
    pub fn dachwege(&self) -> Option<(Vector3, Vector3, Vec<(Vector3, f32, f32)>)> {
        let d = self.plan.bau.dachdecker.as_ref()?;
        let v = |p: [f32; 3]| self.lage * Vector3::new(p[0], p[1], p[2]);
        let (u, o) = (v(d.leiter_fuss), v(d.leiter_kopf));
        let dreh = self.lage.basis.col_c();
        let dreh = dreh.x.atan2(dreh.z);
        Some((u, o - crate::formen::richtung(o - u, Vector3::UP) * 0.63, d.plaetze.iter().map(|p| (v(p.ort), p.blick + dreh, p.neigung)).collect()))
    }
}
/// The roofer's ladder against the eaves, not to be seen yet.
fn leiter(k: &mut Gd<Node3D>, d: &zimmerei::Dachdecker, stoffe: &Stoffe) -> Gd<MeshInstance3D> {
    let v = |p: [f32; 3]| Vector3::from_array(p);
    let (u, o) = (v(d.leiter_fuss), v(d.leiter_kopf));
    let hoch = crate::formen::richtung(o - u, Vector3::UP);
    let quer = crate::formen::richtung(Vector3::UP.cross(hoch), Vector3::RIGHT);
    let mut m = MeshInstance3D::new_alloc();
    // Long enough to hold on to while the feet are at the eaves.
    m.set_mesh(&netz(&zimmerei::leiter((o - u).length() + 0.9).nah, stoffe));
    m.set_transform(Transform3D::new(Basis::from_cols(quer, hoch, quer.cross(hoch)), u));
    m.set_instance_shader_parameter("fortschritt", &1f32.to_variant());
    m.set_visible(false);
    sicht(&m, 0., 120.);
    k.add_child(&m);
    m
}
impl Haeuser {
    /// Sails and wheels where they began, so that two pictures can be compared.
    #[cfg(werkzeug)]
    pub fn raeder_zurueck(&mut self) {
        for (m, _) in self.alle.values_mut().filter(|h| h.schwung > 0.).flat_map(|h| &mut h.raeder) {
            m.set_rotation(Vector3::ZERO);
        }
    }
    /// What the rules must know about ladders and roofs of houses that grow.
    pub fn daecher(&self, welt: &mut Welt) {
        // Finished houses have forgotten their ladder; the travelling master needs it once more.
        let wird = welt.baumeister.da.as_ref().map(|g| g.bau);
        for b in welt.bauten.iter_mut().filter(|b| b.dach.is_none() && (b.fortschritt < 0.7 || Some(b.id) == wird)) {
            let Some(h) = self.alle.get(&b.id) else { continue };
            let (Some((u, o, p)), Some(d)) = (h.dachwege(), h.plan.bau.dachdecker.as_ref()) else { continue };
            let mut weit = 0.;
            let mut von = o;
            let wege = p
                .iter()
                .map(|x| {
                    weit += von.distance_to(x.0);
                    von = x.0;
                    weit
                })
                .collect();
            b.dach = Some(regeln::bauen::Dach { fuss: [u.x, u.z], blick: [o.x, o.z], hoch: u.distance_to(o), wege, von: d.von, bis: d.bis });
        }
    }
    pub fn tueren(&mut self, offen: &std::collections::HashSet<(u32, u8)>, dt: f32) {
        crate::tuer::zeige(&mut self.alle, offen, &self.stoffe, dt);
    }
    /// What stands in the way of a sound: where it stands, how wide and deep it is, how high.
    pub fn kloetze<'a>(&'a self, welt: &'a Welt) -> impl Iterator<Item = (Transform3D, [f32; 2], f32)> + 'a {
        let offen = |a: Art| matches!(a, Art::Weg | Art::Weide | Art::Acker | Art::Marktplatz);
        welt.bauten.iter().filter(move |b| !offen(b.art) && b.fortschritt > 0.5).filter_map(|b| {
            // Below the ridge a roof is half air, and the castle is half yard.
            let voll = if b.art == Art::Burg { 0.4 } else { 0.8 };
            self.alle.get(&b.id).map(|h| (h.lage, b.mass(), h.plan.bau.hoehe * voll))
        })
    }
    /// Height of the roof over a place, 0 where the sky is free.
    pub fn dach(&self, welt: &Welt, p: regeln::Ort) -> f32 {
        welt.bauten
            .iter()
            .filter(|b| {
                !matches!(b.art, Art::Burg | Art::Weg | Art::Weide | Art::Acker | Art::Marktplatz | Art::Stadtkirche) && !b.art.burgteil() && b.fortschritt > 0.5 && b.drin(p, 0.4)
            })
            .filter_map(|b| self.alle.get(&b.id).map(|h| h.lage.origin.y + h.plan.bau.hoehe))
            .fold(0., f32::max)
    }
    /// The same with everything the eye itself must stay out of: the towers of the castle and the crags.
    pub fn hindernis(&self, welt: &Welt, p: regeln::Ort) -> f32 {
        let burg = welt
            .bauten
            .iter()
            .filter(|b| ((b.art == Art::Burg || b.art.burgteil()) && b.fortschritt > 0.5 || b.kirche.is_some() && (b.stufe > 0 || b.fertig())) && b.drin(p, 1.))
            .filter_map(|b| {
                let h = self.alle.get(&b.id)?;
                let (n, hoch) = &h.plan.hoehen;
                let q = h.lage.affine_inverse() * Vector3::new(p[0], 0., p[1]);
                let [i, j] = [q.x + h.plan.bau.mass[0] / 2. + 1., q.z + h.plan.bau.mass[1] / 2. + 1.].map(|k| k.max(0.) as usize);
                (i < *n).then(|| hoch.get(j * n + i)).flatten().map(|y| h.lage.origin.y + y)
            });
        let fels = if welt.land.ist_fels(p) { welt.land.y(p) + 3. } else { 0. };
        burg.fold(self.dach(welt, p).max(fels), f32::max)
    }
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Haeuser");
        eltern.add_child(&wurzel);
        let mut r = ShaderMaterial::new_gd();
        r.set_shader(&load::<Shader>("res://shader/rauch.gdshader"));
        let mut schneestoff = ShaderMaterial::new_gd();
        schneestoff.set_shader(&load::<Shader>("res://shader/schneesaum.gdshader"));
        r.set_shader_parameter("rausch", &rausch().to_variant());
        let mut saeulenstoff = r.duplicate_resource();
        saeulenstoff.set_shader_parameter("saeule", &1f32.to_variant());
        let mut dampfstoff = r.duplicate_resource();
        dampfstoff.set_shader_parameter("dampf", &1f32.to_variant());
        let stoffe = Stoffe::gemerkt();
        schneestoff.set_shader_parameter("bild", &stoffe.bild());
        // The goods look for their shapes as soon as they are there.
        geraete_dazu(crate::festplatz::eigenes(&stoffe));
        Self {
            rammstoss: None,
            karte: load("res://natur/lichtkarte.tres"),
            waren: Waren::neu(&mut wurzel),
            hausrat: Default::default(),
            schein: crate::schein::Schein::neu(&mut wurzel, &stoffe),
            wurzel,
            stoffe,
            formen: HashMap::new(),
            werkstatt: HashMap::new(),
            vorrat: HashMap::new(),
            halb: HashMap::new(),
            mauerstueck: None,
            alle: HashMap::new(),
            rauchstoff: r,
            saeulenstoff,
            dampfstoff,
            schneestoff,
            gestapelt: Default::default(),
            vorschau: None,
            takt: 0.,
            maler: (None, false),
            plan: Default::default(),
        }
    }
    /// The shape of a house. The first of its kind is worked out beside the game: until then nothing, unless one waits.
    /// Above the lowest byte the seed carries how far its roof may reach, see `packe`, or the stretches of fence a field leaves out.
    fn form(&mut self, art: Art, saat: u64, warten: bool) -> Option<std::rc::Rc<Form>> {
        let k = schluessel(art, saat);
        let saat = k.1;
        if let Some(f) = self.formen.get(&k) {
            return Some(f.clone());
        }
        if !art.burgteil() && art != Art::Stadtkirche {
            zart(art)?;
        }
        if warten {
            let roh = self.vorrat.remove(&k).unwrap_or_else(|| Rohform::neu(art, saat));
            let f = self.fertige(roh);
            self.formen.insert(k, f.clone());
            return Some(f);
        }
        if !self.halb.contains_key(&k) {
            let her = self.werkstatt.entry(k).or_insert_with(|| {
                let (hin, her) = std::sync::mpsc::channel();
                std::thread::spawn(move || hin.send(Rohform::neu(art, saat)));
                her
            });
            let roh = her.try_recv().ok()?;
            self.werkstatt.remove(&k);
            self.halb.insert(k, (roh, Einsaetze::default()));
        }
        let (roh, einsatz) = self.halb.get_mut(&k).unwrap();
        if !einsatz.weiter(&[&roh.nah, &roh.fern, &roh.schatten], &self.stoffe) {
            return None;
        }
        let (roh, einsatz) = self.halb.remove(&k).unwrap();
        let f = self.zusammen(roh, einsatz.netze);
        self.formen.insert(k, f.clone());
        Some(f)
    }
    fn saumnetz(&self, saum: zimmerei::Netz) -> Gd<ArrayMesh> {
        let mut m = netz(&[saum], &self.stoffe);
        m.surface_set_material(0, &self.schneestoff);
        m
    }
    /// The snow for this shape as soon as it is there. Nothing: ask again.
    fn saum(&self, f: &Form) -> Option<Option<Gd<ArrayMesh>>> {
        let mut s = f.saum.borrow_mut();
        if let Saum::Kommt(her) = &*s {
            let neu = match her.try_recv() {
                Ok(n) => n,
                Err(std::sync::mpsc::TryRecvError::Empty) => return None,
                Err(_) => None,
            };
            *s = Saum::Da(neu.map(|n| self.saumnetz(n)));
        }
        let Saum::Da(m) = &*s else { return None };
        Some(m.clone())
    }
    fn fertige(&self, r: Rohform) -> std::rc::Rc<Form> {
        let _p = landschaft::profil::teil("Haus Netze");
        let netze = [&r.nah, &r.fern, &r.schatten].map(|f| {
            landschaft::atem::atme();
            einsetzen(f, &self.stoffe)
        });
        self.zusammen(r, netze.to_vec())
    }
    fn zusammen(&self, r: Rohform, netze: Vec<Gd<ArrayMesh>>) -> std::rc::Rc<Form> {
        let m = |f: &[Rohflaeche]| einsetzen(f, &self.stoffe);
        let [nah, fern, schatten] = netze.try_into().unwrap();
        let kirche = r.geruest.is_some() || r.bau.mass == zimmerei::KIRCHENMASS;
        std::rc::Rc::new(Form {
            traufe: r.traufe,
            saum: {
                // Only roofs have eaves.
                let dach = |n: &&zimmerei::Netz| matches!(n.stoff, zimmerei::Stoff::Schindel | zimmerei::Stoff::Ziegel | zimmerei::Stoff::Stroh);
                std::cell::RefCell::new(Saum::Kommt(saum_nebenher(r.bau.fern.iter().filter(dach).cloned().map(|n| if kirche { steht(n) } else { n }).collect())))
            },
            scheiben: r.scheiben,
            nah,
            fern,
            schatten,
            dreht: r.dreht.iter().map(|d| (m(&d.0), d.1, d.2)).collect(),
            bau: r.bau,
            hoehen: r.hoehen,
            weg: r.weg.map(|w| m(&w)),
            geruest: r.geruest.map(|w| m(&w)),
        })
    }
    /// Works out the houses of a whole village on all cores, before they are put up one after the other.
    fn vorarbeiten(&mut self, welt: &Welt) {
        let wer: Vec<_> = verschieden(welt, &self.plan).into_iter().filter(|k| !self.formen.contains_key(k) && !self.vorrat.contains_key(k)).collect();
        self.vorrat.extend(landschaft::atem::viele(&wer, |&k| (k, Rohform::neu(k.0, k.1))));
    }
    /// What `vorarbeit` has done meanwhile.
    pub fn bringe(&mut self, v: Vorarbeit) {
        landschaft::atem::warte(|| v.0.is_finished());
        self.vorrat = v.0.join().unwrap_or_default();
    }
    pub fn zeige(&mut self, welt: &Welt, abend: f32, tempo: f32, dt: f32) {
        let kamera = self.wurzel.get_viewport().and_then(|v| v.get_camera_3d());
        let mut neu = false;
        let winter = (0.772..0.97).contains(&welt.jahresgang());
        let da: Vec<u32> = welt.bauten.iter().map(|b| b.id).collect();
        self.alle.retain(|id, h| {
            let bleibt = da.contains(id);
            if !bleibt {
                neu |= h.licht > 0.;
                h.knoten.queue_free();
            }
            bleibt
        });
        let umbau = welt.bauten.iter().any(|b| b.art.burgteil());
        self.plan.frisch(welt);
        // A whole ring of sites comes one by one. What an old wall turns into is put up first, then the old one goes.
        let (alles, anfang) = (self.alle.is_empty(), landschaft::profil::faden());
        if alles {
            self.vorarbeiten(welt);
        }
        let mut mauert = false;
        for b in &welt.bauten {
            let gestalt = self.plan.wehr.1.get(&b.id).copied();
            let eng = self.plan.eng.1.get(&b.id).copied().unwrap_or(0) << 8;
            let stufe = gestalt.map_or(b.stufe as u64 + if b.art == Art::Burg && umbau { UMBAU } else { eng }, |g| g.1);
            let stufe = if b.kirche.is_some() { crate::kirche::schluessel(crate::kirche::modell(b)) } else { stufe };
            let schraeg = self.plan.haenge.1.get(&b.id).map(|h| h ^ eng);
            let stufe = schraeg.unwrap_or(stufe);
            let passt = self.alle.get(&b.id).is_some_and(|h| h.stufe == stufe);
            if !passt && !alles && (mauert && gestalt.is_some() || landschaft::profil::faden() - anfang > 2.5 || landschaft::profil::genug()) {
                continue;
            }
            if !passt {
                let form = match gestalt {
                    Some((g, _)) => {
                        let (roh, mut einsatz) = match self.mauerstueck.take().filter(|m| m.0 == (b.id, stufe)) {
                            Some(m) => m.1,
                            None => {
                                let pfloecke = (b.fortschritt < 0.33 && b.wehr.as_ref().is_some_and(|w| w.steht.is_none())).then(|| g.absteckung().nah);
                                let _p = landschaft::profil::teil("Haus formen");
                                (Rohform::aus(g.baue(), pfloecke), Einsaetze::default())
                            }
                        };
                        let _p = landschaft::profil::teil("Haus Netze");
                        let drei: [&[Rohflaeche]; 3] = [&roh.nah, &roh.fern, &roh.schatten];
                        if alles {
                            einsatz.sofort(&drei, &self.stoffe);
                        }
                        if einsatz.weiter(&drei, &self.stoffe) {
                            Some(self.zusammen(roh, einsatz.netze))
                        } else {
                            // The next stretch waits, or it would push this one out.
                            mauert = true;
                            self.mauerstueck = Some(((b.id, stufe), (roh, einsatz)));
                            None
                        }
                    }
                    None if schraeg.is_some() => Some(self.fertige(Rohform::am_hang(welt, b, (eng >> 8) as u32))),
                    None => self.form(b.art, if matches!(b.art, Art::Burg | Art::Stadtkirche) { stufe } else { b.saat % 8 + eng }, alles),
                };
                let Some(f) = form else { continue };
                landschaft::atem::atme();
                let _p = landschaft::profil::teil("Haus aufstellen");
                if let Some(mut h) = self.alle.remove(&b.id) {
                    h.knoten.queue_free();
                }
                let vorher = b.wehr.as_ref().and_then(|w| w.steht).map(|s| self.fertige(Rohform::aus(crate::wehr::gestalt(welt, b, s).baue(), None)));
                // The new walls rise where the castle stands, not in the masons' yard.
                let wo = if b.art.burgteil() { &welt.bauten[0] } else { b };
                let l = lage(wo.ort, if b.wehr.is_some() { crate::wehr::fuss(welt, b) } else { boden(welt, wo.art, wo.ort, wo.dreh) }, wo.dreh);
                let mut k = Node3D::new_alloc();
                k.set_transform(l);
                let mut teile = vec![];
                for (mesh, von, bis, wurf) in [(&f.nah, 0., FERN, Wurf::OFF), (&f.fern, FERN, 0., Wurf::OFF), (&f.schatten, 0., 0., Wurf::SHADOWS_ONLY)] {
                    let mut m = MeshInstance3D::new_alloc();
                    m.set_mesh(mesh);
                    m.set_cast_shadows_setting(wurf);
                    sicht(&m, von, bis);
                    if !b.art.burgteil() {
                        m.set_instance_shader_parameter("brand_eigen", &brand(b.an.unwrap_or(b.id)).to_variant());
                    }
                    k.add_child(&m);
                    teile.push(m);
                }
                crate::formen::eine_mitte(&mut teile[..2]);
                crate::schein::dazu(&teile[0], 0.);
                let raeder: Vec<_> = f
                    .dreht
                    .iter()
                    .map(|(mesh, ort, achse)| {
                        let mut m = MeshInstance3D::new_alloc();
                        m.set_mesh(mesh);
                        m.set_position(*ort);
                        sicht(&m, 0., 260.);
                        k.add_child(&m);
                        teile.push(m.clone());
                        (m, *achse)
                    })
                    .collect();
                let mut quellen: Vec<_> =
                    f.bau.lichter.iter().take(if matches!(b.art, Art::Burg | Art::Stadtkirche) { 6 } else { 1 }).map(|&p| Vector3::from_array(p) + Vector3::BACK * 0.62).collect();
                // One source per busy frontage, never one per window.
                if b.art == Art::Taverne {
                    for d in [Vector3::RIGHT, Vector3::LEFT, Vector3::FORWARD, Vector3::BACK] {
                        let fenster = f.scheiben.iter().filter(|s| s.aussen.dot(d) > 0.95);
                        let n = fenster.clone().count();
                        if n > 0 {
                            quellen.push(fenster.fold(Vector3::ZERO, |p, s| p + s.mitte) / n as f32 + d * 1.15);
                        }
                    }
                }
                let lampen = quellen.into_iter().map(|p| crate::formen::lampe(&mut k, p, 6.2, false)).collect();
                let rauch = f.bau.rauch.iter().map(|p| self.schornstein(&mut k, *p)).collect();
                // What makes room is taken down from the top while the new walls start.
                let weg = f.weg.as_ref().map(|mesh| {
                    let mut m = MeshInstance3D::new_alloc();
                    m.set_mesh(mesh);
                    sicht(&m, 0., 260.);
                    k.add_child(&m);
                    m
                });
                let leiter = f.bau.dachdecker.as_ref().filter(|_| !b.fertig()).map(|d| leiter(&mut k, d, &self.stoffe));
                let geruest = f.geruest.as_ref().map(|mesh| {
                    let mut m = MeshInstance3D::new_alloc();
                    m.set_mesh(mesh);
                    m.set_visible(false);
                    sicht(&m, 0., 260.);
                    k.add_child(&m);
                    (m, -1.)
                });
                let kran = (b.kirche.is_some() && !b.fertig()).then(|| crate::kirche::Kran::neu(&mut k, b, &self.stoffe));
                let mut alt = vec![];
                if let Some(v) = vorher {
                    for (mesh, von, bis, wurf) in [(&v.nah, 0., FERN, Wurf::OFF), (&v.fern, FERN, 0., Wurf::OFF), (&v.schatten, 0., 0., Wurf::SHADOWS_ONLY)] {
                        let mut m = MeshInstance3D::new_alloc();
                        m.set_mesh(mesh);
                        m.set_cast_shadows_setting(wurf);
                        sicht(&m, von, bis);
                        k.add_child(&m);
                        alt.push(m);
                    }
                    // The leaves of the old gate do their work to the end.
                    if b.art == Art::Tor {
                        for (mesh, ort, _) in &v.dreht {
                            let mut m = MeshInstance3D::new_alloc();
                            m.set_mesh(mesh);
                            m.set_position(*ort);
                            sicht(&m, 0., 260.);
                            k.add_child(&m);
                            alt.push(m);
                        }
                    }
                }
                self.wurzel.add_child(&k);
                self.alle.insert(
                    b.id,
                    Haus {
                        knoten: k,
                        tueren: HashMap::new(),
                        stiefel: vec![],
                        teile,
                        schnee: None,
                        heizt: false,
                        plan: f,
                        lage: l,
                        saum_offen: true,
                        fortschritt: -1.,
                        licht: -1.,
                        bluete: -1.,
                        lampen,
                        rauch,
                        raeder,
                        schwung: 0.,
                        stufe,
                        weg,
                        leiter,
                        schmuck: None,
                        alt,
                        geruest,
                        kran,
                        auf: 0.,
                        wunde: 0.,
                    },
                );
            }
            if let Some(saum) = self.alle.get(&b.id).filter(|h| h.saum_offen).and_then(|h| self.saum(&h.plan)) {
                let h = self.alle.get_mut(&b.id).unwrap();
                h.saum_offen = false;
                h.schnee = saum.map(|mesh| {
                    let mut m = MeshInstance3D::new_alloc();
                    m.set_mesh(&mesh);
                    m.set_cast_shadows_setting(Wurf::OFF);
                    m.set_visible(false);
                    sicht(&m, 0., 87.);
                    h.knoten.add_child(&m);
                    m
                });
            }
            let h = self.alle.get_mut(&b.id).unwrap();
            // The travelling master leans the ladder against the house again, for as long as he has work up there.
            let meister = welt
                .baumeister
                .da
                .as_ref()
                .is_some_and(|g| g.bau == b.id && g.phase == regeln::meister::Phase::Schmueckt && welt.wer(g.mensch).is_some_and(|m| regeln::abstand(m.ort, b.ort) < 16.));
            if meister && h.leiter.is_none() {
                h.leiter = h.plan.bau.dachdecker.as_ref().map(|d| leiter(&mut h.knoten, d, &self.stoffe));
            }
            if let Some(s) = b.schmuck {
                if h.schmuck.as_ref().is_none_or(|x| x.0 != s.wer) {
                    h.schmuecken(s.wer, &self.stoffe);
                }
                if let Some((_, teile, _)) = h.schmuck.as_mut().filter(|x| x.2 != s.stand).map(|x| {
                    x.2 = s.stand;
                    x
                }) {
                    teile.iter_mut().for_each(|t| t.set_instance_shader_parameter("fortschritt", &s.stand.to_variant()));
                }
            }
            if let Some(l) = &mut h.leiter {
                let an = meister && b.schmuck.is_none_or(|s| s.stand < 1.)
                    || b.dach
                        .as_ref()
                        .is_some_and(|d| (d.von - 0.04..d.bis).contains(&b.fortschritt) || welt.leute.iter().any(|m| Welt::oben(m) && regeln::abstand(m.ort, d.fuss) < 0.5));
                if l.is_visible() != an {
                    l.set_visible(an);
                }
            }
            if let Some(kb) = &b.kirche {
                // Its ground is dug level under it.
                let y = boden(welt, b.art, b.ort, b.dreh);
                if b.stufe == 0 && h.lage.origin.y != y {
                    h.lage.origin.y = y;
                    h.knoten.set_position(h.lage.origin);
                }
                if let Some((g, da)) = h.geruest.as_mut().filter(|g| g.1 != kb.geruest) {
                    *da = kb.geruest;
                    g.set_visible(kb.geruest > 0.);
                    g.set_instance_shader_parameter("fortschritt", &kb.geruest.clamp(0.02, 1.).to_variant());
                }
                if let Some(kran) = &mut h.kran {
                    kran.zeige(&mut h.knoten, b, &self.stoffe, tempo, dt);
                }
            }
            // Older parts of the church stand from the first moment on.
            let steht = if b.wehr.is_some() && b.fertig() {
                crate::wehr::rest(b)
            } else if b.kirche.is_some() {
                b.fortschritt.max(0.001)
            } else {
                b.fortschritt
            };
            if h.fortschritt != steht {
                h.fortschritt = steht;
                // Only once the new stage closes in the old one is taken down.
                let alt = if b.wehr.as_ref().is_some_and(|w| w.schaden > 0.) { crate::wehr::rest(b) } else { ((1. - b.fortschritt) / 0.25).clamp(0.02, 1.) };
                for t in &mut h.alt {
                    t.set_instance_shader_parameter("fortschritt", &alt.to_variant());
                }
                if let Some(m) = &mut h.weg {
                    let rest = 1. - b.fortschritt * 3.;
                    m.set_visible(rest > 0.);
                    m.set_instance_shader_parameter("fortschritt", &rest.clamp(0.02, 1.).to_variant());
                }
                for t in &mut h.teile {
                    t.set_instance_shader_parameter("fortschritt", &steht.to_variant());
                    // Without its roof one sees the rafters, see `rohnetz_haus`.
                    t.set_lod_bias(if steht < 1. { 1e4 } else { 1. });
                }
                if h.licht > 0. {
                    crate::schein::neu(&h.teile[0]);
                }
            }
            let bewohnt = match b.art {
                Art::Wohnhaus => welt.haushalte.iter().any(|x| x.haus == Some(b.id)),
                Art::Burg | Art::Taverne | Art::Gaestehaus | Art::Marktplatz | Art::Stadtkirche => true,
                _ if b.art.wehr() => b.haelt(),
                _ => welt.haende(b.id) > 0,
            };
            // Lights go out when people sleep; a lantern at the castle stays.
            let stunde = welt.stunde();
            let ruhe = ((stunde - 21.3).max(5.3 - stunde) / 1.6).clamp(0., 1.);
            let wach = match b.art {
                Art::Burg | Art::Taverne | Art::Tor | Art::Marktplatz => 1.,
                Art::Mauer | Art::Eckturm => 0.8,
                // A lamp for whoever comes late.
                Art::Gaestehaus => 0.6,
                // The light at the altar never goes out.
                Art::Stadtkirche => 0.55,
                // Somebody is at work in there.
                Art::Backstube | Art::Schmiede if b.ruhe < 20. => 1.,
                Art::Wohnhaus => 0.23 + 0.32 * (b.saat % 5) as f32 / 4.,
                _ => 0.16,
            };
            let licht = if bewohnt && (b.fertig() || b.nutzt()) { abend * (1. - ruhe * (1. - wach)) } else { 0. };
            if b.art == Art::Gaestehaus {
                crate::tuer::stiefel(welt, h, &self.stoffe);
            }
            if (licht - h.licht).abs() > 0.02 || (licht == 0. && h.licht != 0.) {
                neu |= licht > 0. || h.licht > 0.;
                h.licht = licht;
                for t in &mut h.teile {
                    t.set_instance_shader_parameter("licht", &licht.to_variant());
                }
                crate::schein::neu(&h.teile[0]);
                for l in &mut h.lampen {
                    l.set_visible(licht > 0.03);
                    l.set_param(light_3d::Param::ENERGY, 4.25 * licht);
                }
            }
            let bluete = crate::spuren::bluete(welt, b);
            if (bluete - h.bluete).abs() > 0.05 {
                h.bluete = bluete;
                // Near shape, far shape and shadow.
                for t in h.teile.iter_mut().take(3) {
                    t.set_instance_shader_parameter("bluete", &bluete.to_variant());
                }
            }
            // Sails and wheels gather way slowly and run down slowly.
            if b.wehr.is_some() {
                if b.art == Art::Mauer && !h.raeder.is_empty() {
                    let nah = welt.leute.iter().any(|m| m.drin.is_none() && (m.ort[0] - b.ort[0]).abs() < 1.7 && (m.ort[1] - b.ort[1]).abs() < 1.7);
                    h.auf += ((nah as u8 as f32) - h.auf).clamp(-dt * tempo, 1.6 * dt * tempo);
                }
                if b.art == Art::Tor {
                    let s = b.wehr.as_ref().map_or(0., |w| w.schaden);
                    // Under the ram it shakes with every blow and calms down in between.
                    h.auf = match self.rammstoss {
                        Some((tor, seit)) if tor == b.id => (-3. * seit).exp(),
                        _ if s > h.wunde + 0.001 => 1.,
                        _ => (h.auf - 1.7 * dt * tempo).max(0.),
                    };
                    h.wunde = s;
                }
                let n = h.alt.len();
                let alte = h.alt.iter_mut().skip(3).enumerate().map(|(k, m)| (k, m));
                for (k, m) in alte.filter(|_| n > 3) {
                    let ort = Vector3::new(if k == 0 { -1.35 } else { 1.35 }, m.get_position().y.min(0.6), m.get_position().z);
                    m.set_transform(crate::wehr::fluegel(b, k, ort, 0.));
                }
                for (k, ((m, _), (_, ort, _))) in h.raeder.iter_mut().zip(&h.plan.dreht).enumerate() {
                    let t = crate::wehr::fluegel(b, k, *ort, h.auf);
                    if m.get_transform() != t {
                        m.set_transform(t);
                    }
                }
            } else if b.art == Art::Weide && !h.raeder.is_empty() {
                // Shut, or the sheep would be gone. It swings in before whoever comes.
                let tor = b.welt([0., b.art.plan().mass[1] / 2.]);
                let nah = welt.leute.iter().any(|m| m.drin.is_none() && regeln::abstand(m.ort, tor) < 2.4);
                h.auf += ((nah as u8 as f32) - h.auf).clamp(-0.8 * dt * tempo, 1.4 * dt * tempo);
                let t = h.auf * h.auf * (3. - 2. * h.auf);
                for ((m, _), s) in h.raeder.iter_mut().zip([1., -1.]) {
                    m.set_rotation(Vector3::new(0., s * 1.5 * t, 0.));
                }
            } else if b.kirche.is_some() {
                // Rung up slowly, and they swing out by themselves.
                let soll = welt.laeutet() as u8 as f32;
                h.schwung += (soll - h.schwung) * (dt * tempo * if soll > 0. { 0.8 } else { 0.35 }).min(1.);
                if h.schwung > 0.004 {
                    h.auf = (h.auf + dt * tempo) % 1000.;
                    for (nr, (m, _)) in h.raeder.iter_mut().enumerate() {
                        m.set_rotation(Vector3::new(crate::kirche::glocke(nr, h.schwung, h.auf), 0., 0.));
                    }
                }
            } else if !h.raeder.is_empty() {
                let soll = if b.fertig() && b.ruhe < 20. { 0.75 } else { 0.05 * (b.fortschritt >= 1.) as u8 as f32 };
                h.schwung += (soll - h.schwung) * (dt * 0.35).min(1.);
                for (m, achse) in &mut h.raeder {
                    m.rotate_object_local(*achse, h.schwung * dt * tempo);
                }
            }
            let qualmt = b.fertig()
                && match b.art {
                    Art::Wohnhaus => welt.hat_rauch(b.id) && (welt.jahreszeit() != 1 || (17. ..21.).contains(&welt.stunde())),
                    Art::Burg => true,
                    _ => b.ruhe < 20.,
                };
            if let Some(s) = &mut h.schnee {
                // No eaves, no icicles: a broken gate has lost its roof.
                let zeigen = winter && (b.fertig() || b.nutzt()) && (b.wehr.is_none() || h.fortschritt > 0.9);
                if s.is_visible() != zeigen {
                    s.set_visible(zeigen);
                }
            }
            if h.heizt != qualmt
                && let Some(&[x, _, z]) = h.plan.bau.rauch.first()
            {
                h.heizt = qualmt;
                let kamin = Vector3::new(x, if qualmt { 1. } else { 0. }, z);
                for t in h.teile.iter_mut().take(2) {
                    t.set_instance_shader_parameter("kamin", &kamin.to_variant());
                }
            }
            // Whoever counts the logs has a thin thread over the roof, whoever stuffs the oven a fat one.
            let (dicht, dick) = match welt.stuben() {
                _ if b.art != Art::Wohnhaus => (1., 1.),
                s if s < 1. => (0.35, 0.8),
                s => (1., if s > 1. { 1.4 } else { 1. }),
            };
            for r in &mut h.rauch {
                let qualmt = qualmt
                    && kamera.as_ref().is_some_and(|k| {
                        let p = r.get_global_position();
                        p.distance_squared_to(k.get_global_position()) < 150. * 150. && (k.is_position_in_frustum(p) || k.is_position_in_frustum(p + Vector3::UP * 4.))
                    });
                if r.is_emitting() != qualmt {
                    r.set_emitting(qualmt);
                }
                if qualmt && r.get_amount_ratio() != dicht || r.get_scale().x != dick {
                    r.set_amount_ratio(dicht);
                    r.set_scale(Vector3::ONE * dick);
                }
            }
        }
        self.maler.1 |= neu;
        if let Some(karte) = self.maler.0.as_ref().and_then(|m| m.try_recv().ok()) {
            self.maler.0 = None;
            let n = self.karte.get_width();
            self.karte.update(&Image::create_from_data(n, n, false, image::Format::R8, &PackedByteArray::from(&karte[..])).unwrap());
        }
        if self.maler.1 && self.maler.0.is_none() {
            // Painted beside the game: at dusk it changes from picture to picture.
            self.maler.1 = false;
            let fenster: Vec<_> =
                self.alle.values().filter(|h| h.licht > 0.).flat_map(|h| h.plan.scheiben.iter().map(|s| (h.lage * s.mitte, h.lage.basis * s.aussen, h.licht))).collect();
            let n = self.karte.get_width() as usize;
            let (hin, her) = std::sync::mpsc::channel();
            self.maler.0 = Some(her);
            std::thread::spawn(move || hin.send(lichtkarte(&fenster, n)));
        }
        self.takt -= dt;
        if self.takt <= 0. {
            self.takt = 0.2;
            let _p = landschaft::profil::teil("Haus Waren");
            self.waren.zeige(welt, &self.alle, &self.gestapelt);
            self.hausrat.zeige(welt, &self.alle, &mut self.wurzel);
        }
    }
    /// Nothing is being built beside the game any more.
    pub fn ruht(&self, schnee: bool) -> bool {
        self.werkstatt.is_empty()
            && self.halb.is_empty()
            && self.maler.0.is_none()
            && !self.maler.1
            && (!schnee || self.alle.values().all(|h| matches!(&*h.plan.saum.borrow(), Saum::Da(_))))
    }
    /// What it still waits for, when a picture will not come.
    #[cfg(werkzeug)]
    pub fn unruhe(&self) -> String {
        format!("Werkstatt {}, halb {}, Maler {} {}", self.werkstatt.len(), self.halb.len(), self.maler.0.is_some(), self.maler.1)
    }
    pub fn schornstein(&self, k: &mut Gd<Node3D>, p: [f32; 3]) -> Gd<GpuParticles3D> {
        self.rauch(k, p, false)
    }
    /// What rises from a kettle in the cold: gone before it is above the roof.
    pub fn dampf(&self, k: &mut Gd<Node3D>, p: [f32; 3]) -> Gd<GpuParticles3D> {
        let mut r = self.rauch(k, p, false);
        r.set_amount(26);
        r.set_lifetime(2.4);
        r.set_scale(Vector3::new(0.42, 0.55, 0.42));
        if let Some(mut q) = r.get_draw_pass_mesh(0) {
            q.surface_set_material(0, &self.dampfstoff);
        }
        sicht(&r, 0., 60.);
        r
    }
    /// Smoke over a fire of robbers: green wood, a column high above the trees that gives them away, by the moon as well.
    pub fn rauchsaeule(&self, k: &mut Gd<Node3D>, p: [f32; 3]) -> Gd<GpuParticles3D> {
        self.rauch(k, p, true)
    }
    fn rauch(&self, k: &mut Gd<Node3D>, p: [f32; 3], saeule: bool) -> Gd<GpuParticles3D> {
        let mut r = GpuParticles3D::new_alloc();
        r.set_amount(if saeule { 104 } else { 52 });
        r.set_use_fixed_seed(true);
        r.set_seed(p[0].to_bits() ^ p[2].to_bits());
        let (weit, hoch, leben) = if saeule { (24., 38., 15.) } else { (10., 11., 6.5) };
        r.set_visibility_aabb(Aabb::new(Vector3::new(-weit, -1., -weit), Vector3::new(2. * weit, hoch + 1., 2. * weit)));
        r.set_lifetime(leben);
        r.set_pre_process_time(if saeule { 14. } else { 3.2 });
        let mut m = ParticleProcessMaterial::new_gd();
        m.set_direction(Vector3::UP);
        m.set_spread(if saeule { 4. } else { 7. });
        m.set_param_min(particle_process_material::Parameter::INITIAL_LINEAR_VELOCITY, if saeule { 1.64 } else { 0.82 });
        m.set_param_max(particle_process_material::Parameter::INITIAL_LINEAR_VELOCITY, if saeule { 1.78 } else { 0.93 });
        m.set_gravity(if saeule { Vector3::new(0.03, 0., 0.02) } else { Vector3::new(0.16, 0.03, 0.09) });
        m.set_param_min(particle_process_material::Parameter::ANGLE, -180.);
        m.set_param_max(particle_process_material::Parameter::ANGLE, 180.);
        m.set_param_min(particle_process_material::Parameter::SCALE, 1.);
        m.set_param_max(particle_process_material::Parameter::SCALE, 1.75);
        let mut wuchs = Curve::new_gd();
        wuchs.add_point(Vector2::new(0., if saeule { 0.11 } else { 0.18 }));
        wuchs.add_point(Vector2::new(1., 1.));
        let mut wt = CurveTexture::new_gd();
        wt.set_curve(&wuchs);
        m.set_param_texture(particle_process_material::Parameter::SCALE, &wt);
        let mut lauf = Gradient::new_gd();
        lauf.set_color(0, Color::from_rgba(0.62, 0.6, 0.6, 0.));
        lauf.set_color(1, Color::from_rgba(0.8, 0.82, 0.86, 0.));
        lauf.add_point(0.12, Color::from_rgba(0.6, 0.59, 0.6, 0.42));
        lauf.add_point(0.55, Color::from_rgba(0.75, 0.76, 0.8, 0.22));
        let mut gt = GradientTexture1D::new_gd();
        gt.set_gradient(&lauf);
        m.set_color_ramp(&gt);
        r.set_process_material(&m);
        let mut q = QuadMesh::new_gd();
        q.set_size(Vector2::ONE * if saeule { 5.6 } else { 2.3 });
        q.set_material(if saeule { &self.saeulenstoff } else { &self.rauchstoff });
        r.set_draw_pass_mesh(0, &q);
        r.set_position(Vector3::new(p[0], p[1], p[2]));
        r.set_emitting(false);
        r.set_cast_shadows_setting(Wurf::OFF);
        sicht(&r, 0., if saeule { 320. } else { 150. });
        k.add_child(&r);
        r
    }
    /// Black round this spot of the roof, so far.
    pub fn russ(&mut self, id: u32, mitte: Vector3, weit: f32) {
        let Some(h) = self.alle.get_mut(&id) else { return };
        for t in &mut h.teile {
            t.set_instance_shader_parameter("russ", &Vector4::new(mitte.x, mitte.y, mitte.z, weit).to_variant());
        }
    }
    /// The house in the hand, or nothing.
    pub fn halte(&mut self, welt: &Welt, was: Option<(Art, [f32; 2], f32, bool)>) {
        let Some((art, ort, dreh, gut)) = was else {
            if let Some((_, mut k, _)) = self.vorschau.take() {
                k.queue_free();
            }
            // A shape asked for and put away again before it was ready still gets finished, for the next time.
            if let Some(a) = self.werkstatt.keys().chain(self.halb.keys()).find(|k| k.1 == vorbild(k.0) && k.0 != Art::Burg).map(|k| k.0) {
                self.form(a, vorbild(a), false);
            }
            return;
        };
        if self.vorschau.as_ref().is_none_or(|v| v.0 != art) {
            self.halte(welt, None);
            let Some(f) = self.form(art, vorbild(art), false) else { return };
            let mut m = ShaderMaterial::new_gd();
            m.set_shader(&load::<Shader>("res://shader/vorschau.gdshader"));
            let mut k = MeshInstance3D::new_alloc();
            k.set_mesh(&f.nah);
            k.set_material_override(&m);
            k.set_cast_shadows_setting(Wurf::OFF);
            self.wurzel.add_child(&k);
            self.vorschau = Some((art, k, m));
        }
        let (_, k, m) = self.vorschau.as_mut().unwrap();
        let null = boden(welt, art, ort, dreh);
        k.set_transform(lage(ort, null, dreh));
        // Its fence already goes up and down with the ground.
        let mass = if matches!(art, Art::Acker | Art::Weide) { art.plan().mass } else { [0.; 2] };
        if mass[0] > 0. {
            let (s, c) = dreh.sin_cos();
            let hoch = |i: usize| {
                let (x, z) = (mass[0] * ((i % 9) as f32 / 8. - 0.5), mass[1] * ((i / 9) as f32 / 8. - 0.5));
                welt.land.y([ort[0] + x * c + z * s, ort[1] - x * s + z * c]) - null
            };
            m.set_shader_parameter("hoehe", &PackedFloat32Array::from_iter((0..81).map(hoch)).to_variant());
        }
        m.set_shader_parameter("mass", &Vector2::new(mass[0], mass[1]).to_variant());
        let c = if gut { Color::from_rgba(0.55, 0.85, 0.42, 0.5) } else { Color::from_rgba(0.9, 0.25, 0.16, 0.5) };
        m.set_shader_parameter("farbe", &c.to_variant());
    }
}
/// Which of its shapes a house has in the hand: the church the finished one.
fn vorbild(art: Art) -> u64 {
    if art == Art::Stadtkirche { regeln::kirche::TEILE as u64 } else { 1 }
}
/// Only what is there from the beginning: no snow along eaves that are still to come.
fn steht(mut n: zimmerei::Netz) -> zimmerei::Netz {
    n.index = n.index.chunks_exact(3).filter(|d| n.folge[d[0] as usize] <= zimmerei::FERTIG).flatten().copied().collect();
    n
}
/// The castle in between two stages.
const UMBAU: u64 = 10;
/// The triangles of a shape that another one has too, or has not.
fn schnitt(alt: &[zimmerei::Netz], neu: Vec<zimmerei::Netz>, gemeinsam: bool) -> Vec<zimmerei::Netz> {
    let ecken = |n: &zimmerei::Netz, d: &[u32]| {
        let mut e: Vec<[i32; 3]> = d.iter().map(|&i| n.ort[i as usize].map(|x| (x * 50.).round() as i32)).collect();
        e.sort();
        (n.stoff as u8, e)
    };
    let da: std::collections::HashSet<_> = alt.iter().flat_map(|n| n.index.chunks_exact(3).map(move |d| ecken(n, d))).collect();
    neu.into_iter()
        .map(|mut n| {
            n.index = n.index.chunks_exact(3).filter(|d| da.contains(&ecken(&n, d)) == gemeinsam).flatten().copied().collect();
            n
        })
        .collect()
}
/// A soft puff.
/// What the kiln and the years made of the roof: brick, orange, ox blood, straw brown, crimson, moss.
fn brand(id: u32) -> Vector3 {
    const TON: [[f32; 3]; 7] = [[1., 1., 1.], [1.22, 1.75, 1.25], [0.72, 0.74, 0.95], [1.08, 1.32, 1.], [0.86, 1.72, 1.65], [1.2, 0.84, 0.72], [0.74, 1.32, 1.3]];
    let los = id.wrapping_mul(2654435761) >> 16;
    let hell = 1.02 + (los >> 3 & 15) as f32 * 0.01;
    // Every third number is next door, so neighbours differ.
    Vector3::from_array(TON[(id as usize * 3 + (los & 1) as usize) % TON.len()]) * hell
}
/// Clouds that repeat after one, from 0 to 1.
fn schlieren(x: f32, y: f32) -> f32 {
    let wuerfel = |i: i32, j: i32, n: i32| {
        let h = (i.rem_euclid(n) as u32).wrapping_mul(0x9e37_79b1) ^ (j.rem_euclid(n) as u32).wrapping_mul(0x85eb_ca77) ^ (n as u32).wrapping_mul(0xc2b2_ae3d);
        let h = (h ^ h >> 15).wrapping_mul(0x2c1b_3c6d);
        ((h ^ h >> 13) & 0xffff) as f32 / 65535.
    };
    let mut summe = 0.;
    for (n, k) in [(4, 0.5), (8, 0.27), (16, 0.15), (32, 0.08)] {
        let (u, v) = (x * n as f32, y * n as f32);
        let (i, j) = (u.floor(), v.floor());
        let [a, b] = [u - i, v - j].map(|t| t * t * (3. - 2. * t));
        let w = |di, dj| wuerfel(i as i32 + di, j as i32 + dj, n);
        summe += k * ((w(0, 0) * (1. - a) + w(1, 0) * a) * (1. - b) + (w(0, 1) * (1. - a) + w(1, 1) * a) * b);
    }
    ((summe - 0.5) * 1.55 + 0.5).clamp(0., 1.)
}
/// What smoke, steam and flour are torn apart with.
pub fn rausch() -> Gd<ImageTexture> {
    let n = 128;
    let mut d = PackedByteArray::new();
    d.resize(n * n);
    for (i, p) in d.as_mut_slice().iter_mut().enumerate() {
        *p = (255. * schlieren((i % n) as f32 / n as f32, (i / n) as f32 / n as f32)) as u8;
    }
    let mut b = Image::create_from_data(n as i32, n as i32, false, image::Format::L8, &d).unwrap();
    b.generate_mipmaps();
    ImageTexture::create_from_image(&b).unwrap()
}
pub fn wolke() -> Gd<ImageTexture> {
    let n = 64;
    let mut d = PackedByteArray::new();
    d.resize(n * n * 4);
    for (i, p) in d.as_mut_slice().chunks_exact_mut(4).enumerate() {
        let (x, y) = ((i % n) as f32 / 31.5 - 1., (i / n) as f32 / 31.5 - 1.);
        // Torn at the rim and thin in places: a puff, not a ball.
        let grob = schlieren(x * 0.22 + 0.3, y * 0.22 + 0.6);
        let fein = schlieren(x * 0.5 + 0.1 + 0.3 * grob, y * 0.5);
        let a = (1.25 - 1.1 * x.hypot(y) - 1.1 * (grob - 0.5)).clamp(0., 1.) * (1. - x.hypot(y).powi(6)).max(0.);
        let a = ((a * (0.35 + 1.3 * fein) - 0.12) / 0.88).clamp(0., 1.);
        p.copy_from_slice(&[255, 255, 255, (255. * a * a * (3. - 2. * a)) as u8]);
    }
    let mut b = Image::create_from_data(n as i32, n as i32, false, image::Format::RGBA8, &d).unwrap();
    b.generate_mipmaps();
    ImageTexture::create_from_image(&b).unwrap()
}

/// One draw for each good in a square this wide. Smaller ones held one to four things each and cost more than they hid.
const HAUFENFELD: f32 = 48.;
/// All loads of one good are drawn in one go.
pub struct Waren {
    /// By goods and square of the valley, with the numbers it was last given: what is out of sight is not drawn, and what is far off gets by with fewer corners.
    haufen: HashMap<(usize, i32, i32), (Gd<MultiMeshInstance3D>, Vec<f32>)>,
    wurzel: Gd<Node3D>,
    stand: u64,
    /// What lies in which compartment of each store. It stays there until it is gone.
    faecher: HashMap<u32, Vec<Option<Ware>>>,
}
pub fn warenbild(w: Ware) -> &'static str {
    match w {
        Ware::Stamm => "stamm",
        Ware::Brennholz => "brennholz",
        Ware::Bretter => "brett",
        Ware::Stein => "stein",
        Ware::Korn => "korn",
        Ware::Mehl => "mehl",
        Ware::Brot => "korb_brot",
        Ware::Kohl => "kohl",
        Ware::Fisch => "korb_fisch",
        Ware::Salzfisch => "salzfisch",
        Ware::Bier => "fass",
        Ware::Wolle => "wolle",
        Ware::Eisen => "eisen",
        Ware::Werkzeug => "werkzeug",
        Ware::Waffen => "waffen",
        Ware::Salz => "salz",
        Ware::Tuch => "tuch",
        Ware::Wein => "wein",
        Ware::Kohle => "kohle",
        Ware::Glas => "glaskiste",
    }
}
thread_local!(static GERAETE: std::cell::RefCell<HashMap<String, Gd<Mesh>>> = Default::default());
/// Godot wants everything back before it ends.
pub fn vergiss() {
    GERAETE.with(|g| g.borrow_mut().clear());
}
/// The shapes of tools and goods by name, with a basket for what is missing.
/// More shapes to be carried, made on the spot.
pub fn geraete_dazu(neu: Vec<(&'static str, Gd<ArrayMesh>)>) {
    geraet("korb");
    GERAETE.with(|g| g.borrow_mut().extend(neu.into_iter().map(|(n, m)| (n.to_string(), m.upcast()))));
}
/// All of them or none: whoever breaks off in between begins anew the next time.
fn geraete() -> HashMap<String, Gd<Mesh>> {
    let mut g = HashMap::new();
    let stoff = lade::<ShaderMaterial>("res://stoffe/ding.tres");
    for datei in ["geraete", "waren"] {
        if let Some(s) = crate::formen::szene(datei) {
            let mut wache = crate::formen::Wache::default();
            let k = wache.nimm(s.instantiate_as::<Node>());
            landschaft::atem::atme();
            for m in k.find_children_ex("*").type_("MeshInstance3D").owned(false).done().iter_shared() {
                let m = m.cast::<MeshInstance3D>();
                if let Some(mut x) = m.get_mesh() {
                    // The glow of the forge keeps its own material.
                    if x.surface_get_material(0).is_some_and(|m| m.get_name() == "Ding") {
                        x.surface_set_material(0, stoff.as_ref());
                    }
                    g.insert(m.get_name().to_string(), x);
                }
            }
        }
    }
    g
}
pub fn geraet(name: &str) -> Option<Gd<Mesh>> {
    if GERAETE.with_borrow(|g| g.is_empty()) {
        let neu = geraete();
        GERAETE.set(neu);
    }
    GERAETE.with_borrow(|g| g.get(name).or_else(|| g.get("korb")).cloned())
}
/// The trunk among the goods: its middle in the hand, and half its thickness.
pub const STAMMITTE: Vector3 = Vector3::new(-0.015, -0.118, -0.29);
pub const STAMMDICK: f32 = 0.131;
/// What the rules write down of a trunk, for the shader: 1 and the form of the tree.
pub fn holzart(holz: u8) -> f32 {
    if holz == 0 { 0. } else { ((holz - 1) % 8 + 1) as f32 }
}
/// How much thicker than the usual one it is.
pub fn holzdick(holz: u8) -> f32 {
    if holz == 0 { 1. } else { landschaft::holzdicke((holz - 1) % 8, ((holz - 1) / 8) as usize) / STAMMDICK }
}
impl Waren {
    fn neu(wurzel: &mut Gd<Node3D>) -> Self {
        Self { haufen: HashMap::new(), wurzel: wurzel.clone(), stand: 0, faecher: HashMap::new() }
    }
    fn platte(wurzel: &mut Gd<Node3D>, w: Ware) -> Gd<MultiMeshInstance3D> {
        let mut mm = MultiMesh::new_gd();
        mm.set_transform_format(TransformFormat::TRANSFORM_3D);
        mm.set_use_colors(true);
        mm.set_use_custom_data(true);
        if let Some(m) = geraet(warenbild(w)) {
            mm.set_mesh(&m);
        }
        let mut k = MultiMeshInstance3D::new_alloc();
        k.set_multimesh(&mm);
        sicht(&k, 0., 240.);
        wurzel.add_child(&k);
        k
    }
    fn zeige(&mut self, welt: &Welt, haeuser: &HashMap<u32, Haus>, gestapelt: &std::collections::HashSet<u32>) {
        use std::hash::{Hash, Hasher};
        let mut h = std::hash::DefaultHasher::new();
        // A new road or a neighbour's garden may drive the goods inside.
        welt.land.strassen.len().hash(&mut h);
        for b in &welt.bauten {
            (b.id, b.fertig(), b.lager.0).hash(&mut h);
            if b.ruhe < 60. && b.fertig() {
                [Ware::Korn, Ware::Eisen, Ware::Fisch, Ware::Mehl].map(|w| crate::gewerk::entnommen(welt, b, w)).hash(&mut h);
            }
        }
        // What somebody just picks up is in their hands already.
        let gehoben: Vec<(u32, u16)> = welt
            .leute
            .iter()
            .filter(|m| m.haltung == regeln::Haltung::Heben && m.traegt.is_none())
            .filter_map(|m| {
                if let Some(regeln::leute::Tun::Tu(_, _, regeln::leute::Wirkung::Nimm(regeln::welt::Stelle::Ding(id), _, n))) = m.plan.front() { Some((*id, *n)) } else { None }
            })
            .collect();
        gehoben.hash(&mut h);
        for d in &welt.dinge {
            (d.id, d.menge).hash(&mut h);
        }
        // Beside the fire of those who were here last night.
        let hort: Vec<_> = welt.banden.iter().filter(|b| b.hort.summe() > 0).flat_map(|b| welt.hortlage(b)).collect();
        for (w, o, n) in &hort {
            (*w as u8, o[0].to_bits(), n).hash(&mut h);
        }
        // What lies ready for a lord grows before the castle.
        let auftrag = welt.herren.auftrag.as_ref().and_then(|a| if let regeln::herren::Ziel::Waren(w, _) = a.ziel { Some((a.ort, w, a.gebracht as usize)) } else { None });
        auftrag.map(|a| a.2).hash(&mut h);
        for s in &welt.staende {
            (s.ware as u8, s.platz[0].to_bits()).hash(&mut h);
        }
        let neu = h.finish();
        if neu == self.stand {
            return;
        }
        self.stand = neu;
        let mut orte: Vec<Vec<(Transform3D, bool)>> = vec![vec![]; Ware::ALLE.len()];
        // Trunks that remember their tree: which one, and what it was.
        let mut hoelzer: Vec<(usize, u8)> = vec![];
        for b in &welt.bauten {
            let ab = orte[Ware::Stamm as usize].len();
            hoelzer.extend(b.hoelzer.iter().take(b.lager[Ware::Stamm] as usize).enumerate().map(|(i, h)| (ab + i, *h)));
            let boden = haeuser.get(&b.id).filter(|_| !b.art.burgteil()).map(|x| x.lage).unwrap_or_else(|| lage(b.ort, welt.land.y(b.ort), b.dreh));
            if let Some(h) = haeuser.get(&b.id).filter(|_| b.art == Art::Lager && b.fertig()) {
                let regale: Vec<_> = h.plan.bau.plaetze.iter().map(|p| (p.ort, p.blick)).collect();
                for (w, t) in eingeraeumt(self.faecher.entry(b.id).or_default(), &regale, b.lager.paare()) {
                    orte[w as usize].push((boden * t, false));
                }
                continue;
            }
            let mut stelle = 0;
            let offen = matches!(b.art, Art::Burg | Art::Weg | Art::Weide | Art::Acker | Art::Marktplatz) || !b.fertig();
            for (w, n) in b.lager.paare() {
                if w == Ware::Brennholz && gestapelt.contains(&b.id) && b.fertig() {
                    continue;
                }
                // What is being worked on lies in the tongs or on the table already.
                let mut rest = n.saturating_sub(crate::gewerk::entnommen(welt, b, w)) as usize;
                let mut plaetze: Vec<([f32; 3], f32)> = haeuser
                    .get(&b.id)
                    .filter(|_| b.fertig())
                    .map(|x| {
                        x.plan
                            .bau
                            .plaetze
                            .iter()
                            .filter(|p| passt(p.name, w) || b.art == Art::Schmiede && w == Ware::Waffen && p.name == "werkzeug")
                            .map(|p| (p.ort, p.blick))
                            .collect()
                    })
                    .unwrap_or_default();
                let boden = match welt.stapel(b, w) {
                    Some((o, dreh)) => {
                        plaetze = vec![([0.; 3], 0.)];
                        lage(o, welt.land.y(o), dreh)
                    }
                    // Where nothing may stand before the door it has gone inside.
                    None if b.art == Art::Wohnhaus && b.fertig() => continue,
                    None => boden,
                };
                if plaetze.is_empty() && b.art == Art::Keller && b.fertig() {
                    // It has gone down the stairs, that is what a cellar is for.
                    continue;
                }
                if plaetze.is_empty() {
                    // No shelf of its own: a tidy row beside the door.
                    let m = b.art.plan().mass;
                    let je = if b.reihe() < 0. || b.art == Art::Wohnhaus { 3 } else { 4 };
                    let x = (m[0] / 2. - 0.8 - (stelle % je) as f32 * 1.25) * b.reihe();
                    let mut p = [if b.fertig() { x } else { x + 0.4 * b.reihe() }, 0., m[1] / 2. + 0.75 + (stelle / je) as f32 * 0.9];
                    if b.wehr.is_some() {
                        // On the side of the village.
                        p = [x, 0., -m[1] / 2. - 1.5 - (stelle / 4) as f32 * 0.9];
                    }
                    if b.kirche.is_some() {
                        // The second row lies nearer to the crane, not further out in the grass.
                        p[2] = m[1] / 2. + 0.75 - (stelle / je) as f32 * 1.1;
                    }
                    if b.art == Art::Burg {
                        // Inside the wall, beside the way from the gate.
                        p = [3.4 + (stelle % 4) as f32 * 1.25, 0., 8.2 - (stelle / 4) as f32 * 1.1];
                    }
                    if w == Ware::Stamm && b.wehr.is_none() && b.art != Art::Burg {
                        // Longer than its place: past the corner is room, over the boards is none.
                        p[0] += 0.6 * b.reihe();
                    }
                    plaetze.push((p, 0.));
                    stelle += 1;
                }
                // On the square sheaves and heads of cabbage are for autumn, later the same comes in sacks and barrels.
                let w = match w {
                    Ware::Korn if b.art == Art::Marktplatz && welt.jahreszeit() != 2 => Ware::Mehl,
                    Ware::Kohl if b.art == Art::Marktplatz && welt.jahreszeit() != 2 => Ware::Bier,
                    _ => w,
                };
                let je = haufenhoehe(w);
                for (ort, blick) in plaetze.into_iter().take(8) {
                    if rest == 0 {
                        break;
                    }
                    for i in 0..rest.min(je) {
                        let q = in_reihe(w, i);
                        let dreh = Basis::from_axis_angle(Vector3::UP, blick);
                        let t = Transform3D::new(dreh * q.basis, Vector3::new(ort[0], ort[1], ort[2]) + dreh * q.origin);
                        let mut t = boden * t;
                        // What lies outside lies on the ground, whatever the house stands on.
                        let m = b.art.plan().mass;
                        let innen = ort[0].abs() < m[0] / 2. - 0.05 && ort[2].abs() < m[1] / 2. - 0.05;
                        let y = welt.land.y([t.origin.x, t.origin.z]) + ort[1] + q.origin.y;
                        if !innen && ort[1] < 0.5 {
                            t.origin.y = y;
                            if matches!(w, Ware::Stamm | Ware::Bretter | Ware::Brennholz) {
                                // Long timber lies along the slope, or its lower end would be in the grass and the upper one in the air.
                                let fuss = boden * Vector3::new(ort[0], 0., ort[2]);
                                let laengs = boden.basis * dreh * Vector3::RIGHT;
                                let auf = |r: f32| welt.land.y([fuss.x + r * laengs.x, fuss.z + r * laengs.z]);
                                let (a, b) = (auf(-1.1), auf(1.1));
                                let neigt = Basis::from_axis_angle(Vector3::BACK, ((b - a) / 2.2).atan());
                                let hoch = auf(0.).max((a + b) / 2.) + ort[1];
                                t = Transform3D::new(boden.basis * dreh * neigt, Vector3::new(fuss.x, hoch, fuss.z)) * q;
                            }
                        } else if !b.fertig() || stelle > 0 {
                            t.origin.y = t.origin.y.max(y);
                        }
                        orte[w as usize].push((t, offen || !innen));
                    }
                    rest = rest.saturating_sub(je);
                }
            }
        }
        for d in &welt.dinge {
            let weg: u16 = gehoben.iter().filter(|g| g.0 == d.id).map(|g| g.1).sum();
            for i in 0..(d.menge.saturating_sub(weg) as usize).min(6) {
                let boden = lage(d.ort, welt.land.y(d.ort) + welt.belaghoehe(d.ort), d.dreh);
                if d.hoch > 0. {
                    // Boards on the trestle, as long as the trunk was: two side by side, the third across their middle.
                    let (x, y) = [(-0.09, 0.), (0.09, 0.), (0., 0.1)][i % 3];
                    let b = Basis::from_axis_angle(Vector3::UP, -std::f32::consts::FRAC_PI_2) * Basis::from_scale(Vector3::new(1.5, 0.52, 1.));
                    let mitte = Vector3::new(x, d.hoch + 0.05 + y, 0.);
                    orte[d.ware as usize].push((boden * Transform3D::new(b, mitte - b * Vector3::new(0.18, 0., 0.)), false));
                    continue;
                }
                if d.ware == Ware::Fisch && d.menge == 1 {
                    // Where the hands set it down, not beside it.
                    orte[d.ware as usize].push((boden * Transform3D::new(Basis::from_axis_angle(Vector3::UP, std::f32::consts::PI), Vector3::new(0.18, 0.115, 0.)), true));
                    continue;
                }
                if d.holz > 0 {
                    // It lies where the tree lay, on the slope of the ground.
                    let (s, c) = d.dreh.sin_cos();
                    let y = |r: f32| welt.land.y([d.ort[0] + r * s, d.ort[1] + r * c]);
                    let dick = holzdick(d.holz);
                    let neigt = Basis::from_axis_angle(Vector3::RIGHT, -((y(1.1) - y(-1.1)) / 2.2).atan());
                    let t = Transform3D::new(neigt, Vector3::UP * STAMMDICK * dick)
                        * Transform3D::new(Basis::from_scale(Vector3::new(dick, dick, 1.)), Vector3::ZERO)
                        * Transform3D::new(Basis::IDENTITY, -STAMMITTE);
                    hoelzer.push((orte[d.ware as usize].len(), d.holz));
                    orte[d.ware as usize].push((boden * t, true));
                    continue;
                }
                orte[d.ware as usize].push((boden * in_reihe(d.ware, i), true));
            }
        }
        for (w, o, n) in hort {
            for i in 0..(n as usize).min(6) {
                orte[w as usize].push((lage(o, welt.land.y(o), o[0] * 3.) * in_reihe(w, i), true));
            }
        }
        if let Some((ort, w, n)) = auftrag {
            let dreh = welt.bauten[0].dreh;
            for k in 0..n.div_ceil(6) {
                let x = (k as f32 % 3. - 1.) * if w == Ware::Stamm { 2.7 } else { 1.5 };
                let o = [ort[0] + x * dreh.cos() - (k / 3) as f32 * 1.4 * dreh.sin(), ort[1] - x * dreh.sin() - (k / 3) as f32 * 1.4 * dreh.cos()];
                for i in 0..(n - 6 * k).min(6) {
                    orte[w as usize].push((lage(o, welt.land.y(o), dreh) * in_reihe(w, i), true));
                }
            }
        }
        let mut felder: HashMap<(usize, i32, i32), Vec<(usize, Transform3D, bool)>> = HashMap::new();
        for (w, o) in orte.iter().enumerate() {
            for (i, (t, offen)) in o.iter().enumerate() {
                let [x, z] = [t.origin.x, t.origin.z].map(|v| (v / HAUFENFELD).floor() as i32);
                felder.entry((w, x, z)).or_default().push((i, *t, *offen));
            }
        }
        self.haufen.retain(|k, n| {
            let da = felder.contains_key(k);
            if !da {
                n.0.queue_free();
            }
            da
        });
        for (k, o) in &felder {
            let w = k.0;
            let mut zahlen = Vec::with_capacity(o.len() * 20);
            for (i, t, offen) in o {
                // No two alike: a little lighter, darker, warmer, by where they lie.
                let los = |k: f32| ((t.origin.x * 12.9898 + t.origin.z * 78.233 + t.origin.y * 37.7 + k).sin() * 43758.547).rem_euclid(1.);
                let (hell, warm) = (0.86 + 0.2 * los(0.), 0.05 * los(1.7) - 0.025);
                let baum = if w == Ware::Stamm as usize { hoelzer.iter().find(|h| h.0 == *i).map_or(0, |h| h.1) } else { 0 };
                let [a, b, c] = t.basis.rows;
                zahlen.extend([a.x, a.y, a.z, t.origin.x, b.x, b.y, b.z, t.origin.y, c.x, c.y, c.z, t.origin.z]);
                zahlen.extend([hell * (1. + warm), hell, hell * (1. - warm), 1.]);
                // Rain and snow only where the sky is free.
                zahlen.extend([f32::from(*offen), f32::from(!*offen), holzart(baum), 0.]);
            }
            let (knoten, alt) = self.haufen.entry(*k).or_insert_with(|| (Self::platte(&mut self.wurzel, Ware::ALLE[w]), vec![]));
            if *alt == zahlen {
                continue;
            }
            let Some(mut mm) = knoten.get_multimesh() else { continue };
            if alt.len() != zahlen.len() {
                mm.set_instance_count(o.len() as i32);
            }
            mm.set_buffer(&PackedFloat32Array::from(&zahlen[..]));
            *alt = zahlen;
        }
    }
}
/// The shelves of a store, five bays on either side with three boards, each with room along its outer and its inner edge.
/// Everything has its bay; the outer edge fills first, where one sees it. Trunks lie in the aisle.
fn eingeraeumt(faecher: &mut Vec<Option<Ware>>, regale: &[([f32; 3], f32)], waren: impl Iterator<Item = (Ware, u16)>) -> Vec<(Ware, Transform3D)> {
    let (waren, mut aus): (Vec<_>, Vec<_>) = (waren.collect(), vec![]);
    faecher.resize(regale.len() * 2, None);
    for f in faecher.iter_mut() {
        f.take_if(|w| !waren.iter().any(|x| x.0 == *w && x.1 > 0));
    }
    let wert = |w: Ware, k: usize| {
        let (feld, brett, seite, innen) = (k / 6 % 5, k / 2 % 3, k / 30, k % 2);
        let heim = match w {
            Ware::Brennholz => 1,
            Ware::Bretter => 2,
            Ware::Fisch | Ware::Mehl | Ware::Brot => 3,
            Ware::Kohl | Ware::Salzfisch => 4,
            _ => 0,
        };
        innen * 16 + feld.abs_diff(heim) * 8 + [2, 0, 4][brett] + (seite + w as usize) % 2
    };
    for (w, n) in waren.into_iter().filter(|w| w.1 > 0) {
        if w == Ware::Stamm {
            // Heaps of four, three, two and one, lengthwise one behind the other.
            for i in 0..(n as usize).min(30) {
                let (h, j) = (i / 10, i % 10);
                let (r, k) = [(0, 0), (0, 1), (0, 2), (0, 3), (1, 0), (1, 1), (1, 2), (2, 0), (2, 1), (3, 0)][j];
                let o = Vector3::new((k as f32 - 1.5 + 0.5 * r as f32) * 0.29, 0.33 + 0.25 * r as f32, 1.6 - 2.5 * h as f32 + 0.1 * los(i));
                aus.push((w, Transform3D::new(Basis::IDENTITY, o)));
            }
            continue;
        }
        let je = fachhoehe(w);
        let mut meine: Vec<usize> = (0..faecher.len()).filter(|&k| faecher[k] == Some(w)).collect();
        let soll = (n as usize).div_ceil(je);
        while meine.len() < soll {
            let Some(k) = (0..faecher.len()).filter(|&k| faecher[k].is_none()).min_by_key(|&k| wert(w, k)) else { break };
            faecher[k] = Some(w);
            meine.push(k);
        }
        meine.sort_by_key(|&k| wert(w, k));
        for k in meine.drain(soll.min(meine.len())..) {
            faecher[k] = None;
        }
        for (i, &k) in (0..n as usize).zip(meine.iter().flat_map(|k| std::iter::repeat_n(k, je))) {
            let (ort, blick) = regale[k / 2];
            let dreh = Basis::from_axis_angle(Vector3::UP, blick);
            let q = im_fach(w, i % je, i);
            let rand = Vector3::new(0., 0., if k % 2 == 0 { 0.4 } else { -0.38 });
            aus.push((w, Transform3D::new(dreh * q.basis, Vector3::new(ort[0], ort[1], ort[2]) + dreh * (q.origin + rand))));
        }
    }
    aus
}
/// Something small and always the same for the i-th thing, from -0.5 to 0.5.
fn los(i: usize) -> f32 {
    (i * 37 % 11) as f32 / 11. - 0.5
}
fn fachhoehe(w: Ware) -> usize {
    match w {
        Ware::Stein => 6,
        Ware::Brot | Ware::Kohl | Ware::Fisch | Ware::Werkzeug | Ware::Kohle | Ware::Wolle | Ware::Eisen | Ware::Tuch | Ware::Glas => 3,
        _ => 4,
    }
}
/// The i-th thing on a piece of shelf 1.5 m long and half as deep.
fn im_fach(w: Ware, i: usize, nr: usize) -> Transform3D {
    let (x, y, z) = match w {
        // Shapes made for the hand: their middle is not where they are held.
        Ware::Brennholz => ([-0.53, 0.18][i % 2], [0.12, 0.35][i / 2], 0.05),
        Ware::Bretter => (-0.18, [0.1, 0.1, 0.3, 0.3][i], [0.13, -0.09, 0.11, -0.1][i]),
        Ware::Stein => ([-0.48, 0., 0.48][i % 3], (i / 3) as f32 * 0.24, 0.),
        _ => {
            let je = fachhoehe(w) as f32;
            ((i as f32 - (je - 1.) / 2.) * 1.45 / je, 0., 0.05 * los(nr + 3))
        }
    };
    let schief = match w {
        Ware::Brennholz | Ware::Bretter | Ware::Stein => 0.06 * los(nr),
        _ => nr as f32 * 2.4,
    };
    let dreh = Basis::from_axis_angle(Vector3::UP, schief);
    let griff = if w == Ware::Fisch { dreh * Vector3::new(0.18, -0.115, 0.) } else { Vector3::ZERO };
    Transform3D::new(dreh, Vector3::new(x, y, z) - griff)
}
fn passt(platz: &str, w: Ware) -> bool {
    match w {
        Ware::Bretter => platz == "bretter" || platz == "brett",
        Ware::Brennholz => matches!(platz, "brennholz" | "holz" | "stapel"),
        Ware::Fisch => matches!(platz, "fisch" | "korb"),
        _ => platz == w.name().to_lowercase(),
    }
}
fn haufenhoehe(w: Ware) -> usize {
    match w {
        Ware::Stamm => 6,
        Ware::Brennholz | Ware::Bretter | Ware::Stein => 6,
        _ => 4,
    }
}
/// Where the i-th load of a pile lies: trunks as a pyramid, the rest in layers.
pub fn in_reihe(w: Ware, i: usize) -> Transform3D {
    let schief = match w {
        // Round things stand as they were put down.
        Ware::Korn | Ware::Mehl | Ware::Brot | Ware::Kohl | Ware::Kohle | Ware::Salz | Ware::Salzfisch | Ware::Bier | Ware::Fisch => i as f32 * 2.4 + w as i32 as f32,
        Ware::Stamm | Ware::Bretter | Ware::Brennholz => ((i * 37 % 11) as f32 / 11. - 0.5) * 0.12,
        _ => ((i * 37 % 11) as f32 / 11. - 0.5) * 0.16 + (i % 2) as f32 * std::f32::consts::PI,
    };
    let (x, y, z) = match w {
        Ware::Stamm => {
            let (r, k) = if i < 3 {
                (0, i)
            } else if i < 5 {
                (1, i - 3)
            } else {
                (2, 0)
            };
            // Modelled for the shoulder: along z and held behind its middle. In a pile it lies across, like the boards.
            (-0.29, 0.26 + 0.23 * r as f32, (k as f32 - 1. + 0.5 * r as f32) * 0.28)
        }
        Ware::Bretter => ([-0.2, 0.2][i % 2], 0.06 + 0.13 * (i / 2) as f32, 0.),
        Ware::Brennholz => ([-0.27, 0.27][i % 2], 0.14 + 0.25 * (i / 2) as f32, 0.),
        _ => ([-0.24, 0.24][i % 2], 0.02, [0., 0.45][i / 2 % 2]),
    };
    let dreh = Basis::from_axis_angle(Vector3::UP, if w == Ware::Stamm { schief - std::f32::consts::FRAC_PI_2 } else { schief });
    // The fish basket hangs by its handle, not by its middle.
    let griff = if w == Ware::Fisch { dreh * Vector3::new(0.18, -0.115, 0.) } else { Vector3::ZERO };
    Transform3D::new(dreh, Vector3::new(x, y, z) - griff)
}
