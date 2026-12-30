//! How the stand-ins fence their village: take the suggested ring, later the better stage.
use regeln::*;

pub fn naechster(w: &Welt, bis: u8) -> Option<Befehl> {
    // Once every two minutes, and never while a wall is still going up.
    if bis == 0 || !w.erlaubt(Art::Mauer) || (w.zeit / 10.).round() as u64 % 12 > 1 || w.bauten.iter().any(|b| b.art.wehr() && !b.fertig()) {
        return None;
    }
    if !w.bauten.iter().any(|b| b.art.wehr()) {
        // Trees first for roofs, then for points, and the oven before both, the order the trades come in: forty stakes swallow the boards for mill and
        // oven, and a ring round a farm still going up leaves no room for its fields.
        let ofen = w.bauten.iter().any(|b| b.art == Art::Backstube && b.fertig()) || w.tag() >= 12;
        let genug = ofen && w.bestand(Ware::Stamm) >= 12 && w.dorf().count() >= 24;
        return genug.then(|| w.ring_vorschlag()).flatten().map(|punkte| Befehl::Zug { punkte, zu: true });
    }
    // Everything stands and the ring is open: whoever looks sees the hole and closes it.
    if !w.ring.zu
        && let Some(b) = luecke(w)
    {
        return Some(b);
    }
    w.ausbau().filter(|a| a.0 < bis && w.bestand(Ware::Stein) >= 16 && w.dorf().count() >= 60).map(|_| Befehl::Ausbau)
}
fn luecke(w: &Welt) -> Option<Befehl> {
    let zug: Vec<(Ort, Ort)> = w.bauten.iter().filter(|b| b.art != Art::Eckturm).filter_map(|b| b.wehr.as_ref()).map(|x| (x.a, x.b)).collect();
    let mut enden: Vec<Ort> = zug.iter().flat_map(|x| [x.0, x.1]).filter(|e| !w.land.nass(*e)).collect();
    let alle = enden.clone();
    enden.retain(|e| alle.iter().filter(|x| abstand(**x, *e) < 0.3).count() == 1);
    let mut paare: Vec<(f32, Ort, Ort)> =
        enden.iter().enumerate().flat_map(|(i, a)| enden[i + 1..].iter().map(move |b| (abstand(*a, *b), *a, *b))).filter(|x| (2. ..40.).contains(&x.0)).collect();
    paare.sort_by(|a, b| a.0.total_cmp(&b.0));
    let enge = paare.first().copied();
    for (l, a, b) in paare {
        let quer = [(b[1] - a[1]) / l, (a[0] - b[0]) / l];
        for d in [0., 5., -5., 9., -9., 14., -14.] {
            let m = [(a[0] + b[0]) / 2. + quer[0] * d, (a[1] + b[1]) / 2. + quer[1] * d];
            let punkte = if d == 0. { vec![a, b] } else { vec![a, m, b] };
            let z = w.zug(&punkte, false, &[]);
            if z.stuecke.iter().any(|s| !s.natur) && z.stuecke.iter().all(|s| s.nein.is_none()) {
                return Some(Befehl::Zug { punkte, zu: false });
            }
        }
    }
    // No way round: what stands in the gap has to go. It will find another place.
    let (l, a, b) = enge.filter(|x| x.0 < 16.)?;
    let im_weg = |o: Ort| {
        let t = (((o[0] - a[0]) * (b[0] - a[0]) + (o[1] - a[1]) * (b[1] - a[1])) / (l * l)).clamp(0., 1.);
        abstand(o, [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]) < 6.
    };
    w.bauten
        .iter()
        .find(|x| x.fertig() && !x.abriss() && !w.wird_abgerissen(x.id) && !x.art.wehr() && !x.art.burgteil() && !x.art.vorhaben() && x.art != Art::Weg && im_weg(x.ort))
        .map(|x| Befehl::Abriss(x.id))
}
