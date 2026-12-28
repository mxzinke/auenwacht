//! The cornfields: upright stalks with ears, stubble behind the reaper.
//! A field is planted once. Growth, colour and how far it is cut are numbers for the shader, so nothing jumps.
use crate::{
    boden::{Aenderung, Boden},
    form::{feld, karte, radial},
    karte::{Gegend, Kacheln},
    netz::Netz,
    stoff,
    wald::ort,
};
use godot::{
    classes::{ArrayMesh, MultiMesh, MultiMeshInstance3D, geometry_instance_3d::ShadowCastingSetting as Wurf, multi_mesh::TransformFormat},
    prelude::*,
};
use regeln::{
    Art, Bau, Haltung, Land, Welt, Zufall,
    bauen::{BAHN, FELD, MAHD, SCHWAD},
};
use std::f32::consts::{PI, TAU};

/// Between two rows, and between two tufts in a row.
const REIHE: f32 = 0.44;
const BUESCHEL: f32 = 0.36;
/// From here on the cards alone carry the field. By then a stalk is thinner than a pixel.
const NAH: f32 = 34.;
const FERN: f32 = 150.;
/// Stalks are planted in squares this wide. The shader has sunk all of them at `NAH`, so a square further off need not be drawn.
const BEET: f32 = 5.;

/// What the shader has to know of a field.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Stand {
    hoch: f32,
    gold: f32,
    /// Metres of the reapers' way that are cut, and that are dug over again.
    schnitt: f32,
    grube: f32,
}
struct Feld {
    id: u32,
    ort: [f32; 2],
    teile: Vec<Teil>,
    ist: Stand,
    kacheln: Kacheln,
    /// Alive in the picture before this one.
    da: bool,
}
/// A piece of a field that is drawn or left out as a whole, and which of the tufts stand in it.
struct Teil {
    form: usize,
    knoten: Gd<MultiMeshInstance3D>,
    satz: Gd<MultiMesh>,
    wer: Vec<usize>,
}
pub struct Korn {
    wurzel: Gd<Node3D>,
    formen: Vec<Gd<ArrayMesh>>,
    felder: Vec<Feld>,
}

/// Parts of a stalk, for the shader.
const HALM: f32 = 0.;
const AEHRE: f32 = 1.;
const BLATT: f32 = 2.;
const GRANNE: f32 = 3.;
const STOPPEL: f32 = 4.;
/// Where the ear begins.
const HALS: f32 = 0.8;

fn halme() -> Netz {
    let mut n = Netz::default();
    let mut z = Zufall(0x6b0b);
    let y = Vector3::UP;
    for i in 0..12 {
        let fuss = Vector3::new((i % 4) as f32 * 0.11 - 0.165 + z.zwischen(-0.045, 0.045), 0., (i / 4) as f32 * 0.12 - 0.12 + z.zwischen(-0.05, 0.05));
        let wurzel = Vector2::new(fuss.x, fuss.z);
        let d = radial(z.zahl() * TAU);
        let quer = radial(z.zahl() * TAU);
        let k = z.zwischen(0.86, 1.10);
        let ton = z.zwischen(0.80, 1.16);
        let farbe = |t: f32| Color::from_rgba(ton, ton * 0.99, ton * 0.94, t);
        // The ear nods a little to its own side. Alpha is the height, in parts of the grown stalk.
        let hals = fuss + (y * HALS + d * 0.05) * k;
        let kante = |n: &mut Netz, p: Vector3, nn: Vector3, teil: f32, t: f32| n.ecke(p, nn, farbe(t), Vector2::new(teil, HALS * k), wurzel);
        let a = kante(&mut n, fuss + (y * 0.12) * k - quer * 0.009, y, HALM, 0.);
        kante(&mut n, fuss + (y * 0.12) * k + quer * 0.009, y, HALM, 0.);
        kante(&mut n, hals + quer * 0.006, y, HALM, HALS);
        kante(&mut n, hals - quer * 0.006, y, HALM, HALS);
        n.viereck(a, a + 1, a + 2, a + 3);
        let achse = (y + d * z.zwischen(0.05, 0.38)).normalized();
        let u = achse.cross(quer).normalized();
        let v = achse.cross(u);
        let lang = z.zwischen(0.18, 0.25);
        // Two rings, so that it is a full ear and no diamond.
        let ab = kante(&mut n, hals - achse * 0.01, (y - achse * 0.5).normalized(), AEHRE, HALS);
        for (t, r) in [(0.22, 0.023), (0.66, 0.019)] {
            for j in 0..3 {
                let (s, c) = (j as f32 * TAU / 3. + t).sin_cos();
                let r3 = u * c + v * s;
                kante(&mut n, hals + achse * lang * t + r3 * r, (r3 + y * 0.35).normalized(), AEHRE, HALS + 0.2 * t);
            }
        }
        let spitze = kante(&mut n, hals + achse * lang, achse, AEHRE, 1.);
        for j in 0..3 {
            let (p, q) = (j, (j + 1) % 3);
            n.dreieck(ab, ab + 1 + p, ab + 1 + q);
            n.viereck(ab + 1 + p, ab + 4 + p, ab + 4 + q, ab + 1 + q);
            n.dreieck(ab + 4 + p, spitze, ab + 4 + q);
        }
        // The beard: two long awns a stalk.
        for r in [-1., 1.] {
            let b = hals + achse * lang * 0.45;
            let e = b + achse * 0.25 + u * r * 0.045;
            let g = kante(&mut n, b - v * 0.0035, y, GRANNE, HALS + 0.1);
            kante(&mut n, b + v * 0.0035, y, GRANNE, HALS + 0.1);
            kante(&mut n, e, y, GRANNE, 1.);
            n.dreieck(g, g + 1, g + 2);
        }
        if i % 3 == 0 {
            let (h, w) = (z.zwischen(0.30, 0.52) * k, radial(z.zahl() * TAU));
            let q = w.cross(y) * 0.017;
            let p = fuss + y * h;
            let g = kante(&mut n, p - q * 0.5, y, BLATT, h);
            kante(&mut n, p + q * 0.5, y, BLATT, h);
            kante(&mut n, p + w * 0.13 + y * 0.19 + q, y, BLATT, h + 0.19);
            kante(&mut n, p + w * 0.13 + y * 0.19 - q, y, BLATT, h + 0.19);
            kante(&mut n, p + w * 0.31 + y * 0.13, y, BLATT, h + 0.13);
            n.viereck(g, g + 1, g + 2, g + 3);
            n.dreieck(g + 3, g + 2, g + 4);
        }
    }
    n
}
/// The body of the field: upright cards, along the row and across it.
fn waende() -> Netz {
    let mut n = Netz::default();
    let y = Vector3::UP;
    for (a, x, breit) in [(0.12, 0.05, 0.50), (1.45, -0.03, 0.56), (2.45, 0.02, 0.50)] {
        let d = radial(a);
        karte(&mut n, feld::AEHREN, y * 0.5 + d.cross(y) * x, d * breit, y * 1.0 + d.cross(y) * 0.05, y, Color::from_rgba(1., 1., 1., 1.));
    }
    n
}
/// Cut stalks, a hand high, and the straw that fell between them.
fn stoppeln() -> Netz {
    let mut n = Netz::default();
    let mut z = Zufall(0x570b);
    let y = Vector3::UP;
    for i in 0..18 {
        let ton = z.zwischen(0.78, 1.18);
        let farbe = |t: f32| Color::from_rgba(ton, ton, ton * 0.95, t);
        let p = Vector3::new(z.zwischen(-0.085, 0.085), 0., z.zwischen(-0.18, 0.18));
        let quer = radial(z.zahl() * TAU);
        if i < 12 {
            let h = z.zwischen(0.10, 0.17);
            let oben = p + y * h + radial(z.zahl() * TAU) * 0.02;
            let a = n.punkt(p - quer * 0.015, y, farbe(0.), Vector2::new(STOPPEL, 0.));
            n.punkt(p + quer * 0.015, y, farbe(0.), Vector2::new(STOPPEL, 0.));
            n.punkt(oben + quer * 0.015, y, farbe(1.), Vector2::new(STOPPEL, 0.));
            n.punkt(oben - quer * 0.015, y, farbe(1.), Vector2::new(STOPPEL, 0.));
            n.viereck(a, a + 1, a + 2, a + 3);
        } else {
            let p = Vector3::new(z.zwischen(-0.22, 0.22), z.zwischen(0.02, 0.05), p.z);
            let (l, b) = (quer * z.zwischen(0.09, 0.19), quer.cross(y) * 0.012);
            let a = n.punkt(p - l - b, y, farbe(0.8), Vector2::new(STOPPEL, 0.));
            n.punkt(p - l + b, y, farbe(0.8), Vector2::new(STOPPEL, 0.));
            n.punkt(p + l + b + y * 0.02, y, farbe(1.), Vector2::new(STOPPEL, 0.));
            n.punkt(p + l - b + y * 0.02, y, farbe(1.), Vector2::new(STOPPEL, 0.));
            n.viereck(a, a + 1, a + 2, a + 3);
        }
    }
    n
}

/// Every tuft with its place on the reapers' way: where it stands, and that way in metres.
fn bueschel(b: &Bau) -> Vec<([f32; 2], f32)> {
    let mut z = Zufall(0xfeba30143172 ^ b.saat);
    let mut alle = vec![];
    let (reihen, zahl) = ((2. * FELD[0] / REIHE) as usize, (2. * FELD[1] / BUESCHEL) as usize);
    for i in 0..reihen {
        let x = (i as f32 + 0.5) * 2. * FELD[0] / reihen as f32 - FELD[0];
        let bahn = ((x + FELD[0]) / SCHWAD).floor();
        for j in 0..zahl {
            let v = (j as f32 + 0.3 + 0.4 * (i % 2) as f32) * 2. * FELD[1] / zahl as f32 - FELD[1] + z.zwischen(-0.09, 0.09);
            let s = bahn * BAHN + BAHN / 2. + if bahn as i32 % 2 == 0 { v } else { -v };
            alle.push((b.welt([x + z.zwischen(-0.05, 0.05), v]), s));
        }
    }
    alle
}
/// Sixteen numbers for every tuft.
fn puffer(b: &Bau, land: &Land, mitte: Vector3) -> Vec<f32> {
    let mut z = Zufall(0x51 ^ b.saat);
    let mut daten = Vec::new();
    for (p, s) in bueschel(b) {
        let o = ort(land, p) - mitte;
        // Turned by half a circle now and then, so that no tuft repeats beside itself.
        let dreh = b.dreh + if z.zahl() < 0.5 { PI } else { 0. } + z.zwischen(-0.16, 0.16);
        let k = Basis::from_axis_angle(Vector3::UP, dreh);
        for j in 0..3 {
            daten.extend(k.rows[j].to_array());
            daten.push(o.to_array()[j]);
        }
        daten.extend([s, z.zahl(), z.zahl(), 0.]);
    }
    daten
}
fn auswahl(daten: &[f32], wer: &[usize]) -> PackedFloat32Array {
    wer.iter().flat_map(|i| daten[i * 16..][..16].iter().copied()).collect()
}
fn beete(daten: &[f32]) -> Vec<Vec<usize>> {
    let mut m: std::collections::BTreeMap<[i32; 2], Vec<usize>> = Default::default();
    for (i, d) in daten.chunks_exact(16).enumerate() {
        m.entry([d[3], d[11]].map(|x| (x / BEET).floor() as i32)).or_default().push(i);
    }
    m.into_values().collect()
}

/// The edge of the stubble goes with the one who digs it in.
fn umbruch(w: &Welt, b: &Bau, ist: Option<&Stand>) -> f32 {
    let hier = w.leute.iter().filter(|m| m.haltung == Haltung::Graben && b.drin(m.ort, 0.4)).map(|m| b.mahd_bei(m.ort) + 0.9).fold(b.umbruch(), f32::max);
    if hier < MAHD { hier.max(ist.map_or(0., |i| i.grube.min(MAHD - 0.1))) } else { MAHD }
}
fn soll(w: &Welt, b: &Bau, ist: Option<&Stand>) -> Stand {
    if w.bau(b.id).is_none() {
        return nebenan(w.jahresgang());
    }
    let voll = |wuchs: f32| ((wuchs - 0.24) / 0.76).clamp(0., 1.);
    let jahr = w.jahresgang();
    let stoppeln = b.reif == 0 && b.garben > 0;
    let gold = if b.reif > 0 || stoppeln {
        1.
    } else if (0.2..0.5).contains(&jahr) {
        0.72 * ((jahr - 0.24) / 0.13).clamp(0., 1.)
    } else {
        0.
    };
    if stoppeln {
        return Stand { hoch: ist.map_or(1., |i| i.hoch), gold, schnitt: MAHD + 4., grube: umbruch(w, b, ist) };
    }
    if b.reif == 0 {
        return Stand { hoch: voll(b.wuchs), gold, schnitt: -2., grube: MAHD * 1.1 };
    }
    // What was there before the first cut, for the rules count the sheaves down in the height.
    let hoch = voll(b.wuchs + (b.ernte() - b.reif) as f32 / 30.);
    let (von, bis) = b.schnitt();
    let mut schnitt = if von > 0. { von } else { -2. };
    for m in w.leute.iter().filter(|m| m.haltung == Haltung::Sicheln && b.drin(m.ort, 0.4)) {
        let hier = b.mahd_bei(m.ort) + 0.35 + 1.1 * (m.seit / 7.).min(1.);
        schnitt = schnitt.max(hier.clamp(von, bis));
    }
    // Who ties has cut all of it.
    if w.leute.iter().any(|m| m.haltung == Haltung::Binden && b.drin(m.ort, 0.4)) {
        schnitt = bis;
    }
    // Between two steps of the reaper the edge stays where it is.
    if let Some(i) = ist {
        schnitt = schnitt.max(i.schnitt.min(bis));
    }
    Stand { hoch, gold, schnitt, grube: -4. }
}
/// On the fields of the others it stands as it does everywhere at this time of the year: up in spring, cut in autumn.
fn nebenan(jahr: f32) -> Stand {
    let hoch = if jahr < 0.5 { (jahr / 0.24).clamp(0.05, 1.) } else { 1. };
    let gold = ((jahr - 0.24) / 0.2).clamp(0., 1.);
    match jahr {
        _ if jahr < 0.52 => Stand { hoch, gold, schnitt: -2., grube: MAHD * 1.1 },
        _ if jahr < 0.74 => Stand { hoch, gold, schnitt: MAHD + 4., grube: 0. },
        _ => Stand { hoch: 0., gold: 0., schnitt: -2., grube: MAHD * 1.1 },
    }
}
/// Never faster than the eye can follow, and never late by more than a few seconds.
fn naeher(ist: f32, soll: f32, rate: f32, dt: f32) -> f32 {
    let d = soll - ist;
    let r = rate.max(d.abs() * 0.6) * dt;
    ist + d.clamp(-r, r)
}

impl Korn {
    pub fn neu(eltern: &mut Gd<Node3D>, boden: &Boden) -> Self {
        let mut halm = stoff("korn", &[]);
        boden.binde(&mut halm);
        halm.set_shader_parameter("reicht", &NAH.to_variant());
        let mut stoppel = stoff("korn", &[]);
        boden.binde(&mut stoppel);
        stoppel.set_shader_parameter("reicht", &90f32.to_variant());
        let mut wand = stoff("aehren", &["blatt"]);
        boden.binde(&mut wand);
        wand.set_shader_parameter("reicht", &FERN.to_variant());
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Korn");
        eltern.add_child(&wurzel);
        Self { wurzel, formen: vec![waende().fertig(&wand), halme().fertig(&halm), stoppeln().fertig(&stoppel)], felder: vec![] }
    }
    fn saeen(&mut self, b: &Bau, land: &Land) -> Feld {
        let mitte = ort(land, b.ort);
        let daten = puffer(b, land, mitte);
        let mut teile = vec![];
        for (form, bis) in [FERN, NAH, 90.].into_iter().enumerate() {
            // The field is as wide as it is, its last corner must be out of reach too.
            let (stuecke, bis) = if form == 1 { (beete(&daten), bis + BEET * 0.75) } else { (vec![(0..daten.len() / 16).collect()], bis + 10.) };
            for wer in stuecke {
                let mut m = MultiMesh::new_gd();
                m.set_transform_format(TransformFormat::TRANSFORM_3D);
                m.set_use_custom_data(true);
                m.set_mesh(&self.formen[form]);
                m.set_instance_count(wer.len() as i32);
                m.set_buffer(&auswahl(&daten, &wer));
                let mut k = MultiMeshInstance3D::new_alloc();
                k.set_multimesh(&m);
                k.set_position(mitte);
                k.set_visibility_range_end(bis);
                k.set_cast_shadows_setting(Wurf::OFF);
                self.wurzel.add_child(&k);
                teile.push(Teil { form, knoten: k, satz: m, wer });
            }
        }
        let kacheln = bueschel(b).iter().filter_map(|t| Gegend::von(land).kachel(t.0)).collect();
        Feld { id: b.id, ort: b.ort, teile, ist: Stand { hoch: 0., gold: 0., schnitt: 0., grube: 0. }, kacheln, da: false }
    }
    pub fn zeige(&mut self, w: &Welt, ebnen: Option<&Aenderung>, dt: f32) {
        self.felder.retain_mut(|f| {
            let da = w.bauten.iter().chain(w.fremde_bauten()).any(|b| b.id == f.id && b.ort == f.ort && b.fertig());
            if !da {
                f.teile.iter_mut().for_each(|t| t.knoten.queue_free());
            }
            da
        });
        for b in w.bauten.iter().chain(w.fremde_bauten()).filter(|b| b.art == Art::Acker && b.fertig()) {
            let i = self.felder.iter().position(|f| f.id == b.id).unwrap_or_else(|| {
                let f = self.saeen(b, &w.land);
                self.felder.push(f);
                self.felder.len() - 1
            });
            let f = &mut self.felder[i];
            if ebnen.is_some_and(|a| !a.kacheln.is_disjoint(&f.kacheln)) {
                let daten = puffer(b, &w.land, f.teile[0].knoten.get_position());
                f.teile.iter_mut().for_each(|t| t.satz.set_buffer(&auswahl(&daten, &t.wer)));
            }
            let ziel = soll(w, b, f.da.then_some(&f.ist));
            let alt = f.ist;
            // Another year: what is cut comes up from nothing, so nobody sees the edge go back.
            let sprung = !f.da || ziel.schnitt < f.ist.schnitt - 1.;
            f.ist = if sprung {
                Stand { hoch: if f.da { ziel.hoch.min(0.1) } else { ziel.hoch }, ..ziel }
            } else {
                Stand {
                    hoch: naeher(f.ist.hoch, ziel.hoch, 0.04, dt),
                    gold: naeher(f.ist.gold, ziel.gold, 0.06, dt),
                    schnitt: naeher(f.ist.schnitt, ziel.schnitt, 0.7, dt),
                    grube: naeher(f.ist.grube, ziel.grube, 0.9, dt).min(f.ist.grube + 1.6 * dt),
                }
            };
            if !f.da || f.ist != alt {
                let s = f.ist;
                let wert = Vector4::new(s.hoch, s.gold, s.schnitt, s.grube).to_variant();
                let steht = s.hoch > 0.004 && s.schnitt < MAHD + 3.;
                for t in &mut f.teile {
                    t.knoten.set_instance_shader_parameter("stand", &wert);
                    t.knoten.set_visible([steht, steht, s.schnitt > -0.5 && s.grube < MAHD][t.form]);
                }
            }
            f.da = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn feld() -> (Welt, u32) {
        let mut w = Welt::neu(3);
        let id = w.stelle_hin(Art::Acker, [40., 10.], 0.7);
        let b = w.bau_mut(id).unwrap();
        (b.fortschritt, b.wuchs, b.reif, b.garben) = (1., 1., 25, 25);
        (w, id)
    }
    #[test]
    fn der_weg_der_schnitter_trifft_jedes_bueschel() {
        let (w, id) = feld();
        let b = w.bau(id).unwrap();
        for (p, s) in bueschel(b) {
            assert!((b.mahd_bei(p) - s).abs() < 0.01, "{p:?}");
            assert!((0. ..=MAHD).contains(&s));
        }
        for i in 1..70 {
            let (o, _) = b.mahd(i as f32 * MAHD / 70.);
            assert!((b.mahd_bei(o) - (i as f32 * MAHD / 70.)).abs() < 0.31);
        }
    }
    #[test]
    fn die_kante_geht_nur_vorwaerts() {
        let (mut w, id) = feld();
        let (mut alt, mut hoch) = (soll(&w, w.bau(id).unwrap(), None), None);
        for reif in (0..25).rev() {
            let b = w.bau_mut(id).unwrap();
            b.reif = reif;
            b.wuchs = if reif == 0 { 0.02 } else { b.wuchs - 1. / 30. };
            let neu = soll(&w, w.bau(id).unwrap(), Some(&alt));
            assert!(neu.schnitt > alt.schnitt);
            if reif > 0 {
                assert!((neu.hoch - *hoch.get_or_insert(neu.hoch)).abs() < 1e-3, "the standing corn keeps its height");
            }
            alt = neu;
        }
        assert!(alt.schnitt > MAHD);
    }
    #[test]
    fn jedes_bueschel_steht_in_einem_beet() {
        let (w, id) = feld();
        let b = w.bau(id).unwrap();
        let daten = puffer(b, &w.land, ort(&w.land, b.ort));
        let mut alle: Vec<_> = beete(&daten).concat();
        alle.sort();
        assert_eq!(alle, (0..daten.len() / 16).collect::<Vec<_>>());
        assert!(beete(&daten).len() < 30);
    }
    #[test]
    fn ein_feld_bleibt_bezahlbar() {
        assert!(halme().dreiecke() < 240 && waende().dreiecke() == 6 && stoppeln().dreiecke() < 40);
    }
}
