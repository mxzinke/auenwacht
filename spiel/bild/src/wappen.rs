//! The arms of the other lords and the signs of a troop, as Godot shows them: on the sheets and on every cloth in the wind.
//! What they look like is worked out in zimmerei/src/heraldik.rs, here each is painted once and kept.
use crate::formen::Stoffe;
use crate::merk::{Merk, Merken as _};
use godot::classes::*;
use godot::prelude::*;
use std::collections::HashMap;
use zimmerei::heraldik::{BEHANG, BLAU, FAHNE, Rottenzeichen, TUECHER as TUECHER_FARBEN, Tuchbild, Wappen, schild as schildbild, tuch, zeichen as zeichenbild};

/// More lords than this no valley has.
pub const HERREN: usize = 4;
/// The kinds of troops of our own, behind the two cloths of each lord.
const UNSERE: [Rottenzeichen; 4] = [Rottenzeichen::Wache, Rottenzeichen::Spiess, Rottenzeichen::Bogen, Rottenzeichen::Landsturm];
/// Points along each side of a painted cloth.
const FEIN: usize = 192;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Bild {
    Schild(Wappen),
    Zeichen(Rottenzeichen),
}
thread_local! {
    static BILDER: Merk<HashMap<(Bild, bool), Gd<Texture2D>>> = Merk::default();
    static TUECHER: Merk<Option<([Wappen; HERREN], Gd<Texture2DArray>)>> = const { Merk::neu(None) };
}
/// When the game ends.
pub fn vergiss() {
    BILDER.take();
    TUECHER.take();
    FAHNENSTOFF.take();
}
fn malerei(n: usize, punkte: &[u8]) -> Option<Gd<Image>> {
    let mut b = Image::create_from_data(n as i32, n as i32, false, image::Format::RGBA8, &PackedByteArray::from(punkte))?;
    b.generate_mipmaps();
    Some(b)
}
fn gemalt(was: Bild, px: f32) -> Option<Gd<Texture2D>> {
    // Up to the size of a line of text the plain drawing, twice as fine for screens with small points.
    let klein = px <= 28.;
    if let Some(da) = BILDER.with_borrow(|b| b.get(&(was, klein)).cloned()) {
        return Some(da);
    }
    let n = if klein { 48 } else { 160 };
    let punkte = match was {
        Bild::Schild(w) => schildbild(&w, n),
        Bild::Zeichen(z) => zeichenbild(z, n),
    };
    let t = ImageTexture::create_from_image(&malerei(n, &punkte)?)?.upcast::<Texture2D>();
    BILDER.with_borrow_mut(|b| b.insert((was, klein), t.clone()));
    Some(t)
}
/// The arms of whoever owns a territory, 2 is the first lord. Nobody and we ourselves have none here.
pub fn des_besitzers(welt: &regeln::Welt, besitzer: regeln::orte::Besitzer) -> Option<Wappen> {
    let nr = besitzer.checked_sub(2)?;
    Some(welt.herrschaft(nr).map_or(vorgabe(nr), |h| von(&h.wappen)))
}
/// Of whoever asks us for something. The three old lords have theirs among the pictures.
pub fn von_herrn(welt: &regeln::Welt, h: regeln::herren::Herr) -> Option<Wappen> {
    welt.herrschaft(h as u8).map(|h| von(&h.wappen))
}
/// As long as nobody has said what a lord wears.
fn vorgabe(nr: u8) -> Wappen {
    Wappen { figur: nr % 8, teilung: 0, tuch: [nr % 6, 5] }
}
/// The colour of everybody on the map, by the number in `Land::besitzer`: nobody, our blue, then the first cloth of each lord.
pub fn farben(welt: &regeln::Welt) -> Vec<[u8; 3]> {
    let herren = welt.land.orte.sitze.iter().map(|s| s.besitzer).max().unwrap_or(0);
    (0..=herren).map(|b| des_besitzers(welt, b).map_or(BLAU, |w| TUECHER_FARBEN[w.tuch[0] as usize % TUECHER_FARBEN.len()])).collect()
}
/// The shield of a lord, for a place `px` wide.
pub fn schild(w: Wappen, px: f32) -> Option<Gd<Texture2D>> {
    gemalt(Bild::Schild(w), px)
}
/// What kind of troop, or what it is doing.
pub fn zeichen(z: Rottenzeichen, px: f32) -> Option<Gd<Texture2D>> {
    gemalt(Bild::Zeichen(z), px)
}
/// The layer with the flag of a lord, the one with his long cloth, and the one with the sign of our own troops.
pub fn fahne(nr: u8) -> u8 {
    nr % HERREN as u8 * 2
}
pub fn behang(nr: u8) -> u8 {
    fahne(nr) + 1
}
pub fn eigene(z: Rottenzeichen) -> u8 {
    (HERREN * 2 + UNSERE.iter().position(|u| *u == z).unwrap_or(0)) as u8
}
/// The arms of the rules as the painter knows them.
pub fn von(w: &regeln::herrschaft::wesen::Wappen) -> Wappen {
    Wappen { figur: w.figur as u8, teilung: w.teilung as u8, tuch: w.tuch }
}
/// The first colour of a lord, as his flag has it now: 0 red to 5 white.
pub fn farbe(nr: u8) -> u8 {
    TUECHER.with_borrow(|t| t.as_ref().map_or(nr, |t| t.0[nr as usize % HERREN].tuch[0]))
}
/// Paints all cloths of this valley. Costs nothing as long as the lords are the same.
pub fn tuecher(herren: &[Wappen]) -> Option<Gd<Texture2DArray>> {
    let wer: [Wappen; HERREN] = std::array::from_fn(|i| herren.get(i).copied().unwrap_or(vorgabe(i as u8)));
    if let Some(da) = TUECHER.with_borrow(|t| t.as_ref().filter(|t| t.0 == wer).map(|t| t.1.clone())) {
        return Some(da);
    }
    let was: Vec<_> = wer.iter().flat_map(|w| [(Tuchbild::Herr(*w), &FAHNE), (Tuchbild::Herr(*w), &BEHANG)]).chain(UNSERE.map(|z| (Tuchbild::Wir(z), &FAHNE))).collect();
    let gemalt: Vec<Vec<u8>> = std::thread::scope(|s| {
        let v: Vec<_> = was.iter().map(|(b, bahn)| s.spawn(move || tuch(b, bahn, FEIN))).collect();
        v.into_iter().map(|f| f.join().unwrap_or_else(|_| vec![128; FEIN * FEIN * 4])).collect()
    });
    let bilder: Array<Gd<Image>> = gemalt.iter().filter_map(|p| malerei(FEIN, p)).collect();
    let mut lagen = Texture2DArray::new_gd();
    if lagen.create_from_images(&bilder) != godot::global::Error::OK {
        return None;
    }
    BILDER.with_borrow_mut(|b| {
        b.retain(|(bild, _), _| match bild {
            Bild::Schild(w) => wer.contains(w),
            Bild::Zeichen(_) => true,
        })
    });
    TUECHER.set(Some((wer, lagen.clone())));
    Some(lagen)
}
/// From now on the flags of this valley show these arms.
pub fn aufziehen(herren: &[Wappen], stoffe: &Stoffe) {
    if let Some(t) = tuecher(herren) {
        stoffe.wappentuch(&t);
        FAHNENSTOFF.with_borrow(|s| {
            if let Some(mut s) = s.clone() {
                s.set_shader_parameter("wappentuch", &t.to_variant());
            }
        });
    }
}
/// For whoever hangs one up before anybody has said whose.
pub fn aufziehen_wenn_leer(stoffe: &Stoffe) {
    if TUECHER.with_borrow(|t| t.is_none()) {
        aufziehen(&[], stoffe);
    }
}
thread_local!(static FAHNENSTOFF: Merk<Option<Gd<ShaderMaterial>>> = const { Merk::neu(None) });
/// What the little flags of guards and troops are made of.
pub fn fahnenstoff() -> Gd<ShaderMaterial> {
    if let Some(s) = FAHNENSTOFF.with_borrow(Clone::clone) {
        return s;
    }
    let mut s = ShaderMaterial::new_gd();
    s.set_shader(&load::<Shader>("res://shader/wimpel.gdshader"));
    // Whatever hangs already, so that a late first flag does not forget whose valley this is.
    if let Some(t) = TUECHER.with_borrow(|t| t.as_ref().map(|t| t.1.clone())).or_else(|| tuecher(&[])) {
        s.set_shader_parameter("wappentuch", &t.to_variant());
    }
    FAHNENSTOFF.set(Some(s.clone()));
    s
}
/// The flag of a troop on a pole a head higher than its men: `lage` is the layer painted on it.
pub fn rottenfahne(lage: u8) -> Gd<Node3D> {
    const LANG: f32 = 0.9;
    const HOCH: f32 = 0.56;
    const OBEN: f32 = 2.72;
    let mut knoten = Node3D::new_alloc();
    let holz = |c: Color| {
        let mut m = StandardMaterial3D::new_gd();
        m.set_albedo(c);
        m.set_roughness(0.9);
        m
    };
    let mut stock = CylinderMesh::new_gd();
    (stock.set_top_radius(0.019), stock.set_bottom_radius(0.026), stock.set_height(OBEN + 0.25));
    stock.set_radial_segments(8);
    stock.set_material(&holz(Color::from_rgb(0.42, 0.27, 0.15)));
    let mut spitze = CylinderMesh::new_gd();
    (spitze.set_top_radius(0.), spitze.set_bottom_radius(0.045), spitze.set_height(0.17));
    spitze.set_radial_segments(8);
    spitze.set_material(&holz(Color::from_rgb(0.86, 0.62, 0.2)));
    for (m, y) in [(stock.upcast::<Mesh>(), OBEN / 2. - 0.09), (spitze.upcast(), OBEN + 0.12)] {
        let mut k = MeshInstance3D::new_alloc();
        k.set_mesh(&m);
        k.set_position(Vector3::UP * y);
        knoten.add_child(&k);
    }
    // In u the mark for the wind, see fahne.gdshaderinc: ninety centimetres of one colour. In v the layer.
    let mut form = SurfaceTool::new_gd();
    form.begin(mesh::PrimitiveType::TRIANGLES);
    let (n, m) = (12, 3);
    let v_lage = 10. * (lage as f32 + 1.) + 1.;
    for i in 0..n {
        for j in 0..m {
            let (a, b, c, d) = (i as f32 / n as f32, (i + 1) as f32 / n as f32, j as f32 / m as f32, (j + 1) as f32 / m as f32);
            for (u, v) in [(a, c), (b, c), (b, d), (a, c), (b, d), (a, d)] {
                form.set_color(Color::WHITE);
                form.set_uv(Vector2::new(32. + 4. * 38. + u.min(0.999), v_lage + v));
                form.set_normal(Vector3::BACK);
                form.add_vertex(Vector3::new(LANG * u, OBEN - HOCH * v, 0.));
            }
        }
    }
    let mut tuch = MeshInstance3D::new_alloc();
    if let Some(m) = form.commit() {
        tuch.set_mesh(&m);
    }
    tuch.set_material_override(&fahnenstoff());
    // The wind carries it round the pole.
    tuch.set_custom_aabb(Aabb::new(Vector3::new(-1., 0.9, -1.), Vector3::new(2., 2.2, 2.)));
    tuch.set_name("Tuch");
    knoten.add_child(&tuch);
    knoten
}
