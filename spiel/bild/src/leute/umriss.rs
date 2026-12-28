//! The line round whoever is hidden behind a house.
use super::*;

/// The colour of the line around whoever is hidden.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Rand {
    Gewaehlt,
    Unser,
    Feind,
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
pub(super) fn raender() -> [Option<Gd<ShaderMaterial>>; 3] {
    let kampf = |farbe: Color| {
        let mut sicht = ShaderMaterial::new_gd();
        sicht.set_shader(&lade::<Shader>("res://shader/umriss_sicht.gdshader")?);
        sicht.set_render_priority(19);
        sicht.set_next_pass(&strich(farbe, 1.5, 15., -1000.)?);
        Some(sicht)
    };
    [lade::<ShaderMaterial>("res://shader/umriss.tres"), kampf(Color::from_rgb(0.36, 0.68, 1.)), kampf(Color::from_rgb(1., 0.2, 0.12))]
}
impl Leute {
    /// Hidden behind a house one still sees the rim of the one who is chosen, and of both sides while the horn blows.
    pub fn umreisse(&mut self, welt: &Welt, gewaehlt: impl Fn(&regeln::Mensch) -> bool) {
        let horn = welt.alarm();
        for m in &welt.leute {
            let Some(f) = self.figuren.get_mut(&m.id) else { continue };
            let soll = match m.rolle {
                _ if m.tot.is_none() && gewaehlt(m) => Some(Rand::Gewaehlt),
                _ if !horn || m.tot.is_some() || m.drin.is_some() => None,
                Rolle::Raeuber(_) if !welt.ist_dieb(m) => Some(Rand::Feind),
                _ if welt.ist_wache(m) => Some(Rand::Unser),
                _ => None,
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
