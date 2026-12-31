//! Every good that lies in or before the houses, and the shapes of tools.
use super::*;
use crate::merk::{Merk, Merken as _};
use regeln::leute::{Fuhre, Tun, Wirkung};
use regeln::welt::Stelle;

/// One draw for each good in a square this wide. Smaller ones held one to four things each and cost more than they hid.
pub(super) const HAUFENFELD: f32 = 48.;
/// All loads of one good are drawn in one go.
pub struct Waren {
    stapel: Vec<(Transform3D, Aabb, Ware, u16)>,
    /// By goods and square of the valley, with the numbers it was last given: what is out of sight is not drawn, and what is far off gets by with fewer corners.
    haufen: HashMap<(usize, i32, i32), (Gd<MultiMeshInstance3D>, Vec<f32>)>,
    wurzel: Gd<Node3D>,
    stand: u64,
    /// What lies in which compartment of each store. It stays there until it is gone.
    faecher: HashMap<u32, Vec<Option<Ware>>>,
    /// How far the sheets are pulled over, 0 to 1.
    planen: Option<f32>,
    zeit: f64,
}
/// The sheets come after the goods.
const PLANE: usize = regeln::WAREN;
/// What only the press has: grapes in baskets, and those in the tub.
const TRAUBEN: usize = PLANE + 1;
const MAISCHE: usize = PLANE + 2;
pub fn warenbild(w: Ware) -> &'static str {
    match w {
        Ware::Stamm => "stamm",
        Ware::Brennholz => "brennholz",
        Ware::Bretter => "brett",
        Ware::Stein => "stein",
        Ware::Korn => "korn",
        Ware::Mehl => "mehl",
        Ware::Brot => "korb_brot",
        Ware::Kohl => "kohl",
        Ware::Fisch => "korb_fisch",
        Ware::Salzfisch => "salzfisch",
        Ware::Bier => "fass",
        Ware::Wolle => "wolle",
        Ware::Eisen => "eisen",
        Ware::Werkzeug => "werkzeug",
        Ware::Waffen => "waffen",
        Ware::Salz => "salz",
        Ware::Tuch => "tuch",
        Ware::Wein => "wein",
        Ware::Kohle => "kohle",
        Ware::Glas => "glaskiste",
        Ware::Hopfen => "hopfen",
    }
}
thread_local!(static GERAETE: Merk<HashMap<String, Gd<Mesh>>> = Default::default());
/// Godot wants everything back before it ends.
pub fn vergiss() {
    GERAETE.take();
}
/// The shapes of tools and goods by name, with a basket for what is missing.
/// More shapes to be carried, made on the spot.
pub fn geraete_dazu(neu: Vec<(&'static str, Gd<ArrayMesh>)>) {
    geraet("korb");
    GERAETE.with_borrow_mut(|g| g.extend(neu.into_iter().map(|(n, m)| (n.to_string(), m.upcast()))));
}
/// All of them or none: whoever breaks off in between begins anew the next time.
pub(super) fn geraete() -> HashMap<String, Gd<Mesh>> {
    let mut g = HashMap::new();
    let stoff = lade::<ShaderMaterial>("res://stoffe/ding.tres");
    let mut heiss = ShaderMaterial::new_gd();
    heiss.set_shader(&load::<Shader>("res://shader/gluheisen.gdshader"));
    for datei in ["geraete", "waren"] {
        if let Some(s) = crate::formen::szene(datei) {
            let mut wache = crate::formen::Wache::default();
            let k = wache.nimm(s.instantiate_as::<Node>());
            landschaft::atem::atme();
            for m in k.find_children_ex("*").type_("MeshInstance3D").owned(false).done().iter_shared() {
                let m = m.cast::<MeshInstance3D>();
                if let Some(mut x) = m.get_mesh() {
                    match x.surface_get_material(0).map(|m| m.get_name().to_string()).as_deref() {
                        Some("Ding") => x.surface_set_material(0, stoff.as_ref()),
                        // The iron from the forge.
                        Some("Glut") => x.surface_set_material(0, &heiss),
                        _ => {}
                    }
                    g.insert(m.get_name().to_string(), x);
                }
            }
        }
    }
    g
}
pub fn geraet(name: &str) -> Option<Gd<Mesh>> {
    if GERAETE.with_borrow(|g| g.is_empty()) {
        let neu = geraete();
        GERAETE.set(neu);
    }
    GERAETE.with_borrow(|g| g.get(name).or_else(|| g.get("korb")).cloned())
}
/// The floor a trestle stands on: that of its hut, which lies level over the slope.
pub fn unterm_bock(welt: &Welt, haeuser: &HashMap<u32, Haus>, ort: regeln::Ort) -> f32 {
    let huette = welt.bauten.iter().find(|b| b.art == Art::Saege && b.drin(ort, 0.)).and_then(|b| haeuser.get(&b.id));
    huette.map_or_else(|| welt.land.y(ort), |h| h.lage.origin.y)
}
/// The trunk among the goods: its middle in the hand, and half its thickness.
pub const STAMMITTE: Vector3 = Vector3::new(-0.015, -0.118, -0.29);
pub const STAMMDICK: f32 = 0.131;
/// What the rules write down of a trunk, for the shader: 1 and the form of the tree.
pub fn holzart(holz: u8) -> f32 {
    if holz == 0 { 0. } else { ((holz - 1) % 8 + 1) as f32 }
}
/// How much thicker than the usual one it is.
pub fn holzdick(holz: u8) -> f32 {
    if holz == 0 { 1. } else { landschaft::holzdicke((holz - 1) % 8, ((holz - 1) / 8) as usize) / STAMMDICK }
}
impl Waren {
    pub(super) fn neu(wurzel: &mut Gd<Node3D>) -> Self {
        Self { stapel: vec![], haufen: HashMap::new(), wurzel: wurzel.clone(), stand: 0, faecher: HashMap::new(), planen: None, zeit: 0. }
    }
    /// It takes a moment until all is covered, one pile after the other.
    pub(super) fn deckt(&mut self, nass: bool, zeit: f64, dt: f32) {
        let ziel = if nass { 1. } else { 0. };
        // Another game, or the hands of the clock were moved: it is done already.
        let sprung = (zeit - std::mem::replace(&mut self.zeit, zeit)).abs() > 60.;
        let p = self.planen.filter(|_| !sprung).map_or(ziel, |p| p + (ziel - p).clamp(-dt / 4., dt / 4.));
        if self.planen.replace(p) != Some(p) {
            self.haufen.iter_mut().filter(|h| h.0.0 == PLANE).for_each(|h| Self::gezogen(&mut h.1.0, p));
        }
    }
    fn gezogen(k: &mut Gd<MultiMeshInstance3D>, p: f32) {
        k.set_visible(p > 0.);
        k.set_instance_shader_parameter("plane", &p.to_variant());
    }
    fn platte(wurzel: &mut Gd<Node3D>, w: usize) -> Gd<MultiMeshInstance3D> {
        let mut mm = MultiMesh::new_gd();
        mm.set_transform_format(TransformFormat::TRANSFORM_3D);
        mm.set_use_colors(true);
        mm.set_use_custom_data(true);
        if let Some(m) = geraet(Ware::ALLE.get(w).map_or_else(|| ["plane", "trauben", "maische"][w - PLANE], |w| warenbild(*w))) {
            mm.set_mesh(&m);
        }
        let mut k = MultiMeshInstance3D::new_alloc();
        k.set_multimesh(&mm);
        sicht(&k, 0., 240.);
        wurzel.add_child(&k);
        k
    }
    pub(super) fn zeige(&mut self, welt: &Welt, haeuser: &HashMap<u32, Haus>, gestapelt: &std::collections::HashSet<u32>) {
        use std::hash::{Hash, Hasher};
        let mut h = std::hash::DefaultHasher::new();
        // A new road or a neighbour's garden may drive the goods inside.
        welt.land.strassen.len().hash(&mut h);
        for b in &welt.bauten {
            (b.id, b.fertig(), b.lager().0).hash(&mut h);
            if b.art == Art::Kelter {
                (b.wein.trauben, b.wein.most, welt.im_jahr() < regeln::kalender::WINTER).hash(&mut h);
            }
            if b.ruhe < 60. && b.fertig() {
                [Ware::Korn, Ware::Eisen, Ware::Fisch, Ware::Mehl, Ware::Stein].map(|w| crate::gewerk::entnommen(welt, b, w)).hash(&mut h);
            }
        }
        // What somebody just picks up is in their hands already.
        let (mut gehoben, mut ausgelagert) = (vec![], vec![]);
        for m in welt.leute.iter().filter(|m| m.haltung == regeln::Haltung::Heben && m.traegt().is_none() && m.fuhre != Fuhre::Karre) {
            match m.plan().front() {
                Some(Tun::Tu(_, _, Wirkung::Nimm(Stelle::Ding(id), _, n))) => gehoben.push((*id, *n)),
                Some(Tun::Tu(_, _, Wirkung::Nimm(Stelle::Bau(id), w, n))) => ausgelagert.push((*id, *w, *n)),
                _ => {}
            }
        }
        gehoben.hash(&mut h);
        ausgelagert.hash(&mut h);
        for d in &welt.dinge {
            (d.id, d.menge).hash(&mut h);
        }
        // Beside the fire of those who were here last night.
        let hort: Vec<_> = welt.banden.iter().filter(|b| b.hort.summe() > 0).flat_map(|b| welt.hortlage(b)).collect();
        let geschultert: Vec<_> = welt.leute.iter().filter(|m| m.haltung == regeln::Haltung::Heben).filter_map(|m| welt.schultert(m)).collect();
        let hort: Vec<_> = hort.into_iter().filter(|x| !geschultert.iter().any(|g| g.0 == x.0 && regeln::abstand(g.1, x.1) < 0.1)).collect();
        for (w, o, n) in &hort {
            (*w as u8, o[0].to_bits(), n).hash(&mut h);
        }
        // What lies ready for a lord grows before the castle.
        let auftrag = welt.herren.auftrag.as_ref().and_then(|a| if let regeln::herren::Ziel::Waren(w, _) = a.ziel { Some((a.ort, w, a.gebracht as usize)) } else { None });
        auftrag.map(|a| a.2).hash(&mut h);
        for s in &welt.staende {
            (s.ware as u8, s.platz[0].to_bits()).hash(&mut h);
        }
        let neu = h.finish();
        if neu == self.stand {
            return;
        }
        self.stand = neu;
        self.stapel.clear();
        let mut orte: Vec<Vec<(Transform3D, bool)>> = vec![vec![]; MAISCHE + 1];
        // Trunks that remember their tree: which one, and what it was.
        let mut hoelzer: Vec<(usize, u8)> = vec![];
        for b in &welt.bauten {
            let ab = orte[Ware::Stamm as usize].len();
            let mut lager = b.lager().clone();
            for (_, w, n) in ausgelagert.iter().filter(|a| a.0 == b.id) {
                lager[*w] = lager[*w].saturating_sub(*n);
            }
            hoelzer.extend(b.hoelzer.iter().take(lager[Ware::Stamm] as usize).enumerate().map(|(i, h)| (ab + i, *h)));
            let boden = haeuser.get(&b.id).filter(|_| !b.art.burgteil()).map(|x| x.lage).unwrap_or_else(|| lage(b.ort, welt.land.y(b.ort), b.dreh));
            if b.art == Art::Kelter && b.fertig() {
                // What ripens lies behind, what is ready before it, all of it on one stack.
                let ab = orte[Ware::Wein as usize].len();
                let faesser = (b.wein.most + lager[Ware::Wein]) as usize;
                let mitte = geraet("wein").map_or(Vector3::ZERO, |m| m.get_aabb().center());
                for (i, o) in zimmerei::wein::faesser().take(faesser).enumerate() {
                    // On their sides across the beams, thicker than those one can carry.
                    let k = Basis::from_axis_angle(Vector3::UP, std::f32::consts::FRAC_PI_2 + 0.05 * los(i)) * Basis::from_scale(Vector3::new(1.36, 1.24, 1.62));
                    let o = Vector3::new(o[0] + 0.05 * los(i + 5), o[1] + 0.222, o[2]);
                    orte[Ware::Wein as usize].push((boden * Transform3D::new(k, o - k * mitte), false));
                }
                self.merke(Ware::Wein, &orte[Ware::Wein as usize][ab..], faesser as u16);
                for (i, o) in zimmerei::wein::koerbe().take(b.wein.trauben as usize).enumerate() {
                    orte[TRAUBEN].push((boden * Transform3D::new(Basis::from_axis_angle(Vector3::UP, i as f32 * 2.4), Vector3::from_array(o)), false));
                }
                if b.wein.trauben > 0 || b.wein.most > 0 && (regeln::wein::LESE..regeln::kalender::WINTER).contains(&welt.im_jahr()) {
                    orte[MAISCHE].push((boden * Transform3D::new(Basis::IDENTITY, Vector3::from_array(zimmerei::wein::BOTTICH.0)), false));
                }
                continue;
            }
            if let Some(h) = haeuser.get(&b.id).filter(|_| b.art == Art::Lager && b.fertig()) {
                let regale: Vec<_> = h.plan.bau.plaetze.iter().map(|p| (p.ort, p.blick)).collect();
                for (w, t) in eingeraeumt(self.faecher.entry(b.id).or_default(), &regale, lager.paare()) {
                    orte[w as usize].push((boden * t, false));
                }
                continue;
            }
            let mut stelle = 0;
            let offen = matches!(b.art, Art::Burg | Art::Weg | Art::Weide | Art::Acker | Art::Weinberg | Art::Hopfengarten | Art::Marktplatz) || !b.fertig();
            for (w, n) in lager.paare() {
                if w == Ware::Brennholz && gestapelt.contains(&b.id) && b.fertig() {
                    continue;
                }
                // What is being worked on lies in the tongs or on the table already.
                let mut rest = n.saturating_sub(crate::gewerk::entnommen(welt, b, w)) as usize;
                let mut plaetze: Vec<([f32; 3], f32)> = haeuser
                    .get(&b.id)
                    .filter(|_| b.fertig())
                    .map(|x| {
                        x.plan
                            .bau
                            .plaetze
                            .iter()
                            .filter(|p| passt(p.name, w) || b.art == Art::Schmiede && w == Ware::Waffen && p.name == "werkzeug")
                            .map(|p| (p.ort, p.blick))
                            .collect()
                    })
                    .unwrap_or_default();
                let mut frei = plaetze.is_empty();
                let boden = match welt.stapel(b, w) {
                    Some((o, dreh)) => {
                        frei = true;
                        plaetze = vec![([0.; 3], 0.)];
                        lage(o, welt.land.y(o), dreh)
                    }
                    // Where nothing may stand before the door it has gone inside.
                    None if b.art == Art::Wohnhaus && b.fertig() => continue,
                    None => boden,
                };
                if plaetze.is_empty() && b.art == Art::Keller && b.fertig() {
                    // It has gone down the stairs, that is what a cellar is for.
                    continue;
                }
                if plaetze.is_empty() {
                    // No shelf of its own: a tidy row beside the door.
                    let m = b.art.plan().mass;
                    let je = if b.reihe() < 0. || b.art == Art::Wohnhaus { 3 } else { 4 };
                    let x = (m[0] / 2. - 0.8 - (stelle % je) as f32 * 1.25) * b.reihe();
                    let mut p = [x, 0., m[1] / 2. + 0.75 + (stelle / je) as f32 * 0.9];
                    if b.eckturm() {
                        // Round the turret, not through it.
                        p[2] += 1.;
                    }
                    if b.wehr.is_some() {
                        // On the side of the village.
                        p = [x, 0., -m[1] / 2. - 1.5 - (stelle / 4) as f32 * 0.9];
                    }
                    if b.kirche.is_some() {
                        // The second row lies nearer to the crane, not further out in the grass.
                        p[2] = m[1] / 2. + 0.75 - (stelle / je) as f32 * 1.1;
                    }
                    if b.art == Art::Burg {
                        // Inside the wall, where the yard keeps room for it. The rest has gone down into the vault.
                        let Some(frei) = haeuser.get(&b.id).and_then(|x| x.plan.bau.plaetze.iter().filter(|p| p.name == "frei").nth(stelle)) else { continue };
                        p = frei.ort;
                    }
                    if w == Ware::Stamm && b.wehr.is_none() && b.art != Art::Burg {
                        // Longer than its place: past the corner is room, over the boards is none.
                        p[0] += 0.6 * b.reihe();
                    }
                    if let Some([x, z]) = b.baustapel(w) {
                        p = [x, 0., z];
                    }
                    plaetze.push((p, 0.));
                    stelle += 1;
                }
                // On the square sheaves and heads of cabbage are for autumn, later the same comes in sacks and barrels.
                let w = match w {
                    Ware::Korn if b.art == Art::Marktplatz && welt.jahreszeit() != 2 => Ware::Mehl,
                    Ware::Kohl if b.art == Art::Marktplatz && welt.jahreszeit() != 2 => Ware::Bier,
                    _ => w,
                };
                let je = haufenhoehe(w);
                // Sheaves in the field dry where they stand.
                let bedeckt = frei && planen::empfindlich(w) && b.art != Art::Acker;
                let kasten = geraet(warenbild(w)).filter(|_| bedeckt).map(|m| m.get_aabb());
                for (ort, blick) in plaetze.into_iter().take(8) {
                    if rest == 0 {
                        break;
                    }
                    let ab = orte[w as usize].len();
                    for i in 0..rest.min(je) {
                        let q = in_reihe(w, i);
                        let dreh = Basis::from_axis_angle(Vector3::UP, blick);
                        let t = Transform3D::new(dreh * q.basis, Vector3::new(ort[0], ort[1], ort[2]) + dreh * q.origin);
                        let mut t = boden * t;
                        // What lies outside lies on the ground, whatever the house stands on.
                        let m = b.art.plan().mass;
                        let innen = ort[0].abs() < m[0] / 2. - 0.05 && ort[2].abs() < m[1] / 2. - 0.05;
                        let y = welt.land.y([t.origin.x, t.origin.z]) + ort[1] + q.origin.y;
                        if !innen && ort[1] < 0.5 {
                            t.origin.y = y;
                            if matches!(w, Ware::Stamm | Ware::Bretter | Ware::Brennholz) {
                                // Long timber lies along the slope, or its lower end would be in the grass and the upper one in the air.
                                let fuss = boden * Vector3::new(ort[0], 0., ort[2]);
                                let laengs = boden.basis * dreh * Vector3::RIGHT;
                                let auf = |r: f32| welt.land.y([fuss.x + r * laengs.x, fuss.z + r * laengs.z]);
                                let (a, b) = (auf(-1.1), auf(1.1));
                                let neigt = Basis::from_axis_angle(Vector3::BACK, ((b - a) / 2.2).atan());
                                let hoch = auf(0.).max((a + b) / 2.) + ort[1];
                                t = Transform3D::new(boden.basis * dreh * neigt, Vector3::new(fuss.x, hoch, fuss.z)) * q;
                            }
                        } else if !b.fertig() || stelle > 0 {
                            t.origin.y = t.origin.y.max(y);
                        }
                        orte[w as usize].push((t, (offen || !innen) && !bedeckt));
                    }
                    self.merke(w, &orte[w as usize][ab..], rest.min(je) as u16);
                    if let Some(k) = kasten {
                        let haufen: Vec<_> = orte[w as usize][ab..].iter().map(|o| (o.0, k)).collect();
                        let blick = boden.basis * Basis::from_axis_angle(Vector3::UP, blick);
                        orte[PLANE].extend(planen::ueber(&haufen, blick, |x, z| welt.land.y([x, z])).map(|t| (t, true)));
                    }
                    rest = rest.saturating_sub(je);
                }
            }
        }
        for d in &welt.dinge {
            let weg: u16 = gehoben.iter().filter(|g| g.0 == d.id).map(|g| g.1).sum();
            // Under the roof of a workshop it stands on the floor of the house, and dry.
            let dach = welt
                .bauten
                .iter()
                .filter(|b| b.fertig() && matches!(b.art, Art::Salzerei | Art::Braukeller | Art::Schmiede) && b.drin(d.ort, -0.1))
                .find_map(|b| haeuser.get(&b.id));
            let ab = orte[d.ware as usize].len();
            for i in 0..(d.menge.saturating_sub(weg) as usize).min(6) {
                let boden = lage(d.ort, dach.map_or_else(|| welt.boden_hoehe(d.ort), |h| h.lage.origin.y), d.dreh);
                if d.hoch > 0. {
                    let boden = lage(d.ort, unterm_bock(welt, haeuser, d.ort), d.dreh);
                    // Boards on the trestle, as long as they go on the shoulder: one upon the other between the pegs, as they lay in the trunk.
                    let b = Basis::from_axis_angle(Vector3::UP, [0.012, -0.02, 0.016][i % 3] - std::f32::consts::FRAC_PI_2) * Basis::from_scale(Vector3::new(1.5, 0.52, 1.));
                    let mitte = Vector3::new([0.004, -0.012, 0.01][i % 3], d.hoch + 0.05 + 0.104 * i as f32, 0.);
                    orte[d.ware as usize].push((boden * Transform3D::new(b, mitte - b * Vector3::new(0.18, 0., 0.)), false));
                    continue;
                }
                if d.ware == Ware::Fisch && d.menge == 1 {
                    // Where the hands set it down, not beside it.
                    orte[d.ware as usize].push((boden * Transform3D::new(Basis::from_axis_angle(Vector3::UP, std::f32::consts::PI), Vector3::new(0.18, 0.115, 0.)), true));
                    continue;
                }
                if d.ware == Ware::Korn && d.menge == 1 {
                    // A sheaf stands where it was tied.
                    orte[d.ware as usize].push((boden * Transform3D::new(Basis::from_axis_angle(Vector3::UP, std::f32::consts::PI), Vector3::UP * 0.02), true));
                    continue;
                }
                if d.holz > 0 {
                    // It lies where the tree lay, on the slope of the ground.
                    let (s, c) = d.dreh.sin_cos();
                    let y = |r: f32| welt.land.y([d.ort[0] + r * s, d.ort[1] + r * c]);
                    let dick = holzdick(d.holz);
                    let neigt = Basis::from_axis_angle(Vector3::RIGHT, -((y(1.1) - y(-1.1)) / 2.2).atan());
                    let t = Transform3D::new(neigt, Vector3::UP * STAMMDICK * dick)
                        * Transform3D::new(Basis::from_scale(Vector3::new(dick, dick, 1.)), Vector3::ZERO)
                        * Transform3D::new(Basis::IDENTITY, -STAMMITTE);
                    hoelzer.push((orte[d.ware as usize].len(), d.holz));
                    orte[d.ware as usize].push((boden * t, true));
                    continue;
                }
                orte[d.ware as usize].push((boden * in_reihe(d.ware, i), dach.is_none()));
            }
            self.merke(d.ware, &orte[d.ware as usize][ab..], d.menge.saturating_sub(weg));
        }
        for (w, o, n) in hort {
            let ab = orte[w as usize].len();
            for i in 0..(n as usize).min(6) {
                orte[w as usize].push((lage(o, welt.land.y(o), o[0] * 3.) * in_reihe(w, i), true));
            }
            self.merke(w, &orte[w as usize][ab..], n);
        }
        if let Some((ort, w, n)) = auftrag {
            let dreh = welt.bauten[0].dreh;
            for k in 0..n.div_ceil(6) {
                let x = (k as f32 % 3. - 1.) * if w == Ware::Stamm { 2.7 } else { 1.5 };
                let o = [ort[0] + x * dreh.cos() - (k / 3) as f32 * 1.4 * dreh.sin(), ort[1] - x * dreh.sin() - (k / 3) as f32 * 1.4 * dreh.cos()];
                let ab = orte[w as usize].len();
                for i in 0..(n - 6 * k).min(6) {
                    orte[w as usize].push((lage(o, welt.land.y(o), dreh) * in_reihe(w, i), true));
                }
                self.merke(w, &orte[w as usize][ab..], (n - 6 * k).min(6) as u16);
            }
        }
        let mut felder: HashMap<(usize, i32, i32), Vec<(usize, Transform3D, bool)>> = HashMap::new();
        for (w, o) in orte.iter().enumerate() {
            for (i, (t, offen)) in o.iter().enumerate() {
                let [x, z] = [t.origin.x, t.origin.z].map(|v| (v / HAUFENFELD).floor() as i32);
                felder.entry((w, x, z)).or_default().push((i, *t, *offen));
            }
        }
        self.haufen.retain(|k, n| {
            let da = felder.contains_key(k);
            if !da {
                n.0.queue_free();
            }
            da
        });
        for (k, o) in &felder {
            let w = k.0;
            let mut zahlen = Vec::with_capacity(o.len() * 20);
            for (i, t, offen) in o {
                // No two alike: a little lighter, darker, warmer, by where they lie.
                let los = |k: f32| ((t.origin.x * 12.9898 + t.origin.z * 78.233 + t.origin.y * 37.7 + k).sin() * 43758.547).rem_euclid(1.);
                let (hell, warm) = (0.86 + 0.2 * los(0.), 0.05 * los(1.7) - 0.025);
                let baum = if w == Ware::Stamm as usize { hoelzer.iter().find(|h| h.0 == *i).map_or(0, |h| h.1) } else { 0 };
                let [a, b, c] = t.basis.rows;
                zahlen.extend([a.x, a.y, a.z, t.origin.x, b.x, b.y, b.z, t.origin.y, c.x, c.y, c.z, t.origin.z]);
                zahlen.extend([hell * (1. + warm), hell, hell * (1. - warm), 1.]);
                // Rain and snow only where the sky is free.
                zahlen.extend([f32::from(*offen), f32::from(!*offen), holzart(baum), f32::from(w == PLANE)]);
            }
            let (knoten, alt) = self.haufen.entry(*k).or_insert_with(|| {
                let mut k = Self::platte(&mut self.wurzel, w);
                if w == PLANE {
                    Self::gezogen(&mut k, self.planen.unwrap_or(0.));
                }
                (k, vec![])
            });
            if *alt == zahlen {
                continue;
            }
            let Some(mut mm) = knoten.get_multimesh() else { continue };
            if alt.len() != zahlen.len() {
                mm.set_instance_count(o.len() as i32);
            }
            mm.set_buffer(&PackedFloat32Array::from(&zahlen[..]));
            *alt = zahlen;
        }
    }
}
/// The shelves of a store, five bays on either side with three boards, each with room along its outer and its inner edge.
/// Everything has its bay; the outer edge fills first, where one sees it. Trunks lie in the aisle.
pub(super) fn eingeraeumt(faecher: &mut Vec<Option<Ware>>, regale: &[([f32; 3], f32)], waren: impl Iterator<Item = (Ware, u16)>) -> Vec<(Ware, Transform3D)> {
    let (waren, mut aus): (Vec<_>, Vec<_>) = (waren.collect(), vec![]);
    faecher.resize(regale.len() * 2, None);
    for f in faecher.iter_mut() {
        f.take_if(|w| !waren.iter().any(|x| x.0 == *w && x.1 > 0));
    }
    let wert = |w: Ware, k: usize| {
        let (feld, brett, seite, innen) = (k / 6 % 5, k / 2 % 3, k / 30, k % 2);
        let heim = match w {
            Ware::Brennholz => 1,
            Ware::Bretter => 2,
            Ware::Fisch | Ware::Mehl | Ware::Brot => 3,
            Ware::Kohl | Ware::Salzfisch => 4,
            _ => 0,
        };
        innen * 16 + feld.abs_diff(heim) * 8 + [2, 0, 4][brett] + (seite + w as usize) % 2
    };
    for (w, n) in waren.into_iter().filter(|w| w.1 > 0) {
        if w == Ware::Stamm {
            // Heaps of four, three, two and one, lengthwise one behind the other.
            for i in 0..(n as usize).min(30) {
                let (h, j) = (i / 10, i % 10);
                let (r, k) = [(0, 0), (0, 1), (0, 2), (0, 3), (1, 0), (1, 1), (1, 2), (2, 0), (2, 1), (3, 0)][j];
                let o = Vector3::new((k as f32 - 1.5 + 0.5 * r as f32) * 0.29, 0.33 + 0.25 * r as f32, 1.6 - 2.5 * h as f32 + 0.1 * los(i));
                aus.push((w, Transform3D::new(Basis::IDENTITY, o)));
            }
            continue;
        }
        let je = fachhoehe(w);
        let mut meine: Vec<usize> = (0..faecher.len()).filter(|&k| faecher[k] == Some(w)).collect();
        let soll = (n as usize).div_ceil(je);
        while meine.len() < soll {
            let Some(k) = (0..faecher.len()).filter(|&k| faecher[k].is_none()).min_by_key(|&k| wert(w, k)) else { break };
            faecher[k] = Some(w);
            meine.push(k);
        }
        meine.sort_by_key(|&k| wert(w, k));
        for k in meine.drain(soll.min(meine.len())..) {
            faecher[k] = None;
        }
        for (i, &k) in (0..n as usize).zip(meine.iter().flat_map(|k| std::iter::repeat_n(k, je))) {
            let (ort, blick) = regale[k / 2];
            let dreh = Basis::from_axis_angle(Vector3::UP, blick);
            let q = im_fach(w, i % je, i);
            let rand = Vector3::new(0., 0., if k % 2 == 0 { 0.4 } else { -0.38 });
            aus.push((w, Transform3D::new(dreh * q.basis, Vector3::new(ort[0], ort[1], ort[2]) + dreh * (q.origin + rand))));
        }
    }
    aus
}
/// Something small and always the same for the i-th thing, from -0.5 to 0.5.
pub(super) fn los(i: usize) -> f32 {
    (i * 37 % 11) as f32 / 11. - 0.5
}
pub(super) fn fachhoehe(w: Ware) -> usize {
    match w {
        Ware::Stein => 6,
        Ware::Brot | Ware::Kohl | Ware::Fisch | Ware::Werkzeug | Ware::Kohle | Ware::Wolle | Ware::Eisen | Ware::Tuch | Ware::Glas | Ware::Hopfen => 3,
        _ => 4,
    }
}
/// The i-th thing on a piece of shelf 1.5 m long and half as deep.
pub(super) fn im_fach(w: Ware, i: usize, nr: usize) -> Transform3D {
    let (x, y, z) = match w {
        // Shapes made for the hand: their middle is not where they are held.
        Ware::Brennholz => ([-0.53, 0.18][i % 2], [0.12, 0.35][i / 2], 0.05),
        Ware::Bretter => (-0.18, [0.1, 0.1, 0.3, 0.3][i], [0.13, -0.09, 0.11, -0.1][i]),
        Ware::Stein => ([-0.48, 0., 0.48][i % 3], (i / 3) as f32 * 0.24, 0.),
        _ => {
            let je = fachhoehe(w) as f32;
            ((i as f32 - (je - 1.) / 2.) * 1.45 / je, 0., 0.05 * los(nr + 3))
        }
    };
    let schief = match w {
        Ware::Brennholz | Ware::Bretter | Ware::Stein => 0.06 * los(nr),
        _ => nr as f32 * 2.4,
    };
    let dreh = Basis::from_axis_angle(Vector3::UP, schief);
    let griff = if w == Ware::Fisch { dreh * Vector3::new(0.18, -0.115, 0.) } else { Vector3::ZERO };
    Transform3D::new(dreh, Vector3::new(x, y, z) - griff)
}
pub(super) fn passt(platz: &str, w: Ware) -> bool {
    match w {
        Ware::Bretter => platz == "bretter" || platz == "brett",
        Ware::Brennholz => matches!(platz, "brennholz" | "holz" | "stapel"),
        Ware::Fisch => matches!(platz, "fisch" | "korb"),
        _ => platz == w.name().to_lowercase(),
    }
}
pub fn haufenhoehe(w: Ware) -> usize {
    match w {
        Ware::Stamm => 6,
        Ware::Brennholz | Ware::Bretter => 6,
        // Four, two across them, one on top: as many as a quarry keeps.
        Ware::Stein => 7,
        _ => 4,
    }
}
/// How much higher the next layer lies. Heaps and sacks give way, barrels and stones do not.
fn lagenhoehe(w: Ware) -> f32 {
    match w {
        Ware::Stein | Ware::Kohle => 0.245,
        Ware::Brennholz => 0.235,
        Ware::Stamm => 0.23,
        Ware::Bretter | Ware::Werkzeug | Ware::Fisch => 0.205,
        Ware::Waffen => 0.11,
        Ware::Brot | Ware::Tuch => 0.28,
        Ware::Korn | Ware::Kohl | Ware::Eisen => 0.3,
        Ware::Bier => 0.452,
        _ => 0.345,
    }
}
/// The bed of a cart inside its boards: width, length, and how high it is piled at most.
pub type Bett = [f32; 3];
/// The end boards, over the floor of the bed. What is too long for the bed lies on them.
const STIRN: f32 = 0.64;
/// The load of a cart, from the middle of its floor: side by side as many as go between the boards, the long side in the way it drives, then the next layer.
/// `kasten` is the box around the shape. What no longer finds room is not to be seen.
pub fn auf_dem_wagen(w: Ware, kasten: Aabb, bett: Bett, n: usize) -> Vec<Transform3D> {
    use std::f32::consts::{FRAC_PI_2, PI};
    let [breit, tief, hoch] = bett;
    let mitte = kasten.position + kasten.size / 2.;
    // Sheaves are laid down, all else stands as it stands on the ground.
    let (liegt, mut mass) = if w == Ware::Korn {
        (Basis::from_axis_angle(Vector3::RIGHT, FRAC_PI_2), kasten.size * Vector3::new(1., 0., 0.) + Vector3::new(0., kasten.size.z, kasten.size.y))
    } else {
        (Basis::IDENTITY, kasten.size)
    };
    let quer = mass.x > mass.z;
    if quer {
        mass = Vector3::new(mass.z, mass.y, mass.x);
    }
    let lang = mass.z > tief + 0.05;
    let passt = |platz: f32, m: f32| (((platz + 0.05) / m) as usize).max(1);
    let spalten = passt(if lang { breit + 0.1 } else { breit }, mass.x);
    let rand = (breit - mass.x) / 2.;
    // Two baskets do not fit side by side, but one behind the other they stand to the left and to the right.
    let schraeg = spalten == 1 && matches!(w, Ware::Brot | Ware::Kohl | Ware::Kohle);
    let reihen = if lang { 1 } else { passt(tief, mass.z) };
    let schritt = |platz: f32, m: f32, zahl: usize| (platz / zahl as f32).min(m * 1.1).max(m * 0.94);
    let (dx, dz) = (schritt(breit, mass.x, spalten), schritt(tief, mass.z, reihen));
    let mut aus = vec![];
    for lage in 0.. {
        let y = lage as f32 * lagenhoehe(w);
        // Trunks lie in the hollows of those below.
        let breite = if w == Ware::Stamm { spalten.saturating_sub(lage) } else { spalten };
        if aus.len() >= n || breite == 0 || lage > 0 && y + mass.y > hoch {
            break;
        }
        let mut plaetze: Vec<_> = (0..breite * reihen)
            .map(|i| {
                let (s, r) = ((i % breite) as f32 - (breite - 1) as f32 / 2., (i / breite) as f32 - (reihen - 1) as f32 / 2.);
                let x = if schraeg { rand * if (i + lage) % 2 == 0 { 1. } else { -1. } } else { s * dx };
                (x, r * dz)
            })
            .collect();
        // From the middle outwards, so that a few of them do not weigh down one end.
        plaetze.sort_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)));
        for (x, z) in plaetze.into_iter().take(n - aus.len()) {
            let i = aus.len();
            let blick = 0.05 * los(i) + if i % 2 == 0 { PI } else { 0. } + if quer { FRAC_PI_2 } else { 0. };
            let dreh = Basis::from_axis_angle(Vector3::UP, blick) * liegt;
            let boden = y + mass.y / 2. + if lang { STIRN } else { 0. };
            aus.push(Transform3D::new(dreh, Vector3::new(x, boden, z) - dreh * mitte));
        }
    }
    aus
}
/// Where the i-th load of a pile lies: trunks as a pyramid, the rest in layers.
pub fn in_reihe(w: Ware, i: usize) -> Transform3D {
    let schief = match w {
        // Round things stand as they were put down.
        Ware::Korn | Ware::Mehl | Ware::Brot | Ware::Kohl | Ware::Kohle | Ware::Salz | Ware::Salzfisch | Ware::Bier | Ware::Fisch | Ware::Hopfen => {
            i as f32 * 2.4 + w as i32 as f32
        }
        Ware::Stamm | Ware::Bretter | Ware::Brennholz => ((i * 37 % 11) as f32 / 11. - 0.5) * 0.12,
        Ware::Stein if matches!(i % 7, 4 | 5) => std::f32::consts::FRAC_PI_2 + 0.08 * los(i),
        _ => ((i * 37 % 11) as f32 / 11. - 0.5) * 0.16 + (i % 2) as f32 * std::f32::consts::PI,
    };
    let (x, y, z) = match w {
        Ware::Stamm => {
            let (r, k) = if i < 3 {
                (0, i)
            } else if i < 5 {
                (1, i - 3)
            } else {
                (2, 0)
            };
            // Modelled for the shoulder: along z and held behind its middle. In a pile it lies across, like the boards.
            (-0.29, 0.26 + 0.23 * r as f32, (k as f32 - 1. + 0.5 * r as f32) * 0.28)
        }
        Ware::Bretter => ([-0.2, 0.2][i % 2], 0.06 + 0.13 * (i / 2) as f32, 0.),
        Ware::Brennholz => ([-0.27, 0.27][i % 2], 0.14 + 0.25 * (i / 2) as f32, 0.),
        // Four, two across them, one on top.
        Ware::Stein => ([-0.24, 0.24, -0.24, 0.24, -0.17, 0.17, 0.][i % 7], [0.02, 0.02, 0.02, 0.02, 0.255, 0.255, 0.49][i % 7], [0., 0., 0.36, 0.36, 0.18, 0.18, 0.18][i % 7]),
        // Nothing stands on the ears: the fifth and sixth sheaf close the ring.
        Ware::Korn if i > 3 => (0., 0.02, [-0.33, 0.78][i % 2]),
        // The next two lie across the gap of the four below.
        _ if i > 3 => ([-0.24, 0.24][i % 2], 0.02 + lagenhoehe(w) * (i / 4) as f32, 0.225),
        _ => ([-0.24, 0.24][i % 2], 0.02, [0., 0.45][i / 2]),
    };
    let dreh = Basis::from_axis_angle(Vector3::UP, if w == Ware::Stamm { schief - std::f32::consts::FRAC_PI_2 } else { schief });
    // The fish basket hangs by its handle, not by its middle.
    let griff = if w == Ware::Fisch { dreh * Vector3::new(0.18, -0.115, 0.) } else { Vector3::ZERO };
    Transform3D::new(dreh, Vector3::new(x, y, z) - griff)
}

#[cfg(test)]
mod proben {
    use super::*;
    fn mitten(t: &[Transform3D], k: Aabb) -> Vec<Vector3> {
        t.iter().map(|t| *t * (k.position + k.size / 2.)).collect()
    }
    /// Nothing on a cart goes through its boards, and no two things are in the same place.
    #[test]
    fn die_ladung_liegt_im_wagen() {
        // The boxes around the shapes as `bewegung/waren.py` prints them.
        let formen = [
            (Ware::Stein, [0.464, 0.24, 0.324]),
            (Ware::Korn, [0.366, 0.478, 0.384]),
            (Ware::Mehl, [0.354, 0.443, 0.337]),
            (Ware::Brot, [0.481, 0.392, 0.46]),
            (Ware::Bier, [0.332, 0.452, 0.367]),
            (Ware::Wein, [0.343, 0.358, 0.482]),
            (Ware::Werkzeug, [0.434, 0.38, 0.416]),
            (Ware::Waffen, [0.53, 0.135, 0.29]),
            (Ware::Brennholz, [0.632, 0.236, 0.198]),
            (Ware::Bretter, [1.346, 0.201, 0.209]),
            (Ware::Stamm, [0.282, 0.278, 2.409]),
        ];
        for (w, m) in formen {
            let k = Aabb::new(Vector3::new(-0.1, -0.05, -0.2), Vector3::from_array(m));
            for (bett, ochse) in [([0.74, 1.02, 1.05], false), ([1.3, 2.08, 1.25], true)] {
                let bau = matches!(w, Ware::Stein | Ware::Stamm | Ware::Bretter);
                let n = if bau {
                    regeln::leute::baufuhrlast(w, ochse) as usize
                } else if ochse {
                    8
                } else {
                    w.last() as usize * 4
                };
                let t = auf_dem_wagen(w, k, bett, n);
                assert!(t.len() >= if bau { n } else { n.min(4) }, "{w:?}: {} von {n}", t.len());
                let mitte = mitten(&t, k);
                for (i, a) in mitte.iter().enumerate() {
                    let b = t[i].basis * k.size;
                    let hinaus = (a.x.abs() + b.x.abs() / 2. - bett[0] / 2.).max(if a.y > STIRN { 0. } else { a.z.abs() + b.z.abs() / 2. - bett[1] / 2. });
                    assert!(hinaus < 0.09, "{w:?} ragt {hinaus} durch die Wand");
                    assert!(mitte[..i].iter().all(|b| a.distance_to(*b) > 0.09), "{w:?} liegt doppelt");
                }
            }
        }
    }
    #[test]
    fn im_haufen_liegt_nichts_doppelt() {
        for w in Ware::ALLE {
            let m = mitten(&(0..6).map(|i| in_reihe(w, i)).collect::<Vec<_>>(), Aabb::new(Vector3::ZERO, Vector3::ZERO));
            for i in 1..6 {
                assert!(m[..i].iter().all(|b| m[i].distance_to(*b) > 0.09), "{w:?} {i}");
            }
        }
    }
}

impl Waren {
    fn merke(&mut self, w: Ware, orte: &[(Transform3D, bool)], n: u16) {
        if orte.is_empty() {
            return;
        }
        let Some(mesh) = geraet(warenbild(w)) else { return };
        let k = mesh.get_aabb();
        for &(t, _) in orte {
            self.stapel.push((t, k, w, n));
        }
    }
    pub fn benenne(&self, r: &mut crate::benennen::Strahl) {
        for &(t, k, w, n) in &self.stapel {
            if r.nah(t.origin, 4.) {
                r.kasten(t, k, || crate::benennen::ware(w, n))
            }
        }
    }
}

impl Haeuser {
    pub(crate) fn warenstand(&self) -> u64 {
        self.waren.stand
    }
    /// The actual baskets, barrels and other loads, including loose goods and those outside the door.
    pub(crate) fn waren_am_boden(&self) -> impl Iterator<Item = (Transform3D, Aabb)> + '_ {
        self.waren.stapel.iter().map(|&(t, k, ..)| (t, k))
    }

    #[cfg(werkzeug)]
    pub(crate) fn warenprobe(&mut self, welt: &Welt) {
        self.waren.zeige(welt, &self.alle, &self.gestapelt);
    }
}
