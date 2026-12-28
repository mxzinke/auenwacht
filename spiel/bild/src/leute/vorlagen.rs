//! One figure each of man, woman and child, their wardrobe, and the movements put together from two.
use super::*;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// With a weapon in hand: legs and body do one thing, the arms hold what they hold in another clip. Name, body, right arm, left arm.
/// The clips of the arms bring along what is in their hand. Empty: the arm does what the body does. ~: the left one does what the right one would.
/// ~ before the body: the whole of it to the other side.
pub(super) const MIT_WAFFE: [(&str, &str, &str, &str); 64] = [
    // The levelled spear between two thrusts at the straw, the knees at work.
    ("uebung", "kampf_stehen", "stoss", "stoss"),
    // Bow on the back, thumb in the belt; at night the lantern.
    ("bogen_wacht", "wache_stehen", "stehen", "wache_stehen"),
    ("bogen_wacht_tag", "wache_stehen_tag", "stehen", ""),
    ("spiess_leuchten", "leuchten", "wache_stehen_tag", "leuchten"),
    ("spiesslauf", "rennen", "wachgang_tag", "schlag"),
    ("bogenlauf", "rennen", "bogen_stehen", "bogen_stehen"),
    ("bogengang", "gehen", "bogen_stehen", "bogen_stehen"),
    ("spiess_reden", "reden", "wache_stehen_tag", ""),
    ("spiess_reden_2", "reden_2", "wache_stehen_tag", ""),
    ("spiess_lachen", "lachen", "wache_stehen_tag", ""),
    ("spiess_staunen", "staunen", "wache_stehen_tag", ""),
    ("spiess_bestaunen", "bestaunen", "wache_stehen_tag", ""),
    ("bogen_bestaunen", "bestaunen", "", "bogen_stehen"),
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
    ("raub_stehen", "stehen_2", "kampf_stehen", ""),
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
    // To the great fire of midsummer, and held into the straw.
    ("festfackel_gehen", "gehen", "", "leuchten"),
    ("festfackel_stehen", "stehen", "", "leuchten"),
    ("festfackel_zeigen", "zeigen", "stehen", "~"),
    // To the neighbour on the other side of the bench.
    ("sitzen_reden_2", "~sitzen_reden", "", ""),
    // The mug stays in the hand between two gulps. Which postures know it, haltung.rs finds here.
    ("krug_stehen", "stehen", "trinken", ""),
    ("krug_stehen_2", "stehen_2", "trinken", ""),
    ("krug_gehen", "gehen", "trinken", ""),
    ("krug_reden", "reden", "trinken", ""),
    ("krug_reden_2", "reden_2", "trinken", ""),
    ("krug_lachen", "lachen", "trinken", ""),
    ("krug_staunen", "staunen", "trinken", ""),
    ("krug_bestaunen", "bestaunen", "trinken", ""),
    ("krug_singen", "singen", "trinken", ""),
    ("krug_zeigen", "zeigen", "trinken", "~"),
    ("krug_winken", "winken", "trinken", "~"),
    ("krug_sitzen", "sitzen", "sitzen_trinken", ""),
    ("krug_sitzen_reden", "sitzen_reden", "sitzen_trinken", ""),
    ("krug_sitzen_reden_2", "sitzen_reden_2", "sitzen_trinken", ""),
];
/// Left for right. The rest of every bone is the world's: across the body only the signs change.
fn gespiegelt(von: &Gd<Animation>) -> Option<Gd<Animation>> {
    let mut a = von.duplicate_resource().try_cast::<Animation>().ok()?;
    for t in 0..a.get_track_count() {
        let pfad = a.track_get_path(t).to_string();
        let andere = pfad.strip_suffix("_l").map(|p| format!("{p}_r")).or_else(|| pfad.strip_suffix("_r").map(|p| format!("{p}_l")));
        let art = a.track_get_type(t);
        let q = von.find_track(&NodePath::from(&andere.unwrap_or(pfad)), art);
        if q < 0 {
            continue;
        }
        (0..a.track_get_key_count(t)).rev().for_each(|k| a.track_remove_key(t, k));
        for k in 0..von.track_get_key_count(q) {
            let zeit = von.track_get_key_time(q, k);
            match art {
                animation::TrackType::ROTATION_3D => {
                    let r = von.rotation_track_interpolate(q, zeit);
                    a.rotation_track_insert_key(t, zeit, Quaternion::new(r.x, -r.y, -r.z, r.w));
                }
                animation::TrackType::POSITION_3D => {
                    let p = von.position_track_interpolate(q, zeit);
                    a.position_track_insert_key(t, zeit, Vector3::new(-p.x, p.y, p.z));
                }
                _ => {}
            }
        }
    }
    Some(a)
}
pub(super) fn mit_armen(alle: &Gd<AnimationLibrary>, art: &str, leib: &str, rechts: &str, links: &str) -> Option<Gd<Animation>> {
    let hol = |n: &str| alle.get_animation(&StringName::from(&format!("{art}_{n}")));
    let eigen = match leib.strip_prefix('~') {
        Some(n) => gespiegelt(&hol(n)?)?,
        None => hol(leib)?,
    };
    let mut a = eigen.duplicate_resource().try_cast::<Animation>().ok()?;
    for (seite, von) in [("_r", rechts), ("_l", links)] {
        // Named like the body the arm keeps its own movement, and what it holds.
        if von.is_empty() || von == leib {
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
/// Told to stop it leaves the rest undone; what is there still has to be freed.
fn vorlagen(buch: &Buch, szene: Option<Gd<PackedScene>>, ab: &AtomicBool) -> (Vorlagen, Option<Tuch>) {
    let mut aus = HashMap::new();
    let mut schrank = HashMap::new();
    let mut naht = Naht::default();
    let mut stoff = None;
    let Some(szene) = szene else {
        return ((aus, schrank, Default::default(), None), None);
    };
    let mut wache = crate::formen::Wache::default();
    let weiter = || !ab.load(Relaxed);
    for art in ["mann", "frau", "kind"].into_iter().take_while(|_| weiter()) {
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
            for n in alt.get_animation_list().iter_shared().filter(|n| n.to_string().starts_with(art)).take_while(|_| weiter()) {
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
            for (name, leib, rechts, links) in MIT_WAFFE.into_iter().filter(|_| art != "kind").take_while(|_| weiter()) {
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
                stoff = Some([base_material_3d::TextureParam::ALBEDO, base_material_3d::TextureParam::NORMAL].map(|t| m.get_texture(t)));
            }
            if let (Some(m), Some(h)) = (x.get_mesh(), x.get_skin()) {
                let name = x.get_name().to_string();
                // Close by each piece is on its own. From afar only a cape comes on top of the rest, and it goes by the whole name.
                if let Some(n) = name.strip_suffix("_1").or(name.ends_with("_2").then_some(&name)) {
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
    ((aus, schrank, std::rc::Rc::new(naht), None), stoff)
}
/// Its colours and its weave.
type Tuch = [Option<Gd<Texture2D>>; 2];
type Alles = (Buch, (Vorlagen, Option<Tuch>));
fn lies(szene: Option<Gd<PackedScene>>, ab: &AtomicBool) -> Alles {
    let buch = Leute::buch();
    let v = vorlagen(&buch, szene, ab);
    (buch, v)
}
thread_local!(static VORGRIFF: std::cell::RefCell<Option<crate::vorgriff::Vorgriff<Alles>>> = const { std::cell::RefCell::new(None) });
thread_local!(static GEWOLLT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
/// Has them put together beside the game, as soon as their file is read. For whoever builds a village a little later.
pub fn vorarbeit() {
    GEWOLLT.set(true);
}
/// Once in every picture. The main thread fetches the file itself: on any other thread Godot waits for the end of the current picture, and when the game closes there is none.
pub fn vorarbeit_los() {
    if GEWOLLT.get() && crate::formen::gelesen("leute") {
        GEWOLLT.set(false);
        let szene = crate::vorgriff::Hinueber(crate::formen::szene("leute"));
        VORGRIFF.set(Some(crate::vorgriff::Vorgriff::neu(move |ab| {
            let szene = szene;
            lies(szene.0, ab)
        })));
    }
}
pub(super) fn hole() -> (Buch, Vorlagen) {
    GEWOLLT.set(false);
    let (buch, (mut v, tuch)) = VORGRIFF.take().and_then(|v| v.hole()).unwrap_or_else(|| lies(crate::formen::szene("leute"), &AtomicBool::new(false)));
    v.3 = tuch.map(|[farbe, relief]| {
        let mut s = ShaderMaterial::new_gd();
        s.set_shader(&load::<Shader>("res://shader/kleid.gdshader"));
        s.set_shader_parameter("tuch", &farbe.to_variant());
        s.set_shader_parameter("relief", &relief.to_variant());
        s
    });
    VORLAGEN.set(Some(v.clone()));
    (buch, v)
}
type Vorlagen = (HashMap<&'static str, Gd<Node3D>>, Schrank, std::rc::Rc<Naht>, Option<Gd<ShaderMaterial>>);
// The three figures and their wardrobe are the same in every village.
thread_local!(pub(super) static VORLAGEN: std::cell::RefCell<Option<Vorlagen>> = const { std::cell::RefCell::new(None) });
pub fn vergiss() {
    TUCH.take();
    // Whoever is still at it brings what has to be freed.
    if let Some((_, (v, _))) = VORGRIFF.take().and_then(|v| v.genug().hole()) {
        v.0.into_values().for_each(|k| k.free());
    }
    for (_, k) in VORLAGEN.take().into_iter().flat_map(|v| v.0) {
        k.free();
    }
}
