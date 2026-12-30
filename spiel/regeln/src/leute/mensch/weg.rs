//! A person follows the path from the back. Looking again need not mean starting a new journey.
use super::*;

impl Mensch {
    pub fn pfad(&self) -> &[Ort] {
        &self.pfad
    }
    pub fn gesucht(&self) -> Option<(Ort, u8)> {
        self.gesucht
    }
    pub fn umweg(&self) -> Option<(Ort, Ort, u16)> {
        self.umweg
    }
    pub fn ausgang(&self) -> Option<Ort> {
        self.ausgang
    }
    pub fn seite(&self) -> f32 {
        self.seite
    }
    /// The destination is first, the next corner last.
    pub fn pfad_nehmen(&mut self, pfad: Vec<Ort>) {
        self.pfad = pfad;
    }
    /// Look again, keeping count of the steps spent on this stretch.
    pub fn pfad_verwerfen(&mut self) {
        self.pfad.clear();
    }
    pub(crate) fn strecke_beenden(&mut self) {
        self.umweg = None;
    }
    pub(crate) fn weg_abbrechen(&mut self) {
        self.pfad_verwerfen();
        self.strecke_beenden();
    }
    pub(crate) fn ecke_erreicht(&mut self) {
        self.pfad.pop();
    }
    pub(crate) fn ecke_verlegen(&mut self, o: Ort) {
        if let Some(z) = self.pfad.last_mut() {
            *z = o;
        }
    }
    pub(crate) fn zwischenziel(&mut self, o: Ort) {
        self.pfad.push(o);
    }
    pub(crate) fn um_das_holz<const N: usize>(&mut self, ecken: [Ort; N]) {
        self.pfad.extend(ecken.into_iter().rev());
    }
    /// Go back into the open before heading for the same corner again.
    pub(crate) fn ins_freie(&mut self, weg: Vec<Ort>) {
        self.pfad.pop();
        self.pfad.extend(weg.into_iter().rev());
        self.ausgang = self.pfad.last().copied();
    }
    pub(crate) fn aussen_herum(&mut self, land: &crate::Land, p: Ort, z: Ort) -> Ort {
        if self.stau == 0 {
            self.seite = 0.;
        }
        land.aussen(self.ort, p, z, &mut self.seite, self.stau < 15)
    }
    /// A way was looked for from here. Again and again from the same spot means that each one found leads straight back to it.
    pub(crate) fn irrt(&mut self) -> bool {
        let (von, n) = match self.gesucht {
            Some((von, n)) if crate::abstand(von, self.ort) < 1.2 => (von, n.saturating_add(1)),
            _ => (self.ort, 1),
        };
        self.gesucht = Some((von, n));
        n > 5
    }
    /// The same without counting on.
    pub(crate) fn irrt_schon(&self) -> bool {
        self.gesucht.is_some_and(|(von, n)| n > 5 && crate::abstand(von, self.ort) < 1.2)
    }
    /// Changing corners, looking for another way and waiting for another wagon all reset
    /// the short count. None of them means the wagon has got away from this spot.
    pub(crate) fn fortschritt(&mut self) {
        let Some(Tun::Geh(z) | Tun::Renn(z)) = self.plan.front() else { return };
        let (von, ziel, n) = self.umweg.get_or_insert((self.ort, *z, 0));
        if *ziel != *z || crate::abstand(*von, self.ort) > 3. {
            (*von, *ziel, *n) = (self.ort, *z, 0);
        }
        *n = n.saturating_add(1);
    }
    /// A full minute circling one spot.
    pub(crate) fn kreist(&self) -> bool {
        self.umweg.is_some_and(|(_, _, n)| n >= 600)
    }
    pub(crate) fn steckt(&self) -> bool {
        // On the last stretch, give the wheels time to turn before choosing the same way again.
        self.fuhre == Fuhre::Hand && self.pfad.len() == 1 && self.stau > 110 || self.kreist()
    }
}

#[cfg(test)]
mod proben {
    use super::*;
    #[test]
    fn der_ausgang_ersetzt_nur_die_naechste_ecke() {
        let mut m = Mensch::default();
        let [ziel, ecke, frei, bank] = [[8., 2.], [4., 1.], [1., 1.], [2., 1.]];
        m.pfad_nehmen(vec![ziel, ecke]);
        m.ins_freie(vec![frei, bank, ecke]);
        assert_eq!(m.pfad(), &[ziel, ecke, bank, frei]);
        assert_eq!(m.ausgang(), Some(frei));
        m.ecke_erreicht();
        m.ecke_verlegen([2., 0.]);
        m.um_das_holz([frei, bank]);
        assert_eq!(m.pfad(), &[ziel, ecke, [2., 0.], bank, frei]);
    }
    #[test]
    fn nur_ein_abbruch_beendet_die_strecke_bei_der_neusuche() {
        let mut m = Mensch::default();
        let ziel = [4., 0.];
        m.plan.push_back(Tun::Geh(ziel));
        m.zwischenziel(ziel);
        m.fortschritt();
        m.pfad_verwerfen();
        assert!(m.pfad().is_empty());
        assert_eq!(m.umweg(), Some((m.ort, ziel, 1)));
        for _ in 0..5 {
            assert!(!m.irrt());
        }
        m.weg_abbrechen();
        assert_eq!(m.umweg(), None);
        assert!(m.irrt() && m.irrt_schon());
        m.ort = [2., 0.];
        assert!(!m.irrt());
        assert_eq!(m.gesucht(), Some((m.ort, 1)));
    }
}
