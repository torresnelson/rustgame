//! Named synergies on screen (round sixteen, `plans/claude/skyfire-round16.md`,
//! 2.7): a pod that would form one wears its sigil, and while the pods
//! rest a card under them names it and says what it does; a banner when
//! one forms; the sigils held on the HUD's item row (the CARGO box
//! sideways, the field's foot upright) and in the pause list.
//!
//! The rules are the core's (`synergy::forms`, `Field::synergies`); this
//! module only asks them, through [`Game::pod_synergy`] and
//! [`Game::held_synergies`].

use super::*;
use skyfire_core::synergy::{self, Synergy};

/// A synergy's sigil is this many logical px square at scale 1 (the
/// trait sigil's 12 x 12 art px, as the fracture sigils).
pub const SYNERGY_MARK: i32 = 12;
/// The upright foot row gives held synergies at most this many of its
/// `STRIP_ITEMS` slots (the latest items keep the rest).
pub const STRIP_SYNERGIES: usize = 3;
/// A pod that would form a synergy wears its sigil this far above the
/// pod's centre (the sigil's top): clear of the icon's bob.
pub const POD_SIGIL_ABOVE: i32 = 26;
/// The pod card: its top on the field (field px), just under the `TAKE
/// ONE` hint, and its height, two scale 2 lines.
pub const CARD_TOP: i32 = PEDESTAL_Y as i32 + 32;
pub const CARD_H: i32 = 44;
/// The card's box takes the field's width less this each side: 230 px
/// inside its frame, so an `about` of up to 19 characters (226 px)
/// reads at scale 2 (a longer one drops to scale 1).
pub const CARD_INSET: i32 = 2;
/// The card's title, cut into its top edge.
pub const SYNERGY_WORD: &str = "SYNERGY";
/// A synergy banner's message text starts with this, then the name; the
/// plate shows the name between two sigils and what it does under it.
pub const BANNER_KEY: &str = "SYNERGY: ";

/// The banner message for `synergy` forming (`SYNERGY: SKEWER`), for
/// `Game::show`.
pub fn banner_key(synergy: Synergy) -> String {
    format!("{BANNER_KEY}{}", synergy.name())
}

/// The synergy a banner message names, if it is a synergy's.
pub fn from_banner(text: &str) -> Option<Synergy> {
    let name = text.strip_prefix(BANNER_KEY)?;
    Synergy::ALL.into_iter().find(|s| s.name() == name)
}

/// Draw `synergy`'s sigil with its top left at `at` (logical), at
/// `scale`; the rect it covers: its hexagon in LINK aqua
/// (`hibit_marks::synergy_sigil`), the six told apart by their glyphs,
/// never by colour alone.
pub(crate) fn draw_sigil(
    canvas: &mut Canvas,
    synergy: Synergy,
    at: (i32, i32),
    scale: i32,
    area: Rect,
) -> Rect {
    let size = SYNERGY_MARK * scale;
    let rect = Rect::new(at.0, at.1, size, size);
    let sigil = crate::sprites::hibit_marks::synergy_sigil(synergy);
    if retro8::on(canvas) {
        retro8::screens::sigil(canvas, &sigil, at, scale, area);
    } else {
        sigil.draw(canvas, at, scale, area);
    }
    #[cfg(test)]
    log::with(|log| log.synergies.push((synergy, rect)));
    rect
}

impl Game {
    /// The synergy taking `item` from a pod would form now, if any
    /// (`synergy::forms` with the gun and the items held).
    pub fn pod_synergy(&self, item: Item) -> Option<Synergy> {
        synergy::forms(self.field.ship.family, &self.field.items, item)
    }

    /// The synergies held now, as the core lists them.
    pub fn held_synergies(&self) -> Vec<Synergy> {
        self.field.synergies()
    }

    /// The pod the card speaks for, and its synergy: while the pods of
    /// a salvage or a dock rest, the one nearest the ship (across) of
    /// those that would form a synergy.
    pub fn card_pod(&self) -> Option<(Pedestal, Synergy)> {
        let field = &self.field;
        let calm = matches!(field.leg, Leg::Salvage | Leg::Dock(_));
        let resting = field.pedestals.iter().all(Pedestal::stopped);
        if !calm || !resting || self.phase != Phase::Playing {
            return None;
        }
        let ship = field.ship.x;
        field
            .pedestals
            .iter()
            .filter_map(|pod| self.pod_synergy(pod.item).map(|s| (*pod, s)))
            .min_by(|(a, _), (b, _)| (a.x - ship).abs().total_cmp(&(b.x - ship).abs()))
    }

    /// The pod card's box on the field `area` (canvas px).
    pub fn card_rect(area: Rect) -> Rect {
        Rect::new(
            area.x + CARD_INSET,
            area.y + CARD_TOP,
            area.w - 2 * CARD_INSET,
            CARD_H,
        )
    }

    /// The sigil over a pod at `(x, y)` (canvas px) that would form a
    /// synergy.
    pub(super) fn draw_pod_sigil(
        &self,
        canvas: &mut Canvas,
        pod: &Pedestal,
        at: (i32, i32),
        area: Rect,
    ) {
        if let Some(synergy) = self.pod_synergy(pod.item) {
            let top = (at.0 - SYNERGY_MARK / 2, at.1 - POD_SIGIL_ABOVE);
            draw_sigil(canvas, synergy, top, 1, area);
        }
    }

    /// The pod card: `SYNERGY` cut into its top edge, the sigil and the
    /// name in gold, what it does under them, steady (the hint above it
    /// blinks).
    pub(super) fn draw_synergy_card(&self, canvas: &mut Canvas, area: Rect) {
        let Some((_, synergy)) = self.card_pod() else {
            return;
        };
        let rect = Self::card_rect(area);
        draw_box(canvas, rect, Some(SYNERGY_WORD));
        let name = synergy.name();
        let (w, _) = pixelfont::text_size(name, 2);
        let group = SYNERGY_MARK + 4 + w;
        let left = rect.x + (rect.w - group) / 2;
        let row = rect.y + 13;
        draw_sigil(canvas, synergy, (left, row - SYNERGY_MARK / 2), 1, area);
        label(canvas, name, (left + SYNERGY_MARK + 4, row - 7), GOLD, 2);
        let about = synergy.about();
        let size = fit(about, rect.w - 6, Small::ItemLine);
        let middle = rect.x + rect.w / 2;
        centered(canvas, about, (middle, rect.y + 31), WHITE, size);
    }

    /// A synergy banner's title line: the name between two sigils.
    pub(super) fn draw_synergy_title(
        &self,
        canvas: &mut Canvas,
        synergy: Synergy,
        (middle, y): (i32, i32),
        area: Rect,
    ) {
        let name = synergy.name();
        let rect = title(canvas, name, (middle, y), GOLD, 2);
        let top = y - SYNERGY_MARK / 2;
        draw_sigil(canvas, synergy, (rect.x - 6 - SYNERGY_MARK, top), 1, area);
        draw_sigil(canvas, synergy, (rect.x + rect.w + 6, top), 1, area);
    }
}
