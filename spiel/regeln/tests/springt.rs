//! Goods do not jump: whatever turns up somewhere was put there by a hand, and whatever is gone was taken by one.
#[path = "hilfe/spieler.rs"]
mod spieler;
use regeln::{leute::Rolle, *};
use std::collections::HashMap;

/// How far a hand reaches into a store or a house, from its walls. A trunk is five metres long and taken by its end.
fn griff(g: Ware) -> f32 {
    if g == Ware::Stamm { 5. } else { 3. }
}

/// (kind of place, number) -> where, how far its walls are, what is there.
type Bild = HashMap<(u8, u32), (Ort, [u16; WAREN], Option<usize>)>;

fn bild(w: &Welt) -> Bild {
    let mut b = Bild::new();
    for (i, x) in w.bauten.iter().enumerate() {
        b.insert((0, x.id), (x.ort, x.lager.0, Some(i)));
    }
    for m in &w.leute {
        let mut v = [0; WAREN];
        if let Some((g, n)) = m.traegt {
            v[g as usize] = n;
        }
        // Strangers leave the valley with what they carry, by the road or into the wood.
        b.insert((if matches!(m.rolle, Rolle::Dorf) { 1 } else { 3 }, m.id), (m.ort, v, None));
    }
    for d in &w.dinge {
        let mut v = [0; WAREN];
        v[d.ware as usize] = d.menge;
        b.insert((2, d.id), (d.ort, v, None));
    }
    b
}
/// Does somebody at `o` reach it?
fn reicht(w: &Welt, a: &(Ort, [u16; WAREN], Option<usize>), o: Ort, g: Ware) -> bool {
    match a.2 {
        Some(i) => w.bauten[i].drin(o, griff(g)),
        None => abstand(a.0, o) < griff(g),
    }
}
/// What goes without a hand: the fire eats its log on the hour, what was fresh spoils at midnight,
/// and in the last hour a family nobody could fetch anything for eats at the store itself.
fn von_selbst(w: &Welt, g: Ware, weniger: bool) -> bool {
    let voll = w.stunde().fract() < 0.01;
    weniger && voll && (matches!(g, Ware::Brennholz | Ware::Kohle) || matches!(g, Ware::Fisch | Ware::Brot) && w.stunde() < 0.5 || Ware::ESSEN.contains(&g) && w.stunde() >= 23.)
}
#[test]
fn keine_ware_springt() {
    let mut alle: Vec<String> = vec![];
    for saat in 1..=3 {
        let mut w = Welt::neu(saat);
        let mut suche = spieler::Suche::default();
        let mut alt = bild(&w);
        for k in 0..(10. * TAG / SCHRITT) as usize {
            let rein = w.buch.rein;
            w.schritt();
            let neu = bild(&w);
            for (id, n) in &neu {
                let leer = (n.0, [0; WAREN], n.2);
                let a = alt.get(id).unwrap_or(&leer);
                if a.1 == n.1 {
                    continue;
                }
                for g in 0..WAREN {
                    if a.1[g] == n.1[g] || von_selbst(&w, Ware::ALLE[g], a.1[g] > n.1[g]) {
                        continue;
                    }
                    // What somebody holds all at once was made just now, or it is gone from a place in reach.
                    if n.2.is_none() && n.1[g] > a.1[g] && w.buch.rein[g] == rein[g] {
                        let fort = |i: &(u8, u32), v: &(Ort, [u16; WAREN], Option<usize>)| v.1[g] > neu.get(i).map_or(0, |x| x.1[g]) && reicht(&w, v, n.0, Ware::ALLE[g]);
                        // One sets it down in the very step the other lifts it: through the store that both reach.
                        let durch = |v: &(Ort, [u16; WAREN], Option<usize>)| w.bauten.iter().any(|b| b.drin(v.0, griff(Ware::ALLE[g])) && b.drin(n.0, griff(Ware::ALLE[g])));
                        let gab = |i: &(u8, u32), v: &(Ort, [u16; WAREN], Option<usize>)| i.0 != 0 && v.1[g] > neu.get(i).map_or(0, |x| x.1[g]) && durch(v);
                        if !alt.iter().any(|(i, v)| i != id && (fort(i, v) || gab(i, v))) {
                            alle.push(format!("Saat {saat} Tag {} {:.1} h: {} aus dem Nichts bei {id:?}, fort bei {:?}", w.tag(), w.stunde(), Ware::ALLE[g].name(), alt.iter().filter(|(i, v)| v.1[g] > neu.get(i).map_or(0, |x| x.1[g])).map(|(i, v)| (i, v.2.map(|k| w.bauten[k].art.name()), abstand(v.0, n.0))).collect::<Vec<_>>()));
                        }
                    }
                    // A tree that fell across a plot stays there as its first trunk: whoever trims it stands at the other end.
                    let gefaellt = |i: usize| !w.bauten[i].fertig() && g == Ware::Stamm as usize && w.buch.rein[g] > rein[g] && w.leute.iter().any(|m| w.bauten[i].drin(m.ort, 9.));
                    if !n.2.is_some_and(gefaellt) && !w.leute.iter().any(|m| reicht(&w, n, m.ort, Ware::ALLE[g])) {
                        let nah = w.leute.iter().map(|m| abstand(n.0, m.ort)).fold(f32::MAX, f32::min);
                        let was = n.2.map_or("", |i| w.bauten[i].art.name());
                        let gab: Vec<_> = alt.iter().filter(|(i, v)| v.1[g] > neu.get(i).map_or(0, |x| x.1[g])).map(|(i, v)| (i, v.0)).collect();
                        alle.push(format!("Saat {saat} Tag {} {:.1} h: {} {} -> {} bei {was} {id:?} {:?}, der Nächste {nah:.1} m weg, es gab {gab:?}", w.tag(), w.stunde(), Ware::ALLE[g].name(), a.1[g], n.1[g], n.0));
                    }
                }
            }
            for (id, a) in alt.iter().filter(|x| !neu.contains_key(x.0) && x.1.1.iter().any(|&n| n > 0)) {
                // Fresh fish somebody had to leave on the ground spoils there as it does in the house.
                let verdorben = (0..WAREN).all(|g| a.1[g] == 0 || von_selbst(&w, Ware::ALLE[g], true));
                let hinaus = id.0 == 3;
                if !hinaus && !verdorben && !w.leute.iter().any(|m| abstand(m.ort, a.0) < 9.) {
                    alle.push(format!("Saat {saat} Tag {} {:.1} h: {id:?} ist fort samt {:?}", w.tag(), w.stunde(), Ware::ALLE.iter().filter(|&&g| a.1[g as usize] > 0).map(|g| g.name()).collect::<Vec<_>>()));
                }
            }
            alt = neu;
            if k % 200 == 0 {
                spieler::regiere(&mut w, &mut suche);
                alt = bild(&w);
            }
        }
    }
    for z in alle.iter().take(60) {
        println!("{z}");
    }
    assert!(alle.is_empty(), "{} Waren sind gesprungen", alle.len());
}
