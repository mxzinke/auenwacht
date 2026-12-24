//! The few buttons of the probe.
#![allow(deprecated)]
use crate::dorf::Stand;
use crate::himmel::Uhr;
use crate::kamera::Frei;
use crate::messen::Lauf;
use bevy::prelude::*;
use bevy::window::{PresentMode, PrimaryWindow};
use std::path::PathBuf;

#[derive(Resource)]
pub struct Fertig(pub serde_json::Value, pub PathBuf);
#[derive(Component, Clone, Copy, PartialEq)]
enum Knopf {
    Umsehen,
    Kurz,
    Lang,
    Zeit,
    Ende,
}
#[derive(Component)]
struct Tafel;
#[derive(Component)]
struct Zeile;
/// The font of the engine lacks umlauts.
const SCHRIFT: Handle<Font> = bevy::asset::uuid_handle!("6f1d1f0e-5a53-4d55-8a59-7d6a3c0b5a11");
pub struct MenuePlugin;
impl Plugin for MenuePlugin {
    fn build(&self, app: &mut App) {
        let schrift = Font::from_bytes(include_bytes!("../schrift.ttf").to_vec());
        app.world_mut().resource_mut::<Assets<Font>>().insert(&SCHRIFT, schrift).unwrap();
        app.add_systems(Startup, bauen).add_systems(Update, (druecken, zeigen));
    }
}
fn schrift(groesse: f32) -> TextFont {
    TextFont { font: SCHRIFT.into(), font_size: FontSize::Px(groesse), ..default() }
}
fn bauen(mut c: Commands) {
    let dunkel = Color::srgba(0.09, 0.07, 0.05, 0.82);
    let hell = Color::srgb(0.95, 0.9, 0.8);
    c.spawn((Node { position_type: PositionType::Absolute, left: px(24), top: px(24), padding: px(12).all(), ..default() }, BackgroundColor(dunkel)))
        .with_child((Text::new("Das Dorf wird aufgebaut ..."), schrift(18.), TextColor(hell), Zeile));
    c.spawn((
        Node { position_type: PositionType::Absolute, left: px(24), bottom: px(24), column_gap: px(10), ..default() },
        Tafel,
    ))
    .with_children(|t| {
        for (k, text) in [
            (Knopf::Umsehen, "Umsehen"),
            (Knopf::Zeit, "Tageszeit"),
            (Knopf::Kurz, "Messen (2 Minuten)"),
            (Knopf::Lang, "Dauerlauf (20 Minuten)"),
            (Knopf::Ende, "Beenden"),
        ] {
            t.spawn((Interaction::default(), k, Node { padding: UiRect::axes(px(18), px(12)), border_radius: BorderRadius::all(px(6)), ..default() }, BackgroundColor(dunkel)))
                .with_child((Text::new(text), schrift(18.), TextColor(hell)));
        }
    });
}
#[allow(clippy::type_complexity)]
fn druecken(
    mut c: Commands,
    knoepfe: Query<(&Interaction, &Knopf), Changed<Interaction>>,
    mut uhr: ResMut<Uhr>,
    stand: Res<Stand>,
    lauf: Option<Res<Lauf>>,
    mut fenster: Query<&mut Window, With<PrimaryWindow>>,
    mut ende: MessageWriter<AppExit>,
) {
    for (i, k) in &knoepfe {
        if *i != Interaction::Pressed || (*stand != Stand::Steht && *k != Knopf::Ende) {
            continue;
        }
        if *k == Knopf::Ende {
            ende.write(AppExit::Success);
        } else if lauf.is_some() {
            continue;
        }
        c.remove_resource::<Fertig>();
        match k {
            Knopf::Umsehen => c.insert_resource(Frei),
            Knopf::Zeit => {
                // One whole day in three minutes, or on again to the next hour.
                uhr.tempo = if uhr.tempo == 0. { 24. / 180. } else { 0. };
                c.insert_resource(Frei);
            }
            Knopf::Kurz | Knopf::Lang => {
                c.remove_resource::<Frei>();
                c.insert_resource(if *k == Knopf::Kurz { Lauf::kurz() } else { Lauf::lang() });
            }
            Knopf::Ende => {}
        }
        for mut f in &mut fenster {
            f.present_mode = PresentMode::AutoVsync;
        }
    }
}
fn zeigen(
    zeit: Res<Time<Real>>,
    uhr: Res<Uhr>,
    stand: Res<Stand>,
    lauf: Option<Res<Lauf>>,
    fertig: Option<Res<Fertig>>,
    mut zeile: Query<&mut Text, With<Zeile>>,
    mut tafel: Query<&mut Visibility, With<Tafel>>,
    mut summe: Local<(f32, u32)>,
) {
    summe.0 += zeit.delta_secs();
    summe.1 += 1;
    if summe.0 < 0.5 {
        return;
    }
    let fps = summe.1 as f32 / summe.0;
    *summe = (0., 0);
    let text = if *stand != Stand::Steht {
        "Das Dorf wird aufgebaut ...".into()
    } else if let Some(l) = &lauf {
        format!("Messung läuft, bitte nichts anfassen\n{}", l.fortschritt())
    } else if let Some(f) = &fertig {
        let mut t = String::from("Fertig. Bilder je Sekunde:\n");
        for a in f.0["abschnitte"].as_array().unwrap() {
            t += &format!("{}  {}   (99 von 100 unter {} ms)\n", a["name"].as_str().unwrap(), a["fps"], a["bild_ms"]["p99"]);
        }
        t + &format!("Bericht: {}", f.1.display())
    } else {
        format!(
            "Probe mit Bevy   {fps:.0} Bilder je Sekunde   {:02}:{:02} Uhr\nLinks ziehen verschiebt, rechts ziehen dreht, Rad zoomt",
            uhr.stunde as u32,
            (uhr.stunde.fract() * 60.) as u32
        )
    };
    for mut z in &mut zeile {
        z.0 = text.clone();
    }
    for mut v in &mut tafel {
        *v = if lauf.is_some() { Visibility::Hidden } else { Visibility::Inherited };
    }
}
