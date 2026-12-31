//! What stands in the way without closing a field: bushes, trunks, and the corners of houses and sheds.
use crate::bestand::Geteilt;
use crate::hof::Zeug;
use crate::land::rauschen;
use crate::platz::{abstand_kasten, nah};
use crate::{Art, Bau, Land, Ort, Welt, Zufall, abstand};
use serde::{Deserialize, Serialize};

/// Where a bush grows, how wide it is, how high against that, and which way it faces.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Busch(pub Ort, pub f32, pub f32, pub f32);

impl Busch {
    /// The twigs outside of this only brush against a sleeve.
    pub fn halb(&self) -> f32 {
        self.1 * 0.8
    }
}
#[derive(Clone, Copy, Debug)]
enum Was {
    Busch(u32),
    Baum(u32),
    Stumpf,
    /// Sine and cosine of the way it faces, and half its size.
    Haus(Ort, Ort),
    /// Fences, sheds and barrels.
    Hof(Ort, Ort),
}
#[derive(Clone, Copy, Debug)]
struct Klotz {
    ort: Ort,
    /// Nothing of it lies further from the middle.
    weit: f32,
    was: Was,
}
/// In cells of four metres everything that stands within REICH of them.
#[derive(Clone, Default)]
struct Zellen {
    anfang: Geteilt<u32>,
    klotz: Geteilt<Klotz>,
}
/// The bushes never move, a tree comes or goes now and then, and something is always being built: each keeps to itself.
#[derive(Clone, Default)]
pub struct Dickicht {
    busch: Zellen,
    baum: Zellen,
    bau: Zellen,
    /// For every field: may one see a bush or a trunk from it, and does one touch anything there?
    nahe: Geteilt<u8>,
    /// What `nahe` says about the bushes alone, and together with the trunks.
    rund: [Geteilt<u8>; 2],
    /// Which bushes that was.
    alle: Geteilt<Busch>,
    /// What it was made from: the trees, the yards, and how far the houses are.
    baeume: u64,
    hoefe: u64,
    stand: u64,
    /// Which bushes no yard and no wall has swallowed.
    frei: Geteilt<bool>,
    /// Which of them have not been trodden down either, when the map was last looked over.
    steht: Geteilt<bool>,
    /// The fields each bush makes hard going.
    felder: Geteilt<(u32, u32)>,
    /// Troughs, benches and barrels before the houses.
    pub(crate) beiwerk: Vec<(Ort, f32, Ort)>,
}
impl Art {
    /// What the carpenters put beside the walls of a house, in its own frame: from where to where across, and along. The test `werkplaetze` holds it against the drawing.
    pub fn beiwerk(self) -> &'static [[f32; 4]] {
        match self {
            Art::Marktplatz => &[
                [-8.75, -6.75, 5., 7.],
                [7.95, 9.3, -5.2, -2.6],
                [-1.75, 1., -9.2, -8.3],
                [-1., 1.75, 8.3, 9.3],
                [-9., -7.75, -4.75, -3.5],
                [6.25, 7., 5.75, 6.5],
                [7.5, 9., 5.75, 6.5],
            ],
            Art::Braukeller => &[[1.6, 2.7, 3.8, 4.45]],
            Art::Schmiede => &[[-2.5, -1.5, 3.8, 4.45]],
            Art::Backstube => &[[-2.7, -1., 3.8, 4.45], [-2.7, -0.25, 2.4, 3.6], [1.1, 2.5, 2., 3.]],
            Art::Salzerei => &[[-2.2, -0.75, 3.05, 3.7]],
            Art::Saege => &[[-2.2, -0.75, 3.3, 3.95]],
            Art::Weide => &[[2.6, 4.9, 3.1, 3.9]],
            Art::Acker => &[[3., 4.5, 2.3, 3.]],
            _ => &[],
        }
    }
}
impl Bau {
    pub fn beiwerk(&self) -> &'static [[f32; 4]] {
        if self.eckturm() { &[[1.9, 4.25, 2.8, 5.4]] } else { self.art.beiwerk() }
    }
}
/// So far one looks ahead for bushes and trunks.
const REICH: f32 = 1.6 + LEIB;
const LEIB: f32 = 0.2;
const SICHT: u8 = 1;
const TUCHFUEHLUNG: u8 = 2;

impl Klotz {
    /// The way out of it and how far away it is, negative inside.
    fn abstand(&self, p: Ort) -> (Ort, f32) {
        let d = [p[0] - self.ort[0], p[1] - self.ort[1]];
        match self.was {
            Was::Busch(_) | Was::Baum(_) | Was::Stumpf => {
                let l = d[0].hypot(d[1]).max(0.001);
                (d.map(|x| x / l), l - self.weit)
            }
            Was::Haus(w, h) | Was::Hof(w, h) => crate::platz::kasten_abstand(d, w, h),
        }
    }
}
impl Land {
    /// The hem of the wood is thick with bushes, a few stand under the trees, on the rock and in the open.
    pub(crate) fn buesche_neu(&mut self) {
        // Overlapping crowns make a wood, wherever trees ever stood.
        let n = self.n();
        let mut wald = vec![0f32; self.felder()];
        for b in &self.baeume {
            let [x, z] = self.raster.ab_ecke(b.ort).map(|v| v - 0.5);
            for j in ((z - 6.) as usize)..=((z + 6.) as usize).min(n - 1) {
                for i in ((x - 6.) as usize)..=((x + 6.) as usize).min(n - 1) {
                    let d = ((i as f32 - x).powi(2) + (j as f32 - z).powi(2)) / 36.;
                    wald[j * n + i] += 0.24 * (1. - d).max(0.).powi(2);
                }
            }
        }
        let fein = |x: f32| (x * 100.).round() / 100.;
        let lager: Vec<Ort> = self.gebiete.iter().filter_map(|g| g.lager).collect();
        let hecken = self.talart() == crate::tal::Talart::Weiherfeld;
        let mut alle = vec![];
        let mut z = Zufall(0x82e713fee14177);
        let mut setze = |p: Ort, k: f32, hoch: f32, dreh: f32| {
            if self.feld(p).is_some() && self.y(p) > 0.3 && lager.iter().all(|&l| abstand(l, p) > 6.5 + k) {
                alle.push(Busch(p.map(fein), fein(k), fein(hoch), fein(dreh)));
            }
        };
        let (ecke, reihen) = (self.raster.ecke(), n / 16);
        for i in 0..reihen * reihen {
            let (x, v) = ((i / reihen) as f32 * 16. + ecke[0], (i % reihen) as f32 * 16. + ecke[1]);
            for _ in 0..15 {
                // Always the same number of throws, so that no bush moves another.
                let p = [x + z.zahl() * 16., v + z.zahl() * 16.];
                let (wurf, gross) = (z.zahl(), z.zahl());
                let neben = [0; 2].map(|_| (z.zahl() * std::f32::consts::TAU, z.zwischen(0.8, 1.3), z.zwischen(0.45, 0.8), z.zahl() * 6.28));
                let (hoch, dreh) = (z.zwischen(0.8, 1.15), z.zahl() * 6.28);
                let Some(f) = self.feld(p) else { continue };
                let (dicht, von, bis) = if self.fels[f] {
                    (0.33, 0.5, 0.9)
                } else if self.y(p) < 0.62 || self.bach.get(f).is_some_and(|b| *b > 60) {
                    continue;
                } else if wald[f] > 0.45 {
                    (0.46, 0.55, 1.1)
                } else if wald[f] > 0.10 {
                    (0.98, 0.7, 1.55)
                } else if rauschen(p[0] * 0.28, p[1] * 0.28, 417) > 0.5 {
                    (0.14, 0.7, 1.45)
                } else {
                    continue;
                };
                if wurf > dicht {
                    continue;
                }
                let k = von + (bis - von) * gross;
                setze(p, k, hoch, dreh);
                for (a, weit, r, dreh) in neben {
                    setze([p[0] + a.sin() * k * weit, p[1] + a.cos() * k * weit], k * r, 1., dreh);
                }
            }
            // Broken field boundaries follow the contours between the ponds.
            for l in 0..15 {
                let u = x + l as f32 * (16. / 15.);
                let w = v + 8. + (u * 0.093 + v).sin() * 2.2 + v.sin() * 2.35 + z.zwischen(-0.6, 0.6);
                let (k, hoch, dreh) = (z.zwischen(0.55, 1.45), z.zwischen(0.9, 1.3), z.zahl() * 6.28);
                let q = [u, w];
                if hecken && (0.8..4.7).contains(&self.y(q)) && !self.ist_fels(q) && rauschen(u * 0.083, v, 336) >= 0.60 {
                    setze(q, k, hoch, dreh);
                }
            }
        }
        self.buesche = alle.into();
    }
    /// A bush gives way where many feet pass, and to every road.
    fn waechst(&self, p: Ort) -> bool {
        let wurf = (p[0] * 0.736 + p[1] * 0.367).rem_euclid(1.);
        let grund = |d: Ort| self.feld([p[0] + d[0], p[1] + d[1]]);
        grund([0., 0.]).is_some_and(|f| self.pfad[f] < 0.10 + wurf * 0.16)
            && [[-0.9, 0.], [0.9, 0.], [0., -0.9], [0., 0.9]].into_iter().filter_map(grund).all(|f| self.belag[f] == 0)
    }
    /// The bushes that stand right now.
    pub fn gebuesch(&self) -> impl Iterator<Item = &Busch> {
        self.buesche.iter().zip(&self.dickicht.steht).filter(|b| *b.1).map(|b| b.0)
    }
    pub(crate) fn dickicht_pruefen(&mut self) {
        let steht = crate::raster::verteilt_ab(self.buesche.len(), 1 << 15, |i| self.dickicht.frei[i] && self.waechst(self.buesche[i].0));
        // Counted without those that are swallowed for good.
        self.zertreten = self.dickicht.frei.iter().zip(&steht).filter(|b| *b.0).enumerate().filter(|b| !b.1.1).map(|b| b.0 as u32).collect();
        self.dickicht.steht = steht.into();
    }
    /// As it was when the village was saved.
    pub(crate) fn dickicht_erinnern(&mut self, zertreten: Vec<u32>) {
        let frei: Vec<usize> = (0..self.dickicht.frei.len()).filter(|&i| self.dickicht.frei[i]).collect();
        if zertreten.iter().any(|&i| i as usize >= frei.len()) {
            return;
        }
        let mut steht = self.dickicht.frei.to_vec();
        zertreten.iter().for_each(|&i| steht[frei[i as usize]] = false);
        self.dickicht.steht = steht.into();
        self.zertreten = zertreten;
    }
    /// Fields with a bush on them, some twice.
    pub(crate) fn buschfelder(&self) -> impl Iterator<Item = usize> {
        self.dickicht.felder.iter().filter(|f| self.dickicht.steht[f.1 as usize]).map(|f| f.0 as usize)
    }
    /// Everything of which some part may lie within `weit` of `o`, at most REICH, whether it still `steht` or not.
    fn umher(&self, o: Ort, weit: f32) -> impl Iterator<Item = &Klotz> {
        let seite = self.n() / 4;
        let [i, j] = self.raster.ab_ecke(o).map(|v| ((v / 4.) as usize).min(seite - 1));
        let k = j * seite + i;
        let d = &self.dickicht;
        let teil = move |z: &'_ Zellen| if z.anfang.is_empty() { 0..0 } else { z.anfang[k] as usize..z.anfang[k + 1] as usize };
        // Far off is most of it, and that is quickly seen.
        [&d.busch, &d.baum, &d.bau].into_iter().flat_map(move |z| &z.klotz[teil(z)]).filter(move |k| nah(k.ort, o, k.weit + weit))
    }
    fn steht(&self, k: &Klotz) -> bool {
        match k.was {
            Was::Busch(i) => self.dickicht.steht[i as usize],
            Was::Baum(i) => self.baeume.get(i as usize).is_some_and(|b| b.gefaellt.is_none() && b.wuchs > 0.5),
            _ => true,
        }
    }
    /// How wide the bush is somebody stands in here.
    pub fn im_busch(&self, o: Ort) -> Option<f32> {
        self.umher(o, 0.).filter(|k| self.steht(k)).find_map(|k| (matches!(k.was, Was::Busch(_)) && abstand(k.ort, o) < k.weit * 0.8).then_some(k.weit * 2.))
    }
    /// Does a bush reach within `r` metres, at most REICH, of this spot?
    pub(crate) fn busch_nah(&self, o: Ort, r: f32) -> bool {
        self.umher(o, r).any(|k| matches!(k.was, Was::Busch(_)) && self.steht(k))
    }
    /// Does anything that stands, a bush, a trunk, a fence or a wall, leave less than `r` metres here, at most REICH?
    pub fn im_weg(&self, o: Ort, r: f32) -> bool {
        self.umher(o, r).any(|k| self.steht(k) && k.abstand(o).1 < r)
    }
    /// In the middle of a hen house or a trough nobody plans to stand, even where the field counts as open.
    pub(crate) fn im_geraet(&self, o: Ort) -> bool {
        self.umher(o, 0.).any(|k| matches!(k.was, Was::Hof(..)) && k.abstand(o).1 < 0. && self.steht(k))
    }
    /// Is it a bush, a fence, a shed or a barrel that leaves little room here?
    pub(crate) fn am_geraet(&self, o: Ort) -> bool {
        self.umher(o, 0.8).any(|k| !matches!(k.was, Was::Haus(..)) && self.steht(k) && k.abstand(o).1 < 0.8)
    }
    /// What stands around a spot, in words. For the measuring tools.
    pub fn umstand(&self, o: Ort) -> Vec<String> {
        self.umher(o, REICH).filter(|k| self.steht(k)).map(|k| (k.abstand(o).1, k)).filter(|(d, _)| *d < 3.).map(|(d, k)| format!("{d:.2} {k:.2?}")).collect()
    }
    /// Closer than `weit` to the bark of a tree: the spot right before it on the same side.
    pub(crate) fn aus_dem_stamm(&self, o: Ort, weit: f32) -> Option<Ort> {
        let k = self.umher(o, weit).find(|k| matches!(k.was, Was::Baum(_) | Was::Stumpf) && k.abstand(o).1 < weit && self.steht(k))?;
        let (n, d) = k.abstand(o);
        // Right in the heart of it every side is as good.
        let n = if n == [0.; 2] { [1., 0.] } else { n };
        Some([0, 1].map(|i| o[i] + n[i] * (weit + 0.02 - d)))
    }
    /// How much a walker towards `z`, who lies `d` off in the direction `hin`, steers round bushes and trunks. And whether anything is so near that `aussen` has to look.
    pub(crate) fn umrunden(&self, o: Ort, z: Ort, [x, y]: Ort, d: f32) -> (f32, bool) {
        let feld = self.feld(o).and_then(|f| self.dickicht.nahe.get(f)).copied().unwrap_or(0);
        let mut soll = 0f32;
        for k in self.umher(o, REICH).take_while(|_| feld & SICHT != 0) {
            let platz = k.weit + LEIB;
            let (a, b) = (k.ort[0] - o[0], k.ort[1] - o[1]);
            let (vor, quer) = (a * x + b * y, b * x - a * y);
            if vor > 0. && vor < d && quer.abs() < platz && matches!(k.was, Was::Busch(_) | Was::Baum(_) | Was::Stumpf) && !nah(k.ort, z, platz) && self.steht(k) {
                let stoss = if quer <= 0.02 { platz + quer } else { quer - platz } * 1.6 / ((vor - platz).max(0.) + 0.6);
                if stoss.abs() > soll.abs() {
                    soll = stoss;
                }
            }
        }
        (soll, feld & TUCHFUEHLUNG != 0)
    }
    /// The step from `von` to `p`, led along whatever it would go into. Whoever is in there already may leave, and whoever has to work in there gets there.
    /// `seite` keeps to the way round once chosen.
    pub(crate) fn aussen(&self, von: Ort, mut p: Ort, z: Ort, seite: &mut f32, geduld: bool) -> Ort {
        let weg = abstand(von, p);
        let mut halt: Option<Ort> = None;
        for _ in 0..3 {
            let mut klemmt = false;
            for k in self.umher(von, LEIB + weg) {
                let stamm = matches!(k.was, Was::Baum(_) | Was::Stumpf);
                // Rather some twigs on the sleeve than turning before them for ever. A trunk has no twigs.
                if !geduld && !stamm && !matches!(k.was, Was::Haus(..)) {
                    continue;
                }
                let (n, d) = k.abstand(p);
                // Whoever wants to stand close to a trunk still does not walk through it.
                let ziel = k.abstand(z).1;
                let leib = if stamm { LEIB.min(ziel - 0.02) } else { LEIB };
                if d >= leib || ziel < leib || leib <= 0. || d >= k.abstand(von).1 || !self.steht(k) {
                    continue;
                }
                klemmt = true;
                p = [p[0] + n[0] * (leib - d), p[1] + n[1] * (leib - d)];
                // Head on nobody gets anywhere: along it, towards the end that is nearer to the goal.
                let vorn = [p[0] - von[0], p[1] - von[1]];
                if vorn[0].hypot(vorn[1]) < weg * 0.6 {
                    let quer = [-n[1], n[0]];
                    let hin = (von[0] - k.ort[0]) * quer[0] + (von[1] - k.ort[1]) * quer[1];
                    let ziel = (z[0] - von[0]) * quer[0] + (z[1] - von[1]) * quer[1];
                    let s = if *seite != 0. {
                        *seite
                    } else if ziel.abs() > 0.6 {
                        ziel
                    } else {
                        hin + 0.01
                    };
                    *seite = 1f32.copysign(s);
                    p = [0, 1].map(|i| von[i] + quer[i] * weg.copysign(s) + n[i] * (leib - k.abstand(von).1).clamp(0., weg));
                    // Wedged between two of them.
                    if halt.is_some_and(|h| h[0] * quer[0] * s.signum() + h[1] * quer[1] * s.signum() < -0.5) {
                        *seite = -*seite;
                        return von;
                    }
                    halt = Some(quer.map(|q| q * s.signum()));
                }
            }
            if !klemmt {
                break;
            }
        }
        let l = abstand(von, p);
        if l > weg { [0, 1].map(|k| von[k] + (p[k] - von[k]) * weg / l) } else { p }
    }
}
impl Welt {
    /// After every change of walls and yards.
    pub(crate) fn dickicht_neu(&mut self) {
        if self.land.buesche.is_empty() {
            self.land.buesche_neu();
        }
        // Mostly only a stall has moved. Trees are known by their number, and a rotten stump moves all after it.
        let misch = |s: u64, x: u64| (s ^ x).wrapping_mul(0x100000001b3);
        let baeume = self.land.baeume.iter().fold(self.land.baeume.len() as u64, |s, b| {
            let ort = b.ort[0].to_bits() as u64 ^ (b.ort[1].to_bits() as u64) << 32;
            misch(s, ort ^ b.gefaellt.is_some() as u64 ^ ((b.stumpf.is_some() as u64) << 1))
        });
        let grund = |s: u64, b: &crate::Bau| {
            [b.id as u64, b.art as u64, b.stufe as u64, b.dreh.to_bits() as u64, b.ort[0].to_bits() as u64, b.ort[1].to_bits() as u64, b.saat].into_iter().fold(s, misch)
        };
        let hoefe = self.bauten.iter().filter(|b| !b.zeltlager).fold(self.adern.len() as u64, grund);
        let stand = self.bauten.iter().fold(misch(hoefe, baeume), |s, b| misch(s, b.fertig() as u64 * 2 + (b.fortschritt() > 0.07 && !b.burg_ohne_mauer()) as u64));
        let mut d = std::mem::take(&mut self.land.dickicht);
        let neu = d.busch.anfang.is_empty() || !d.alle.dasselbe(&self.land.buesche);
        if d.stand == stand && !neu {
            self.land.dickicht = d;
            return;
        }
        let raster = self.land.raster;
        if neu {
            d.alle = self.land.buesche.clone();
            let kloetze: Vec<Klotz> = d.alle.iter().enumerate().map(|(i, b)| Klotz { ort: b.0, weit: b.halb(), was: Was::Busch(i as u32) }).collect();
            d.busch = Zellen::neu(raster, &kloetze);
            let mut rund = vec![0u8; raster.felder()];
            kloetze.iter().for_each(|k| k.male(raster, &mut rund));
            d.rund[0] = rund.into();
            let mut felder = vec![];
            for (i, b) in d.alle.iter().enumerate() {
                let r = b.halb() + 0.25;
                let [x, z] = raster.ab_ecke(b.0).map(|v| raster.spanne(v - r, v + r));
                felder.extend(z.flat_map(|z| x.clone().map(move |x| z * raster.n() + x)).filter(|&f| nah(raster.ort(f), b.0, r)).map(|f| (f as u32, i as u32)));
            }
            d.felder = felder.into();
        }
        if neu || d.baeume != baeume {
            let mut kloetze = Vec::with_capacity(self.land.baeume.len());
            for (i, b) in self.land.baeume.iter().enumerate() {
                if b.gefaellt.is_none() {
                    kloetze.push(Klotz { ort: b.ort, weit: 0.28, was: Was::Baum(i as u32) });
                }
                // The old stump stays beside the sapling. Leave room for the flare at the roots and the hem of a skirt.
                if let Some(alt) = b.gefaellt.map(|_| b).or(b.stumpf.as_deref()).filter(|a| !a.setzling()) {
                    kloetze.push(Klotz { ort: alt.ort, weit: alt.dicke() + 0.16, was: Was::Stumpf });
                }
            }
            d.baum = Zellen::neu(raster, &kloetze);
            let mut rund = d.rund[0].to_vec();
            kloetze.iter().for_each(|k| k.male(raster, &mut rund));
            d.rund[1] = rund.into();
        }
        if neu || d.hoefe != hoefe {
            d.frei = self.freie_buesche().into();
        }
        let kasten = |ort: Ort, w: f32, m: Ort, was: fn(Ort, Ort) -> Was| Klotz { ort, weit: m[0].hypot(m[1]) / 2., was: was([w.sin(), w.cos()], m.map(|l| l / 2.)) };
        let mut kloetze = vec![];
        d.beiwerk.clear();
        for b in self.bauten.iter().filter(|b| !b.zeltlager) {
            for &[l, r, h, v] in if b.fertig() { b.beiwerk() } else { &[] } {
                let k = (b.welt([(l + r) / 2., (h + v) / 2.]), b.dreh, [r - l, v - h]);
                kloetze.push(kasten(k.0, k.1, k.2, Was::Hof));
                d.beiwerk.push(k);
            }
            if !b.art.offen() && !b.art.wehr() && b.fortschritt() > 0.07 && !b.burg_ohne_mauer() {
                kloetze.push(kasten(b.ort, b.dreh, b.mass(), Was::Haus));
            }
            for s in self.hof(b).into_iter().filter(|s| {
                matches!(s.was, Zeug::Flechtzaun | Zeug::Lattenzaun | Zeug::Holzstoss | Zeug::Huehnerstall | Zeug::Hundehuette | Zeug::Fass | Zeug::Kiste | Zeug::Heuhaufen)
            }) {
                kloetze.push(kasten(s.ort, s.dreh, s.was.mass(), Was::Hof));
            }
        }
        d.bau = Zellen::neu(raster, &kloetze);
        let mut nahe = d.rund[1].to_vec();
        kloetze.iter().for_each(|k| k.male(raster, &mut nahe));
        d.nahe = nahe.into();
        (d.baeume, d.hoefe, d.stand) = (baeume, hoefe, stand);
        self.land.dickicht = d;
    }
    /// Which bushes neither a yard nor a wall has swallowed.
    fn freie_buesche(&self) -> Vec<bool> {
        let hoefe: Vec<(Ort, f32, Ort)> = self
            .bauten
            .iter()
            .filter(|b| !b.zeltlager)
            .flat_map(|b| {
                let m = match b.art {
                    // Inside its round wall nothing grows wild.
                    Art::Burg => [22., 22.],
                    Art::Mauer => [b.mass()[0] + 1., 5.],
                    // Nobody lets the approach to a gate grow over.
                    Art::Tor => [b.mass()[0] + 2., 12.],
                    _ => b.mass(),
                };
                let garten = b.hat_garten().then(|| (b.garten([0., 0.]), b.dreh, [4., 6.4]));
                // Tables, benches and the row of goods before the front: nobody sits down in a bush.
                let vorn = b.art.vorbau().iter().map(|&(x, z, mass)| (b.welt([x * b.reihe(), z]), b.dreh, mass)).collect::<Vec<_>>();
                [(b.ort, b.dreh, m)].into_iter().chain(garten).chain(vorn)
            })
            .collect();
        // Thousands of bushes against hundreds of yards: first the cheap question.
        let hoefe: Vec<_> = hoefe.into_iter().map(|h| (h, (h.2[0].hypot(h.2[1]) / 2. + 1.5).powi(2))).collect();
        // Which yards come near each square of sixteen metres.
        let (raster, reihen) = (self.land.raster, self.land.n() / 16);
        let kachel = |v: f32| (v / 16.).clamp(0., reihen as f32 - 1.) as usize;
        let mut nahbei: Vec<Vec<usize>> = vec![vec![]; reihen * reihen];
        for (i, (h, weit)) in hoefe.iter().enumerate() {
            let [x, z] = raster.ab_ecke(h.0).map(|v| [v - weit.sqrt(), v + weit.sqrt()].map(kachel));
            (z[0]..=z[1]).flat_map(|z| (x[0]..=x[1]).map(move |x| z * reihen + x)).for_each(|k| nahbei[k].push(i));
        }
        let steht = |b: &Busch| {
            let [x, z] = raster.ab_ecke(b.0).map(kachel);
            nahbei[z * reihen + x].iter().map(|&i| &hoefe[i]).all(|(h, weit)| (h.0[0] - b.0[0]).powi(2) + (h.0[1] - b.0[1]).powi(2) > *weit || abstand_kasten(b.0, h).1 > 1.5)
                && self.adern.iter().all(|a| abstand(a.ort, b.0) > 3.5)
        };
        self.land.buesche.iter().map(steht).collect()
    }
}
impl Klotz {
    /// Marks the fields from which it is seen or touched.
    fn male(&self, raster: crate::Raster, nahe: &mut [u8]) {
        let n = raster.n();
        let rund = matches!(self.was, Was::Busch(_) | Was::Baum(_) | Was::Stumpf);
        // Half the diagonal of a field, and as far as one gets in a step.
        let (nur, r) = (LEIB + 0.45 + 0.71, self.weit + if rund { REICH } else { LEIB + 0.45 } + 0.71);
        let [x, z] = raster.ab_ecke(self.ort).map(|v| [v - r, v + r].map(|v| v.clamp(0., n as f32 - 1.) as usize));
        if rund {
            // Thousands of them: without a root.
            let (weit, eng) = (r * r, (self.weit + nur).powi(2));
            for j in z[0]..=z[1] {
                let o = raster.ort(j * n + x[0]);
                let (a, b) = (o[0] - self.ort[0], (o[1] - self.ort[1]).powi(2));
                for (i, n) in nahe[j * n + x[0]..=j * n + x[1]].iter_mut().enumerate() {
                    let d = (a + i as f32).powi(2) + b;
                    *n |= (d < weit) as u8 * SICHT | (d < eng) as u8 * TUCHFUEHLUNG;
                }
            }
            return;
        }
        for f in (z[0]..=z[1]).flat_map(|z| (x[0]..=x[1]).map(move |x| z * n + x)) {
            nahe[f] |= if self.abstand(raster.ort(f)).1 < nur { TUCHFUEHLUNG } else { 0 };
        }
    }
}
impl Zellen {
    /// Count, sum up, fill.
    fn neu(raster: crate::Raster, alle: &[Klotz]) -> Self {
        let (seite, zellen) = (raster.n() / 4, raster.felder() / 16);
        let felder = |k: &Klotz| {
            let [i, j] = raster.ab_ecke(k.ort).map(|v| [v - k.weit - REICH, v + k.weit + REICH].map(|v| (v / 4.).clamp(0., seite as f32 - 1.) as usize));
            (j[0]..=j[1]).flat_map(move |j| (i[0]..=i[1]).map(move |i| j * seite + i))
        };
        let mut anfang = vec![0u32; zellen + 1];
        alle.iter().flat_map(felder).for_each(|f| anfang[f + 1] += 1);
        for f in 0..zellen {
            anfang[f + 1] += anfang[f];
        }
        let mut voll = anfang.clone();
        let mut klotz = vec![Klotz { ort: [0.; 2], weit: 0., was: Was::Baum(0) }; anfang[zellen] as usize];
        for k in alle {
            for f in felder(k) {
                klotz[voll[f] as usize] = *k;
                voll[f] += 1;
            }
        }
        Self { anfang: anfang.into(), klotz: klotz.into() }
    }
}

#[test]
fn gemerktes_dickicht_ist_wie_neu() {
    let mut w = Welt::neu(2);
    let platz = |w: &Welt| {
        (0..900)
            .map(|i| (14. + (i as f32).sqrt() * 1.5, i as f32 * 2.399))
            .map(|(r, v)| [r * v.sin(), r * v.cos()])
            .find(|&o| w.bauten.iter().all(|b| abstand(b.ort, o) > 14.) && (-3..=3).all(|k| (-3..=3).all(|q| w.karte_frei([o[0] + k as f32, o[1] + q as f32]))))
            .unwrap()
    };
    for (i, art) in [Art::Lager, Art::Wohnhaus, Art::Forsthuette, Art::Wohnhaus].into_iter().enumerate() {
        let id = w.stelle_hin(art, platz(&w), 0.);
        for stand in [0., 0.5, 1.] {
            w.bau_mut(id).unwrap().stelle_bau(stand, None);
            if stand == 0.5 {
                w.land.baeume[i * 7].gefaellt = Some(0.);
                w.land.baeume.remove(i * 11 + 3);
            }
            w.dickicht_neu();
            let alt = std::mem::take(&mut w.land.dickicht);
            w.dickicht_neu();
            let neu = &w.land.dickicht;
            assert!(
                alt.nahe == neu.nahe
                    && [&alt.busch, &alt.baum, &alt.bau].map(|z| &z.anfang) == [&neu.busch, &neu.baum, &neu.bau].map(|z| &z.anfang)
                    && alt.felder == neu.felder
                    && alt.frei == neu.frei,
                "{art:?} {stand}"
            );
        }
    }
}
