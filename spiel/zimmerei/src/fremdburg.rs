//! The castles of the other lords. Nobody here builds like us: five plans, each with its own way to grow in four stages,
//! and dice for its size, its hand, its towers and its roofs. Whose it is one sees by the stone, the paint and the flag.
//! All of them share our plot, our gate and the way in from there, and the rules know their walls and houses, see `burgplan.rs` there.
use super::*;
use std::f32::consts::{PI, TAU};
use turm::{SAND, WERKSTEIN};

mod plaene;
mod teile;
use teile::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Burgplan {
    /// A mound with a tower on it, and a hall at its foot.
    Turmhuegel,
    /// Houses in a ring with their backs to the wall.
    Rundling,
    /// A stone house in the middle of its pond.
    Wasserburg,
    /// Steep and narrow on a rock.
    Hoehenburg,
    /// A manor with barn and stable behind a ditch.
    Gutshof,
}
impl Burgplan {
    pub const ALLE: [(&str, Self); 5] =
        [("turmhuegel", Self::Turmhuegel), ("rundling", Self::Rundling), ("wasserburg", Self::Wasserburg), ("hoehenburg", Self::Hoehenburg), ("gutshof", Self::Gutshof)];
    /// The line of the wall in the frame of the plot, from the post right of the gate round to the one left of it.
    /// From corner to corner stands one piece of the rules, and between the last and the first the gate: `burgplan.rs` there has the same
    /// numbers, and a test of theirs holds both together.
    pub fn umriss(self) -> Vec<[f32; 2]> {
        const TOR: f32 = 2.2;
        // Round, in fourteen pieces.
        let rund = |r: f32| {
            let von = (TOR / r).asin();
            (0..=14).map(|i| (von + (TAU - 2. * von) * i as f32 / 14.).sin_cos()).map(|(s, c)| [r * s, r * c]).collect()
        };
        // The right half of what is the same on both sides, with the corner in the middle of the back if there is one.
        let gespiegelt = |v: &[[f32; 2]]| v.iter().copied().chain(v.iter().rev().filter(|p| p[0] > 0.).map(|p| [-p[0], p[1]])).collect();
        match self {
            Self::Turmhuegel => rund(12.),
            Self::Rundling => rund(11.7),
            Self::Wasserburg => gespiegelt(&[[TOR, 8.1], [8.1, 8.1], [8.1, 2.7], [8.1, -2.7], [8.1, -8.1], [2.7, -8.1]]),
            Self::Hoehenburg => vec![
                [TOR, 11.3],
                [6.6, 10.4],
                [10.3, 6.1],
                [11.3, 0.6],
                [10.8, -2.8],
                [10.4, -5.4],
                [6.4, -10.1],
                [0.6, -11.7],
                [-5.6, -10.6],
                [-10., -6.2],
                [-10.8, -2.8],
                [-11.4, -0.4],
                [-10.6, 5.7],
                [-6.8, 10.3],
                [-TOR, 11.3],
            ],
            Self::Gutshof => gespiegelt(&[[TOR, 10.6], [5.7, 10.46], [9.23, 9.23], [10.46, 4.8], [10.6, 0.], [10.46, -4.8], [9.23, -9.23], [4.8, -10.46], [0., -10.6]]),
        }
    }
    /// The sides of it where rock keeps everybody out instead of a wall.
    pub fn fels(self) -> std::ops::Range<usize> {
        if self == Self::Hoehenburg { 4..10 } else { 0..0 }
    }
}
/// What kind of people they are, as far as walls can tell.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Default)]
pub enum Gemuet {
    #[default]
    Ruhig,
    /// Higher walls and towers, spears in the yard.
    Wehrhaft,
    /// More cloth on the walls, and tiles where others have shingles.
    Prunk,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Fremdburg {
    pub plan: Burgplan,
    pub gemuet: Gemuet,
    /// How far the wall is: 0 fence, 1 stakes, 2 stone, 3 stone with a walk.
    pub stufe: u8,
    pub saat: u64,
    /// The landscape around it, by its number in the rules: from there come stone and roof.
    pub strich: u8,
    /// The first cloth of their arms, see `heraldik`: doors and shutters are painted with it.
    pub tuch: u8,
    /// The layers with their flag and their long cloth, see `heraldik`.
    pub fahne: u8,
    pub behang: u8,
    /// The game puts up its wall and its gate piece by piece, see `Wehrbau`: here they are left out.
    pub ohne_ring: bool,
}
/// The quarries of the land, against ours.
impl Fremdburg {
    /// Stone and roof come from the same ground as those of the village.
    fn farben(&self) -> Farben {
        let mut los = Los(self.saat.wrapping_mul(0x9e37_79b9) ^ 0x51);
        los.zw(0., 1.);
        let hier = mundart::Mundart::von(self.strich).farben();
        // Whoever wants to be seen has tiles brought from far: oxblood or pale clay.
        let dach = match hier.dach.0 {
            Schindel if self.gemuet == Gemuet::Prunk => (Ziegel, [V(0.17, 0.034, 0.024), V(0.4, 0.17, 0.05)][los.zw(0., 1.999) as usize]),
            _ => hier.dach,
        };
        let putz = [haus::HONIG, KALK, haus::CREME, haus::ROSE, V(2.1, 1.7, 1.2)][los.zw(0., 4.999) as usize];
        // Paint on wood is duller than wool, and black wood would look burnt.
        let [r, g, b] = heraldik::rock(self.tuch);
        Farben { stein: hier.stein * los.zw(0.94, 1.06), laden: V(r, g, b) * 1.25 + V(0.05, 0.04, 0.03), putz, dach, giebel: hier.giebel }
    }
    pub fn baue(&self) -> Bau {
        let mut farben = self.farben();
        if self.stufe == 0 {
            // Whoever sits behind hurdles splits the shingles himself.
            farben.dach = (Schindel, GRAUHOLZ);
        }
        modell([26., 26.], Los(self.saat.wrapping_mul(7919) + 3), |w, bau| {
            w.farben = farben;
            let mut los = Los(self.saat.wrapping_mul(0x2545_f491) ^ 0xb1);
            los.zw(0., 1.);
            let b = Bauherr { von: *self, stufe: self.stufe.min(3), hand: if self.saat & 1 == 0 { -1. } else { 1. }, los };
            match self.plan {
                Burgplan::Turmhuegel => plaene::turmhuegel(w, bau, b),
                Burgplan::Rundling => plaene::rundling(w, bau, b),
                Burgplan::Wasserburg => plaene::wasserburg(w, bau, b),
                Burgplan::Hoehenburg => plaene::hoehenburg(w, bau, b),
                Burgplan::Gutshof => plaene::gutshof(w, bau, b),
            }
            bau.platz("tor", V(0., HOF, 12.264), 0.);
            bau.platz("hof", V(0., HOF, 5.14), 0.);
        })
    }
}
/// Whoever has it built: the stage, the side on which the main thing stands, and dice for sizes.
/// They are thrown here and not in `Werk`, near and far shape have to agree.
#[derive(Clone, Copy)]
struct Bauherr {
    von: Fremdburg,
    stufe: u8,
    hand: f32,
    los: Los,
}
impl Bauherr {
    fn zw(&mut self, a: f32, b: f32) -> f32 {
        self.los.zw(a, b)
    }
    /// Height of what defends them.
    fn hoch(&self) -> f32 {
        if self.von.gemuet == Gemuet::Wehrhaft { 1.14 } else { 1. }
    }
    fn rand(&self) -> Umriss {
        Umriss::neu(&self.von.plan.umriss())
    }
    /// The wall along it with the gate at `z`, unless the game puts them up. `hoch`: how high it is in stone.
    fn ring(&self, w: &mut Werk, bau: &mut Bau, rand: &Umriss, hoch: [f32; 2], z: f32) {
        if !self.von.ohne_ring {
            wehr(w, rand, self.stufe, if self.stufe < 2 { 0. } else { hoch[self.stufe as usize - 2] } * self.hoch());
            tor(w, bau, self, z);
        }
        self.torschmuck(w, z);
    }
    /// On the gate of the game hangs their cloth too, short enough to walk under.
    fn torschmuck(&self, w: &mut Werk, z: f32) {
        if self.von.ohne_ring && self.stufe > 1 && (self.von.gemuet == Gemuet::Prunk || self.stufe == 3) {
            self.behang(w, V(0., 4.6, z + 0.8), 0.8);
        }
    }
    /// The flag on a mast over `p`, the tip of the highest roof.
    fn fahne(&self, w: &mut Werk, p: V) {
        w.brett(0.932, turm::GOLD * 0.7, p, p + Y * 1.8, 0.085);
        fahne::banner_von(w, p + Y * 1.75, self.von.fahne);
    }
    /// Its long cloth on a wall, `p` before the wall and z away from it.
    fn behang(&self, w: &mut Werk, p: V, lang: f32) {
        fahne::langbanner_von(w, p, 0.8, lang, self.von.behang);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn alle() -> impl Iterator<Item = Fremdburg> {
        Burgplan::ALLE.into_iter().flat_map(|(_, plan)| {
            (0..4).flat_map(move |stufe| {
                [Gemuet::Ruhig, Gemuet::Wehrhaft, Gemuet::Prunk].into_iter().enumerate().map(move |(i, gemuet)| Fremdburg {
                    plan,
                    gemuet,
                    stufe,
                    saat: 11 * i as u64 + stufe as u64,
                    strich: (i as u8 * 3 + stufe) % 10,
                    tuch: i as u8,
                    fahne: 0,
                    behang: 1,
                    ohne_ring: i == 1 && stufe > 0,
                })
            })
        })
    }
    /// On its plot, whole, each face lit from its own side, and cheap enough for a small computer.
    #[test]
    fn fremde_burgen_sind_heil() {
        std::thread::scope(|s| {
            for b in alle() {
                s.spawn(move || {
                    let bau = b.baue();
                    for (netze, grenze) in [(&bau.nah, 100_000), (&bau.fern, 13_000)] {
                        for n in netze {
                            assert!(n.ort.iter().flatten().chain(n.normale.iter().flatten()).chain(n.uv.iter().flatten()).all(|x| x.is_finite()), "{b:?} {:?}", n.stoff);
                            for p in &n.ort {
                                assert!(p[0].abs() <= 14.12 && p[2].abs() <= 15.1 && p[1] >= -2.05, "{b:?} {:?} {p:?}", n.stoff);
                            }
                            for d in n.index.as_chunks::<3>().0 {
                                let [p, q, r] = d.map(|i| V(n.ort[i as usize][0], n.ort[i as usize][1], n.ort[i as usize][2]));
                                let (k, m) = ((q - p).kreuz(r - p), n.normale[d[0] as usize]);
                                assert!(k.lang() < 2e-3 || k.punkt(V(m[0], m[1], m[2])) > 0., "{b:?} {:?} {p:?} {q:?} {r:?}", n.stoff);
                                let f = n.folge[d[0] as usize];
                                assert!(f > 0. && f <= 1. && (f >= 0.72 || !matches!(n.stoff, Ziegel | Schindel | Stroh)), "{b:?} {:?} {f}", n.stoff);
                            }
                        }
                        let ecken = netze.iter().map(|n| n.index.len() / 3).sum::<usize>();
                        assert!(ecken <= grenze, "{b:?}: {ecken} Dreiecke");
                    }
                });
            }
        });
    }
    /// From the gate to the middle of the yard nothing stands in the way.
    #[test]
    fn der_weg_vom_tor_ist_frei() {
        for b in alle() {
            for n in &b.baue().nah {
                for p in n.ort.iter().filter(|p| p[0].abs() < 1. && (4.6..13.5).contains(&p[2])) {
                    assert!(p[1] < 0.3 || p[1] > 2.2, "{b:?} {:?} {p:?}", n.stoff);
                }
            }
        }
    }
}
