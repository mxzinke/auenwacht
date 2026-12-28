use crate::{
    Belag, Flaeche,
    boden::{Boden, sohle, wild},
    form::{BEMALT, Dichte, TOTHOLZ, brocken, feld, karte, krone, radial},
    karte::Kacheln,
    netz::Netz,
    stoff,
    wald::{ort, pflanzung},
};
use godot::{
    classes::{ArrayMesh, MultiMesh, MultiMeshInstance3D, Texture2D},
    prelude::*,
};
use regeln::{Land, Welt, Zufall, land::rauschen};
use std::f32::consts::{PI, TAU};

mod saat;
pub use saat::Saat;
use saat::saee;

struct Gruppe {
    kacheln: Kacheln,
    mitte: Vector3,
    /// Which mesh it shows from near and which beyond so many metres each.
    netze: [usize; 3],
    grenzen: [f32; 2],
    /// Nobody sees it from further off. 0: it always shows.
    bis: f32,
    /// Only what is near enough to be seen is laid out for the chip.
    anzeigen: Option<Anzeige>,
    /// Blades have none until somebody comes near.
    daten: PackedFloat32Array,
    samen: Option<([f32; 2], u64)>,
    gesaet: bool,
    /// Numbers to a plant: its place, on the meadow also its kind.
    zahlen: usize,
    seerosen: bool,
    halme: bool,
    im_wasser: bool,
    steine: bool,
    busch: bool,
}
struct Anzeige {
    satz: Gd<MultiMesh>,
    knoten: Gd<MultiMeshInstance3D>,
    netz: usize,
}
/// What grows on and around one plot.
struct Beet {
    flaeche: Flaeche,
    knoten: Gd<Node3D>,
    gruppen: Vec<Gruppe>,
}
pub struct Kraut {
    eltern: Gd<Node3D>,
    frost: bool,
    weiss: bool,
    gruppen: Vec<Gruppe>,
    beete: Vec<Beet>,
    /// Plots that still wait to be planted, a few in every picture.
    offen: Vec<Flaeche>,
    tuempel: crate::strich::Tuempel,
    feld: Gd<Node3D>,
    buendel: Vec<Gd<ArrayMesh>>,
}

const BUSCH: usize = 0;
const STEIN: usize = 1;
const HALM: usize = 2;
const WEISS: usize = 3;
const FARN: usize = 4;
const SCHILF: usize = 5;
const SEEROSE: usize = 6;
const GELB: usize = 7;
/// The first of the kinds of dead wood, the others follow behind BLOCK.
const HOLZ: usize = 8;
const GRAS: usize = 9;
const RISPEN: usize = 10;
const MOHN: usize = 11;
const FELS: usize = 12;
const BLOCK: usize = 13;
const ARTEN: usize = 14 + TOTHOLZ.len() - 1;
/// Dead wood number so and so of `TOTHOLZ`.
fn totholz(i: usize) -> usize {
    if i == 0 { HOLZ } else { BLOCK + i }
}
fn ist_totholz(art: usize) -> bool {
    art == HOLZ || (BLOCK + 1..ARTEN).contains(&art)
}
/// The same blades from further off, a corner less on either side.
const HALM_FERN: usize = ARTEN;
/// Up to here the middle of a square shows the whole blades.
const NAH: f32 = 36.;
/// One form for all that stands on the meadow: the shader cuts it to the kind of each plant.
const WIESE: usize = ARTEN + 1;
/// The bushes from further off: the first tufts of the near form, grown over the places of the others. Between 70 and
/// 100 metres one passes into the other (kraut.gdshader), and none ever goes out of sight.
const BUSCH_FERN: usize = ARTEN + 2;
/// Up to here from the middle of a square it shows the near form: 100 metres and half its diagonal.
const BUSCH_NAH: f32 = 123.;
const BUSCH_BLEIBT: usize = 8;
/// And from across the land: between 330 and 390 metres a few of those grow over the places of the rest.
const BUSCH_LAND: usize = ARTEN + 3;
const BUSCH_WEIT: f32 = 413.;
const BUSCH_ZULETZT: usize = 2;
/// A handful of mushrooms at the foot of a tree, in autumn. Which kind follows from the number an instance carries where others
/// have their picture: this and the next two, their colours stand in kraut.gdshader.
const PILZE: usize = ARTEN + 4;
const PILZSORTEN: usize = 3;
const PILZ_ERSTER: usize = 16;
const FORMENZAHL: usize = PILZE + 1;
/// What the shader knows them by: those that close first, then, and never.
const SCHLIESST: [f32; 3] = [0.5, 0.8, 1.];
/// Kind, picture, width and height.
const WIESENARTEN: [(usize, usize, f32, f32); 5] =
    [(WEISS, feld::WEISS, 0.74, 0.66), (GELB, feld::GELB, 0.70, 0.62), (MOHN, feld::MOHN, 0.78, 0.70), (GRAS, feld::GRAS, 1.05, 0.84), (RISPEN, feld::RISPEN, 1.10, 1.08)];
/// Metres to a square. The dense blades keep half of it, they change their form with the distance.
const KACHEL: f32 = 32.;
/// So many metres before something shows it is laid out, and so many beyond that it is put away again.
const VORAUS: f32 = 26.;
const HINTERHER: f32 = 60.;

fn zufall(art: usize) -> Zufall {
    Zufall(0x51f3 + art as u64)
}
/// Four mushrooms in a ring, each a stalk and a cap. The alpha says which of the two, the picture is one no plant here has: 13, the corn.
/// Around its middle lies the way from the middle of the cap, for the spots.
fn pilze(n: &mut Netz) {
    let mut w = zufall(PILZE);
    for i in 0..4 {
        let wo = radial(i as f32 * 1.7 + w.zwischen(-0.3, 0.3)) * w.zwischen(0.10, 0.24);
        let (h, r) = (w.zwischen(0.09, 0.19), w.zwischen(0.055, 0.105));
        let schief = radial(w.zahl() * TAU) * 0.02;
        let mut ring = |hoch: f32, weit: f32, normal: f32, art: f32| {
            let mut erster = 0;
            for k in 0..8 {
                let d = radial(k as f32 * TAU / 8.);
                let uv = Vector2::new(0.375, 0.875) + Vector2::new(d.x, d.z) * 0.1 * (weit / r).min(1.);
                let e = n.punkt(wo + schief * hoch / h + d * weit + Vector3::UP * hoch, (d + Vector3::UP * normal).normalized(), Color::from_rgba(1., 1., 1., art), uv);
                erster = if k == 0 { e } else { erster };
            }
            erster
        };
        // From the ground up: foot, neck, gills, rim, shoulder, crown.
        let ringe = [
            ring(-0.02, r * 0.42, 0., 1.),
            ring(h * 0.9, r * 0.27, 0., 1.),
            ring(h * 0.86, r * 0.98, -1.5, 0.8),
            ring(h * 0.93, r, 0.25, 0.),
            ring(h + r * 0.38, r * 0.72, 1.2, 0.),
            ring(h + r * 0.62, r * 0.12, 6., 0.),
        ];
        for (a, b) in ringe.iter().zip(&ringe[1..]) {
            (0..8).for_each(|k| n.viereck(a + k, a + (k + 1) % 8, b + (k + 1) % 8, b + k));
        }
    }
}
/// How far the two cards of a plant stand off its root.
fn versatz(art: usize) -> [f32; 2] {
    let mut w = zufall(art);
    [0; 2].map(|_| w.zwischen(-0.06, 0.06))
}

fn form(art: usize) -> Netz {
    let mut n = Netz::default();
    let (x, y, z) = (Vector3::RIGHT, Vector3::UP, Vector3::BACK);
    let hell = Color::from_rgba(1., 1., 1., 1.);
    let mut w = zufall(art);
    // Cards crossing at the root, leaning outwards.
    let mut kreuz = |n: &mut Netz, art: usize, zahl: usize, breit: f32, hoch: f32, ton: Color| {
        for i in 0..zahl {
            let a = i as f32 * PI / zahl as f32 + 0.3;
            let d = radial(a);
            let quer = d.cross(y);
            let auf = y + d * 0.12 * if i % 2 == 0 { 1. } else { -1. };
            karte(n, art, auf * hoch * 0.49 + d * w.zwischen(-0.06, 0.06), quer * breit, auf * hoch, y, ton);
        }
    };
    match art {
        BUSCH | BUSCH_FERN | BUSCH_LAND => {
            let ballen = [(-0.42, 0.34, 0.12, 0.50), (0.05, 0.50, -0.06, 0.62), (0.52, 0.28, 0.16, 0.44), (0.1, 0.24, 0.5, 0.40)]
                .map(|(x, h, z, r)| (Vector3::new(x, h, z), Vector3::new(r, r * 0.86, r)));
            let zahl = if art == BUSCH { 38 } else { BUSCH_BLEIBT };
            krone(&mut n, feld::BUSCH, &ballen, zahl, 0.60, Color::from_rgba(0.100, 0.160, 0.034, 1.), &mut Zufall(77), Dichte::Ganz);
            let innen = ballen.len();
            n.deckung_ab(0, SCHLIESST[1]);
            n.deckung_ab(innen * 4, SCHLIESST[2]);
            n.deckung_ab((innen + BUSCH_ZULETZT) * 4, SCHLIESST[1]);
            n.deckung_ab((innen + BUSCH_BLEIBT) * 4, SCHLIESST[0]);
            if art == BUSCH_LAND {
                n = n.nur(innen * 4..(innen + BUSCH_ZULETZT) * 4);
            }
        }
        STEIN => return brocken(311, 1, 9),
        FELS => return brocken(90217, 2, 16),
        BLOCK => return brocken(4471, 2, 13),
        a if ist_totholz(a) => TOTHOLZ[if a == HOLZ { 0 } else { a - BLOCK }](&mut n),
        PILZE => pilze(&mut n),
        HALM | HALM_FERN => {
            let mut w = zufall(HALM);
            // Slender tapered blades with an independent curl: every other one arches, the rest stand straight.
            for i in 0..if art == HALM { 9 } else { 7 } {
                let d = radial(i as f32 * 2.4 + w.zwischen(-0.4, 0.4));
                let quer = d.cross(y);
                let (h, weit) = (w.zwischen(0.15, 0.33), w.zwischen(0.05, 0.17));
                let start = radial(w.zahl() * 6.28) * w.zwischen(0.02, 0.15) - y * 0.03;
                let knick = start + d * weit * 0.4 + y * h * 0.66;
                let ende = start + d * weit * 1.3 + y * h + quer * w.zwischen(-0.05, 0.05);
                let farbe = Color::from_rgb(w.zwischen(0.90, 1.14), 1., w.zwischen(0.8, 1.1));
                if art == HALM_FERN || i % 2 == 1 {
                    // As much green as the bent one, in a single stroke. From further off they are broader, or they would flicker.
                    let halb = if art == HALM_FERN { 0.029 } else { 0.017 };
                    let a = n.punkt(start - quer * halb, y, farbe, Vector2::ZERO);
                    n.punkt(start + quer * halb, y, farbe, Vector2::ZERO);
                    n.punkt(ende, y, farbe, Vector2::RIGHT);
                    n.dreieck(a, a + 1, a + 2);
                    continue;
                }
                let a = n.punkt(start - quer * 0.013, y, farbe, Vector2::ZERO);
                n.punkt(start + quer * 0.013, y, farbe, Vector2::ZERO);
                n.punkt(knick + quer * 0.012, y, farbe, Vector2::new(0.62, 0.));
                n.punkt(knick - quer * 0.012, y, farbe, Vector2::new(0.62, 0.));
                n.punkt(ende, y, farbe, Vector2::RIGHT);
                n.viereck(a, a + 1, a + 2, a + 3);
                n.dreieck(a + 3, a + 2, a + 4);
            }
        }
        WIESE => {
            // Corners and direction are for the shader. It stands there as the biggest of them, so nothing is culled too early.
            for i in 0..2 {
                let d = radial(i as f32 * PI / 2. + 0.3);
                let neigt = Color::from_rgba(1., 1., 1., 1. - i as f32);
                let mut e = 0;
                for (u, v) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
                    e = n.punkt(d.cross(y) * 1.1 * (u - 0.5) + y * 1.08 * v, d, neigt, Vector2::new(u, v));
                }
                n.viereck(e - 3, e - 2, e - 1, e);
            }
        }
        SCHILF => kreuz(&mut n, feld::SCHILF, 3, 1.15, 1.45, hell),
        FARN => {
            for i in 0..3 {
                let d = radial(i as f32 * 2.094);
                let auf = (y * 0.72 + d * 0.62) * 0.78;
                karte(&mut n, feld::FARN, auf * 0.46, d.cross(y) * 1.05, auf, y, hell);
            }
        }
        SEEROSE => karte(&mut n, feld::SEEROSE, y * 0.027, x * 1.35, z * -1.35, y, hell),
        _ => unreachable!(),
    }
    n
}

/// Plants of one mesh around one middle, as numbers for Godot.
struct Gesaet {
    mitte: Vector3,
    /// Numbers to a plant, see `Gruppe`.
    zahlen: usize,
    kacheln: Kacheln,
    daten: Vec<f32>,
}
impl Gesaet {
    /// Plants of one kind, seen `bis` metres far.
    fn gruppe(&self, art: usize, bis: f32) -> Gruppe {
        Gruppe {
            kacheln: self.kacheln.clone(),
            mitte: self.mitte,
            netze: [art; 3],
            grenzen: [f32::MAX; 2],
            bis,
            anzeigen: None,
            daten: PackedFloat32Array::from(self.daten.as_slice()),
            samen: None,
            gesaet: true,
            zahlen: self.zahlen,
            seerosen: false,
            halme: false,
            im_wasser: false,
            steine: false,
            busch: false,
        }
    }
}
impl Gruppe {
    fn zahl(&self) -> usize {
        self.daten.len() / self.zahlen
    }
    fn auslegen(&mut self, eltern: &mut Gd<Node3D>, buendel: &[Gd<ArrayMesh>], netz: usize) {
        let bunt = self.zahlen > 12;
        let (mut satz, knoten) = pflanzung(eltern, &buendel[netz], self.mitte, if bunt { 0 } else { self.zahl() }, false, self.bis);
        if bunt {
            satz.set_use_custom_data(true);
            satz.set_instance_count(self.zahl() as i32);
        }
        satz.set_buffer(&self.daten);
        self.anzeigen = Some(Anzeige { satz, knoten, netz });
    }
    /// After its plants have changed.
    fn erneuern(&mut self) {
        if let Some(a) = &mut self.anzeigen {
            a.satz.set_buffer(&self.daten);
        }
    }
    fn verstecken(&mut self, weg: bool) {
        if let Some(a) = &mut self.anzeigen {
            a.satz.set_visible_instance_count(if weg { 0 } else { -1 });
        }
    }
}
fn halm(ort: Vector3, a: f32, k: f32, h: f32) -> Transform3D {
    Transform3D::new(Basis::from_axis_angle(Vector3::UP, a) * Basis::from_scale(Vector3::new(k, h, k)), ort)
}

impl Kraut {
    pub fn neu(eltern: &mut Gd<Node3D>, land: &Land, boden: &mut Boden, saat: Saat) -> Self {
        let mut m = stoff("kraut", &["blatt", "reisig"]);
        boden.binde(&mut m);
        let mut wuchs = [Vector4::ZERO; 16];
        for (art, bild, breit, hoch) in WIESENARTEN {
            let [a, b] = versatz(art);
            wuchs[bild] = Vector4::new(breit, hoch, a, b);
        }
        m.set_shader_parameter("wuchs", &PackedVector4Array::from(wuchs.as_slice()).to_variant());
        m.set_shader_parameter("zuschnitt", &PackedVector4Array::from(BEMALT.map(|[l, u, r, o]| Vector4::new(l, u, r, o)).as_slice()).to_variant());
        let mut fels = stoff("fels", &["gestein", "gesteinshang"]);
        boden.binde(&mut fels);
        let mut gras = stoff("halm", &[]);
        boden.binde(&mut gras);
        let mut holz = stoff("bruchholz", &["borke", "feld"]);
        boden.binde(&mut holz);
        // The kinds of the meadow share one.
        let einzeln = |a: usize| WIESENARTEN.iter().all(|w| w.0 != a);
        static FORMEN: std::sync::OnceLock<Vec<Netz>> = std::sync::OnceLock::new();
        if FORMEN.get().is_none() {
            let _ = FORMEN.set(crate::atem::viele(&(0..FORMENZAHL).collect::<Vec<_>>(), |a| if einzeln(*a) { form(*a) } else { Netz::default() }));
        }
        let buendel: Vec<_> = (0..FORMENZAHL)
            .map(|a| {
                if !einzeln(a) {
                    return ArrayMesh::new_gd();
                }
                crate::atem::atme();
                FORMEN.get().unwrap()[a].fertig(match a {
                    STEIN | FELS | BLOCK => &fels,
                    HALM | HALM_FERN => &gras,
                    a if ist_totholz(a) => &holz,
                    _ => &m,
                })
            })
            .collect();
        let feld = Node3D::new_alloc();
        eltern.add_child(&feld);
        let saat = saat.hole();
        boden.beschatten(saat.schatten);
        let mut gruppen = vec![];
        for (ecke, z) in &saat.halme {
            let mitte = ort(land, ecke.map(|v| v + saat::QUADRAT / 2.));
            // At first they count as nowhere, `zeige` sows them.
            let leer = Gesaet { mitte, zahlen: 12, kacheln: Kacheln::new(), daten: vec![] };
            gruppen.push(Gruppe { netze: [HALM, HALM_FERN, HALM_FERN], grenzen: [NAH, f32::MAX], halme: true, samen: Some((*ecke, z.0)), gesaet: false, ..leer.gruppe(HALM, 62.) });
        }
        for (art, bis, p) in saat.gross.iter().filter(|g| !g.2.daten.is_empty()) {
            let a = *art;
            let g = Gruppe { seerosen: a == SEEROSE, im_wasser: matches!(a, SEEROSE | SCHILF), steine: matches!(a, STEIN | FELS | BLOCK), busch: a == BUSCH, ..p.gruppe(a, *bis) };
            gruppen.push(if a == BUSCH { Gruppe { netze: [BUSCH, BUSCH_FERN, BUSCH_LAND], grenzen: [*bis, BUSCH_WEIT], bis: 0., ..g } } else { g });
        }
        gruppen.extend(saat.adern.iter().map(|p| p.gruppe(STEIN, 105.)));
        crate::atem::atme();
        boden.flaechen(&[], &[]);
        Self { eltern: eltern.clone(), feld, buendel, beete: vec![], offen: vec![], tuempel: crate::strich::Tuempel::neu(land), gruppen, frost: false, weiss: false }
    }
    /// Lays out what the eye comes near to and puts away what it leaves behind.
    pub fn zeige(&mut self, land: &Land, boden: &Boden, auge: Vector3) {
        // What is in sight has to be there, what is about to be takes its turn.
        let mut frei = 3;
        for g in &mut self.gruppen {
            let d = auge.distance_to(g.mitte);
            let weit = if g.bis > 0. { g.bis } else { f32::MAX };
            let netz = g.netze[g.grenzen.iter().filter(|w| d >= **w).count()];
            if d > weit + HINTERHER {
                if let Some(mut a) = g.anzeigen.take() {
                    a.knoten.queue_free();
                }
                if g.samen.is_some() && g.gesaet {
                    (g.gesaet, g.daten) = (false, PackedFloat32Array::new());
                    g.kacheln.clear();
                }
                continue;
            }
            match &mut g.anzeigen {
                Some(a) if a.netz != netz => {
                    a.netz = netz;
                    a.satz.set_mesh(&self.buendel[netz]);
                }
                Some(_) => (),
                None if g.gesaet && g.daten.is_empty() => (),
                None if d < weit || d < weit + VORAUS && frei > 0 => {
                    if d >= weit {
                        frei -= 1;
                    }
                    if let (Some((ecke, z)), false) = (g.samen, g.gesaet) {
                        let neu = saee(land, g.mitte, &[(0, &saat::halme(ecke, &mut Zufall(z), land, boden.daten(), &self.tuempel))]);
                        (g.gesaet, g.kacheln) = (true, neu.kacheln);
                        g.daten = PackedFloat32Array::from(neu.daten.as_slice());
                        // Bare rock or water.
                        if g.daten.is_empty() {
                            continue;
                        }
                    }
                    g.auslegen(&mut self.eltern, &self.buendel, netz);
                    g.verstecken(self.frost && g.seerosen || self.weiss && g.halme);
                    crate::atem::atme();
                }
                None => (),
            }
        }
    }
    /// Water lilies go down with the ice and come up again once it is gone.
    pub fn frost(&mut self, eis: f32) {
        let weg = if self.frost { eis > 0. } else { eis > 6. };
        if weg != self.frost {
            self.frost = weg;
            for g in self.gruppen.iter_mut().filter(|g| g.seerosen) {
                g.verstecken(weg);
            }
        }
    }
    /// Whoever builds a stage cuts the reed there, and where the boat lies beside it.
    pub fn am_steg(&mut self, stege: &[Flaeche]) {
        self.raeume(stege, |g| g.im_wasser, |_| [2.5, 2.5]);
    }
    /// Nor does reed grow through a boat drawn ashore, or a boulder lie in it.
    pub fn am_boot(&mut self, boot: Flaeche) {
        self.raeume(&[boot], |g| g.im_wasser || g.steine, |gross| [gross + 0.1; 2]);
    }
    /// Boulders get rolled away before the boards of a threshing floor are laid.
    pub fn an_der_tenne(&mut self, tennen: &[Flaeche]) {
        self.raeume(tennen, |g| g.steine, |gross| [gross * 1.1 + 0.2; 2]);
    }
    /// Bushes are cleared and boulders rolled away before anybody unloads a cart. The grass stays.
    pub fn am_ladeplatz(&mut self, plaetze: &[Flaeche]) {
        self.raeume(plaetze, |g| g.steine || g.busch, |gross| [gross * 0.8; 2]);
    }
    /// Takes away what stands on these plots or as near to them as `rand` says for something of this size.
    fn raeume(&mut self, plaetze: &[Flaeche], welche: impl Fn(&Gruppe) -> bool, rand: impl Fn(f32) -> [f32; 2]) {
        for g in self.gruppen.iter_mut().filter(|g| welche(g)) {
            let mut neu = false;
            for t in g.daten.as_mut_slice().chunks_exact_mut(g.zahlen) {
                let (x, z) = (g.mitte.x + t[3], g.mitte.z + t[11]);
                let steht = t[0] != 0. || t[2] != 0.;
                let rand = rand(t[0].hypot(t[8]));
                if steht
                    && plaetze.iter().any(|f| {
                        let (s, c) = f.dreh.sin_cos();
                        let (dx, dz) = (x - f.ort[0], z - f.ort[1]);
                        (dx * c - dz * s).abs() < f.mass[0] / 2. + rand[0] && (dx * s + dz * c).abs() < f.mass[1] / 2. + rand[1]
                    })
                {
                    for i in [0, 1, 2, 4, 5, 6, 8, 9, 10] {
                        t[i] = 0.;
                    }
                    neu = true;
                }
            }
            if neu {
                g.erneuern();
            }
        }
    }
    /// Under deep snow no blade looks out, see halm.gdshader: then none is drawn.
    pub fn verschneit(&mut self, schnee: f32) {
        let weg = schnee >= 0.9;
        if weg != self.weiss {
            self.weiss = weg;
            for g in self.gruppen.iter_mut().filter(|g| g.halme) {
                g.verstecken(weg);
            }
        }
    }
    pub fn ebnen(&mut self, land: &Land, a: &crate::boden::Aenderung) {
        for g in self.gruppen.iter_mut().chain(self.beete.iter_mut().flat_map(|b| &mut b.gruppen)) {
            if a.kacheln.is_disjoint(&g.kacheln) {
                continue;
            }
            let mut neu = false;
            for t in g.daten.as_mut_slice().chunks_exact_mut(g.zahlen) {
                let p = [g.mitte.x + t[3], g.mitte.z + t[11]];
                if a.hier(p) {
                    let h = sohle(p, land.y(p));
                    if h < 0. && (g.mitte.y + t[7]).abs() < 0.0001 {
                        continue;
                    }
                    t[7] = h - g.mitte.y;
                    neu = true;
                }
            }
            if neu {
                g.erneuern();
            }
        }
    }
    /// These plots there shall be. What stays as it is keeps its plants.
    pub fn felder(&mut self, liste: &[Flaeche]) {
        let mut da = vec![false; self.beete.len()];
        self.offen.clear();
        for f in liste {
            match self.beete.iter().enumerate().position(|(i, b)| !da[i] && b.flaeche == *f) {
                Some(i) => da[i] = true,
                None => self.offen.push(*f),
            }
        }
        let mut da = da.into_iter();
        let offen = &self.offen;
        self.beete.retain_mut(|b| {
            // The old crop stands until the new one is there.
            let bleibt = da.next().unwrap() || offen.iter().any(|f| b.flaeche.wo(f));
            if !bleibt {
                b.knoten.queue_free();
            }
            bleibt
        });
    }
    /// Plants some of the waiting plots, at the start all of them.
    pub fn ruht(&self) -> bool {
        self.offen.is_empty()
    }
    pub fn weiter(&mut self, land: &Land) {
        let mut frei = if self.beete.is_empty() { usize::MAX } else { 700 };
        while frei > 0 && !self.offen.is_empty() {
            let f = self.offen.remove(0);
            crate::atem::atme();
            let mut knoten = Node3D::new_alloc();
            self.feld.add_child(&knoten);
            let mut gruppen = vec![];
            self.bepflanze(land, &f, &mut gruppen);
            for g in &mut gruppen {
                g.auslegen(&mut knoten, &self.buendel, WIESE);
            }
            let zahl: usize = gruppen.iter().map(Gruppe::zahl).sum();
            if let Some(i) = self.beete.iter().position(|b| b.flaeche != f && b.flaeche.wo(&f)) {
                self.beete.swap_remove(i).knoten.queue_free();
            }
            self.beete.push(Beet { flaeche: f, knoten, gruppen });
            frei = frei.saturating_sub(zahl.max(1));
        }
    }
    fn bepflanze(&self, land: &Land, f: &Flaeche, gruppen: &mut Vec<Gruppe>) {
        let (s, c) = f.dreh.sin_cos();
        if f.art == Belag::Burghof {
            return;
        }
        if matches!(f.art, Belag::Hof | Belag::Weide | Belag::Markt | Belag::Beet | Belag::Acker) {
            let mut z = Zufall(0x43f81ef8 + f.ort[0].to_bits() as u64);
            let mut rand: [Vec<Transform3D>; 3] = Default::default();
            let [x, v] = f.mass.map(|m| m * 0.5);
            for seite in [-1., 1.] {
                for quer in [true, false] {
                    let (l, b) = if quer { (x, v) } else { (v, x) };
                    let mut u = -l;
                    while u < l {
                        let a = seite * (b + z.zwischen(0.27, 0.91));
                        let (i, j) = if quer { (u, a) } else { (a, u) };
                        if f.art == Belag::Weide && crate::boden::kahl([i, j]) < 0.35 {
                            u += z.zwischen(0.23, 0.69);
                            continue;
                        }
                        let p = ort(land, [f.ort[0] + i * c + j * s, f.ort[1] + j * c - i * s]);
                        let k = z.zwischen(0.34, 0.78);
                        let gruppe = if z.zahl() < 0.82 { 0 } else { 1 + z.unter(2) };
                        rand[gruppe].push(halm(p, z.zahl() * TAU, k, k));
                        u += z.zwischen(0.23, 0.69);
                    }
                }
            }
            let sorten = [(feld::GRAS, rand[0].as_slice()), (feld::WEISS, &rand[1]), (feld::GELB, &rand[2])];
            gruppen.push(saee(land, ort(land, f.ort), &sorten).gruppe(WIESE, if f.art == Belag::Beet { 130. } else { 80. }));
        }
        if f.art != Belag::Weide {
            return;
        }
        let mut orte = vec![];
        let mut z = Zufall(0xfeba30143172);
        let [x, v] = f.mass.map(|m| m * 0.5 - 0.25);
        for _ in 0..(x * v * 1.6) as usize {
            let (a, b) = (z.zwischen(-x, x), z.zwischen(-v, v));
            if crate::boden::kahl([a, b]) < 0.3 {
                continue;
            }
            let p = ort(land, [f.ort[0] + a * c + b * s, f.ort[1] + b * c - a * s]);
            let k = z.zwischen(0.30, 0.62);
            orte.push(halm(p, z.zahl() * 6.28, k, k));
        }
        gruppen.push(saee(land, ort(land, f.ort), &[(feld::GRAS, &orte)]).gruppe(WIESE, 170.));
    }
}

#[cfg(test)]
mod proben {
    use super::*;
    #[test]
    fn der_ferne_busch_ist_der_anfang_des_nahen() {
        let [nah, fern] = [BUSCH, BUSCH_FERN].map(form);
        assert!(nah.beginnt_mit(&fern));
        assert_eq!([nah, fern, form(BUSCH_LAND)].map(|n| n.dreiecke()), [84, 24, 4]);
    }
}

impl Kraut {
    pub(super) fn am_strahl(&self, nah: &impl Fn([f32; 2], f32) -> bool, zeig: &mut impl FnMut(Vector3, crate::Bewuchs, f32, f32)) {
        for g in self.gruppen.iter().filter(|g| (g.steine || g.busch) && g.anzeigen.is_some() && nah([g.mitte.x, g.mitte.z], 27.)) {
            for t in g.daten.as_slice().chunks_exact(g.zahlen) {
                let p = g.mitte + Vector3::new(t[3], t[7], t[11]);
                if !nah([p.x, p.z], 4.) || t[5] <= 0. {
                    continue;
                }
                let breit = t[0].hypot(t[8]);
                if breit > 0.15 {
                    zeig(p, if g.busch { crate::Bewuchs::Busch } else { crate::Bewuchs::Fels }, breit * 0.8, t[5])
                }
            }
        }
    }
}
