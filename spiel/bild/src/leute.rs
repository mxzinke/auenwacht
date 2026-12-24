//! The figures: they follow the rules a tenth of a second behind, smoothly.
use crate::formen::{lade, sicht};
use crate::haeuser::{Haeuser, geraet, warenbild};
use godot::classes::animation::LoopMode;
use godot::classes::base_material_3d as bm;
use godot::classes::geometry_instance_3d::ShadowCastingSetting as Wurf;
use godot::classes::*;
use godot::prelude::*;
use regeln::leute::{Haltung, Mensch, Rolle, Wer};
use regeln::{Art, Ware, Welt};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize, Clone, Default)]
struct Clip {
    dauer: f32,
    schleife: bool,
    tempo: f32,
    #[serde(default)]
    treffer: Vec<f32>,
    #[serde(default)]
    geraet: String,
    #[serde(default)]
    knochen: String,
    #[serde(default)]
    ort: [f32; 3],
    #[serde(default)]
    drehung: [f32; 4],
}
#[derive(Deserialize, Default)]
struct Buch {
    clips: HashMap<String, Clip>,
}
struct Figur {
    knoten: Gd<Node3D>,
    spieler: Gd<AnimationPlayer>,
    gestell: Gd<Skeleton3D>,
    hand: Gd<BoneAttachment3D>,
    ding: Gd<MeshInstance3D>,
    clip: String,
    haelt: String,
    vorher: Vector3,
    jetzt: Vector3,
    blick: [f32; 2],
    seit: f32,
    sichtbar: bool,
}
/// A blow, a step, a splash that can be heard and seen.
pub struct Schlag {
    pub was: &'static str,
    pub ort: Vector3,
    pub blick: f32,
}
pub struct Leute {
    wurzel: Gd<Node3D>,
    vorlage: Option<Gd<PackedScene>>,
    buch: Buch,
    stoffe: HashMap<&'static str, Gd<StandardMaterial3D>>,
    figuren: HashMap<u32, Figur>,
    pub schlaege: Vec<Schlag>,
}
fn sorte(m: &Mensch) -> &'static str {
    match m.wer {
        Wer::Mann => "mann",
        Wer::Frau => "frau",
        Wer::Kind => "kind",
    }
}
impl Leute {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Leute");
        eltern.add_child(&wurzel);
        let text = FileAccess::get_file_as_string("res://leute/clips.json").to_string();
        let buch: Buch = serde_json::from_str(&text).unwrap_or_default();
        let mut stoffe = HashMap::new();
        for n in ["mann", "frau"] {
            let mut m = StandardMaterial3D::new_gd();
            if let Some(t) = lade::<Texture2D>(&format!("res://leute/{n}.png")) {
                m.set_texture(bm::TextureParam::ALBEDO, &t);
            }
            if let Some(t) = lade::<Texture2D>(&format!("res://leute/{n}_n.png")) {
                m.set_feature(bm::Feature::NORMAL_MAPPING, true);
                m.set_texture(bm::TextureParam::NORMAL, &t);
            }
            m.set_flag(bm::Flags::ALBEDO_FROM_VERTEX_COLOR, true);
            m.set_roughness(0.85);
            m.set_specular(0.2);
            m.set_cull_mode(bm::CullMode::DISABLED);
            stoffe.insert(n, m);
        }
        Self { wurzel, vorlage: lade("res://leute/leute.glb"), buch, stoffe, figuren: HashMap::new(), schlaege: vec![] }
    }
    fn figur(&mut self, m: &Mensch) -> Option<Figur> {
        let art = sorte(m);
        let k = self.vorlage.as_ref()?.instantiate_as::<Node3D>();
        for x in ["mann", "frau", "kind"] {
            if x != art {
                if let Some(n) = k.try_get_node_as::<Node>(x) {
                    n.free();
                }
            }
        }
        let mut arten: Vec<String> = vec![];
        for x in k.find_children_ex("*").type_("MeshInstance3D").owned(false).done().iter_shared() {
            let n = x.get_name().to_string();
            if let Some(s) = n.strip_suffix("_0") {
                arten.push(s.into());
            }
        }
        arten.sort();
        let meine = format!("{}_", arten.get(m.gesicht as usize % arten.len().max(1))?);
        let stoff = self.stoffe[if art == "frau" || art == "kind" && m.gesicht % 2 == 1 { "frau" } else { "mann" }].clone();
        for x in k.find_children_ex("*").type_("MeshInstance3D").owned(false).done().iter_shared() {
            let mut x = x.cast::<MeshInstance3D>();
            let Some(l) = x.get_name().to_string().strip_prefix(&meine).and_then(|l| l.parse::<usize>().ok()) else {
                x.free();
                continue;
            };
            if art != "kind" {
                x.set_surface_override_material(0, &stoff);
            }
            let (von, bis) = [(0., 11.), (11., 40.), (40., 170.)][l.min(2)];
            sicht(&x, von, bis);
            if l == 0 {
                x.set_cast_shadows_setting(Wurf::OFF);
            }
        }
        let spieler = k.find_children_ex("*").type_("AnimationPlayer").owned(false).done().iter_shared().next()?.cast::<AnimationPlayer>();
        let mut gestell = k.find_children_ex("*").type_("Skeleton3D").owned(false).done().iter_shared().next()?.cast::<Skeleton3D>();
        let mut hand = BoneAttachment3D::new_alloc();
        gestell.add_child(&hand);
        let mut ding = MeshInstance3D::new_alloc();
        sicht(&ding, 0., 90.);
        hand.add_child(&ding);
        self.wurzel.add_child(&k);
        let p = Vector3::new(m.ort[0], 0., m.ort[1]);
        Some(Figur { knoten: k, spieler, gestell, hand, ding, clip: String::new(), haelt: String::new(), vorher: p, jetzt: p, blick: [m.blick; 2], seit: 0., sichtbar: true })
    }
    /// After each step of the rules: remember where everybody was.
    pub fn schritt(&mut self, welt: &Welt, haeuser: &Haeuser) {
        for m in &welt.leute {
            if let Some(f) = self.figuren.get_mut(&m.id) {
                f.vorher = f.jetzt;
                f.jetzt = Vector3::new(m.ort[0], hoehe(welt, haeuser, m), m.ort[1]);
                f.blick = [f.blick[1], m.blick];
                if (f.jetzt - f.vorher).length_squared() > 4. {
                    f.vorher = f.jetzt;
                }
            }
        }
    }
    pub fn zeige(&mut self, welt: &Welt, haeuser: &Haeuser, anteil: f32, tempo: f32, dt: f32) {
        self.schlaege.clear();
        let da: std::collections::HashSet<u32> = welt.leute.iter().map(|m| m.id).collect();
        self.figuren.retain(|id, f| {
            let bleibt = da.contains(id);
            if !bleibt {
                f.knoten.queue_free();
            }
            bleibt
        });
        for m in &welt.leute {
            if !self.figuren.contains_key(&m.id) {
                let Some(mut f) = self.figur(m) else { continue };
                f.jetzt.y = hoehe(welt, haeuser, m);
                f.vorher = f.jetzt;
                self.figuren.insert(m.id, f);
            }
            let f = self.figuren.get_mut(&m.id).unwrap();
            let sichtbar = m.drin.is_none();
            if sichtbar != f.sichtbar {
                f.sichtbar = sichtbar;
                f.knoten.set_visible(sichtbar);
                if sichtbar {
                    f.spieler.play();
                } else {
                    f.spieler.pause();
                }
            }
            if !sichtbar {
                continue;
            }
            let p = f.vorher.lerp(f.jetzt, anteil);
            let d = (f.blick[1] - f.blick[0] + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            f.knoten.set_transform(Transform3D::new(Basis::from_axis_angle(Vector3::UP, f.blick[0] + d * anteil), p));
            let art = sorte(m);
            let (clip, haelt) = bewegung(m, art, &self.buch);
            if clip != f.clip {
                if let Some(c) = self.buch.clips.get(&clip) {
                    if let Some(mut a) = f.spieler.get_animation(&clip) {
                        a.set_loop_mode(if c.schleife { LoopMode::LINEAR } else { LoopMode::NONE });
                        let weich = if f.clip.is_empty() { 0. } else { 0.28 };
                        f.spieler.play_ex().name(&clip).custom_blend(weich).done();
                        if c.schleife && c.tempo <= 0. {
                            f.spieler.seek((m.id * 37 % 100) as f64 / 100. * c.dauer as f64 * 0.3);
                        }
                    }
                }
                f.clip = clip.clone();
                f.seit = 0.;
            }
            let c = self.buch.clips.get(&clip).cloned().unwrap_or_default();
            // The feet keep pace with the ground.
            let lauf = if c.tempo > 0. && m.tempo > 0. { m.tempo / c.tempo } else { 0.94 + 0.12 * (m.id % 7) as f32 / 7. };
            f.spieler.set_speed_scale(lauf * tempo);
            let alt = f.seit;
            f.seit += dt * lauf * tempo;
            if c.schleife && !c.treffer.is_empty() && c.dauer > 0. {
                for t in &c.treffer {
                    let (a, b) = ((alt - t) / c.dauer, (f.seit - t) / c.dauer);
                    if b.floor() > a.floor() && f.seit > *t {
                        self.schlaege.push(Schlag { was: laut(m.haltung), ort: p, blick: m.blick });
                    }
                }
            }
            if haelt != f.haelt {
                f.haelt = haelt.clone();
                let mesh = (!haelt.is_empty()).then(|| geraet(&haelt)).flatten();
                f.ding.set_visible(mesh.is_some());
                if let Some(x) = mesh {
                    f.ding.set_mesh(&x);
                }
                if !c.knochen.is_empty() && f.gestell.find_bone(&c.knochen) >= 0 {
                    f.hand.set_bone_name(&c.knochen);
                }
            }
            if !haelt.is_empty() && !c.knochen.is_empty() {
                let q = c.drehung;
                f.ding.set_transform(Transform3D::new(Basis::from_quaternion(Quaternion::new(q[0], q[1], q[2], q[3])), Vector3::new(c.ort[0], c.ort[1], c.ort[2])));
            }
        }
    }
    pub fn ort(&self, id: u32) -> Option<Vector3> {
        self.figuren.get(&id).filter(|f| f.sichtbar).map(|f| f.knoten.get_position())
    }
}
fn laut(h: Haltung) -> &'static str {
    match h {
        Haltung::Faellen => "axt",
        Haltung::Hacken => "spalten",
        Haltung::Saegen => "saege",
        Haltung::Haemmern => "hammer",
        Haltung::Schmieden => "amboss",
        Haltung::Graben => "spaten",
        Haltung::Schlag => "klinge",
        _ => "",
    }
}
fn hoehe(welt: &Welt, haeuser: &Haeuser, m: &Mensch) -> f32 {
    let boden = welt.land.y(m.ort);
    // On the stage over the water one walks on boards.
    for b in welt.bauten.iter().filter(|b| b.art == Art::Fischer) {
        if b.drin(m.ort, 0.2) {
            if let Some(h) = haeuser.alle.get(&b.id) {
                let steg = h.plan.bau.plaetze.iter().find(|p| p.name == "angeln").map_or(0.4, |p| p.ort[1]);
                return boden.max(h.lage.origin.y + steg);
            }
        }
    }
    boden
}
/// Which movement belongs to what somebody does, and what is in the hands.
fn bewegung(m: &Mensch, art: &str, buch: &Buch) -> (String, String) {
    use Haltung::*;
    let schwer = m.traegt.is_some_and(|(w, _)| w == Ware::Stamm);
    let last = m.traegt.map(|(w, _)| warenbild(w).to_string());
    let wache = matches!(m.rolle, Rolle::Raeuber(_));
    let name = match m.haltung {
        Gehen if m.krank => "krank",
        Gehen if schwer => "gehen_schulter",
        Gehen | Rennen if m.traegt.is_some() => "gehen_arme",
        Gehen => "gehen",
        Rennen => "rennen",
        Stehen | Winken if m.traegt.is_some() => "gehen_arme",
        Stehen => "stehen",
        Reden | Winken => "reden",
        Tanzen => "tanzen",
        Faellen => "faellen",
        Hacken => "hacken",
        Saegen => "saegen",
        Haemmern | Schmieden => "haemmern",
        Graben => "graben",
        Angeln => "angeln",
        Heben => "heben",
        Ablegen => "ablegen",
        Jaeten | Kneten => "jaeten",
        Sitzen => "sitzen",
        Essen => "essen",
        Liegen => "liegen",
        Frieren => "frieren",
        Spielen => "spielen",
        Schlag => "schlag",
        Abwehr => "abwehr",
        Getroffen => "getroffen",
        Tot => "sturz",
    };
    let mut clip = format!("{art}_{name}");
    if !buch.clips.contains_key(&clip) {
        let ersatz = match name {
            "tanzen" => "spielen",
            "schlag" | "abwehr" => "haemmern",
            "sturz" => "liegen",
            "getroffen" => "frieren",
            "krank" | "gehen_arme" | "gehen_schulter" => "gehen",
            "reden" | "frieren" => "stehen",
            _ => "stehen",
        };
        clip = format!("{art}_{ersatz}");
    }
    let c = buch.clips.get(&clip);
    let haelt = match m.haltung {
        Gehen | Rennen | Stehen | Winken | Heben | Ablegen => last.unwrap_or_default(),
        Schlag | Abwehr => if wache { "axt".into() } else { "schwert".into() },
        _ => c.map(|c| c.geraet.clone()).unwrap_or_default(),
    };
    (clip, haelt)
}
