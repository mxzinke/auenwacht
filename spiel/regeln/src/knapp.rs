//! How a whole land is written into a save: a million heights as text, and still only a few megabytes. Nothing is lost on the way.
//! The small valleys are written as plain lists, as they always were. Both can be read.
use crate::Baum;
use crate::bestand::{Baeume, Geteilt};
use crate::dickicht::Busch;
use crate::weg::Karte;
use serde::de::{Error, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::marker::PhantomData;

/// Longer lists than any small valley has are written short.
const LANG: usize = 257 * 257;
/// Heights of a whole land are whole parts of a metre, or they would take three times the room.
pub(crate) const HOEHENSTUFE: f32 = 512.;
/// Places, turns and sizes of what grows there.
pub(crate) const FEIN: f32 = 100.;
const ZIFFERN: &[u8; 64] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz-_";

#[derive(Default)]
struct Schreiber(String);
impl Schreiber {
    /// Five bits to a digit, the lowest first. The sixth says that there is more to come.
    fn zahl(&mut self, mut z: u32) {
        while z > 31 {
            self.0.push(ZIFFERN[(z & 31 | 32) as usize] as char);
            z >>= 5;
        }
        self.0.push(ZIFFERN[z as usize] as char);
    }
    /// As so many parts of `teile` more than the one before it, or bit by bit if it is no whole number of them.
    fn bruch(&mut self, x: f32, teile: f32, vorher: &mut i32) {
        let q = (x * teile).round() as i32;
        if q.abs() < 1 << 24 && (q as f32 / teile).to_bits() == x.to_bits() {
            let d = q.wrapping_sub(*vorher);
            self.zahl((d << 1 ^ d >> 31) as u32 + 1);
        } else {
            self.zahl(0);
            self.zahl(x.to_bits());
        }
        *vorher = q.clamp(-1 << 24, 1 << 24);
    }
}
struct Leser<'a>(std::slice::Iter<'a, u8>);
impl Leser<'_> {
    fn zahl(&mut self) -> Option<u32> {
        let (mut z, mut stelle) = (0u32, 0);
        loop {
            let k = match *self.0.next()? {
                c @ b'0'..=b'9' => c - b'0',
                c @ b'A'..=b'Z' => c - b'A' + 10,
                c @ b'a'..=b'z' => c - b'a' + 36,
                b'-' => 62,
                b'_' => 63,
                _ => return None,
            } as u32;
            z |= (k & 31).checked_shl(stelle)?;
            stelle += 5;
            if k < 32 {
                return Some(z);
            }
        }
    }
    fn bruch(&mut self, teile: f32, vorher: &mut i32) -> Option<f32> {
        let x = match self.zahl()? {
            0 => {
                let x = f32::from_bits(self.zahl()?);
                *vorher = ((x * teile).round() as i32).clamp(-1 << 24, 1 << 24);
                x
            }
            z => {
                let z = z - 1;
                *vorher = vorher.wrapping_add((z >> 1) as i32 ^ -((z & 1) as i32));
                *vorher as f32 / teile
            }
        };
        Some(x)
    }
    fn am_ende(&self) -> bool {
        self.0.len() == 0
    }
}
/// What can be written both ways.
trait Knapp: Sized {
    fn schreiben(v: &[Self], s: &mut Schreiber);
    fn lesen(l: &mut Leser) -> Option<Vec<Self>>;
}
/// As many as the widest land has corners. A broken save asks for more.
const ALLE: usize = 1025 * 1025;
impl Knapp for f32 {
    /// How worn the paths are: how many are not at all, then one that is.
    fn schreiben(v: &[f32], s: &mut Schreiber) {
        let mut leer = 0;
        for x in v {
            if x.to_bits() == 0 {
                leer += 1;
                continue;
            }
            s.zahl(std::mem::take(&mut leer));
            s.zahl(x.to_bits());
        }
        s.zahl(leer);
    }
    fn lesen(l: &mut Leser) -> Option<Vec<f32>> {
        let mut v = vec![];
        loop {
            let leer = l.zahl()? as usize;
            v.resize(Some(v.len() + leer).filter(|n| *n <= ALLE)?, 0.);
            if l.am_ende() {
                return Some(v);
            }
            v.push(f32::from_bits(l.zahl()?));
        }
    }
}
/// The same over and over: what, and how often.
fn laeufe<T: Copy + PartialEq>(v: &[T], als: impl Fn(T) -> u32, s: &mut Schreiber) {
    for c in v.chunk_by(|a, b| a == b) {
        s.zahl(als(c[0]));
        s.zahl(c.len() as u32);
    }
}
fn aus_laeufen<T: Clone>(l: &mut Leser, als: impl Fn(u32) -> Option<T>) -> Option<Vec<T>> {
    let mut v = vec![];
    while !l.am_ende() {
        let was = als(l.zahl()?)?;
        v.resize(Some(v.len() + l.zahl()? as usize).filter(|n| *n <= ALLE)?, was);
    }
    Some(v)
}
impl Knapp for bool {
    fn schreiben(v: &[bool], s: &mut Schreiber) {
        laeufe(v, |b| b as u32, s);
    }
    fn lesen(l: &mut Leser) -> Option<Vec<bool>> {
        aus_laeufen(l, |z| Some(z == 1))
    }
}
impl Knapp for u8 {
    fn schreiben(v: &[u8], s: &mut Schreiber) {
        laeufe(v, |b| b as u32, s);
    }
    fn lesen(l: &mut Leser) -> Option<Vec<u8>> {
        aus_laeufen(l, |z| u8::try_from(z).ok())
    }
}
impl Knapp for Busch {
    fn schreiben(v: &[Busch], s: &mut Schreiber) {
        let mut vor = [0; 2];
        for b in v {
            s.bruch(b.0[0], FEIN, &mut vor[0]);
            s.bruch(b.0[1], FEIN, &mut vor[1]);
            [b.1, b.2, b.3].into_iter().for_each(|x| s.bruch(x, FEIN, &mut 0));
        }
    }
    fn lesen(l: &mut Leser) -> Option<Vec<Busch>> {
        let (mut v, mut vor) = (vec![], [0; 2]);
        while !l.am_ende() {
            let ort = [l.bruch(FEIN, &mut vor[0])?, l.bruch(FEIN, &mut vor[1])?];
            v.push(Busch(ort, l.bruch(FEIN, &mut 0)?, l.bruch(FEIN, &mut 0)?, l.bruch(FEIN, &mut 0)?));
        }
        Some(v)
    }
}
fn baum(b: &Baum, s: &mut Schreiber, vor: &mut [i32; 2]) {
    s.bruch(b.ort[0], FEIN, &mut vor[0]);
    s.bruch(b.ort[1], FEIN, &mut vor[1]);
    // Most of them just stand there.
    let mehr = b.gefaellt.is_some() || b.sturz != 0. || b.arbeit != crate::land::laengst() || b.stumpf.is_some();
    s.zahl((b.form as u32) << 1 | mehr as u32);
    s.bruch(b.dreh, FEIN, &mut 0);
    s.bruch(b.wuchs, FEIN, &mut 0);
    if mehr {
        s.zahl(b.gefaellt.is_some() as u32 | (b.stumpf.is_some() as u32) << 1);
        [b.gefaellt.unwrap_or(0.), b.sturz, b.arbeit].into_iter().for_each(|x| s.bruch(x, FEIN, &mut 0));
        b.stumpf.iter().for_each(|b| baum(b, s, vor));
    }
}
fn aus_baum(l: &mut Leser, vor: &mut [i32; 2], tief: u8) -> Option<Baum> {
    let ort = [l.bruch(FEIN, &mut vor[0])?, l.bruch(FEIN, &mut vor[1])?];
    let form = l.zahl()?;
    let mut b = Baum::neu(ort, u8::try_from(form >> 1).ok()?, l.bruch(FEIN, &mut 0)?, l.bruch(FEIN, &mut 0)?);
    if form & 1 == 1 {
        let was = l.zahl()?;
        let gefaellt = l.bruch(FEIN, &mut 0)?;
        (b.gefaellt, b.sturz, b.arbeit) = ((was & 1 == 1).then_some(gefaellt), l.bruch(FEIN, &mut 0)?, l.bruch(FEIN, &mut 0)?);
        if was & 2 == 2 {
            b.stumpf = Some(Box::new(aus_baum(l, vor, tief.checked_sub(1)?)?));
        }
    }
    Some(b)
}
impl Knapp for Baum {
    fn schreiben(v: &[Baum], s: &mut Schreiber) {
        let mut vor = [0; 2];
        v.iter().for_each(|b| baum(b, s, &mut vor));
    }
    fn lesen(l: &mut Leser) -> Option<Vec<Baum>> {
        let (mut v, mut vor) = (vec![], [0; 2]);
        while !l.am_ende() {
            v.push(aus_baum(l, &mut vor, 4)?);
        }
        Some(v)
    }
}
/// Either the plain list or the short text.
struct Beides<T>(PhantomData<T>);
impl<'d, T: Deserialize<'d> + Knapp> Visitor<'d> for Beides<T> {
    type Value = Vec<T>;
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("a list, or the short text of one")
    }
    fn visit_seq<A: SeqAccess<'d>>(self, mut a: A) -> Result<Vec<T>, A::Error> {
        let mut v = vec![];
        while let Some(x) = a.next_element()? {
            v.push(x);
        }
        Ok(v)
    }
    fn visit_str<E: Error>(self, t: &str) -> Result<Vec<T>, E> {
        T::lesen(&mut Leser(t.as_bytes().iter())).ok_or_else(|| E::custom("a short text that breaks off"))
    }
}
fn schreibe<T: Serialize + Knapp, S: Serializer>(v: &[T], kurz: bool, s: S) -> Result<S::Ok, S::Error> {
    if !kurz {
        return v.serialize(s);
    }
    let mut t = Schreiber::default();
    T::schreiben(v, &mut t);
    s.serialize_str(&t.0)
}
/// For the lists with one entry a field.
pub(crate) mod felder {
    use super::*;
    #[allow(private_bounds)]
    pub fn serialize<T: Serialize + Knapp, S: Serializer>(v: &Geteilt<T>, s: S) -> Result<S::Ok, S::Error> {
        schreibe(v, v.len() > LANG, s)
    }
    #[allow(private_bounds)]
    pub fn deserialize<'d, T: Deserialize<'d> + Knapp, D: Deserializer<'d>>(d: D) -> Result<Geteilt<T>, D::Error> {
        d.deserialize_any(Beides(PhantomData)).map(Geteilt::from)
    }
}
/// Gravel and paving. Saves from before the gravel know only paved or not.
pub(crate) mod belag {
    pub use super::felder::serialize;
    use super::*;
    struct Feld(u8);
    impl<'d> Deserialize<'d> for Feld {
        fn deserialize<D: Deserializer<'d>>(d: D) -> Result<Self, D::Error> {
            #[derive(Deserialize)]
            #[serde(untagged)]
            enum Wie {
                Alt(bool),
                Neu(u8),
            }
            Ok(Self(match Wie::deserialize(d)? {
                Wie::Alt(b) => b as u8 * 2,
                Wie::Neu(n) => n,
            }))
        }
    }
    impl Knapp for Feld {
        fn schreiben(_: &[Self], _: &mut Schreiber) {}
        fn lesen(l: &mut Leser) -> Option<Vec<Self>> {
            Some(u8::lesen(l)?.into_iter().map(Self).collect())
        }
    }
    pub fn deserialize<'d, D: Deserializer<'d>>(d: D) -> Result<Geteilt<u8>, D::Error> {
        let v: Vec<Feld> = d.deserialize_any(Beides(PhantomData))?;
        Ok(v.into_iter().map(|f| f.0).collect::<Vec<_>>().into())
    }
}
/// What stands on the land is always more than in a valley, or it does not matter.
pub(crate) mod buesche {
    use super::*;
    pub fn serialize<S: Serializer>(v: &Geteilt<Busch>, s: S) -> Result<S::Ok, S::Error> {
        schreibe(v, v.len() > 20_000, s)
    }
    pub fn deserialize<'d, D: Deserializer<'d>>(d: D) -> Result<Geteilt<Busch>, D::Error> {
        d.deserialize_any(Beides(PhantomData)).map(Geteilt::from)
    }
}
impl Serialize for Baeume {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        schreibe(self, self.len() > 6_000, s)
    }
}
impl<'d> Deserialize<'d> for Baeume {
    fn deserialize<D: Deserializer<'d>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(Beides(PhantomData)).map(Self::from)
    }
}
/// Each height against the slope that leads up to it.
pub(crate) mod hoehen {
    use super::*;
    struct Hoehe(f32);
    impl<'d> Deserialize<'d> for Hoehe {
        fn deserialize<D: Deserializer<'d>>(d: D) -> Result<Self, D::Error> {
            f32::deserialize(d).map(Self)
        }
    }
    fn erwartet(q: &[i32], k: usize, n: usize) -> i32 {
        match (k % n, k / n) {
            (0, 0) => 0,
            (_, 0) => q[k - 1],
            (0, _) => q[k - n],
            _ => q[k - 1].wrapping_add(q[k - n]).wrapping_sub(q[k - n - 1]),
        }
    }
    impl Knapp for Hoehe {
        fn schreiben(v: &[Self], s: &mut Schreiber) {
            let (n, mut q) = (v.len().isqrt(), Vec::with_capacity(v.len()));
            for (k, h) in v.iter().enumerate() {
                let mut x = erwartet(&q, k, n);
                s.bruch(h.0, HOEHENSTUFE, &mut x);
                q.push(x);
            }
        }
        fn lesen(l: &mut Leser) -> Option<Vec<Self>> {
            // A row is as long as there are rows: only the longest land is written like this.
            let (n, mut q, mut v) = (1025, vec![], vec![]);
            while !l.am_ende() {
                let mut x = erwartet(&q, q.len(), n);
                v.push(Hoehe(l.bruch(HOEHENSTUFE, &mut x)?));
                q.push(x);
            }
            Some(v)
        }
    }
    pub fn serialize<S: Serializer>(v: &Geteilt<f32>, s: S) -> Result<S::Ok, S::Error> {
        if v.len() <= LANG {
            return v.as_slice().serialize(s);
        }
        let mut t = Schreiber::default();
        Hoehe::schreiben(&v.iter().map(|h| Hoehe(*h)).collect::<Vec<_>>(), &mut t);
        s.serialize_str(&t.0)
    }
    pub fn deserialize<'d, D: Deserializer<'d>>(d: D) -> Result<Geteilt<f32>, D::Error> {
        let v: Vec<Hoehe> = d.deserialize_any(Beides(PhantomData))?;
        Ok(v.into_iter().map(|h| h.0).collect::<Vec<_>>().into())
    }
}
/// The map of the ways: two hex digits a field, or in a whole land how much dearer it is than the field before.
pub(crate) mod karte {
    use super::*;
    const KURZ: char = '~';
    pub fn serialize<S: Serializer>(k: &Karte, s: S) -> Result<S::Ok, S::Error> {
        if k.kosten.len() <= LANG {
            let ziffer = |z: u8| char::from_digit(z as u32, 16).unwrap();
            return s.serialize_str(&k.kosten.iter().flat_map(|k| [ziffer(k >> 4), ziffer(k & 15)]).collect::<String>());
        }
        let (mut t, mut vor) = (Schreiber(KURZ.into()), 0);
        for c in k.kosten.chunk_by(|a, b| a == b) {
            // Where nobody walks nobody walks for a long way.
            if c[0] == 0 {
                t.zahl(0);
                t.zahl(c.len() as u32);
                continue;
            }
            for &x in c {
                let d = x as i32 - vor;
                t.zahl((d << 1 ^ d >> 31) as u32 + 1);
                vor = x as i32;
            }
        }
        s.serialize_str(&t.0)
    }
    pub fn deserialize<'d, D: Deserializer<'d>>(d: D) -> Result<Karte, D::Error> {
        let t = String::deserialize(d)?;
        let kosten = if let Some(t) = t.strip_prefix(KURZ) {
            let (mut l, mut v, mut vor) = (Leser(t.as_bytes().iter()), vec![], 0i32);
            // What cannot be read is made anew, nobody loses his village over it.
            while let Some(z) = l.zahl() {
                match z {
                    0 => v.resize((v.len() + l.zahl().unwrap_or(0) as usize).min(ALLE), 0),
                    z => {
                        let z = z - 1;
                        vor += (z >> 1) as i32 ^ -((z & 1) as i32);
                        v.push(vor as u8);
                    }
                }
            }
            v
        } else {
            let z = |b: u8| (b as char).to_digit(16).unwrap_or(0) as u8;
            t.as_bytes().chunks(2).map(|p| z(p[0]) << 4 | p.get(1).map_or(0, |b| z(*b))).collect()
        };
        Ok(Karte::gemerkt(kosten))
    }
}

#[cfg(test)]
mod proben {
    use super::*;
    fn hin_und_zurueck<T: Knapp>(v: &[T]) -> Vec<T> {
        let mut s = Schreiber::default();
        T::schreiben(v, &mut s);
        T::lesen(&mut Leser(s.0.as_bytes().iter())).unwrap()
    }
    #[test]
    fn nichts_geht_verloren() {
        let pfad = [0., 0., 0.7, 1., 0., f32::MIN_POSITIVE, -0., 0., 0.];
        assert_eq!(hin_und_zurueck(&pfad).map_bits(), pfad.to_vec().map_bits());
        assert_eq!(hin_und_zurueck(&[true, true, false, true]), [true, true, false, true]);
        assert_eq!(hin_und_zurueck(&[0u8, 0, 2, 2, 2, 255]), [0, 0, 2, 2, 2, 255]);
        let mut alt = Baum::neu([-3.21, 511.99], 3, 6.28, 0.123456);
        (alt.gefaellt, alt.sturz, alt.arbeit) = (Some(12.345), 1.1, 3.);
        let mut jung = Baum::neu([1. / 3., -500.], 4, 0., 1.);
        jung.beerben(Baum::neu([0.5, -500.2], 4, 0.2, 0.12));
        let v = [alt, Baum::neu([7.5, 7.51], 0, 1., 1.), jung];
        let text = |v: &[Baum]| serde_json::to_string(v).unwrap();
        assert_eq!(text(&hin_und_zurueck(&v)), text(&v));
        let b = [Busch([-1.23, 4.56], 0.78, 1.15, 6.28), Busch([-1.2, 1. / 7.], 0.7, 1., 0.)];
        assert_eq!(format!("{:?}", hin_und_zurueck(&b)), format!("{b:?}"));
    }
    trait Bits {
        fn map_bits(self) -> Vec<u32>;
    }
    impl Bits for Vec<f32> {
        fn map_bits(self) -> Vec<u32> {
            self.into_iter().map(f32::to_bits).collect()
        }
    }
    #[test]
    fn hoehen_und_wege_eines_ganzen_landes() {
        #[derive(Serialize, Deserialize)]
        struct Stand {
            #[serde(with = "hoehen")]
            h: Geteilt<f32>,
            #[serde(with = "karte")]
            k: Karte,
        }
        let h: Vec<f32> = (0..1025 * 1025)
            .map(|k| if k % 977 == 5 { k as f32 / 7. } else { ((k % 1025) as f32 * 0.3).sin() * 9. * 512. }.round() / if k % 977 == 5 { 7. } else { 512. })
            .collect();
        let kosten: Vec<u8> = (0..1 << 20).map(|k| if k % 5000 < 1200 { 0 } else { 12 + (k % 31) as u8 * ((k / 999) % 8) as u8 }).collect();
        let s = Stand { h: h.clone().into(), k: Karte::gemerkt(kosten.clone()) };
        let text = serde_json::to_string(&s).unwrap();
        let da: Stand = serde_json::from_str(&text).unwrap();
        assert!(da.h.to_vec().map_bits() == h.map_bits() && *da.k.kosten == kosten);
        // Torn off in the middle it says so.
        assert!(serde_json::from_str::<Stand>(&text.replacen("\",\"k\"", "x\",\"k\"", 1)).is_err());
    }
}
