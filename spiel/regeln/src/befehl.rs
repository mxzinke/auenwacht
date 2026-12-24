//! Everything the player can order. The picture changes nothing itself.
use crate::bauen::{Art, Betrieb, Nein};
use crate::leute::Haltung;
use crate::wunsch::Stand;
use crate::{Ort, Ware, Welt, abstand};

#[derive(Clone, Debug)]
pub enum Befehl {
    Bau {
        art: Art,
        ort: Ort,
        dreh: f32,
    },
    /// Walls and ways along a drawn line.
    Reihe {
        art: Art,
        punkte: Vec<Ort>,
    },
    /// The castle gets its next part.
    Burg,
    Abriss(u32),
    /// Lets a site or a demolition rest or goes back on it.
    Betrieb(u32, Betrieb),
    Revier(u32, Ort),
    Waffen(u32, bool),
    Umsetzen {
        mensch: u32,
        bau: Option<u32>,
    },
    Versprich(u32),
    Ablehnen(u32),
    Kerbe(Ware, Option<u16>),
    Kaufe {
        haendler: u32,
        ware: Ware,
        menge: u16,
    },
    /// Corn from the dealer against a promise for the great market.
    Leihen(u32),
    Schuerfen(u32),
    Gebiet(usize),
    Wache(Vec<u32>, Option<Ort>),
    Fest,
    /// Listens to what is whispered at the tavern.
    Zuhoeren,
    Schlichten(crate::nacht::Urteil),
    /// Stop, thief!
    Haltet(u32),
    /// Brings a site to the front of the row.
    Zuerst(u32),
}
impl Welt {
    pub fn befehl(&mut self, b: Befehl) -> Result<(), Nein> {
        match b {
            Befehl::Bau { art, ort, dreh } => {
                let an = self.pruefe(art, ort, dreh)?;
                self.setze(art, ort, dreh, an, false);
            }
            Befehl::Reihe { art, punkte } => {
                let mut steht = false;
                for (ort, dreh) in self.reihe(art, &punkte) {
                    if self.pruefe(art, ort, dreh).is_ok() {
                        self.setze(art, ort, dreh, None, false);
                        steht = true;
                    }
                }
                return if steht { Ok(()) } else { Err(Nein::Belegt) };
            }
            Befehl::Burg => return self.burg_ausbauen(),
            Befehl::Abriss(id) => {
                if id == self.bauten[0].id {
                    return Err(Nein::Gesperrt);
                }
                let anbauten: Vec<u32> = self.bauten.iter().filter(|b| b.an == Some(id) || b.id == id).map(|b| b.id).collect();
                for a in anbauten {
                    let b = self.bau_mut(a).unwrap();
                    b.abriss = !b.abriss || a != id;
                }
                for h in &mut self.haushalte {
                    if h.haus == Some(id) {
                        h.haus = None;
                    }
                }
            }
            Befehl::Betrieb(id, was) => {
                if let Some(b) = self.bau_mut(id) {
                    b.betrieb = was;
                }
            }
            Befehl::Revier(id, ort) => {
                let mitte = self.bau(id).map_or(ort, |b| b.ort);
                if abstand(mitte, ort) > 90. {
                    return Err(Nein::ZuWeit);
                }
                if let Some(b) = self.bau_mut(id) {
                    b.revier = ort;
                }
            }
            Befehl::Waffen(id, was) => {
                if let Some(b) = self.bau_mut(id) {
                    b.waffen = was;
                }
            }
            Befehl::Umsetzen { mensch, bau } => {
                if let Some(b) = bau.and_then(|id| self.bau(id)) {
                    if self.haende(b.id) >= b.art.plan().haende as usize {
                        return Err(Nein::Voll);
                    }
                }
                if let Some(i) = self.leute.iter().position(|m| m.id == mensch && m.tauglich()) {
                    self.leute[i].arbeit = bau;
                    self.leute[i].fest = true;
                    // The load in the hands still goes to its place.
                    if self.leute[i].traegt.is_none() && self.leute[i].haltung != Haltung::Liegen {
                        let plan = std::mem::take(&mut self.leute[i].plan);
                        self.merke(&plan, -1);
                        self.leute[i].pfad.clear();
                    }
                }
            }
            Befehl::Versprich(id) | Befehl::Ablehnen(id) => {
                let ja = matches!(b, Befehl::Versprich(_));
                if let Some(x) = self.bitten.iter_mut().find(|x| x.id == id && x.stand == Stand::Offen) {
                    x.stand = if ja { Stand::Versprochen } else { Stand::Vorbei };
                }
            }
            Befehl::Kerbe(w, n) => self.kerben[w as usize] = n,
            Befehl::Kaufe { haendler, ware, menge } => {
                for _ in 0..menge {
                    if !self.kaufe(haendler, ware) {
                        return Err(Nein::Voll);
                    }
                }
            }
            Befehl::Leihen(id) => {
                if !self.leihen(id) {
                    return Err(Nein::Gesperrt);
                }
            }
            Befehl::Schuerfen(i) => {
                if let Some(a) = self.adern.get_mut(i as usize) {
                    a.auftrag = !a.auftrag;
                }
            }
            Befehl::Gebiet(g) => {
                if !self.gebiet_kaufen(g) {
                    return Err(Nein::Gesperrt);
                }
            }
            Befehl::Wache(ids, ort) => self.wache_senden(&ids, ort),
            Befehl::Fest => {
                // A barrel of wine for everybody.
                if self.bestand(Ware::Wein) == 0 || self.fest > 0. {
                    return Err(Nein::Gesperrt);
                }
                if let Some(b) = self.bauten.iter_mut().find(|b| b.lager[Ware::Wein] > 0) {
                    b.lager[Ware::Wein] -= 1;
                }
                self.verbrauche(Ware::Wein, 1);
                self.feste_feiern(24. - self.stunde().min(18.));
            }
            Befehl::Zuhoeren => {
                if !self.zuhoeren() {
                    return Err(Nein::Gesperrt);
                }
            }
            Befehl::Schlichten(u) => {
                if !self.schlichten(u) {
                    return Err(Nein::Gesperrt);
                }
            }
            Befehl::Haltet(id) => {
                if !self.haltet_den_dieb(id) {
                    return Err(Nein::Gesperrt);
                }
            }
            Befehl::Zuerst(id) => {
                self.zuerst = Some(id);
            }
        }
        Ok(())
    }
    /// The pieces of a wall or way along a line.
    pub fn reihe(&self, art: Art, punkte: &[Ort]) -> Vec<(Ort, f32)> {
        let l = art.plan().mass[0] - 0.15;
        let mut aus = vec![];
        for p in punkte.windows(2) {
            let d = abstand(p[0], p[1]);
            let n = (d / l).round().max(1.) as usize;
            let dreh = (p[1][0] - p[0][0]).atan2(p[1][1] - p[0][1]) - std::f32::consts::FRAC_PI_2;
            for k in 0..n {
                let t = (k as f32 + 0.5) / n as f32;
                aus.push(([p[0][0] + (p[1][0] - p[0][0]) * t, p[0][1] + (p[1][1] - p[0][1]) * t], dreh));
            }
        }
        aus
    }
}
