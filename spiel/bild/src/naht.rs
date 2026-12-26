//! Sews body, head, hat and cape of somebody into one mesh for the distances at which nobody tells them apart:
//! one draw and one pass over the bones instead of up to six.
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::{ArrayMesh, Mesh, RenderingServer};
use godot::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;

/// A piece in plain numbers. Four bones to every corner.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Teil {
    ort: Vec<Vector3>,
    normal: Vec<Vector3>,
    tangent: Vec<f32>,
    farbe: Vec<Color>,
    uv: Vec<Vector2>,
    uv2: Vec<Vector2>,
    knochen: Vec<i32>,
    gewicht: Vec<f32>,
    index: Vec<i32>,
    /// Fewer faces from afar, by the length of edge that may get lost.
    grob: Vec<(f32, Vec<i32>)>,
}
impl Teil {
    pub fn lies(mesh: &Gd<Mesh>) -> Option<Self> {
        let f = mesh.surface_get_arrays(0);
        fn hol<T: FromGodot>(f: &VarArray, k: ArrayType) -> Option<T> {
            f.get(k.ord() as usize)?.try_to::<T>().ok()
        }
        let mut t = Self {
            ort: hol::<PackedVector3Array>(&f, ArrayType::VERTEX)?.to_vec(),
            normal: hol::<PackedVector3Array>(&f, ArrayType::NORMAL)?.to_vec(),
            tangent: hol::<PackedFloat32Array>(&f, ArrayType::TANGENT)?.to_vec(),
            farbe: hol::<PackedColorArray>(&f, ArrayType::COLOR)?.to_vec(),
            uv: hol::<PackedVector2Array>(&f, ArrayType::TEX_UV)?.to_vec(),
            uv2: hol::<PackedVector2Array>(&f, ArrayType::TEX_UV2)?.to_vec(),
            knochen: hol::<PackedInt32Array>(&f, ArrayType::BONES)?.to_vec(),
            gewicht: hol::<PackedFloat32Array>(&f, ArrayType::WEIGHTS)?.to_vec(),
            index: hol::<PackedInt32Array>(&f, ArrayType::INDEX)?.to_vec(),
            grob: vec![],
        };
        let n = t.ort.len();
        if t.knochen.len() != 4 * n || t.gewicht.len() != 4 * n || [t.normal.len(), t.farbe.len(), t.uv.len(), t.uv2.len()] != [n; 4] {
            return None;
        }
        let lage = RenderingServer::singleton().mesh_get_surface(mesh.get_rid(), 0);
        for l in lage.get("lods").and_then(|l| l.try_to::<VarArray>().ok()).into_iter().flat_map(|l| l.iter_shared().collect::<Vec<_>>()) {
            let Ok(l) = l.try_to::<VarDictionary>() else { continue };
            let (Some(weit), Some(daten)) = (l.get("edge_length").and_then(|w| w.try_to::<f32>().ok()), l.get("index_data").and_then(|d| d.try_to::<PackedByteArray>().ok()))
            else {
                continue;
            };
            let b = daten.as_slice();
            // Two bytes to a corner as long as they suffice.
            let i = if n <= 65536 {
                b.as_chunks::<2>().0.iter().map(|b| u16::from_le_bytes(*b) as i32).collect()
            } else {
                b.as_chunks::<4>().0.iter().map(|b| i32::from_le_bytes(*b)).collect()
            };
            t.grob.push((weit, i));
        }
        t.grob.sort_by(|a, b| a.0.total_cmp(&b.0));
        Some(t)
    }
    /// The faces when edges up to `weit` may get lost.
    fn stufe(&self, weit: f32) -> &[i32] {
        self.grob.iter().rev().find(|g| g.0 <= weit).map_or(&self.index, |g| &g.1)
    }
    /// What is painted in one colour comes in another, as `kopf_alt` does it in the shader.
    fn faerbe(&mut self, alt: Vector3, neu: Vector3) {
        for (c, uv) in self.farbe.iter_mut().zip(&self.uv) {
            if uv.y <= 0.75 && Vector3::new(c.r, c.g, c.b).distance_to(alt) < 0.02 {
                *c = Color::from_rgba(c.r * neu.x, c.g * neu.y, c.b * neu.z, c.a);
            }
        }
    }
}
/// The first piece may be dyed, so only that one keeps its marks for the dye.
fn naehe(teile: &[Teil]) -> Teil {
    let mut aus = Teil::default();
    aus.grob = teile[0].grob.iter().map(|g| (g.0, vec![])).collect();
    for (k, t) in teile.iter().enumerate() {
        let ab = aus.ort.len() as i32;
        for g in &mut aus.grob {
            g.1.extend(t.stufe(g.0).iter().map(|i| i + ab));
        }
        aus.index.extend(t.index.iter().map(|i| i + ab));
        aus.ort.extend(&t.ort);
        aus.normal.extend(&t.normal);
        aus.tangent.extend(&t.tangent);
        aus.farbe.extend(&t.farbe);
        aus.uv.extend(&t.uv);
        aus.uv2.extend(t.uv2.iter().map(|u| if k == 0 { *u } else { Vector2::ZERO }));
        aus.knochen.extend(&t.knochen);
        aus.gewicht.extend(&t.gewicht);
    }
    aus
}
fn netz(t: &Teil) -> Gd<Mesh> {
    let mut f = VarArray::new();
    f.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    let mut setze = |k: ArrayType, v: Variant| f.set(k.ord() as usize, &v);
    setze(ArrayType::VERTEX, PackedVector3Array::from(&t.ort[..]).to_variant());
    setze(ArrayType::NORMAL, PackedVector3Array::from(&t.normal[..]).to_variant());
    setze(ArrayType::TANGENT, PackedFloat32Array::from(&t.tangent[..]).to_variant());
    setze(ArrayType::COLOR, PackedColorArray::from(&t.farbe[..]).to_variant());
    setze(ArrayType::TEX_UV, PackedVector2Array::from(&t.uv[..]).to_variant());
    setze(ArrayType::TEX_UV2, PackedVector2Array::from(&t.uv2[..]).to_variant());
    setze(ArrayType::BONES, PackedInt32Array::from(&t.knochen[..]).to_variant());
    setze(ArrayType::WEIGHTS, PackedFloat32Array::from(&t.gewicht[..]).to_variant());
    setze(ArrayType::INDEX, PackedInt32Array::from(&t.index[..]).to_variant());
    let mut grob = VarDictionary::new();
    for (weit, i) in &t.grob {
        grob.set(*weit, &PackedInt32Array::from(&i[..]));
    }
    let mut m = ArrayMesh::new_gd();
    m.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &f).lods(&grob).done();
    m.upcast()
}
/// So many different people may be sewn before those nobody wears any more are thrown out.
const VIELE: usize = 260;
#[derive(Default)]
pub struct Naht {
    teile: HashMap<String, Teil>,
    fertig: RefCell<HashMap<String, Gd<Mesh>>>,
}
impl Naht {
    pub fn dazu(&mut self, name: &str, mesh: &Gd<Mesh>) {
        if let Some(t) = Teil::lies(mesh) {
            self.teile.insert(name.to_string(), t);
        }
    }
    /// All of it in one, the head dyed from one colour to another if it wears a hood. None if a piece is missing here.
    pub fn eins(&self, namen: &[String], gugel: Option<(usize, Vector3, Vector3)>) -> Option<Gd<Mesh>> {
        let k = format!("{}{}", namen.join("+"), gugel.map_or(String::new(), |g| format!("*{},{},{}", g.2.x, g.2.y, g.2.z)));
        if let Some(m) = self.fertig.borrow().get(&k) {
            return Some(m.clone());
        }
        let mut teile = namen.iter().map(|n| self.teile.get(n).cloned()).collect::<Option<Vec<_>>>()?;
        if let Some((i, alt, neu)) = gugel {
            teile.get_mut(i)?.faerbe(alt, neu);
        }
        let m = netz(&naehe(&teile));
        let mut fertig = self.fertig.borrow_mut();
        if fertig.len() >= VIELE {
            fertig.retain(|_, m| m.get_reference_count() > 1);
        }
        fertig.insert(k, m.clone());
        Some(m)
    }
}
#[cfg(test)]
mod proben {
    use super::*;
    fn teil(x: f32, grob: &[(f32, usize)]) -> Teil {
        let e = |i: i32| Vector3::new(x + i as f32, 0., 0.);
        Teil {
            ort: (0..4).map(e).collect(),
            normal: vec![Vector3::UP; 4],
            tangent: vec![1.; 16],
            farbe: vec![Color::from_rgba(0.2, 0.4, 0.6, 1.); 4],
            uv: vec![Vector2::new(0., 0.1), Vector2::new(0., 0.9), Vector2::ZERO, Vector2::ZERO],
            uv2: vec![Vector2::new(1., 0.); 4],
            knochen: vec![0; 16],
            gewicht: vec![0.25; 16],
            index: vec![0, 1, 2, 1, 2, 3],
            grob: grob.iter().map(|&(w, n)| (w, vec![0, 1, 2].repeat(n))).collect(),
        }
    }
    #[test]
    fn genaeht_fehlt_keine_ecke() {
        let (a, b) = (teil(0., &[(0.1, 1)]), teil(10., &[(0.05, 1), (0.2, 0)]));
        let n = naehe(&[a.clone(), b.clone()]);
        assert_eq!(n.ort.len(), 8);
        assert_eq!(&n.index[6..], [4, 5, 6, 5, 6, 7]);
        assert_eq!((n.uv2[3], n.uv2[4]), (Vector2::new(1., 0.), Vector2::ZERO), "nur der Leib wird gefärbt");
        assert_eq!(n.grob, [(0.1, vec![0, 1, 2, 4, 5, 6])]);
        assert_eq!([n.knochen.len(), n.gewicht.len(), n.tangent.len()], [32; 3]);
    }
    #[test]
    fn die_gugel_wird_gefaerbt_und_die_haut_nicht() {
        let mut t = teil(0., &[]);
        t.farbe[2] = Color::from_rgb(0.9, 0.9, 0.9);
        t.faerbe(Vector3::new(0.2, 0.4, 0.6), Vector3::new(2., 1., 0.5));
        assert_eq!(t.farbe[0], Color::from_rgba(0.4, 0.4, 0.3, 1.));
        assert_eq!(t.farbe[1], Color::from_rgba(0.2, 0.4, 0.6, 1.));
        assert_eq!(t.farbe[2], Color::from_rgb(0.9, 0.9, 0.9));
    }
}
