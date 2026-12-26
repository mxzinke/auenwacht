//! Where an animal can go, who makes room for whom, and what draws it.
use super::*;

/// Who stands in another beast is shoved out of it: the light one gives way, equals share. Metres a second.
pub(super) fn schub(herde: &[Tier], leute: &[(Ort, f32, Wer, u32, bool)]) -> Vec<Option<Ort>> {
    // Half the length between two circles, their radius, and who yields to whom.
    let leib = |s: Sorte| match s {
        Sorte::Huhn => (0.11, 0.2, 0),
        Sorte::Katze => (0.12, 0.15, 1),
        Sorte::Hund | Sorte::Fuchs => (0.3, 0.2, 2),
        Sorte::Schaf | Sorte::Reh => (0.32, 0.27, 3),
        Sorte::Schwein => (0.36, 0.28, 4),
        Sorte::Ochse => (0.75, 0.45, 5),
        Sorte::Kraehe => (0., 0.12, 0),
    };
    let da: Vec<_> = herde.iter().enumerate().filter(|(_, t)| t.sichtbar && t.hoch <= 0.).map(|(i, t)| (i, t.ort)).collect();
    (0..herde.len())
        .map(|i| {
            let t = &herde[i];
            if !t.sichtbar || t.hoch > 0. {
                return None;
            }
            let leib = |t: &Tier| match (leib(t.sorte), t.wuchs) {
                ((l, r, _), Wuchs::Jung) => (l * t.groesse, r * t.groesse, 0),
                (x, _) => x,
            };
            let (l, r, rang) = leib(t);
            let mut aus = [0f32; 2];
            for &(j, o) in &da {
                if (o[0] - t.ort[0]).abs() > 2.4 || (o[1] - t.ort[1]).abs() > 2.4 || j == i {
                    continue;
                }
                let n = &herde[j];
                let (ln, rn, rangn) = leib(n);
                // Whoever is under way goes round the one that eats or rests.
                let (geht, steht) = (t.ziel.is_some(), n.ziel.is_none());
                if if geht == steht { !geht } else { rang > rangn } {
                    continue;
                }
                // On the very same spot the shoves cancel out: each leaves its own way.
                if abstand(t.ort, n.ort) < 0.05 {
                    aus = [(i as f32 * 2.4).sin(), (i as f32 * 2.4).cos()];
                }
                for (a, b) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)] {
                    let p = [t.ort[0] + a * l * t.blick.sin(), t.ort[1] + a * l * t.blick.cos()];
                    let q = [n.ort[0] + b * ln * n.blick.sin(), n.ort[1] + b * ln * n.blick.cos()];
                    let (d, soll) = (abstand(p, q).max(0.02), (r + rn) * 0.95);
                    if d < soll {
                        let k = (soll - d) * if rang == rangn && geht != steht { 1.5 } else { 3. } / d;
                        aus = [aus[0] + (p[0] - q[0]) * k, aus[1] + (p[1] - q[1]) * k];
                    }
                }
            }
            // People do not get out of the way of a beast, it gets out of theirs.
            let mut eilt = 0.7;
            for (o, ..) in leute.iter().filter(|m| (m.0[0] - t.ort[0]).abs() < 1.6 && (m.0[1] - t.ort[1]).abs() < 1.6) {
                let (s, c) = t.blick.sin_cos();
                let laengs = ((o[0] - t.ort[0]) * s + (o[1] - t.ort[1]) * c).clamp(-l, l);
                let p = [t.ort[0] + laengs * s, t.ort[1] + laengs * c];
                let (d, soll) = (abstand(p, *o), r + 0.2);
                if d < soll {
                    // Astride of it: out to the side.
                    let hin = if d > 0.03 { [(p[0] - o[0]) / d, (p[1] - o[1]) / d] } else { [c, -s] };
                    aus = [aus[0] + hin[0] * (soll - d) * 8., aus[1] + hin[1] * (soll - d) * 8.];
                    eilt = 1.5;
                }
            }
            let w = aus[0].hypot(aus[1]);
            (w > 0.02).then(|| aus.map(|x| x * (eilt / w).min(1.)))
        })
        .collect()
}
/// May a beast step from where it is to there? Out of a spot that is shut on the map of ways it may, but not into a wall.
pub(super) fn tritt(welt: &Welt, t: &Tier, nach: Ort) -> bool {
    let rand = match t.sorte {
        Sorte::Huhn | Sorte::Katze => 0.15,
        _ => 0.5 * t.groesse,
    };
    let naeher = |b: &regeln::Bau| abstand(b.ort, nach) < abstand(b.ort, t.ort);
    if welt.karte_frei(nach) {
        return !im_mauerwerk(welt, nach, naeher);
    }
    !welt.karte_frei(t.ort) && !waende(welt).any(|b| b.drin(nach, rand) && naeher(b))
}
fn waende(welt: &Welt) -> impl Iterator<Item = &regeln::Bau> {
    welt.bauten.iter().filter(|b| b.fertig() && !b.art.offen() && !b.art.reihe())
}
/// The map of ways has fields of a metre: one may be open though a wall runs through its edge.
pub(super) fn im_mauerwerk(welt: &Welt, p: Ort, gilt: impl Fn(&regeln::Bau) -> bool) -> bool {
    waende(welt).any(|b| b.drin(p, 0.05) && !b.drin(p, -0.75) && gilt(b))
}
/// Along the walls stand barrows, crates and butts: too narrow for a sow.
pub(super) fn am_kram(welt: &Welt, p: Ort) -> bool {
    welt.bauten.iter().any(|b| !b.art.reihe() && b.drin(p, 1.7))
}
/// The nearest person who does something an animal is curious about.
pub(super) fn reiz(welt: &Welt, ort: Ort, weit: f32, was: impl Fn(&Mensch) -> bool) -> Option<Ort> {
    let nah = welt.leute.iter().filter(|m| m.drin.is_none() && m.tot.is_none() && abstand(m.ort, ort) < weit && was(m));
    nah.map(|m| m.ort).min_by(|a, b| abstand(*a, ort).total_cmp(&abstand(*b, ort)))
}
pub(super) fn gerade(von: Ort, ziel: Ort, frei: impl Fn(Ort) -> bool) -> bool {
    let n = (abstand(von, ziel) * 3.).ceil() as usize;
    (1..=n).all(|i| {
        let q = i as f32 / n as f32;
        frei([von[0] + (ziel[0] - von[0]) * q, von[1] + (ziel[1] - von[1]) * q])
    })
}
// Only look for a detour when the direct return is blocked.
pub(super) fn futterweg(von: Ort, ziel: Ort, frei: impl Fn(Ort) -> bool) -> Vec<Ort> {
    if gerade(von, ziel, &frei) {
        return vec![ziel];
    }
    let (Some(start), Some(ende)) = (regeln::Land::feld(von), regeln::Land::feld(ziel)) else { return vec![] };
    // Where each spot was reached from. Several beasts get hungry in the same picture, and a table with hashing took milliseconds each.
    const LEER: u32 = u32::MAX;
    let mut her = vec![LEER; regeln::land::N * regeln::land::N];
    her[start] = start as u32;
    let mut zahl = 1;
    let mut offen = std::collections::VecDeque::from([start]);
    while let Some(i) = offen.pop_front() {
        if i == ende {
            let mut weg = vec![ziel];
            let mut j = her[i] as usize;
            while j != start {
                weg.push(regeln::Land::ort(j));
                j = her[j] as usize;
            }
            return weg;
        }
        if zahl > 4096 {
            break;
        }
        let [x, z] = regeln::Land::ort(i);
        for p in [[x + 1., z], [x - 1., z], [x, z + 1.], [x, z - 1.]] {
            let Some(j) = regeln::Land::feld(p) else { continue };
            if her[j] == LEER && frei(p) {
                her[j] = i as u32;
                zahl += 1;
                offen.push_back(j);
            }
        }
    }
    vec![]
}

/// How far a point lies from the way between two others.
pub(super) fn neben(p: Ort, a: Ort, b: Ort) -> f32 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let k = (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-4)).clamp(0., 1.);
    abstand(p, [a[0] + d[0] * k, a[1] + d[1] * k])
}
/// Whether the way of a sheep would end in the trough or lead through it.
pub(super) fn am_trog(b: &regeln::Bau, von: Ort, nach: Ort) -> bool {
    let trog = b.welt(TROG);
    abstand(nach, trog) < 1.3 || abstand(von, trog) > 1.3 && neben(trog, von, nach) < 1.3
}
