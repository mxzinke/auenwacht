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
}
/// Outside of the picture a body moves once in so many pictures.
const RAST: u32 = 16;
impl Blickfeld {
    pub fn neu(kamera: &Gd<Camera3D>, sonne: Vector3, bild: u32) -> Self {
        let schatten = -sonne / sonne.y.max(0.12);
        Self { ebenen: kamera.get_frustum().iter_shared().collect(), auge: kamera.get_global_position(), schatten: Vector3::new(schatten.x, 0., schatten.z), bild, alle: false }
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
    /// Whether somebody outside of the picture moves this time.
    pub fn reihum(&self, nr: u32) -> bool {
        (self.bild + nr) % RAST == 0
    }
}
