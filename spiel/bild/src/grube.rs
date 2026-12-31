//! What moves at a gallery (zimmerei::stollen): the mine car that is pushed into the mountain and comes out full, the basket on
//! the rope in the shaft with the wheel over it, the ore of its vein, and the lamp that burns before the dark while somebody is down there.
use crate::formen::{Stoffe, eine_mitte, netz, netz_trocken, sicht};
use crate::haeuser::{Haeuser, geraet};
use crate::kirche::spanne;
use godot::classes::{ArrayMesh, MeshInstance3D, Node3D, OmniLight3D, light_3d};
use godot::prelude::*;
use regeln::leute::{Tun, Wirkung};
use regeln::werk::{HALDE, HUBZEIT, LORE, LORENWEG};
use regeln::{Art, Bau, Haltung, Mensch, Ware, Welt};
use std::collections::HashMap;
use std::f32::consts::TAU;
use zimmerei::stollen::{self, GEHAENGE, LORENACHSE, LORENRAD, NABE, SCHACHT, TROMMEL};

const FERN: f32 = 55.;
const WEIT: f32 = 170.;
/// Behind this place on the rails nobody sees the car any more.
const HINTEN: f32 = -3.4;
/// The end of the rope with the basket over the rim, and with it down in the shaft: two turns of the wheel.
const OBEN: f32 = 0.86;
const UNTEN: f32 = OBEN - 2. * TAU * TROMMEL;

/// Near and far shape of one thing.
struct Ding([Gd<MeshInstance3D>; 2]);
impl Ding {
    fn neu(k: &mut Gd<Node3D>, f: &[Gd<ArrayMesh>; 2]) -> Self {
        let mut v = [(0, 0., FERN), (1, FERN, WEIT)].map(|(i, von, bis)| {
            let mut m = MeshInstance3D::new_alloc();
            m.set_mesh(&f[i]);
            sicht(&m, von, bis);
            k.add_child(&m);
            m
        });
        eine_mitte(&mut v);
        Self(v)
    }
    fn alle(&mut self, was: impl FnMut(&mut Gd<MeshInstance3D>)) {
        self.0.iter_mut().for_each(was);
    }
    fn zeig(&mut self, an: bool) {
        self.alle(|m| zeig(m, an));
    }
}
fn zeig(m: &mut Gd<MeshInstance3D>, an: bool) {
    if m.is_visible() != an {
        m.set_visible(an);
    }
}
/// Shapes that all of them share. The ore twice: iron, coal.
struct Formen {
    lore: [Gd<ArrayMesh>; 2],
    ladung: [[Gd<ArrayMesh>; 2]; 2],
    erz: [[Gd<ArrayMesh>; 2]; 2],
    licht: [Gd<ArrayMesh>; 2],
    radsatz: Gd<ArrayMesh>,
    rad: [Gd<ArrayMesh>; 2],
    seil: Gd<ArrayMesh>,
    haken: Gd<ArrayMesh>,
    gehaenge: Gd<ArrayMesh>,
}
impl Formen {
    fn neu(stoffe: &Stoffe) -> Self {
        let zwei = |b: zimmerei::Bau| [netz(&b.nah, stoffe), netz(&b.fern, stoffe)];
        let nah = |b: zimmerei::Bau| netz_trocken(&b.nah, stoffe);
        let faehrt = |b: zimmerei::Bau| [netz_trocken(&b.nah, stoffe), netz_trocken(&b.fern, stoffe)];
        Self {
            lore: faehrt(stollen::lore()),
            ladung: [false, true].map(|kohle| faehrt(stollen::ladung(kohle))),
            erz: [false, true].map(|kohle| zwei(stollen::erz(kohle))),
            licht: zwei(stollen::grubenlicht()),
            radsatz: nah(stollen::radsatz()),
            rad: faehrt(stollen::schachtrad()),
            seil: nah(zimmerei::kranseil()),
            haken: nah(zimmerei::bruchhaken()),
            gehaenge: nah(stollen::gehaenge()),
        }
    }
}
struct Grube {
    knoten: Gd<Node3D>,
    lage: Transform3D,
    kohle: bool,
    lore: Gd<Node3D>,
    ladung: Ding,
    raeder: [Gd<MeshInstance3D>; 2],
    erz: Ding,
    rad: Ding,
    seil: Gd<MeshInstance3D>,
    haken: Gd<MeshInstance3D>,
    /// The lines round the basket, and the basket.
    korb: [Gd<MeshInstance3D>; 2],
    licht: Ding,
    lampe: Gd<OmniLight3D>,
    /// Where the car stands on its rails, and how full it is.
    wo: f32,
    voll: f32,
    /// The end of the rope.
    tief: f32,
    hell: f32,
    uhr: f32,
}
/// What the rope has to do.
enum Seil {
    Hinab,
    Unten,
    Hebt(f32),
    /// The basket hangs over the rim until somebody takes it.
    Wartet,
}
/// Somebody who digs here, with what is left of his round.
struct Hauer<'a> {
    m: &'a Mensch,
    /// Which of the two, as long as he has not come to the heap: 0 has the car, 1 the rope.
    nr: Option<usize>,
}
impl Hauer<'_> {
    fn noch(&self, was: Haltung) -> bool {
        self.m.plan().iter().any(|t| matches!(t, Tun::Tu(h, _, Wirkung::Werkt(_)) if *h == was))
    }
    /// He has the basket in his hands by now.
    fn nahm(&self) -> bool {
        !self.noch(Haltung::Heben) || self.m.haltung == Haltung::Heben && self.m.seit > 0.55
    }
}
impl Grube {
    fn neu(wurzel: &mut Gd<Node3D>, lage: Transform3D, kohle: bool, f: &Formen) -> Self {
        let mut knoten = Node3D::new_alloc();
        knoten.set_transform(lage);
        let nah = |k: &mut Gd<Node3D>, form: &Gd<ArrayMesh>, ort: Vector3| {
            let mut m = MeshInstance3D::new_alloc();
            m.set_mesh(form);
            m.set_position(ort);
            sicht(&m, 0., FERN);
            k.add_child(&m);
            m
        };
        let mut lore = Node3D::new_alloc();
        Ding::neu(&mut lore, &f.lore);
        let ladung = Ding::neu(&mut lore, &f.ladung[kohle as usize]);
        let raeder = [-LORENACHSE, LORENACHSE].map(|z| nah(&mut lore, &f.radsatz, Vector3::new(0., stollen::achshoehe(), z)));
        knoten.add_child(&lore);
        let k = &mut knoten;
        let erz = Ding::neu(k, &f.erz[kohle as usize]);
        let mut rad = Ding::neu(k, &f.rad);
        rad.alle(|m| m.set_position(Vector3::from_array(NABE)));
        let [seil, haken, schnur] = [&f.seil, &f.haken, &f.gehaenge].map(|x| nah(k, x, Vector3::ZERO));
        let mut korb = MeshInstance3D::new_alloc();
        if let Some(m) = geraet("erzkorb") {
            korb.set_mesh(&m);
        }
        sicht(&korb, 0., FERN);
        k.add_child(&korb);
        let mut licht = Ding::neu(k, &f.licht);
        let flamme = Vector3::from_array(stollen::GRUBENLICHT);
        let lampe = crate::formen::laterne(k, flamme + Vector3::new(0.3, -0.25, 0.25), flamme, 3.7);
        wurzel.add_child(&knoten);
        licht.alle(|m| crate::schein::dazu(m, WEIT));
        Self { knoten, lage, kohle, lore, ladung, raeder, erz, rad, seil, haken, korb: [schnur, korb], licht, lampe, wo: LORE, voll: 0., tief: OBEN, hell: -1., uhr: 0. }
    }
    fn zeige(&mut self, welt: &Welt, b: &Bau, leute: &crate::leute::Leute, wind: f32, neu: bool, dt: f32) {
        self.uhr = (self.uhr + dt) % 1000.;
        let alle: Vec<_> = welt
            .leute
            .iter()
            .filter(|m| m.arbeit == Some(b.id) || m.drin == Some(b.id))
            .map(|m| Hauer { m, nr: HALDE.iter().position(|h| m.plan().iter().any(|t| matches!(t, Tun::Geh(z) if regeln::abstand(*z, b.welt(h.0)) < 0.05))) })
            .collect();
        let gibt_es = welt.ader_bei(b.ort).is_some();
        self.erz.zeig(gibt_es);
        self.fahre(b, &alle, leute, gibt_es, neu, dt);
        self.haspele(&alle, wind, neu, dt);
        // It is lit when they go in and put out when the last one comes out.
        let drin = alle.iter().any(|h| h.m.drin == Some(b.id) || matches!(h.m.plan().front(), Some(Tun::Gang(_))) && b.lokal(h.m.ort)[1] < -0.8);
        let soll = drin as u8 as f32;
        let hell = if neu { soll } else { self.hell + (soll - self.hell).clamp(-1.4 * dt, 1.4 * dt) };
        if hell != self.hell {
            self.hell = hell;
            self.licht.alle(|m| m.set_instance_shader_parameter("licht", &hell.to_variant()));
            self.licht.alle(|m| crate::schein::neu(m));
            self.lampe.set_visible(hell > 0.02);
            self.lampe.set_param(light_3d::Param::ENERGY, 6. * hell);
        }
    }
    /// The car goes before whoever pushes it, and stands where he left it.
    fn fahre(&mut self, b: &Bau, alle: &[Hauer], leute: &crate::leute::Leute, gibt_es: bool, neu: bool, dt: f32) {
        let zurueck = self.lage.affine_inverse();
        let schiebt = alle.iter().find_map(|h| Some((h.m, b.schiebt(h.m)?)));
        let im_berg = |h: &&Hauer| h.m.drin == Some(b.id) && h.m.plan().iter().any(|t| matches!(t, Tun::Gang(z) if b.lokal(*z)[0].abs() < 0.1));
        let (soll, eilig) = match schiebt {
            Some((m, wohin)) => {
                let z = leute.ort(m.id).map_or(b.lokal(m.ort)[1], |p| (zurueck * p).z);
                // In the dark it still stands beside him, and is before him again as he comes into the light.
                (z + wohin * LORENWEG, if wohin > 0. && self.wo < -1.2 { 1.95 } else { 5. })
            }
            None if alle.iter().find(im_berg).is_some() => (HINTEN - 0.02, 1.25),
            None => (LORE, 0.6),
        };
        let alt = self.wo;
        self.wo = if neu { soll } else { alt + (soll - alt).clamp(-eilig * dt, eilig * dt) };
        let nimmt = alle.iter().find(|h| h.nr == Some(0) && h.m.drin.is_none());
        self.voll = match nimmt {
            _ if !gibt_es => 0.,
            // Whoever is on his way in has the empty one before him.
            Some(h) if !h.noch(Haltung::Graben) => {
                if h.nahm() {
                    0.2
                } else {
                    1.
                }
            }
            _ => 0.2,
        };
        let da = self.wo > HINTEN;
        if self.lore.is_visible() != da {
            self.lore.set_visible(da);
        }
        let voll = self.voll;
        self.ladung.zeig(voll > 0.);
        if self.ladung.0[0].get_position().y != -0.3 * (1. - voll) {
            // What is left lies on the floor, where it is narrower.
            let t = Transform3D::new(Basis::from_scale(Vector3::new(0.75 + 0.25 * voll, 1., 0.8 + 0.2 * voll)), Vector3::UP * (-0.3 * (1. - voll)));
            self.ladung.alle(|m| m.set_transform(t));
        }
        if self.wo != alt || neu {
            self.lore.set_position(Vector3::new(0., 0., self.wo));
            let dreht = Vector3::new(self.wo / LORENRAD, 0., 0.);
            self.raeder.iter_mut().for_each(|r| r.set_rotation(dreht));
        }
    }
    /// Wheel, rope and basket are one: none of them moves without the others.
    fn haspele(&mut self, alle: &[Hauer], wind: f32, neu: bool, dt: f32) {
        let seil = alle.iter().filter(|h| h.nr == Some(1)).find_map(|h| {
            if h.m.haltung == Haltung::Haspeln {
                Some(Seil::Hebt(h.m.seit))
            } else if h.noch(Haltung::Haspeln) {
                // Whoever is down there pulls the rope after him.
                if h.m.drin.is_some() { Some(Seil::Hinab) } else { (!h.noch(Haltung::Graben)).then_some(Seil::Unten) }
            } else {
                (!h.nahm()).then_some(Seil::Wartet)
            }
        });
        let frei = ((NABE[1] - self.tief).max(0.4) / 9.81).sqrt();
        let weht = 0.012 + 0.02 * wind.min(3.);
        let pendel = Vector3::new(weht * (self.uhr / frei).sin(), 0., 0.6 * weht * (0.93 * self.uhr / frei).cos());
        let (soll, eilig, beladen) = match seil {
            Some(Seil::Hinab) => (UNTEN, 0.8, false),
            Some(Seil::Unten) => (UNTEN, 9., true),
            Some(Seil::Hebt(t)) => (UNTEN + (OBEN - UNTEN) * (t / HUBZEIT).min(1.), 3., true),
            Some(Seil::Wartet) => (OBEN, 3., true),
            // Left alone it stays where it is.
            None if self.tief < 0.2 && !neu => (self.tief, 0., false),
            None => (OBEN - 0.08, 0.3, false),
        };
        self.tief = if neu { soll } else { self.tief + (soll - self.tief).clamp(-eilig * dt, eilig * dt) };
        let dreh = Vector3::new(0., 0., (UNTEN - self.tief) / TROMMEL);
        self.rad.alle(|m| m.set_rotation(dreh));
        let an = Vector3::new(NABE[0] - TROMMEL, NABE[1], SCHACHT[1]);
        let ende = Vector3::new(an.x, self.tief, an.z) + pendel;
        self.seil.set_transform(spanne(an, ende));
        zeig(&mut self.haken, !beladen);
        if beladen {
            let [schnur, korb] = &mut self.korb;
            schnur.set_position(ende);
            korb.set_position(ende - Vector3::UP * GEHAENGE);
        } else {
            self.haken.set_position(ende);
        }
        self.korb.iter_mut().for_each(|m| zeig(m, beladen));
    }
}
pub struct Gruben {
    wurzel: Gd<Node3D>,
    formen: Option<Formen>,
    alle: HashMap<u32, Grube>,
    zeit: f64,
}
impl Gruben {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Gruben");
        eltern.add_child(&wurzel);
        Self { wurzel, formen: None, alle: HashMap::new(), zeit: 0. }
    }
    pub fn zeige(&mut self, welt: &Welt, haeuser: &Haeuser, leute: &crate::leute::Leute, auge: Vector3, dt: f32) {
        let gesprungen = (welt.zeit - self.zeit).abs() > 600.;
        self.zeit = welt.zeit;
        let steht = |id: &u32| {
            let b = welt.bau(*id).filter(|b| b.art == Art::Stollen && b.fertig())?;
            Some((b, haeuser.alle.get(id)?.lage, b.schatz == Some(Ware::Kohle)))
        };
        self.alle.retain(|id, g| {
            let da = steht(id).is_some_and(|(_, lage, kohle)| lage == g.lage && kohle == g.kohle);
            if !da {
                g.knoten.queue_free();
            }
            da
        });
        for b in welt.bauten.iter().filter(|b| b.art == Art::Stollen) {
            let Some((b, lage, kohle)) = steht(&b.id) else { continue };
            let mut neu = gesprungen;
            let g = self.alle.entry(b.id).or_insert_with(|| {
                neu = true;
                Grube::neu(&mut self.wurzel, lage, kohle, self.formen.get_or_insert_with(|| Formen::neu(&haeuser.stoffe)))
            });
            // Out of sight nothing has to move.
            if neu || lage.origin.distance_squared_to(auge) < WEIT * WEIT {
                g.zeige(welt, b, leute, haeuser.wind, neu, dt);
            }
        }
    }
}
