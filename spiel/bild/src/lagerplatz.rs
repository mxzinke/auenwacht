//! The camp of the first days: tents, the wagon with what is left on it, the fire with its logs. As long as it stands there is no castle.
//! The forms are in zimmerei::lagerplatz, the linen moves in godot/shader/zelt.gdshader. Nothing vanishes at once: a tent comes down,
//! is folded and rolled up, and somebody of the family carries it away.
use crate::formen::{Stoffe, eine_mitte, lage, netz, richtung, sicht};
use crate::haeuser::{Haeuser, auf_dem_wagen, geraet, haufenhoehe, in_reihe, warenbild};
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::mesh::{ArrayCustomFormat, ArrayFormat, ArrayType, PrimitiveType};
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::*;
use godot::obj::EngineBitfield;
use godot::prelude::*;
use landschaft::{Belag, Flaeche};
use regeln::kampf::STAMMKREIS;
use regeln::leute::{Mensch, Wer};
use regeln::nachtleben::STAEMME;
use regeln::{Ort, Ware, Welt};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI};
use zimmerei::Zier;
use zimmerei::lagerplatz::{SEILE, STANGEN, Zelttuch};

/// All the picture has to know of it.
#[derive(Clone, Default)]
pub struct Lager {
    pub feuer: Option<(Ort, bool)>,
    /// The first building of the village is only this camp, nothing of it is drawn as a castle.
    pub statt_burg: bool,
    /// Where somebody sits at it, looking at it. None: as at the fire in the court of the castle.
    pub sitze: Vec<(Ort, f32)>,
    pub karren: Option<(Ort, f32)>,
    pub ladung: Vec<(Ware, u16)>,
    /// By household, or `HERR`: where it stands and which way it looks.
    pub zelte: Vec<(u32, Ort, f32)>,
}
/// Lord and steward have a tent of their own.
pub const HERR: u32 = u32::MAX;

thread_local!(static PROBE: RefCell<Option<Lager>> = const { RefCell::new(None) });
/// The trodden earth of what is gone. Grass only grows back there while nobody looks.
type Hof = (Ort, f32, Ort);
thread_local!(static REST: RefCell<Vec<Hof>> = const { RefCell::new(vec![]) });
thread_local!(static TRAEGT: Cell<Option<u32>> = const { Cell::new(None) });
/// The only place that asks the rules. None: there is a castle.
pub fn lager(_welt: &Welt) -> Option<Lager> {
    PROBE.with_borrow(Clone::clone)
}
#[cfg(werkzeug)]
/// For the live command: a camp before the gate, though the rules know nothing of it.
pub fn stelle_probe(l: Option<Lager>) {
    PROBE.set(l);
}
#[cfg(werkzeug)]
/// As the rules set it up: the fire before the gate, the tents round it, the wagon beside the way.
pub fn probe(welt: &Welt, zelte: usize, voll: f32) -> Lager {
    let b = &welt.bauten[0];
    let feuer = [0., 23.];
    let hin = |p: Ort| (feuer[0] - p[0]).atan2(feuer[1] - p[1]);
    let am = |p: Ort| (b.welt(p), b.dreh + hin(p));
    let mut familien: Vec<u32> = welt.haushalte.iter().map(|h| h.id).collect();
    familien.truncate(zelte.saturating_sub(1));
    let plaetze = [[-6.4, 20.6], [-5.2, 27.6], [-10.6, 24.8], [-1.2, 30.4]];
    let mut alle: Vec<_> = familien.into_iter().zip(plaetze).map(|(h, p)| (h, am(p).0, am(p).1)).collect();
    if zelte > 0 {
        let (o, d) = am([6.6, 19.6]);
        alle.push((HERR, o, d));
    }
    let ladung = [(Ware::Stamm, 12), (Ware::Bretter, 12), (Ware::Brennholz, 6), (Ware::Kohl, 16), (Ware::Korn, 3), (Ware::Werkzeug, 2)];
    Lager {
        feuer: Some((b.welt(feuer), true)),
        statt_burg: b.fortschritt <= 0.,
        sitze: (0..8)
            .map(|k| {
                let w = 0.3 + k as f32 * PI / 4.;
                let o = b.welt(feuer);
                ([o[0] + 2.3 * w.sin(), o[1] + 2.3 * w.cos()], w + PI)
            })
            .collect(),
        karren: Some((b.welt([6.4, 28.4]), b.dreh + 2.2)),
        ladung: ladung.into_iter().map(|(w, n)| (w, (n as f32 * voll).round() as u16)).filter(|l| l.1 > 0).collect(),
        zelte: alle,
    }
}
/// Whether the first building is still only a camp, and nothing of it is to be drawn as a castle.
pub fn statt_burg(welt: &Welt, b: &regeln::Bau) -> bool {
    welt.bauten.first().is_some_and(|x| x.id == b.id) && lager(welt).is_some_and(|l| l.statt_burg)
}
/// Trodden by eight pairs of feet: round the fire, before each tent, and where the wagon is unloaded.
fn hof(l: &Lager) -> Vec<Hof> {
    let vor = |o: Ort, d: f32, weit: f32| [o[0] + weit * d.sin(), o[1] + weit * d.cos()];
    let mut v: Vec<Hof> = l.feuer.iter().map(|(o, _)| (*o, 0.5, [5.6, 5.6])).collect();
    v.extend(l.karren.iter().map(|(o, d)| (vor(*o, *d, -1.8), *d, [3.2, 3.4])));
    // On the bare ground under the linen no grass grows through the straw.
    v.extend(l.zelte.iter().map(|(_, o, d)| (vor(*o, *d, 0.9), *d, [2.1, 4.6])));
    v
}
pub fn hoefe(welt: &Welt) -> Vec<Flaeche> {
    let mut v = lager(welt).map_or(vec![], |l| hof(&l));
    v.extend(REST.with_borrow(Clone::clone));
    v.into_iter().map(|(ort, dreh, mass)| Flaeche { ort, dreh, mass, art: Belag::Hof }).collect()
}
/// Whether the camera sees anything within `weit` of there.
fn gesehen(k: Option<&Gd<Camera3D>>, p: Vector3, weit: f32) -> bool {
    k.is_some_and(|k| [[0., 0.], [weit, 0.], [-weit, 0.], [0., weit], [0., -weit]].iter().any(|q| k.is_position_in_frustum(p + Vector3::new(q[0], 0.3, q[1]))))
}
/// Somebody has the rolled up linen in both arms.
pub fn traegt(m: &Mensch) -> bool {
    TRAEGT.get() == Some(m.id)
}
/// The goods that must stay dry lie on the wagon first, then beside it.
const TROCKEN: [Ware; 9] = [Ware::Korn, Ware::Mehl, Ware::Brot, Ware::Salz, Ware::Tuch, Ware::Wolle, Ware::Werkzeug, Ware::Waffen, Ware::Glas];
/// The floor of the wagon, and the two halves of it that are free behind the chests.
const BODEN: f32 = 0.79;
const BETT: crate::haeuser::Bett = [0.62, 1.12, 0.95];

/// Where each piece of a ware is, seen from the wagon: on it (true) or on the ground beside it. Always the same place for the same piece,
/// so that nothing moves when others are taken away.
fn plaetze(w: Ware, n: usize, kasten: Aabb) -> Vec<(Transform3D, bool)> {
    let trocken = TROCKEN.contains(&w);
    let mut aus: Vec<_> = if trocken || w == Ware::Kohl {
        let seite = if trocken { 0.33 } else { -0.33 };
        auf_dem_wagen(w, kasten, BETT, n).into_iter().map(|t| (Transform3D::new(Basis::IDENTITY, Vector3::new(seite, BODEN, -1.32)) * t, true)).collect()
    } else {
        vec![]
    };
    let je = haufenhoehe(w);
    // Long timber along both sides of the wagon, the rest in a row behind it.
    let haufen = |k: usize| {
        let r = k as f32;
        match w {
            Ware::Stamm => (Vector3::new(-1.85 - 0.98 * r, 0., -0.75), FRAC_PI_2),
            Ware::Bretter => (Vector3::new(1.8 + 0.95 * r, 0., -0.6 - 0.25 * r), FRAC_PI_2),
            Ware::Brennholz => (Vector3::new(-0.75 - 1.25 * r, 0., -3.05), 0.),
            Ware::Stein => (Vector3::new(0.75 + 1.2 * r, 0., -3.05), 0.),
            _ => {
                let nr = Ware::ALLE.iter().filter(|x| !matches!(x, Ware::Stamm | Ware::Bretter | Ware::Brennholz | Ware::Stein)).position(|x| *x == w).unwrap_or(0);
                (Vector3::new((nr as f32 - 7.5) * 0.98, 0., -4.3 - 1.05 * r), 0.1 * (nr % 3) as f32)
            }
        }
    };
    let schon = aus.len();
    aus.extend((schon..n.min(schon + 8 * je)).map(|i| {
        let (o, d) = haufen((i - schon) / je);
        (Transform3D::new(Basis::from_axis_angle(Vector3::UP, d), o) * in_reihe(w, (i - schon) % je), false)
    }));
    aus
}

/// What they sit on: a log for two who sit side by side, a log or a block for whoever sits alone. A log (true) or a block, where, and its turn.
/// The wood lies a hand's breadth behind the seat, as at every other fire.
fn sitzholz(feuer: Ort, sitze: &[(Ort, f32)]) -> Vec<(bool, Ort, f32)> {
    let hinter = |p: Ort, w: f32| [p[0] - 0.15 * w.sin(), p[1] - 0.15 * w.cos()];
    if sitze.is_empty() {
        return STAEMME.into_iter().map(|w| (true, [feuer[0] + STAMMKREIS * w.sin(), feuer[1] + STAMMKREIS * w.cos()], w + PI)).collect();
    }
    let mut v = vec![];
    let mut k = 0;
    while k < sitze.len() {
        let (p, w) = sitze[k];
        match sitze.get(k + 1) {
            Some(&(q, _)) if regeln::abstand(p, q) < 1.3 => {
                let m = [(p[0] + q[0]) * 0.5, (p[1] + q[1]) * 0.5];
                let w = (feuer[0] - m[0]).atan2(feuer[1] - m[1]);
                v.push((true, hinter(m, w), w));
                k += 2;
            }
            _ => {
                v.push((k % 3 == 0, hinter(p, w), w));
                k += 1;
            }
        }
    }
    v
}

struct Form {
    gestell: [Gd<ArrayMesh>; 2],
    tuch: [Gd<ArrayMesh>; 2],
    laterne: Vector3,
    eingang: Vector3,
    innen: Vector3,
    /// From where to where the cloth is rolled.
    bahn: Vector2,
}
#[derive(Clone, Copy, PartialEq)]
enum Buendel {
    Steht,
    /// Rolled up on the ground.
    Liegt,
    Im(u32),
}
struct Zelt {
    wer: u32,
    knoten: Gd<Node3D>,
    gestell: [Gd<MeshInstance3D>; 2],
    tuch: Vec<Gd<MeshInstance3D>>,
    lampe: (Gd<MeshInstance3D>, Gd<MeshInstance3D>, Gd<OmniLight3D>),
    lage: Transform3D,
    eingang: Vector3,
    innen: Vector3,
    bahn: Vector2,
    auf: f32,
    hell: f32,
    /// Nobody lives in it any more, and since when.
    leer: Option<f32>,
    faellt: f32,
    rollt: f32,
    fort: f32,
    /// Seconds the roll has been waiting.
    liegt: f32,
    buendel: Buendel,
}
struct Wagen {
    knoten: Gd<Node3D>,
    teile: Vec<Gd<MeshInstance3D>>,
    haufen: HashMap<Ware, (Gd<MultiMeshInstance3D>, u16)>,
    lage: Transform3D,
    steht: f32,
}
/// A piece of the camp that is put up and burnt down in aufbau.rs: number, form, seed, place, turn, seconds, how far.
pub type Stueck = (u64, Zier, u64, Ort, f32, f32, f32);
pub const FEUER: u64 = 21 << 40;

pub struct Lagerplatz {
    wurzel: Gd<Node3D>,
    stoff: Option<Gd<ShaderMaterial>>,
    formen: HashMap<usize, Form>,
    zelte: Vec<Zelt>,
    wagen: Option<Wagen>,
    /// The camp as it last was, and the seconds since the rules have none any more.
    war: Option<Lager>,
    hof: Vec<Hof>,
    stueckzahl: u32,
    abbau: f32,
}
/// Seconds after the castle is finished: when the fire goes out, when the first log is taken away, when the first tent comes down.
const AUS: f32 = 3.;
const HOLZ: f32 = 9.;
/// Seconds until the last piece of the load is fetched.
const LEER: f32 = 24.;
const ZELTAB: f32 = 14.;
const JE_ZELT: f32 = 9.;

impl Lagerplatz {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Lagerplatz");
        eltern.add_child(&wurzel);
        REST.take();
        Self { wurzel, stoff: None, formen: HashMap::new(), zelte: vec![], wagen: None, war: None, hof: vec![], stueckzahl: 0, abbau: 0. }
    }
    /// What aufbau.rs has to put up, and how strong the fire burns: small by day, high in the evening.
    pub fn stuecke(&self, abend: f32) -> (Vec<Stueck>, f32) {
        let Some(l) = &self.war else { return (vec![], 0.) };
        let Some((o, brennt)) = l.feuer else { return (vec![], 0.) };
        let mut v = vec![];
        if self.abbau < AUS + 5. {
            v.push((FEUER, Zier::Lagerfeuer, 0, o, 0.3, 6., 1.));
        }
        let weg = |k: usize| self.abbau >= HOLZ + 1.6 * k as f32;
        for (k, (stamm, p, w)) in sitzholz(o, &l.sitze).into_iter().enumerate().filter(|x| !weg(x.0)) {
            v.push((FEUER | (1 + k as u64), if stamm { Zier::Sitzstamm } else { Zier::Sitzklotz }, k as u64, p, w, 5., 1.));
        }
        let scheite = l.ladung.iter().find(|x| x.0 == Ware::Brennholz).map_or(0, |x| x.1);
        // Behind the backs of those who sit there, and within reach.
        let (w, r) = if l.sitze.is_empty() { (3.65f32, 1.95) } else { (l.sitze[0].1 + PI / 8., 3.4) };
        let bis = if self.abbau > 0. { 0. } else { (0.12 + scheite as f32 / 8.).min(1.) };
        v.push((FEUER | 32, Zier::Feuerholz, 0, [o[0] + r * w.sin(), o[1] + r * w.cos()], w + PI, 8., bis));
        (v, if brennt && self.abbau < AUS { 0.42 + 0.58 * (abend * 1.6).min(1.) } else { 0. })
    }
    pub fn zeige(&mut self, welt: &Welt, haeuser: &mut Haeuser, leute: &crate::leute::Leute, abend: f32, dt: f32) {
        let l = lager(welt);
        let kamera = self.wurzel.get_viewport().and_then(|v| v.get_camera_3d());
        let jetzt = l.as_ref().map_or(vec![], hof);
        REST.with_borrow_mut(|r| {
            r.extend(std::mem::replace(&mut self.hof, jetzt.clone()));
            r.retain(|h| {
                let p = Vector3::new(h.0[0], welt.land.y(h.0), h.0[1]);
                let steht = self.wagen.as_ref().is_some_and(|w| w.lage.origin.distance_to(p) < 3.) || self.zelte.iter().any(|z| z.lage.origin.distance_to(p) < 2.);
                !jetzt.contains(h) && (steht || gesehen(kamera.as_ref(), p, 4.))
            });
        });
        match l {
            Some(l) => {
                self.abbau = 0.;
                self.baue_auf(welt, haeuser, &l);
                self.stueckzahl = l.ladung.iter().map(|x| x.1 as u32).sum();
                self.war = Some(l);
            }
            None if self.war.is_some() => {
                self.abbau += dt;
                // The castle has the stores now. Here they go piece by piece, always from the highest heap.
                let bleibt = (self.stueckzahl as f32 * (1. - (self.abbau - AUS) / LEER).clamp(0., 1.)).ceil() as u32;
                let ladung = self.war.as_mut().map(|l| &mut l.ladung).into_iter().flatten();
                let mut ladung: Vec<_> = ladung.collect();
                while ladung.iter().map(|l| l.1 as u32).sum::<u32>() > bleibt {
                    let Some(l) = ladung.iter_mut().max_by_key(|l| l.1) else { break };
                    l.1 -= 1;
                }
                let ladung: Vec<_> = ladung.into_iter().map(|l| *l).collect();
                for (k, z) in self.zelte.iter_mut().rev().enumerate() {
                    if z.leer.is_none() && self.abbau > ZELTAB + JE_ZELT * k as f32 {
                        z.leer = Some(0.);
                    }
                }
                if let Some(w) = &mut self.wagen {
                    w.lade(welt, &ladung);
                    if self.abbau > ZELTAB + JE_ZELT * self.zelte.len() as f32 + 16. {
                        w.steht -= dt / 12.;
                        w.teile.iter_mut().for_each(|t| t.set_instance_shader_parameter("fortschritt", &w.steht.max(0.).to_variant()));
                    }
                }
                if let Some(mut w) = self.wagen.take_if(|w| w.steht <= 0.) {
                    w.knoten.queue_free();
                }
                if self.wagen.is_none() && self.zelte.is_empty() && self.abbau > HOLZ + 20. {
                    self.war = None;
                }
            }
            None => return,
        }
        TRAEGT.set(None);
        let stunde = welt.stunde();
        for z in &mut self.zelte {
            z.weiter(welt, leute, abend, stunde, dt);
            // Nobody of them came by: put away while nobody looks.
            z.liegt += if z.buendel == Buendel::Liegt { dt } else { 0. };
            if z.liegt > 45. && !gesehen(kamera.as_ref(), z.lage.origin, 3.) {
                z.fort = 1.;
            }
        }
        self.zelte.retain_mut(|z| {
            let bleibt = z.fort < 1.;
            if !bleibt {
                z.knoten.queue_free();
                z.tuch.iter_mut().for_each(|t| t.queue_free());
            }
            bleibt
        });
        haeuser.zelte = self.zelte.iter().filter(|z| z.leer.is_none()).map(|z| (z.wer, z.lage * z.eingang, z.lage * z.innen)).collect();
    }
    fn baue_auf(&mut self, welt: &Welt, haeuser: &Haeuser, l: &Lager) {
        for &(wer, o, dreh) in &l.zelte {
            if !self.zelte.iter().any(|z| z.wer == wer && z.leer.is_none()) {
                let z = self.zelt(welt, &haeuser.stoffe, wer, o, dreh);
                self.zelte.push(z);
            }
        }
        for z in &mut self.zelte {
            if z.leer.is_none() && !l.zelte.iter().any(|x| x.0 == z.wer) {
                z.leer = Some(0.);
            }
        }
        if let Some((o, dreh)) = l.karren {
            if self.wagen.is_none() {
                self.wagen = Some(Wagen::neu(welt, &mut self.wurzel, &haeuser.stoffe, o, dreh));
            }
            if let Some(w) = &mut self.wagen {
                w.lade(welt, &l.ladung);
            }
        }
    }
    fn zelt(&mut self, welt: &Welt, stoffe: &Stoffe, wer: u32, o: Ort, dreh: f32) -> Zelt {
        let art = if wer == HERR { 3 } else { wer as usize % 3 };
        let stoff = self.stoff.get_or_insert_with(|| {
            let mut m = ShaderMaterial::new_gd();
            m.set_shader(&load::<Shader>("res://shader/zelt.gdshader"));
            for (feld, b) in ["bild", "bild_n"].into_iter().zip(stoffe.bilder()) {
                m.set_shader_parameter(feld, &b);
            }
            m
        });
        let f = self.formen.entry(art).or_insert_with(|| {
            let z = zimmerei::lagerplatz::zelt(art);
            let tief = |s: f32| z.tuch[0].liegt.iter().map(|p| p[2] * s).fold(-9f32, f32::max) * s;
            Form {
                gestell: [netz(&z.gestell.nah, stoffe), netz(&z.gestell.fern, stoffe)],
                tuch: [tuchnetz(&z.tuch[0], stoff), tuchnetz(&z.tuch[1], stoff)],
                laterne: Vector3::from_array(z.laterne),
                eingang: Vector3::from_array(z.eingang),
                innen: Vector3::from_array(z.innen),
                bahn: Vector2::new(tief(1.), tief(-1.)),
            }
        });
        // It follows the slope, so that the hem lies on the grass all round.
        let wo = crate::fleck::liegt(welt, o, dreh, 1.3);
        let mut knoten = Node3D::new_alloc();
        knoten.set_transform(wo);
        self.wurzel.add_child(&knoten);
        let teil = |k: &mut Gd<Node3D>, m: &Gd<ArrayMesh>, von: f32, bis: f32, wurf: Wurf| {
            let mut t = MeshInstance3D::new_alloc();
            t.set_mesh(m);
            t.set_cast_shadows_setting(wurf);
            sicht(&t, von, bis);
            k.add_child(&t);
            t
        };
        let mut gestell = [teil(&mut knoten, &f.gestell[0], 0., NAH, Wurf::OFF), teil(&mut knoten, &f.gestell[1], NAH, 170., Wurf::OFF)];
        // Under the cloth it is dry.
        gestell.iter_mut().for_each(|g| g.set_instance_shader_parameter("schirm", &2.3f32.to_variant()));
        eine_mitte(&mut gestell);
        // The linen hangs in the valley and not in the tent: later somebody carries it off.
        let mut wurzel = self.wurzel.clone();
        let mut tuch = vec![
            teil(&mut wurzel, &f.tuch[0], 0., NAH, Wurf::OFF),
            teil(&mut wurzel, &f.tuch[1], NAH, 260., Wurf::OFF),
            teil(&mut wurzel, &f.tuch[1], 0., 120., Wurf::SHADOWS_ONLY),
        ];
        eine_mitte(&mut tuch[..2]);
        for t in &mut tuch {
            t.set_transform(wo);
            t.set_instance_shader_parameter("laterne", &f.laterne.to_variant());
            t.set_instance_shader_parameter("bahn", &f.bahn.to_variant());
        }
        let mut haengt = MeshInstance3D::new_alloc();
        if let Some(m) = geraet("laterne") {
            haengt.set_mesh(&m);
        }
        haengt.set_position(f.laterne + Vector3::UP * 0.16);
        haengt.set_cast_shadows_setting(Wurf::OFF);
        sicht(&haengt, 0., 40.);
        let mut glas = crate::leute::nachtglas();
        glas.set_visible(false);
        haengt.add_child(&glas);
        knoten.add_child(&haengt);
        let mut licht = crate::formen::laterne(&mut knoten, f.laterne, f.laterne, 5.5);
        licht.set_visible(false);
        Zelt {
            wer,
            knoten,
            gestell,
            tuch,
            lampe: (haengt, glas, licht),
            lage: wo,
            eingang: f.eingang,
            innen: f.innen,
            bahn: f.bahn,
            auf: 1.,
            hell: -1.,
            leer: None,
            faellt: 0.,
            rollt: 0.,
            fort: 0.,
            liegt: 0.,
            buendel: Buendel::Steht,
        }
    }
}
/// From here on the picture for afar.
const NAH: f32 = 42.;
impl Zelt {
    fn weiter(&mut self, welt: &Welt, leute: &crate::leute::Leute, abend: f32, stunde: f32, dt: f32) {
        let tor = self.lage * self.eingang;
        let mitte = self.lage.origin;
        let nah = |o: Vector3, p: Vector3, weit: f32| Vector2::new(o.x - p.x, o.z - p.z).length() < weit;
        if let Some(seit) = &mut self.leer {
            *seit += dt;
            // Somebody has to take hold of it. If all of them are elsewhere, it goes on after a while.
            let hand = *seit > 25. || welt.leute.iter().any(|m| m.wer != Wer::Kind && m.drin.is_none() && nah(Vector3::new(m.ort[0], 0., m.ort[1]), mitte, 9.));
            if hand || self.faellt > 0. {
                self.faellt = (self.faellt + dt / 4.2).min(1.);
            }
            if self.faellt >= 1. {
                self.rollt = (self.rollt + dt / 6.5).min(1.);
            }
        }
        let hell =
            if self.leer.is_some() { 0. } else { crate::lampen::angezuendet(abend, crate::lampen::los(mitte.x, mitte.z)) * if (4.5..22.5).contains(&stunde) { 1. } else { 0.62 } };
        let schlaeft = welt.leute.iter().any(|m| m.drin == welt.bauten.first().map(|b| b.id) && (m.haushalt == self.wer || self.wer == HERR));
        let geht = welt.leute.iter().any(|m| leute.ort(m.id).is_some_and(|p| nah(p, tor, 1.5)));
        let zu = schlaeft && (abend > 0.4 || !(5.5..21.).contains(&stunde));
        let auf = if self.leer.is_some() {
            0.
        } else if geht {
            0.9
        } else if zu {
            0.06
        } else {
            1.
        };
        self.auf += (auf - self.auf).clamp(-0.8 * dt, 1.3 * dt);
        if (hell - self.hell).abs() > 0.01 {
            self.hell = hell;
            let (_, glas, licht) = &mut self.lampe;
            glas.set_visible(hell > 0.03);
            licht.set_visible(hell > 0.03);
            licht.set_param(light_3d::Param::ENERGY, 2.1 * hell);
        }
        let stand = Vector4::new(weich(self.auf), self.faellt, self.rollt, self.hell.max(0.));
        self.tuch.iter_mut().for_each(|t| t.set_instance_shader_parameter("stand", &stand.to_variant()));
        if self.leer.is_some() {
            // The ropes are untied, the poles are drawn from under the cloth, and the straw stays until all is over.
            let bis = if self.rollt < 1. {
                let seile = 1. - (1. - SEILE) * (self.leer.unwrap_or(0.) / 3.).min(1.);
                if self.faellt <= 0. { seile } else { (SEILE - (SEILE - STANGEN + 0.02) * (self.faellt / 0.22).min(1.)).min(seile) }
            } else {
                self.fort += dt / 30.;
                (STANGEN - 0.02) * (1. - self.fort)
            };
            self.gestell.iter_mut().for_each(|g| g.set_instance_shader_parameter("fortschritt", &bis.max(0.).to_variant()));
            self.lampe.0.set_visible(self.faellt < 0.05);
        }
        self.trage(welt, leute, dt);
    }
    /// The roll lies where the doorway was, until somebody of the family comes by with free hands.
    fn trage(&mut self, welt: &Welt, leute: &crate::leute::Leute, dt: f32) {
        if self.rollt < 1. {
            return;
        }
        let rolle = self.lage * Vector3::new(0., 0.17, self.bahn.x);
        if self.buendel == Buendel::Steht {
            self.buendel = Buendel::Liegt;
        }
        let frei = |m: &Mensch| m.wer != Wer::Kind && m.drin.is_none() && m.traegt.is_none() && m.festlast.is_none() && m.gegner.is_none() && m.tot.is_none() && !m.schlaf;
        if self.buendel == Buendel::Liegt {
            // Until then the place stays as it is.
            self.fort = self.fort.min(0.9);
            let wer = welt.leute.iter().filter(|m| frei(m) && m.tempo > 0. && TRAEGT.get().is_none()).filter(|m| self.wer == HERR || m.haushalt == self.wer || self.fort >= 0.9);
            let naechster = wer
                .filter_map(|m| Some((m, leute.ort(m.id)?)))
                .filter(|(_, p)| p.distance_to(rolle) < 2.6)
                .min_by(|a, b| a.1.distance_to(rolle).total_cmp(&b.1.distance_to(rolle)));
            if let Some((m, _)) = naechster {
                self.buendel = Buendel::Im(m.id);
            }
        }
        let Buendel::Im(id) = self.buendel else { return };
        let Some((m, p, blick)) = welt.leute.iter().find(|m| m.id == id).and_then(|m| Some((m, leute.ort(id)?, leute.blick(id)?))).filter(|x| frei(x.0)) else {
            // Through a door, or both hands are needed: put away.
            self.tuch.iter_mut().for_each(|t| t.set_visible(false));
            self.fort = self.fort.max(0.5);
            return;
        };
        TRAEGT.set(Some(m.id));
        let b = Basis::from_axis_angle(Vector3::UP, blick);
        let arme = p + b * Vector3::new(0., 1.02, 0.34);
        let ist = self.tuch[0].get_transform();
        // It comes up from the ground into the arms, a little shorter, for it is folded once more.
        let auf = (4. * dt).min(1.);
        let ziel = Transform3D::new(b * Basis::from_scale(Vector3::new(0.82, 1., 1.)), Vector3::ZERO);
        let ziel = Transform3D::new(ziel.basis, arme - ziel.basis * Vector3::new(0., 0.17, self.bahn.x));
        let neu = if ist.origin.distance_to(ziel.origin) < 0.25 { ziel } else { crate::formen::dazwischen(&ist, &ziel, auf) };
        self.tuch.iter_mut().for_each(|t| t.set_transform(neu));
    }
}
fn weich(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
impl Wagen {
    fn neu(welt: &Welt, wurzel: &mut Gd<Node3D>, stoffe: &Stoffe, o: Ort, dreh: f32) -> Self {
        let bau = zimmerei::ziere(Zier::Reisewagen, 0);
        let mut knoten = Node3D::new_alloc();
        let wo = crate::karren::abgestellt(o, dreh, &|p| welt.land.y(p));
        knoten.set_transform(wo);
        let (nah, fern) = (netz(&bau.nah, stoffe), netz(&bau.fern, stoffe));
        let mut teile: Vec<_> = [(&nah, 0., NAH, Wurf::OFF), (&fern, NAH, 200., Wurf::OFF), (&fern, 0., 90., Wurf::SHADOWS_ONLY)]
            .into_iter()
            .map(|(m, von, bis, wurf)| {
                let mut t = MeshInstance3D::new_alloc();
                t.set_mesh(m);
                t.set_cast_shadows_setting(wurf);
                sicht(&t, von, bis);
                knoten.add_child(&t);
                t
            })
            .collect();
        eine_mitte(&mut teile[..2]);
        wurzel.add_child(&knoten);
        Self { knoten, teile, haufen: HashMap::new(), lage: wo, steht: 1. }
    }
    fn lade(&mut self, welt: &Welt, ladung: &[(Ware, u16)]) {
        self.haufen.retain(|w, h| {
            let da = ladung.iter().any(|l| l.0 == *w && l.1 > 0);
            if !da {
                h.0.queue_free();
            }
            da
        });
        for &(w, n) in ladung.iter().filter(|l| l.1 > 0) {
            if self.haufen.get(&w).is_some_and(|h| h.1 == n) {
                continue;
            }
            let Some(mesh) = geraet(warenbild(w)) else { continue };
            let (knoten, alt) = self.haufen.entry(w).or_insert_with(|| {
                let mut mm = MultiMesh::new_gd();
                mm.set_transform_format(TransformFormat::TRANSFORM_3D);
                mm.set_use_colors(true);
                mm.set_use_custom_data(true);
                mm.set_mesh(&mesh);
                let mut k = MultiMeshInstance3D::new_alloc();
                k.set_multimesh(&mm);
                sicht(&k, 0., 200.);
                self.knoten.add_child(&k);
                (k, 0)
            });
            *alt = n;
            let zurueck = self.lage.affine_inverse();
            let dreh = richtung(self.lage.basis.col_c(), Vector3::BACK);
            let eben = lage([self.lage.origin.x, self.lage.origin.z], 0., dreh.x.atan2(dreh.z));
            let mut zahlen: Vec<f32> = vec![];
            for (i, (t, oben)) in plaetze(w, n as usize, mesh.get_aabb()).into_iter().enumerate() {
                let t = if oben {
                    t
                } else {
                    // Beside the wagon it lies on the ground there, whatever the wagon leans.
                    let mut t = eben * t;
                    t.origin.y += welt.land.y([t.origin.x, t.origin.z]);
                    zurueck * t
                };
                let los = |k: f32| ((i as f32 * 12.9898 + w as u8 as f32 * 37.7 + k).sin() * 43758.547).rem_euclid(1.);
                let (hell, warm) = (0.86 + 0.2 * los(0.), 0.05 * los(1.7) - 0.025);
                let [a, b, c] = t.basis.rows;
                zahlen.extend([a.x, a.y, a.z, t.origin.x, b.x, b.y, b.z, t.origin.y, c.x, c.y, c.z, t.origin.z]);
                zahlen.extend([hell * (1. + warm), hell, hell * (1. - warm), 1.]);
                zahlen.extend([1., 0., if w == Ware::Stamm { 1. + (i % 5) as f32 } else { 0. }, 0.]);
            }
            let Some(mut mm) = knoten.get_multimesh() else { continue };
            mm.set_instance_count((zahlen.len() / 20) as i32);
            mm.set_buffer(&PackedFloat32Array::from(&zahlen[..]));
        }
    }
}
/// The numbers of the linen for Godot. It sees the front where the corners run clockwise.
fn tuchnetz(t: &Zelttuch, stoff: &Gd<ShaderMaterial>) -> Gd<ArrayMesh> {
    let mut felder = VarArray::new();
    felder.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    let mut setze = |k: ArrayType, v: Variant| felder.set(k.ord() as usize, &v);
    let v3 = |v: &[[f32; 3]]| PackedVector3Array::from(&v.iter().map(|p| Vector3::from_array(*p)).collect::<Vec<_>>()[..]).to_variant();
    let v2 = |v: &[[f32; 2]]| PackedVector2Array::from(&v.iter().map(|p| Vector2::new(p[0], p[1])).collect::<Vec<_>>()[..]).to_variant();
    let vier = |v: &[[f32; 4]]| PackedFloat32Array::from(v.as_flattened()).to_variant();
    setze(ArrayType::VERTEX, v3(&t.ort));
    setze(ArrayType::NORMAL, v3(&t.normale));
    // The weave runs along the hem.
    let quer: Vec<[f32; 4]> = t
        .normale
        .iter()
        .map(|n| {
            let q = richtung(Vector3::UP.cross(Vector3::from_array(*n)), Vector3::RIGHT);
            [q.x, q.y, q.z, 1.]
        })
        .collect();
    setze(ArrayType::TANGENT, vier(&quer));
    setze(ArrayType::COLOR, PackedColorArray::from(&t.farbe.iter().map(|c| Color::from_rgba(c[0] / 3., c[1] / 3., c[2] / 3., c[3])).collect::<Vec<_>>()[..]).to_variant());
    setze(ArrayType::TEX_UV, v2(&t.uv));
    setze(ArrayType::TEX_UV2, v2(&t.wind));
    setze(ArrayType::CUSTOM0, vier(&t.klappe));
    setze(ArrayType::CUSTOM1, vier(&t.achse));
    setze(ArrayType::CUSTOM2, PackedFloat32Array::from(t.liegt.as_flattened()).to_variant());
    setze(ArrayType::INDEX, PackedInt32Array::from(&t.index.chunks_exact(3).flat_map(|d| [d[0] as i32, d[2] as i32, d[1] as i32]).collect::<Vec<_>>()[..]).to_variant());
    let [vier, drei] = [ArrayCustomFormat::RGBA_FLOAT, ArrayCustomFormat::RGB_FLOAT].map(|f| f.ord() as u64);
    let form = vier << ArrayFormat::CUSTOM0_SHIFT.ord() | vier << ArrayFormat::CUSTOM1_SHIFT.ord() | drei << ArrayFormat::CUSTOM2_SHIFT.ord();
    let mut mesh = ArrayMesh::new_gd();
    mesh.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &felder).flags(ArrayFormat::from_ord(form)).done();
    mesh.surface_set_material(0, stoff);
    // Flaps swing out of it, and the wind bellies it.
    let a = mesh.get_aabb();
    mesh.set_custom_aabb(Aabb::new(a.position - Vector3::new(0.8, 0.2, 0.4), a.size + Vector3::new(1.6, 0.4, 1.6)));
    mesh
}
#[cfg(test)]
mod tests {
    use super::*;
    /// Taking the last piece away leaves all others where they are.
    /// Whoever sits at the fire has wood under them, and the fire is before them.
    #[test]
    fn keiner_sitzt_in_der_luft() {
        let o = [40., -12.];
        let am = |w: f32, r: f32| ([o[0] + r * w.sin(), o[1] + r * w.cos()], w + PI);
        let einzeln: Vec<_> = (0..8).map(|k| am(0.4 + k as f32 * PI / 4., 2.3)).collect();
        let paare: Vec<_> = (0..8).map(|k| am((k / 2) as f32 * PI / 2. + [-0.2, 0.2][k % 2], 2.3)).collect();
        for sitze in [einzeln, paare] {
            let holz = sitzholz(o, &sitze);
            for (p, _) in &sitze {
                let traegt = holz.iter().any(|(stamm, m, w)| {
                    let (d, s, c) = ([p[0] - m[0], p[1] - m[1]], w.sin(), w.cos());
                    (d[0] * c - d[1] * s).abs() < if *stamm { 0.75 } else { 0.1 } && (0. ..0.25).contains(&(d[0] * s + d[1] * c))
                });
                assert!(traegt, "{p:?}");
            }
        }
    }
    #[test]
    fn nichts_rutscht() {
        let kasten = Aabb::new(Vector3::new(-0.2, 0., -0.2), Vector3::new(0.4, 0.35, 0.4));
        for w in Ware::ALLE {
            for n in 1..30 {
                let (a, b) = (plaetze(w, n, kasten), plaetze(w, n + 1, kasten));
                assert!(a.len() <= b.len() && a.iter().zip(&b).all(|(x, y)| x.1 == y.1 && x.0.origin.distance_to(y.0.origin) < 1e-4), "{w:?} {n}");
            }
        }
    }
}
