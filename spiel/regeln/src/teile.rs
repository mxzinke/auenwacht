//! Which fields hang together, kept square by square: when something is built only its own squares are flooded anew, and the rest is a few thousand borders.
use crate::Raster;
use crate::bestand::{FLAECHE as S, Geteilt};
use crate::raster::verteilt_ab;
use std::sync::Arc;

/// One square. Its open fields fall into pieces that hang together within it.
#[derive(Clone)]
struct Stueck {
    /// Which piece each field belongs to, from 1 on. 0 is closed.
    nr: [u16; S * S],
    /// How many fields each piece has, and the first of them.
    teile: Vec<(u32, u32)>,
}
impl Stueck {
    fn neu(r: Raster, k: usize, frei: impl Fn(usize) -> bool) -> Self {
        const OFFEN: u16 = u16::MAX;
        let mut nr = [0; S * S];
        for (z, zeile) in nr.chunks_mut(S).enumerate() {
            let ab = r.flaechenreihe(k, z);
            zeile.iter_mut().enumerate().for_each(|(x, n)| *n = if frei(ab + x) { OFFEN } else { 0 });
        }
        let (mut teile, mut stapel) = (vec![], vec![]);
        for a in 0..S * S {
            if nr[a] != OFFEN {
                continue;
            }
            let ich = teile.len() as u16 + 1;
            let mut zahl = 0;
            nr[a] = ich;
            stapel.push(a);
            while let Some(f) = stapel.pop() {
                zahl += 1;
                let (x, z) = (f % S, f / S);
                for (geht, g) in [(x > 0, f.wrapping_sub(1)), (x + 1 < S, f + 1), (z > 0, f.wrapping_sub(S)), (z + 1 < S, f + S)] {
                    if geht && nr[g] == OFFEN {
                        nr[g] = ich;
                        stapel.push(g);
                    }
                }
            }
            teile.push((zahl, (r.flaechenreihe(k, a / S) + a % S) as u32));
        }
        Self { nr, teile }
    }
}
#[derive(Clone, Default)]
pub(crate) struct Teile {
    raster: Raster,
    frei: Geteilt<bool>,
    stuecke: Vec<Arc<Stueck>>,
}
/// How the pieces of all squares hang together.
pub(crate) struct Verbund {
    /// The number of the first piece of each square.
    ab: Vec<u32>,
    /// For each piece the one that speaks for all it hangs together with.
    kopf: Vec<u32>,
    /// Fields and first field, for those who speak.
    zahl: Vec<(u32, u32)>,
}
impl Teile {
    /// The same for these open fields. Only where they differ is flooded again.
    pub fn mit(mut self, raster: Raster, frei: Vec<bool>) -> Self {
        let n = raster.flaechen().pow(2);
        let mut anders = vec![self.frei.len() != frei.len(); n];
        if self.frei.len() == frei.len() {
            for (k, _) in self.frei.chunks(S).zip(frei.chunks(S)).enumerate().filter(|(_, (a, b))| a != b) {
                anders[raster.flaeche(k * S)] = true;
            }
        } else {
            self.stuecke = vec![];
        }
        let neu: Vec<usize> = (0..n).filter(|&k| anders[k]).collect();
        let stuecke = verteilt_ab(neu.len(), 256, |k| Arc::new(Stueck::neu(raster, neu[k], |f| frei[f])));
        if self.stuecke.is_empty() {
            self.stuecke = stuecke;
        } else {
            neu.into_iter().zip(stuecke).for_each(|(k, s)| self.stuecke[k] = s);
        }
        Self { raster, frei: frei.into(), stuecke: self.stuecke }
    }
    pub fn leer(&self) -> bool {
        self.stuecke.is_empty()
    }
    pub fn frei(&self) -> &[bool] {
        &self.frei
    }
    pub fn verbunden(&self) -> Verbund {
        let mut ab = Vec::with_capacity(self.stuecke.len());
        let mut zahl = vec![];
        for s in &self.stuecke {
            ab.push(zahl.len() as u32);
            zahl.extend_from_slice(&s.teile);
        }
        let mut kopf: Vec<u32> = (0..zahl.len() as u32).collect();
        fn finde(kopf: &mut [u32], mut a: u32) -> u32 {
            while kopf[a as usize] != a {
                kopf[a as usize] = kopf[kopf[a as usize] as usize];
                a = kopf[a as usize];
            }
            a
        }
        let b = self.raster.flaechen();
        for k in 0..self.stuecke.len() {
            // Over the right border and over the lower one.
            for (da, h, von, nach, schritt) in [(k % b + 1 < b, k + 1, S - 1, 0, S), (k / b + 1 < b, k + b, S * (S - 1), 0, 1)] {
                if !da {
                    continue;
                }
                let (hier, dort) = (&self.stuecke[k].nr, &self.stuecke[h].nr);
                let mut vorher = (0, 0);
                for i in 0..S {
                    let paar = (hier[von + i * schritt], dort[nach + i * schritt]);
                    if paar.0 > 0 && paar.1 > 0 && paar != vorher {
                        let (x, y) = (finde(&mut kopf, ab[k] + paar.0 as u32 - 1), finde(&mut kopf, ab[h] + paar.1 as u32 - 1));
                        if x != y {
                            let (x, y) = (x.min(y), x.max(y));
                            kopf[y as usize] = x;
                            let z = zahl[y as usize];
                            let x = &mut zahl[x as usize];
                            *x = (x.0 + z.0, x.1.min(z.1));
                        }
                    }
                    vorher = paar;
                }
            }
        }
        for a in 0..kopf.len() as u32 {
            kopf[a as usize] = finde(&mut kopf, a);
        }
        Verbund { ab, kopf, zahl }
    }
    /// Who speaks for this field, if it is open.
    pub fn kopf(&self, v: &Verbund, f: usize) -> Option<u32> {
        let k = self.raster.flaeche(f);
        let [x, z] = self.raster.xz(f);
        let nr = self.stuecke[k].nr[z % S * S + x % S];
        (nr > 0).then(|| v.kopf[(v.ab[k] + nr as u32 - 1) as usize])
    }
    /// Every field for which this one speaks.
    pub fn felder(&self, v: &Verbund, kopf: u32) -> Vec<bool> {
        let mut da = vec![false; self.raster.felder()];
        for (k, s) in self.stuecke.iter().enumerate() {
            let dabei = v.dabei(k, s.teile.len(), kopf);
            if !dabei.contains(&true) {
                continue;
            }
            let ganz = s.teile.len() == 1 && s.teile[0].0 as usize == S * S;
            for z in 0..S {
                let ab = self.raster.flaechenreihe(k, z);
                let reihe = &mut da[ab..ab + S];
                if ganz {
                    reihe.fill(true);
                } else {
                    reihe.iter_mut().zip(&s.nr[z * S..]).for_each(|(d, &n)| *d = n > 0 && dabei[n as usize - 1]);
                }
            }
        }
        da
    }
}
impl Verbund {
    fn dabei(&self, k: usize, n: usize, kopf: u32) -> Vec<bool> {
        self.kopf[self.ab[k] as usize..][..n].iter().map(|x| *x == kopf).collect()
    }
    /// The widest of all, the first one if there are two.
    pub fn groesstes(&self) -> Option<u32> {
        (0..self.kopf.len() as u32).filter(|&a| self.kopf[a as usize] == a).max_by_key(|&a| (self.zahl[a as usize].0, std::cmp::Reverse(self.zahl[a as usize].1)))
    }
    #[cfg(test)]
    pub fn zahl(&self, kopf: u32) -> usize {
        self.zahl[kopf as usize].0 as usize
    }
}

#[test]
fn verbunden_ist_wie_geflutet() {
    let mut z = crate::Zufall(5);
    for dichte in [0.2, 0.35, 0.45] {
        let r = Raster::KLEIN;
        let mut frei: Vec<bool> = (0..r.felder()).map(|_| z.zahl() > dichte).collect();
        let t = Teile::default().mit(r, frei.clone());
        // A wall across two squares.
        for x in 20..60 {
            frei[40 * 256 + x] = false;
        }
        let t = t.mit(r, frei.clone());
        let v = t.verbunden();
        let mut gezaehlt = 0;
        for a in (0..r.felder()).filter(|&f| frei[f]).step_by(6151) {
            let da = crate::weg::fluten(&frei, 256, a);
            let kopf = t.kopf(&v, a).unwrap();
            assert!(t.felder(&v, kopf) == da, "{dichte}");
            let zahl = da.iter().filter(|x| **x).count();
            assert_eq!(v.zahl(kopf), zahl);
            gezaehlt = gezaehlt.max(zahl);
        }
        assert!(v.zahl(v.groesstes().unwrap()) >= gezaehlt);
    }
}
