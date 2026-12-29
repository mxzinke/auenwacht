mod pass;
use crate::{
    boden::wildnis,
    form::{FEST, HERBST, KAHL, LAND, WANDEL, WEIT, WEITAB, WEITER, baum, laub, rohr, wurzelfuss},
    gelaende::draussen,
    netz::Netz,
    obst::Obst,
    stoff,
};
use godot::classes::{
    ArrayMesh, Camera3D, MeshInstance3D, MultiMesh, MultiMeshInstance3D, ShaderMaterial, geometry_instance_3d::ShadowCastingSetting as Wurf, multi_mesh::TransformFormat,
};
use godot::prelude::*;
use regeln::{
    Baum, Land, Zufall,
    land::{BISS, HIEB, REISIG, rauschen},
};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// The boughs of a spruce cut down to this height, for the feast. The trunk is the carpenter's.
pub fn festtanne(hoch: f32, breit: f32) -> Gd<ArrayMesh> {
    let wuchs = baum(4, 0, FEST);
    let mut n = wuchs.zweige(breit, hoch / 13., 0., 1.);
    // Grown in the open it is denser than those in the wood: shorter boughs, darker, between the others.
    n.dazu(wuchs.zweige(breit * 0.8, hoch / 13. * 0.97, 0.39, 0.8));
    n.dazu(wuchs.zweige(breit * 0.55, hoch / 13. * 0.95, 0.2, 0.6));
    n.fertig(&stoff("pflanze", &["blatt", "borke", "feld", "streu", "reisig"]))
}

/// The young birch on top of the maypole, with its white stem down to where it is tied on.
pub fn maibirke(hoch: f32, breit: f32) -> Gd<ArrayMesh> {
    let klein = hoch / crate::form::HOCH[2];
    let (wuchs, r) = (baum(2, 0, 3), breit / crate::form::BREIT[2]);
    let mut n = wuchs.zweige(r, klein, 0., 1.15);
    // Fresh out of the wood in May: twice as many leaves, or one sees through it.
    n.dazu(wuchs.zweige(r * 0.8, klein * 0.98, 1.9, 0.95));
    let y = Vector3::UP * hoch;
    rohr(&mut n, &[(y * -0.08, 0.05), (y * 0.3, 0.038), (y * 0.6, 0.022), (y * 0.86, 0.006)], 6, Color::from_rgb(1.35, 1.30, 1.18));
    n.fertig(&stoff("pflanze", &["blatt", "borke", "feld", "streu", "reisig"]))
}

pub struct Wald {
    grund: Gd<Node3D>,
    stoff: Gd<ShaderMaterial>,
    laubschatten: Gd<ShaderMaterial>,
    holz: Vec<Vec<Gd<ArrayMesh>>>,
    /// The wood on the hills around the map: kind and trees.
    berge: Vec<Hang>,
    felder: BTreeMap<(i32, i32), Feld>,
    /// The form each tree was given by its place, so that none changes when others are felled.
    formen: HashMap<[u32; 2], (u8, usize)>,
    stand: Vec<Da>,
    /// Those of them that were felled, they are drawn one by one.
    gefaellt: BTreeSet<usize>,
    /// Which of the far groups is looked over next.
    reihum: usize,
    obst: Obst,
    liegende: HashMap<[u32; 2], Liegender>,
    /// Tree and shadow, and the form and detail they show.
    setzlinge: Vec<([Gd<MeshInstance3D>; 2], (usize, usize))>,
    stumpf: Gd<MultiMesh>,
    schnitte: Vec<(Vector3, f32, f32)>,
    adern: Vec<[f32; 2]>,
}
/// The trees of the wood and behind them those of the gardens, by one number. A wide land has thousands: nobody writes them down anew
/// for every picture.
struct Alle<'a> {
    wald: &'a [Baum],
    obst: Vec<&'a Baum>,
}
impl<'a> Alle<'a> {
    fn len(&self) -> usize {
        self.wald.len() + self.obst.len()
    }
    fn bei(&self, i: usize) -> &'a Baum {
        self.wald.get(i).unwrap_or_else(|| self.obst[i - self.wald.len()])
    }
}
/// What the picture knows of a tree.
#[derive(Clone, Copy, PartialEq)]
struct Da {
    ort: [f32; 2],
    form: u8,
    dreh: f32,
    wuchs: f32,
    sturz: f32,
    gefaellt: Option<f32>,
}
impl Da {
    fn neu(b: &Baum) -> Self {
        Self { ort: b.ort, form: b.form, dreh: b.dreh, wuchs: b.wuchs, sturz: b.sturz, gefaellt: b.gefaellt }
    }
    fn selbst(&self, b: &Baum) -> bool {
        self.ort == b.ort && self.form == b.form
    }
}
/// The trees of one form in a square of 24 metres.
struct Gruppe {
    mitte: Vector3,
    /// Around the feet of its trees.
    kasten: Aabb,
    form: usize,
    nummern: Vec<usize>,
    /// Only laid out where the eye is not far.
    nah: Option<Nah>,
}
struct Nah {
    satz: Gd<MultiMesh>,
    knoten: Gd<MultiMeshInstance3D>,
    schatten: Gd<MultiMesh>,
    wurf: Gd<MultiMeshInstance3D>,
    stufe: usize,
    /// The form that throws its shadow.
    wirft: usize,
}
/// The trees of one form in a square of 96 metres, as they look from far off, and what throws their shadow there.
struct Ferner {
    satz: Gd<MultiMesh>,
    knoten: [Gd<MultiMeshInstance3D>; 2],
    form: usize,
    stufe: usize,
    nummern: Vec<usize>,
}
/// Four squares each way, near in groups that follow the eye, from far off in as few pieces as there are forms.
/// Where it goes from one to the other both look the same.
#[derive(Default)]
struct Feld {
    mitte: Vector3,
    kasten: Aabb,
    gruppen: BTreeMap<(i32, i32, usize), Gruppe>,
    fern: BTreeMap<usize, Ferner>,
    ist_fern: bool,
}
/// Metres to the square of a group, and how many of those make a field.
const GRUPPE: f32 = 24.;
const FELD: i32 = 4;
/// So many metres before a field comes near its groups are laid out, a few in each picture, and so many beyond that they are put away.
const VORAUS: f32 = 45.;
const HINTERHER: f32 = 90.;
impl Gruppe {
    fn weg(&mut self) {
        if let Some(mut n) = self.nah.take() {
            n.knoten.queue_free();
            n.wurf.queue_free();
        }
    }
    /// Unseen until the whole field changes over to them.
    fn auslegen(&mut self, grund: &mut Gd<Node3D>, holz: &[Gd<ArrayMesh>], stand: &[Da], land: &Land, adern: &[[f32; 2]], sichtbar: bool) {
        let (mut satz, mut knoten) = pflanzung(grund, &holz[2], self.mitte, self.nummern.len(), false, 0.);
        let (mut schatten, mut wurf) = pflanzung(grund, &holz[3], self.mitte, self.nummern.len(), true, 0.);
        for (j, &i) in self.nummern.iter().enumerate() {
            let t = lage(&stand[i], land, self.mitte, adern);
            satz.set_instance_transform(j as i32, t);
            schatten.set_instance_transform(j as i32, t);
        }
        knoten.set_visible(sichtbar);
        wurf.set_visible(sichtbar);
        crate::atem::atme();
        self.nah = Some(Nah { satz, knoten, schatten, wurf, stufe: 2, wirft: 3 });
    }
}
impl Ferner {
    fn weg(self) {
        self.knoten.into_iter().for_each(|mut k| k.queue_free());
    }
}

pub fn satz(eltern: &mut Gd<Node3D>, form: &Gd<ArrayMesh>, mitte: Vector3, zahl: usize, schatten: bool, bis: f32) -> Gd<MultiMesh> {
    pflanzung(eltern, form, mitte, zahl, schatten, bis).0
}
pub fn pflanzung(eltern: &mut Gd<Node3D>, form: &Gd<ArrayMesh>, mitte: Vector3, zahl: usize, schatten: bool, bis: f32) -> (Gd<MultiMesh>, Gd<MultiMeshInstance3D>) {
    let mut m = MultiMesh::new_gd();
    m.set_transform_format(TransformFormat::TRANSFORM_3D);
    m.set_mesh(form);
    m.set_instance_count(zahl as i32);
    let mut k = MultiMeshInstance3D::new_alloc();
    k.set_multimesh(&m);
    k.set_position(mitte);
    k.set_visibility_range_end(bis);
    k.set_cast_shadows_setting(if schatten { Wurf::SHADOWS_ONLY } else { Wurf::OFF });
    eltern.add_child(&k);
    (m, k)
}
pub fn ort(land: &Land, p: [f32; 2]) -> Vector3 {
    Vector3::new(p[0], land.y(p), p[1])
}
/// How big a tree stands there: its width and its height against the form it was drawn as.
fn mass(ort: [f32; 2], wuchs: f32, adern: &[[f32; 2]]) -> (f32, f32) {
    // Shallow roots on exposed rock give the same trees narrower crowns.
    let karg = adern.iter().map(|&p| ((regeln::abstand(p, ort) - 2.) / 7.).clamp(0., 1.)).fold(1., f32::min);
    // A planted one starts as the forester's seedling, waist high, and has caught up when it can be felled.
    let jung = ((wuchs - 0.25) / 0.35).clamp(0., 1.);
    let k = (0.16 + 0.84 * wuchs) * (0.27 + 0.73 * jung) * (0.58 + 0.42 * karg);
    (k * (0.54 + 0.46 * karg), k)
}
/// From the ground to the topmost bough.
pub fn baumhoehe(b: &Baum) -> f32 {
    crate::form::HOCH[(b.form as usize).min(crate::form::OBST)] * mass(b.ort, b.wuchs, &[]).1
}
/// What still shows of the last tree there, and how far that has rotted away, 0 to 1.
fn stumpf(b: &Baum) -> Option<(&Baum, f32)> {
    let morsch = |s| (s, ((b.wuchs - 0.27) / (regeln::land::STUMPF_WEG - 0.27)).clamp(0., 1.));
    if b.gefaellt.is_some() { Some((b, 0.)) } else { b.stumpf.as_deref().map(morsch) }
}
fn lage(b: &Da, land: &Land, mitte: Vector3, adern: &[[f32; 2]]) -> Transform3D {
    // The felled ones are drawn one by one.
    if b.gefaellt.is_some() {
        return Transform3D::new(Basis::from_scale(Vector3::splat(0.001)), ort(land, b.ort) - mitte - Vector3::UP);
    }
    let (r, k) = mass(b.ort, b.wuchs, adern);
    let basis = Basis::from_axis_angle(Vector3::UP, b.dreh) * Basis::from_scale(Vector3::new(r, k, r));
    Transform3D::new(basis, ort(land, b.ort) - mitte)
}
/// Where the axe parts it from the stump, in metres of the drawn tree.
const SCHNITT: f32 = crate::form::SCHNITT - 0.01;
/// The slope of the ground a tree falls onto.
fn hang(b: &Baum, land: &Land) -> f32 {
    ((land.y(b.am_stamm(5.)) - land.y(b.ort)) / 5.).clamp(-0.6, 0.6)
}
/// Falls over the stump, jumps off it as the crown strikes, and comes to rest on the ground.
fn sturz(b: &Baum, land: &Land, t: f32, adern: &[[f32; 2]]) -> Transform3D {
    let (r, k) = mass(b.ort, b.wuchs, adern);
    let (s, c) = b.sturz.sin_cos();
    let liegt = std::f32::consts::FRAC_PI_2 - hang(b, land).atan();
    let auf = liegt + 0.04;
    let q = ((t - 1.92) / 0.5).clamp(0., 1.);
    let winkel = if t < 1.92 { auf * (t / 1.92).powf(2.35) } else { liegt + 0.04 * (1. - q) - 0.09 * (q * std::f32::consts::PI).sin() * (1. - q) };
    let fall = Basis::from_axis_angle(Vector3::new(c, 0., -s), winkel);
    let basis = fall * Basis::from_axis_angle(Vector3::UP, b.dreh) * Basis::from_scale(Vector3::new(r, k, r));
    let schnitt = Vector3::UP * SCHNITT * k;
    let grund = ort(land, b.ort);
    // The butt: first on the stump, then in front of it.
    let vorn = b.am_stamm(b.absprung());
    let unten = Vector3::new(vorn[0], land.y(vorn) + holzdicke(b.form, 0), vorn[1]);
    let bogen = Vector3::UP * 0.12 * (q * std::f32::consts::PI).sin();
    let stoss = (grund + schnitt).lerp(unten, q * (2. - q)) + bogen;
    Transform3D::new(basis, stoss - fall * schnitt)
}
/// Half the thickness of the i-th log from this kind of tree, once the axe has been over it.
pub fn holzdicke(form: u8, i: usize) -> f32 {
    [[0.168, 0.136], [0.176, 0.140], [0.145, 0.121], [0.162, 0.134], [0.156, 0.130]][form.min(4) as usize][i.min(1)]
}
/// A tree on its way down, under the axe, or what is left of its boughs.
struct Liegender {
    knoten: Vec<Gd<MeshInstance3D>>,
    form: usize,
    stufe: usize,
    zeit: f32,
    ab: f32,
}
/// How far the boughs are off, from the butt to the top: a piece with each stroke.
fn entastet(b: &Baum) -> f32 {
    let schon = b.muehe() - b.arbeit;
    let (mut von, mut hiebe, mut alle) = (0., 0., 0.);
    for (bis, &n) in b.abschnitte().zip(b.hiebe()) {
        hiebe += (0..n).filter(|&k| schon >= von + BISS + k as f32 * HIEB).count() as f32;
        alle += n as f32;
        von = bis;
    }
    hiebe / alle
}
/// How far the brushwood has rotted, 0 to 1.
fn faul(b: &Baum) -> f32 {
    // Villages from before keep every old stump at the sixtieth second: there it has long been gone.
    if b.arbeit <= -45. && b.gefaellt.is_some_and(|t| t > 900.) { 1. } else { ((-b.arbeit - 20.) / (REISIG - 40.)).clamp(0., 1.) }
}
/// For measuring other places than these: see `baeume` among the orders of a trace.
pub static GRENZEN: std::sync::Mutex<[f32; 4]> = std::sync::Mutex::new([WANDEL[0][1], WANDEL[1][1], WEITAB[1], WEITER[1]]);
/// Which form a tree this far away shows, or a group whose nearest one is. There it looks just like the next.
fn stufe(d: f32) -> usize {
    GRENZEN.lock().unwrap_or_else(|e| e.into_inner()).iter().filter(|&&g| d >= g).count()
}
/// The dead birches of the moor: the forms of the living ones, bare all the year.
const TOT: usize = 18;
/// Which kind of tree a form is of.
fn art(form: usize) -> usize {
    if form >= TOT { 2 } else { form / 3 }
}
/// What a tree wears at this time of the year: 0 leaves alone, 1 nothing, 2 leaves on their twigs, as long as one can see through them.
/// `eigen`, 0 to 1: some are earlier than others. The times are those of `offen` and `welk` in baum.gdshaderinc.
fn zustand(form: usize, jahr: f32, eigen: f32) -> usize {
    match laub(form) {
        _ if form >= TOT => 1,
        true if !(0.010 + eigen * 0.006..0.736 + eigen * 0.012).contains(&jahr) => 1,
        true if !(0.125..0.655).contains(&jahr) => 2,
        _ => 0,
    }
}
/// The mesh for this distance and season, as `form::baum` counts them.
fn netz(stufe: usize, zustand: usize) -> usize {
    match stufe {
        3 => WEIT + zustand,
        4 => LAND + zustand,
        _ => stufe + [0, KAHL, HERBST][zustand],
    }
}
/// The one that throws the shadow: the leaves only once they are half unfolded, until then it is that of the boughs.
fn schattennetz(zustand: usize, jahr: f32) -> usize {
    3 + usize::from(zustand == 1 || zustand == 2 && jahr < 0.055)
}
/// The number of a tree by the place where it stands, as the shader takes it from there: it keeps its colours when it is carried or falls.
fn eigenart(b: &Baum) -> Variant {
    (b.ort[0] * 0.361 + b.ort[1] * 0.713).rem_euclid(1.).to_variant()
}

/// Some trees of one form on the hills. Nobody ever comes near them.
struct Hang {
    satz: Gd<MultiMesh>,
    kasten: Aabb,
    form: usize,
    stufe: usize,
}
/// Beyond the map the wood goes on over the hills, thinner where the rock shows.
fn bergwald(eltern: &mut Gd<Node3D>, land: &Land, holz: &[Vec<Gd<ArrayMesh>>]) -> Vec<Hang> {
    const KACHEL: f32 = 32.;
    let (nadel, ferne) = (land.wesen.nadel, land.wesen.ferne);
    let moor = land.talart() == regeln::tal::Talart::Moor;
    let mut z = Zufall(0x7a11e5);
    let mut gruppen: BTreeMap<(i32, i32, usize), Vec<Transform3D>> = BTreeMap::new();
    let schritt = 4.6;
    let gegend = crate::karte::Gegend::von(land);
    let zahl = ((gegend.n as f32 + 216.) / schritt) as i32;
    for j in 0..zahl {
        for i in 0..zahl {
            let [x, v] = [0, 1].map(|a| gegend.ecke[a] - 108. + [i, j][a] as f32 * schritt + z.zwischen(-1.7, 1.7));
            let d = gegend.jenseits([x, v]) + 2.;
            if d < 0. || z.zahl() > wildnis(x + ferne, v) * 1.15 {
                continue;
            }
            let h = |a: f32, b: f32| draussen(land, x + a, v + b);
            let hoehe = h(0., 0.);
            if (h(1.5, 0.) - h(-1.5, 0.)).hypot(h(0., 1.5) - h(0., -1.5)) / 3. > 0.86 || hoehe < 0.8 || hoehe > 56. {
                continue;
            }
            let dunkel = rauschen((x + ferne) / 34., v / 34., 9) + hoehe * 0.016 + nadel;
            let art = if dunkel > 0.55 { 3 + usize::from(z.zahl() < 0.72) } else { [0, if moor { 2 } else { 0 }, 1, 2][z.unter(4)] };
            let kachel = ((x / KACHEL).floor() as i32, (v / KACHEL).floor() as i32);
            let form = art * 3 + (kachel.0 + kachel.1 + 32).rem_euclid(3) as usize;
            let k = z.zwischen(0.72, 1.12);
            let basis = Basis::from_axis_angle(Vector3::UP, z.zahl() * std::f32::consts::TAU) * Basis::from_scale(Vector3::splat(k));
            gruppen.entry((kachel.0, kachel.1, form)).or_default().push(Transform3D::new(basis, Vector3::new(x, hoehe - 0.1, v)));
        }
    }
    if let Some(p) = land.passausgang() {
        pass::am_pass(land, p, &mut gruppen);
    }
    let mut alle = vec![];
    for ((_, _, form), orte) in gruppen {
        let mitte = orte[0].origin;
        let mut m = satz(eltern, &holz[form][WEIT], mitte, orte.len(), false, 0.);
        for (i, t) in orte.iter().enumerate() {
            m.set_instance_transform(i as i32, Transform3D::new(t.basis, t.origin - mitte));
        }
        crate::atem::atme();
        let kasten = orte.iter().fold(Aabb::new(mitte, Vector3::ZERO), |k, t| k.expand(t.origin));
        alle.push(Hang { satz: m, kasten, form, stufe: WEIT });
    }
    alle
}

/// As many as `form::baum` knows.
const FORMEN_JE: usize = LAND + 3;
/// Keep the finished meshes on the viewport, which outlives the village but goes away with Godot.
/// The next valley has its own light, so give the meshes its materials. No raw vertices survive the upload.
fn baumformen(eltern: &Gd<Node3D>, blatt: &Gd<ShaderMaterial>, laubschatten: &Gd<ShaderMaterial>, schatten: &Gd<ShaderMaterial>) -> Vec<Vec<Gd<ArrayMesh>>> {
    const NAME: &str = "_auenwacht_baumformen";
    // Conifers have no bare forms. The fir of the feast is made separately.
    let stufe = |i: usize, s: usize| if s == FEST || !laub(i) && ((4..8).contains(&s) || s >= HERBST && s != WEIT && s != LAND) { WEIT } else { s };
    let stoff = |s| match s {
        3 => laubschatten,
        4 => schatten,
        _ => blatt,
    };
    let arten: Vec<_> = (0..TOT).flat_map(|i| (0..FORMEN_JE).filter(move |&s| stufe(i, s) == s).map(move |s| (i, s))).collect();
    let fenster = eltern.get_viewport();
    let da = fenster.as_ref().filter(|v| v.has_meta(NAME)).and_then(|v| v.get_meta(NAME).try_to::<Array<Gd<ArrayMesh>>>().ok());
    let netze = if let Some(da) = da.filter(|d| d.len() == arten.len()) {
        for (mut m, &(_, s)) in da.iter_shared().zip(&arten) {
            m.surface_set_material(0, stoff(s));
        }
        da
    } else {
        let roh = crate::atem::viele(&arten, |&(i, s)| baum(i / 3, i % 3, s));
        let netze: Array<Gd<ArrayMesh>> = roh
            .into_iter()
            .zip(&arten)
            .map(|(n, &(_, s))| {
                crate::atem::atme();
                n.fertig(stoff(s))
            })
            .collect();
        if let Some(mut v) = fenster {
            v.set_meta(NAME, &netze.to_variant());
        }
        netze
    };
    let mut nummer = [[0; FORMEN_JE]; TOT];
    for (k, &(i, s)) in arten.iter().enumerate() {
        nummer[i][s] = k;
    }
    (0..TOT).map(|i| (0..FORMEN_JE).map(|s| netze.at(nummer[i][stufe(i, s)])).collect()).collect()
}
impl Wald {
    pub fn neu(eltern: &mut Gd<Node3D>, welt: &regeln::Welt) -> Self {
        let land = &welt.land;
        let grund = Node3D::new_alloc();
        eltern.add_child(&grund);
        let bilder = ["blatt", "borke", "feld", "streu", "reisig"];
        let m = stoff("pflanze", &bilder);
        crate::atem::atme();
        let schatten = ShaderMaterial::new_gd();
        let laubschatten = stoff("schatten", &bilder);
        let mut holz = baumformen(eltern, &m, &laubschatten, &schatten);
        holz.extend_from_within(6..9);
        let mut n = Netz::default();
        wurzelfuss(&mut n, 0.29, 0, Color::from_rgb(0.32, 0.21, 0.13), 0.7, 5, true);
        crate::atem::atme();
        let stamm = n.fertig(&m);
        let (stumpf, _) = pflanzung(eltern, &stamm, Vector3::ZERO, land.baeume.len(), false, 0.);
        let mut stumpf = stumpf;
        stumpf.set_instance_count(0);
        stumpf.set_use_colors(true);
        stumpf.set_use_custom_data(true);
        stumpf.set_instance_count(land.baeume.len() as i32);
        let berge = bergwald(eltern, land, &holz);
        let mut s = Self {
            adern: welt.adern.iter().map(|a| a.ort).collect(),
            grund,
            stoff: m,
            holz,
            berge,
            stumpf,
            schnitte: vec![],
            felder: BTreeMap::new(),
            laubschatten,
            formen: HashMap::new(),
            stand: vec![],
            gefaellt: BTreeSet::new(),
            reihum: 0,
            obst: Obst::default(),
            liegende: HashMap::new(),
            setzlinge: vec![],
        };
        s.obst.zeige(welt, 0.);
        let obst = std::mem::take(&mut s.obst);
        s.gruppiere(land, &land.baeume.iter().chain(obst.baeume()).collect::<Vec<_>>());
        s.obst = obst;
        s
    }
    /// Trees stand in groups by square and form. Only where some have come or gone are they planted anew. Gives the places of those.
    fn gruppiere(&mut self, land: &Land, alle: &[&Baum]) -> Vec<[f32; 2]> {
        let schluessel = |o: [f32; 2]| o.map(f32::to_bits);
        let weit = crate::karte::Gegend::von(land) != crate::karte::Gegend::TAL;
        let feld_von = |o: [f32; 2]| o.map(|v| (v / GRUPPE).floor() as i32);
        let wege = wohin(&self.stand, alle);
        let mut anders = vec![];
        // Which groups lose or gain one.
        let mut gruppen = BTreeMap::<(i32, i32, usize), (bool, Vec<usize>)>::new();
        let mut neue = vec![true; alle.len()];
        for (a, n) in self.stand.iter().zip(&wege) {
            match n {
                Some(n) => neue[*n] = false,
                None => {
                    anders.push(a.ort);
                    if let Some(f) = self.formen.get(&schluessel(a.ort)) {
                        let [x, z] = feld_von(a.ort);
                        gruppen.entry((x, z, f.1)).or_default();
                    }
                }
            }
        }
        for i in (0..alle.len()).filter(|i| neue[*i]) {
            let b = alle[i];
            let [x, z] = feld_von(b.ort);
            anders.push(b.ort);
            let form = self.formen.get(&schluessel(b.ort)).filter(|f| f.0 == b.form).map(|f| f.1).unwrap_or_else(|| {
                // Birch groves along the low shore.
                let birke = (land.wesen.einfahrt.is_some() || land.tal == 0 && b.ort[0] > 18.) && b.form < 2 && land.y(b.ort) < 1.6 && i % 4 != 0;
                let art = if birke { 2 } else { b.form as usize };
                // Two of the three variants to a tile: half the draw calls, and turned as they are nobody sees it.
                let ertrunken = weit && b.form == 2 && land.landstrich(b.ort) == regeln::orte::Landstrich::Moor && rauschen(b.ort[0] * 3.7, b.ort[1] * 3.7, 6154) > 0.54;
                let art = if ertrunken { TOT / 3 } else { art };
                art * 3 + ((x + 2 * z).rem_euclid(3) as usize + if i < land.baeume.len() { i % 2 } else { 0 }) % 3
            });
            self.formen.insert(schluessel(b.ort), (b.form, form));
            gruppen.entry((x, z, form)).or_default().1.push(i);
        }
        // What is on the screen counts, the difference to it follows in `zeige`.
        let mut stand: Vec<Da> = alle.iter().map(|b| Da::neu(b)).collect();
        self.stand.iter().zip(&wege).for_each(|(a, n)| n.iter().for_each(|&n| stand[n] = *a));
        self.stand = stand;
        self.gefaellt = self.stand.iter().enumerate().filter(|(_, b)| b.gefaellt.is_some()).map(|(i, _)| i).collect();
        let nach = |nummern: &mut Vec<usize>| nummern.retain_mut(|n| wege[*n].map(|w| *n = w).is_some());
        for f in self.felder.values_mut() {
            f.gruppen.values_mut().for_each(|g| nach(&mut g.nummern));
            f.fern.values_mut().for_each(|g| nach(&mut g.nummern));
        }
        let mut fern = BTreeMap::<((i32, i32), usize), Vec<usize>>::new();
        for ((x, z, form), (_, dazu)) in gruppen {
            let wo = (x.div_euclid(FELD), z.div_euclid(FELD));
            fern.entry((wo, form)).or_default().extend(&dazu);
            let mitte = |x: i32, z: i32, je: i32| ort(land, [x, z].map(|v| (v * je) as f32 * GRUPPE + je as f32 * GRUPPE / 2.));
            let feld = self.felder.entry(wo).or_insert_with(|| Feld { mitte: mitte(wo.0, wo.1, FELD), ..Default::default() });
            let mut nummern = feld.gruppen.remove(&(x, z, form)).map(|mut g| (g.weg(), g.nummern).1).unwrap_or_default();
            nummern.extend(dazu);
            if nummern.is_empty() {
                continue;
            }
            let mitte = mitte(x, z, 1);
            let kasten = nummern.iter().fold(Aabb::new(ort(land, alle[nummern[0]].ort), Vector3::ZERO), |k, &i| k.expand(ort(land, alle[i].ort)));
            feld.kasten = if feld.gruppen.is_empty() { kasten } else { feld.kasten.merge(kasten) };
            feld.gruppen.insert((x, z, form), Gruppe { mitte, kasten, form, nummern, nah: None });
        }
        for ((wo, form), dazu) in fern {
            let Some(feld) = self.felder.get_mut(&wo) else { continue };
            let mut alt = feld.fern.remove(&form);
            let mut nummern = alt.as_mut().map(|g| std::mem::take(&mut g.nummern)).unwrap_or_default();
            nummern.extend(dazu);
            if let Some(g) = alt {
                g.weg();
            }
            if nummern.is_empty() {
                continue;
            }
            let (mut m, mut knoten) = pflanzung(&mut self.grund, &self.holz[form][WEIT], feld.mitte, nummern.len(), false, 0.);
            nummern.iter().enumerate().for_each(|(j, &i)| m.set_instance_transform(j as i32, lage(&self.stand[i], land, feld.mitte, &self.adern)));
            // The shadow is that of the same few tufts.
            let mut wurf = MultiMeshInstance3D::new_alloc();
            wurf.set_multimesh(&m);
            wurf.set_position(feld.mitte);
            wurf.set_material_override(&self.laubschatten);
            wurf.set_cast_shadows_setting(Wurf::SHADOWS_ONLY);
            self.grund.add_child(&wurf);
            knoten.set_visible(feld.ist_fern);
            wurf.set_visible(feld.ist_fern);
            crate::atem::atme();
            feld.fern.insert(form, Ferner { satz: m, knoten: [knoten, wurf], form, stufe: WEIT, nummern });
        }
        self.stumpf.set_instance_count(self.stand.len() as i32);
        self.stuempfe(land);
        anders
    }
    /// The numbers of the felled ones, first those of the wood, behind them those of the gardens.
    pub fn gefaellt(&self) -> &BTreeSet<usize> {
        &self.gefaellt
    }
    fn form(&self, b: &Baum) -> usize {
        self.formen.get(&b.ort.map(f32::to_bits)).map_or(b.form as usize * 3, |f| f.1)
    }
    /// As thick as the tree that stood on it, and cut where the axe went in.
    fn stumpf_lage(&self, land: &Land, b: &Baum) -> Transform3D {
        let (r, k) = mass(b.ort, b.wuchs, &self.adern);
        let dick = crate::form::staerke(art(self.form(b)), 0, 0.).1 / (0.29 * 1.27);
        Transform3D::new(Basis::from_axis_angle(Vector3::UP, b.dreh) * Basis::from_scale(Vector3::new(r * dick, k, r * dick)), ort(land, b.ort))
    }
    pub fn obst(&self) -> &[(u32, regeln::Ort)] {
        self.obst.grosse()
    }
    pub fn kronen(&self, welt: &regeln::Welt, mitte: [f32; 2], weit: f32) -> Vec<([f32; 2], f32, f32)> {
        let nahe = welt.land.baeume.iter().chain(self.obst.baeume()).filter(|b| b.gefaellt.is_none() && regeln::abstand(b.ort, mitte) < weit);
        nahe.map(|b| {
            let (r, k) = mass(b.ort, b.wuchs, &[]);
            let art = (b.form as usize).min(crate::form::OBST);
            (b.ort, crate::form::BREIT[art] * r, welt.land.y(b.ort) + crate::form::HOCH[art] * k)
        })
        .collect()
    }
    /// The trunk at this height over the ground: its middle and half its thickness.
    pub fn stamm(&self, land: &Land, b: &Baum, hoch: f32) -> (Vector3, f32) {
        let (r, k) = mass(b.ort, b.wuchs, &self.adern);
        let form = self.form(b);
        let (m, dick) = crate::form::staerke(art(form), form % 3, hoch / k);
        (ort(land, b.ort) + (m * Vector3::new(r, k, r)).rotated(Vector3::UP, b.dreh), dick * r)
    }
    fn stuempfe(&mut self, land: &Land) {
        self.schnitte.clear();
        let mut j = 0;
        for (b, morsch) in land.baeume.iter().filter_map(stumpf) {
            let mut t = self.stumpf_lage(land, b);
            // Rotten through it settles into the ground.
            t.origin.y -= (SCHNITT + 0.1) * t.basis.col_b().y * morsch;
            self.stumpf.set_instance_transform(j, t);
            self.schnitte.push((t.origin, 0.37 * t.basis.col_a().length(), SCHNITT * t.basis.col_b().y));
            // The bark of the tree that stood there.
            self.stumpf.set_instance_color(
                j,
                [Color::WHITE, Color::WHITE, Color::from_rgb(4.0, 5.8, 8.6), Color::from_rgb(1.28, 1.2, 1.25), Color::from_rgb(1., 1.05, 1.2)][b.form.min(4) as usize],
            );
            // The cut is bright for some days, then it turns grey. And the black foot of a birch.
            let grau = b.gefaellt.map_or(1., |t| (t / (3. * regeln::TAG)).min(1.));
            self.stumpf.set_instance_custom_data(j, Color::from_rgba(grau, f32::from(b.form == 2), 0., 0.));
            j += 1;
        }
        self.stumpf.set_visible_instance_count(j);
    }
    /// Young trees that somebody has in hand: where each stands or is carried, by its foot, and what it will be.
    pub fn setzlinge(&mut self, jahr: f32, auge: Vector3, junge: &[(Transform3D, Baum)]) {
        while self.setzlinge.len() < junge.len() {
            let [baum, wurf] = [Wurf::OFF, Wurf::SHADOWS_ONLY].map(|wurf| {
                let mut n = MeshInstance3D::new_alloc();
                n.set_cast_shadows_setting(wurf);
                self.grund.add_child(&n);
                n
            });
            self.setzlinge.push(([baum, wurf], (99, 99)));
        }
        for (i, (knoten, was)) in self.setzlinge.iter_mut().enumerate() {
            let da = junge.get(i);
            knoten.iter_mut().for_each(|k| k.set_visible(da.is_some()));
            let Some((t, b)) = da else { continue };
            // Planted it keeps the shape it was carried in.
            let form = self.formen.entry(b.ort.map(f32::to_bits)).or_insert((b.form, b.form as usize * 3)).1;
            let zustand = zustand(form, jahr, 0.5);
            let stufe = netz(stufe(auge.distance_to(t.origin)), zustand);
            if *was != (form, stufe) {
                *was = (form, stufe);
                knoten[0].set_mesh(&self.holz[form][stufe]);
                knoten[1].set_mesh(&self.holz[form][schattennetz(zustand, jahr)]);
                knoten.iter_mut().for_each(|k| k.set_instance_shader_parameter("eigen", &eigenart(b)));
            }
            let (r, k) = mass(b.ort, b.wuchs, &self.adern);
            knoten.iter_mut().for_each(|n| n.set_transform(Transform3D::new(t.basis * Basis::from_scale(Vector3::new(r, k, r)), t.origin)));
        }
    }
    fn liegende_zeigen(&mut self, land: &Land, alle: &Alle, jahr: f32, auge: Vector3, dt: f32) {
        let mut da = std::mem::take(&mut self.liegende);
        for b in self.gefaellt.iter().map(|&i| alle.bei(i)) {
            let Some(zeit) = b.gefaellt.filter(|&t| t < 2.5 || faul(b) < 1.) else { continue };
            let k = b.ort.map(f32::to_bits);
            let Some(&(_, form)) = self.formen.get(&k) else { continue };
            let zustand = zustand(form, jahr, 0.5);
            // Bare it throws its own shadow, the simple form of it knows nothing of falling.
            let kahl = schattennetz(zustand, jahr) == 4;
            let stufe = netz(stufe(auge.distance_to(ort(land, b.ort))), zustand);
            let mut l = da.remove(&k).unwrap_or_else(|| Liegender { knoten: vec![], form, stufe: 99, zeit, ab: entastet(b) });
            if l.stufe != stufe || l.form != form {
                (l.stufe, l.form) = (stufe, form);
                l.knoten.drain(..).for_each(|mut k| k.queue_free());
                for (m, wurf) in [(stufe, if kahl { Wurf::ON } else { Wurf::OFF }), (3, Wurf::SHADOWS_ONLY)].into_iter().take(if kahl { 1 } else { 2 }) {
                    let mut n = MeshInstance3D::new_alloc();
                    n.set_mesh(&self.holz[form][m]);
                    n.set_cast_shadows_setting(wurf);
                    n.set_custom_aabb(Aabb::new(Vector3::new(-9., -9., -9.), Vector3::new(18., 25., 18.)));
                    n.set_instance_shader_parameter("eigen", &eigenart(b));
                    self.grund.add_child(&n);
                    l.knoten.push(n);
                }
            }
            // Fill the gaps between the rule ticks, staying behind their clock.
            l.zeit = if zeit - l.zeit > 0.24 { zeit } else { (l.zeit + dt).clamp((zeit - 0.1).max(0.), zeit) };
            let soll = entastet(b);
            l.ab += (soll - l.ab).clamp(0., dt * 0.55);
            let (_, hoch) = mass(b.ort, b.wuchs, &self.adern);
            // The first stroke bites where the crown begins.
            let h = [9.3, 8.6, 10.2, 12.8, 14.0, 5.1][art(form)];
            let frei = h * (0.24 * (l.ab * 9.).min(1.) + 0.86 * l.ab);
            let t = sturz(b, land, l.zeit, &self.adern);
            let fort = faul(b);
            // Up to the last log it is timber, beyond that only the top.
            let lang = SCHNITT + (b.stamm() as f32 * (regeln::land::LANG + 0.05)) / hoch;
            for k in &mut l.knoten {
                k.set_transform(t);
                k.set_instance_shader_parameter("liegt", &Vector4::new(frei, holzdicke(b.form, 0), fort, hang(b, land)).to_variant());
                // Below zero the logs are goods and lie there as such.
                k.set_instance_shader_parameter("holzlang", &if b.arbeit <= 0. { -lang } else { lang }.to_variant());
            }
            self.liegende.insert(k, l);
        }
        da.into_values().flat_map(|l| l.knoten).for_each(|mut k| k.queue_free());
    }
    pub fn zeige(&mut self, welt: &regeln::Welt, kamera: &Gd<Camera3D>, dt: f32, jahr: f32, licht: &crate::licht::Licht, ebnen: Option<&crate::boden::Aenderung>) -> Vec<[f32; 2]> {
        let land = &welt.land;
        let mut obst = std::mem::take(&mut self.obst);
        obst.zeige(welt, dt);
        let alle = Alle { wald: &land.baeume, obst: obst.baeume().collect() };
        self.stoff.set_shader_parameter("streulicht", &licht.streulicht.to_variant());
        self.stoff.set_shader_parameter("strahl", &licht.strahl.to_variant());
        // Every tree near the eye is looked over in each picture, those further off in turn: nobody sees one of them grow a moment later.
        const REIHUM: usize = 16;
        self.reihum = (self.reihum + 1) % REIHUM;
        let auge = kamera.get_global_position();
        let wechsel = |form: usize| (form * 5 % 9) as f32 / 8.;
        let nah_an = |k: &Aabb| auge.distance_to(auge.clamp(k.position, k.end()));
        let mut dran: Vec<(i32, i32)> = vec![];
        for (nr, (wo, f)) in self.felder.iter().enumerate() {
            if nr % REIHUM == self.reihum || ebnen.is_some() || nah_an(&f.kasten) < 120. {
                dran.push(*wo);
            }
        }
        let gleich = |i: usize| self.stand[i].selbst(alle.bei(i));
        let mut anders = vec![];
        if self.stand.len() != alle.len() || !dran.iter().flat_map(|w| self.felder[w].fern.values()).flat_map(|g| &g.nummern).all(|&i| gleich(i)) {
            anders = self.gruppiere(land, &(0..alle.len()).map(|i| alle.bei(i)).collect::<Vec<_>>());
            dran = self.felder.keys().copied().collect();
        }
        for h in &mut self.berge {
            let stufe = netz(stufe(nah_an(&h.kasten)).max(3), zustand(h.form, jahr, wechsel(h.form)));
            if h.stufe != stufe {
                h.stufe = stufe;
                h.satz.set_mesh(&self.holz[h.form][stufe]);
            }
        }

        let (mut fall, mut wuchs) = (false, false);
        for wo in dran {
            let Some(f) = self.felder.get_mut(&wo) else { continue };
            // What has changed on them, for both ways they are drawn.
            let mut geaendert = BTreeSet::new();
            for &i in f.fern.values().flat_map(|g| &g.nummern) {
                let (b, a) = (alle.bei(i), &mut self.stand[i]);
                let (alt, zeit) = (a.gefaellt.unwrap_or(-1.), b.gefaellt.unwrap_or(-1.));
                if zeit > 0.5 && alt > 0.5 {
                    continue;
                }
                if ebnen.is_some_and(|e| e.hier(b.ort)) || a.wuchs != b.wuchs || alt != zeit || a.dreh != b.dreh || a.sturz != b.sturz {
                    fall |= a.gefaellt.is_some() != b.gefaellt.is_some();
                    wuchs |= a.wuchs != b.wuchs;
                    if a.wuchs != b.wuchs || a.gefaellt.is_some() != b.gefaellt.is_some() {
                        anders.push(b.ort);
                    }
                    *a = Da::neu(b);
                    if b.gefaellt.is_some() {
                        self.gefaellt.insert(i)
                    } else {
                        self.gefaellt.remove(&i)
                    };
                    geaendert.insert(i);
                }
            }
            if geaendert.is_empty() {
                continue;
            }
            for g in f.gruppen.values_mut() {
                for (j, i) in g.nummern.iter().enumerate().filter(|(_, i)| geaendert.contains(i)) {
                    g.kasten = g.kasten.expand(ort(land, self.stand[*i].ort));
                    let t = lage(&self.stand[*i], land, g.mitte, &self.adern);
                    if let Some(n) = &mut g.nah {
                        n.satz.set_instance_transform(j as i32, t);
                        n.schatten.set_instance_transform(j as i32, t);
                    }
                }
                f.kasten = f.kasten.merge(g.kasten);
            }
            for g in f.fern.values_mut() {
                for (j, i) in g.nummern.iter().enumerate().filter(|(_, i)| geaendert.contains(i)) {
                    g.satz.set_instance_transform(j as i32, lage(&self.stand[*i], land, f.mitte, &self.adern));
                }
            }
        }
        self.liegende_zeigen(land, &alle, jahr, auge, dt);

        let grenze = GRENZEN.lock().unwrap_or_else(|e| e.into_inner())[2];
        let mut frei = 6;
        for f in self.felder.values_mut() {
            let weit = nah_an(&f.kasten);
            if weit > grenze + HINTERHER {
                f.gruppen.values_mut().for_each(Gruppe::weg);
            }
            // After a leap everything at once.
            let eilt = weit < grenze - 20.;
            if weit < grenze + VORAUS {
                for g in f.gruppen.values_mut().filter(|g| g.nah.is_none()) {
                    if !eilt && frei == 0 {
                        break;
                    }
                    frei -= i32::from(!eilt);
                    g.auslegen(&mut self.grund, &self.holz[g.form], &self.stand, land, &self.adern, !f.ist_fern);
                }
            }
            // Until all of them are there it stays as it was: both look the same at this distance.
            let fern = weit >= grenze || f.gruppen.values().any(|g| g.nah.is_none());
            if fern != f.ist_fern {
                f.ist_fern = fern;
                for n in f.gruppen.values_mut().filter_map(|g| g.nah.as_mut()) {
                    n.knoten.set_visible(!fern);
                    n.wurf.set_visible(!fern);
                }
                f.fern.values_mut().flat_map(|g| &mut g.knoten).for_each(|k| k.set_visible(fern));
            }
            if fern {
                for g in f.fern.values_mut() {
                    let stufe = netz(stufe(weit).max(3), zustand(g.form, jahr, wechsel(g.form)));
                    if g.stufe != stufe {
                        g.stufe = stufe;
                        g.satz.set_mesh(&self.holz[g.form][stufe]);
                    }
                }
                continue;
            }
            for g in f.gruppen.values_mut() {
                let zustand = zustand(g.form, jahr, wechsel(g.form));
                let stufe = netz(stufe(nah_an(&g.kasten)).min(2), zustand);
                let Some(n) = &mut g.nah else { continue };
                if n.stufe != stufe {
                    n.stufe = stufe;
                    n.satz.set_mesh(&self.holz[g.form][stufe]);
                }
                let wirft = schattennetz(zustand, jahr);
                if n.wirft != wirft {
                    n.wirft = wirft;
                    n.schatten.set_mesh(&self.holz[g.form][wirft]);
                }
            }
        }

        if fall || wuchs || ebnen.is_some() {
            self.stuempfe(land);
        }
        self.obst = obst;
        anders
    }
}
/// Where in the new list each tree of the old one stands, if it is still there. Few come and go at a time, the order stays.
fn wohin(alt: &[Da], neu: &[&Baum]) -> Vec<Option<usize>> {
    let mut aus = vec![None; alt.len()];
    let (mut i, mut j) = (0, 0);
    let selbst = |i: usize, j: usize| i < alt.len() && j < neu.len() && alt[i].selbst(neu[j]);
    while i < alt.len() && j < neu.len() {
        if selbst(i, j) {
            aus[i] = Some(j);
            (i, j) = (i + 1, j + 1);
        } else if let Some((a, b)) = (1..24).flat_map(|w| (0..=w).map(move |a| (a, w - a))).find(|&(a, b)| selbst(i + a, j + b)) {
            (i, j) = (i + a, j + b);
        } else {
            // Another wood altogether, or a great felling.
            let wo: HashMap<_, _> = (j..neu.len()).map(|j| ((neu[j].ort.map(f32::to_bits), neu[j].form), j)).collect();
            (i..alt.len()).for_each(|i| aus[i] = wo.get(&(alt[i].ort.map(f32::to_bits), alt[i].form)).copied());
            break;
        }
    }
    aus
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shader_und_formen_wandeln_sich_zugleich() {
        let shader = include_str!("../../godot/natur/baum.gdshaderinc");
        let [[a, b], [c, d]] = WANDEL;
        let ([e, f], [g, h]) = (WEITAB, WEITER);
        assert!(shader.contains(&format!("WANDEL=vec4({a}.,{b}.,{c}.,{d}.)")));
        assert!(shader.contains(&format!("TEIL={}", crate::form::TEIL.to_string().trim_start_matches('0'))));
        assert!(shader.contains(&format!("WEITAB=vec4({e}.,{f}.,{g}.,{h}.)")) && shader.contains(&format!("GROSS=vec2({},{});", crate::form::GROSS, crate::form::RIESIG)));
        assert_eq!([0., b - 0.1, b, d - 0.1, d, f - 0.1, f, h - 0.1, h].map(stufe), [0, 0, 1, 1, 2, 2, 3, 3, 4]);
    }
    #[test]
    fn wer_bleibt_wird_wiedergefunden() {
        let wald: Vec<Baum> = (0..400).map(|i| Baum::neu([i as f32, 0.], (i % 5) as u8, 0., 1.)).collect();
        let alt: Vec<Da> = wald.iter().map(Da::neu).collect();
        let pruefe = |neu: Vec<&Baum>| {
            for (a, w) in alt.iter().zip(wohin(&alt, &neu)) {
                assert_eq!(w, neu.iter().position(|b| a.selbst(b)), "{}", a.ort[0]);
            }
        };
        let jung = Baum::neu([7.5, 3.], 2, 0., 0.3);
        pruefe(wald.iter().collect());
        // One felled, one planted at the end, one in the place of another, a whole clearing, and everything turned around.
        pruefe(wald.iter().filter(|b| b.ort[0] != 50. && b.ort[0] != 51. && b.ort[0] != 200.).chain([&jung]).collect());
        pruefe(wald.iter().map(|b| if b.ort[0] == 90. { &jung } else { b }).collect());
        pruefe(wald.iter().filter(|b| !(100. ..190.).contains(&b.ort[0])).collect());
        pruefe(wald.iter().rev().collect());
        pruefe(vec![]);
    }
    #[test]
    fn fallrichtung_und_aufschlag() {
        let land = Land::neu(1);
        let mut b = land.baeume[0].clone();
        b.wuchs = 1.;
        b.sturz = std::f32::consts::FRAC_PI_2;
        let fuss = ort(&land, b.ort);
        let spitze = |t| sturz(&b, &land, t, &[]) * (Vector3::UP * 8.) - fuss;
        assert!((spitze(0.).y - 8.).abs() < 0.01);
        assert!(spitze(1.92).x > 6. && spitze(1.92).z.abs() < 0.01);
        // It comes to rest along the ground, the butt in front of the stump.
        let stoss = sturz(&b, &land, 2.6, &[]) * (Vector3::UP * SCHNITT) - fuss;
        assert!((stoss.x - 0.5).abs() < 0.01);
        assert!((spitze(2.6).y - stoss.y - hang(&b, &land) * (spitze(2.6).x - stoss.x)).abs() < 0.05);
        assert_eq!(spitze(2.5), spitze(9.));
    }
    #[test]
    fn mit_jedem_hieb_ein_stueck_kahler() {
        let mut b = Land::neu(1).baeume[0].clone();
        (b.wuchs, b.gefaellt) = (1., Some(3.));
        b.arbeit = b.muehe();
        let mut alt = entastet(&b);
        assert_eq!(alt, 0.);
        while b.arbeit > 0. {
            b.arbeit -= 0.1;
            assert!(entastet(&b) >= alt);
            alt = entastet(&b);
        }
        assert_eq!(alt, 1.);
    }
}

impl Wald {
    /// Use the stands as drawn, including the birches at the shore and the trees behind the houses.
    pub(super) fn baeume_am_strahl(&self, land: &Land, nah: &impl Fn([f32; 2], f32) -> bool, zeig: &mut impl FnMut(Vector3, crate::Bewuchs, f32, f32)) {
        for &(p, r, h) in &self.schnitte {
            if nah([p.x, p.z], 1.) {
                zeig(p, crate::Bewuchs::Stumpf, r, h);
            }
        }
        for f in self.felder.values().filter(|f| nah([f.mitte.x, f.mitte.z], GRUPPE * FELD as f32 * 0.72 + 5.)) {
            for g in f.gruppen.values().filter(|g| nah([g.mitte.x, g.mitte.z], GRUPPE * 0.72 + 5.)) {
                let art = g.form / 3;
                let form = if g.form >= TOT { 2 } else { art };
                for &i in &g.nummern {
                    let b = &self.stand[i];
                    if b.gefaellt.is_some() || !nah(b.ort, 5.) {
                        continue;
                    }
                    let (r, k) = mass(b.ort, b.wuchs, &self.adern);
                    let h = crate::form::HOCH[form] * k * [1., 0.91, 1.08][g.form % 3];
                    let breit = crate::form::BREIT[form] * r * [1., 1.13, 0.94][g.form % 3];
                    let was = if g.form >= TOT { crate::Bewuchs::Duerr } else { crate::Bewuchs::Baum(art, b.wuchs > regeln::land::REIF) };
                    zeig(ort(land, b.ort), was, breit, h);
                }
            }
        }
    }
}
