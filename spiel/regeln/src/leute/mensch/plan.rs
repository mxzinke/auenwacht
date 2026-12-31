//! The next step is at the front. The village keeps track of reservations for the steps that fall away.
use super::*;

impl Mensch {
    pub fn plan(&self) -> &VecDeque<Tun> {
        &self.plan
    }
    pub fn neuer_plan(&mut self, plan: VecDeque<Tun>) -> VecDeque<Tun> {
        std::mem::replace(&mut self.plan, plan)
    }
    /// Hand back the old steps so the village can release their reservations.
    pub fn plan_abbrechen(&mut self) -> VecDeque<Tun> {
        std::mem::take(&mut self.plan)
    }
    pub fn einplanen(&mut self, schritte: impl IntoIterator<Item = Tun>) {
        self.plan.extend(schritte);
    }
    pub fn vorziehen(&mut self, schritt: Tun) {
        self.plan.push_front(schritt);
    }
    pub(crate) fn einschieben(&mut self, vor: usize, schritt: Tun) {
        self.plan.insert(vor, schritt);
    }
    pub(crate) fn schritt_erledigt(&mut self) -> Option<Tun> {
        self.plan.pop_front()
    }
    pub(crate) fn schritte_streichen(&mut self, welche: impl std::ops::RangeBounds<usize>) -> std::collections::vec_deque::Drain<'_, Tun> {
        self.plan.drain(welche)
    }
    pub(crate) fn schritt_ersetzen(&mut self, i: usize, schritt: Tun) {
        self.plan[i] = schritt;
    }
    pub(crate) fn dauer_anpassen(&mut self, i: usize, neu: impl FnOnce(f32) -> f32) {
        if let Some(Tun::Tu(_, d, _)) = self.plan.get_mut(i) {
            *d = neu(*d);
        }
    }
    pub(crate) fn trage_absetzen(&mut self) {
        self.plan.retain(|t| matches!(t, Tun::Tu(_, _, Wirkung::Ducken(..))));
    }
    pub(crate) fn schritte_aendern(&mut self) -> impl Iterator<Item = &mut Tun> {
        self.plan.iter_mut()
    }
}

#[cfg(test)]
mod proben {
    use super::*;
    #[test]
    fn was_dazwischenkommt_verschiebt_den_rest() {
        let mut m = Mensch::default();
        m.einplanen([Tun::Geh([1., 2.]), Tun::Schau([3., 4.])]);
        m.vorziehen(Tun::Renn([0., 0.]));
        m.einschieben(2, Tun::Tu(Haltung::Stehen, 3., Wirkung::Nichts));
        m.dauer_anpassen(2, |d| d - 1.);
        assert!(matches!(m.schritt_erledigt(), Some(Tun::Renn(_))));
        m.schritt_ersetzen(0, Tun::Geh([5., 6.]));
        assert!(matches!(m.schritt_erledigt(), Some(Tun::Geh([5., 6.]))));
        assert!(matches!(m.schritt_erledigt(), Some(Tun::Tu(_, 2., _))));
        assert!(matches!(m.schritt_erledigt(), Some(Tun::Schau([3., 4.]))));
        assert!(m.schritt_erledigt().is_none());
    }
    #[test]
    fn der_abgegebene_rest_bleibt_in_reihenfolge() {
        let mut m = Mensch::default();
        m.neuer_plan([Tun::Geh([0., 0.]), Tun::Renn([1., 1.]), Tun::Schau([2., 2.])].into());
        let rest = m.schritte_streichen(1..).collect();
        assert_eq!(m.neuer_plan(rest), [Tun::Geh([0., 0.])]);
        assert_eq!(m.plan_abbrechen(), [Tun::Renn([1., 1.]), Tun::Schau([2., 2.])]);
        assert!(m.plan().is_empty());
    }
    #[test]
    fn beim_absetzen_bleibt_das_ducken() {
        let mut m = Mensch::default();
        let ducken = Tun::Tu(Haltung::Frieren, 0., Wirkung::Ducken(Haltung::Stehen, 1.));
        m.einplanen([Tun::Geh([1., 2.]), ducken.clone(), Tun::Tu(Haltung::Stehen, 1., Wirkung::Bahre(3))]);
        m.trage_absetzen();
        assert_eq!(m.plan(), &[ducken]);
    }
}
