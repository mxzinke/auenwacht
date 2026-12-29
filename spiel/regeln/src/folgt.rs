//! Some houses are worth nothing alone: a hut for the axe, a bank for the fisher. Their other half comes by itself,
//! at the best place beside them. Whoever puts it down with his own hand goes before that, always.
use crate::bauen::{Art, Art::*, Bau};
use crate::{Ort, Ware::*, Welt, abstand};

/// The house, and what follows it.
pub const FOLGT: [(Art, Art); 4] = [(Forsthuette, Holzfaeller), (Forsthuette, Saege), (Uferhaus, Fischer), (Berghuette, Steinbruch)];
/// The house this one follows.
pub fn eltern(art: Art) -> Option<Art> {
    FOLGT.iter().find(|x| x.1 == art).map(|x| x.0)
}
impl Bau {
    /// Staked out by nobody's order, and nobody has set a stone yet: it makes room for whatever the lord wants there.
    pub fn weicht(&self) -> bool {
        self.selbst && !self.abriss && self.unberuehrt()
    }
    fn ecken(&self) -> impl Iterator<Item = Ort> {
        let [w, t] = self.mass();
        (0..25).map(move |k| self.welt([w * ((k % 5) as f32 / 4. - 0.5), t * ((k / 5) as f32 / 4. - 0.5)]))
    }
    fn beruehrt(&self, b: &Bau) -> bool {
        self.dach_zu_nah(b) || self.ecken().any(|p| b.drin(p, 0.1)) || b.ecken().any(|p| self.drin(p, 0.1))
    }
}
impl Welt {
    /// Whether this one is still to come by itself: its house stands, and there has never been one here.
    pub fn kommt_von_allein(&self, art: Art) -> bool {
        eltern(art).is_some_and(|h| self.hat(h)) && !self.gefolgt.contains(&art) && !self.bauten.iter().any(|b| b.art == art)
    }
    /// The house panel stays helpful even after the steward has spoken.
    pub fn fels_verbaut(&self, haus: u32) -> bool {
        self.bau(haus).is_some_and(|b| b.art == Berghuette && b.fertig() && !self.wird_abgerissen(haus))
            && !self.hat_daneben(haus, Steinbruch)
            && self.erlaubt(Steinbruch)
            && self.bester_anbau(Steinbruch, Some(haus)).is_none()
    }
    /// Only call this when he can actually speak. A second hut with room already solves it.
    pub fn mahne_fels(&mut self) -> bool {
        if self.fels_gemeldet || self.gefecht() || !self.erlaubt(Steinbruch) || self.bauten.iter().any(|b| b.art == Steinbruch) {
            return false;
        }
        let huetten = self.bauten.iter().filter(|b| b.art == Berghuette && !b.abriss && !self.wird_abgerissen(b.id));
        self.fels_gemeldet = huetten.clone().any(|b| b.fertig()) && huetten.filter(|b| b.fertig()).all(|b| self.fels_verbaut(b.id));
        self.fels_gemeldet
    }
    /// There has never been a stone here, and something waits for one.
    pub(crate) fn erster_stein_fehlt(&self) -> bool {
        self.geschichte.gemacht[Stein as usize] == 0 && self.bestand(Stein) == 0 && self.am_bau_fehlt(Stein) > 0
    }
    /// The wood is spoken for: what the lord has ordered lacks some of it.
    pub fn holz_vergeben(&self, art: Art) -> bool {
        // As long as nobody saws, the boards the others wait for come from here and from nowhere else.
        if self.erste_stunde() && matches!(art, Holzfaeller | Saege) {
            return false;
        }
        // And without stone the castle does not get out of the ground.
        if art == Steinbruch && self.erster_stein_fehlt() {
            return false;
        }
        art.plan().preis.iter().filter(|x| matches!(x.0, Stamm | Bretter)).any(|&(w, n)| {
            // The castle takes years, or so it seems from the camp: jetty and saw do not wait for it.
            let burg = |b: &&Bau| self.lagerplatz() && b.art == Burg;
            let fehlt: u32 = self.bauten.iter().filter(|b| !burg(b)).filter(|b| !b.fertig() && !b.abriss && !b.selbst).map(|b| b.fehlt(w) as u32).sum();
            fehlt > 0 && self.bestand(w) < fehlt + n as u32
        })
    }
    /// Every few seconds: what is missing beside a finished house is staked out.
    pub(crate) fn anbauen(&mut self) {
        for (haus, art) in FOLGT {
            // Whoever tears down the house and builds another starts over.
            if !self.bauten.iter().any(|b| b.art == haus) {
                self.gefolgt.retain(|&a| a != art);
            } else if self.bauten.iter().any(|b| b.art == art) && !self.gefolgt.contains(&art) {
                self.gefolgt.push(art);
            }
            if !self.kommt_von_allein(art) || self.alarm() || self.holz_vergeben(art) {
                continue;
            }
            let Some((ort, dreh)) = self.bester_anbau(art, None) else { continue };
            let Ok(an) = self.grund_passt(art, ort, dreh) else { continue };
            let id = self.setze(art, ort, dreh, an, false);
            self.bau_mut(id).unwrap().selbst = true;
            self.gefolgt.push(art);
        }
    }
    /// The axe near its trees, everything else near the store.
    pub(crate) fn bester_anbau(&self, art: Art, haus: Option<u32>) -> Option<(Ort, f32)> {
        let lager: Vec<Ort> = self.bauten.iter().filter(|b| b.fertig() && b.art.lager()).map(Bau::tuer).collect();
        let weg = |o: Ort| match art {
            Holzfaeller => self.waldrand(o).map_or(f32::MAX, |w| abstand(o, w)),
            _ => lager.iter().map(|&l| abstand(o, l)).fold(f32::MAX, f32::min),
        };
        // Its sister has its place already, even if nothing stands there.
        let frei = |&(ort, dreh): &(Ort, f32)| {
            let neu = Bau { ort, dreh, ..self.leer(art) };
            !self.bauten.iter().any(|b| b.weicht() && b.beruehrt(&neu))
        };
        // At the wall of its house, or as near as the ground allows, and in the main street only if there is no other place at all.
        let weg_frei = |x: &(Ort, f32)| !self.auf_dem_hauptweg(art, x.0, x.1);
        let daneben: Vec<_> = self.anbauplaetze_am(art, haus).into_iter().filter(frei).filter(|p| haus.is_none_or(|id| self.grund_passt(art, p.0, p.1) == Ok(Some(id)))).collect();
        let bester = |v: &mut dyn Iterator<Item = &(Ort, f32)>| {
            v.min_by(|a, b| if art == Acker { self.garben(b.0).total_cmp(&self.garben(a.0)) } else { weg(a.0).total_cmp(&weg(b.0)) }).copied()
        };
        bester(&mut daneben.iter().filter(|x| weg_frei(x)))
            .or_else(|| self.in_der_naehe(art, haus, |x| frei(x) && weg_frei(x)))
            .or_else(|| bester(&mut daneben.iter()))
            .or_else(|| self.in_der_naehe(art, haus, frei))
    }
    /// No wall of the house is left for a workshop: then it stands as near to it as the ground allows.
    fn in_der_naehe(&self, art: Art, haus: Option<u32>, frei: impl Fn(&(Ort, f32)) -> bool) -> Option<(Ort, f32)> {
        if !matches!(art, Holzfaeller | Saege) {
            return None;
        }
        self.bauten.iter().filter(|b| haus.is_none_or(|id| id == b.id) && art.plan().an.contains(&b.art) && b.fertig()).find_map(|b| {
            (0..400).find_map(|k| {
                let (r, a) = (5. + (k as f32 / 400.).sqrt() * 25., k as f32 * 2.399);
                let o = [b.ort[0] + r * a.sin(), b.ort[1] + r * a.cos()];
                [b.dreh, a].map(|d| (o, d)).into_iter().find(|x| self.pruefe(art, x.0, x.1).is_ok_and(|an| an.is_some() && (haus.is_none() || an == haus)) && frei(x))
            })
        })
    }
    /// The lord has put something down: what came by itself and is in its way, or is the same, gives way.
    pub(crate) fn ausweichen(&mut self, id: u32) {
        let Some(neu) = self.bau(id) else { return };
        let art = neu.art;
        let weg: Vec<(u32, Art)> = self.bauten.iter().filter(|b| b.id != id && b.weicht() && (b.art == art || b.beruehrt(neu))).map(|b| (b.id, b.art)).collect();
        if weg.is_empty() {
            return;
        }
        // Pushed aside is not turned down: it looks for another place.
        self.gefolgt.retain(|&a| a == art || !weg.iter().any(|w| w.1 == a));
        self.bauten_fort(&weg.iter().map(|w| w.0).collect::<Vec<_>>());
    }
}
