//! Leave room for both ends of a beast as it walks, turns and lies down.
use super::*;
use platz::Hofplan;

#[derive(Clone, Copy)]
struct Leib {
    ort: Ort,
    vor: Ort,
    lang: f32,
    breit: f32,
    /// A little more for a passer-by, only a warning for his next step.
    puffer: f32,
}
impl Leib {
    fn neu(s: Sorte, groesse: f32, ort: Ort, w: f32) -> Self {
        let (l, r, _) = s.leib();
        // Hens leave their coop in a group and need room to turn past each other.
        // The dog often follows someone through a narrow passage. Leave room for his shoulders.
        let puffer = match s {
            Sorte::Huhn => 0.16,
            Sorte::Hund => 0.18,
            _ => 0.,
        };
        Self { ort, vor: [w.sin(), w.cos()], lang: l * groesse, breit: r * groesse, puffer }
    }
    fn bei(self, s: f32) -> Ort {
        [0, 1].map(|i| self.ort[i] + s * self.vor[i])
    }
    fn naechster(self, p: Ort) -> Ort {
        let [x, z] = [0, 1].map(|i| p[i] - self.ort[i]);
        self.bei((x * self.vor[0] + z * self.vor[1]).clamp(-self.lang, self.lang))
    }
    /// The closest pair on two spines, including a crossing.
    fn paar(self, n: Self) -> (Ort, Ort) {
        if n.lang == 0. {
            return (self.naechster(n.ort), n.ort);
        }
        let mut paar = (self.ort, n.ort);
        let mut d = f32::MAX;
        for i in [-1., 1.] {
            let (a, b) = (self.bei(i * self.lang), n.bei(i * n.lang));
            for (p, q) in [(a, n.naechster(a)), (self.naechster(b), b)] {
                let l = abstand(p, q);
                if l < d {
                    d = l;
                    paar = (p, q);
                }
            }
        }
        let quer = |a: Ort, b: Ort| a[0] * b[1] - a[1] * b[0];
        let k = quer(self.vor, n.vor);
        let o = [0, 1].map(|i| n.ort[i] - self.ort[i]);
        if k.abs() > 0.0001 && quer(o, n.vor).abs() <= self.lang * k.abs() && quer(o, self.vor).abs() <= n.lang * k.abs() {
            let p = self.bei(quer(o, n.vor) / k);
            return (p, p);
        }
        paar
    }
}

#[derive(Default)]
pub(super) struct Nachbarn {
    alle: Vec<(i64, Leib)>,
    nah: Vec<Leib>,
}

impl Nachbarn {
    pub fn merke<'a>(&mut self, welt: &Welt, leute: &crate::leute::Leute, tiere: impl Iterator<Item = &'a Tier>) {
        self.alle.clear();
        // What the eye sees lies a fraction of a step behind what the rules already know.
        for m in welt.leute.iter().filter(|m| m.hoch < 0.75) {
            let mut mensch = |ort, breit, puffer| self.alle.push((0, Leib { ort, vor: [0.; 2], lang: 0., breit, puffer }));
            if let Some(p) = leute.ort(m.id) {
                mensch([p.x, p.z], 0.21, 0.13);
            }
            if m.drin.is_none() {
                mensch(m.ort, 0.21, 0.13);
                if let Some(&z) = m.pfad.last()
                    && m.tempo > 0.2
                {
                    // The whole next stride, so a hen steps sideways instead of being chased along the path.
                    let d = abstand(m.ort, z).max(0.01);
                    let vor = [0, 1].map(|i| (z[i] - m.ort[i]) / d);
                    let lang = 0.5 * (0.6 * m.tempo).min(d);
                    let ort = [0, 1].map(|i| m.ort[i] + lang * vor[i]);
                    self.alle.push((0, Leib { ort, vor, lang, breit: 0., puffer: 0.34 }));
                }
            }
        }
        // Somebody may step through a door during the very next picture.
        for b in welt.bauten.iter().filter(|b| b.fertig() && !b.art.offen() && !b.art.reihe()) {
            self.alle.push((0, Leib { ort: b.tuer(), vor: [0.; 2], lang: 0., breit: 0., puffer: 0.5 }));
        }
        for t in tiere.filter(|t| t.sichtbar && t.hoch <= 0.) {
            self.alle.push((t.knoten.instance_id().to_i64(), Leib::neu(t.sorte, t.groesse, t.ort, t.blick)));
        }
    }

    /// The next one must already see where this one has put its paws.
    pub fn weiche(&mut self, t: &mut Tier, hof: &Hofplan, welt: &Welt, von: Ort, sah: f32, dt: f32) {
        let id = t.knoten.instance_id().to_i64();
        self.nah.clear();
        let neu = t.lage.is_none();
        let r = if neu { 10. } else { 3. + abstand(von, t.ort) };
        self.nah.extend(self.alle.iter().filter(|(i, b)| *i != id && (b.ort[0] - von[0]).abs() < r && (b.ort[1] - von[1]).abs() < r).map(|&(_, b)| b));
        let um = Platz { hof, nah: &self.nah };
        let mut b = Leib::neu(t.sorte, t.groesse, t.ort, t.blick);
        if neu {
            b.ort = um.anfang(b, |p| welt.karte_frei(p));
        } else {
            let dreh = (t.blick - sah).sin().atan2((t.blick - sah).cos());
            b.ort = um.schritt(b, von, sah, dreh, dt);
            // In a narrow gap the shoulders may fit, but the turn would not.
            if dreh.abs() > 0.001 && um.luft(b).2 < 0. {
                let vorher = Leib::neu(t.sorte, t.groesse, von, sah);
                if um.luft(vorher).2 >= 0. {
                    b = vorher;
                    t.blick = sah;
                }
            }
        }
        // If a correction would instantly reverse the last step, brake first where there is room.
        if dt > 0. {
            let v = [0, 1].map(|i| (b.ort[i] - von[i]) / dt);
            if !neu && v[0] * t.stoss[0] + v[1] * t.stoss[1] < 0. && um.luft(Leib { ort: von, ..b }).2 >= 0. {
                b.ort = von;
                t.stoss = [0.; 2];
            } else {
                t.stoss = if neu { [0.; 2] } else { v };
            }
        }
        t.ort = b.ort;
        self.stand(t);
    }

    pub fn stand(&mut self, t: &Tier) {
        let id = t.knoten.instance_id().to_i64();
        let b = Leib::neu(t.sorte, t.groesse, t.ort, t.blick);
        if let Some(e) = self.alle.iter_mut().find(|e| e.0 == id) {
            e.1 = b;
        } else {
            self.alle.push((id, b));
        }
    }
}

struct Platz<'a> {
    hof: &'a Hofplan,
    nah: &'a [Leib],
}

impl Platz<'_> {
    /// Room to spare, the direction out, and the actual gap without the room for an approaching foot.
    fn luft(&self, b: Leib) -> (f32, Ort, f32) {
        let mut eng = (f32::MAX, [0.; 2]);
        let mut platz = f32::MAX;
        let ende = [-1., -0.5, 0., 0.5, 1.].map(|k| b.bei(b.lang * k));
        for k in self.hof.bei(b.ort) {
            for p in ende {
                let (d, hin) = k.abstand(p);
                platz = platz.min(d);
                // Leave room for the handrail.
                let d = if k.art == platz::Hindernis::Treppe { d - 0.08 } else { d };
                if d < eng.0 {
                    eng = (d, hin);
                }
            }
        }
        for &n in self.nah {
            let (p, q) = b.paar(n);
            let d = abstand(p, q);
            // The broad circles leave time to react, the segment looks ahead along the path.
            if n.breit > 0. {
                platz = platz.min(d - n.breit);
            }
            let ab = d - n.breit - n.puffer;
            if ab < eng.0 {
                let hin = if d > 0.001 { [0, 1].map(|i| (p[i] - q[i]) / d) } else { [b.vor[1], -b.vor[0]] };
                eng = (ab, hin);
            }
        }
        (eng.0 - b.breit - b.puffer - 0.045, eng.1, platz - b.breit)
    }
    /// Only before the first picture: born by a door, sometimes right inside the stairs.
    fn anfang(&self, b: Leib, frei: impl Fn(Ort) -> bool) -> Ort {
        if self.luft(b).0 >= 0. {
            return b.ort;
        }
        for k in 1..=28 {
            let r = k as f32 * 0.25;
            for i in 0..(8 * k) {
                let (s, c) = (i as f32 * std::f32::consts::TAU / (8 * k) as f32).sin_cos();
                let ort = [b.ort[0] + s * r, b.ort[1] + c * r];
                if frei(ort) && self.luft(Leib { ort, ..b }).0 >= 0. {
                    return ort;
                }
            }
        }
        b.ort
    }
    /// Slide along the face of a barrel or fence. A fast frame is split so even a thin rail cannot be crossed.
    fn schritt(&self, b: Leib, von: Ort, sah: f32, dreh: f32, dt: f32) -> Ort {
        let n = ((abstand(von, b.ort) + dreh.abs() * b.lang) / 0.10).ceil().clamp(1., 64.) as usize;
        let mut ort = von;
        let schritt = [0, 1].map(|i| (b.ort[i] - von[i]) / n as f32);
        for i in 1..=n {
            let (s, c) = (sah + dreh * i as f32 / n as f32).sin_cos();
            let start = ort;
            let ziel = [0, 1].map(|j| start[j] + schritt[j]);
            let weit = 3.8 * dt / n as f32;
            let luft = |ort| self.luft(Leib { ort, vor: [s, c], ..b });
            let (mut d, mut hin, _) = luft(ziel);
            ort = ziel;
            if d >= -0.0001 {
                continue;
            }
            // Project the step onto the obstacle. A second face may cut the first one short.
            for _ in 0..4 {
                ort = [0, 1].map(|j| ort[j] - d * hin[j]);
                let l = abstand(start, ort);
                if l > weit {
                    ort = [0, 1].map(|j| start[j] + (ort[j] - start[j]) * weit / l);
                }
                (d, hin, _) = luft(ort);
                if d >= -0.0001 {
                    break;
                }
            }
            if d < -0.0001 {
                // In a corner choose the way out that leaves the most room, including standing still.
                // Bouncing between the two normals would send it back into the first obstacle.
                let wert = |o| {
                    let (weich, _, hart) = luft(o);
                    1000. * hart.min(0.) + weich.min(0.) - 0.08 * abstand(o, ziel)
                };
                let mut best = wert(ort);
                let still = wert(start);
                if still > best {
                    ort = start;
                    best = still;
                }
                let weit = weit.min(abstand(start, ziel) + (-luft(start).0).max(0.) + 0.5 * dt / n as f32);
                // When squeezed between feet and a wall a shorter step may still fit.
                for (teil, zahl) in [(1., 12), (0.25, 24), (0.5, 24), (0.75, 24), (1., 24)] {
                    if zahl > 12 && luft(ort).2 >= 0. {
                        break;
                    }
                    for i in 0..zahl {
                        let (s, c) = (i as f32 * std::f32::consts::TAU / zahl as f32).sin_cos();
                        let o = [start[0] + s * weit * teil, start[1] + c * weit * teil];
                        let w = wert(o);
                        if w > best {
                            best = w;
                            ort = o;
                        }
                    }
                }
            }
        }
        ort
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use platz::Hindernis::*;

    #[test]
    fn weder_im_fass_noch_auf_der_treppe() {
        for s in Sorte::ALLE.into_iter().filter(|s| s.frei()) {
            for art in [Wand, Treppe, Hof, Zaun, Stand, Ware] {
                let mut hof = Hofplan::default();
                hof.stelle(art, ([0.; 2], 0.3, [5., if art == Zaun { 0.05 } else { 1. }]));
                let platz = Platz { hof: &hof, nah: &[] };
                let mut b = Leib::neu(s, 1.1, [0.; 2], 0.);
                b.ort = platz.anfang(b, |_| true);
                assert!(platz.luft(b).0 >= 0.);
                b.ort = [0., -2.];
                for _ in 0..22 {
                    let von = b.ort;
                    b.ort[1] += 0.12;
                    b.ort = platz.schritt(b, von, 0., 0., 1. / 30.);
                    assert!(platz.luft(b).0 >= -0.001 && b.ort[1] < 0., "{s:?} {art:?} {:?}", b.ort);
                    assert!(abstand(von, b.ort) <= 0.128);
                }
                // Even when fast-forwarding, the two ends of the step do not suffice.
                let von = [0., -2.];
                b.ort = [0., 2.];
                assert!(platz.schritt(b, von, 0., 0., 1.4)[1] < 0.);
            }
        }
    }

    #[test]
    fn ein_ruhendes_tier_weicht_einem_vorbeigehenden_aus() {
        let hof = Hofplan::default();
        for s in Sorte::ALLE.into_iter().filter(|s| s.frei()) {
            let mut b = Leib::neu(s, 1., [0.; 2], 0.);
            for i in 0..90 {
                let mensch = Leib { ort: [0.18, i as f32 * 0.05 - 2.], vor: [0.; 2], lang: 0., breit: 0.21, puffer: 0.11 };
                let platz = Platz { hof: &hof, nah: &[mensch] };
                let von = b.ort;
                b.ort = platz.schritt(b, von, 0., 0., 1. / 30.);
                assert!(abstand(b.naechster(mensch.ort), mensch.ort) >= b.breit + 0.2, "{s:?} {i}");
                assert!(abstand(von, b.ort) <= 0.128);
            }
            let platz = Platz { hof: &hof, nah: &[b] };
            let quer = Leib::neu(Sorte::Hund, 1., b.ort, 1.57);
            assert!(platz.luft(quer).0 < 0.);
            let ort = platz.anfang(quer, |_| true);
            assert!(platz.luft(Leib { ort, ..quer }).0 >= 0.);
        }
    }
}
