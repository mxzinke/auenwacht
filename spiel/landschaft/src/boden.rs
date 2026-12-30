use crate::{
    Belag, Flaeche,
    gelaende::Gelaende,
    karte::{self, Fein, Gegend, KACHEL, Kacheln, Karte, Raster, Seiten},
    netz::Netz,
    pfade::{self, Fenster, M, Teil},
    stoff,
    strasse::{Strassen, frisch},
};
use godot::classes::{MeshInstance3D, Shader, ShaderMaterial, geometry_instance_3d::ShadowCastingSetting, image::Format};
use godot::prelude::*;
use regeln::{Art, Land, Ware, Welt, land::rauschen, tal::Talart};
use std::{collections::BTreeSet, sync::Arc, sync::mpsc, time::Instant};

/// So much more worn than at the last painting, and a way is painted again.
const SPRUNG: f32 = 0.03;

pub struct Aenderung {
    gegend: Gegend,
    felder: Vec<bool>,
    pub kacheln: Kacheln,
    /// And those among them too whose coarser meshes look that far.
    weit: Kacheln,
}
impl Aenderung {
    fn neu(gegend: Gegend, alt: &[f32], neu: &[f32]) -> Self {
        let n = gegend.n;
        let mut a = Self { gegend, felder: vec![false; n * n], kacheln: Kacheln::new(), weit: Kacheln::new() };
        for (z, (vor, nach)) in alt.chunks_exact(n + 1).zip(neu.chunks_exact(n + 1)).enumerate().filter(|(_, (vor, nach))| vor != nach) {
            for x in (0..=n).filter(|&x| vor[x] != nach[x]) {
                for v in z.saturating_sub(1)..=z.min(n - 1) {
                    for u in x.saturating_sub(1)..=x.min(n - 1) {
                        a.felder[v * n + u] = true;
                    }
                }
                // Adjacent vertices share the slope used by both sides of a seam.
                for (menge, r) in [(&mut a.kacheln, 1), (&mut a.weit, crate::gelaende::SAUM as usize)] {
                    for v in z.saturating_sub(r + 1) / KACHEL..=(z + r).min(n - 1) / KACHEL {
                        for u in x.saturating_sub(r + 1) / KACHEL..=(x + r).min(n - 1) / KACHEL {
                            menge.insert(v * (n / KACHEL) + u);
                        }
                    }
                }
            }
        }
        a
    }
    pub fn hier(&self, p: [f32; 2]) -> bool {
        self.gegend.feld(p).is_some_and(|i| self.felder[i])
    }
}

/// A map of the whole land with its numbers beside it, of which single tiles are painted anew.
struct Flur {
    n: usize,
    daten: Vec<u8>,
    karte: Karte,
}
impl Flur {
    fn neu(n: usize) -> Self {
        let daten = vec![0; n * n * 4];
        Self { n, karte: Karte::neu(Format::RGBA8, n, n, &daten), daten }
    }
    fn male(&self, kacheln: &Kacheln) {
        self.karte.male_kacheln(self.n, 1, kacheln.iter().map(|&k| (k, karte::ausschnitt(&self.daten, self.n, 4, k))).collect());
    }
}

pub struct Boden {
    n: usize,
    gegend: Gegend,
    gestalt: u32,
    hoehe: Vec<f32>,
    gelaende: Gelaende,
    erde: Gd<ShaderMaterial>,
    /// The ground for all weathers, for dry ones and for dry days, see boden.gdshaderinc.
    schnitte: [Gd<Shader>; 3],
    schnitt: usize,
    see: Gd<ShaderMaterial>,
    /// The same lake under ice, and whether it is the one that shows.
    eis: Gd<ShaderMaterial>,
    verzug: Karte,
    /// How late every field freezes, as it was painted last.
    verzoegert: Vec<u8>,
    gefroren: bool,
    eisstand: (regeln::wetter::Eis, f32),
    stand: u32,
    vorrat: Vec<u16>,
    /// Contact shade under bushes and stones, two points a metre.
    schatten: Arc<Vec<u8>>,
    /// Blue: how dark it is under the trees, alpha: rock and brooks.
    daten: Vec<u8>,
    wege: Karte,
    garten: Karte,
    /// Flowers, tall grass and bare rock where nobody lives.
    wild: Vec<[f32; 3]>,
    /// The next tiles of the map of the ways, drawn beside the game.
    zeichner: Option<mpsc::Receiver<Vec<Teil>>>,
    gezeichnet: Option<Instant>,
    /// Tiles that have to be painted again whatever the feet say.
    faellig: Kacheln,
    /// Somebody has laid or lifted something: to be looked at soon.
    belegt: bool,
    /// People have walked since. Their ways are painted again once one can see it.
    begangen: bool,
    /// The ways and streets as they were painted last.
    gemalt: (Vec<f32>, Vec<u8>),
    ufer: Flur,
    erze: Flur,
    bauten: Vec<(u32, Art, [f32; 2], f32, bool)>,
    /// Places and tops of castle and church, see `hochbauten`.
    hoch: Option<Vec<([f32; 2], f32)>>,
    /// Those have changed.
    hoch_neu: bool,
    wehen: Gd<MeshInstance3D>,
    pulver: Gd<ShaderMaterial>,
    neu: bool,
    /// Pictures so far, as long as it matters.
    gezeigt: u8,
    garten_neu: Option<Vec<(usize, Vec<u8>)>>,
    /// The snow drifts while they grow: how many houses are done.
    wehenbau: Option<(usize, Netz)>,
    seiten: Seiten,
    /// The next map of the yards and beds, and what it shall show after that.
    grundmaler: Option<mpsc::Receiver<Raster<[u8; 4]>>>,
    grundriss: Option<[Vec<Flaeche>; 2]>,
    strassen: Strassen,
    /// What of the things in the grass is on the map: place and reach in eighths of a metre.
    gelegt: Vec<[i16; 3]>,
    legezeit: Option<Instant>,
    /// Fields under the stretches that are being laid.
    frisch: Vec<usize>,
    /// The roads of a wide land, see strich.rs.
    strassen_von_je: Vec<(usize, f32, bool)>,
    /// The ways in the villages of the others: which houses they belong to, and the fields under them.
    tritte: Vec<(u64, Vec<(usize, f32)>)>,
    /// The faces of its countrysides. Only held here, the shaders look at them.
    _striche: Option<crate::strich::Bilder>,
}
/// Spots of flat grass, full in the middle and gone at their reach.
fn druck(g: Gegend, orte: &[[i16; 3]]) -> Raster<[u8; 1]> {
    let mut d = Raster::neu(g, [0]);
    for o in orte {
        let [x, z, r] = o.map(|v| v as f32 / 8.);
        d.kasten([x - r, z - r], [x + r, z + r], |o, p| {
            let t = 1. - (x - o[0]).hypot(z - o[1]) / r;
            p[0] = p[0].max((t * 3. * 255.).clamp(0., 255.) as u8);
        });
    }
    d
}
/// How late every field freezes, in quarters of a centimetre.
fn eiskarte(land: &Land) -> Vec<u8> {
    land.eis.iter().map(|v| (v * 4.) as u8).collect()
}

impl Boden {
    pub fn neu(eltern: &mut Gd<Node3D>, welt: &Welt) -> Self {
        let land = &welt.land;
        let gegend = Gegend::von(land);
        let n = gegend.n;
        let mut daten = vec![0; n * n * 4];
        let leer = |m: usize| Karte::neu(Format::RGBA8, m, m, &vec![0; m * m * 4]);
        let (wege, garten, ufer) = (leer(n * M), leer(n), Flur::neu(n));
        crate::atem::atme();
        let seiten = Seiten::neu(gegend);
        crate::atem::atme();
        let mut erde = stoff("boden", &["wiese", "erde", "kies", "pflaster", "pflasterlage", "feld", "gestein", "wellen", "streu"]);
        // Last of all that is solid: under houses, walls and people the chip then has nothing left to paint.
        erde.set_render_priority(1);
        crate::atem::atme();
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
        let striche = crate::strich::Bilder::neu(land);
        crate::atem::atme();
        let mut see = stoff("wasser", &["wellen", "feld"]);
        // Before smoke, mist and splashes, which hang above it.
        see.set_render_priority(-100);
        see.set_shader_parameter("ufer", &ufer.karte.bild());
        let mut eis = stoff("eis", &["wellen", "feld"]);
        eis.set_render_priority(-100);
        crate::atem::atme();
        let verzoegert = eiskarte(land);
        let verzug = Karte::neu(Format::R8, n, n, &verzoegert);
        eis.set_shader_parameter("ufer", &ufer.karte.bild());
        eis.set_shader_parameter("verzug", &verzug.bild());
        eis.set_shader_parameter("eisbild", &load::<godot::classes::Texture2D>("res://natur/eis.png").to_variant());
        crate::atem::atme();
        let schnitte = if hat_bach(land) && land.laeufe.is_empty() && land.wesen.furten.is_empty() { ["boden_gemalt"; 3] } else { ["boden", "boden_trocken", "boden_heiter"] };
        let schnitte = schnitte.map(|n| load::<Shader>(&format!("res://natur/{n}.gdshader")));
        // Small pieces deep in the ground, so that the first frost and the first change of weather find their shaders ready.
        let mut klein = Netz::default();
        let ecken = [[0., 0.], [1., 0.], [1., 1.]].map(|[x, z]| klein.punkt(Vector3::new(x, 0., z), Vector3::UP, Color::WHITE, Vector2::ZERO));
        klein.dreieck(ecken[0], ecken[1], ecken[2]);
        for stoff in std::iter::once(eis.clone()).chain(schnitte.iter().map(|s| {
            let mut m = erde.duplicate_resource();
            m.set_shader(s);
            m
        })) {
            let mut probe = MeshInstance3D::new_alloc();
            probe.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            probe.set_mesh(&klein.fertig(&stoff));
            probe.set_position(Vector3::DOWN * 40.);
            eltern.add_child(&probe);
        }
        let mut wehen = MeshInstance3D::new_alloc();
        wehen.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        eltern.add_child(&wehen);
        crate::atem::atme();
        let wilde = crate::atem::viele(&(0..n).collect::<Vec<_>>(), |j| (0..n).map(|i| wild(land, gegend.ort(j * n + i))).collect::<Vec<_>>()).concat();
        if hat_bach(land) {
            daten.iter_mut().skip(3).step_by(4).zip(&land.bach).for_each(|(d, b)| *d = *b);
        }
        for (d, _) in daten.as_chunks_mut::<4>().0.iter_mut().zip(&land.fels).filter(|(_, f)| **f) {
            d[3] = 255;
        }
        let strassen = Strassen::neu(eltern, gegend);
        let erze = Flur::neu(n);
        let mut berg = stoff("berg", &["gestein", "wiese"]);
        berg.set_shader_parameter("fels", &((land.talart() == Talart::Steingrund) as u8 as f32).to_variant());
        let feld = load::<godot::classes::Texture2D>("res://natur/feld.png").to_variant();
        for m in [&mut erde, &mut berg] {
            m.set_shader_parameter("garten", &garten.bild());
            m.set_shader_parameter("feld", &feld);
        }
        crate::atem::atme();
        let gelaende = Gelaende::neu(eltern, land, &daten, &erde, &berg, &see);
        baeche(eltern, land);
        let mut s = Self {
            n,
            gegend,
            bauten: vec![],
            hoch: None,
            hoch_neu: false,
            wehen,
            pulver: stoff("pulver", &["windbild"]),
            neu: true,
            gezeigt: 1,
            garten_neu: None,
            wehenbau: None,
            erze,
            gestalt: land.gestalt,
            hoehe: land.hoehe.to_vec(),
            gelaende,
            erde: erde.clone(),
            schnitte,
            schnitt: 0,
            see,
            eis,
            verzug,
            verzoegert,
            gefroren: false,
            eisstand: Default::default(),
            stand: 0,
            vorrat: vec![],
            schatten: Arc::new(vec![0; (n * M).pow(2)]),
            daten,
            wege,
            gelegt: vec![],
            legezeit: None,
            garten,
            wild: wilde,
            zeichner: None,
            gezeichnet: None,
            faellig: karte::alle(n),
            belegt: true,
            begangen: false,
            gemalt: (vec![0.; n * n], vec![0; n * n]),
            ufer,
            seiten,
            grundmaler: None,
            grundriss: None,
            strassen,
            frisch: vec![],
            strassen_von_je: crate::strich::strassen(land),
            tritte: vec![],
            _striche: striche,
        };
        s.binde(&mut erde);
        crate::atem::atme();
        s.beschirme(land, &karte::alle(n));
        crate::atem::atme();
        s.spiegle(welt, &karte::alle(n));
        s
    }
    pub fn ebnen(&mut self, land: &Land) -> Option<Aenderung> {
        if self.gestalt == land.gestalt {
            return None;
        }
        self.gestalt = land.gestalt;
        self.neu = true;
        let a = Aenderung::neu(self.gegend, &self.hoehe, &land.hoehe);
        self.hoehe.clone_from(&land.hoehe);
        let see = if self.gefroren { &self.eis } else { &self.see };
        for &nr in &a.weit {
            self.gelaende.baue(&self.daten, land, nr, see);
        }
        // Where the shore moves the ice may come later a good way off.
        let (n, g, neu) = (self.n, self.gegend, eiskarte(land));
        let breit = n / KACHEL;
        let anders: Kacheln = neu.iter().zip(&self.verzoegert).enumerate().filter(|(_, (a, b))| a != b).map(|(i, _)| i / n / KACHEL * breit + i % n / KACHEL).collect();
        self.verzug.male_kacheln(n, 1, anders.iter().map(|&k| (k, karte::ausschnitt(&neu, n, 1, k))).collect());
        self.verzoegert = neu;
        for &k in &a.kacheln {
            karte::felder(n, k, |i| self.ufer.daten[4 * i] = hoehenwert(land, g, i));
        }
        self.ufer.male(&a.kacheln);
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
            for mut m in self.gelaende.seen().filter_map(|s| s.get_mesh()?.try_cast::<godot::classes::ArrayMesh>().ok()) {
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
    pub fn daecher(&self) -> Variant {
        self.ufer.karte.bild()
    }
    pub fn binde(&self, m: &mut Gd<ShaderMaterial>) {
        m.set_shader_parameter("wege", &self.wege.bild());
        m.set_shader_parameter("garten", &self.garten.bild());
        m.set_shader_parameter("feld", &load::<godot::classes::Texture2D>("res://natur/feld.png").to_variant());
        m.set_shader_parameter("erze", &self.erze.karte.bild());
        self.seiten.binde(m);
    }
    /// What castle and church really cover. Until that is known, their whole plot counts as one roof.
    pub fn hochbauten(&mut self, orte: Vec<([f32; 2], f32)>) {
        self.hoch = Some(orte);
        self.hoch_neu = true;
    }
    /// `gerodet`: where trees have come, gone or grown.
    pub fn zeige(&mut self, welt: &Welt, auge: Vector3, gerodet: &[[f32; 2]], schnee: f32, schnitt: usize) {
        let land = &welt.land;
        if schnitt != self.schnitt {
            self.schnitt = schnitt;
            self.erde.set_shader(&self.schnitte[schnitt]);
        }
        self.gezeigt = (self.gezeigt + 1).min(3);
        self.gelaende.zeige(auge);
        self.gefrieren(welt);
        self.grundmalen();
        if let Some(l) = karte::fensterlicht() {
            self.seiten.lege(Fein::Licht, &l);
        }
        self.druecken(welt);
        // Which tiles see a roof that has come or gone. The ground around a house is trodden, 15 metres from its walls.
        let mut dachlos = Kacheln::new();
        if !self.bauten.iter().copied().eq(haeuser(welt)) {
            let neu: Vec<_> = haeuser(welt).collect();
            let schluessel = |b: &(u32, Art, [f32; 2], f32, bool)| (b.0, b.1 as u32, b.2.map(f32::to_bits), b.3.to_bits(), b.4);
            let [vor, nach] = [&self.bauten, &neu].map(|l| l.iter().map(schluessel).collect::<BTreeSet<_>>());
            for b in self.bauten.iter().filter(|b| !nach.contains(&schluessel(b))).chain(neu.iter().filter(|b| !vor.contains(&schluessel(b)))) {
                let [x, z] = b.1.plan().mass;
                dachlos.extend(self.gegend.um(b.2, x.hypot(z) / 2. + 16.));
            }
            self.bauten = neu;
            self.neu = true;
        }
        if std::mem::take(&mut self.hoch_neu) {
            let hohe = self.bauten.iter().filter(|b| b.1 == Art::Burg || b.1.burgteil() || b.1 == Art::Stadtkirche);
            dachlos.extend(hohe.flat_map(|b| self.gegend.um(b.2, b.1.plan().mass[0].hypot(b.1.plan().mass[1]) / 2. + 2.)));
            dachlos.extend(self.hoch.iter().flatten().flat_map(|h| self.gegend.um(h.0, 1.)));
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
                if self.bauten.iter().any(|b| b.4 && matches!(b.1, Art::Mauer | Art::Acker | Art::Weide)) {
                    self.wehen.set_mesh(&n.fertig(&self.pulver));
                } else {
                    self.wehen.set_mesh(godot::obj::Gd::null_arg());
                }
            }
        }
        self.wehen.set_visible(schnee > 0.);
        if self.stand != land.stand {
            self.stand = land.stand;
            self.begangen = true;
        }
        let beschirmt: Kacheln = gerodet.iter().flat_map(|&p| self.gegend.um(p, 7.)).collect();
        if !beschirmt.is_empty() {
            self.beschirme(land, &beschirmt);
        }
        self.faellig.extend(beschirmt.iter().chain(&dachlos));
        self.strassen.verschneit(schnee);
        self.strassen.zeige(welt, self.gezeichnet.is_none(), &mut self.seiten);
        let neu = frisch(welt, self.gegend);
        if neu != self.frisch {
            self.frisch = neu;
            self.belegt = true;
        }
        self.vertreten(welt);
        self.zeichne(land);
        dachlos.extend(beschirmt);
        if !dachlos.is_empty() {
            self.spiegle(welt, &dachlos);
        }
        let vorrat = welt.adern.iter().map(|a| a.menge);
        if !self.vorrat.iter().copied().eq(vorrat.clone()) {
            let anders: Kacheln = if self.vorrat.len() != welt.adern.len() {
                karte::alle(self.n)
            } else {
                welt.adern.iter().enumerate().filter(|(i, a)| self.vorrat.get(*i) != Some(&a.menge)).flat_map(|(_, a)| self.gegend.um(a.ort, 10.)).collect()
            };
            self.vorrat.clear();
            self.vorrat.extend(vorrat);
            self.schuerfe(welt, &anders);
        }
        // Whoever holds the fine maps has to take them anew once they have grown.
        self.seiten.nachreichen();
    }
    /// The heights and crowns reflected in the lake, and the roofs the rain ends on.
    fn spiegle(&mut self, welt: &Welt, kacheln: &Kacheln) {
        let (n, g, land) = (self.n, self.gegend, &welt.land);
        for &k in kacheln {
            karte::felder(n, k, |i| {
                let p = &mut self.ufer.daten[4 * i..][..4];
                p.copy_from_slice(&[hoehenwert(land, g, i), 0, self.daten[4 * i + 2], 0]);
            });
        }
        let hier = |i: usize| kacheln.contains(&(i / n / KACHEL * (n / KACHEL) + i % n / KACHEL));
        for &(_, art, ort, dreh, _) in self.bauten.iter().filter(|b| b.4) {
            let genau = self.hoch.is_some() && (art == Art::Burg || art.burgteil() || art == Art::Stadtkirche);
            if !matches!(art, Art::Acker | Art::Weide) && !genau {
                dach(&mut self.ufer.daten, g, art, ort, dreh, hier);
            }
        }
        for &(o, y) in self.hoch.iter().flatten() {
            if let Some(i) = g.feld(o).filter(|i| hier(*i)) {
                let p = &mut self.ufer.daten[4 * i..][..4];
                // Two parts of the castle may share a metre.
                p[1] = p[1].max(((y - land.y(o)) * 16.) as u8);
                p[3] = p[1];
            }
        }
        self.ufer.male(kacheln);
    }
    /// What lies open of the seams, less with every load.
    fn schuerfe(&mut self, welt: &Welt, kacheln: &Kacheln) {
        let n = self.n;
        for &k in kacheln {
            karte::felder(n, k, |i| self.erze.daten[4 * i..][..4].fill(0));
        }
        for a in &welt.adern {
            let kanal = match a.was {
                Ware::Eisen => 1,
                Ware::Kohle => 3,
                _ => continue,
            };
            let [x, z] = self.gegend.in_feldern(a.ort);
            let radius = 6. + 3. * (a.menge as f32 / 160.).min(1.);
            let kraft = (a.menge as f32 / 32.).min(1.).sqrt();
            for j in (z - radius) as usize..=((z + radius) as usize).min(n - 1) {
                for i in (x - radius) as usize..=((x + radius) as usize).min(n - 1) {
                    if !kacheln.contains(&(j / KACHEL * (n / KACHEL) + i / KACHEL)) {
                        continue;
                    }
                    let d = (i as f32 - x).hypot(j as f32 - z) / radius;
                    let k = rauschen(i as f32 * 0.39, j as f32 * 0.39, 32971);
                    self.erze.daten[(j * n + i) * 4 + kanal] = ((1.1 - d + (k - 0.52) * 0.64) * kraft * 306.) as u8;
                }
            }
        }
        self.erze.male(kacheln);
    }
    /// How dark it is under the trees of these tiles.
    fn beschirme(&mut self, land: &Land, kacheln: &Kacheln) {
        let (n, breit) = (self.n, self.n / KACHEL);
        let mut hier = vec![false; breit * breit];
        for &k in kacheln {
            hier[k] = true;
            karte::felder(n, k, |i| self.daten[4 * i + 2] = 0);
        }
        for b in land.baeume.iter().filter(|b| b.gefaellt.is_none()) {
            let r = 3.2 + b.wuchs * 3.5;
            let [x, z] = self.gegend.in_feldern(b.ort);
            let [i0, i1, j0, j1] = [x - r, x + r, z - r, z + r].map(|v| (v as usize).min(n - 1));
            if !(j0 / KACHEL..=j1 / KACHEL).any(|v| (i0 / KACHEL..=i1 / KACHEL).any(|u| hier[v * breit + u])) {
                continue;
            }
            for j in j0..=j1 {
                for i in i0..=i1 {
                    if hier[j / KACHEL * breit + i / KACHEL] {
                        // One crown can shade the grass, only overlapping crowns make a forest.
                        let d = ((i as f32 - x).powi(2) + (j as f32 - z).powi(2)) / (r * r);
                        let a = &mut self.daten[(j * n + i) * 4 + 2];
                        *a = a.saturating_add((76. * b.wuchs * (1. - d).max(0.).powi(2)) as u8);
                    }
                }
            }
        }
    }
    /// The ways in the villages of the others are laid anew when a house has come there, one village in a picture.
    fn vertreten(&mut self, welt: &Welt) {
        let liste = &welt.herrschaften.liste;
        self.tritte.resize_with(liste.len(), Default::default);
        for (t, h) in self.tritte.iter_mut().zip(liste) {
            let stand = {
                use std::hash::{Hash, Hasher};
                let mut s = std::hash::DefaultHasher::new();
                h.dorf.bauten.iter().filter(|b| b.wehr.is_none() && b.fortschritt() > 0.).for_each(|b| (b.id, b.ort.map(f32::to_bits)).hash(&mut s));
                s.finish() | 1
            };
            if t.0 != stand {
                *t = (stand, welt.fremde_tritte(h.nr));
                self.belegt = true;
                if self.gezeichnet.is_some() {
                    break;
                }
            }
        }
    }
    pub fn ruht(&self) -> bool {
        self.faellig.is_empty() && !self.belegt && self.zeichner.is_none() && self.grundriss.is_none() && self.grundmaler.is_none() && self.strassen.ruht()
    }
    // Smoothing takes some milliseconds: the first time one waits for it, later it runs beside the game.
    fn zeichne(&mut self, land: &Land) {
        let n = self.n;
        if let Some(neu) = self.zeichner.as_ref().and_then(|z| z.try_recv().ok()) {
            self.zeichner = None;
            let (wege, garten) = neu.into_iter().map(|t| ((t.kachel, t.wege), (t.kachel, t.garten))).unzip();
            self.wege.male_kacheln(n, M, wege);
            // The other map in the next picture.
            self.garten_neu = Some(garten);
            return;
        }
        if let Some(g) = self.garten_neu.take() {
            self.garten.male_kacheln(n, 1, g);
            return;
        }
        if crate::profil::genug() && self.gezeichnet.is_some() {
            return;
        }
        let noch = |t: f32| self.gezeichnet.is_some_and(|g| g.elapsed().as_secs_f32() < t);
        let eilig = !self.faellig.is_empty() || self.belegt;
        if !(eilig || self.begangen) || self.zeichner.is_some() || noch(1.5) || !eilig && noch(20.) {
            return;
        }
        // Every footstep wears a little. It is painted before anybody could see the way jump, but only where that is.
        let anders = self.vergleiche(land);
        (self.belegt, self.begangen) = (false, false);
        let mut neu = std::mem::take(&mut self.faellig);
        neu.extend(anders);
        let vorher = self.gezeichnet.replace(Instant::now());
        if neu.is_empty() {
            return;
        }
        let fenster = self.fenster(&neu, if vorher.is_none() { 8 } else { 4 });
        if vorher.is_none() {
            let teile = crate::atem::viele(&fenster, pfade::male).concat();
            self.wege.male_ganz(n, M, teile.iter().map(|t| (t.kachel, t.wege.as_slice())));
            crate::atem::atme();
            self.garten.male_ganz(n, 1, teile.iter().map(|t| (t.kachel, t.garten.as_slice())));
            return;
        }
        let (hin, her) = mpsc::channel();
        self.zeichner = Some(her);
        std::thread::spawn(move || hin.send(fenster.iter().flat_map(pfade::male).collect()));
    }
    /// Takes over what feet and masons have done since, in every tile where one would see it. Gives all tiles that look different for it.
    fn vergleiche(&mut self, land: &Land) -> Kacheln {
        let n = self.n;
        let mut belag = land.belag.clone();
        self.frisch.iter().for_each(|&f| belag[f] = belag[f].max(1));
        let mut getreten = std::borrow::Cow::from(&land.pfad[..]);
        if !self.strassen_von_je.is_empty() || !self.tritte.is_empty() {
            let g = getreten.to_mut();
            for &(f, k, pfad) in &self.strassen_von_je {
                // Out there only what goes beyond the tread of the rules comes from our own feet.
                g[f] = if pfad { k.max(k + (g[f] - k) * ((g[f] - 0.7) / 0.15).clamp(0., 1.)) } else { g[f].max(k) };
            }
            self.tritte.iter().flat_map(|t| &t.1).for_each(|&(f, k)| g[f] = g[f].max(k));
        }
        let (pfad, lag) = &mut self.gemalt;
        let mut anders = Kacheln::new();
        for (i, k) in (0..n * n).step_by(KACHEL).map(|i| (i, i..i + KACHEL)) {
            if lag[k.clone()] != belag[k.clone()] || pfad[k.clone()].iter().zip(&getreten[k]).fold(0f32, |m, (a, b)| m.max((a - b).abs())) > SPRUNG {
                anders.insert(i / n / KACHEL * (n / KACHEL) + i % n / KACHEL);
            }
        }
        let mut sieht = Kacheln::new();
        for &k in &anders {
            karte::felder(n, k, |i| (pfad[i], lag[i]) = (getreten[i], belag[i]));
            // Whatever is trodden here bends the ways around it.
            sieht.extend(self.gegend.um(self.gegend.kachelmitte(k), KACHEL as f32 / 2. + pfade::RAND as f32 - 1.));
        }
        sieht
    }
    /// What the painters need for these tiles, in blocks of so many tiles a side.
    fn fenster(&self, kacheln: &Kacheln, block: usize) -> Vec<Fenster> {
        let breit = self.n / KACHEL;
        let mut bloecke = std::collections::BTreeMap::<_, Vec<usize>>::new();
        for &k in kacheln {
            bloecke.entry((k / breit / block, k % breit / block)).or_default().push(k);
        }
        let haeuser: Vec<_> = self.bauten.iter().filter(|b| !matches!(b.1, Art::Mauer | Art::Weide | Art::Acker)).map(|b| (b.2, b.3, b.1.plan().mass)).collect();
        bloecke.into_values().map(|k| Fenster::neu(self.gegend, k, &self.gemalt.0, &self.gemalt.1, &self.daten, &haeuser, &self.wild, &self.schatten)).collect()
    }
    /// What the meadow asks of the ground: under trees and in gullies grows something else, and what stands there darkens it.
    pub(crate) fn fuer_die_saat(&self) -> (Vec<u8>, Arc<Vec<u8>>) {
        (self.daten.clone(), self.schatten.clone())
    }
    pub fn gegend(&self) -> Gegend {
        self.gegend
    }
    /// The map of ways and woods as it is now.
    pub(crate) fn daten(&self) -> &[u8] {
        &self.daten
    }
    pub(crate) fn beschatten(&mut self, schatten: Arc<Vec<u8>>) {
        self.schatten = schatten;
        self.faellig = karte::alle(self.n);
    }
    /// Painting takes long: only before the first picture one waits for it.
    pub fn flaechen(&mut self, liste: &[Flaeche], stege: &[Flaeche]) {
        if self.gezeigt < 2 {
            let (g, daten) = (self.gegend, &self.daten);
            let neu = crate::atem::viele(&[()], |_| grundriss(g, daten, liste, stege));
            self.seiten.lege(Fein::Grund, &neu[0]);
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
        // Nor does it stand in the midsummer fire, or look through the boards they dance on.
        for a in welt.feier.iter().flat_map(|f| &f.dinge).filter(|a| a.da) {
            use regeln::fest::Festding::*;
            match a.was {
                Grossfeuer => hin(a.ort, 2.4),
                Feuer => hin(a.ort, 1.4),
                Buehne => [-1.8, 0., 1.8].iter().for_each(|&x| [-0.9, 0.9].iter().for_each(|&z| hin(a.welt([x, z]), 1.9))),
                _ => (),
            }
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
            self.seiten.lege(Fein::Liegt, &druck(self.gegend, &neu));
            self.gelegt = neu;
        }
    }
    fn grundmalen(&mut self) {
        if let Some(neu) = self.grundmaler.as_ref().and_then(|z| z.try_recv().ok()) {
            self.grundmaler = None;
            self.seiten.lege(Fein::Grund, &neu);
        }
        if self.grundmaler.is_some() {
            return;
        }
        let Some([liste, stege]) = self.grundriss.take() else { return };
        let (g, daten) = (self.gegend, self.daten.clone());
        let (hin, her) = mpsc::channel();
        self.grundmaler = Some(her);
        std::thread::spawn(move || hin.send(grundriss(g, &daten, &liste, &stege)));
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
pub(crate) fn stroemung(land: &Land, p: [f32; 2], h: f32) -> Color {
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
/// Contact shade, see `Boden::schatten`. A stone may be smaller than a point of the map: each takes the middle of its four quarters.
pub(crate) fn abdunkeln(g: Gegend, schatten: &mut Arc<Vec<u8>>, ort: Vector3, radius: f32, kraft: f32) {
    let schatten = Arc::make_mut(schatten);
    let b = g.n * M;
    let [x, z] = g.ab_ecke([ort.x, ort.z]).map(|v| v * M as f32 - 0.5);
    let r = radius * M as f32;
    for j in (z - r - 0.5).max(0.) as usize..=((z + r + 1.) as usize).min(b - 1) {
        for i in (x - r - 0.5).max(0.) as usize..=((x + r + 1.) as usize).min(b - 1) {
            let t: f32 = [(-0.25, -0.25), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25)]
                .iter()
                .map(|(u, v)| (1. - ((x - i as f32 - u).powi(2) + (z - j as f32 - v).powi(2)) / (r * r)).max(0.))
                .sum();
            let a = &mut schatten[j * b + i];
            *a = (*a).max((t / 4. * kraft * 255.) as u8);
        }
    }
}
/// How dark it is under the trees, 0 to 1.
pub(crate) fn wald(g: Gegend, daten: &[u8], p: [f32; 2]) -> f32 {
    g.feld(p).map_or(0., |i| f32::from(daten[i * 4 + 2]) / 255.)
}
pub(crate) fn rinne(g: Gegend, daten: &[u8], p: [f32; 2]) -> bool {
    g.feld(p).is_some_and(|i| (90..190).contains(&daten[i * 4 + 3]))
}
fn hoehenwert(land: &Land, g: Gegend, i: usize) -> u8 {
    ((land.y(g.ort(i)) + 1.) * 32.) as u8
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
fn grundriss(g: Gegend, daten: &[u8], liste: &[Flaeche], stege: &[Flaeche]) -> Raster<[u8; 4]> {
    let mut d = Raster::neu(g, [0; 4]);
    for (nr, f) in liste.iter().chain(stege).enumerate() {
        let (s, c) = f.dreh.sin_cos();
        let [x, z] = f.ort;
        let r = f.mass[0].hypot(f.mass[1]) * 0.5 + 1.5;
        d.kasten([x - r, z - r], [x + r, z + r], |q, p| {
            {
                let (u, v) = (q[0] - x, q[1] - z);
                let a = u * c - v * s;
                let (dx, dz) = (a.abs() - f.mass[0] * 0.5, (v * c + u * s).abs() - f.mass[1] * 0.5);
                let [q0, q1] = q;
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
                let decke = if f.art == Belag::Saum { ((0.45 - abstand) * 120.).min(166.) } else { (0.45 - abstand) * 340. } as u8;
                if decke <= p[0] || f.art == Belag::Gasse && [[1.3, 0.], [-1.3, 0.], [0., 1.3], [0., -1.3]].iter().any(|d| rinne(g, daten, [q[0] + d[0], q[1] + d[1]])) {
                    return;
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
                    // The rows of the corn and of the garden stand on the ridges.
                    let furche = if f.art == Belag::Acker { a / crate::korn::REIHE + 0.5 } else { a / crate::beet::REIHE };
                    (furche.rem_euclid(1.) * 255.) as u8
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
        });
    }
    d
}

/// Carpets of flowers, tall grass and rock that comes through it, 0 to 1 each, before anybody treads on them.
pub fn wild(land: &Land, p: [f32; 2]) -> [f32; 3] {
    let stufe = |a: f32, b: f32, x: f32| {
        let t = ((x - a) / (b - a)).clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    let trocken = stufe(0.7, 1.2, land.y(p)) * if land.ist_fels(p) { 0. } else { 1. };
    let blume = 0.6 * rauschen(p[0] / 11., p[1] / 11., 9101) + 0.4 * rauschen(p[0] / 4.3, p[1] / 4.3, 9102);
    let hoch = 0.65 * rauschen(p[0] / 17., p[1] / 17., 9103) + 0.35 * rauschen(p[0] / 5., p[1] / 5., 9104);
    let [b, h] = [stufe(0.53, 0.70, blume) * trocken, stufe(0.44, 0.68, hoch) * trocken];
    if Gegend::von(land) == Gegend::TAL {
        return [b, h, 0.];
    }
    let [mehr, hoeher, fels] = crate::strich::wuchs(land, p);
    [(b * mehr).min(1.), (h * hoeher).min(1.), fels * trocken]
}

/// How thick the wood stands out there.
pub fn wildnis(x: f32, z: f32) -> f32 {
    let w = 0.7 * rauschen(x / 29., z / 29., 4711) + 0.3 * rauschen(x / 9., z / 9., 4712);
    ((w - 0.22) * 3.4).clamp(0., 1.)
}
/// From the first spade on: the meadow around a site is as trodden as around a house. The last word says whether it is finished.
fn haeuser(welt: &Welt) -> impl Iterator<Item = (u32, Art, [f32; 2], f32, bool)> + '_ {
    let zaehlt = |b: &&regeln::Bau| b.fortschritt() > 0. && !matches!(b.art, Art::Weg | Art::Marktplatz | Art::Steinbruch | Art::Stollen);
    welt.bauten.iter().chain(welt.fremde_bauten()).filter(zaehlt).map(|b| (b.id, b.art, b.ort, b.dreh, b.fertig()))
}

// Store the eaves and pitched roofs beside the terrain and crown heights.
fn dach(spiegel: &mut [u8], g: Gegend, art: Art, ort: [f32; 2], dreh: f32, hier: impl Fn(usize) -> bool) {
    let (s, c) = dreh.sin_cos();
    let [b, t] = art.plan().mass.map(|v| v * 0.5);
    let (n, [x, z]) = (g.n, g.in_feldern(ort));
    let r = b.hypot(t);
    let h = match art {
        Art::Fischer => 1.7,
        Art::Mauer => 2.8,
        Art::Burg | Art::Wachturm => 7.,
        _ => (b * 1.08).clamp(2., 5.),
    };
    for j in (z - r) as usize..=((z + r) as usize).min(n - 1) {
        for i in (x - r) as usize..=((x + r) as usize).min(n - 1) {
            let (u, v) = (i as f32 - x, j as f32 - z);
            let a = (u * c - v * s).abs() / b;
            let f = (v * c + u * s).abs() / t;
            if a.max(f) > 1. || !hier(j * n + i) || (art == Art::Fischer && f > 0.52) {
                continue;
            }
            let p = &mut spiegel[4 * (j * n + i)..];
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
    const TAL: Gegend = Gegend::TAL;
    const N: usize = TAL.n;
    fn bewegt(x: usize, z: usize) -> Aenderung {
        let vorher = vec![0.; (N + 1) * (N + 1)];
        let mut nachher = vorher.clone();
        nachher[z * (N + 1) + x] = 0.5;
        Aenderung::neu(TAL, &vorher, &nachher)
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
        assert_eq!(a.kacheln.len(), 4);
        for x in [-0.5, 0.5] {
            for z in [-0.5, 0.5] {
                assert!(a.hier([x, z]));
                assert!(a.kacheln.contains(&TAL.kachel([x, z]).unwrap()));
            }
        }
        assert!(!a.hier([1.5, 0.5]));
        assert_eq!(bewegt(129, 116).kacheln.len(), 2);
        assert_eq!(bewegt(150, 152).kacheln.len(), 1);
    }
    #[test]
    fn aeusserste_ecken_bleiben_in_der_karte() {
        for ecke in [0, N] {
            let a = bewegt(ecke, ecke);
            assert_eq!(a.kacheln.len(), 1);
            assert_eq!(a.felder.iter().filter(|&&b| b).count(), 1);
        }
    }
    #[test]
    fn giebel_dreht_mit_dem_haus() {
        let mut karte = vec![0; N * N * 4];
        let first = |d: &[u8], x: usize, z: usize| d[4 * (z * N + x) + 3];
        dach(&mut karte, TAL, Art::Uferhaus, [0.5, 0.5], 0., |_| true);
        assert!(first(&karte, 128, 128) > first(&karte, 130, 128));
        assert_eq!(first(&karte, 128, 128), first(&karte, 128, 130));
        assert_eq!(first(&karte, 135, 128), 0);
        karte.fill(0);
        dach(&mut karte, TAL, Art::Uferhaus, [0.5, 0.5], std::f32::consts::FRAC_PI_2, |_| true);
        assert!(first(&karte, 128, 128) > first(&karte, 128, 130));
        assert_eq!(first(&karte, 128, 128), first(&karte, 130, 128));
        assert!(karte.chunks_exact(4).all(|p| p[0] == 0 && p[2] == 0 && p[1] <= p[3]));
    }
}
