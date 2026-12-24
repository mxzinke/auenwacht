//! Measures what a picture costs and what holds it up: the processor, the
//! graphics chip or, over twenty minutes, the heat.
use crate::dorf::{Stand, Zahlen};
use crate::himmel::Uhr;
use crate::kamera::{Blick, MOTIVE};
use bevy::prelude::*;
use bevy::render::renderer::{RenderAdapterInfo, RenderDevice, RenderQueue};
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::window::{PresentMode, PrimaryWindow};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Clone)]
pub struct Abschnitt {
    name: String,
    blick: Blick,
    stunde: f32,
    tempo: f32,
    sekunden: f32,
    takt: bool,
    ohne: &'static str,
}
#[derive(Resource)]
pub struct Lauf {
    abschnitte: Vec<Abschnitt>,
    nummer: usize,
    seit: Option<Instant>,
    bilder: Vec<[f32; 4]>,
    ergebnis: Vec<serde_json::Value>,
    pub art: &'static str,
}
#[derive(Resource)]
pub struct Bericht {
    pub ziel: PathBuf,
    pub danach_ende: bool,
}
impl Lauf {
    fn neu(art: &'static str, abschnitte: Vec<Abschnitt>) -> Self {
        Self { abschnitte, nummer: 0, seit: None, bilder: Vec::new(), ergebnis: Vec::new(), art }
    }
    /// Every view as fast as the machine can, then in step with the screen.
    pub fn kurz() -> Self {
        let mut a: Vec<Abschnitt> = MOTIVE
            .iter()
            .map(|m| Abschnitt { name: m.0.into(), blick: m.1, stunde: m.2, tempo: 0., sekunden: 8., takt: false, ohne: "" })
            .collect();
        for m in [1, 2, 6] {
            let m = &MOTIVE[m];
            a.push(Abschnitt { name: format!("{} im Takt", m.0), blick: m.1, stunde: m.2, tempo: 0., sekunden: 12., takt: true, ohne: "" });
        }
        // What the dearest parts cost, seen in the same view.
        for (ohne, name) in [("schatten", "dorf ohne Schatten"), ("msaa", "dorf ohne Glättung")] {
            let m = &MOTIVE[1];
            a.push(Abschnitt { name: name.into(), blick: m.1, stunde: m.2, tempo: 0., sekunden: 8., takt: false, ohne });
        }
        if let Some(nur) = crate::wert("--nur") {
            a.retain(|a| nur.split(',').any(|n| n == a.name));
        }
        Self::neu("kurz", a)
    }
    /// Twenty minutes in step with the screen, one day every four minutes.
    pub fn lang() -> Self {
        let a = (0..20).map(|i| {
            let m = &MOTIVE[[1, 2, 0, 4, 5][i % 5]];
            Abschnitt { name: format!("Minute {}", i + 1), blick: m.1, stunde: ((8 + 6 * i) % 24) as f32, tempo: 0.1, sekunden: 60., takt: i % 5 != 4, ohne: "" }
        });
        Self::neu("lang", a.collect())
    }
    pub fn fortschritt(&self) -> String {
        match self.abschnitte.get(self.nummer) {
            Some(a) => format!("{} von {}: {}", self.nummer + 1, self.abschnitte.len(), a.name),
            None => "fertig".into(),
        }
    }
}

/// What the other threads note down, in microseconds.
#[derive(Resource, Clone, Default)]
struct Notiz(Arc<Werte>);
#[derive(Default)]
struct Werte {
    malen: AtomicU64,
    chip: AtomicU64,
    fertig: Mutex<Option<Instant>>,
    misst: AtomicBool,
}
#[derive(Resource, Default)]
struct Beginn(Option<Instant>);

pub struct MessenPlugin;
impl Plugin for MessenPlugin {
    fn build(&self, app: &mut App) {
        let n = Notiz::default();
        app.insert_resource(n.clone()).init_resource::<Beginn>().add_systems(First, |mut b: ResMut<Beginn>| b.0 = Some(Instant::now()));
        app.add_systems(Update, einstellen).add_systems(Last, messen);
        let r = app.sub_app_mut(RenderApp);
        r.insert_resource(n)
            .init_resource::<Beginn>()
            .add_systems(Render, (|mut b: ResMut<Beginn>| b.0 = Some(Instant::now())).in_set(RenderSystems::Queue))
            .add_systems(Render, nach_dem_malen.in_set(RenderSystems::Cleanup));
    }
}
fn nach_dem_malen(n: Res<Notiz>, b: Res<Beginn>, schlange: Res<RenderQueue>, geraet: Res<RenderDevice>, mut faden: Local<bool>) {
    let Some(anfang) = b.0 else { return };
    n.0.malen.store(anfang.elapsed().as_micros() as u64, Relaxed);
    if !n.0.misst.load(Relaxed) {
        return;
    }
    if !*faden {
        *faden = true;
        // The chip reports back only to someone who keeps asking.
        let (g, n) = (geraet.clone(), n.0.clone());
        std::thread::spawn(move || loop {
            if n.misst.load(Relaxed) {
                let _ = g.poll(bevy::render::render_resource::PollType::Poll);
            }
            std::thread::sleep(std::time::Duration::from_micros(400));
        });
    }
    let (n, abgabe) = (n.0.clone(), Instant::now());
    schlange.on_submitted_work_done(move || {
        let jetzt = Instant::now();
        let mut zuletzt = n.fertig.lock().unwrap();
        let ab = zuletzt.map_or(abgabe, |z| z.max(abgabe));
        n.chip.store(jetzt.duration_since(ab).as_micros() as u64, Relaxed);
        *zuletzt = Some(jetzt);
    });
}

/// Leaves out one dear part. Before the engine sorts what is visible: a light
/// whose shadows come on after that has no list of casters and brings it down.
fn einstellen(lauf: Option<Res<Lauf>>, mut sonne: Query<&mut DirectionalLight>, mut glatt: Query<&mut Msaa, With<Camera3d>>) {
    let ohne = lauf.as_ref().and_then(|l| l.abschnitte.get(l.nummer)).map_or("", |a| a.ohne);
    let schatten = ohne != "schatten" && !crate::ohne("schatten");
    for mut s in &mut sonne {
        if s.shadow_maps_enabled != schatten {
            s.shadow_maps_enabled = schatten;
        }
    }
    for mut g in &mut glatt {
        g.set_if_neq(if ohne == "msaa" || crate::ohne("msaa") { Msaa::Off } else { Msaa::Sample4 });
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn messen(
    mut c: Commands,
    lauf: Option<ResMut<Lauf>>,
    bericht: Option<Res<Bericht>>,
    stand: Res<Stand>,
    n: Res<Notiz>,
    b: Res<Beginn>,
    mut blick: ResMut<Blick>,
    mut uhr: ResMut<Uhr>,
    mut fenster: Query<&mut Window, With<PrimaryWindow>>,
    chip: Res<RenderAdapterInfo>,
    zahlen: Res<Zahlen>,
    zeiten: Res<bevy::diagnostic::DiagnosticsStore>,
    mut zuletzt: Local<Option<Instant>>,
    mut ende: MessageWriter<AppExit>,
) {
    let jetzt = Instant::now();
    let dt = zuletzt.replace(jetzt).map_or(0., |z| jetzt.duration_since(z).as_secs_f32() * 1000.);
    let Some(mut lauf) = lauf else {
        n.0.misst.store(false, Relaxed);
        return;
    };
    if *stand != Stand::Steht {
        return;
    }
    n.0.misst.store(true, Relaxed);
    let Some(a) = lauf.abschnitte.get(lauf.nummer).cloned() else { return };
    let vorlauf = if lauf.nummer == 0 { 6. } else { 1.5 };
    let Some(seit) = lauf.seit else {
        *blick = a.blick;
        uhr.stunde = a.stunde;
        uhr.tempo = a.tempo;
        for mut f in &mut fenster {
            f.present_mode = if a.takt { PresentMode::AutoVsync } else { PresentMode::AutoNoVsync };
        }
        lauf.seit = Some(jetzt);
        return;
    };
    let t = seit.elapsed().as_secs_f32();
    blick.dreh = a.blick.dreh + 0.06 * t;
    if t > vorlauf {
        let haupt = b.0.map_or(0., |b| b.elapsed().as_secs_f32() * 1000.);
        let ms = |a: &AtomicU64| a.load(Relaxed) as f32 / 1000.;
        lauf.bilder.push([dt, haupt, ms(&n.0.malen), ms(&n.0.chip)]);
    }
    if t < vorlauf + a.sekunden {
        return;
    }
    let mut bilder = std::mem::take(&mut lauf.bilder);
    // The first picture still carries the change of the settings.
    if bilder.len() > 3 {
        bilder.remove(0);
    }
    let teil = |k: usize| {
        let mut v: Vec<f32> = bilder.iter().map(|b| b[k]).collect();
        v.sort_by(f32::total_cmp);
        move |q: f32| (v[((v.len() - 1) as f32 * q) as usize] as f64 * 100.).round() / 100.
    };
    let (bild, haupt, malen, chipzeit) = (teil(0), teil(1), teil(2), teil(3));
    let summe: f32 = bilder.iter().map(|b| b[0]).sum();
    let wert = serde_json::json!({
        "name": a.name, "stunde": a.stunde, "takt": a.takt, "bilder": bilder.len(),
        "fps": (bilder.len() as f64 / summe as f64 * 10000.).round() / 10.,
        "bild_ms": { "p50": bild(0.5), "p95": bild(0.95), "p99": bild(0.99), "max": bild(1.) },
        "regeln_ms": haupt(0.5), "malen_ms": malen(0.5), "chip_ms": chipzeit(0.5),
    });
    println!("{wert}");
    let mut teile: Vec<_> = zeiten.iter().filter(|d| d.path().as_str().ends_with("elapsed_gpu")).filter_map(|d| Some((d.average()?, d.path().as_str().to_owned()))).collect();
    teile.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (ms, name) in teile.iter().take(14) {
        println!("   {ms:7.2} ms  {name}");
    }
    lauf.ergebnis.push(wert);
    lauf.nummer += 1;
    lauf.seit = None;
    if lauf.nummer < lauf.abschnitte.len() {
        return;
    }
    let groesse = fenster.iter().next().map(|f| (f.physical_width(), f.physical_height(), f.scale_factor()));
    let ganz = serde_json::json!({
        "maschine": "Bevy 0.20.1", "art": lauf.art, "chip": chip.name, "treiber": format!("{:?} {}", chip.backend, chip.driver_info),
        "system": std::env::consts::OS, "kerne": std::thread::available_parallelism().map_or(0, |n| n.get()),
        "groesse": groesse, "haeuser": zahlen.haeuser, "baeume": zahlen.baeume, "leute": zahlen.leute,
        "abschnitte": lauf.ergebnis,
    });
    let ziel = bericht.as_ref().map_or_else(
        || PathBuf::from(std::env::var("HOME").unwrap_or(".".into())).join(format!("Auenwacht-Messung-Bevy-{}.json", lauf.art)),
        |b| b.ziel.clone(),
    );
    let _ = std::fs::write(&ziel, serde_json::to_string_pretty(&ganz).unwrap());
    println!("{}", ziel.display());
    n.0.misst.store(false, Relaxed);
    c.remove_resource::<Lauf>();
    c.insert_resource(crate::menue::Fertig(ganz, ziel));
    if bericht.is_some_and(|b| b.danach_ende) {
        ende.write(AppExit::Success);
    }
}
