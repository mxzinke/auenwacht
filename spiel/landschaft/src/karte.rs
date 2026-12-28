//! Maps of the land as the chip keeps them. A land may be a kilometre wide, so none is ever handed over whole again: a map takes single
//! squares anew, and what is fine as a hand has pages only where there is something to see.
use godot::classes::{
    Image, ImageTexture, RdTextureFormat, RdTextureView, RenderingServer, ShaderMaterial, Texture2D, Texture2Drd,
    image::Format,
    rendering_device::{DataFormat, TextureUsageBits},
};
use godot::obj::Singleton;
use godot::prelude::*;
use regeln::Land;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::{
    cell::RefCell,
    sync::{
        Mutex,
        atomic::{AtomicI32, Ordering},
    },
};

/// Metres to a tile. The ground, its maps and what grows on it all go by the same ones.
pub const KACHEL: usize = 32;
/// Points a metre on the fine maps.
pub const R: usize = 4;
const K: i32 = (KACHEL * R) as i32;
/// A page carries a little of its neighbours, so that nobody sees where it ends.
const RAND: i32 = 4;
const SEITE: i32 = K + 2 * RAND;
/// Pages side by side.
const REIHE: usize = 16;

/// The land being shown: its size, and its corner in whole metres.
static GEZEIGT: [AtomicI32; 3] = [AtomicI32::new(256), AtomicI32::new(-128), AtomicI32::new(-128)];
/// A box around everything that can happen on the land being shown, for what is scattered all over it.
pub fn ueberall() -> Aabb {
    let [n, x, z] = GEZEIGT.each_ref().map(|k| k.load(Ordering::Relaxed) as f32);
    Aabb::new(Vector3::new(x - 14., -142., z - 14.), Vector3::new(n + 28., 284., n + 28.))
}
/// How a land lies: its corner with the smallest numbers, and how many metres it goes on from there each way. Whoever draws or reads a map
/// of all of it goes by this.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Gegend {
    pub n: usize,
    pub ecke: [f32; 2],
}
impl Gegend {
    /// The valleys of older games, with the village in the middle.
    pub const TAL: Self = Self { n: 256, ecke: [-128.; 2] };
    pub fn von(land: &Land) -> Self {
        Self { n: land.n(), ecke: land.raster.ecke() }
    }
    pub fn feld(&self, p: [f32; 2]) -> Option<usize> {
        let [i, j] = [0, 1].map(|k| p[k] - self.ecke[k]);
        let n = self.n as f32;
        (i >= 0. && j >= 0. && i < n && j < n).then(|| j as usize * self.n + i as usize)
    }
    /// The middle of a field.
    pub fn ort(&self, feld: usize) -> [f32; 2] {
        [(feld % self.n) as f32 + self.ecke[0] + 0.5, (feld / self.n) as f32 + self.ecke[1] + 0.5]
    }
    /// Where on a map of it something lies, from 0 to 1 each way, and which place that is on the ground.
    pub fn auf_der_karte(&self, p: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|k| (p[k] - self.ecke[k]) / self.n as f32)
    }
    pub fn im_land(&self, q: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|k| q[k] * self.n as f32 + self.ecke[k])
    }
    /// Metres from the corner, along both sides.
    pub fn ab_ecke(&self, p: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|k| p[k] - self.ecke[k])
    }
    /// The same counted in the middles of fields: 0 is the middle of the first one.
    pub fn in_feldern(&self, p: [f32; 2]) -> [f32; 2] {
        self.ab_ecke(p).map(|v| v - 0.5)
    }
    /// Metres beyond the rim, below zero on the land.
    pub fn jenseits(&self, p: [f32; 2]) -> f32 {
        let n = self.n as f32;
        self.ab_ecke(p).iter().map(|v| (-v).max(v - n)).fold(f32::MIN, f32::max)
    }
    /// Where a corner of the fields lies, of which there is one more each way.
    pub fn eckpunkt(&self, x: usize, z: usize) -> [f32; 2] {
        [x as f32 + self.ecke[0], z as f32 + self.ecke[1]]
    }
    /// The tile under a place.
    pub fn kachel(&self, p: [f32; 2]) -> Option<usize> {
        self.feld(p).map(|f| f / self.n / KACHEL * (self.n / KACHEL) + f % self.n / KACHEL)
    }
    /// The tiles that lie within `r` metres of a place, corners and all.
    pub fn um(&self, p: [f32; 2], r: f32) -> impl Iterator<Item = usize> + use<> {
        let b = self.n / KACHEL;
        let [x, z] = self.ab_ecke(p);
        let k = |v: f32| ((v / KACHEL as f32).max(0.) as usize).min(b - 1);
        let [x0, x1, z0, z1] = [k(x - r), k(x + r), k(z - r), k(z + r)];
        (z0..=z1).flat_map(move |z| (x0..=x1).map(move |x| z * b + x))
    }
    pub fn kachelmitte(&self, k: usize) -> [f32; 2] {
        let b = self.n / KACHEL;
        [0, 1].map(|i| ([k % b, k / b][i] as f32 + 0.5) * KACHEL as f32 + self.ecke[i])
    }
}
/// Some tiles of the land, row by row.
pub type Kacheln = BTreeSet<usize>;
pub fn alle(n: usize) -> Kacheln {
    (0..(n / KACHEL).pow(2)).collect()
}
/// Every field of a tile.
pub fn felder(n: usize, k: usize, mut tu: impl FnMut(usize)) {
    let b = n / KACHEL;
    for z in k / b * KACHEL..(k / b + 1) * KACHEL {
        (z * n + k % b * KACHEL..z * n + (k % b + 1) * KACHEL).for_each(&mut tu);
    }
}
/// The part of a map that shows this tile, so many bytes a field.
pub fn ausschnitt(daten: &[u8], n: usize, je: usize, k: usize) -> Vec<u8> {
    let b = n / KACHEL;
    let (x, z) = (k % b * KACHEL, k / b * KACHEL);
    (z..z + KACHEL).flat_map(|z| &daten[(z * n + x) * je..(z * n + x + KACHEL) * je]).copied().collect()
}

/// What the windows throw on the ground comes from whoever builds the houses.
static LICHT: Mutex<Option<Raster<[u8; 1]>>> = Mutex::new(None);
pub fn fenster_werfen(licht: Raster<[u8; 1]>) {
    *LICHT.lock().unwrap_or_else(|e| e.into_inner()) = Some(licht);
}
pub(crate) fn fensterlicht() -> Option<Raster<[u8; 1]>> {
    LICHT.lock().unwrap_or_else(|e| e.into_inner()).take()
}

/// A picture of which single squares can be painted anew.
pub struct Karte {
    bild: Gd<Texture2D>,
    rid: Option<Rid>,
    art: Format,
}
fn auf_dem_chip(tu: impl FnOnce(&mut Gd<godot::classes::RenderingDevice>) + Send + 'static) {
    let tu = Mutex::new(Some(tu));
    let ruf = Callable::from_sync_fn("male", move |_| {
        if let (Some(tu), Some(mut chip)) = (tu.lock().ok().and_then(|mut t| t.take()), RenderingServer::singleton().get_rendering_device()) {
            tu(&mut chip);
        }
    });
    RenderingServer::singleton().call_on_render_thread(&ruf);
}
fn vorlage(art: Format, breit: u32, hoch: u32) -> Gd<RdTextureFormat> {
    let mut f = RdTextureFormat::new_gd();
    f.set_format(if art == Format::R8 { DataFormat::R8_UNORM } else { DataFormat::R8G8B8A8_UNORM });
    f.set_width(breit);
    f.set_height(hoch);
    f.set_usage_bits(TextureUsageBits::SAMPLING_BIT | TextureUsageBits::CAN_COPY_FROM_BIT | TextureUsageBits::CAN_COPY_TO_BIT);
    f
}
impl Karte {
    /// `daten` in full, one byte a point for `Format::R8`, else four.
    pub fn neu(art: Format, breit: usize, hoch: usize, daten: &[u8]) -> Self {
        let daten = PackedByteArray::from(daten);
        if let Some(mut chip) = RenderingServer::singleton().get_rendering_device() {
            let rid = chip.texture_create_ex(&vorlage(art, breit as u32, hoch as u32), &RdTextureView::new_gd()).data(&array![&daten]).done();
            let mut bild = Texture2Drd::new_gd();
            bild.set_texture_rd_rid(rid);
            return Self { bild: bild.upcast(), rid: Some(rid), art };
        }
        // Without a picture nobody paints it anew either.
        let bild = Image::create_from_data(breit as i32, hoch as i32, false, art, &daten).and_then(|b| ImageTexture::create_from_image(&b));
        Self { bild: bild.unwrap_or_default().upcast(), rid: None, art }
    }
    pub fn bild(&self) -> Variant {
        self.bild.to_variant()
    }
    fn je(&self) -> usize {
        if self.art == Format::R8 { 1 } else { 4 }
    }
    /// Single tiles of a map of the whole land with so many points a metre.
    pub fn male_kacheln(&self, n: usize, punkte: usize, stuecke: Vec<(usize, Vec<u8>)>) {
        let (b, k) = (n / KACHEL, KACHEL * punkte);
        self.male([k, k], stuecke.into_iter().map(|(t, d)| ([t % b * k, t / b * k], d)).collect());
    }
    /// All of them in one piece.
    pub fn male_ganz<'a>(&self, n: usize, punkte: usize, stuecke: impl Iterator<Item = (usize, &'a [u8])>) {
        let (b, k, je) = (n / KACHEL, KACHEL * punkte, self.je());
        let mut ganz = vec![0; (n * punkte).pow(2) * je];
        for (t, d) in stuecke {
            for (z, reihe) in d.chunks_exact(k * je).enumerate() {
                let ab = ((t / b * k + z) * n * punkte + t % b * k) * je;
                ganz[ab..ab + k * je].copy_from_slice(reihe);
            }
        }
        self.male([n * punkte; 2], vec![([0, 0], ganz)]);
    }
    /// Lays pieces of the same size over it, each at its upper left point.
    pub fn male(&self, mass: [usize; 2], stuecke: Vec<([usize; 2], Vec<u8>)>) {
        let (Some(ziel), false) = (self.rid, stuecke.is_empty()) else { return };
        let (art, [b, h]) = (self.art, mass.map(|m| m as u32));
        auf_dem_chip(move |chip| {
            let gross = Vector3::new(b as f32, h as f32, 1.);
            for ([x, y], daten) in stuecke {
                let stueck = chip.texture_create_ex(&vorlage(art, b, h), &RdTextureView::new_gd()).data(&array![&PackedByteArray::from(daten)]).done();
                chip.texture_copy(stueck, ziel, Vector3::ZERO, Vector3::new(x as f32, y as f32, 0.), gross, 0, 0, 0, 0);
                chip.free_rid(stueck);
            }
        });
    }
}
/// Memory of the chip that goes back once this is dropped.
struct Rest(Rid);
impl Drop for Rest {
    fn drop(&mut self) {
        if let Some(chip) = RenderingServer::singleton().get_rendering_device() {
            crate::linse::gib_frei(&chip, self.0);
        }
    }
}
impl Drop for Karte {
    /// When another land moves in, the old ground is drawn once more: its maps stay a moment longer than it does.
    fn drop(&mut self) {
        let Some(rest) = self.rid.map(Rest) else { return };
        let baum = godot::classes::Engine::singleton().get_main_loop().and_then(|l| l.try_cast::<godot::classes::SceneTree>().ok());
        if let Some(mut wecker) = baum.map(|mut b| b.create_timer(0.5)) {
            // The clock lets go of it when it rings, or when the game ends before.
            wecker.connect(
                "timeout",
                &Callable::from_fn("rest", move |_| {
                    let _ = &rest;
                }),
            );
        }
    }
}

/// The tile a land begins with, counted from the origin.
fn erste(g: Gegend) -> [i32; 2] {
    debug_assert!(g.ecke.iter().all(|k| k.rem_euclid(KACHEL as f32) == 0.), "{:?}", g.ecke);
    g.ecke.map(|k| k as i32 / KACHEL as i32)
}
/// Four points a metre, but only in tiles where something was painted. Counted in points from the origin, wherever the land has
/// its corner: that lies on the edge of a tile.
#[derive(Clone)]
pub struct Raster<T> {
    leer: T,
    /// The first tile of the land each way, and how many there are.
    von: [i32; 2],
    breit: i32,
    kacheln: BTreeMap<(i32, i32), Vec<T>>,
}
impl<T: Copy + PartialEq> Raster<T> {
    pub fn neu(g: Gegend, leer: T) -> Self {
        Self { leer, von: erste(g), breit: (g.n / KACHEL) as i32, kacheln: BTreeMap::new() }
    }
    /// Every point of this box in metres, with its place.
    pub fn kasten(&mut self, von: [f32; 2], bis: [f32; 2], mut tu: impl FnMut([f32; 2], &mut T)) {
        let punkt = |v: [f32; 2]| [0, 1].map(|k| ((v[k] * R as f32).floor() as i32).clamp(self.von[k] * K, (self.von[k] + self.breit) * K - 1));
        let ([x0, z0], [x1, z1]) = (punkt(von), punkt(bis));
        for b in z0.div_euclid(K)..=z1.div_euclid(K) {
            for a in x0.div_euclid(K)..=x1.div_euclid(K) {
                let k = self.kacheln.entry((a, b)).or_insert_with(|| vec![self.leer; (K * K) as usize]);
                for z in z0.max(b * K)..=z1.min(b * K + K - 1) {
                    for x in x0.max(a * K)..=x1.min(a * K + K - 1) {
                        let o = [x, z].map(|v| (v as f32 + 0.5) / R as f32);
                        tu(o, &mut k[((z - b * K) * K + x - a * K) as usize]);
                    }
                }
            }
        }
    }
    pub fn hole(&self, x: i32, z: i32) -> T {
        self.kacheln.get(&(x.div_euclid(K), z.div_euclid(K))).map_or(self.leer, |k| k[(z.rem_euclid(K) * K + x.rem_euclid(K)) as usize])
    }
    /// What lies at a place.
    pub fn bei(&self, p: [f32; 2]) -> T {
        let [x, z] = p.map(|v| (v * R as f32).floor() as i32);
        self.hole(x, z)
    }
    /// Everything painted, with the same point of another map.
    pub fn mit<U: Copy + PartialEq>(&mut self, b: &Raster<U>, mut tu: impl FnMut(&mut T, U)) {
        for (ort, von) in &b.kacheln {
            let k = self.kacheln.entry(*ort).or_insert_with(|| vec![self.leer; (K * K) as usize]);
            k.iter_mut().zip(von).for_each(|(a, b)| tu(a, *b));
        }
    }
    /// The tiles that show anything, those among them too that only see it over the edge.
    fn beruehrt(&self) -> BTreeSet<(i32, i32)> {
        let mut da = BTreeSet::new();
        for (&(a, b), k) in &self.kacheln {
            let voll = |x: i32, z: i32| k[(z * K + x) as usize] != self.leer;
            if !k.iter().any(|v| *v != self.leer) {
                continue;
            }
            da.insert((a, b));
            for (u, v) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                let streif = |d: i32| match d {
                    -1 => 0..RAND,
                    0 => 0..K,
                    _ => K - RAND..K,
                };
                let drin = |t: i32, k: usize| (self.von[k]..self.von[k] + self.breit).contains(&t);
                if drin(a + u, 0) && drin(b + v, 1) && streif(v).any(|z| streif(u).any(|x| voll(x, z))) {
                    da.insert((a + u, b + v));
                }
            }
        }
        da
    }
}
/// A page of a map: its tile and a hand's breadth around it.
fn seite<const B: usize>(r: &Raster<[u8; B]>, (a, b): (i32, i32)) -> Vec<u8> {
    let mut aus = Vec::with_capacity((SEITE * SEITE) as usize * B);
    for z in b * K - RAND..b * K + K + RAND {
        for x in a * K - RAND..a * K + K + RAND {
            aus.extend(r.hole(x, z));
        }
    }
    aus
}

/// The four fine maps of the ground.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fein {
    /// Yards, beds and quarries, see `boden::grundriss`.
    Grund,
    /// Metres inside of paving, gravel and a dug bed, see strasse.rs.
    Strassen,
    /// What the windows throw on the ground.
    Licht,
    /// Where grass lies flat.
    Liegt,
}
const FEINE: [(Fein, &str, usize); 4] = [(Fein::Grund, "grund", 4), (Fein::Strassen, "strassen", 4), (Fein::Licht, "lichtkarte", 1), (Fein::Liegt, "liegt", 1)];
/// Lays the fine maps side by side in pages: each tile that has something on any of them gets one, and all the others share the first, which is
/// empty. The same page holds the same tile on all four. See seiten.gdshaderinc.
pub struct Seiten {
    gegend: Gegend,
    karten: [Karte; 4],
    /// Rows of pages there is room for.
    hoch: usize,
    tafel: Karte,
    wo: HashMap<(i32, i32), usize>,
    frei: Vec<usize>,
    /// Which tiles each map needs, and what lies on their pages there.
    braucht: [BTreeSet<(i32, i32)>; 4],
    inhalt: [HashMap<(i32, i32), Vec<u8>>; 4],
    /// Whoever looks at them, and whether the maps had to grow since.
    gebunden: RefCell<Vec<Gd<ShaderMaterial>>>,
    gewachsen: bool,
}
fn atlas(hoch: usize) -> [Karte; 4] {
    let (b, h) = (REIHE * SEITE as usize, hoch * SEITE as usize);
    FEINE.map(|(_, _, je)| Karte::neu(if je == 1 { Format::R8 } else { Format::RGBA8 }, b, h, &vec![0; b * h * je]))
}
impl Seiten {
    pub fn neu(gegend: Gegend) -> Self {
        // A valley has 64 tiles, and a village covers half of them.
        let hoch = 3;
        let k = gegend.n / KACHEL;
        let s = Self {
            gegend,
            karten: atlas(hoch),
            hoch,
            tafel: Karte::neu(Format::RGBA8, k, k, &vec![0; k * k * 4]),
            wo: HashMap::new(),
            frei: (1..hoch * REIHE).rev().collect(),
            braucht: Default::default(),
            inhalt: Default::default(),
            gebunden: Default::default(),
            gewachsen: false,
        };
        let mut rs = RenderingServer::singleton();
        rs.global_shader_parameter_set("landweite", &(gegend.n as f32).to_variant());
        rs.global_shader_parameter_set("landecke", &Vector2::from_array(gegend.ecke).to_variant());
        GEZEIGT.iter().zip([gegend.n as i32, gegend.ecke[0] as i32, gegend.ecke[1] as i32]).for_each(|(k, v)| k.store(v, Ordering::Relaxed));
        rs.global_shader_parameter_set("seitentafel", &s.tafel.bild());
        s.sag_mass();
        s
    }
    fn sag_mass(&self) {
        let mass = Vector2::new(1. / (REIHE as f32 * SEITE as f32), 1. / (self.hoch as f32 * SEITE as f32));
        RenderingServer::singleton().global_shader_parameter_set("seitenmass", &mass.to_variant());
    }
    /// Gives a material the maps, by the names the shaders know them by.
    pub fn binde(&self, m: &Gd<ShaderMaterial>) {
        self.reiche(&mut m.clone());
        self.gebunden.borrow_mut().push(m.clone());
    }
    fn reiche(&self, m: &mut Gd<ShaderMaterial>) {
        FEINE.iter().zip(&self.karten).for_each(|(f, k)| m.set_shader_parameter(f.1, &k.bild()));
    }
    /// The maps may have grown while something was laid on them.
    pub fn nachreichen(&mut self) {
        if std::mem::take(&mut self.gewachsen) {
            self.gebunden.borrow_mut().iter_mut().for_each(|m| self.reiche(m));
        }
    }
    fn platz(s: usize) -> [usize; 2] {
        [s % REIHE, s / REIHE].map(|k| k * SEITE as usize)
    }
    fn wachse(&mut self) {
        let alt = self.hoch * REIHE;
        self.hoch *= 2;
        self.frei.extend((alt..self.hoch * REIHE).rev());
        self.karten = atlas(self.hoch);
        for (k, inhalt) in self.karten.iter().zip(&self.inhalt) {
            k.male([SEITE as usize; 2], inhalt.iter().filter_map(|(t, d)| Some((Self::platz(*self.wo.get(t)?), d.clone()))).collect());
        }
        self.sag_mass();
        self.gewachsen = true;
    }
    /// One of the maps as it looks from now on. Only pages that have changed go to the chip.
    pub fn lege<const B: usize>(&mut self, was: Fein, r: &Raster<[u8; B]>) {
        let nr = was as usize;
        debug_assert_eq!(FEINE[nr].2, B);
        let da = r.beruehrt();
        let mut tafel = false;
        // First what needs none any more, so that its page is free again.
        let alt = std::mem::replace(&mut self.braucht[nr], da);
        let mut leeren = vec![];
        for t in alt.iter().filter(|t| !self.braucht[nr].contains(t)) {
            self.inhalt[nr].remove(t);
            if self.braucht.iter().any(|b| b.contains(t)) {
                leeren.push(*t);
            } else if let Some(s) = self.wo.remove(t) {
                self.frei.push(s);
                leeren.push(*t);
                tafel = true;
            }
        }
        for t in self.braucht[nr].clone() {
            if self.wo.contains_key(&t) {
                continue;
            }
            if self.frei.is_empty() {
                self.wachse();
            }
            let Some(s) = self.frei.pop() else { break };
            self.wo.insert(t, s);
            tafel = true;
            // Whatever lay there before on the other maps.
            for (i, k) in self.karten.iter().enumerate().filter(|k| k.0 != nr) {
                k.male([SEITE as usize; 2], vec![(Self::platz(s), vec![0; (SEITE * SEITE) as usize * FEINE[i].2])]);
            }
        }
        let mut neu = vec![];
        for t in leeren.iter().filter_map(|t| self.wo.get(t)) {
            neu.push((Self::platz(*t), vec![0; (SEITE * SEITE) as usize * B]));
        }
        for &t in &self.braucht[nr] {
            let Some(&s) = self.wo.get(&t) else { continue };
            let d = seite(r, t);
            if self.inhalt[nr].get(&t) != Some(&d) {
                neu.push((Self::platz(s), d.clone()));
                self.inhalt[nr].insert(t, d);
            }
        }
        self.karten[nr].male([SEITE as usize; 2], neu);
        if tafel {
            let (k, von) = (self.gegend.n / KACHEL, erste(self.gegend));
            let mut d = vec![0; k * k * 4];
            for (&(a, b), &s) in &self.wo {
                let i = (b - von[1]) as usize * k + (a - von[0]) as usize;
                (d[i * 4], d[i * 4 + 1]) = ((s % REIHE) as u8, (s / REIHE) as u8);
            }
            self.tafel.male([k, k], vec![([0, 0], d)]);
        }
    }
}

#[cfg(test)]
mod proben {
    use super::*;
    #[test]
    fn felder_und_kacheln_auf_jeder_groesse() {
        for n in [256, 1024] {
            let h = n as f32 / 2.;
            for ecke in [[-h, -h], [-64., -h - 32.]] {
                let g = Gegend { n, ecke };
                for f in [0, n - 1, n * n / 2 + 7, n * n - 1] {
                    assert_eq!(g.feld(g.ort(f)), Some(f));
                    assert_eq!(g.feld(g.im_land(g.auf_der_karte(g.ort(f)))), Some(f));
                }
                assert_eq!(g.feld([ecke[0] - 0.1, ecke[1]]), None);
                assert_eq!(g.im_land([0.5, 0.5]), ecke.map(|v| v + h));
                assert_eq!(g.kachel([ecke[0] + 33., ecke[1] + 1.]), Some(1));
                assert_eq!(g.kachel([ecke[0] + 1., ecke[1] + 33.]), Some(n / KACHEL));
                assert_eq!(g.kachel(g.kachelmitte(n / KACHEL + 3)), Some(n / KACHEL + 3));
                assert_eq!(g.um(g.kachelmitte(0), 17.).collect::<Vec<_>>(), [0, 1, n / KACHEL, n / KACHEL + 1]);
                assert_eq!((g.jenseits(ecke), g.jenseits([ecke[0] + 5., ecke[1] - 9.]), g.jenseits(g.im_land([0.5, 0.5]))), (0., 9., -h));
            }
        }
    }
    #[test]
    fn was_ueber_den_rand_schaut_bekommt_der_nachbar_auch() {
        let mut r = Raster::neu(Gegend::TAL, [0u8]);
        r.kasten([10., 10.], [11., 11.], |_, p| *p = [9]);
        assert_eq!(r.beruehrt().into_iter().collect::<Vec<_>>(), [(0, 0)]);
        r.kasten([31.6, 10.], [31.7, 10.1], |_, p| *p = [7]);
        assert_eq!(r.beruehrt().into_iter().collect::<Vec<_>>(), [(0, 0), (1, 0)]);
        // The neighbour's page begins with it.
        let s = seite(&r, (1, 0));
        assert_eq!(s[((RAND + 40) * SEITE + RAND - 2) as usize], 7);
        assert_eq!(r.bei([31.65, 10.05]), [7]);
    }
    #[test]
    fn ein_kasten_ueber_den_rand_des_landes_bleibt_darin() {
        let mut r = Raster::neu(Gegend::TAL, 0i32);
        let mut n = 0;
        r.kasten([120., 120.], [150., 150.], |p, v| {
            assert!(p[0] < 128. && p[1] < 128.);
            *v += 1;
            n += 1;
        });
        assert_eq!(n, 32 * 32);
        assert_eq!(r.hole(511, 511), 1);
    }
    #[test]
    fn ein_land_neben_der_mitte_hat_auch_seinen_rand() {
        let mut r = Raster::neu(Gegend { n: 1024, ecke: [-320., -704.] }, [0u8]);
        r.kasten([-400., -10.], [-319.9, -9.9], |p, v| {
            assert!(p[0] > -320.);
            *v = [5];
        });
        assert_eq!(r.bei([-319.95, -9.95]), [5]);
        r.kasten([703.8, 319.8], [900., 900.], |_, v| *v = [6]);
        assert_eq!(r.beruehrt().into_iter().collect::<Vec<_>>(), [(-10, -1), (21, 9)]);
    }
}
