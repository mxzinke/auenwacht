//! What the grown-ups of a village do out of doors by daylight, as the rules themselves name it, and how far they walk with empty hands: zweck [SEEDS]
//! Small, middling and a town, once with a busy player and once with one who seldom looks in.
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::zweck::Tat;
use regeln::{leute::*, *};
use std::collections::BTreeMap;

const TAGE: [(f64, &str); 3] = [(4., "klein"), (14., "mittel"), (36., "Stadt")];
type Zahl = BTreeMap<String, f64>;
#[derive(Default, Clone)]
struct Blick {
    leute: f64,
    gross: f64,
    ohne_stelle: f64,
    bauten: f64,
    /// Outside, by group; the single posts; what those without a purpose have before them; metres by load.
    gruppe: Zahl,
    posten: Zahl,
    ziellos: Zahl,
    meter: Zahl,
    drin: f64,
    draussen: f64,
}
/// The group and the post within it.
fn was(w: &Welt, m: &Mensch) -> (&'static str, String) {
    let z = w.zweck(m);
    let geht = matches!(m.haltung, Haltung::Gehen | Haltung::Rennen);
    let last = m.traegt.is_some() || m.eimer || m.festlast.is_some();
    let name = match z.tat {
        Tat::Bringt(_) => "Bringt".into(),
        Tat::Holt(_) => "Holt".into(),
        Tat::Kauft(_) => "Kauft".into(),
        Tat::Haus(h) | Tat::Arbeitet(h) if !geht => format!("{h:?}"),
        Tat::Haus(_) => "Haus".into(),
        Tat::Arbeitet(_) => "Arbeitet".into(),
        t => format!("{t:?}"),
    };
    let gruppe = match z.tat {
        Tat::Nichts => "5 ziellos",
        _ if geht && last => "2 Weg mit Last",
        _ if geht => "3 Weg ohne Last",
        Tat::Plaudert => "4 Plaudern",
        Tat::Ruht | Tat::SchautZu | Tat::Isst | Tat::Trinkt | Tat::Bummelt | Tat::Stellt | Tat::Heim | Tat::Feiert | Tat::Musiziert | Tat::Trauert | Tat::Spielt => {
            "4 Rast mit Ort"
        }
        _ => "1 Arbeit",
    };
    (gruppe, name)
}
fn vorhaben(m: &Mensch) -> String {
    let kurz = |t: &Tun| match t {
        Tun::Tu(h, _, x) => format!("{h:?}{}", if *x == Wirkung::Nichts { String::new() } else { format!("/{x:?}").split('(').next().unwrap().to_string() }),
        t => format!("{t:?}").split('(').next().unwrap().to_string(),
    };
    let stelle = if m.arbeit.is_some() { "S" } else { "-" };
    format!("{stelle} {:?}: {}", m.haltung, m.plan.iter().take(3).map(kurz).collect::<Vec<_>>().join(" "))
}
fn datei(saat: u64, traege: bool, i: usize) -> String {
    format!("doerfer/{saat}_{}_{}.json", if traege { "traege" } else { "fleissig" }, TAGE[i].1)
}
fn takt(traege: bool) -> u64 {
    if traege { 2400 } else { 100 }
}
/// Lets a village grow and puts it down on the morning of each of the days.
fn wachse(saat: u64, traege: bool) {
    let (mut w, mut s) = (Welt::neu(saat), spieler::Suche::default());
    for (i, (tag, _)) in TAGE.iter().enumerate() {
        while w.zeit < tag * TAG as f64 {
            w.schritt();
            if w.takt % takt(traege) == 0 {
                spieler::regiere(&mut w, &mut s);
            }
        }
        std::fs::write(datei(saat, traege, i), w.speichern()).unwrap();
    }
}
fn schau(saat: u64, traege: bool, i: usize) -> Blick {
    let (mut w, mut s, mut b) = (Welt::laden(&std::fs::read_to_string(datei(saat, traege, i)).unwrap()).unwrap(), spieler::Suche::default(), Blick::default());
    let bis = w.zeit + TAG as f64;
    while w.zeit < bis {
        w.schritt();
        if w.takt % takt(traege) == 0 {
            spieler::regiere(&mut w, &mut s);
        }
        if w.takt % 10 != 0 || !(6.5..20.).contains(&w.stunde()) {
            continue;
        }
        for m in w.dorf().filter(|m| m.wer != Wer::Kind && m.id != 0 && m.tot.is_none()) {
            if m.drin.is_some() {
                b.drin += 1.;
                continue;
            }
            b.draussen += 1.;
            let (g, n) = was(&w, m);
            *b.gruppe.entry(g.into()).or_default() += 1.;
            *b.posten.entry(format!("{g}: {n}")).or_default() += 1.;
            if g.starts_with('5') {
                *b.ziellos.entry(vorhaben(m)).or_default() += 1.;
            }
            let voll = m.traegt.is_some() || m.eimer || m.festlast.is_some();
            *b.meter.entry(if voll { "voll" } else { "leer" }.into()).or_default() += m.tempo as f64;
            if let (Some((x, n)), true) = (m.traegt, m.fuhre == Fuhre::Hand) {
                *b.meter.entry("Hand".into()).or_default() += m.tempo as f64;
                *b.meter.entry("Hand voll".into()).or_default() += m.tempo as f64 * (n as f64 / x.last() as f64).min(1.);
            }
        }
    }
    b.leute = w.dorf().count() as f64;
    b.gross = w.dorf().filter(|m| m.wer != Wer::Kind).count() as f64;
    b.ohne_stelle = w.dorf().filter(|m| m.tauglich() && m.arbeit.is_none()).count() as f64;
    b.bauten = w.bauten.len() as f64;
    b
}
fn main() {
    let n: u64 = std::env::args().nth(1).and_then(|x| x.parse().ok()).unwrap_or(3);
    std::fs::create_dir_all("doerfer").unwrap();
    let doerfer: Vec<(u64, bool)> = (0..2 * n).map(|x| (x % n, x >= n)).collect();
    // What grew once stays there: the same villages before and after a change of the rules.
    std::thread::scope(|s| {
        for &(saat, traege) in doerfer.iter().filter(|d| !std::path::Path::new(&datei(d.0, d.1, TAGE.len() - 1)).exists()) {
            s.spawn(move || wachse(saat, traege));
        }
    });
    let alle: Vec<Vec<Blick>> = std::thread::scope(|s| {
        let h: Vec<Vec<_>> = doerfer.iter().map(|&(saat, traege)| (0..TAGE.len()).map(|i| s.spawn(move || schau(saat, traege, i))).collect()).collect();
        h.into_iter().map(|v| v.into_iter().map(|h| h.join().unwrap()).collect()).collect()
    });
    for (spieler, laeufe) in ["fleissiger Spieler", "traeger Spieler"].iter().zip(alle.chunks(n as usize)) {
        for (i, (tag, name)) in TAGE.iter().enumerate() {
            let m = |f: &dyn Fn(&Blick) -> f64| laeufe.iter().map(|l| f(&l[i])).sum::<f64>();
            let z = |f: &dyn Fn(&Blick) -> &Zahl| {
                let mut z = Zahl::new();
                laeufe.iter().for_each(|l| f(&l[i]).iter().for_each(|(a, b)| *z.entry(a.clone()).or_default() += b));
                let mut v: Vec<_> = z.into_iter().collect();
                v.sort_by(|a, b| b.1.total_cmp(&a.1));
                v
            };
            let k = n as f64;
            println!(
                "== {spieler}, {name} (Tag {tag}): {:.0} Leute, {:.0} Erwachsene, ohne Stelle {:.0} ({:.0} %), {:.0} Bauten, draussen {:.0} % der Zeit",
                m(&|b| b.leute) / k,
                m(&|b| b.gross) / k,
                m(&|b| b.ohne_stelle) / k,
                m(&|b| b.ohne_stelle) * 100. / m(&|b| b.gross),
                m(&|b| b.bauten) / k,
                m(&|b| b.draussen) * 100. / (m(&|b| b.draussen) + m(&|b| b.drin))
            );
            let g = m(&|b| b.draussen).max(1.) / 100.;
            let zeile = |v: Vec<(String, f64)>, n: usize| v.into_iter().take(n).map(|(a, b)| format!("{a} {:.1}", b / g)).collect::<Vec<_>>().join(" | ");
            let mut gruppen = z(&|b| &b.gruppe);
            gruppen.sort_by(|a, b| a.0.cmp(&b.0));
            println!("  {}", zeile(gruppen, 9));
            println!(
                "  je Dorf ziellos: {}",
                laeufe.iter().map(|l| format!("{:.1}", l[i].gruppe.get("5 ziellos").copied().unwrap_or(0.) * 100. / l[i].draussen.max(1.))).collect::<Vec<_>>().join(" ")
            );
            println!("  Posten: {}", zeile(z(&|b| &b.posten), 26));
            println!("  ziellos: {}", zeile(z(&|b| &b.ziellos), 14));
            let meter: BTreeMap<_, _> = z(&|b| &b.meter).into_iter().collect();
            let x = |k: &str| meter.get(k).copied().unwrap_or(0.);
            println!("  Wege: leer {:.0} %, Hand im Mittel zu {:.0} % beladen", x("leer") * 100. / (x("leer") + x("voll")).max(1.), x("Hand voll") * 100. / x("Hand").max(1.));
        }
    }
}
