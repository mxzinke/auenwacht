//! Two questions about a finished shape take far longer than the shape itself: what of it nobody ever sees, and what lies dry under a roof.
//! The answers are kept, those for the usual houses in a file that comes with the game, all others in the player's folder.
//! The key is the shape itself, so an old answer never meets a new house. Without a shelf everything is worked out as before.
use super::*;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::OnceLock;

/// Raise it whenever `gesehen` or `gedeckt` answer differently for the same shape.
const FASSUNG: u64 = 1;
/// So many answers lie in the player's folder at most, about 40 MB.
const HOECHSTENS: usize = 4000;

struct Regal {
    /// What came with the game: where in `daten` each answer lies.
    mit: HashMap<u64, (usize, usize)>,
    daten: Vec<u8>,
    ordner: Option<PathBuf>,
}
static REGAL: OnceLock<Regal> = OnceLock::new();

/// Once, before the first house. `datei`: what `packe` wrote.
pub fn oeffne(datei: &[u8], ordner: Option<PathBuf>) {
    let zahl = |b: &[u8]| b.try_into().map(u64::from_le_bytes).unwrap_or(0);
    let mut mit = HashMap::new();
    if datei.len() >= 16 && zahl(&datei[..8]) == FASSUNG {
        let n = zahl(&datei[8..16]) as usize;
        let mut ab = 16 + n * 16;
        for e in datei[16..].chunks_exact(16).take(n) {
            let lang = zahl(&e[8..]) as usize;
            mit.insert(zahl(&e[..8]), (ab, lang));
            ab += lang;
        }
        if ab != datei.len() {
            mit.clear();
        }
    }
    let ordner = ordner.filter(|o| std::fs::create_dir_all(o).is_ok());
    if let Some(o) = &ordner
        && std::fs::read_dir(o).is_ok_and(|d| d.count() > HOECHSTENS)
    {
        let alt = std::fs::read_dir(o).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "sicht"));
        alt.for_each(|e| drop(std::fs::remove_file(e.path())));
    }
    let _ = REGAL.set(Regal { daten: if mit.is_empty() { vec![] } else { datei.to_vec() }, mit, ordner });
}
/// All answers from a player's folder in one file, to come with the game.
pub fn packe(ordner: &std::path::Path) -> Vec<u8> {
    let mut alle: Vec<(u64, Vec<u8>)> = std::fs::read_dir(ordner)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| Some((u64::from_str_radix(e.path().file_stem()?.to_str()?, 16).ok()?, std::fs::read(e.path()).ok()?)))
        .collect();
    alle.sort();
    let mut aus = [FASSUNG, alle.len() as u64].map(u64::to_le_bytes).concat();
    alle.iter().for_each(|(k, d)| aus.extend([*k, d.len() as u64].map(u64::to_le_bytes).concat()));
    alle.iter().for_each(|(_, d)| aus.extend(d));
    aus
}
/// Mac and PC differ in the last digits of a sine. So the places count only in one rough sum for each material, everything whole to the last bit.
/// Should a sum fall on the edge, the answer is merely worked out again.
fn schluessel(frage: u64, netze: &[Netz]) -> u64 {
    let mut h = 0xcbf29ce484222325u64 ^ FASSUNG << 8 ^ frage;
    let mut misch = |x: u64| h = (h ^ x).wrapping_mul(0x9e3779b97f4a7c15).rotate_left(29);
    for n in netze {
        misch(n.stoff as u64);
        misch(n.ort.len() as u64);
        misch(n.index.len() as u64);
        n.index.iter().for_each(|i| misch(*i as u64));
        let mut summe = [0f64; 3];
        for (i, p) in n.ort.iter().enumerate() {
            (0..3).for_each(|k| summe[k] += p[k] as f64 * (1. + (i % 61) as f64 * 0.137));
        }
        summe.iter().for_each(|s| misch((s + 0.37).floor() as i64 as u64));
        if frage == DECKE {
            // Which faces count as lying flat.
            misch(n.normale.iter().filter(|n| n[1] >= 0.3).count() as u64);
            // Beaten earth is asked corner by corner. Only houses with some of it needed a new answer for that.
            let erde = (0..n.uv.len()).filter(|&i| n.getreten(i)).count() as u64;
            if erde > 0 {
                misch(erde);
            }
        }
    }
    h
}
const SICHT: u64 = 1;
const DECKE: u64 = 2;
/// `lang`: so many values of 0 to 3. Runs of the same value are written as one.
fn frage(k: u64, lang: usize, rechne: impl FnOnce() -> Vec<u8>) -> Vec<u8> {
    let Some(r) = REGAL.get() else { return rechne() };
    let name = r.ordner.as_ref().map(|o| o.join(format!("{k:016x}.sicht")));
    if let Some(v) = r.mit.get(&k).and_then(|&(ab, n)| lies(&r.daten[ab..ab + n], lang)).or_else(|| lies(&std::fs::read(name.as_ref()?).ok()?, lang)) {
        return v;
    }
    let v = rechne();
    if let Some(n) = name {
        // Beside it first: another house of the same shape may be reading.
        let neben = n.with_extension(format!("{:?}.neu", std::thread::current().id()));
        if std::fs::write(&neben, schreibe(&v)).is_ok() {
            let _ = std::fs::rename(&neben, &n);
        }
    }
    v
}
fn schreibe(v: &[u8]) -> Vec<u8> {
    v.chunk_by(|a, b| a == b).flat_map(|l| l.chunks(64)).map(|l| l[0] << 6 | (l.len() - 1) as u8).collect()
}
fn lies(b: &[u8], lang: usize) -> Option<Vec<u8>> {
    let mut v = Vec::with_capacity(lang);
    for b in b {
        v.resize(v.len() + (b & 63) as usize + 1, b >> 6);
    }
    (v.len() == lang).then_some(v)
}
fn teile<T>(alle: Vec<u8>, laengen: impl Iterator<Item = usize>, aus: impl Fn(u8) -> T) -> Vec<Vec<T>> {
    let mut r = &alle[..];
    laengen
        .map(|n| {
            let (vorn, rest) = r.split_at(n);
            r = rest;
            vorn.iter().map(|v| aus(*v)).collect()
        })
        .collect()
}
/// How often each triangle covers a point of five centimetres in the views from all around: 0 never, 1 up to three times, 2 more often.
pub fn gesehen(netze: &[Netz]) -> Vec<Vec<u8>> {
    let laengen = || netze.iter().map(|n| n.index.len() / 3);
    let v = frage(schluessel(SICHT, netze), laengen().sum(), || {
        // A point of five centimetres is coarse, but no face escapes all 45 views.
        blick::gesehen(netze, 0.05).concat().into_iter().map(|n| if n > 3 { 2 } else { (n > 0) as u8 }).collect()
    });
    teile(v, laengen(), |v| v)
}
/// See `gedeckt` of the whole crate.
pub fn gedeckt(netze: &[Netz]) -> Vec<Vec<bool>> {
    let laengen = || netze.iter().map(|n| n.ort.len());
    let v = frage(schluessel(DECKE, netze), laengen().sum(), || super::gedeckt(netze).concat().into_iter().map(u8::from).collect());
    teile(v, laengen(), |v| v > 0)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn was_im_regal_liegt_ist_was_man_rechnen_wuerde() {
        let ordner = std::env::temp_dir().join(format!("auenwacht-regal-{}", std::process::id()));
        let v: Vec<u8> = (0..1000u32).map(|i| ((i / 97) % 3) as u8).collect();
        assert_eq!(lies(&schreibe(&v), v.len()).unwrap(), v);
        assert!(lies(&schreibe(&v), v.len() + 1).is_none(), "a torn file counts as none");
        let haus = |s| baue(Art::ALLE[3], s).nah;
        let (a, b) = (haus(1), haus(2));
        assert_ne!(schluessel(SICHT, &a), schluessel(SICHT, &b));
        assert_ne!(schluessel(SICHT, &a), schluessel(DECKE, &a));
        let ohne = (gesehen(&a), gedeckt(&a));
        assert!(blick::gesehen(&a, 0.05).iter().flatten().zip(ohne.0.iter().flatten()).all(|(n, s)| [0, 0, 3].iter().zip([0, 0, 1]).all(|(g, h)| (n > g) == (*s > h))));
        oeffne(&[], Some(ordner.clone()));
        assert_eq!((gesehen(&a), gedeckt(&a)), ohne);
        assert_eq!((gesehen(&a), gedeckt(&a)), ohne, "read back");
        let datei = packe(&ordner);
        assert_eq!(u64::from_le_bytes(datei[8..16].try_into().unwrap()), 2);
        let _ = std::fs::remove_dir_all(ordner);
    }
    /// The shape moves by less than any eye sees, as from one kind of computer to the next.
    #[test]
    fn die_letzte_stelle_aendert_den_schluessel_kaum_je() {
        let mut anders = 0;
        for a in Art::ALLE {
            let mut n = baue(a, 5).nah;
            let k = schluessel(SICHT, &n);
            n.iter_mut().flat_map(|n| &mut n.ort).flatten().enumerate().for_each(|(i, p)| *p += ((i * 7919 % 101) as f32 - 50.) * 1e-8);
            anders += (schluessel(SICHT, &n) != k) as usize;
        }
        println!("{anders} of {} shapes", Art::ALLE.len());
        assert!(anders * 3 < Art::ALLE.len());
    }
}
