//! Orders issued before a surrender or a peace treaty.
use super::Seite;
use super::zug::{Ausgang, Zugstand};
use crate::Welt;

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
                _ => {}
            }
        }
    }
}
