//! Palisades and walls: which shape a piece has among its neighbours, what of it stands,
//! how its leaves hang, and the ladders, trunks and rubble around it.
use crate::formen::{Stoffe, dazwischen, drehung, lage, netz, sicht};
use crate::haeuser::Haeuser;
use godot::classes::*;
use godot::prelude::*;
use regeln::bauen::Bau;
use regeln::ring::GANG_Z;
use regeln::sturmleiter::Sturmleiter;
use regeln::{Art, Haltung, Ort, Welt, abstand};
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use zimmerei::{Auslauf, Wehrbau};

fn bogen(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}
/// Where the piece stands: level, on the middle of its ends.
pub fn fuss(welt: &Welt, b: &Bau) -> f32 {
    match &b.wehr {
        Some(w) if b.art != Art::Eckturm => (welt.land.y(w.a) + welt.land.y(w.b)) * 0.5,
        _ => welt.land.y(b.ort),
    }
}
/// The shape of one stage of this piece, cut to fit its neighbours.
pub fn gestalt(welt: &Welt, b: &Bau, stufe: u8) -> Wehrbau {
    let w = b.wehr.as_ref().unwrap();
    let y = fuss(welt, b);
    let nahe = |p: Ort| {
        crate::haeuser::nachbarn::alle(welt)
            .filter(move |x| x.id != b.id && x.art != Art::Eckturm && x.wehr.as_ref().is_some_and(|v| abstand(v.a, p) < 0.25 || abstand(v.b, p) < 0.25))
    };
    // Theirs is stone at most, with a walk only from the last stage on, and never where the houses lean against it.
    let fremd = crate::haeuser::nachbarn::herr_der_mauer(welt, b);
    let gang = stufe > 1;
    let hoechstens = if fremd.is_some() { 1 } else { u8::MAX };
    let stufe = stufe.min(hoechstens);
    let gleich = |s: u8| s.min(hoechstens) == stufe;
    let zart = match b.art {
        Art::Tor => zimmerei::Art::Tor,
        Art::Eckturm => zimmerei::Art::Eckturm,
        _ => zimmerei::Art::Mauer,
    };
    let mut aus = Wehrbau {
        laenge: abstand(w.a, w.b).max(0.5),
        pforte: w.pforte,
        fremd: fremd.map(|(h, plan)| zimmerei::Fremdwehr { gang: gang && plan != regeln::herrschaft::burgplan::Burgplan::Rundling, tuch: h.wappen.tuch[0] }),
        ..Wehrbau::neu(zart, stufe, b.saat)
    };
    if b.art == Art::Eckturm {
        aus.laenge = 3.4;
        let (mut arme, mut neige, mut normale) = (vec![], vec![], [0f32; 2]);
        for x in nahe(b.ort) {
            let v = x.wehr.as_ref().unwrap();
            let halb = abstand(v.a, v.b) * 0.5;
            let hier = if abstand(v.a, b.ort) < 0.25 { -1. } else { 1. };
            let p = x.welt([hier * (halb - 1.3), GANG_Z]);
            arme.push(bogen((p[0] - b.ort[0]).atan2(p[1] - b.ort[1]) - b.dreh));
            let fern = if hier < 0. { v.b } else { v.a };
            neige.push(if x.art == Art::Tor { 0. } else { (welt.land.y(fern) - welt.land.y(b.ort)) / (halb * 2.).max(0.5) });
            let (s, c) = x.dreh.sin_cos();
            normale = [normale[0] + s, normale[1] + c];
        }
        if normale[0].hypot(normale[1]) > 0.1 {
            aus.aussen = bogen(normale[0].atan2(normale[1]) - b.dreh);
        }
        aus.arme = match arme[..] {
            [p, q, ..] => [p, q],
            [p] => [p, p],
            _ => [aus.aussen + 2., aus.aussen - 2.],
        };
        aus.neige = std::array::from_fn(|i| neige.get(i.min(neige.len().max(1) - 1)).copied().unwrap_or(0.));
        aus.tief = 1.6;
        // The ground before its door.
        let (s, c) = (b.dreh + aus.aussen + PI).sin_cos();
        let vor = [b.ort[0] + 2.1 * s, b.ort[1] + 2.1 * c];
        aus.innen = [((welt.land.y(vor) - y) * 20.).round() / 20.; 2];
        return aus;
    }
    for (k, p) in [w.a, w.b].into_iter().enumerate() {
        aus.grund[k] = welt.land.y(p) - y;
        aus.frei[k] = true;
        aus.turm[k] = crate::haeuser::nachbarn::alle(welt).any(|x| x.art == Art::Eckturm && abstand(x.ort, p) < 0.25);
        if let Some(x) = nahe(p).next() {
            let v = x.wehr.as_ref().unwrap();
            // Drawn the other way round, its outside is ours all the same.
            let verkehrt = if k == 0 { abstand(v.a, p) < 0.25 } else { abstand(v.b, p) < 0.25 };
            let knick = bogen(x.dreh + if verkehrt { PI } else { 0. } - b.dreh);
            // Gates are not mitred, so the wall takes the whole bend.
            let anteil = if x.art == Art::Tor { 1. } else { 0.5 };
            aus.gehrung[k] = (knick * anteil).clamp(-0.95, 0.95).tan();
            aus.frei[k] = x.art != Art::Tor && !gleich(x.steht_als()) && !gleich(x.stufe);
        } else if !aus.turm[k] && b.art == Art::Mauer {
            aus.auslauf[k] = auslauf(welt, b, p, k);
        }
    }
    // Foundations down into every hollow between the ends.
    let l = aus.laenge;
    for i in 0..=8 {
        let t = i as f32 / 8.;
        for z in [-1.4, 0., 1.2] {
            let soll = aus.grund[0] * (1. - t) + aus.grund[1] * t;
            let ist = welt.land.y(b.welt([(t - 0.5) * l, z])) - y;
            // Between the posts of a gate its middle counts, it stands level.
            aus.tief = aus.tief.max(if b.art == Art::Tor { soll.max(0.) } else { soll } - ist + 0.45);
        }
    }
    for (k, x) in [-0.5, 0.5].into_iter().enumerate() {
        // On the line of the mitre, where the neighbour measures too.
        let g = if b.art == Art::Tor { 0. } else { aus.gehrung[k] };
        let z = if b.art == Art::Tor { -1.9 } else { -1.2 };
        aus.innen[k] = welt.land.y(b.welt([x * l - 1.2 * g, z])) - y;
    }
    // The meadow outside in five places: between two corners it may well dip.
    for i in 0..5 {
        let t = i as f32 / 4.;
        let g = if b.art == Art::Tor { 0. } else { aus.gehrung[0] * (1. - t) + aus.gehrung[1] * t };
        aus.vorn[i] = welt.land.y(b.welt([(t - 0.5) * l + 1.1 * g, 1.1])) - y;
    }
    aus.durchlass = durchlass(welt, b, &aus, y);
    if let Some([_, _, w]) = aus.durchlass {
        aus.tief = aus.tief.max(1. - w);
    }
    aus.tief = (aus.tief * 4.).ceil() / 4.;
    aus.luecke = welt.ring.aufgaenge.iter().find(|a| a.mauer == b.id).map(|a| {
        let (s, c) = b.dreh.sin_cos();
        (a.oben[0] - b.ort[0]) * c - (a.oben[1] - b.ort[1]) * s
    });
    aus
}
/// What takes over from the wall beyond its end, if that is rock or water: how the ground goes on there, and as far as nothing stands in the way.
fn auslauf(welt: &Welt, b: &Bau, ende: Ort, k: usize) -> Option<Auslauf> {
    let (s, c) = b.dreh.sin_cos();
    let r = if k == 0 { -1. } else { 1. };
    let ort = |x: f32| [ende[0] + r * x * c, ende[1] - r * x * s];
    let y = welt.land.y(ende);
    let nass = [1.8, 2.6].iter().any(|&x| welt.land.nass(ort(x)));
    if !nass && ![0.9, 1.8, 2.6].iter().any(|&x| welt.land.ist_fels(ort(x))) {
        return None;
    }
    let frei = |x: &f32| {
        !crate::haeuser::nachbarn::alle(welt).any(|h| !h.art.wehr() && h.art != Art::Weg && [-0.6, 0., 0.6].iter().any(|&z| h.drin([ort(*x)[0] + z * s, ort(*x)[1] + z * c], 0.35)))
    };
    let weit = (1..=7).map(|i| i as f32 * 0.5).take_while(frei).last().unwrap_or(0.);
    let runden = |x: f32| (x * 20.).round() / 20.;
    Some(Auslauf {
        grund: std::array::from_fn(|i| runden(welt.land.y(ort(i as f32 * Auslauf::SCHRITT)) - y)),
        // The lakes stand at zero.
        wasser: nass.then(|| runden(-y)),
        weit,
    })
}
/// Where a brook runs under this piece: the middle and half the width of the opening, and its water, all as the piece is built.
fn durchlass(welt: &Welt, b: &Bau, form: &Wehrbau, y: f32) -> Option<[f32; 3]> {
    if b.art != Art::Mauer {
        return None;
    }
    let l = form.laenge;
    // A little beyond the ends: an arch over a joint belongs to both.
    let schritt = 0.15;
    let n = ((l / 2. + 2.) / schritt) as i32;
    let nass: Vec<(f32, f32)> = (-n..=n)
        .map(|i| i as f32 * schritt)
        .filter_map(|x| [0., 0.6, -0.7].iter().filter_map(|&z| welt.land.bachspiegel(b.welt([x, z]))).min_by(f32::total_cmp).map(|w| (x, w)))
        .collect();
    // The stretch of water nearest to the middle of the piece.
    let mitte = nass.iter().map(|p| p.0).min_by(|a, b| a.abs().total_cmp(&b.abs()))?;
    let k = nass.iter().position(|p| p.0 == mitte)?;
    let (mut u, mut o) = (k, k);
    while u > 0 && nass[u].0 - nass[u - 1].0 < schritt * 1.6 {
        u -= 1;
    }
    while o + 1 < nass.len() && nass[o + 1].0 - nass[o].0 < schritt * 1.6 {
        o += 1;
    }
    let (von, bis) = (nass[u].0 - 0.05, nass[o].0 + 0.05);
    // Where it runs along the wall instead of across, one arch in the middle has to do.
    let halb = ((bis - von) * 0.5).clamp(0.6, 1.8);
    let m = (von + bis) * 0.5;
    if m - halb > l * 0.5 - 0.1 || m + halb < 0.1 - l * 0.5 {
        return None;
    }
    let hoch = nass[u..=o].iter().map(|p| p.1).sum::<f32>() / (o - u + 1) as f32 - y;
    let t = (m / l + 0.5).clamp(0., 1.);
    Some([m, halb, hoch - form.grund[0] * (1. - t) - form.grund[1] * t].map(|x| (x * 20.).round() / 20.))
}
/// Changes whenever a shape has to be cut anew.
pub fn stempel(welt: &Welt) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    welt.land.gestalt.hash(&mut h);
    for b in crate::haeuser::nachbarn::alle(welt) {
        if let Some(w) = &b.wehr {
            (b.id, b.stufe, w.steht, w.pforte).hash(&mut h);
            [w.a[0], w.a[1], w.b[0], w.b[1]].map(f32::to_bits).hash(&mut h);
        }
    }
    for a in &welt.ring.aufgaenge {
        (a.mauer, a.oben.map(f32::to_bits)).hash(&mut h);
    }
    h.finish()
}
/// The same for one piece.
pub fn schluessel(b: &Wehrbau, steht: Option<u8>) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    let r = |x: f32| (x * 100.).round() as i32;
    (b.stufe, steht, b.saat, b.pforte, b.frei, b.gehrung.map(r), b.grund.map(r), b.arme.map(r), r(b.laenge), r(b.tief), (r(b.aussen), b.neige.map(r)), b.luecke.map(r))
        .hash(&mut h);
    (b.durchlass.map(|d| d.map(r)), b.innen.map(|x| (x * 10.).round() as i32), b.vorn.map(|x| (x * 10.).round() as i32)).hash(&mut h);
    b.fremd.map(|f| (f.gang, f.tuch)).hash(&mut h);
    (b.turm, b.auslauf.map(|a| a.map(|a| (a.grund.map(r), a.wasser.map(r), r(a.weit))))).hash(&mut h);
    h.finish() | 1
}
/// How much of a finished piece is left after what it has been through.
pub fn rest(b: &Bau) -> f32 {
    let Some(w) = &b.wehr else { return 1. };
    // A ram breaks the leaves of a gate and nothing else.
    if b.art == Art::Tor {
        return 1.;
    }
    if w.bruch { 0.34 } else { 1. - 0.5 * (w.schaden * 8.).floor() / 8. }
}
/// How much of the older stage still stands while the new one grows round it.
pub fn altes(b: &Bau) -> f32 {
    let Some(w) = &b.wehr else { return ((1. - b.fortschritt()) / 0.25).clamp(0.02, 1.) };
    if w.schaden > 0. {
        rest(b)
    } else if w.steht == Some(0) && b.art != Art::Tor {
        // Posts within masonry are pulled before the walk is laid over them, else their points come through the boards.
        ((0.46 - b.fortschritt()) / 0.2).clamp(0.02, 1.)
    } else {
        ((1. - b.fortschritt()) / 0.25).clamp(0.02, 1.)
    }
}
/// The parts of a gate that move, in the order of `dreht` (zimmerei/src/mauer/tor.rs).
#[derive(Clone, Copy, PartialEq)]
enum Teil {
    Links,
    Rechts,
    Riegel,
    Gitter,
}
const TEILE: [Teil; 4] = [Teil::Links, Teil::Rechts, Teil::Riegel, Teil::Gitter];
/// When each of them moves while a gate goes from shut to wide open. Shutting runs backwards: the bolt comes last.
fn takt(t: Teil) -> [f32; 2] {
    match t {
        Teil::Riegel => [0., 0.12],
        Teil::Links => [0.1, 0.5],
        Teil::Rechts => [0.52, 1.],
        Teil::Gitter => [0.02, 0.42],
    }
}
/// How the moving parts hang: those of a gate, or the little door of a wall. `auf`: how much it shakes, or how far that door is open. `liegt`: where a torn leaf lies.
pub fn fluegel(b: &Bau, k: usize, ort: Vector3, auf: f32, liegt: Transform3D) -> Transform3D {
    let um = |achse: Vector3, w: f32| Basis::from_axis_angle(achse, w);
    let Some(w) = &b.wehr else { return Transform3D::new(Basis::IDENTITY, ort) };
    if b.art != Art::Tor {
        // The little door opens for whoever stands before it.
        return Transform3D::new(um(Vector3::UP, 1.5 * weich(auf)), ort);
    }
    let teil = TEILE[k.min(3)];
    // How far this one is on its way.
    let weg = |t: Teil| {
        let [von, bis] = takt(t);
        weich((w.offen - von) / (bis - von))
    };
    // The bolt lies on the right leaf and goes with it.
    let schub = if teil == Teil::Riegel { Vector3::RIGHT * zimmerei::RIEGELWEG } else { Vector3::ZERO };
    let an = |b: Basis, o: Vector3, s: f32| Transform3D::new(b, o + b * (schub * s));
    if w.bruch {
        // Torn from the hinges, one leaf flat on the ground, the other hanging, the bolt snapped and dangling from it.
        return match teil {
            Teil::Links => liegt,
            Teil::Rechts => an(um(Vector3::UP, -1.15) * um(Vector3::BACK, 0.028), ort, 0.),
            Teil::Riegel => an(um(Vector3::UP, -1.15) * um(Vector3::BACK, 0.1), ort, 0.7),
            // The grating is jammed crooked in the arch; its lower half lies below.
            Teil::Gitter => an(um(Vector3::BACK, 0.05) * um(Vector3::RIGHT, 0.03), ort + Vector3::UP * 2.12, 0.),
        };
    }
    // Under the ram it gives way a little more with every blow and shakes in the hinges.
    let gibt = if w.offen < 0.02 && (auf > 0. || w.schaden > 0.) { 0.1 * w.schaden + 0.085 * auf * (auf * 14.).cos() } else { 0. };
    let auf = FRAC_PI_2;
    match teil {
        Teil::Links => an(um(Vector3::UP, gibt + auf * weg(teil)), ort, 0.),
        Teil::Rechts => an(um(Vector3::UP, -gibt * 0.8 - auf * weg(teil)), ort, 0.),
        Teil::Riegel => an(um(Vector3::UP, -gibt * 0.8 - auf * weg(Teil::Rechts)), ort, weg(teil)),
        Teil::Gitter => an(um(Vector3::RIGHT, gibt * 0.35), ort + Vector3::UP * 2.35 * weg(teil), 0.),
    }
}
/// Flat on the ground there, `halb` to both sides and lengthwise. What is stiff lies on the highest bump, a heap sinks into it.
fn flach(welt: &Welt, o: Ort, dreh: f32, halb: [f32; 2], starr: bool) -> Transform3D {
    let (s, c) = dreh.sin_cos();
    let y = |i: f32, k: f32| {
        let (x, z) = (i * halb[0], k * halb[1]);
        welt.land.y([o[0] + x * c + z * s, o[1] - x * s + z * c])
    };
    let (quer, laengs) = ((y(1., 0.) - y(-1., 0.)) * 0.5, (y(0., 1.) - y(0., -1.)) * 0.5);
    let proben = [-1., 0., 1.].into_iter().flat_map(|i| [-1., 0., 1.].map(|k| y(i, k) - i * quer - k * laengs));
    let hoch = if starr { proben.fold(f32::MIN, f32::max) } else { proben.sum::<f32>() / 9. };
    let vor = crate::formen::richtung(Vector3::new(s * halb[1], laengs, c * halb[1]), Vector3::BACK);
    let auf = crate::formen::richtung(vor.cross(Vector3::new(c * halb[0], quer, -s * halb[0])), Vector3::UP);
    Transform3D::new(Basis::from_cols(auf.cross(vor), auf, vor), Vector3::new(o[0], hoch, o[1]))
}
/// How the leaf lies that the ram has torn from its hinges.
pub fn liegt(welt: &Welt, b: &Bau) -> Transform3D {
    let am_boden = flach(welt, b.welt([-0.45, -2.1]), b.dreh - 0.14, [0.6, 1.6], true);
    // Its hinge is a corner, the outside faces up.
    am_boden * Transform3D::new(Basis::from_axis_angle(Vector3::RIGHT, -FRAC_PI_2), Vector3::new(-0.7, 0.08, 1.7))
}
/// What there is to hear and see when a gate begins to move or falls shut.
pub fn torlaut(b: &Bau, vorher: f32, jetzt: f32) -> Option<&'static str> {
    let ueber = |x: f32| vorher < x && jetzt >= x || vorher > x && jetzt <= x;
    match () {
        _ if vorher == jetzt || b.wehr.as_ref().is_none_or(|w| w.bruch) => None,
        _ if vorher > 0. && jetzt <= 0. => Some("torzu"),
        // Every leaf creaks as it starts, whichever way it goes.
        _ if ueber(takt(Teil::Links)[1]) || vorher == 1. || vorher <= 0.1 && jetzt > 0.1 => Some("torknarrt"),
        _ => None,
    }
}
fn weich(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Ladders, the ram, rubble: single things that come and go with the wall.
pub struct Belagerung {
    wurzel: Gd<Node3D>,
    leitern: HashMap<u64, Gd<MeshInstance3D>>,
    formen: HashMap<u32, Gd<ArrayMesh>>,
    /// By band. How the ram is held now, how much of the last hold is left, and where that was.
    rammen: HashMap<u32, (Gd<MeshInstance3D>, (u8, f32, Transform3D))>,
    liegende: HashMap<u32, (Gd<MeshInstance3D>, Transform3D)>,
    /// The ladder on a shoulder a moment ago.
    getragen: Option<Transform3D>,
    /// The ladders as they lay on a shoulder last.
    schulter: [Option<Transform3D>; 2],
    schwung: f32,
    /// The crack in each battered gate, and how far it has run.
    risse: HashMap<u32, (Gd<MeshInstance3D>, usize)>,
    rissbilder: Vec<crate::fleck::Sorte>,
}
impl Belagerung {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Wehr");
        eltern.add_child(&wurzel);
        Self {
            wurzel,
            leitern: HashMap::new(),
            formen: HashMap::new(),
            rammen: HashMap::new(),
            liegende: HashMap::new(),
            getragen: None,
            schulter: [None; 2],
            schwung: 0.,
            risse: HashMap::new(),
            rissbilder: vec![],
        }
    }
    fn stelle(&mut self, form: u32, stoffe: &Stoffe, t: Transform3D, weit: f32) -> Gd<MeshInstance3D> {
        let mesh = self.formen.entry(form).or_insert_with(|| {
            let bau = match form {
                0..100 => zimmerei::leiter(form as f32 * 0.1),
                200 => zimmerei::ramme(),
                // By the number of trunks and how far the axes are.
                n @ 1000.. => zimmerei::hiebe((n - 1000) as usize / 5, (n - 1000) as usize % 5),
                n @ 400.. => zimmerei::torbruch(n % 2 == 1, n >= 500, (n % 100 / 2) as u64),
                n => zimmerei::truemmer(n % 2 == 1, (n / 2) as u64),
            };
            netz(&bau.nah, stoffe)
        });
        let mut m = MeshInstance3D::new_alloc();
        m.set_mesh(&*mesh);
        m.set_transform(t);
        m.set_instance_shader_parameter("fortschritt", &1f32.to_variant());
        sicht(&m, 0., weit);
        self.wurzel.add_child(&m);
        m
    }
    /// Every blow drives the crack further through the leaves, until they give way.
    fn risse(&mut self, welt: &Welt) {
        let reisst = |b: &Bau| b.wehr.as_ref().filter(|w| b.art == Art::Tor && !w.bruch && w.schaden > 0.02).map(|w| ((w.schaden * RISSE as f32) as usize).min(RISSE - 1));
        self.risse.retain(|id, r| {
            let da = welt.tor(*id).and_then(reisst).is_some();
            if !da {
                r.0.queue_free();
            }
            da
        });
        for b in welt.bauten.iter().chain(welt.burgtore()) {
            let Some(n) = reisst(b) else { continue };
            if self.rissbilder.is_empty() {
                self.rissbilder = (0..RISSE).map(|n| crate::fleck::Sorte::neu(&riss(n))).collect();
            }
            if self.risse.get(&b.id).is_some_and(|r| r.1 != n)
                && let Some(mut r) = self.risse.remove(&b.id)
            {
                r.0.queue_free();
            }
            self.risse.entry(b.id).or_insert_with(|| {
                // A little behind the leaves, so that it does not reach the grating.
                let z = zimmerei::TORMASS[b.steht_als().min(1) as usize].blatt - 0.09;
                let o = b.welt([0., z]);
                let auf = Basis::from_axis_angle(Vector3::UP, b.dreh) * Basis::from_axis_angle(Vector3::RIGHT, FRAC_PI_2);
                let wo = Transform3D::new(auf, Vector3::new(o[0], fuss(welt, b) + 1.2, o[1]));
                // Thin enough to reach the leaves only, not the grating and not the ram. The split wood is paler than the leaves.
                (self.rissbilder[n].lege(&mut self.wurzel, wo, Vector3::new(2.7, 0.5, 2.7), Color::from_rgb(5.5, 8., 14.), 0., 1e4), n)
            });
        }
    }
    pub fn zeige(
        &mut self,
        welt: &Welt,
        haeuser: &Haeuser,
        traeger: [Option<Transform3D>; 2],
        stellt: &[Option<(Sturmleiter, f32, f32)>; 2],
        ramme: Option<(Ort, f32, f32)>,
        rammtakt: f32,
        dt: f32,
    ) {
        let mut soll: HashMap<u64, (u32, Transform3D, f32)> = HashMap::new();
        let mut lehne = |id: u64, u: Vector3, o: Vector3| {
            let hoch = crate::formen::richtung(o - u, Vector3::UP);
            let quer = crate::formen::richtung(Vector3::UP.cross(hoch), Vector3::RIGHT);
            let lang = (o - u).length() + 0.5;
            soll.insert(id, (((lang * 10.).round() as u32).min(99), Transform3D::new(Basis::from_cols(quer, hoch, quer.cross(hoch)), u), 130.));
        };
        for (k, a) in welt.ring.aufgaenge.iter().enumerate() {
            let boden = welt.land.y(a.fuss);
            let o = Vector3::new(a.oben[0], welt.gang_y(a.oben), a.oben[1]);
            let u = Vector3::new(a.fuss[0], boden, a.fuss[1]);
            lehne(1 << 32 | (a.mauer as u64) << 4 | k as u64 % 2, u + (o - u) * 0.02, o - (o - u) * 0.1);
        }
        for l in welt.banden.iter().filter_map(|b| b.leiter).chain(welt.wracks.iter().filter_map(|x| x.mauer)) {
            let Some(w) = welt.bau(l).filter(|w| w.wehr.is_some()) else { continue };
            let l = welt.sturmleiter(w);
            soll.insert(2 << 32 | w.id as u64, (leiterform(l.lang), steigt(&l, PI - (l.hoehen[1] - l.hoehen[0]).atan2(abstand(l.fuss, l.oben))), 130.));
        }
        // As long as the walls here are high.
        let lang = if welt.bauten.iter().any(|b| b.art == Art::Mauer && b.steht_als() > 0) { 4.5 } else { 3.5 };
        for k in 0..2 {
            if let Some(t) = traeger[k] {
                self.schulter[k] = Some(balken(t, lang));
                soll.insert(6 << 32 | k as u64, (leiterform(lang), balken(t, lang), 130.));
            } else if let Some((l, winkel, unten)) = &stellt[k] {
                // What was in front on the shoulder is its foot now.
                let t = steigt(l, *winkel);
                let t = self.schulter[k].filter(|_| *unten > 0.).map_or(t, |s| dazwischen(&t, &s, *unten));
                soll.insert(7 << 32 | k as u64, (leiterform(l.lang), t, 130.));
            }
        }
        self.risse(welt);
        // What was knocked out of a wall lies there until it is mended, as flat as the ground there.
        let liegt = |o: Ort, dreh: f32| flach(welt, o, dreh, [1.2; 2], false);
        for b in welt.bauten.iter().chain(welt.burgtore()) {
            if let Some((form, s)) = hiebe(welt, b) {
                soll.insert(5 << 32 | b.id as u64, (form, s, 150.));
            }
            if !b.wehr.as_ref().is_some_and(|w| w.bruch || w.schaden > 0.45) {
                continue;
            }
            let stein = (b.steht_als() > 0) as u32;
            let w = b.wehr.as_ref().unwrap();
            if b.art == Art::Tor {
                // Splinters before it, and once it is through, the wreck behind the arch.
                let s = if welt.drinnen(b.welt([0., 3.])) { -1. } else { 1. };
                for (k, z, viel) in [(0, 1.5, 0), (1, -2.3, 1)] {
                    if viel == 1 && !w.bruch {
                        continue;
                    }
                    let o = b.welt([0.5 - 0.8 * k as f32, s * z]);
                    let t = liegt(o, b.dreh + if s < 0. { PI } else { 0. });
                    soll.insert(3 << 32 | (b.id as u64) << 4 | k, (400 + 100 * stein + viel + 2 * (b.saat % 3) as u32, t, 150.));
                }
                continue;
            }
            for (k, z) in [1.6, -1.8].into_iter().enumerate() {
                let o = b.welt([0.4 - 0.8 * k as f32, z]);
                let t = liegt(o, b.dreh + k as f32 * 2. + b.saat as f32);
                soll.insert(3 << 32 | (b.id as u64) << 4 | k as u64, (300 + stein + 2 * (b.saat % 3) as u32, t, 150.));
            }
        }
        self.leitern.retain(|id, m| {
            let da = soll.contains_key(id);
            if !da {
                m.queue_free();
            }
            da
        });
        for (id, (form, t, weit)) in soll {
            // Another shape in the same place: the axes have gone deeper.
            if self.leitern.get(&id).is_some_and(|m| form >= 1000 && m.get_mesh() != self.formen.get(&form).map(|f| f.clone().upcast()))
                && let Some(mut m) = self.leitern.remove(&id)
            {
                m.queue_free();
            }
            match self.leitern.get_mut(&id) {
                Some(m) if m.get_transform() == t => {}
                Some(m) => m.set_transform(t),
                None => {
                    let m = self.stelle(form, &haeuser.stoffe, t, weit);
                    self.leitern.insert(id, m);
                }
            }
        }
        // The trunk: swung or carried by four, or lying where the rules have it, until somebody takes it apart.
        self.schwung = 0.;
        let legt = |(o, w): (Ort, f32), ist: Option<Transform3D>, hoch: f32, halb: f32| {
            let (s, c) = w.sin_cos();
            let boden = |t: f32| {
                let p = [o[0] + t * s, o[1] + t * c];
                Vector3::new(p[0], welt.land.y(p) + hoch, p[1])
            };
            let (h, v) = (boden(-halb), boden(halb));
            let vor = crate::formen::richtung(v - h, Vector3::BACK);
            let quer = crate::formen::richtung(Vector3::UP.cross(vor), Vector3::RIGHT);
            let ziel = Transform3D::new(Basis::from_cols(quer, vor.cross(quer), vor), (h + v) * 0.5);
            let Some(ist) = ist else { return ziel };
            // Let go it falls, then it rolls to where there is room.
            let weit = ziel.origin.distance_to(ist.origin);
            let tempo = if ist.origin.y - ziel.origin.y > 0.1 { 3.5 } else { 0.8 };
            let t = dazwischen(&ist, &ziel, if weit > 0.01 { (dt * tempo / weit).min(1.) } else { 1. });
            Transform3D::new(drehung(&t.basis), t.origin)
        };
        let mut rammen: HashMap<u32, (u8, Transform3D)> = HashMap::new();
        let ist = |id: u32| self.rammen.get(&id).map(|r| r.0.get_transform());
        let banden = welt.banden.iter().filter(|b| b.lager.is_none() && !b.dieb && !b.flieht && !b.zweite).find_map(|b| Some((b.id, welt.bau(b.tor?)?, b.geraet[0])));
        // Ours before the gate of another lord.
        let unsere = || welt.herrschaften.liste.iter().find_map(|h| Some((1 << 31 | h.nr as u32, welt.burgtor(h.nr)?, h.dorf.ramme.as_ref()?.lage)));
        if let Some((nr, tor, liegt)) = banden.or_else(unsere) {
            if welt.leute.iter().filter(|m| m.haltung == Haltung::Ramme).count() > 1 {
                self.schwung = schwung(rammtakt);
                let (o, w) = welt.ramme_am_tor(tor);
                let o = [o[0] + 0.42 * self.schwung * w.sin(), o[1] + 0.42 * self.schwung * w.cos()];
                let mut t = legt((o, w), None, 0.72 + 0.05 * self.schwung.abs(), 0.7);
                // It hangs as the ground lies under the four, but the head has to meet the leaves.
                let (vor, unten) = (t.basis.col_c(), fuss(welt, tor));
                let kopf = (t.origin.y + 2.3 * vor.y).clamp(unten + 0.7, unten + 1.3);
                let vor = crate::formen::richtung(Vector3::new(w.sin(), (kopf - t.origin.y) / 2.3, w.cos()), vor);
                let quer = crate::formen::richtung(Vector3::UP.cross(vor), Vector3::RIGHT);
                t.basis = Basis::from_cols(quer, vor.cross(quer), vor);
                rammen.insert(nr, (1, t));
            } else if let Some((o, w, hub)) = ramme.filter(|r| r.2 > 0.) {
                // As high as the ground under the feet of the four; the hands are at the same height in their clips.
                rammen.insert(nr, (2, legt((o, w), None, 0.2 + 0.4 * regeln::trage::weich(hub), 0.7)));
            } else if let Some(o) = liegt {
                rammen.insert(nr, (0, legt(o, ist(nr), 0.2, 1.8)));
            }
        }
        for x in welt.wracks.iter().filter(|x| x.ramme) {
            rammen.insert(x.id, (0, legt((x.ort, x.dreh), ist(x.id), 0.2, 1.8)));
        }
        self.rammen.retain(|id, r| {
            let da = rammen.contains_key(id);
            if !da {
                r.0.queue_free();
            }
            da
        });
        for (id, (art, t)) in rammen {
            match self.rammen.get_mut(&id) {
                Some((m, wechsel)) => {
                    // Lifted and laid down within half a second, never with a jump.
                    if wechsel.0 != art {
                        // Let go, it falls by itself.
                        *wechsel = (art, (art == 1 || art == 2 && wechsel.0 == 1) as u8 as f32, m.get_transform());
                    }
                    wechsel.1 = (wechsel.1 - dt / 0.5).max(0.);
                    let u = wechsel.1;
                    let t = if u > 0. { dazwischen(&t, &wechsel.2, u * u * (3. - 2. * u)) } else { t };
                    if m.get_transform() != t {
                        m.set_transform(t);
                    }
                }
                None => {
                    let m = self.stelle(200, &haeuser.stoffe, t, 170.);
                    self.rammen.insert(id, (m, (art, 0., t)));
                }
            }
        }
        // A ladder on the ground: the one that was on the shoulder just now.
        self.liegende.retain(|id, m| {
            let da = welt.wracks.iter().any(|x| x.id == *id && !x.ramme && x.mauer.is_none());
            if !da {
                m.0.queue_free();
            }
            da
        });
        for x in welt.wracks.iter().filter(|x| !x.ramme && x.mauer.is_none()) {
            let ist = self.liegende.get(&x.id).map(|m| m.1).or(self.getragen);
            let t = legt((x.ort, x.dreh), ist, 0.06, 1.7);
            let form = leiterform(lang);
            match self.liegende.get_mut(&x.id) {
                Some((_, alt)) if *alt == t => {}
                Some((m, alt)) => {
                    *alt = t;
                    m.set_transform(balken(t, lang));
                }
                None => {
                    let m = self.stelle(form, &haeuser.stoffe, balken(t, lang), 130.);
                    self.liegende.insert(x.id, (m, t));
                }
            }
        }
        self.getragen = traeger[0];
    }
}
/// The notches of the axes in a palisade, or the stumps once it is broken: which shape, and where. It leans with the ground.
fn hiebe(welt: &Welt, b: &Bau) -> Option<(u32, Transform3D)> {
    let w = b.wehr.as_ref().filter(|w| b.art == Art::Mauer && b.steht_als() == 0 && b.fortschritt() >= 1. && (w.bruch || w.schaden > 0.02))?;
    let l = abstand(w.a, w.b);
    // Beside a door and over a brook the trunks stand in rows of their own.
    if w.pforte || (-2..3).any(|k| welt.land.bachspiegel(b.welt([k as f32 * l * 0.25, 0.])).is_some()) {
        return None;
    }
    let n = (l / 0.27).round().max(1.);
    let stufe = if w.bruch { 4 } else { (w.schaden * 4.) as u32 };
    let s = if welt.drinnen(b.welt([0., 3.])) { -1. } else { 1. };
    let steil = (welt.land.y(w.b) - welt.land.y(w.a)) / l;
    let (sn, cs) = b.dreh.sin_cos();
    let mut t = lage(b.ort, fuss(welt, b), b.dreh);
    t.basis = Basis::from_cols(Vector3::new(cs, steil, -sn) * (s * l / (n * 0.27)), Vector3::UP, Vector3::new(sn, 0., cs) * s);
    Some((1000 + n as u32 * 5 + stufe.min(4), t))
}
/// A ladder like a beam: its foot in front.
fn balken(t: Transform3D, lang: f32) -> Transform3D {
    Transform3D::new(t.basis * Basis::from_axis_angle(Vector3::RIGHT, -FRAC_PI_2), t.origin + t.basis * Vector3::BACK * lang * 0.5)
}
fn leiterform(lang: f32) -> u32 {
    ((lang * 10.).round() as u32).min(99)
}
/// A ladder with its foot before the wall, turned up from the meadow by so much.
fn steigt(l: &Sturmleiter, winkel: f32) -> Transform3D {
    let v = |o: Ort, y: f32| Vector3::new(o[0], y, o[1]);
    let aussen = crate::formen::richtung(v(l.fuss, 0.) - v(l.oben, 0.), Vector3::BACK);
    let hoch = aussen * winkel.cos() + Vector3::UP * winkel.sin();
    let quer = aussen.cross(Vector3::UP);
    Transform3D::new(Basis::from_cols(quer, hoch, quer.cross(hoch)), v(l.fuss, l.hoehen[0]))
}
/// One swing of the ram takes this long.
pub const TAKT: f32 = 2.;
/// Seconds since the trunk last met the gate, by the time of the swing.
pub fn seit_stoss(takt: f32) -> f32 {
    (takt - 0.62 * TAKT).rem_euclid(TAKT)
}
/// Where the head of the ram meets the leaves, and which way it goes.
pub fn trefferstelle(welt: &Welt, tor: u32) -> Option<(Vector3, f32)> {
    let b = welt.tor(tor)?;
    let s = if welt.drinnen(b.welt([0., 3.])) { -1. } else { 1. };
    let o = b.welt([0., s * (regeln::ring::TORFLUCHT[(b.steht_als() > 0) as usize][0] + 0.12)]);
    Some((Vector3::new(o[0], fuss(welt, b) + 0.98, o[1]), b.dreh + if s > 0. { PI } else { 0. }))
}
/// Slowly back, fast forward: -1 to 1, the blow falls at 0.62 of the time.
pub fn schwung(seit: f32) -> f32 {
    let t = (seit / TAKT).rem_euclid(1.);
    if t < 0.42 {
        -(t / 0.42 * FRAC_PI_2).sin()
    } else if t < 0.62 {
        let u = (t - 0.42) / 0.2;
        -1. + 2. * u * u
    } else {
        let u = (t - 0.62) / 0.38;
        1. - u * u * (3. - 2. * u)
    }
}
const RISSE: usize = 8;
/// The crack after so many of the blows: down the grain it runs far, across the planks only in jumps.
fn riss(stufe: usize) -> Gd<ImageTexture> {
    const N: usize = 256;
    let weit = (stufe as f32 + 1.) / RISSE as f32;
    let mut los = 7u32;
    let mut z = |a: f32, b: f32| {
        los = los.wrapping_mul(1664525).wrapping_add(1013904223);
        a + (b - a) * (los >> 8) as f32 / 16777216.
    };
    // Points on the picture from -1 to 1, each with the width there. The ram hits a little below the middle.
    let mut striche: Vec<[f32; 5]> = vec![];
    for k in 0..13 {
        let hoch = if k % 2 == 0 { 1. } else { -1. };
        let (mut x, mut y) = (z(-0.13, 0.13), 0.22 + z(-0.09, 0.09));
        let lang = z(0.35, 1.) * if hoch > 0. { 1. } else { 0.7 };
        let ab = k as f32 / 13. * 0.75;
        // Later cracks start later.
        let reicht = ((weit - ab) / (1. - ab)).clamp(0., 1.) * lang;
        let mut weg = 0.;
        while weg < reicht {
            let s = z(0.05, 0.12).min(reicht - weg + 0.005);
            let quer = if z(0., 1.) < 0.3 { z(-0.13, 0.13) } else { z(-0.018, 0.018) };
            let (nx, ny) = (x + quer, y - hoch * s);
            let dick = (0.005 + 0.024 * weit) * (1. - weg / (reicht + 0.02));
            striche.push([x, y, nx, ny, dick]);
            (x, y, weg) = (nx, ny, weg + s);
        }
    }
    let mut d = PackedByteArray::new();
    d.resize(N * N * 4);
    for (i, p) in d.as_mut_slice().chunks_exact_mut(4).enumerate() {
        let (x, y) = (((i % N) as f32 + 0.5) / N as f32 * 2. - 1., ((i / N) as f32 + 0.5) / N as f32 * 2. - 1.);
        let faser = (x * 210. + 3. * (y * 9.).sin()).sin() * 0.5 + (x * 97.).sin() * 0.5;
        let mut nah = 9f32;
        for [ax, ay, bx, by, dick] in &striche {
            let (vx, vy) = (bx - ax, by - ay);
            let t = (((x - ax) * vx + (y - ay) * vy) / (vx * vx + vy * vy).max(1e-6)).clamp(0., 1.);
            nah = nah.min((x - ax - vx * t).hypot(y - ay - vy * t) - dick);
        }
        // Where the trunk hits, the wood is crushed and pale.
        let delle = (1. - (x / 0.17).hypot((y - 0.22) / 0.2) + 0.22 * faser).clamp(0., 1.) * (0.3 + 0.7 * weit);
        let kern = (1. - nah / 0.006).clamp(0., 1.);
        let splitter = (1. - (nah - 0.004) / (0.02 + 0.018 * weit + 0.012 * faser).max(0.004)).clamp(0., 1.);
        let hell = [208., 152., 92.];
        let dunkel = [24., 14., 9.];
        let a = kern.max(splitter * 0.85).max(delle * 0.8);
        for c in 0..3 {
            p[c] = (hell[c] * (0.86 + 0.14 * faser) * (1. - 0.35 * delle) * (1. - kern) + dunkel[c] * kern) as u8;
        }
        p[3] = (a * 255.) as u8;
    }
    let mut b = Image::create_from_data(N as i32, N as i32, false, image::Format::RGBA8, &d).unwrap();
    b.generate_mipmaps();
    ImageTexture::create_from_image(&b).unwrap()
}
