//! Where the walls stand, and whether they keep anybody out.
use super::{Aufgang, DURCH, GANG_Z, Ring, mitte};
use crate::Raster;
use crate::bauen::{Art, Art::*};
use crate::weg::Karte;
use crate::welt::Was;
use crate::{Ort, Welt, abstand};
use std::hash::{Hash, Hasher};
use std::sync::Arc;

impl Welt {
    // Upkeep
    /// Fields that walls take away; `dicht` also counts gates as shut.
    pub(crate) fn waende_mit(&self, dicht: bool) -> Vec<bool> {
        self.waende_auf(self.waende(), dicht)
    }
    fn waende_auf(&self, mut w: Vec<bool>, dicht: bool) -> Vec<bool> {
        if dicht {
            for b in self.bauten.iter().filter(|b| b.haelt()) {
                let x = b.wehr.as_ref().unwrap();
                if b.art == Tor || x.pforte {
                    self.land.raster.verbaut(&mut w, Tor, x.a, x.b, b.dreh, true);
                }
            }
        }
        w
    }
    pub(crate) fn wehr_waende(&self, w: &mut [bool]) {
        for b in self.bauten.iter().filter(|b| b.haelt()) {
            let x = b.wehr.as_ref().unwrap();
            self.land.raster.verbaut(w, if x.pforte { Tor } else { b.art }, x.a, x.b, b.dreh, false);
        }
    }
    /// After every change of the walls: who is inside, and can everybody still get everywhere?
    /// `haeuser`: the fields that belong to houses and yards.
    pub(crate) fn ring_pruefen(&mut self, haeuser: &[bool]) {
        let war = self.ring.zu;
        let gibt = self.bauten.iter().any(|b| b.wehr.is_some());
        if !gibt {
            self.ring = Ring::default();
            return;
        }
        self.pforten(haeuser);
        let mut w = haeuser.to_vec();
        self.wehr_waende(&mut w);
        let w = self.waende_auf(w, true);
        let (mut innen, dicht) = self.haelt_dicht(&w);
        // A house belongs to the side it stands on, and so do its steps and the tub beside the door, although nobody walks there.
        let mut wehr = vec![false; self.land.felder()];
        self.wehr_waende(&mut wehr);
        let wehr = self.waende_auf(wehr, true);
        let n = self.land.n();
        // From the fields beside a house on.
        let neben = |f: usize| [f.wrapping_sub(1), f + 1, f.wrapping_sub(n), f + n].into_iter().filter(|h| *h < haeuser.len());
        let mut reihe: Vec<usize> = (0..self.land.felder()).filter(|&f| haeuser[f]).flat_map(neben).filter(|&f| innen[f]).collect();
        while let Some(f) = reihe.pop() {
            for h in [f.wrapping_sub(1), f + 1, f.wrapping_sub(n), f + n] {
                if h < self.land.felder() && (h / n == f / n || h % n == f % n) && haeuser[h] && !wehr[h] && !innen[h] {
                    innen[h] = true;
                    reihe.push(h);
                }
            }
        }
        // The village has grown over the end of the road: whoever comes to us comes from farther out now.
        if let Ok(Some(p)) = dicht {
            self.einfahrt = Some(p);
        }
        let mut r = Ring { zu: dicht.is_ok(), innen, gibt_es: true, ..Ring::default() };
        let stuecke: Vec<(u32, Ort, Ort)> = self.bauten.iter().filter_map(|b| b.wehr.as_ref().filter(|_| b.art != Eckturm).map(|w| (b.id, w.a, w.b))).collect();
        for (i, a, b) in &stuecke {
            let n = stuecke.iter().filter(|(j, c, d)| i != j && [(a, c), (a, d), (b, c), (b, d)].iter().any(|(p, q)| abstand(**p, **q) < 0.2)).map(|x| x.0).collect();
            r.nachbarn.insert(*i, n);
        }
        // A ladder beside each gate, where a wall goes on.
        for t in self.bauten.iter().filter(|b| b.art == Tor && b.gangbar()) {
            let tw = t.wehr.as_ref().unwrap();
            let gut = r.nachbarn[&t.id]
                .iter()
                .filter_map(|&i| self.bau(i))
                .filter(|m| m.art == Mauer && m.gangbar() && !m.wehr.as_ref().unwrap().pforte && (m.stufe > 0) == (t.stufe > 0));
            let mut gut: Vec<_> = gut.filter(|m| abstand(m.wehr.as_ref().unwrap().a, m.wehr.as_ref().unwrap().b) > 2.6).collect();
            gut.sort_by_key(|m| (m.id ^ t.id) % 7);
            if let Some(m) = gut.first() {
                // Foot and head lie in the frame of the wall it leans on, near the gate.
                let mw = m.wehr.as_ref().unwrap();
                let l = abstand(mw.a, mw.b);
                let vorn = abstand(mw.a, tw.a).min(abstand(mw.a, tw.b)) < 0.2;
                let x = (l / 2. - 1.45) * if vorn { -1. } else { 1. };
                r.aufgaenge.push(Aufgang { tor: t.id, mauer: m.id, fuss: m.welt([x, -2.55]), oben: m.welt([x, GANG_Z - 0.35]) });
            }
        }
        r.tore = std::mem::take(&mut self.ring.tore);
        self.ring = r;
        if self.ring.zu && !war && !self.geschichte.ring {
            self.geschichte.ring = true;
            let stufe = self.wehrstufe();
            let ort = self.bauten.iter().find(|b| b.art == Tor).map_or(self.bauten[0].tuer(), |b| b.ort);
            self.melde(Was::Ring(stufe), ort);
        }
    }
    /// Who is inside these walls, and whether they keep the valley out. If the end of the road lies inside as well, the
    /// place farther out where strangers come from then: on along the road, a good way past the wall.
    pub(super) fn haelt_dicht(&self, w: &[bool]) -> (Vec<bool>, Result<Option<Ort>, ()>) {
        let burg = self.bauten[0].tuer();
        let (innen, dabei) = self.karte.erreicht(w, burg, self.eingang());
        if !dabei {
            return (innen, Ok(None));
        }
        let (b, e) = (self.bauten[0].ort, self.eingang_roh());
        let l = abstand(b, e).max(1.);
        let weiter = (0..200).map(|k| k as f32).map(|k| [e[0] + (e[0] - b[0]) / l * k, e[1] + (e[1] - b[1]) / l * k]);
        let draussen = |p: &Ort| self.land.feld(*p).is_some_and(|f| !innen[f] && !w[f] && self.karte.kosten[f] > 0);
        let vorn: Vec<Ort> = weiter.filter(draussen).collect();
        let Some(&p) = vorn.get(14).or(vorn.last()) else { return (innen, Err(())) };
        // Not some corner behind a hedge: the valley itself lies out there, and a gate leads to it.
        let aussen = self.karte.erreicht(w, p, p).0.iter().filter(|x| **x).count();
        (innen, if aussen < 4000 { Err(()) } else { Ok(Some(p)) })
    }
    /// A map on which gates are walls: that is how robbers see it.
    pub(crate) fn raeuberkarte(&self) -> Option<Arc<Karte>> {
        if !self.bauten.iter().any(|b| b.art == Tor && b.haelt()) {
            return None;
        }
        let neu = || Arc::new(self.karte.ohne(&self.waende_mit(true)));
        let (wie, k) = self.raub.get_or_init(|| (self.waende_wie(), neu()));
        Some(if *wie == self.waende_wie() { k.clone() } else { neu() })
    }
    /// A number for everything the walls on the map follow from.
    pub(crate) fn waende_wie(&self) -> u64 {
        // Good enough for telling apart, and quick.
        struct Mische(u64);
        impl Hasher for Mische {
            fn write(&mut self, b: &[u8]) {
                b.iter().for_each(|&b| self.write_u64(b as u64));
            }
            fn write_u8(&mut self, x: u8) {
                self.write_u64(x as u64);
            }
            fn write_u32(&mut self, x: u32) {
                self.write_u64(x as u64);
            }
            fn write_u64(&mut self, x: u64) {
                self.0 = (self.0 ^ x).wrapping_mul(0x9e37_79b9_7f4a_7c15);
                self.0 ^= self.0 >> 29;
            }
            fn write_usize(&mut self, x: usize) {
                self.write_u64(x as u64);
            }
            fn finish(&self) -> u64 {
                self.0
            }
        }
        let mut h = Mische(1);
        let bits = |o: Ort| o.map(f32::to_bits);
        (self.karte.stand, self.land.gestalt, self.land.belegt, self.bauten.len()).hash(&mut h);
        for b in &self.bauten {
            (b.id, b.art, bits(b.ort), b.dreh.to_bits(), b.saat, b.stufe, b.abriss(), b.fortschritt() >= 1., b.fortschritt() > 0.07, b.zug.len()).hash(&mut h);
            if let Some(w) = &b.wehr {
                (bits(w.a), bits(w.b), w.pforte, w.bruch, w.steht).hash(&mut h);
            }
        }
        for (o, w, m) in &self.gestelle {
            (bits(*o), w.to_bits(), bits(*m)).hash(&mut h);
        }
        h.finish()
    }
}
impl Raster {
    /// Is one of these fields no further off than `r` fields either way?
    pub(super) fn nahe(&self, felder: &[bool], r: usize) -> Vec<bool> {
        let n = self.n();
        let mut quer = vec![false; self.felder()];
        for f in (0..self.felder()).filter(|&f| felder[f]) {
            let [x, y] = self.xz(f);
            quer[y * n + x.saturating_sub(r)..=y * n + (x + r).min(n - 1)].fill(true);
        }
        let mut aus = vec![false; self.felder()];
        for y in 0..n {
            for z in y.saturating_sub(r)..=(y + r).min(n - 1) {
                for x in 0..n {
                    aus[y * n + x] |= quer[z * n + x];
                }
            }
        }
        aus
    }
    /// Fields under a piece. A gate leaves its passage free unless it is shut.
    pub(crate) fn verbaut(&self, felder: &mut [bool], art: Art, a: Ort, b: Ort, dreh: f32, dicht: bool) {
        let (m, l) = (mitte(a, b), abstand(a, b));
        match art {
            Eckturm => self.wand(felder, m, dreh, [2.9, 2.9], 0.15),
            Tor if !dicht => {
                let (s, c) = dreh.sin_cos();
                let weit = (l / 2. + 0.4 - DURCH).max(0.6);
                for q in [-1., 1.] {
                    let x = q * (DURCH + weit / 2.);
                    self.wand(felder, [m[0] + x * c, m[1] - x * s], dreh, [weit - 0.3, 1.2], 0.15);
                }
            }
            _ => self.wand(felder, m, dreh, [l + 0.4, 1.2], 0.15),
        }
    }
}
