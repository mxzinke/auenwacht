//! What the grown-ups of a village do by daylight, and how much of it has a purpose: zweck [SEEDS]
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{leute::*, *};
use std::collections::BTreeMap;

const TAGE: [f64; 5] = [1., 5., 12., 24., 40.];
type Zahl = BTreeMap<&'static str, u32>;
fn was(w: &Welt, m: &Mensch) -> &'static str {
    let tut = |f: &dyn Fn(&Haltung, &Wirkung) -> bool| m.plan.iter().any(|t| matches!(t, Tun::Tu(h, _, x) if f(h, x)));
    if m.krank || m.wund > 0 {
        return "krank";
    }
    if m.traegt.is_some() || m.fuhre != Fuhre::Hand || tut(&|_, x| matches!(x, Wirkung::Nimm(..) | Wirkung::Gib(..))) {
        return "traegt";
    }
    if tut(&|_, x| matches!(x, Wirkung::Bauen(_) | Wirkung::Decken(_) | Wirkung::Abtragen(_))) {
        return "baut";
    }
    if tut(&|_, x| matches!(x, Wirkung::Mittag | Wirkung::Pause | Wirkung::Abend | Wirkung::Abendbrot)) {
        return "isst";
    }
    if tut(&|h, x| {
        !matches!(x, Wirkung::Nichts | Wirkung::Zeche | Wirkung::Prost(_) | Wirkung::Anrede(..))
            || matches!(h, Haltung::Jaeten | Haltung::Fegen | Haltung::Haemmern | Haltung::Saegen)
    }) {
        return "arbeitet";
    }
    if m.drin.is_some() {
        return "drin";
    }
    if m.posten.is_some() || w.bau(m.arbeit.unwrap_or(0)).is_some_and(|b| b.art.wehr() || b.art == bauen::Art::Wachturm) {
        return "Wache";
    }
    if tut(&|h, _| matches!(h, Haltung::Reden | Haltung::Lachen | Haltung::Zeigen)) || matches!(m.haltung, Haltung::Reden | Haltung::Lachen) {
        return "o: schwatzt";
    }
    if tut(&|h, _| matches!(h, Haltung::Sitzen | Haltung::Hinsetzen)) || m.haltung == Haltung::Sitzen {
        return "o: sitzt";
    }
    if matches!(m.haltung, Haltung::Gehen | Haltung::Rennen) {
        return "o: geht umher";
    }
    "o: steht/sonst"
}
fn lauf(saat: u64) -> Vec<(usize, usize, usize, usize, Zahl, Zahl)> {
    let (mut w, mut s, mut aus) = (Welt::neu(saat), spieler::Suche::default(), vec![]);
    for tag in TAGE {
        let (mut frei, mut fest) = (Zahl::new(), Zahl::new());
        while w.zeit < (tag + 0.75) * TAG as f64 {
            w.schritt();
            let t = (w.zeit * 10.) as u64;
            if t % 100 == 0 {
                spieler::regiere(&mut w, &mut s);
            }
            if w.zeit >= tag * TAG as f64 && t % 20 == 0 && w.arbeitszeit() {
                for m in w.dorf().filter(|m| m.wer != Wer::Kind) {
                    *if m.arbeit.is_some() { &mut fest } else { &mut frei }.entry(was(&w, m)).or_default() += 1;
                }
            }
        }
        let gross = w.dorf().filter(|m| m.wer != Wer::Kind).count();
        aus.push((w.dorf().count(), gross, w.dorf().filter(|m| m.wer != Wer::Kind && m.arbeit.is_none()).count(), w.bauten.len(), frei, fest));
    }
    aus
}
fn main() {
    let n: u64 = std::env::args().nth(1).and_then(|x| x.parse().ok()).unwrap_or(6);
    let alle: Vec<_> = std::thread::scope(|s| (0..n).map(|x| s.spawn(move || lauf(x))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
    for (i, tag) in TAGE.iter().enumerate() {
        let m = |f: &dyn Fn(&(usize, usize, usize, usize, Zahl, Zahl)) -> usize| alle.iter().map(|l| f(&l[i])).sum::<usize>() as f32 / n as f32;
        println!("== Tag {tag}: {:.0} Leute, {:.0} Erwachsene, davon ohne feste Stelle {:.0}, {:.0} Bauten", m(&|l| l.0), m(&|l| l.1), m(&|l| l.2), m(&|l| l.3));
        for (name, k) in [("ohne Stelle", 0), ("mit Stelle", 1)] {
            let mut z = Zahl::new();
            alle.iter().for_each(|l| if k == 0 { &l[i].4 } else { &l[i].5 }.iter().for_each(|(a, b)| *z.entry(a).or_default() += b));
            let g = z.values().sum::<u32>().max(1) as f32;
            let ohne: u32 = z.iter().filter(|x| x.0.starts_with("o:")).map(|x| x.1).sum();
            println!(
                "  {name:12} ohne Zweck {:3.0} % | {}",
                ohne as f32 * 100. / g,
                z.iter().map(|(a, b)| format!("{a} {:.0}", *b as f32 * 100. / g)).collect::<Vec<_>>().join(", ")
            );
        }
    }
}
