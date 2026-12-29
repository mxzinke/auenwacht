//! What a house tells about the people in it: read from the state of the
//! household, never invented.
use crate::haeuser::Haus;
use godot::prelude::*;
use regeln::bauen::Bau;
use regeln::leute::Wer;
use regeln::natur::{Natur, kurve};
use regeln::{Art, Ort, Ware, Welt};
use std::f32::consts::{FRAC_PI_2, PI};
use zimmerei::Spur;

/// The parts of the day and the weather that matter to all houses alike.
#[derive(Clone, Copy, PartialEq, Hash)]
pub struct Umstand {
    pub jahreszeit: u32,
    /// The onions have more skins than usual.
    pub zwiebeln: bool,
    /// Whether anything flowers in the open.
    pub blueht: bool,
    /// The apples are ripe and still on the tree.
    pub apfelernte: bool,
}
impl Umstand {
    pub fn neu(welt: &Welt) -> Self {
        let jahreszeit = welt.jahreszeit();
        Self {
            jahreszeit,
            zwiebeln: welt.strenger_winter(),
            blueht: Natur::Blumen.zeit_im_jahr(welt.uhr()),
            apfelernte: jahreszeit == 2 && Natur::ApfelAmBaum.zeit_im_jahr(welt.uhr()),
        }
    }
}
/// How many of the plants in the flower boxes are out, 0 to 1. Below zero: nobody looks after them, not even in winter.
pub fn bluete(welt: &Welt, b: &Bau) -> f32 {
    if b.art == Art::Weinberg {
        return b.wuchs * 0.6 + 0.4 * b.reif as f32 / b.garben.max(1) as f32;
    }
    if b.art == Art::Hopfengarten {
        // Up to 0.6 the leaves climb the poles, above that the cones hang in rows.
        if b.garben > 0 {
            return 0.6 + 0.4 * b.reif as f32 / b.garben as f32;
        }
        return if welt.im_jahr() < regeln::kalender::ROGGEN { b.wuchs.min(0.6) } else { b.wuchs };
    }
    if b.art == Art::Foerster {
        // The young trees in the nursery, with those of the forest.
        return kurve(&[0.15, 1., 1., 1., 1., 1., 1., 1., 1., 1., 1., 0.55, 0., 0., 0., 0.], welt.uhr());
    }
    let jahr = kurve(&[0., 0.3, 0.7, 0.9, 1., 1., 1., 1., 0.8, 0.6, 0.4, 0.05, 0., 0., 0., 0.], welt.uhr());
    let laune = match b.art {
        Art::Wohnhaus => welt.haushalte.iter().find(|h| h.haus == Some(b.id)).map_or(0., |h| if h.koffer || h.hunger >= 1. { 0. } else { (0.62 + h.laune * 0.6).clamp(0.12, 1.) }),
        _ => 0.8,
    };
    let laune = if welt.bau(b.id).is_none() { 0.8 } else { laune };
    if laune == 0. { -0.5 } else { jahr * laune }
}
/// Rows of logs in the rack: one for every load that is really there.
pub fn scheite(b: &Bau) -> u8 {
    b.lager[Ware::Brennholz].min(6) as u8
}
/// What stands about at every wall, nothing of it a stock of the village: the butt, a ladder, crates, tubs and hollyhocks.
fn kram(welt: &Welt, b: &Bau, haus: &Haus, um: Umstand) -> Vec<(Spur, Transform3D)> {
    use Art::*;
    if !matches!(b.art, Wohnhaus | Handwerkerhaus | Taverne | Backstube | Schmiede | Bauernhof | Braukeller | Salzerei | Forsthuette | Berghuette | Uferhaus | Lager | Gaestehaus) {
        return vec![];
    }
    let [w, t] = [haus.plan.bau.mass[0] / 2., haus.plan.bau.mass[1] / 2.];
    let los = |k: u64| (b.saat / 7 + b.id as u64 * 31 + k * 17).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 40;
    let heim = b.art == Wohnhaus;
    let familie = welt.haushalte.iter().find(|h| h.haus == Some(b.id));
    let fremd = welt.bau(b.id).is_none();
    let not = heim && !fremd && familie.is_none_or(|h| h.koffer || h.hunger >= 1. || h.trauer > 0.1);
    // Side and back walls: the front belongs to the door, and at its corners stand the turrets.
    let mut orte =
        vec![(-w, -0.68 * t, -FRAC_PI_2), (w, -0.68 * t, FRAC_PI_2), (-0.55 * w, -t, PI), (0.55 * w, -t, PI), (0., -t, PI), (-w, 0.02 * t, -FRAC_PI_2), (w, 0.02 * t, FRAC_PI_2)];
    let n = orte.len();
    for i in (1..n).rev() {
        orte.swap(i, los(i as u64) as usize % (i + 1));
    }
    let blume = Spur::Stockrosen(um.jahreszeit.min(2) as u8, (los(9) % 3) as u8);
    let mut dinge = vec![Spur::Regentonne((los(8) % 3) as u8)];
    if heim && !not && um.blueht {
        dinge.push(blume);
    }
    let sonst =
        if heim { [Spur::Zuber, Spur::Koerbe, Spur::Leiter, Spur::Schubkarre, Spur::Kisten] } else { [Spur::Kisten, Spur::Leiter, Spur::Schubkarre, Spur::Koerbe, Spur::Kisten] };
    dinge.extend((0..2).map(|k| sonst[(los(20) as usize + k * 2) % 5]));
    let hof = welt.hof_soll(b);
    let nah: Vec<&Bau> = welt.bauten.iter().chain(welt.fremde_bauten()).filter(|h| h.id != b.id && regeln::abstand(h.ort, b.ort) < 22.).collect();
    let y0 = -haus.lage.origin.y;
    let mut v = vec![];
    for (x, z, dreh) in orte {
        let Some(&s) = dinge.first() else { break };
        // Room for it, sideways and away from the wall.
        let frei = [-0.6, 0., 0.6].into_iter().flat_map(|q| [0.35, 0.8].map(|d| (q, d))).all(|(q, d)| {
            let o = haus.lage * Vector3::new(x + d * dreh.sin() + q * dreh.cos(), 0., z + d * dreh.cos() - q * dreh.sin());
            let o = [o.x, o.z];
            !hof.iter().any(|s| s.drin(o, 0.1))
                && (d > 0.5 || !b.im_garten(o, 0.))
                && !nah.iter().any(|h| h.drin(o, 0.2) || h.im_garten(o, 0.))
                && !welt.land.ist_fels(o)
                && welt.land.y(o) > 0.2
                && welt.land.fest(o) == 0
                // Where people have worn a path nobody puts a barrel.
                && !welt.land.trampelpfad(o)
        });
        if frei {
            let o = haus.lage * Vector3::new(x, 0., z);
            v.push((s, Transform3D::new(Basis::from_axis_angle(Vector3::UP, dreh), Vector3::new(x, welt.land.y([o.x, o.z]) + y0 - 0.02, z))));
            dinge.remove(0);
        }
    }
    v
}
/// A ladder in one of the trees of the house, and baskets at its foot, on the most level side where nothing is in the way.
fn apfelernte(welt: &Welt, b: &Bau, haus: &Haus, obst: &[(u32, Ort)]) -> Option<(Spur, Transform3D)> {
    let nah: Vec<&Bau> = welt.bauten.iter().filter(|h| regeln::abstand(h.ort, b.ort) < 32.).collect();
    let y = |o: Ort| welt.land.y(o);
    let (_, baum, a) = obst
        .iter()
        .filter(|(h, _)| *h == b.id)
        .flat_map(|&(_, o)| (0..12).map(move |k| (o, k as f32 * PI / 6.)))
        .filter_map(|(o, a)| {
            let [vor, quer] = [[a.sin(), a.cos()], [a.cos(), -a.sin()]];
            let am = |t: f32, q: f32| [o[0] + vor[0] * t + quer[0] * q, o[1] + vor[1] * t + quer[1] * q];
            let fuss = [am(2.65, 0.), am(2.65, 0.8), am(2.65, -0.8)];
            let frei = fuss.iter().all(|&p| !nah.iter().any(|h| h.drin(p, 0.7) || h.im_garten(p, 0.4)) && !welt.land.trampelpfad(p) && welt.land.fest(p) == 0);
            frei.then(|| (fuss.iter().map(|&p| (y(p) - y(o)).abs()).fold(0., f32::max), o, a))
        })
        .min_by(|x, y| x.0.total_cmp(&y.0))?;
    let t = Transform3D::new(Basis::from_axis_angle(Vector3::UP, a), Vector3::new(baum[0], y([baum[0] + 2.65 * a.sin(), baum[1] + 2.65 * a.cos()]) - 0.02, baum[1]));
    Some((Spur::Apfelernte, haus.lage.affine_inverse() * t))
}
pub fn spuren(welt: &Welt, b: &Bau, haus: &Haus, um: Umstand, obst: &[(u32, Ort)]) -> Vec<(Spur, Transform3D)> {
    let mut v = kram(welt, b, haus, um);
    if um.apfelernte && (b.art == Art::Bauernhof || b.saat % 2 == 0) {
        v.extend(apfelernte(welt, b, haus, obst));
    }
    let plan = &haus.plan.bau;
    let [w, t] = [plan.mass[0] / 2., plan.mass[1] / 2.];
    let y0 = -haus.lage.origin.y;
    // On the ground beside the house, whatever the slope does there.
    let mut her = |s: Spur, x: f32, z: f32, dreh: f32| {
        let o = haus.lage * Vector3::new(x, 0., z);
        v.push((s, Transform3D::new(Basis::from_axis_angle(Vector3::UP, dreh), Vector3::new(x, welt.land.y([o.x, o.z]) + y0 - 0.01, z))));
    };
    let nr = b.saat / 11 + b.id as u64;
    match b.art {
        Art::Wohnhaus => {
            let Some(h) = welt.haushalte.iter().find(|h| h.haus == Some(b.id)) else { return v };
            let not = h.koffer || h.hunger >= 1. || h.kalt >= 1.5;
            let trauer = h.trauer > 0.1;
            let froh = h.laune > 0.15 && !not && !trauer;
            let x = plan.tuer[0];
            let aussen = x + x.signum() * 1.13;
            let innen = x - x.signum() * 1.13;
            // While somebody sweeps before the door it is in their hands.
            let fegt = welt.leute.iter().any(|m| m.haushalt == h.id && m.haltung == regeln::Haltung::Fegen && m.drin.is_none());
            if !fegt {
                her(if um.jahreszeit == 3 { Spur::Schneeschippe } else { Spur::Besen }, aussen.clamp(-w + 0.35, w - 0.35), t, 0.);
            }
            if froh {
                match um.jahreszeit {
                    _ if b.hausbank() => {}
                    2 if nr % 2 == 0 => her(Spur::Kuerbisse, innen, t + 0.34, 0.),
                    _ if !um.blueht => {}
                    z => her(Spur::Kuebel(z as u8), innen, t + 0.32, nr as f32),
                }
            }
            if not {
                her(Spur::Scherben, innen, t + 0.75, 0.);
            }
            let kinder = welt.leute.iter().any(|m| m.wer == Wer::Kind && m.haushalt == h.id && m.tot.is_none());
            if kinder && !not && um.jahreszeit != 3 {
                her(Spur::Spielzeug, -x - x.signum() * 0.2, t + 0.55, 0.3);
            }
            let stelle = |name: &str| plan.plaetze.iter().find(|p| p.name == name).map(|p| Vector3::from_array(p.ort));
            if let Some(p) = stelle("kranz") {
                let hier = Transform3D::new(Basis::IDENTITY, p);
                if trauer {
                    v.push((Spur::Trauerflor, hier));
                } else if froh {
                    let k = if um.blueht { [2, 2, 1, 0][um.jahreszeit as usize % 4] } else { 0 };
                    if um.jahreszeit >= 2 || nr % 2 == 0 {
                        // Over the door, for the leaf swings in.
                        v.push((Spur::Kranz(k), hier));
                    }
                }
            }
            if let Some(p) = stelle("scheibe") {
                if um.zwiebeln && !not {
                    v.push((Spur::Zwiebeln, Transform3D::new(Basis::IDENTITY, Vector3::new(p.x + 0.72, p.y + 0.62, p.z))));
                }
                if not {
                    v.push((Spur::Vernagelt, Transform3D::new(Basis::IDENTITY, p)));
                } else if nr % 3 == 1 && (1..=2).contains(&um.jahreszeit) {
                    // Herbs dry under the eaves at the sunny side of the wall.
                    let u = Basis::from_axis_angle(Vector3::UP, FRAC_PI_2 * if nr % 2 == 0 { 1. } else { -1. });
                    let s = if nr % 2 == 0 { 1. } else { -1. };
                    v.push((Spur::Kraeuter, Transform3D::new(u, Vector3::new(s * (w - 0.05), p.y + 1.22, 0.35))));
                }
            }
        }
        Art::Schmiede => {
            her(Spur::Loeschtrog, -w - 0.02, 0.9, -FRAC_PI_2);
            her(Spur::Schleifstein, w + 0.03, -1.1, FRAC_PI_2);
        }
        Art::Holzfaeller => her(Spur::Reisig, w + 0.02, 0.2, FRAC_PI_2),
        Art::Forsthuette => her(Spur::Hackklotz, w - 0.9, t + 0.12, 0.),
        Art::Saege => her(Spur::Saegemehl, w + 0.02, 0.5, FRAC_PI_2),
        Art::Backstube => her(Spur::Reisig, -w - 0.02, 0.1, -FRAC_PI_2),
        Art::Braukeller => her(Spur::Dauben, w + 0.02, 0.4, FRAC_PI_2),
        // Outside the round wall, and it stands on the floor the kerb holds.
        Art::Muehle => v.push((Spur::Muehlstein, Transform3D::new(Basis::from_axis_angle(Vector3::UP, -0.75 * PI), Vector3::new(-2.2, 0.01, -2.2)))),
        Art::Bauernhof => her(Spur::Pflug, -w + 1.6, t + 0.15, 0.),
        Art::Salzerei => her(Spur::Salzkorb, w + 0.02, 0.6, FRAC_PI_2),
        Art::Handwerkerhaus => {
            her(Spur::Eimer(0), -3.1, t + 0.99, 0.3);
            her(Spur::Garnkorb, 1., t + 0.34, 0.);
            her(Spur::Eimer(1), -2.64, t + 0.87, 1.1);
            // The rug before the one on the loom, on the pole of `zimmerei::weberei`.
            let nr = b.teppich() as usize + zimmerei::MUSTER.len() - 1 - usize::from(welt.teppich_unterwegs(b));
            v.push((Spur::Teppich((nr % zimmerei::MUSTER.len()) as u8), Transform3D::new(Basis::IDENTITY, Vector3::new(3.17, 2.3, t + 0.17))));
        }
        _ => {}
    }
    v
}
