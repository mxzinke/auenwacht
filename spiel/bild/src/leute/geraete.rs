//! What is in the hands: taken from belt, back, shelf or trestle, and put back there.
use super::*;

/// Where a tool waits while nobody works with it.
#[derive(Clone)]
pub struct Ruhe {
    pub bau: u32,
    pub geraet: &'static str,
    pub lage: Transform3D,
}

pub(super) struct Ablegen {
    pub(super) ding: Gd<MeshInstance3D>,
    pub(super) start: Transform3D,
    pub(super) guertel: bool,
    /// Short enough to stay there until it is needed again.
    pub(super) bleibt: Option<String>,
    /// Back to its place, not to the belt.
    pub(super) ruhe: Option<Ruhe>,
    pub(super) zeit: f32,
}

pub(super) fn verkaufsware(w: Ware) -> &'static str {
    match w {
        Ware::Bier => "krug",
        Ware::Brot => "laib",
        Ware::Fisch | Ware::Salzfisch => "fisch",
        Ware::Werkzeug => "hammer",
        _ => warenbild(w),
    }
}

pub(super) fn am_gurt(name: &str) -> bool {
    matches!(
        name,
        "axt"
            | "hammer"
            | "kluepfel"
            | "stemmeisen"
            | "maischholz"
            | "saege"
            | "klobsaege"
            | "schmiedehammer"
            | "schere"
            | "sichel"
            | "schwert"
            | "keule"
            | "spiess"
            | "pilgerstab"
            | "hirtenstab"
            | "schneeschippe"
            | "mistgabel"
            | "angel"
            | "spaten"
            | "hacke"
            | "spitzhacke"
            | "flegel"
            | "kelle"
            | "besen"
            | "nudelholz"
            | "floete"
            | "fiedel"
            | "fiedelbogen"
            | "zange"
            | "schild"
            | "bogen"
            | "laterne"
            | "schieber"
            | "krug"
    )
}

/// On the knees for the weeds, a bed or a feast. Others only duck, look for ore or paint.
fn jaetet(m: &Mensch) -> bool {
    m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Feld(_) | Wirkung::Hofwerk(..) | Wirkung::Werkt(_) | Wirkung::Festbau(..))))
}
/// These stay in the belt. The rest is too long or too thick for it and would go through the skirt or an arm, or it belongs to a place.
const BLEIBT: [&str; 1] = ["hammer"];
/// In the belt behind the right hip, seen from the pelvis at rest: the head at the belt, the handle down along the thigh, flat against the body.
/// Measured against skin, skirt and swinging arms in all the ways of walking.
fn im_guertel(frau: bool) -> Transform3D {
    let (winkel, weit, kippt, schraeg): (f32, f32, f32, f32) = if frau { (1.309, 0.17, 0., 0.209) } else { (1.134, 0.17, 0.07, -0.436) };
    let aus = Vector3::new(-winkel.cos(), 0., -winkel.sin());
    let b = Basis::from_cols(aus, Vector3::UP, aus.cross(Vector3::UP)) * Basis::from_axis_angle(Vector3::BACK, kippt) * Basis::from_axis_angle(Vector3::RIGHT, schraeg);
    Transform3D::new(b, aus * weit + Vector3::UP * 0.06 - b * Vector3::UP * 0.27)
}
pub(super) fn verstauen(k: &mut Gd<Node3D>, aus: &mut Vec<Ablegen>, ding: &Gd<MeshInstance3D>, guertel: bool) {
    if !ding.is_visible() {
        return;
    }
    let Some(mesh) = ding.get_mesh() else { return };
    let mut alt = MeshInstance3D::new_alloc();
    alt.set_mesh(&mesh);
    sicht(&alt, 0., 65.);
    let start = k.get_global_transform().affine_inverse() * ding.get_global_transform();
    // What is not hung on the belt stays behind where it was let go.
    alt.set_as_top_level(!guertel);
    k.add_child(&alt);
    if guertel {
        alt.set_transform(start);
    } else {
        alt.set_global_transform(ding.get_global_transform());
    }
    aus.push(Ablegen { ding: alt, start, guertel, bleibt: None, ruhe: None, zeit: 0. });
}

/// Between the palms of two arms full.
pub(super) const ARMWEIT: f32 = 0.36;
pub(super) const IM_ARM: [&str; 18] =
    ["stein", "korn", "mehl", "korb_brot", "kohl", "hopfen", "salzfisch", "fass", "wolle", "eisen", "werkzeug", "waffen", "salz", "tuch", "wein", "kohle", "glaskiste", "erzkorb"];
/// What pulls the arms down: whoever carries it leans back and takes short steps.
pub(super) const SCHWER: [&str; 8] = ["stein", "eisen", "erzkorb", "salz", "salzfisch", "wein", "werkzeug", "brennholz"];
pub(super) fn flach_ein(v: Vector3) -> Vector3 {
    crate::formen::richtung(Vector3::new(v.x, 0., v.z), Vector3::BACK)
}
// Project the split grain onto the bark, whatever the trunk radius.
pub(super) fn kerbe(knoten: &mut Gd<Node3D>) -> Gd<MeshInstance3D> {
    let mut d = PackedByteArray::new();
    d.resize(128 * 64 * 4);
    for (i, p) in d.as_mut_slice().chunks_exact_mut(4).enumerate() {
        let x = (i % 128) as f32 / 63.5 - 1.;
        let y = (i / 128) as f32 / 31.5 - 1.3 - 0.03 * (x * 9.).sin();
        let k = 1. - x * x - 0.08 * (x * 53.).cos();
        // The axe comes down at a slant: a tall face in its own shade above, a narrow floor below.
        if y < -1.2 * k || y > 0.55 * k {
            continue;
        }
        let farbe = if y.abs() < k * 0.09 {
            [84, 52, 32, 255]
        } else if y < 0. {
            [178, 146, 100, 255]
        } else {
            [228, 192, 136, 255]
        };
        p.copy_from_slice(&farbe);
    }
    let mut bild = Image::create_from_data(128, 64, false, image::Format::RGBA8, &d).unwrap();
    bild.generate_mipmaps();
    // Split wood is far lighter than bark.
    crate::fleck::Sorte::neu(&ImageTexture::create_from_image(&bild).unwrap()).auf_rinde().lege(
        knoten,
        Transform3D::IDENTITY,
        Vector3::ONE,
        Color::from_rgb(3.4, 4.2, 5.4),
        0.61,
        1e4,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn geraetewechsel(
    f: &mut Figur,
    haelt: &str,
    holz: u8,
    c: &Clip,
    clip_neu: bool,
    uebernommen: bool,
    dt: f32,
    ruhe: &[Ruhe],
    werk: Option<u32>,
    bock: Option<Transform3D>,
    hin: Option<Transform3D>,
) {
    let wechsel = haelt != f.haelt;
    // Down on a bench, on the knees or on the ground the handle would go through what is below.
    if let Some((_, a)) = &mut f.am_guertel {
        let hoch = f.gestell.get_bone_global_pose(1).origin.y > 0.82 * f.gestell.get_bone_global_rest(1).origin.y;
        if a.is_visible() != hoch {
            a.set_visible(hoch);
        }
    }
    if f.wechselzeit >= 0.28 && f.nebenzeit >= 0.28 && f.ablegen.is_empty() && !clip_neu && !wechsel {
        return;
    }
    let geruest = f.knoten.get_global_transform();
    let guertel = Transform3D::new(Basis::IDENTITY, f.gestell.get_bone_global_rest(1).origin) * im_guertel(f.clip.starts_with("frau"));
    if wechsel {
        if am_gurt(&f.haelt) {
            verstauen(&mut f.knoten, &mut f.ablegen, &f.ding, true);
            if let Some(a) = f.ablegen.last_mut().filter(|_| BLEIBT.contains(&f.haelt.as_str())) {
                a.bleibt = Some(f.haelt.clone());
            }
            if let (Some(r), Some(a)) = (f.ruhe.take(), f.ablegen.last_mut())
                && r.lage.origin.distance_squared_to(geruest.origin) < 6.
            {
                (a.guertel, a.bleibt, a.ruhe) = (false, None, Some(r));
            }
        } else if let Some(lage) = hin.filter(|_| f.haelt == "stamm") {
            // From the shoulder down onto the trestle, where it stays.
            verstauen(&mut f.knoten, &mut f.ablegen, &f.ding, true);
            if let Some(a) = f.ablegen.last_mut() {
                (a.guertel, a.ruhe) = (false, Some(Ruhe { bau: 0, geraet: "", lage }));
            }
        } else if haelt.is_empty() && !uebernommen && f.hand.get_bone_name().to_string().ends_with("_ladung") {
            // Set down it goes over into the store, it does not blink out.
            verstauen(&mut f.knoten, &mut f.ablegen, &f.ding, false);
        }
        if am_gurt(haelt)
            && let Some((_, mut a)) = f.am_guertel.take()
        {
            a.queue_free();
        }
        f.erscheint = !haelt.is_empty() && !uebernommen;
        let nah = |r: &&Ruhe| r.lage.origin.distance_squared_to(geruest.origin);
        // First seen in the middle of the work it still is the one of this house.
        f.ruhe = ruhe.iter().filter(|r| r.geraet == haelt && nah(r) < if werk == Some(r.bau) { 16. } else { 2.6 }).min_by(|a, b| nah(a).total_cmp(&nah(b))).cloned();
        f.wechselzeit = 0.;
        haelt.clone_into(&mut f.haelt);
        if let Some(mesh) = (!haelt.is_empty()).then(|| geraet(haelt)).flatten() {
            f.ding.set_mesh(&mesh);
            f.ding.show();
        } else {
            f.ding.hide();
        }
    }
    if (clip_neu || wechsel) && !haelt.is_empty() && !c.knochen.is_empty() {
        let bleibt = !wechsel && f.wechselzeit >= 0.28 && f.hand.get_bone_name() == GString::from(&c.knochen);
        f.umgriff = bleibt.then(|| f.ding.get_transform());
        if bleibt {
            (f.wechselzeit, f.erscheint) = (0., false);
        }
    }
    if clip_neu || wechsel {
        if let Some(mut schnur) = f.ding.try_get_node_as::<Node>("Seil") {
            f.ding.remove_child(&schnur);
            schnur.queue_free();
        }
        if haelt == "angel" || f.clip.ends_with("_schoepfen") {
            let aufgabe = if f.clip.ends_with("_fang") {
                "fang"
            } else if haelt == "angel" {
                "angel"
            } else if haelt == "seilzug" {
                "krone"
            } else {
                "brunnen"
            };
            seil(&mut f.ding, aufgabe);
        }
        if !haelt.is_empty() && !c.knochen.is_empty() {
            f.hand.set_bone_name(&c.knochen);
        }
    }
    f.wechselzeit = (f.wechselzeit + dt).min(0.28);
    let u = f.wechselzeit / 0.28;
    let q = u * u * (3. - 2. * u);
    let am_knochen = f.gestell.get_bone_global_rest(1).affine_inverse() * guertel;
    let gurt = f.gestell.get_bone_global_pose(1) * am_knochen;
    f.ablegen.retain_mut(|a| {
        a.zeit += dt;
        let v = (a.zeit / 0.28).min(1.);
        if a.guertel {
            a.ding.set_transform(dazwischen(&a.start, &gurt, v * v * (3. - 2. * v)));
        } else if let Some(r) = &a.ruhe {
            a.ding.set_transform(dazwischen(&a.start, &(geruest.affine_inverse() * r.lage), v * v * (3. - 2. * v)));
        }
        let blende = if a.ruhe.is_some() {
            0.
        } else if a.bleibt.is_some() {
            0.
        } else if a.guertel {
            ((v - 0.64) / 0.36).clamp(0., 1.)
        } else {
            v
        };
        a.ding.set_transparency(blende.max(f.blende));
        if v >= 1. {
            if let Some(was) = a.bleibt.take().filter(|w| *w != f.haelt) {
                let mut an = BoneAttachment3D::new_alloc();
                f.gestell.add_child(&an);
                an.set_bone_idx(1);
                let mut ding = MeshInstance3D::new_alloc();
                if let Some(mesh) = a.ding.get_mesh() {
                    ding.set_mesh(&mesh);
                }
                sicht(&ding, 0., 45.);
                an.add_child(&ding);
                ding.set_transform(am_knochen);
                if let Some((_, mut alt)) = f.am_guertel.replace((was, an)) {
                    alt.queue_free();
                }
            }
            a.ding.queue_free();
        }
        v < 1.
    });
    if f.nebenzeit < 0.28 || clip_neu {
        f.nebenzeit = (f.nebenzeit + dt).min(0.28);
        let v = f.nebenzeit / 0.28;
        if let Some(z) = &c.zusatz {
            f.ding2.set_transparency((1. - v * 2.).max(f.blende));
            if am_gurt(&z.geraet) {
                let ziel = griff(z.ort, z.drehung);
                let hand = f.hand2.get_global_transform().affine_inverse();
                let lage = match f.haengt(&z.geraet) {
                    Some(ruecken) => wehrzeug::aussenrum(&(hand * ruecken), &ziel, v, hand.basis * geruest.basis.col_a()),
                    None => dazwischen(&(hand * geruest * gurt), &ziel, v * v * (3. - 2. * v)),
                };
                f.ding2.set_transform(lage);
            }
        }
        if let Some((_, d)) = &mut f.dritte {
            d.set_transparency((1. - v * 2.).max(f.blende));
        }
    }
    if haelt.is_empty() {
        return;
    }
    let mut ziel = griff(c.ort, c.drehung);
    // The goods of the store have their middle at their foot, the arms take hold at both sides: the bone is at the right hand.
    if c.knochen.ends_with("_ladung")
        && c.geraet != "stamm"
        && IM_ARM.contains(&haelt)
        && let Some(m) = f.ding.get_mesh()
    {
        let a = m.get_aabb();
        let mass = ((ARMWEIT + 0.006) / a.size.x).clamp(0.72, 1.12);
        ziel = ziel * Transform3D::new(Basis::from_scale(Vector3::splat(mass)), Vector3::new(ARMWEIT * 0.5, -(a.position.y + a.size.y * 0.36) * mass, 0.));
    }
    if matches!(c.geraet.as_str(), "apfel" | "muenze") {
        let mass = match haelt {
            "tuch" | "kohl" => 0.41,
            "fisch" => 0.68,
            "krug" => 0.82,
            _ => 1.,
        };
        // The customer faces the stall. Keep the handle on the same side.
        if c.geraet == "muenze" && haelt != "muenze" {
            ziel.basis = ziel.basis * Basis::from_axis_angle(Vector3::UP, std::f32::consts::PI);
        }
        ziel.basis *= mass;
    }
    if let ("stamm", Some((mass, mitte, hoch))) = (c.geraet.as_str(), auf_der_schulter(haelt)) {
        // Laid over: what was up points forward. A banner leans back, for everybody to see.
        let neig = if haelt == "tannenbaum" {
            // Butt first, and the top sweeps the snow.
            -1.84
        } else if haelt.starts_with("herrenbanner") || haelt.starts_with("fehdebrief") {
            -0.5
        } else {
            std::f32::consts::FRAC_PI_2
        };
        // A sheaf is narrow where it is tied, and there the hand takes it: so it lies aslant, the ears outwards.
        let (quer, schraeg) = if haelt == "korn" { (-0.035, -0.35) } else { (0.045, 0.) };
        let b = Basis::from_axis_angle(Vector3::UP, schraeg) * Basis::from_axis_angle(Vector3::RIGHT, neig) * mass;
        ziel = ziel * Transform3D::new(b, Vector3::new(quer, hoch, 0.) - b * Vector3::UP * mitte);
    }
    if matches!(haelt, "spiess" | "mistgabel") && c.geraet == "schwert" {
        ziel.origin -= ziel.basis * Vector3::UP * 0.7435;
    }
    if haelt == "stamm" {
        // A thick one lies on the same shoulder: its underside stays where it is.
        use crate::haeuser::{STAMMDICK, STAMMITTE, holzart, holzdick};
        let dick = holzdick(holz);
        let halt = STAMMITTE - Vector3::UP * STAMMDICK;
        ziel = ziel * Transform3D::new(Basis::from_scale(Vector3::new(dick, dick, 1.)), halt - halt * Vector3::new(dick, dick, 1.));
        if wechsel || clip_neu {
            f.ding.set_instance_shader_parameter("holz", &holzart(holz).to_variant());
        }
    }
    if let Some(start) = f.umgriff.filter(|_| u < 1.) {
        f.ding.set_transform(dazwischen(&start, &ziel, q));
        f.ding.set_transparency(f.blende);
    } else if let Some(ab) = f.ruhe.as_ref().map(|r| r.lage).or(bock).filter(|_| u < 1.) {
        let start = f.hand.get_global_transform().affine_inverse() * ab;
        f.ding.set_transform(dazwischen(&start, &ziel, q));
        f.ding.set_transparency(f.blende);
    } else if am_gurt(haelt) && u < 1. {
        let start = f.hand.get_global_transform().affine_inverse() * geruest * gurt;
        f.ding.set_transform(dazwischen(&start, &ziel, q));
        f.ding.set_transparency((1. - u * 3.).max(0.));
    } else {
        f.ding.set_transform(ziel);
        // It comes out of the store or the bag while the hands close on it.
        f.ding.set_transparency(if f.erscheint { 1. - ((u - 0.15) / 0.7).clamp(0., 1.) } else { 0. }.max(f.blende));
    }
}
pub fn seil<T: Inherits<Node>>(halter: &mut Gd<T>, aufgabe: &str) {
    if let (Some(mesh), Some(script)) = (geraet("strick"), lade::<GDScript>("res://leute/seil.gd")) {
        let mut seil = MeshInstance3D::new_alloc();
        seil.set_mesh(&mesh);
        seil.set_name("Seil");
        seil.set_script(&script);
        seil.set("gruppe", &StringName::from(aufgabe).to_variant());
        if aufgabe == "angel" {
            seil.set("kork", &geraet("schwimmer").to_variant());
        }
        sicht(&seil, 0., 45.);
        halter.upcast_mut::<Node>().add_child(&seil);
    }
}
/// Size, middle and height above the log's axis of what lies on a shoulder.
pub(super) fn auf_der_schulter(was: &str) -> Option<(f32, f32, f32)> {
    match was {
        "fass" => Some((0.88, 0.226, -0.085)),
        "mehl" => Some((0.92, 0.20, -0.09)),
        "korn" => Some((0.98, 0.185, -0.07)),
        "girlande" | "tannengirlande" => Some((1., 0., -0.1)),
        "leiter" => Some((1., 1.75, 0.02)),
        "tannenbaum" => Some((1., 0.95, 0.02)),
        x if x.starts_with("herrenbanner") => Some((1., 1.05, 0.02)),
        x if x.starts_with("fehdebrief") => Some((1., 0.9, 0.02)),
        _ => None,
    }
}
pub(super) fn griff(o: [f32; 3], q: [f32; 4]) -> Transform3D {
    Transform3D::new(Basis::from_quaternion(Quaternion::new(q[0], q[1], q[2], q[3])), Vector3::new(o[0], o[1], o[2]))
}
/// Is there water in the two buckets he carries or has beside him? At the crank each round fills one, and they go home full.
fn eimerwasser(m: &Mensch) -> [bool; 2] {
    let holt = || m.plan.iter().any(|t| matches!(t, Tun::Tu(Haltung::Kurbeln, ..)));
    match m.haltung {
        Haltung::Kurbeln => [1., 2.].map(|n| m.seit > n * regeln::brunnen::UMLAUF - 0.2),
        _ => [!m.guss && !holt(); 2],
    }
}
impl Figur {
    /// Whoever has a bow in the hand has a string on it, and the arrow takes it along.
    pub(super) fn spanne(&mut self, bogen: bool, schiesst: bool) {
        if !bogen {
            self.sehne.iter_mut().for_each(|s| s.sichtbar(false));
            return;
        }
        let nocke = self.ding.is_visible().then(|| self.ding2.get_global_transform().affine_inverse() * self.ding.get_global_transform().origin);
        let s = self.sehne.get_or_insert_with(|| crate::sehne::Sehne::an(&mut self.ding2));
        s.sichtbar(true);
        s.zeige(nocke, if schiesst { self.seit - LOSLASSEN } else { -1. });
    }
    /// The other hand, the iron in the tongs and the loaves on the peel.
    pub(super) fn zweite_hand(&mut self, m: &Mensch, welt: &Welt, c: &Clip, clip_neu: bool, haelt: &str, bauernwehr: bool) {
        if clip_neu {
            let fest = crate::festplatz::zur_hand(welt, m);
            let leer = fest == Some("");
            // No clod of earth on the lake, and what is planted is a tree of the wood, see setzling.rs.
            self.ding2.set_visible(
                c.zusatz.is_some() && !leer && !matches!(m.haltung, Haltung::Eishacken | Haltung::Saegen | Haltung::Setzen) && (m.haltung != Haltung::Jaeten || jaetet(m)),
            );
            if let Some((h, d)) = &mut self.dritte {
                d.set_visible(c.dritter.is_some() && !leer);
                if let Some(z) = &c.dritter {
                    h.set_bone_name(&z.knochen);
                    if let Some(x) = geraet(&z.geraet) {
                        d.set_mesh(&x);
                    }
                    d.set_transform(griff(z.ort, z.drehung));
                }
            }
            if let Some(z) = c.dritter.as_ref().filter(|_| self.dritte.is_none() && !leer) {
                let mut h = BoneAttachment3D::new_alloc();
                self.gestell.add_child(&h);
                h.set_bone_name(&z.knochen);
                let mut d = MeshInstance3D::new_alloc();
                if let Some(x) = geraet(&z.geraet) {
                    d.set_mesh(&x);
                }
                d.set_transform(griff(z.ort, z.drehung));
                sicht(&d, 0., 60.);
                h.add_child(&d);
                self.dritte = Some((h, d));
            }
            if let Some(z) = &c.zusatz {
                self.hand2.set_bone_name(&z.knochen);
                let am_stein = welt.kirche().filter(|b| z.geraet == "werkbalken" && b.drin(m.ort, 3.));
                if am_stein.is_some_and(|b| regeln::kirche::BANKEISEN.iter().any(|p| regeln::abstand(b.welt(p.0), m.ort) < 0.5)) {
                    self.ding2.set_visible(false);
                }
                // Out of a ripe bed comes the cabbage, not the weed.
                let reif = |id: u32| welt.bau(id).is_some_and(|b| b.reif > 0 && b.art == Art::Wohnhaus);
                let ernte = z.geraet == "kraut" && matches!(m.plan.front(), Some(Tun::Tu(_, _, Wirkung::Feld(id))) if reif(*id));
                let alt = match z.geraet.as_str() {
                    "schild" if matches!(m.rolle, Rolle::Raeuber(_)) => geraet("schild_alt"),
                    "schild" if bauernwehr => geraet("fassdeckel"),
                    // Not beer but coarse salt comes off this ladle.
                    "bierstrahl" if m.arbeit.and_then(|id| welt.bau(id)).is_some_and(|b| b.art == Art::Salzerei) => geraet("salzprise"),
                    // At the church it is stone they dress. In the lodge it lies on the bench.
                    "werkbalken" => am_stein.map(|_| "werkstein").and_then(geraet),
                    _ if ernte => geraet("kohl_hand"),
                    // After the harvest it is ears that are gathered.
                    "kraut" if m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Hofwerk(_, regeln::tenne::Griff::Lies)))) => geraet("garbe"),
                    "kraut" => fest.filter(|x| !x.is_empty()).and_then(geraet),
                    _ => None,
                };
                if let Some(x) = alt.or_else(|| geraet(&z.geraet)) {
                    self.ding2.set_mesh(&x);
                }
                self.ding2.set_transform(griff(z.ort, z.drehung));
            }
        }
        if c.zusatz.as_ref().is_some_and(|z| z.geraet == "eimer") {
            let voll = eimerwasser(m);
            for (d, voll) in [Some(&mut self.ding2), self.dritte.as_mut().map(|d| &mut d.1)].into_iter().zip(voll) {
                let (Some(d), Some(x)) = (d, geraet(if voll { "eimer_voll" } else { "eimer" })) else { continue };
                if d.get_mesh().is_none_or(|n| n.instance_id() != x.instance_id()) {
                    d.set_mesh(&x);
                }
            }
        }
        // In the tongs the iron changes its shape under the hammer and its colour in the trough.
        if let Some((form, hitze)) = eisen(m)
            && let Some(x) = geraet(form)
            && let Some((_, d)) = &mut self.dritte
        {
            if d.get_mesh().is_none_or(|n| n.instance_id() != x.instance_id()) {
                d.set_mesh(&x);
            }
            d.set_instance_shader_parameter("hitze", &hitze.to_variant());
            // Its own bone goes the straight way from one clip into the next, while the tongs swing round with the arm:
            // so it hangs on their hand, between the jaws, and only turns with its bone.
            if let (Some(z), Some(e), Some((h, d))) = (&c.zusatz, &c.dritter, &mut self.dritte) {
                let lage = |i: &str| self.gestell.get_bone_global_pose(self.gestell.find_bone(i)).basis;
                h.set_bone_name(&z.knochen);
                d.set_transform(Transform3D::new(lage(&z.knochen).inverse() * lage(&e.knochen), self.ding2.get_transform() * Vector3::new(0., 0., 0.454)));
            }
        }
        // The dough stays in the oven, the loaves come out of it.
        if haelt == "schieber" && c.dauer > 0. {
            let last = auf_dem_schieber(m, self.seit);
            self.ding2.set_visible(last.is_some());
            if let Some(x) = last.filter(|_| self.frisch || clip_neu || self.seit < 2.1).and_then(geraet) {
                self.ding2.set_mesh(&x);
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn greife(&mut self, m: &Mensch, welt: &Welt, haeuser: &Haeuser, haelt: &str, c: &Clip, clip_neu: bool, uebernommen: bool, blick: f32, dt: f32, ruhe: &[Ruhe]) {
        // While it is being lifted the trunk still belongs to the pile.
        let holz = match m.plan.front() {
            Some(Tun::Tu(Haltung::Heben, _, Wirkung::Nimm(Stelle::Ding(id), ..))) if m.traegt.is_none() => welt.dinge.iter().find(|d| d.id == *id).map_or(0, |d| d.holz),
            Some(Tun::Tu(Haltung::Heben, _, Wirkung::Nimm(Stelle::Bau(id), ..))) if m.traegt.is_none() => {
                welt.bau(*id).and_then(|b| b.hoelzer.get((b.lager[Ware::Stamm] as usize).wrapping_sub(1))).copied().unwrap_or(0)
            }
            _ => m.holz,
        };
        // Boards that still lie on the trestle go up from there.
        let bock = vom_bock(m, welt).map(|d| {
            let ort = Vector3::new(d.ort[0], crate::haeuser::unterm_bock(welt, &haeuser.alle, d.ort) + d.hoch + 0.05, d.ort[1]);
            let b = Basis::from_axis_angle(Vector3::UP, blick);
            Transform3D::new(b, ort + b * Vector3::new(0., 0., 0.22))
        });
        let gestell = am_gestell(m, welt, haeuser);
        let bock = bock.or(gestell.filter(|_| m.haltung == Haltung::Heben).map(|g| g.0));
        let hin = gestell.filter(|_| noch(m, Haltung::Ablegen) == 0).map(|g| g.1);
        geraetewechsel(self, haelt, holz, c, clip_neu, uebernommen, dt, ruhe, m.arbeit, bock, hin);
        // The blade turns over into the grip of the next clip, and the loaves with it.
        if haelt == "schieber" {
            self.ding2.set_transform(self.ding.get_transform());
        }
    }
    /// The fleece grows beside whoever shears.
    pub(super) fn ballen(&mut self, m: &Mensch) {
        if m.haltung == Haltung::Scheren {
            if self.ballen.is_none()
                && let Some(mesh) = geraet("wolle")
            {
                let mut o = MeshInstance3D::new_alloc();
                o.set_mesh(&mesh);
                o.set_position(Vector3::new(0.62, 0., 0.12));
                self.knoten.add_child(&o);
                self.ballen = Some(o);
            }
            if let Some(o) = &mut self.ballen {
                let da = (m.seit / 14.).clamp(0., 1.);
                o.set_scale(Vector3::ONE * (0.3 + 0.7 * da.sqrt()));
            }
        } else if let Some(mut o) = self.ballen.take() {
            o.queue_free();
        }
    }
}
