//! cargo run --profile proben --example winterprobe -- [seeds] [first] [years]
//! Three lords through the first winters: one who looks ahead and sees to everything, one who does so by halves, one who only builds.
//! What the village has when winter comes, and what it costs.
//! NEU=1 starts like a new game does today, with tents and neighbours. Then each cold hour is also sorted by what was missing:
//! somebody to carry wood that lies in store, an axe for trunks that do, a thaler while a dealer has some, or all of it.
//! STAND=folder keeps the villages there in November and takes them up again: a comparison then plays nothing but the winter.
//! With OHNE=1 the wood in store is gone by then and no axe is swung.
//! WIRT=1,2 leaves out the careful lord.
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::welt::{Tod, Was};
use regeln::*;
use spieler::winter::Wirt;

fn lauf(saat: u64, wirt: Wirt, jahre: u32) -> Vec<String> {
    let neu = std::env::var_os("NEU").is_some();
    let mut w = if neu {
        let wie = gruendung::Aufbruch::vorschlag(saat);
        let mut w = Welt::gross_gegruendet(saat, &wie);
        w.sitze_beziehen(wie.friedlich);
        w
    } else {
        Welt::neu(saat)
    };
    let mut s = wirt.suche();
    let stand = std::env::var("STAND").ok().map(|d| format!("{d}/{wirt:?}-{saat}.json"));
    let geladen = stand.as_ref().and_then(|p| std::fs::read_to_string(p).ok()).map(|t| w = Welt::laden(&t).unwrap()).is_some();
    if std::env::var_os("OHNE").is_some() {
        for id in w.bauten.iter().filter(|b| b.art == Art::Holzfaeller).map(|b| b.id).collect::<Vec<_>>() {
            let _ = w.befehl(Befehl::Betrieb(id, bauen::Betrieb::Steht));
        }
        for x in [Ware::Stamm, Ware::Brennholz] {
            let weg: i64 =
                w.bauten.iter_mut().map(|b| std::mem::take(&mut b.lager[x]) as i64).sum::<i64>() + w.dinge.iter().filter(|d| d.ware == x).map(|d| d.menge as i64).sum::<i64>();
            w.dinge.retain(|d| d.ware != x);
            w.buch.rein[x as usize] -= weg;
        }
    }
    let mut offen = stand.filter(|_| !geladen);
    let (mut monate, mut woran, mut truhe) = ([0; 12], [0; 4], vec![]);
    let mut aus = vec![];
    let (mut gelesen, mut h) = (0, 99);
    let (mut tote, mut weg, mut kalt, mut hunger, mut krank, mut anfang, mut lagen, mut gewaehlt) = ([0; 3], 0, 0, 0, 0, String::new(), 0, 0);
    let mut bekannt = vec![];
    while w.jahr() < jahre || w.im_jahr() < 2 {
        w.schritt();
        if w.im_jahr() == kalender::am(11, 1)
            && let Some(p) = offen.take()
        {
            std::fs::write(p, w.speichern()).unwrap();
        }
        if w.takt % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
            gewaehlt += spieler::winter::wirtschafte(&mut w, wirt);
        }
        for o in w.winterlagen() {
            if !bekannt.contains(&o.id) {
                bekannt.push(o.id);
                lagen += 1;
                if std::env::var_os("LAGEN").is_some() {
                    println!("{saat} {wirt:?} {} {:.0} Uhr {:?}", w.datum(), w.stunde(), o.lage);
                }
            }
        }
        let neu = (w.gemeldet - gelesen).min(w.meldungen.len() as u64) as usize;
        gelesen = w.gemeldet;
        for m in w.meldungen.iter().rev().take(neu) {
            match m.was {
                Was::Tot(_, Tod::Kaelte) => tote[0] += 1,
                Was::Tot(_, Tod::Hunger) => tote[1] += 1,
                Was::Tot(..) => tote[2] += 1,
                Was::Wegzug(_) => weg += 1,
                Was::Krank(_) => krank += 1,
                _ => {}
            }
        }
        if w.stunde() as u32 != h {
            h = w.stunde() as u32;
            let friert = w.haushalte.iter().filter(|h| h.kalt() >= 1.).count();
            kalt += friert;
            monate[(w.im_jahr() / kalender::JE_MONAT) as usize] += friert;
            if friert > 0 {
                let holz = w.bestand(Ware::Brennholz) + w.bestand(Ware::Kohle);
                let wagen = w.haendler.iter().any(|h| h.da && h.wagen[Ware::Brennholz] > 0);
                woran[if holz > 0 {
                    0
                } else if wagen {
                    2
                } else if w.bestand(Ware::Stamm) > 0 {
                    1
                } else {
                    3
                }] += friert;
            }
            if h == 12 {
                truhe.push(format!(
                    "{}:{}t{}b{}h{}s{}k{:.0}",
                    w.im_jahr(),
                    w.taler,
                    w.bestellt[Ware::Brennholz as usize],
                    w.bestand(Ware::Brennholz),
                    w.bestand(Ware::Stamm),
                    w.haushalte.len(),
                    w.haushalte.iter().map(|h| h.kalt()).sum::<f32>()
                ));
            }
            hunger += w.haushalte.iter().filter(|h| h.hunger() >= 1.).count();
            if h == 6 && w.im_jahr() == kalender::WINTER {
                let a = w.winteraussicht();
                anfang = format!("{} Leute, Essen {:.1} d, Holz {:.1} d", w.einwohner(), a.essen, a.holz);
                (tote, weg, kalt, hunger, krank, lagen, gewaehlt) = ([0; 3], 0, 0, 0, 0, 0, 0);
            }
            if h == 6 && w.im_jahr() == 1 && w.jahr() > 0 {
                aus.push(format!(
                    "Saat {saat:2} {wirt:?} Jahr {}{}: {anfang} | kalt {kalt} h, Hunger {hunger} h, krank {krank}, erfroren {}, verhungert {}, sonst {}, fort {weg} | {} Leute, {:?}, Laune {:.2} | Anlässe {lagen}, entschieden {gewaehlt}",
                    w.jahr(),
                    if w.jahrbuch.gelesen.as_ref().is_some_and(|s| s.streng) { " streng" } else { "" },
                    tote[0],
                    tote[1],
                    tote[2],
                    w.einwohner(),
                    w.rang,
                    w.frohe(),
                ));
            }
        }
    }
    if neu {
        aus.push(format!("Saat {saat:2} {wirt:?} NEU kalt je Monat {monate:?}, liegt/Axt/Taler/nichts {woran:?} | {}", truhe[truhe.len().saturating_sub(12)..].join(" ")));
    }
    w.bilanz().unwrap();
    aus
}
fn main() {
    let zahl = |k: usize, sonst: u64| std::env::args().nth(k).and_then(|x| x.parse().ok()).unwrap_or(sonst);
    let (n, ab, jahre) = (zahl(1, 4), zahl(2, 0), zahl(3, 1) as u32);
    let wer = std::env::var("WIRT").unwrap_or("0,1,2".into());
    let faelle: Vec<_> = Wirt::ALLE.into_iter().enumerate().filter(|(i, _)| wer.contains(&i.to_string())).flat_map(|(_, a)| (ab..ab + n).map(move |s| (a, s))).collect();
    let k = std::sync::atomic::AtomicUsize::new(0);
    let faeden = std::env::var("FADEN").ok().and_then(|x| x.parse().ok()).unwrap_or(8);
    std::thread::scope(|t| {
        for _ in 0..faeden {
            t.spawn(|| {
                while let Some(&(a, s)) = faelle.get(k.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    lauf(s, a, jahre).into_iter().for_each(|z| println!("{z}"));
                }
            });
        }
    });
}
