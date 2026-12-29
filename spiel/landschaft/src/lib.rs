//! Geometry and weather in metres, independent of the simulation clock's speed.
use godot::classes::{Camera3D, Shader, ShaderMaterial, Texture2D};
use godot::prelude::*;
use regeln::Welt;

pub mod atem;
mod beet;
mod boden;
mod form;
pub mod fugen;
mod gelaende;
pub mod hopfen;
pub mod karte;
mod korn;
mod kraut;
pub mod licht;
pub mod linse;
mod luft;
mod netz;
mod obst;
mod pfade;
pub mod profil;
pub mod ruhe;
mod strasse;
mod streuobst;
mod strich;
pub mod vorab;
mod wald;
pub mod wein;
pub use wald::GRENZEN;
pub mod wind;
pub use gelaende::draussen;
pub use licht::Wetter;
pub use wald::{baumhoehe, festtanne, holzdicke, maibirke};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Belag {
    Hof,
    /// The same, but round: inside the wall of the castle.
    Burghof,
    /// Around a house, where feet and drops from the eaves leave little of the turf.
    Saum,
    Acker,
    Beet,
    Weide,
    Markt,
    Bruch,
    /// The lane behind a wall. It leaves a brook its bed.
    Gasse,
    /// Grass as everywhere, but no bush and no boulder.
    Grab,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Flaeche {
    pub ort: [f32; 2],
    pub dreh: f32,
    pub mass: [f32; 2],
    pub art: Belag,
}
impl Flaeche {
    /// The same plot, whatever has grown on it.
    fn wo(&self, f: &Self) -> bool {
        self.ort == f.ort && self.mass == f.mass && self.dreh == f.dreh && std::mem::discriminant(&self.art) == std::mem::discriminant(&f.art)
    }
}

pub struct Landschaft {
    /// How far off lies what the camera looks at.
    pub blickweite: f32,
    licht: licht::Licht,
    windweg: wind::Weg,
    luft: luft::Luft,
    boden: boden::Boden,
    wald: wald::Wald,
    kraut: kraut::Kraut,
    korn: korn::Korn,
    beete: beet::Beete,
    hopfen: hopfen::Hopfen,
    hopfenorte: Vec<hopfen::Ort>,
    reben: wein::Reben,
    weinberge: Vec<wein::Ort>,
    streuobst: streuobst::Streuobst,
    flaechen: Vec<Flaeche>,
    stege: Vec<Flaeche>,
    tennen: Vec<Flaeche>,
    ladehof: Option<Flaeche>,
    neu: bool,
    belegung: bool,
}
impl Landschaft {
    /// `himmel_steht` comes as soon as sun and sky are there and nothing else.
    pub fn neu(eltern: &mut Gd<Node3D>, welt: &Welt, himmel_steht: impl FnOnce()) -> Self {
        fn lade<T>(name: &'static str, tu: impl FnOnce() -> T) -> T {
            let _p = profil::lade(name);
            tu()
        }
        let licht = lade("Licht", || licht::Licht::neu(eltern, welt));
        let mut gruppe = |name: &str| {
            let mut k = Node3D::new_alloc();
            k.set_name(name);
            eltern.add_child(&k);
            k
        };
        himmel_steht();
        let mut wiese = gruppe("Kraut");
        let mut boden = lade("Boden", || boden::Boden::neu(&mut gruppe("Boden"), welt));
        let saat = lade("Saat", || kraut::Saat::neu(welt, &boden));
        let wald = lade("Wald", || wald::Wald::neu(&mut gruppe("Wald"), welt));
        let korn = lade("Korn", || korn::Korn::neu(eltern, &boden));
        let beete = lade("Beete", || beet::Beete::neu(eltern, &boden));
        let hopfen = lade("Hopfen", || hopfen::Hopfen::neu(eltern, &boden));
        let reben = lade("Reben", || wein::Reben::neu(eltern, &boden));
        let streuobst = lade("Streuobst", || streuobst::Streuobst::neu(eltern, &boden));
        // Last of all: until then it is sown.
        let kraut = lade("Kraut", || kraut::Kraut::neu(&mut wiese, &welt.land, &mut boden, saat));
        Self {
            luft: luft::Luft::neu(eltern, welt, &boden.daecher()),
            licht,
            windweg: Default::default(),
            boden,
            wald,
            kraut,
            korn,
            beete,
            hopfen,
            hopfenorte: vec![],
            reben,
            weinberge: vec![],
            streuobst,
            flaechen: vec![],
            stege: vec![],
            blickweite: 0.,
            tennen: vec![],
            ladehof: None,
            neu: false,
            belegung: false,
        }
    }
    /// `zeit`: where this picture stands between the last two steps of the rules.
    pub fn zeige(&mut self, welt: &Welt, zeit: f64, kamera: &Gd<Camera3D>, dt: f32) {
        if karte::Gegend::von(&welt.land) != self.boden.gegend() {
            // Another game has been opened, and its land is still being built.
            return;
        }
        let p = profil::teil("Land ebnen");
        let ebnen = self.boden.ebnen(&welt.land);
        if let Some(a) = &ebnen {
            self.kraut.ebnen(&welt.land, a);
        }
        drop(p);
        let auge = kamera.get_global_position();
        let boden = welt.land.y([auge.x, auge.z]);
        self.licht.ankere(kamera, boden);
        self.licht.zeige(welt, zeit, auge.y - boden, self.blickweite);
        self.licht.himmel(kamera, self.boden.gegend());
        self.windweg.weiter(self.licht.wetter.wind, dt);
        self.luft.zeige(welt, auge, self.licht.niederschlag, &self.licht.wetter, self.wald.gefaellt(), self.wald.obst());
        self.boden.licht(&self.licht);
        let stege = welt.bauten.iter().filter(|b| b.art == regeln::Art::Fischer).map(|b| Flaeche { ort: b.ort, mass: b.art.plan().mass, dreh: b.dreh, art: Belag::Hof });
        if !self.stege.iter().copied().eq(stege.clone()) {
            self.stege.clear();
            self.stege.extend(stege);
            self.kraut.am_steg(&self.stege);
            self.belegung = true;
        }
        let tennen = welt.bauten.iter().filter_map(|b| b.tenne.as_ref()?.ort).map(|(ort, dreh)| Flaeche { ort, dreh, mass: [4.6, 3.8], art: Belag::Hof });
        if !self.tennen.iter().copied().eq(tennen.clone()) {
            self.tennen.clear();
            self.tennen.extend(tennen);
            self.kraut.an_der_tenne(&self.tennen);
        }
        let ladehof = welt.ladehof().map(|(ort, dreh, mass)| Flaeche { ort, dreh, mass, art: Belag::Hof });
        if self.ladehof != ladehof {
            self.ladehof = ladehof;
            self.kraut.am_ladeplatz(self.ladehof.as_slice());
        }
        if self.belegung {
            self.boden.flaechen(&self.flaechen, &self.stege);
            self.belegung = false;
        }
        if self.neu {
            self.kraut.felder(&self.flaechen);
            self.neu = false;
        }
        let p = profil::teil("Land Felder");
        self.kraut.zeige(&welt.land, &self.boden, auge);
        self.kraut.weiter(&welt.land);
        self.kraut.frost(welt.eis.dick);
        self.kraut.verschneit(self.licht.wetter.schnee);
        self.korn.zeige(welt, ebnen.as_ref(), dt);
        let [x, z] = self.licht.wetter.wind;
        self.beete.zeige(welt, ebnen.as_ref(), x.hypot(z), dt);
        self.hopfen.zeige(welt, &self.hopfenorte, ebnen.is_some(), dt);
        self.reben.zeige(welt, &self.weinberge, ebnen.is_some(), dt);
        self.streuobst.zeige(&welt.land, welt.uhr(), auge, self.wald.obst());
        drop(p);
        let p = profil::teil("Land Wald");
        let gerodet = self.wald.zeige(welt, kamera, dt, welt.jahresgang(), &self.licht, ebnen.as_ref());
        drop(p);
        let _p = profil::teil("Land Boden");
        self.boden.zeige(welt, auge, &gerodet, self.licht.wetter.schnee, self.licht.schnitt());
    }
    /// Where a boat lies nothing else does.
    pub fn boot(&mut self, ort: [f32; 2], dreh: f32, mass: [f32; 2]) {
        self.kraut.am_boot(Flaeche { ort, dreh, mass, art: Belag::Hof });
    }
    /// Young trees on their way into the ground, see `Wald::setzlinge`.
    pub fn setzlinge(&mut self, welt: &Welt, auge: Vector3, junge: &[(Transform3D, regeln::Baum)]) {
        self.wald.setzlinge(welt.jahresgang(), auge, junge);
    }
    pub fn flaechen(&mut self, flaechen: &[Flaeche]) {
        if self.flaechen != flaechen {
            self.belegung |= self.flaechen.len() != flaechen.len() || self.flaechen.iter().zip(flaechen).any(|(a, b)| !a.wo(b));
            self.flaechen.clear();
            self.flaechen.extend_from_slice(flaechen);
            self.neu = true;
        }
    }
    /// Nothing is being drawn beside the game any more.
    /// The trunk at this height over the ground: its middle and half its thickness.
    pub fn stamm(&self, land: &regeln::Land, b: &regeln::Baum, hoch: f32) -> (Vector3, f32) {
        self.wald.stamm(land, b, hoch)
    }
    /// The trees within `weit` metres, of the wood and in the gardens: where they stand, how far their boughs reach and up to what height.
    pub fn kronen(&self, welt: &Welt, mitte: [f32; 2], weit: f32) -> Vec<([f32; 2], f32, f32)> {
        self.wald.kronen(welt, mitte, weit)
    }
    /// The fruit trees that bear, and which house each belongs to.
    pub fn obst(&self) -> &[(u32, regeln::Ort)] {
        self.wald.obst()
    }
    /// Where hops grow just now: gardens and the walls of brew houses.
    pub fn hopfen(&mut self, orte: Vec<hopfen::Ort>) {
        self.hopfenorte = orte;
    }
    /// Every vineyard that is laid out.
    pub fn weinberge(&mut self, orte: Vec<wein::Ort>) {
        self.weinberge = orte;
    }
    pub fn ruht(&self) -> bool {
        !self.neu && !self.belegung && self.boden.ruht() && self.kraut.ruht()
    }
    pub fn hochbauten(&mut self, orte: Vec<([f32; 2], f32)>) {
        self.boden.hochbauten(orte);
    }
    pub fn gluehen(&mut self, an: bool) {
        self.licht.gluehen(an);
    }
    /// Tries another value of the light, for tuning it by eye.
    pub fn stelle(&mut self, name: &str, wert: f32) {
        match name {
            // The sky so many seconds later, while everything else stands still.
            "x_sonne" => return self.licht.voraus = wert as f64,
            "x_weich" => self.licht.weich = wert,
            "x_raster" => self.licht.raster(wert > 0.),
            "x_abstand" => self.licht.abstand(wert),
            _ => (),
        }
        self.licht.schalte(name, wert > 0.);
        self.licht.nochmal();
    }
    /// The way to the sun, at night to the moon.
    pub fn sonne(&self) -> Vector3 {
        self.licht.richtung
    }
    pub fn blitz(&mut self, woher: Vector3, hell: Vector3) {
        self.licht.blitz(woher, hell);
    }
    /// Lets the weather stand still while the clock runs on, None lets it go again.
    pub fn halte_wetter(&mut self, welt: Option<&Welt>) {
        self.licht.halte(welt);
    }
    /// The fields and beds stand at once as they are now, instead of growing there.
    pub fn neu_bestellt(&mut self) {
        self.korn.sofort();
        self.beete.sofort();
        self.hopfen.sofort();
        self.reben.sofort();
    }
    /// Changes the weather by hand, for pictures.
    pub fn zwinge(&mut self, wie: impl FnOnce(&mut licht::Zwang)) {
        wie(&mut self.licht.zwang);
        self.licht.nochmal();
    }
    pub fn wetterzeit(&self, welt: &Welt) -> f64 {
        self.licht.wetterzeit(welt)
    }
    /// Rain or snow coming down just now, 0 to 1.
    pub fn fallend(&self) -> f32 {
        self.licht.niederschlag
    }
    /// How light it is: 0 at night, 1 by day.
    pub fn tag(&self) -> f32 {
        self.licht.tag
    }
    pub fn wetter(&self) -> Wetter {
        self.licht.wetter
    }
    /// How hard it blows at this place just now, gusts and all.
    pub fn brise(&self, p: [f32; 2]) -> f32 {
        let [x, z] = self.licht.wetter.wind;
        x.hypot(z) * (0.6 + 0.8 * self.windweg.stoss(p))
    }
}

fn stoff(name: &str, bilder: &[&str]) -> Gd<ShaderMaterial> {
    let mut m = ShaderMaterial::new_gd();
    m.set_shader(&load::<Shader>(&format!("res://natur/{name}.gdshader")));
    for bild in bilder {
        m.set_shader_parameter(*bild, &load::<Texture2D>(&format!("res://natur/{bild}.png")).to_variant());
    }
    m
}

/// The form is the one actually drawn, including the birches and the dead trees by the water.
#[derive(Clone, Copy)]
pub enum Bewuchs {
    Baum(usize, bool),
    Duerr,
    Stumpf,
    Busch,
    Fels,
}
impl Landschaft {
    pub fn gewaechse(&self, w: &Welt, nah: impl Fn([f32; 2], f32) -> bool, mut zeig: impl FnMut(Vector3, crate::Bewuchs, f32, f32)) {
        self.wald.baeume_am_strahl(&w.land, &nah, &mut zeig);
        self.kraut.am_strahl(&nah, &mut zeig);
    }
    pub fn gartenreihen(&self, w: &Welt, nah: impl Fn([f32; 2], f32) -> bool, zeig: impl FnMut(Transform3D, Option<&'static str>)) {
        self.beete.reihen(w, nah, zeig);
    }
}
