//! Where everything on the meadow stands. Half a million throws of the dice for every quarter of a kilometre, beside the game: meanwhile
//! the wood is planted. The blades are only counted here, they are sown again wherever somebody looks at them from near.
use super::*;
use crate::{
    boden::{abdunkeln, rinne, wald},
    karte::Gegend,
    strich::{Tuempel, WASSER},
};
use regeln::orte::Landstrich;
use std::{collections::HashMap, sync::Arc};

/// Under way, see `hole`.
pub struct Saat(std::thread::JoinHandle<Ernte>);
pub(super) struct Ernte {
    /// The blades: the corner of a square, and the dice they are thrown with.
    pub(super) halme: Vec<([f32; 2], Zufall)>,
    /// Everything bigger: its mesh, how far it is seen.
    pub(super) gross: Vec<(usize, f32, Gesaet)>,
    /// Outcrops over the seams.
    pub(super) adern: Vec<Gesaet>,
    pub(super) schatten: Arc<Vec<u8>>,
}
/// Metres to a square of blades.
pub(super) const QUADRAT: f32 = 16.;
/// The brooks as far as they touch one square: a wide land has thousands of points along them, and every throw asks.
struct Baeche(Vec<[f32; 4]>);
impl Baeche {
    /// `rand`: the most anybody will ask for.
    fn neu(land: &Land, ecke: [f32; 2], rand: f32) -> Self {
        let nah = |q: &&[f32; 4]| [0, 1].iter().all(|&a| q[a] > ecke[a] - q[3] - rand && q[a] < ecke[a] + QUADRAT + q[3] + rand);
        Self(land.laeufe.iter().flatten().filter(nah).copied().collect())
    }
    /// The same as `Land::am_bach`.
    fn am(&self, p: [f32; 2], rand: f32) -> bool {
        self.0.iter().any(|q| (q[0] - p[0]).abs() < q[3] + rand && (q[1] - p[1]).abs() < q[3] + rand && regeln::abstand([q[0], q[1]], p) < q[3] + rand)
    }
}
/// All blades of the square at this corner.
pub(super) fn halme([x, v]: [f32; 2], z: &mut Zufall, land: &Land, daten: &[u8], tuempel: &Tuempel) -> Vec<Transform3D> {
    let g = Gegend::von(land);
    let bach = crate::boden::hat_bach(land);
    let mut orte = vec![];
    for _ in 0..1500 {
        let p = [x + z.zahl() * QUADRAT, v + z.zahl() * QUADRAT];
        // Tussocks stand together, between them the grass is short.
        let horst = ((rauschen(p[0] / 2.3, p[1] / 2.3, 9107) - 0.5) * 4.).clamp(0., 1.);
        let pos = ort(land, p);
        if pos.y > 0.62 && !land.ist_fels(p) && wald(g, daten, p) < 0.5 && !(bach && (rinne(g, daten, p) || land.im_bach(p))) && tuempel.bei(p) < WASSER {
            orte.push(halm(pos, z.zahl() * TAU, z.zwischen(0.95, 1.5) + 0.5 * horst, z.zwischen(0.8, 1.3) + 0.85 * horst));
        }
    }
    orte
}
/// The bushes of the country: junipers stand like columns, on the heath and the high pastures everything cowers. None is wider than the rules know it.
fn gestalt(s: Landstrich, k: f32, hoch: f32) -> (f32, f32) {
    match s {
        Landstrich::Wacholder => (0.56 * k, 3.7 * hoch),
        Landstrich::Heide => (0.9 * k, 0.62 * hoch),
        Landstrich::Hochalm | Landstrich::Karst => (0.8 * k, 0.7 * hoch),
        _ => (k, hoch),
    }
}
/// What grew in one square.
struct Quadrat {
    orte: [Vec<Transform3D>; ARTEN],
    /// Where the ground gets darker under it: how far around, how much.
    schatten: Vec<(Vector3, f32, f32)>,
}
/// Everything the dice look up on the land.
struct Grund<'a> {
    land: &'a Land,
    daten: &'a [u8],
    gruen: &'a [u8],
    lager: Vec<[f32; 2]>,
    tuempel: &'a Tuempel,
    bach: bool,
    geroell: bool,
    /// The trees by squares of eight metres.
    staemme: HashMap<[i32; 2], Vec<[f32; 2]>>,
    /// The bushes by the squares they are sown in, in their old order.
    buesche: HashMap<[i32; 2], Vec<&'a regeln::dickicht::Busch>>,
}
fn quadrat_von(p: [f32; 2]) -> [i32; 2] {
    p.map(|v| (v / QUADRAT).floor() as i32)
}
fn acht(p: [f32; 2]) -> [i32; 2] {
    p.map(|v| (v / 8.).floor() as i32)
}
impl Saat {
    pub fn neu(welt: &Welt, boden: &Boden) -> Self {
        // Only the green of it counts.
        let mut gruen = load::<Texture2D>("res://natur/feld.png").get_image().expect("the field lies in the parcel");
        if gruen.is_compressed() {
            gruen.decompress();
        }
        gruen.convert(godot::classes::image::Format::RGBA8);
        let gruen: Vec<u8> = gruen.get_data().as_slice().iter().skip(1).step_by(4).copied().collect();
        let (land, adern) = (welt.land.clone(), welt.adern.iter().map(|a| a.ort).collect::<Vec<_>>());
        let (daten, schatten) = boden.fuer_die_saat();
        Self(std::thread::spawn(move || Ernte::neu(&land, &adern, &daten, schatten, &gruen)))
    }
    pub(super) fn hole(self) -> Ernte {
        crate::atem::warte(|| self.0.is_finished());
        self.0.join().unwrap_or_else(|e| std::panic::resume_unwind(e))
    }
}
/// Some places and what stands there: 0 for the form itself, else the picture its cards are cut to.
pub(super) type Sorte<'a> = (usize, &'a [Transform3D]);
pub(super) fn saee(land: &Land, mitte: Vector3, sorten: &[Sorte]) -> Gesaet {
    let zahl: usize = sorten.iter().map(|s| s.1.len()).sum();
    let bunt = sorten.iter().any(|s| s.0 != 0);
    let zahlen = if bunt { 16 } else { 12 };
    let mut daten = Vec::with_capacity(zahl * zahlen);
    let (g, mut kacheln) = (Gegend::von(land), Kacheln::new());
    for (bild, orte) in sorten {
        for o in *orte {
            for j in 0..3 {
                daten.extend(o.basis.rows[j].to_array());
                daten.push((o.origin - mitte).to_array()[j]);
            }
            if bunt {
                daten.extend([*bild as f32, 0., 0., 0.]);
            }
            kacheln.extend(g.kachel([o.origin.x, o.origin.z]));
        }
    }
    Gesaet { mitte, zahlen, kacheln, daten }
}
/// All kinds of the meadow in one stroke.
fn wiese<'a>(orte: &'a [Vec<Transform3D>; ARTEN]) -> [Sorte<'a>; 5] {
    WIESENARTEN.map(|(art, bild, ..)| (bild, orte[art].as_slice()))
}

impl Grund<'_> {
    /// The ground paints its flowers by the same field.
    fn sorte(&self, p: [f32; 2]) -> usize {
        let [u, v] = p.map(|v| ((v * 0.011 + 0.2).rem_euclid(1.) * 1023.) as i32);
        let g = f32::from(self.gruen[(v * 1024 + u) as usize]) / 255.;
        if g > 0.57 {
            GELB
        } else if g < 0.41 {
            MOHN
        } else {
            WEISS
        }
    }
    /// Reed keeps clear of where a brook runs in, and lilies of the current.
    fn frei(&self, p: [f32; 2]) -> bool {
        !self.land.furt(p) && self.land.laeufe.iter().filter_map(|l| l.last()).all(|q| regeln::abstand([q[0], q[1]], p) > 3.6)
    }
    fn am_stamm(&self, p: [f32; 2], weit: f32) -> bool {
        let [x, z] = acht(p);
        let da = |i: usize| self.staemme.get(&[x - 1 + i as i32 % 3, z - 1 + i as i32 / 3]);
        (0..9).filter_map(da).flatten().any(|&b| regeln::abstand(b, p) < weit)
    }
    fn quadrat(&self, [x, v]: [f32; 2], z: &mut Zufall) -> Quadrat {
        let (land, daten, g) = (self.land, self.daten, Gegend::von(self.land));
        let (mut orte, mut schatten): ([Vec<Transform3D>; ARTEN], _) = (Default::default(), vec![]);
        let baeche = Baeche::neu(land, [x, v], 1.);
        for _ in 0..490 {
            let p = [x + z.zahl() * 16., v + z.zahl() * 16.];
            let mut pos = ort(land, p);
            let y = pos.y;
            let insel = rauschen(p[0] * 0.28, p[1] * 0.28, 417);
            let wurf = z.zahl();
            let wald = wald(g, daten, p);
            let [blume, hoch, platte] = wild(land, p);
            let nass = self.tuempel.bei(p);
            let trift = if nass > 0. { rauschen(p[0] / 6.5, p[1] / 6.5, 420) } else { 0. };
            let (art, k) = if y < -0.40 {
                // Whole carpets of lilies in a sheltered corner, and a boulder that once rolled down the bank.
                if y > -0.75 && rauschen(p[0] / 6., p[1] / 6., 419) > 0.62 && wurf > 0.985 && self.frei(p) {
                    pos.y = sohle(p, y) - 0.1;
                    (if insel > 0.5 { FELS } else { BLOCK }, z.zwischen(0.45, 0.95))
                } else if y > -1.45 && insel > if land.wesen.fluss.is_empty() || land.wesen.zum_fluss(p) > 2. { 0.56 } else { 0.70 } && wurf < 0.24 {
                    pos.y = 0.;
                    (SEEROSE, z.zwischen(0.35, 1.05))
                } else if y > -0.62 && rauschen(p[0] * 0.09, p[1] * 0.09, 418) > 0.55 && wurf < 0.6 && self.frei(p) {
                    pos.y = sohle(p, y);
                    (SCHILF, z.zwischen(0.85, 1.45))
                } else if y > -0.8 && wurf < 0.05 {
                    pos.y = sohle(p, y);
                    (STEIN, z.zwischen(0.15, 0.5))
                } else {
                    continue;
                }
            } else if y < 0.30 {
                pos.y = sohle(p, y);
                // Belts of reed with open shore between them.
                let guertel = rauschen(p[0] * 0.09, p[1] * 0.09, 418);
                if guertel > 0.47 && wurf < 0.85 && self.frei(p) {
                    (SCHILF, z.zwischen(0.70, 1.35))
                } else if wurf < 0.10 {
                    (STEIN, z.zwischen(0.10, 0.42))
                } else {
                    continue;
                }
            } else if land.ist_fels(p) {
                if wurf < 0.022 {
                    (if insel > 0.5 { FELS } else { BLOCK }, z.zwischen(1.1, 2.5))
                } else if wurf < if insel > 0.5 { 0.062 } else { 0.03 } {
                    (STEIN, z.zwischen(0.3, 1.2))
                } else if wurf < 0.12 {
                    (GRAS, z.zwischen(0.45, 0.85))
                } else {
                    continue;
                }
            } else if y < 0.62 {
                if wurf < 0.05 {
                    (STEIN, z.zwischen(0.10, 0.45))
                } else if wurf < 0.22 {
                    (GRAS, z.zwischen(0.5, 1.0))
                } else {
                    continue;
                }
            } else if nass > WASSER {
                // Rushes stand in the shallow of a pool, further in the water is black and bare.
                if nass < WASSER + 0.12 && trift > 0.45 && wurf < 0.6 {
                    (SCHILF, z.zwischen(0.38, 0.62))
                } else {
                    continue;
                }
            } else if nass > 0.08 && trift > 0.52 && wurf < 0.30 {
                // Around it tussocks of them, and cotton grass in whole drifts.
                if trift > 0.60 || nass < WASSER - 0.2 { (RISPEN, z.zwischen(0.30, 0.62)) } else { (SCHILF, z.zwischen(0.34, 0.62)) }
            // What has leaves keeps its whole width out of the water.
            } else if self.bach && (rinne(g, daten, p) || baeche.am(p, 0.6)) {
                if wurf < 0.30 { (STEIN, z.zwischen(0.10, 0.36)) } else { continue }
            } else if wald > 0.45 {
                if wurf < 0.0045 && land.steil(p) < 0.19 {
                    // Which kind follows from the place, the dice must not be asked: else everything behind them moves.
                    (totholz(((p[0] * 0.37 + p[1] * 0.71).rem_euclid(1.) * TOTHOLZ.len() as f32) as usize), z.zwischen(0.62, 1.31))
                } else if wurf < 0.085 {
                    (FARN, z.zwischen(0.62, 1.25))
                } else if (0.099..0.105).contains(&wurf) {
                    (if insel > 0.5 { FELS } else { STEIN }, z.zwischen(0.35, 0.9))
                } else {
                    continue;
                }
            } else if wald > 0.10 && wurf < 0.055 {
                // The edge of the wood is a hem of fern, and of the bushes that the rules put there.
                if wurf < 0.030 {
                    continue;
                }
                (FARN, z.zwischen(0.6, 1.1))
            } else if platte > 0.3 && wurf < 0.07 {
                // Between the slabs lie what the frost has split off, now and then a block, and tufts in the clefts.
                match wurf {
                    ..0.006 => (if insel > 0.5 { FELS } else { BLOCK }, z.zwischen(0.5, 1.5)),
                    ..0.04 => (STEIN, z.zwischen(0.15, 0.7)),
                    _ => (GRAS, z.zwischen(0.35, 0.7)),
                }
            } else if wurf < 0.0018 && insel > 0.55 {
                (if insel > 0.68 { FELS } else { BLOCK }, z.zwischen(0.7, 1.7))
            } else if self.geroell && y > 4. && wurf < 0.02 && insel > 0.37 {
                (STEIN, z.zwischen(0.12, 0.72))
            } else if wurf < 0.62 * blume {
                (self.sorte(p), z.zwischen(0.62, 1.12))
            } else if wurf < 0.62 * blume + 0.40 * hoch {
                if insel > 0.78 { (RISPEN, z.zwischen(0.50, 0.85)) } else { (GRAS, z.zwischen(0.60, 1.15)) }
            } else if wurf > 0.965 - 0.05 * insel {
                // Daisies and tufts on the green, wherever nobody walks.
                (if insel > 0.56 { self.sorte(p) } else { GRAS }, z.zwischen(0.38, 0.72))
            } else {
                continue;
            };
            // No boulder grows through a trunk or its stump.
            let platz = if ist_totholz(art) { 1.5 * k } else { 0.4 + 0.8 * k };
            if (matches!(art, STEIN | FELS | BLOCK) || ist_totholz(art)) && k > 0.3 && self.am_stamm(p, platz) {
                // As many dice as ever, see above.
                if ist_totholz(art) && !(wurf < 0.003 && self.am_stamm(p, 1.4 * k)) {
                    (z.zahl(), z.zahl());
                }
                continue;
            }
            if matches!(art, FELS | BLOCK) {
                // Rubble and tufts gather around the big ones.
                for i in 0..6 {
                    let q = pos + radial(z.zahl() * TAU) * k * z.zwischen(0.95, 1.7);
                    let q = ort(land, [q.x, q.z]);
                    let r = z.zwischen(0.14, 0.42) * k.min(1.4);
                    if q.y > 0.21 {
                        orte[if i < 3 { STEIN } else { GRAS }].push(halm(q, z.zahl() * TAU, if i < 3 { r } else { 0.4 + r }, if i < 3 { r } else { 0.4 + r }));
                    }
                }
            }
            match art {
                STEIN | FELS | BLOCK => schatten.push((pos, k * 1.30, 0.62)),
                FARN | SCHILF => schatten.push((pos, k * 0.45, 0.25)),
                _ => (),
            }
            let h = if matches!(art, FELS | BLOCK) { z.zwischen(0.75, 1.35) } else { z.zwischen(0.8, 1.15) };
            let mut t = halm(pos, z.zahl() * TAU, k, k * h);
            if ist_totholz(art) {
                // A trunk lies on the ground with both ends.
                let x = t.basis.col_a() / k;
                let hoch = |s: f32| ort(land, [pos.x + x.x * s * k, pos.z + x.z * s * k]);
                let (a, b) = (hoch(-1.3), hoch(1.1));
                let lang = (b - a).normalized();
                let quer = lang.cross(Vector3::UP).normalized();
                t.basis = Basis::from_cols(lang * k, quer.cross(lang) * k, quer * k);
                t.origin.y = a.y + (b.y - a.y) * 0.54;
                (-1..=1).for_each(|i| schatten.push((t.origin + lang * k * i as f32 * 0.9, k * 0.5, 0.5)));
            }
            orte[art].push(t);
        }
        // Out of the middle of the rock rise crags: slabs leaning on each other, all along the same strike.
        for (a, b) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
            let p = [x + 8. * a as f32 + z.zwischen(1.5, 6.5), v + 8. * b as f32 + z.zwischen(1.5, 6.5)];
            let streich = 0.7 + 1.1 * rauschen(p[0] / 40., p[1] / 40., 5113);
            let tief = |r: f32| (0..8).all(|k| land.ist_fels([p[0] + r * (k as f32 * 0.785).sin(), p[1] + r * (k as f32 * 0.785).cos()]));
            let (gross, zahl) = if tief(5.5) {
                (1., 6)
            } else if tief(3.) {
                (0.6, 4)
            } else {
                continue;
            };
            for i in 0..zahl {
                let l = (i as f32 - (zahl - 1) as f32 / 2.) * 1.5 * gross;
                let q = ort(land, [p[0], p[1]]) + radial(streich) * l + radial(streich + 1.57) * z.zwischen(-0.9, 0.9) * gross;
                let q = ort(land, [q.x, q.z]);
                // Highest in the middle, tapering off to both ends.
                let k = gross * z.zwischen(1.7, 2.6) * (1. - 0.12 * l.abs() / gross);
                if !(0..4).all(|j| land.ist_fels([q.x + k * (j as f32 * 1.571).sin(), q.z + k * (j as f32 * 1.571).cos()])) {
                    continue;
                }
                let art = if i % 2 == 0 { FELS } else { BLOCK };
                orte[art].push(halm(q - Vector3::UP * 0.25 * k, streich + 1.57 + z.zwischen(-0.25, 0.25), k, k * z.zwischen(1.0, 1.75)));
                schatten.push((q, k * 1.25, 0.6));
            }
        }
        for b in self.buesche.get(&quadrat_von([x, v])).into_iter().flatten() {
            let &&regeln::dickicht::Busch(p, k, hoch, dreh) = b;
            let (k, hoch) = if g == Gegend::TAL { (k, hoch) } else { gestalt(land.landstrich(p), k, hoch) };
            orte[BUSCH].push(halm(ort(land, p), dreh, k, k * hoch));
            schatten.push((ort(land, p), k * 1.1, 0.56));
        }
        // Dead wood lies in no bush, and no stone or fern stands in it.
        let am_holz = |t: &Transform3D, q: Vector3, luft: f32| {
            let (weg, lang) = (q - t.origin, t.basis.col_a());
            let s = (weg.dot(lang) / lang.length_squared()).clamp(-1.6, 1.6);
            let ab = weg - lang * s;
            ab.x.hypot(ab.z) < luft + 0.25 * lang.length()
        };
        // Whoever has to go takes his shadow along.
        let mut raeume = |hier: &mut Vec<Transform3D>, stoert: &dyn Fn(&Transform3D) -> bool| {
            hier.retain(|t| {
                let weg = stoert(t);
                if weg {
                    schatten.retain(|(o, ..)| (-1..=1).all(|i| o.distance_squared_to(t.origin + t.basis.col_a() * i as f32 * 0.9) > 0.001));
                }
                !weg
            });
        };
        let buesche: Vec<_> = orte[BUSCH].iter().map(|b| (b.origin, 0.75 * b.basis.col_a().length())).collect();
        for a in (0..TOTHOLZ.len()).map(totholz) {
            raeume(&mut orte[a], &|t| buesche.iter().any(|&(o, r)| am_holz(t, o, r)));
        }
        let holz: Vec<_> = (0..TOTHOLZ.len()).flat_map(|i| orte[totholz(i)].clone()).collect();
        for (a, breit) in [(STEIN, 0.9), (FELS, 1.), (BLOCK, 1.), (FARN, 0.25)] {
            raeume(&mut orte[a], &|t| holz.iter().any(|h| am_holz(h, t.origin, breit * t.basis.col_a().length())));
        }
        // Nobody pitches a tent among boulders.
        for a in [FELS, BLOCK, STEIN] {
            orte[a].retain(|t| self.lager.iter().all(|&l| regeln::abstand(l, [t.origin.x, t.origin.z]) > 6.5 + t.basis.col_a().length()));
        }
        Quadrat { orte, schatten }
    }
}

impl Ernte {
    fn neu(land: &Land, adern: &[[f32; 2]], daten: &[u8], mut schatten: Arc<Vec<u8>>, gruen: &[u8]) -> Self {
        let mut staemme = HashMap::<_, Vec<_>>::new();
        land.baeume.iter().for_each(|b| staemme.entry(acht(b.ort)).or_default().push(b.ort));
        let mut buesche = HashMap::<_, Vec<_>>::new();
        land.buesche.iter().for_each(|b| buesche.entry(quadrat_von(b.0)).or_default().push(b));
        let geroell = land.talart() == regeln::tal::Talart::Steingrund;
        let tuempel = Tuempel::neu(land);
        let grund = Grund {
            tuempel: &tuempel,
            land,
            daten,
            gruen,
            lager: land.gebiete.iter().filter_map(|g| g.lager).collect(),
            bach: crate::boden::hat_bach(land),
            geroell,
            buesche,
            staemme,
        };
        let g = Gegend::von(land);
        let n = g.n;
        let zahl = n / QUADRAT as usize;
        // The columns run along z, as they always have: the dice are thrown in this order.
        let ecke = |k: usize| [0, 1].map(|a| [k / zahl, k % zahl][a] as f32 * QUADRAT + g.ecke[a]);
        let mut z = Zufall(0x82e713fee14177);
        let mut quadrate = vec![];
        if g == Gegend::TAL {
            // One pair of dice for all of it, as ever: nothing in a known valley moves.
            for k in 0..zahl * zahl {
                let samen = Zufall(z.0);
                halme(ecke(k), &mut z, land, daten, &tuempel);
                quadrate.push((samen, grund.quadrat(ecke(k), &mut z)));
            }
        } else {
            // Each square has its own, so that several hands can sow.
            let eigen = |k: usize| Zufall((k as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x82e713fee14177);
            let alle: Vec<_> = (0..zahl * zahl).collect();
            let haende = std::thread::available_parallelism().map_or(2, |k| k.get() / 2).clamp(1, 6);
            std::thread::scope(|s| {
                let faeden: Vec<_> = alle
                    .chunks(alle.len().div_ceil(haende))
                    .map(|teil| s.spawn(|| teil.iter().map(|&k| (eigen(!k), grund.quadrat(ecke(k), &mut eigen(k)))).collect::<Vec<_>>()))
                    .collect();
                faeden.into_iter().for_each(|f| quadrate.extend(f.join().unwrap_or_else(|e| std::panic::resume_unwind(e))));
            });
        }
        let breit = n / crate::karte::KACHEL;
        let mut gross: Vec<[Vec<Transform3D>; ARTEN]> = (0..breit * breit).map(|_| Default::default()).collect();
        let mut samen = vec![];
        for (k, (s, mut q)) in quadrate.into_iter().enumerate() {
            samen.push((ecke(k), s));
            q.schatten.iter().for_each(|&(o, weit, stark)| abdunkeln(g, &mut schatten, o, weit, stark));
            let [a, b] = [k / zahl, k % zahl].map(|i| i / 2);
            for (alle, neu) in gross[a * breit + b].iter_mut().zip(&mut q.orte) {
                alle.append(neu);
            }
        }
        let mut arten = vec![];
        for (i, orte) in gross.iter().enumerate() {
            let mitte = ort(land, [0, 1].map(|a| ([i / breit, i % breit][a] as f32 + 0.5) * KACHEL + g.ecke[a]));
            arten.push((WIESE, 101., saee(land, mitte, &wiese(orte))));
            let fest = [(FELS, 271.), (BLOCK, 271.), (BUSCH, BUSCH_NAH), (SCHILF, 201.), (SEEROSE, 201.), (STEIN, 96.), (FARN, 89.)];
            for (a, bis) in fest.into_iter().chain((0..TOTHOLZ.len()).map(|i| (totholz(i), 151.))) {
                arten.push((a, bis, saee(land, mitte, &[(0, &orte[a])])));
            }
        }
        // Mushrooms: at the foot of one tree in five, where it is dark enough. No dice, or everything behind them would move.
        let mut pilze: HashMap<usize, [Vec<Transform3D>; PILZSORTEN]> = HashMap::new();
        for b in land.baeume.iter().filter(|b| b.wuchs > 0.7) {
            let eigen = |k: f32| (b.ort[0] * 7.31 * k + b.ort[1] * 3.97).rem_euclid(1.);
            if eigen(1.) > 0.2 {
                continue;
            }
            for i in 0..1 + (eigen(5.) * 2.6) as usize {
                let a = eigen(1.7) * TAU + i as f32 * 1.1;
                let q = Vector3::new(b.ort[0], 0., b.ort[1]) + radial(a) * (0.75 + 0.7 * eigen(2.3 + i as f32));
                let p = ort(land, [q.x, q.z]);
                if p.y < 0.7 || wald(g, daten, [p.x, p.z]) < 0.3 || land.ist_fels([p.x, p.z]) || rinne(g, daten, [p.x, p.z]) {
                    continue;
                }
                let [x, v] = [p.x, p.z].map(|v| ((v + n as f32 / 2.) / KACHEL).clamp(0., breit as f32 - 1.) as usize);
                let k = 0.8 + 0.6 * eigen(3.1 + i as f32);
                pilze.entry(x * breit + v).or_default()[(eigen(11.) * PILZSORTEN as f32) as usize].push(halm(p, a * 5., k, k));
            }
        }
        for (i, orte) in pilze {
            let mitte = ort(land, [i / breit, i % breit].map(|k| (k as f32 + 0.5) * KACHEL - n as f32 / 2.));
            let sorten: Vec<_> = orte.iter().enumerate().map(|(k, o)| (PILZ_ERSTER + k, o.as_slice())).collect();
            arten.push((PILZE, 58., saee(land, mitte, &sorten)));
        }
        let mut haufen = vec![];
        // Angular clumps of outcrop, clustered along short seams.
        for &ader in adern {
            let mitte = ort(land, ader);
            let mut brocken = Vec::new();
            for j in 0..7 {
                let a = z.zahl() * TAU;
                let p = mitte + radial(a) * z.zwischen(0.35, 4.9);
                for i in 0..6 {
                    let q = p + radial(a + 1.1) * (i as f32 - 2.) * 0.38 + radial(z.zahl() * TAU) * 0.46;
                    let k = z.zwischen(0.23, 0.87) * (1. - 0.08 * j as f32);
                    let pos = ort(land, [q.x, q.z]);
                    brocken.push(halm(pos, a, k, k * z.zwischen(0.65, 1.43)));
                }
            }
            haufen.push(saee(land, mitte, &[(0, &brocken)]));
        }
        Self { halme: samen, gross: arten, adern: haufen, schatten }
    }
}

#[cfg(test)]
mod proben {
    use super::*;
    #[test]
    fn vorsortiert_waechst_dasselbe() {
        // The first small valley with brooks of its own, a wide land takes minutes to throw.
        let welt = (5000..5040).map(Welt::neu).find(|w| w.land.laeufe.iter().flatten().count() > 200).unwrap();
        let land = &welt.land;
        let (mut z, mut nass) = (Zufall(77), 0);
        let innen = |ecke: [f32; 2], p: [f32; 2]| [0, 1].iter().all(|&a| p[a] >= ecke[a] && p[a] < ecke[a] + QUADRAT);
        // Around the brooks, where it matters.
        for q in land.laeufe.iter().flatten().step_by(3) {
            let ecke = quadrat_von([q[0] + z.zwischen(-6., 6.), q[1] + z.zwischen(-6., 6.)]).map(|k| k as f32 * QUADRAT);
            let baeche = Baeche::neu(land, ecke, 1.);
            for _ in 0..24 {
                let p = [ecke[0] + z.zahl() * QUADRAT, ecke[1] + z.zahl() * QUADRAT];
                assert_eq!(baeche.am(p, 0.6), land.am_bach(p, 0.6), "{p:?}");
                nass += baeche.am(p, 0.6) as usize;
            }
        }
        assert!(nass > 50);
        assert!(land.buesche.iter().all(|b| innen(quadrat_von(b.0).map(|k| k as f32 * QUADRAT), b.0)));
    }
}
