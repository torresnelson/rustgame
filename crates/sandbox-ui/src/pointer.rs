//! Mouse and touch input as one list of pointers in canvas pixels.
//!
//! Every finger is its own pointer with its own id, so games can follow
//! several at once (multi-touch); the mouse's left and right buttons are
//! pointers too.

use bevy::input::InputSystems;
use bevy::input::touch::Touches;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::display::{PixelCanvas, shown_logical};

/// The kind of input the player used last, so a screen can say "TAP"
/// to a thumb and "PRESS SPACE" to a keyboard
/// (`plans/claude/collection-kit.md`, section 2.2). Games take it as a
/// plain value in `draw`, read from the [`LastInput`] resource. The
/// desktop starts on [`InputKind::Keys`] (the default), a browser on a
/// touch phone on [`InputKind::Touch`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InputKind {
    /// A finger on a touch screen.
    Touch,
    /// A mouse button.
    Mouse,
    /// The keyboard.
    #[default]
    Keys,
}

impl InputKind {
    /// Whether the player is on a touch screen (no keys to name).
    pub fn is_touch(self) -> bool {
        self == InputKind::Touch
    }
}

/// A mouse press this soon (ms) after a touch is the browser's copy of
/// that touch, not a mouse: it does not change [`LastInput`].
pub const MOUSE_AFTER_TOUCH_MS: u64 = 1_000;

/// The kind of input the player used last, kept by the sandbox plugin:
/// a game system reads `Res<LastInput>` and passes [`LastInput::kind`]
/// to its `draw` (and from there to `widgets::Prompt`).
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LastInput {
    kind: InputKind,
    /// When the last touch went down (ms).
    touched_ms: Option<u64>,
}

impl LastInput {
    /// Starting on `kind`, before any input.
    pub fn starting(kind: InputKind) -> Self {
        Self {
            kind,
            touched_ms: None,
        }
    }

    /// The kind of input used last.
    pub fn kind(&self) -> InputKind {
        self.kind
    }

    /// What went down this frame at `now_ms`: a touch, a mouse button, a
    /// key. A touch wins over a mouse press in the same frame, and a
    /// mouse press within [`MOUSE_AFTER_TOUCH_MS`] of a touch is ignored
    /// (browsers copy taps as mouse presses); a key wins over both (a
    /// keyboard on a phone).
    pub fn saw(&mut self, touched: bool, clicked: bool, keyed: bool, now_ms: u64) {
        if touched {
            self.touched_ms = Some(now_ms);
        }
        let copied = self
            .touched_ms
            .is_some_and(|t| now_ms.saturating_sub(t) < MOUSE_AFTER_TOUCH_MS);
        if keyed {
            self.kind = InputKind::Keys;
        } else if touched {
            self.kind = InputKind::Touch;
        } else if clicked && !copied {
            self.kind = InputKind::Mouse;
        }
    }
}

/// The input a game starts on: touch in a browser whose main pointer is
/// coarse (a phone or tablet), keys otherwise.
pub fn starting_kind() -> InputKind {
    if coarse_pointer() {
        InputKind::Touch
    } else {
        InputKind::Keys
    }
}

/// Whether the page's main pointer is a finger (`(pointer: coarse)`),
/// asked through `matchMedia` without extra `web-sys` features.
#[cfg(target_arch = "wasm32")]
fn coarse_pointer() -> bool {
    use wasm_bindgen::{JsCast, JsValue};
    let Some(window) = web_sys::window() else {
        return false;
    };
    let window: &JsValue = window.as_ref();
    let query = || -> Option<bool> {
        let match_media = js_sys::Reflect::get(window, &JsValue::from_str("matchMedia")).ok()?;
        let match_media = match_media.dyn_into::<js_sys::Function>().ok()?;
        let list = match_media
            .call1(window, &JsValue::from_str("(pointer: coarse)"))
            .ok()?;
        js_sys::Reflect::get(&list, &JsValue::from_str("matches"))
            .ok()?
            .as_bool()
    };
    query().unwrap_or(false)
}

#[cfg(not(target_arch = "wasm32"))]
fn coarse_pointer() -> bool {
    false
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PointerId {
    MouseLeft,
    MouseRight,
    Touch(u64),
}

impl PointerId {
    pub fn is_touch(self) -> bool {
        matches!(self, PointerId::Touch(_))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pointer {
    pub id: PointerId,
    /// Current position in canvas pixels (may be outside the canvas).
    pub pos: (i32, i32),
    /// Where the press started.
    pub start: (i32, i32),
    pub start_ms: u64,
}

/// This frame's pointers. `pressed` and `released` only hold pointers that
/// went down or up this frame; `down` holds every pointer still pressed.
#[derive(Resource, Debug, Default)]
pub struct Pointers {
    pub down: Vec<Pointer>,
    pub pressed: Vec<Pointer>,
    pub released: Vec<Pointer>,
    /// Where the mouse cursor is, pressed or not (`None` before it moves);
    /// for hover effects. Touches never hover.
    pub hover: Option<(i32, i32)>,
    /// Milliseconds since the app started.
    pub now_ms: u64,
}

impl Pointers {
    pub fn get(&self, id: PointerId) -> Option<&Pointer> {
        self.down.iter().find(|p| p.id == id)
    }

    fn press(&mut self, id: PointerId, pos: (i32, i32)) {
        let pointer = Pointer {
            id,
            pos,
            start: pos,
            start_ms: self.now_ms,
        };
        self.down.retain(|p| p.id != id);
        self.down.push(pointer);
        self.pressed.push(pointer);
    }

    fn move_to(&mut self, id: PointerId, pos: (i32, i32)) {
        if let Some(pointer) = self.down.iter_mut().find(|p| p.id == id) {
            pointer.pos = pos;
        }
    }

    fn release(&mut self, id: PointerId, pos: Option<(i32, i32)>) {
        if let Some(index) = self.down.iter().position(|p| p.id == id) {
            let mut pointer = self.down.remove(index);
            if let Some(pos) = pos {
                pointer.pos = pos;
            }
            self.released.push(pointer);
        }
    }
}

/// Map a window position (logical pixels, top-left origin) to canvas pixels,
/// through the box the display shows the frame in ([`shown_logical`]):
/// `ratio` device pixels per logical one, `fine` the frame's size in fine
/// pixels (what the display scales), `canvas` its logical size.
pub fn window_to_canvas(
    pos: Vec2,
    window: Vec2,
    ratio: f32,
    fine: (i32, i32),
    canvas: (i32, i32),
) -> (i32, i32) {
    let frame = (fine.0 as f32, fine.1 as f32);
    let (bx, by, bw, bh) = shown_logical((window.x, window.y), ratio, frame).rect();
    let (cw, ch) = (canvas.0 as f32, canvas.1 as f32);
    (
        ((pos.x - bx) * cw / bw).floor() as i32,
        ((pos.y - by) * ch / bh).floor() as i32,
    )
}

/// `hover` if it differs from `last`, which then remembers it.
///
/// `Pointers::hover` holds the cursor every frame, moved or not; games turn
/// only real moves into hover events, so a resting cursor does not keep
/// overriding a keyboard selection.
pub fn hover_moved(last: &mut Option<(i32, i32)>, hover: Option<(i32, i32)>) -> Option<(i32, i32)> {
    if hover == *last {
        return None;
    }
    *last = hover;
    hover
}

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Pointers>()
        .insert_resource(LastInput::starting(starting_kind()))
        .add_systems(
            PreUpdate,
            (update_pointers, track_input).chain().after(InputSystems),
        );
}

/// Follow the last input: a finger, a mouse button or a key.
fn track_input(
    mut last: ResMut<LastInput>,
    pointers: Res<Pointers>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    let touched = pointers.pressed.iter().any(|p| p.id.is_touch());
    let clicked = pointers.pressed.iter().any(|p| !p.id.is_touch());
    let keyed = keys.get_just_pressed().next().is_some();
    if touched || clicked || keyed {
        last.saw(touched, clicked, keyed, pointers.now_ms);
    }
}

#[allow(clippy::too_many_arguments)]
fn update_pointers(
    mut pointers: ResMut<Pointers>,
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut cursor_moves: MessageReader<CursorMoved>,
    mut last_cursor: Local<Option<Vec2>>,
    window: Single<&Window, With<PrimaryWindow>>,
    canvas: Res<PixelCanvas>,
) {
    pointers.now_ms = time.elapsed().as_millis() as u64;
    pointers.pressed.clear();
    pointers.released.clear();
    // Pointer positions are in the page's CSS pixels in the browser (see
    // `web::canvas_css_size`) and in logical window pixels on desktop.
    let size = crate::web::canvas_css_size().map_or(window.size(), |(w, h)| Vec2::new(w, h));
    let ratio = crate::web::pixel_ratio().unwrap_or(window.scale_factor());
    let (fine, logical) = (canvas.canvas.fine_size(), canvas.canvas.size());
    let to_canvas = |pos: Vec2| window_to_canvas(pos, size, ratio, fine, logical);

    // The raw cursor position: `Window::cursor_position` drops positions it
    // thinks are outside the window, which on some browsers (pixel ratio
    // mismatches) includes most of the canvas.
    if let Some(moved) = cursor_moves.read().last() {
        *last_cursor = Some(moved.position);
    }
    let cursor = last_cursor.map(to_canvas);
    pointers.hover = cursor;
    for (button, id) in [
        (MouseButton::Left, PointerId::MouseLeft),
        (MouseButton::Right, PointerId::MouseRight),
    ] {
        if mouse.just_pressed(button)
            && let Some(pos) = cursor
        {
            pointers.press(id, pos);
        }
        if let Some(pos) = cursor {
            pointers.move_to(id, pos);
        }
        if mouse.just_released(button) {
            pointers.release(id, cursor);
        }
    }

    for touch in touches.iter_just_pressed() {
        pointers.press(PointerId::Touch(touch.id()), to_canvas(touch.position()));
    }
    for touch in touches.iter() {
        pointers.move_to(PointerId::Touch(touch.id()), to_canvas(touch.position()));
    }
    for touch in touches
        .iter_just_released()
        .chain(touches.iter_just_canceled())
    {
        pointers.release(
            PointerId::Touch(touch.id()),
            Some(to_canvas(touch.position())),
        );
    }
}

#[cfg(test)]
mod tests {
    use bevy::input::ButtonState;
    use bevy::input::InputPlugin;
    use bevy::input::mouse::MouseButtonInput;
    use bevy::input::touch::{TouchInput, TouchPhase};
    use bevy::time::TimePlugin;

    use super::*;
    use crate::canvas::Canvas;

    /// What a game's `Update` system saw of the pointers in the last frame.
    #[derive(Resource, Default)]
    struct Seen(Vec<(PointerId, (i32, i32))>);

    fn see(pointers: Res<Pointers>, mut seen: ResMut<Seen>) {
        seen.0 = pointers.down.iter().map(|p| (p.id, p.pos)).collect();
    }

    /// The input path of a game: bevy's input systems, the pointers, and a
    /// game reading them in `Update`, as every game's `play` does.
    fn app() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins((TimePlugin, InputPlugin))
            .add_message::<CursorMoved>()
            .insert_resource(PixelCanvas {
                canvas: Canvas::new(400, 350),
                scanlines: false,
            })
            .init_resource::<Seen>()
            .add_plugins(plugin)
            .add_systems(Update, see);
        let window = app
            .world_mut()
            .spawn((Window::default(), PrimaryWindow))
            .id();
        app.update();
        (app, window)
    }

    fn touch(app: &mut App, window: Entity, phase: TouchPhase, at: Vec2) {
        let (id, force) = (7, None);
        let input = TouchInput {
            phase,
            position: at,
            window,
            force,
            id,
        };
        app.world_mut().write_message(input);
    }

    /// `at` in the canvas pixels of the test window.
    fn canvas(app: &mut App, at: Vec2) -> (i32, i32) {
        let world = app.world_mut();
        let window = world.query::<&Window>().single(world).expect("a window");
        let (size, ratio) = (window.size(), window.scale_factor());
        window_to_canvas(at, size, ratio, (400, 350), (400, 350))
    }

    #[test]
    fn a_drag_reaches_the_game_in_the_frame_it_moved() {
        // Round 4 audit: an input that arrives before a frame is in the
        // pointers that frame's `Update` reads (bevy's input systems, then
        // `update_pointers`, both in `PreUpdate`), never a frame later.
        let (mut app, window) = app();
        let finger = PointerId::Touch(7);
        let start = Vec2::new(600.0, 300.0);
        touch(&mut app, window, TouchPhase::Started, start);
        app.update();
        let seen = app.world().resource::<Seen>().0.clone();
        assert_eq!(seen, [(finger, canvas(&mut app, start))], "pressed");
        for step in 1..=5 {
            let at = start + Vec2::new(25.0 * step as f32, -10.0 * step as f32);
            touch(&mut app, window, TouchPhase::Moved, at);
            app.update();
            let seen = app.world().resource::<Seen>().0.clone();
            assert_eq!(seen, [(finger, canvas(&mut app, at))], "move {step}");
        }
        // Several moves in one frame: the game gets the latest.
        let (a, b) = (Vec2::new(700.0, 200.0), Vec2::new(720.0, 180.0));
        touch(&mut app, window, TouchPhase::Moved, a);
        touch(&mut app, window, TouchPhase::Moved, b);
        app.update();
        let seen = app.world().resource::<Seen>().0.clone();
        assert_eq!(seen, [(finger, canvas(&mut app, b))], "the latest move");
    }

    #[test]
    fn a_mouse_drag_reaches_the_game_in_the_frame_it_moved() {
        let (mut app, window) = app();
        let mouse = |app: &mut App, state: ButtonState| {
            let button = MouseButton::Left;
            let input = MouseButtonInput {
                button,
                state,
                window,
            };
            app.world_mut().write_message(input);
        };
        let cursor = |app: &mut App, position: Vec2| {
            let delta = None;
            let moved = CursorMoved {
                window,
                position,
                delta,
            };
            app.world_mut().write_message(moved);
        };
        let start = Vec2::new(640.0, 360.0);
        cursor(&mut app, start);
        mouse(&mut app, ButtonState::Pressed);
        app.update();
        let seen = app.world().resource::<Seen>().0.clone();
        let left = PointerId::MouseLeft;
        assert_eq!(seen, [(left, canvas(&mut app, start))], "pressed");
        let at = Vec2::new(700.0, 300.0);
        cursor(&mut app, at);
        app.update();
        let seen = app.world().resource::<Seen>().0.clone();
        assert_eq!(seen, [(left, canvas(&mut app, at))], "moved");
    }

    #[test]
    fn window_to_canvas_undoes_the_letterbox() {
        // A 400x350 canvas in an 844x390 window: sharp at 1.114x (a whole
        // 1x would keep 81 % of the fit), bars on the sides.
        let window = Vec2::new(844.0, 390.0);
        let map = |at: Vec2| window_to_canvas(at, window, 1.0, (400, 350), (400, 350));
        let (bx, _, bw, bh) = shown_logical((844.0, 390.0), 1.0, (400.0, 350.0)).rect();
        assert_eq!(map(Vec2::new(bx, 0.0)), (0, 0));
        assert_eq!(map(Vec2::new(bx + bw - 0.1, bh - 0.1)), (399, 349));
        assert_eq!(map(Vec2::new(422.0, 195.0)), (200, 175));
        // Left of the canvas (in the bar) maps to a negative x.
        assert!(map(Vec2::new(1.0, 100.0)).0 < 0);
    }

    #[test]
    fn every_canvas_pixel_round_trips_through_the_shown_box() {
        // Phones (CSS px and pixel ratio, upright and sideways) and
        // desktops, with whole and sharp boxes: the middle of each canvas
        // pixel as shown maps back to that pixel, and the box's corners
        // to the canvas's corners.
        let screens = [
            ((390.0, 844.0), 3.0, (256, 504)),
            ((390.0, 844.0), 2.0, (256, 504)),
            ((844.0, 390.0), 3.0, (560, 336)),
            ((390.0, 844.0), 3.0, (360, 640)),
            ((412.0, 915.0), 2.625, (376, 640)),
            ((1280.0, 720.0), 1.0, (720, 430)),
            ((1366.0, 768.0), 1.0, (560, 336)),
            ((1920.0, 1080.0), 1.0, (640, 360)),
            ((2560.0, 1440.0), 1.0, (720, 430)),
            ((1440.0, 900.0), 2.0, (640, 360)),
        ];
        for (screen, ratio, canvas) in screens {
            let window = Vec2::new(screen.0, screen.1);
            let frame = (canvas.0 as f32, canvas.1 as f32);
            let shown = shown_logical(screen, ratio, frame);
            let (bx, by, bw, bh) = shown.rect();
            let (px, py) = (bw / frame.0, bh / frame.1);
            for cx in 0..canvas.0 {
                for cy in [0, canvas.1 / 2, canvas.1 - 1] {
                    let at = Vec2::new(bx + (cx as f32 + 0.5) * px, by + (cy as f32 + 0.5) * py);
                    let got = window_to_canvas(at, window, ratio, canvas, canvas);
                    assert_eq!(got, (cx, cy), "{screen:?} @{ratio} {canvas:?}");
                }
            }
            let corner = |at: Vec2| window_to_canvas(at, window, ratio, canvas, canvas);
            assert_eq!(corner(Vec2::new(bx, by)), (0, 0));
            let far = Vec2::new(bx + bw - 0.01, by + bh - 0.01);
            assert_eq!(corner(far), (canvas.0 - 1, canvas.1 - 1));
        }
    }

    #[test]
    fn a_fine_canvas_maps_to_logical_pixels() {
        // Render scale 2: the display shows the 1120 x 672 fine frame,
        // pointers still land in the 560 x 336 logical canvas.
        let window = Vec2::new(1920.0, 1080.0);
        let shown = shown_logical((1920.0, 1080.0), 1.0, (1120.0, 672.0));
        let (bx, by, bw, bh) = shown.rect();
        let map = |at: Vec2| window_to_canvas(at, window, 1.0, (1120, 672), (560, 336));
        assert_eq!(map(Vec2::new(bx, by)), (0, 0));
        assert_eq!(map(Vec2::new(bx + bw - 0.01, by + bh - 0.01)), (559, 335));
    }

    #[test]
    fn hover_moved_reports_each_new_position_once() {
        let mut last = None;
        assert_eq!(hover_moved(&mut last, None), None);
        assert_eq!(hover_moved(&mut last, Some((3, 4))), Some((3, 4)));
        assert_eq!(hover_moved(&mut last, Some((3, 4))), None);
        assert_eq!(hover_moved(&mut last, Some((5, 4))), Some((5, 4)));
        assert_eq!(last, Some((5, 4)));
    }

    #[test]
    fn pointers_track_press_move_and_release_per_id() {
        let mut pointers = Pointers {
            now_ms: 100,
            ..default()
        };
        pointers.press(PointerId::Touch(1), (10, 10));
        pointers.press(PointerId::Touch(2), (50, 50));
        assert_eq!(pointers.down.len(), 2);
        pointers.move_to(PointerId::Touch(1), (12, 30));
        assert_eq!(pointers.get(PointerId::Touch(1)).unwrap().pos, (12, 30));
        assert_eq!(pointers.get(PointerId::Touch(1)).unwrap().start, (10, 10));
        pointers.release(PointerId::Touch(1), None);
        assert_eq!(pointers.down.len(), 1);
        assert_eq!(pointers.released[0].pos, (12, 30));
        assert_eq!(pointers.released[0].start_ms, 100);
        // Releasing an unknown pointer is ignored.
        pointers.release(PointerId::MouseLeft, Some((0, 0)));
        assert_eq!(pointers.released.len(), 1);
    }

    #[test]
    fn last_input_follows_the_last_pointer_or_key() {
        let mut last = LastInput::starting(InputKind::Keys);
        last.saw(false, true, false, 100);
        assert_eq!(last.kind(), InputKind::Mouse);
        last.saw(true, false, false, 5_000);
        assert_eq!(last.kind(), InputKind::Touch);
        // The browser's mouse copy of that tap changes nothing...
        last.saw(false, true, false, 5_000 + MOUSE_AFTER_TOUCH_MS - 1);
        assert_eq!(last.kind(), InputKind::Touch);
        // ...a real click later does.
        last.saw(false, true, false, 5_000 + MOUSE_AFTER_TOUCH_MS);
        assert_eq!(last.kind(), InputKind::Mouse);
        last.saw(false, false, true, 9_000);
        assert_eq!(last.kind(), InputKind::Keys);
        // A touch beats a mouse press in the same frame; a key beats both.
        last.saw(true, true, false, 10_000);
        assert_eq!(last.kind(), InputKind::Touch);
        last.saw(true, true, true, 20_000);
        assert_eq!(last.kind(), InputKind::Keys);
        // Nothing pressed changes nothing.
        last.saw(false, false, false, 30_000);
        assert_eq!(last.kind(), InputKind::Keys);
    }

    #[test]
    fn the_plugin_tracks_touch_and_keys() {
        use bevy::input::keyboard::{Key, KeyboardInput};
        let (mut app, window) = app();
        let kind = |app: &App| app.world().resource::<LastInput>().kind();
        assert_eq!(kind(&app), InputKind::Keys, "the desktop starts on keys");
        touch(
            &mut app,
            window,
            TouchPhase::Started,
            Vec2::new(600.0, 300.0),
        );
        app.update();
        assert_eq!(kind(&app), InputKind::Touch);
        touch(&mut app, window, TouchPhase::Ended, Vec2::new(600.0, 300.0));
        app.update();
        assert_eq!(kind(&app), InputKind::Touch, "a release is not a new input");
        let key = KeyboardInput {
            key_code: KeyCode::Space,
            logical_key: Key::Space,
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window,
        };
        app.world_mut().write_message(key);
        app.update();
        assert_eq!(kind(&app), InputKind::Keys);
    }

    #[test]
    fn the_desktop_starts_on_keys_and_only_touch_is_touch() {
        use super::InputKind;
        assert_eq!(InputKind::default(), InputKind::Keys);
        assert!(InputKind::Touch.is_touch());
        assert!(!InputKind::Mouse.is_touch() && !InputKind::Keys.is_touch());
    }
}
