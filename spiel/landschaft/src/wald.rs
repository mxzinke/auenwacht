use crate::{
    boden::{draussen, wildnis},
    form::{FERNE, HERBST, ast, baum, laub, radial},
    netz::Netz,
    obst::Obst,
    stoff,
};
use godot::classes::{
    ArrayMesh, Camera3D, MultiMesh, MultiMeshInstance3D, ShaderMaterial, geometry_instance_3d::ShadowCastingSetting as Wurf, multi_mesh::TransformFormat,
};
use godot::prelude::*;
use regeln::{Baum, Land, Zufall, land::rauschen};
use std::collections::{BTreeMap, HashMap};

pub struct Wald {
    grund: Gd<Node3D>,
    nah: Gd<ShaderMaterial>,
    reisig: Gd<ShaderMaterial>,
    holz: Vec<Vec<Gd<ArrayMesh>>>,
    /// The wood on the hills around the map: kind and trees.
    ferne: Vec<(usize, Gd<MultiMesh>)>,
    ferne_kahl: bool,
    gruppen: Vec<Gruppe>,
    /// The form each tree was given by its place, so that none changes when others are felled.
    formen: HashMap<[u32; 2], (u8, usize)>,
    stand: Vec<Baum>,
    obst: Obst,
    stumpf: Gd<MultiMesh>,
    adern: Vec<[f32; 2]>,
}
struct Gruppe {
    satz: Gd<MultiMesh>,
    knoten: Gd<MultiMeshInstance3D>,
    zweite: Option<(Gd<MultiMesh>, Gd<MultiMeshInstance3D>)>,
    anteil: f32,
    schatten: Gd<MultiMesh>,
    wurf: Gd<MultiMeshInstance3D>,
    kachel: (i32, i32),
    mitte: Vector3,
    form: usize,
    stufe: usize,
    nummern: Vec<usize>,
}

pub fn satz(eltern: &mut Gd<Node3D>, form: &Gd<ArrayMesh>, mitte: Vector3, zahl: usize, schatten: bool, bis: f32) -> Gd<MultiMesh> {
    pflanzung(eltern, form, mitte, zahl, schatten, bis).0
}
pub fn pflanzung(eltern: &mut Gd<Node3D>, form: &Gd<ArrayMesh>, mitte: Vector3, zahl: usize, schatten: bool, bis: f32) -> (Gd<MultiMesh>, Gd<MultiMeshInstance3D>) {
    let mut m = MultiMesh::new_gd();
    m.set_transform_format(TransformFormat::TRANSFORM_3D);
    m.set_mesh(form);
    m.set_instance_count(zahl as i32);
    let mut k = MultiMeshInstance3D::new_alloc();
    k.set_multimesh(&m);
    k.set_position(mitte);
    k.set_visibility_range_end(bis);
    k.set_cast_shadows_setting(if schatten { Wurf::SHADOWS_ONLY } else { Wurf::OFF });
    eltern.add_child(&k);
    (m, k)
}
pub fn ort(land: &Land, p: [f32; 2]) -> Vector3 {
    Vector3::new(p[0], land.y(p), p[1])
}
fn lage(b: &Baum, land: &Land, mitte: Vector3, adern: &[[f32; 2]]) -> Transform3D {
    let t = b.gefaellt.unwrap_or(0.);
    if t >= 2.5 {
        return Transform3D::new(Basis::from_scale(Vector3::splat(0.001)), ort(land, b.ort) - mitte - Vector3::UP);
    }
    let (s, c) = b.sturz.sin_cos();
    let winkel = if t < 1.92 { 1.51 * (t / 1.92).powf(2.35) } else { 1.51 - 0.18 * (1. - (t - 1.92) * 1.8).max(0.) * ((t - 1.92) * 14.).sin().abs() };
    let fall = Basis::from_axis_angle(Vector3::new(c, 0., -s), winkel);
    let dreh = Basis::from_axis_angle(Vector3::UP, b.dreh);
    // Shallow roots on exposed rock give the same trees narrower crowns.
    let karg = adern.iter().map(|&p| ((regeln::abstand(p, b.ort) - 2.) / 7.).clamp(0., 1.)).fold(1., f32::min);
    let k = (0.16 + 0.84 * b.wuchs) * (0.58 + 0.42 * karg);
    let r = k * (0.54 + 0.46 * karg);
    let basis = fall * dreh * Basis::from_scale(Vector3::new(r, k, r));
    let schnitt = Vector3::UP * 0.42 * k;
    let p = ort(land, b.ort) - mitte + schnitt - fall * schnitt;
    Transform3D::new(basis, p)
}
// Render both meshes only within the narrow overlap bands.
fn stufen(d: f32) -> (usize, f32) {
    if d < 25. {
        (0, ((d - 21.) / 4.).max(0.))
    } else if d < 62. {
        (1, ((d - 57.) / 5.).max(0.))
    } else {
        (2, 0.)
    }
}

/// Beyond the map the wood goes on over the hills, thinner where the rock shows.
fn bergwald(eltern: &mut Gd<Node3D>, land: &Land, holz: &[Vec<Gd<ArrayMesh>>]) -> Vec<(usize, Gd<MultiMesh>)> {
    const KACHEL: f32 = 32.;
    let nadel = [0., -0.16, 0.3][land.tal as usize % 3];
    let mut z = Zufall(0x7a11e5);
    let mut gruppen: BTreeMap<(i32, i32, usize), Vec<Transform3D>> = BTreeMap::new();
    let schritt = 4.6;
    let zahl = (2. * 236. / schritt) as i32;
    for j in 0..zahl {
        for i in 0..zahl {
            let [x, v] = [i, j].map(|k| -236. + k as f32 * schritt + z.zwischen(-1.7, 1.7));
            let d = x.abs().max(v.abs()) - 126.;
            if d < 0. || z.zahl() > wildnis(x, v) * 1.15 {
                continue;
            }
            let h = |a: f32, b: f32| draussen(land, x + a, v + b);
            let hoehe = h(0., 0.);
            if (h(1.5, 0.) - h(-1.5, 0.)).hypot(h(0., 1.5) - h(0., -1.5)) / 3. > 0.86 || hoehe < 0.8 || hoehe > 56. {
                continue;
            }
            let dunkel = rauschen(x / 34., v / 34., 9) + hoehe * 0.016 + nadel;
            let art = if dunkel > 0.55 { 3 + usize::from(z.zahl() < 0.72) } else { [0, 0, 1, 2][z.unter(4)] };
            let kachel = (((x + 512.) / KACHEL) as i32, ((v + 512.) / KACHEL) as i32);
            let form = art * 3 + (kachel.0 + kachel.1) as usize % 3;
            let k = z.zwischen(0.72, 1.12);
            let basis = Basis::from_axis_angle(Vector3::UP, z.zahl() * std::f32::consts::TAU) * Basis::from_scale(Vector3::splat(k));
            gruppen.entry((kachel.0, kachel.1, form)).or_default().push(Transform3D::new(basis, Vector3::new(x, hoehe - 0.1, v)));
        }
    }
    let mut alle = vec![];
    for ((_, _, form), orte) in gruppen {
        let mitte = orte[0].origin;
        let mut m = satz(eltern, &holz[form][FERNE], mitte, orte.len(), false, 0.);
        for (i, t) in orte.iter().enumerate() {
            m.set_instance_transform(i as i32, Transform3D::new(t.basis, t.origin - mitte));
        }
        alle.push((form, m));
    }
    alle
}

impl Wald {
    pub fn neu(eltern: &mut Gd<Node3D>, welt: &regeln::Welt) -> Self {
        let land = &welt.land;
        let grund = Node3D::new_alloc();
        eltern.add_child(&grund);
        let bilder = ["blatt", "borke", "feld", "streu", "reisig"];
        let m = stoff("pflanze", &bilder);
        let reisig = stoff("reisig", &bilder);
        let schatten = ShaderMaterial::new_gd();
        let laubschatten = stoff("schatten", &bilder);
        // Conifers have no bare forms.
        let holz: Vec<Vec<_>> = (0..18)
            .map(|i| {
                (0..HERBST + 3)
                    .map(|s| {
                        let s = if !laub(i) && ((4..8).contains(&s) || s >= HERBST) { FERNE } else { s };
                        baum(i / 3, i % 3, s).fertig(match s {
                            3 => &laubschatten,
                            4 => &schatten,
                            6 | 7 => &reisig,
                            _ => &m,
                        })
                    })
                    .collect()
            })
            .collect();
        let mut n = Netz::default();
        ast(&mut n, Vector3::DOWN * 0.21, Vector3::UP * 0.44, 0.52, 0.34, 10, Color::from_rgb(0.32, 0.21, 0.13));
        for j in 0..6 {
            ast(&mut n, Vector3::UP * 0.38, radial(j as f32 * 1.05) * 0.97 - Vector3::UP * 0.09, 0.22, 0.02, 5, Color::from_rgb(0.32, 0.21, 0.13));
        }
        let mitte = Vector3::UP * 0.441;
        for i in 0..=10 {
            let d = radial(i as f32 * std::f32::consts::TAU / 10.);
            for t in [0., 1.] {
                let p = mitte + d * t * 0.34;
                let k = n.punkt(p, Vector3::UP, Color::from_rgb(0.70, 0.46, 0.22), Vector2::new(-4. + p.x, p.z));
                if t > 0. && i > 0 {
                    n.viereck(k - 3, k - 1, k, k - 2);
                }
            }
        }
        let stamm = n.fertig(&m);
        let stumpf = satz(eltern, &stamm, Vector3::ZERO, land.baeume.len(), false, 0.);
        let ferne = bergwald(eltern, land, &holz);
        let mut s = Self {
            adern: welt.adern.iter().map(|a| a.ort).collect(),
            grund,
            nah: m,
            reisig,
            holz,
            ferne,
            ferne_kahl: false,
            stumpf,
            gruppen: vec![],
            formen: HashMap::new(),
            stand: vec![],
            obst: Obst::default(),
        };
        s.obst.zeige(welt, 0.);
        let obst = std::mem::take(&mut s.obst);
        s.gruppiere(land, &land.baeume.iter().chain(obst.baeume()).collect::<Vec<_>>());
        s.obst = obst;
        s
    }
    /// Trees stand in groups by tile and form. Only groups whose trees have changed are planted anew.
    fn gruppiere(&mut self, land: &Land, alle: &[&Baum]) {
        let schluessel = |b: &Baum| b.ort.map(f32::to_bits);
        let mut gruppen = BTreeMap::new();
        let mut formen = HashMap::with_capacity(alle.len());
        for (i, b) in alle.iter().enumerate() {
            let [x, z] = b.ort.map(|v| (v / 24.).floor() as i32);
            let form = self.formen.get(&schluessel(b)).filter(|f| f.0 == b.form).map(|f| f.1).unwrap_or_else(|| {
                // Birch groves along the low shore of the Auental.
                let birke = land.tal == 0 && b.form < 2 && b.ort[0] > 18. && land.y(b.ort) < 1.76 && i % 4 != 0;
                let art = if birke { 2 } else { b.form as usize };
                // Two of the three variants to a tile: half the draw calls, and turned as they are nobody sees it.
                art * 3 + ((x + 2 * z).rem_euclid(3) as usize + if i < land.baeume.len() { i % 2 } else { 0 }) % 3
            });
            formen.insert(schluessel(b), (b.form, form));
            gruppen.entry((x, z, form)).or_insert_with(Vec::new).push(i);
        }
        self.formen = formen;
        let mut stand: Vec<Baum> = alle.iter().map(|&b| b.clone()).collect();
        let alt = std::mem::take(&mut self.stand);
        for mut g in std::mem::take(&mut self.gruppen) {
            let k = (g.kachel.0, g.kachel.1, g.form);
            let gleich = gruppen.get(&k).is_some_and(|n| n.len() == g.nummern.len() && n.iter().zip(&g.nummern).all(|(&n, &a)| schluessel(alle[n]) == schluessel(&alt[a])));
            if gleich {
                let neu = gruppen.remove(&k).unwrap();
                // What is on the screen counts, the difference to it follows below.
                neu.iter().zip(&g.nummern).for_each(|(&n, &a)| stand[n] = alt[a].clone());
                g.nummern = neu;
                self.gruppen.push(g);
            } else {
                g.knoten.queue_free();
                g.wurf.queue_free();
                g.zweite.iter_mut().for_each(|z| z.1.queue_free());
            }
        }
        for ((x, z, form), nummern) in gruppen {
            let mitte = ort(land, [x as f32 * 24. + 12., z as f32 * 24. + 12.]);
            let (m, s) = (&self.holz[form][2], &self.holz[form][3]);
            let (mut satz_baum, knoten) = pflanzung(&mut self.grund, m, mitte, nummern.len(), false, 260.);
            let (mut schatten, wurf) = pflanzung(&mut self.grund, s, mitte, nummern.len(), true, 250.);
            for (j, &i) in nummern.iter().enumerate() {
                let t = lage(alle[i], land, mitte, &self.adern);
                satz_baum.set_instance_transform(j as i32, t);
                schatten.set_instance_transform(j as i32, t);
            }
            self.gruppen.push(Gruppe { knoten, wurf, zweite: None, anteil: 0., satz: satz_baum, schatten, kachel: (x, z), mitte, form, stufe: 2, nummern });
        }
        self.stand = stand;
        self.stumpf.set_instance_count(self.stand.len() as i32);
        self.stuempfe(land);
    }
    fn stuempfe(&mut self, land: &Land) {
        let mut j = 0;
        for b in &land.baeume {
            if b.gefaellt.is_some() {
                self.stumpf.set_instance_transform(j, Transform3D::new(Basis::from_scale(Vector3::splat(b.wuchs)), ort(land, b.ort)));
                j += 1;
            }
        }
        self.stumpf.set_visible_instance_count(j);
    }
    pub fn zeige(
        &mut self,
        welt: &regeln::Welt,
        kamera: &Gd<Camera3D>,
        dt: f32,
        jahr: f32,
        licht: &crate::licht::Licht,
        ebnen: Option<&crate::boden::Aenderung>,
    ) -> bool {
        let land = &welt.land;
        let mut obst = std::mem::take(&mut self.obst);
        obst.zeige(welt, dt);
        let alle: Vec<_> = land.baeume.iter().chain(obst.baeume()).collect();
        for stoff in [&mut self.nah, &mut self.reisig] {
            stoff.set_shader_parameter("streulicht", &licht.streulicht.to_variant());
            stoff.set_shader_parameter("strahl", &licht.strahl.to_variant());
        }
        let neu = self.stand.len() != alle.len() || self.stand.iter().zip(&alle).any(|(a, b)| a.ort != b.ort || a.form != b.form);
        if neu {
            self.gruppiere(land, &alle);
        }
        let auge = kamera.get_global_position();
        let kahl = !(0.015..0.74).contains(&jahr);
        if self.ferne_kahl != kahl {
            self.ferne_kahl = kahl;
            for (form, m) in &mut self.ferne {
                m.set_mesh(&self.holz[*form][if kahl && *form < 9 { 7 } else { FERNE }]);
            }
        }

        let mut fall = false;
        let mut wuchs = false;
        for g in &mut self.gruppen {
            let wechsel = (g.form * 5 % 9) as f32 / 8.;
            let kahl = laub(g.form) && !(0.004 + wechsel * 0.022..0.736 + wechsel * 0.012).contains(&jahr);
            if laub(g.form) && (5..8).contains(&g.stufe) != kahl {
                g.schatten.set_mesh(&self.holz[g.form][if kahl { 4 } else { 3 }]);
            }
            let d = auge.distance_to(g.mitte);
            let (stufe, anteil) = stufen(d);
            // From the first yellow leaf on the boughs behind the leaves are the real ones.
            let herbst = laub(g.form) && !kahl && jahr > 0.60;
            let stufe = stufe + if kahl { 5 } else if herbst { HERBST } else { 0 };
            let gewechselt = g.stufe != stufe;
            if gewechselt {
                g.satz.set_mesh(&self.holz[g.form][stufe]);
                g.stufe = stufe;
            }
            if g.anteil != anteil || (gewechselt && anteil > 0.) {
                g.knoten.set_instance_shader_parameter("schnitt", &anteil.to_variant());
                if anteil > 0. {
                    let zweite = &self.holz[g.form][stufe + 1];
                    let (netz, knoten) = g.zweite.get_or_insert_with(|| pflanzung(&mut self.grund, zweite, g.mitte, g.nummern.len(), false, 260.));
                    if g.anteil == 0. || gewechselt {
                        netz.set_mesh(zweite);
                        for (j, &i) in g.nummern.iter().enumerate() {
                            netz.set_instance_transform(j as i32, lage(&self.stand[i], land, g.mitte, &self.adern));
                        }
                        knoten.set_visible(true);
                    }
                    knoten.set_instance_shader_parameter("schnitt", &(-anteil).to_variant());
                } else if let Some((_, knoten)) = &mut g.zweite {
                    knoten.set_visible(false);
                }
                g.anteil = anteil;
            }
            for (j, &i) in g.nummern.iter().enumerate() {
                let b = alle[i];
                let a = &mut self.stand[i];
                let alt = a.gefaellt.unwrap_or(-1.);
                let zeit = b.gefaellt.unwrap_or(-1.);
                if zeit >= 2.5 && alt >= 2.5 {
                    continue;
                }
                if ebnen.is_some_and(|e| e.hier(b.ort)) || a.wuchs != b.wuchs || alt != zeit || a.dreh != b.dreh || a.sturz != b.sturz {
                    fall |= a.gefaellt.is_some() != b.gefaellt.is_some();
                    wuchs |= a.wuchs != b.wuchs;
                    *a = b.clone();
                    // Fill the gaps between the rule ticks, staying behind their clock.
                    if alt >= 0. && zeit > alt && zeit - alt < 0.24 {
                        a.gefaellt = Some((alt + dt).clamp((zeit - 0.1).max(0.), zeit));
                    }
                    let t = lage(a, land, g.mitte, &self.adern);
                    g.satz.set_instance_transform(j as i32, t);
                    g.schatten.set_instance_transform(j as i32, t);
                    if let Some((netz, _)) = &mut g.zweite
                        && anteil > 0.
                    {
                        netz.set_instance_transform(j as i32, t);
                    }
                }
            }
        }

        if fall {
            self.stuempfe(land);
        } else if let Some(e) = ebnen {
            for (j, b) in land.baeume.iter().filter(|b| b.gefaellt.is_some()).enumerate() {
                if e.hier(b.ort) {
                    self.stumpf.set_instance_transform(j as i32, Transform3D::new(Basis::from_scale(Vector3::splat(b.wuchs)), ort(land, b.ort)));
                }
            }
        }
        self.obst = obst;
        neu || fall || wuchs
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uebergaenge_sind_stetig() {
        let deckung = |d| {
            let (n, w) = stufen(d);
            n as f32 + w
        };
        for grenze in [21., 25., 57., 62.] {
            assert!((deckung(grenze + 0.01) - deckung(grenze - 0.01)).abs() < 0.003);
        }
        assert_eq!(deckung(23.), 0.5);
        assert_eq!(deckung(59.5), 1.5);
    }
    #[test]
    fn fallrichtung_und_aufschlag() {
        let land = Land::neu(1);
        let mut b = land.baeume[0].clone();
        b.wuchs = 1.;
        b.sturz = std::f32::consts::FRAC_PI_2;
        let mut spitze = |t| {
            b.gefaellt = Some(t);
            lage(&b, &land, ort(&land, b.ort), &[]) * (Vector3::UP * 8.)
        };
        assert!((spitze(0.).y - 8.).abs() < 0.01);
        let auf = spitze(1.92);
        assert!((auf.x - (8. - 0.42) * 1.51_f32.sin()).abs() < 0.01 && auf.z.abs() < 0.01);
        assert!(spitze(2.04).y > auf.y);
        assert!(spitze(2.5).y < 0.);
    }
}
