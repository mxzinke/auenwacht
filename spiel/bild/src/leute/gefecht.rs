//! Keep the animation on the same clock as the contact, including after loading.
use super::{Buch, Clip, Figur, Haeuser, Haltung, Mensch, Tun, Welt, Wirkung, sorte};
use godot::classes::*;
use godot::prelude::*;

pub(super) fn zeit(m: &Mensch, c: &Clip, anteil: f32, blut: bool, clip: &str) -> Option<f32> {
    let t = m.seit + anteil * regeln::SCHRITT;
    let u = match m.haltung {
        Haltung::Schlag | Haltung::Abwehr | Haltung::Getroffen if m.gegner.is_some() => regeln::kampf::schlagzeit(m.seit, anteil, c.treffer.first().copied().unwrap_or(0.55)),
        Haltung::Schuss => {
            let los = c.treffer.first().copied().unwrap_or(regeln::kampf::LOSLASSEN);
            match m.plan().front() {
                Some(Tun::Tu(_, _, Wirkung::Pfeil(_))) => t * los / regeln::kampf::LOSLASSEN,
                Some(Tun::Tu(Haltung::Schuss, ..)) => los + t,
                // For one step he is done already and the next has not begun: the bow stays down.
                Some(Tun::Tu(..)) => c.dauer,
                _ => 0.,
            }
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

pub(super) fn clip(m: &Mensch, blut: bool, buch: &Buch, welt: &Welt) -> Option<String> {
    let traegt = blut && matches!(m.plan().front(), Some(Tun::Tu(_, _, Wirkung::Bahre(_))));
    let griff = || welt.tragen.iter().find_map(|t| t.griff(m.id));
    let name = match m.haltung {
        Haltung::Tot if !blut && m.seit >= 2.8 => "krank",
        Haltung::Tot if !blut && m.seit >= 1.1 => "aufrappeln",
        Haltung::Tot if m.bahre.as_ref().is_some_and(|b| b.hub > 0.) => "bahre_liegen",
        Haltung::Gehen if traegt => "bahre",
        Haltung::Heben | Haltung::Ablegen if traegt => match griff()? {
            (_, Some((_, true))) => "umbetten_l",
            (_, Some((_, false))) => "umbetten_r",
            _ => "bahre_heben",
        },
        Haltung::Frieren if matches!(m.plan().front(), Some(Tun::Tu(_, _, Wirkung::Ducken(..)))) => "kauern",
        Haltung::Abwehr if m.stich => "abwehr_stoss",
        _ => return None,
    };
    let clip = format!("{}_{name}", sorte(m));
    buch.clips.contains_key(&clip).then_some(clip)
}
/// Where in the clip the hands are that hold the stretcher or the body.
pub(super) fn griff(m: &Mensch, c: &Clip, anteil: f32, clip: &str, welt: &Welt) -> Option<f32> {
    if clip.contains("_ramme_heben") {
        return welt.ramme_lage().map(|r| r.2 * (c.dauer - 0.001));
    }
    if let Some((q, _)) = welt.ueber_die_krone(m) {
        return Some(q * (c.dauer - 0.001));
    }
    // One step of the feet for every metre under the ladder.
    if let Some(Tun::Tu(_, _, Wirkung::Leiter(w))) = m.plan().front().filter(|_| clip.contains("_leiter_stellen")) {
        let weit = regeln::abstand(m.ort, welt.sturmleiter(welt.bau(*w)?).fuss) + m.tempo * regeln::SCHRITT * (1. - anteil);
        return Some((-weit / c.tempo).rem_euclid(c.dauer));
    }
    if !clip.contains("_bahre_heben") && !clip.contains("_umbetten") {
        return None;
    }
    let vor = anteil * regeln::SCHRITT;
    let u = match welt.tragen.iter().find_map(|t| t.griff(m.id))? {
        (_, Some((t, _))) => t + vor,
        (hub, None) => (hub * c.dauer + if m.haltung == Haltung::Heben { vor } else { -vor }).max(0.),
    };
    Some(u.min(c.dauer - 0.001))
}

/// A stretcher on its way, drawn between two steps of the rules.
pub(super) struct Bett {
    knoten: Gd<Node3D>,
    lage: [(Vector3, f32, f32); 2],
}
impl super::Leute {
    pub(super) fn betten(&mut self, welt: &Welt, haeuser: &Haeuser) {
        self.ramme = [self.ramme[1], welt.ramme_lage()];
        for t in welt.tragen.iter().filter(|t| t.da) {
            let (y, neigt) = schraeg(welt, haeuser, t);
            let ist = (Vector3::new(t.ort[0], y, t.ort[1]), t.blick + if t.um { std::f32::consts::PI } else { 0. }, neigt);
            match self.betten.get_mut(&t.id) {
                Some(b) => b.lage = [b.lage[1], ist],
                None => {
                    let knoten = tragbett();
                    self.wurzel.add_child(&knoten);
                    self.betten.insert(t.id, Bett { knoten, lage: [ist; 2] });
                }
            }
        }
    }
    pub(super) fn betten_zeigen(&mut self, welt: &Welt, anteil: f32, blut: bool) {
        self.betten.retain(|id, b| {
            let da = welt.tragen.iter().any(|t| t.id == *id && t.da);
            if !da {
                b.knoten.queue_free();
                return false;
            }
            let [a, z] = b.lage;
            let bogen = (z.1 - a.1 + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            // Turned end for end in one step it looks the same.
            let bogen = if bogen.abs() > 1.5 { 0. } else { bogen };
            b.knoten.set_visible(blut);
            b.knoten.set_transform(Transform3D::new(
                Basis::from_axis_angle(Vector3::UP, a.1 + bogen * anteil) * Basis::from_axis_angle(Vector3::RIGHT, a.2 + (z.2 - a.2) * anteil),
                a.0.lerp(z.0, anteil),
            ));
            true
        });
    }
}
/// Under the hands in front and behind, on slopes and steps too.
fn grund(welt: &Welt, haeuser: &Haeuser, t: &regeln::trage::Trage) -> [f32; 2] {
    let haus = haeuser.alle.get(&t.haus);
    [0, 1].map(|k| haus.and_then(|h| crate::tuer::rampe(h, t.ende(k))).unwrap_or(f32::MIN).max(welt.land.y(t.ende(k))))
}
/// How high the middle of the cloth lies and how much it leans.
fn schraeg(welt: &Welt, haeuser: &Haeuser, t: &regeln::trage::Trage) -> (f32, f32) {
    let [a, z] = grund(welt, haeuser, t);
    let w = ((z - a) / (2. * regeln::trage::HOLM)).atan();
    ((a + z) * 0.5 + t.hoehe(), if t.um { -w } else { w })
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
        crate::lampen::bescheint(&mut teil);
        teil.set_mesh(&holz);
        teil.set_position(Vector3::new(x, -0.037, 0.));
        bett.add_child(&teil);
    }
    bett
}

/// Where the fallen lies, and how much the stretcher below leans.
pub(super) fn lage(f: &Figur, m: &Mensch, welt: &Welt, haeuser: &Haeuser, blut: bool, anteil: f32, p: &mut Vector3, blick: &mut f32) -> f32 {
    let Some(b) = &m.bahre else { return 0. };
    let mut neigt = 0.;
    if blut {
        // The fallen lies with the feet at the mark. On the stretcher the clip is centred, and the shift fades like the clip.
        let auf = if f.clip.ends_with("bahre_liegen") { (f.seit / 0.28).min(1.) } else { 0. };
        let versatz = if m.ort == b.ursprung { 0. } else { regeln::leute::Bahre::MITTE * (1. - auf) };
        if let Some(t) = welt.tragen.iter().find(|t| t.wen == Some(m.id) && t.auf && !matches!(t.stufe, regeln::trage::Stufe::Umbetten(_))) {
            (p.y, neigt) = schraeg(welt, haeuser, t);
        } else {
            p.y += regeln::trage::TRAEGT * (f.hoch[0] + (f.hoch[1] - f.hoch[0]) * anteil);
        }
        p.x += blick.sin() * versatz;
        p.z += blick.cos() * versatz;
        return neigt;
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
    0.
}
