//! Paints the map of a valley, beside the game.
use super::landbild::{self, Dach};
use super::*;
use crate::merk::{Merk, Merken as _};
use crate::wappen;

/// The valley from above, painted from the rules.
pub(super) fn landkarte(welt: &Welt) -> Gd<Texture2D> {
    let st = kartenstempel(welt);
    // A new sheet is painted beside the game, the old one hangs until it is dry.
    let mut maler = maler();
    let neu = maler.fertig.take();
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
        if x.1 != st && !maler.malt {
            maler.malt = true;
            let (partie, saat, land, haeuser, zeit, tuch) = (maler.partie, welt.saat, welt.land.clone(), daecher(welt), welt.jahreszeit(), wappen::farben(welt));
            std::thread::spawn(move || {
                let d = blatt(&land, &haeuser, zeit, &tuch);
                self::maler().bringt(partie, (saat, st, d));
                KARTENSTAND.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            });
        }
        x.2.clone()
    })
}
/// The territory a lord wants from us glows on every map until it is settled.
pub(super) fn gefordert(welt: &Welt) -> Option<usize> {
    welt.herrschaften.forderung.and_then(|f| f.gebiet).filter(|g| *g < welt.land.gebiete.len())
}
/// Points to a side of the glowing sheet, and how far the light reaches beyond the border.
const SCHEIN: usize = 256;
const HOF: i32 = 9;
/// A pale rim, orange inside and a glow around it: none of the lords has these colours on his land.
fn schein(land: &regeln::Land, g: usize) -> Vec<u8> {
    let gegend = Gegend::von(land);
    let punkt = |i: usize| (i as f32 + 0.5) / SCHEIN as f32;
    let innen: Vec<bool> = (0..SCHEIN * SCHEIN).map(|k| land.gebiet(gegend.im_land([punkt(k % SCHEIN), punkt(k / SCHEIN)])) == g).collect();
    // How far it is to the other side of the border.
    let weit = |k: usize| {
        let (x, y) = ((k % SCHEIN) as i32, (k / SCHEIN) as i32);
        let feld = |i: i32, j: i32| (0..SCHEIN as i32).contains(&i) && (0..SCHEIN as i32).contains(&j) && innen[j as usize * SCHEIN + i as usize];
        let nah = (-HOF..=HOF).flat_map(|j| (-HOF..=HOF).map(move |i| (i, j))).filter(|(i, j)| feld(x + i, y + j) != innen[k]);
        nah.map(|(i, j)| ((i * i + j * j) as f32).sqrt()).fold(HOF as f32 + 1., f32::min)
    };
    (0..SCHEIN * SCHEIN)
        .flat_map(|k| match (innen[k], weit(k)) {
            (true, ..3.5) => [255, 244, 190, 255],
            (true, _) => [255, 122, 16, 205],
            (false, d) => [255, 96, 8, (255. * (1. - d / (HOF as f32 + 1.)).max(0.)) as u8],
        })
        .collect()
}
/// Hangs the glow over a map this wide.
pub(super) fn leuchten(welt: &Welt, auf: &Gd<TextureRect>, px: f32) {
    thread_local! {
        static SCHON: Merk<Option<(u64, usize, Gd<Texture2D>)>> = const { Merk::neu(None) };
    }
    let Some(g) = gefordert(welt) else { return };
    let t = SCHON.with_borrow_mut(|s| {
        if s.as_ref().is_none_or(|s| (s.0, s.1) != (welt.saat, g)) {
            let d = PackedByteArray::from(schein(&welt.land, g).as_slice());
            let b = Image::create_from_data(SCHEIN as i32, SCHEIN as i32, false, image::Format::RGBA8, &d)?;
            *s = Some((welt.saat, g, ImageTexture::create_from_image(&b)?.upcast()));
        }
        s.as_ref().map(|s| s.2.clone())
    });
    let Some(t) = t else { return };
    let mut r = TextureRect::new_alloc();
    r.set_texture(&t);
    r.set_expand_mode(texture_rect::ExpandMode::IGNORE_SIZE);
    r.set_mouse_filter(MouseFilter::IGNORE);
    let mut k = r.clone();
    r.signals().tree_entered().connect(move || {
        let mut t = k.create_tween();
        t.set_loops();
        t.tween_property(&k, "self_modulate", &Color::from_rgba(1., 1., 1., 0.55).to_variant(), 0.8);
        t.tween_property(&k, "self_modulate", &Color::from_rgb(1., 1., 1.).to_variant(), 0.8);
    });
    auf.clone().add_child(&r);
    r.set_size(Vector2::splat(px));
}
fn kartenstempel(welt: &Welt) -> u64 {
    stempel(|h| {
        // Paths and clearings: in a valley one sees them grow, on a wide land only the season and what somebody did count.
        let wann = if weit(&welt.land) { (0, welt.jahreszeit()) } else { (welt.stunde() as i32 / 3, welt.tag()) };
        wann.hash(h);
        (wappen::farben(welt), welt.land.orte.fundorte.iter().filter(|f| f.stand != regeln::orte::Fundstand::Verborgen).count()).hash(h);
        welt.bauten.iter().for_each(|b| (b.id, b.art as u32, b.ort.map(f32::to_bits)).hash(h));
        welt.land.gebiete.iter().for_each(|g| (g.eigen, g.herr, g.kenntnis).hash(h));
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
    blatt(&welt.land, &daecher(welt), welt.jahreszeit(), &wappen::farben(welt))
}
/// The lands with other lords in them have a sheet of their own kind.
pub(super) fn weit(l: &regeln::Land) -> bool {
    !l.orte.sitze.is_empty()
}
fn blatt(l: &regeln::Land, haeuser: &[Dach], zeit: u32, tuch: &[[u8; 3]]) -> Vec<u8> {
    if weit(l) { mit_stufen(&landbild::male(l, haeuser, tuch, zeit), l.n()) } else { im_jahr(male_karte(l, haeuser), zeit) }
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
/// Paints beside the game.
struct Maler {
    /// The finished sheet with its valley and its state.
    fertig: Option<(u64, u64, Vec<u8>)>,
    malt: bool,
    /// Counts the villages on the table. A sheet begun for the one before is of no use, however much both have in common.
    partie: u64,
}
impl Maler {
    fn bringt(&mut self, partie: u64, blatt: (u64, u64, Vec<u8>)) {
        self.malt = false;
        if partie == self.partie {
            self.fertig = Some(blatt);
        }
    }
    fn neues_dorf(&mut self) {
        self.partie += 1;
        self.fertig = None;
    }
}
static MALER: std::sync::Mutex<Maler> = std::sync::Mutex::new(Maler { fertig: None, malt: false, partie: 0 });
fn maler() -> std::sync::MutexGuard<'static, Maler> {
    MALER.lock().unwrap_or_else(|e| e.into_inner())
}
/// Another village: its own map hangs from the first picture on.
pub fn neues_dorf() {
    maler().neues_dorf();
    KARTE_HIER.take();
}
static KARTENSTAND: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
pub(super) fn kartenstand() -> u32 {
    KARTENSTAND.load(std::sync::atomic::Ordering::Relaxed)
}
/// Points to a field: three in a valley. A wide land gets fewer: no sheet is so big that one could see more, and hanging up a new map must not
/// cost a picture.
fn feinheit(n: usize) -> f32 {
    (1024. / n as f32).min(3.)
}
pub fn als_bild(d: &[u8]) -> Gd<Texture2D> {
    // With all its smaller sizes it takes a third more than by itself.
    let seite = (d.len() as f32 / 4. * 0.75).sqrt().round() as i32;
    let b = Image::create_from_data(seite, seite, true, image::Format::RGBA8, &PackedByteArray::from(d)).unwrap();
    ImageTexture::create_from_image(&b).unwrap().upcast()
}
#[derive(Clone)]
pub(super) struct FernesTal {
    pub(super) karte: Vec<u8>,
    pub(super) name: String,
    /// Bread, wood, ore and fish, as they really lie there.
    pub(super) gaben: [(Ware, f32); 4],
}
/// Maps of valleys nobody lives in yet, painted beside the game. Only the three on the sheet count: who leafs on quickly does not pay for all he has passed.
struct Ferne<T> {
    will: Vec<u64>,
    in_arbeit: Vec<u64>,
    fertig: Vec<(u64, T)>,
}
impl<T> Ferne<T> {
    const fn neu() -> Self {
        Self { will: vec![], in_arbeit: vec![], fertig: vec![] }
    }
    /// How many more hands are needed for these.
    fn bestelle(&mut self, drei: &[u64], haende: usize) -> usize {
        self.will = drei.to_vec();
        self.fertig.retain(|f| drei.contains(&f.0));
        let offen = drei.iter().filter(|s| !self.in_arbeit.contains(s) && !self.fertig.iter().any(|f| f.0 == **s)).count();
        offen.min(haende.saturating_sub(self.in_arbeit.len()))
    }
    fn naechstes(&mut self) -> Option<u64> {
        let s = *self.will.iter().find(|s| !self.in_arbeit.contains(s) && !self.fertig.iter().any(|f| f.0 == **s))?;
        self.in_arbeit.push(s);
        Some(s)
    }
    /// None: it broke off. Then it is not tried again, or it would break off for ever.
    fn bringt(&mut self, saat: u64, was: Option<T>) {
        self.in_arbeit.retain(|s| *s != saat);
        match was {
            Some(t) if self.will.contains(&saat) => self.fertig.push((saat, t)),
            None => self.will.retain(|s| *s != saat),
            _ => {}
        }
    }
}
static FERNE: std::sync::Mutex<Ferne<FernesTal>> = std::sync::Mutex::new(Ferne::neu());
fn ferne() -> std::sync::MutexGuard<'static, Ferne<FernesTal>> {
    FERNE.lock().unwrap_or_else(|e| e.into_inner())
}
/// Has the three valleys painted; how many of them are ready.
pub fn taeler_malen(saat: u64) -> usize {
    static HAENDE: std::sync::LazyLock<usize> = std::sync::LazyLock::new(|| std::thread::available_parallelism().map_or(2, |n| n.get()).saturating_sub(1).clamp(1, 3));
    let drei = regeln::tal::Talart::angebot(saat);
    let mut f = ferne();
    // Each begins with one of its own and goes on as long as there is something to do.
    for _ in 0..f.bestelle(&drei, *HAENDE) {
        let mut dran = f.naechstes();
        std::thread::spawn(move || {
            while let Some(s) = dran {
                let t = std::panic::catch_unwind(|| male_fernes_tal(s)).ok();
                let mut f = ferne();
                f.bringt(s, t);
                dran = f.naechstes();
            }
        });
    }
    f.fertig.len()
}
fn male_fernes_tal(saat: u64) -> FernesTal {
    let w = Welt::gegruendet(saat, &regeln::gruendung::Aufbruch::vorschlag(saat));
    let karte = male_karte(&w.land, &daecher(&w));
    FernesTal { karte, name: w.land.gebiete[0].name.clone(), gaben: w.gaben() }
}
pub(super) fn fernes_tal(saat: u64) -> Option<FernesTal> {
    ferne().fertig.iter().find(|x| x.0 == saat).map(|x| x.1.clone())
}
fn daecher(w: &Welt) -> Vec<Dach> {
    let haus = w
        .bauten
        .iter()
        .chain(w.fremde_bauten().filter(|b| b.art != Art::Burg && w.land.gebiete[w.land.gebiet(b.ort)].kenntnis == regeln::orte::Kenntnis::Erkundet))
        .filter(|b| !b.zeltlager)
        .map(|b| match b.art {
            Art::Burg => (b.ort, 21., [138., 128., 118.]),
            a if a.reihe() => (b.ort, 3., [150., 140., 128.]),
            _ => (b.ort, 7.5, [190., 88., 56.]),
        });
    // A camp is a few tents around a fire.
    haus.chain(w.zelte().iter().map(|z| (z.ort, 6.5, [236., 214., 172.])))
        .chain(w.schlafplatz().map(|z| (z.0, 7.5, [204., 74., 52.])))
        .chain(w.feuerstelle().map(|f| (f.ort, 4., [244., 156., 52.])))
        .collect()
}
fn male_karte(l: &regeln::Land, haeuser: &[Dach]) -> Vec<u8> {
    let gegend = Gegend::von(l);
    let n = gegend.n;
    let gebiet: Vec<_> = (0..n * n).map(|i| l.gebiet(gegend.ort(i)) as u16).collect();
    // As thin as a pen on either sheet.
    let strich = (n / 256).max(1);
    let mut d = vec![[0u8; 3]; n * n];
    use regeln::tal::Talart::*;
    let (wiese, wasser) = match l.talart() {
        Moor => ([160., 149., 92.], [98., 122., 126.]),
        Steingrund => ([152., 168., 112.], [92., 140., 156.]),
        Weiherfeld => ([180., 182., 108.], [92., 140., 156.]),
        _ => ([166., 178., 110.], [92., 140., 156.]),
    };
    for (i, p) in d.iter_mut().enumerate() {
        let o = gegend.ort(i);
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
        let g = gebiet[i];
        let daneben = [i % n + strich < n, i / n + strich < n];
        let rand = y >= 0. && (daneben[0] && gebiet[i + strich] != g || daneben[1] && gebiet[i + strich * n] != g);
        let f = if rand {
            0.55
        } else if l.gebiete[g as usize].eigen {
            1.06
        } else {
            0.8
        } * licht.clamp(0.7, 1.3);
        *p = c.map(|x: f32| (x * f).clamp(0., 255.) as u8);
    }
    // The ground is drawn soft, trees and roofs on top of it round and sharp.
    let fein = feinheit(n);
    let seite = (n as f32 * fein) as i32;
    let feld = |i: i32, j: i32| d[(j.clamp(0, n as i32 - 1) as usize) * n + i.clamp(0, n as i32 - 1) as usize];
    let mut weich = vec![0u8; (seite * seite * 3) as usize];
    for (k, p) in weich.chunks_exact_mut(3).enumerate() {
        let (x, y) = (((k as i32 % seite) as f32 + 0.5) / fein - 0.5, ((k as i32 / seite) as f32 + 0.5) / fein - 0.5);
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
        let ([x, y], r) = (gegend.auf_der_karte(o).map(|v| v * seite as f32), r * fein / 3.);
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
    for &(ort, r, farbe) in haeuser {
        punkt(ort, [70., 38., 24.], r + 1.6);
        punkt(ort, farbe, r);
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

#[cfg(test)]
mod tests {
    use super::*;
    /// 18: leafing on twenty times began sixty valleys at once.
    #[test]
    fn wer_schnell_blaettert_laesst_nur_die_letzten_drei_malen() {
        let mut f = Ferne::<()>::neu();
        let mut haende = 0;
        for k in 0..20 {
            let neu = f.bestelle(&[k * 3, k * 3 + 1, k * 3 + 2], 3);
            (0..neu).for_each(|_| assert!(f.naechstes().is_some()));
            haende += neu;
        }
        assert_eq!((haende, f.in_arbeit.clone()), (3, vec![0, 1, 2]));
        // What was begun is finished and thrown away, then only the last three have their turn.
        let mut gemalt = vec![];
        while let Some(s) = f.in_arbeit.first().copied() {
            f.bringt(s, Some(()));
            gemalt.extend(f.naechstes());
        }
        assert_eq!((gemalt, f.fertig.len()), (vec![57, 58, 59], 3));
        // One that breaks off is not begun again and again.
        assert_eq!(f.bestelle(&[1, 2, 3], 3), 3);
        let s = f.naechstes().unwrap();
        f.bringt(s, None);
        assert_ne!(f.naechstes(), Some(s));
    }
    /// 14: the same valley, the same houses by number, the same hour, but another village.
    #[test]
    fn eine_karte_gehoert_zu_ihrem_dorf() {
        let a = Welt::neu(1);
        let mut b = a.clone();
        assert_eq!((kartenstempel(&a), crate::platzsuche::stempel(&a)), (kartenstempel(&b), crate::platzsuche::stempel(&b)));
        b.bauten.last_mut().unwrap().ort[0] += 6.;
        assert_ne!(kartenstempel(&a), kartenstempel(&b));
        assert_ne!(crate::platzsuche::stempel(&a), crate::platzsuche::stempel(&b));
        let mut m = Maler { fertig: None, malt: true, partie: 4 };
        m.neues_dorf();
        m.bringt(4, (1, 1, vec![]));
        assert!(m.fertig.is_none() && !m.malt);
        m.bringt(5, (1, 1, vec![]));
        assert!(m.fertig.is_some());
    }
}
