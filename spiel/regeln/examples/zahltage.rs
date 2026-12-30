//! Two years with the neighbours. Build with werkzeug/dran bau cargo build --profile proben -p regeln --example zahltage.
//! FADEN limits the workers (default 3). SPUR shows the supplies and purses when the village needs help.
//! With NACHLAUF also follow late first pay days and the one after them, for up to two extra rounds plus one day.
//! Run with werkzeug/dran probe "$CARGO_TARGET_DIR/proben/examples/zahltage" [lands] [first seed] [10 5 25 0].
//! 0 here means the spendthrift at ten per cent, who gives everything to the village until the first pay day. One line per day and land.
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{
    kalender::{JAHR, RUNDE},
    kasse::Posten,
    welt::{Tod, Was},
    *,
};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

// Finish the other lands even when one has lost goods. Money must balance on every single day.
static WARENFEHLER: AtomicBool = AtomicBool::new(false);

#[derive(Clone)]
struct Stand {
    w: Welt,
    s: spieler::Suche,
    start: f64,
    gestern: Vec<[i32; kasse::POSTEN]>,
}

fn lauf(saat: u64, fall: u8, beide: bool) {
    let wie = gruendung::Aufbruch::vorschlag(saat);
    let mut w = Welt::gross_gegruendet(saat, &wie);
    w.sitze_beziehen(wie.friedlich);
    let mut s = spieler::Suche::default();
    s.tuechtig = true;
    s.satz = Some(if fall == 0 { 10 } else { fall });
    let start = w.uhr();
    let stand = Stand { w, s, start, gestern: Vec::new() };
    stand.spiele(saat, fall, 1, beide);
}
impl Stand {
    fn spiele(mut self, saat: u64, fall: u8, ab: u32, beide: bool) {
        let ende = 2 * JAHR;
        let nachlauf = std::env::var_os("NACHLAUF").is_some();
        let mut zusammen = beide;
        for tag in ab..=ende + 2 * RUNDE + 1 {
            if tag > ende && (!nachlauf || self.w.zahlt_sold() && tag > self.w.kasse.ab + RUNDE) {
                break;
            }
            // The two ten-per-cent players do exactly the same until the market rights.
            // Those are awarded in the evening, pay is announced the following morning.
            if zusammen && self.w.rang >= wunsch::Rang::Marktflecken {
                assert!(!self.w.zahlt_sold());
                self.clone().spiele(saat, 0, tag, false);
                zusammen = false;
            }
            let zeile = self.tag(saat, fall, tag);
            println!("{fall} {zeile}");
            if zusammen {
                println!("0 {zeile}");
            }
        }
    }

    fn tag(&mut self, saat: u64, fall: u8, tag: u32) -> String {
        let Self { w, s, start, gestern } = self;
        let mut stunde = w.stunde() as u32;
        let mut buch = [0; kasse::POSTEN];
        let mut alt = w.woche();
        let mut gelesen = w.gemeldet;
        let mut drin = w.taler;
        let vorher = w.taler;
        let spur = std::env::var_os("SPUR").is_some();
        let (mut hunger, mut kalt, mut stunden, mut tote, mut murren, mut bruch) = (0, 0, 0, 0, 0, 0);
        let mut tief = w.taler;
        let mut laune = 0.;
        let mut nothilfe = 0;
        let mut verschenkt = 0;
        while w.uhr() < *start + (tag as f64) * (TAG as f64) {
            let t = w.tag();
            let frost = w.haushalte.iter().any(|h| h.kalt() > 0.3);
            let leer = w.haushalte.iter().any(|h| h.hunger() > 0.3);
            w.schritt();
            if w.takt % 100 == 0 {
                spieler::regiere(w, s);
                if fall == 0 && w.zahlt_sold() && w.tag() + 1 <= w.kasse.ab && w.taler > 0 {
                    // A stress test: spend even the last thaler. The households get it at the next distribution.
                    let gabe = std::mem::take(&mut w.taler);
                    w.steuer.kasten += gabe * steuer::PFENNIG;
                    verschenkt += gabe;
                }
            }
            if t != w.tag() {
                gestern.push(w.kasse_gestern().unwrap_or_default());
                if gestern.len() >= kalender::RUNDE as usize {
                    for (n, x) in alt.iter_mut().zip(gestern[gestern.len() - kalender::RUNDE as usize]) {
                        *n -= x;
                    }
                }
            }
            if w.taler != drin || t != w.tag() || w.gemeldet != gelesen {
                let neu = w.woche();
                for i in 0..buch.len() {
                    buch[i] += neu[i] - alt[i];
                }
                let hilfe = alt[Posten::Hilfe as usize] - neu[Posten::Hilfe as usize];
                if hilfe > 0 {
                    let mut waren = vec![];
                    for m in w.meldungen.iter().rev().take((w.gemeldet - gelesen) as usize) {
                        if let Was::Geliefert(x, n, t) = m.was {
                            waren.push((x, n, t));
                        }
                    }
                    if waren.iter().any(|(x, _, _)| if *x == Ware::Brennholz { frost } else { leer }) {
                        nothilfe += hilfe;
                    }
                    if spur {
                        eprintln!(
                            "{fall} {saat} {tag} {hilfe} {} {} {} {} {} {} {} {:.2} {:.2} {waren:?}",
                            frost as u8,
                            leer as u8,
                            drin,
                            w.volksvermoegen(),
                            w.steuer.kasten,
                            w.einwohner(),
                            w.haushalte.len(),
                            w.essen_mit_korn(),
                            w.feuer_reicht()
                        );
                    }
                }
                alt = neu;
                drin = w.taler;
                tief = tief.min(drin);
                for m in w.meldungen.iter().rev().take((w.gemeldet - gelesen) as usize) {
                    match m.was {
                        Was::Tot(_, Tod::Hunger | Tod::Kaelte) => tote += 1,
                        Was::Soldlos(..) => murren += 1,
                        Was::Broeckelt(..) => bruch += 1,
                        _ => {}
                    }
                }
                gelesen = w.gemeldet;
            }
            if w.stunde() as u32 != stunde {
                stunde = w.stunde() as u32;
                hunger += w.haushalte.iter().filter(|h| h.hunger() >= 1.).count();
                kalt += w.haushalte.iter().filter(|h| h.kalt() >= 1.).count();
                stunden += w.haushalte.len();
                laune += w.beliebtheit();
            }
        }
        if let Err(e) = w.bilanz() {
            WARENFEHLER.store(true, Ordering::Relaxed);
            eprintln!("Warenbilanz in Fall {fall}, Land {saat}, Tag {tag} – {e}");
        }
        w.geldbilanz().unwrap_or_else(|e| panic!("Fall {fall}, Land {saat}, Tag {tag}: {e}"));
        assert_eq!(vorher + buch.iter().sum::<i32>() - verschenkt, w.taler);
        let p = |x: Posten| buch[x as usize];
        format!(
            "{saat} {tag} {} {tief} {} {} {} {} {murren} {bruch} {} {} {} {} {} {nothilfe} {} {} {} {} {} {hunger} {kalt} {stunden} {tote} {:.2} {} {} {}",
            w.taler,
            w.kasse.ab,
            w.zahltag_in(),
            w.sold_gesamt(),
            w.unterhalt(),
            w.sold_offen() as u8,
            w.kasse.bruechig,
            p(Posten::Zehnt) + p(Posten::Markt),
            p(Posten::Herren),
            -p(Posten::Hilfe),
            -p(Posten::Einkauf),
            -p(Posten::Bauen),
            -p(Posten::Sold),
            -p(Posten::Burg),
            w.einwohner(),
            laune / 24.,
            w.volksvermoegen(),
            w.steuer.kasten,
            buch.iter().sum::<i32>() - verschenkt
        )
    }
}
fn main() {
    let zahl = |i, n| std::env::args().nth(i).and_then(|x| x.parse::<u64>().ok()).unwrap_or(n);
    let (n, ab) = (zahl(1, 12), zahl(2, 0));
    let mut faelle: Vec<u8> = std::env::args().skip(3).map(|x| x.parse().unwrap()).collect();
    if faelle.is_empty() {
        faelle = vec![10, 5, 25, 0];
    }
    let beide = faelle.contains(&10) && faelle.contains(&0);
    if beide {
        faelle.retain(|&x| x != 0);
    }
    let reihe: Vec<_> = faelle.into_iter().flat_map(|f| (ab..ab + n).map(move |s| (s, f))).collect();
    println!(
        "fall saat tag taler tief ab bis sold burg murren bruch offen marode steuer herren hilfe nothilfe einkauf bauen lohn pflege leute hunger kalt stunden tote laune beutel kasten saldo"
    );
    let k = AtomicUsize::new(0);
    std::thread::scope(|t| {
        for _ in 0..std::env::var("FADEN").ok().and_then(|x| x.parse().ok()).unwrap_or(3).max(1) {
            t.spawn(|| {
                while let Some(&(s, f)) = reihe.get(k.fetch_add(1, Ordering::Relaxed)) {
                    lauf(s, f, beide && f == 10)
                }
            });
        }
    });
    assert!(!WARENFEHLER.load(Ordering::Relaxed), "Die Warenbilanz stimmt nicht in allen Ländern.");
}
