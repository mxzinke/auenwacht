//! What one must see of guards and robbers when it gets serious: their light, and what a night leaves behind.
use crate::leute::Leute;
use godot::classes::decal::DecalTexture;
use godot::classes::light_3d::Param;
use godot::classes::*;
use godot::prelude::*;
use regeln::leute::Rolle;
use regeln::{Mensch, Ort, Welt, abstand};
use std::collections::HashMap;

/// So many lamps are real, for the fights first and then for those nearest to the eye. The others only paint the ground.
const LAMPEN: usize = 4;

struct Lampe {
    licht: Gd<OmniLight3D>,
    /// Whose lantern it is, and how far it has been turned up.
    wer: Option<u32>,
    kraft: f32,
}
/// Somebody with a lantern.
struct Quelle {
    ort: Vector3,
    boden: Vector3,
    weit: f32,
    kampf: bool,
}
pub struct Truppe {
    wurzel: Gd<Node3D>,
    lampen: Vec<Lampe>,
    /// The painted glow on the ground, by guard, and how strong it is.
    scheine: HashMap<u32, (Gd<Decal>, f32)>,
    schein: Gd<GradientTexture2D>,
    zeit: f32,
    beutel: HashMap<u32, Beutel>,
    funkeln: Gd<Texture2D>,
    /// Where the band sits tonight before it comes, and the place in the rules it was found for.
    feuer: Option<(Ort, Ort)>,
    faehnchen: HashMap<u32, Faehnchen>,
}
/// A purse in the grass and the glint on its coins.
struct Beutel {
    knoten: Gd<Node3D>,
    glanz: Gd<Sprite3D>,
}
/// Where a guard was told to stand.
struct Faehnchen {
    knoten: Gd<Node3D>,
    tuch: Gd<Node3D>,
    ort: Ort,
}
/// Bright in the middle, gone at the rim.
fn hof() -> Gd<GradientTexture2D> {
    let mut g = Gradient::new_gd();
    g.set_color(0, Color::from_rgb(1., 0.62, 0.3));
    g.set_color(1, Color::from_rgba(0., 0., 0., 0.));
    g.add_point(0.3, Color::from_rgba(0.62, 0.34, 0.14, 0.62));
    g.add_point(0.65, Color::from_rgba(0.16, 0.075, 0.025, 0.16));
    let mut t = GradientTexture2D::new_gd();
    t.set_gradient(&g);
    t.set_fill(gradient_texture_2d::Fill::RADIAL);
    t.set_fill_from(Vector2::new(0.5, 0.5));
    t.set_fill_to(Vector2::new(1., 0.5));
    (t.set_width(128), t.set_height(128));
    t
}
impl Truppe {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Truppe");
        eltern.add_child(&wurzel);
        let lampen = (0..LAMPEN)
            .map(|_| {
                let mut licht = OmniLight3D::new_alloc();
                // Paler than a flame, or the blue of the guards would turn grey in it.
                licht.set_color(Color::from_rgb(1., 0.8, 0.56));
                licht.set_param(Param::ATTENUATION, 0.9);
                licht.set_visible(false);
                wurzel.add_child(&licht);
                Lampe { licht, wer: None, kraft: 0. }
            })
            .collect();
        Self { wurzel, lampen, scheine: HashMap::new(), schein: hof(), zeit: 0., beutel: HashMap::new(), funkeln: funkeln(), feuer: None, faehnchen: HashMap::new() }
    }
    pub fn zeige(&mut self, welt: &Welt, leute: &Leute, auge: Vector3, nacht: f32, dt: f32) {
        self.zeit += dt;
        self.leuchten(welt, leute, auge, nacht, dt);
        self.beutel(welt, auge, nacht);
    }
    /// Lost in flight, still full: small, but it glints until somebody bends down for it.
    fn beutel(&mut self, welt: &Welt, auge: Vector3, nacht: f32) {
        self.beutel.retain(|id, b| {
            let da = welt.beutel.iter().any(|x| x.id == *id);
            if !da {
                b.knoten.queue_free();
            }
            da
        });
        for x in &welt.beutel {
            let zeit = self.zeit + x.id as f32 * 1.7;
            let b = self.beutel.entry(x.id).or_insert_with(|| {
                let mut knoten = Node3D::new_alloc();
                knoten.set_position(Vector3::new(x.ort[0], welt.boden_hoehe(x.ort), x.ort[1]));
                knoten.set_rotation(Vector3::new(0., x.id as f32 * 2.4, 0.));
                // Tipped over, and the coins have rolled out of its mouth. Larger than life, or the grass would swallow it.
                let mut dinge = vec![("beutel", Vector3::new(0., 0.15, 0.), Basis::from_axis_angle(Vector3::RIGHT, 1.22), 1.7)];
                for k in 0..6 {
                    let (w, r) = (k as f32 * 2.4, 0.04 + 0.038 * k as f32);
                    let liegt = Basis::from_axis_angle(Vector3::UP, w) * Basis::from_axis_angle(Vector3::RIGHT, 1.571 + 0.12 * (w * 3.).sin());
                    dinge.push(("muenze", Vector3::new(r * w.sin(), 0.05 + 0.014 * (k % 3) as f32, 0.34 + r * w.cos()), liegt, 2.1));
                }
                for (name, ort, dreh, mass) in dinge {
                    let Some(mesh) = crate::haeuser::geraet(name) else { continue };
                    let mut m = MeshInstance3D::new_alloc();
                    m.set_mesh(&mesh);
                    m.set_transform(Transform3D::new(dreh.scaled(Vector3::ONE * mass), ort));
                    crate::formen::sicht(&m, 0., 60.);
                    knoten.add_child(&m);
                }
                let mut glanz = Sprite3D::new_alloc();
                glanz.set_texture(&self.funkeln);
                glanz.set_billboard_mode(base_material_3d::BillboardMode::ENABLED);
                glanz.set_draw_flag(sprite_base_3d::DrawFlags::SHADED, false);
                glanz.set_cast_shadows_setting(geometry_instance_3d::ShadowCastingSetting::OFF);
                knoten.add_child(&glanz);
                self.wurzel.add_child(&knoten);
                Beutel { knoten, glanz }
            });
            // Every two seconds and a bit the light catches a coin. From afar it has to be larger to be seen at all.
            let t = (zeit * 0.42).fract();
            let auf = (1. - (t - 0.22).abs() / 0.22).clamp(0., 1.);
            let ort = b.knoten.get_position();
            let weit = ort.distance_to(auge);
            b.glanz.set_visible(auf > 0. && weit < 120.);
            // Before the blades of grass, not between them.
            let muenzen = b.knoten.get_basis() * Vector3::new(0., 0.16, 0.36);
            b.glanz.set_global_position(ort + muenzen + (auge - ort).normalized() * 0.9f32.min(weit * 0.3));
            b.glanz.set_pixel_size(0.0006 * (2. + weit).min(60.) * (0.35 + 0.65 * auf));
            b.glanz.set_rotation(Vector3::new(0., 0., zeit));
            b.glanz.set_modulate(Color::from_rgba(1., 0.86, 0.42, auf * (1. - 0.35 * nacht)));
        }
    }
    /// The band that comes tonight sits at its fire, for those who have heard of it.
    pub fn feuer(&mut self, welt: &Welt) -> Option<(Ort, u16)> {
        let start = lagert(welt)?;
        if self.feuer.is_none_or(|f| f.0 != start.0) {
            self.feuer = Some((start.0, feuerstelle(welt, start.0)));
        }
        self.feuer.map(|f| (f.1, start.1))
    }
    /// A pennant for each guard who was sent to a place: seen while one gives orders, and as long as the horn blows.
    pub fn faehnchen(&mut self, welt: &Welt, zeigt: impl Fn(&Mensch) -> bool, dt: f32) {
        let posten = |id: u32| welt.wer(id).filter(|m| m.tot.is_none() && welt.ist_wache(m) && zeigt(m)).and_then(|m| m.posten);
        self.faehnchen.retain(|id, f| {
            let da = posten(*id) == Some(f.ort);
            if !da {
                f.knoten.queue_free();
            }
            da
        });
        for m in &welt.leute {
            let Some(o) = posten(m.id) else { continue };
            // Several at one spot stand side by side.
            let nr = self.faehnchen.iter().filter(|(id, f)| **id != m.id && abstand(f.ort, o) < 0.6).count();
            let f = self.faehnchen.entry(m.id).or_insert_with(|| {
                let w = nr as f32 * 2.4;
                let r = if nr == 0 { 0. } else { 0.5 };
                let p = [o[0] + r * w.sin(), o[1] + r * w.cos()];
                let y = if m.hoch >= 1. { welt.gang_y(p) } else { welt.boden_hoehe(p) };
                let (mut knoten, tuch) = wimpel();
                knoten.set_position(Vector3::new(p[0], y, p[1]));
                knoten.set_scale(Vector3::ONE * 0.01);
                self.wurzel.add_child(&knoten);
                Faehnchen { knoten, tuch, ort: o }
            });
            let s = f.knoten.get_scale().y;
            if s < 1. {
                f.knoten.set_scale(Vector3::ONE * (s + 6. * dt.max(0.005)).min(1.));
            }
            let t = self.zeit * 2.1 + m.id as f32;
            f.tuch.set_rotation(Vector3::new(0., 0.7 + 0.3 * (t * 0.6).sin(), 0.05 * (t * 2.3).sin()));
        }
    }
    /// Whose pennant is under the mouse.
    pub fn faehnchen_bei(&self, k: &Gd<Camera3D>, maus: Vector2) -> Option<u32> {
        self.faehnchen
            .iter()
            .filter_map(|(id, f)| {
                let p = f.knoten.get_position();
                if k.is_position_behind(p) {
                    return None;
                }
                let (u, o) = (k.unproject_position(p), k.unproject_position(p + Vector3::UP * 1.9));
                let t = ((maus - u).dot(o - u) / (o - u).length_squared().max(1.)).clamp(0., 1.);
                let d = (maus - u.lerp(o, t)).length();
                (d < ((o - u).length() * 0.3).clamp(12., 40.)).then_some((d, *id))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|x| x.1)
    }
    fn leuchten(&mut self, welt: &Welt, leute: &Leute, auge: Vector3, nacht: f32, dt: f32) {
        let mut quellen: HashMap<u32, Quelle> = HashMap::new();
        for (id, ort) in leute.laternen() {
            let Some(p) = leute.ort(id) else { continue };
            // A fight stands in the light: from above and between the two both faces are lit.
            let gegner = welt.wer(id).and_then(|m| m.gegner).and_then(|g| leute.ort(g));
            quellen.insert(id, match gegner {
                Some(g) => Quelle { ort: (p + g) * 0.5 + Vector3::UP * 2.1, boden: (p + g) * 0.5, weit: 8.5, kampf: true },
                None => Quelle { ort: ort + Vector3::UP * 0.5, boden: p, weit: 6.5, kampf: false },
            });
        }
        let mut reihe: Vec<_> = quellen.iter().map(|(id, q)| (!q.kampf, q.ort.distance_to(auge), *id)).filter(|r| r.1 < 90.).collect();
        reihe.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        // Two fights side by side share a lamp.
        let mut dran: Vec<u32> = vec![];
        for (_, _, id) in reihe {
            if dran.len() < LAMPEN && dran.iter().all(|d| quellen[d].ort.distance_to(quellen[&id].ort) > 2.6) {
                dran.push(id);
            }
        }
        for l in &mut self.lampen {
            let gilt = l.wer.is_some_and(|w| dran.contains(&w));
            l.kraft = (l.kraft + if gilt { 3. } else { -4. } * dt).clamp(0., 1.);
            if gilt {
                dran.retain(|d| Some(*d) != l.wer);
            } else if l.kraft <= 0. {
                l.wer = None;
            }
        }
        for l in &mut self.lampen {
            if l.wer.is_none() {
                l.wer = dran.pop();
                if let Some(q) = l.wer.and_then(|w| quellen.get(&w)) {
                    l.licht.set_position(q.ort);
                }
            }
            let q = l.wer.and_then(|w| quellen.get(&w));
            if let Some(q) = q {
                // From the belt up between the two it glides.
                let alt = l.licht.get_position();
                l.licht.set_position(alt.lerp(q.ort, 1. - (-9. * dt).exp()));
                l.licht.set_param(Param::RANGE, q.weit);
            }
            let an = l.kraft * nacht > 0.01;
            if l.licht.is_visible() != an {
                l.licht.set_visible(an);
            }
            if an {
                let t = self.zeit + l.wer.unwrap_or(0) as f32;
                let flackert = 1. + 0.05 * (t * 9.1).sin() + 0.04 * (t * 23.7).sin();
                l.licht.set_param(Param::ENERGY, 1.5 * l.kraft * nacht * flackert);
            }
        }
        for (id, q) in &quellen {
            let (d, kraft) = self.scheine.entry(*id).or_insert_with(|| {
                let mut d = Decal::new_alloc();
                d.set_texture(DecalTexture::ALBEDO, &self.schein);
                d.set_texture(DecalTexture::EMISSION, &self.schein);
                d.set_albedo_mix(0.);
                d.set_normal_fade(0.35);
                d.set_enable_distance_fade(true);
                d.set_distance_fade_begin(80.);
                d.set_distance_fade_length(30.);
                self.wurzel.add_child(&d);
                (d, 0.)
            });
            *kraft = (*kraft + 3. * dt).min(1.);
            d.set_size(Vector3::new(q.weit * 1.05, 2.4, q.weit * 1.05));
            let alt = d.get_position();
            d.set_position(if *kraft > 3.5 * dt { alt.lerp(q.boden, 1. - (-12. * dt).exp()) } else { q.boden });
            d.set_emission_energy(if q.kampf { 0.5 } else { 0.3 } * *kraft * nacht);
        }
        self.scheine.retain(|id, (d, kraft)| {
            if !quellen.contains_key(id) {
                *kraft -= 3. * dt;
                d.set_emission_energy(0.3 * kraft.max(0.) * nacht);
            }
            let da = *kraft > 0.;
            if !da {
                d.queue_free();
            }
            da
        });
    }
}
/// Who is coming tonight, if the village has got wind of it: from six on they sit at the edge of the valley.
fn lagert(welt: &Welt) -> Option<(Ort, u16)> {
    let v = welt.vorhaben.as_ref().filter(|v| v.koepfe > 0 && welt.stunde() >= 18.)?;
    matches!(welt.gehoertes().or(welt.getuschel())?.was, regeln::nacht::Klatsch::Raeuber(..)).then_some((v.start, v.koepfe))
}
/// Nobody makes a fire on the road one is to come along. Near by, where there is room, and as many trees around as can be.
fn feuerstelle(welt: &Welt, start: Ort) -> Ort {
    let baeume: Vec<Ort> = welt.land.baeume.iter().filter(|b| b.gefaellt.is_none() && abstand(b.ort, start) < 24.).map(|b| b.ort).collect();
    let wert = |o: Ort| {
        let rund = |r: f32, n: usize| (0..n).map(move |k| k as f32 * std::f32::consts::TAU / n as f32).map(move |w| [o[0] + r * w.sin(), o[1] + r * w.cos()]);
        let platz = [o].into_iter().chain(rund(1.2, 6)).chain(rund(2.6, 10)).all(|p| welt.karte_frei(p) && welt.strasse_frei(p).is_ok() && welt.land.fest(p) == 0);
        let eben = rund(2.4, 8).map(|p| (welt.land.y(p) - welt.land.y(o)).abs()).fold(0., f32::max);
        let nah = baeume.iter().map(|b| abstand(*b, o)).fold(99., f32::min);
        (platz && eben < 0.5 && nah > 2.9).then(|| baeume.iter().filter(|b| abstand(**b, o) < 9.).count() as f32 - 0.35 * abstand(o, start) - 3. * eben)
    };
    (0..140)
        .map(|k| (k as f32 * 2.4, 1.25 * (k as f32).sqrt()))
        .map(|(w, r)| [start[0] + r * w.sin(), start[1] + r * w.cos()])
        .filter_map(|o| Some((wert(o)?, o)))
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(start, |x| x.1)
}
/// A thin pole with a blue pennant, the colours of the guard, about as high as a man.
fn wimpel() -> (Gd<Node3D>, Gd<Node3D>) {
    let farbe = |c: Color| {
        let mut m = StandardMaterial3D::new_gd();
        m.set_albedo(c);
        m.set_roughness(0.9);
        m.set_cull_mode(base_material_3d::CullMode::DISABLED);
        m
    };
    let mut knoten = Node3D::new_alloc();
    let mut stock = CylinderMesh::new_gd();
    (stock.set_top_radius(0.017), stock.set_bottom_radius(0.022), stock.set_height(2.15));
    stock.set_radial_segments(8);
    stock.set_material(&farbe(Color::from_rgb(0.42, 0.27, 0.15)));
    let mut s = MeshInstance3D::new_alloc();
    s.set_mesh(&stock);
    s.set_position(Vector3::UP * 0.9);
    knoten.add_child(&s);
    let mut knauf = SphereMesh::new_gd();
    (knauf.set_radius(0.036), knauf.set_height(0.072));
    (knauf.set_radial_segments(10), knauf.set_rings(5));
    knauf.set_material(&farbe(Color::from_rgb(0.86, 0.62, 0.2)));
    let mut kn = MeshInstance3D::new_alloc();
    kn.set_mesh(&knauf);
    kn.set_position(Vector3::UP * 1.99);
    knoten.add_child(&kn);
    // The cloth: a wedge in soft waves with a light hem, glowing a little so that it is found at night.
    let mut form = SurfaceTool::new_gd();
    form.begin(mesh::PrimitiveType::TRIANGLES);
    let p = |u: f32, v: f32| Vector3::new(0.015 + 0.74 * u, 1.9 - 0.21 * u - 0.42 * v * (1. - u), 0.055 * u * (u * 7.5 + v * 0.8).sin());
    let n = 9;
    let blau = |v: f32, u: f32| if !(0.12..0.88).contains(&v) || u > 0.9 { Color::from_rgb(0.9, 0.74, 0.4) } else { Color::from_rgb(0.16, 0.4, 0.78) };
    for i in 0..n {
        for (v0, v1) in [(0., 0.12), (0.12, 0.88), (0.88, 1.)] {
            let (a, b) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            for (u, v) in [(a, v0), (b, v0), (b, v1), (a, v0), (b, v1), (a, v1)] {
                form.set_color(blau((v0 + v1) * 0.5, (a + b) * 0.5));
                form.add_vertex(p(u, v));
            }
        }
    }
    form.generate_normals();
    let mut stoff = farbe(Color::WHITE);
    stoff.set_flag(base_material_3d::Flags::ALBEDO_FROM_VERTEX_COLOR, true);
    stoff.set_feature(base_material_3d::Feature::EMISSION, true);
    stoff.set_emission(Color::from_rgb(0.05, 0.13, 0.27));
    let mut tuch = MeshInstance3D::new_alloc();
    if let Some(m) = form.commit() {
        tuch.set_mesh(&m);
    }
    tuch.set_material_override(&stoff);
    knoten.add_child(&tuch);
    (knoten, tuch.upcast())
}
/// A star of light with four thin rays.
fn funkeln() -> Gd<Texture2D> {
    const N: usize = 64;
    let mut d = PackedByteArray::new();
    d.resize(N * N * 4);
    for (i, p) in d.as_mut_slice().chunks_exact_mut(4).enumerate() {
        let (x, y) = (((i % N) as f32 + 0.5) / 32. - 1., ((i / N) as f32 + 0.5) / 32. - 1.);
        let strahl = |a: f32, b: f32| (1. - a.abs()).max(0.).powi(2) * (-(b * 22.).powi(2)).exp();
        let a = (strahl(x, y) + strahl(y, x) + (1. - x.hypot(y) * 3.).max(0.)).min(1.);
        p.copy_from_slice(&[255, 255, 255, (a * 255.) as u8]);
    }
    let mut b = Image::create_from_data(N as i32, N as i32, false, image::Format::RGBA8, &d).unwrap();
    b.generate_mipmaps();
    ImageTexture::create_from_image(&b).unwrap().upcast()
}
/// Three small dots for the life somebody has left, blue for ours and red for theirs, each with a dark rim for any ground.
fn punkte(noch: usize, feind: bool) -> Gd<Texture2D> {
    const N: usize = 96;
    let voll = if feind { [236., 62., 38.] } else { [96., 178., 255.] };
    let mut d = PackedByteArray::new();
    d.resize(N * N * 4);
    for (i, p) in d.as_mut_slice().chunks_exact_mut(4).enumerate() {
        let (x, y) = ((i % N) as f32 + 0.5, (i / N) as f32 + 0.5);
        for k in 0..3 {
            let r = (x - 17. - 31. * k as f32).hypot(y - 79.);
            let a = (16.5 - r).clamp(0., 1.);
            if a <= 0. {
                continue;
            }
            let innen = (11.5 - r).clamp(0., 1.);
            // Lit from above like the other signs.
            let licht = 1. + 0.22 * ((79. - y) / 11.).clamp(-1., 1.);
            let f = if k < noch { voll.map(|c| c * licht) } else { [74., 62., 54.] };
            let rand = [26., 18., 14.];
            for c in 0..3 {
                p[c] = (rand[c] + (f[c] - rand[c]) * innen).clamp(0., 255.) as u8;
            }
            p[3] = (255. * a * if k < noch { 1. } else { 0.85 }) as u8;
        }
    }
    let mut b = Image::create_from_data(N as i32, N as i32, false, image::Format::RGBA8, &d).unwrap();
    b.generate_mipmaps();
    ImageTexture::create_from_image(&b).unwrap().upcast()
}
/// The signs for the life of this one, or nothing if there is nothing to worry about.
pub fn leben(welt: &Welt, m: &Mensch, bilder: &mut HashMap<String, Option<Gd<Texture2D>>>) -> Option<Gd<Texture2D>> {
    let feind = matches!(m.rolle, Rolle::Raeuber(_)) && !welt.ist_dieb(m);
    if m.tot.is_some() || m.drin.is_some() || !feind && !welt.ist_wache(m) && m.wund == 0 || m.gegner.is_none() && m.leben > 0.97 {
        return None;
    }
    let noch = ((m.leben * 3.).ceil() as usize).clamp(1, 3);
    bilder.entry(format!("leben/{noch}{feind}")).or_insert_with(|| Some(punkte(noch, feind))).clone()
}
/// The free place for a round sign of this radius, as near as can be to where it would like to be.
pub fn freier_platz(wunsch: Vector2, r: f32, belegt: &[Rect2], rahmen: impl Fn(Vector2) -> bool) -> Vector2 {
    let frei = |p: Vector2| {
        rahmen(p)
            && belegt.iter().all(|b| {
                let q = Vector2::new(p.x.clamp(b.position.x, b.position.x + b.size.x), p.y.clamp(b.position.y, b.position.y + b.size.y));
                (q - p).length() >= r
            })
    };
    // Up is best, then a little to the side.
    (0..40)
        .flat_map(|k| {
            let weit = k as f32 * 14.;
            [0., 0.5, -0.5, 1., -1., 1.57, -1.57, 2.4, -2.4].map(|w: f32| wunsch + Vector2::new(w.sin(), -w.cos()) * weit)
        })
        .find(|&p| frei(p))
        .unwrap_or(wunsch)
}
