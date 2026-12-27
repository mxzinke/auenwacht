//! The wells whose windlass somebody turns: where he stands to the crank, and how the bucket goes while he does.
use crate::hof::PLATZ;
use crate::{Art, Ort, Welt};

/// One bucket down to the water and up again. As long as the clip `kurbeln`.
pub const UMLAUF: f32 = 5.75;
/// So many turns of the drum it is from the rim down into the water.
pub const GAENGE: f32 = 1.5;
/// How the well of the village is turned.
pub const DREH: f32 = 0.4;
/// Beside the crank, seen from the middle of the well: across along the axle, and before it. He looks along +z.
pub const VOR: f32 = 0.41;
pub const DORF: Ort = [1.7, -VOR];
pub const MARKT: Ort = [1.93, -VOR];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kurbel {
    pub brunnen: Ort,
    pub stand: Ort,
    /// Where one looks from there: over the axle.
    pub sicht: Ort,
}
fn weich(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
/// Turns let down `t` seconds into a round: first it runs, then it is drawn up more slowly.
pub fn tief(t: f32) -> f32 {
    GAENGE * (weich((t - 0.25) / 2.2) - weich((t - 2.75) / 2.8))
}
impl Kurbel {
    fn neu(brunnen: Ort, dreh: f32, o: Ort) -> Self {
        let (s, c) = dreh.sin_cos();
        let da = |p: Ort| [brunnen[0] + p[0] * c + p[1] * s, brunnen[1] - p[0] * s + p[1] * c];
        Self { brunnen, stand: da(o), sicht: da([o[0], o[1] + 2.]) }
    }
}
impl Welt {
    /// The fields round the well of a market are closed: the last step leads in from the open one beside it.
    pub(crate) fn an_die_kurbel(&self, k: &Kurbel) -> bool {
        self.karte.nah(k.stand).is_some_and(|f| crate::abstand(crate::Land::ort(f), k.stand) < 1.4)
    }
    /// All that are there: the one of the village, then those of the markets.
    pub fn kurbeln(&self) -> impl Iterator<Item = Kurbel> + '_ {
        let markt = self.bauten.iter().filter(|b| b.art == Art::Marktplatz && b.fertig()).map(|b| Kurbel::neu(b.ort, b.dreh, MARKT));
        std::iter::once(Kurbel::neu(PLATZ, DREH, DORF)).chain(markt)
    }
}

/// Whatever way the square is turned, from the open fields round its well one step leads to the crank.
#[test]
fn an_jede_kurbel_fuehrt_ein_schritt() {
    let mut w = Welt::neu(1);
    for k in 0..24 {
        let id = w.stelle_hin(Art::Marktplatz, [30. + k as f32 * 0.37, 40.], k as f32 * 0.4);
        w.karte_pruefen();
        let ort = w.bau(id).unwrap().ort;
        let kurbel = w.kurbeln().find(|x| x.brunnen == ort).unwrap();
        assert!(w.an_die_kurbel(&kurbel), "{k}: {kurbel:?}");
        w.bauten.retain(|b| b.id != id);
    }
}
