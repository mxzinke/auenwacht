//! How people build elsewhere: what the ground gives them decides about roof and wall, and habit about the rest.
//! One way for each landscape of the rules. The plans of the houses are ours, only what they are made of is not.
use super::*;
use haus::{BRETT, CREME, HIMMEL, HONIG, ROSE, ROST, TANNE, WACHS};
use reet::REET;

pub struct Mundart {
    /// What to choose from. Whatever is common stands there twice.
    daecher: &'static [(Stoff, V)],
    waende: &'static [(Stoff, V)],
    laeden: &'static [V],
    /// Steeper or flatter than with us.
    steil: f32,
    /// Stone below and timber above, or everything on one floor. `None`: as the plan says.
    pub zwei: Option<bool>,
    pub balkon: Option<bool>,
    /// No turrets and no gables across: too poor for them, or too much wind.
    pub schlicht: bool,
    /// The tone of their quarry.
    stein: V,
    /// Boards in the gable, from new wood to grey.
    giebel: V,
}
const WEISS: V = V(1.6, 1.45, 1.2);
const LEHM: V = V(2.2, 1.55, 0.85);
/// In the order of the rules: Auwald, Heide, Moor, Nadelwald, Huegel, Flussaue, Hochalm, Eichenhain, Karst, Rodung.
const MUNDARTEN: [Mundart; 10] = [
    // Reed from the backwaters over clay and willow.
    Mundart {
        daecher: &[(Stroh, REET), (Stroh, V(0.7, 0.42, 0.17)), (Schindel, GRAUHOLZ)],
        waende: &[(Putz, LEHM), (Brett, BRETT), (Putz, V(2.35, 1.8, 1.05))],
        laeden: &[V(0.24, 0.4, 0.16), V(0.36, 0.42, 0.2)],
        steil: 1.,
        zwei: Some(false),
        balkon: None,
        schlicht: true,
        stein: V(0.76, 0.86, 0.76),
        giebel: V(1.05, 0.66, 0.34),
    },
    // Heather thatch, and brick between the timbers, for there is no stone.
    Mundart {
        daecher: &[(Stroh, V(0.66, 0.4, 0.2)), (Stroh, REET), (Ziegel, V(0.24, 0.06, 0.035))],
        waende: &[(Putz, V(1.3, 0.5, 0.29)), (Putz, V(1.1, 0.42, 0.25))],
        laeden: &[WEISS, TANNE],
        steil: 1.14,
        zwei: Some(false),
        balkon: Some(false),
        schlicht: true,
        stein: V(0.98, 0.62, 0.52),
        giebel: V(0.9, 0.5, 0.27),
    },
    // Dark, low, tarred against the wet.
    Mundart {
        daecher: &[(Schindel, V(0.2, 0.12, 0.07)), (Stroh, V(0.46, 0.29, 0.14))],
        waende: &[(Brett, V(0.42, 0.24, 0.12)), (Brett, V(0.56, 0.34, 0.19))],
        laeden: &[V(0.55, 0.14, 0.07), V(0.36, 0.42, 0.44)],
        steil: 0.92,
        zwei: Some(false),
        balkon: Some(false),
        schlicht: true,
        stein: V(0.46, 0.52, 0.64),
        giebel: V(0.46, 0.27, 0.14),
    },
    // Wood is what they have: boards, shingles, steep for the snow.
    Mundart {
        daecher: &[(Schindel, V(0.4, 0.19, 0.095)), (Schindel, V(0.32, 0.25, 0.19))],
        waende: &[(Brett, V(0.7, 0.36, 0.16)), (Brett, BRETT), (Putz, KALK)],
        laeden: &[ROST, WACHS],
        steil: 1.18,
        zwei: None,
        balkon: Some(true),
        schlicht: true,
        stein: V(0.66, 0.76, 0.94),
        giebel: V(1.1, 0.5, 0.19),
    },
    // Clay for tiles, sun for the plaster.
    Mundart {
        daecher: &[(Ziegel, V(0.42, 0.17, 0.055)), (Ziegel, V(0.36, 0.13, 0.05))],
        waende: &[(Putz, HONIG), (Putz, V(2.6, 1.6, 0.8)), (Putz, CREME)],
        laeden: &[V(0.42, 0.5, 0.2), ROST],
        steil: 0.88,
        zwei: None,
        balkon: None,
        schlicht: false,
        stein: V(1.12, 0.92, 0.6),
        giebel: V(1.5, 0.78, 0.3),
    },
    // Fishermen: pale boards, whitewash, blue.
    Mundart {
        daecher: &[(Stroh, REET), (Ziegel, V(0.28, 0.075, 0.04)), (Stroh, V(0.9, 0.55, 0.23))],
        waende: &[(Putz, HIMMEL), (Brett, V(1.1, 0.84, 0.58)), (Putz, KALK)],
        laeden: &[BLAU, WEISS],
        steil: 1.04,
        zwei: Some(false),
        balkon: None,
        schlicht: true,
        stein: V(1.06, 1.04, 0.98),
        giebel: V(1.15, 0.92, 0.66),
    },
    // Wide flat roofs that keep the snow for warmth, stone below, balconies in front.
    Mundart {
        daecher: &[(Schindel, V(0.46, 0.4, 0.33)), (Schindel, V(0.38, 0.32, 0.26))],
        waende: &[(Brett, V(0.6, 0.31, 0.14)), (Brett, V(0.78, 0.42, 0.19))],
        laeden: &[ROST, TANNE],
        steil: 0.66,
        zwei: Some(true),
        balkon: Some(true),
        schlicht: true,
        stein: V(0.92, 1.02, 1.18),
        giebel: V(0.72, 0.48, 0.3),
    },
    // Old, rich and mossy.
    Mundart {
        daecher: &[(Ziegel, V(0.2, 0.05, 0.034)), (Ziegel, V(0.17, 0.125, 0.05))],
        waende: &[(Putz, CREME), (Putz, KALK), (Putz, ROSE)],
        laeden: &[TANNE, V(0.42, 0.06, 0.035)],
        steil: 1.1,
        zwei: None,
        balkon: None,
        schlicht: false,
        stein: V(0.84, 0.88, 0.7),
        giebel: V(0.8, 0.4, 0.17),
    },
    // Stone everywhere, slate on top.
    Mundart {
        daecher: &[(Schindel, V(0.15, 0.19, 0.26)), (Schindel, V(0.23, 0.25, 0.28))],
        waende: &[(Bruchstein, V(1., 0.82, 0.62)), (Putz, V(2.2, 2.05, 1.75))],
        laeden: &[V(0.3, 0.37, 0.44), ROST],
        steil: 1.02,
        zwei: Some(true),
        balkon: Some(false),
        schlicht: false,
        stein: V(1.16, 1.24, 1.36),
        giebel: V(0.78, 0.68, 0.56),
    },
    // Fresh wood from their own clearing.
    Mundart {
        daecher: &[(Schindel, V(0.62, 0.3, 0.14)), (Schindel, GRAUHOLZ), (Stroh, V(0.95, 0.56, 0.21))],
        waende: &[(Brett, V(1.08, 0.6, 0.27)), (Putz, LEHM)],
        laeden: &[WACHS, V(0.24, 0.42, 0.24)],
        steil: 1.06,
        zwei: Some(false),
        balkon: None,
        schlicht: true,
        stein: V(0.92, 0.8, 0.66),
        giebel: V(1.7, 0.95, 0.4),
    },
];
impl Mundart {
    /// `strich`: number of the landscape.
    pub fn von(strich: u8) -> &'static Self {
        &MUNDARTEN[strich as usize % 10]
    }
    /// Roof, wall and shutters of one house. The numbers run past each other, so that two neighbours rarely have the same.
    pub fn wahl(&self, wurf: u64) -> ((Stoff, V), (Stoff, V), V) {
        let i = wurf as usize;
        (self.daecher[i % self.daecher.len()], self.waende[(i / 2 + i) % self.waende.len()], self.laeden[(i / 3) % self.laeden.len()])
    }
    /// The roof of whoever has no use for thatch: towers, walls, workshops and the lord. One for the whole village.
    pub fn hart(&self) -> (Stoff, V) {
        self.daecher.iter().find(|d| d.0 != Stroh).copied().unwrap_or((Schindel, GRAUHOLZ))
    }
    /// What their masons, painters and tilers have at hand.
    pub fn farben(&self) -> Farben {
        let putz = self.waende.iter().find(|w| w.0 == Putz).map_or(KALK, |w| w.1);
        Farben { stein: self.stein, laden: self.laeden[0], putz, dach: self.hart(), giebel: self.giebel }
    }
    pub fn steil(&self, k: f32) -> f32 {
        (k * self.steil).clamp(0.62, 1.42)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Everything a village needs, in every landscape: whole, and roofs only where roofs may be.
    #[test]
    fn haeuser_der_nachbarn_sind_heil() {
        std::thread::scope(|s| {
            for strich in 0..10 {
                s.spawn(move || {
                    for art in [Wohnhaus, Bauernhof, Handwerkerhaus, Forsthuette, Uferhaus, Berghuette, Taverne] {
                        for saat in 0..if art == Wohnhaus { 8 } else { 2 } {
                            let bau = baue_dort(art, saat, strich);
                            for n in bau.nah.iter().chain(&bau.fern) {
                                assert!(n.ort.iter().flatten().chain(n.normale.iter().flatten()).all(|x| x.is_finite()), "{art:?} {saat} {strich} {:?}", n.stoff);
                                assert!(!matches!(n.stoff, Ziegel | Schindel | Stroh) || n.folge.iter().all(|f| *f >= 0.72), "{art:?} {saat} {strich}");
                            }
                            // Door and steps are where the rules look for them.
                            let hier = baue(art, saat);
                            assert_eq!(bau.mass, hier.mass);
                            assert!((bau.tuer[0] - hier.tuer[0]).abs() < 4. && bau.treppe.is_some() == hier.treppe.is_some(), "{art:?} {saat} {strich}");
                        }
                    }
                });
            }
        });
    }
    /// No two landscapes look alike.
    #[test]
    fn jeder_landstrich_hat_eigene_haeuser() {
        let bild = |s: u8| (0..8u64).map(|i| Mundart::von(s).wahl(i)).map(|(d, w, l)| format!("{:?}{:?}{l:?}", d, w)).collect::<Vec<_>>();
        for a in 0..10 {
            let v = bild(a);
            assert!(v.iter().collect::<std::collections::HashSet<_>>().len() >= 4, "{a}");
            assert!((0..a).all(|b| bild(b) != v), "{a}");
        }
    }
}
