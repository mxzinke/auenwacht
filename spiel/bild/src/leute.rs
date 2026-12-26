//! The figures: they follow the rules a tenth of a second behind, smoothly.
#[path = "blick.rs"]
mod blick;
#[path = "duell.rs"]
mod duell;
#[path = "gefecht.rs"]
mod gefecht;
use crate::blickfeld::Blickfeld;
use crate::formen::{dazwischen, lade, sicht};
use crate::haeuser::{Haeuser, geraet, warenbild};
use crate::naht::Naht;
use crate::requisiten::{Trage, trage};
use crate::standfuss::Standfuss;
use crate::tuer::Gang;
use godot::classes::animation::LoopMode;
use godot::classes::animation_mixer::AnimationCallbackModeProcess;
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::*;
use godot::prelude::*;
use regeln::kampf::LOSLASSEN;
use regeln::leute::{Fuhre, Haltung, Korb, Mensch, Rolle, Tun, Wer, Wirkung};
use regeln::requisit::{Bei, Zutat};
use regeln::vorfall::Sache;
use regeln::welt::Stelle;
use regeln::{Art, Ort, Ware, Welt};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize, Clone, Default)]
struct Clip {
    dauer: f32,
    schleife: bool,
    tempo: f32,
    #[serde(default)]
    treffer: Vec<f32>,
    #[serde(default)]
    geraet: String,
    #[serde(default)]
    knochen: String,
    #[serde(default)]
    ort: [f32; 3],
    #[serde(default)]
    drehung: [f32; 4],
    /// What the other hand holds: a shield, tongs.
    #[serde(default)]
    zusatz: Option<Griff>,
    /// The third ball of the juggler.
    #[serde(default)]
    dritter: Option<Griff>,
}
#[derive(Deserialize, Clone, Default)]
struct Griff {
    geraet: String,
    knochen: String,
    ort: [f32; 3],
    drehung: [f32; 4],
}
#[derive(Deserialize, Default)]
struct Buch {
    clips: HashMap<String, Clip>,
    /// The colours a body is painted in, above and below the belt.
    #[serde(default)]
    farben: HashMap<String, [[f32; 3]; 2]>,
}
/// Where a tool waits while nobody works with it.
#[derive(Clone)]
pub struct Ruhe {
    pub bau: u32,
    pub geraet: &'static str,
    pub lage: Transform3D,
}

struct Ablegen {
    ding: Gd<MeshInstance3D>,
    start: Transform3D,
    guertel: bool,
    /// Short enough to stay there until it is needed again.
    bleibt: Option<String>,
    /// Back to its place, not to the belt.
    ruhe: Option<Ruhe>,
    zeit: f32,
}

/// A band is thrown together from all corners.
const RAEUBERKLEID: [&str; 5] = ["raeuber", "raufbold", "strolch", "fuchs", "blech"];
/// Hats with a brim to take hold of, see LEUTE and BERUFE in bewegung/tracht.py.
const KREMPEN: [&str; 8] = ["mann_k2", "mann_k6", "mann_k7", "mann_hut_bauer", "mann_hut_schaefer", "mann_hut_foerster", "mann_hut_fuhrmann", "mann_hut_zimmermann"];
struct Figur {
    /// The step nearer or back that a trunk of this thickness asks for.
    zum_stamm: Vector3,
    /// What it holds was not there before.
    erscheint: bool,
    krempe: bool,
    knoten: Gd<Node3D>,
    spieler: Gd<AnimationPlayer>,
    gestell: Gd<Skeleton3D>,
    stufen: Stufen,
    hand: Gd<BoneAttachment3D>,
    ding: Gd<MeshInstance3D>,
    hand2: Gd<BoneAttachment3D>,
    ding2: Gd<MeshInstance3D>,
    ablegen: Vec<Ablegen>,
    /// The axe or the hammer on the back, between one job and the next.
    am_guertel: Option<(String, Gd<BoneAttachment3D>)>,
    nebenzeit: f32,
    kerbe: Option<Gd<Decal>>,
    tanz: Vector3,
    dreh: f32,
    /// Behind a barrow: how far the figure stands beside where the rules have it, and how much it is turned.
    schwenk: (Vector3, f32),
    karrenblick: f32,
    versatz: duell::Versatz,
    /// Limping: 1 while all the weight is on the bad leg, -1 on the good one.
    hinkt: f32,
    /// He has hit the ground.
    liegt: bool,
    wechselzeit: f32,
    blende: f32,
    /// Height of the fallen above the ground, before and now.
    hoch: [f32; 2],
    dritte: Option<(Gd<BoneAttachment3D>, Gd<MeshInstance3D>)>,
    laterne: Option<Laterne>,
    /// While the horn blows both hands are needed: the lantern hangs at the belt.
    gurtlampe: Option<Gd<MeshInstance3D>>,
    /// The one light of a band.
    fackel: Option<crate::raubzeug::Fackel>,
    /// The hoop of a child.
    reif: Option<crate::reif::Reif>,
    /// Where the flame is that others are to be lit by.
    flamme: Option<Vector3>,
    /// Which rim shows where something hides them, and what it was put on.
    rand: Option<(Rand, Tracht)>,
    /// The wool that is off the sheep already.
    ballen: Option<Gd<MeshInstance3D>>,
    tracht: Tracht,
    umziehen: f32,
    /// Seconds without getting anywhere while on the way.
    stockt: f32,
    /// The next clothes, half put on.
    neu: Option<Umkleide>,
    clip: String,
    /// Counts the postures, so that a blow keeps its kind until it is over.
    folge: (Haltung, u32),
    /// Children sit higher than their legs are long.
    hub: f32,
    haelt: String,
    /// Where the tool in the hand belongs.
    ruhe: Option<Ruhe>,
    vorher: Vector3,
    jetzt: Vector3,
    blick: [f32; 2],
    seit: f32,
    sichtbar: bool,
    dach: Option<Dachgang>,
    /// How far the body leans out of the upright, on ladders and roofs.
    neigt: f32,
    tempo: f32,
    lage: Option<(Vector3, f32, f32)>,
    /// Where the body was put last; outside of the picture it stays behind.
    steht: Option<(Vector3, f32, f32)>,
    /// How far the movement is behind, and whether it must show now, even in a pause.
    offen: f32,
    frisch: bool,
    fuesse: Gd<Standfuss>,
    /// Drawn in this picture, and not one of those behind the eye that only follow now and then.
    zeigt: bool,
    /// A body has weight: it follows the rules, but sets out, stops and turns within a few tenths of a second.
    nach: Option<(Vector3, f32)>,
    /// How fast it is seen to move.
    fahrt: f32,
    /// Where the rules last had this person indoors, and the way through the door.
    drin: Option<u32>,
    gang: Option<Gang>,
}
/// The colour of the line around whoever is hidden.
#[derive(Clone, Copy, PartialEq)]
enum Rand {
    Gewaehlt,
    Unser,
    Feind,
}
/// The glass that glows, and the light it gives.
struct Laterne {
    glas: Gd<MeshInstance3D>,
    licht: Gd<OmniLight3D>,
}
/// Somebody between the foot of a ladder and the ridge.
struct Dachgang {
    ort: Vector3,
    /// The place reached last: -2 on the ladder, -1 at the eaves.
    platz: i32,
    blick: f32,
    /// How high the boards were when he went up.
    boden: f32,
}
/// What one does on a bench.
#[derive(Clone, Copy, PartialEq)]
enum Bank {
    Still,
    Redet,
    Trinkt,
}
#[derive(Clone, Copy, PartialEq)]
enum Oben {
    Nein,
    Klettert,
    Steht,
    /// On the boards of the scaffold, upright before a wall.
    Mauert,
}
/// A blow, a step, a splash that can be heard and seen.
pub struct Schlag {
    pub was: &'static str,
    pub ort: Vector3,
    pub blick: f32,
}
/// What somebody has on. The face stays, the clothes follow the trade and the season.
#[derive(Clone, PartialEq, Default)]
struct Tracht {
    /// Whose body it is, for children do not stay children.
    wer: Wer,
    kleid: &'static str,
    /// The people of which lord.
    herr: Option<regeln::herren::Herr>,
    winter: bool,
    /// The cape over the head while it pours.
    regen: bool,
    /// Faded cloth for a household that never bought any.
    arm: bool,
    /// Someone else's hat, a pot or a swarm of bees sits up there.
    barhaupt: bool,
    /// What is tied to the back: 0 nothing, otherwise a choice of bedding and sack.
    buendel: u8,
    /// A small one in a cloth on the back, and in which.
    kind: u8,
    /// Bandaged until the wound has closed.
    verband: bool,
    /// Stripes on the sleeve for whoever is well trained, and a scar for whoever stood in a raid.
    rang: bool,
    narbe: bool,
}
/// Dressed by the village for the wall, with or without mail.
fn wehrkleid(kleid: &str) -> bool {
    matches!(kleid, "wache" | "ruestung")
}
/// Whoever is sent by a lord. The herald keeps his cape, the lord himself has come to eat.
fn herrenkleid(welt: &Welt, m: &Mensch) -> &'static str {
    let Some(f) = welt.fehde() else { return "bote" };
    let bote = f.bote == Some(m.id);
    match m.name.as_str() {
        "Fuhrmann" => "fuhrmann",
        "Graf Kuno" => "korn",
        "Frau Walburga" => "tuch",
        "Abt Ambros" => "pilger",
        _ if bote => "bote",
        _ if f.hauptmann == Some(m.id) => "ruestung",
        _ => "wache",
    }
}
/// Blue in the painting; red, violet or green for the people of a lord.
const HERRENFARBE: [[f32; 3]; 3] = [[5.2, 0.24, 0.09], [2.6, 0.24, 0.62], [0.55, 0.62, 0.11]];
/// Clothes that are being put on, a layer in every picture, and the old ones that are still to be seen until then.
struct Umkleide {
    tracht: Tracht,
    stufen: Stufen,
    lage: usize,
    alt: Vec<Gd<Node>>,
}
/// Everything that belongs to the clothes on these bones.
fn getragen(gestell: &Gd<Skeleton3D>) -> Vec<Gd<Node>> {
    gestell.get_children().iter_shared().filter(|x| x.is_in_group("kleid")).collect()
}
/// The lines for the chosen one, for ours and for the robbers. Bushes, and whoever fights in plain sight, hide nobody.
fn raender() -> [Option<Gd<ShaderMaterial>>; 3] {
    [None, Some((Color::from_rgb(0.36, 0.68, 1.), 1.5)), Some((Color::from_rgb(1., 0.2, 0.12), 1.5))].map(|f| {
        let mut maske = lade::<ShaderMaterial>("res://shader/umriss.tres")?;
        if let Some((farbe, luft)) = f {
            // The mask and behind it one line per corner.
            let mut kette = vec![maske.duplicate_resource()];
            while let Some(n) = kette[kette.len() - 1].get_next_pass() {
                kette.push(n.duplicate_resource().cast::<ShaderMaterial>());
            }
            for x in &mut kette {
                x.set_shader_parameter("farbe", &farbe.to_variant());
                x.set_shader_parameter("luft", &luft.to_variant());
                x.set_shader_parameter("ab", &15f32.to_variant());
            }
            for i in 1..kette.len() {
                let hinten = kette[i].clone();
                kette[i - 1].set_next_pass(&hinten);
            }
            maske = kette.swap_remove(0);
            let mut sicht = ShaderMaterial::new_gd();
            sicht.set_shader(&lade::<Shader>("res://shader/umriss_sicht.gdshader")?);
            sicht.set_render_priority(19);
            sicht.set_next_pass(&maske);
            maske = sicht;
        }
        Some(maske)
    })
}
thread_local!(static TUCH: std::cell::RefCell<Option<Gd<ArrayMesh>>> = const { std::cell::RefCell::new(None) });
/// The red cloth of the robbers round the neck.
fn halstuch(m: &Mensch, gestell: &mut Gd<Skeleton3D>) {
    let brust = format!("{}_chest", sorte(m));
    let (knochen, hals) = (gestell.find_bone(&brust), gestell.find_bone(&format!("{}_head", sorte(m))));
    let mesh = TUCH.with(|t| {
        let mut t = t.borrow_mut();
        if t.as_ref().is_none_or(|m| !m.is_instance_valid()) {
            *t = crate::raubzeug::halstuch();
        }
        t.clone()
    });
    let Some(mesh) = mesh.filter(|_| knochen >= 0 && hals >= 0) else { return };
    let mut an = BoneAttachment3D::new_alloc();
    gestell.add_child(&an);
    an.add_to_group("kleid");
    an.set_bone_name(&brust);
    let (ruhe, kopf) = (gestell.get_bone_global_rest(knochen), gestell.get_bone_global_rest(hals));
    let mut stueck = MeshInstance3D::new_alloc();
    stueck.set_mesh(&mesh);
    stueck.set_material_override(&crate::raubzeug::tuchstoff());
    stueck.set_transform(
        ruhe.affine_inverse()
            * Transform3D::new(Basis::from_axis_angle(Vector3::UP, 0.3 * (m.id % 5) as f32 - 0.6), Vector3::new(0., kopf.origin.y - 0.045, kopf.origin.z - 0.012)),
    );
    sicht(&stueck, 0., 140.);
    an.add_child(&stueck);
}
/// What somebody has tied to the back or the belt.
fn guerte(m: &Mensch, t: &Tracht, gestell: &mut Gd<Skeleton3D>) {
    if t.buendel > 0 {
        // A sack with the household in it, the bedding rolled across the top.
        let brust = format!("{}_chest", if m.wer == Wer::Kind { "kind" } else { sorte(m) });
        let knochen = gestell.find_bone(&brust);
        if knochen >= 0 {
            let mut an = BoneAttachment3D::new_alloc();
            gestell.add_child(&an);
            an.add_to_group("kleid");
            an.set_bone_name(&brust);
            let ruhe = gestell.get_bone_global_rest(knochen);
            let gross = if m.wer == Wer::Kind { 0.62 } else { 1. };
            let mitte = Vector3::new(0., ruhe.origin.y, ruhe.origin.z);
            let quer = Basis::from_axis_angle(Vector3::RIGHT, -0.12);
            let rolle = ["tuchrolle_rot", "tuchrolle_blau", "tuchrolle_gold"][t.buendel as usize - 1];
            for (name, ort, mass) in
                [("mehl", Vector3::new(0., -0.2, -0.23), Vector3::new(1.02, 0.88, 0.72)), (rolle, Vector3::new(0., 0.16, -0.23), Vector3::new(1.12, 1.05, 1.05))]
            {
                let Some(mesh) = geraet(name) else { continue };
                let mut stueck = MeshInstance3D::new_alloc();
                stueck.set_mesh(&mesh);
                let lage = Transform3D::new(quer * Basis::from_scale(mass * gross), mitte + ort * gross);
                stueck.set_transform(ruhe.affine_inverse() * lage);
                sicht(&stueck, 0., 90.);
                an.add_child(&stueck);
            }
        }
    }
    if t.kind > 0 && t.buendel == 0 {
        let brust = format!("{}_chest", sorte(m));
        let knochen = gestell.find_bone(&brust);
        if let Some(mesh) = geraet(&format!("wickelkind{}", t.kind - 1)).filter(|_| knochen >= 0) {
            let mut an = BoneAttachment3D::new_alloc();
            gestell.add_child(&an);
            an.add_to_group("kleid");
            an.set_bone_name(&brust);
            let ruhe = gestell.get_bone_global_rest(knochen);
            let mut stueck = MeshInstance3D::new_alloc();
            stueck.set_mesh(&mesh);
            stueck.set_transform(ruhe.affine_inverse() * Transform3D::new(Basis::IDENTITY, Vector3::new(0., ruhe.origin.y, ruhe.origin.z)));
            sicht(&stueck, 0., 90.);
            an.add_child(&stueck);
        }
    }
    if matches!(m.rolle, Rolle::Raeuber(_)) && RAEUBERKLEID.contains(&t.kleid) {
        halstuch(m, gestell);
    }
    let gurt = match t.kleid {
        "spielmann" => ("laute", "mann_chest"),
        "bader" => ("badertasche", "mann_pelvis"),
        "pilger" => ("pilgerstab", "mann_chest"),
        _ => return,
    };
    if let Some(mesh) = geraet(gurt.0) {
        let mut an = BoneAttachment3D::new_alloc();
        gestell.add_child(&an);
        an.add_to_group("kleid");
        an.set_bone_name(gurt.1);
        let mut stueck = MeshInstance3D::new_alloc();
        stueck.set_mesh(&mesh);
        sicht(&stueck, 0., 60.);
        an.add_child(&stueck);
    }
}
/// The clothes for near, middle and far, and the plainer shadow of those nearby. Only what the distance asks for
/// is there for Godot: every piece that moves along costs, seen or not.
#[derive(Default)]
struct Stufen {
    netze: [Vec<Gd<MeshInstance3D>>; 4],
    an: [bool; 4],
}
/// From where to where each one shows.
const WEITEN: [(f32, f32); 4] = [(0., 15.), (15., 46.), (46., 260.), (0., 15.)];
impl Stufen {
    fn stelle(&mut self, weit: f32) {
        for ((netze, an), (von, bis)) in self.netze.iter_mut().zip(&mut self.an).zip(WEITEN) {
            // Godot itself draws the exact line.
            let soll = (von - 2. ..bis + 2.).contains(&weit);
            if *an != soll {
                *an = soll;
                netze.iter_mut().for_each(|x| x.set_visible(soll));
            }
        }
    }
}
/// Where in the run the legs stand farthest apart, for whoever slides on it over the ice.
const GLEITEN: f32 = 0.93;
/// Where the lantern hangs, seen from the pelvis.
/// Where the left hand closes round a shaft, in the frame of its bone.
const FAUST: Vector3 = Vector3::new(0.0047, -0.0728, 0.084);
const GURTLAMPE: Vector3 = Vector3::new(0.235, 0.02, -0.06);
const HUELLE: Aabb = Aabb { position: Vector3::new(-2., -0.9, -2.), size: Vector3::new(4., 3.6, 4.) };
type Schrank = HashMap<String, (Gd<Mesh>, Gd<Skin>)>;
pub struct Leute {
    betten: HashMap<u32, gefecht::Bett>,
    wurzel: Gd<Node3D>,
    vorlagen: HashMap<&'static str, Gd<Node3D>>,
    /// Heads, bodies, hats and capes by name and level of detail.
    schrank: Schrank,
    naht: std::rc::Rc<Naht>,
    stoff: Option<Gd<ShaderMaterial>>,
    buch: Buch,
    figuren: HashMap<u32, Figur>,
    pub ruhe: Vec<Ruhe>,
    pub schlaege: Vec<Schlag>,
    /// Trunk and ladder on the shoulders of robbers.
    traegt: [Option<Transform3D>; 3],
    raender: [Option<Gd<ShaderMaterial>>; 3],
    /// Nobody sits down in wet grass.
    pub nass: bool,
    /// For whoever fells: the middle of the trunk where the axe goes in, and half its thickness.
    pub staemme: HashMap<u32, (Vector3, f32)>,
    /// Four at the trunk swing as one.
    pub rammtakt: f32,
    /// How far the horn has woken everybody, 0 to 1.
    alarm: f32,
    blicke: blick::Blicke,
    kreise: HashMap<(u32, u32), duell::Kreis>,
    /// Those at the fire outside who are not in the rules yet.
    gestalten: Vec<Figur>,
    fackeln: crate::raubzeug::Fackeln,
    /// By band: where its torch burns, who has it, where he stands and how bright it is.
    pub feuer: Vec<(u32, Vector3, Vector3, f32)>,
    liegendes: crate::raubzeug::Liegendes,
}
/// With a weapon in hand: legs and body do one thing, the arms hold what they hold in another clip. Name, body, right arm, left arm.
/// The clips of the arms bring along what is in their hand. Empty: the arm does what the body does. ~: the left one does what the right one would.
const MIT_WAFFE: [(&str, &str, &str, &str); 39] = [
    ("spiesslauf", "rennen", "wachgang_tag", "schlag"),
    ("bogenlauf", "rennen", "bogen_stehen", "bogen_stehen"),
    ("bogengang", "gehen", "bogen_stehen", "bogen_stehen"),
    ("spiess_reden", "reden", "wache_stehen_tag", ""),
    ("spiess_reden_2", "reden_2", "wache_stehen_tag", ""),
    ("spiess_lachen", "lachen", "wache_stehen_tag", ""),
    ("spiess_staunen", "staunen", "wache_stehen_tag", ""),
    ("spiess_winken", "winken", "wache_stehen_tag", "~"),
    ("spiess_zeigen", "zeigen", "wache_stehen_tag", "~"),
    ("spiess_rufen", "rufen", "wache_stehen_tag", ""),
    ("spiess_strecken", "strecken", "wache_stehen_tag", ""),
    ("spiess_suchen", "suchen", "wache_stehen_tag", ""),
    ("bogen_strecken", "strecken", "", "bogen_stehen"),
    ("bogen_suchen", "suchen", "", "bogen_stehen"),
    ("spiess_jubeln", "jubeln", "wache_stehen_tag", ""),
    ("bogen_jubeln", "jubeln", "", "bogen_stehen"),
    // Not everybody throws up both arms in the morning.
    ("strecken_2", "strecken", "stehen", ""),
    ("strecken_3", "strecken", "", "stehen"),
    ("bogen_reden", "reden", "", "bogen_stehen"),
    ("bogen_reden_2", "reden_2", "", "bogen_stehen"),
    ("bogen_lachen", "lachen", "", "bogen_stehen"),
    ("bogen_staunen", "staunen", "", "bogen_stehen"),
    ("bogen_winken", "winken", "", "bogen_stehen"),
    ("bogen_zeigen", "zeigen", "", "bogen_stehen"),
    // Robbers: club or axe before the chest, or the spear at the shoulder, and in the other hand a shield or the torch.
    ("raub_gehen", "gehen", "kampf_stehen", "kampf_stehen"),
    ("raub_rennen", "rennen", "kampf_stehen", "kampf_stehen"),
    ("raub_rufen", "rufen", "kampf_stehen", ""),
    ("raub_lachen", "lachen", "kampf_stehen", ""),
    ("raub_zeigen", "zeigen", "kampf_stehen", "~"),
    ("raub_reden", "reden", "kampf_stehen", ""),
    ("raubspiess_gehen", "gehen", "wachgang_tag", "kampf_stehen"),
    ("raubspiess_rennen", "rennen", "wachgang_tag", "kampf_stehen"),
    ("fackel_gehen", "gehen", "kampf_stehen", "leuchten"),
    ("fackel_rennen", "rennen", "kampf_stehen", "leuchten"),
    ("fackel_stehen", "kampf_stehen", "", "leuchten"),
    ("fackel_suchen", "suchen", "kampf_stehen", "leuchten"),
    ("fackelspiess_gehen", "gehen", "wachgang_tag", "leuchten"),
    ("fackelspiess_rennen", "rennen", "wachgang_tag", "leuchten"),
    ("fackelspiess_stehen", "wache_stehen_tag", "", "leuchten"),
];
fn mit_armen(alle: &Gd<AnimationLibrary>, art: &str, leib: &str, rechts: &str, links: &str) -> Option<Gd<Animation>> {
    let hol = |n: &str| alle.get_animation(&StringName::from(&format!("{art}_{n}")));
    let mut a = hol(leib)?.duplicate_resource().try_cast::<Animation>().ok()?;
    let eigen = hol(leib)?;
    for (seite, von) in [("_r", rechts), ("_l", links)] {
        if von.is_empty() {
            continue;
        }
        let spiegel = von == "~";
        let von = if spiegel { eigen.clone() } else { hol(von)? };
        for t in (0..a.get_track_count()).rev() {
            let pfad = a.track_get_path(t);
            let knochen = pfad.to_string();
            let arm = ["clavicle", "upperarm", "forearm", "hand", "fingers", "tips", "thumb"].iter().any(|k| knochen.ends_with(&format!("{k}{seite}")));
            if !arm || a.track_get_type(t) != animation::TrackType::ROTATION_3D {
                continue;
            }
            if spiegel {
                // The rest of every bone is the world's: across the body only the signs change.
                let q = von.find_track(&NodePath::from(&format!("{}_r", knochen.trim_end_matches("_l"))), animation::TrackType::ROTATION_3D);
                if q >= 0 {
                    (0..a.track_get_key_count(t)).rev().for_each(|k| a.track_remove_key(t, k));
                    for k in 0..von.track_get_key_count(q) {
                        let zeit = von.track_get_key_time(q, k);
                        let r = von.rotation_track_interpolate(q, zeit);
                        a.rotation_track_insert_key(t, zeit, Quaternion::new(r.x, -r.y, -r.z, r.w));
                    }
                }
                continue;
            }
            let q = von.find_track(&pfad, animation::TrackType::ROTATION_3D);
            if q >= 0 {
                let haelt = von.rotation_track_interpolate(q, 0.);
                for k in (0..a.track_get_key_count(t)).rev() {
                    a.track_remove_key(t, k);
                }
                a.rotation_track_insert_key(t, 0., haelt);
            }
        }
    }
    a.set_loop_mode(LoopMode::LINEAR);
    Some(a)
}
/// One figure each of man, woman and child, with only its own movements.
fn vorlagen(buch: &Buch) -> Vorlagen {
    let mut aus = HashMap::new();
    let mut schrank = HashMap::new();
    let mut naht = Naht::default();
    let mut stoff = None;
    let Some(szene) = crate::formen::szene("leute") else {
        return (aus, schrank, Default::default(), stoff);
    };
    let mut wache = crate::formen::Wache::default();
    for art in ["mann", "frau", "kind"] {
        let k = wache.nimm(szene.instantiate_as::<Node3D>());
        landschaft::atem::atme();
        for x in ["mann", "frau", "kind"] {
            if x != art {
                if let Some(n) = k.try_get_node_as::<Node>(x) {
                    n.free();
                }
            }
        }
        for sp in k.find_children_ex("*").type_("AnimationPlayer").owned(false).done().iter_shared() {
            let mut sp = sp.cast::<AnimationPlayer>();
            let Some(alt) = sp.get_animation_library("") else {
                continue;
            };
            let mut neu = AnimationLibrary::new_gd();
            for n in alt.get_animation_list().iter_shared().filter(|n| n.to_string().starts_with(art)) {
                landschaft::atem::atme();
                let Some(mut a) = alt.get_animation(&n).and_then(|a| a.duplicate_resource().try_cast::<Animation>().ok()) else {
                    continue;
                };
                for t in (0..a.get_track_count()).rev() {
                    if !a.track_get_path(t).to_string().starts_with(art) {
                        a.remove_track(t);
                    }
                }
                // Set once: a change of a shared clip makes Godot sort the bones of everybody anew.
                let kreis = buch.clips.get(&n.to_string()).is_some_and(|c| c.schleife);
                a.set_loop_mode(if kreis { LoopMode::LINEAR } else { LoopMode::NONE });
                neu.add_animation(&n, &a);
            }
            for (name, leib, rechts, links) in MIT_WAFFE.into_iter().filter(|_| art != "kind") {
                landschaft::atem::atme();
                if let Some(a) = mit_armen(&neu, art, leib, rechts, links) {
                    neu.add_animation(&StringName::from(&format!("{art}_{name}")), &a);
                }
            }
            sp.remove_animation_library("");
            sp.add_animation_library("", &neu);
            sp.set_callback_mode_process(AnimationCallbackModeProcess::MANUAL);
        }
        // The feet are in the hands of standfuss.rs.
        k.find_children_ex("Standbein").owned(false).done().iter_shared().for_each(|x| x.free());
        crate::formen::gelenke_ruhen(&k);
        // The clothes hang in one wardrobe. A figure takes out only what it wears.
        for x in k.find_children_ex("*").type_("MeshInstance3D").owned(false).done().iter_shared() {
            let x = x.cast::<MeshInstance3D>();
            if let Some(m) = x.get_active_material(0).and_then(|m| m.try_cast::<BaseMaterial3D>().ok()).filter(|_| stoff.is_none()) {
                let mut s = ShaderMaterial::new_gd();
                s.set_shader(&load::<Shader>("res://shader/kleid.gdshader"));
                s.set_shader_parameter("tuch", &m.get_texture(base_material_3d::TextureParam::ALBEDO).to_variant());
                s.set_shader_parameter("relief", &m.get_texture(base_material_3d::TextureParam::NORMAL).to_variant());
                stoff = Some(s);
            }
            if let (Some(m), Some(h)) = (x.get_mesh(), x.get_skin()) {
                let name = x.get_name().to_string();
                if let Some(n) = name.strip_suffix("_1") {
                    naht.dazu(n, &m);
                }
                schrank.insert(name, (m, h));
            }
            x.free();
            landschaft::atem::atme();
        }
        // Else a copy would load all three figures again.
        let mut k = k;
        k.set_scene_file_path("");
        aus.insert(art, k);
    }
    wache.abloesen();
    (aus, schrank, std::rc::Rc::new(naht), stoff)
}
type Vorlagen = (HashMap<&'static str, Gd<Node3D>>, Schrank, std::rc::Rc<Naht>, Option<Gd<ShaderMaterial>>);
// The three figures and their wardrobe are the same in every village.
thread_local!(static VORLAGEN: std::cell::RefCell<Option<Vorlagen>> = const { std::cell::RefCell::new(None) });
pub fn vergiss() {
    TUCH.take();
    for (_, k) in VORLAGEN.take().into_iter().flat_map(|v| v.0) {
        k.free();
    }
}
fn sorte(m: &Mensch) -> &'static str {
    match m.wer {
        Wer::Mann => "mann",
        Wer::Frau => "frau",
        Wer::Kind => "kind",
    }
}
/// Paints the small heads for the panels from the figures themselves:
/// godot --path godot --resolution 256x256 res://gesichter.tscn -- DIR
/// or a thing of the carpenter for a sign, on plain green:  … -- DIR wiege
#[derive(GodotClass)]
#[class(base=Node3D, init)]
struct Gesichter {
    base: Base<Node3D>,
    leute: Option<Leute>,
    reihe: Vec<(String, Mensch)>,
    figur: Option<Figur>,
    bild: i32,
    aus: String,
}
#[godot_api]
impl INode3D for Gesichter {
    fn ready(&mut self) {
        self.aus = Os::singleton().get_cmdline_user_args().get(0).map_or("/tmp".into(), |a| a.to_string());
        let mut b = Node3D::new_alloc();
        self.base_mut().add_child(&b);
        let mut l = DirectionalLight3D::new_alloc();
        l.set_rotation_degrees(Vector3::new(-32., 38., 0.));
        l.set_color(Color::from_rgb(1., 0.94, 0.82));
        l.set_param(light_3d::Param::ENERGY, 1.5);
        b.add_child(&l);
        let mut u = Environment::new_gd();
        u.set_background(environment::BgMode::COLOR);
        u.set_bg_color(Color::from_rgb(0.80, 0.68, 0.47));
        u.set_ambient_source(environment::AmbientSource::COLOR);
        u.set_ambient_light_color(Color::from_rgb(0.75, 0.8, 0.95));
        u.set_ambient_light_energy(0.75);
        let mut w = WorldEnvironment::new_alloc();
        w.set_environment(&u);
        b.add_child(&w);
        let mut k = Camera3D::new_alloc();
        k.set_fov(20.);
        b.add_child(&k);
        k.make_current();
        if Os::singleton().get_cmdline_user_args().get(1).is_some() {
            u.set_bg_color(Color::from_rgb(0., 1., 0.));
            let mut m = MeshInstance3D::new_alloc();
            m.set_mesh(&crate::formen::netz(&zimmerei::ziere(zimmerei::Zier::Wiege, 0).nah, &crate::formen::Stoffe::neu()));
            b.add_child(&m);
            k.set_position(Vector3::new(1.9, 1.5, 2.2));
            k.look_at(Vector3::new(0., 0.24, 0.));
            return;
        }
        self.leute = Some(Leute::neu(&mut b));
        for (wer, n, name) in [(Wer::Mann, 4, "mann"), (Wer::Frau, 4, "frau"), (Wer::Kind, 2, "kind")] {
            for g in 0..n {
                self.reihe.push((format!("{name}{g}"), Mensch { wer, gesicht: g, ..Default::default() }));
            }
        }
        for (g, wer, name) in [(50, Wer::Mann, "wache"), (100, Wer::Mann, "raeuber"), (150, Wer::Mann, "haendler"), (151, Wer::Frau, "haendlerin")] {
            self.reihe.push((name.into(), Mensch { wer, gesicht: g, ..Default::default() }));
        }
    }
    fn exit_tree(&mut self) {
        self.figur = None;
        self.leute = None;
    }
    fn process(&mut self, dt: f64) {
        let Some(l) = &mut self.leute else {
            self.bild += 1;
            if self.bild == 30 {
                let bild = self.base().get_viewport().and_then(|v| v.get_texture()).and_then(|t| t.get_image());
                let _ = bild.map(|b| b.save_png(&format!("{}/ding.png", self.aus)));
                self.base().get_tree().quit();
            }
            return;
        };
        if let Some(f) = &mut self.figur {
            crate::formen::regen(&mut f.spieler, &mut f.gestell, dt as f32);
        }
        self.bild += 1;
        if self.bild % 16 == 1 {
            if let Some(mut f) = self.figur.take() {
                f.knoten.set_visible(false);
                f.knoten.queue_free();
            }
            let Some((_, m)) = self.reihe.last() else {
                self.base().get_tree().quit();
                return;
            };
            let kleid = ["", "wache", "raeuber", "kraemer"][(m.gesicht / 50) as usize];
            let mut f = l.figur(m, &Tracht { kleid, ..Default::default() }).unwrap();
            f.stufen.stelle(1.);
            let art = sorte(m);
            f.spieler.play_ex().name(&format!("{art}_stehen")).done();
            f.ding.set_visible(false);
            f.knoten.set_rotation(Vector3::new(0., 0.35, 0.));
            self.figur = Some(f);
        }
        let Some(f) = &self.figur else { return };
        let art = sorte(&self.reihe.last().unwrap().1);
        let i = f.gestell.find_bone(&format!("{art}_head"));
        let kopf = if i >= 0 { (f.gestell.get_global_transform() * f.gestell.get_bone_global_pose(i)).origin } else { Vector3::new(0., 1.6, 0.) };
        let Some(v) = self.base().get_viewport() else { return };
        if let Some(mut k) = v.get_camera_3d() {
            let z = Vector3::new(0.02, kopf.y - 0.115, 0.);
            k.look_at_from_position(z + Vector3::new(0., 0.06, 1.3), z);
        }
        if self.bild % 16 == 0 {
            let (name, _) = self.reihe.pop().unwrap();
            if let Some(b) = v.get_texture().and_then(|t| t.get_image()) {
                b.save_png(&format!("{}/{name}.png", self.aus));
            }
        }
    }
}
/// Where the edge of the axe is when it meets the trunk, seen from who fells it.
pub const HIEBHOCH: f32 = 0.52;
const SCHNEIDE: Vector3 = Vector3::new(-0.105, 0.5, 1.01);
/// Seconds a body takes to follow, and to turn.
const TRAEGE: f32 = 0.11;
const WENDIG: f32 = 0.085;
impl Figur {
    /// From where the rules have somebody to where they are seen.
    fn folge_nach(&mut self, p: &mut Vector3, blick: &mut f32, traege: f32, sofort: bool, dt: f32) {
        let bogen = |a: f32| (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        match &mut self.nach {
            Some((o, b)) if !sofort && !self.frisch && o.distance_squared_to(*p) < 1.4 => {
                let alt = *o;
                *o += (*p - *o) * (1. - (-dt / traege).exp());
                let wende = if traege < TRAEGE { traege } else { WENDIG };
                *b = bogen(*b + (bogen(*blick - *b) * (1. - (-dt / wende).exp())).clamp(-9. * dt, 9. * dt));
                if dt > 0. {
                    self.fahrt = Vector2::new(o.x - alt.x, o.z - alt.z).length() / dt;
                }
                (*p, *blick) = (*o, *b);
            }
            n => *n = Some((*p, *blick)),
        }
    }
    /// Between street and hall somebody only walks, whatever the rules already have them do.
    fn schwelle(&mut self, m: &Mensch, haeuser: &Haeuser, anteil: f32, dt: f32, feld: &Blickfeld) -> Option<Mensch> {
        let jetzt = self.vorher.lerp(self.jetzt, anteil);
        if self.drin != m.drin {
            let war = std::mem::replace(&mut self.drin, m.drin);
            let geht = m.tot.is_none() && m.bahre.is_none() && m.gegner.is_none() && m.fuhre == Fuhre::Hand && feld.sieht(jetzt, 3., 70.);
            self.gang = match (war, m.drin, self.lage) {
                (_, Some(id), Some((p, blick, _))) if geht && self.sichtbar => haeuser.alle.get(&id).and_then(|h| Gang::hinein(id, h, p, blick, m.hoch > 0.5)),
                // Who carries a stretcher keeps step with it.
                (Some(id), None, _) if geht && !matches!(m.plan.front(), Some(Tun::Tu(_, _, Wirkung::Bahre(_)))) => {
                    haeuser.alle.get(&id).and_then(|h| Gang::hinaus(id, h, jetzt, m.hoch > 0.5))
                }
                _ => None,
            };
        }
        let g = self.gang.as_mut()?;
        if m.gegner.is_some() || m.tot.is_some() || !g.weiter(jetzt, m.tempo, dt) {
            self.gang = None;
            return None;
        }
        let (tempo, buendel) = (g.tempo, self.tracht.buendel > 0);
        let haltung = if tempo > 1.9 && m.haltung == Haltung::Rennen { Haltung::Rennen } else { Haltung::Gehen };
        Some(Mensch { drin: None, haltung, tempo, buendel, hand: None, gefasst: false, plan: Default::default(), ..m.clone() })
    }
}
impl Leute {
    /// After a leap through the year everybody is dressed anew.
    pub fn neu_ankleiden(&mut self) {
        for (_, mut f) in self.figuren.drain() {
            f.knoten.queue_free();
        }
        self.liegendes.leer();
    }
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Leute");
        eltern.add_child(&wurzel);
        let text = FileAccess::get_file_as_string("res://leute/clips.json").to_string();
        let mut buch: Buch = serde_json::from_str(&text).unwrap_or_default();
        for art in ["mann", "frau"] {
            for (name, leib, rechts, links) in MIT_WAFFE {
                let hol = |n: &str| buch.clips.get(&format!("{art}_{n}")).cloned();
                let Some(lauf) = hol(leib) else { continue };
                let (g, l) = (hol(rechts).unwrap_or(lauf.clone()), hol(links));
                let c = Clip { geraet: g.geraet, knochen: g.knochen, ort: g.ort, drehung: g.drehung, zusatz: l.and_then(|l| l.zusatz), ..lauf };
                buch.clips.insert(format!("{art}_{name}"), c);
            }
        }
        let (vorlagen, schrank, naht, stoff) = VORLAGEN.with_borrow(Clone::clone).unwrap_or_else(|| {
            let v = vorlagen(&buch);
            VORLAGEN.set(Some(v.clone()));
            v
        });
        Self {
            wurzel,
            vorlagen,
            schrank,
            naht,
            stoff,
            buch,
            betten: HashMap::new(),
            figuren: HashMap::new(),
            ruhe: vec![],
            schlaege: vec![],
            traegt: [None; 3],
            nass: false,
            staemme: HashMap::new(),
            raender: raender(),
            rammtakt: 0.,
            alarm: 0.,
            blicke: Default::default(),
            kreise: HashMap::new(),
            gestalten: vec![],
            fackeln: Default::default(),
            feuer: vec![],
            liegendes: Default::default(),
        }
    }
    /// The parts for one person: body, head and, if the trade or the frost asks for it, hat and cape.
    fn stuecke(&self, m: &Mensch, t: &Tracht) -> Vec<String> {
        let art = sorte(m);
        let da = |n: &str| self.schrank.contains_key(&format!("{n}_0"));
        let kind = m.wer == Wer::Kind;
        let i = m.gesicht % regeln::leute::koepfe(m.wer);
        let umhang = (t.winter || t.regen).then(|| format!("{art}_umhang{}", m.id % 3));
        let fremd = format!("{art}_k_{}", t.kleid);
        if !t.kleid.is_empty() && da(&fremd) {
            return [format!("{art}_{}", t.kleid), fremd].into_iter().chain(umhang).collect();
        }
        let mut leib = format!("{art}_{}", if t.kleid == "hemd" { "schaefer" } else { t.kleid });
        if kind || t.kleid.is_empty() || !da(&leib) {
            leib = format!("{art}{i}");
        }
        let beruf = format!("{art}_hut_{}", t.kleid);
        // Nobody wears straw in the snow, and not all of a trade buy from the same hatter.
        let berufshut = if t.winter { t.kleid != "bauer" || m.wer == Wer::Frau } else { wehrkleid(t.kleid) || m.id % 3 != 1 };
        let hut = if t.barhaupt {
            None
        } else if t.verband && !kind {
            Some((format!("{art}_hut_verband"), false))
        } else if !kind && !t.kleid.is_empty() && da(&beruf) && berufshut {
            Some((beruf, t.kleid == "baecker"))
        } else if t.winter {
            Some((format!("{art}_hut_winter{}", (m.id / 3) % 3), true))
        } else {
            None
        };
        let kopf = match &hut {
            Some((_, true)) => format!("{art}_o{i}"),
            // The flat cap sits lower on the skull than any hat.
            Some(_) if m.wer != Wer::Frau && matches!(t.kleid, "fischer" | "mueller" | "schuerfer" | "sieder" | "steinhauer") => format!("{art}_c{i}"),
            Some(_) => format!("{art}_h{i}"),
            // Some leave the hat at home. Below it is the hair from the portrait.
            None if (t.barhaupt || m.id.wrapping_mul(2654435761) >> 24 < if kind { 160 } else { 110 }) && da(&format!("{art}_b{i}")) => format!("{art}_b{i}"),
            None => format!("{art}_k{i}"),
        };
        let binde = (t.verband && !kind).then(|| format!("{art}_verband"));
        let rang = (t.rang && !t.winter).then(|| format!("{art}_rang"));
        [leib, kopf].into_iter().chain(hut.map(|h| h.0)).chain(rang).chain(binde).chain(umhang).collect()
    }
    /// Nobody buys the same bolt of cloth as the neighbour. Trades keep their colour, only washed more or less often.
    fn faerbung(&self, m: &Mensch, t: &Tracht) -> Option<(String, [Vector3; 2])> {
        const OBEN: [u32; 10] = [0xb8602c, 0x2f6fa3, 0x9a9a3c, 0xa8372a, 0x3f7a4a, 0xc98a34, 0x7a3b52, 0x5d7f8c, 0x8a5a34, 0xb0a13a];
        const UNTEN: [u32; 6] = [0x7d6a54, 0x8b8270, 0x5e4c3a, 0x6f6a5e, 0x9b8560, 0x4f5a55];
        let name = self.stuecke(m, t).swap_remove(0);
        if let Some(h) = t.herr.filter(|_| wehrkleid(t.kleid)) {
            return Some((name, [Vector3::from_array(HERRENFARBE[h as usize]), Vector3::new(0.7, 0.62, 0.55)]));
        }
        let meister = regeln::meister::kopf(m.gesicht).filter(|_| m.rolle == Rolle::Fremder);
        if m.rolle != Rolle::Dorf && meister.is_none() {
            return None;
        }
        let alt = self.buch.farben.get(&name)?;
        if let Some(i) = meister {
            // The guild asks for black. None of the three has ever been back to be told off.
            let [a, b]: [[f32; 3]; 2] = [[[0.46, 0.055, 0.03], [0.05, 0.12, 0.1]], [[0.5, 0.1, 0.13], [0.09, 0.16, 0.36]], [[0.06, 0.24, 0.25], [0.5, 0.29, 0.05]]][i];
            return Some((
                name,
                [a, b].into_iter().zip(alt).map(|(neu, alt)| Vector3::from_array([0, 1, 2].map(|k| neu[k] / alt[k].max(0.004)))).collect::<Vec<_>>().try_into().ok()?,
            ));
        }
        if t.kleid == "hemd" {
            return Some((name, alt.map(|a| Vector3::from_array(a.map(|x| 0.72 / x.max(0.004))))));
        }
        let wuerfel = |k: u32| (m.id.wrapping_mul(2654435761) ^ k.wrapping_mul(0x9e37_79b9)).wrapping_mul(0x85eb_ca6b) >> 16;
        let ton = |h: u32| [16, 8, 0].map(|s| ((h >> s & 255) as f32 / 255.).powf(2.2));
        let hell = 0.92 + (wuerfel(3) % 100) as f32 * 0.0022;
        let zu = |neu: [f32; 3], alt: [f32; 3]| Vector3::from_array([0, 1, 2].map(|i| neu[i] / alt[i].max(0.004) * hell));
        let eigen = name.trim_start_matches(char::is_alphabetic).chars().all(|c| c.is_ascii_digit());
        Some((
            name,
            if eigen {
                // Every third one wears what the portrait shows.
                let oben = OBEN.get(wuerfel(1) as usize % (OBEN.len() * 3 / 2)).map_or(alt[0], |f| ton(*f));
                [zu(oben, alt[0]), zu(ton(UNTEN[wuerfel(2) as usize % UNTEN.len()]), alt[1])]
            } else {
                // Fresh from the vat, faded by the sun, dark with work or washed with walnut; the breeches are one's own.
                let bad = [[1., 1., 1.], [1.12, 1.04, 0.9], [0.62, 0.64, 0.7], [1.05, 0.8, 0.56]][(m.id % 4) as usize];
                let bad = if wehrkleid(t.kleid) { [1.; 3] } else { bad };
                let w = (wuerfel(1) % 100) as f32 * 0.003 - 0.15;
                let unten = if wehrkleid(t.kleid) || alt[0] == alt[1] { Vector3::from_array(bad) * hell } else { zu(ton(UNTEN[wuerfel(2) as usize % UNTEN.len()]), alt[1]) };
                [Vector3::new((1. + w) * bad[0], bad[1], (1. - w) * bad[2]) * hell, unten]
            },
        ))
    }
    /// Puts the clothes on, over the same bones, so that no movement starts anew.
    fn anziehen(&self, m: &Mensch, t: &Tracht, gestell: &mut Gd<Skeleton3D>) -> Stufen {
        let mut stufen = Stufen::default();
        getragen(gestell).into_iter().for_each(|x| x.free());
        (0..WEITEN.len()).for_each(|l| self.lage_an(m, t, gestell, l, &mut stufen));
        guerte(m, t, gestell);
        stufen
    }
    /// All pieces for one distance, not to be seen yet.
    fn lage_an(&self, m: &Mensch, t: &Tracht, gestell: &mut Gd<Skeleton3D>, l: usize, stufen: &mut Stufen) {
        let faerbung = self.faerbung(m, t);
        let wurf = [Wurf::OFF, Wurf::ON, Wurf::ON, Wurf::SHADOWS_ONLY][l];
        let (von, bis) = WEITEN[l];
        let stuecke = self.stuecke(m, t);
        let kopf = |name: &str| ["_k", "_b", "_h", "_c", "_o"].iter().any(|k| name.contains(k));
        // The faded cloth of a poor household must not fade the face, so there the body stays on its own.
        let fest = if t.arm { 1 } else { 0 };
        let eins = Some(&stuecke[fest..]).filter(|s| matches!(l, 1 | 3) && s.len() > 1).and_then(|s| {
            let g = s.iter().enumerate().find_map(|(i, n)| gugel(m, n).map(|(alt, neu)| (i, alt, neu)));
            self.naht.eins(s, g)
        });
        for (i, name) in stuecke.iter().enumerate() {
            let Some((mesh, haut)) = self.schrank.get(&format!("{name}_{}", if l == 3 { 1 } else { l })) else { continue };
            let genaeht = eins.is_some() && i >= fest;
            let mesh = match &eins {
                Some(_) if i > fest => continue,
                Some(m) if i == fest => m,
                _ => mesh,
            };
            let mut x = MeshInstance3D::new_alloc();
            x.set_mesh(mesh);
            x.set_skin(haut);
            x.add_to_group("kleid");
            x.set_cast_shadows_setting(wurf);
            // Room for every posture. Else Godot measures each piece on the bones, in every picture.
            x.set_custom_aabb(HUELLE);
            if let Some(s) = &self.stoff {
                x.set_material_override(s);
            }
            // A hand's breadth of both, for each layer has its own middle, and no head goes missing between two.
            sicht(&x, von, bis + 0.3);
            x.set_visible(false);
            gestell.add_child(&x);
            x.set_skeleton_path("..");
            x.set_instance_shader_parameter("person", &((m.id % 97) as f32).to_variant());
            // No hand is painted where a face has its mouth or its scar.
            if genaeht || kopf(name) {
                x.add_to_group("kopf");
                x.set_instance_shader_parameter("narbe", &(t.narbe as u8 as f32).to_variant());
            }
            stufen.netze[l].push(x.clone());
            if i == 0 && t.arm {
                x.set_instance_shader_parameter("blass", &0.55f32.to_variant());
            }
            if let Some((alt, neu)) = gugel(m, name).filter(|_| !genaeht) {
                x.set_instance_shader_parameter("kopf_alt", &alt.to_variant());
                x.set_instance_shader_parameter("farbe_oben", &neu.to_variant());
            }
            if let Some((_, [oben, unten])) = faerbung.as_ref().filter(|f| f.0 == *name) {
                x.set_instance_shader_parameter("farbe_oben", &oben.to_variant());
                x.set_instance_shader_parameter("farbe_unten", &unten.to_variant());
            }
        }
    }
    fn figur(&mut self, m: &Mensch, tracht: &Tracht) -> Option<Figur> {
        let art = sorte(m);
        let k = self.vorlagen.get(art)?.duplicate_node();
        let spieler = k.find_children_ex("*").type_("AnimationPlayer").owned(false).done().iter_shared().next()?.cast::<AnimationPlayer>();
        let mut gestell = k.find_children_ex("*").type_("Skeleton3D").owned(false).done().iter_shared().next()?.cast::<Skeleton3D>();
        let stufen = self.anziehen(m, tracht, &mut gestell);
        let mut hand = BoneAttachment3D::new_alloc();
        gestell.add_child(&hand);
        let ding = MeshInstance3D::new_alloc();
        sicht(&ding, 0., 90.);
        hand.add_child(&ding);
        let mut hand2 = BoneAttachment3D::new_alloc();
        gestell.add_child(&hand2);
        let mut ding2 = MeshInstance3D::new_alloc();
        sicht(&ding2, 0., 60.);
        ding2.set_visible(false);
        hand2.add_child(&ding2);
        let mut fuesse = Standfuss::new_alloc();
        fuesse.bind_mut().beine(&gestell);
        gestell.add_child(&fuesse);
        self.wurzel.add_child(&k);
        let p = Vector3::new(m.ort[0], 0., m.ort[1]);
        Some(Figur {
            krempe: self.stuecke(m, tracht).iter().any(|n| KREMPEN.contains(&n.as_str())),
            knoten: k,
            spieler,
            gestell,
            stufen,
            hand,
            ding,
            hand2,
            ding2,
            ablegen: vec![],
            am_guertel: None,
            nebenzeit: 1.,
            kerbe: None,
            tanz: Vector3::ZERO,
            versatz: Default::default(),
            hinkt: 0.,
            liegt: false,
            dreh: 0.,
            schwenk: (Vector3::ZERO, 0.),
            karrenblick: f32::NAN,
            wechselzeit: 1.,
            blende: 0.,
            hoch: [0.; 2],
            dritte: None,
            laterne: None,
            gurtlampe: None,
            fackel: None,
            reif: None,
            flamme: None,
            rand: None,
            ballen: None,
            tracht: tracht.clone(),
            umziehen: 0.,
            stockt: 0.,
            neu: None,
            clip: String::new(),
            folge: (Haltung::Stehen, m.id),
            hub: 0.,
            haelt: String::new(),
            ruhe: None,
            vorher: p,
            jetzt: p,
            blick: [m.blick; 2],
            seit: 0.,
            sichtbar: true,
            dach: None,
            neigt: 0.,
            tempo: -1.,
            lage: None,
            steht: None,
            offen: 0.,
            frisch: true,
            fuesse,
            zeigt: false,
            nach: None,
            fahrt: 0.,
            erscheint: false,
            zum_stamm: Vector3::ZERO,
            drin: m.drin,
            gang: None,
        })
    }
    /// After a leap in time everybody stands where the rules have them, without the way there.
    pub fn nachholen(&mut self, welt: &Welt, haeuser: &Haeuser) {
        for m in &welt.leute {
            if let Some(f) = self.figuren.get_mut(&m.id) {
                (f.gang, f.drin) = (None, m.drin);
            }
        }
        (0..2).for_each(|_| self.schritt(welt, haeuser));
    }
    /// After each step of the rules: remember where everybody was.
    pub fn schritt(&mut self, welt: &Welt, haeuser: &Haeuser) {
        self.betten(welt, haeuser);
        // The rules think in squares of a metre and cut the corners of round things. Nobody's feet end up in the step of a well.
        let brunnen: Vec<_> = welt.bauten.iter().filter(|b| b.art == Art::Marktplatz && b.fertig()).map(|b| (b.ort, 1.87)).chain([(regeln::hof::PLATZ, 1.5)]).collect();
        for m in &welt.leute {
            if let Some(f) = self.figuren.get_mut(&m.id) {
                f.vorher = f.jetzt;
                let mut o = m.ort;
                if m.tot.is_none() && m.haltung != Haltung::Schoepfen {
                    for &(b, r) in &brunnen {
                        let d = regeln::abstand(o, b);
                        if d < r && d > 0.3 {
                            o = [0, 1].map(|i| b[i] + (o[i] - b[i]) / d * r);
                        }
                    }
                }
                f.jetzt = Vector3::new(o[0], hoehe(welt, haeuser, m), o[1]);
                // In a crowd the way out changes sides from step to step. Shoulders do not follow every twitch.
                let d = (m.blick - f.blick[1] + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                let traege = m.fuhre == Fuhre::Hand && m.gegner.is_none() && m.bahre.is_none() && m.tot.is_none() && d.abs() < 1.2;
                f.blick = [f.blick[1], if traege { f.blick[1] + d * 0.45 } else { m.blick }];
                f.hoch = [f.hoch[1], m.bahre.as_ref().map_or(0., |b| b.hub)];
                // Out of the door: nobody saw where they were before.
                if (f.jetzt - f.vorher).length_squared() > 4. || !f.sichtbar {
                    f.vorher = f.jetzt;
                }
            }
        }
    }
    /// Hidden behind a house one still sees the rim of the one who is chosen, and of both sides while the horn blows.
    pub fn umreisse(&mut self, welt: &Welt, gewaehlt: Option<u32>) {
        let horn = welt.alarm();
        for m in &welt.leute {
            let Some(f) = self.figuren.get_mut(&m.id) else { continue };
            let soll = match m.rolle {
                _ if gewaehlt == Some(m.id) => Some(Rand::Gewaehlt),
                _ if !horn || m.tot.is_some() || m.drin.is_some() => None,
                Rolle::Raeuber(_) if !welt.ist_dieb(m) => Some(Rand::Feind),
                _ if welt.ist_wache(m) => Some(Rand::Unser),
                _ => None,
            };
            // New clothes need it anew.
            if match (&f.rand, soll) {
                (None, None) => true,
                (Some((r, t)), Some(s)) => *r == s && *t == f.tracht,
                _ => false,
            } {
                continue;
            }
            let stoff = soll.and_then(|r| self.raender[r as usize].as_ref());
            let mut netze = getragen(&f.gestell);
            netze.extend([&f.ding, &f.ding2].map(|d| d.clone().upcast::<Node>()));
            for k in netze {
                if let Ok(mut k) = k.try_cast::<MeshInstance3D>() {
                    k.set_material_overlay(stoff);
                }
            }
            f.rand = soll.map(|r| (r, f.tracht.clone()));
        }
    }
    /// How far somebody is with tipping up a cart, 0 to 1.
    pub fn kippt(&self, id: u32) -> Option<f32> {
        let f = self.figuren.get(&id).filter(|f| f.clip.ends_with("_kippen"))?;
        Some((f.seit / self.buch.clips.get(&f.clip)?.dauer).min(1.))
    }
    /// Houses whose door is open just now.
    pub fn tueren(&self, welt: &Welt) -> std::collections::HashSet<(u32, u8)> {
        let mut auf = crate::tuer::offene(self.figuren.values().filter_map(|f| f.gang.as_ref()));
        // A stretcher needs it open until the last hand is through.
        auf.extend(welt.tragen.iter().filter(|t| t.da).filter_map(|t| (regeln::abstand(t.ort, welt.bau(t.haus)?.tuer()) < regeln::trage::HOLM + 0.5).then_some((t.haus, 0))));
        auf
    }
    /// Which places of a house are empty, because their tool is in use or on its way.
    pub fn genommen(&self, bau: u32) -> Vec<Transform3D> {
        let f = self.figuren.values();
        f.flat_map(|f| f.ruhe.iter().chain(f.ablegen.iter().filter_map(|a| a.ruhe.as_ref()))).filter(|r| r.bau == bau).map(|r| r.lage).collect()
    }
    /// Turns the heads of those near enough to be seen doing it.
    pub fn schauen(&mut self, welt: &Welt, auge: Vector3, dt: f32) {
        let _p = landschaft::profil::teil("Blicke");
        self.blicke.zeige(welt, &self.figuren, auge, dt);
    }
    pub fn zeige(&mut self, welt: &Welt, haeuser: &Haeuser, anteil: f32, nacht: f32, tempo: f32, dt: f32, blut: bool, feld: &Blickfeld) {
        self.schlaege.clear();
        self.rammtakt = if welt.leute.iter().any(|m| m.haltung == Haltung::Ramme) { (self.rammtakt + dt * tempo) % crate::wehr::TAKT } else { 0. };
        self.betten_zeigen(welt, anteil, blut);
        let horn = welt.alarm();
        self.alarm = (self.alarm + if horn { dt } else { -dt } * 2.5).clamp(0., 1.);
        let leer = Clip::default();
        // Two who hold hands step in time.
        for k in welt.leute.iter().filter(|k| k.gefasst && k.tempo > 0.) {
            let Some(g) = k.hand.and_then(|g| self.figuren.get(&g)).filter(|g| g.clip.ends_with("kind_an_hand")) else { continue };
            let t = g.spieler.get_current_animation_position() + g.offen as f64;
            if let Some(f) = self.figuren.get_mut(&k.id).filter(|f| f.clip.ends_with("kind_an_hand")) {
                if (f.spieler.get_current_animation_position() + f.offen as f64 - t).abs() > 0.05 {
                    f.spieler.seek(t);
                    (f.offen, f.frisch) = (0., true);
                }
            }
        }
        let da: std::collections::HashSet<u32> = welt.leute.iter().map(|m| m.id).collect();
        self.figuren.retain(|id, f| {
            let bleibt = da.contains(id);
            if !bleibt {
                f.knoten.queue_free();
            }
            bleibt
        });
        let mut handel = HashMap::new();
        for k in welt.leute.iter().filter(|k| k.haltung == Haltung::Kaufen && k.drin.is_none()) {
            let schaut = |a: &Mensch, b: &Mensch| (b.ort[0] - a.ort[0]) * a.blick.sin() + (b.ort[1] - a.ort[1]) * a.blick.cos() > 1.12;
            if let Some(v) = welt.leute.iter().find(|v| {
                v.haltung == Haltung::Verkaufen && v.drin.is_none() && !handel.contains_key(&v.id) && regeln::abstand(k.ort, v.ort) < 1.62 && schaut(k, v) && schaut(v, k)
            }) {
                let zeit = k.seit.min(v.seit);
                let ware = match k.plan.front() {
                    Some(Tun::Tu(Haltung::Kaufen, _, Wirkung::Nimm(_, w, _))) => Some(*w),
                    _ => None,
                };
                handel.insert(v.id, (zeit, ware));
                handel.insert(k.id, (zeit, ware));
            }
        }
        let auge = self.wurzel.get_viewport().and_then(|v| v.get_camera_3d()).map_or(Vector3::ZERO, |k| k.get_global_position());
        for ort in self.liegendes.zeige(dt * tempo) {
            self.schlaege.push(Schlag { was: "klirrt", ort, blick: 0. });
        }
        let paare = tanzpaare(welt);
        self.fackeln.waehle(welt, nacht > 0.02, dt * tempo);
        self.feuer.clear();
        self.duelle(welt, anteil, dt * tempo);
        let traeger = welt.lasttraeger();
        // What the stories put into hands and on heads.
        let huete: Vec<u32> = welt.requisiten.iter().filter_map(|r| if let Bei::Kopf(id) = r.bei { Some(id) } else { None }).collect();
        let lasten: HashMap<u32, (Zutat, Trage)> =
            welt.requisiten.iter().filter_map(|r| if let Bei::Hand(id) = r.bei { Some((id, (r.was, trage(r.was)))) } else { None }).collect();
        let schlaefer = welt.vorfall.iter().filter(|v| v.was == Sache::Schlafwandler).map(|v| v.mensch);
        let im_hemd: Vec<u32> = schlaefer.chain(welt.szene.iter().filter(|s| s.nr == 12).map(|s| s.mensch)).collect();
        self.traegt = [None; 3];
        // On the first day of winter the whole village wants its cape: one after the other.
        let mut umgezogen = false;
        let sitzen: Vec<_> = welt.leute.iter().filter(|m| m.haltung == Haltung::Sitzen && m.drin.is_none()).map(|m| (m.id, m.ort)).collect();
        for m in &welt.leute {
            landschaft::atem::atme();
            let ersatz = self.figuren.get_mut(&m.id).and_then(|f| f.schwelle(m, haeuser, anteil, dt * tempo, feld));
            let m = ersatz.as_ref().unwrap_or(m);
            let beladen = handlast(m).map(|w| Mensch { traegt: Some((w, 1)), ..m.clone() });
            let m = beladen.as_ref().unwrap_or(m);
            let kleid = match m.rolle {
                // Out of bed as they are.
                Rolle::Dorf if im_hemd.contains(&m.id) => "hemd",
                // Whoever is sent by a lord wears his colours.
                _ if welt.herr_von(m).is_some() => herrenkleid(welt, m),
                Rolle::Raeuber(_) if welt.ist_dieb(m) => "dieb",
                Rolle::Raeuber(_) => RAEUBERKLEID[m.id as usize % 5],
                Rolle::Haendler(_) => [("Salz", "salz"), ("Tuch", "tuch"), ("Korn", "korn")].into_iter().find(|n| m.name.starts_with(n.0)).map_or("kraemer", |n| n.1),
                Rolle::Fremder => match m.gesicht {
                    40..=46 => "spielmann",
                    47..=53 => "bader",
                    54..=60 => "soldat",
                    61..=67 => "pilger",
                    68..=74 => "gauner",
                    regeln::kirche::MEISTERKOPF => "zimmermann",
                    regeln::bulle::KOPF => "fuhrmann",
                    k if regeln::meister::kopf(k).is_some() => "zimmermann",
                    regeln::beistand::MUHME.. => "",
                    _ => "bote",
                },
                Rolle::Dorf if m.bahre.as_ref().is_some_and(|b| b.wache) => "wache",
                Rolle::Dorf if welt.geruestet(m) => "ruestung",
                Rolle::Dorf if m.wer == Wer::Kind => "",
                Rolle::Dorf => match m.arbeit.and_then(|a| welt.bau(a)).map(|b| b.art) {
                    Some(Art::Wachturm) => "wache",
                    Some(Art::Schmiede) => "schmied",
                    Some(Art::Backstube) => "baecker",
                    Some(Art::Muehle) => "mueller",
                    Some(Art::Holzfaeller) => "holzfaeller",
                    Some(Art::Saege) => "saeger",
                    Some(Art::Fischer | Art::Uferhaus) => "fischer",
                    Some(Art::Bauernhof | Art::Acker) => "bauer",
                    Some(Art::Steinbruch) => "steinhauer",
                    Some(Art::Berghuette | Art::Stollen) => "schuerfer",
                    Some(Art::Braukeller) => "brauer",
                    Some(Art::Taverne | Art::Gaestehaus) => "wirt",
                    Some(Art::Weide) => "schaefer",
                    Some(Art::Forsthuette | Art::Foerster) => "foerster",
                    Some(Art::Karrenschuppen | Art::Ochsenstall) => "fuhrmann",
                    Some(Art::Salzerei) => "sieder",
                    Some(Art::Handwerkerhaus) => "zimmermann",
                    _ => "",
                },
            };
            let winter = welt.es_gibt(regeln::natur::Natur::Winterkleid);
            let arm = m.rolle == Rolle::Dorf && welt.haushalte.iter().any(|h| h.id == m.haushalt && h.tuch <= 0.);
            let rang = m.geuebt >= regeln::truppe::GEUEBT && wehrkleid(kleid);
            let hemd = kleid == "hemd";
            // Taken from its hook indoors, hung up again indoors. Two in three own one that is worth it.
            let regen = match self.figuren.get(&m.id) {
                Some(f) if m.drin.is_none() => f.tracht.regen,
                _ => welt.regnet() && m.id % 3 != 0 && !hemd && m.rolle == Rolle::Dorf && !wehrkleid(kleid),
            };
            let tracht = Tracht {
                wer: m.wer,
                kind: if welt.traegt_kind(m) { 1 + (m.haushalt % 4) as u8 } else { 0 },
                herr: welt.herr_von(m),
                kleid,
                regen: regen && !winter,
                winter: winter && !hemd,
                arm,
                barhaupt: hemd || huete.contains(&m.id),
                buendel: if m.buendel { 1 + (m.id % 3) as u8 } else { 0 },
                rang,
                narbe: m.siege > 0,
                verband: m.wund > 0,
            };
            // Nobody changes clothes in the open if a door is near.
            if let Some(f) = self.figuren.get_mut(&m.id).filter(|f| f.tracht != tracht) {
                f.umziehen += dt;
                let feind = matches!(m.rolle, Rolle::Raeuber(_));
                // Bandits come as they are, and nobody arrives without his bundle.
                let sofort = feind || f.tracht.wer != m.wer || m.buendel && f.tracht.buendel == 0 || tracht.barhaupt && !f.tracht.barhaupt;
                let mitten = f.neu.is_some();
                if (m.drin.is_some() || f.umziehen > 150. || mitten) && !umgezogen && !landschaft::profil::genug() || sofort {
                    umgezogen = true;
                    // The lantern belongs to the figure itself.
                    if wehrkleid(f.tracht.kleid) != wehrkleid(kleid) || f.tracht.wer != m.wer {
                        self.figuren.remove(&m.id).unwrap().knoten.queue_free();
                    } else {
                        let mut gestell = f.gestell.clone();
                        let neu = f.neu.take();
                        // One distance in every picture beside the old clothes, and with the last one they are changed.
                        let mut neu = match neu.filter(|n| n.tracht == tracht) {
                            Some(n) => n,
                            None => {
                                let alt: Vec<_> = f.stufen.netze.iter().flatten().map(|x| x.instance_id()).collect();
                                let guertel = |x: &Gd<Node>| x.is_class("BoneAttachment3D");
                                let (alt, halb): (Vec<_>, Vec<_>) = getragen(&gestell).into_iter().partition(|x| guertel(x) || alt.contains(&x.instance_id()));
                                halb.into_iter().for_each(|x| x.free());
                                Umkleide { tracht: tracht.clone(), stufen: Stufen::default(), lage: 0, alt }
                            }
                        };
                        loop {
                            let _p = landschaft::profil::teil("Leute Umkleide");
                            self.lage_an(m, &tracht, &mut gestell, neu.lage, &mut neu.stufen);
                            neu.lage += 1;
                            if !sofort || neu.lage == WEITEN.len() {
                                break;
                            }
                        }
                        let f = self.figuren.get_mut(&m.id).unwrap();
                        if neu.lage < WEITEN.len() {
                            f.neu = Some(neu);
                        } else {
                            neu.alt.into_iter().for_each(|x| x.free());
                            guerte(m, &tracht, &mut gestell);
                            f.umziehen = 0.;
                            f.tracht = tracht.clone();
                            f.stufen = neu.stufen;
                        }
                    }
                }
            }
            if !self.figuren.contains_key(&m.id) {
                let Some(mut f) = self.figur(m, &tracht) else { continue };
                f.jetzt.y = hoehe(welt, haeuser, m);
                f.vorher = f.jetzt;
                self.figuren.insert(m.id, f);
            }
            let f = self.figuren.get_mut(&m.id).unwrap();
            let blende = if blut { 0. } else { ((m.tot.unwrap_or(0.) - 25.) / 1.5).clamp(0., 1.) };
            if blende != f.blende {
                f.blende = blende;
                for x in f.knoten.find_children_ex("*").type_("MeshInstance3D").owned(false).done().iter_shared() {
                    x.cast::<MeshInstance3D>().set_transparency(blende);
                }
            }
            let sichtbar = m.drin.is_none() && blende < 1. && !welt.verborgen(m);
            if sichtbar != f.sichtbar {
                f.sichtbar = sichtbar;
                if !sichtbar && let Some((_, mut a)) = f.am_guertel.take() {
                    a.queue_free();
                }
                f.knoten.set_visible(sichtbar);
                f.frisch = true;
                if sichtbar && !f.clip.is_empty() {
                    f.spieler.play();
                } else {
                    f.spieler.pause();
                }
            }
            if !sichtbar {
                continue;
            }
            let mut p = f.vorher.lerp(f.jetzt, anteil);
            if let Some(g) = &f.gang {
                p = g.ort;
            }
            if m.wer == Wer::Kind {
                let ziel = if matches!(m.haltung, Haltung::Hinsetzen | Haltung::Sitzen) { 0.18 } else { 0. };
                f.hub += (ziel - f.hub).clamp(-0.14 * dt * tempo, 0.14 * dt * tempo);
                p.y += f.hub;
            }
            let d = (f.blick[1] - f.blick[0] + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            let mut blick = f.blick[0] + d * anteil;
            if let Some(g) = &f.gang {
                blick = g.blick;
            }
            let paarplatz = paare.get(&m.id).filter(|_| f.gang.is_none());
            if paarplatz.is_some() || f.tanz != Vector3::ZERO || f.dreh != 0. {
                let (versatz, winkel) = paarplatz.map_or((Vector3::ZERO, 0.), |t| (t.ort, t.blick - blick));
                let schritt = dt * tempo;
                f.tanz = f.tanz.move_toward(versatz, schritt * 0.37);
                let bogen = |a: f32| (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                f.dreh = bogen(f.dreh + bogen(winkel - f.dreh).clamp(-5.3 * schritt, 5.3 * schritt));
                if f.dreh.abs() < 0.0001 {
                    f.dreh = 0.;
                }
                p += f.tanz;
                blick += f.dreh;
            }
            if f.versatz.ort != Vector3::ZERO || f.versatz.dreh != 0. {
                let v = f.versatz.ort;
                // Whoever is pushed onto the steps of a house fights on them, not in them.
                let o = [m.ort[0] + v.x, m.ort[1] + v.z];
                let hinauf = if m.hoch > 0. || v == Vector3::ZERO {
                    0.
                } else {
                    match crate::tuer::stufe(welt, haeuser, o) {
                        Some(y) => y.max(welt.boden_hoehe(o)) - p.y,
                        None if crate::tuer::stufe(welt, haeuser, m.ort).is_some() => welt.boden_hoehe(o) - p.y,
                        None => duell::stufe(welt, m.ort, v),
                    }
                };
                p += v + Vector3::UP * hinauf;
                blick += f.versatz.dreh;
            }
            if m.fuhre == Fuhre::Karre || f.schwenk != (Vector3::ZERO, 0.) {
                let bogen = |a: f32| (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                let (ort, dreh) = if m.fuhre == Fuhre::Karre { schwenk(m, p, blick) } else { (Vector3::ZERO, 0.) };
                let schritt = dt * tempo;
                let alt = blick + f.schwenk.1;
                // What the rules turn at once the barrow has not turned yet.
                let ruck = if f.karrenblick.is_finite() { bogen(f.karrenblick - alt).clamp(-0.6, 0.6) } else { 0. };
                let jetzt = f.schwenk.1 + ruck;
                f.schwenk = (f.schwenk.0.move_toward(ort, schritt * 1.5), jetzt + bogen(dreh - jetzt).clamp(-1.9 * schritt, 1.9 * schritt));
                p += f.schwenk.0;
                p.y += welt.boden_hoehe([p.x, p.z]) - welt.boden_hoehe([p.x - f.schwenk.0.x, p.z - f.schwenk.0.z]);
                blick += f.schwenk.1;
                f.karrenblick = blick;
            } else {
                f.karrenblick = f32::NAN;
            }
            if let Some(&(mitte, dick)) = self.staemme.get(&m.id) {
                let soll = Vector3::new(mitte.x, p.y, mitte.z) - Vector3::new(blick.sin(), 0., blick.cos()) * regeln::Baum::hiebweite(dick) - p;
                f.zum_stamm = f.zum_stamm.move_toward(soll.limit_length(Some(0.6)), dt * tempo * 0.55);
            } else if f.zum_stamm != Vector3::ZERO {
                f.zum_stamm = f.zum_stamm.move_toward(Vector3::ZERO, dt * tempo * 0.55);
            }
            p += f.zum_stamm;
            let eigen = m.fuhre == Fuhre::Hand
                && m.gegner.is_none()
                && m.tot.is_none()
                && m.bahre.is_none()
                && m.hoch <= 0.
                && paarplatz.is_none()
                && f.versatz.ort == Vector3::ZERO
                && !Welt::oben(m)
                && !matches!(m.plan.front(), Some(Tun::Steig(..)));
            f.folge_nach(
                &mut p,
                &mut blick,
                if !eigen {
                    0.025
                } else if f.gang.is_some() {
                    0.06
                } else {
                    TRAEGE
                },
                m.tot.is_some(),
                dt * tempo,
            );
            let mut liegt = 0.;
            if m.tot.is_some() {
                liegt = gefecht::lage(f, m, welt, haeuser, blut, anteil, &mut p, &mut blick);
            }
            let wand = matches!(m.plan.front(), Some(Tun::Steig(..)));
            let oben = if Welt::oben(m) && m.hoch <= 0. && !wand { klettern(f, m, welt, haeuser, dt * tempo) } else { Oben::Nein };
            if let (Some(g), true) = (&f.dach, oben != Oben::Nein) {
                (p, blick) = (g.ort, g.blick);
            } else {
                f.dach = None;
                f.neigt = match m.plan.front() {
                    // The ladder on a wall leans less than the one on a roof.
                    Some(Tun::Steig(z, auf)) => {
                        let d = regeln::abstand(*z, m.ort);
                        let ziel = if *auf { welt.gang_y(*z) } else { welt.land.y(*z) };
                        if d > 0.15 { 72f32.to_radians() - (ziel - p.y).abs().atan2(d) } else { f.neigt }
                    }
                    _ => liegt,
                };
            }
            let neigt = f.neigt;
            f.lage = Some((p, blick, neigt));
            let laedt = traeger.iter().position(|t| *t == Some(m.id)).filter(|_| m.gegner.is_none() && matches!(m.haltung, Haltung::Gehen | Haltung::Rennen | Haltung::Stehen));
            // A lantern reaches further than the one who carries it.
            let zeigt = f.frisch || laedt.is_some() || feld.sieht(p, if f.laterne.is_some() || f.gurtlampe.is_some() { 9. } else { 2. }, 260.) || feld.reihum(m.id);
            f.zeigt = zeigt;
            let regt = zeigt && (f.frisch || laedt.is_some() || feld.regt(m.id, p, 1.7));
            if zeigt {
                f.stufen.stelle(p.distance_to(feld.auge));
            }
            // Over the bandaged leg the body sinks to that side, and the step is over quickly.
            let lahm = m.wund > 0 && m.haltung == Haltung::Gehen && m.fuhre == Fuhre::Hand;
            if lahm || f.hinkt != 0. {
                let (links, rechts) = {
                    let b = f.fuesse.bind();
                    (b.zehen[0], b.zehen[1])
                };
                let soll = if lahm { ((rechts.y - links.y) / 0.07).clamp(-1., 1.) } else { 0. };
                f.hinkt += (soll - f.hinkt) * (1. - (-11. * dt * tempo).exp());
                if !lahm && f.hinkt.abs() < 0.01 {
                    f.hinkt = 0.;
                }
            }
            if zeigt && (f.steht != f.lage || f.hinkt != 0.) {
                f.steht = f.lage;
                let sinkt = f.hinkt.max(0.);
                let dreh = Basis::from_axis_angle(Vector3::UP, blick) * Basis::from_axis_angle(Vector3::RIGHT, neigt) * Basis::from_axis_angle(Vector3::BACK, -0.085 * sinkt);
                f.knoten.set_transform(Transform3D::new(dreh, p));
            }
            let art = sorte(m);
            if f.folge.0 != m.haltung {
                f.folge = (m.haltung, f.folge.1 + 1);
            }
            let wacht = match welt.ist_wache(m) {
                true if m.fuhre == Fuhre::Hand && m.traegt.is_none() && welt.schuetze(m) => Wacht::Bogen,
                true if m.fuhre == Fuhre::Hand && m.traegt.is_none() => Wacht::Spiess,
                _ => Wacht::Keine,
            };
            let bank = if m.haltung != Haltung::Sitzen || m.wer == regeln::Wer::Kind {
                Bank::Still
            } else if (welt.stunde() / 0.1) as u32 / 2 % 2 == m.id % 2 && sitzen.iter().any(|s| s.0 != m.id && regeln::abstand(s.1, m.ort) < 1.5) {
                Bank::Redet
            } else if welt.stunde() > 17. && m.id % 3 != 0 {
                Bank::Trinkt
            } else {
                Bank::Still
            };
            // By day the watch leaves the lantern at home. Whoever searches at night takes one.
            let sucht = welt.vorfall.as_ref().is_some_and(|v| {
                v.was == regeln::vorfall::Sache::Nachtsuche && (v.mensch == m.id || matches!(m.plan.iter().last(), Some(Tun::Tu(_, _, Wirkung::Tat(i))) if *i == v.id))
            });
            let sucht = sucht || welt.szene.as_ref().is_some_and(|s| s.nr == regeln::szene::LATERNE && s.mensch == m.id);
            let licht = nacht > 0.02 && (wacht != Wacht::Keine || sucht);
            let paar = m.haltung == Haltung::Umarmen
                && m.wer != Wer::Kind
                && !welt.leute.iter().any(|x| x.wer == Wer::Kind && x.haltung == Haltung::Umarmen && regeln::abstand(x.ort, m.ort) < 0.8)
                || m.gefasst
                || m.hand.and_then(|k| welt.wer(k)).is_some_and(|k| k.gefasst);
            let werk = match m.plan.front() {
                Some(Tun::Tu(_, _, Wirkung::Rezept(id) | Wirkung::Bauen(id) | Wirkung::Werkt(id))) => welt.bau(*id).map(|b| b.art),
                _ => None,
            };
            // Held up on the way or turning on the spot one stands, and does not march.
            let laeuft = matches!(m.haltung, Haltung::Gehen | Haltung::Rennen);
            // In the wheel he walks and stays where he is.
            let tritt = im_rad(m, welt);
            f.stockt = if tritt.is_some_and(|t| t > 0.) {
                0.
            } else if laeuft && m.fuhre == Fuhre::Hand && m.tempo < 0.05 && !m.gefasst {
                f.stockt + dt * tempo
            } else {
                0.
            };
            let halt = f.stockt > 0.12 || tritt == Some(0.);
            let (mut clip, mut haelt) = bewegung(
                m,
                if halt { Haltung::Stehen } else { m.haltung },
                art,
                &self.buch,
                f.folge.1,
                wacht,
                paar,
                welt.ist_dieb(m),
                oben,
                bank,
                licht,
                werk,
                welt.not_daheim(m) >= 1.,
                f.krempe,
                welt.am_strick(m.id),
            );
            if haelt == "kohle" && beladen.is_some() {
                haelt = if bewirtet(m) { "tablett" } else { "erzkorb" };
            }
            // Without a spear from the rack one takes what stands in the barn, and the lid of a barrel.
            let bauernwehr = wacht == Wacht::Spiess && !welt.bewaffnet(m);
            if bauernwehr && haelt == "spiess" {
                haelt = "mistgabel";
            }
            // What a guard has in hand stays there while he talks, waves and points.
            if wacht != Wacht::Keine && m.gegner.is_none() && clip.starts_with(art) {
                let mit = format!("{art}_{}{}", if wacht == Wacht::Spiess { "spiess" } else { "bogen" }, &clip[art.len()..]);
                if let Some(c) = self.buch.clips.get(&mit) {
                    haelt = if c.geraet != "spiess" {
                        ""
                    } else if bauernwehr {
                        "mistgabel"
                    } else {
                        "spiess"
                    };
                    clip = mit;
                }
            }
            // Out to rob, nobody walks about with empty hands.
            let traegt_licht = self.fackeln.hat(m.id);
            if m.gegner.is_none() && m.traegt.is_none() && m.fuhre == Fuhre::Hand && laedt.is_none() && art != "kind" && crate::raubzeug::unterwegs(welt, m) {
                let waffe = crate::raubzeug::traegt_waffe(m);
                let spiess = waffe == "spiess";
                let stamm = match clip[art.len() + 1..].trim_end_matches("_2") {
                    "gehen" | "gehen_matt" => "gehen",
                    "rennen" => "rennen",
                    "stehen" | "stehen_matt" => "stehen",
                    x @ ("rufen" | "lachen" | "zeigen" | "reden" | "suchen") => x,
                    _ => "",
                };
                let name = match (stamm, spiess, traegt_licht.is_some()) {
                    ("", ..) => None,
                    ("suchen", _, true) => Some("fackel_suchen".to_string()),
                    ("suchen", ..) => None,
                    (x @ ("gehen" | "rennen" | "stehen"), true, true) => Some(format!("fackelspiess_{x}")),
                    (x @ ("gehen" | "rennen" | "stehen"), false, true) => Some(format!("fackel_{x}")),
                    ("stehen", ..) => Some("kampf_stehen".into()),
                    (x @ ("gehen" | "rennen"), true, _) => Some(format!("raubspiess_{x}")),
                    (x, true, _) => Some(format!("spiess_{x}")),
                    (x, ..) => Some(format!("raub_{x}")),
                };
                if let Some(x) = name.map(|n| format!("{art}_{n}")).filter(|x| self.buch.clips.contains_key(x)) {
                    clip = x;
                    haelt = waffe;
                }
            }
            if let Some((was, art_)) = lasten.get(&m.id) {
                let stamm = match (art_, m.haltung) {
                    (Trage::Hand, _) => None,
                    (Trage::Arme, Haltung::Gehen | Haltung::Rennen) => Some("gehen_arme"),
                    (_, Haltung::Gehen | Haltung::Rennen) => Some("gehen_bretter"),
                    (
                        Trage::Arme,
                        Haltung::Stehen | Haltung::Reden | Haltung::Zeigen | Haltung::Staunen | Haltung::Suchen | Haltung::Jubeln | Haltung::Winken | Haltung::Lachen,
                    ) => Some("halten"),
                    (_, Haltung::Stehen | Haltung::Reden | Haltung::Zeigen | Haltung::Staunen | Haltung::Suchen | Haltung::Jubeln | Haltung::Winken | Haltung::Lachen) => {
                        Some("halten_bretter")
                    }
                    _ => None,
                };
                if let Some(x) = stamm.map(|n| format!("{art}_{n}")).filter(|x| self.buch.clips.contains_key(x)) {
                    clip = x;
                }
                // It is in the hand already, or is what gets eaten.
                let selbst = matches!((was, haelt), (Zutat::Axt, "axt") | (Zutat::Hammer, "hammer"));
                if !selbst
                    && matches!(
                        m.haltung,
                        Haltung::Gehen
                            | Haltung::Rennen
                            | Haltung::Stehen
                            | Haltung::Reden
                            | Haltung::Zeigen
                            | Haltung::Staunen
                            | Haltung::Suchen
                            | Haltung::Heben
                            | Haltung::Ablegen
                            | Haltung::Essen
                    )
                {
                    haelt = "";
                }
            } else if matches!(m.haltung, Haltung::Heben | Haltung::Ablegen) && matches!(m.plan.front(), Some(Tun::Tu(_, _, Wirkung::Requisit(..)))) {
                haelt = "";
            }
            if laedt.is_some() {
                clip = format!("{art}_{}", if m.tempo > 0. { "gehen_schulter" } else { "halten_schulter" });
                haelt = "stamm";
            }
            // For the feast there are poles and garlands, and the tree comes up over the shoulders.
            if let Some(l) = m.festlast.or_else(|| crate::festplatz::gehoben(welt, m))
                && m.gegner.is_none()
            {
                let tut = match m.haltung {
                    Haltung::Gehen | Haltung::Rennen => "gehen",
                    Haltung::Stehen => "halten",
                    Haltung::Heben => "heben",
                    Haltung::Ablegen => "ablegen",
                    _ => "",
                };
                if !tut.is_empty() {
                    let wie = crate::festplatz::trageweise(l);
                    clip = if wie == "arme" { format!("{art}_{}", if tut == "gehen" { "gehen_arme" } else { tut }) } else { format!("{art}_{tut}_{wie}") };
                    haelt = if l == regeln::festbau::Festlast::Banner { crate::festplatz::banner(welt, m) } else { crate::festplatz::lastbild(l) };
                }
            }
            if let Some(h) = welt.stammhoehe(m) {
                // Low it lies in the arms, then on the shoulder, at last both hands push.
                let wie = match h {
                    h if h < 1.2 => ["halten", "halten"],
                    h if h < 2.2 => ["halten_schulter", "gehen_schulter"],
                    _ => ["klopfen", "schieben"],
                };
                clip = format!("{art}_{}", wie[(m.tempo > 0.05) as usize]);
                haelt = "";
            }
            // Only a find on the ground makes anybody bend down; the castle or a passer-by is looked up at.
            let fund = |v: &regeln::vorfall::Vorfall| matches!(v.was, regeln::vorfall::Sache::Fund | regeln::vorfall::Sache::Nachtsuche) && regeln::abstand(v.ort, m.ort) < 4.;
            if m.haltung == Haltung::Staunen && (m.wer == Wer::Kind || clip.ends_with("_staunen")) && !welt.vorfall.as_ref().is_some_and(fund) {
                clip = format!("{art}_bestaunen");
            }
            // It comes from the wagon behind: visible once the arms are up, not on the way there.
            if m.fuhre == Fuhre::Ochse && m.haltung == Haltung::Ablegen && m.seit < 0.3 {
                haelt = "";
            }
            if m.haltung == Haltung::Ramme && welt.rammseite(m) {
                clip = format!("{art}_rammen_2");
            }
            if let Some(t) = paarplatz {
                clip = format!("{art}_{}", t.clip);
            }
            // Out of doors there is no bench at hand: into the grass, or on one's feet where it is cold or the cart waits.
            if m.haltung == Haltung::Essen && m.drin.is_none() && !m.auf_bank() {
                let sitzt = m.fuhre == Fuhre::Hand && welt.jahreszeit() != 3 && m.id % 4 != 0 && !self.nass;
                clip = format!("{art}_essen_{}", if sitzt { "boden" } else { "stehen" });
            }
            if m.haltung == Haltung::Stehen && ["stehen", "stehen_2"].iter().any(|n| clip == format!("{art}_{n}")) && welt.fragt_am_tor(m) {
                clip = format!("{art}_warten");
            }
            if let Some(name) = gefecht::clip(m, blut, &self.buch, welt) {
                clip = name;
                if m.haltung != Haltung::Abwehr {
                    haelt = &self.buch.clips[&clip].geraet;
                }
            }
            if m.haltung == Haltung::Abwehr && f.versatz.weise == duell::Weise::Weicht {
                let name = format!("{art}_ausweichen");
                if self.buch.clips.contains_key(&name) {
                    clip = name;
                }
            }
            // The plan is one tick ahead of the hands: until the next action they finish this one.
            let zuletzt = f.haelt.clone();
            if matches!(m.haltung, Haltung::Ablegen | Haltung::Heben)
                && m.traegt.is_none()
                && !matches!(m.plan.front(), Some(Tun::Tu(h, ..)) if *h == m.haltung)
                && !matches!(m.plan.front(), Some(Tun::Tu(_, _, Wirkung::Bahre(_))))
                && ["_ablegen", "_heben", "_eimer_ab", "_eimer_auf"].iter().any(|x| f.clip.contains(x))
            {
                clip.clone_from(&f.clip);
                haelt = &zuletzt;
            }
            if m.tot.is_some() && am_gurt(&f.haelt) && f.ding.is_visible() && !f.clip.is_empty() {
                self.liegendes.faellt(welt, &mut self.wurzel, &f.ding, &f.haelt, blick);
                f.ding.hide();
                if f.ding2.is_visible() && self.buch.clips.get(&f.clip).and_then(|c| c.zusatz.as_ref()).is_some_and(|z| z.geraet == "schild" || z.geraet == "bogen") {
                    self.liegendes.faellt(welt, &mut self.wurzel, &f.ding2, "schild", blick);
                    f.ding2.hide();
                }
            }
            let clip_neu = clip != f.clip;
            let c = self.buch.clips.get(&clip).unwrap_or(&leer);
            if clip_neu {
                let alt = self.buch.clips.get(&f.clip).unwrap_or(&leer);
                if alt.zusatz.as_ref().map(|z| &z.geraet) != c.zusatz.as_ref().map(|z| &z.geraet)
                    || alt.dritter.as_ref().map(|z| &z.geraet) != c.dritter.as_ref().map(|z| &z.geraet)
                {
                    if let Some(z) = &alt.zusatz {
                        verstauen(&mut f.knoten, &mut f.ablegen, &f.ding2, am_gurt(&z.geraet));
                    }
                    if let Some((_, d)) = &f.dritte {
                        verstauen(&mut f.knoten, &mut f.ablegen, d, false);
                    }
                    f.nebenzeit = if f.clip.is_empty() { 1. } else { 0. };
                }
                if let Some(mut k) = f.kerbe.take() {
                    k.queue_free();
                }
                if let Some(c) = self.buch.clips.get(&clip) {
                    if f.spieler.has_animation(&clip) {
                        // Down to the ground and up again takes longer than a change of hands.
                        let boden = |c: &str| ["_nickerchen", "_weinen", "_liegen", "_essen_boden"].iter().any(|x| c.ends_with(x));
                        let weich = if f.clip.is_empty() || m.haltung == Haltung::Tot && m.seit > 1. {
                            0.
                        } else if boden(&clip) != boden(&f.clip) && m.haltung != Haltung::Aufschrecken {
                            0.85
                        } else {
                            0.28
                        };
                        f.spieler.play_ex().name(&clip).custom_blend(weich).done();
                        f.seit = 0.;
                        (f.offen, f.frisch) = (0., true);
                        if vom_bock(m, welt).is_some() && clip.ends_with("_heben_bretter") {
                            f.seit = BOCKZEIT;
                            f.spieler.seek(f.seit as f64);
                        }
                        if c.schleife && c.tempo <= 0. {
                            f.seit = if let Some(t) = paarplatz {
                                t.seit % c.dauer
                            } else if clip.ends_with("_formen") {
                                formt(m).unwrap_or(0.) % c.dauer
                            } else if m.haltung == Haltung::Dreschen {
                                // Two flails, one beat: the other one falls while this one rises.
                                ((welt.zeit % c.dauer as f64) as f32 + if welt.drischt_dagegen(m) { c.dauer / 2. } else { 0. }) % c.dauer
                            } else if matches!(m.haltung, Haltung::Faellen | Haltung::Scheren | Haltung::Ramme) || clip.ends_with("_entasten") {
                                m.seit % c.dauer
                            } else {
                                (m.id * 37 % 100) as f32 / 100. * c.dauer * 0.3
                            };
                            f.spieler.seek(f.seit as f64);
                        } else if c.schleife && m.haltung == Haltung::Gehen && m.id % 2 == 1 && laedt.is_none() {
                            // Two side by side do not march: every other one begins with the other foot.
                            f.seit = c.dauer * 0.5;
                            f.spieler.seek(f.seit as f64);
                        }
                    }
                }
                let strick = format!("strick_{}", m.id);
                if f.ding.is_in_group(&strick) {
                    f.ding.remove_from_group(&strick);
                }
                if clip.ends_with("_fuehren") || welt.am_strick(m.id) {
                    f.ding.add_to_group(&format!("strick_{}", m.id));
                }
                // Lips move only while there is something to say.
                let redet =
                    ["_reden", "_reden_2", "_sitzen_reden", "_rufen", "_verkaufen", "_kaufen", "_lachen", "_jubeln", "_musizieren", "_singen"].iter().any(|x| clip.ends_with(x));
                for mut x in f.gestell.get_children().iter_shared().filter(|x| x.is_in_group("kopf")).filter_map(|x| x.try_cast::<MeshInstance3D>().ok()) {
                    x.set_instance_shader_parameter("spricht", &(redet as u8 as f32).to_variant());
                }
                f.clip = clip;
            }
            // The very same item changes hands at the contact frame.
            if m.haltung == Haltung::Verkaufen {
                if let Some(s) = welt.staende.iter().find(|s| s.da && s.wer == Some(m.id)) {
                    haelt = verkaufsware(s.ware);
                }
            }
            if let Some(&(zeit, ware)) = handel.get(&m.id) {
                let ziel = zeit.min(c.dauer - 0.01);
                if (f.seit - ziel).abs() > 0.12 {
                    f.spieler.seek(ziel as f64);
                    f.seit = ziel;
                    (f.offen, f.frisch) = (0., true);
                }
                if m.haltung == Haltung::Verkaufen || zeit >= 2.38 {
                    haelt = if (m.haltung == Haltung::Kaufen) == (zeit >= 2.38) { ware.map(verkaufsware).unwrap_or("apfel") } else { "" };
                }
            }
            // The feet keep pace with the ground.
            let lauf = if let Some(&(zeit, _)) = handel.get(&m.id) {
                if zeit >= c.dauer - 0.01 { 0. } else { 1. }
            } else if paarplatz.is_some()
                || wand
                || matches!(m.haltung, Haltung::Ramme | Haltung::Umarmen | Haltung::Verbeugen | Haltung::Aufschrecken | Haltung::Staunen | Haltung::Giessen)
                || oben != Oben::Nein
            {
                1.
            } else if matches!(m.haltung, Haltung::Heben | Haltung::Ablegen) {
                match m.plan.front() {
                    Some(Tun::Tu(h, dauer, _)) if *h == m.haltung && *dauer > 0. => {
                        // From the shoulder it only goes down as far as the trestle.
                        let ganz = if m.haltung == Haltung::Ablegen && noch(m, Haltung::Saegen) > 0 { BOCKTIEF } else { c.dauer };
                        (ganz - if vom_bock(m, welt).is_some() { BOCKZEIT } else { 0. }) / dauer
                    }
                    _ => 1.,
                }
            } else if let Some(t) = tritt.filter(|_| c.tempo > 0.) {
                t / c.tempo
            } else if c.tempo > 0. && m.tempo > 0. {
                if eigen { f.fahrt / c.tempo } else { m.tempo / c.tempo }
            } else if m.gegner.is_some()
                || f.clip.ends_with("_entasten")
                || f.clip.ends_with("_formen")
                || matches!(
                    m.haltung,
                    Haltung::Einschiessen
                        | Haltung::Ausbacken
                        | Haltung::Aufnehmen
                        | Haltung::Abschieben
                        | Haltung::Gluehen
                        | Haltung::Abschrecken
                        | Haltung::Einmaischen
                        | Haltung::Abfuellen
                        | Haltung::Dreschen
                        | Haltung::Faellen
                        | Haltung::Scheren
                        | Haltung::Fang
                        | Haltung::Schlag
                        | Haltung::Abwehr
                        | Haltung::Getroffen
                        | Haltung::Schuss
                )
            {
                // Two bodies meet to the millimetre only in the same time.
                1.
            } else {
                0.94 + 0.12 * (m.id % 7) as f32 / 7.
            };
            let takt = gefecht::zeit(m, c, anteil, blut, &f.clip).or_else(|| gefecht::griff(m, c, anteil, &f.clip, welt));
            let am_karren = m.haltung == Haltung::Stehen && (f.clip.ends_with("_kippen") || uebt(m) && f.clip.ends_with("_stoss"));
            if am_karren && f.seit > 0. {
                f.seit = 0.;
                f.spieler.seek(0.);
            }
            let wartet = m.haltung == Haltung::Stehen && m.eimer || am_karren;
            // On the ice the run goes on to its longest stride and stays in it.
            let gleitet = m.haltung == Haltung::Schlittern && c.dauer > 0. && ((f.seit / c.dauer).fract() - GLEITEN).abs() < 0.05;
            let lauf = if wartet || gleitet || takt.is_some_and(|t| t >= 0.32) { 0. } else { lauf };
            if f.tempo != lauf * tempo {
                f.tempo = lauf * tempo;
            }
            if m.haltung == Haltung::Ramme && f.clip.contains("_rammen") {
                let fern = (f.seit - self.rammtakt).abs();
                if fern.min(c.dauer - fern) > 0.06 {
                    f.seit = self.rammtakt;
                    f.spieler.seek(f.seit as f64);
                }
            }
            let alt = f.seit;
            if m.tot.is_some() && m.leben <= 0. && !f.liegt && (0.84..2.).contains(&(m.seit + anteil * regeln::SCHRITT)) {
                f.liegt = true;
                self.schlaege.push(Schlag { was: "sturz", ort: p - Vector3::new(blick.sin(), 0., blick.cos()) * 0.7, blick });
            }
            if let Some(t) = takt {
                f.seit = t;
                // The clock of the rules sets the place, but the blend from the last clip runs on its own:
                // step back and play up to it, or whoever falls unseen stands there for good.
                f.offen += dt * tempo;
                if regt {
                    f.offen = f.offen.min(t);
                    f.spieler.seek_ex((t - f.offen) as f64).update(f.offen <= 0.).done();
                }
            } else {
                f.seit += dt * lauf * tempo;
            }
            for t in c.treffer.iter().filter(|_| c.dauer > 0.) {
                let (a, b) = ((alt - t) / c.dauer, (f.seit - t) / c.dauer);
                if b.floor() > a.floor() && f.seit >= *t && (c.schleife || b < 1.) {
                    let mut ort = p;
                    let vor = Vector3::new(blick.sin(), 0., blick.cos());
                    match m.haltung {
                        Haltung::Faellen if matches!(m.rolle, Rolle::Raeuber(_)) => ort += Vector3::UP * 0.6 + vor * 0.8,
                        Haltung::Faellen => {
                            let k = f.kerbe.get_or_insert_with(|| kerbe(&mut f.knoten));
                            let tiefe = (m.seit / 24.).clamp(0., 1.);
                            let dick = self.staemme.get(&m.id).map_or(0.3, |s| s.1);
                            // An old oak wants a wide gap before it falls.
                            k.set_size(Vector3::new(0.132 + 1.15 * dick * tiefe, (0.7 * dick).max(0.3), 0.076 + 0.57 * dick * tiefe));
                            // Where the edge goes in, square to the bark.
                            let mitte = Vector3::new(0., SCHNEIDE.y, regeln::Baum::hiebweite(dick));
                            let hin = flach_ein(SCHNEIDE - mitte);
                            let quer = Vector3::UP.cross(hin);
                            k.set_transform(Transform3D::new(Basis::from_cols(quer, hin, quer.cross(hin)), mitte + hin * dick));
                            let seite = Vector3::new(blick.cos(), 0., -blick.sin());
                            ort += Vector3::UP * (SCHNEIDE.y - 0.75) + vor * (SCHNEIDE.z - 0.95) + seite * SCHNEIDE.x;
                        }
                        Haltung::Hacken if f.clip.ends_with("_entasten") => ort -= Vector3::UP * 0.27 + vor * 0.06,
                        Haltung::Hacken => ort += Vector3::UP * 0.214 + vor * 0.255,
                        Haltung::Saegen => ort += Vector3::UP * 0.358,
                        Haltung::Schmieden => ort += vor * 0.25 - Vector3::UP * 0.119,
                        _ => {}
                    }
                    let was = match laut(m) {
                        "schild" if f.versatz.weise == duell::Weise::Weicht => "vorbei",
                        "schild" if traegt_licht.is_some() => "schild_feuer",
                        "schild" => m.gegner.and_then(|g| welt.wer(g)).map_or("schild_holz", |g| anprall(welt, g)),
                        x => x,
                    };
                    self.schlaege.push(Schlag { was, ort, blick });
                }
            }
            if clip_neu {
                // No clod of earth on the lake.
                f.ding2.set_visible(c.zusatz.is_some() && !matches!(m.haltung, Haltung::Eishacken | Haltung::Saegen));
                if let Some((h, d)) = &mut f.dritte {
                    d.set_visible(c.dritter.is_some());
                    if let Some(z) = &c.dritter {
                        h.set_bone_name(&z.knochen);
                        if let Some(x) = geraet(&z.geraet) {
                            d.set_mesh(&x);
                        }
                        d.set_transform(griff(z.ort, z.drehung));
                    }
                }
                if let Some(z) = c.dritter.as_ref().filter(|_| f.dritte.is_none()) {
                    let mut h = BoneAttachment3D::new_alloc();
                    f.gestell.add_child(&h);
                    h.set_bone_name(&z.knochen);
                    let mut d = MeshInstance3D::new_alloc();
                    if let Some(x) = geraet(&z.geraet) {
                        d.set_mesh(&x);
                    }
                    d.set_transform(griff(z.ort, z.drehung));
                    sicht(&d, 0., 60.);
                    h.add_child(&d);
                    f.dritte = Some((h, d));
                }
                if let Some(z) = &c.zusatz {
                    f.hand2.set_bone_name(&z.knochen);
                    // Out of a ripe bed comes the cabbage, not the weed.
                    let reif = |id: u32| welt.bau(id).is_some_and(|b| b.reif > 0 && b.art == Art::Wohnhaus);
                    let ernte = z.geraet == "kraut" && matches!(m.plan.front(), Some(Tun::Tu(_, _, Wirkung::Feld(id))) if reif(*id));
                    let alt = match z.geraet.as_str() {
                        "schild" if matches!(m.rolle, Rolle::Raeuber(_)) => geraet("schild_alt"),
                        "schild" if bauernwehr => geraet("fassdeckel"),
                        _ if ernte => geraet("kohl_hand"),
                        _ => None,
                    };
                    if let Some(x) = alt.or_else(|| geraet(&z.geraet)) {
                        f.ding2.set_mesh(&x);
                    }
                    f.ding2.set_transform(griff(z.ort, z.drehung));
                }
            }
            // In the tongs the iron changes its shape under the hammer and its colour in the trough.
            if let Some(x) = eisen(m).and_then(geraet)
                && let Some((_, d)) = &mut f.dritte
                && d.get_mesh().is_none_or(|n| n.instance_id() != x.instance_id())
            {
                d.set_mesh(&x);
            }
            // The dough stays in the oven, the loaves come out of it.
            if haelt == "schieber" && c.dauer > 0. {
                let last = auf_dem_schieber(m, f.seit);
                f.ding2.set_visible(last.is_some());
                if let Some(x) = last.filter(|_| f.frisch || clip_neu || f.seit < 2.1).and_then(geraet) {
                    f.ding2.set_mesh(&x);
                }
            }
            // The watchman's lantern lights his way, by day it stays at home.
            let laterne = traegt_licht.is_none() && c.zusatz.as_ref().is_some_and(|z| z.geraet == "laterne");
            let verloren = match m.rolle {
                // Until they lift him it lies beside him.
                Rolle::Raeuber(b) if m.tot.is_some() && m.bahre.as_ref().is_none_or(|b| b.hub <= 0.) && f.fackel.is_some() => Some(b),
                _ => None,
            };
            if let Some(bande) = traegt_licht.or(verloren) {
                // In a fight it takes the place of the shield.
                f.ding2.hide();
                if f.fackel.is_none() {
                    f.fackel = Some(self.fackeln.neu(&mut f.knoten));
                }
                let i = f.gestell.find_bone(&format!("{art}_hand_l"));
                if let (Some(x), true) = (&mut f.fackel, i >= 0) {
                    let faust = f.gestell.get_bone_global_pose(i) * FAUST;
                    // Whoever lies on a slope is tilted with it.
                    let kippt = Basis::from_axis_angle(Vector3::RIGHT, neigt);
                    let dreh = Basis::from_axis_angle(Vector3::UP, blick) * kippt;
                    let boden = |o: Vector3| {
                        let q = p + dreh * o;
                        welt.boden_hoehe([q.x, q.z]) - q.y
                    };
                    if let Some((licht, hell)) = x.halte(m, faust, kippt, boden, dt * tempo) {
                        self.feuer.push((bande, p + dreh * licht, p, hell));
                    }
                }
            } else if let Some(x) = f.fackel.take() {
                x.weg();
            }
            let an = laterne && nacht > 0.02;
            if laterne && f.ding2.is_visible() != an {
                f.ding2.set_visible(an);
            }
            if an && f.laterne.is_none() {
                let o = Laterne { glas: nachtglas(), licht: nachtlaterne() };
                f.ding2.add_child(&o.glas);
                f.ding2.add_child(&o.licht);
                f.laterne = Some(o);
            }
            // While the horn blows a few lamps are shared out among all of them, see truppe.rs.
            let ruf = if wacht != Wacht::Keine { self.alarm } else { 0. };
            if let Some(o) = &mut f.laterne {
                if an != o.glas.is_visible() {
                    o.glas.set_visible(an);
                }
                let hell = an && ruf < 1.;
                if hell != o.licht.is_visible() {
                    o.licht.set_visible(hell);
                }
                if hell {
                    o.licht.set_param(light_3d::Param::ENERGY, 1.2 * nacht * (1. - ruf));
                }
            }
            let am_gurt = horn && nacht > 0.02 && !laterne && welt.ist_wache(m) && m.tot.is_none();
            if let Some(g) = &mut f.gurtlampe {
                if g.is_visible() != am_gurt {
                    g.set_visible(am_gurt);
                }
            } else if am_gurt && let Some(mesh) = geraet("laterne") {
                let mut g = MeshInstance3D::new_alloc();
                g.set_mesh(&mesh);
                sicht(&g, 0., 90.);
                g.add_child(&nachtglas());
                f.knoten.add_child(&g);
                f.gurtlampe = Some(g);
            }
            f.flamme = (horn && (am_gurt || an && wacht != Wacht::Keine)).then(|| p + Vector3::UP * 0.8);
            if m.haltung == Haltung::Scheren {
                if f.ballen.is_none()
                    && let Some(mesh) = geraet("wolle")
                {
                    let mut o = MeshInstance3D::new_alloc();
                    o.set_mesh(&mesh);
                    o.set_position(Vector3::new(0.62, 0., 0.12));
                    f.knoten.add_child(&o);
                    f.ballen = Some(o);
                }
                if let Some(o) = &mut f.ballen {
                    let da = (m.seit / 14.).clamp(0., 1.);
                    o.set_scale(Vector3::ONE * (0.3 + 0.7 * da.sqrt()));
                }
            } else if let Some(mut o) = f.ballen.take() {
                o.queue_free();
            }
            // While it is being lifted the trunk still belongs to the pile.
            let holz = match m.plan.front() {
                Some(Tun::Tu(Haltung::Heben, _, Wirkung::Nimm(Stelle::Ding(id), ..))) if m.traegt.is_none() => welt.dinge.iter().find(|d| d.id == *id).map_or(0, |d| d.holz),
                Some(Tun::Tu(Haltung::Heben, _, Wirkung::Nimm(Stelle::Bau(id), ..))) if m.traegt.is_none() => {
                    welt.bau(*id).and_then(|b| b.hoelzer.get((b.lager[Ware::Stamm] as usize).wrapping_sub(1))).copied().unwrap_or(0)
                }
                _ => m.holz,
            };
            // Boards that still lie on the trestle go up from there.
            let bock = vom_bock(m, welt).map(|d| {
                let ort = Vector3::new(d.ort[0], welt.land.y(d.ort) + d.hoch + 0.05, d.ort[1]);
                let b = Basis::from_axis_angle(Vector3::UP, blick);
                Transform3D::new(b, ort + b * Vector3::new(0., 0., 0.22))
            });
            let gestell = am_gestell(m, welt, haeuser);
            let bock = bock.or(gestell.filter(|_| m.haltung == Haltung::Heben).map(|g| g.0));
            let hin = gestell.filter(|_| noch(m, Haltung::Ablegen) == 0).map(|g| g.1);
            let uebernommen = lasten.contains_key(&m.id) || laedt.is_some() || handel.contains_key(&m.id);
            geraetewechsel(f, haelt, holz, c, clip_neu, uebernommen, dt * tempo, &self.ruhe, bock, hin);
            if takt.is_none() {
                f.offen += dt * f.tempo * if f.hinkt != 0. { 1.06 + 0.42 * f.hinkt } else { 1. };
            }
            // Only where one can see it. Feet on a ladder, a roof, in a fight or on a bench follow the clip.
            let nah = zeigt && (feld.alle || p.distance_squared_to(auge) < 26. * 26.) && f.fuesse.bind().da();
            if f.fuesse.is_active() != nah {
                f.fuesse.set_active(nah);
                f.fuesse.bind_mut().vergiss();
            }
            if nah {
                let geht = laeuft && !halt && m.tempo > 0.;
                // Lying, sitting high, climbing and dancing in pairs the feet do as the clip has them.
                let steht = !matches!(
                    m.haltung,
                    Haltung::Liegen
                        | Haltung::Nickerchen
                        | Haltung::Tot
                        | Haltung::Hinfallen
                        | Haltung::Aufrappeln
                        | Haltung::Weinen
                        | Haltung::Steigen
                        | Haltung::Absteigen
                        | Haltung::Decken
                        | Haltung::Schlittern
                        | Haltung::Aufschrecken
                ) && f.hub <= 0.01
                    && !f.clip.ends_with("_essen_boden");
                // In a fight the body moves freely and the feet follow, with long quick steps.
                let ficht = m.hoch <= 0.
                    && matches!(m.haltung, Haltung::Stehen | Haltung::Schlag | Haltung::Abwehr | Haltung::Getroffen)
                    && (m.gegner.is_some() || f.versatz.ort != Vector3::ZERO);
                let mut b = f.fuesse.bind_mut();
                b.an = (steht && m.gegner.is_none() || ficht) && oben == Oben::Nein && !wand && neigt == 0. && m.tot.is_none() && paarplatz.is_none();
                b.geht = geht;
                b.ficht = ficht;
                b.dt += dt * tempo;
                if f.gang.is_some() {
                    b.auf(|o| crate::tuer::stufe(welt, haeuser, o).unwrap_or_else(|| welt.boden_hoehe(o)), p);
                } else {
                    b.auf(|o| welt.boden_hoehe(o), p);
                }
            }
            if (regt || zeigt && f.frisch) && (f.offen > 0. || f.frisch || nah && f.fuesse.bind().dt > 0.) {
                crate::formen::regen(&mut f.spieler, &mut f.gestell, f.offen);
                (f.offen, f.frisch) = (0., false);
            }
            if let Some(g) = f.gurtlampe.as_mut().filter(|_| am_gurt && zeigt) {
                // On the left hip, behind the shield. It hangs straight down and swings with every step.
                let becken = f.gestell.get_bone_global_pose(1);
                let takt = f.seit * std::f32::consts::TAU / if c.schleife && c.dauer > 0. { c.dauer } else { 1.5 };
                let schwung = if m.tempo > 0. { 0.2 } else { 0.06 };
                let vorn = becken.basis.col_c();
                let dreh = vorn.x.atan2(vorn.z);
                let hang = Basis::from_axis_angle(Vector3::RIGHT, schwung * takt.sin()) * Basis::from_axis_angle(Vector3::BACK, 0.14 + 0.4 * schwung * (takt * 0.5).cos());
                let ort = becken.origin + Basis::from_axis_angle(Vector3::UP, dreh) * GURTLAMPE;
                g.set_transform(Transform3D::new(hang.scaled(Vector3::ONE * 0.8), ort));
            }
            let reif = crate::reif::hat(m, !haelt.is_empty() || f.dritte.is_some() || lasten.contains_key(&m.id)) && oben == Oben::Nein && !wand && paarplatz.is_none();
            if reif && zeigt && f.reif.is_none() {
                f.reif = Some(crate::reif::Reif::neu(&mut f.knoten));
            } else if !reif && let Some(r) = f.reif.take() {
                r.weg();
            }
            if zeigt && let Some(r) = &mut f.reif {
                let i = f.gestell.find_bone(&format!("{art}_hand_r"));
                if i >= 0 {
                    r.stelle(f.gestell.get_bone_global_pose(i).origin, m, dt * tempo);
                }
            }
            if let Some(k) = laedt {
                f.ding.hide();
                let t = f.ding.get_global_transform();
                self.traegt[k] = Some(t * Transform3D::new(Basis::IDENTITY, Vector3::new(-0.015, -0.1, -0.1)));
            }
            if m.haltung == Haltung::Schuss && f.ding.is_visible() == (f.seit > LOSLASSEN) {
                f.ding.set_visible(f.seit <= LOSLASSEN);
            }
        }
    }
    pub fn traeger(&self) -> [Option<Transform3D>; 3] {
        self.traegt
    }
    /// Dark figures round the fire of the band that is still to come: two on each log, the others stand behind them.
    pub fn lagern(&mut self, welt: &Welt, bande: Option<(Ort, u16)>, auge: Vector3) {
        let Some((o, n)) = bande.filter(|b| Vector3::new(b.0[0], welt.land.y(b.0), b.0[1]).distance_to(auge) < 170.) else {
            self.gestalten.drain(..).for_each(|mut f| f.knoten.queue_free());
            return;
        };
        if self.gestalten.is_empty() {
            use regeln::kampf::STAMMKREIS;
            let staemme = welt.lagerstaemme(o);
            for k in 0..n.min(7) as usize {
                let sitzt = k < 4;
                let (w, r, q) = if sitzt {
                    (staemme[k % 2], STAMMKREIS - 0.15, if k < 2 { -0.56 } else { 0.56 })
                } else {
                    (staemme[k % 2] + 1.25 + 0.55 * (k / 2) as f32, 1.9 + 0.35 * (k % 3) as f32, 0.)
                };
                let (s, c) = w.sin_cos();
                let p = [o[0] + r * s + q * c, o[1] + r * c - q * s];
                if !welt.karte_frei(p) && !sitzt {
                    continue;
                }
                let m = Mensch { id: 4_000_000_000 + k as u32, wer: Wer::Mann, gesicht: 100 + (k as u8 * 5) % 16, rolle: Rolle::Raeuber(0), ort: p, ..Default::default() };
                let kleid = RAEUBERKLEID[k % 5];
                let Some(mut f) = self.figur(&m, &Tracht { kleid, ..Default::default() }) else { continue };
                let clip = if sitzt { ["mann_sitzen", "mann_sitzen_trinken", "mann_sitzen_reden"][k % 3] } else { "mann_stehen" };
                f.spieler.play_ex().name(clip).done();
                f.spieler.seek(k as f64 * 0.73);
                f.ding.set_visible(false);
                let blick = (o[0] - p[0]).atan2(o[1] - p[1]);
                f.knoten.set_transform(Transform3D::new(Basis::from_axis_angle(Vector3::UP, blick), Vector3::new(p[0], welt.boden_hoehe(p), p[1])));
                self.gestalten.push(f);
            }
        }
        for f in &mut self.gestalten {
            let weit = f.knoten.get_position().distance_to(auge);
            f.stufen.stelle(weit);
        }
    }
    /// Whoever carries a light while the horn blows, and where it is.
    pub fn laternen(&self) -> impl Iterator<Item = (u32, Vector3)> {
        self.figuren.iter().filter(|(_, f)| f.sichtbar).filter_map(|(id, f)| Some((*id, f.flamme?)))
    }
    /// Toes in the world and hands on the body, for the ruler.
    pub fn glieder(&self, id: u32) -> Option<crate::beobachten::Glieder> {
        let f = self.figuren.get(&id).filter(|f| f.sichtbar && !f.clip.is_empty())?;
        let art = f.clip.split('_').next()?;
        let ort = |n: &str| match f.gestell.find_bone(&format!("{art}_{n}")) {
            i if i >= 0 => f.gestell.get_bone_global_pose(i).origin,
            _ => Vector3::ZERO,
        };
        let welt = f.gestell.get_global_transform();
        Some(crate::beobachten::Glieder {
            zehen: if f.fuesse.is_active() {
                let b = f.fuesse.bind();
                [b.zehen[0], b.zehen[1]]
            } else {
                ["toes_l", "toes_r"].map(|n| welt * ort(n))
            },
            haende: ["hand_l", "hand_r"].map(ort),
            ort: f.knoten.get_position(),
            clip: f.clip.clone(),
            nah: f.fuesse.is_active(),
        })
    }
    /// Everybody close enough to be measured, for gliedmass.rs.
    #[cfg(werkzeug)]
    pub fn leiber(&self, welt: &Welt) -> Vec<crate::gliedmass::Leib> {
        let nah = |m: &&Mensch| m.tot.is_none();
        welt.leute
            .iter()
            .filter(nah)
            .filter_map(|m| self.figuren.get(&m.id).filter(|f| f.sichtbar && f.zeigt && !f.clip.is_empty() && f.fuesse.is_active()).map(|f| (m, f)))
            .map(|(m, f)| crate::gliedmass::Leib {
                id: m.id as u64,
                name: format!("{} {}", m.id, m.name),
                clip: f.clip.clone(),
                tut: format!("{:?} {:.2} m/s {:?} dann {:?}{}", m.haltung, m.tempo, m.traegt, m.plan.front(), if f.gang.is_some() { " in der Tür" } else { "" }),
                gestell: f.gestell.clone(),
                dinge: [&f.ding, &f.ding2].into_iter().chain(f.dritte.as_ref().map(|d| &d.1)).cloned().collect(),
                wurzel: f.knoten.get_global_transform(),
            })
            .collect()
    }
    /// The sixteen nearest to the eye, for the bushes they push through.
    pub fn gaenger(&self, auge: Vector3) {
        let mut nah: Vec<(f32, Vector3)> =
            self.figuren.values().filter(|f| f.sichtbar).filter_map(|f| f.lage).map(|l| (l.0.distance_squared_to(auge), l.0)).filter(|n| n.0 < 45. * 45.).collect();
        nah.sort_by(|a, b| a.0.total_cmp(&b.0));
        let platz = |i: usize| nah.get(i).map_or([1e6; 2], |n| [n.1.x, n.1.z]);
        for (k, name) in ["gaenger", "gaenger2"].into_iter().enumerate() {
            let c = [0, 1, 2, 3].map(|j| {
                let (a, b) = (platz(8 * k + 2 * j), platz(8 * k + 2 * j + 1));
                Vector4::new(a[0], a[1], b[0], b[1])
            });
            RenderingServer::singleton().global_shader_parameter_set(name, &Projection::from_cols(c[0], c[1], c[2], c[3]).to_variant());
        }
    }
    /// A bone of somebody who is to be seen, in the world.
    pub fn knochen(&self, id: u32, name: &str) -> Option<Transform3D> {
        let f = self.figuren.get(&id).filter(|f| f.sichtbar && !f.clip.is_empty())?;
        let i = f.gestell.find_bone(&format!("{}_{name}", f.clip.split('_').next()?));
        (i >= 0).then(|| f.gestell.get_global_transform() * f.gestell.get_bone_global_pose(i))
    }
    pub fn clip(&self, id: u32) -> &str {
        self.figuren.get(&id).map_or("", |f| &f.clip)
    }
    /// A lantern, a shield, a pair of tongs.
    pub fn links_voll(&self, id: u32) -> bool {
        self.figuren.get(&id).is_some_and(|f| f.ding2.is_visible())
    }
    /// Seconds into the movement one sees, for whatever has to keep step with the hands.
    pub fn zeit(&self, id: u32) -> Option<f32> {
        self.figuren.get(&id).filter(|f| f.sichtbar).map(|f| f.seit)
    }
    pub fn blick(&self, id: u32) -> Option<f32> {
        self.figuren.get(&id).filter(|f| f.sichtbar).and_then(|f| f.lage.map(|l| l.1))
    }
    /// The skull, and how it is turned.
    pub fn kopf(&self, id: u32) -> Option<Transform3D> {
        let f = self.figuren.get(&id).filter(|f| f.sichtbar && !f.clip.is_empty())?;
        let i = f.gestell.find_bone(&format!("{}_head", f.clip.split('_').next()?));
        (i >= 0).then(|| f.gestell.get_global_transform() * f.gestell.get_bone_global_pose(i))
    }
    /// Where the two fists are that hold a cart: how high and how far ahead of the body.
    pub fn faeuste(&self, id: u32) -> Option<Vector2> {
        let f = self.figuren.get(&id).filter(|f| f.sichtbar && (f.clip.ends_with("_schieben") || f.clip.ends_with("_kippen")))?;
        let art = f.clip.split('_').next()?;
        let [l, r] = ["l", "r"].map(|s| f.gestell.find_bone(&format!("{art}_fingers_{s}")));
        (l >= 0 && r >= 0).then(|| {
            let o = (f.gestell.get_bone_global_pose(l).origin + f.gestell.get_bone_global_pose(r).origin) * 0.5;
            Vector2::new(o.y + 0.012, o.z - 0.022)
        })
    }
    pub fn ort(&self, id: u32) -> Option<Vector3> {
        self.figuren.get(&id).filter(|f| f.sichtbar).and_then(|f| f.lage.map(|l| l.0))
    }
}
/// Hoods and headscarves come from the same few portraits, but not from the same vat: the colour painted on them, and the dye over it.
fn gugel(m: &Mensch, name: &str) -> Option<(Vector3, Vector3)> {
    const BAD: [[f32; 3]; 9] = [
        [0.36, 0.05, 0.03],
        [0.05, 0.13, 0.26],
        [0.10, 0.17, 0.05],
        [0.44, 0.27, 0.06],
        [0.20, 0.10, 0.045],
        [0.42, 0.35, 0.24],
        [0.19, 0.045, 0.10],
        [0.10, 0.19, 0.19],
        [0.46, 0.16, 0.035],
    ];
    let alt = match name {
        "kind_k1" | "kind_k3" | "kind_k5" => [0.33, 0.05, 0.03],
        "frau_k0" => [0.16, 0.24, 0.36],
        "frau_k4" => [0.49, 0.27, 0.07],
        "mann_k0" => [0.03, 0.18, 0.39],
        "mann_k4" => [0.03, 0.10, 0.29],
        _ => return None,
    };
    if m.rolle != Rolle::Dorf {
        return None;
    }
    let neu = BAD[(m.id.wrapping_mul(2654435761) >> 13) as usize % BAD.len()];
    Some((Vector3::from_array(alt), Vector3::from_array([0, 1, 2].map(|i| neu[i] / alt[i]))))
}
/// The wheel of a barrow keeps to the way and does not swing round with every turn: it runs ahead over the next corner,
/// and whoever pushes comes round behind it.
fn schwenk(m: &Mensch, p: Vector3, blick: f32) -> (Vector3, f32) {
    const RAD: f32 = 1.91;
    if !matches!(m.haltung, Haltung::Gehen | Haltung::Rennen) || m.pfad.is_empty() {
        return (Vector3::ZERO, 0.);
    }
    let (mut rad, mut rest) = ([p.x, p.z], RAD);
    for &z in m.pfad.iter().rev() {
        let d = regeln::abstand(rad, z);
        if d >= rest {
            rad = [0, 1].map(|i| rad[i] + (z[i] - rad[i]) * rest / d);
            rest = 0.;
            break;
        }
        (rad, rest) = (z, rest - d);
    }
    // At the end of the way it stands as it has to for loading.
    let ende = m.pfad[0];
    let (s, c) = match m.plan.get(1) {
        Some(Tun::Schau(z)) if matches!(m.plan[0], Tun::Geh(_)) && regeln::abstand(*z, ende) > 0.1 => (z[0] - ende[0]).atan2(z[1] - ende[1]),
        _ => blick,
    }
    .sin_cos();
    let rad = [rad[0] + rest * s, rad[1] + rest * c];
    let hin = [rad[0] - p.x, rad[1] - p.z];
    if hin[0].hypot(hin[1]) < 0.5 {
        return (Vector3::ZERO, 0.);
    }
    let w = hin[0].atan2(hin[1]);
    let dreh = (w - blick + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    (Vector3::new(hin[0] - RAD * w.sin(), 0., hin[1] - RAD * w.cos()).limit_length(Some(0.8)), dreh)
}
struct Tanz {
    ort: Vector3,
    blick: f32,
    clip: &'static str,
    seit: f32,
}

fn tanzpaare(welt: &Welt) -> HashMap<u32, Tanz> {
    let mut paare = HashMap::new();
    let mut leute: Vec<_> = welt.leute.iter().filter(|m| m.haltung == Haltung::Tanzen && m.drin.is_none() && m.wer != Wer::Kind && m.tot.is_none()).collect();
    // Existing couples have priority over new arrivals.
    leute.sort_by(|a, b| b.seit.total_cmp(&a.seit).then(a.id.cmp(&b.id)));
    for (i, &a) in leute.iter().enumerate() {
        if paare.contains_key(&a.id) {
            continue;
        }
        for &b in &leute[i + 1..] {
            let d = regeln::abstand(a.ort, b.ort);
            if !(0.64..=1.07).contains(&d) || paare.contains_key(&b.id) {
                continue;
            }
            let delta = Vector3::new(b.ort[0] - a.ort[0], 0., b.ort[1] - a.ort[1]) / d;
            let y = hoehe_tanz(welt, a) - hoehe_tanz(welt, b);
            if y.abs() > 0.038 {
                continue;
            }
            let ort = delta * ((d - 0.85) * 0.5) - Vector3::UP * (y * 0.5);
            let seit = a.seit.min(b.seit);
            paare.insert(a.id, Tanz { ort, blick: delta.x.atan2(delta.z), clip: "paartanz", seit });
            paare.insert(b.id, Tanz { ort: -ort, blick: (-delta.x).atan2(-delta.z), clip: "paartanz_2", seit });
            break;
        }
    }
    paare
}

fn hoehe_tanz(welt: &Welt, m: &Mensch) -> f32 {
    welt.land.y(m.ort) + welt.belaghoehe(m.ort)
}

fn verkaufsware(w: Ware) -> &'static str {
    match w {
        Ware::Bier => "krug",
        Ware::Brot => "laib",
        Ware::Fisch | Ware::Salzfisch => "fisch",
        Ware::Werkzeug => "hammer",
        _ => warenbild(w),
    }
}

fn am_gurt(name: &str) -> bool {
    matches!(
        name,
        "axt"
            | "hammer"
            | "kluepfel"
            | "stemmeisen"
            | "maischholz"
            | "saege"
            | "schmiedehammer"
            | "schere"
            | "sichel"
            | "schwert"
            | "keule"
            | "spiess"
            | "mistgabel"
            | "angel"
            | "spaten"
            | "hacke"
            | "spitzhacke"
            | "flegel"
            | "kelle"
            | "besen"
            | "nudelholz"
            | "floete"
            | "zange"
            | "schild"
            | "bogen"
            | "laterne"
            | "schieber"
    )
}

/// These stay on the back. The rest is too long for it, or belongs to a place.
const BLEIBT: [&str; 8] = ["axt", "keule", "hammer", "kluepfel", "stemmeisen", "sichel", "kelle", "schere"];
fn verstauen(k: &mut Gd<Node3D>, aus: &mut Vec<Ablegen>, ding: &Gd<MeshInstance3D>, guertel: bool) {
    if !ding.is_visible() {
        return;
    }
    let Some(mesh) = ding.get_mesh() else { return };
    let mut alt = MeshInstance3D::new_alloc();
    alt.set_mesh(&mesh);
    sicht(&alt, 0., 65.);
    let start = k.get_global_transform().affine_inverse() * ding.get_global_transform();
    // What is not hung on the belt stays behind where it was let go.
    alt.set_as_top_level(!guertel);
    k.add_child(&alt);
    if guertel {
        alt.set_transform(start);
    } else {
        alt.set_global_transform(ding.get_global_transform());
    }
    aus.push(Ablegen { ding: alt, start, guertel, bleibt: None, ruhe: None, zeit: 0. });
}

/// Between the palms of two arms full.
const ARMWEIT: f32 = 0.36;
const IM_ARM: [&str; 17] =
    ["stein", "korn", "mehl", "korb_brot", "kohl", "salzfisch", "fass", "wolle", "eisen", "werkzeug", "waffen", "salz", "tuch", "wein", "kohle", "glaskiste", "erzkorb"];
fn flach_ein(v: Vector3) -> Vector3 {
    crate::formen::richtung(Vector3::new(v.x, 0., v.z), Vector3::BACK)
}
// Project the split grain onto the bark, whatever the trunk radius.
fn kerbe(knoten: &mut Gd<Node3D>) -> Gd<Decal> {
    let mut d = PackedByteArray::new();
    d.resize(128 * 64 * 4);
    for (i, p) in d.as_mut_slice().chunks_exact_mut(4).enumerate() {
        let x = (i % 128) as f32 / 63.5 - 1.;
        let y = (i / 128) as f32 / 31.5 - 1. - 0.059 * (x * 9.).sin();
        let k = 1. - x * x - 0.08 * (x * 53.).cos();
        if y.abs() > k {
            continue;
        }
        let farbe = if y.abs() < k * 0.158 {
            [71, 36, 17, 255]
        } else if y < 0. {
            [167, 96, 39, 255]
        } else {
            [231, 176, 99, 255]
        };
        p.copy_from_slice(&farbe);
    }
    let mut bild = Image::create_from_data(128, 64, false, image::Format::RGBA8, &d).unwrap();
    bild.generate_mipmaps();
    let mut k = Decal::new_alloc();
    k.set_texture(decal::DecalTexture::ALBEDO, &ImageTexture::create_from_image(&bild).unwrap());
    k.set_normal_fade(0.61);
    knoten.add_child(&k);
    k
}

/// What somebody lifts from the trestle.
fn vom_bock<'a>(m: &Mensch, welt: &'a Welt) -> Option<&'a regeln::welt::Ding> {
    match m.plan.front() {
        Some(Tun::Tu(Haltung::Heben, _, Wirkung::Nimm(Stelle::Ding(id), ..))) if m.haltung == Haltung::Heben => welt.dinge.iter().find(|d| d.id == *id && d.hoch > 0.),
        _ => None,
    }
}
/// Here `heben_bretter` has come up to the top of the trestle.
const BOCKZEIT: f32 = 0.78;
/// And here `ablegen_schulter` has come down to it.
const BOCKTIEF: f32 = 0.52;
/// Where the trunk lies that is sawn next: on the heap, and on the trestle.
fn am_gestell(m: &Mensch, welt: &Welt, haeuser: &Haeuser) -> Option<(Transform3D, Transform3D)> {
    if noch(m, Haltung::Saegen) == 0 {
        return None;
    }
    let b = welt.bau(m.arbeit?).filter(|b| b.art == Art::Saege)?;
    let h = haeuser.alle.get(&b.id)?;
    let platz = |name: &str| h.plan.bau.plaetze.iter().find(|p| p.name == name).map_or(Vector3::ZERO, |p| Vector3::from_array(p.ort));
    let oben = crate::haeuser::in_reihe(Ware::Stamm, (b.lager[Ware::Stamm] as usize).saturating_sub(1).min(5));
    let quer = Transform3D::new(Basis::from_axis_angle(Vector3::UP, -std::f32::consts::FRAC_PI_2), platz("bock"));
    Some((h.lage * Transform3D::new(Basis::IDENTITY, platz("stamm")) * oben, h.lage * quer * Transform3D::new(Basis::IDENTITY, -crate::haeuser::STAMMITTE)))
}

#[allow(clippy::too_many_arguments)]
fn geraetewechsel(f: &mut Figur, haelt: &str, holz: u8, c: &Clip, clip_neu: bool, uebernommen: bool, dt: f32, ruhe: &[Ruhe], bock: Option<Transform3D>, hin: Option<Transform3D>) {
    let wechsel = haelt != f.haelt;
    if f.wechselzeit >= 0.28 && f.nebenzeit >= 0.28 && f.ablegen.is_empty() && !clip_neu && !wechsel {
        return;
    }
    let geruest = f.knoten.get_global_transform();
    let guertel = Transform3D::new(Basis::from_axis_angle(Vector3::FORWARD, 0.44), Vector3::new(-0.219, 0.043, -0.149));
    if wechsel {
        if am_gurt(&f.haelt) {
            verstauen(&mut f.knoten, &mut f.ablegen, &f.ding, true);
            if let Some(a) = f.ablegen.last_mut().filter(|_| BLEIBT.contains(&f.haelt.as_str())) {
                a.bleibt = Some(f.haelt.clone());
            }
            if let (Some(r), Some(a)) = (f.ruhe.take(), f.ablegen.last_mut())
                && r.lage.origin.distance_squared_to(geruest.origin) < 6.
            {
                (a.guertel, a.bleibt, a.ruhe) = (false, None, Some(r));
            }
        } else if let Some(lage) = hin.filter(|_| f.haelt == "stamm") {
            // From the shoulder down onto the trestle, where it stays.
            verstauen(&mut f.knoten, &mut f.ablegen, &f.ding, true);
            if let Some(a) = f.ablegen.last_mut() {
                (a.guertel, a.ruhe) = (false, Some(Ruhe { bau: 0, geraet: "", lage }));
            }
        } else if haelt.is_empty() && !uebernommen && f.hand.get_bone_name().to_string().ends_with("_ladung") {
            // Set down it goes over into the store, it does not blink out.
            verstauen(&mut f.knoten, &mut f.ablegen, &f.ding, false);
        }
        if am_gurt(haelt)
            && let Some((_, mut a)) = f.am_guertel.take()
        {
            a.queue_free();
        }
        f.erscheint = !haelt.is_empty() && !uebernommen;
        let nah = |r: &&Ruhe| r.lage.origin.distance_squared_to(geruest.origin);
        f.ruhe = ruhe.iter().filter(|r| r.geraet == haelt && nah(r) < 2.6).min_by(|a, b| nah(a).total_cmp(&nah(b))).cloned();
        f.wechselzeit = 0.;
        haelt.clone_into(&mut f.haelt);
        if let Some(mesh) = (!haelt.is_empty()).then(|| geraet(haelt)).flatten() {
            f.ding.set_mesh(&mesh);
            f.ding.show();
        } else {
            f.ding.hide();
        }
    }
    if clip_neu || wechsel {
        if let Some(mut schnur) = f.ding.try_get_node_as::<Node>("Seil") {
            f.ding.remove_child(&schnur);
            schnur.queue_free();
        }
        if haelt == "angel" || f.clip.ends_with("_schoepfen") {
            let aufgabe = if f.clip.ends_with("_fang") {
                "fang"
            } else if haelt == "angel" {
                "angel"
            } else {
                "brunnen"
            };
            seil(&mut f.ding, aufgabe);
        }
        if !haelt.is_empty() && !c.knochen.is_empty() {
            f.hand.set_bone_name(&c.knochen);
        }
    }
    f.wechselzeit = (f.wechselzeit + dt).min(0.28);
    let u = f.wechselzeit / 0.28;
    let q = u * u * (3. - 2. * u);
    let gurt = Transform3D::new(guertel.basis, f.gestell.get_bone_global_pose(1).origin + guertel.origin);
    f.ablegen.retain_mut(|a| {
        a.zeit += dt;
        let v = (a.zeit / 0.28).min(1.);
        if a.guertel {
            a.ding.set_transform(dazwischen(&a.start, &gurt, v * v * (3. - 2. * v)));
        } else if let Some(r) = &a.ruhe {
            a.ding.set_transform(dazwischen(&a.start, &(geruest.affine_inverse() * r.lage), v * v * (3. - 2. * v)));
        }
        let blende = if a.ruhe.is_some() {
            0.
        } else if a.bleibt.is_some() {
            0.
        } else if a.guertel {
            ((v - 0.64) / 0.36).clamp(0., 1.)
        } else {
            v
        };
        a.ding.set_transparency(blende.max(f.blende));
        if v >= 1. {
            if let Some(was) = a.bleibt.take().filter(|w| *w != f.haelt) {
                let mut an = BoneAttachment3D::new_alloc();
                f.gestell.add_child(&an);
                an.set_bone_idx(1);
                let mut ding = MeshInstance3D::new_alloc();
                if let Some(mesh) = a.ding.get_mesh() {
                    ding.set_mesh(&mesh);
                }
                sicht(&ding, 0., 45.);
                an.add_child(&ding);
                ding.set_transform(f.gestell.get_bone_global_pose(1).affine_inverse() * gurt);
                if let Some((_, mut alt)) = f.am_guertel.replace((was, an)) {
                    alt.queue_free();
                }
            }
            a.ding.queue_free();
        }
        v < 1.
    });
    if f.nebenzeit < 0.28 || clip_neu {
        f.nebenzeit = (f.nebenzeit + dt).min(0.28);
        let v = f.nebenzeit / 0.28;
        if let Some(z) = &c.zusatz {
            f.ding2.set_transparency((1. - v * 2.).max(f.blende));
            if am_gurt(&z.geraet) {
                let ziel = griff(z.ort, z.drehung);
                let start = f.hand2.get_global_transform().affine_inverse() * geruest * gurt;
                f.ding2.set_transform(dazwischen(&start, &ziel, v * v * (3. - 2. * v)));
            }
        }
        if let Some((_, d)) = &mut f.dritte {
            d.set_transparency((1. - v * 2.).max(f.blende));
        }
    }
    if haelt.is_empty() {
        return;
    }
    let mut ziel = griff(c.ort, c.drehung);
    // The goods of the store have their middle at their foot, the arms take hold at both sides: the bone is at the right hand.
    if c.knochen.ends_with("_ladung")
        && c.geraet != "stamm"
        && IM_ARM.contains(&haelt)
        && let Some(m) = f.ding.get_mesh()
    {
        let a = m.get_aabb();
        let mass = ((ARMWEIT + 0.006) / a.size.x).clamp(0.72, 1.12);
        ziel = ziel * Transform3D::new(Basis::from_scale(Vector3::splat(mass)), Vector3::new(ARMWEIT * 0.5, -(a.position.y + a.size.y * 0.36) * mass, 0.));
    }
    if matches!(c.geraet.as_str(), "apfel" | "muenze") {
        let mass = match haelt {
            "tuch" | "kohl" => 0.41,
            "fisch" => 0.68,
            "krug" => 0.82,
            _ => 1.,
        };
        // The customer faces the stall. Keep the handle on the same side.
        if c.geraet == "muenze" && haelt != "muenze" {
            ziel.basis = ziel.basis * Basis::from_axis_angle(Vector3::UP, std::f32::consts::PI);
        }
        ziel.basis *= mass;
    }
    if let ("stamm", Some((mass, mitte, hoch))) = (c.geraet.as_str(), auf_der_schulter(haelt)) {
        // Laid over: what was up points forward. A banner leans back, for everybody to see.
        let neig = if haelt == "tannenbaum" {
            // Butt first, and the top sweeps the snow.
            -1.84
        } else if haelt.starts_with("herrenbanner") || haelt.starts_with("fehdebrief") {
            -0.5
        } else {
            std::f32::consts::FRAC_PI_2
        };
        let b = Basis::from_axis_angle(Vector3::RIGHT, neig) * mass;
        ziel = ziel * Transform3D::new(b, Vector3::new(0.045, hoch, 0.) - b * Vector3::UP * mitte);
    }
    if matches!(haelt, "spiess" | "mistgabel") && c.geraet == "schwert" {
        ziel.origin -= ziel.basis * Vector3::UP * 0.7435;
    }
    if let Some(ab) = f.ruhe.as_ref().map(|r| r.lage).or(bock).filter(|_| u < 1.) {
        let start = f.hand.get_global_transform().affine_inverse() * ab;
        f.ding.set_transform(dazwischen(&start, &ziel, q));
        f.ding.set_transparency(f.blende);
    } else if am_gurt(haelt) && u < 1. {
        let start = f.hand.get_global_transform().affine_inverse() * geruest * gurt;
        f.ding.set_transform(dazwischen(&start, &ziel, q));
        f.ding.set_transparency((1. - u * 3.).max(0.));
    } else {
        if haelt == "stamm" {
            // A thick one lies on the same shoulder: its underside stays where it is.
            use crate::haeuser::{STAMMDICK, STAMMITTE, holzart, holzdick};
            let dick = holzdick(holz);
            let halt = STAMMITTE - Vector3::UP * STAMMDICK;
            ziel = ziel * Transform3D::new(Basis::from_scale(Vector3::new(dick, dick, 1.)), halt - halt * Vector3::new(dick, dick, 1.));
            if wechsel || clip_neu {
                f.ding.set_instance_shader_parameter("holz", &holzart(holz).to_variant());
            }
        }
        f.ding.set_transform(ziel);
        // It comes out of the store or the bag while the hands close on it.
        f.ding.set_transparency(if f.erscheint { 1. - ((u - 0.15) / 0.7).clamp(0., 1.) } else { 0. }.max(f.blende));
    }
}
pub fn seil(halter: &mut Gd<MeshInstance3D>, aufgabe: &str) {
    if let (Some(mesh), Some(script)) = (geraet("strick"), lade::<GDScript>("res://leute/seil.gd")) {
        let mut seil = MeshInstance3D::new_alloc();
        seil.set_mesh(&mesh);
        seil.set_name("Seil");
        seil.set_script(&script);
        seil.set("gruppe", &StringName::from(aufgabe).to_variant());
        sicht(&seil, 0., 45.);
        halter.add_child(&seil);
    }
}
/// Size, middle and height above the log's axis of what lies on a shoulder.
fn auf_der_schulter(was: &str) -> Option<(f32, f32, f32)> {
    match was {
        "fass" => Some((0.88, 0.226, -0.085)),
        "mehl" => Some((0.92, 0.20, -0.09)),
        "korn" => Some((0.98, 0.22, -0.08)),
        "girlande" => Some((1., 0., -0.1)),
        "leiter" => Some((1., 1.75, 0.02)),
        "tannenbaum" => Some((1., 0.62, 0.02)),
        x if x.starts_with("herrenbanner") => Some((1., 1.05, 0.02)),
        x if x.starts_with("fehdebrief") => Some((1., 0.9, 0.02)),
        _ => None,
    }
}
fn griff(o: [f32; 3], q: [f32; 4]) -> Transform3D {
    Transform3D::new(Basis::from_quaternion(Quaternion::new(q[0], q[1], q[2], q[3])), Vector3::new(o[0], o[1], o[2]))
}
/// At the straw man the spear goes in point first, and the guard stands as in earnest.
fn uebt(m: &Mensch) -> bool {
    m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Uebung))) && !matches!(m.plan.front(), Some(Tun::Geh(_)))
}
/// What meets a shield: iron rings and strikes sparks, a shaft or a club only tears splinters out of the wood.
fn anprall(welt: &Welt, wer: &Mensch) -> &'static str {
    let eisen = match wer.rolle {
        Rolle::Raeuber(_) => crate::raubzeug::traegt_waffe(wer) == "axt",
        // A pitchfork has little iron to it.
        _ => welt.schuetze(wer) || welt.bewaffnet(wer) && wer.id % 2 == 0,
    };
    if eisen { "schild_eisen" } else { "schild_holz" }
}
/// What a hit is, for the ear and for the splinters.
fn laut(m: &Mensch) -> &'static str {
    match m.haltung {
        Haltung::Faellen => "axt",
        Haltung::Hacken => "spalten",
        Haltung::Saegen => "saege",
        Haltung::Haemmern | Haltung::Decken => "hammer",
        Haltung::Pflastern => "stein",
        Haltung::Schmieden => "amboss",
        Haltung::Graben => "spaten",
        Haltung::Eishacken => "eis",
        Haltung::Hinfallen => "plumps",
        Haltung::Schlag if uebt(m) => "stroh",
        Haltung::Schlag => "hieb",
        Haltung::Schuss => "bogen",
        Haltung::Abwehr => "schild",
        Haltung::Getroffen => "wunde",
        Haltung::Schoepfen => "eimer",
        Haltung::Giessen => "guss",
        Haltung::Saeen => "saat",
        Haltung::Sicheln => "sichel",
        Haltung::Fegen => "besen",
        Haltung::Einschiessen | Haltung::Ausbacken | Haltung::Aufnehmen | Haltung::Abschieben => "schieber",
        Haltung::Kneten => "teig",
        Haltung::Gluehen => "balg",
        Haltung::Abschrecken => "zisch",
        Haltung::Einmaischen => "dreschen",
        Haltung::Abfuellen => "kelle",
        Haltung::Brechen => "fels",
        Haltung::Dreschen => "flegel",
        Haltung::Gabeln => "gabel",
        Haltung::Weben => "webt",
        Haltung::Schustern => "leisten",
        Haltung::Rufen => "ruf",
        Haltung::Jubeln => "jubel",
        Haltung::Kaufen => "muenze",
        Haltung::Ramme => "ramme",
        _ => "",
    }
}
/// How fast the boards of the wheel run under his feet, for one who treads it.
fn im_rad(m: &Mensch, welt: &Welt) -> Option<f32> {
    let Some(Tun::Tu(h, _, Wirkung::Treten(_))) = m.plan.front() else { return None };
    let k = welt.kirche()?.kirche.as_ref().filter(|_| *h == m.haltung)?;
    Some(k.haken.is_some() as u8 as f32 * 0.7)
}
fn hoehe(welt: &Welt, haeuser: &Haeuser, m: &Mensch) -> f32 {
    let boden = welt.boden_hoehe(m.ort);
    if m.hoch > 0. {
        return boden + (welt.gang_y(m.ort) - boden) * m.hoch;
    }
    // Feet and tools use the same level foundation, including on slopes; the rim blends into the ground.
    for b in welt
        .bauten
        .iter()
        .filter(|b| b.fertig() && matches!(b.art, Art::Holzfaeller | Art::Saege | Art::Schmiede | Art::Braukeller | Art::Backstube | Art::Salzerei | Art::Steinbruch))
    {
        let vorn = if b.art == Art::Backstube { zimmerei::VORPLATZ } else { 0. };
        if b.drin(m.ort, vorn)
            && let Some(h) = haeuser.alle.get(&b.id)
        {
            let breite = b.art.plan().mass;
            let lokal = h.lage.affine_inverse() * Vector3::new(m.ort[0], boden, m.ort[1]);
            let rand = (breite[0] * 0.5 - lokal.x.abs()).min(breite[1] * 0.5 - lokal.z.abs() + if lokal.z > 0. { vorn } else { 0. });
            if rand < 0. {
                continue;
            }
            let y = h.lage.origin.y + if matches!(b.art, Art::Holzfaeller | Art::Saege) { 0.04 } else { 0.013 };
            return boden + (y - boden) * (rand / if vorn > 0. { 0.5 } else { 0.8 }).clamp(0., 1.);
        }
    }
    if let Some(y) = im_rad(m, welt).and_then(|_| haeuser.alle.get(&welt.kirche()?.id)).map(|h| h.lage.origin.y + zimmerei::TRITT) {
        return y;
    }
    // Before a door one stands on its steps, not in them.
    if let Some(y) = crate::tuer::stufe(welt, haeuser, m.ort) {
        return boden.max(y);
    }
    // On the stage over the water one walks on boards.
    for b in welt.bauten.iter().filter(|b| b.art == Art::Fischer) {
        if b.drin(m.ort, 0.2) {
            if let Some(h) = haeuser.alle.get(&b.id) {
                let steg = h.plan.bau.plaetze.iter().find(|p| p.name == "angeln").map_or(0.4, |p| p.ort[1]);
                // One step down at its end, where the ice begins.
                let vorn = h.lage.affine_inverse() * Vector3::new(m.ort[0], boden, m.ort[1]);
                let kante = if welt.eis.dick > 0. { ((vorn.z - 3.9) / 0.35).clamp(0., 1.) } else { 0. };
                return boden.max((h.lage.origin.y + steg) * (1. - kante));
            }
        }
    }
    boden
}
/// Seconds of one loaf under the hands, and how many a batch has. Also in bewegung/arbeit.py.
pub const FORMEN: f32 = 4.6;
pub const LAIBE: usize = 3;
/// How long the baker has been shaping loaves, once the dough is worked.
pub fn formt(m: &Mensch) -> Option<f32> {
    match (m.plan.front(), m.plan.get(1)) {
        (Some(Tun::Tu(Haltung::Kneten, d, Wirkung::Werkt(_))), Some(Tun::Geh(_))) if m.haltung == Haltung::Kneten => Some(m.seit - d + FORMEN * LAIBE as f32).filter(|t| *t >= 0.),
        _ => None,
    }
}
/// The step of the work that comes next, and whether it is the one just now.
pub fn griff_als_naechstes(m: &Mensch) -> Option<Haltung> {
    m.plan.iter().find_map(|t| if let Tun::Tu(h, _, Wirkung::Werkt(_) | Wirkung::Rezept(_) | Wirkung::Brocken(_)) = t { Some(*h) } else { None })
}
/// How often this grip is still to come.
pub fn noch(m: &Mensch, was: Haltung) -> usize {
    m.plan.iter().filter(|t| matches!(t, Tun::Tu(h, _, Wirkung::Werkt(_) | Wirkung::Rezept(_)) if *h == was)).count()
}
/// What belongs to the work and not to the store is in the hands without the books: a sheaf for the tun, an empty cask, the basket out of the gallery.
fn handlast(m: &Mensch) -> Option<Ware> {
    if m.traegt.is_some() || m.drin.is_some() || m.fuhre != Fuhre::Hand {
        return None;
    }
    let geht = matches!(m.haltung, Haltung::Gehen | Haltung::Stehen);
    let fass = noch(m, Haltung::Ablegen) > 0;
    if bewirtet(m) {
        return geht.then_some(Ware::Kohle);
    }
    match griff_als_naechstes(m)? {
        Haltung::Heben | Haltung::Ablegen if noch(m, Haltung::Saegen) > 0 => {
            (m.haltung == Haltung::Ablegen || m.haltung == Haltung::Heben || geht && noch(m, Haltung::Heben) == 0).then_some(Ware::Stamm)
        }
        Haltung::Heben if m.haltung == Haltung::Heben => Some(if fass { Ware::Bier } else { Ware::Korn }),
        Haltung::Ablegen if geht || m.haltung == Haltung::Ablegen => Some(if noch(m, Haltung::Einmaischen) > 0 { Ware::Bier } else { Ware::Kohle }),
        Haltung::Einmaischen if geht => Some(Ware::Korn),
        Haltung::Kneten if geht && m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Rein(_)))) => Some(Ware::Korn),
        _ => None,
    }
}
/// Out with full mugs, from one guest to the next and back in with the board.
fn bewirtet(m: &Mensch) -> bool {
    m.plan.iter().any(|t| matches!(t, Tun::Tu(Haltung::Stehen, _, Wirkung::Werkt(id)) if m.arbeit == Some(*id)))
        && m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Rein(_))))
}
/// The smith has iron in the tongs, from the first heat until it is quenched.
fn am_eisen(m: &Mensch) -> bool {
    match griff_als_naechstes(m) {
        Some(Haltung::Gluehen) => noch(m, Haltung::Gluehen) < HITZEN,
        Some(Haltung::Schmieden) => noch(m, Haltung::Gluehen) < HITZEN,
        h => h == Some(Haltung::Abschrecken),
    }
}
/// Three heats for one piece.
pub const HITZEN: usize = 3;
fn eisen(m: &Mensch) -> Option<&'static str> {
    let h = griff_als_naechstes(m)?;
    if !matches!(h, Haltung::Gluehen | Haltung::Schmieden | Haltung::Abschrecken) {
        return None;
    }
    // The smith makes swords in a longer time than axes.
    let klinge = m.plan.iter().any(|t| matches!(t, Tun::Tu(Haltung::Abschrecken, d, _) if *d > 5.25));
    let fertig = if klinge { ("glut_4", "klinge_roh") } else { ("glut_3", "beil_roh") };
    let da = m.haltung == h;
    Some(match (h, noch(m, Haltung::Schmieden)) {
        (Haltung::Gluehen, HITZEN) if !da || m.seit < 3.2 => "roheisen",
        (Haltung::Abschrecken, _) if da && m.seit > 1.6 => fertig.1,
        (_, HITZEN) => "glut",
        (_, 2) => "glut_2",
        _ => fertig.0,
    })
}
/// What the peel is meant for next, from the table until the last loaf is in the basket.
fn am_schieber(m: &Mensch) -> Option<Haltung> {
    let h = m.plan.iter().find_map(|t| if let Tun::Tu(h, _, Wirkung::Werkt(_) | Wirkung::Rezept(_)) = t { Some(*h).filter(|h| *h != Haltung::Stehen) } else { None })?;
    matches!(h, Haltung::Einschiessen | Haltung::Ausbacken | Haltung::Abschieben).then_some(h)
}
/// At this moment the loaves change between peel and table, oven or basket.
pub const UEBER: f32 = 1.95;
fn auf_dem_schieber(m: &Mensch, t: f32) -> Option<&'static str> {
    let danach = t >= UEBER;
    match m.haltung {
        Haltung::Aufnehmen => danach.then_some("teiglinge"),
        Haltung::Einschiessen => (!danach).then_some("teiglinge"),
        Haltung::Ausbacken => danach.then_some("schieberbrot"),
        Haltung::Abschieben => (!danach).then_some("schieberbrot"),
        _ => match am_schieber(m)? {
            Haltung::Einschiessen => Some("teiglinge"),
            Haltung::Abschieben => Some("schieberbrot"),
            _ => None,
        },
    }
}
/// Which movement belongs to what somebody does, and what is in the hands.
#[derive(Clone, Copy, PartialEq)]
enum Wacht {
    Keine,
    Spiess,
    Bogen,
}
/// Up the ladder at the church and onto the boards. Whoever is up there stays on his lift when the wall grows past it.
fn aufs_geruest(f: &mut Figur, m: &Mensch, welt: &Welt, haeuser: &Haeuser, schritt: f32) -> Option<Oben> {
    let b = welt.kirche()?;
    let lage = haeuser.alle.get(&b.id)?.lage;
    let teil = regeln::kirche::leitern(b.abschnitt()?);
    let (fuss, platz, wand) = *teil.iter().find(|l| regeln::abstand(b.welt(l.0), m.ort) < 0.6)?;
    let hier = m.haltung == Haltung::Decken;
    let boden = match &f.dach {
        Some(g) => g.boden,
        None => b.kirchenboden()?,
    };
    let (mut u, o) = crate::kirche::leiter(fuss, platz, boden);
    u.y = welt.land.y(m.ort) - lage.origin.y;
    let oben = Vector3::new(platz[0], boden, platz[1]);
    let dreh = lage.basis.col_c().x.atan2(lage.basis.col_c().z);
    let richtung = |a: Vector3, z: Vector3| (z.x - a.x).atan2(z.z - a.z) + dreh;
    let (hin, zur) = (richtung(u, o), richtung(oben, Vector3::new(wand[0], 0., wand[1])));
    let g = f.dach.get_or_insert_with(|| if hier { Dachgang { ort: lage * oben, platz: 0, blick: zur, boden } } else { Dachgang { ort: lage * u, platz: -2, blick: hin, boden } });
    let soll = match m.haltung {
        Haltung::Steigen | Haltung::Decken => 0,
        _ => -2,
    };
    let naechster = g.platz + (soll - g.platz).signum();
    let ziel = lage * [u, o, oben][(naechster + 2) as usize];
    let weg = ziel - g.ort;
    let da = weg.length() <= schritt.max(0.004);
    if da {
        (g.ort, g.platz) = (ziel, naechster);
    } else {
        g.ort += crate::formen::richtung(weg, Vector3::ZERO) * schritt;
    }
    let leiter = g.platz.min(naechster) == -2;
    g.blick = if leiter { hin } else { zur };
    let neigt = if leiter { 72f32.to_radians() - (o.y - u.y).atan2(Vector2::new(o.x - u.x, o.z - u.z).length()) } else { 0. };
    f.neigt += (neigt - f.neigt).clamp(-1.8 * schritt / 0.45, 1.8 * schritt / 0.45);
    Some(if da && naechster == soll && soll == 0 { Oben::Mauert } else { Oben::Klettert })
}
/// Along the ladder and over the roof, at the pace the movement was made for.
fn klettern(f: &mut Figur, m: &Mensch, welt: &Welt, haeuser: &Haeuser, dt: f32) -> Oben {
    use regeln::bauen::{KLETTERT, STEIGT};
    if let Some(o) = aufs_geruest(f, m, welt, haeuser, dt * KLETTERT) {
        return o;
    }
    let bau = welt.bauten.iter().find(|b| b.dach.as_ref().is_some_and(|d| regeln::abstand(d.fuss, m.ort) < 0.5));
    let Some((b, (fuss, traufe, plaetze))) = bau.and_then(|b| haeuser.alle.get(&b.id).and_then(|h| h.dachwege()).map(|w| (b, w))) else { return Oben::Nein };
    let grund = (traufe.x - fuss.x).atan2(traufe.z - fuss.z);
    let auf = m.haltung == Haltung::Steigen;
    let g = f.dach.get_or_insert_with(|| match m.haltung {
        Haltung::Steigen => Dachgang { ort: fuss, platz: -2, blick: grund, boden: 0. },
        // After loading a game he is where he would be by now.
        _ => {
            let k = b.dachstelle();
            Dachgang { ort: plaetze[k].0, platz: k as i32, blick: plaetze[k].1, boden: 0. }
        }
    });
    let soll = match m.haltung {
        Haltung::Steigen => -1,
        Haltung::Decken => b.dachstelle() as i32,
        _ => -2,
    };
    // One place after the other.
    let naechster = if g.platz < soll {
        g.platz + 1
    } else if g.platz > soll {
        g.platz - 1
    } else {
        g.platz
    };
    let ziel = match naechster {
        -2 => fuss,
        -1 => traufe,
        k => plaetze[k as usize].0,
    };
    let weg = ziel - g.ort;
    let schritt = if auf { STEIGT } else { KLETTERT } * dt;
    let da = weg.length() <= schritt.max(0.004);
    if da {
        (g.ort, g.platz) = (ziel, naechster);
    } else {
        g.ort += crate::formen::richtung(weg, Vector3::ZERO) * schritt;
    }
    let steht = da && naechster == soll;
    let leiter = g.platz.min(naechster) == -2;
    let flach = plaetze[naechster.clamp(0, plaetze.len() as i32 - 1) as usize];
    g.blick = if leiter { grund } else { flach.1 };
    // The ladder leans by 72 degrees, the work on the roof was made for 45.
    let neigt = if leiter {
        0.
    } else if steht && m.haltung == Haltung::Decken {
        45f32.to_radians() - flach.2
    } else {
        72f32.to_radians() - flach.2
    };
    f.neigt += (neigt - f.neigt).clamp(-1.8 * dt, 1.8 * dt);
    if steht { Oben::Steht } else { Oben::Klettert }
}
#[allow(clippy::too_many_arguments)]
fn bewegung<'a>(
    m: &Mensch,
    haltung: Haltung,
    art: &str,
    buch: &'a Buch,
    folge: u32,
    wacht: Wacht,
    paar: bool,
    dieb: bool,
    oben: Oben,
    bank: Bank,
    licht: bool,
    werk: Option<Art>,
    matt: bool,
    krempe: bool,
    fuehrt: bool,
) -> (String, &'a str) {
    use Haltung::*;
    // The goods change owner at the end of the lift.
    let fahrt = m.traegt.or_else(|| match m.plan.front() {
        Some(Tun::Tu(Heben, _, Wirkung::Nimm(_, w, n))) if haltung == Heben => Some((*w, *n)),
        _ => None,
    });
    // Casks, sacks and sheaves go on the shoulder like a log. In front of the belly nobody could see his feet.
    let stamm = matches!(fahrt, Some((Ware::Stamm, _))) || m.wer != Wer::Kind && matches!(fahrt, Some((Ware::Bier | Ware::Mehl | Ware::Korn, _)));
    let zufuss = m.fuhre == Fuhre::Hand || m.fuhre == Fuhre::Ochse && matches!(haltung, Heben | Ablegen);
    let lang = (stamm || matches!(fahrt, Some((Ware::Bretter, _)))) && zufuss;
    // An angler with an empty basket, or with his catch on the way into it.
    let korb = m.plan.iter().take(4).find_map(|t| match t {
        Tun::Tu(h, _, Wirkung::Korb(_, k)) if *k != Korb::Holen || m.haltung == *h => Some(*k),
        Tun::Tu(_, _, Wirkung::Korb(..)) => None,
        _ => None,
    });
    let holt = m.haltung != Heben && m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Korb(_, Korb::Holen))));
    let korb = korb.filter(|_| !holt && fahrt.is_none());
    let last = match fahrt {
        None if korb == Some(Korb::Fisch) => "fisch",
        None if korb.is_some() => "korb",
        Some((Ware::Bretter, 1)) => "tragbrett",
        Some((Ware::Bretter, _)) => "tragbretter",
        Some((w, _)) => warenbild(w),
        None => "",
    };
    let kaempft = m.gegner.is_some() || uebt(m);
    // Two who do the same do it differently.
    let zwei = m.id % 2 == 1;
    let name = match haltung {
        Gehen | Rennen if m.fuhre == Fuhre::Karre => "schieben",
        // Standing, both hands stay on the shafts: the first picture of the clip, held.
        Stehen | Heben | Ablegen if m.fuhre == Fuhre::Karre && !m.schlaf => "kippen",
        Gehen | Rennen if m.fuhre == Fuhre::Ochse && !m.wagen_steht() => "fuehren",
        Gehen | Rennen if fuehrt => "fuehren",
        // In earnest the spear and the bow come along.
        Rennen if wacht == Wacht::Spiess => "spiesslauf",
        Rennen if wacht == Wacht::Bogen => "bogenlauf",
        Gehen if wacht == Wacht::Bogen && !licht => "bogengang",
        Gehen if wacht != Wacht::Keine => ["wachgang_tag", "wachgang"][licht as usize],
        Stehen if m.schlaf => "schlafhalt",
        // Between two thrusts the spear stays levelled.
        Stehen if uebt(m) => "stoss",
        Stehen if wacht == Wacht::Bogen && !kaempft => "bogen_stehen",
        Stehen if wacht == Wacht::Spiess && !kaempft => ["wache_stehen_tag", "wache_stehen"][licht as usize],
        Schuss => "schuss",
        Gehen if paar => "kind_an_hand",
        Gehen if dieb && m.traegt.is_some() => "schleichen_last",
        Gehen if dieb => "schleichen",
        Erwischt => "erwischt",
        Steigen if matches!(m.plan.front(), Some(Tun::Steig(..))) => "steigen",
        Steigen if matches!(oben, Oben::Mauert) => "stehen",
        Steigen => "steigen_last",
        Absteigen => "absteigen",
        Decken if oben == Oben::Klettert => "steigen",
        Decken if oben == Oben::Mauert => "haemmern",
        Decken => ["decken", "decken_2"][(folge / 2) as usize % 2],
        Heben if matches!(m.plan.front(), Some(Tun::Tu(_, _, Wirkung::Eimer(_)))) => "eimer_auf",
        Ablegen if matches!(m.plan.front(), Some(Tun::Tu(_, _, Wirkung::Eimer(_)))) => "eimer_ab",
        Giessen => "giessen",
        Gehen | Rennen if m.guss && m.eimer => "gehen_eimer",
        Gehen | Rennen if m.eimer => "gehen_eimer2",
        // The buckets wait in the hands.
        Stehen if m.guss && m.eimer => "giessen",
        Stehen if m.eimer => "eimer_ab",
        Gehen if licht => "gehen_laterne",
        // The lantern stays in the hand from the door to the find.
        Suchen | Staunen | Stehen | Winken if licht && !kaempft && !m.schlaf => "leuchten",
        Hinsetzen => "hinsetzen",
        Aufstehen => "aufstehen",
        Strecken if wacht == Wacht::Keine => ["strecken", "strecken_2", "strecken_3"][m.id as usize / 2 % 3],
        Strecken => "strecken",
        Verkaufen => "verkaufen",
        Anstossen => "anstossen",
        Musizieren => "musizieren",
        Jonglieren => "jonglieren",
        Gehen | Rennen if lang => {
            if stamm {
                "gehen_schulter"
            } else {
                "gehen_bretter"
            }
        }
        Stehen if lang => {
            if stamm {
                "halten_schulter"
            } else {
                "halten_bretter"
            }
        }
        Heben if lang => {
            if stamm {
                "heben_schulter"
            } else {
                "heben_bretter"
            }
        }
        Ablegen if lang => {
            if stamm {
                "ablegen_schulter"
            } else {
                "ablegen_bretter"
            }
        }
        Gehen if am_schieber(m).is_some() => "gehen_schieber",
        Stehen if am_schieber(m).is_some() => "halten_schieber",
        Stehen if am_eisen(m) => "halten_zange",
        Gehen if m.krank && fahrt.is_none() => "krank",
        Gehen | Rennen if m.traegt.is_some() || korb.is_some() => "gehen_arme",
        Gehen if matt && fahrt.is_none() => "gehen_matt",
        Stehen if matt && !kaempft && m.traegt.is_none() => "stehen_matt",
        Gehen => "gehen",
        Rennen if m.plan.iter().any(|t| matches!(t, Tun::Tu(Abschlagen, ..))) => "fangen",
        Rennen => "rennen",
        Stehen if kaempft => "kampf_stehen",
        Stehen if (m.traegt.is_some() || korb.is_some()) && m.fuhre == Fuhre::Hand => "halten",
        Stehen => ["stehen", "stehen_2"][zwei as usize],
        Lachen if m.guss && m.eimer => "lachen_eimer",
        Lachen => "lachen",
        Zeigen => "zeigen",
        // Only a hat with a brim is lifted.
        Verbeugen if art == "frau" => "knicks",
        Verbeugen if !krempe => "neigen",
        Verbeugen => "verbeugen",
        Suchen => "suchen",
        Weinen => "weinen",
        Schlafwandeln => "schlafwandeln",
        Umarmen if paar => "umarmen_paar",
        Umarmen => "umarmen",
        Nickerchen => "nickerchen",
        Aufschrecken => "aufschrecken",
        Staunen => "staunen",
        Reden => ["reden", "reden_2"][zwei as usize],
        Winken => "winken",
        Tanzen => ["tanzen", "tanzen_2"][zwei as usize],
        Faellen => "faellen",
        Hacken if matches!(m.plan.front(), Some(Tun::Tu(_, _, Wirkung::Entasten(..)))) => "entasten",
        Hacken => "hacken",
        Ramme => "rammen",
        Saegen => "saegen",
        Haemmern => "haemmern",
        Pflastern => "pflastern",
        Schmieden => "schmieden",
        Graben => "graben",
        Angeln => "angeln",
        Fang => "fang",
        Scheren => "scheren",
        Heben => "heben",
        Ablegen => "ablegen",
        Jaeten => "jaeten",
        Setzen => "setzen",
        Kneten if matches!(werk, Some(Art::Braukeller | Art::Stadtkirche)) => "ruehren",
        Kneten if werk == Some(Art::Salzerei) => "salzen",
        Kneten if werk == Some(Art::Backstube) && formt(m).is_some() => "formen",
        Kneten => "kneten",
        // On the bench one looks, drinks at the end of the day, or tells the neighbour.
        Sitzen if bank == Bank::Redet => "sitzen_reden",
        Sitzen if bank == Bank::Trinkt => "sitzen_trinken",
        Sitzen => "sitzen",
        Essen => "essen",
        Liegen => "liegen",
        Frieren => "frieren",
        Spielen => ["spielen", "huepfen"][zwei as usize],
        Abschlagen => "abschlagen",
        Schlag if m.stich || uebt(m) => "stoss",
        Schlag => ["schlag", "schlag_2"][(folge / 2) as usize % 2],
        Abwehr => "abwehr",
        Getroffen => ["getroffen", "getroffen_2"][(folge / 2) as usize % 2],
        Schoepfen => "schoepfen",
        Trinken => "trinken",
        Saeen => "saeen",
        Sicheln => "sicheln",
        Fegen => "fegen",
        Trauern => "trauern",
        Jubeln => "jubeln",
        Klopfen => "klopfen",
        Rufen => "rufen",
        Singen => "singen",
        OhrenZu => "ohren_zu",
        Kaufen => "kaufen",
        Tot => "sturz_2",
        // Arms wide, knees soft: the long stride of the run, held.
        Schlittern => "rennen",
        // A child sits down hard and cries about it, a grown-up measures his length.
        Hinfallen if m.wer == Wer::Kind => "weinen",
        Hinfallen => "sturz_2",
        Aufrappeln if m.wer == Wer::Kind => "aufstehen",
        Aufrappeln => "aufrappeln",
        Eishacken => "graben",
        Einschiessen | Abschieben => "einschiessen",
        Ausbacken | Aufnehmen => "ausbacken",
        Gluehen => "gluehen",
        Abschrecken => "abschrecken",
        Einmaischen => "ausschlagen",
        Abfuellen if m.plan.iter().any(|t| matches!(t, Tun::Tu(Abfuellen, d, _) if *d > 12.)) => "abfuellen",
        Abfuellen => "absacken",
        Brechen => "brechen",
        Dreschen => "dreschen",
        Gabeln => "gabeln",
        Weben => "weben",
        Naehen => "naehen",
        Schustern => "schustern",
        Schirren => "schirren",
        Schmieren => "schmieren",
    };
    let ersatz = match name {
        "tanzen_2" => "tanzen",
        "strecken_2" | "strecken_3" => "strecken",
        "schlag_2" | "stoss" => "schlag",
        "getroffen_2" => "getroffen",
        "fang" => "angeln",
        "neigen" | "knicks" => "verbeugen",
        "saeen" | "sicheln" | "scheren" => "jaeten",
        "jubeln" => "winken",
        "rufen" | "kaufen" | "verkaufen" => "reden",
        "sturz_2" => "sturz",
        "fangen" => "rennen",
        "huepfen" | "abschlagen" | "tanzen" => "spielen",
        "spiesslauf" | "bogenlauf" => "rennen",
        "bogengang" | "schieben" | "fuehren" | "krank" | "gehen_matt" | "gehen_schulter" | "wachgang" | "wachgang_tag" | "gehen_eimer" | "gehen_eimer2" | "gehen_laterne" => {
            "gehen"
        }
        "schmieden" => "haemmern",
        "kippen" => "heben",
        "rammen" => "halten",
        "kneten" | "pflastern" => "jaeten",
        _ => "stehen",
    };
    let clip = [name, ersatz, "stehen"].into_iter().map(|n| format!("{art}_{n}")).find(|c| buch.clips.contains_key(c)).unwrap_or_default();
    let eigen = buch.clips.get(&clip).map(|c| c.geraet.as_str()).unwrap_or_default();
    // On a cart the load rides, it does not hang in the hands.
    let haelt = if m.fuhre != Fuhre::Hand && matches!(haltung, Gehen | Rennen | Stehen | Heben | Ablegen) {
        // From the wagon each piece goes through the hands.
        match haltung {
            Heben | Ablegen if m.fuhre == Fuhre::Ochse => last,
            _ if m.fuhre == Fuhre::Ochse && name == "fuehren" => eigen,
            _ => "",
        }
    } else if dieb && matches!(haltung, Gehen | Erwischt) {
        // Caught before he had anything, he lifts empty hands.
        if m.traegt.is_some() { eigen } else { "" }
    } else if !last.is_empty() && matches!(haltung, Gehen | Rennen | Stehen | Heben | Ablegen) {
        last
    } else if matches!(name, "heben" | "ablegen") {
        // Nothing we know of, so the hands are empty and do not pull firewood out of the air.
        ""
    } else if wacht == Wacht::Spiess && (eigen == "schwert" || name == "jubeln") {
        "spiess"
    } else if wacht == Wacht::Bogen && name == "jubeln" {
        "bogen"
    } else if haltung == Eishacken {
        "hacke"
    } else if matches!(m.rolle, Rolle::Raeuber(_)) && eigen == "schwert" {
        ["keule", "axt", "spiess"][m.id as usize % 3]
    } else {
        eigen
    };
    (clip, haelt)
}

fn nachtlaterne() -> Gd<OmniLight3D> {
    let mut o = OmniLight3D::new_alloc();
    o.set_color(Color::from_rgb(1., 0.75, 0.43));
    o.set_param(light_3d::Param::RANGE, 7.);
    // Below the glass and with a soft fall, or the hand and the face burn out white.
    o.set_position(Vector3::DOWN * 0.45);
    o.set_param(light_3d::Param::ATTENUATION, 0.85);
    o.set_param(light_3d::Param::ENERGY, 0.);
    o.set_visible(false);
    o
}
/// The glass glows from within, only as long as the light is on, and a little beyond itself.
fn nachtglas() -> Gd<MeshInstance3D> {
    let mut glas = CylinderMesh::new_gd();
    glas.set_top_radius(0.0905);
    glas.set_bottom_radius(0.0905);
    glas.set_height(0.2);
    glas.set_radial_segments(6);
    glas.set_rings(1);
    let mut glut = StandardMaterial3D::new_gd();
    glut.set_shading_mode(base_material_3d::ShadingMode::UNSHADED);
    glut.set_albedo(Color::from_rgb(1.9, 1.02, 0.34));
    glas.set_material(&glut);
    let mut netz = MeshInstance3D::new_alloc();
    netz.set_mesh(&glas);
    netz.set_position(Vector3::DOWN * 0.289);
    netz.set_rotation(Vector3::UP * std::f32::consts::FRAC_PI_6);
    netz.set_cast_shadows_setting(Wurf::OFF);
    netz
}
