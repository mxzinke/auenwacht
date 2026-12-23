//! What a page in a browser may not do: close the game, fill the screen and
//! paint as often as the display allows.
use tauri::WebviewWindow;

/// The page has already saved the chronicle and closed an open room.
#[tauri::command]
pub fn leave(app: tauri::AppHandle) {
    app.exit(0);
}

/// Fill the whole screen or return to a window; answers what is now shown.
#[tauri::command]
pub fn whole_screen(window: WebviewWindow, on: Option<bool>) -> Result<bool, String> {
    let shown = window.is_fullscreen().unwrap_or(false);
    let Some(on) = on else { return Ok(shown) };
    window
        .set_fullscreen(on)
        .map_err(|_| "Der Blick lässt sich hier nicht weiter öffnen.")?;
    Ok(on)
}

/// WebKit holds embedded pages at 60 pictures a second, whatever the display
/// can do. Safari lifts this with a preference that has no public name, so
/// ask for every step first and leave everything as it is without it.
#[cfg(target_os = "macos")]
pub fn unhurried(window: &WebviewWindow) {
    use objc2::{
        msg_send,
        rc::Retained,
        runtime::{AnyClass, AnyObject, Bool},
        sel,
    };
    use objc2_foundation::{NSArray, NSString};
    let _ = window.with_webview(|webview| unsafe {
        let Some(view) = webview.inner().cast::<AnyObject>().as_ref() else {
            return;
        };
        let Some(class) = AnyClass::get(c"WKPreferences") else {
            return;
        };
        let known: Bool = msg_send![class, respondsToSelector: sel!(_features)];
        if !known.as_bool() {
            return;
        }
        let configuration: Option<Retained<AnyObject>> = msg_send![view, configuration];
        let Some(configuration) = configuration else {
            return;
        };
        let preferences: Option<Retained<AnyObject>> = msg_send![&*configuration, preferences];
        let Some(preferences) = preferences else {
            return;
        };
        let known: Bool =
            msg_send![&*preferences, respondsToSelector: sel!(_setEnabled:forFeature:)];
        if !known.as_bool() {
            return;
        }
        let features: Option<Retained<NSArray<AnyObject>>> = msg_send![class, _features];
        for feature in features.iter().flat_map(|list| list.iter()) {
            let key: Option<Retained<NSString>> = msg_send![&*feature, key];
            if key.is_some_and(|k| k.to_string() == "PreferPageRenderingUpdatesNear60FPSEnabled") {
                let _: () = msg_send![&*preferences, _setEnabled: Bool::NO, forFeature: &*feature];
                return;
            }
        }
    });
}
