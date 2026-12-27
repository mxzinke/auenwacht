//! Life on the wall and before it: the round on the boards, the siege, the mending.
use crate::bauen::{Art::*, Bau};
use crate::kampf::{Bande, LOSLASSEN};
use crate::leute::{Haltung, Mensch, Rolle, Tun, Wirkung};
use crate::ring::{GANG_Z, TORFLUCHT, Wehr};
use crate::{Ort, Welt, abstand};
use std::collections::VecDeque;

type Plan = VecDeque<Tun>;
/// So few do not even try a gate that is shut.
pub(crate) const KLEIN: u16 = 3;
/// How far an arrow carries from up there.
const SCHUSSWEITE: f32 = 24.;

fn tu(h: Haltung, t: f32) -> Tun {
    Tun::Tu(h, t, Wirkung::Nichts)
}
/// What is left of raids and of thieves behind a closed ring of wood, of stone, and with a walk.
pub const SCHRECKT: [[f32; 3]; 2] = [[0.6, 0.45, 0.35], [0.3, 0.15, 0.1]];
impl Welt {
    /// How much a closed ring puts off those who come in the dark, by its stage.
    pub fn schutz(&self, dieb: bool) -> f32 {
        if self.ring.zu { SCHRECKT[dieb as usize][self.wehrstufe().min(2) as usize] } else { 1. }
    }
    /// Which of the guards this is. Whoever is planning is not in the list while he does, so the others are counted.
    fn wachnummer(&self, m: &Mensch) -> usize {
        self.leute.iter().filter(|x| x.id < m.id && self.ist_wache(x)).count()
    }
    fn draussen(&self) -> impl Iterator<Item = &Mensch> {
        let stoert = |b: u32| self.banden.iter().any(|x| x.id == b && x.stuermt());
        self.leute.iter().filter(move |m| m.tot.is_none() && matches!(m.rolle, Rolle::Raeuber(b) if stoert(b)))
    }
    /// Robbers before the wall: bows go up, spears wait behind the gate.
    pub(crate) fn wehren(&self, m: &Mensch, p: &mut Plan) -> bool {
        // Whoever has come over the wall is the business of the two spears next to him; the others stay at their post.
        let drin: Vec<Ort> = self.draussen().filter(|f| self.drinnen(f.ort)).map(|f| f.ort).collect();
        if let Some(&o) = drin.iter().min_by(|a, b| abstand(**a, m.ort).total_cmp(&abstand(**b, m.ort))) {
            let d = abstand(o, m.ort);
            let naeher = self
                .leute
                .iter()
                .filter(|x| x.id != m.id && x.hoch <= 0. && x.gegner.is_none() && self.ist_wache(x) && (!self.schuetze(x) || self.schuetze(m)) && abstand(x.ort, o) < d)
                .count();
            if d < 7. || !self.schuetze(m) && naeher < 2 * drin.len() {
                return false;
            }
        }
        let Some(f) = self.draussen().map(|f| f.ort).filter(|&f| !self.drinnen(f)).min_by(|a, b| abstand(*a, m.ort).total_cmp(&abstand(*b, m.ort))) else { return false };
        // They are still in the wood; whoever is far from the wall may start already.
        let ziele: Vec<_> = self.banden.iter().filter(|b| b.stuermt()).filter_map(|b| b.tor.or(b.ziel)).filter_map(|t| self.bau(t)).filter(|t| t.haelt()).collect();
        // Two bands at two gates: half of the guards for each.
        let tor = ziele
            .get(self.wachnummer(m) / 2 % ziele.len().max(1))
            .copied()
            .or_else(|| self.bauten.iter().filter(|b| b.art == Tor && b.haelt()).min_by(|a, b| abstand(a.ort, f).total_cmp(&abstand(b.ort, f))));
        let Some(tor) = tor else { return false };
        if self.schuetze(m) {
            // The ladder that leads soonest to where one can hit them, even if another is nearer.
            let vorn = tor.welt([0., self.aussen(tor) * 2.8]);
            let dauer = |a: &&crate::ring::Aufgang| {
                let oben = self.schusspunkt(a.mauer, a.oben, &[vorn], &[]).map_or(200. + abstand(a.fuss, tor.ort), |x| x.0);
                // Rather another ladder than a queue at the foot of this one.
                oben + abstand(m.ort, a.fuss) * 0.8 + if self.frei_fuer(m.id, a.fuss) { 0. } else { 8. }
            };
            let auf = self.ring.aufgaenge.iter().map(|a| (dauer(&a), a)).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1);
            if let Some(a) = auf {
                if abstand(m.ort, a.fuss) > 0.05 {
                    p.push_back(Tun::Renn(if self.frei_fuer(m.id, a.fuss) { a.fuss } else { [a.fuss[0], a.fuss[1] + 0.9] }));
                }
                if self.frei_fuer(m.id, a.fuss) {
                    p.push_back(Tun::Schau(a.oben));
                    p.push_back(Tun::Steig(a.oben, true));
                    p.push_back(Tun::Gang(self.vom_gelaender(a)));
                } else {
                    p.push_back(tu(Haltung::Stehen, 0.8));
                }
                return true;
            }
        }
        let k = self.wachnummer(m);
        let innen = -self.aussen(tor);
        // Never at the foot of the ladder: the bows have to get past.
        let platz = |k: usize| tor.welt([-2.6 + (k % 5) as f32 * 1.3, innen * (4.4 + (k / 5) as f32 * 1.1)]);
        let frei = |k: &usize| self.karte.gut(platz(*k)) && self.ring.aufgaenge.iter().all(|a| abstand(a.fuss, platz(*k)) > 1.7);
        let ort = platz((0..20).filter(frei).nth(k).unwrap_or(k));
        if abstand(m.ort, ort) > 1.2 {
            p.push_back(Tun::Renn(ort));
        }
        p.push_back(Tun::Schau(tor.ort));
        p.push_back(tu(Haltung::Stehen, 1.2));
        true
    }
    /// Bows walk the boards, spears stand at the gate and go round the houses in turn.
    pub(crate) fn streife(&mut self, m: &Mensch, p: &mut Plan) -> bool {
        let h = self.stunde();
        let nachts = !(5.5..19.5).contains(&h);
        if !self.ring.gibt_es || !nachts && !(14. ..17.).contains(&h) {
            return false;
        }
        let nr = self.wachnummer(m);
        if self.schuetze(m) && !self.ring.aufgaenge.is_empty() {
            let n = self.ring.aufgaenge.len();
            let a = &self.ring.aufgaenge[(nr / 2 + self.tag() as usize) % n];
            if self.gangweite(a.mauer).len() > 2 {
                p.push_back(Tun::Geh(a.fuss));
                p.push_back(Tun::Schau(a.oben));
                p.push_back(Tun::Steig(a.oben, true));
                p.push_back(Tun::Gang(self.vom_gelaender(a)));
                return true;
            }
        }
        if !self.ring.zu || self.schuetze(m) || nr / 2 % 2 == 1 || self.zufall.zahl() < 0.25 {
            return false;
        }
        let tore: Vec<_> = self.bauten.iter().filter(|b| b.art == Tor && b.haelt()).collect();
        let Some(t) = tore.get((nr / 2 + self.tag() as usize) % tore.len().max(1)) else { return false };
        let s = if nr % 4 == 0 { 1. } else { -1. };
        // Between the way and the bench, with an eye on whoever comes in.
        let aussen = self.aussen(t);
        let ort = t.welt([s * 1.75, -2.4 * aussen]);
        if abstand(m.ort, ort) > 0.8 {
            p.push_back(Tun::Geh(ort));
        }
        p.push_back(Tun::Schau(t.welt([s * -0.9, 1.5 * aussen])));
        p.push_back(tu(Haltung::Stehen, 24.));
        true
    }
    /// The best place up there to hit one of these from, starting on this piece: how dear it is, the piece, the spot.
    fn schusspunkt(&self, hier: u32, von: Ort, feinde: &[Ort], besetzt: &[Ort]) -> Option<(f32, u32, Ort)> {
        let nah = |o: Ort| feinde.iter().map(|&f| abstand(f, o)).fold(f32::MAX, f32::min);
        let mut wahl: Vec<(f32, u32, Ort)> = vec![];
        for b in self.gangweite(hier).into_iter().filter_map(|(i, _)| self.bau(i)).filter(|b| nah(b.ort) < SCHUSSWEITE + 3.) {
            // In the room over a gate nobody sees the archer, so that comes last. From there one hits whoever is right below.
            let (stellen, dazu): (&[f32], f32) = if b.art == Mauer { (&[-1.5, 0., 1.5], 0.) } else { (&[-0.8, 0.8], 14.) };
            for &x in stellen {
                let o = b.welt([x, GANG_Z]);
                if !besetzt.iter().any(|z| abstand(*z, o) < 1.) {
                    wahl.push((nah(o) + 0.4 * abstand(o, von) + dazu, b.id, o));
                }
            }
        }
        wahl.sort_by(|a, b| a.0.total_cmp(&b.0));
        wahl.into_iter().find(|w| feinde.iter().any(|&f| (1.2..SCHUSSWEITE - 2.).contains(&abstand(w.2, f)) && self.sicht_von(w.2, f, true)))
    }
    /// What somebody does who stands on the wall.
    pub(crate) fn oben_plan(&mut self, m: &mut Mensch, p: &mut Plan) {
        let hinab = |w: &Welt, p: &mut Plan| match w.hinab(m.ort).filter(|_| m.hoch >= 1.) {
            Some(v) => p.extend(v),
            None => p.push_back(Tun::Steig(w.innenfuss(m.ort), false)),
        };
        if matches!(m.rolle, Rolle::Raeuber(_)) {
            p.push_back(Tun::Steig(self.innenfuss(m.ort), false));
            return;
        }
        let h = self.stunde();
        let dienst = !(5.5..19.5).contains(&h) || (14. ..17.).contains(&h);
        if !self.ist_wache(m) || m.posten.is_some() || m.ziel.is_some() || !dienst && !self.alarm() || m.hoch < 1. {
            return hinab(self, p);
        }
        let Some(hier) = self.unter_fuss(m.ort) else { return hinab(self, p) };
        if self.alarm() {
            let sieht = |x: &&Mensch| (1.2..SCHUSSWEITE).contains(&abstand(x.ort, m.ort)) && self.sicht_von(m.ort, x.ort, true);
            let nah = |a: &&Mensch, b: &&Mensch| abstand(a.ort, m.ort).total_cmp(&abstand(b.ort, m.ort));
            if let Some((id, ort)) = self.draussen().filter(sieht).min_by(nah).map(|x| (x.id, x.ort)) {
                p.push_back(Tun::Schau(ort));
                p.push_back(Tun::Tu(Haltung::Schuss, LOSLASSEN, Wirkung::Pfeil(id)));
                p.push_back(tu(Haltung::Schuss, 0.85));
                let pause = self.zufall.zwischen(0.4, 1.4);
                p.push_back(tu(Haltung::Stehen, pause));
                return;
            }
            if let Some(f) = self.draussen().min_by(nah).map(|x| x.ort) {
                // Not two on one spot: the second takes the place beside it.
                let besetzt: Vec<Ort> = self
                    .leute
                    .iter()
                    .filter(|x| x.id != 0 && x.id != m.id && x.hoch > 0.)
                    .flat_map(|x| x.plan.iter().filter_map(|t| if let Tun::Gang(z) = t { Some(*z) } else { None }).last().into_iter().chain([x.ort]))
                    .collect();
                // As long as they are on their way, the place before the gate counts.
                let mut feinde: Vec<Ort> = self.draussen().map(|x| x.ort).collect();
                if feinde.iter().all(|&o| abstand(o, m.ort) > SCHUSSWEITE)
                    && let Some(t) = self.banden.iter().filter(|b| b.stuermt()).find_map(|b| b.tor.or(b.ziel)).and_then(|t| self.bau(t)).filter(|t| t.haelt())
                {
                    feinde = vec![t.welt([0., self.aussen(t) * 2.8])];
                }
                let Some(ziel) = self.schusspunkt(hier, m.ort, &feinde, &besetzt) else {
                    // Not from this stretch of the wall. Down, if there is a better one.
                    if self.ring.aufgaenge.iter().any(|a| self.schusspunkt(a.mauer, a.oben, &feinde, &besetzt).is_some()) {
                        return hinab(self, p);
                    }
                    p.push_back(Tun::Schau(f));
                    p.push_back(tu(Haltung::Stehen, 1.));
                    return;
                };
                if let Some((_, id, ort)) = Some(ziel).filter(|s| abstand(s.2, m.ort) > 0.6) {
                    p.extend(self.gang(hier, id).unwrap_or_default().into_iter().map(Tun::Gang));
                    p.push_back(Tun::Gang(ort));
                }
                p.push_back(Tun::Schau(f));
                p.push_back(tu(Haltung::Stehen, 1.));
                return;
            }
        }
        // On along the wall, the way he was going, then a look over the points.
        let (s, c) = m.blick.sin_cos();
        let mut wahl: Vec<(f32, u32)> = vec![];
        for (id, n) in self.gangweite(hier).into_iter().filter(|x| (3..=7).contains(&x.1)) {
            let b = self.bau(id).unwrap();
            if b.art != Mauer {
                continue;
            }
            let vor = ((b.ort[0] - m.ort[0]) * s + (b.ort[1] - m.ort[1]) * c) / abstand(b.ort, m.ort).max(0.1);
            wahl.push((vor * 3. + n as f32 * 0.3, id));
        }
        for x in &mut wahl {
            x.0 += self.zufall.zahl();
        }
        let Some((_, id)) = wahl.into_iter().max_by(|a, b| a.0.total_cmp(&b.0)) else {
            // A short stretch: to its other end.
            let ende = self.gangweite(hier).into_iter().filter(|x| self.bau(x.0).is_some_and(|b| b.art == Mauer)).max_by_key(|x| x.1).filter(|x| x.0 != hier);
            if let Some((id, _)) = ende {
                p.extend(self.gang(hier, id).unwrap_or_default().into_iter().map(Tun::Gang));
                p.push_back(Tun::Gang(self.bau(id).unwrap().welt([0., GANG_Z])));
            }
            p.push_back(tu(Haltung::Stehen, 9.));
            return;
        };
        let x = self.zufall.zwischen(-1.4, 1.4);
        let b = self.bau(id).unwrap();
        let (ort, aus) = (b.welt([x, GANG_Z]), b.welt([x, 9.]));
        p.extend(self.gang(hier, id).unwrap_or_default().into_iter().map(Tun::Gang));
        p.push_back(Tun::Gang(ort));
        p.push_back(Tun::Schau(aus));
        let lang = self.zufall.zwischen(4., 11.);
        p.push_back(tu(Haltung::Stehen, lang));
    }
    /// The foot of the wall on our side, right below.
    pub(crate) fn innenfuss(&self, ort: Ort) -> Ort {
        if let Some((fuss, _)) = self.festleiter(ort) {
            return fuss;
        }
        // Where the wall is gone it is straight down, not across the fields to the next piece.
        let nah =
            self.bauten.iter().filter(|b| b.wehr.is_some() && b.art != Eckturm && abstand(b.ort, ort) < 6.).min_by(|a, b| abstand(a.ort, ort).total_cmp(&abstand(b.ort, ort)));
        let fuss = nah.map(|b| {
            let (s, c) = b.dreh.sin_cos();
            let x = ((ort[0] - b.ort[0]) * c - (ort[1] - b.ort[1]) * s).clamp(-1.8, 1.8);
            b.welt([x, -2.2])
        });
        let ziel = fuss.unwrap_or(ort);
        let frei = if self.karte.frei(ziel) { ziel } else { self.karte.nah(ziel).map_or(ziel, crate::Land::ort) };
        // No ladder leads that far aside.
        if abstand(frei, ort) < 3.4 { frei } else { ort }
    }
    /// The boards are gone, or somebody falls: back on the ground at once.
    pub(crate) fn absprung(&self, m: &mut Mensch) {
        m.hoch = 0.;
        m.ort = self.innenfuss(m.ort);
        m.pfad.clear();
    }

    // Before the wall

    /// The side of a gate on which nobody is at home: +1 or -1.
    pub(crate) fn aussen(&self, b: &crate::Bau) -> f32 {
        if self.drinnen(b.welt([0., 3.])) { -1. } else { 1. }
    }
    /// The gate they pick: the nearest one they get to.
    pub(crate) fn zieltor(&self, von: Ort, b: &Bande) -> Option<u32> {
        if let Some(t) = b.tor.filter(|&t| self.bau(t).is_some_and(|t| t.haelt())) {
            return Some(t);
        }
        let hin = self.raeuberkarte()?.von_hier(von);
        // Not where the others are already.
        let besetzt: Vec<u32> = self.banden.iter().filter(|x| b.zweite && x.id < b.id && x.stuermt()).filter_map(|x| x.tor.or(x.ziel)).collect();
        let geht = |t: &&crate::Bau| t.haelt() && !besetzt.contains(&t.id) && self.karte.nah(t.welt([0., self.aussen(t) * 3.])).is_some_and(|f| hin[f]);
        let nah = |x: &&crate::Bau, y: &&crate::Bau| abstand(x.ort, b.start).total_cmp(&abstand(y.ort, b.start));
        // With one gate only, the ladder goes to the nearest piece of wall that leads somewhere.
        let mauer = || self.bauten.iter().filter(|t| b.zweite && t.art == Mauer && self.drinnen(t.welt([0., -2.2 * self.aussen(t)]))).filter(geht).min_by(nah);
        self.bauten.iter().filter(|t| t.art == Tor).filter(geht).min_by(nah).or_else(mauer).map(|t| t.id)
    }
    /// Four swing a trunk, one sets a ladder, the others take the axe to the posts.
    pub(crate) fn belagern(&mut self, m: &Mensch, b: &Bande, p: &mut Plan) -> bool {
        // There is one trunk in the wood. Whoever comes second has only a ladder.
        let zweite = b.zweite || self.banden.iter().any(|x| x.id < b.id && x.stuermt() && x.tor.is_some_and(|t| self.bau(t).is_some_and(|t| t.haelt())));
        let Some(id) = self.zieltor(m.ort, b) else { return false };
        if let Some(x) = self.banden.iter_mut().find(|x| x.id == b.id) {
            (x.tor, x.zweite) = (Some(id), zweite);
        }
        let mut alle: Vec<u32> = self.leute.iter().filter(|x| x.rolle == m.rolle && x.tot.is_none() && x.hoch <= 0. && !self.drinnen(x.ort)).map(|x| x.id).collect();
        alle.push(m.id);
        alle.sort_unstable();
        alle.dedup();
        let k = alle.iter().position(|&i| i == m.id).unwrap_or(0) + if zweite { 4 } else { 0 };
        let tor = self.bau(id).unwrap().clone();
        let s = self.aussen(&tor);
        if k < 4 {
            let ort = tor.welt(rammplatz(&tor, k, s));
            if abstand(m.ort, ort) > 0.12 {
                p.push_back(Tun::Geh(ort));
            }
            p.push_back(Tun::Schau([ort[0] + tor.ort[0] - tor.welt([0., s])[0], ort[1] + tor.ort[1] - tor.welt([0., s])[1]]));
            let da = alle
                .iter()
                .take(4)
                .enumerate()
                .filter(|&(i, &x)| {
                    x == m.id && abstand(m.ort, ort) < 0.2 || self.leute.iter().any(|l| l.id == x && l.gegner.is_none() && abstand(l.ort, tor.welt(rammplatz(&tor, i, s))) < 0.25)
                })
                .count();
            // Two can lift it, so nobody waits for the slowest.
            if da >= 2 && da + 1 >= alle.len().min(4) {
                p.push_back(Tun::Tu(Haltung::Ramme, 6., Wirkung::Ramme(id)));
            } else {
                p.push_back(tu(Haltung::Stehen, 0.7));
            }
            return true;
        }
        let nachbarn: Vec<u32> = self.gangweite_roh(id);
        let seite = |i: usize| nachbarn.iter().filter_map(|&n| self.bau(n)).filter(|b| b.art == Mauer && b.haelt()).nth(i).cloned();
        if k == 4 {
            // One is quick on a ladder and hopes that nobody looks up.
            if let Some(w) = b.leiter.and_then(|l| self.bau(l)).filter(|w| w.haelt()).cloned().or_else(|| {
                // Over there it has to go on: not into a corner behind somebody's fence.
                let gut: Vec<_> =
                    nachbarn.iter().filter_map(|&n| self.bau(n)).filter(|b| b.art == Mauer && b.haelt() && self.drinnen(b.welt([0., -2.2 * self.aussen(b)]))).collect();
                gut.get(3).or(gut.last()).map(|b| (*b).clone())
            }) {
                let s = self.aussen(&w);
                let fuss = w.welt([0., s * 2.05]);
                p.push_back(Tun::Geh(fuss));
                p.push_back(Tun::Schau(w.ort));
                if b.leiter != Some(w.id) {
                    p.push_back(Tun::Tu(Haltung::Heben, 2.4, Wirkung::Leiter(w.id)));
                }
                p.push_back(Tun::Steig(w.welt([0., GANG_Z * 0.4]), true));
                p.push_back(Tun::Steig(w.welt([0., -2.2 * s]), false));
                return true;
            }
        }
        if let Some(w) = seite(k % 2).filter(|w| w.steht_als() == 0 && !w.wehr.as_ref().unwrap().bruch) {
            let s = self.aussen(&w);
            let x = -1.2 + (k / 2 % 3) as f32 * 1.2;
            p.push_back(Tun::Geh(w.welt([x, s * 1.35])));
            p.push_back(Tun::Schau(w.welt([x, 0.])));
            p.push_back(Tun::Tu(Haltung::Faellen, 5.7, Wirkung::Hauen(w.id)));
            return true;
        }
        // The rest shouts, which also counts.
        let ort = tor.welt([-3.6 + (k % 4) as f32 * 2.4, s * (7.2 + (k / 4) as f32)]);
        if abstand(m.ort, ort) > 1. {
            p.push_back(Tun::Geh(ort));
        }
        p.push_back(Tun::Schau(tor.ort));
        p.push_back(tu([Haltung::Stehen, Haltung::Rufen][(m.id as usize + self.tag() as usize) % 2], 2.2));
        true
    }
    /// Pieces beside a gate, nearest first, whatever stage they are in.
    fn gangweite_roh(&self, id: u32) -> Vec<u32> {
        let Some(t) = self.bau(id) else { return vec![] };
        let mut v: Vec<(f32, u32)> = self.bauten.iter().filter(|b| b.art == Mauer).map(|b| (abstand(b.ort, t.ort), b.id)).filter(|x| x.0 < 14.).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v.into_iter().map(|x| x.1).collect()
    }
    /// Too few, or nothing in their hands: a long look at the gate, and home.
    pub(crate) fn vor_verschlossenem_tor(&mut self, m: &Mensch, b: &Bande, p: &mut Plan) {
        let k = self.leute.iter().filter(|x| x.rolle == m.rolle && x.id != 0 && x.id < m.id).count();
        if let Some(t) = self.zieltor(m.ort, b).and_then(|t| self.bau(t)) {
            let s = self.aussen(t);
            let ort = t.welt([-1.4 + 1.5 * k as f32, s * if b.dieb { 2.6 } else { 5.4 + 0.5 * (k % 2) as f32 }]);
            let schau = t.ort;
            if abstand(m.ort, ort) > 1. {
                p.push_back(Tun::Geh(ort));
            }
            p.push_back(Tun::Schau(schau));
            if b.dieb {
                p.push_back(tu(Haltung::Suchen, 4.5));
            }
            p.push_back(tu(Haltung::Staunen, 2.5));
            p.push_back(tu(if k == 0 { Haltung::Zeigen } else { Haltung::Stehen }, 3.26));
        }
        p.push_back(Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Abzug));
    }
    /// Robbers know no gatekeeper: they go round, or not at all.
    pub(crate) fn raeuberweg(&self, m: &Mensch, z: Ort) -> Option<Vec<Ort>> {
        let Rolle::Raeuber(b) = m.rolle else { return None };
        // Straight in and out of a tent, or the shoulders would come through its cloth.
        if abstand(m.ort, z) < 2.5 && self.banden.iter().any(|x| x.id == b && (x.im_zelt(m.ort) || x.im_zelt(z))) {
            return Some(vec![m.ort, z]);
        }
        self.raeuberkarte()?.suche(m.ort, z)
    }

    // The morning after

    pub(crate) fn flicken(&self, m: &Mensch, p: &mut Plan) -> bool {
        if !self.ring.gibt_es || self.alarm() {
            return false;
        }
        for b in self.bauten.iter().filter(|b| b.fortschritt >= 1. && !b.abriss && b.wehr.as_ref().is_some_and(|w| w.schaden > 0.02)) {
            let dran = self.leute.iter().filter(|x| x.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Flicken(i)) if *i == b.id))).count();
            if let Some(w) = Self::flickt_mit(b).filter(|&w| b.lager[w] == 0) {
                if self.kommt(b.id, w) == 0
                    && let Some((s, ort, _)) = self.quelle(b.ort, w, 1, Some(b.id))
                {
                    self.hole(p, s, ort, w, 1);
                    self.bringe(p, b.id, w, 1);
                    return true;
                }
                continue;
            }
            if dran < 2 && self.baue(m, b, p, Wirkung::Flicken(b.id)) {
                return true;
            }
        }
        false
    }
    pub(crate) fn geflickt(&mut self, id: u32) {
        let Some(b) = self.bau_mut(id) else { return };
        let Some(w) = &mut b.wehr else { return };
        let zu = w.bruch && w.schaden < 0.6;
        if zu {
            w.bruch = false;
        }
        if w.schaden <= 0. {
            let lager = std::mem::take(&mut b.lager);
            for (w, n) in lager.paare() {
                self.verbrauche(w, n);
            }
        }
        if zu {
            self.hof_geaendert();
        }
    }
    /// Walls from before there were palisades are of stone, and their ends did not quite meet.
    pub(crate) fn alte_mauern(&mut self) {
        let mut da = false;
        for b in self.bauten.iter_mut().filter(|b| b.art.wehr() && b.wehr.is_none()) {
            let l = if b.art == Tor { 2.5 } else { 2. };
            b.stufe = 1;
            b.wehr = Some(Wehr { a: b.welt([-l, 0.]), b: b.welt([l, 0.]), ..Wehr::neu() });
            da = true;
        }
        if !da {
            return;
        }
        self.wehrziel = 1;
        let mut enden: Vec<(usize, bool, Ort)> = vec![];
        for (i, b) in self.bauten.iter().enumerate() {
            if let Some(w) = &b.wehr {
                enden.extend([(i, false, w.a), (i, true, w.b)]);
            }
        }
        for k in 0..enden.len() {
            let gruppe: Vec<usize> = (0..enden.len()).filter(|&j| abstand(enden[j].2, enden[k].2) < 1.3).collect();
            if gruppe.len() < 2 || gruppe[0] != k {
                continue;
            }
            // The gate keeps its place, the wall gives.
            let fest = gruppe.iter().find(|&&j| self.bauten[enden[j].0].art == Tor).map(|&j| enden[j].2);
            let n = gruppe.len() as f32;
            let m = fest.unwrap_or_else(|| gruppe.iter().fold([0.; 2], |s, &j| [s[0] + enden[j].2[0] / n, s[1] + enden[j].2[1] / n]));
            for j in gruppe {
                enden[j].2 = m;
                let (i, hinten, _) = enden[j];
                let b = &mut self.bauten[i];
                let w = b.wehr.as_mut().unwrap();
                if hinten {
                    w.b = m
                } else {
                    w.a = m
                }
                (b.ort, b.dreh) = ([(w.a[0] + w.b[0]) / 2., (w.a[1] + w.b[1]) / 2.], crate::ring::richtung(w.a, w.b));
            }
        }
    }
    /// Whether the trunk hangs at his left hand.
    pub fn rammseite(&self, m: &Mensch) -> bool {
        let Some(t) = self.ramme().and_then(|r| self.bau(r.0)) else { return false };
        (t.ort[0] - m.ort[0]) * m.blick.cos() - (t.ort[1] - m.ort[1]) * m.blick.sin() > 0.
    }
    /// Who has the trunk on his shoulder on the way to a gate, who the ladder, and who the ladder of the second lot.
    pub fn lasttraeger(&self) -> [Option<u32>; 3] {
        let draussen = |b: &Bande| {
            let mut alle: Vec<u32> =
                self.leute.iter().filter(|x| x.rolle == Rolle::Raeuber(b.id) && x.tot.is_none() && x.hoch <= 0. && !self.drinnen(x.ort)).map(|x| x.id).collect();
            alle.sort_unstable();
            alle
        };
        let dort = self.banden.iter().find(|b| b.zweite && b.stuermt() && b.leiter.is_none() && b.tor.is_some()).and_then(|b| draussen(b).first().copied());
        let [ramme, leiter] = self.rammtraeger(draussen);
        [ramme, leiter, dort]
    }
    fn rammtraeger(&self, draussen: impl Fn(&Bande) -> Vec<u32>) -> [Option<u32>; 2] {
        let Some((b, tor)) = self.banden.iter().filter(|b| b.lager.is_none() && !b.dieb && !b.flieht && !b.zweite).find_map(|b| Some((b, self.bau(b.tor?)?))) else {
            return [None; 2];
        };
        let alle = draussen(b);
        if !tor.haelt() || self.leute.iter().any(|m| m.haltung == Haltung::Ramme) {
            return [None, alle.get(4).copied().filter(|_| b.leiter.is_none())];
        }
        // At the gate it lies down while they sort themselves out, it does not jump back onto a shoulder.
        let weg = |&i: &u32| self.leute.iter().any(|x| x.id == i && abstand(x.ort, tor.ort) > 3.7);
        // Fallen back for a breath: the trunk lies where it was.
        [alle.first().copied().filter(|i| !b.gesammelt && weg(i)), alle.get(4).copied().filter(|_| b.leiter.is_none())]
    }
    /// Somebody at the ram, and where its head swings: for picture and sound.
    pub fn ramme(&self) -> Option<(u32, usize)> {
        let t = self.banden.iter().find_map(|b| b.tor.filter(|_| b.lager.is_none() && !b.zweite))?;
        let n = self.leute.iter().filter(|m| m.haltung == Haltung::Ramme).count();
        Some((t, n))
    }
}
/// The middle of the trunk between two blows, before the outer face of this gate.
pub fn rammmitte(tor: &Bau) -> f32 {
    2.67 + TORFLUCHT[(tor.steht_als() > 0) as usize][0]
}
/// Two on each side of the trunk, in the frame of the gate.
pub fn rammplatz(tor: &Bau, k: usize, aussen: f32) -> Ort {
    [[-0.52, 0.52, -0.52, 0.52][k % 4], aussen * (rammmitte(tor) + [-0.65, -0.65, 0.75, 0.75][k % 4])]
}
