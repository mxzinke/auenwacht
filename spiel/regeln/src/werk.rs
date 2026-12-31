//! Local coordinates in the same frame as the carpenter's models.
use crate::land::LANG;
use crate::leute::{Korb, Tun, Wirkung};
use crate::welt::Stelle;
use crate::{Art, Art::*, Bau, Haltung, Mensch, Ort, Ware, Ware::*, Welt, abstand};
use std::collections::VecDeque;

impl Art {
    /// Feet and point of contact, in metres.
    pub fn werkplatz(self) -> Option<(Ort, Ort)> {
        Some(match self {
            Holzfaeller => ([0.3, 0.6], [0.3, -0.455]),
            Saege => ([SCHNITT[0], 0.2], [SCHNITT[0], BOCK[1]]),
            Schmiede => ([0.2, 0.2], [0.2, -1.]),
            Backstube => ([-1.15, 2.36], [-1.15, 3.08]),
            Salzerei => ([-0.35, 0.55], [-0.35, 1.085]),
            Braukeller => ([-0.25, 0.52], [-0.25, 1.27]),
            Weide => ([0., 0.68], [0., 0.]),
            Steinbruch => ([-1.95, 0.7], [-2.9, 0.7]),
            _ => return None,
        })
    }
    /// Round the furniture from the street to the place of work, and from there to where the goods are put down.
    pub fn gang(self) -> (&'static [Ort], &'static [Ort]) {
        match self {
            Schmiede => (&[[-0.85, 1.9], [-0.85, 0.45]], &[[-0.85, 0.45], [-0.85, 1.9]]),
            Braukeller => (&[[0.72, 1.8], [0.72, 0.4]], &[[0.2, 0.35]]),
            Salzerei => (&[[0.75, 1.5], [0.6, 0.5]], &[[0.4, 0.2]]),
            // Round the heap and before the end of the rails.
            Stollen => (&[], &[[0.95, 3.15]]),
            // Round the sawn lengths beside the block.
            Holzfaeller => (&[], &[[-0.76, 0.36]]),
            _ => (&[], &[]),
        }
    }
}
/// Anvil and trough of the smith, who stands between them and the fire and only turns round.
pub const AMBOSS: Ort = [0.2, 1.2];
pub const TROG: Ort = [1.15, 0.2];
/// From where the brewer fills and lifts his two casks and where they stand; and the same for the empty ones.
pub const FASSPLATZ: (Ort, Ort) = ([-0.25, 0.52], [-0.83, 1.03]);
pub const LEERFASS: (Ort, Ort) = ([-1.3, 0.28], [-1.95, 0.28]);
/// Where the salter turns to the open tub, and where the small casks stand beside it that he fills out of it.
pub const LAKE: (Ort, Ort) = ([-0.42, 0.4], [-1.28, 0.4]);
pub const FAESSCHEN: Ort = [-0.93, -0.18];
/// So long it takes until the basket or the sack stands on the table.
pub const AUF_DEN_TISCH: f32 = 0.45;
/// The miller at the end of the slide, and the sack under it.
pub const SACKPLATZ: (Ort, Ort) = ([2.93, 2.29], [3.29, 1.66]);
/// Before the door of the tavern, where it gets swept.
pub const SCHWELLE: (Ort, Ort) = ([0.9, 7.9], [-0.6, 7.3]);
/// Kneeling before the seed beds of the forester.
pub const BAUMSCHULE: (Ort, Ort) = ([1.04, 2.06], [1.04, 1.4]);
/// The two who break stone, and the two at the heap before the gallery, each with the place they strike.
pub const BRUCHPLATZ: [(Ort, Ort); 2] = [([-1.95, 0.7], [-2.9, 0.7]), ([-1.95, 2.2], [-2.9, 2.2])];
/// Before the wheel of the crane, and its hub.
pub const HASPEL: (Ort, Ort) = ([1.56, 0.89], [1.56, 0.42]);
/// Four stones lie side by side. The next go on top, and that is what the crane is for.
pub const UNTERSTE: u16 = 4;
/// Two turns of the wheel, then the brake while the load settles; and with the ways to the wheel and back.
pub const HUBZEIT: f32 = 5.6;
const SENKEN: f32 = 1.2;
const UMWEG: f32 = 9.;
/// Where the mine car stands on its rails, and how far behind its middle whoever pushes it walks: zimmerei::stollen::SCHUB and the arms of the clip `schieben`.
pub const LORE: f32 = 1.946;
pub const LORENWEG: f32 = 1.105;
/// So deep in the mountain nobody sees them any more, and still nobody passes them behind it; and beside the rails the way of whoever pushes none.
const TIEF: f32 = -3.9;
const NEBENWEG: f32 = 1.05;
/// Before the wheel over the shaft, and its hub. And from where the basket is taken off the rope.
pub const SCHACHT: (Ort, Ort) = ([2.85, 1.74], [2.85, 1.27]);
pub const SCHACHTKORB: (Ort, Ort) = ([1.95, 1.2], [2.67, 0.6]);
pub const HALDE: [(Ort, Ort); 2] = [([1.6, 2.3], [1.6, 3.25]), ([2.65, 2.3], [2.65, 3.25])];
/// The basket stands beside whoever breaks its ore on the heap, not under the pick.
pub fn neben_der_halde([x, z]: Ort) -> Ort {
    [x + 0.46, z + 0.2]
}
/// From the middle of a hole to whoever digs it.
const GRABWEIT: f32 = 0.75;
/// The middle of the trunk on the two trestles of the saw, and of the boards that lie there afterwards.
pub const BOCK: Ort = [0.22, -0.48];
/// The sawyer goes sideways along it with the cut: from here to there, and at last the saw is drawn back out of the kerf.
pub const SCHNITT: [f32; 2] = [-1.04, -0.2];
pub const ZURUECK: f32 = 3.6;
/// Top of the trestle in the saw pit's yard.
pub const BOCKHOCH: f32 = 0.79;
/// So long a trunk takes from the shoulder down onto it.
pub const AUF_DEN_BOCK: f32 = 0.8;
/// Between table and oven, before the sacks of flour beside it.
pub const MEHLPLATZ: Ort = [-1.62, 2.16];
/// Round the corner of the baker's table, before the loaves on it and where to look there, and from the oven to the baskets.
pub const BACKGANG: [Ort; 4] = [[0., 2.4], [1.1, 3.07], [-0.6, 3.07], [1.407, 1.945]];
/// Behind the two anglers, and where the empty baskets are stacked.
pub const FANGKORB: Ort = [0.169, 2.76];
pub const LEERGUT: Ort = [-0.93, 2.2];
/// The bench of a stage: its middle, and half of it. Built there in zimmerei/fischerei.rs.
pub const FISCHBANK: [Ort; 2] = [[0.88, 1.78], [0.42, 0.44]];
/// Middle, head and foot of the steps at the end of the stage. Drawn in zimmerei/fischerei.rs.
pub(crate) const STIEGE: [f32; 3] = [0.05, 3.4, 4.3];
/// The way out to the farther angler: past the bench and round the basket behind him.
const STEGWEG: [Ort; 3] = [[-0.1, 1.05], [-0.1, 2.3], [0.75, 2.75]];
/// So far before the feet the hands set down a basket.
const VOR: f32 = 0.48;
/// Fish that fill a basket.
pub const KORBVOLL: u8 = 3;

/// How far along the cut the sawyer stands, 0 to 1, and how fast he goes along it, in metres a second. Below zero on his way back.
pub fn saegt(m: &Mensch) -> Option<(f32, f32)> {
    let Some(&Tun::Tu(Haltung::Saegen, dauer, Wirkung::Rezept(_))) = m.plan().front().filter(|_| m.haltung == Haltung::Saegen) else { return None };
    let (hin, weit) = ((dauer - ZURUECK).max(1.), SCHNITT[1] - SCHNITT[0]);
    Some(if m.seit < hin { (m.seit / hin, weit / hin) } else { ((1. - (m.seit - hin) / ZURUECK).max(0.), -weit / ZURUECK) })
}

impl Bau {
    /// A place in the frame of the house, the way back from `welt`.
    pub fn lokal(&self, p: Ort) -> Ort {
        let (s, c) = self.dreh.sin_cos();
        let d = [p[0] - self.ort[0], p[1] - self.ort[1]];
        [d[0] * c - d[1] * s, d[0] * s + d[1] * c]
    }
    pub fn werk(&self) -> Option<(Ort, Ort)> {
        self.art.werkplatz().map(|(o, z)| (self.welt(o), self.welt(z)))
    }
    /// In front of the oven's mouth, a peel's length away.
    pub fn backofen(&self) -> Option<(Ort, Ort)> {
        (self.art == Backstube).then(|| (self.welt([0., 2.9]), self.welt([0., 1.2])))
    }
    /// Where what is worked up here is put down, before the feet.
    pub fn eingabe(&self, w: Ware) -> Option<(Ort, Ort)> {
        let (q, z) = match (self.art, w) {
            (Backstube, Mehl) => ([-2.5, 1.45], [-1.72, 1.45]),
            (Schmiede, Eisen) => ([1.55, 2.5], [1.55, 1.78]),
            // Between the heap and the trestle, the heap on the right.
            (Saege, Stamm) => ([0., -1.3], [-2., -1.3]),
            (Braukeller, Hopfen) => ([0.85, 2.45], [1.57, 2.45]),
            (Braukeller, Korn) => ([0.85, 1.55], [1.57, 1.55]),
            (Muehle, Korn) => ([-1.565, 3.71], [-1.565, 2.981]),
            (Salzerei, Fisch) => ([0.55, 1.25], [1.27, 1.25]),
            (Salzerei, Salz) => ([0.55, 0.3], [1.27, 0.3]),
            _ => return None,
        };
        Some((self.welt(q), self.welt(z)))
    }
    /// Where the finished piece is when the last grip is done, from where it is taken up, and how it is turned. Goods in a pile lie a little beside its middle.
    fn fertig_bei(&self, m: &Mensch) -> Option<(Ort, Ort, f32)> {
        const NEBEN: f32 = 0.24;
        let w = m.blick;
        match self.art {
            Braukeller => {
                let (o, z) = FASSPLATZ;
                Some((self.welt(o), self.welt(z), self.dreh + std::f32::consts::FRAC_PI_2))
            }
            Salzerei => Some((self.welt(LAKE.0), self.welt(FAESSCHEN), self.dreh + std::f32::consts::PI)),
            Muehle => {
                let (o, z) = SACKPLATZ;
                let (s, c) = self.dreh.sin_cos();
                let z = self.welt(z);
                Some((self.welt(o), [z[0] + NEBEN * c, z[1] - NEBEN * s], self.dreh))
            }
            Steinbruch | Stollen => {
                let (s, c) = w.sin_cos();
                Some((m.ort, [m.ort[0] + 0.55 * s + NEBEN * c, m.ort[1] + 0.55 * c - NEBEN * s], w))
            }
            _ => None,
        }
    }
    /// The grips of one piece of work after the worker has come to the place, the last with its result.
    /// What the ways between them cost is taken off the long one, so that a house makes as much as its recipe says.
    pub(crate) fn griffe(&self, dauer: f32, zaeh: f32, fertig: Wirkung) -> Vec<Tun> {
        let id = self.id;
        let tu = |h, t| Tun::Tu(h, t, Wirkung::Werkt(id));
        let schau = |o: Ort| Tun::Schau(self.welt(o));
        let geh = |o: Ort| Tun::Geh(self.welt(o));
        match self.art {
            Schmiede => {
                // Three heats: into the coals, onto the anvil, at last into the trough.
                let glut = Schmiede.werkplatz().unwrap().1;
                let schlaege = (dauer - 39.5) / 3. * zaeh;
                let mut p = vec![];
                for t in [9., 7., 6.] {
                    p.extend([schau(glut), tu(Haltung::Gluehen, t), schau(AMBOSS), tu(Haltung::Schmieden, schlaege)]);
                }
                // A blade is longer and stays in longer.
                p.extend([schau(TROG), Tun::Tu(Haltung::Abschrecken, if dauer > 120. { 5.3 } else { 5.2 }, fertig)]);
                p
            }
            Backstube => {
                // A sack of flour onto the table. Kneaded and shaped, off the table with the peel, into the oven, and when it smells right out again and into the baskets.
                let [ecke, vor, laibe, korb] = BACKGANG;
                let (o, z) = self.backofen().unwrap();
                let (tisch, teig) = self.werk().unwrap();
                vec![
                    geh(MEHLPLATZ),
                    Tun::Schau(self.eingabe(Mehl).unwrap().1),
                    tu(Haltung::Heben, 1.2),
                    Tun::Geh(tisch),
                    Tun::Schau(teig),
                    tu(Haltung::Ablegen, AUF_DEN_TISCH),
                    tu(Haltung::Kneten, (dauer - 32.) * zaeh),
                    geh(ecke),
                    geh(vor),
                    schau(laibe),
                    tu(Haltung::Aufnehmen, 4.2),
                    Tun::Geh(o),
                    Tun::Schau(z),
                    tu(Haltung::Einschiessen, 4.2),
                    tu(Haltung::Stehen, 6.),
                    tu(Haltung::Ausbacken, 4.2),
                    schau(korb),
                    Tun::Tu(Haltung::Abschieben, 4.2, fertig),
                ]
            }
            Braukeller => {
                // Beat the sheaf out over the tun, stir, and ladle it into the two casks.
                let (o, z) = Braukeller.werkplatz().unwrap();
                let (korn, sieht) = self.eingabe(Korn).unwrap();
                let hinten = Braukeller.gang().0[1];
                let (leer, stapel) = LEERFASS;
                let mut p = vec![];
                for _ in 0..2 {
                    p.extend([geh(leer), schau(stapel), tu(Haltung::Heben, 1.2), geh(o), schau(FASSPLATZ.1), tu(Haltung::Ablegen, 1.4)]);
                }
                p.extend([
                    geh(hinten),
                    Tun::Geh(korn),
                    Tun::Schau(sieht),
                    tu(Haltung::Heben, 1.2),
                    geh(hinten),
                    geh(o),
                    schau(z),
                    tu(Haltung::Einmaischen, 5.4),
                    tu(Haltung::Kneten, (dauer - 50.) * zaeh),
                    Tun::Tu(Haltung::Abfuellen, 15., fertig),
                ]);
                p
            }
            Muehle => {
                // In with the sheaf, grind, and out at the slide with the sack.
                let (korn, sieht) = self.eingabe(Korn).unwrap();
                let (o, z) = SACKPLATZ;
                vec![
                    Tun::Geh(korn),
                    Tun::Schau(sieht),
                    tu(Haltung::Heben, 1.2),
                    Tun::Geh(self.tuer()),
                    Tun::Schau(self.ort),
                    Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(id)),
                    tu(Haltung::Kneten, (dauer - 22.5) * zaeh),
                    geh(o),
                    schau(z),
                    Tun::Tu(Haltung::Abfuellen, 10., fertig),
                ]
            }
            Salzerei => {
                // A basket of fish onto the table, salted one by one and thrown into the tub, and out of the tub into the casks.
                let (o, z) = Salzerei.werkplatz().unwrap();
                let (fisch, sieht) = self.eingabe(Fisch).unwrap();
                vec![
                    Tun::Geh(fisch),
                    Tun::Schau(sieht),
                    tu(Haltung::Heben, 1.2),
                    geh(Salzerei.gang().0[1]),
                    geh(o),
                    schau(z),
                    tu(Haltung::Ablegen, AUF_DEN_TISCH),
                    tu(Haltung::Kneten, (dauer - 22.8) * zaeh),
                    geh(LAKE.0),
                    schau(LAKE.1),
                    Tun::Tu(Haltung::Abfuellen, 15., fertig),
                ]
            }
            Steinbruch => {
                let hub = if self.lager()[Stein] >= UNTERSTE { HUBZEIT + SENKEN + UMWEG } else { 0. };
                vec![Tun::Tu(Haltung::Brechen, (dauer - 6.) * zaeh - hub, fertig)]
            }
            Saege => {
                // The trunk comes from the heap behind the trestle, goes round it on the shoulder and is laid on it from the front. It is ripped lengthwise, from its left end.
                let (o, z) = self.werk().unwrap();
                let (heap, sieht) = self.eingabe(Stamm).unwrap();
                // Narrower than a field: once inside he goes straight, or he would look for a way right round the hut.
                let um = [[-1.3, 0.3], [-1.3, -1.3]].map(|q| self.welt(q));
                vec![
                    Tun::Geh(um[0]),
                    Tun::Gang(um[1]),
                    Tun::Gang(heap),
                    Tun::Schau(sieht),
                    tu(Haltung::Heben, 1.4),
                    Tun::Gang(um[1]),
                    Tun::Gang(um[0]),
                    Tun::Gang(self.welt([BOCK[0], 0.2])),
                    schau([-2., 0.2]),
                    tu(Haltung::Ablegen, AUF_DEN_BOCK),
                    Tun::Gang(o),
                    Tun::Schau(z),
                    Tun::Tu(Haltung::Saegen, (dauer - 10.7) * zaeh, fertig),
                ]
            }
            _ => vec![Tun::Tu(Haltung::Kneten, dauer * zaeh, fertig)],
        }
    }
    /// One basket of ore. The first pushes the empty car into the mountain and brings it out full, the second goes in beside it and turns
    /// his basket up the shaft. `ort`: where he comes from. What the ways cost is taken off the digging.
    pub(crate) fn schicht(&self, ort: Ort, zweiter: bool, dauer: f32, zaeh: f32, fertig: Wirkung) -> Vec<Tun> {
        let id = self.id;
        let tu = |h, t| Tun::Tu(h, t, Wirkung::Werkt(id));
        let schau = |o: Ort| Tun::Schau(self.welt(o));
        let geh = |o: Ort| Tun::Geh(self.welt(o));
        let gang = |o: Ort| Tun::Gang(self.welt(o));
        let rein = Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(id));
        let (platz, sieht) = HALDE[zweiter as usize];
        let mut p = if zweiter {
            let [x, z] = self.lokal(ort);
            let am_haufen = x.abs() < 3.5 && z < 2.7;
            let (vor, ecke) = ([NEBENWEG, 0.95], [1.9, 1.74]);
            vec![
                geh(if am_haufen { ecke } else { [0.85, 3.3] }),
                gang(vor),
                gang([NEBENWEG, TIEF]),
                rein,
                tu(Haltung::Graben, (dauer * 0.55 - 16.) * zaeh),
                gang(vor),
                gang(ecke),
                gang(SCHACHT.0),
                schau(SCHACHT.1),
                tu(Haltung::Haspeln, HUBZEIT),
                gang(ecke),
                gang(SCHACHTKORB.0),
                schau(SCHACHTKORB.1),
                tu(Haltung::Heben, 1.2),
                gang(ecke),
            ]
        } else {
            let (seite, lore) = ([0.92, LORE], [0., LORE]);
            vec![
                geh([0., LORE + LORENWEG]),
                schau([0., 0.]),
                gang([0., TIEF]),
                rein,
                tu(Haltung::Graben, (dauer * 0.55 - 10.) * zaeh),
                gang([0., LORE - LORENWEG]),
                gang([0.9, 0.95]),
                gang(seite),
                schau(lore),
                tu(Haltung::Heben, 1.2),
            ]
        };
        p.extend([geh(platz), schau(neben_der_halde(platz)), tu(Haltung::Ablegen, 1.2), schau(sieht), Tun::Tu(Haltung::Brechen, (dauer * 0.45 - 5.) * zaeh, fertig)]);
        p
    }
    /// The way out for whoever is called away in the middle of the mountain: from where, to the mouth, and on between car and heap.
    pub(crate) fn aus_dem_berg(&self, m: &Mensch, allein: bool) -> Option<[Ort; 4]> {
        let [x, z] = self.lokal(m.ort);
        let drin = m.drin == Some(self.id);
        if self.art != Stollen || !self.fertig() || !drin && (x.abs() > 1.3 || !(TIEF - 0.05..0.3).contains(&z)) {
            return None;
        }
        // Older games have both of them before the mouth.
        let (von, x) = if z > 0.3 { (TIEF, if allein { 0. } else { NEBENWEG }) } else { (z, x) };
        let vor = LORE - LORENWEG;
        Some([[x, von], [x, vor], [0.95, vor], [0.95, 4.2]].map(|o| self.welt(o)))
    }
    /// He has the mine car before him: 1 out of the mountain, -1 into it.
    pub fn schiebt(&self, m: &Mensch) -> Option<f32> {
        let Some(&Tun::Gang(ziel)) = m.plan().front().filter(|_| self.art == Stollen) else { return None };
        let ([x, z], [nach, tief]) = (self.lokal(m.ort), self.lokal(ziel));
        (x.abs().max(nach.abs()) < 0.1 && (TIEF - 0.1..LORE + LORENWEG + 0.1).contains(&z)).then(|| (tief - z).signum())
    }
    /// From one place on a stage to another nobody walks through the bench.
    pub(crate) fn um_die_bank(&self, von: Ort, nach: Ort) -> Vec<Ort> {
        let (s, c) = self.dreh.sin_cos();
        let hinter = |p: Ort| {
            let d = [p[0] - self.ort[0], p[1] - self.ort[1]];
            match [d[0] * c - d[1] * s, d[0] * s + d[1] * c] {
                [_, z] if z < 1.5 => 0,
                [_, z] if z < 2.3 => 1,
                [x, _] if x > 0.4 => 3,
                _ => 2,
            }
        };
        let (a, b) = (hinter(von), hinter(nach));
        let mut v: Vec<Ort> = STEGWEG[a.min(b)..a.max(b)].iter().map(|&p| self.welt(p)).collect();
        if a > b {
            v.reverse();
        }
        v
    }
    /// Where to put down the goods and where to collect them again.
    pub fn ausgabe(&self, w: Ware) -> Option<(Ort, Ort)> {
        let (q, z) = match (self.art, w) {
            (Fischer, Fisch) => ([0.86, 1.06], [0.86, 1.78]),
            (Weide, Wolle) => ([-3.74, -1.06], [-3.74, -1.778]),
            (Acker, Korn) => ([0., 6.35], [0., 7.07]),
            (Saege, Bretter) => ([1.09, 1.3], [1.09, -0.7]),
            (Holzfaeller, Brennholz) => ([-0.86, -0.51], [-0.86, -1.23]),
            (Schmiede, Werkzeug | Waffen) => ([-1.34, 2.68], [-1.34, 1.942]),
            (Backstube, Brot) => ([1.53, 3.32], [1.53, 2.4]),
            (Muehle, Mehl) => ([1.565, 3.71], [1.565, 2.981]),
            (Salzerei, Salzfisch) => ([0.6, -0.75], [0.6, -1.47]),
            (Braukeller, Bier) => ([0.85, 0.35], [1.57, 0.35]),
            // Under the hook of the crane.
            (Steinbruch, Stein) => ([-1.55, -0.91], [-2.29, -0.91]),
            (Stollen, Eisen | Kohle) => ([-2.32, 2.85], [-2.32, 2.122]),
            _ => return None,
        };
        Some((self.welt(q), self.welt(z)))
    }
}
impl Welt {
    pub(crate) fn fischbaenke(&self) -> Vec<(Ort, f32)> {
        self.bauten.iter().filter(|b| b.art == Fischer && b.fertig()).map(|b| (b.welt(FISCHBANK[0]), b.dreh)).collect()
    }
    /// Where nobody lingers on a stage: beside the bench, where the others have to pass, and half over its edge.
    pub(crate) fn am_steg_im_weg(&self, o: Ort) -> bool {
        let [mitte, halb] = FISCHBANK;
        self.bauten.iter().any(|b| {
            b.art == Fischer && {
                let (s, c) = b.dreh.sin_cos();
                let d = [o[0] - b.ort[0], o[1] - b.ort[1]];
                let (x, z) = (d[0] * c - d[1] * s, d[0] * s + d[1] * c);
                x.abs() < 1.9 && z.abs() < 4. && ((z - mitte[1]).abs() < halb[1] + 0.4 || x.abs() > 1.3)
            }
        })
    }
    /// Every door and every place where somebody has to stand for his work.
    pub(crate) fn arbeitsorte(&self) -> Vec<Ort> {
        let mut v: Vec<Ort> = self.feier.iter().flat_map(|f| &f.dinge).filter(|a| a.was == crate::fest::Festding::Bude).map(|a| a.innen()).collect();
        for b in self.bauten.iter().filter(|b| !b.art.wehr()) {
            v.push(if matches!(b.art, Acker | Weide) { b.ort } else { b.tuer() });
            v.extend(b.werk().map(|w| w.0));
            v.extend(Ware::ALLE.iter().flat_map(|&w| [b.eingabe(w), b.ausgabe(w)]).flatten().map(|x| x.0));
        }
        v
    }
    pub(crate) fn ertrag(&mut self, m: &mut Mensch, id: u32, w: Ware, n: u16) {
        let b = self.bau(id).unwrap();
        let (o, z) = b.ausgabe(w).unwrap_or((b.tuer(), b.ort));
        let hand = w.last().min(n);
        let z_bock = b.welt(BOCK);
        let b = b.clone();
        self.mache(w, n);
        m.aufnehmen(w, hand);
        if b.art == Backstube {
            // Off the peel they slid into the baskets.
            self.bau_mut(id).unwrap().einlagern(w, n);
            m.hergeben();
            // And the peel back to its post.
            m.einplanen([Tun::Geh(b.welt(BACKGANG[1])), Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Werkt(id))]);
            return;
        }
        let mut p = VecDeque::new();
        // Between trestle and block there is less room than a field: straight through instead of looking for a way.
        let schritt = if b.art == Holzfaeller { Tun::Gang } else { Tun::Geh };
        let ablegen = |n, p: &mut VecDeque<Tun>| {
            p.extend(b.art.gang().1.iter().map(|&q| schritt(b.welt(q))));
            p.push_back(Tun::Geh(o));
            p.push_back(Tun::Schau(z));
            p.push_back(Tun::Tu(Haltung::Ablegen, 1.4, Wirkung::Gib(Stelle::Bau(id), w, n)));
        };
        if b.art == Saege {
            // The boards lie on the trestle where the trunk was: turn along them and take them on the shoulder.
            let quer = b.dreh - std::f32::consts::FRAC_PI_2;
            self.lege_hin(z_bock, w, n);
            let d = self.dinge.last_mut().unwrap();
            (d.ort, d.dreh, d.hoch) = (z_bock, quer, BOCKHOCH);
            let id = d.id;
            m.hergeben();
            for k in [hand, n - hand] {
                if k > 0 {
                    self.hole(&mut p, Stelle::Ding(id), z_bock, w, k);
                    ablegen(k, &mut p);
                }
            }
            // All of it before the trestle, a step or two apart.
            for t in &mut p {
                if let Tun::Geh(o) = *t {
                    *t = Tun::Gang(o);
                }
            }
            self.reserviere(m, &mut p);
            self.merke(&p, 1);
            m.einplanen(p);
            return;
        }
        if let Some((von, z, dreh)) = b.fertig_bei(m) {
            // It lies or stands where it was made, and is taken up there.
            self.lege_hin(z, w, n);
            let d = self.dinge.last_mut().unwrap();
            d.dreh = dreh;
            let id = d.id;
            m.hergeben();
            let mut rest = n;
            while rest > 0 {
                let k = hand.min(rest);
                rest -= k;
                if rest + k < n {
                    p.extend(b.art.gang().1.iter().rev().map(|&q| Tun::Geh(b.welt(q))));
                }
                p.extend([Tun::Geh(von), Tun::Schau(z)]);
                self.hole(&mut p, Stelle::Ding(id), von, w, k);
                ablegen(k, &mut p);
            }
            if b.art == Steinbruch && b.lager()[w] >= UNTERSTE && self.frei_fuer(m.id, b.welt(HASPEL.0)) {
                let (o, z) = HASPEL;
                p.extend([
                    Tun::Geh(b.welt(o)),
                    Tun::Schau(b.welt(z)),
                    Tun::Tu(Haltung::Haspeln, HUBZEIT, Wirkung::Werkt(b.id)),
                    Tun::Tu(Haltung::Stehen, SENKEN, Wirkung::Werkt(b.id)),
                ]);
            }
            self.reserviere(m, &mut p);
            self.merke(&p, 1);
            m.einplanen(p);
            return;
        }
        ablegen(hand, &mut p);
        if n > hand {
            // The rest waits at the workplace for the second trip.
            self.lege_hin(m.ort, w, n - hand);
            let d = self.dinge.last().unwrap();
            if b.art == Holzfaeller {
                p.extend(b.art.gang().1.iter().map(|&q| Tun::Gang(b.welt(q))));
            }
            self.hole(&mut p, Stelle::Ding(d.id), d.ort, w, n - hand);
            ablegen(n - hand, &mut p);
        }
        self.reserviere(m, &mut p);
        self.merke(&p, 1);
        m.einplanen(p);
    }

    /// Turns round and puts the fish into the basket. Nobody carries an empty basket for a single one.
    pub(crate) fn in_den_korb(&mut self, m: &mut Mensch, id: u32) {
        let z = self.bau(id).unwrap().welt(FANGKORB);
        m.einplanen([Tun::Schau(z), Tun::Tu(Haltung::Ablegen, 1.2, Wirkung::Korb(id, Korb::Fisch))]);
    }
    pub(crate) fn korb(&mut self, m: &mut Mensch, id: u32, was: Korb) {
        let Some(b) = self.bau_mut(id) else { return };
        match was {
            Korb::Holen => {}
            Korb::Leer => b.korb = b.korb.max(1),
            Korb::Fisch => {
                b.korb = b.korb.max(1) + 1;
                if b.korb <= KORBVOLL {
                    return;
                }
                b.korb = 0;
                let z = b.welt(FANGKORB);
                self.mache(Fisch, 1);
                self.lege_hin(z, Fisch, 1);
                let d = self.dinge.last_mut().unwrap();
                // Its open side towards the one who fills it.
                d.dreh = (m.ort[0] - z[0]).atan2(m.ort[1] - z[1]);
                let ding = d.id;
                let mut p = VecDeque::new();
                Self::vom_steg(self.bau(id).unwrap(), ding, &mut p);
                self.reserviere(m, &mut p);
                self.merke(&p, 1);
                m.einplanen(p);
            }
        }
    }
    // A basket out on the boards has no dry pickup point. Stand where the empty one is set down.
    fn vom_steg(b: &Bau, ding: u32, p: &mut VecDeque<Tun>) {
        let [x, z] = FANGKORB;
        let (o, hin) = b.ausgabe(Fisch).unwrap();
        p.extend([
            Tun::Geh(b.welt([x, z - VOR])),
            Tun::Schau(b.welt(FANGKORB)),
            Tun::Tu(Haltung::Heben, crate::leute::zeit_fuer(Fisch), Wirkung::Nimm(Stelle::Ding(ding), Fisch, 1)),
            Tun::Geh(o),
            Tun::Schau(hin),
            Tun::Tu(Haltung::Ablegen, 1.4, Wirkung::Gib(Stelle::Bau(b.id), Fisch, 1)),
        ]);
    }

    /// The alarm or another angler may have interrupted the short trip to the stack.
    pub(crate) fn voller_korb(&self, b: &Bau, p: &mut VecDeque<Tun>) -> bool {
        let ort = b.welt(FANGKORB);
        let Some(d) = self.dinge.iter().filter(|d| d.ware == Fisch && d.menge > d.verplant && abstand(d.ort, ort) < 0.1).min_by(|a, b| a.seit.total_cmp(&b.seit)) else {
            return false;
        };
        Self::vom_steg(b, d.id, p);
        true
    }

    /// An empty basket from the stack, if none stands ready.
    pub(crate) fn leerer_korb(&self, b: &Bau, p: &mut VecDeque<Tun>) {
        let geholt = self.leute.iter().any(|x| x.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Korb(i, Korb::Leer)) if *i == b.id)));
        if b.korb > 0 || geholt {
            return;
        }
        let [x, z] = LEERGUT;
        p.extend([Tun::Geh(b.welt([x + VOR, z])), Tun::Schau(b.welt(LEERGUT)), Tun::Tu(Haltung::Heben, 1.2, Wirkung::Korb(b.id, Korb::Holen))]);
        let [x, z] = FANGKORB;
        p.extend([Tun::Geh(b.welt([x, z - VOR])), Tun::Schau(b.welt(FANGKORB)), Tun::Tu(Haltung::Ablegen, 1.2, Wirkung::Korb(b.id, Korb::Leer))]);
    }

    pub(crate) fn faelle(&self, m: &Mensch, i: usize, dauer: f32, p: &mut VecDeque<Tun>) -> bool {
        self.baum_faellen(m, i, Some(dauer), p)
    }
    /// On a plot the tree comes down on the very first axe contact.
    pub(crate) fn rode(&self, m: &Mensch, i: usize, p: &mut VecDeque<Tun>) -> bool {
        self.baum_faellen(m, i, None, p)
    }
    /// The two axe contacts of the 3.4 s loop, rounded up to a simulation step. A tree that lies there already is only cut up.
    fn baum_faellen(&self, m: &Mensch, i: usize, zeit: Option<f32>, p: &mut VecDeque<Tun>) -> bool {
        let b = &self.land.baeume[i];
        let o = b.ort;
        if b.liegt() {
            return self.zerlege(m, i, p);
        }
        // Cutting it up and the steps along it belong to the same piece of work.
        let dauer = zeit.map_or(1., |t| (t - b.muehe() - 7.).max(6.));
        let a = (o[0] - m.ort[0]).atan2(o[1] - m.ort[1]);
        let jung = b.setzling();
        let weit = if jung { GRABWEIT } else { crate::Baum::hiebweite(b.dicke()) };
        let frei = self.umkreis(m.id, o, weit);
        // Walls on all sides, as on a plot between houses: then it comes down piece by piece.
        let eng = !self.faellbar(o);
        for k in 0..32 {
            let w = a + ((k + 1) / 2) as f32 * if k % 2 == 0 { 1. } else { -1. } * std::f32::consts::TAU / 32.;
            let (s, c) = w.sin_cos();
            let punkt = |r: f32| [o[0] + r * s, o[1] + r * c];
            if !frei(punkt(-weit)) || !eng && !self.fall_frei(o, w) {
                continue;
            }
            let takt = (dauer / 3.4).floor() * 3.4;
            let schlag = [1.14, 2.96, 4.54].into_iter().map(|t| takt + t).find(|&t| t >= dauer).unwrap();
            p.push_back(Tun::Geh(punkt(-weit)));
            p.push_back(Tun::Schau(o));
            // Two spades of earth, and with the third the sapling leans over.
            let (wie, schlag) = if jung { (Haltung::Graben, if zeit.is_none() { 2.4 } else { 7.6 }) } else { (Haltung::Faellen, schlag) };
            p.push_back(Tun::Tu(wie, schlag, Wirkung::Baum(i as u32)));
            // Lets it come to rest first, then walks round the stump and not through it.
            p.push_back(Tun::Tu(Haltung::Stehen, 1.9, Wirkung::Nichts));
            let mut liegend = b.clone();
            (liegend.gefaellt, liegend.sturz, liegend.arbeit) = (Some(0.), w, b.muehe());
            self.am_liegenden(m, i, &liegend, p);
            return true;
        }
        false
    }
    fn zerlege(&self, m: &Mensch, i: usize, p: &mut VecDeque<Tun>) -> bool {
        self.am_liegenden(m, i, &self.land.baeume[i], p);
        true
    }
    /// Along the lying tree with the axe: first off with the boughs, then it is cut into logs.
    fn am_liegenden(&self, m: &Mensch, i: usize, b: &crate::Baum, p: &mut VecDeque<Tun>) {
        let (s, c) = b.sturz.sin_cos();
        let neben = |r: f32, q: f32| [b.ort[0] + r * s + q * c, b.ort[1] + r * c - q * s];
        // Where the cuts are, or in the middle of what is only brushwood.
        let platz = |k: usize| if b.stamm() == 0 { 0.9 } else { b.absprung() + (LANG + 0.05) * (k as f32 + 1.) - if k == 0 { 0.3 } else { 0. } };
        let gut = |q: f32| (0..b.hiebe().len()).all(|k| self.karte.frei(neben(platz(k), q)) && self.frei_fuer(m.id, neben(platz(k), q)));
        let seite = [1., -1.].into_iter().find(|&q| gut(q));
        let schon = b.muehe() - b.arbeit;
        let Some(seite) = seite else {
            // Wedged in between houses: then all of it from one place beside it, or from the butt, where he felled it.
            let mitte = b.absprung() + b.stamm().max(1) as f32 * LANG / 2.;
            let frei = |&(r, q): &(f32, f32)| self.karte.frei(neben(r, q)) && self.frei_fuer(m.id, neben(r, q));
            let (r, q) = [0., 0.7, -0.7, 1.4, -1.4].iter().flat_map(|&d| [(mitte + d, 1.05), (mitte + d, -1.05)]).find(frei).unwrap_or((-0.95, 0.));
            p.push_back(Tun::Geh(neben(r, q)));
            p.push_back(Tun::Schau(if q == 0. { b.ort } else { neben(r, 0.) }));
            p.push_back(Tun::Tu(Haltung::Hacken, 99., Wirkung::Entasten(i as u32, b.hiebe().len() as u8 - 1)));
            return;
        };
        // The tree itself knows when a place is done. The last one stays as long as it lies there: called away with
        // the very last stroke still to do, nobody would ever finish it, and everybody would come for it first.
        let letzte = b.hiebe().len() - 1;
        for k in b.abschnitte().enumerate().filter(|x| x.1 > schon + 0.05 || x.0 == letzte).map(|x| x.0) {
            if k == 0 {
                p.push_back(Tun::Geh(neben(0.2, 1.05 * seite)));
            }
            p.push_back(Tun::Geh(neben(platz(k), seite)));
            p.push_back(Tun::Schau(neben(platz(k), 0.)));
            p.push_back(Tun::Tu(Haltung::Hacken, 99., Wirkung::Entasten(i as u32, k as u8)));
        }
    }
    /// One place on the lying tree is done. After the last one the logs are there.
    pub(crate) fn entastet(&mut self, i: u32) -> bool {
        let Some(b) = self.land.baeume.get_mut(i as usize).filter(|b| b.liegt()) else { return false };
        if b.arbeit > 0.05 {
            return true;
        }
        b.arbeit = 0.;
        let b = b.clone();
        let n = b.stamm();
        if n == 0 {
            return true;
        }
        self.mache(Stamm, n);
        // On a plot the trunk stays where it is wanted.
        for j in 0..n {
            // Only the logs a step beside the plot. The others wait where they were cut.
            let hier = self
                .bauten
                .iter()
                .find(|h| !h.fertig() && !h.abriss() && h.drin(b.stueck(j), if h.baum_stoert(&b) { LANG } else { 1.3 }) && h.fehlt(Stamm) > self.kommt(h.id, Stamm))
                .map(|h| h.id);
            if let Some(h) = hier.and_then(|id| self.bau_mut(id)) {
                h.einlagern(Stamm, 1);
                h.stapelt(b.form + 1);
                continue;
            }
            // One on whom a house stands by now would never be fetched.
            let ort = Some(b.stueck(j)).filter(|&o| self.karte.frei(o)).unwrap_or(b.stueck(0));
            self.lege_hin(ort, Stamm, 1);
            let d = self.dinge.last_mut().unwrap();
            (d.dreh, d.holz) = (b.sturz, b.form + 1 + 8 * j as u8);
        }
        true
    }
    /// Before the floor is laid the boughs of the trees that lay here are carried off, or they would come up through it.
    pub(crate) fn reisig_fort(&mut self, bau: u32) {
        let Some(b) = self.bauten.iter().find(|b| b.id == bau) else { return };
        let liegt = |t: &crate::Baum| t.arbeit <= 0. && t.arbeit > crate::land::laengst() && (0..20).any(|k| b.drin(t.am_stamm(k as f32 * 0.5), 1.5));
        for i in self.stuempfe.iter().copied().filter(|&i| liegt(&self.land.baeume[i])).collect::<Vec<_>>() {
            self.land.baeume[i].arbeit = crate::land::laengst();
        }
    }
    pub(crate) fn faellbar(&self, o: Ort) -> bool {
        (0..32).any(|k| self.fall_frei(o, k as f32 * std::f32::consts::TAU / 32.))
    }
    pub(crate) fn fall_frei(&self, o: Ort, w: f32) -> bool {
        let (s, c) = w.sin_cos();
        !self.bauten.iter().any(|b| {
            b.fortschritt() > 0.
                && !matches!(b.art, Weg | Acker | Weide | Marktplatz)
                && abstand(b.ort, o) < 28.
                && (0..=20).any(|k| b.drin([o[0] + s * k as f32 * 0.5, o[1] + c * k as f32 * 0.5], 0.35))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn faellen_beim_hieb_an_der_huette_vorbei() {
        let mut w = Welt::neu(1);
        // Nobody calls the steward away.
        w.baut = true;
        w.leute.truncate(1);
        w.leute[0].ort = [25., 19.];
        let o = [25., 21.];
        w.stelle_hin(Wohnhaus, [25., 28.], 0.);
        let i = w.land.baeume.len();
        w.land.baeume.push(crate::Baum::neu(o, 0, 0., 1.));
        let mut p = VecDeque::new();
        assert!(!w.fall_frei(o, 0.));
        assert!(w.faelle(&w.leute[0], i, 26., &mut p));
        w.leute[0].neuer_plan(p);
        for _ in 0..600 {
            let hieb = w.leute[0].seit + crate::SCHRITT;
            w.schritt();
            let b = &w.land.baeume[i];
            if b.gefaellt.is_some() {
                let m = &w.leute[0];
                assert_eq!(m.haltung, Haltung::Faellen);
                assert!([1.14, 2.96].iter().any(|t| (0. ..=crate::SCHRITT).contains(&(hieb % 3.4 - t))));
                assert!(w.fall_frei(o, b.sturz));
                let weit = crate::Baum::hiebweite(b.dicke());
                assert!(abstand(o, [m.ort[0] + weit * b.sturz.sin(), m.ort[1] + weit * b.sturz.cos()]) < 0.01);
                w.bilanz().unwrap();
                return;
            }
        }
        panic!("Baum steht noch");
    }
    #[test]
    fn ein_setzling_kommt_mit_dem_spaten_heraus() {
        let mut w = Welt::neu(1);
        // Nobody calls the steward away.
        w.baut = true;
        w.leute.truncate(1);
        w.leute[0].ort = [25., 19.];
        let i = w.land.baeume.len();
        w.land.baeume.push(crate::Baum::neu([25., 21.], 0, 0., 0.12));
        let mut p = VecDeque::new();
        assert!(w.faelle(&w.leute[0], i, 24., &mut p));
        w.leute[0].neuer_plan(p);
        let mut grub = false;
        for _ in 0..600 {
            w.schritt();
            let steht = w.land.baeume[i].gefaellt.is_none();
            assert!(!steht || w.leute[0].haltung != Haltung::Faellen);
            grub |= w.leute[0].haltung == Haltung::Graben;
            if !steht && !w.land.baeume[i].liegt() {
                break;
            }
        }
        assert!(grub && w.land.baeume[i].gefaellt.is_some() && !w.land.baeume[i].liegt());
        w.bilanz().unwrap();
    }
    /// Called away with the very last stroke still to do: the next one gives it, and the village does not stand before that tree for ever.
    #[test]
    fn auch_der_letzte_hieb_wird_noch_getan() {
        let mut w = Welt::neu(1);
        w.ohne_vorfaelle = true;
        w.zeit = 8. * 45.;
        let i = w.naechster_baum([20., 10.], [20., 10.]).unwrap();
        let b = &mut w.land.baeume[i];
        (b.gefaellt, b.sturz, b.arbeit) = (Some(100.), 1., 0.04);
        w.stuempfe.push(i);
        for _ in 0..3000 {
            w.schritt();
        }
        assert!(!w.land.baeume[i].liegt(), "it still lies there");
        w.bilanz().unwrap();
    }
    #[test]
    fn kein_stumpf_schlaegt_auf_einer_baustelle_aus() {
        let mut w = Welt::neu(1);
        let id = w.stelle_hin(Wohnhaus, [25., 28.], 0.);
        w.bau_mut(id).unwrap().stelle_bau(0.2, None);
        let baum = |ort| crate::Baum { gefaellt: Some(crate::TAG * 6.), ..crate::Baum::neu(ort, 0, 0., 1.) };
        let i = w.land.baeume.len();
        w.land.baeume.extend([baum([25., 28.]), baum([25., 40.])]);
        let bauten = w.bauten.clone();
        w.land.ein_tag(&mut crate::Zufall(1), &bauten);
        assert!(w.land.baeume[i].gefaellt.is_some() && w.land.baeume[i + 1].gefaellt.is_none());
        // An old game may have one there already: it comes down, and the house gets finished.
        w.land.baeume[i].gefaellt = None;
        for _ in 0..(1.5 * crate::TAG / crate::SCHRITT) as u32 {
            w.schritt();
        }
        assert!(!w.land.baeume.iter().any(|b| b.gefaellt.is_none() && b.ort == [25., 28.]) && w.bau(id).unwrap().fortschritt() > 0.2);
        w.bilanz().unwrap();
    }
}

#[test]
fn dauerlauf_nach_unterbrechung_den_vollen_fangkorb_holen() {
    let mut w = Welt::neu(1);
    let id = w.stelle_hin(Fischer, [20., 24.], 0.);
    let ort = w.bau(id).unwrap().welt(FANGKORB);
    w.lege_hin(ort, Fisch, 1);
    let mut p = VecDeque::new();
    assert!(w.voller_korb(w.bau(id).unwrap(), &mut p));
    assert!(matches!(p[0], Tun::Geh(o) if abstand(o, ort) < 0.5));
    assert!(matches!(p.back(), Some(Tun::Tu(_, _, Wirkung::Gib(Stelle::Bau(i), Fisch, 1))) if *i == id));
    w.merke(&p, 1);
    assert!(!w.voller_korb(w.bau(id).unwrap(), &mut VecDeque::new()));
    w.merke(&p, -1);
    let mut m = w.dorf().find(|x| x.tauglich()).unwrap().clone();
    (m.ort, m.drin, m.arbeit) = (ort, None, Some(id));
    m.neuer_plan(p);
    m.pfad_verwerfen();
    w.merke(m.plan(), 1);
    w.verkehr.erfasse(&w.leute);
    for _ in 0..180 {
        w.mensch_schritt(&mut m, crate::SCHRITT);
        if m.plan().is_empty() {
            break;
        }
    }
    assert_eq!(w.bau(id).unwrap().lager()[Fisch], 1);
    assert!(w.dinge.iter().all(|d| d.ort != ort));
}
