//! Orders issued before a surrender or a peace treaty.
use super::Seite;
use super::zug::{Ausgang, Zugstand};
use crate::Welt;
use crate::leute::Rolle;

impl Welt {
    pub(super) fn waffenruhe(&mut self, nr: u8) {
        self.herrschaften.forderung = self.herrschaften.forderung.filter(|f| f.nr != nr);
        for z in self.herrschaften.zuege.iter_mut().filter(|z| z.von == Seite::Herr(nr) && z.gegen == Seite::Wir) {
            match z.stand {
                Zugstand::Ruestet => (z.stand, z.seit, z.ausgang) = (Zugstand::Daheim, self.zeit, Ausgang::Umgekehrt),
                Zugstand::Marsch => {
                    z.heim = z.koepfe;
                    (z.stand, z.seit, z.ausgang) = (Zugstand::Rueckweg, self.zeit, Ausgang::Umgekehrt);
                }
                Zugstand::Kampf => z.ausgang = Ausgang::Umgekehrt,
                _ => {}
            }
        }
        // Keep the march until the last survivor and the goods he carries are accounted for.
        for k in 0..self.banden.len() {
            let b = &mut self.banden[k];
            if b.land != Some(nr) || b.abgezogen {
                continue;
            }
            (b.flieht, b.abgezogen) = (true, true);
            let id = b.id;
            self.hinterlassen(id);
            for i in 0..self.leute.len() {
                let m = &self.leute[i];
                if m.rolle == Rolle::Raeuber(id) && m.tot.is_none() && !m.fort {
                    self.losreissen(i);
                }
            }
        }
    }
}
