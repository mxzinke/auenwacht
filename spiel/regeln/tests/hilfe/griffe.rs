//! Goods do not jump: whatever turns up somewhere was put there by a hand, and whatever is gone was taken by one.
use regeln::{
    leute::{Fuhre, Rolle},
    *,
};
use std::collections::HashMap;

/// How far a hand reaches into a store or a house, from its walls. A trunk is five metres long and taken by its end.
fn griff(g: Ware) -> f32 {
    if g == Ware::Stamm { 7.5 } else { 3. }
}
/// Cart and wagon stop before the steps, and whoever leads them stands behind or before the load.
fn fuhre(m: Option<&Mensch>) -> f32 {
    match m.map(|m| m.fuhre) {
        Some(Fuhre::Karre) => 2.5,
        Some(Fuhre::Ochse) => 6.,
        _ => 0.,
    }
}
/// Where, what is there, and which house it is.
type Haufen = (Ort, [u16; WAREN], Option<u32>);
/// Kind of place and number.
type Bild = HashMap<(u8, u32), Haufen>;

fn bild(w: &Welt) -> Bild {
    let mut b = Bild::new();
    for x in &w.bauten {
        b.insert((0, x.id), (x.ort, x.lager().0, Some(x.id)));
    }
    for m in &w.leute {
        let mut v = [0; WAREN];
        if let Some((g, n)) = m.traegt() {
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
/// Does somebody at `o` reach it, with an arm that much longer?
fn reicht(w: &Welt, a: &Haufen, o: Ort, arm: f32, ware: Ware) -> bool {
    match a.2.map(|id| w.bau(id)) {
        // The roofer takes his boards from the foot of the ladder, and that stands a good way off a high wall.
        Some(Some(b)) => {
            // The outermost basket beside the steps can stand well clear of the wall.
            b.drin(o, arm) || b.dach.as_ref().is_some_and(|d| abstand(d.fuss, o) < arm) || b.art == Art::Wohnhaus && w.stapel(b, ware).is_some_and(|(p, _)| abstand(p, o) <= 1.6)
        }
        // Pulled down in this very step.
        Some(None) => abstand(a.0, o) < 9. + arm,
        None => abstand(a.0, o) < arm,
    }
}
/// What goes without a hand: the fire eats its log on the hour, who has not eaten by eleven does so then, and what was fresh spoils at midnight.
fn von_selbst(w: &Welt, g: Ware, weniger: bool) -> bool {
    let voll = w.stunde().fract() < 0.01;
    weniger && voll && (g.essbar() && w.stunde() as u32 == 23 || matches!(g, Ware::Brennholz | Ware::Kohle) || matches!(g, Ware::Fisch | Ware::Brot) && w.stunde() < 0.5)
}
/// Mice in the granary or frost in the cabbage: both messages give the door of this very store.
fn winterschaden(w: &Welt, id: u32, ware: Ware, n: u16) -> bool {
    use winterlage::Lage;
    let lage = match ware {
        Ware::Korn => Lage::Maeuse,
        Ware::Kohl => Lage::Frostkohl,
        _ => return false,
    };
    let Some(b) = w.bau(id) else { return false };
    let hier = || w.meldungen.iter().rev().take_while(|m| m.zeit == w.zeit).filter(|m| m.ort == b.tuer());
    hier().any(|m| matches!(m.was, welt::Was::Verdorben(x, k) if x == ware && k == n)) && hier().any(|m| matches!(m.was, welt::Was::Winter(l, None) if l == lage))
}
/// Bands that are still at it.
fn kaempft(w: &Welt) -> usize {
    w.banden.iter().filter(|b| !b.rast).count()
}
fn hort(w: &Welt) -> usize {
    w.banden.iter().map(|b| b.hort.summe() as usize).sum()
}
/// What lay where one step ago.
pub struct Griffe {
    alt: Bild,
    rein: [i64; WAREN],
    raus: [i64; WAREN],
    banden: usize,
    feier: u32,
    zank: bool,
    /// What the robbers have by their fire; when they are gone it lies there in the grass.
    hort: usize,
}
impl Griffe {
    pub fn neu(w: &Welt) -> Self {
        Self {
            alt: bild(w),
            rein: w.buch.rein,
            raus: w.buch.raus,
            banden: kaempft(w),
            feier: w.feier.as_ref().map_or(0, |f| f.id),
            zank: w.geruecht.as_ref().is_some_and(|g| g.tag > 0),
            hort: hort(w),
        }
    }
    /// After every step: what has moved without a hand.
    pub fn schritt(&mut self, w: &Welt) -> Vec<String> {
        let neu = bild(w);
        let (alt, rein) = (&self.alt, &self.rein);
        let mut alle = vec![];
        let uhr = || format!("Tag {} {:.1} h", w.tag(), w.stunde());
        // After a fight a shaft is split, and the barrel for the evening is tapped.
        let sieg = w.feier.as_ref().is_some_and(|f| !f.raeumt && f.id != self.feier);
        // They may also rest at their camp before they go for good, and two who quarrel get a round.
        let aus = kaempft(w) < self.banden;
        let runde = w.geruecht.as_ref().map_or(0, |g| g.tag) == 0 && self.zank;
        let vorbei = |g: Ware| aus && matches!(g, Ware::Waffen | Ware::Bier) || (sieg || runde) && g == Ware::Bier;
        let art = |i: Option<u32>| i.and_then(|i| w.bau(i)).map_or("", |b| b.art.name());
        // Admitting a stranger costs one meal, debited directly when the decision is made.
        let mut gast = w.meldungen.iter().rev().take_while(|m| m.zeit == w.zeit).any(|m| {
            matches!(m.was, welt::Was::Ausgang(s @ vorfall::Sache::Fremder(_), _, 1 | 2)
                if w.chronik().iter().rev().find(|a| a.nr == s.nummer()).is_some_and(|a| a.wahl == 0))
        });
        for (id, n) in &neu {
            let leer = (n.0, [0; WAREN], n.2);
            let a = alt.get(id).unwrap_or(&leer);
            if a.1 == n.1 || id.0 == 2 && hort(w) < self.hort {
                continue;
            }
            for g in 0..WAREN {
                if a.1[g] == n.1[g] || von_selbst(w, Ware::ALLE[g], a.1[g] > n.1[g]) || a.1[g] > n.1[g] && vorbei(Ware::ALLE[g]) {
                    continue;
                }
                if let Some(b) = n.2
                    && let Some(weg) = a.1[g].checked_sub(n.1[g])
                    && w.buch.raus[g] == self.raus[g] + i64::from(weg)
                    && winterschaden(w, b, Ware::ALLE[g], weg)
                {
                    continue;
                }
                if gast
                    && a.1[g].checked_sub(n.1[g]) == Some(1)
                    && w.buch.raus[g] == self.raus[g] + 1
                    && Ware::ESSEN.contains(&Ware::ALLE[g])
                    && n.2.and_then(|id| w.bau(id)).is_some_and(|b| b.fertig() && b.art.lager())
                {
                    gast = false;
                    continue;
                }
                // What somebody holds all at once was made just now, or it is gone from a place in reach.
                if n.2.is_none() && id.0 != 3 && n.1[g] > a.1[g] && w.buch.rein[g] == rein[g] {
                    let arm = griff(Ware::ALLE[g]) + if id.0 == 2 { 0. } else { fuhre(w.wer(id.1)) };
                    let weniger = |i: &(u8, u32), v: &Haufen| v.1[g] > neu.get(i).map_or(0, |x| x.1[g]);
                    let fort = |i: &(u8, u32), v: &Haufen| weniger(i, v) && reicht(w, v, n.0, arm, Ware::ALLE[g]);
                    // One sets it down in the very step the other lifts it: through the store that both reach.
                    let durch = |v: &Haufen| w.bauten.iter().any(|b| b.drin(v.0, arm) && b.drin(n.0, arm));
                    let gab = |i: &(u8, u32), v: &Haufen| i.0 != 0 && weniger(i, v) && durch(v);
                    if !alt.iter().any(|(i, v)| i != id && (fort(i, v) || gab(i, v))) {
                        alle.push(format!(
                            "{}: {} aus dem Nichts bei {id:?} {:.1?}, fort bei {:?}",
                            uhr(),
                            Ware::ALLE[g].name(),
                            n.0,
                            alt.iter().filter(|(i, v)| weniger(i, v)).map(|(i, v)| (i, art(v.2), abstand(v.0, n.0))).collect::<Vec<_>>()
                        ));
                    }
                }
                // Whoever clears a camp lays its poles and boards on both sides.
                let lager = if id.0 == 2 && w.buch.rein[g] > rein[g] { 2.5 } else { 0. };
                // A tree that fell across a plot stays there as its first trunk: whoever trims it stands at the other end.
                let baum = if g == Ware::Stamm as usize && w.buch.rein[g] > rein[g] && n.2.and_then(|i| w.bau(i)).is_some_and(|b| !b.fertig()) { 1.5 } else { 0. };
                if !w.leute.iter().any(|m| reicht(w, n, m.ort, griff(Ware::ALLE[g]) + fuhre(Some(m)) + lager + baum, Ware::ALLE[g])) {
                    let nah = w.leute.iter().map(|m| abstand(n.0, m.ort)).fold(f32::MAX, f32::min);
                    alle.push(format!("{}: {} {} -> {} bei {} {id:?} {:.1?}, der Nächste {nah:.1} m weg", uhr(), Ware::ALLE[g].name(), a.1[g], n.1[g], art(n.2), n.0));
                }
            }
        }
        for (id, a) in alt.iter().filter(|x| !neu.contains_key(x.0) && x.1.1.iter().any(|&n| n > 0)) {
            // Flour spoils in the open, fish and bread too.
            let hinaus = id.0 == 3 || id.0 == 2 && Ware::ALLE.iter().all(|&g| a.1[g as usize] == 0 || matches!(g, Ware::Mehl | Ware::Fisch | Ware::Brot));
            // Who has had no supper by eleven eats from the pile where it lies.
            let hinaus = hinaus || w.stunde().fract() < 0.01 && w.stunde() as u32 == 23 && Ware::ALLE.iter().all(|&g| a.1[g as usize] == 0 || g.essbar());
            if !hinaus && !w.leute.iter().any(|m| abstand(m.ort, a.0) < 9.) {
                alle.push(format!("{}: {id:?} ist fort samt {:?}", uhr(), Ware::ALLE.iter().filter(|&&g| a.1[g as usize] > 0).map(|g| g.name()).collect::<Vec<_>>()));
            }
        }
        (self.alt, self.rein, self.banden, self.feier, self.hort) = (neu, w.buch.rein, kaempft(w), w.feier.as_ref().map_or(0, |f| f.id), hort(w));
        self.raus = w.buch.raus;
        self.zank = w.geruecht.as_ref().is_some_and(|g| g.tag > 0);
        alle
    }
}
