//! The grid a land lies on: square fields of one metre, counted row by row from its corner.
//! The first village is always at the origin; how far the land reaches from there in each direction is up to the land.
use crate::Ort;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "[i32; 3]", into = "[i32; 3]")]
pub struct Raster {
    /// Fields a side as a power of two, so that nobody has to divide.
    stellen: u8,
    /// The corner with the smallest numbers.
    ecke: Ort,
}
impl Default for Raster {
    fn default() -> Self {
        Self::KLEIN
    }
}
impl TryFrom<[i32; 3]> for Raster {
    type Error = &'static str;
    fn try_from([n, x, z]: [i32; 3]) -> Result<Self, Self::Error> {
        let gut = [Self::KLEIN, Self::GROSS].iter().any(|r| r.n() as i32 == n) && [x, z].iter().all(|k| (-n..=0).contains(k));
        if gut { Ok(Self { stellen: n.trailing_zeros() as u8, ecke: [x as f32, z as f32] }) } else { Err("a land of no known size") }
    }
}
impl From<Raster> for [i32; 3] {
    fn from(r: Raster) -> Self {
        [r.n() as i32, r.ecke[0] as i32, r.ecke[1] as i32]
    }
}
impl Raster {
    /// The valleys of older games, 256 metres a side with the village in the middle.
    pub const KLEIN: Self = Self { stellen: 8, ecke: [-128.; 2] };
    /// A whole land, 1024 metres a side.
    pub const GROSS: Self = Self { stellen: 10, ecke: [-512.; 2] };
    /// The same size with its corner elsewhere, in whole metres. The picture wants multiples of 32.
    pub fn ab(self, ecke: [i32; 2]) -> Self {
        Self { ecke: ecke.map(|k| k as f32), ..self }
    }
    pub(crate) fn klein(&self) -> bool {
        *self == Self::KLEIN
    }
    /// Fields a side, which is metres too.
    #[inline]
    pub fn n(&self) -> usize {
        1 << self.stellen
    }
    /// All fields.
    #[inline]
    pub fn felder(&self) -> usize {
        1 << (2 * self.stellen)
    }
    /// The corner with the smallest numbers.
    pub fn ecke(&self) -> Ort {
        self.ecke
    }
    /// The middle of the land. Not where the village is.
    pub fn mitte(&self) -> Ort {
        self.ecke.map(|k| k + self.n() as f32 / 2.)
    }
    #[inline]
    pub fn feld(&self, p: Ort) -> Option<usize> {
        let (i, j) = (p[0] - self.ecke[0], p[1] - self.ecke[1]);
        let n = self.n() as f32;
        (i >= 0. && j >= 0. && i < n && j < n).then(|| (j as u32 as usize) << self.stellen | i as u32 as usize)
    }
    /// The middle of a field.
    #[inline]
    pub fn ort(&self, feld: usize) -> Ort {
        let [i, j] = self.xz(feld);
        [i as f32 + self.ecke[0] + 0.5, j as f32 + self.ecke[1] + 0.5]
    }
    /// Which of the 32 by 32 squares of the land a column or row belongs to.
    #[inline]
    pub(crate) fn kachel(&self, k: usize) -> usize {
        k >> (self.stellen - 5)
    }
    /// Column and row of a field.
    #[inline]
    pub fn xz(&self, feld: usize) -> [usize; 2] {
        [feld & (self.n() - 1), feld >> self.stellen]
    }
    /// Where a corner of the fields lies, of which there is one more a side: this is how the heights are counted.
    pub fn eckpunkt(&self, k: usize) -> Ort {
        let n = self.n() + 1;
        [(k % n) as f32 + self.ecke[0], (k / n) as f32 + self.ecke[1]]
    }
    /// The eight fields around one that does not lie at the rim.
    pub(crate) fn nachbarn(&self, i: usize) -> [usize; 8] {
        let n = self.n();
        [i - n - 1, i - n, i - n + 1, i - 1, i + 1, i + n - 1, i + n, i + n + 1]
    }
    /// Metres from the corner, along both sides.
    #[inline]
    pub fn ab_ecke(&self, p: Ort) -> Ort {
        [p[0] - self.ecke[0], p[1] - self.ecke[1]]
    }
    /// Metres to the nearest rim, negative beyond it.
    pub fn zum_rand(&self, p: Ort) -> f32 {
        let n = self.n() as f32;
        self.ab_ecke(p).iter().map(|&k| k.min(n - k)).fold(f32::MAX, f32::min)
    }
    /// The nearest place at least so many metres from the rim.
    pub fn klemme(&self, p: Ort, rand: f32) -> Ort {
        [0, 1].map(|k| p[k].clamp(self.ecke[k] + rand, self.ecke[k] + self.n() as f32 - rand))
    }
    /// Which columns or rows a stretch from `a` to `b` touches, given in metres from the corner and cut off at the rim.
    pub fn spanne(&self, a: f32, b: f32) -> std::ops::RangeInclusive<usize> {
        let letzte = self.n() as f32 - 1.;
        a.clamp(0., letzte) as usize..=b.clamp(0., letzte) as usize
    }
}
/// The same as `(0..zahl).map(f).collect()`, on several cores when it is as much as a whole land.
pub(crate) fn verteilt<T: Send>(zahl: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let faeden = if zahl < 1 << 18 { 1 } else { std::thread::available_parallelism().map_or(1, |n| n.get().min(8)) };
    if faeden < 2 {
        return (0..zahl).map(f).collect();
    }
    let (teil, f) = (zahl.div_ceil(faeden), &f);
    std::thread::scope(|s| {
        let teile: Vec<_> = (0..faeden).map(|k| s.spawn(move || (k * teil..((k + 1) * teil).min(zahl)).map(f).collect::<Vec<T>>())).collect();
        teile.into_iter().flat_map(|t| t.join().unwrap()).collect()
    })
}
#[cfg(test)]
mod proben {
    use super::*;
    #[test]
    fn hin_und_zurueck() {
        for r in [Raster::KLEIN, Raster::GROSS, Raster::GROSS.ab([-300, -700])] {
            for f in (0..r.felder()).step_by(977).chain([0, r.felder() - 1]) {
                assert_eq!(r.feld(r.ort(f)), Some(f));
            }
            let [x, z] = r.ecke();
            assert_eq!(r.feld([x, z]), Some(0));
            assert_eq!(r.feld([x - 0.1, z]), None);
            assert_eq!(r.feld([x + r.n() as f32, z]), None);
            assert_eq!(r.eckpunkt(r.n() + 2), [x + 1., z + 1.]);
            assert_eq!(r.zum_rand([x + 3., z + 9.]), 3.);
            assert_eq!(serde_json::from_str::<Raster>(&serde_json::to_string(&r).unwrap()).unwrap(), r);
        }
        assert!(serde_json::from_str::<Raster>("[300,-128,-128]").is_err());
    }
}
