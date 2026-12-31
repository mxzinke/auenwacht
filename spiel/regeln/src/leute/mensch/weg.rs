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
    pub fn stau(&self) -> u16 {
        self.stau
    }
    pub fn rest(&self) -> f32 {
        self.rest
    }
    pub fn weicht(&self) -> f32 {
        self.weicht
    }
    pub fn am_holz(&self) -> u8 {
        self.am_holz
    }
    /// The destination is first, the next corner last.
    pub fn pfad_nehmen(&mut self, pfad: Vec<Ort>) {
        self.pfad = pfad;
    }
    pub(crate) fn pfad_gefunden(&mut self, pfad: Vec<Ort>, ende: Ort) {
        self.pfad_nehmen(pfad);
        self.weicht = 0.;
        if self.pfad.is_empty() {
            self.zwischenziel(ende);
        }
    }
    /// A wagon finds the bends again without restarting the wait.
    pub(crate) fn kurven_neu(&mut self, weg: Vec<Ort>) {
        self.pfad = weg.into_iter().skip(1).rev().collect();
        self.rest = f32::MAX;
    }
    /// Look again, keeping count of the steps spent on this stretch.
    pub fn pfad_verwerfen(&mut self) {
        self.pfad.clear();
    }
    pub(crate) fn am_zaun_umkehren(&mut self) {
        self.pfad_verwerfen();
        self.rest = -1.;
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
    /// Giving up a corner does not end a long wait at a fence.
    pub(crate) fn ecke_auslassen(&mut self, danach: Ort) {
        self.pfad.pop();
        self.rest = if self.stau > 25 { crate::abstand(self.ort, danach) } else { f32::MAX };
    }
    pub(crate) fn ecke_verlegen(&mut self, o: Ort) {
        if let Some(z) = self.pfad.last_mut() {
            *z = o;
        }
    }
    pub(crate) fn zwischenziel(&mut self, o: Ort) {
        self.pfad.push(o);
    }
    /// Every round about the same log counts: whoever is sent round it again and again steps over it in the end.
    pub(crate) fn um_das_holz<const N: usize>(&mut self, ecken: [Ort; N]) {
        self.am_holz = self.am_holz.saturating_add(10);
        self.pfad.extend(ecken.into_iter().rev());
    }
    /// Go back into the open before heading for the same corner again.
    pub(crate) fn ins_freie(&mut self, weg: Vec<Ort>) {
        self.pfad.pop();
        self.pfad.extend(weg.into_iter().rev());
        self.ausgang = self.pfad.last().copied();
        self.rest = f32::MAX;
    }
    pub(crate) fn aussen_herum(&mut self, land: &crate::Land, p: Ort, z: Ort) -> Ort {
        if self.stau == 0 {
            self.seite = 0.;
        }
        land.aussen(self.ort, p, z, &mut self.seite, self.stau < 15)
    }
    /// At somebody's hand: round trunks and walls, but through any bush.
    pub(crate) fn mitgezogen(&mut self, land: &crate::Land, von: Ort, p: Ort, z: Ort) -> Ort {
        land.aussen(von, p, z, &mut self.seite, false)
    }
    /// Out of somebody's way at once, back onto the line at leisure.
    pub(crate) fn ausweichen(&mut self, soll: f32, dt: f32) {
        let soll = soll.clamp(-1.6, 1.6);
        let eilt = soll * self.weicht >= 0. && soll.abs() > self.weicht.abs();
        self.weicht += ((soll - self.weicht) * if eilt { 0.4 } else { 0.12 }).clamp(-dt * 3., dt * 3.);
    }
    pub(crate) fn zur_seite(&mut self, d: f32) {
        self.weicht = if d < 0. { 1.2 } else { -1.2 };
    }
    pub(crate) fn an_der_bank(&mut self) {
        self.am_holz = self.am_holz.saturating_add(1);
    }
    /// After a second at the barrel, commit to the other side.
    pub(crate) fn am_fass(&mut self) {
        self.am_holz = if self.am_holz == 12 { 60 } else { self.am_holz.saturating_add(1) };
    }
    pub(crate) fn am_holz_vorbei(&mut self, vorher: u8) {
        if self.am_holz == vorher {
            self.am_holz = vorher.saturating_sub(1);
        }
    }
    pub(crate) fn zur_wende(&mut self) {
        self.stau = if self.seit > 3. { 40 } else { 0 };
    }
    pub fn stau_vorbei(&mut self) {
        self.stau = 0;
    }
    pub(crate) fn freie_bahn(&mut self) {
        (self.stau, self.rest) = (0, f32::MAX);
    }
    /// Keep pushing through for a good metre, even round a corner.
    pub(crate) fn vorangekommen(&mut self, rest: f32) {
        self.rest = rest;
        self.stau = if self.stau > crate::platz::DURCH { self.stau.saturating_sub(5) } else { 0 };
    }
    pub(crate) fn abstand_pruefen(&mut self, d: f32) {
        if d < self.rest - 0.18 || self.rest == 0. {
            self.vorangekommen(d);
        } else {
            self.stau = self.stau.saturating_add(if self.stau == crate::platz::DURCH { 30 } else { 1 });
        }
    }
    /// Every new way led back here: once with the shoulder through.
    pub(crate) fn nach_der_suche(&mut self, ziel: Ort) {
        let irrt = self.irrt(ziel);
        (self.stau, self.rest) = match self.pfad.last() {
            Some(n) if irrt => (crate::platz::DURCH + 20, crate::abstand(self.ort, *n)),
            Some(n) if self.rest < 0. => (27, crate::abstand(self.ort, *n)),
            _ => (0, f32::MAX),
        };
    }
    /// For trying out a blocked path.
    pub fn stelle_stau(&mut self, stau: u16, rest: f32) {
        (self.stau, self.rest) = (stau, rest);
    }
    /// A way to the same place was looked for from here. Again and again means that each one found leads straight back.
    /// Many short errands from one spot are no such thing.
    fn irrt(&mut self, ziel: Ort) -> bool {
        let dahin = self.sucht.replace(ziel).is_some_and(|z| crate::abstand(z, ziel) < 0.5);
        let (von, n) = match self.gesucht {
            Some((von, n)) if dahin && crate::abstand(von, self.ort) < 1.2 => (von, n.saturating_add(1)),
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
            assert!(!m.irrt(ziel));
        }
        m.weg_abbrechen();
        assert_eq!(m.umweg(), None);
        assert!(m.irrt(ziel) && m.irrt_schon());
        // Off to somewhere else: a new count.
        assert!(!m.irrt([0., 4.]) && !m.irrt_schon());
        m.ort = [2., 0.];
        assert!(!m.irrt([0., 4.]));
        assert_eq!(m.gesucht(), Some((m.ort, 1)));
    }
    #[test]
    fn am_zaun_und_nach_der_sechsten_suche_laeuft_die_geduld_weiter() {
        let mut m = Mensch::default();
        m.am_zaun_umkehren();
        m.pfad_gefunden(vec![[3., 4.]], [3., 4.]);
        m.nach_der_suche([3., 4.]);
        assert_eq!((m.stau(), m.rest()), (27, 5.));
        for _ in 0..4 {
            m.nach_der_suche([3., 4.]);
            assert_eq!((m.stau(), m.rest()), (0, f32::MAX));
        }
        m.ausweichen(1., 0.1);
        m.weg_abbrechen();
        assert_eq!(m.weicht(), 0.3);
        m.pfad_gefunden(vec![], [0., 2.]);
        assert_eq!(m.weicht(), 0.);
        m.nach_der_suche([3., 4.]);
        assert_eq!((m.stau(), m.rest()), (crate::platz::DURCH + 20, 2.));
    }
    #[test]
    fn im_gedraenge_draengelt_man_um_die_ecke_weiter() {
        let mut m = Mensch::default();
        m.pfad_nehmen(vec![[0., 2.], [1., 0.]]);
        m.stelle_stau(crate::platz::DURCH, 1.);
        m.abstand_pruefen(0.9);
        assert_eq!(m.stau(), crate::platz::DURCH + 30);
        m.ecke_auslassen([0., 2.]);
        assert_eq!(m.rest(), 2.);
        m.abstand_pruefen(1.7);
        assert_eq!(m.stau(), crate::platz::DURCH + 25);
        m.stau_vorbei();
        assert_eq!((m.stau(), m.rest()), (0, 1.7));
    }
    #[test]
    fn das_fass_haelt_auf_bis_man_daran_vorbei_ist() {
        let mut m = Mensch::default();
        for _ in 0..12 {
            m.an_der_bank();
        }
        let vorher = m.am_holz();
        m.am_fass();
        m.am_holz_vorbei(vorher);
        assert_eq!(m.am_holz(), 60);
        m.weg_abbrechen();
        m.am_holz_vorbei(m.am_holz());
        assert_eq!(m.am_holz(), 59);
    }
    /// He is not to skip the second corner, but nobody goes round the same bench for ever either.
    #[test]
    fn ein_umweg_um_die_bank_zaehlt_bis_man_darueber_steigt() {
        let mut m = Mensch::default();
        let mut runden = 0;
        while m.am_holz() <= crate::sitz::DRUEBER {
            runden += 1;
            m.an_der_bank();
            m.um_das_holz([[1., 0.], [1., 1.]]);
            for _ in 0..4 {
                assert!(m.am_holz() > 0);
                m.am_holz_vorbei(m.am_holz());
            }
        }
        assert!((3..8).contains(&runden), "{runden}");
    }
}
