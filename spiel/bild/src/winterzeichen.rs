//! What an autumn and a hard winter let one see: geese across the valley, and tracks around the last house.
use crate::formen::sicht;
use crate::haeuser::geraet;
use godot::classes::{Decal, Image, ImageTexture, MeshInstance3D, decal::DecalTexture, geometry_instance_3d::ShadowCastingSetting as Wurf, image};
use godot::prelude::*;
use regeln::Welt;

/// Birds in one skein, and metres from one side of the valley to the other.
const GAENSE: usize = 9;
const WEIT: f32 = 330.;
/// As large as they have to be to be geese from above.
const GROSS: f32 = 1.7;
struct Gans {
    leib: Gd<MeshInstance3D>,
    fluegel: [Gd<MeshInstance3D>; 2],
}
pub struct Winterzeichen {
    wurzel: Gd<Node3D>,
    zuege: Vec<(u32, Vec<Gans>)>,
    pfoten: Vec<Gd<Decal>>,
    fuer: Vec<regeln::Ort>,
    bild: Gd<ImageTexture>,
    schreit: f32,
    zeit: f32,
}
impl Winterzeichen {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Winterzeichen");
        eltern.add_child(&wurzel);
        Self { wurzel, zuege: vec![], pfoten: vec![], fuer: vec![], bild: pfoten(), schreit: 0., zeit: 0. }
    }
    /// `voraus`: seconds since the last step of the rules. Gives back where a skein calls.
    pub fn zeige(&mut self, welt: &Welt, voraus: f32, dt: f32) -> Option<Vector3> {
        self.zeit += dt;
        self.faehrte(welt);
        let da: Vec<(u32, f32, f32)> = welt.gaensezug().collect();
        self.zuege.retain_mut(|(k, v)| {
            let bleibt = da.iter().any(|x| x.0 == *k);
            if !bleibt {
                v.iter_mut().for_each(|g| g.leib.queue_free());
            }
            bleibt
        });
        let mut ruft = None;
        self.schreit -= dt;
        for (k, t, hin) in da {
            if !self.zuege.iter().any(|z| z.0 == k) {
                let v: Vec<Gans> = (0..GAENSE - k as usize * 2).filter_map(|_| gans(&mut self.wurzel)).collect();
                self.zuege.push((k, v));
            }
            let t = t + voraus / (0.85 * 45.);
            let (s, c) = hin.sin_cos();
            let quer = [18., -34., 52.][k as usize % 3] * (1. + 0.1 * (t * 5.).sin());
            let vorn = (t - 0.5) * WEIT;
            let mitte = Vector3::new(s * vorn + c * quer, 27. + 3. * k as f32, c * vorn - s * quer);
            if self.schreit <= 0. {
                ruft = Some(mitte);
            }
            for (i, g) in self.zuege.iter_mut().find(|z| z.0 == k).unwrap().1.iter_mut().enumerate() {
                // The one in front has the hard work, one side is longer than the other.
                let (reihe, seite) = (i.div_ceil(2) as f32, if i % 2 == 0 { 1. } else { -1. });
                let u = self.zeit * 0.7 + i as f32 * 1.9 + k as f32;
                let (x, z) = (seite * reihe * 2.3 + 0.3 * u.sin(), -reihe * 2.4 + 0.35 * (u * 0.8).cos());
                let ort = mitte + Vector3::new(c * x + s * z, 0.35 * (u * 1.3).sin(), c * z - s * x);
                g.leib.set_transform(Transform3D::new(Basis::from_axis_angle(Vector3::UP, hin) * Basis::from_scale(Vector3::ONE * GROSS), ort));
                // Down is work and quick, up is not.
                let p = (self.zeit * 1.75 + i as f32 * 0.29).fract();
                let auf = if p < 0.42 { (p / 0.42 * std::f32::consts::PI).cos() } else { -((p - 0.42) / 0.58 * std::f32::consts::PI).cos() };
                for (f, r) in g.fluegel.iter_mut().zip([1f32, -1.]) {
                    let dreh = Basis::from_axis_angle(Vector3::BACK, r * (0.12 + 0.62 * auf));
                    let b = if r > 0. { Basis::IDENTITY } else { Basis::from_axis_angle(Vector3::UP, std::f32::consts::PI) };
                    f.set_transform(Transform3D::new(dreh * b, Vector3::new(r * 0.07, 0.05, 0.02)));
                }
            }
        }
        if ruft.is_some() {
            self.schreit = 2.2 + 1.7 * (self.zeit * 3.7).sin().abs();
        }
        ruft
    }
    fn faehrte(&mut self, welt: &Welt) {
        let soll = if welt.jahreszeit() == 3 { &welt.winter.faehrte[..] } else { &[] };
        if self.fuer.len() == soll.len() && self.fuer.first() == soll.first() {
            return;
        }
        self.fuer = soll.to_vec();
        self.pfoten.drain(..).for_each(|mut d| d.queue_free());
        for p in soll.chunks(2).filter(|p| p.len() == 2) {
            let (dx, dz) = (p[1][0] - p[0][0], p[1][1] - p[0][1]);
            let o = [(p[0][0] + p[1][0]) / 2., (p[0][1] + p[1][1]) / 2.];
            let mut d = Decal::new_alloc();
            d.set_texture(DecalTexture::ALBEDO, &self.bild);
            d.set_size(Vector3::new(0.62, 0.6, 1.82));
            d.set_transform(Transform3D::new(Basis::from_axis_angle(Vector3::UP, dx.atan2(dz)), Vector3::new(o[0], welt.land.y(o), o[1])));
            // On the snow, not up a wall.
            d.set_normal_fade(0.5);
            d.set_enable_distance_fade(true);
            d.set_distance_fade_begin(48.);
            d.set_modulate(Color::from_rgba(0.17, 0.21, 0.34, 0.95));
            self.wurzel.add_child(&d);
            self.pfoten.push(d);
        }
    }
}
fn gans(wurzel: &mut Gd<Node3D>) -> Option<Gans> {
    let stueck = |netz: &str| {
        let mut m = MeshInstance3D::new_alloc();
        m.set_mesh(&geraet(netz)?);
        m.set_cast_shadows_setting(Wurf::ON);
        sicht(&m, 0., 260.);
        Some(m)
    };
    let mut leib = stueck("gans")?;
    let fluegel = [stueck("gansfluegel")?, stueck("gansfluegel")?];
    fluegel.iter().for_each(|f| leib.add_child(f));
    wurzel.add_child(&leib);
    Some(Gans { leib, fluegel })
}
/// Two steps of something with four toes, one behind the other in a straight line as only wolves put them.
fn pfoten() -> Gd<ImageTexture> {
    const B: usize = 64;
    const H: usize = 192;
    let mut d = PackedByteArray::new();
    d.resize(B * H * 4);
    for (i, p) in d.as_mut_slice().chunks_exact_mut(4).enumerate() {
        // Centimetres.
        let (x, y) = (((i % B) as f32 + 0.5) / B as f32 * 62. - 31., ((i / B) as f32 + 0.5) / H as f32 * 182.);
        let mut tief = 0f32;
        for (k, (ox, oy)) in [(5., 24.), (-5., 70.), (5., 115.), (-5., 161.)].into_iter().enumerate() {
            let (u, v) = (x - ox + 0.6 * (k as f32 * 2.3).sin(), y - oy);
            let fleck = |m: (f32, f32), r: (f32, f32)| 1.25 - ((u - m.0) / r.0).hypot((v - m.1) / r.1);
            for f in [fleck((0., 3.2), (4.6, 3.6)), fleck((-4.4, -2.), (1.9, 2.7)), fleck((4.4, -2.), (1.9, 2.7)), fleck((-1.7, -5.4), (1.8, 2.8)), fleck((1.7, -5.4), (1.8, 2.8))]
            {
                tief = tief.max((f * 3.).clamp(0., 1.));
            }
        }
        p.copy_from_slice(&[255, 255, 255, (tief * 255.) as u8]);
    }
    let mut bild = Image::create_from_data(B as i32, H as i32, false, image::Format::RGBA8, &d).unwrap();
    bild.generate_mipmaps();
    ImageTexture::create_from_image(&bild).unwrap()
}
