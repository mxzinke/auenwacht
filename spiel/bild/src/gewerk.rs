//! What lies about at a workplace while somebody works there: dough, embers, loaves. It follows the hands and the plan of the worker, never a clock of its own.
use crate::feuer::{Brennt, Vorrat, flackern};
use crate::formen::{Stoffe, netz, sicht};
use crate::geraetschaft::stelle;
use crate::haeuser::{Haeuser, geraet, in_reihe};
use crate::leute::{FORMEN, HITZEN, LAIBE, Leute, UEBER, formt, griff_als_naechstes, noch};
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::*;
use godot::prelude::*;
use regeln::leute::{Tun, Wirkung};
use regeln::tenne::{Griff, Lage, MITTE};
use regeln::werk::{BOCK, BRUCHPLATZ, FAESSCHEN, FASSPLATZ, HALDE, LEERFASS, SCHNITT, saegt};
use regeln::{Art, Bau, Haltung, Mensch, Ware, Welt};
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Half the trunk on the trestle, to just before its sawn face.
const SAEGESTAMM: f32 = 1.2255;
/// Further away nobody sees a loaf.
const WEIT: f32 = 70.;

/// The step of the work that comes next or is being done, and how far the hands are in it.
struct Schritt<'a> {
    wer: &'a Mensch,
    was: Haltung,
    jetzt: bool,
    t: f32,
}
fn schritte<'a>(welt: &'a Welt, leute: &Leute, b: &Bau) -> Vec<Schritt<'a>> {
    let alle = welt.leute.iter().filter(|m| m.arbeit == Some(b.id));
    let s = alle.filter_map(|m| {
        let i = m.plan().iter().position(|t| matches!(t, Tun::Tu(_, _, Wirkung::Werkt(x) | Wirkung::Rezept(x) | Wirkung::Brocken(x)) if *x == b.id))?;
        let Tun::Tu(was, ..) = m.plan()[i] else { return None };
        let jetzt = i == 0 && m.haltung == was;
        Some(Schritt { wer: m, was, jetzt, t: if jetzt { leute.zeit(m.id).unwrap_or(m.seit) } else { 0. } })
    });
    s.collect()
}
/// How far a grip has come, 0 to 1.
fn anteil(s: &Schritt) -> f32 {
    match s.wer.plan().front() {
        Some(Tun::Tu(_, d, _)) if s.jetzt => (s.wer.seit / d.max(0.1)).min(1.),
        _ => 0.,
    }
}
/// What the books still have in the house, but the worker already in hand.
pub fn entnommen(welt: &Welt, b: &Bau, w: Ware) -> u16 {
    if b.art == Art::Steinbruch {
        return (w == Ware::Stein && crate::bruchkran::am_haken(welt, b)) as u16;
    }
    let arbeitet = |m: &&Mensch| m.arbeit == Some(b.id) && m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Rezept(x)) if *x == b.id));
    let Some(m) = welt.leute.iter().find(arbeitet) else { return 0 };
    let da = griff_als_naechstes(m) == Some(m.haltung);
    let genommen = match (b.art, w) {
        // The sheaf goes last, after the casks.
        (Art::Braukeller | Art::Muehle, Ware::Korn) => noch(m, Haltung::Heben) == 0 || noch(m, Haltung::Ablegen) == 0 && da && m.seit > 0.4,
        (Art::Schmiede, Ware::Eisen) => noch(m, Haltung::Gluehen) < HITZEN || da,
        (Art::Saege, Ware::Stamm) => noch(m, Haltung::Heben) == 0 || da && m.haltung == Haltung::Heben,
        (Art::Salzerei, Ware::Fisch) | (Art::Backstube, Ware::Mehl) => noch(m, Haltung::Heben) == 0 || da && m.haltung == Haltung::Heben && m.seit > 0.4,
        _ => false,
    };
    genommen as u16
}
fn weich(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
fn zeig(m: &mut Gd<MeshInstance3D>, an: bool) {
    if m.is_visible() != an {
        m.set_visible(an);
    }
}

/// A hearth with a light over it, which grows and dies down slowly.
struct Herd {
    feuer: crate::feuer::Feuer,
    licht: Gd<OmniLight3D>,
    glut: f32,
    lohe: f32,
    hell: f32,
}
impl Herd {
    fn neu(k: &mut Gd<Node3D>, vorrat: &mut Vorrat, ort: Vector3, mass: Vector3, licht: Vector3, reichweite: f32) -> Self {
        Self { feuer: vorrat.lege(k, Brennt::Herd, ort, mass), licht: crate::formen::lampe(k, licht, reichweite, true), glut: 0., lohe: 0., hell: 1. }
    }
    /// `glut`: how bright the embers should be, `lohe`: how high the flames.
    fn zeige(&mut self, glut: f32, lohe: f32, abend: f32, zeit: f32, dt: f32) {
        self.glut += (glut - self.glut) * (1. - (-0.7 * dt).exp());
        self.lohe += (lohe - self.lohe) * (1. - (-1.4 * dt).exp());
        self.feuer.zeige(self.lohe, self.glut);
        let an = self.glut > 0.04;
        if self.licht.is_visible() != an {
            self.licht.set_visible(an);
        }
        if an {
            self.licht.set_param(light_3d::Param::ENERGY, 0.86 * self.glut * self.hell * flackern(zeit, self.hell) * (0.9 + 0.9 * abend));
        }
    }
}

/// The table, the oven, the baskets.
struct Backwerk {
    teig: Gd<MeshInstance3D>,
    tisch: Vec<Gd<MeshInstance3D>>,
    ofen: Vec<Gd<MeshInstance3D>>,
    koerbe: Vec<Gd<MeshInstance3D>>,
    fallen: Vec<Gd<MeshInstance3D>>,
    korbort: Vector3,
    feuer: Herd,
}
/// Contact of the table: its top, and where in front of the baker the dough lies.
const TISCH: f32 = 0.935;
const LAIB: f32 = 0.15;
/// Where the baker stands before the oven, as in regeln::werk.
const OFENPLATZ: [f32; 2] = [0., 2.9];
/// As in bewegung/arbeit.py: the lump, the place of the finished loaf, when it is pushed there and for how long.
const SCHIEBEN: [f32; 4] = [-0.3, 0.42, 0.62, 0.18];

impl Backwerk {
    fn neu(k: &mut Gd<Node3D>, vorrat: &mut Vorrat, platz: impl Fn(&str) -> Vector3) -> Self {
        let mut viele = |n: usize, was: &str| (0..n).map(|_| stelle(k, was, Transform3D::IDENTITY)).collect::<Vec<_>>();
        let (tisch, ofen, koerbe, fallen) = (viele(LAIBE, "laib_roh"), viele(LAIBE, "laib_roh"), viele(4, "korb"), viele(LAIBE, "laib_roh"));
        let teig = stelle(k, "teig", Transform3D::IDENTITY);
        let glut = platz("ofen");
        let mut feuer = Herd::neu(k, vorrat, glut, Vector3::new(1., 1.2, 1.), glut + Vector3::new(0., 0.35, 0.75), 3.4);
        feuer.hell = 1.3;
        Self { teig, tisch, ofen, koerbe, fallen, korbort: platz("brot"), feuer }
    }
    fn zeige(&mut self, b: &Bau, s: Option<&Schritt>, abend: f32, zeit: f32, dt: f32) {
        let (mut am_tisch, mut im_ofen, mut faellt) = (0, 0, None);
        let (mut schub, mut klumpen, mut braun) = (0., None, 0.);
        if let Some(s) = s {
            let vorbei = s.jetzt && s.t >= UEBER;
            match s.was {
                Haltung::Kneten => {
                    if let Some(t) = formt(s.wer) {
                        let (k, u) = ((t / FORMEN) as usize, (s.t / FORMEN).fract());
                        let x = SCHIEBEN[1] * weich((u - SCHIEBEN[2]) / SCHIEBEN[3]);
                        // The new one pushes the others on.
                        let da = u >= SCHIEBEN[2] + SCHIEBEN[3];
                        am_tisch = (k + usize::from(da)).min(LAIBE);
                        schub = if da { 0. } else { (x - SCHIEBEN[1] + LAIB).max(0.) };
                        klumpen = Some((t, 1. - (k as f32 + weich((u - 0.08) / 0.07)) / LAIBE as f32));
                    }
                }
                Haltung::Aufnehmen => am_tisch = if vorbei { 0 } else { LAIBE },
                Haltung::Einschiessen => im_ofen = if vorbei { LAIBE } else { 0 },
                Haltung::Stehen if noch(s.wer, Haltung::Ausbacken) > 0 => (im_ofen, braun) = (LAIBE, if s.jetzt { (s.wer.seit / 6.).min(1.) } else { 0. }),
                Haltung::Ausbacken => (im_ofen, braun) = (if vorbei { 0 } else { LAIBE }, 1.),
                Haltung::Abschieben => faellt = vorbei.then_some(s.t - UEBER),
                _ => {}
            }
        }
        let (hin, mitte) = (Vector3::new(-1.15, TISCH, 2.36), 0.47);
        zeig(&mut self.teig, klumpen.is_some_and(|k| k.1 > 0.02));
        if let Some((t, rest)) = klumpen {
            let x = SCHIEBEN[0] * weich(t / 0.45);
            let m = rest.cbrt() * 0.92;
            self.teig.set_transform(Transform3D::new(Basis::from_scale(Vector3::splat(m)), hin + Vector3::new(x, 0., mitte + 0.015)));
        }
        let gedreht = Basis::from_axis_angle(Vector3::UP, std::f32::consts::FRAC_PI_2);
        for (j, m) in self.tisch.iter_mut().enumerate() {
            zeig(m, j < am_tisch);
            if j < am_tisch {
                let reihe = (am_tisch - 1 - j) as f32 * LAIB + schub;
                // The clip has them lengthwise away from the baker.
                m.set_position(hin + Vector3::new(SCHIEBEN[1] + reihe, 0., mitte));
            }
        }
        for (j, m) in self.ofen.iter_mut().enumerate() {
            zeig(m, j < im_ofen);
            if j < im_ofen {
                let auf = 1. + 0.28 * weich(braun);
                m.set_transform(Transform3D::new(gedreht * Basis::from_scale(Vector3::new(1., auf, 1.)), Vector3::new(0.24, 0.937, 1.35 - LAIB * j as f32)));
                m.set_instance_shader_parameter("gebacken", &weich(braun).to_variant());
            }
        }
        // As many empty baskets as there is room for full ones.
        let voll = b.lager()[Ware::Brot] as usize;
        for (i, k) in self.koerbe.iter_mut().enumerate() {
            zeig(k, i >= voll);
            let t = in_reihe(Ware::Brot, i);
            k.set_transform(Transform3D::new(t.basis, self.korbort + t.origin + Vector3::UP * 0.114 - t.basis * Vector3::new(0.18, 0., 0.)));
        }
        for (j, m) in self.fallen.iter_mut().enumerate() {
            zeig(m, faellt.is_some());
            if let Some(t) = faellt {
                let ab = weich((t - 0.05 * j as f32) / 0.24);
                let korb = in_reihe(Ware::Brot, (voll + j % 2).min(3)).origin + Vector3::new([-0.05, 0., 0.05][j], 0.14 + 0.05 * (j / 2) as f32, 0.02);
                // Where the peel has them at that moment, tipped and over the baskets: as `abschieben` in bewegung/arbeit.py.
                let (weit, quer) = (1.42 + LAIB * j as f32, -0.24);
                let [o, k] = [OFENPLATZ, regeln::werk::BACKGANG[3]];
                let v = crate::formen::richtung(Vector3::new(k[0] - o[0], 0., k[1] - o[1]), Vector3::BACK);
                let von = Vector3::new(o[0] + v.x * weit + v.z * quer, 1.278 - 0.2 * (weit - 0.26), o[1] + v.z * weit - v.x * quer) - self.korbort;
                m.set_transform(Transform3D::new(
                    Basis::from_axis_angle(Vector3::UP, 0.6 + (0.3 + 0.8 * j as f32) * ab) * Basis::from_scale(Vector3::new(1., 1.28, 1.)),
                    self.korbort + von.lerp(korb, ab),
                ));
                m.set_instance_shader_parameter("gebacken", &1f32.to_variant());
            }
        }
        let backt = s.is_some_and(|s| !matches!(s.was, Haltung::Heben | Haltung::Ablegen | Haltung::Kneten) || s.jetzt);
        let soll = if backt { 1. } else { 0.9 * (1. - (b.ruhe - 20.) / 240.).clamp(0., 1.) };
        self.feuer.zeige(soll, backt as u8 as f32, abend, zeit, dt);
    }
}

/// The hearth with its bellows. The pole over them follows the smith's hand.
struct Esse {
    feuer: Herd,
    deckel: Gd<MeshInstance3D>,
    leder: Gd<MeshInstance3D>,
    stange: Gd<MeshInstance3D>,
    griff: Gd<MeshInstance3D>,
    zug: Gd<MeshInstance3D>,
    balg: Vector3,
    mitte: Vector3,
    hoch: f32,
}
/// As in bewegung/arbeit.py: the middle of the grip's way and how far it goes, seconds of one pull, the rope above it.
const ZUG: [f32; 4] = [1.35, 0.17, 3.2, 0.62];
/// Half the pole, and how it lies across the bellows.
const STANGE: (f32, f32) = (0.92, 0.661);
/// How hard the bellows blow at this second of the grip: they close while the hand goes up again.
pub fn blaest(t: f32) -> f32 {
    (-(TAU * t / ZUG[2]).sin()).max(0.)
}
impl Esse {
    fn neu(k: &mut Gd<Node3D>, vorrat: &mut Vorrat, platz: impl Fn(&str) -> Vector3) -> Self {
        let glut = platz("esse");
        let mut feuer = Herd::neu(k, vorrat, glut, Vector3::new(0.92, 1.1, 1.7), glut + Vector3::new(0.1, 0.6, 0.35), 4.6);
        feuer.hell = 1.7;
        let mut neu = |was: &str| stelle(k, was, Transform3D::IDENTITY);
        Self {
            feuer,
            deckel: neu("balgdeckel"),
            leder: neu("balgleder"),
            stange: neu("balgstange"),
            griff: neu("balggriff"),
            zug: neu("strick"),
            balg: platz("balg"),
            mitte: platz("stange"),
            hoch: 0.4,
        }
    }
    fn zeige(&mut self, b: &Bau, s: Option<&Schritt>, abend: f32, zeit: f32, dt: f32) {
        let [y, weit, takt, seil] = ZUG;
        let zieht = s.is_some_and(|s| s.was == Haltung::Gluehen && s.jetzt);
        let soll = if zieht { (TAU * s.unwrap().t / takt).cos() } else { 0.4 };
        self.hoch += (soll - self.hoch) * (1. - (-if zieht { 14. } else { 2.5 } * dt).exp());
        let (halb, quer) = STANGE;
        let hand = y + weit * self.hoch;
        let kipp = ((hand + seil - self.mitte.y) / halb).clamp(-0.5, 0.5).asin();
        let lage = Basis::from_axis_angle(Vector3::UP, quer) * Basis::from_axis_angle(Vector3::BACK, -kipp);
        self.stange.set_transform(Transform3D::new(lage, self.mitte));
        let vorn = self.mitte - lage.col_a() * halb;
        self.griff.set_transform(Transform3D::new(Basis::IDENTITY, vorn - Vector3::UP * seil));
        let auf = 0.27 - 0.17 * self.hoch;
        self.deckel.set_transform(Transform3D::new(Basis::from_axis_angle(Vector3::BACK, auf), self.balg));
        self.leder.set_transform(Transform3D::new(Basis::from_scale(Vector3::new(1., 1.15 * auf.tan(), 1.)), self.balg));
        let hinten = self.mitte + lage.col_a() * halb;
        let ring = self.balg + Vector3::new(1.08 * auf.cos(), 1.08 * auf.sin() + 0.07, 0.);
        let strang = hinten - ring;
        let l = strang.length();
        let b_ = Basis::from_axis_angle(Vector3::RIGHT, (strang.z / l).asin()) * Basis::from_axis_angle(Vector3::BACK, -(strang.x / l).asin());
        self.zug.set_transform(Transform3D::new(b_ * Basis::from_scale(Vector3::new(1., l, 1.)), ring));
        let blaest = if zieht { 0.35 * blaest(s.unwrap().t) } else { 0. };
        let soll = if s.is_some() { 0.8 + blaest } else { 0.8 * (1. - (b.ruhe - 20.) / 240.).clamp(0., 1.) };
        self.feuer.zeige(soll, if zieht { 0.55 + 1.2 * blaest } else { 0. }, abend, zeit, dt * if zieht { 4. } else { 1. });
    }
}
/// Kettle fire, mash tun, and the casks before and after they are filled.
struct Sud {
    feuer: Herd,
    maische: Gd<MeshInstance3D>,
    bottich: Vector3,
    spiegel: f32,
    faesser: Vec<Gd<MeshInstance3D>>,
    trichter: Vec<Gd<MeshInstance3D>>,
    leer: Vec<Gd<MeshInstance3D>>,
    schaum: Vec<Gd<MeshInstance3D>>,
    kessel: Vector3,
}
impl Sud {
    fn neu(k: &mut Gd<Node3D>, vorrat: &mut Vorrat, platz: impl Fn(&str) -> Vector3) -> Self {
        let glut = platz("feuer");
        let mut feuer = Herd::neu(k, vorrat, glut, Vector3::new(0.45, 1.2, 0.9), glut + Vector3::new(0., 0.25, 0.45), 3.);
        feuer.hell = 1.1;
        let maische = stelle(k, "maische", Transform3D::IDENTITY);
        let mut fass = |i: usize| {
            let t = Transform3D::new(Basis::from_axis_angle(Vector3::UP, FRAC_PI_2), Vector3::new(FASSPLATZ.1[0], 0., FASSPLATZ.1[1])) * in_reihe(Ware::Bier, i);
            (stelle(k, "fass", t), stelle(k, "trichter", Transform3D::new(Basis::IDENTITY, t.origin + Vector3::UP * 0.44)))
        };
        let (faesser, trichter) = (0..2).map(&mut fass).unzip();
        let leer = (0..4)
            .map(|i| {
                let [x, z] = LEERFASS.1;
                let (q, r) = ([-0.2, 0.2][i % 2], (i / 2) as f32);
                stelle(k, "fass", Transform3D::new(Basis::from_axis_angle(Vector3::UP, 1.3 * i as f32), Vector3::new(x + 0.03 * r, 0.012 + 0.45 * r, z + q)))
            })
            .collect();
        let stoffe = Stoffe::gemerkt();
        let mut halb = |n: &Vec<zimmerei::Netz>| {
            let mut m = MeshInstance3D::new_alloc();
            m.set_mesh(&netz(n, &stoffe));
            m.set_instance_shader_parameter("fortschritt", &1f32.to_variant());
            m.set_cast_shadows_setting(Wurf::OFF);
            m.set_visible(false);
            sicht(&m, 0., 30.);
            k.add_child(&m);
            m
        };
        let schaum = zimmerei::schaum().iter().map(&mut halb).collect();
        Self { feuer, maische, bottich: platz("bottich"), spiegel: 0.28, faesser, trichter, leer, schaum, kessel: platz("kessel") }
    }
    fn zeige(&mut self, welt: &Welt, b: &Bau, s: Option<&Schritt>, abend: f32, zeit: f32, dt: f32) {
        let (mut stehen, mut soll, mut dreht) = (0, 0.28, 0.);
        let geholt;
        if let Some(s) = s {
            // Two empty ones are carried over first, one after the other.
            let kommt = noch(s.wer, Haltung::Ablegen);
            stehen = 2 - kommt.min(2);
            geholt = stehen + usize::from(s.was == Haltung::Ablegen || kommt > 0 && s.was == Haltung::Heben && s.jetzt && s.wer.seit > 0.4);
            match s.was {
                Haltung::Einmaischen => soll = 0.34 + 0.16 * anteil(s),
                Haltung::Kneten => (soll, dreht) = (0.5, if s.jetzt { 0.55 } else { 0. }),
                Haltung::Abfuellen => soll = 0.5 - 0.22 * anteil(s),
                _ => {}
            }
        } else {
            // Until the last full one has gone the place of the empty ones stays as it was.
            let da = welt.dinge.iter().any(|d| d.ware == Ware::Bier && d.menge > 0 && regeln::abstand(d.ort, b.welt(FASSPLATZ.1)) < 0.1);
            geholt = if da { 2 } else { 0 };
        }
        self.spiegel += (soll - self.spiegel).clamp(-0.08 * dt, 0.08 * dt);
        let k = 0.95 + 0.06 * self.spiegel;
        let w = self.maische.get_rotation().y + dreht * dt;
        self.maische.set_transform(Transform3D::new(Basis::from_axis_angle(Vector3::UP, w) * Basis::from_scale(Vector3::new(k, 1., k)), self.bottich + Vector3::UP * self.spiegel));
        for (i, (f, t)) in self.faesser.iter_mut().zip(&mut self.trichter).enumerate() {
            zeig(f, i < stehen);
            zeig(t, i < stehen && s.is_some_and(|s| s.was == Haltung::Abfuellen));
        }
        let n = self.leer.len();
        for (i, f) in self.leer.iter_mut().enumerate() {
            zeig(f, i < n - geholt.min(n));
        }
        let soll = if s.is_some() { 1. } else { 0.8 * (1. - (b.ruhe - 20.) / 240.).clamp(0., 1.) };
        self.feuer.zeige(soll, s.is_some() as u8 as f32, abend, zeit, dt);
        // One half of the froth heaves while the other sinks. The bricks keep the wort simmering until the embers grey over.
        let kocht = ((self.feuer.glut - 0.4) / 0.4).clamp(0., 1.);
        for (i, m) in self.schaum.iter_mut().enumerate() {
            zeig(m, kocht > 0.03);
            if kocht > 0.03 {
                let r = [1., -1.][i];
                let hebt = 0.5 + 0.3 * r * (zeit * 2.3).sin() + 0.2 * (zeit * 5.1 + r).sin();
                let form = Basis::from_axis_angle(Vector3::UP, r * zeit * 0.13) * Basis::from_scale(Vector3::new(1., 0.55 + 0.9 * hebt, 1.));
                m.set_transform(Transform3D::new(form, self.kessel + Vector3::UP * (0.004 + 0.02 * hebt - 0.06 * (1. - kocht))));
            }
        }
    }
}
/// The sack under the slide, open as long as it fills.
struct Sack(Gd<MeshInstance3D>, Vector3);
impl Sack {
    fn zeige(&mut self, s: Option<&Schritt>) {
        let fuellt = s.filter(|s| s.was == Haltung::Abfuellen && s.jetzt);
        zeig(&mut self.0, fuellt.is_some());
        if let Some(s) = fuellt {
            let u = anteil(s);
            // At the end the mouth is tied.
            let zu = weich((u - 0.93) / 0.07);
            let hoch = 1.3 - 0.3 * zu + 0.03 * (TAU * u * 4.).sin() * (1. - zu);
            let voll = 0.72 + 0.28 * weich(u / 0.9);
            self.0.set_transform(Transform3D::new(Basis::from_scale(Vector3::new(voll, hoch, voll)), self.1));
        }
    }
}
/// Under the pick a block works loose from the face and falls before the feet. At the heap it is the basket out of the gallery that stands beside.
struct Bruch(Vec<Gd<MeshInstance3D>>, bool);
impl Bruch {
    fn zeige(&mut self, b: &Bau, alle: &[Schritt]) {
        for (i, m) in self.0.iter_mut().enumerate() {
            let (steht, ziel) = if self.1 { HALDE[i] } else { BRUCHPLATZ[i] };
            let s = alle.iter().find(|s| s.was == Haltung::Brechen && (s.jetzt || self.1) && regeln::abstand(s.wer.ort, b.welt(steht)) < 0.4);
            zeig(m, s.is_some());
            let Some(s) = s else { continue };
            if self.1 {
                let [x, z] = regeln::werk::neben_der_halde(steht);
                m.set_position(Vector3::new(x, 0.02, z));
                continue;
            }
            let v = crate::formen::richtung(Vector3::new(ziel[0] - steht[0], 0., ziel[1] - steht[1]), Vector3::BACK);
            let fuss = Vector3::new(steht[0], 0.02, steht[1]);
            let Some(Tun::Tu(_, d, _)) = s.wer.plan().front() else { continue };
            let rest = d - s.wer.seit;
            let los = weich(s.wer.seit / (d - 0.7));
            let faellt = 1. - (rest / 0.42).clamp(0., 1.);
            let quer = Basis::from_axis_angle(Vector3::UP, v.x.atan2(v.z));
            let auf = 0.34 * (1. - faellt * faellt);
            let kipp = quer * Basis::from_axis_angle(Vector3::RIGHT, 0.16 * los * (1. - faellt) + 0.5 * (std::f32::consts::PI * faellt).sin());
            m.set_transform(Transform3D::new(kipp, fuss + v * (1.42 - 0.3 * los - 0.57 * weich(faellt)) + Vector3::UP * auf));
        }
    }
}
/// The salter's table: a basket of raw fish at its end, each one salted under the hands and thrown over the bowl into the tub.
/// Beside the tub the small casks, filled out of it at last.
struct Salztisch {
    korb: Gd<MeshInstance3D>,
    fische: Vec<Gd<MeshInstance3D>>,
    /// Staves, what lies in them, and the salt on their ground.
    faesser: Vec<[Gd<MeshInstance3D>; 3]>,
    lake: Vector3,
    /// How many fish the batch has.
    zahl: usize,
}
/// Two rounds of `salzen` for a fish. In the second the hand goes back to the bowl at this moment, and the fish flies.
const FISCHZEIT: f32 = 5.4;
const WURF: f32 = 4.55;
const FLUG: f32 = 0.55;
/// Whether one lands in the tub within these seconds.
pub fn platscht(m: &Mensch, dt: f32) -> bool {
    let t = m.seit - WURF - FLUG;
    m.haltung == Haltung::Kneten && t >= 0. && t % FISCHZEIT < dt
}
/// When the ladle is emptied into the casks, and into which one. The clip knows two places, the third cask gets the last of it.
const KELLE: (f32, f32) = (1.72, 2.5);
const SCHUETTET: [usize; 6] = [1, 0, 1, 0, 2, 2];
/// Where the basket stands on the table, and where the clip has its fish.
const KORB: Vector3 = Vector3::new(0.12, 0.815, 1.12);
const UNTER_DER_HAND: Vector3 = Vector3::new(-0.4, 0.83, 1.085);
/// The grips of these shapes lie beside their middle.
const FISCHMITTE: Vector3 = Vector3::new(0.09, 0., 0.);
const KORBMITTE: Vector3 = Vector3::new(0.18, -0.115, 0.);

impl Salztisch {
    fn neu(k: &mut Gd<Node3D>, lake: Vector3) -> Self {
        let mut faesser = vec![];
        let teile = geraet("salzfisch").and_then(|m| Some([halb(&m, false)?, halb(&m, true)?]));
        for _ in 0..3 {
            let mut neu = |was: &str| stelle(k, was, Transform3D::IDENTITY);
            let mut f = [neu("salzfisch"), neu("salzfisch"), neu("schneeball")];
            if let Some(t) = &teile {
                f.iter_mut().zip(t).for_each(|(n, m)| n.set_mesh(m));
            }
            faesser.push(f);
        }
        let mut neu = |was: &str| stelle(k, was, Transform3D::IDENTITY);
        let mut korb = neu("korb");
        korb.set_position(KORB - KORBMITTE);
        let mut fische: Vec<_> = (0..7).map(|_| neu("fisch")).collect();
        for m in fische.iter_mut().chain(faesser.iter_mut().flatten()).chain([&mut korb]) {
            m.set_instance_shader_parameter("trocken", &1f32.to_variant());
        }
        Self { korb, fische, faesser, lake, zahl: 6 }
    }
    fn zeige(&mut self, welt: &Welt, b: &Bau, s: Option<&Schritt>) {
        let salzt = s.filter(|s| s.was == Haltung::Kneten);
        let fuellt = s.filter(|s| s.was == Haltung::Abfuellen);
        zeig(&mut self.korb, salzt.or(fuellt).is_some());
        if let Some(d) =
            salzt.and_then(|s| s.wer.plan().iter().find_map(|t| if let Tun::Tu(Haltung::Kneten, d, Wirkung::Werkt(_) | Wirkung::Rezept(_)) = t { Some(*d) } else { None }))
        {
            self.zahl = (((d - 0.4) / FISCHZEIT) as usize).clamp(1, self.fische.len());
        }
        let t = salzt.filter(|s| s.jetzt).map(|s| s.t);
        let kellen = fuellt.filter(|s| s.jetzt).map_or(0., |s| (s.t - KELLE.0) / KELLE.1 + 1.).max(0.);
        for (i, f) in self.fische.iter_mut().enumerate() {
            let (j, w) = (i as f32, i as f32 * 2.4);
            // The last one in the basket is the first in the hand.
            let hoch = (self.zahl - 1).saturating_sub(i) as f32;
            let im_korb = lage(KORB + Vector3::new(0.03 * (w * 1.7).sin(), 0.09 + 0.034 * hoch, 0.05 * w.cos()), 0.5 * w.sin() + std::f32::consts::PI * (i % 2) as f32, 0.);
            let hier = lage(UNTER_DER_HAND, 0.12, 0.);
            let ziel = self.lake + Vector3::new(0.17 * w.sin(), 0.05 + 0.015 * j, 0.17 * w.cos());
            let da = t.map_or(-1., |t| t - (j * FISCHZEIT - FISCHZEIT + WURF).max(0.));
            let wirft = t.map_or(-1., |t| t - j * FISCHZEIT - WURF);
            let t = if i >= self.zahl {
                None
            } else if fuellt.is_some() {
                (i >= kellen as usize).then(|| lage(ziel, w, 1.3))
            } else if salzt.is_none() {
                None
            } else if da < 0. {
                Some(im_korb)
            } else if da < 0.45 {
                let u = weich(da / 0.45);
                Some(Transform3D::new(im_korb.basis.slerp(&hier.basis, u), im_korb.origin.lerp(hier.origin, u) + Vector3::UP * 0.5 * u * (1. - u)))
            } else if wirft < 0. {
                // The clip has it.
                None
            } else {
                let u = (wirft / FLUG).min(1.);
                Some(Transform3D::new(lage(ziel, 0.12 + (w - 0.12) * u, 1.3 * u - TAU * (1. - u) * u * 0.5).basis, UNTER_DER_HAND.lerp(ziel, u) + Vector3::UP * 1.9 * u * (1. - u)))
            };
            zeig(f, t.is_some());
            if let Some(t) = t {
                f.set_transform(t);
            }
        }
        // The full ones stand on the same spot as goods until the last has gone.
        let voll = welt.dinge.iter().any(|d| d.ware == Ware::Salzfisch && d.menge > 0 && regeln::abstand(d.ort, b.welt(FAESSCHEN)) < 0.1);
        let steht = s.is_some() && !voll;
        let platz = Transform3D::new(Basis::from_axis_angle(Vector3::UP, std::f32::consts::PI), Vector3::new(FAESSCHEN[0], 0., FAESSCHEN[1]));
        for (i, [holz, fisch, salz]) in self.faesser.iter_mut().enumerate() {
            let ort = platz * in_reihe(Ware::Salzfisch, i);
            // Seconds since each of the two ladles for this one, never both at once.
            let mut seit = SCHUETTET.iter().enumerate().filter(|x| *x.1 == i).map(|x| (kellen - 1. - x.0 as f32) * KELLE.1);
            let (erste, zweite) = (seit.next().unwrap_or(-1.), seit.next().unwrap_or(-1.));
            let tief = if erste < 0.25 { 0.2 - 0.3 * (erste / 0.25).powi(2) } else { 0.1 * weich(zweite / 0.4) - 0.1 };
            zeig(holz, steht);
            zeig(salz, steht);
            zeig(fisch, steht && erste > 0.);
            holz.set_transform(ort);
            fisch.set_transform(ort.translated_local(Vector3::UP * tief));
            salz.set_transform(ort * Transform3D::new(Basis::from_scale(Vector3::new(1.35, 0.25, 1.35)), Vector3::UP * 0.17));
        }
    }
}
/// A fish by its middle, turned and laid over.
fn lage(mitte: Vector3, dreh: f32, kipp: f32) -> Transform3D {
    let b = Basis::from_axis_angle(Vector3::UP, dreh) * Basis::from_axis_angle(Vector3::RIGHT, kipp);
    Transform3D::new(b, mitte - b * FISCHMITTE)
}
/// A small cask in two: its staves, or the salt and the fish in it.
fn halb(m: &Gd<Mesh>, inhalt: bool) -> Option<Gd<ArrayMesh>> {
    let mut felder = m.surface_get_arrays(0);
    let ecken = felder.at(mesh::ArrayType::VERTEX.ord() as usize).try_to::<PackedVector3Array>().ok()?;
    let folge = felder.at(mesh::ArrayType::INDEX.ord() as usize).try_to::<PackedInt32Array>().ok()?;
    // The fish look out over the rim, their fins further than the staves are wide.
    let innen = |d: &[i32]| d.iter().map(|&i| ecken[i as usize]).any(|e| e.y > 0.331 || Vector2::new(e.x, e.z).length() < 0.137);
    let nur: PackedInt32Array = folge.as_slice().chunks(3).filter(|d| innen(d) == inhalt).flatten().copied().collect();
    felder.set(mesh::ArrayType::INDEX.ord() as usize, &nur.to_variant());
    let mut neu = ArrayMesh::new_gd();
    neu.add_surface_from_arrays(mesh::PrimitiveType::TRIANGLES, &felder);
    neu.surface_set_material(0, m.surface_get_material(0).as_ref());
    Some(neu)
}

/// The threshing floor: sheaves along the rail, opened ones in the middle, then loose straw, then grain.
struct Drusch {
    garben: Vec<Gd<MeshInstance3D>>,
    lose: Vec<Gd<MeshInstance3D>>,
    stroh: Gd<MeshInstance3D>,
    korn: Gd<MeshInstance3D>,
    flegel: Vec<Gd<MeshInstance3D>>,
    /// Where the floor is, looked up again now and then: it goes when something is built there.
    ort: Option<regeln::hof::Stueck>,
    schaut: f32,
}
impl Drusch {
    fn zeige(&mut self, welt: &Welt, b: &Bau, lage: &Transform3D, dt: f32) {
        self.schaut -= dt;
        if self.schaut <= 0. {
            self.schaut = 1.5;
            self.ort = welt.tenne(b);
        }
        let t = b.tenne.as_ref().filter(|_| self.ort.is_some());
        let stand = t.map_or(Lage::Leer, |t| t.lage);
        let zurueck = lage.affine_inverse();
        let ort = self.ort;
        let hin = |[x, z]: [f32; 2], hoch: f32, w: f32| {
            let Some(s) = ort else { return Transform3D::IDENTITY };
            let o = s.welt([x, z]);
            zurueck * Transform3D::new(Basis::from_axis_angle(Vector3::UP, s.dreh + w), Vector3::new(o[0], welt.land.y(o) + hoch, o[1]))
        };
        let greift = |g: Griff| {
            welt.leute.iter().any(|m| {
                m.haltung == Haltung::Heben && crate::festplatz::in_der_hand(m) && matches!(m.plan().front(), Some(Tun::Tu(_, _, Wirkung::Hofwerk(i, x))) if *i == b.id && *x == g)
            })
        };
        let da = t.map_or(0, |t| t.garben).saturating_sub(greift(Griff::Nimm) as u8);
        for (i, m) in self.garben.iter_mut().enumerate() {
            zeig(m, i < da as usize);
            if i < da as usize {
                let (o, schief) = regeln::tenne::garbe(i as u8);
                let mut x = hin(o, 0.03, 2.4 * i as f32);
                x.basis = x.basis * Basis::from_axis_angle(Vector3::RIGHT, 0.12 * schief) * Basis::from_scale(Vector3::new(1.3, 1.55, 1.3));
                m.set_transform(x);
            }
        }
        // While the flails go the ears are beaten flat, bit by bit.
        let drischt =
            welt.leute.iter().find(|m| m.haltung == Haltung::Dreschen && matches!(m.plan().front(), Some(Tun::Tu(_, _, Wirkung::Hofwerk(i, Griff::Drisch))) if *i == b.id));
        let u = match drischt.and_then(|m| m.plan().front().map(|t| (m, t))) {
            Some((m, Tun::Tu(_, d, _))) => (m.seit / d.max(0.1)).clamp(0., 1.),
            _ => 0.,
        };
        let [x, z] = MITTE;
        for (i, m) in self.lose.iter_mut().enumerate() {
            zeig(m, stand == Lage::Zwei && u < 0.6 || stand == Lage::Eine && i == 0);
            let mut t = hin([x + 0.05 - 0.1 * i as f32, z + 0.36 - 0.72 * i as f32], 0.03, std::f32::consts::PI * i as f32);
            t.basis = t.basis * Basis::from_scale(Vector3::new(1., 1. - 0.7 * u, 1. + 0.25 * u));
            m.set_transform(t);
        }
        zeig(&mut self.stroh, stand == Lage::Stroh && !greift(Griff::Stroh) || stand == Lage::Zwei && u > 0.15);
        let breit = if stand == Lage::Stroh { 1. } else { 0.7 + 0.3 * weich(u) };
        let mut t = hin(MITTE, 0.028, 0.1);
        t.basis = t.basis * Basis::from_scale(Vector3::new(breit, if stand == Lage::Stroh { 1.25 } else { 0.4 + 0.6 * u }, breit));
        self.stroh.set_transform(t);
        // Swept together it gets narrower and higher.
        let fegt = welt.leute.iter().find(|m| m.haltung == Haltung::Fegen && m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Hofwerk(i, Griff::Korn)) if *i == b.id)));
        let v = fegt.map_or(if stand == Lage::Korn { 0. } else { 0.1 }, |m| weich(m.seit / 7.));
        let nimmt = welt.leute.iter().any(|m| m.haltung == Haltung::Heben && matches!(m.plan().front(), Some(Tun::Tu(_, _, Wirkung::Hofwerk(i, Griff::Korn))) if *i == b.id));
        zeig(&mut self.korn, (stand == Lage::Korn || stand == Lage::Stroh && greift(Griff::Stroh)) && !greift(Griff::Korn));
        let v = if nimmt { 1. } else { v };
        let mut t = hin(MITTE, 0.032, 0.);
        t.basis = t.basis * Basis::from_scale(Vector3::new(2.3 - 1.2 * v, 0.22 + 0.9 * v, 1.9 - 0.8 * v));
        self.korn.set_transform(t);
        // The flails lean on the rail until somebody takes them.
        let genommen = welt.leute.iter().filter(|m| m.haltung == Haltung::Dreschen && ort.is_some_and(|s| regeln::abstand(m.ort, s.ort) < 3.)).count();
        for (i, m) in self.flegel.iter_mut().enumerate() {
            zeig(m, ort.is_some() && i >= genommen);
            let mut t = hin([2.02 - 0.16 * i as f32, -1.62], 0.3, 0.);
            t.basis = t.basis * Basis::from_axis_angle(Vector3::BACK, 0.1 * i as f32 - 0.08) * Basis::from_axis_angle(Vector3::RIGHT, -0.24);
            m.set_transform(t);
        }
    }
}
/// The cloth on the loom: what is done, the band being woven, and the beam with the rest around it.
struct Webstuhl {
    tuch: Gd<MeshInstance3D>,
    bahn: Gd<MeshInstance3D>,
    rolle: Gd<MeshInstance3D>,
    rest: Gd<MeshInstance3D>,
    stab: Gd<MeshInstance3D>,
    /// Which shed is open, from 0 to 1.
    fach: f32,
    /// Number of the rug and of its bands so far, as the meshes show them.
    stand: Option<(u32, usize)>,
    /// How far the last band still has to go up, 1 to 0.
    zieht: f32,
}
impl Webstuhl {
    fn neu(k: &mut Gd<Node3D>) -> Self {
        let mut je = || {
            let m = MeshInstance3D::new_alloc();
            k.add_child(&m);
            m
        };
        Self { tuch: je(), bahn: je(), rolle: je(), rest: je(), stab: je(), fach: 0., stand: None, zieht: 0. }
    }
    /// `webt`: seconds into the grip `weben` of whoever stands before it.
    fn zeige(&mut self, b: &Bau, webt: Option<f32>, stoffe: &Stoffe, dt: f32) {
        let da = b.stube.as_ref().map_or(0., |s| s.bahnen as f32 + s.angefangen);
        let u = (da / regeln::stube::TEPPICH as f32).min(1.);
        let fertig = (u * zimmerei::BAHNEN as f32) as usize;
        let neu = (b.teppich(), fertig);
        if self.stand != Some(neu) {
            // One band more is pulled up. Anything else is another rug, or somebody has just come this way.
            self.zieht = f32::from(fertig > 0 && self.stand == Some((neu.0, fertig.wrapping_sub(1))));
            let nr = neu.0 as usize;
            self.tuch.set_mesh(&netz(&zimmerei::webstueck(nr, fertig).nah, stoffe));
            self.bahn.set_mesh(&netz(&zimmerei::webbahn(nr, fertig as i32).nah, stoffe));
            self.rest.set_mesh(&netz(&zimmerei::webbahn(nr, fertig as i32 - zimmerei::SICHTBAR as i32 - 1).nah, stoffe));
            self.rolle.set_mesh(&netz(&zimmerei::webrolle(nr, fertig).nah, stoffe));
            if self.stand.is_none() {
                self.stab.set_mesh(&netz(&zimmerei::litzenstab().nah, stoffe));
            }
            self.stand = Some(neu);
        }
        self.zieht = (self.zieht - dt / 0.8).max(0.);
        let [x, z] = regeln::stube::WEBSTUHL;
        let dreh = Basis::from_axis_angle(Vector3::UP, regeln::stube::WEBBLICK);
        let hin = |form: Basis, y: f32, vor: f32| Transform3D::new(dreh * form, Vector3::new(x, y, z) + dreh * Vector3::new(0., 0., vor));
        let dick = 0.95 + 0.75 * u;
        let zug = weich(self.zieht);
        // Six bands go once round the beam, and what has just gone up still lies on its front.
        self.rolle.set_transform(hin(Basis::from_axis_angle(Vector3::RIGHT, zug * TAU / 6.) * Basis::from_scale(Vector3::new(1., dick, dick)), 1.86, 0.));
        let oben = 1.87 - zug * zimmerei::BAND;
        self.tuch.set_transform(hin(Basis::IDENTITY, oben, 0.055 * dick));
        // The band on its way up to the beam, or a gap opens under the roll.
        zeig(&mut self.rest, zug > 0.);
        self.rest.set_transform(hin(Basis::from_scale(Vector3::new(1., zug.max(0.01), 1.)), 1.87, 0.055 * dick));
        // Between two throws the weaver changes the shed: the rod comes forward into its forks, or goes back to the warp.
        if let Some(t) = webt {
            let soll = weich((t - 2.05) / 0.4) - weich((t - 4.15) / 0.25);
            self.fach += (soll - self.fach).clamp(-dt * 5., dt * 5.);
        }
        self.stab.set_transform(hin(Basis::IDENTITY, 0.97, 0.034 + 0.06 * self.fach));
        // The band in work grows with every throw of the shuttle, at the height of the hands.
        let halb = (u * zimmerei::BAHNEN as f32).fract();
        zeig(&mut self.bahn, halb > 0.05 && self.zieht == 0.);
        self.bahn.set_transform(hin(Basis::from_scale(Vector3::new(1., halb.max(0.05), 1.)), oben - zimmerei::BAND * zimmerei::SICHTBAR as f32, 0.055 * dick));
    }
}
enum Stueck {
    Webstuhl(Webstuhl),
    Backstube(Backwerk),
    Schmiede(Esse),
    Braukeller(Sud),
    Muehle(Sack),
    Bruch(Bruch),
    Salzerei(Salztisch),
    Tenne(Drusch),
    /// The trunk on the trestle and the cut in it.
    Saege(Gd<MeshInstance3D>, Gd<MeshInstance3D>),
}
struct Stand {
    knoten: Gd<Node3D>,
    lage: Transform3D,
    stueck: Stueck,
}
pub struct Gewerke {
    wurzel: Gd<Node3D>,
    vorrat: Vorrat,
    alle: HashMap<u32, Stand>,
    zeit: f32,
}
impl Gewerke {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Gewerke");
        eltern.add_child(&wurzel);
        Self { wurzel, vorrat: Vorrat::neu(), alle: HashMap::new(), zeit: 0. }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn zeige(&mut self, welt: &Welt, haeuser: &Haeuser, leute: &mut Leute, auge: Vector3, abend: f32, tempo: f32, dt: f32) {
        self.zeit = (self.zeit + dt * tempo) % 3600.;
        let steht = |id: &u32| {
            welt.bau(*id)
                .filter(|b| {
                    b.fertig()
                        && matches!(
                            b.art,
                            Art::Backstube
                                | Art::Schmiede
                                | Art::Braukeller
                                | Art::Muehle
                                | Art::Steinbruch
                                | Art::Stollen
                                | Art::Salzerei
                                | Art::Saege
                                | Art::Bauernhof
                                | Art::Handwerkerhaus
                        )
                })
                .and_then(|_| haeuser.alle.get(id))
                .filter(|h| h.lage.origin.distance_squared_to(auge) < WEIT * WEIT)
        };
        self.alle.retain(|id, s| {
            let da = steht(id).is_some_and(|h| h.lage == s.lage);
            if !da {
                s.knoten.queue_free();
            }
            da
        });
        for b in &welt.bauten {
            let Some(h) = steht(&b.id) else { continue };
            if !self.alle.contains_key(&b.id) {
                let mut knoten = Node3D::new_alloc();
                knoten.set_transform(h.lage);
                self.wurzel.add_child(&knoten);
                let platz = |name: &str| h.plan.bau.plaetze.iter().find(|p| p.name == name).map_or(Vector3::ZERO, |p| Vector3::from_array(p.ort));
                let k = &mut knoten;
                let mut je = |n: usize, was: &str| (0..n).map(|_| stelle(k, was, Transform3D::IDENTITY)).collect::<Vec<_>>();
                let stueck = match b.art {
                    Art::Schmiede => Stueck::Schmiede(Esse::neu(k, &mut self.vorrat, platz)),
                    Art::Braukeller => Stueck::Braukeller(Sud::neu(k, &mut self.vorrat, platz)),
                    Art::Muehle => Stueck::Muehle(Sack(je(1, "mehl").remove(0), platz("sack"))),
                    Art::Steinbruch => Stueck::Bruch(Bruch(je(2, "stein"), false)),
                    Art::Stollen => Stueck::Bruch(Bruch(je(2, "erzkorb"), true)),
                    Art::Saege => {
                        let mut neu = |was: &str, x: f32| stelle(k, was, Transform3D::new(Basis::IDENTITY, platz("bock") + Vector3::RIGHT * x));
                        Stueck::Saege(neu("saegestamm", 0.), neu("saegefuge", -SAEGESTAMM))
                    }
                    Art::Salzerei => Stueck::Salzerei(Salztisch::neu(k, platz("lake"))),
                    Art::Handwerkerhaus => Stueck::Webstuhl(Webstuhl::neu(k)),
                    Art::Bauernhof => Stueck::Tenne(Drusch {
                        garben: je(regeln::tenne::STOCK as usize, "korn"),
                        lose: je(2, "garben_lose"),
                        stroh: je(1, "strohlage").remove(0),
                        korn: je(1, "kornhaufen").remove(0),
                        flegel: je(2, "flegel"),
                        ort: None,
                        schaut: 0.,
                    }),
                    _ => Stueck::Backstube(Backwerk::neu(k, &mut self.vorrat, platz)),
                };
                self.alle.insert(b.id, Stand { knoten, lage: h.lage, stueck });
            }
            let alle = schritte(welt, leute, b);
            let (s, dt) = (alle.first(), dt * tempo);
            match &mut self.alle.get_mut(&b.id).unwrap().stueck {
                Stueck::Backstube(x) => x.zeige(b, s, abend, self.zeit, dt),
                Stueck::Schmiede(x) => x.zeige(b, s, abend, self.zeit, dt),
                Stueck::Braukeller(x) => x.zeige(welt, b, s, abend, self.zeit, dt),
                Stueck::Muehle(x) => x.zeige(s),
                Stueck::Bruch(x) => x.zeige(b, &alle),
                // Until it lies there it is still on the way down from the shoulder.
                Stueck::Saege(stamm, fuge) => {
                    // In his first steps away from it the trunk is still on its way down from the shoulder.
                    let liegt =
                        |s: &&Schritt| s.was == Haltung::Saegen && s.wer.haltung != Haltung::Ablegen && (!matches!(s.wer.plan().front(), Some(Tun::Gang(_))) || s.wer.seit > 0.28);
                    zeig(stamm, s.filter(liegt).is_some());
                    let schnitt = s.filter(|s| s.jetzt).and_then(|s| saegt(s.wer));
                    zeig(fuge, schnitt.is_some());
                    if let Some((u, zug)) = schnitt {
                        // As far as the teeth are, seven centimetres beside the middle of whoever leads them.
                        let mann = SCHNITT[0] + (SCHNITT[1] - SCHNITT[0]) * if zug > 0. { u } else { 1. };
                        fuge.set_scale(Vector3::new(mann + 0.07 + SAEGESTAMM - BOCK[0], 1., 1.));
                    }
                }
                Stueck::Salzerei(x) => x.zeige(welt, b, s),
                Stueck::Webstuhl(x) => {
                    let steht = b.welt(regeln::stube::WEBER);
                    let wer = welt.leute.iter().find(|m| m.haltung == Haltung::Weben && regeln::abstand(m.ort, steht) < 0.6);
                    x.zeige(b, wer.and_then(|m| leute.zeit(m.id)), &haeuser.stoffe, dt);
                }
                Stueck::Tenne(x) => x.zeige(welt, b, &h.lage, dt),
            }
        }
    }
}
