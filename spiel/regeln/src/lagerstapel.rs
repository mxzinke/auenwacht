//! What stands where in the camp: the goods on the cart and in piles around it, the logs at the fire, and room for everybody
//! to walk between them. The picture puts everything exactly where these rules say.
use crate::gruendung::{Gruendung, Zelt};
use crate::leute::{Mensch, Plan, Tun, Wirkung};
use crate::{Ort, Ware, Ware::*, Welt, abstand};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_8};

/// A turned rectangle on the ground: middle, turn and size.
pub(crate) type Kasten = (Ort, f32, Ort);

/// With ropes and pegs.
pub const ZELT: Ort = [3.4, 4.1];
pub const HERRENZELT: Ort = [4.1, 5.];
pub const KARREN: Ort = [1.95, 3.5];
/// One sits a hand's breadth before the middle of the log.
const HINTER: f32 = 0.15;
/// Firewood behind the backs of those who sit there: how far from the fire, and how much ground it takes.
const SCHEITE: (f32, Ort) = (3.4, [1.1, 0.5]);
/// Cart and all piles together, seen from the cart. The drawbar points to +z.
const LADEPLATZ: (Ort, Ort) = ([-0.1, -2.5], [10.4, 9.6]);
/// So many piles of what is built with, side by side.
const HAUFEN: usize = 4;
/// Everything else stands in rows behind the cart. Each good keeps its place there, so nothing moves when another one runs out.
/// Food comes first and has two places behind each other.
const VORN: [Ware; 10] = [Bier, Fisch, Fisch, Kohl, Kohl, Kohl, Salzfisch, Salzfisch, Korn, Brot];
const HINTEN: [Ware; 10] = [Mehl, Wolle, Eisen, Werkzeug, Waffen, Salz, Tuch, Wein, Kohle, Glas];

/// Goods that lie on the ground in one heap.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Stapel {
    pub ware: Ware,
    pub menge: u16,
    pub ort: Ort,
    pub dreh: f32,
    /// Long side first for timber and boards: they lie along the cart.
    pub mass: Ort,
}
/// How many pieces of a good lie on the cart itself: tools in the right half, cabbage in the left one.
pub fn auf_dem_karren(w: Ware) -> u16 {
    match w {
        Kohl => 6,
        Werkzeug => 4,
        _ => 0,
    }
}
fn je_stapel(w: Ware) -> u16 {
    match w {
        Stamm | Bretter | Brennholz => 6,
        Stein => 7,
        _ => 4,
    }
}
/// The places of a good on the ground, seen from the cart: where, how it is turned, and its size.
fn plaetze(w: Ware, hopfen: bool) -> Vec<Kasten> {
    let r = 0..HAUFEN;
    let x = |k: usize| k as f32 - 4.5;
    match w {
        Stamm => r.map(|r| ([-1.85 - 0.98 * r as f32, -0.75], FRAC_PI_2, [3., 0.9])).collect(),
        Bretter => r.map(|r| ([1.8 + 0.95 * r as f32, -0.6 - 0.25 * r as f32], FRAC_PI_2, [2., 0.6])).collect(),
        Brennholz => r.map(|r| ([-0.75 - 1.25 * r as f32, -3.05], 0., [1.1, 0.5])).collect(),
        Stein => r.map(|r| ([0.75 + 1.2 * r as f32, -3.05], 0., [1.1, 0.8])).collect(),
        _ => {
            let schief = |k: usize| 0.05 * (k % 3) as f32;
            // The last of the six cabbage places can hold hops instead.
            let mut mitte = VORN;
            if hopfen {
                mitte[5] = Hopfen;
            }
            let vorn = [VORN, mitte]
                .into_iter()
                .enumerate()
                .flat_map(|(r, reihe)| reihe.into_iter().enumerate().filter_map(move |(k, ware)| (ware == w).then_some((k, -4.3 - 1.05 * r as f32))));
            let hinten = (0..HINTEN.len()).filter(|&k| HINTEN[k] == w).map(|k| (k, -6.7));
            vorn.chain(hinten).map(|(k, z)| ([x(k), z], schief(k), [0.9, 0.9])).collect()
        }
    }
}
/// From a frame into the valley.
pub(crate) fn von((ort, dreh): (Ort, f32), p: Ort) -> Ort {
    let (s, c) = dreh.sin_cos();
    [ort[0] + p[0] * c + p[1] * s, ort[1] - p[0] * s + p[1] * c]
}
pub(crate) fn drin((ort, dreh, mass): Kasten, p: Ort, rand: f32) -> bool {
    let (s, c) = dreh.sin_cos();
    let (x, z) = (p[0] - ort[0], p[1] - ort[1]);
    (x * c - z * s).abs() < mass[0] / 2. + rand && (x * s + z * c).abs() < mass[1] / 2. + rand
}
/// Is there at least so much room between two of them?
pub(crate) fn getrennt(a: Kasten, b: Kasten, luft: f32) -> bool {
    let achsen = |k: Kasten| [[k.1.cos(), -k.1.sin()], [k.1.sin(), k.1.cos()]];
    let weite = |k: Kasten, n: Ort| achsen(k).iter().zip(k.2).map(|(a, l)| (a[0] * n[0] + a[1] * n[1]).abs() * l / 2.).sum::<f32>();
    achsen(a).into_iter().chain(achsen(b)).any(|n| ((b.0[0] - a.0[0]) * n[0] + (b.0[1] - a.0[1]) * n[1]).abs() > weite(a, n) + weite(b, n) + luft)
}
pub(crate) fn ladeplatz(karren: (Ort, f32)) -> Kasten {
    (von(karren, LADEPLATZ.0), karren.1, LADEPLATZ.1)
}
impl Welt {
    fn stapelplaetze(&self, w: Ware) -> Vec<Stapel> {
        let Some(k) = self.lager_da().map(|g| g.karren) else { return vec![] };
        let (je, mut rest) = (je_stapel(w), self.bauten[0].lager()[w].saturating_sub(auf_dem_karren(w)));
        let lege = |(o, d, mass): Kasten| {
            let menge = rest.min(je);
            rest -= menge;
            Stapel { ware: w, menge, ort: von(k, o), dreh: k.1 + d, mass }
        };
        plaetze(w, self.bauten[0].lager()[Hopfen] > 0).into_iter().map(lege).collect()
    }
    /// The ground on which the founders put down their load, however much of it is still there: middle, turn and size.
    pub fn ladehof(&self) -> Option<(Ort, f32, Ort)> {
        self.gruendung.as_ref().map(|g| ladeplatz(g.karren))
    }
    /// What lies beside the cart. What finds no place there any more is not shown.
    pub fn lagerstapel(&self) -> Vec<Stapel> {
        Ware::ALLE.into_iter().flat_map(|w| self.stapelplaetze(w)).filter(|s| s.menge > 0).collect()
    }
    /// Where one reaches for a good in the camp, and the way one looks then: beside its last pile, or beside the cart.
    pub(crate) fn lagergriff(&self, w: Ware) -> Option<(Ort, f32)> {
        let karren = self.lager_da()?.karren;
        let stapel = self.stapelplaetze(w);
        let liegt = stapel.iter().rev().find(|s| s.menge > 0).map(|s| (s.ort, s.dreh, s.mass));
        let erster = stapel.first().filter(|_| auf_dem_karren(w) == 0).map(|s| (s.ort, s.dreh, s.mass));
        let wagen = (karren.0, karren.1, KARREN);
        let mitte = von(karren, [0., -1.5]);
        [liegt.or(erster), Some(wagen)].into_iter().flatten().find_map(|kasten| {
            let seiten = (0..4).map(|k| k as f32 * FRAC_PI_2).flat_map(|q| {
                let (weit, breit) = if q.sin().abs() > 0.5 { (kasten.2[0], kasten.2[1]) } else { (kasten.2[1], kasten.2[0]) };
                [0., 0.3, -0.3].map(|v| {
                    // One arm's length before the edge, see `davor`.
                    let p = von((kasten.0, kasten.1 + q), [v * breit, -weit / 2. + 0.1]);
                    (p, kasten.1 + q)
                })
            });
            let steht = |s: &(Ort, f32)| crate::bauen::davor(*s);
            // From outside, not from the gap between two piles.
            seiten.filter(|s| self.karte.frei(steht(s))).max_by(|a, b| abstand(steht(a), mitte).total_cmp(&abstand(steht(b), mitte)))
        })
    }
    /// What nobody walks through in the camp.
    pub(crate) fn lagergestelle(&self) -> Vec<Kasten> {
        let Some(g) = self.lager_da() else { return vec![] };
        let mut v: Vec<Kasten> = self.zelte().into_iter().map(|z| (z.ort, z.dreh, ZELT)).collect();
        v.extend([(g.feuer, 0., [1.3, 1.3]), (g.karren.0, g.karren.1, KARREN), (g.schlaf.0, g.schlaf.1, HERRENZELT)]);
        v.extend(self.lagerstapel().into_iter().map(|s| (s.ort, s.dreh, s.mass)));
        let sitze = self.feuersitze();
        // Every third one is a log, the others are blocks. Everybody passes close by them: only what they cover is closed.
        let knapp = |m: Ort| m.map(|l| (l - 0.5).max(0.));
        v.extend(sitze.iter().enumerate().map(|(k, &s)| (von(s, [0., -HINTER]), s.1, knapp(if k % 3 == 0 { [1.9, 0.56] } else { [0.5, 0.5] }))));
        v.extend(sitze.first().map(|s| (von((g.feuer, s.1 + FRAC_PI_8), [0., SCHEITE.0]), s.1 + FRAC_PI_8, knapp(SCHEITE.1))));
        v
    }
    /// Nobody builds where the camp stands.
    pub(crate) fn im_lager(&self, p: Ort) -> bool {
        let Some(g) = self.lager_da() else { return false };
        abstand(p, g.feuer) < 4.4 || g.kaesten().any(|k| drin(k, p, 0.8))
    }
    /// Before the flap of the tent somebody sleeps in: whoever finds no place of his own crawls in with the others.
    pub(crate) fn zelteingang(&self, haushalt: u32) -> Option<(Ort, Ort)> {
        let g = self.lager_da()?;
        let zelte = self.zelte();
        let eigen = zelte.iter().find(|z| z.haushalt == haushalt);
        let (ort, dreh, tief) = match eigen.or(zelte.first().filter(|_| self.haushalt(haushalt).is_some())) {
            Some(&Zelt { ort, dreh, .. }) => (ort, dreh, ZELT[1]),
            None => (g.schlaf.0, g.schlaf.1, HERRENZELT[1]),
        };
        Some((von((ort, dreh), [0., tief / 2. + 0.6]), ort))
    }
    /// As long as there is no castle nobody goes to bed at its gate: the way home ends at the tent.
    pub(crate) fn ins_zelt(&self, m: &Mensch, p: &mut Plan) {
        if !self.lagerplatz() {
            return;
        }
        let (id, tor) = (self.bauten[0].id, self.bauten[0].tuer());
        let Some((vor, zelt)) = self.zelteingang(m.haushalt) else { return };
        for i in 0..p.len() {
            let hinein = (i + 1..p.len().min(i + 3)).find(|&j| matches!(p[j], Tun::Tu(_, _, Wirkung::Rein(b)) if b == id));
            let (Tun::Geh(z) | Tun::Renn(z)) = &mut p[i] else { continue };
            let Some(j) = hinein.filter(|_| abstand(*z, tor) < 0.1) else { continue };
            *z = vor;
            if let Tun::Schau(z) = &mut p[j - 1] {
                *z = zelt;
            }
        }
    }
}
impl Gruendung {
    /// Everything that is kept free for the camp, also for tents and piles that are not there yet.
    pub(crate) fn kaesten(&self) -> impl Iterator<Item = Kasten> {
        let zelte = self.plaetze.iter().map(|z| (z.0, z.1, ZELT));
        zelte.chain([(self.schlaf.0, self.schlaf.1, HERRENZELT), ladeplatz(self.karren)])
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::gruendung::{AM_FEUER, Aufbruch};

    /// At the start and with five families and a full store: nothing stands in anything else, and everybody gets everywhere.
    #[test]
    fn im_lager_bleibt_ueberall_ein_weg() {
        let (mut knapp, mut fehler) = (0, vec![]);
        for saat in 0..40 {
            let mut w = Welt::gegruendet(saat, &Aufbruch::vorschlag(saat));
            for voll in [false, true] {
                if voll {
                    while w.haushalte.len() < AM_FEUER {
                        w.familie(4, None, None);
                    }
                    Ware::ALLE.into_iter().for_each(|x| w.bauten[0].stelle_lager(x, 40));
                    w.zelte_pruefen();
                }
                w.gestelle_pruefen();
                w.karte_pruefen();
                if w.zelte().len() < w.haushalte.len() {
                    knapp += 1;
                    let g = w.gruendung.as_ref().unwrap();
                    println!("{saat}: {} Plätze, Feuer {:.0?}, Herr {}", g.plaetze.len(), g.feuer, g.schlaf != g.karren);
                }
                let g = w.lagergestelle();
                for (i, a) in g.iter().enumerate() {
                    for (j, b) in g[..i].iter().enumerate().filter(|(_, b)| !getrennt(*a, **b, 0.)) {
                        fehler.push(format!("{saat}/{voll}: {i} {a:.1?} steht in {j} {b:.1?}"));
                    }
                    if drin((w.bauten[0].ort, w.bauten[0].dreh, crate::Art::Burg.plan().mass), a.0, a.2[0].min(a.2[1]) / 2. + 0.5) || w.land.y(a.0) < 0.3 {
                        fehler.push(format!("{saat}/{voll}: {i} {a:.1?} steht in der Burg oder im Nassen"));
                    }
                }
                let tor = w.bauten[0].tuer();
                let mut hin = |was: String, o: Ort, weit: f32| {
                    let da = w.karte.nah_ort(o).filter(|f| abstand(*f, o) < weit);
                    if da.and_then(|_| w.karte.suche(tor, o)).is_none() {
                        fehler.push(format!("{saat}/{voll}: kein Weg zu {was} {o:.1?}"));
                    }
                };
                for x in Ware::ALLE {
                    match w.lagergriff(x) {
                        Some(s) => hin(format!("{x:?}"), crate::bauen::davor(s), 1.),
                        None => hin(format!("{x:?} (kein Griff)"), [999.; 2], 1.),
                    }
                }
                w.feuersitze().into_iter().for_each(|s| hin("Sitz".into(), s.0, 2.));
                w.haushalte.iter().for_each(|h| hin("Zelt".into(), w.zelteingang(h.id).unwrap().0, 1.2));
                hin("Herrenzelt".into(), w.zelteingang(0).unwrap().0, 1.2);
                hin("Brunnen".into(), [crate::hof::PLATZ[0] + 2., crate::hof::PLATZ[1]], 2.);
            }
        }
        println!("{knapp} mal zu wenig Zelte\n{}", fehler.join("\n"));
        assert!(fehler.is_empty() && knapp == 0, "{} Fehler", fehler.len());
    }
}
