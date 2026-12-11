//! Checks on the text a screen drew and on its buttons
//! (`plans/claude/collection-kit.md`, section 2.2). Each takes the
//! canvas's text record ([`Canvas::said`], after
//! [`Canvas::record_text`]) and returns the misses, empty when all is
//! well, so a game test is one `assert!(misses.is_empty(), "{misses:#?}")`.

use pixelfont::Rect;
use touch::phone::{CRITICAL_SCALE, TARGET_FLOOR_CSS, cap_css, check_targets, on_canvas, overlap};

use super::SOUND;
use crate::canvas::{Canvas, Said};
use crate::pixel::measure::TEXT;
use crate::pixel::palette::contrast;
use crate::pixel::text::drawable;
use crate::pointer::InputKind;

/// Words that name a key, a mouse or a keyboard action: none may show on
/// a touch screen ([`check_prompts`]). `SPACE` is among them, so a game
/// that says it otherwise (a place name) leaves that line out of the
/// record it checks.
pub const KEY_WORDS: [&str; 10] = [
    "PRESS", "KEY", "KEYS", "ENTER", "CLICK", "SPACE", "SPACEBAR", "ESC", "ARROWS", "MOUSE",
];

/// Words of a line that offers another game ([`check_game_over`]).
pub const RESTART_WORDS: [&str; 3] = ["AGAIN", "RESTART", "RETRY"];

/// Whether `line` holds `word` (one word or several) as whole words.
pub fn holds_word(line: &str, word: &str) -> bool {
    let edge = |c: Option<char>| !c.is_some_and(|c| c.is_ascii_alphanumeric());
    line.match_indices(word).any(|(at, _)| {
        edge(line[..at].chars().next_back()) && edge(line[at + word.len()..].chars().next())
    })
}

/// Lines that miss the collection's text rules on a canvas (pass
/// `touch::phone::CAP_FLOOR_CSS` as `floor`): every character in the
/// font, scale 1 or 2 only (the retro rule), capitals at least `floor`
/// CSS px on the phone, the line wholly on the canvas, no two lines
/// overlapping (a line drawn twice in the same place is one line), and
/// text contrast of at least [`TEXT`] against its lowest-contrast
/// background pixel (the pixels in its box that are neither its colour
/// nor its shadow's; against the outline when it has one).
pub fn check_text(said: &[Said], canvas: &Canvas, floor: f32) -> Vec<String> {
    let size = canvas.size();
    let mut misses = Vec::new();
    for (i, line) in said.iter().enumerate() {
        let name = format!("{:?} at {:?}", line.text, line.rect);
        if !drawable(&line.text) {
            misses.push(format!("{name}: a character the font lacks"));
        }
        if !(1..=2).contains(&line.scale) {
            misses.push(format!("{name}: scale {}, not 1 or 2", line.scale));
        }
        let cap = cap_css(line.scale, size);
        if cap < floor {
            misses.push(format!(
                "{name}: capitals {cap:.1} CSS px, under {floor} on {size:?}"
            ));
        }
        if !on_canvas(line.rect, size) {
            misses.push(format!("{name}: leaves the {size:?} canvas"));
        }
        for other in &said[i + 1..] {
            let same = other.text == line.text && other.rect == line.rect;
            if !same && overlap(line.rect, other.rect) {
                misses.push(format!("{name}: overlaps {:?}", other.text));
            }
        }
        if let Some(ratio) = text_contrast(canvas, line)
            && ratio < TEXT
        {
            misses.push(format!("{name}: contrast {ratio:.2}, under {TEXT}"));
        }
    }
    misses
}

/// A line's lowest contrast against what is under and between its
/// letters (see [`check_text`]); `None` when nothing of it is on the
/// canvas or it has no letters.
pub fn text_contrast(canvas: &Canvas, line: &Said) -> Option<f32> {
    if line.text.trim().is_empty() {
        return None;
    }
    if let Some(outline) = line.outline {
        return Some(contrast(line.color, outline));
    }
    let (width, height) = canvas.size();
    let Rect { x, y, w, h } = line.rect;
    let mut worst = None::<f32>;
    for py in y.max(0)..(y + h).min(height) {
        for px in x.max(0)..(x + w).min(width) {
            let Some(ground) = canvas.get(px, py) else {
                continue;
            };
            if ground == line.color || Some(ground) == line.shadow {
                continue;
            }
            let ratio = contrast(line.color, ground);
            worst = Some(worst.map_or(ratio, |w| w.min(ratio)));
        }
    }
    worst
}

/// Decision lines under the critical scale: every line holding one of
/// the game's decision `words` (its start, restart and choice prompts,
/// `SCORE` and `BEST` on the game over panel) must be at
/// [`CRITICAL_SCALE`] or more. HUD labels ([`Said::label`], from
/// `widgets::hud_label` and so every `widgets::stat_box`) name a value
/// and decide nothing: they pass at scale 1, the value under them
/// being at the critical scale. The generic form of Skyfire's
/// `decision_text_is_scale_two_on_every_screen`.
pub fn check_decision_text(said: &[Said], words: &[&str]) -> Vec<String> {
    said.iter()
        .filter(|line| line.scale < CRITICAL_SCALE && !line.label)
        .filter_map(|line| {
            let word = words.iter().find(|w| holds_word(&line.text, w))?;
            Some(format!(
                "{:?}: holds {word:?} at scale {}, under {CRITICAL_SCALE}",
                line.text, line.scale
            ))
        })
        .collect()
}

/// Lines in the wrong words for `input`: on a touch screen any
/// [`KEY_WORDS`] (`PRESS ENTER`, `CLICK`, `SPACE`); for keys, a line
/// that says `TAP` and names no key (the player has nothing to tap).
/// A mouse player may read either.
pub fn check_prompts(said: &[Said], input: InputKind) -> Vec<String> {
    let key = |text: &str| KEY_WORDS.iter().find(|w| holds_word(text, w)).copied();
    said.iter()
        .filter_map(|line| match input {
            InputKind::Touch => key(&line.text)
                .map(|word| format!("{:?}: says {word:?} on a touch screen", line.text)),
            InputKind::Keys => (holds_word(&line.text, "TAP") && key(&line.text).is_none())
                .then(|| format!("{:?}: says TAP to a keyboard", line.text)),
            InputKind::Mouse => None,
        })
        .collect()
}

/// What a game over screen lacks of a score line (`SCORE` and a digit),
/// a best line (`BEST` and a digit) and a restart line (one of
/// [`RESTART_WORDS`]).
pub fn check_game_over(said: &[Said]) -> Vec<String> {
    let digit = |text: &str| text.chars().any(|c| c.is_ascii_digit());
    let has = |word: &str| {
        said.iter()
            .any(|line| holds_word(&line.text, word) && digit(&line.text))
    };
    let mut misses = Vec::new();
    if !has("SCORE") {
        misses.push("no score line (SCORE and its value)".to_owned());
    }
    if !has("BEST") {
        misses.push("no best line (BEST and its value)".to_owned());
    }
    let restart = said
        .iter()
        .any(|line| RESTART_WORDS.iter().any(|w| holds_word(&line.text, w)));
    if !restart {
        misses.push(format!("no restart line (one of {RESTART_WORDS:?})"));
    }
    misses
}

/// What a layout's buttons lack of a sound (mute) button
/// ([`SOUND`], from `widgets::sound_button`): one there,
/// on the canvas, at least [`TARGET_FLOOR_CSS`] on the phone (it is a
/// secondary button). Call it for each layout of a game with sound.
pub fn check_mute(buttons: &[(&str, Rect)], canvas_size: (i32, i32)) -> Vec<String> {
    let sound: Vec<_> = buttons
        .iter()
        .copied()
        .filter(|&(name, _)| name == SOUND)
        .collect();
    if sound.is_empty() {
        return vec![format!("no {SOUND:?} button on the {canvas_size:?} layout")];
    }
    check_targets(&sound, canvas_size, TARGET_FLOOR_CSS)
}

#[cfg(test)]
mod tests;
