//! A site is marked out, the ground levelled.
use super::Art::*;
use super::{ALLES, Art, Bau, Betrieb, Nein, REVIER};
use crate::strasse::Decke;
use crate::{Ort, Vorrat, Welt, abstand};

/// What the spades leave of a slope that is too steep for a house, see `Art::krumm`.
const SANFT: f32 = 0.7;
impl Welt {
    pub(crate) fn leer(&self, art: Art) -> Bau {
        Bau {
            id: 0,
            art,
            ort: [0.; 2],
            dreh: 0.,
            saat: 0,
            an: None,
            fortschritt: 0.,
            lager: Vorrat::default(),
            verbaut: Vorrat::default(),
            betrieb: Betrieb::Bedarf,
            revier: [0.; 2],
            geschirr: 1.,
            wuchs: 0.,
            reif: 0,
            garben: 0,
            ranken_gepflegt: false,
            wein: Default::default(),
            sude: 0,
            sude_am_tag: None,
            braupause: 0,
            brautage: 0,
            hof_steht: 0,
            zaunversatz: 0.,
            korb: 0,
            gestern: [0; 2],
            schatz: None,
            waffen: false,
            eilig: false,
            scheuche: false,
            abriss: false,
            dach: None,
            schmuck: None,
            ruhe: 999.,
            brand: 0.,
            schaden: 0.,
            bretter: 0,
            kalt_bis: 0,
            lehre: None,
            stufe: 0,
            zug: vec![],
            decke: Decke::Kies,
            bruecke: false,
            wehr: None,
            burg: None,
            loch: [0; 2],
            hoelzer: vec![],
            tenne: Some(Default::default()),
            stube: None,
            waesche: false,
            gespann: None,
            pflege: 0,
            kirche: None,
            selbst: false,
            zeltlager: false,
            gartenlos: false,
            am_hang: false,
            ausgeblendet: vec![],
            vorgemerkt: vec![],
        }
    }
    /// The next part of the castle, if there are people enough for it and nobody builds one.
    pub fn burg_naechstes(&self) -> Option<Art> {
        // The first castle still needs the same households and building rights.
        if self.lagerplatz() {
            let wohnt = self.haushalte.iter().any(|h| h.haus.is_some());
            return (self.bau_frei(Burg) && (wohnt || self.rang >= crate::wunsch::Rang::Hofdorf) && self.burgbaustelle().is_none()).then_some(Burg);
        }
        let stufe = self.bauten[0].stufe as usize;
        let art = *Art::BURG.get(stufe)?;
        (self.bau_frei(art) && self.rang_reicht(art.ab()) && !self.bauten.iter().any(|b| b.art.burgteil())).then_some(art)
    }
    /// Opens the masons' yard beside the gate.
    pub(crate) fn burg_ausbauen(&mut self) -> Result<(), Nein> {
        let art = self.burg_naechstes().ok_or(Nein::Gesperrt)?;
        if art == Burg {
            // A player without a mouse tries the familiar hill, then the nearest free ground.
            let b = &self.bauten[0];
            let (ort, dreh) = if self.grund_passt(Burg, b.ort, b.dreh).is_ok() {
                (b.ort, b.dreh)
            } else {
                // In a narrow valley only the diagonal may fit between a stream and the border.
                use std::f32::consts::FRAC_PI_4;
                let mut rund: Vec<_> = (-64..=64).flat_map(|x| (-64..=64).map(move |z| (x * x + z * z, x, z))).collect();
                rund.sort_unstable();
                rund.into_iter()
                    .map(|(_, x, z)| [b.ort[0] + 2. * x as f32, b.ort[1] + 2. * z as f32])
                    .filter(|&o| self.land.feld(o).is_some() && self.land.gebiete[self.land.gebiet(o)].eigen && !self.land.nass(o))
                    .flat_map(|o| std::iter::once(b.dreh).chain((0..8).map(|i| i as f32 * FRAC_PI_4)).map(move |d| (o, d)))
                    .find(|&(o, d)| self.grund_passt(Burg, o, d).is_ok())
                    .ok_or(Nein::Belegt)?
            };
            let id = self.setze(art, ort, dreh, None, false);
            self.ausweichen(id);
            return Ok(());
        }
        let ort = self.burg_platz().ok_or(Nein::Belegt)?;
        let (id, dreh) = (self.bauten[0].id, self.bauten[0].dreh);
        self.setze(art, ort, dreh, Some(id), false);
        Ok(())
    }
    /// Beside the gate, else wherever around the hill the village has left a corner.
    pub(crate) fn burg_platz(&self) -> Option<Ort> {
        let b = &self.bauten[0];
        let nah = [[-9.5, 14.5], [10., 14.5], [-16.5, 6.], [16.5, 6.], [-16.5, -4.], [16.5, -4.], [0., 22.]].into_iter();
        let weit = (0..96).map(|i| (17. + (i / 16) as f32 * 3., i as f32 * 0.3927)).map(|(r, w)| [r * w.sin(), r * w.cos()]);
        let frei = |o: &Ort| {
            self.land.feld(*o).is_some()
                && self.land.gebiete[self.land.gebiet(*o)].eigen
                && self.land.y(*o) > 0.3
                && !self.land.im_bach(*o)
                && !self.land.ist_fels(*o)
                && !self.bauten.iter().any(|h| h.id != b.id && (h.drin(*o, 3.6) || h.im_garten(*o, 3.)))
        };
        nah.chain(weit).map(|p| b.welt(p)).find(frei)
    }
    /// A finished house at once, for tests only: nobody in the game can do this.
    #[doc(hidden)]
    pub fn stelle_hin(&mut self, art: Art, ort: Ort, dreh: f32) -> u32 {
        let an = self.pruefe(art, ort, dreh).ok().flatten();
        self.setze(art, ort, dreh, an, true)
    }
    /// A family in this house at once, for tests only as well.
    #[doc(hidden)]
    pub fn familie_hin(&mut self, koepfe: usize, haus: u32) {
        self.familie(koepfe, Some(haus), None);
    }
    pub(crate) fn setze(&mut self, art: Art, ort: Ort, dreh: f32, an: Option<u32>, fertig: bool) -> u32 {
        self.naechste += 1;
        let id = self.naechste;
        let saat = (self.zufall.zahl() * 1e6) as u64;
        let schatz = (art == Stollen).then(|| self.ader_bei(ort).map(|a| self.adern[a].was)).flatten();
        let dreh = self.hangrichtung(art, ort, dreh);
        let mut b = Bau { id, ort, dreh, an, saat, schatz, revier: ort, ..self.leer(art) };
        if art == Stadtkirche {
            b.kirche = Some(crate::kirche::Kirchenbau::neu(self.tag() + 1, fertig));
            b.stufe = if fertig { crate::kirche::TEILE } else { 0 };
        }
        if art == Weg {
            // One piece by hand; whole roads bring their own line.
            (b.zug, b.decke) = (vec![b.welt([-2., 0.]), b.welt([2., 0.])], self.beste_decke());
        } else if art.wehr() {
            let l = if art == Eckturm { 0. } else { art.plan().mass[0] / 2. };
            b.wehr = Some(crate::ring::Wehr { a: b.welt([-l, 0.]), b: b.welt([l, 0.]), ..crate::ring::Wehr::neu() });
        }
        if fertig {
            b.fortschritt = 1.;
            b.verbaut = b.preis();
            // Whoever lives here already has a fence.
            b.hof_steht = ALLES;
        }
        let eben = fertig && (art.planiert() || art == Stadtkirche);
        let hang = fertig && art.am_hang();
        if matches!(art, Holzfaeller | Foerster) {
            b.revier = self.waldrand(ort).unwrap_or(ort);
        }
        if art == Wohnhaus && !self.garten_passt(&b) {
            b.saat ^= 1;
            b.gartenlos = !self.garten_passt(&b);
            b.saat ^= b.gartenlos as u64;
        }
        b.am_hang = art.am_hang() && self.gefaelle(&b) > art.krumm();
        b.dach = b.dachplan();
        // The small lean-to gets its own prefitted rafters, like the first house at camp.
        if art == Gaestekammer
            && let Some(d) = &mut b.dach
        {
            (d.von, d.bis) = (1., 1.);
        }
        self.bauten.push(b);
        if art == Wohnhaus && !fertig {
            self.erster_bau(id);
        }
        if eben {
            self.ebne(id, 1.);
        } else if hang && self.bauten.last().is_some_and(|b| b.am_hang) {
            self.ebne_hang(id, 1.);
        }
        self.gelaende_neu = true;
        self.hof_geaendert();
        id
    }
    /// From the lowest to the highest point under a house, corners and edges.
    pub fn gefaelle(&self, b: &Bau) -> f32 {
        let [x, z] = b.mass().map(|m| m / 2.);
        let h = (0..25).map(|k| self.land.y(b.welt([x * ((k % 5) as f32 / 2. - 1.), z * ((k / 5) as f32 / 2. - 1.)])));
        let (tief, hoch) = h.fold((f32::MAX, f32::MIN), |(t, h), y| (t.min(y), h.max(y)));
        hoch - tief
    }
    /// A house on a slope gets a terrace, not a square: so much of the slope stays that its plinth hides it.
    pub(crate) fn ebne_hang(&mut self, id: u32, teil: f32) {
        let Some((g, art)) = self.bau(id).map(|b| (self.gefaelle(b), b.art)) else { return };
        let bleibt = SANFT.min(art.krumm() - 0.35);
        if g > bleibt {
            self.ebne(id, teil * (1. - bleibt / g));
        }
    }
    /// Spades level the ground of a square or a store: what is too high goes where it is too low.
    pub(crate) fn ebne(&mut self, id: u32, teil: f32) {
        let Some(b) = self.bau(id) else { return };
        let (mitte, m) = (b.ort, b.mass());
        let raster = self.land.raster;
        let ecke = |k: usize| raster.eckpunkt(k);
        // What a neighbour's walls stand on stays as it is. A terrace takes the height from there.
        let saum = if b.am_hang { 1.2 } else { 0.8 };
        let steht = |k: usize| self.bauten.iter().any(|x| x.id != id && !matches!(x.art, Acker | Weide | Weg) && x.drin(ecke(k), saum));
        let [x, z] = raster.ab_ecke(mitte).map(|v| {
            let r = m[0].hypot(m[1]) / 2. + 8.;
            [v - r, v + r + 1.].map(|v| v.clamp(0., raster.n() as f32) as usize)
        });
        let hier = || (z[0]..=z[1]).flat_map(|z| (x[0]..=x[1]).map(move |x| z * (raster.n() + 1) + x));
        let (fest, platz): (Vec<usize>, Vec<usize>) = hier().filter(|&k| b.drin(ecke(k), 0.6)).partition(|&k| b.am_hang && steht(k));
        let h = platz.iter().map(|&k| self.land.hoehe[k]);
        let (tief, hoch, summe) = h.fold((f32::MAX, f32::MIN, 0.), |(t, o, s), y| (t.min(y), o.max(y), s + y));
        if platz.is_empty() || hoch - tief < 0.05 {
            return;
        }
        let soll = if fest.is_empty() { summe / platz.len() as f32 } else { fest.iter().map(|&k| self.land.hoehe[k]).sum::<f32>() / fest.len() as f32 }.max(0.65);
        // A bank of four metres around it, but never under a neighbour's house.
        let rand: Vec<(usize, f32)> = hier()
            .filter(|&k| b.drin(ecke(k), 4.6) && !b.drin(ecke(k), 0.6))
            // The brook beside it keeps its bed.
            .filter(|&k| !self.land.am_bach(ecke(k), 1.2))
            .filter(|&k| !steht(k))
            .map(|k| {
                let weg = (0..5).position(|i| b.drin(ecke(k), 0.6 + (i + 1) as f32 * 0.8)).unwrap_or(5) as f32;
                (k, 1. - (weg + 0.5) / 5.5)
            })
            .collect();
        let mut ufer = false;
        let mut bewegt = vec![];
        for (k, g) in platz.into_iter().map(|k| (k, 1.)).chain(rand) {
            bewegt.push(k);
            let y = &mut self.land.hoehe[k];
            // A corner on dry land has a say in the wet field beside it.
            ufer |= *y < 0.6;
            *y += (soll - *y) * g * teil;
        }
        self.land.erde_neu(bewegt.into_iter());
        if ufer {
            self.land.eis_neu();
        }
        // To the corner of the bank, and as far again as a field asks for its slope.
        self.karte.umgegraben(&self.land, mitte, (m[0] / 2. + 4.6).hypot(m[1] / 2. + 4.6) + 3.);
        self.hof_geaendert();
    }
    /// The middle of the thickest wood nearby.
    pub(crate) fn waldrand(&self, ort: Ort) -> Option<Ort> {
        // Short of wood in the cold half of the year they also go where nobody rules, see `naechster_baum`.
        self.waldrand_bei(ort, crate::orte::SPIELER).or_else(|| self.holz_bleibt.then(|| self.waldrand_bei(ort, crate::orte::NIEMAND)).flatten())
    }
    fn waldrand_bei(&self, ort: Ort, hof: crate::orte::Besitzer) -> Option<Ort> {
        let reif: Vec<Ort> = self.land.baeume.iter().filter(|b| b.reif() && self.land.besitzer(self.land.gebiet(b.ort)) == hof && self.faellbar(b.ort)).map(|b| b.ort).collect();
        (0..120)
            .map(|k| {
                let (r, a) = (6. + (k / 12) as f32 * 8., k as f32 * 0.5236);
                let o = [ort[0] + r * a.sin(), ort[1] + r * a.cos()];
                (reif.iter().filter(|b| abstand(**b, o) < REVIER).count().min(60) as f32 - r * 0.55, o)
            })
            .filter(|x| reif.iter().any(|b| abstand(*b, x.1) < REVIER))
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|x| x.1)
    }
    /// Fields that walls take away.
    pub(crate) fn waende(&self) -> Vec<bool> {
        let mut w = vec![false; self.land.felder()];
        self.waende_haeuser(&mut w);
        self.wehr_waende(&mut w);
        w
    }
    pub(crate) fn waende_haeuser(&self, w: &mut [bool]) {
        for b in self.bauten.iter().filter(|b| !b.art.offen() && !b.art.wehr() && !b.zeltlager) {
            for (ort, dreh, mass) in b.kaesten() {
                self.land.raster.wand(w, ort, dreh, mass, 0.15);
            }
        }
        // On a slope the yard of an open workshop ends in a dry stone wall. The way in at the front stays level.
        for b in self.bauten.iter().filter(|b| b.hofmauer()) {
            let [x, z] = b.art.plan().mass.map(|l| l / 2.);
            let ecken = [[-x, -z], [x, -z], [-x, z], [x, z], [0., 0.]].map(|p| self.land.y(b.welt(p)));
            let (tief, hoch) = ecken.iter().fold((f32::MAX, f32::MIN), |(t, h), &y| (t.min(y), h.max(y)));
            let hof = hoch.min(tief + 0.75).max((tief + hoch) / 2.);
            let n = ((x + z) * 8.) as i32;
            for k in 0..n {
                let t = k as f32 / n as f32 * 4.;
                let u = t.fract() * 2. - 1.;
                let p = match t as u32 {
                    0 => [u * x, -z - 0.1],
                    1 => [u * x, z + 0.1],
                    2 => [-x - 0.1, u * z],
                    _ => [x + 0.1, u * z],
                };
                let o = b.welt(p);
                if (p[1] < z || p[0].abs() > 1.6)
                    && self.land.y(o) < hof - 0.32
                    && let Some(f) = self.land.feld(o)
                {
                    w[f] = true;
                }
            }
        }
        // The well in the middle of the square.
        for b in self.bauten.iter().filter(|b| b.art == Marktplatz && b.fertig()) {
            for k in 0..25 {
                let p = [b.ort[0].floor() + (k % 5) as f32 - 1.5, b.ort[1].floor() + (k / 5) as f32 - 1.5];
                if let Some(f) = self.land.feld(p).filter(|&f| abstand(self.land.ort(f), b.ort) < 2.05) {
                    w[f] = true;
                }
            }
        }
        // Where a seller stands was free when he came: his own trestle does not push him out from behind the counter.
        let buden = self.haendler.iter().filter(|h| h.da).map(|h| h.platz).chain(self.staende.iter().filter(|s| s.da).map(|s| s.platz));
        let hinter: Vec<usize> = buden.filter_map(|p| self.land.feld(p)).filter(|&f| !w[f]).collect();
        for &(ort, dreh, mass) in &self.gestelle {
            self.land.raster.wand(w, ort, dreh, mass, 0.4);
        }
        for f in hinter {
            // Closed in on all sides it would be a trap.
            let (n, [x, z]) = (self.land.n(), self.land.raster.xz(f));
            let nachbarn = [(x > 0).then(|| f - 1), (x + 1 < n).then_some(f + 1), (z > 0).then(|| f - n), (z + 1 < n).then_some(f + n)];
            if nachbarn.into_iter().flatten().any(|g| !w[g]) {
                w[f] = false;
            }
        }
        self.hofwaende(w);
    }
}
