//! What each kind does with its day: shy first, then hungry, then whatever it likes.
use super::*;

impl Tiere {
    /// Turns on its feet towards somebody; true as long as that takes.
    pub(super) fn wendet(&mut self, t: &mut Tier, ort: Ort, dt: f32) -> bool {
        let w = (ort[0] - t.ort[0]).atan2(ort[1] - t.ort[1]);
        let dreh = (w - t.blick + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        if dreh.abs() < 0.35 {
            return false;
        }
        // No faster than the legs can follow.
        let flink = match t.sorte {
            Sorte::Huhn | Sorte::Katze | Sorte::Kraehe => 3.2,
            Sorte::Hund => 2.4,
            _ => 1.2,
        } * dt;
        t.blick += dreh.clamp(-flink, flink);
        t.noch = 0.;
        self.stelle(t, if matches!(t.sorte, Sorte::Katze | Sorte::Kraehe) { "sitzen" } else { "stehen" });
        true
    }
    pub(super) fn lebe(
        &mut self,
        t: &mut Tier,
        welt: &Welt,
        haeuser: &crate::haeuser::Haeuser,
        leute: &[(Ort, f32, Wer, u32, bool)],
        nacht: bool,
        dt: f32,
        schlaege: &mut Vec<Schlag>,
        schur: bool,
    ) {
        if dt <= 0. {
            return;
        }
        t.noch -= dt;
        // Whoever gets up does that first.
        t.steif = (t.steif - dt).max(0.);
        if t.steif > 0. {
            return;
        }
        t.schreck = (t.schreck - dt).max(0.);
        (t.bang, t.taub) = ((t.bang - dt).max(0.), (t.taub - dt).max(0.));
        if t.hoch != t.ast && !kraehe::luft(t.clip) {
            t.hoch += (t.ast - t.hoch) * (dt / t.sinkt.max(dt)).min(1.);
            t.sinkt -= dt;
        }
        if !t.anreise.is_empty() && t.ziel.is_none() {
            t.ziel = t.anreise.pop();
        }
        let heim = haus(welt, t.heim);
        let mauern = &*self.mauern.clone();
        // What burns, fights or makes a noise comes before everything else.
        let gefahr = was_schreckt(&self.gefahren, t.sorte, t.ort, t.taub > 0.).filter(|_| !schur);
        // Whoever is in hears nothing of it, unless it is the own roof.
        let drin = nacht && schluepft(t.sorte) && t.ziel.is_none() && t.noch > 100.;
        if drin && gefahr.is_some_and(|g| g.was == Schreck::Feuer && abstand(g.ort, t.ort) < 9.) {
            t.noch = 0.;
        }
        let gefahr = gefahr.filter(|_| t.noch <= 100.);
        if let Some(g) = gefahr
            && self.antworte(t, welt, g, dt, schlaege)
        {
            return;
        }
        // Then shyness: each kind keeps its distance.
        let scheu = match t.sorte {
            Sorte::Huhn => 1.15,
            Sorte::Reh => 17.,
            // Who walks below the tree is no matter.
            Sorte::Kraehe if t.ast > 4. => 0.,
            Sorte::Kraehe => 6.,
            Sorte::Katze => 0.7,
            // Sheep let one come close, and trot off only before one steps on them.
            Sorte::Schaf if !schur => 1.35,
            _ => 0.,
        };
        let flucht = gefahr.filter(|g| antwort(t.sorte, g.was) == Antwort::Flieht).map(|g| (g.ort, 2., Wer::Mann, 0, false));
        if (scheu > 0. || flucht.is_some()) && t.schreck <= 0. {
            let nah = |l: &&(Ort, f32, Wer, u32, bool)| {
                let x = l.0[0] - t.ort[0];
                let z = l.0[1] - t.ort[1];
                x * x + z * z < scheu * scheu
            };
            if let Some(l) = flucht.as_ref().or_else(|| leute.iter().filter(|l| l.1 > 0.2 || t.sorte == Sorte::Reh).find(nah)) {
                let w = (t.ort[0] - l.0[0]).atan2(t.ort[1] - l.0[1]) + (self.z() - 0.5) * 1.1;
                if t.sorte == Sorte::Schaf {
                    // Within the fence, not into another, and rather to the side than ahead of the feet.
                    let ziel = heim.and_then(|b| {
                        [0., 0.8, -0.8, 1.5, -1.5, 2.2, -2.2].into_iter().map(|d| [t.ort[0] + 1.7 * (w + d).sin(), t.ort[1] + 1.7 * (w + d).cos()]).find(|&p| {
                            b.drin(p, -0.6)
                                && !am_trog(b, t.ort, p)
                                && leute.iter().all(|m| neben(m.0, t.ort, p) > 0.6 || abstand(m.0, t.ort) < 0.6)
                                && self.wolle.iter().all(|w| w.1 == t.nr && w.0 == t.heim || abstand(w.3, p) > 1.1)
                        })
                    });
                    t.schreck = 1.2;
                    if ziel.is_some() {
                        t.hunger.platz = None;
                        t.hunger.weg.clear();
                        (t.ziel, t.eilig) = (ziel, true);
                    }
                    return self.lebe(t, welt, haeuser, &[], nacht, dt, schlaege, false);
                }
                // A deer with its back to the thicket looks for a way past, and without one it freezes.
                let frei = |w: f32| t.sorte != Sorte::Reh || (1..=6).all(|k| tritt(welt, mauern, t, [t.ort[0] + k as f32 * w.sin(), t.ort[1] + k as f32 * w.cos()]));
                let Some(w) = [0., 0.5, -0.5, 1., -1., 1.5, -1.5].into_iter().map(|d| w + d).find(|w| frei(*w)) else {
                    t.schreck = 2.;
                    return self.lebe(t, welt, haeuser, &[], nacht, dt, schlaege, schur);
                };
                let r = match t.sorte {
                    Sorte::Reh => 26.,
                    Sorte::Kraehe => 34.,
                    _ => 1.6,
                };
                t.ziel = Some(welt.land.raster.klemme([t.ort[0] + r * w.sin(), t.ort[1] + r * w.cos()], 16.));
                t.hunger.platz = None;
                t.hunger.weg.clear();
                t.eilig = true;
                t.schreck = if t.sorte == Sorte::Huhn { 1.4 } else { 5. };
                // From a stroller a hen just runs out of the way. Whoever comes running makes the feathers fly.
                t.flattert = l.1 > 1.8 || abstand(l.0, t.ort) < 0.5;
                if t.sorte == Sorte::Huhn && self.z() < if t.flattert { 0.6 } else { 0.15 } {
                    schlaege.push(Schlag { was: "huhn", ort: Vector3::new(t.ort[0], 0.3, t.ort[1]), blick: 0. });
                }
            }
        }
        if nacht && t.hunger.platz.take().is_some() {
            t.hunger.weg.clear();
            t.ziel = None;
            t.eilig = false;
        }
        if !nacht && !schur && t.anreise.is_empty() && t.schreck <= 0. && gefahr.is_none() && !(kraehe::luft(t.clip) && t.flug > 0.) && self.mahlzeit(t, welt, dt) {
            return;
        }
        if t.sorte == Sorte::Kraehe
            && let Some(z) = t.ziel
            && t.wipfel.is_none_or(|w| w.0 != z)
        {
            t.ziel = mauern.landung(welt, t.ort, z);
        }
        if let Some(z) = t.ziel {
            // Plant the paws and get up before turning towards the first step.
            if t.sorte == Sorte::Hund && matches!(t.clip, "sitzen" | "liegen") {
                self.stelle(t, "stehen");
                t.v = 0.;
                t.steif = t.sinkt / t.ruhetakt();
                return;
            }
            let d = [z[0] - t.ort[0], z[1] - t.ort[1]];
            let l = d[0].hypot(d[1]);
            let (geh, renn) = t.sorte.tempo();
            if t.sorte == Sorte::Kraehe && self.am_boden(t, welt, z, dt) {
                return;
            }
            let vorher = t.hoch;
            let start = t.sorte == Sorte::Kraehe && t.flug < kraehe::ABFLUG;
            let mut v = if start {
                kraehe::abheben(t.flug, l, renn)
            } else if t.eilig || t.sorte == Sorte::Kraehe {
                renn
            } else {
                geh
            };
            let oben = t.wipfel.filter(|w| w.0 == z).map_or(0., |w| w.1);
            // Crows take to the air and come down again.
            if t.sorte == Sorte::Kraehe && !start {
                t.ast = 0.;
                let mut soll = (l * 0.47 - 0.716 * t.groesse).min(5.8).max(oben);
                // Look ahead along the approach. Slow down when a steep roof leaves little room to climb.
                let grund = welt.land.y(t.ort);
                for i in 0..=6 {
                    let weit = 2. * i as f32;
                    if weit > l {
                        break;
                    }
                    let p = [0, 1].map(|k| t.ort[k] + d[k] * (weit / l.max(0.01)));
                    for b in mauern.um(welt, p).filter(|b| b.drin(p, 1.2)) {
                        if let Some(h) = haeuser.alle.get(&b.id) {
                            let dach = h.lage.origin.y + h.plan.bau.hoehe + 0.8 - grund;
                            soll = soll.max(dach);
                            if dach > t.hoch {
                                v = v.min(3.4 * (weit - 1.5).max(0.) / (dach - t.hoch));
                            }
                        }
                    }
                }
                if t.hoch > oben + 0.2 {
                    v = v.min(2.2 * (l - 0.08).max(0.01) / (t.hoch - oben));
                }
                t.hoch += (soll - t.hoch).clamp(-2.2 * dt, 3.4 * dt);
            }
            // As steep as the wings manage: it is up there when it is there.
            let v = if oben > 0. && !start { v.min((3.4 * l / (oben - t.hoch).max(0.1)).max(0.6)) } else { v };
            let futter = t.hunger.platz.is_some();
            let w = d[0].atan2(d[1]);
            let dreh = (w - t.blick + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            // Four long legs under a heavy body follow a turn only as they walk: it goes round in an arc.
            let schwer = matches!(t.sorte, Sorte::Reh | Sorte::Schaf | Sorte::Ochse | Sorte::Schwein) && !t.eilig;
            // Missed by a step is near enough: nobody circles round a tuft of grass.
            let daneben = schwer && !futter && !schur && l < 0.8 && dreh.abs() > 0.7;
            let bremst = t.sorte.frei() && t.hunger.weg.is_empty() && t.anreise.is_empty();
            let da = l < if bremst { t.v * dt + 0.06 } else { v * dt + 0.08 };
            if t.sorte != Sorte::Kraehe && (da || daneben) {
                t.flug = 0.;
                (t.ziel, t.eilig) = (None, false);
                (t.ast, t.wipfel) = (oben, None);
                t.noch = 0.;
                if bremst {
                    t.v = 0.;
                    self.stelle(t, "stehen");
                    return;
                }
            } else {
                // The light ones turn on the spot, the heavy ones take their time. The last bit goes slower.
                let flink = match t.sorte {
                    Sorte::Huhn | Sorte::Katze | Sorte::Kraehe if t.eilig => 7.5,
                    Sorte::Reh if t.eilig => 4.,
                    // On the spot the paws have to walk round the body before it can dash off.
                    Sorte::Hund => 2.4,
                    _ if t.eilig => 3.,
                    Sorte::Huhn | Sorte::Katze => 4.,
                    _ => 1.5,
                } * (dreh.abs() / 0.3 + 0.12).min(1.);
                let [steht, geht] = if t.sorte == Sorte::Reh { [0.1, 0.25] } else { [0.2, 0.6] };
                let flink = if schwer { flink.min(steht + geht * t.v / geh.max(0.1)) } else { flink };
                t.blick += dreh.clamp(-flink * dt, flink * dt);
                let v = if t.sorte == Sorte::Kraehe {
                    (v * (1. - dreh.abs() * 0.45).max(0.1)).min(l / dt)
                } else {
                    // Give a dog time for the first strides. Otherwise even the shortest legs change
                    // from standing to walking, trotting and galloping within a single blend.
                    let zieht = if t.eilig && t.sorte == Sorte::Hund { 3.6 * t.groesse } else { (if t.eilig { 7. } else { 1.6 }) * (0.4 + geh) };
                    let bremst = if bremst {
                        (2. * zieht * (l - 0.06).max(0.)).sqrt().max(0.1)
                    } else if t.hunger.weg.is_empty() {
                        (2. * zieht * l).sqrt().max(0.25 * geh)
                    } else {
                        v
                    };
                    let soll = if schwer && dreh.abs() > 1.15 && l > 2.2 {
                        0.5 * geh
                    } else if dreh.abs() > 1.15 {
                        0.
                    } else {
                        v * (1. - dreh.abs() * 0.6).max(0.1)
                    }
                    .min(bremst);
                    t.v += (soll - t.v).clamp(-2. * zieht * dt, zieht * dt);
                    t.v
                };
                let n = [t.ort[0] + v * dt * t.blick.sin(), t.ort[1] + v * dt * t.blick.cos()];
                let gast = matches!(t.sorte, Sorte::Schaf | Sorte::Kraehe | Sorte::Ochse);
                if gast || tritt(welt, mauern, t, n) {
                    t.ort = n;
                } else {
                    if futter {
                        t.hunger.weg.clear();
                        t.hunger.platz = None;
                        t.hunger.pause = 2.;
                    }
                    (t.ziel, t.noch) = (None, 0.3 + self.z());
                    if t.sorte.frei() {
                        t.v = 0.;
                    }
                    // Cats do not stand about.
                    self.stelle(t, if t.sorte == Sorte::Katze { "sitzen" } else { "stehen" });
                    return;
                }
            }
            // At which speed which gait: a walk, a trot, a run.
            let schnell = |c: &'static str| self.gaenge.get(&(t.sorte, c)).map_or(f32::MAX, |g| g * t.groesse);
            let trab = schnell("traben") * if t.clip == "traben" { 0.5 } else { 0.62 };
            let lauf = if t.sorte == Sorte::Hund || t.sorte == Sorte::Katze { schnell("rennen") * if t.clip == "rennen" { 0.62 } else { 0.72 } } else { f32::MAX };
            let c = match t.sorte {
                Sorte::Huhn if t.eilig && t.flattert => "flattern",
                Sorte::Huhn if t.v > schnell("rennen") * if t.clip == "rennen" { 0.45 } else { 0.6 } => "rennen",
                // Turn on planted hooves before bounding away. A bound has no ground contact correction.
                Sorte::Reh if t.eilig && t.v > geh * t.groesse => "fliehen",
                Sorte::Kraehe if start => "auffliegen",
                Sorte::Kraehe => kraehe::schwingen(t.flug, t.hoch > vorher, dreh, l),
                _ if t.v > lauf => "rennen",
                _ if t.v > trab => "traben",
                _ => "gehen",
            };
            self.stelle(t, c);
            return;
        }
        t.v = 0.;
        // Nobody sits down on the cat, and it does not wait to be trodden on.
        if matches!(t.sorte, Sorte::Katze | Sorte::Hund | Sorte::Schwein)
            && let Some(l) = leute.iter().find(|l| abstand(l.0, t.ort) < if l.1 > 0.3 { 0.75 } else { 0.5 })
        {
            let weg = (t.ort[0] - l.0[0]).atan2(t.ort[1] - l.0[1]) + self.z() - 0.5;
            let p = [1.1, 0.6].into_iter().flat_map(|r| [0., 0.9, -0.9, 1.8, -1.8].map(|w| [t.ort[0] + r * (weg + w).sin(), t.ort[1] + r * (weg + w).cos()]));
            t.ziel = p.into_iter().find(|&p| tritt(welt, mauern, t, p));
            if t.ziel.is_some() {
                (t.eilig, t.noch) = (l.1 > 0.3, 0.2);
                return;
            }
        }
        if t.noch > 0. {
            return;
        }
        // Then what it wants: food, rest, company.
        let z = self.z();
        // The young keep close to their mother and run after her.
        if t.wuchs == Wuchs::Jung && !nacht {
            if let Some(m) = self.muetter.iter().find(|m| m.0 == t.heim && m.1 == t.sorte).map(|m| m.2) {
                let nah = if t.sorte == Sorte::Schaf { 1.7 } else { 1.0 };
                if abstand(m, t.ort) > nah * 1.6 {
                    let w = t.nr as f32 * 2.1 + z;
                    let p = [m[0] + nah * w.sin(), m[1] + nah * w.cos()];
                    if if t.sorte == Sorte::Schaf { heim.is_some_and(|b| b.drin(p, -0.45) && !am_trog(b, t.ort, p)) } else { welt.karte_frei(p) } {
                        t.ziel = Some(p);
                        return;
                    }
                }
            }
        }
        let rast = |a: f32, b: f32| a + b * z;
        let (cx, cz) = heim.map_or((t.ort[0], t.ort[1]), |b| (b.ort[0], b.ort[1]));
        let um = |s: &mut Self, r0: f32, r1: f32| {
            let (w, r) = (s.z() * 6.283, r0 + (r1 - r0) * s.z());
            let p = [cx + r * w.sin(), cz + r * w.cos()];
            let eng = t.sorte == Sorte::Schwein && am_kram(welt, p);
            // A ford is a way through the water, no place to scratch about.
            (!eng && welt.karte_frei(p) && !im_mauerwerk(welt, p) && !welt.land.am_bach(p, 0.2)).then_some(p)
        };
        match t.sorte {
            Sorte::Huhn | Sorte::Schwein | Sorte::Katze if nacht => self.geht_heim(t, welt),
            Sorte::Reh if nacht => self.unter_baeume(t, welt),
            Sorte::Kraehe if nacht => self.auf_den_baum(t, welt),
            // Where grain falls the hens are not far.
            Sorte::Huhn
                if z < 0.5
                    && let Some(p) = reiz(welt, t.ort, 9., |m| matches!(m.haltung, Haltung::Dreschen | Haltung::Saeen | Haltung::Fegen)) =>
            {
                if abstand(p, t.ort) > 2.6 {
                    let w = t.nr as f32 * 2.4 + z;
                    t.ziel = futterweg(t.ort, [p[0] + 1.7 * w.sin(), p[1] + 1.7 * w.cos()], |p| tritt(welt, mauern, t, p)).pop();
                    t.noch = 0.5;
                } else {
                    self.stelle(t, "picken");
                    t.noch = rast(2., 3.);
                }
            }
            Sorte::Huhn => {
                if t.noch < -90. || z < 0.42 {
                    let kurz = [t.ort[0] + self.z() * 3. - 1.5, t.ort[1] + self.z() * 3. - 1.5];
                    t.ziel = if abstand(kurz, [cx, cz]) < 9. && self.z() < 0.8 && welt.karte_frei(kurz) { Some(kurz) } else { um(self, 4., 7.5) };
                    t.noch = 0.5;
                } else {
                    self.stelle(t, "stehen");
                    t.noch = rast(2., 5.);
                }
            }
            Sorte::Hund => {
                // A stranger is an event.
                if let Some(l) = leute.iter().find(|l| l.4 && abstand(l.0, t.ort) < 16.) {
                    if abstand(l.0, t.ort) > 4. {
                        let r = 3. / abstand(l.0, t.ort);
                        t.ziel = Some([l.0[0] + (t.ort[0] - l.0[0]) * r, l.0[1] + (t.ort[1] - l.0[1]) * r]);
                        t.eilig = true;
                    } else {
                        if self.wendet(t, l.0, dt) {
                            return;
                        }
                        self.stelle(t, "bellen");
                        t.noch = 3.7;
                        schlaege.push(Schlag { was: "hund", ort: Vector3::new(t.ort[0], 0.5, t.ort[1]), blick: 0. });
                    }
                    return;
                }
                let lager = heim.map_or(t.ort, |b| nachtlager(welt, b, t.sorte, t.nr));
                if nacht {
                    let weg = (abstand(lager, t.ort) > 0.9).then(|| t.naechster(lager, |p| welt.karte_frei(p))).flatten();
                    if weg.is_some() {
                        t.ziel = weg;
                    } else {
                        self.stelle(t, "liegen");
                        t.noch = 9.;
                    }
                    return;
                }
                // Children of the house are the best company, then whoever lives there.
                let meine: Vec<u32> = welt.haushalte.iter().filter(|h| h.haus == Some(t.heim)).map(|h| h.id).collect();
                let freund = leute
                    .iter()
                    .filter(|l| meine.contains(&l.3))
                    .min_by(|a, b| ((a.2 != Wer::Kind) as u8 as f32 * 20. + abstand(a.0, t.ort)).total_cmp(&((b.2 != Wer::Kind) as u8 as f32 * 20. + abstand(b.0, t.ort))));
                match freund.filter(|l| abstand(l.0, t.ort) < 45. && self.z() < 0.85) {
                    Some(l) if abstand(l.0, t.ort) > 2.6 => {
                        let seite = if t.nr % 2 == 0 { 1.1 } else { -1.1 };
                        let frei = |p| tritt(welt, mauern, t, p);
                        let weg = futterweg(t.ort, [l.0[0] + seite, l.0[1] + 0.6], frei);
                        // Round the houses, each time as far as the eye reaches.
                        t.ziel = weg.iter().copied().find(|&p| gerade(t.ort, p, frei)).or(weg.last().copied());
                        t.eilig = abstand(l.0, t.ort) > 4.5 || l.1 > 1.1;
                        t.noch = 0.2;
                        if t.ziel.is_none() {
                            self.stelle(t, "sitzen");
                            t.noch = rast(3., 4.);
                        }
                    }
                    Some(l) => {
                        if self.wendet(t, l.0, dt) {
                            return;
                        }
                        // Once down it stays down for a while.
                        self.stelle(t, if z < if t.clip == "sitzen" { 0.85 } else { 0.5 } { "sitzen" } else { "stehen" });
                        t.noch = rast(1.5, 3.5);
                    }
                    None if abstand(lager, t.ort) > 7. => {
                        t.ziel = t.naechster(lager, |p| welt.karte_frei(p));
                        t.noch = 0.3;
                    }
                    None => {
                        // In the snow only the straw in the kennel is warm enough to lie on.
                        self.stelle(t, if z < 0.6 && (!self.wetter.winter || abstand(lager, t.ort) < 1.) { "liegen" } else { "sitzen" });
                        t.noch = rast(8., 14.);
                    }
                }
            }
            // Fish going by, or somebody angling: a cat sees to that.
            Sorte::Katze
                if !nacht
                    && z < 0.8
                    && let Some(p) = reiz(welt, t.ort, 14., |m| m.haltung == Haltung::Angeln || m.traegt().is_some_and(|x| x.0 == Ware::Fisch)) =>
            {
                let l = abstand(p, t.ort);
                let hin =
                    (l > 2.).then(|| futterweg(t.ort, [p[0] + (t.ort[0] - p[0]) * 1.3 / l, p[1] + (t.ort[1] - p[1]) * 1.3 / l], |p| tritt(welt, mauern, t, p)).pop()).flatten();
                if hin.is_some() {
                    (t.ziel, t.noch) = (hin, 0.2);
                } else if !self.wendet(t, p, dt) {
                    self.stelle(t, "sitzen");
                    t.noch = rast(1.5, 3.);
                }
            }
            // The mice are where the grain is, and they come out when everybody sleeps.
            Sorte::Katze if self.wetter.nacht => {
                let kammer = |b: &&regeln::Bau| b.fertig() && (b.art.lager() || matches!(b.art, Art::Bauernhof | Art::Muehle)) && abstand(b.ort, [cx, cz]) < 40.;
                let b = welt.bauten.iter().filter(kammer).nth((t.nr + t.heim) as usize % 2).filter(|_| self.z() < 0.6);
                let p = match b {
                    _ if z >= 0.45 => None,
                    None => um(self, 3.5, 11.),
                    Some(b) => Some(b.welt([(self.z() - 0.5) * 8., b.art.plan().mass[1] * 0.5 + 1. + self.z()])),
                };
                t.anreise = p.map_or(vec![], |p| futterweg(t.ort, p, |p| tritt(welt, mauern, t, p)));
                if t.anreise.is_empty() {
                    self.stelle(t, "sitzen");
                    t.noch = rast(3., 7.);
                }
            }
            Sorte::Katze => {
                if z < 0.35 {
                    t.ziel = um(self, 3.5, 11.);
                } else {
                    self.stelle(t, if z < 0.7 { "sitzen" } else { "liegen" });
                    t.noch = rast(9., 18.);
                }
            }
            // Wool on wool, that is as good as a roof.
            Sorte::Schaf
                if (nacht || self.wetter.nass)
                    && !schur
                    && let Some(p) = heim.map(|b| pferch(b, t.nr, None)).filter(|p| abstand(*p, t.ort) > 0.9 && z < 0.8) =>
            {
                t.ziel = Some(p);
                if let Some(w) = self.wolle.iter_mut().find(|w| w.0 == t.heim && w.1 == t.nr) {
                    w.3 = p;
                }
            }
            Sorte::Schaf => {
                if z < 0.35 && !nacht && !self.wetter.nass {
                    if let Some(b) = heim {
                        let m = b.art.plan().mass;
                        let p = b.welt([(self.z() - 0.5) * (m[0] - 2.2), (self.z() - 0.5) * (m[1] - 2.2)]);
                        // Nobody lies in the grass that is wanted, nobody crosses the way there.
                        let eng = neben(b.ort, t.ort, p) < 1.55 && abstand(t.ort, b.ort) > 1.55
                            || abstand(p, b.ort) < 1.9
                            || am_trog(b, t.ort, p)
                            || self.wolle.iter().filter(|w| w.0 == t.heim && w.1 != t.nr).any(|w| abstand(w.3, p) < 1.9 || neben(w.2, t.ort, p) < 1.3 && abstand(w.2, t.ort) > 1.3);
                        if eng {
                            t.noch = 0.6;
                        } else {
                            t.ziel = Some(p);
                            if let Some(w) = self.wolle.iter_mut().find(|w| w.0 == t.heim && w.1 == t.nr) {
                                w.3 = p;
                            }
                        }
                    }
                } else {
                    self.stelle(t, "stehen");
                    t.noch = rast(5., 9.);
                }
            }
            Sorte::Schwein => {
                if z < 0.3 {
                    t.ziel = um(self, 5., 9.);
                } else {
                    self.stelle(t, if z < 0.75 { "wuehlen" } else { "stehen" });
                    t.noch = rast(4., 7.);
                }
            }
            Sorte::Fuchs => {}
            Sorte::Ochse => {
                // When its carter comes it is up before he calls.
                let geholt = welt.leute.iter().any(|m| m.arbeit == Some(t.heim) && m.drin.is_none() && abstand(m.ort, t.ort) < 9.);
                if let Some(b) = heim {
                    let p = Welt::ochsenplatz(b);
                    // From the hay straight back, there is no room to turn between the mangers.
                    let (l, zu) = (abstand(p, t.ort), (t.ort[0] - p[0]).atan2(t.ort[1] - p[1]));
                    if (0.05..2.).contains(&l) && (zu - t.blick).cos() > 0.8 && t.clip != "liegen" {
                        let k = (0.45 * dt / l).min(1.);
                        t.ort = [t.ort[0] + (p[0] - t.ort[0]) * k, t.ort[1] + (p[1] - t.ort[1]) * k];
                        self.stelle(t, "gehen");
                        return;
                    }
                    // Further off than what counts as missed by a step above, or it sets out for ever and never gets there.
                    if l > 0.85 {
                        self.stelle(t, "stehen");
                        t.ziel = Some(p);
                        return;
                    }
                    // To the hay, however it came in.
                    let vorn = [p[0] - b.dreh.sin(), p[1] - b.dreh.cos()];
                    if self.wendet(t, vorn, dt) {
                        return;
                    }
                }
                // At night it lies, by day it gets up now and then and chews on its feet.
                let ruht = !geholt && (nacht || z < 0.55);
                self.stelle(t, if ruht { "liegen" } else { "stehen" });
                t.noch = if geholt {
                    1.5
                } else if ruht {
                    rast(16., 24.)
                } else {
                    rast(8., 12.)
                };
            }
            // Not yet close enough to run from, but better to keep an eye on.
            Sorte::Reh if let Some(l) = leute.iter().map(|l| l.0).filter(|&l| abstand(l, t.ort) < 32.).min_by(|a, b| abstand(*a, t.ort).total_cmp(&abstand(*b, t.ort))) => {
                if !self.wendet(t, l, dt) {
                    self.stelle(t, "aufmerken");
                    t.noch = rast(2., 3.);
                }
            }
            Sorte::Reh => {
                if z < 0.3 {
                    let p = [t.ort[0] + self.z() * 14. - 7., t.ort[1] + self.z() * 14. - 7.];
                    if welt.karte_frei(p) && welt.bauten.iter().all(|b| abstand(b.ort, p) > 20.) {
                        t.ziel = Some(p);
                    }
                    t.noch = 1.;
                } else {
                    self.stelle(t, if z < 0.72 { "stehen" } else { "aufmerken" });
                    t.noch = rast(3., 6.);
                }
            }
            // On their square they hop from crumb to crumb, as long as nobody comes near. A market day drives them to the roofs of the wood.
            Sorte::Kraehe if heim.is_some() => {
                let frei = |p: Ort| leute.iter().all(|l| abstand(l.0, p) > 8.);
                match um(self, 2.6, 7.5).filter(|p| z < 0.4 && !nacht && frei(*p)) {
                    Some(p) => (t.ziel, t.eilig) = (Some(p), true),
                    None => {
                        self.stelle(t, if z < 0.8 && t.ast <= 0. { "picken" } else { "sitzen" });
                        t.noch = rast(3., 6.);
                    }
                }
            }
            Sorte::Kraehe => {
                if z < 0.12 && !nacht {
                    // Fields are where the food is.
                    let feld: Vec<Ort> = welt.bauten.iter().filter(|b| b.art == Art::Acker).map(|b| b.ort).collect();
                    let p =
                        if feld.is_empty() || self.z() < 0.5 { [self.z() * 170. - 85., self.z() * 170. - 85.] } else { feld[(self.z() * feld.len() as f32) as usize % feld.len()] };
                    if !welt.land.nass(p) {
                        t.ziel = Some([p[0] + self.z() * 6. - 3., p[1] + self.z() * 6. - 3.]);
                        t.eilig = true;
                    }
                } else {
                    self.stelle(t, "sitzen");
                    t.noch = rast(4., 8.);
                }
            }
        }
    }
}
