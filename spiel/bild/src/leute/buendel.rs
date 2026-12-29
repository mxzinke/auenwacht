//! What the new arrivals bring. Both shoulder straps, the roll and the sack move with the chest.
use super::*;
use crate::merk::Merk;
use std::collections::HashMap;

type Schnitt = ([i32; 11], i32);
thread_local!(static RIEMEN: Merk<HashMap<Schnitt, Gd<ArrayMesh>>> = Merk::default());

pub(super) fn aufbinden(m: &Mensch, t: &Tracht, gestell: &mut Gd<Skeleton3D>, sitz: Sitz) {
    let brust = gestell.find_bone(&format!("{}_chest", sorte(m)));
    if brust < 0 {
        return;
    }
    let mut an = BoneAttachment3D::new_alloc();
    gestell.add_child(&an);
    an.add_to_group("kleid");
    an.set_bone_idx(brust);
    let g = if m.wer == Wer::Kind { 0.62 } else { 1. };
    let ruhe = gestell.get_bone_global_rest(brust);
    let rahmen = Transform3D::new(ruhe.basis.inverse() * g, Vector3::ZERO);
    let rolle = ["tuchrolle_rot", "tuchrolle_blau", "tuchrolle_gold"][t.buendel as usize - 1];
    // Both origins are on the ground. The sack is 22 cm deep, the roll 16 cm.
    // Bed the roll on the broad part of the sack so its gathered mouth is tucked underneath.
    let mantel = t.winter || t.regen;
    let hinten = sitz.ruecken / g;
    // The lower half lies below the flared hem and presses the cape flat.
    let sack = hinten
        + if mantel {
            match m.wer {
                Wer::Mann => 0.037,
                Wer::Frau => 0.021,
                Wer::Kind => 0.067,
            }
        } else {
            0.094
        };
    let bett = if mantel {
        hinten - if m.wer == Wer::Frau { 0.037 } else { 0.015 }
    } else if m.wer == Wer::Frau {
        0.077
    } else {
        0.056
    };
    let rolle_z = bett + 0.075;
    for (name, ort, mass) in
        [("mehl", Vector3::new(0., -0.176, -sack - 0.008), Vector3::new(1.02, 0.8, 0.67)), (rolle, Vector3::new(0., 0.096, -rolle_z), Vector3::new(1.04, 1., 1.))]
    {
        let Some(mesh) = geraet(name) else { continue };
        let mut stueck = MeshInstance3D::new_alloc();
        stueck.set_mesh(&mesh);
        let neigung = if name == "mehl" { Basis::from_axis_angle(Vector3::RIGHT, 0.11) } else { Basis::IDENTITY };
        stueck.set_transform(rahmen * Transform3D::new(neigung * Basis::from_scale(mass), ort));
        sicht(&stueck, 0., 90.);
        an.add_child(&stueck);
    }
    let key = (sitz.schulter, (sitz.ruecken * 1000.).round() as i32);
    let netz = RIEMEN.with_borrow_mut(|formen| formen.entry(key).or_insert_with(|| riemen(sitz.schulter.map(|mm| mm as f32 * 0.001 / g), sack, rolle_z, mantel)).clone());
    let mut band = MeshInstance3D::new_alloc();
    band.set_mesh(&netz);
    band.set_material_override(&lederhaut());
    band.set_transform(rahmen);
    sicht(&band, 0., 46.);
    an.add_child(&band);
}

/// Follow the measured shoulder seam and the face of the coat down to the belt.
/// Both straps are cut together. Each has a narrow edge so it also shows in profile.
fn riemen(profil: [f32; 11], sack: f32, rolle: f32, mantel: bool) -> Gd<ArrayMesh> {
    let mut form = SurfaceTool::new_gd();
    form.begin(mesh::PrimitiveType::TRIANGLES);
    let (x, h) = (profil[0], profil[1]);
    for seite in [-1., 1.] {
        let mut weg = Vec::new();
        let mut punkt = |breite: f32, y: f32, z: f32| weg.push(Vector3::new(seite * breite, y, z));
        let unten = if profil[10] > 0. { profil[10] } else { profil[9] };
        if mantel {
            // Pass under the hem. A hood adds a second layer over the shoulders.
            punkt(x * 0.76, -h * 0.35, unten - 0.125);
            punkt(x * 0.90, -h * 0.22, unten - 0.062);
        } else {
            punkt(x * 0.84, -h * 0.42, unten + 0.006);
            punkt(x * 0.88, -h * 0.32, unten + 0.021);
            punkt(x * 0.95, -h * 0.22, unten + 0.013);
        }
        for i in (0..9).rev() {
            let z = profil[i + 2];
            if z > 0. {
                let tiefe = if mantel && i > 0 {
                    z.max(profil[i + 1]) + 0.009
                } else if mantel {
                    z + 0.009
                } else {
                    z + 0.005
                };
                punkt(x, h * (7. - i as f32) / 8., tiefe);
            }
        }
        punkt(x, h * if mantel { 1.015 } else { 0.973 }, profil[2] * 0.64);
        punkt(x, h + if mantel { 0.011 } else { 0.003 }, 0.024);
        punkt(x, h + if mantel { 0.006 } else { -0.010 }, -0.021);
        // Over the top of the bedding, around its outer half, then down the sack.
        let a = 0.082;
        for i in 0..=6 {
            let winkel = i as f32 * std::f32::consts::PI / 9.;
            punkt(a, 0.177 + 0.085 * winkel.cos(), -rolle - 0.085 * winkel.sin());
        }
        let rand = if seite < 0. { 0.102 } else { 0.094 };
        for (y, r) in [
            (0.063, 0.074),
            (0.023, rand - 0.009),
            (-0.035, rand),
            (-0.105, rand),
            (-0.148, rand - 0.012),
            (-0.174, 0.059),
            (-0.18, 0.025),
            (-0.176, -0.038),
            (-0.15, -0.074),
            (-0.104, -0.09),
        ] {
            punkt(a, y, -sack - r + 0.11 * (y + 0.104));
        }
        let mut vorher: Option<[Vector3; 4]> = None;
        for (i, &p) in weg.iter().enumerate() {
            let v = weg[(i + 1).min(weg.len() - 1)] - weg[i.saturating_sub(1)];
            let n = crate::formen::richtung(Vector3::RIGHT.cross(v), Vector3::BACK) * 0.007;
            let w = Vector3::RIGHT * 0.019;
            let reihe = [p + w + n, p - w + n, p - w - n, p + w - n];
            if let Some(alt) = vorher {
                for j in 0..4 {
                    let k = (j + 1) % 4;
                    for q in [alt[j], alt[k], reihe[k], alt[j], reihe[k], reihe[j]] {
                        form.add_vertex(q);
                    }
                }
            }
            vorher = Some(reihe);
        }
    }
    form.generate_normals();
    form.commit().expect("two shoulder straps")
}
