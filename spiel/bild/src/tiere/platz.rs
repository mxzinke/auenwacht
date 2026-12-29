//! The same footprint for the way ahead, the last step and the ruler in the live game.
use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Hindernis {
    Wand,
    Treppe,
    Hof,
    Zaun,
    Stand,
    Ware,
}

#[derive(Clone, Copy)]
pub(super) struct Kasten {
    pub art: Hindernis,
    ort: Ort,
    achse: Ort,
    halb: Ort,
}

impl Kasten {
    /// Signed distance and the direction out of the box, including when caught inside.
    pub fn abstand(self, p: Ort) -> (f32, Ort) {
        let [s, c] = self.achse;
        let [x, z] = [0, 1].map(|i| p[i] - self.ort[i]);
        let q = [x * c - z * s, x * s + z * c];
        let d = [0, 1].map(|i| q[i].abs() - self.halb[i]);
        let a = d.map(|x| x.max(0.));
        let l = a[0].hypot(a[1]);
        let [u, v] = if l > 0.0001 {
            [0, 1].map(|i| (a[i] / l).copysign(q[i]))
        } else if d[0] > d[1] {
            [1f32.copysign(q[0]), 0.]
        } else {
            [0., 1f32.copysign(q[1])]
        };
        (l + d[0].max(d[1]).min(0.), [u * c + v * s, v * c - u * s])
    }
}
#[derive(Default)]
pub(super) struct Hofplan {
    stand: Option<(u64, u64, usize, usize, usize)>,
    felder: HashMap<[i32; 2], Vec<Kasten>>,
}
impl Hofplan {
    fn feld(o: Ort) -> [i32; 2] {
        o.map(|x| (x / 4.).floor() as i32)
    }
    pub fn bei(&self, o: Ort) -> &[Kasten] {
        self.felder.get(&Self::feld(o)).map_or(&[], Vec::as_slice)
    }
    pub fn frei(&self, ort: Ort, breit: f32) -> bool {
        self.bei(ort).iter().all(|k| k.abstand(ort).0 > breit + 0.05)
    }
    pub(super) fn stelle(&mut self, art: Hindernis, (ort, w, m): (Ort, f32, Ort)) {
        let (s, c) = w.sin_cos();
        let k = Kasten { art, ort, achse: [s, c], halb: m.map(|v| v / 2.) };
        let r = [m[0] * c.abs() + m[1] * s.abs(), m[1] * c.abs() + m[0] * s.abs()].map(|v| v / 2. + 1.6);
        let [x, z] = Self::feld([0, 1].map(|i| ort[i] - r[i]));
        let [bis, ende] = Self::feld([0, 1].map(|i| ort[i] + r[i]));
        for a in x..=bis {
            for b in z..=ende {
                self.felder.entry([a, b]).or_default().push(k);
            }
        }
    }
    pub fn merke(&mut self, welt: &Welt, haeuser: &crate::haeuser::Haeuser) {
        use Hindernis::*;
        let buden = welt.haendler.iter().filter(|h| h.da).count() + welt.staende.iter().filter(|s| s.da).count();
        let stand = (welt.takt / 10, haeuser.warenstand(), welt.bauten.len(), haeuser.alle.len(), buden);
        if self.stand == Some(stand) {
            return;
        }
        self.stand = Some(stand);
        self.felder.values_mut().for_each(Vec::clear);
        for b in mit_vieh(welt).filter(|b| b.fertig()) {
            if !b.zeltlager && !b.art.offen() && !b.art.reihe() || b.art == Art::Mauer {
                for k in b.kaesten() {
                    self.stelle(Wand, k);
                }
            }
            if let Some([x, z, n, _]) = haeuser.alle.get(&b.id).and_then(|h| h.plan.bau.treppe) {
                let tief = (n + 4.) * 0.277;
                self.stelle(Treppe, (b.welt([x, z + 0.05 - 0.277 + tief * 0.5]), b.dreh, [1.6, tief]));
            }
            for &[l, r, h, v] in b.beiwerk() {
                self.stelle(Hof, (b.welt([(l + r) / 2., (h + v) / 2.]), b.dreh, [r - l, v - h]));
            }
            for s in welt.hof(b) {
                use regeln::hof::Zeug::*;
                if !matches!(s.was, Flechtzaun | Lattenzaun | Waescheleine | Tenne) {
                    self.stelle(Hof, (s.ort, s.dreh, s.was.mass()));
                }
            }
        }
        for k in welt.zaeune() {
            self.stelle(Zaun, k);
        }
        let buden = welt.haendler.iter().filter(|h| h.da).map(|h| (h.platz, h.blick)).chain(welt.staende.iter().filter(|s| s.da).map(|s| (s.platz, s.blick)));
        for (o, blick) in buden {
            let w = (blick[0] - o[0]).atan2(blick[1] - o[1]);
            self.stelle(Stand, ([o[0] + 0.372 * w.sin(), o[1] + 0.372 * w.cos()], w, [3.2, 2.1]));
        }
        for s in welt.lagerstapel() {
            self.stelle(Ware, (s.ort, s.dreh, s.mass));
        }
        for (t, k) in haeuser.waren_am_boden() {
            let p = t * k.center();
            let o = [p.x, p.z];
            if p.y - k.size.y * 0.5 > welt.land.y(o) + 0.6 {
                continue;
            }
            let vor = t.basis.col_c();
            self.stelle(Ware, (o, vor.x.atan2(vor.z), [k.size.x * t.basis.col_a().length(), k.size.z * vor.length()]));
        }
    }
}

impl Sorte {
    pub(super) fn frei(self) -> bool {
        matches!(self, Self::Hund | Self::Katze | Self::Huhn | Self::Schwein | Self::Fuchs)
    }
    pub(super) fn leib(self) -> (f32, f32, u8) {
        match self {
            Self::Huhn => (0.11, 0.2, 0),
            Self::Katze => (0.12, 0.15, 1),
            Self::Hund | Self::Fuchs => (0.3, 0.2, 2),
            Self::Schaf | Self::Reh => (0.32, 0.27, 3),
            Self::Schwein => (0.36, 0.28, 4),
            Self::Ochse => (0.75, 0.45, 5),
            Self::Kraehe => (0., 0.12, 0),
        }
    }
}
