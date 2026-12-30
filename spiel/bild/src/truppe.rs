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
    /// One light for the torch of each band, with the glow it throws on the ground.
    fackeln: HashMap<u32, (Gd<OmniLight3D>, Gd<Decal>, f32)>,
    zeit: f32,
    beutel: HashMap<u32, Beutel>,
    funkeln: Gd<Texture2D>,
    faehnchen: Vec<Faehnchen>,
    /// The flag of each Rotte, carried by one of them.
    feldzeichen: HashMap<u32, Feldzeichen>,
    /// What a thief pulls over his head when he believes nobody sees him then.
    sack: Option<(Gd<MeshInstance3D>, f32)>,
    steuer: crate::steuerbeutel::Steuerbeutel,
}
/// A purse in the grass and the glint on its coins.
struct Beutel {
    knoten: Gd<Node3D>,
    glanz: Gd<Sprite3D>,
}
/// Where guards were told to stand: one pennant for all who hold the same place.
struct Faehnchen {
    wer: Vec<u32>,
    knoten: Gd<Node3D>,
    ort: Ort,
}
struct Feldzeichen {
    knoten: Gd<Node3D>,
    unser: bool,
    /// Which cloth it is made with.
    lage: u8,
}
/// How high the flag of a Rotte reaches, in metres.
const FLAGGE: f32 = 2.9;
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
                crate::lampen::melde(&mut licht);
                Lampe { licht, wer: None, kraft: 0. }
            })
            .collect();
        Self {
            wurzel,
            lampen,
            scheine: HashMap::new(),
            schein: hof(),
            fackeln: HashMap::new(),
            zeit: 0.,
            beutel: HashMap::new(),
            funkeln: funkeln(),
            faehnchen: vec![],
            feldzeichen: HashMap::new(),
            sack: None,
            steuer: Default::default(),
        }
    }
    pub fn zeige(&mut self, welt: &Welt, leute: &Leute, auge: Vector3, nacht: f32, dt: f32) {
        self.zeit += dt;
        self.leuchten(welt, leute, auge, nacht, dt);
        self.fackelschein(leute, nacht, dt);
        self.beutel(welt, auge, nacht);
        self.sack(welt, leute, dt);
        self.steuer.zeige(&mut self.wurzel, welt, leute, dt);
    }
    /// Whom I do not see, he does not see me either.
    fn sack(&mut self, welt: &Welt, leute: &Leute, dt: f32) {
        let kopf = welt.leute.iter().find(|m| welt.versteckt(m)).and_then(|m| Some((leute.kopf(m.id)?, m.blick)));
        let Some((kopf, blick)) = kopf else {
            if let Some((mut k, _)) = self.sack.take() {
                k.queue_free();
            }
            return;
        };
        let (k, auf) = self.sack.get_or_insert_with(|| {
            let mut k = MeshInstance3D::new_alloc();
            if let Some(m) = sackform() {
                k.set_mesh(&m);
            }
            let mut s = StandardMaterial3D::new_gd();
            s.set_roughness(0.95);
            s.set_flag(base_material_3d::Flags::ALBEDO_FROM_VERTEX_COLOR, true);
            s.set_flag(base_material_3d::Flags::SRGB_VERTEX_COLOR, true);
            s.set_cull_mode(base_material_3d::CullMode::DISABLED);
            k.set_material_override(&s);
            crate::lampen::bescheint(&mut k);
            self.wurzel.add_child(&k);
            (k, 0.)
        });
        // Pulled down in a third of a second. It breathes, and now and then he looks to the other side.
        *auf += dt;
        let t = (*auf / 0.35).min(1.);
        let zieht = 1. - t * t * (3. - 2. * t);
        let schaut = 0.5 * (*auf * 0.9).sin().signum() * ((*auf * 0.9).sin().abs() * 4.).min(1.);
        let atem = 1. + 0.018 * (*auf * 4.2).sin();
        let dreh = Basis::from_axis_angle(Vector3::UP, blick + schaut * t);
        k.set_transform(Transform3D::new(dreh * Basis::from_scale(Vector3::new(atem, 1. - 0.6 * zieht, atem)), kopf.origin + Vector3::UP * 0.42 * zieht));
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
                // Tipped over, and the coins have rolled out of its mouth. A little larger than life, or the grass would swallow it.
                let mut dinge = vec![("beutel", Vector3::new(0., 0.06, 0.), Basis::from_axis_angle(Vector3::RIGHT, 1.22), 0.65)];
                for k in 0..6 {
                    let (w, r) = (k as f32 * 2.4, 0.03 + 0.026 * k as f32);
                    let liegt = Basis::from_axis_angle(Vector3::UP, w) * Basis::from_axis_angle(Vector3::RIGHT, 1.571 + 0.12 * (w * 3.).sin());
                    dinge.push(("muenze", Vector3::new(r * w.sin(), 0.05 + 0.014 * (k % 3) as f32, 0.17 + r * w.cos()), liegt, 1.25));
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
                knoten.hide();
                Beutel { knoten, glanz }
            });
            // It slips out of the belt when he hits the ground.
            let faellt = |m: &regeln::Mensch| m.tot().is_some_and(|t| t < 1.) && regeln::abstand(m.ort, x.ort) < 2.;
            if !b.knoten.is_visible() && !welt.leute.iter().any(faellt) {
                b.knoten.show();
            }
            // Every two seconds and a bit the light catches a coin. From afar it has to be larger to be seen at all.
            let t = (zeit * 0.42).fract();
            let auf = (1. - (t - 0.22).abs() / 0.22).clamp(0., 1.);
            let ort = b.knoten.get_position();
            let weit = ort.distance_to(auge);
            b.glanz.set_visible(auf > 0. && weit < 120.);
            // Before the blades of grass, not between them.
            let muenzen = b.knoten.get_basis() * Vector3::new(0., 0.1, 0.19);
            b.glanz.set_global_position(ort + muenzen + crate::formen::richtung(auge - ort, Vector3::UP) * 0.9f32.min(weit * 0.3));
            b.glanz.set_pixel_size(0.0006 * (2. + weit).min(60.) * (0.35 + 0.65 * auf));
            b.glanz.set_rotation(Vector3::new(0., 0., zeit));
            b.glanz.set_modulate(Color::from_rgba(1., 0.86, 0.42, auf * (1. - 0.35 * nacht)));
        }
    }
    /// The band that comes tonight sits at its fire, for those who have heard of it.
    pub fn feuer(&self, welt: &Welt) -> Option<(Ort, u16)> {
        lagert(welt)
    }
    /// A pennant where guards were sent to: seen while one gives orders, and as long as the horn blows.
    pub fn faehnchen(&mut self, welt: &Welt, zeigt: impl Fn(&Mensch) -> bool, dt: f32) {
        self.faehnchen.iter_mut().for_each(|f| f.wer.clear());
        for m in welt.leute.iter().filter(|m| m.tot().is_none() && welt.ist_wache(m) && zeigt(m)) {
            let Some(o) = m.posten else { continue };
            // A troop sent to one place is one pennant, not a forest of them.
            if let Some(f) = self.faehnchen.iter_mut().find(|f| abstand(f.ort, o) < 3.) {
                f.wer.push(m.id);
                continue;
            }
            let mut knoten = wimpel();
            let y = if m.hoch >= 1. { welt.gang_y(o) } else { welt.boden_hoehe(o) };
            knoten.set_position(Vector3::new(o[0], y, o[1]));
            knoten.set_scale(Vector3::ONE * 0.01);
            self.wurzel.add_child(&knoten);
            self.faehnchen.push(Faehnchen { wer: vec![m.id], knoten, ort: o });
        }
        self.faehnchen.retain_mut(|f| {
            if f.wer.is_empty() {
                f.knoten.queue_free();
                return false;
            }
            let s = f.knoten.get_scale().y;
            if s < 1. {
                f.knoten.set_scale(Vector3::ONE * (s + 6. * dt.max(0.005)).min(1.));
            }
            true
        });
    }
    /// One of each Rotte carries its flag at the shoulder: ours with what they fight with, theirs with the arms of their lord.
    pub fn feldzeichen(&mut self, welt: &Welt, leute: &Leute, zeigt: impl Fn(&regeln::herrschaft::rotte::Rotte) -> bool, dt: f32) {
        use regeln::herrschaft::Seite;
        let mut da: Vec<u32> = vec![];
        for r in welt.herrschaften.rotten.iter().filter(|r| zeigt(r)) {
            let traeger = r.leute.iter().filter(|&&i| welt.wer(i).is_some_and(|m| m.tauglich())).find_map(|&i| Some((leute.ort(i)?, leute.blick(i)?)));
            let Some((p, w)) = traeger else { continue };
            let (lage, unser) = match r.seite {
                Seite::Herr(nr) => (crate::wappen::fahne(nr), false),
                _ => (crate::wappen::eigene(crate::spiel::rotten::truppenzeichen(r.art)), true),
            };
            // Behind the right shoulder, clear of the arm.
            let ziel = p + Vector3::new(-0.24 * w.sin() - 0.26 * w.cos(), 0., -0.24 * w.cos() + 0.26 * w.sin());
            if self.feldzeichen.get(&r.id).is_some_and(|f| f.lage != lage)
                && let Some(mut f) = self.feldzeichen.remove(&r.id)
            {
                f.knoten.queue_free();
            }
            let neu = !self.feldzeichen.contains_key(&r.id);
            let f = self.feldzeichen.entry(r.id).or_insert_with(|| {
                let knoten = crate::wappen::rottenfahne(lage);
                self.wurzel.add_child(&knoten);
                Feldzeichen { knoten, unser, lage }
            });
            let alt = f.knoten.get_position();
            // When he turns it swings round with him, when somebody else takes it over it is simply there.
            f.knoten.set_position(if neu || alt.distance_to(ziel) > 2.5 { ziel } else { alt.lerp(ziel, 1. - (-14. * dt).exp()) });
            da.push(r.id);
        }
        self.feldzeichen.retain(|id, f| {
            let bleibt = da.contains(id);
            if !bleibt {
                f.knoten.queue_free();
            }
            bleibt
        });
    }
    /// The tip of the flag of this Rotte.
    pub fn feldzeichen_oben(&self, rotte: u32) -> Option<Vector3> {
        self.feldzeichen.get(&rotte).map(|f| f.knoten.get_position() + Vector3::UP * (FLAGGE + 0.15))
    }
    /// Which of ours has its flag under the mouse.
    pub fn feldzeichen_bei(&self, k: &Gd<Camera3D>, maus: Vector2) -> Option<u32> {
        let nah = |f: &Feldzeichen| {
            let p = f.knoten.get_position();
            if !f.unser || k.is_position_behind(p) {
                return None;
            }
            // Only the cloth and the pole above the heads: below stand the people themselves.
            let (u, o) = (k.unproject_position(p + Vector3::UP * 1.9), k.unproject_position(p + Vector3::UP * FLAGGE));
            let t = ((maus - u).dot(o - u) / (o - u).length_squared().max(1.)).clamp(0., 1.);
            let d = (maus - u.lerp(o, t)).length();
            (d < ((o - u).length() * 0.8).clamp(12., 40.)).then_some(d)
        };
        self.feldzeichen.iter().filter_map(|(id, f)| Some((nah(f)?, *id))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
    }
    /// Whose pennant is under the mouse.
    pub fn faehnchen_bei(&self, k: &Gd<Camera3D>, maus: Vector2) -> Option<&[u32]> {
        self.faehnchen
            .iter()
            .filter_map(|f| {
                let p = f.knoten.get_position();
                if k.is_position_behind(p) {
                    return None;
                }
                let (u, o) = (k.unproject_position(p), k.unproject_position(p + Vector3::UP * 1.9));
                let t = ((maus - u).dot(o - u) / (o - u).length_squared().max(1.)).clamp(0., 1.);
                let d = (maus - u.lerp(o, t)).length();
                (d < ((o - u).length() * 0.3).clamp(12., 40.)).then_some((d, &f.wer[..]))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|x| x.1)
    }
    /// The band is seen by its own fire, from the castle hill too: a real light, and a painted ring that carries further.
    fn fackelschein(&mut self, leute: &Leute, nacht: f32, dt: f32) {
        let mut soll: HashMap<u32, (Vector3, Vector3, f32)> = HashMap::new();
        for &(b, ort, fuss, hell) in &leute.feuer {
            // The one still carried before the one in the grass.
            let hoch = |o: Vector3, f: Vector3| o.y - f.y;
            if soll.get(&b).is_none_or(|a| hoch(ort, fuss) > hoch(a.0, a.1)) {
                soll.insert(b, (ort, fuss, hell));
            }
        }
        for (b, (ort, fuss, _)) in &soll {
            self.fackeln.entry(*b).or_insert_with(|| {
                let mut licht = OmniLight3D::new_alloc();
                licht.set_color(Color::from_rgb(1., 0.6, 0.28));
                licht.set_param(Param::ATTENUATION, 1.05);
                licht.set_param(Param::RANGE, 11.);
                licht.set_position(*ort);
                self.wurzel.add_child(&licht);
                crate::lampen::melde(&mut licht);
                let mut d = Decal::new_alloc();
                d.set_texture(DecalTexture::ALBEDO, &self.schein);
                d.set_texture(DecalTexture::EMISSION, &self.schein);
                d.set_albedo_mix(0.);
                d.set_normal_fade(0.35);
                d.set_size(Vector3::new(12., 3.4, 12.));
                d.set_enable_distance_fade(true);
                d.set_distance_fade_begin(190.);
                d.set_distance_fade_length(40.);
                d.set_position(*fuss);
                self.wurzel.add_child(&d);
                (licht, d, 0.)
            });
        }
        let zeit = self.zeit;
        self.fackeln.retain(|b, (licht, d, kraft)| {
            let ziel = soll.get(b);
            *kraft += (ziel.map_or(0., |z| z.2) - *kraft).clamp(-1.6 * dt, 3. * dt);
            if let Some((ort, fuss, _)) = ziel {
                let nach = 1. - (-14. * dt).exp();
                let (oben, unten) = (licht.get_position(), d.get_position());
                licht.set_position(oben.lerp(*ort + Vector3::UP * 0.15, nach));
                d.set_position(unten.lerp(*fuss, nach));
            } else if *kraft <= 0. {
                licht.queue_free();
                d.queue_free();
                return false;
            }
            let t = zeit + (*b % 97) as f32;
            let flackert = 1. + 0.09 * (t * 8.3).sin() + 0.07 * (t * 21.1).sin() + 0.05 * (t * 3.7).sin();
            licht.set_param(Param::ENERGY, 3.2 * *kraft * nacht.max(0.15) * flackert);
            d.set_emission_energy(0.55 * *kraft * nacht * flackert);
            true
        });
    }
    fn leuchten(&mut self, welt: &Welt, leute: &Leute, auge: Vector3, nacht: f32, dt: f32) {
        let mut quellen: HashMap<u32, Quelle> = HashMap::new();
        for (id, ort) in leute.laternen() {
            let Some(p) = leute.ort(id) else { continue };
            // A fight stands in the light: from above and between the two both faces are lit.
            let gegner = welt.wer(id).and_then(|m| m.gegner).and_then(|g| leute.ort(g));
            quellen.insert(
                id,
                match gegner {
                    Some(g) => Quelle { ort: (p + g) * 0.5 + Vector3::UP * 2.1, boden: (p + g) * 0.5, weit: 8.5, kampf: true },
                    None => Quelle { ort: ort + Vector3::UP * 0.5, boden: p, weit: 6.5, kampf: false },
                },
            );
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
/// A thin pole with a blue pennant, the colours of the guard, about as high as a man.
fn wimpel() -> Gd<Node3D> {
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
    // The cloth: a wedge with a light hem. In u the mark for the wind, see fahne.gdshaderinc: one colour, seventy centimetres long.
    let mut form = SurfaceTool::new_gd();
    form.begin(mesh::PrimitiveType::TRIANGLES);
    let n = 14;
    let blau = |v: f32, u: f32| if !(0.12..0.88).contains(&v) || u > 0.9 { Color::from_rgb(0.9, 0.74, 0.4) } else { Color::from_rgb(0.16, 0.4, 0.78) };
    for i in 0..n {
        for (v0, v1) in [(0., 0.12), (0.12, 0.88), (0.88, 1.)] {
            let (a, b) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            for (u, v) in [(a, v0), (b, v0), (b, v1), (a, v0), (b, v1), (a, v1)] {
                form.set_color(blau((v0 + v1) * 0.5, (a + b) * 0.5));
                form.set_uv(Vector2::new(32. + 4. * 36. + u.min(0.999), v));
                form.set_normal(Vector3::BACK);
                form.add_vertex(Vector3::new(0.7 * u, 1.9 - 0.21 * u - 0.42 * v * (1. - u), 0.));
            }
        }
    }
    let mut stoff = ShaderMaterial::new_gd();
    stoff.set_shader(&load::<Shader>("res://shader/wimpel.gdshader"));
    let mut tuch = MeshInstance3D::new_alloc();
    if let Some(m) = form.commit() {
        tuch.set_mesh(&m);
    }
    tuch.set_material_override(&stoff);
    // The wind carries it round the pole.
    tuch.set_custom_aabb(Aabb::new(Vector3::new(-0.8, 0.6, -0.8), Vector3::new(1.6, 1.6, 1.6)));
    knoten.add_child(&tuch);
    knoten
}
/// An old sack from the shoulders up, tied at the top, with two holes that do not sit quite level.
fn sackform() -> Option<Gd<ArrayMesh>> {
    const RUND: usize = 28;
    // Height over the neck and radius.
    const RINGE: [(f32, f32); 14] = [
        (-0.56, 0.5),
        (-0.45, 0.49),
        (-0.34, 0.51),
        (-0.24, 0.51),
        (-0.13, 0.48),
        (-0.03, 0.35),
        (0.05, 0.19),
        (0.14, 0.166),
        (0.22, 0.15),
        (0.275, 0.11),
        (0.3, 0.05),
        (0.325, 0.034),
        (0.36, 0.062),
        (0.4, 0.085),
    ];
    let p = |i: usize, k: usize| {
        let (y, r) = RINGE[i];
        let w = k as f32 / RUND as f32 * std::f32::consts::TAU;
        let falte = 1. + (0.05 + 0.05 * (i as f32 / 13.)) * (w * 7. + y * 9.).sin() + 0.025 * (w * 3. - y * 14.).cos();
        // Whoever cowers under it has his back behind his head.
        let hinten = 0.34 * ((0.05 - y) / 0.17).clamp(0., 1.);
        // Bent like that, his back is higher than his neck.
        let buckel = 0.2 * (-w.cos()).max(0.) * (1. - ((y + 0.05) / 0.25).powi(2)).max(0.);
        Vector3::new((1. + 0.4 * hinten) * r * falte * w.sin(), y + buckel + 0.012 * (w * 5.).sin(), r * falte * w.cos() * (1. + 0.4 * hinten) - hinten)
    };
    let mut form = SurfaceTool::new_gd();
    form.begin(mesh::PrimitiveType::TRIANGLES);
    for i in 0..RINGE.len() - 1 {
        for k in 0..RUND {
            for (a, b) in [(i, k), (i + 1, k), (i + 1, k + 1), (i, k), (i + 1, k + 1), (i, k + 1)] {
                // Rough linen, darker in the folds and with a cord round the neck of it.
                let w = b as f32 / RUND as f32 * std::f32::consts::TAU;
                let h = 0.82 + 0.18 * (w * 7. + RINGE[a].0 * 9.).sin() * 0.5;
                let c = if (10..=11).contains(&a) { Color::from_rgb(0.2, 0.13, 0.07) } else { Color::from_rgb(0.56 * h, 0.44 * h, 0.28 * h) };
                form.set_color(c);
                form.set_smooth_group(0);
                form.add_vertex(p(a, b % RUND));
            }
        }
    }
    for (x, y, r) in [(-0.066, 0.118, 0.026), (0.062, 0.134, 0.032)] {
        let auge = |w: f32, q: f32| {
            let (px, py) = (x + q * w.sin(), y + q * 1.15 * w.cos());
            Vector3::new(px, py, (0.183f32.powi(2) - px * px).max(0.).sqrt() + 0.004)
        };
        for k in 0..12 {
            let w = |k: i32| k as f32 / 12. * std::f32::consts::TAU;
            for q in [auge(0., 0.), auge(w(k), r), auge(w(k + 1), r)] {
                form.set_color(Color::from_rgb(0.015, 0.012, 0.01));
                form.add_vertex(q);
            }
        }
    }
    form.index();
    form.generate_normals();
    form.commit()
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
    let (noch, feind) = lebenspunkte(welt, m)?;
    bilder.entry(format!("leben/{noch}{feind}")).or_insert_with(|| Some(punkte(noch, feind))).clone()
}
pub fn kaempft(welt: &Welt, m: &Mensch) -> bool {
    let ruht = |b: u32| welt.banden.iter().any(|x| x.id == b && x.ruht() && !x.verfolgt);
    m.gegner.is_some() || matches!(m.rolle, Rolle::Raeuber(b) if !ruht(b)) || welt.ist_wache(m)
}
pub fn lebenspunkte(welt: &Welt, m: &Mensch) -> Option<(usize, bool)> {
    let feind = matches!(m.rolle, Rolle::Raeuber(_)) && !welt.ist_dieb(m);
    if m.tot().is_some() || m.drin.is_some() || !feind && !welt.ist_wache(m) && m.wund() == 0 || m.gegner.is_none() && m.leben() > 0.97 {
        return None;
    }
    let noch = ((m.leben() * 3.).ceil() as usize).clamp(1, 3);
    Some((noch, feind))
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
