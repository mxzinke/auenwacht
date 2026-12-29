//! What everybody has on: chosen by trade, rank and season, dyed, and changed behind a door.
use super::*;
use crate::merk::{Merk, Merken as _};

/// What somebody has on. The face stays, the clothes follow the trade and the season.
#[derive(Clone, PartialEq, Default)]
pub(super) struct Tracht {
    /// Whose body it is, for children do not stay children.
    pub(super) wer: Wer,
    pub(super) kleid: &'static str,
    /// The people of which lord.
    pub(super) herr: Option<regeln::herren::Herr>,
    /// Their coats are in the first cloth of his arms, see zimmerei/src/heraldik.rs.
    pub(super) rock: Option<u8>,
    pub(super) winter: bool,
    /// The cape over the head while it pours.
    pub(super) regen: bool,
    /// Faded cloth for a household that never bought any.
    pub(super) arm: bool,
    /// Someone else's hat, a pot or a swarm of bees sits up there.
    pub(super) barhaupt: bool,
    /// What is tied to the back: 0 nothing, otherwise a choice of bedding and sack.
    pub(super) buendel: u8,
    /// A small one in a cloth on the back, and in which.
    pub(super) kind: u8,
    /// Bandaged until the wound has closed.
    pub(super) verband: bool,
    /// Stripes on the sleeve for whoever is well trained, and a scar for whoever stood in a raid.
    pub(super) rang: bool,
    pub(super) narbe: bool,
}
/// At home on the road: what he needs he has with him.
pub(super) fn reist(m: &Mensch) -> bool {
    matches!(m.rolle, Rolle::Fremder | Rolle::Haendler(_))
}
/// Dressed by the village for the wall, with or without mail.
pub(super) fn wehrkleid(kleid: &str) -> bool {
    matches!(kleid, "wache" | "ruestung")
}
/// Whoever is sent by a lord. The herald keeps his cape, the lord himself has come to eat.
pub(super) fn herrenkleid(welt: &Welt, m: &Mensch) -> &'static str {
    let Some(f) = welt.fehde() else { return "bote" };
    let bote = f.bote == Some(m.id);
    match m.name.as_str() {
        "Fuhrmann" => "fuhrmann",
        "Graf Kuno" => "korn",
        "Frau Walburga" => "tuch",
        "Abt Ambros" => "pilger",
        _ if bote => "bote",
        _ if f.hauptmann == Some(m.id) => "ruestung",
        _ => "wache",
    }
}
/// Blue in the painting; red, violet or green for the people of a lord.
pub(super) const HERRENFARBE: [[f32; 3]; 3] = [[5.2, 0.24, 0.09], [2.6, 0.24, 0.62], [0.55, 0.62, 0.11]];
/// The blue of the guard as it is painted, linear.
const WACHBLAU: [f32; 3] = [0.07, 0.12, 0.19];
/// Clothes that are being put on, a layer in every picture, and the old ones that are still to be seen until then.
pub(super) struct Umkleide {
    pub(super) tracht: Tracht,
    pub(super) stufen: Stufen,
    pub(super) lage: usize,
    pub(super) alt: Vec<Gd<Node>>,
}
/// Everything that belongs to the clothes on these bones.
pub(super) fn getragen(gestell: &Gd<Skeleton3D>) -> Vec<Gd<Node>> {
    gestell.get_children().iter_shared().filter(|x| x.is_in_group("kleid")).collect()
}
thread_local!(pub(super) static TUCH: Merk<Option<Gd<ArrayMesh>>> = const { Merk::neu(None) });
/// The red cloth of the robbers round the neck.
pub(super) fn halstuch(m: &Mensch, gestell: &mut Gd<Skeleton3D>) {
    let brust = format!("{}_chest", sorte(m));
    let (knochen, hals) = (gestell.find_bone(&brust), gestell.find_bone(&format!("{}_head", sorte(m))));
    let mesh = TUCH.with_borrow_mut(|t| {
        if t.as_ref().is_none_or(|m| !m.is_instance_valid()) {
            *t = crate::raubzeug::halstuch();
        }
        t.clone()
    });
    let Some(mesh) = mesh.filter(|_| knochen >= 0 && hals >= 0) else { return };
    let mut an = BoneAttachment3D::new_alloc();
    gestell.add_child(&an);
    an.add_to_group("kleid");
    an.set_bone_name(&brust);
    let (ruhe, kopf) = (gestell.get_bone_global_rest(knochen), gestell.get_bone_global_rest(hals));
    let mut stueck = MeshInstance3D::new_alloc();
    stueck.set_mesh(&mesh);
    stueck.set_material_override(&crate::raubzeug::tuchstoff());
    stueck.set_transform(
        ruhe.affine_inverse()
            * Transform3D::new(Basis::from_axis_angle(Vector3::UP, 0.3 * (m.id % 5) as f32 - 0.6), Vector3::new(0., kopf.origin.y - 0.045, kopf.origin.z - 0.012)),
    );
    sicht(&stueck, 0., 140.);
    an.add_child(&stueck);
}
/// What somebody has tied to the back or the belt.
pub(super) fn guerte(m: &Mensch, t: &Tracht, gestell: &mut Gd<Skeleton3D>, sitz: Sitz) {
    if t.buendel > 0 {
        // A sack with the household in it, the bedding rolled across the top.
        let brust = format!("{}_chest", if m.wer == Wer::Kind { "kind" } else { sorte(m) });
        let knochen = gestell.find_bone(&brust);
        if knochen >= 0 {
            let mut an = BoneAttachment3D::new_alloc();
            gestell.add_child(&an);
            an.add_to_group("kleid");
            an.set_bone_name(&brust);
            let ruhe = gestell.get_bone_global_rest(knochen);
            let gross = if m.wer == Wer::Kind { 0.62 } else { 1. };
            let mitte = ruhe.origin + Vector3::FORWARD * (sitz.ruecken - 0.078 * gross);
            let quer = Basis::from_axis_angle(Vector3::RIGHT, -0.12);
            let rolle = ["tuchrolle_rot", "tuchrolle_blau", "tuchrolle_gold"][t.buendel as usize - 1];
            for (name, ort, mass) in
                [("mehl", Vector3::new(0., -0.2, -0.23), Vector3::new(1.02, 0.88, 0.72)), (rolle, Vector3::new(0., 0.16, -0.23), Vector3::new(1.12, 1.05, 1.05))]
            {
                let Some(mesh) = geraet(name) else { continue };
                let mut stueck = MeshInstance3D::new_alloc();
                stueck.set_mesh(&mesh);
                let lage = Transform3D::new(quer * Basis::from_scale(mass * gross), mitte + ort * gross);
                stueck.set_transform(ruhe.affine_inverse() * lage);
                sicht(&stueck, 0., 90.);
                an.add_child(&stueck);
            }
        }
    }
    if t.kind > 0 && t.buendel == 0 {
        let brust = format!("{}_chest", sorte(m));
        let knochen = gestell.find_bone(&brust);
        if let Some(mesh) = geraet(&format!("wickelkind{}", t.kind - 1)).filter(|_| knochen >= 0) {
            let mut an = BoneAttachment3D::new_alloc();
            gestell.add_child(&an);
            an.add_to_group("kleid");
            an.set_bone_name(&brust);
            let ruhe = gestell.get_bone_global_rest(knochen);
            let mut stueck = MeshInstance3D::new_alloc();
            stueck.set_mesh(&mesh);
            stueck.set_transform(ruhe.affine_inverse() * Transform3D::new(Basis::IDENTITY, ruhe.origin + Vector3::FORWARD * (sitz.ruecken - 0.07).max(0.)));
            sicht(&stueck, 0., 90.);
            an.add_child(&stueck);
        }
    }
    if matches!(m.rolle, Rolle::Raeuber(_)) && RAEUBERKLEID.contains(&t.kleid) {
        halstuch(m, gestell);
    }
    let gurt = match t.kleid {
        "spielmann" => ("laute", "chest"),
        "bader" => ("badertasche", "pelvis"),
        "pilger" => ("pilgertasche", "pelvis"),
        _ => return,
    };
    if let Some(mesh) = geraet(gurt.0) {
        let mut an = BoneAttachment3D::new_alloc();
        gestell.add_child(&an);
        an.add_to_group("kleid");
        an.set_bone_name(&format!("{}_{}", sorte(m), gurt.1));
        let mut stueck = MeshInstance3D::new_alloc();
        stueck.set_mesh(&mesh);
        if gurt.0 == "laute" {
            // The rounded back lies 19 cm behind the instrument's origin.
            stueck.set_position(Vector3::BACK * (0.19 - sitz.ruecken));
        } else {
            // Turn the bag around the hip, behind the swinging hand. The loop grips the middle of its handle.
            let bader = gurt.0 == "badertasche";
            let griff = if bader { Vector3::new(0.155, 0.052, -0.107) } else { Vector3::new(0.16, 0.05, 0.02) };
            let um = Basis::from_axis_angle(Vector3::UP, if bader { 1.19 } else { 1.02 });
            let lang = if bader { 0.056 } else { 0.019 };
            let halt = sitz.tasche;
            stueck.set_transform(Transform3D::new(um, halt + um * (Vector3::RIGHT * lang - griff)));
            let mut lasche = BoxMesh::new_gd();
            lasche.set_size(Vector3::new(lang + 0.025, 0.018, 0.032));
            stueck.add_child(&leder(&mut lasche, griff - Vector3::RIGHT * (lang * 0.5)));
        }
        sicht(&stueck, 0., 60.);
        an.add_child(&stueck);
    }
}
/// Measured on the dressed mesh once, in the local frames of pelvis and chest.
#[derive(Default, Clone, Copy)]
pub(super) struct Sitz {
    pub(super) hammer: Transform3D,
    pub(super) ruecken: f32,
    pub(super) tasche: Vector3,
    pub(super) lampe: Vector3,
    pub(super) beutel: Vector3,
}
impl Sitz {
    fn neu(name: &str, t: &Tracht) -> Self {
        let [tiefe, ruecken, mantel, links, vorn] = stoffmass::masse(name).map(|mm| mm as f32 * 0.001);
        let y = if t.wer == Wer::Frau { stoffmass::FRAU } else { stoffmass::MANN };
        // Run across the skirt, clear of the swinging arm. A narrow waist flares below the belt.
        let quer = if t.wer == Wer::Frau { -0.25 } else { -0.38 };
        let neigung = ((0.117 - tiefe) * 4.5).clamp(-0.09, 0.11);
        let b = Basis::from_cols(Vector3::FORWARD, Vector3::UP, Vector3::RIGHT) * Basis::from_axis_angle(Vector3::BACK, neigung) * Basis::from_axis_angle(Vector3::RIGHT, quer);
        let band = Vector3::new(stoffmass::X, y, -tiefe - stoffmass::ACHSE);
        Self {
            hammer: Transform3D::new(b, band - b * Vector3::UP * stoffmass::SCHLAUFE),
            ruecken: if t.winter || t.regen { mantel } else { ruecken },
            lampe: Vector3::new(links, y, -0.06),
            tasche: Vector3::new(0.065, y, -tiefe),
            beutel: Vector3::new(vorn, y, 0.08),
        }
    }
}
/// The clothes for near, middle and far, and the plainer shadow of those nearby. Only what the distance asks for
/// is there for Godot: every piece that moves along costs, seen or not.
#[derive(Default)]
pub(super) struct Stufen {
    pub(super) sitz: Sitz,
    pub(super) netze: [Vec<Gd<MeshInstance3D>>; 4],
    pub(super) an: [bool; 4],
}
/// From where to where each one shows.
pub(super) const WEITEN: [(f32, f32); 4] = [(0., 15.), (15., 46.), (46., 260.), (0., 15.)];
impl Stufen {
    pub(super) fn stelle(&mut self, weit: f32) {
        for ((netze, an), (von, bis)) in self.netze.iter_mut().zip(&mut self.an).zip(WEITEN) {
            // Godot itself draws the exact line.
            let soll = (von - 2. ..bis + 2.).contains(&weit);
            if *an != soll {
                *an = soll;
                netze.iter_mut().for_each(|x| x.set_visible(soll));
            }
        }
    }
}
impl Leute {
    /// The parts for one person: body, head and, if the trade or the frost asks for it, hat and cape.
    pub(super) fn stuecke(&self, m: &Mensch, t: &Tracht) -> Vec<String> {
        let art = sorte(m);
        let da = |n: &str| self.schrank.contains_key(&format!("{n}_0"));
        let kind = m.wer == Wer::Kind;
        let i = m.gesicht % regeln::leute::koepfe(m.wer);
        // As many colours as there are in tracht.py.
        let farbe = |n: &str, wer: u32| format!("{art}_{n}{}", wer as usize % (0..).take_while(|k| da(&format!("{art}_{n}{k}"))).count().max(1));
        let umhang = (t.winter || t.regen).then(|| if t.rang && !kind { format!("{art}_umhang_rang") } else { farbe("umhang", m.id) });
        // One in four has lost them again.
        let handschuh = (t.winter && m.id % 4 != 3).then(|| farbe("handschuh", m.id / 5));
        let warm = umhang.into_iter().chain(handschuh);
        let fremd = format!("{art}_k_{}", t.kleid);
        if !t.kleid.is_empty() && da(&fremd) {
            return [format!("{art}_{}", t.kleid), fremd].into_iter().chain(warm).collect();
        }
        let mut leib = format!("{art}_{}", if t.kleid == "hemd" { "schaefer" } else { t.kleid });
        if kind || t.kleid.is_empty() || !da(&leib) {
            leib = format!("{art}{i}");
        }
        let beruf = format!("{art}_hut_{}", t.kleid);
        // Nobody wears straw in the snow, and not all of a trade buy from the same hatter.
        let berufshut = if t.winter { t.kleid != "bauer" || m.wer == Wer::Frau } else { wehrkleid(t.kleid) || m.id % 3 != 1 };
        let hut = if t.barhaupt {
            None
        } else if t.verband && !kind {
            Some((format!("{art}_hut_verband"), false))
        } else if !kind && !t.kleid.is_empty() && da(&beruf) && berufshut {
            // Under the mail there is no room for a braid.
            Some((beruf, t.kleid == "baecker" || t.kleid == "ruestung" && m.wer == Wer::Frau))
        } else if t.winter || kind && t.regen {
            Some((format!("{art}_hut_winter{}", (m.id / 3) % 3), true))
        } else {
            None
        };
        let kopf = match &hut {
            Some((_, true)) => format!("{art}_o{i}"),
            // The flat cap sits lower on the skull than any hat.
            Some(_) if m.wer != Wer::Frau && matches!(t.kleid, "fischer" | "mueller" | "schuerfer" | "sieder" | "steinhauer") => format!("{art}_c{i}"),
            Some(_) => format!("{art}_h{i}"),
            // Some leave the hat at home. Below it is the hair from the portrait.
            None if (t.barhaupt || m.id.wrapping_mul(2654435761) >> 24 < if kind { 160 } else { 110 }) && da(&format!("{art}_b{i}")) => format!("{art}_b{i}"),
            None => format!("{art}_k{i}"),
        };
        let binde = (t.verband && !kind).then(|| format!("{art}_verband"));
        let rang = (t.rang && !t.winter).then(|| format!("{art}_rang"));
        [leib, kopf].into_iter().chain(hut.map(|h| h.0)).chain(rang).chain(binde).chain(warm).collect()
    }
    /// Nobody buys the same bolt of cloth as the neighbour. Trades keep their colour, only washed more or less often.
    pub(super) fn faerbung(&self, m: &Mensch, t: &Tracht) -> Option<(String, [Vector3; 2])> {
        const OBEN: [u32; 10] = [0xb8602c, 0x2f6fa3, 0x9a9a3c, 0xa8372a, 0x3f7a4a, 0xc98a34, 0x7a3b52, 0x5d7f8c, 0x8a5a34, 0xb0a13a];
        const UNTEN: [u32; 6] = [0x7d6a54, 0x8b8270, 0x5e4c3a, 0x6f6a5e, 0x9b8560, 0x4f5a55];
        let name = self.stuecke(m, t).swap_remove(0);
        if let Some(h) = t.herr.filter(|_| wehrkleid(t.kleid)) {
            return Some((name, [Vector3::from_array(HERRENFARBE[h as usize]), Vector3::new(0.7, 0.62, 0.55)]));
        }
        if let Some(tuch) = t.rock {
            // One lord, one dyer, but no two coats are equally old: some have faded, some are nearly new.
            let wurf = |k: u32| (m.id.wrapping_mul(2654435761) ^ k.wrapping_mul(0x9e37_79b9)).wrapping_mul(0x85eb_ca6b) >> 16;
            let (hell, matt) = (0.82 + (wurf(5) % 100) as f32 * 0.0034, (wurf(6) % 100) as f32 * 0.0022);
            let c = zimmerei::heraldik::rock(tuch);
            let grau = 0.3 * c[0] + 0.5 * c[1] + 0.2 * c[2];
            let c = c.map(|x| (x + (grau - x) * matt) * hell);
            let [oben, unten] = self.buch.farben.get(&name).copied().unwrap_or([WACHBLAU, [0.2, 0.15, 0.1]]);
            const HOSE: [[f32; 3]; 5] = [[0.2, 0.14, 0.09], [0.25, 0.21, 0.15], [0.11, 0.08, 0.05], [0.15, 0.13, 0.11], [0.32, 0.26, 0.17]];
            let h = HOSE[wurf(7) as usize % HOSE.len()];
            let zu = |neu: [f32; 3], alt: [f32; 3]| Vector3::from_array([0, 1, 2].map(|i| neu[i] / alt[i].max(0.004)));
            return Some((name, [zu(c, oben), if wehrkleid(t.kleid) { Vector3::new(0.7, 0.62, 0.55) } else { zu(h, unten) }]));
        }
        let meister = regeln::meister::kopf(m.gesicht).filter(|_| m.rolle == Rolle::Fremder);
        if m.rolle != Rolle::Dorf && meister.is_none() {
            return None;
        }
        let alt = self.buch.farben.get(&name)?;
        if let Some(i) = meister {
            // The guild asks for black. None of the three has ever been back to be told off.
            let [a, b]: [[f32; 3]; 2] = [[[0.46, 0.055, 0.03], [0.05, 0.12, 0.1]], [[0.5, 0.1, 0.13], [0.09, 0.16, 0.36]], [[0.06, 0.24, 0.25], [0.5, 0.29, 0.05]]][i];
            return Some((
                name,
                [a, b].into_iter().zip(alt).map(|(neu, alt)| Vector3::from_array([0, 1, 2].map(|k| neu[k] / alt[k].max(0.004)))).collect::<Vec<_>>().try_into().ok()?,
            ));
        }
        if t.kleid == "hemd" {
            return Some((name, alt.map(|a| Vector3::from_array(a.map(|x| 0.72 / x.max(0.004))))));
        }
        let wuerfel = |k: u32| (m.id.wrapping_mul(2654435761) ^ k.wrapping_mul(0x9e37_79b9)).wrapping_mul(0x85eb_ca6b) >> 16;
        let ton = |h: u32| [16, 8, 0].map(|s| ((h >> s & 255) as f32 / 255.).powf(2.2));
        let hell = 0.92 + (wuerfel(3) % 100) as f32 * 0.0022;
        let zu = |neu: [f32; 3], alt: [f32; 3]| Vector3::from_array([0, 1, 2].map(|i| neu[i] / alt[i].max(0.004) * hell));
        let eigen = name.trim_start_matches(char::is_alphabetic).chars().all(|c| c.is_ascii_digit());
        Some((
            name,
            if eigen {
                // Every third one wears what the portrait shows.
                let oben = OBEN.get(wuerfel(1) as usize % (OBEN.len() * 3 / 2)).map_or(alt[0], |f| ton(*f));
                [zu(oben, alt[0]), zu(ton(UNTEN[wuerfel(2) as usize % UNTEN.len()]), alt[1])]
            } else {
                // Fresh from the vat, faded by the sun, dark with work or washed with walnut; the breeches are one's own.
                let bad = [[1., 1., 1.], [1.12, 1.04, 0.9], [0.62, 0.64, 0.7], [1.05, 0.8, 0.56]][(m.id % 4) as usize];
                let bad = if wehrkleid(t.kleid) { [1.; 3] } else { bad };
                let w = (wuerfel(1) % 100) as f32 * 0.003 - 0.15;
                let unten = if wehrkleid(t.kleid) || alt[0] == alt[1] { Vector3::from_array(bad) * hell } else { zu(ton(UNTEN[wuerfel(2) as usize % UNTEN.len()]), alt[1]) };
                [Vector3::new((1. + w) * bad[0], bad[1], (1. - w) * bad[2]) * hell, unten]
            },
        ))
    }
    /// Puts the clothes on, over the same bones, so that no movement starts anew.
    pub(super) fn anziehen(&self, m: &Mensch, t: &Tracht, gestell: &mut Gd<Skeleton3D>) -> Stufen {
        let mut stufen = Stufen::default();
        getragen(gestell).into_iter().for_each(|x| x.free());
        (0..WEITEN.len()).for_each(|l| self.lage_an(m, t, gestell, l, &mut stufen));
        guerte(m, t, gestell, stufen.sitz);
        stufen
    }
    /// All pieces for one distance, not to be seen yet.
    pub(super) fn lage_an(&self, m: &Mensch, t: &Tracht, gestell: &mut Gd<Skeleton3D>, l: usize, stufen: &mut Stufen) {
        let faerbung = self.faerbung(m, t);
        let wurf = [Wurf::OFF, Wurf::ON, Wurf::ON, Wurf::SHADOWS_ONLY][l];
        let (von, bis) = WEITEN[l];
        let mut stuecke = self.stuecke(m, t);
        if l == 0 {
            stufen.sitz = Sitz::neu(&stuecke[0], t);
        }
        if l == 2 {
            if t.winter && self.schrank.contains_key(&format!("{}_winter_2", stuecke[0])) {
                stuecke[0] += "_winter";
            }
            stuecke.retain(|n| self.schrank.contains_key(&format!("{n}_2")));
        }
        let kopf = |name: &str| ["_k", "_b", "_h", "_c", "_o"].iter().any(|k| name.contains(k));
        // The faded cloth of a poor household must not fade the face, so there the body stays on its own.
        let fest = if t.arm { 1 } else { 0 };
        let eins = stuecke.get(fest..).filter(|s| l > 0 && s.len() > 1).and_then(|s| {
            let g = s.iter().enumerate().find_map(|(i, n)| gugel(m, n).map(|(alt, neu)| (i, alt, neu)));
            if l == 2 { self.naht.eins(&s.iter().map(|n| format!("{n}_2")).collect::<Vec<_>>(), None) } else { self.naht.eins(s, g) }
        });
        for (i, name) in stuecke.iter().enumerate() {
            let Some((mesh, haut)) = self.schrank.get(&format!("{name}_{}", if l == 3 { 1 } else { l })) else { continue };
            let genaeht = eins.is_some() && i >= fest;
            let mesh = match &eins {
                Some(_) if i > fest => continue,
                Some(m) if i == fest => m,
                _ => mesh,
            };
            let mut x = MeshInstance3D::new_alloc();
            x.set_mesh(mesh);
            x.set_skin(haut);
            x.add_to_group("kleid");
            x.set_cast_shadows_setting(wurf);
            // Room for every posture. Else Godot measures each piece on the bones, in every picture.
            x.set_custom_aabb(HUELLE);
            if let Some(s) = &self.stoff {
                x.set_material_override(s);
            }
            // A hand's breadth of both, for each layer has its own middle, and no head goes missing between two.
            sicht(&x, von, bis + 0.3);
            x.set_visible(false);
            gestell.add_child(&x);
            x.set_skeleton_path("..");
            x.set_instance_shader_parameter("person", &((m.id % 97) as f32).to_variant());
            // No hand is painted where a face has its mouth or its scar.
            if genaeht || kopf(name) {
                x.add_to_group("kopf");
                x.set_instance_shader_parameter("narbe", &(t.narbe as u8 as f32).to_variant());
            }
            stufen.netze[l].push(x.clone());
            if i == 0 && t.arm {
                x.set_instance_shader_parameter("blass", &0.55f32.to_variant());
            }
            if let Some((alt, neu)) = gugel(m, name).filter(|_| !genaeht) {
                x.set_instance_shader_parameter("kopf_alt", &alt.to_variant());
                x.set_instance_shader_parameter("farbe_oben", &neu.to_variant());
            }
            if let Some((_, [oben, unten])) = faerbung.as_ref().filter(|_| i == 0) {
                x.set_instance_shader_parameter("farbe_oben", &oben.to_variant());
                x.set_instance_shader_parameter("farbe_unten", &unten.to_variant());
            }
        }
    }
    /// The clothes for just now, by who it is and what the year asks for.
    pub(super) fn tracht(&self, welt: &Welt, m: &Mensch, huete: &[u32], im_hemd: &[u32]) -> Tracht {
        if let Some((kleid, wie)) = self.probe_kleid.get(&m.id) {
            let ja = |w: &str| wie.iter().any(|x| x == w);
            return Tracht {
                wer: m.wer,
                kleid,
                winter: ja("winter"),
                regen: ja("regen"),
                arm: ja("arm"),
                barhaupt: ja("barhaupt"),
                rang: ja("rang"),
                verband: ja("verband"),
                buendel: ja("buendel") as u8,
                kind: ja("kind") as u8,
                ..Default::default()
            };
        }
        let kleid = match m.rolle {
            // Out of bed as they are.
            Rolle::Dorf if im_hemd.contains(&m.id) => "hemd",
            // Whoever is sent by a lord wears his colours.
            _ if welt.herr_von(m).is_some() => herrenkleid(welt, m),
            Rolle::Raeuber(_) if welt.ist_dieb(m) => "dieb",
            Rolle::Raeuber(_) => RAEUBERKLEID[m.id as usize % 5],
            Rolle::Haendler(_) => [("Salz", "salz"), ("Tuch", "tuch"), ("Korn", "korn")].into_iter().find(|n| m.name.starts_with(n.0)).map_or("kraemer", |n| n.1),
            Rolle::Fremder => fremde::fremd(m).kleid,
            Rolle::Dorf if m.bahre.as_ref().is_some_and(|b| b.wache) => "wache",
            Rolle::Dorf if welt.geruestet(m) => "ruestung",
            // Called up with a weapon of their own, ours and theirs.
            Rolle::Dorf | Rolle::Nachbar(_) if m.waffe => "wache",
            Rolle::Nachbar(_) => "",
            Rolle::Dorf if m.wer == Wer::Kind => "",
            Rolle::Dorf => match m.arbeit.and_then(|a| welt.bau(a)).map(|b| b.art) {
                Some(Art::Wachturm) => "wache",
                Some(Art::Schmiede) => "schmied",
                Some(Art::Backstube) => "baecker",
                Some(Art::Muehle) => "mueller",
                Some(Art::Holzfaeller) => "holzfaeller",
                Some(Art::Saege) => "saeger",
                Some(Art::Fischer | Art::Uferhaus) => "fischer",
                Some(Art::Bauernhof | Art::Acker) => "bauer",
                Some(Art::Steinbruch) => "steinhauer",
                Some(Art::Berghuette | Art::Stollen) => "schuerfer",
                Some(Art::Braukeller) => "brauer",
                Some(Art::Taverne | Art::Gaestehaus) => "wirt",
                Some(Art::Weide) => "schaefer",
                Some(Art::Forsthuette | Art::Foerster) => "foerster",
                Some(Art::Karrenschuppen | Art::Ochsenstall) => "fuhrmann",
                Some(Art::Salzerei) => "sieder",
                Some(Art::Handwerkerhaus) => "zimmermann",
                _ => "",
            },
        };
        let winter = welt.es_gibt(regeln::natur::Natur::Winterkleid);
        // On a raid nobody has a chest along to change from. Only who lives out there does.
        let zuhause = |b| welt.banden.iter().any(|x| x.id == b && x.lager.is_some());
        let winter = match (m.rolle, self.figuren.get(&m.id)) {
            (Rolle::Raeuber(b), Some(f)) if !zuhause(b) => f.tracht.winter,
            _ => winter,
        };
        let arm = m.rolle == Rolle::Dorf && welt.haushalte.iter().any(|h| h.id == m.haushalt && h.tuch <= 0.);
        let rang = m.geuebt >= regeln::truppe::GEUEBT && wehrkleid(kleid);
        let hemd = kleid == "hemd";
        // Taken from its hook indoors, hung up again indoors. Two in three own one that is worth it, and whoever is on the road has it with him.
        let reist = reist(m);
        let regen = match self.figuren.get(&m.id) {
            Some(f) if m.drin.is_none() && !reist => f.tracht.regen,
            _ => welt.regnet() && (reist || m.rolle == Rolle::Dorf && m.id % 3 != 0) && !hemd && !wehrkleid(kleid),
        };
        Tracht {
            wer: m.wer,
            kind: if welt.traegt_kind(m) { 1 + (m.haushalt % 4) as u8 } else { 0 },
            herr: welt.herr_von(m),
            rock: self.probe_rock.or(if let Rolle::Nachbar(h) = m.rolle { welt.herrschaft(h).map(|h| h.wappen.tuch[0]) } else { None }),
            kleid,
            regen: regen && !winter,
            winter: winter && !hemd,
            arm,
            barhaupt: hemd || huete.contains(&m.id),
            buendel: if m.buendel { 1 + (m.id % 3) as u8 } else { 0 },
            rang,
            narbe: m.siege > 0,
            verband: m.wund > 0,
        }
    }
    /// One change of clothes at a time in the whole village.
    pub(super) fn umkleiden(&mut self, m: &Mensch, tracht: &Tracht, dt: f32, umgezogen: &mut bool) {
        // Nobody changes clothes in the open if a door is near.
        if let Some(f) = self.figuren.get_mut(&m.id).filter(|f| f.tracht != *tracht) {
            f.umziehen += dt;
            let feind = matches!(m.rolle, Rolle::Raeuber(_));
            // Bandits come as they are, and nobody arrives without his bundle.
            let sofort = feind || f.tracht.wer != m.wer || m.buendel && f.tracht.buendel == 0 || tracht.barhaupt && !f.tracht.barhaupt;
            let mitten = f.neu.is_some();
            // A traveller pulls the cape from his bundle, one a little later than the other.
            let geduld = if reist(m) { 4. + (m.id % 7) as f32 * 2.5 } else { 150. };
            if (m.drin.is_some() || f.umziehen > geduld || mitten) && !*umgezogen && !landschaft::profil::genug() || sofort {
                *umgezogen = true;
                // The lantern belongs to the figure itself.
                if wehrkleid(f.tracht.kleid) != wehrkleid(tracht.kleid) || f.tracht.wer != m.wer {
                    self.figuren.remove(&m.id).unwrap().knoten.queue_free();
                } else {
                    let mut gestell = f.gestell.clone();
                    let neu = f.neu.take();
                    // One distance in every picture beside the old clothes, and with the last one they are changed.
                    let mut neu = match neu.filter(|n| n.tracht == *tracht) {
                        Some(n) => n,
                        None => {
                            let alt: Vec<_> = f.stufen.netze.iter().flatten().map(|x| x.instance_id()).collect();
                            let guertel = |x: &Gd<Node>| x.is_class("BoneAttachment3D");
                            let (alt, halb): (Vec<_>, Vec<_>) = getragen(&gestell).into_iter().partition(|x| guertel(x) || alt.contains(&x.instance_id()));
                            halb.into_iter().for_each(|x| x.free());
                            Umkleide { tracht: tracht.clone(), stufen: Stufen::default(), lage: 0, alt }
                        }
                    };
                    loop {
                        let _p = landschaft::profil::teil("Leute Umkleide");
                        self.lage_an(m, tracht, &mut gestell, neu.lage, &mut neu.stufen);
                        neu.lage += 1;
                        if !sofort || neu.lage == WEITEN.len() {
                            break;
                        }
                    }
                    let f = self.figuren.get_mut(&m.id).unwrap();
                    if neu.lage < WEITEN.len() {
                        f.neu = Some(neu);
                    } else {
                        neu.alt.into_iter().for_each(|x| x.free());
                        guerte(m, tracht, &mut gestell, neu.stufen.sitz);
                        if let Some((ding, _)) = &mut f.am_guertel {
                            ding.set_transform(neu.stufen.sitz.hammer);
                        }
                        for s in f.wehrzeug.drain(..) {
                            s.entferne();
                        }
                        f.umziehen = 0.;
                        f.tracht = tracht.clone();
                        f.stufen = neu.stufen;
                    }
                }
            }
        }
    }
}
/// Hoods and headscarves come from the same few portraits, but not from the same vat: the colour painted on them, and the dye over it.
pub(super) fn gugel(m: &Mensch, name: &str) -> Option<(Vector3, Vector3)> {
    const BAD: [[f32; 3]; 9] = [
        [0.36, 0.05, 0.03],
        [0.05, 0.13, 0.26],
        [0.10, 0.17, 0.05],
        [0.44, 0.27, 0.06],
        [0.20, 0.10, 0.045],
        [0.42, 0.35, 0.24],
        [0.19, 0.045, 0.10],
        [0.10, 0.19, 0.19],
        [0.46, 0.16, 0.035],
    ];
    let alt = match name {
        "kind_k1" | "kind_k3" | "kind_k5" => [0.33, 0.05, 0.03],
        "frau_k0" => [0.16, 0.24, 0.36],
        "frau_k4" => [0.49, 0.27, 0.07],
        "mann_k0" => [0.03, 0.18, 0.39],
        "mann_k4" => [0.03, 0.10, 0.29],
        _ => return None,
    };
    if m.rolle != Rolle::Dorf {
        return None;
    }
    let neu = BAD[(m.id.wrapping_mul(2654435761) >> 13) as usize % BAD.len()];
    Some((Vector3::from_array(alt), Vector3::from_array([0, 1, 2].map(|i| neu[i] / alt[i]))))
}
