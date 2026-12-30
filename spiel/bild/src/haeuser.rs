//! Houses as they grow, and every good that lies in or before them.
use crate::formen::{Einsaetze, Rohflaeche, Stoffe, beziehen, einsetzen, lade, lage, netz, packen, rohnetz, rohschatten, sicht};
use crate::vorgriff::Hinueber;
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::*;
use godot::prelude::*;
use landschaft::karte::Raster;
use regeln::{Art, Ware, Welt};
use std::collections::HashMap;

mod bruecke;
mod burgturm;
mod form;
mod muehle;
pub mod nachbarn;
mod planen;
mod rauch;
mod treffer;
mod waren;
pub(crate) use form::zart;
use form::*;
pub use form::{Vorarbeit, boden, vorarbeit, vorrat_anlegen};
pub use rauch::{Qualm, qualme, rausch, schlieren, wolke};
pub use waren::*;

/// From this distance the coarse shape is enough.
const FERN: f32 = 88.;

/// A gate in the last picture: how far open, broken or not, how long ago that changed, and how its parts hung then.
struct Torstand {
    offen: f32,
    bruch: bool,
    seit: f32,
    von: Vec<Transform3D>,
}
pub struct Haus {
    pub knoten: Gd<Node3D>,
    /// The lord it belongs to, if it is not ours.
    pub von: Option<u8>,
    /// Made when somebody first goes through it.
    pub tueren: HashMap<u8, crate::tuer::Tuer>,
    /// What hangs and stands outside at the guest house.
    pub herberge: crate::herberge::Herberge,
    teile: Vec<Gd<MeshInstance3D>>,
    schnee: Option<Gd<MeshInstance3D>>,
    /// The snow of the eaves is still to come.
    saum_offen: bool,
    heizt: bool,
    pub plan: std::rc::Rc<Form>,
    pub lage: Transform3D,
    fortschritt: f32,
    /// How many of the windows are lit, and how bright the lanterns are.
    pub licht: f32,
    laterne: f32,
    bluete: f32,
    /// First those of the lanterns, then those of the windows.
    lampen: Vec<Gd<OmniLight3D>>,
    laternen: usize,
    rauch: Vec<Gd<GpuParticles3D>>,
    raeder: Vec<(Gd<MeshInstance3D>, Vector3)>,
    schwung: f32,
    muehle: Option<muehle::Triebwerk>,
    stufe: u64,
    weg: Option<Gd<MeshInstance3D>>,
    /// Leans at the eaves while the roof is laid.
    leiter: Option<Gd<MeshInstance3D>>,
    /// What a travelling master has put on the roof: whose it is, the meshes, how much of it shows.
    schmuck: Option<(u8, Vec<Gd<MeshInstance3D>>, f32)>,
    /// The older stage of a wall, until the new one has grown round it.
    alt: Vec<Gd<MeshInstance3D>>,
    /// Where the leaves of that older gate hang.
    altes_tor: Vec<Vector3>,
    torstand: Option<Torstand>,
    /// The scaffold round the part of the church that has just been finished, how much of it still stands, and the crane.
    geruest: Option<(Gd<MeshInstance3D>, f32)>,
    kran: Option<crate::kirche::Kran>,
    bruchkran: Option<crate::bruchkran::Bruchkran>,
    glocke: Option<crate::glockenturm::Glockenturm>,
    /// How far a little door is open.
    auf: f32,
    /// The damage it had, so that a new blow can be seen.
    wunde: f32,
}
impl Haus {
    /// How far along the ray the first wall or roof stands, only what is already built.
    pub fn trifft(&self, a: Vector3, r: Vector3, fortschritt: f32) -> Option<f32> {
        let innen = self.lage.affine_inverse();
        let (o, d) = (innen * a, innen.basis * r);
        self.plan.treffer.trifft(&self.plan.bau.fern, o, d, fortschritt)
    }
}
pub struct Haeuser {
    /// The gate under the ram, and the seconds since the last blow.
    pub rammstoss: Option<(u32, f32)>,
    /// The castle and the church as the rain knows them.
    hochstand: Vec<(u32, usize)>,
    /// Gates that began to move or fell shut in this picture, and the strokes of the bell.
    pub torlaute: Vec<crate::leute::Schlag>,
    pub schein: crate::schein::Schein,
    /// How hard it blows, for the hook in the quarry and the basket at the gallery.
    pub wind: f32,
    wurzel: Gd<Node3D>,
    pub stoffe: Stoffe,
    formen: HashMap<(Art, u64), std::rc::Rc<Form>>,
    /// Shapes on their way from the workshop.
    werkstatt: HashMap<(Art, u64), std::sync::mpsc::Receiver<Rohform>>,
    /// Those that have arrived and are handed to Godot, one mesh in each picture.
    halb: HashMap<(Art, u64), (Rohform, Einsaetze)>,
    /// Worked out all at once while a village loads.
    vorrat: HashMap<(Art, u64), Rohform>,
    eigene: form::Eigene,
    /// The piece of a wall that is being handed over, for which site and stage.
    mauerstueck: Option<((u32, u64), (Rohform, Einsaetze))>,
    pub alle: HashMap<u32, Haus>,
    /// The tents of the first camp: whose, the ground before the doorway, and where it is dark inside.
    pub zelte: Vec<(u32, Vector3, Vector3)>,
    /// Homes whose firewood stands in a rack beside the wall.
    pub gestapelt: std::collections::HashSet<u32>,
    waren: Waren,
    hausrat: crate::hausrat::Hausrat,
    qualmstoffe: [Gd<ShaderMaterial>; rauch::FAHNEN.len()],
    schneestoff: Gd<ShaderMaterial>,
    turm: burgturm::Burgturm,
    vorschau: Option<((Art, bool), Gd<MeshInstance3D>, [Gd<ShaderMaterial>; 2])>,
    steg: Vec<(regeln::strasse::Bruecke, Gd<MeshInstance3D>)>,
    vorschaurand: Option<Gd<ShaderMaterial>>,
    takt: f32,
    /// Seconds since the horn was blown.
    horn: f32,
    /// The next map of the light on the ground, and whether it is out of date again.
    maler: (Option<std::sync::mpsc::Receiver<Raster<[u8; 1]>>>, bool),
    plan: Plan,
    /// Where the eye is.
    pub auge: Vector3,
    doerfer: Vec<nachbarn::Dorf>,
    wappen: Vec<zimmerei::heraldik::Wappen>,
}
// Low windows cast their long pools into the same map, including the mullions.
fn lichtkarte(fenster: &[(Vector3, Vector3, f32)], g: landschaft::karte::Gegend) -> Raster<[u8; 1]> {
    let mut karte = Raster::neu(g, [0u8]);
    for &(p, d, hell) in fenster {
        karte.kasten([p.x - 4.75, p.z - 4.75], [p.x + 4.75, p.z + 4.75], |o, a| {
            let (u, v) = (o[0] - p.x, o[1] - p.z);
            let z = d.x * u + d.z * v;
            if !(0. ..4.6).contains(&z) {
                return;
            }
            let q = (d.z * u - d.x * v + 0.11 * z).abs() / (0.48 + 0.18 * z);
            let kern = (1. - (z - 1.96).powi(2) * 0.20).max(0.);
            let licht = (1. - q * q * 0.38).max(0.) * kern;
            let quer = ((z - 1.83).abs() * 4.8).min(1.);
            let kreuz = 0.45 + 0.55 * quer * (q * 5.).min(1.);
            a[0] = a[0].saturating_add((licht * licht * kreuz * hell * 196.) as u8);
        });
    }
    karte
}

impl Haus {
    /// Ladder and places in the valley: foot, eaves, and the knees of the roofer with the way they face.
    /// A finished house gets something on its roof that was not in the plan.
    fn schmuecken(&mut self, wer: u8, stoffe: &Stoffe) {
        for mut t in self.schmuck.take().into_iter().flat_map(|x| x.1) {
            t.queue_free();
        }
        let Some([nah, fern]) = zimmerei::schmuck::schmuck(&self.plan.bau, wer) else { return };
        let mut teile = vec![];
        for (mesh, von, bis, wurf) in
            [(netz(&nah, stoffe), 0., FERN, Wurf::OFF), (netz(&fern, stoffe), FERN, 0., Wurf::OFF), (einsetzen(&rohschatten(&fern), stoffe), 0., 0., Wurf::SHADOWS_ONLY)]
        {
            let mut m = MeshInstance3D::new_alloc();
            m.set_mesh(&mesh);
            m.set_cast_shadows_setting(wurf);
            sicht(&m, von, bis);
            self.knoten.add_child(&m);
            teile.push(m);
        }
        // Tiles laid on tiles throw no shadow worth it, and under snow only the shadow would show.
        teile[2].set_visible(wer != 1);
        crate::formen::eine_mitte(&mut teile[..2]);
        self.schmuck = Some((wer, teile, -1.));
    }
    pub fn dachwege(&self) -> Option<(Vector3, Vector3, Vec<(Vector3, f32, f32)>)> {
        let d = self.plan.bau.dachdecker.as_ref()?;
        let v = |p: [f32; 3]| self.lage * Vector3::new(p[0], p[1], p[2]);
        let (u, o) = (v(d.leiter_fuss), v(d.leiter_kopf));
        let dreh = self.lage.basis.col_c();
        let dreh = dreh.x.atan2(dreh.z);
        Some((u, o - crate::formen::richtung(o - u, Vector3::UP) * 0.63, d.plaetze.iter().map(|p| (v(p.ort), p.blick + dreh, p.neigung)).collect()))
    }
}
/// The roofer's ladder against the eaves, not to be seen yet.
fn leiter(k: &mut Gd<Node3D>, d: &zimmerei::Dachdecker, stoffe: &Stoffe) -> Gd<MeshInstance3D> {
    let v = |p: [f32; 3]| Vector3::from_array(p);
    let (u, o) = (v(d.leiter_fuss), v(d.leiter_kopf));
    let hoch = crate::formen::richtung(o - u, Vector3::UP);
    let quer = crate::formen::richtung(Vector3::UP.cross(hoch), Vector3::RIGHT);
    let mut m = MeshInstance3D::new_alloc();
    // Long enough to hold on to while the feet are at the eaves.
    m.set_mesh(&netz(&zimmerei::leiter((o - u).length() + 0.9).nah, stoffe));
    m.set_transform(Transform3D::new(Basis::from_cols(quer, hoch, quer.cross(hoch)), u));
    m.set_instance_shader_parameter("fortschritt", &1f32.to_variant());
    m.set_visible(false);
    sicht(&m, 0., 120.);
    k.add_child(&m);
    m
}
/// The plain layer of ding.png.
const GLATT: f32 = 20.;
fn dazu(t: &mut Gd<SurfaceTool>, netze: Vec<zimmerei::Netz>, mut ab: i32) {
    for n in netze {
        for (i, p) in n.ort.iter().enumerate() {
            let normal = Vector3::from_array(n.normale[i]);
            let quer = crate::formen::richtung(Vector3::UP.cross(normal), Vector3::RIGHT);
            t.set_normal(normal);
            t.set_tangent(Plane::new(quer, 1.));
            t.set_color(Color::from_rgba(n.farbe[i][0], n.farbe[i][1], n.farbe[i][2], 0.9));
            t.set_uv(Vector2::new(p[0], p[2]) * 3.);
            t.set_uv2(Vector2::new(GLATT, 0.));
            t.add_vertex(Vector3::from_array(*p));
        }
        n.index.chunks_exact(3).flat_map(|d| [d[0], d[2], d[1]]).for_each(|i| t.add_index(ab + i as i32));
        ab += n.ort.len() as i32;
    }
}
/// The trodden grapes in the tub of the press, painted like the goods. The origin is the middle of its floor.
fn maische() -> Option<Gd<ArrayMesh>> {
    let mut t = SurfaceTool::new_gd();
    t.begin(mesh::PrimitiveType::TRIANGLES);
    t.set_material(geraet("korb")?.surface_get_material(0).as_ref());
    dazu(&mut t, zimmerei::wein::maische(), 0);
    t.commit()
}
/// The common basket with a heap in it, `r` wide at a rim `y` high, all of it painted like the other goods (ding.gdshader). Its base lies at zero.
fn voller_korb(haufen: fn(f32, f32) -> Vec<zimmerei::Netz>) -> Option<Gd<ArrayMesh>> {
    let korb = geraet("korb")?;
    let (um, k) = (korb.get_aabb(), Vector3::new(1.1, 1.06, 1.1));
    let unten = Vector3::new(um.center().x, um.position.y, um.center().z);
    let mut t = SurfaceTool::new_gd();
    t.begin(mesh::PrimitiveType::TRIANGLES);
    t.append_from(&korb, 0, Transform3D::new(Basis::from_scale(k), -unten * k));
    t.set_material(korb.surface_get_material(0).as_ref());
    let ab = korb.surface_get_arrays(0).get(mesh::ArrayType::VERTEX.ord() as usize)?.to::<PackedVector3Array>().len() as i32;
    dazu(&mut t, haufen(0.19, 0.195), ab);
    t.commit()
}
impl Haeuser {
    /// Sails and wheels where they began, so that two pictures can be compared.
    #[cfg(werkzeug)]
    pub fn raeder_zurueck(&mut self) {
        self.alle.values_mut().for_each(|h| h.muehle = None);
        for (m, _) in self.alle.values_mut().filter(|h| h.schwung > 0.).flat_map(|h| &mut h.raeder) {
            m.set_rotation(Vector3::ZERO);
        }
    }
    pub fn tueren(&mut self, offen: &std::collections::HashSet<(u32, u8)>, dt: f32) {
        crate::tuer::zeige(&mut self.alle, offen, &self.stoffe, dt);
    }
    /// Every house whose shape has a place of that name: where it lies, and how much of the house is built.
    pub fn stellen<'a>(&'a self, name: &'a str) -> impl Iterator<Item = (u32, Transform3D, f32)> + 'a {
        self.alle.iter().filter_map(move |(id, h)| {
            let p = h.plan.bau.plaetze.iter().find(|p| p.name == name)?;
            Some((*id, h.lage * Transform3D::new(Basis::IDENTITY, Vector3::from_array(p.ort)), h.fortschritt))
        })
    }
    /// Where hops grow: on the poles of a garden and on the front of a brew house. The leaves belong to the land, see landschaft::hopfen.
    pub fn hopfen(&self, welt: &Welt) -> Vec<landschaft::hopfen::Ort> {
        let wo = |a: Art| match a {
            Art::Hopfengarten => Some(landschaft::hopfen::Wo::Stangen(zimmerei::hopfenstangen())),
            Art::Braukeller => Some(landschaft::hopfen::Wo::Wand(zimmerei::hopfenwand())),
            _ => None,
        };
        let steht = nachbarn::alle(welt).filter(|b| b.fortschritt() >= 1.).filter_map(|b| wo(b.art).map(|wo| (b.id, wo)));
        steht.filter_map(|(id, wo)| self.alle.get(&id).map(|h| landschaft::hopfen::Ort { id, lage: h.lage, wo })).collect()
    }
    /// Every finished vineyard, for landschaft::wein.
    pub fn weinberge(&self, welt: &Welt) -> Vec<landschaft::wein::Ort> {
        let fertig = nachbarn::alle(welt).filter(|b| b.art == Art::Weinberg && b.fortschritt() >= 1.);
        let ort = |b: &regeln::bauen::Bau| {
            let lage = self.alle.get(&b.id)?.lage;
            Some(landschaft::wein::Ort { id: b.id, lage, stoecke: zimmerei::wein::stoecke(), boden: zimmerei::wein::boden })
        };
        fertig.filter_map(ort).collect()
    }
    /// What stands in the way of a sound: where it stands, how wide and deep it is, how high.
    pub fn kloetze<'a>(&'a self, welt: &'a Welt) -> impl Iterator<Item = (Transform3D, [f32; 2], f32)> + 'a {
        let offen = |a: Art| matches!(a, Art::Weg | Art::Weide | Art::Acker | Art::Weinberg | Art::Hopfengarten | Art::Marktplatz);
        welt.bauten.iter().filter(move |b| !offen(b.art) && b.fortschritt() > 0.5).filter_map(|b| {
            // Below the ridge a roof is half air, and the castle is half yard.
            let voll = if b.art == Art::Burg { 0.4 } else { 0.8 };
            self.alle.get(&b.id).map(|h| (h.lage, b.mass(), h.plan.bau.hoehe * voll))
        })
    }
    /// Height of the roof over a place, 0 where the sky is free.
    pub fn dach(&self, welt: &Welt, p: regeln::Ort) -> f32 {
        nachbarn::alle(welt)
            .filter(|b| {
                !matches!(b.art, Art::Burg | Art::Weg | Art::Weide | Art::Acker | Art::Weinberg | Art::Hopfengarten | Art::Marktplatz | Art::Stadtkirche)
                    && !b.art.burgteil()
                    && b.fortschritt() > 0.5
                    && b.drin(p, 0.4)
            })
            .filter_map(|b| self.alle.get(&b.id).map(|h| h.lage.origin.y + h.plan.bau.hoehe))
            .fold(0., f32::max)
    }
    /// How high castle, church and the mouth of a gallery reach over every metre of the valley, as soon as it is different from last time: rain falls into their yards and nowhere under their roofs.
    pub fn hochbauten(&mut self, welt: &Welt) -> Option<Vec<([f32; 2], f32)>> {
        let da: Vec<_> = welt
            .bauten
            .iter()
            .filter(|b| (matches!(b.art, Art::Burg | Art::Stollen) || b.art.burgteil() || b.kirche.is_some()) && b.fortschritt() > 0.5)
            .filter_map(|b| self.alle.get(&b.id).map(|h| (b.id, h)).filter(|h| h.1.plan.hoehen.0 > 0))
            .collect();
        let stand: Vec<_> = da.iter().map(|(id, h)| (*id, std::rc::Rc::as_ptr(&h.plan) as usize)).collect();
        if stand == self.hochstand {
            return None;
        }
        let mut orte = vec![];
        for (_, h) in &da {
            let (n, hoch) = &h.plan.hoehen;
            let [b, t] = h.plan.bau.mass;
            let (zurueck, r, o) = (h.lage.affine_inverse(), b.hypot(t) / 2. + 1., h.lage.origin);
            for x in (o.x - r).floor() as i32..=(o.x + r) as i32 {
                for z in (o.z - r).floor() as i32..=(o.z + r) as i32 {
                    let p = [x as f32 + 0.5, z as f32 + 0.5];
                    let q = zurueck * Vector3::new(p[0], 0., p[1]);
                    let (i, j) = (q.x + b / 2. + 1., q.z + t / 2. + 1.);
                    if i >= 0.
                        && j >= 0.
                        && (i as usize) < *n
                        && let Some(y) = hoch.get(j as usize * n + i as usize).filter(|y| **y > 2.2)
                    {
                        orte.push((p, o.y + y));
                    }
                }
            }
        }
        self.hochstand = stand;
        Some(orte)
    }
    /// Whether a house, a wall or a tower may hide part of whoever stands here. Rather once too often than too seldom.
    pub fn verdeckt(&self, welt: &Welt, p: Vector3, auge: Vector3) -> bool {
        let (dx, dz) = (auge.x - p.x, auge.z - p.z);
        let weit = dx.hypot(dz).max(0.1);
        let (dx, dz, steigt) = (dx / weit, dz / weit, (auge.y - p.y).max(0.) / weit);
        nachbarn::alle(welt).filter(|b| !matches!(b.art, Art::Weg | Art::Acker)).any(|b| {
            let (x, z) = (b.ort[0] - p.x, b.ort[1] - p.z);
            let (vor, r) = (x * dx + z * dz, b.mass()[0].hypot(b.mass()[1]) / 2. + 1.);
            if vor < -r || vor > weit + r || (x * dz - z * dx).abs() > r {
                return false;
            }
            let Some(h) = self.alle.get(&b.id) else { return false };
            let oben = h.lage.origin.y + h.plan.bau.hoehe + 0.2;
            // From where the line of sight enters its circle to where it leaves it, as long as that is not over the ridge yet.
            let (ab, bis) = ((vor - r).max(0.), (vor + r).min(weit));
            let ((n, hoch), [breit, tief], (sin, cos)) = (&h.plan.hoehen, h.plan.bau.mass, b.dreh.sin_cos());
            (0..=((bis - ab) / 0.5) as usize).map(|k| ab + k as f32 * 0.5).take_while(|s| p.y + steigt * s < oben).any(|s| {
                let q = [p.x + dx * s, p.z + dz * s];
                if *n == 0 {
                    return b.drin(q, 0.7);
                }
                // As high as the roof is just there, and half a metre around.
                let (x, z) = (q[0] - b.ort[0], q[1] - b.ort[1]);
                let (x, z) = (x * cos - z * sin + breit / 2. + 1., x * sin + z * cos + tief / 2. + 1.);
                [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)].into_iter().any(|(a, c)| {
                    let (i, j) = (x + a, z + c);
                    i >= 0. && j >= 0. && (i as usize) < *n && hoch.get(j as usize * n + i as usize).is_some_and(|y| *y > 0. && h.lage.origin.y + y + 0.2 > p.y + steigt * s)
                })
            })
        })
    }
    /// The same with everything the eye itself must stay out of: the towers of the castle and the crags.
    pub fn hindernis(&self, welt: &Welt, p: regeln::Ort) -> f32 {
        let burg = nachbarn::alle(welt)
            .filter(|b| ((b.art == Art::Burg || b.art.burgteil()) && b.fortschritt() > 0.5 || b.kirche.is_some() && (b.stufe > 0 || b.fertig())) && b.drin(p, 1.))
            .filter_map(|b| {
                let h = self.alle.get(&b.id)?;
                let (n, hoch) = &h.plan.hoehen;
                let q = h.lage.affine_inverse() * Vector3::new(p[0], 0., p[1]);
                let [i, j] = [q.x + h.plan.bau.mass[0] / 2. + 1., q.z + h.plan.bau.mass[1] / 2. + 1.].map(|k| k.max(0.) as usize);
                (i < *n).then(|| hoch.get(j * n + i)).flatten().map(|y| h.lage.origin.y + y)
            });
        let fels = if welt.land.ist_fels(p) { welt.land.y(p) + 3. } else { 0. };
        burg.fold(self.dach(welt, p).max(fels), f32::max)
    }
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Haeuser");
        eltern.add_child(&wurzel);
        let mut schneestoff = ShaderMaterial::new_gd();
        schneestoff.set_shader(&load::<Shader>("res://shader/schneesaum.gdshader"));
        let stoffe = Stoffe::gemerkt();
        schneestoff.set_shader_parameter("bild", &stoffe.bild());
        // The goods look for their shapes as soon as they are there.
        geraete_dazu(crate::festplatz::eigenes(&stoffe));
        geraete_dazu(vec![("plane", planen::tuch())]);
        let koerbe = [("hopfen", voller_korb(zimmerei::hopfenhaufen)), ("trauben", voller_korb(zimmerei::wein::traubenhaufen))];
        geraete_dazu(koerbe.into_iter().filter_map(|(n, k)| Some((n, k?))).collect());
        geraete_dazu(maische().map(|m| ("maische", m)).into_iter().collect());
        Self {
            rammstoss: None,
            wind: 0.6,
            hochstand: vec![],
            torlaute: vec![],
            waren: Waren::neu(&mut wurzel),
            hausrat: Default::default(),
            schein: crate::schein::Schein::neu(&mut wurzel, &stoffe),
            wurzel,
            stoffe,
            formen: HashMap::new(),
            werkstatt: HashMap::new(),
            vorrat: HashMap::new(),
            eigene: HashMap::new(),
            halb: HashMap::new(),
            mauerstueck: None,
            alle: HashMap::new(),
            zelte: vec![],
            qualmstoffe: rauch::qualmstoffe(),
            schneestoff,
            gestapelt: Default::default(),
            turm: Default::default(),
            vorschau: None,
            steg: vec![],
            vorschaurand: crate::leute::umriss::strich(Color::from_rgb(0.62, 1.7, 0.2), 0.5, 0., 0.6),
            takt: 0.,
            horn: 0.,
            maler: (None, false),
            plan: Default::default(),
            auge: Vector3::UP * 1e4,
            doerfer: vec![],
            wappen: vec![],
        }
    }
    /// The shape of a house. The first of its kind is worked out beside the game: until then nothing, unless one waits.
    /// Above the lowest byte the seed carries how far its roof may reach, see `packe`, or the stretches of fence a field leaves out.
    fn form(&mut self, art: Art, saat: u64, warten: bool) -> Option<std::rc::Rc<Form>> {
        let k = schluessel(art, saat);
        let saat = k.1;
        if let Some(f) = self.formen.get(&k) {
            return Some(f.clone());
        }
        if !art.burgteil() && art != Art::Stadtkirche {
            zart(art)?;
        }
        if warten {
            let roh = self.vorrat.remove(&k).unwrap_or_else(|| Rohform::neu(art, saat));
            let f = self.fertige(roh);
            self.formen.insert(k, f.clone());
            return Some(f);
        }
        if !self.halb.contains_key(&k) {
            let her = self.werkstatt.entry(k).or_insert_with(|| {
                let (hin, her) = std::sync::mpsc::channel();
                std::thread::spawn(move || hin.send(Rohform::neu(art, saat)));
                her
            });
            let roh = her.try_recv().ok()?;
            self.werkstatt.remove(&k);
            self.halb.insert(k, (roh, Einsaetze::default()));
        }
        let (roh, einsatz) = self.halb.get_mut(&k).unwrap();
        if !einsatz.weiter(&[&roh.nah, &roh.fern, &roh.schatten], &self.stoffe) {
            return None;
        }
        let (roh, einsatz) = self.halb.remove(&k).unwrap();
        let f = self.zusammen(roh, einsatz.netze);
        self.formen.insert(k, f.clone());
        Some(f)
    }
    fn saumnetz(&self, saum: zimmerei::Netz) -> Gd<ArrayMesh> {
        let mut m = netz(&[saum], &self.stoffe);
        m.surface_set_material(0, &self.schneestoff);
        m
    }
    /// The snow for this shape as soon as it is there. Nothing: ask again.
    fn saum(&self, f: &Form) -> Option<Option<Gd<ArrayMesh>>> {
        let mut s = f.saum.borrow_mut();
        if let Saum::Kommt(her) = &*s {
            let neu = match her.try_recv() {
                Ok(n) => n,
                Err(std::sync::mpsc::TryRecvError::Empty) => return None,
                Err(_) => None,
            };
            *s = Saum::Da(neu.map(|n| self.saumnetz(n)));
        }
        let Saum::Da(m) = &*s else { return None };
        Some(m.clone())
    }
    fn fertige(&self, mut r: Rohform) -> std::rc::Rc<Form> {
        let _p = landschaft::profil::teil("Haus Netze");
        if let Some(Hinueber(mut netze)) = r.gepackt.take() {
            netze.iter_mut().zip([&r.nah, &r.fern, &r.schatten]).for_each(|(m, f)| beziehen(m, f, &self.stoffe));
            return self.zusammen(r, netze.to_vec());
        }
        let netze = [&r.nah, &r.fern, &r.schatten].map(|f| {
            landschaft::atem::atme();
            einsetzen(f, &self.stoffe)
        });
        self.zusammen(r, netze.to_vec())
    }
    fn zusammen(&self, r: Rohform, netze: Vec<Gd<ArrayMesh>>) -> std::rc::Rc<Form> {
        let m = |f: &[Rohflaeche]| einsetzen(f, &self.stoffe);
        let [nah, fern, schatten] = netze.try_into().unwrap();
        let kirche = r.bau.mass == zimmerei::KIRCHENMASS;
        std::rc::Rc::new(Form {
            treffer: r.treffer,
            traufe: r.traufe,
            saum: {
                // Only roofs have eaves.
                let dach = |n: &&zimmerei::Netz| matches!(n.stoff, zimmerei::Stoff::Schindel | zimmerei::Stoff::Ziegel | zimmerei::Stoff::Stroh);
                std::cell::RefCell::new(Saum::Kommt(saum_nebenher(r.bau.fern.iter().filter(dach).cloned().map(|n| if kirche { steht(n) } else { n }).collect())))
            },
            scheiben: r.scheiben,
            nah,
            fern,
            schatten,
            dreht: r.dreht.iter().map(|d| (m(&d.0), d.1, d.2)).collect(),
            bau: r.bau,
            hoehen: r.hoehen,
            weg: r.weg.map(|w| m(&w)),
            geruest: r.geruest.map(|w| m(&w)),
        })
    }
    /// Works out the houses of a whole village on all cores, before they are put up one after the other.
    fn vorarbeiten(&mut self, welt: &Welt) {
        let wer: Vec<_> = verschieden(welt, &self.plan).into_iter().filter(|k| !self.formen.contains_key(k) && !self.vorrat.contains_key(k)).collect();
        self.vorrat.extend(landschaft::atem::viele(&wer, |&k| (k, Rohform::neu(k.0, k.1))));
    }
    /// The tent of a household, or that of the lord for whoever has none: which one it is, its doorway and its dark.
    pub fn zelt(&self, haushalt: u32) -> Option<(u8, [Vector3; 2])> {
        let nr = |wer: u32| self.zelte.iter().position(|z| z.0 == wer);
        let nr = nr(haushalt).or_else(|| nr(crate::lagerplatz::HERR))?;
        Some((100 + nr as u8, [self.zelte[nr].1, self.zelte[nr].2]))
    }
    /// What `vorarbeit` has done meanwhile.
    pub fn bringe(&mut self, v: Vorarbeit) {
        (self.vorrat, self.eigene) = v.0.hole().unwrap_or_default();
    }
    pub fn zeige(&mut self, welt: &Welt, abend: f32, tempo: f32, dt: f32) {
        let mut neu = false;
        self.horn = if welt.alarm() { self.horn + dt * tempo } else { 0. };
        let laeutet = self.horn > 0. && self.horn < STURMLAEUTEN;
        let winter = (0.772..0.97).contains(&welt.jahresgang());
        self.doerfer_zeigen(welt, abend);
        let nahe: Vec<u8> = (0..self.doerfer.len() as u8).filter(|&nr| self.doerfer[nr as usize].nah).collect();
        self.alle.retain(|id, h| {
            let bleibt = match h.von {
                None => welt.bau(*id).is_some_and(|b| !crate::lagerplatz::statt_burg(welt, b)),
                Some(nr) => nahe.contains(&nr) && welt.herrschaft(nr).is_some_and(|h| h.dorf.bauten.iter().any(|b| b.id == *id)),
            };
            if !bleibt {
                neu |= h.licht > 0.;
                h.knoten.queue_free();
            }
            bleibt
        });
        let umbau = welt.bauten.iter().any(|b| b.art.burgteil());
        self.plan.frisch(welt, &nahe);
        // A whole ring of sites comes one by one. What an old wall turns into is put up first, then the old one goes.
        let (alles, anfang) = (self.alle.is_empty(), landschaft::profil::faden());
        if alles {
            self.vorarbeiten(welt);
        }
        let mut mauert = false;
        let unsere = welt.bauten.iter().filter(|b| !crate::lagerplatz::statt_burg(welt, b)).map(|b| (None, b));
        let ihre = welt.herrschaften.liste.iter().filter(|h| nahe.contains(&h.nr)).flat_map(|h| h.dorf.bauten.iter().map(move |b| (Some(h), b)));
        for (herr, b) in unsere.chain(ihre) {
            let gestalt = self.plan.wehr.1.get(&b.id).copied();
            let fremd = herr.map(|h| nachbarn::hausschluessel(welt, h, b));
            let eng = self.plan.eng.1.get(&b.id).copied().unwrap_or(0) << 8;
            let stufe = gestalt.map_or(b.stufe as u64 + if b.art == Art::Burg && umbau { UMBAU } else { eng }, |g| g.1);
            let stufe = if b.kirche.is_some() { crate::kirche::schluessel(crate::kirche::modell(b)) } else { stufe };
            let stufe = fremd.filter(|_| gestalt.is_none()).unwrap_or(stufe);
            let schraeg = self.plan.haenge.1.get(&b.id).map(|h| h ^ eng);
            let stufe = schraeg.unwrap_or(stufe);
            let passt = self.alle.get(&b.id).is_some_and(|h| h.stufe == stufe);
            if !passt && !alles && (mauert && gestalt.is_some() || landschaft::profil::faden() - anfang > 2.5 || landschaft::profil::genug()) {
                continue;
            }
            if !passt {
                let da = if alles { self.eigene.remove(&(b.id, stufe)) } else { None };
                let form = match gestalt {
                    _ if da.is_some() => da.map(|r| self.fertige(r)),
                    // A whole ring of theirs is cut beside the game, two pieces at a time, and so are their houses.
                    _ if herr.is_some() && schraeg.is_none() => {
                        let k = schluessel(b.art, stufe);
                        let neu = !self.formen.contains_key(&k) && !self.werkstatt.contains_key(&k) && !self.halb.contains_key(&k);
                        if neu && self.werkstatt.len() >= 2 {
                            continue;
                        }
                        if let Some((g, _, strich)) = gestalt.filter(|_| neu) {
                            let (hin, her) = std::sync::mpsc::channel();
                            std::thread::spawn(move || hin.send(Rohform::aus(g.baue_dort(strich), None)));
                            self.werkstatt.insert(k, her);
                        }
                        self.form(b.art, stufe, false)
                    }
                    Some(_) => {
                        let (roh, mut einsatz) = match self.mauerstueck.take().filter(|m| m.0 == (b.id, stufe)) {
                            Some(m) => m.1,
                            None => {
                                let _p = landschaft::profil::teil("Haus formen");
                                (self.plan.forme(welt, b), Einsaetze::default())
                            }
                        };
                        let _p = landschaft::profil::teil("Haus Netze");
                        let drei: [&[Rohflaeche]; 3] = [&roh.nah, &roh.fern, &roh.schatten];
                        if alles {
                            einsatz.sofort(&drei, &self.stoffe);
                        }
                        if einsatz.weiter(&drei, &self.stoffe) {
                            Some(self.zusammen(roh, einsatz.netze))
                        } else {
                            // The next stretch waits, or it would push this one out.
                            mauert = true;
                            self.mauerstueck = Some(((b.id, stufe), (roh, einsatz)));
                            None
                        }
                    }
                    None if schraeg.is_some() => Some(self.fertige(self.plan.forme(welt, b))),
                    None => self.form(b.art, if matches!(b.art, Art::Burg | Art::Stadtkirche) { stufe } else { b.saat % 8 + eng }, alles),
                };
                let Some(f) = form else { continue };
                landschaft::atem::atme();
                let _p = landschaft::profil::teil("Haus aufstellen");
                if let Some(mut h) = self.alle.remove(&b.id) {
                    h.knoten.queue_free();
                }
                let vorher = b.wehr.as_ref().and_then(|w| w.steht).map(|s| self.fertige(Rohform::aus(crate::wehr::gestalt(welt, b, s).baue(), None)));
                // The new walls rise where the castle stands, not in the masons' yard.
                let wo = if b.art.burgteil() { &welt.bauten[0] } else { b };
                let l = lage(wo.ort, if b.wehr.is_some() { crate::wehr::fuss(welt, b) } else { boden(welt, wo.art, wo.ort, wo.dreh) }, wo.dreh);
                let mut k = Node3D::new_alloc();
                k.set_transform(l);
                // What the masons add comes from the same kiln as the castle it belongs to,
                // and the long roof over all the pieces of a wall from one of its own.
                let ofen = match b.art {
                    Art::Mauer => brand(0),
                    a if a == Art::Burg || a == Art::Stadtkirche || a.burgteil() => BURGBRAND,
                    _ => brand(b.an.unwrap_or(b.id)),
                };
                let mut teile = huelle(&mut k, &f, ofen);
                let raeder: Vec<_> = f
                    .dreht
                    .iter()
                    .enumerate()
                    .map(|(nr, (mesh, ort, achse))| {
                        let mut m = MeshInstance3D::new_alloc();
                        m.set_mesh(mesh);
                        m.set_position(*ort);
                        sicht(&m, 0., 260.);
                        if b.art == Art::Glockenturm && nr != zimmerei::glockenturm::SEIL_NR {
                            // Under its roof nothing gets wet or white.
                            m.set_instance_shader_parameter("schirm", &99f32.to_variant());
                        }
                        k.add_child(&m);
                        teile.push(m.clone());
                        (m, *achse)
                    })
                    .collect();
                let laternen = match b.art {
                    Art::Burg | Art::Stadtkirche => 8,
                    Art::Festplatz => 4,
                    Art::Garten => 2,
                    Art::Tor => 3,
                    _ => 1,
                };
                let mut quellen: Vec<_> = f.bau.lichter.iter().take(laternen).map(|&p| (Vector3::from_array(p) + Vector3::BACK * 0.62, Some(Vector3::from_array(p)))).collect();
                let laternen = quellen.len();
                // One source per busy frontage, never one per window.
                if b.art == Art::Taverne {
                    for d in [Vector3::RIGHT, Vector3::LEFT, Vector3::FORWARD, Vector3::BACK] {
                        let fenster = f.scheiben.iter().filter(|s| s.aussen.dot(d) > 0.95);
                        let n = fenster.clone().count();
                        if n > 0 {
                            quellen.push((fenster.fold(Vector3::ZERO, |p, s| p + s.mitte) / n as f32 + d * 1.15, None));
                        }
                    }
                }
                let lampen = quellen
                    .into_iter()
                    .map(|(p, flamme)| match flamme {
                        Some(f) => crate::formen::laterne(&mut k, p, f, 6.2),
                        None => crate::formen::lampe(&mut k, p, 6.2, false),
                    })
                    .collect();
                let kessel = f.bau.plaetze.iter().filter(|p| p.name == "kessel").map(|p| (Qualm::Dampf, &p.ort));
                let fahnen = f.bau.rauch.iter().map(|p| (Qualm::Kamin, p)).chain(f.bau.dampf.iter().map(|p| (Qualm::Schwaden, p))).chain(kessel);
                let rauch = fahnen.map(|(was, p)| self.qualm(&mut k, was, *p)).collect();
                // What makes room is taken down from the top while the new walls start.
                let weg = f.weg.as_ref().map(|mesh| {
                    let mut m = MeshInstance3D::new_alloc();
                    m.set_mesh(mesh);
                    sicht(&m, 0., 260.);
                    k.add_child(&m);
                    m
                });
                let leiter = f.bau.dachdecker.as_ref().filter(|_| !b.fertig()).map(|d| leiter(&mut k, d, &self.stoffe));
                let geruest = f.geruest.as_ref().map(|mesh| {
                    let mut m = MeshInstance3D::new_alloc();
                    m.set_mesh(mesh);
                    m.set_visible(false);
                    sicht(&m, 0., 260.);
                    k.add_child(&m);
                    (m, -1.)
                });
                let kran = (b.kirche.is_some() && !b.fertig()).then(|| crate::kirche::Kran::neu(&mut k, b, &self.stoffe));
                let bruchkran = (b.art == Art::Steinbruch).then(|| crate::bruchkran::Bruchkran::neu(&mut k, &f.bau, &self.stoffe));
                let glocke = (b.art == Art::Glockenturm && b.fertig()).then(|| crate::glockenturm::Glockenturm::neu(&mut k, b.saat));
                let (mut alt, mut altes_tor) = (vec![], vec![]);
                if let Some(v) = vorher {
                    for (mesh, von, bis, wurf) in [(&v.nah, 0., FERN, Wurf::OFF), (&v.fern, FERN, 0., Wurf::OFF), (&v.schatten, 0., 0., Wurf::SHADOWS_ONLY)] {
                        let mut m = MeshInstance3D::new_alloc();
                        m.set_mesh(mesh);
                        m.set_cast_shadows_setting(wurf);
                        sicht(&m, von, bis);
                        k.add_child(&m);
                        alt.push(m);
                    }
                    // The leaves of the old gate do their work to the end.
                    if b.art == Art::Tor {
                        altes_tor = v.dreht.iter().map(|d| d.1).collect();
                        for (mesh, ort, _) in &v.dreht {
                            let mut m = MeshInstance3D::new_alloc();
                            m.set_mesh(mesh);
                            m.set_position(*ort);
                            sicht(&m, 0., 260.);
                            k.add_child(&m);
                            alt.push(m);
                        }
                    }
                }
                self.wurzel.add_child(&k);
                self.alle.insert(
                    b.id,
                    Haus {
                        knoten: k,
                        von: herr.map(|h| h.nr),
                        tueren: HashMap::new(),
                        herberge: Default::default(),
                        teile,
                        schnee: None,
                        heizt: false,
                        plan: f,
                        lage: l,
                        saum_offen: true,
                        fortschritt: -1.,
                        licht: -1.,
                        laterne: -1.,
                        bluete: -1.,
                        lampen,
                        laternen,
                        rauch,
                        raeder,
                        schwung: 0.,
                        muehle: None,
                        stufe,
                        weg,
                        leiter,
                        schmuck: None,
                        alt,
                        altes_tor,
                        torstand: None,
                        geruest,
                        kran,
                        bruchkran,
                        glocke,
                        auf: 0.,
                        wunde: 0.,
                    },
                );
            }
            if let Some(saum) = self.alle.get(&b.id).filter(|h| h.saum_offen).and_then(|h| self.saum(&h.plan)) {
                let h = self.alle.get_mut(&b.id).unwrap();
                h.saum_offen = false;
                h.schnee = saum.map(|mesh| {
                    let mut m = MeshInstance3D::new_alloc();
                    m.set_mesh(&mesh);
                    m.set_cast_shadows_setting(Wurf::OFF);
                    m.set_visible(false);
                    sicht(&m, 0., 87.);
                    h.knoten.add_child(&m);
                    m
                });
            }
            let h = self.alle.get_mut(&b.id).unwrap();
            // The travelling master leans the ladder against the house again, for as long as he has work up there.
            let meister = welt
                .baumeister
                .da
                .as_ref()
                .is_some_and(|g| g.bau == b.id && g.phase == regeln::meister::Phase::Schmueckt && welt.wer(g.mensch).is_some_and(|m| regeln::abstand(m.ort, b.ort) < 16.));
            if meister && h.leiter.is_none() {
                h.leiter = h.plan.bau.dachdecker.as_ref().map(|d| leiter(&mut h.knoten, d, &self.stoffe));
            }
            if let Some(s) = b.schmuck {
                if h.schmuck.as_ref().is_none_or(|x| x.0 != s.wer) {
                    h.schmuecken(s.wer, &self.stoffe);
                }
                if let Some((_, teile, _)) = h.schmuck.as_mut().filter(|x| x.2 != s.stand).map(|x| {
                    x.2 = s.stand;
                    x
                }) {
                    teile.iter_mut().for_each(|t| t.set_instance_shader_parameter("fortschritt", &s.stand.to_variant()));
                }
            }
            if let Some(l) = &mut h.leiter {
                let an = meister && b.schmuck.is_none_or(|s| s.stand < 1.)
                    || b.dach
                        .as_ref()
                        .is_some_and(|d| (d.von - 0.04..d.bis).contains(&b.fortschritt()) || welt.leute.iter().any(|m| Welt::oben(m) && regeln::abstand(m.ort, d.fuss) < 0.5));
                if l.is_visible() != an {
                    l.set_visible(an);
                }
            }
            // Its ground is dug level under it.
            if b.kirche.is_some() && b.stufe == 0 || b.am_hang && b.fortschritt() < 0.2 {
                let y = boden(welt, b.art, b.ort, b.dreh);
                if h.lage.origin.y != y {
                    h.lage.origin.y = y;
                    h.knoten.set_position(h.lage.origin);
                }
            }
            if b.kirche.is_some() {
                if let Some(kran) = &mut h.kran {
                    kran.zeige(&mut h.knoten, b, &self.stoffe, tempo, dt);
                }
            }
            // The masons of the castle put theirs up while the walls rise and take it down again under the last tiles.
            let mauern = burgturm::mauern(welt, b);
            let ruestung = b.kirche.as_ref().map_or((mauern / 0.4).min((1. - mauern) / 0.12), |k| k.geruest).clamp(0., 1.);
            if let Some((g, da)) = h.geruest.as_mut().filter(|g| g.1 != ruestung) {
                *da = ruestung;
                g.set_visible(ruestung > 0.);
                g.set_instance_shader_parameter("fortschritt", &ruestung.max(0.02).to_variant());
            }
            // Older parts of the church stand from the first moment on.
            let steht = if b.wehr.is_some() && b.fertig() {
                crate::wehr::rest(b)
            } else if b.kirche.is_some() {
                b.fortschritt().max(0.001)
            } else if b.abriss() && b.fortschritt() < regeln::bauen::GRABEN {
                // No pegs and strings where something has gone.
                0.
            } else {
                burgturm::mauern(welt, b)
            };
            // The roofer climbs down when the last tiles lie, at 0.91, and the ridge would come a little later. If nobody goes on then, there was a gap to look through.
            let steht = if b.kirche.is_none() && (0.908..0.926).contains(&steht) { 0.926 } else { steht };
            let frisch = h.fortschritt < 0.;
            if h.fortschritt != steht {
                h.fortschritt = steht;
                // Only once the new stage closes in the old one is taken down.
                let alt = crate::wehr::altes(b);
                for t in &mut h.alt {
                    t.set_instance_shader_parameter("fortschritt", &alt.to_variant());
                }
                if let Some(m) = &mut h.weg {
                    let rest = 1. - b.fortschritt() * 3.;
                    m.set_visible(rest > 0.);
                    m.set_instance_shader_parameter("fortschritt", &rest.clamp(0.02, 1.).to_variant());
                }
                for t in &mut h.teile {
                    t.set_instance_shader_parameter("fortschritt", &steht.to_variant());
                    // Without its roof one sees the rafters, see `rohnetz_haus`.
                    t.set_lod_bias(if steht < 1. { 1e4 } else { 1. });
                }
                if h.licht.max(h.laterne) > 0. {
                    crate::schein::neu(&h.teile[0]);
                }
            }
            // The house of a yard has no work of its own: whoever works at its annexes lives there.
            let wirtschaft = b.art.plan().haende == 0 && welt.bauten.iter().any(|x| x.an == Some(b.id) && welt.haende(x.id) > 0);
            let bewohnt = match b.art {
                _ if herr.is_some_and(|h| h.buch.einwohner <= 0.) => false,
                Art::Wohnhaus | Art::Bauernhof | Art::Handwerkerhaus | Art::Wachturm if herr.is_some() => true,
                Art::Wohnhaus => welt.haushalte.iter().any(|x| welt.heim(x.id) == b.id),
                Art::Burg | Art::Taverne | Art::Gaestehaus | Art::Marktplatz | Art::Stadtkirche | Art::Lager | Art::Keller => true,
                _ if b.art.wehr() => b.haelt(),
                _ => wirtschaft || welt.haende(b.id) > 0,
            };
            // Lights go out when people sleep; a lantern at the castle stays.
            let stunde = welt.stunde();
            // At the tavern they do when it closes.
            let (ab, dauer) = if b.art == Art::Taverne { (if welt.sperrstunde() { 19. } else { regeln::not::SPERRSTUNDE }, 0.7) } else { (21.3, 1.6) };
            let ruhe = if b.art == Art::Taverne && welt.schankpause() { 1. } else { ((stunde - ab) / dauer).max((5.3 - stunde) / 1.6).clamp(0., 1.) };
            // What of the windows and of the lantern at the door is left then. Where the rules see a dark door at night, it is dark.
            let (wach, laterne) = match b.art {
                Art::Burg | Art::Taverne | Art::Tor | Art::Marktplatz => (0.5, 1.),
                Art::Wachturm => (0.3, 1.),
                Art::Mauer | Art::Eckturm => (0.4, 0.8),
                // A lamp for whoever comes late.
                Art::Gaestehaus => (0.2, 0.8),
                Art::Lager | Art::Keller => (0.02, 0.6),
                // The light at the altar never goes out.
                Art::Stadtkirche => (0.55, 0.55),
                // Somebody is at work in there.
                Art::Backstube | Art::Schmiede | Art::Muehle if b.ruhe < 20. => (1., 1.),
                Art::Wohnhaus => (0.08 + 0.16 * (b.saat % 5) as f32 / 4., 0.6),
                _ => (0.02, 0.),
            };
            // Nobody lives there, but the lantern belongs to everybody and burns until the last ones go home.
            let platz = matches!(b.art, Art::Glockenturm | Art::Brunnenhaus | Art::Marktkreuz | Art::Garten | Art::Festplatz | Art::Pranger | Art::Kapelle);
            let [licht, laterne] = if (bewohnt || platz) && (b.fertig() || b.nutzt()) {
                [(if platz { 0. } else { abend }, wach), (crate::lampen::angezuendet(abend, crate::lampen::los(b.ort[0], b.ort[1])), laterne)]
                    .map(|(an, bleibt)| an * (1. - ruhe * (1. - bleibt)))
            } else {
                [0.; 2]
            };
            if b.art == Art::Gaestehaus {
                crate::herberge::zeige(welt, h, &self.stoffe, dt * tempo);
            }
            let anders = |neu: f32, alt: f32| (neu - alt).abs() > 0.02 || neu == 0. && alt != 0.;
            if anders(licht, h.licht) || anders(laterne, h.laterne) {
                neu |= licht > 0. || h.licht > 0.;
                (h.licht, h.laterne) = (licht, laterne);
                for t in &mut h.teile {
                    t.set_instance_shader_parameter("licht", &licht.to_variant());
                    t.set_instance_shader_parameter("laterne", &laterne.to_variant());
                }
                crate::schein::neu(&h.teile[0]);
                for (k, l) in h.lampen.iter_mut().enumerate() {
                    let hell = if k < h.laternen { laterne } else { licht };
                    l.set_visible(hell > 0.03);
                    l.set_param(light_3d::Param::ENERGY, 4.25 * hell);
                }
            }
            let bluete = crate::spuren::bluete(welt, b);
            if (bluete - h.bluete).abs() > 0.05 || bluete == 0. && h.bluete != 0. {
                h.bluete = bluete;
                // Near shape, far shape and shadow.
                for t in h.teile.iter_mut().take(3) {
                    t.set_instance_shader_parameter("bluete", &bluete.to_variant());
                }
            }
            // Sails and wheels gather way slowly and run down slowly.
            if b.wehr.is_some() {
                if b.art == Art::Mauer && !h.raeder.is_empty() {
                    let nah = welt.leute.iter().any(|m| m.drin.is_none() && (m.ort[0] - b.ort[0]).abs() < 1.7 && (m.ort[1] - b.ort[1]).abs() < 1.7);
                    h.auf += ((nah as u8 as f32) - h.auf).clamp(-dt * tempo, 1.6 * dt * tempo);
                }
                if b.art == Art::Tor {
                    let s = b.wehr.as_ref().map_or(0., |w| w.schaden);
                    // Under the ram it shakes with every blow and calms down in between.
                    h.auf = match self.rammstoss {
                        Some((tor, seit)) if tor == b.id => (-3. * seit).exp(),
                        _ if s > h.wunde + 0.001 => 1.,
                        _ => (h.auf - 1.7 * dt * tempo).max(0.),
                    };
                    h.wunde = s;
                }
                let liegt = if b.wehr.as_ref().is_some_and(|w| w.bruch) { h.lage.affine_inverse() * crate::wehr::liegt(welt, b) } else { Transform3D::IDENTITY };
                for (k, (m, ort)) in h.alt.iter_mut().skip(3).zip(&h.altes_tor).enumerate() {
                    m.set_transform(crate::wehr::fluegel(b, k, *ort, 0., liegt));
                }
                // Broken it falls faster and faster, mended it is lifted back onto its hinges.
                let fall = b.wehr.as_ref().filter(|_| b.art == Art::Tor).map_or(1., |w| {
                    let da = h.torstand.get_or_insert(Torstand { offen: w.offen, bruch: w.bruch, seit: 9., von: vec![] });
                    if let Some(was) = crate::wehr::torlaut(b, da.offen, w.offen) {
                        self.torlaute.push(crate::leute::Schlag { was, ort: h.lage.origin + Vector3::UP * 0.05, blick: b.dreh });
                    }
                    da.offen = w.offen;
                    if da.bruch != w.bruch {
                        (da.bruch, da.seit, da.von) = (w.bruch, 0., h.raeder.iter().map(|r| r.0.get_transform()).collect());
                    }
                    da.seit += dt * tempo;
                    if w.bruch { (da.seit / 0.6).powi(2) } else { da.seit / 1.6 }.min(1.)
                });
                for (k, ((m, _), (_, ort, _))) in h.raeder.iter_mut().zip(&h.plan.dreht).enumerate() {
                    let mut t = crate::wehr::fluegel(b, k, *ort, h.auf, liegt);
                    if let Some(von) = h.torstand.as_ref().filter(|_| fall < 1.).and_then(|s| s.von.get(k)) {
                        t = crate::formen::dazwischen(von, &t, fall);
                    }
                    if m.get_transform() != t {
                        m.set_transform(t);
                    }
                }
            } else if b.art == Art::Weide && !h.raeder.is_empty() {
                // Shut, or the sheep would be gone. It swings in before whoever comes, as the rules have it (Bau::feldzaun).
                let tor = b.welt([0., b.art.plan().mass[1] / 2.]);
                let nah = welt.leute.iter().any(|m| m.drin.is_none() && regeln::abstand(m.ort, tor) < 2.4);
                h.auf += ((nah as u8 as f32) - h.auf).clamp(-0.8 * dt * tempo, 1.4 * dt * tempo);
                let t = h.auf * h.auf * (3. - 2. * h.auf);
                for ((m, _), s) in h.raeder.iter_mut().zip([1., -1.]) {
                    m.set_rotation(Vector3::new(0., s * 1.5 * t, 0.));
                }
            } else if b.kirche.is_some() {
                // Rung up slowly, and they swing out by themselves.
                let soll = welt.laeutet() as u8 as f32;
                h.schwung += (soll - h.schwung) * (dt * tempo * if soll > 0. { 0.8 } else { 0.35 }).min(1.);
                let klein = crate::kirche::kleine_glocke(b, stunde).max(h.schwung);
                if klein > 0.004 {
                    h.auf = (h.auf + dt * tempo) % 1000.;
                    for ((m, _), (_, ort, _)) in h.raeder.iter_mut().zip(&h.plan.dreht) {
                        let schwung = if ort.z < 0. { klein } else { h.schwung };
                        m.set_rotation(Vector3::new(crate::kirche::glocke(*ort, schwung, h.auf), 0., 0.));
                    }
                } else {
                    h.auf = 0.;
                }
            } else if b.art == Art::Wachturm {
                // Rung in a hurry, one swing for two strokes, no wider than its posts allow, then it swings out by itself.
                let laeutet = laeutet && herr.is_none();
                h.schwung += (laeutet as u8 as f32 - h.schwung) * (dt * tempo * if laeutet { 2.5 } else { 0.9 }).min(1.);
                if h.schwung > 0.01 {
                    h.auf = (h.auf + dt * tempo) % 1000.;
                    for (m, _) in &mut h.raeder {
                        m.set_rotation(Vector3::new(0.36 * h.schwung * (h.auf * std::f32::consts::TAU / 0.8).sin(), 0., 0.));
                    }
                }
            } else if let Some(kran) = &mut h.bruchkran {
                kran.zeige(h.raeder.first_mut().map(|r| &mut r.0), welt, b, self.wind, dt * tempo);
            } else if b.art == Art::Glockenturm {
                if b.fertig() && h.glocke.is_none() {
                    h.glocke = Some(crate::glockenturm::Glockenturm::neu(&mut h.knoten, b.saat));
                }
                if let (Some(g), [achse, zapfen, ..]) = (&mut h.glocke, &h.plan.dreht[..]) {
                    self.torlaute.extend(g.zeige(&mut h.raeder, [achse.1, zapfen.1], &h.lage, welt, b, [dt * tempo, dt]));
                }
            } else if b.art != Art::Muehle && !h.raeder.is_empty() {
                let soll = if b.fertig() && b.ruhe < 20. { 0.75 } else { 0.05 * (b.fortschritt() >= 1.) as u8 as f32 };
                h.schwung += (soll - h.schwung) * (dt * 0.35).min(1.);
                for (m, achse) in &mut h.raeder {
                    m.rotate_object_local(*achse, h.schwung * dt * tempo);
                }
            }
            let herd = welt.jahreszeit() != 1 || (17. ..21.).contains(&stunde);
            let qualmt = b.fertig()
                && match b.art {
                    // Every fourth of their hearths is out just now.
                    Art::Wohnhaus if herr.is_some() => bewohnt && herd && ruhe < 1. && b.saat % 4 > 0,
                    Art::Burg if herr.is_some() => bewohnt,
                    _ if herr.is_some() => false,
                    Art::Wohnhaus => herd && welt.hat_rauch(b.id),
                    Art::Burg => true,
                    _ if wirtschaft => herd && ruhe < 1.,
                    _ => b.ruhe < 20.,
                };
            if let Some(s) = &mut h.schnee {
                // No eaves, no icicles: a broken gate has lost its roof.
                let zeigen = winter && (b.fertig() || b.nutzt()) && (b.wehr.is_none() || h.fortschritt > 0.9);
                if s.is_visible() != zeigen {
                    s.set_visible(zeigen);
                }
            }
            let angezuendet = qualmt && !h.heizt && !frisch;
            if h.heizt != qualmt
                && let Some(&[x, _, z]) = h.plan.bau.rauch.first()
            {
                h.heizt = qualmt;
                let kamin = Vector3::new(x, if qualmt { 1. } else { 0. }, z);
                for t in h.teile.iter_mut().take(2) {
                    t.set_instance_shader_parameter("kamin", &kamin.to_variant());
                }
            }
            // Whoever counts the logs has a thin thread over the roof, whoever stuffs the oven a fat one.
            let (dicht, dick) = match welt.stuben() {
                _ if b.art != Art::Wohnhaus => (1., 1.),
                _ if welt.glimmt_nur(b.id) => (0.15, 0.6),
                s if s < 1. => (0.35, 0.8),
                s => (1., if s > 1. { 1.4 } else { 1. }),
            };
            for r in &mut h.rauch {
                qualme(r, qualmt, angezuendet);
                if qualmt && r.get_amount_ratio() != dicht || r.get_scale().x != dick {
                    r.set_amount_ratio(dicht);
                    r.set_scale(Vector3::ONE * dick);
                }
            }
        }
        self.maler.1 |= neu;
        if let Some(karte) = self.maler.0.as_ref().and_then(|m| m.try_recv().ok()) {
            self.maler.0 = None;
            landschaft::karte::fenster_werfen(karte);
        }
        if self.maler.1 && self.maler.0.is_none() {
            // Painted beside the game: at dusk it changes from picture to picture.
            self.maler.1 = false;
            let mut fenster = vec![];
            for h in self.alle.values().filter(|h| h.licht > 0.) {
                let hell = h.plan.scheiben.iter().map(|s| (h.lage * s.mitte, h.lage.basis * s.aussen, s.licht(h.licht, h.lage.origin)));
                fenster.extend(hell.filter(|f| f.2 > 0.));
            }
            let g = landschaft::karte::Gegend::von(&welt.land);
            let (hin, her) = std::sync::mpsc::channel();
            self.maler.0 = Some(her);
            std::thread::spawn(move || hin.send(lichtkarte(&fenster, g)));
        }
        self.waren.deckt(welt.himmel().faellt(welt.zeit), welt.zeit, dt);
        self.takt -= dt;
        if self.takt <= 0. {
            self.takt = 0.2;
            let _p = landschaft::profil::teil("Haus Waren");
            self.waren.zeige(welt, &self.alle, &self.gestapelt);
            drop(_p);
            let _p = landschaft::profil::teil("Haus Rat");
            self.hausrat.zeige(welt, &self.alle, &mut self.wurzel);
        }
    }
    /// Nothing is being built beside the game any more.
    pub fn ruht(&self, schnee: bool) -> bool {
        self.werkstatt.is_empty()
            && self.halb.is_empty()
            && self.maler.0.is_none()
            && !self.maler.1
            && (!schnee || self.alle.values().all(|h| matches!(&*h.plan.saum.borrow(), Saum::Da(_))))
    }
    /// What it still waits for, when a picture will not come.
    #[cfg(werkzeug)]
    pub fn unruhe(&self) -> String {
        format!("Werkstatt {}, halb {}, Maler {} {}", self.werkstatt.len(), self.halb.len(), self.maler.0.is_some(), self.maler.1)
    }
    /// Black round this spot of the roof, so far. `glut` (0-1): how the rim of it glows.
    pub fn russ(&mut self, id: u32, mitte: Vector3, weit: f32, glut: f32) {
        let Some(h) = self.alle.get_mut(&id) else { return };
        for t in &mut h.teile {
            t.set_instance_shader_parameter("russ", &Vector4::new(mitte.x, mitte.y, mitte.z, weit + 10. * (glut * 20.).round()).to_variant());
        }
    }
    /// The house in the hand, or nothing.
    pub fn halte(&mut self, welt: &Welt, was: Option<(Art, [f32; 2], f32)>, rot: bool) {
        let Some((art, ort, dreh)) = was else {
            if let Some((_, mut k, _)) = self.vorschau.take() {
                k.queue_free();
            }
            // A shape asked for and put away again before it was ready still gets finished, for the next time.
            if let Some(a) = self.werkstatt.keys().chain(self.halb.keys()).find(|k| k.1 == vorbild(k.0) && k.0 != Art::Burg).map(|k| k.0) {
                self.form(a, vorbild(a), false);
            }
            return;
        };
        if self.vorschau.as_ref().is_none_or(|v| v.0 != (art, rot)) {
            self.halte(welt, None, false);
            let Some(f) = self.form(art, vorbild(art), false) else { return };
            let [tiefe, mut m] = self.vorschaustoff();
            if rot {
                m.set_shader_parameter("farbe", &Vector3::new(1., 0.12, 0.08).to_variant());
            }
            let mut k = MeshInstance3D::new_alloc();
            k.set_mesh(&f.nah);
            k.set_material_override(&tiefe);
            k.set_cast_shadows_setting(Wurf::OFF);
            // Behind crowns and roofs one still sees where it would stand. The shape from afar will do, and a fence goes with the slope anyway.
            if !matches!(art, Art::Acker | Art::Weide) {
                let mut rand = MeshInstance3D::new_alloc();
                rand.set_mesh(&f.fern);
                if rot {
                    rand.set_material_override(crate::leute::umriss::strich(Color::from_rgb(1.7, 0.18, 0.12), 0.5, 0., 0.6).as_ref());
                } else {
                    rand.set_material_override(self.vorschaurand.as_ref());
                }
                rand.set_cast_shadows_setting(Wurf::OFF);
                k.add_child(&rand);
                // The sails of the mill, the wheel, the leaves of the gate.
                for (mesh, wo, _) in &f.dreht {
                    let mut teil = MeshInstance3D::new_alloc();
                    teil.set_mesh(mesh);
                    teil.set_position(*wo);
                    teil.set_material_override(&tiefe);
                    teil.set_cast_shadows_setting(Wurf::OFF);
                    k.add_child(&teil);
                }
            }
            self.wurzel.add_child(&k);
            self.vorschau = Some(((art, rot), k, [tiefe, m]));
        }
        let (_, k, m) = self.vorschau.as_mut().unwrap();
        let null = boden(welt, art, ort, dreh);
        k.set_transform(lage(ort, null, dreh));
        // Its fence already goes up and down with the ground.
        let mass = if matches!(art, Art::Acker | Art::Weide) { art.plan().mass } else { [0.; 2] };
        let (s, c) = dreh.sin_cos();
        let hoch = |i: usize| {
            let (x, z) = (mass[0] * ((i % 9) as f32 / 8. - 0.5), mass[1] * ((i / 9) as f32 / 8. - 0.5));
            welt.land.y([ort[0] + x * c + z * s, ort[1] - x * s + z * c]) - null
        };
        let hoehe = (mass[0] > 0.).then(|| PackedFloat32Array::from_iter((0..81).map(hoch)).to_variant());
        for m in m {
            hoehe.iter().for_each(|h| m.set_shader_parameter("hoehe", h));
            m.set_shader_parameter("mass", &Vector2::new(mass[0], mass[1]).to_variant());
        }
    }
}
/// Near, far and shade of a house under `k`.
fn huelle(k: &mut Gd<Node3D>, f: &Form, ofen: Vector3) -> Vec<Gd<MeshInstance3D>> {
    let mut teile = vec![];
    for (mesh, von, bis, wurf) in [(&f.nah, 0., FERN, Wurf::OFF), (&f.fern, FERN, 0., Wurf::OFF), (&f.schatten, 0., 0., Wurf::SHADOWS_ONLY)] {
        let mut m = MeshInstance3D::new_alloc();
        m.set_mesh(mesh);
        m.set_cast_shadows_setting(wurf);
        sicht(&m, von, bis);
        m.set_instance_shader_parameter("brand_eigen", &ofen.to_variant());
        if let Some(s) = f.bau.schild() {
            m.set_instance_shader_parameter("schild", &Vector4::from_array(s).to_variant());
        }
        k.add_child(&m);
        teile.push(m);
    }
    crate::formen::eine_mitte(&mut teile[..2]);
    crate::schein::dazu(&teile[0], 0.);
    teile
}
/// Which of its shapes a house has in the hand: the church the finished one.
fn vorbild(art: Art) -> u64 {
    match art {
        Art::Stadtkirche => regeln::kirche::TEILE as u64,
        Art::Burg => 0,
        _ => 1,
    }
}
/// How long the bell on the watchtower is rung when the horn blows, as long as one hears it (sturmglocke in ton.rs).
const STURMLAEUTEN: f32 = 4.;
/// The castle and the church keep their red in every valley, one finds them by that.
const BURGBRAND: Vector3 = Vector3::new(1.04, 1.12, 1.06);
/// What the kiln and the years made of the roof: brick, orange, ox blood, straw brown, crimson, moss.
fn brand(id: u32) -> Vector3 {
    const TON: [[f32; 3]; 7] = [[1., 1., 1.], [1.22, 1.75, 1.25], [0.72, 0.74, 0.95], [1.08, 1.32, 1.], [0.86, 1.72, 1.65], [1.2, 0.84, 0.72], [0.74, 1.32, 1.3]];
    let los = id.wrapping_mul(2654435761) >> 16;
    let hell = 1.02 + (los >> 3 & 15) as f32 * 0.01;
    // Every third number is next door, so neighbours differ.
    Vector3::from_array(TON[(id as usize * 3 + (los & 1) as usize) % TON.len()]) * hell
}

impl Haeuser {
    pub fn benenne(&self, r: &mut crate::benennen::Strahl) {
        self.waren.benenne(r);
        for h in self.alle.values() {
            if let Some(g) = &h.glocke {
                g.tauben.benenne(r, h.lage)
            }
        }
    }
}
