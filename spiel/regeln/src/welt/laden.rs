//! Saving, loading, and what older saves need.
use super::Welt;
use crate::bauen::Art::*;
use crate::leute::{Haltung, Rolle, Tun, Wirkung};
use crate::{Ort, abstand};

impl Welt {
    /// The village has stood for years: its ways are worn already.
    pub(crate) fn austreten(&mut self) {
        let mitte = crate::hof::PLATZ;
        let mut wege: Vec<(Ort, Ort, f32)> = self.bauten.iter().filter(|b| !b.zeltlager).map(|b| (b.tuer(), mitte, if b.art == Wohnhaus { 0.8 } else { 1.25 })).collect();
        if let Some(b) = self.bauten.get(1) {
            wege.push((self.bauten[0].tuer(), b.tuer(), 1.));
        }
        // In a whole land the roads lead away, and nothing lies at the mouth of the old valley.
        if self.land.raster.klein() {
            wege.push((mitte, self.eingang(), 1.));
        }
        for (a, b, breit) in wege {
            let Some(p) = self.karte.suche(a, b) else {
                continue;
            };
            for q in p.windows(2) {
                let l = abstand(q[0], q[1]);
                for k in 0..(l * 2.) as usize {
                    let t = k as f32 / (l * 2.);
                    let o = [q[0][0] + (q[1][0] - q[0][0]) * t, q[0][1] + (q[1][1] - q[0][1]) * t];
                    for (dx, dz) in [(0., 0.), (1., 0.), (-1., 0.), (0., 1.), (0., -1.)] {
                        self.land.tritt([o[0] + dx * breit, o[1] + dz * breit], 0.24);
                    }
                }
            }
        }
        for f in 0..self.land.felder() {
            let o = self.land.ort(f);
            let r = abstand(o, mitte);
            if r < 5.5 {
                self.land.tritt(o, 0.75 * (1. - r / 6.5));
            }
        }
        self.gelaende_neu = true;
        self.karte_pruefen();
    }
    /// Rebuilds what is not written into the save.
    pub fn nach_dem_laden(&mut self) {
        self.pegel.ergaenzen();
        self.bisherige_familien();
        let faellig = std::mem::replace(&mut self.gelaende_neu, true);
        self.hof_geaendert();
        self.stuempfe = self.land.baeume.iter().enumerate().filter_map(|(i, b)| b.gefaellt.map(|_| i)).collect();
        self.verplant.clear();
        for d in &mut self.dinge {
            d.verplant = 0;
        }
        for i in 0..self.leute.len() {
            // The old escape plans ended beside the house. The last few
            // metres to the door need a path too, especially past gardens.
            for k in 1..self.leute[i].plan().len() {
                if let Tun::Tu(_, _, Wirkung::Rein(id)) = self.leute[i].plan()[k]
                    && let Tun::Renn(z) = self.leute[i].plan()[k - 1]
                    && let Some(t) = self.bau(id).map(|b| b.tuer())
                    && abstand(t, z) > 0.01
                {
                    self.leute[i].schritt_ersetzen(k - 1, Tun::Renn(t));
                    if k == 1 {
                        self.leute[i].pfad_verwerfen();
                    }
                }
            }
            let plan = self.leute[i].plan().clone();
            self.merke(&plan, 1);
        }
        self.land.baeche();
        self.land.eis_neu();
        self.land.strassen_nachtragen();
        let gemerkt = std::mem::take(&mut self.karte.kosten);
        let zertreten = (!self.land.buesche.is_empty()).then(|| std::mem::take(&mut self.land.zertreten));
        self.gestelle_pruefen();
        self.karte_pruefen();
        self.graeber_umbetten();
        if faellig {
            self.wege_neu(&gemerkt);
        } else {
            if !self.karte.erinnern(&gemerkt) {
                self.wege_neu(&gemerkt);
            }
            if let Some(z) = zertreten {
                self.land.dickicht_erinnern(z);
            }
        }
        if self.nass < 0. {
            self.nass = self.himmel().nass(self.uhr());
            self.bruecken_neu();
            self.hauptweg_neu();
        }
    }
    /// Also part of the note beside a save: a newer game must not vouch for a file this one cannot read.
    pub const STAND_FASSUNG: u8 = super::pruefung::FASSUNG;

    /// Read back what is about to replace a working save. No migrations or rebuilding are needed here.
    pub fn stand_in_ordnung(text: &str) -> bool {
        serde_json::from_str::<Self>(text).is_ok_and(|w| w.fassung == Self::STAND_FASSUNG && w.pruefen().is_ok())
    }
    pub fn speichern(&self) -> String {
        // A save between an order and the next step would keep the old paths.
        // Settle pending changes on the snapshot, just as the next step would.
        if self.gelaende_neu {
            let mut stand = self.clone();
            stand.gestelle_pruefen();
            stand.karte_pruefen();
            return serde_json::to_string(&stand).unwrap_or_default();
        }
        serde_json::to_string(self).unwrap_or_default()
    }
    /// Whatever is wrong with a save comes back as a reason, in words the player can read.
    pub fn laden(text: &str) -> Result<Self, String> {
        super::pruefung::neuer(text)?;
        let unlesbar = |e| format!("Der Stand ist nicht lesbar ({e})");
        let w: Welt = if super::pruefung::vor_dem_kalender(text) {
            let mut v = serde_json::from_str(text).map_err(unlesbar)?;
            crate::kalender::umrechnen(&mut v);
            serde_json::from_value(v)
        } else {
            serde_json::from_str(text)
        }
        .map_err(unlesbar)?;
        // What the check does not know of must not take the other saves along.
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| w.aufbauen())).unwrap_or_else(|_| Err("Der Stand lässt sich nicht aufbauen".into()))
    }
    fn aufbauen(self) -> Result<Self, String> {
        let mut w = self;
        // Somebody the first builds lost in the middle of a step.
        w.leute.retain(|m| m.id > 0);
        for b in &mut w.bauten {
            b.lehre = b.lehre.filter(|(id, _)| w.leute.iter().any(|m| m.id == *id));
        }
        w.pruefen()?;
        // An older save may still have the completion notice. Keep its date even after the news rolls off.
        for b in w.bauten.iter_mut().filter(|b| b.fertig() && b.fertig_seit.is_none()) {
            let tuer = b.tuer();
            b.fertig_seit = w.meldungen.iter().rev().find(|m| m.was == super::Was::Fertig(b.art) && abstand(m.ort, tuer) < 0.05).map(|m| m.zeit);
        }
        // In the old books, goods placed or taken away by hand could go unrecorded.
        // Settle just that difference once, before the migrations touch any of the stores.
        if w.fassung <= 2 {
            for (i, da) in w.alles().into_iter().enumerate() {
                let (rein, raus) = (&mut w.buch.rein[i], &mut w.buch.raus[i]);
                let fehlt = da - (*rein - *raus);
                *rein += fehlt.max(0);
                *raus += (-fehlt).max(0);
            }
        }
        w.alte_dorffragen();
        if w.land.wesen.leer() {
            w.land.wesen = crate::tal::Wesen::grundtal(w.land.tal);
        }
        w.bauten.sort_by_key(|b| b.id);
        if let Some((ort, dreh)) = w.kapelle.take()
            && !w.bauten.iter().any(|b| b.art == Kapelle)
        {
            w.setze(Kapelle, ort, dreh, None, true);
        }
        // From before the nights were short: every step was a tenth of a second by the calendar too.
        if w.takt == 0 {
            w.takt = (w.zeit * 10.).round() as u64;
        }
        for b in w.bauten.iter_mut().filter(|b| b.art == Weg && b.zug.is_empty()) {
            (b.zug, b.decke) = (vec![b.welt([-2., 0.]), b.welt([2., 0.])], crate::Decke::Pflaster);
        }
        w.alte_kinderbilder();
        w.alte_lehren();
        w.stand_umstellen();
        w.alte_stege();
        w.alte_schmiede();
        w.daecher_planen();
        // Castles, squares and stores from before anybody thought of levelling them.
        if !w.lagerplatz() && w.bauten[0].ort == crate::land::BURG {
            w.land.burgplatz();
        }
        w.burgen_ausrichten();
        for id in w.bauten.iter().filter(|b| b.art.planiert() && b.fortschritt() >= 0.125).map(|b| b.id).collect::<Vec<_>>() {
            w.ebne(id, 1.);
        }
        w.doerfer_trocknen();
        w.nach_dem_laden();
        if w.leute.iter().any(|m| m.tagwerk.tag == 0) {
            w.alte_plaetze();
            w.nach_dem_laden();
        }
        w.alte_einfahrt();
        // Only now it is known where one can walk.
        w.alte_tennen();
        w.posten_pruefen();
        if w.fassung < 2 {
            if w.strassen_an_mauern() {
                w.bruecken_neu();
                w.hauptweg_neu();
            }
            w.nach_dem_laden();
        }
        w.alte_beutel();
        w.fassung = Self::STAND_FASSUNG;
        Ok(w)
    }
    /// Apply changes in order, before rebuilding paths. Keep the original version until the last repairs that need the new map.
    fn stand_umstellen(&mut self) {
        if self.fassung < 1 {
            self.alte_mauern();
        }
        if self.fassung < 2 {
            self.alte_lager();
            self.stuempfe_weg();
        }
        // The opening balance for version 3 comes before the stores change. Version 4 needs the original JSON in `laden`.
    }
    /// A piece begun before there were three heats, at a place where the anvil stands by now: the smith steps to where he works today and turns to the anvil.
    fn alte_schmiede(&mut self) {
        for m in &mut self.leute {
            let bau = |t: &Tun| if let Tun::Tu(Haltung::Schmieden, _, Wirkung::Werkt(id) | Wirkung::Rezept(id)) = t { Some(*id) } else { None };
            let Some((i, id)) = m.plan().iter().enumerate().find_map(|(i, t)| bau(t).map(|id| (i, id))) else { continue };
            if i > 0 && matches!(m.plan()[i - 1], Tun::Schau(_)) {
                continue;
            }
            let Some(b) = self.bauten.iter().find(|b| b.id == id && b.art == Schmiede) else { continue };
            let (platz, amboss) = (b.welt(Schmiede.werkplatz().unwrap().0), b.welt(crate::werk::AMBOSS));
            let hin = (amboss[0] - m.ort[0]).atan2(amboss[1] - m.ort[1]);
            if i > 0 || abstand(platz, m.ort) > 0.2 || (hin - m.blick).cos() < 0.99 {
                m.einschieben(i, Tun::Schau(amboss));
                m.einschieben(i, Tun::Geh(platz));
            }
        }
    }
    /// Robbers who lit their fire in the brook move to dry ground, everything they have with them.
    fn alte_lager(&mut self) {
        for g in 0..self.land.gebiete.len() {
            let Some(alt) = self.land.gebiete[g].lager else { continue };
            let neu = self.land.lagerplatz(alt);
            let bande = self.banden.iter().position(|b| b.lager == Some(g));
            let kampf = bande.is_some_and(|k| self.leute.iter().any(|m| m.rolle == Rolle::Raeuber(self.banden[k].id) && m.gegner.is_some()));
            if neu == alt || kampf {
                continue;
            }
            self.land.gebiete[g].lager = Some(neu);
            let Some(k) = bande else { continue };
            self.banden[k].start = neu;
            let id = self.banden[k].id;
            for m in self.leute.iter_mut().filter(|m| m.rolle == Rolle::Raeuber(id) && m.tot().is_none() && abstand(m.ort, alt) < 14.) {
                m.ort = [m.ort[0] + neu[0] - alt[0], m.ort[1] + neu[1] - alt[1]];
                m.pfad_verwerfen();
                m.plan_abbrechen();
            }
        }
    }
    /// Stages from before anybody asked for water under them: each moves out along its own line, with whoever stands on it.
    fn alte_stege(&mut self) {
        for i in 0..self.bauten.len() {
            let alt = self.bauten[i].clone();
            if alt.art != crate::Art::Fischer || self.land.nass(alt.ort) {
                continue;
            }
            let Some(ort) = (1..24).map(|k| alt.welt([0., k as f32 * 0.25])).find(|p| self.land.nass(*p)) else { continue };
            self.bauten[i].ort = ort;
            let mit = |p: &mut Ort| {
                if alt.drin(*p, 0.1) {
                    *p = [p[0] + ort[0] - alt.ort[0], p[1] + ort[1] - alt.ort[1]];
                }
            };
            for m in &mut self.leute {
                mit(&mut m.ort);
                m.pfad_verwerfen();
                for t in m.schritte_aendern() {
                    if let Tun::Geh(p) | Tun::Renn(p) | Tun::Schau(p) = t {
                        mit(p);
                    }
                }
            }
        }
    }
}
