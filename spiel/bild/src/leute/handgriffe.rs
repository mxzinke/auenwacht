//! Where somebody is in the steps of a trade, what is in the hands meanwhile and what one hears of it.
use super::*;

/// What somebody lifts from the trestle.
pub(super) fn vom_bock<'a>(m: &Mensch, welt: &'a Welt) -> Option<&'a regeln::welt::Ding> {
    match m.plan().front() {
        Some(Tun::Tu(Haltung::Heben, _, Wirkung::Nimm(Stelle::Ding(id), ..))) if m.haltung == Haltung::Heben => welt.dinge.iter().find(|d| d.id == *id && d.hoch > 0.),
        _ => None,
    }
}
/// Here `heben_bretter` has come up to the top of the trestle.
pub(super) const BOCKZEIT: f32 = 0.78;
/// So far down `ablegen` runs until the load stands on a trestle or on a table. Else it goes to the ground.
pub(super) fn nur_bis(m: &Mensch) -> Option<f32> {
    if noch(m, Haltung::Saegen) > 0 {
        return Some(0.52);
    }
    // The sack comes from the shoulder, the basket is carried as low as the table.
    auf_den_tisch(m).then(|| if noch(m, Haltung::Einschiessen) > 0 { 0.4 } else { 0.15 })
}
/// Flour or fish that is worked on the table, not a cask or a sheaf for the tun.
fn auf_den_tisch(m: &Mensch) -> bool {
    noch(m, Haltung::Ablegen) > 0 && noch(m, Haltung::Kneten) > 0 && noch(m, Haltung::Einmaischen) == 0
}
/// Where the trunk lies that is sawn next: on the heap, and on the trestle.
pub(super) fn am_gestell(m: &Mensch, welt: &Welt, haeuser: &Haeuser) -> Option<(Transform3D, Transform3D)> {
    if noch(m, Haltung::Saegen) == 0 {
        return None;
    }
    let b = welt.bau(m.arbeit?).filter(|b| b.art == Art::Saege)?;
    let h = haeuser.alle.get(&b.id)?;
    let platz = |name: &str| h.plan.bau.plaetze.iter().find(|p| p.name == name).map_or(Vector3::ZERO, |p| Vector3::from_array(p.ort));
    let oben = crate::haeuser::in_reihe(Ware::Stamm, (b.lager()[Ware::Stamm] as usize).saturating_sub(1).min(5));
    let quer = Transform3D::new(Basis::from_axis_angle(Vector3::UP, -std::f32::consts::FRAC_PI_2), platz("bock"));
    Some((h.lage * Transform3D::new(Basis::IDENTITY, platz("stamm")) * oben, h.lage * quer * Transform3D::new(Basis::IDENTITY, -crate::haeuser::STAMMITTE)))
}

/// At the straw man the spear goes in point first, and the guard stands as in earnest.
pub(super) fn uebt(m: &Mensch) -> bool {
    m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Uebung))) && !matches!(m.plan().front(), Some(Tun::Geh(_)))
}
/// What meets a shield: iron rings and strikes sparks, a shaft or a club only tears splinters out of the wood.
pub(super) fn anprall(welt: &Welt, wer: &Mensch) -> &'static str {
    let eisen = match wer.rolle {
        Rolle::Raeuber(_) => crate::raubzeug::traegt_waffe(wer) == "axt",
        // A pitchfork has little iron to it.
        _ => welt.schuetze(wer) || welt.bewaffnet(wer) && wer.id % 2 == 0,
    };
    if eisen { "schild_eisen" } else { "schild_holz" }
}
/// What a hit is, for the ear and for the splinters.
pub(super) fn laut(m: &Mensch) -> &'static str {
    match m.haltung {
        Haltung::Faellen => "axt",
        Haltung::Hacken => "spalten",
        Haltung::Saegen => "saege",
        Haltung::Haemmern | Haltung::Decken => "hammer",
        Haltung::Pflastern => "stein",
        // Dull iron throws few sparks.
        Haltung::Schmieden if eisen(m).is_some_and(|e| e.1 < 0.7) => "amboss_matt",
        Haltung::Schmieden => "amboss",
        Haltung::Graben => "spaten",
        Haltung::Eishacken => "eis",
        Haltung::Hinfallen => "plumps",
        Haltung::Schlag if uebt(m) => "stroh",
        Haltung::Schlag => "hieb",
        Haltung::Schuss => "bogen",
        Haltung::Abwehr => "schild",
        Haltung::Getroffen => "wunde",
        // At the crown of the harvest there is a rope as well, but no bucket.
        Haltung::Schoepfen if !matches!(m.plan().front(), Some(Tun::Tu(_, _, Wirkung::Festbau(..)))) => "eimer",
        Haltung::Giessen => "guss",
        Haltung::Saeen => "saat",
        Haltung::Sicheln => "sichel",
        Haltung::Fegen => "besen",
        Haltung::Einschiessen | Haltung::Ausbacken | Haltung::Aufnehmen | Haltung::Abschieben => "schieber",
        Haltung::Kneten => "teig",
        Haltung::Gluehen => "balg",
        Haltung::Abschrecken => "zisch",
        Haltung::Einmaischen => "dreschen",
        Haltung::Abfuellen => "kelle",
        Haltung::Brechen if matches!(m.plan().front(), Some(Tun::Tu(_, _, Wirkung::Abtragen(_)))) => "abbruch",
        Haltung::Brechen => "fels",
        Haltung::Haspeln | Haltung::Kurbeln => "haspel",
        Haltung::Dreschen => "flegel",
        Haltung::Gabeln => "gabel",
        Haltung::Weben => "webt",
        Haltung::Schustern => "leisten",
        Haltung::Rufen => "ruf",
        Haltung::Jubeln => "jubel",
        Haltung::Kaufen => "muenze",
        Haltung::Ramme => "ramme",
        _ => "",
    }
}
/// Seconds of one loaf under the hands, and how many a batch has. Also in bewegung/arbeit.py.
pub const FORMEN: f32 = 4.6;
pub const LAIBE: usize = 3;
/// How long the baker has been shaping loaves, once the dough is worked.
pub fn formt(m: &Mensch) -> Option<f32> {
    match (m.plan().front(), m.plan().get(1)) {
        (Some(Tun::Tu(Haltung::Kneten, d, Wirkung::Werkt(_))), Some(Tun::Geh(_))) if m.haltung == Haltung::Kneten => Some(m.seit - d + FORMEN * LAIBE as f32).filter(|t| *t >= 0.),
        _ => None,
    }
}
/// The step of the work that comes next, and whether it is the one just now.
pub fn griff_als_naechstes(m: &Mensch) -> Option<Haltung> {
    m.plan().iter().find_map(|t| if let Tun::Tu(h, _, Wirkung::Werkt(_) | Wirkung::Rezept(_) | Wirkung::Brocken(_)) = t { Some(*h) } else { None })
}
/// How often this grip is still to come.
pub fn noch(m: &Mensch, was: Haltung) -> usize {
    m.plan().iter().filter(|t| matches!(t, Tun::Tu(h, _, Wirkung::Werkt(_) | Wirkung::Rezept(_)) if *h == was)).count()
}
/// What belongs to the work and not to the store is in the hands without the books: a sheaf for the tun, an empty cask, the basket out of the gallery.
pub(super) fn handlast(m: &Mensch) -> Option<Ware> {
    if m.traegt().is_some() || m.drin.is_some() || m.fuhre != Fuhre::Hand {
        return None;
    }
    let geht = matches!(m.haltung, Haltung::Gehen | Haltung::Stehen);
    let fass = noch(m, Haltung::Ablegen) > 0;
    let roh = if noch(m, Haltung::Einschiessen) > 0 { Ware::Mehl } else { Ware::Fisch };
    if bewirtet(m) {
        return geht.then_some(Ware::Kohle);
    }
    match griff_als_naechstes(m)? {
        Haltung::Heben | Haltung::Ablegen if noch(m, Haltung::Saegen) > 0 => {
            (m.haltung == Haltung::Ablegen || m.haltung == Haltung::Heben || geht && noch(m, Haltung::Heben) == 0).then_some(Ware::Stamm)
        }
        Haltung::Heben if auf_den_tisch(m) => (m.haltung == Haltung::Heben).then_some(roh),
        Haltung::Ablegen if auf_den_tisch(m) => Some(roh),
        // The basket out of the mine car or off the rope.
        Haltung::Heben if m.haltung == Haltung::Heben && m.plan().iter().any(|t| matches!(t, Tun::Tu(Haltung::Brechen, ..))) => Some(Ware::Kohle),
        Haltung::Heben if m.haltung == Haltung::Heben => Some(if fass { Ware::Bier } else { Ware::Korn }),
        Haltung::Ablegen if geht || m.haltung == Haltung::Ablegen => Some(if noch(m, Haltung::Einmaischen) > 0 { Ware::Bier } else { Ware::Kohle }),
        Haltung::Einmaischen if geht => Some(Ware::Korn),
        Haltung::Kneten if geht && m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Rein(_)))) => Some(Ware::Korn),
        _ => None,
    }
}
/// Out with full mugs, from one guest to the next and back in with the board.
pub(super) fn bewirtet(m: &Mensch) -> bool {
    m.plan().iter().any(|t| matches!(t, Tun::Tu(Haltung::Stehen, _, Wirkung::Werkt(id)) if m.arbeit == Some(*id)))
        && m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Rein(_))))
}
/// The smith has iron in the tongs, from the first heat until it is quenched.
pub(super) fn am_eisen(m: &Mensch) -> bool {
    match griff_als_naechstes(m) {
        Some(Haltung::Gluehen) => noch(m, Haltung::Gluehen) < HITZEN,
        Some(Haltung::Schmieden) => noch(m, Haltung::Gluehen) < HITZEN,
        h => h == Some(Haltung::Abschrecken),
    }
}
/// Three heats for one piece.
pub const HITZEN: usize = 3;
/// Its shape, and how hot it is from 0 to 1: it warms in the coals, cools under the hammer and goes out in the trough.
pub(super) fn eisen(m: &Mensch) -> Option<(&'static str, f32)> {
    // Dark red it goes back into the fire. Then when it is in the coals, and when in the water.
    const MATT: f32 = 0.4;
    const HINEIN: f32 = 0.9;
    const TAUCHT: f32 = 0.95;
    let h = griff_als_naechstes(m)?;
    let (glueht, schmiedet) = (noch(m, Haltung::Gluehen), noch(m, Haltung::Schmieden));
    // Seconds into this grip and how many it has. Before it begins the iron is as the last one left it.
    let (t, dauer) = match m.plan().front() {
        Some(Tun::Tu(x, d, _)) if *x == h && m.haltung == h => (m.seit, *d),
        _ => (0., 1.),
    };
    let hitze = match h {
        Haltung::Gluehen => {
            let kalt = if glueht == HITZEN { 0. } else { MATT };
            kalt + (1. - kalt) * ((t - HINEIN) / (dauer - HINEIN - 0.5).max(0.1)).clamp(0., 1.).powf(0.8)
        }
        Haltung::Schmieden => 1. - (1. - MATT) * (t / dauer).clamp(0., 1.),
        Haltung::Abschrecken => MATT * (1. - ((t - TAUCHT) / 0.8).clamp(0., 1.)),
        _ => return None,
    };
    // The smith makes swords in a longer time than axes.
    let klinge = m.plan().iter().any(|t| matches!(t, Tun::Tu(Haltung::Abschrecken, d, _) if *d > 5.25));
    let (warm, kalt) = match schmiedet {
        HITZEN => ("glut", "roheisen"),
        2 => ("glut_2", "roheisen"),
        _ if klinge => ("glut_4", "klinge_roh"),
        _ => ("glut_3", "beil_roh"),
    };
    Some((if hitze > 0.01 { warm } else { kalt }, hitze))
}
/// What the peel is meant for next, from the table until the last loaf is in the basket. Then it goes back to its post.
pub(super) fn am_schieber(m: &Mensch) -> Option<Haltung> {
    if let (Some(Tun::Geh(_)), Some(Tun::Tu(Haltung::Stehen, _, Wirkung::Werkt(_))), None) = (m.plan().front(), m.plan().get(1), m.plan().get(2)) {
        return Some(Haltung::Stehen);
    }
    let h = m.plan().iter().find_map(|t| if let Tun::Tu(h, _, Wirkung::Werkt(_) | Wirkung::Rezept(_)) = t { Some(*h).filter(|h| *h != Haltung::Stehen) } else { None })?;
    matches!(h, Haltung::Einschiessen | Haltung::Ausbacken | Haltung::Abschieben).then_some(h)
}
/// At this moment the loaves change between peel and table, oven or basket.
pub const UEBER: f32 = 1.95;
pub(super) fn auf_dem_schieber(m: &Mensch, t: f32) -> Option<&'static str> {
    let danach = t >= UEBER;
    match m.haltung {
        Haltung::Aufnehmen => danach.then_some("teiglinge"),
        Haltung::Einschiessen => (!danach).then_some("teiglinge"),
        Haltung::Ausbacken => danach.then_some("schieberbrot"),
        Haltung::Abschieben => (!danach).then_some("schieberbrot"),
        _ => match am_schieber(m)? {
            Haltung::Einschiessen => Some("teiglinge"),
            Haltung::Abschieben => Some("schieberbrot"),
            _ => None,
        },
    }
}
