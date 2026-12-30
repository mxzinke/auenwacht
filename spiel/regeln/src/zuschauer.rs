//! What the rules have to know about the player besides his orders: where he looks, what he reads, how fast he lets the time run.
//! Together with `Welt::befehl` and `Welt::schritt` this is all a picture may tell a village.
use crate::{Ort, TAG, Welt};

/// How the player sits before the village just now. Never saved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zuschauer {
    /// He has a house in his hands: nobody comes with a question.
    pub baut: bool,
    /// How many times faster than life the days go by.
    pub eile: f32,
    /// Whose card lies open: as long as he reads, nobody runs out of time.
    pub liest: Option<u32>,
    /// Where he looks from near. There the people of other villages are real.
    pub schaut: Option<Ort>,
}
impl Welt {
    pub fn sieht_zu(&mut self, z: Zuschauer) {
        (self.baut, self.eile, self.liest, self.herrschaften.schaut) = (z.baut, z.eile, z.liest, z.schaut);
    }
    /// Behind the title sun, weather and calendar stand still, and everybody goes on with his work.
    pub fn anhalten(&mut self, steht: bool) {
        if steht != self.steht.is_some() {
            self.steht = steht.then_some(self.zeit);
        }
    }
    /// The clock alone runs on, by so many hours. Only for the morning behind the title.
    pub fn vorruecken(&mut self, stunden: f32) {
        self.zeit += stunden as f64 * TAG as f64 / 24.;
    }
    /// Whatever the rank allows may be built from the first day on.
    pub fn alles_baubar(&mut self) {
        self.kenner = true;
    }
}

#[test]
fn zusehen_aendert_nichts_am_spielstand() {
    let mut w = Welt::neu(3);
    let vorher = w.speichern();
    w.sieht_zu(Zuschauer { baut: true, eile: 4., liest: Some(1), schaut: Some([3., 4.]) });
    w.anhalten(true);
    assert!(w.baut && w.eile == 4. && w.liest == Some(1) && w.herrschaften.schaut == Some([3., 4.]) && w.steht == Some(w.zeit));
    let seit = w.steht;
    w.vorruecken(1.);
    w.anhalten(true);
    assert_eq!(w.steht, seit, "it goes on standing where it stood");
    w.vorruecken(-1.);
    assert_eq!(w.speichern(), vorher);
}
