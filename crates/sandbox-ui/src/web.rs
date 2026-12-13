//! Browser page glue; no-ops on desktop.

/// The page's fullscreen bridge (`window.gameFullscreen`, defined by the web
/// template): `available()`, `toggle()` and `active()`.
pub const WEB_FULLSCREEN: &str = "gameFullscreen";

/// The game canvas's size on the page in CSS pixels, the space mouse and
/// touch positions arrive in. `None` on desktop.
///
/// Bevy's window size on the web is in device pixels or logical pixels
/// depending on how the browser reports the pixel ratio, while pointer
/// positions are always CSS pixels, so pointers are mapped through this.
pub fn canvas_css_size() -> Option<(f32, f32)> {
    #[cfg(target_arch = "wasm32")]
    {
        let canvas = web_sys::window()?
            .document()?
            .query_selector(crate::CANVAS_SELECTOR)
            .ok()??;
        let (width, height) = (canvas.client_width(), canvas.client_height());
        if width > 0 && height > 0 {
            return Some((width as f32, height as f32));
        }
    }
    None
}

/// Device pixels per CSS pixel on the page (`devicePixelRatio`), the
/// ratio the display scales by whole device pixels with. `None` on
/// desktop.
pub fn pixel_ratio() -> Option<f32> {
    #[cfg(target_arch = "wasm32")]
    {
        let ratio = web_sys::window()?.device_pixel_ratio() as f32;
        if ratio > 0.0 {
            return Some(ratio);
        }
    }
    None
}

/// Remove the page's loading screen (`window.hide_loading()`, defined by the
/// web template) once the game draws its first frame.
pub fn hide_loading() {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        let Some(window) = web_sys::window() else {
            return;
        };
        if let Ok(hide) = js_sys::Reflect::get(&window, &"hide_loading".into())
            && let Some(hide) = hide.dyn_ref::<js_sys::Function>()
        {
            let _ = hide.call0(&window);
        }
    }
}

/// Whether the page can go fullscreen (Android, desktop browsers, iPad; not
/// iPhone). Always false on the desktop, where the window has its own
/// controls.
pub fn fullscreen_available() -> bool {
    call_fullscreen("available")
}

/// Enter or leave fullscreen. Browsers allow entering only shortly after a
/// tap or key press, so call it in the frame that handled one. Does nothing
/// on the desktop or when [`fullscreen_available`] is false.
pub fn toggle_fullscreen() {
    call_fullscreen("toggle");
}

/// Whether the page is fullscreen now. Always false on the desktop.
pub fn is_fullscreen() -> bool {
    call_fullscreen("active")
}

/// Call `window.gameFullscreen[method]()` and read the result as a bool;
/// false when the page or the method is missing or it throws.
fn call_fullscreen(method: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        let Some(window) = web_sys::window() else {
            return false;
        };
        let Ok(bridge) = js_sys::Reflect::get(&window, &WEB_FULLSCREEN.into()) else {
            return false;
        };
        if bridge.is_undefined() || bridge.is_null() {
            return false;
        }
        if let Ok(function) = js_sys::Reflect::get(&bridge, &method.into())
            && let Some(function) = function.dyn_ref::<js_sys::Function>()
        {
            return function
                .call0(&bridge)
                .is_ok_and(|result| result.is_truthy());
        }
        false
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = method;
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_bridge_does_nothing_on_the_desktop() {
        assert!(!fullscreen_available());
        assert!(!is_fullscreen());
        toggle_fullscreen();
        assert!(!is_fullscreen());
        assert_eq!(canvas_css_size(), None);
        assert_eq!(pixel_ratio(), None);
        hide_loading();
    }
}
