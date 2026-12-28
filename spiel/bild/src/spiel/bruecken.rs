//! Preview and click both ask for a fresh road. A site may have appeared since the last frame.
use crate::*;
use regeln::strasse::{Brueckenfehler, Decke};

impl Spiel {
    pub(super) fn bruecke_zeigen(&self, t: &mut Teile, frei: bool) -> tafel::Hand {
        let v = match (self.modus, self.unter) {
            (Modus::Bruecke(d), Some(u)) if frei => Some(self.welt.brueckenvorschlag([u.x, u.z], d)),
            _ => None,
        };
        t.haeuser.halte_bruecke(&self.welt, v.as_ref().and_then(|v| v.as_ref().ok()).map(|x| x.0));
        match v {
            Some(Ok((_, v))) => {
                let name = if v.decke == Decke::Kies { "Holzsteg" } else { "Steinbrücke" };
                let preis = v.kosten.paare().map(|(w, n)| (w as u8, n, self.welt.gezaehlt(w)[0] < n as u32)).collect();
                tafel::Hand::Preis(name, preis, None, None)
            }
            Some(Err(e)) => {
                let grund = match e {
                    Brueckenfehler::KeinBach => "Kein Bach in der Nähe",
                    Brueckenfehler::ZuBreit => "Hier ist das Wasser zu breit",
                    Brueckenfehler::Grund(n) => texte::kurz(n),
                };
                tafel::Hand::Strasse(0, vec![], [0; 2], Some(grund.into()))
            }
            None => tafel::Hand::Leer,
        }
    }

    pub(super) fn bruecke_bauen(&mut self, p: Ort, decke: Decke) {
        if let Ok((_, v)) = self.welt.brueckenvorschlag(p, decke)
            && self.welt.befehl(Befehl::Strasse { zuege: v.zuege, decke }).is_ok()
        {
            self.modus = Modus::Schau;
            self.klick("stone");
        } else {
            self.klick("fehler");
        }
    }
}
