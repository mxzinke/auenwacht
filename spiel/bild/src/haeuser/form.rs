//! The shape of a house: worked out beside the game, kept once for all houses that look alike.
use super::*;
/// The snow along the eaves. Finding the open edges takes long, so it is done beside the game.
pub(super) enum Saum {
    Kommt(std::sync::mpsc::Receiver<Option<zimmerei::Netz>>),
    Da(Option<Gd<ArrayMesh>>),
}
/// One after the other, in a thread of its own.
pub(super) fn saum_nebenher(netze: Vec<zimmerei::Netz>) -> std::sync::mpsc::Receiver<Option<zimmerei::Netz>> {
    type Auftrag = (Vec<zimmerei::Netz>, std::sync::mpsc::Sender<Option<zimmerei::Netz>>);
    static WERKSTATT: std::sync::OnceLock<std::sync::mpsc::Sender<Auftrag>> = std::sync::OnceLock::new();
    let (hin, her) = std::sync::mpsc::channel();
    let werkstatt = WERKSTATT.get_or_init(|| {
        let (hin, her) = std::sync::mpsc::channel::<Auftrag>();
        std::thread::spawn(move || her.iter().for_each(|(n, zurueck)| drop(zurueck.send(zimmerei::schnee::saum(&n)))));
        hin
    });
    let _ = werkstatt.send((netze, hin));
    her
}
pub struct Form {
    pub(super) treffer: treffer::Grenzen,
    pub(super) scheiben: Vec<crate::formen::Scheibe>,
    pub bau: zimmerei::Bau,
    /// For a castle: how high it is over each metre of its ground.
    pub(super) hoehen: (usize, Vec<f32>),
    pub traufe: Vec<Vector3>,
    pub(super) saum: std::cell::RefCell<Saum>,
    pub(super) nah: Gd<ArrayMesh>,
    pub(super) fern: Gd<ArrayMesh>,
    pub(super) schatten: Gd<ArrayMesh>,
    pub(super) dreht: Vec<(Gd<ArrayMesh>, Vector3, Vector3)>,
    pub(super) weg: Option<Gd<ArrayMesh>>,
    pub(super) geruest: Option<Gd<ArrayMesh>>,
}
/// All of a shape that can be worked out without Godot.
pub(super) struct Rohform {
    pub(super) treffer: treffer::Grenzen,
    pub(super) scheiben: Vec<crate::formen::Scheibe>,
    pub(super) traufe: Vec<Vector3>,
    pub(super) nah: Vec<Rohflaeche>,
    pub(super) fern: Vec<Rohflaeche>,
    pub(super) schatten: Vec<Rohflaeche>,
    pub(super) dreht: Vec<(Vec<Rohflaeche>, Vector3, Vector3)>,
    pub(super) weg: Option<Vec<Rohflaeche>>,
    pub(super) geruest: Option<Vec<Rohflaeche>>,
    pub(super) bau: zimmerei::Bau,
    pub(super) hoehen: (usize, Vec<f32>),
    /// Near, far and shade already packed for Godot, by whoever worked beside the game.
    pub(super) gepackt: Option<Hinueber<[Gd<ArrayMesh>; 3]>>,
}
/// Where water runs off the roofs, a place every half metre: along each edge at the foot of a slope with no roof right below it.
fn traufen(netze: &[zimmerei::Netz]) -> Vec<Vector3> {
    let flaechen: Vec<[Vector3; 3]> = netze
        .iter()
        .filter(|n| matches!(n.stoff, zimmerei::Stoff::Schindel | zimmerei::Stoff::Ziegel | zimmerei::Stoff::Stroh))
        .flat_map(|n| n.index.chunks_exact(3).map(|d| [0, 1, 2].map(|k| Vector3::from_array(n.ort[d[k] as usize]))))
        .collect();
    let flach = |p: Vector3| Vector2::new(p.x, p.z);
    // By the metre, so that nobody looks through the whole castle for each edge.
    let mut felder: std::collections::HashMap<(i32, i32), Vec<usize>> = Default::default();
    let feld = |x: f32, z: f32| (x.floor() as i32, z.floor() as i32);
    for (i, d) in flaechen.iter().enumerate() {
        let (a, b) = d.iter().fold((d[0], d[0]), |(a, b), p| (a.coord_min(*p), b.coord_max(*p)));
        let (a, b) = (feld(a.x, a.z), feld(b.x, b.z));
        for x in a.0..=b.0 {
            for z in a.1..=b.1 {
                felder.entry((x, z)).or_default().push(i);
            }
        }
    }
    // Whether some roof lies at `p` or within half a metre below it.
    let gedeckt = |p: Vector3| {
        felder.get(&feld(p.x, p.z)).into_iter().flatten().any(|&i| {
            let [a, b, c] = flaechen[i];
            let (u, v, w) = (flach(b - a), flach(c - a), flach(p - a));
            let f = u.cross(v);
            let (s, t) = (w.cross(v) / f, u.cross(w) / f);
            f.abs() > 1e-5 && s >= 0. && t >= 0. && s + t <= 1. && (-0.5..0.15).contains(&(a.y + (b.y - a.y) * s + (c.y - a.y) * t - p.y))
        })
    };
    let mut orte: Vec<Vector3> = vec![];
    for d in &flaechen {
        let n = crate::formen::richtung((d[2] - d[0]).cross(d[1] - d[0]), Vector3::UP);
        let n = if n.y < 0. { -n } else { n };
        if !(0.31..0.97).contains(&n.y) {
            continue;
        }
        let ab = Vector3::new(n.x, 0., n.z) / n.x.hypot(n.z);
        for k in 0..3 {
            let (a, b, c) = (d[k], d[(k + 1) % 3], d[(k + 2) % 3]);
            let lang = a.distance_to(b);
            if lang < 0.05 || a.y.min(b.y) < 1.8 || (a.y - b.y).abs() > 0.3 * lang || c.y < a.y.min(b.y) {
                continue;
            }
            let teile = (lang / 0.5).ceil();
            for i in 0..teile as usize {
                let p = a.lerp(b, (i as f32 + 0.5) / teile);
                if !gedeckt(p + ab * 0.12) && orte.iter().all(|o| o.distance_squared_to(p) > 0.04) {
                    orte.push(p + ab * 0.05);
                }
            }
        }
    }
    orte
}
/// Once packed, only the board on its bracket and the obstacles for the travelling master need
/// the near vertices. Picking, mill wings and snow use the far triangles and their building order.
fn plan(mut bau: zimmerei::Bau) -> zimmerei::Bau {
    bau.dreht = vec![];
    if bau.form.is_none() && bau.schild().is_none() {
        bau.nah = vec![];
    }
    for n in &mut bau.nah {
        n.folge = vec![];
    }
    for n in bau.nah.iter_mut().chain(&mut bau.fern) {
        n.normale = vec![];
        n.uv = vec![];
        n.farbe = vec![];
    }
    bau
}
impl Rohform {
    /// Everything that takes time, for a thread beside the game.
    fn packe(mut self) -> Self {
        self.gepackt = Some(Hinueber([&mut self.nah, &mut self.fern, &mut self.schatten].map(|f| packen(f))));
        self
    }
    pub(super) fn neu(art: Art, saat: u64) -> Self {
        let (mut weg, mut geruest) = (None, None);
        if art == Art::Stadtkirche {
            let k = crate::kirche::aus_schluessel(saat);
            let bau = zimmerei::kirche(k);
            let hoehen = bau.hoehen();
            let geruest = zimmerei::kirche_geruest(k).map(|g| rohnetz(&g.nah));
            return Self { hoehen, geruest, ..Self::gebaut(bau, zimmerei::kirche_notwand(k).map(|n| n.nah), true) };
        }
        if let Some(b) = nachbarn::burg(saat).filter(|_| art == Art::Burg) {
            let bau = b.baue();
            let hoehen = bau.hoehen();
            return Self { hoehen, ..Self::gebaut(bau, None, true) };
        }
        let bau = match art {
            Art::Weinberg => zimmerei::wein::berg(art.plan().mass, saat as u16 % 3, &|_| 0.),
            Art::Kelter => {
                let mut bau = zimmerei::wein::kelter(saat % 8 * 7919 + art as u64);
                bau.schmiege(schmal(saat >> 8));
                bau
            }
            // While the masons are at work only what the next stage keeps.
            Art::Burg if saat >= UMBAU => {
                let (mut alt, neu) = (zimmerei::burg_stufe((saat - UMBAU) as u8, 0), zimmerei::burg_stufe((saat - UMBAU) as u8 + 1, 0));
                alt.nah = schnitt(&neu.nah, alt.nah, true);
                alt.fern = schnitt(&neu.fern, alt.fern, true);
                let bleibt = |v: &[[f32; 3]], p: &[f32; 3]| v.iter().any(|q| (0..3).all(|k| (p[k] - q[k]).abs() < 0.05));
                alt.rauch.retain(|p| bleibt(&neu.rauch, p));
                alt.lichter.retain(|p| bleibt(&neu.lichter, p));
                alt
            }
            Art::Burg if saat == AUSGUCK => zimmerei::burg_ausguck(0),
            Art::Burg => zimmerei::burg_stufe(saat as u8, 0),
            // What the next stage has and this one has not.
            _ if art.burgteil() => {
                let stufe = Art::BURG.iter().position(|a| *a == art).unwrap_or(0) as u8;
                let (alt, mut neu) = (zimmerei::burg_stufe(stufe, 0), zimmerei::burg_stufe(stufe + 1, 0));
                weg = Some(schnitt(&neu.nah, alt.nah.clone(), false));
                (neu.nah, neu.fern) = (schnitt(&alt.nah, neu.nah, false), schnitt(&alt.fern, neu.fern, false));
                (neu.lichter, neu.rauch, neu.dampf, neu.dreht) = (vec![], vec![], vec![], vec![]);
                geruest = Some(rohnetz(&zimmerei::burg_geruest(stufe + 1).nah));
                neu
            }
            _ => {
                let (art, los) = (zart(art).unwrap(), saat % 8 * 7919 + art as u64);
                if matches!(art, zimmerei::Art::Acker | zimmerei::Art::Weide) {
                    return Self::aus(zimmerei::baue_ohne(art, los, (saat >> 8) as u32), weg);
                }
                let mut bau = nachbarn::strich(saat).map_or_else(|| zimmerei::baue(art, los), |s| zimmerei::baue_dort(art, los, s));
                bau.schmiege(schmal(saat >> 8));
                bau
            }
        };
        let hoehen = bau.hoehen();
        Self { hoehen, geruest, ..Self::gebaut(bau, weg, true) }
    }
    /// A fence goes up and down with the ground, post by post. What has legs or a roof stays in shape and follows as a whole.
    pub(super) fn am_hang(welt: &Welt, b: &regeln::bauen::Bau, ohne: u32) -> Self {
        let null = boden(welt, b.art, b.ort, b.dreh);
        let y = |p: [f32; 2]| welt.land.y(b.welt(p)) - null;
        if b.art == Art::Weinberg {
            // Stone by stone on the ground there: drawn over the slope afterwards every stone of it would stand askew.
            return Self::aus(zimmerei::wein::berg(b.art.plan().mass, b.wein.herbste, &y), None);
        }
        let mut bau = zimmerei::baue_ohne(zart(b.art).unwrap(), b.saat % 8 * 7919 + b.art as u64, ohne);
        let starr: Vec<([f32; 2], [f32; 2], f32)> = if b.art == Art::Weide {
            vec![
                (
                    [-3.514, -4.044],
                    [3.25, 2.75],
                    [[-2.2, -1.5], [2.2, -1.5], [-2.2, 1.5], [2.2, 1.5]].map(|d| y([d[0] - 3.514, d[1] - 4.044])).into_iter().fold(f32::MAX, f32::min),
                ),
                ([3.756, 3.583], [1.3, 1.3], y([3.756, 3.583])),
            ]
        } else if b.art == Art::Hopfengarten {
            vec![]
        } else {
            vec![([3.347, 2.473], [1.2, 1.2], y([3.347, 2.473]))]
        };
        let hub = |x: f32, z: f32| starr.iter().find(|(m, r, _)| (x - m[0]).abs() < r[0] && (z - m[1]).abs() < r[1]).map_or_else(|| y([x, z]), |s| s.2);
        for n in bau.nah.iter_mut().chain(&mut bau.fern) {
            for p in &mut n.ort {
                // Feet and litter follow the ground all the same.
                p[1] += if p[1] < 0.08 { y([p[0], p[2]]) } else { hub(p[0], p[2]) };
            }
        }
        // The wings of the gate hang between their posts and follow like the rest of the fence.
        for d in &mut bau.dreht {
            let fuss = y([d.ort[0], d.ort[2]]);
            for p in d.netz.iter_mut().flat_map(|n| &mut n.ort) {
                p[1] += y([d.ort[0] + p[0], d.ort[2]]) - fuss;
            }
            d.ort[1] += fuss;
        }
        for p in &mut bau.plaetze {
            p.ort[1] += y([p.ort[0], p.ort[2]]);
        }
        Self::aus(bau, None)
    }
    pub(super) fn aus(bau: zimmerei::Bau, weg: Option<Vec<zimmerei::Netz>>) -> Self {
        Self::gebaut(bau, weg, false)
    }
    /// `fest`: worked out beside the game, so there is time to find out what nobody sees of it.
    pub(super) fn gebaut(bau: zimmerei::Bau, weg: Option<Vec<zimmerei::Netz>>, fest: bool) -> Self {
        let v = |a: [f32; 3]| Vector3::from_array(a);
        let dreht = bau.dreht.iter().map(|d| (rohnetz(&d.netz), v(d.ort), crate::formen::richtung(v(d.achse), Vector3::UP))).collect();
        let scheiben = bau.nah.iter().filter(|n| n.stoff == zimmerei::Stoff::Glas).flat_map(crate::formen::scheiben).filter(|s| s.mitte.y < 3.25).collect();
        let traufe = traufen(&bau.fern);
        Self {
            treffer: treffer::Grenzen::neu(&bau.fern),
            scheiben,
            traufe,
            nah: if fest { crate::formen::rohnetz_haus(&bau.nah) } else { rohnetz(&bau.nah) },
            fern: rohnetz(&bau.fern),
            schatten: rohschatten(&bau.fern),
            dreht,
            weg: weg.map(|w| rohnetz(&w)),
            geruest: None,
            bau: plan(bau),
            hoehen: Default::default(),
            gepackt: None,
        }
    }
}
/// What decides about the shapes of houses besides their kind.
#[derive(Default)]
pub(super) struct Plan {
    /// Of the others only where the eye is near, with the number of their landscape.
    pub(super) wehr: (u64, HashMap<u32, (zimmerei::Wehrbau, u64, Option<u8>)>),
    /// Where everything stands, whose roof has to be narrower for a neighbour and which field shares a fence.
    pub(super) eng: (u64, HashMap<u32, u64>),
    /// Fields and pastures on uneven ground, and how it lies there. Asked again when the ground has moved.
    pub(super) haenge: ((u32, usize, u32), HashMap<u32, u64>),
}
impl Plan {
    /// The key of a shape that no other house has.
    fn allein(&self, b: &regeln::bauen::Bau) -> Option<u64> {
        let eng = self.eng.1.get(&b.id).copied().unwrap_or(0) << 8;
        self.wehr.1.get(&b.id).map(|g| g.1).or_else(|| self.haenge.1.get(&b.id).map(|h| h ^ eng))
    }
    /// Such a shape.
    pub(super) fn forme(&self, welt: &Welt, b: &regeln::bauen::Bau) -> Rohform {
        if let Some((g, _, strich)) = self.wehr.1.get(&b.id) {
            let pfloecke = (b.fortschritt() < 0.33 && b.wehr.as_ref().is_some_and(|w| w.steht.is_none())).then(|| g.absteckung().nah);
            return Rohform::aus(g.baue_dort(*strich), pfloecke);
        }
        Rohform::am_hang(welt, b, self.eng.1.get(&b.id).copied().unwrap_or(0) as u32)
    }
    /// `nahe`: the lords whose villages are put up house by house.
    pub(super) fn frisch(&mut self, welt: &Welt, nahe: &[u8]) {
        let dort = || welt.herrschaften.liste.iter().filter(|h| nahe.contains(&h.nr)).flat_map(|h| h.dorf.bauten.iter().map(|b| (Some(h.platz.strich as u8), b)));
        let stempel = nahe.iter().fold(crate::wehr::stempel(welt), |s, nr| s.wrapping_mul(31) ^ (*nr as u64 + 1));
        if self.wehr.0 != stempel {
            let _p = landschaft::profil::teil("Haus Gestalt");
            let karte = welt.bauten.iter().map(|b| (None, b)).chain(dort()).filter(|(_, b)| b.wehr.is_some()).map(|(strich, b)| {
                let g = crate::wehr::gestalt(welt, b, b.stufe);
                let s = crate::wehr::schluessel(&g, b.wehr.as_ref().and_then(|w| w.steht));
                (b.id, (g, strich.map_or(s, |n| s ^ nachbarn::dort(n)), strich))
            });
            self.wehr = (stempel, karte.collect());
        }
        // Whoever gets a close neighbour shortens the roof on that side.
        let orte = welt.bauten.iter().fold(welt.bauten.len() as u64, |h, b| {
            (h ^ b.id as u64).wrapping_mul(0x100000001b3)
                ^ (b.ort[0].to_bits() as u64) << 16
                ^ b.ort[1].to_bits() as u64
                ^ (b.dreh.to_bits() as u64) << 24
                ^ b.fertig() as u64
                ^ (b.scheuche as u64) << 1
        });
        if self.eng.0 != orte {
            let daecher = welt.enge_dachraender().into_iter().map(|(id, u)| (id, packe(u)));
            self.eng = (orte, daecher.chain(welt.doppelte_zaeune().into_iter().map(|(id, z)| (id, z as u64))).collect());
            // A scarecrow only where somebody has put one up.
            for b in welt.bauten.iter().filter(|b| b.art == Art::Acker && !b.scheuche) {
                *self.eng.1.entry(b.id).or_default() |= zimmerei::OHNE_SCHEUCHE as u64;
            }
        }
        // The vines grow stout in their first two years.
        let reben = welt.bauten.iter().filter(|b| b.art == Art::Weinberg).map(|b| b.wein.herbste.min(2) as u32).sum();
        let gelaende = (welt.land.gestalt, welt.bauten.len() + dort().count() * 1000, reben);
        if self.haenge.0 != gelaende {
            let zaeune = welt.bauten.iter().chain(dort().map(|b| b.1)).filter(|b| matches!(b.art, Art::Acker | Art::Weide | Art::Weinberg | Art::Hopfengarten));
            self.haenge = (gelaende, zaeune.map(|b| (b.id, hang(welt, b))).filter(|h| h.1 > 0).collect());
        }
    }
}
/// The shapes a village needs that are the same everywhere, each once.
pub(super) fn verschieden(welt: &Welt, plan: &Plan) -> Vec<(Art, u64)> {
    let umbau = welt.bauten.iter().any(|b| b.art.burgteil());
    let offen = welt
        .bauten
        .iter()
        .filter(|b| b.kirche.is_none() && b.art != Art::Stadtkirche && zart(b.art).is_some() && !plan.wehr.1.contains_key(&b.id) && !plan.haenge.1.contains_key(&b.id));
    let mut wer: Vec<_> = offen
        .map(|b| {
            let eng = plan.eng.1.get(&b.id).copied().unwrap_or(0) << 8;
            schluessel(b.art, if b.art == Art::Burg { b.stufe as u64 + if umbau { UMBAU } else { eng } } else { b.saat % 8 + eng })
        })
        .collect();
    let mut da = std::collections::HashSet::new();
    wer.retain(|k| da.insert(*k));
    wer
}
/// The houses of a village, worked out on the other cores while the ground is still being laid.
pub struct Vorarbeit(pub(super) crate::vorgriff::Vorgriff<(HashMap<(Art, u64), Rohform>, Eigene)>);
/// What stands only once: walls, gates and fences on uneven ground, by house and shape.
pub(super) type Eigene = HashMap<(u32, u64), Rohform>;
pub fn vorarbeit(welt: &Welt) -> Vorarbeit {
    let welt = welt.clone();
    Vorarbeit(crate::vorgriff::Vorgriff::neu(move |ab| {
        let ab = || ab.load(std::sync::atomic::Ordering::Relaxed);
        let mut plan = Plan::default();
        plan.frisch(&welt, &[]);
        let mut wer = verschieden(&welt, &plan);
        let kirchen: std::collections::BTreeSet<_> = welt.bauten.iter().filter(|b| b.kirche.is_some()).map(|b| crate::kirche::schluessel(crate::kirche::modell(b))).collect();
        wer.extend(kirchen.into_iter().map(|k| (Art::Stadtkirche, k)));
        let allein: Vec<_> = welt.bauten.iter().filter(|b| b.kirche.is_none()).filter_map(|b| Some((b, plan.allein(b)?))).collect();
        let gleiche = landschaft::atem::viele(&wer, |&k| (!ab()).then(|| (k, Rohform::neu(k.0, k.1).packe())));
        let eigene = landschaft::atem::viele(&allein, |&(b, stufe)| (!ab()).then(|| ((b.id, stufe), plan.forme(&welt, b).packe())));
        (gleiche.into_iter().flatten().collect(), eigene.into_iter().flatten().collect())
    }))
}
/// Has the usual houses worked out once, for the file that comes with the game: the town behind the title, the first valleys, and every kind in all its seeds.
pub fn vorrat_anlegen(titel: &str) {
    let mut wer: Vec<_> = Art::ALLE
        .into_iter()
        .filter(|a| zart(*a).is_some() && !matches!(a, Art::Burg | Art::Stadtkirche) && !a.burgteil())
        .flat_map(|a| (0..8).map(move |s| schluessel(a, s)))
        .collect();
    wer.extend(Art::BURG.iter().map(|a| schluessel(*a, 0)));
    wer.extend((0..=Art::BURG.len() as u64).chain([AUSGUCK]).map(|s| schluessel(Art::Burg, s)));
    for w in Welt::laden(titel).into_iter().chain((0..3).map(Welt::neu)) {
        let mut plan = Plan::default();
        plan.frisch(&w, &[]);
        wer.extend(verschieden(&w, &plan));
    }
    let mut da = std::collections::HashSet::new();
    wer.retain(|k| da.insert(*k));
    landschaft::atem::viele(&wer, |k| drop(Rohform::neu(k.0, k.1)));
}
/// One key for all houses of the same shape.
pub(super) fn schluessel(art: Art, saat: u64) -> (Art, u64) {
    (art, if matches!(art, Art::Burg | Art::Stadtkirche) { saat } else { saat % 8 + (saat >> 8 << 8) })
}
/// Overhangs of a roof in steps of ten centimetres, one byte for each side, 0 where nothing limits it.
pub(super) fn packe(u: [f32; 4]) -> u64 {
    u.iter().enumerate().map(|(k, x)| ((x * 10.).floor() as u64 + 1) << (8 * k)).sum()
}
pub(super) fn schmal(p: u64) -> [Option<f32>; 4] {
    [0, 1, 2, 3].map(|k| (p >> (8 * k)) & 255).map(|x| (x > 0).then(|| (x - 1) as f32 / 10.))
}
/// How the ground lies along a fence, 0 if it is level.
pub(super) fn hang(welt: &Welt, b: &regeln::bauen::Bau) -> u64 {
    use std::hash::Hasher;
    let [x, z] = b.art.plan().mass.map(|m| m / 2.);
    let null = boden(welt, b.art, b.ort, b.dreh);
    let punkte = (-4..=4).flat_map(|k| [[-x, z * k as f32 / 4.], [x, z * k as f32 / 4.], [x * k as f32 / 4., -z], [x * k as f32 / 4., z]]);
    let h: Vec<i32> = punkte.map(|p| ((welt.land.y(b.welt(p)) - null) * 20.).round() as i32).collect();
    if h.iter().all(|h| h.abs() < 2) {
        return 0;
    }
    let mut s = std::hash::DefaultHasher::new();
    h.iter().for_each(|h| s.write_i32(*h));
    s.write_u16(b.wein.herbste.min(2));
    s.finish() | 1 << 63
}
pub(crate) fn zart(a: Art) -> Option<zimmerei::Art> {
    use zimmerei::Art as Z;
    Some(match a {
        Art::Burg => Z::Burg,
        Art::Lager => Z::Lager,
        Art::Wohnhaus => Z::Wohnhaus,
        Art::Forsthuette => Z::Forsthuette,
        Art::Uferhaus => Z::Uferhaus,
        Art::Bauernhof => Z::Bauernhof,
        Art::Berghuette => Z::Berghuette,
        Art::Muehle => Z::Muehle,
        Art::Handwerkerhaus => Z::Handwerkerhaus,
        Art::Marktplatz => Z::Marktplatz,
        Art::Taverne => Z::Taverne,
        Art::Wachturm => Z::Wachturm,
        Art::Holzfaeller => Z::Holzfaeller,
        Art::Saege => Z::Saege,
        Art::Foerster => Z::Foerster,
        Art::Fischer => Z::Fischer,
        Art::Salzerei => Z::Salzerei,
        Art::Acker => Z::Acker,
        Art::Weide => Z::Weide,
        Art::Ochsenstall => Z::Ochsenstall,
        Art::Vorposten => Z::Vorposten,
        Art::Backstube => Z::Backstube,
        Art::Steinbruch => Z::Steinbruch,
        Art::Stollen => Z::Stollen,
        Art::Schmiede => Z::Schmiede,
        Art::Keller => Z::Keller,
        Art::Braukeller => Z::Braukeller,
        Art::Weinberg | Art::Hopfengarten => Z::Hopfengarten,
        Art::Kelter => Z::Braukeller,
        Art::Gaestekammer => Z::Gaestekammer,
        Art::Karrenschuppen => Z::Karrenschuppen,
        Art::Mauer => Z::Mauer,
        Art::Tor => Z::Tor,
        Art::Eckturm => Z::Eckturm,
        Art::Brunnenhaus => Z::Brunnenhaus,
        Art::Gaestehaus => Z::Gaestehaus,
        Art::Pranger => Z::Pranger,
        Art::Garten => Z::Garten,
        Art::Kapelle => Z::Kapelle,
        Art::Festplatz => Z::Festplatz,
        Art::Glockenturm => Z::Glockenturm,
        Art::Marktkreuz => Z::Marktkreuz,
        Art::Stadtkirche | Art::Weg | Art::Bergfried | Art::Palas | Art::Rundtuerme | Art::Stadtburg => return None,
    })
}
/// The ground under a house.
pub fn boden(welt: &Welt, art: Art, ort: [f32; 2], dreh: f32) -> f32 {
    welt.land.boden_unter(art, ort, dreh)
}
/// Only what is there from the beginning: no snow along eaves that are still to come.
pub(super) fn steht(mut n: zimmerei::Netz) -> zimmerei::Netz {
    n.index = n.index.chunks_exact(3).filter(|d| n.folge[d[0] as usize] <= zimmerei::FERTIG).flatten().copied().collect();
    n
}
/// The castle in between two stages.
pub(super) const UMBAU: u64 = 10;
/// Only the wooden lookout of the first castle, see `burgturm`.
pub(super) const AUSGUCK: u64 = 9;
/// The triangles of a shape that another one has too, or has not.
pub(super) fn schnitt(alt: &[zimmerei::Netz], neu: Vec<zimmerei::Netz>, gemeinsam: bool) -> Vec<zimmerei::Netz> {
    let ecken = |n: &zimmerei::Netz, d: &[u32]| {
        let mut e: Vec<[i32; 3]> = d.iter().map(|&i| n.ort[i as usize].map(|x| (x * 50.).round() as i32)).collect();
        e.sort();
        (n.stoff as u8, e)
    };
    let da: std::collections::HashSet<_> = alt.iter().flat_map(|n| n.index.chunks_exact(3).map(move |d| ecken(n, d))).collect();
    neu.into_iter()
        .map(|mut n| {
            n.index = n.index.chunks_exact(3).filter(|d| da.contains(&ecken(&n, d)) == gemeinsam).flatten().copied().collect();
            n
        })
        .collect()
}

#[cfg(test)]
mod proben {
    use super::*;
    #[test]
    fn der_plan_reicht_fuer_schild_dachschmuck_und_schnee() {
        for art in [Art::Wohnhaus, Art::Backstube, Art::Bauernhof, Art::Wachturm, Art::Muehle] {
            let bau = zimmerei::baue(zart(art).unwrap(), 17);
            let plan = plan(bau.clone());
            assert_eq!(bau.schild(), plan.schild());
            assert_eq!(bau.hoehen(), plan.hoehen());
            assert_eq!(zimmerei::schnee::saum(&bau.fern), zimmerei::schnee::saum(&plan.fern));
            for wer in 0..zimmerei::schmuck::ARTEN {
                assert_eq!(zimmerei::schmuck::schmuck(&bau, wer), zimmerei::schmuck::schmuck(&plan, wer));
            }
        }
    }
    /// The rules send the roofer up without having seen the house. Where they think the ladder stands it has to be drawn.
    #[test]
    fn das_dach_steht_wie_gezeichnet() {
        let mut b = Welt::neu(1).bauten[0].clone();
        (b.ort, b.dreh) = ([0.; 2], 0.);
        let weit = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum::<f32>().sqrt();
        let (mut tafel, mut schief) = (String::new(), vec![]);
        // On thatch he kneels where the straw lies best, less than a second from where the rules think. `klettern` makes up for it.
        let genau = |a: Art| if matches!(a, Art::Uferhaus | Art::Bauernhof) { 0.35 } else { 0.01 };
        for art in Art::ALLE.into_iter().filter(|a| zart(*a).is_some() && !a.wehr() && *a != Art::Burg) {
            (b.art, tafel) = (art, tafel + &format!("    ({art:?}, [\n"));
            for saat in 0..8 {
                b.saat = saat;
                let da = b.dachplan();
                let Some(d) = zimmerei::baue(zart(art).unwrap(), saat * 7919 + art as u64).dachdecker else {
                    assert!(da.is_none(), "{art:?} hat kein Dach zu decken");
                    continue;
                };
                let (u, k) = (d.leiter_fuss, d.leiter_kopf);
                let l = weit(u, k);
                let o = [0, 1, 2].map(|i| k[i] - (k[i] - u[i]) / l * 0.63);
                let mut soll = vec![u[0], u[2], o[0], o[2], weit(u, o)];
                let (mut summe, mut von) = (0., o);
                for p in &d.plaetze {
                    summe += weit(von, p.ort);
                    von = p.ort;
                    soll.push(summe);
                }
                soll.extend([d.von, d.bis]);
                tafel += &format!("        {soll:.4?},\n");
                let ist: Vec<f32> = da.map_or(vec![], |d| d.fuss.into_iter().chain(d.blick).chain([d.hoch]).chain(d.wege).chain([d.von, d.bis]).collect());
                if ist.len() != soll.len() || ist.iter().zip(&soll).any(|(a, b)| (a - b).abs() > genau(art)) {
                    schief.push((art, saat));
                }
            }
            tafel += "    ]),\n";
        }
        assert!(schief.is_empty(), "{schief:?} stehen anders. So wären sie richtig:\n{tafel}");
    }
}
