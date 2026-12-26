//! How long there is nothing to decide in the first twenty days, for a beginner who only listens to Wendelin
//! and for somebody who builds ahead. SAATEN, TAGE; LAUT=1 lists what came when. Minutes are those of the plain speed.
use crate::{folgsam, langzeit, rat, tafel::Wunsch};
use regeln::{TAG, Welt, wunsch::Stand};
use std::collections::HashSet;
#[path = "../../regeln/tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;

/// Longer than this without anything is a gap, seconds.
pub const LANG: f64 = 180.;
#[derive(Clone)]
pub struct Luecke {
    pub ab: f64,
    pub dauer: f64,
    pub danach: String,
}
impl Luecke {
    pub fn tag(&self) -> usize {
        (self.ab / TAG as f64) as usize
    }
    fn stunde(&self) -> f64 {
        (self.ab / TAG as f64).fract() * 24.
    }
    /// By night one lets the clock run.
    pub fn nachts(&self) -> bool {
        !(5. ..20.).contains(&((self.ab + self.dauer / 2.) / TAG as f64 * 24. % 24.))
    }
}
/// Everything that waits for an answer right now, each with a name of its own.
fn fragt(w: &Welt) -> Vec<String> {
    let mut v = vec![];
    v.extend(w.vorfall_offen().map(|v| format!("Geschichte {} ({})", v.was.nummer(), v.id)));
    v.extend(w.bitten.iter().filter(|b| b.stand == Stand::Offen).map(|b| format!("Bitte {} {:?}", b.id, b.was)));
    v.extend(w.haendler.iter().filter(|h| h.da).map(|h| format!("Händler {} {:?}", h.id, h.gast)));
    v.extend(w.fehde().filter(|f| f.antwort.is_none()).map(|_| "Fehde".into()));
    v.extend(w.herren.auftrag.as_ref().map(|a| format!("Auftrag {:?} {:.0}", a.ziel, a.bis)));
    v.extend(w.alarm().then(|| format!("Alarm {}", w.tag())));
    // Something new may be built.
    v.push(format!("Neues {}", w.offen));
    // He takes his time to look for a place.
    let r = if (w.zeit * 10.).round() as u64 % 150 == 0 { rat::rat(w) } else { return v };
    if !matches!(r.tu, Wunsch::Nachttempo | Wunsch::Rat | Wunsch::Wahl(_)) {
        v.push(format!("Rat {} {} {:?}", r.warum.1, r.was.1, r.art));
    }
    v
}
pub fn spiele(saat: u64, tage: u32, kenner: bool, sag: &mut dyn FnMut(String)) -> Vec<Luecke> {
    crate::platzsuche::sofort(true);
    let mut w = Welt::neu(saat);
    w.kenner = kenner;
    let (mut gesehen, mut luecken, mut zuletzt) = (HashSet::new(), vec![], w.zeit);
    let mut s = spieler::Suche::default();
    s.tuechtig = true;
    let mut haeuser = w.bauten.len();
    let mut schau = |w: &mut Welt| {
        let z = (w.zeit * 10.).round() as u64;
        if z % 50 != 0 {
            return;
        }
        let neu: Vec<String> = fragt(w).into_iter().filter(|x| gesehen.insert(x.clone())).collect();
        let selbst = w.bauten.len() > haeuser;
        haeuser = w.bauten.len();
        if !neu.is_empty() || selbst {
            let was = if neu.is_empty() { "baut".into() } else { neu.join(", ") };
            if w.zeit - zuletzt > LANG {
                luecken.push(Luecke { ab: zuletzt, dauer: w.zeit - zuletzt, danach: was.clone() });
            }
            sag(format!("Tag {} {:04.1} Uhr +{:3.1} min {was}", w.tag() + 1, w.stunde(), (w.zeit - zuletzt) / 60.));
            zuletzt = w.zeit;
        }
        // Reads it, thinks, answers.
        if z % 200 == 0 {
            langzeit::antworte(w);
            if kenner {
                spieler::regiere(w, &mut s);
            }
        }
    };
    if kenner {
        while w.tag() < tage {
            w.schritt();
            schau(&mut w);
        }
    } else {
        folgsam::tage(&mut w, tage, false, 45., &mut |_| (), &mut schau);
    }
    luecken
}
#[test]
#[ignore = "a measurement, not a test"]
fn wann_ist_nichts_zu_entscheiden() {
    let zahl = |n: &str, d: u64| std::env::var(n).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let (n, von, tage, laut) = (zahl("ZAHL", 12), zahl("VON", 0), zahl("TAGE", 20) as u32, std::env::var_os("LAUT").is_some());
    for kenner in [false, true] {
        let alle: Vec<Vec<Luecke>> = std::thread::scope(|s| {
            let h: Vec<_> = (von..von + n)
                .map(|saat| {
                    s.spawn(move || {
                        let mut buch = vec![];
                        let l = spiele(saat, tage, kenner, &mut |z| buch.push(z));
                        if laut {
                            println!("{}", buch.iter().map(|z| format!("{} {saat}: {z}", if kenner { "K" } else { "N" })).collect::<Vec<_>>().join("\n"));
                        }
                        l
                    })
                })
                .collect();
            h.into_iter().map(|h| h.join().unwrap()).collect()
        });
        println!("== {}: Lücken über {} min in {n} Tälern", if kenner { "Kenner" } else { "Neuling" }, LANG / 60.);
        println!("Tag | bei Tag: Lücken je Tal, Minuten je Tal, längste | nachts: ebenso");
        for t in 0..tage as usize {
            let teil = |nacht: bool| {
                let v: Vec<f64> = alle.iter().flatten().filter(|l| l.tag() == t && l.nachts() == nacht).map(|l| l.dauer / 60.).collect();
                format!("{:4.1} {:5.1} {:5.1}", v.len() as f64 / n as f64, v.iter().sum::<f64>() / n as f64, v.iter().copied().fold(0., f64::max))
            };
            println!("{:>3} | {} | {}", t + 1, teil(false), teil(true));
        }
        let mut lang: Vec<(usize, &Luecke)> = alle.iter().enumerate().flat_map(|(i, l)| l.iter().map(move |l| (i, l))).filter(|x| !x.1.nachts()).collect();
        lang.sort_by(|a, b| b.1.dauer.total_cmp(&a.1.dauer));
        for (i, l) in lang.iter().take(25) {
            println!("  Tal {} Tag {} ab {:04.1} Uhr: {:.1} min, dann {}", von + *i as u64, l.tag() + 1, l.stunde(), l.dauer / 60., l.danach);
        }
    }
}
