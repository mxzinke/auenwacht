//! What the eye sees of the people from sixty metres, houses in the way counted.
use regeln::leute::Haltung;
use regeln::*;

/// The hearts of the place: the well everybody passes, and the market square.
pub fn kerne(w: &Welt) -> Vec<Ort> {
    std::iter::once(regeln::hof::PLATZ).chain(w.bauten.iter().filter(|b| b.art == Art::Marktplatz && b.fertig()).map(|b| b.ort)).collect()
}
/// Height of a building as a box: a dwelling to its ridge. Held against real pictures the count is right to a seventh.
fn hoehe(b: &Bau) -> f32 {
    match b.art {
        Art::Wachturm | Art::Burg => 13.,
        Art::Stadtkirche => 14.,
        Art::Acker | Art::Weide | Art::Weg | Art::Marktplatz | Art::Steinbruch | Art::Marktkreuz => 0.,
        Art::Mauer | Art::Tor => 3.,
        Art::Wohnhaus | Art::Handwerkerhaus => 9.5,
        Art::Bauernhof | Art::Taverne | Art::Gaestehaus | Art::Lager => 8.5,
        _ => 4.5,
    }
}
/// Everybody in the picture of a camera as the player has it: 60 m away, 0.6 steep, 36 degrees, 16:10.
pub fn sichtbar(w: &Welt, mitte: Ort, dreh: f32, weit: f32) -> Vec<&Mensch> {
    im_rahmen(w, mitte, dreh, weit).into_iter().filter(|x| !x.2).map(|x| x.0).collect()
}
/// The same with where they are in it, 0 to 1 from the top left, and whether a house hides them.
pub fn im_rahmen(w: &Welt, mitte: Ort, dreh: f32, weit: f32) -> Vec<(&Mensch, [f32; 2], bool)> {
    let (s, c) = dreh.sin_cos();
    let (sn, cn) = 0.6f32.sin_cos();
    let auge = [mitte[0] + weit * s * cn, w.land.y(mitte) + weit * sn, mitte[1] + weit * c * cn];
    let (hoch, quer) = ((18f32).to_radians().tan(), (18f32).to_radians().tan() * 1.6);
    let haeuser: Vec<(&Bau, f32, f32)> =
        w.bauten.iter().filter(|b| b.fertig() && hoehe(b) > 0.).map(|b| (b, w.land.y(b.ort) + hoehe(b), b.mass()[0].hypot(b.mass()[1]) / 2.)).collect();
    let brunnen = kerne(w);
    w.leute
        .iter()
        .filter(|m| m.drin.is_none() && m.tot().is_none() && !m.fort && m.haltung != Haltung::Liegen)
        .filter_map(|m| {
            let p = [m.ort[0], w.land.y(m.ort) + 1.2, m.ort[1]];
            let d = [p[0] - auge[0], p[1] - auge[1], p[2] - auge[2]];
            // Along the view, to the right, up.
            let tief = -(d[0] * s * cn + d[1] * sn + d[2] * c * cn);
            let rechts = d[0] * c - d[2] * s;
            let auf = -d[0] * s * sn + d[1] * cn - d[2] * c * sn;
            if tief < 1. || (rechts / tief).abs() > quer || (auf / tief).abs() > hoch {
                return None;
            }
            // Backwards along the line of sight until it is above every roof.
            let verdeckt = (1..20).any(|k| {
                let t = k as f32 * 0.9 / weit;
                let q = [p[0] - d[0] * t, p[1] - d[1] * t, p[2] - d[2] * t];
                // The little roofs of the wells hide those behind them.
                q[1] < w.land.y([q[0], q[2]]) + 3.4 && brunnen.iter().any(|o| abstand(*o, [q[0], q[2]]) < 1.5) && q[1] > w.land.y([q[0], q[2]]) + 2.
                    || haeuser.iter().any(|(b, h, r)| q[1] < *h && abstand(b.ort, [q[0], q[2]]) < *r && b.drin([q[0], q[2]], -0.2))
            });
            Some((m, [0.5 + rechts / tief / quer / 2., 0.5 - auf / tief / hoch / 2.], verdeckt))
        })
        .collect()
}
/// The mean of eight looks around.
pub fn im_mittel(w: &Welt, mitte: Ort) -> f32 {
    (0..8).map(|k| sichtbar(w, mitte, 0.35 + k as f32 * std::f32::consts::TAU / 8., 60.).len()).sum::<usize>() as f32 / 8.
}
