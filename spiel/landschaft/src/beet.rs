//! The cabbage beds beside the houses. Dug mound by mound, planted, grown and cut head by head.
//! As with the corn a bed is planted once, everything that changes is a number for the shader.
use crate::{
    boden::{Aenderung, Boden},
    form::{busch, feld, karte, radial},
    korn::{naeher, waechst},
    netz::Netz,
    stoff,
    wald::ort,
};
use godot::{
    classes::{ArrayMesh, ImageTexture, MultiMesh, MultiMeshInstance3D, geometry_instance_3d::ShadowCastingSetting as Wurf, multi_mesh::TransformFormat},
    prelude::*,
};
use regeln::{Bau, Land, Welt, Zufall};
use std::f32::consts::TAU;

/// Between two rows, and so between two furrows.
pub const REIHE: f32 = 0.72;
const NAH: f32 = 46.;
const FERN: f32 = 260.;
/// From where to where each form shows, and which rows it fills.
const STUFEN: [(f32, f32, usize); 4] = [(0., NAH, 0), (NAH, FERN, 0), (0., FERN, 1), (0., FERN, 2)];

struct Beet {
    id: u32,
    ort: [f32; 2],
    knoten: Vec<Gd<MultiMeshInstance3D>>,
    sorten: Vec<Gd<MultiMesh>>,
    /// Growth, how much of it is cut, how much is dug.
    ist: Vector3,
    kacheln: u64,
}
pub struct Beete {
    wurzel: Gd<Node3D>,
    /// Cabbage, the same from afar, beans, flowers.
    formen: [Gd<ArrayMesh>; 4],
    alle: Vec<Beet>,
    /// Seconds not yet grown.
    offen: f32,
}
pub const ERDE: Color = Color::from_rgba(0.115, 0.072, 0.040, 0.);

/// Alpha tells the plant from the mound it stands on, UV.x how far out in the mound a point lies.
fn huegel(n: &mut Netz, ecken: usize) {
    let mut ring = vec![];
    for (r, h, ton) in [(0.40, -0.06, 0.74), (0.30, 0.03, 0.92), (0.15, 0.085, 1.08)] {
        ring.push(
            (0..=ecken)
                .map(|j| {
                    let w = (j % ecken) as f32;
                    let d = radial(w * TAU / ecken as f32);
                    let c = Color::from_rgba(ERDE.r * ton, ERDE.g * ton, ERDE.b * ton, 0.);
                    n.punkt(d * r * (1. + 0.10 * (w * 2.3).sin()) + Vector3::UP * h, (Vector3::UP + d * (0.25 + 2. * r)).normalized(), c, Vector2::new(r / 0.4, 0.))
                })
                .collect::<Vec<_>>(),
        );
    }
    for w in ring.windows(2) {
        for j in 0..ecken {
            n.viereck(w[0][j], w[0][j + 1], w[1][j + 1], w[1][j]);
        }
    }
    let kuppe = n.punkt(Vector3::UP * 0.1, Vector3::UP, Color::from_rgba(ERDE.r * 1.1, ERDE.g * 1.1, ERDE.b * 1.1, 0.), Vector2::ZERO);
    for j in 0..ecken {
        n.dreieck(kuppe, ring[2][j + 1], ring[2][j]);
    }
}
/// What the knife takes: the head and the leaves around it. The wreath stays in the bed. For the shader.
const KOPF: Vector2 = Vector2::new(1., 0.);
const KRANZ: Vector2 = Vector2::ZERO;
/// A cabbage: a firm round head in a wreath of open leaves.
fn kohl() -> Netz {
    let mut n = Netz::default();
    let y = Vector3::UP;
    huegel(&mut n, 11);
    for i in 0..9 {
        let a = i as f32 * 2.4;
        let d = radial(a);
        let quer = d.cross(y);
        let innen = i >= 5;
        let (weit, hoch, breit) = if innen { (0.17, 0.27, 0.27) } else { (0.36, 0.15, 0.36) };
        let mut k = 0;
        for (t, u, h, b) in [(-0.46, 0.10, 0.02, 0.5), (0., 0.72, 0.62, 1.), (0.46, if innen { 0.35 } else { 1.15 }, 1.12, 0.72)] {
            for s in [-0.5, 0.5] {
                let p = d * weit * u + y * (hoch * h + 0.02) + quer * s * breit * b;
                let ton = if innen { 1.18 } else { 0.86 } * (0.74 + 0.4 * (t + 0.46));
                let uv = Vector2::new(0.375 + s * b * 0.235, 0.375 - t * 0.25);
                k = n.ecke(p, (y + d * 0.5 + quer * s).normalized(), Color::from_rgb(ton, ton, ton), uv, if innen { KOPF } else { KRANZ });
            }
            if t > -0.4 {
                n.viereck(k - 3, k - 2, k, k - 1);
            }
        }
    }
    let r = 0.155;
    let mitte = y * 0.165;
    for i in 0..4 {
        for j in 0..=8 {
            let (w, h) = (j as f32 / 8. * std::f32::consts::TAU, i as f32 / 3. * 1.75);
            let d = radial(w) * h.sin() + y * h.cos();
            let ton = 0.95 + 0.42 * d.y;
            let k = n.ecke(mitte + d * r, d, Color::from_rgb(ton, ton * 1.02, ton * 0.96), Vector2::new(0.375 + d.x * 0.09, 0.40 + d.z * 0.09), KOPF);
            if i > 0 && j > 0 {
                n.viereck(k - 10, k - 9, k, k - 1);
            }
        }
    }
    n
}
/// In the picture of the leaves a place that is leaf all around.
const BLATTMITTE: Vector2 = Vector2::new(0.332, 0.345);
/// The same from afar: the wreath as a dish, the head as a cap.
fn kohl_fern() -> Netz {
    let mut n = Netz::default();
    huegel(&mut n, 5);
    let uv = BLATTMITTE;
    let mitte = n.punkt(Vector3::UP * 0.05, Vector3::UP, Color::from_rgb(0.45, 0.45, 0.45), uv);
    let kappe = n.ecke(Vector3::UP * 0.32, Vector3::UP, Color::from_rgb(1.12, 1.14, 1.08), uv, KOPF);
    for j in 0..=6 {
        let d = radial(j as f32 * TAU / 6.);
        let r = if j % 2 == 0 { 0.40 } else { 0.33 };
        let a = n.punkt(d * r + Vector3::UP * 0.15, (Vector3::UP + d * 0.5).normalized(), Color::from_rgb(0.86, 0.86, 0.86), uv);
        n.ecke(d * 0.155 + Vector3::UP * 0.17, (Vector3::UP * 0.6 + d).normalized(), Color::from_rgb(0.72, 0.73, 0.7), uv, KOPF);
        if j > 0 {
            n.dreieck(mitte, a - 2, a);
            n.dreieck(kappe, a - 1, a + 1);
        }
    }
    n
}
/// Runners up a pole, head high.
fn bohne() -> Netz {
    let mut n = Netz::default();
    let mut w = Zufall(0x51f3 + 17);
    let gruen = Color::from_rgb(0.105, 0.185, 0.036);
    // The pole. It has the stoff of the leaves, so its brown is reckoned out of their green. Alpha 0: it does not grow.
    let holz = |hell: f32| Color::from_rgba(0.62 * hell, 0.22 * hell, 0.36 * hell, 0.);
    for (i, hell) in [1.15, 0.8, 0.6].into_iter().enumerate() {
        let [a, b] = [i, i + 1].map(|j| radial(j as f32 * TAU / 3.));
        let oben = Vector3::new(0.03, 1.58, 0.02);
        let k = n.punkt(a * 0.028, a, holz(hell * 0.8), BLATTMITTE);
        n.punkt(b * 0.028, b, holz(hell * 0.8), BLATTMITTE);
        n.punkt(oben + b * 0.019, b, holz(hell), BLATTMITTE);
        n.punkt(oben + a * 0.019, a, holz(hell), BLATTMITTE);
        n.viereck(k, k + 1, k + 2, k + 3);
    }
    for i in 0..6 {
        let t = i as f32 / 5.;
        let d = radial(i as f32 * 2.4);
        let p = Vector3::UP * (0.24 + 1.08 * t) + d * 0.10 * (1. - 0.6 * t);
        busch(&mut n, feld::BUSCH, p, (Vector3::UP * 0.8 + d).normalized(), 0.52 - 0.20 * t, w.zwischen(-0.9, 0.9), gruen);
    }
    n
}
fn flor() -> Netz {
    let mut n = Netz::default();
    let y = Vector3::UP;
    for (i, art) in [feld::WEISS, feld::MOHN, feld::GELB, feld::WEISS].into_iter().enumerate() {
        let p = radial(i as f32 * 1.7) * 0.17 * i as f32;
        let d = radial(i as f32 * 1.1 + 0.4);
        karte(&mut n, art, p + y * 0.26, d * 0.56, y * 0.56 + d.cross(y) * 0.22, y, Color::from_rgb(1., 1., 1.));
    }
    n
}
/// What stands in this row: 0 cabbage, 1 beans, 2 flowers. No two gardens in the same order.
fn sorte(b: &Bau, i: usize) -> usize {
    match (i / 10 + b.saat as usize % 5) % 5 {
        1 => 1,
        3 => 2,
        _ => 0,
    }
}
fn pflanzen(b: &Bau) -> Vec<[f32; 2]> {
    let mut z = Zufall(0xfeba30143172 ^ b.saat);
    let mut v = vec![];
    // Along the rows, the way somebody digs.
    for i in -2..=2 {
        for j in 0..10 {
            let j = if i % 2 == 0 { j } else { 9 - j };
            let q = b.garten([0., 0.]);
            let (s, c) = b.dreh.sin_cos();
            let (x, y) = (i as f32 * REIHE + z.zwischen(-0.04, 0.04), (j as f32 - 4.5) * 0.60 + z.zwischen(-0.07, 0.07));
            v.push([q[0] + x * c + y * s, q[1] - x * s + y * c]);
        }
    }
    v
}
fn puffer(b: &Bau, land: &Land, mitte: Vector3, was: usize) -> PackedFloat32Array {
    let mut z = Zufall(0x7b ^ b.saat);
    let orte = pflanzen(b);
    let mut daten = Vec::new();
    for (i, p) in orte.iter().enumerate() {
        let o = ort(land, *p) - mitte;
        let k = Basis::from_axis_angle(Vector3::UP, z.zahl() * TAU);
        let (a, c) = (z.zahl(), z.zahl());
        if sorte(b, i) != was {
            continue;
        }
        for j in 0..3 {
            daten.extend(k.rows[j].to_array());
            daten.push(o.to_array()[j]);
        }
        daten.extend([(i as f32 + 0.5) / orte.len() as f32, a, c, 0.]);
    }
    PackedFloat32Array::from(daten.as_slice())
}
fn soll(w: &Welt, b: &Bau) -> Vector3 {
    let gegraben = w.beet(b);
    let (hoch, weg) = match w.jahreszeit() {
        // The ten loads of a full bed go one by one.
        2 => (0.30 + 0.70 * b.wuchs, if b.wuchs > 0.05 { 1. - (b.reif as f32 / (10. * b.wuchs + 0.3).floor().max(1.)).min(1.) } else { 0. }),
        3 => (0.22, 0.85),
        _ => (0.30 + 0.70 * b.wuchs, 0.),
    };
    Vector3::new(if gegraben > 0.98 { hoch } else { 0. }, weg, gegraben)
}
impl Beete {
    pub fn neu(eltern: &mut Gd<Node3D>, boden: &Boden) -> Self {
        let mut m = stoff("kohl", &["blatt", "erde", "wiese"]);
        boden.binde(&mut m);
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Beete");
        eltern.add_child(&wurzel);
        let mut r = stoff("ranke", &["blatt"]);
        boden.binde(&mut r);
        for x in [&mut m, &mut r] {
            x.set_shader_parameter("lichtkarte", &load::<ImageTexture>("res://natur/lichtkarte.tres").to_variant());
        }
        Self { wurzel, formen: [kohl().fertig(&m), kohl_fern().fertig(&m), bohne().fertig(&r), flor().fertig(&r)], alle: vec![], offen: 0. }
    }
    fn neues(&mut self, b: &Bau, land: &Land, ist: Vector3) -> Beet {
        let mitte = ort(land, b.garten([0., 0.]));
        let (mut knoten, mut sorten) = (vec![], vec![]);
        for (form, (von, bis, was)) in self.formen.iter().zip(STUFEN) {
            let daten = puffer(b, land, mitte, was);
            let mut m = MultiMesh::new_gd();
            m.set_transform_format(TransformFormat::TRANSFORM_3D);
            m.set_use_custom_data(true);
            m.set_mesh(form);
            m.set_instance_count(daten.len() as i32 / 16);
            m.set_buffer(&daten);
            let mut k = MultiMeshInstance3D::new_alloc();
            k.set_multimesh(&m);
            k.set_position(mitte);
            k.set_visibility_range_begin(von);
            k.set_visibility_range_end(bis);
            k.set_cast_shadows_setting(Wurf::OFF);
            k.set_instance_shader_parameter("stand", &ist.to_variant());
            self.wurzel.add_child(&k);
            knoten.push(k);
            sorten.push(m);
        }
        let kacheln = pflanzen(b).iter().fold(0, |bits, p| bits | Aenderung::kachel(*p));
        Beet { id: b.id, ort: b.ort, knoten, sorten, ist, kacheln }
    }
    pub fn sofort(&mut self) {
        self.alle.drain(..).for_each(|mut x| x.knoten.iter_mut().for_each(|k| k.queue_free()));
    }
    pub fn zeige(&mut self, w: &Welt, ebnen: Option<&Aenderung>, dt: f32) {
        let anfang = self.alle.is_empty();
        // Nothing here grows so fast that it needs every picture.
        self.offen += dt;
        if self.offen < 0.05 && !anfang && ebnen.is_none() {
            return;
        }
        let dt = std::mem::take(&mut self.offen);
        for b in &w.bauten {
            if w.beet(b) > 0. && !self.alle.iter().any(|x| x.id == b.id) {
                let ziel = soll(w, b);
                let x = self.neues(b, &w.land, if anfang { ziel } else { Vector3::ZERO });
                self.alle.push(x);
            }
        }
        self.alle.retain_mut(|x| {
            let b = w.bau(x.id).filter(|b| b.ort == x.ort);
            if let Some(b) = b.filter(|_| ebnen.is_some_and(|a| a.kacheln & x.kacheln != 0)) {
                let mitte = x.knoten[0].get_position();
                x.sorten.iter_mut().zip(STUFEN).for_each(|(m, s)| m.set_buffer(&puffer(b, &w.land, mitte, s.2)));
            }
            let ziel = b.map_or(Vector3::ZERO, |b| soll(w, b));
            let alt = x.ist;
            let hoch = if ziel.x < alt.x { naeher(alt.x, ziel.x, 0.3, 0.4, dt) } else { waechst(alt.x, ziel.x, dt) };
            x.ist = Vector3::new(hoch, naeher(alt.y, ziel.y, 0.03, 0.4, dt), naeher(alt.z, ziel.z, 0.12, 0.4, dt));
            if x.ist != alt {
                x.knoten.iter_mut().for_each(|k| k.set_instance_shader_parameter("stand", &x.ist.to_variant()));
            }
            let bleibt = x.ist.z > 0.001 || ziel.z > 0.;
            if !bleibt {
                x.knoten.iter_mut().for_each(|k| k.queue_free());
            }
            bleibt
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn beete_bleiben_im_garten_und_bezahlbar() {
        let mut w = Welt::neu(3);
        let id = w.stelle_hin(regeln::Art::Wohnhaus, [40., 10.], 0.7);
        let b = w.bau(id).unwrap();
        assert!(pflanzen(b).iter().all(|p| b.im_garten(*p, -0.2)));
        assert!(kohl().dreiecke() < 220 && kohl_fern().dreiecke() < 40);
    }
}
