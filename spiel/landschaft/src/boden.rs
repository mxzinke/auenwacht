use crate::{Belag, Flaeche, netz::Netz, stoff};
use godot::classes::{Image, ImageTexture, MeshInstance3D, ShaderMaterial, geometry_instance_3d::ShadowCastingSetting, image::Format};
use godot::prelude::*;
use regeln::{Land, N, Ware, Welt, land::rauschen};

const KACHEL: usize = 32;
const R: usize = 4;
const B: usize = N * R;
const BREITE: usize = N / KACHEL;

pub struct Aenderung {
    felder: Vec<bool>,
    pub kacheln: u64,
}
impl Aenderung {
    fn neu(alt: &[f32], neu: &[f32]) -> Self {
        let mut a = Self { felder: vec![false; N * N], kacheln: 0 };
        for (i, (vor, nach)) in alt.iter().zip(neu).enumerate() {
            if vor == nach {
                continue;
            }
            let (x, z) = (i % (N + 1), i / (N + 1));
            for v in z.saturating_sub(1)..=z.min(N - 1) {
                for u in x.saturating_sub(1)..=x.min(N - 1) {
                    a.felder[v * N + u] = true;
                }
            }
            // Adjacent vertices share the slope used by both sides of a seam.
            for v in z.saturating_sub(2) / KACHEL..=(z + 1).min(N - 1) / KACHEL {
                for u in x.saturating_sub(2) / KACHEL..=(x + 1).min(N - 1) / KACHEL {
                    a.kacheln |= 1 << (v * BREITE + u);
                }
            }
        }
        a
    }
    pub fn kachel(p: [f32; 2]) -> u64 {
        Land::feld(p).map_or(0, |i| 1 << ((i / N / KACHEL) * BREITE + (i % N) / KACHEL))
    }
    pub fn hier(&self, p: [f32; 2]) -> bool {
        Land::feld(p).is_some_and(|i| self.felder[i])
    }
}
struct Stueck {
    grund: Gd<MeshInstance3D>,
    fluss: Gd<MeshInstance3D>,
}

pub struct Boden {
    gestalt: u32,
    hoehe: Vec<f32>,
    stuecke: Vec<Stueck>,
    erde: Gd<ShaderMaterial>,
    see: Gd<ShaderMaterial>,
    spiegel: Vec<u8>,
    stand: u32,
    vorrat: Vec<u16>,
    schatten: Vec<u8>,
    daten: Vec<u8>,
    wege: Gd<ImageTexture>,
    ufer: Gd<ImageTexture>,
    grund: Gd<ImageTexture>,
}
fn bild(b: usize, daten: &[u8]) -> Gd<Image> {
    Image::create_from_data(b as i32, b as i32, false, Format::RGBA8, &PackedByteArray::from(daten)).unwrap()
}

impl Boden {
    pub fn neu(eltern: &mut Gd<Node3D>, welt: &Welt) -> Self {
        let land = &welt.land;
        let daten = vec![0; N * N * 4];
        let wege = ImageTexture::create_from_image(&bild(N, &daten)).unwrap();
        let ufer = ImageTexture::create_from_image(&bild(N, &daten)).unwrap();
        let grund = ImageTexture::create_from_image(&bild(B, &vec![0; B * B * 4])).unwrap();
        let mut erde = stoff("boden", &["wiese", "erde", "kies", "pflaster", "windbild", "streu"]);
        let mut licht = load::<ImageTexture>("res://natur/lichtkarte.tres");
        licht.set_image(&Image::create_empty(B as i32, B as i32, false, Format::R8).unwrap());
        erde.set_shader_parameter("lichtkarte", &licht.to_variant());
        erde.set_shader_parameter("tal", &(land.tal as i32).to_variant());
        let mut see = stoff("wasser", &["windbild", "kies"]);
        see.set_shader_parameter("ufer", &ufer.to_variant());
        let mut s = Self {
            gestalt: land.gestalt,
            hoehe: land.hoehe.clone(),
            stuecke: vec![],
            erde: erde.clone(),
            see,
            spiegel: vec![],
            stand: 0,
            vorrat: vec![],
            schatten: vec![0; B * B * 4],
            daten,
            wege,
            ufer,
            grund,
        };
        if land.tal == 2 {
            rinnen(land, &mut s.daten);
        }
        s.zeige(welt, true);
        s.binde(&mut erde);
        for i in 0..BREITE * BREITE {
            let mut k = || {
                let mut k = MeshInstance3D::new_alloc();
                k.set_cast_shadows_setting(ShadowCastingSetting::OFF);
                eltern.add_child(&k);
                k
            };
            s.stuecke.push(Stueck { grund: k(), fluss: k() });
            s.baue(land, i);
        }
        berge(eltern, land);
        s
    }
    fn baue(&mut self, land: &Land, nr: usize) {
        let (i, j) = (nr % BREITE * KACHEL, nr / BREITE * KACHEL);
        let mut boden = Netz::default();
        let mut wasser = Netz::default();
        let mut ufer = false;
        for z in j..=j + KACHEL {
            for x in i..=i + KACHEL {
                let (u, v) = (x as f32 - 128., z as f32 - 128.);
                let h = land.hoehe[z * (N + 1) + x];
                let n = Vector3::new(land.y([u - 1., v]) - land.y([u + 1., v]), 2., land.y([u, v - 1.]) - land.y([u, v + 1.])).normalized();
                let uv = Vector2::new(u, v);
                let a = boden.punkt(Vector3::new(u, h, v), n, Color::WHITE, uv);
                wasser.punkt(Vector3::new(u, 0., v), Vector3::UP, Color::WHITE, Vector2::new(h, 0.));
                if x > i && z > j {
                    let oben = a - (KACHEL + 1) as i32;
                    boden.viereck(oben - 1, oben, a, a - 1);
                    // The water plane can only show where a corner meets it.
                    let k = z * (N + 1) + x;
                    if [k, k - 1, k - N - 1, k - N - 2].iter().any(|&i| land.hoehe[i] <= 0.) {
                        wasser.viereck(oben - 1, oben, a, a - 1);
                        ufer = true;
                    }
                }
            }
        }
        let k = &mut self.stuecke[nr];
        k.grund.set_mesh(&boden.fertig(&self.erde));
        k.fluss.set_visible(ufer);
        if ufer {
            k.fluss.set_mesh(&wasser.fertig(&self.see));
        }
    }
    pub fn ebnen(&mut self, land: &Land) -> Option<Aenderung> {
        if self.gestalt == land.gestalt {
            return None;
        }
        self.gestalt = land.gestalt;
        let a = Aenderung::neu(&self.hoehe, &land.hoehe);
        self.hoehe.clone_from(&land.hoehe);
        for nr in 0..self.stuecke.len() {
            if a.kacheln & (1 << nr) != 0 {
                self.baue(land, nr);
            }
        }
        let mut neu = false;
        for (i, &aktiv) in a.felder.iter().enumerate() {
            if aktiv {
                let h = ((land.y(Land::ort(i)) + 1.) * 32.) as u8;
                neu |= self.spiegel[4 * i] != h;
                self.spiegel[4 * i] = h;
            }
        }
        if neu {
            self.ufer.update(&bild(N, &self.spiegel));
        }
        Some(a)
    }
    pub fn rinne(&self, p: [f32; 2]) -> bool {
        Land::feld(p).is_some_and(|i| (90..190).contains(&self.daten[i * 4 + 3]))
    }
    pub fn wald(&self, p: [f32; 2]) -> bool {
        Land::feld(p).is_some_and(|i| self.daten[i * 4 + 2] > 114)
    }
    pub fn binde(&self, m: &mut Gd<ShaderMaterial>) {
        m.set_shader_parameter("wege", &self.wege.to_variant());
        m.set_shader_parameter("erze", &self.ufer.to_variant());
        m.set_shader_parameter("grund", &self.grund.to_variant());
    }
    pub fn zeige(&mut self, welt: &Welt, gerodet: bool) {
        let land = &welt.land;
        let vorrat = welt.adern.iter().map(|a| a.menge);
        let schurf = !self.vorrat.iter().copied().eq(vorrat.clone());
        if schurf || gerodet || self.stand != land.stand {
            self.aktualisiere(land, gerodet);
        }
        if schurf || gerodet {
            self.vorrat.clear();
            self.vorrat.extend(vorrat);
            // Red and blue carry the heights and crowns reflected in the lake.
            let mut ufer = self.daten.clone();
            for (i, p) in ufer.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                p[0] = ((land.y(Land::ort(i)) + 1.) * 32.) as u8;
                p[1] = 0;
                p[3] = 0;
            }
            for a in &welt.adern {
                let kanal = match a.was {
                    Ware::Eisen => 1,
                    Ware::Kohle => 3,
                    _ => continue,
                };
                let [x, z] = a.ort.map(|v| v + 127.5);
                let radius = 6. + 3. * (a.menge as f32 / 160.).min(1.);
                let kraft = (a.menge as f32 / 32.).min(1.).sqrt();
                for j in (z - radius) as usize..=((z + radius) as usize).min(N - 1) {
                    for i in (x - radius) as usize..=((x + radius) as usize).min(N - 1) {
                        let d = (i as f32 - x).hypot(j as f32 - z) / radius;
                        let k = rauschen(i as f32 * 0.39, j as f32 * 0.39, 32971);
                        ufer[(j * N + i) * 4 + kanal] = ((1.1 - d + (k - 0.52) * 0.64) * kraft * 306.) as u8;
                    }
                }
            }
            self.ufer.update(&bild(N, &ufer));
            self.spiegel = ufer;
        }
    }
    fn aktualisiere(&mut self, land: &Land, gerodet: bool) {
        self.stand = land.stand;
        for (i, p) in self.daten.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            // A softer transverse profile leaves room for the two wheel ruts.
            let mut tritt = land.pfad[i];
            if i >= N && i + N < N * N && i % N > 0 && i % N < N - 1 {
                tritt = tritt * 0.52 + (land.pfad[i - 1] + land.pfad[i + 1] + land.pfad[i - N] + land.pfad[i + N]) * 0.12;
            }
            p[0] = (255. * tritt) as u8;
            p[1] = if land.belag[i] { 255 } else { 0 };
            if gerodet {
                p[2] = 0;
                if land.fels[i] {
                    p[3] = 255;
                }
            }
        }
        if gerodet {
            for b in &land.baeume {
                if b.gefaellt.is_some() {
                    continue;
                }
                let r = 3.2 + b.wuchs * 3.5;
                let [x, z] = b.ort.map(|v| v + 127.5);
                for j in ((z - r) as usize)..=((z + r) as usize).min(N - 1) {
                    for i in ((x - r) as usize)..=((x + r) as usize).min(N - 1) {
                        // One crown can shade the grass, only overlapping crowns make a forest.
                        let d = ((i as f32 - x).powi(2) + (j as f32 - z).powi(2)) / (r * r);
                        let a = &mut self.daten[(j * N + i) * 4 + 2];
                        *a = a.saturating_add((76. * b.wuchs * (1. - d).max(0.).powi(2)) as u8);
                    }
                }
            }
        }
        self.wege.update(&bild(N, &self.daten));
    }
    // The alpha channel holds contact shade outside the cultivated beds.
    pub fn abdunkeln(&mut self, ort: Vector3, radius: f32, kraft: f32) {
        let x = (ort.x + 128.) * R as f32 - 0.5;
        let z = (ort.z + 128.) * R as f32 - 0.5;
        let r = radius * R as f32;
        for j in (z - r) as usize..=((z + r) as usize).min(B - 1) {
            for i in (x - r) as usize..=((x + r) as usize).min(B - 1) {
                let t = 1. - ((x - i as f32).powi(2) + (z - j as f32).powi(2)) / (r * r);
                let a = &mut self.schatten[(j * B + i) * 4 + 3];
                *a = (*a).max((t * kraft * 255.) as u8);
            }
        }
    }
    pub fn flaechen(&mut self, liste: &[Flaeche], stege: &[Flaeche]) {
        let mut d = self.schatten.clone();
        for (nr, f) in liste.iter().chain(stege).enumerate() {
            let (s, c) = f.dreh.sin_cos();
            let [x, z] = f.ort.map(|v| (v + 128.) * R as f32 - 0.5);
            let r = (f.mass[0].hypot(f.mass[1]) * 0.5 + 1.) * R as f32;
            for j in (z - r) as usize..=((z + r) as usize).min(B - 1) {
                for i in (x - r) as usize..=((x + r) as usize).min(B - 1) {
                    let (u, v) = ((i as f32 - x) / R as f32, (j as f32 - z) / R as f32);
                    let a = u * c - v * s;
                    let (dx, dz) = (a.abs() - f.mass[0] * 0.5, (v * c + u * s).abs() - f.mass[1] * 0.5);
                    let abstand = if nr >= liste.len() {
                        dx.max(dz) - 0.25
                    } else if f.art == Belag::Hof {
                        let ecke = f.mass[0].min(f.mass[1]) * 0.37;
                        let (x, z) = (dx + ecke, dz + ecke);
                        let rand = regeln::land::rauschen(u * 1.17, v * 1.17, 19) - 0.5;
                        x.max(z).min(0.) + x.max(0.).hypot(z.max(0.)) - ecke + rand * 0.71
                    } else {
                        dx.max(dz)
                    };
                    let p = &mut d[(j * B + i) * 4..][..4];
                    let decke = ((0.45 - abstand) * 340.) as u8;
                    if decke <= p[0] {
                        continue;
                    }
                    let (beet, kies) = match f.art {
                        Belag::Acker { .. } | Belag::Beet { .. } => (255, 0),
                        Belag::Bruch => (0, 255),
                        Belag::Weide => (0, 0),
                        Belag::Markt => (0, 75),
                        Belag::Hof => (0, 0),
                    };
                    let rille = if beet > 0 {
                        ((0.5 + 0.5 * (a * std::f32::consts::TAU / 0.65).cos()) * 255.) as u8
                    } else if f.art == Belag::Hof {
                        ((1. - abstand.abs() * 1.62) * 168.) as u8
                    } else {
                        0
                    };
                    if f.art == Belag::Weide {
                        p[2] = decke.min(40);
                    } else {
                        p.copy_from_slice(&[decke, beet, kies, rille]);
                    }
                }
            }
        }
        self.grund.update(&bild(B, &d));
    }
}

// The first ring shares every boundary vertex with the playable terrain.
fn berge(eltern: &mut Gd<Node3D>, land: &Land) {
    let stein = if land.tal == 2 { 1. } else { 0. };
    let mut m = stoff("berg", &["windbild", "wiese"]);
    m.set_shader_parameter("fels", &stein.to_variant());
    let punkt = |x: f32, z: f32| {
        let d = (x.abs().max(z.abs()) - 128.).max(0.);
        let nah = land.y([x, z]);
        let kamm = rauschen(x / 32., z / 32., 511) + 0.4 * rauschen(x / 12., z / 12., 739);
        let h = 8. + (29. + stein * 15.) * kamm + 0.07 * d;
        let f = (d / 28.).min(1.);
        Vector3::new(x, nah + (h - nah) * f * f * (3. - 2. * f), z)
    };
    for achse in [Vector3::RIGHT, Vector3::BACK, Vector3::LEFT, Vector3::FORWARD] {
        let seite = achse.cross(Vector3::UP);
        for k in -4..4 {
            let mut n = Netz::default();
            for (j, d) in
                [0., 1., 2., 4., 6., 8., 11., 14., 17., 20., 24., 29., 35., 42., 51., 62., 76., 94., 116., 149., 190., 245., 315.].into_iter().enumerate()
            {
                for i in 0..=32 {
                    let p = (achse + seite * ((k * 32 + i) as f32 / 128.)) * (128. + d);
                    let h = |u: f32, v: f32| punkt(p.x + u, p.z + v).y;
                    let normale = Vector3::new(h(-1., 0.) - h(1., 0.), 2., h(0., -1.) - h(0., 1.)).normalized();
                    let a = n.punkt(punkt(p.x, p.z), normale, Color::WHITE, Vector2::new(p.x, p.z));
                    if j > 0 && i > 0 {
                        n.viereck(a - 34, a - 33, a, a - 1);
                    }
                }
            }
            let mut k = MeshInstance3D::new_alloc();
            k.set_mesh(&n.fertig(&m));
            k.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            eltern.add_child(&k);
        }
    }
}

// Trace runoff downhill to draw dry gravel beds without changing the simulation.
fn rinnen(land: &Land, daten: &mut [u8]) {
    let hoehe: Vec<_> = (0..N * N).map(|i| land.y(Land::ort(i))).collect();
    let mut ordnung: Vec<_> = (0..N * N).collect();
    ordnung.sort_unstable_by(|&a, &b| hoehe[b].total_cmp(&hoehe[a]));
    let mut wasser = vec![0u32; N * N];
    for i in ordnung {
        if i < N || i >= N * N - N || i % N == 0 || i % N == N - 1 || hoehe[i] < 1.1 {
            continue;
        }
        if hoehe[i] > 9. {
            wasser[i] += 1;
        }
        if wasser[i] == 0 {
            continue;
        }
        let nachbarn = [i - N - 1, i - N, i - N + 1, i - 1, i + 1, i + N - 1, i + N, i + N + 1];
        let j = nachbarn.into_iter().min_by(|&a, &b| hoehe[a].total_cmp(&hoehe[b])).unwrap();
        if hoehe[j] < hoehe[i] {
            wasser[j] += wasser[i];
        }
        let staerke = ((wasser[i] as f32 - 34.) * 2.).clamp(0., 172.) as u8;
        daten[i * 4 + 3] = staerke;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bewegt(x: usize, z: usize) -> Aenderung {
        let vorher = vec![0.; (N + 1) * (N + 1)];
        let mut nachher = vorher.clone();
        nachher[z * (N + 1) + x] = 0.5;
        Aenderung::neu(&vorher, &nachher)
    }
    #[test]
    fn kachelgrenze_teilt_die_neigung() {
        let a = bewegt(128, 128);
        assert_eq!(a.kacheln.count_ones(), 4);
        for x in [-0.5, 0.5] {
            for z in [-0.5, 0.5] {
                assert!(a.hier([x, z]));
                assert_ne!(a.kacheln & Aenderung::kachel([x, z]), 0);
            }
        }
        assert!(!a.hier([1.5, 0.5]));
        assert_eq!(bewegt(129, 116).kacheln.count_ones(), 2);
        assert_eq!(bewegt(150, 152).kacheln.count_ones(), 1);
    }
    #[test]
    fn aeusserste_ecken_bleiben_in_der_karte() {
        for ecke in [0, N] {
            let a = bewegt(ecke, ecke);
            assert_eq!(a.kacheln.count_ones(), 1);
            assert_eq!(a.felder.iter().filter(|&&b| b).count(), 1);
        }
    }
    #[test]
    fn rinnen_liegen_nur_im_trockenen() {
        let land = Land::neu(44);
        let mut daten = vec![0; N * N * 4];
        rinnen(&land, &mut daten);
        let bett: Vec<_> = daten.chunks_exact(4).enumerate().filter(|(_, p)| p[3] > 90).collect();
        assert!(!bett.is_empty());
        assert!(bett.iter().all(|(i, _)| land.y(Land::ort(*i)) >= 1.1));
    }
}
