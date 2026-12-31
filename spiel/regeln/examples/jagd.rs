//! cargo run --release --example jagd -- [runs] [first] [days]     plays valleys with thrown orders, see tests/hilfe/jagd.rs
//!   VORLAUF=0,6,20  days a careful player builds before    FADEN=n threads (8)    KURZ=0 does not cut the finds down
//!   NUR=WORD        only finds with this word
//! … --example jagd -- wieder "SAAT VORLAUF REICH SPIELER SCHRITTE TATEN"   the same run again, every order in words
//! … --example jagd -- sieh "…" STEP MENSCH…       these people step by step around it
//!   Instead of the line in quotes also the bare number of the run, with the same VORLAUF and TAGE=days (2)
//!   SPEICHER=file writes the save at STEP, to look at it with other tools
//!   WEIT=n steps before and after (40)    JEDE=n only every nth    WO=x,y  also who is or wants to go within 3 m of it, and once what stands there
#[path = "../tests/hilfe/jagd.rs"]
#[allow(dead_code)]
mod jagd;
use jagd::Lauf;
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let umgebung = |k: &str| std::env::var(k).ok();
    jagd::leise();
    if a.first().is_some_and(|x| x == "wieder" || x == "sieh") {
        let vorlauf: Vec<u32> = umgebung("VORLAUF").unwrap_or("0,6,20".into()).split(',').filter_map(|x| x.parse().ok()).collect();
        let l: Lauf = a[1].parse().ok().or_else(|| Some(Lauf::neu(a[1].parse().ok()?, &vorlauf, umgebung("TAGE").and_then(|t| t.parse().ok()).unwrap_or(2.)))).expect("Lauf");
        let mitte: u32 = a.get(2).and_then(|x| x.parse().ok()).unwrap_or(0);
        let wer: Vec<u32> = a.iter().skip(3).filter_map(|x| x.parse().ok()).collect();
        let weit: u32 = umgebung("WEIT").and_then(|x| x.parse().ok()).unwrap_or(40);
        let jede: u32 = umgebung("JEDE").and_then(|x| x.parse().ok()).unwrap_or(1);
        let (_, lahm) = jagd::spiele_mit(&l, true, |k, w| {
            let wo: Vec<f32> = umgebung("WO").map_or(vec![], |t| t.split(',').filter_map(|x| x.parse().ok()).collect());
            let hier = |o: regeln::Ort| wo.len() == 2 && regeln::abstand(o, [wo[0], wo[1]]) < 3.;
            let will = |m: &regeln::leute::Mensch| m.plan().iter().any(|t| matches!(t, regeln::leute::Tun::Geh(z) if hier(*z)));
            if let Some(p) = umgebung("SPEICHER").filter(|_| k == mitte) {
                std::fs::write(p, w.speichern()).unwrap();
            }
            if a[0] == "sieh" && k.abs_diff(mitte) <= weit && k % jede == 0 {
                for m in w.leute.iter().filter(|m| wer.contains(&m.id) || m.drin.is_none() && hier(m.ort) || will(m)) {
                    println!(
                        "{k:>6} {:5.2} h {} {:?} {:.2?} blick {:.2} seit {:.1} hoch {:.1} drin {:?} arbeit {:?} trägt {:?} pfad {:.1?} stau {} plan {:.1?}",
                        w.stunde(),
                        m.name,
                        m.haltung,
                        m.ort,
                        m.blick,
                        m.seit,
                        m.hoch,
                        m.drin,
                        m.arbeit,
                        m.traegt(),
                        m.pfad().iter().rev().take(3).collect::<Vec<_>>(),
                        m.stau(),
                        m.plan().iter().take(5).collect::<Vec<_>>()
                    );
                }
                if k == mitte && wo.len() == 2 {
                    println!("{k:>6} ringsum {:?}", w.land.umstand([wo[0], wo[1]]));
                    // Free fields around it, seen from above.
                    for z in -6..=6 {
                        println!("{:6.1} {}", wo[1] + z as f32, (-6..=6).map(|x| if w.karte_frei([wo[0] + x as f32, wo[1] + z as f32]) { '.' } else { '#' }).collect::<String>());
                    }
                }
                for b in w.bauten.iter().filter(|b| wer.contains(&b.id) || k == mitte && wo.len() == 2 && b.drin([wo[0], wo[1]], 4.)) {
                    println!(
                        "{k:>6} {:5.2} h {:?} {:.1?} dreh {:.2} fertig {:.3} abriss {} an {:?} lager {:?} {:?} ruhe {:.0} betrieb {:?} {}",
                        w.stunde(),
                        b.art,
                        b.ort,
                        b.dreh,
                        b.fortschritt(),
                        b.abriss(),
                        b.an,
                        b.lager().paare().collect::<Vec<_>>(),
                        w.lage(b.id),
                        b.ruhe,
                        b.betrieb,
                        b.wehr.as_ref().map_or(String::new(), |x| format!("von {:.1?} bis {:.1?} pforte {}", x.a, x.b, x.pforte))
                    );
                }
            }
        });
        println!("lahm: {lahm:?}");
        return;
    }
    let zahl = |k: usize, sonst: f32| a.get(k).and_then(|x| x.parse().ok()).unwrap_or(sonst);
    let (n, ab, tage) = (zahl(0, 40.) as u64, zahl(1, 1.) as u64, zahl(2, 3.));
    let vorlauf: Vec<u32> = umgebung("VORLAUF").unwrap_or("0,6,20".into()).split(',').filter_map(|x| x.parse().ok()).collect();
    let faeden = umgebung("FADEN").and_then(|x| x.parse().ok()).unwrap_or(8);
    let (kurz, nur) = (umgebung("KURZ").is_none_or(|k| k != "0"), umgebung("NUR").unwrap_or_default());
    // Kind -> how often, and the shortest run that shows it.
    let alle: Mutex<BTreeMap<String, Vec<(Lauf, u32, String)>>> = Mutex::default();
    let lahm: Mutex<BTreeMap<String, Vec<(f32, u32, u64)>>> = Mutex::default();
    let parallel = |n: u64, was: &(dyn Fn(u64) + Sync)| {
        let naechste = AtomicU64::new(0);
        std::thread::scope(|s| {
            for _ in 0..faeden {
                s.spawn(|| {
                    loop {
                        let k = naechste.fetch_add(1, Ordering::Relaxed);
                        if k >= n {
                            return;
                        }
                        was(k);
                    }
                });
            }
        });
    };
    parallel(n, &|k| {
        let l = Lauf::neu(ab + k, &vorlauf, tage);
        let (funde, langsam) = jagd::spiele_mit(&l, false, |_, _| {});
        for (s, was, ms) in langsam {
            lahm.lock().unwrap().entry(was).or_default().push((ms, s, ab + k));
        }
        for (art, (s, was)) in funde.into_iter().filter(|f| f.0.contains(&nur)) {
            let mut alle = alle.lock().unwrap();
            let da = alle.entry(art.clone()).or_default();
            if da.len() < 6 {
                println!("Lauf {} Schritt {s} {art}: {}", ab + k, was.chars().take(300).collect::<String>());
            }
            da.push((l.clone(), s, was));
        }
    });
    let mut alle: Vec<_> = alle.into_inner().unwrap().into_iter().collect();
    alle.iter_mut().for_each(|x| x.1.sort_by_key(|f| (f.0.vorlauf, f.1)));
    alle.sort_by_key(|x| std::cmp::Reverse(x.1.len()));
    println!("{} Arten in {n} Läufen zu {tage} Tagen", alle.len());
    for (art, f) in &alle {
        println!("{:4} × {art}   z. B. Schritt {}: {}", f.len(), f[0].1, f[0].2.chars().take(400).collect::<String>());
    }
    println!("Zu langsam (Schritt über 5 ms, Befehl über 12 ms): wie oft, die längsten in ms mit Schritt und Lauf");
    for (was, mut v) in lahm.into_inner().unwrap() {
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("  {was:10} {:5}  {:.1?}", v.len(), &v[..v.len().min(5)]);
    }
    if kurz {
        let aus = Mutex::new(());
        parallel(alle.len() as u64, &|k| {
            let (art, f) = &alle[k as usize];
            let (l, (s, was)) = jagd::kuerze(&f[0].0, art, 60);
            let _zu = aus.lock().unwrap();
            println!("\n== {art}: {} Befehle, Schritt {s}\n   {was}\n   wieder \"{l}\"", l.taten.len());
        });
    }
}
