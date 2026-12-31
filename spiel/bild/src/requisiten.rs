//! The cast of the stories: small beasts and things in hands, on heads and on the ground, and the notes of whoever sings.
//! Where everything is the rules know (regeln/src/requisit.rs). Here it only looks like it.
use crate::blickfeld::Blickfeld;
use crate::formen::{drehung, sicht};
use crate::haeuser::{Haeuser, geraet};
use crate::leute::{Leute, Schlag};
use crate::tiere::Tiere;
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::*;
use godot::prelude::*;
use regeln::leute::{Haltung, Tun, Wer, Wirkung};
use regeln::requisit::{Akt, Bei, Regung, Requisit, Zutat};
use regeln::{Welt, abstand};
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// How one holds it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Trage {
    Hand,
    Arme,
    Schulter,
}
pub fn trage(was: Zutat) -> Trage {
    use Zutat::*;
    match was {
        Leiter | Brett | Riesenloeffel => Trage::Schulter,
        Hahn | Huhn | Katze | Hund | Fuchs | Schwein | Schaf | Igel | Trog | Napf | Klotz | Holzvogt | Holzmann | Topf | Topfhut | Federtopf | Muenztopf | Zuber | Schemel
        | Schemel4 | Steinkopf | Kohl | Riesenkohl | Schneekopf | Rennbrett | Kissen => Trage::Arme,
        _ => Trage::Hand,
    }
}
/// It has a skeleton and walks with the other beasts.
fn gross(was: Zutat) -> bool {
    use Zutat::*;
    matches!(was, Fuchs | Schwein | Schaf | Hund | Katze | Hahn | Huhn | Kraehe)
}
fn form(was: Zutat, gerollt: bool) -> &'static str {
    use Zutat::*;
    match was {
        Igel => ["igel", "igelkugel"][gerollt as usize],
        Maus => "maus",
        Frosch => "frosch",
        Rennbrett => "rennbrett",
        Ei => "ei",
        Schuh => "schuh",
        Muetze => "zipfelmuetze",
        Hut => "hut",
        Leiter => "leiter",
        Trog => "futtertrog",
        Napf => "napf",
        Laib => "laib",
        Muenze => "muenze",
        Klotz => "klotz",
        Holzvogt => "holzvogt",
        Holzmann => "holzmann",
        Kaese => "kaese",
        Riesenkohl => "riesenkohl",
        Kohl => "kohlkopf",
        Eimer => "eimer",
        Apfel => "apfel",
        Schemel => "schemel5",
        Schemel4 => "schemel4",
        Schneemann => "schneemann",
        Schneekopf => "schneekopf",
        Schneeball => "schneeball",
        Topf => "topf",
        Topfhut => "topfhut",
        Federtopf => "federtopf",
        Deckel => "deckel",
        Loch => "loch",
        Brief => "brief",
        Buchseite => "buchseite",
        Band => "band",
        Fisch => "fisch",
        Brett => "brett",
        Brettchen => "brettchen",
        Loeffel => "loeffel",
        Steinkopf => "steinkopf",
        Knochen => "knochen",
        Zuber => "zuber",
        Hemd => "hemd",
        Glas => "glas",
        Socke => "socke",
        Kissen => "kissen",
        Zaun => "zaunstueck",
        Axt => "axt",
        Hammer => "hammer",
        Plan => "plan",
        Planbaum => "planbaum",
        Planfisch => "planfisch",
        Planhaus => "planhaus",
        Muenztopf => "muenztopf",
        Riesenloeffel => "riesenloeffel",
        // Made below, out of light, water and air.
        Fuchs | Schwein | Schaf | Hund | Katze | Hahn | Huhn | Kraehe | Bienen | Gluehwurm | Pfuetze | Faden | Mond | Blasen => "",
    }
}
fn quer(x: f32, y: f32, z: f32) -> Basis {
    Basis::from_euler(EulerOrder::YXZ, Vector3::new(x, y, z))
}
/// In the fist: where its middle sits, and how it is turned against the body.
fn in_der_hand(was: Zutat) -> Transform3D {
    use Zutat::*;
    let (r, o) = match was {
        Eimer | Hemd | Band => (Basis::IDENTITY, Vector3::new(0., 0.01, 0.)),
        Socke => (quer(0., 0.6, 0.), Vector3::new(0., 0.01, 0.)),
        Fisch => (quer(0., 0., -1.35), Vector3::new(0., 0.09, 0.)),
        Brief | Buchseite => (quer(-0.35, PI, 0.), Vector3::new(0., 0.07, 0.03)),
        Loeffel => (quer(-1.1, 0., 0.), Vector3::new(0., 0.05, 0.05)),
        Axt | Hammer => (quer(0.75, 0., 0.), Vector3::new(0., -0.03, -0.02)),
        Deckel => (quer(1.2, 0., 0.), Vector3::new(0.02, -0.03, 0.03)),
        Schuh => (quer(-0.2, 0.3, 0.), Vector3::new(0., -0.07, 0.02)),
        Kaese => (quer(0., -0.6, 0.), Vector3::new(-0.06, -0.03, -0.02)),
        Hut | Muetze => (quer(0.4, 0., 0.), Vector3::new(0.03, -0.06, 0.06)),
        _ => (Basis::IDENTITY, Vector3::new(0., -0.03, 0.02)),
    };
    Transform3D::new(r, o)
}
/// In both arms or on the shoulder, seen from the bone of the load: +Z is ahead in both, and in the arms +X goes from hand to hand.
fn als_last(was: Zutat) -> Transform3D {
    use Zutat::*;
    let vorn = |b: Basis, z: f32, y: f32| Transform3D::new(b, Vector3::new(0.18, y, z));
    match was {
        Leiter => Transform3D::new(Basis::IDENTITY, Vector3::new(0., 0.12, -0.15)),
        Brett => Transform3D::new(quer(0., -FRAC_PI_2, 0.), Vector3::new(0., 0.0, -0.2)),
        Riesenloeffel => Transform3D::new(Basis::IDENTITY, Vector3::new(0., 0.02, -0.1)),
        Trog => vorn(Basis::IDENTITY, 0.06, -0.13),
        Zuber => vorn(Basis::IDENTITY, 0.12, -0.3),
        Riesenkohl => vorn(Basis::from_scale(Vector3::ONE * 0.72), 0.24, -0.24),
        Holzvogt | Holzmann => vorn(Basis::IDENTITY, 0.03, -0.2),
        Klotz | Steinkopf | Schemel | Schemel4 => vorn(Basis::IDENTITY, -0.03, -0.2),
        Rennbrett => vorn(quer(0., FRAC_PI_2, 0.), 0.02, -0.06),
        // Under the arm, and it looks where it is going.
        Hahn | Huhn => vorn(quer(0., 0.7, 0.), -0.06, -0.16),
        _ => vorn(Basis::IDENTITY, -0.03, -0.1),
    }
}
/// On a head, or in a mouth, from the bone of the head of a grown-up.
fn am_kopf(was: Zutat) -> Transform3D {
    use Zutat::*;
    match was {
        Topf => Transform3D::new(quer(PI - 0.12, 0., 0.05), Vector3::new(0., 0.235, 0.0)),
        Eimer => Transform3D::new(quer(PI, 0., 0.), Vector3::new(0., -0.05, 0.)),
        Topfhut | Federtopf => Transform3D::new(quer(-0.05, 0., 0.), Vector3::new(0., 0.16, 0.)),
        Hut => Transform3D::new(quer(-0.09, 0., 0.03), Vector3::new(0., 0.088, 0.012)),
        Muetze => Transform3D::new(quer(-0.12, 0., 0.), Vector3::new(0., 0.082, 0.004)),
        Band => Transform3D::new(Basis::IDENTITY, Vector3::new(0., 0.09, 0.)),
        Bienen => Transform3D::new(Basis::IDENTITY, Vector3::new(0., 0.26, 0.)),
        _ => Transform3D::new(Basis::IDENTITY, Vector3::new(0., 0.17, 0.)),
    }
}

struct Ding {
    was: Zutat,
    gerollt: bool,
    knoten: Gd<Node3D>,
    teile: Vec<Gd<Node3D>>,
    licht: Option<Gd<OmniLight3D>>,
    stoff: Option<Gd<StandardMaterial3D>>,
}
/// Where the rules had it a step ago and have it now, and where it was seen last.
struct Lage {
    schritt: [(Vector3, f32); 2],
    steht: Option<Transform3D>,
    bei: Bei,
    /// From where it is on its way into other hands, and how far that is.
    aus: Transform3D,
    misch: f32,
    weg: f32,
    seit: f32,
}
struct Note {
    bild: Gd<Sprite3D>,
    ort: Vector3,
    zeit: f32,
    drall: f32,
}
pub struct Requisiten {
    wurzel: Gd<Node3D>,
    dinge: HashMap<u32, Ding>,
    lagen: HashMap<u32, Lage>,
    noten: Vec<Note>,
    notenbilder: [Gd<ImageTexture>; 2],
    /// Beats until the next note of each singer.
    takt: HashMap<u32, f32>,
    uhr: f32,
}
/// How long something needs from one place into the next hand.
const GRIFF: f32 = 0.3;
const NOTE: f32 = 2.8;
/// The surface of the lake.
const SPIEGEL: f32 = 0.;

impl Requisiten {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Requisiten");
        eltern.add_child(&wurzel);
        Self { wurzel, dinge: HashMap::new(), lagen: HashMap::new(), noten: vec![], notenbilder: [note(false), note(true)], takt: HashMap::new(), uhr: 0. }
    }
    /// After every step of the rules.
    pub fn schritt(&mut self, welt: &Welt) {
        self.lagen.retain(|id, _| welt.requisiten.iter().any(|r| r.id == *id));
        for r in &welt.requisiten {
            let jetzt = (Vector3::new(r.ort[0], r.hoch, r.ort[1]), r.blick);
            match self.lagen.get_mut(&r.id) {
                Some(l) => l.schritt = [l.schritt[1], jetzt],
                None => {
                    self.lagen.insert(r.id, Lage { schritt: [jetzt; 2], steht: None, bei: r.bei, aus: Transform3D::IDENTITY, misch: 1., weg: 0., seit: 0. });
                }
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn zeige(&mut self, welt: &Welt, haeuser: &Haeuser, leute: &mut Leute, tiere: &mut Tiere, feld: &Blickfeld, anteil: f32, nacht: f32, tempo: f32, dt: f32) {
        let zeit = dt * tempo;
        self.uhr += zeit;
        self.singe(welt, leute, feld, nacht, zeit);
        if welt.requisiten.is_empty() && self.dinge.is_empty() {
            tiere.gaeste(&[]);
            return;
        }
        if welt.requisiten.iter().any(|r| !self.lagen.contains_key(&r.id)) {
            self.schritt(welt);
        }
        let da: Vec<u32> = welt.requisiten.iter().map(|r| r.id).collect();
        self.dinge.retain(|id, d| {
            let bleibt = da.contains(id);
            if !bleibt {
                d.knoten.queue_free();
            }
            bleibt
        });
        tiere.gaeste(&da);
        // What lies on another one comes after it.
        let mut reihe: Vec<&Requisit> = welt.requisiten.iter().collect();
        reihe.sort_by_key(|r| matches!(r.bei, Bei::Auf(_)));
        for r in reihe {
            let Some(mut l) = self.lagen.remove(&r.id) else { continue };
            l.seit += zeit;
            self.stelle(welt, haeuser, leute, tiere, feld, r, &mut l, anteil, nacht, zeit);
            self.lagen.insert(r.id, l);
        }
    }
    /// In whose hand it is to be seen. The rules let go at the end of a gesture, the hands do so in its middle.
    fn bei(welt: &Welt, r: &Requisit) -> Option<Bei> {
        for m in welt.leute.iter().filter(|m| matches!(m.haltung, Haltung::Heben | Haltung::Ablegen)) {
            let Some(Tun::Tu(h, dauer, Wirkung::Requisit(nr, i, akt))) = m.plan().front() else { continue };
            if *h == m.haltung && (*nr, *i) == (r.nr, r.i) && m.seit > 0.5 * dauer {
                match akt {
                    Akt::Nimm => return Some(Bei::Hand(m.id)),
                    Akt::Leg => return None,
                    _ => {}
                }
            }
        }
        Some(r.bei)
    }
    #[allow(clippy::too_many_arguments)]
    fn stelle(&mut self, welt: &Welt, haeuser: &Haeuser, leute: &mut Leute, tiere: &mut Tiere, feld: &Blickfeld, r: &Requisit, l: &mut Lage, anteil: f32, nacht: f32, zeit: f32) {
        let von = l.steht;
        let ziel = match Self::bei(welt, r) {
            // Let go just now: it lies where the hands were deepest.
            None => l.steht.map(|t| {
                let o = [t.origin.x, t.origin.z];
                Transform3D::new(quer(0., r.blick, 0.), Vector3::new(o[0], welt.boden_hoehe(o), o[1]))
            }),
            Some(bei) => {
                if bei != l.bei {
                    if let Some(t) = l.steht {
                        (l.aus, l.misch) = (t, 0.);
                    }
                    l.bei = bei;
                }
                match bei {
                    Bei::Hand(id) => self.hand(welt, haeuser, leute, r, id),
                    Bei::Kopf(id) => leute.knochen(id, "head").map(|k| {
                        let kind = welt.wer(id).is_some_and(|m| m.wer == Wer::Kind);
                        k * Transform3D::new(Basis::from_scale(Vector3::ONE * if kind { 0.93 } else { 1. }), Vector3::ZERO) * am_kopf(r.was)
                    }),
                    Bei::Auf(id) => self.auf(welt, tiere, r, id),
                    Bei::Boden => Some(self.boden(welt, haeuser, r, l, anteil)),
                }
            }
        };
        let Some(mut ziel) = ziel else {
            // With somebody behind a door.
            l.steht = None;
            if gross(r.was) {
                tiere.gast_weg(r.id);
            } else if let Some(d) = self.dinge.get_mut(&r.id) {
                d.knoten.set_visible(false);
            }
            return;
        };
        if l.misch < 1. {
            l.misch = (l.misch + zeit / GRIFF).min(1.);
            let q = l.misch * l.misch * (3. - 2. * l.misch);
            // A leap over half the village is none.
            if l.aus.origin.distance_to(ziel.origin) < 3. {
                ziel = Transform3D::new(
                    Basis::from_quaternion(drehung(&l.aus.basis).get_quaternion().slerp(drehung(&ziel.basis).get_quaternion(), q)),
                    l.aus.origin.lerp(ziel.origin, q),
                );
            }
        }
        let schritt = von.map_or(0., |v| Vector2::new(v.origin.x - ziel.origin.x, v.origin.z - ziel.origin.z).length());
        l.weg += if schritt < 2. { schritt } else { 0. };
        l.steht = Some(ziel);
        if gross(r.was) {
            let clip = haltung(r);
            tiere.gast(
                r.id,
                r.was,
                ziel,
                r.bei == Bei::Boden && r.flug.is_none() && r.hoch <= 0. && l.misch >= 1.,
                clip,
                if r.bei == Bei::Boden { schritt } else { 0. },
                zeit,
                r.gross,
                welt,
                feld,
            );
            return;
        }
        let gerollt = r.regung == Regung::Rollt && r.tempo <= 0.;
        if self.dinge.get(&r.id).is_none_or(|d| d.was != r.was || d.gerollt != gerollt) {
            if let Some(mut alt) = self.dinge.remove(&r.id) {
                alt.knoten.queue_free();
            }
            if let Some(d) = self.ding(r.was, gerollt) {
                self.dinge.insert(r.id, d);
            }
        }
        let auge = feld.auge;
        let uhr = self.uhr;
        let Some(d) = self.dinge.get_mut(&r.id) else { return };
        if !feld.sieht(ziel.origin, 2.2, 90.) {
            d.knoten.set_visible(false);
            return;
        }
        d.knoten.set_visible(r.gross > 0.01);
        // Half grown is half as big, flat things only spread.
        let g = r.gross.clamp(0.02, 1.);
        let mass = match r.was {
            Zutat::Loch | Zutat::Plan => Vector3::new(g.sqrt(), 1., g.sqrt()),
            Zutat::Zaun | Zutat::Steinkopf => Vector3::new(1., g, 1.),
            _ => Vector3::ONE * g.sqrt(),
        };
        d.lebe(haeuser, r, l, &mut ziel, uhr, nacht, zeit, auge, leute);
        d.knoten.set_transform(ziel * Transform3D::new(Basis::from_scale(mass), Vector3::ZERO));
    }
    fn hand(&self, welt: &Welt, haeuser: &Haeuser, leute: &Leute, r: &Requisit, id: u32) -> Option<Transform3D> {
        let m = welt.wer(id)?;
        let blick = leute.blick(id)?;
        let kind = m.wer == Wer::Kind;
        if r.was == Zutat::Faden {
            // Only tied up at the door.
            if m.tempo > 0. || crate::tuer::klinke(haeuser, m.ort).is_none() {
                return None;
            }
            return leute.knochen(id, "head").map(|k| Transform3D::new(Basis::IDENTITY, k * Vector3::new(0., -0.012, if kind { 0.112 } else { 0.133 })));
        }
        let clip = leute.clip(id);
        let art = trage(r.was);
        let auf = Basis::from_axis_angle(Vector3::UP, blick);
        if art != Trage::Hand {
            if ["_gehen_arme", "_halten", "_gehen_bretter", "_halten_bretter", "_heben", "_ablegen"].iter().any(|x| clip.ends_with(x)) {
                return leute.knochen(id, "ladung").map(|k| Transform3D::new(drehung(&k.basis), k.origin) * als_last(r.was));
            }
            // Any other gesture: it goes along between the two hands.
            let [a, b] = ["hand_l", "hand_r"].map(|n| leute.knochen(id, n));
            let mitte = (a?.origin + b?.origin) * 0.5;
            let last = als_last(r.was);
            let vor = Transform3D::new(last.basis, Vector3::new(0., last.origin.y * 0.5, 0.06));
            return Some(Transform3D::new(auf, mitte) * vor);
        }
        // The other hand goes to the mouth, and the left one may have a lantern already.
        let rechts = m.haltung == Haltung::Essen || leute.links_voll(id);
        let s = if rechts { "r" } else { "l" };
        let (h, f) = (leute.knochen(id, &format!("hand_{s}"))?, leute.knochen(id, &format!("fingers_{s}"))?);
        let faust = h.origin.lerp(f.origin, 1.33);
        let innen = auf * Vector3::new(if rechts { 0.025 } else { -0.025 }, 0., 0.);
        Some(Transform3D::new(auf, faust + innen) * in_der_hand(r.was))
    }
    /// On the back, the head or in the mouth of another one of the cast.
    fn auf(&self, welt: &Welt, tiere: &Tiere, r: &Requisit, id: u32) -> Option<Transform3D> {
        use Zutat::*;
        let unten = welt.requisiten.iter().find(|x| x.id == id)?;
        let steht = self.lagen.get(&id)?.steht?;
        if let Some((kopf, blick)) = tiere.kopf(id) {
            let auf = Basis::from_axis_angle(Vector3::UP, blick);
            return Some(match (unten.was, r.was) {
                (Hahn | Huhn, _) => Transform3D::new(auf * Basis::from_scale(Vector3::ONE * 0.42), kopf + Vector3::UP * 0.045),
                // The page lies in front of him.
                (Fuchs, Buchseite) => {
                    let o = steht * Vector3::new(0., 0., 0.62);
                    let y = welt.land.y([o.x, o.z]);
                    Transform3D::new(auf * quer(-FRAC_PI_2 + 0.12, 0., 0.), Vector3::new(o.x, y + 0.03, o.z))
                }
                _ => Transform3D::new(auf * quer(0., 0., 0.12), kopf + auf * Vector3::new(0., -0.05, 0.13)),
            });
        }
        let hoch = match (unten.was, r.was) {
            (Schneemann, Schneekopf) => return Some(steht * Transform3D::new(quer(0.05, 0.12, 0.), Vector3::new(0., 0.86, 0.))),
            (Glas, _) => 0.04,
            (Topf | Topfhut, _) => 0.18,
            _ => 0.3,
        };
        Some(steht * Transform3D::new(Basis::IDENTITY, Vector3::UP * hoch))
    }
    fn boden(&self, welt: &Welt, haeuser: &Haeuser, r: &Requisit, l: &Lage, anteil: f32) -> Transform3D {
        let [a, b] = l.schritt;
        let p = if a.0.distance_to(b.0) > 3. { b.0 } else { a.0.lerp(b.0, anteil) };
        let d = (b.1 - a.1 + PI).rem_euclid(TAU) - PI;
        let blick = a.1 + d * anteil;
        let o = [p.x, p.z];
        let brunnen = abstand(o, regeln::hof::PLATZ) < 1.05;
        let boden = if brunnen { welt.land.y(regeln::hof::PLATZ) } else { welt.boden_hoehe(o) };
        let boden = crate::tuer::stufe(welt, haeuser, o).filter(|_| !brunnen).map_or(boden, |s| boden.max(s));
        let mut basis = Basis::from_axis_angle(Vector3::UP, blick);
        if p.y < 0.05 && !r.was.lebt() {
            // It lies on the slope, not in the air.
            let q = 0.3;
            let y = |x: f32, z: f32| welt.land.y([o[0] + x, o[1] + z]);
            let n = crate::formen::richtung(Vector3::new(y(-q, 0.) - y(q, 0.), 2. * q, y(0., -q) - y(0., q)), Vector3::UP);
            if let Some(achse) = Vector3::UP.cross(n).try_normalized() {
                basis = Basis::from_axis_angle(achse, Vector3::UP.angle_to(n)) * basis;
            }
        }
        // The shoe and the spoon lie, they do not stand.
        let liegt = r.flug.is_none() && p.y < 0.05;
        let (extra, tief) = match r.was {
            Zutat::Brief | Zutat::Buchseite if liegt => (quer(-FRAC_PI_2, 0., 0.), 0.012),
            Zutat::Knochen | Zutat::Muenze if liegt => (quer(FRAC_PI_2, 0., 0.), 0.02),
            Zutat::Brett if liegt => (Basis::IDENTITY, 0.1),
            Zutat::Fisch if liegt => (quer(FRAC_PI_2, 0., 0.), 0.04),
            Zutat::Leiter if liegt => (quer(0., 0., FRAC_PI_2), 0.03),
            Zutat::Riesenloeffel if liegt => (Basis::IDENTITY, 0.05),
            Zutat::Eimer => (Basis::IDENTITY, if liegt { 0.44 } else { 0. }),
            Zutat::Schneeball | Zutat::Schuh if r.flug.is_some() => (quer(l.seit * 9., 0., l.seit * 5.), 0.),
            Zutat::Hut if r.flug.is_some() => (quer(0.2 * (l.seit * 6.).sin(), l.seit * 5., 0.), 0.),
            Zutat::Loeffel | Zutat::Schuh | Zutat::Rennbrett => (Basis::IDENTITY, 0.004),
            _ => (Basis::IDENTITY, 0.),
        };
        Transform3D::new(basis * extra, Vector3::new(p.x, boden + p.y, p.z) + basis * Vector3::new(0., tief, 0.))
    }
    fn ding(&mut self, was: Zutat, gerollt: bool) -> Option<Ding> {
        let mut knoten = Node3D::new_alloc();
        self.wurzel.add_child(&knoten);
        let (mut teile, mut licht, mut stoff) = (vec![], None, None);
        let netz = |k: &mut Gd<Node3D>, name: &str, wurf: bool| -> Option<Gd<Node3D>> {
            let mut x = MeshInstance3D::new_alloc();
            x.set_mesh(&geraet(name)?);
            sicht(&x, 0., 90.);
            if !wurf {
                x.set_cast_shadows_setting(Wurf::OFF);
            }
            k.add_child(&x);
            Some(x.upcast())
        };
        let eigen = |k: &mut Gd<Node3D>, m: Gd<Mesh>, s: &Gd<StandardMaterial3D>| {
            let mut x = MeshInstance3D::new_alloc();
            x.set_mesh(&m);
            x.set_material_override(s);
            crate::lampen::bescheint(&mut x);
            x.set_cast_shadows_setting(Wurf::OFF);
            sicht(&x, 0., 90.);
            k.add_child(&x);
            x.upcast::<Node3D>()
        };
        match was {
            Zutat::Rennbrett => {
                netz(&mut knoten, form(was, false), true);
                teile.extend(["schnecke_gelb", "schnecke_rot"].iter().filter_map(|n| netz(&mut knoten, n, true)));
            }
            Zutat::Bienen => teile.extend((0..22).filter_map(|_| netz(&mut knoten, "biene", false))),
            Zutat::Blasen => {
                // Hardly more than a rim and a glint.
                let mut s = StandardMaterial3D::new_gd();
                s.set_transparency(base_material_3d::Transparency::ALPHA);
                s.set_albedo(Color::from_rgba(0.8, 0.92, 0.95, 0.22));
                s.set_feature(base_material_3d::Feature::RIM, true);
                (s.set_rim(1.), s.set_rim_tint(0.1), s.set_roughness(0.06), s.set_specular(0.9));
                teile.extend((0..9).filter_map(|_| geraet("seifenblase").map(|g| eigen(&mut knoten, g.upcast(), &s))));
            }
            Zutat::Gluehwurm => {
                let mut s = StandardMaterial3D::new_gd();
                s.set_albedo(Color::from_rgb(0.5, 0.62, 0.2));
                s.set_feature(base_material_3d::Feature::EMISSION, true);
                s.set_emission(Color::from_rgb(0.62, 1., 0.22));
                let mut kugel = SphereMesh::new_gd();
                (kugel.set_radius(0.007), kugel.set_height(0.026), kugel.set_radial_segments(10), kugel.set_rings(6));
                teile.push(eigen(&mut knoten, kugel.upcast(), &s));
                let mut o = OmniLight3D::new_alloc();
                o.set_color(Color::from_rgb(0.66, 1., 0.32));
                o.set_param(light_3d::Param::RANGE, 1.9);
                o.set_param(light_3d::Param::ATTENUATION, 1.6);
                knoten.add_child(&o);
                crate::lampen::melde(&mut o);
                (licht, stoff) = (Some(o), Some(s));
            }
            Zutat::Mond | Zutat::Pfuetze => {
                let mond = was == Zutat::Mond;
                let mut s = StandardMaterial3D::new_gd();
                s.set_transparency(base_material_3d::Transparency::ALPHA);
                s.set_texture(base_material_3d::TextureParam::ALBEDO, &scheibe(mond));
                if mond {
                    s.set_shading_mode(base_material_3d::ShadingMode::UNSHADED);
                } else {
                    s.set_roughness(0.06);
                    s.set_specular(0.7);
                }
                let mut p = PlaneMesh::new_gd();
                p.set_size(if mond { Vector2::new(0.62, 0.62) } else { Vector2::new(1.5, 1.1) });
                teile.push(eigen(&mut knoten, p.upcast(), &s));
                stoff = Some(s);
            }
            Zutat::Faden => {
                let mut s = StandardMaterial3D::new_gd();
                s.set_albedo(Color::from_rgb(0.86, 0.81, 0.68));
                let mut z = CylinderMesh::new_gd();
                (z.set_top_radius(0.005), z.set_bottom_radius(0.005), z.set_height(1.), z.set_radial_segments(5), z.set_rings(1));
                teile.push(eigen(&mut knoten, z.upcast(), &s));
            }
            _ => {
                netz(&mut knoten, form(was, gerollt), true)?;
            }
        }
        Some(Ding { was, gerollt, knoten, teile, licht, stoff })
    }
    /// Whoever sings, one sees it: a note now and then, thin as smoke.
    fn singe(&mut self, welt: &Welt, leute: &Leute, feld: &Blickfeld, nacht: f32, zeit: f32) {
        let singt: Vec<u32> = welt.leute.iter().filter(|m| m.haltung == Haltung::Singen && m.drin.is_none()).map(|m| m.id).collect();
        self.takt.retain(|id, _| singt.contains(id));
        for id in singt {
            let Some(k) = leute.knochen(id, "head").filter(|k| feld.sieht(k.origin, 1.5, 55.)) else { continue };
            let t = self.takt.entry(id).or_insert(0.35);
            *t -= zeit;
            if *t > 0. {
                continue;
            }
            let n = self.noten.len() + id as usize * 3 + (self.uhr * 10.) as usize;
            *t = 0.5 + 0.17 * (n % 4) as f32;
            let mut bild = Sprite3D::new_alloc();
            bild.set_texture(&self.notenbilder[(n % 3 == 0) as usize]);
            bild.set_pixel_size(0.16 / 64.);
            bild.set_billboard_mode(base_material_3d::BillboardMode::ENABLED);
            bild.set_cast_shadows_setting(Wurf::OFF);
            bild.set_visible(false);
            self.wurzel.add_child(&bild);
            let ort = k * Vector3::new(if n % 2 == 0 { 0.11 } else { -0.09 }, 0.1, 0.24);
            self.noten.push(Note { bild, ort, zeit: 0., drall: n as f32 * 1.7 });
        }
        for n in &mut self.noten {
            n.zeit += zeit;
            let q = n.zeit / NOTE;
            let weht = Vector3::new((n.zeit * 2.1 + n.drall).sin() * 0.09, 0.1 + 0.34 * n.zeit, (n.zeit * 1.7 + n.drall).cos() * 0.06);
            n.bild.set_position(n.ort + weht);
            let hell = 1. - 0.42 * nacht;
            let da = (q * 6.).min(1.) * ((1. - q) * 2.2).clamp(0., 1.);
            n.bild.set_modulate(Color::from_rgba(hell, hell, hell, 0.88 * da));
            n.bild.set_scale(Vector3::ONE * (0.6 + 0.4 * (q * 5.).min(1.)));
            n.bild.set_visible(true);
        }
        self.noten.retain_mut(|n| {
            if n.zeit >= NOTE {
                n.bild.queue_free();
            }
            n.zeit < NOTE
        });
    }
}
/// What a beast on four legs or two does right now.
fn haltung(r: &Requisit) -> &'static str {
    use Zutat::*;
    if matches!(r.bei, Bei::Hand(_)) {
        return match r.was {
            Katze => "sitzen",
            _ => "stehen",
        };
    }
    if r.was == Kraehe {
        return if r.flug.is_some() {
            "fliegen"
        } else if r.regung == Regung::Frisst {
            "picken"
        } else {
            "sitzen"
        };
    }
    if r.flug.is_some() {
        return if matches!(r.was, Hahn | Huhn) { "flattern" } else { "rennen" };
    }
    if r.tempo > 0. {
        return match r.was {
            Fuchs | Hund if r.tempo > 1.5 => "rennen",
            Hahn | Huhn if r.tempo > 1. => "flattern",
            _ => "gehen",
        };
    }
    match (r.regung, r.was) {
        (Regung::Liest, Fuchs) => "lesen",
        (Regung::Sitzt, Fuchs | Hund | Katze) | (_, Katze) if r.regung != Regung::Frisst => "sitzen",
        (Regung::Frisst, Schaf) => "grasen",
        (Regung::Frisst, Hahn | Huhn) => "picken",
        (Regung::Frisst, Schwein | Hund | Katze) => "fressen",
        (Regung::Ruft, Hund) => "bellen",
        (Regung::Ruht, Schwein) if r.id % 2 == 0 => "wuehlen",
        _ => "stehen",
    }
}
impl Ding {
    /// What has no bones moves by arithmetic.
    #[allow(clippy::too_many_arguments)]
    fn lebe(&mut self, haeuser: &Haeuser, r: &Requisit, l: &mut Lage, ziel: &mut Transform3D, uhr: f32, nacht: f32, zeit: f32, auge: Vector3, leute: &mut Leute) {
        use Zutat::*;
        let hub = |ziel: &mut Transform3D, y: f32, b: Basis| *ziel = Transform3D::new(ziel.basis * b, ziel.origin + Vector3::UP * y);
        match r.was {
            Igel if r.tempo > 0. => hub(ziel, 0.004 * (l.weg * 60.).sin().abs(), quer(0.03 * (l.weg * 30.).sin(), 0.05 * (l.weg * 30.).cos(), 0.07 * (l.weg * 30.).cos())),
            // The ball breathes, and now and then it has a look.
            Igel if self.gerollt => hub(ziel, 0., Basis::from_scale(Vector3::ONE * (1. + 0.02 * (uhr * 3.).sin())) * quer(0., 0., 0.06 * (uhr * 0.9).sin())),
            Igel => hub(ziel, 0., quer(0.07 * (uhr * 5.).sin() * (uhr * 0.6).sin().max(0.), 0.12 * (uhr * 0.8).sin(), 0.)),
            Maus if r.tempo > 0. => hub(ziel, 0.006 * (l.weg * 55.).sin().abs(), quer(0.09 * (l.weg * 55.).sin(), 0.04 * (l.weg * 27.).sin(), 0.)),
            Maus => hub(ziel, 0., quer(-0.12 * (uhr * 1.1).sin().max(0.), 0.2 * (uhr * 0.7).sin(), 0.)),
            Frosch if r.tempo > 0. && r.flug.is_none() => {
                let q = (l.weg / 0.55).fract();
                hub(ziel, 0.2 * 4. * q * (1. - q), quer(-0.5 * (1. - 2. * q), 0., 0.));
            }
            Frosch => {
                // He takes a breath for every croak.
                let quak =
                    if r.regung == Regung::Ruft { ((uhr * 2.4 + r.id as f32).sin() * 2. - 0.8).clamp(0., 1.) * ((uhr * 0.5 + r.id as f32).sin() + 0.4).clamp(0., 1.) } else { 0. };
                hub(ziel, 0., Basis::from_scale(Vector3::new(1. + 0.2 * quak, 1. + 0.12 * quak, 1. + 0.05 * quak)));
            }
            Rennbrett => {
                for (j, t) in self.teile.iter_mut().enumerate() {
                    // A snail goes in waves: long, short, long.
                    let kriecht = r.regung == Regung::Rennt && r.lauf[j] < 0.93 + 0.07 * (j == r.sieger as usize) as u8 as f32;
                    let welle = if kriecht { (uhr * 4. + j as f32).sin() } else { 0. };
                    let alt = t.get_position();
                    let z = -0.36 + 0.7 * r.lauf[j];
                    let z = if (alt.z - z).abs() > 0.3 { z } else { alt.z + (z - alt.z) * (zeit * 6.).min(1.) };
                    t.set_position(Vector3::new([-0.088, 0.088][j], 0.024, z));
                    t.set_scale(Vector3::new(1., 1. - 0.05 * welle, 1. + 0.09 * welle));
                }
            }
            Bienen => {
                for (j, t) in self.teile.iter_mut().enumerate() {
                    let k = j as f32;
                    let a = uhr * (2.3 + 0.37 * (k * 1.9).sin()) + k * 2.4;
                    let weit = 0.12 + 0.16 * (k * 7.7).sin().abs();
                    let p = Vector3::new(weit * a.sin(), 0.13 * (a * 1.31 + k).sin(), weit * (a * 0.93 + k * 0.7).cos());
                    let v = Vector3::new(a.cos(), 0., -(a * 0.93 + k * 0.7).sin());
                    // Drawn bigger than they are, or nobody sees them.
                    t.set_transform(Transform3D::new(quer(0.12, v.x.atan2(v.z), 0.4 * (uhr * 60. + k).sin()) * Basis::from_scale(Vector3::ONE * 1.35), p));
                }
            }
            Gluehwurm => {
                let puls = 0.72 + 0.28 * (uhr * 1.7).sin();
                if let Some(o) = &mut self.licht {
                    o.set_param(light_3d::Param::ENERGY, 0.85 * puls * (0.15 + 0.85 * nacht) * r.gross);
                }
                if let Some(s) = &mut self.stoff {
                    s.set_emission_energy_multiplier(1.4 + 4.5 * puls * nacht);
                }
                let frei = if r.flug.is_some() || r.hoch > 0.3 { 0.09 } else { 0.012 };
                *ziel = Transform3D::new(ziel.basis, ziel.origin + Vector3::new((uhr * 2.3).sin(), 0.5 * (uhr * 3.1).sin(), (uhr * 1.9).cos()) * frei);
            }
            Mond => {
                if let Some(s) = &mut self.stoff {
                    let w = 0.86 + 0.14 * (uhr * 2.7).sin();
                    s.set_albedo(Color::from_rgba(0.96, 0.95, 0.84, 0.92 * r.gross * w));
                }
                hub(ziel, 0., Basis::from_scale(Vector3::new(1. + 0.05 * (uhr * 3.1).sin(), 1., 1. + 0.05 * (uhr * 2.3).cos())));
            }
            Pfuetze => {
                if let Some(s) = &mut self.stoff {
                    s.set_albedo(Color::from_rgba(1., 1., 1., (r.gross * 3.).min(1.)));
                }
                hub(ziel, 0.018, Basis::IDENTITY);
            }
            Blasen => {
                ziel.origin.y = SPIEGEL;
                for (j, t) in self.teile.iter_mut().enumerate() {
                    let k = j as f32 * 2.4;
                    let q = (uhr * (0.5 + 0.13 * (k * 3.).sin()) + k).fract();
                    let gross = (q * 5.).min(1.) * if q > 0.94 { 0. } else { 1. } * (0.55 + 0.45 * (k * 5.).sin().abs());
                    t.set_visible(gross > 0.02);
                    t.set_position(Vector3::new(0.42 * k.sin() * (0.4 + 0.6 * (k * 1.3).cos().abs()), 0.01, 0.42 * k.cos()));
                    t.set_scale(Vector3::ONE * (gross * 1.6).max(0.02));
                }
            }
            Fisch if r.regung == Regung::Springt && r.bei == Bei::Boden => {
                // Out, a turn in the air, in again. In between one waits for it.
                let takt = 2.9;
                let (vor, q) = ((((r.seit - zeit) / takt).fract() * takt / 0.95), (r.seit / takt).fract() * takt / 0.95);
                let wasser = SPIEGEL;
                let seite = Vector3::new(ziel.origin.x - auge.x, 0., ziel.origin.z - auge.z).normalized_or_zero().cross(Vector3::UP);
                let p = Vector3::new(ziel.origin.x, wasser, ziel.origin.z) + seite * (q - 0.5) * 1.2;
                let steigt = 1. - 2. * q;
                let mut b = Basis::IDENTITY;
                b.set_col_a(crate::formen::richtung(Vector3::new(seite.x * 0.55, steigt * 0.95, seite.z * 0.55), Vector3::UP));
                b.set_col_c(seite.cross(Vector3::UP));
                b.set_col_b(b.col_c().cross(b.col_a()));
                self.knoten.set_visible(q < 1.);
                *ziel = Transform3D::new(b * Basis::from_scale(Vector3::ONE * 1.5), p + Vector3::UP * (0.72 * 4. * q * (1. - q) - 0.08));
                if q < 1. && (vor > 1. || vor > q) || q >= 1. && vor < 1. {
                    leute.schlaege.push(Schlag { was: "wasser", ort: Vector3::new(p.x, wasser + 0.03, p.z), blick: 0. });
                }
            }
            Faden => {
                // From the tooth to the handle of the nearest door.
                if let (Some(t), Some(k)) = (self.teile.first_mut(), crate::tuer::klinke(haeuser, [ziel.origin.x, ziel.origin.z])) {
                    let d = k - ziel.origin;
                    let laenge = d.length().max(0.05);
                    if let Some(achse) = Vector3::UP.cross(d / laenge).try_normalized() {
                        let b = Basis::from_axis_angle(achse, Vector3::UP.angle_to(d)) * Basis::from_scale(Vector3::new(1., laenge, 1.));
                        t.set_transform(Transform3D::new(b, d * 0.5));
                    }
                }
            }
            _ => {}
        }
    }
}
/// Painted once: a disc of light, or water with a ragged rim.
fn scheibe(mond: bool) -> Gd<ImageTexture> {
    let n = 128;
    let mut d = PackedByteArray::new();
    d.resize(n * n * 4);
    for (i, p) in d.as_mut_slice().chunks_exact_mut(4).enumerate() {
        let (x, y) = ((i % n) as f32 / 63.5 - 1., (i / n) as f32 / 63.5 - 1.);
        let (r, a) = (x.hypot(y), y.atan2(x));
        let f = if mond {
            let fleck = 1. - 0.13 * ((x * 7. + 1.).sin() * (y * 6.).cos()).max(0.);
            [250. * fleck, 246. * fleck, 220. * fleck, 255. * ((0.92 - r) * 9.).clamp(0., 1.)]
        } else {
            let rand = 0.8 + 0.09 * (3. * a + 1.).sin() + 0.05 * (7. * a).sin();
            [58., 60., 58., 216. * ((rand - r) * 7.).clamp(0., 1.)]
        };
        p.copy_from_slice(&f.map(|v| v as u8));
    }
    textur(n, &d)
}
fn textur(n: usize, d: &PackedByteArray) -> Gd<ImageTexture> {
    let mut b = Image::create_from_data(n as i32, n as i32, false, image::Format::RGBA8, d).unwrap();
    b.generate_mipmaps();
    ImageTexture::create_from_image(&b).unwrap()
}
/// One quaver or two under a beam: chalk with a soft dark rim, so that it shows before the sky as well as before a wall.
fn note(zwei: bool) -> Gd<ImageTexture> {
    let n = 64;
    let strich = |p: [f32; 2], a: [f32; 2], b: [f32; 2], r: f32| {
        let (d, q) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
        let t = ((q[0] * d[0] + q[1] * d[1]) / (d[0] * d[0] + d[1] * d[1])).clamp(0., 1.);
        (q[0] - d[0] * t).hypot(q[1] - d[1] * t) - r
    };
    let kopf = |p: [f32; 2], m: [f32; 2]| {
        let (x, y) = (p[0] - m[0], p[1] - m[1]);
        let (x, y) = (x * 0.94 - y * 0.34, x * 0.34 + y * 0.94);
        ((x / 1.35).hypot(y) - 6.) * 1.1
    };
    let mut d = PackedByteArray::new();
    d.resize(n * n * 4);
    for (i, p) in d.as_mut_slice().chunks_exact_mut(4).enumerate() {
        let o = [(i % n) as f32 + 0.5, (i / n) as f32 + 0.5];
        let form = if zwei {
            [kopf(o, [16., 50.]), kopf(o, [44., 45.]), strich(o, [23., 49.], [23., 17.], 1.5), strich(o, [51., 44.], [51., 12.], 1.5), strich(o, [23., 18.], [51., 13.], 3.)]
        } else {
            [kopf(o, [25., 49.]), strich(o, [32., 48.], [32., 12.], 1.6), strich(o, [32., 13.], [42., 23.], 2.4), strich(o, [42., 23.], [43., 33.], 1.6), 99.]
        };
        let s = form.into_iter().fold(99f32, f32::min);
        let (innen, rand) = ((0.8 - s).clamp(0., 1.), (1. - s / 4.5).clamp(0., 1.));
        let f = [250., 240., 212.].map(|v| (44. + (v - 44.) * innen) as u8);
        p.copy_from_slice(&[f[0], f[1], f[2], (255. * innen.max(0.6 * rand * rand)) as u8]);
    }
    textur(n, &d)
}
