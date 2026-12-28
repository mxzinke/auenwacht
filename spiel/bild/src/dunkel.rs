//! Before the opening: a dark street in which one window after the other lights up while everything is read and built.
//! The very first picture, before Godot can draw one, is the same street without a light: werkzeug/anfangsbild paints it from the numbers below.
//! Nothing moves here on purpose. A picture may take as long as it likes, and nobody sees it stutter.
use godot::classes::control::{LayoutPreset, MouseFilter};
use godot::classes::*;
use godot::prelude::*;

/// Whoever waits longer than this the first time is told why.
const ERKLAERT: f32 = 6.;
const HEBEN: f32 = 0.9;
const RUHIG: u32 = 8;
/// From the back to the front: left edge, width, height up to the eaves and up to the ridge, the window from the left and from the ground, and how much of the wall one sees in the dark.
const HAEUSER: [[f32; 7]; 7] = [
    [-34., 34., 98., 146., 11., 70., 0.6],
    [-214., 86., 54., 100., 50., 26., 0.7],
    [58., 78., 62., 104., 40., 34., 0.7],
    [-268., 70., 38., 74., 26., 14., 1.],
    [-140., 74., 40., 76., 22., 14., 1.],
    [-8., 88., 46., 88., 26., 16., 1.],
    [126., 96., 40., 82., 58., 14., 1.],
];
const WAND: Color = Color::from_rgb(0.058, 0.066, 0.104);
const DUNKLE_SCHEIBE: Color = Color::from_rgb(0.020, 0.024, 0.042);
const HELLE_SCHEIBE: Color = Color::from_rgb(1.0, 0.66, 0.26);

pub struct Dunkel {
    schicht: Gd<CanvasLayer>,
    flaeche: Gd<ColorRect>,
    gasse: Gd<Node2D>,
    scheiben: Vec<Gd<Polygon2D>>,
    zettel: Option<Gd<Label>>,
    /// Hardly more than one held note, so that nobody waits in silence. It goes with the dark.
    klang: Gd<AudioStreamPlayer>,
    uhr: f32,
    /// Somebody has clicked already: then the opening is skipped as soon as there is one.
    pub eilig: bool,
    /// Pictures since everything stands, and how long the last stragglers have been waited for.
    pub bilder: u32,
    pub gewartet: f32,
    /// What had been worked out at the last picture, and for how many pictures nothing has been added.
    stand: (u64, u32),
    hebt: Option<f32>,
}
fn vieleck(ecken: &[[f32; 2]], farbe: Color) -> Gd<Polygon2D> {
    let mut p = Polygon2D::new_alloc();
    p.set_polygon(&ecken.iter().map(|e| Vector2::new(e[0], e[1])).collect::<PackedVector2Array>());
    p.set_color(farbe);
    p
}
impl Dunkel {
    /// `kalt`: this machine has yet to learn how to draw all of it.
    pub fn neu(kalt: bool) -> Self {
        let mut schicht = CanvasLayer::new_alloc();
        schicht.set_layer(95);
        let mut flaeche = ColorRect::new_alloc();
        flaeche.set_color(Color::from_rgb(0., 0., 0.));
        flaeche.set_mouse_filter(MouseFilter::IGNORE);
        schicht.add_child(&flaeche);
        flaeche.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        let mut gasse = Node2D::new_alloc();
        flaeche.add_child(&gasse);
        let mut scheiben = vec![];
        for [x, breit, traufe, first, fx, fy, nah] in HAEUSER {
            let wand = Color::from_rgb(WAND.r * nah, WAND.g * nah, WAND.b * nah);
            // The tower has a spike, all the others a chimney.
            let (l, r, h) = if first > breit * 2. { (0.47, 0.53, 16.) } else { (0.66, 0.78, 6.) };
            gasse.add_child(&vieleck(&[[x + breit * l, -traufe], [x + breit * l, -first - h], [x + breit * r, -first - h], [x + breit * r, -traufe]], wand));
            gasse.add_child(&vieleck(
                &[[x, 0.], [x, -traufe], [x - 4., -traufe], [x + breit * 0.5, -first], [x + breit + 4., -traufe], [x + breit, -traufe], [x + breit, 0.]],
                wand,
            ));
            // Four panes, between them stands the cross.
            let ecke = |i: f32, j: f32| [x + fx + i * 6., -fy - j * 7.];
            let pane = |i: f32, j: f32| [ecke(i, j), [ecke(i, j)[0] + 5., ecke(i, j)[1]], [ecke(i, j)[0] + 5., ecke(i, j)[1] - 6.], [ecke(i, j)[0], ecke(i, j)[1] - 6.]];
            let mut fenster = vieleck(&[], DUNKLE_SCHEIBE);
            let ecken: Vec<[f32; 2]> = [pane(0., 0.), pane(1., 0.), pane(0., 1.), pane(1., 1.)].concat();
            fenster.set_polygon(&ecken.iter().map(|e| Vector2::new(e[0], e[1])).collect::<PackedVector2Array>());
            let vier: VarArray = (0..4).map(|k| PackedInt32Array::from([k * 4, k * 4 + 1, k * 4 + 2, k * 4 + 3]).to_variant()).collect();
            fenster.set_polygons(&vier);
            gasse.add_child(&fenster);
            scheiben.push(fenster);
        }
        let zettel = kalt.then(|| {
            let mut z = crate::tafel::zettel("Beim ersten Mal dauert’s. Danach sind alle schneller wach.");
            z.set_visible(false);
            flaeche.add_child(&z);
            z
        });
        let mut klang = AudioStreamPlayer::new_alloc();
        klang.set_bus("Musik");
        klang.set_volume_db(crate::ton::db(0.));
        if let Some(mut s) = crate::formen::lade::<AudioStreamMp3>("res://klang/warten.mp3") {
            s.set_loop(true);
            klang.set_stream(&s);
            klang.set_autoplay(true);
        }
        schicht.add_child(&klang);
        Self { schicht, flaeche, gasse, scheiben, zettel, klang, uhr: 0., eilig: false, bilder: 0, gewartet: 0., stand: (0, 0), hebt: None }
    }
    pub fn schicht(&self) -> Gd<Node> {
        self.schicht.clone().upcast()
    }
    /// One picture of waiting: so much of all there is to do is done.
    pub fn weiter(&mut self, g: Vector2, anteil: f32, dt: f32) {
        self.uhr += dt;
        self.klang.set_volume_db(crate::ton::db((self.uhr / 1.5).min(1.)));
        let k = (g.y / 900.).max(0.6);
        self.gasse.set_position(Vector2::new(g.x * 0.5 + 18. * k, g.y * 0.56).round());
        self.gasse.set_scale(Vector2::splat(k));
        // Not from the left to the right: somebody always gets up earlier than the neighbour.
        let an = (anteil * HAEUSER.len() as f32) as usize;
        for (i, s) in self.scheiben.iter_mut().enumerate() {
            s.set_color(if [6, 2, 4, 1, 5, 0, 3][i] < an { HELLE_SCHEIBE } else { DUNKLE_SCHEIBE });
        }
        if let Some(z) = &mut self.zettel {
            z.set_visible(self.uhr > ERKLAERT);
            z.set_size(Vector2::new(g.x, 40.));
            z.set_position(Vector2::new(0., g.y * 0.56 + 46. * k));
        }
    }
    /// Whether the machine has had nothing new to work out for some pictures.
    pub fn ruhig(&mut self, stand: u64) -> bool {
        self.stand = if stand == self.stand.0 { (stand, self.stand.1 + 1) } else { (stand, 0) };
        self.stand.1 >= RUHIG
    }
    pub fn hebe(&mut self) {
        self.hebt.get_or_insert(0.);
    }
    /// Nothing is hidden any more, only the last of the dark goes.
    pub fn hebt(&self) -> bool {
        self.hebt.is_some()
    }
    /// True as long as there is something of it.
    pub fn vergeht(&mut self, dt: f32) -> bool {
        let Some(h) = &mut self.hebt else { return true };
        *h += dt;
        let u = (*h / HEBEN).min(1.);
        self.flaeche.set_modulate(Color::from_rgba(1., 1., 1., 1. - u * u * (3. - 2. * u)));
        self.klang.set_volume_db(crate::ton::db(1. - u));
        u < 1.
    }
}
impl Drop for Dunkel {
    fn drop(&mut self) {
        if self.schicht.is_instance_valid() {
            self.schicht.queue_free();
        }
    }
}
