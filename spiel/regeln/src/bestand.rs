//! What a land has a million of, kept so that a copy of it costs nothing, and what has changed on it since somebody last looked.
use crate::{Baum, Land, Ort, Raster};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::ops::{Deref, DerefMut, Index, IndexMut};
use std::slice::SliceIndex;
use std::sync::Arc;

/// A list that copies share until one of them writes into it.
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct Geteilt<T>(Arc<Vec<T>>);
impl<T> Clone for Geteilt<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T> Default for Geteilt<T> {
    fn default() -> Self {
        Self(Arc::default())
    }
}
impl<T> From<Vec<T>> for Geteilt<T> {
    fn from(v: Vec<T>) -> Self {
        Self(Arc::new(v))
    }
}
impl<T> Deref for Geteilt<T> {
    type Target = Vec<T>;
    #[inline]
    fn deref(&self) -> &Vec<T> {
        &self.0
    }
}
impl<T: Clone> DerefMut for Geteilt<T> {
    #[inline]
    fn deref_mut(&mut self) -> &mut Vec<T> {
        Arc::make_mut(&mut self.0)
    }
}
impl<'a, T> IntoIterator for &'a Geteilt<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
impl<T: Serialize> Serialize for Geteilt<T> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(s)
    }
}
impl<'d, T: Deserialize<'d>> Deserialize<'d> for Geteilt<T> {
    fn deserialize<D: Deserializer<'d>>(d: D) -> Result<Self, D::Error> {
        Vec::deserialize(d).map(Self::from)
    }
}

/// All the trees by their numbers. Whoever wants to change one has to come through here, so none changes unnoticed.
#[derive(Clone, Default)]
pub struct Baeume {
    alle: Geteilt<Baum>,
    /// When each of them changed last.
    wann: Geteilt<u32>,
    stand: u32,
    /// When the numbers last moved.
    umbruch: u32,
}
impl From<Vec<Baum>> for Baeume {
    fn from(v: Vec<Baum>) -> Self {
        Self { wann: vec![0; v.len()].into(), alle: v.into(), stand: 0, umbruch: 0 }
    }
}
impl Deref for Baeume {
    type Target = [Baum];
    #[inline]
    fn deref(&self) -> &[Baum] {
        &self.alle
    }
}
impl<I: SliceIndex<[Baum]>> Index<I> for Baeume {
    type Output = I::Output;
    #[inline]
    fn index(&self, i: I) -> &I::Output {
        &self.alle[i]
    }
}
impl IndexMut<usize> for Baeume {
    fn index_mut(&mut self, i: usize) -> &mut Baum {
        self.merke(i);
        &mut self.alle[i]
    }
}
impl<'a> IntoIterator for &'a Baeume {
    type Item = &'a Baum;
    type IntoIter = std::slice::Iter<'a, Baum>;
    fn into_iter(self) -> Self::IntoIter {
        self.alle.iter()
    }
}
impl Extend<Baum> for Baeume {
    fn extend<I: IntoIterator<Item = Baum>>(&mut self, neu: I) {
        neu.into_iter().for_each(|b| self.push(b));
    }
}
impl Serialize for Baeume {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.alle.serialize(s)
    }
}
impl<'d> Deserialize<'d> for Baeume {
    fn deserialize<D: Deserializer<'d>>(d: D) -> Result<Self, D::Error> {
        Vec::deserialize(d).map(Self::from)
    }
}
impl Baeume {
    /// Counts up with every change.
    pub fn stand(&self) -> u32 {
        self.stand
    }
    /// The numbers of those that have changed or are new since then, in order. None: the numbers have moved, so look at all of them.
    /// That a stump grows older is no change.
    pub fn seit(&self, stand: u32) -> Option<Vec<usize>> {
        if self.umbruch > stand || stand > self.stand {
            return None;
        }
        Some(if stand == self.stand { vec![] } else { self.wann.iter().enumerate().filter(|w| *w.1 > stand).map(|w| w.0).collect() })
    }
    fn merke(&mut self, i: usize) {
        if i < self.wann.len() {
            self.stand += 1;
            self.wann[i] = self.stand;
        }
    }
    pub fn get_mut(&mut self, i: usize) -> Option<&mut Baum> {
        (i < self.len()).then(|| &mut self[i])
    }
    /// For what nobody has to be told.
    pub(crate) fn still(&mut self, i: usize) -> &mut Baum {
        &mut self.alle[i]
    }
    pub fn push(&mut self, b: Baum) {
        self.stand += 1;
        self.wann.push(self.stand);
        self.alle.push(b);
    }
    pub fn retain(&mut self, bleibt: impl FnMut(&Baum) -> bool) {
        let da: Vec<bool> = self.alle.iter().map(bleibt).collect();
        if !da.contains(&false) {
            return;
        }
        let (mut a, mut b) = (da.iter(), da.iter());
        self.alle.retain(|_| *a.next().unwrap());
        self.wann.retain(|_| *b.next().unwrap());
        self.stand += 1;
        self.umbruch = self.stand;
    }
    pub fn remove(&mut self, i: usize) -> Baum {
        self.stand += 1;
        self.umbruch = self.stand;
        self.wann.remove(i);
        self.alle.remove(i)
    }
    pub fn clear(&mut self) {
        self.retain(|_| false);
    }
}

/// Metres a side of the squares in which changes of the ground are told, counted row by row from the corner of the land.
pub const FLAECHE: usize = 32;
/// When each of these squares changed last.
#[derive(Clone, Default)]
pub(crate) struct Flaechen {
    pfade: Vec<u32>,
    erde: Vec<u32>,
}
impl Raster {
    /// Squares of `FLAECHE` metres a side of the land.
    pub fn flaechen(&self) -> usize {
        self.n() / FLAECHE
    }
    /// The square a field lies in.
    #[inline]
    pub fn flaeche(&self, feld: usize) -> usize {
        let [i, j] = self.xz(feld);
        j / FLAECHE * self.flaechen() + i / FLAECHE
    }
}
fn seit(wann: &[u32], stand: u32) -> Vec<usize> {
    wann.iter().enumerate().filter(|w| *w.1 > stand).map(|w| w.0).collect()
}
/// How worn the grass looks, in steps one can tell apart.
#[inline]
pub(crate) fn tritthell(pfad: f32) -> u8 {
    (pfad * 12.) as u8
}
impl Land {
    /// The squares where paths, gravel or paving have changed since `land.stand` was this. See `Raster::flaeche`.
    pub fn pfade_seit(&self, stand: u32) -> Vec<usize> {
        seit(&self.flaechen.pfade, stand)
    }
    /// The squares where spades have moved earth since `land.gestalt` was this.
    pub fn erde_seit(&self, gestalt: u32) -> Vec<usize> {
        seit(&self.flaechen.erde, gestalt)
    }
    /// The next `stand` will have changed this field.
    pub(crate) fn pfad_neu(&mut self, feld: usize) {
        let r = self.raster;
        self.flaechen.pfade.resize(r.flaechen().pow(2), 0);
        self.flaechen.pfade[r.flaeche(feld)] = self.stand + 1;
    }
    /// The same for all fields that look different from how they did.
    pub(crate) fn pfade_verglichen(&mut self, pfad: &Geteilt<f32>, belag: &Geteilt<u8>) {
        let r = self.raster;
        self.flaechen.pfade.resize(r.flaechen().pow(2), 0);
        // One row of a square at a time.
        let reihen = pfad.chunks(FLAECHE).zip(self.pfad.chunks(FLAECHE)).zip(belag.chunks(FLAECHE).zip(self.belag.chunks(FLAECHE)));
        for (k, ((a, b), (c, d))) in reihen.enumerate() {
            if c != d || a.iter().zip(b).fold(false, |x, (a, b)| x | (tritthell(*a) != tritthell(*b))) {
                self.flaechen.pfade[r.flaeche(k * FLAECHE)] = self.stand + 1;
            }
        }
    }
    /// Spades have been at these corners of the fields.
    pub(crate) fn erde_neu(&mut self, ecken: impl Iterator<Item = usize>) {
        let r = self.raster;
        self.gestalt += 1;
        self.flaechen.erde.resize(r.flaechen().pow(2), 0);
        for k in ecken {
            let [x, z]: Ort = r.eckpunkt(k);
            // Up to four fields hang on each of them.
            for f in [[0.5, 0.5], [-0.5, 0.5], [0.5, -0.5], [-0.5, -0.5]].into_iter().filter_map(|[a, b]| r.feld([x + a, z + b])) {
                self.flaechen.erde[r.flaeche(f)] = self.gestalt;
            }
        }
    }
}

#[cfg(test)]
mod proben {
    use super::*;
    #[test]
    fn kein_baum_aendert_sich_unbemerkt() {
        let mut b: Baeume = (0..9).map(|k| Baum::neu([k as f32, 0.], 0, 0., 0.5)).collect::<Vec<_>>().into();
        let (alt, kopie) = (b.stand(), b.clone());
        assert_eq!(b.seit(alt), Some(vec![]));
        b[4].wuchs = 0.7;
        b.get_mut(2).unwrap().gefaellt = Some(0.);
        b.still(3).arbeit = 1.;
        b.push(Baum::neu([9., 0.], 0, 0., 0.5));
        assert!(b.get_mut(77).is_none());
        assert_eq!(b.seit(alt), Some(vec![2, 4, 9]));
        assert_eq!((kopie.len(), kopie[4].wuchs), (9, 0.5), "die Kopie bleibt, wie sie war");
        let alt = b.stand();
        b.retain(|_| true);
        assert_eq!(b.seit(alt), Some(vec![]));
        b.retain(|b| b.ort[0] != 5.);
        assert_eq!((b.seit(alt), b.seit(b.stand())), (None, Some(vec![])));
        assert_eq!(b.seit(b.stand() + 1), None, "aus einem anderen Land");
    }
    #[test]
    fn die_flaechen_sagen_wo() {
        let mut l = Land::neu(1);
        let (stand, gestalt) = (l.stand, l.gestalt);
        assert!(l.pfade_seit(stand).is_empty() && l.erde_seit(gestalt).is_empty());
        (0..9).for_each(|_| l.tritt([-127.5, -127.5], 0.2));
        (0..9).for_each(|_| l.tritt([127.5, -95.5], 0.2));
        assert_eq!(l.pfade_seit(stand), [0, 15]);
        assert!(l.pfade_seit(l.stand).is_empty());
        // The corner where four squares meet.
        l.erde_neu([96 * 257 + 64].into_iter());
        assert_eq!(l.erde_seit(gestalt), [17, 18, 25, 26]);
    }
}
