//! The roads as the ground shows them: how far each spot lies inside of paving, gravel or a dug bed, and the kerbstones along the edge.
use crate::{
    karte::{Fein, Gegend, Raster, Seiten},
    netz::Netz,
    stoff,
    wald::satz,
};
use godot::classes::{ArrayMesh, MeshInstance3D, MultiMesh, geometry_instance_3d::ShadowCastingSetting};
use godot::prelude::*;
use regeln::{
    Art, Ort, Welt, Zufall, abstand,
    hof::BEET,
    land::rauschen,
    strasse::{Decke, gleichmaessig, laenge, punkt, teil},
};
use std::{collections::BTreeMap, sync::mpsc};

/// Metres from the darkest to the brightest value of the map.
const SPANNE: f32 = 5.;
/// Kerbstones come in tiles, so that far ones can be left out.
const KACHEL: f32 = 32.;

type Zug = (Vec<Ort>, f32);
/// Everything the map shows, cheap to compare.
#[derive(Clone, Default, PartialEq)]
struct Lage {
    pflaster: Vec<Zug>,
    kies: Vec<Zug>,
    bett: Vec<Zug>,
    /// Bridges with a deck of their own, and fords where the water only gets shallow.
    offen: Vec<(Ort, Ort, f32)>,
    decks: Vec<(Ort, Ort, f32)>,
    /// Vegetable gardens: middle and turn. No road is painted over a bed, whichever was there first.
    gaerten: Vec<(Ort, f32)>,
    /// Market squares, middle and turn: they have a border of their own.
    maerkte: Vec<(Ort, f32)>,
}
impl Lage {
    fn neu(w: &Welt) -> Self {
        let mut l = Self::default();
        let am_markt = |p: Ort| w.bauten.iter().find(|b| b.art == Art::Marktplatz && b.fertig() && abstand(b.ort, p) < 9.4).map(|b| b.ort);
        // Roads run under the rim of the square instead of ending short of it.
        let hinein = |mut z: Vec<Ort>| {
            for vorn in [true, false] {
                let e = if vorn { z[0] } else { z[z.len() - 1] };
                if let Some(m) = am_markt(e) {
                    let d = abstand(m, e).max(0.1);
                    let p = [0, 1].map(|k| e[k] + (m[k] - e[k]) / d * (d - 6.2).max(0.));
                    if vorn { z.insert(0, p) } else { z.push(p) }
                }
            }
            z
        };
        for s in &w.land.strassen {
            let ziel = if s.decke == Decke::Pflaster { &mut l.pflaster } else { &mut l.kies };
            ziel.push((hinein(s.punkte.clone()), s.decke.breite()));
        }
        for b in w.bauten.iter().filter(|b| b.art == Art::Weg && b.fortschritt() > 0.) {
            let ganz = laenge(&b.zug);
            let bis = (ganz * b.fortschritt() * 4.).floor() / 4.;
            if bis > 0.3 {
                let ziel = if b.decke == Decke::Pflaster { &mut l.pflaster } else { &mut l.kies };
                ziel.push((teil(&b.zug, 0., bis), b.decke.breite()));
            }
            if bis < ganz - 0.2 {
                l.bett.push((teil(&b.zug, (bis - 0.6).max(0.), (bis + 5.).min(ganz)), b.decke.breite() + 0.25));
            }
        }
        for b in w.bruecken() {
            let breit = b.decke.map_or(1.6, |d| d.breite());
            l.offen.push((b.von, b.nach, breit));
            if b.decke.is_some() {
                l.decks.push((b.von, b.nach, breit));
            }
        }
        l.offen.extend(w.land.orte.engen.iter().filter_map(|e| e.bruecke(&w.land).map(|b| (b.von, b.nach, e.breite))));
        l.maerkte = w.bauten.iter().filter(|b| b.art == Art::Marktplatz && b.fertig()).map(|b| (b.ort, b.dreh)).collect();
        l.gaerten = w.bauten.iter().filter(|b| b.hat_garten()).map(|b| (b.garten([0., 0.]), b.dreh)).collect();
        l
    }
}
/// The fields where masons are at work: the grass goes with the first sand.
pub fn frisch(w: &Welt, g: Gegend) -> Vec<usize> {
    let mut aus = vec![];
    for b in w.bauten.iter().filter(|b| b.art == Art::Weg && b.fortschritt() > 0. && !b.abriss()) {
        let ganz = laenge(&b.zug);
        let bis = (((ganz * b.fortschritt() + 3.) / 3.).floor() * 3.).min(ganz);
        let r = b.decke.breite() / 2.;
        for p in gleichmaessig(&teil(&b.zug, 0., bis), 0.7) {
            for (x, z) in [(0., 0.), (r, 0.), (-r, 0.), (0., r), (0., -r)] {
                aus.extend(g.feld([p[0] + x, p[1] + z]));
            }
        }
    }
    aus.sort_unstable();
    aus.dedup();
    aus
}
fn linie(p: Ort, a: Ort, b: Ort) -> f32 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let t = (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-6)).clamp(0., 1.);
    abstand(p, [a[0] + d[0] * t, a[1] + d[1] * t])
}
/// Every point of the map in the box around a stretch, with its place.
fn kasten<T: Copy + PartialEq>(r: &mut Raster<T>, a: Ort, b: Ort, weit: f32, mut f: impl FnMut(&mut T, Ort)) {
    let [von, bis] = [[0, 1].map(|k| a[k].min(b[k]) - weit), [0, 1].map(|k| a[k].max(b[k]) + weit)];
    r.kasten(von, bis, |o, p| f(p, o));
}
/// Metres inside of the nearest road, negative outside. Where roads meet, the corners between them fill up.
fn tiefe(g: Gegend, zuege: &[Zug]) -> Raster<[f32; 2]> {
    // All of them so far, and the one that is just being laid.
    let mut r = Raster::neu(g, [-9f32; 2]);
    for (z, breit) in zuege {
        for p in z.windows(2) {
            kasten(&mut r, p[0], p[1], breit / 2. + SPANNE / 2., |t, o| t[1] = t[1].max(breit / 2. - linie(o, p[0], p[1])));
        }
        for p in z.windows(2) {
            kasten(&mut r, p[0], p[1], breit / 2. + SPANNE / 2., |t, _| {
                let [a, b] = *t;
                if b > -9. {
                    let h = (1.4 - (a - b).abs()).max(0.) / 1.4;
                    *t = [a.max(b) + h * h * 1.4 / 4., -9.];
                }
            });
        }
    }
    r
}
fn karte(g: Gegend, l: &Lage) -> Raster<[u8; 4]> {
    let mut aus = Raster::neu(g, [0u8; 4]);
    for (k, zuege) in [&l.pflaster, &l.kies, &l.bett].into_iter().enumerate() {
        if zuege.is_empty() {
            continue;
        }
        aus.mit(&tiefe(g, zuege), |p, [d, _]| p[k] = ((0.5 + d / SPANNE) * 255.) as u8);
    }
    for &(a, b, breit) in &l.offen {
        kasten(&mut aus, a, b, breit, |p, o| {
            let nah = (breit * 0.5 + 0.8 - linie(o, a, b)).clamp(0., 1.);
            p[3] = p[3].max((nah * 255.) as u8);
        });
    }
    // The deck of a bridge is a thing of its own; the paint of the road stops at its ends.
    for &(a, b, breit) in &l.decks {
        let kurz = |p: Ort, q: Ort| [0, 1].map(|k| p[k] + (q[k] - p[k]) * (0.7 / abstand(p, q).max(0.1)).min(0.5));
        let (a, b) = (kurz(a, b), kurz(b, a));
        let (mitte, l) = ([(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.], abstand(a, b).max(0.1));
        let v = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
        kasten(&mut aus, a, b, breit, |p, o| {
            let d = [o[0] - mitte[0], o[1] - mitte[1]];
            let (laengs, quer) = ((d[0] * v[0] + d[1] * v[1]).abs() - l / 2., (d[0] * v[1] - d[1] * v[0]).abs() - breit / 2. - 0.6);
            let hier = ((0.5 + laengs.max(quer) / SPANNE) * 255.).clamp(0., 255.) as u8;
            p[..3].iter_mut().for_each(|v| *v = (*v).min(hier));
        });
    }
    // Gravel and paving stop a hand before the garden fence.
    for &(m, dreh) in &l.gaerten {
        let (s, c) = dreh.sin_cos();
        kasten(&mut aus, m, m, BEET[0].hypot(BEET[1]) + 1., |p, o| {
            let d = [o[0] - m[0], o[1] - m[1]];
            let (x, z) = ((d[0] * c - d[1] * s).abs() - BEET[0], (d[0] * s + d[1] * c).abs() - BEET[1]);
            let draussen = if x > 0. && z > 0. { x.hypot(z) } else { x.max(z) };
            let hier = ((0.5 + draussen / SPANNE) * 255.).clamp(0., 255.) as u8;
            p[..3].iter_mut().for_each(|v| *v = (*v).min(hier));
        });
    }
    aus
}
/// A kerbstone: where it stands, how it is turned, how long it is, and which way out of the road.
#[derive(Clone, Copy)]
struct Randstein {
    ort: Ort,
    dreh: f32,
    lang: f32,
    aus: Ort,
}
/// Whether the paving of a market covers this spot, see `pflasterrand` in zimmerei/src/platz.rs.
fn auf_dem_markt(l: &Lage, o: Ort) -> bool {
    l.maerkte.iter().any(|&(m, dreh)| {
        let ((s, c), d) = (dreh.sin_cos(), [o[0] - m[0], o[1] - m[1]]);
        (d[0] * c - d[1] * s).abs().powi(5) + (d[0] * s + d[1] * c).abs().powi(5) < 9.5f32.powi(5)
    })
}
/// Stones set on edge along the paving, a few paces in one row and then a gap where they sank or nobody bothered.
/// None where a road, a door or the square joins.
fn randsteine(l: &Lage, karte: &Raster<[u8; 4]>) -> Vec<Randstein> {
    let innen = |p: Ort| {
        let q = karte.bei(p);
        (f32::from(q[0].max(q[1])) / 255. - 0.5) * SPANNE
    };
    let mut aus = vec![];
    for (z, breit) in &l.pflaster {
        let ganz = laenge(z);
        for seite in [-1f32, 1.] {
            let mut w = Zufall(0x7e1 ^ (z[0][0] * 64.) as u64 ^ (((z[0][1] * 64.) as u64) << 20) ^ (seite > 0.) as u64);
            let mut s = 0.2;
            let (mut steht, mut bis) = (true, w.zwischen(2., 6.));
            while s < ganz - 0.2 {
                if s > bis {
                    steht = !steht;
                    bis = s + if steht { w.zwischen(3., 8.) } else { w.zwischen(0.7, 2.2) };
                }
                let lang = w.zwischen(0.36, 0.72);
                let (p, dreh) = punkt(z, s + lang / 2.);
                let r = [dreh.cos() * seite, -dreh.sin() * seite];
                let o = [0, 1].map(|k| p[k] + r[k] * (breit / 2. + w.zwischen(0.03, 0.07)));
                let tief = innen(o);
                let deck = l.decks.iter().any(|(a, b, br)| linie(o, *a, *b) < br / 2. + 0.5);
                if w.zahl() > 0.04 && steht && tief < 0.13 && tief > -0.6 && !deck && !auf_dem_markt(l, o) {
                    aus.push(Randstein { ort: o, dreh: dreh + w.zwischen(-0.05, 0.05), lang, aus: r });
                }
                s += lang + w.zwischen(0.01, 0.05);
            }
        }
    }
    aus
}
/// Behind a kerb the paving is over. The map falls off there, and the ground shader cuts the flagstones along the kerb;
/// everywhere else the last of them lie as they please.
fn schneide(g: Gegend, karte: &mut Raster<[u8; 4]>, steine: &[Randstein]) {
    let mut ab = Raster::neu(g, 0f32);
    for s in steine {
        let h = s.lang / 2. + 0.06;
        kasten(&mut ab, s.ort, s.ort, 1.1, |a, o| {
            let d = [o[0] - s.ort[0], o[1] - s.ort[1]];
            let (weit, laengs) = (d[0] * s.aus[0] + d[1] * s.aus[1], d[0] * s.aus[1] - d[1] * s.aus[0]);
            let hier = f32::from(karte.bei(o)[0]) / 255. - 0.5;
            if laengs.abs() < h && (0. ..1.).contains(&weit) && hier < 0. {
                *a = a.max((weit / 0.25).min(1.) * 0.9);
            }
        });
    }
    karte.mit(&ab, |p, a| p[0] = p[0].saturating_sub((a / SPANNE * 255.) as u8));
}
/// What was swept off the paving: low banks of snow along both edges, with gaps where people come and go.
fn schneewall(g: Gegend, l: &Lage, w: &Welt) -> Netz {
    const SCHRITT: f32 = 0.3;
    let mut n = Netz::default();
    // Metres to the edge of the nearest road, negative on it.
    let vom_rand = |o: Ort| {
        let zu = |zuege: &[Zug]| zuege.iter().flat_map(|(z, breit)| z.windows(2).map(move |p| linie(o, p[0], p[1]) - breit / 2.)).fold(9f32, f32::min);
        zu(&l.pflaster).min(zu(&l.kies))
    };
    let darf = |o: Ort, r: Ort| {
        // A pace further out: the fields along the road all count as trodden.
        let begangen = g.feld([o[0] + r[0] * 0.9, o[1] + r[1] * 0.9]).is_none_or(|i| w.land.pfad[i] > 0.5);
        !begangen
            && vom_rand(o) > 0.2
            && !auf_dem_markt(l, o)
            && !l.offen.iter().any(|(a, b, br)| linie(o, *a, *b) < br / 2. + 1.)
            && !w.bauten.iter().any(|b| b.art != Art::Weg && (b.im_garten(o, 0.4) || b.drin(o, 0.45) || abstand(b.tuer(), o) < 1.7))
    };
    for (z, breit) in &l.pflaster {
        let zahl = (laenge(z) / SCHRITT) as usize;
        for seite in [-1f32, 1.] {
            let orte: Vec<_> = (0..=zahl)
                .map(|i| {
                    let (p, dreh) = punkt(z, i as f32 * SCHRITT);
                    let r = [dreh.cos() * seite, -dreh.sin() * seite];
                    let weit = breit / 2. + 0.42 + 0.16 * (rauschen(p[0] * 0.8, p[1] * 0.8, 77) - 0.5);
                    ([p[0] + r[0] * weit, p[1] + r[1] * weit], r)
                })
                .collect();
            let hoch: Vec<f32> = orte
                .iter()
                .map(
                    |(o, r)| {
                        if darf(*o, *r) { (2.2 * rauschen(o[0] * 0.45, o[1] * 0.45, 78) - 0.3).clamp(0., 1.) * (0.45 + 0.8 * rauschen(o[0] * 1.5, o[1] * 1.5, 79)) } else { 0. }
                    },
                )
                .collect();
            // It runs out towards a gap.
            let k: Vec<f32> = (0..hoch.len()).map(|i| (hoch[i.saturating_sub(1)] + hoch[i] + hoch[(i + 1).min(zahl)]) / 3.).map(|h| if h < 0.12 { 0. } else { h }).collect();
            for (i, (o, r)) in orte.iter().enumerate() {
                // Steep where the broom pushed it, flat where it fell. Middle, height and slope across.
                for (j, (u, h, neigung)) in [(-0.36, -0.06, -0.6), (-0.2, 0.16, -1.6), (0.0, 0.32, 0.), (0.22, 0.17, 1.2), (0.55, -0.06, 0.3)].into_iter().enumerate() {
                    let (v, h) = (u * (0.5 + 0.5 * k[i]), h * k[i] - 0.03 * (1. - k[i]));
                    let p = [o[0] + r[0] * v, o[1] + r[1] * v];
                    let normale = Vector3::new(r[0] * neigung, 1., r[1] * neigung).normalized();
                    let a = n.punkt(Vector3::new(p[0], w.land.y(p) - 0.01, p[1]), normale, Color::WHITE, Vector2::new(h, 0.));
                    if i > 0 && j > 0 && k[i].max(k[i - 1]) > 0. {
                        if seite > 0. { n.viereck(a - 6, a - 5, a, a - 1) } else { n.viereck(a - 1, a, a - 5, a - 6) }
                    }
                }
            }
        }
    }
    n
}
/// A stone of one metre by one by one, its top worn round.
fn stein() -> Netz {
    let mut n = Netz::default();
    let ring = |r: f32, y: f32| -> Vec<Vector3> {
        [(0.5, 0.36), (0.42, 0.5), (-0.42, 0.5), (-0.5, 0.36), (-0.5, -0.36), (-0.42, -0.5), (0.42, -0.5), (0.5, -0.36)]
            .map(|(z, x)| Vector3::new(x * r, y, z * (1. - (1. - r) * 0.5)))
            .to_vec()
    };
    let hoehen = [(1.06, -0.5), (1., 0.55), (0.88, 0.86), (0.62, 1.)];
    for (j, (r, y)) in hoehen.into_iter().enumerate() {
        for (i, p) in ring(r, y).into_iter().enumerate() {
            let flach = Vector3::new(p.x, 0., p.z).normalized();
            let auf = [0., 0.25, 1.1, 5.][j];
            let a = n.punkt(p, (flach + Vector3::UP * auf).normalized(), Color::WHITE, Vector2::ZERO);
            if j > 0 {
                let k = if i == 7 { a - 7 } else { a + 1 };
                n.viereck(a - 8, a, k, k - 8);
            }
        }
    }
    for i in 1..7 {
        n.dreieck(24, 24 + i + 1, 24 + i);
    }
    n
}

/// The map, and the kerbstones along it.
type Gemalt = (Raster<[u8; 4]>, Vec<Randstein>);
pub struct Strassen {
    gegend: Gegend,
    lage: Lage,
    zeichner: Option<mpsc::Receiver<Gemalt>>,
    offen: Option<Lage>,
    eltern: Gd<Node3D>,
    stein: Gd<ArrayMesh>,
    steine: BTreeMap<(i32, i32), Gd<MultiMesh>>,
    wall: Gd<MeshInstance3D>,
}
impl Strassen {
    pub fn neu(eltern: &mut Gd<Node3D>, gegend: Gegend) -> Self {
        let mut wall = MeshInstance3D::new_alloc();
        wall.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        eltern.add_child(&wall);
        let stein = stein().fertig(&stoff("randstein", &["gestein"]));
        Self { gegend, lage: Lage::default(), zeichner: None, offen: None, eltern: eltern.clone(), stein, steine: BTreeMap::new(), wall }
    }
    pub fn verschneit(&mut self, schnee: f32) {
        self.wall.set_visible(schnee > 0.3);
    }
    pub fn ruht(&self) -> bool {
        self.offen.is_none() && self.zeichner.is_none()
    }
    /// Draws beside the game, except for the first time.
    pub fn zeige(&mut self, w: &Welt, sofort: bool, seiten: &mut Seiten) {
        if let Some((karte, steine)) = self.zeichner.as_ref().and_then(|z| z.try_recv().ok()) {
            self.zeichner = None;
            self.lege(w, seiten, &karte, &steine);
        }
        let l = Lage::neu(w);
        if l != self.lage {
            self.lage = l.clone();
            self.offen = Some(l);
        }
        if self.zeichner.is_some() {
            return;
        }
        let Some(l) = self.offen.take() else { return };
        let g = self.gegend;
        let male = move || {
            let mut k = karte(g, &l);
            let s = randsteine(&l, &k);
            schneide(g, &mut k, &s);
            (k, s)
        };
        if sofort {
            let (k, s) = male();
            self.lege(w, seiten, &k, &s);
            return;
        }
        let (hin, her) = mpsc::channel();
        self.zeichner = Some(her);
        std::thread::spawn(move || hin.send(male()));
    }
    fn lege(&mut self, w: &Welt, seiten: &mut Seiten, karte: &Raster<[u8; 4]>, steine: &[Randstein]) {
        seiten.lege(Fein::Strassen, karte);
        let mut kacheln: BTreeMap<_, Vec<_>> = self.steine.keys().map(|k| (*k, vec![])).collect();
        let wall = schneewall(self.gegend, &self.lage, w);
        if wall.leer() {
            self.wall.set_mesh(godot::obj::Gd::null_arg());
        } else {
            self.wall.set_mesh(&wall.fertig(&stoff("pulver", &["windbild"])));
        }
        // Nobody sets a kerb into the cabbage or through a wall.
        let frei = |o: Ort| !w.bauten.iter().any(|b| b.im_garten(o, 0.1) || b.art != Art::Weg && b.art != Art::Marktplatz && b.drin(o, 0.12));
        for s in steine.iter().filter(|s| frei(s.ort)) {
            let [x, z] = s.ort.map(|v| (v / KACHEL).floor() as i32);
            kacheln.entry((x, z)).or_default().push(*s);
        }
        for ((x, z), liste) in kacheln {
            let mitte = Vector3::new((x as f32 + 0.5) * KACHEL, 0., (z as f32 + 0.5) * KACHEL);
            let m = self.steine.entry((x, z)).or_insert_with(|| satz(&mut self.eltern, &self.stein, mitte, 0, false, 95.));
            m.set_instance_count(liste.len() as i32);
            for (i, Randstein { ort: o, dreh, lang, .. }) in liste.into_iter().enumerate() {
                let hoch = 0.13 + 0.05 * (o[0] * 3.1 + o[1] * 1.7).sin();
                let b = Basis::from_axis_angle(Vector3::UP, dreh) * Basis::from_scale(Vector3::new(0.21, hoch, lang));
                m.set_instance_transform(i as i32, Transform3D::new(b, Vector3::new(o[0], w.land.y(o) - hoch * 0.45, o[1]) - mitte));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn wert(k: &Raster<[u8; 4]>, kanal: usize, p: Ort) -> f32 {
        (f32::from(k.bei(p)[kanal]) / 255. - 0.5) * SPANNE
    }
    #[test]
    fn kreuzungen_sind_rund() {
        let l = Lage { pflaster: vec![(vec![[-20., 0.], [20., 0.]], 3.), (vec![[0., -20.], [0., 20.]], 3.)], ..Lage::default() };
        let k = karte(Gegend::TAL, &l);
        assert!((wert(&k, 0, [10., 0.]) - 1.5).abs() < 0.2);
        assert!((wert(&k, 0, [10., 2.5]) + 1.).abs() < 0.2);
        // The inner corner is filled, a spot a little further out is meadow.
        assert!(wert(&k, 0, [1.65, 1.65]) > 0.);
        assert!(wert(&k, 0, [3., 3.]) < -0.5);
        let steine = randsteine(&l, &k);
        assert!(steine.len() > 70);
        assert!(steine.iter().all(|s| s.ort[0].abs() > 1. && s.ort[1].abs() > 1.), "Randstein mitten auf der Kreuzung");
    }
    #[test]
    fn unter_der_bruecke_liegt_kein_pflaster() {
        let l = Lage { pflaster: vec![(vec![[-20., 0.], [20., 0.]], 3.)], offen: vec![([-3., 0.], [3., 0.], 3.)], decks: vec![([-3., 0.], [3., 0.], 3.)], ..Lage::default() };
        let k = karte(Gegend::TAL, &l);
        assert!(wert(&k, 0, [0., 0.]) < 0. && wert(&k, 0, [5., 0.]) > 1.);
        assert_eq!(k.bei([0., 0.])[3], 255);
    }
}
