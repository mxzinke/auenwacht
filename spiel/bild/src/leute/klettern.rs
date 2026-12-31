//! How high somebody stands: on floors, steps and stages, on ladders, roofs and scaffolds.
use super::*;
use regeln::bauen::Geruest;

/// Somebody between the foot of a ladder and the ridge.
pub(super) struct Dachgang {
    pub(super) ort: Vector3,
    /// The place reached last: -2 on the ladder, -1 at the eaves.
    pub(super) platz: i32,
    pub(super) blick: f32,
    /// How high the boards were when he went up.
    pub(super) boden: f32,
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Oben {
    Nein,
    Klettert,
    /// On the ladder of a scaffold with empty hands: the crane brings the stones.
    Leiter,
    Steht,
    /// On the boards of the scaffold, upright before a wall.
    Mauert,
}
/// How fast the boards of the wheel run under his feet, for one who treads it.
pub(super) fn im_rad(m: &Mensch, welt: &Welt) -> Option<f32> {
    let Some(Tun::Tu(h, _, Wirkung::Treten(_))) = m.plan().front() else { return None };
    let k = welt.kirche()?.kirche.as_ref().filter(|_| *h == m.haltung)?;
    Some(k.haken.is_some() as u8 as f32 * 0.7)
}
pub(super) fn hoehe(welt: &Welt, haeuser: &Haeuser, m: &Mensch) -> f32 {
    let boden = welt.tritt_hoehe(m.ort);
    if m.hoch > 0. {
        return boden + (welt.gang_y(m.ort) - boden) * m.hoch + welt.ueber_die_krone(m).map_or(0., |k| k.1);
    }
    // Feet and tools use the same level foundation, including on slopes; the rim blends into the ground.
    for b in welt.bauten.iter().filter(|b| {
        b.fertig()
            && matches!(b.art, Art::Holzfaeller | Art::Saege | Art::Foerster | Art::Schmiede | Art::Braukeller | Art::Kelter | Art::Backstube | Art::Salzerei | Art::Steinbruch)
    }) {
        let vorn = if b.art == Art::Backstube { zimmerei::VORPLATZ } else { 0. };
        let stufen = matches!(b.art, Art::Holzfaeller | Art::Saege | Art::Foerster | Art::Steinbruch);
        if b.drin(m.ort, if stufen { 1.5 } else { vorn })
            && let Some(h) = haeuser.alle.get(&b.id)
        {
            let breite = b.art.plan().mass;
            let lokal = h.lage.affine_inverse() * Vector3::new(m.ort[0], boden, m.ort[1]);
            if stufen && let Some(y) = zimmerei::werkstufe(lokal.x, lokal.z - breite[1] * 0.5) {
                return boden.max(h.lage.origin.y + y);
            }
            // Whoever comes up the steps is on the floor at once.
            let vorn = if stufen { 0.8 * ((1. - lokal.x.abs()) * 4.).clamp(0., 1.) } else { vorn };
            let aussen = breite[1] * 0.5 - lokal.z.abs();
            if stufen && aussen < 0. {
                continue;
            }
            let rand = (breite[0] * 0.5 - lokal.x.abs()).min(aussen + if lokal.z > 0. { vorn } else { 0. });
            if rand < 0. {
                continue;
            }
            let y = h.lage.origin.y + if matches!(b.art, Art::Holzfaeller | Art::Saege) { 0.04 } else { 0.013 };
            return boden + (y - boden) * (rand / if vorn > 0. && !stufen { 0.5 } else { 0.8 }).clamp(0., 1.);
        }
    }
    // Up the wall of a terrace and along it, not through it.
    for b in welt.bauten.iter().filter(|b| b.art == Art::Weinberg && b.fertig() && b.drin(m.ort, 0.)) {
        if let Some(h) = haeuser.alle.get(&b.id) {
            let o = h.lage.affine_inverse() * Vector3::new(m.ort[0], 0., m.ort[1]);
            return boden.max(zimmerei::wein::boden([o.x, o.z], &|p| welt.land.y(b.welt(p))));
        }
    }
    let schuppen = crate::karren::grund(welt, haeuser, m.ort);
    if schuppen > boden {
        return schuppen;
    }
    if let Some(y) = im_rad(m, welt).and_then(|_| haeuser.alle.get(&welt.kirche()?.id)).map(|h| h.lage.origin.y + zimmerei::TRITT) {
        return y;
    }
    // Before a door one stands on its steps, not in them.
    if let Some(y) = crate::tuer::stufe(welt, haeuser, m.ort) {
        return boden.max(y);
    }
    // On the stage over the water one walks on boards.
    for b in welt.bauten.iter().filter(|b| b.art == Art::Fischer) {
        if b.drin(m.ort, 0.5)
            && let Some(h) = haeuser.alle.get(&b.id)
        {
            let vorn = h.lage.affine_inverse() * Vector3::new(m.ort[0], boden, m.ort[1]);
            if let Some(y) = zimmerei::fischerei::stiege([vorn.x, vorn.z]) {
                return boden.max(h.lage.origin.y + y);
            }
            if b.drin(m.ort, 0.2) {
                // Who leaves the ice elsewhere climbs over the edge.
                let kante = if welt.eis.dick > 0. { ((vorn.z - 3.5) / 0.3).clamp(0., 1.) } else { 0. };
                return boden.max((h.lage.origin.y + zimmerei::fischerei::DECK) * (1. - kante));
            }
        }
    }
    boden
}
/// The way up at the church or at any other site: the frame it is told in, foot and head of the ladder, the place on the boards, and the wall.
/// Then the floor, and whether one carries up what one needs.
fn aufstieg(f: &Figur, m: &Mensch, welt: &Welt, haeuser: &Haeuser) -> Option<(Transform3D, [Vector3; 4], f32, bool)> {
    let v = |p: [f32; 2], y: f32| Vector3::new(p[0], y, p[1]);
    let kirche = || {
        let b = welt.kirche()?;
        let teil = regeln::kirche::leitern(b.abschnitt()?);
        let (fuss, platz, wand) = *teil.iter().find(|l| regeln::abstand(b.welt(l.0), m.ort) < 0.6)?;
        let boden = f.dach.as_ref().map(|g| g.boden).or_else(|| b.kirchenboden())?;
        let (u, o) = crate::kirche::leiter(fuss, platz, boden);
        Some((haeuser.alle.get(&b.id)?.lage, [u, o, v(platz, boden), v(wand, 0.)], boden, b.abschnitt() == Some(regeln::kirche::Abschnitt::Dach)))
    };
    kirche().or_else(|| {
        let g =
            welt.bauten.iter().filter(|b| b.wehr.is_none() && b.kirche.is_none() && !b.fertig()).filter_map(|b| b.geruest()).find(|g| regeln::abstand(g.fuss(), m.ort) < 0.4)?;
        let g = f.dach.as_ref().map_or_else(|| g.sein(m), |d| Geruest { boden: d.boden, ..g });
        let [fuss, kopf, platz] = g.leiter();
        Some((crate::aufbau::geruest(welt, &g), [v(fuss, 0.), v(kopf, g.boden), v(platz, g.boden), v([platz[0], -5.], 0.)], g.boden, true))
    })
}
/// Up the ladder and onto the boards of a scaffold. Whoever is up there stays on his lift when the wall grows past it.
pub(super) fn aufs_geruest(f: &mut Figur, m: &Mensch, welt: &Welt, haeuser: &Haeuser, schritt: f32) -> Option<Oben> {
    let (lage, [mut u, o, oben, wand], boden, traegt) = aufstieg(f, m, welt, haeuser)?;
    let hier = m.haltung == Haltung::Decken;
    u.y = welt.land.y(m.ort) - lage.origin.y;
    let dreh = lage.basis.col_c().x.atan2(lage.basis.col_c().z);
    let richtung = |a: Vector3, z: Vector3| (z.x - a.x).atan2(z.z - a.z) + dreh;
    let (hin, zur) = (richtung(u, o), richtung(oben, wand));
    let g = f.dach.get_or_insert_with(|| if hier { Dachgang { ort: lage * oben, platz: 0, blick: zur, boden } } else { Dachgang { ort: lage * u, platz: -2, blick: hin, boden } });
    let soll = match m.haltung {
        Haltung::Steigen | Haltung::Decken => 0,
        _ => -2,
    };
    let naechster = g.platz + (soll - g.platz).signum();
    let ziel = lage * [u, o, oben][(naechster + 2) as usize];
    let weg = ziel - g.ort;
    let da = weg.length() <= schritt.max(0.004);
    if da {
        (g.ort, g.platz) = (ziel, naechster);
    } else {
        g.ort += crate::formen::richtung(weg, Vector3::ZERO) * schritt;
    }
    let leiter = g.platz.min(naechster) == -2;
    g.blick = if leiter { hin } else { zur };
    let neigt = if leiter { 72f32.to_radians() - (o.y - u.y).atan2(Vector2::new(o.x - u.x, o.z - u.z).length()) } else { 0. };
    f.neigt += (neigt - f.neigt).clamp(-1.8 * schritt / 0.45, 1.8 * schritt / 0.45);
    Some(if da && naechster == soll && soll == 0 {
        Oben::Mauert
    } else if traegt {
        Oben::Klettert
    } else {
        Oben::Leiter
    })
}
/// Along the ladder and over the roof, at the pace the movement was made for.
pub(super) fn klettern(f: &mut Figur, m: &Mensch, welt: &Welt, haeuser: &Haeuser, dt: f32) -> Oben {
    use regeln::bauen::{KLETTERT, STEIGT};
    if let Some(o) = aufs_geruest(f, m, welt, haeuser, dt * KLETTERT) {
        return o;
    }
    let bau = welt.bauten.iter().find(|b| b.dach.as_ref().is_some_and(|d| regeln::abstand(d.fuss, m.ort) < 0.5));
    let Some((b, (fuss, traufe, plaetze))) = bau.and_then(|b| haeuser.alle.get(&b.id).and_then(|h| h.dachwege()).map(|w| (b, w))) else { return Oben::Nein };
    let grund = (traufe.x - fuss.x).atan2(traufe.z - fuss.z);
    let auf = m.haltung == Haltung::Steigen;
    let g = f.dach.get_or_insert_with(|| match m.haltung {
        Haltung::Steigen => Dachgang { ort: fuss, platz: -2, blick: grund, boden: 0. },
        // After loading a game he is where he would be by now.
        _ => {
            let k = b.dachstelle();
            Dachgang { ort: plaetze[k].0, platz: k as i32, blick: plaetze[k].1, boden: 0. }
        }
    });
    let soll = match m.haltung {
        Haltung::Steigen => -1,
        Haltung::Decken => b.dachstelle() as i32,
        _ => -2,
    };
    // One place after the other.
    let naechster = if g.platz < soll {
        g.platz + 1
    } else if g.platz > soll {
        g.platz - 1
    } else {
        g.platz
    };
    let stelle = |k: i32| match k {
        -2 => fuss,
        -1 => traufe,
        k => plaetze[k as usize].0,
    };
    let ziel = stelle(naechster);
    let weg = ziel - g.ort;
    // The rules know the way down a thatched roof only roughly: a little faster, and he is down when they say so.
    let eile = match m.plan().front() {
        Some(Tun::Tu(Haltung::Absteigen, t, _)) if m.seit < *t => {
            let rest = weg.length() + (-1..=naechster).map(|k| stelle(k).distance_to(stelle(k - 1))).sum::<f32>();
            (rest / (t - m.seit) / KLETTERT).clamp(1., 1.15)
        }
        _ => 1.,
    };
    let schritt = if auf { STEIGT } else { KLETTERT * eile } * dt;
    let da = weg.length() <= schritt.max(0.004);
    if da {
        (g.ort, g.platz) = (ziel, naechster);
    } else {
        g.ort += crate::formen::richtung(weg, Vector3::ZERO) * schritt;
    }
    let steht = da && naechster == soll;
    let leiter = g.platz.min(naechster) == -2;
    let flach = plaetze[naechster.clamp(0, plaetze.len() as i32 - 1) as usize];
    g.blick = if leiter { grund } else { flach.1 };
    // The ladder leans by 72 degrees, the work on the roof was made for 45.
    let neigt = if leiter {
        0.
    } else if steht && m.haltung == Haltung::Decken {
        45f32.to_radians() - flach.2
    } else {
        72f32.to_radians() - flach.2
    };
    f.neigt += (neigt - f.neigt).clamp(-1.8 * dt, 1.8 * dt);
    if steht { Oben::Steht } else { Oben::Klettert }
}
