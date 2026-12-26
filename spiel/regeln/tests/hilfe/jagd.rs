//! Plays valleys with orders thrown by dice, nonsense included, and looks after every step whether the rules still hold.
//! A run follows from its seeds alone. An order is a throw, not a number of a house: it still means something
//! when others before it are left out, and so a find can be cut down to a few of them.
#[path = "griffe.rs"]
mod griffe;
#[path = "spieler.rs"]
#[allow(dead_code)]
mod spieler;
#[path = "waechter.rs"]
mod waechter;
use regeln::{Art::*, bauen::Betrieb, *};
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use waechter::Waechter;

#[derive(Clone, Debug, PartialEq)]
pub struct Lauf {
    pub saat: u64,
    /// Days a careful player has built before the dice begin.
    pub vorlauf: u32,
    /// Every trade known, full stores and a purse.
    pub reich: bool,
    /// The careful player goes on meanwhile.
    pub spieler: bool,
    pub schritte: u32,
    /// At which step which throw.
    pub taten: Vec<(u32, u64)>,
}
/// First time and place of each kind of fault.
pub type Funde = BTreeMap<String, (u32, String)>;

pub fn wuerfel(z: u64) -> Zufall {
    let mut z = Zufall(z.wrapping_mul(0x9e3779b97f4a7c15) | 1);
    for _ in 0..4 {
        z.zahl();
    }
    z
}
impl Lauf {
    /// The whole run from one number.
    pub fn neu(nr: u64, vorlaeufe: &[u32], tage: f32) -> Self {
        let z = &mut wuerfel(nr);
        let schritte = (tage * TAG / SCHRITT) as u32;
        let takt = [40., 150., 600., 2500.][z.unter(4)];
        let mut taten = vec![];
        let mut k = 0.;
        loop {
            // Now and then many at once, as somebody does who clicks about.
            k += if z.zahl() < 0.3 { 1. } else { z.zwischen(0., 2. * takt) };
            if k as u32 >= schritte {
                break;
            }
            taten.push((k as u32, (z.zahl() as f64 * 1e7) as u64 * 1000 + taten.len() as u64 % 1000));
        }
        Self { saat: 1 + z.unter(9) as u64, vorlauf: vorlaeufe[z.unter(vorlaeufe.len())], reich: z.zahl() < 0.5, spieler: z.zahl() < 0.6, schritte, taten }
    }
}
impl std::fmt::Display for Lauf {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let t: Vec<_> = self.taten.iter().map(|(k, z)| format!("{k}:{z}")).collect();
        write!(f, "{} {} {} {} {} {}", self.saat, self.vorlauf, self.reich as u8, self.spieler as u8, self.schritte, if t.is_empty() { "-".into() } else { t.join(",") })
    }
}
impl std::str::FromStr for Lauf {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        let v: Vec<&str> = s.split_whitespace().collect();
        let [saat, vorlauf, reich, spieler, schritte, taten] = v[..] else { return Err("sechs Angaben: Saat Vorlauf reich Spieler Schritte Taten".into()) };
        let zahl = |s: &str| s.parse::<u64>().map_err(|e| format!("{s}: {e}"));
        let tat = |t: &str| t.split_once(':').ok_or("Schritt:Wurf".to_string()).and_then(|(k, z)| Ok((zahl(k)? as u32, zahl(z)?)));
        let taten = if taten == "-" { vec![] } else { taten.split(',').map(tat).collect::<Result<_, _>>()? };
        Ok(Self { saat: zahl(saat)?, vorlauf: zahl(vorlauf)? as u32, reich: reich == "1", spieler: spieler == "1", schritte: zahl(schritte)? as u32, taten })
    }
}
fn tuechtig() -> spieler::Suche {
    let mut s = spieler::Suche::default();
    s.tuechtig = true;
    s
}
/// The careful player's village after so many days.
fn gewachsen(saat: u64, tage: u32) -> Welt {
    let mut w = Welt::neu(saat);
    let mut s = tuechtig();
    while w.tag() < tage {
        w.schritt();
        if (w.zeit * 10.).round() as u64 % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
    }
    w
}
type Anfaenge = std::sync::Mutex<BTreeMap<(u64, u32), std::sync::Arc<std::sync::OnceLock<Welt>>>>;
static ANFAENGE: Anfaenge = std::sync::Mutex::new(BTreeMap::new());
fn anfang(l: &Lauf) -> Welt {
    let fach = ANFAENGE.lock().unwrap().entry((l.saat, l.vorlauf)).or_default().clone();
    let mut w = fach.get_or_init(|| gewachsen(l.saat, l.vorlauf)).clone();
    if l.reich {
        (w.offen, w.rang, w.wehr_frei) = (wunsch::REIHE.len() - 1, wunsch::Rang::Stadt, true);
        w.taler += if l.vorlauf > 30 { 2000 } else { 700 };
        let lager = w.bauten.iter().position(|b| b.art == Lager).unwrap_or(0);
        // As much as finds room; the first families need some of it too.
        for (x, n) in [(Ware::Stamm, 30), (Ware::Bretter, 30), (Ware::Stein, 30), (Ware::Brennholz, 15), (Ware::Kohl, 15), (Ware::Eisen, 5), (Ware::Wein, 2)] {
            let n = n.min(w.bauten[lager].frei() / 2);
            w.bauten[lager].lager[x] += n;
            w.buch.rein[x as usize] += n as i64;
        }
    }
    w
}
pub enum Tat {
    Befehl(Befehl),
    /// A lord sends his letter now and not after half a year in peace.
    Fehde(herren::Herr, bool),
    Laden,
}
/// What this throw means in this village.
fn tat(w: &Welt, wurf: u64) -> Option<Tat> {
    let z = &mut wuerfel(wurf);
    let bau = |z: &mut Zufall| w.bauten[z.unter(w.bauten.len())].id;
    let von = |z: &mut Zufall, gut: &dyn Fn(&Bau) -> bool| {
        let v: Vec<u32> = w.bauten.iter().filter(|b| gut(b)).map(|b| b.id).collect();
        (!v.is_empty()).then(|| v[z.unter(v.len())])
    };
    let mensch = |z: &mut Zufall| (!w.leute.is_empty()).then(|| w.leute[z.unter(w.leute.len())].id);
    // Mostly in the village, sometimes anywhere.
    let ort = |z: &mut Zufall| {
        if z.zahl() < 0.06 {
            return [z.zwischen(-128., 128.), z.zwischen(-128., 128.)];
        }
        let m = w.bauten[z.unter(w.bauten.len())].ort;
        let (r, a) = (z.zwischen(3., 34.), z.zwischen(0., 6.28));
        [m[0] + r * a.sin(), m[1] + r * a.cos()]
    };
    let linie = |z: &mut Zufall, n: usize, weit: f32| {
        let mut p = vec![ort(z)];
        for _ in 0..n {
            let (o, r, a) = (p[p.len() - 1], z.zwischen(1., weit), z.zwischen(0., 6.28));
            p.push([o[0] + r * a.sin(), o[1] + r * a.cos()]);
        }
        p
    };
    let ware = |z: &mut Zufall| Ware::ALLE[z.unter(WAREN)];
    let wachen = |z: &mut Zufall| {
        let alle = z.zahl() < 0.2;
        let v: Vec<u32> = w.dorf().filter(|m| w.ist_wache(m) || alle && z.zahl() < 0.1).map(|m| m.id).collect();
        let n = 1 + z.unter(v.len().max(1));
        v.into_iter().take(n).collect::<Vec<_>>()
    };
    let b = match (z.zahl() * 100.) as u32 {
        0..=27 => {
            let arten: Vec<Art> = Art::ALLE.into_iter().filter(|&a| w.erlaubt(a) && !a.reihe()).collect();
            let mut art = arten[z.unter(arten.len())];
            // Roofs and hands first, else nothing ever runs.
            if z.zahl() < 0.15 {
                art = Wohnhaus;
            }
            if art.anbau() && z.zahl() < 0.8 {
                let p = w.anbauplaetze(art);
                if !p.is_empty() {
                    let (ort, dreh) = p[z.unter(p.len())];
                    return Some(Tat::Befehl(Befehl::Bau { art, ort, dreh }));
                }
            }
            let (mut o, mut dreh) = (ort(z), z.zwischen(0., 6.28));
            for _ in 0..30 {
                if w.pruefe(art, o, dreh).is_ok() {
                    break;
                }
                (o, dreh) = (ort(z), z.zwischen(0., 6.28));
            }
            Befehl::Bau { art, ort: o, dreh }
        }
        28..=39 => Befehl::Abriss(if z.zahl() < 0.4 { von(z, &|b| !b.fertig())? } else { bau(z) }),
        40..=48 => Befehl::Umsetzen { mensch: mensch(z)?, bau: if z.zahl() < 0.2 { None } else { von(z, &|b| b.art.plan().haende > 0).or_else(|| Some(bau(z))) } },
        49..=52 => Befehl::Betrieb(bau(z), [Betrieb::Steht, Betrieb::Bedarf, Betrieb::Immer][z.unter(3)]),
        53..=56 => {
            let n = 1 + z.unter(2);
            let zuege = (0..n)
                .map(|_| {
                    let k = 1 + z.unter(4);
                    linie(z, k, 18.)
                })
                .collect();
            Befehl::Strasse { zuege, decke: if z.zahl() < 0.6 { Decke::Kies } else { Decke::Pflaster } }
        }
        57..=58 => match w.land.strassen.get(z.unter(w.land.strassen.len().max(1))).filter(|_| z.zahl() < 0.8) {
            Some(s) => Befehl::Rueckbau(s.punkte.clone()),
            None => Befehl::Rueckbau(linie(z, 2, 15.)),
        },
        59 => Befehl::Reihe {
            art: [Weg, Mauer, Tor, Eckturm][z.unter(4)],
            punkte: {
                let k = 1 + z.unter(3);
                linie(z, k, 20.)
            },
        },
        60..=63 => match z.unter(3) {
            0 => Befehl::Zug { punkte: w.ring_vorschlag()?, zu: true },
            1 => Befehl::Zug {
                punkte: {
                    let k = 1 + z.unter(4);
                    linie(z, k, 35.)
                },
                zu: z.zahl() < 0.4,
            },
            _ => {
                let (m, n) = (w.bauten[0].ort, 3 + z.unter(6));
                let r = z.zwischen(20., 60.);
                Befehl::Zug { punkte: (0..n).map(|k| k as f32 * std::f32::consts::TAU / n as f32).map(|a| [m[0] + r * a.sin(), m[1] + r * a.cos()]).collect(), zu: true }
            }
        },
        64..=65 => {
            let ort = von(z, &|b| b.art == Mauer).and_then(|id| w.bau(id)).map_or(ort(z), |b| b.ort);
            Befehl::Bau { art: Tor, ort, dreh: 0. }
        }
        66 => Befehl::Ausbau,
        67 => Befehl::MauerWeg,
        68 => Befehl::Burg,
        69..=72 => Befehl::Kerbe(ware(z), if z.zahl() < 0.3 { None } else { Some(z.unter(60) as u16) }),
        73..=75 => {
            let h = w.haendler.get(z.unter(w.haendler.len().max(1)))?;
            Befehl::Kaufe { haendler: h.id, ware: h.wagen.paare().nth(z.unter(5)).map_or(ware(z), |x| x.0), menge: 1 + z.unter(9) as u16 }
        }
        76 => Befehl::Bestelle(ware(z), z.unter(20) as u16),
        77..=78 => Befehl::Gebiet(z.unter(w.land.gebiete.len())),
        79..=81 => Befehl::Entscheide(z.unter(4) as u8),
        82..=83 => {
            let b = w.bitten.get(z.unter(w.bitten.len().max(1)))?;
            if z.zahl() < 0.6 { Befehl::Versprich(b.id) } else { Befehl::Ablehnen(b.id) }
        }
        84..=86 => Befehl::Wache(wachen(z), if z.zahl() < 0.3 { None } else { Some(w.land.gebiete.iter().find_map(|g| g.lager).filter(|_| z.zahl() < 0.3).unwrap_or(ort(z))) }),
        87 => Befehl::Revier(bau(z), ort(z)),
        88 => Befehl::Waffen(bau(z), z.zahl() < 0.5),
        89..=90 => Befehl::Zuerst(bau(z)),
        91 if w.fehde().is_some() => Befehl::Fehde([fehde::Antwort::Suehne, fehde::Antwort::Hilfe, fehde::Antwort::Standhalten][z.unter(3)]),
        91 => Befehl::Vorsorge([truppe::Vorsorge::Mistgabeln, truppe::Vorsorge::Burg, truppe::Vorsorge::Topfdeckel][z.unter(3)]),
        92 => match z.unter(4) {
            0 => Befehl::Fest,
            1 => Befehl::Zuhoeren,
            2 => Befehl::Schlichten(if z.zahl() < 0.4 { nacht::Urteil::Runde } else { nacht::Urteil::Recht(w.haushalte.get(z.unter(w.haushalte.len().max(1)))?.id) }),
            _ => Befehl::Schuerfen(z.unter(w.adern.len().max(1)) as u32),
        },
        93 if !w.haendler.is_empty() => Befehl::Leihen(w.haendler[0].id),
        94 if w.leute.iter().any(|m| matches!(m.rolle, leute::Rolle::Raeuber(_))) => {
            let (r, bande) = w.leute.iter().find_map(|m| if let leute::Rolle::Raeuber(b) = m.rolle { Some((m.id, b)) } else { None })?;
            match z.unter(8) {
                0..=1 => Befehl::Haltet(r),
                2..=3 => Befehl::Greif(wachen(z), r),
                4 => Befehl::Kampfart([gefecht::Kampfart::Halten, gefecht::Kampfart::Drauf][z.unter(2)]),
                5 => Befehl::Schonen,
                6 => Befehl::Nachsetzen(bande, z.zahl() < 0.5),
                _ => {
                    if z.zahl() < 0.5 {
                        Befehl::Ziehen(bande)
                    } else {
                        Befehl::Stellen(r)
                    }
                }
            }
        }
        // Neither dealer nor robber: what comes up less often.
        93..=94 => match z.unter(8) {
            0..=3 if w.fehde().is_none() && w.rang >= wunsch::Rang::Stadt => return Some(Tat::Fehde(herren::Herr::ALLE[z.unter(3)], z.zahl() < 0.5)),
            4 => Befehl::Baumeister,
            5 => Befehl::Zuchtbulle,
            6 => Befehl::Hilf(von(z, &|b| b.art == Wohnhaus)?),
            _ => Befehl::Begraben,
        },
        95 => match z.unter(6) {
            0 => Befehl::Kirchweih,
            1 => Befehl::Billig(ware(z), z.zahl() < 0.7),
            _ if w.kirche().is_none() => {
                let p = w.kirchenplaetze();
                let &(ort, dreh) = p.get(z.unter(p.len().max(1)))?;
                Befehl::Bau { art: Stadtkirche, ort, dreh }
            }
            _ => {
                let a = w.kirchenangebot();
                Befehl::Kirche(a.get(z.unter(a.len().max(1)))?.0)
            }
        },
        _ => return Some(Tat::Laden),
    };
    Some(Tat::Befehl(b))
}
/// Milliseconds this thread really had a core: a busy machine does not count.
#[cfg(target_os = "linux")]
fn rechenzeit() -> f32 {
    unsafe extern "C" {
        fn clock_gettime(uhr: i32, t: *mut [i64; 2]) -> i32;
    }
    let mut t = [0; 2];
    // CLOCK_THREAD_CPUTIME_ID
    unsafe { clock_gettime(3, &mut t) };
    ((t[0] % 10_000) as f64 * 1e3 + t[1] as f64 * 1e-6) as f32
}
#[cfg(not(target_os = "linux"))]
fn rechenzeit() -> f32 {
    static AB: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    AB.get_or_init(std::time::Instant::now).elapsed().as_secs_f32() * 1e3
}
/// So many steps the loaded village is watched beside the one that never stopped.
const NACH_LADEN: u32 = 900;

pub struct Spiel {
    pub w: Welt,
    waechter: Waechter,
    suche: spieler::Suche,
    pub funde: Funde,
    pub laut: bool,
    /// Steps and orders that took long, to be measured again.
    pub lahm: Vec<(u32, String, f32)>,
}
impl Spiel {
    pub fn neu(l: &Lauf) -> Self {
        let w = anfang(l);
        Self { waechter: Waechter::neu(&w), w, suche: tuechtig(), funde: Funde::new(), laut: false, lahm: vec![] }
    }
    fn merke(&mut self, k: u32, art: &str, was: String) {
        if !self.funde.contains_key(art) {
            if self.laut {
                println!("{k:>6} {:>2}. Tag {:5.2} h FUND {art}: {was}", self.w.tag() + 1, self.w.stunde());
            }
            self.funde.insert(art.into(), (k, was));
        }
    }
    pub fn befiehl(&mut self, k: u32, wurf: u64) {
        match tat(&self.w, wurf) {
            Some(Tat::Befehl(b)) => {
                let wort = format!("{b:?}");
                let vorher = self.w.bilanz().is_ok();
                let uhr = rechenzeit();
                let r = self.w.befehl(b);
                let ms = rechenzeit() - uhr;
                if ms > 12. {
                    self.lahm.push((k, wort.split([' ', '(']).next().unwrap_or_default().into(), ms));
                }
                if self.laut {
                    println!("{k:>6} {:>2}. Tag {:5.2} h {wort} -> {r:?}", self.w.tag() + 1, self.w.stunde());
                }
                if let Err(e) = self.w.bilanz()
                    && vorher
                {
                    self.merke(k, "Bilanz", format!("nach {wort}: {e}"));
                }
                self.waechter.befohlen(&self.w);
            }
            Some(Tat::Fehde(herr, neid)) => {
                if self.laut {
                    println!("{k:>6} {:>2}. Tag {:5.2} h Fehdebrief von {}", self.w.tag() + 1, self.w.stunde(), herr.name());
                }
                self.w.fehde_sofort(herr, neid);
            }
            Some(Tat::Laden) => self.laden(k),
            None => {}
        }
    }
    /// Saved, loaded, and both go on: they must stay the same village.
    fn laden(&mut self, k: u32) {
        if self.laut {
            println!("{k:>6} {:>2}. Tag {:5.2} h Laden", self.w.tag() + 1, self.w.stunde());
        }
        let text = self.w.speichern();
        let neu = match Welt::laden(&text) {
            Ok(w) => w,
            Err(e) => return self.merke(k, "Laden misslingt", e),
        };
        let (mut a, mut b) = (self.w.clone(), neu.clone());
        for i in 0..=NACH_LADEN {
            // What the map still owes after an order it pays in the first step.
            if i % 100 == 1 {
                let (x, y) = (a.speichern(), b.speichern());
                if x != y {
                    let was = unterschied(&x, &y);
                    // ABLAGE: a folder for the two saves, to look into them.
                    if let Some(o) = std::env::var("ABLAGE").ok().filter(|_| self.laut) {
                        std::fs::write(format!("{o}/{k}-a.json"), &x).unwrap();
                        std::fs::write(format!("{o}/{k}-b.json"), &y).unwrap();
                    }
                    if self.laut {
                        for (m, n) in a.leute.iter().zip(&b.leute).filter(|(m, n)| m.ort != n.ort || m.plan.len() != n.plan.len()).take(4) {
                            for m in [m, n] {
                                println!("{k:>6} {} {:.2?} arbeit {:?} plan {:.1?}", m.name, m.ort, m.arbeit, m.plan.iter().take(6).collect::<Vec<_>>());
                            }
                        }
                    }
                    let art = if i == 1 { "Laden ändert den Stand" } else { "Geladen läuft es anders weiter" };
                    self.merke(k, art, format!("nach {i} Schritten: {was}"));
                    break;
                }
            }
            a.schritt();
            b.schritt();
        }
        self.w = neu;
        self.waechter.befohlen(&self.w);
    }
    pub fn schritt(&mut self, k: u32) {
        let uhr = rechenzeit();
        self.w.schritt();
        let ms = rechenzeit() - uhr;
        if ms > 5. {
            self.lahm.push((k, "Schritt".into(), ms));
        }
        for (art, was) in self.waechter.schritt(&self.w) {
            self.merke(k, &art, was);
        }
    }
}
/// The first places where two saves differ.
fn unterschied(a: &str, b: &str) -> String {
    let lies = |t: &str| serde_json::from_str::<serde_json::Value>(t).unwrap();
    let mut aus = vec![];
    fn geh(wo: String, a: &serde_json::Value, b: &serde_json::Value, aus: &mut Vec<String>) {
        use serde_json::Value::{Array, Object};
        if a == b || aus.len() > 5 {
            return;
        }
        match (a, b) {
            (Object(x), Object(y)) => x.iter().for_each(|(k, v)| geh(format!("{wo}.{k}"), v, &y[k], aus)),
            (Array(x), Array(y)) if x.len() == y.len() => x.iter().zip(y).enumerate().for_each(|(i, (v, u))| geh(format!("{wo}[{i}]"), v, u, aus)),
            (Array(x), Array(y)) => {
                let i = x.iter().zip(y).position(|(v, u)| v != u).unwrap_or(x.len().min(y.len()));
                aus.push(format!(
                    "{wo} {} / {} lang, ab {i}: {} / {}",
                    x.len(),
                    y.len(),
                    x.get(i).map_or(String::new(), |v| v.to_string()),
                    y.get(i).map_or(String::new(), |v| v.to_string())
                ));
            }
            // The maps are one long word each: where does it begin to differ?
            (serde_json::Value::String(x), serde_json::Value::String(y)) if x.len() > 200 && x.len() == y.len() => {
                let v: Vec<usize> = (0..x.len()).filter(|&i| x.as_bytes()[i] != y.as_bytes()[i]).collect();
                let i = v[0] / 2 * 2;
                aus.push(format!("{wo} {} of {} differ, from {i}: {} / {}", v.len(), x.len(), &x[i..i + 2], &y[i..i + 2]));
            }
            _ => {
                let kurz = |v: &serde_json::Value| v.to_string().chars().take(70).collect::<String>();
                aus.push(format!("{wo} {} / {}", kurz(a), kurz(b)));
            }
        }
    }
    geh(String::new(), &lies(a), &lies(b), &mut aus);
    aus.join(" | ")
}
thread_local!(static PANIK: std::cell::RefCell<Option<(String, String)>> = const { std::cell::RefCell::new(None) });
/// Panics are finds like others: where, and what it said.
pub fn leise() {
    std::panic::set_hook(Box::new(|i| {
        let wo = i.location().map_or(String::new(), |l| format!("{}:{}", l.file().rsplit('/').next().unwrap_or(""), l.line()));
        let was = i.payload().downcast_ref::<String>().cloned().or(i.payload().downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
        PANIK.set(Some((wo, was)));
    }));
}
pub fn spiele(l: &Lauf, laut: bool) -> Funde {
    spiele_mit(l, laut, |_, _| {}).0
}
/// `nach` sees the village after every step.
pub fn spiele_mit(l: &Lauf, laut: bool, mut nach: impl FnMut(u32, &Welt)) -> (Funde, Vec<(u32, String, f32)>) {
    let mut s = Spiel::neu(l);
    s.laut = laut;
    let mut k = 0;
    let gut = catch_unwind(AssertUnwindSafe(|| {
        let mut t = l.taten.iter().peekable();
        while k < l.schritte {
            while let Some((_, wurf)) = t.next_if(|t| t.0 <= k) {
                s.befiehl(k, *wurf);
            }
            s.schritt(k);
            if l.spieler && (s.w.zeit * 10.).round() as u64 % 100 == 0 {
                spieler::regiere(&mut s.w, &mut s.suche);
                s.waechter.befohlen(&s.w);
            }
            nach(k, &s.w);
            k += 1;
        }
    }));
    if gut.is_err() {
        let (wo, was) = PANIK.take().unwrap_or_default();
        s.merke(k, &format!("Panik {wo}"), was);
    }
    (s.funde, s.lahm)
}
/// Leaves out whatever this find does not need.
pub fn kuerze(l: &Lauf, art: &str, mut runden: u32) -> (Lauf, (u32, String)) {
    let probe = |l: &Lauf| spiele(l, false).remove(art);
    let mut fund = probe(l).expect("der Fund lässt sich nicht wiederholen");
    let mut l = l.clone();
    let mut versuche = |neu: Lauf, l: &mut Lauf, fund: &mut (u32, String)| {
        if neu == *l || runden == 0 {
            return false;
        }
        runden -= 1;
        match probe(&neu) {
            Some(f) => {
                (*l, *fund) = (neu, f);
                l.schritte = fund.0 + 1;
                l.taten.retain(|t| t.0 <= fund.0);
                true
            }
            None => false,
        }
    };
    let neu = Lauf { schritte: fund.0 + 1, taten: l.taten.iter().filter(|t| t.0 <= fund.0).copied().collect(), ..l.clone() };
    l = neu;
    versuche(Lauf { spieler: false, ..l.clone() }, &mut l, &mut fund);
    let mut teil = l.taten.len().div_ceil(2);
    while teil > 0 {
        let mut ab = 0;
        while ab < l.taten.len() {
            let mut neu = l.clone();
            neu.taten.drain(ab..(ab + teil).min(l.taten.len()));
            if !versuche(neu, &mut l, &mut fund) {
                ab += teil;
            }
        }
        teil = if teil == 1 { 0 } else { teil.div_ceil(2) };
    }
    for v in [0, 6] {
        if v < l.vorlauf {
            versuche(Lauf { vorlauf: v, ..l.clone() }, &mut l, &mut fund);
        }
    }
    versuche(Lauf { reich: false, ..l.clone() }, &mut l, &mut fund);
    (l, fund)
}
