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
/// One frame for the rectangular pane and the fan of triangles in its arch.
#[derive(Clone, Copy)]
pub struct Scheibe {
    pub mitte: Vector3,
    pub aussen: Vector3,
    laterne: bool,
    folge: f32,
}
pub fn scheiben(n: &zimmerei::Netz) -> Vec<Scheibe> {
    glasflaechen(n).filter(|s| !s.laterne).collect()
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
        (aussen.y.abs() < 0.1).then(|| Scheibe {
            mitte: (p(a) + p(b) + p(c) + p(f)) * 0.25,
            aussen,
            laterne: n.farbe[a as usize][0] > n.farbe[a as usize][2],
            folge: n.folge[a as usize],
        })
    })
}
fn glasdaten(n: &zimmerei::Netz, uv: &mut PackedVector2Array, folge: &mut PackedVector2Array) {
    let rahmen = scheiben(n);
    let mut daten = vec![(Vector2::ZERO, 0.); n.ort.len()];
    for d in n.index.as_chunks::<3>().0 {
        let a = d[0] as usize;
        let p = |i: u32| Vector3::from_array(n.ort[i as usize]);
        let m = (p(d[0]) + p(d[1]) + p(d[2])) / 3.;
        let normal = Vector3::from_array(n.normale[a]);
        let fenster = rahmen.iter().filter(|s| s.aussen.dot(normal) > 0.99).min_by(|s, t| s.mitte.distance_squared_to(m).total_cmp(&t.mitte.distance_squared_to(m)));
        for &i in d {
            let (q, los) = if let Some(s) = fenster.filter(|_| n.farbe[a][0] <= n.farbe[a][2]) {
                let v = p(i) - s.mitte;
                (Vector2::new(v.dot(Vector3::UP.cross(normal)), v.y), s.mitte.dot(Vector3::new(0.319, 0.775, 0.519)).rem_euclid(1.))
            } else {
                (Vector2::from_array(n.uv[i as usize]), -1.)
            };
            daten[i as usize] = (q, los);
        }
    }
    uv.extend(daten.iter().map(|d| d.0));
    folge.extend(daten.iter().zip(&n.folge).map(|(d, f)| Vector2::new(*f, d.1)));
}

// The fractional part leaves the texture layer intact. Mark the lip of each tile.
fn dachkanten(n: &zimmerei::Netz, schicht: f32, folge: &mut PackedVector2Array) {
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
            if glas {
                glasdaten(n, &mut uv, &mut folge);
            } else {
                uv.extend(n.uv.iter().map(|u| Vector2::new(u[0], u[1]) * kachel));
                if matches!(n.stoff, zimmerei::Stoff::Ziegel | zimmerei::Stoff::Schindel) {
                    dachkanten(n, schicht, &mut folge);
                } else {
                    folge.extend(n.folge.iter().map(|&f| Vector2::new(f, schicht)));
                }
            }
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
    schein(&mut mesh, netze, stoffe);
    mesh
}
// One surface shared by the glowing windows and lanterns of each building.
fn schein(mesh: &mut ArrayMesh, netze: &[zimmerei::Netz], stoffe: &Stoffe) {
    let mut ort = PackedVector3Array::new();
    let mut uv = PackedVector2Array::new();
    let mut folge = PackedVector2Array::new();
    let mut index = PackedInt32Array::new();
    for s in netze.iter().filter(|n| n.stoff == zimmerei::Stoff::Glas).flat_map(glasflaechen) {
        let start = ort.len() as i32;
        let x = Vector3::UP.cross(s.aussen);
        let r = if s.laterne { 0.86 } else { 1.45 };
        let mitte = s.mitte + s.aussen * 0.14;
        for (u, v) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            ort.push(mitte + (x * u + Vector3::UP * v) * r);
            uv.push(Vector2::new(u, v));
            folge.push(Vector2::new(s.folge, f32::from(s.laterne)));
        }
        index.extend([0, 2, 1, 0, 3, 2].map(|i| i + start));
    }
    if index.is_empty() {
        return;
    }
    let mut felder = VarArray::new();
    felder.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    felder.set(ArrayType::VERTEX.ord() as usize, &ort.to_variant());
    felder.set(ArrayType::TEX_UV.ord() as usize, &uv.to_variant());
    felder.set(ArrayType::TEX_UV2.ord() as usize, &folge.to_variant());
    felder.set(ArrayType::INDEX.ord() as usize, &index.to_variant());
    mesh.add_surface_from_arrays(PrimitiveType::TRIANGLES, &felder);
    let i = mesh.get_surface_count() - 1;
    mesh.surface_set_material(i, &stoffe.schein);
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
        // Plants throw no shadow while they are gone. The same share as in haus.gdshader.
        let pflanze = |u: f32| if u >= 600. { (((u * 0.5 - 497.5) / 5.).floor() * 0.618 + 0.07).fract() } else { -1. };
        folge.extend(n.folge.iter().zip(&n.uv).map(|(&f, uv)| Vector2::new(f, if n.stoff == zimmerei::Stoff::Tuch || n.stoff == zimmerei::Stoff::Pflanze { pflanze(uv[0]) } else { -1. })));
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
    schein: Gd<ShaderMaterial>,
    schichten: HashMap<&'static str, f32>,
}
impl Stoffe {
    pub fn neu() -> Self {
        let namen = ["balken", "brett", "putz", "bruchstein", "ziegel", "schindel", "tuch", "erde", "stroh"];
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
        let mut schein = ShaderMaterial::new_gd();
        schein.set_shader(&load::<Shader>("res://shader/schein.gdshader"));
        let mut shader = Shader::new_gd();
        shader.set_code(
            "shader_type spatial;
            instance uniform float fortschritt = 1.0;
            instance uniform float bluete : instance_index(4) = 1.0;
            void vertex() {
                if (UV2.x > fortschritt + 0.0005 || UV2.y >= bluete) VERTEX = vec3(0.0);
            }",
        );
        let mut schatten = ShaderMaterial::new_gd();
        schatten.set_shader(&shader);
        Self { haus, glas, schein, schatten, schichten }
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
            Stroh => "stroh",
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
    o
}
