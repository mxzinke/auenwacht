use crate::{
    Belag, Flaeche,
    netz::Netz,
    pfade::{Karten, M, Quelle, karten},
    stoff,
    strasse::{Strassen, frisch},
};
use godot::classes::{Image, ImageTexture, MeshInstance3D, Shader, ShaderMaterial, geometry_instance_3d::ShadowCastingSetting, image::Format};
use godot::prelude::*;
use regeln::{Art, Land, N, Ware, Welt, land::rauschen, tal::Talart};
use std::{sync::Arc, sync::mpsc, time::Instant};

/// So much more worn than at the last painting, and a way is painted again.
const SPRUNG: f32 = 0.03;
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
    /// The river beyond the map.
    draussen: Vec<Gd<MeshInstance3D>>,
    erde: Gd<ShaderMaterial>,
    /// The ground for all weathers, for dry ones and for dry days, see boden.gdshaderinc.
    schnitte: [Gd<Shader>; 3],
    schnitt: usize,
    see: Gd<ShaderMaterial>,
    /// The same lake under ice, and whether it is the one that shows.
    eis: Gd<ShaderMaterial>,
    verzug: Gd<ImageTexture>,
    gefroren: bool,
    eisstand: (regeln::wetter::Eis, f32),
    spiegel: Vec<u8>,
    stand: u32,
    vorrat: Vec<u16>,
    schatten: Arc<Vec<u8>>,
    daten: Vec<u8>,
    wege: Gd<ImageTexture>,
    garten: Gd<ImageTexture>,
    wild: Arc<Vec<[f32; 2]>>,
    /// The next map of the ways, drawn beside the game.
    zeichner: Option<mpsc::Receiver<Karten>>,
    gezeichnet: Option<Instant>,
    faellig: bool,
    /// People have walked since. Their ways are painted again once one can see it.
    begangen: bool,
    /// The ways and streets as they were painted last.
    gemalt: (Vec<f32>, Vec<u8>),
    waldgrund: Option<Arc<Vec<[u8; 2]>>>,
    ufer: Gd<ImageTexture>,
    erze: Gd<ImageTexture>,
    bauten: Vec<(u32, Art, [f32; 2], f32, bool)>,
    /// Places and tops of castle and church, see `hochbauten`.
    hoch: Option<Vec<([f32; 2], f32)>>,
    wehen: Gd<MeshInstance3D>,
    pulver: Gd<ShaderMaterial>,
    neu: bool,
    /// Pictures so far, as long as it matters.
    gezeigt: u8,
    garten_neu: Option<Vec<u8>>,
    /// The snow drifts while they grow: how many houses are done.
    wehenbau: Option<(usize, Netz)>,
    grund: Gd<ImageTexture>,
    /// The next map of the yards and beds, and what it shall show after that.
    grundmaler: Option<mpsc::Receiver<Vec<u8>>>,
    grundriss: Option<[Vec<Flaeche>; 2]>,
    strassen: Strassen,
    /// Where something lies in the grass, and what of it is on the map: place and reach in eighths of a metre.
    liegt: Gd<ImageTexture>,
    gelegt: Vec<[i16; 3]>,
    legezeit: Option<Instant>,
    /// Fields under the stretches that are being laid.
    frisch: Vec<usize>,
}
fn bild(b: usize, daten: &[u8]) -> Gd<Image> {
    Image::create_from_data(b as i32, b as i32, false, Format::RGBA8, &PackedByteArray::from(daten)).unwrap()
}
/// Spots of flat grass, full in the middle and gone at their reach.
fn druck(orte: &[[i16; 3]]) -> Gd<Image> {
    let mut d = vec![0u8; B * B];
    for o in orte {
        let [x, z, r] = o.map(|v| v as f32 / 8. * R as f32);
        let (x, z) = (x + 128. * R as f32 - 0.5, z + 128. * R as f32 - 0.5);
        for j in (z - r).max(0.) as usize..=((z + r).max(0.) as usize).min(B - 1) {
            for i in (x - r).max(0.) as usize..=((x + r).max(0.) as usize).min(B - 1) {
                let t = 1. - (x - i as f32).hypot(z - j as f32) / r;
                let p = &mut d[j * B + i];
                *p = (*p).max((t * 3. * 255.).clamp(0., 255.) as u8);
            }
        }
    }
    Image::create_from_data(B as i32, B as i32, false, Format::R8, &PackedByteArray::from(d.as_slice())).unwrap()
}
/// How late every field freezes, in quarters of a centimetre.
fn eiskarte(land: &Land) -> Gd<Image> {
    let d: Vec<u8> = land.eis.iter().map(|v| (v * 4.) as u8).collect();
    Image::create_from_data(N as i32, N as i32, false, Format::R8, &PackedByteArray::from(d.as_slice())).unwrap()
}

impl Boden {
    pub fn neu(eltern: &mut Gd<Node3D>, welt: &Welt) -> Self {
        let land = &welt.land;
        let daten = vec![0; N * N * 4];
        let wege = ImageTexture::create_from_image(&bild(M, &vec![0; M * M * 4])).unwrap();
        let garten = ImageTexture::create_from_image(&bild(N, &daten)).unwrap();
        let ufer = ImageTexture::create_from_image(&bild(N, &daten)).unwrap();
        crate::atem::atme();
        let grund = ImageTexture::create_from_image(&bild(B, &vec![0; B * B * 4])).unwrap();
        let liegt = ImageTexture::create_from_image(&druck(&[])).unwrap();
        crate::atem::atme();
        let mut erde = stoff("boden", &["wiese", "erde", "kies", "pflaster", "pflasterlage", "feld", "gestein", "wellen", "streu"]);
        // Last of all that is solid: under houses, walls and people the chip then has nothing left to paint.
        erde.set_render_priority(1);
        crate::atem::atme();
        let mut licht = load::<ImageTexture>("res://natur/lichtkarte.tres");
        licht.set_image(&Image::create_empty(B as i32, B as i32, false, Format::R8).unwrap());
        erde.set_shader_parameter("lichtkarte", &licht.to_variant());
        erde.set_shader_parameter("baeche", &hat_bach(land).to_variant());
        // A tint for grass and water of each character, and how much of the ground is peat and heather.
        let ton = match land.talart() {
            _ if land.wesen.einfahrt.is_none() => Vector4::new(1., 1., 1., 0.),
            Talart::Auental => Vector4::new(1., 1., 1., 0.),
            Talart::Weiherfeld => Vector4::new(1.09, 1.03, 0.92, 0.),
            Talart::Steingrund => Vector4::new(0.92, 0.95, 1.02, 0.),
            Talart::Flusstal => Vector4::new(0.93, 1.06, 0.94, 0.),
            Talart::Moor => Vector4::new(1.08, 0.94, 0.86, 1.),
        };
        godot::classes::RenderingServer::singleton().global_shader_parameter_set("talton", &ton.to_variant());
        crate::atem::atme();
        let mut see = stoff("wasser", &["wellen", "feld"]);
        // Before smoke, mist and splashes, which hang above it.
        see.set_render_priority(-100);
        see.set_shader_parameter("ufer", &ufer.to_variant());
        let mut eis = stoff("eis", &["wellen", "feld"]);
        eis.set_render_priority(-100);
        crate::atem::atme();
        let verzug = ImageTexture::create_from_image(&eiskarte(land)).unwrap();
        eis.set_shader_parameter("ufer", &ufer.to_variant());
        eis.set_shader_parameter("verzug", &verzug.to_variant());
        eis.set_shader_parameter("eisbild", &load::<godot::classes::Texture2D>("res://natur/eis.png").to_variant());
        crate::atem::atme();
        let schnitte = if hat_bach(land) && land.laeufe.is_empty() && land.wesen.furten.is_empty() { ["boden_gemalt"; 3] } else { ["boden", "boden_trocken", "boden_heiter"] };
        let schnitte = schnitte.map(|n| load::<Shader>(&format!("res://natur/{n}.gdshader")));
        // Small pieces deep in the ground, so that the first frost and the first change of weather find their shaders ready.
        let mut n = Netz::default();
        let ecken = [[0., 0.], [1., 0.], [1., 1.]].map(|[x, z]| n.punkt(Vector3::new(x, 0., z), Vector3::UP, Color::WHITE, Vector2::ZERO));
        n.dreieck(ecken[0], ecken[1], ecken[2]);
        for stoff in std::iter::once(eis.clone()).chain(schnitte.iter().map(|s| {
            let mut m = erde.duplicate_resource();
            m.set_shader(s);
            m
        })) {
            let mut probe = MeshInstance3D::new_alloc();
            probe.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            probe.set_mesh(&n.fertig(&stoff));
            probe.set_position(Vector3::DOWN * 40.);
            eltern.add_child(&probe);
        }
        let mut wehen = MeshInstance3D::new_alloc();
        wehen.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        eltern.add_child(&wehen);
        crate::atem::atme();
        let wilde: Vec<usize> = (0..N).collect();
        let wilde = crate::atem::viele(&wilde, |j| (0..N).map(|i| wild(land, Land::ort(j * N + i))).collect::<Vec<_>>()).concat();
        let mut s = Self {
            bauten: vec![],
            hoch: None,
            wehen,
            pulver: stoff("pulver", &["windbild"]),
            neu: true,
            gezeigt: 0,
            garten_neu: None,
            wehenbau: None,
            erze: ImageTexture::create_from_image(&bild(N, &daten)).unwrap(),
            gestalt: land.gestalt,
            hoehe: land.hoehe.clone(),
            stuecke: vec![],
            draussen: vec![],
            erde: erde.clone(),
            schnitte,
            schnitt: 0,
            see,
            eis,
            verzug,
            gefroren: false,
            eisstand: Default::default(),
            spiegel: vec![],
            stand: 0,
            vorrat: vec![],
            schatten: Arc::new(vec![0; B * B * 4]),
            daten,
            wege,
            liegt,
            gelegt: vec![],
            legezeit: None,
            garten,
            wild: Arc::new(wilde),
            zeichner: None,
            gezeichnet: None,
            faellig: true,
            begangen: false,
            gemalt: Default::default(),
            waldgrund: None,
            ufer,
            grund,
            grundmaler: None,
            grundriss: None,
            strassen: Strassen::neu(eltern),
            frisch: vec![],
        };
        if hat_bach(land) {
            s.daten.iter_mut().skip(3).step_by(4).zip(&land.bach).for_each(|(d, b)| *d = *b);
        }
        crate::atem::atme();
        s.zeige(welt, true, 0., 0);
        crate::atem::atme();
        s.binde(&mut erde);
        crate::atem::atme();
        let kacheln = crate::atem::viele(&(0..BREITE * BREITE).collect::<Vec<_>>(), |i| Self::kachel(&s.daten, land, *i));
        for (i, netze) in kacheln.into_iter().enumerate() {
            let mut k = || {
                let mut k = MeshInstance3D::new_alloc();
                k.set_cast_shadows_setting(ShadowCastingSetting::OFF);
                eltern.add_child(&k);
                k
            };
            s.stuecke.push(Stueck { grund: k(), fluss: k() });
            s.setze(i, netze);
            crate::atem::atme();
        }
        baeche(eltern, land);
        s.draussen = berge(eltern, land, &s);
        s
    }
    /// How deep the brook is at a corner. Rounded off over the corners around it: water knows no stairs.
    fn nass(daten: &[u8], x: usize, z: usize) -> f32 {
        let ecke = |x: usize, z: usize| {
            let i = z.min(N - 1) * N + x.min(N - 1);
            [i, i.saturating_sub(1), i.saturating_sub(N), i.saturating_sub(N + 1)].into_iter().map(|j| daten[4 * j + 3]).filter(|w| *w < 190).max().unwrap_or(0) as f32 / 172.
        };
        let mut summe = 0.;
        for (dz, a) in [(0, 1.), (1, 2.), (2, 1.)] {
            for (dx, b) in [(0, 1.), (1, 2.), (2, 1.)] {
                summe += a * b * ecke((x + dx).saturating_sub(1), (z + dz).saturating_sub(1));
            }
        }
        (summe / 16. * 1.22).min(1.)
    }
    fn baue(&mut self, land: &Land, nr: usize) {
        let netze = Self::kachel(&self.daten, land, nr);
        self.setze(nr, netze);
    }
    /// Ground and water of one tile in plain numbers.
    fn kachel(daten: &[u8], land: &Land, nr: usize) -> [Netz; 2] {
        let (i, j) = (nr % BREITE * KACHEL, nr / BREITE * KACHEL);
        let mut boden = Netz::default();
        let mut wasser = Netz::default();
        let mut nass = std::collections::HashMap::new();
        let fliesst = hat_bach(land);
        for z in j..=j + KACHEL {
            for x in i..=i + KACHEL {
                let (u, v) = (x as f32 - 128., z as f32 - 128.);
                let h = land.hoehe[z * (N + 1) + x];
                let y = |u: f32, v: f32| sohle([u, v], land.y([u, v]));
                let n = Vector3::new(y(u - 1., v) - y(u + 1., v), 2., y(u, v - 1.) - y(u, v + 1.)).normalized();
                let uv = Vector2::new(u, v);
                let bach = if fliesst { Self::nass(daten, x, z) } else { 0. };
                let a = boden.punkt(Vector3::new(u, sohle([u, v], h), v), n, Color::from_rgb(bach, 0., 0.), uv);
                if x > i && z > j {
                    let oben = a - (KACHEL + 1) as i32;
                    boden.viereck(oben - 1, oben, a, a - 1);
                    // The water plane can only show where a corner meets it.
                    let ecken = [[x - 1, z - 1], [x, z - 1], [x, z], [x - 1, z]];
                    if ecken.iter().any(|[x, z]| land.hoehe[z * (N + 1) + x] <= 0.) {
                        // Only corners it needs: while water is in sight, or its box is, the chip copies the whole picture for it.
                        let e = ecken.map(|[x, z]| {
                            let (p, h) = ([x as f32 - 128., z as f32 - 128.], land.hoehe[z * (N + 1) + x]);
                            *nass.entry([x, z]).or_insert_with(|| wasser.punkt(Vector3::new(p[0], 0., p[1]), Vector3::UP, stroemung(land, p, h), Vector2::new(h, sohle(p, h))))
                        });
                        wasser.viereck(e[0], e[1], e[2], e[3]);
                    }
                }
            }
        }
        [boden, wasser]
    }
    fn setze(&mut self, nr: usize, [boden, wasser]: [Netz; 2]) {
        let k = &mut self.stuecke[nr];
        k.grund.set_mesh(&boden.fertig(&self.erde));
        k.fluss.set_visible(!wasser.leer());
        if !wasser.leer() {
            k.fluss.set_mesh(&wasser.fertig(if self.gefroren { &self.eis } else { &self.see }));
            crate::vorab::wasser(&k.fluss, &wasser);
        }
    }
    pub fn ebnen(&mut self, land: &Land) -> Option<Aenderung> {
        if self.gestalt == land.gestalt {
            return None;
        }
        self.gestalt = land.gestalt;
        self.neu = true;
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
            self.verzug.update(&eiskarte(land));
            self.ufer.update(&bild(N, &self.spiegel));
        }
        Some(a)
    }
    pub fn licht(&mut self, licht: &crate::licht::Licht) {
        for m in [&mut self.see, &mut self.eis] {
            m.set_shader_parameter("strahl", &licht.strahl.to_variant());
        }
    }
    /// Ice comes and goes with the rules; as long as there is none, the lake is drawn without a thought of it.
    fn gefrieren(&mut self, welt: &Welt) {
        let da = welt.eis.dick > 0.;
        if da != self.gefroren {
            self.gefroren = da;
            let stoff = if da { &self.eis } else { &self.see };
            for mut m in self.stuecke.iter().map(|s| &s.fluss).chain(&self.draussen).filter_map(|s| s.get_mesh()?.try_cast::<godot::classes::ArrayMesh>().ok()) {
                m.surface_set_material(0, stoff);
            }
        }
        let glatt = welt.bahn.as_ref().map_or(0., |b| b.glatt);
        if !da || self.eisstand == (welt.eis, glatt) {
            return;
        }
        self.eisstand = (welt.eis, glatt);
        self.eis.set_shader_parameter("dicke", &welt.eis.dick.to_variant());
        self.eis.set_shader_parameter("tau", &welt.eis.tau.to_variant());
        self.eis.set_shader_parameter("glatt", &glatt.to_variant());
        if let Some(b) = &welt.bahn {
            let [an, aus] = [b.punkt(0.3, 0.), b.punkt(8.4, 0.)];
            self.eis.set_shader_parameter("bahn", &Vector4::new(an[0], an[1], aus[0], aus[1]).to_variant());
        }
    }
    /// Ground, eaves and ridges by the metre: the lake mirrors them, and the rain ends on them.
    pub fn daecher(&self) -> &Gd<ImageTexture> {
        &self.ufer
    }
    pub fn binde(&self, m: &mut Gd<ShaderMaterial>) {
        m.set_shader_parameter("wege", &self.wege.to_variant());
        m.set_shader_parameter("liegt", &self.liegt.to_variant());
        m.set_shader_parameter("garten", &self.garten.to_variant());
        m.set_shader_parameter("feld", &load::<godot::classes::Texture2D>("res://natur/feld.png").to_variant());
        m.set_shader_parameter("erze", &self.erze.to_variant());
        m.set_shader_parameter("grund", &self.grund.to_variant());
        m.set_shader_parameter("strassen", &self.strassen.bild());
    }
    /// What castle and church really cover. Until that is known, their whole plot counts as one roof.
    pub fn hochbauten(&mut self, orte: Vec<([f32; 2], f32)>) {
        self.hoch = Some(orte);
        self.bauten.clear();
    }
    pub fn zeige(&mut self, welt: &Welt, gerodet: bool, schnee: f32, schnitt: usize) {
        let land = &welt.land;
        if schnitt != self.schnitt {
            self.schnitt = schnitt;
            self.erde.set_shader(&self.schnitte[schnitt]);
        }
        self.gezeigt = (self.gezeigt + 1).min(3);
        self.gefrieren(welt);
        self.grundmalen();
        self.druecken(welt);
        let bau = !self.bauten.iter().copied().eq(haeuser(welt));
        if bau {
            self.bauten.clear();
            self.bauten.extend(haeuser(welt));
            self.neu = true;
        }
        if self.neu {
            self.wehenbau = Some((0, Netz::default()));
            self.neu = false;
        }
        // The drifts at walls and fences, a few in every picture.
        if schnee > 0.
            && let Some((i, n)) = &mut self.wehenbau
        {
            let anfang = crate::profil::faden();
            let bereit = self.gezeigt < 2 || *i == self.bauten.len() && !crate::profil::genug();
            while *i < self.bauten.len() && (self.gezeigt < 2 || crate::profil::faden() - anfang < 1.) {
                let (_, art, ort, dreh, fertig) = self.bauten[*i];
                if fertig && matches!(art, Art::Mauer | Art::Acker | Art::Weide) {
                    wehe(n, land, art, ort, dreh);
                }
                *i += 1;
            }
            // Handing them over gets a picture of its own.
            if bereit {
                let (_, n) = self.wehenbau.take().unwrap();
                if self.bauten.iter().any(|b| matches!(b.1, Art::Mauer | Art::Acker | Art::Weide)) {
                    self.wehen.set_mesh(&n.fertig(&self.pulver));
                } else {
                    self.wehen.set_mesh(godot::obj::Gd::null_arg());
                }
            }
        }
        self.wehen.set_visible(schnee > 0.);
        let vorrat = welt.adern.iter().map(|a| a.menge);
        let schurf = !self.vorrat.iter().copied().eq(vorrat.clone());
        if schurf || gerodet || self.stand != land.stand {
            self.aktualisiere(land, gerodet);
        }
        self.faellig |= bau;
        self.strassen.verschneit(schnee);
        self.strassen.zeige(welt, self.gezeichnet.is_none());
        let neu = frisch(welt);
        if neu != self.frisch {
            self.frisch = neu;
            self.faellig = true;
        }
        self.zeichne(land);
        if bau || gerodet {
            // Red and blue carry the heights and crowns reflected in the lake.
            let mut ufer = self.daten.clone();
            for (i, p) in ufer.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                p[0] = ((land.y(Land::ort(i)) + 1.) * 32.) as u8;
                p[1] = 0;
                p[3] = 0;
            }
            for &(_, art, ort, dreh, _) in self.bauten.iter().filter(|b| b.4) {
                let genau = self.hoch.is_some() && (art == Art::Burg || art.burgteil() || art == Art::Stadtkirche);
                if !matches!(art, Art::Acker | Art::Weide) && !genau {
                    dach(&mut ufer, art, ort, dreh);
                }
            }
            for ([x, z], y) in self.hoch.iter().flatten() {
                let (i, j) = ((x + 128.) as usize, (z + 128.) as usize);
                if i < N && j < N {
                    let p = &mut ufer[4 * (j * N + i)..][..4];
                    // Two parts of the castle may share a metre.
                    p[1] = p[1].max(((y - land.y([*x, *z])) * 16.) as u8);
                    p[3] = p[1];
                }
            }
            self.ufer.update(&bild(N, &ufer));
            self.spiegel = ufer;
        }
        if schurf {
            self.vorrat.clear();
            self.vorrat.extend(vorrat);
            let mut erze = vec![0; 4 * N * N];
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
                        erze[(j * N + i) * 4 + kanal] = ((1.1 - d + (k - 0.52) * 0.64) * kraft * 306.) as u8;
                    }
                }
            }
            self.erze.update(&bild(N, &erze));
        }
    }
    fn aktualisiere(&mut self, land: &Land, gerodet: bool) {
        self.stand = land.stand;
        self.begangen = true;
        if gerodet {
            self.faellig = true;
            self.waldgrund = None;
        }
        for (i, p) in self.daten.as_chunks_mut::<4>().0.iter_mut().enumerate() {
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
    }
    pub fn ruht(&self) -> bool {
        !self.faellig && self.zeichner.is_none() && self.grundriss.is_none() && self.grundmaler.is_none() && self.strassen.ruht()
    }
    // Smoothing takes some milliseconds: the first time one waits for it, later it runs beside the game.
    fn zeichne(&mut self, land: &Land) {
        if let Some(neu) = self.zeichner.as_ref().and_then(|z| z.try_recv().ok()) {
            self.zeichner = None;
            self.wege.update(&bild(M, &neu.wege));
            // Unless a tree has fallen while it was being painted.
            if !self.faellig {
                self.waldgrund = Some(neu.grund);
            }
            // The other map in the next picture, a millisecond or two each.
            self.garten_neu = Some(neu.garten);
            return;
        }
        if let Some(g) = self.garten_neu.take() {
            self.garten.update(&bild(N, &g));
            return;
        }
        if crate::profil::genug() && self.gezeichnet.is_some() {
            return;
        }
        let noch = |t: f32| self.gezeichnet.is_some_and(|g| g.elapsed().as_secs_f32() < t);
        if !(self.faellig || self.begangen) || self.zeichner.is_some() || noch(1.5) {
            return;
        }
        if !self.faellig && noch(20.) {
            // Every footstep wears a little. It is painted before anybody could see the way jump.
            let (pfad, belag) = &self.gemalt;
            self.begangen = *belag != land.belag || pfad.iter().zip(&land.pfad).any(|(a, b)| (a - b).abs() > SPRUNG);
            if !self.begangen {
                return;
            }
        }
        (self.faellig, self.begangen) = (false, false);
        self.gemalt = (land.pfad.clone(), land.belag.clone());
        let mut belag = land.belag.clone();
        self.frisch.iter().for_each(|&f| belag[f] = belag[f].max(1));
        let q = Quelle {
            pfad: land.pfad.clone(),
            belag,
            daten: self.daten.clone(),
            haeuser: self.bauten.iter().filter(|b| !matches!(b.1, Art::Mauer | Art::Weide | Art::Acker)).map(|b| (b.2, b.3, b.1.plan().mass)).collect(),
            wild: self.wild.clone(),
            grund: self.waldgrund.clone(),
        };
        if self.gezeichnet.replace(Instant::now()).is_none() {
            self.lege(&crate::atem::viele(&[q], karten)[0]);
            return;
        }
        let (hin, her) = mpsc::channel();
        self.zeichner = Some(her);
        std::thread::spawn(move || hin.send(karten(&q)));
    }
    fn lege(&mut self, k: &Karten) {
        self.wege.update(&bild(M, &k.wege));
        crate::atem::atme();
        self.garten.update(&bild(N, &k.garten));
    }
    /// What the meadow asks of the ground: under trees and in gullies grows something else, and what stands there darkens it.
    pub(crate) fn fuer_die_saat(&self) -> (Vec<u8>, Arc<Vec<u8>>) {
        (self.daten.clone(), self.schatten.clone())
    }
    pub(crate) fn beschatten(&mut self, schatten: Arc<Vec<u8>>) {
        self.schatten = schatten;
    }
    /// Painting takes long: only before the first picture one waits for it.
    pub fn flaechen(&mut self, liste: &[Flaeche], stege: &[Flaeche]) {
        if self.gezeigt < 2 {
            let (schatten, daten) = (&self.schatten, &self.daten);
            let neu = crate::atem::viele(&[()], |_| grundriss(schatten.to_vec(), daten, liste, stege));
            self.grund.update(&bild(B, &neu[0]));
        } else {
            self.grundriss = Some([liste.to_vec(), stege.to_vec()]);
        }
    }
    /// Grass lies flat under whatever was put down in it, and under whoever lies there.
    fn druecken(&mut self, welt: &Welt) {
        if self.legezeit.is_some_and(|t| t.elapsed().as_secs_f32() < 0.4) {
            return;
        }
        self.legezeit = Some(Instant::now());
        let mut neu = vec![];
        let mut hin = |[x, z]: [f32; 2], r: f32| neu.push([x * 8., z * 8., r * 8.].map(|v| v.round() as i16));
        let lang = |o: [f32; 2], w: f32, l: f32| [o[0] + l * w.sin(), o[1] + l * w.cos()];
        for d in welt.dinge.iter().filter(|d| d.hoch == 0.) {
            // Trunks and boards lie across.
            let quer: &[f32] = if matches!(d.ware, regeln::Ware::Stamm | regeln::Ware::Bretter) { &[-0.9, 0., 0.9] } else { &[0.] };
            quer.iter().for_each(|&l| hin(lang(d.ort, d.dreh + std::f32::consts::FRAC_PI_2, l), 0.85));
        }
        for t in welt.tragen.iter().filter(|t| t.da && t.hub < 0.5) {
            [-1., -0.5, 0., 0.5, 1.].iter().for_each(|l| hin(lang(t.ort, t.blick, l * regeln::trage::HOLM), 0.7));
        }
        for m in welt.leute.iter().filter(|m| !m.fort && m.drin.is_none() && matches!(m.haltung, regeln::Haltung::Liegen | regeln::Haltung::Tot)) {
            [-0.6, 0., 0.6].iter().for_each(|&l| hin(lang(m.ort, m.blick, l), 0.45));
        }
        for r in welt.requisiten.iter().filter(|r| r.bei == regeln::requisit::Bei::Boden && r.tempo == 0.) {
            hin(r.ort, 0.45);
        }
        for b in welt.banden.iter().filter(|b| b.hort.summe() > 0) {
            welt.hortlage(b).into_iter().for_each(|(_, o, _)| hin(o, 0.7));
        }
        // Nothing grows up between the boards of a threshing floor.
        for (o, w) in welt.bauten.iter().filter(|b| b.hof_steht == regeln::bauen::ALLES).filter_map(|b| b.tenne.as_ref()?.ort) {
            let (s, c) = w.sin_cos();
            for (x, z) in [-1.8, -0.6, 0.6, 1.8].into_iter().flat_map(|x| [-1.4, -0.47, 0.47, 1.4].map(|z| (x, z))) {
                hin([o[0] + x * c + z * s, o[1] - x * s + z * c], 1.1);
            }
        }
        neu.sort_unstable();
        neu.dedup();
        if neu != self.gelegt {
            self.liegt.update(&druck(&neu));
            self.gelegt = neu;
        }
    }
    fn grundmalen(&mut self) {
        if let Some(neu) = self.grundmaler.as_ref().and_then(|z| z.try_recv().ok()) {
            self.grundmaler = None;
            self.grund.update(&bild(B, &neu));
        }
        if self.grundmaler.is_some() {
            return;
        }
        let Some([liste, stege]) = self.grundriss.take() else { return };
        let (schatten, daten) = (self.schatten.clone(), self.daten.clone());
        let (hin, her) = mpsc::channel();
        self.grundmaler = Some(her);
        std::thread::spawn(move || hin.send(grundriss(schatten.to_vec(), &daten, &liste, &stege)));
    }
}
/// The bed of the lake as one sees it: a shelf of gravel that is broad here and narrow there, and only then the deep.
/// The rules know nothing of it, for them the water is as deep as it always was.
pub fn sohle(p: [f32; 2], h: f32) -> f32 {
    if h >= 0. {
        return h;
    }
    let stufe = |a: f32, b: f32, x: f32| {
        let t = ((x - a) / (b - a)).clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    let flach = 0.75 - 0.53 * stufe(0.35, 0.62, rauschen(p[0] / 9., p[1] / 9., 8101));
    h * (flach + (1. - flach) * stufe(0.35, 2., -h))
}
/// Water runs over the ground somewhere, not only in lakes.
pub fn hat_bach(land: &Land) -> bool {
    land.wesen.baeche || !land.wesen.furten.is_empty()
}
/// Which way the river runs and how fast: red and green the direction, blue the speed. White is still water.
fn stroemung(land: &Land, p: [f32; 2], h: f32) -> Color {
    let nah = |w: &&[[f32; 3]]| (w[0][0] - p[0]).abs().max((w[0][1] - p[1]).abs()) < 26.;
    if land.wesen.fluss.is_empty() || h > 0.8 {
        return Color::WHITE;
    }
    // Every stretch around has its say, so that the current bends as one piece.
    let (mut v, mut breit, mut summe) = (Vector2::ZERO, 0., 0.);
    for w in land.wesen.fluss.windows(2).filter(nah) {
        let weit = regeln::abstand([w[0][0], w[0][1]], p);
        let g = (-(weit / 8.).powi(2)).exp();
        v += Vector2::new(w[1][0] - w[0][0], w[1][1] - w[0][1]) * g;
        breit += w[0][2] * g;
        summe += g;
    }
    let im = land.wesen.zum_fluss(p);
    if summe < 0.05 || im > 4. {
        return Color::WHITE;
    }
    let v = v.normalized();
    Color::from_rgba(v.x * 0.5 + 0.5, v.y * 0.5 + 0.5, (4.6 * summe / breit).clamp(0.2, 1.) * (1. - im / 4.).clamp(0., 1.), 0.)
}
/// The water of the brooks, in short pieces, so that only what is seen is drawn.
fn baeche(eltern: &mut Gd<Node3D>, land: &Land) {
    let mut stoff = stoff("bach", &["wellen", "feld"]);
    stoff.set_render_priority(-99);
    for lauf in land.laeufe.iter().filter(|l| l.len() > 2) {
        let ganz = lauf.len() - 1;
        for von in (0..ganz).step_by(28) {
            let bis = (von + 28).min(ganz);
            let mut n = Netz::default();
            for k in von..=bis {
                let (vor, q, nach) = (lauf[k.saturating_sub(2)], lauf[k], lauf[(k + 2).min(ganz)]);
                let d = Vector3::new(nach[0] - vor[0], 0., nach[1] - vor[1]);
                let weit = d.length().max(0.1);
                let d = d / weit;
                let fall = ((vor[2] - nach[2]) / weit * 1.6).clamp(0., 1.);
                // Fades out where it has become lake, and seeps out of the ground at the spring.
                let ende = if lauf[ganz][2] < 0.05 { ((ganz - k) as f32 / 4.).min(1.) } else { 1. };
                let farbe = Color::from_rgba(d.x * 0.5 + 0.5, d.z * 0.5 + 0.5, fall, ende.min(k as f32 / 5.));
                for s in [-1., -0.5, 0., 0.5, 1.] {
                    let x = s * (q[3] + 0.75);
                    let a = n.punkt(Vector3::new(q[0] + d.z * x, q[2].max(0.012), q[1] - d.x * x), Vector3::UP, farbe, Vector2::new(x, k as f32));
                    if k > von && s > -1. {
                        n.viereck(a - 6, a - 5, a, a - 1);
                    }
                }
            }
            let mut k = MeshInstance3D::new_alloc();
            k.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            k.set_mesh(&n.fertig(&stoff));
            crate::vorab::wasser(&k, &n);
            eltern.add_child(&k);
        }
    }
}
/// The alpha channel holds contact shade outside the cultivated beds.
pub(crate) fn abdunkeln(schatten: &mut Arc<Vec<u8>>, ort: Vector3, radius: f32, kraft: f32) {
    let x = (ort.x + 128.) * R as f32 - 0.5;
    let z = (ort.z + 128.) * R as f32 - 0.5;
    let r = radius * R as f32;
    let schatten = Arc::make_mut(schatten);
    for j in (z - r) as usize..=((z + r) as usize).min(B - 1) {
        for i in (x - r) as usize..=((x + r) as usize).min(B - 1) {
            let t = 1. - ((x - i as f32).powi(2) + (z - j as f32).powi(2)) / (r * r);
            let a = &mut schatten[(j * B + i) * 4 + 3];
            *a = (*a).max((t * kraft * 255.) as u8);
        }
    }
}
/// How dark it is under the trees, 0 to 1.
pub(crate) fn wald(daten: &[u8], p: [f32; 2]) -> f32 {
    Land::feld(p).map_or(0., |i| f32::from(daten[i * 4 + 2]) / 255.)
}
pub(crate) fn rinne(daten: &[u8], p: [f32; 2]) -> bool {
    Land::feld(p).is_some_and(|i| (90..190).contains(&daten[i * 4 + 3]))
}
/// Where the grass of a meadow is trodden away, in its own metres: middle and half its size. At the trough, in the gate and under
/// the roof of the sheep. One more line is one more bare spot.
const WEIDE_KAHL: [([f32; 2], [f32; 2]); 3] = [([3.756, 3.583], [1.7, 0.95]), ([0., 6.5], [1.35, 1.5]), ([-3.514, -4.044], [2.2, 1.4])];
/// How far it is to the next of them, less than nothing inside.
pub(crate) fn kahl(p: [f32; 2]) -> f32 {
    let weit = |&(m, h): &([f32; 2], [f32; 2])| {
        let ecke = 0.8 * h[0].min(h[1]);
        let [x, z] = [0, 1].map(|i| (p[i] - m[i]).abs() - h[i] + ecke);
        x.max(z).min(0.) + x.max(0.).hypot(z.max(0.)) - ecke
    };
    WEIDE_KAHL.iter().map(weit).fold(9., f32::min)
}
fn grundriss(mut d: Vec<u8>, daten: &[u8], liste: &[Flaeche], stege: &[Flaeche]) -> Vec<u8> {
    for (nr, f) in liste.iter().chain(stege).enumerate() {
        let (s, c) = f.dreh.sin_cos();
        let [x, z] = f.ort.map(|v| (v + 128.) * R as f32 - 0.5);
        let r = (f.mass[0].hypot(f.mass[1]) * 0.5 + 1.5) * R as f32;
        for j in (z - r) as usize..=((z + r) as usize).min(B - 1) {
            for i in (x - r) as usize..=((x + r) as usize).min(B - 1) {
                let (u, v) = ((i as f32 - x) / R as f32, (j as f32 - z) / R as f32);
                let a = u * c - v * s;
                let (dx, dz) = (a.abs() - f.mass[0] * 0.5, (v * c + u * s).abs() - f.mass[1] * 0.5);
                let [q0, q1] = [i, j].map(|k| (k as f32 + 0.5) / R as f32 - 128.);
                let abstand = if nr >= liste.len() {
                    dx.max(dz) - 0.25
                } else if matches!(f.art, Belag::Hof | Belag::Burghof | Belag::Gasse | Belag::Saum) {
                    let ecke = f.mass[0].min(f.mass[1]) * if f.art == Belag::Burghof { 0.5 } else { 0.37 };
                    let (x, z) = (dx + ecke, dz + ecke);
                    let rand = regeln::land::rauschen(u * 1.17, v * 1.17, 19) - 0.5;
                    x.max(z).min(0.) + x.max(0.).hypot(z.max(0.)) - ecke + rand * 0.71
                } else if f.art == Belag::Bruch {
                    // Rubble is not laid out along a line: it thins out, in tongues, and the turf comes in between.
                    let ecke = f.mass[0].min(f.mass[1]) * 0.3;
                    let (x, z) = (dx + ecke, dz + ecke);
                    let zunge = 1.7 * (regeln::land::rauschen(q0 * 0.62, q1 * 0.62, 23) - 0.5) + 0.9 * (regeln::land::rauschen(q0 * 1.9, q1 * 1.9, 29) - 0.5);
                    0.45 - (0.45 - (x.max(z).min(0.) + x.max(0.).hypot(z.max(0.)) - ecke + zunge - 0.25)) * 0.5
                } else {
                    dx.max(dz)
                };
                let p = &mut d[(j * B + i) * 4..][..4];
                let decke = if f.art == Belag::Saum { ((0.45 - abstand) * 120.).min(166.) } else { (0.45 - abstand) * 340. } as u8;
                let q = [i, j].map(|k| (k as f32 + 0.5) / R as f32 - 128.);
                if decke <= p[0] || f.art == Belag::Gasse && [[1.3, 0.], [-1.3, 0.], [0., 1.3], [0., -1.3]].iter().any(|d| rinne(daten, [q[0] + d[0], q[1] + d[1]])) {
                    continue;
                }
                let (beet, kies) = match f.art {
                    Belag::Acker | Belag::Beet => (255, 0),
                    Belag::Bruch => (0, 255),
                    Belag::Weide | Belag::Grab => (0, 0),
                    Belag::Markt => (0, 75),
                    Belag::Hof | Belag::Burghof | Belag::Gasse | Belag::Saum => (0, 0),
                };
                let rille = if beet > 0 {
                    // Which part of the furrow, not how high it is: at less than three points a furrow the blend between
                    // them would draw waves across the field. The shader finds the furrow again from the points around.
                    ((a / 0.65).rem_euclid(1.) * 255.) as u8
                } else if matches!(f.art, Belag::Hof | Belag::Burghof | Belag::Gasse | Belag::Saum) {
                    ((1. - abstand.abs() * 1.62) * 168.) as u8
                } else {
                    0
                };
                if f.art == Belag::Weide {
                    p[2] = decke.min(40);
                    // Not all of it is gone, and nobody can say where it ends.
                    let rand = 1.1 * (regeln::land::rauschen(q0 * 0.9, q1 * 0.9, 31) - 0.5) + 0.7 * (regeln::land::rauschen(q0 * 2.7, q1 * 2.7, 37) - 0.5);
                    let nackt = ((0.3 - kahl([a, v * c + u * s]) + rand) * 190.).min(228.) as u8;
                    if nackt > 0 {
                        p.copy_from_slice(&[nackt, 0, 0, 0]);
                    }
                } else if f.art == Belag::Grab {
                    p[2] = p[2].max(decke.min(5));
                } else {
                    p.copy_from_slice(&[decke, beet, kies, rille]);
                }
            }
        }
    }
    d
}

/// Carpets of flowers and tall grass, 0 to 1 each, before anybody treads on them.
pub fn wild(land: &Land, p: [f32; 2]) -> [f32; 2] {
    let stufe = |a: f32, b: f32, x: f32| {
        let t = ((x - a) / (b - a)).clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    let trocken = stufe(0.7, 1.2, land.y(p)) * if land.ist_fels(p) { 0. } else { 1. };
    let blume = 0.6 * rauschen(p[0] / 11., p[1] / 11., 9101) + 0.4 * rauschen(p[0] / 4.3, p[1] / 4.3, 9102);
    let hoch = 0.65 * rauschen(p[0] / 17., p[1] / 17., 9103) + 0.35 * rauschen(p[0] / 5., p[1] / 5., 9104);
    [stufe(0.53, 0.70, blume) * trocken, stufe(0.44, 0.68, hoch) * trocken]
}

/// The hills beyond the map. The first ring shares every boundary vertex with the playable terrain.
pub fn draussen(land: &Land, x: f32, z: f32) -> f32 {
    let stein = (land.talart() == Talart::Steingrund) as u8 as f32;
    let d = (x.abs().max(z.abs()) - 128.).max(0.);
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
/// How thick the wood stands out there.
pub fn wildnis(x: f32, z: f32) -> f32 {
    let w = 0.7 * rauschen(x / 29., z / 29., 4711) + 0.3 * rauschen(x / 9., z / 9., 4712);
    ((w - 0.22) * 3.4).clamp(0., 1.)
}
fn berge(eltern: &mut Gd<Node3D>, land: &Land, boden: &Boden) -> Vec<Gd<MeshInstance3D>> {
    let stein = (land.talart() == Talart::Steingrund) as u8 as f32;
    let mut fluesse = vec![];
    let achsen = [Vector3::RIGHT, Vector3::BACK, Vector3::LEFT, Vector3::FORWARD];
    let stuecke: Vec<_> = achsen.into_iter().flat_map(|a| (-4..4).map(move |k| (a, k))).collect();
    let mut m = stoff("berg", &["gestein", "wiese"]);
    m.set_shader_parameter("fels", &stein.to_variant());
    boden.binde(&mut m);
    let netze = crate::atem::viele(&stuecke, |&(achse, k)| {
        let seite = achse.cross(Vector3::UP);
        let mut n = Netz::default();
        let (mut wasser, mut nass, mut tiefen) = (Netz::default(), false, [[0f32; 33]; 2]);
        for (j, d) in [0., 1., 2., 4., 6., 8., 11., 14., 17., 20., 24., 29., 35., 42., 51., 62., 76., 94., 116., 149., 190., 245., 315.].into_iter().enumerate() {
            for i in 0..=32 {
                let p = (achse + seite * ((k * 32 + i) as f32 / 128.)) * (128. + d);
                let h = |u: f32, v: f32| draussen(land, p.x + u, p.z + v);
                let normale = Vector3::new(h(-1., 0.) - h(1., 0.), 2., h(0., -1.) - h(0., 1.)).normalized();
                let hier = h(0., 0.);
                let fluss = if land.wesen.fluss.is_empty() { 99. } else { land.wesen.zum_fluss([p.x, p.z]) };
                let wald = wildnis(p.x + land.wesen.ferne, p.z) * (d / 5.).min(1.) * ((fluss - 6.) / 9.).clamp(0., 1.);
                if !land.wesen.fluss.is_empty() {
                    let farbe = stroemung(land, [p.x, p.z], hier);
                    let b = wasser.punkt(Vector3::new(p.x, 0., p.z), Vector3::UP, farbe, Vector2::new(hier, sohle([p.x, p.z], hier)));
                    tiefen[j % 2][i as usize] = hier;
                    let i = i as usize;
                    if j > 0 && i > 0 && tiefen.iter().any(|t| t[i] <= 0. || t[i - 1] <= 0.) {
                        wasser.viereck(b - 1, b, b - 33, b - 34);
                        nass = true;
                    }
                }
                let a = n.punkt(Vector3::new(p.x, sohle([p.x, p.z], hier), p.z), normale, Color::from_rgb(wald, 0., 0.), Vector2::new(p.x, p.z));
                if j > 0 && i > 0 {
                    n.viereck(a - 1, a, a - 33, a - 34);
                }
            }
        }
        (n, wasser, nass)
    });
    for (n, wasser, nass) in netze {
        let mut k = MeshInstance3D::new_alloc();
        k.set_mesh(&n.fertig(&m));
        k.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        eltern.add_child(&k);
        if nass {
            let mut k = MeshInstance3D::new_alloc();
            k.set_mesh(&wasser.fertig(&boden.see));
            k.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            eltern.add_child(&k);
            fluesse.push(k);
        }
        crate::atem::atme();
    }
    fluesse
}

/// From the first spade on: the meadow around a site is as trodden as around a house. The last word says whether it is finished.
fn haeuser(welt: &Welt) -> impl Iterator<Item = (u32, Art, [f32; 2], f32, bool)> + '_ {
    let zaehlt = |b: &&regeln::Bau| b.fortschritt > 0. && !matches!(b.art, Art::Weg | Art::Marktplatz | Art::Steinbruch | Art::Stollen);
    welt.bauten.iter().filter(zaehlt).map(|b| (b.id, b.art, b.ort, b.dreh, b.fertig()))
}

// Store the eaves and pitched roofs beside the terrain and crown heights.
fn dach(spiegel: &mut [u8], art: Art, ort: [f32; 2], dreh: f32) {
    let (s, c) = dreh.sin_cos();
    let [b, t] = art.plan().mass.map(|v| v * 0.5);
    let [x, z] = ort.map(|v| v + 127.5);
    let r = b.hypot(t);
    let h = match art {
        Art::Fischer => 1.7,
        Art::Mauer => 2.8,
        Art::Burg | Art::Wachturm => 7.,
        _ => (b * 1.08).clamp(2., 5.),
    };
    for j in (z - r) as usize..=((z + r) as usize).min(N - 1) {
        for i in (x - r) as usize..=((x + r) as usize).min(N - 1) {
            let (u, v) = (i as f32 - x, j as f32 - z);
            let a = (u * c - v * s).abs() / b;
            let f = (v * c + u * s).abs() / t;
            if a.max(f) > 1. || (art == Art::Fischer && f > 0.52) {
                continue;
            }
            let p = &mut spiegel[4 * (j * N + i)..];
            p[1] = (h * 16.) as u8;
            p[3] = ((h + (1. - a) * b.min(4.) * 0.91) * 16.) as u8;
        }
    }
}

// Shape the snow bank in strips along either side of a fence or wall.
fn wehe(n: &mut Netz, land: &Land, art: Art, ort: [f32; 2], dreh: f32) {
    let [b, t] = art.plan().mass.map(|m| m * 0.5 - 0.078);
    let mauer = art == Art::Mauer;
    for (seite, (lang, quer)) in [(b, t), (t, b), (b, t), (t, b)].into_iter().enumerate() {
        if mauer && seite % 2 == 1 {
            continue;
        }
        let (s, c) = (dreh + seite as f32 * std::f32::consts::FRAC_PI_2).sin_cos();
        let anzahl = (lang * 4.).ceil() as i32;
        for i in -anzahl..=anzahl {
            let a = i as f32 * lang / anzahl as f32;
            let x = ort[0] + c * a + s * quer;
            let z = ort[1] - s * a + c * quer;
            let tor = if !mauer && seite == 0 { (a.abs() - 1.6).clamp(0., 1.) } else { 1. };
            let k = (0.24 + rauschen(x * 0.42, z * 0.42, 435)) * tor * if mauer { 1.2 } else { 0.86 * (0.35 + (lang - a.abs()) * 0.8).min(1.) };
            for (j, (u, h, neigung)) in [(-0.75, -0.1, -0.3), (-0.26, 0.18, -0.53), (0.08, 0.30, 0.04), (0.45, 0.16, 0.49), (1.15, -0.11, 0.19)].into_iter().enumerate() {
                let v = u * k;
                let p = [x + s * v, z + c * v];
                let pos = Vector3::new(p[0], land.y(p) - 0.02, p[1]);
                let normal = Vector3::new(s * neigung, 1., c * neigung).normalized();
                let a = n.punkt(pos, normal, Color::WHITE, Vector2::new(h * k, 0.));
                if i > -anzahl && j > 0 {
                    n.viereck(a - 1, a, a - 5, a - 6);
                }
            }
        }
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
    fn die_kiesbank_bleibt_unter_wasser() {
        let (mut breit, mut schmal) = (1f32, 0f32);
        for k in 0..400 {
            let p = [(k % 20) as f32 * 11.3 - 110., (k / 20) as f32 * 11.3 - 110.];
            assert_eq!(sohle(p, 0.7), 0.7);
            assert_eq!(sohle(p, 0.), 0.);
            let mut vor = 0.;
            for t in 1..=32 {
                // Always deeper towards the middle, never deeper than the rules have it.
                let h = -0.1 * t as f32;
                let s = sohle(p, h);
                assert!(s < vor && s >= h, "{p:?} {h} {s} {vor}");
                vor = s;
            }
            assert!((vor + 3.2).abs() < 0.001);
            let anteil = sohle(p, -0.5) / -0.5;
            (breit, schmal) = (breit.min(anteil), schmal.max(anteil));
        }
        assert!(breit < 0.35 && schmal > 0.7, "Bank {breit} bis {schmal}");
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
    fn giebel_dreht_mit_dem_haus() {
        let mut karte = vec![0; N * N * 4];
        let first = |d: &[u8], x: usize, z: usize| d[4 * (z * N + x) + 3];
        dach(&mut karte, Art::Uferhaus, [0.5, 0.5], 0.);
        assert!(first(&karte, 128, 128) > first(&karte, 130, 128));
        assert_eq!(first(&karte, 128, 128), first(&karte, 128, 130));
        assert_eq!(first(&karte, 135, 128), 0);
        karte.fill(0);
        dach(&mut karte, Art::Uferhaus, [0.5, 0.5], std::f32::consts::FRAC_PI_2);
        assert!(first(&karte, 128, 128) > first(&karte, 128, 130));
        assert_eq!(first(&karte, 128, 128), first(&karte, 130, 128));
        assert!(karte.chunks_exact(4).all(|p| p[0] == 0 && p[2] == 0 && p[1] <= p[3]));
    }
}
