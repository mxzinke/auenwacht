//! Grapes go straight from a row to the press. Only finished wine is a good.
use crate::bauen::{Betrieb, Nein};
use crate::kalender::{self, HERBST, JAHRESZEIT, WINTER};
use crate::leute::{Haltung, Mensch, Tun, Wirkung};
use crate::{Art, Art::*, Bau, Land, Ort, TAG, Ware::Wein, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

pub const LESE: u32 = kalender::am(10, 1);
const JE_REIHE: u8 = 5;
const STOCKE: u8 = JE_REIHE * 3;
const ENDE: u32 = kalender::am(11, 1);

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Weinbau {
    /// Autumns lived through, including this October once the grapes are ripe.
    pub herbste: u16,
    /// One bit per pruned row, from uphill down.
    pub schnitt: u8,
    /// Baskets at the press, then barrels which still have to overwinter.
    pub trauben: u16,
    pub most: u16,
}
impl Weinbau {
    pub(crate) fn leer(&self) -> bool {
        *self == Self::default()
    }
}

#[derive(Clone, Copy)]
pub struct Weinlage {
    pub dreh: f32,
    pub steigung: f32,
}
impl Land {
    pub fn weinlage(&self, [x, z]: Ort) -> Weinlage {
        // Mean fall across the centre of the slope. The midday sun is at +Z, sunrise at +X (landschaft::licht).
        let dx = self.y([x - 3., z]) - self.y([x + 3., z]);
        let dz = self.y([x, z - 3.]) - self.y([x, z + 3.]);
        Weinlage { dreh: dx.atan2(dz), steigung: dx.hypot(dz) / 6. }
    }
}
impl Weinlage {
    /// Barrels from mature, well tended vines in an ordinary year.
    pub fn ertrag(self) -> Result<u16, Nein> {
        if self.steigung < 0.15 {
            return Err(Nein::ZuFlach);
        }
        if self.steigung >= 0.60 {
            return Err(Nein::Hang);
        }
        match (self.dreh.abs() / std::f32::consts::FRAC_PI_4).round() as u8 {
            0 => Ok(9),
            1 => Ok(7),
            2 => Ok(4),
            _ => Err(Nein::Schatten),
        }
    }
}
/// Centre of a vine in the building's own coordinates, uphill row first.
pub fn stockort(nr: u8) -> Ort {
    [(nr % JE_REIHE) as f32 * 2.2 - 4.4, (nr / JE_REIHE) as f32 * 2.5 - 2.78]
}
impl Bau {
    /// Fifteen places to stand. The vine itself is just uphill.
    pub fn rebstock(&self, nr: u8) -> (Ort, Ort) {
        let [x, z] = stockort(nr);
        (self.welt([x, z + 0.58]), self.welt([x, z]))
    }
    pub fn bottich(&self) -> Ort {
        self.welt([0., 1.4])
    }
    pub fn weinplaetze(&self) -> impl Iterator<Item = Ort> + '_ {
        let n = if self.art == Weinberg { STOCKE } else { 1 };
        (0..n).map(|k| if self.art == Weinberg { self.rebstock(k).0 } else { self.bottich() }).chain([self.tuer()])
    }
}
impl Mensch {
    /// Until the basket has actually been tipped into this press.
    pub fn traubenkorb(&self) -> Option<u32> {
        self.plan().iter().find_map(|t| match t {
            Tun::Tu(_, _, Wirkung::Trauben(id)) => Some(*id),
            _ => None,
        })
    }
}
impl Welt {
    pub fn hangrichtung(&self, art: Art, ort: Ort, dreh: f32) -> f32 {
        if art == Weinberg { self.land.weinlage(ort).dreh } else { dreh }
    }
    /// Three separate plots within walking distance. Among slopes of equal yield prefer a short walk.
    pub fn weinberge(&self) -> Vec<(Ort, f32)> {
        let mitte = crate::hof::PLATZ;
        let mut haenge = vec![];
        for x in -45..=45 {
            for z in -45..=45 {
                let p = [mitte[0] + x as f32 * 2., mitte[1] + z as f32 * 2.];
                let weg = abstand(p, mitte);
                if weg > 90. {
                    continue;
                }
                let lage = self.land.weinlage(p);
                if let Ok(ertrag) = lage.ertrag() {
                    haenge.push((ertrag, weg, p, lage.dreh));
                }
            }
        }
        haenge.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.total_cmp(&b.1)));
        let [breit, tief] = Weinberg.plan().mass;
        let mut gut: Vec<(Ort, f32)> = vec![];
        for (_, _, p, d) in haenge {
            if gut.iter().all(|g| abstand(g.0, p) > breit.hypot(tief)) && self.pruefe(Weinberg, p, d).is_ok() && !self.auf_dem_hauptweg(Weinberg, p, d) {
                gut.push((p, d));
                if gut.len() == 3 {
                    break;
                }
            }
        }
        gut
    }
    /// Read the same weather the village saw, once at harvest. Frost in the preceding winter damages the wood.
    fn weinjahr(&self) -> f32 {
        let h = self.himmel();
        let anfang = kalender::im_jahre(self.jahr(), 0) as f64;
        let regen = (JAHRESZEIT..HERBST).flat_map(|tag| (7..=19).map(move |stunde| (anfang + tag as f64) * 24. + stunde as f64)).map(|u| h.front(u)).sum::<f32>();
        let frost = (1..=JAHRESZEIT).map(|t| h.kaelte((anfang - t as f64) * TAG as f64) - 1.).fold(0., f32::max);
        (1.22 - 0.045 * regen - 0.36 * frost).clamp(0.55, 1.22)
    }
    pub(crate) fn weintag(&mut self) {
        let im = self.im_jahr();
        let wetter = if im == LESE && self.bauten.iter().any(|b| b.art == Weinberg) { self.weinjahr() } else { 1. };
        for i in 0..self.bauten.len() {
            let b = &mut self.bauten[i];
            if !b.fertig() {
                continue;
            }
            match b.art {
                Weinberg => {
                    if im == 0 {
                        b.wein.schnitt = 0;
                    }
                    b.wuchs = if im < LESE {
                        ((im + 1) as f32 / HERBST as f32).min(1.)
                    } else if im < ENDE {
                        1.
                    } else {
                        0.
                    };
                    if im == LESE {
                        let lage = self.land.weinlage(b.ort).ertrag().unwrap_or(0);
                        let alter = match b.wein.herbste {
                            0 => 0.,
                            1 => 0.4,
                            _ => 1.,
                        };
                        let pflege = 0.55 + 0.15 * b.wein.schnitt.count_ones() as f32;
                        b.wein.herbste = b.wein.herbste.saturating_add(1);
                        let ertrag = lage as f32 * alter * pflege * wetter;
                        b.garben = (ertrag.round() as u16).max((ertrag > 0.) as u16);
                        b.reif = b.garben;
                    }
                    if im >= ENDE {
                        b.reif = 0;
                    }
                }
                Kelter if im == WINTER => b.wein.trauben = 0,
                Kelter if im == 0 && b.wein.most > 0 => {
                    let n = std::mem::take(&mut b.wein.most);
                    b.einlagern(Wein, n);
                    self.mache(Wein, n);
                }
                _ => {}
            }
        }
    }
    fn keltern_bei(&self, ort: Ort) -> impl Iterator<Item = &Bau> {
        self.bauten.iter().filter(move |b| b.art == Kelter && !b.abriss() && abstand(b.ort, ort) <= Kelter.plan().weit)
    }
    pub fn kelter_am(&self, g: &Bau) -> Option<&Bau> {
        self.keltern_bei(g.ort)
            .filter(|b| b.fertig() && b.heil() && b.betrieb != Betrieb::Steht)
            .filter(|b| {
                let unterwegs = self.leute.iter().filter(|m| m.traubenkorb() == Some(b.id)).count();
                b.frei() as usize > b.wein.most as usize + b.wein.trauben as usize + unterwegs
            })
            .min_by(|a, b| abstand(a.ort, g.ort).total_cmp(&abstand(b.ort, g.ort)))
    }
    pub fn kelter_nah(&self, g: &Bau) -> bool {
        self.keltern_bei(g.ort).next().is_some()
    }
    pub(crate) fn weingang(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        let im = self.im_jahr();
        let schnitt = im < JAHRESZEIT;
        if (!schnitt && !(LESE..WINTER).contains(&im)) || m.traegt().is_some() {
            return false;
        }
        if !schnitt {
            // The brewer and farmers go straight here from their trades. Cut their own cabbage first as helpers do.
            if m.arbeit.is_some() && self.bauten.iter().any(|g| g.art == Weinberg && g.reif > 0) && self.garten_plan(m, p) {
                return true;
            }
            for k in self.bauten.iter().filter(|k| k.art == Kelter && k.fertig() && k.heil() && k.wein.trauben > 0 && k.betrieb != Betrieb::Steht) {
                if !self.leute.iter().any(|x| x.plan().iter().any(|t| matches!(t,Tun::Tu(_,_,Wirkung::Keltern(id)) if *id==k.id))) {
                    p.extend([Tun::Geh(k.bottich()), Tun::Schau(k.ort), Tun::Tu(Haltung::Gehen, 12., Wirkung::Keltern(k.id))]);
                    return true;
                }
            }
        }
        for g in self.bauten.iter().filter(|g| g.art == Weinberg && g.fertig() && g.heil() && g.betrieb != Betrieb::Steht && if schnitt { g.wein.schnitt != 7 } else { g.reif > 0 })
        {
            if !schnitt && self.kelter_am(g).is_none() {
                continue;
            }
            let mut belegt = 0u16;
            for x in &self.leute {
                for t in x.plan() {
                    if let Tun::Tu(_, _, Wirkung::Reben(id, nr)) = t
                        && *id == g.id
                    {
                        belegt |= 1 << nr;
                    }
                }
            }
            if !schnitt && belegt.count_ones() >= g.reif as u32 {
                continue;
            }
            let start = g.garben.saturating_sub(g.reif) as u8;
            let Some(nr) = (0..STOCKE)
                .map(|i| (7 * (i + start)) % STOCKE)
                .find(|&n| belegt & (1 << n) == 0 && (!schnitt || n % JE_REIHE == JE_REIHE / 2 && g.wein.schnitt & (1 << (n / JE_REIHE)) == 0))
            else {
                continue;
            };
            let (o, ziel) = g.rebstock(nr);
            let h = if schnitt { Haltung::Jaeten } else { Haltung::Schirren };
            p.extend([Tun::Geh(o), Tun::Schau(ziel), Tun::Tu(h, 12., Wirkung::Reben(g.id, nr))]);
            return true;
        }
        false
    }
    pub(crate) fn reben(&mut self, m: &mut Mensch, id: u32, nr: u8) {
        let im = self.im_jahr();
        let Some(g) = self.bau(id).filter(|b| b.fertig() && b.heil()) else { return };
        if im < JAHRESZEIT {
            self.bau_mut(id).unwrap().wein.schnitt |= 1 << (nr / JE_REIHE);
        } else if (LESE..ENDE).contains(&im)
            && g.reif > 0
            && let Some(k) = self.kelter_am(g)
        {
            m.einplanen([Tun::Geh(k.tuer()), Tun::Schau(k.bottich()), Tun::Tu(Haltung::Ablegen, 1.8, Wirkung::Trauben(k.id))]);
            self.bau_mut(id).unwrap().reif -= 1;
        }
    }
    pub(crate) fn trauben(&mut self, id: u32) {
        if (LESE..WINTER).contains(&self.im_jahr())
            && let Some(k) = self.bau_mut(id).filter(|b| b.fertig())
        {
            k.wein.trauben += 1;
        }
    }
    pub(crate) fn keltern(&mut self, id: u32) {
        if let Some(k) = self.bau_mut(id).filter(|b| b.fertig() && b.heil() && b.wein.trauben > 0) {
            k.wein.most += std::mem::take(&mut k.wein.trauben);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn weinwege_auch_auf_steilen_haengen() {
        for saat in 5000..5006 {
            let mut w = Welt::neu(saat);
            w.offen = crate::wunsch::REIHE.len() - 1;
            let haus = w.bauten[0].id;
            while w.einwohner() < 40 {
                w.familie_hin(4, haus);
            }
            let gut = w.weinberge();
            assert_eq!(gut.len(), 3, "Tal {saat}");
            for (i, &(p, d)) in gut.iter().enumerate() {
                assert!(w.pruefe(Weinberg, p, d).is_ok() && gut[..i].iter().all(|g| abstand(p, g.0) > 13.));
                assert_eq!(d, w.land.weinlage(p).dreh);
            }
            let mut haenge: Vec<_> = (-40..=40).flat_map(|x| (-40..=40).map(move |z| [x as f32 * 2., z as f32 * 2.])).filter(|&p| w.land.weinlage(p).ertrag().is_ok()).collect();
            haenge.sort_by(|&a, &b| w.land.weinlage(b).steigung.total_cmp(&w.land.weinlage(a).steigung));
            let ort = haenge.into_iter().find(|&p| w.pruefe(Weinberg, p, 0.).is_ok()).unwrap();
            let vorher = w.land.hoehe.clone();
            let g = w.stelle_hin(Weinberg, ort, 0.);
            assert_eq!(w.bau(g).unwrap().weinplaetze().count(), 16);
            assert!(vorher == w.land.hoehe);
            assert_eq!(w.bau(g).unwrap().dreh, w.land.weinlage(ort).dreh);
            w.karte_pruefen();
            let (o, d) = w.anbauplaetze(Kelter).into_iter().next().expect("kein Platz für eine Kelter");
            let k = w.stelle_hin(Kelter, o, d);
            w.karte_pruefen();
            for id in [g, k] {
                for p in w.bau(id).unwrap().weinplaetze() {
                    assert!(w.karte.frei(p) && w.karte.suche(w.bauten[0].tuer(), p).is_some(), "{saat} {id} {p:?}");
                }
            }
        }
    }
    #[test]
    fn weinlese_erst_nach_korn_und_kohl() {
        let mut w = Welt::neu(1);
        w.zeit = kalender::im_jahre(0, LESE) as f64 * TAG as f64;
        let g = w.stelle_hin(Weinberg, [25., 26.], 0.);
        w.bau_mut(g).unwrap().reif = 5;
        let k = w.stelle_hin(Kelter, [34., 26.], 0.);
        let a = w.stelle_hin(Acker, [50., 26.], 0.);
        let mut m = w.leute[1].clone();
        m.arbeit = Some(a);
        let haus = w.haushalt(m.haushalt).unwrap().haus.unwrap();
        w.bau_mut(haus).unwrap().gartenlos = false;
        w.bau_mut(haus).unwrap().reif = 1;
        let mut p = VecDeque::new();
        let mut feld = w.bau(a).unwrap().clone();
        feld.reif = 1;
        w.werktag(&mut m, &feld, &mut p);
        assert!(!p.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Reben(..)))));
        p.clear();
        feld.reif = 0;
        assert!(w.werktag(&mut m, &feld, &mut p));
        assert!(matches!(p.back(),Some(Tun::Tu(_,_,Wirkung::Feld(id))) if *id==haus));
        w.bau_mut(haus).unwrap().reif = 0;
        for art in [Acker, Braukeller] {
            p.clear();
            feld.art = art;
            assert!(w.werktag(&mut m, &feld, &mut p));
            assert!(matches!(p.back(),Some(Tun::Tu(_,_,Wirkung::Reben(id,_))) if *id==g));
        }
        let b = w.bau_mut(k).unwrap();
        b.wein.most = b.raum();
        assert!(!w.weingang(&m, &mut VecDeque::new()));
    }
    #[test]
    fn weinjahr_und_himmelsrichtung() {
        let mut w = Welt::neu(1);
        let mut jahre = vec![];
        for j in 1..=16 {
            w.zeit = kalender::im_jahre(j, LESE) as f64 * TAG as f64;
            jahre.push(w.weinjahr());
        }
        assert!(jahre.iter().copied().fold(0., f32::max) - jahre.iter().copied().fold(2., f32::min) > 0.1);
        let f = |dreh| Weinlage { steigung: 0.28, dreh }.ertrag().unwrap();
        let a = std::f32::consts::FRAC_PI_4;
        assert!(f(0.) > f(a) && f(a) > f(2. * a));
        assert_eq!((f(a), f(2. * a)), (f(-a), f(-2. * a)));
    }
}
