//! The village looks lived in: so many people meet the eye over its well, in every working hour of a day without a market.
use regeln::{wunsch::Rang, *};

#[path = "hilfe/ausblick.rs"]
mod ausblick;
#[path = "hilfe/grundriss.rs"]
mod grundriss;

/// One of the real villages with so many heads, full stores, on a dry day of this season.
fn dorf(haeuser: &[grundriss::Haus], koepfe: usize, jahreszeit: u32) -> Welt {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    w.offen = wunsch::REIHE.len() - 1;
    w.rang = if koepfe > 100 {
        Rang::Stadt
    } else if koepfe > 50 {
        Rang::Marktflecken
    } else {
        Rang::Dorf
    };
    let heime: Vec<u32> = haeuser.iter().filter_map(|&(art, x, z, dreh)| Some(w.stelle_hin(art, [x, z], dreh)).filter(|_| art == Art::Wohnhaus)).collect();
    let mut frei = heime.into_iter();
    while w.dorf().count() + 3 < koepfe {
        let n = koepfe - w.dorf().count();
        w.familie_hin(n.min(4 + n % 2), frei.next().expect("ein Haus für alle"));
    }
    let lager = w.bauten[0].id;
    for (x, n) in [(Ware::Brot, 60), (Ware::Fisch, 40), (Ware::Brennholz, 60), (Ware::Bretter, 20)] {
        w.bau_mut(lager).unwrap().einlagern(x, n);
        w.buch.rein[x as usize] += n as i64;
    }
    // These are settled households, not new arrivals with empty meal histories and worn-out coats.
    // In a town both shortages now weigh twice as much on the pace of work.
    for h in &mut w.haushalte {
        h.speisen = vec![Ware::Brot, Ware::Fisch];
        h.tuch = 0.5;
    }
    let trocken = |t: u32| (0..120).all(|k| !w.himmel().faellt((t as f64 + k as f64 / 120.) * TAG as f64));
    let tag = (16..160).find(|&t| kalender::jahreszeit(t) == jahreszeit && !w.haendlertag(t) && trocken(t)).unwrap();
    w.zeit = (tag as f64 + 6.5 / 24.) * TAG as f64;
    w
}
/// The mean of each hour from nine to five.
fn stunden(w: &mut Welt) -> Vec<f32> {
    let mut v = vec![];
    for h in 9..17 {
        let (mut n, mut k) = (0., 0.);
        while w.stunde() < h as f32 + 0.99 {
            w.schritt();
            if w.stunde() >= h as f32 && w.takt % 50 == 0 {
                n += ausblick::im_mittel(w, hof::PLATZ);
                k += 1.;
            }
        }
        v.push(n / k);
    }
    v
}
#[test]
fn am_brunnen_ist_leben() {
    let mut faden = vec![];
    for (haeuser, koepfe, soll) in [(grundriss::WEILER, 30, 8.), (grundriss::FLECKEN, 70, 14.), (grundriss::STADT, 140, 24.)] {
        // High summer and deep winter.
        for jahreszeit in [1, 3] {
            faden.push(std::thread::spawn(move || {
                let mut w = dorf(haeuser, koepfe, jahreszeit);
                let v = stunden(&mut w);
                println!("{} Leute, Jahreszeit {jahreszeit}: {v:.1?}", w.dorf().count());
                w.bilanz().unwrap();
                (koepfe, jahreszeit, soll, v)
            }));
        }
    }
    let leer: Vec<_> = faden.into_iter().map(|f| f.join().unwrap()).filter(|x| x.3.iter().any(|&n| n < 0.9 * x.2) || x.3.iter().sum::<f32>() < 8. * x.2).collect();
    assert!(leer.is_empty(), "zu leer (Leute, Jahreszeit, soll, je Stunde): {leer:.1?}");
}
