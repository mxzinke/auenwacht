//! What the hand draws on the ground: rings, borders, ways, places. It lies on whatever one walks on and goes up and down with it.
//! How it looks close by and from afar, by night and on snow, is decided in zeichen.gdshader.
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::*;
use godot::prelude::*;
use regeln::{Art, Bau, Ort, Welt};
use std::f32::consts::TAU;
use std::sync::mpsc::{Receiver, channel};

/// All colours of the hand. They glow by themselves, so they are deeper than they look.
pub mod ton {
    use godot::prelude::Color;
    /// Chosen, or wanted here.
    pub const GOLD: Color = Color::from_rgba(1., 0.58, 0.08, 0.95);
    /// A good place for the house in the hand.
    pub const GLUT: Color = Color::from_rgba(1., 0.47, 0.03, 1.);
    /// The road that is thought of.
    /// It goes here.
    pub const GRUEN: Color = Color::from_rgba(0.36, 0.86, 0.10, 0.95);
    /// It does not, or it will be torn down.
    pub const ROT: Color = Color::from_rgba(0.95, 0.09, 0.03, 0.95);
    /// Where two would change over.
    pub const TAUSCH: Color = Color::from_rgba(0.85, 0.30, 0.10, 0.75);
    /// Not finished yet.
    pub const BLASS: Color = Color::from_rgba(0.85, 0.80, 0.70, 0.5);
    /// Needs the goods that are asked for.
    pub const BLAU: Color = Color::from_rgba(0.12, 0.46, 1., 0.95);
    /// Our border.
    pub const SEIL: Color = Color::from_rgba(1., 0.80, 0.50, 0.85);
    /// Where somebody is going who is only looked at.
    pub const GANG: Color = Color::from_rgba(1., 0.80, 0.50, 0.5);
    /// How far a woodcutter goes.
    pub const REVIER: Color = Color::from_rgba(0.62, 0.90, 0.22, 0.8);
}
/// The five ways to draw, see zeichen.gdshader.
const LINIE: f32 = 0.;
const FLECK: f32 = 1.;
const SPERRE: f32 = 2.;
const SCHLEIER: f32 = 3.;
const HOF: f32 = 4.;
/// No step on the ground is longer, or a line would run through the rises.
const SCHRITT: f32 = 0.8;

/// The border in long lines, and for each of the territories its own.
#[derive(Default)]
struct Grenze {
    /// Whose land it was when it was measured.
    eigen: Vec<bool>,
    unser: Vec<Vec<Ort>>,
    gebiete: Vec<Vec<Vec<Ort>>>,
}
#[derive(Default)]
struct Netz {
    ort: Vec<Vector3>,
    /// For lines: outwards to this side.
    quer: Vec<Vector3>,
    farbe: Vec<Color>,
    uv: Vec<Vector2>,
    art: Vec<Vector2>,
    index: Vec<i32>,
}
impl Netz {
    fn punkt(&mut self, ort: Vector3, quer: Vector3, farbe: Color, uv: Vector2, art: Vector2) {
        self.ort.push(ort);
        self.quer.push(quer);
        self.farbe.push(farbe);
        self.uv.push(uv);
        self.art.push(art);
    }
    /// Joins rows of `breit` points each to a skin.
    fn haut(&mut self, start: i32, reihen: i32, breit: i32, zu: bool) {
        for i in 0..if zu { reihen } else { reihen - 1 } {
            for k in 0..breit - 1 {
                let (a, b) = (start + i * breit + k, start + (i + 1) % reihen * breit + k);
                self.index.extend([a, a + 1, b, b, a + 1, b + 1]);
            }
        }
    }
    fn lade_in(&self, mesh: &mut Gd<ArrayMesh>) {
        mesh.clear_surfaces();
        if self.index.is_empty() {
            return;
        }
        let mut f = VarArray::new();
        f.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
        f.set(ArrayType::VERTEX.ord() as usize, &PackedVector3Array::from(&self.ort[..]).to_variant());
        f.set(ArrayType::NORMAL.ord() as usize, &PackedVector3Array::from(&self.quer[..]).to_variant());
        f.set(ArrayType::COLOR.ord() as usize, &PackedColorArray::from(&self.farbe[..]).to_variant());
        f.set(ArrayType::TEX_UV.ord() as usize, &PackedVector2Array::from(&self.uv[..]).to_variant());
        f.set(ArrayType::TEX_UV2.ord() as usize, &PackedVector2Array::from(&self.art[..]).to_variant());
        f.set(ArrayType::INDEX.ord() as usize, &PackedInt32Array::from(&self.index[..]).to_variant());
        mesh.add_surface_from_arrays(PrimitiveType::TRIANGLES, &f);
    }
}
pub struct Zeichen {
    knoten: Gd<MeshInstance3D>,
    mesh: Gd<ArrayMesh>,
    netz: Netz,
    leer: bool,
    grenze: Grenze,
    vermesser: Option<Receiver<Grenze>>,
    /// The rope round our land with its stones. Drawn once, it lies there until the land changes.
    seil: Gd<MeshInstance3D>,
    seilnetz: Gd<ArrayMesh>,
    steine: Gd<MultiMesh>,
    gelegt: bool,
}
/// Where feet, wheels and water are: over a bridge, a jetty or the ice, never under them.
fn hoch(welt: &Welt, p: Ort) -> f32 {
    welt.boden_hoehe(p).max(0.).max(welt.land.bachspiegel(p).unwrap_or(0.))
}
fn auf(welt: &Welt, p: Ort) -> Vector3 {
    Vector3::new(p[0], hoch(welt, p) + 0.06, p[1])
}
/// Puts points between those that lie too far apart.
fn fein(punkte: &[Ort], zu: bool) -> Vec<Ort> {
    let n = punkte.len();
    let mut l = vec![];
    for i in 0..if zu { n } else { n - 1 } {
        let (a, b) = (punkte[i], punkte[(i + 1) % n]);
        let k = (regeln::abstand(a, b) / SCHRITT).ceil().max(1.) as usize;
        l.extend((0..k).map(|j| j as f32 / k as f32).map(|t| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]));
    }
    if !zu {
        l.push(punkte[n - 1]);
    }
    l
}
/// Straight across the line at each of its points, one metre long.
fn quer(punkte: &[Ort], zu: bool) -> Vec<Vector2> {
    let n = punkte.len();
    (0..n)
        .map(|i| {
            let (a, b) = if zu { (punkte[(i + n - 1) % n], punkte[(i + 1) % n]) } else { (punkte[i.saturating_sub(1)], punkte[(i + 1).min(n - 1)]) };
            let d = Vector2::new(b[0] - a[0], b[1] - a[1]).try_normalized().unwrap_or(Vector2::RIGHT);
            Vector2::new(-d.y, d.x)
        })
        .collect()
}
impl Zeichen {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut m = ShaderMaterial::new_gd();
        m.set_shader(&load::<Shader>("res://shader/zeichen.gdshader"));
        // After the trees and the water, before the house in the hand.
        m.set_render_priority(3);
        let mut netz = || {
            let mut knoten = MeshInstance3D::new_alloc();
            knoten.set_material_override(&m);
            knoten.set_cast_shadows_setting(Wurf::OFF);
            let mesh = ArrayMesh::new_gd();
            knoten.set_mesh(&mesh);
            eltern.add_child(&knoten);
            (knoten, mesh)
        };
        let ((knoten, mesh), (mut seil, seilnetz)) = (netz(), netz());
        let mut stoff = ShaderMaterial::new_gd();
        stoff.set_shader(&load::<Shader>("res://natur/randstein.gdshader"));
        stoff.set_shader_parameter("gestein", &load::<Texture2D>("res://natur/gestein.png").to_variant());
        let mut steine = MultiMesh::new_gd();
        steine.set_transform_format(TransformFormat::TRANSFORM_3D);
        steine.set_mesh(&grenzstein());
        let mut k = MultiMeshInstance3D::new_alloc();
        k.set_multimesh(&steine);
        k.set_material_override(&stoff);
        seil.add_child(&k);
        seil.set_visible(false);
        Self { knoten, mesh, netz: Netz::default(), leer: true, grenze: Grenze::default(), vermesser: None, seil, seilnetz, steine, gelegt: false }
    }
    /// A line, `breit` metres wide.
    pub fn band(&mut self, welt: &Welt, punkte: &[Ort], breit: f32, farbe: Color, zu: bool) {
        if punkte.len() < 2 {
            return;
        }
        let (p, start) = (fein(punkte, zu), self.netz.ort.len() as i32);
        for (p, q) in p.iter().zip(quer(&p, zu)) {
            let (a, b) = [-0.5, 0.5].map(|s| auf(welt, [p[0] + q.x * breit * s, p[1] + q.y * breit * s])).into();
            let aus = crate::formen::richtung(b - a, Vector3::RIGHT);
            for (o, s) in [(a, -1.), (b, 1.)] {
                self.netz.punkt(o, aus * s, farbe, Vector2::new(s, 0.), Vector2::new(breit / 2., LINIE));
            }
        }
        self.netz.haut(start, p.len() as i32, 2, zu);
    }
    /// A veil that lies on the ground along a line.
    pub fn matte(&mut self, welt: &Welt, punkte: &[Ort], breit: f32, farbe: Color) {
        self.flach(welt, punkte, breit, farbe, FLECK, 1.);
    }
    /// The same, thinning out to both sides: the glow round a border.
    fn hof(&mut self, welt: &Welt, punkte: &[Ort], breit: f32, farbe: Color) {
        self.flach(welt, punkte, breit, farbe, HOF, 2. / breit);
    }
    fn flach(&mut self, welt: &Welt, punkte: &[Ort], breit: f32, farbe: Color, art: f32, mass: f32) {
        if punkte.len() < 2 {
            return;
        }
        let (p, start) = (fein(punkte, false), self.netz.ort.len() as i32);
        let n = (breit / SCHRITT).ceil().max(2.) as i32;
        for (p, q) in p.iter().zip(quer(&p, false)) {
            for k in 0..=n {
                let s = (k as f32 / n as f32 - 0.5) * breit;
                self.netz.punkt(auf(welt, [p[0] + q.x * s, p[1] + q.y * s]), Vector3::UP, farbe, Vector2::new((breit / 2. - s.abs()) * mass, 0.), Vector2::new(0., art));
            }
        }
        self.netz.haut(start, p.len() as i32, n + 1, false);
    }
    /// A line beside a line, `seite` metres off.
    pub fn neben(&mut self, welt: &Welt, z: &[Ort], seite: f32, breit: f32, farbe: Color) {
        let rand: Vec<Ort> = z.iter().zip(quer(z, false)).map(|(p, q)| [p[0] + q.x * seite, p[1] + q.y * seite]).collect();
        self.band(welt, &rand, breit, farbe, false);
    }
    pub fn ring(&mut self, welt: &Welt, ort: Ort, r: f32, breit: f32, farbe: Color) {
        self.band(welt, &kreis(ort, r), breit, farbe, true);
    }
    /// Small circles for a whole troop. One ground sample per spoke gives both edges and the slope.
    /// On a wall or a ladder the feet give the height instead.
    pub fn platzring(&mut self, welt: &Welt, ort: Ort, fuss: Option<f32>, r: f32, breit: f32, farbe: Color) {
        const N: i32 = 18;
        let start = self.netz.ort.len() as i32;
        let mut mitte = auf(welt, ort);
        let oben = fuss.filter(|&y| y > mitte.y + 0.06);
        if let Some(y) = oben {
            mitte.y = y + 0.06;
        }
        for i in 0..N {
            let (s, c) = (TAU * i as f32 / N as f32).sin_cos();
            let rand = [ort[0] + r * s, ort[1] + r * c];
            let dy = if oben.is_some() { 0. } else { (auf(welt, rand).y - mitte.y) / r };
            let quer = Vector3::new(s, dy, c);
            let aus = crate::formen::richtung(quer, Vector3::RIGHT);
            for seite in [-1., 1.] {
                self.netz.punkt(mitte + quer * (r + seite * breit * 0.5), aus * seite, farbe, Vector2::new(seite, 0.), Vector2::new(breit * 0.5, LINIE));
            }
        }
        self.netz.haut(start, N, 2, true);
    }
    pub fn fussring(&mut self, welt: &Welt, fuss: Vector3, r: f32, breit: f32, farbe: Color) {
        self.platzring(welt, [fuss.x, fuss.z], Some(fuss.y), r, breit, farbe);
    }
    /// A veil that stands on the ground from a to b, thinner towards the top.
    pub fn vorhang(&mut self, welt: &Welt, a: Ort, b: Ort, hoch: f32, farbe: Color) {
        self.schleier(welt, &[a, b], hoch, farbe);
        self.matte(welt, &[a, b], 1.3, Color { a: farbe.a * 0.55, ..farbe });
    }
    /// The same round a tower.
    pub fn trommel(&mut self, welt: &Welt, o: Ort, r: f32, hoch: f32, farbe: Color) {
        let mut p = kreis(o, r);
        self.band(welt, &p, 0.3, farbe, true);
        p.push(p[0]);
        self.schleier(welt, &p, hoch, farbe);
    }
    fn schleier(&mut self, welt: &Welt, punkte: &[Ort], hoch: f32, farbe: Color) {
        let p = fein(punkte, false);
        // Foot, top and the bright edge above.
        for (u, o, a, b) in [(0., hoch, 0.75, 0.35), (hoch, hoch + 0.2, 1., 1.)] {
            let start = self.netz.ort.len() as i32;
            for p in &p {
                let fuss = auf(welt, *p);
                for (h, a) in [(u, a), (o, b)] {
                    self.netz.punkt(fuss + Vector3::UP * h, Vector3::UP, Color { a: farbe.a * a, ..farbe }, Vector2::ZERO, Vector2::new(0., SCHLEIER));
                }
            }
            self.netz.haut(start, p.len() as i32, 2, false);
        }
    }
    /// Four timber pegs with twine just above the grass, following the slope.
    pub fn pfloecke(&mut self, welt: &Welt, p: regeln::bauen::anbauten::Platz, hell: bool) {
        let [w, t] = p.art.plan().mass.map(|v| v / 2.);
        let (s, c) = p.dreh.sin_cos();
        let ecken = [[-w, -t], [w, -t], [w, t], [-w, t]].map(|[x, z]| [p.ort[0] + c * x + s * z, p.ort[1] - s * x + c * z]);
        let seil = if hell { ton::GOLD } else { ton::SEIL };
        let mut band = |punkte: &[Ort], unten: f32, oben: f32, farbe: Color| {
            let start = self.netz.ort.len() as i32;
            for &o in punkte {
                for h in [unten, oben] {
                    self.netz.punkt(auf(welt, o) + Vector3::UP * h, Vector3::UP, farbe, Vector2::ZERO, Vector2::new(0., SCHLEIER));
                }
            }
            self.netz.haut(start, punkte.len() as i32, 2, true);
        };
        band(&fein(&ecken, true), 0.45, 0.55, seil);
        for [x, z] in ecken {
            let pfahl = [[x - 0.1, z - 0.1], [x + 0.1, z - 0.1], [x + 0.1, z + 0.1], [x - 0.1, z + 0.1]];
            band(&pfahl, -0.1, 0.75, Color::from_rgb(0.35, 0.15, 0.04));
            band(&pfahl, 0.75, 0.88, seil);
        }
    }
    pub fn viereck(&mut self, welt: &Welt, ort: Ort, dreh: f32, mass: [f32; 2], farbe: Color) {
        self.band(welt, &umlauf(ort, dreh, mass), 0.16, farbe, true);
    }
    /// The line around a house, `luft` metres wider than its plot. The castle stands in a round.
    pub fn umriss(&mut self, welt: &Welt, b: &Bau, luft: f32, farbe: Color) {
        let mass = b.art.plan().mass;
        if b.zeltlager {
            self.ring(welt, welt.beim_herrn(), 3.6, 0.16, farbe);
        } else if b.art == Art::Burg {
            // Round the wall, and out round every tower that stands in it.
            let tuerme = zimmerei::burgtuerme(b.stufe);
            let r = |w: f32| {
                tuerme.iter().fold(mass[0] / 2. + luft / 2., |r, &([x, z], dick)| {
                    let (vor, quer) = (x * w.sin() + z * w.cos(), x * w.cos() - z * w.sin());
                    let halb = (dick + luft * 0.7).powi(2) - quer * quer;
                    if halb > 0. { r.max(vor + halb.sqrt()) } else { r }
                })
            };
            let p: Vec<Ort> = (0..180).map(|k| k as f32 * TAU / 180.).map(|w| b.welt([r(w) * w.sin(), r(w) * w.cos()])).collect();
            self.band(welt, &p, 0.16, farbe, true);
        } else {
            self.viereck(welt, b.ort, b.dreh, mass.map(|x| x + luft), farbe);
        }
    }
    /// A place one is meant to see from afar. Light rises from its edge and breathes, `hoch` metres.
    pub fn platz(&mut self, welt: &Welt, ort: Ort, dreh: f32, mass: [f32; 2], farbe: Color, hoch: f32) {
        self.stelle(welt, ort, dreh, mass, farbe, hoch, FLECK);
    }
    /// The same place, hatched: here it cannot stand.
    pub fn sperre(&mut self, welt: &Welt, ort: Ort, dreh: f32, mass: [f32; 2], farbe: Color) {
        self.stelle(welt, ort, dreh, mass, farbe, 0.5, SPERRE);
    }
    #[allow(clippy::too_many_arguments)]
    fn stelle(&mut self, welt: &Welt, ort: Ort, dreh: f32, mass: [f32; 2], farbe: Color, hoch: f32, art: f32) {
        let puls = 0.5 + 0.5 * (Time::singleton().get_ticks_msec() as f32 * 0.0032).sin();
        let mut rund = umlauf(ort, dreh, mass);
        self.band(welt, &rund, 0.26, farbe, true);
        rund.push(rund[0]);
        self.schleier(welt, &rund, hoch * (0.75 + 0.25 * puls), Color { a: farbe.a * (0.34 + 0.2 * puls), ..farbe });
        let start = self.netz.ort.len() as i32;
        let n = mass.map(|m| (m / SCHRITT).round().max(2.) as i32);
        let (s, c) = dreh.sin_cos();
        let farbe = Color { a: farbe.a * (0.42 + 0.14 * puls), ..farbe };
        for i in 0..=n[1] {
            for k in 0..=n[0] {
                let [x, z] = [(k, 0), (i, 1)].map(|(i, a)| (i as f32 / n[a] as f32 - 0.5) * (mass[a] - 0.12));
                let rand = (mass[0] / 2. - x.abs()).min(mass[1] / 2. - z.abs());
                self.netz.punkt(auf(welt, [ort[0] + x * c + z * s, ort[1] - x * s + z * c]), Vector3::UP, farbe, Vector2::new(rand, 0.), Vector2::new(0., art));
            }
        }
        self.netz.haut(start, n[1] + 1, n[0] + 1, false);
    }
    /// Finds the borders anew when land was gained or lost, beside the game.
    pub fn vermessen(&mut self, welt: &Welt) {
        match crate::heil::bote(&mut self.vermesser, false) {
            Some(Ok(neu)) => (self.grenze, self.gelegt) = (neu, false),
            // The old rope stays until land is gained or lost again.
            Some(Err(())) => self.grenze.eigen = welt.land.gebiete.iter().map(|g| g.eigen).collect(),
            None => (),
        }
        let gleich = self.grenze.eigen.len() == welt.land.gebiete.len() && self.grenze.eigen.iter().zip(&welt.land.gebiete).all(|(a, g)| *a == g.eigen);
        if gleich || self.vermesser.is_some() {
            return;
        }
        let land = welt.land.clone();
        let (hin, her) = channel();
        self.vermesser = Some(her);
        std::thread::spawn(move || {
            let gebiete = (0..land.gebiete.len()).map(|g| umriss(|p| land.im_gebiet(p, g))).collect();
            hin.send(Grenze { eigen: land.gebiete.iter().map(|g| g.eigen).collect(), unser: umriss(|p| land.eigenes(p)), gebiete })
        });
    }
    /// The rope around our land, or none.
    pub fn grenze(&mut self, welt: &Welt, da: bool) {
        self.seil.set_visible(da);
        // Laid anew each time it is asked for: meanwhile a road or a bridge may lie there.
        self.gelegt &= da;
        if !da || self.gelegt {
            return;
        }
        self.gelegt = true;
        let hand = std::mem::take(&mut self.netz);
        let mut steine = vec![];
        for s in self.grenze.unser.clone() {
            self.hof(welt, &s, 1.6, Color { a: ton::SEIL.a * 0.25, ..ton::SEIL });
            self.band(welt, &s, 0.14, ton::SEIL, false);
            // Border stones, about every ten metres.
            let mut weg = 5.;
            for p in s.windows(2) {
                weg += regeln::abstand(p[0], p[1]);
                if weg > 10. && welt.land.y(p[1]) > 0.3 && welt.land.bachspiegel(p[1]).is_none() {
                    weg = 0.;
                    let w = (p[1][0] - p[0][0]).atan2(p[1][1] - p[0][1]);
                    // On our side of the rope.
                    let hier = |s: f32| [p[1][0] + s * w.cos(), p[1][1] - s * w.sin()];
                    let o = if welt.land.eigenes(hier(0.45)) > welt.land.eigenes(hier(-0.45)) { hier(0.45) } else { hier(-0.45) };
                    steine.push(Transform3D::new(Basis::from_axis_angle(Vector3::UP, w), Vector3::new(o[0], welt.land.y(o), o[1])));
                }
            }
        }
        self.netz.lade_in(&mut self.seilnetz);
        self.netz = hand;
        self.steine.set_instance_count(steine.len() as i32);
        steine.iter().enumerate().for_each(|(i, t)| self.steine.set_instance_transform(i as i32, *t));
    }
    /// The line around one territory.
    pub fn gebiet(&mut self, welt: &Welt, g: usize, farbe: Color) {
        for s in self.grenze.gebiete.get(g).cloned().unwrap_or_default() {
            let (Some(p), Some(q)) = (s.get(s.len() / 2), quer(&s, false).get(s.len() / 2).copied()) else { continue };
            let drin = |k: f32| welt.land.im_gebiet([p[0] + q.x * k, p[1] + q.y * k], g);
            // Inside, or the rope of our own border would lie on it.
            let innen = if drin(0.5) > drin(-0.5) { 0.5 } else { -0.5 };
            self.neben(welt, &s, innen, 0.42, farbe);
        }
    }
    /// Uploads what was drawn since the last picture.
    pub fn fertig(&mut self) {
        let leer = self.netz.index.is_empty();
        if leer && self.leer {
            return;
        }
        self.leer = leer;
        self.netz.lade_in(&mut self.mesh);
        self.knoten.set_visible(!leer);
        self.netz = Netz::default();
    }
}
/// A hewn post, waist-high, with a cap that sheds the rain.
fn grenzstein() -> Gd<ArrayMesh> {
    let mut s = SurfaceTool::new_gd();
    s.begin(PrimitiveType::TRIANGLES);
    // Wide to narrow; the last ring closes over the middle.
    let ringe = [(0.24, -0.3), (0.20, 0.76), (0.24, 0.80), (0.23, 0.90), (0.10, 1.04), (0., 1.05)];
    for w in ringe.windows(2) {
        for k in 0..8 {
            // Four sides with their edges broken.
            let ecke = |k: usize, (r, h): (f32, f32)| {
                let (a, b) = [(-1., -0.7), (-0.7, -1.), (0.7, -1.), (1., -0.7), (1., 0.7), (0.7, 1.), (-0.7, 1.), (-1., 0.7)][k % 8];
                Vector3::new(a * r, h, b * r * 0.8)
            };
            let (a, b, c, d) = (ecke(k, w[0]), ecke(k + 1, w[0]), ecke(k + 1, w[1]), ecke(k, w[1]));
            let n = crate::formen::richtung((c - a).cross(b - a), Vector3::UP);
            for p in [a, b, c, a, c, d] {
                s.set_normal(n);
                s.set_color(Color::WHITE);
                s.set_uv(Vector2::ZERO);
                s.add_vertex(p);
            }
        }
    }
    s.commit().unwrap()
}
fn kreis(o: Ort, r: f32) -> Vec<Ort> {
    let n = (r * 6.).clamp(24., 160.) as usize;
    (0..n).map(|k| k as f32 / n as f32 * TAU).map(|w| [o[0] + r * w.sin(), o[1] + r * w.cos()]).collect()
}
/// Round the edge of a plot, its corners a little rounded.
fn umlauf(ort: Ort, dreh: f32, mass: [f32; 2]) -> Vec<Ort> {
    let (s, c) = dreh.sin_cos();
    let r = 0.5f32.min(mass[0].min(mass[1]) / 4.);
    let (w, t) = (mass[0] / 2. - r, mass[1] / 2. - r);
    [[-w, -t], [w, -t], [w, t], [-w, t]]
        .into_iter()
        .enumerate()
        .flat_map(|(i, m)| (0..5).map(move |k| (m, (i as f32 + 2. + k as f32 / 4.) * TAU / 4.)))
        .map(|(m, a)| [m[0] + r * a.cos(), m[1] + r * a.sin()])
        .map(|q| [ort[0] + q[0] * c + q[1] * s, ort[1] - q[0] * s + q[1] * c])
        .collect()
}
/// Where the border crosses the sides of a square it is drawn straight through.
fn umriss(drin: impl Fn(Ort) -> f32) -> Vec<Vec<Ort>> {
    let mut l = vec![];
    let hoch = |x: i32, z: i32| drin([x as f32 * 2., z as f32 * 2.]);
    let mut reihe: Vec<f32> = (-63..=63).map(|x| hoch(x, -63)).collect();
    for z in -63..63 {
        let naechste: Vec<f32> = (-63..=63).map(|x| hoch(x, z + 1)).collect();
        for x in -63..63 {
            let i = (x + 63) as usize;
            let ecken = [(x, z, reihe[i]), (x + 1, z, reihe[i + 1]), (x + 1, z + 1, naechste[i + 1]), (x, z + 1, naechste[i])];
            let mut punkte = vec![];
            for k in 0..4 {
                // The same end first from both squares, so that the ends meet.
                let (mut a, mut b) = (ecken[k], ecken[(k + 1) % 4]);
                if (a.2 > 0.) == (b.2 > 0.) {
                    continue;
                }
                if (b.0, b.1) < (a.0, a.1) {
                    std::mem::swap(&mut a, &mut b);
                }
                let t = a.2 / (a.2 - b.2);
                punkte.push([a.0 as f32 * 2. + (b.0 - a.0) as f32 * 2. * t, a.1 as f32 * 2. + (b.1 - a.1) as f32 * 2. * t]);
            }
            l.extend(punkte.chunks_exact(2).map(|p| [p[0], p[1]]));
        }
        reihe = naechste;
    }
    linien(l)
}
/// Joins the edges of the fields to long lines and rounds their steps off.
fn linien(kanten: Vec<[Ort; 2]>) -> Vec<Vec<Ort>> {
    let k = |p: Ort| ((p[0] * 64.).round() as i32, (p[1] * 64.).round() as i32);
    let mut an: std::collections::HashMap<(i32, i32), Vec<usize>> = Default::default();
    for (i, s) in kanten.iter().enumerate() {
        s.iter().for_each(|p| an.entry(k(*p)).or_default().push(i));
    }
    let mut frei = vec![true; kanten.len()];
    let mut alle = vec![];
    // Open ends first, what is left are circles.
    let mut anfang: Vec<(Ort, usize)> = kanten.iter().enumerate().flat_map(|(i, s)| s.map(|p| (p, i))).collect();
    anfang.sort_by_key(|(p, _)| (an[&k(*p)].len() == 2) as u8);
    for (p, i) in anfang {
        if !frei[i] {
            continue;
        }
        let (mut l, mut hier, mut naechste) = (vec![p], p, Some(i));
        while let Some(i) = naechste {
            frei[i] = false;
            hier = if k(kanten[i][0]) == k(hier) { kanten[i][1] } else { kanten[i][0] };
            l.push(hier);
            naechste = an[&k(hier)].iter().copied().find(|&j| frei[j]).filter(|_| an[&k(hier)].len() == 2);
        }
        let n = l.len();
        let rund = n > 3 && k(l[0]) == k(l[n - 1]);
        for _ in 0..6 {
            let alt = l.clone();
            for j in 0..n {
                let (a, b) = match j {
                    _ if (j == 0 || j == n - 1) && rund => (alt[n - 2], alt[1]),
                    _ if j == 0 || j == n - 1 => continue,
                    _ => (alt[j - 1], alt[j + 1]),
                };
                l[j] = [0, 1].map(|q| alt[j][q] * 0.5 + (a[q] + b[q]) * 0.25);
            }
        }
        alle.push(l);
    }
    alle
}
