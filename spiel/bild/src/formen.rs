//! From plain numbers to shapes and materials of Godot.
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::rendering_server::ArrayFormat;
use godot::classes::*;
use godot::prelude::*;
use std::collections::HashMap;

pub fn lade<T: Inherits<Resource>>(pfad: &str) -> Option<Gd<T>> {
    ResourceLoader::singleton().exists(pfad).then(|| try_load::<T>(pfad).ok()).flatten()
}
/// Our angles run from +z towards +x, like those of the rules.
pub fn lage(ort: [f32; 2], y: f32, dreh: f32) -> Transform3D {
    Transform3D::new(Basis::from_axis_angle(Vector3::UP, dreh), Vector3::new(ort[0], y, ort[1]))
}
/// Directions of the wood grain for the relief of the materials.
fn tangenten(ort: &[[f32; 3]], normale: &[[f32; 3]], uv: &[[f32; 2]], index: &[u32]) -> PackedFloat32Array {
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
    let mut aus = PackedFloat32Array::new();
    aus.resize(ort.len() * 4);
    for (i, z) in aus.as_mut_slice().chunks_exact_mut(4).enumerate() {
        let n = v(normale[i]);
        let mut x = t[i] - n * n.dot(t[i]);
        if x.length_squared() < 1e-12 {
            x = if n.y.abs() < 0.9 { Vector3::UP.cross(n) } else { Vector3::RIGHT.cross(n) };
        }
        let x = x.normalized();
        let w = if n.cross(x).dot(b[i]) < 0. { 1. } else { -1. };
        z.copy_from_slice(&[x.x, x.y, x.z, w]);
    }
    aus
}
pub fn netz(netze: &[zimmerei::Netz], stoffe: &Stoffe) -> Gd<ArrayMesh> {
    let mut mesh = ArrayMesh::new_gd();
    for n in netze.iter().filter(|n| !n.index.is_empty()) {
        let mut felder = VarArray::new();
        felder.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
        let v3 = |a: &[[f32; 3]]| a.iter().map(|p| Vector3::new(p[0], p[1], p[2])).collect::<PackedVector3Array>();
        let mut setze = |k: ArrayType, v: Variant| felder.set(k.ord() as usize, &v);
        setze(ArrayType::VERTEX, v3(&n.ort).to_variant());
        setze(ArrayType::NORMAL, v3(&n.normale).to_variant());
        setze(ArrayType::TANGENT, tangenten(&n.ort, &n.normale, &n.uv, &n.index).to_variant());
        setze(ArrayType::TEX_UV, n.uv.iter().map(|u| Vector2::new(u[0], u[1])).collect::<PackedVector2Array>().to_variant());
        setze(ArrayType::TEX_UV2, n.folge.iter().map(|&f| Vector2::new(f, 0.)).collect::<PackedVector2Array>().to_variant());
        setze(ArrayType::COLOR, n.farbe.iter().map(|c| Color::from_rgba(c[0] / 3., c[1] / 3., c[2] / 3., c[3])).collect::<PackedColorArray>().to_variant());
        // Godot sees the front where the corners run clockwise.
        let index: PackedInt32Array = n.index.chunks_exact(3).flat_map(|d| [d[0] as i32, d[2] as i32, d[1] as i32]).collect();
        setze(ArrayType::INDEX, index.to_variant());
        mesh.add_surface_from_arrays(PrimitiveType::TRIANGLES, &felder);
        let i = mesh.get_surface_count() - 1;
        mesh.surface_set_material(i, stoffe.material(n.stoff));
    }
    let _ = ArrayFormat::VERTEX;
    mesh
}
pub struct Stoffe(HashMap<&'static str, Gd<ShaderMaterial>>);
impl Stoffe {
    pub fn neu() -> Self {
        let haus = load::<Shader>("res://shader/haus.gdshader");
        let mut alle = HashMap::new();
        for n in ["balken", "brett", "putz", "bruchstein", "ziegel", "schindel", "tuch", "erde"] {
            let mut m = ShaderMaterial::new_gd();
            m.set_shader(&haus);
            for (feld, ende) in [("bild", ""), ("bild_n", "_n"), ("bild_r", "_r")] {
                if let Some(t) = lade::<Texture2D>(&format!("res://stoffe/{n}{ende}.png")) {
                    m.set_shader_parameter(feld, &t.to_variant());
                }
            }
            m.set_shader_parameter("kachel", &(if matches!(n, "ziegel" | "schindel") { 1f32 } else { 0.5 }).to_variant());
            alle.insert(n, m);
        }
        let mut g = ShaderMaterial::new_gd();
        g.set_shader(&load::<Shader>("res://shader/glas.gdshader"));
        alle.insert("glas", g);
        Self(alle)
    }
    fn material(&self, s: zimmerei::Stoff) -> &Gd<ShaderMaterial> {
        use zimmerei::Stoff::*;
        &self.0[match s {
            Balken => "balken",
            Brett => "brett",
            Putz => "putz",
            Bruchstein => "bruchstein",
            Ziegel => "ziegel",
            Schindel => "schindel",
            Glas => "glas",
            Tuch | Pflanze => "tuch",
            Eisen | Erde => "erde",
        }]
    }
}
pub fn sicht<T: Inherits<GeometryInstance3D>>(k: &Gd<T>, von: f32, bis: f32) {
    let mut k = k.clone().upcast::<GeometryInstance3D>();
    k.set_visibility_range_begin(von);
    k.set_visibility_range_end(bis);
}
