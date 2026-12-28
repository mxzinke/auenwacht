//! The houses of the other lords. They go through the same cache as ours: the key says from which landscape they are,
//! and for a castle what it looks like.
use super::*;
use zimmerei::{Burgplan, Fremdburg, Gemuet};

/// Above the reach of the roof, see `packe`.
const STRICH: u32 = 48;
const FREMD: u64 = 1 << 63;
const GEMUETER: [Gemuet; 3] = [Gemuet::Ruhig, Gemuet::Wehrhaft, Gemuet::Prunk];

/// What the key of a house has on top in this landscape.
pub fn dort(strich: u8) -> u64 {
    (strich as u64 % 10 + 1) << STRICH
}
pub(super) fn strich(saat: u64) -> Option<u8> {
    (saat >> STRICH & 15).checked_sub(1).map(|s| s as u8)
}
/// The key of a foreign castle for `Art::Burg`. Of its seed the lowest 16 bits count.
pub fn burgschluessel(b: &Fremdburg) -> u64 {
    let plan = Burgplan::ALLE.iter().position(|p| p.1 == b.plan).unwrap_or(0) as u64;
    let gemuet = GEMUETER.iter().position(|g| *g == b.gemuet).unwrap_or(0) as u64;
    [(b.saat, 16), (plan, 4), (gemuet, 4), (b.stufe as u64, 4), (b.strich as u64, 4), (b.tuch as u64, 4), (b.fahne as u64, 8), (b.behang as u64, 8)]
        .iter()
        .rev()
        .fold(FREMD >> 52, |k, (wert, bits)| k << bits | wert & ((1 << bits) - 1))
}
pub(super) fn burg(schluessel: u64) -> Option<Fremdburg> {
    (schluessel & FREMD > 0).then(|| {
        let mut k = schluessel;
        let mut nimm = |bits: u32| {
            let wert = k & ((1 << bits) - 1);
            k >>= bits;
            wert
        };
        Fremdburg {
            saat: nimm(16),
            plan: Burgplan::ALLE[nimm(4) as usize % 5].1,
            gemuet: GEMUETER[nimm(4) as usize % 3],
            stufe: nimm(4) as u8,
            strich: nimm(4) as u8,
            tuch: nimm(4) as u8,
            fahne: nimm(8) as u8,
            behang: nimm(8) as u8,
        }
    })
}
impl Haeuser {
    /// One of their buildings for a trace, at once, with as much light in the windows as there is now, and how many surfaces it has near and far.
    pub fn muster(&mut self, art: Art, schluessel: u64, licht: f32) -> Option<(Gd<Node3D>, [i32; 2])> {
        let f = self.form(art, schluessel, true)?;
        let mut k = Node3D::new_alloc();
        for mut m in huelle(&mut k, &f, if art == Art::Burg { BURGBRAND } else { brand(schluessel as u32 & 7) }) {
            m.set_instance_shader_parameter("licht", &licht.to_variant());
            m.set_instance_shader_parameter("laterne", &licht.to_variant());
        }
        for (mesh, ort, _) in &f.dreht {
            let mut m = MeshInstance3D::new_alloc();
            m.set_mesh(mesh);
            m.set_position(*ort);
            sicht(&m, 0., 260.);
            k.add_child(&m);
        }
        Some((k, [&f.nah, &f.fern].map(|m| m.get_surface_count())))
    }
}

#[cfg(test)]
mod proben {
    use super::*;
    #[test]
    fn der_schluessel_sagt_alles() {
        for (i, (_, plan)) in Burgplan::ALLE.into_iter().enumerate() {
            for stufe in 0..4 {
                let b =
                    Fremdburg { plan, gemuet: GEMUETER[i % 3], stufe, saat: 65_535 - i as u64, strich: 9 - i as u8, tuch: i as u8, fahne: 2 * i as u8, behang: 2 * i as u8 + 1 };
                assert_eq!(burg(burgschluessel(&b)), Some(b));
            }
        }
        assert!((0..20).all(|stufe| burg(stufe).is_none()));
        // Neither the seed nor a narrow roof gets into its way.
        assert!((0..10).all(|s| strich(schluessel(Art::Wohnhaus, 7 + (0xffff_ffff << 8) + dort(s)).1) == Some(s)));
        assert_eq!(strich(7 + (0xffff_ffff << 8)), None);
    }
}
