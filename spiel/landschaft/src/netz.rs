use godot::classes::{
    ArrayMesh, ShaderMaterial,
    mesh::{ArrayCustomFormat, ArrayFormat, ArrayType as A, PrimitiveType},
};
use godot::prelude::*;

/// In the alpha of a tree: no wind, and it never ducks out of the way, see baum.gdshaderinc.
const STEIF: f32 = 0.95;
/// And that of a bare bough with its twigs, whatever the kind.
const AST: f32 = 0.71;

#[derive(Default)]
pub struct Netz {
    orte: Vec<Vector3>,
    normalen: Vec<Vector3>,
    farben: Vec<Color>,
    uv: Vec<Vector2>,
    /// Corner of a card that turns to the eye, in metres. A bough keeps its number and its root here.
    ecken: Vec<Vector2>,
    /// Where a point goes as the eye comes closer, see `wandel`. Empty for whatever keeps its form.
    ziele: Vec<Vector4>,
    kanten: Vec<i32>,
}
/// Over which distance a form unfolds: into the leaves seen from close by, or into the boughs seen from the middle.
#[derive(Clone, Copy, PartialEq)]
pub enum Stelle {
    Nah = 1,
    Fern = 3,
    /// Not from closer by but from much further off: a few pieces grow over the places of the others.
    Weit = 5,
    /// The same once more, from across the land.
    Weiter = 9,
}
impl Netz {
    pub fn punkt(&mut self, p: Vector3, n: Vector3, c: Color, uv: Vector2) -> i32 {
        self.ecke(p, n, c, uv, Vector2::ZERO)
    }
    pub fn ecke(&mut self, p: Vector3, n: Vector3, c: Color, uv: Vector2, ecke: Vector2) -> i32 {
        self.orte.push(p);
        self.normalen.push(n);
        self.farben.push(c);
        self.uv.push(uv);
        self.ecken.push(ecke);
        self.orte.len() as i32 - 1
    }
    /// `self` as it looks from further off, `nah` the same points from closer by: the shader takes one over into the other.
    /// `doppelt`: from afar it lies exactly under another piece, so there it is not drawn at all.
    pub fn wandel(&mut self, fern: &Self, nah: &Self, wo: Stelle, doppelt: bool) {
        assert_eq!(fern.kanten, nah.kanten);
        let ab = self.orte.len();
        self.ziele.resize(ab, Vector4::ZERO);
        for (i, (&p, &q)) in fern.orte.iter().zip(&nah.orte).enumerate() {
            let heller = (nah.farben[i].g / fern.farben[i].g - 1.).clamp(-0.5, 0.5);
            let w = (wo as i32 as f32 + heller) * if doppelt { -1. } else { 1. };
            self.ziele.push(Vector4::new(q.x - p.x, q.y - p.y, q.z - p.z, w));
        }
        self.kanten.extend(fern.kanten.iter().map(|k| k + ab as i32));
        self.orte.extend(&fern.orte);
        self.normalen.extend(&fern.normalen);
        self.farben.extend(&fern.farben);
        self.uv.extend(&fern.uv);
        self.ecken.extend(&fern.ecken);
    }
    /// These cards as they are, and from very far off gone: another one has grown over their place.
    pub fn weicht(&mut self, was: &Self, wo: Stelle) {
        self.wandel(was, was, wo, true);
    }
    pub fn dreieck(&mut self, a: i32, b: i32, c: i32) {
        self.kanten.extend([a, b, c]);
    }
    pub fn viereck(&mut self, a: i32, b: i32, c: i32, d: i32) {
        self.kanten.extend([a, b, c, a, c, d]);
    }
    pub fn punkte(&self) -> usize {
        self.orte.len()
    }
    /// All from this point on is one bough: it goes with the leaves in the wind, and when the axe takes it off it falls in one piece.
    /// `los`: its number, 0 to 1, `hoch`: where it grows from the trunk.
    pub fn ein_ast(&mut self, punkt: usize, los: f32, hoch: f32) {
        self.deckung_ab(punkt, AST);
        self.ecken[punkt..].fill(Vector2::new(10. + los, hoch));
    }
    pub fn deckung_ab(&mut self, punkt: usize, a: f32) {
        self.farben.iter_mut().skip(punkt).for_each(|f| f.a = a);
    }
    /// These corners alone, and what is drawn between them.
    pub fn nur(self, wer: std::ops::Range<usize>) -> Self {
        let ab = wer.start as i32;
        Self {
            kanten: self.kanten.chunks_exact(3).filter(|k| wer.contains(&(k[0] as usize))).flatten().map(|k| k - ab).collect(),
            orte: self.orte[wer.clone()].to_vec(),
            normalen: self.normalen[wer.clone()].to_vec(),
            farben: self.farben[wer.clone()].to_vec(),
            uv: self.uv[wer.clone()].to_vec(),
            ecken: self.ecken[wer].to_vec(),
            ziele: vec![],
        }
    }
    #[cfg(test)]
    pub fn beginnt_mit(&self, b: &Self) -> bool {
        self.orte.starts_with(&b.orte) && self.farben.starts_with(&b.farben) && self.uv.starts_with(&b.uv) && self.ecken.starts_with(&b.ecken)
    }
    /// The leaves and the boughs of conifers as the shader has them, once `nach` lies behind it: where each corner is, and how far it stands out
    /// to the side. Bare boughs do not count, their forks are thinner than a point by then.
    #[cfg(test)]
    pub fn karten(&self, nach: Option<Stelle>) -> Vec<[i32; 5]> {
        let mut aus = vec![];
        for (i, (p, e)) in self.orte.iter().zip(&self.ecken).enumerate().filter(|(_, (_, e))| **e != Vector2::ZERO) {
            if self.farben[i].a == AST {
                continue;
            }
            let z = self.ziele.get(i).copied().unwrap_or_default();
            let wo = nach.filter(|&s| (z.w.abs() - s as i32 as f32).abs() < 0.6);
            if wo.is_some() && z.w < 0. {
                continue;
            }
            let q = if wo.is_some() { *p + Vector3::new(z.x, z.y, z.z) } else { *p };
            let k = match wo {
                Some(Stelle::Weit) if e.x < 9. => crate::form::GROSS,
                Some(Stelle::Weiter) if e.x < 9. => crate::form::RIESIG,
                _ => 1.,
            };
            aus.push([q.x, q.y, q.z, e.x * k, e.y * k].map(|v| (v * 1000.).round() as i32));
        }
        aus.sort();
        aus
    }
    #[cfg(test)]
    pub fn dreiecke(&self) -> usize {
        self.kanten.len() / 3
    }
    /// The boughs alone, on their own scale and stiff: whatever is tied to them must not be left behind by the wind.
    pub fn zweige(&self, r: f32, hoch: f32, dreh: f32, hell: f32) -> Self {
        let mut n = Self { kanten: self.kanten.chunks(3).filter(|k| self.uv[k[0] as usize].x > 0.).flatten().copied().collect(), ..Default::default() };
        n.orte = self.orte.iter().map(|&p| (p * Vector3::new(r, hoch, r)).rotated(Vector3::UP, dreh)).collect();
        n.normalen = self.normalen.iter().map(|&v| v.rotated(Vector3::UP, dreh)).collect();
        n.farben = self.farben.iter().map(|&c| Color::from_rgba(c.r * hell, c.g * hell, c.b * hell, STEIF)).collect();
        n.uv = self.uv.clone();
        n.ecken = self.ecken.iter().map(|&e| if e.x > 9. { Vector2::new(e.x, e.y * hoch) } else { e * hoch }).collect();
        n
    }
    pub fn dazu(&mut self, b: Self) {
        let ab = self.orte.len() as i32;
        if !b.ziele.is_empty() {
            self.ziele.resize(self.orte.len(), Vector4::ZERO);
            self.ziele.extend(&b.ziele);
        }
        self.kanten.extend(b.kanten.iter().map(|k| k + ab));
        self.orte.extend(b.orte);
        self.normalen.extend(b.normalen);
        self.farben.extend(b.farben);
        self.uv.extend(b.uv);
        self.ecken.extend(b.ecken);
    }
    pub fn kanten(&self) -> usize {
        self.kanten.len()
    }
    /// Only the order in which the cards from `ab` on are painted: what is high up first, what hides in the middle (`ab` to `innen`) last.
    /// The eye looks down on a wood, so the chip then finds most of what is behind already covered.
    pub fn von_oben(&mut self, ab: usize, innen: usize) {
        self.kanten[ab..].rotate_left(innen - ab);
        let ende = self.kanten.len() - (innen - ab);
        let mut karten: Vec<[i32; 6]> = self.kanten[ab..ende].chunks_exact(6).map(|k| k.try_into().unwrap()).collect();
        karten.sort_by(|a, b| self.orte[b[0] as usize].y.total_cmp(&self.orte[a[0] as usize].y));
        self.kanten.splice(ab..ende, karten.into_iter().flatten());
    }
    /// Boxes around all of it, one for every square of that many metres that has any.
    pub fn kaesten(&self, feld: f32) -> Vec<Aabb> {
        let mut k = std::collections::BTreeMap::<_, Aabb>::new();
        for d in self.kanten.chunks_exact(3) {
            let e = [0, 1, 2].map(|i| self.orte[d[i] as usize]);
            let m = (e[0] + e[1] + e[2]) / (3. * feld);
            let b = k.entry((m.x.floor() as i32, m.z.floor() as i32)).or_insert(Aabb::new(e[0], Vector3::ZERO));
            *b = b.expand(e[0]).expand(e[1]).expand(e[2]);
        }
        k.into_values().collect()
    }
    pub fn leer(&self) -> bool {
        self.kanten.is_empty()
    }
    pub fn fertig(&self, stoff: &Gd<ShaderMaterial>) -> Gd<ArrayMesh> {
        let mut daten = VarArray::new();
        daten.resize(A::MAX.ord() as usize, &Variant::nil());
        for (art, werte) in [
            (A::VERTEX, PackedVector3Array::from(self.orte.as_slice()).to_variant()),
            (A::NORMAL, PackedVector3Array::from(self.normalen.as_slice()).to_variant()),
            (A::COLOR, PackedColorArray::from(self.farben.as_slice()).to_variant()),
            (A::TEX_UV, PackedVector2Array::from(self.uv.as_slice()).to_variant()),
            (A::INDEX, PackedInt32Array::from(self.kanten.as_slice()).to_variant()),
        ] {
            daten.set(art.ord() as usize, &werte);
        }
        if self.ecken.iter().any(|e| *e != Vector2::ZERO) {
            daten.set(A::TEX_UV2.ord() as usize, &PackedVector2Array::from(self.ecken.as_slice()).to_variant());
        }
        let mut m = ArrayMesh::new_gd();
        if self.ziele.is_empty() {
            m.add_surface_from_arrays(PrimitiveType::TRIANGLES, &daten);
        } else {
            let mut ziele: Vec<f32> = self.ziele.iter().flat_map(|z| [z.x, z.y, z.z, z.w]).collect();
            ziele.resize(self.orte.len() * 4, 0.);
            daten.set(A::CUSTOM0.ord() as usize, &PackedFloat32Array::from(ziele).to_variant());
            let art = ArrayFormat::from_ord((ArrayCustomFormat::RGBA_FLOAT.ord() as u64) << ArrayFormat::CUSTOM0_SHIFT.ord());
            m.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &daten).flags(art).done();
        }
        m.surface_set_material(0, stoff);
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kaesten_umschliessen_alles_und_nicht_mehr() {
        let mut n = Netz::default();
        for x in [0., 30.] {
            let i = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]].map(|e| n.punkt(Vector3::new(x + e[0], 0., e[1]), Vector3::UP, Color::WHITE, Vector2::ZERO));
            n.viereck(i[0], i[1], i[2], i[3]);
        }
        let k = n.kaesten(4.);
        assert_eq!(k.len(), 2);
        assert!(n.orte.iter().all(|&p| k.iter().any(|k| k.grow(0.01).contains_point(p))));
        assert!(k.iter().all(|k| k.size.x < 1.5 && k.size.z < 1.5));
    }
    #[test]
    fn von_oben_stellt_nur_um() {
        let mut n = Netz::default();
        for y in [9., 5., 1., 3., 2.] {
            let i = [0; 4].map(|_| n.punkt(Vector3::UP * y, Vector3::UP, Color::WHITE, Vector2::ZERO));
            n.viereck(i[0], i[1], i[2], i[3]);
        }
        let mut vorher = n.kanten.clone();
        n.von_oben(6, 12);
        let hoehen: Vec<_> = n.kanten.chunks(6).map(|k| n.orte[k[0] as usize].y).collect();
        assert_eq!(hoehen, [9., 3., 2., 1., 5.], "the first is none of its business, the inner one comes last");
        vorher.sort();
        n.kanten.sort();
        assert_eq!(vorher, n.kanten);
    }
}
