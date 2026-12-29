//! One of each kind, for every village the same.
use super::*;
use crate::merk::Merk;

thread_local!(pub(super) static VORLAGEN: Merk<Option<HashMap<(Sorte, Wuchs), Gd<Node3D>>>> = const { Merk::neu(None) });
pub fn vergiss() {
    for (_, k) in VORLAGEN.take().into_iter().flatten() {
        k.free();
    }
}
pub(super) fn gaenge() -> HashMap<(Sorte, &'static str), f32> {
    let buch: serde_json::Value = serde_json::from_str(&FileAccess::get_file_as_string("res://leute/tiere.json").to_string()).unwrap_or_default();
    let tempo = |s: Sorte, c: &str| buch["clips"][format!("{}_{c}", s.name())]["tempo"].as_f64().filter(|t| *t > 0.);
    Sorte::ALLE
        .into_iter()
        .flat_map(|s| ["gehen", "traben", "rennen", "fliehen", "flattern", "huepfen"].map(|c| (s, c)))
        .filter_map(|(s, c)| Some(((s, c), tempo(s, c)? as f32)))
        .collect()
}
pub(super) fn nasen() -> HashMap<(Sorte, Wuchs), Vector3> {
    let buch: serde_json::Value = serde_json::from_str(&FileAccess::get_file_as_string("res://leute/tiere.json").to_string()).unwrap_or_default();
    let ort = |s: Sorte, w: Wuchs| {
        let n = if w.name(s).is_empty() { s.name().to_string() } else { format!("{}_{}", s.name(), w.name(s)) };
        let v: Vec<f32> = buch["nasen"][n].as_array()?.iter().filter_map(|x| Some(x.as_f64()? as f32)).collect();
        (v.len() == 3).then(|| Vector3::new(v[0], v[1], v[2]))
    };
    Sorte::ALLE.into_iter().flat_map(|s| Wuchs::ALLE.map(|w| (s, w))).filter_map(|(s, w)| Some(((s, w), ort(s, w)?))).collect()
}
pub(super) fn vorlagen() -> HashMap<(Sorte, Wuchs), Gd<Node3D>> {
    let mut aus = HashMap::new();
    let mut stoffe: HashMap<String, Gd<ShaderMaterial>> = HashMap::new();
    let Some(szene) = crate::formen::szene("tiere") else { return aus };
    let mut wache = crate::formen::Wache::default();
    for s in Sorte::ALLE {
        let k = wache.nimm(szene.instantiate_as::<Node3D>());
        landschaft::atem::atme();
        for x in Sorte::ALLE {
            if x != s {
                if let Some(n) = k.try_get_node_as::<Node>(x.name()) {
                    n.free();
                }
            }
        }
        for sp in k.find_children_ex("*").type_("AnimationPlayer").owned(false).done().iter_shared() {
            let mut sp = sp.cast::<AnimationPlayer>();
            let Some(alt) = sp.get_animation_library("") else { continue };
            let mut neu = AnimationLibrary::new_gd();
            for n in alt.get_animation_list().iter_shared().filter(|n| n.to_string().starts_with(s.name())) {
                let Some(mut a) = alt.get_animation(&n).and_then(|a| a.duplicate_resource().try_cast::<Animation>().ok()) else { continue };
                for t in (0..a.get_track_count()).rev() {
                    if !a.track_get_path(t).to_string().starts_with(s.name()) {
                        a.remove_track(t);
                    }
                }
                a.set_loop_mode(if matches!(n.to_string().as_str(), "kraehe_auffliegen" | "kraehe_landen") { LoopMode::NONE } else { LoopMode::LINEAR });
                let kurz = n.to_string()[s.name().len() + 1..].to_string();
                neu.add_animation(&kurz, &a);
            }
            sp.remove_animation_library("");
            sp.add_animation_library("", &neu);
            sp.set_callback_mode_process(AnimationCallbackModeProcess::MANUAL);
        }
        k.find_children_ex("Pfote").owned(false).done().iter_shared().for_each(|x| x.free());
        crate::formen::gelenke_ruhen(&k);
        let mut netze = vec![];
        for x in k.find_children_ex("*").type_("MeshInstance3D").owned(false).done().iter_shared() {
            let mut x = x.cast::<MeshInstance3D>();
            let l = x.get_name().to_string().rsplit('_').next().and_then(|l| l.parse::<usize>().ok()).unwrap_or(0);
            let gross = matches!(s, Sorte::Ochse | Sorte::Reh | Sorte::Schaf | Sorte::Schwein);
            let weiten = if gross { [(0., 13.), (13., 40.), (40., 260.)] } else { [(0., 8.), (8., 24.), (24., 75.)] };
            let (von, bis) = weiten[l.min(2)];
            sicht(&x, von, bis + 0.3);
            // From close by the plainest mesh throws the shadow; small ones far away need none.
            x.set_cast_shadows_setting(if l == 1 || l == 2 && gross { Wurf::ON } else { Wurf::OFF });
            if let Some(m) = x.get_active_material(0).and_then(|m| m.try_cast::<BaseMaterial3D>().ok()) {
                let stoff = stoffe.entry(m.get_name().to_string()).or_insert_with(|| {
                    let mut f = ShaderMaterial::new_gd();
                    f.set_shader(&load::<Shader>("res://shader/fell.gdshader"));
                    f.set_shader_parameter("tuch", &m.get_texture(base_material_3d::TextureParam::ALBEDO).to_variant());
                    f.set_shader_parameter("relief", &m.get_texture(base_material_3d::TextureParam::NORMAL).to_variant());
                    f
                });
                x.set_material_override(&*stoff);
            }
            if l == 2 {
                let mut w = x.duplicate_node();
                w.set_name(&x.get_name().to_string().replace("_2", "_9"));
                w.set_cast_shadows_setting(Wurf::SHADOWS_ONLY);
                sicht(&w, 0., weiten[0].1 + 0.3);
                x.get_parent().unwrap().add_child(&w);
                netze.push(w);
            }
            netze.push(x);
        }
        // Room for every posture. Else Godot measures each piece on the bones, in every picture.
        if let Some(um) = netze.iter().filter_map(|x| x.get_mesh()).map(|m| m.get_aabb()).reduce(|a, b| a.merge(b)) {
            let um = um.grow(um.size.length() * 0.3);
            netze.iter_mut().for_each(|x| x.set_custom_aabb(um));
        }
        // Else a copy would load the whole ark again.
        let mut k = k;
        k.set_scene_file_path("");
        for w in Wuchs::ALLE.into_iter().filter(|w| *w == Wuchs::Gross || !w.name(s).is_empty()) {
            landschaft::atem::atme();
            let v = wache.nimm(k.duplicate_node());
            for x in v.find_children_ex("*").type_("MeshInstance3D").owned(false).done().iter_shared() {
                // KIND_[VARIANT_]STEP
                let name = x.get_name().to_string();
                let teile: Vec<_> = name.split('_').collect();
                if (if teile.len() > 2 { teile[1] } else { "" }) != w.name(s) {
                    x.free();
                }
            }
            aus.insert((s, w), v);
        }
        k.free();
    }
    wache.abloesen();
    aus
}
