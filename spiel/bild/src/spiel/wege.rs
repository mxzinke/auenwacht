//! Mouse gestures and orders share the same preview.
use crate::{strecke::Arbeit, zeichen::ton::*, *};
impl Spiel {
    pub(super) fn weg_nehmen(&mut self, a: Arbeit) {
        if self.modus != Modus::Reihe(Art::Weg) {
            self.weg.neu(&self.welt);
        }
        self.wahl = Wahl::Nichts;
        self.gruppe = None;
        self.blatt = None;
        self.dreh = None;
        self.linie.clear();
        self.pinsel.clear();
        self.modus = Modus::Reihe(Art::Weg);
        self.weg.wechsel(a);
    }
    pub(super) fn weg_auswahl(&mut self, o: Ort, weit: f32) -> bool {
        let Some(z) = self.netz.1.stueck(o, weit, false).cloned() else { return false };
        self.weg_nehmen(Arbeit::Ausbauen);
        self.weg.auswahl = vec![z];
        true
    }
    pub(super) fn weg_fertig(&mut self) {
        self.pinsel.clear();
        if self.weg.start.is_some() {
            self.weg.ansetzen(None);
        } else {
            self.weg.neu(&self.welt);
            self.weglegen();
        }
    }
    pub(super) fn weg_los(&mut self, p: Ort, gemalt: &[Ort]) {
        let vor = self.weg.auftraege.len();
        let laut = self.weg.los(&mut self.welt, &self.netz.1, p, gemalt);
        if self.weg.auftraege.len() > vor {
            self.netz.0 = 0;
        }
        self.klick(laut);
    }
    pub(super) fn weg_zurueck(&mut self) -> &'static str {
        self.netz.0 = 0;
        self.weg.zurueck(&mut self.welt)
    }
    pub(super) fn weg_zeigen(&mut self, t: &mut Teile) {
        let aktiv = self.modus == Modus::Reihe(Art::Weg);
        if aktiv {
            self.weg.auftraege.retain(|a| a.offen(&self.welt));
        } else if self.weg.start.is_some() {
            self.weg.ansetzen(None);
        }
        let frei = aktiv
            && self.blatt.is_none()
            && self.bilder.is_none()
            && !t.tafel.auf_leiste(self.maus)
            && self.base().get_viewport().is_some_and(|v| v.gui_get_hovered_control().is_none());
        let Some(u) = self.unter.filter(|_| frei) else {
            t.haeuser.halte_bruecken(&self.welt, &[]);
            return;
        };
        let _messung = profil::teil("Wegvorschau");
        let p = [u.x, u.z];
        let w = &self.welt;
        let werk = &mut self.weg;
        werk.vorschau(w, &self.netz.1, p, &self.pinsel, false);
        t.haeuser.halte_bruecken(w, &werk.bruecken);
        strecke::leuchte(&mut t.zeichen, w, &werk.linien, werk.belag.breite(), if werk.arbeit == Arbeit::Entfernen { ROT } else { GRUEN }, ROT);
        if let Some(o) = werk.start {
            t.zeichen.ring(w, o, 0.65, 0.24, GRUEN);
        }
        if let Some(o) = werk.ring {
            t.zeichen.ring(w, o, 1.3, 0.3, GOLD);
        } else if werk.linien.is_empty() && (werk.arbeit == Arbeit::Ziehen || !matches!(werk.hand, tafel::Hand::Leer)) {
            let farbe = if matches!(werk.hand, tafel::Hand::Strasse(0, ..)) { ROT } else { GRUEN };
            t.zeichen.ring(w, p, 0.8, 0.22, farbe);
        }
    }
}
