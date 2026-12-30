//! One family and its hearth.
mod aufbruch;
mod not;
use crate::{Ware, welt::Grund};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct Haushalt {
    pub id: u32,
    pub name: String,
    /// Without a house of its own it sleeps in the hall of the castle.
    pub haus: Option<u32>,
    /// The house it has moved to for the winter, to share a fire: a neighbour's, or the hall of the castle.
    #[serde(default)]
    pub unter: Option<u32>,
    /// What the smaller helpings have saved, in loads.
    #[serde(default)]
    gespart: f32,
    /// Days without bread, days without a fire.
    hunger: f32,
    /// The day of the last supper, counted from one.
    #[serde(default)]
    gegessen: u32,
    kalt: f32,
    /// What is left of the last log on the hearth, in loads.
    glut: f32,
    pub satt: f32,
    /// -1 miserable .. 1 glad, and why.
    pub laune: f32,
    pub gruende: Vec<(Grund, f32)>,
    /// What was eaten in the last days, for the wish of variety.
    pub speisen: Vec<Ware>,
    pub bier: f32,
    pub tuch: f32,
    pub versprechen: f32,
    /// Sent home from the gate with a no; fades with the days.
    #[serde(default)]
    pub abgewiesen: f32,
    pub trauer: f32,
    koffer: bool,
    /// Once the first has left, the others follow even if the mood turns.
    #[serde(default)]
    zieht_fort: bool,
    /// The day the suitcase was packed, counted from one.
    #[serde(default)]
    gepackt: u32,
    pub seit: u32,
    /// Days a quarrel with the neighbours still lasts.
    #[serde(default)]
    pub zank: f32,
    /// What the last story left behind: thanks or a grudge.
    #[serde(default)]
    pub dank: f32,
    /// The baby, and the day the last one was born, counted from one.
    #[serde(default)]
    pub kind: Option<crate::leben::Saeugling>,
    #[serde(default)]
    pub geburt: u32,
    /// What they have asked for at the gate, and how often.
    #[serde(default)]
    pub gebeten: Vec<(crate::wunsch::Anliegen, u8)>,
    /// What is in the purse, in pennies: a hundred to the thaler. See steuer.rs.
    #[serde(default)]
    pub beutel: i32,
    /// Earned since somebody last came for the tax, what of it is still owed, and how often it was not there.
    #[serde(default)]
    pub verdient: i32,
    #[serde(default)]
    pub schuldet: i32,
    #[serde(default)]
    pub saeumig: u8,
    /// Evenings in a row on which they were out of humour. See beliebt.rs.
    #[serde(default)]
    pub verdrossen: u8,
    /// The day the tax was last collected here, counted from one, and until when it may wait.
    #[serde(default)]
    pub besteuert: u32,
    #[serde(default)]
    pub gestundet: u32,
}

impl Haushalt {
    pub(crate) fn neu(id: u32, name: &str, haus: Option<u32>, seit: u32) -> Self {
        Self {
            id,
            name: name.into(),
            haus,
            unter: None,
            gespart: 0.,
            hunger: 0.,
            gegessen: 0,
            kalt: 0.,
            glut: 0.4,
            satt: 0.,
            laune: 0.2,
            gruende: vec![],
            speisen: vec![],
            bier: 0.,
            tuch: 0.,
            versprechen: 0.,
            abgewiesen: 0.,
            trauer: 0.,
            koffer: false,
            zieht_fort: false,
            gepackt: 0,
            seit,
            zank: 0.,
            dank: 0.,
            kind: None,
            geburt: 0,
            gebeten: vec![],
            beutel: 0,
            verdient: 0,
            schuldet: 0,
            saeumig: 0,
            verdrossen: 0,
            besteuert: 0,
            gestundet: 0,
        }
    }

    pub(crate) fn nach_trauung(alt: Self, id: u32, seit: u32, beutel: i32) -> Self {
        Self {
            id,
            haus: None,
            unter: None,
            gespart: 0.,
            seit,
            zank: 0.,
            versprechen: 0.,
            abgewiesen: 0.,
            koffer: false,
            zieht_fort: false,
            trauer: 0.,
            dank: 0.6,
            tuch: 0.,
            bier: 0.,
            beutel,
            verdient: 0,
            schuldet: 0,
            saeumig: 0,
            gestundet: 0,
            ..alt
        }
    }
}

#[test]
fn nach_der_trauung_bleibt_der_koffer_im_elternhaus() {
    let mut alt = Haushalt::neu(1, "Berg", Some(3), 0);
    alt.packen(7);
    alt.stelle_not(1., 2.);
    alt.sparen_beginnen();
    let neu = Haushalt::nach_trauung(alt, 2, 8, 12);
    assert_eq!((neu.id, neu.seit, neu.haus, neu.beutel), (2, 8, None, 12));
    assert_eq!((neu.hunger(), neu.kalt(), neu.gespart()), (1., 2., 0.));
    assert!(!neu.koffer() && !neu.zieht_fort() && neu.gepackt() == 7);
}
