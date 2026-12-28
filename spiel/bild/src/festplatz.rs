//! The feast between the first pole and the last: what lies ready beside it, the tree on its way up, the end of a chain
//! in somebody's hands, and the ladder. How far it all is, the rules say (festbau.rs).
use crate::formen::{Stoffe, lage, netz, sicht};
use crate::haeuser::geraet;
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::*;
use godot::prelude::*;
use regeln::fest::{Aufbau, Festding};
use regeln::festbau::{Festlast, haengt, neigung};
use regeln::festzeit::{Festzeit, festzeit};
use regeln::{Ort, Welt};
use std::collections::HashMap;
use zimmerei::Zier;

/// What it looks like in the hands and on the ground.
pub fn lastbild(welt: &Welt, l: Festlast) -> &'static str {
    match l {
        // Before Christmas nobody has flowers or bread to bring.
        Festlast::Kranz if zeit(welt) == Festzeit::Weihnacht => "tannengirlande",
        Festlast::Korb if zeit(welt) == Festzeit::Weihnacht => "sternkorb",
        // What the harvest feast gives thanks for.
        Festlast::Korb if zeit(welt) == Festzeit::Ernte => "apfelkorb",
        // What the great fire has left.
        Festlast::Korb if zeit(welt) == Festzeit::Johanni => "aschekorb",
        Festlast::Balken => "tragbrett",
        Festlast::Bretter => "tragbretter",
        Festlast::Tuch => "tuchrolle_rot",
        Festlast::Stange => "stamm",
        Festlast::Kranz => "girlande",
        Festlast::Kette => "kettenkorb",
        Festlast::Fass => "fass",
        Festlast::Holz => "brennholz",
        Festlast::Leiter => "leiter",
        Festlast::Garbe => "korn",
        Festlast::Stroh => "strohbund",
        Festlast::Korn => "mehl",
        Festlast::Teppich => "teppich",
        Festlast::Waesche => "korb",
        Festlast::Truhe => "zahltruhe",
        Festlast::Wiege => "wiege",
        // Whose, only the feud knows: see `banner`.
        Festlast::Banner => "herrenbanner0",
        Festlast::Tanne => "tannenbaum",
        Festlast::Korb => "korb",
        Festlast::Mast => "mast",
    }
}
fn zeit(welt: &Welt) -> Festzeit {
    welt.feier.as_ref().and_then(|f| f.zeit).unwrap_or_else(|| festzeit(welt.tag()))
}
/// The feast somebody is working at with a movement that comes from the garden or the well: what he has between his hands instead.
pub fn zur_hand(welt: &Welt, m: &regeln::leute::Mensch) -> Option<&'static str> {
    use regeln::leute::{Haltung, Tun, Wirkung};
    let Some(Tun::Tu(h @ (Haltung::Jaeten | Haltung::Schoepfen), _, Wirkung::Festbau(id, k))) = m.plan.front() else { return None };
    let a = welt.feier.as_ref().filter(|f| f.id == *id)?.dinge.get(*k as usize)?;
    Some(match a.was {
        Festding::Krone if *h == Haltung::Jaeten => "garbe",
        Festding::Gaben => "apfel",
        _ => "",
    })
}
/// The pole somebody has over the shoulder: with the letter, with the colours, or with the colours once they have been taken down.
pub fn banner(welt: &Welt, m: &regeln::leute::Mensch) -> &'static str {
    use regeln::fehde::{Antwort, Stand};
    let Some(f) = welt.fehde() else { return "herrenbanner0" };
    let brief = f.stand == Stand::Brief || f.stand == Stand::Friede && (f.gewonnen || f.antwort == Some(Antwort::Suehne)) && m.rolle == regeln::leute::Rolle::Dorf;
    [["herrenbanner0", "herrenbanner1", "herrenbanner2"], ["fehdebrief0", "fehdebrief1", "fehdebrief2"]][brief as usize][f.herr as usize]
}
/// What comes up from the ground just now. It is only entered once the lift is over.
pub fn gehoben(welt: &Welt, m: &regeln::leute::Mensch) -> Option<Festlast> {
    use regeln::fehde::Akt;
    use regeln::leute::{Haltung, Tun, Wirkung};
    use regeln::stube::Kunst;
    use regeln::tenne::Griff;
    let (Haltung::Heben, Some(Tun::Tu(Haltung::Heben, _, w))) = (m.haltung, m.plan.front()) else { return None };
    Some(match w {
        Wirkung::Festlast(l) => *l,
        Wirkung::Hofwerk(_, Griff::Lies | Griff::Nimm) => Festlast::Garbe,
        Wirkung::Hofwerk(_, Griff::Stroh) => Festlast::Stroh,
        Wirkung::Hofwerk(_, Griff::Korn) => Festlast::Korn,
        Wirkung::Wiege(_) => Festlast::Wiege,
        Wirkung::Zahltruhe(false) | Wirkung::Fehde(Akt::TruheWeg) => Festlast::Truhe,
        Wirkung::Fehde(Akt::PfahlWeg) => Festlast::Banner,
        Wirkung::Stube(_, Kunst::Fertig) => Festlast::Teppich,
        Wirkung::Festleiter(.., false) => Festlast::Leiter,
        Wirkung::Abbauen(id, k) => {
            let f = welt.feier.as_ref().filter(|f| f.id == *id)?;
            let a = f.dinge.get(*k as usize)?;
            f.last(a, a.geholt.checked_sub(1)?)?
        }
        _ => return None,
    })
}
/// The hands have closed around it, so on the ground it is gone.
pub fn in_der_hand(m: &regeln::leute::Mensch) -> bool {
    m.seit > 0.45
}
/// Carried on the shoulder like a log, like boards, or in both arms.
pub fn trageweise(l: Festlast) -> &'static str {
    match l {
        Festlast::Balken | Festlast::Bretter => "bretter",
        Festlast::Tuch | Festlast::Kette | Festlast::Holz | Festlast::Stroh | Festlast::Teppich | Festlast::Waesche | Festlast::Truhe | Festlast::Wiege | Festlast::Korb => "arme",
        _ => "schulter",
    }
}
/// How much of the drawing is there: its parts are numbered in the order in which they are built.
pub fn teil(a: &Aufbau) -> f32 {
    use regeln::festbau::{HUB, LIEGT};
    match a.was {
        // The ribbons only fall once it stands upright.
        Festding::Maibaum if a.stand < 0.985 => (a.stand / LIEGT).min(1.) * 0.74,
        Festding::Kette => (a.stand * 1.5).min(1.),
        // The post only, the crown is a piece of its own. While it goes up somebody has the end of its rope.
        Festding::Krone if a.stand > HUB && a.stand < 0.995 => 0.95,
        Festding::Krone => (a.stand * 3.).min(1.),
        // The fir itself is whole from the start, only stars and candles are added.
        Festding::Tanne => 0.36 + 0.64 * (a.stand / LIEGT).min(1.),
        _ => a.stand,
    }
}
/// Height of the hooks of the chain at its posts, see `zimmerei::fest::kettenseil`.
const SEILHOCH: f32 = 4.06;
pub fn ziere(was: Festding) -> Zier {
    match was {
        Festding::Feuer => Zier::Lagerfeuer,
        Festding::Stamm => Zier::Sitzstamm,
        Festding::Tisch => Zier::Fasstisch,
        Festding::Fahne => Zier::Marktfaehnchen,
        Festding::Maibaum => Zier::Maibaum,
        Festding::Laterne => Zier::Laterne,
        Festding::Buehne => Zier::Buehne,
        Festding::Kette => Zier::Lichterkette,
        Festding::Grossfeuer => Zier::Grossfeuer,
        Festding::Kranzpfahl => Zier::Kranzpfahl,
        Festding::Krone => Zier::Erntekrone,
        Festding::Gaben => Zier::Erntegaben,
        Festding::Tanne => Zier::Festtanne,
        Festding::Bude => Zier::Bude,
    }
}
/// The tree leans, the rope hangs from one post while its other end is still below.
pub fn stellung(was: Zier, a: &Aufbau, t: Transform3D) -> Transform3D {
    match was {
        Zier::Maibaum | Zier::Festtanne => Transform3D::new(t.basis * Basis::from_axis_angle(Vector3::RIGHT, neigung(a.stand)), t.origin),
        Zier::Kettenseil => {
            let s = 3.55 / 7.52 * haengt(a.stand);
            // Sheared, not turned: the lanterns keep hanging straight down.
            let b = Basis::from_cols(Vector3::new(1., -s, 0.), Vector3::UP, Vector3::BACK);
            Transform3D::new(t.basis * b, t.origin - Vector3::UP * 3.758 * s)
        }
        _ => t,
    }
}
/// The wind in it, once it is up: the tree gives way from its foot, the rope swings about the line between its two hooks.
pub fn wiegt(was: Zier, a: &Aufbau, t: Transform3D, [x, z]: [f32; 2], zeit: f32) -> Transform3D {
    let stark = x.hypot(z).min(3.);
    let ph = 40. * crate::lampen::los(a.ort[0], a.ort[1]);
    match was {
        Zier::Festtanne if a.stand > 0.985 => {
            let achse = crate::formen::richtung(Vector3::new(z, 0., -x), Vector3::RIGHT);
            let weit = 0.0035 * stark * stark * (1. + 0.8 * (zeit * 1.7 + ph).sin()) + 0.0022 * stark * (zeit * 3.1 + ph * 1.3).sin();
            Transform3D::new(Basis::from_axis_angle(achse, weit) * t.basis, t.origin)
        }
        Zier::Kettenseil if haengt(a.stand) < 0.01 => {
            // Only what blows across it moves it.
            let quer = (Vector3::new(x, 0., z).dot(t.basis.col_c())).clamp(-3., 3.);
            let weit = 0.012 * (zeit * 1.9 + ph).sin() + 0.055 * quer * (1. + 0.8 * (zeit * 2.3 + ph).sin() + 0.3 * (zeit * 0.7).sin());
            let haken = Vector3::UP * SEILHOCH;
            let b = Basis::from_axis_angle(Vector3::RIGHT, -weit);
            t * Transform3D::new(b, haken - b * haken)
        }
        _ => t,
    }
}
/// How many of the candles on the tree burn: in the evening one after the other is lit, after the feast they are put out, and
/// some do not survive a storm, most of them no rain.
pub fn kerzen_an(stunde: f32, abend: f32, wetter: &landschaft::Wetter) -> f32 {
    let spaet = if stunde < 12. { 0. } else { ((23.4 - stunde) / 0.8).clamp(0., 1.) };
    let [x, z] = wetter.wind;
    let aus = ((x.hypot(z) - 1.4) * 0.6).max(wetter.regen).clamp(0., 0.85);
    abend.min(spaet) * (1. - aus)
}
/// Tells pflanze.gdshader that this fir stands or lies on the ground, which presses its lowest boughs flat, and how many of
/// its candles burn.
pub fn am_boden(licht: f32) -> Variant {
    Vector4::new(1., 0., licht, 0.).to_variant()
}
/// How far the crown of the harvest is bound, from its hoop to its ribbons, which only fall once it is off the ground.
pub fn gebunden(a: &Aufbau) -> f32 {
    use regeln::festbau::HUB;
    if a.stand > HUB { 1. } else { ((a.stand * 3. - 1.) / (HUB * 3. - 1.)).clamp(0., 1.) * 0.955 }
}
/// Where the crown hangs, `boden` where it is bound and `rolle` the wheel over it: it goes up on its rope, turns on it, and
/// the wind swings it. And how long the rope is.
pub fn krone(a: &Aufbau, boden: Transform3D, rolle: Vector3, [x, z]: [f32; 2], zeit: f32) -> (Transform3D, f32) {
    let auf = regeln::festbau::hochgezogen(a.stand);
    let tief = rolle.y - zimmerei::KRONENROLLE[1] + zimmerei::KRONENHUB - boden.origin.y;
    let unten = rolle.y - boden.origin.y - tief * auf;
    let stark = x.hypot(z).min(3.);
    let ph = 40. * crate::lampen::los(a.ort[0], a.ort[1]);
    // It leans away from the wind and swings about that.
    let weit = stark * (0.014 + 0.012 * stark) * (1. + 0.7 * (zeit * 2.6 + ph).sin() + 0.25 * (zeit * 0.9).sin()) + 0.006 * (zeit * 2.1 + ph).sin();
    let achse = crate::formen::richtung(Vector3::new(-z, 0., x), Vector3::RIGHT);
    let dreh = 0.3 * (zeit * 0.31 + ph).sin() + 0.1 * stark * (zeit * 0.83 + ph).sin();
    let b = Basis::from_axis_angle(achse, weit * auf) * Basis::from_axis_angle(Vector3::UP, dreh * auf);
    let haken = Vector3::new(boden.origin.x, rolle.y, boden.origin.z);
    (Transform3D::new(b * boden.basis, haken - b * Vector3::UP * unten), unten - zimmerei::KRONENSCHLAUFE)
}
pub struct Festplatz {
    wurzel: Gd<Node3D>,
    /// By piece and load, 100 and up for the ladders.
    alle: HashMap<(usize, u8), (&'static str, Gd<MeshInstance3D>)>,
    maibaum: crate::maibaum::Maibaum,
}
impl Festplatz {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Festplatz");
        eltern.add_child(&wurzel);
        Self { wurzel, alle: HashMap::new(), maibaum: Default::default() }
    }
    /// Wreath, ribbons and green top, after the people: the ribbons end in their hands.
    pub fn schmuecke(&mut self, welt: &Welt, stoffe: &Stoffe, aufbau: &crate::aufbau::Aufbauten, leute: &crate::leute::Leute, natur: &landschaft::Landschaft, dt: f32) {
        self.maibaum.zeige(welt, &mut self.wurzel, stoffe, aufbau, leute, natur, dt);
    }
    pub fn zeige(&mut self, welt: &Welt) {
        let mut soll: HashMap<(usize, u8), (&'static str, Transform3D)> = HashMap::new();
        let auf = |o: Ort, h: f32| Vector3::new(o[0], welt.land.y(o) + h, o[1]);
        for (k, (f, a)) in welt.feier.iter().flat_map(|f| f.dinge.iter().map(move |a| (f, a))).enumerate() {
            let lasten = a.was.lasten();
            // The dressed one takes a moment to be there.
            let fest = if a.was == Festding::Tanne && a.stand < 0.03 { 0 } else { a.was.verbaut(a.stand) };
            for nr in fest..a.geholt.min(lasten.len() as u8) {
                let Some(was) = f.last(a, nr).map(|l| lastbild(welt, l)) else { continue };
                let o = welt.ablage(a, nr + 1);
                let (hoch, liegt) = match was {
                    "stamm" | "mast" => (0.27, true),
                    "tragbrett" | "tragbretter" => (0.12, true),
                    "girlande" | "tannengirlande" => (0.07, false),
                    "brennholz" => (0.13, true),
                    "tannenbaum" => {
                        // Exactly where it will be dressed.
                        soll.insert((k, nr), (was, stellung(Zier::Festtanne, a, lage(a.ort, auf(a.ort, 0.).y, a.dreh))));
                        continue;
                    }
                    // Its middle is between the handles.
                    "korb" | "aschekorb" => (0.115, true),
                    _ => (0.02, true),
                };
                // Two side by side and the next ones on top, but round the great fire each has a place of its own.
                let stapel = if a.was == Festding::Grossfeuer || was == "korb" { 0 } else { nr / 2 };
                let mut t = lage(o, auf(o, welt.belaghoehe(o)).y + hoch + 0.07 * stapel as f32, a.dreh + 0.25 * nr as f32);
                if !liegt {
                    t.basis = t.basis * Basis::from_axis_angle(Vector3::BACK, std::f32::consts::FRAC_PI_2);
                }
                soll.insert((k, nr), (was, t));
            }
            if let Some(nr) = a.leiter {
                let [fuss, _, dort] = a.leiterplatz(nr);
                // One stands before the rungs, not in them.
                let vor = crate::formen::richtung(Vector3::new(dort[0] - fuss[0], 0., dort[1] - fuss[1]), Vector3::BACK);
                let u = auf(fuss, 0.) + vor * 0.32;
                let o = auf(dort, 0.) - vor * 0.1 + Vector3::UP * 3.55;
                let hoch = crate::formen::richtung(o - u, Vector3::UP);
                let quer = crate::formen::richtung(Vector3::UP.cross(hoch), Vector3::RIGHT);
                soll.insert((k, 100), ("leiter", Transform3D::new(Basis::from_cols(quer, hoch, quer.cross(hoch)), u)));
            }
        }
        self.alle.retain(|id, x| {
            let da = soll.get(id).is_some_and(|s| s.0 == x.0);
            if !da {
                x.1.queue_free();
            }
            da
        });
        for (id, (was, t)) in soll {
            match self.alle.get_mut(&id) {
                Some((_, m)) if m.get_transform() == t => {}
                Some((_, m)) => m.set_transform(t),
                None => {
                    let Some(netz) = geraet(was) else { continue };
                    let mut m = MeshInstance3D::new_alloc();
                    m.set_mesh(&netz);
                    m.set_transform(t);
                    m.set_cast_shadows_setting(Wurf::ON);
                    if was == "aschekorb" {
                        // Two materials share the first number, and the basket would say that there is no ash yet.
                        for n in ["fortschritt", "trocken"] {
                            m.set_instance_shader_parameter(n, &1f32.to_variant());
                        }
                    }
                    sicht(&m, 0., 110.);
                    if was == "tannenbaum" {
                        m.set_instance_shader_parameter("liegt", &am_boden(0.));
                    }
                    self.wurzel.add_child(&m);
                    self.alle.insert(id, (was, m));
                }
            }
        }
    }
}
/// A flame and its glow over every wick, all of them in one draw. `blick` is the step at which the candle is there.
pub fn kerzen(plaetze: &[zimmerei::Platz]) -> Gd<ArrayMesh> {
    use godot::classes::mesh::{ArrayType as A, PrimitiveType};
    let (mut orte, mut ecken, mut folge, mut kanten) = (vec![], vec![], vec![], vec![]);
    for (i, p) in plaetze.iter().filter(|p| p.name == "kerze").enumerate() {
        let ab = orte.len() as i32;
        for e in [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]] {
            orte.push(Vector3::from_array(p.ort));
            ecken.push(Vector2::new(e[0], e[1]));
            folge.push(Vector2::new(p.blick, i as f32 * 0.618));
        }
        kanten.extend([0, 1, 2, 0, 2, 3].map(|k| ab + k));
    }
    let mut daten = VarArray::new();
    daten.resize(A::MAX.ord() as usize, &Variant::nil());
    daten.set(A::VERTEX.ord() as usize, &PackedVector3Array::from(orte).to_variant());
    daten.set(A::TEX_UV.ord() as usize, &PackedVector2Array::from(ecken).to_variant());
    daten.set(A::TEX_UV2.ord() as usize, &PackedVector2Array::from(folge).to_variant());
    daten.set(A::INDEX.ord() as usize, &PackedInt32Array::from(kanten).to_variant());
    let mut m = ArrayMesh::new_gd();
    m.add_surface_from_arrays(PrimitiveType::TRIANGLES, &daten);
    let mut stoff = ShaderMaterial::new_gd();
    stoff.set_shader(&load::<Shader>("res://shader/kerzen.gdshader"));
    m.surface_set_material(0, &stoff);
    m
}
/// Garland, basket of lights and ladder come from the carpenter, not from the box of tools.
pub fn eigenes(stoffe: &Stoffe) -> Vec<(&'static str, Gd<ArrayMesh>)> {
    use godot::classes::mesh::PrimitiveType;
    // From the axe to the feast it is one and the same tree.
    let gruen = landschaft::festtanne(zimmerei::TANNENHOCH, zimmerei::TANNENBREIT);
    let mut tannenbaum = netz(&zimmerei::ziere(Zier::Tannenbaum, 0).nah, stoffe);
    tannenbaum.add_surface_from_arrays(PrimitiveType::TRIANGLES, &gruen.surface_get_arrays(0));
    let zuletzt = tannenbaum.get_surface_count() - 1;
    tannenbaum.surface_set_material(zuletzt, gruen.surface_get_material(0).as_ref());
    let mut aschekorb = netz(&zimmerei::korbasche().nah, stoffe);
    if let Some(korb) = geraet("korb") {
        for i in 0..korb.get_surface_count() {
            aschekorb.add_surface_from_arrays(PrimitiveType::TRIANGLES, &korb.surface_get_arrays(i));
            let zuletzt = aschekorb.get_surface_count() - 1;
            aschekorb.surface_set_material(zuletzt, korb.surface_get_material(i).as_ref());
        }
    }
    vec![
        ("aschekorb", aschekorb),
        ("tannenbaum", tannenbaum),
        ("tannengruen", gruen),
        ("girlande", netz(&zimmerei::ziere(Zier::Girlande, 0).nah, stoffe)),
        ("tannengirlande", netz(&zimmerei::ziere(Zier::Girlande, 1).nah, stoffe)),
        ("sternkorb", netz(&zimmerei::ziere(Zier::Kettenkorb, 1).nah, stoffe)),
        ("kettenkorb", netz(&zimmerei::ziere(Zier::Kettenkorb, 0).nah, stoffe)),
        ("zahltruhe", netz(&zimmerei::ziere(Zier::Zahltruhe, 1).nah, stoffe)),
        ("gans", netz(&zimmerei::ziere(Zier::Gans, 0).nah, stoffe)),
        ("gansfluegel", netz(&zimmerei::ziere(Zier::Gansfluegel, 0).nah, stoffe)),
        ("wiege", netz(&zimmerei::ziere(Zier::Wiege, 0).nah, stoffe)),
        ("wickelkind0", netz(&zimmerei::ziere(Zier::Wickelkind, 0).nah, stoffe)),
        ("wickelkind1", netz(&zimmerei::ziere(Zier::Wickelkind, 1).nah, stoffe)),
        ("wickelkind2", netz(&zimmerei::ziere(Zier::Wickelkind, 2).nah, stoffe)),
        ("wickelkind3", netz(&zimmerei::ziere(Zier::Wickelkind, 3).nah, stoffe)),
        ("herrenbanner0", netz(&zimmerei::ziere(Zier::Herrenbanner, 0).nah, stoffe)),
        ("herrenbanner1", netz(&zimmerei::ziere(Zier::Herrenbanner, 1).nah, stoffe)),
        ("herrenbanner2", netz(&zimmerei::ziere(Zier::Herrenbanner, 2).nah, stoffe)),
        ("fehdebrief0", netz(&zimmerei::ziere(Zier::Fehdebrief, 0).nah, stoffe)),
        ("fehdebrief1", netz(&zimmerei::ziere(Zier::Fehdebrief, 1).nah, stoffe)),
        ("fehdebrief2", netz(&zimmerei::ziere(Zier::Fehdebrief, 2).nah, stoffe)),
        ("mast", netz(&zimmerei::maststueck().nah, stoffe)),
        // The rope over a wheel has no bucket.
        ("seilzug", ArrayMesh::new_gd()),
        ("leiter", netz(&zimmerei::leiter(3.8).nah, stoffe)),
        ("glaskiste", netz(&zimmerei::glaskiste().nah, stoffe)),
        ("werkstein", netz(&zimmerei::werkstein().nah, stoffe)),
    ]
}
