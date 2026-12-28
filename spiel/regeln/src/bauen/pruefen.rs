//! Where a house may stand.
use super::Art::*;
use super::{ANBAUTEN, Art, Bau, Nein, STEGE};
use crate::land::Land;
use crate::{Ort, Welt, abstand};

impl Welt {
    /// Does any path lead there? The map only knows ground that hangs together.
    pub(crate) fn erreichbar(&self, b: &Bau) -> bool {
        self.karte.nah(b.tuer()).is_some()
    }
    /// Checks a place. For what leans on a house, the house comes back.
    pub fn pruefe(&self, art: Art, ort: Ort, dreh: f32) -> Result<Option<u32>, Nein> {
        if !self.erlaubt(art) {
            return Err(Nein::Gesperrt);
        }
        self.grund_passt(art, ort, dreh)
    }
    /// The ground alone, whether somebody knows how to build it yet or not.
    pub(crate) fn grund_passt(&self, art: Art, ort: Ort, dreh: f32) -> Result<Option<u32>, Nein> {
        self.grund_passt_mit(art, ort, dreh, None)
    }
    /// The same, as if one more house already stood there.
    fn grund_passt_mit(&self, art: Art, ort: Ort, dreh: f32, dazu: Option<&Bau>) -> Result<Option<u32>, Nein> {
        let plan = art.plan();
        let probe = Bau { ort, dreh, ..self.leer(art) };
        let (w, t) = (plan.mass[0] / 2., plan.mass[1] / 2.);
        let weite = |m: [f32; 2]| crate::laenge(m[0], m[1]) / 2.;
        // Only what stands near can be in the way; its garden reaches a little further.
        let nahe: Vec<&Bau> = self.bauten.iter().chain(dazu).filter(|b| !b.weicht() && abstand(b.ort, ort) < weite(plan.mass) + weite(b.mass()) + 10.).collect();
        let zusatz = if art.anbau() || art.reihe() { 0.1 } else { 1.2 };
        // Nothing with a roof stands where sails turn. The new one reaches a hand further than its walls.
        let flach = |a: Art| matches!(a, Acker | Weide | Weg | Marktplatz);
        if art == Muehle && (-6..=6).any(|k| nahe.iter().any(|b| !flach(b.art) && b.drin(probe.welt([k as f32, 4.3]), 1.4))) {
            return Err(Nein::Belegt);
        }
        // Between the lowest sail and the ground a man with a sack on his shoulders walks upright.
        if art == Muehle {
            let hof = self.land.boden_unter(art, ort, dreh);
            if (-8..=8).map(|k| k as f32 * 0.5).any(|x| self.land.y(probe.welt([x, 4.4])) - hof > crate::bauen::fluegel_tief(x) - 2.2) {
                return Err(Nein::Hang);
            }
        }
        // Roofs keep clear of each other, and of the walk along the wall.
        if !art.reihe() && nahe.iter().any(|b| b.dach_zu_nah(&probe)) {
            return Err(Nein::Belegt);
        }
        // Carts turn before the castle gate.
        let vor_dem_tor = |p: Ort| {
            let b = &self.bauten[0];
            let (s, c) = b.dreh.sin_cos();
            let (x, z) = (p[0] - b.ort[0], p[1] - b.ort[1]);
            (x * c - z * s).abs() < 3.2 && (0. ..b.mass()[1] / 2. + 8.).contains(&(x * s + z * c))
        };
        let fuss = |p: Ort| -> Result<f32, Nein> {
            if Land::feld(p).is_none() {
                return Err(Nein::Fremd);
            }
            if nahe.iter().any(|b| b.drin(p, zusatz) && !(art.reihe() && b.art.reihe())) || self.im_weg(art, p, &nahe) || !flach(art) && nahe.iter().any(|b| b.im_fluegel(p, 0.5)) {
                return Err(Nein::Belegt);
            }
            if (self.land.fest(p) > 0 || vor_dem_tor(p) || self.im_lager(p)) && !art.reihe() {
                return Err(Nein::Belegt);
            }
            let g = &self.land.gebiete[self.land.gebiet(p)];
            if g.eigen == (art == Vorposten) || art == Vorposten && g.lager.is_some() {
                return Err(Nein::Fremd);
            }
            Ok(self.land.y(p))
        };
        // The corners tell most of it.
        for p in [[0., 0.], [-w, -t], [w, -t], [-w, t], [w, t]] {
            fuss(probe.welt(p))?;
        }
        let (mut tief, mut hoch, mut nass, mut fels, mut n) = (f32::MAX, f32::MIN, 0, 0, 0);
        let (a, b) = ((w * 2.).ceil() as i32, (t * 2.).ceil() as i32);
        for j in 0..=b {
            for i in 0..=a {
                let p = probe.welt([-w + 2. * w * i as f32 / a as f32, -t + 2. * t * j as f32 / b as f32]);
                let y = fuss(p)?;
                (tief, hoch) = (tief.min(y), hoch.max(y));
                nass += (y < 0.2 || self.land.im_bach(p)) as i32;
                fels += self.land.ist_fels(p) as i32;
                n += 1;
            }
        }
        // The doorstep and the first steps from it stay dry, and so do the corners.
        if art.traufe().is_some() && !matches!(art, Mauer | Tor | Eckturm | Stollen) {
            let d = {
                let (s, c) = dreh.sin_cos();
                let d = [probe.tuer()[0] - ort[0], probe.tuer()[1] - ort[1]];
                [d[0] * c - d[1] * s, d[0] * s + d[1] * c]
            };
            // Which side a dwelling has its door on shows only when it stands.
            let (seiten, weit) = if art == Wohnhaus { ([-1.25, 1.25], t + 2.3) } else { ([d[0]; 2], d[1] + 0.6) };
            let schwelle = seiten.iter().flat_map(|x| [-0.8, 0.8].map(|q| x + q)).flat_map(|x| [t + 0.4, (t + weit) / 2., weit].map(|z| [x, z]));
            let ecken = [[-w, -t], [w, -t], [-w, t], [w, t], [-w, 0.], [w, 0.], [0., -t]];
            if schwelle.chain(ecken).map(|p| probe.welt(p)).any(|p| self.land.y(p) < 0.2 || self.land.am_bach(p, 0.35)) {
                return Err(Nein::Wasser);
            }
        }
        // A house comes with its garden, on one side or the other.
        if art == Wohnhaus && !(0..2).any(|k| self.garten_passt(&Bau { saat: k, ..probe.clone() })) {
            return Err(Nein::Belegt);
        }
        match art {
            Fischer => {
                // Two side by side look like one gone wrong, and the lines tangle.
                if self.bauten.iter().chain(dazu).any(|b| b.art == Fischer && !b.weicht() && abstand(b.ort, ort) < STEGE) {
                    return Err(Nein::Belegt);
                }
                // Bank at one end, deep enough water under most of the stage and past its head.
                let nass = [[-1.2, t], [1.2, t], [0., t + 1.5], [0., t * 0.5], [0., 0.]].iter().all(|p| self.land.nass(probe.welt(*p)));
                if !nass || self.land.nass(probe.welt([0., -t])) {
                    return Err(Nein::KeinWasser);
                }
            }
            Steinbruch if fels * 6 < n => return Err(Nein::KeinFels),
            // The hill begins behind the yard and does not swell through it, and the way in stays open.
            Steinbruch
                if {
                    let boden = self.land.boden_unter(art, ort, dreh) + 0.1;
                    (0..54).any(|k| self.land.y(probe.welt([(k % 9) as f32 - 4., (k / 9) as f32 * 0.95 - 0.95])) > boden)
                } =>
            {
                return Err(Nein::Hang);
            }
            Steinbruch
                if (-2..=2)
                    .filter(|k| {
                        let p = probe.welt([*k as f32 * 1.5, t + 1.6]);
                        !self.land.nass(p) && !nahe.iter().any(|b| b.drin(p, 0.6) && !flach(b.art))
                    })
                    .count()
                    < 4 =>
            {
                return Err(Nein::Belegt);
            }
            Stollen if self.ader_bei(ort).is_none() => return Err(Nein::KeinFels),
            // The rails and the heap need dry ground before the mouth.
            Stollen
                if (0..15).any(|k| {
                    let p = probe.welt([(k % 3) as f32 * 1.6 - 1.6, t + 0.4 + (k / 3) as f32]);
                    self.land.nass(p) || self.land.im_bach(p) || self.land.am_bach(p, 0.5)
                }) =>
            {
                return Err(Nein::Wasser);
            }
            _ if nass > 0 || art == Uferhaus && tief < 0.45 => return Err(Nein::Wasser),
            Steinbruch | Stollen => {}
            // A boulder under a corner goes into the foundation.
            Stadtkirche if fels * 2 <= n => {}
            _ if fels * 12 > n => return Err(Nein::Fels),
            _ => {}
        }
        if art == Uferhaus && !(0..16).any(|k| self.land.nass([ort[0] + 13. * (k as f32 * 0.393).sin(), ort[1] + 13. * (k as f32 * 0.393).cos()])) {
            return Err(Nein::KeinWasser);
        }
        // A mountain hut without rock or ore helps nobody.
        if art == Berghuette && !self.fels_nah(ort, 26.) && !self.adern.iter().any(|a| abstand(a.ort, ort) < 26.) {
            return Err(Nein::KeinFels);
        }
        let zuviel = match art {
            Acker | Weide => 4.2,
            Steinbruch | Stollen | Fischer => 9.,
            Marktplatz => 2.8,
            // Dug level before the first stone is laid.
            Stadtkirche => 4.,
            Mauer | Tor | Weg | Eckturm => 5.,
            _ => 1.9,
        };
        if hoch - tief > zuviel {
            return Err(Nein::Hang);
        }
        if !self.erreichbar(&probe) {
            return Err(Nein::KeinWeg);
        }
        if !art.anbau() {
            return Ok(None);
        }
        let mut nein = Nein::ZuWeit;
        let mut eltern: Vec<_> = self.bauten.iter().filter(|b| plan.an.contains(&b.art) && b.fertig() && !b.abriss).map(|b| (abstand(b.ort, ort), b.id)).collect();
        eltern.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (d, id) in eltern {
            if d > plan.weit + 3. {
                break;
            }
            if self.bauten.iter().filter(|b| b.an == Some(id) && !b.weicht()).count() < ANBAUTEN {
                return Ok(Some(id));
            }
            nein = Nein::Voll;
        }
        Err(nein)
    }
    fn fels_nah(&self, ort: Ort, weit: f32) -> bool {
        (0..160).any(|k| {
            let (r, a) = (weit * ((k + 1) as f32 / 160.).sqrt(), k as f32 * 2.399);
            let p = [ort[0] + r * a.sin(), ort[1] + r * a.cos()];
            Land::feld(p).is_some() && self.land.ist_fels(p) && self.land.gebiete[self.land.gebiet(p)].eigen
        })
    }
    /// Would this find a place beside a house put up here? The same search as `ringsum`, with the house already standing.
    pub fn taugt(&self, haus: Art, ort: Ort, dreh: f32, art: Art) -> bool {
        let steht = Bau { ort, dreh, ..self.leer(haus) };
        (0..700).any(|k| {
            let (o, hang) = self.rundum(art, ort, k);
            // The house itself is not there yet, so nothing is near enough.
            [hang, hang + 0.6].iter().any(|&d| matches!(self.grund_passt_mit(art, o, d, Some(&steht)), Ok(_) | Err(Nein::ZuWeit | Nein::Voll)))
        })
    }
    /// Would all of these find room beside it, one after the other? What is still to be learned counts as well.
    pub fn traegt_alle(&self, haus: Art, ort: Ort, dreh: f32, an: &[Art]) -> bool {
        let mut w = self.clone();
        (w.offen, w.rang) = (crate::wunsch::REIHE.len() - 1, crate::wunsch::Rang::Stadt);
        w.bauten.push(Bau { id: u32::MAX, ort, dreh, fortschritt: 1., ..self.leer(haus) });
        an.iter().enumerate().all(|(k, &a)| {
            let Some((ort, dreh)) = w.anbauplaetze(a).into_iter().find(|p| w.grund_passt(a, p.0, p.1) == Ok(Some(u32::MAX))) else { return false };
            w.bauten.push(Bau { id: u32::MAX - 1 - k as u32, ort, dreh, an: Some(u32::MAX), fortschritt: 1., ..self.leer(a) });
            true
        })
    }
    /// The places tried around a house, and which way each slopes.
    fn rundum(&self, art: Art, um: Ort, k: usize) -> (Ort, f32) {
        let (r, a) = (6. + (k as f32 / 700.).sqrt() * (art.plan().weit - 4.), k as f32 * 2.399);
        let o = [um[0] + r * a.sin(), um[1] + r * a.cos()];
        let y = |x: f32, z: f32| self.land.y([o[0] + x, o[1] + z]);
        (o, (y(-2., 0.) - y(2., 0.)).atan2(y(0., -2.) - y(0., 2.)))
    }
    /// A vein on our own land is worth nothing where no mine can stand: it moves on until there is room for one.
    /// Is there room for a mine at a vein here?
    pub(crate) fn stollenplatz(&self, a: Ort) -> bool {
        (0..160).any(|k| {
            let (r, v) = ((k as f32).sqrt() * 0.62, k as f32 * 2.399);
            let o = [a[0] + r * v.sin(), a[1] + r * v.cos()];
            let y = |x: f32, z: f32| self.land.y([o[0] + x, o[1] + z]);
            let hang = (y(-2., 0.) - y(2., 0.)).atan2(y(0., -2.) - y(0., 2.));
            matches!(self.grund_passt(Stollen, o, hang), Ok(_) | Err(Nein::ZuWeit | Nein::Voll))
        })
    }
    pub(crate) fn adern_erreichbar(&mut self) {
        for i in 0..self.adern.len() {
            let a = self.adern[i].ort;
            let g = self.land.gebiet(a);
            if !self.land.gebiete[g].eigen || self.stollenplatz(a) {
                continue;
            }
            for k in 1..120 {
                let (r, v) = (0.45 * k as f32, k as f32 * 2.4);
                let o = [a[0] + r * v.sin(), a[1] + r * v.cos()];
                if self.land.nass(o) || self.land.gebiet(o) != g || abstand(o, self.bauten[0].ort) < 24. {
                    continue;
                }
                self.adern[i].ort = o;
                if self.stollenplatz(o) {
                    break;
                }
            }
        }
    }
    /// The nearest places in a growing circle, never two on one spot.
    fn ringsum(&self, art: Art, b: &Bau, anzahl: usize, aus: &mut Vec<(Ort, f32)>) {
        let abst = art.plan().mass[0].max(art.plan().mass[1]) + 1.;
        let vorher = aus.len();
        // What leans on a neighbour in the end is a place all the same, but only where there is no other.
        for fremd in [false, true] {
            for k in 0..700 {
                // Quarry and mine open downhill, fields lie along the slope.
                let (o, hang) = self.rundum(art, b.ort, k);
                if aus.iter().any(|p| abstand(p.0, o) < abst) {
                    continue;
                }
                for d in if matches!(art, Steinbruch | Stollen) { [hang, hang + 0.6] } else { [b.dreh, hang] } {
                    if self.pruefe(art, o, d).is_ok_and(|x| x == Some(b.id) || fremd && x.is_some()) {
                        aus.push((o, d));
                        break;
                    }
                }
                if aus.len() >= anzahl {
                    return;
                }
            }
            if aus.len() > vorher {
                return;
            }
        }
    }
    /// How many fields find room at this farm, done or not, looked for up to `n`.
    pub(crate) fn feldplaetze(&self, hof: &Bau, n: usize) -> usize {
        let mut aus = vec![];
        self.ringsum(Acker, hof, n, &mut aus);
        aus.len()
    }
    /// Places around a house where this could lean: the picture lights them up.
    pub fn anbauplaetze(&self, art: Art) -> Vec<(Ort, f32)> {
        let plan = art.plan();
        let mut aus = Vec::new();
        for b in self.bauten.iter().filter(|b| plan.an.contains(&b.art) && b.fertig()) {
            let m = b.mass();
            let [w, t] = plan.mass;
            let viertel = std::f32::consts::FRAC_PI_2;
            if art == Fischer {
                // The stage leads from the bank straight out over the water.
                let gut = (0..14 * 24).find_map(|k| {
                    let (r, a) = (3. + (k / 24) as f32 * 0.8, k as f32 * viertel / 6.);
                    let o = [b.ort[0] + r * a.sin(), b.ort[1] + r * a.cos()];
                    let y = |x: f32, z: f32| self.land.y([o[0] + x, o[1] + z]);
                    let dreh = (y(-2., 0.) - y(2., 0.)).atan2(y(0., -2.) - y(0., 2.));
                    (self.pruefe(art, o, dreh) == Ok(Some(b.id))).then_some((o, dreh))
                });
                aus.extend(gut);
                continue;
            }
            if matches!(art, Steinbruch | Stollen | Acker | Weide) {
                let n = aus.len() + 3;
                self.ringsum(art, b, n, &mut aus);
                continue;
            }
            for k in 0..4 {
                let dreh = b.dreh + k as f32 * viertel;
                let nach = if k % 2 == 0 { m[1] } else { m[0] } / 2.;
                // The door side stays free; what leans there stands beside the door.
                let (u, v) = (b.art.traufe().unwrap_or_default(), art.traufe().unwrap_or_default());
                // Roof to roof with a hand between them, never one in the other.
                let raum = |u: f32, v: f32| (u + v + 0.1).max(0.6);
                let hinten = [u[3], u[1], u[2], u[0]][k];
                let versuche: [Ort; 7] = if k == 0 {
                    let x = m[0] / 2. + w / 2. + raum(u[1], v[0]);
                    let y = m[0] / 2. + w / 2. + raum(u[0], v[1]);
                    [[x, 0.6], [-y, 0.6], [x, -1.2], [-y, -1.2], [x, 2.], [-y, 2.], [x, -3.]]
                } else {
                    let r = raum(hinten, v[2]);
                    [[0., r], [1.6, r], [-1.6, r], [3.2, r], [-3.2, r], [0., r + 1.2], [1.6, r + 1.2]]
                };
                let (s, c) = dreh.sin_cos();
                // Its own door looks away from the house it leans on.
                let gut = versuche.into_iter().map(|[seite, raum]| (seite, nach + t / 2. + raum)).find_map(|(seite, weit)| {
                    let ort = [b.ort[0] + s * weit + c * seite, b.ort[1] + c * weit - s * seite];
                    (self.pruefe(art, ort, dreh) == Ok(Some(b.id))).then_some((ort, dreh))
                });
                aus.extend(gut);
            }
        }
        aus
    }
}
