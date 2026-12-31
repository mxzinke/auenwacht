//! The holes the anglers keep open in the ice: dark water, a rim of slush, and what the pick has thrown out.
use godot::classes::base_material_3d::Flags;
use godot::classes::mesh::{ArrayType as A, PrimitiveType};
use godot::classes::*;
use godot::prelude::*;
use regeln::Welt;
use regeln::leute::{Tun, Wirkung};

pub struct Eisloecher {
    wurzel: Gd<Node3D>,
    /// Place, open or frozen over, with chunks around it.
    alle: Vec<([i32; 2], bool, bool, Gd<MeshInstance3D>)>,
    eis: Gd<StandardMaterial3D>,
    wasser: Gd<StandardMaterial3D>,
}
#[derive(Default)]
struct Form {
    ort: Vec<Vector3>,
    normale: Vec<Vector3>,
    farbe: Vec<Color>,
}
impl Form {
    fn dreieck(&mut self, p: [Vector3; 3], n: Option<Vector3>, c: [Color; 3]) {
        // Godot looks at the side from which the corners run clockwise.
        let flach = (p[2] - p[0]).cross(p[1] - p[0]).normalized_or_zero();
        self.ort.extend(p);
        self.normale.extend([n.unwrap_or(flach); 3]);
        self.farbe.extend(c);
    }
    fn dazu(self, m: &mut Gd<ArrayMesh>, stoff: &Gd<StandardMaterial3D>) {
        if self.ort.is_empty() {
            return;
        }
        let mut d = VarArray::new();
        d.resize(A::MAX.ord() as usize, &Variant::nil());
        d.set(A::VERTEX.ord() as usize, &PackedVector3Array::from(self.ort).to_variant());
        d.set(A::NORMAL.ord() as usize, &PackedVector3Array::from(self.normale).to_variant());
        d.set(A::COLOR.ord() as usize, &PackedColorArray::from(self.farbe).to_variant());
        m.add_surface_from_arrays(PrimitiveType::TRIANGLES, &d);
        let i = m.get_surface_count() - 1;
        m.surface_set_material(i, stoff);
    }
}
fn form(saat: u32, offen: bool, brocken: bool, eis: &Gd<StandardMaterial3D>, wasser: &Gd<StandardMaterial3D>) -> Gd<ArrayMesh> {
    let mut los = regeln::Zufall(saat as u64 * 7919 + 17);
    const E: usize = 22;
    let gross: Vec<f32> = (0..E).map(|_| 0.25 * los.zwischen(0.86, 1.13)).collect();
    let roh: Vec<f32> = (0..E).map(|_| los.zahl()).collect();
    // Trodden, not cut out: no point sticks out far from its neighbours.
    let weit: Vec<f32> = (0..E).map(|k| (roh[k] * 2. + roh[(k + 1) % E] + roh[(k + E - 1) % E]) / 4.).collect();
    let punkt = |k: usize, r: f32, y: f32| {
        let (s, c) = (k as f32 * std::f32::consts::TAU / E as f32).sin_cos();
        Vector3::new(s * r, y, c * r)
    };
    let f = Color::from_rgb;
    let (mut nass, mut fest) = (Form::default(), Form::default());
    let tief = if offen { f(0.004, 0.014, 0.022) } else { f(0.10, 0.17, 0.20) };
    let saum = if offen { f(0.018, 0.055, 0.075) } else { f(0.17, 0.25, 0.29) };
    for k in 0..E {
        let j = (k + 1) % E;
        let aus = |k: usize, r: usize| [0., 0.022 + 0.02 * weit[k], 0.06 + 0.09 * weit[(k + 5) % E], 0.11 + 0.17 * weit[k]][r];
        let hoch = |k: usize| 0.022 + 0.026 * weit[(k * 7 + 3) % E];
        nass.dreieck([Vector3::UP * 0.016, punkt(j, gross[j], 0.016), punkt(k, gross[k], 0.016)], Some(Vector3::UP), [tief, saum, saum]);
        // The cut edge, light where the pick has bruised it, and the trodden slush outside.
        let y = |k: usize, r: usize| [0.016, hoch(k), hoch(k) * 0.7, 0.006][r];
        let farben = [f(0.06, 0.17, 0.23), f(0.60, 0.71, 0.80), f(0.52, 0.62, 0.71), f(0.36, 0.48, 0.58)];
        // Thin ice is kept open by the line alone, there is no rim yet.
        for r in 0..if brocken { 3 } else { 0 } {
            let e = |k: usize, r: usize| punkt(k, gross[k] + aus(k, r), y(k, r));
            let q = [e(k, r), e(j, r), e(j, r + 1), e(k, r + 1)];
            // The cut stays sharp, the slush around it is one soft heap.
            let weich = |k: usize, r: usize| {
                let (s, c) = (k as f32 * std::f32::consts::TAU / E as f32).sin_cos();
                let steil = [0., -0.45, 0.35, 0.3][r];
                Vector3::new(s * steil, 1., c * steil).normalized_or_zero()
            };
            for (i, wo) in [([0, 1, 2], [(k, r), (j, r), (j, r + 1)]), ([0, 2, 3], [(k, r), (j, r + 1), (k, r + 1)])] {
                fest.dreieck(i.map(|i| q[i]), None, wo.map(|(_, r)| farben[r]));
                if r > 0 {
                    let n = fest.normale.len() - 3;
                    wo.iter().enumerate().for_each(|(i, &(k, r))| fest.normale[n + i] = weich(k, r));
                }
            }
        }
    }
    for _ in 0..if brocken { 13 } else { 0 } {
        let (w, r, g) = (los.zwischen(0., 6.28), los.zwischen(0.38, 0.72), los.zwischen(0.025, 0.06));
        let mitte = Vector3::new(w.sin() * r, g * 0.45, w.cos() * r);
        let dreh = Basis::from_axis_angle(Vector3::UP, los.zwischen(0., 6.28)) * Basis::from_axis_angle(Vector3::RIGHT, los.zwischen(-0.5, 0.5));
        let mass = Vector3::new(g * los.zwischen(0.8, 1.5), g * 0.6, g);
        let e = |i: usize| {
            let s = |b: usize| if i & b == 0 { -1. } else { 1. };
            let schmal = if i & 2 == 0 { 1. } else { 0.72 };
            mitte + dreh * Vector3::new(s(1) * mass.x * schmal, s(2) * mass.y, s(4) * mass.z * schmal)
        };
        let hell = los.zwischen(0.85, 1.05);
        let (oben, unten) = (f(0.62 * hell, 0.73 * hell, 0.82 * hell), f(0.22 * hell, 0.42 * hell, 0.52 * hell));
        for v in [[2, 3, 7, 6], [0, 1, 3, 2], [5, 4, 6, 7], [1, 5, 7, 3], [4, 0, 2, 6]] {
            let mut p = v.map(e);
            let c = v.map(|i: usize| if i & 2 == 0 { unten } else { oben });
            // Whatever way round they were named: outwards.
            let aus = (p[0] + p[2]) / 2. - mitte;
            let gedreht = (p[2] - p[0]).cross(p[1] - p[0]).dot(aus) < 0.;
            if gedreht {
                p.swap(1, 3);
            }
            let c = if gedreht { [c[0], c[3], c[2], c[1]] } else { c };
            fest.dreieck([p[0], p[1], p[2]], None, [c[0], c[1], c[2]]);
            fest.dreieck([p[0], p[2], p[3]], None, [c[0], c[2], c[3]]);
        }
    }
    let mut m = ArrayMesh::new_gd();
    nass.dazu(&mut m, wasser);
    fest.dazu(&mut m, eis);
    m
}
impl Eisloecher {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Eisloecher");
        eltern.add_child(&wurzel);
        let stoff = |rau: f32| {
            let mut s = StandardMaterial3D::new_gd();
            s.set_flag(Flags::ALBEDO_FROM_VERTEX_COLOR, true);
            s.set_roughness(rau);
            s
        };
        Self { wurzel, alle: vec![], eis: stoff(0.55), wasser: stoff(0.08) }
    }
    pub fn zeige(&mut self, welt: &Welt) {
        if welt.eis.dick <= 0. && self.alle.is_empty() {
            return;
        }
        let feld = |o: regeln::Ort| [(o[0] * 100.) as i32, (o[1] * 100.) as i32];
        // Every stroke of the pick (`eishacken`: 2.6 s, down after 1.1) tears it open a little further.
        let wird: Vec<_> = welt
            .leute
            .iter()
            .filter_map(|m| match m.plan().front() {
                Some(Tun::Tu(h, dauer, Wirkung::Eisloch(b, i))) if m.haltung == *h && m.seit > 1.1 => {
                    let hiebe = |s: f32| ((s - 1.1) / 2.6).floor() + 1.;
                    Some((feld(welt.bau(*b)?.eisloch(*i as usize)), 0.25 + 0.75 * (hiebe(m.seit) / hiebe(*dauer)).min(1.)))
                }
                _ => None,
            })
            .collect();
        // A fishing line keeps its place even in the thaw. Once the thin ice breaks into
        // drifting floes (see Welt::eisloecher), a fixed dark rim would sit on open water.
        let mut soll: Vec<_> = welt
            .eisloecher()
            .filter(|(o, _, _)| welt.eis.tau <= 0.45 || welt.eisdicke(*o) >= regeln::eis::TRAEGT)
            .map(|(o, offen, brocken)| (feld(o), offen, brocken))
            .filter(|l| !wird.iter().any(|w| w.0 == l.0))
            .collect();
        soll.extend(wird.iter().map(|w| (w.0, true, true)));
        self.alle.retain_mut(|(o, offen, brocken, k)| {
            let bleibt = soll.contains(&(*o, *offen, *brocken));
            if !bleibt {
                k.queue_free();
            }
            bleibt
        });
        for (o, _, _, k) in &mut self.alle {
            let weit = wird.iter().find(|w| w.0 == *o).map_or(1., |w| w.1);
            if k.get_scale().x != weit {
                k.set_scale(Vector3::new(weit, 1., weit));
            }
        }
        for (o, offen, brocken) in soll {
            if self.alle.iter().any(|a| a.0 == o) {
                continue;
            }
            let mut k = MeshInstance3D::new_alloc();
            k.set_mesh(&form((o[0] ^ o[1]) as u32 & 0xffff, offen, brocken, &self.eis, &self.wasser));
            crate::lampen::bescheint(&mut k);
            k.set_position(Vector3::new(o[0] as f32 / 100., 0., o[1] as f32 / 100.));
            crate::formen::sicht(&k, 0., 90.);
            // The float of an angler looks for it (seil.gd).
            k.add_to_group("eisloch");
            self.wurzel.add_child(&k);
            self.alle.push((o, offen, brocken, k));
        }
    }
}

impl Eisloecher {
    pub fn benenne(&self, r: &mut crate::benennen::Strahl) {
        for (_, offen, _, k) in &self.alle {
            r.eisloch(k.get_position(), k.get_scale().x, *offen);
        }
    }
}
