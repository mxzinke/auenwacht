//! What moves at the wells: drum, rope and bucket under the hands of whoever turns the crank, the water with its rings, its skin of ice
//! and the four jets of the well house. The still parts are in zimmerei/src/brunnen.rs, the water paints godot/shader/brunnen.gdshader.
mod namen;

use crate::formen::{Stoffe, eine_mitte, netz, sicht};
use crate::haeuser::{Haeuser, geraet, geraete_dazu};
use crate::leute::{Leute, Schlag};
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::mesh::{ArrayType as A, PrimitiveType};
use godot::classes::{ArrayMesh, Mesh, MeshInstance3D, Node3D, Shader, ShaderMaterial};
use godot::prelude::*;
use regeln::brunnen::{DREH, UMLAUF, VOR, tief};
use regeln::{Art, Haltung, Welt};
use std::collections::HashMap;
use std::f32::consts::TAU;
use zimmerei::{ACHSE, BRUNNENHAUS, BURGBRUNNEN, Brunnenmasse, DORFBRUNNEN, MARKTBRUNNEN, ROHR, TROMMEL, WASSERLOCH};

/// The wells by the house they belong to. A new one is a line here, and `Bau::platz("brunnen", ..)` where its middle stands.
const ARTEN: [(Art, Brunnenmasse); 3] = [(Art::Marktplatz, MARKTBRUNNEN), (Art::Burg, BURGBRUNNEN), (Art::Brunnenhaus, BRUNNENHAUS)];
/// The one of the village belongs to no house.
const DORF: u32 = u32::MAX;
const NAH: f32 = 40.;
const WEIT: f32 = 120.;
/// Where the rope is tied to the bail of the bucket at rest, and how far below that its bottom and its rim are.
const OBEN: f32 = 1.06;
const BODEN: f32 = 0.451;
const SPIEGEL: f32 = 0.215;
/// Centimetres of ice on the lake at which only the hole under the bucket is still open.
const ZU: f32 = 9.;

struct Winde {
    dreht: Gd<Node3D>,
    seil: Gd<MeshInstance3D>,
    eimer: Gd<MeshInstance3D>,
    voll: Gd<MeshInstance3D>,
}
struct Brunnen {
    lage: Transform3D,
    masse: Brunnenmasse,
    knoten: Gd<Node3D>,
    winde: Option<Winde>,
    wasser: Gd<MeshInstance3D>,
    /// Turns let down.
    tief: f32,
    voll: bool,
    /// Seconds since the bucket went under and since it came out again.
    stoss: Vector2,
    eis: f32,
    steht: f32,
}
pub struct Brunnenwerk {
    wurzel: Gd<Node3D>,
    alle: HashMap<u32, Brunnen>,
    stoff: Gd<ShaderMaterial>,
    takt: f32,
    zeit: f32,
}

/// Which of the shapes a corner belongs to, for the shader.
#[derive(Clone, Copy)]
enum Teil {
    Wasser,
    Strahl,
    Spritzer,
    Zapfen,
    Tropfen,
    ImEimer,
}
#[derive(Default)]
struct Form {
    ort: PackedVector3Array,
    normale: PackedVector3Array,
    uv: PackedVector2Array,
    art: PackedVector2Array,
    los: PackedColorArray,
    index: PackedInt32Array,
}
impl Form {
    fn ecke(&mut self, teil: Teil, p: Vector3, n: Vector3, uv: Vector2, mehr: f32, los: [f32; 4]) -> i32 {
        self.ort.push(p);
        self.normale.push(n);
        self.uv.push(uv);
        self.art.push(Vector2::new(teil as u8 as f32, mehr));
        self.los.push(Color::from_rgba(los[0], los[1], los[2], los[3]));
        self.ort.len() as i32 - 1
    }
    /// Round, with rings so that the light at its rim is reckoned there.
    fn scheibe(&mut self, teil: Teil, r: f32, y: f32) {
        const N: i32 = 28;
        let mut p = |a: i32, q: f32| {
            let (s, c) = (TAU * a as f32 / N as f32).sin_cos();
            self.ecke(teil, Vector3::new(s * q * r, y, c * q * r), Vector3::UP, Vector2::new(s, c) * q, 0., [0.; 4])
        };
        let mitte = p(0, 0.);
        let rand: Vec<i32> = (0..N).map(|a| p(a, 1.)).collect();
        for a in 0..N as usize {
            self.index.extend([mitte, rand[(a + 1) % N as usize], rand[a]]);
        }
    }
    /// A quad that turns to the eye.
    fn tropfen(&mut self, teil: Teil, p: Vector3, los: [f32; 4]) {
        let e = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(x, y)| self.ecke(teil, p, Vector3::UP, Vector2::new(x, y), 0., los));
        self.index.extend([e[0], e[1], e[2], e[0], e[2], e[3]]);
    }
    /// A tube through some points: around, along, and how thick it is there.
    fn rohr(&mut self, teil: Teil, punkte: &[(Vector3, f32)], mehr: f32, los: [f32; 4]) {
        const N: i32 = 6;
        let n = punkte.len();
        let erste = self.ort.len() as i32;
        for (j, (p, r)) in punkte.iter().enumerate() {
            let hin = crate::formen::richtung(punkte[(j + 1).min(n - 1)].0 - punkte[j.saturating_sub(1)].0, Vector3::DOWN);
            let x = crate::formen::richtung(hin.cross(Vector3::new(0.31, 0.2, 0.93)), Vector3::RIGHT);
            let z = hin.cross(x);
            for i in 0..N {
                let (s, c) = (TAU * i as f32 / N as f32).sin_cos();
                let aus = x * c + z * s;
                self.ecke(teil, *p + aus * *r, aus, Vector2::new(i as f32 / N as f32, j as f32 / (n - 1) as f32), mehr, los);
            }
        }
        for j in 0..n as i32 - 1 {
            for i in 0..N {
                let e = |i: i32, j: i32| erste + j * N + i % N;
                self.index.extend([e(i, j), e(i, j + 1), e(i + 1, j + 1), e(i, j), e(i + 1, j + 1), e(i + 1, j)]);
            }
        }
    }
    fn fertig(self, stoff: &Gd<ShaderMaterial>, huelle: Aabb) -> Gd<ArrayMesh> {
        let mut m = ArrayMesh::new_gd();
        self.dazu(&mut m, stoff);
        m.set_custom_aabb(huelle);
        m
    }
    fn dazu(self, m: &mut Gd<ArrayMesh>, stoff: &Gd<ShaderMaterial>) {
        let mut d = VarArray::new();
        d.resize(A::MAX.ord() as usize, &Variant::nil());
        let mut setze = |k: A, v: Variant| d.set(k.ord() as usize, &v);
        setze(A::VERTEX, self.ort.to_variant());
        setze(A::NORMAL, self.normale.to_variant());
        setze(A::TEX_UV, self.uv.to_variant());
        setze(A::TEX_UV2, self.art.to_variant());
        setze(A::COLOR, self.los.to_variant());
        setze(A::INDEX, self.index.to_variant());
        m.add_surface_from_arrays(PrimitiveType::TRIANGLES, &d);
        let i = m.get_surface_count() - 1;
        m.surface_set_material(i, stoff);
    }
}
/// The water in a bucket, seen from where it is held.
fn im_eimer() -> Form {
    let mut f = Form::default();
    f.scheibe(Teil::ImEimer, 0.15, -SPIEGEL);
    f
}
/// The water of one well around the middle of its surface, with all that falls into it.
fn wasser(m: &Brunnenmasse, stoff: &Gd<ShaderMaterial>) -> Gd<ArrayMesh> {
    let mut f = Form::default();
    let mut los = regeln::Zufall(71);
    let mut vier = || [los.zahl(), los.zahl(), los.zahl(), los.zahl()];
    f.scheibe(Teil::Wasser, m.innen() + 0.02, 0.);
    if m.pfosten > 0. {
        // Off the bottom of the bucket, once it hangs above the water again.
        for _ in 0..14 {
            f.tropfen(Teil::Tropfen, Vector3::new(0., 0., -TROMMEL), vier());
        }
    } else {
        // Out of the pipe it falls in a bow: level it keeps what it had, downwards it gets faster and thinner.
        let hoch = ROHR[2][1] - m.fuss - m.wasser;
        let t = ((0.3f32 * 0.3 + 19.62 * hoch).sqrt() - 0.3) / 9.81;
        for i in 0..4 {
            let (s, c) = (TAU * i as f32 / 4.).sin_cos();
            let da = |r: f32, y: f32| Vector3::new(s * r, y, c * r);
            let bahn: Vec<_> = (0..=8)
                .map(|j| {
                    let t = t * j as f32 / 8.;
                    (da(ROHR[2][0] + 0.46 * t, hoch - 0.3 * t - 4.905 * t * t), 0.024 / (1. + 1.6 * t))
                })
                .collect();
            f.rohr(Teil::Strahl, &bahn, i as f32, vier());
            for _ in 0..9 {
                f.tropfen(Teil::Spritzer, da(ROHR[2][0] + 0.46 * t, 0.), vier());
            }
            // What hangs from it in the frost.
            for (quer, lang) in [(-0.02, 0.17), (0.016, 0.26), (0.0, 0.11)] {
                let r = ROHR[2][0] - 0.05 - 1.6 * quer;
                // From the underside of its bent end.
                let p = da(r, hoch + 0.8 * (ROHR[2][0] - r) - 0.022) + Vector3::new(c, 0., -s) * quer;
                f.rohr(Teil::Zapfen, &[(p, 0.013), (p + Vector3::DOWN * lang * 0.4, 0.009), (p + Vector3::DOWN * lang, 0.001)], lang, vier());
            }
        }
    }
    let r = m.innen() + 0.1;
    f.fertig(stoff, Aabb::new(Vector3::new(-r, -0.2, -r), Vector3::new(2. * r, 1.2, 2. * r)))
}
fn stelle(k: &mut Gd<Node3D>, mesh: Option<Gd<Mesh>>, bis: f32) -> Gd<MeshInstance3D> {
    let mut x = MeshInstance3D::new_alloc();
    if let Some(m) = mesh {
        x.set_mesh(&m);
    }
    sicht(&x, 0., bis);
    k.add_child(&x);
    x
}
impl Winde {
    fn neu(k: &mut Gd<Node3D>, m: &Brunnenmasse, stoffe: &Stoffe, stoff: &Gd<ShaderMaterial>, schirm: f32) -> Self {
        let mut dreht = Node3D::new_alloc();
        dreht.set_position(Vector3::UP * (m.fuss + ACHSE));
        k.add_child(&dreht);
        let bau = zimmerei::winde(*m);
        let mut paar = [(0., NAH, &bau.nah), (NAH, 160., &bau.fern)].map(|(von, bis, n)| {
            let mut x = stelle(&mut dreht, Some(netz(n, stoffe).upcast()), bis);
            x.set_visibility_range_begin(von);
            x.set_instance_shader_parameter("schirm", &schirm.to_variant());
            x
        });
        eine_mitte(&mut paar);
        let mut seil = stelle(k, Some(netz(&zimmerei::brunnenseil().nah, stoffe).upcast()), 70.);
        seil.set_instance_shader_parameter("fortschritt", &1f32.to_variant());
        seil.set_instance_shader_parameter("schirm", &schirm.to_variant());
        let mut eimer = stelle(k, geraet("eimer"), 70.);
        eimer.set_instance_shader_parameter("trocken", &1f32.to_variant());
        let huelle = Aabb::new(Vector3::new(-0.2, -0.5, -0.2), Vector3::new(0.4, 0.5, 0.4));
        let mut voll = stelle(&mut eimer.clone().upcast(), Some(im_eimer().fertig(stoff, huelle).upcast()), 50.);
        voll.set_cast_shadows_setting(Wurf::OFF);
        Self { dreht, seil, eimer, voll }
    }
}
impl Brunnen {
    fn neu(wurzel: &mut Gd<Node3D>, lage: Transform3D, masse: Brunnenmasse, stoffe: &Stoffe, stoff: &Gd<ShaderMaterial>) -> Self {
        let mut knoten = Node3D::new_alloc();
        knoten.set_transform(lage);
        wurzel.add_child(&knoten);
        let winde = (masse.pfosten > 0.).then(|| Winde::neu(&mut knoten, &masse, stoffe, stoff, lage.origin.y + masse.fuss + masse.traufe[1]));
        let mut w = stelle(&mut knoten, Some(wasser(&masse, stoff).upcast()), WEIT);
        w.set_position(Vector3::UP * (masse.fuss + masse.wasser));
        w.set_cast_shadows_setting(Wurf::OFF);
        // For what the surface mirrors: the shaft, how far up to its rim and to the eaves, and how wide those are.
        let ueber = masse.fuss + masse.wasser;
        let raum = Vector4::new(masse.innen(), masse.hoch + 0.14 - masse.wasser, masse.traufe[0], masse.traufe[1] - ueber);
        w.set_instance_shader_parameter("raum", &raum.to_variant());
        w.set_instance_shader_parameter("laeuft", &(if winde.is_some() { 0f32 } else { 1. }).to_variant());
        Self { lage, masse, knoten, winde, wasser: w, tief: 0., voll: false, stoss: Vector2::new(99., 99.), eis: -1., steht: -1. }
    }
}
impl Brunnenwerk {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Brunnen");
        eltern.add_child(&wurzel);
        let mut stoff = ShaderMaterial::new_gd();
        stoff.set_shader(&load::<Shader>("res://shader/brunnen.gdshader"));
        // What is carried home is full, see `eimerwasser` in leute/geraete.rs.
        if let Some(mut m) = geraet("eimer").and_then(|m| m.duplicate_resource().try_cast::<ArrayMesh>().ok()) {
            im_eimer().dazu(&mut m, &stoff);
            geraete_dazu(vec![("eimer_voll", m)]);
        }
        Self { wurzel, alle: HashMap::new(), stoff, takt: 0., zeit: 0. }
    }
    /// Which wells there are, and how much of each is built.
    fn soll(welt: &Welt, haeuser: &Haeuser) -> Vec<(u32, Transform3D, Brunnenmasse, f32)> {
        let mut v: Vec<_> = haeuser
            .stellen("brunnen")
            .filter_map(|(id, lage, steht)| {
                // The first castle has only boards over its shaft.
                let b = welt.bau(id).filter(|b| b.art != Art::Burg || b.stufe > 0)?;
                Some((id, lage, ARTEN.iter().find(|a| a.0 == b.art)?.1, steht))
            })
            .collect();
        let platz = regeln::hof::PLATZ;
        if let Some(b) = welt.bauten.first().filter(|b| welt.hof(b).iter().any(|s| s.was == regeln::hof::Zeug::Brunnen)) {
            // The camp has only a hole with logs round it. The mason comes with the castle.
            let masse = if b.zeltlager { WASSERLOCH } else { DORFBRUNNEN };
            v.push((DORF, crate::formen::lage(platz, welt.land.y(platz), DREH), masse, 1.));
        }
        v
    }
    /// `leute` tells how far the hands are, and hears what splashes.
    pub fn zeige(&mut self, welt: &Welt, haeuser: &Haeuser, leute: &mut Leute, dt: f32) {
        self.zeit = (self.zeit + dt) % 1000.;
        self.takt -= dt;
        if self.takt <= 0. || self.alle.is_empty() {
            self.takt = 0.5;
            let soll = Self::soll(welt, haeuser);
            self.alle.retain(|id, b| {
                let bleibt = soll.iter().any(|s| s.0 == *id && s.1 == b.lage && s.2 == b.masse);
                if !bleibt {
                    b.knoten.queue_free();
                }
                bleibt
            });
            for (id, lage, masse, steht) in soll {
                let b = self.alle.entry(id).or_insert_with(|| Brunnen::neu(&mut self.wurzel, lage, masse, &haeuser.stoffe, &self.stoff));
                if b.steht != steht {
                    b.steht = steht;
                    b.wasser.set_visible(steht > 0.9);
                    if let Some(w) = &mut b.winde {
                        for mut m in w.dreht.get_children().iter_shared().map(|m| m.cast::<MeshInstance3D>()) {
                            m.set_instance_shader_parameter("fortschritt", &steht.to_variant());
                        }
                    }
                }
            }
        }
        for (&id, b) in &mut self.alle {
            let dick = if id == DORF { welt.brunneneis() } else { welt.eis.dick };
            let eis = (dick / ZU).clamp(0., 1.);
            if b.eis != eis {
                b.eis = eis;
                b.wasser.set_instance_shader_parameter("eis", &eis.to_variant());
            }
            let Some(w) = &mut b.winde else { continue };
            let nah = |m: &regeln::Mensch, x: f32, z: f32, weit: f32| {
                let p = b.lage * Vector3::new(x, 0., z);
                regeln::abstand(m.ort, [p.x, p.z]) < weit
            };
            let da = || welt.leute.iter().filter(|m| m.drin.is_none() && m.tot().is_none());
            let dreht = da().find(|m| m.haltung == Haltung::Kurbeln && nah(m, b.masse.kurbel, -VOR, 0.7));
            // Whoever draws it up by hand has the bucket and the rope in his own picture (leute/seil.gd).
            let hand = da().any(|m| m.haltung == Haltung::Schoepfen && nah(m, 0., 0., 2.2));
            let vorher = b.tief;
            b.tief = match dreht {
                Some(m) => tief(leute.zeit(m.id).filter(|_| leute.clip(m.id).ends_with("_kurbeln")).unwrap_or(m.seit) % UMLAUF),
                None => (b.tief - 0.7 * dt).max(0.),
            };
            let ueber = b.masse.wasser;
            let griff = |t: f32| OBEN - TAU * TROMMEL * t;
            let (war, y) = (griff(vorher), griff(b.tief));
            let mitte = Vector3::new(0., b.masse.fuss + ueber, -TROMMEL);
            b.stoss += Vector2::new(dt, dt);
            if war - BODEN >= ueber && y - BODEN < ueber {
                (b.stoss.x, b.voll) = (0., false);
                leute.schlaege.push(Schlag { was: "platsch", ort: b.lage * (mitte + Vector3::UP * 0.03), blick: self.zeit });
            } else if war - BODEN < ueber && y - BODEN >= ueber {
                (b.stoss.y, b.voll) = (0., true);
            }
            if b.stoss.x < 8. || b.stoss.y < 8. {
                b.wasser.set_instance_shader_parameter("stoss", &b.stoss.to_variant());
                b.wasser.set_instance_shader_parameter("eimer", &(y - BODEN - ueber).to_variant());
            }
            let da = b.steht >= 1. && !hand;
            for k in [&mut w.seil, &mut w.eimer].into_iter().filter(|k| k.is_visible() != da) {
                k.set_visible(da);
            }
            // At the rim it is emptied, and empty it goes down.
            b.voll &= b.tief > 0.004;
            if w.voll.is_visible() != b.voll {
                w.voll.set_visible(b.voll);
            }
            w.dreht.set_rotation(Vector3::new(-TAU * b.tief, 0., 0.));
            // It hangs from the drum and swings a little, more in the wind and on a long rope.
            let kraft = haeuser.wind.min(3.);
            let weht = |takt: f32| (0.006 + 0.012 * kraft) * (takt * self.zeit + b.lage.origin.x).sin();
            let schief = Basis::from_axis_angle(Vector3::BACK, weht(2.9)) * Basis::from_axis_angle(Vector3::RIGHT, 0.7 * weht(2.3));
            let trommel = Vector3::new(0., b.masse.fuss + ACHSE, -TROMMEL);
            let lang = b.masse.fuss + ACHSE - y;
            let ende = trommel + schief * (Vector3::DOWN * lang);
            w.seil.set_transform(Transform3D::new(schief * Basis::from_scale(Vector3::new(1., lang, 1.)), ende));
            w.eimer.set_transform(Transform3D::new(schief * Basis::from_axis_angle(Vector3::UP, 0.5 + 0.2 * b.tief), ende));
        }
    }
}
