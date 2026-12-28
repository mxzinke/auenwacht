//! cargo run --release --example geld -- [days] [seeds] [first seed]
//! Where the thalers come from and where they go, season by season, and when each of the big things was on offer,
//! could be paid, was begun and stood. EINFACH=1 the plain stand-in, SATZ=n per cent of tax, FADEN=n threads (6), ABENDE=1 one line a day.
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{
    kasse::{POSTEN, Posten},
    vorhaben::Vorhaben as V,
    welt::Was,
    wunsch::Rang,
    *,
};
use std::sync::{
    Mutex,
    atomic::{AtomicU64, Ordering::Relaxed},
};

const NIE: f32 = f32::INFINITY;
/// Offered, affordable, begun, done: in days.
type Daten = [f32; 4];
#[derive(Clone)]
struct Lauf {
    saat: u64,
    rang: [f32; 6],
    posten: Vec<[i32; POSTEN]>,
    /// Loads and thalers by good, sold and bought.
    verkauft: Vec<[[i32; 2]; WAREN]>,
    gekauft: Vec<[[i32; 2]; WAREN]>,
    /// On market days at three: loads left over that nobody pays for, and thalers the dealers take home again.
    uebrig: Vec<[i32; 3]>,
    /// Heads, guards, what the next pay day takes, purse, idle hands, suppers in store for each head.
    stand: Vec<[i32; 9]>,
    bauten: Vec<(Art, Daten)>,
    bulle: Daten,
    kirchweih: Vec<f32>,
    /// When each part of the church stood.
    kirche: Vec<f32>,
    /// Evenings before the first is begun: rank, money, place, nobody has ordered it. Then until it stands: goods, hands.
    grund: [u32; 6],
    fehlt: Vec<(Ware, u32)>,
    ziel: f32,
}
fn lauf(saat: u64, tage: u32) -> Lauf {
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    s.tuechtig = std::env::var_os("EINFACH").is_none();
    s.satz = std::env::var("SATZ").ok().and_then(|x| x.parse().ok());
    let abende = std::env::var_os("ABENDE").is_some();
    let mut l = Lauf {
        saat,
        rang: [NIE; 6],
        posten: vec![],
        verkauft: vec![],
        gekauft: vec![],
        uebrig: vec![],
        stand: vec![],
        bauten: Art::VORHABEN.into_iter().chain([Art::Stadtkirche]).map(|a| (a, [NIE; 4])).collect(),
        bulle: [NIE; 4],
        kirchweih: vec![],
        kirche: vec![],
        grund: [0; 6],
        fehlt: vec![],
        ziel: NIE,
    };
    let (mut gelesen, mut stunde, mut kw) = (0, 99, 0);
    let mut wagen: std::collections::HashMap<u32, Vorrat> = Default::default();
    let (mut lehrt, mut gestern) = (vec![], [0; WAREN]);
    while w.tag() < tage {
        w.schritt();
        let woche = (w.tag() / kalender::RUNDE) as usize;
        if woche >= l.verkauft.len() {
            l.verkauft.push(Default::default());
            l.gekauft.push(Default::default());
            l.uebrig.push([0; 3]);
        }
        if w.takt % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
        for h in &w.haendler {
            if let Some(alt) = wagen.insert(h.id, h.wagen) {
                for x in Ware::ALLE {
                    let n = alt[x].saturating_sub(h.wagen[x]) as i32;
                    let g = &mut l.gekauft[woche][x as usize];
                    (g[0], g[1]) = (g[0] + n, g[1] + n * w.kaufpreis(h, x));
                }
            }
        }
        let neu = (w.gemeldet - gelesen).min(w.meldungen.len() as u64) as usize;
        gelesen = w.gemeldet;
        let jetzt = (w.zeit / TAG as f64) as f32;
        for m in w.meldungen.iter().rev().take(neu) {
            match m.was {
                Was::Rang(r) => l.rang[r as usize] = jetzt,
                Was::Verkauf(x, n, t) => {
                    let v = &mut l.verkauft[woche][x as usize];
                    (v[0], v[1]) = (v[0] + n as i32, v[1] + t);
                }
                _ => {}
            }
        }
        let h = w.stunde() as u32;
        if h == stunde {
            continue;
        }
        stunde = h;
        // The plain one looks into the castle now and then, and orders what the purse allows without counting further.
        if !s.tuechtig && (8..18).contains(&h) {
            for v in w.vorhaben() {
                let preis = w.vorhaben_preis(v);
                let b = match v {
                    V::Bau(art) => w.vorhabenplaetze(art).first().map(|&(ort, dreh)| Befehl::Bau { art, ort, dreh }),
                    V::Zuchtbulle => Some(Befehl::Zuchtbulle),
                    V::Kirchweih => Some(Befehl::Kirchweih),
                };
                if let Some(b) = b.filter(|_| w.taler >= preis + 10) {
                    let _ = w.befehl(b);
                }
            }
        }
        let setze = |d: &mut f32| *d = d.min(jetzt);
        let angebot = w.vorhaben();
        for (a, d) in &mut l.bauten {
            if angebot.contains(&V::Bau(*a)) {
                setze(&mut d[0]);
                if w.taler >= a.taler() {
                    setze(&mut d[1]);
                }
            }
            if w.bauten.iter().any(|b| b.art == *a) {
                setze(&mut d[2]);
            }
            if w.hat(*a) {
                setze(&mut d[3]);
            }
        }
        if angebot.contains(&V::Zuchtbulle) {
            setze(&mut l.bulle[0]);
            if w.taler >= bulle::PREIS {
                setze(&mut l.bulle[1]);
            }
        }
        if w.plaene.kirchweih != kw {
            kw = w.plaene.kirchweih;
            l.kirchweih.push(jetzt);
        }
        if w.kirche().is_some_and(|b| b.stufe as usize > l.kirche.len()) {
            l.kirche.push(jetzt);
        }
        if h == 15 {
            for h in &w.haendler {
                l.uebrig[woche][0] += h.taler;
                for &x in h.gast.will() {
                    let da = w.bestand(x) as i32 - w.kerbe_gilt(x).unwrap_or(9999) as i32;
                    if da > 0 && w.erloes(h, x) < w.mindestens(x) {
                        l.uebrig[woche][1] += da;
                    } else if da > 0 {
                        l.uebrig[woche][2] += da;
                    }
                }
            }
        }
        if h == 21 {
            let begonnen: Vec<_> = w.bauten.iter().filter(|b| b.art.vorhaben()).collect();
            if w.vorhaben_fertig() == 0 {
                let k = if w.rang < Rang::Dorf {
                    0
                } else if let Some(b) = begonnen.first() {
                    let mut leer = true;
                    for x in Ware::ALLE {
                        if b.fehlt(x) as u32 > w.bestand(x) {
                            leer = false;
                            match l.fehlt.iter_mut().find(|f| f.0 == x) {
                                Some(f) => f.1 += 1,
                                None => l.fehlt.push((x, 1)),
                            }
                        }
                    }
                    if leer { 5 } else { 4 }
                } else if w.taler < angebot.iter().find_map(|v| if let V::Bau(a) = v { Some(a.taler()) } else { None }).unwrap_or(0) {
                    1
                } else if angebot.iter().any(|v| matches!(v, V::Bau(a) if w.vorhabenplaetze(*a).is_empty())) {
                    2
                } else {
                    3
                };
                l.grund[k] += 1;
            }
            if abende {
                lehrt.push(format!(
                    "{saat:>3} T{:>2} {:?} L{} frei {} W{} Kasse {} Beutel {} Kasten {} leer {} hält {:?} | {:?} | {} | {}",
                    w.tag(),
                    w.rang,
                    w.einwohner(),
                    w.dorf().filter(|m| m.tauglich() && m.arbeit.is_none()).count(),
                    w.dorf().filter(|m| w.ist_wache(m)).count(),
                    w.taler,
                    w.volksvermoegen(),
                    w.steuer.kasten / steuer::PFENNIG,
                    w.leere_haeuser(),
                    w.zuzug_haelt().map(|h| h.grund()),
                    w.woche(),
                    Ware::ALLE.iter().filter(|&&x| w.bestand(x) > 0).map(|&x| format!("{} {}", x.name(), w.bestand(x))).collect::<Vec<_>>().join(", "),
                    w.bauten.iter().filter(|b| !b.fertig() && !b.art.wehr()).map(|b| format!("{:?}", b.art)).collect::<Vec<_>>().join(",")
                ));
                let zahl: Vec<_> = Art::ALLE
                    .into_iter()
                    .filter(|a| a.plan().haende > 0 && !a.wehr())
                    .map(|a| {
                        (
                            a,
                            w.bauten.iter().filter(|b| b.art == a && b.fertig()).count(),
                            w.leute.iter().filter(|m| m.arbeit.and_then(|i| w.bau(i)).is_some_and(|b| b.art == a)).count(),
                        )
                    })
                    .filter(|x| x.1 > 0)
                    .map(|x| format!("{:?} {}/{}", x.0, x.1, x.2))
                    .collect();
                let neu: Vec<_> = Ware::ALLE
                    .iter()
                    .map(|&x| (x, w.geschichte.gemacht[x as usize] - gestern[x as usize]))
                    .filter(|x| x.1 > 0)
                    .map(|x| format!("{} {}", x.0.name(), x.1))
                    .collect();
                gestern = w.geschichte.gemacht;
                lehrt.push(format!("      {} | heute gemacht: {}", zahl.join(", "), neu.join(", ")));
            }
        }
        if h == 23 && w.tag() % kalender::RUNDE == kalender::RUNDE - 1 {
            l.posten.push(w.woche());
            l.stand.push([
                w.einwohner() as i32,
                w.dorf().filter(|m| w.ist_wache(m)).count() as i32,
                if w.zahlt_sold() { w.sold_gesamt() + w.unterhalt() } else { 0 },
                w.taler,
                w.dorf().filter(|m| m.tauglich() && m.arbeit.is_none()).count() as i32,
                (10 * Ware::ESSEN.iter().map(|&x| w.bestand(x)).sum::<u32>() / (w.einwohner() as u32).max(1)) as i32,
                w.volksvermoegen() + w.steuer.kasten / steuer::PFENNIG,
                (100. * w.haushalte.iter().map(|h| h.laune).sum::<f32>() / w.haushalte.len().max(1) as f32) as i32,
                w.haushalte.iter().filter(|h| h.saeumig > 0).count() as i32,
            ]);
        }
    }
    l.ziel = w.taler as f32;
    if abende {
        println!("{}", lehrt.join("\n"));
    }
    l
}
fn mitte(mut v: Vec<f32>, teil: f32) -> f32 {
    v.sort_by(f32::total_cmp);
    if v.is_empty() { NIE } else { v[((v.len() as f32 * teil) as usize).min(v.len() - 1)] }
}
fn main() {
    let zahl = |k: usize, sonst: u64| std::env::args().nth(k).and_then(|x| x.parse().ok()).unwrap_or(sonst);
    let (tage, n, ab) = (zahl(1, 60) as u32, zahl(2, 6), zahl(3, 0));
    let faeden = std::env::var("FADEN").ok().and_then(|x| x.parse().ok()).unwrap_or(6);
    let (k, alle) = (AtomicU64::new(ab), Mutex::new(Vec::<Lauf>::new()));
    std::thread::scope(|s| {
        for _ in 0..faeden {
            s.spawn(|| {
                loop {
                    let i = k.fetch_add(1, Relaxed);
                    if i >= ab + n {
                        break;
                    }
                    let l = lauf(i, tage);
                    // A long row says what it knows so far, every eight valleys.
                    let da = {
                        let mut a = alle.lock().unwrap();
                        a.push(l);
                        (a.len() % 8 == 0 && a.len() < n as usize).then(|| a.clone())
                    };
                    if let Some(a) = da {
                        println!("\n######## nach {} Tälern", a.len());
                        bericht(a, tage);
                    }
                }
            });
        }
    });
    bericht(alle.into_inner().unwrap(), tage);
}
fn bericht(mut alle: Vec<Lauf>, tage: u32) {
    alle.sort_by_key(|l| l.saat);
    // Finished works in the order in which they stood.
    let fertig = |l: &Lauf| {
        let mut v: Vec<f32> =
            l.bauten.iter().filter(|b| b.0 != Art::Stadtkirche).map(|b| b.1[3]).chain([l.bulle[2]]).chain(l.kirche.iter().copied()).filter(|x| x.is_finite()).collect();
        v.sort_by(f32::total_cmp);
        v
    };
    for l in &alle {
        let d = |x: &Daten| x.map(|x| if x.is_finite() { format!("{x:.0}") } else { "-".into() }).join("/");
        println!(
            "Saat {:>2} Rang {:.0?} | {} | Bulle {} | Kirchweih {:.0?} | fertig {:.1?} | bis zum ersten: Rang {} Geld {} Platz {} Spieler {} Ware {} Hände {} {:?} | Kasse {}",
            l.saat,
            &l.rang[1..],
            l.bauten.iter().map(|(a, x)| format!("{a:?} {}", d(x))).collect::<Vec<_>>().join(", "),
            d(&l.bulle),
            l.kirchweih,
            fertig(l),
            l.grund[0],
            l.grund[1],
            l.grund[2],
            l.grund[3],
            l.grund[4],
            l.grund[5],
            l.fehlt,
            l.ziel
        );
    }
    let m = alle.len() as f32;
    let g = |k: usize| alle.iter().map(|l| l.grund[k]).sum::<u32>() as f32 / m;
    println!(
        "\nAbende bis zum ersten Vorhaben, Mittel je Dorf: Rang {:.1}, Geld {:.1}, Platz {:.1}, Spieler {:.1}, dann Ware {:.1}, Hände {:.1}",
        g(0),
        g(1),
        g(2),
        g(3),
        g(4),
        g(5)
    );
    println!("Rang, Tag: 20 %, Mitte, 80 %, erreicht");
    for (k, r) in Rang::ALLE.iter().enumerate().skip(1) {
        let v: Vec<f32> = alle.iter().map(|l| l.rang[k]).collect();
        println!("  {:13} {:5.1} {:5.1} {:5.1} {:3}", r.name(), mitte(v.clone(), 0.2), mitte(v.clone(), 0.5), mitte(v.clone(), 0.8), v.iter().filter(|x| x.is_finite()).count());
    }
    println!("Vorhaben fertig, jeder Abschnitt der Kirche zählt als eines, Tag: 20 %, Mitte, 80 %, Mittel der fertigen, so viele Dörfer");
    for k in 0..7 {
        let v: Vec<f32> = alle.iter().map(|l| fertig(l).get(k).copied().unwrap_or(NIE)).collect();
        let da: Vec<f32> = v.iter().copied().filter(|x| x.is_finite()).collect();
        println!(
            "  {}. {:5.1} {:5.1} {:5.1} {:5.1} {:3}",
            k + 1,
            mitte(v.clone(), 0.2),
            mitte(v.clone(), 0.5),
            mitte(v, 0.8),
            da.iter().sum::<f32>() / da.len().max(1) as f32,
            da.len()
        );
    }
    println!("Jedes für sich, Mitte: angeboten, bezahlbar, begonnen, fertig");
    for (i, a) in alle[0].bauten.iter().map(|b| format!("{:?}", b.0)).chain(["Zuchtbulle".into()]).enumerate() {
        println!("  {a:13} {:5.1?}", [0, 1, 2, 3].map(|k| mitte(alle.iter().map(|l| l.bauten.get(i).map_or(l.bulle, |b| b.1)[k]).collect(), 0.5)));
    }
    println!(
        "Je vier Tage und Dorf: {:?}, Summe | Leute, Wachen, nächster Zahltag, Kasse Mitte (80 %), freie Hände, Zehntel Essen je Kopf | Händler nehmen Taler wieder mit, Ladungen über dem Preis, zu billig liegen geblieben | Beutel aller Familien, Laune in Hundertsteln, säumige Familien",
        Posten::ALLE
    );
    let wochen = tage as usize / kalender::RUNDE as usize;
    for t in 0..wochen {
        let p: Vec<f32> = Posten::ALLE.into_iter().map(|k| k as usize).map(|k| alle.iter().map(|l| l.posten[t][k]).sum::<i32>() as f32 / m).collect();
        let s: Vec<f32> = (0..9).map(|k| alle.iter().map(|l| l.stand[t][k]).sum::<i32>() as f32 / m).collect();
        let kasse: Vec<f32> = alle.iter().map(|l| l.stand[t][3] as f32).collect();
        let u: Vec<f32> = [0, 2, 1].iter().map(|&k| alle.iter().map(|l| l.uebrig[t][k]).sum::<i32>() as f32 / m).collect();
        println!(
            "  bis {:>2} {} {:5.0} | {:4.0} {:4.1} {:4.0} {:5.0} ({:.0}) {:3.0} {:3.0} | {:4.0} {:4.0} {:4.0} | {:4.0} {:4.0} {:4.1}",
            (t + 1) * 4,
            p.iter().map(|x| format!("{x:5.0}")).collect::<String>(),
            p.iter().sum::<f32>(),
            s[0],
            s[1],
            s[2],
            mitte(kasse.clone(), 0.5),
            mitte(kasse, 0.8),
            s[4],
            s[5],
            u[0],
            u[1],
            u[2],
            s[6],
            s[7],
            s[8]
        );
    }
    for (name, f) in [("Verkauft", (|l: &Lauf| &l.verkauft) as fn(&Lauf) -> &Vec<[[i32; 2]; WAREN]>), ("Gekauft", |l: &Lauf| &l.gekauft)] {
        println!("{name}, Ladungen und Taler je Dorf, je zwölf Tage");
        for x in Ware::ALLE {
            let z: Vec<[f32; 2]> =
                (0..wochen / 3).map(|t| [0, 1].map(|k| (t * 3..t * 3 + 3).map(|t| alle.iter().map(|l| f(l)[t][x as usize][k]).sum::<i32>()).sum::<i32>() as f32 / m)).collect();
            if z.iter().any(|z| z[0] >= 0.5) {
                println!("  {:10} {}", x.name(), z.iter().map(|z| format!("{:6.0}{:6.0}", z[0], z[1])).collect::<String>());
            }
        }
    }
}
