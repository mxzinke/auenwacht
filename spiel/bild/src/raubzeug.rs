//! What makes a band visible: the torch that lights its way, the red cloth round every neck, and the arms that lie
//! about when it is over.
use crate::formen::{dazwischen, drehung, richtung, sicht};
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::*;
use godot::prelude::*;
use regeln::leute::{Rolle, Tun};
use regeln::{Haltung, Mensch, Welt, abstand};
use std::collections::HashMap;

/// From the fist to the middle of the flame.
const LANG: f32 = 0.46;
/// Where on the stick the rags end.
const KOPF: f32 = 0.4;
/// So long a torch burns on beside whoever carried it.
const BRENNT_NACH: f32 = 55.;
/// How long arms lie about, and the last seconds of that in which they go.
const LIEGT: f32 = 240.;
const MEISTE: usize = 24;

pub fn traegt_waffe(m: &Mensch) -> &'static str {
    ["keule", "axt", "spiess"][m.id as usize % 3]
}
/// Both hands are taken, or there is no hand left for a torch.
fn beschaeftigt(m: &Mensch) -> bool {
    m.traegt().is_some()
        || matches!(m.haltung, Haltung::Sitzen | Haltung::Liegen)
        || m.drin.is_some()
        || m.hoch > 0.
        || matches!(m.haltung, Haltung::Ramme | Haltung::Steigen | Haltung::Heben | Haltung::Ablegen)
        || matches!(m.plan().front(), Some(Tun::Steig(..)))
        || regeln::rammzug::an_der_ramme(m)
}

/// About to climb or to push: no use giving him the light.
fn gleich_beschaeftigt(m: &Mensch) -> bool {
    m.plan().iter().take(6).any(|t| matches!(t, Tun::Steig(..) | Tun::Tu(Haltung::Ramme | Haltung::Steigen | Haltung::Heben, ..)))
}

/// Who carries the light of each band. It changes hands only when it must.
#[derive(Default)]
pub struct Fackeln {
    traeger: HashMap<u32, (u32, f32)>,
    /// Whoever takes a torch to the great fire of midsummer.
    fest: Option<u32>,
    vorrat: Option<crate::feuer::Vorrat>,
}
impl Fackeln {
    pub fn waehle(&mut self, welt: &Welt, dunkel: bool, dt: f32) {
        self.fest = welt.feiert().filter(|f| f.feuer.is_none()).and_then(|_| welt.leute.iter().find(|m| regeln::johanni::traegt_feuer(m))).map(|m| m.id);
        self.traeger.retain(|b, _| dunkel && welt.banden.iter().any(|x| x.id == *b));
        for b in welt.banden.iter().filter(|b| dunkel && !b.dieb && b.lager.is_none() && !b.rast) {
            let da = |m: &&Mensch| m.rolle == Rolle::Raeuber(b.id) && !m.fort && !welt.ist_dieb(m);
            let alt = self.traeger.get(&b.id).copied();
            if let Some((id, leer)) = alt {
                let m = welt.leute.iter().filter(da).find(|m| m.id == id);
                // The fallen one's torch lights the place until it has burnt down.
                let gut = m.is_some_and(|m| m.tot().is_none() && !beschaeftigt(m));
                let leer = if gut { 0. } else { leer + dt };
                self.traeger.insert(b.id, (id, leer));
                if leer < if m.is_some_and(|m| m.tot().is_some()) { 6. } else { 0.2 } {
                    continue;
                }
            }
            // It goes to the next pair of free hands. At first to the second in the row: he sets fire to a roof as well.
            let her = alt.and_then(|(id, _)| welt.wer(id)).map(|m| m.ort);
            let mut reihe: Vec<_> = welt.leute.iter().filter(da).filter(|m| m.tot().is_none()).collect();
            reihe.sort_by_key(|m| m.id);
            if reihe.len() > 1 {
                reihe.swap(0, 1);
            }
            if let Some(o) = her {
                reihe.sort_by(|a, b| abstand(a.ort, o).total_cmp(&abstand(b.ort, o)));
            }
            reihe.sort_by_key(|m| b.rammer.contains(&m.id) || gleich_beschaeftigt(m));
            if let Some(m) = reihe.iter().find(|m| !beschaeftigt(m)) {
                self.traeger.insert(b.id, (m.id, 0.));
            }
        }
    }
    pub fn hat(&self, id: u32) -> Option<u32> {
        // No band has this number.
        (self.fest == Some(id)).then_some(u32::MAX).or_else(|| self.traeger.iter().find(|t| t.1.0 == id).map(|t| *t.0))
    }
    pub fn neu(&mut self, eltern: &mut Gd<Node3D>) -> Fackel {
        Fackel::neu(eltern, self.vorrat.get_or_insert_with(crate::feuer::Vorrat::neu))
    }
}
pub struct Fackel {
    knoten: Gd<Node3D>,
    feuer: crate::feuer::Feuer,
    glut: Gd<MeshInstance3D>,
    /// Which way it points, a moment behind the hand, and how long it has been lying.
    achse: Vector3,
    liegt: f32,
    an: bool,
}
impl Fackel {
    fn neu(eltern: &mut Gd<Node3D>, vorrat: &mut crate::feuer::Vorrat) -> Self {
        let mut knoten = Node3D::new_alloc();
        let mut teil = |unten: f32, oben: f32, lang: f32, mitte: f32, s: Gd<StandardMaterial3D>| {
            let mut c = CylinderMesh::new_gd();
            (c.set_bottom_radius(unten), c.set_top_radius(oben), c.set_height(lang));
            (c.set_radial_segments(9), c.set_rings(1));
            c.set_material(&s);
            let mut m = MeshInstance3D::new_alloc();
            m.set_mesh(&c);
            m.set_position(Vector3::UP * mitte);
            crate::lampen::bescheint(&mut m);
            sicht(&m, 0., 60.);
            knoten.add_child(&m);
            m
        };
        let farbe = |c: Color| {
            let mut s = StandardMaterial3D::new_gd();
            (s.set_albedo(c), s.set_roughness(0.95));
            s
        };
        teil(0.015, 0.021, 0.56, 0.08, farbe(Color::from_rgb(0.24, 0.15, 0.08)));
        // Rags and pitch round the head, glowing through.
        teil(0.03, 0.042, 0.09, 0.335, farbe(Color::from_rgb(0.11, 0.075, 0.05)));
        let mut heiss = farbe(Color::from_rgb(0.05, 0.03, 0.02));
        heiss.set_feature(base_material_3d::Feature::EMISSION, true);
        heiss.set_emission(Color::from_rgb(1., 0.34, 0.07));
        heiss.set_emission_energy_multiplier(2.6);
        let mut glut = teil(0.042, 0.033, 0.075, 0.415, heiss);
        glut.set_cast_shadows_setting(Wurf::OFF);
        let feuer = vorrat.lege(&mut knoten, crate::feuer::Brennt::Fackel, Vector3::UP * KOPF, Vector3::ONE);
        eltern.add_child(&knoten);
        Self { knoten, feuer, glut, achse: Vector3::UP, liegt: 0., an: false }
    }
    /// In the fist of a figure whose frame this is. Upright whatever the arm does, leaning to where he looks, with the flame
    /// blown back when he runs. Gives back where the light is, and how strong.
    pub fn halte(&mut self, m: &Mensch, faust: Vector3, kippt: Basis, boden: impl Fn(Vector3) -> f32, dt: f32) -> Option<(Vector3, f32)> {
        let vor = match m.haltung {
            // At the thatch it is held out low.
            Haltung::Suchen => 1.05,
            // Into the straw at the foot of the great fire.
            Haltung::Zeigen => 3.,
            Haltung::Schlag | Haltung::Abwehr => 0.55,
            Haltung::Rennen => 0.5,
            _ => 0.28,
        };
        let mut ort = faust;
        let mut soll = richtung(Vector3::new(0.16, 1., vor), Vector3::UP);
        if m.tot().is_some() {
            self.liegt += dt;
            // Out of the hand and to the ground beside him.
            let t = (self.liegt / 0.55).min(1.);
            let ziel = Vector3::new(0.95, 0., 0.25);
            let kopf = ziel + Vector3::new(0.73, 0., 0.68) * LANG;
            // Along the slope: on a level of its own the head would be in the hillside.
            let (unten, oben) = (boden(ziel) + 0.05, boden(kopf) + 0.07);
            ort = faust.lerp(ziel, t * t);
            ort.y = faust.y + (unten - faust.y) * t * t;
            soll = richtung(kopf - ziel + Vector3::UP * (oben - unten + 0.7 * (1. - t)), Vector3::UP);
        } else {
            self.liegt = 0.;
        }
        self.achse = richtung(self.achse.lerp(soll, 1. - (-if m.tot().is_some() { 14f32 } else { 7. } * dt).exp()), Vector3::UP);
        let b = Basis::from_quaternion(Quaternion::from_rotation_arc(Vector3::UP, self.achse));
        self.knoten.set_transform(Transform3D::new(b, ort));
        // Fire goes up, whichever way the torch points, and stays behind when he runs. From one that lies it burns higher:
        // along the ground nobody would see it for the grass.
        let t = (self.liegt / 0.55).min(1.);
        let weht = richtung(Vector3::new(0., 1., -(0.17 * m.tempo).min(0.7) * (1. - t)), Vector3::UP);
        let auf = (kippt * b).inverse() * Basis::from_quaternion(Quaternion::from_rotation_arc(Vector3::UP, weht));
        self.feuer.lohe.set_transform(Transform3D::new(auf.scaled(Vector3::ONE * (1. + 0.9 * t)), Vector3::UP * KOPF));
        let kraft = (1. - (self.liegt - BRENNT_NACH + 8.) / 8.).clamp(0., 1.);
        self.brennen(kraft);
        (kraft > 0.).then(|| (ort + self.achse * LANG + Vector3::UP * 0.2 * t, kraft * (1. - 0.4 * t)))
    }
    fn brennen(&mut self, kraft: f32) {
        self.feuer.zeige(kraft, 0.);
        let an = kraft > 0.05;
        if self.an != an {
            self.an = an;
            self.glut.set_visible(an);
        }
    }
    pub fn weg(mut self) {
        self.knoten.queue_free();
    }
}

/// A cloth wound round the neck, knotted at the side, with a corner hanging over back and chest. In the frame of the
/// neck, for a grown man.
pub fn halstuch() -> Option<Gd<ArrayMesh>> {
    const RUND: usize = 26;
    const QUER: usize = 7;
    let mut form = SurfaceTool::new_gd();
    form.begin(mesh::PrimitiveType::TRIANGLES);
    // Down from under the chin, over the shoulders: the corner behind reaches furthest.
    let p = |i: usize, k: usize| {
        let w = (i % RUND) as f32 / RUND as f32 * std::f32::consts::TAU;
        let t = k as f32 / (QUER - 1) as f32;
        let (s, c) = w.sin_cos();
        let hinten = (-c).max(0.).powf(2.2);
        let vorn = c.max(0.).powf(3.);
        let lang = 0.062 + 0.135 * hinten + 0.05 * vorn;
        // Bulging round the neck first, then lying on.
        let wulst = (t * 3.4).min(1.);
        let falte = 0.006 * (w * 9. + t * 5.).sin() + 0.004 * (w * 17.).sin();
        let r = 0.078 + 0.036 * (wulst * std::f32::consts::FRAC_PI_2).sin() + (0.05 + 0.045 * s * s) * t + falte;
        let y = 0.03 * (1. - (2. * t - 0.25).powi(2)).max(0.) - lang * t.powf(1.35);
        Vector3::new(1.06 * r * s, y, r * c * (1. + 0.1 * hinten * t))
    };
    for i in 0..RUND {
        for k in 0..QUER - 1 {
            for (a, b) in [(i, k), (i + 1, k + 1), (i + 1, k), (i, k), (i, k + 1), (i + 1, k + 1)] {
                let w = (a % RUND) as f32 / RUND as f32 * std::f32::consts::TAU;
                let h = 0.8 + 0.2 * (w * 9. + b as f32).sin();
                form.set_color(Color::from_rgb(0.62 * h, 0.05 * h, 0.035 * h));
                form.set_smooth_group(0);
                form.add_vertex(p(a, b));
            }
        }
    }
    form.index();
    form.generate_normals();
    form.commit()
}
pub fn tuchstoff() -> Gd<StandardMaterial3D> {
    let mut s = StandardMaterial3D::new_gd();
    s.set_roughness(0.95);
    s.set_flag(base_material_3d::Flags::ALBEDO_FROM_VERTEX_COLOR, true);
    s.set_flag(base_material_3d::Flags::SRGB_VERTEX_COLOR, true);
    s.set_cull_mode(base_material_3d::CullMode::DISABLED);
    s
}

/// Weapons and shields out of dead hands.
#[derive(Default)]
pub struct Liegendes {
    stuecke: Vec<Stueck>,
    los: u32,
}
struct Stueck {
    ding: Gd<MeshInstance3D>,
    von: Transform3D,
    nach: Transform3D,
    seit: f32,
    schwer: bool,
}
impl Liegendes {
    /// It leaves the hand here and comes to rest on the ground a step aside.
    pub fn faellt(&mut self, welt: &Welt, wurzel: &mut Gd<Node3D>, ding: &Gd<MeshInstance3D>, name: &str, m: &Mensch) {
        let Some(mesh) = ding.get_mesh() else { return };
        if self.stuecke.len() >= MEISTE {
            self.stuecke.remove(0).ding.queue_free();
        }
        self.los = self.los.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let zufall = |k: u32| ((self.los >> k) & 255) as f32 / 255.;
        let von = ding.get_global_transform();
        let schild = name.starts_with("schild") || name == "fassdeckel";
        // By where the body will lie and not by where the hand was: weapon on his right, purse on his left, the shield before his feet.
        let (blick, fuss) = m.bahre.as_ref().map_or((m.blick, m.ort), |b| (b.blick, b.ursprung));
        let (s, c) = blick.sin_cos();
        let (quer, hin) = if schild { (0.75 + 0.2 * zufall(8), -0.45 - 0.2 * zufall(16)) } else { (-0.85 - 0.25 * zufall(8), 0.75 + 0.35 * zufall(16)) };
        let o = [fuss[0] + quer * c - hin * s, fuss[1] - quer * s - hin * c];
        // Every tool stands on its lower end in the hand, it is its middle that comes to lie here.
        let kasten = mesh.get_aabb();
        let (halb, mitte) = if schild { (0.3, 0.) } else { (0.5 * kasten.size.y, kasten.center().y) };
        // The longer the shaft, the closer along the body, or it would lie across his legs.
        let (s, c) = (blick + if zufall(24) < 0.5 { 0. } else { std::f32::consts::PI } + (zufall(12) - 0.5) * (0.6 / halb.max(0.5)).min(1.)).sin_cos();
        // Along the slope, not through it.
        let y = |t: f32| welt.boden_hoehe([o[0] + t * s, o[1] + t * c]);
        let lang = richtung(Vector3::new(2. * halb * s, y(halb) - y(-halb), 2. * halb * c), Vector3::BACK);
        let quer = richtung(Vector3::UP.cross(lang), Vector3::RIGHT);
        // The shaft is the upright of every tool, the face of a shield looks forward.
        let dreh = Basis::from_cols(-quer, lang, lang.cross(quer));
        let nach = Transform3D::new(dreh, Vector3::new(o[0], welt.boden_hoehe(o) + if schild { 0.055 } else { 0.04 }, o[1]) - lang * mitte);
        let mut neu = MeshInstance3D::new_alloc();
        neu.set_mesh(&mesh);
        sicht(&neu, 0., 70.);
        wurzel.add_child(&neu);
        neu.set_global_transform(von);
        // A bow keeps its string.
        ding.get_children().iter_shared().map(|k| k.duplicate_node()).for_each(|k| neu.add_child(&k));
        self.stuecke.push(Stueck { ding: neu, von, nach, seit: 0., schwer: schild });
    }
    /// Gives back what comes down in this picture.
    pub fn zeige(&mut self, dt: f32) -> Vec<Vector3> {
        let mut auf = vec![];
        self.stuecke.retain_mut(|s| {
            let vorher = s.seit;
            s.seit += dt;
            let dauer = if s.schwer { 0.5 } else { 0.62 };
            if vorher < dauer + 0.2 {
                let t = (s.seit / dauer).min(1.);
                let dreh = drehung(&dazwischen(&s.von, &s.nach, (t * 1.05).min(1.)).basis);
                let mut p = s.von.origin.lerp(s.nach.origin, t);
                p.y = s.von.origin.y + (s.nach.origin.y - s.von.origin.y) * t * t;
                // One small bounce, then it lies still.
                p.y += 0.05 * (((s.seit - dauer) / 0.2).clamp(0., 1.) * std::f32::consts::PI).sin();
                s.ding.set_global_transform(Transform3D::new(dreh, p));
                if vorher < dauer && s.seit >= dauer {
                    auf.push(s.nach.origin);
                }
            } else if s.seit > LIEGT - 4. {
                s.ding.set_transparency(((s.seit - LIEGT + 4.) / 4.).clamp(0., 1.));
            }
            let da = s.seit < LIEGT;
            if !da {
                s.ding.queue_free();
            }
            da
        });
        auf
    }
    pub fn leer(&mut self) {
        self.stuecke.drain(..).for_each(|mut s| s.ding.queue_free());
    }
}
/// In one of the tents of his camp, or just going in or out.
pub fn im_zelt(welt: &Welt, m: &Mensch) -> bool {
    matches!(m.rolle, Rolle::Raeuber(id) if welt.banden.iter().any(|b| b.id == id && b.im_zelt(m.ort)))
}
/// On his feet at the edge of his own camp, with an eye on the wood.
pub fn wacht_im_lager(welt: &Welt, m: &Mensch) -> bool {
    let Rolle::Raeuber(id) = m.rolle else { return false };
    welt.banden.iter().any(|b| b.id == id && b.lager.is_some() && abstand(m.ort, b.start) > 6.)
}
/// Whether this one is out to rob right now, with a weapon in hand wherever he goes.
pub fn unterwegs(welt: &Welt, m: &Mensch) -> bool {
    let Rolle::Raeuber(id) = m.rolle else { return false };
    let Some(b) = welt.banden.iter().find(|b| b.id == id) else { return false };
    !b.dieb
        && !welt.ist_dieb(m)
        && m.tot().is_none()
        && (b.lager.is_none() && !b.rast && (!b.wartet || abstand(m.ort, b.start) > 9.) || wacht_im_lager(welt, m) || m.gegner.is_some())
}
