//! From plain numbers to shapes and materials of Godot.
use crate::merk::{Merk, Merken as _};
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::*;
use godot::prelude::*;
use landschaft::linse::gib_frei;

pub fn lade<T: Inherits<Resource>>(pfad: &str) -> Option<Gd<T>> {
    ResourceLoader::singleton().exists(pfad).then(|| try_load::<T>(pfad).ok()).flatten()
}
/// The big files with people, beasts, tools and wares. Godot reads them on another core, as soon as the game starts.
const SZENEN: [&str; 4] = ["leute", "tiere", "geraete", "waren"];
// The binding leaves these three out, because what comes from another thread is none of its business. Here only whole files come.
fn lader(was: &str, pfad: &str) -> Variant {
    ResourceLoader::singleton().call(was, &[pfad.to_variant()])
}
/// One more file, for whoever fetches it for certain.
pub fn bestelle_still(pfad: &str) {
    lader("load_threaded_request", pfad);
}
/// One more file, for whoever needs it soon.
pub fn bestelle_eins(pfad: &str) {
    bestelle_still(pfad);
    BESTELLT.with_borrow_mut(|b| b.push(pfad.to_string()));
}
thread_local!(static BESTELLT: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(vec![]) });
/// Whoever reads an ordered file by himself, as the ground does, leaves the order lying, and with it the file for good.
pub fn bestellungen_abholen() {
    for p in BESTELLT.take() {
        if lader("load_threaded_get_status", &p).try_to::<i64>().unwrap_or(0) == 0 {
            continue;
        }
        hole::<Resource>(&p);
    }
}
/// The pictures of the ground, the houses and the sheets. In this order they are needed.
const BILDERORDNER: [&str; 11] =
    ["natur", "stoffe", "tafel/rahmen", "tafel/knopf", "tafel/ware", "tafel/bau", "tafel/grund", "tafel/lage", "tafel/gesicht", "tafel/rang", "tafel/zeit"];
pub fn bestelle() {
    for n in SZENEN {
        bestelle_eins(&format!("res://leute/{n}.glb"));
    }
    for o in BILDERORDNER {
        for n in ResourceLoader::singleton().list_directory(&format!("res://{o}")).as_slice().iter().map(|n| n.to_string()).filter(|n| n.ends_with(".png")) {
            bestelle_eins(&format!("res://{o}/{n}"));
        }
    }
}
/// What has been ordered, once it has arrived; anything else from the disk.
pub fn hole<T: Inherits<Resource>>(pfad: &str) -> Option<Gd<T>> {
    // 0: nobody has ordered it, 1: on its way.
    let wie = |p: &str| lader("load_threaded_get_status", p).try_to::<i64>().unwrap_or(0);
    if wie(pfad) == 0 {
        return lade(pfad);
    }
    landschaft::atem::warte(|| wie(pfad) != 1);
    lader("load_threaded_get", pfad).try_to::<Gd<Resource>>().ok()?.try_cast().ok()
}
/// Whether the figures are read. Godot holds up a picture until it knows how to draw them, so nothing long may stand before them in the queue.
pub fn figuren_gelesen() -> bool {
    SZENEN.iter().all(|n| gelesen(n))
}
pub fn gelesen(name: &str) -> bool {
    lader("load_threaded_get_status", &format!("res://leute/{name}.glb")).try_to::<i64>().unwrap_or(0) != 1
}
pub fn szene(name: &str) -> Option<Gd<PackedScene>> {
    hole(&format!("res://leute/{name}.glb"))
}
thread_local!(static FARBEN: Merk<Vec<Gd<Shader>>> = const { Merk::neu(vec![]) });
/// What nobody needs before the first village: the town behind the title is painted without them.
const SPAETER: [&str; 6] = ["shader/vorhang", "shader/vorschau", "shader/vorschau_tiefe", "shader/zeichen", "shader/wimpel", "natur/boden_gemalt"];
thread_local!(static FEHLT: std::cell::RefCell<Option<Vec<String>>> = const { std::cell::RefCell::new(None) });
fn farbe_holen(pfad: &str) {
    if let Some(s) = lade::<Shader>(pfad) {
        FARBEN.with_borrow_mut(|f| f.push(s));
    }
}
/// Reads the shaders at once, for the title only those it needs. Godot translates them on its other cores, on a new machine for many seconds; whoever needs one before it is ready stands still.
pub fn farben_bestellen(titel: bool) {
    let offen = FEHLT.take().unwrap_or_else(|| {
        landschaft::licht::angaben();
        let hier = |o: &str| ResourceLoader::singleton().list_directory(&format!("res://{o}")).as_slice().iter().map(|n| format!("res://{o}/{n}")).collect::<Vec<_>>();
        ["natur", "shader"].iter().flat_map(|o| hier(o)).filter(|n| n.ends_with(".gdshader")).collect()
    });
    let (spaeter, jetzt): (Vec<_>, _) = offen.into_iter().partition(|p| titel && SPAETER.iter().any(|s| *p == format!("res://{s}.gdshader")));
    FEHLT.set(Some(spaeter));
    for p in jetzt {
        farbe_holen(&p);
        landschaft::atem::atme();
    }
}
/// One of those that are still missing, for a picture in which nothing else is going on. False: there was none left.
pub fn farbe_nachholen() -> bool {
    let p = FEHLT.with_borrow_mut(|f| f.as_mut()?.pop());
    p.inspect(|p| farbe_holen(p)).is_some()
}
/// How many ways to draw something this machine has worked out so far. As long as it rises there will be a hitch somewhere.
pub fn ausgerechnet() -> u64 {
    use performance::Monitor as M;
    let p = Performance::singleton();
    [M::PIPELINE_COMPILATIONS_CANVAS, M::PIPELINE_COMPILATIONS_MESH, M::PIPELINE_COMPILATIONS_SURFACE, M::PIPELINE_COMPILATIONS_DRAW, M::PIPELINE_COMPILATIONS_SPECIALIZATION]
        .into_iter()
        .map(|m| p.get_monitor(m) as u64)
        .sum()
}
/// Every pair of shader and mesh format in the tree: for each of them Godot works out three or four ways to draw.
fn malweisen(k: &Gd<Node>, da: &mut std::collections::BTreeMap<(String, u64), (u32, String)>) {
    let name = |m: &Gd<Material>| {
        let s = m.clone().try_cast::<ShaderMaterial>().ok().and_then(|m| m.get_shader()).map(|s| s.get_path().get_file().to_string());
        s.unwrap_or_else(|| format!("{} {}", m.get_class(), m.get_rid().to_u64() & 0xffff))
    };
    let (netz, decke, einzeln) = if let Ok(m) = k.clone().try_cast::<MeshInstance3D>() {
        (m.get_mesh(), m.get_material_override(), Some(m))
    } else if let Ok(m) = k.clone().try_cast::<MultiMeshInstance3D>() {
        (m.get_multimesh().and_then(|x| x.get_mesh()), m.get_material_override(), None)
    } else if let Ok(m) = k.clone().try_cast::<GpuParticles3D>() {
        (m.get_draw_pass_mesh(0), m.get_material_override(), None)
    } else {
        (None, None, None)
    };
    if let Some(n) = netz {
        for i in 0..n.get_surface_count() {
            let eigen = einzeln.as_ref().and_then(|m| m.get_surface_override_material(i));
            let Some(m) = decke.clone().or(eigen).or_else(|| n.surface_get_material(i)) else { continue };
            let wie = n.clone().try_cast::<ArrayMesh>().map_or(1 << 60, |a| a.surface_get_format(i).ord());
            let e = da.entry((name(&m), wie)).or_insert_with(|| (0, k.get_path().to_string()));
            e.0 += 1;
        }
    }
    k.get_children().iter_shared().for_each(|x| malweisen(&x, da));
}
/// For werkzeug/ladezeit: what has been translated although nothing of the village is painted with it.
pub fn farben_uebrig(wurzel: &Gd<Node>) {
    if landschaft::profil::misst_laden() {
        let mut da = Default::default();
        malweisen(wurzel, &mut da);
        for ((name, wie), (mal, wo)) in da {
            godot_print!("MALWEISE {name:<28} {wie:>12x} in {mal:>4}  {wo}");
        }
        let frei: Vec<_> = FARBEN.with_borrow(|f| f.iter().filter(|s| s.get_reference_count() < 2).map(|s| s.get_path().get_file().to_string()).collect());
        godot_print!("FARBEN ungebraucht {}: {}", frei.len(), frei.join(" "));
    }
}
/// Which chip, which driver and which game: for each combination everything is translated once.
fn farbzettel() -> String {
    let chip = RenderingServer::singleton();
    format!("{} {} {} {}", env!("CARGO_PKG_VERSION"), chip.get_video_adapter_name(), chip.get_video_adapter_api_version(), Os::singleton().get_version())
}
const FARBZETTEL: &str = "user://farben.txt";
/// Whether this game has never been drawn on this machine.
pub fn neue_farben() -> bool {
    FileAccess::get_file_as_string(FARBZETTEL).to_string() != farbzettel()
}
pub fn farben_gemischt() {
    if let Some(mut f) = FileAccess::open(FARBZETTEL, file_access::ModeFlags::WRITE) {
        f.store_string(&farbzettel());
    }
}
/// Asks whether Godot's helpers have nothing left to do. As many small errands as there are helpers: each notes who runs it and then adds up a long text for some milliseconds.
/// Only if everybody had exactly one of them nobody was still busy with something older.
pub struct Mischer {
    /// The errand itself is kept too: Godot only knows its number.
    zettel: Vec<(i64, Gd<StreamPeerBuffer>, Gd<Expression>)>,
    /// Letters in that text. On a busy machine it takes longer until everybody is awake.
    last: usize,
}
impl Default for Mischer {
    fn default() -> Self {
        Self { zettel: vec![], last: 1 << 19 }
    }
}
impl Mischer {
    pub fn fertig(&mut self) -> bool {
        let mut helfer = WorkerThreadPool::singleton();
        if self.zettel.iter().any(|z| !helfer.is_task_completed(z.0)) {
            return false;
        }
        let n = Os::singleton().get_processor_count().max(1) as usize;
        let mut wer: Vec<_> = std::mem::take(&mut self.zettel)
            .into_iter()
            .map(|(z, mut wer, _)| {
                helfer.wait_for_task_completion(z);
                wer.seek(0);
                wer.get_64()
            })
            .collect();
        wer.sort();
        wer.dedup();
        if wer.len() == n {
            return true;
        }
        let last = GString::from(&"x".repeat(self.last));
        self.zettel = (0..n)
            .map(|_| {
                let (mut gang, wer) = (Expression::new_gd(), StreamPeerBuffer::new_gd());
                gang.parse_ex("[wer.put_64(os.get_thread_caller_id()), last.sha256_text()]")
                    .input_names(&PackedStringArray::from(&["wer".into(), "os".into(), "last".into()]))
                    .done();
                (helfer.add_task_ex(&gang.callable("execute").bind(&[varray![&wer, &Os::singleton(), &last].to_variant()])).high_priority(true).done(), wer, gang)
            })
            .collect();
        self.last = (self.last * 3 / 2).min(3 << 20);
        false
    }
}
impl Drop for Mischer {
    /// Godot wants every errand back.
    fn drop(&mut self) {
        for z in self.zettel.drain(..) {
            let _ = WorkerThreadPool::singleton().wait_for_task_completion(z.0);
        }
    }
}
/// Watches over figures that stand nowhere yet: if the work on them breaks off halfway, they go.
#[derive(Default)]
pub struct Wache(Vec<Gd<Node>>);
impl Wache {
    pub fn nimm<T: Inherits<Node>>(&mut self, k: Gd<T>) -> Gd<T> {
        self.0.push(k.clone().upcast());
        k
    }
    /// They are in good hands now.
    pub fn abloesen(mut self) {
        self.0.clear();
    }
}
impl Drop for Wache {
    fn drop(&mut self) {
        self.0.drain(..).filter(|k| k.is_instance_valid()).for_each(|k| k.free());
    }
}
/// When the game ends.
pub fn vergiss() {
    FARBEN.take();
    FEHLT.take();
}
/// Our angles run from +z towards +x, like those of the rules.
pub fn lage(ort: [f32; 2], y: f32, dreh: f32) -> Transform3D {
    Transform3D::new(Basis::from_axis_angle(Vector3::UP, dreh), Vector3::new(ort[0], y, ort[1]))
}
/// Where something points. Godot's normalized() breaks off when two places are the same, here it is `sonst` then.
pub fn richtung(v: Vector3, sonst: Vector3) -> Vector3 {
    let l = v.length();
    if l > 1e-12 && l.is_finite() { v / l } else { sonst }
}
/// The turn alone. The engine's own orthonormalized() panics as soon as something is drawn smaller than a fiftieth, and the game would stand still.
pub fn drehung(b: &Basis) -> Basis {
    let x = richtung(b.col_a(), Vector3::ZERO);
    let y = richtung(b.col_b() - x * x.dot(b.col_b()), Vector3::ZERO);
    if x == Vector3::ZERO || y == Vector3::ZERO || !x.dot(y).is_finite() {
        return Basis::IDENTITY;
    }
    let z = x.cross(y);
    Basis::from_cols(x, y, if z.dot(b.col_c()) < 0. { -z } else { z })
}
/// From one place to another, turning and growing on the way.
pub fn dazwischen(von: &Transform3D, bis: &Transform3D, t: f32) -> Transform3D {
    let [a, b] = [von, bis].map(|l| (drehung(&l.basis).get_quaternion(), l.basis.get_scale()));
    Transform3D::new(Basis::from_quaternion(a.0.slerp(b.0, t)) * Basis::from_scale(a.1.lerp(b.1, t)), von.origin.lerp(bis.origin, t))
}
thread_local!(static PFAND: std::cell::Cell<Option<Rid>> = const { std::cell::Cell::new(None) });
/// Godot asks the driver for memory in blocks of 256 MB, and Linux wipes each one while the game waits, up to 200 ms.
/// Whichever house comes first into a new block would jerk. So the next block is fetched while the valley loads.
pub fn speicher_holen() {
    const STUECK: usize = 32 << 20;
    if !cfg!(target_os = "linux") || PFAND.get().is_some() {
        return;
    }
    let Some(mut g) = RenderingServer::singleton().get_rendering_device() else { return };
    // Seven fill up what is left of the old block. Only writing into the eighth makes Linux hand out the new one.
    let stuecke: Vec<_> = (0..7).map(|_| g.vertex_buffer_create(STUECK as u32)).collect();
    let mut leer = PackedByteArray::new();
    leer.resize(STUECK);
    let pfand = g.vertex_buffer_create_ex(STUECK as u32).data(&leer).done();
    stuecke.into_iter().filter(|s| s.is_valid()).for_each(|s| gib_frei(&g, s));
    // As long as something lies in it the block stays.
    PFAND.set(Some(pfand).filter(|p| p.is_valid()));
}
thread_local!(static RAEUMT: std::cell::RefCell<Option<std::thread::JoinHandle<()>>> = const { std::cell::RefCell::new(None) });
/// By the fifth picture the builders have given back their scratch space. In big valleys the
/// allocator still holds hundreds of MiB on those threads. Return free pages once per village,
/// beside the game. There is no need to wait when two villages follow one another very quickly.
pub fn platz_zurueck() {
    #[cfg(any(all(target_os = "linux", target_env = "gnu"), target_os = "macos"))]
    RAEUMT.with_borrow_mut(|f| {
        if f.as_ref().is_some_and(|t| !t.is_finished()) {
            return;
        }
        *f = std::thread::Builder::new()
            .spawn(|| {
                #[cfg(all(target_os = "linux", target_env = "gnu"))]
                unsafe {
                    unsafe extern "C" {
                        fn malloc_trim(pad: usize) -> i32;
                    }
                    malloc_trim(0);
                }
                #[cfg(target_os = "macos")]
                unsafe {
                    unsafe extern "C" {
                        fn malloc_zone_pressure_relief(zone: *mut std::ffi::c_void, goal: usize) -> usize;
                    }
                    // A null zone asks all zones. Zero lets each decide how much it can spare.
                    malloc_zone_pressure_relief(std::ptr::null_mut(), 0);
                }
            })
            .ok();
    });
}
pub fn speicher_lassen() {
    if let Some(t) = RAEUMT.take() {
        let _ = t.join();
    }
    if let (Some(p), Some(g)) = (PFAND.take(), RenderingServer::singleton().get_rendering_device()) {
        gib_frei(&g, p);
    }
}
/// Directions of the wood grain for the relief of the materials.
pub(crate) fn tangenten(ort: &[[f32; 3]], normale: &[[f32; 3]], uv: &[[f32; 2]], index: &[u32]) -> Vec<f32> {
    let mut t = vec![Vector3::ZERO; ort.len()];
    let mut b = vec![Vector3::ZERO; ort.len()];
    let v = |a: [f32; 3]| Vector3::new(a[0], a[1], a[2]);
    for d in index.chunks_exact(3) {
        let [i, j, k] = [d[0] as usize, d[1] as usize, d[2] as usize];
        let (e, f) = (v(ort[j]) - v(ort[i]), v(ort[k]) - v(ort[i]));
        let (u1, v1) = (uv[j][0] - uv[i][0], uv[j][1] - uv[i][1]);
        let (u2, v2) = (uv[k][0] - uv[i][0], uv[k][1] - uv[i][1]);
        let det = u1 * v2 - u2 * v1;
        if det.abs() < 1e-12 {
            continue;
        }
        let (x, y) = ((e * v2 - f * v1) / det, (f * u1 - e * u2) / det);
        for q in [i, j, k] {
            t[q] += x;
            b[q] += y;
        }
    }
    let mut aus = vec![0.; ort.len() * 4];
    for (i, z) in aus.chunks_exact_mut(4).enumerate() {
        let n = v(normale[i]);
        let mut x = t[i] - n * n.dot(t[i]);
        if x.length_squared() < 1e-12 {
            x = if n.y.abs() < 0.9 { Vector3::UP.cross(n) } else { Vector3::RIGHT.cross(n) };
        }
        let x = richtung(x, Vector3::RIGHT);
        let w = if n.cross(x).dot(b[i]) < 0. { 1. } else { -1. };
        z.copy_from_slice(&[x.x, x.y, x.z, w]);
    }
    aus
}
/// One frame for the rectangular pane and the fan of triangles in its arch.
#[derive(Clone, Copy)]
pub struct Scheibe {
    pub mitte: Vector3,
    pub aussen: Vector3,
    folge: f32,
    /// Its number in the house, or `BUNT`.
    los: f32,
}
/// Church glass: a hundred candles behind it, they are dimmed and not put out.
const BUNT: f32 = -2.;
/// How much one window shows of the light in its house. Below 1 some are dark and the others bright: whoever goes to bed blows
/// out his candle. The same in glas.gdshader.
pub fn fensterlicht(licht: f32, los: f32, haus: Vector3) -> f32 {
    if los < 0. {
        return licht;
    }
    let los = (los + haus.x * 0.231 + haus.z * 0.413).rem_euclid(1.);
    ((licht - 0.92 * (los * 11.3).rem_euclid(1.)) / 0.08).clamp(0., 1.)
}
impl Scheibe {
    pub fn licht(&self, licht: f32, haus: Vector3) -> f32 {
        fensterlicht(licht, self.los, haus)
    }
}
/// Lanterns have warm glass, windows cold.
fn warm(n: &zimmerei::Netz, ecke: u32) -> bool {
    let f = n.farbe[ecke as usize];
    f[0] > f[2]
}
/// The glass of one lantern: from where to where it reaches, and when it is put up.
struct Leuchte {
    um: Aabb,
    folge: f32,
}
/// How large its glow is. On a string they hang close, and all the glows together would be one red cloud.
fn hof(l: &Leuchte, alle: &[Leuchte]) -> f32 {
    let naechste = alle.iter().map(|a| a.um.center().distance_to(l.um.center())).filter(|d| *d > 0.01).fold(f32::MAX, f32::min);
    (naechste / 2.).clamp(0.4, 1.)
}
/// What hangs together is one lantern.
fn leuchten(n: &zimmerei::Netz) -> Vec<Leuchte> {
    let mut aus: Vec<Leuchte> = vec![];
    for d in n.index.as_chunks::<3>().0.iter().filter(|d| warm(n, d[0])) {
        let p = |i: u32| Vector3::from_array(n.ort[i as usize]);
        let mut neu = Leuchte { um: Aabb::new(p(d[0]), Vector3::ZERO).expand(p(d[1])).expand(p(d[2])), folge: n.folge[d[0] as usize] };
        aus.retain(|l| {
            let eins = l.um.grow(0.01).intersects(neu.um);
            if eins {
                neu.um = neu.um.merge(l.um);
            }
            !eins
        });
        aus.push(neu);
    }
    aus
}
pub fn scheiben(n: &zimmerei::Netz) -> Vec<Scheibe> {
    glasflaechen(n).collect()
}
fn glasflaechen(n: &zimmerei::Netz) -> impl Iterator<Item = Scheibe> + '_ {
    n.index.as_chunks::<3>().0.windows(2).filter_map(|paar| {
        let [a, b, c] = paar[0];
        let [d, e, f] = paar[1];
        if a != d || c != e {
            return None;
        }
        let p = |i: u32| Vector3::from_array(n.ort[i as usize]);
        let aussen = Vector3::from_array(n.normale[a as usize]);
        let mitte = (p(a) + p(b) + p(c) + p(f)) * 0.25;
        (aussen.y.abs() < 0.1 && !warm(n, a)).then(|| Scheibe {
            mitte,
            aussen,
            folge: n.folge[a as usize],
            los: if n.farbe[a as usize][2] > 1.2 { BUNT } else { fensterlos(mitte) },
        })
    })
}
fn fensterlos(mitte: Vector3) -> f32 {
    mitte.dot(Vector3::new(0.319, 0.775, 0.519)).rem_euclid(1.)
}
/// Where in its window a corner lies, or in its lantern: there u is x, v is z, and -2 - y takes the place of the number.
fn glasdaten(n: &zimmerei::Netz, uv: &mut Vec<Vector2>, folge: &mut Vec<Vector2>) {
    let (rahmen, leuchten) = (scheiben(n), leuchten(n));
    let mut daten = vec![(Vector2::ZERO, 0.); n.ort.len()];
    for d in n.index.as_chunks::<3>().0 {
        let a = d[0] as usize;
        let p = |i: u32| Vector3::from_array(n.ort[i as usize]);
        let m = (p(d[0]) + p(d[1]) + p(d[2])) / 3.;
        let normal = Vector3::from_array(n.normale[a]);
        let fenster = rahmen.iter().filter(|s| s.aussen.dot(normal) > 0.99).min_by(|s, t| s.mitte.distance_squared_to(m).total_cmp(&t.mitte.distance_squared_to(m)));
        for &i in d {
            let (q, los) = if let Some(s) = fenster.filter(|_| !warm(n, d[0])) {
                let v = p(i) - s.mitte;
                (Vector2::new(v.dot(Vector3::UP.cross(normal)), v.y), fensterlos(s.mitte))
            } else {
                let l = leuchten.iter().find(|l| l.um.grow(0.01).contains_point(p(i)));
                let v = l.map_or(Vector3::ZERO, |l| p(i) - l.um.center());
                (Vector2::new(v.x, v.z), -2. - v.y)
            };
            daten[i as usize] = (q, los);
        }
    }
    uv.extend(daten.iter().map(|d| d.0));
    folge.extend(daten.iter().zip(&n.folge).map(|(d, f)| Vector2::new(*f, d.1)));
}

// The fractional part leaves the texture layer intact. Mark the lip of each tile.
fn dachkanten(n: &zimmerei::Netz, schicht: f32, folge: &mut Vec<Vector2>) {
    let mut daten: Vec<_> = n.folge.iter().map(|&f| Vector2::new(f, schicht)).collect();
    for d in n.index.as_chunks::<3>().0 {
        let [a, b, c] = d.map(|i| i as usize);
        let laenge = n.uv[b][0] - n.uv[a][0];
        if n.normale[a][1] > 0.2 && n.ort[a][1] - n.ort[b][1] > 0.06 && (0.20..0.55).contains(&laenge) {
            daten[b].y = schicht + 0.25;
            if n.ort[c][1] < n.ort[a][1] - 0.06 {
                daten[c].y = schicht + 0.25;
            }
        }
    }
    folge.extend(daten);
}

/// What of a tile is lost on whoever stands 34 m off: the two short lips at its clipped corners, less than a point high.
/// A tile is a plate of six corners and three lips behind it, on a round roof the short ones have only three corners. Gives the first corner of each short lip.
fn ziegelkoerper(n: &zimmerei::Netz) -> std::collections::HashSet<u32> {
    use zimmerei::Stoff::*;
    if !matches!(n.stoff, Ziegel | Schindel | Stroh) {
        return Default::default();
    }
    let platten = n.index.as_chunks::<3>().0.iter().filter(|d| d[1] == d[0] + 4 && d[2] == d[0] + 5 && n.normale[d[0] as usize][1] > 0.2);
    platten.flat_map(|d| [d[0] + 6, d[0] + 13, d[0] + 14]).collect()
}
/// Metres that cover one point of the screen when a coarser shape takes over, on 900 lines 11, 34 and 62 m away:
/// first without what is never seen from outside, then without the short lips, last without what never covers more than a point.
const STUFEN: [f32; 3] = [0.008, 0.025, 0.045];

pub fn netz(netze: &[zimmerei::Netz], stoffe: &Stoffe) -> Gd<ArrayMesh> {
    einsetzen(&rohnetz(netze), stoffe)
}
/// For what is moved all day: neither snow nor rain stays on it, as if it stood under a roof (see haus.gdshader).
pub fn netz_trocken(netze: &[zimmerei::Netz], stoffe: &Stoffe) -> Gd<ArrayMesh> {
    let mut f = rohnetz(netze);
    f.iter_mut().flat_map(|f| &mut f.farbe).filter(|c| c.a >= 0.5).for_each(|c| c.a = (c.a - 0.5) * 0.9);
    einsetzen(&f, stoffe)
}
#[derive(Clone, Copy, PartialEq)]
enum Stoffart {
    Haus,
    Fels,
    /// Polished metal.
    Blank,
    Glas,
    Schein,
    Schatten,
}
/// A surface in plain numbers, worked out wherever there is time.
pub struct Rohflaeche {
    art: Stoffart,
    ort: Vec<Vector3>,
    normal: Vec<Vector3>,
    /// For the glow its plain numbers, see schein.rs.
    tangent: Vec<f32>,
    uv: Vec<Vector2>,
    folge: Vec<Vector2>,
    farbe: Vec<Color>,
    index: Vec<i32>,
    /// The same corners with fewer faces for a house further off, see `STUFEN`.
    grob: [Vec<i32>; 3],
}
impl Rohflaeche {
    #[cfg(test)]
    pub fn dreiecke(&self) -> usize {
        self.index.len() / 3
    }
    fn neu(art: Stoffart) -> Self {
        Self { art, ort: vec![], normal: vec![], tangent: vec![], uv: vec![], folge: vec![], farbe: vec![], index: vec![], grob: Default::default() }
    }
}
impl Rohflaeche {
    fn felder(&self) -> VarArray {
        self.felder_mit(|| ())
    }
    /// With a pause after every list: a big one alone takes some milliseconds to copy.
    fn felder_mit(&self, pause: impl Fn()) -> VarArray {
        let mut felder = VarArray::new();
        felder.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
        let mut setze = |k: ArrayType, v: Variant| {
            felder.set(k.ord() as usize, &v);
            pause();
        };
        setze(ArrayType::VERTEX, PackedVector3Array::from(&self.ort[..]).to_variant());
        if !self.normal.is_empty() {
            setze(ArrayType::NORMAL, PackedVector3Array::from(&self.normal[..]).to_variant());
            setze(ArrayType::TANGENT, PackedFloat32Array::from(&self.tangent[..]).to_variant());
            setze(ArrayType::COLOR, PackedColorArray::from(&self.farbe[..]).to_variant());
        }
        if !self.uv.is_empty() {
            setze(ArrayType::TEX_UV, PackedVector2Array::from(&self.uv[..]).to_variant());
        }
        setze(ArrayType::TEX_UV2, PackedVector2Array::from(&self.folge[..]).to_variant());
        setze(ArrayType::INDEX, PackedInt32Array::from(&self.index[..]).to_variant());
        felder
    }
    /// The coarser lists of corners. Godot takes one as soon as its length is less than a point of the screen.
    fn stufen(&self) -> VarDictionary {
        self.stufen_mit(|| ())
    }
    fn stufen_mit(&self, pause: impl Fn()) -> VarDictionary {
        let mut stufen = VarDictionary::new();
        let mut zuvor = self.index.len();
        for (g, weit) in self.grob.iter().zip(STUFEN) {
            if !g.is_empty() && g.len() < zuvor {
                stufen.set(weit, &PackedInt32Array::from(&g[..]));
                zuvor = g.len();
                pause();
            }
        }
        stufen
    }
    /// Gives this surface its material, the `i`th of the mesh.
    fn beziehe(&self, mesh: &mut Gd<ArrayMesh>, i: i32, stoffe: &Stoffe) {
        mesh.surface_set_material(
            i,
            match self.art {
                Stoffart::Haus => &stoffe.haus,
                Stoffart::Fels => &stoffe.fels,
                Stoffart::Blank => &stoffe.blank,
                Stoffart::Glas => &stoffe.glas,
                Stoffart::Schein => return,
                Stoffart::Schatten => &stoffe.schatten,
            },
        );
    }
}
/// Packs the numbers for Godot on a thread beside the game, still without materials: those come with `beziehen`.
pub fn packen(flaechen: &mut [Rohflaeche]) -> Gd<ArrayMesh> {
    let mut mesh = ArrayMesh::new_gd();
    for f in flaechen {
        if f.art == Stoffart::Schein {
            crate::schein::merke(&mut mesh, &f.tangent);
        } else {
            mesh.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &f.felder()).lods(&f.stufen()).done();
        }
        // Godot now owns all the geometry. Only the order of the materials travels with it.
        *f = Rohflaeche::neu(f.art);
    }
    mesh
}
pub fn beziehen(mesh: &mut Gd<ArrayMesh>, flaechen: &[Rohflaeche], stoffe: &Stoffe) {
    for (i, f) in flaechen.iter().filter(|f| f.art != Stoffart::Schein).enumerate() {
        f.beziehe(mesh, i as i32, stoffe);
    }
}
/// Hands the numbers to Godot, only in the main thread.
pub fn einsetzen(flaechen: &[Rohflaeche], stoffe: &Stoffe) -> Gd<ArrayMesh> {
    einsetzen_mit(flaechen, stoffe, || ())
}
fn einsetzen_mit(flaechen: &[Rohflaeche], stoffe: &Stoffe, pause: impl Fn()) -> Gd<ArrayMesh> {
    let mut mesh = ArrayMesh::new_gd();
    for f in flaechen {
        pause();
        if f.art == Stoffart::Schein {
            crate::schein::merke(&mut mesh, &f.tangent);
            continue;
        }
        mesh.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &f.felder()).lods(&f.stufen()).done();
        let i = mesh.get_surface_count() - 1;
        f.beziehe(&mut mesh, i, stoffe);
    }
    mesh
}
/// The same while the game goes on: Godot's own threads pack surface after surface, which takes some milliseconds each.
/// Nobody else may know the mesh before it is whole.
struct Einsatz {
    mesh: Gd<ArrayMesh>,
    fertig: usize,
    auftrag: Option<i64>,
    /// Before the shaders that wait in the same queue.
    eilt: bool,
}
/// Corners of a surface that takes too long for one picture.
const GROSS: usize = 12_000;
impl Einsatz {
    fn neu() -> Self {
        Self { mesh: ArrayMesh::new_gd(), fertig: 0, auftrag: None, eilt: false }
    }
    /// Only calls into Godot run over there, none of ours.
    fn packe(&mut self, felder: VarArray, stufen: VarDictionary) {
        let packe =
            self.mesh.callable("add_surface_from_arrays").bind(&[PrimitiveType::TRIANGLES.to_variant(), felder.to_variant(), VarArray::new().to_variant(), stufen.to_variant()]);
        self.auftrag = Some(WorkerThreadPool::singleton().add_task_ex(&packe).high_priority(self.eilt).done());
    }
    /// The whole mesh behind the curtain, in short breaths.
    fn in_atemzuegen(mut self, flaechen: &[Rohflaeche], stoffe: &Stoffe) -> Gd<ArrayMesh> {
        use landschaft::atem::{atme, warte};
        self.eilt = true;
        for f in flaechen {
            if f.art == Stoffart::Schein {
                crate::schein::merke(&mut self.mesh, &f.tangent);
                continue;
            }
            let felder = f.felder_mit(atme);
            let stufen = f.stufen_mit(atme);
            self.packe(felder, stufen);
            let a = self.auftrag.expect("just handed over");
            warte(|| WorkerThreadPool::singleton().is_task_completed(a));
            WorkerThreadPool::singleton().wait_for_task_completion(a);
            self.auftrag = None;
            atme();
            let i = self.mesh.get_surface_count() - 1;
            f.beziehe(&mut self.mesh, i, stoffe);
            atme();
        }
        self.mesh.clone()
    }
    /// Once a picture until the mesh comes, always with the same surfaces.
    fn weiter(&mut self, flaechen: &[Rohflaeche], stoffe: &Stoffe) -> Option<Gd<ArrayMesh>> {
        let mut helfer = WorkerThreadPool::singleton();
        if let Some(a) = self.auftrag {
            if !helfer.is_task_completed(a) {
                return None;
            }
            helfer.wait_for_task_completion(a);
            self.auftrag = None;
            let i = self.mesh.get_surface_count() - 1;
            flaechen[self.fertig].beziehe(&mut self.mesh, i, stoffe);
            self.fertig += 1;
        }
        if let Some(f) = flaechen.get(self.fertig).filter(|f| f.art == Stoffart::Schein) {
            crate::schein::merke(&mut self.mesh, &f.tangent);
            self.fertig += 1;
        }
        let Some(f) = flaechen.get(self.fertig) else { return Some(self.mesh.clone()) };
        self.packe(f.felder(), f.stufen());
        None
    }
}
impl Drop for Einsatz {
    fn drop(&mut self) {
        if let Some(a) = self.auftrag {
            WorkerThreadPool::singleton().wait_for_task_completion(a);
        }
    }
}
/// Several meshes one after the other.
#[derive(Default)]
pub struct Einsaetze {
    pub netze: Vec<Gd<ArrayMesh>>,
    einsatz: Option<Einsatz>,
}
impl Einsaetze {
    /// Once a picture, always with the same shapes, until all of them are there.
    pub fn weiter(&mut self, alle: &[&[Rohflaeche]], stoffe: &Stoffe) -> bool {
        while let Some(f) = alle.get(self.netze.len()) {
            let Some(netz) = self.einsatz.get_or_insert_with(Einsatz::neu).weiter(f, stoffe) else { return false };
            self.einsatz = None;
            self.netze.push(netz);
        }
        true
    }
    /// Now, whatever it costs.
    pub fn sofort(&mut self, alle: &[&[Rohflaeche]], stoffe: &Stoffe) {
        self.einsatz = None;
        for f in &alle[self.netze.len()..] {
            // A single big surface would hold up the picture: Godot's threads pack that one.
            if landschaft::atem::arbeitet() && f.iter().any(|r| r.ort.len() > GROSS) {
                self.netze.push(Einsatz::neu().in_atemzuegen(f, stoffe));
                continue;
            }
            self.netze.push(einsetzen_mit(f, stoffe, landschaft::atem::atme));
        }
    }
}
pub fn rohnetz(netze: &[zimmerei::Netz]) -> Vec<Rohflaeche> {
    rohnetz_mit(netze, None)
}
/// For a whole house: from afar it leaves out whatever nobody can see from outside once it is finished.
/// Until then `lod_bias` has to keep the full shape on the screen.
pub fn rohnetz_haus(netze: &[zimmerei::Netz]) -> Vec<Rohflaeche> {
    rohnetz_mit(netze, Some(zimmerei::vorrat::gesehen(netze)))
}
fn rohnetz_mit(netze: &[zimmerei::Netz], gesehen: Option<Vec<Vec<u8>>>) -> Vec<Rohflaeche> {
    let mut aus = vec![];
    let gedeckt = zimmerei::vorrat::gedeckt(netze);
    // Glass needs its own shader, and living rock is reckoned so dearly that no other wall should carry it along. Everything
    // else shares one texture array.
    for art in [Stoffart::Haus, Stoffart::Fels, Stoffart::Blank, Stoffart::Glas] {
        let glas = art == Stoffart::Glas;
        let mut f = Rohflaeche::neu(art);
        for (nr, n) in netze.iter().enumerate() {
            // Rock carries a mark in its u, see gewerbe.rs.
            let hier = |d: &[u32; 3]| {
                art == match n.stoff {
                    zimmerei::Stoff::Glas => Stoffart::Glas,
                    // Where iron came first, earth lies in its mesh.
                    zimmerei::Stoff::Erde | zimmerei::Stoff::Eisen if n.uv[d[0] as usize][0] >= 900. => Stoffart::Fels,
                    zimmerei::Stoff::Erde | zimmerei::Stoff::Eisen if n.uv[d[0] as usize][0] >= 600. => Stoffart::Blank,
                    _ => Stoffart::Haus,
                }
            };
            let dreiecke = n.index.as_chunks::<3>().0;
            if !dreiecke.iter().any(hier) {
                continue;
            }
            let (schicht, kachel) = schicht(n.stoff);
            let start = f.ort.len() as i32;
            f.ort.extend(n.ort.iter().map(|p| Vector3::from_array(*p)));
            f.normal.extend(n.normale.iter().map(|p| Vector3::from_array(*p)));
            f.tangent.extend(tangenten(&n.ort, &n.normale, &n.uv, &n.index));
            if glas {
                glasdaten(n, &mut f.uv, &mut f.folge);
            } else {
                f.uv.extend(n.uv.iter().map(|u| Vector2::new(u[0], u[1]) * kachel));
                if matches!(n.stoff, zimmerei::Stoff::Ziegel | zimmerei::Stoff::Schindel) {
                    dachkanten(n, schicht, &mut f.folge);
                } else {
                    f.folge.extend(n.folge.iter().map(|&f| Vector2::new(f, schicht)));
                }
            }
            // The shade in the corners shares its channel with what lies under a roof, see haus.gdshader.
            let trocken = &gedeckt[nr];
            f.farbe.extend(n.farbe.iter().zip(trocken).enumerate().map(|(i, (c, &t))| {
                // Beaten earth carries its shade in the colour, so that wet and dry can run into each other from corner to corner.
                let (hell, a) = if n.getreten(i) { (0.6 + c[3] * 0.4, (!t) as i32 as f32) } else { (1., if t { c[3] * 0.45 } else { 0.5 + c[3] * 0.5 }) };
                Color::from_rgba(c[0] / 3. * hell, c[1] / 3. * hell, c[2] / 3. * hell, a)
            }));
            let klein = ziegelkoerper(n);
            for (stufe, grob) in f.grob.iter_mut().enumerate() {
                for (i, d) in dreiecke.iter().enumerate().filter(|(_, d)| hier(d)) {
                    let gesehen = gesehen.as_ref().map_or(2, |g| g[nr][i]);
                    if gesehen > [0, 0, 1][stufe] && (stufe == 0 || !klein.contains(&d[0])) {
                        grob.extend([start + d[0] as i32, start + d[2] as i32, start + d[1] as i32]);
                    }
                }
            }
            // Godot sees the front where the corners run clockwise.
            f.index.extend(dreiecke.iter().filter(|d| hier(d)).flat_map(|d| [start + d[0] as i32, start + d[2] as i32, start + d[1] as i32]));
        }
        if !f.index.is_empty() {
            aus.push(f);
        }
    }
    aus.extend(schein(netze));
    aus
}
// The glow in front of windows and lanterns is drawn for all houses at once, see schein.rs.
fn schein(netze: &[zimmerei::Netz]) -> Option<Rohflaeche> {
    let mut flecken = vec![];
    for n in netze.iter().filter(|n| n.stoff == zimmerei::Stoff::Glas) {
        flecken.extend(glasflaechen(n).map(|s| crate::schein::Fleck { mitte: s.mitte, aussen: s.aussen, folge: s.folge, los: s.los }));
        let alle = leuchten(n);
        flecken.extend(alle.iter().map(|l| crate::schein::Fleck { mitte: l.um.center(), aussen: Vector3::BACK * hof(l, &alle), folge: l.folge, los: crate::schein::LATERNE }));
    }
    (!flecken.is_empty()).then(|| Rohflaeche { tangent: crate::schein::zahlen(&flecken), ..Rohflaeche::neu(Stoffart::Schein) })
}
// The silhouette only needs positions and build order, across all materials.
pub fn rohschatten(netze: &[zimmerei::Netz]) -> Vec<Rohflaeche> {
    let mut s = Rohflaeche::neu(Stoffart::Schatten);
    for n in netze.iter().filter(|n| !n.index.is_empty()) {
        let start = s.ort.len() as i32;
        s.ort.extend(n.ort.iter().map(|p| Vector3::from_array(*p)));
        // Plants throw no shadow while they are gone. The same share as in haus.gdshader.
        // Flags carry their mark below zero, so that their shadow turns with the wind too.
        // Fir that is only there in winter throws none: it would lie there all summer.
        let pflanze = |u: f32, v: f32| match u * 0.5 {
            _ if u >= 600. && v >= 600. => 2.,
            // Young trees: what is green in winter never goes.
            u if (1000. ..1800.).contains(&u) => {
                if u < 1745. {
                    (((u - 997.5) / 5.).floor() * 0.618 + 0.07).fract()
                } else {
                    -1.
                }
            }
            u if (300. ..1000.).contains(&u) => (((u - 497.5) / 5.).floor() * 0.618 + 0.07).fract(),
            u if (32. ..272.).contains(&u) => -u,
            _ => -1.,
        };
        s.folge.extend(
            n.folge
                .iter()
                .zip(&n.uv)
                .map(|(&f, uv)| Vector2::new(f, if n.stoff == zimmerei::Stoff::Tuch || n.stoff == zimmerei::Stoff::Pflanze { pflanze(uv[0], uv[1]) } else { -1. })),
        );
        s.index.extend(n.index.chunks_exact(3).flat_map(|d| [start + d[0] as i32, start + d[2] as i32, start + d[1] as i32]));
        if n.stoff == zimmerei::Stoff::Glas {
            s.index.extend(n.index.iter().map(|&i| start + i as i32));
        }
    }
    // Washing and hems need their picture coordinates to move their shadow along, all other houses do without.
    let tuch = |n: &zimmerei::Netz| matches!(n.stoff, zimmerei::Stoff::Tuch | zimmerei::Stoff::Pflanze);
    if netze.iter().any(|n| tuch(n) && n.uv.iter().any(|u| u[0] < -1800. || (840. ..860.).contains(&u[0]))) {
        s.uv = netze.iter().filter(|n| !n.index.is_empty()).flat_map(|n| n.uv.iter().map(move |u| if tuch(n) { Vector2::new(u[0], u[1]) * 0.5 } else { Vector2::ZERO })).collect();
    }
    if s.index.is_empty() { vec![] } else { vec![s] }
}
/// The layers of the texture array, in this order.
const LAGEN: [&str; 9] = ["balken", "brett", "putz", "bruchstein", "ziegel", "schindel", "tuch", "erde", "stroh"];
#[derive(Clone)]
pub struct Stoffe {
    schatten: Gd<ShaderMaterial>,
    haus: Gd<ShaderMaterial>,
    fels: Gd<ShaderMaterial>,
    blank: Gd<ShaderMaterial>,
    glas: Gd<ShaderMaterial>,
    pub schein: Gd<ShaderMaterial>,
}
// Putting the layers together takes long. They stay for the next village.
thread_local!(pub static FERTIG: Merk<Option<Stoffe>> = const { Merk::neu(None) });
impl Stoffe {
    pub fn gemerkt() -> Self {
        FERTIG.with_borrow(Clone::clone).unwrap_or_else(|| {
            let neu = Self::neu();
            FERTIG.set(Some(neu.clone()));
            neu
        })
    }
    /// The painted flags of this valley, see `wappen`.
    pub fn wappentuch(&self, t: &Gd<Texture2DArray>) {
        self.haus.clone().set_shader_parameter("wappentuch", &t.to_variant());
    }
    /// The layers of the houses, for others who paint what lies on them.
    pub fn bild(&self) -> Variant {
        self.haus.get_shader_parameter("bild")
    }
    /// The same with the grain of their surfaces.
    pub fn bilder(&self) -> [Variant; 2] {
        ["bild", "bild_n"].map(|n| self.haus.get_shader_parameter(n))
    }
    pub fn neu() -> Self {
        let mut haus = ShaderMaterial::new_gd();
        haus.set_shader(&load::<Shader>("res://shader/haus.gdshader"));
        // First of all that is solid: seen from close by, half the wood stands behind houses, and its leaves are dear to sort out.
        haus.set_render_priority(-2);
        for (feld, ende) in [("bild", ""), ("bild_n", "_n"), ("bild_r", "_r")] {
            let bilder = LAGEN
                .iter()
                .map(|n| {
                    let pfad = format!("res://stoffe/{n}{ende}.png");
                    landschaft::atem::atme();
                    hole::<Texture2D>(&pfad).and_then(|b| b.get_image()).expect(&pfad)
                })
                .collect::<Array<_>>();
            landschaft::atem::atme();
            let mut lagen = Texture2DArray::new_gd();
            assert_eq!(lagen.create_from_images(&bilder), godot::global::Error::OK, "{feld}");
            haus.set_shader_parameter(feld, &lagen.to_variant());
        }
        for bild in ["gestein", "gesteinshang"] {
            haus.set_shader_parameter(bild, &load::<Texture2D>(&format!("res://natur/{bild}.png")).to_variant());
        }
        let [fels, blank] = ["FELS", "BLANK"].map(|was| {
            let mut shader = Shader::new_gd();
            shader.set_code(&haus.get_shader().unwrap().get_code().to_string().replacen("render_mode", &format!("#define {was}\nrender_mode"), 1));
            let mut stoff = haus.duplicate_resource();
            stoff.set_shader(&shader);
            stoff
        });
        let mut glas = ShaderMaterial::new_gd();
        glas.set_shader(&load::<Shader>("res://shader/glas.gdshader"));
        let mut schein = ShaderMaterial::new_gd();
        schein.set_shader(&load::<Shader>("res://shader/schein.gdshader"));
        // After water and smoke, which would paint over it: it leaves no depth behind.
        schein.set_render_priority(1);
        let mut shader = Shader::new_gd();
        shader.set_code(
            "shader_type spatial;
            instance uniform float fortschritt = 1.0;
            instance uniform float bluete : instance_index(4) = 1.0;
            instance uniform vec2 kappe : instance_index(10) = vec2(0.0);
            #include \"res://shader/fahne.gdshaderinc\"
            void vertex() {
                if (lose(UV.x)) schlage(UV, brise(MODEL_MATRIX[3].xz), MODEL_MATRIX, VERTEX);
                else if (weht(-UV2.y)) wehe(-UV2.y, 0.0, wind, MODEL_MATRIX, VERTEX, NORMAL);
                if (kappe.x > 0.0 && VERTEX.y > kappe.x) VERTEX.xz = mat2(vec2(cos(kappe.y), -sin(kappe.y)), vec2(sin(kappe.y), cos(kappe.y))) * VERTEX.xz;
                if (UV2.x > fortschritt + 0.0005 || UV2.y >= bluete) VERTEX = vec3(0.0);
            }",
        );
        let mut schatten = ShaderMaterial::new_gd();
        schatten.set_shader(&shader);
        Self { haus, fels, blank, glas, schein, schatten }
    }
}
fn schicht(s: zimmerei::Stoff) -> (f32, f32) {
    use zimmerei::Stoff::*;
    let name = match s {
        Balken => "balken",
        Brett => "brett",
        Putz => "putz",
        Bruchstein => "bruchstein",
        Ziegel => "ziegel",
        Schindel => "schindel",
        Stroh => "stroh",
        Glas => return (0., 1.),
        Tuch | Pflanze => "tuch",
        Eisen | Erde => "erde",
    };
    (LAGEN.iter().position(|l| *l == name).unwrap() as f32, if matches!(s, Ziegel | Schindel) { 1. } else { 0.5 })
}
pub fn sicht<T: Inherits<GeometryInstance3D>>(k: &Gd<T>, von: f32, bis: f32) {
    let mut k = k.clone().upcast::<GeometryInstance3D>();
    k.set_visibility_range_begin(von);
    k.set_visibility_range_end(bis);
}
/// Near and far picture share one middle: the distance counts from there, and otherwise neither shows for a moment.
pub fn eine_mitte(v: &mut [Gd<MeshInstance3D>]) {
    let netze: Vec<_> = v.iter().filter_map(|m| m.get_mesh()).filter(|n| n.get_surface_count() > 0).map(|n| n.get_aabb()).collect();
    if let Some(um) = netze.into_iter().reduce(|a, b| a.merge(b)) {
        v.iter_mut().for_each(|m| m.set_custom_aabb(um));
    }
}
pub fn lampe(k: &mut Gd<Node3D>, p: Vector3, reichweite: f32, feuer: bool) -> Gd<OmniLight3D> {
    let mut o = OmniLight3D::new_alloc();
    o.set_color(Color::from_rgb(1., if feuer { 0.64 } else { 0.75 }, if feuer { 0.31 } else { 0.43 }));
    o.set_param(light_3d::Param::RANGE, reichweite);
    o.set_param(light_3d::Param::ATTENUATION, 1.42);
    o.set_enable_distance_fade(true);
    o.set_distance_fade_begin(43.);
    o.set_distance_fade_length(30.);
    o.set_position(p);
    o.set_visible(false);
    k.add_child(&o);
    crate::lampen::melde(&mut o);
    o
}
/// The same for a candle in a lantern that burns at `flamme`.
pub fn laterne(k: &mut Gd<Node3D>, p: Vector3, flamme: Vector3, reichweite: f32) -> Gd<OmniLight3D> {
    let o = lampe(k, p, reichweite, false);
    crate::lampen::kerze(&o, Some(flamme - p));
    o
}

/// Godot runs the modifiers of every skeleton in every picture, also of those that hold still or cannot be seen, and throws
/// away what comes of it. They run by themselves whenever a pose changes, and that is when they are needed.
pub fn gelenke_ruhen(k: &Gd<Node3D>) {
    for g in k.find_children_ex("*").type_("Skeleton3D").owned(false).done().iter_shared() {
        g.cast::<Skeleton3D>().set_modifier_callback_mode_process(skeleton_3d::ModifierCallbackModeProcess::MANUAL);
    }
}
/// Limbs a little further on. What bends joints after the clip leaves a mark in Godot that hides the next movement of a
/// skeleton that rests, so it is told each time.
pub fn regen(spieler: &mut Gd<AnimationPlayer>, gestell: &mut Gd<Skeleton3D>, sekunden: f32) {
    spieler.advance(sekunden as f64);
    gestell.advance(sekunden as f64);
}

#[cfg(test)]
mod proben {
    /// The editor bakes the shaders without the game, and all it knows then of what they share is what the project says.
    #[test]
    fn was_alle_shader_teilen_kennt_auch_das_projekt() {
        let godot = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../godot");
        let projekt = std::fs::read_to_string(godot.join("project.godot")).unwrap();
        let mut fehlt = std::collections::BTreeSet::new();
        for f in ["natur", "shader"].iter().flat_map(|o| std::fs::read_dir(godot.join(o)).unwrap()).map(|f| f.unwrap().path()) {
            if f.extension().is_some_and(|e| e == "gdshader" || e == "gdshaderinc") {
                let text = std::fs::read_to_string(&f).unwrap();
                let namen = text.lines().filter_map(|z| z.trim().strip_prefix("global uniform ")?.split([':', ';', '=']).next()?.split_whitespace().last().map(str::to_string));
                fehlt.extend(namen.filter(|n| !projekt.contains(&format!("\n{n}={{"))));
            }
        }
        assert!(fehlt.is_empty(), "not in [shader_globals]: {fehlt:?}");
    }
}
