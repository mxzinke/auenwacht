//! The boats at the fishing stages: where each of them lies, how the water rocks it at its ropes, and that it comes ashore for the winter.
use crate::formen::{Stoffe, eine_mitte, netz, sicht};
use crate::haeuser::{Haeuser, geraete_dazu};
use godot::classes::{MeshInstance3D, Node3D};
use godot::prelude::*;
use regeln::natur::Natur;
use regeln::{Art, Ort, Welt, abstand};
use std::collections::HashMap;
use zimmerei::{Bau, Zier, fischerei, ziere};

const FERN: f32 = 38.;
const WEIT: f32 = 150.;
/// Half as wide and half as long as a boat is.
const HALB: [f32; 2] = [0.8, 2.35];
/// The ground lies at least this deep where one floats: its bottom, and what it dips in a storm.
const TIEFGANG: f32 = 0.22;

#[derive(Clone, Copy, PartialEq)]
enum Liegt {
    Schwimmt,
    /// Its nose on the bank: too shallow all round.
    Auf,
    /// Keel up on its blocks.
    Winter,
}
#[derive(Clone, Copy, PartialEq)]
struct Platz {
    lage: Transform3D,
    liegt: Liegt,
    /// On which side of the stage.
    seite: f32,
}
/// A rope from the head of a pile to a ring of the boat. It is built for the place where the boat rests and drawn along as it moves.
struct Tau {
    knoten: Gd<Node3D>,
    ring: Vector3,
    an: Vector3,
    ruhe: Vector3,
}
struct Boot {
    knoten: Gd<Node3D>,
    platz: Platz,
    taue: Vec<Tau>,
    boecke: Option<Gd<Node3D>>,
}
pub struct Boote {
    wurzel: Gd<Node3D>,
    alle: HashMap<u32, Boot>,
    /// What the berths were chosen by.
    stand: u64,
    winter: bool,
    zeit: f64,
    uhr: f32,
}

fn in_welt(t: &Transform3D, x: f32, z: f32) -> Ort {
    let p = *t * Vector3::new(x, 0., z);
    [p.x, p.z]
}
/// The outline of a boat, a little wider or narrower, and its middle.
fn umriss(t: &Transform3D, mehr: f32) -> [Ort; 9] {
    let [b, l] = HALB.map(|v| v + mehr);
    [[0., 0.], [0., -l], [0., l], [-b, 0.], [b, 0.], [-b * 0.8, -l * 0.5], [b * 0.8, -l * 0.5], [-b * 0.8, l * 0.5], [b * 0.8, l * 0.5]].map(|[x, z]| in_welt(t, x, z))
}
/// Nothing is built here, no other boat lies here and nobody casts his line here.
fn frei(welt: &Welt, eigen: u32, belegt: &[Transform3D], t: &Transform3D, rand: f32) -> bool {
    let p = umriss(t, 0.);
    let mitte = p[0];
    let nahe = welt.bauten.iter().filter(|b| b.id != eigen && (b.ort[0] - mitte[0]).abs().max((b.ort[1] - mitte[1]).abs()) < 40. || !b.zug.is_empty());
    let angelt = |b: &regeln::Bau| b.art == Art::Fischer && p.iter().any(|&q| [4.4, 5.6].iter().any(|&z| abstand(b.welt([0.1, z]), q) < 1.3));
    !nahe.into_iter().filter(|b| b.id != eigen).any(|b| p.iter().any(|&q| b.drin(q, rand)) || angelt(b))
        && !welt.bruecken().iter().any(|b| p.iter().any(|&q| b.hoehe(q).is_some()))
        && !p.iter().any(|&q| welt.land.ist_fels(q))
        && !belegt.iter().any(|o| {
            let zurueck = o.affine_inverse();
            p.iter().any(|q| {
                let v = zurueck * Vector3::new(q[0], o.origin.y, q[1]);
                v.x.abs() < HALB[0] + 0.3 && v.z.abs() < HALB[1] + 0.3
            })
        })
}
/// How the ground lies under it: the slope along and across, and the height of its middle.
fn hang(welt: &Welt, t: &Transform3D) -> Transform3D {
    let y = |x: f32, z: f32| welt.land.y(in_welt(t, x, z));
    let (vorn, hinten, links, rechts) = (y(0., 1.8), y(0., -1.8), y(-0.7, 0.), y(0.7, 0.));
    let b = t.basis * Basis::from_axis_angle(Vector3::RIGHT, ((hinten - vorn) / 3.6).atan()) * Basis::from_axis_angle(Vector3::BACK, ((rechts - links) / 1.4).atan());
    Transform3D::new(b, Vector3::new(t.origin.x, (vorn + hinten) / 2., t.origin.z))
}
fn liegeplatz(welt: &Welt, b: &regeln::Bau, steg: Transform3D, belegt: &[Transform3D], winter: bool) -> Option<Platz> {
    let [breit, lang] = b.art.plan().mass.map(|v| v / 2.);
    let stelle = |x: f32, z: f32, dreh: f32| {
        let p = steg * Vector3::new(x, 0., z);
        Transform3D::new(steg.basis * Basis::from_axis_angle(Vector3::UP, dreh), Vector3::new(p.x, 0., p.z))
    };
    if winter {
        let mut gut: Option<(f32, Platz)> = None;
        for (i, seite) in (0..2 * 4 * 16 * 3).map(|i| (i, [1., -1.][i % 2])) {
            let (weg, zurueck, dreh) = (i / 2 % 4, i / 8 % 16, i / 128);
            let t = stelle(seite * (breit + 1.2 + 0.8 * weg as f32), 1.5 - 0.5 * zurueck as f32, [0.1, 0.8, -0.8][dreh]);
            let p = umriss(&t, 0.15);
            let (tief, hoch) = p.iter().map(|&q| welt.land.y(q)).fold((f32::MAX, f32::MIN), |(a, b), y| (a.min(y), b.max(y)));
            // Out of the ice, and near it: up a bank nobody drags it further than he must.
            let wert = hoch + 0.03 * (zurueck as f32 + 2. * weg as f32) + if dreh > 0 { 0.2 } else { 0. };
            if tief < 0.12 || hoch - tief > 0.75 || gut.is_some_and(|g| g.0 <= wert) {
                continue;
            }
            let begangen = |q: &Ort| !welt.karte_frei(*q) || welt.land.trampelpfad(*q) || abstand(*q, b.tuer()) < 1.4;
            let baum = |q: &Ort| welt.land.baeume.iter().any(|t| t.gefaellt.is_none() && abstand(t.ort, *q) < 0.9);
            if !frei(welt, b.id, belegt, &t, 0.4) || p.iter().any(|q| begangen(q) || baum(q)) {
                continue;
            }
            gut = Some((wert, Platz { lage: hang(welt, &t), liegt: Liegt::Winter, seite }));
        }
        return gut.map(|g| g.1);
    }
    let plaetze = (0..18).map(|i| ([1., -1.][i % 2], i / 2)).map(|(seite, i)| {
        let t = stelle(seite * (breit + 1.1), lang - 2.4 + 0.5 * i as f32, 0.09 * seite);
        let grund = umriss(&t, 0.1).iter().map(|&q| welt.land.y(q)).fold(f32::MIN, f32::max);
        (grund.max(-TIEFGANG) + 0.012 * i as f32, grund, seite, t)
    });
    let (_, grund, seite, mut t) = plaetze.filter(|p| frei(welt, b.id, belegt, &p.3, 0.2)).min_by(|a, b| a.0.total_cmp(&b.0))?;
    if grund <= 0.02 - TIEFGANG {
        t.origin.y = 0.05;
        return Some(Platz { lage: t, liegt: Liegt::Schwimmt, seite });
    }
    let mut t = hang(welt, &t);
    // The end on the water floats.
    t.origin.y = (t.origin.y + 0.21).max(0.05);
    Some(Platz { lage: t, liegt: Liegt::Auf, seite })
}
/// The swell under it. Wind makes it rougher, and so it never quite comes to rest.
fn wiegt(uhr: f32, id: u32, wind: Vector2) -> Transform3D {
    let kraft = wind.length().min(2.4);
    let s = |schnell: f32, ab: f32| (uhr * schnell + ab + id as f32 * 1.7).sin();
    let boe = 1. + 0.4 * s(0.37, 0.4);
    let rollt = (0.016 + 0.026 * kraft) * boe * (s(1.55, 0.) + 0.4 * s(2.63, 1.1));
    let nickt = (0.005 + 0.009 * kraft) * boe * (s(1.21, 2.) + 0.5 * s(2.07, 0.3));
    let giert = (0.018 + 0.02 * kraft) * s(0.43, 0.9);
    let hebt = (0.006 + 0.01 * kraft) * boe * s(1.33, 0.7);
    let zieht = Vector3::new((0.02 + 0.025 * kraft) * s(0.51, 2.2), hebt, (0.03 + 0.035 * kraft) * s(0.29, 1.3));
    let b = Basis::from_axis_angle(Vector3::UP, giert) * Basis::from_axis_angle(Vector3::RIGHT, nickt) * Basis::from_axis_angle(Vector3::BACK, rollt);
    Transform3D::new(b, zieht)
}

impl Boote {
    pub fn neu(eltern: &mut Gd<Node3D>, stoffe: &Stoffe) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Boote");
        eltern.add_child(&wurzel);
        geraete_dazu(vec![("schwimmer", netz(&fischerei::schwimmer().nah, stoffe))]);
        Self { wurzel, alle: HashMap::new(), stand: 0, winter: false, zeit: 0., uhr: 0. }
    }
    fn stelle(&mut self, bau: &Bau, stoffe: &Stoffe, t: Transform3D) -> Gd<Node3D> {
        let mut k = Node3D::new_alloc();
        let mut v = vec![];
        for (n, von, bis) in [(&bau.nah, 0., FERN), (&bau.fern, FERN, WEIT)] {
            let mut m = MeshInstance3D::new_alloc();
            m.set_mesh(&netz(n, stoffe));
            sicht(&m, von, bis);
            k.add_child(&m);
            v.push(m);
        }
        eine_mitte(&mut v);
        k.set_transform(t);
        self.wurzel.add_child(&k);
        k
    }
    fn anlegen(&mut self, id: u32, saat: u64, platz: Platz, steg: &Transform3D, stoffe: &Stoffe) {
        let gedreht = Transform3D::new(Basis::from_axis_angle(Vector3::BACK, std::f32::consts::PI), Vector3::UP * fischerei::KIELOBEN);
        let winter = platz.liegt == Liegt::Winter;
        let knoten = self.stelle(&ziere(Zier::Ruderboot, saat), stoffe, if winter { platz.lage * gedreht } else { platz.lage });
        let boecke = winter.then(|| self.stelle(&fischerei::boecke(), stoffe, platz.lage));
        let mut poller: Vec<Vector3> = fischerei::poller(platz.seite).map(|p| *steg * Vector3::from_array(p)).to_vec();
        let mut taue = vec![];
        for ring in fischerei::ringe(platz.seite).map(Vector3::from_array).into_iter().filter(|_| !winter) {
            let ruhe = platz.lage * ring;
            let i = (0..poller.len()).min_by(|&a, &b| poller[a].distance_to(ruhe).total_cmp(&poller[b].distance_to(ruhe))).unwrap();
            let an = poller.remove(i);
            let hin = ruhe - an;
            let bau = fischerei::tau([0.; 3], hin.to_array(), 0.1 + 0.05 * hin.length());
            taue.push(Tau { knoten: self.stelle(&bau, stoffe, Transform3D::new(Basis::IDENTITY, an)), ring, an, ruhe });
        }
        self.alle.insert(id, Boot { knoten, platz, taue, boecke });
    }
    fn weg(&mut self, id: u32) {
        if let Some(mut b) = self.alle.remove(&id) {
            b.knoten.queue_free();
            b.taue.iter_mut().for_each(|t| t.knoten.queue_free());
            b.boecke.into_iter().for_each(|mut k| k.queue_free());
        }
    }
    pub fn zeige(&mut self, welt: &Welt, haeuser: &Haeuser, auge: Vector3, natur: &mut landschaft::Landschaft, dt: f32) {
        use std::hash::{Hash, Hasher};
        self.uhr += dt;
        let gesprungen = (welt.zeit - self.zeit).abs() > 600.;
        self.zeit = welt.zeit;
        let nah = |b: &Boot| b.platz.lage.origin.distance_squared_to(auge) < 70. * 70.;
        // Nobody sees who pulls it ashore: it happens at night, or while one looks elsewhere.
        let winter = !Natur::Bootswetter.zeit_im_jahr(welt.uhr());
        if winter != self.winter && (gesprungen || !(4. ..22.).contains(&welt.stunde()) || !self.alle.values().any(nah)) {
            self.winter = winter;
        }
        let stege = || welt.bauten.iter().filter(|b| b.art == Art::Fischer && b.fertig()).filter_map(|b| haeuser.alle.get(&b.id).map(|h| (b, h.lage)));
        let mut h = std::hash::DefaultHasher::new();
        (self.winter, welt.bauten.len(), welt.bruecken().len(), welt.land.gestalt).hash(&mut h);
        stege().for_each(|(b, l)| (b.id, l.origin.x.to_bits(), l.origin.z.to_bits()).hash(&mut h));
        let stand = h.finish();
        if stand != self.stand {
            self.stand = stand;
            let mut belegt = vec![];
            let mut soll = HashMap::new();
            for (b, steg) in stege() {
                if let Some(p) = liegeplatz(welt, b, steg, &belegt, self.winter) {
                    belegt.push(p.lage);
                    soll.insert(b.id, (b.saat, p, steg));
                }
            }
            let alt: Vec<u32> = self.alle.iter().filter(|(id, b)| soll.get(id).is_none_or(|s| s.1 != b.platz)).map(|x| *x.0).collect();
            alt.into_iter().for_each(|id| self.weg(id));
            for (id, (saat, p, steg)) in soll {
                if !self.alle.contains_key(&id) {
                    if p.liegt != Liegt::Schwimmt {
                        let (o, laengs) = (p.lage.origin, p.lage.basis.col_c());
                        natur.boot([o.x, o.z], laengs.x.atan2(laengs.z), HALB.map(|h| 2. * h));
                    }
                    self.anlegen(id, saat, p, &steg, &haeuser.stoffe);
                }
            }
        }
        let wind = Vector2::from_array(natur.wetter().wind);
        for (id, b) in &mut self.alle {
            let o = b.platz.lage.origin;
            // Frozen in it lies still.
            if b.platz.liegt != Liegt::Schwimmt || o.distance_squared_to(auge) > WEIT * WEIT || welt.eisdicke([o.x, o.z]) > 0. {
                continue;
            }
            let t = b.platz.lage * wiegt(self.uhr, *id, wind);
            b.knoten.set_transform(t);
            for s in &mut b.taue {
                let (hin, zug) = (s.ruhe - s.an, t * s.ring - s.ruhe);
                let d = hin / hin.length_squared().max(0.01);
                s.knoten.set_basis(Basis::from_cols(Vector3::RIGHT + zug * d.x, Vector3::UP + zug * d.y, Vector3::BACK + zug * d.z));
            }
        }
    }
}

impl Boote {
    pub fn benenne(&self, r: &mut crate::benennen::Strahl) {
        for b in self.alle.values() {
            r.ding(b.knoten.get_transform(), [2. * HALB[0], 0.85, 2. * HALB[1]], || crate::benennen::zier(Zier::Ruderboot));
        }
    }
}
