//! Whether the player can see the game and is playing it: the page hidden
//! (another tab or app) or the window minimised or covered, and keyboard
//! focus lost. Games pause on [`Focus::just_lost`] and stop their clock
//! while [`Focus::hidden`] (see [`crate::clock::steps_due_unless`]).
//!
//! Set from bevy's `WindowOccluded` and `WindowFocused` messages; on the web
//! winit sends the first on `visibilitychange` and the second on the
//! canvas's `focus` and `blur`. A hidden tab is not frozen by the browser:
//! bevy keeps updating on a throttled timer (about once a second), so a game
//! that ignored this would run on in slow motion.
//!
//! In the browser the canvas may start without focus until the first click
//! or tap, so being unfocused is only a reason to pause at the moment it
//! happens ([`Focus::just_lost`]), never a state that stops the clock.

use bevy::prelude::*;
use bevy::window::{WindowFocused, WindowOccluded};

/// The page's or window's visibility and focus, updated each frame in
/// `PreUpdate`. The default is visible and focused, so games that never
/// read it behave as before.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Focus {
    /// The page is hidden or the window occluded or minimised.
    pub hidden: bool,
    /// The canvas or window does not have keyboard focus.
    pub unfocused: bool,
    lost: bool,
}

impl Focus {
    /// Hidden or unfocused now.
    pub fn away(&self) -> bool {
        self.hidden || self.unfocused
    }

    /// True only on the frame the page was hidden or the window lost focus
    /// after having it: the moment to pause.
    pub fn just_lost(&self) -> bool {
        self.lost
    }

    /// The state after this frame's `changes`, in the order they came; a
    /// loss counts even if it was undone within the frame.
    fn next(self, changes: impl IntoIterator<Item = Change>) -> Self {
        let mut next = Self {
            lost: false,
            ..self
        };
        for change in changes {
            match change {
                Change::Hidden(hidden) => {
                    next.lost |= hidden && !next.hidden;
                    next.hidden = hidden;
                }
                Change::Focused(focused) => {
                    next.lost |= !focused && !next.unfocused;
                    next.unfocused = !focused;
                }
            }
        }
        next
    }
}

/// One visibility or focus message.
#[derive(Clone, Copy, Debug)]
enum Change {
    Hidden(bool),
    Focused(bool),
}

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Focus>()
        .add_systems(PreUpdate, update_focus);
}

fn update_focus(
    mut focus: ResMut<Focus>,
    mut occluded: MessageReader<WindowOccluded>,
    mut focused: MessageReader<WindowFocused>,
) {
    let changes = occluded
        .read()
        .map(|message| Change::Hidden(message.occluded))
        .chain(
            focused
                .read()
                .map(|message| Change::Focused(message.focused)),
        );
    let next = focus.next(changes);
    focus.set_if_neq(next);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        let mut app = App::new();
        app.add_message::<WindowOccluded>()
            .add_message::<WindowFocused>()
            .add_plugins(plugin);
        app.update();
        app
    }

    fn focus(app: &App) -> Focus {
        *app.world().resource::<Focus>()
    }

    fn occlude(app: &mut App, occluded: bool) {
        let window = Entity::PLACEHOLDER;
        app.world_mut()
            .write_message(WindowOccluded { window, occluded });
    }

    fn set_focus(app: &mut App, focused: bool) {
        let window = Entity::PLACEHOLDER;
        app.world_mut()
            .write_message(WindowFocused { window, focused });
    }

    #[test]
    fn starts_visible_and_focused() {
        let app = app();
        assert_eq!(focus(&app), Focus::default());
        assert!(!focus(&app).away());
        assert!(!focus(&app).just_lost());
    }

    #[test]
    fn hiding_the_page_is_lost_for_one_frame_only() {
        let mut app = app();
        occlude(&mut app, true);
        app.update();
        assert!(focus(&app).hidden);
        assert!(focus(&app).away());
        assert!(focus(&app).just_lost());
        app.update();
        assert!(focus(&app).hidden);
        assert!(!focus(&app).just_lost());
        // Shown again: present, and nothing lost.
        occlude(&mut app, false);
        app.update();
        assert!(!focus(&app).away());
        assert!(!focus(&app).just_lost());
    }

    #[test]
    fn losing_focus_after_having_it_is_lost_once() {
        let mut app = app();
        set_focus(&mut app, false);
        app.update();
        assert!(focus(&app).unfocused);
        assert!(!focus(&app).hidden);
        assert!(focus(&app).just_lost());
        app.update();
        assert!(!focus(&app).just_lost());
        // Another blur while already unfocused is not a new loss.
        set_focus(&mut app, false);
        app.update();
        assert!(!focus(&app).just_lost());
        set_focus(&mut app, true);
        app.update();
        assert!(!focus(&app).away());
        assert!(!focus(&app).just_lost());
    }

    #[test]
    fn hiding_an_unfocused_page_is_still_a_loss() {
        let start = Focus {
            unfocused: true,
            ..default()
        };
        let next = start.next([Change::Hidden(true)]);
        assert!(next.hidden && next.unfocused && next.just_lost());
    }

    #[test]
    fn blur_and_hide_in_one_frame_are_one_loss() {
        let next = Focus::default().next([Change::Focused(false), Change::Hidden(true)]);
        assert!(next.just_lost());
        assert!(!next.next([]).just_lost());
    }

    #[test]
    fn a_quick_hide_and_show_in_one_frame_still_pauses() {
        let next = Focus::default().next([Change::Hidden(true), Change::Hidden(false)]);
        assert!(!next.hidden);
        assert!(next.just_lost());
    }
}
