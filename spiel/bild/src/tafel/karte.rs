//! Paints the map of a valley, beside the game.
use super::*;

/// The valley from above, painted from the rules.
pub(super) fn landkarte(welt: &Welt) -> Gd<Texture2D> {
    let st = kartenstempel(welt);
    let haeuser = |w: &Welt| w.bauten.iter().map(|b| (b.ort, b.art)).collect::<Vec<_>>();
    // A new sheet is painted beside the game, the old one hangs until it is dry.
    let mut maler = MALER.lock().unwrap_or_else(|e| e.into_inner());
    let neu = maler.0.take().filter(|x| x.0 == welt.saat);
    KARTE_HIER.with_borrow_mut(|k| {
        if let Some((saat, st, d)) = neu {
            *k = Some((saat, st, als_bild(&d)));
        }
        // The very first one was painted for the curtain, or is painted now: never a bare green sheet.
        let x = match k {
            Some(x) if x.0 == welt.saat => x,
            _ => {
                let d = BEREIT.take().filter(|b| b.0 == welt.saat && b.1 == st).map_or_else(|| karte_von(welt), |b| b.2);
                k.insert((welt.saat, st, als_bild(&d)))
            }
        };
        if x.1 != st && !maler.1 {
            maler.1 = true;
            let (saat, land, haeuser, zeit) = (welt.saat, welt.land.clone(), haeuser(welt), welt.jahreszeit());
            std::thread::spawn(move || {
                let d = im_jahr(male_karte(&land, &haeuser), zeit);
                *MALER.lock().unwrap_or_else(|e| e.into_inner()) = (Some((saat, st, d)), false);
                KARTENSTAND.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            });
        }
        x.2.clone()
    })
}
fn kartenstempel(welt: &Welt) -> u64 {
    stempel(|h| {
        (welt.stunde() as i32 / 3, welt.tag()).hash(h);
        welt.bauten.iter().for_each(|b| b.id.hash(h));
        welt.land.gebiete.iter().for_each(|g| g.eigen.hash(h));
    })
}
thread_local! {
    /// The map from the curtain, for the first picture of the little one.
    static BEREIT: RefCell<Option<(u64, u64, Vec<u8>)>> = const { RefCell::new(None) };
}
pub fn halte_bereit(welt: &Welt, d: &[u8]) {
    BEREIT.set(Some((welt.saat, kartenstempel(welt), d.to_vec())));
}
/// The map of a village that is about to be built, for the curtain before it.
pub fn karte_von(welt: &Welt) -> Vec<u8> {
    im_jahr(male_karte(&welt.land, &welt.bauten.iter().map(|b| (b.ort, b.art)).collect::<Vec<_>>()), welt.jahreszeit())
}
/// The map wears the season like the valley: gold in the woods in autumn, white over everything in winter.
fn im_jahr(mut d: Vec<u8>, zeit: u32) -> Vec<u8> {
    for p in d.as_chunks_mut::<4>().0 {
        let [r, g, b, _] = p.map(|x| x as f32);
        let hell = (r * 0.3 + g * 0.55 + b * 0.15) / 255.;
        // How green it is: meadow and wood, not roofs, paths, rock or water.
        let gruen = ((g - r.max(b)) / 14.).clamp(0., 1.);
        let (ziel, wieviel) = match zeit {
            2 => ([255. * (0.55 + 0.55 * hell), 255. * (0.18 + 0.78 * hell), 255. * (0.03 + 0.42 * hell)], gruen * (0.85 - 0.75 * hell).max(0.15)),
            3 if b > r + 20. && b > g => ([190., 212., 226.], 0.6),
            3 => ([255. * (0.30 + 0.72 * hell), 255. * (0.33 + 0.72 * hell), 255. * (0.40 + 0.70 * hell)], 0.3 + 0.62 * gruen),
            _ => return d,
        };
        for (x, z) in p.iter_mut().zip(ziel) {
            *x = (*x as f32 + (z - *x as f32) * wieviel).clamp(0., 255.) as u8;
        }
    }
    d
}
/// The finished sheet with its valley and its state, and whether somebody is painting.
static MALER: std::sync::Mutex<(Option<(u64, u64, Vec<u8>)>, bool)> = std::sync::Mutex::new((None, false));
static KARTENSTAND: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
pub(super) fn kartenstand() -> u32 {
    KARTENSTAND.load(std::sync::atomic::Ordering::Relaxed)
}
/// Side of the painted map in points, three for each field.
const KARTENSEITE: i32 = regeln::land::N as i32 * 3;
pub fn als_bild(d: &[u8]) -> Gd<Texture2D> {
    let b = Image::create_from_data(KARTENSEITE, KARTENSEITE, true, image::Format::RGBA8, &PackedByteArray::from(d)).unwrap();
    ImageTexture::create_from_image(&b).unwrap().upcast()
}
/// Maps of valleys nobody lives in yet, painted beside the game.
static FERNE: std::sync::Mutex<Vec<(u64, Option<FernesTal>)>> = std::sync::Mutex::new(Vec::new());
#[derive(Clone)]
pub(super) struct FernesTal {
    pub(super) karte: Vec<u8>,
    pub(super) name: String,
    /// Bread, wood, ore and fish, as they really lie there.
    pub(super) gaben: [(Ware, f32); 4],
}
/// Has the three valleys painted; how many of them are ready.
pub fn taeler_malen(saat: u64) -> usize {
    let mut f = FERNE.lock().unwrap_or_else(|e| e.into_inner());
    let drei = regeln::tal::Talart::angebot(saat);
    for s in drei {
        if !f.iter().any(|x| x.0 == s) {
            f.push((s, None));
            std::thread::spawn(move || {
                let w = Welt::neu(s);
                let karte = male_karte(&w.land, &w.bauten.iter().map(|b| (b.ort, b.art)).collect::<Vec<_>>());
                let d = FernesTal { karte, name: w.land.gebiete[0].name.clone(), gaben: w.gaben() };
                if let Some(x) = FERNE.lock().unwrap_or_else(|e| e.into_inner()).iter_mut().find(|x| x.0 == s) {
                    x.1 = Some(d);
                }
            });
        }
    }
    if f.len() > 12 {
        f.retain(|x| drei.contains(&x.0) || x.1.is_none());
    }
    f.iter().filter(|x| drei.contains(&x.0) && x.1.is_some()).count()
}
pub(super) fn fernes_tal(saat: u64) -> Option<FernesTal> {
    FERNE.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|x| x.0 == saat).and_then(|x| x.1.clone())
}
fn male_karte(l: &regeln::Land, haeuser: &[(Ort, Art)]) -> Vec<u8> {
    let n = regeln::land::N;
    let mut d = vec![[0u8; 3]; n * n];
    use regeln::tal::Talart::*;
    let (wiese, wasser) = match l.talart() {
        Moor => ([160., 149., 92.], [98., 122., 126.]),
        Steingrund => ([152., 168., 112.], [92., 140., 156.]),
        Weiherfeld => ([180., 182., 108.], [92., 140., 156.]),
        _ => ([166., 178., 110.], [92., 140., 156.]),
    };
    for (i, p) in d.iter_mut().enumerate() {
        let o = regeln::Land::ort(i);
        let (y, r) = (l.y(o), l.y([o[0] + 1.5, o[1] + 1.5]));
        let licht = 1. + (y - r) * 0.28;
        let c = if l.furt(o) {
            [196., 182., 140.]
        } else if y < 0. || l.im_bach(o) {
            wasser
        } else if l.fels[i] {
            [158., 150., 138.]
        } else if l.belag[i] == 2 {
            [226., 206., 164.]
        } else if l.belag[i] > 0 || l.pfad[i] > 0.4 {
            [205., 172., 120.]
        } else {
            wiese
        };
        let g = l.gebiet(o);
        let rand = y >= 0. && [[1., 0.], [0., 1.]].iter().any(|d| l.gebiet([o[0] + d[0], o[1] + d[1]]) != g);
        let f = if rand {
            0.55
        } else if l.gebiete[g].eigen {
            1.06
        } else {
            0.8
        } * licht.clamp(0.7, 1.3);
        *p = c.map(|x: f32| (x * f).clamp(0., 255.) as u8);
    }
    // The ground is drawn soft, trees and roofs on top of it round and sharp.
    const G: usize = 3;
    let seite = KARTENSEITE;
    let feld = |i: i32, j: i32| d[(j.clamp(0, n as i32 - 1) as usize) * n + i.clamp(0, n as i32 - 1) as usize];
    let mut weich = vec![0u8; (seite * seite * 3) as usize];
    for (k, p) in weich.chunks_exact_mut(3).enumerate() {
        let (x, y) = (((k as i32 % seite) as f32 + 0.5) / G as f32 - 0.5, ((k as i32 / seite) as f32 + 0.5) / G as f32 - 0.5);
        let (i, j) = (x.floor(), y.floor());
        let (u, v) = (x - i, y - j);
        let e = [feld(i as i32, j as i32), feld(i as i32 + 1, j as i32), feld(i as i32, j as i32 + 1), feld(i as i32 + 1, j as i32 + 1)];
        for q in 0..3 {
            let w = |k: usize| e[k][q] as f32;
            p[q] = ((w(0) * (1. - u) + w(1) * u) * (1. - v) + (w(2) * (1. - u) + w(3) * u) * v) as u8;
        }
    }
    let mut d = weich;
    let mut punkt = |o: Ort, c: [f32; 3], r: f32| {
        let (x, y) = ((o[0] + n as f32 / 2.) * G as f32, (o[1] + n as f32 / 2.) * G as f32);
        let w = r.ceil() as i32 + 1;
        for j in (y as i32 - w).max(0)..(y as i32 + w + 1).min(seite) {
            for i in (x as i32 - w).max(0)..(x as i32 + w + 1).min(seite) {
                let (dx, dy) = (i as f32 + 0.5 - x, j as f32 + 0.5 - y);
                let a = (r + 0.5 - dx.hypot(dy)).clamp(0., 1.);
                if a > 0. {
                    // Lit from the upper left, like everything else.
                    let l = 1. - 0.22 * (dx + dy) / r;
                    let k = ((j * seite + i) * 3) as usize;
                    for q in 0..3 {
                        d[k + q] = (d[k + q] as f32 * (1. - a) + (c[q] * l).clamp(0., 255.) * a) as u8;
                    }
                }
            }
        }
    };
    for b in l.baeume.iter().filter(|b| b.reif()) {
        punkt(b.ort, if b.form > 2 { [62., 94., 60.] } else { [98., 128., 62.] }, 4.6);
    }
    for &(ort, art) in haeuser {
        let burg = art == Art::Burg;
        let r = if burg {
            21.
        } else if art.reihe() {
            3.
        } else {
            7.5
        };
        punkt(ort, [70., 38., 24.], r + 1.6);
        punkt(
            ort,
            if burg {
                [138., 128., 118.]
            } else if art.reihe() {
                [150., 140., 128.]
            } else {
                [190., 88., 56.]
            },
            r,
        );
    }
    mit_stufen(&d, seite as usize)
}
/// The picture as the graphics card wants it, with all its smaller sizes, so that nothing is left to do in the game.
fn mit_stufen(d: &[u8], seite: usize) -> Vec<u8> {
    let mut aus = Vec::with_capacity(seite * seite * 16 / 3 + 16);
    d.as_chunks::<3>().0.iter().for_each(|p| aus.extend([p[0], p[1], p[2], 255]));
    let (mut von, mut s) = (0, seite);
    while s > 1 {
        let (klein, ende) = (s / 2, aus.len());
        for y in 0..klein {
            for x in 0..klein {
                for q in 0..4 {
                    let p = |i: usize, j: usize| aus[von + ((2 * y + j) * s + 2 * x + i) * 4 + q] as u32;
                    let m = (p(0, 0) + p(1, 0) + p(0, 1) + p(1, 1) + 2) / 4;
                    aus.push(m as u8);
                }
            }
        }
        (von, s) = (ende, klein);
    }
    aus
}
