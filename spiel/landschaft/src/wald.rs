use crate::{
    boden::{draussen, wildnis},
    form::{FERNE, HERBST, baum, laub, wurzelfuss},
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
    land::{BISS, HIEB, rauschen},
};
use std::collections::{BTreeMap, HashMap};

/// The boughs of a spruce cut down to this height, for the feast. The trunk is the carpenter's.
pub fn festtanne(hoch: f32, breit: f32) -> Gd<ArrayMesh> {
    let wuchs = baum(4, 0, 0);
    let mut n = wuchs.zweige(breit, hoch / 13., 0., 1.);
    // Grown in the open it is denser than those in the wood: shorter boughs, darker, between the others.
    n.dazu(wuchs.zweige(breit * 0.8, hoch / 13. * 0.97, 0.39, 0.8));
    n.dazu(wuchs.zweige(breit * 0.55, hoch / 13. * 0.95, 0.2, 0.6));
    n.fertig(&stoff("pflanze", &["blatt", "borke", "feld", "streu", "reisig"]))
}

pub struct Wald {
    grund: Gd<Node3D>,
    nah: Gd<ShaderMaterial>,
    reisig: Gd<ShaderMaterial>,
    holz: Vec<Vec<Gd<ArrayMesh>>>,
    /// The wood on the hills around the map: kind and trees.
    ferne: Vec<(usize, Gd<MultiMesh>)>,
    ferne_kahl: bool,
    gruppen: Vec<Gruppe>,
    /// The form each tree was given by its place, so that none changes when others are felled.
    formen: HashMap<[u32; 2], (u8, usize)>,
    stand: Vec<Baum>,
    obst: Obst,
    liegende: HashMap<[u32; 2], Liegender>,
    /// Tree and shadow, and the form and detail they show.
    setzlinge: Vec<([Gd<MeshInstance3D>; 2], (usize, usize))>,
    stumpf: Gd<MultiMesh>,
    adern: Vec<[f32; 2]>,
}
struct Gruppe {
    satz: Gd<MultiMesh>,
    knoten: Gd<MultiMeshInstance3D>,
    zweite: Option<(Gd<MultiMesh>, Gd<MultiMeshInstance3D>)>,
    anteil: f32,
    schatten: Gd<MultiMesh>,
    wurf: Gd<MultiMeshInstance3D>,
    kachel: (i32, i32),
    mitte: Vector3,
    form: usize,
    stufe: usize,
    nummern: Vec<usize>,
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
fn mass(b: &Baum, adern: &[[f32; 2]]) -> (f32, f32) {
    // Shallow roots on exposed rock give the same trees narrower crowns.
    let karg = adern.iter().map(|&p| ((regeln::abstand(p, b.ort) - 2.) / 7.).clamp(0., 1.)).fold(1., f32::min);
    // A planted one starts as the forester's seedling, waist high, and has caught up when it can be felled.
    let jung = ((b.wuchs - 0.25) / 0.35).clamp(0., 1.);
    let k = (0.16 + 0.84 * b.wuchs) * (0.27 + 0.73 * jung) * (0.58 + 0.42 * karg);
    (k * (0.54 + 0.46 * karg), k)
}
/// What still shows of the last tree there, and how far that has rotted away, 0 to 1.
fn stumpf(b: &Baum) -> Option<(&Baum, f32)> {
    let morsch = |s| (s, ((b.wuchs - 0.27) / (regeln::land::STUMPF_WEG - 0.27)).clamp(0., 1.));
    if b.gefaellt.is_some() { Some((b, 0.)) } else { b.stumpf.as_deref().map(morsch) }
}
fn lage(b: &Baum, land: &Land, mitte: Vector3, adern: &[[f32; 2]]) -> Transform3D {
    // The felled ones are drawn one by one.
    if b.gefaellt.is_some() {
        return Transform3D::new(Basis::from_scale(Vector3::splat(0.001)), ort(land, b.ort) - mitte - Vector3::UP);
    }
    let (r, k) = mass(b, adern);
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
    let (r, k) = mass(b, adern);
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
// Render both meshes only within the narrow overlap bands.
fn stufen(d: f32) -> (usize, f32) {
    if d < 25. {
        (0, ((d - 21.) / 4.).max(0.))
    } else if d < 62. {
        (1, ((d - 57.) / 5.).max(0.))
    } else {
        (2, 0.)
    }
}

/// Beyond the map the wood goes on over the hills, thinner where the rock shows.
fn bergwald(eltern: &mut Gd<Node3D>, land: &Land, holz: &[Vec<Gd<ArrayMesh>>]) -> Vec<(usize, Gd<MultiMesh>)> {
    const KACHEL: f32 = 32.;
    let (nadel, ferne) = (land.wesen.nadel, land.wesen.ferne);
    let moor = land.talart() == regeln::tal::Talart::Moor;
    let mut z = Zufall(0x7a11e5);
    let mut gruppen: BTreeMap<(i32, i32, usize), Vec<Transform3D>> = BTreeMap::new();
    let schritt = 4.6;
    let zahl = (2. * 236. / schritt) as i32;
    for j in 0..zahl {
        for i in 0..zahl {
            let [x, v] = [i, j].map(|k| -236. + k as f32 * schritt + z.zwischen(-1.7, 1.7));
            let d = x.abs().max(v.abs()) - 126.;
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
            let kachel = (((x + 512.) / KACHEL) as i32, ((v + 512.) / KACHEL) as i32);
            let form = art * 3 + (kachel.0 + kachel.1) as usize % 3;
            let k = z.zwischen(0.72, 1.12);
            let basis = Basis::from_axis_angle(Vector3::UP, z.zahl() * std::f32::consts::TAU) * Basis::from_scale(Vector3::splat(k));
            gruppen.entry((kachel.0, kachel.1, form)).or_default().push(Transform3D::new(basis, Vector3::new(x, hoehe - 0.1, v)));
        }
    }
    let mut alle = vec![];
    for ((_, _, form), orte) in gruppen {
        let mitte = orte[0].origin;
        let mut m = satz(eltern, &holz[form][FERNE], mitte, orte.len(), false, 0.);
        for (i, t) in orte.iter().enumerate() {
            m.set_instance_transform(i as i32, Transform3D::new(t.basis, t.origin - mitte));
        }
        crate::atem::atme();
        alle.push((form, m));
    }
    alle
}

impl Wald {
    pub fn neu(eltern: &mut Gd<Node3D>, welt: &regeln::Welt) -> Self {
        let land = &welt.land;
        let grund = Node3D::new_alloc();
        eltern.add_child(&grund);
        let bilder = ["blatt", "borke", "feld", "streu", "reisig"];
        let m = stoff("pflanze", &bilder);
        crate::atem::atme();
        let reisig = stoff("reisig", &bilder);
        let schatten = ShaderMaterial::new_gd();
        let laubschatten = stoff("schatten", &bilder);
        // Conifers have no bare forms.
        static FORMEN: std::sync::OnceLock<Vec<crate::netz::Netz>> = std::sync::OnceLock::new();
        let stufe = |i: usize, s: usize| if !laub(i) && ((4..8).contains(&s) || s >= HERBST) { FERNE } else { s };
        if FORMEN.get().is_none() {
            let alle: Vec<_> = (0..18).flat_map(|i| (0..HERBST + 3).map(move |s| (i, stufe(i, s)))).collect();
            let _ = FORMEN.set(crate::atem::viele(&alle, |&(i, s)| baum(i / 3, i % 3, s)));
        }
        let holz: Vec<Vec<_>> = (0..18)
            .map(|i| {
                (0..HERBST + 3)
                    .map(|s| {
                        crate::atem::atme();
                        FORMEN.get().unwrap()[i * (HERBST + 3) + s].fertig(match stufe(i, s) {
                            3 => &laubschatten,
                            4 => &schatten,
                            6 | 7 => &reisig,
                            _ => &m,
                        })
                    })
                    .collect()
            })
            .collect();
        let mut n = Netz::default();
        wurzelfuss(&mut n, 0.29, 0, Color::from_rgb(0.32, 0.21, 0.13), 0.7, 5, true);
        crate::atem::atme();
        let stamm = n.fertig(&m);
        let (stumpf, mut k) = pflanzung(eltern, &stamm, Vector3::ZERO, land.baeume.len(), false, 0.);
        // A stump hides nothing, so it need not duck.
        k.set_instance_shader_parameter("holzlang", &1f32.to_variant());
        let mut stumpf = stumpf;
        stumpf.set_instance_count(0);
        stumpf.set_use_colors(true);
        stumpf.set_instance_count(land.baeume.len() as i32);
        let ferne = bergwald(eltern, land, &holz);
        let mut s = Self {
            adern: welt.adern.iter().map(|a| a.ort).collect(),
            grund,
            nah: m,
            reisig,
            holz,
            ferne,
            ferne_kahl: false,
            stumpf,
            gruppen: vec![],
            formen: HashMap::new(),
            stand: vec![],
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
    /// Trees stand in groups by tile and form. Only groups whose trees have changed are planted anew.
    fn gruppiere(&mut self, land: &Land, alle: &[&Baum]) {
        let schluessel = |b: &Baum| b.ort.map(f32::to_bits);
        let mut gruppen = BTreeMap::new();
        let mut formen = HashMap::with_capacity(alle.len());
        for (i, b) in alle.iter().enumerate() {
            let [x, z] = b.ort.map(|v| (v / 24.).floor() as i32);
            let form = self.formen.get(&schluessel(b)).filter(|f| f.0 == b.form).map(|f| f.1).unwrap_or_else(|| {
                // Birch groves along the low shore.
                let birke = (land.wesen.einfahrt.is_some() || land.tal == 0 && b.ort[0] > 18.) && b.form < 2 && land.y(b.ort) < 1.6 && i % 4 != 0;
                let art = if birke { 2 } else { b.form as usize };
                // Two of the three variants to a tile: half the draw calls, and turned as they are nobody sees it.
                art * 3 + ((x + 2 * z).rem_euclid(3) as usize + if i < land.baeume.len() { i % 2 } else { 0 }) % 3
            });
            formen.insert(schluessel(b), (b.form, form));
            gruppen.entry((x, z, form)).or_insert_with(Vec::new).push(i);
        }
        // And the stumps the thickness of the trees that stood on them.
        for alt in alle.iter().filter_map(|b| b.stumpf.as_deref()).map(schluessel) {
            if let Some(f) = self.formen.get(&alt) {
                formen.entry(alt).or_insert(*f);
            }
        }
        self.formen = formen;
        let mut stand: Vec<Baum> = alle.iter().map(|&b| b.clone()).collect();
        let alt = std::mem::take(&mut self.stand);
        for mut g in std::mem::take(&mut self.gruppen) {
            let k = (g.kachel.0, g.kachel.1, g.form);
            let gleich = gruppen.get(&k).is_some_and(|n| n.len() == g.nummern.len() && n.iter().zip(&g.nummern).all(|(&n, &a)| schluessel(alle[n]) == schluessel(&alt[a])));
            if gleich {
                let neu = gruppen.remove(&k).unwrap();
                // What is on the screen counts, the difference to it follows below.
                neu.iter().zip(&g.nummern).for_each(|(&n, &a)| stand[n] = alt[a].clone());
                g.nummern = neu;
                self.gruppen.push(g);
            } else {
                g.knoten.queue_free();
                g.wurf.queue_free();
                g.zweite.iter_mut().for_each(|z| z.1.queue_free());
            }
        }
        for ((x, z, form), nummern) in gruppen {
            let mitte = ort(land, [x as f32 * 24. + 12., z as f32 * 24. + 12.]);
            let (m, s) = (&self.holz[form][2], &self.holz[form][3]);
            let (mut satz_baum, knoten) = pflanzung(&mut self.grund, m, mitte, nummern.len(), false, 260.);
            let (mut schatten, wurf) = pflanzung(&mut self.grund, s, mitte, nummern.len(), true, 250.);
            for (j, &i) in nummern.iter().enumerate() {
                let t = lage(alle[i], land, mitte, &self.adern);
                satz_baum.set_instance_transform(j as i32, t);
                schatten.set_instance_transform(j as i32, t);
            }
            crate::atem::atme();
            self.gruppen.push(Gruppe { knoten, wurf, zweite: None, anteil: 0., satz: satz_baum, schatten, kachel: (x, z), mitte, form, stufe: 2, nummern });
        }
        self.stand = stand;
        self.stumpf.set_instance_count(self.stand.len() as i32);
        self.stuempfe(land);
    }
    fn form(&self, b: &Baum) -> usize {
        self.formen.get(&b.ort.map(f32::to_bits)).map_or(b.form as usize * 3, |f| f.1)
    }
    /// As thick as the tree that stood on it, and cut where the axe went in.
    fn stumpf_lage(&self, land: &Land, b: &Baum) -> Transform3D {
        let (r, k) = mass(b, &self.adern);
        let dick = crate::form::staerke(self.form(b) / 3, 0, 0.).1 / (0.29 * 1.27);
        Transform3D::new(Basis::from_axis_angle(Vector3::UP, b.dreh) * Basis::from_scale(Vector3::new(r * dick, k, r * dick)), ort(land, b.ort))
    }
    pub fn kronen(&self, welt: &regeln::Welt, mitte: [f32; 2], weit: f32) -> Vec<([f32; 2], f32, f32)> {
        let nahe = welt.land.baeume.iter().chain(self.obst.baeume()).filter(|b| b.gefaellt.is_none() && regeln::abstand(b.ort, mitte) < weit);
        nahe.map(|b| {
            let (r, k) = mass(b, &[]);
            let art = (b.form as usize).min(crate::form::OBST);
            (b.ort, crate::form::BREIT[art] * r, welt.land.y(b.ort) + crate::form::HOCH[art] * k)
        })
        .collect()
    }
    /// The trunk at this height over the ground: its middle and half its thickness.
    pub fn stamm(&self, land: &Land, b: &Baum, hoch: f32) -> (Vector3, f32) {
        let (r, k) = mass(b, &self.adern);
        let form = self.form(b);
        let (m, dick) = crate::form::staerke(form / 3, form % 3, hoch / k);
        (ort(land, b.ort) + (m * Vector3::new(r, k, r)).rotated(Vector3::UP, b.dreh), dick * r)
    }
    fn stuempfe(&mut self, land: &Land) {
        let mut j = 0;
        for (b, morsch) in land.baeume.iter().filter_map(stumpf) {
            let mut t = self.stumpf_lage(land, b);
            // Rotten through it settles into the ground.
            t.origin.y -= (SCHNITT + 0.1) * t.basis.col_b().y * morsch;
            self.stumpf.set_instance_transform(j, t);
            // The bark of the tree that stood there.
            self.stumpf.set_instance_color(
                j,
                [Color::WHITE, Color::WHITE, Color::from_rgb(2.6, 3.8, 5.4), Color::from_rgb(1.28, 1.2, 1.25), Color::from_rgb(1., 1.05, 1.2)][b.form.min(4) as usize],
            );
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
            let kahl = laub(form) && !(0.015..0.74).contains(&jahr);
            let stufe = stufen(auge.distance_to(t.origin)).0 + if kahl { 5 } else { HERBST * usize::from(laub(form) && jahr > 0.60) };
            if *was != (form, stufe) {
                *was = (form, stufe);
                knoten[0].set_mesh(&self.holz[form][stufe]);
                knoten[1].set_mesh(&self.holz[form][if kahl { 4 } else { 3 }]);
            }
            let (r, k) = mass(b, &self.adern);
            knoten.iter_mut().for_each(|n| n.set_transform(Transform3D::new(t.basis * Basis::from_scale(Vector3::new(r, k, r)), t.origin)));
        }
    }
    fn liegende_zeigen(&mut self, land: &Land, alle: &[&Baum], jahr: f32, auge: Vector3, dt: f32) {
        let mut da = std::mem::take(&mut self.liegende);
        for b in alle {
            let Some(zeit) = b.gefaellt.filter(|&t| t < 2.5 || b.arbeit > -45.) else { continue };
            let k = b.ort.map(f32::to_bits);
            let Some(&(_, form)) = self.formen.get(&k) else { continue };
            let kahl = laub(form) && !(0.015..0.74).contains(&jahr);
            let stufe = stufen(auge.distance_to(ort(land, b.ort))).0
                + if kahl {
                    5
                } else if laub(form) && jahr > 0.60 {
                    HERBST
                } else {
                    0
                };
            let mut l = da.remove(&k).unwrap_or_else(|| Liegender { knoten: vec![], form, stufe: 99, zeit, ab: entastet(b) });
            if l.stufe != stufe || l.form != form {
                (l.stufe, l.form) = (stufe, form);
                l.knoten.drain(..).for_each(|mut k| k.queue_free());
                for (m, wurf) in [(stufe, if kahl { Wurf::ON } else { Wurf::OFF }), (3, Wurf::SHADOWS_ONLY)].into_iter().take(if kahl { 1 } else { 2 }) {
                    let mut n = MeshInstance3D::new_alloc();
                    n.set_mesh(&self.holz[form][m]);
                    n.set_cast_shadows_setting(wurf);
                    n.set_custom_aabb(Aabb::new(Vector3::new(-9., -9., -9.), Vector3::new(18., 25., 18.)));
                    self.grund.add_child(&n);
                    l.knoten.push(n);
                }
            }
            // Fill the gaps between the rule ticks, staying behind their clock.
            l.zeit = if zeit - l.zeit > 0.24 { zeit } else { (l.zeit + dt).clamp((zeit - 0.1).max(0.), zeit) };
            let soll = entastet(b);
            l.ab += (soll - l.ab).clamp(0., dt * 0.55);
            let (_, hoch) = mass(b, &self.adern);
            // The first stroke bites where the crown begins.
            let h = [9.3, 8.6, 10.2, 12.8, 14.0, 5.1][form / 3];
            let frei = h * (0.24 * (l.ab * 9.).min(1.) + 0.86 * l.ab);
            let t = sturz(b, land, l.zeit, &self.adern);
            let fort = ((-b.arbeit - 10.) / 34.).clamp(0., 1.);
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
    pub fn zeige(&mut self, welt: &regeln::Welt, kamera: &Gd<Camera3D>, dt: f32, jahr: f32, licht: &crate::licht::Licht, ebnen: Option<&crate::boden::Aenderung>) -> bool {
        let land = &welt.land;
        let mut obst = std::mem::take(&mut self.obst);
        obst.zeige(welt, dt);
        let alle: Vec<_> = land.baeume.iter().chain(obst.baeume()).collect();
        for stoff in [&mut self.nah, &mut self.reisig] {
            stoff.set_shader_parameter("streulicht", &licht.streulicht.to_variant());
            stoff.set_shader_parameter("strahl", &licht.strahl.to_variant());
        }
        let neu = self.stand.len() != alle.len() || self.stand.iter().zip(&alle).any(|(a, b)| a.ort != b.ort || a.form != b.form);
        if neu {
            self.gruppiere(land, &alle);
        }
        let auge = kamera.get_global_position();
        let kahl = !(0.015..0.74).contains(&jahr);
        if self.ferne_kahl != kahl {
            self.ferne_kahl = kahl;
            for (form, m) in &mut self.ferne {
                m.set_mesh(&self.holz[*form][if kahl && *form < 9 { 7 } else { FERNE }]);
            }
        }

        self.liegende_zeigen(land, &alle, jahr, auge, dt);
        let mut fall = false;
        let mut wuchs = false;
        for g in &mut self.gruppen {
            let wechsel = (g.form * 5 % 9) as f32 / 8.;
            let kahl = laub(g.form) && !(0.004 + wechsel * 0.022..0.736 + wechsel * 0.012).contains(&jahr);
            if laub(g.form) && (5..8).contains(&g.stufe) != kahl {
                g.schatten.set_mesh(&self.holz[g.form][if kahl { 4 } else { 3 }]);
            }
            let d = auge.distance_to(g.mitte);
            let (stufe, anteil) = stufen(d);
            // From the first yellow leaf on the boughs behind the leaves are the real ones.
            let herbst = laub(g.form) && !kahl && jahr > 0.60;
            let stufe = stufe
                + if kahl {
                    5
                } else if herbst {
                    HERBST
                } else {
                    0
                };
            let gewechselt = g.stufe != stufe;
            if gewechselt {
                g.satz.set_mesh(&self.holz[g.form][stufe]);
                g.stufe = stufe;
            }
            if g.anteil != anteil || (gewechselt && anteil > 0.) {
                g.knoten.set_instance_shader_parameter("schnitt", &anteil.to_variant());
                if anteil > 0. {
                    let zweite = &self.holz[g.form][stufe + 1];
                    let (netz, knoten) = g.zweite.get_or_insert_with(|| pflanzung(&mut self.grund, zweite, g.mitte, g.nummern.len(), false, 260.));
                    if g.anteil == 0. || gewechselt {
                        netz.set_mesh(zweite);
                        for (j, &i) in g.nummern.iter().enumerate() {
                            netz.set_instance_transform(j as i32, lage(&self.stand[i], land, g.mitte, &self.adern));
                        }
                        knoten.set_visible(true);
                    }
                    knoten.set_instance_shader_parameter("schnitt", &(-anteil).to_variant());
                } else if let Some((_, knoten)) = &mut g.zweite {
                    knoten.set_visible(false);
                }
                g.anteil = anteil;
            }
            for (j, &i) in g.nummern.iter().enumerate() {
                let b = alle[i];
                let a = &mut self.stand[i];
                let alt = a.gefaellt.unwrap_or(-1.);
                let zeit = b.gefaellt.unwrap_or(-1.);
                if zeit > 0.5 && alt > 0.5 {
                    continue;
                }
                if ebnen.is_some_and(|e| e.hier(b.ort)) || a.wuchs != b.wuchs || alt != zeit || a.dreh != b.dreh || a.sturz != b.sturz {
                    fall |= a.gefaellt.is_some() != b.gefaellt.is_some();
                    wuchs |= a.wuchs != b.wuchs;
                    *a = b.clone();
                    let t = lage(a, land, g.mitte, &self.adern);
                    g.satz.set_instance_transform(j as i32, t);
                    g.schatten.set_instance_transform(j as i32, t);
                    if let Some((netz, _)) = &mut g.zweite
                        && anteil > 0.
                    {
                        netz.set_instance_transform(j as i32, t);
                    }
                }
            }
        }

        if fall || wuchs || ebnen.is_some() {
            self.stuempfe(land);
        }
        self.obst = obst;
        neu || fall || wuchs
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uebergaenge_sind_stetig() {
        let deckung = |d| {
            let (n, w) = stufen(d);
            n as f32 + w
        };
        for grenze in [21., 25., 57., 62.] {
            assert!((deckung(grenze + 0.01) - deckung(grenze - 0.01)).abs() < 0.003);
        }
        assert_eq!(deckung(23.), 0.5);
        assert_eq!(deckung(59.5), 1.5);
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
