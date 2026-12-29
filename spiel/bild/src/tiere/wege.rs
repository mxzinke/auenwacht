//! Where an animal can go, who makes room for whom, and what draws it.
use super::*;

/// Who stands in another beast is shoved out of it: the light one gives way, equals share. Metres a second.
pub(super) fn schub(herde: &[Tier], leute: &[(Ort, f32, Wer, u32, bool)]) -> Vec<Option<Ort>> {
    let da: Vec<_> = herde.iter().enumerate().filter(|(_, t)| t.sichtbar && t.hoch <= 0.).map(|(i, t)| (i, t.ort)).collect();
    (0..herde.len())
        .map(|i| {
            let t = &herde[i];
            if !t.sichtbar || t.hoch > 0. || t.sorte.frei() {
                return None;
            }
            let leib = |t: &Tier| match (t.sorte.leib(), t.wuchs) {
                ((l, r, _), Wuchs::Jung) => (l * t.groesse, r * t.groesse, 0),
                ((l, r, rang), Wuchs::Rasse(_)) => (l * t.groesse, r * t.groesse, rang),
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
/// Which walls are near: a search for a way asks for thousands of spots, and the village has hundreds of houses.
#[derive(Default)]
pub(super) struct Mauern {
    pub hof: platz::Hofplan,
    /// Squares around the village and no further: the first of them, how many side by side, and the houses in each.
    ab: [i32; 2],
    reihe: i32,
    felder: Vec<Vec<usize>>,
}
impl Mauern {
    const FELD: f32 = 8.;
    fn feld(p: Ort) -> [i32; 2] {
        p.map(|v| (v / Self::FELD).floor() as i32)
    }
    pub(super) fn merke(&mut self, welt: &Welt) {
        let haeuser: Vec<_> = (mit_vieh(welt).enumerate().filter(|(_, b)| steht(b)))
            .map(|(i, b)| {
                // Out to the corner, and as wide as the widest beast.
                let r = b.mass()[0].hypot(b.mass()[1]) / 2. + 1.5;
                (i, Self::feld(b.ort.map(|v| v - r)), Self::feld(b.ort.map(|v| v + r)))
            })
            .collect();
        self.felder.iter_mut().for_each(Vec::clear);
        let Some((_, mut ab, mut bis)) = haeuser.first().copied() else { return };
        for (_, von, zu) in &haeuser {
            for k in 0..2 {
                (ab[k], bis[k]) = (ab[k].min(von[k]), bis[k].max(zu[k]));
            }
        }
        (self.ab, self.reihe) = (ab, bis[0] - ab[0] + 1);
        self.felder.resize_with((self.reihe * (bis[1] - ab[1] + 1)) as usize, Vec::new);
        for (i, von, zu) in haeuser {
            for z in von[1]..=zu[1] {
                for x in von[0]..=zu[0] {
                    self.felder[((z - ab[1]) * self.reihe + x - ab[0]) as usize].push(i);
                }
            }
        }
    }
    /// A crow startled into flight may have aimed straight at a house. Land in the open just short of it.
    pub(super) fn landung(&self, welt: &Welt, von: Ort, ziel: Ort) -> Option<Ort> {
        let frei = |p: Ort| !self.um(welt, p).any(|b| b.drin(p, 1.5));
        if frei(ziel) {
            return Some(ziel);
        }
        let weit = abstand(von, ziel);
        (1..weit.ceil() as usize).map(|k| [0, 1].map(|i| ziel[i] + (von[i] - ziel[i]) * (k as f32 / weit))).find(|&p| frei(p) && !welt.land.nass(p))
    }
    pub(super) fn um<'a>(&self, welt: &'a Welt, p: Ort) -> impl Iterator<Item = &'a regeln::Bau> {
        let [x, z] = [0, 1].map(|k| Self::feld(p)[k] - self.ab[k]);
        let drin = (0..self.reihe).contains(&x) && z >= 0;
        let da = move |i: usize| welt.bauten.get(i).or_else(|| mit_vieh(welt).nth(i));
        self.felder.get(if drin { (z * self.reihe + x) as usize } else { usize::MAX }).into_iter().flatten().filter_map(move |&i| da(i))
    }
}
/// May a beast step from where it is to there? Out of a spot that is shut on the map of ways it may, but not into a wall.
pub(super) fn tritt(welt: &Welt, mauern: &Mauern, t: &Tier, nach: Ort) -> bool {
    let rand = match t.sorte {
        Sorte::Huhn | Sorte::Katze => 0.15,
        _ => 0.5 * t.groesse,
    };
    // Look ahead with the width of the body. The last few centimetres are checked with the actual turn.
    if t.sorte.frei() && abstand(nach, t.ort) > 0.2 {
        let (lang, radius, _) = t.sorte.leib();
        if !mauern.hof.frei(nach, (radius + 0.5 * lang) * t.groesse) {
            return false;
        }
    }
    let naeher = |b: &regeln::Bau| abstand(b.ort, nach) < abstand(b.ort, t.ort);
    if welt.karte_frei(nach) {
        return !mauern.um(welt, nach).any(|b| in_der_wand(b, nach) && naeher(b));
    }
    !welt.karte_frei(t.ort) && !mauern.um(welt, nach).any(|b| b.drin(nach, rand) && naeher(b))
}
fn steht(b: &regeln::Bau) -> bool {
    b.fertig() && !b.art.offen() && !b.art.reihe()
}
fn in_der_wand(b: &regeln::Bau, p: Ort) -> bool {
    b.drin(p, 0.05) && !b.drin(p, -0.75)
}
/// The map of ways has fields of a metre: one may be open though a wall runs through its edge.
pub(super) fn im_mauerwerk(welt: &Welt, p: Ort) -> bool {
    mit_vieh(welt).any(|b| steht(b) && in_der_wand(b, p))
}
/// Along the walls stand barrows, crates and butts: too narrow for a sow.
pub(super) fn am_kram(welt: &Welt, p: Ort) -> bool {
    mit_vieh(welt).any(|b| !b.art.reihe() && b.drin(p, 1.7))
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
    let _p = landschaft::profil::teil("Tiere Umweg");
    // A sheet of the ground around the beast, further it never looks.
    const N: i32 = 256;
    let ab = von.map(|v| v.floor() - (N / 2) as f32);
    let feld = |p: Ort| {
        let [x, z] = [0, 1].map(|k| (p[k] - ab[k]).floor() as i32);
        ((0..N).contains(&x) && (0..N).contains(&z)).then_some((z * N + x) as usize)
    };
    let mitte = |i: usize| [(i as i32 % N) as f32 + ab[0] + 0.5, (i as i32 / N) as f32 + ab[1] + 0.5];
    let (Some(start), Some(ende)) = (feld(von), feld(ziel)) else { return vec![] };
    // A blocked destination cannot be reached by searching every square of the village.
    if start != ende && !frei(mitte(ende)) {
        return vec![];
    }
    // Where each spot was reached from. Several beasts get hungry in the same picture, and a table with hashing took milliseconds each.
    const LEER: u32 = u32::MAX;
    let mut her = vec![LEER; (N * N) as usize];
    her[start] = start as u32;
    let mut zahl = 1;
    let mut offen = std::collections::VecDeque::from([start]);
    while let Some(i) = offen.pop_front() {
        if i == ende {
            let mut weg = vec![ziel];
            let mut j = her[i] as usize;
            while j != start {
                weg.push(mitte(j));
                j = her[j] as usize;
            }
            return weg;
        }
        if zahl > 4096 {
            break;
        }
        let [x, z] = mitte(i);
        for p in [[x + 1., z], [x - 1., z], [x, z + 1.], [x, z - 1.]] {
            let Some(j) = feld(p) else { continue };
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kraehen_landen_vor_dem_haus() {
        let mut welt = Welt::neu(1);
        let ziel = [-55., -30.];
        let id = welt.stelle_hin(Art::Wohnhaus, ziel, 0.6);
        let mut mauern = Mauern::default();
        mauern.merke(&welt);
        let von = [-80., -30.];
        let p = mauern.landung(&welt, von, ziel).unwrap();
        assert!(!welt.bau(id).unwrap().drin(p, 1.5));
        assert_eq!(mauern.landung(&welt, von, p), Some(p));
    }
    #[test]
    fn das_raster_kennt_jede_wand() {
        let mut welt = Welt::neu(1);
        for k in 0..40 {
            let ort = [-105. + 23. * (k % 10) as f32, -100. + 55. * (k / 10) as f32];
            welt.stelle_hin([Art::Wohnhaus, Art::Stadtkirche, Art::Bauernhof, Art::Muehle][k % 4], ort, k as f32 * 0.7);
        }
        let mut mauern = Mauern::default();
        mauern.merke(&welt);
        let (mut drin, mut leer) = (0, 0);
        for k in 0..60_000 {
            let p = [(k as f32 * 0.6180).fract() * 256. - 128., (k as f32 * 0.7549).fract() * 256. - 128.];
            let gefragt = |b: &regeln::Bau| in_der_wand(b, p) || b.drin(p, 0.8);
            let alle: Vec<_> = welt.bauten.iter().filter(|b| steht(b) && gefragt(b)).map(|b| b.id).collect();
            let nah: Vec<_> = mauern.um(&welt, p).filter(|b| gefragt(b)).map(|b| b.id).collect();
            assert_eq!(alle, nah, "{p:?}");
            *if alle.is_empty() { &mut leer } else { &mut drin } += 1;
        }
        assert!(drin > 1000 && leer > 1000, "{drin} {leer}");
    }
}
