use crate::{
    form::radial,
    netz::Netz,
    stoff,
    wald::{ort, satz},
};
use godot::{classes::MultiMesh, prelude::*};
use regeln::{Welt, Zufall, natur::Natur};
use std::collections::BTreeSet;

/// Falling leaves at most, eight to a tree.
const LAUB: i32 = 1024;

pub struct Luft {
    schauer: Gd<MultiMesh>,
    laub: Gd<MultiMesh>,
    staub: Gd<MultiMesh>,
    splitter: Gd<MultiMesh>,
    pollen: Gd<MultiMesh>,
    funken: Gd<MultiMesh>,
    libellen: Gd<MultiMesh>,
    schwaden: Gd<MultiMesh>,
    mitte: Vector3,
}

fn teilchen(eltern: &mut Gd<Node3D>, art: i32, anzahl: usize) -> Gd<MultiMesh> {
    schwebend(eltern, art, anzahl, None)
}
fn schwebend(eltern: &mut Gd<Node3D>, art: i32, anzahl: usize, daecher: Option<&Variant>) -> Gd<MultiMesh> {
    let mut m = stoff("luft", &["windbild"]);
    if let Some(d) = daecher {
        m.set_shader_parameter("ufer", d);
    }
    m.set_shader_parameter("art", &art.to_variant());
    // After the leaves, which are painted late and would cover rain, mist and whatever else drifts before them.
    m.set_render_priority(1);
    let mut n = Netz::default();
    for (u, v) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
        n.punkt(Vector3::new(u - 0.5, v - 0.5, 0.), Vector3::BACK, Color::WHITE, Vector2::new(u, v));
    }
    n.viereck(0, 1, 2, 3);
    let mut mm = satz(eltern, &n.fertig(&m), Vector3::ZERO, anzahl, false, 0.);
    // Some hang around the eye, some lie all over the land.
    mm.set_custom_aabb(Aabb::new(Vector3::splat(-900.), Vector3::splat(1800.)));
    mm.set_visible_instance_count(0);
    mm
}
impl Luft {
    pub fn neu(eltern: &mut Gd<Node3D>, welt: &Welt, daecher: &Variant) -> Self {
        let mut schauer = schwebend(eltern, 0, 8300, Some(daecher));
        let mut z = Zufall(0xb614e1d53);
        for i in 0..8300 {
            let breite = if i % 3 == 0 { 14. } else { 45. };
            let p = Vector3::new(z.zahl(), z.zahl(), z.zahl()) * breite;
            schauer.set_instance_transform(i, Transform3D::new(Basis::IDENTITY, p));
        }
        let mut pollen = teilchen(eltern, 4, 510);
        for i in 0..510 {
            let p = Vector3::new(z.zahl(), z.zahl(), z.zahl()) * 19.;
            pollen.set_instance_transform(i, Transform3D::new(Basis::IDENTITY, p));
        }
        let mut ufer = Vec::new();
        let mut tal = Vec::new();
        let tuempel = crate::strich::Tuempel::neu(&welt.land);
        let mut moor = Vec::new();
        let gegend = crate::karte::Gegend::von(&welt.land);
        let n = gegend.n;
        for i in 0..n * n {
            let [x, z] = gegend.ort(i);
            let h = welt.land.y([x, z]);
            if (-0.68..0.42).contains(&h) {
                ufer.push(Vector3::new(x, h.max(0.), z));
            }
            if h < 0.35 && !welt.land.fels[i] {
                tal.push(Vector3::new(x, h.max(0.), z));
            } else if tuempel.bei([x, z]) > 0.3 {
                moor.push(Vector3::new(x, h, z));
            }
        }
        // As many as there have always been in a valley, and more in a wider land.
        let mal = (n * n).div_ceil(256 * 256);
        let mut schwarm = |art, n, liste: &[Vector3], moor: &[Vector3]| {
            let n = if liste.is_empty() { 0 } else { n * mal };
            let mehr = (moor.len() / 6).min(n);
            let mut s = teilchen(eltern, art, n + mehr);
            for i in 0..n {
                let p = liste[z.unter(liste.len())] + Vector3::UP * z.zwischen(0.35, 1.3);
                s.set_instance_transform(i as i32, Transform3D::new(Basis::IDENTITY, p));
            }
            // Over the pools it lies flat, however high the moor is. The shader knows it by its size.
            for i in 0..mehr {
                let p = moor[z.unter(moor.len())] + Vector3::UP * z.zwischen(0.05, 0.5);
                s.set_instance_transform((n + i) as i32, Transform3D::new(Basis::from_scale(Vector3::splat(2.)), p));
            }
            s
        };
        let funken = schwarm(5, 190, &ufer, &[]);
        let libellen = schwarm(6, 42, &ufer, &[]);
        let schwaden = schwarm(7, 260, &tal, &moor);
        Self {
            pollen,
            funken,
            libellen,
            schwaden,
            splitter: teilchen(eltern, 3, 256),
            schauer,
            laub: schwebend(eltern, 1, LAUB as usize, Some(daecher)),
            staub: teilchen(eltern, 2, 256),
            mitte: Vector3::splat(1000.),
        }
    }
    pub fn zeige(&mut self, welt: &Welt, auge: Vector3, niederschlag: f32, wetter: &crate::licht::Wetter, gefaellt: &BTreeSet<usize>, obst: &[(u32, regeln::Ort)]) {
        self.schauer.set_visible_instance_count((8300. * niederschlag) as i32);
        let tag = welt.stunde();
        let (auf, ab) = welt.sonne();
        let jetzt = |n: Natur| n.zeit_im_jahr(welt.uhr());
        let sonne = (auf..ab).contains(&tag);
        let sichtbar = |m: &mut Gd<MultiMesh>, an: bool| m.set_visible_instance_count(if an { -1 } else { 0 });
        sichtbar(&mut self.pollen, sonne && niederschlag < 0.04 && jetzt(Natur::Pollen));
        sichtbar(&mut self.funken, jetzt(Natur::Gluehwurm) && niederschlag < 0.24 && !sonne);
        sichtbar(&mut self.libellen, jetzt(Natur::Libelle) && niederschlag < 0.24 && sonne);
        let tau = (seenebel(tag - auf) + 0.09 * (1. - (ab - tag - 0.45).abs()).max(0.)) * (1. - niederschlag).max(0.) * stille(wetter.wind);
        sichtbar(&mut self.schwaden, tau > 0.005);
        if tau > 0.005 {
            let mut m = self.schwaden.get_mesh().unwrap().surface_get_material(0).unwrap().cast::<godot::classes::ShaderMaterial>();
            m.set_shader_parameter("tau", &tau.to_variant());
        }
        // In April and May it is the petals of the fruit trees that come down, luft.gdshader paints them white.
        let bluete = jetzt(Natur::Baumbluete);
        let herbst = bluete || jetzt(Natur::Laubfall);
        // Snow slides off spruces and pines the same way, eight puffs to a tree, from where its boughs begin. The two never meet: no leaf falls any more by then.
        let pulver = !herbst && wetter.schnee > 0.3;
        if !herbst && !pulver {
            self.laub.set_visible_instance_count(0);
        }
        let neu = (herbst || pulver) && (self.mitte.distance_squared_to(auge) > 9. || self.laub.get_visible_instance_count() == 0);
        let mut laub = 0;
        let mut staub = 0;
        for (i, b) in gefaellt.iter().filter_map(|&i| Some((i, welt.land.baeume.get(i)?))) {
            let Some(t) = b.gefaellt.filter(|t| (1.9..3.3).contains(t)) else { continue };
            if staub >= 256 {
                break;
            }
            let mut z = Zufall(i as u64 + 3712046);
            // Dust rolls out from under the crown on both sides, and from its back leaves fly, or needles (below zero).
            let quer = radial(b.sturz + std::f32::consts::FRAC_PI_2);
            let breit = crate::form::BREIT[b.form.min(4) as usize] * b.wuchs;
            for _ in 0..48 {
                if staub >= 256 {
                    break;
                }
                let (laengs, seite) = (z.zwischen(2., 7.) * b.wuchs, z.zwischen(-1., 1.));
                let auf = |quer_weit: f32| {
                    let p = ort(&welt.land, b.ort) + radial(b.sturz) * laengs + quer * quer_weit;
                    ort(&welt.land, [p.x, p.z])
                };
                let hoch = 1. + breit * 0.95 * (1. - seite * seite).sqrt();
                let laub = Vector3::new(t - 1.9, if b.form < 3 { hoch } else { -hoch }, 1.);
                self.splitter.set_instance_transform(staub, Transform3D::new(Basis::from_scale(laub), auf(seite * breit)));
                self.staub.set_instance_transform(staub, Transform3D::new(Basis::from_scale(Vector3::splat(t - 1.89)), auf(seite.signum() * breit * (0.75 + 0.4 * seite.abs()))));
                staub += 1;
            }
        }
        let nah = |b: &&regeln::Baum| b.gefaellt.is_none() && (b.form < 3) == herbst && (b.ort[0] - auge.x).abs() < 48. && (b.ort[1] - auge.z).abs() < 48.;
        for b in welt.land.baeume.iter().filter(|b| neu && !bluete && nah(b)) {
            let p = ort(&welt.land, b.ort);
            if laub >= LAUB || auge.distance_squared_to(p) > 48. * 48. {
                continue;
            }
            let (hoch, breit) = (crate::form::HOCH[b.form.min(4) as usize] * b.wuchs, crate::form::BREIT[b.form.min(4) as usize] * b.wuchs);
            for j in 0..8 {
                if pulver {
                    self.laub.set_instance_transform(laub, Transform3D::new(Basis::from_scale(Vector3::new(breit, -hoch, if b.form == 3 { 0.65 } else { 0.25 })), p));
                    laub += 1;
                    continue;
                }
                let f = p + radial(j as f32 * 2.4 + b.dreh) * b.wuchs * 1.7;
                self.laub.set_instance_transform(laub, Transform3D::new(Basis::from_scale(Vector3::splat(b.wuchs)), f));
                laub += 1;
            }
        }
        for (_, b) in obst.iter().filter(|_| neu && herbst) {
            let p = ort(&welt.land, *b);
            if laub + 8 > LAUB || auge.distance_squared_to(p) > 48. * 48. {
                continue;
            }
            for j in 0..8 {
                // Half as high as the trees of the wood.
                let f = Transform3D::new(Basis::from_scale(Vector3::splat(0.5)), p + radial(j as f32 * 2.4 + b[0]) * 1.5);
                self.laub.set_instance_transform(laub, f);
                laub += 1;
            }
        }
        if neu {
            self.mitte = auge;
            self.laub.set_visible_instance_count(laub);
        }
        self.staub.set_visible_instance_count(staub);
        self.splitter.set_visible_instance_count(staub);
    }
}

/// Mist lies only while the air is still: a fresh wind sweeps it away.
fn stille([x, z]: [f32; 2]) -> f32 {
    (1.6 - x.hypot(z)).clamp(0., 0.6) / 0.6
}
fn seenebel(seit_aufgang: f32) -> f32 {
    (1. - seit_aufgang / 1.6).clamp(0., 1.) * ((seit_aufgang + 0.9) * 2.).clamp(0., 1.)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nebel_weicht_der_morgensonne() {
        assert_eq!(seenebel(0.), 1.);
        assert!((seenebel(0.8) - 0.5).abs() < 0.001);
        assert_eq!(seenebel(1.6), 0.);
        assert_eq!(seenebel(-4.), 0.);
    }
}
