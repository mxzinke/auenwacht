//! What stands in the way without closing a field: bushes, trunks, and the corners of houses and sheds.
use crate::hof::Zeug;
use crate::land::{N, rauschen};
use crate::platz::{abstand_kasten, nah};
use crate::{Art, Land, Ort, Welt, Zufall, abstand};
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
pub struct Dickicht {
    anfang: Vec<u32>,
    klotz: Vec<Klotz>,
    /// For every field: does one see a bush or a trunk from it, and does one touch anything there?
    nahe: Vec<u8>,
    /// What it was made from.
    stand: u64,
    /// Which bushes no yard and no wall has swallowed.
    frei: Vec<Busch>,
    /// Which of them have not been trodden down, when the map was last looked over.
    steht: Vec<bool>,
    /// The fields each of them makes hard going.
    felder: Vec<(u32, u32)>,
    /// Troughs, benches and barrels before the houses.
    pub(crate) beiwerk: Vec<(Ort, f32, Ort)>,
}
impl Art {
    /// What the carpenters put beside the walls of a house, in its own frame: from where to where across, and along. The test `werkplaetze` holds it against the drawing.
    pub fn beiwerk(self) -> &'static [[f32; 4]] {
        match self {
            Art::Marktplatz => &[[-8.75, -6.75, 5., 7.], [7.95, 9.3, -5.2, -2.6], [-1.75, 1., -9.2, -8.3], [-1., 1.75, 8.3, 9.3], [-9., -7.75, -4.75, -3.5], [6.25, 7., 5.75, 6.5], [7.5, 9., 5.75, 6.5]],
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
const Z: usize = N / 4;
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
            Was::Busch(_) | Was::Baum(_) => {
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
        let mut wald = vec![0f32; N * N];
        for b in &self.baeume {
            let [x, z] = b.ort.map(|v| v + 127.5);
            for j in ((z - 6.) as usize)..=((z + 6.) as usize).min(N - 1) {
                for i in ((x - 6.) as usize)..=((x + 6.) as usize).min(N - 1) {
                    let d = ((i as f32 - x).powi(2) + (j as f32 - z).powi(2)) / 36.;
                    wald[j * N + i] += 0.24 * (1. - d).max(0.).powi(2);
                }
            }
        }
        let fein = |x: f32| (x * 100.).round() / 100.;
        let lager: Vec<Ort> = self.gebiete.iter().filter_map(|g| g.lager).collect();
        let mut alle = vec![];
        let mut z = Zufall(0x82e713fee14177);
        let mut setze = |p: Ort, k: f32, hoch: f32, dreh: f32| {
            if Land::feld(p).is_some() && self.y(p) > 0.3 && lager.iter().all(|&l| abstand(l, p) > 6.5 + k) {
                alle.push(Busch(p.map(fein), fein(k), fein(hoch), fein(dreh)));
            }
        };
        for i in 0..256 {
            let (x, v) = ((i / 16) as f32 * 16. - 128., (i % 16) as f32 * 16. - 128.);
            for _ in 0..15 {
                // Always the same number of throws, so that no bush moves another.
                let p = [x + z.zahl() * 16., v + z.zahl() * 16.];
                let (wurf, gross) = (z.zahl(), z.zahl());
                let neben = [0; 2].map(|_| (z.zahl() * std::f32::consts::TAU, z.zwischen(0.8, 1.3), z.zwischen(0.45, 0.8), z.zahl() * 6.28));
                let (hoch, dreh) = (z.zwischen(0.8, 1.15), z.zahl() * 6.28);
                let Some(f) = Land::feld(p) else { continue };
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
                if self.tal == 1 && (0.8..4.7).contains(&self.y(q)) && !self.ist_fels(q) && rauschen(u * 0.083, v, 336) >= 0.60 {
                    setze(q, k, hoch, dreh);
                }
            }
        }
        self.buesche = alle;
    }
    /// A bush gives way where many feet pass, and to every road.
    fn waechst(&self, p: Ort) -> bool {
        let wurf = (p[0] * 0.736 + p[1] * 0.367).rem_euclid(1.);
        let grund = |d: Ort| Land::feld([p[0] + d[0], p[1] + d[1]]);
        grund([0., 0.]).is_some_and(|f| self.pfad[f] < 0.10 + wurf * 0.16) && [[-0.9, 0.], [0.9, 0.], [0., -0.9], [0., 0.9]].into_iter().filter_map(grund).all(|f| self.belag[f] == 0)
    }
    /// The bushes that stand right now.
    pub fn gebuesch(&self) -> impl Iterator<Item = &Busch> {
        self.dickicht.frei.iter().zip(&self.dickicht.steht).filter(|b| *b.1).map(|b| b.0)
    }
    pub(crate) fn dickicht_pruefen(&mut self) {
        self.dickicht.steht = self.dickicht.frei.iter().map(|b| self.waechst(b.0)).collect();
        self.zertreten = self.dickicht.steht.iter().enumerate().filter(|b| !b.1).map(|b| b.0 as u32).collect();
    }
    /// As it was when the village was saved.
    pub(crate) fn dickicht_erinnern(&mut self, zertreten: Vec<u32>) {
        if zertreten.last().is_some_and(|&i| i as usize >= self.dickicht.steht.len()) {
            return;
        }
        self.dickicht.steht.fill(true);
        zertreten.iter().for_each(|&i| self.dickicht.steht[i as usize] = false);
        self.zertreten = zertreten;
    }
    /// Fields with a bush on them, some twice.
    pub(crate) fn buschfelder(&self) -> impl Iterator<Item = usize> {
        self.dickicht.felder.iter().filter(|f| self.dickicht.steht[f.1 as usize]).map(|f| f.0 as usize)
    }
    /// Everything of which some part may lie within `weit` of `o`, at most REICH, whether it still `steht` or not.
    fn umher(&self, o: Ort, weit: f32) -> impl Iterator<Item = &Klotz> {
        let [i, j] = o.map(|v| (((v + 128.) / 4.) as usize).min(Z - 1));
        let k = j * Z + i;
        let d = &self.dickicht;
        let teil = if d.anfang.is_empty() { 0..0 } else { d.anfang[k] as usize..d.anfang[k + 1] as usize };
        // Far off is most of it, and that is quickly seen.
        d.klotz[teil].iter().filter(move |k| nah(k.ort, o, k.weit + weit))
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
    /// In the middle of a hen house or a trough nobody plans to stand, even where the field counts as open.
    pub(crate) fn im_geraet(&self, o: Ort) -> bool {
        self.umher(o, 0.).any(|k| matches!(k.was, Was::Hof(..)) && k.abstand(o).1 < 0. && self.steht(k))
    }
    /// What stands around a spot, in words. For the measuring tools.
    pub fn umstand(&self, o: Ort) -> Vec<String> {
        self.umher(o, REICH).filter(|k| self.steht(k)).map(|k| (k.abstand(o).1, k)).filter(|(d, _)| *d < 3.).map(|(d, k)| format!("{d:.2} {k:.2?}")).collect()
    }
    /// How much a walker towards `z`, who lies `d` off in the direction `hin`, steers round bushes and trunks. And whether anything is so near that `aussen` has to look.
    pub(crate) fn umrunden(&self, o: Ort, z: Ort, [x, y]: Ort, d: f32) -> (f32, bool) {
        let feld = Land::feld(o).and_then(|f| self.dickicht.nahe.get(f)).copied().unwrap_or(0);
        let mut soll = 0f32;
        for k in self.umher(o, REICH).take_while(|_| feld & SICHT != 0) {
            let platz = k.weit + LEIB;
            let (a, b) = (k.ort[0] - o[0], k.ort[1] - o[1]);
            let (vor, quer) = (a * x + b * y, b * x - a * y);
            if vor > 0. && vor < d && quer.abs() < platz && matches!(k.was, Was::Busch(_) | Was::Baum(_)) && !nah(k.ort, z, platz) && self.steht(k) {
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
                // Rather some twigs on the sleeve than turning before them for ever.
                if !geduld && !matches!(k.was, Was::Haus(..)) {
                    continue;
                }
                let (n, d) = k.abstand(p);
                if d >= LEIB || k.abstand(z).1 < LEIB || d >= k.abstand(von).1 || !self.steht(k) {
                    continue;
                }
                klemmt = true;
                p = [p[0] + n[0] * (LEIB - d), p[1] + n[1] * (LEIB - d)];
                // Head on nobody gets anywhere: along it, towards the end that is nearer to the goal.
                let vorn = [p[0] - von[0], p[1] - von[1]];
                if vorn[0].hypot(vorn[1]) < weg * 0.6 {
                    let quer = [-n[1], n[0]];
                    let hin = (von[0] - k.ort[0]) * quer[0] + (von[1] - k.ort[1]) * quer[1];
                    let ziel = (z[0] - von[0]) * quer[0] + (z[1] - von[1]) * quer[1];
                    let s = if *seite != 0. { *seite } else if ziel.abs() > 0.6 { ziel } else { hin + 0.01 };
                    *seite = 1f32.copysign(s);
                    p = [0, 1].map(|i| von[i] + quer[i] * weg.copysign(s) + n[i] * (LEIB - k.abstand(von).1).clamp(0., weg));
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
        let baeume = self.land.baeume.iter().fold(self.adern.len() as u64, |s, b| (s ^ b.ort[0].to_bits() as u64 ^ (b.ort[1].to_bits() as u64) << 32).wrapping_mul(0x100000001b3));
        let stand = self.bauten.iter().fold(baeume, |s, b| {
            let b = [b.id as u64, b.art as u64, b.fertig() as u64 * 2 + (b.fortschritt > 0.07) as u64, b.stufe as u64, b.dreh.to_bits() as u64, b.ort[0].to_bits() as u64, b.ort[1].to_bits() as u64];
            b.into_iter().fold(s, |s, x| (s ^ x).wrapping_mul(0x100000001b3))
        });
        if self.land.dickicht.stand == stand && !self.land.dickicht.anfang.is_empty() {
            return;
        }
        let hoefe: Vec<(Ort, f32, Ort)> = self
            .bauten
            .iter()
            .flat_map(|b| {
                let m = match b.art {
                    Art::Burg => [17., 17.],
                    Art::Mauer => [b.mass()[0] + 1., 5.],
                    // Nobody lets the approach to a gate grow over.
                    Art::Tor => [b.mass()[0] + 2., 12.],
                    _ => b.mass(),
                };
                let garten = (b.art == Art::Wohnhaus).then(|| (b.garten([0., 0.]), b.dreh, [4., 6.4]));
                // Tables, benches and the row of goods before the front: nobody sits down in a bush.
                let vorn = b.art.vorbau().iter().map(|&(x, z, mass)| (b.welt([x * b.reihe(), z]), b.dreh, mass)).collect::<Vec<_>>();
                [(b.ort, b.dreh, m)].into_iter().chain(garten).chain(vorn)
            })
            .collect();
        // Thousands of bushes against hundreds of yards: first the cheap question.
        let hoefe: Vec<_> = hoefe.into_iter().map(|h| (h, (h.2[0].hypot(h.2[1]) / 2. + 1.5).powi(2))).collect();
        let steht = |b: &Busch| {
            hoefe.iter().all(|(h, weit)| (h.0[0] - b.0[0]).powi(2) + (h.0[1] - b.0[1]).powi(2) > *weit || abstand_kasten(b.0, h).1 > 1.5) && self.adern.iter().all(|a| abstand(a.ort, b.0) > 3.5)
        };
        let frei: Vec<Busch> = self.land.buesche.iter().copied().filter(steht).collect();
        let mut alle: Vec<Klotz> = frei.iter().enumerate().map(|(i, b)| Klotz { ort: b.0, weit: b.halb(), was: Was::Busch(i as u32) }).collect();
        alle.extend(self.land.baeume.iter().enumerate().map(|(i, b)| Klotz { ort: b.ort, weit: 0.28, was: Was::Baum(i as u32) }));
        let kasten = |ort: Ort, w: f32, m: Ort, was: fn(Ort, Ort) -> Was| Klotz { ort, weit: m[0].hypot(m[1]) / 2., was: was([w.sin(), w.cos()], m.map(|l| l / 2.)) };
        let mut beiwerk = vec![];
        for b in &self.bauten {
            for &[l, r, h, v] in if b.fertig() { b.art.beiwerk() } else { &[] } {
                let k = (b.welt([(l + r) / 2., (h + v) / 2.]), b.dreh, [r - l, v - h]);
                alle.push(kasten(k.0, k.1, k.2, Was::Hof));
                beiwerk.push(k);
            }
            if !b.art.offen() && !b.art.wehr() && b.fortschritt > 0.07 {
                alle.push(kasten(b.ort, b.dreh, b.mass(), Was::Haus));
            }
            for s in self.hof(b).into_iter().filter(|s| matches!(s.was, Zeug::Flechtzaun | Zeug::Lattenzaun | Zeug::Holzstoss | Zeug::Huehnerstall | Zeug::Hundehuette | Zeug::Fass | Zeug::Kiste | Zeug::Heuhaufen)) {
                alle.push(kasten(s.ort, s.dreh, s.was.mass(), Was::Hof));
            }
        }
        // Count, sum up, fill.
        let felder = |o: Ort, r: f32| {
            let [i, j] = o.map(|v| [v - r - REICH, v + r + REICH].map(|v| ((v + 128.) / 4.).clamp(0., Z as f32 - 1.) as usize));
            (j[0]..=j[1]).flat_map(move |j| (i[0]..=i[1]).map(move |i| j * Z + i))
        };
        let mut anfang = vec![0u32; Z * Z + 1];
        alle.iter().flat_map(|k| felder(k.ort, k.weit)).for_each(|f| anfang[f + 1] += 1);
        for f in 0..Z * Z {
            anfang[f + 1] += anfang[f];
        }
        let mut voll = anfang.clone();
        let mut klotz = vec![Klotz { ort: [0.; 2], weit: 0., was: Was::Baum(0) }; anfang[Z * Z] as usize];
        for &k in &alle {
            for f in felder(k.ort, k.weit) {
                klotz[voll[f] as usize] = k;
                voll[f] += 1;
            }
        }
        let mut felder = vec![];
        for (i, b) in frei.iter().enumerate() {
            let r = b.halb() + 0.25;
            let [x, z] = b.0.map(|v| [v - r, v + r].map(|v| (v + 128.).clamp(0., N as f32 - 1.) as usize));
            felder.extend((z[0]..=z[1]).flat_map(|z| (x[0]..=x[1]).map(move |x| z * N + x)).filter(|&f| nah(Land::ort(f), b.0, r)).map(|f| (f as u32, i as u32)));
        }
        let mut nahe = vec![0u8; N * N];
        for k in &alle {
            let rund = matches!(k.was, Was::Busch(_) | Was::Baum(_));
            // Half the diagonal of a field, and as far as one gets in a step.
            let (nur, r) = (LEIB + 0.45 + 0.71, k.weit + if rund { REICH } else { LEIB + 0.45 } + 0.71);
            let [x, z] = k.ort.map(|v| [v - r, v + r].map(|v| (v + 128.).clamp(0., N as f32 - 1.) as usize));
            for f in (z[0]..=z[1]).flat_map(|z| (x[0]..=x[1]).map(move |x| z * N + x)) {
                let d = k.abstand(Land::ort(f)).1;
                nahe[f] |= if rund && d < r - k.weit { SICHT } else { 0 } | if d < nur { TUCHFUEHLUNG } else { 0 };
            }
        }
        self.land.dickicht = Dickicht { anfang, klotz, nahe, stand, frei, steht: vec![], felder, beiwerk };
    }
}
