//! Mouse and touch input as one list of pointers in canvas pixels.
//!
//! Every finger is its own pointer with its own id, so games can follow
//! several at once (multi-touch); the mouse's left and right buttons are
//! pointers too.

use bevy::input::InputSystems;
use bevy::input::touch::Touches;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::display::PixelCanvas;

/// The kind of input the player used last, so a screen can say "TAP"
/// to a thumb and "PRESS SPACE" to a keyboard
/// (`plans/claude/collection-kit.md`, section 2.2). Games take it as a
/// plain value in `draw`. The desktop starts on [`InputKind::Keys`] (the
/// default); tracking the last input is added in phase 1.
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
/// through the same letterboxed fit the display uses.
pub fn window_to_canvas(pos: Vec2, window: Vec2, canvas: (i32, i32)) -> (i32, i32) {
    let (cw, ch) = (canvas.0 as f32, canvas.1 as f32);
    let (bx, by, bw, bh) = touch::fit_box(window.x, window.y, cw, ch);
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
        .add_systems(PreUpdate, update_pointers.after(InputSystems));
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
    let to_canvas = |pos: Vec2| window_to_canvas(pos, size, canvas.canvas.size());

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
        let size = world
            .query::<&Window>()
            .single(world)
            .expect("a window")
            .size();
        window_to_canvas(at, size, (400, 350))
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
        // A 400x350 canvas in an 844x390 window: 1.114x, bars on the sides.
        let window = Vec2::new(844.0, 390.0);
        let (bx, _, bw, bh) = touch::fit_box(844.0, 390.0, 400.0, 350.0);
        assert_eq!(
            window_to_canvas(Vec2::new(bx, 0.0), window, (400, 350)),
            (0, 0)
        );
        assert_eq!(
            window_to_canvas(Vec2::new(bx + bw - 0.1, bh - 0.1), window, (400, 350)),
            (399, 349)
        );
        assert_eq!(
            window_to_canvas(Vec2::new(422.0, 195.0), window, (400, 350)),
            (200, 175)
        );
        // Left of the canvas (in the bar) maps to a negative x.
        assert!(window_to_canvas(Vec2::new(1.0, 100.0), window, (400, 350)).0 < 0);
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
    fn the_desktop_starts_on_keys_and_only_touch_is_touch() {
        use super::InputKind;
        assert_eq!(InputKind::default(), InputKind::Keys);
        assert!(InputKind::Touch.is_touch());
        assert!(!InputKind::Mouse.is_touch() && !InputKind::Keys.is_touch());
    }
}
