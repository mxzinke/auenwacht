//! Where a house stands well: beside a road, against its neighbour, without a tree to fell.
use crate::*;

/// Turns the door of a new house towards the nearest trodden path, else to the castle.
fn blickrichtung(welt: &Welt, ort: Ort) -> f32 {
    zur_strasse(welt, ort).0
}
/// Which way the nearest road lies and how far, up to fifteen metres.
fn zur_strasse(welt: &Welt, ort: Ort) -> (f32, f32) {
    let mut gut = (0., f32::MAX);
    let gegend = landschaft::karte::Gegend::von(&welt.land);
    for k in 0..24 {
        let w = k as f32 * std::f32::consts::TAU / 24.;
        for r in 0..6 {
            let r = 5. + r as f32 * 2.;
            let p = [ort[0] + r * w.sin(), ort[1] + r * w.cos()];
            if gegend.feld(p).is_some_and(|f| welt.land.pfad[f] > 0.35 || welt.land.belag[f] > 0) && r < gut.1 {
                gut = (w, r);
            }
        }
    }
    if gut.1 < 90. {
        return gut;
    }
    let z = welt.bauten.get(1).map_or([0.; 2], |b| b.ort);
    ((z[0] - ort[0]).atan2(z[1] - ort[1]), f32::MAX)
}
/// So near to a lit place a house turns as it is shown there. It stands where the mouse is all the same.
const GLEICH: f32 = 3.;
/// A house stands where somebody points. Only which way its door looks is found out here:
/// as at the lit place under the mouse, else to the road, else however it fits.
/// Whoever points into a lit place gets a house in any case: if it does not go just there, then as it is shown.
pub(crate) fn setze_hin(welt: &Welt, art: Art, o: Ort, leuchtet: &[(Ort, f32)]) -> (Ort, f32, bool) {
    // A castle never moves to a nearby suggestion. At the camp, try facing the lane between the tents.
    if art == Art::Burg {
        let b = &welt.bauten[0];
        if abstand(b.ort, o) < 3. && welt.platz_in_der_hand(art, o, b.dreh) {
            return (o, b.dreh, true);
        }
    }
    let y = |x: f32, z: f32| welt.land.y([o[0] + x, o[1] + z]);
    let hang = || (y(-2., 0.) - y(2., 0.)).atan2(y(0., -2.) - y(0., 2.));
    let nah = leuchtet.iter().map(|p| (abstand(p.0, o), p.1)).filter(|p| p.0 < GLEICH).min_by(|a, b| a.0.total_cmp(&b.0)).map(|p| p.1);
    let d = nah.unwrap_or_else(|| match art {
        // Out over the water, or open downhill.
        Art::Fischer | Art::Steinbruch | Art::Stollen => hang(),
        // Along the furrows of its farm.
        Art::Acker | Art::Weide => {
            let hof = welt.bauten.iter().filter(|b| b.art == Art::Bauernhof).min_by(|a, b| abstand(a.ort, o).total_cmp(&abstand(b.ort, o)));
            hof.map_or_else(|| blickrichtung(welt, o), |b| b.dreh)
        }
        _ => blickrichtung(welt, o),
    });
    let gut = (0..16).map(|k| d + ((k + 1) / 2) as f32 * if k % 2 == 0 { 1. } else { -1. } * std::f32::consts::TAU / 16.).find(|&d| welt.platz_in_der_hand(art, o, d));
    if gut.is_none() && art != Art::Burg {
        let reicht = art.plan().mass.into_iter().fold(0., f32::max) / 2. + 1.;
        let platz = leuchtet.iter().filter(|p| abstand(p.0, o) < reicht).min_by(|a, b| abstand(a.0, o).total_cmp(&abstand(b.0, o)));
        if let Some(&(p, d)) = platz.filter(|p| welt.platz_in_der_hand(art, p.0, p.1)) {
            return (p, d, true);
        }
    }
    (o, gut.unwrap_or(d), gut.is_some())
}
/// Neither at the edge nor behind a sheet or the steward's words.
pub(crate) fn frei_im_bild(t: &Teile, welt: &Welt, o: Ort) -> bool {
    let g = t.tafel.wurzel.get_size();
    let p = Vector3::new(o[0], welt.land.y(o), o[1]);
    let q = t.kamera.knoten.unproject_position(p);
    !t.kamera.knoten.is_position_behind(p) && q.x > g.x * 0.14 && q.x < g.x * 0.8 && q.y > g.y * 0.2 && q.y < g.y * 0.78 && !(q.x > g.x - 450. && q.y < 400.)
}
/// The first hut of its kind gets shown where it would do well: near the castle, in reach of wood, water or rock, and without a tree to fell first.
/// Another one too, if what is wanted next finds no place beside the old one.
pub(crate) fn empfohlen(welt: &Welt, a: Art) -> Vec<(Ort, f32)> {
    gute_plaetze(welt, a, false)
}
/// Three places where this house stands well: by the road, without a tree to fell, and not in the way of a workshop that wants to lean on its neighbour.
pub(crate) fn passend(welt: &Welt, a: Art) -> Vec<(Ort, f32)> {
    // A second hut needs wood, water or rock as much as the first.
    if matches!(a, Art::Forsthuette | Art::Uferhaus | Art::Berghuette) {
        return gute_plaetze(welt, a, true);
    }
    let kreis = |m: Ort, n: usize| (0..n).map(|k| (k as f32 * 2.399, (k as f32).sqrt() * 1.3)).map(move |(w, l)| [m[0] + l * w.sin(), m[1] + l * w.cos()]);
    let orte: Vec<Ort> = kreis(welt.bauten[0].tuer(), 3000).chain(welt.land.gebiete.iter().filter(|g| g.eigen).flat_map(|g| kreis(g.mitte, 900))).collect();
    let anbau: Vec<Ort> = Art::ALLE.into_iter().filter(|x| x.anbau() && !matches!(x, Art::Acker | Art::Weide)).flat_map(|x| welt.anbauplaetze(x)).map(|x| x.0).collect();
    let [breit, tief] = a.plan().mass;
    let halb = breit.max(tief) / 2.;
    let mut gut: Vec<(Ort, f32)> = vec![];
    // By the road, then without a tree to fell, then out of the main street, then anywhere.
    for streng in [3, 2, 1, 0] {
        for &p in &orte {
            if gut.iter().any(|g| abstand(g.0, p) < 9. + halb) {
                continue;
            }
            if streng > 1 && (anbau.iter().any(|&x| abstand(x, p) < 2.5 + halb) || welt.land.baeume.iter().any(|b| b.gefaellt.is_none() && abstand(b.ort, p) < 1.6 + halb)) {
                continue;
            }
            let (d, weit) = zur_strasse(welt, p);
            if (streng < 3 || weit < 6. + halb) && welt.pruefe(a, p, d).is_ok() && (streng < 1 || !welt.auf_dem_hauptweg(a, p, d)) {
                gut.push((p, d));
                if gut.len() == 3 {
                    return gut;
                }
            }
        }
        if !gut.is_empty() {
            break;
        }
    }
    gut
}
/// `immer`: also where nothing asks for another one.
fn gute_plaetze(welt: &Welt, a: Art, immer: bool) -> Vec<(Ort, f32)> {
    // At the water or the rock not on the very edge of what still counts: a step beside it must do as well.
    if matches!(a, Art::Uferhaus | Art::Berghuette) {
        let ringsum = |p: Ort, d: f32| [[2.5, 0.], [-2.5, 0.], [0., 2.5], [0., -2.5]].iter().filter(|s| welt.pruefe(a, [p[0] + s[0], p[1] + s[1]], d).is_ok()).count() > 2;
        let gut = gute(welt, a, immer, &|p, d| !welt.auf_dem_hauptweg(a, p, d) && ringsum(p, d));
        if !gut.is_empty() {
            return gut;
        }
    }
    let gut = gute(welt, a, immer, &|p, d| !welt.auf_dem_hauptweg(a, p, d));
    if gut.is_empty() { gute(welt, a, immer, &|_, _| true) } else { gut }
}
fn gute(welt: &Welt, a: Art, immer: bool, frei: &dyn Fn(Ort, f32) -> bool) -> Vec<(Ort, f32)> {
    // A store belongs beside whoever drowns in goods.
    if let (Art::Lager, Some(b)) = (a, rat::ueberlauf(welt)) {
        let mut gut: Vec<(Ort, f32)> = vec![];
        for k in 0..500 {
            let (w, l) = (k as f32 * 2.399, 7. + (k as f32).sqrt() * 1.1);
            let p = [b.ort[0] + l * w.sin(), b.ort[1] + l * w.cos()];
            let d = blickrichtung(welt, p);
            if gut.len() < 3 && gut.iter().all(|g| abstand(g.0, p) > 9.) && welt.pruefe(a, p, d).is_ok() && frei(p, d) {
                gut.push((p, d));
            }
        }
        return gut;
    }
    let da = |a: Art| welt.bauten.iter().any(|b| b.art == a);
    // The quarry needs its face of rock, a seam of coal does not give it one.
    let folgt = match a {
        Art::Berghuette => Art::Steinbruch,
        Art::Uferhaus => Art::Fischer,
        Art::Forsthuette => Art::Saege,
        Art::Muehle if !da(a) => Art::Backstube,
        // Wanted for its wall, because the mill has none left.
        Art::Handwerkerhaus if !da(Art::Backstube) && welt.anbauplaetze(Art::Backstube).is_empty() => Art::Backstube,
        // The first farm feeds the village, a second one is only there for the sheep.
        Art::Bauernhof if da(a) => Art::Weide,
        Art::Bauernhof => Art::Acker,
        _ => return vec![],
    };
    // A first hut has room for the axe, the saw and the forester. A second one need only take what the first could not.
    let mut alle: Vec<Art> = match a {
        Art::Forsthuette => vec![Art::Holzfaeller, Art::Saege, Art::Foerster],
        // A second hut is as often wanted for the gallery as for the quarry.
        Art::Berghuette => vec![Art::Steinbruch, Art::Stollen],
        // One field does not feed anybody.
        Art::Bauernhof if folgt == Art::Acker => vec![Art::Acker; 2],
        _ => vec![folgt],
    };
    if da(a) {
        let ganz = alle.clone();
        alle.retain(|&x| !da(x) && welt.erlaubt(x) && welt.anbauplaetze(x).is_empty());
        if alle.is_empty() {
            if !immer {
                return vec![];
            }
            alle = ganz;
        }
    }
    // A mine alone will not help a village still waiting for its quarry. With two huts
    // the site must also belong to the new one, exactly as shown in the preview.
    let bruch = a == Art::Berghuette && !da(Art::Steinbruch);
    let mut probe = (bruch && da(a)).then(|| regeln::bauen::anbauten::Abstecken::neu(welt));
    let mut passt = |p, d| {
        if bruch {
            welt.taugt(a, p, d, folgt) && probe.as_mut().is_none_or(|w| w.plaetze(Some((a, p, d))).iter().any(|x| x.art == folgt))
        } else {
            alle.iter().any(|&x| welt.taugt(a, p, d, x))
        }
    };
    let mut versuche = 0;
    let um = welt.bauten[0].tuer();
    let mut gut: Vec<(Ort, f32)> = vec![];
    let fels = folgt == Art::Steinbruch;
    let bis = if fels || a == Art::Bauernhof { 9000 } else { 3600 };
    // Where wood grows right up to the rock a tree has to go: better that than no stone for ever.
    for k in 0..if fels { 2 * bis } else { bis } {
        let (k, roden) = (k % bis, k >= bis);
        if roden && !gut.is_empty() {
            break;
        }
        let (w, l) = (k as f32 * 2.399, (k as f32).sqrt() * 1.15);
        let p = [um[0] + l * w.sin(), um[1] + l * w.cos()];
        let nah = |r: f32| welt.land.baeume.iter().filter(|b| b.gefaellt.is_none() && abstand(b.ort, p) < r).count();
        if gut.iter().any(|g| abstand(g.0, p) < 11.) || !roden && nah(4.6) > 0 || a == Art::Forsthuette && nah(15.) < 9 {
            continue;
        }
        let d = blickrichtung(welt, p);
        if welt.pruefe(a, p, d).is_ok() && frei(p, d) && (!fels || passt(p, d)) {
            // Rather a hut with room for two than none at all.
            versuche += 1;
            if (matches!(a, Art::Forsthuette | Art::Muehle | Art::Handwerkerhaus) && versuche < 80 || a == Art::Bauernhof) && !welt.traegt_alle(a, p, d, &alle) {
                continue;
            }
            gut.push((p, d));
            if gut.len() == if folgt == Art::Acker { 12 } else { 3 } {
                break;
            }
        }
    }
    if folgt == Art::Acker {
        // The good soil first, as long as the way there does not eat it up.
        let wert = |p: Ort| (0..8).map(|k| k as f32 * 0.785).map(|w| welt.garben([p[0] + 17. * w.sin(), p[1] + 17. * w.cos()])).sum::<f32>() / 8. - abstand(p, um) * 0.08;
        gut.sort_by(|a, b| wert(b.0).total_cmp(&wert(a.0)));
        gut.truncate(3);
    }
    gut
}
/// The three fields around a farm where most would grow.
pub(crate) fn felder(welt: &Welt) -> Vec<(Ort, f32)> {
    let mut alle: Vec<(f32, Ort, f32)> = vec![];
    for b in welt.bauten.iter().filter(|b| b.art == Art::Bauernhof && b.fertig()) {
        for k in 0..240 {
            let (r, w) = (8. + (k as f32 / 240.).sqrt() * 28., k as f32 * 2.399);
            let o = [b.ort[0] + r * w.sin(), b.ort[1] + r * w.cos()];
            if welt.pruefe(Art::Acker, o, b.dreh).is_ok() && !welt.auf_dem_hauptweg(Art::Acker, o, b.dreh) {
                // A long way costs a few sheaves too.
                alle.push((welt.garben(o) - r * 0.08, o, b.dreh));
            }
        }
    }
    alle.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut gut: Vec<(Ort, f32)> = vec![];
    for (_, o, d) in alle {
        if gut.len() < 3 && gut.iter().all(|g| abstand(g.0, o) > 17.) {
            gut.push((o, d));
        }
    }
    if gut.is_empty() { welt.anbauplaetze(Art::Acker) } else { gut }
}

#[test]
fn am_anderen_fels_passen_huette_und_bruch() {
    use Art::*;
    let mut geprueft = 0;
    for saat in 0..8 {
        let mut w = Welt::neu(saat);
        w.offen = regeln::wunsch::REIHE.len() - 1;
        let ort = (0..6000)
            .step_by(7)
            .map(|k| {
                let (a, r) = (k as f32 * 2.399, (k as f32).sqrt() * 1.4);
                [r * a.sin(), r * a.cos() - 10.]
            })
            .find(|&p| w.pruefe(Berghuette, p, 0.).is_ok() && !w.taugt(Berghuette, p, 0., Steinbruch));
        let Some(ort) = ort else { continue };
        let id = w.stelle_hin(Berghuette, ort, 0.);
        if !w.fels_verbaut(id) {
            continue;
        }
        let gut = empfohlen(&w, Berghuette);
        assert!(!gut.is_empty(), "Tal {saat}");
        for (p, d) in gut {
            assert!(w.abstecken(Some((Berghuette, p, d))).iter().any(|x| x.art == Steinbruch));
        }
        geprueft += 1;
    }
    assert!(geprueft > 0);
}
