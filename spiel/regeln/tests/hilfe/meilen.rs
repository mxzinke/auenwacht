//! When the first of everything comes in a village, and what the sites waited for until then.
use regeln::{welt::Was, *};
use std::collections::BTreeMap;
#[path = "wahl.rs"]
#[allow(dead_code)]
mod wahl;

#[derive(Default, Clone, Debug)]
pub struct Bau1 {
    /// Minutes: asked for, staked out, finished.
    pub offen: Option<f64>,
    pub begonnen: Option<f64>,
    pub fertig: Option<f64>,
    /// Seconds of daylight a site lay still for want of a good, waited for its bearer, had no hands, was worked at.
    pub fehlt: BTreeMap<&'static str, u32>,
}
#[derive(Default, Clone, Debug)]
pub struct Winter {
    pub essen: u32,
    /// Loaves that still stand in the corn and the flour.
    pub korn: u32,
    pub holz: u32,
    /// The least that ever lay there, per household.
    pub tief: [f32; 2],
    /// Households at once in want, at the worst.
    pub hunger: usize,
    pub frost: usize,
    /// Days on which some family went to bed without supper.
    pub tage: std::collections::BTreeSet<usize>,
}
#[derive(Default)]
pub struct Meilen {
    wahl: wahl::Wahl,
    start: f64,
    gelesen: u64,
    pub arten: BTreeMap<String, Bau1>,
    pub ware: BTreeMap<&'static str, f64>,
    pub saat: Option<f64>,
    pub ernte: Option<(f64, u16)>,
    pub rang: Vec<(String, f64)>,
    /// What the next rank waited for, seconds.
    pub rang_wartet: BTreeMap<String, u32>,
    /// Trades that could come are held back by the rank.
    pub rang_sperrt: u32,
    pub winter: [Winter; 2],
    pub tote: [u32; 4],
    pub weg: u32,
    pub leute: Vec<usize>,
    pub frei: Vec<usize>,
    pub taler: Vec<i32>,
}
impl Meilen {
    pub fn neu(w: &Welt) -> Self {
        Self {
            wahl: wahl::Wahl::neu(w),
            start: w.zeit,
            gelesen: w.gemeldet,
            winter: [Winter { tief: [99.; 2], ..Default::default() }, Winter { tief: [99.; 2], ..Default::default() }],
            ..Default::default()
        }
    }
    /// After every step.
    pub fn schau(&mut self, w: &Welt) {
        let t = (w.zeit - self.start) / 60.;
        let neu = (w.gemeldet - self.gelesen).min(w.meldungen.len() as u64) as usize;
        self.gelesen = w.gemeldet;
        for m in w.meldungen.iter().rev().take(neu) {
            match &m.was {
                Was::Neu(a) => {
                    self.arten.entry(format!("{a:?}")).or_default().offen.get_or_insert(t);
                }
                Was::Fertig(a) => {
                    self.arten.entry(format!("{a:?}")).or_default().fertig.get_or_insert(t);
                }
                Was::Rang(r) => self.rang.push((format!("{r:?}"), t)),
                Was::Ernte(Ware::Korn, n) => {
                    self.ernte.get_or_insert((t, *n));
                }
                Was::Tot(_, x) => self.tote[*x as usize] += 1,
                Was::Wegzug(_) => self.weg += 1,
                _ => {}
            }
        }
        if (w.zeit * 10.).round() as u64 % 10 != 0 {
            return;
        }
        if (w.zeit * 10.).round() as u64 % 50 == 0 {
            self.wahl.schau(w);
        }
        for x in Ware::ALLE {
            if w.geschichte.gemacht[x as usize] > 0 {
                self.ware.entry(x.name()).or_insert(t);
            }
        }
        if w.bauten.iter().any(|b| b.art == Art::Acker && b.wuchs >= 0.05) {
            self.saat.get_or_insert(t);
        }
        for b in &w.bauten {
            let e = self.arten.entry(format!("{:?}", b.art)).or_default();
            e.begonnen.get_or_insert(t);
            if b.fertig() || e.fertig.is_some() {
                continue;
            }
            let was = if !w.arbeitszeit() {
                "Nacht"
            } else if w.baustoff_fehlt(b) {
                match w.lage(b.id) {
                    Lage::WartetBau(x) => x.name(),
                    _ => "Stoff",
                }
            } else if matches!(w.lage(b.id), Lage::WartetBau(_)) {
                "Träger"
            } else {
                let n = w.dorf().filter(|m| matches!(m.plan.front(), Some(leute::Tun::Tu(_, _, leute::Wirkung::Bauen(id))) if *id == b.id)).count();
                if n > 0 { "gebaut" } else { "keiner" }
            };
            *e.fehlt.entry(was).or_default() += 1;
        }
        if w.offen >= w.rang.reicht() - 1 {
            self.rang_sperrt += 1;
            for b in w.bedingungen().iter().filter(|b| b.ist < b.soll) {
                *self.rang_wartet.entry(format!("{:?}>{}", w.rang, b.was)).or_default() += 1;
            }
        }
        let (tag, h) = (w.tag() as usize, w.haushalte.len().max(1) as f32);
        let jahr = tag / 16;
        if jahr < 2 && tag % 16 >= 12 {
            let (essen, holz) = (Ware::ESSEN.iter().map(|&x| w.bestand(x)).sum::<u32>(), w.bestand(Ware::Brennholz));
            let e = &mut self.winter[jahr];
            if e.tief[0] == 99. {
                (e.essen, e.holz) = (essen, holz);
                e.korn = 2 * (w.bestand(Ware::Korn) + w.bestand(Ware::Mehl));
            }
            e.tief = [e.tief[0].min(essen as f32 / h), e.tief[1].min(holz as f32 / h)];
            e.hunger = e.hunger.max(w.haushalte.iter().filter(|h| h.hunger >= 1.).count());
            if e.hunger > 0 && w.haushalte.iter().any(|h| h.hunger >= 1.) {
                e.tage.insert(tag);
            }
            e.frost = e.frost.max(w.haushalte.iter().filter(|h| h.kalt >= 1.).count());
        }
        if self.leute.len() <= tag && w.stunde() >= 12. {
            self.leute.resize(tag + 1, w.dorf().count());
            self.frei.resize(tag + 1, w.dorf().filter(|m| m.tauglich() && m.arbeit.is_none()).count());
            self.taler.resize(tag + 1, w.taler);
        }
    }
    /// The steps to the first loaf, in minutes.
    pub fn schritte(&self) -> Vec<(&'static str, f64)> {
        let f = |a: &str| self.arten.get(a).and_then(|x| x.fertig).unwrap_or(f64::INFINITY);
        let g = |x: Ware| self.ware.get(x.name()).copied().unwrap_or(f64::INFINITY);
        vec![
            ("Stamm", g(Ware::Stamm)),
            ("Haus", f("Wohnhaus")),
            ("Fisch", g(Ware::Fisch)),
            ("Hof", f("Bauernhof")),
            ("Acker", f("Acker")),
            ("Saat", self.saat.unwrap_or(f64::INFINITY)),
            ("Korn", g(Ware::Korn)),
            ("Stein", g(Ware::Stein)),
            ("Mühle", f("Muehle")),
            ("Ofen", f("Backstube")),
            ("Brot", g(Ware::Brot)),
        ]
    }
    pub fn zeile(&self) -> String {
        self.schritte().iter().map(|s| format!("{} {:.0}", s.0, s.1)).collect::<Vec<_>>().join(" ")
    }
    /// Waits of more than three minutes without anything to decide: from which day, minutes.
    pub fn still(&self) -> Vec<(f64, f64)> {
        self.wahl.lang.iter().map(|l| (l.0 / TAG as f64, l.1 / 60.)).collect()
    }
    /// Where the time went, one line a house.
    pub fn genau(&self) -> String {
        let z = |x: Option<f64>| x.map_or("–".into(), |x| format!("{x:.0}"));
        let mut v: Vec<_> = self.arten.iter().filter(|a| a.0 != "Burg").collect();
        v.sort_by(|a, b| a.1.offen.or(a.1.begonnen).unwrap_or(0.).total_cmp(&b.1.offen.or(b.1.begonnen).unwrap_or(0.)));
        v.iter()
            .map(|(a, x)| {
                format!(
                    "    {a}: erbeten {} begonnen {} fertig {} | {}",
                    z(x.offen),
                    z(x.begonnen),
                    z(x.fertig),
                    x.fehlt.iter().map(|(k, n)| format!("{k} {:.1}", *n as f32 / 60.)).collect::<Vec<_>>().join(", ")
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}
/// Median and worst tenth of every step over many valleys.
pub fn tafel(alle: &[Meilen]) -> String {
    let Some(erste) = alle.first() else { return String::new() };
    let mut s = String::from("Schritt    Median  schlechtestes Zehntel  nie\n");
    for (i, (name, _)) in erste.schritte().iter().enumerate() {
        let mut v: Vec<f64> = alle.iter().map(|m| m.schritte()[i].1).collect();
        v.sort_by(f64::total_cmp);
        s += &format!("{name:10} {:6.0} {:8.0} {:16}\n", v[v.len() / 2], v[(v.len() * 9 / 10).min(v.len() - 1)], v.iter().filter(|x| x.is_infinite()).count());
    }
    s
}
/// Many valleys side by side, in order.
pub fn viele(ab: u64, n: u64, spiel: impl Fn(u64) -> Meilen + Sync) -> Vec<Meilen> {
    let faeden = std::env::var("FADEN").ok().and_then(|x| x.parse().ok()).unwrap_or(14);
    let naechste = std::sync::atomic::AtomicU64::new(ab);
    let mut v: Vec<(u64, Meilen)> = std::thread::scope(|s| {
        let h: Vec<_> = (0..faeden)
            .map(|_| {
                s.spawn(|| {
                    let mut v = vec![];
                    loop {
                        let k = naechste.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if k >= ab + n {
                            return v;
                        }
                        let m = spiel(k);
                        eprintln!("Saat {k:>3} {}", m.zeile());
                        v.push((k, m));
                    }
                })
            })
            .collect();
        h.into_iter().flat_map(|x| x.join().unwrap()).collect()
    });
    v.sort_by_key(|x| x.0);
    v.into_iter().map(|x| x.1).collect()
}
pub fn bericht(alle: &[Meilen], ab: u64) -> String {
    let genau = std::env::var_os("GENAU").is_some();
    let mut s = String::new();
    for (i, m) in alle.iter().enumerate() {
        let ende = |v: &Vec<usize>| v.last().copied().unwrap_or(0);
        s += &format!(
            "Saat {:>3} {} | tot {:?} weg {} | Winter {} | Leute {} frei {} Taler {} | {}\n",
            ab + i as u64,
            m.zeile(),
            m.tote,
            m.weg,
            m.winter
                .iter()
                .filter(|w| w.tief[0] < 99.)
                .map(|w| format!("E{}+{} H{} tief {:.1}/{:.1} hung {} an {} Tagen frost {}", w.essen, w.korn, w.holz, w.tief[0], w.tief[1], w.hunger, w.tage.len(), w.frost))
                .collect::<Vec<_>>()
                .join("; "),
            ende(&m.leute),
            ende(&m.frei),
            m.taler.last().copied().unwrap_or(0),
            m.rang.iter().map(|r| format!("{} {:.0}", r.0, r.1)).collect::<Vec<_>>().join(" ")
        );
        if genau {
            s += &format!(
                "{}\n    Rang sperrt {:.0} min: {}\n    Leute {:?}\n    frei {:?}\n    Taler {:?}\n    still {}\n",
                m.genau(),
                m.rang_sperrt as f32 / 60.,
                m.rang_wartet.iter().map(|(k, n)| format!("{k} {:.0}", *n as f32 / 60.)).collect::<Vec<_>>().join(", "),
                m.leute,
                m.frei,
                m.taler,
                m.still().iter().map(|x| format!("{:.1}:{:.0}", x.0, x.1)).collect::<Vec<_>>().join(" ")
            );
        }
    }
    s += &tafel(alle);
    s
}
