//! Keep the very same triangles for picking, but only visit the parts of a roof the ray can reach.
//! Built once per shape in the workshop. Each branch is followed immediately by its children.
use super::*;

struct Ast {
    min: Vector3,
    max: Vector3,
    danach: usize,
    dreiecke: std::ops::Range<usize>,
}
pub(super) struct Grenzen {
    aeste: Vec<Ast>,
    index: Vec<(u32, u32)>,
}
impl Grenzen {
    pub(super) fn neu(netze: &[zimmerei::Netz]) -> Self {
        let mut punkte = vec![];
        for (k, n) in netze.iter().enumerate() {
            for (j, i) in n.index.chunks_exact(3).enumerate() {
                let [a, b, c] = [i[0], i[1], i[2]].map(|i| Vector3::from_array(n.ort[i as usize]));
                punkte.push((a.coord_min(b).coord_min(c), a.coord_max(b).coord_max(c), (k as u32, 3 * j as u32)));
            }
        }
        let mut g = Self { aeste: vec![], index: Vec::with_capacity(punkte.len()) };
        if !punkte.is_empty() {
            g.teile(&mut punkte);
        }
        g
    }
    fn teile(&mut self, p: &mut [(Vector3, Vector3, (u32, u32))]) {
        let (min, max) = p.iter().fold((p[0].0, p[0].1), |(a, b), q| (a.coord_min(q.0), b.coord_max(q.1)));
        let ast = self.aeste.len();
        self.aeste.push(Ast { min, max, danach: 0, dreiecke: 0..0 });
        if p.len() <= 16 {
            let start = self.index.len();
            self.index.extend(p.iter().map(|q| q.2));
            self.aeste[ast].dreiecke = start..self.index.len();
        } else {
            let m = max - min;
            let mitte = |v: Vector3| {
                if m.x > m.y.max(m.z) {
                    v.x
                } else if m.y > m.z {
                    v.y
                } else {
                    v.z
                }
            };
            let halb = p.len() / 2;
            p.select_nth_unstable_by(halb, |a, b| mitte(a.0 + a.1).total_cmp(&mitte(b.0 + b.1)));
            let (links, rechts) = p.split_at_mut(halb);
            self.teile(links);
            self.teile(rechts);
        }
        self.aeste[ast].danach = self.aeste.len();
    }
    pub(super) fn trifft(&self, netze: &[zimmerei::Netz], o: Vector3, d: Vector3, fortschritt: f32) -> Option<f32> {
        let mut nah = f32::MAX;
        let mut ast = 0;
        let kehr = Vector3::ONE / d;
        while let Some(a) = self.aeste.get(ast) {
            let u = (a.min - o - Vector3::splat(0.001)) * kehr;
            let v = (a.max - o + Vector3::splat(0.001)) * kehr;
            let (lo, hi) = (u.coord_min(v), u.coord_max(v));
            if lo.x.max(lo.y).max(lo.z).max(0.05) > hi.x.min(hi.y).min(hi.z).min(nah) {
                ast = a.danach;
                continue;
            }
            ast += 1;
            for &(k, j) in &self.index[a.dreiecke.clone()] {
                let n = &netze[k as usize];
                let i = &n.index[j as usize..];
                if n.folge.get(i[0] as usize).is_some_and(|f| *f > fortschritt) {
                    continue;
                }
                let [p, q, s] = [i[0], i[1], i[2]].map(|i| Vector3::from_array(n.ort[i as usize]));
                let (e, f) = (q - p, s - p);
                let h = d.cross(f);
                let det = e.dot(h);
                if det.abs() < 1e-9 {
                    continue;
                }
                let v = o - p;
                let u = v.dot(h) / det;
                if !(0. ..=1.).contains(&u) {
                    continue;
                }
                let g = v.cross(e);
                let w = d.dot(g) / det;
                let t = f.dot(g) / det;
                if w >= 0. && u + w <= 1. && t > 0.05 && t < nah {
                    nah = t;
                }
            }
        }
        (nah < f32::MAX).then_some(nah)
    }
}

#[test]
fn dieselbe_wand_mit_und_ohne_unterteilung() {
    let bau = zimmerei::baue(zart(Art::Wohnhaus).unwrap(), 1);
    let g = Grenzen::neu(&bau.fern);
    assert!(g.aeste.len() > 1);
    let alles = Grenzen { aeste: vec![Ast { min: Vector3::splat(-100.), max: Vector3::splat(100.), danach: 1, dreiecke: 0..g.index.len() }], index: g.index.clone() };
    let mut treffer = 0;
    for d in [Vector3::DOWN, Vector3::new(0., -0.6, -0.8), Vector3::new(-0.8, -0.6, 0.)] {
        for stand in [0.35, 1.] {
            for i in -5..=5 {
                for j in -5..=5 {
                    let o = Vector3::new(i as f32, 0., j as f32) - d * 20.;
                    let ist = g.trifft(&bau.fern, o, d, stand);
                    assert_eq!(ist, alles.trifft(&bau.fern, o, d, stand));
                    treffer += ist.is_some() as usize;
                }
            }
        }
    }
    assert!(treffer > 0);
}
