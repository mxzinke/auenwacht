//! What feet, paws and wheels leave behind: dents in the snow, and on wet earth. One ring for the whole valley, the oldest give way,
//! first those on the same square metre: where a hundred feet pass, a lonely trail in the forest would not last a minute otherwise.
//! A new kind of sole: a line in `Sohle` and in `SOHLEN`, and its shape in `tiefe`.
use crate::haeuser::Haeuser;
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{Image, ImageTexture, MultiMesh, MultiMeshInstance3D, PlaneMesh, Shader, ShaderMaterial, image};
use godot::prelude::*;
use landschaft::Wetter;
use regeln::{Ort, Welt};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sohle {
    Schuh,
    /// Cloven: ox, sheep, pig and deer.
    Klaue,
    Pfote,
    Kralle,
    Rad,
}
struct Mass {
    breit: f32,
    lang: f32,
    /// Metres from one print to the next, and how far each lies beside the middle.
    schritt: f32,
    seite: f32,
    /// How far behind the toes its middle is.
    hinter: f32,
}
const fn mass(breit: f32, lang: f32, schritt: f32, seite: f32, hinter: f32) -> Mass {
    Mass { breit, lang, schritt, seite, hinter }
}
/// For a grown one, a man, an ox, a dog and a hen. A little larger than life, or nobody would see them from the usual height.
const SOHLEN: [Mass; 5] = [
    mass(0.15, 0.33, 0.72, 0.10, 0.05),
    mass(0.17, 0.19, 0.62, 0.19, 0.02),
    mass(0.10, 0.115, 0.36, 0.07, 0.01),
    mass(0.10, 0.11, 0.13, 0.035, 0.),
    mass(0.10, 0.34, 0.34, 0., 0.),
];

/// Somebody on the way, in this picture.
pub struct Laeufer {
    pub wer: u64,
    pub sohle: Sohle,
    /// Against the one in `SOHLEN`.
    pub gross: f32,
    pub ort: Vector3,
    pub blick: f32,
    /// Close to the eye the feet themselves say where they came down: the place, and which way they point. A wheel that leaves no rut of its own.
    pub genau: bool,
}
#[derive(Clone, Copy, PartialEq)]
enum Grund {
    Schnee,
    Erde,
}
/// Seconds until a print is gone, by itself and in heavy snow or rain.
const HAELT: [[f32; 2]; 2] = [[900., 70.], [240., 80.]];
/// As many as lie at one time in the whole valley, and on one square metre.
pub const ZAHL: usize = 24576;
const DICHT: usize = 10;
/// A rut fades over this many metres at both ends, and so much the pieces lie one over the other.
const NAHT: f32 = 0.07;
/// The metre, and whether it is about ruts: feet beside a rut do not take it away.
type Platz = ([i16; 2], bool);

struct Gang {
    ort: Vector3,
    weg: f32,
    fuss: bool,
    zuletzt: [Ort; 4],
    gesehen: f32,
}
pub struct Abdruecke {
    alle: Gd<MultiMesh>,
    stoff: Gd<ShaderMaterial>,
    zahl: usize,
    nummer: usize,
    /// Who lies on a square metre, the oldest first, and on which one each lies.
    felder: HashMap<Platz, Vec<u32>>,
    wo: Vec<Platz>,
    /// How much time, snow and rain have already taken, for snow and for earth. A print keeps what it was when it was made.
    zehrt: [f32; 2],
    gaenge: HashMap<u64, Gang>,
    uhr: f32,
    neueste: Vec<Ort>,
    /// Steps into water since the last picture: where, and how hard.
    pub platscht: Vec<(Vector3, f32)>,
}
impl Abdruecke {
    pub fn neu(eltern: &mut Gd<Node3D>, zahl: usize) -> Self {
        let mut stoff = ShaderMaterial::new_gd();
        stoff.set_shader(&load::<Shader>("res://shader/abdruck.gdshader"));
        stoff.set_shader_parameter("bild", &bild().to_variant());
        stoff.set_shader_parameter("arten", &(SOHLEN.len() as f32).to_variant());
        stoff.set_shader_parameter("ring", &(zahl as f32).to_variant());
        stoff.set_shader_parameter("naht", &NAHT.to_variant());
        // Before water and smoke, which pass over it.
        stoff.set_render_priority(-20);
        let mut netz = PlaneMesh::new_gd();
        netz.set_size(Vector2::ONE);
        netz.set_material(&stoff);
        let mut alle = MultiMesh::new_gd();
        alle.set_transform_format(TransformFormat::TRANSFORM_3D);
        alle.set_use_custom_data(true);
        alle.set_mesh(&netz);
        alle.set_instance_count(zahl as i32);
        alle.set_visible_instance_count(0);
        let mut k = MultiMeshInstance3D::new_alloc();
        k.set_multimesh(&alle);
        alle.set_custom_aabb(Aabb::new(Vector3::splat(-142.), Vector3::splat(284.)));
        k.set_custom_aabb(Aabb::new(Vector3::splat(-142.), Vector3::splat(284.)));
        k.set_cast_shadows_setting(Wurf::OFF);
        eltern.add_child(&k);
        Self {
            alle,
            stoff,
            zahl,
            nummer: 0,
            felder: HashMap::new(),
            wo: vec![Default::default(); zahl],
            zehrt: [0.; 2],
            gaenge: HashMap::new(),
            uhr: 0.,
            neueste: vec![],
            platscht: vec![],
        }
    }
    pub fn leeren(&mut self) {
        self.nummer = 0;
        self.felder.clear();
        self.alle.set_visible_instance_count(0);
    }
    /// How many places in the ring were taken so far, and where the last ones were made, for the record.
    pub fn liegen(&self) -> (usize, &[Ort]) {
        (self.nummer, &self.neueste)
    }
    /// One print. `links` turns it round, `gilt`: how many times as long as the others it stays.
    pub fn druecke(&mut self, welt: &Welt, sohle: Sohle, gross: f32, o: Ort, blick: f32, links: bool, gilt: f32) {
        self.lege(welt, sohle, [gross; 2], o, blick, links, gilt, Grund::Schnee);
    }
    #[allow(clippy::too_many_arguments)]
    fn lege(&mut self, welt: &Welt, sohle: Sohle, [breit, lang]: [f32; 2], o: Ort, blick: f32, links: bool, gilt: f32, grund: Grund) {
        let m = &SOHLEN[sohle as usize];
        let mut wo = crate::fleck::liegt(welt, o, blick, m.lang * lang * 0.5);
        wo.basis = wo.basis * Basis::from_scale(Vector3::new(m.breit * breit * if links { -1. } else { 1. }, 0.18, m.lang * lang));
        let i = self.platz((o.map(|v| v.floor() as i16), sohle == Sohle::Rad));
        self.alle.set_instance_transform(i as i32, wo);
        let ab = self.zehrt[grund as usize] + gilt - 1.;
        self.alle.set_instance_custom_data(i as i32, Color::from_rgba(ab, i as f32, sohle as usize as f32, grund as usize as f32));
        if self.neueste.len() > 11 {
            self.neueste.remove(0);
        }
        self.neueste.push(o);
    }
    /// The place in the ring for one more print on this square metre.
    fn platz(&mut self, feld: Platz) -> usize {
        let hier = self.felder.entry(feld).or_default();
        let dran = self.nummer % self.zahl;
        // Whoever is about to go anyway has begun to fade already.
        let bald = |i: u32| self.nummer >= self.zahl && (i as usize + self.zahl - dran) % self.zahl < self.zahl / 6;
        if hier.len() >= DICHT
            && let Some(k) = hier.iter().position(|&i| !bald(i))
        {
            let i = hier.remove(k);
            hier.push(i);
            return i as usize;
        }
        hier.push(dran as u32);
        if self.nummer >= self.zahl
            && let Some(alt) = self.felder.get_mut(&self.wo[dran])
        {
            // It may be the same metre: the new one stands behind the old.
            if let Some(k) = alt.iter().position(|&i| i as usize == dran) {
                alt.remove(k);
            }
            if alt.is_empty() {
                self.felder.remove(&self.wo[dran]);
            }
        }
        self.wo[dran] = feld;
        self.nummer += 1;
        if self.nummer <= self.zahl {
            self.alle.set_visible_instance_count(self.nummer as i32);
        }
        dran
    }
    /// Time passes, in snow and rain quicker. Says whether the ground takes any prints now.
    pub fn vergehe(&mut self, wetter: Wetter, fallend: f32, dt: f32) -> bool {
        self.uhr += dt;
        for (z, [still, nass]) in self.zehrt.iter_mut().zip(HAELT) {
            *z += dt * (1. / still + fallend.clamp(0., 1.) * (1. / nass - 1. / still));
        }
        let [a, b] = self.zehrt;
        self.stoff.set_shader_parameter("zehrt", &Vector2::new(a, b).to_variant());
        // Which one is overwritten next, or none as long as there is room.
        let dran = if self.nummer < self.zahl { -1. } else { (self.nummer % self.zahl) as f32 };
        self.stoff.set_shader_parameter("dran", &dran.to_variant());
        let weich = wetter.schnee > SCHNEE || wetter.nass > NASS;
        if !weich {
            if self.nummer > 0 && wetter.schnee < 0.05 && wetter.nass < 0.05 {
                self.leeren();
            }
        }
        weich
    }
    /// Whoever walks here. `fuesse`: what the feet close to the eye have done since the last picture.
    pub fn geht(&mut self, welt: &Welt, haeuser: &Haeuser, wetter: Wetter, l: Laeufer, fuesse: &[(Vector3, f32)]) {
        let m = &SOHLEN[l.sohle as usize];
        let uhr = self.uhr;
        let mut g = self.gaenge.remove(&l.wer).filter(|g| g.ort.distance_squared_to(l.ort) < 4. && uhr - g.gesehen < 5.).unwrap_or(Gang {
            ort: l.ort,
            weg: 0.,
            fuss: l.wer.is_multiple_of(2),
            zuletzt: [[1e4; 2]; 4],
            gesehen: uhr,
        });
        g.gesehen = uhr;
        // Where, which way, and how many times as long as usual.
        let mut hin: Vec<(Ort, f32, f32)> = vec![];
        g.weg += Vector2::new(l.ort.x - g.ort.x, l.ort.z - g.ort.z).length();
        if l.genau {
            for (p, w) in fuesse {
                let h = m.hinter * l.gross;
                hin.push(([p.x - h * w.sin(), p.z - h * w.cos()], *w, 1.));
            }
            if l.sohle != Sohle::Rad {
                g.weg = 0.;
            }
        } else {
            let schritt = m.schritt * l.gross;
            if l.sohle == Sohle::Rad {
                // A rut runs on without a gap: from where the last piece ended to here.
                let von = g.zuletzt[0];
                let (x, z) = (l.ort.x - von[0], l.ort.z - von[1]);
                let weit = x.hypot(z);
                // A cart that is swung round on the spot or shoved aside for a moment leaves no zigzag: the rut goes on where it rolls again.
                let rollt = (x * l.blick.sin() + z * l.blick.cos()).abs() > 0.6 * weit;
                // Through a bend in short pieces, or it would have corners.
                let kurve = g.zuletzt[1][0] * x + g.zuletzt[1][1] * z < 0.985 * weit;
                if weit > if kurve { schritt * 0.4 } else { schritt } && (rollt || weit > 2.) {
                    g.zuletzt[0] = [l.ort.x, l.ort.z];
                    g.zuletzt[1] = [x / weit, z / weit];
                    if weit < 2. {
                        hin.push(([von[0] + x * 0.5, von[1] + z * 0.5], x.atan2(z), (weit + NAHT) / m.lang));
                    }
                }
            } else if g.weg >= schritt {
                g.weg = (g.weg - schritt).min(schritt * 0.5);
                let w = l.blick;
                let s = m.seite * l.gross * if g.fuss { 1. } else { -1. };
                hin.push(([l.ort.x + s * w.cos(), l.ort.z - s * w.sin()], w, 1.));
                g.fuss = !g.fuss;
            }
        }
        g.ort = l.ort;
        // A wheel throws up water all along its way, not once a step.
        let o = [l.ort.x, l.ort.z];
        if let Some(y) = watet(welt, o, l.ort.y).filter(|_| l.sohle == Sohle::Rad) {
            hin.clear();
            if g.weg > 0.09 {
                g.weg = 0.;
                self.platscht.push((Vector3::new(o[0], y, o[1]), 0.4));
            }
        }
        for (o, w, lang) in hin {
            // Whoever shifts from one foot to the other steps into his own prints.
            if l.sohle != Sohle::Rad && g.zuletzt.iter().any(|z| regeln::abstand(*z, o) < m.breit * l.gross * 0.6) {
                continue;
            }
            if l.sohle != Sohle::Rad {
                g.zuletzt.rotate_right(1);
                g.zuletzt[0] = o;
            }
            let (s, c) = l.blick.sin_cos();
            let links = (o[0] - l.ort.x) * c - (o[1] - l.ort.z) * s > 0.;
            if let Some(y) = watet(welt, o, l.ort.y) {
                self.platscht.push((Vector3::new(o[0], y, o[1]), (4. * m.breit * l.gross).min(1.8)));
            } else if let Some(grund) = grund(welt, haeuser, wetter, l.ort.y, o) {
                self.lege(welt, l.sohle, [l.gross, l.gross * lang], o, w, links, 1., grund);
            }
        }
        self.gaenge.insert(l.wer, g);
        if self.gaenge.len() > 600 {
            self.gaenge.retain(|_, g| uhr - g.gesehen < 5.);
        }
    }
}
/// From so much snow on the ground a foot leaves a dent, and from so much rain.
const SCHNEE: f32 = 0.35;
const NASS: f32 = 0.3;
/// How high the open water stands here, if whoever goes at this height is in it.
fn watet(welt: &Welt, o: Ort, hoch: f32) -> Option<f32> {
    let offen = welt.land.bachspiegel(o).filter(|_| !welt.land.laeufe.is_empty() || welt.land.y(o) < 0.).filter(|_| welt.land.y(o) > 0. || welt.eisdicke(o) <= 0.);
    offen.filter(|y| welt.boden_hoehe(o) < y - 0.03 && hoch < y - 0.02)
}
/// What a foot steps into here, if it gives way at all.
fn grund(welt: &Welt, haeuser: &Haeuser, wetter: Wetter, hoch: f32, o: Ort) -> Option<Grund> {
    // On stairs, on the wall, on the ice and in the water there is nothing to see.
    if welt.land.y(o) < 0.03 || welt.land.im_bach(o) || (welt.boden_hoehe(o) - hoch).abs() > 0.3 || welt.land.ist_fels(o) {
        return None;
    }
    let pfad = regeln::Land::feld(o).map_or(0., |f| welt.land.pfad[f]);
    let trampelt = welt.land.trampelpfad(o);
    if wetter.schnee > SCHNEE {
        // On the ways it is trodden down to the ground long ago.
        return (pfad < 0.36 && welt.land.fest(o) == 0 && haeuser.dach(welt, o) == 0.).then_some(Grund::Schnee);
    }
    (wetter.nass > NASS && trampelt && welt.belaghoehe(o) == 0.).then_some(Grund::Erde)
}
/// How deep it goes at a place, 0 to 1, and below 0 where it is pushed up. From -1 to 1 across and along, ahead is up.
fn tiefe(s: Sohle, x: f32, y: f32) -> f32 {
    let ei = |mx: f32, my: f32, rx: f32, ry: f32| 1. - ((x - mx) / rx).hypot((y - my) / ry);
    let form = match s {
        // Broad at the ball, narrow in the middle, the heel by itself.
        Sohle::Schuh => {
            let mitte = 0.10 * (1. - y * y);
            let ballen = ei(-0.05 + mitte, 0.32, 0.74, 0.56);
            let ferse = ei(mitte, -0.60, 0.56, 0.32) * 1.2;
            let steg = 0.52 - (x - mitte).abs() - 0.35 * (y + 0.2).abs();
            ballen.max(ferse).max(steg)
        }
        Sohle::Klaue => ei(-0.40 - 0.10 * y, -0.05, 0.34, 0.82).max(ei(0.40 + 0.10 * y, -0.05, 0.34, 0.82)),
        Sohle::Pfote => {
            let mut t = ei(0., -0.34, 0.60, 0.44);
            for (mx, my) in [(-0.62, 0.12), (0.62, 0.12), (-0.25, 0.52), (0.25, 0.52)] {
                t = t.max(ei(mx, my, 0.24, 0.34));
            }
            t
        }
        Sohle::Kralle => {
            let zehe = |w: f32, lang: f32| {
                let (s, c) = w.sin_cos();
                let (laengs, quer) = (x * s + (y + 0.25) * c, x * c - (y + 0.25) * s);
                if laengs < 0. { -1. } else { 1. - (quer.abs() / (0.17 - 0.09 * laengs / lang)).max(laengs / lang) }
            };
            [(0., 1.1), (0.75, 0.95), (-0.75, 0.95), (std::f32::consts::PI, 0.55)].into_iter().map(|(w, l)| zehe(w, l) * 1.4).fold(-1., f32::max)
        }
        // A rim with a shoulder of snow on both sides, open at its ends.
        Sohle::Rad => 0.62 - x.abs() + 0.04 * (y * 9. + x * 3.).sin(),
    };
    // A steep wall and a round floor, and a low rim of what was pushed aside.
    if form > 0. { (form * 4.5).min(1.) * (0.86 + 0.14 * form) } else { -0.3 * (1. + form * 3.2).max(0.) * (-form * 14.).min(1.) }
}
/// All soles side by side: a quarter of the grey is even ground.
fn bild() -> Gd<ImageTexture> {
    const B: usize = 64;
    const H: usize = 128;
    const ALLE: [Sohle; 5] = [Sohle::Schuh, Sohle::Klaue, Sohle::Pfote, Sohle::Kralle, Sohle::Rad];
    let mut d = PackedByteArray::new();
    d.resize(B * ALLE.len() * H);
    for (i, p) in d.as_mut_slice().iter_mut().enumerate() {
        let (sp, ze) = (i % (B * ALLE.len()), i / (B * ALLE.len()));
        let s = ALLE[sp / B];
        let (x, y) = (((sp % B) as f32 + 0.5) / B as f32 * 2. - 1., (ze as f32 + 0.5) / H as f32 * 2. - 1.);
        let rand = |a: f32| ((1. - a.abs()) / 0.06).clamp(0., 1.);
        let t = tiefe(s, x * 1.1, y * 1.1) * rand(x) * if s == Sohle::Rad { 1. } else { rand(y) };
        *p = (255. * (0.25 + 0.75 * t)).clamp(0., 255.) as u8;
    }
    let mut b = Image::create_from_data((B * ALLE.len()) as i32, H as i32, false, image::Format::L8, &d).unwrap();
    b.generate_mipmaps();
    ImageTexture::create_from_image(&b).unwrap()
}
