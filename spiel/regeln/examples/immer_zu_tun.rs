//! cargo run --profile proben --example immer_zu_tun -- [valleys] [first seed]
//! Three real hours at the plain speed: is there something worth deciding in every minute, how much presses at once, and what comes twice?
//! ALLEIN=1 plays the one who lets everybody wave and only follows his own plans. WERT=1 only prints what every story and every request is worth, LISTE=1 every single thing, FADEN=n threads (2), STUNDEN=n (3).
//! LAND=gross takes the wide land with neighbours, as a new game begins, LAND=lager only the camp in the small valley. MINUTEN=1 goes through the first hour minute by minute.
#[path = "../tests/hilfe/fluss.rs"]
#[allow(dead_code)]
mod fluss;
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
#[path = "../tests/hilfe/wahl.rs"]
#[allow(dead_code)]
mod wahl;
#[path = "../tests/hilfe/wert.rs"]
#[allow(dead_code)]
mod wert;
use fluss::Fluss;
use regeln::{vorfall::Sache, wunsch::Anliegen, *};
use std::{
    collections::BTreeMap,
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

fn env(k: &str, sonst: f64) -> f64 {
    std::env::var(k).ok().and_then(|x| x.parse().ok()).unwrap_or(sonst)
}
fn land(saat: u64) -> Welt {
    let wie = gruendung::Aufbruch::vorschlag(saat);
    match std::env::var("LAND").as_deref() {
        Ok("gross") => {
            let mut w = Welt::gross_gegruendet(saat, &wie);
            w.sitze_beziehen(false);
            w
        }
        Ok("lager") => Welt::gegruendet(saat, &wie),
        _ => Welt::neu(saat),
    }
}
fn werte() {
    let ja = |b| if b { "ja" } else { "–" };
    println!("| Nr. | Anlass | zwei Wege | Preis | Folge | lohnt | Klasse |\n|---|---|---|---|---|---|---|");
    let zeile = |nr: String, name: String, x: wert::Wert| {
        println!("| {nr} | {name} | {} | {} | {} | {} | {:?} |", ja(x.wege), ja(x.preis), ja(x.folge), if x.lohnt() { "**ja**" } else { "–" }, x.klasse);
    };
    for s in wert::alle() {
        let name = if let Sache::Klein(k) = s { format!("Klein({k})") } else { format!("{s:?}") };
        zeile(s.nummer().to_string(), name, wert::geschichte(s));
    }
    use Anliegen::*;
    for a in [Dach, Holz, Essen, Speise(Ware::Kohl), Bier, Tuch, Werkzeug, Wache, Weg, Fest] {
        zeile("Bitte".into(), format!("{a:?}"), wert::bitte(a));
    }
}
fn main() {
    if std::env::var_os("WERT").is_some() {
        return werte();
    }
    let zahl = |n: usize, sonst| std::env::args().nth(n).and_then(|x| x.parse().ok()).unwrap_or(sonst);
    let (n, erste) = (zahl(1, 4u64), zahl(2, 5000u64));
    let sekunden = env("STUNDEN", 3.) * 3600.;
    let allein = std::env::var_os("ALLEIN").is_some();
    let (dran, fertig) = (AtomicU64::new(0), Mutex::new(vec![]));
    std::thread::scope(|s| {
        for _ in 0..env("FADEN", 2.) as usize {
            s.spawn(|| {
                loop {
                    let i = dran.fetch_add(1, Ordering::Relaxed);
                    if i >= n {
                        break;
                    }
                    let (w, f) = fluss::spiele(land(erste + i), sekunden, allein);
                    fertig.lock().unwrap().push((erste + i, w, f));
                }
            });
        }
    });
    let mut v = fertig.into_inner().unwrap();
    v.sort_by_key(|x| x.0);
    println!("Tal     lohnend  irgendwas  längste  >60 s  >180 s  Handgriff statt Leere  planbar  oder beides  längste ohne  dringend  tickend  Wiederholt  Haushalte  Taler");
    for (saat, w, f) in &v {
        let (m, l, i) = f.viertel.iter().fold((0, 0, 0), |a, x| (a.0 + x.minuten, a.1 + x.lohnend, a.2 + x.irgendwas));
        let lange = f.luecken.iter().map(|x| x.dauer).fold(0., f64::max);
        let wieder = f.ereignisse.iter().filter(|e| e.wieder).count();
        println!(
            "{saat:<6} {:>6.0} % {:>8.0} % {lange:>7.0} s {:>6} {:>7} {:>20.0} % {:>6.0} % {:>10.0} % {:>11.0} s {:>9} {:>8} {wieder:>5}/{:<5} {:>9} {:>6}",
            100. * l as f64 / m as f64,
            100. * i as f64 / m as f64,
            f.luecken.len(),
            f.luecken.iter().filter(|x| x.dauer > 180.).count(),
            100. * f.viertel.iter().map(|x| x.handgriff).sum::<u32>() as f64 / (m - l).max(1) as f64,
            100. * f.viertel.iter().map(|x| x.planbar).sum::<u32>() as f64 / m as f64,
            100. * f.viertel.iter().map(|x| x.eins_von_beiden).sum::<u32>() as f64 / m as f64,
            f.planluecken.iter().map(|x| x.dauer).fold(0., f64::max),
            f.viertel.iter().map(|x| x.dringend).max().unwrap_or(0),
            f.viertel.iter().map(|x| x.tickend).max().unwrap_or(0),
            f.ereignisse.len(),
            w.haushalte.len(),
            w.taler
        );
    }
    let fl: Vec<&Fluss> = v.iter().map(|x| &x.2).collect();
    let summe = |g: &dyn Fn(&fluss::Viertel) -> u32| fl.iter().flat_map(|f| &f.viertel).map(g).sum::<u32>() as f64;
    let alle = summe(&|x| x.minuten) / 100.;
    println!(
        "Zusammen: {:.1} % der Minuten lohnend, {:.1} % irgendwas, {:.1} % planbar, {:.1} % Entscheidung oder Plan, in {:.1} % der leeren ein Handgriff",
        summe(&|x| x.lohnend) / alle,
        summe(&|x| x.irgendwas) / alle,
        summe(&|x| x.planbar) / alle,
        summe(&|x| x.eins_von_beiden) / alle,
        100. * summe(&|x| x.handgriff) / (summe(&|x| x.minuten) - summe(&|x| x.lohnend)).max(1.)
    );
    viertel(&fl);
    ereignisse(&fl);
    stunden(&fl);
    if std::env::var_os("MINUTEN").is_some() {
        minuten(&fl);
    }
    if std::env::var_os("LISTE").is_some() {
        for (saat, _, f) in &v {
            for e in &f.ereignisse {
                println!("{saat} {:>5.1} min {:?} {} {}{}", e.zeit / 60., e.klasse, if e.lohnt { "lohnt" } else { "-" }, e.was, if e.wieder { " (wieder)" } else { "" });
            }
        }
    }
}
/// Of all minutes of an hour: a small question, a big decision, something to plan, and none of them.
fn stunden(fl: &[&Fluss]) {
    println!("\nStunde  kleine Frage  große Entscheidung  Plan   nichts davon   große Dinge je Tal");
    for h in 0..fl.iter().map(|f| f.minuten.len().div_ceil(60)).max().unwrap_or(0) {
        let m: Vec<_> = fl.iter().flat_map(|f| f.minuten.iter().skip(h * 60).take(60)).collect();
        let p = |g: &dyn Fn(&fluss::Minute) -> bool| 100. * m.iter().filter(|x| g(x)).count() as f64 / m.len().max(1) as f64;
        let mut was: BTreeMap<&str, usize> = BTreeMap::new();
        fl.iter().flat_map(|f| &f.ereignisse).filter(|e| e.gross && e.lohnt && (e.zeit / 3600.) as usize == h).for_each(|e| *was.entry(&e.was).or_default() += 1);
        let was: Vec<_> = was.iter().map(|(k, n)| format!("{k} {:.1}", *n as f64 / fl.len() as f64)).collect();
        println!(
            "{:>6}  {:>10.0} %  {:>16.0} %  {:>3.0} %  {:>10.0} %   {}",
            h + 1,
            p(&|x| x.klein),
            p(&|x| x.gross),
            p(&|x| x.plan),
            p(&|x| !x.klein && !x.gross && !x.plan),
            was.join(", ")
        );
    }
}
/// The first hour, minute by minute: in how many of the valleys, and what begins in the first of them.
fn minuten(fl: &[&Fluss]) {
    println!("\nMinute  Lehre  kleine Frage  große  Plan  nichts  höchstens offen  im ersten Tal beginnt");
    for k in 0..60 {
        let m: Vec<_> = fl.iter().filter_map(|f| f.minuten.get(k)).collect();
        let p = |g: &dyn Fn(&fluss::Minute) -> bool| 100 * m.iter().filter(|x| g(x)).count() / m.len().max(1);
        let neu: Vec<_> = fl[0].ereignisse.iter().filter(|e| (e.zeit / 60.) as usize == k).map(|e| e.was.as_str()).collect();
        println!(
            "{k:>6} {:>4} % {:>11} % {:>4} % {:>3} % {:>5} %  {:>15}  {}",
            p(&|x| x.lehre),
            p(&|x| x.klein),
            p(&|x| x.gross),
            p(&|x| x.plan),
            p(&|x| !x.klein && !x.gross && !x.plan && !x.lehre),
            m.iter().map(|x| x.fragen).max().unwrap_or(0),
            neu.join(", ")
        );
    }
}
fn viertel(fl: &[&Fluss]) {
    println!(
        "\nViertel  Minuten ohne        längste Lücke       ohne Plan   dringend zugleich      tickend      je Tal: Botengang  Anekdote  Konflikt  Abwägen  Plan  Markt  Kampf  wiederholt"
    );
    println!("         lohnend/alles/Plan  Mittel  schlimmste  Mittel      Mittel  höchst  >3 (s)  höchst  ≥3 (s)");
    for q in 0..fl.iter().map(|f| f.viertel.len()).max().unwrap_or(0) {
        let t: Vec<_> = fl.iter().filter_map(|f| f.viertel.get(q)).filter(|x| x.minuten > 0).collect();
        if t.is_empty() {
            continue;
        }
        let n = t.len() as f64;
        let im = |g: &dyn Fn(&fluss::Viertel) -> f64| t.iter().map(|x| g(x)).sum::<f64>() / n;
        let von = |g: &dyn Fn(&fluss::Ereignis) -> bool| fl.iter().flat_map(|f| &f.ereignisse).filter(|e| (e.zeit / fluss::VIERTEL) as usize == q && g(e)).count() as f64 / n;
        let k = |k: wert::Klasse| von(&|e| e.klasse == k);
        use wert::Klasse::*;
        println!(
            "{:>3}–{:<3}  {:>5.1} {:>5.1} {:>5.1}  {:>6.0} s {:>6.0} s  {:>6.0} s   {:>5.1} {:>6}  {:>6.0}  {:>6}  {:>6.0}  {:>13.1} {:>9.1} {:>9.1} {:>8.1} {:>5.1} {:>6.1} {:>6.1} {:>10.1}",
            q * 15,
            q * 15 + 15,
            im(&|x| (x.minuten - x.lohnend) as f64),
            im(&|x| (x.minuten - x.irgendwas) as f64),
            im(&|x| (x.minuten - x.planbar) as f64),
            im(&|x| x.laengste),
            t.iter().map(|x| x.laengste).fold(0., f64::max),
            im(&|x| x.planlos),
            im(&|x| x.dringend as f64),
            t.iter().map(|x| x.dringend).max().unwrap_or(0),
            im(&|x| x.gedraenge),
            t.iter().map(|x| x.tickend).max().unwrap_or(0),
            im(&|x| x.dreifach),
            k(Botengang),
            k(Anekdote),
            k(Konflikt),
            k(Abwaegen),
            k(Plan),
            k(Markt),
            k(Kampf),
            von(&|e| e.wieder)
        );
    }
}
fn gruende<'a>(luecken: impl Iterator<Item = &'a fluss::Luecke>, n: f64) {
    let mut warum: BTreeMap<&str, (usize, f64)> = BTreeMap::new();
    for l in luecken {
        let x = warum.entry(&l.warum).or_default();
        *x = (x.0 + 1, x.1 + l.dauer / 60.);
    }
    let mut w: Vec<_> = warum.into_iter().collect();
    w.sort_by(|a, b| b.1.1.total_cmp(&a.1.1));
    for (k, x) in w.iter().take(14) {
        println!("  {:>5.1} {:>6.1}  {k}", x.0 as f64 / n, x.1 / n);
    }
}
fn ereignisse(fl: &[&Fluss]) {
    let n = fl.len() as f64;
    let mut was: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    let (mut fragen, mut boten, mut echt) = (0, 0, 0);
    for e in fl.iter().flat_map(|f| &f.ereignisse) {
        let x = was.entry(&e.was).or_default();
        *x = (x.0 + 1, x.1 + e.wieder as usize);
        use wert::Klasse::*;
        if matches!(e.klasse, Botengang | Anekdote | Konflikt | Abwaegen) {
            fragen += 1;
            boten += (e.klasse == Botengang) as usize;
            echt += (e.klasse == Konflikt && e.lohnt) as usize;
        }
    }
    let p = |a: usize| 100. * a as f64 / fragen.max(1) as f64;
    println!("\nWas Leute an einen herantragen: {:.1} je Tal, davon {:.0} % Botengänge, {:.0} % echte Konflikte", fragen as f64 / n, p(boten), p(echt));
    for h in 0..fl.iter().map(|f| f.viertel.iter().filter(|x| x.minuten > 0).count().div_ceil(4)).max().unwrap_or(0) {
        let g: Vec<_> = fl.iter().flat_map(|f| &f.ereignisse).filter(|e| e.geschichte && (e.zeit / 3600.) as usize == h).collect();
        println!(
            "Geschichten in Stunde {}: {:.1} je Tal, davon {:.1} mit Folge, {:.1} lohnend",
            h + 1,
            g.len() as f64 / n,
            g.iter().filter(|e| e.folge).count() as f64 / n,
            g.iter().filter(|e| e.lohnt).count() as f64 / n
        );
    }
    let klein = fl.iter().map(|f| f.ereignisse.iter().filter(|e| e.was.starts_with("Klein")).map(|e| &e.was).collect::<std::collections::BTreeSet<_>>().len()).sum::<usize>();
    println!("Von {} kleinen Geschichten am Ende schon erzählt: {:.1}", regeln::klein::KLEIN.len(), klein as f64 / n);
    println!("Was zu jeder Lücke über 60 s gerade keine Geschichte kommen ließ (Zahl, Minuten je Tal):");
    gruende(fl.iter().flat_map(|f| &f.luecken), n);
    println!("Was über 60 s jedem eigenen Plan im Weg stand (Zahl, Minuten je Tal):");
    gruende(fl.iter().flat_map(|f| &f.planluecken), n);
    let mut w: Vec<_> = was.into_iter().collect();
    w.sort_by_key(|x| std::cmp::Reverse((x.1.1, x.1.0)));
    println!("Was sich binnen einer Stunde wiederholt (je Tal gesamt, davon wieder):");
    for (k, x) in w.iter().filter(|x| x.1.1 > 0).take(25) {
        println!("  {:>5.1} {:>6.1}  {k}", x.0 as f64 / n, x.1 as f64 / n);
    }
}
