//! A game's evidence report: its screenshot set, art sheets, flash
//! strips, effects and music saved as pictures and WAVs, each with its
//! measurements against the collection's thresholds
//! (`plans/claude/collection-kit.md`, section 2.7). A game's `evidence`
//! test drives one [`Evidence`]; it writes nothing unless
//! [`shots::ENV`](super::shots::ENV) names a folder, like [`Shots`].
//!
//! Every measurement is the kit's own check, run as a game's
//! `game/tests/kit.rs` runs it: the art checks of
//! [`registry`](super::registry) and [`measure`](super::measure) (K1),
//! one art pixel size on each screen ([`check_one_grid`]), the hue shift
//! of every sub-palette in the art (a note, not a FAIL: [`flat_ramps`]),
//! the sheets and colour-blind copies of [`sheet`] and
//! [`cvd`](super::cvd) (K2), the text, prompt and touch checks of
//! [`widgets`](crate::widgets) and `touch::phone` (K4), `sfx`'s
//! [`check_effects`] and the music [`kit`]. [`Evidence::finish`] writes
//! into the folder:
//!
//! - `<game>-evidence.csv`: one row a screen ([`CSV_HEADER`]);
//! - `<game>-evidence.md`: the summary, every value against its
//!   threshold, a `- FAIL` line for each miss, and what was not measured;
//! - `<game>-sounds.csv` and `<game>-sounds/*.wav` (after
//!   [`Evidence::effects`]), `<game>-music/*.wav` (after
//!   [`Evidence::music`]);
//! - the pictures: `<game>-<screen>.ppm`, `<game>-sheet-<family>*.ppm`
//!   and `<game>-strip-<name>.ppm`.
//!
//! A game's evidence test, in `game/tests/kit.rs`:
//!
//! ```ignore
//! #[test]
//! fn evidence() {
//!     let Some(mut evidence) = Evidence::from_env("flap") else {
//!         return;
//!     };
//!     for (name, canvas, layout) in screenshot_set() {
//!         let buttons: Vec<Rect> = layout.buttons().map(|b| b.rect).collect();
//!         evidence.screen(&name, &canvas, &Frame { field: layout.field, buttons: &buttons });
//!     }
//!     evidence.sheet("cast", &sprites::art(), &palette::GROUNDS);
//!     evidence.strip_canvases("crash", &crash_frames(), landscape().field);
//!     evidence.effects(&sounds::sounds(), &["over"]);
//!     evidence.music(&music::tracks(), &CueNames::default(), MUSIC_BUDGET);
//!     evidence.finish();
//! }
//! ```

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use pixelfont::Rect;
use sfx::measure::{PEAK_MAX, PEAK_MIN, check_effects, largest_step, phone_share, sub_share};
use touch::phone::{
    CAP_FLOOR_CSS, TARGET_CSS, TARGET_FLOOR_CSS, cap_css, check_targets, target_css,
};

use super::cvd::{CVD_APART, CVD_HUE_APART, GREY_APART, check_grey_pairs};
use super::measure::{
    FIELD_COLOURS, FIELD_MAX, FIELD_SHARE, FLASH_LIMIT, HUE_FLAT, TEXT, check_colour_budget,
    check_hard, check_one_grid, colours, flashes, flat_ramps, mean_luminance, off_master,
    worst_second,
};
use super::palette::{Palette, contrast};
use super::registry::{
    ART_MARGIN, Art, check_budgets, check_draws_inside, check_frames, check_layers, check_master,
};
use super::sheet;
use super::shots::Shots;
use crate::canvas::{Canvas, Rgb, Said};
use crate::music::Track;
use crate::music::cues::CueNames;
use crate::music::kit::{self, MUSIC_PEAK, check_loops, check_memory, check_sheet};
use crate::pointer::InputKind;
use crate::widgets::{
    check_decision_text, check_game_over, check_prompts, check_text, text_contrast,
};

/// The variable naming the game whose saved screenshots `evidence.sh`
/// measures when the game has no `evidence` test yet (its fallback): the
/// pictures alone, without text, buttons or a field.
pub const PICTURES_ENV: &str = "RUSTGAME_EVIDENCE_PICTURES";

/// The columns of `<game>-evidence.csv`, one row a screen. Counts are
/// whole numbers, sizes CSS px on the phone (`touch::phone`) to two
/// decimals; a field is empty where it was not measured (no text record,
/// no buttons).
pub const CSV_HEADER: &str = "screen,input,width,height,colours,field_colours,off_master,\
blended,scale,text_lines,smallest_cap_css,lines_under_floor,worst_text_contrast,\
buttons,smallest_target_css,misses";

/// Frames a row of a flash strip's picture.
pub const STRIP_COLS: usize = 8;

/// What a screen holds besides its pixels: the field (where colour
/// budgets and flashes are measured) and the touch targets (sized against
/// `touch::phone`'s floors). Not the hi-bit [`Frame`](super::Frame).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame<'a> {
    pub field: Rect,
    pub buttons: &'a [Rect],
}

/// The text a screen said, measured ([`Canvas::said`]).
#[derive(Clone, Debug, PartialEq)]
struct Text {
    lines: usize,
    smallest_cap: Option<f32>,
    under_floor: usize,
    worst_contrast: Option<f32>,
}

/// One screen's row.
#[derive(Clone, Debug, PartialEq)]
struct Screen {
    name: String,
    input: InputKind,
    size: (i32, i32),
    colours: usize,
    field: BTreeSet<Rgb>,
    off_master: usize,
    blended: usize,
    scale: i32,
    text: Option<Text>,
    buttons: usize,
    smallest_target: Option<f32>,
    misses: Vec<String>,
}

/// One art family's sheet and its art checks.
#[derive(Clone, Debug, PartialEq)]
struct Family {
    name: String,
    entries: usize,
    frames: usize,
    grounds: usize,
    misses: Vec<String>,
}

/// One flash strip.
#[derive(Clone, Debug, PartialEq)]
struct Strip {
    name: String,
    steps: usize,
    flashes: usize,
    worst: usize,
}

/// One effect's measurements.
#[derive(Clone, Debug, PartialEq)]
struct Effect {
    name: String,
    seconds: f32,
    peak: f32,
    rms_db: f32,
    phone_db: f32,
    sub_db: f32,
    step: f32,
}

/// The effects and their misses.
#[derive(Clone, Debug, PartialEq)]
struct Effects {
    rows: Vec<Effect>,
    misses: Vec<String>,
}

/// The music's table, misses and WAVs.
#[derive(Clone, Debug, PartialEq)]
struct Music {
    tracks: usize,
    table: String,
    wavs: usize,
    misses: Vec<String>,
}

/// One game's evidence: where its pictures go, and every measurement
/// taken so far.
#[derive(Clone, Debug, PartialEq)]
pub struct Evidence {
    shots: Shots,
    input: InputKind,
    words: Vec<String>,
    budget: (usize, f32, usize),
    grid: i32,
    screens: Vec<Screen>,
    ramps: Vec<(String, Palette)>,
    families: Vec<Family>,
    strips: Vec<Strip>,
    effects: Option<Effects>,
    music: Option<Music>,
    checks: Vec<(String, Vec<String>)>,
    grey: Option<Vec<GreyPair>>,
    notes: Vec<String>,
}

/// One pair the player must tell apart in plain grey, measured
/// ([`Evidence::grey_pairs`]).
#[derive(Clone, Debug, PartialEq)]
struct GreyPair {
    a: String,
    b: String,
    ratio: f32,
}

impl Evidence {
    /// Evidence of `game` into the folder [`shots::ENV`](super::shots::ENV)
    /// names, or `None` in a normal test run.
    pub fn from_env(game: &str) -> Option<Self> {
        Shots::from_env(game).map(Self::new)
    }

    /// Evidence into the pictures' folder of `shots`: screens drawn for
    /// the keyboard, no decision words, the collection's field colour
    /// budget.
    pub fn new(shots: Shots) -> Self {
        Self {
            shots,
            input: InputKind::Keys,
            words: Vec::new(),
            budget: (FIELD_COLOURS, FIELD_SHARE, FIELD_MAX),
            grid: 1,
            screens: Vec::new(),
            ramps: Vec::new(),
            families: Vec::new(),
            strips: Vec::new(),
            effects: None,
            music: None,
            checks: Vec::new(),
            grey: None,
            notes: Vec::new(),
        }
    }

    /// Where the pictures go.
    pub fn shots(&self) -> &Shots {
        &self.shots
    }

    /// The input the next screens are drawn for (the `InputKind` the game
    /// passed its `draw`): their prompts are checked against it
    /// ([`check_prompts`]). `Keys` until
    /// set.
    pub fn input(&mut self, input: InputKind) {
        self.input = input;
    }

    /// The game's decision words (start, restart and choice prompts):
    /// every line holding one must be at scale 2
    /// ([`check_decision_text`]).
    /// None until set.
    pub fn decision_words(&mut self, words: &[&str]) {
        self.words = words.iter().map(|w| (*w).to_owned()).collect();
    }

    /// The game's own field colour budget (`measure::FIELD_COLOURS`,
    /// `FIELD_SHARE` and `FIELD_MAX` until set; see
    /// [`check_colour_budget`]).
    pub fn colour_budget(&mut self, budget: usize, share: f32, max: usize) {
        self.budget = (budget, share, max);
    }

    /// The game's art pixel in logical px (1 until set; 2 for a game
    /// drawn at one art scale of 2): what [`check_one_grid`] holds every
    /// screen's art to.
    pub fn grid(&mut self, grid: i32) {
        self.grid = grid;
    }

    /// Save screen `name` (for example `"portrait-playing"`) and measure
    /// it: colours on the canvas and on the field, off-master colours,
    /// blends and render scale ([`check_hard`]); with a draw record, one
    /// art pixel size ([`check_one_grid`] at [`Evidence::grid`]); with a text record
    /// (`canvas.record_text(true)` before drawing), every line's
    /// capitals on the phone and contrast ([`check_text`]), its prompts
    /// for the input in use, the decision words, and, on a screen whose
    /// name has an `over` part (`landscape-over`), the game over lines
    /// ([`check_game_over`]); with buttons, their size on the phone
    /// against `touch::phone::TARGET_FLOOR_CSS`.
    pub fn screen(&mut self, name: &str, canvas: &Canvas, frame: &Frame) {
        self.shots.save(name, canvas);
        let size = canvas.size();
        let whole = Rect::new(0, 0, size.0, size.1);
        let mut misses = check_hard(canvas);
        misses.extend(check_one_grid(canvas, self.grid));
        let off = off_master(canvas, whole);
        if let Some(&(c, at)) = off.first() {
            misses.push(format!(
                "{} colours off the master palette, first {c:?} at {at:?}",
                off.len()
            ));
        }
        let recorded = canvas.recording_text() || !canvas.said().is_empty();
        let text = recorded.then(|| {
            let said = canvas.said();
            misses.extend(check_text(said, canvas, CAP_FLOOR_CSS));
            misses.extend(check_prompts(said, self.input));
            let words: Vec<&str> = self.words.iter().map(String::as_str).collect();
            misses.extend(check_decision_text(said, &words));
            if name.split('-').any(|part| part == "over") {
                misses.extend(check_game_over(said));
            }
            measure_text(said, canvas)
        });
        let named: Vec<(String, Rect)> = (frame.buttons.iter().enumerate())
            .map(|(i, &rect)| (format!("button {i}"), rect))
            .collect();
        let named: Vec<(&str, Rect)> = named.iter().map(|(n, r)| (n.as_str(), *r)).collect();
        misses.extend(check_targets(&named, size, TARGET_FLOOR_CSS));
        let smallest_target = (frame.buttons.iter())
            .map(|&rect| target_css(rect, size))
            .reduce(f32::min);
        self.screens.push(Screen {
            name: name.to_owned(),
            input: self.input,
            size,
            colours: colours(canvas, whole).len(),
            field: colours(canvas, frame.field),
            off_master: off.len(),
            blended: canvas.blended(),
            scale: canvas.scale(),
            text,
            buttons: frame.buttons.len(),
            smallest_target,
            misses,
        });
    }

    /// The preview sheet of one art family on the game's ground tones,
    /// saved as `sheet-<family>` with its colour-blind copies
    /// ([`Shots::save_sheet`]), and the family's art checks:
    /// [`check_layers`], [`check_budgets`], [`check_frames`],
    /// [`check_master`] and [`check_draws_inside`]. Sizes against hit
    /// boxes and reserved hues need the game's rules: pass
    /// [`check_sizes`](super::registry::check_sizes) and
    /// [`check_reserved`](super::registry::check_reserved) to
    /// [`Evidence::check`]. Every sub-palette the art uses joins the hue
    /// shift report ([`Evidence::hue_notes`]).
    pub fn sheet(&mut self, family: &str, art: &[Art], grounds: &[Rgb]) {
        for a in art {
            let layers = a.frames.iter().flatten();
            let mut own: Vec<Palette> = Vec::new();
            for layer in layers {
                if !own.contains(&layer.palette) {
                    own.push(layer.palette);
                }
            }
            for (i, &palette) in own.iter().enumerate() {
                if self.ramps.iter().any(|(_, p)| *p == palette) {
                    continue;
                }
                let name = match i {
                    0 => a.name.to_owned(),
                    _ => format!("{}/{i}", a.name),
                };
                self.ramps.push((name, palette));
            }
        }
        if !art.is_empty() {
            let name = format!("sheet-{family}");
            self.shots.save_sheet(&name, &sheet::sheet(art, grounds));
        }
        let mut misses = check_layers(art);
        misses.extend(check_budgets(art));
        misses.extend(check_frames(art));
        misses.extend(check_master(art));
        misses.extend(check_draws_inside(art));
        self.families.push(Family {
            name: family.to_owned(),
            entries: art.len(),
            frames: art.iter().map(|a| a.frames.len()).sum(),
            grounds: grounds.len(),
            misses,
        });
    }

    /// A flash count over a run of mean luminances, one a step
    /// ([`flashes`]), and its worst second against
    /// [`FLASH_LIMIT`].
    pub fn strip(&mut self, name: &str, lums: &[f32]) {
        let at = flashes(lums);
        self.strips.push(Strip {
            name: name.to_owned(),
            steps: lums.len(),
            flashes: at.len(),
            worst: worst_second(&at),
        });
    }

    /// A frame strip of `rect` over `frames`, one a step: saved as
    /// `strip-<name>` ([`sheet::strip`], [`STRIP_COLS`] to a row), with
    /// the flash count of `rect`'s mean luminance ([`Evidence::strip`]).
    pub fn strip_canvases(&mut self, name: &str, frames: &[Canvas], rect: Rect) {
        if !frames.is_empty() {
            let picture = sheet::strip(frames, rect, STRIP_COLS);
            self.shots.save(&format!("strip-{name}"), &picture);
        }
        let lums: Vec<f32> = frames.iter().map(|c| mean_luminance(c, rect)).collect();
        self.strip(name, &lums);
    }

    /// The game's effects (its `sounds()`): [`check_effects`] with the
    /// effects `long` names allowed past a second, each effect's
    /// length, peak, RMS, phone and deep shares (dB), and a WAV of each
    /// in `<game>-sounds/`.
    pub fn effects(&mut self, sounds: &[(&str, Vec<f32>)], long: &[&str]) {
        let dir = self.folder("sounds");
        let mut rows = Vec::new();
        for (name, samples) in sounds {
            write(&dir.join(format!("{name}.wav")), &sfx::wav_bytes(samples));
            rows.push(Effect {
                name: (*name).to_owned(),
                seconds: samples.len() as f32 / sfx::SAMPLE_RATE as f32,
                peak: sfx::peak(samples),
                rms_db: sfx::db(sfx::rms(samples)),
                phone_db: phone_share(samples),
                sub_db: sub_share(samples),
                step: largest_step(samples),
            });
        }
        self.effects = Some(Effects {
            rows,
            misses: check_effects(sounds, long),
        });
    }

    /// The game's cue sheet: WAVs of every track in `<game>-music/`
    /// ([`kit::write_wavs`]), its [`kit::mix_table`], and
    /// [`check_sheet`] under `names`, [`check_loops`] and
    /// [`check_memory`] against `budget` samples
    /// ([`kit::MUSIC_BUDGET`] for an action game). The effects over the
    /// music need the game's leads: pass [`kit::check_mix`] to
    /// [`Evidence::check`].
    pub fn music(&mut self, tracks: &[Track], names: &CueNames, budget: usize) {
        let dir = self.folder("music");
        let wavs = kit::write_wavs(tracks, &dir)
            .unwrap_or_else(|e| panic!("cannot write {}: {e}", dir.display()));
        let mut misses = check_sheet(tracks, names);
        misses.extend(check_loops(tracks));
        misses.extend(check_memory(tracks, budget));
        self.music = Some(Music {
            tracks: tracks.len(),
            table: kit::mix_table(tracks),
            wavs: wavs.len(),
            misses,
        });
    }

    /// Any other check's misses, under a name of the game's choosing
    /// (`"sizes"`, `"cvd pairs"`, `"stand out"`, `"mix"`): they go in the
    /// summary as fails.
    pub fn check(&mut self, name: &str, misses: Vec<String>) {
        self.checks.push((name.to_owned(), misses));
    }

    /// The game's grey pairs: the player's body against each hazard's
    /// body and core and each ground it crosses, as the game's own kit
    /// test passes them to [`check_grey_pairs`]. Each pair under
    /// [`GREY_APART`] is a FAIL. A game that never calls this is listed
    /// under "Not measured", so 0 FAIL never stands for a grey check
    /// that did not run. Calls add up.
    pub fn grey_pairs(&mut self, pairs: &[(&str, Rgb, &str, Rgb)]) {
        let measured = self.grey.get_or_insert_with(Vec::new);
        for &(a_name, a, b_name, b) in pairs {
            measured.push(GreyPair {
                a: a_name.to_owned(),
                b: b_name.to_owned(),
                ratio: contrast(a, b),
            });
        }
        let misses = check_grey_pairs(pairs);
        if !misses.is_empty() {
            self.checks.push(("grey pairs".to_owned(), misses));
        }
    }

    /// A line for the summary's notes (how the screens were made, what
    /// a reader should know).
    pub fn note(&mut self, text: &str) {
        self.notes.push(text.to_owned());
    }

    /// The hue shift report over the sub-palettes of every sheet so far
    /// ([`flat_ramps`]): one note for each ramp whose coloured steps all
    /// move less than [`HUE_FLAT`] degrees. Notes, not fails: the
    /// summary lists them as `- NOTE` lines.
    pub fn hue_notes(&self) -> Vec<String> {
        let named: Vec<(&str, Palette)> =
            self.ramps.iter().map(|(n, p)| (n.as_str(), *p)).collect();
        flat_ramps(&named)
    }

    /// The measurement table, [`CSV_HEADER`] then one row a screen.
    pub fn csv(&self) -> String {
        let mut out = format!("{CSV_HEADER}\n");
        for s in &self.screens {
            let t = s.text.as_ref();
            let fields = [
                s.name.clone(),
                input_name(s.input).to_owned(),
                s.size.0.to_string(),
                s.size.1.to_string(),
                s.colours.to_string(),
                s.field.len().to_string(),
                s.off_master.to_string(),
                s.blended.to_string(),
                s.scale.to_string(),
                t.map_or(String::new(), |t| t.lines.to_string()),
                fixed(t.and_then(|t| t.smallest_cap)),
                t.map_or(String::new(), |t| t.under_floor.to_string()),
                fixed(t.and_then(|t| t.worst_contrast)),
                s.buttons.to_string(),
                fixed(s.smallest_target),
                s.misses.len().to_string(),
            ];
            let row: Vec<String> = fields.iter().map(|f| csv_field(f)).collect();
            out.push_str(&row.join(","));
            out.push('\n');
        }
        out
    }

    /// The effects table (`<game>-sounds.csv`), or `None` before
    /// [`Evidence::effects`].
    pub fn sounds_csv(&self) -> Option<String> {
        let effects = self.effects.as_ref()?;
        let mut out =
            String::from("name,seconds,peak,rms_db,phone_share_db,sub_share_db,largest_step\n");
        for e in &effects.rows {
            let _ = writeln!(
                out,
                "{},{:.3},{:.3},{:.1},{:.1},{:.1},{:.4}",
                csv_field(&e.name),
                e.seconds,
                e.peak,
                e.rms_db,
                e.phone_db,
                e.sub_db,
                e.step
            );
        }
        Some(out)
    }

    /// Every miss, one line each, named by where it was found: the
    /// summary's `- FAIL` lines without the prefix.
    pub fn fails(&self) -> Vec<String> {
        let mut fails = Vec::new();
        for s in &self.screens {
            for miss in &s.misses {
                fails.push(format!("screen {}: {miss}", s.name));
            }
        }
        if !self.screens.is_empty() {
            for miss in self.budget_misses() {
                fails.push(format!("field colour budget: {miss}"));
            }
        }
        for f in &self.families {
            for miss in &f.misses {
                fails.push(format!("sheet {}: {miss}", f.name));
            }
        }
        for s in self.strips.iter().filter(|s| s.worst > FLASH_LIMIT) {
            fails.push(format!(
                "strip {}: {} flashes in its worst second, over {FLASH_LIMIT}",
                s.name, s.worst
            ));
        }
        if let Some(effects) = &self.effects {
            for miss in &effects.misses {
                fails.push(format!("effect {miss}"));
            }
        }
        if let Some(music) = &self.music {
            for miss in &music.misses {
                fails.push(format!("music: {miss}"));
            }
        }
        for (name, misses) in &self.checks {
            for miss in misses {
                fails.push(format!("{name}: {miss}"));
            }
        }
        fails
    }

    /// The parts of the report that were not measured, each with the
    /// call that would measure it.
    pub fn missing(&self) -> Vec<String> {
        let mut missing = Vec::new();
        if self.screens.is_empty() {
            missing.push("no screens (`Evidence::screen`)".to_owned());
        } else {
            let silent: Vec<&str> = (self.screens.iter())
                .filter(|s| s.text.is_none())
                .map(|s| s.name.as_str())
                .collect();
            if !silent.is_empty() {
                missing.push(format!(
                    "no text record on {} of {} screens, so no text size, contrast or \
                     prompt checks there (`canvas.record_text(true)` before drawing): {}",
                    silent.len(),
                    self.screens.len(),
                    silent.join(", ")
                ));
            }
            if self.screens.iter().all(|s| s.buttons == 0) {
                missing.push("no touch targets on any screen (`Frame::buttons`)".to_owned());
            }
        }
        if self.families.is_empty() {
            missing.push("no art sheets (`Evidence::sheet`)".to_owned());
        }
        if self.strips.is_empty() {
            missing.push("no flash strip (`Evidence::strip_canvases`)".to_owned());
        }
        if self.effects.is_none() {
            missing.push("no effects (`Evidence::effects`)".to_owned());
        }
        if self.music.is_none() {
            missing.push("no music (`Evidence::music`)".to_owned());
        }
        if self.grey.is_none() {
            missing.push(
                "grey pairs: the game declares no player against hazard and ground pairs \
                 (`Evidence::grey_pairs`)"
                    .to_owned(),
            );
        }
        missing
    }

    /// The summary in Markdown: the fails, what was not measured, then
    /// every table with each value past its threshold marked `FAIL`, and
    /// the thresholds themselves.
    pub fn summary(&self) -> String {
        let mut md = format!("# {} evidence\n\n", self.shots.game);
        md.push_str(
            "Measured by `sandbox_ui::pixel::evidence` with the collection kit's checks \
             (`plans/claude/collection-kit.md`). Every value is measured, not judged: \
             a FAIL is a value past the kit's threshold, to read against the game \
             before calling it a defect.\n\n## Fails\n\n",
        );
        let fails = self.fails();
        if fails.is_empty() {
            md.push_str("None.\n");
        }
        for fail in &fails {
            let _ = writeln!(md, "- FAIL {fail}");
        }
        md.push_str("\n## Not measured\n\n");
        let missing = self.missing();
        if missing.is_empty() {
            md.push_str("Nothing: every part was measured.\n");
        }
        for line in &missing {
            let _ = writeln!(md, "- {line}");
        }
        self.screens_md(&mut md);
        self.sheets_md(&mut md);
        self.strips_md(&mut md);
        self.effects_md(&mut md);
        self.music_md(&mut md);
        if !self.checks.is_empty() {
            md.push_str("\n## Checks from the game\n\n");
            for (name, misses) in &self.checks {
                let _ = writeln!(md, "- {name}: {}", passed(misses));
            }
        }
        self.grey_md(&mut md);
        self.hue_md(&mut md);
        self.thresholds_md(&mut md);
        if !self.notes.is_empty() {
            md.push_str("\n## Notes\n\n");
            for note in &self.notes {
                let _ = writeln!(md, "- {note}");
            }
        }
        md
    }

    /// Write `<game>-evidence.csv`, `<game>-evidence.md` and (after
    /// [`Evidence::effects`]) `<game>-sounds.csv` into the folder.
    /// Panics on a write error: it runs in a test.
    pub fn finish(self) {
        let game = &self.shots.game;
        write(
            &self.file(&format!("{game}-evidence.csv")),
            self.csv().as_bytes(),
        );
        write(
            &self.file(&format!("{game}-evidence.md")),
            self.summary().as_bytes(),
        );
        if let Some(sounds) = self.sounds_csv() {
            write(&self.file(&format!("{game}-sounds.csv")), sounds.as_bytes());
        }
    }

    /// The field colour budget's misses over the screens so far.
    fn budget_misses(&self) -> Vec<String> {
        let (budget, share, max) = self.budget;
        let screens: Vec<(&str, BTreeSet<Rgb>)> = (self.screens.iter())
            .map(|s| (s.name.as_str(), s.field.clone()))
            .collect();
        check_colour_budget(&screens, budget, share, max)
    }

    fn file(&self, name: &str) -> PathBuf {
        self.shots.dir.join(name)
    }

    /// `<game>-<what>/` in the folder, emptied of WAVs from a run before.
    fn folder(&self, what: &str) -> PathBuf {
        let dir = self.file(&format!("{}-{what}", self.shots.game));
        if let Ok(old) = std::fs::read_dir(&dir) {
            for file in old.flatten() {
                if file.path().extension().is_some_and(|e| e == "wav") {
                    let _ = std::fs::remove_file(file.path());
                }
            }
        }
        std::fs::create_dir_all(&dir)
            .unwrap_or_else(|e| panic!("cannot make {}: {e}", dir.display()));
        dir
    }

    fn screens_md(&self, md: &mut String) {
        if self.screens.is_empty() {
            return;
        }
        let (_, _, max) = self.budget;
        let _ = write!(
            md,
            "\n## Screens ({})\n\n\
             | Screen | Input | Size | Colours | Field | Off master | Blended | Scale \
             | Lines | Smallest cap CSS px | Under floor | Worst contrast \
             | Buttons | Smallest target CSS px | Misses |\n\
             |---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n",
            self.screens.len()
        );
        for s in &self.screens {
            let t = s.text.as_ref();
            let cells = [
                format!("`{}`", s.name),
                input_name(s.input).to_owned(),
                format!("{} x {}", s.size.0, s.size.1),
                s.colours.to_string(),
                mark(s.field.len().to_string(), s.field.len() > max),
                mark(s.off_master.to_string(), s.off_master > 0),
                mark(s.blended.to_string(), s.blended > 0),
                mark(s.scale.to_string(), s.scale != 1),
                t.map_or("-".to_owned(), |t| t.lines.to_string()),
                optional(t.and_then(|t| t.smallest_cap), |v| v < CAP_FLOOR_CSS),
                t.map_or("-".to_owned(), |t| {
                    mark(t.under_floor.to_string(), t.under_floor > 0)
                }),
                optional(t.and_then(|t| t.worst_contrast), |v| v < TEXT),
                s.buttons.to_string(),
                optional(s.smallest_target, |v| v < TARGET_FLOOR_CSS),
                mark(s.misses.len().to_string(), !s.misses.is_empty()),
            ];
            let _ = writeln!(md, "| {} |", cells.join(" | "));
        }
        let (budget, share, max) = self.budget;
        let over = (self.screens.iter())
            .filter(|s| s.field.len() > budget)
            .count();
        let _ = writeln!(
            md,
            "\nField colour budget: {over} of {} screens over {budget} colours \
             (at most {:.0} % may be), none over {max}: {}.",
            self.screens.len(),
            (1.0 - share) * 100.0,
            passed(&self.budget_misses())
        );
    }

    fn sheets_md(&self, md: &mut String) {
        if self.families.is_empty() {
            return;
        }
        md.push_str(
            "\n## Art sheets\n\nEach family is saved as `sheet-<family>` with `-grey`, \
             `-deutan`, `-protan` and `-tritan` copies (previews, not measurements).\n\n\
             | Family | Entries | Frames | Grounds | Art checks |\n|---|---|---|---|---|\n",
        );
        for f in &self.families {
            let _ = writeln!(
                md,
                "| `{}` | {} | {} | {} | {} |",
                f.name,
                f.entries,
                f.frames,
                f.grounds,
                passed(&f.misses)
            );
        }
    }

    fn strips_md(&self, md: &mut String) {
        if self.strips.is_empty() {
            return;
        }
        md.push_str(
            "\n## Flash strips\n\n| Strip | Steps | Flashes | Worst second | Limit |\n\
             |---|---|---|---|---|\n",
        );
        for s in &self.strips {
            let _ = writeln!(
                md,
                "| `{}` | {} | {} | {} | {FLASH_LIMIT} |",
                s.name,
                s.steps,
                s.flashes,
                mark(s.worst.to_string(), s.worst > FLASH_LIMIT)
            );
        }
    }

    fn effects_md(&self, md: &mut String) {
        let Some(effects) = &self.effects else {
            return;
        };
        let _ = write!(
            md,
            "\n## Effects ({})\n\nWAVs in `{}-sounds/`. Peak {PEAK_MIN} to {PEAK_MAX}; \
             shares in dB of the whole (-26 dB is 5 %).\n\n\
             | Effect | Seconds | Peak | RMS dBFS | Phone share dB | Under 120 Hz dB \
             | Largest step |\n|---|---|---|---|---|---|---|\n",
            effects.rows.len(),
            self.shots.game
        );
        for e in &effects.rows {
            let _ = writeln!(
                md,
                "| `{}` | {:.3} | {} | {:.1} | {:.1} | {:.1} | {:.4} |",
                e.name,
                e.seconds,
                mark(
                    format!("{:.3}", e.peak),
                    !(PEAK_MIN..=PEAK_MAX).contains(&e.peak)
                ),
                e.rms_db,
                e.phone_db,
                e.sub_db,
                e.step
            );
        }
    }

    fn music_md(&self, md: &mut String) {
        let Some(music) = &self.music else {
            return;
        };
        let _ = write!(
            md,
            "\n## Music ({} tracks, {} WAVs in `{}-music/`)\n\n\
             Cue sheet, loops and memory: {}. Peak at most {MUSIC_PEAK}.\n\n{}",
            music.tracks,
            music.wavs,
            self.shots.game,
            passed(&music.misses),
            music.table
        );
    }

    fn grey_md(&self, md: &mut String) {
        let _ = write!(
            md,
            "\n## Grey pairs\n\nThe player against each hazard and ground in plain \
             grey (WCAG luminance), at least {GREY_APART}:1 (`cvd::check_grey_pairs`).\n\n"
        );
        let Some(pairs) = &self.grey else {
            md.push_str("Not measured: the game declares no pairs.\n");
            return;
        };
        md.push_str("| Player | Against | Grey ratio |\n|---|---|---|\n");
        for p in pairs {
            let ratio = if p.ratio < GREY_APART {
                format!("**{:.2} FAIL**", p.ratio)
            } else {
                format!("{:.2}", p.ratio)
            };
            let _ = writeln!(md, "| {} | {} | {ratio} |", p.a, p.b);
        }
    }

    fn hue_md(&self, md: &mut String) {
        if self.ramps.is_empty() {
            return;
        }
        let notes = self.hue_notes();
        let _ = write!(
            md,
            "\n## Hue shift\n\nA report, not a FAIL: {} of {} sub-palettes in the art \
             only darken (every hue step under {HUE_FLAT} degrees; greys left out). \
             Lit ramps shift hue, shadows cool and lights warm \
             (`plans/claude/pixel-principles.md`, finding 5).\n\n",
            notes.len(),
            self.ramps.len()
        );
        for note in &notes {
            let _ = writeln!(md, "- NOTE flat ramp {note}");
        }
    }

    fn thresholds_md(&self, md: &mut String) {
        let (budget, share, max) = self.budget;
        let _ = write!(
            md,
            "\n## Thresholds\n\n\
             - Field colours: at most {budget} on {:.0} % of screens, none over {max} \
             (`measure::FIELD_*`, or the game's own).\n\
             - Off master and blended: 0; render scale 1 (`measure::check_hard`); \
             every art pixel {} logical px (`measure::check_one_grid`; text at any \
             whole scale).\n\
             - Capitals at least {CAP_FLOOR_CSS} CSS px on a 390 x 844 phone \
             (`touch::phone::CAP_FLOOR_CSS`, decision 5); text contrast at least {TEXT} \
             (`measure::TEXT`, WCAG 1.4.3).\n\
             - Touch targets at least {TARGET_FLOOR_CSS} CSS px (`TARGET_FLOOR_CSS`, \
             WCAG 2.5.8); play controls should reach {TARGET_CSS} (`TARGET_CSS`, \
             decision 6), checked by the game's own `check_targets` call.\n\
             - Flashes at most {FLASH_LIMIT} in any second (`measure::FLASH_LIMIT`, \
             WCAG 2.3.1).\n\
             - Art: layers of three letters, budgets, one frame size, master colours, \
             drawn inside its box (`registry::check_*`); art over a hit box by at most \
             {ART_MARGIN} px a side, even on each axis (`registry::check_sizes`, the \
             game's call); colour-blind pairs apart by {CVD_APART}:1 in luminance or \
             {CVD_HUE_APART} in hue and chroma (`cvd::check_pairs`, the game's call); \
             the player against each hazard and ground {GREY_APART}:1 in plain grey \
             (`cvd::check_grey_pairs`, the game's call).\n\
             - Effects: peak {PEAK_MIN} to {PEAK_MAX}, no click at either end, under 1 s \
             unless named long (`sfx::measure::check_effects`).\n\
             - Music: cue sheet complete, jingles end in silence, seams continuous, \
             peak at most {MUSIC_PEAK}, memory within the game's budget \
             (`music::kit::check_*`).\n",
            share * 100.0,
            self.grid,
        );
    }
}

/// The text measures of one screen: its lines, the smallest capital on
/// the phone, the lines under the floor and the worst contrast.
fn measure_text(said: &[Said], canvas: &Canvas) -> Text {
    let size = canvas.size();
    let caps: Vec<f32> = said.iter().map(|l| cap_css(l.scale, size)).collect();
    Text {
        lines: said.len(),
        smallest_cap: caps.iter().copied().reduce(f32::min),
        under_floor: caps.iter().filter(|&&c| c < CAP_FLOOR_CSS).count(),
        worst_contrast: (said.iter())
            .filter_map(|l| text_contrast(canvas, l))
            .reduce(f32::min),
    }
}

/// The input's word in the tables.
fn input_name(input: InputKind) -> &'static str {
    match input {
        InputKind::Touch => "touch",
        InputKind::Mouse => "mouse",
        InputKind::Keys => "keys",
    }
}

/// A measured value to two decimals, empty when not measured.
fn fixed(value: Option<f32>) -> String {
    value.map_or(String::new(), |v| format!("{v:.2}"))
}

/// A CSV field, quoted when it holds a comma, a quote or a line break.
fn csv_field(text: &str) -> String {
    if text.contains([',', '"', '\n']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_owned()
    }
}

/// A table cell, marked `FAIL` when the value is past its threshold.
fn mark(value: String, fails: bool) -> String {
    if fails {
        format!("**{value} FAIL**")
    } else {
        value
    }
}

/// An optional measured value to two decimals, marked when `fails`;
/// `-` when not measured.
fn optional(value: Option<f32>, fails: impl Fn(f32) -> bool) -> String {
    value.map_or("-".to_owned(), |v| mark(format!("{v:.2}"), fails(v)))
}

/// `pass`, or the number of misses.
fn passed(misses: &[String]) -> String {
    match misses.len() {
        0 => "pass".to_owned(),
        n => format!("**{n} FAIL**"),
    }
}

/// Write `bytes` to `path`, making its folder. Panics on an error.
fn write(path: &Path, bytes: &[u8]) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    std::fs::write(path, bytes).unwrap_or_else(|e| panic!("cannot write {}: {e}", path.display()));
}

#[cfg(test)]
mod tests;
