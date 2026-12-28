//! The deed that gives the place another name: the old one, a quill for the new one, and wax with the arms of the village on it.
use super::werk::{SCHLECHT, SCHRIFT};
use super::*;
use crate::auftritt::malerei;
use godot::classes::tween::{EaseType, TransitionType};

/// Edge of the seal, and how long wax, stamp and the look at it take.
const SIEGEL: f32 = 168.;
const FLIESST: f64 = 0.7;
const FAELLT: f64 = 0.33;
const RUHT: f64 = 0.35;
const HEBT: f64 = 0.4;
const SCHAUT: f64 = 1.5;

/// A picture of its own size in the middle of a place, to be moved and swollen from there.
fn stueck(name: &str, breit: f32, hoch: f32, mitte: Vector2) -> Gd<TextureRect> {
    let mut b = TextureRect::new_alloc();
    if let Some(t) = malerei(name) {
        b.set_texture(&t);
    }
    b.set_expand_mode(texture_rect::ExpandMode::IGNORE_SIZE);
    b.set_stretch_mode(texture_rect::StretchMode::KEEP_ASPECT_CENTERED);
    b.set_mouse_filter(MouseFilter::IGNORE);
    let g = Vector2::new(breit, hoch);
    b.set_size(g);
    b.set_pivot_offset(g * 0.5);
    b.set_position(mitte - g * 0.5);
    b
}
/// The same without its colours: what cannot be had today.
fn grau(b: &mut Gd<TextureRect>) {
    let Some(mut i) = b.get_texture().and_then(|t| t.get_image()) else { return };
    i.adjust_bcs(1.15, 0.8, 0.);
    if let Some(t) = ImageTexture::create_from_image(&i) {
        b.set_texture(&t);
    }
}
impl Werk {
    /// A click on the name at the top left opens the deed.
    pub(super) fn name_oeffnet_urkunde(&self, k: &Gd<Node>, name: &str) {
        for c in k.get_children().iter_shared() {
            if let Ok(mut l) = c.clone().try_cast::<Label>()
                && l.get_text().to_string() == name
            {
                l.set_mouse_filter(MouseFilter::STOP);
                l.set_default_cursor_shape(control::CursorShape::POINTING_HAND);
                l.hinweis("Einen anderen Namen geben");
                let post = self.post.clone();
                l.signals().gui_input().connect(move |e| {
                    if e.try_cast::<InputEventMouseButton>().is_ok_and(|e| e.is_pressed() && e.get_button_index() == godot::global::MouseButton::LEFT) {
                        post.borrow_mut().push(Wunsch::Blatt(Some(Blatt::Urkunde)));
                    }
                });
                return;
            }
            self.name_oeffnet_urkunde(&c, name);
        }
    }
    pub(super) fn urkunde(&self, welt: &Welt) -> Gd<VBoxContainer> {
        let breit = 520. * SCHRIFT.get();
        let preis = welt.umtaufen_preis();
        let reicht = preis <= welt.taler;
        let mitte = |l: &mut Gd<Label>| l.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
        let mut v = self.stapel(14);
        v.set_custom_minimum_size(Vector2::new(breit, 0.));
        let mut l = self.text(&format!("Dieser Ort, gegründet am {}, heißt", texte::GRUENDUNGSTAG), 18, false);
        mitte(&mut l);
        v.add_child(&l);
        let mut alt = self.titel(welt.ortsname(), 38, false);
        mitte(&mut alt);
        v.add_child(&alt);
        let mut dann = self.text("und soll von heute an so heißen:", 18, false);
        mitte(&mut dann);
        v.add_child(&dann);
        let mut z = self.zeile(10);
        z.add_child(&self.bild(malerei("feder"), 58., ""));
        let feld = self.schreibfeld("", 28, "Hier steht der neue Name");
        z.add_child(&feld);
        let wurf = self.knopf(bild("knopf", "wuerfel"), 50., false, "Einen Namen würfeln", Wunsch::Sag(String::new()));
        z.add_child(&wurf);
        v.add_child(&z);
        let mut unten = self.zeile(18);
        // What it costs, and what is in the purse.
        let mut p = self.stapel(6);
        p.set_h_size_flags(SizeFlags::EXPAND_FILL);
        p.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        let mut k = self.zeile(8);
        if preis > 0 {
            k.add_child(&self.bild(bild("ware", "taler"), 40., "So viel kostet das neue Ortsschild"));
            let mut n = self.titel(&preis.to_string(), 32, false);
            if !reicht {
                n.add_theme_color_override("font_color", SCHLECHT);
            }
            k.add_child(&n);
        } else {
            k.add_child(&self.titel("Heute umsonst", 26, false));
        }
        p.add_child(&k);
        let wort = match (preis, reicht) {
            (0, _) => "Am ersten Tag ist das Schild noch nicht gemalt.".to_string(),
            (_, true) => format!("Im Beutel sind {}.", welt.taler),
            (_, false) => format!("Im Beutel sind nur {}.", welt.taler),
        };
        p.add_child(&self.satz(&wort, 18, 250.));
        unten.add_child(&p);
        // The place for the seal. Until it is pressed one sees faintly what will be there, and the stamp waits above.
        let platz = Vector2::new(SIEGEL + 24., SIEGEL + 34.);
        let m = Vector2::new(platz.x * 0.5, platz.y - SIEGEL * 0.5);
        let mut ort = Button::new_alloc();
        ort.set_custom_minimum_size(platz);
        ort.set_flat(true);
        ort.set_focus_mode(control::FocusMode::NONE);
        ort.set_default_cursor_shape(if reicht { control::CursorShape::POINTING_HAND } else { control::CursorShape::ARROW });
        ort.hinweis(if reicht { "Besiegeln: Dann heißt der Ort so" } else { "Dafür reichen die Taler nicht" });
        let mut wachs = stueck("siegel_wachs", SIEGEL, SIEGEL, m);
        wachs.set_visible(false);
        let mut siegel = stueck("siegel", SIEGEL, SIEGEL, m);
        let mut petschaft = stueck("petschaft", 92., 125., m + Vector2::new(0., -58.));
        if reicht {
            siegel.set_modulate(Color::from_rgba(1., 1., 1., 0.3));
        } else {
            grau(&mut siegel);
            siegel.set_modulate(Color::from_rgba(1., 1., 1., 0.55));
            petschaft.set_visible(false);
        }
        for k in [&wachs, &siegel, &petschaft] {
            ort.add_child(k);
        }
        ort.set_disabled(!reicht);
        unten.add_child(&ort);
        v.add_child(&unten);
        let (mut f, mut n) = (feld.clone(), welt.saat as usize + welt.tag() as usize);
        wurf.signals().pressed().connect(move || {
            n += 7;
            let t = texte::ORTE[n % texte::ORTE.len()];
            f.set_text(t);
        });
        let druecke = Siegeln {
            post: self.post.clone(),
            blatt: v.clone(),
            feld: feld.clone(),
            alt,
            dann,
            ort: ort.clone(),
            wurf,
            wachs,
            siegel,
            petschaft,
            mitte: m,
            war: welt.ortsname().into(),
        };
        let auch = druecke.clone();
        ort.signals().pressed().connect(move || druecke.los());
        if reicht {
            feld.signals().text_submitted().connect(move |_| auch.los());
        }
        // Whoever opens the deed wants to write.
        let mut f = feld.clone();
        v.signals().ready().connect(move || f.grab_focus());
        v
    }
}
#[derive(Clone)]
struct Siegeln {
    post: Post,
    blatt: Gd<VBoxContainer>,
    feld: Gd<LineEdit>,
    alt: Gd<Label>,
    dann: Gd<Label>,
    ort: Gd<Button>,
    wurf: Gd<Button>,
    wachs: Gd<TextureRect>,
    siegel: Gd<TextureRect>,
    petschaft: Gd<TextureRect>,
    mitte: Vector2,
    war: String,
}
impl Siegeln {
    /// The wax drops and runs, the stamp comes down with a blow, and then the place has its name. Whoever closes the sheet before the blow has changed nothing.
    fn los(&self) {
        let mut s = self.clone();
        let name = s.feld.get_text().to_string().trim().to_string();
        if s.ort.is_disabled() {
            return;
        }
        if name.is_empty() || name == s.war {
            s.post.borrow_mut().push(Wunsch::Klang("fehler"));
            s.feld.grab_focus();
            return;
        }
        s.ort.set_disabled(true);
        s.wurf.set_disabled(true);
        s.feld.set_editable(false);
        s.feld.release_focus();
        s.siegel.set_visible(false);
        s.wachs.set_visible(true);
        s.wachs.set_scale(Vector2::splat(0.06));
        let oben = s.petschaft.get_position() + Vector2::new(0., -46.);
        let auf = s.mitte - Vector2::new(s.petschaft.get_size().x * 0.5, s.petschaft.get_size().y - 26.);
        let ruhe = s.blatt.get_position();
        let mut t = s.blatt.create_tween();
        // 0: out of the way, and the wax runs. 1: down.
        t.tween_property(&s.petschaft, "position", &oben.to_variant(), FLIESST).set_trans(TransitionType::SINE);
        t.parallel().tween_property(&s.wachs, "scale", &Vector2::ONE.to_variant(), FLIESST).set_trans(TransitionType::QUAD).set_ease(EaseType::OUT);
        t.tween_property(&s.petschaft, "position", &auf.to_variant(), FAELLT).set_trans(TransitionType::QUART).set_ease(EaseType::IN);
        // 2 to 5: the table shakes a little.
        for (x, y) in [(0., 7.), (-3., -3.), (2., 2.), (0., 0.)] {
            t.tween_property(&s.blatt, "position", &(ruhe + Vector2::new(x, y)).to_variant(), 0.045);
        }
        t.tween_interval(RUHT);
        // 7: up and away, 8: a look at it.
        t.tween_property(&s.petschaft, "position", &(oben + Vector2::new(0., -30.)).to_variant(), HEBT).set_trans(TransitionType::SINE);
        t.parallel().tween_property(&s.petschaft, "modulate:a", &0.0f32.to_variant(), HEBT);
        t.tween_interval(SCHAUT);
        t.signals().step_finished().connect(move |k| match k {
            // Two drops, and the blow a third of a second later.
            0 => s.post.borrow_mut().push(Wunsch::Klang("seal")),
            1 => {
                s.wachs.set_visible(false);
                s.siegel.set_modulate(WEISS);
                s.siegel.set_visible(true);
                s.post.borrow_mut().extend([Wunsch::Klang("thud"), Wunsch::Name(name.clone())]);
                s.alt.set_text(&name);
                s.dann.set_text("So steht es geschrieben, so heißt es jetzt.");
            }
            8 => s.post.borrow_mut().push(Wunsch::Blatt(None)),
            _ => {}
        });
    }
}
