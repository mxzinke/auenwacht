//! Graves: the pit while it is dug and filled, then the mound, the sign at its head and what lies on it.
use crate::formen::{Stoffe, lage, netz, sicht};
use crate::hof::{Hoefe, dazu};
use godot::classes::*;
use godot::prelude::*;
use regeln::welt::Grab;
use regeln::{Ort, Welt};
use std::collections::HashMap;
use zimmerei::{Netz, Zier, ziere};

/// Up to here the tufts are drawn, and an open pit at all.
const GRASIG: f32 = 65.;
const GRUBE: f32 = 170.;
/// Strangers get a plain stone.
const FELDSTEIN: u64 = 3;

/// 0 fresh to 3 green.
fn alter(welt: &Welt, g: &Grab) -> u8 {
    match welt.tag().saturating_sub(g.tag) {
        0..3 => 0,
        3..7 => 1,
        7..12 => 2,
        _ => 3,
    }
}
/// The ground around it still shows the feet of those who dug.
pub fn frisch(welt: &Welt, g: &Grab) -> bool {
    g.offen || alter(welt, g) == 0
}
/// Pit, heap, spade and the mound that grows over it.
struct Offen {
    wurzel: Gd<Node3D>,
    teile: [Gd<MeshInstance3D>; 4],
    stand: [f32; 2],
}
pub struct Graeber {
    wurzel: Gd<Node3D>,
    /// All that are closed in one piece, and what it shows.
    zu: Option<(u64, Gd<Node3D>)>,
    offen: HashMap<u32, Offen>,
}
impl Graeber {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Gräber");
        eltern.add_child(&wurzel);
        Self { wurzel, zu: None, offen: HashMap::new() }
    }
    pub fn zeige(&mut self, welt: &Welt, stoffe: &Stoffe) {
        self.gruben(welt, stoffe);
        // It is all made anew when one of the mounds has got a little greener, or another season brings other flowers.
        let alle = || welt.graeber.iter().map(|g| (g, false)).chain(welt.fremde_graeber.iter().map(|g| (g, true))).filter(|g| !g.0.offen);
        let jahr = welt.jahreszeit() as usize;
        let mut wie = 7 + jahr as u64;
        for (g, fremd) in alle() {
            wie = wie.wrapping_mul(1099511628211) ^ (g.ort[0].to_bits() as u64 ^ (g.ort[1].to_bits() as u64) << 24 ^ (alter(welt, g) as u64) << 58 ^ (fremd as u64) << 57);
        }
        if self.zu.as_ref().is_some_and(|z| z.0 == wie) {
            return;
        }
        if let Some((_, mut k)) = self.zu.take() {
            k.queue_free();
        }
        let netze = [true, false].map(|nah| {
            let form = |b: zimmerei::Bau| if nah { b.nah } else { b.fern };
            let mut n: Vec<Netz> = vec![];
            for (i, (g, fremd)) in alle().enumerate() {
                let i = i as u64;
                let alt = alter(welt, g);
                let mut t = lage(g.ort, welt.land.y(g.ort) - 0.03 * (i % 3) as f32, welt.bauten[0].dreh + 0.08 * ((i * 7 % 5) as f32 - 2.));
                let gerade = t;
                // The ground gives, and the old ones lean.
                let neigt = 0.035 * alt as f32 * ((i * 5 % 7) as f32 / 3. - 1.);
                t.basis = t.basis * Basis::from_axis_angle(Vector3::FORWARD, neigt);
                // Not one after the other as in a shop.
                let zeichen = if fremd { FELDSTEIN } else { i * 7 + i / 5 * 3 };
                dazu(&mut n, &form(ziere(Zier::Grabkreuz, zeichen)), t, (0., 0.));
                // The mound lies on the slope as it is.
                let von: Vec<usize> = n.iter().map(|x: &Netz| x.ort.len()).collect();
                dazu(&mut n, &form(zimmerei::grabhuegel(alt, i, jahr)), gerade, (0., 0.));
                if alt < 2 && !fremd {
                    dazu(&mut n, &form(zimmerei::grabgabe(jahr, i)), gerade, (0., 0.));
                }
                for (k, x) in n.iter_mut().enumerate() {
                    for p in &mut x.ort[von.get(k).copied().unwrap_or(0)..] {
                        p[1] += welt.land.y([p[0], p[2]]) - gerade.origin.y;
                    }
                }
            }
            netz(&n, stoffe)
        });
        let mut m = Node3D::new_alloc();
        Hoefe::paar(&mut m, [&netze[0], &netze[1]], GRASIG);
        self.wurzel.add_child(&m);
        self.zu = Some((wie, m));
    }
    fn gruben(&mut self, welt: &Welt, stoffe: &Stoffe) {
        let alle = || welt.graeber.iter().chain(&welt.fremde_graeber).filter(|g| g.offen && g.tiefe > 0.);
        self.offen.retain(|id, o| {
            let da = alle().any(|g| g.wer == *id);
            if !da {
                o.wurzel.queue_free();
            }
            da
        });
        for g in alle() {
            let o = self.offen.entry(g.wer).or_insert_with(|| {
                let mut wurzel = Node3D::new_alloc();
                let s = g.wer as u64;
                // Tilted with the meadow, so that no end sticks out of it, and bent with it where it is not flat.
                let hoehe = |p: Ort| {
                    let p = welt.am_kopf(g.ort, p);
                    // The meadow is drawn in triangles, and those can lie above what the rules reckon.
                    let ([x, z], [a, b]) = (p.map(f32::floor), p.map(|k| k - k.floor()));
                    let [o, r, u, d] = [[x, z], [x + 1., z], [x, z + 1.], [x + 1., z + 1.]].map(|q| welt.land.y(q));
                    welt.land.y(p).max(if a > b { o + a * (r - o) + b * (d - r) } else { o + b * (u - o) + a * (d - u) })
                };
                let [a, z, l, r] = [[0., 0.2], [0., 2.05], [-0.9, 1.1], [0.5, 1.1]].map(hoehe);
                let (laengs, quer) = ((z - a) / 1.85, (r - l) / 1.4);
                let teile = [zimmerei::grube(s), zimmerei::aushub(s), zimmerei::grabspaten(), zimmerei::grabhuegel(0, s, 0)].map(|mut b| {
                    for p in b.nah.iter_mut().flat_map(|n| &mut n.ort) {
                        p[1] += hoehe([p[0], p[2]]) - (a + quer * p[0] + laengs * (p[2] - 0.2));
                    }
                    let mut m = MeshInstance3D::new_alloc();
                    m.set_mesh(&netz(&b.nah, stoffe));
                    sicht(&m, 0., GRUBE);
                    wurzel.add_child(&m);
                    m
                });
                let b = Basis::from_axis_angle(Vector3::UP, welt.bauten[0].dreh);
                let b = Basis::from_cols(b.col_a() + Vector3::UP * quer, Vector3::UP, b.col_c() + Vector3::UP * laengs);
                wurzel.set_transform(Transform3D::new(b, Vector3::new(g.ort[0], a - 0.2 * laengs, g.ort[1])));
                self.wurzel.add_child(&wurzel);
                Offen { wurzel, teile, stand: [-1.; 2] }
            });
            if o.stand == [g.tiefe, g.zu] {
                continue;
            }
            o.stand = [g.tiefe, g.zu];
            // First the sod goes, then the heap grows; and back the same way.
            let gegraben = g.tiefe * (1. - g.zu);
            let wuchs = |h: f32| Transform3D::new(Basis::from_scale(Vector3::new(1., h.max(0.02), 1.)), Vector3::ZERO);
            let [grube, aushub, spaten, huegel] = &mut o.teile;
            grube.set_visible(g.zu < 0.7);
            grube.set_transform(wuchs((g.tiefe * 5.).min(1.)));
            aushub.set_visible(gegraben > 0.02);
            aushub.set_transform(wuchs(gegraben.max(0.).sqrt()));
            spaten.set_visible(g.tiefe >= 1. && g.zu <= 0.);
            huegel.set_visible(g.zu > 0.1);
            huegel.set_transform(wuchs(g.zu.min(1.)));
        }
    }
}
