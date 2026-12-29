//! The opening: a night over the town turns into a morning, the board with the name falls into its chains, and the menu unrolls below it.
//! Everything hangs on one clock, and that one follows the sound. Nothing here waits for the village, which is being built meanwhile.
//! Times and sounds belong together with klangwerk/auftritt.py, the pictures come from werkzeug/titelbild.
use crate::fenster::Fenster;
use crate::formen::lade;
use godot::classes::control::{LayoutPreset, MouseFilter};
use godot::classes::line_2d::LineTextureMode;
use godot::classes::*;
use godot::prelude::*;
use std::cell::{Cell, RefCell};

/// When the board has fallen into its chains, in the long opening and in the short one, and when the menu follows.
const SCHLAG: [f32; 2] = [12.4, 1.7];
const BRETTER: [f32; 2] = [14.15, 2.35];
/// From here on the morning stands still.
const TAG_DA: f32 = 14.2;
/// And here the town takes its place, once board and menu hang still: it wants the machine for a moment.
const STADT_DA: f32 = 16.2;
/// The first light, where the short opening has got to when its board falls.
const NACHT_VORBEI: f32 = 9.6;
/// How far into the piece of music the board falls.
const MUSIK_SCHLAG: f32 = 12.;
/// When Wendelin looks in, and after how long in the menu he does it again.
const GRUSS: [f32; 2] = [17.6, 4.4];
const LANGEWEILE: f32 = 100.;
/// Only at every so many starts he has something to say.
const SELTEN: usize = 4;
const TAU: f32 = std::f32::consts::TAU;

thread_local! {
    /// The hour of the picture, in seconds of the long opening, and the clock everything else runs by.
    static STAND: Cell<(f32, f32, f32)> = const { Cell::new((TAG_DA, 0., -99.)) };
    static BRETTER_DA: RefCell<Vec<Brett>> = const { RefCell::new(Vec::new()) };
    static MORGENRUHE: Cell<f32> = const { Cell::new(0.) };
    static MUSIK_BIS: Cell<f32> = const { Cell::new(0.) };
}
/// Whether the music of the opening still plays; then nothing else may begin.
pub fn musiziert() -> bool {
    MUSIK_BIS.get() > 0.
}

/// The two roosters on the soundtrack have the morning to themselves.
pub fn morgenruhe() -> bool {
    MORGENRUHE.get() > 0.
}

/// The round of the night watchman: up the lane between the houses to the green, past the garden fence.
const RUNDE: [[f32; 3]; 5] = [[11.4, 0.75, 15.9], [8.9, 0.5, 13.0], [6.3, 0.22, 9.5], [3.6, -0.12, 5.4], [0.2, -0.45, 0.2]];
/// One second per complete stride. The length and the position of the flame come from the
/// very same poses as the sprite sheet (werkzeug/waechterbild.py).
#[derive(serde::Deserialize)]
struct Wachgang {
    doppelschritt: f32,
    flamme: Vec<[f32; 2]>,
    rast: Vec<f32>,
    dauer: f32,
}
impl Wachgang {
    fn schritt(&self, nacht: f32, morgen: f32) -> (Vector3, usize, Vector2) {
        // After two strides, bring the right foot alongside the left, and stand watch
        // until dawn. The world position through both transitions follows the left toe.
        let zeit = nacht.min(2.25) + morgen;
        let tick = (zeit * 48.).round() as usize;
        let (weg, bild) = if nacht >= 2. && (97..120).contains(&tick) {
            let i = match tick {
                97..108 => tick - 97,
                108 => 12 + (((nacht - 2.25).max(0.) / self.dauer * 24.) as usize % 24),
                _ => tick - 109 + 36,
            };
            (2. * self.doppelschritt + self.rast[i], 48 + i)
        } else {
            (tick as f32 * self.doppelschritt / 48., tick % 48)
        };
        (runde(weg), bild, Vector2::from_array(self.flamme[bild]))
    }
}
const FAHRT: Vector3 = Vector3::new(0.8, -0.5, -5.5);
/// Where he is after so many metres.
fn runde(weit: f32) -> Vector3 {
    let mut rest = weit;
    for p in RUNDE.windows(2) {
        let (a, b) = (Vector3::from_array(p[0]), Vector3::from_array(p[1]));
        let l = a.distance_to(b);
        if rest < l {
            return a.lerp(b, rest / l);
        }
        rest -= l;
    }
    Vector3::from_array(RUNDE[RUNDE.len() - 1])
}
/// A value over time: through these points, soft at each of them.
fn lauf(t: f32, p: &[(f32, f32)]) -> f32 {
    if t <= p[0].0 {
        return p[0].1;
    }
    for w in p.windows(2) {
        if t < w[1].0 {
            let u = (t - w[0].0) / (w[1].0 - w[0].0);
            return w[0].1 + (w[1].1 - w[0].1) * u * u * (3. - 2. * u);
        }
    }
    p[p.len() - 1].1
}
fn farblauf(t: f32, p: &[(f32, [f32; 3])]) -> Vector3 {
    let k = |i: usize| lauf(t, &p.iter().map(|p| (p.0, p.1[i])).collect::<Vec<_>>());
    Vector3::new(k(0), k(1), k(2))
}

#[derive(serde::Deserialize)]
struct Blick {
    auge: [f32; 3],
    achsen: [[f32; 3]; 3],
    fov: f32,
    seiten: f32,
    kamine: Vec<[f32; 3]>,
}
/// The painted town, with smoke and pigeons. Hangs in the curtain and goes with it.
pub struct Morgen {
    stoff: Gd<ShaderMaterial>,
    rauch: Gd<ShaderMaterial>,
    voegel: Gd<ShaderMaterial>,
    schwarm: Gd<MultiMeshInstance2D>,
    auge: Vector3,
    sicht: Basis,
    brenn: f32,
    gang: Wachgang,
    nacht: Option<f32>,
    davor: f32,
}
const PUFFE: usize = 34;
const TAUBEN: i32 = 30;
pub fn stoff(name: &str) -> Gd<ShaderMaterial> {
    let mut m = ShaderMaterial::new_gd();
    if let Some(s) = lade::<Shader>(&format!("res://shader/{name}.gdshader")) {
        m.set_shader(&s);
    }
    m
}
pub fn malerei(name: &str) -> Option<Gd<Texture2D>> {
    lade::<Texture2D>(&format!("res://bilder/{name}.webp"))
}
fn viele(netz: &Gd<ArrayMesh>, stoff: &Gd<ShaderMaterial>, werte: &[[f32; 4]]) -> Gd<MultiMeshInstance2D> {
    let mut m = MultiMesh::new_gd();
    m.set_transform_format(multi_mesh::TransformFormat::TRANSFORM_2D);
    m.set_use_custom_data(true);
    m.set_mesh(netz);
    m.set_instance_count(werte.len() as i32);
    for (i, w) in werte.iter().enumerate() {
        m.set_instance_transform_2d(i as i32, Transform2D::IDENTITY);
        m.set_instance_custom_data(i as i32, Color::from_rgba(w[0], w[1], w[2], w[3]));
    }
    let mut k = MultiMeshInstance2D::new_alloc();
    k.set_multimesh(&m);
    k.set_material(stoff);
    // The shader puts every piece in its place, Godot only knows where they were laid down.
    RenderingServer::singleton().canvas_item_set_custom_rect_ex(k.get_canvas_item(), true).rect(Rect2::new(Vector2::splat(-1e5), Vector2::splat(2e5))).done();
    k
}
fn netz(ecken: &[[f32; 2]], uv: &[[f32; 2]]) -> Gd<ArrayMesh> {
    let mut a = VarArray::new();
    a.resize(mesh::ArrayType::MAX.ord() as usize, &Variant::nil());
    let p: PackedVector2Array = ecken.iter().map(|e| Vector2::new(e[0], e[1])).collect();
    let u: PackedVector2Array = uv.iter().map(|e| Vector2::new(e[0], e[1])).collect();
    a.set(mesh::ArrayType::VERTEX.ord() as usize, &p.to_variant());
    a.set(mesh::ArrayType::TEX_UV.ord() as usize, &u.to_variant());
    let mut n = ArrayMesh::new_gd();
    n.add_surface_from_arrays(mesh::PrimitiveType::TRIANGLES, &a);
    n
}
/// A pigeon as triangles: along the body and to the side, and as second pair how high above it and how far inside its rim, for soft edges.
fn taube() -> (Vec<[f32; 2]>, Vec<[f32; 2]>) {
    // From above: beak, head, neck, shoulder, rump, fanned tail. From the side: beak, crown, back, tail, belly, breast, throat.
    const OBEN: [[f32; 2]; 7] = [[0.37, 0.], [0.29, 0.045], [0.22, 0.035], [0.08, 0.085], [-0.14, 0.045], [-0.36, 0.13], [-0.39, 0.]];
    const SEITE: [[f32; 2]; 9] = [[0.37, 0.015], [0.29, 0.065], [0.20, 0.035], [0.04, 0.060], [-0.18, 0.020], [-0.39, 0.], [-0.16, -0.045], [0.06, -0.095], [0.23, -0.040]];
    // The rim of a wing from its root in front round the tip, and the bone in it.
    const FLUEGEL: [[f32; 2]; 8] = [[0.13, 0.05], [0.18, 0.18], [0.17, 0.34], [0.05, 0.50], [-0.13, 0.65], [-0.12, 0.46], [-0.13, 0.28], [-0.12, 0.05]];
    const KNOCHEN: [[f32; 2]; 3] = [[0.03, 0.05], [0.06, 0.30], [-0.05, 0.51]];
    let (mut ecken, mut uv) = (vec![], vec![]);
    let mut drei = |e: [[f32; 4]; 3]| {
        for [x, y, hoch, innen] in e {
            ecken.push([x, y]);
            uv.push([hoch, innen]);
        }
    };
    for p in OBEN.windows(2) {
        for s in [-1., 1.] {
            drei([[p[0][0], s * p[0][1], 0., 0.], [p[1][0], s * p[1][1], 0., 0.], [0., 0., 0., 1.]]);
        }
    }
    for i in 0..SEITE.len() {
        let (a, b) = (SEITE[i], SEITE[(i + 1) % SEITE.len()]);
        drei([[a[0], 0., a[1], 0.], [b[0], 0., b[1], 0.], [0., 0., 0., 1.]]);
    }
    let am = |p: [f32; 2]| *KNOCHEN.iter().min_by(|a, b| (a[1] - p[1]).abs().total_cmp(&(b[1] - p[1]).abs())).expect("a wing has bones");
    for s in [-1., 1.] {
        let mut lege =
            |a: [f32; 2], b: [f32; 2], c: [f32; 2], innen: [f32; 3]| drei([[a[0], s * a[1], 0., innen[0]], [b[0], s * b[1], 0., innen[1]], [c[0], s * c[1], 0., innen[2]]]);
        for p in FLUEGEL.windows(2) {
            let (a, b) = (am(p[0]), am(p[1]));
            lege(p[0], p[1], a, [0., 0., 1.]);
            if a != b {
                lege(p[1], a, b, [0., 1., 1.]);
            }
        }
    }
    (ecken, uv)
}
impl Morgen {
    pub fn neu(flaeche: &mut Gd<Control>) -> Option<(Self, Gd<ShaderMaterial>)> {
        let b: Blick = serde_json::from_str(&FileAccess::get_file_as_string("res://bilder/auftritt.json").to_string()).ok()?;
        let gang: Wachgang = serde_json::from_str(include_str!("../../werkzeug/wachgang.json")).ok()?;
        if gang.flamme.len() != 96 || gang.rast.len() != 48 || gang.dauer <= 0. {
            return None;
        }
        let mut boden = stoff("titelbild");
        // The night is all that is seen at first, the others come from another core.
        for (feld, name) in [
            ("nacht", "titel_nacht"),
            ("licht", "titel_licht"),
            ("karte", "titel_karte"),
            ("mann", "titel_waechter"),
            ("rausch", "rauschen"),
            ("blau", "titel_blau"),
            ("gold", "titel_gold"),
        ] {
            if let Some(t) = malerei(name) {
                boden.set_shader_parameter(feld, &t.to_variant());
            }
        }
        let karte = malerei("titel_karte").to_variant();
        let (mut rauch, mut voegel) = (stoff("titelrauch"), stoff("titelvoegel"));
        rauch.set_shader_parameter("rausch", &malerei("rauschen").to_variant());
        let achsen = Basis::from_rows(
            Vector3::new(b.achsen[0][0], b.achsen[1][0], b.achsen[2][0]),
            Vector3::new(b.achsen[0][1], b.achsen[1][1], b.achsen[2][1]),
            Vector3::new(b.achsen[0][2], b.achsen[1][2], b.achsen[2][2]),
        );
        for m in [&mut boden, &mut rauch, &mut voegel] {
            m.set_shader_parameter("karte", &karte);
            m.set_shader_parameter("auge", &Vector3::from_array(b.auge).to_variant());
            m.set_shader_parameter("achsen", &achsen.to_variant());
            m.set_shader_parameter("seiten", &b.seiten.to_variant());
            m.set_shader_parameter("brenn", &(1. / (b.fov * 0.5).to_radians().tan()).to_variant());
        }
        let puffe: Vec<[f32; 4]> = b.kamine.iter().flat_map(|k| (0..PUFFE).map(|i| [k[0], k[1], k[2], ((i as f32 + 0.5) / PUFFE as f32 + k[0].abs() * 0.37).fract()])).collect();
        let vier = [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]];
        let quadrat = netz(&vier, &vier.map(|e: [f32; 2]| [e[0] + 0.5, e[1] + 0.5]));
        flaeche.add_child(&viele(&quadrat, &rauch, &puffe));
        let (ecken, uv) = taube();
        let mut z = 0.37f32;
        let mut los = || {
            z = (z * 97.13 + 0.271).fract();
            z
        };
        let tauben: Vec<[f32; 4]> = (0..TAUBEN).map(|_| [los(), los(), los(), los()]).collect();
        let schwarm = viele(&netz(&ecken, &uv), &voegel, &tauben);
        flaeche.add_child(&schwarm);
        Some((
            Self {
                stoff: boden.clone(),
                rauch,
                voegel,
                schwarm,
                auge: Vector3::from_array(b.auge),
                sicht: achsen.transposed(),
                brenn: 1. / (b.fov * 0.5).to_radians().tan(),
                gang,
                nacht: None,
                davor: 0.,
            },
            boden,
        ))
    }
    /// Keep a single clock for mist, footsteps and the fires through the handover.
    pub fn nacht(&mut self, seit: f32, anteil: f32) -> Vector2 {
        self.nacht = Some(anteil);
        self.davor = seit;
        // The centre of the flame, relative to the centre of the window (titelbild.gdshader).
        let v = self.sicht * (runde(0.) - self.auge) - FAHRT;
        let [x, y] = self.gang.flamme[0];
        Vector2::new(v.x + x, -v.y - y) * (450. * self.brenn / -v.z)
    }
    pub fn morgen(&mut self) {
        self.nacht = None;
    }
    /// As it looks at this moment of the opening.
    pub fn stelle(&mut self, g: Vector2) {
        let (t, uhr, feuer) = if self.nacht.is_some() { (0., 0., 0.) } else { STAND.get() };
        let uhr = uhr + self.davor.max(0.);
        let feuer = if self.davor > 0. { -8. } else { feuer };
        // From close over the roofs back to where the eye stays.
        let weg = 1. - lauf(t, &[(0., 0.), (3., 0.13), (12.8, 1.)]);
        let fahrt = FAHRT * weg;
        let stunde = lauf(t, &[(3.2, 0.), (6.6, 1.)]) + lauf(t, &[(6.65, 0.), (6.7, 1.)]) + lauf(t, &[(9.4, 0.), (13.8, 1.)]);
        let s = &mut self.stoff;
        let mut setze = |n: &str, v: Variant| s.set_shader_parameter(n, &v);
        setze("uhr", uhr.to_variant());
        setze("breit", (g.x / g.y.max(1.)).to_variant());
        setze("fahrt", fahrt.to_variant());
        setze("stunde", stunde.to_variant());
        setze("sonne", lauf(t, &[(6.7, 23.), (8., 12.5), (10.9, -9.)]).to_variant());
        setze("lampen", (1.05 * self.nacht.unwrap_or(1.)).to_variant());
        setze("lampen_aus", lauf(t, &[(7.2, 0.), (10.6, 1.25)]).to_variant());
        setze("dunkel", lauf(t, &[(0., 1.), (3., 0.82), (5.6, 0.)]).to_variant());
        setze("nebel", lauf(t, &[(0., 0.30), (3., 0.42), (6., 0.95), (8.2, 0.66), (TAG_DA - 0.2, 0.)]).to_variant());
        let nebel = farblauf(t, &[(2.4, [0.012, 0.022, 0.048]), (6.2, [0.13, 0.17, 0.26]), (8.6, [0.60, 0.38, 0.20]), (12., [0.66, 0.52, 0.34])]);
        setze("nebelfarbe", nebel.to_variant());
        // The feet and the position in the lane must advance on exactly the same tick.
        let (ort, bild, flamme) = self.gang.schritt(self.davor.max(0.), t);
        // The studio mark reaches the lantern at 6.67 s. Only then does the wick catch.
        setze("angezuendet", lauf(self.davor, &[(-0.18, 0.), (0., 1.)]).to_variant());
        setze("wer", ort.to_variant());
        setze("schrittbild", (bild as f32).to_variant());
        setze("traegt", flamme.to_variant());
        setze("laterne", lauf(t, &[(5.6, 1.), (7.4, 0.)]).to_variant());
        setze("strahlen", lauf(t, &[(6.9, 0.), (8.8, 1.), (TAG_DA - 0.2, 0.)]).to_variant());
        let rauch = farblauf(t, &[(2.4, [0.15, 0.17, 0.23]), (6.4, [0.42, 0.46, 0.56]), (8.8, [1.0, 0.80, 0.58]), (13., [0.93, 0.87, 0.78])]);
        for m in [&mut self.rauch, &mut self.voegel] {
            m.set_shader_parameter("mass", &g.to_variant());
            m.set_shader_parameter("fahrt", &fahrt.to_variant());
        }
        self.rauch.set_shader_parameter("uhr", &uhr.to_variant());
        self.rauch.set_shader_parameter("feuer", &feuer.to_variant());
        self.rauch.set_shader_parameter("farbe", &Color::from_rgb(rauch.x, rauch.y, rauch.z).to_variant());
        let fliegt = t - 7.2;
        self.schwarm.set_visible((0. ..7.3).contains(&fliegt));
        self.voegel.set_shader_parameter("seit", &fliegt.to_variant());
    }
}

/// A board of the menu on its chain.
struct Brett {
    knopf: Gd<Control>,
    ort: Vector2,
    /// When it was touched last and which way it swings.
    stoss: (f32, f32),
    beruehrt: bool,
    klang: bool,
}
/// The dusk behind the menu is one of them, it only fades in.
pub fn haenge(knopf: &Gd<Control>, ort: Vector2) {
    let mut knopf = knopf.clone();
    knopf.set_visible(false);
    BRETTER_DA.with_borrow_mut(|b| b.push(Brett { knopf, ort, stoss: (-99., 0.), beruehrt: false, klang: false }));
}
pub fn abnehmen() {
    BRETTER_DA.with_borrow_mut(|b| b.clear());
}
/// Where the board with the name hangs: its middle at the top, and how wide it is.
pub fn schildplatz(g: Vector2) -> (Vector2, f32) {
    let breit = 540f32.min(g.x * 0.42);
    (Vector2::new((g.x * 0.055).min(110.) + breit * 0.5, g.y * 0.075), breit)
}
/// Two chains from here to there, drawn behind whatever carries them.
pub fn kette(von: Vector2, nach: Vector2, breit: f32) -> Gd<Line2D> {
    let mut l = Line2D::new_alloc();
    if let Some(t) = malerei("kette") {
        l.set_texture(&t);
    }
    l.set_texture_mode(LineTextureMode::TILE);
    l.set_texture_repeat(canvas_item::TextureRepeat::ENABLED);
    l.set_width(breit);
    l.add_point(von);
    l.add_point(nach);
    l
}

/// The air around board and window: that of the painting, later that of the village behind the menu.
#[derive(Clone, Copy)]
pub struct Luft {
    /// 0 at night, 1 by day.
    pub tag: f32,
    pub wind: f32,
    pub nass: f32,
    pub schnee: f32,
}
/// A dry morning with a light breeze.
pub const MORGENLUFT: Luft = Luft { tag: 1., wind: 0.6, nass: 0., schnee: 0. };
impl Luft {
    /// Nothing changes from one picture to the next, whatever hangs behind the menu now.
    fn naeher(&mut self, z: Luft, dt: f32) {
        let k = (dt * 2.5).min(1.);
        for (a, z) in [(&mut self.tag, z.tag), (&mut self.wind, z.wind), (&mut self.nass, z.nass), (&mut self.schnee, z.schnee)] {
            *a += (z - *a) * k;
        }
    }
}
struct Schild {
    haken: Gd<Node2D>,
    brett: Gd<Node2D>,
    stoff: Gd<ShaderMaterial>,
    ketten: [Gd<Line2D>; 2],
    breit: f32,
}
/// The picture of the board is this much higher than wide, and here are its rings.
const SCHILDMASS: Vector2 = Vector2::new(1280., 512.);
const RINGE: [Vector2; 2] = [Vector2::new(152., 50.), Vector2::new(1128., 50.)];
impl Schild {
    fn neu(schicht: &mut Gd<CanvasLayer>) -> Self {
        let mut haken = Node2D::new_alloc();
        schicht.add_child(&haken);
        let ketten = [0, 1].map(|_| {
            let k = kette(Vector2::ZERO, Vector2::ONE, 13.);
            haken.add_child(&k);
            k
        });
        let mut brett = Node2D::new_alloc();
        haken.add_child(&brett);
        let mut m = stoff("schild");
        m.set_shader_parameter("form", &malerei("schild_form").to_variant());
        m.set_shader_parameter("rausch", &malerei("rauschen").to_variant());
        let mut b = Sprite2D::new_alloc();
        if let Some(t) = malerei("schild") {
            b.set_texture(&t);
        }
        b.set_centered(false);
        b.set_position(Vector2::new(-SCHILDMASS.x * 0.5, 0.));
        b.set_material(&m);
        brett.add_child(&b);
        Self { haken, brett, stoff: m, ketten, breit: 0. }
    }
    /// `s` seconds after it has fallen into its chains.
    fn stelle(&mut self, g: Vector2, s: f32, uhr: f32, tag: f32, luft: Luft) {
        let (ort, breit) = schildplatz(g);
        let k = breit / SCHILDMASS.x;
        self.breit = breit;
        // Falls freely, is caught, springs a little, swings to rest. One chain is taut before the other.
        let hoch = SCHILDMASS.y * k + ort.y + 40.;
        let fall = 0.46;
        let ab = (-s).max(0.) / fall;
        let da = s.max(0.);
        let tief = if s < 0. { -hoch * (1. - (1. - ab).max(0.).powi(2)) } else { 15. * (-5.2 * da).exp() * (da * 21.).sin() };
        let ruck = if s < 0. { -0.035 * (1. - ab).max(0.) } else { 0.075 * (-2.1 * da).exp() * (da * TAU / 0.58 - 0.5).sin() };
        // A breeze moves it a little, in a storm it rattles.
        let (weht, boe) = (0.4 + luft.wind, (luft.wind - 1.).max(0.));
        let pendel = if s < 0. { 0. } else { 0.062 * (-0.62 * da).exp() * (da * TAU / 1.9).sin() }
            + 0.0035 * weht * (uhr * 0.83).sin() * (uhr * 0.31).cos()
            + 0.004 * boe * (uhr * 3.1).sin();
        let kipp = if s < 0. { -0.25 } else { 0.55 * (-1.05 * da).exp() * (da * TAU / 1.24 + 0.4).cos() } + 0.02 * weht * (uhr * 0.6).sin() + 0.03 * boe * (uhr * 2.3 + 1.).sin();
        self.haken.set_position(Vector2::new(ort.x, -120.));
        self.haken.set_rotation(pendel);
        let oben = ort.y + 120. + tief;
        self.brett.set_position(Vector2::new(0., oben));
        self.brett.set_rotation(ruck);
        self.brett.set_scale(Vector2::new(k, k * kipp.cos()));
        for (l, r) in self.ketten.iter_mut().zip(RINGE) {
            let r = Vector2::new((r.x - SCHILDMASS.x * 0.5) * k, r.y * k * kipp.cos());
            let r = Vector2::new(0., oben) + r.rotated(ruck);
            l.set_point_position(0, Vector2::new(r.x * 0.97, -260. + tief));
            l.set_point_position(1, r + Vector2::new(0., 5.));
        }
        let m = &mut self.stoff;
        m.set_shader_parameter("kipp", &kipp.to_variant());
        m.set_shader_parameter("dreh", &(pendel + ruck).to_variant());
        // The sun wanders over the gold once when it hangs still, and later now and then.
        let blitz = da - 1.9;
        let blitz = if blitz < 2.5 { blitz } else { (blitz - 2.5) % 11. - 7. };
        m.set_shader_parameter("blitz", &(blitz / 1.5).to_variant());
        // At night the lamps of the town still reach it, or nobody could read it.
        m.set_shader_parameter("tag", &(lauf(tag, &[(6.8, 0.), (9.2, 1.)]) * (0.16 + 0.84 * luft.tag)).to_variant());
        m.set_shader_parameter("nass", &luft.nass.to_variant());
        m.set_shader_parameter("schnee", &luft.schnee.to_variant());
    }
}

pub struct Auftritt {
    schicht: Gd<CanvasLayer>,
    decke: Gd<Control>,
    schild: Schild,
    klang: Gd<AudioStreamPlayer>,
    musik: Gd<AudioStreamPlayer>,
    /// Small sounds, one may still ring while the next begins.
    knoepfe: [(Gd<AudioStreamPlayer>, f32); 3],
    dran: usize,
    vogt: Fenster,
    /// Which of his lines is next, and when he looks in.
    dran_ist: usize,
    gruss: f32,
    pub luft: Luft,
    weht: Luft,
    /// Whether the player wants to hear him at all.
    pub redselig: bool,
    leise: f32,
    buch: crate::ton::Buch,
    kurz: usize,
    uhr: f32,
    tag: f32,
    schlag: f32,
    bretter: f32,
    /// Skipped: the picture runs ahead to its morning.
    eilt: bool,
    laeuft: bool,
    offen: bool,
    /// The end: how long it has been dark, and the dark itself.
    abschied: Option<(f32, Gd<ColorRect>)>,
    film: bool,
    los: u32,
    /// Sounds that must not be fetched from the disk in the middle of a picture.
    toene: Vec<Gd<AudioStream>>,
}
impl Auftritt {
    pub fn neu(kurz: bool, starts: usize) -> Self {
        MORGENRUHE.set(30.);
        Fenster::bestelle();
        crate::ton::pulte();
        let mut schicht = CanvasLayer::new_alloc();
        schicht.set_layer(2);
        let schild = Schild::neu(&mut schicht);
        // Whatever is clicked while it runs only means: go on.
        let mut decke = Control::new_alloc();
        decke.set_mouse_filter(MouseFilter::STOP);
        schicht.add_child(&decke);
        decke.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        let mut spieler = |b: &str, pfad: &str| {
            let mut k = AudioStreamPlayer::new_alloc();
            k.set_bus(b);
            if let Some(s) = Some(pfad).filter(|p| !p.is_empty()).and_then(lade::<AudioStream>) {
                k.set_stream(&s);
            }
            schicht.add_child(&k);
            k
        };
        let klang = spieler("Klang", if kurz { "res://klang/auftritt_kurz.mp3" } else { "res://klang/auftritt.mp3" });
        let musik = spieler("Musik", "res://musik/auftakt.mp3");
        let knoepfe = [0; 3].map(|_| (spieler("Klang", ""), 0.));
        let vogt = Fenster::neu(&mut schicht);
        let i = kurz as usize;
        let film = Os::singleton().has_feature("movie");
        // In the short one a night takes two seconds, no smoke rises that fast: there the fires burn already.
        STAND.set((0., 0., if kurz { -12. } else { 0. }));
        Self {
            schicht,
            decke,
            schild,
            klang,
            musik,
            knoepfe,
            dran: 0,
            vogt,
            dran_ist: starts.div_ceil(SELTEN),
            gruss: if starts % SELTEN == 0 { GRUSS[i] } else { LANGEWEILE },
            luft: MORGENLUFT,
            weht: MORGENLUFT,
            redselig: true,
            leise: 1.,
            buch: crate::ton::Buch::lies(),
            kurz: i,
            uhr: 0.,
            tag: 0.,
            schlag: SCHLAG[i],
            bretter: BRETTER[i],
            eilt: false,
            laeuft: true,
            offen: true,
            abschied: None,
            film,
            los: 11,
            toene: vec![],
        }
    }
    /// In the dark, picture `n` of the rehearsal: everything appears once, so that its shaders and pictures are there when it counts. True when that is over.
    pub fn probe(&mut self, g: Vector2, n: usize) -> bool {
        const STUNDEN: [f32; 7] = [0.5, 3., 5., 7.6, 9., 11., 13.9];
        let da = n < STUNDEN.len();
        if n == 0 {
            for was in ["knopf", "clunk", "knock"] {
                self.toene.extend(self.buch.schnitt(was, 0.).and_then(|s| lade::<AudioStream>(&format!("res://klang/{}.mp3", s.0))));
            }
            self.toene.extend(lade::<AudioStream>("res://klang/auftritt_kurz.mp3"));
            self.vogt.probe(self.dran_ist);
        }
        let t = STUNDEN.get(n).copied().unwrap_or(0.);
        STAND.set((t, t, STAND.get().2));
        self.schild.haken.set_visible(da);
        self.schild.stelle(g, 2., t, t, self.luft);
        self.vogt.zeige_alles(g, da.then_some(n));
        BRETTER_DA.with_borrow_mut(|b| b.iter_mut().filter(|b| b.knopf.is_instance_valid()).for_each(|b| b.knopf.set_visible(da)));
        !da
    }
    /// This moment of the long opening and no other, for pictures that are compared. The board hangs quietly.
    #[cfg(werkzeug)]
    pub fn haelt(&mut self, g: Vector2, t: f32, luft: Luft) {
        STAND.set((t.min(TAG_DA), t, 0.));
        self.schild.haken.set_visible(t > SCHLAG[0]);
        self.schild.stelle(g, 30., t, t, luft);
    }
    /// As soon as it hangs in the tree.
    pub fn los(&mut self) {
        self.klang.play();
    }
    pub fn schicht(&self) -> Gd<Node> {
        self.schicht.clone().upcast()
    }
    /// Nobody can use the menu yet, and the town must wait.
    pub fn laeuft(&self) -> bool {
        self.laeuft
    }
    /// The morning has come, whatever is behind the picture may show itself.
    pub fn hell(&self) -> bool {
        self.tag >= TAG_DA && (self.eilt || self.kurz > 0 || self.uhr >= STADT_DA)
    }
    fn wuerfel(&mut self) -> f32 {
        self.los = self.los.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.los >> 8) as f32 / (1u32 << 24) as f32
    }
    /// A sound of the menu, also while nothing else can make one yet.
    pub fn klick(&mut self, was: &str, laut: f32) {
        if was == "geese" && morgenruhe() {
            return;
        }
        let z = self.wuerfel();
        let Some((datei, von, dauer)) = self.buch.schnitt(was, z) else { return };
        let Some(s) = lade::<AudioStream>(&format!("res://klang/{datei}.mp3")) else { return };
        self.dran = (self.dran + 1) % self.knoepfe.len();
        let (k, rest) = &mut self.knoepfe[self.dran];
        k.set_stream(&s);
        k.set_volume_db(crate::ton::db(laut));
        k.play_ex().from_position(von).done();
        *rest = dauer;
    }
    /// Enough of it: board and menu fall at once, the sun is up.
    pub fn ueberspringe(&mut self) {
        if !self.laeuft || self.uhr >= self.schlag {
            // Only the rest of the menu is still missing.
            self.bretter = self.bretter.min(self.uhr);
            self.eilt = self.laeuft;
            return;
        }
        self.eilt = true;
        self.schlag = self.uhr + 0.20;
        self.bretter = self.uhr + 0.12;
        // Whoever is in a hurry wants no speeches either.
        self.gruss = f32::INFINITY;
        let kurz = lade::<AudioStream>("res://klang/auftritt_kurz.mp3");
        if let Some(k) = kurz {
            self.klang.set_stream(&k);
        }
        self.klang.play_ex().from_position(SCHLAG[1] - 0.22).done();
        self.musik.play_ex().from_position(MUSIK_SCHLAG - 0.22).done();
        self.kurz = 1;
    }
    /// A click anywhere, a key: he may be in the middle of a word.
    pub fn still(&mut self) {
        if self.vogt.redet() {
            self.vogt.still();
        }
    }
    /// The lights go out, Wendelin has the last word. Below it stands that nothing is lost.
    pub fn abschied(&mut self, gesichert: bool) {
        if self.abschied.is_some() {
            return;
        }
        let mut nacht = ColorRect::new_alloc();
        nacht.set_color(Color::from_rgba(0.012, 0.014, 0.030, 0.));
        nacht.set_mouse_filter(MouseFilter::STOP);
        self.schicht.set_layer(90);
        self.schicht.add_child(&nacht);
        // Above the board with the name: it goes dark with the rest. Below his window.
        self.schicht.move_child(&nacht, 1);
        nacht.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        if gesichert {
            let mut l = Label::new_alloc();
            l.set_text("Dein Dorf ist gesichert");
            l.add_theme_font_override("font", &crate::tafel::schrift("Alegreya", 500.));
            l.add_theme_font_size_override("font_size", 20);
            l.add_theme_color_override("font_color", Color::from_rgb(0.62, 0.50, 0.36));
            l.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
            nacht.add_child(&l);
            l.set_anchors_and_offsets_preset_ex(LayoutPreset::BOTTOM_WIDE).margin(18).done();
        }
        self.vogt.fort();
        self.vogt.gute_nacht();
        self.abschied = Some((0., nacht));
    }
    pub fn verabschiedet(&self) -> bool {
        self.abschied.is_some()
    }
    /// One picture of it. True when it is over.
    pub fn geht(&mut self, g: Vector2, dt: f32) -> bool {
        let dt = dt.min(0.1);
        let Some((t, nacht)) = &mut self.abschied else { return true };
        *t += dt;
        let u = (*t / 0.45).min(1.);
        nacht.set_color(Color::from_rgba(0.012, 0.014, 0.030, u * (2. - u)));
        // The village falls silent, he is on a line of his own.
        let mut s = AudioServer::singleton();
        for n in ["Klang", "Musik"] {
            let i = s.get_bus_index(n);
            if i >= 0 {
                let l = s.get_bus_volume_db(i);
                s.set_bus_volume_db(i, l - 60. * dt);
            }
        }
        for (was, laut) in self.vogt.weiter(g, dt) {
            self.klick(was, laut);
        }
        !self.vogt.da()
    }
    /// The title is seen or not. When it comes back the board falls again, only faster.
    pub fn weiter(&mut self, g: Vector2, titel: bool, dt: f32) {
        if !self.laeuft && morgenruhe() {
            MORGENRUHE.set(MORGENRUHE.get() - dt);
        }
        let dt = dt.min(0.1);
        self.uhr += dt;
        if self.klang.is_playing() && !self.film && self.laeuft && !self.eilt {
            // What is seen follows what is heard.
            let gehoert = self.klang.get_playback_position() + AudioServer::singleton().get_time_since_last_mix() as f32;
            let ab = gehoert - self.uhr;
            self.uhr += if ab.abs() > 0.4 { ab } else { ab * (dt * 3.).min(1.) };
        }
        for (k, rest) in &mut self.knoepfe {
            if *rest > 0. {
                *rest -= dt;
                if *rest <= 0. {
                    k.stop();
                }
            }
        }
        if !titel {
            self.vogt.fort();
        }
        self.weht.naeher(self.luft, dt);
        self.vogt.abend(1. - self.weht.tag);
        if titel && self.redselig && !self.laeuft && self.uhr >= self.gruss {
            self.vogt.komm(self.dran_ist);
            self.dran_ist += 1;
            // Whoever stays that long gets one more visit.
            self.gruss = if self.gruss < LANGEWEILE { self.uhr + LANGEWEILE } else { f32::INFINITY };
        }
        for (was, laut) in self.vogt.weiter(g, dt) {
            self.klick(was, laut);
        }
        let leise = if self.vogt.redet() { 0.34 } else { 1. };
        self.leise += (leise - self.leise) * (dt * 5.).min(1.);
        self.musik.set_volume_db(crate::ton::db(self.leise));
        let i = self.kurz;
        if self.laeuft && !self.eilt && !self.musik.is_playing() && self.uhr >= self.schlag - if i == 0 { MUSIK_SCHLAG } else { SCHLAG[1] - 0.3 } && self.uhr < self.schlag {
            self.musik.play_ex().from_position(MUSIK_SCHLAG - (self.schlag - self.uhr)).done();
        }
        MUSIK_BIS.set(if self.musik.is_playing() { 1. } else { 0. });
        self.tag = if self.eilt {
            (self.tag + dt * 30.).min(TAG_DA)
        } else if i == 0 {
            self.uhr
        } else {
            // A night in less than two seconds.
            self.tag.max(if self.uhr < SCHLAG[1] {
                lauf(self.uhr, &[(0., 0.), (0.7, 4.6)]) + lauf(self.uhr, &[(0.25, 0.), (SCHLAG[1], 5.)])
            } else {
                NACHT_VORBEI + (self.uhr - SCHLAG[1]) * 2.2
            })
        };
        if self.laeuft && self.uhr > self.bretter + 0.75 && (self.tag >= TAG_DA - 1.2 || self.eilt) {
            self.laeuft = false;
            self.decke.set_mouse_filter(MouseFilter::IGNORE);
        }
        STAND.set((self.tag.min(TAG_DA), self.uhr, STAND.get().2));
        if titel != self.offen {
            self.offen = titel;
            if titel && !self.laeuft {
                self.schlag = self.uhr + 0.34;
                self.bretter = self.uhr + 0.02;
                BRETTER_DA.with_borrow_mut(|b| b.iter_mut().for_each(|b| b.klang = false));
            }
        }
        self.schild.haken.set_visible(titel && self.uhr > self.schlag - 0.6);
        if !titel {
            return;
        }
        self.schild.stelle(g, self.uhr - self.schlag, self.uhr, self.tag, self.weht);
        self.stelle_bretter();
    }
    fn stelle_bretter(&mut self) {
        let (uhr, seit) = (self.uhr, self.uhr - self.bretter);
        let boe = 0.004 * (self.weht.wind - 1.2).max(0.);
        // At night they are only as bright as one needs to read them.
        let ton = Color::from_rgb(0.70, 0.74, 0.86).lerp(Color::WHITE, self.weht.tag as f64);
        let mut klang = None;
        BRETTER_DA.with_borrow_mut(|alle| {
            alle.retain(|b| b.knopf.is_instance_valid());
            let n = alle.len();
            for (i, b) in alle.iter_mut().enumerate() {
                // The dusk only comes out of the dark.
                if i == 0 {
                    b.knopf.set_modulate(Color::from_rgba(1., 1., 1., (seit / 0.8).clamp(0., 1.)));
                    b.knopf.set_visible(seit > 0.);
                    continue;
                }
                // The lowest one falls first and draws the others after it.
                let s = seit - 0.075 * (n - 1 - i) as f32;
                b.knopf.set_visible(s > 0.);
                if s <= 0. {
                    continue;
                }
                b.knopf.set_modulate(ton);
                let weg = b.ort.y * 0.55 + 30.;
                let fall = 0.10 + 0.032 * i as f32;
                let u = (s / fall).min(1.);
                let nach = (s - fall).max(0.);
                let y = if s < fall { -weg * (1. - u * u) } else { 9. * (-8. * nach).exp() * (nach * 30.).sin() };
                if s >= fall && !b.klang {
                    b.klang = true;
                    if !self.laeuft {
                        klang = Some(("knopf", 0.22));
                    }
                }
                let ueber = b.knopf.clone().try_cast::<BaseButton>().is_ok_and(|k| k.is_hovered());
                if ueber && !b.beruehrt && nach > 0.25 {
                    let maus = b.knopf.get_local_mouse_position().x / b.knopf.get_size().x.max(1.) - 0.5;
                    b.stoss = (uhr, if maus < 0. { -1. } else { 1. });
                }
                b.beruehrt = ueber;
                let seit = uhr - b.stoss.0;
                let dreh = 0.045 * (-3.2 * nach).exp() * (nach * 11. + i as f32 * 1.3).sin()
                    + b.stoss.1 * 0.016 * (-3.4 * seit).exp() * (seit * 15.).sin()
                    + boe * (uhr * 2.7 + i as f32 * 0.8).sin();
                let g = b.knopf.get_size();
                b.knopf.set_pivot_offset(Vector2::new(g.x * 0.5, -12.));
                b.knopf.set_rotation(dreh);
                b.knopf.set_position(b.ort + Vector2::new(0., y + if ueber { 1.5 } else { 0. }));
            }
        });
        if let Some((was, laut)) = klang {
            self.klick(was, laut);
        }
    }
}
impl Drop for Auftritt {
    fn drop(&mut self) {
        MUSIK_BIS.set(0.);
        if self.schicht.is_instance_valid() {
            self.schicht.queue_free();
        }
    }
}

#[test]
fn der_waechter_geht_ueber_alle_achtundvierzig_bilder() {
    let gang: Wachgang = serde_json::from_str(include_str!("../../werkzeug/wachgang.json")).expect("die gemessenen Schritte");
    assert_eq!(gang.flamme.len(), 96);
    let (anfang, _, licht) = gang.schritt(0., 0.);
    for i in 1..=48 {
        let (ort, nr, _) = gang.schritt(i as f32 / 48., 0.);
        assert_eq!(nr, i % 48);
        assert!((anfang.distance_to(ort) - gang.doppelschritt * i as f32 / 48.).abs() < 0.00001);
    }
    assert_eq!(licht, gang.schritt(1., 0.).2);
    assert!(licht.distance_to(gang.schritt(0.5, 0.).2) > 0.02);
}

#[test]
fn auch_nach_zehn_minuten_stehen_beide_stiefel_auf_demselben_pflaster() {
    let gang: Wachgang = serde_json::from_str(include_str!("../../werkzeug/wachgang.json")).expect("die gemessenen Schritte");
    let (stand, _, _) = gang.schritt(2.25, 0.);
    for sekunden in [3., 7., 13., 75., 600.] {
        let (ort, bild, _) = gang.schritt(sekunden, 0.);
        assert!((60..84).contains(&bild));
        assert!(ort.distance_to(stand) < 0.003);
        assert_eq!(gang.schritt(sekunden, 0.25).1, 24);
        assert_eq!(gang.schritt(sekunden, 0.75).1, 0);
    }
}
