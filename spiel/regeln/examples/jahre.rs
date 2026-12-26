//! cargo run --release --example jahre -- [days] [seeds] [first seed]
//! Whole years without a picture, one line a seed: when each rank came, what kept newcomers away,
//! who froze, whether goods come in as fast as they go out, and a sum over the whole story.
//! The same seed must give the same sum before and after a change that only makes things faster.
//! FADEN=n threads (6), ABENDE=1 one line a day, SCHRITT=5 only every fifth seed, all of one kind of valley, EINFACH=1 the plain stand-in of the tests instead of the careful one.
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{
    welt::{Grund, Tod, Was},
    wunsch::Rang,
    *,
};
use std::time::Instant;
/// Time this thread really had a core, so that a busy machine does not count. Elsewhere the clock on the wall.
struct Uhr(Instant, Option<f64>);
impl Uhr {
    fn kern() -> Option<f64> {
        std::fs::read_to_string("/proc/thread-self/schedstat").ok()?.split(' ').next()?.parse::<f64>().ok().map(|n| n * 1e-9)
    }
    fn neu() -> Self {
        Self(Instant::now(), Self::kern())
    }
    fn elapsed(&self) -> f32 {
        self.1.zip(Self::kern()).map_or(self.0.elapsed().as_secs_f32(), |(a, b)| (b - a) as f32)
    }
}

const TAGE_IM_JAHR: usize = JAHRESZEIT as usize * 4;

#[derive(Default)]
struct Lauf {
    saat: u64,
    summe: u64,
    sekunden: f32,
    /// Of these the stand-in took so many, the rest is the game.
    spieler: f32,
    schritte: u64,
    /// Minutes of play until each rank, and until the free town.
    rang: [f64; 7],
    /// Mornings on which families could have come, by what kept them away: nothing, hunger, roof, mood, no house.
    zuzug: [[u32; 5]; 4],
    /// Of the hungry mornings: an empty larder, one family, several. And mornings on which only a single missed supper was to blame, which is forgiven.
    hungrig: [u32; 4],
    spitze: usize,
    leute: usize,
    /// Dead of hunger, cold, fight; those who left.
    tote: [u32; 4],
    weg: u32,
    /// Households at their coldest in each winter.
    frost: Vec<usize>,
    hunger: Vec<usize>,
    /// Loads made and used in the last whole year.
    jahr: [[i64; 2]; WAREN],
    bestand: [i64; WAREN],
    fehlt: String,
    /// The purse every evening.
    beutel: Vec<i32>,
}
fn misch(h: &mut u64, x: u64) {
    *h = (*h ^ x).wrapping_mul(0x100000001b3).rotate_left(23);
}
/// Everybody's place to the last bit, all stores, the purse and the dice.
fn summe(h: &mut u64, w: &Welt) {
    misch(h, w.zufall.0);
    misch(h, w.taler as u64);
    for m in &w.leute {
        misch(h, m.id as u64 ^ (m.ort[0].to_bits() as u64) << 32 ^ m.ort[1].to_bits() as u64);
        misch(h, m.haltung as u64 ^ (m.seit.to_bits() as u64) << 8);
    }
    for b in &w.bauten {
        misch(h, b.id as u64 ^ (b.fortschritt.to_bits() as u64) << 32);
        b.lager.0.iter().for_each(|n| misch(h, *n as u64));
    }
    w.haushalte.iter().for_each(|x| misch(h, x.laune.to_bits() as u64));
}
fn spiele(saat: u64, tage: u32) -> Lauf {
    let mut w = Welt::neu(saat);
    let (start, uhr, abende) = (w.zeit, Uhr::neu(), std::env::var_os("ABENDE").is_some());
    let mut s = spieler::Suche::default();
    s.tuechtig = std::env::var_os("EINFACH").is_none();
    let mut l = Lauf { saat, rang: [f64::NAN; 7], ..Default::default() };
    let (mut stunde, mut gelesen) = (99, 0);
    let mut buch = w.buch.clone();
    while w.tag() < tage {
        w.schritt();
        l.schritte += 1;
        if (w.zeit * 10.).round() as u64 % 100 == 0 {
            let denkt = Uhr::neu();
            spieler::regiere(&mut w, &mut s);
            l.spieler += denkt.elapsed();
        }
        let neu = (w.gemeldet - gelesen).min(w.meldungen.len() as u64) as usize;
        gelesen = w.gemeldet;
        for m in w.meldungen.iter().rev().take(neu) {
            match m.was {
                Was::Rang(r) => l.rang[r as usize] = (m.zeit - start) / 60.,
                Was::Frei => l.rang[6] = (m.zeit - start) / 60.,
                Was::Tot(_, t) => {
                    l.tote[match t {
                        Tod::Hunger => 0,
                        Tod::Kaelte => 1,
                        Tod::Kampf => 2,
                        Tod::Alter => 3,
                    }] += 1
                }
                Was::Wegzug(_) => l.weg += 1,
                _ => {}
            }
        }
        let h = w.stunde() as u32;
        if h == stunde {
            continue;
        }
        stunde = h;
        let jahr = w.tag() as usize / TAGE_IM_JAHR;
        l.frost.resize(l.frost.len().max(jahr + 1), 0);
        l.hunger.resize(l.frost.len(), 0);
        l.frost[jahr] = l.frost[jahr].max(w.haushalte.iter().filter(|h| h.kalt >= 1.).count());
        l.hunger[jahr] = l.hunger[jahr].max(w.haushalte.iter().filter(|h| h.hunger >= 1.).count());
        summe(&mut l.summe, &w);
        match h {
            4 if w.tag() % 2 == 1 => {
                let k = match w.zuzug_scheut() {
                    Some(Grund::Hunger) => 1,
                    Some(Grund::KeinDach) => 2,
                    Some(_) => 3,
                    None if w.leere_haeuser() == 0 => 4,
                    None => 0,
                };
                l.zuzug[w.jahreszeit() as usize][k] += 1;
                match w.zuzug_haelt() {
                    Some(regeln::zuzug::Haelt::Vorrat) => l.hungrig[0] += 1,
                    Some(regeln::zuzug::Haelt::Hunger(v)) => l.hungrig[1 + (v.len() > 1) as usize] += 1,
                    None if w.haushalte.iter().any(|h| h.hunger > 0.) => l.hungrig[3] += 1,
                    _ => {}
                }
            }
            21 => {
                l.spitze = l.spitze.max(w.dorf().count());
                l.beutel.push(w.taler);
                w.bilanz().unwrap_or_else(|e| panic!("Saat {saat} Tag {}: {e}", w.tag()));
                if w.tag() as usize % TAGE_IM_JAHR == TAGE_IM_JAHR - 1 {
                    for i in 0..WAREN {
                        l.jahr[i] = [w.buch.rein[i] - buch.rein[i], w.buch.raus[i] - buch.raus[i]];
                    }
                    buch = w.buch.clone();
                }
                if abende {
                    let lager: Vec<_> = Ware::ALLE.iter().filter(|&&x| w.bestand(x) > 0).map(|&x| format!("{} {}", x.name(), w.bestand(x))).collect();
                    let fehlt: Vec<_> = w.bedingungen().iter().filter(|b| b.ist < b.soll).map(|b| format!("{} {:.2}/{}", b.was, b.ist, b.soll)).collect();
                    if w.rang >= Rang::Marktflecken {
                        let wand = w.bauten.iter().filter(|b| b.art.wehr());
                        println!(
                            "{saat:>3} Ring {:?}, Wehrbauten {} davon fertig {}, Türme {:?}",
                            w.ring_vorschlag().map(|r| r.len()),
                            wand.clone().count(),
                            wand.filter(|b| b.fertig()).count(),
                            w.bauten.iter().filter(|b| b.art == Art::Wachturm).map(|b| (b.fertig(), w.dorf().filter(|m| m.arbeit == Some(b.id)).count())).collect::<Vec<_>>()
                        );
                        println!(
                            "{saat:>3} Herren {:?}, {} erfüllt, Auftrag {:?}, Wachen {}, Waffen {}",
                            w.herren.gunst,
                            w.herren.erfuellt,
                            w.herren.auftrag.as_ref().map(|a| (a.ziel, a.gebracht, a.bis)),
                            w.dorf().filter(|m| w.ist_wache(m)).count(),
                            w.bestand(Ware::Waffen)
                        );
                    }
                    println!(
                        "{saat:>3} Tag {:>3} J{} {:?} Leute {} Haush. {} leer {} frei {} froh {:.2} scheut {:?} Taler {} Bau {} | {} | {}",
                        w.tag(),
                        w.jahreszeit(),
                        w.rang,
                        w.dorf().count(),
                        w.haushalte.len(),
                        w.leere_haeuser(),
                        w.dorf().filter(|m| m.tauglich() && m.arbeit.is_none()).count(),
                        w.frohe(),
                        w.zuzug_scheut(),
                        w.taler,
                        w.bauten.iter().filter(|b| !b.fertig()).map(|b| format!("{:?}", b.art)).collect::<Vec<_>>().join(","),
                        fehlt.join(" "),
                        lager.join(", ")
                    );
                }
            }
            _ => {}
        }
        if w.dorf().count() == 0 {
            break;
        }
    }
    // The whole save, to the last letter.
    w.speichern().bytes().for_each(|b| misch(&mut l.summe, b as u64));
    l.leute = w.dorf().count();
    l.bestand = w.alles();
    l.sekunden = uhr.elapsed();
    l.fehlt = w.bedingungen().iter().filter(|b| b.ist < b.soll).map(|b| format!("{} {:.2}/{}", b.was, b.ist, b.soll)).collect::<Vec<_>>().join(" ");
    l
}
fn main() {
    let zahl = |k: usize, sonst: u64| std::env::args().nth(k).and_then(|x| x.parse().ok()).unwrap_or(sonst);
    let (tage, n, ab) = (zahl(1, 160) as u32, zahl(2, 6), zahl(3, 0));
    let faeden = std::env::var("FADEN").ok().and_then(|x| x.parse().ok()).unwrap_or(6);
    let schritt = std::env::var("SCHRITT").ok().and_then(|x| x.parse().ok()).unwrap_or(1);
    let naechste = std::sync::atomic::AtomicU64::new(ab);
    let mut alle: Vec<Lauf> = std::thread::scope(|s| {
        let h: Vec<_> = (0..faeden)
            .map(|_| {
                s.spawn(|| {
                    let mut v = vec![];
                    loop {
                        let k = naechste.fetch_add(schritt, std::sync::atomic::Ordering::Relaxed);
                        if k >= ab + n * schritt {
                            return v;
                        }
                        v.push(spiele(k, tage));
                    }
                })
            })
            .collect();
        h.into_iter().flat_map(|x| x.join().unwrap()).collect()
    });
    alle.sort_by_key(|l| l.saat);
    for l in &alle {
        println!(
            "Saat {:>3} {:016x} {:5.1} s {:5.1} µs | Rang min {:.0?} | Leute {} Spitze {} | tot {:?} weg {} | Frost {:?} Hunger {:?} | {}",
            l.saat,
            l.summe,
            l.sekunden,
            l.sekunden * 1e6 / l.schritte as f32,
            &l.rang[1..],
            l.leute,
            l.spitze,
            l.tote,
            l.weg,
            l.frost,
            l.hunger,
            l.fehlt
        );
    }
    println!("\nRang: Mitte und 80 % in Minuten, erreicht von {n}");
    for (k, name) in Rang::ALLE.iter().map(|r| r.name()).chain(["Freie Stadt"]).enumerate().skip(1) {
        let mut v: Vec<f64> = alle.iter().map(|l| if l.rang[k].is_nan() { f64::INFINITY } else { l.rang[k] }).collect();
        v.sort_by(f64::total_cmp);
        let mut arten: Vec<(f64, usize)> = vec![];
        for &x in &v {
            match arten.last_mut() {
                Some(a) if a.0 == x => a.1 += 1,
                _ => arten.push((x, 1)),
            }
        }
        let arten = if arten.len() < 6 { format!("{arten:.0?}") } else { String::new() };
        println!("  {name:13} {:5.0} {:5.0}  {} {arten}", v[v.len() / 2], v[(v.len() * 4 / 5).min(v.len() - 1)], v.iter().filter(|x| x.is_finite()).count());
    }
    println!("Zuzugsmorgen je Jahreszeit: frei, Hunger, kein Dach, Laune, kein leeres Haus");
    for j in 0..4 {
        println!("  {} {:?}", ["Frühling", "Sommer  ", "Herbst  ", "Winter  "][j], (0..5).map(|k| alle.iter().map(|l| l.zuzug[j][k]).sum::<u32>()).collect::<Vec<_>>());
    }
    println!("Hungrige Morgen: leere Kammer, eine Familie, mehrere, verziehen {:?}", (0..4).map(|k| alle.iter().map(|l| l.hungrig[k]).sum::<u32>()).collect::<Vec<_>>());
    println!("Beutel am Abend: Mitte, kleinster, größter");
    for t in (9..tage as usize).step_by(10) {
        let mut v: Vec<i32> = alle.iter().filter_map(|l| l.beutel.get(t).copied()).collect();
        v.sort();
        if !v.is_empty() {
            println!("  Tag {:>3} {:5} {:5} {:5}", t + 1, v[v.len() / 2], v[0], v[v.len() - 1]);
        }
    }
    let jahre = tage as usize / TAGE_IM_JAHR;
    for j in 0..jahre.max(1) {
        let v = |f: fn(&Lauf) -> &Vec<usize>| alle.iter().filter(|l| f(l).get(j).is_some_and(|n| *n > 0)).count();
        println!("Jahr {}: Frost in {}, Hunger in {} von {n} Dörfern", j + 1, v(|l| &l.frost), v(|l| &l.hunger));
    }
    if tage as usize >= TAGE_IM_JAHR {
        println!("Letztes ganzes Jahr, Mittel je Dorf: gemacht und gekauft, verbraucht und verkauft, am Ende da");
        let mut schief = vec![];
        for w in Ware::ALLE {
            let i = w as usize;
            let mittel = |f: &dyn Fn(&Lauf) -> i64| alle.iter().map(f).sum::<i64>() as f32 / n as f32;
            let (rein, raus, da) = (mittel(&|l| l.jahr[i][0]), mittel(&|l| l.jahr[i][1]), mittel(&|l| l.bestand[i]));
            // More than a tenth goes out than comes in, and the store lasts less than a season.
            // Less than a load a day is somebody's present, not an economy.
            let kippt = raus > TAGE_IM_JAHR as f32 && raus > rein * 1.1 && da < raus / 4.;
            println!("  {:10} {rein:6.0} {raus:6.0} {da:6.0} {}", w.name(), if kippt { "zehrt" } else { "" });
            schief.extend(kippt.then_some(w.name()));
        }
        println!("Wirtschaft: {}", if schief.is_empty() { "im Gleichgewicht".into() } else { format!("nicht im Gleichgewicht, es fehlt {}", schief.join(", ")) });
    }
    println!(
        "{:.1} s Rechenzeit, davon der Testspieler {:.1} s, je Dorf höchstens {:.1} s",
        alle.iter().map(|l| l.sekunden).sum::<f32>(),
        alle.iter().map(|l| l.spieler).sum::<f32>(),
        alle.iter().map(|l| l.sekunden).fold(0., f32::max)
    );
}
