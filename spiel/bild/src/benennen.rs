//! The ray through the cursor ends at the ground or the first roof. Keep only the nearest object on it.
use crate::*;
use regeln::hof::Zeug;
use zimmerei::Zier;

pub type Name = (rat::Zeichen, String);
pub fn wort(was: &str, bild: &'static str) -> Name {
    let ordner = match bild {
        "tuch" | "stamm" | "brennholz" | "bretter" | "kohl" | "stein" | "fisch" | "bier" | "korn" | "wolle" => "ware",
        "brunnenhaus" | "wohnhaus" | "weide" | "weg" | "lager" | "bauernhof" | "stadtkirche" | "burg" | "marktplatz" => "bau",
        _ => "knopf",
    };
    ((ordner, bild.into()), was.into())
}
pub fn ware(w: Ware, n: u16) -> Name {
    let was = match w {
        Ware::Brennholz => "Holzstapel",
        Ware::Stamm if n > 1 => "Holzstapel",
        Ware::Bretter if n > 1 => "Bretterstapel",
        _ => w.name(),
    };
    (rat::warenbild(w), format!("{was} · {n}"))
}

/// Dragging stops when the button is released, but the camera can still be gliding.
pub fn steht(k: &kamera::Kamera) -> bool {
    let (a, b) = (k.ist, k.soll);
    let rand = a.weit * 0.003;
    (a.x - b.x).abs() <= rand && (a.z - b.z).abs() <= rand && (a.weit - b.weit).abs() <= rand && (a.dreh - b.dreh).abs() < 0.003 && (a.neig - b.neig).abs() < 0.003
}
#[derive(Default)]
pub struct Hinweis {
    name: Option<Name>,
    seit: f32,
    maus: Vector2,
}
impl Hinweis {
    pub fn klick(&mut self, maus: Vector2, name: Option<Name>) {
        *self = Self { name, seit: f32::MIN, maus };
    }
    pub fn ruht(&mut self, maus: Vector2, zeit: f32, name: Option<Name>) {
        let gleich = self.name.as_ref().zip(name.as_ref()).is_some_and(|((a, alt), (b, neu))| a == b && alt.split(" · ").next() == neu.split(" · ").next());
        if !gleich || self.maus.distance_squared_to(maus) > 16. {
            self.seit = zeit;
            self.maus = maus;
        }
        self.name = name;
    }
    pub fn wartet(&self) -> bool {
        self.name.is_some()
    }
    pub fn hand(&self, zeit: f32) -> Option<tafel::Hand> {
        self.name.as_ref().filter(|_| zeit - self.seit >= 0.25).map(|name| tafel::Hand::Name(name.clone()))
    }
}

pub struct Strahl {
    a: Vector3,
    r: Vector3,
    bis: f32,
    pub familie: Option<u32>,
    name: Option<Name>,
}
impl Strahl {
    pub fn neu(a: Vector3, r: Vector3, bis: f32) -> Self {
        Self { a, r, bis: bis.max(0.), familie: None, name: None }
    }
    pub fn nah(&self, p: Vector3, r: f32) -> bool {
        let v = p - self.a;
        let t = v.dot(self.r).clamp(0., self.bis);
        (v - self.r * t).length_squared() <= r * r
    }
    pub fn kasten(&mut self, t: Transform3D, k: Aabb, name: impl FnOnce() -> Name) {
        let p = t * k.center();
        if !self.nah(p, k.size.length() * 0.55 + 0.2) {
            return;
        }
        // Wares on the rack may be scaled along each local axis.
        let b = t.basis.transposed();
        let q = b.rows.map(|v| v.length_squared().max(1e-8));
        let scale = Vector3::from_array(q);
        let a = (b * (self.a - p)) / scale;
        let d = (b * self.r) / scale;
        let m = k.size * 0.5 + Vector3::splat(0.035);
        let (mut lo, mut hi) = (0f32, self.bis);
        for (x, r, h) in [(a.x, d.x, m.x), (a.y, d.y, m.y), (a.z, d.z, m.z)] {
            if r.abs() < 1e-6 {
                if x.abs() > h {
                    return;
                }
                continue;
            }
            let (u, v) = ((-h - x) / r, (h - x) / r);
            lo = lo.max(u.min(v));
            hi = hi.min(u.max(v));
            if lo >= hi {
                return;
            }
        }
        self.bis = lo;
        self.familie = None;
        self.name = Some(name());
    }
    pub fn zelt(&mut self, lage: Transform3D, mass: [f32; 3], h: Option<&regeln::Haushalt>) {
        let vorher = self.bis;
        self.ding(lage, mass, || match h {
            Some(h) => wort(&format!("Zelt der Familie {}\nVerschwindet, sobald die Familie ein Haus hat", h.name), "wohnhaus"),
            None => wort("Dein Zelt\nWird abgebaut, sobald die Burg steht", "wohnhaus"),
        });
        if self.bis < vorher {
            self.familie = h.map(|h| h.id);
        }
    }
    pub fn ding(&mut self, t: Transform3D, [x, h, z]: [f32; 3], name: impl FnOnce() -> Name) {
        self.kasten(t, Aabb::new(Vector3::new(-x / 2., 0., -z / 2.), Vector3::new(x, h, z)), name);
    }
    fn rund(&mut self, p: Vector3, m: Vector3, name: impl FnOnce() -> Name) {
        let a = (self.a - p) / m;
        let r = self.r / m;
        let b = a.dot(r);
        let d = b * b - r.length_squared() * (a.length_squared() - 1.);
        if d < 0. {
            return;
        }
        let t = (-b - d.sqrt()) / r.length_squared();
        if t >= 0. && t < self.bis {
            self.bis = t;
            self.familie = None;
            self.name = Some(name())
        }
    }
    pub fn vor(self, bis: f32) -> Option<Name> {
        self.name.filter(|_| self.bis < bis)
    }
    pub fn am_menschen(&self, p: Vector3) -> bool {
        // A loose screen-space bound before projecting the head and feet through Godot.
        let v = p - self.a;
        let l = v.dot(self.r);
        (v - self.r * l).length_squared() < (2. + l.abs() * 0.06).powi(2)
    }
    pub fn davor(&self, p: Vector3) -> bool {
        self.name.is_none() || (p - self.a).dot(self.r) < self.bis + 0.45
    }
    pub fn suche(&mut self, w: &Welt, t: &Teile) {
        t.aufbau.benenne(self, w);
        t.brunnen.benenne(self);
        t.lager.benenne(self, w);
        t.hoefe.benenne(self, w);
        t.hoefe.wagen.benenne(self);
        t.haeuser.benenne(self);
        t.tiere.benenne(self);
        t.boote.benenne(self);
        t.eisloecher.benenne(self);
        t.winter.benenne(self, w);
        for g in w.graeber.iter().chain(&w.fremde_graeber).filter(|g| !g.offen || g.tiefe > 0.) {
            self.ding(formen::lage(g.ort, w.land.y(g.ort), w.bauten[0].dreh), [1., if g.offen { 0.1 } else { 0.85 }, 2.1], || zier(Zier::Grabkreuz));
        }
        for f in w.land.orte.fundorte.iter().filter(|f| f.stand != regeln::orte::Fundstand::Verborgen) {
            self.ding(formen::lage(f.ort, w.land.y(f.ort), 0.), [3., 2., 3.], || wort(f.art.name(), "suche"));
        }
        let (a, r) = (self.a, self.r);
        let bis = self.bis;
        let nah = |o: Ort, breite: f32| {
            let (x, z) = (o[0] - a.x, o[1] - a.z);
            let d = ((x * r.x + z * r.z) / (r.x * r.x + r.z * r.z).max(1e-8)).clamp(0., bis);
            (x - d * r.x).abs() <= breite && (z - d * r.z).abs() <= breite
        };
        t.natur.gewaechse(w, nah, |p, art, breit, h| self.pflanze(p, art, breit, h));
        t.natur.gartenreihen(w, nah, |t, art| self.beet(t, art));
    }
    pub fn eisloch(&mut self, p: Vector3, s: f32, offen: bool) {
        self.ding(Transform3D::new(Basis::IDENTITY, p), [s, 0.12, s], || wort(if offen { "Eisloch" } else { "Zugefrorenes Eisloch" }, "fisch"));
    }
    pub fn faehrte(&mut self, von: Ort, nach: Ort, y: impl FnOnce(Ort) -> f32) {
        let (x, z) = (nach[0] - von[0], nach[1] - von[1]);
        let o = [von[0] + 0.5 * x, von[1] + 0.5 * z];
        self.ding(formen::lage(o, y(o) - 0.1, x.atan2(z)), [0.4, 0.25, x.hypot(z)], || wort("Wolfsspur", "schuh"));
    }
    fn beet(&mut self, t: Transform3D, art: Option<&str>) {
        self.ding(t, [0.7, if art.is_some() { 0.48 } else { 0.09 }, 6.], || wort(art.unwrap_or("Beet"), "kohl"));
    }
    fn pflanze(&mut self, p: Vector3, was: landschaft::Bewuchs, breit: f32, h: f32) {
        use landschaft::Bewuchs::*;
        if !self.nah(p, h + breit) || h <= 0. || breit <= 0. {
            return;
        }
        match was {
            Baum(art, reif) => {
                let name = || baum(art, reif);
                self.rund(p + Vector3::UP * h * 0.34, Vector3::new(0.18, h * 0.38, 0.18), name);
                let hoch = if art == 4 { 0.41 } else { 0.32 };
                self.rund(p + Vector3::UP * h * (1. - hoch), Vector3::new(breit, h * hoch, breit), name);
            }
            Stumpf => self.ding(Transform3D::new(Basis::IDENTITY, p), [2. * breit, h, 2. * breit], || wort("Baumstumpf", "stamm")),
            Duerr => self.rund(p + Vector3::UP * h * 0.5, Vector3::new(0.3, h * 0.5, 0.3), || wort("Dürrer Baum", "stamm")),
            Busch | Fels => {
                self.rund(p + Vector3::UP * h * 0.35, Vector3::new(breit, h * 0.65, breit), || if matches!(was, Busch) { wort("Busch", "setzling") } else { wort("Fels", "stein") })
            }
        }
    }
}
fn baum(art: usize, reif: bool) -> Name {
    let was = ["Buche", "Eiche", "Birke", "Kiefer", "Fichte", "Apfelbaum"][art];
    wort(&format!("{was} · {}", if reif { "reif" } else { "jung" }), if reif { "stamm" } else { "setzling" })
}

fn baustelle(b: &regeln::Bau) -> Name {
    (rat::hausbild(b.art), format!("{} · {} %", if b.abriss() { "Abriss" } else { "Baustelle" }, tafel::bauprozent(b.fortschritt())))
}

impl Spiel {
    pub(crate) fn benannt(&self, t: &Teile) -> (Wahl, Option<Name>) {
        let mut name = None;
        let wahl = self.ziel(t, Some(&mut name));
        let w = &self.welt;
        let name = self.truppname(t, wahl).or(name).or_else(|| match wahl {
            Wahl::Bau(id) | Wahl::Nachbar(id) => {
                let b = haeuser::nachbarn::haus(w, id)?;
                if lagerplatz::statt_burg(w, b) {
                    return None;
                }
                let was = if !b.fertig() {
                    return Some(baustelle(b));
                } else if matches!(wahl, Wahl::Nachbar(_)) {
                    let (nr, _) = w.fremder_bau(id)?;
                    format!("{} · {}", texte::bauname(b), w.herrschaft(nr)?.name)
                } else {
                    texte::bauname(b).into()
                };
                Some((rat::hausbild(b.art), was))
            }
            Wahl::Ader(i) => {
                let a = &w.adern[i];
                let was = if a.wissen == regeln::gebiet::Wissen::Sicher { format!("{} · {}", a.was.name(), a.menge) } else { format!("{}?", a.was.name()) };
                Some((rat::warenbild(a.was), was))
            }
            Wahl::Platz(o) => Self::grundname(w, o),
            Wahl::Gebiet(_) => self.unter.and_then(|p| Self::grundname(w, [p.x, p.z])),
            _ => None,
        });
        let wahl = match wahl {
            Wahl::Platz(o) if name.is_some() && !w.land.trampelpfad(o) && !landschaft::karte::Gegend::von(&w.land).feld(o).is_some_and(|i| w.land.belag[i] != 0) => Wahl::Nichts,
            _ => wahl,
        };
        (wahl, name)
    }
    fn truppname(&self, t: &Teile, wahl: Wahl) -> Option<Name> {
        if let Some(v) = t.truppe.faehnchen_bei(&t.kamera.knoten, self.maus) {
            return Some(wort(&format!("Wache · {}", v.len()), "wache"));
        }
        let id = self.rottenzeichen_unter_maus(t).or_else(|| match wahl {
            Wahl::Mensch(id) => self.welt.wer(id)?.rotte,
            _ => None,
        })?;
        let r = self.welt.rotte(id)?;
        let (bild, name) = Self::trupp(r.art, r.leute.len());
        Some((bild, format!("{name} · {}", tafel::rottenwort(r))))
    }
    fn trupp(art: regeln::herrschaft::rotte::Truppenart, zahl: usize) -> Name {
        use regeln::herrschaft::rotte::Truppenart::*;
        let art = match art {
            Wache => "Turmwache",
            Spiess => "Spießträger",
            Bogen => "Bogenschützen",
            Landsturm => "Landsturm",
        };
        wort(&format!("{art} · {zahl}"), "wache")
    }
    fn grundname(w: &Welt, o: Ort) -> Option<Name> {
        if w.feier.as_ref().is_some_and(|f| abstand(f.ort, o) < 6.) {
            return Some(wort("Festplatz", "fest"));
        }
        for (p, n) in
            w.land.orte.weiler.iter().map(|d| (&d.platz, &d.name)).chain(w.land.orte.sitze.iter().filter(|d| d.besitzer != regeln::orte::SPIELER).map(|d| (&d.dorf, &d.name)))
        {
            if abstand(o, p.ort) < p.weit {
                return Some(wort(n, "wohnhaus"));
            }
        }
        if w.land.ist_fels(o) {
            return Some(wort("Fels", "stein"));
        }
        if w.land.y(o) < 0. {
            return Some(wort(if w.eisdicke(o) > 0. { "Eis" } else { "Wasser" }, "fisch"));
        }
        if w.land.trampelpfad(o) {
            return Some(wort("Trampelpfad", "schuh"));
        }
        if landschaft::karte::Gegend::von(&w.land).feld(o).is_some_and(|i| w.land.belag[i] != 0) {
            return Some(wort("Weg", "weg"));
        }
        None
    }
}
/// Captured when the yard is laid out, before the meshes are combined for drawing.
pub struct Hofteil {
    was: Hofart,
    lage: Transform3D,
    kasten: Aabb,
}
#[derive(Clone, Copy)]
enum Hofart {
    Stueck(Zeug),
    Spur(zimmerei::Spur),
}
impl Hofteil {
    pub fn reichweite(&self, mitte: Vector3) -> f32 {
        (self.lage * self.kasten.center()).distance_to(mitte) + self.kasten.size.length() * 0.55 + 0.2
    }
    pub fn spur(was: zimmerei::Spur, lage: Transform3D, bau: &zimmerei::Bau) -> Self {
        Self { was: Hofart::Spur(was), lage, kasten: Self::grenzen(bau) }
    }
    pub fn sichtbar(&self, i: usize, steht: f32, von: f32) -> bool {
        match self.was {
            Hofart::Stueck(_) => steht > i as f32,
            Hofart::Spur(_) => steht > 0.5 * von,
        }
    }
    pub fn neu(was: Zeug, lage: Transform3D, bau: &zimmerei::Bau) -> Self {
        Self { was: Hofart::Stueck(was), lage, kasten: Self::grenzen(bau) }
    }
    fn grenzen(bau: &zimmerei::Bau) -> Aabb {
        let mut punkte = bau.nah.iter().flat_map(|n| &n.ort).map(|p| Vector3::from_array(*p));
        let erste = punkte.next().unwrap_or_default();
        punkte.fold(Aabb::new(erste, Vector3::ZERO), |k, p| k.expand(p))
    }
    pub fn benenne<'a>(&self, r: &mut Strahl, haus: impl FnOnce() -> Option<&'a regeln::Bau>) {
        use Zeug::*;
        let was = match self.was {
            Hofart::Spur(s) => return r.kasten(self.lage, self.kasten, || spur(s)),
            Hofart::Stueck(Brunnen) => return,
            Hofart::Stueck(z) => z,
        };
        r.kasten(self.lage, self.kasten, || match was {
            Holzstoss => haus().filter(|b| b.art == Art::Wohnhaus).map_or_else(|| zier(Zier::Holzstoss), |b| ware(Ware::Brennholz, b.lager()[Ware::Brennholz])),
            Hackklotz => wort("Hackklotz", "stamm"),
            Lattenzaun => wort("Lattenzaun", "bretter"),
            Flechtzaun => wort("Flechtzaun", "bretter"),
            was => zier(crate::hof::zier(was)),
        });
    }
}
pub fn zier(z: Zier) -> Name {
    use Zier::*;
    let (was, bild) = match z {
        Lagerfeuer => ("Lagerfeuer", "brennholz"),
        Sitzstamm => ("Sitzstamm", "stamm"),
        Sitzklotz => ("Sitzklotz", "stamm"),
        Feuerholz => ("Feuerholz", "brennholz"),
        Zelt => ("Zelt", "wohnhaus"),
        Bank => ("Bank", "bretter"),
        Flechtzaun => ("Flechtzaun", "bretter"),
        Bretterstapel => ("Bretterstapel", "bretter"),
        Steinstapel => ("Steinstapel", "stein"),
        Beutehaufen => ("Beute", "truhe"),
        Futterheu => ("Heu", "korn"),
        Feuerkorb | Kaltkorb => ("Feuerkorb", "brennholz"),
        Asche | Grossasche => ("Asche", "brennholz"),
        Marktfaehnchen => ("Marktfahne", "markt"),
        Marktglocke => ("Marktglocke", "markt"),
        Zahltisch => ("Zahltisch", "markt"),
        Zahltruhe => ("Truhe", "truhe"),
        Wiege => ("Wiege", "wohnhaus"),
        Laterne | Standlaterne => ("Laterne", "fest"),
        Fasstisch => ("Fasstisch", "bier"),
        Maibaum => ("Maibaum", "fest"),
        Buehne => ("Bühne", "fest"),
        Lichterkette | Kettenseil => ("Lichterkette", "fest"),
        Grossfeuer => ("Festfeuer", "fest"),
        Kranzpfahl => ("Kranzpfahl", "fest"),
        Erntekrone | Erntekranz => ("Erntekrone", "fest"),
        Erntegaben => ("Erntegaben", "fest"),
        Festtanne => ("Festtanne", "fest"),
        Bude => ("Festbude", "fest"),
        Herrenbanner | Beutebanner => ("Banner", "wache"),
        Fehdebrief => ("Fehdebrief", "wache"),
        Geruest | Turmgeruest | Torgeruest => ("Baugerüst", "bauen"),
        Kran => ("Kran", "bauen"),
        Kalkgrube => ("Kalkgrube", "bauen"),
        Pfahlwerk => ("Pfahlwerk", "bauen"),
        Sandhaufen => ("Sandhaufen", "bauen"),
        Prellstein => ("Prellstein", "stein"),
        Scherben => ("Scherben", "abriss"),
        Asternzuber | Blumenzuber => ("Blumenkübel", "setzling"),
        Tannenzuber => ("Tanne", "setzling"),
        Brunnen | Wasserloch => ("Dorfbrunnen", "brunnenhaus"),
        Zaun | Flechtfeld | Lattenfeld | Lattenzaun | Zaunpfosten => ("Zaun", "bretter"),
        Gatter => ("Gatter", "bretter"),
        Fass => ("Fass", "bier"),
        Kiste => ("Kiste", "truhe"),
        Heuhaufen => ("Heuhaufen", "korn"),
        Holzstoss => ("Holzstapel", "brennholz"),
        Waescheleine => ("Wäscheleine", "tuch"),
        Bienenkorb => ("Bienenbank", "bauernhof"),
        Handkarren => ("Handkarren", "karre"),
        Ochsenkarren => ("Ochsenkarren", "karre"),
        Haendlerwagen => ("Händlerwagen", "karre"),
        Reisewagen => ("Karren", "karre"),
        Ruderboot => ("Fischerboot", "fisch"),
        Grabkreuz => ("Grab", "stadtkirche"),
        Wegweiser => ("Wegweiser", "weg"),
        Bildstock => ("Bildstock", "stadtkirche"),
        Hundehuette => ("Hundehütte", "wohnhaus"),
        Huehnerstall => ("Hühnerstall", "bauernhof"),
        Marktstand | Budenschmuck => ("Marktstand", "markt"),
        Maikranz => ("Maikranz", "fest"),
        Girlande => ("Girlande", "fest"),
        Kettenkorb => ("Feuerkorb", "fest"),
        Strohmann => ("Strohmann", "wache"),
        Tenne => ("Tenne", "korn"),
        Misthaufen => ("Misthaufen", "bauernhof"),
        Wickelkind => ("Wickelkind", "wohnhaus"),
        Gans | Gansfluegel => ("Wildgans", "weide"),
        Tannenbaum => ("Tanne", "setzling"),
    };
    wort(was, bild)
}

pub fn dorfbrunnen(eis: bool) -> Name {
    if eis { (("grund", "eiszapfen".into()), "Dorfbrunnen · zugefroren".into()) } else { wort("Dorfbrunnen · offen", "brunnenhaus") }
}

/// Live probe. Include the same people, roofs and ground as a normal mouse movement.
#[cfg(werkzeug)]
impl Spiel {
    pub(crate) fn namenprobe(&mut self) {
        let Some(t) = self.leihe() else { return };
        let alt = (self.maus, self.unter);
        let mut zeiten = Vec::new();
        let mut namen = std::collections::BTreeMap::new();
        let mitte = Vector2::new(720., 450.);
        for j in 0..15 {
            for i in 0..24 {
                self.maus = Vector2::new(30. + 60. * i as f32, 30. + 60. * j as f32);
                self.unter = t.kamera.boden(&self.welt, self.maus);
                let start = profil::faden();
                let (_, name) = self.benannt(&t);
                zeiten.push(((profil::faden() - start) * 1e6) as u64);
                if let Some((_, n)) = name {
                    let d = self.maus.distance_squared_to(mitte) as i32;
                    let ziel = (d, self.maus.x as i32, self.maus.y as i32);
                    let eintrag = namen.entry(n).or_insert(ziel);
                    *eintrag = ziel.min(*eintrag);
                }
            }
        }
        (self.maus, self.unter) = alt;
        zeiten.sort_unstable();
        let us = |i: usize| zeiten[i] as f32 / 1000.;
        godot_print!(
            "SPUR Namensuche {} Strahlen (CPU), Mittel {:.1} µs, Median {:.1} µs, p95 {:.1} µs",
            zeiten.len(),
            zeiten.iter().sum::<u64>() as f32 / zeiten.len() as f32 / 1000.,
            us(180),
            us(342)
        );
        for (n, (_, x, y)) in namen {
            godot_print!("SPUR {n} bei {x} {y}")
        }
        self.teile = t.zurueck();
    }
}

#[cfg(test)]
mod proben;

fn spur(s: zimmerei::Spur) -> Name {
    use zimmerei::Spur::*;
    let (was, bild) = match s {
        Kranz(_) => ("Kranz", "fest"),
        Trauerflor => ("Trauerflor", "stadtkirche"),
        Kuebel(_) => ("Blumenkübel", "setzling"),
        Kuerbisse => ("Kürbisse", "kohl"),
        Apfelernte => ("Apfelernte", "setzling"),
        Kraeuter => ("Kräuter", "setzling"),
        Zwiebeln => ("Zwiebeln", "kohl"),
        Besen => ("Besen", "wohnhaus"),
        Schneeschippe => ("Schneeschippe", "wohnhaus"),
        Spielzeug => ("Spielzeug", "wohnhaus"),
        Vernagelt => ("Vernageltes Fenster", "bretter"),
        Scherben => ("Scherben", "abriss"),
        Holz(n) => return ware(Ware::Brennholz, n as u16),
        Leine => ("Wäscheleine", "tuch"),
        Loeschtrog => ("Löschtrog", "brunnenhaus"),
        Schleifstein => ("Schleifstein", "stein"),
        Hackklotz | Klotz => ("Hackklotz", "stamm"),
        Saegemehl => ("Sägemehl", "bretter"),
        Reisig => ("Reisig", "brennholz"),
        Dauben => ("Fassdauben", "bretter"),
        Muehlstein => ("Mühlstein", "stein"),
        Pflug => ("Pflug", "bauernhof"),
        Salzkorb => ("Salzkorb", "markt"),
        Regentonne(_) => ("Regentonne", "brunnenhaus"),
        Leiter => ("Leiter", "bretter"),
        Kisten => ("Kisten", "truhe"),
        Koerbe => ("Körbe", "markt"),
        Zuber => ("Waschzuber", "tuch"),
        Schubkarre => ("Schubkarre", "karre"),
        Stockrosen(..) => ("Stockrosen", "setzling"),
        Eimer(_) => ("Eimer", "brunnenhaus"),
        Garnkorb => ("Garnkorb", "wolle"),
        Teppich(_) => ("Teppich", "tuch"),
    };
    wort(was, bild)
}
