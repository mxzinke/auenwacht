//! What stands only for a while: market stalls, the feast, masons' yards, robbers' camps.
//! It is put up piece by piece and taken down the same way.
mod namen;

use crate::festplatz;
use crate::feuer::{Brennt, Feuer, Vorrat, flackern, verblasst};
use crate::formen::{Stoffe, lage, netz, sicht};
use crate::haeuser::{Haeuser, Qualm, geraet, qualme};
use crate::lampen::{angezuendet, los};
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::*;
use godot::prelude::*;
use regeln::fest::Festding;
use regeln::festzeit::{Festzeit, festzeit};
use regeln::johanni::{GLIMMT, LODERT};
use regeln::markt::Gast;
use regeln::natur::Natur;
use regeln::strasse::{Bruecke, Decke, laenge, punkt};
use regeln::{AmWeg, Art, Ort, Ware, Welt, Zierde, abstand};
use std::collections::HashMap;
use zimmerei::{Uebergang, Zier};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Was {
    /// Cloth and carpentry, and what lies on it.
    Stand(u8, Auslage),
    Zier(Zier),
    /// Length in decimetres, and a number for its place: no two banks are alike.
    Bruecke(Uebergang, u16, u32),
    /// The trench of a house with this seed.
    Grube(Art, u8),
    /// Its rubble when it comes down.
    Schutt(Art, u8),
}
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Auslage {
    Fisch,
    Brot,
    Gemuese,
    /// What is left of it once the harvest is over: barrels, jugs and sacks.
    Kraut,
    Saecke,
    Bier,
    Tuch,
    Werkzeug,
    Salz,
    Korn,
    Kram,
}
/// Shape, place on the counter, turn, tilt and size.
type Lage = (&'static str, [f32; 3], f32, f32, f32);
const TISCH: f32 = 0.916;
/// Beside the crates of the robbers: tied up, it may rain on them.
const BEUTE: [Lage; 3] = [("sack", [-0.86, 0.77, 0.44], 0.4, -1.52, 1.1), ("sack", [-0.37, 0.69, 0.5], 2.3, -1.62, 0.98), ("sack", [0.12, 0.73, 0.44], 3.6, -1.5, 1.04)];
/// What is given for thanks beside the pumpkins of `zimmerei::erntegaben`, in the order in which it is laid down. Every other
/// one is mirrored with it.
const GABEN: [&[Lage]; 2] = [
    &[
        ("korn", [-0.3, 0., -0.24], 0.4, 0.05, 1.8),
        ("korn", [0.27, 0., -0.34], 2.2, -0.05, 1.7),
        ("apfelkorb", [0.44, 0., 0.2], 0.4, 0., 0.95),
        ("kohlkopf", [0.16, 0., 0.42], 1.1, 0., 1.15),
        ("kohlkopf", [0.34, 0., 0.58], 3.4, 0., 1.),
    ],
    &[
        ("korn", [-0.3, 0., -0.24], 1.9, 0.05, 1.7),
        ("korn", [0.27, 0., -0.34], 3.7, -0.05, 1.8),
        ("korb_brot", [0.46, 0., 0.14], 0.3, 0., 1.),
        ("ruebenbund", [0.18, 0., 0.46], 0.9, 0., 1.2),
        ("apfel", [0.42, 0., 0.5], 0., 0., 1.),
        ("apfel", [0.52, 0., 0.46], 2., 0., 1.),
    ],
];
/// On the barrels of the harvest feast, between the mugs.
const ERNTETAFEL: [Lage; 6] = [
    ("brettchen", [0., 0., -0.42], 0.4, 0., 1.2),
    ("laib", [0., 0.02, -0.42], 0.7, 0., 1.15),
    ("kaese", [0.38, 0., 0.22], 2.2, 0., 1.),
    ("apfel", [-0.36, 0., 0.2], 0.3, 0., 1.),
    ("apfel", [-0.28, 0., 0.27], 1.7, 0., 1.),
    ("apfel", [-0.39, 0., 0.31], 4., 0., 0.95),
];
/// Height of the lid of a barrel table.
const FASSTISCH: f32 = 1.087;
fn auslage(a: Auslage) -> Vec<Lage> {
    let flach = QUER;
    match a {
        Auslage::Fisch => vec![
            ("fischkiste", [-0.7, 0.03, 0.47], 0.03, 0.16, 1.),
            ("fischkiste", [-0.12, 0.03, 0.47], -0.02, 0.16, 1.),
            ("fischkiste", [0.46, 0.03, 0.47], 0.02, 0.16, 1.),
            ("salz", [0.86, 0., 0.24], 0.5, 0., 0.62),
            ("beutel", [0.88, 0.15, 0.56], 0.3, 0., 0.9),
        ],
        Auslage::Brot => vec![
            ("korb_brot", [-0.74, 0., 0.42], 0.4, 0., 1.),
            ("laib", [-0.35, 0., 0.24], 0.1, 0., 1.25),
            ("laib", [0.02, 0., 0.25], -0.12, 0., 1.2),
            ("laib", [0.39, 0., 0.24], 0.2, 0., 1.3),
            ("laib", [-0.34, 0., 0.62], -0.15, 0., 1.2),
            ("laib", [0.04, 0., 0.61], 0.08, 0., 1.28),
            ("laib", [0.41, 0., 0.6], -0.2, 0., 1.15),
            ("laib", [0.03, 0.125, 0.44], 1.1, 0., 1.2),
            ("laib", [0.76, 0., 0.3], 1.4, 0., 1.2),
            ("beutel", [0.84, 0.15, 0.6], 0.3, 0., 0.9),
        ],
        Auslage::Gemuese => vec![
            ("kohlkopf", [-0.85, 0., 0.3], 0.3, 0., 1.05),
            ("kohlkopf", [-0.62, 0., 0.28], 2.1, 0., 1.),
            ("kohlkopf", [-0.84, 0., 0.56], 4., 0., 1.),
            ("kohlkopf", [-0.6, 0., 0.55], 5.2, 0., 1.08),
            ("kohlkopf", [-0.72, 0.15, 0.42], 1.2, 0., 0.98),
            ("ruebenbund", [-0.28, 0., 0.58], 0.1, 0., 1.15),
            ("ruebenbund", [0.02, 0., 0.57], -0.15, 0., 1.1),
            ("ruebenbund", [-0.14, 0.085, 0.5], 0.05, 0.1, 1.1),
            ("apfelkorb", [0.36, 0., 0.4], 0.4, 0., 1.05),
            ("apfelkorb", [0.8, 0., 0.34], 2.4, 0., 0.95),
        ],
        Auslage::Kraut => vec![
            ("fass", [-0.72, 0.058, 0.3], 0.15, 0., 0.95),
            ("fass", [0.02, 0.058, 0.3], -0.6, 0., 0.95),
            ("krug", [-0.36, 0.09, 0.68], -0.5, 0., 1.1),
            ("krug", [-0.13, 0.09, 0.64], 0.6, 0., 1.1),
            ("salz", [0.66, 0., 0.32], 0.5, 0., 0.7),
            ("krug", [0.42, 0.09, 0.68], 2., 0., 1.1),
            ("beutel", [0.88, 0.15, 0.62], 0.3, 0., 0.9),
        ],
        Auslage::Saecke => vec![
            ("mehl", [-0.8, 0., 0.42], 0.3, 0., 0.95),
            ("mehl", [-0.4, 0., 0.36], 1.7, 0., 1.),
            ("mehl", [-0.02, 0., 0.45], 3.1, 0., 0.9),
            ("fass", [0.62, 0.058, 0.32], 0.3, 0., 1.),
            ("krug", [0.3, 0.09, 0.7], 1.2, 0., 1.1),
        ],
        Auslage::Bier => vec![
            ("fass", [-0.6, 0.058, 0.3], 0.15, 0., 1.05),
            ("fass", [0.6, 0.058, 0.3], -0.2, 0., 1.05),
            ("krug", [-0.41, 0.09, 0.7], -0.5, 0., 1.15),
            ("krug", [-0.2, 0.09, 0.66], 0.6, 0., 1.15),
            ("krug", [0.03, 0.09, 0.71], -0.9, 0., 1.15),
            ("krug", [0.23, 0.09, 0.66], 0.2, 0., 1.15),
            ("beutel", [0.9, 0.15, 0.62], 0.3, 0., 0.9),
            ("laib", [0.02, 0., 0.33], 0.5, 0., 1.2),
        ],
        Auslage::Tuch => vec![
            ("tuchrolle_rot", [-0.7, 0., 0.33], 0.03, 0., 1.2),
            ("tuchrolle_blau", [-0.69, 0., 0.54], -0.02, 0., 1.2),
            ("tuchrolle_gold", [-0.7, 0.165, 0.435], 0.01, 0., 1.2),
            ("tuchrolle_blau", [-0.07, 0., 0.32], -0.03, 0., 1.2),
            ("tuchrolle_gold", [-0.06, 0., 0.53], 0.02, 0., 1.2),
            ("tuchrolle_rot", [-0.07, 0.165, 0.425], -0.04, 0., 1.2),
            ("wein", [0.52, 0., 0.4], 0.05, 0., 0.92),
            ("beutel", [0.84, 0.15, 0.3], 0.3, 0., 0.9),
        ],
        Auslage::Werkzeug => vec![
            ("werkzeug", [-0.72, 0., 0.47], 0.12, 0., 1.),
            ("axt", [-0.33, 0.03, 0.22], 0.1, flach, 0.8),
            ("hammer", [-0.12, 0.05, 0.5], 0.05, flach, 1.),
            ("schmiedehammer", [0.08, 0.055, 0.37], -0.08, flach, 0.9),
            ("zange", [0.27, 0.015, 0.35], 0.1, 0., 0.95),
            ("sichel", [0.42, 0.012, 0.42], 0.1, flach, 1.),
            ("schere", [0.72, 0.015, 0.4], -0.25, flach, 1.1),
            ("hufeisen", [0.47, 0., 0.78], 0.2, 0., 1.1),
            ("hufeisen", [0.61, 0., 0.76], -0.3, 0., 1.1),
            ("hufeisen", [0.75, 0., 0.78], 0.5, 0., 1.1),
        ],
        Auslage::Salz => vec![
            ("salz", [-0.78, 0., 0.45], 0.3, 0., 1.),
            ("salz", [-0.42, 0., 0.42], 2.2, 0., 0.95),
            ("salz", [-0.14, 0., 0.56], 4.2, 0., 0.6),
            ("eisen", [0.18, 0., 0.42], 0.08, 0., 1.),
            ("stein", [0.72, 0., 0.42], -0.1, 0., 0.9),
        ],
        Auslage::Korn => vec![
            ("mehl", [-0.8, 0., 0.42], 0.3, 0., 0.95),
            ("korn", [-0.45, 0., 0.38], 1.2, 0., 1.),
            ("kohlkopf", [-0.14, 0., 0.32], 0.3, 0., 1.05),
            ("kohlkopf", [0.1, 0., 0.3], 2.1, 0., 1.),
            ("kohlkopf", [-0.12, 0., 0.57], 4., 0., 1.),
            ("kohlkopf", [0.12, 0., 0.56], 5.2, 0., 1.08),
            ("kohlkopf", [0., 0.15, 0.44], 1.2, 0., 0.98),
            ("ruebenbund", [0.4, 0., 0.52], 0.1, 0., 1.15),
            ("apfelkorb", [0.77, 0., 0.36], 0.4, 0., 1.),
        ],
        Auslage::Kram => vec![
            ("tuchrolle_blau", [-0.72, 0., 0.3], 0.05, 0., 1.),
            ("tuchrolle_rot", [-0.71, 0., 0.48], -0.03, 0., 1.),
            ("krug", [-0.46, 0.09, 0.66], 0.4, 0., 1.1),
            ("krug", [-0.68, 0.09, 0.72], -0.6, 0., 1.),
            ("beutel", [-0.28, 0.15, 0.36], 0.3, 0., 0.9),
            ("hammer", [-0.04, 0.05, 0.42], 0.1, flach, 1.),
            ("zange", [0.16, 0.015, 0.35], -0.05, 0., 0.95),
            ("schere", [0.34, 0.015, 0.4], 0.2, flach, 1.1),
            ("floete", [0.52, 0.02, 0.32], -0.1, flach, 1.),
            ("ball_rot", [0.62, 0.055, 0.7], 0.4, 0.5, 1.),
            ("ball_blau", [0.49, 0.055, 0.77], 1.4, 0.8, 1.),
            ("apfelkorb", [0.79, 0., 0.32], 0.4, 0., 0.9),
        ],
    }
}
struct Soll {
    was: Was,
    saat: u64,
    ort: Ort,
    dreh: f32,
    /// Seconds until it stands, and how far it may grow.
    zeit: f32,
    bis: f32,
    /// Where the ground does not say it.
    hoch: Option<f32>,
    bruecke: Option<Bruecke>,
}
struct Stueck {
    kasten: Aabb,
    was: Was,
    ort: Ort,
    /// Where it stands when it stands upright.
    lage: Transform3D,
    knoten: Gd<Node3D>,
    teile: Vec<Gd<MeshInstance3D>>,
    /// Laid out one after the other once the table stands.
    auslage: Vec<Gd<MeshInstance3D>>,
    raeder: Vec<(Gd<MeshInstance3D>, Vector3)>,
    lampen: Vec<Gd<OmniLight3D>>,
    rauch: Vec<Gd<GpuParticles3D>>,
    feuer: Option<Feuer>,
    /// How well it burns by now.
    glut: f32,
    brennt: bool,
    steht: f32,
    ziel: f32,
    zeit: f32,
    /// What the fire has left of its poles, and how far they are charred.
    holz: f32,
    russ: f32,
    glimmt: f32,
    fleck: Option<Gd<MeshInstance3D>>,
    ton: Option<Gd<AudioStreamPlayer3D>>,
    licht: f32,
    /// A lantern at the wayside: the point of the evening at which it is lit.
    zuendet: f32,
    /// The tips of its cloth.
    traufe: Vec<Vector3>,
}
impl Stueck {
    /// Its light has changed, also that of what swings on it.
    fn scheint(&self) {
        self.teile.iter().take(1).chain(self.raeder.iter().map(|r| &r.0)).for_each(crate::schein::neu);
    }
}
pub struct Aufbauten {
    wurzel: Gd<Node3D>,
    formen: HashMap<(Was, u64), (zimmerei::Bau, [Gd<ArrayMesh>; 2])>,
    alle: HashMap<u64, Stueck>,
    vorrat: Vorrat,
    /// Where fires have been, and for how long they are out.
    brandstellen: Vec<(Gd<MeshInstance3D>, f32)>,
    takt: f32,
    zeit: f32,
    /// What stands along the paved roads, looked up now and then.
    zierde: Vec<AmWeg>,
    zierde_takt: f32,
    /// When the world was last looked at.
    uhr: f64,
    takte: u64,
    /// How far the pictures are ahead of it.
    voraus: f32,
    /// Fire, logs and wood of the first camp, and how strong it burns, see lagerplatz.rs.
    pub lager: Vec<crate::lagerplatz::Stueck>,
    pub lagerglut: f32,
}
/// Pieces of a feast: from here on their place in its list, the ropes 32 further on.
const FEST: u64 = 11 << 40;
const QUER: f32 = std::f32::consts::FRAC_PI_2;

/// How high something so large stands on this ground: level, so that no post hangs in the air.
fn eben(welt: &Welt, ort: Ort, dreh: f32, mass: [f32; 2]) -> f32 {
    welt.ebene(ort, dreh, mass)
}
/// The scaffold at a site, as it stands in the valley.
pub fn geruest(welt: &Welt, g: &regeln::bauen::Geruest) -> Transform3D {
    lage(g.ort, eben(welt, g.ort, g.dreh, [if g.turm { 3.1 } else { 6.1 }, 2.54]), g.dreh)
}
fn sorte(g: Gast, herbst: bool) -> Was {
    match g {
        Gast::Kraemer => Was::Stand(5, Auslage::Kram),
        Gast::Salzfuhrmann => Was::Stand(0, Auslage::Salz),
        Gast::Tuchhaendlerin => Was::Stand(4, Auslage::Tuch),
        Gast::Kornhaendler => Was::Stand(2, if herbst { Auslage::Korn } else { Auslage::Saecke }),
    }
}
fn gleiche_stelle(t: &Stueck, s: &Soll) -> bool {
    matches!((t.was, s.was), (Was::Bruecke(a, ..), Was::Bruecke(b, ..)) if a == b) && abstand(t.ort, s.ort) < 1.6
}
fn uebergang(b: &Bruecke) -> Was {
    let art = match b.decke {
        None => Uebergang::Furt,
        Some(Decke::Kies) => Uebergang::Steg,
        Some(Decke::Pflaster) => Uebergang::Bogen,
    };
    let wo = [b.von[0], b.von[1], b.nach[0], b.nach[1]].map(|v| (v * 20.).round() as i32 as u32);
    Was::Bruecke(art, (b.lang() * 10.).round() as u16, wo.into_iter().fold(0, |h, v| h.wrapping_mul(0x9e37_79b1) ^ v))
}
pub(crate) fn brueckenform(welt: &Welt, b: Bruecke, ort: Ort) -> zimmerei::Bau {
    let Was::Bruecke(art, _, wo) = uebergang(&b) else { unreachable!() };
    let mitte = (b.hoch[0] + b.hoch[1]) / 2.;
    // Those from before our time are as wide as an army wants them.
    let breit = welt.land.enge(ort).map_or(b.decke.map_or(2., Decke::breite), |e| e.breite);
    let bahn = |t: f32, q: f32| if b.decke.is_some() { b.bahn(t, q) } else { welt.land.trittstein(&b, t * b.lang()) } - mitte;
    zimmerei::uebergang(art, b.lang(), breit, wo as u64, bahn)
}
fn soll(welt: &Welt, zierde: &[AmWeg], bande: Option<(Ort, u16)>) -> Vec<(u64, Soll)> {
    let mut v = vec![];
    let mitte = |b: &Bruecke| [(b.von[0] + b.nach[0]) / 2., (b.von[1] + b.nach[1]) / 2.];
    // As long as the old one carries everybody the masons keep what they have ready beside it.
    let alt = |b: &Bruecke| welt.bruecken().iter().any(|a| a.decke.is_some() && abstand(mitte(a), mitte(b)) < 3.);
    let von_je = welt.land.orte.engen.iter().filter_map(|e| Some((e.bruecke(&welt.land)?, 1.)));
    for (b, bis) in welt.bruecken().iter().map(|b| (*b, 1.)).chain(welt.bruecken_im_bau().into_iter().filter(|(b, _)| !alt(b))).chain(von_je) {
        let ort = mitte(&b);
        let dreh = (b.nach[0] - b.von[0]).atan2(b.nach[1] - b.von[1]);
        let id = 9 << 40 | ort.iter().fold(0, |h, v| h << 16 | (v * 2.) as i16 as u16 as u64);
        v.push((
            id << 2 | b.decke.map_or(0, |d| d.stufe()) as u64,
            Soll { was: uebergang(&b), saat: 0, ort, dreh, zeit: 14., bis, hoch: Some((b.hoch[0] + b.hoch[1]) / 2.), bruecke: Some(b) },
        ));
    }
    let zuber = if !Natur::Blumen.zeit_im_jahr(welt.uhr()) && welt.jahreszeit() != 2 {
        Zier::Tannenzuber
    } else if welt.jahreszeit() == 2 {
        Zier::Asternzuber
    } else {
        Zier::Blumenzuber
    };
    for (b, form) in welt.bauten.iter().filter(|b| b.fertig()).filter_map(|b| match b.art {
        Art::Marktplatz => Some((b, zimmerei::Art::Marktplatz)),
        Art::Marktkreuz => Some((b, zimmerei::Art::Marktkreuz)),
        _ => None,
    }) {
        for (k, [x, y, z]) in zimmerei::zuberplaetze(form).into_iter().enumerate() {
            // On the floor of the house, which is not always the ground in its middle.
            let hoch = (y > 0.).then(|| crate::haeuser::boden(welt, b.art, b.ort, b.dreh) + y);
            // Whoever plants asters takes the tulips out: another season is another tub.
            let id = 18 << 40 | (b.id as u64) << 8 | (k as u64) << 4 | zuber as u64 % 16;
            v.push((id, Soll { was: Was::Zier(zuber), saat: k as u64, ort: b.welt([x, z]), dreh: b.dreh + k as f32, zeit: 2., bis: 1., hoch, bruecke: None }));
        }
    }
    let mut her = |id: u64, was: Was, saat: u64, ort: Ort, dreh: f32, zeit: f32, bis: f32| v.push((id, Soll { was, saat, ort, dreh, zeit, bis, hoch: None, bruecke: None }));
    if let Some((ort, dreh)) = welt.kleine_glocke() {
        her(20 << 40, Was::Zier(Zier::Marktglocke), 0, ort, dreh, 0.6, 1.);
    }
    for z in zierde {
        let was = match z.was {
            Zierde::Laterne => Zier::Laterne,
            Zierde::Bank => Zier::Bank,
            Zierde::Blumen => zuber,
            Zierde::Prellstein => Zier::Prellstein,
            Zierde::Zaun => Zier::Flechtzaun,
        };
        her(10 << 40 | z.id >> 24, Was::Zier(was), z.id % 3, z.ort, z.dreh, 9., 1.);
    }
    // Sand and stones beside the road that is being laid.
    for b in welt.bauten.iter().filter(|b| b.art == Art::Weg && !b.abriss()) {
        let l = laenge(&b.zug);
        let n = b.fehlt(Ware::Stein) as f32 / b.preis()[Ware::Stein].max(1) as f32;
        let da = 1. - n;
        for (k, z, s, bis) in [(0, Zier::Sandhaufen, 0.36, 1.), (1, Zier::Steinstapel, 0.62, if da > 0. { (da - b.fortschritt() * 0.8).clamp(0.12, 1.) } else { 0. })] {
            // Where the road goes over a brook they lie on the bank before it.
            let platz = [0., 0.12, -0.12, 0.24, -0.24].into_iter().flat_map(|d| {
                let (m, dreh) = punkt(&b.zug, l * (s + d));
                [1., -1.].map(|r| {
                    let (q, w) = (dreh + r * QUER, b.decke.breite() / 2. + 1.);
                    ([m[0] + q.sin() * w, m[1] + q.cos() * w], q)
                })
            });
            let frei = |o: Ort| welt.strasse_frei(o).is_ok() && welt.karte_frei(o) && welt.land.fest(o) == 0 && !welt.land.im_bach(o) && !welt.land.am_bach(o, 0.5);
            if let Some((o, q)) = platz.into_iter().find(|(o, _)| frei(*o)) {
                her(3 << 40 | (b.id as u64) << 4 | (8 + k), Was::Zier(z), k, o, q, 7., bis);
            }
        }
    }
    // What the farm has carried out to the flock today.
    for b in welt.bauten.iter().filter(|b| b.art == Art::Weide && b.fertig() && welt.heu_liegt(b)) {
        her(17 << 40 | b.id as u64, Was::Zier(Zier::Futterheu), b.id as u64, b.welt(regeln::tenne::HEUPLATZ), b.dreh, 0.5, 1.);
    }
    for h in welt.haendler.iter().filter(|h| h.da) {
        let dreh = (h.blick[0] - h.platz[0]).atan2(h.blick[1] - h.platz[1]);
        let o = [h.platz[0] + 0.372 * dreh.sin(), h.platz[1] + 0.372 * dreh.cos()];
        her(1 << 40 | h.id as u64, sorte(h.gast, welt.jahreszeit() == 2), h.id as u64, o, dreh, regeln::markt::STANDBAU, 1.);
    }
    for s in welt.staende.iter().filter(|s| s.da) {
        let dreh = (s.blick[0] - s.platz[0]).atan2(s.blick[1] - s.platz[1]);
        let was = match s.ware {
            Ware::Brot => Was::Stand(1, Auslage::Brot),
            // Fresh heads in autumn, out of the barrel for the rest of the year.
            Ware::Kohl => Was::Stand(2, if welt.jahreszeit() == 2 { Auslage::Gemuese } else { Auslage::Kraut }),
            Ware::Bier => Was::Stand(3, Auslage::Bier),
            Ware::Tuch => Was::Stand(4, Auslage::Tuch),
            Ware::Werkzeug => Was::Stand(5, Auslage::Werkzeug),
            _ => Was::Stand(0, Auslage::Fisch),
        };
        let o = [s.platz[0] + 0.372 * dreh.sin(), s.platz[1] + 0.372 * dreh.cos()];
        her(6 << 40 | s.ware as u64, was, welt.tag() as u64 + s.ware as u64, o, dreh, regeln::markt::STANDBAU, 1.);
    }
    // In the weeks before Christmas the stalls are green as well. That has lanterns in it, else each gets one when it grows dark.
    let gruen = festzeit(welt.tag()) == Festzeit::Weihnacht;
    if gruen || welt.stunde() > 15.5 {
        let fremd = welt.haendler.iter().filter(|h| h.da).map(|h| (h.platz, h.blick, h.id as u64));
        let eigen = welt.staende.iter().filter(|s| s.da).map(|s| (s.platz, s.blick, welt.tag() as u64 + s.ware as u64));
        for (p, b, saat) in fremd.chain(eigen) {
            let dreh = (b[0] - p[0]).atan2(b[1] - p[1]);
            let nr = (p[0] * 4.).round() as i64 as u64 % 4096 * 4096 + (p[1] * 4.).round() as i64 as u64 % 4096;
            let (was, zeit) = if gruen { (Zier::Budenschmuck, 2. * regeln::markt::STANDBAU) } else { (Zier::Standlaterne, 1.) };
            her((17 + 2 * !gruen as u64) << 40 | nr, Was::Zier(was), saat, [p[0] + 0.372 * dreh.sin(), p[1] + 0.372 * dreh.cos()], dreh, zeit, 1.);
        }
    }
    if let Some(m) = welt.bauten.iter().find(|b| b.art == Art::Marktplatz && b.fertig()) {
        let mut am = |nr: u64, z: Zier, p: Ort, dreh: f32, zeit: f32| her(2 << 40 | nr, Was::Zier(z), nr, m.welt(p), m.dreh + dreh, zeit, 1.);
        // The big bell in its tower makes the small one superfluous.
        if !welt.hat(Art::Glockenturm) && !welt.hat(Art::Stadtkirche) {
            am(0, Zier::Marktglocke, [7.8, -7.6], -0.6, 6.);
        }
        // They stay up all year, so nobody has to conjure them up on a market day.
        for (k, p) in [[-8., 8.], [8., 8.], [-8., -8.]].into_iter().enumerate() {
            am(1 + k as u64, Zier::Marktfaehnchen, p, 0.4 * k as f32, 5.);
        }
    }
    for b in welt.bauten.iter().filter(|b| b.art.burgteil()) {
        for (k, z, p, d) in [(0, Zier::Kran, [0.4, -0.6], 0.), (1, Zier::Kalkgrube, [-3.4, 1.4], 0.2), (2, Zier::Bretterstapel, [4.2, 1.6], 1.2)] {
            her(3 << 40 | (b.id as u64) << 4 | k, Was::Zier(z), k, b.welt(p), b.dreh + d, 20., (b.deckel().max(b.fortschritt()) * 6.).min(1.));
        }
    }
    for (b, (ort, dreh)) in welt.bauten.iter().filter_map(|b| b.kalkgrube().map(|k| (b, k))) {
        her(3 << 40 | (b.id as u64) << 4 | 1, Was::Zier(Zier::Kalkgrube), 1, ort, dreh, 20., 1.);
    }
    // A scaffold along the wall of whatever is big enough. At a wall masons climb along the outside, the older stage keeps the inside.
    for b in &welt.bauten {
        let Some(g) = welt.geruest(b) else { continue };
        let z = match b.art {
            Art::Tor => Zier::Torgeruest,
            _ if g.turm => Zier::Turmgeruest,
            _ => Zier::Geruest,
        };
        // At a tower it grows with the wall.
        let bis = if g.turm { (g.boden / regeln::bauen::LAGEN[3] + 0.02).min(1.) } else { 1. };
        her(4 << 40 | b.id as u64, Was::Zier(z), b.saat, g.ort, g.dreh, if b.wehr.is_some() { 10. } else { 14. }, bis);
    }
    for b in welt.bauten.iter().filter(|b| b.stufe == 0 && b.wehr.is_none() && b.kirche.is_none() && b.fortschritt() > 0. && b.fortschritt() < 0.8) {
        let Some(form) = crate::haeuser::zart(b.art).filter(|_| !b.art.offen()) else { continue };
        let (hier, n) = ((b.ort[0].to_bits() as u64) << 32 | b.ort[1].to_bits() as u64, (b.saat % 8) as u8);
        if b.abriss() {
            // What comes down lies inside its walls until the last of it is shovelled away.
            let bis = ((0.8 - b.fortschritt()) / 0.5).min(b.fortschritt() / 0.12).min(1.);
            her(20 << 40 | b.id as u64, Was::Schutt(b.art, n), hier, b.ort, b.dreh, 8., bis);
        } else if b.fortschritt() < 0.12 && zimmerei::abgesteckt(form) {
            // The trench is dug along the line, and the wall fills it.
            her(19 << 40 | b.id as u64, Was::Grube(b.art, n), hier, b.ort, b.dreh, 12., (b.fortschritt() / 0.07).min(1.));
        }
    }
    let staemme =
        |o: Ort| welt.lagerstaemme(o).into_iter().map(|w| (w, [o[0] + regeln::kampf::STAMMKREIS * w.sin(), o[1] + regeln::kampf::STAMMKREIS * w.cos()])).collect::<Vec<_>>();
    // A camp in arms, and what is left of one: the same places, but the fire is out.
    let voll = welt.banden.iter().filter(|b| b.lager.is_some()).map(|b| (b.id, b.start, 1 + b.koepfe as usize / 2, true));
    let leer = welt.reste.iter().filter(|r| r.zelte > 0).map(|r| (r.id, r.ort, r.zelte as usize, false));
    for (id, start, zelte, wach) in voll.chain(leer) {
        let mut um = |nr: u64, w: Was, dreh: f32, r: f32| {
            her(5 << 40 | (id as u64) << 4 | nr, w, nr, [start[0] + r * dreh.sin(), start[1] + r * dreh.cos()], dreh + std::f32::consts::PI, 8., 1.)
        };
        um(if wach { 0 } else { 9 }, Was::Zier(if wach { Zier::Lagerfeuer } else { Zier::Asche }), 0., 0.);
        for (k, (w, _)) in staemme(start).into_iter().enumerate() {
            um(1 + k as u64, Was::Zier(Zier::Sitzstamm), w, regeln::kampf::STAMMKREIS);
        }
        for (k, w) in regeln::kampf::ZELTE.into_iter().enumerate().take(zelte) {
            um(4 + k as u64, Was::Zier(Zier::Zelt), w, regeln::kampf::ZELTKREIS);
        }
        um(8, Was::Zier(Zier::Beutehaufen), regeln::kampf::BEUTEPLATZ.0, regeln::kampf::BEUTEPLATZ.1);
        for (k, (o, w)) in welt.pfahlring(start).into_iter().enumerate() {
            her(13 << 40 | (id as u64) << 4 | k as u64, Was::Zier(Zier::Pfahlwerk), k as u64, o, w, 8., 1.);
        }
        let (o, w) = welt.pfahltor(start);
        her(13 << 40 | (id as u64) << 4 | 14 + wach as u64, Was::Zier(if wach { Zier::Feuerkorb } else { Zier::Kaltkorb }), 0, o, w, 6., 1.);
    }
    // Those who mean to come tonight have only a fire and two logs, and that is where they sit with the loot.
    let unterwegs = welt.banden.iter().filter(|b| b.lager.is_none() && !b.dieb && welt.rastbar(b.start)).map(|b| (b.start, true));
    for (o, brennt) in bande.map(|b| (b.0, true)).into_iter().chain(unterwegs).chain(welt.reste.iter().filter(|r| r.zelte == 0).map(|r| (r.ort, false))) {
        let id = 12 << 40 | o.iter().fold(0, |n, v| n << 14 | ((v + 1024.) * 8.) as u64) << 2;
        her(id | if brennt { 0 } else { 3 }, Was::Zier(if brennt { Zier::Lagerfeuer } else { Zier::Asche }), 0, o, 0., 6., 1.);
        for (k, (w, p)) in staemme(o).into_iter().enumerate() {
            her(id | (1 + k as u64), Was::Zier(Zier::Sitzstamm), k as u64, p, w + std::f32::consts::PI, 5., 1.);
        }
    }
    // Where the guards get their pay, and what has come down from a castle nobody mends.
    let (tisch, dreh) = welt.zahltisch();
    if welt.kasse.tisch {
        her(15 << 40, Was::Zier(Zier::Zahltisch), 0, tisch, dreh, 1.2, 1.);
        if welt.kasse.truhe {
            her(15 << 40 | 1, Was::Zier(Zier::Zahltruhe), 0, tisch, dreh, 0.1, 1.);
        }
    }
    for (k, x) in [-5.2f32, 7.4, -8.6].into_iter().enumerate().take(if welt.lagerplatz() { 0 } else { welt.kasse.bruechig as usize }) {
        let b = &welt.bauten[0];
        let o = b.welt([x, b.art.plan().mass[1] / 2. + 0.9]);
        if welt.karte_frei(o) {
            her(15 << 40 | (2 + k as u64), Was::Zier(Zier::Scherben), k as u64, o, b.dreh + k as f32, 0.4, 1.);
        }
    }
    if let Some(w) = welt.leben.wiege.as_ref().filter(|w| w.stand > 0. && !welt.leute.iter().any(|m| m.festlast() == Some(regeln::festbau::Festlast::Wiege))) {
        her(15 << 40 | 8 | (w.haushalt as u64) << 8, Was::Zier(Zier::Wiege), 0, w.ort, w.dreh, 10., w.stand);
    }
    fehde(welt, &staemme, &mut her);
    // Whoever thinks well of us hangs his pennants before our gate.
    let burg = &welt.bauten[0];
    let l = burg.art.plan().mass[1] / 2.;
    for (k, x) in [-11.5f32, 11.5, -15.].into_iter().enumerate().filter(|(k, _)| !burg.zeltlager && welt.herrengunst(regeln::herren::Herr::ALLE[*k]) > 0) {
        let o = burg.welt([x, l + 3.]);
        if welt.karte_frei(o) {
            her(8 << 40 | k as u64, Was::Zier(Zier::Marktfaehnchen), k as u64, o, burg.dreh + 0.3 * k as f32, 6., 1.);
        }
    }
    // What was bought is staked out.
    for (g, x) in welt.land.gebiete.iter().enumerate() {
        for (k, m) in x.marken.iter().enumerate().filter(|(_, m)| m.steht && welt.karte_frei(m.ort)) {
            her(14 << 40 | (g as u64) << 4 | k as u64, Was::Zier(Zier::Marktfaehnchen), g as u64, m.ort, (g * 5 + k * 2) as f32, 1.4, 1.);
        }
    }
    // As far as the hands of the helpers have got with it.
    for (k, a) in welt.feier.iter().flat_map(|f| &f.dinge).enumerate().filter(|(_, a)| a.stand > 0.) {
        // Two heaps of thanks side by side are not the same.
        let saat = if a.was == Festding::Gaben { k as u64 % 2 } else { k as u64 };
        her(FEST | k as u64, Was::Zier(festplatz::ziere(a.was)), saat, a.ort, a.dreh, 1.2, festplatz::teil(a));
        if a.was == Festding::Grossfeuer
            && let Some(h) = johannis(welt)
        {
            her(FEST | 32 | k as u64, Was::Zier(Zier::Grossasche), k as u64, a.ort, a.dreh, 1.2, ((h + 1.) / LODERT).clamp(0.02, a.stand.max(0.02)));
        }
        if a.was == Festding::Kette && a.stand > 5. / 6. - 0.002 {
            her(FEST | 32 | k as u64, Was::Zier(Zier::Kettenseil), k as u64, a.ort, a.dreh, 0.5, 1.);
        }
        if a.was == Festding::Krone && a.stand > 1. / 3. {
            her(FEST | 32 | k as u64, Was::Zier(Zier::Erntekranz), k as u64, a.welt([zimmerei::KRONENROLLE[0], zimmerei::KRONENROLLE[2]]), a.dreh, 1.2, festplatz::gebunden(a));
        }
    }
    for (k, o) in welt.eisfeuer().iter().copied().chain(welt.waldfeuer()).chain(welt.brunnenfeuer()).enumerate() {
        her(7 << 40 | (64 + k as u64), Was::Zier(Zier::Lagerfeuer), 0, o, 0., 6., 1.);
    }
    if let Some(f) = &welt.feuer {
        use regeln::nachtleben::{STAEMME, STAMMKREIS};
        her(7 << 40, Was::Zier(Zier::Lagerfeuer), 0, f.ort, 0., 6., 1.);
        for (k, w) in STAEMME.into_iter().enumerate() {
            let o = [f.ort[0] + STAMMKREIS * w.sin(), f.ort[1] + STAMMKREIS * w.cos()];
            her(7 << 40 | (1 + k as u64), Was::Zier(Zier::Sitzstamm), k as u64, o, w + std::f32::consts::PI, 5., 1.);
        }
    }
    v
}
/// The post with the letter, the chest, the camp on the meadow and the fire of the friends.
fn fehde(welt: &Welt, staemme: &impl Fn(Ort) -> Vec<(f32, Ort)>, her: &mut impl FnMut(u64, Was, u64, Ort, f32, f32, f32)) {
    use regeln::fehde::Stand;
    const NR: u64 = 16 << 40;
    let pi = std::f32::consts::PI;
    if let Some((h, recht)) = welt.fehden.fahne {
        let (o, d) = if recht { welt.pfahlplatz() } else { welt.fahnenplatz() };
        her(NR, Was::Zier(if recht { Zier::Herrenbanner } else { Zier::Beutebanner }), h as u64, o, d, 0.5, 1.);
    }
    let Some(f) = welt.fehde() else { return };
    if f.pfahl {
        let (o, d) = welt.pfahlplatz();
        her(NR | 1, Was::Zier(Zier::Fehdebrief), f.herr as u64, o, d, 0.5, 1.);
    }
    if f.truhe {
        her(NR | 2, Was::Zier(Zier::Zahltruhe), 1, welt.truhenplatz(), welt.pfahlplatz().1, 0.1, 1.);
    }
    let nah = |o: Ort, r: f32, wer: &dyn Fn(&regeln::leute::Mensch) -> bool| welt.leute.iter().filter(|m| m.tot().is_none() && wer(m) && regeln::abstand(m.ort, o) < r).count();
    // Nothing stands before those who carry it have come.
    if let Some(b) = welt.banden.iter().find(|b| b.id == f.bande && f.bande > 0) {
        let seins = |m: &regeln::leute::Mensch| m.rolle == regeln::leute::Rolle::Raeuber(b.id);
        if !b.wartet || nah(b.start, 7., &seins) >= 3 {
            her(NR | 16, Was::Zier(Zier::Lagerfeuer), 0, b.start, 0., 14., 1.);
            for (k, (w, p)) in staemme(b.start).into_iter().enumerate() {
                her(NR | (17 + k as u64), Was::Zier(Zier::Sitzstamm), k as u64, p, w + pi, 5., 1.);
            }
            for (k, w) in regeln::kampf::ZELTE.into_iter().enumerate().take(b.zelte() as usize) {
                let r = regeln::kampf::ZELTKREIS;
                her(NR | (24 + k as u64), Was::Zier(Zier::Zelt), 3 * k as u64, [b.start[0] + r * w.sin(), b.start[1] + r * w.cos()], w + pi, 16. + 6. * k as f32, 1.);
            }
        }
    }
    // His colours stand by the fire, until somebody takes them along.
    let traegt = welt.leute.iter().any(|m| m.festlast() == Some(regeln::festbau::Festlast::Banner));
    let hier = f.hauptmann.is_some_and(|h| welt.wer(h).is_some_and(|m| regeln::abstand(m.ort, f.feld) < 5.)) && f.stand == Stand::Lager || f.stand == Stand::Sturm;
    if !traegt && (hier || welt.banner_im_feld()) {
        her(NR | 32, Was::Zier(Zier::Herrenbanner), f.herr as u64, f.feld_banner(), 0.4, 0.5, 1.);
    }
    if let Some(h) = f.freund {
        let o = welt.freundesfeuer();
        if nah(o, 4., &|m| f.freunde.contains(&m.id)) >= 2 {
            her(NR | 48, Was::Zier(Zier::Lagerfeuer), 0, o, 0., 14., 1.);
            for (k, (w, p)) in staemme(o).into_iter().enumerate().take(2) {
                her(NR | (49 + k as u64), Was::Zier(Zier::Sitzstamm), k as u64, p, w + pi, 5., 1.);
            }
            her(NR | 56, Was::Zier(Zier::Herrenbanner), h as u64, [o[0] + 2.6, o[1] - 0.6], 0.2, 2., 1.);
        }
    }
}
impl Aufbauten {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Aufbauten");
        eltern.add_child(&wurzel);
        Self {
            wurzel,
            formen: HashMap::new(),
            alle: HashMap::new(),
            vorrat: Vorrat::neu(),
            brandstellen: vec![],
            takt: 0.,
            zeit: 0.,
            zierde: vec![],
            zierde_takt: 0.,
            uhr: f64::MAX,
            takte: u64::MAX,
            voraus: 0.,
            lager: vec![],
            lagerglut: 0.,
        }
    }
    /// Where the rain runs off the stalls.
    pub fn traufen(&self) -> impl Iterator<Item = (Transform3D, &[Vector3])> {
        self.alle.values().filter(|s| s.steht > 0.82 && !s.traufe.is_empty()).map(|s| (s.lage, &s.traufe[..]))
    }
    /// Where piece `k` of the feast is seen just now.
    pub fn fest(&self, k: usize) -> Option<Transform3D> {
        self.alle.get(&(FEST | k as u64)).map(|s| s.knoten.get_transform())
    }
    fn stelle(&mut self, welt: &Welt, s: &Soll, haeuser: &Haeuser, stoffe: &Stoffe, sofort: bool) -> Stueck {
        // A trench follows the ground, so no two are the same.
        let saat = if let Was::Grube(..) | Was::Schutt(..) = s.was { s.saat } else { s.saat % 3 };
        let (bau, [nah, fern]) = self.formen.entry((s.was, saat)).or_insert_with(|| {
            let mut bau = match s.was {
                Was::Stand(n, _) => zimmerei::stand(n, saat),
                Was::Zier(z) => zimmerei::ziere(z, saat),
                Was::Grube(art, n) => zimmerei::baugrube(crate::haeuser::zart(art).unwrap(), n as u64 * 7919 + art as u64),
                Was::Schutt(art, n) => zimmerei::schutt(crate::haeuser::zart(art).unwrap(), n as u64 * 7919 + art as u64),
                Was::Bruecke(..) => brueckenform(welt, s.bruecke.unwrap(), s.ort),
            };
            if let Was::Grube(..) | Was::Schutt(..) = s.was {
                let ([si, c], null) = ([s.dreh.sin(), s.dreh.cos()], eben(welt, s.ort, s.dreh, bau.mass));
                for p in bau.nah.iter_mut().chain(&mut bau.fern).flat_map(|n| &mut n.ort) {
                    p[1] += welt.land.y([s.ort[0] + p[0] * c + p[2] * si, s.ort[1] - p[0] * si + p[2] * c]) + 0.02 - null;
                }
            }
            let netze = [netz(&bau.nah, stoffe), netz(&bau.fern, stoffe)];
            (bau, netze)
        });
        let mut k = Node3D::new_alloc();
        let wo = lage(s.ort, s.hoch.unwrap_or_else(|| eben(welt, s.ort, s.dreh, bau.mass)), s.dreh);
        k.set_transform(wo);
        let brennt = was_brennt(s.was).filter(|_| !matches!(s.was, Was::Zier(Zier::Asche | Zier::Kaltkorb))).is_some();
        let mut teile = vec![];
        // Bridges are part of the valley, not of the bustle.
        let weit = if matches!(s.was, Was::Bruecke(..)) { 600. } else { 170. };
        // The tree is what everybody looks at, also from the next roof.
        let nahe = if s.was == Was::Zier(Zier::Festtanne) { 100. } else { 42. };
        for (mesh, von, bis, wurf) in [(&*nah, 0., nahe, Wurf::OFF), (&*fern, nahe, weit, Wurf::OFF), (&*fern, 0., 90., Wurf::SHADOWS_ONLY)] {
            let mut m = MeshInstance3D::new_alloc();
            m.set_mesh(mesh);
            m.set_cast_shadows_setting(wurf);
            sicht(&m, von, bis);
            if let Was::Stand(..) = s.was {
                m.set_instance_shader_parameter("schirm", &1.7f32.to_variant());
            }
            // Whoever counts thalers wipes the snow off first.
            if let Was::Zier(Zier::Zahltisch | Zier::Zahltruhe) = s.was {
                m.set_instance_shader_parameter("schirm", &1.5f32.to_variant());
            }
            // No snow on what burns, nor in the pot over it.
            if brennt {
                m.set_instance_shader_parameter(
                    "schirm",
                    &match s.was {
                        Was::Zier(Zier::Lagerfeuer) => 0.8f32,
                        Was::Zier(Zier::Feuerkorb) => 1.3,
                        _ => 3.,
                    }
                    .to_variant(),
                );
            }
            k.add_child(&m);
            teile.push(m);
        }
        crate::formen::eine_mitte(&mut teile[..2]);
        crate::schein::dazu(&teile[0], weit);
        let v = |p: [f32; 3]| Vector3::new(p[0], p[1], p[2]);
        let raeder = bau
            .dreht
            .iter()
            .map(|d| {
                let mut m = MeshInstance3D::new_alloc();
                m.set_mesh(&netz(&d.netz, stoffe));
                m.set_position(v(d.ort));
                // From afar the lantern belongs to its post again.
                if s.was == Was::Zier(Zier::Laterne) {
                    sicht(&m, 0., nahe);
                    crate::lampen::haengt(&m);
                } else {
                    sicht(&m, 0., 90.);
                }
                k.add_child(&m);
                teile.push(m.clone());
                crate::schein::dazu(&m, weit);
                (m, crate::formen::richtung(v(d.achse), Vector3::UP))
            })
            .collect();
        let mut waren = vec![];
        let (dinge, hoch) = match s.was {
            Was::Stand(_, a) => (auslage(a), TISCH),
            Was::Zier(Zier::Beutehaufen) => (BEUTE.to_vec(), 0.),
            Was::Zier(Zier::Erntegaben) => {
                let s = if saat % 2 == 0 { 1. } else { -1. };
                (GABEN[saat as usize % 2].iter().map(|&(n, [x, y, z], d, k, m)| (n, [x * s, y, z], d, k, m)).collect(), 0.)
            }
            Was::Zier(Zier::Fasstisch) if welt.feier.as_ref().is_some_and(|f| f.zeit == Some(Festzeit::Ernte)) => (ERNTETAFEL.to_vec(), FASSTISCH),
            // Its rope, stretched up to the wheel.
            Was::Zier(Zier::Erntekranz) => (vec![("strick", [0., zimmerei::KRONENSCHLAUFE, 0.], 0., 0., 1.)], 0.),
            _ => (vec![], 0.),
        };
        for (name, [x, y, z], dreh, kipp, mass) in dinge {
            // Apples keep in the straw until the new year. After that there are turnips.
            let name = if name == "apfelkorb" && !Natur::Apfel.zeit_im_jahr(welt.uhr()) { "ruebenbund" } else { name };
            let Some(mesh) = geraet(name) else { continue };
            let mut m = MeshInstance3D::new_alloc();
            m.set_mesh(&mesh);
            let b = Basis::from_axis_angle(Vector3::UP, dreh) * Basis::from_axis_angle(Vector3::RIGHT, kipp);
            m.set_transform(Transform3D::new(b.scaled(Vector3::ONE * mass), Vector3::new(x, hoch + y, z)));
            sicht(&m, 0., 42.);
            m.set_instance_shader_parameter("trocken", &f32::from(hoch > 0. && matches!(s.was, Was::Stand(..))).to_variant());
            if matches!(s.was, Was::Zier(Zier::Erntegaben | Zier::Fasstisch | Zier::Erntekranz)) {
                // The far picture casts for them.
                m.set_cast_shadows_setting(Wurf::OFF);
            }
            k.add_child(&m);
            waren.push(m);
        }
        if s.was == Was::Zier(Zier::Festtanne)
            && let Some(gruen) = geraet("tannengruen")
        {
            let mut m = MeshInstance3D::new_alloc();
            m.set_mesh(&gruen);
            m.set_instance_shader_parameter("liegt", &festplatz::am_boden(0.));
            m.set_cast_shadows_setting(Wurf::ON);
            sicht(&m, 0., weit);
            k.add_child(&m);
            waren.push(m);
            let mut m = MeshInstance3D::new_alloc();
            m.set_mesh(&festplatz::kerzen(&bau.plaetze));
            m.set_cast_shadows_setting(Wurf::OFF);
            sicht(&m, 0., weit);
            k.add_child(&m);
            teile.push(m);
        }
        let tanne = s.was == Was::Zier(Zier::Festtanne);
        let gross = s.was == Was::Zier(Zier::Grossfeuer);
        // A string of lights needs two lamps, not eight.
        let n = bau.lichter.len();
        let lampen = (0..n.min(2))
            .map(|i| {
                let p = v(bau.lichter[(i * 2 + 1) * n / (2 * n.min(2))]);
                let laterne = !tanne && !brennt;
                let mut l = crate::formen::lampe(
                    &mut k,
                    p,
                    if gross {
                        16.
                    } else if tanne {
                        12.
                    } else if brennt {
                        10.
                    } else {
                        7.
                    },
                    brennt,
                );
                if laterne {
                    crate::lampen::kerze(&l, Some(Vector3::ZERO));
                }
                if gross {
                    // It fills the whole square. Falling off like a small one it would bleach whoever feeds it.
                    l.set_param(light_3d::Param::ATTENUATION, 0.8);
                }
                l
            })
            .collect();
        let mut fleck = None;
        let mut ton = None;
        let mut rauch: Vec<_> = if matches!(s.was, Was::Zier(Zier::Asche | Zier::Kaltkorb)) {
            vec![]
        } else {
            bau.rauch.iter().map(|p| haeuser.qualm(&mut k, if brennt { Qualm::Feuer } else { Qualm::Kamin }, *p)).collect()
        };
        // What has gone cold shows its own ash.
        let feuer = was_brennt(s.was).filter(|_| brennt).map(|(art, hoch, _)| self.vorrat.lege(&mut k, art, Vector3::UP * hoch, Vector3::ONE));
        if let Some((.., weit)) = was_brennt(s.was).filter(|w| w.2 > 0.) {
            // It leans with the slope. Cold ash is pale and lies on top of the soot, not under it.
            let mut russ = crate::fleck::liegt(welt, s.ort, 0., 1.4);
            russ.origin -= russ.basis.col_b() * if brennt && !gross { 0. } else { 0.38 };
            let mut f = self.vorrat.brandstelle(&mut k, wo.affine_inverse() * russ, weit);
            if gross {
                verblasst(&mut f, 0.);
            }
            fleck = Some(f);
        }
        if brennt {
            if gross {
                // Thin threads out of the ashes, once the flames are gone.
                rauch.push(haeuser.qualm(&mut k, Qualm::Faden, [0.1, 0.2, 0.]));
            }
            // Whoever sits in the woods betrays himself, a fire among the houses needs no column.
            let draussen =
                welt.feuer.as_ref().is_none_or(|f| f.ort != s.ort) && !self.lager.iter().any(|l| l.3 == s.ort) && welt.bauten.iter().all(|b| regeln::abstand(b.ort, s.ort) > 40.);
            if s.was == Was::Zier(Zier::Lagerfeuer) && draussen {
                rauch.push(haeuser.qualm(&mut k, Qualm::Saeule, [0., 0.9, 0.]));
            }
            if let Some(mut s) = crate::formen::lade::<AudioStreamMp3>("res://klang/bonfire.mp3") {
                s.set_loop(true);
                let mut t = AudioStreamPlayer3D::new_alloc();
                t.set_bus("Klang");
                t.set_stream(&s);
                t.set_unit_size(if gross { 7. } else { 4. });
                t.set_max_distance(if gross { 75. } else { 45. });
                k.add_child(&t);
                ton = Some(t);
            }
        }
        for p in bau.plaetze.iter().filter(|p| p.name == "dampf") {
            let was = if s.was == Was::Zier(Zier::Bude) { Qualm::Kessel } else { Qualm::Dampf };
            rauch.push(haeuser.qualm(&mut k, was, p.ort));
        }
        self.wurzel.add_child(&k);
        let traufe = bau.plaetze.iter().filter(|p| p.name == "traufe").map(|p| v(p.ort)).collect();
        Stueck {
            traufe,
            was: s.was,
            ort: s.ort,
            kasten: nah.get_aabb(),
            lage: wo,
            knoten: k,
            teile,
            auslage: waren,
            raeder,
            lampen,
            rauch,
            feuer,
            // The first fire waits for somebody to light it.
            glut: if sofort && brennt && (!gross || johannis(welt).is_some_and(|h| h <= 0.)) && welt.feuerstelle().is_none_or(|f| f.brennt || f.ort != s.ort) { 1. } else { 0. },
            brennt,
            steht: if sofort { s.bis } else { 0. },
            ziel: 0.,
            zeit: s.zeit,
            holz: 1.,
            russ: if sofort && johannis(welt).is_some() { VERKOHLT } else { 0. },
            glimmt: 0.,
            fleck,
            ton,
            licht: -1.,
            zuendet: SPAETER,
        }
    }
    pub fn zeige(&mut self, welt: &Welt, haeuser: &Haeuser, bande: Option<(Ort, u16)>, abend: f32, wetter: &landschaft::Wetter, tempo: f32, dt: f32) {
        // As much as there is time in the valley, also when the picture leaps an hour.
        // By the steps, for the calendar has its own pace; by the calendar only where somebody has put it forward.
        let schritte = welt.takt.saturating_sub(self.takte).min(600) as f32 * regeln::SCHRITT;
        let sprung = (welt.zeit - self.uhr) as f32;
        self.voraus += dt * tempo - if sprung > schritte * 5. + 1. { sprung.min(60.) } else { schritte };
        let spanne = dt * tempo + (-self.voraus - 0.3).max(0.);
        self.voraus = self.voraus.clamp(-0.3, 0.3);
        (self.uhr, self.takte) = (welt.zeit, welt.takt);
        self.takt -= dt;
        self.zeit += dt;
        if self.takt <= 0. {
            let anfang = self.alle.is_empty() && self.zeit < 0.5;
            self.takt = 0.4;
            for s in self.alle.values_mut() {
                s.ziel = 0.;
            }
            self.zierde_takt -= 1.;
            if self.zierde_takt <= 0. {
                self.zierde_takt = 12.;
                self.zierde = welt.zierde();
            }
            let lager = self.lager.iter().map(|&(id, z, saat, ort, dreh, zeit, bis)| (id, Soll { was: Was::Zier(z), saat, ort, dreh, zeit, bis, hoch: None, bruecke: None }));
            for (id, s) in soll(welt, &self.zierde, bande).into_iter().chain(lager).collect::<Vec<_>>() {
                // The road it belongs to is a little longer now, or the bank was levelled: the new one is there at once, as far as the old one was.
                let alt = matches!(s.was, Was::Bruecke(..)).then(|| self.alle.iter().find(|(_, t)| gleiche_stelle(t, &s) && t.was != s.was).map(|(i, t)| (*i, t.steht))).flatten();
                let da = alt.and_then(|(i, steht)| self.alle.remove(&i).map(|mut t| (t.knoten.queue_free(), steht).1));
                if !self.alle.contains_key(&id) {
                    let mut neu = self.stelle(welt, &s, haeuser, &haeuser.stoffe, anfang);
                    neu.steht = da.unwrap_or(neu.steht);
                    zeige_bis(&mut neu);
                    self.alle.insert(id, neu);
                }
                self.alle.get_mut(&id).unwrap().ziel = s.bis;
            }
        }
        for (k, a) in welt.feier.iter().flat_map(|f| &f.dinge).enumerate() {
            if a.was == Festding::Krone {
                let rolle = self.alle.get(&(FEST | k as u64)).map(|s| s.lage * Vector3::from_array(zimmerei::KRONENROLLE));
                if let (Some(rolle), Some(s)) = (rolle, self.alle.get_mut(&(FEST | 32 | k as u64))) {
                    let (t, lang) = festplatz::krone(a, s.lage, rolle, wetter.wind, self.zeit);
                    s.knoten.set_transform(t);
                    if let Some(seil) = s.auslage.first_mut() {
                        seil.set_scale(Vector3::new(1., lang.max(0.01), 1.));
                    }
                }
                continue;
            }
            for id in [FEST | k as u64, FEST | 32 | k as u64] {
                let Some(s) = self.alle.get_mut(&id) else { continue };
                let Was::Zier(z @ (Zier::Maibaum | Zier::Festtanne | Zier::Kettenseil)) = s.was else { continue };
                let t = festplatz::wiegt(z, a, festplatz::stellung(z, a, s.lage), wetter.wind, self.zeit);
                if s.knoten.get_transform() != t {
                    s.knoten.set_transform(t);
                    if s.licht > 0. {
                        // The glow goes up with its lanterns, and swings along.
                        s.scheint();
                    }
                }
            }
        }
        let mut verlassen = vec![];
        let johannis = johannis(welt);
        let lagerglut = self.lagerglut;
        self.alle.retain(|id, s| {
            if s.steht != s.ziel {
                let k = spanne / s.zeit;
                // What hangs on a stall comes off before the poles do.
                let ab = if matches!(s.was, Was::Zier(Zier::Budenschmuck)) { 20. } else { 1.4 };
                s.steht += (s.ziel - s.steht).clamp(-k * ab, k);
                zeige_bis(s);
                if s.steht <= 0. && s.ziel <= 0. {
                    verlassen.extend(was_brennt(s.was).filter(|w| w.2 > 0. && (s.was != Was::Zier(Zier::Grossfeuer) || s.russ > 0.)).map(|w| (s.lage, w.2)));
                    s.knoten.queue_free();
                    return false;
                }
            }
            let an = s.steht > 0.9;
            let gross = s.was == Was::Zier(Zier::Grossfeuer);
            // It catches slowly and burns down slowly.
            let (soll, bett) = match johannis {
                _ if !an || !s.brennt => (0., 0.),
                Some(h) if gross => ((1. - h / LODERT).clamp(0., 1.), 1. - ((h - LODERT) / (GLIMMT - LODERT)).clamp(0., 1.)),
                None if gross => (0., 0.),
                // Under the kettle of the first camp it burns low by day.
                None if *id == crate::lagerplatz::FEUER => (lagerglut, lagerglut),
                _ => (1., 1.),
            };
            s.glut += (soll - s.glut).clamp(-0.6 * spanne, if gross { 0.07 } else { 0.3 } * spanne);
            if gross && (s.russ > 0. || johannis.is_some()) {
                verkohle(s, johannis, spanne);
            }
            if let Some(f) = &mut s.feuer {
                if gross {
                    f.kohle(s.russ > 0. && s.steht > 0.8);
                }
                f.zeige(s.glut, if gross { bett.min((s.russ / 0.6).max(1.6 * s.glut)) } else { (1.6 * s.glut).min(1.) });
            }
            if let Some(t) = &mut s.ton {
                let laut = s.glut > 0.03;
                if t.is_playing() != laut {
                    if laut { t.play() } else { t.stop() }
                }
                if gross && laut {
                    t.set_volume_linear(s.glut.sqrt());
                }
            }
            let hell = if s.brennt {
                // Fire burns by day too, and never still.
                let brennt = if gross { s.glut.sqrt() } else { s.glut };
                brennt * (0.35 + 1.1 * abend) * flackern(self.zeit, s.ort[0] + s.ort[1])
            } else if !an {
                0.
            } else if s.was == Was::Zier(Zier::Laterne) {
                if abend <= 0. || abend >= 1. {
                    s.zuendet = SPAETER;
                } else if s.zuendet == SPAETER && abend > 0.1 && welt.leute.iter().any(|m| m.drin.is_none() && abstand(m.ort, s.ort) < 1.9) {
                    // Whoever passes by in the dusk lights it.
                    s.zuendet = abend;
                }
                angezuendet(abend, los(s.ort[0], s.ort[1])).max(((abend - s.zuendet) / 0.1).clamp(0., 1.))
            } else if s.was == Was::Zier(Zier::Festtanne) {
                festplatz::kerzen_an(welt.stunde(), abend, wetter)
            } else {
                abend
            };
            if (hell - s.licht).abs() > 0.015 {
                s.licht = hell;
                for l in &mut s.lampen {
                    l.set_visible(hell > 0.03);
                    l.set_param(
                        light_3d::Param::ENERGY,
                        if gross {
                            8.5
                        } else if s.brennt {
                            9.5
                        } else if s.was == Was::Zier(Zier::Festtanne) {
                            4.4
                        } else {
                            6.8
                        } * hell,
                    );
                }
                for t in &mut s.teile {
                    t.set_instance_shader_parameter("licht", &hell.min(1.).to_variant());
                }
                if s.was == Was::Zier(Zier::Festtanne)
                    && let Some(gruen) = s.auslage.first_mut()
                {
                    gruen.set_instance_shader_parameter("liegt", &festplatz::am_boden(hell));
                }
                s.scheint();
            }
            let qualmt = if s.brennt { s.glut > 0.15 } else { an };
            for (k, f) in s.rauch.iter_mut().enumerate() {
                let faden = gross && k == 1;
                qualme(f, if faden { !qualmt && bett > 0.05 && s.russ >= VERKOHLT } else { qualmt }, s.glut < 0.9);
            }
            for (r, achse) in &mut s.raeder {
                if an && s.was != Was::Zier(Zier::Laterne) {
                    r.rotate_object_local(*achse, 0.35 * dt * tempo);
                }
            }
            true
        });
        for (wo, weit) in verlassen {
            // The robbers' fire goes out and leaves its ashes, which keep a stain of their own.
            if !self.alle.values().any(|t| was_brennt(t.was).is_some() && t.lage.origin.distance_squared_to(wo.origin) < 1.) {
                self.brandstellen.push((self.vorrat.brandstelle(&mut self.wurzel, wo, weit), 0.));
            }
        }
        self.brandstellen.retain_mut(|(m, alter)| {
            *alter += spanne;
            let dicht = ((VERWACHSEN - *alter) / (0.6 * VERWACHSEN)).min(1.);
            verblasst(m, dicht.max(0.));
            if dicht <= 0. {
                m.queue_free();
            }
            dicht > 0.
        });
    }
}
/// How far the fire has eaten up the poles by the time it burns well, from their middle.
const VERKOHLT: f32 = 1.6;
/// None: no great fire, or nobody has lit it yet. Else hours since the last log.
fn johannis(welt: &Welt) -> Option<f32> {
    welt.feier.as_ref()?.abgebrannt(welt.zeit)
}
/// The poles go black from the inside, then fall in one by one, last come first gone. The ground turns black with them.
fn verkohle(s: &mut Stueck, johannis: Option<f32>, spanne: f32) {
    let russ = (s.russ + 0.045 * spanne).min(VERKOHLT);
    // The rim glows only while there are flames.
    let glimmt = (12. * s.glut).round();
    if (russ, glimmt) != (s.russ, s.glimmt) || s.holz == 1. {
        (s.russ, s.glimmt) = (russ, glimmt);
        // Negative distinguishes the exposed tips of the midsummer pyre from a burning building.
        let wo = Vector4::new(0., 1.25, 0., -(russ + 10. * glimmt));
        s.teile.iter_mut().for_each(|t| t.set_instance_shader_parameter("russ", &wo.to_variant()));
    }
    if let Some(f) = &mut s.fleck {
        verblasst(f, s.russ / VERKOHLT);
    }
    // Only the stones and the lowest logs are left, and those are ash as well before it is light.
    let holz = 1. - 0.8 * (johannis.unwrap_or(0.) / LODERT).clamp(0., 1.);
    if (s.holz - holz).abs() > 0.004 {
        s.holz = holz;
        for t in &mut s.teile {
            t.set_instance_shader_parameter("fortschritt", &holz.min(s.steht).to_variant());
        }
        let hoch = (holz - 0.2) / 0.8;
        if let Some(r) = s.rauch.first_mut() {
            r.set_amount_ratio(0.25 + 0.75 * hoch);
            // It rises from where the flames end.
            r.set_position(Vector3::UP * (0.3 + 2.1 * hoch));
        }
    }
}
/// Half a day on nobody finds the place any more.
const VERWACHSEN: f32 = 540.;
/// What burns there or has burnt, how high it lies, and how wide the ground under it is scorched.
fn was_brennt(was: Was) -> Option<(Brennt, f32, f32)> {
    Some(match was {
        Was::Zier(Zier::Lagerfeuer | Zier::Asche) => (Brennt::Lager, 0.09, 3.6),
        Was::Zier(Zier::Feuerkorb | Zier::Kaltkorb) => (Brennt::Korb, 0.9, 0.),
        Was::Zier(Zier::Grossfeuer) => (Brennt::Gross, 0.1, 5.),
        _ => return None,
    })
}
/// Not before anybody comes by, or before its own time.
const SPAETER: f32 = 9.;
fn zeige_bis(s: &mut Stueck) {
    for t in &mut s.teile {
        t.set_instance_shader_parameter("fortschritt", &s.steht.min(s.holz).to_variant());
    }
    if s.licht > 0. {
        s.scheint();
    }
    let n = s.auslage.len() as f32;
    for (i, t) in s.auslage.iter_mut().enumerate() {
        t.set_visible(
            s.steht
                >= match s.was {
                    // The tree is there before anything is tied to it.
                    Was::Zier(Zier::Festtanne) => 0.03,
                    // Sheaves first, then what comes out of the basket.
                    Was::Zier(Zier::Erntegaben) => (i as f32 + 1.) / (n + 1.),
                    // Nobody has the rope before it goes up.
                    Was::Zier(Zier::Erntekranz) => 0.96,
                    _ => 0.86 + 0.14 * (i as f32 + 1.) / n,
                },
        );
    }
}
