//! What a picture costs that has every corner and every step but paints nothing. Only for measuring.
use godot::classes::{GeometryInstance3D, GpuParticles3D, Material, Mesh, MeshInstance3D, MultiMeshInstance3D, Shader, ShaderMaterial};
use godot::prelude::*;

/// Everything this piece is drawn with.
pub fn stoffe(g: &Gd<GeometryInstance3D>) -> Vec<Gd<Material>> {
    let netz = |m: Option<Gd<Mesh>>| m.map_or(vec![], |m| (0..m.get_surface_count()).filter_map(|i| m.surface_get_material(i)).collect());
    let mut aus: Vec<_> = g.get_material_override().into_iter().collect();
    if let Ok(m) = g.clone().try_cast::<MeshInstance3D>() {
        aus.extend(netz(m.get_mesh()));
        aus.extend((0..m.get_surface_override_material_count()).filter_map(|i| m.get_surface_override_material(i)));
    } else if let Ok(m) = g.clone().try_cast::<MultiMeshInstance3D>() {
        aus.extend(netz(m.get_multimesh().and_then(|m| m.get_mesh())));
    } else if let Ok(p) = g.clone().try_cast::<GpuParticles3D>() {
        aus.extend(netz(p.get_draw_pass_mesh(0)));
    }
    aus
}
pub fn farbe(m: &Gd<Material>) -> Option<Gd<Shader>> {
    m.clone().try_cast::<ShaderMaterial>().ok()?.get_shader()
}
/// The same shader with one grey and no light. Its corners stay where they are, and it is drawn in the same step as before.
/// `ordner`: where it lies. The twin lies nowhere, so what it includes from beside it has to be named in full.
fn grau(code: &str, ordner: &str) -> Option<String> {
    let (a, _) = code.match_indices("void fragment").next()?;
    let auf = a + code[a..].find('{')?;
    let mut tief = 0;
    let zu = auf
        + code[auf..].char_indices().find_map(|(i, c)| {
            tief += (c == '{') as i32 - (c == '}') as i32;
            (tief == 0).then_some(i)
        })?;
    // What is seen through stays in the step for that.
    let durch = if code[auf..zu].contains("ALPHA") { " ALPHA = 1.0;" } else { "" };
    let mut neu = format!("{}{{ ALBEDO = vec3(0.4);{durch} {}", &code[..auf], &code[zu..]);
    let r = neu.find("render_mode").filter(|&r| r < a && code.starts_with("shader_type spatial") | code[..r].contains("shader_type spatial"));
    if !neu.contains("unshaded") {
        neu.insert_str(r? + "render_mode".len(), " unshaded,");
    }
    Some(neu.replace("#include \"", &format!("#include \"{ordner}/")).replace(&format!("\"{ordner}/res://"), "\"res://"))
}
/// The grey twin of a shader stays with it, so that the chip has to learn it only once.
fn zwilling(s: &mut Gd<Shader>) -> Option<Gd<Shader>> {
    if !s.has_meta("grau") {
        let mut neu = Shader::new_gd();
        let ordner = s.get_path().get_base_dir().to_string();
        let mut code = s.get_code().to_string();
        // Ground, water and ice only choose a variant. Both functions are in the neighbouring file.
        if !code.contains("void fragment") {
            let (kopf, datei) = code.trim_end().rsplit_once("#include \"")?;
            let name = datei.strip_suffix('"')?;
            let teil = try_load::<godot::classes::ShaderInclude>(&format!("{ordner}/{name}")).ok()?;
            code = format!("{kopf}{}", teil.get_code());
        }
        neu.set_code(&grau(&code, &ordner)?);
        s.set_meta("grau", &neu.to_variant());
    }
    s.get_meta("grau").try_to().ok()
}
pub fn male(wurzel: Gd<Node>, an: bool) -> usize {
    let (mut n, mut reihe) = (0, vec![wurzel]);
    while let Some(k) = reihe.pop() {
        reihe.extend(k.get_children().iter_shared());
        let Ok(g) = k.try_cast::<GeometryInstance3D>() else { continue };
        for mut m in stoffe(&g).into_iter().filter_map(|m| m.try_cast::<ShaderMaterial>().ok()) {
            if an && !m.has_meta("bunt") {
                let Some(mut bunt) = m.get_shader() else { continue };
                if let Some(neu) = zwilling(&mut bunt) {
                    m.set_meta("bunt", &bunt.to_variant());
                    m.set_shader(&neu);
                    n += 1;
                }
            } else if !an && m.has_meta("bunt") {
                let bunt = m.get_meta("bunt").to::<Gd<Shader>>();
                m.set_shader(&bunt);
                m.remove_meta("bunt");
                n += 1;
            }
        }
    }
    n
}

/// Takes away what is drawn with a shader of that name and leaves the rest of the same mesh: the panes, but not the walls round them.
pub fn leere(wurzel: Gd<Node>, wort: &str, an: bool) -> usize {
    let mut nichts = Shader::new_gd();
    nichts.set_code("shader_type spatial;\nrender_mode unshaded;\nvoid vertex() { POSITION = vec4(0.0, 0.0, 0.0, 1.0); }");
    let (mut n, mut reihe) = (0, vec![wurzel]);
    while let Some(k) = reihe.pop() {
        reihe.extend(k.get_children().iter_shared());
        let Ok(g) = k.try_cast::<GeometryInstance3D>() else { continue };
        for mut m in stoffe(&g).into_iter().filter_map(|m| m.try_cast::<ShaderMaterial>().ok()) {
            if an && !m.has_meta("voll") {
                let Some(voll) = m.get_shader().filter(|s| s.get_path().to_string().contains(wort)) else { continue };
                m.set_meta("voll", &voll.to_variant());
                m.set_shader(&nichts);
                n += 1;
            } else if !an && m.has_meta("voll") {
                let voll = m.get_meta("voll").to::<Gd<Shader>>();
                m.set_shader(&voll);
                m.remove_meta("voll");
                n += 1;
            }
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nur_die_farbe_geht() {
        let alt = "shader_type spatial;\nrender_mode cull_disabled;\nvarying float a;\nvoid vertex() { a = 1.; }\nvoid fragment() { if (a > 2.) { discard; } ALPHA = a; }\nvoid light() {}\n";
        let neu = grau(alt, "res://natur").unwrap();
        assert!(neu.contains("render_mode unshaded, cull_disabled;") && neu.contains("a = 1.;") && !neu.contains("discard"));
        assert!(neu.contains("ALPHA = 1.0; }\nvoid light() {}"));
        assert!(grau("shader_type spatial;\n#include \"x\"", "").is_none());
        let neu = grau("shader_type spatial;\n#include \"res://a/x\"\n#include \"y\"\nrender_mode unshaded;\nvoid fragment() {}", "res://natur").unwrap();
        assert!(neu.contains("#include \"res://a/x\"\n#include \"res://natur/y\"\n"));
    }
}
