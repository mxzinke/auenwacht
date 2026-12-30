//! The line round whoever is hidden behind a house.
use super::*;

/// The colour of the line around whoever is hidden.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Rand {
    Gewaehlt,
    Unser,
    Feind,
    /// In plain sight, where nobody hidden behind them may be drawn over them.
    Offen,
}
/// A line round what stands behind something, `luft` metres or more, seen from further off than `ab`, without what is lower than `sohle`: the mask and behind it one line per corner.
pub(crate) fn strich(farbe: Color, luft: f32, ab: f32, sohle: f32) -> Option<Gd<ShaderMaterial>> {
    let mut kette = vec![lade::<ShaderMaterial>("res://shader/umriss.tres")?.duplicate_resource()];
    while let Some(n) = kette[kette.len() - 1].get_next_pass() {
        kette.push(n.duplicate_resource().cast::<ShaderMaterial>());
    }
    for x in &mut kette {
        x.set_shader_parameter("farbe", &farbe.to_variant());
        x.set_shader_parameter("luft", &luft.to_variant());
        x.set_shader_parameter("ab", &ab.to_variant());
        x.set_shader_parameter("sohle", &sohle.to_variant());
    }
    for i in 1..kette.len() {
        let hinten = kette[i].clone();
        kette[i - 1].set_next_pass(&hinten);
    }
    Some(kette.swap_remove(0))
}
/// The lines for the chosen one, for ours and for the robbers. Bushes, and whoever fights in plain sight, hide nobody.
pub(super) fn raender() -> [Option<Gd<ShaderMaterial>>; 4] {
    let offen = || {
        let mut sicht = ShaderMaterial::new_gd();
        sicht.set_shader(&lade::<Shader>("res://shader/umriss_sicht.gdshader")?);
        sicht.set_render_priority(19);
        Some(sicht)
    };
    let kampf = |farbe: Color| {
        let mut sicht = offen()?;
        sicht.set_next_pass(&strich(farbe, 1.5, 15., -1000.)?);
        Some(sicht)
    };
    [lade::<ShaderMaterial>("res://shader/umriss.tres"), kampf(Color::from_rgb(0.36, 0.68, 1.)), kampf(Color::from_rgb(1., 0.2, 0.12)), offen()]
}
/// Once in so many pictures each fighter is asked whether something hides him.
const REIHUM: u32 = 6;
/// Crowns near the fight, looked up now and then: where, how wide and how high. And how long they still hold.
#[derive(Default)]
pub(super) struct Kronen(Vec<(Ort, f32, f32)>, u32);
/// Whether a crown or the rise of the ground may stand between this place and the eye. Rather once too often than too seldom.
fn im_wald(welt: &Welt, kronen: &[(Ort, f32, f32)], p: Vector3, auge: Vector3) -> bool {
    let (dx, dz) = (auge.x - p.x, auge.z - p.z);
    let weit = dx.hypot(dz).max(0.1);
    let (dx, dz, steigt) = (dx / weit, dz / weit, (auge.y - p.y).max(0.) / weit);
    let krone = kronen.iter().any(|&(o, r, oben)| {
        let (x, z) = (o[0] - p.x, o[1] - p.z);
        let (vor, neben, r) = (x * dx + z * dz, x * dz - z * dx, r * 1.05 + 0.4);
        if vor < -r || vor > weit || neben.abs() > r {
            return false;
        }
        // An egg that all but touches the ground. The line of sight in its measure: how near does it come to the middle?
        let fuss = welt.land.y(o);
        let (mitte, halb) = (fuss + (oben - fuss) * 0.56, (oben - fuss) * 0.48 + 0.3);
        // The whole man, not only his feet.
        [0., 1.3].into_iter().any(|kopf| {
            let (a, b) = ([-vor / r, (p.y + kopf - mitte) / halb], [1. / r, steigt / halb]);
            let s = (-(a[0] * b[0] + a[1] * b[1]) / (b[0] * b[0] + b[1] * b[1])).max(0.);
            (a[0] + b[0] * s).powi(2) + (a[1] + b[1] * s).powi(2) + (neben / r).powi(2) < 1.
        })
    });
    krone || (2..30).map(|k| k as f32 * 2.5).take_while(|s| *s < weit).any(|s| welt.land.y([p.x + dx * s, p.z + dz * s]) + 0.4 > p.y + steigt * s)
}
impl Leute {
    /// Hidden behind a house one still sees the rim of the one who is chosen, and of both sides while the horn blows.
    /// In a fight six more draws for each piece of clothing are only spent on those whom something may hide.
    pub fn umreisse(&mut self, welt: &Welt, haeuser: &Haeuser, natur: &landschaft::Landschaft, auge: Vector3, gewaehlt: impl Fn(&regeln::Mensch) -> bool) {
        let horn = welt.alarm();
        #[cfg(werkzeug)]
        let horn = horn && !self.ohne_kampfumrisse;
        let mut verdeckt = false;
        if horn {
            let kaempft: Vec<&Mensch> =
                welt.leute.iter().filter(|m| m.tot().is_none() && m.drin.is_none() && (matches!(m.rolle, Rolle::Raeuber(_)) || welt.ist_wache(m))).collect();
            let kronen = &mut self.kronen;
            kronen.1 = kronen.1.wrapping_add(1);
            if kronen.1 % 60 == 1 && !kaempft.is_empty() {
                let mitte = [0, 1].map(|k| kaempft.iter().map(|m| m.ort[k]).sum::<f32>() / kaempft.len() as f32);
                let um = kaempft.iter().map(|m| regeln::abstand(m.ort, mitte)).fold(0., f32::max);
                kronen.0 = natur.kronen(welt, mitte, um + 50.);
            }
            for m in kaempft {
                let Some(f) = self.figuren.get_mut(&m.id) else { continue };
                if f.verdeckt.is_none() || (kronen.1 + m.id) % REIHUM == 0 {
                    // Up to the ankles nobody misses him.
                    let p = f.lage.map_or(f.jetzt, |l| l.0) + Vector3::UP * 0.3;
                    f.verdeckt = Some(haeuser.verdeckt(welt, p, auge) || im_wald(welt, &kronen.0, p, auge));
                }
                verdeckt |= f.verdeckt == Some(true);
            }
        }
        for m in &welt.leute {
            let Some(f) = self.figuren.get_mut(&m.id) else { continue };
            let soll = match m.rolle {
                // His ring surrounds the horse. An outline through the saddle would show the far boot.
                _ if f.pferd.is_some() => None,
                _ if m.tot().is_none() && gewaehlt(m) => Some(Rand::Gewaehlt),
                _ if !horn || m.tot().is_some() || m.drin.is_some() => None,
                Rolle::Raeuber(_) if !welt.ist_dieb(m) => Some(Rand::Feind),
                _ if welt.ist_wache(m) => Some(Rand::Unser),
                _ => None,
            };
            let soll = match soll {
                Some(Rand::Unser | Rand::Feind) if f.verdeckt != Some(true) => verdeckt.then_some(Rand::Offen),
                _ => soll,
            };
            // New clothes need it anew.
            if match (&f.rand, soll) {
                (None, None) => true,
                (Some((r, t)), Some(s)) => *r == s && *t == f.tracht,
                _ => false,
            } {
                continue;
            }
            let stoff = soll.and_then(|r| self.raender[r as usize].as_ref());
            let mut netze = getragen(&f.gestell);
            netze.extend([&f.ding, &f.ding2].map(|d| d.clone().upcast::<Node>()));
            for k in netze {
                if let Ok(mut k) = k.try_cast::<MeshInstance3D>() {
                    k.set_material_overlay(stoff);
                }
            }
            f.rand = soll.map(|r| (r, f.tracht.clone()));
        }
    }
}
