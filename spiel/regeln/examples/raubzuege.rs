//! Raids by the dozen: what they bring against what was promised: cargo run --profile proben -p regeln --example raubzuege [raids each]
use regeln::herrschaft::platz::Platz;
use regeln::herrschaft::rotte::{Rottenbefehl, Stand, Truppenart};
use regeln::herrschaft::zug::*;
use regeln::*;

/// Name, spears, bows, soldiers over there, goal, hour, wish, and how often one after the other; the last one counts.
type Fall = (&'static str, u8, u8, u16, Art, Tageszeit, Beutewunsch, u8);
/// Won, promised odds, seen, promised, worth, promised, a day's work, dead of ours and theirs, seconds from the door to home, never ended.
const SPALTEN: usize = 12;

fn raub(f: &Fall, saat: u64) -> [f32; SPALTEN] {
    let &(_, spiess, bogen, heer, _, _, _, mal) = f;
    let mut w = Welt::probeland(saat, None);
    let burg = w.bauten[0].id;
    (0..8).for_each(|_| w.familie_hin(3, burg));
    w.bau_mut(burg).unwrap().einlagern(Ware::Waffen, 20);
    w.buch.rein[Ware::Waffen as usize] += 20;
    w.herrschaften_gruenden(&[Platz { ort: [74., -66.], dreh: -0.8, ..Default::default() }], false);
    let b = &mut w.herrschaften.liste[0].buch;
    (b.waffen, b.einwohner) = (heer, (heer as f32 / 0.0975 + 1.).max(b.einwohner));
    while w.stunde() < 7. {
        w.schritt();
    }
    let mut rotten = vec![];
    for (art, zahl) in [(Truppenart::Spiess, spiess), (Truppenart::Bogen, bogen)] {
        if zahl > 0 {
            w.befehl(Befehl::Rotte(Rottenbefehl::Aufstellen { art, zahl, zwang: u8::MAX })).unwrap();
            rotten.push(w.unsere_rotten().last().unwrap().id);
        }
    }
    sammeln(&mut w, &rotten);
    for _ in 1..mal {
        einmal(&mut w, f, &rotten, saat);
        sammeln(&mut w, &rotten);
    }
    einmal(&mut w, f, &rotten, saat)
}
fn sammeln(w: &mut Welt, rotten: &[u32]) {
    for _ in 0..3000 {
        w.schritt();
        if rotten.iter().all(|&r| w.rotte(r).is_none_or(|r| r.stand == Stand::Bereit)) {
            break;
        }
    }
}
fn einmal(w: &mut Welt, f: &Fall, rotten: &[u32], saat: u64) -> [f32; SPALTEN] {
    let &(_, _, _, _, art, tageszeit, wunsch, _) = f;
    let rotten: Vec<u32> = rotten.iter().copied().filter(|&r| w.rotte(r).is_some()).collect();
    let ziel = w.herrschaften.liste[0].dorf.bauten.iter().find(|b| b.art == art).map(|b| b.id).unwrap();
    let plan = Raubplan { rotten, ziel, tageszeit, wunsch, brand: false };
    let Ok(rat) = w.raubrat(&plan) else { return [0.; SPALTEN] };
    w.befehl(Befehl::Raubzug(plan)).unwrap();
    let (wir, sie) = (w.dorf().filter(|m| m.tot().is_none()).count() as f32, w.herrschaften.liste[0].buch.einwohner);
    let (mut los, mut t, mut vorher) = (0, 0, false);
    while w.herrschaften.zuege.last().is_some_and(|z| z.stand != Zugstand::Daheim) && t < 30000 {
        w.schritt();
        t += 1;
        let z = w.herrschaften.zuege.last().unwrap();
        if z.stand == Zugstand::Marsch && los == 0 {
            los = t;
        }
        vorher |= z.bemerkt && matches!(z.stand, Zugstand::Marsch | Zugstand::InSicht | Zugstand::Kampf);
        // The lord always says: on. What the eldest would do by himself is another matter.
        if z.stand == Zugstand::InSicht {
            let id = z.id;
            w.befehl(Befehl::Zugwort(id, Zugwort::Weiter)).unwrap();
        }
    }
    let z = w.herrschaften.zuege.last().unwrap();
    if z.stand != Zugstand::Daheim {
        println!(
            "Saat {saat} hängt: {:?} {:?} {}",
            z.stand,
            z.rotten.iter().filter_map(|&r| w.rotte(r)).map(|r| (r.stand, r.auftrag, r.leute.len())).collect::<Vec<_>>(),
            w.alarm()
        );
    }
    let wert = z.beute.paare().map(|(w, n)| w.wert() * n as i32).sum::<i32>() + z.taler + z.tiere.len() as i32 * regeln::bulle::KALB;
    w.bilanz().unwrap();
    [
        (z.ausgang == Ausgang::Gelungen) as u8 as f32,
        rat.aussicht,
        vorher as u8 as f32,
        rat.bemerkt,
        wert as f32,
        rat.wert as f32,
        rat.tagwerk as f32,
        wir - w.dorf().filter(|m| m.tot().is_none()).count() as f32,
        sie - w.herrschaften.liste[0].buch.einwohner,
        (t - los) as f32 * SCHRITT,
        (z.stand != Zugstand::Daheim) as u8 as f32,
        w.gunst_von(0, regeln::herrschaft::Seite::Wir),
    ]
}
fn main() {
    use Beutewunsch::*;
    use Tageszeit::*;
    let n: u64 = std::env::args().nth(1).and_then(|n| n.parse().ok()).unwrap_or(24);
    let faelle: [Fall; 11] = [
        ("6 Spieße, 3 Wachen, nachts, Vieh", 6, 0, 3, Art::Bauernhof, Nacht, Vieh, 1),
        ("6 Spieße, 3 Wachen, mittags, Vieh", 6, 0, 3, Art::Bauernhof, Mittag, Vieh, 1),
        ("8 Spieße, 3 Wachen, nachts, Alles", 8, 0, 3, Art::Bauernhof, Nacht, Alles, 1),
        ("8 Spieße, 3 Wachen, mittags, Lager", 8, 0, 3, Art::Lager, Mittag, Vorraete, 1),
        ("8 Spieße, 3 Wachen, nachts, Lager", 8, 0, 3, Art::Lager, Nacht, Vorraete, 1),
        ("8 Spieße, 5 Wachen, nachts, Lager", 8, 0, 5, Art::Lager, Nacht, Vorraete, 1),
        ("8 Spieße, 4 Bogen, 4 Wachen, abends, Truhe", 8, 4, 4, Art::Burg, Abend, Taler, 1),
        ("8 Spieße, 4 Bogen, 4 Wachen, nachts, Truhe", 8, 4, 4, Art::Burg, Nacht, Taler, 1),
        ("4 Spieße, 3 Wachen, nachts, Vieh", 4, 0, 3, Art::Bauernhof, Nacht, Vieh, 1),
        ("6 Spieße, 3 Wachen, nachts, Vieh, zweites Mal", 6, 0, 3, Art::Bauernhof, Nacht, Vieh, 2),
        ("8 Spieße, 6 Wachen, nachts, Alles", 8, 0, 6, Art::Bauernhof, Nacht, Alles, 1),
    ];
    println!(
        "{:<48}{:>7}{:>7}{:>8}{:>7}{:>7}{:>7}{:>9}{:>8}{:>7}{:>8}{:>7}{:>7}",
        "", "Erfolg", "Rat", "gesehen", "Rat", "Wert", "Rat", "Tagwerk", "unsere", "ihre", "Dauer", "offen", "Gunst"
    );
    let kerne = std::thread::available_parallelism().map_or(4, |k| k.get().min(12)) as u64;
    for f in &faelle {
        let s: [f32; SPALTEN] = std::thread::scope(|s| {
            let faeden: Vec<_> = (0..kerne).map(|k| s.spawn(move || (0..n).filter(|i| i % kerne == k).map(|i| raub(f, i)).collect::<Vec<_>>())).collect();
            faeden.into_iter().flat_map(|f| f.join().unwrap()).fold([0.; SPALTEN], |a, b| std::array::from_fn(|i| a[i] + b[i]))
        });
        let e = s.map(|x| x / n as f32);
        println!(
            "{:<48}{:>6.0}%{:>6.0}%{:>7.0}%{:>6.0}%{:>7.0}{:>7.0}{:>9.0}{:>8.1}{:>7.1}{:>7.0}s{:>7.0}{:>7.1}",
            f.0,
            e[0] * 100.,
            e[1] * 100.,
            e[2] * 100.,
            e[3] * 100.,
            e[4],
            e[5],
            e[6],
            e[7],
            e[8],
            e[9],
            s[10],
            e[11]
        );
    }
}
