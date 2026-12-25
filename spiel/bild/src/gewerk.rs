//! What lies about at a workplace while somebody works there: dough, embers, loaves. It follows the hands and the plan of the worker, never a clock of its own.
use crate::aufbau::{flammen, flammenstoff};
use crate::geraetschaft::stelle;
use crate::haeuser::{Haeuser, in_reihe};
use crate::leute::{FORMEN, LAIBE, Leute, UEBER, formt};
use godot::classes::*;
use godot::prelude::*;
use regeln::leute::{Tun, Wirkung};
use regeln::{Art, Bau, Haltung, Mensch, Ware, Welt};
use std::collections::HashMap;

/// Further away nobody sees a loaf.
const WEIT: f32 = 70.;

/// The step of the work that comes next or is being done, and how far the hands are in it.
struct Schritt<'a> {
    wer: &'a Mensch,
    was: Haltung,
    jetzt: bool,
    t: f32,
}
fn schritt<'a>(welt: &'a Welt, leute: &Leute, b: &Bau) -> Option<Schritt<'a>> {
    welt.leute.iter().filter(|m| m.arbeit == Some(b.id)).find_map(|m| {
        let i = m.plan.iter().position(|t| matches!(t, Tun::Tu(_, _, Wirkung::Werkt(x) | Wirkung::Rezept(x)) if *x == b.id))?;
        let Tun::Tu(was, ..) = m.plan[i] else { return None };
        let jetzt = i == 0 && m.haltung == was;
        Some(Schritt { wer: m, was, jetzt, t: if jetzt { leute.zeit(m.id).unwrap_or(m.seit) } else { 0. } })
    })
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

/// Embers with flames and a light over them, which grow and die down slowly.
struct Feuer {
    bett: Gd<MeshInstance3D>,
    lohe: Gd<GpuParticles3D>,
    licht: Gd<OmniLight3D>,
    glut: f32,
    hell: f32,
}
impl Feuer {
    fn neu(k: &mut Gd<Node3D>, stoffe: &Stoffe, ort: Vector3, mass: Vector3, licht: Vector3, reichweite: f32) -> Self {
        let mut bett = stelle(k, "brotglut", Transform3D::new(Basis::from_scale(mass), ort));
        bett.set_material_override(&stoffe.glut);
        bett.set_cast_shadows_setting(geometry_instance_3d::ShadowCastingSetting::OFF);
        let mut lohe = flammen(&stoffe.flamme, k, 0.);
        lohe.set_transform(Transform3D::new(Basis::from_scale(Vector3::splat(0.55)), ort + Vector3::UP * 0.06));
        lohe.set_amount(14);
        Self { bett, lohe, licht: crate::formen::lampe(k, licht, reichweite, true), glut: 0., hell: 1. }
    }
    fn zeige(&mut self, soll: f32, brennt: bool, abend: f32, zeit: f32, dt: f32) {
        self.glut += (soll - self.glut) * (1. - (-0.7 * dt).exp());
        self.bett.set_instance_shader_parameter("glut", &self.glut.to_variant());
        if self.lohe.is_emitting() != brennt {
            self.lohe.set_emitting(brennt);
        }
        let an = self.glut > 0.04;
        if self.licht.is_visible() != an {
            self.licht.set_visible(an);
        }
        if an {
            let flackern = 0.86 + 0.09 * (zeit * 9.1).sin() * (zeit * 5.3).sin() + 0.05 * (zeit * 23.).sin();
            self.licht.set_param(light_3d::Param::ENERGY, self.glut * self.hell * flackern * (0.9 + 0.9 * abend));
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
    feuer: Feuer,
}
/// Contact of the table: its top, and where in front of the baker the dough lies.
const TISCH: f32 = 0.935;
const LAIB: f32 = 0.15;
/// As in bewegung/arbeit.py: the lump, the place of the finished loaf, when it is pushed there and for how long.
const SCHIEBEN: [f32; 4] = [-0.3, 0.42, 0.62, 0.18];

impl Backwerk {
    fn neu(k: &mut Gd<Node3D>, stoffe: &Stoffe, platz: impl Fn(&str) -> Vector3) -> Self {
        let mut viele = |n: usize, was: &str| (0..n).map(|_| stelle(k, was, Transform3D::IDENTITY)).collect::<Vec<_>>();
        let (tisch, ofen, koerbe, fallen) = (viele(LAIBE, "laib_roh"), viele(LAIBE, "laib_roh"), viele(4, "korb"), viele(LAIBE, "laib_roh"));
        let teig = stelle(k, "teig", Transform3D::IDENTITY);
        let glut = platz("ofen");
        let mut feuer = Feuer::neu(k, stoffe, glut, Vector3::new(1., 1.2, 1.), glut + Vector3::new(0., 0.35, 0.75), 3.4);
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
                Haltung::Stehen => (im_ofen, braun) = (LAIBE, if s.jetzt { (s.wer.seit / 6.).min(1.) } else { 0. }),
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
        let voll = b.lager[Ware::Brot] as usize;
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
                let von = Vector3::new([-0.1, 0., 0.1][j], 0.34, 0.);
                m.set_transform(Transform3D::new(Basis::from_axis_angle(Vector3::UP, 0.9 + 0.8 * j as f32) * Basis::from_scale(Vector3::new(1., 1.28, 1.)), self.korbort + von.lerp(korb, ab)));
                m.set_instance_shader_parameter("gebacken", &1f32.to_variant());
            }
        }
        let backt = s.is_some_and(|s| s.was != Haltung::Kneten || s.jetzt);
        let soll = if backt { 1. } else { 0.9 * (1. - (b.ruhe - 20.) / 240.).clamp(0., 1.) };
        self.feuer.zeige(soll, backt, abend, zeit, dt);
    }
}

struct Stoffe {
    glut: Gd<ShaderMaterial>,
    flamme: Gd<StandardMaterial3D>,
}
enum Stueck {
    Backstube(Backwerk),
}
struct Stand {
    knoten: Gd<Node3D>,
    lage: Transform3D,
    stueck: Stueck,
}
pub struct Gewerke {
    wurzel: Gd<Node3D>,
    stoffe: Stoffe,
    alle: HashMap<u32, Stand>,
    zeit: f32,
}
impl Gewerke {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Gewerke");
        eltern.add_child(&wurzel);
        let mut glut = ShaderMaterial::new_gd();
        glut.set_shader(&load::<Shader>("res://shader/glut.gdshader"));
        let mut flamme = flammenstoff();
        flamme.set_albedo(Color::from_rgb(0.42, 0.36, 0.3));
        Self { wurzel, stoffe: Stoffe { glut, flamme }, alle: HashMap::new(), zeit: 0. }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn zeige(&mut self, welt: &Welt, haeuser: &Haeuser, leute: &mut Leute, auge: Vector3, abend: f32, tempo: f32, dt: f32) {
        self.zeit = (self.zeit + dt * tempo) % 3600.;
        let steht = |id: &u32| welt.bau(*id).filter(|b| b.fertig() && b.art == Art::Backstube).and_then(|_| haeuser.alle.get(id)).filter(|h| h.lage.origin.distance_squared_to(auge) < WEIT * WEIT);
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
                let stueck = Stueck::Backstube(Backwerk::neu(&mut knoten, &self.stoffe, platz));
                self.alle.insert(b.id, Stand { knoten, lage: h.lage, stueck });
            }
            let s = schritt(welt, leute, b);
            match &mut self.alle.get_mut(&b.id).unwrap().stueck {
                Stueck::Backstube(x) => x.zeige(b, s.as_ref(), abend, self.zeit, dt * tempo),
            }
        }
    }
}
