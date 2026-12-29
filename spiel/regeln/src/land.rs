//! The valley: heights, water, rock, trees, and how worn the grass is.
use crate::bestand::{Baeume, FLAECHE, Flaechen, Geteilt, tritthell};
use crate::raster::verteilt;
use crate::tal::{GRUNDTAELER, Riss, Talart, Wesen};
use crate::{Ort, Raster, Zufall, abstand};
use serde::{Deserialize, Serialize};

/// Fields a side of the small valleys. How wide a land really is it says itself, see `Land::n`.
pub const N: usize = 256;
/// What a tree grows in a day; from 0.6 on it is ripe.
pub const ZUWACHS: f32 = 0.035;
/// How big a tree must be for the axe, and how big a sapling is.
pub const REIF: f32 = 0.6;
pub const SETZLING: f32 = 0.25;

#[derive(Clone, Serialize, Deserialize)]
pub struct Baum {
    pub ort: Ort,
    /// 0 beech, 1 oak, 2 birch, 3 fir, 4 spruce.
    pub form: u8,
    pub dreh: f32,
    /// 0 a sapling, 1 a grown tree.
    pub wuchs: f32,
    /// Seconds since it was felled; stays a stump for a while.
    pub gefaellt: Option<f32>,
    /// The angle it fell towards.
    pub sturz: f32,
    /// Seconds of work the lying tree still takes; below zero the seconds since that was done.
    #[serde(default = "laengst")]
    pub arbeit: f32,
    /// The stump of the one before it, it rots away while this one grows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stumpf: Option<Box<Baum>>,
}
/// So many seconds after the last stroke the brushwood of a felled tree has rotted away.
pub const REISIG: f32 = 300.;
/// So long ago that no brushwood is left of it.
pub fn laengst() -> f32 {
    -REISIG
}
/// From one stroke of the axe on the lying tree to the next, and how far into the first it bites.
pub const HIEB: f32 = 2.35;
pub const BISS: f32 = 1.02;
/// Length of a log.
pub const LANG: f32 = 2.4;
/// So far around their fire the robbers have felled everything: tents, loot and sparks need room.
pub const LAGERPLATZ: f32 = 7.5;
/// How far the branches of a grown tree reach.
pub const KRONE: f32 = 2.6;
/// When it has grown to this the stump beside it is gone.
pub const STUMPF_WEG: f32 = 0.5;
impl Baum {
    pub fn neu(ort: Ort, form: u8, dreh: f32, wuchs: f32) -> Self {
        Self { ort, form, dreh, wuchs, gefaellt: None, sturz: 0., arbeit: laengst(), stumpf: None }
    }
    /// What the forester carries to this place. Kind and turn follow from the place, so that the picture knows them on the way.
    pub fn setzling_fuer(ort: Ort) -> Self {
        let [x, y] = ort.map(|v| v.to_bits() as i32);
        Self::neu(ort, (wuerfel(x, y, 5) * 4.999) as u8, wuerfel(x, y, 6) * std::f32::consts::TAU, SETZLING)
    }
    /// The next one grows beside the stump and not out of it.
    pub fn beerben(&mut self, jung: Baum) {
        let alt = std::mem::replace(self, jung);
        self.stumpf = Some(Box::new(Baum { stumpf: None, ..alt }));
    }
    /// How far from the middle of the stump there is ground for a young tree.
    pub fn daneben(&self) -> f32 {
        self.dicke() * 1.5 + 0.35
    }
    /// Loads of timber in it.
    pub fn stamm(&self) -> u16 {
        (self.wuchs > 0.5) as u16 + (self.wuchs > 0.85) as u16
    }
    /// Strokes at each place along the lying tree, from the butt to the top.
    pub fn hiebe(&self) -> &'static [u8] {
        [&[1][..], &[4], &[3, 2]][self.stamm() as usize]
    }
    /// Where the axe has gone through each place: seconds since the work began.
    pub fn abschnitte(&self) -> impl Iterator<Item = f32> {
        self.hiebe().iter().scan(0., |t, &n| {
            *t += n as f32 * HIEB - 0.75;
            Some(*t)
        })
    }
    /// All the work a lying tree takes: off with the boughs, then into logs.
    pub fn muehe(&self) -> f32 {
        self.abschnitte().last().unwrap()
    }
    /// The logs of a felled tree still wait for the axe.
    pub fn liegt(&self) -> bool {
        self.gefaellt.is_some() && self.arbeit > 0.
    }
    /// A place on the lying trunk, metres from the stump.
    pub fn am_stamm(&self, r: f32) -> Ort {
        [self.ort[0] + r * self.sturz.sin(), self.ort[1] + r * self.sturz.cos()]
    }
    /// How far the butt jumps off the stump.
    pub fn absprung(&self) -> f32 {
        0.5 * (0.16 + 0.84 * self.wuchs)
    }
    /// The middle of the i-th log.
    pub fn stueck(&self, i: u16) -> Ort {
        self.am_stamm(self.absprung() + LANG / 2. + (LANG + 0.05) * i as f32)
    }
    /// Half the thickness where the axe goes in.
    pub fn dicke(&self) -> f32 {
        let jung = ((self.wuchs - 0.25) / 0.35).clamp(0., 1.);
        [0.37, 0.5, 0.21, 0.265, 0.24][self.form.min(4) as usize] * (0.16 + 0.84 * self.wuchs) * (0.27 + 0.73 * jung)
    }
    /// How far from the middle of a trunk so thick one stands to strike its flank. The edge comes in from the right.
    pub fn hiebweite(dicke: f32) -> f32 {
        1.01 + ((dicke - 0.04).powi(2) - 0.011).max(0.).sqrt()
    }
    /// Nothing for an axe yet: it is dug out, roots and all.
    pub fn setzling(&self) -> bool {
        self.wuchs < 0.35
    }
    pub fn reif(&self) -> bool {
        self.gefaellt.is_none() && self.wuchs > REIF
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Gebiet {
    pub name: String,
    pub mitte: Ort,
    pub eigen: bool,
    /// Thalers its lord asks for.
    pub preis: i32,
    /// Robbers camp here and must be driven out first.
    pub lager: Option<Ort>,
    /// What one would gain, guessed from afar.
    pub schatz: String,
    /// When it was paid for. It is ours when the pennants stand.
    #[serde(default)]
    pub kauf: Option<f64>,
    #[serde(default)]
    pub marken: Vec<crate::auszug::Marke>,
    /// The lord it belongs to if it is not ours, from 2 on. Ask `Land::besitzer`.
    #[serde(default, skip_serializing_if = "herrenlos")]
    pub herr: crate::orte::Besitzer,
    #[serde(default, skip_serializing_if = "crate::orte::Kenntnis::alles")]
    pub kenntnis: crate::orte::Kenntnis,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reiz: Option<crate::orte::Reiz>,
}
fn herrenlos(h: &crate::orte::Besitzer) -> bool {
    *h == crate::orte::NIEMAND
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Land {
    /// How wide it is and where it lies around the village. What older saves do not say is small.
    #[serde(default, skip_serializing_if = "Raster::klein")]
    pub raster: Raster,
    /// Heights at the corners of the fields, (n + 1)².
    #[serde(with = "crate::knapp::hoehen")]
    pub hoehe: Geteilt<f32>,
    #[serde(with = "crate::knapp::felder")]
    pub fels: Geteilt<bool>,
    /// 0 grass, 1 a bare path.
    #[serde(with = "crate::knapp::felder")]
    pub pfad: Geteilt<f32>,
    /// From the village square out to the pass or the old highway, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) zufahrt: Vec<Ort>,
    /// What lies on the ground: 0 nothing, 1 gravel, 2 paving.
    #[serde(with = "crate::knapp::belag")]
    pub belag: Geteilt<u8>,
    #[serde(default)]
    pub strassen: Vec<crate::strasse::Strasse>,
    /// How deep the brooks run, follows from the heights.
    #[serde(skip)]
    pub bach: Geteilt<u8>,
    /// Centimetres by which the ice of each field lags behind a quiet bay, follows from heights and brooks.
    #[serde(skip)]
    pub eis: Geteilt<f32>,
    /// Lands of older games keep the brooks their bridges were built over.
    #[serde(default)]
    pub bachlauf: u8,
    /// The brooks from spring to lake, point by point: place, height of the water, half its width.
    #[serde(default)]
    pub laeufe: Vec<Vec<[f32; 4]>>,
    /// Their points by squares of sixteen metres, sorted when somebody asks for the first time.
    #[serde(skip)]
    bachnetz: std::sync::OnceLock<std::sync::Arc<Vec<Vec<[f32; 3]>>>>,
    pub baeume: Baeume,
    pub gebiete: Vec<Gebiet>,
    /// Lords, hamlets, narrows and finds of a whole land.
    #[serde(default, skip_serializing_if = "crate::orte::Orte::leer")]
    pub orte: crate::orte::Orte,
    /// Once grown they stay for good.
    #[serde(default, with = "crate::knapp::buesche")]
    pub buesche: Geteilt<crate::dickicht::Busch>,
    /// Which of the bushes left were trodden down when somebody last looked, for the same reason as the costs of the map.
    #[serde(default)]
    pub(crate) zertreten: Vec<u32>,
    #[serde(skip)]
    pub(crate) dickicht: crate::dickicht::Dickicht,
    /// Which of the valleys this is.
    #[serde(default)]
    pub tal: u8,
    #[serde(default)]
    pub wesen: Wesen,
    /// Counts up with every change of the paths, for the picture.
    #[serde(skip)]
    pub stand: u32,
    /// Counts up when spades have moved earth.
    #[serde(skip)]
    pub gestalt: u32,
    /// Counts up when gravel or paving is laid or lifted.
    #[serde(skip)]
    pub(crate) belegt: u32,
    /// Where all that was.
    #[serde(skip)]
    pub(crate) flaechen: Flaechen,
}
fn wuerfel(x: i32, y: i32, s: u32) -> f32 {
    let n = (x as u32).wrapping_mul(374761393).wrapping_add((y as u32).wrapping_mul(668265263)).wrapping_add(s.wrapping_mul(2147483647));
    let n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    ((n ^ (n >> 16)) & 0xffff) as f32 / 65535.
}
pub fn rauschen(x: f32, y: f32, s: u32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let w = |t: f32| t * t * (3. - 2. * t);
    let (u, v) = (w(x - i), w(y - j));
    let p = |a: i32, b: i32| wuerfel(i as i32 + a, j as i32 + b, s);
    (p(0, 0) * (1. - u) + p(1, 0) * u) * (1. - v) + (p(0, 1) * (1. - u) + p(1, 1) * u) * v
}
pub(crate) fn stufe(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub const BURG: Ort = [-6., -46.];
impl Land {
    pub fn neu(saat: u64) -> Self {
        if saat < GRUNDTAELER { Self::aus(&Riss::grundtal((saat % 3) as u8, saat), saat) } else { crate::Welt::neu(saat).land }
    }
    /// Where the road comes into the valley.
    pub fn strasse(&self) -> Ort {
        self.wesen.einfahrt.unwrap_or(crate::markt::STRASSE)
    }
    pub fn talart(&self) -> Talart {
        Talart::von(self.tal)
    }
    /// Shapes the ground after the plan, and lets the wood grow on it.
    pub(crate) fn aus(riss: &Riss, saat: u64) -> Self {
        let mut z = Zufall(saat.wrapping_mul(0x9e3779b97f4a7c15) | 1);
        let s = riss.rausch;
        let raster = riss.weit.as_ref().map_or(Raster::KLEIN, |w| w.raster);
        let (n, felder) = (raster.n(), raster.felder());
        let hoehe = verteilt((n + 1) * (n + 1), |k| riss.hoehe(raster.eckpunkt(k), s));
        let mut land = Land {
            raster,
            hoehe: hoehe.into(),
            fels: vec![false; felder].into(),
            pfad: vec![0.; felder].into(),
            zufahrt: vec![],
            belag: vec![0; felder].into(),
            strassen: vec![],
            bach: Default::default(),
            eis: Default::default(),
            bachlauf: 2,
            laeufe: vec![],
            bachnetz: Default::default(),
            baeume: Default::default(),
            gebiete: vec![],
            orte: Default::default(),
            buesche: Default::default(),
            zertreten: vec![],
            dickicht: Default::default(),
            tal: riss.art as u8,
            wesen: riss.wesen.clone(),
            stand: 0,
            gestalt: 0,
            belegt: 0,
            flaechen: Default::default(),
        };
        land.burgplatz();
        if land.wesen.baeche {
            land.graben(riss.weit.is_some());
        }
        // Whole parts of a metre are written much shorter.
        let kurz = |x: f32, teile: f32| if riss.weit.is_some() { (x * teile).round() / teile } else { x };
        if riss.weit.is_some() {
            land.hoehe.iter_mut().for_each(|h| *h = kurz(*h, crate::knapp::HOEHENSTUFE));
        }
        land.baeche();
        // A whole land asks for its ice only when the houses stand.
        if riss.weit.is_none() {
            land.eis_neu();
        }
        land.fels = verteilt(felder, |f| {
            let p = land.ort(f);
            let g = rauschen(p[0] / 9., p[1] / 9., s + 5);
            land.steil(p) > 0.75 || riss.schrofen(p, g) || riss.klippe(p).0 < 4.5 + 4. * g
        })
        .into();
        land.striche_setzen(riss);
        let bachnah = land.bachnaehe(4.);
        // Forest where the noise is high, thinner towards the clearing of the village.
        let [licht, dunkel] = riss.waldrand;
        let ([west, nord], weit) = (raster.ecke(), n as f32);
        let mut j = nord + 3.;
        while j < nord + weit - 3. {
            let mut i = west + 3.;
            while i < west + weit - 3. {
                let p = [i + z.zwischen(-1.3, 1.3), j + z.zwischen(-1.3, 1.3)];
                let wuerf = z.zahl();
                i += 3.4;
                let frei = p[0].hypot((p[1] + 8.) * 0.95);
                let wald = rauschen(p[0] / 26., p[1] / 26., s + 7) * 0.75 + rauschen(p[0] / 9., p[1] / 9., s + 8) * 0.25;
                let dicht = stufe(licht, dunkel, frei) * stufe(0.28, 0.6, wald) + 0.03 * stufe(12., 26., frei);
                // Beyond the home the country decides.
                let (viel, nadeln, laub) = if riss.weit.is_some() && frei > 80. { crate::gross::wald(land.landstrich(p)) } else { (1., 0., riss.laub) };
                let au = 0.42 * riss.auwald(p) * stufe(26., 44., frei);
                if wuerf > (dicht * 0.9 * if frei > 80. && riss.weit.is_some() { viel } else { riss.wald } * riss.waldig(p)).max(au)
                    || land.y(p) < 0.75
                    || land.ist_fels(p)
                    || abstand(p, BURG) < 21.
                {
                    continue;
                }
                let nadel = rauschen(p[0] / 34., p[1] / 34., s + 9) + land.y(p) * 0.025 + land.wesen.nadel + nadeln - au;
                let form = if nadel > 0.62 { 3 + z.unter(2) } else { laub[z.unter(4)] as usize };
                let [dreh, wuchs] = [z.zwischen(0., 6.28), z.zwischen(0.55, 1.)].map(|x| kurz(x, crate::knapp::FEIN));
                let baum = Baum::neu(p.map(|x| kurz(x, crate::knapp::FEIN)), form as u8, dreh, wuchs);
                // No trunk stands in running water.
                if !(land.feld(p).is_some_and(|f| bachnah[f]) && land.am_bach(p, 0.9)) {
                    land.baeume.push(baum);
                }
            }
            j += 3.4;
        }
        let gebiet = |(name, mitte, preis, schatz): (&str, Ort, i32, &str), eigen: bool| Gebiet {
            name: name.into(),
            mitte,
            eigen,
            preis,
            lager: (preis == 0 && !eigen).then_some([mitte[0] * 0.9, mitte[1] * 0.94]),
            schatz: schatz.into(),
            kauf: None,
            marken: vec![],
            herr: 0,
            kenntnis: Default::default(),
            reiz: None,
        };
        if riss.weit.is_some() {
            land.gebiete_setzen(riss, &mut z);
        } else if let Some(t) = riss.hand() {
            land.gebiete = t.gebiete.iter().enumerate().map(|(i, &g)| gebiet(g, i == 0)).collect();
        } else {
            let namen = crate::tal::taufen(riss, &mut z);
            land.gebiete = riss.nachbarn.iter().zip(namen).enumerate().map(|(i, (n, name))| gebiet((name, n.mitte, 1, ""), i == 0)).collect();
            land.schaetzen(riss);
        }
        for g in 0..land.gebiete.len() {
            land.gebiete[g].lager = land.gebiete[g].lager.map(|l| land.lagerplatz(l));
        }
        // Nobody lights his fire under a fir.
        let feuer: Vec<Ort> = land.gebiete.iter().filter_map(|g| g.lager).collect();
        land.baeume.retain(|b| feuer.iter().all(|&f| abstand(b.ort, f) > LAGERPLATZ));
        land
    }
    /// The castle stands on level ground: what is too high goes where it is too low, and a bank runs out into the hillside.
    /// Otherwise the hill would come up through the paving of its yard. Does nothing where that is done already.
    pub(crate) fn burgplatz(&mut self) {
        const RAND: f32 = 13.6;
        const WEIT: f32 = 20.;
        let raster = self.raster;
        let ecke = |k: usize| raster.eckpunkt(k);
        let nah = (0..self.hoehe.len()).map(|k| (k, abstand(ecke(k), BURG))).filter(|k| k.1 < WEIT);
        // A brook beside it keeps its bed.
        let nah: Vec<(usize, f32)> = nah.filter(|&(k, weit)| weit < RAND || !self.am_bach(ecke(k), 1.2)).collect();
        let platz = |weit: f32| nah.iter().filter(move |k| k.1 < weit).map(|k| self.hoehe[k.0]);
        // Inside the wall alone it shows whether that is done: from outside the bank of a brook may reach its foot.
        let (tief, hoch) = platz(RAND - 1.).fold((f32::MAX, f32::MIN), |(t, h), y| (t.min(y), h.max(y)));
        if hoch - tief < 0.05 {
            return;
        }
        let soll = (platz(RAND).sum::<f32>() / platz(RAND).count() as f32).max(0.9);
        for (k, weit) in nah {
            self.hoehe[k] += (soll - self.hoehe[k]) * (1. - stufe(RAND, WEIT, weit));
        }
    }
    /// What each neighbour asks for his land, after what is really on it.
    fn schaetzen(&mut self, riss: &Riss) {
        use crate::tal::Fund;
        let (n, raster) = (self.gebiete.len(), self.raster);
        let (mut holz, mut flach, mut ufer) = (vec![0f32; n], vec![0f32; n], vec![0f32; n]);
        for b in &self.baeume {
            holz[self.gebiet(b.ort)] += 1.;
        }
        for f in (0..self.felder()).filter(|&f| raster.xz(f).iter().all(|k| k % 2 == 0)) {
            let p = self.ort(f);
            let g = self.gebiet(p);
            let y = self.y(p);
            ufer[g] += (-1.2..0.15).contains(&y) as u8 as f32;
            flach[g] += (y > 0.6 && !self.fels[f] && self.steil(p) < 0.2) as u8 as f32;
        }
        for (g, nachbar) in riss.nachbarn.iter().enumerate().skip(1) {
            let erz: f32 = riss.adern.iter().filter(|a| self.gebiet(a.0) == g).map(|a| a.2 as f32).sum();
            let korn = if g == self.wesen.kornkammer { 1.3 } else { 1. } * self.wesen.boden;
            let wert = 22. + 0.06 * holz[g] + 0.018 * flach[g] * korn + 0.03 * ufer[g] + 0.11 * erz;
            let x = &mut self.gebiete[g];
            let kohle = riss.adern.iter().find(|a| abstand(a.0, x.mitte) < 40.).is_some_and(|a| a.1 == crate::Ware::Kohle);
            (x.schatz, x.preis) = (
                match nachbar.fund {
                    Fund::Dorf => "Dorf",
                    Fund::Wald => "alter Wald",
                    Fund::Erz => "Fels und Erz",
                    Fund::Fisch => "Fisch und Lehm",
                    Fund::Korn => "guter Ackerboden",
                    Fund::Weide => "Weide und Wald",
                    Fund::Raeuber if kohle => "Kohle, sagt man",
                    Fund::Raeuber => "Eisen, sagt man",
                }
                .into(),
                if nachbar.fund == Fund::Raeuber { 0 } else { ((wert / 5.).round() as i32 * 5).clamp(40, 120) },
            );
            x.lager = (nachbar.fund == Fund::Raeuber).then_some([x.mitte[0] * 0.9, x.mitte[1] * 0.94]);
        }
        (self.gebiete[0].schatz, self.gebiete[0].preis) = ("Dorf".into(), 0);
    }
    /// The nearest spot for a camp: tents, logs and fire on dry ground, not too steep to sit on.
    pub(crate) fn lagerplatz(&self, um: Ort) -> Ort {
        let g = self.gebiet(um);
        let gut = |o: &Ort, weit: f32, hang: f32| {
            let kreis = |r: f32| (0..10).map(move |k| k as f32 * 0.628).map(move |a| [o[0] + r * a.sin(), o[1] + r * a.cos()]);
            let hoehen = kreis(weit).chain(kreis(2.4)).map(|p| self.y(p));
            let (tief, hoch) = hoehen.fold((f32::MAX, f32::MIN), |(t, h), y| (t.min(y), h.max(y)));
            self.gebiet(*o) == g && tief > 0.6 && hoch - tief < hang && !self.am_bach(*o, weit + 0.4) && !kreis(weit * 0.8).chain(kreis(2.)).any(|p| self.ist_fels(p))
        };
        let nah = |k: usize| [um[0] + 0.7 * (k as f32).sqrt() * (k as f32 * 2.399).sin(), um[1] + 0.7 * (k as f32).sqrt() * (k as f32 * 2.399).cos()];
        // Rather a walk to level ground than a night with the feet downhill. Where it is good they stay.
        [(6.4, 1.9), (6.4, 2.7), (5.2, 2.7), (4., 3.6)].into_iter().find_map(|(weit, hang)| (0..2600).map(nah).find(|o| gut(o, weit, hang))).unwrap_or(um)
    }
    /// People walk here so often that the grass is gone, and nobody has paved it yet.
    pub fn trampelpfad(&self, p: Ort) -> bool {
        self.feld(p).is_some_and(|f| self.pfad[f] > 0.45 && self.belag[f] == 0)
    }
    /// Fields a side, one metre each.
    #[inline]
    pub fn n(&self) -> usize {
        self.raster.n()
    }
    /// All its fields.
    #[inline]
    pub fn felder(&self) -> usize {
        self.raster.felder()
    }
    /// The field a place lies in, if it lies in the land at all.
    #[inline]
    pub fn feld(&self, p: Ort) -> Option<usize> {
        self.raster.feld(p)
    }
    /// The middle of a field.
    #[inline]
    pub fn ort(&self, feld: usize) -> Ort {
        self.raster.ort(feld)
    }
    #[inline]
    pub fn y(&self, p: Ort) -> f32 {
        let n = self.n();
        let [u, v] = self.raster.ab_ecke(p).map(|k| k.clamp(0., n as f32 - 0.001));
        let (i, j) = (u as u32, v as u32);
        let (a, b) = (u - i as f32, v - j as f32);
        let h = |i: u32, j: u32| self.hoehe[j as usize * (n + 1) + i as usize];
        (h(i, j) * (1. - a) + h(i + 1, j) * a) * (1. - b) + (h(i, j + 1) * (1. - a) + h(i + 1, j + 1) * a) * b
    }
    /// Rise over one metre.
    pub fn steil(&self, p: Ort) -> f32 {
        let d = |a: Ort, b: Ort| self.y(a) - self.y(b);
        (d([p[0] + 1., p[1]], [p[0] - 1., p[1]]) / 2.).hypot(d([p[0], p[1] + 1.], [p[0], p[1] - 1.]) / 2.)
    }
    pub fn nass(&self, p: Ort) -> bool {
        self.y(p) < 0.15
    }
    /// Shallow enough to wade through the river, and gravel under the feet.
    pub fn furt(&self, p: Ort) -> bool {
        !self.wesen.furten.is_empty() && self.wesen.auf_der_furt(p) && (-0.3..0.2).contains(&self.y(p))
    }
    /// Water and rock keep strangers out like a wall. A ford does not.
    pub(crate) fn sperrt(&self, p: Ort, feld: usize) -> bool {
        self.fels[feld] || self.nass(p) && !self.furt(p) && self.alte_bruecke(p).is_none()
    }
    pub fn ist_fels(&self, p: Ort) -> bool {
        self.feld(p).is_none_or(|f| self.fels[f])
    }
    /// How far each territory is from here. The borders waver a little.
    fn weiten(&self, p: Ort) -> impl Iterator<Item = f32> + '_ {
        let q = [p[0] + 16. * (rauschen(p[0] / 18., p[1] / 18., 77) - 0.5), p[1] + 16. * (rauschen(p[0] / 18., p[1] / 18., 78) - 0.5)];
        self.gebiete.iter().enumerate().map(move |(i, g)| abstand(q, g.mitte) - if i == 0 { 26. } else { 0. })
    }
    /// Which territory a place belongs to.
    pub fn gebiet(&self, p: Ort) -> usize {
        if !self.orte.leer() {
            return self.zellgebiet(p);
        }
        self.weiten(p).enumerate().min_by(|a, b| a.1.total_cmp(&b.1)).map_or(0, |g| g.0)
    }
    /// Above zero on our own dry land, zero right on the border.
    pub fn eigenes(&self, p: Ort) -> f32 {
        if !self.orte.leer() {
            return self.hinein(p, |g| self.gebiete[g].eigen).min((self.y(p) - 0.15) * 6.);
        }
        let naechstes = |eigen: bool| self.weiten(p).zip(&self.gebiete).filter(|(_, g)| g.eigen == eigen).map(|(d, _)| d).fold(500., f32::min);
        (naechstes(false) - naechstes(true)).min((self.y(p) - 0.15) * 6.)
    }
    /// The same for one territory, whoever it belongs to.
    pub fn im_gebiet(&self, p: Ort, g: usize) -> f32 {
        if !self.orte.leer() {
            return self.hinein(p, |h| h == g).min((self.y(p) - 0.15) * 6.);
        }
        let (hier, sonst) = self.weiten(p).enumerate().fold((500f32, 500f32), |(h, s), (i, d)| if i == g { (d, s) } else { (h, s.min(d)) });
        (sonst - hier).min((self.y(p) - 0.15) * 6.)
    }
    /// Feet wear the grass down.
    pub fn tritt(&mut self, p: Ort, wie: f32) {
        if let Some(f) = self.feld(p) {
            let alt = self.pfad[f];
            self.pfad[f] = (alt + wie * (1. - alt)).min(1.);
            if tritthell(alt) != tritthell(self.pfad[f]) {
                self.pfad_neu(f);
                self.stand += 1;
            }
        }
    }
    /// Rain from the heights gathers into shallow brooks. Not every valley has them.
    pub fn baeche(&mut self) {
        let (raster, n) = (self.raster, self.n());
        self.bach = vec![0; self.felder()].into();
        // Where one wades through the river the water runs like in a brook.
        if !self.wesen.furten.is_empty() {
            for f in 0..self.felder() {
                let p = self.ort(f);
                if self.y(p) < 0. && self.wesen.auf_der_furt(p) {
                    self.bach[f] = 172;
                }
            }
        }
        if !self.wesen.baeche {
            return;
        }
        if self.bachlauf > 1 {
            for lauf in &self.laeufe {
                let mut weit = 0.;
                for w in lauf.windows(2) {
                    let l = abstand([w[0][0], w[0][1]], [w[1][0], w[1][1]]);
                    let n = (l * 4.).ceil().max(1.);
                    for t in 0..n as usize {
                        let t = t as f32 / n;
                        if let Some(f) = self.feld([w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t]) {
                            self.bach[f] = self.bach[f].max((30. + 4. * (weit + l * t)).min(172.) as u8);
                        }
                    }
                    weit += l;
                }
            }
            return;
        }
        let hoehe: Vec<_> = (0..self.felder()).map(|i| self.y(self.ort(i))).collect();
        let bett = |menge: u32, vorher: f32| ((menge as f32 - 34.) * 2.).clamp(0., vorher + 13.).min(172.);
        if self.bachlauf > 0 {
            for lauf in self.bachlaeufe(&hoehe) {
                // Bends instead of corners, and a spring that widens step by step.
                let n = lauf.len();
                let weich = |k: usize| {
                    let r = 5.min(k).min(n - 1 - k);
                    let q = lauf[k - r..=k + r].iter().map(|&i| raster.ort(i)).fold([0., 0.], |a, p| [a[0] + p[0], a[1] + p[1]]);
                    q.map(|x| x / (2 * r + 1) as f32)
                };
                for k in 0..n - 1 {
                    let (a, b) = (weich(k), weich(k + 1));
                    for t in 0..4 {
                        let t = t as f32 / 4.;
                        if let Some(f) = raster.feld([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]) {
                            self.bach[f] = self.bach[f].max((30. + 4. * k as f32).min(172.) as u8);
                        }
                    }
                }
            }
            return;
        }
        let mut ordnung: Vec<_> = (0..self.felder()).collect();
        ordnung.sort_unstable_by(|&a, &b| hoehe[b].total_cmp(&hoehe[a]));
        let mut wasser = vec![0u32; self.felder()];
        let mut breit = vec![0f32; self.felder()];
        for i in ordnung {
            if raster.xz(i).iter().any(|&k| k == 0 || k == n - 1) || hoehe[i] < 1.1 {
                continue;
            }
            if hoehe[i] > 9. {
                wasser[i] += 1;
            }
            if wasser[i] == 0 {
                continue;
            }
            let j = raster.nachbarn(i).into_iter().min_by(|&a, &b| hoehe[a].total_cmp(&hoehe[b])).unwrap();
            breit[i] = bett(wasser[i], breit[i]);
            if hoehe[j] < hoehe[i] {
                wasser[j] += wasser[i];
                breit[j] = breit[j].max(breit[i]);
            }
            self.bach[i] = breit[i] as u8;
        }
    }
    /// Every field that is no further from the middle of a brook than so many metres. Nobody else needs to ask all of them.
    pub(crate) fn bachnaehe(&self, r: f32) -> Vec<bool> {
        let mut nah = vec![false; self.felder()];
        for q in self.laeufe.iter().flatten() {
            let [x, z] = self.raster.ab_ecke([q[0], q[1]]).map(|v| self.raster.spanne(v - r, v + r));
            z.for_each(|z| nah[z * self.n() + x.start()..=z * self.n() + x.end()].fill(true));
        }
        nah
    }
    /// Whether a brook runs within so many metres of its bank.
    pub fn am_bach(&self, p: Ort, rand: f32) -> bool {
        if self.laeufe.is_empty() {
            return false;
        }
        let (raster, seite) = (self.raster, self.n() / 16);
        let kachel = |v: f32| ((v / 16.).max(0.) as usize).min(seite - 1);
        let netz = self.bachnetz.get_or_init(|| {
            let mut netz = vec![vec![]; seite * seite];
            for q in self.laeufe.iter().flatten() {
                let [x, z] = raster.ab_ecke([q[0], q[1]]).map(kachel);
                netz[z * seite + x].push([q[0], q[1], q[3]]);
            }
            netz.into()
        });
        // No brook is wider than that.
        let r = rand + 2.;
        let [x, z] = raster.ab_ecke(p).map(|v| kachel(v - r)..=kachel(v + r));
        z.flat_map(|z| x.clone().map(move |x| z * seite + x)).any(|k| netz[k].iter().any(|q| abstand([q[0], q[1]], p) < q[2] + rand))
    }
    /// The water of a brook at this very spot, if there is any: how high it stands.
    pub fn bachspiegel(&self, p: Ort) -> Option<f32> {
        if self.y(p) < 0.1 && self.wesen.auf_der_furt(p) {
            return Some(0.);
        }
        if self.laeufe.is_empty() {
            // The painted brooks of the older valleys lie on the ground.
            return self.im_bach(p).then(|| self.y(p));
        }
        self.laeufe
            .iter()
            .flat_map(|l| l.windows(2))
            .filter(|w| (w[0][0] - p[0]).abs() < 4. && (w[0][1] - p[1]).abs() < 4.)
            .filter_map(|w| {
                let (a, b) = (w[0], w[1]);
                let d = [b[0] - a[0], b[1] - a[1]];
                let t = (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-6)).clamp(0., 1.);
                let von = |k: usize| a[k] + (b[k] - a[k]) * t;
                let weit = abstand(p, [von(0), von(1)]);
                (weit < von(3)).then(|| (weit, von(2)))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|x| x.1)
    }
    /// Digs the brooks into a fresh valley: a bed that only ever goes down, with banks one can walk down, from the springs into the lake.
    fn graben(&mut self, ganzes_land: bool) {
        use crate::gelaende;
        let (raster, n) = (self.raster, self.n());
        let mut laeufe: Vec<Vec<[f32; 4]>> = vec![];
        let laufe: Vec<Vec<Ort>> = if ganzes_land {
            let boden: Vec<f32> = (0..gelaende::E * gelaende::E).map(|i| self.y(gelaende::ort(raster, i))).collect();
            gelaende::baeche(raster, &boden, &self.wesen.klippen, 12)
        } else {
            self.talbaeche()
        };
        for lauf in laufe {
            let l = lauf.len();
            let mut weg: Vec<[f32; 4]> = vec![];
            let mut stand = f32::MAX;
            for k in 0..l {
                let p = lauf[k];
                // It joins the one that was there before.
                let bei = laeufe.iter().flatten().filter(|q| abstand([q[0], q[1]], p) < 1.3).min_by(|a, b| abstand([a[0], a[1]], p).total_cmp(&abstand([b[0], b[1]], p)));
                if let (Some(q), true) = (bei, k > 5) {
                    let q = *q;
                    // Where they meet the water stands level, however high the newcomer arrives.
                    weg.push(q);
                    for k in (0..weg.len() - 1).rev() {
                        weg[k][2] = weg[k][2].max(weg[k + 1][2] + 0.002);
                    }
                    break;
                }
                let grund = (0..9)
                    .map(|i| if i == 8 { p } else { [p[0] + 1.2 * (i as f32 * 0.785).cos(), p[1] + 1.2 * (i as f32 * 0.785).sin()] })
                    .map(|q| self.y(q))
                    .fold(f32::MAX, f32::min);
                stand = (stand - 0.002).min(grund - 0.10).max(0.);
                weg.push([p[0], p[1], stand, 0.86 + 0.40 * stufe(0., 55., k as f32) + if ganzes_land { 0.35 * stufe(120., 420., k as f32) } else { 0. }]);
            }
            laeufe.push(weg);
        }
        // Every corner listens to the stretch nearest to it: how far, how high the water, how wide.
        let mut naechste = vec![[f32::MAX, 0., 0.]; self.hoehe.len()];
        for w in laeufe.iter().flat_map(|l| l.windows(2)) {
            let (a, b) = (w[0], w[1]);
            let d = [b[0] - a[0], b[1] - a[1]];
            let l = (d[0] * d[0] + d[1] * d[1]).max(1e-6);
            let ecke = raster.ecke();
            let von = |k: usize| (a[k].min(b[k]) - ecke[k] - 8.).max(0.) as usize;
            let bis = |k: usize| ((a[k].max(b[k]) - ecke[k] + 9.) as usize).min(n);
            for j in von(1)..=bis(1) {
                for i in von(0)..=bis(0) {
                    let p = [i as f32 + ecke[0], j as f32 + ecke[1]];
                    let t = (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l).clamp(0., 1.);
                    let weit = abstand(p, [a[0] + d[0] * t, a[1] + d[1] * t]);
                    let n = &mut naechste[j * (n + 1) + i];
                    if weit < n[0] {
                        *n = [weit, a[2] + (b[2] - a[2]) * t, a[3] + (b[3] - a[3]) * t];
                    }
                }
            }
        }
        for (h, [weit, y, w]) in self.hoehe.iter_mut().zip(naechste).filter(|(_, n)| n[0] < 8.) {
            // A flat bed, then banks as steep as one can walk, running out into the hillside.
            let soll = y - (w - 0.6) * 0.5 + 0.5 * (weit - 0.6).max(0.);
            let gegraben = h.min(soll);
            *h += (gegraben - *h) * (1. - stufe(4., 8., weit));
            // Where the land beside it lies lower, a low bank holds it.
            if weit > w && weit < w + 1.7 && y > 0.05 {
                *h = h.max(y + 0.05);
            }
        }
        self.laeufe = laeufe;
        self.bachnetz.take();
    }
    /// Those of a single valley, with bends instead of corners.
    fn talbaeche(&self) -> Vec<Vec<Ort>> {
        let (raster, n) = (self.raster, self.n());
        let hoehe: Vec<_> = (0..self.felder()).map(|i| self.y(self.ort(i))).collect();
        let weich = |mut lauf: Vec<usize>| {
            // Across the beach and a little way out.
            while let Some(&i) = lauf.last().filter(|&&i| raster.xz(i).iter().all(|k| (2..n - 2).contains(k))) {
                let j = raster.nachbarn(i).into_iter().min_by(|&a, &b| hoehe[a].total_cmp(&hoehe[b])).unwrap();
                if hoehe[i] < -0.6 || hoehe[j] >= hoehe[i] {
                    break;
                }
                lauf.push(j);
            }
            let l = lauf.len();
            let mitte = |k: usize| {
                let r = 5.min(k).min(l - 1 - k);
                let q = lauf[k - r..=k + r].iter().map(|&i| self.ort(i)).fold([0., 0.], |a, p| [a[0] + p[0], a[1] + p[1]]);
                q.map(|x| x / (2 * r + 1) as f32)
            };
            (0..l).map(mitte).collect()
        };
        self.bachlaeufe(&hoehe).into_iter().map(weich).collect()
    }
    /// Water does not run in straight lines, and two brooks side by side find together: each gets a hollow that draws in what runs beside it. From the springs to the lake or into an earlier one.
    fn bachlaeufe(&self, echt: &[f32]) -> Vec<Vec<usize>> {
        let (raster, n) = (self.raster, self.n() as i32);
        let mut hoehe: Vec<f32> = echt
            .iter()
            .enumerate()
            .map(|(i, h)| {
                let [x, y] = self.ort(i);
                // Not over the hill where the castle and its village stand.
                h + 1.3 * rauschen(x / 11., y / 11., 7701)
                    + 0.4 * rauschen(x / 4., y / 4., 7702)
                    + 6. * (1. - stufe(20., if self.wesen.einfahrt.is_some() { 58. } else { 46. }, abstand([x, y], [BURG[0], BURG[1] + 22.])))
            })
            .collect();
        // Round the outcrops, not over them.
        if self.wesen.einfahrt.is_some() {
            for (i, h) in hoehe.iter_mut().enumerate() {
                let p = self.ort(i);
                *h += 6. * self.wesen.klippen.iter().map(|k| 1. - stufe(9., 21., abstand(*k, p))).fold(0., f32::max);
            }
        }
        let mut nah = vec![false; self.felder()];
        let mut alle: Vec<Vec<usize>> = vec![];
        for _ in 0..if self.wesen.einfahrt.is_some() { 3 } else { 4 } {
            let (ordnung, menge, wohin) = self.abfluss(&hoehe, echt);
            // The strongest that comes down to the lake, or into the hollow of another.
            let muendet = |i: usize| !nah[i] && echt[i] >= 1.1 && (nah[wohin[i]] || echt[wohin[i]] < 1.1);
            let Some(ende) = ordnung.iter().copied().filter(|&i| muendet(i) && menge[i] > 260).max_by_key(|&i| (menge[i], i)) else { break };
            let mut lauf = vec![ende];
            let mut i = ende;
            while let Some(h) = raster.nachbarn(i).into_iter().filter(|&h| wohin[h] == i && menge[h] > 90).max_by_key(|&h| (menge[h], h)) {
                lauf.push(h);
                i = h;
            }
            lauf.reverse();
            // On to the water, along the earlier brook if there is one.
            let mut i = ende;
            while echt[i] >= 0.2 && wohin[i] != i {
                i = wohin[i];
                lauf.push(i);
            }
            if lauf.len() < 24 {
                break;
            }
            let mut tief = vec![0f32; self.felder()];
            for &i in &lauf {
                let [x, y] = raster.xz(i).map(|k| k as i32);
                for (dx, dy) in (-10..=10).flat_map(|a| (-10..=10).map(move |b| (a, b))) {
                    if (0..n).contains(&(x + dx)) && (0..n).contains(&(y + dy)) {
                        let k = ((y + dy) * n + x + dx) as usize;
                        let r = (dx as f32).hypot(dy as f32);
                        tief[k] = tief[k].max(3.6 * (1. - stufe(0., 10., r)));
                        nah[k] |= r < 10.;
                    }
                }
            }
            hoehe.iter_mut().zip(&tief).for_each(|(h, t)| *h -= t);
            alle.push(lauf);
        }
        alle
    }
    /// Where the rain of every field runs to, from the springs down: flooded from the lakes and the rim upwards, so that no brook ends in a hollow.
    fn abfluss(&self, hoehe: &[f32], echt: &[f32]) -> (Vec<usize>, Vec<u32>, Vec<usize>) {
        use std::cmp::Reverse;
        let (raster, n) = (self.raster, self.n());
        let stufe = |h: f32| (h * 1000.) as i64;
        let (mut wohin, mut ordnung) = (vec![usize::MAX; self.felder()], vec![]);
        let mut rand = std::collections::BinaryHeap::new();
        let innen = |i: usize| raster.xz(i).iter().all(|k| (6..n - 6).contains(k));
        for i in 0..self.felder() {
            if !innen(i) || echt[i] < 1.1 {
                wohin[i] = i;
                rand.push(Reverse((stufe(hoehe[i]), i)));
            }
        }
        while let Some(Reverse((h, i))) = rand.pop() {
            if wohin[i] != i {
                ordnung.push(i);
            }
            if !innen(i) {
                continue;
            }
            for j in raster.nachbarn(i) {
                if wohin[j] == usize::MAX {
                    wohin[j] = i;
                    rand.push(Reverse((h.max(stufe(hoehe[j])), j)));
                }
            }
        }
        ordnung.reverse();
        let mut menge: Vec<u32> = (0..self.felder()).map(|i| (echt[i] > 9. && wohin[i] != i) as u32).collect();
        for &i in &ordnung {
            menge[wohin[i]] += menge[i];
        }
        (ordnung, menge, wohin)
    }
    /// Once a day grass comes back, saplings grow, stumps rot and seed anew.
    pub fn ein_tag(&mut self, z: &mut Zufall, bauten: &[crate::Bau]) {
        // Most of the land nobody ever sets foot on.
        let mut hell = vec![];
        for ab in (0..self.felder()).step_by(FLAECHE) {
            let hier = &self.pfad[ab..ab + FLAECHE];
            if hier.iter().all(|p| *p == 0.) {
                continue;
            }
            hell.push((ab, std::array::from_fn(|k| tritthell(hier[k]))));
            for (p, fest) in self.pfad[ab..ab + FLAECHE].iter_mut().zip(&self.belag[ab..]) {
                if *fest == 0 {
                    *p = (*p * 0.94 - 0.004).max(0.);
                }
            }
        }
        self.strassen_eintreten();
        self.pfade_verglichen(&hell);
        self.stand += 1;
        for i in 0..self.baeume.len() {
            let b = &self.baeume[i];
            match b.gefaellt {
                // Nothing sprouts through a floor, between the posts of a building site or on a road.
                Some(t) if t > crate::TAG * 5. && b.arbeit <= 0. && !bauten.iter().any(|h| h.drin(b.ort, 1.5)) && !self.an_der_strasse(b.ort) => {
                    let dreh: f32 = z.zwischen(0., 6.28);
                    let ort = [b.ort[0] + b.daneben() * dreh.sin(), b.ort[1] + b.daneben() * dreh.cos()];
                    let jung = Baum::neu(ort, b.form, dreh, 0.12);
                    self.baeume[i].beerben(jung);
                }
                None if b.wuchs < 1. || b.stumpf.is_some() => {
                    let b = &mut self.baeume[i];
                    b.wuchs = (b.wuchs + ZUWACHS).min(1.);
                    b.stumpf.take_if(|_| b.wuchs > STUMPF_WEG);
                }
                _ => {}
            }
        }
    }
}
