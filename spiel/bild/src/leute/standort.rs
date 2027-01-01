//! Where somebody is seen: near where the rules have them, but with the weight of a body, round the corners and through the doors.
use super::*;
use std::collections::VecDeque;

/// Seconds a body takes to follow, and to turn.
pub(super) const TRAEGE: f32 = 0.11;
pub(super) const WENDIG: f32 = 0.085;
/// The furthest anybody gets in one step of the rules, in metres: a sprint and a bit.
pub(super) const SATZ: f32 = 0.45;
impl Figur {
    /// From where the rules have somebody to where they are seen.
    pub(super) fn folge_nach(&mut self, p: &mut Vector3, blick: &mut f32, traege: f32, sofort: bool, dt: f32) {
        let bogen = |a: f32| (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        match &mut self.nach {
            Some((o, b)) if !sofort && !self.frisch && o.distance_squared_to(*p) < 4. => {
                let alt = *o;
                let hin = (*p - *o) * (1. - (-dt / traege).exp());
                // Far behind, as after the door, one runs after it: no leap.
                *o += if traege >= TRAEGE { hin.limit_length(Some(5. * dt)) } else { hin };
                if traege >= TRAEGE {
                    // Up a kerb in a stride, not in a jerk.
                    o.y = o.y.clamp(alt.y - 2.2 * dt, alt.y + 2.2 * dt);
                }
                let wende = if traege < TRAEGE { traege } else { WENDIG };
                *b = bogen(*b + (bogen(*blick - *b) * (1. - (-dt / wende).exp())).clamp(-9. * dt, 9. * dt));
                if dt > 0. {
                    self.fahrt = Vector2::new(o.x - alt.x, o.z - alt.z).length() / dt;
                }
                (*p, *blick) = (*o, *b);
            }
            n => *n = Some((*p, *blick)),
        }
    }
    /// Between street and hall somebody only walks, whatever the rules already have them do.
    pub(super) fn schwelle(
        &mut self,
        m: &Mensch,
        haeuser: &Haeuser,
        anteil: f32,
        dt: f32,
        feld: &Blickfeld,
        tueren: &mut Vec<Durchgang>,
        spur: Option<VecDeque<Vector3>>,
    ) -> Option<Mensch> {
        let jetzt = self.vorher.lerp(self.jetzt, anteil);
        // Down from a lookout with nothing but a ladder: from its foot after the rules, the way they took.
        if let (Some(spur), None, Some((p, blick, _))) = (&spur, self.drin, self.lage) {
            self.gang = Some(Gang::hinterher(p, blick, spur.clone()));
        }
        if self.drin != m.drin {
            let war = std::mem::replace(&mut self.drin, m.drin);
            // Where the rules began to run from while he was still coming down.
            let zu = spur.as_ref().and_then(|s| s.front().copied()).unwrap_or(jetzt);
            let geht = m.tot().is_none() && m.bahre.is_none() && m.gegner.is_none() && m.fuhre == Fuhre::Hand && feld.sieht(zu, 3., 70.);
            self.gang = match (war, m.drin, self.lage) {
                (_, Some(id), Some((p, blick, _))) if geht && self.sichtbar => match haeuser.zelt(m.haushalt) {
                    Some((nr, t)) if !haeuser.alle.contains_key(&id) => Gang::zelt(id, nr, t, p, blick, false),
                    _ => haeuser.alle.get(&id).and_then(|h| Gang::hinein(id, h, p, blick, m.hoch > 0.5)),
                },
                // Who carries a stretcher keeps step with it.
                (Some(id), None, _) if geht && !matches!(m.plan().front(), Some(Tun::Tu(_, _, Wirkung::Bahre(_)))) => {
                    let g = match haeuser.zelt(m.haushalt) {
                        Some((nr, t)) if !haeuser.alle.contains_key(&id) => Gang::zelt(id, nr, t, zu, 0., true),
                        _ => haeuser.alle.get(&id).and_then(|h| Gang::hinaus(id, h, zu, m.hoch > 0.5)),
                    };
                    let g = g.map(|g| g.nach(spur));
                    match self.lage {
                        Some((p, blick, _)) if self.sichtbar => g.map(|g| g.von(p, blick)),
                        _ => g,
                    }
                }
                _ => None,
            };
        }
        let g = self.gang.as_mut()?;
        let weiter = m.gegner.is_none() && m.tot().is_none() && g.weiter(m.id, jetzt, m.tempo, dt, tueren);
        tueren.retain(|t| t.wer != m.id);
        if !weiter {
            self.gang = None;
            return None;
        }
        tueren.push(g.stand(m.id));
        if g.drinnen() {
            return Some(m.anders(|x| x.drin = Some(g.haus.0)));
        }
        let (tempo, buendel) = (g.tempo, self.tracht.buendel > 0);
        let haltung = if tempo == 0. {
            Haltung::Stehen
        } else if tempo > if self.clip.ends_with("_rennen") { 1.6 } else { 2. } && m.haltung == Haltung::Rennen {
            Haltung::Rennen
        } else {
            Haltung::Gehen
        };
        Some(m.anders(|x| {
            (x.drin, x.haltung, x.tempo, x.buendel) = (None, haltung, tempo, buendel);
            (x.hand, x.gefasst) = (None, false);
            x.plan_abbrechen();
        }))
    }
    /// The place between two steps of the rules, with everything only the picture knows of.
    pub(super) fn ort(&mut self, m: &Mensch, welt: &Welt, haeuser: &Haeuser, anteil: f32, paarplatz: Option<&Tanz>, stamm: Option<&(Vector3, f32)>, dt: f32) -> (Vector3, f32) {
        let mut p = self.vorher.lerp(self.jetzt, anteil);
        if let Some(g) = &self.gang {
            p = g.ort;
            let y = welt.tritt_hoehe([p.x, p.z]);
            if g.draussen() && (y - p.y).abs() < 0.3 {
                p.y = y;
            }
        }
        let d = (self.blick[1] - self.blick[0] + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        let mut blick = self.blick[0] + d * anteil;
        if let Some(g) = &self.gang {
            blick = g.blick;
        }
        if paarplatz.is_some() || self.tanz != Vector3::ZERO || self.dreh != 0. {
            let (versatz, winkel) = paarplatz.map_or((Vector3::ZERO, 0.), |t| (t.ort, t.blick - m.blick));
            let schritt = dt;
            self.tanz = self.tanz.move_toward(versatz, schritt * 0.37);
            let bogen = |a: f32| (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            self.dreh = bogen(self.dreh + bogen(winkel - self.dreh).clamp(-5.3 * schritt, 5.3 * schritt));
            if self.dreh.abs() < 0.0001 {
                self.dreh = 0.;
            }
            p += self.tanz;
            blick += self.dreh;
        }
        if self.versatz.ort != Vector3::ZERO || self.versatz.dreh != 0. {
            let v = self.versatz.ort;
            // Whoever is pushed onto the steps of a house fights on them, not in them.
            let o = [m.ort[0] + v.x, m.ort[1] + v.z];
            let hinauf = if m.hoch > 0. || v == Vector3::ZERO {
                0.
            } else {
                match crate::tuer::stufe(welt, haeuser, o) {
                    Some(y) => y.max(welt.tritt_hoehe(o)) - p.y,
                    None if crate::tuer::stufe(welt, haeuser, m.ort).is_some() => welt.tritt_hoehe(o) - p.y,
                    None => duell::stufe(welt, m.ort, v),
                }
            };
            p += v + Vector3::UP * hinauf;
            blick += self.versatz.dreh;
        }
        if m.fuhre == Fuhre::Karre || self.schwenk != (Vector3::ZERO, 0.) {
            let bogen = |a: f32| (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            let (ort, dreh) = if m.fuhre == Fuhre::Karre { schwenk(m, p, blick) } else { (Vector3::ZERO, 0.) };
            let schritt = dt;
            let alt = blick + self.schwenk.1;
            // What the rules turn at once the barrow has not turned yet.
            let ruck = if self.karrenblick.is_finite() { bogen(self.karrenblick - alt).clamp(-0.6, 0.6) } else { 0. };
            let jetzt = self.schwenk.1 + ruck;
            self.schwenk = (self.schwenk.0.move_toward(ort, schritt * 1.5), jetzt + bogen(dreh - jetzt).clamp(-1.9 * schritt, 1.9 * schritt));
            p += self.schwenk.0;
            p.y += welt.tritt_hoehe([p.x, p.z]) - welt.tritt_hoehe([p.x - self.schwenk.0.x, p.z - self.schwenk.0.z]);
            blick += self.schwenk.1;
            self.karrenblick = blick;
        } else {
            self.karrenblick = f32::NAN;
        }
        if let Some(&(mitte, dick)) = stamm {
            let soll = Vector3::new(mitte.x, p.y, mitte.z) - Vector3::new(blick.sin(), 0., blick.cos()) * regeln::Baum::hiebweite(dick) - p;
            self.zum_stamm = self.zum_stamm.move_toward(soll.limit_length(Some(0.6)), dt * 0.55);
        } else if self.zum_stamm != Vector3::ZERO {
            self.zum_stamm = self.zum_stamm.move_toward(Vector3::ZERO, dt * 0.55);
        }
        p += self.zum_stamm;
        (p, blick)
    }
    /// Shows and hides the figure; the dead fade away unless blood is allowed.
    pub(super) fn sichtbar(&mut self, m: &Mensch, welt: &Welt, blut: bool) -> bool {
        let blende = if blut { 0. } else { ((m.tot().unwrap_or(0.) - 25.) / 1.5).clamp(0., 1.) };
        if blende != self.blende {
            self.blende = blende;
            for x in self.knoten.find_children_ex("*").type_("MeshInstance3D").owned(false).done().iter_shared() {
                x.cast::<MeshInstance3D>().set_transparency(blende);
            }
        }
        let sichtbar = m.drin.is_none() && blende < 1. && !welt.verborgen(m);
        if sichtbar != self.sichtbar {
            self.sichtbar = sichtbar;
            if !sichtbar && let Some((_, mut a)) = self.am_guertel.take() {
                a.queue_free();
            }
            self.knoten.set_visible(sichtbar);
            self.frisch = true;
            if sichtbar && !self.clip.is_empty() {
                self.spieler.play();
            } else {
                self.spieler.pause();
            }
        }
        sichtbar
    }
    /// Puts the body there, limping if it has to.
    pub(super) fn stelle(&mut self, m: &Mensch, (p, blick): (Vector3, f32), dt: f32) {
        // Over the bandaged leg the body sinks to that side, and the step is over quickly.
        let lahm = m.wund() > 0 && matches!(m.haltung, Haltung::Gehen | Haltung::Rennen) && m.fuhre == Fuhre::Hand;
        if lahm || self.hinkt != 0. {
            let (links, rechts) = {
                let b = self.fuesse.bind();
                (b.zehen[0], b.zehen[1])
            };
            let soll = if lahm { ((rechts.y - links.y) / if m.haltung == Haltung::Rennen { 0.12 } else { 0.07 }).clamp(-1., 1.) } else { 0. };
            self.hinkt += (soll - self.hinkt) * (1. - (-11. * dt).exp());
            if !lahm && self.hinkt.abs() < 0.01 {
                self.hinkt = 0.;
            }
        }
        if self.zeigt && (self.steht != self.lage || self.hinkt != 0.) {
            self.steht = self.lage;
            let sinkt = self.hinkt.max(0.);
            let dreh = Basis::from_axis_angle(Vector3::UP, blick) * Basis::from_axis_angle(Vector3::RIGHT, self.neigt) * Basis::from_axis_angle(Vector3::BACK, -0.085 * sinkt);
            self.knoten.set_transform(Transform3D::new(dreh, p));
        }
    }
    /// Both hands on the tree that is being raised, and off it again.
    pub(super) fn packt_an(&mut self, m: &Mensch, welt: &Welt, dt: f32, balken: Option<Transform3D>) {
        let baum = welt.hebt(m).filter(|_| self.zeigt);
        let ramme = balken.filter(|_| self.zeigt && self.clip.starts_with("mann_ramm"));
        if baum.is_none() && ramme.is_none() && self.greifer.is_none() {
            return;
        }
        let mut g = self.greifer.take().unwrap_or_else(|| crate::greifen::Greifer::an(&mut self.gestell));
        let fest = {
            let mut b = g.bind_mut();
            // The same fist as on the torch, mirrored on the right.
            b.griffe = ramme.map(|t| {
                let links = super::laternen::FAUST;
                let faust = [links, Vector3::new(-links.x, links.y, links.z)];
                let hier = t.affine_inverse() * self.knoten.get_global_position();
                let seite = if hier.x < 0. { -1. } else { 1. };
                let z = if hier.z > 0. { 0.65 } else { -0.75 };
                [0, 1].map(|i| {
                    let (x, vor) = if (i == 0) == (seite < 0.) { (0.285, 0.12) } else { (0.315, 0.38) };
                    (t * Vector3::new(seite * x, 0.18, z + vor), faust[i])
                })
            });
            if let Some(a) = baum {
                let ((s, c), (w, q)) = (regeln::festbau::neigung(a.stand).sin_cos(), a.dreh.sin_cos());
                b.stamm = (Vector3::new(a.ort[0], welt.land.y(a.ort), a.ort[1]), Vector3::new(s * w, c, s * q), 0.12);
            }
            b.fest = (b.fest + if baum.is_some() { 2.5 } else { -3. } * dt).clamp(0., 1.);
            b.fest
        };
        if fest > 0. || baum.is_some() || ramme.is_some() {
            self.greifer = Some(g);
        } else {
            g.queue_free();
        }
    }
    /// Tells the feet whether to stay where they are set down. True if they are near enough to be seen.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn setze_fuesse(&mut self, m: &Mensch, u: &Umstand, haeuser: &Haeuser, feld: &Blickfeld, p: Vector3, wand: bool, dt: f32) -> bool {
        let (welt, zeigt, neigt) = (u.welt, self.zeigt, self.neigt);
        // Only where one can see it. Feet on a ladder, a roof, in a fight or on a bench follow the clip.
        let nah = zeigt && (feld.alle || p.distance_squared_to(feld.auge) < 26. * 26.) && self.fuesse.bind().da();
        if self.fuesse.is_active() != nah {
            self.fuesse.set_active(nah);
            self.fuesse.bind_mut().vergiss();
        }
        if nah {
            let geht = u.laeuft && !u.halt && m.tempo > 0.;
            // Lying, sitting high, and climbing the feet do as the clip has them.
            let steht = !matches!(
                m.haltung,
                Haltung::Liegen
                    | Haltung::Nickerchen
                    | Haltung::Tot
                    | Haltung::Hinfallen
                    | Haltung::Aufrappeln
                    | Haltung::Weinen
                    | Haltung::Steigen
                    | Haltung::Absteigen
                    | Haltung::Decken
                    | Haltung::Schlittern
                    | Haltung::Aufschrecken
            ) && !regeln::sitz::sitzend(m)
                && !self.clip.ends_with("_essen_boden");
            // Down onto the ground or up onto the bench one last step brings the feet under the body.
            let loest = !steht
                && !matches!(m.haltung, Haltung::Tot | Haltung::Hinfallen | Haltung::Steigen | Haltung::Absteigen | Haltung::Decken | Haltung::Schlittern | Haltung::Aufschrecken);
            // In a fight the body moves freely and the feet follow, with long quick steps.
            let ficht = m.hoch <= 0.
                && matches!(m.haltung, Haltung::Stehen | Haltung::Schlag | Haltung::Abwehr | Haltung::Getroffen)
                && (m.gegner.is_some() || self.versatz.ort != Vector3::ZERO);
            let mut b = self.fuesse.bind_mut();
            b.an = (steht && m.gegner.is_none() || ficht) && u.oben == Oben::Nein && !wand && neigt == 0. && m.tot().is_none();
            b.loest = loest && m.gegner.is_none() && u.oben == Oben::Nein && !wand && neigt == 0. && u.paarplatz.is_none();
            b.tanzt = m.haltung == Haltung::Tanzen;
            if b.schritt > 0. {
                b.phase = (self.seit * b.schritt).rem_euclid(1.);
            }
            b.geht = geht || b.tanzt || m.haltung == Haltung::Sicheln || b.schritt > 0. && !u.halt && m.tempo > 0.;
            b.ficht = ficht;
            b.hub = self.hub;
            b.dt += dt;
            let tuer = self.gang.as_ref().filter(|g| !g.draussen()).and_then(|g| Some((g.haus.1, haeuser.alle.get(&g.haus.0)?)));
            match tuer {
                // The boards of a gallery are level.
                Some((1.., _)) => b.auf(|_| p.y, p, true),
                Some((0, h)) => b.auf(|o| crate::tuer::tritt(h, o).unwrap_or_else(|| welt.tritt_hoehe(o)), p, true),
                None if self.ausguck.as_ref().is_some_and(|a| a.auf_brettern()) => b.auf(|_| p.y, p, true),
                None => b.auf(|o| welt.tritt_hoehe(o), p, false),
            }
        }
        nah
    }
}
/// The wheel of a barrow keeps to the way and does not swing round with every turn: it runs ahead over the next corner,
/// and whoever pushes comes round behind it.
pub(super) fn schwenk(m: &Mensch, p: Vector3, blick: f32) -> (Vector3, f32) {
    const RAD: f32 = 1.91;
    if !matches!(m.haltung, Haltung::Gehen | Haltung::Rennen) || m.pfad().is_empty() {
        return (Vector3::ZERO, 0.);
    }
    let (mut rad, mut rest) = ([p.x, p.z], RAD);
    for &z in m.pfad().iter().rev() {
        let d = regeln::abstand(rad, z);
        if d >= rest {
            rad = [0, 1].map(|i| rad[i] + (z[i] - rad[i]) * rest / d);
            rest = 0.;
            break;
        }
        (rad, rest) = (z, rest - d);
    }
    // At the end of the way it stands as it has to for loading.
    let ende = m.pfad()[0];
    let (s, c) = match m.plan().get(1) {
        Some(Tun::Schau(z)) if matches!(m.plan()[0], Tun::Geh(_)) && regeln::abstand(*z, ende) > 0.1 => (z[0] - ende[0]).atan2(z[1] - ende[1]),
        _ => blick,
    }
    .sin_cos();
    let rad = [rad[0] + rest * s, rad[1] + rest * c];
    let hin = [rad[0] - p.x, rad[1] - p.z];
    if hin[0].hypot(hin[1]) < 0.5 {
        return (Vector3::ZERO, 0.);
    }
    let w = hin[0].atan2(hin[1]);
    let dreh = (w - blick + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    (Vector3::new(hin[0] - RAD * w.sin(), 0., hin[1] - RAD * w.cos()).limit_length(Some(0.8)), dreh)
}

impl Figur {
    /// Last of all, after smoothing the walk and the turns of a dancing pair.
    /// Use the clip phase even on the first frame of a paused save.
    pub(super) fn an_der_bank(&mut self, m: &Mensch, welt: &Welt, holz: &[regeln::sitz::Bank], p: &mut Vector3, blick: &mut f32, anteil: f32) {
        use regeln::sitz::{draussen, sitz_am_fest, sitzend};
        self.hub = 0.;
        if m.drin.is_some() || m.hoch > 0. || m.tot().is_some() || self.ausguck.is_some() || self.gang.is_some() {
            return;
        }
        if sitzend(m)
            && let Some((b, x)) = sitz_am_fest(holz, m, welt.feier.as_ref())
        {
            let t = regeln::sitz::phase(m, anteil);
            let q = match m.haltung {
                Haltung::Hinsetzen => 1. - t,
                Haltung::Aufstehen => t,
                _ => 0.,
            };
            let (o, y) = b.sitz(x, m.wer, p.y, q);
            let o = b.an_der_tischkante(o);
            // On the last step up to a seat the body is still turning. Meet the standing
            // pose on the way in and out, before the hips start to drop.
            self.hub = y - p.y;
            let sitz = Vector3::new(o[0], y, o[1]);
            if q > 0.8 {
                let u = (1. - q) / 0.2;
                let gewicht = u * u * (3. - 2. * u);
                [p.x, p.z] = draussen(holz, [p.x, p.z], Haltung::Stehen, welt.feier.as_ref());
                self.hub *= gewicht;
                *p = p.lerp(sitz, gewicht);
                let dreh = b.dreh - *blick;
                *blick += dreh.sin().atan2(dreh.cos()) * gewicht;
            } else {
                (*p, *blick) = (sitz, b.dreh);
            }
            return;
        }
        let [x, z] = draussen(holz, [p.x, p.z], m.haltung, welt.feier.as_ref());
        (p.x, p.z) = (x, z);
    }
}
