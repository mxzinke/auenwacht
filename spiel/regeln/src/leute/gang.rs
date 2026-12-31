//! On foot: along the way, round each other, at the hand.
use super::{Fuhre, Haltung, Mensch, Rolle, Tun, Wer, Wirkung, an_seite, drehen};
use crate::{Ort, Ware::*, Welt, abstand};

/// How far from the middle of a camp fire one still stands beside its stones.
const STEINKRANZ: f32 = 0.7;
/// How much slower one gets along through snow up to the knees. On a road half of that.
const STAPFT: f32 = 0.3;
impl Welt {
    /// The child runs up, takes the hand and keeps to the side of the grown-up.
    pub(super) fn an_der_hand(&self, m: &mut Mensch, e: u32, dt: f32) -> bool {
        let Some(a) = self.wer(e).filter(|a| a.hand == Some(m.id) && a.drin.is_none() && a.tot().is_none()) else { return false };
        let z = an_seite(a);
        let z = self.land.aus_dem_stamm(z, 0.05).unwrap_or(z);
        let (d, von) = (abstand(m.ort, z), m.ort);
        if d < 0.12 || m.gefasst && d < 0.6 {
            // Where the grown-up only turns, the child walks round on its own feet.
            let k = ((a.tempo + 1.5) * dt / d.max(0.001)).min(1.);
            let geht = a.haltung == Haltung::Gehen || d * k > 0.03;
            Self::haltung(m, if geht { Haltung::Gehen } else { Haltung::Stehen });
            m.ort = [m.ort[0] + (z[0] - m.ort[0]) * k, m.ort[1] + (z[1] - m.ort[1]) * k];
            drehen(&mut m.blick, a.blick, dt * 4.);
            m.gefasst = true;
            m.tempo = if geht { a.tempo.max(d * k / dt) } else { 0. };
        } else {
            m.gefasst = false;
            let v = if d > 0.8 { 2.3 } else { 1.3 };
            Self::haltung(m, if d > 0.8 { Haltung::Rennen } else { Haltung::Gehen });
            m.tempo = v;
            let k = (v * dt / d).min(1.);
            drehen(&mut m.blick, (z[0] - m.ort[0]).atan2(z[1] - m.ort[1]), dt * 4.);
            m.ort = [m.ort[0] + (z[0] - m.ort[0]) * k, m.ort[1] + (z[1] - m.ort[1]) * k];
        }
        // Drawn along beside the grown-up it still has to go round the trees.
        m.ort = m.mitgezogen(&self.land, von, m.ort, z);
        true
    }
    pub(crate) fn haltung(m: &mut Mensch, h: Haltung) {
        if m.haltung != h {
            m.haltung = h;
            m.seit = 0.;
        }
        m.tempo = 0.;
    }
    /// Has a part in the scene or the story that is just going on, or is on the way to help in it.
    pub(crate) fn erzaehlt(&self, m: &Mensch) -> bool {
        self.szene.as_ref().is_some_and(|s| s.mensch == m.id || s.zweiter == Some(m.id))
            || self.vorfall.as_ref().is_some_and(|v| v.mensch == m.id || v.zweiter == Some(m.id))
            || m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Tat(_))))
    }
    /// Both places are in the same open workshop or right before it: one walks straight across its floor.
    pub(crate) fn offen_dazwischen(&self, a: Ort, b: Ort) -> bool {
        self.bauten.iter().any(|h| h.art.begehbar() && h.drin(a, 1.) && h.drin(b, 1.))
    }
    /// Gives up the plan and everything promised with it.
    pub(crate) fn verwerfen(&mut self, m: &mut Mensch) {
        let plan = m.plan_abbrechen();
        self.merke(&plan, -1);
        m.weg_abbrechen();
        m.seit = 0.;
    }
    pub(super) fn gehe(&mut self, m: &mut Mensch, rennt: bool, dt: f32) -> bool {
        let kind = m.hand.and_then(|k| self.wer(k)).map(|k| k.ort);
        let dieb = self.ist_dieb(m);
        let (buehne, baenke) = (self.buehne(), self.fischbaenke());
        let offen = !self.karte.frei(m.ort) && m.pfad().last().is_some_and(|&z| self.offen_dazwischen(m.ort, z));
        let regen = self.himmel().schuettet(self.uhr());
        let weg = crate::platz::Weg {
            wachweg: self.auf_wachweg(m).then_some(&self.bruecken),
            land: &mut self.land,
            karte: &self.karte,
            verkehr: &self.verkehr,
            tore: &self.ring.tore,
            vor: &self.leute,
            nach: &[],
            nass: self.nass,
            regen,
            schnee: self.winter.tief,
            buehne,
            baenke: &baenke,
            offen,
            nahe: ([0; crate::platz::UMSTEHENDE], 0),
        };
        let fertig = Self::weitergehen(weg, m, rennt, dt, kind, dieb);
        // However they crowd round it, nobody of a band treads into its fire: he is led round the stones.
        if let Rolle::Raeuber(r) = m.rolle
            && let Some(f) = self.banden.iter().find(|b| b.id == r && (b.lager.is_some() || b.rast)).map(|b| b.start)
        {
            let d = abstand(m.ort, f);
            if (0.01..STEINKRANZ).contains(&d) {
                let k = (STEINKRANZ - d).min(1.5 * dt) / d;
                m.ort = [0, 1].map(|i| m.ort[i] + (m.ort[i] - f[i]) * k);
            }
        }
        if let Some(k) = m.hand {
            // The one who leads keeps away from the stalls, so that the child does not walk along in the cloth.
            let quer = |r: f32| [m.ort[0] + r * m.blick.cos(), m.ort[1] - r * m.blick.sin()];
            if m.tempo > 0. && self.an_der_bude(quer(0.585)) && self.karte.frei(quer(-0.45)) {
                m.ort = quer(-0.4 * dt);
            }
            let (z, blick) = (an_seite(m), m.blick);
            let z = self.land.aus_dem_stamm(z, 0.05).unwrap_or(z);
            // Whoever is led keeps level, but nobody is flung to the other side when the grown-up turns or steps aside.
            let zug = (m.tempo + 0.6) * dt;
            if let Some(k) = self.leute.iter_mut().find(|x| x.id == k && x.gefasst) {
                let t = (zug / abstand(k.ort, z).max(0.001)).min(1.);
                k.ort = [0, 1].map(|i| k.ort[i] + (z[i] - k.ort[i]) * t);
                k.blick = blick;
            }
        }
        fertig
    }
    /// Turns on the spot, long timber only once nobody stands in its sweep.
    pub(super) fn umdrehen(&mut self, m: &mut Mensch, ziel: f32, dt: f32) -> bool {
        use std::f32::consts::{PI, TAU};
        let buehne = self.buehne();
        let weit = dt * if m.hand.is_some() { 1.6 } else { crate::platz::wendig(m) };
        let regen = self.himmel().schuettet(self.uhr());
        let mut weg = crate::platz::Weg {
            wachweg: None,
            land: &mut self.land,
            karte: &self.karte,
            verkehr: &self.verkehr,
            tore: &self.ring.tore,
            vor: &self.leute,
            nach: &[],
            nass: self.nass,
            regen,
            schnee: self.winter.tief,
            buehne,
            baenke: &[],
            offen: false,
            nahe: ([0; crate::platz::UMSTEHENDE], 0),
        };
        let d = crate::rest(ziel - m.blick + PI, TAU) - PI;
        weg.umsehen(m);
        // The other way round if this side is taken, and after three seconds they have had their warning.
        m.zur_wende();
        if weg.wende(m, d.clamp(-weit, weit)) == 0. && d.abs() > 1.6 {
            weg.wende(m, -weit * d.signum());
        }
        m.stau_vorbei();
        (crate::rest(ziel - m.blick + PI, TAU) - PI).abs() < 0.001
    }
    /// Where to look instead, if there is a wall right in front.
    pub(super) fn freie_sicht(&self, m: &Mensch, blick: f32) -> Option<Ort> {
        if m.drin.is_some() || m.hand.is_some() || m.gefasst || m.rolle != Rolle::Dorf || self.vorfall.as_ref().is_some_and(|v| v.mensch == m.id || v.zweiter == Some(m.id)) {
            return None;
        }
        let vor = |w: f32, r: f32| [m.ort[0] + r * w.sin(), m.ort[1] + r * w.cos()];
        let nah: Vec<_> = self.bauten.iter().filter(|b| !b.art.offen() && b.drin(m.ort, 2.2)).collect();
        let offen = |w: f32| [0.5, 1., 1.6, 2.1].iter().all(|&r| nah.iter().all(|b| !b.in_der_wand(vor(w, r), 0.)));
        if nah.is_empty() || [0.5, 1.].iter().all(|&r| nah.iter().all(|b| !b.in_der_wand(vor(blick, r), 0.))) {
            return None;
        }
        (1..=12).map(|k| blick + (k / 2) as f32 * if k % 2 == 0 { 0.52 } else { -0.52 }).find(|&w| offen(w)).map(|w| vor(w, 5.))
    }
    pub(crate) fn weitergehen(weg: crate::platz::Weg<'_>, m: &mut Mensch, rennt: bool, dt: f32, kind: Option<Ort>, dieb: bool) -> bool {
        let von = m.ort;
        let fertig = Self::schritt_versuchen(weg, m, rennt, dt, kind, dieb);
        // A turn or a wait in the crowd has no walking cycle. This also applies
        // when the step was abandoned to look for a new route.
        if matches!(m.haltung, Haltung::Gehen | Haltung::Rennen) && crate::platz::nah(m.ort, von, 0.18 * dt) {
            m.haltung = Haltung::Stehen;
            m.tempo = 0.;
        }
        fertig
    }
    fn schritt_versuchen(mut weg: crate::platz::Weg<'_>, m: &mut Mensch, rennt: bool, dt: f32, kind: Option<Ort>, dieb: bool) -> bool {
        let Some(&(mut z)) = m.pfad().last() else { return true };
        m.fortschritt();
        // Past a corner without a stop.
        if m.pfad().len() > 1 && abstand(m.ort, z) < 0.12f32.max(m.tempo * dt * 1.1) {
            z = m.pfad()[m.pfad().len() - 2];
            m.ecke_auslassen(z);
        }
        // The gate is shut: knock, and wait for the leaf to give way.
        if let Some(t) = weg.tore.iter().find(|t| t.haelt_auf(m)) {
            let platz = t.klopfplatz(m.ort);
            let d = abstand(m.ort, platz);
            let mut frei = m.fuhre == Fuhre::Hand;
            // The nearest one knocks: two who each wait for the other to step back stand there until the morning.
            weg.nachbarn(platz, 0.72, |n| frei &= n.id == m.id || n.tot().is_some() || abstand(n.ort, platz) > 0.72f32.min(d));
            m.stau_vorbei();
            if frei && d > 0.05 {
                let k = (1.1 * dt / d).min(1.);
                Self::haltung(m, Haltung::Gehen);
                drehen(&mut m.blick, (platz[0] - m.ort[0]).atan2(platz[1] - m.ort[1]), dt * 5.);
                m.ort = [0, 1].map(|i| m.ort[i] + (platz[i] - m.ort[i]) * k);
                m.tempo = 1.1;
                return false;
            }
            m.tempo = 0.;
            Self::haltung(m, if frei { Haltung::Klopfen } else { Haltung::Stehen });
            drehen(&mut m.blick, t.blick(m.ort), dt * 5.);
            return false;
        }
        // The bundles go to the place of work at an ordinary walking pace.
        let zum_bau = m.traegt().is_some() && m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Bauen(_))));
        // Long timber is turned round slowly, and then carried briskly.
        let last: f32 = m.traegt().map_or(1., |(w, _)| match w {
            Stamm | Stein | Bretter if zum_bau => 1.,
            Stamm => 0.8,
            Bretter => 0.98,
            Stein | Bier | Wein => 0.72,
            _ => 0.88,
        });
        let grund = match m.wer {
            Wer::Mann => 1.55,
            Wer::Frau => 1.5,
            Wer::Kind => 1.35,
        };
        let (pfad, hang, fest) = weg.land.feld(m.ort).map_or((0., 1., 0), |f| (weg.land.pfad[f], 1. / (1. + 0.9 * weg.karte.steigung(f)), weg.land.belag[f]));
        let karre = m.fuhre != Fuhre::Hand;
        let last = if m.treibt { last.min(0.7) } else { last };
        let schnee = 1. - weg.schnee * if fest > 0 { STAPFT / 2. } else { STAPFT };
        let mut v = grund * if karre { 0.86 } else { last } * hang * crate::strasse::schwung(pfad, fest, karre, weg.nass) * schnee;
        // Shoulders up and through.
        if weg.regen && !karre && !rennt && kind.is_none() && m.rolle == Rolle::Dorf {
            v *= 1.16;
        }
        let trab = m.marschiert && !rennt && (m.rotte.is_some() || m.bote.is_some());
        if trab {
            v *= if m.traegt().is_some() || m.treibt { crate::herrschaft::rotte::BELADEN } else { crate::herrschaft::rotte::MARSCH };
        }
        if rennt {
            v *= if m.wer == Wer::Kind {
                2.1
            } else if m.treibt {
                1.35
            } else {
                2.03
            };
        }
        if m.krank() {
            v *= 0.5;
        } else if m.wund() > 0 {
            v *= 0.72;
        }
        if !rennt && dieb {
            // On tiptoe in, in a hurry out.
            v = if m.traegt().is_some() { 1.7 } else { 1.05 };
        }
        // After twenty seconds in the same bend a carter manoeuvres by hand, even in a queue.
        let rangiert = karre && m.umweg().is_some_and(|(_, _, n)| n >= 200);
        if karre && !rangiert && weg.kolonne(m) {
            Self::haltung(m, Haltung::Stehen);
            m.freie_bahn();
            return false;
        }
        // Short legs set the pace.
        if let Some(k) = kind {
            v = if abstand(k, m.ort) > 1.3 { 0.3 } else { v.min(1.15) };
        }
        if m.saet() {
            v = 0.78;
        }
        if m.schlaf {
            v = 0.6;
        }
        Self::haltung(
            m,
            if m.schlaf {
                Haltung::Schlafwandeln
            } else if rennt || trab && m.traegt().is_none() && !m.treibt {
                Haltung::Rennen
            } else {
                Haltung::Gehen
            },
        );
        let d = abstand(m.ort, z);
        // A guest can watch and drink from the rim of a full dance floor.
        // Leave exact appointments (deliveries, partners, seats) alone.
        if d < 2.8
            && m.pfad().len() == 1
            && let Some(Tun::Tu(h, _, Wirkung::Nichts)) = m.plan().iter().skip(1).find(|t| !matches!(t, Tun::Schau(_)))
        {
            let jubel = *h == Haltung::Jubeln && d < 1.25;
            let zuschauer = matches!(h, Haltung::Trinken | Haltung::Reden) && matches!(m.plan().get(1), Some(Tun::Schau(_)));
            if jubel || zuschauer {
                let mut besetzt = false;
                weg.nachbarn(m.ort, 1.45, |n| {
                    if n.id != 0 && n.id != m.id && n.drin.is_none() && n.tot().is_none() {
                        besetzt |= jubel && crate::platz::nah(z, n.ort, 1.1) && crate::platz::nah(m.ort, n.ort, 1.32)
                            || zuschauer && n.haltung == Haltung::Tanzen && crate::platz::nah(m.ort, n.ort, 1.45) && (m.stau() >= 12 || crate::platz::nah(z, n.ort, 1.2));
                    }
                });
                if besetzt {
                    m.ecke_erreicht();
                    m.stau_vorbei();
                    Self::haltung(m, Haltung::Stehen);
                    return true;
                }
            }
        }
        // First turn, then stride: nobody sets out backwards, and nobody turns on the foot that carries him.
        if d > 0.3 && kind.is_none() {
            let vorn = ((z[0] - m.ort[0]) * m.blick.sin() + (z[1] - m.ort[1]) * m.blick.cos()) / d;
            // Whoever runs to a fight has no time for that.
            v *= if karre || rennt && m.wer != Wer::Kind {
                (0.35 + 1.1 * vorn).clamp(0.12, 1.)
            } else if rennt && m.stau() >= 6 {
                // In the crowd a child steps sideways. Looking at the exit
                // instead of the gap must not brake that sidestep twice.
                (0.35 + 1.1 * vorn).clamp(0.65, 1.)
            } else if vorn < 0.5 && m.stau() < 12 {
                0.02
            } else {
                (0.35 + 1.1 * vorn).clamp(0.3, 1.)
            };
        }
        m.tempo = v;
        let schritt = v * dt;
        let vorher = m.ort;
        let mut seitlich = false;
        // How far the feet take the trunk round within this step.
        let mut wende = dt * if kind.is_some() { 1.6 } else { crate::platz::wendig(m) };
        let lauf = rennt && !karre && kind.is_none() && m.gegner.is_none() && m.stau() <= crate::platz::DURCH;
        if d <= schritt {
            if lauf {
                weg.umsehen(m);
            }
            m.vorangekommen(f32::MAX);
            // Even the last inch does not lead over the rim of the stage: here is near enough.
            m.ort = weg.an_den_brettern(m.ort, z);
            m.ecke_erreicht();
        } else {
            // The first step of a way just found is taken as it was found, or two searches would answer each other for ever.
            let gesucht = m.rest() == f32::MAX;
            m.abstand_pruefen(d);
            weg.umsehen(m);
            let (p, nah) = weg.ausweichen(m, z, d, schritt, dt);
            // In a crowd one keeps one's eyes on the goal and squeezes past sideways.
            seitlich = m.stau() >= 6 && !karre && kind.is_none() && {
                let hin = (p[0] - m.ort[0]).atan2(p[1] - m.ort[1]) - m.blick;
                hin.cos() < 0.6
            };
            let p = if seitlich {
                [0, 1].map(|k| m.ort[k] + (p[k] - m.ort[k]) * 0.55)
            } else if kind.is_none() && d > 0.3 {
                weg.schreite(m, p, schritt, &mut wende)
            } else {
                p
            };
            // The wheels keep leading back into the corner. Take short steps along the
            // actual path, even backwards, but never through a wall or across a fence.
            let p = if rangiert {
                let q = [0, 1].map(|i| m.ort[i] + (z[i] - m.ort[i]) * schritt / d);
                if weg.karte.tritt(m.ort, q) { q } else { p }
            } else {
                p
            };
            // Nobody walks a basket into a face: one waits, and then sidles round.
            let p = if nah.wer && m.stau() <= crate::platz::DURCH && weg.trifft(m, p, m.blick) {
                seitlich = true;
                weg.ausweg(m, z, schritt)
            } else {
                p
            };
            let p = if m.fuhre == Fuhre::Hand && m.stau() <= crate::platz::DURCH { weg.am_wagen(m, p) } else { p };
            // Round the bush and along the wall, never through.
            let p = if nah.was && m.fuhre != Fuhre::Ochse && m.stau() <= crate::platz::DURCH {
                let q = m.aussen_herum(weg.land, p, z);
                // Led aside, the trunk turns along first, and the feet do not slide.
                let q = if q != p && !seitlich && !karre && kind.is_none() && d > 0.3 { weg.schreite(m, q, schritt, &mut wende) } else { q };
                if weg.karte.frei(q) || !weg.karte.frei(p) { q } else { m.ort }
            } else {
                p
            };
            // The step went where the trunk looks, and that may lead into somebody all the same.
            let p = if nah.wer && !karre && kind.is_none() && m.stau() <= crate::platz::DURCH {
                let q = weg.schulter(m, p, (m.pfad().len() == 1).then_some(z));
                if weg.karte.frei(q) || !weg.karte.frei(p) { q } else { m.ort }
            } else {
                p
            };
            // Shoved off the line, the straight way may now lead through a wall: look for another. A corner may still be brushed.
            // Between bush and wall one gets past with patience, a new search would only lead back to the start; so it would on a stage.
            let steg = weg.land.nass(z) || weg.land.nass(m.ort);
            let weiter = [p[0] + (z[0] - p[0]) * 0.4 / d, p[1] + (z[1] - p[1]) * 0.4 / d];
            if !gesucht
                && !steg
                && m.stau() <= crate::platz::DURCH
                && weg.karte.frei(m.ort)
                && weg.karte.frei(z)
                && !weg.karte.frei(p)
                && !weg.karte.frei(weiter)
                && !weg.land.am_geraet(p)
            {
                m.pfad_verwerfen();
                return false;
            }
            // Squeezed over the corner of a house by the crowd, one gets out again step by step instead of ever deeper in.
            let drin = kind.is_none() && !weg.offen && !weg.karte.frei(m.ort) && !weg.karte.frei(p) && weg.karte.frei(z);
            // Deep inside, every step makes another field the nearest: whoever chose anew each time added one way out to the other and stood there.
            let raus = if drin && m.ausgang() == Some(z) { Some(z) } else { drin.then(|| weg.karte.nah(m.ort)).flatten().map(|f| weg.land.ort(f)) };
            // The corner itself is in the way: straight on leads right through the house. A mere brush does not count, or one goes to and fro between the same two spots.
            let quer = || (1..=(d / 0.2) as usize).filter(|&k| !weg.karte.frei([0, 1].map(|i| m.ort[i] + (z[i] - m.ort[i]) * 0.2 * k as f32 / d))).count() > 7;
            if let Some(o) = raus.filter(|&o| !gesucht && !steg && m.stau() <= crate::platz::DURCH && !weg.karte.sieht(o, z) && quer()) {
                // First out into the open, and the way from there: one looked for from in here is the same straight line again.
                if let Some(neu) = weg.karte.suche(o, z) {
                    m.ins_freie(neu);
                } else {
                    m.pfad_verwerfen();
                }
                return false;
            }
            let p = raus.filter(|&o| weg.karte.sieht(o, z)).map_or(p, |o| {
                let l = abstand(o, m.ort).max(0.01);
                let q = [0, 1].map(|k| p[k] + (o[k] - m.ort[k]) / l * (0.6 * schritt).min(l));
                // That turns the step, it does not make it longer: on the run along a wall one would leap otherwise.
                let k = (schritt / abstand(q, m.ort).max(0.01)).min(1.);
                [0, 1].map(|i| m.ort[i] + (q[i] - m.ort[i]) * k)
            });
            let p = weg.am_ufer(m, p, z);
            // Wagon, bush, shoulder and shore each may shove a little. Together they shove no further than the legs carry.
            let k = (schritt.max(0.35) / abstand(p, m.ort).max(0.01)).min(1.);
            let p = if k < 1. { [0, 1].map(|i| m.ort[i] + (p[i] - m.ort[i]) * k) } else { p };
            // Whoever finds no other way for all his pushing hops down in the end.
            m.ort = if m.stau() > crate::platz::DURCH + 20 { p } else { weg.an_den_brettern(m.ort, p) };
            // Elbowed aside by others, he still ends up beside a trunk and not in it.
            if nah.was && m.fuhre == Fuhre::Hand && m.stau() <= crate::platz::DURCH {
                m.ort = weg.land.aus_dem_stamm(m.ort, 0.).unwrap_or(m.ort);
            }
            // Held up at the stage, one looks for its steps again instead of pushing against the boards.
            let weiter = m.pfad().iter().rev().nth((m.pfad().len() > 1 && weg.karte.frei(z)) as usize);
            if (26..crate::platz::DURCH).contains(&m.stau()) && weiter.is_some_and(|w| weg.ueber_den_rand(m.ort, *w)) {
                m.pfad_verwerfen();
                return false;
            }
            // Beside the way after making room, with a fence between here and the next corner: a new way from here, at once.
            // A new way starts with 27. If that one does not help either, patience runs on, or one stands there for ever.
            if m.stau() < 27 && m.stau() % 8 == 3 && abstand(m.ort, vorher) < 0.01 && weg.karte.am_zaun(m.ort, z) && !weg.karte.am_zaun(m.ort, m.ort) {
                m.am_zaun_umkehren();
                return false;
            }
            // The wheels may have swung back behind a gatepost even on the last stretch.
            // Find the bends again without dropping the delivery or restarting the wait.
            if karre
                && m.pfad().len() == 1
                && m.stau() % 25 == 1
                && m.stau() > 25
                && weg.karte.frei(m.ort)
                && weg.karte.frei(z)
                && !weg.karte.sieht(m.ort, z)
                && let Some(neu) = weg.karte.suche(m.ort, z).filter(|p| p.len() > 2)
            {
                m.kurven_neu(neu);
                return false;
            }
            // No corner is cut on the steps of the stage.
            let danach = m.pfad().len().checked_sub(2).map(|k| m.pfad()[k]);
            // The map does not know the benches: a corner that leads round one is walked to, however long the wait, or one is back at the wood.
            let ungeduldig = m.stau() > 25 && !(1..=crate::sitz::DRUEBER).contains(&m.am_holz());
            if let Some(n) = danach.filter(|n| weg.karte.frei(z) && (d < 0.72 && abstand(m.ort, z) > d - schritt * 0.4 && !weg.karte.am_zaun(m.ort, *n) || ungeduldig)) {
                // The next corner, or a new way if a house stands between.
                if (m.stau() > 25 || karre && weg.karte.frei(n)) && !weg.karte.sieht(m.ort, n) {
                    // Not every time: if that is no better one is allowed through after a while, see `aussen`.
                    if m.stau() % 100 == 26 {
                        m.am_zaun_umkehren();
                    }
                    return false;
                }
                m.ecke_auslassen(n);
            } else if m.pfad().len() > 1
                && m.stau()
                    > if !karre {
                        100
                    } else if m.irrt_schon() {
                        200
                    } else {
                        60
                    }
            {
                // Where every new way led a wagon back to this spot it gets time to push through first.
                // A wagon now stands on the way, or a stall: nobody circles round a corner that is gone.
                m.pfad_verwerfen();
                return false;
            }
        }
        if lauf {
            m.ort = weg.lauftritt(m, vorher, m.ort);
            if m.pfad().is_empty() && matches!(m.plan().get(1), Some(Tun::Tu(_, _, Wirkung::Rein(_)))) && abstand(m.ort, z) > 0.35 {
                m.pfad_nehmen(vec![z]);
            }
        }
        if m.fuhre == Fuhre::Hand {
            for t in weg.tore {
                m.ort = t.durch_den_spalt(vorher, m.ort);
            }
        }
        // A shield or a ladder can change the landing point. Turn with
        // the resulting step, including the last correction at the fence.
        let marsch = matches!(m.rolle, Rolle::Raeuber(_)) && m.gegner.is_none() && m.stau() <= crate::platz::DURCH;
        if marsch {
            // Room for the shield, but where the way itself leads close to a fence one still has to arrive.
            let rand = if d > 0.6 { 0.8 } else { weg.karte.zaun_bis(z, 0.8) };
            m.ort = weg.karte.am_zaun_entlang(vorher, m.ort, rand, 0.4 * dt);
            if d > 1.5 && m.plan().iter().take(3).any(|t| matches!(t, Tun::Tu(Haltung::Heben, _, Wirkung::Leiter(_)))) {
                m.ort = weg.land.leiter_vorbei(weg.karte, m, dt);
            }
        }
        let soll = schritt;
        let schritt = abstand(vorher, m.ort);
        if schritt > 0.002 || m.pfad().last() == Some(&z) {
            // The trunk follows the feet, not every single step; whoever is held up keeps looking where he wants to go.
            let ziel = if schritt > soll * 0.3 && !seitlich { (m.ort[0] - vorher[0]).atan2(m.ort[1] - vorher[1]) } else { (z[0] - m.ort[0]).atan2(z[1] - m.ort[1]) };
            let bogen = crate::rest(ziel - m.blick + std::f32::consts::PI, std::f32::consts::TAU) - std::f32::consts::PI;
            weg.wende(m, bogen.clamp(-wende, wende) * if kind.is_some() || marsch { 1. } else { (bogen.abs() * 2.).min(1.) });
        }
        m.tempo = schritt / dt;
        // One walker leaves next to nothing, a hundred leave a path.
        weg.land.tritt(m.ort, dt * 0.0042 * if m.fuhre == Fuhre::Hand { 1. } else { 2.5 });
        m.pfad().is_empty()
    }
}
