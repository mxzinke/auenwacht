//! From plain numbers to shapes and materials of Godot.
use godot::classes::mesh::{ArrayType, PrimitiveType};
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
    // Glass needs its own shader. Everything else shares one texture array.
    for glas in [false, true] {
        let mut ort = PackedVector3Array::new();
        let mut normal = PackedVector3Array::new();
        let mut tangent = PackedFloat32Array::new();
        let mut uv = PackedVector2Array::new();
        let mut folge = PackedVector2Array::new();
        let mut farbe = PackedColorArray::new();
        let mut index = PackedInt32Array::new();
        for n in netze.iter().filter(|n| !n.index.is_empty() && (n.stoff == zimmerei::Stoff::Glas) == glas) {
            let (schicht, kachel) = stoffe.schicht(n.stoff);
            let start = ort.len() as i32;
            ort.extend(n.ort.iter().map(|p| Vector3::new(p[0], p[1], p[2])));
            normal.extend(n.normale.iter().map(|p| Vector3::new(p[0], p[1], p[2])));
            tangent.extend_array(&tangenten(&n.ort, &n.normale, &n.uv, &n.index));
            uv.extend(n.uv.iter().map(|u| Vector2::new(u[0], u[1]) * kachel));
            folge.extend(n.folge.iter().map(|&f| Vector2::new(f, schicht)));
            farbe.extend(n.farbe.iter().map(|c| Color::from_rgba(c[0] / 3., c[1] / 3., c[2] / 3., c[3])));
            // Godot sees the front where the corners run clockwise.
            index.extend(n.index.chunks_exact(3).flat_map(|d| [start + d[0] as i32, start + d[2] as i32, start + d[1] as i32]));
        }
        if index.is_empty() {
            continue;
        }
        let mut felder = VarArray::new();
        felder.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
        for (k, v) in [
            (ArrayType::VERTEX, ort.to_variant()),
            (ArrayType::NORMAL, normal.to_variant()),
            (ArrayType::TANGENT, tangent.to_variant()),
            (ArrayType::TEX_UV, uv.to_variant()),
            (ArrayType::TEX_UV2, folge.to_variant()),
            (ArrayType::COLOR, farbe.to_variant()),
            (ArrayType::INDEX, index.to_variant()),
        ] {
            felder.set(k.ord() as usize, &v);
        }
        mesh.add_surface_from_arrays(PrimitiveType::TRIANGLES, &felder);
        let i = mesh.get_surface_count() - 1;
        mesh.surface_set_material(i, if glas { &stoffe.glas } else { &stoffe.haus });
    }
    mesh
}
// The silhouette only needs positions and build order, across all materials.
pub fn schatten(netze: &[zimmerei::Netz], stoffe: &Stoffe) -> Gd<ArrayMesh> {
    let mut mesh = ArrayMesh::new_gd();
    let mut ort = PackedVector3Array::new();
    let mut folge = PackedVector2Array::new();
    let mut index = PackedInt32Array::new();
    for n in netze.iter().filter(|n| !n.index.is_empty()) {
        let start = ort.len() as i32;
        ort.extend(n.ort.iter().map(|p| Vector3::new(p[0], p[1], p[2])));
        folge.extend(n.folge.iter().map(|&f| Vector2::new(f, 0.)));
        index.extend(n.index.chunks_exact(3).flat_map(|d| [start + d[0] as i32, start + d[2] as i32, start + d[1] as i32]));
        if n.stoff == zimmerei::Stoff::Glas {
            index.extend(n.index.iter().map(|&i| start + i as i32));
        }
    }
    if !index.is_empty() {
        let mut felder = VarArray::new();
        felder.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
        felder.set(ArrayType::VERTEX.ord() as usize, &ort.to_variant());
        felder.set(ArrayType::TEX_UV2.ord() as usize, &folge.to_variant());
        felder.set(ArrayType::INDEX.ord() as usize, &index.to_variant());
        mesh.add_surface_from_arrays(PrimitiveType::TRIANGLES, &felder);
        mesh.surface_set_material(0, &stoffe.schatten);
    }
    mesh
}
pub struct Stoffe {
    schatten: Gd<ShaderMaterial>,
    haus: Gd<ShaderMaterial>,
    glas: Gd<ShaderMaterial>,
    schichten: HashMap<&'static str, f32>,
}
impl Stoffe {
    pub fn neu() -> Self {
        let namen = ["balken", "brett", "putz", "bruchstein", "ziegel", "schindel", "tuch", "erde"];
        let mut haus = ShaderMaterial::new_gd();
        haus.set_shader(&load::<Shader>("res://shader/haus.gdshader"));
        for (feld, ende) in [("bild", ""), ("bild_n", "_n"), ("bild_r", "_r")] {
            let bilder = namen
                .iter()
                .map(|n| {
                    let pfad = format!("res://stoffe/{n}{ende}.png");
                    load::<Texture2D>(&pfad).get_image().expect(&pfad)
                })
                .collect::<Array<_>>();
            let mut lagen = Texture2DArray::new_gd();
            assert_eq!(lagen.create_from_images(&bilder), godot::global::Error::OK, "{feld}");
            haus.set_shader_parameter(feld, &lagen.to_variant());
        }
        let schichten = namen.into_iter().enumerate().map(|(i, n)| (n, i as f32)).collect();
        let mut glas = ShaderMaterial::new_gd();
        glas.set_shader(&load::<Shader>("res://shader/glas.gdshader"));
        let mut shader = Shader::new_gd();
        shader.set_code(
            "shader_type spatial;
            instance uniform float fortschritt = 1.0;
            void vertex() {
                if (UV2.x > fortschritt + 0.0005) VERTEX = vec3(0.0);
            }",
        );
        let mut schatten = ShaderMaterial::new_gd();
        schatten.set_shader(&shader);
        Self { haus, glas, schatten, schichten }
    }
    fn schicht(&self, s: zimmerei::Stoff) -> (f32, f32) {
        use zimmerei::Stoff::*;
        let name = match s {
            Balken => "balken",
            Brett => "brett",
            Putz => "putz",
            Bruchstein => "bruchstein",
            Ziegel => "ziegel",
            Schindel => "schindel",
            Glas => return (0., 1.),
            Tuch | Pflanze => "tuch",
            Eisen | Erde => "erde",
        };
        (self.schichten[name], if matches!(s, Ziegel | Schindel) { 1. } else { 0.5 })
    }
}
pub fn sicht<T: Inherits<GeometryInstance3D>>(k: &Gd<T>, von: f32, bis: f32) {
    let mut k = k.clone().upcast::<GeometryInstance3D>();
    k.set_visibility_range_begin(von);
    k.set_visibility_range_end(bis);
}
