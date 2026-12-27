//! Sheets over whatever must stay dry and lies in the open. They are pulled over when it rains or snows and taken off after it.
use super::*;
use godot::classes::mesh::{ArrayType as A, PrimitiveType};

/// What spoils in the wet. One line more, and it gets its sheet.
pub(super) fn empfindlich(w: Ware) -> bool {
    matches!(w, Ware::Korn | Ware::Mehl | Ware::Brot | Ware::Salz | Ware::Tuch | Ware::Wolle | Ware::Werkzeug | Ware::Waffen)
}
/// Over the pile whose things stand in these boxes, down to the ground on all four sides.
pub(super) fn ueber(dinge: &[(Transform3D, Aabb)], blick: Basis, boden: impl Fn(f32, f32) -> f32) -> Option<Transform3D> {
    let heim = blick.transposed();
    let k = dinge.iter().map(|(t, k)| Transform3D::new(heim, Vector3::ZERO) * *t * *k).reduce(|a, b| a.merge(b))?;
    let weit = k.size + Vector3::new(0.32, 0., 0.32);
    let mitte = blick * (k.position + k.size / 2.);
    let ecken = [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]].map(|[x, z]| mitte + blick * Vector3::new(x * weit.x, 0., z * weit.z));
    let unten = ecken.iter().map(|e| boden(e.x, e.z)).fold(f32::MAX, f32::min);
    let hoch = k.position.y + k.size.y + 0.09 - unten;
    Some(Transform3D::new(blick * Basis::from_scale(Vector3::new(weit.x, hoch, weit.z)), Vector3::new(mitte.x, unten, mitte.z)))
}
/// The sheet one metre wide, deep and high, with two cords across it and four stones on its hem.
pub(super) fn tuch() -> Gd<ArrayMesh> {
    const LEINEN: (f32, Vector3) = (4., Vector3::new(0.215, 0.165, 0.088));
    const SEIL: (f32, Vector3) = (6., Vector3::new(0.19, 0.115, 0.05));
    const STEIN: (f32, Vector3) = (14., Vector3::new(0.17, 0.16, 0.145));
    // Close together where it bends.
    const REIHE: [f32; 15] = [-1.1, -1.02, -0.96, -0.9, -0.83, -0.7, -0.35, 0., 0.35, 0.7, 0.83, 0.9, 0.96, 1.02, 1.1];
    let flaeche = |s: f32, t: f32| {
        let d = (s.abs().powi(8) + t.abs().powi(8)).powf(0.125);
        let f = ((d - 0.78) / 0.31).clamp(0., 1.);
        let ab = f * f * (3. - 2. * f);
        // Folds down the sides, dents on top.
        let falte = (t.atan2(s) * 11. + 1.3 * (s * 3.1).sin()).sin();
        let r = 0.48 * (1. + 0.075 * ab * falte);
        let y = 1. - ab - 0.045 * (1. - ab) * (1. + (s * 5.3 + 0.7).sin() * (t * 4.1 - 0.4).cos()) + 0.03 * ab * (1. + falte);
        Vector3::new(s * r, y, t * r)
    };
    let (mut ort, mut normal, mut uv, mut lage, mut farbe, mut index) = (vec![], vec![], vec![], vec![], vec![], Vec::<u32>::new());
    let mut ecke = |p: Vector3, n: Vector3, u: [f32; 2], (l, c): (f32, Vector3)| {
        ort.push(p.to_array());
        normal.push(n.to_array());
        uv.push(u);
        lage.push(Vector2::new(l, 0.));
        let hell = 0.72 + 0.28 * p.y.clamp(0., 1.);
        farbe.push(Color::from_rgba(c.x, c.y, c.z, hell));
        ort.len() as u32 - 1
    };
    let mut vier = |a: u32, b: u32, c: u32, d: u32| index.extend([a, b, c, a, c, d]);
    let steil = |s: f32, t: f32| crate::formen::richtung((flaeche(s, t + 0.02) - flaeche(s, t - 0.02)).cross(flaeche(s + 0.02, t) - flaeche(s - 0.02, t)), Vector3::UP);
    let n = REIHE.len();
    let netz: Vec<_> = (0..n * n)
        .map(|i| {
            let (s, t) = (REIHE[i % n], REIHE[i / n]);
            ecke(flaeche(s, t), steil(s, t), [s * 1.1, t * 1.1], LEINEN)
        })
        .collect();
    for i in (0..n * (n - 1)).filter(|i| i % n < n - 1) {
        vier(netz[i], netz[i + 1], netz[i + n + 1], netz[i + n]);
    }
    for s in [-0.42, 0.45] {
        let seil: Vec<_> =
            REIHE.iter().flat_map(|&t| [-0.022, 0.022].map(|b| (s + b, t))).map(|(s, t)| ecke(flaeche(s, t) + steil(s, t) * 0.012, steil(s, t), [s * 8., t * 3.], SEIL)).collect();
        for k in seil.windows(4).step_by(2) {
            vier(k[0], k[1], k[3], k[2]);
        }
    }
    for (k, [x, z]) in [[-0.43, -0.49], [0.45, -0.48], [0.41, 0.5], [-0.46, 0.49]].into_iter().enumerate() {
        let (mitte, r) = (Vector3::new(x, 0.03, z), 0.062 + 0.012 * (k % 3) as f32);
        let ring = |r: f32, y: f32, i: usize| {
            let (s, c) = ((i % 6) as f32 * 1.047 + k as f32).sin_cos();
            let v = Vector3::new(c * r * (1. + 0.25 * (i * 5 % 3) as f32), y, s * r);
            (mitte + v, crate::formen::richtung(v, Vector3::UP))
        };
        let mut reihe = |r: f32, y: f32| -> Vec<u32> { (0..=6).map(|i| ring(r, y, i)).enumerate().map(|(i, (p, n))| ecke(p, n, [i as f32 * 0.06, y], STEIN)).collect() };
        let (a, b, c) = (reihe(r, -0.05), reihe(r * 0.85, 0.06), reihe(0.01, 0.09));
        for i in 0..6 {
            vier(a[i], a[i + 1], b[i + 1], b[i]);
            vier(b[i], b[i + 1], c[i + 1], c[i]);
        }
    }
    let tangenten = crate::formen::tangenten(&ort, &normal, &uv, &index);
    let v3 = |v: Vec<[f32; 3]>| PackedVector3Array::from(v.into_iter().map(Vector3::from_array).collect::<Vec<_>>());
    let mut daten = VarArray::new();
    daten.resize(A::MAX.ord() as usize, &Variant::nil());
    for (art, werte) in [
        (A::VERTEX, v3(ort).to_variant()),
        (A::NORMAL, v3(normal).to_variant()),
        (A::TANGENT, PackedFloat32Array::from(tangenten).to_variant()),
        (A::COLOR, PackedColorArray::from(farbe).to_variant()),
        (A::TEX_UV, PackedVector2Array::from(uv.into_iter().map(|u| Vector2::new(u[0], u[1])).collect::<Vec<_>>()).to_variant()),
        (A::TEX_UV2, PackedVector2Array::from(lage).to_variant()),
        (A::INDEX, PackedInt32Array::from(index.into_iter().map(|i| i as i32).collect::<Vec<_>>()).to_variant()),
    ] {
        daten.set(art.ord() as usize, &werte);
    }
    let mut m = ArrayMesh::new_gd();
    m.add_surface_from_arrays(PrimitiveType::TRIANGLES, &daten);
    m.surface_set_material(0, lade::<ShaderMaterial>("res://stoffe/ding.tres").as_ref());
    m
}
