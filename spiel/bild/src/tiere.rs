//! Beasts. They belong to the picture, not to the rules, but each has its reasons:
//! hunger, rest, shyness, curiosity, and the evening that calls them home.
use crate::blickfeld::Blickfeld;
use crate::formen::sicht;
use crate::haeuser::nachbarn::{haus, mit_vieh};
use crate::leute::Schlag;
use crate::merk::Merken as _;
use godot::classes::animation::LoopMode;
use godot::classes::animation_mixer::AnimationCallbackModeProcess;
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::*;
use godot::prelude::*;
use regeln::gespann::Schirr;
use regeln::leute::{Fuhre, Haltung, Mensch, Rolle, Tun, Wer, Wirkung};
use regeln::natur::Natur;
use regeln::{Art, Ort, Ware, Welt, abstand};
use std::collections::HashMap;

mod ausweichen;
mod bestand;
mod futter;
mod gast;
mod gespann;
mod kraehe;
mod namen;
mod platz;
mod sorte;
#[cfg(werkzeug)]
pub(crate) mod tierprobe;
mod vieh;
mod vorlagen;
mod wege;
mod wesen;
mod zuflucht;
use futter::*;
pub use gespann::{HEUWEIT, rastet};
use sorte::*;
pub use vorlagen::vergiss;
use vorlagen::*;
use wege::*;
pub use zuflucht::unruhe;
use zuflucht::*;

struct Tier {
    hunger: Hunger,
    napf: Option<Gd<MeshInstance3D>>,
    /// Seconds into the current flight, landing or hop. Zero when resting.
    flug: f32,
    sorte: Sorte,
    wuchs: Wuchs,
    /// The house it belongs to, 0 for the wild ones.
    heim: u32,
    knoten: Gd<Node3D>,
    spieler: Gd<AnimationPlayer>,
    gestell: Gd<Skeleton3D>,
    ort: Ort,
    hoch: f32,
    /// Seconds of blending between two poses.
    sinkt: f32,
    blick: f32,
    ziel: Option<Ort>,
    flattert: bool,
    eilig: bool,
    clip: &'static str,
    /// Seconds until it thinks again.
    noch: f32,
    schreck: f32,
    sichtbar: bool,
    groesse: f32,
    lage: Option<(Vector3, f32)>,
    steht: Option<(Vector3, f32)>,
    /// Nose up on the way up, nose down on the way down.
    neigt: f32,
    /// Where it last asked, the ground there, and the step of a house.
    grund: Option<(Ort, f32, Option<f32>)>,
    /// How far the movement is behind, and whether it must show now.
    offen: f32,
    frisch: bool,
    nr: u32,
    /// Metres a second just now: it sets out and slows down like a body with weight.
    v: f32,
    /// How fast it turns, whichever way, radians a second.
    dreht: f32,
    /// Last free step or the shove within the flock, in metres per second.
    stoss: Ort,
    /// How long it has been pushing against something that will not move.
    stockt: f32,
    /// Drawn in this picture.
    zeigt: bool,
    fuesse: Gd<crate::standfuss::Standfuss>,
    /// How thick its coat was drawn last.
    wolle: f32,
    /// Seconds until it is on its feet.
    steif: f32,
    /// Seconds until it dares to come out again, and until it minds a noise again. How long it has listened.
    bang: f32,
    taub: f32,
    horcht: f32,
    /// Where it stands at night, for those without a house.
    lager: Option<Ort>,
    /// How high the bough is it sits on, and the one it flies to.
    ast: f32,
    wipfel: Option<(Ort, f32)>,
    /// Nobody keeps it any more: it goes in, or as soon as nobody looks.
    scheidet: bool,
    /// A longer way it has made up its mind about, the last bit first.
    anreise: Vec<Ort>,
    /// The rest of the way round what stands between it and where it wants to be, the end first. Asked for anew at every metre it was
    /// searched for anew as well, and in the evening the whole village goes home.
    umweg: Vec<Ort>,
}
pub struct Tiere {
    nachbarn: ausweichen::Nachbarn,
    wolle: Vec<(u32, u32, Ort, Ort)>,
    wurzel: Gd<Node3D>,
    vorlagen: HashMap<(Sorte, Wuchs), Gd<Node3D>>,
    /// Where the mothers are, for the young.
    muetter: Vec<(u32, Sorte, Ort)>,
    herde: Vec<Tier>,
    /// Oxen in front of a cart, by who leads them.
    zug: HashMap<u32, Tier>,
    /// Those in a story, by their number there. The rules lead them.
    gaeste: HashMap<u32, Tier>,
    /// The bull and the calves, and who has him on the rope.
    rinder: HashMap<u32, Tier>,
    am_strick: Option<u32>,
    /// Shared, for whoever lives also changes the rest of us meanwhile.
    mauern: std::rc::Rc<Mauern>,
    los: u64,
    /// Metres a second for which each gait is drawn.
    gaenge: HashMap<(Sorte, &'static str), f32>,
    /// Where the nose is, seen from the bone of the head.
    nasen: HashMap<(Sorte, Wuchs), Vector3>,
    gezaehlt: usize,
    takt: f32,
    gefahren: Vec<Gefahr>,
    wetter: Wetter,
    /// Whoever still has to be found a place, one after the other: each looks over half the yard, and all at once were twenty milliseconds.
    fehlen: Vec<(u32, Sorte, u32)>,
    /// The village stands, from now on whoever is new comes from somewhere.
    da: bool,
}
impl Tier {
    /// The coat of a sheep grows through the year and is off after the shears.
    fn scheren(&mut self, welt: &Welt) {
        if self.sorte != Sorte::Schaf || self.wuchs == Wuchs::Jung {
            return;
        }
        let Some(b) = haus(welt, self.heim) else { return };
        let dick = welt.wolle(b, self.nr);
        if (dick - self.wolle).abs() < 0.02 {
            return;
        }
        self.wolle = dick;
        for x in self.knoten.find_children_ex("*").type_("MeshInstance3D").owned(false).done().iter_shared() {
            x.cast::<MeshInstance3D>().set_instance_shader_parameter("wolle", &(0.06 * dick - 0.028).to_variant());
        }
    }
    fn bewege(&mut self, dt: f32, zeigt: bool) {
        self.offen += dt;
        if zeigt && (self.offen != 0. || self.frisch || self.fuesse.is_active() && self.fuesse.bind().dt > 0.) {
            crate::formen::regen(&mut self.spieler, &mut self.gestell, self.offen);
            (self.offen, self.frisch) = (0., false);
        }
    }
}
impl Tier {
    /// The next bit of the way there. As long as it keeps to the last one that one goes on.
    fn naechster(&mut self, ziel: Ort, frei: impl Fn(Ort) -> bool) -> Option<Ort> {
        let weiter = self.umweg.first().is_some_and(|z| abstand(*z, ziel) < 0.3) && self.umweg.last().is_some_and(|n| abstand(*n, self.ort) < 1.6 && frei(*n));
        if !weiter {
            self.umweg = futterweg(self.ort, ziel, frei);
        }
        self.umweg.pop()
    }
    fn ruhetakt(&self) -> f32 {
        (0.92 + 0.03 * (self.nr % 5) as f32) / self.groesse.sqrt()
    }
    /// How fast the feet go round while the body turns, metres a second.
    fn schwung(&self) -> f32 {
        // Two legs are close together, four are a body apart.
        let weit = if matches!(self.sorte, Sorte::Huhn | Sorte::Kraehe) { 0.1 } else { 0.42 };
        self.dreht.min(4.) * weit * self.sorte.hoch() * self.groesse
    }
    /// Four legs go with the slope: the back lies along the ground under it.
    fn neige(&mut self, welt: &Welt, p: Vector3, eben: bool, feld: &Blickfeld, zeit: f32) -> Basis {
        let soll =
            if eben || self.sorte.hoch() < 0.5 && self.sorte != Sorte::Katze || matches!(self.sorte, Sorte::Kraehe) || !feld.alle && p.distance_squared_to(feld.auge) > 90. * 90. {
                0.
            } else {
                let l = 0.42 * self.sorte.hoch() * self.groesse;
                let (s, c) = self.blick.sin_cos();
                let y = |k: f32| welt.boden_hoehe([p.x + k * s, p.z + k * c]);
                ((y(l) - y(-l)) / (2. * l)).atan().clamp(-0.5, 0.5)
            };
        self.neigt += (soll - self.neigt) * if self.frisch { 1. } else { 1. - (-7. * zeit).exp() };
        let b = Basis::from_axis_angle(Vector3::UP, self.blick) * Basis::from_axis_angle(Vector3::RIGHT, -self.neigt);
        self.fuesse.bind_mut().eben = b.col_b();
        b
    }
    /// Feet stay where they are set down, as far as an eye can follow them.
    fn tritt(&mut self, welt: &Welt, feld: &Blickfeld, dt: f32) {
        let nah = self.zeigt && (feld.alle || self.knoten.get_position().distance_squared_to(feld.auge) < 24. * 24.);
        if self.fuesse.is_active() != nah {
            self.fuesse.set_active(nah);
            self.fuesse.bind_mut().vergiss();
        }
        if nah {
            let regt = self.v + self.schwung();
            let mut b = self.fuesse.bind_mut();
            b.an = self.hoch <= 0. && !kraehe::luft(self.clip) && !matches!(self.clip, "liegen" | "huepfen" | "geschoren_werden" | "fliehen");
            b.loest = matches!(self.clip, "liegen" | "geschoren_werden");
            b.geht = matches!(self.clip, "gehen" | "ziehen" | "traben" | "rennen" | "flattern") && regt > 0.35 * self.sorte.tempo().0;
            b.dt += dt;
            let o = self.knoten.get_position();
            // On the step of a house it stands level.
            let stufe = self.grund.and_then(|g| g.2).is_some();
            // The small ones take the stepping stones.
            let klein = self.sorte.hoch() < 0.7;
            // The broad road height fades before the last ring of market stones.
            let markt = (self.sorte == Sorte::Ochse).then(|| welt.bauten.iter().find(|m| m.art == Art::Marktplatz && m.fertig() && abstand(m.ort, self.ort) < 13.)).flatten();
            b.auf(
                |p| {
                    if stufe {
                        o.y
                    } else if klein {
                        welt.tritt_hoehe(p)
                    } else if let Some(m) = markt {
                        welt.boden_hoehe(p).max(welt.land.y(p) + zimmerei::markttritt(m.lokal(p)))
                    } else {
                        welt.boden_hoehe(p)
                    }
                },
                o,
                false,
            );
        }
    }
}
impl Tiere {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Tiere");
        eltern.add_child(&wurzel);
        Self {
            gaenge: gaenge(),
            nasen: nasen(),
            gaeste: HashMap::new(),
            rinder: HashMap::new(),
            am_strick: None,
            wolle: vec![],
            wurzel,
            vorlagen: VORLAGEN.with_borrow(Clone::clone).unwrap_or_else(|| {
                let v = vorlagen();
                VORLAGEN.set(Some(v.clone()));
                v
            }),
            muetter: vec![],
            nachbarn: Default::default(),
            mauern: Default::default(),
            herde: vec![],
            zug: HashMap::new(),
            los: 0x9e37_79b9_7f4a_7c15,
            gezaehlt: 0,
            takt: 0.,
            fehlen: vec![],
            gefahren: vec![],
            wetter: Wetter::default(),
            da: false,
        }
    }
    fn z(&mut self) -> f32 {
        self.los ^= self.los << 13;
        self.los ^= self.los >> 7;
        self.los ^= self.los << 17;
        (self.los >> 40) as f32 / (1u64 << 24) as f32
    }
    fn tier(&mut self, sorte: Sorte, hof: Option<Art>, heim: u32, nr: u32, ort: Ort) -> Option<Tier> {
        let wuchs = if sorte == Sorte::Hund { Wuchs::hund(heim, nr) } else { Wuchs::von(sorte, hof, nr) };
        self.tier_als(sorte, wuchs, heim, nr, ort)
    }
    fn tier_als(&mut self, sorte: Sorte, wuchs: Wuchs, heim: u32, nr: u32, ort: Ort) -> Option<Tier> {
        let k = self.vorlagen.get(&(sorte, wuchs))?.duplicate_node();
        // The same beast keeps its colour from day to day.
        let los = heim.wrapping_mul(2_654_435_761).wrapping_add(nr.wrapping_mul(40_503)) >> 7;
        let [fell, zeichnung] = faerbung(sorte, wuchs, los);
        for x in k.find_children_ex("*").type_("MeshInstance3D").owned(false).done().iter_shared() {
            let mut x = x.cast::<MeshInstance3D>();
            x.set_instance_shader_parameter("fell", &Vector3::from_array(fell).to_variant());
            x.set_instance_shader_parameter("zeichnung", &Vector3::from_array(zeichnung).to_variant());
            x.set_instance_shader_parameter("wer", &((los % 97) as f32).to_variant());
            x.set_instance_shader_parameter("scheck", &scheck(sorte, wuchs, los).to_variant());
        }
        let spieler = k.find_children_ex("*").type_("AnimationPlayer").owned(false).done().iter_shared().next()?.cast::<AnimationPlayer>();
        let gestell = k.find_children_ex("*").type_("Skeleton3D").owned(false).done().iter_shared().next()?.cast::<Skeleton3D>();
        // No two of a flock are the same size.
        let g = 0.9 + 0.2 * self.z();
        let groesse = if sorte == Sorte::Ochse { 1. } else { g } * wuchs.mass(sorte);
        self.wurzel.add_child(&k);
        let mut fuesse = crate::standfuss::Standfuss::new_alloc();
        if let Some(g) = k.find_children_ex("*").type_("Skeleton3D").owned(false).done().iter_shared().next() {
            let mut g = g.cast::<Skeleton3D>();
            fuesse.bind_mut().beine(&g);
            g.add_child(&fuesse);
        }
        fuesse.set_active(false);
        Some(Tier {
            hunger: Hunger::neu(sorte, heim, nr),
            napf: None,
            flug: 0.,
            sorte,
            wuchs,
            heim,
            knoten: k,
            spieler,
            gestell,
            ort,
            hoch: 0.,
            sinkt: 0.,
            blick: self.z() * 6.3,
            ziel: None,
            flattert: false,
            eilig: false,
            clip: "",
            noch: self.z() * 2.,
            schreck: 0.,
            sichtbar: true,
            groesse,
            lage: None,
            steht: None,
            neigt: 0.,
            grund: None,
            offen: 0.,
            frisch: true,
            nr,
            v: 0.,
            dreht: 0.,
            stoss: [0.; 2],
            stockt: 0.,
            zeigt: false,
            fuesse,
            wolle: f32::NAN,
            steif: 0.,
            bang: 0.,
            taub: 0.,
            horcht: 0.,
            lager: None,
            ast: 0.,
            wipfel: None,
            scheidet: false,
            anreise: vec![],
            umweg: vec![],
        })
    }
    /// Every beast on its feet, and what they have done.
    pub fn laeufer(&mut self, mut f: impl FnMut(crate::abdruck::Laeufer, &[(Vector3, f32)])) {
        for t in self.herde.iter_mut().chain(self.zug.values_mut()).chain(self.rinder.values_mut()).chain(self.gaeste.values_mut()) {
            let Some((ort, blick)) = t.lage.filter(|_| t.sichtbar && t.hoch <= 0.) else { continue };
            let (sohle, gross) = t.sorte.sohle();
            let genau = t.fuesse.is_active();
            let tritte = if genau { std::mem::take(&mut t.fuesse.bind_mut().tritte) } else { vec![] };
            f(crate::abdruck::Laeufer { wer: t.knoten.instance_id().to_i64() as u64, sohle, gross: gross * t.groesse, ort, blick, genau }, &tritte);
        }
    }
    /// For recorded games: everybody gets hungry now, and where one of a kind is, best while it eats.
    pub fn hungrig(&mut self) {
        for t in &mut self.herde {
            (t.hunger.wert, t.hunger.pause) = (1., 0.);
        }
    }
    /// Kind, home, place, height over the ground and whether it shows, for the search for faults.
    #[cfg(werkzeug)]
    pub fn lagen(&self) -> impl Iterator<Item = (&'static str, u32, Ort, f32, bool)> + '_ {
        self.herde.iter().chain(self.zug.values()).map(|t| (t.sorte.name(), t.heim, t.ort, t.knoten.get_position().y, t.sichtbar))
    }
    /// One of every breed in a row, for a picture.
    #[cfg(werkzeug)]
    pub fn hunde_zeigen(&mut self, welt: &Welt, von: Ort, dreh: f32) {
        for (i, w) in [Wuchs::Gross, Wuchs::Rasse(0), Wuchs::Rasse(1), Wuchs::Rasse(2), Wuchs::Rasse(3)].into_iter().enumerate() {
            for (k, clip) in ["stehen", "sitzen"].into_iter().enumerate() {
                let (vor, quer) = (k as f32 * 1.5, i as f32 * 1.15 - 2.3);
                let o = [von[0] + dreh.cos() * quer - dreh.sin() * vor, von[1] - dreh.sin() * quer - dreh.cos() * vor];
                let Some(mut t) = self.tier_als(Sorte::Hund, w, 7 + (k * 5 + i) as u32 * 131, 0, o) else { continue };
                t.knoten.set_position(Vector3::new(o[0], welt.land.y(o), o[1]));
                t.knoten.set_rotation(Vector3::UP * (dreh + 0.7 + 0.2 * i as f32));
                t.knoten.set_scale(Vector3::ONE * t.groesse);
                t.spieler.play_ex().name(clip).done();
                t.spieler.advance(0.6);
            }
        }
    }
    /// Those close to the eye, for gliedmass.rs.
    #[cfg(werkzeug)]
    pub fn leiber(&self, auge: Option<Vector3>) -> Vec<crate::gliedmass::Leib> {
        let nah = |t: &&Tier| t.sichtbar && t.zeigt && !t.clip.is_empty() && t.hoch <= 0. && auge.is_none_or(|a| t.knoten.get_position().distance_to(a) < 26.);
        self.herde
            .iter()
            .chain(self.zug.values())
            .chain(self.rinder.values())
            .filter(nah)
            .filter_map(|t| {
                let gestell = t.knoten.find_children_ex("*").type_("Skeleton3D").owned(false).done().iter_shared().next()?.cast::<Skeleton3D>();
                Some(crate::gliedmass::Leib {
                    id: t.knoten.instance_id().to_i64() as u64,
                    name: format!("{} {} von {}", t.sorte.name(), t.nr, t.heim),
                    clip: format!("{}_{}", t.sorte.name(), t.clip),
                    tut: format!("Ziel {:.1?}{}", t.ziel, if t.eilig { " eilig" } else { "" }),
                    gestell,
                    dinge: vec![],
                    wurzel: t.knoten.get_global_transform(),
                })
            })
            .collect()
    }
    /// Every nose near the eye that breathes, the way it points, and how large its owner is.
    pub fn nasen(&self, auge: Vector3, weit: f32) -> impl Iterator<Item = (u32, Vector3, Vector3, f32)> + '_ {
        let alle = self.herde.iter().chain(self.zug.values()).chain(self.rinder.values());
        alle.filter(move |t| t.sichtbar && t.zeigt && t.knoten.get_position().distance_squared_to(auge) < weit * weit).filter_map(|t| {
            let nase = self.nasen.get(&(t.sorte, t.wuchs)).or(self.nasen.get(&(t.sorte, Wuchs::Gross)))?;
            let i = t.gestell.find_bone(&format!("{}_head", t.sorte.name()));
            let kopf = t.gestell.get_global_transform() * t.gestell.get_bone_global_pose(i);
            let ort = kopf * *nase;
            Some((t.heim.wrapping_mul(5).wrapping_add(t.nr), ort, crate::formen::richtung(kopf.basis * *nase, Vector3::BACK), t.sorte.hoch() * t.groesse))
        })
    }
    pub fn finde(&self, sorte: &str, nach: Ort) -> Option<(Ort, f32)> {
        let frisst = |t: &Tier| matches!(t.clip, "fressen" | "picken" | "grasen");
        let v = self.herde.iter().chain(self.rinder.values()).filter(|t| t.sorte.name() == sorte);
        v.min_by(|a, b| (abstand(a.ort, nach) + !frisst(a) as u8 as f32 * 500.).total_cmp(&(abstand(b.ort, nach) + !frisst(b) as u8 as f32 * 500.))).map(|t| (t.ort, t.blick))
    }
    /// Whoever of this kind is nearest, whatever it does.
    pub fn naechstes(&self, sorte: &str, nach: Ort) -> Option<Ort> {
        self.herde.iter().chain(self.rinder.values()).filter(|t| t.sorte.name() == sorte).map(|t| t.ort).min_by(|a, b| abstand(*a, nach).total_cmp(&abstand(*b, nach)))
    }
    pub fn zeige(&mut self, welt: &Welt, haeuser: &crate::haeuser::Haeuser, feld: &Blickfeld, tempo: f32, dt: f32, menschen: &mut crate::leute::Leute) {
        self.ausgespannt(welt);
        self.takt -= dt;
        let n = mit_vieh(welt).filter(|b| b.fertig()).count() + welt.haushalte.len() * 1000;
        if n != self.gezaehlt || self.takt < 0. {
            (self.gezaehlt, self.takt) = (n, 4.);
            let _p = landschaft::profil::teil("Tiere zählen");
            self.zaehle(welt);
            if !self.da {
                while let Some(wer) = self.fehlen.pop() {
                    self.kommt(welt, feld, wer);
                }
            }
            self.da = true;
        } else if let Some(wer) = self.fehlen.pop() {
            let _p = landschaft::profil::teil("Tiere kommt");
            self.kommt(welt, feld, wer);
        }
        self.gespanne(welt, feld, tempo, dt);
        self.vieh(welt, feld, tempo, dt);
        self.nachbarn.merke(welt, menschen, self.herde.iter().chain(self.zug.values()).chain(self.rinder.values()).chain(self.gaeste.values()));
        crate::heil::mit(self, |s| &mut s.herde, |s, herde| s.treibe(herde, welt, haeuser, feld, tempo, dt, &mut menschen.schlaege));
    }
    /// The herd is taken out meanwhile, for each of them also looks at the others.
    #[allow(clippy::too_many_arguments)]
    fn treibe(&mut self, herde: &mut Vec<Tier>, welt: &Welt, haeuser: &crate::haeuser::Haeuser, feld: &Blickfeld, tempo: f32, dt: f32, schlaege: &mut Vec<Schlag>) {
        let auge = feld.auge;
        self.wetter = Wetter::von(welt);
        self.gefahren = gefahren(welt);
        let mut leute: Vec<(Ort, f32, Wer, u32, bool)> = welt
            .leute
            .iter()
            .filter(|m| m.drin.is_none() && m.tot().is_none())
            .map(|m| (m.ort, m.tempo, m.wer, m.haushalt, matches!(m.rolle, Rolle::Raeuber(_) | Rolle::Haendler(_))))
            .collect();
        Self::vieh_leute(welt, &mut leute);
        let zeit = dt * tempo;
        if let Some(m) = std::rc::Rc::get_mut(&mut self.mauern) {
            m.merke(welt);
            m.hof.merke(welt, haeuser);
        }
        // Where the flock stands or is heading: wool needs room.
        self.wolle.clear();
        self.wolle.extend(herde.iter().filter(|t| t.sorte == Sorte::Schaf).map(|t| (t.heim, t.nr, t.ort, t.ziel.unwrap_or(t.ort))));
        self.muetter.clear();
        self.muetter.extend(herde.iter().filter(|t| t.nr == 1).map(|t| (t.heim, t.sorte, t.ort)));
        let schub = schub(herde, &leute);
        // The flock goes first so even a late-moving sheep cannot step into the dog.
        for frei in [false, true] {
            for (i, t) in herde.iter_mut().enumerate().filter(|(_, t)| t.sorte.frei() == frei) {
                let fern = Vector3::new(t.ort[0], 1., t.ort[1]).distance_to(auge);
                // Hens sleep in their house, pigs too, and the cat waits in the kitchen for better weather.
                let nacht = zieht_sich_zurueck(t.sorte, self.wetter) || t.bang > 0. || t.scheidet && schluepft(t.sorte);
                let drin = nacht && schluepft(t.sorte) && t.ziel.is_none() && t.noch > 100.;
                let da = !drin && (feld.alle || fern < if matches!(t.sorte, Sorte::Huhn | Sorte::Katze | Sorte::Kraehe) { 80. } else { 160. });
                if da != t.sichtbar {
                    t.sichtbar = da;
                    t.knoten.set_visible(da);
                    t.frisch = true;
                    if da && !t.clip.is_empty() { t.spieler.play() } else { t.spieler.pause() }
                }
                let (von, sah) = (t.ort, t.blick);
                if !frei {
                    let (soll, kurz) = (schub[i].unwrap_or([0.; 2]), zeit.min(0.1));
                    t.stoss = [0, 1].map(|k| t.stoss[k] + (soll[k] - t.stoss[k]) * (1. - (-7. * kurz).exp()));
                    if t.stoss[0].hypot(t.stoss[1]) > 0.02 {
                        let p = [t.ort[0] + t.stoss[0] * kurz, t.ort[1] + t.stoss[1] * kurz];
                        if tritt(welt, &self.mauern, t, p) {
                            t.ort = p;
                        }
                    }
                }
                t.hunger.zeit(t.sorte, zeit);
                if !nacht && t.noch > 100. {
                    t.noch = 0.;
                }
                t.scheren(welt);
                let schur = (t.sorte == Sorte::Schaf).then(|| haus(welt, t.heim)).flatten().filter(|b| b.reif > 0 && t.nr == u32::from(b.reif - 1) % 6);
                if let Some(b) = schur {
                    t.hunger.platz = None;
                    t.hunger.weg.clear();
                    let (_, ziel) = b.werk().unwrap();
                    let schert = welt.leute.iter().any(|m| m.arbeit == Some(t.heim) && m.haltung == regeln::Haltung::Scheren && m.traegt().is_none());
                    if schert || abstand(t.ort, ziel) < 0.14 || t.lage.is_none() {
                        t.ort = ziel;
                        t.blick = b.dreh + std::f32::consts::FRAC_PI_2;
                        t.ziel = None;
                        t.noch = 0.;
                        let clip = if schert && t.spieler.has_animation("geschoren_werden") { "geschoren_werden" } else { "stehen" };
                        self.stelle(t, clip);
                    } else {
                        t.ziel = Some(ziel);
                        self.lebe(t, welt, haeuser, &leute, nacht, zeit, schlaege, true);
                    }
                } else {
                    self.lebe(t, welt, haeuser, &leute, nacht, zeit, schlaege, false);
                }
                if !t.sichtbar {
                    if t.sorte.frei() {
                        t.lage = None;
                    }
                    continue;
                }
                if t.clip.is_empty() {
                    // Pick a resting pose while waiting for the first decision.
                    t.clip = if matches!(t.sorte, Sorte::Kraehe | Sorte::Katze) { "sitzen" } else { "stehen" };
                    t.spieler.play_ex().name(t.clip).done();
                }
                if t.sorte.frei() {
                    let will = abstand(t.ort, von);
                    self.nachbarn.weiche(t, &self.mauern.hof, welt, von, sah, zeit);
                    if will > 0.1 * zeit && abstand(t.ort, von) < will * 0.35 {
                        t.stockt += zeit;
                    } else {
                        t.stockt = 0.;
                    }
                    // A barrel may have been put down since the path was chosen.
                    if t.stockt > 0.28 {
                        t.umweg.clear();
                        t.hunger.weg.clear();
                        t.hunger.platz = None;
                        t.hunger.pause = 3.;
                        (t.ziel, t.eilig, t.noch, t.stockt, t.v) = (None, false, 0.7, 0., 0.);
                        self.stelle(t, "stehen");
                    }
                } else if t.hoch <= 0. {
                    self.nachbarn.stand(t);
                }
                let klettert = matches!(t.sorte, Sorte::Huhn | Sorte::Hund | Sorte::Katze | Sorte::Schwein);
                // Whoever stays where it is asks now and then what it stands on, whoever walks each time.
                if t.grund.is_none_or(|g| g.0 != t.ort) || feld.reihum(t.heim * 5 + t.nr) {
                    let y = if t.sorte.hoch() < 0.7 { welt.tritt_hoehe(t.ort) } else { welt.boden_hoehe(t.ort) };
                    let stufe = if klettert { crate::tuer::stufe(welt, haeuser, t.ort) } else { None };
                    t.grund = Some((t.ort, y, stufe));
                }
                let (_, y, stufe) = t.grund.unwrap();
                let mut y = y + t.hoch;
                if t.hoch <= 0. && klettert {
                    y = stufe.map_or(y, |s| y.max(s));
                    // From step to step in a hop, not in a jerk.
                    y = t.lage.map_or(y, |l| if (l.0.y - y).abs() < 1.6 { y.clamp(l.0.y - 2.5 * zeit, l.0.y + 2.5 * zeit) } else { y });
                }
                let p = Vector3::new(t.ort[0], y, t.ort[1]);
                t.lage = Some((p, t.blick));
                let zeigt = t.frisch || feld.sieht(p, 1.6, 260.) || feld.reihum(t.heim * 5 + t.nr);
                t.zeigt = zeigt;
                if zeigt && t.steht != t.lage {
                    t.steht = t.lage;
                    let b = t.neige(welt, p, t.hoch > 0. || stufe.is_some(), feld, zeit);
                    t.knoten.set_transform(Transform3D::new(b * Basis::from_scale(Vector3::ONE * t.groesse), p));
                }
                // Match measured ground speed, including size and slowing into a turn.
                let schritt = self.gaenge.get(&(t.sorte, t.clip)).copied().unwrap_or(0.);
                if zeit > 0. {
                    let dreh = (t.blick - sah + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                    t.dreht += (dreh.abs() / zeit - t.dreht) * (1. - (-10. * zeit).exp());
                }
                let takt = if t.clip == "huepfen" {
                    // Both feet take off together, on the same clock as the distance in am_boden.
                    tempo
                } else if schritt > 0. && dt > 0. {
                    // In an arc the outer feet go further than the body: more steps, and shorter ones on the inside.
                    let rueck = t.sorte == Sorte::Ochse && (t.ort[0] - von[0]) * t.blick.sin() + (t.ort[1] - von[1]) * t.blick.cos() < 0.;
                    (abstand(von, t.ort) / dt * if rueck { -1. } else { 1. } + t.schwung() * tempo) / (t.groesse * schritt)
                } else if t.sorte == Sorte::Kraehe {
                    tempo
                } else {
                    tempo * t.ruhetakt()
                };
                t.tritt(welt, feld, zeit);
                t.bewege(takt * dt, zeigt && (t.frisch || feld.regt(t.heim * 5 + t.nr, p, t.sorte.hoch() * t.groesse)));
            }
        }
    }
    fn stelle(&mut self, t: &mut Tier, clip: &'static str) {
        if t.clip == clip {
            return;
        }
        if t.spieler.has_animation(clip) {
            const GAENGE: [&str; 5] = ["gehen", "ziehen", "traben", "rennen", "flattern"];
            let takt = GAENGE.contains(&t.clip).then(|| t.spieler.get_current_animation_position() / t.spieler.get_current_animation_length().max(0.01));
            let weich = if t.clip.is_empty() { 0. } else { t.sorte.uebergang(t.clip, clip) };
            t.spieler.play_ex().name(clip).custom_blend(weich as f64).done();
            t.sinkt = weich;
            t.steif = if t.sorte == Sorte::Ochse && t.clip == "liegen" { weich } else { 0. };
            (t.offen, t.frisch) = (0., true);
            if GAENGE.contains(&clip) {
                // From gait to gait the same foot goes on.
                if let Some(takt) = takt {
                    let l = t.spieler.get_current_animation_length();
                    t.spieler.seek(takt * l);
                }
            } else if !kraehe::luft(clip) && !matches!(clip, "huepfen" | "fliehen") {
                let l = t.spieler.get_current_animation_length();
                t.spieler.seek(self.z() as f64 * l * 0.9);
            }
            if !t.sichtbar {
                t.spieler.pause();
            }
        }
        t.clip = clip;
    }
}
