//! The village: houses, ground, plants and everybody on the roads.
use crate::stoffe::{Pflanze, Stoffe};
use bevy::animation::{AnimatedBy, AnimationTargetId};
use bevy::asset::RenderAssetUsages;
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::VisibilityRange;
use bevy::gltf::{Gltf, GltfLoaderSettings, GltfMesh, GltfSkin};
use bevy::light::NotShadowCaster;
use bevy::mesh::skinning::SkinnedMesh;
use bevy::prelude::*;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Deserialize)]
pub struct Haus {
    name: String,
}
#[derive(Deserialize)]
struct Pflanzung {
    form: String,
    fern: bool,
    wiese: bool,
    toene: Vec<[f32; 3]>,
    orte: Vec<[f32; 10]>,
}
#[derive(Deserialize)]
struct Knochen {
    name: String,
    vater: i32,
    ort: [f32; 3],
}
#[derive(Deserialize)]
struct Clip {
    tempo: f32,
}
#[derive(Deserialize)]
struct Leute {
    knochen_mann: Vec<Knochen>,
    knochen_frau: Vec<Knochen>,
    clips: HashMap<String, Clip>,
}
#[derive(Deserialize, Resource)]
pub struct Szene {
    haeuser: Vec<Haus>,
    pub lichter: Vec<[f32; 3]>,
    pflanzen: Vec<Pflanzung>,
    leute: Leute,
    wege: Vec<Vec<[f32; 3]>>,
    steher: Vec<[f32; 5]>,
}

#[derive(Resource)]
pub struct Ordner(pub PathBuf);
#[derive(Resource)]
pub struct Ladung {
    dateien: HashMap<&'static str, Handle<Gltf>>,
    stoffe: HashMap<String, Vec<String>>,
    orte: HashMap<String, Transform>,
}
impl Ladung {
    fn ort(&self, name: &str) -> Transform {
        self.orte.get(name).copied().unwrap_or_default()
    }
}
#[derive(Resource, Default, PartialEq, Clone, Copy)]
pub enum Stand {
    #[default]
    Laedt,
    Steht,
}
#[derive(Resource, Default)]
pub struct Zahlen {
    pub baeume: usize,
    pub haeuser: usize,
    pub leute: usize,
}
#[derive(Component)]
pub struct Laterne;
#[derive(Component)]
pub struct Geher {
    weg: usize,
    strecke: f32,
    tempo: f32,
}
#[derive(Resource)]
pub struct Wege(Vec<(Vec<Vec3>, Vec<f32>)>);

/// The names of the materials of every mesh, straight from the file.
fn stoffnamen(pfad: &Path, ziel: &mut HashMap<String, Vec<String>>, orte: &mut HashMap<String, Transform>) {
    let b = std::fs::read(pfad).unwrap_or_else(|e| panic!("{}: {e}", pfad.display()));
    let n = u32::from_le_bytes(b[12..16].try_into().unwrap()) as usize;
    let j: serde_json::Value = serde_json::from_slice(&b[20..20 + n]).unwrap();
    for m in j["meshes"].as_array().unwrap() {
        let namen = m["primitives"].as_array().unwrap().iter();
        let namen = namen.map(|p| j["materials"][p["material"].as_u64().unwrap() as usize]["name"].as_str().unwrap().into());
        ziel.insert(m["name"].as_str().unwrap().into(), namen.collect());
    }
    let zahl = |v: &serde_json::Value, i: usize, sonst: f32| v[i].as_f64().map_or(sonst, |x| x as f32);
    for n in j["nodes"].as_array().unwrap() {
        let (t, r) = (&n["translation"], &n["rotation"]);
        let lage = Transform::from_xyz(zahl(t, 0, 0.), zahl(t, 1, 0.), zahl(t, 2, 0.))
            .with_rotation(Quat::from_xyzw(zahl(r, 0, 0.), zahl(r, 1, 0.), zahl(r, 2, 0.), zahl(r, 3, 1.)));
        orte.insert(n["name"].as_str().unwrap_or("").into(), lage);
    }
}

pub struct DorfPlugin;
impl Plugin for DorfPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Stand>()
            .init_resource::<Zahlen>()
            .add_systems(Startup, laden)
            .add_systems(Update, (aufbauen.run_if(|s: Res<Stand>| *s == Stand::Laedt), gehen));
    }
}
fn laden(welt: &mut World) {
    let ordner = welt.resource::<Ordner>().0.clone();
    crate::stoffe::anlegen(&ordner, welt);
    let szene: Szene = serde_json::from_slice(&std::fs::read(ordner.join("szene.json")).unwrap()).unwrap();
    let (mut stoffe, mut orte) = (HashMap::new(), HashMap::new());
    let ablage = welt.resource::<AssetServer>();
    let dateien = ["dorf.glb", "land.glb", "pflanzen.glb", "leute.glb"].map(|n| {
        stoffnamen(&ordner.join(n), &mut stoffe, &mut orte);
        let griff = ablage.load_builder().with_settings(|s: &mut GltfLoaderSettings| {
            s.load_materials = RenderAssetUsages::empty();
            s.load_cameras = false;
            s.load_lights = false;
        });
        (n, griff.load(n))
    });
    welt.insert_resource(Ladung { dateien: dateien.into(), stoffe, orte });
    welt.insert_resource(szene);
}

const FERN_HAUS: f32 = 46.;
const FERN_BAUM: f32 = 34.;
fn bereich(von: f32, bis: f32) -> VisibilityRange {
    let rand = |x: f32| x..x;
    VisibilityRange { start_margin: rand(von), end_margin: rand(bis), use_aabb: false }
}

#[allow(clippy::too_many_arguments)]
fn aufbauen(
    mut c: Commands,
    ladung: Res<Ladung>,
    ablage: Res<AssetServer>,
    dateien: Res<Assets<Gltf>>,
    formen: Res<Assets<GltfMesh>>,
    netze: Res<Assets<Mesh>>,
    haeute: Res<Assets<GltfSkin>>,
    szene: Res<Szene>,
    stoffe: Res<Stoffe>,
    mut pflanzen: ResMut<Assets<Pflanze>>,
    mut graphen: ResMut<Assets<AnimationGraph>>,
    mut stand: ResMut<Stand>,
    mut zahlen: ResMut<Zahlen>,
) {
    if !ladung.dateien.values().all(|d| ablage.is_loaded_with_dependencies(d)) {
        return;
    }
    let datei = |n: &str| dateien.get(&ladung.dateien[n]).unwrap();
    // Every part of a shape with the name of what it is made of.
    let teile = |d: &str, n: &str| -> Vec<(Handle<Mesh>, String)> {
        let form = formen.get(&datei(d).named_meshes[n]).unwrap();
        form.primitives.iter().map(|p| p.mesh.clone()).zip(ladung.stoffe[n].iter().cloned()).collect()
    };

    for haus in &szene.haeuser {
        for (name, b) in [
            (haus.name.clone(), bereich(0., FERN_HAUS)),
            (format!("{}_fern", haus.name), bereich(FERN_HAUS, 1000.)),
        ] {
            let ort = ladung.ort(&name);
            for (netz, stoff) in teile("dorf.glb", &name) {
                let stoff = if stoff == "glas" { &stoffe.glas } else { &stoffe.haus };
                c.spawn((Mesh3d(netz), MeshMaterial3d(stoff.clone()), ort, b.clone()));
            }
        }
        zahlen.haeuser += 1;
    }
    for (netz, _) in teile("land.glb", "boden") {
        c.spawn((Mesh3d(netz), MeshMaterial3d(stoffe.boden.clone())));
    }
    for (netz, _) in teile("land.glb", "wasser") {
        c.spawn((Mesh3d(netz), MeshMaterial3d(stoffe.wasser.clone()), ladung.ort("wasser"), NotShadowCaster));
    }

    for p in &szene.pflanzen {
        let hoehe = |netz: &Handle<Mesh>| {
            let a = netze.get(netz).and_then(|m| m.final_aabb.map(|a| a.max.y));
            a.unwrap_or(if p.wiese { 0.3 } else { 3. })
        };
        let mut stufen = Vec::new();
        let grenze = if p.wiese { 15. } else { FERN_BAUM };
        let ende = if p.wiese { 34. } else { 1000. };
        for (name, b) in [(p.form.clone(), bereich(0., if p.fern { grenze } else { ende })), (format!("{}_fern", p.form), bereich(grenze, ende))] {
            if name.ends_with("_fern") && !p.fern {
                continue;
            }
            for (netz, stoff) in teile("pflanzen.glb", &name) {
                let h = hoehe(&netz);
                let toene: Vec<_> = p.toene.iter().map(|&t| pflanzen.add(stoffe.pflanze(&stoff, t, h))).collect();
                stufen.push((netz, toene, b.clone()));
            }
        }
        for o in &p.orte {
            let lage = Transform::from_xyz(o[0], o[1], o[2]).with_rotation(Quat::from_rotation_y(o[3])).with_scale(vec3(o[4], o[5], o[4]));
            for (netz, toene, b) in &stufen {
                let mut e = c.spawn((Mesh3d(netz.clone()), MeshMaterial3d(toene[o[9] as usize].clone()), lage, b.clone()));
                if p.wiese {
                    e.insert(NotShadowCaster);
                }
            }
            if !p.wiese {
                zahlen.baeume += 1;
            }
        }
    }

    let leute = datei("leute.glb");
    let mut arten = Vec::new();
    for (k, name) in ["mann", "frau"].into_iter().enumerate() {
        let mut graph = AnimationGraph::new();
        let clips = ["gehen", "stehen", "arbeiten"].map(|w| {
            let n = format!("{name}_{w}");
            (graph.add_clip(leute.named_animations[n.as_str()].clone(), 1., graph.root), szene.leute.clips[&n].tempo)
        });
        let knochen = if k == 0 { &szene.leute.knochen_mann } else { &szene.leute.knochen_frau };
        let haut = haeute.get(&leute.named_skins[name]).unwrap().inverse_bind_matrices.clone();
        arten.push((name, graphen.add(graph), clips, knochen, haut));
    }
    let mut mensch = |i: usize, lage: Transform, bewegung: usize| {
        let (name, graph, clips, knochen, haut) = &arten[i % 2];
        let mut spieler = AnimationPlayer::default();
        let tempo = 0.88 + 0.24 * ((i * 37) % 100) as f32 / 100.;
        spieler.play(clips[bewegung].0).repeat().set_speed(tempo).seek_to((i * 53 % 100) as f32 * 0.04);
        let wer = c.spawn((lage, Visibility::default(), spieler, AnimationGraphHandle(graph.clone()))).id();
        let mut glieder: Vec<Entity> = Vec::new();
        let mut namen: Vec<Vec<Name>> = Vec::new();
        for b in knochen.iter() {
            let (vater, mut kette) = match b.vater {
                -1 => (wer, vec![Name::new(*name)]),
                v => (glieder[v as usize], namen[v as usize].clone()),
            };
            kette.push(Name::new(b.name.clone()));
            let ziel = AnimationTargetId::from_names(kette.iter());
            glieder.push(c.spawn((Transform::from_translation(b.ort.into()), Visibility::default(), ziel, AnimatedBy(wer), ChildOf(vater))).id());
            namen.push(kette);
        }
        for (stufe, b) in [bereich(0., 7.), bereich(7., 24.), bereich(24., 1000.)].into_iter().enumerate() {
            for (netz, _) in teile("leute.glb", &format!("{name}{}_{stufe}", (i / 2) % 4)) {
                c.spawn((
                    Mesh3d(netz),
                    MeshMaterial3d(stoffe.leute[i % 2].clone()),
                    SkinnedMesh { inverse_bindposes: haut.clone(), joints: glieder.clone() },
                    Aabb { center: vec3a(0., 0.5, 0.), half_extents: vec3a(0.45, 0.6, 0.45) },
                    b.clone(),
                    ChildOf(wer),
                ));
            }
        }
        (wer, clips[bewegung].1 * tempo)
    };
    let (mut wege, mut geher) = (Vec::new(), Vec::new());
    for (i, w) in szene.wege.iter().enumerate() {
        let punkte: Vec<Vec3> = w.iter().map(|&p| p.into()).collect();
        let mut laenge = vec![0.];
        for k in 0..punkte.len() {
            laenge.push(laenge[k] + punkte[k].distance(punkte[(k + 1) % punkte.len()]));
        }
        let (wer, tempo) = mensch(i, Transform::from_translation(punkte[0]), 0);
        let strecke = laenge.last().unwrap() * ((i * 71) % 100) as f32 / 100.;
        geher.push((wer, Geher { weg: i, strecke, tempo }));
        wege.push((punkte, laenge));
    }
    for (i, s) in szene.steher.iter().enumerate() {
        let lage = Transform::from_xyz(s[0], s[1], s[2]).with_rotation(Quat::from_rotation_y(s[3]));
        mensch(i * 3 + 1, lage, 1 + s[4] as usize);
    }
    zahlen.leute = szene.wege.len() + szene.steher.len();
    for (wer, g) in geher {
        c.entity(wer).insert(g);
    }
    c.insert_resource(Wege(wege));

    // One light for every door; those closer than two paces share one.
    let mut gesetzt: Vec<Vec3> = Vec::new();
    for &l in &szene.lichter {
        let p = Vec3::from(l);
        if gesetzt.len() < 90 && gesetzt.iter().all(|q| q.distance(p) > 2.) {
            gesetzt.push(p);
            c.spawn((
                PointLight { color: Color::linear_rgb(1., 0.52, 0.18), range: 5., radius: 0.05, intensity: 0., shadow_maps_enabled: false, ..default() },
                Transform::from_translation(p),
                Laterne,
            ));
        }
    }
    *stand = Stand::Steht;
    info!("Dorf steht: {} Häuser, {} Bäume, {} Leute, {} Lichter", zahlen.haeuser, zahlen.baeume, zahlen.leute, gesetzt.len());
}

fn gehen(zeit: Res<Time>, wege: Option<Res<Wege>>, mut leute: Query<(&mut Geher, &mut Transform)>) {
    let Some(wege) = wege else { return };
    for (mut g, mut t) in &mut leute {
        let (punkte, laenge) = &wege.0[g.weg];
        let ganz = *laenge.last().unwrap();
        g.strecke = (g.strecke + g.tempo * zeit.delta_secs()) % ganz;
        let k = laenge.partition_point(|&l| l <= g.strecke).clamp(1, punkte.len()) - 1;
        let (a, b) = (punkte[k], punkte[(k + 1) % punkte.len()]);
        t.translation = a.lerp(b, (g.strecke - laenge[k]) / (laenge[k + 1] - laenge[k]).max(1e-4));
        let d = b - a;
        let ziel = Quat::from_rotation_y(d.x.atan2(d.z));
        t.rotation = t.rotation.slerp(ziel, 1. - (-6. * zeit.delta_secs()).exp());
    }
}
