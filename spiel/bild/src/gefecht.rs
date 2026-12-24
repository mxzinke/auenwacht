//! Keep the animation on the same clock as the contact, including after loading.
use super::{Buch, Clip, Figur, Haltung, Mensch, Tun, Welt, Wirkung, sorte};
use godot::classes::*;
use godot::prelude::*;
use regeln::abstand;

pub(super) fn zeit(m: &Mensch, c: &Clip, anteil: f32, blut: bool, clip: &str) -> Option<f32> {
    let t = m.seit + anteil * regeln::SCHRITT;
    let u = match m.haltung {
        Haltung::Schlag | Haltung::Abwehr | Haltung::Getroffen if m.gegner.is_some() => regeln::kampf::schlagzeit(m.seit, anteil, c.treffer.first().copied().unwrap_or(0.55)),
        Haltung::Schuss => {
            let los = c.treffer.first().copied().unwrap_or(regeln::kampf::LOSLASSEN);
            if matches!(m.plan.front(), Some(Tun::Tu(_, _, Wirkung::Pfeil(_)))) { t * los / regeln::kampf::LOSLASSEN } else { los + t }
        }
        Haltung::Getroffen => t + 0.55,
        Haltung::Tot if !blut && (1.1..2.8).contains(&t) => {
            let u = (t - 1.1) / 1.7;
            c.dauer * if clip.ends_with("aufrappeln") { u } else { 1. - u }
        }
        Haltung::Tot if blut || t < 1.1 => t,
        _ => return None,
    };
    Some(u.min((c.dauer - 0.001).max(0.)))
}

pub(super) fn clip(m: &Mensch, blut: bool, buch: &Buch) -> Option<String> {
    let name = match m.haltung {
        Haltung::Tot if !blut && m.seit >= 2.8 => "krank",
        Haltung::Tot if !blut && m.seit >= 1.1 => "aufrappeln",
        Haltung::Tot if m.bahre.as_ref().is_some_and(|b| b.hub > 0.) => "bahre_liegen",
        Haltung::Gehen if blut && matches!(m.plan.front(), Some(Tun::Tu(_, _, Wirkung::Bahre(_)))) => "bahre",
        Haltung::Frieren if matches!(m.plan.front(), Some(Tun::Tu(_, _, Wirkung::Ducken(..)))) => "jaeten",
        Haltung::Abwehr if m.stich => "abwehr_stoss",
        _ => return None,
    };
    let clip = format!("{}_{name}", sorte(m));
    buch.clips.contains_key(&clip).then_some(clip)
}

fn tragbett() -> Gd<Node3D> {
    if let Some(mesh) = super::geraet("bahre") {
        let mut bett = MeshInstance3D::new_alloc();
        bett.set_mesh(&mesh);
        return bett.upcast();
    }
    let mut bett = Node3D::new_alloc();
    for (x, mass, farbe) in [
        (0., Vector3::new(0.68, 0.055, 1.96), Color::from_rgb(0.55, 0.43, 0.29)),
        (-0.35, Vector3::new(0.055, 0.07, 2.72), Color::from_rgb(0.28, 0.17, 0.09)),
        (0.35, Vector3::new(0.055, 0.07, 2.72), Color::from_rgb(0.28, 0.17, 0.09)),
    ] {
        let mut holz = BoxMesh::new_gd();
        holz.set_size(mass);
        let mut stoff = StandardMaterial3D::new_gd();
        stoff.set_albedo(farbe);
        let mut teil = MeshInstance3D::new_alloc();
        teil.set_material_override(&stoff);
        teil.set_mesh(&holz);
        teil.set_position(Vector3::new(x, -0.037, 0.));
        bett.add_child(&teil);
    }
    bett
}

pub(super) fn lage(f: &mut Figur, m: &Mensch, welt: &Welt, blut: bool, anteil: f32, p: &mut Vector3, blick: &mut f32, buch: &Buch) {
    let Some(b) = &m.bahre else { return };
    let oben = blut && b.hub > 0.;
    if oben && f.bahre.is_none() {
        let bett = tragbett();
        f.knoten.add_child(&bett);
        f.bahre = Some(bett);
    }
    let mitte = regeln::leute::Bahre::MITTE;
    // The fallen lies with the feet at the mark. On the stretcher the clip is centred, and the shift fades like the clip.
    let auf = if f.clip.ends_with("bahre_liegen") { (f.seit / 0.28).min(1.) } else { 0. };
    let versatz = if !blut || m.ort == b.ursprung { 0. } else { mitte * (1. - auf) };
    if let Some(bett) = &mut f.bahre {
        bett.set_visible(oben);
        bett.set_position(Vector3::new(0., 0., -versatz));
    }
    if blut {
        let y = p.y;
        if b.helfer.is_some() && b.hub < 1. && abstand(m.ort, b.mitte()) < 0.1 {
            // Until the lift nothing about the fallen moves. Then the body turns with the poles.
            let bogen = (m.blick - b.blick + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            let u = b.hub * b.hub * (3. - 2. * b.hub);
            *blick = b.blick + bogen * u;
            (p.x, p.z) = (m.ort[0], m.ort[1]);
        }
        p.y = y + 0.8 * b.hub;
        p.x += blick.sin() * versatz;
        p.z += blick.cos() * versatz;
        return;
    }
    let mut o = b.ursprung;
    *blick = b.blick;
    let mut rest = (m.seit + anteil * regeln::SCHRITT - 2.8).max(0.) * 0.57;
    for &z in &b.weg {
        let d = regeln::abstand(z, o);
        if d < 0.01 {
            continue;
        }
        if rest > 0. {
            *blick = (z[0] - o[0]).atan2(z[1] - o[1]);
        }
        if rest < d {
            for i in 0..2 {
                o[i] += (z[i] - o[i]) * rest / d;
            }
            break;
        }
        o = z;
        rest -= d;
    }
    *p = Vector3::new(o[0], welt.land.y(o), o[1]);
}
