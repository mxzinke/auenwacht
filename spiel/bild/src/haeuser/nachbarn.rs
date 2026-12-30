//! The houses of the other lords. They go through the same cache as ours: the key says from which landscape they are,
//! and for a castle what it looks like. From far away a whole village is one mesh.
use super::*;
use regeln::bauen::Bau;
use regeln::herrschaft::{Herrschaft, wesen};
use std::sync::mpsc::Receiver;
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
    [(b.saat, 16), (plan, 4), (gemuet, 4), (b.stufe as u64, 4), (b.strich as u64, 4), (b.tuch as u64, 4), (b.fahne as u64, 8), (b.behang as u64, 8), (b.ohne_ring as u64, 4)]
        .iter()
        .rev()
        .fold(FREMD >> 56, |k, (wert, bits)| k << bits | wert & ((1 << bits) - 1))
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
            ohne_ring: nimm(4) > 0,
        }
    })
}
/// As the lord is, so are his walls.
fn gemuet(w: &wesen::Wesen) -> Gemuet {
    match w.ziel {
        _ if w.wagemut > 0.6 || w.kriegsart == wesen::Kriegsart::Belagerer && w.wagemut > 0.4 => Gemuet::Wehrhaft,
        wesen::Trachten::Ansehen | wesen::Trachten::Taler => Gemuet::Prunk,
        _ => Gemuet::Ruhig,
    }
}
/// What the castle of this lord looks like today.
pub fn burg_von(welt: &Welt, h: &Herrschaft, b: &Bau) -> Fremdburg {
    let nr = h.nr;
    // Whoever has won flies his own flag from the tower, and keeps it there if he stays.
    let unser = h.besiegt || h.vogtei.is_some();
    let eigene = crate::wappen::eigene(zimmerei::heraldik::Rottenzeichen::Wache);
    Fremdburg {
        plan: Burgplan::ALLE[welt.burgplan(nr) as usize].1,
        gemuet: gemuet(&h.wesen),
        stufe: h.buch.mauer.min(3),
        saat: b.saat & 0xffff,
        strich: h.platz.strich as u8,
        tuch: h.wappen.tuch[0],
        fahne: if unser { eigene } else { crate::wappen::fahne(nr) },
        behang: crate::wappen::behang(nr),
        // Its wall is made of pieces of its own, so that one can break them.
        ohne_ring: h.dorf.bauten.iter().any(|b| b.wehr.is_some()),
    }
}
/// The key of one of their houses that others may share. Walls have their own, see `Plan`.
pub(super) fn hausschluessel(welt: &Welt, h: &Herrschaft, b: &Bau) -> u64 {
    if b.art == Art::Burg { burgschluessel(&burg_von(welt, h, b)) } else { b.saat % 8 + dort(h.platz.strich as u8) }
}
/// A house of ours or of another lord.
pub fn haus(welt: &Welt, id: u32) -> Option<&Bau> {
    welt.bau(id).or_else(|| welt.fremder_bau(id).map(|b| b.1))
}
/// So near the eye has to be to a village for one to see its hens.
const VIEH: f32 = 150.;
/// Ours, and the houses of a village one stands before. Its walls and its castle are no home for a beast.
pub fn mit_vieh(welt: &Welt) -> impl Iterator<Item = &Bau> + Clone {
    let nah = |h: &&Herrschaft| welt.herrschaften.schaut.is_some_and(|o| regeln::abstand(o, h.platz.ort) < VIEH);
    welt.bauten.iter().chain(welt.herrschaften.liste.iter().filter(nah).flat_map(|h| &h.dorf.bauten).filter(|b| b.wehr.is_none()))
}
/// Whose wall this is, if it is not ours, and which castle it belongs to.
pub fn herr_der_mauer<'a>(welt: &'a Welt, b: &Bau) -> Option<(&'a Herrschaft, regeln::herrschaft::burgplan::Burgplan)> {
    let h = welt.herrschaften.liste.iter().find(|h| h.dorf.bauten.iter().any(|x| x.id == b.id))?;
    Some((h, h.dorf.bauten[0].burg?.plan))
}
/// Ours and theirs.
pub fn alle(welt: &Welt) -> impl Iterator<Item = &Bau> + Clone {
    welt.bauten.iter().chain(welt.herrschaften.liste.iter().flat_map(|h| &h.dorf.bauten))
}

/// So near the eye has to come before every house stands there by itself, and so far it goes before they are one again. From the castle, in metres.
const EINZELN: f32 = 250.;
const ZUSAMMEN: f32 = 300.;
/// A village as one sees it from far away.
#[derive(Default)]
pub(super) struct Dorf {
    /// The eye is near: its houses are put up one by one.
    pub(super) nah: bool,
    /// What the mesh shows, and what the workshop is making.
    stand: u64,
    kommt: Option<(u64, Receiver<Vec<Rohflaeche>>)>,
    netz: Option<Gd<MeshInstance3D>>,
    licht: f32,
}
/// One of their houses as the workshop needs it.
enum Stueck {
    Burg(Fremdburg),
    Haus(zimmerei::Art, u64, u8),
    Mauer(Box<zimmerei::Wehrbau>, u8),
}
impl Stueck {
    fn baue(&self) -> Vec<zimmerei::Netz> {
        match self {
            Stueck::Burg(b) => b.baue().fern,
            Stueck::Haus(art, los, strich) => zimmerei::baue_dort(*art, *los, *strich).fern,
            Stueck::Mauer(g, strich) => g.baue_dort(Some(*strich)).fern,
        }
    }
}
/// Where a house of theirs stands.
pub(super) fn hauslage(welt: &Welt, b: &Bau) -> Transform3D {
    lage(b.ort, if b.wehr.is_some() { crate::wehr::fuss(welt, b) } else { boden(welt, b.art, b.ort, b.dreh) }, b.dreh)
}
/// Fields lie on the ground, and nobody sees a fence from there.
fn von_fern(h: &Herrschaft) -> impl Iterator<Item = &Bau> {
    h.dorf.bauten.iter().filter(|b| !matches!(b.art, Art::Acker | Art::Weide) && zart(b.art).is_some())
}
/// What stands in a village, where, and how much of it already.
fn stuecke(welt: &Welt, h: &Herrschaft, burg: &Bau) -> Vec<(Stueck, Transform3D, f32)> {
    let null = hauslage(welt, burg).affine_inverse();
    let strich = h.platz.strich as u8;
    von_fern(h)
        .map(|b| {
            let s = match b.art {
                Art::Burg => Stueck::Burg(burg_von(welt, h, b)),
                _ if b.wehr.is_some() => Stueck::Mauer(Box::new(crate::wehr::gestalt(welt, b, b.stufe)), strich),
                _ => Stueck::Haus(zart(b.art).unwrap(), b.saat % 8 * 7919 + b.art as u64, strich),
            };
            (s, null * hauslage(welt, b), if b.wehr.is_some() { 1. } else { (b.fortschritt() * 5.).floor() / 5. })
        })
        .collect()
}
/// All of a village in one, in the frame of its castle.
fn zusammengelegt(stuecke: Vec<(Stueck, Transform3D, f32)>) -> Vec<Rohflaeche> {
    let mut alle = vec![];
    for (s, t, steht) in stuecke {
        landschaft::atem::atme();
        for mut n in s.baue() {
            if steht < 1. {
                n.index = n.index.chunks_exact(3).filter(|d| n.folge[d[0] as usize] <= steht).flatten().copied().collect();
                n.folge.iter_mut().for_each(|f| *f = 0.);
            }
            n.ort.iter_mut().for_each(|p| *p = (t * Vector3::from_array(*p)).to_array());
            n.normale.iter_mut().for_each(|p| *p = (t.basis * Vector3::from_array(*p)).to_array());
            alle.push(n);
        }
    }
    rohnetz(&alle)
}
impl Dorf {
    pub(super) fn weg(self) {
        if let Some(mut n) = self.netz {
            n.queue_free();
        }
    }
}
impl Haeuser {
    /// Which villages the eye is near to, their arms on the cloths, and each of the others as one mesh.
    pub(super) fn doerfer_zeigen(&mut self, welt: &Welt, abend: f32) {
        let liste = &welt.herrschaften.liste;
        while self.doerfer.len() > liste.len() {
            self.doerfer.pop().unwrap().weg();
        }
        self.doerfer.resize_with(liste.len(), Dorf::default);
        let wappen: Vec<_> = liste.iter().map(|h| crate::wappen::von(&h.wappen)).collect();
        if wappen != self.wappen {
            crate::wappen::aufziehen(&wappen, &self.stoffe);
            self.wappen = wappen;
        }
        for (d, h) in self.doerfer.iter_mut().zip(liste) {
            let Some(burg) = h.dorf.bauten.first() else { continue };
            let weit = self.auge.distance_to(Vector3::new(h.platz.ort[0], welt.land.y(h.platz.ort), h.platz.ort[1]));
            d.nah = weit < if d.nah { ZUSAMMEN } else { EINZELN };
            let stand = {
                use std::hash::{Hash, Hasher};
                let mut s = std::hash::DefaultHasher::new();
                welt.saat.hash(&mut s);
                for b in von_fern(h) {
                    // What is just being built is seen to grow in five steps.
                    (b.id, b.stufe, (b.fortschritt() * 5.) as u8, b.ort.map(f32::to_bits)).hash(&mut s);
                }
                burgschluessel(&burg_von(welt, h, burg)).hash(&mut s);
                s.finish() | 1
            };
            if let Some(roh) = d.kommt.as_ref().and_then(|k| k.1.try_recv().ok()) {
                let (was, _) = d.kommt.take().unwrap();
                let mut m = MeshInstance3D::new_alloc();
                m.set_mesh(&einsetzen(&roh, &self.stoffe));
                m.set_cast_shadows_setting(Wurf::OFF);
                m.set_transform(hauslage(welt, burg));
                self.wurzel.add_child(&m);
                if let Some(mut alt) = d.netz.replace(m) {
                    alt.queue_free();
                }
                (d.stand, d.licht) = (was, -1.);
            }
            if d.stand != stand && d.kommt.is_none() {
                let stuecke = stuecke(welt, h, burg);
                let (hin, her) = std::sync::mpsc::channel();
                std::thread::spawn(move || hin.send(zusammengelegt(stuecke)));
                d.kommt = Some((stand, her));
            }
            let Some(netz) = &mut d.netz else { continue };
            // It stays until the last of the houses it stands for is there.
            let zeigen = !d.nah || !h.dorf.bauten.iter().filter(|b| zart(b.art).is_some()).all(|b| self.alle.contains_key(&b.id));
            if netz.is_visible() != zeigen {
                netz.set_visible(zeigen);
            }
            let licht = if h.buch.einwohner > 0. { abend * 0.7 } else { 0. };
            if (licht - d.licht).abs() > 0.02 {
                d.licht = licht;
                netz.set_instance_shader_parameter("licht", &licht.to_variant());
            }
        }
    }
    /// Ours, and those of the villages the eye is near to that have a yard: there one sees what stands around the houses.
    pub fn mit_hof<'a>(&self, welt: &'a Welt) -> impl Iterator<Item = &'a Bau> + use<'a> {
        let nah: Vec<bool> = self.doerfer.iter().map(|d| d.nah).collect();
        let dort = welt.herrschaften.liste.iter().zip(nah).filter(|x| x.1).flat_map(|(h, _)| &h.dorf.bauten);
        welt.bauten.iter().chain(dort.filter(|b| b.wehr.is_none() && b.art != Art::Burg))
    }
    /// How many surfaces the villages of the others are made of right now, for a trace.
    pub fn doerfer_zaehlen(&self) -> String {
        let von = |nr: usize| self.alle.values().filter(move |h| h.von == Some(nr as u8));
        let flaechen = |f: &Form| [f.nah.get_surface_count(), f.fern.get_surface_count()];
        let zeile = |(nr, d): (usize, &Dorf)| {
            let [nah, fern] = von(nr).map(|h| flaechen(&h.plan)).fold([0; 2], |a, b| [a[0] + b[0], a[1] + b[1]]);
            let ganz = d.netz.as_ref().and_then(|n| n.get_mesh()).map_or(0, |m| m.get_surface_count());
            format!("{nr}: {} Häuser, nah {nah}, fern {fern}, als Ganzes {ganz}{}", von(nr).count(), if d.nah { ", einzeln" } else { "" })
        };
        self.doerfer.iter().enumerate().map(zeile).collect::<Vec<_>>().join(" | ")
    }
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
                let b = Fremdburg {
                    plan,
                    gemuet: GEMUETER[i % 3],
                    stufe,
                    saat: 65_535 - i as u64,
                    strich: 9 - i as u8,
                    tuch: i as u8,
                    fahne: 2 * i as u8,
                    behang: 2 * i as u8 + 1,
                    ohne_ring: i % 2 == 0,
                };
                assert_eq!(burg(burgschluessel(&b)), Some(b));
            }
        }
        assert!((0..20).all(|stufe| burg(stufe).is_none()));
    }
    /// The villages of a wide land, from far away: everything of them can be drawn, each in few pieces.
    #[test]
    fn ferne_doerfer_sind_aus_einem_guss() {
        let mut w = Welt::gross(5003);
        w.sitze_beziehen(false);
        assert!(!w.herrschaften.liste.is_empty());
        for h in &w.herrschaften.liste {
            let burg = &h.dorf.bauten[0];
            assert_eq!(burg.art, Art::Burg);
            let v = stuecke(&w, h, burg);
            let (zahl, anfang) = (v.len(), std::time::Instant::now());
            assert!(v.iter().all(|s| s.1.is_finite()), "{}", h.name);
            let roh = zusammengelegt(v);
            let ecken: usize = roh.iter().map(|f| f.dreiecke()).sum();
            println!(
                "DORF {} {:?} {:?} Mauer {}: {zahl} Bauten, {} Flächen, {ecken} Dreiecke, {:.0?}",
                h.name,
                h.platz.strich,
                burg_von(&w, h, burg).plan,
                h.buch.mauer,
                roh.len(),
                anfang.elapsed()
            );
            assert!(roh.len() <= 4 && ecken < 160_000, "{}", h.name);
        }
        let plaene: std::collections::HashSet<_> = w.herrschaften.liste.iter().map(|h| burg_von(&w, h, &h.dorf.bauten[0]).plan).collect();
        assert_eq!(plaene.len(), w.herrschaften.liste.len());
    }
    #[test]
    fn landstrich_und_dachrand_stoeren_sich_nicht() {
        // Neither the seed nor a narrow roof gets into its way.
        assert!((0..10).all(|s| strich(schluessel(Art::Wohnhaus, 7 + (0xffff_ffff << 8) + dort(s)).1) == Some(s)));
        assert_eq!(strich(7 + (0xffff_ffff << 8)), None);
    }
}
