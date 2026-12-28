//! What the camera can see in this picture. Whoever is outside of it holds still until it matters.
use godot::classes::Camera3D;
use godot::prelude::*;

pub struct Blickfeld {
    ebenen: Vec<Plane>,
    pub auge: Vector3,
    /// Where the shadow of something one metre tall ends.
    schatten: Vector3,
    /// Counts the pictures, so that those outside take turns.
    pub bild: u32,
    /// For the ruler everybody is in the picture, wherever the camera looks.
    pub alle: bool,
    /// In so many pictures limbs move once: near by, and beyond each mark.
    takt: [u32; 4],
}
/// Beyond so many metres the limbs of a grown man move thirty times a second, then twenty, then fifteen times.
/// Where he stands still changes in every picture, and a slow machine leaves out none.
const FERN: [f32; 3] = [30., 70., 130.];
/// Outside of the picture a body moves once in so many pictures.
const RAST: u32 = 16;
impl Blickfeld {
    pub fn neu(kamera: &Gd<Camera3D>, sonne: Vector3, bild: u32, dt: f32) -> Self {
        let takt = [0., 1. / 30., 1. / 20., 1. / 15.].map(|t| (t / dt.max(0.001)).round().clamp(1., 6.) as u32);
        let schatten = -sonne / sonne.y.max(0.12);
        Self {
            ebenen: kamera.get_frustum().iter_shared().collect(),
            auge: kamera.get_global_position(),
            schatten: Vector3::new(schatten.x, 0., schatten.z),
            bild,
            takt,
            alle: false,
        }
    }
    fn kugel(&self, p: Vector3, r: f32) -> bool {
        self.ebenen.iter().all(|e| e.distance_to(p) < r)
    }
    /// A body of this height that stands here, or its shadow, is in the picture.
    pub fn sieht(&self, fuss: Vector3, hoch: f32, weit: f32) -> bool {
        if self.alle {
            return true;
        }
        if fuss.distance_squared_to(self.auge) > (weit + 3.) * (weit + 3.) {
            return false;
        }
        let mitte = fuss + Vector3::UP * hoch * 0.5;
        let r = hoch * 0.5 + 1.;
        let s = self.schatten * hoch;
        self.kugel(mitte, r) || self.kugel(mitte + s * 0.5, r + s.length() * 0.5)
    }
    /// Whether the limbs of somebody who can be seen move in this picture. What is small counts as further away.
    pub fn regt(&self, nr: u32, p: Vector3, hoch: f32) -> bool {
        let d = p.distance_squared_to(self.auge) * (1.7 / hoch).powi(2);
        self.alle || (self.bild + nr) % self.takt[FERN.iter().filter(|f| d > **f * **f).count()] == 0
    }
    /// Whether the clothes, the tools and the noises of somebody outside of the picture have their turn. A quarter of them at a time.
    pub fn nebenbei(&self, nr: u32) -> bool {
        (self.bild + nr) % 4 == 0
    }
    /// Whether somebody outside of the picture moves this time.
    pub fn reihum(&self, nr: u32) -> bool {
        (self.bild + nr) % RAST == 0
    }
}
