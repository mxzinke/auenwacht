//! A destination belongs to the plan. Dropping the plan releases it.
use crate::leute::{Fuhre, Haltung::*, Mensch, Rolle, Tun, Wirkung};
use crate::{Bau, Ort, Ware, Welt, abstand, welt::Stelle};
use std::collections::VecDeque;

/// Passing the time, which can be done one step further just as well.
fn weilt(t: &Tun) -> bool {
    matches!(
        t,
        Tun::Tu(
            Stehen | Strecken | Reden | Lachen | Zeigen | Winken | Rufen | Trinken | Essen | Staunen | Suchen | Trauern | Frieren | Verbeugen,
            _,
            Wirkung::Nichts | Wirkung::Mittag | Wirkung::Pause | Wirkung::Anrede(..) | Wirkung::Zusehen(_)
        )
    )
}
/// Nothing in what follows ties somebody to the exact spot: any free ground beside it does.
pub(crate) fn muessig<'a>(danach: impl Iterator<Item = &'a Tun>) -> bool {
    let was = danach.into_iter().find(|t| !matches!(t, Tun::Schau(_)) && !weilt(t));
    was.is_none_or(|t| matches!(t, Tun::Geh(_) | Tun::Renn(_) | Tun::Tu(Spielen | Tanzen | Jubeln | Musizieren, _, Wirkung::Nichts)))
}
pub(crate) fn nah(a: Ort, b: Ort, r: f32) -> bool {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) < r * r
}

impl Welt {
    fn belegt_bei(&self, wer: u32, trifft: impl FnMut(Ort, f32) -> bool) -> bool {
        self.belegt_durch(wer, |_| true, trifft)
    }
    /// Every taken spot and how far to stay from it. `zaehlt`: whose spots.
    fn belegt_durch(&self, wer: u32, zaehlt: impl Fn(&Mensch) -> bool, mut trifft: impl FnMut(Ort, f32) -> bool) -> bool {
        self.leute.iter().any(|x| {
            x.id != 0
                && x.id != wer
                && !x.fort
                && x.hoch <= 0.
                && x.tot().is_none()
                && zaehlt(x)
                && (x.drin.is_none()
                    && !matches!(x.plan().front(), Some(Tun::Geh(_) | Tun::Renn(_)))
                    && trifft(x.ort, if x.rolle == Rolle::Fremder && self.reitet(x.id) { 1.8 } else { 0.72 })
                    || x.fuhre != Fuhre::Hand && x.tempo <= 0. && umriss(x).any(|(o, r)| trifft(o, 0.72f32.max(r + 0.25)))
                    || x.plan().iter().any(|t| matches!(t,Tun::Geh(z)|Tun::Renn(z) if trifft(*z, 0.72))))
        })
    }
    pub(crate) fn frei_fuer(&self, wer: u32, o: Ort) -> bool {
        !self.belegt_bei(wer, |z, r| nah(z, o, r))
    }
    // Scan the plans once when trying several positions in the same patch.
    pub(crate) fn umkreis(&self, wer: u32, o: Ort, radius: f32) -> impl Fn(Ort) -> bool {
        let mut punkte = Vec::new();
        self.belegt_bei(wer, |z, r| {
            if nah(z, o, radius + r + 0.01) {
                punkte.push((z, r));
            }
            false
        });
        move |q| !punkte.iter().any(|&(z, r)| nah(z, q, r))
    }
    pub(crate) fn daneben(&self, wer: u32, o: Ort) -> Option<Ort> {
        self.daneben_wo(wer, o, |_| true)
    }
    /// One pace leaves the wagon in the same bend. Back out as far as the
    /// nearest straight stretch allows before looking for a way afresh.
    pub(crate) fn aus_der_ecke(&self, m: &Mensch) -> Option<Ort> {
        if m.fuhre != Fuhre::Hand {
            if let Some(o) = self.daneben_wo(m.id, m.ort, |p| abstand(p, m.ort) >= 4. && self.karte.sieht(m.ort, p)) {
                return Some(o);
            }
            // In a narrow lane it may take a turn to get back into the open.
            if let Some(o) = self
                .daneben_wo(m.id, m.ort, |p| abstand(p, m.ort) >= 4. && self.karte.suche(m.ort, p).is_some_and(|weg| weg.windows(2).map(|w| abstand(w[0], w[1])).sum::<f32>() < 9.))
            {
                return Some(o);
            }
        }
        self.daneben(m.id, m.ort)
    }
    fn daneben_wo(&self, wer: u32, o: Ort, passt: impl Fn(Ort) -> bool) -> Option<Ort> {
        let frei = self.umkreis(wer, o, 6. * 0.84);
        (1..=6).find_map(|r| {
            let n = 6 * r;
            (0..n)
                .map(|i| {
                    let a = wer as f32 * 2.4 + std::f32::consts::TAU * i as f32 / n as f32;
                    [o[0] + 0.84 * r as f32 * a.sin(), o[1] + 0.84 * r as f32 * a.cos()]
                })
                .find(|&q| self.karte.gut(q) && passt(q) && frei(q) && !self.land.im_geraet(q) && !self.am_steg_im_weg(q))
        })
    }
    /// Before the house, where one sweeps. The next one of the house takes the spot beside the first.
    pub(crate) fn fegeplatz(&self, wer: u32, b: &Bau) -> Ort {
        let platz = |k: f32| b.welt([k * b.reihe(), b.art.plan().mass[1] / 2. + 1.4]);
        // A broom needs more room than elbows.
        let fegt = |x: &Mensch| {
            let k = x.plan().iter().position(|t| matches!(t, Tun::Tu(Fegen, ..))).filter(|_| x.id != wer && x.drin.is_none() && nah(x.ort, b.ort, 22.))?;
            // Where he goes before he sweeps, not where he goes afterwards.
            Some(x.plan().iter().take(k).filter_map(|t| if let Tun::Geh(z) = t { Some(*z) } else { None }).last().unwrap_or(x.ort))
        };
        let besen: Vec<Ort> = self.leute.iter().filter_map(fegt).collect();
        let weit = |q: Ort| !besen.iter().any(|&z| nah(z, q, 1.25));
        [-1.1, -2.4, -3.7, 1.6, 2.9]
            .into_iter()
            .map(platz)
            .find(|&q| self.karte.gut(q) && self.frei_fuer(wer, q) && weit(q))
            .or_else(|| self.daneben_wo(wer, platz(-2.4), weit))
            .unwrap_or(platz(-1.1))
    }
    /// Where the handcart stands in nobody's way during a rest: off every door, with room ahead of it. None if it does already.
    pub(crate) fn abseits(&self, m: &Mensch) -> Option<Ort> {
        if m.fuhre != Fuhre::Karre {
            return None;
        }
        let tueren: Vec<Ort> = self.bauten.iter().filter(|b| nah(b.ort, m.ort, 22.)).map(|b| b.tuer()).collect();
        let frei = self.umkreis(m.id, m.ort, 11.);
        let passt = |o: Ort, w: f32| {
            [0., 0.8, 1.5].iter().all(|l| {
                let q = [o[0] + l * w.sin(), o[1] + l * w.cos()];
                self.karte.gut(q) && frei(q) && !tueren.iter().any(|&t| nah(t, q, 2.6))
            })
        };
        if passt(m.ort, m.blick) {
            return None;
        }
        (0..48).find_map(|i| {
            let (r, w) = (3. + (i / 12) as f32 * 2., m.blick + (i % 12) as f32 * std::f32::consts::TAU / 12.);
            let o = [m.ort[0] + r * w.sin(), m.ort[1] + r * w.cos()];
            (passt(o, w) && self.schlagbahn(m.ort, o)).then_some(o)
        })
    }
    pub(crate) fn reserviere(&self, m: &Mensch, p: &mut VecDeque<Tun>) {
        // The last place was picked for cover. Moving it a metre may put him back on the road.
        if m.abgang && matches!(p.back(), Some(Tun::Tu(_, _, Wirkung::Fort))) {
            return;
        }
        if m.drin.is_none()
            && !p.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Umarme(_))))
            && !matches!(p.front(), Some(Tun::Geh(_) | Tun::Renn(_)))
            && !self.frei_fuer(m.id, m.ort)
            && let Some(o) = self.daneben(m.id, m.ort)
        {
            p.push_front(Tun::Geh(o));
        }
        for i in 0..p.len() {
            let (Tun::Geh(o) | Tun::Renn(o)) = p[i] else { continue };
            // Before the store everybody gets a place on arrival.
            if m.fuhre == Fuhre::Hand && self.ladung_am_lager(p.iter().skip(i)).is_some() {
                continue;
            }
            // Two who hug want to be close.
            if p.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Umarme(_)))) {
                continue;
            }
            // The way in and out of a tent leads through its middle, whoever stands before it.
            if let Rolle::Raeuber(r) = m.rolle
                && (matches!(p.get(i + 1), Some(Tun::Geh(z)) if self.banden.iter().any(|b| b.id == r && b.im_zelt(*z))) || i > 0 && matches!(p[i - 1], Tun::Tu(Liegen, ..)))
            {
                continue;
            }
            // A bench, tool or ladder cannot move with the worker.
            let danach = p.iter().skip(i + 1).find(|t| !matches!(t, Tun::Schau(_)) && !weilt(t));
            let fest = danach.is_some_and(|t| {
                matches!(
                    t,
                    Tun::Tu(
                        Hacken
                            | Saegen
                            | Schmieden
                            | Kneten
                            | Faellen
                            | Angeln
                            | Sitzen
                            | Hinsetzen
                            | Steigen
                            | Schoepfen
                            | Scheren
                            | Setzen
                            | Einschiessen
                            | Ausbacken
                            | Aufnehmen
                            | Abschieben
                            | Gluehen
                            | Abschrecken
                            | Einmaischen
                            | Abfuellen
                            | Brechen
                            | Haspeln
                            | Kurbeln
                            | Laeuten
                            | Dreschen
                            | Gabeln
                            | Schirren
                            | Schmieren
                            | Weben
                            | Naehen
                            | Schustern,
                        ..
                    )
                )
            });
            // A heap of loot lies where it lies.
            let fest = fest || matches!(danach, Some(Tun::Tu(_, _, Wirkung::Schultern | Wirkung::Beiseite)));
            // Within his own workshop he works round whoever only brings something.
            if matches!(danach, Some(Tun::Tu(Heben | Ablegen, _, Wirkung::Werkt(_)))) {
                continue;
            }
            // Nobody plans to stand about inside a wall. Whoever has work there knows why, and so does whoever stays on the spot
            // to pick up what he has just made: deep in the rock no free ground is near, and the stone would lie there for ever.
            let steht = !matches!(m.rolle, Rolle::Raeuber(_))
                && danach.is_none_or(|t| matches!(t, Tun::Geh(z) | Tun::Renn(z) if abstand(*z, o) > 0.01))
                && p.get(i + 1).is_some_and(|t| matches!(t, Tun::Schau(_)) || weilt(t))
                && (!self.karte.gut(o) || self.land.im_geraet(o) || self.am_steg_im_weg(o));
            let steht = steht || matches!(danach, Some(Tun::Tu(Spielen | Tanzen | Jubeln, _, Wirkung::Nichts))) && !self.karte.gut(o);
            if !steht && self.frei_fuer(m.id, o) {
                continue;
            }
            // From a place in the last row nobody reaches the goods: better wait a moment.
            let weit = |w: Ware| if w == Ware::Stamm { 4.5 } else { 2.8 };
            let q = match danach {
                Some(&Tun::Tu(_, _, Wirkung::Nimm(Stelle::Bau(id), w, _) | Wirkung::Gib(Stelle::Bau(id), w, _))) => {
                    self.bau(id).filter(|b| b.drin(o, weit(w))).map(|b| self.daneben_wo(m.id, o, |q| b.drin(q, weit(w))))
                }
                Some(&Tun::Tu(_, _, Wirkung::Nimm(Stelle::Ding(id), w, _))) => {
                    self.dinge.iter().find(|d| d.id == id && nah(d.ort, o, weit(w))).map(|d| self.daneben_wo(m.id, o, |q| nah(q, d.ort, weit(w))))
                }
                _ => None,
            };
            let q = q.unwrap_or_else(|| self.daneben(m.id, o));
            // Whoever goes in needs no place before the door. Waiting for it, wives stood where they were until their husbands had got home.
            if q.is_none() && matches!(danach, Some(Tun::Tu(_, _, Wirkung::Rein(_)))) {
                continue;
            }
            if fest || q.is_none() {
                p.truncate(i);
                if let Some(q) = q.or_else(|| self.daneben(m.id, o)) {
                    p.push_back(Tun::Geh(q))
                }
                p.push_back(Tun::Tu(Stehen, 3., Wirkung::Nichts));
                break;
            }
            if let Tun::Geh(z) | Tun::Renn(z) = &mut p[i] {
                *z = q.unwrap()
            }
        }
    }
}

/// From here on one sees which place is free.
pub(crate) const ANKUNFT: f32 = 9.;
/// Side by side before the store, a trunk's half from its posts.
const RAMPE: [f32; 6] = [-0.65, 0.65, -1.95, 1.95, -3.25, 3.25];
impl Welt {
    /// Building timber and stone come out at either open gable of the store.
    /// Reserve a spot in advance, favouring the shorter walk with a load.
    pub(crate) fn baurampe(&self, m: &Mensch, lager: &Bau, ziel: Ort) -> Option<Ort> {
        let frei = self.umkreis(m.id, lager.ort, 8.);
        let z = lager.mass()[1] * 0.5 + 1.2;
        let kosten = |o: Ort| {
            let umweg = if self.karte.sieht(m.ort, o) { 0. } else { 5. };
            abstand(o, ziel) + 0.4 * abstand(m.ort, o) + umweg
        };
        RAMPE.into_iter().flat_map(|x| [lager.welt([x, z]), lager.welt([x, -z])]).filter(|&o| self.karte.gut(o) && frei(o)).min_by(|&a, &b| kosten(a).total_cmp(&kosten(b)))
    }
    /// The store whose door this plan leads to, to put something down or to take it away.
    fn ladung_am_lager<'a>(&self, mut p: impl Iterator<Item = &'a Tun>) -> Option<&crate::bauen::Bau> {
        let Some(&Tun::Geh(z)) = p.next() else { return None };
        let (Wirkung::Gib(Stelle::Bau(id), ..) | Wirkung::Nimm(Stelle::Bau(id), ..)) = p.find_map(|t| if let Tun::Tu(_, _, w) = t { Some(w) } else { None })? else { return None };
        self.bau(*id).filter(|b| b.art == crate::Art::Lager && b.fertig() && nah(b.tuer(), z, 0.01))
    }
    /// Whoever arrives at the store with something to do there takes a free place along its front, straight on and not across the others.
    /// While all are taken one waits where one is.
    pub(crate) fn an_die_rampe(&self, m: &mut Mensch) {
        // Raiders do not queue.
        if m.fuhre != Fuhre::Hand || m.drin.is_some() || matches!(m.rolle, Rolle::Raeuber(_)) {
            return;
        }
        let Some(b) = self.ladung_am_lager(m.plan().iter()) else { return };
        // Behind a wall or the store itself one is near and yet far: arrived is who sees the door.
        if !nah(b.tuer(), m.ort, ANKUNFT) || !self.karte.sieht(m.ort, b.tuer()) {
            return;
        }
        let vorn = b.mass()[1] / 2.;
        let platz = |x: f32| [b.welt([x, vorn + 3.2]), b.welt([x, vorn + 1.2])];
        // Seen from the door: a place in the nook behind a neighbour's corner is once round all the houses.
        let gut = |o: Ort| self.karte.frei(o) && self.karte.sieht(b.tuer(), o);
        let offen: Vec<f32> = RAMPE.into_iter().filter(|&x| gut(platz(x)[1])).collect();
        // A house stands right opposite and only the door is left: the nearest one goes, or they shut each other out until the morning.
        if offen.is_empty() && !self.jemand_naeher(m, b) {
            return;
        }
        let weit = |x: &f32| abstand(platz(*x)[if gut(platz(*x)[0]) { 0 } else { 1 }], m.ort);
        // All who are still on their way have the door in mind, and that takes no place: they would wait for each other for days.
        let tuer = b.tuer();
        let an_der_tuer = self.leute.iter().any(|x| x.id != 0 && x.id != m.id && x.drin.is_none() && nah(x.ort, tuer, 0.02));
        // Nor does a cart that only gets here some time later keep a place empty.
        let leer = |o: Ort| !self.belegt_durch(m.id, |x| nah(x.ort, tuer, 1.5 * ANKUNFT), |z, r| nah(z, o, r) && (an_der_tuer || !nah(z, tuer, 0.02)));
        let frei: Vec<f32> = offen.into_iter().filter(|&x| leer(platz(x)[1])).collect();
        // Those who wait nearer to the door come first, or whoever arrives just then goes in before them all day long.
        let frei = if frei.len() > self.warten_naeher(m, b) { frei.into_iter().min_by(|a, b| weit(a).total_cmp(&weit(b))) } else { None };
        m.pfad_verwerfen();
        let Some(x) = frei else {
            m.vorziehen(Tun::Tu(Stehen, 1., Wirkung::Nichts));
            if !self.frei_fuer(m.id, m.ort)
                && let Some(o) = self.daneben(m.id, m.ort)
            {
                m.vorziehen(Tun::Geh(o));
            }
            return;
        };
        let [vor, hier] = platz(x);
        m.schritt_ersetzen(0, Tun::Geh(hier));
        if matches!(m.plan().get(1), Some(Tun::Schau(_))) {
            m.schritt_ersetzen(1, Tun::Schau(b.welt([x, 0.])));
        }
        // Who is as near already does not step back first. Where a neighbour stands right opposite, one comes in from the side.
        if abstand(m.ort, hier) > 1.9 && gut(vor) {
            m.vorziehen(Tun::Geh(vor));
        }
    }
    /// How many stand nearer to this door than he does and wait for a place there.
    fn warten_naeher(&self, m: &Mensch, b: &crate::bauen::Bau) -> usize {
        let tuer = b.tuer();
        let rang = |x: &Mensch| (abstand(x.ort, tuer), x.id);
        let wartet =
            |x: &Mensch| matches!(x.plan().front(), Some(Tun::Tu(Stehen, _, Wirkung::Nichts))) && self.ladung_am_lager(x.plan().iter().skip(1)).is_some_and(|a| a.id == b.id);
        self.leute.iter().filter(|x| x.id != 0 && x.id != m.id && x.drin.is_none() && x.tot().is_none() && rang(x) < rang(m) && wartet(x) && self.karte.sieht(x.ort, tuer)).count()
    }
    /// Somebody else is nearer to this door, with something to do there or standing before it.
    fn jemand_naeher(&self, m: &Mensch, b: &crate::bauen::Bau) -> bool {
        let tuer = b.tuer();
        let rang = |x: &Mensch| (abstand(x.ort, tuer), x.id);
        self.leute.iter().any(|x| {
            x.id != 0 && x.id != m.id && x.drin.is_none() && x.tot().is_none() && !x.fort && rang(x) < rang(m) && {
                let will = (0..3).any(|k| self.ladung_am_lager(x.plan().iter().skip(k)).is_some_and(|a| a.id == b.id));
                will && self.karte.sieht(x.ort, tuer) || !matches!(x.plan().front(), Some(Tun::Geh(_) | Tun::Renn(_))) && nah(x.ort, tuer, 0.72)
            }
        })
    }
    /// Anyone with both hands free can give a neighbour elbow room, even if
    /// they arrived later. Keep the centre of a group roughly where it was.
    pub(crate) fn armfreiheit(&mut self, i: usize, dt: f32) {
        let m = &self.leute[i];
        if m.drin.is_some() || m.hand.is_some() || m.gegner.is_some() || m.traegt().is_some() || m.auf_bank() || m.tot().is_some() {
            return;
        }
        let frei = |t: &Tun| matches!(t, Tun::Tu(Jubeln | Lachen | Winken | Zeigen | Strecken | Staunen, _, Wirkung::Nichts));
        if !m.plan().front().is_some_and(frei) && !(matches!(m.plan().front(), Some(Tun::Tu(Stehen, _, Wirkung::Nichts) | Tun::Schau(_))) && m.plan().get(1).is_some_and(frei)) {
            return;
        }
        let mut schritt = [0.; 2];
        self.verkehr.nachbarn(m.ort, 1.32, |j| {
            let Some(n) = self.leute.get(j) else { return };
            if i == j || n.drin.is_some() || n.tot().is_some() || n.bahre.is_some() || !nah(m.ort, n.ort, 1.32) {
                return;
            }
            // The partner waving you over for a hug must stay within reach.
            let umarmt = |a: &Mensch, b: &Mensch| a.plan().iter().take(4).any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Umarme(id)) if *id == b.id));
            if umarmt(m, n) || umarmt(n, m) {
                return;
            }
            let d = abstand(m.ort, n.ort);
            let platz = if n.wer == crate::Wer::Kind || m.wer == crate::Wer::Kind { 1.0 } else { 1.32 };
            if d < platz {
                let von = if d < 0.001 { [if m.id < n.id { -1. } else { 1. }, 0.] } else { [0, 1].map(|k| (m.ort[k] - n.ort[k]) / d) };
                for k in 0..2 {
                    schritt[k] += von[k] * (platz - d) * 0.5;
                }
            }
        });
        let l = abstand([0.; 2], schritt);
        if l > 0.002 {
            let ort = [0, 1].map(|k| m.ort[k] + schritt[k] * (0.65 * dt / l).min(1.));
            if self.karte.tritt(m.ort, ort) && !self.land.im_weg(ort, 0.3) && self.feste_baenke().iter().all(|b| b.abstand(ort) > 0.34) {
                self.leute[i].ort = ort;
            }
        }
    }
    /// Whoever only stands about steps out of the way of a cart, a stretcher or somebody who is stuck, and then looks back to where they looked.
    pub(crate) fn platz_machen(&mut self) {
        // Somebody comes to them with open arms: they do not step aside just then.
        let erwartet: Vec<u32> =
            self.leute.iter().flat_map(|m| m.plan().iter().take(4)).filter_map(|t| if let Tun::Tu(_, _, Wirkung::Umarme(id)) = t { Some(*id) } else { None }).collect();
        // Position, direction and half the width of what comes along.
        let mut kommt: Vec<(u32, Ort, f32, f32)> = self
            .leute
            .iter()
            .filter(|m| m.drin.is_none() && if m.fuhre == Fuhre::Hand { m.stau() >= 12 && m.pfad().len() + m.plan().len() > 1 } else { m.tempo > 0.05 })
            .map(|m| {
                // Who is stuck looks this way and that, but wants to go on along the path.
                let hin = m.pfad().last().filter(|_| m.fuhre == Fuhre::Hand).map_or(m.blick, |z| (z[0] - m.ort[0]).atan2(z[1] - m.ort[1]));
                (
                    m.id,
                    m.ort,
                    hin,
                    match m.fuhre {
                        Fuhre::Hand => 0.45,
                        Fuhre::Karre => 0.75,
                        Fuhre::Ochse => 0.95,
                    },
                )
            })
            .collect();
        // What stands before the wagon or beside the ox is in the way as well.
        for m in self.leute.iter().filter(|m| m.fuhre == Fuhre::Ochse && m.drin.is_none() && m.tempo > 0.05) {
            let [o, w] = zug(m);
            kommt.push((m.id, w, (o[0] - w[0]).atan2(o[1] - w[1]), 1.));
        }
        for t in self.tragen.iter().filter(|t| t.da && t.helfer.is_some()) {
            // Beside the fallen there has to be room for all the hands.
            let steht = !matches!(t.stufe, crate::trage::Stufe::Tragen(_) | crate::trage::Stufe::Holen);
            kommt.push((0, if steht { t.ort } else { t.ende(0) }, t.blick, if steht { 1.25 } else { 0.75 }));
        }
        for (wer, o, w, breit) in kommt {
            let (s, c) = w.sin_cos();
            for i in 0..self.leute.len() {
                let m = &self.leute[i];
                let (a, b) = (m.ort[0] - o[0], m.ort[1] - o[1]);
                let (vor, quer) = (a * s + b * c, a * c - b * s);
                let hinten = if wer == 0 && breit > 1. { -2.1 } else { -0.3 };
                // Turning round and setting out takes its time.
                let vorn = if wer == 0 {
                    2.8
                } else if breit < 0.5 {
                    1.3
                } else {
                    4.2
                };
                if !(hinten..vorn).contains(&vor) || quer.abs() > breit || m.id == wer || m.id == 0 || erwartet.contains(&m.id) || self.bretter(m.ort) > 0. {
                    continue;
                }
                let steht = m.drin.is_none()
                    && m.tot().is_none()
                    && m.gegner.is_none()
                    && m.hand.is_none()
                    && !m.gefasst
                    && m.fuhre == Fuhre::Hand
                    && !Welt::oben(m)
                    && !m.schlaf
                    && !m.krank();
                let frei = matches!(m.plan().front(), Some(Tun::Tu(Stehen | Reden | Lachen | Zeigen | Winken | Spielen | Suchen | Staunen | Rufen | Singen | Musizieren | Jonglieren | Trinken, d, Wirkung::Nichts)) if d - m.seit > 0.6);
                if !steht || !frei {
                    continue;
                }
                // To the nearer side first, further out if that is taken.
                let seite = if quer < 0. { -1. } else { 1. };
                let platz = |k: f32, r: f32| [m.ort[0] + (k * (breit + r) - quer) * c, m.ort[1] - (k * (breit + r) - quer) * s];
                let ziel =
                    [(seite, 0.3), (seite, 0.9), (-seite, 0.3), (-seite, 0.9)].into_iter().map(|(k, r)| platz(k, r)).find(|&p| self.karte.frei(p) && self.frei_fuer(m.id, p));
                let Some(z) = ziel else { continue };
                let hin = [m.ort[0] + 5. * m.blick.sin(), m.ort[1] + 5. * m.blick.cos()];
                let m = &mut self.leute[i];
                let seit = m.seit;
                m.dauer_anpassen(0, |d| d - seit);
                m.vorziehen(Tun::Schau(hin));
                m.vorziehen(Tun::Geh(z));
                m.pfad_verwerfen();
                m.seit = 0.;
            }
        }
    }
}

/// Strips across the valley, four metres wide.
const STREIFEN: usize = 66;
/// Everybody on their feet, strip by strip and with nothing but the place: most are too far away, and that shows without looking at them.
#[derive(Clone, Default)]
pub(crate) struct Verkehr {
    anfang: Vec<usize>,
    orte: Vec<(Ort, usize)>,
    /// Too long for one place, and never many.
    zuege: Vec<usize>,
}
fn streifen(z: f32) -> usize {
    ((z * 0.25 + 33.).max(0.) as usize).min(STREIFEN - 1)
}
impl Verkehr {
    pub fn erfasse(&mut self, leute: &[Mensch]) {
        self.anfang.clear();
        self.anfang.resize(STREIFEN + 2, 0);
        self.zuege.clear();
        let geht = |m: &&Mensch| m.fuhre != Fuhre::Ochse && m.drin.is_none() && m.tot().is_none() && !Welt::oben(m);
        for m in leute.iter().filter(geht) {
            self.anfang[streifen(m.ort[1]) + 2] += 1;
        }
        for f in 2..STREIFEN + 2 {
            self.anfang[f] += self.anfang[f - 1];
        }
        self.orte.resize(self.anfang[STREIFEN + 1], Default::default());
        for (i, m) in leute.iter().enumerate() {
            if geht(&m) {
                let platz = &mut self.anfang[streifen(m.ort[1]) + 1];
                self.orte[*platz] = (m.ort, i);
                *platz += 1;
            } else if m.fuhre == Fuhre::Ochse {
                self.zuege.push(i);
            }
        }
    }
    #[inline]
    pub(crate) fn nachbarn(&self, o: Ort, weit: f32, mut f: impl FnMut(usize)) {
        self.zuege.iter().for_each(|&i| f(i));
        // Nobody gets further than that within one step.
        let weit = weit + 0.45;
        let (von, bis) = (self.anfang[streifen(o[1] - weit)], self.anfang[streifen(o[1] + weit) + 1]);
        self.orte[von..bis].iter().filter(|x| nah(x.0, o, weit)).for_each(|x| f(x.1));
    }
}
/// What the hands carry, from above: how far to the left of the body, from where to where ahead of it, half its thickness.
fn traglast(m: &Mensch) -> Option<(f32, f32, f32, f32)> {
    if m.fuhre != Fuhre::Hand {
        return None;
    }
    Some(match m.traegt()?.0 {
        Ware::Stamm => (-0.22, -1.2, 1.18, 0.14),
        Ware::Bretter => (-0.18, -0.92, 1., 0.1),
        Ware::Bier | Ware::Mehl | Ware::Korn if m.wer != crate::Wer::Kind => (-0.27, 0.05, 0.4, 0.2),
        _ => (0., 0.37, 0.37, 0.22),
    })
}
/// Closer than this two of them may touch within a step.
fn fuehlung(m: &Mensch, n: &Mensch) -> f32 {
    let lang = |m: &Mensch| match m.traegt() {
        Some((Ware::Stamm | Ware::Bretter, _)) => 1.45,
        Some(_) => 0.85,
        None => 0.25,
    };
    let kontakt: f32 = lang(m) + lang(n) + 0.15;
    if matches!(n.haltung, Tanzen | Jubeln) { kontakt.max(1.65) } else { kontakt }
}
fn langes_holz(m: &Mensch) -> bool {
    m.fuhre == Fuhre::Hand && matches!(m.traegt(), Some((Ware::Stamm | Ware::Bretter, _)))
}
/// Circles that cover the load, for somebody who looks there.
fn lastkreise(m: &Mensch, ort: Ort, blick: f32) -> impl Iterator<Item = (Ort, f32)> {
    let last = traglast(m);
    let n = last.map_or(0, |l| if l.2 - l.1 > 1. { 6 } else { 1 });
    let (s, c) = blick.sin_cos();
    (0..n).map(move |k| {
        let (x, von, bis, r) = last.unwrap();
        let l = if n == 1 { (von + bis) / 2. } else { von + (bis - von) * k as f32 / (n - 1) as f32 };
        ([ort[0] + l * s + x * c, ort[1] + l * c - x * s], r + (bis - von) * if n == 1 { 0.3 } else { 0. })
    })
}
/// How fast one turns on one's feet: a step at a time, and slower the longer what one carries.
pub(crate) fn wendig(m: &Mensch) -> f32 {
    match m.traegt() {
        // Its wheel is two metres ahead: that takes a walk round the feet, not a jerk.
        _ if m.fuhre == Fuhre::Karre => 2.2,
        _ if m.fuhre == Fuhre::Ochse => 4.,
        Some((Ware::Stamm | Ware::Bretter, _)) => 1.55,
        Some(_) => 4.,
        _ if m.eimer() => 3.,
        _ if m.wer == crate::Wer::Kind => 5.,
        _ if m.haltung == crate::Haltung::Rennen => 7.,
        _ => 4.5,
    }
}
fn breite(m: &Mensch) -> f32 {
    if m.fuhre != Fuhre::Hand {
        0.85
    } else if m.eimer() {
        0.48
    } else if langes_holz(m) {
        0.42
    } else {
        0.36
    }
}
/// Half the wheel of a barrow and the stones along the edge of an open workshop.
pub(crate) const KARRENRAD: f32 = 0.52;
/// From the hand on the rope to the middle of the ox, and from there to the front of the wagon.
pub const STRICK: f32 = 2.5;
pub const DEICHSEL: f32 = 2.22;
/// Ox and wagon keep their own place: they are drawn along and do not swing round with the leader.
pub(crate) fn zug(m: &Mensch) -> [Ort; 2] {
    m.zug.unwrap_or_else(|| {
        let (s, c) = m.blick.sin_cos();
        [STRICK, STRICK + DEICHSEL].map(|l| [m.ort[0] - l * s, m.ort[1] - l * c])
    })
}
fn nachziehen(o: Ort, hinter: Ort, l: f32, hoechstens: f32) -> Ort {
    let d = abstand(o, hinter);
    let k = if d > l { (d - l).min(hoechstens) / d } else { 0. };
    [o[0] + (hinter[0] - o[0]) * k, o[1] + (hinter[1] - o[1]) * k]
}
/// Led back past its own wagon the ox steps round the front of it, instead of walking into it, and the wagon turns about its middle.
fn wendet([o, w]: [Ort; 2], hand: Ort, weg: f32) -> Option<[Ort; 2]> {
    const MITTE: f32 = 0.9;
    let (h, v, d) = ([hand[0] - o[0], hand[1] - o[1]], [o[0] - w[0], o[1] - w[1]], abstand(o, hand));
    if d <= STRICK || d > 6. || h[0] * v[0] + h[1] * v[1] >= 0. {
        return None;
    }
    let l = v[0].hypot(v[1]).max(0.01);
    let (s, c) = (weg / (DEICHSEL + MITTE)).copysign(h[1] * v[0] - h[0] * v[1]).sin_cos();
    let (alt, neu) = ([v[0] / l, v[1] / l], [(v[0] * c - v[1] * s) / l, (v[1] * c + v[0] * s) / l]);
    let w = [0, 1].map(|k| w[k] + (neu[k] - alt[k]) * MITTE);
    Some([[0, 1].map(|k| w[k] + neu[k] * DEICHSEL), w])
}
/// Way out of and distance to the bodies of ox and wagon.
fn am_zug([o, w]: [Ort; 2], p: Ort) -> [(Ort, f32); 2] {
    let l = abstand(o, w).max(0.01);
    let v = [(o[0] - w[0]) / l, (o[1] - w[1]) / l];
    // Middle along the shaft and half the length and width.
    [(o, 0.42, 1.32, 0.36), (w, -1., 1.5, 0.92)].map(|(m, vor, lang, breit)| kasten_abstand([p[0] - m[0] - v[0] * vor, p[1] - m[1] - v[1] * vor], v, [breit, lang]))
}
/// The same two for the map while they stand: from the nose to the tail with the shaft in between, nobody steps over that.
/// A little smaller, `wand` adds a hand's breadth all round.
pub(crate) fn abgestellt([o, w]: [Ort; 2]) -> [(Ort, f32, Ort); 2] {
    let d = (o[0] - w[0]).atan2(o[1] - w[1]);
    let auf = |q: Ort, l: f32| [q[0] + l * d.sin(), q[1] + l * d.cos()];
    let deichsel = abstand(o, w) - 0.5;
    [(auf(o, (1.65 - deichsel) / 2.), d, [0.55, 1.65 + deichsel]), (auf(w, -0.88), d, [1.4, 2.75])]
}
/// Pushed out of whatever stands there, at most `weg`. `teile`: circles before and behind the middle.
fn entlang(o: Ort, vor: Ort, teile: &[(f32, f32)], nah: &[(&'static str, (Ort, f32, Ort))], weg: f32) -> Ort {
    let mut schub = [0f32; 2];
    for &(l, r) in teile {
        let p = [o[0] + l * vor[0], o[1] + l * vor[1]];
        for (_, k) in nah {
            let (n, d) = abstand_kasten(p, k);
            let tief = r - d;
            if tief > 0. && tief > schub[0] * n[0] + schub[1] * n[1] {
                let fehlt = tief - (schub[0] * n[0] + schub[1] * n[1]);
                schub = [schub[0] + n[0] * fehlt, schub[1] + n[1] * fehlt];
            }
        }
    }
    let l = schub[0].hypot(schub[1]);
    let k = if l > weg { weg / l } else { 1. };
    [o[0] + schub[0] * k, o[1] + schub[1] * k]
}
/// What a body takes up on the ground: the cart goes ahead of its pusher, the wagon behind the ox.
pub(crate) fn umriss(m: &Mensch) -> impl Iterator<Item = (Ort, f32)> {
    let mut v = [(m.ort, breite(m)); 8];
    let n = match m.fuhre {
        // The beam on its trestles before the carpenter.
        Fuhre::Hand if m.haltung == crate::Haltung::Haemmern => {
            let (s, c) = m.blick.sin_cos();
            for (p, x) in v[1..].iter_mut().zip([-0.6, 0., 0.6]) {
                *p = ([m.ort[0] + 0.62 * s + x * c, m.ort[1] + 0.62 * c - x * s], 0.32)
            }
            4
        }
        Fuhre::Hand => {
            // Where blades or skirts fly one keeps away.
            if m.gegner.is_some() {
                v[0].1 = 0.95;
            } else if m.haltung == crate::Haltung::Tanzen {
                v[0].1 = 0.75;
            }
            let mut n = 1;
            if m.traegt().is_some() {
                for (p, (o, r)) in v[1..].iter_mut().zip(lastkreise(m, m.ort, m.blick)) {
                    *p = (o, r + 0.04);
                    n += 1;
                }
            }
            n
        }
        Fuhre::Karre => {
            let (s, c) = m.blick.sin_cos();
            for (p, (l, r)) in v.iter_mut().zip([(0., 0.4), (0.8, 0.5), (1.5, 0.6)]) {
                *p = ([m.ort[0] + l * s, m.ort[1] + l * c], r)
            }
            3
        }
        Fuhre::Ochse => {
            let [o, w] = zug(m);
            let l = abstand(o, w).max(0.01);
            let (s, c) = ((o[0] - w[0]) / l, (o[1] - w[1]) / l);
            v[0].1 = 0.4;
            // Nobody steps over the taut rope. Whoever let go of it left none between himself and the ox.
            let kopf = [0, 1].map(|k| o[k] + 1.3 * [s, c][k]);
            v[7] = (if abstand(kopf, m.ort) < STRICK + 1. { [0, 1].map(|k| (m.ort[k] + kopf[k]) / 2.) } else { kopf }, 0.15);
            for (p, (q, l, r)) in v[1..].iter_mut().zip([(o, 1.3, 0.35), (o, 0.5, 0.5), (o, -0.5, 0.55), (w, 0.3, 0.7), (w, -0.7, 0.9), (w, -1.6, 0.9)]) {
                *p = ([q[0] + l * s, q[1] + l * c], r)
            }
            8
        }
    };
    v.into_iter().take(n).skip((m.drin.is_some() && n > 1) as usize)
}
const REICH: f32 = 3.2;
/// So many tenths of a second held up, and nothing but walls counts any more.
pub(crate) const DURCH: u16 = 60;
/// The same circle by circle, and quick for all those who are just bodies.
#[inline]
fn je_kreis(m: &Mensch, mut f: impl FnMut(Ort, f32)) {
    if m.fuhre == Fuhre::Hand && m.traegt().is_none() && m.gegner.is_none() && !matches!(m.haltung, crate::Haltung::Haemmern | crate::Haltung::Tanzen) {
        f(m.ort, breite(m))
    } else {
        umriss(m).for_each(|(o, r)| f(o, r))
    }
}
/// How far from its leader a team can still be in the way.
fn reich(m: &Mensch) -> f32 {
    if m.fuhre == Fuhre::Ochse { 9.5 } else { REICH }
}
/// From the nearest point of a box to `p`: the way out and how far away it is, negative inside.
pub(crate) fn abstand_kasten(p: Ort, (o, w, m): &(Ort, f32, Ort)) -> (Ort, f32) {
    kasten_abstand([p[0] - o[0], p[1] - o[1]], [w.sin(), w.cos()], [m[0] * 0.5, m[1] * 0.5])
}
/// The same from its middle, with sine and cosine of its turn and half its size.
#[inline]
pub(crate) fn kasten_abstand(d: Ort, [s, c]: Ort, h: Ort) -> (Ort, f32) {
    let q = [d[0] * c - d[1] * s, d[0] * s + d[1] * c];
    let a = [q[0] - q[0].clamp(-h[0], h[0]), q[1] - q[1].clamp(-h[1], h[1])];
    let l = a[0].hypot(a[1]);
    let (r, l) = if l > 1e-4 {
        ([a[0] / l, a[1] / l], l)
    } else {
        let tief = [h[0] - q[0].abs(), h[1] - q[1].abs()];
        if tief[0] < tief[1] { ([1f32.copysign(q[0]), 0.], -tief[0]) } else { ([0., 1f32.copysign(q[1])], -tief[1]) }
    };
    ([r[0] * c + r[1] * s, r[1] * c - r[0] * s], l)
}
impl Welt {
    /// Houses, fences and walls a wheel would have to break through.
    fn hindernisse(&self, o: Ort, weit: f32) -> Vec<(&'static str, (Ort, f32, Ort))> {
        let mut v = self.waende_am_weg(o, weit);
        v.extend(self.karte.sockel.iter().copied().filter(|(_, k)| abstand_kasten(o, k).1 < weit));
        v
    }
    fn waende_am_weg(&self, o: Ort, weit: f32) -> Vec<(&'static str, (Ort, f32, Ort))> {
        let mut v = vec![];
        for b in self.bauten.iter().filter(|b| (b.ort[0] - o[0]).abs().max((b.ort[1] - o[1]).abs()) < 19. + weit) {
            if b.fertig() && matches!(b.art, crate::Art::Acker | crate::Art::Weide) {
                v.extend(b.feldzaun().map(|k| ("Feldzaun", k)));
            } else if !b.art.offen() && !b.art.wehr() && b.fortschritt() > 0.07 || b.art == crate::Art::Mauer && b.haelt() {
                v.extend(b.kaesten().into_iter().map(|k| (b.art.name(), k)));
            }
            v.extend(self.gartenzaun(b, |s| abstand_kasten(o, &(s.ort, s.dreh, s.was.mass())).1 < weit).map(|s| ("Gartenzaun", (s.ort, s.dreh, s.was.mass()))));
        }
        v.retain(|(_, k)| abstand_kasten(o, k).1 < weit);
        v
    }
    /// So close to a stall of the market that a shoulder would brush its cloth.
    pub fn an_der_bude(&self, p: Ort) -> bool {
        let buden = self.haendler.iter().filter(|h| h.da).map(|h| (h.platz, h.blick)).chain(self.staende.iter().filter(|s| s.da).map(|s| (s.platz, s.blick)));
        buden.into_iter().any(|(o, blick)| {
            let w = (blick[0] - o[0]).atan2(blick[1] - o[1]);
            abstand(o, p) < 3. && abstand_kasten(p, &([o[0] + 0.372 * w.sin(), o[1] + 0.372 * w.cos()], w, [3.2, 2.1])).1 < 0.3
        })
    }
    /// As near to `x` as a cart in front of its pusher allows, who looks at `hin` or else at the nearest wall.
    pub(crate) fn karrenplatz(&self, x: Ort, hin: Option<Ort>) -> Ort {
        let mut nah = self.waende_am_weg(x, 6.);
        let fest = nah.len();
        nah.extend(self.karte.sockel.iter().copied().filter(|(_, k)| abstand_kasten(x, k).1 < 6.));
        let Some((n, d)) = nah.iter().map(|(_, k)| abstand_kasten(x, k)).min_by(|a, b| a.1.total_cmp(&b.1)).filter(|k| k.1 < 2.45) else {
            return x;
        };
        let z = hin.unwrap_or([x[0] - n[0] * (d.max(0.) + 0.5), x[1] - n[1] * (d.max(0.) + 0.5)]);
        // The floor of an open workshop is a step up: the cart stays before it, as long as the hand still reaches what lies there.
        let da: Vec<_> = nah.iter().map(|(_, k)| *k).filter(|k| abstand_kasten(x, k).1 < 2.2).collect();
        let geht = |o: Ort| {
            let l = abstand(o, z).max(0.1);
            let v = [(z[0] - o[0]) / l, (z[1] - o[1]) / l];
            let weg = |l: f32, r: f32, k: &(Ort, f32, Ort)| abstand_kasten([o[0] + l * v[0], o[1] + l * v[1]], k).1 > r;
            // Of a floor the edging stands out as well, and the wheel is the first to run against it.
            self.karte.frei(o) && nah.iter().enumerate().all(|(i, (_, k))| weg(0., 0.6, k) && weg(0.8, 0.42, k) && weg(1.5, 0.52, k) && (i < fest || weg(1.91, KARRENRAD, k)))
        };
        let orte =
            || (0..144).map(|k| ((k + 15) / 16) as f32 * 0.6).zip((0..144).map(|k| k as f32 * std::f32::consts::TAU / 16.)).map(|(r, a)| [x[0] + r * a.sin(), x[1] + r * a.cos()]);
        let reicht = |o: Ort| da.iter().all(|k| abstand_kasten(o, k).1 < 2.75);
        orte().find(|&o| reicht(o) && geht(o)).or_else(|| orte().find(|&o| geht(o))).unwrap_or(x)
    }
    /// In what a cart or a team stands right now, where, and how deep. For the tests and the measuring tools.
    pub fn gespann_steckt(&self, m: &Mensch) -> Option<(&'static str, Ort, f32)> {
        if m.fuhre == Fuhre::Hand {
            return None;
        }
        let mut nah = self.hindernisse(m.ort, 9.);
        if m.fuhre == Fuhre::Karre && self.faehrt_ein(m) {
            nah.retain(|k| k.0 != crate::Art::Karrenschuppen.name());
        }
        umriss(m)
            .skip(m.drin.is_none() as usize)
            .flat_map(|(o, r)| nah.iter().map(move |(was, k)| (*was, o, r - abstand_kasten(o, k).1)))
            .filter(|x| x.2 > 0.12)
            .max_by(|a, b| a.2.total_cmp(&b.2))
    }
    /// A tight turn can bring the wheel past the driver after he has taken his step.
    /// Keep his feet clear without moving the lead point that the ox and his route follow.
    pub fn neben_dem_wagen(&self, m: &Mensch, ort: Ort) -> Ort {
        let Some(z) = m.zug.filter(|z| !m.lose && m.drin.is_none() && nah(ort, z[1], 3.2)) else { return ort };
        // Past the front board the shafts still flank the ox. Leave sideways there.
        let [o, w] = z;
        let l = abstand(o, w).max(0.01);
        let [s, c] = [0, 1].map(|i| (o[i] - w[i]) / l);
        let [x, y] = [0, 1].map(|i| ort[i] - w[i]);
        let vor = x * s + y * c;
        if vor > 1.65 {
            return ort;
        }
        let (n, d) = if vor > -1.5 {
            let quer = x * c - y * s;
            let seite = 1f32.copysign(quer);
            ([c * seite, -s * seite], quer.abs() - 0.92)
        } else {
            am_zug(z, ort)[1]
        };
        if d >= 0.28 {
            return ort;
        }
        let p = [0, 1].map(|k| ort[k] + n[k] * (0.28 - d));
        // A wall or a tree may be next to that wheel. Go a little along the side.
        let frei = |&q: &Ort| self.karte.tritt(ort, q) && !self.land.nass(q) && am_zug(z, q).iter().all(|x| x.1 > 0.23);
        [0., 0.35, -0.35, 0.7, -0.7, 1.05, -1.05].into_iter().map(|t| [p[0] + n[1] * t, p[1] - n[0] * t]).find(frei).unwrap_or(ort)
    }
    /// The ox follows on its rope, the wagon on its shaft. At his stall and at the inn the trader lets go.
    pub(crate) fn zuege_ziehen(&mut self, dt: f32) {
        for i in 0..self.leute.len() {
            let m = &self.leute[i];
            // An old save can still have a carter on the gallery. Let him follow the stairs:
            // turning away from the wall here would undo each turn towards the next step.
            if m.fuhre == Fuhre::Karre && m.tempo > 0. && m.hoch <= 0. && !matches!(m.plan().front(), Some(Tun::Gang(_))) && !self.faehrt_ein(m) {
                // The wall turns the cart aside before it goes in; straight on, towards where the way goes next.
                let (s, c) = m.blick.sin_cos();
                let vorn = [m.ort[0] + 1.2 * s, m.ort[1] + 1.2 * c];
                let nah = self.hindernisse(vorn, 1.1);
                let trifft = [(0.8, 0.5), (1.5, 0.6)].into_iter().flat_map(|(l, r)| nah.iter().map(move |(_, k)| (l, r, k))).map(|(l, r, k)| {
                    let (n, d) = abstand_kasten([m.ort[0] + l * s, m.ort[1] + l * c], k);
                    (r - d, n[0] * c - n[1] * s)
                });
                if let Some((tief, quer)) = trifft.filter(|x| x.0 > 0.).max_by(|a, b| a.0.total_cmp(&b.0)) {
                    let weiter = m.pfad().iter().rev().find(|z| abstand(**z, m.ort) > 1.6).map_or(0., |z| (z[0] - m.ort[0]) * c - (z[1] - m.ort[1]) * s);
                    let seite = if quer.abs() > 0.35 || weiter == 0. { quer } else { weiter };
                    self.leute[i].blick += (tief * 1.2).min(6. * dt).copysign(seite);
                }
            }
            let m = &self.leute[i];
            if m.fuhre != Fuhre::Ochse {
                if m.zug.is_some() {
                    self.leute[i].zug = None
                }
                continue;
            }
            let [mut o, mut w] = zug(m);
            let laesst = m.wagen_steht() || m.drin.is_some() || self.haendler.iter().any(|h| m.rolle == Rolle::Haendler(h.id) && abstand(h.platz, m.ort) < 1.6);
            if !laesst {
                let ab = abstand(o, m.ort) > 9.;
                // Between walls and fences there is no room for it, there they are drawn along on the way of the leader.
                match wendet([o, w], m.ort, 1.7 * dt).filter(|_| !m.lose && self.hindernisse(w, 4.).is_empty()) {
                    Some(z) => [o, w] = z,
                    None => o = nachziehen(o, m.ort, STRICK, if ab { f32::MAX } else { 2.6 * dt }),
                }
                // Unhitched the wagon stays.
                if m.lose {
                    self.leute[i].zug = Some([o, w]);
                    continue;
                }
                w = nachziehen(w, o, DEICHSEL, f32::MAX);
                // Round a corner they are drawn against the wall and slide along it, not through.
                let nah = if m.tempo > 0. && !ab { self.hindernisse(w, 5.) } else { vec![] };
                if !nah.is_empty() {
                    let weg = 2.6 * dt;
                    let l = abstand(o, m.ort).max(0.01);
                    o = entlang(o, [(m.ort[0] - o[0]) / l, (m.ort[1] - o[1]) / l], &[(1.3, 0.35), (0.4, 0.5), (-0.5, 0.55)], &nah, weg);
                    for _ in 0..4 {
                        let l = abstand(o, w).max(0.01);
                        w = entlang(w, [(o[0] - w[0]) / l, (o[1] - w[1]) / l], &[(0.3, 0.7), (-0.7, 0.9), (-1.6, 0.9)], &nah, weg / 2.);
                        let l = abstand(o, w).max(0.01);
                        w = [0, 1].map(|k| o[k] + (w[k] - o[k]) * DEICHSEL / l);
                    }
                }
            }
            self.leute[i].zug = Some([o, w]);
        }
    }
}

/// The walker is borrowed separately. A slow step can also move a child or take a load.
pub(crate) struct Weg<'a> {
    pub land: &'a mut crate::Land,
    pub karte: &'a crate::weg::Karte,
    pub verkehr: &'a Verkehr,
    pub tore: &'a [crate::ring::Torzu],
    pub wachweg: Option<&'a [crate::strasse::Bruecke]>,
    pub vor: &'a [Mensch],
    pub nach: &'a [Mensch],
    /// How muddy the bare ground is.
    pub nass: f32,
    /// How deep the fresh snow lies.
    pub schnee: f32,
    pub regen: bool,
    /// The stage on the square and the way it faces.
    pub buehne: Option<(Ort, f32)>,
    /// The benches of the stages and the way they face, see `Welt::fischbaenke`.
    pub baenke: &'a [(Ort, f32)],
    /// The next stretch leads through an open workshop, see `Welt::offen_dazwischen`: no wall stands in between.
    pub offen: bool,
    /// Who is around the walker whose turn it is, see `umsehen`.
    pub nahe: ([u32; UMSTEHENDE], usize),
}
/// More do not fit around one.
pub(crate) const UMSTEHENDE: usize = 40;
/// Is there anybody at all to run into, and anything? Mostly not, and then nobody has to look twice.
#[derive(Clone, Copy)]
pub(crate) struct Nah {
    pub wer: bool,
    pub was: bool,
}
impl Weg<'_> {
    /// Turning, or making room for the man coming the other way, can take a foot off the stones.
    pub(crate) fn am_ufer(&self, m: &Mensch, p: Ort, z: Ort) -> Ort {
        let Some(bruecken) = self.wachweg else { return p };
        let geht = |q| self.land.trockener_tritt(q, bruecken);
        if geht(p) || !geht(m.ort) || m.stau() > DURCH || m.pfad().len() == 1 && !geht(z) {
            return p;
        }
        let d = abstand(m.ort, p) / abstand(m.ort, z).max(0.01);
        let [x, y] = [0, 1].map(|i| (z[i] - m.ort[i]) * d);
        for w in [0f32, 0.55, -0.55, 1.1, -1.1, 1.57, -1.57] {
            let (s, c) = w.sin_cos();
            let q = [m.ort[0] + x * c - y * s, m.ort[1] + x * s + y * c];
            if geht(q) && self.karte.tritt(m.ort, q) {
                return q;
            }
        }
        m.ort
    }

    #[inline]
    pub(crate) fn nachbarn(&self, o: Ort, weit: f32, mut f: impl FnMut(&Mensch)) {
        self.verkehr.nachbarn(o, weit, |i| {
            if let Some(n) = self.wer(i) {
                f(n)
            }
        });
    }
    #[inline]
    fn wer(&self, i: usize) -> Option<&Mensch> {
        if i < self.vor.len() { self.vor.get(i) } else { self.nach.get(i.checked_sub(self.vor.len() + 1)?) }
    }
    /// Looks once who is around `m`. The questions of this step then only go to them.
    pub(crate) fn umsehen(&mut self, m: &Mensch) {
        let (mut nahe, mut n) = ([0; UMSTEHENDE], 0);
        self.verkehr.nachbarn(m.ort, REICH, |i| {
            if n < UMSTEHENDE && i != self.vor.len() {
                nahe[n] = i as u32;
                n += 1;
            }
        });
        self.nahe = (nahe, n);
    }
    #[inline]
    fn umstehende(&self, f: impl FnMut(&Mensch)) {
        self.nahe.0[..self.nahe.1].iter().filter_map(|&i| self.wer(i as usize)).for_each(f);
    }
    /// A wagon ahead on the same road that has not left enough room yet.
    pub(crate) fn kolonne(&self, m: &Mensch) -> bool {
        let (s, c) = m.blick.sin_cos();
        let vorn = if m.fuhre == Fuhre::Karre { 2.2 } else { 0.6 };
        self.vor.iter().chain(self.nach).any(|n| {
            // Of two that would wait for each other, the one with the higher number does: so there is never a ring of them.
            if n.fuhre == Fuhre::Hand || n.id == m.id || n.id > m.id && n.haltung == Stehen || n.drin.is_some() || !matches!(n.plan().front(), Some(Tun::Geh(_) | Tun::Renn(_))) {
                return false;
            }
            let (a, b) = (n.ort[0] - m.ort[0], n.ort[1] - m.ort[1]);
            let (vor, quer) = (a * s + b * c, a * c - b * s);
            // Once stopped, only a good gap is worth setting out again.
            let lang = vorn + if n.fuhre == Fuhre::Ochse { 7. } else { 0.4 } + if m.haltung == Stehen { 1.8 } else { 0. };
            quer.abs() < 1.8 && (0. ..lang).contains(&vor) && (vor > 0.05 || n.id < m.id) && s * n.blick.sin() + c * n.blick.cos() > 0.5
        })
    }
    /// Feet follow the trunk: it turns towards the way out, and the step goes where it looks.
    pub(crate) fn schreite(&self, m: &mut Mensch, p: Ort, weg: f32, rest: &mut f32) -> Ort {
        use std::f32::consts::{PI, TAU};
        let l = abstand(m.ort, p);
        if l < 0.002 {
            return p;
        }
        let bogen = crate::rest((p[0] - m.ort[0]).atan2(p[1] - m.ort[1]) - m.blick + PI, TAU) - PI;
        // A nudge of a few millimetres is no way to look at.
        let dreh = self.wende(m, (bogen * 0.6).clamp(-*rest, *rest) * (l / weg).min(1.));
        *rest -= dreh.abs();
        let l = l * (bogen - dreh).cos().max(0.2);
        let (s, c) = m.blick.sin_cos();
        let q = [m.ort[0] + s * l, m.ort[1] + c * l];
        if self.karte.frei(q) || !self.karte.frei(m.ort) { q } else { p }
    }
    /// Turns by so much, unless what is carried would sweep somebody off their feet. How much it was.
    pub(crate) fn wende(&self, m: &mut Mensch, dreh: f32) -> f32 {
        if dreh != 0. && langes_holz(m) && m.stau() < 40 && self.trifft(m, m.ort, m.blick + dreh) {
            return 0.;
        }
        m.blick = crate::rest(m.blick + dreh + std::f32::consts::PI, std::f32::consts::TAU) - std::f32::consts::PI;
        dreh
    }
    /// A small step round whoever takes the way ahead, the more willingly the longer it is, and always round the same side.
    pub(crate) fn ausweg(&self, m: &mut Mensch, z: Ort, weg: f32) -> Ort {
        if m.stau() < 3 {
            return m.ort;
        }
        let w = (z[0] - m.ort[0]).atan2(z[1] - m.ort[1]);
        // Those who meet both go to their right.
        let seite = if m.weicht() < -0.1 { -1. } else { 1. };
        let weg = weg * if m.traegt().is_some() { 0.5 } else { 0.75 };
        let seiten: &[f32] = if m.stau() < 9 { &[-0.4, -0.8, -1.3] } else { &[-0.4, -0.8, -1.3, -1.9, 0.6, 1.2, -2.6, 1.9, 2.6] };
        for &d in seiten {
            // To the other side only now and then: nobody sways from one foot to the other.
            if d > 0. && m.stau() % 8 != 0 {
                continue;
            }
            let d = d * seite;
            let q = [m.ort[0] + (w + d).sin() * weg, m.ort[1] + (w + d).cos() * weg];
            if self.karte.frei(q) && !self.trifft(m, q, m.blick) {
                m.zur_seite(d);
                return q;
            }
        }
        m.ort
    }
    /// Would this step or turn bring the body or its load into somebody, or somebody's load into it? Whoever is that close already may leave.
    pub(crate) fn trifft(&self, m: &Mensch, ort: Ort, blick: f32) -> bool {
        let mut da = false;
        let ich = (m.traegt().is_some(), if m.wer == crate::Wer::Kind { 0.14 } else { 0.18 });
        self.umstehende(|n| {
            if da || !nah(m.ort, n.ort, fuehlung(m, n)) || n.id == 0 || n.id == m.id || n.fuhre != Fuhre::Hand || m.hand == Some(n.id) || n.drin.is_some() || n.tot().is_some() {
                return;
            }
            let er = if n.wer == crate::Wer::Kind { 0.14 } else { 0.18 };
            // Closer than before and too close.
            let zu =
                |alt: Ort, neu: Ort, o: Ort, r: f32| nah(neu, o, r) && (neu[0] - o[0]).powi(2) + (neu[1] - o[1]).powi(2) < (alt[0] - o[0]).powi(2) + (alt[1] - o[1]).powi(2) - 1e-5;
            da |= zu(m.ort, ort, n.ort, ich.1 + er + if m.stau() < 20 { 0.05 } else { -0.03 });
            if ich.0 {
                for ((neu, r), (alt, _)) in lastkreise(m, ort, blick).zip(lastkreise(m, m.ort, m.blick)) {
                    da |= zu(alt, neu, n.ort, r + er) || n.traegt().is_some() && lastkreise(n, n.ort, n.blick).any(|(o, q)| zu(alt, neu, o, (r + q) * 0.8));
                }
            }
            if n.traegt().is_some() {
                da |= lastkreise(n, n.ort, n.blick).any(|(o, r)| zu(m.ort, ort, o, r + ich.1));
            }
        });
        da
    }
    /// Along ox and wagon, not through them. Whoever they have come over may leave.
    pub(crate) fn am_wagen(&self, m: &Mensch, mut p: Ort) -> Ort {
        for &i in &self.verkehr.zuege {
            let Some(z) = self.wer(i).filter(|n| n.id != m.id).and_then(|n| n.zug).filter(|z| nah(m.ort, z[1], 5.)) else { continue };
            for ((n, neu), (_, alt)) in am_zug(z, p).into_iter().zip(am_zug(z, m.ort)) {
                if alt > 0. && neu < 0.15 && neu < alt {
                    let raus = 0.15f32.min(alt) - neu;
                    p = [p[0] + n[0] * raus, p[1] + n[1] * raus];
                }
            }
        }
        p
    }
    /// Nobody is pushed into the bench of the fishers: out of it on the nearest side that is not the water.
    fn neben_der_bank(&self, p: Ort) -> Ort {
        let halb = crate::werk::FISCHBANK[1].map(|h| h + 0.1);
        for &(o, w) in self.baenke {
            let ((s, c), d) = (w.sin_cos(), [p[0] - o[0], p[1] - o[1]]);
            let (x, z) = (d[0] * c - d[1] * s, d[0] * s + d[1] * c);
            if x.abs() < halb[0] && z.abs() < halb[1] {
                let (x, z) = if x + halb[0] < halb[1] - z.abs() { (-halb[0], z) } else { (x, halb[1].copysign(z)) };
                return [o[0] + x * c + z * s, o[1] - x * s + z * c];
            }
        }
        p
    }
    /// Nobody climbs the stage over its rim, nor drops off it: pressed against the boards one slides along them.
    pub(crate) fn an_den_brettern(&self, von: Ort, nach: Ort) -> Ort {
        let nach = self.neben_der_bank(nach);
        let Some(b) = self.buehne else { return nach };
        let hoch = |p| crate::wunsch::bretter(b, p);
        let alt = hoch(von);
        if (hoch(nach) - alt).abs() < 0.28 {
            return nach;
        }
        let (s, c) = b.1.sin_cos();
        let d = [nach[0] - von[0], nach[1] - von[1]];
        let (x, z) = (d[0] * c - d[1] * s, d[0] * s + d[1] * c);
        let l = x.hypot(z);
        let laengs = [[c * l.copysign(x), -s * l.copysign(x)], [s * l.copysign(z), c * l.copysign(z)]];
        laengs.iter().map(|a| [von[0] + a[0], von[1] + a[1]]).find(|&p| (hoch(p) - alt).abs() < 0.28).unwrap_or(von)
    }
    /// Does the straight way lead over the rim of the stage?
    pub(crate) fn ueber_den_rand(&self, von: Ort, nach: Ort) -> bool {
        let Some(b) = self.buehne else { return false };
        let (l, hoch) = (abstand(von, nach).max(0.01), |t: f32| crate::wunsch::bretter(b, [0, 1].map(|k| von[k] + (nach[k] - von[k]) * t)));
        (0..60).map(|k| k as f32 * 0.12 / l).take_while(|t| *t < 1.).any(|t| (hoch(t) - hoch((t + 0.12 / l).min(1.))).abs() > 0.28)
    }
    /// A runner covers up to 42 cm in a step. Test the actual landing spot
    /// even at a corner or the very end, where steering has already stopped.
    pub(crate) fn lauftritt(&self, m: &Mensch, von: Ort, mut p: Ort) -> Ort {
        self.umstehende(|n| {
            if n.id == 0 || n.id == m.id || n.drin.is_some() || n.tot().is_some() || n.gegner == Some(m.id) || !nah(p, n.ort, 0.54) {
                return;
            }
            let rand = if m.wer == crate::Wer::Kind || n.wer == crate::Wer::Kind { 0.4 } else { 0.54 };
            let alt = abstand(von, n.ort);
            let d = abstand(p, n.ort);
            if d < rand && d < alt {
                let v = [0, 1].map(|i| (von[i] - n.ort[i]) / alt);
                let vor = (p[0] - n.ort[0]) * v[0] + (p[1] - n.ort[1]) * v[1];
                p = [0, 1].map(|i| p[i] + v[i] * (alt.min(rand) - vor));
            }
        });
        let rand = if m.wer == crate::Wer::Kind { 0.2 } else { 0.31 };
        self.karte.am_zaun_entlang(von, p, rand, 0.12)
    }
    /// Shoulder to shoulder is close enough: rather along the other than through. Who stands where the way ends does not count.
    pub(crate) fn schulter(&self, m: &Mensch, mut p: Ort, ende: Option<Ort>) -> Ort {
        self.umstehende(|n| {
            let vorbei = n.id == 0 || n.id == m.id || m.hand == Some(n.id) || n.drin.is_some() || n.tot().is_some() || n.fuhre != Fuhre::Hand;
            let rand = match n.haltung {
                Jubeln if m.wer == crate::Wer::Kind || n.wer == crate::Wer::Kind => 0.94,
                Jubeln => 1.1,
                Tanzen if m.wer != crate::Wer::Kind => 0.9,
                _ => 0.5,
            };
            if vorbei || !nah(p, n.ort, rand) || ende.is_some_and(|z| nah(z, n.ort, 0.55)) {
                return;
            }
            let (alt, neu) = (abstand(m.ort, n.ort), abstand(p, n.ort));
            if neu < alt && alt > 0.01 {
                let (a, b) = ((m.ort[0] - n.ort[0]) / alt, (m.ort[1] - n.ort[1]) / alt);
                let rein = (p[0] - m.ort[0]) * a + (p[1] - m.ort[1]) * b;
                p = [p[0] - a * rein, p[1] - b * rein];
            }
        });
        p
    }
    /// Steer early, then slide along the neighbour on the last tight step. Also says what is near enough to be looked at closely.
    pub(crate) fn ausweichen(&self, m: &mut Mensch, z: Ort, d: f32, weg: f32, dt: f32) -> (Ort, Nah) {
        let (x, y) = ((z[0] - m.ort[0]) / d, (z[1] - m.ort[1]) / d);
        let mut soll = 0f32;
        let mut eng = false;
        // After all too long a jam only the bodies count, or two with their loads push each other across the valley.
        let nur_leib = m.stau() > 45 && m.fuhre == Fuhre::Hand;
        let breit = if nur_leib { 0.3 } else { breite(m) };
        // What is carried gets there before the feet do.
        let spitze = traglast(m).filter(|_| !nur_leib).map_or(0., |l| l.2);
        let ende = m.pfad().len() == 1;
        let vorbei = |m: &Mensch, n: &Mensch| n.id == 0 || n.id == m.id || m.hand == Some(n.id) || n.drin.is_some() && n.fuhre != Fuhre::Ochse || n.tot().is_some();
        let mut dicht = false;
        let mut folge = 1.0f32;
        self.umstehende(|n| {
            let weit = (n.ort[0] - m.ort[0]).powi(2) + (n.ort[1] - m.ort[1]).powi(2);
            dicht |= weit < fuehlung(m, n).powi(2);
            if weit >= reich(n).powi(2) || vorbei(m, n) {
                return;
            }
            // On the march the torch hand needs room behind the next
            // shield. Shorten the stride until there is a gap again.
            if weit < 1.05 * 1.05
                && matches!(m.rolle, Rolle::Raeuber(_))
                && matches!(n.rolle, Rolle::Raeuber(_))
                && m.gegner.is_none()
                && n.gegner.is_none()
                && m.haltung == Gehen
                && n.haltung == Gehen
                && n.tempo > 0.5
                && !crate::rammzug::an_der_ramme(m)
            {
                let (s, c) = n.blick.sin_cos();
                let (a, b) = (n.ort[0] - m.ort[0], n.ort[1] - m.ort[1]);
                if x * s + y * c > 0.8 && a * x + b * y > 0.35 && (b * x - a * y).abs() < 0.6 {
                    folge = folge.min(((weit.sqrt() - 0.85) / 0.2).clamp(0.35, 1.));
                }
            }
            je_kreis(n, |o, r| {
                if nur_leib && n.fuhre == Fuhre::Hand && (o != n.ort || r > 0.4) {
                    return;
                }
                let (a, b) = (o[0] - m.ort[0], o[1] - m.ort[1]);
                let (vor, quer) = (a * x + b * y, b * x - a * y);
                let platz = breit + r;
                if vor < 0. || vor > d + 0.05 + spitze || quer.abs() > platz + weg {
                    eng |= vor.abs() < platz + weg && quer.abs() < platz + weg;
                    return;
                }
                let vor = (vor - spitze).max(0.);
                eng |= vor < platz + weg;
                if vor > 1.6 + platz || quer.abs() > platz {
                    return;
                }
                let gleich = if n.tempo > 0. {
                    let (s, c) = n.blick.sin_cos();
                    x * s + y * c
                } else {
                    0.
                };
                if n.tempo > 0. && gleich > 0.8 && vor > platz && m.tempo <= n.tempo + 0.2 {
                    return;
                }
                let rechts = if gleich < -0.5 && n.tempo > 0. { quer < 0.24 } else { quer <= 0.02 };
                let aus = if rechts { platz + quer } else { quer - platz };
                let stoss = aus * 1.6 / (vor + 0.45);
                if stoss.abs() > soll.abs() {
                    soll = stoss
                }
            });
        });
        let weg = weg * folge;
        // Bushes and trunks one sees from afar, and takes the nearer side.
        let mut klotz = true;
        if m.fuhre != Fuhre::Ochse && m.stau() < 15 {
            let (um, nahe) = self.land.umrunden(m.ort, z, [x, y], d);
            klotz = nahe;
            if um.abs() > soll.abs() {
                soll = um
            }
        }
        let nah_ist = Nah { wer: dicht, was: klotz };
        // Turning back, one walks round one's own ox and wagon as well.
        if m.fuhre == Fuhre::Ochse {
            let quer = |o: Ort| (o[1] - m.ort[1]) * x - (o[0] - m.ort[0]) * y;
            let rechts = quer(zug(m)[0]) <= 0.02;
            for (o, r) in umriss(m).skip(1) {
                let (vor, quer, platz) = ((o[0] - m.ort[0]) * x + (o[1] - m.ort[1]) * y, quer(o), 0.36 + r);
                if vor > 0. && vor < 1.6 + platz && quer.abs() < platz {
                    let stoss = if rechts { platz + quer } else { quer - platz } * 1.6 / (vor + 0.45);
                    if stoss.abs() > soll.abs() {
                        soll = stoss
                    }
                }
            }
        }
        if ende {
            soll *= ((d - 0.18) / 0.6).clamp(0., 1.)
        }
        m.ausweichen(soll, dt);
        // Out of somebody's way, but not into a fence or a trestle.
        let geht = |o: Ort| self.karte.tritt(m.ort, o);
        // In a crowd, look beyond the nearest body for a gap.
        if (6..45).contains(&m.stau()) && eng {
            // Whoever has found a way through keeps to it, but not for ever.
            let treu = 0.9 * (1. - m.stau() as f32 / 40.).max(0.1);
            // The probe reaches 0.5 m and only needs clearance up to 0.76 m.
            let mut nahbei = Vec::new();
            self.umstehende(|n| {
                if nah(m.ort, n.ort, reich(n)) && !vorbei(m, n) {
                    // A wide thing counts as nearer by as much.
                    nahbei.extend(umriss(n).map(|(o, r)| (o, r - 0.36)));
                }
            });
            let mut bester = (-f32::INFINITY, m.ort);
            for k in 0..16 {
                let (s, c) = (k as f32 * std::f32::consts::TAU / 16.).sin_cos();
                let (a, b) = (x * c - y * s, y * c + x * s);
                let schritt = [m.ort[0] + a * weg, m.ort[1] + b * weg];
                if !geht(schritt) && self.karte.frei(m.ort) {
                    continue;
                }
                let mut luft = 0.76f32;
                let probe = [m.ort[0] + a * 0.5, m.ort[1] + b * 0.5];
                for &(ort, r) in &nahbei {
                    luft = luft.min(abstand(probe, ort) - r.max(0.));
                }
                let wert = c + 0.35 * s + 4. * luft + treu * (a * m.blick.sin() + b * m.blick.cos());
                if wert > bester.0 {
                    bester = (wert, schritt)
                }
            }
            return (bester.1, nah_ist);
        }
        let q = m.weicht();
        // Nobody gives way in a throng from both sides: in the end one squeezes straight through, or it stands till morning.
        let gerade = [m.ort[0] + x * weg, m.ort[1] + y * weg];
        if m.stau() > DURCH && m.fuhre == Fuhre::Hand && (self.karte.frei(gerade) || !self.karte.frei(m.ort)) {
            return (gerade, nah_ist);
        }
        if q == 0. && !eng {
            return (gerade, nah_ist);
        }
        let l = weg / (1. + q * q).sqrt();
        let mut p = [m.ort[0] + (x - y * q) * l, m.ort[1] + (y + x * q) * l];
        if eng {
            self.umstehende(|n| {
                if !nah(p, n.ort, reich(n)) || vorbei(m, n) {
                    return;
                }
                for (o, r) in umriss(n) {
                    let r = ((breit + r) * 0.86).min(if ende { abstand(o, z).max(0.42) } else { 1.4 });
                    let l = abstand(p, o);
                    if l < r && l > 0.001 {
                        let schub = (r - l).min(weg * 1.2);
                        p[0] += (p[0] - o[0]) * schub / l;
                        p[1] += (p[1] - o[1]) * schub / l;
                    }
                }
            });
        }
        // Nobody is shoved along faster than he walks.
        let l = abstand(m.ort, p);
        if l > weg * 1.15 {
            let k = weg * 1.15 / l;
            p = [m.ort[0] + (p[0] - m.ort[0]) * k, m.ort[1] + (p[1] - m.ort[1]) * k];
        }
        if !geht(p) && geht(gerade) {
            p = gerade
        }
        if eng {
            p = self.schulter(m, p, ende.then_some(z));
        }
        // Pushed towards a wall or the boards one stands rather than going through, and before a fence in any case: the way is looked for again soon.
        if !geht(p) && self.karte.frei(m.ort) && (geht(gerade) || !self.karte.am_zaun(m.ort, m.ort) && self.karte.am_zaun(m.ort, p) && self.karte.am_zaun(m.ort, gerade)) {
            (m.ort, nah_ist)
        } else {
            (p, nah_ist)
        }
    }
}

/// With somebody else beside the basket and little room round it, one took one's cabbage off the ground from five metres away.
#[test]
fn vom_boden_hebt_man_auf_was_vor_den_fuessen_liegt() {
    let mut w = Welt::neu(1);
    let v: Vec<usize> = (0..w.leute.len()).filter(|&i| w.leute[i].id != 0).take(2).collect();
    let hof = w.bauten[0].clone();
    let o =
        (0..1600).map(|i| hof.welt([(i % 40) as f32 * 0.6 - 12., (i / 40) as f32 * 0.6 - 12.])).find(|&o| w.daneben(w.leute[v[1]].id, o).is_some_and(|q| !nah(q, o, 3.))).unwrap();
    w.dinge.push(crate::Ding { id: 900_000, ort: o, dreh: 0., ware: Ware::Kohl, menge: 1, seit: 0., holz: 0, hoch: 0., verplant: 0 });
    (w.leute[v[0]].ort, w.leute[v[0]].drin) = (o, None);
    w.leute[v[0]].neuer_plan([Tun::Tu(Stehen, 9., Wirkung::Nichts)].into());
    let mut p: VecDeque<Tun> = [Tun::Geh(o), Tun::Tu(Heben, 1.2, Wirkung::Nimm(Stelle::Ding(900_000), Ware::Kohl, 1))].into();
    w.reserviere(&w.leute[v[1]], &mut p);
    let hebt = p.iter().any(|t| matches!(t, Tun::Tu(Heben, ..)));
    assert!(!hebt || matches!(p[0], Tun::Geh(z) if abstand(z, o) < 2.9), "{p:?}");
}
/// The husband is on his way home, before the door there is no second place: she waited for it wherever she was, all night.
#[test]
fn nach_hause_geht_man_auch_zu_zweit() {
    let mut w = Welt::neu(1);
    let v: Vec<usize> = (0..w.leute.len()).filter(|&i| w.leute[i].id != 0).take(2).collect();
    let o = (0..64).flat_map(|x| (0..64).map(move |y| [x as f32 * 4. - 126., y as f32 * 4. - 126.])).find(|&o| w.daneben(w.leute[v[1]].id, o).is_none()).unwrap();
    let heim: VecDeque<Tun> = [Tun::Geh(o), Tun::Tu(Stehen, 0.4, Wirkung::Rein(1))].into();
    w.leute[v[0]].neuer_plan(heim.clone());
    let mut p = heim;
    w.leute[v[1]].drin = None;
    w.leute[v[1]].plan_abbrechen();
    w.reserviere(&w.leute[v[1]], &mut p);
    assert!(p.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Rein(1)))), "{p:?}");
}

/// One place is left before the store. He has waited there for an hour, and whoever came along last took it.
#[test]
fn vor_dem_lager_gibt_es_eine_schlange() {
    let mut w = Welt::neu(1);
    let b = w.bauten.iter().find(|b| b.art == crate::Art::Lager).unwrap().clone();
    let v: Vec<usize> = (0..w.leute.len()).filter(|&i| w.leute[i].id != 0).collect();
    let vorn = b.mass()[1] / 2.;
    let last = [Tun::Geh(b.tuer()), Tun::Tu(Ablegen, 1.2, Wirkung::Gib(Stelle::Bau(b.id), Ware::Brot, 1))];
    for &i in &v {
        w.leute[i].drin = Some(1);
    }
    // All but one are taken.
    for (k, x) in RAMPE.into_iter().skip(1).enumerate() {
        (w.leute[v[k]].ort, w.leute[v[k]].drin) = (b.welt([x, vorn + 1.2]), None);
        w.leute[v[k]].neuer_plan([Tun::Tu(Ablegen, 9., Wirkung::Nichts)].into());
    }
    let [alt, neu] = [v[6], v[7]];
    for (i, weit) in [(alt, 4.5), (neu, 7.)] {
        (w.leute[i].ort, w.leute[i].drin) = (b.welt([0., vorn + weit]), None);
        w.leute[i].neuer_plan(last.clone().into());
    }
    w.leute[alt].vorziehen(Tun::Tu(Stehen, 1., Wirkung::Nichts));
    let wartet = |m: &Mensch| matches!(m.plan().front(), Some(Tun::Tu(Stehen, ..)));
    let mut m = w.leute[neu].clone();
    w.an_die_rampe(&mut m);
    assert!(wartet(&m), "{:?}", m.plan());
    let mut m = w.leute[alt].clone();
    m.schritt_erledigt();
    w.an_die_rampe(&mut m);
    assert!(!wartet(&m), "{:?}", m.plan());
}

/// A neighbour stands right opposite one half of the store: there one comes in from the side.
#[test]
fn vor_dem_lager_gilt_auch_der_platz_im_winkel() {
    let mut w = Welt::neu(1);
    let b = w.bauten.iter().find(|b| b.art == crate::Art::Lager).unwrap().clone();
    let v: Vec<usize> = (0..w.leute.len()).filter(|&i| w.leute[i].id != 0).collect();
    let vorn = b.mass()[1] / 2.;
    for k in 0..20 {
        let f = w.land.feld(b.welt([-0.3 - 0.2 * k as f32, vorn + 3.2])).unwrap();
        w.karte.kosten[f] = 0;
    }
    for &i in &v {
        w.leute[i].drin = Some(1);
    }
    for (k, x) in RAMPE.into_iter().filter(|x| *x > 0.).enumerate() {
        (w.leute[v[k]].ort, w.leute[v[k]].drin) = (b.welt([x, vorn + 1.2]), None);
        w.leute[v[k]].neuer_plan([Tun::Tu(Ablegen, 9., Wirkung::Nichts)].into());
    }
    let mut m = w.leute[v[7]].clone();
    (m.ort, m.drin) = (b.welt([1., vorn + 5.]), None);
    m.neuer_plan([Tun::Geh(b.tuer()), Tun::Tu(Ablegen, 1.2, Wirkung::Gib(Stelle::Bau(b.id), Ware::Brot, 1))].into());
    w.an_die_rampe(&mut m);
    assert!(matches!(m.plan()[0], Tun::Geh(z) if w.karte.frei(z)) && m.plan().len() == 2, "{:?}", m.plan());
}

/// A trader sleeps at the inn, his ox and wagon stand across the way. The map knew them too short and with a gap at the shaft: one way ended
/// at the ox's nose, where he turned back and forth all night, and a handcart was led in between the two.
#[test]
fn durch_ein_abgestelltes_gespann_fuehrt_kein_weg() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    let orte = (0..6000).map(|i| (22. + (i as f32).sqrt(), i as f32 * 2.399)).map(|(r, v)| [r * v.sin(), r * v.cos()]);
    let o = orte.into_iter().find(|&[x, y]| (-7..=7).all(|k| (-7..=7).all(|q| w.karte.gut([x + q as f32, y + k as f32])))).unwrap();
    let mut offen = vec![];
    for k in 0..24 {
        let (s, c) = (k as f32 * std::f32::consts::TAU / 24. + 0.1).sin_cos();
        w.gestelle = abgestellt([o, [o[0] - 2.2 * s, o[1] - 2.2 * c]]).into();
        w.hof_geaendert();
        w.karte_pruefen();
        // Straight across, from the nose to the tail.
        for vor in (-22..=8).map(|v| v as f32 * 0.2) {
            let platz = |quer: f32| [o[0] + vor * s + quer * c, o[1] + vor * c - quer * s];
            if w.karte.sieht(platz(-2.5), platz(2.5)) {
                offen.push((k, vor));
            }
        }
    }
    assert!(offen.is_empty(), "{} von 744: {offen:.1?}", offen.len());
}

#[test]
fn fuhrmann_bleibt_beim_wenden_neben_dem_wagen() {
    let mut w = Welt::probeland(4, None);
    for a in 0..12 {
        let (s, c) = (a as f32 * std::f32::consts::TAU / 12.).sin_cos();
        let m = &mut w.leute[0];
        let achse = [-24., 45.];
        let ochse = [achse[0] + s * DEICHSEL, achse[1] + c * DEICHSEL];
        m.ort = [achse[0] + c * 0.9 - s * 0.35, achse[1] - s * 0.9 - c * 0.35];
        m.fuhre = Fuhre::Ochse;
        m.drin = None;
        m.zug = Some([ochse, achse]);
        let weg = m.ort;
        w.zuege_ziehen(crate::SCHRITT);
        let m = &w.leute[0];
        assert_eq!(m.ort, weg);
        let fuss = w.neben_dem_wagen(m, m.ort);
        assert!(am_zug(zug(m), fuss)[1].1 > 0.24);
        assert!(abstand(w.neben_dem_wagen(m, fuss), fuss) < 0.001);
        let deichsel = [achse[0] + s * 0.8, achse[1] + c * 0.8];
        let an_der_seite = w.neben_dem_wagen(m, deichsel);
        assert!(abstand(an_der_seite, deichsel) > 1.1);
        assert!(am_zug(zug(m), an_der_seite).iter().all(|x| x.1 > 0.23));
    }
}
