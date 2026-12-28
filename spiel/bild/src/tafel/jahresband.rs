//! The year as a ribbon under the date: four seasons in their colours, what is over already dark, a pin for today, and small
//! signs where the next feasts and the great work wait. Pointed at, it says what comes next and when winter begins.
use super::*;
use godot::builtin::Corner;
use godot::classes::Polygon2D;
use regeln::kalender::{self, Datum, JAHR};
use regeln::termine::Termin;

/// How wide and high it is, and the room above for the signs.
struct Mass {
    breit: f32,
    hoch: f32,
    zeichen: f32,
}
fn mass() -> Mass {
    if schmal() { Mass { breit: 196., hoch: 9., zeichen: 19. } } else { Mass { breit: 268., hoch: 12., zeichen: 24. } }
}
/// So many of the next dates have a sign on the ribbon and a line on the slip.
const VORAUS: usize = 3;
const FARBEN: [(f32, f32, f32); 4] = [(0.53, 0.71, 0.33), (0.94, 0.77, 0.28), (0.79, 0.43, 0.17), (0.75, 0.86, 0.94)];

fn zeichen(t: Termin) -> (&'static str, &'static str) {
    match t {
        Termin::Fruehling => ("zeit", "fruehling"),
        Termin::Maitanz | Termin::Erntedank => ("knopf", "fest"),
        Termin::Maimarkt | Termin::Jahrmarkt => ("knopf", "markt"),
        Termin::Schur => ("ware", "wolle"),
        Termin::Johanni => ("grund", "warm"),
        Termin::Saat => ("bau", "acker"),
        Termin::Reichstag => ("rang", "reichsstadt"),
        Termin::Ernte => ("ware", "korn"),
        Termin::Kohl => ("ware", "kohl"),
        Termin::Weihnachtsmarkt => ("grund", "fest"),
        Termin::Winter => ("zeit", "winter"),
    }
}
/// Where a moment of the year lies on the ribbon.
fn stelle(gang: f32) -> f32 {
    gang * mass().breit
}
fn flaeche(auf: &mut Gd<Control>, x: f32, breit: f32, farbe: Color, ecken: [i32; 2]) {
    let mut f = StyleBoxFlat::new_gd();
    f.set_bg_color(farbe);
    f.set_corner_radius(Corner::TOP_LEFT, ecken[0]);
    f.set_corner_radius(Corner::BOTTOM_LEFT, ecken[0]);
    f.set_corner_radius(Corner::TOP_RIGHT, ecken[1]);
    f.set_corner_radius(Corner::BOTTOM_RIGHT, ecken[1]);
    let mut p = Panel::new_alloc();
    p.add_theme_stylebox_override("panel", &f);
    p.set_mouse_filter(MouseFilter::IGNORE);
    auf.add_child(&p);
    let m = mass();
    p.set_position(Vector2::new(x, m.zeichen));
    p.set_size(Vector2::new(breit, m.hoch));
}
impl Werk {
    /// The ribbon and its pin, which `stecke` moves on.
    pub(super) fn jahresband(&self, welt: &Welt) -> (Gd<Control>, Gd<Control>) {
        let mut band = Control::new_alloc();
        let Mass { breit, hoch, zeichen: platz } = mass();
        band.set_custom_minimum_size(Vector2::new(breit, platz + hoch + 5.));
        band.set_mouse_filter(MouseFilter::STOP);
        let teil = breit / 4.;
        for (i, (r, g, b)) in FARBEN.into_iter().enumerate() {
            let ecken = [if i == 0 { 6 } else { 0 }, if i == 3 { 6 } else { 0 }];
            flaeche(&mut band, i as f32 * teil, teil, Color::from_rgb(r, g, b), ecken);
        }
        for m in 1..12 {
            flaeche(&mut band, m as f32 * breit / 12. - 0.5, 1., Color::from_rgba(0.15, 0.08, 0.03, 0.4), [0, 0]);
        }
        // What is over lies in the shade.
        let vorbei = welt.im_jahr() as f32 / JAHR as f32 * breit;
        if vorbei > 0. {
            flaeche(&mut band, 0., vorbei, Color::from_rgba(0.1, 0.05, 0.02, 0.5), [6, 0]);
        }
        let termine = welt.termine();
        let mut frei = f32::MIN;
        for (tag, t) in termine.iter().take(VORAUS) {
            let (ordner, name) = zeichen(*t);
            let px = platz - 2.;
            // The middle of its day. Two on the same one stand side by side.
            let x = (stelle((kalender::im_jahr(*tag) as f32 + 0.5) / JAHR as f32) - px / 2.).clamp(0., breit - px);
            let x = if (x - frei).abs() < px { (frei + px).min(breit - px) } else { x };
            frei = x;
            let mut b = self.bild(bild(ordner, name), px, "");
            band.add_child(&b);
            b.set_position(Vector2::new(x, 0.));
            b.set_size(Vector2::new(px, px));
        }
        let mut nadel = Control::new_alloc();
        nadel.set_mouse_filter(MouseFilter::IGNORE);
        for (gross, farbe) in [(1.35, Color::from_rgb(0.2, 0.1, 0.03)), (1., Color::from_rgb(1., 0.93, 0.7))] {
            let mut p = Polygon2D::new_alloc();
            let (b, h) = (5.5 * gross, 9. * gross);
            p.set_polygon(&PackedVector2Array::from([Vector2::new(0., -h * 0.62), Vector2::new(b, h * 0.62), Vector2::new(-b, h * 0.62)]));
            p.set_color(farbe);
            nadel.add_child(&p);
        }
        band.add_child(&nadel);
        stecke(&mut nadel, welt);

        let zeilen: Vec<Zusatz> = termine
            .iter()
            .filter(|x| !matches!(x.1, Termin::Winter | Termin::Fruehling))
            .take(VORAUS)
            .map(|&(tag, t)| {
                let (ordner, name) = zeichen(t);
                let wann = if tag == welt.tag() { "heute".into() } else { format!("{}, {}", Datum::von(tag).kurz(), texte::in_tagen(tag - welt.tag())) };
                Zusatz::neu(ordner, name, format!("{}: {wann}", texte::termin(t)))
            })
            .chain([Zusatz::neu("zeit", "winter", texte::winterfrist(welt))])
            .collect();
        let heute = Datum::von(welt.tag()).heute().map_or(String::new(), |h| format!(" ({h})"));
        let titel = format!("{}{heute}, {} im {}. Jahr", texte::datum(welt.tag()), texte::JAHRESZEIT[welt.jahreszeit() as usize], welt.jahr() + 1);
        let (ich, kopf) = (self.clone(), titel.clone());
        band.zettel(
            &titel,
            Rc::new(move || {
                let mut s = ich.stapel(6);
                s.add_child(&ich.titel(&kopf, 21, false));
                zeilen.iter().for_each(|x| s.add_child(&ich.zusatz(x)));
                s.upcast()
            }),
        );
        (band, nadel)
    }
    /// The month. When a new one begins, the leaf of the old one lifts off it and is gone.
    pub(super) fn datumsblatt(&self, welt: &Welt, gestern: bool) -> Gd<Label> {
        let gross = if schmal() { 20 } else { 24 };
        let mut heute = self.titel(&texte::datum(welt.tag()), gross, true);
        heute.set_custom_minimum_size(Vector2::new(mass().breit - if schmal() { 28. } else { 40. }, 0.));
        if gestern && welt.tag() > 0 && texte::datum(welt.tag() - 1) != texte::datum(welt.tag()) {
            let alt = self.titel(&texte::datum(welt.tag() - 1), gross, true);
            heute.add_child(&alt);
            let (mut k, mut h) = (alt.clone(), heute.clone());
            h.set_self_modulate(Color::from_rgba(1., 1., 1., 0.));
            alt.signals().tree_entered().connect(move || {
                let mut t = k.create_tween();
                t.set_parallel();
                t.tween_property(&k, "position", &Vector2::new(6., -22.).to_variant(), 1.1);
                t.tween_property(&k, "rotation", &(-0.06f32).to_variant(), 1.1);
                t.tween_property(&k, "modulate", &Color::from_rgba(1., 1., 1., 0.).to_variant(), 0.9);
                t.tween_property(&h, "self_modulate", &Color::from_rgb(1., 1., 1.).to_variant(), 1.1);
            });
        }
        heute
    }
}
/// The pin stands where the year is now, without a jump at midnight.
pub(super) fn stecke(nadel: &mut Gd<Control>, welt: &Welt) {
    nadel.set_position(Vector2::new(stelle(welt.jahresgang()), mass().zeichen + mass().hoch + 1.));
}
