//! The figures: they follow the rules a tenth of a second behind, smoothly.
mod ablauf;
mod ausguck;
mod auskunft;
mod blick;
mod buendel;
mod duell;
pub(crate) mod fremde;
mod gefecht;
mod geraete;
mod gestalten;
mod haltung;
mod handgriffe;
mod kleidung;
mod klettern;
mod laternen;
mod paare;
mod reiter;
mod setzling;
mod standort;
mod stoffmass;
pub(crate) mod umriss;
mod vorlagen;
mod wehrzeug;
use crate::blickfeld::Blickfeld;
use crate::formen::{dazwischen, lade, sicht};
use crate::haeuser::{Haeuser, geraet, warenbild};
use crate::merk::Merken as _;
use crate::naht::Naht;
use crate::requisiten::{Trage, trage};
use crate::standfuss::Standfuss;
use crate::tuer::{Durchgang, Gang};
use ausguck::Hoch;
use geraete::*;
pub use geraete::{Ruhe, seil};
use godot::classes::animation::LoopMode;
use godot::classes::animation_mixer::AnimationCallbackModeProcess;
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::*;
use godot::prelude::*;
use haltung::*;
use handgriffe::*;
pub use handgriffe::{FORMEN, HITZEN, LAIBE, UEBER, formt, griff_als_naechstes, noch};
use kleidung::*;
use klettern::*;
use laternen::Laterne;
pub(crate) use laternen::{nachtglas, nachtlaterne};
use paare::*;
use regeln::kampf::LOSLASSEN;
use regeln::leute::{Fuhre, Haltung, Korb, Mensch, Rolle, Tun, Wer, Wirkung};
use regeln::requisit::{Bei, Zutat};
use regeln::vorfall::Sache;
use regeln::welt::Stelle;
use regeln::{Art, Ort, Ware, Welt};
use serde::Deserialize;
use standort::*;
use std::collections::HashMap;
use umriss::*;
use vorlagen::*;
pub use vorlagen::{vergiss, vorarbeit, vorarbeit_los};

#[derive(Deserialize, Clone, Default)]
struct Clip {
    dauer: f32,
    schleife: bool,
    tempo: f32,
    #[serde(default)]
    treffer: Vec<f32>,
    #[serde(default)]
    geraet: String,
    #[serde(default)]
    knochen: String,
    #[serde(default)]
    ort: [f32; 3],
    #[serde(default)]
    drehung: [f32; 4],
    /// What the other hand holds: a shield, tongs.
    #[serde(default)]
    zusatz: Option<Griff>,
    /// The third ball of the juggler.
    #[serde(default)]
    dritter: Option<Griff>,
}
#[derive(Deserialize, Clone, Default)]
struct Griff {
    geraet: String,
    knochen: String,
    ort: [f32; 3],
    drehung: [f32; 4],
}
#[derive(Deserialize, Default)]
struct Buch {
    clips: HashMap<String, Clip>,
    /// The colours a body is painted in, above and below the belt.
    #[serde(default)]
    farben: HashMap<String, [[f32; 3]; 2]>,
}
/// A band is thrown together from all corners.
const RAEUBERKLEID: [&str; 5] = ["raeuber", "raufbold", "strolch", "fuchs", "blech"];
/// Hats with a brim to take hold of, see LEUTE and BERUFE in bewegung/tracht.py.
const KREMPEN: [&str; 8] = ["mann_k2", "mann_k6", "mann_k7", "mann_hut_bauer", "mann_hut_schaefer", "mann_hut_foerster", "mann_hut_fuhrmann", "mann_hut_zimmermann"];
struct Figur {
    pferd: Option<reiter::Pferd>,
    trieft: Trieft,
    blutig: Blutig,
    sehne: Option<crate::sehne::Sehne>,
    /// The step nearer or back that a trunk of this thickness asks for.
    zum_stamm: Vector3,
    /// What it holds was not there before.
    erscheint: bool,
    krempe: bool,
    knoten: Gd<Node3D>,
    spieler: Gd<AnimationPlayer>,
    gestell: Gd<Skeleton3D>,
    stufen: Stufen,
    hand: Gd<BoneAttachment3D>,
    ding: Gd<MeshInstance3D>,
    lagen: [Option<Gd<MeshInstance3D>>; 2],
    hand2: Gd<BoneAttachment3D>,
    ding2: Gd<MeshInstance3D>,
    ablegen: Vec<Ablegen>,
    /// The axe or the hammer on the back, between one job and the next.
    am_guertel: Option<(Gd<MeshInstance3D>, Gd<BoneAttachment3D>)>,
    wehrzeug: Vec<wehrzeug::Stueck>,
    nebenzeit: f32,
    kerbe: Option<Gd<MeshInstance3D>>,
    tanz: Vector3,
    dreh: f32,
    /// Behind a barrow: how far the figure stands beside where the rules have it, and how much it is turned.
    schwenk: (Vector3, f32),
    karrenblick: f32,
    versatz: duell::Versatz,
    /// Limping: 1 while all the weight is on the bad leg, -1 on the good one.
    hinkt: f32,
    /// He has hit the ground.
    liegt: bool,
    gruss: f32,
    wechselzeit: f32,
    /// Where it was in the hand before the movement changed: it turns there along with the arm.
    umgriff: Option<Transform3D>,
    blende: f32,
    /// Height of the fallen above the ground, before and now.
    hoch: [f32; 2],
    dritte: Option<(Gd<BoneAttachment3D>, Gd<MeshInstance3D>)>,
    laterne: Option<Laterne>,
    /// While the horn blows both hands are needed: the lantern hangs at the belt.
    gurtlampe: Option<Gd<MeshInstance3D>>,
    /// The one light of a band.
    fackel: Option<crate::raubzeug::Fackel>,
    /// The hoop of a child.
    reif: Option<crate::reif::Reif>,
    /// Where the flame is that others are to be lit by.
    flamme: Option<Vector3>,
    /// Which rim shows where something hides them, and what it was put on.
    rand: Option<(Rand, Tracht)>,
    /// Whether something may stand before a fighter, if that was asked already.
    verdeckt: Option<bool>,
    /// The wool that is off the sheep already.
    ballen: Option<Gd<MeshInstance3D>>,
    tracht: Tracht,
    umziehen: f32,
    /// Seconds without getting anywhere while on the way.
    stockt: f32,
    /// Whether the watch has set out with a lantern.
    laterne_mit: Option<bool>,
    /// The next clothes, half put on.
    neu: Option<Umkleide>,
    clip: String,
    /// Has a mug on the go: it stays in the hand between two gulps.
    krug: bool,
    /// Counts the postures, so that a blow keeps its kind until it is over.
    folge: (Haltung, u32),
    /// Children sit higher than their legs are long.
    hub: f32,
    haelt: String,
    /// Where the tool in the hand belongs.
    ruhe: Option<Ruhe>,
    vorher: Vector3,
    jetzt: Vector3,
    blick: [f32; 2],
    seit: f32,
    sichtbar: bool,
    dach: Option<Dachgang>,
    /// How far the body leans out of the upright, on ladders and roofs.
    neigt: f32,
    tempo: f32,
    lage: Option<(Vector3, f32, f32)>,
    /// Where the body was put last; outside of the picture it stays behind.
    steht: Option<(Vector3, f32, f32)>,
    /// How far the movement is behind, and whether it must show now, even in a pause.
    offen: f32,
    frisch: bool,
    fuesse: Gd<Standfuss>,
    /// Only while a tree is being raised.
    greifer: Option<Gd<crate::greifen::Greifer>>,
    /// Seconds out of sight in which nobody asked what the hands do.
    versaeumt: f32,
    /// Drawn in this picture, and not one of those behind the eye that only follow now and then.
    zeigt: bool,
    /// A body has weight: it follows the rules, but sets out, stops and turns within a few tenths of a second.
    nach: Option<(Vector3, f32)>,
    /// How fast it is seen to move.
    fahrt: f32,
    schrittfrequenz: f32,
    /// Where the rules last had this person indoors, and the way through the door.
    drin: Option<u32>,
    gang: Option<Gang>,
    ausguck: Option<ausguck::Ausguck>,
}
/// How wet the clothes are, or below zero how white with snow. Under the open sky it takes half a minute, at home they dry.
#[derive(Default)]
struct Trieft {
    /// None as long as nobody has looked.
    nass: Option<f32>,
    seit: f32,
    /// What the clothes show, and which ones: whoever changes puts on dry ones.
    gezeigt: (f32, Option<InstanceId>),
}
/// 25 seconds of heavy rain and they are soaked, 70 without and they are dry. Who is out when the game opens has been for a while.
fn durchnaesst(vorher: Option<f32>, wird: bool, regen: f32, seit: f32) -> f32 {
    match vorher {
        Some(n) if wird => (n + seit * regen / 25.).clamp(-1., 1.),
        Some(n) => n - n.clamp(-seit / 70., seit / 70.),
        None if wird => regen.signum(),
        None => 0.,
    }
}
impl Trieft {
    fn zeige(&mut self, stufen: &mut kleidung::Stufen, regen: f32, dt: f32, draussen: impl FnOnce() -> bool) {
        self.seit += dt;
        if self.nass.is_some_and(|n| n == 0. && regen.abs() < 0.1 || self.seit < 0.7) {
            return;
        }
        let seit = std::mem::take(&mut self.seit);
        let wird = regen.abs() > 0.1 && draussen();
        let n = durchnaesst(self.nass, wird, regen, seit);
        self.nass = Some(n);
        let wer = stufen.netze.iter().flatten().next().map(|x| x.instance_id());
        if (n - self.gezeigt.0).abs() > 0.04 || n == 0. && self.gezeigt.0 != 0. || wer != self.gezeigt.1 && n != 0. {
            self.gezeigt = (n, wer);
            stufen.netze.iter_mut().flatten().for_each(|x| x.set_instance_shader_parameter("trieft", &n.to_variant()));
        }
    }
}
/// What a fight leaves on the clothes.
#[derive(Default)]
struct Blutig {
    /// None as long as nobody has looked.
    ist: Option<f32>,
    leben: f32,
    gezeigt: (f32, Option<InstanceId>),
}
impl Blutig {
    fn zeige(&mut self, stufen: &mut kleidung::Stufen, m: &Mensch, blut: bool, regen: f32, dt: f32) {
        let fehlt = 1. - m.leben().clamp(0., 1.);
        let ist = match self.ist {
            Some(n) if m.leben() < self.leben => n.max(fehlt),
            Some(n) if m.tot().is_some() || m.gegner.is_some() => n,
            // After a while it is brushed out, and heavy rain is quicker.
            Some(n) => (n - dt * (0.005 + 0.012 * regen)).max(0.),
            None => fehlt * (m.tot().is_some() || m.gegner.is_some()) as u8 as f32,
        };
        (self.ist, self.leben) = (Some(ist), m.leben());
        let n = if blut { ist } else { 0. };
        if n == 0. && self.gezeigt.0 == 0. {
            return;
        }
        let wer = stufen.netze.iter().flatten().next().map(|x| x.instance_id());
        if (n - self.gezeigt.0).abs() > 0.04 || n == 0. || wer != self.gezeigt.1 {
            self.gezeigt = (n, wer);
            stufen.netze.iter_mut().flatten().for_each(|x| x.set_instance_shader_parameter("blutet", &n.to_variant()));
        }
    }
}
/// A blow, a step, a splash that can be heard and seen.
pub struct Schlag {
    pub was: &'static str,
    pub ort: Vector3,
    pub blick: f32,
}
const HUELLE: Aabb = Aabb { position: Vector3::new(-2., -0.9, -2.), size: Vector3::new(4., 3.6, 4.) };
type Schrank = HashMap<String, (Gd<Mesh>, Gd<Skin>)>;
pub struct Leute {
    baenke: Option<(u64, Vec<regeln::sitz::Bank>)>,
    betten: HashMap<u32, gefecht::Bett>,
    wurzel: Gd<Node3D>,
    vorlagen: HashMap<&'static str, Gd<Node3D>>,
    /// Heads, bodies, hats and capes by name and level of detail.
    schrank: Schrank,
    naht: std::rc::Rc<Naht>,
    stoff: Option<Gd<ShaderMaterial>>,
    buch: Buch,
    figuren: HashMap<u32, Figur>,
    pub ruhe: Vec<Ruhe>,
    pub schlaege: Vec<Schlag>,
    /// Trunk and ladder on the shoulders of robbers.
    traegt: [Option<Transform3D>; 2],
    stellt: [Option<(regeln::sturmleiter::Sturmleiter, f32, f32)>; 2],
    /// The ram one step ago and now, and how much of the step is over.
    ramme: [Option<(regeln::Ort, f32, f32)>; 2],
    anteil: f32,
    raender: [Option<Gd<ShaderMaterial>>; 4],
    kronen: Kronen,
    #[cfg(werkzeug)]
    pub ohne_kampfumrisse: bool,
    /// For looking at them: everybody in the colour of this lord.
    pub probe_rock: Option<u8>,
    /// The same for a dress: by person its name in tracht.py and what the weather asks for, see `trachten` in heerbefehle.rs.
    pub probe_kleid: HashMap<u32, (&'static str, Vec<String>)>,
    /// Nobody sits down in wet grass.
    pub nass: bool,
    /// How hard it rains.
    pub regen: f32,
    /// Snow coming down, 0 to 1.
    pub schnee: f32,
    /// Enough snow lies for the shovel.
    pub schneedecke: bool,
    /// For whoever fells: the middle of the trunk where the axe goes in, and half its thickness.
    pub staemme: HashMap<u32, (Vector3, f32)>,
    /// Four at the trunk swing as one.
    pub rammtakt: f32,
    pub rammbalken: Option<Transform3D>,
    anheben: f32,
    /// How far the horn has woken everybody, 0 to 1.
    alarm: f32,
    blicke: blick::Blicke,
    kreise: HashMap<(u32, u32), duell::Kreis>,
    /// Those at the fire outside who are not in the rules yet.
    gestalten: Vec<Figur>,
    fackeln: crate::raubzeug::Fackeln,
    /// By band: where its torch burns, who has it, where he stands and how bright it is.
    pub feuer: Vec<(u32, Vector3, Vector3, f32)>,
    liegendes: crate::raubzeug::Liegendes,
    setzlinge: HashMap<u32, setzling::Setzling>,
}
fn sorte(m: &Mensch) -> &'static str {
    match m.wer {
        Wer::Mann => "mann",
        Wer::Frau => "frau",
        Wer::Kind => "kind",
    }
}
/// Where the edge of the axe is when it meets the trunk, seen from who fells it.
pub const HIEBHOCH: f32 = 0.52;
impl Leute {
    pub fn gruss(&mut self, id: u32) {
        if let Some(f) = self.figuren.get_mut(&id) {
            f.gruss = 0.36;
        }
    }
    /// After a leap through the year everybody is dressed anew.
    pub fn neu_ankleiden(&mut self) {
        for (_, mut f) in self.figuren.drain() {
            f.knoten.queue_free();
        }
        self.liegendes.leer();
    }
    /// The same village once more, and nobody has fallen yet.
    #[cfg(werkzeug)]
    pub fn raeume_auf(&mut self) {
        self.liegendes.leer();
    }
    fn buch() -> Buch {
        let text = FileAccess::get_file_as_string("res://leute/clips.json").to_string();
        let mut buch: Buch = serde_json::from_str(&text).unwrap_or_default();
        for art in ["mann", "frau"] {
            for (name, leib, rechts, links) in MIT_WAFFE {
                let hol = |n: &str| buch.clips.get(&format!("{art}_{n}")).cloned();
                let Some(lauf) = hol(leib.trim_start_matches('~')) else { continue };
                let (g, l) = (hol(rechts).unwrap_or(lauf.clone()), hol(links));
                let c = Clip { geraet: g.geraet, knochen: g.knochen, ort: g.ort, drehung: g.drehung, zusatz: l.and_then(|l| l.zusatz), ..lauf };
                buch.clips.insert(format!("{art}_{name}"), c);
            }
        }
        buch
    }
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Leute");
        eltern.add_child(&wurzel);
        let (buch, (vorlagen, schrank, naht, stoff)) = VORLAGEN.with_borrow(Clone::clone).map_or_else(vorlagen::hole, |v| (Self::buch(), v));
        Self {
            wurzel,
            vorlagen,
            schrank,
            naht,
            stoff,
            buch,
            betten: HashMap::new(),
            baenke: None,
            figuren: HashMap::new(),
            ruhe: vec![],
            schlaege: vec![],
            traegt: [None; 2],
            stellt: [None, None],
            ramme: [None; 2],
            anteil: 0.,
            probe_rock: None,
            probe_kleid: HashMap::new(),
            nass: false,
            regen: 0.,
            schnee: 0.,
            schneedecke: false,
            staemme: HashMap::new(),
            raender: raender(),
            kronen: Default::default(),
            #[cfg(werkzeug)]
            ohne_kampfumrisse: false,
            rammtakt: 0.,
            rammbalken: None,
            anheben: 0.,
            alarm: 0.,
            blicke: Default::default(),
            kreise: HashMap::new(),
            gestalten: vec![],
            fackeln: Default::default(),
            feuer: vec![],
            liegendes: Default::default(),
            setzlinge: HashMap::new(),
        }
    }
    fn figur(&mut self, m: &Mensch, tracht: &Tracht) -> Option<Figur> {
        let _p = landschaft::profil::teil("Figur");
        let art = sorte(m);
        let k = {
            let _p = landschaft::profil::teil("Figur Abbild");
            self.vorlagen.get(art)?.duplicate_node()
        };
        let spieler = k.find_children_ex("*").type_("AnimationPlayer").owned(false).done().iter_shared().next()?.cast::<AnimationPlayer>();
        let mut gestell = k.find_children_ex("*").type_("Skeleton3D").owned(false).done().iter_shared().next()?.cast::<Skeleton3D>();
        let stufen = {
            let _p = landschaft::profil::teil("Figur Kleider");
            self.anziehen(m, tracht, &mut gestell)
        };
        let mut hand = BoneAttachment3D::new_alloc();
        gestell.add_child(&hand);
        let ding = MeshInstance3D::new_alloc();
        sicht(&ding, 0., 90.);
        hand.add_child(&ding);
        let mut hand2 = BoneAttachment3D::new_alloc();
        gestell.add_child(&hand2);
        let mut ding2 = MeshInstance3D::new_alloc();
        sicht(&ding2, 0., 60.);
        ding2.set_visible(false);
        hand2.add_child(&ding2);
        let mut fuesse = Standfuss::new_alloc();
        fuesse.bind_mut().beine(&gestell);
        gestell.add_child(&fuesse);
        self.wurzel.add_child(&k);
        let p = Vector3::new(m.ort[0], 0., m.ort[1]);
        Some(Figur {
            pferd: None,
            trieft: Default::default(),
            blutig: Default::default(),
            sehne: None,
            krempe: self.stuecke(m, tracht).iter().any(|n| KREMPEN.contains(&n.as_str())),
            knoten: k,
            spieler,
            gestell,
            stufen,
            hand,
            ding,
            lagen: [None, None],
            hand2,
            ding2,
            ablegen: vec![],
            am_guertel: None,
            wehrzeug: vec![],
            nebenzeit: 1.,
            kerbe: None,
            tanz: Vector3::ZERO,
            versatz: Default::default(),
            hinkt: 0.,
            liegt: false,
            dreh: 0.,
            schwenk: (Vector3::ZERO, 0.),
            karrenblick: f32::NAN,
            gruss: 0.,
            wechselzeit: 1.,
            umgriff: None,
            blende: 0.,
            hoch: [0.; 2],
            dritte: None,
            laterne: None,
            gurtlampe: None,
            fackel: None,
            reif: None,
            flamme: None,
            rand: None,
            verdeckt: None,
            ballen: None,
            tracht: tracht.clone(),
            umziehen: 0.,
            stockt: 0.,
            laterne_mit: None,
            neu: None,
            clip: String::new(),
            krug: false,
            folge: (Haltung::Stehen, m.id),
            hub: 0.,
            haelt: String::new(),
            ruhe: None,
            vorher: p,
            jetzt: p,
            blick: [m.blick; 2],
            seit: 0.,
            sichtbar: true,
            dach: None,
            neigt: 0.,
            tempo: -1.,
            lage: None,
            steht: None,
            offen: 0.,
            frisch: true,
            fuesse,
            greifer: None,
            versaeumt: 0.,
            zeigt: false,
            nach: None,
            fahrt: 0.,
            schrittfrequenz: 1.,
            erscheint: false,
            zum_stamm: Vector3::ZERO,
            drin: m.drin,
            gang: None,
            ausguck: None,
        })
    }
    /// After a leap in time everybody stands where the rules have them, without the way there.
    pub fn nachholen(&mut self, welt: &Welt, haeuser: &Haeuser) {
        for m in &welt.leute {
            if let Some(f) = self.figuren.get_mut(&m.id) {
                (f.gang, f.drin, f.ausguck) = (None, m.drin, None);
                // The same up on a tower.
                f.lage = f.lage.filter(|_| welt.auf_ausguck(m).is_none());
            }
        }
        (0..2).for_each(|_| self.schritt(welt, haeuser));
    }
    /// After each step of the rules: remember where everybody was.
    pub fn schritt(&mut self, welt: &Welt, haeuser: &Haeuser) {
        self.betten(welt, haeuser);
        // The rules think in squares of a metre and cut the corners of round things. Nobody's feet end up in the shaft of a well.
        let brunnen: Vec<_> = welt.bauten.iter().filter(|b| b.art == Art::Marktplatz && b.fertig()).map(|b| (b.ort, 1.75)).chain([(regeln::hof::PLATZ, 1.5)]).collect();
        for m in &welt.leute {
            if let Some(f) = self.figuren.get_mut(&m.id) {
                f.vorher = f.jetzt;
                let mut o = m.ort;
                if m.tot().is_none() && m.haltung != Haltung::Schoepfen {
                    for &(b, r) in &brunnen {
                        let d = regeln::abstand(o, b);
                        let war = Vector2::new(f.vorher.x - b[0], f.vorher.z - b[1]);
                        let rand = f.sichtbar && (0.3..r + 0.3).contains(&war.length());
                        if d < r && (d > 0.3 || rand) {
                            // Pushed close past its middle one would change sides at a leap: round it on foot.
                            let (soll, alt) = ((o[0] - b[0]).atan2(o[1] - b[1]), war.x.atan2(war.y));
                            let bogen = (soll - alt + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                            let w = if rand { alt + bogen.clamp(-SATZ / r, SATZ / r) } else { soll };
                            o = [b[0] + r * w.sin(), b[1] + r * w.cos()];
                        }
                    }
                }
                // Whom the rules move further than legs carry catches up on foot.
                let weit = regeln::abstand([f.vorher.x, f.vorher.z], o);
                if f.sichtbar && m.tot().is_none() && (SATZ..2.).contains(&weit) {
                    o = [0, 1].map(|i| [f.vorher.x, f.vorher.z][i] + (o[i] - [f.vorher.x, f.vorher.z][i]) * SATZ / weit);
                }
                if m.fuhre == Fuhre::Ochse {
                    o = welt.neben_dem_wagen(m, o);
                }
                let y = if m.fuhre == Fuhre::Ochse && o != m.ort { welt.tritt_hoehe(o) } else { hoehe(welt, haeuser, m) };
                f.jetzt = Vector3::new(o[0], y, o[1]);
                // In a crowd the way out changes sides from step to step. Shoulders do not follow every twitch.
                let d = (m.blick - f.blick[1] + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                let traege = m.haltung != Haltung::Tanzen && m.fuhre == Fuhre::Hand && m.gegner.is_none() && m.bahre.is_none() && m.tot().is_none() && d.abs() < 1.2;
                f.blick = [f.blick[1], if traege { f.blick[1] + d * 0.45 } else { m.blick }];
                f.hoch = [f.hoch[1], m.bahre.as_ref().map_or(0., |b| b.hub)];
                // Out of the door: nobody saw where they were before.
                if (f.jetzt - f.vorher).length_squared() > 4. || !f.sichtbar {
                    f.vorher = f.jetzt;
                }
            }
        }
    }
    /// Turns the heads of those near enough to be seen doing it.
    pub fn schauen(&mut self, welt: &Welt, auge: Vector3, dt: f32) {
        let _p = landschaft::profil::teil("Blicke");
        self.blicke.zeige(welt, &self.figuren, auge, dt);
    }
    pub fn zeige(&mut self, welt: &Welt, haeuser: &Haeuser, anteil: f32, nacht: f32, tempo: f32, dt: f32, blut: bool, feld: &Blickfeld) {
        let mut vor = landschaft::profil::strecke();
        self.schlaege.clear();
        let rammt = welt.ramme().is_some_and(|r| r.1 > 1);
        self.rammtakt = if rammt { (self.rammtakt + dt * tempo) % crate::wehr::TAKT } else { 0. };
        self.anheben = if rammt { (self.anheben + dt * tempo).min(0.28) } else { 0. };
        self.betten_zeigen(welt, anteil, blut);
        let horn = welt.alarm();
        self.alarm = (self.alarm + if horn { dt } else { -dt } * 2.5).clamp(0., 1.);
        let leer = Clip::default();
        self.gleichschritt(welt);
        let da: std::collections::HashSet<u32> = welt.leute.iter().map(|m| m.id).collect();
        self.figuren.retain(|id, f| {
            let bleibt = da.contains(id);
            if !bleibt {
                f.knoten.queue_free();
            }
            bleibt
        });
        let handel = handelspaare(welt);
        for ort in self.liegendes.zeige(dt * tempo) {
            self.schlaege.push(Schlag { was: "klirrt", ort, blick: 0. });
        }
        let paare = tanzpaare(welt);
        self.fackeln.waehle(welt, nacht > 0.02, dt * tempo);
        self.feuer.clear();
        self.duelle(welt, anteil, dt * tempo);
        let traeger = welt.lasttraeger();
        // What the stories put into hands and on heads.
        let huete: Vec<u32> = welt.requisiten.iter().filter_map(|r| if let Bei::Kopf(id) = r.bei { Some(id) } else { None }).collect();
        let lasten: HashMap<u32, (Zutat, Trage)> =
            welt.requisiten.iter().filter_map(|r| if let Bei::Hand(id) = r.bei { Some((id, (r.was, trage(r.was)))) } else { None }).collect();
        let schlaefer = welt.vorfall.iter().filter(|v| v.was == Sache::Schlafwandler).map(|v| v.mensch);
        let im_hemd: Vec<u32> = schlaefer.chain(welt.szene.iter().filter(|s| s.nr == 12).map(|s| s.mensch)).collect();
        (self.traegt, self.anteil) = ([None; 2], anteil);
        self.rammbalken = crate::wehr::rammbalken(welt, self.ramme(), self.rammtakt, self.anheben);
        // On the first day of winter the whole village wants its cape: one after the other.
        let mut umgezogen = false;
        if self.baenke.as_ref().is_none_or(|(t, _)| *t != welt.takt) {
            self.baenke = Some((welt.takt, welt.sitzbaenke()));
        }
        let sitzen: Vec<_> = welt.leute.iter().filter(|m| m.haltung == Haltung::Sitzen && m.wer != Wer::Kind && m.drin.is_none()).map(|m| (m.id, m.ort)).collect();
        let mut tueren: Vec<_> = self.figuren.iter().filter_map(|(id, f)| f.gang.as_ref().map(|g| g.stand(*id))).collect();
        vor.bis("L Vorarbeit");
        let mut uhr = landschaft::profil::strecke();
        for m in &welt.leute {
            landschaft::atem::atme();
            uhr.bis("L Schleife");
            let ersatz = self.figuren.get_mut(&m.id).and_then(|f| match f.auf_dem_turm(m, welt, haeuser, dt * tempo) {
                Hoch::Nein => f.schwelle(m, haeuser, anteil, dt * tempo, feld, &mut tueren, None),
                Hoch::Herunter(spur) => f.schwelle(m, haeuser, anteil, dt * tempo, feld, &mut tueren, Some(spur)),
                Hoch::Drin(id) => {
                    let drin = m.anders(|x| x.drin = Some(id));
                    f.schwelle(&drin, haeuser, anteil, dt * tempo, feld, &mut tueren, None).or(Some(drin))
                }
                Hoch::Da(da) => Some(da),
            });
            let m = ersatz.as_ref().unwrap_or(m);
            // Grapes are no good of their own: they are carried like hops, and `waehle` puts the right basket into the arms.
            let last = handlast(m).or_else(|| m.traubenkorb().map(|_| regeln::Ware::Hopfen));
            let beladen = last.map(|w| m.anders(|x| x.aufnehmen(w, 1)));
            let m = beladen.as_ref().unwrap_or(m);
            uhr.bis("L Schwelle");
            let tracht = self.tracht(welt, m, &huete, &im_hemd);
            self.umkleiden(m, &tracht, dt, &mut umgezogen);
            if !self.figuren.contains_key(&m.id) {
                let Some(mut f) = self.figur(m, &tracht) else { continue };
                f.jetzt.y = hoehe(welt, haeuser, m);
                f.vorher = f.jetzt;
                // Whoever is on a tower when the village is opened is up there already.
                f.auf_dem_turm(m, welt, haeuser, 0.);
                self.figuren.insert(m.id, f);
            }
            uhr.bis("L Tracht");
            let f = self.figuren.get_mut(&m.id).unwrap();
            if !f.sichtbar(m, welt, blut) {
                continue;
            }
            let paarplatz = paare.get(&m.id).filter(|_| f.gang.is_none());
            let (mut p, mut blick) = f.ort(m, welt, haeuser, anteil, paarplatz, self.staemme.get(&m.id), dt * tempo);
            let eigen = m.fuhre == Fuhre::Hand
                && m.gegner.is_none()
                && m.tot().is_none()
                && m.bahre.is_none()
                && m.hoch <= 0.
                && paarplatz.is_none()
                && f.ausguck.is_none()
                && f.versatz.ort == Vector3::ZERO
                && !regeln::rammzug::an_der_ramme(m)
                && !Welt::oben(m)
                && !matches!(m.plan().front(), Some(Tun::Steig(..)));
            f.folge_nach(
                &mut p,
                &mut blick,
                if !eigen {
                    0.025
                } else if f.gang.as_ref().is_some_and(|g| !g.draussen()) {
                    0.06
                } else {
                    TRAEGE
                },
                m.tot().is_some(),
                dt * tempo,
            );
            let mut liegt = 0.;
            if m.tot().is_some() {
                liegt = gefecht::lage(f, m, welt, haeuser, blut, anteil, &mut p, &mut blick);
            }
            let wand = matches!(m.plan().front(), Some(Tun::Steig(..)));
            let neigt = f.neigt;
            let oben = if Welt::oben(m) && m.hoch <= 0. && !wand { klettern(f, m, welt, haeuser, dt * tempo) } else { Oben::Nein };
            if let (Some(g), true) = (&f.dach, oben != Oben::Nein) {
                (p, blick) = (g.ort, g.blick);
            } else {
                f.dach = None;
                f.neigt = match m.plan().front() {
                    // The ladder on a wall leans less than the one on a roof.
                    Some(Tun::Steig(z, auf)) => {
                        let d = regeln::abstand(*z, m.ort);
                        let ziel = if *auf { welt.gang_y(*z) } else { welt.land.y(*z) };
                        if d > 0.15 { 72f32.to_radians() - (ziel - p.y).abs().atan2(d) } else { f.neigt }
                    }
                    _ => liegt,
                };
            }
            // Behind the door of the tower it is the door that says where he is.
            if let Some(l) = f.ausguck.as_ref().filter(|_| f.gang.is_none()).and_then(|a| a.lage(haeuser)) {
                (p, blick) = (l.0, l.1);
                f.neigt = if f.lage.is_some() { neigt + (l.2 - neigt).clamp(-0.6 * dt * tempo, 0.6 * dt * tempo) } else { l.2 };
                f.nach = Some((p, blick));
            }
            f.an_der_bank(m, welt, &self.baenke.as_ref().unwrap().1, &mut p, &mut blick, anteil);
            if welt.reitet(m.id) {
                f.reite(&mut p, dt * tempo);
            }
            f.lage = Some((p, blick, f.neigt));
            if let Some(k) = traeger.iter().position(|t| *t == Some(m.id)) {
                self.stellt[k] = welt.leiter_steigt(m, [p.x, p.z], m.seit - (1. - anteil) * regeln::SCHRITT);
            }
            let laedt = traeger.iter().position(|t| *t == Some(m.id)).filter(|_| m.gegner.is_none() && matches!(m.haltung, Haltung::Gehen | Haltung::Rennen | Haltung::Stehen));
            uhr.bis("L Ort");
            // A lantern reaches further than the one who carries it.
            let zeigt = f.frisch || laedt.is_some() || feld.sieht(p, if f.laterne.is_some() || f.gurtlampe.is_some() { 9. } else { 2. }, 260.) || feld.reihum(m.id);
            f.zeigt = zeigt;
            let regt = zeigt && (f.frisch || laedt.is_some() || feld.regt(m.id, p, 1.7));
            if zeigt {
                f.stufen.stelle(p.distance_to(feld.auge));
            } else if m.gegner.is_none() && m.tot().is_none() && m.haltung != Haltung::Ramme && !feld.nebenbei(m.id) {
                // Behind the eye the hands go on as well, for one hears them. A few times a second is enough for that.
                f.versaeumt += dt;
                continue;
            }
            let dt = dt + std::mem::take(&mut f.versaeumt);
            f.stelle(m, (p, blick), dt * tempo);
            uhr.bis("L Knoten stellen");
            f.trieft.zeige(&mut f.stufen, self.regen - self.schnee, dt * tempo, || m.drin.is_none() && haeuser.dach(welt, m.ort) == 0.);
            f.blutig.zeige(&mut f.stufen, m, blut, self.regen, dt * tempo);
            if f.folge.0 != m.haltung {
                f.folge = (m.haltung, f.folge.1 + 1);
            }
            uhr.bis("L Nass und Blut");
            let traegt_licht = self.fackeln.hat(m.id);
            let u = Umstand {
                blut,
                nass: self.nass,
                schippt: self.schneedecke && m.haltung == Haltung::Fegen && m.drin.is_none() && haeuser.dach(welt, m.ort) == 0.,
                paarplatz,
                laedt: laedt.is_some(),
                fackel: traegt_licht.is_some(),
                last: lasten.get(&m.id),
                beladen: beladen.is_some(),
                ..Umstand::neu(m, welt, oben, nacht, &sitzen, (&mut f.stockt, &mut f.laterne_mit), dt * tempo)
            };
            f.krug = hat_krug(f.krug, m, &u);
            f.gruss = (f.gruss - dt).max(0.);
            let zuletzt = f.haelt.clone();
            let (clip, mut haelt) = if f.pferd.is_some() { (format!("{}_stehen", u.art), "") } else { waehle(f, m, &u, &self.buch, &zuletzt) };
            // Over the parapet nobody keeps an arrow on the string, it would go through the wood.
            if f.ausguck.is_some() && haelt == "pfeil" {
                haelt = "";
            }
            uhr.bis("L Wahl");
            if m.tot().is_some() && am_gurt(&f.haelt) && f.ding.is_visible() && !f.clip.is_empty() {
                self.liegendes.faellt(welt, &mut self.wurzel, &f.ding, &f.haelt, m);
                f.ding.hide();
                if f.ding2.is_visible() && self.buch.clips.get(&f.clip).and_then(|c| c.zusatz.as_ref()).is_some_and(|z| z.geraet == "schild" || z.geraet == "bogen") {
                    self.liegendes.faellt(welt, &mut self.wurzel, &f.ding2, "schild", m);
                    f.ding2.hide();
                }
            }
            let clip_neu = clip != f.clip;
            if clip_neu {
                f.beginne(m, welt, clip, &self.buch, paarplatz, laedt.is_some());
            }
            let c = self.buch.clips.get(&f.clip).unwrap_or(&leer);
            // The very same item changes hands at the contact frame.
            if m.haltung == Haltung::Verkaufen {
                if let Some(s) = welt.staende.iter().find(|s| s.da && s.wer == Some(m.id)) {
                    haelt = verkaufsware(s.ware);
                }
            }
            if let Some(&(zeit, ware)) = handel.get(&m.id) {
                let ziel = zeit.min(c.dauer - 0.01);
                if (f.seit - ziel).abs() > 0.12 {
                    f.spieler.seek(ziel as f64);
                    f.seit = ziel;
                    (f.offen, f.frisch) = (0., true);
                }
                if m.haltung == Haltung::Verkaufen || zeit >= 2.38 {
                    haelt = if (m.haltung == Haltung::Kaufen) == (zeit >= 2.38) { ware.map(verkaufsware).unwrap_or("apfel") } else { "" };
                }
            }
            uhr.bis("L Beginne");
            let frei = paarplatz.is_some() || wand || oben != Oben::Nein;
            let lauf = f.lauf(m, welt, c, handel.get(&m.id), frei, u.tritt, eigen);
            let takt = if m.haltung == Haltung::Ramme && f.clip.contains("_rammen") {
                Some(self.rammtakt)
            } else if f.clip.ends_with("_hinsetzen") && m.haltung == Haltung::Hinsetzen || f.clip.ends_with("_aufstehen") && m.haltung == Haltung::Aufstehen {
                Some(regeln::sitz::phase(m, anteil) * c.dauer)
            } else {
                gefecht::zeit(m, c, anteil, blut, &f.clip).or_else(|| gefecht::griff(m, c, anteil, &f.clip, welt))
            };
            let am_karren = m.haltung == Haltung::Stehen && f.clip.ends_with("_kippen");
            if am_karren && f.seit > 0. {
                f.seit = 0.;
                f.spieler.seek(0.);
            }
            // Also while turning round before the first step: the buckets do not go down once more.
            let haelt_eimer = m.eimer() && !matches!(m.haltung, Haltung::Ablegen | Haltung::Giessen) && ["_eimer_ab", "_giessen"].iter().any(|x| f.clip.ends_with(x));
            let wartet = haelt_eimer || am_karren;
            // Down in a hurry, and hands and feet still find every rung.
            let lauf = if wand { lauf * f.ausguck.as_ref().map_or(1., |a| a.eile) } else { lauf };
            let lauf = if wartet || takt.is_some_and(|t| t >= 0.32) { 0. } else { lauf };
            if f.tempo != lauf * tempo {
                f.tempo = lauf * tempo;
            }
            let alt = f.seit;
            if m.tot().is_some() && m.leben() <= 0. && !f.liegt && (0.84..2.).contains(&(m.seit + anteil * regeln::SCHRITT)) {
                f.liegt = true;
                self.schlaege.push(Schlag { was: "sturz", ort: p - Vector3::new(blick.sin(), 0., blick.cos()) * 0.7, blick });
            }
            if let Some(t) = takt {
                f.seit = t;
                // The clock of the rules sets the place, but the blend from the last clip runs on its own:
                // step back and play up to it, or whoever falls unseen stands there for good.
                f.offen += dt * tempo;
                if regt {
                    f.offen = f.offen.min(t);
                    f.spieler.seek_ex((t - f.offen) as f64).update(f.offen <= 0.).done();
                }
            } else {
                f.seit += dt * lauf * tempo;
            }
            uhr.bis("L Lauf und Takt");
            f.treffer(m, welt, c, alt, (p, blick), self.staemme.get(&m.id), traegt_licht.is_some(), &mut self.schlaege);
            if u.dienst || !f.wehrzeug.is_empty() {
                f.wehrzeug(m, &u, c, haelt, dt * tempo);
            }
            uhr.bis("L Treffer");
            f.zweite_hand(m, welt, c, clip_neu, haelt, u.bauernwehr);
            let am_gurt = f.leuchte(m, &u, c, (p, blick), nacht, self.alarm, traegt_licht, &mut self.fackeln, &mut self.feuer, dt * tempo);
            uhr.bis("L Hände und Licht");
            f.ballen(m);
            let uebernommen = lasten.contains_key(&m.id) || laedt.is_some() || handel.contains_key(&m.id);
            f.greife(m, welt, haeuser, haelt, c, clip_neu, uebernommen, blick, dt * tempo, &self.ruhe);
            f.baulast(m, haelt);
            if takt.is_none() {
                f.offen += dt * f.tempo;
                if f.hinkt != 0. {
                    // The contact clock must limp along with the animation.
                    let versatz = dt * f.tempo * (0.06 + 0.42 * f.hinkt);
                    f.offen += versatz;
                    f.seit += versatz;
                }
            }
            uhr.bis("L Greifen");
            let nah = f.pferd.is_none() && f.setze_fuesse(m, &u, haeuser, feld, p, wand, dt * tempo);
            uhr.bis("L Füße setzen");
            f.packt_an(m, welt, dt * tempo, self.rammbalken);
            if (regt || zeigt && f.frisch) && (f.offen != 0. || f.frisch || nah && f.fuesse.bind().dt > 0.) {
                crate::formen::regen(&mut f.spieler, &mut f.gestell, f.offen);
                (f.offen, f.frisch) = (0., false);
            }
            uhr.bis("L Haltung rechnen");
            if am_gurt && zeigt {
                f.gurtlampe_schwingt(m, c);
            }
            let reif = !horn && crate::reif::hat(m, !haelt.is_empty() || f.dritte.is_some() || lasten.contains_key(&m.id)) && oben == Oben::Nein && !wand && paarplatz.is_none();
            if reif && zeigt && f.reif.is_none() {
                f.reif = Some(crate::reif::Reif::neu(&mut f.knoten));
            } else if !reif && let Some(r) = f.reif.take() {
                if horn || m.zuflucht().is_some() {
                    r.fallen_lassen(welt);
                } else {
                    r.weg();
                }
            }
            if zeigt && let Some(r) = &mut f.reif {
                let i = f.gestell.find_bone(&format!("{}_hand_r", u.art));
                if i >= 0 {
                    r.stelle(f.gestell.get_bone_global_pose(i).origin, m, dt * tempo);
                }
            }
            if let Some(k) = laedt {
                f.ding.hide();
                let t = f.ding.get_global_transform();
                self.traegt[k] = Some(t * Transform3D::new(Basis::IDENTITY, Vector3::new(-0.015, -0.1, -0.1)));
            }
            if m.haltung == Haltung::Schuss && f.ding.is_visible() == (f.seit > LOSLASSEN) {
                f.ding.set_visible(f.seit <= LOSLASSEN);
            }
            f.spanne(zeigt && c.zusatz.as_ref().is_some_and(|z| z.geraet == "bogen"), m.haltung == Haltung::Schuss);
            uhr.bis("L Reste");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::durchnaesst;
    #[test]
    fn kleider_werden_nass_und_trocknen() {
        let lang = |n: f32, wird: bool, sekunden: usize| (0..sekunden).fold(n, |n, _| durchnaesst(Some(n), wird, 1., 1.));
        assert!((0.3..0.5).contains(&lang(0., true, 10)));
        assert!(lang(0., true, 26) == 1. && lang(1., false, 35) > 0.4 && lang(1., false, 72) == 0.);
        assert!(durchnaesst(None, true, 1., 0.) == 1. && durchnaesst(None, false, 1., 0.) == 0.);
        // Snow counts below zero and melts away the same.
        assert!(durchnaesst(None, true, -1., 0.) == -1. && durchnaesst(Some(-0.5), false, 0., 20.) > -0.3 && lang(-1., false, 72) == 0.);
    }
}

impl Figur {
    /// Bundled goods follow the first layer through lifting, walking and putting down.
    fn baulast(&mut self, m: &Mensch, haelt: &str) {
        let last = m.traegt().or_else(|| match m.plan().front() {
            Some(Tun::Tu(Haltung::Heben, _, Wirkung::Nimm(_, w, n))) if m.haltung == Haltung::Heben => Some((*w, *n)),
            _ => None,
        });
        for (i, lage) in self.lagen.iter_mut().enumerate() {
            let k = i as u16 + 1;
            let (bild, versatz) = match (m.fuhre, last, haelt) {
                (Fuhre::Hand, Some((Ware::Stamm, n)), "stamm") if n > k => ("stamm", if k == 1 { Vector3::UP * 0.26 } else { Vector3::new(-0.225, 0.13, 0.) }),
                (Fuhre::Hand, Some((Ware::Stein, n)), "stein") if n > k => ("stein", Vector3::UP * (0.225 * k as f32)),
                (Fuhre::Hand, Some((Ware::Bretter, n)), "tragbretter") if n > 2 * k => (if n == 2 * k + 1 { "tragbrett" } else { "tragbretter" }, Vector3::UP * (0.10 * k as f32)),
                _ => {
                    if let Some(z) = lage.as_mut().filter(|z| z.is_visible()) {
                        z.hide();
                    }
                    continue;
                }
            };
            let z = lage.get_or_insert_with(|| {
                let z = MeshInstance3D::new_alloc();
                sicht(&z, 0., 90.);
                self.ding.add_child(&z);
                z
            });
            if let Some(mesh) = geraet(bild)
                && z.get_mesh().is_none_or(|x| x.instance_id() != mesh.instance_id())
            {
                z.set_mesh(&mesh);
                z.set_position(versatz);
            }
            z.set_transparency(self.ding.get_transparency());
            z.show();
        }
    }
}
