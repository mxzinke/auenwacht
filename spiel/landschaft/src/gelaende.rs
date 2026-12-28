//! The ground as the chip gets it: tiles of 32 metres and the hills around them, each in four meshes, coarser with the distance.
//! No tile jumps from one to the next: see gelaende.gdshaderinc.
use crate::{
    boden::{hat_bach, sohle, stroemung, wildnis},
    karte::{Gegend, KACHEL},
    netz::Netz,
};
use godot::classes::{
    ArrayMesh, MeshInstance3D, ShaderMaterial,
    geometry_instance_3d::ShadowCastingSetting,
    mesh::{ArrayCustomFormat, ArrayFormat, ArrayType as A, PrimitiveType},
};
use godot::prelude::*;
use regeln::{Land, land::rauschen, tal::Talart};
use std::collections::HashMap;

/// Metres between the corners of the finest mesh are one, then two, four and eight.
pub const STUFEN: usize = 4;
/// From where on a corner slides over to the next coarser mesh, and where it has arrived.
const WANDEL: [[f32; 2]; STUFEN - 1] = [[100., 130.], [220., 270.], [420., 520.]];
/// Which mesh a tile shows whose nearest point is this far off.
fn stufe(d: f32) -> usize {
    WANDEL.iter().filter(|w| d >= w[1]).count()
}

/// Corners in rows, and where each of them goes on the way to the next coarser mesh.
#[derive(Default)]
struct Gitter {
    orte: Vec<Vector3>,
    normalen: Vec<Vector3>,
    farben: Vec<Color>,
    ziele: Vec<f32>,
    flach: Vec<f32>,
    kanten: Vec<i32>,
    /// Column and row of the tile, by which the shader finds its pages.
    kachel: [i32; 2],
}
#[derive(Clone, Copy)]
struct Ecke {
    ort: Vector3,
    normale: Vector3,
    /// The brook on a tile, the wood on a hill.
    rot: f32,
}
impl Gitter {
    fn punkt(&mut self, e: Ecke, ziel: Ecke, stufe: usize) {
        self.orte.push(e.ort);
        self.normalen.push(e.normale);
        self.farben.push(Color::from_rgba(e.rot, self.kachel[0] as f32 / 255., self.kachel[1] as f32 / 255., stufe as f32 / 255.));
        let d = ziel.ort - e.ort;
        self.ziele.extend([d.x, d.y, d.z, ziel.rot - e.rot]);
        self.flach.extend([ziel.normale.x, ziel.normale.z]);
    }
    fn fertig(&self, stoff: &Gd<ShaderMaterial>) -> Gd<ArrayMesh> {
        let mut daten = VarArray::new();
        daten.resize(A::MAX.ord() as usize, &Variant::nil());
        for (art, werte) in [
            (A::VERTEX, PackedVector3Array::from(self.orte.as_slice()).to_variant()),
            (A::NORMAL, PackedVector3Array::from(self.normalen.as_slice()).to_variant()),
            (A::COLOR, PackedColorArray::from(self.farben.as_slice()).to_variant()),
            (A::CUSTOM0, PackedFloat32Array::from(self.ziele.as_slice()).to_variant()),
            (A::CUSTOM1, PackedFloat32Array::from(self.flach.as_slice()).to_variant()),
            (A::INDEX, PackedInt32Array::from(self.kanten.as_slice()).to_variant()),
        ] {
            daten.set(art.ord() as usize, &werte);
        }
        let art = (ArrayCustomFormat::RGBA_FLOAT.ord() as u64) << ArrayFormat::CUSTOM0_SHIFT.ord() | (ArrayCustomFormat::RG_FLOAT.ord() as u64) << ArrayFormat::CUSTOM1_SHIFT.ord();
        let mut m = ArrayMesh::new_gd();
        m.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &daten).flags(ArrayFormat::from_ord(art)).done();
        m.surface_set_material(0, stoff);
        m
    }
    fn kasten(&self) -> Aabb {
        self.orte.iter().fold(Aabb::new(self.orte[0], Vector3::ZERO), |k, &p| k.expand(p))
    }
}

/// How deep the brook is at a corner. Rounded off over the corners around it: water knows no stairs.
fn nass(daten: &[u8], n: usize, x: usize, z: usize) -> f32 {
    let ecke = |x: usize, z: usize| {
        let i = z.min(n - 1) * n + x.min(n - 1);
        [i, i.saturating_sub(1), i.saturating_sub(n), i.saturating_sub(n + 1)].into_iter().map(|j| daten[4 * j + 3]).filter(|w| *w < 190).max().unwrap_or(0) as f32 / 172.
    };
    let mut summe = 0.;
    for (dz, a) in [(0, 1.), (1, 2.), (2, 1.)] {
        for (dx, b) in [(0, 1.), (1, 2.), (2, 1.)] {
            summe += a * b * ecke((x + dx).saturating_sub(1), (z + dz).saturating_sub(1));
        }
    }
    (summe / 16. * 1.22).min(1.)
}
/// Heights and brooks around one tile, a few corners beyond its rim.
struct Ausschnitt {
    n: i32,
    gegend: Gegend,
    von: [i32; 2],
    hoch: Vec<f32>,
    bach: Vec<f32>,
}
/// So far the coarsest of them looks around for its slopes.
pub const SAUM: i32 = 1 << (STUFEN - 1);
const SEITE: i32 = KACHEL as i32 + 2 * SAUM + 1;
impl Ausschnitt {
    fn neu(daten: &[u8], land: &Land, von: [i32; 2]) -> Self {
        let gegend = Gegend::von(land);
        let n = gegend.n as i32;
        let mut a = Self { n, gegend, von, hoch: vec![], bach: vec![] };
        let fliesst = hat_bach(land);
        for z in 0..SEITE {
            for x in 0..SEITE {
                let [x, z] = [x + von[0] - SAUM, z + von[1] - SAUM].map(|v| v.clamp(0, n) as usize);
                a.hoch.push(sohle(gegend.eckpunkt(x, z), land.hoehe[z * (n as usize + 1) + x]));
                a.bach.push(if fliesst { nass(daten, n as usize, x, z) } else { 0. });
            }
        }
        a
    }
    fn stelle(&self, x: i32, z: i32) -> usize {
        let [x, z] = [x.clamp(0, self.n) - self.von[0] + SAUM, z.clamp(0, self.n) - self.von[1] + SAUM];
        (z * SEITE + x) as usize
    }
    /// A corner of the mesh with this step between its corners.
    fn ecke(&self, x: i32, z: i32, schritt: i32) -> Ecke {
        let h = |x, z| self.hoch[self.stelle(x, z)];
        let (mut hoch, mut bach) = (h(x, z), self.bach[self.stelle(x, z)]);
        if schritt > 1 {
            // A brook is narrower than such a step: its bed grows with it, or the water would run into the hill at every other corner.
            let r = schritt / 2;
            for j in z - r..=z + r {
                for i in x - r..=x + r {
                    let b = self.bach[self.stelle(i, j)];
                    if b > 0.2 {
                        (hoch, bach) = (hoch.min(h(i, j)), bach.max(b));
                    }
                }
            }
        }
        let s = schritt;
        let normale = Vector3::new(h(x - s, z) - h(x + s, z), 2. * s as f32, h(x, z - s) - h(x, z + s)).normalized();
        let o = self.gegend.ecke;
        Ecke { ort: Vector3::new(x as f32 + o[0], hoch, z as f32 + o[1]), normale, rot: bach }
    }
    fn netz(&self, stufe: usize) -> Gitter {
        let mut g = Gitter { kachel: self.von.map(|v| v / KACHEL as i32), ..Default::default() };
        let s = 1 << stufe;
        let zahl = KACHEL as i32 / s;
        for j in 0..=zahl {
            for i in 0..=zahl {
                let [x, z] = [self.von[0] + i * s, self.von[1] + j * s];
                let ab = [i, j].map(|k| k % 2 * s);
                let hier = self.ecke(x, z, s);
                g.punkt(hier, if stufe + 1 < STUFEN { self.ecke(x - ab[0], z - ab[1], 2 * s) } else { hier }, stufe);
                if i > 0 && j > 0 {
                    let a = g.orte.len() as i32 - 1;
                    let oben = a - (zahl + 1);
                    g.kanten.extend([oben - 1, oben, a, oben - 1, a, a - 1]);
                }
            }
        }
        g
    }
}
/// Water of one tile. It can only show where a corner of the ground meets it.
fn see(land: &Land, von: [usize; 2]) -> Netz {
    let gegend = Gegend::von(land);
    let n = gegend.n;
    let (mut wasser, mut nass) = (Netz::default(), HashMap::new());
    for z in von[1] + 1..=von[1] + KACHEL {
        for x in von[0] + 1..=von[0] + KACHEL {
            let ecken = [[x - 1, z - 1], [x, z - 1], [x, z], [x - 1, z]];
            let hoch = |[x, z]: [usize; 2]| land.hoehe[z * (n + 1) + x];
            if ecken.iter().any(|&e| hoch(e) <= 0.) {
                // Only corners it needs: while water is in sight, or its box is, the chip copies the whole picture for it.
                let e = ecken.map(|e| {
                    let (p, h) = (gegend.eckpunkt(e[0], e[1]), hoch(e));
                    *nass.entry(e).or_insert_with(|| wasser.punkt(Vector3::new(p[0], 0., p[1]), Vector3::UP, stroemung(land, p, h), Vector2::new(h, sohle(p, h))))
                });
                wasser.viereck(e[0], e[1], e[2], e[3]);
            }
        }
    }
    wasser
}

/// Something that lies in several meshes and shows one of them.
struct Stueck {
    knoten: Gd<MeshInstance3D>,
    netze: [Gd<ArrayMesh>; STUFEN],
    stufe: usize,
    kasten: Aabb,
}
impl Stueck {
    fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut knoten = MeshInstance3D::new_alloc();
        knoten.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        eltern.add_child(&knoten);
        Self { knoten, netze: std::array::from_fn(|_| ArrayMesh::new_gd()), stufe: 0, kasten: Aabb::default() }
    }
    fn setze(&mut self, netze: &[Gitter; STUFEN], stoff: &Gd<ShaderMaterial>) {
        self.netze = std::array::from_fn(|i| netze[i].fertig(stoff));
        self.kasten = netze[0].kasten();
        self.knoten.set_mesh(&self.netze[self.stufe]);
    }
    fn zeige(&mut self, auge: Vector3) {
        let s = stufe(auge.distance_to(auge.clamp(self.kasten.position, self.kasten.end())));
        if s != self.stufe {
            self.stufe = s;
            self.knoten.set_mesh(&self.netze[s]);
        }
    }
}
/// Ground and water of one tile in plain numbers.
type Rohling = ([Gitter; STUFEN], Netz);
fn kachel(daten: &[u8], land: &Land, nr: usize) -> Rohling {
    let breit = land.n() / KACHEL;
    let von = [nr % breit * KACHEL, nr / breit * KACHEL];
    let a = Ausschnitt::neu(daten, land, von.map(|v| v as i32));
    (std::array::from_fn(|s| a.netz(s)), see(land, von))
}

pub struct Gelaende {
    kacheln: Vec<(Stueck, Gd<MeshInstance3D>)>,
    berge: Vec<Stueck>,
    /// The river beyond the map.
    draussen: Vec<Gd<MeshInstance3D>>,
    erde: Gd<ShaderMaterial>,
}
impl Gelaende {
    pub fn neu(eltern: &mut Gd<Node3D>, land: &Land, daten: &[u8], erde: &Gd<ShaderMaterial>, berg: &Gd<ShaderMaterial>, see: &Gd<ShaderMaterial>) -> Self {
        let mut s = Self { kacheln: vec![], berge: vec![], draussen: vec![], erde: erde.clone() };
        let zahl = (land.n() / KACHEL).pow(2);
        let alle = crate::atem::viele(&(0..zahl).collect::<Vec<_>>(), |i| kachel(daten, land, *i));
        for (i, k) in alle.iter().enumerate() {
            let mut fluss = MeshInstance3D::new_alloc();
            fluss.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            let grund = Stueck::neu(eltern);
            eltern.add_child(&fluss);
            s.kacheln.push((grund, fluss));
            s.setze(i, k, see);
            crate::atem::atme();
        }
        s.berge(eltern, land, berg, see);
        s
    }
    fn setze(&mut self, nr: usize, (boden, wasser): &Rohling, see: &Gd<ShaderMaterial>) {
        let (grund, fluss) = &mut self.kacheln[nr];
        grund.setze(boden, &self.erde);
        fluss.set_visible(!wasser.leer());
        if !wasser.leer() {
            fluss.set_mesh(&wasser.fertig(see));
            crate::vorab::wasser(fluss, wasser);
        }
    }
    pub fn baue(&mut self, daten: &[u8], land: &Land, nr: usize, see: &Gd<ShaderMaterial>) {
        self.setze(nr, &kachel(daten, land, nr), see);
    }
    /// Every tile as fine as it is near.
    pub fn zeige(&mut self, auge: Vector3) {
        self.kacheln.iter_mut().map(|k| &mut k.0).chain(&mut self.berge).for_each(|k| k.zeige(auge));
    }
    pub fn seen(&self) -> impl Iterator<Item = &Gd<MeshInstance3D>> {
        self.kacheln.iter().map(|k| &k.1).chain(&self.draussen)
    }
    /// The hills beyond the map. The first ring shares every corner with the last tiles, in each of the meshes.
    fn berge(&mut self, eltern: &mut Gd<Node3D>, land: &Land, stoff: &Gd<ShaderMaterial>, see: &Gd<ShaderMaterial>) {
        let achsen = [Vector3::RIGHT, Vector3::BACK, Vector3::LEFT, Vector3::FORWARD];
        let breit = (land.n() / KACHEL / 2) as i32;
        let stuecke: Vec<_> = achsen.into_iter().flat_map(|a| (-breit..breit).map(move |k| (a, k))).collect();
        let netze = crate::atem::viele(&stuecke, |&(achse, k)| berg(land, achse, k));
        for (netze, wasser, nass) in netze {
            let mut s = Stueck::neu(eltern);
            s.setze(&netze, stoff);
            self.berge.push(s);
            if nass {
                let mut k = MeshInstance3D::new_alloc();
                k.set_mesh(&wasser.fertig(see));
                k.set_cast_shadows_setting(ShadowCastingSetting::OFF);
                eltern.add_child(&k);
                self.draussen.push(k);
            }
            crate::atem::atme();
        }
    }
}
/// How far the rings of the hills lie outside.
const RINGE: [f32; 23] = [0., 1., 2., 4., 6., 8., 11., 14., 17., 20., 24., 29., 35., 42., 51., 62., 76., 94., 116., 149., 190., 245., 315.];
fn berg(land: &Land, achse: Vector3, k: i32) -> ([Gitter; STUFEN], Netz, bool) {
    let halb = land.n() as f32 / 2.;
    let [x, z] = land.raster.mitte();
    let mitte = Vector3::new(x, 0., z);
    let seite = achse.cross(Vector3::UP);
    let ort = |i: i32, d: f32| mitte + (achse + seite * ((k * 32 + i) as f32 / halb)) * (halb + d);
    let fluss = !land.wesen.fluss.is_empty();
    let ecke = |i: i32, d: f32, s: f32| {
        let p = ort(i, d);
        let h = |u: f32, v: f32| draussen(land, p.x + u, p.z + v);
        let hier = h(0., 0.);
        let weg = if fluss { land.wesen.zum_fluss([p.x, p.z]) } else { 99. };
        let wald = wildnis(p.x + land.wesen.ferne, p.z) * (d / 5.).min(1.) * ((weg - 6.) / 9.).clamp(0., 1.);
        let normale = Vector3::new(h(-s, 0.) - h(s, 0.), 2. * s, h(0., -s) - h(0., s)).normalized();
        Ecke { ort: Vector3::new(p.x, sohle([p.x, p.z], hier), p.z), normale, rot: wald }
    };
    // On the tiles the odd corner goes towards the lesser number, so here it depends on which way the side runs.
    let hin = if seite.x + seite.z > 0. { -1 } else { 1 };
    let netze = std::array::from_fn(|stufe| {
        let mut g = Gitter::default();
        let s = 1 << stufe;
        let zahl = 32 / s;
        for (j, d) in RINGE.into_iter().enumerate() {
            for i in 0..=zahl {
                let hier = ecke(i * s, d, s as f32);
                g.punkt(hier, if stufe + 1 < STUFEN { ecke(i * s + i % 2 * hin * s, d, 2. * s as f32) } else { hier }, stufe);
                if j > 0 && i > 0 {
                    let a = g.orte.len() as i32 - 1;
                    let innen = a - (zahl + 1);
                    g.kanten.extend([a - 1, a, innen, a - 1, innen, innen - 1]);
                }
            }
        }
        g
    });
    let (mut wasser, mut nass, mut tiefen) = (Netz::default(), false, [[0f32; 33]; 2]);
    if fluss {
        for (j, d) in RINGE.into_iter().enumerate() {
            for i in 0..=32usize {
                let p = ort(i as i32, d);
                let hier = draussen(land, p.x, p.z);
                let b = wasser.punkt(Vector3::new(p.x, 0., p.z), Vector3::UP, stroemung(land, [p.x, p.z], hier), Vector2::new(hier, sohle([p.x, p.z], hier)));
                tiefen[j % 2][i] = hier;
                if j > 0 && i > 0 && tiefen.iter().any(|t| t[i] <= 0. || t[i - 1] <= 0.) {
                    wasser.viereck(b - 1, b, b - 33, b - 34);
                    nass = true;
                }
            }
        }
    }
    (netze, wasser, nass)
}

/// The height of the hills beyond the map. At its rim they are as high as the land itself.
pub fn draussen(land: &Land, x: f32, z: f32) -> f32 {
    let stein = (land.talart() == Talart::Steingrund) as u8 as f32;
    let d = Gegend::von(land).jenseits([x, z]).max(0.);
    let nah = land.y([x, z]);
    let w = &land.wesen;
    let kamm = rauschen((x + w.ferne) / 34., z / 34., 511) + 0.36 * rauschen((x + w.ferne) / 13., z / 13., 739);
    let stufe = |a: f32, b: f32, x: f32| {
        let t = ((x - a) / (b - a)).clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    // Where the road comes in the hills stand back, as far as one sees along it.
    let offen = if w.paesse.is_empty() { 0. } else { 0.82 * w.pass([x, z]) * (1. - stufe(110., 190., d)) };
    // Broad shoulders and then a wall of rock.
    let h = 7. + (25. + stein * 13.) * kamm + 0.05 * d + 26. * ((d - 40.) / 90.).clamp(0., 1.).powi(2) * (0.4 + kamm);
    let h = h + (3. - h) * offen;
    let f = (d / 32.).min(1.);
    let mut land = nah + (h - nah) * f * f * (3. - 2. * f);
    if !w.fluss.is_empty() {
        // The river has cut its way through them, wider the farther off, so that the coarse ground out there still holds it.
        let u = w.zum_fluss([x, z]) - 0.06 * d;
        if u < 50. {
            let sohle = if u < 6. { -3.2 + 4.3 * stufe(-13., 6., u) } else { 1.1 + 0.03 * (u - 6.) };
            land += (sohle - land) * (1. - stufe(5., 50., u)) * stufe(0., 9., d);
        }
    }
    land
}

#[cfg(test)]
mod proben {
    use super::*;
    /// Where a corner is once it has gone all the way.
    fn am_ziel(g: &Gitter, i: usize) -> Vector3 {
        g.orte[i] + Vector3::new(g.ziele[4 * i], g.ziele[4 * i + 1], g.ziele[4 * i + 2])
    }
    fn dreiecke(orte: impl Fn(usize) -> Vector3, kanten: &[i32]) -> Vec<[[i32; 3]; 3]> {
        let mut aus: Vec<_> = kanten
            .chunks(3)
            .map(|k| {
                let mut e = [0, 1, 2].map(|i| orte(k[i] as usize).to_array().map(|v| (v * 500.).round() as i32));
                let vorn = (0..3).min_by_key(|&i| e[i]).unwrap();
                e.rotate_left(vorn);
                e
            })
            .filter(|e| e[0] != e[1] && e[1] != e[2] && e[0] != e[2])
            .collect();
        aus.sort();
        aus
    }
    #[test]
    fn am_ende_des_weges_liegt_schon_das_groebere_netz() {
        let land = Land::neu(3);
        let daten = vec![0; land.fels.len() * 4];
        let (k, ..) = (kachel(&daten, &land, 27).0, 0);
        let (b, ..) = berg(&land, Vector3::RIGHT, -2);
        let (l, ..) = berg(&land, Vector3::LEFT, 1);
        for netze in [&k, &b, &l] {
            for s in 0..STUFEN - 1 {
                let fein = dreiecke(|i| am_ziel(&netze[s], i), &netze[s].kanten);
                let grob = dreiecke(|i| netze[s + 1].orte[i], &netze[s + 1].kanten);
                assert!(fein == grob, "Stufe {s}: {} statt {}", fein.len(), grob.len());
            }
        }
    }
    #[test]
    fn der_rand_der_berge_liegt_auf_dem_rand_der_kacheln() {
        let land = Land::neu(3);
        let halb = land.n() as f32 / 2.;
        let breit = land.n() / KACHEL;
        let daten = vec![0; land.fels.len() * 4];
        for (achse, nr) in [(Vector3::RIGHT, breit - 1), (Vector3::LEFT, 0)] {
            let innen = kachel(&daten, &land, nr).0;
            for k in -(breit as i32) / 2..breit as i32 / 2 {
                let aussen = berg(&land, achse, k).0;
                for s in 0..STUFEN {
                    for i in 0..=32 >> s {
                        let p = aussen[s].orte[i];
                        assert!((p.x.abs() - halb).abs() < 0.001);
                        if let Some(j) = innen[s].orte.iter().position(|q| (q.x - p.x).abs() < 0.001 && (q.z - p.z).abs() < 0.001) {
                            assert!((innen[s].orte[j].y - p.y).abs() < 0.002);
                            assert!(am_ziel(&innen[s], j).distance_to(am_ziel(&aussen[s], i)) < 0.003, "Stufe {s} Ecke {i}");
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn zwischen_zwei_stufen_klafft_nichts() {
        let shader = include_str!("../../godot/natur/gelaende.gdshaderinc");
        let zeile = |i: usize| format!("vec3({}.,{}.,{}.)", WANDEL[0][i], WANDEL[1][i], WANDEL[2][i]);
        assert!(shader.contains(&format!("AB={}", zeile(0))) && shader.contains(&format!("BIS={}", zeile(1))));
        // No corner of a tile that still shows the finer mesh may already be on its way to the one after the next.
        for w in WANDEL.windows(2) {
            assert!(w[1][0] >= w[0][1] + KACHEL as f32 * 1.5 + 30.);
        }
        assert_eq!([0., 129., 131., 300., 600.].map(stufe), [0, 0, 1, 2, 3]);
    }
}
