//! Skyfire screens with no engine code: ready, playing, paused and over
//! (a run dives zone after zone until its last ship or a BANK).
//! The HUD shows the CHAIN and DANGER meters; kills pop their points up,
//! a fallen boss's tally counts up under LEG CLEAR with the pace
//! against the best run, and NEW BEST shows when the score passes it.
//! Big events freeze the field for a few steps and shake it. The passives the fighter holds show in a CARGO box beside the
//! field (or in a row at the foot of the field when upright) and in full
//! on the pause screen; the active and its charge show on the ACTIVE
//! button, and scrap in a SCRAP box (upright: in the field's status row).
//! A taken item's name and what it does show in a banner.
//! Between sectors two route cards show the next sector's choices: left
//! and right (or a tap on a card) pick, fire takes the one picked. Docks
//! show their exit beacon and how long they stay open, and a shop's
//! prices (red when the scrap held is short); the final's fall brings the
//! victory and the next lap. The best, the best run's splits and the
//! progress over runs come and go as text ([`Game::load`],
//! [`Game::saves`]).
//! Each 1/60 s [`Game::step`] takes the keys [`Held`]; presses, drags and
//! releases act through [`Game::handle`]; frames come out on a
//! [`Canvas`](sandbox_ui::Canvas).

use crate::{backdrop, palette};
use pixelfont::Rect;
use sandbox_ui::widgets::{SOUND, center, sound_button};
use sandbox_ui::{PointerId, Rgb};
use skyfire_core::{
    Assist, Attack, Award, BossEnd, BossKind, Event as FieldEvent, Family, Field, HEAT_LEVELS,
    HEIGHT as FIELD_H, Held, Item, Leg, Node, PLAYER_TOP, Pace, RunSave, SHIP_BOTTOM, SHIP_LEFT,
    SHIP_RIGHT, SHIP_START, SeedCode, Setup, Sound, Synergy, Tally, Theme, Tint, WIDTH as FIELD_W,
    Warden, next_help, run_seed,
};
use touch::{Button, button_at};

mod banners;
mod cues;
mod draw;
mod entry;
mod gate;
mod hangar;
mod hub;
pub(crate) mod lanes;
mod medals;
mod progress;

use banners::{Banners, CHAIN_HINT_FRESH, Expiry, Message, Now, Rank, SHIP_DOWN, SHIP_DOWN_FRESH};
#[cfg(test)]
pub use cues::{
    ARC_STEPS, DEEP_RANKS, MUSIC_NAMES, MusicCue, OVER_JINGLE_STEPS, OVERDRIVE_LAP, SONG_BOSS,
    SONG_STAGE, SONG_TITLE, STAGE_TEMPOS, TEMPO_BOSS, TEMPO_BOSS_TOP, TEMPO_DEEP, TEMPO_FINAL,
    TEMPO_HOLD_STEPS, TEMPO_LAP_MIN, TEMPO_OVERDRIVE, TEMPO_TITLE, boss_tempo, deep_lift,
    stage_song, stage_step, stage_tempo,
};
use cues::{JINGLE_BEST, JINGLE_CLEAR, JINGLE_OVER, JINGLE_VICTORY, MusicLoop, TempoFollow};

pub use medals::{MEDALS, Medal, RunFacts};

#[cfg(test)]
use progress::{DERELICT_FROM_RUN, DERELICT_FROM_SECTOR, HINT_RUNS, SHOP_FROM_RUN};
pub use progress::{PROGRESS_KEY, Progress, RULES};

#[cfg(test)]
pub use gate::GATE_ARM_STEPS;
use hangar::{DAILY_KEY, Daily, Part};
#[cfg(test)]
pub use hub::{CAPTION_STEPS, Focus, LIGHT_DELAY, LIGHT_MAX_STEPS, LIGHT_STEPS, Lamp, Target};
pub use hub::{HangarLayout, Hub, KEY_HELP};

pub use draw::RENDER_SCALE;
pub use draw::retro8::Look;
#[cfg(test)]
use draw::{KINDS, all_sprites, boss_art, item_icon, item_look, tile_art};

/// First-time hints, a bit each: the route, a dock, a shop; and the
/// chain hints, once a run whatever the pilot's runs: CADET's gauge
/// waiting in a lull, and a rookie's NORMAL chain draining in one.
const HINT_DOCK: u8 = 2;
const HINT_SHOP: u8 = 4;
const HINT_HOLD: u8 = 8;
const HINT_NO_HOLD: u8 = 16;
/// Round eight's hints, once a run whatever the pilot's runs: the first
/// gun swap's flavour, and the RAY's answer to the first plated hit.
const HINT_SWAP: u8 = 32;
const HINT_PLATE: u8 = 64;

/// What a plated hit says, the first time in a run a shot that is not
/// a RAY's is plated: how to answer the plate.
pub const RAY_HINT: &str = "RAY CUTS ARMOUR";
/// A gun swap calls out its family's name over the ship this many steps.
pub const SWAP_STEPS: u64 = 30;
/// A pod that pays points instead (a gun pod of the held family at the
/// cap, or a shield or bomb with no room) shows `+500` this many steps.
pub const BONUS_STEPS: u64 = 30;

/// `QUICK` over a quick kill shows this long (0.5 s), past its points'
/// `POP_STEPS`: the only word for the QUICK line's x3, read mid-dodge.
pub const QUICK_STEPS: u64 = 30;

/// A plated hit throws sparks for this many steps (instead of the hit
/// flash): `SPARK_COUNT` grey and white 2 x 2 sparks from the hit.
pub const SPARK_STEPS: u64 = 6;
pub const SPARK_COUNT: usize = 3;

/// A plated hit: where (field px) and the step it came, for its sparks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spark {
    pub x: f32,
    pub y: f32,
    pub step: u64,
}

/// What a family is for, said once a run on the first swap's banner.
pub fn flavour(family: Family) -> &'static str {
    match family {
        Family::Fan => "WIDE BUT LIGHT",
        Family::Ray => "PIERCES ARMOUR",
        Family::Hound => "HOMES ON SMALL",
    }
}

/// The chain hints (round seven, decision 2 A): CADET's gauge waits in
/// a lull up high, NORMAL's never does. Both come in a lull, with
/// nothing on screen.
pub const CHAIN_WAITS_HINT: &str = "CHAIN WAITS UP HIGH";
pub const CHAIN_NEVER_WAITS_HINT: &str = "CHAIN NEVER WAITS";

/// Where the best score is saved. Round eight's rules scored lower, so
/// its bests started afresh under `.r8` keys (round eight, decision 5);
/// round fourteen's loot, pools and wipe awards started them afresh
/// under `.r9` keys (rules round 9), and round sixteen's fractures
/// (compounding pay, heat as fractures) under `.r10` keys (rules round
/// 10), and round seventeen's (one NO-HIT a fight, the time bonus,
/// escapes' share, surges, fractures from gate 3) under `.r11` keys
/// (rules round 11). The keys before stay in storage untouched: the
/// `.r10` bests are read for the LOG ([`Game::r10_best`]), the `.r9`
/// and `.r8` ones kept.
pub const STORAGE_KEY: &str = "skyfire.best.r11";
/// Where the best run's score at each sector's end is saved, comma
/// separated in run-sector order: the pace to beat.
pub const SPLITS_KEY: &str = "skyfire.splits.r11";
/// Where CADET's best score and best run's splits are saved: its own
/// table, apart from the normal pace's and the heats'.
pub const CADET_BEST_KEY: &str = "skyfire.best.cadet.r11";
pub const CADET_SPLITS_KEY: &str = "skyfire.splits.cadet.r11";
/// Assisted runs' best and best run's splits (decision 6): one table for
/// every assisted run, whatever its mode; no medals, no ladder lights.
pub const ASSIST_BEST_KEY: &str = "skyfire.best.assist.r11";
pub const ASSIST_SPLITS_KEY: &str = "skyfire.splits.assist.r11";
/// The gate save ([`RunSave`]): the run as it waited at its last gate, or
/// dived from it, plus its `splits`; empty once the run is over.
pub const RUN_KEY: &str = "skyfire.run.r11";
/// Rules round 10's gate save: a run saved under gate-4 fractures cannot
/// resume under gate-3 rules, so it is dropped on load with the
/// dropped-save notice (`Game::dropped_save`) and cleared.
pub const R10_RUN_KEY: &str = "skyfire.run.r10";
/// The deepest NORMAL zone and leg reached, as `7-3` (written from
/// [`Progress::depth`] for the records; the progress holds it).
pub const DEPTH_KEY: &str = "skyfire.depth.r11";
/// The rules round 10 bests, read only (the LOG shows them as `R10`):
/// NORMAL's (and the heats', with `.h1` and so on), CADET's and the
/// assisted runs'.
pub const R10_BEST_KEY: &str = "skyfire.best.r10";
pub const R10_CADET_BEST_KEY: &str = "skyfire.best.cadet.r10";
pub const R10_ASSIST_BEST_KEY: &str = "skyfire.best.assist.r10";
/// The rules round 9 bests, read only (the LOG showed them as `R9` in
/// round sixteen; kept since round seventeen):
/// NORMAL's (and the heats', with `.h1` and so on) and CADET's.
pub const R9_BEST_KEY: &str = "skyfire.best.r9";
pub const R9_CADET_BEST_KEY: &str = "skyfire.best.cadet.r9";
/// The rules round 8 bests, read only: NORMAL's (and the heats', with
/// `.h1` and so on) and CADET's. Kept in storage, no longer shown since
/// the LOG read the `.r9` bests (round sixteen).
pub const R8_BEST_KEY: &str = "skyfire.best.r8";
pub const R8_CADET_BEST_KEY: &str = "skyfire.best.cadet.r8";
/// The seed code typed last in the SETUP bay (eight symbols).
pub const SEED_KEY: &str = "skyfire.seed";
/// The title's tagline once for a pilot who flew before round eight:
/// the guns and the bests are new.
pub const NEW_RULES_LINE: &str = "NEW RULES";
/// CADET's record sits after the heats' in [`Game`]'s table, and the
/// assisted runs' after it.
const CADET_SLOT: usize = HEAT_LEVELS as usize + 1;
const ASSIST_SLOT: usize = CADET_SLOT + 1;
/// Two runs in a row lost in the first sector at the normal pace bring
/// the TRY CADET tip.
pub const CADET_TIP_RUNS: u32 = 2;
/// A pilot's NORMAL runs come with help (`Progress::help` ships launched
/// shielded in zone 1, round sixteen 2.3): a run that reaches this run
/// leg (zone 1's leg D) tapers it one level, one that ends before it
/// grows it; the run that takes it to 0 earns the wings.
#[cfg(test)]
pub const LAUNCH_SHIELD_SECTOR: u32 = skyfire_core::HELP_TAPER_LEG;
/// The title's tagline while a new pilot has NORMAL picked: the rookie
/// shields are on. Round sixteen says `SHIELDED START n` there instead
/// (`draw::assist`); kept for the tests that check it is gone.
#[cfg(test)]
pub const ROOKIE_LINE: &str = "ROOKIE SHIELD ON";
/// The hangar's line, over any goal, until the first run without rookie
/// shields starts (`Game::first_bare_launch`: the help level has tapered
/// to 0), and the tip of the game over that earns the wings: what
/// changes (round thirteen, decision 2 C).
pub const ROOKIE_OFF_LINE: &str = "ROOKIE SHIELD OFF";
/// The game over tip of the run that first reaches
/// `LAUNCH_SHIELD_SECTOR` at NORMAL: the rookie shields are over.
pub const ROOKIE_DONE_TIP: &str = ROOKIE_OFF_LINE;
/// The green headline of that game over, in place of the best: a
/// promotion, not a loss.
pub const WINGS_LINE: &str = "WINGS EARNED";
/// The game over of the pilot's first run without rookie shields: it
/// sets the bare best (`Mark::BareSet`).
pub const BARE_SET_LINE: &str = "BARE BEST SET";
/// A run without rookie shields past the bare best (`Mark::Bare`).
pub const NEW_BARE_LINE: &str = "NEW BARE BEST!";
/// The pinned goal's last rule while the bare best trails the NORMAL
/// best.
pub const BARE_GOAL: &str = "BEAT YOUR BARE BEST";
/// A CADET clear losing at most this many ships says NOW TRY NORMAL and
/// turns the chip to NORMAL. (Round seven, 30 careers of the lapsing
/// pilot: at 0 a median of 8 CADET runs to graduate, at 1 a median of 3.
/// Round nine, with CADET's lost ships keeping their gun: at 1 a median
/// of 5, 23 of 30 within 8 runs; at 2 a median of 2, 30 of 30.)
pub const CADET_GRADUATE_LOSSES: u32 = 2;
/// The game over tip after a CADET clear that lost more ships: the next
/// step before NORMAL.
pub const CADET_NEXT_TIP: &str = "NEXT: 2 LOSS MAX";
/// The HUD's and the pause box's word for a run flown from a typed code:
/// it keeps no best, medal, bare best or ladder step (round fourteen,
/// decision 3). The feature has one name, CODE, everywhere it shows
/// (round fifteen: the critique found four).
pub const SEEDED_LINE: &str = "CODE RUN";
/// The game over's line under CODE RUN, in place of the best.
pub const SEEDED_OVER_LINE: &str = "NO BEST KEPT";
/// The game over's medal page in a seeded run.
pub const SEEDED_NO_MEDALS: &str = "NO MEDALS KEPT";
/// The game over's tip after a seeded run: FLY AGAIN flies the code
/// again, and the code is on the box's top edge.
pub const SEEDED_TIP: &str = "SHARE THE CODE";
/// Where the music's level is saved (`0` to `3`).
pub const MUSIC_KEY: &str = "skyfire.music";
/// The music's levels: OFF, then 1 to 3 (full).
pub const MUSIC_LEVELS: u8 = 4;
/// The music's volume at each level: OFF (muted, the loop held), -12,
/// -6 and 0 dB.
pub const MUSIC_VOLUMES: [f32; MUSIC_LEVELS as usize] = [0.0, 0.25, 0.5, 1.0];
/// A change of the music's level shows on the foot status line this
/// many steps.
pub const MUSIC_NOTE_STEPS: u64 = 90;
/// The MUSIC chip in the pause box (width, height): a thumb's target.
pub const MUSIC_CHIP: (i32, i32) = (120, 40);
/// The END RUN chip under it, the same size. A first tap (or Q) arms it
/// (it reads SURE?) for this many steps (2 s); a second within them ends
/// the run as a game over; any other tap or key disarms it.
pub const END_CHIP: (i32, i32) = MUSIC_CHIP;
pub const END_RUN_STEPS: u64 = 120;
/// A salvage or dock counts down its last this many steps (3 s): a
/// `countdown` blip each second, the time on the pods' hint, the pods
/// blinking.
pub const COUNTDOWN_STEPS: u32 = 180;
// Banners ("ZONE 1-B", "WARNING") show this many steps.
#[cfg(test)]
pub use banners::BANNER_STEPS;
/// The game over screen ignores taps this many steps: half a second (a
/// held key or finger never restarts, a new press is needed).
pub const RESTART_STEPS: u64 = 30;
/// A tap that changes the screen (HANGAR, FLY AGAIN, LAUNCH, BACK, the
/// pause, END RUN's arming) leaves an echo: a press this many steps
/// (0.5 s, a double tap's window) after it and within `ECHO_REACH` of
/// it is the second half of a tap pair, and acts on nothing on the new
/// screen (round thirteen, D1 A).
pub const ECHO_STEPS: u64 = 30;
/// An echo's reach from the first tap, each way in canvas px: 49 CSS px
/// upright and 37 sideways on a phone, about a finger pad.
pub const ECHO_REACH: i32 = 32;
/// An item just taken pulses a gold rim round its icon in the item row
/// (the CARGO box sideways) for this many steps, on and off this many
/// steps each: 2 flashes a second, under the limit of 3 (round
/// thirteen, D2 B: shown on the gear, then told).
pub const ITEM_PULSE_STEPS: u64 = 60;
pub const ITEM_PULSE_BEAT: u64 = 15;
/// A fallen boss goes up in explosions for this many steps.
pub const WRECK_STEPS: u64 = 100;
/// The ship banks when it moves sideways faster than this (px a step).
pub const BANK_SPEED: f32 = 0.5;
/// A bank held this many steps (0.1 s) leans the ship over into its
/// hard pose (drawing only).
pub const LEAN_STEPS: u32 = 6;
/// Hit-stop: the whole field freezes this many steps when the ship is
/// lost (100 ms, felt but short), a boss falls (the biggest event), an
/// elite dies (a small crunch) or a shield breaks (as an elite). Ordinary
/// kills never freeze.
pub const HITSTOP_SHIP: u32 = 6;
pub const HITSTOP_BOSS: u32 = 8;
pub const HITSTOP_ELITE: u32 = 3;
pub const HITSTOP_SHIELD: u32 = 3;
/// Two at once freeze for the larger, never the sum, and never longer
/// than this.
pub const HITSTOP_MAX: u32 = 8;
/// Screen shake, as (px, steps): the field's drawing jolts this far,
/// decaying to nothing over the steps. Bombs shake but never freeze (the
/// player is acting).
pub const SHAKE_SHIP: (u32, u32) = (2, 12);
pub const SHAKE_BOSS: (u32, u32) = (3, 16);
pub const SHAKE_BOMB: (u32, u32) = (2, 10);
/// Steps a bomb's sky flash keeps the next bomb from flashing again: a
/// bomb dropped sooner goes off without the flash (its ring and shake
/// still show), so mashing bombs never flashes more than 3 times a
/// second (60 / 20). Drawing only: the bomb itself is the rules'.
pub const BOMB_FLASH_GAP: u64 = 20;
pub const SHAKE_ELITE: (u32, u32) = (1, 6);
pub const SHAKE_SHIELD: (u32, u32) = (1, 6);
/// The sector tally counts up over this many steps (1.75 s), ticking
/// every `TALLY_TICK`, then holds its full count at least `TALLY_HOLD`
/// steps (0.75 s), and shows on until the salvage's pods have come to
/// rest (so they are never left resting under the box), at most
/// `TALLY_SHOW` (round seventeen, phases 3 and 4). A zone boss's pods
/// rest at age 156, so the count plus its hold (150) ends first and the
/// box goes as they land.
pub const TALLY_STEPS: u64 = 105;
pub const TALLY_TICK: u64 = 4;
pub const TALLY_HOLD: u64 = 45;
pub const TALLY_SHOW: u64 = 220;
// The count and its hold end inside the box's longest stay.
const _: () = assert!(TALLY_STEPS + TALLY_HOLD < TALLY_SHOW);
/// A change of the chain's tier calls out over the ship for this many
/// steps: a gold `X3` rising `CALLOUT_RISE` px, or a red `X2` sinking
/// `CALLOUT_SINK` px.
pub const CALLOUT_STEPS: u64 = 40;
pub const CALLOUT_RISE: i32 = 10;
pub const CALLOUT_SINK: i32 = 6;
/// The top multiplier (x5) flashes white and red, this many steps each.
pub const TOP_TIER_FLASH: u64 = 8;
/// When the danger rises its meter flashes white this many steps, then
/// red until `DANGER_FLASH` is over.
pub const DANGER_WHITE: u32 = 4;
pub const DANGER_FLASH: u32 = 30;
/// A broken shield's ring shatters: `SHATTER_SHARDS` shards of 2 x 2 px
/// in the shield's colours fly `SHATTER_REACH` px out from it (clear of
/// the guarded ship's 16 px sprite) over `SHATTER_STEPS` (0.3 s; drawn
/// only), with `HITSTOP_SHIELD` and `SHAKE_SHIELD`.
pub const SHATTER_SHARDS: usize = 12;
pub const SHATTER_REACH: i32 = 20;
pub const SHATTER_STEPS: u64 = 18;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Fire (also starts a game).
    Fire,
    Bomb,
    /// Fire the active.
    Active,
    Start,
    Pause,
    /// Sound on or off.
    Sound,
    /// Full screen on or off, where the page offers it.
    Full,
    /// The music a step quieter (OFF back to full).
    Music,
    /// In the pause: arm END RUN, or end the run once armed (Q).
    End,
    Escape,
    /// The left or right route card (pressed, apart from held moves).
    Left,
    Right,
    /// Up and down (pressed, apart from held moves): the hangar's focus.
    Up,
    Down,
    /// Backspace: closes a hangar panel.
    Back,
    /// H: back to the hangar from the game over.
    Hangar,
    /// A letter or digit, sent instead of its game key while the seed
    /// entry is open ([`Game::typing`]).
    Type(char),
}

/// What is new on lap `lap`, said on banners in turn after its first
/// sector's: the bosses' second form and each twist from its lap (the
/// short fuse on each lap it shortens the boss clock).
pub fn lap_banners(lap: u32) -> &'static [&'static str] {
    use skyfire_core::{REVENGE_ZONE, SECOND_FORM_ZONE, SHIELD_ZONE, TIDE_ZONE};
    // In lap order, so a lap's news is a run of the table
    // (`SECOND_FORM_ZONE` and `REVENGE_ZONE` are both lap 2, `TIDE_ZONE` and
    // `SHIELD_ZONE` lap 3).
    const LAPS: [u32; 4] = [SECOND_FORM_ZONE, REVENGE_ZONE, TIDE_ZONE, SHIELD_ZONE];
    let count = LAPS.iter().filter(|&&at| at == lap).count();
    match LAPS.iter().position(|&at| at == lap) {
        Some(first) => &LAP_NEWS[first..first + count],
        None => &[],
    }
}

/// A lap's twists told on its first sector's title, in place of the
/// station's name: they reach the pilot in its first waves
/// (`qa_lap_twists`: the first revenge bullet or elite a median 3 s in).
pub const WAVE_TWISTS: [&str; 2] = ["REVENGE FIRE", "ELITE TIDE"];
/// A lap's twists told on its first WARNING's second line: they reach
/// the pilot with the boss (the first WARNING a median 41 s in).
pub const BOSS_TWISTS: [&str; 2] = ["BOSSES MK II", "SHORT FUSE"];
/// Told as the lap's first free shield is taken, when the ration
/// starts to count.
pub const SHIELD_NEWS: &str = "SHIELDS SCARCE";

/// The first of lap `lap`'s twists among `kinds`.
pub fn lap_twist(lap: u32, kinds: &[&str]) -> Option<&'static str> {
    lap_banners(lap)
        .iter()
        .copied()
        .find(|twist| kinds.contains(twist))
}

/// Every lap's news ([`lap_banners`]): the four twists in lap order,
/// then the short fuse. Each is told at its moment
/// (`plans/claude/ui/skyfire-round11.md`, D2 A): [`WAVE_TWISTS`] on the
/// lap's first title, [`BOSS_TWISTS`] on its first WARNING,
/// [`SHIELD_NEWS`] with its first free shield.
pub const LAP_NEWS: [&str; 5] = [
    "BOSSES MK II",
    "REVENGE FIRE",
    "ELITE TIDE",
    "SHIELDS SCARCE",
    "SHORT FUSE",
];

/// What the banners see of the field at `step`, with words `crossed`
/// and the `tally` up or not.
fn banner_now(field: &Field, step: u64, (crossed, tally): (bool, bool)) -> Now<'_> {
    Now {
        step,
        leg: field.leg,
        run_sector: field.run_sector(),
        lap: field.zone(),
        family: field.ship.family,
        items: &field.items,
        active: field.active,
        crossed,
        tally,
    }
}

/// A leg's banner title: `ZONE 2` (its leg A) or `ZONE 2-B`.
pub fn sector_title(text: &str) -> bool {
    let number = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let Some(zone) = text.strip_prefix("ZONE ") else {
        return false;
    };
    match zone.split_once('-') {
        Some((z, leg)) => number(z) && matches!(leg, "B" | "C" | "D"),
        None => number(zone),
    }
}

/// A heat opened: `HEAT 2 OPEN`.
fn heat_news(text: &str) -> bool {
    (1..=HEAT_LEVELS).any(|heat| text == format!("HEAT {heat} OPEN"))
}

/// A change of the sky's mood: from, to (indices into
/// [`palette::SKIES`]) and the step it came.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SkyChange {
    pub from: usize,
    pub to: usize,
    pub at: u64,
}

impl Game {
    /// The ship's pose follows its bank: the first lean at once, the
    /// hard one once the bank has held `LEAN_STEPS`, level again a step
    /// a step.
    fn lean_into_bank(&mut self) {
        if self.bank == 0 {
            self.lean -= self.lean.signum();
            self.lean_held = 0;
        } else if self.lean.signum() != self.bank {
            (self.lean, self.lean_held) = (self.bank, 0);
        } else {
            self.lean_held += 1;
            if self.lean_held >= LEAN_STEPS {
                self.lean = 2 * self.bank;
            }
        }
    }

    /// The sky to draw now: the old mood for the first third of
    /// `SKY_FADE`, both half dithered for the next, then the new.
    pub fn skies(&self) -> backdrop::Skies {
        let SkyChange { from, to, at } = self.sky;
        let age = self.steps.saturating_sub(at);
        let third = backdrop::SKY_FADE / 3;
        let (now, blend) = match age {
            _ if self.phase == Phase::Ready => (0, None),
            a if a < third => (from, None),
            a if a < 2 * third => (from, Some(to)),
            _ => (to, None),
        };
        backdrop::Skies {
            now: palette::SKIES[now],
            blend: blend.map(|i| palette::SKIES[i]),
        }
    }
}

/// The QUICK line's ticks on the field's edges (width, height).
pub const QUICK_TICK: (i32, i32) = (2, 1);
/// The QUICK line across the field: dashes this long with gaps this
/// long, 1 px tall: it reads as a line at a glance and is too sparse to
/// hide a 4 px bullet.
pub const QUICK_DASH: i32 = 3;
pub const QUICK_GAP: i32 = 5;

/// Whether `pos` is on `rect` (the FULL button, a chip).
fn full_hit(rect: Rect, (x, y): (i32, i32)) -> bool {
    rect.x <= x && x < rect.x + rect.w && rect.y <= y && y < rect.y + rect.h
}

/// Input in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A key went down this frame.
    Key(Key),
    Press {
        id: PointerId,
        pos: (i32, i32),
    },
    /// Where a finger or mouse button held down is now.
    Move {
        id: PointerId,
        pos: (i32, i32),
    },
    Release {
        id: PointerId,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Continue,
    Quit,
    /// Something to keep: write [`Game::saves`].
    Save,
}

/// Splits as text: numbers joined by commas.
pub fn splits_text(splits: &[u64]) -> String {
    let parts: Vec<String> = splits.iter().map(u64::to_string).collect();
    parts.join(",")
}

/// Splits from text; anything unreadable gives none.
pub fn parse_splits(text: &str) -> Vec<u64> {
    let parts: Result<Vec<u64>, _> = text
        .split(',')
        .filter(|p| !p.trim().is_empty())
        .map(|p| p.trim().parse())
        .collect();
    parts.unwrap_or_default()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Ready,
    Playing,
    Paused,
    Over,
}

/// Where things go on screen, for one orientation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: (i32, i32),
    /// Top-left of the field.
    pub field: (i32, i32),
    pub title_pos: Option<(i32, i32)>,
    /// SCORE, BEST and SECTOR (if shown), LIVES, SCRAP (if shown) and
    /// the CHAIN and DANGER meters (strips when upright, under the
    /// boxes).
    pub stat_boxes: Vec<(&'static str, Rect)>,
    /// PAUSE, ACTIVE and BOMB.
    pub buttons: Vec<Button>,
    pub help: &'static [&'static str],
    pub help_pos: (i32, i32),
    /// The CARGO box of items held, where the help was, once a game is
    /// on; `None` puts the latest items at the foot of the field.
    pub cargo: Option<Rect>,
    /// The FULL (screen) button: on the field, shown only on the pause
    /// screen (the hangar has its own), so it never covers play.
    pub full: Rect,
    /// The hangar (the ready screen) and its panels.
    pub hangar: HangarLayout,
}

/// In a pilot's first runs (`Progress::hints`), a ship no finger or key
/// has flown this long after the first wave came in hears how to fly:
/// `DRAG_HINT` over it until the first drag or key (1.5 s).
pub const DRAG_HINT_STEPS: u64 = 90;
pub const DRAG_HINT: [&str; 2] = ["TOUCH AND DRAG", "TO FLY"];

/// The keys no button shows: Q under END RUN in the desktop's pause
/// box, F under the sideways key help while full screen is offered.
pub const END_KEY_LINE: &str = "PRESS Q";
pub const FULL_KEY_LINE: &str = "F: FULL SCREEN";

/// The title's tagline while the chip shows CADET: what CADET does.
pub const CADET_LINE: &str = "SHIELD EVERY SHIP";

/// The mode chip takes taps this far beside it (sideways, up and down):
/// a near miss changes the mode rather than starting a run. With it the
/// chip (32 px) is a 48 px target: 44 CSS px on a phone held sideways
/// down to a 308 CSS px tall view (48.6 at 844 x 340).
pub const CHIP_SLOP: (i32, i32) = (4, 8);

/// Round the mode chip's target, this far on every side (clipped to the
/// field), a tap does nothing at all: a thumb that misses the chip taps
/// again instead of starting a run. Beyond it any tap starts.
pub const CHIP_MOAT: i32 = 12;

/// A tap in the moat lights the screen's call to start (`TAP TO FLY
/// AGAIN`, or `TAP OR PRESS SPACE` on the title) gold and steady for
/// this many steps, with the `nudge` blip: the tap was heard, and this
/// is where to tap.
pub const MOAT_NUDGE_STEPS: u64 = 20;

/// The half of the mode chip tapped lights in this colour for this many
/// steps, so the thumb sees which way it stepped.
pub const CHIP_FLASH: Rgb = sandbox_ui::pixel::palette::NAVY;
pub const CHIP_FLASH_STEPS: u64 = 6;

/// The area of the mode chip drawn at `chip` that takes taps: the chip
/// and its slop.
pub fn chip_target(chip: Rect) -> Rect {
    let (sx, sy) = CHIP_SLOP;
    Rect::new(chip.x - sx, chip.y - sy, chip.w + 2 * sx, chip.h + 2 * sy)
}

/// The storage key of `key` (the best or the splits) for record `slot`:
/// a heat's, or CADET's.
fn slot_key(key: &str, slot: usize) -> String {
    match (slot, key) {
        (CADET_SLOT, STORAGE_KEY) => CADET_BEST_KEY.to_string(),
        (CADET_SLOT, R8_BEST_KEY) => R8_CADET_BEST_KEY.to_string(),
        (CADET_SLOT, R9_BEST_KEY) => R9_CADET_BEST_KEY.to_string(),
        (CADET_SLOT, R10_BEST_KEY) => R10_CADET_BEST_KEY.to_string(),
        (CADET_SLOT, _) => CADET_SPLITS_KEY.to_string(),
        (ASSIST_SLOT, STORAGE_KEY) => ASSIST_BEST_KEY.to_string(),
        (ASSIST_SLOT, SPLITS_KEY) => ASSIST_SPLITS_KEY.to_string(),
        (ASSIST_SLOT, R10_BEST_KEY) => R10_ASSIST_BEST_KEY.to_string(),
        // No assisted best before round sixteen: a key never written.
        (ASSIST_SLOT, key) => format!("{key}.assist"),
        (heat, _) => heat_key(key, heat as u32),
    }
}

/// What a SEEDED run puts aside as it launches and gets back as it is put
/// away: it saves nothing (decision 3).
#[derive(Clone, Debug)]
struct Kept {
    progress: Progress,
    records: Vec<(u64, Vec<u64>)>,
    daily: Daily,
    /// The best, its splits and the pace to beat, as they were.
    best: (u64, Vec<u64>, u64, Vec<u64>),
}

/// The storage key of `key` at heat `heat`: heat 0 keeps the plain key
/// (so no best from before heat is lost), heat 1 adds `.h1` and so on.
pub fn heat_key(key: &str, heat: u32) -> String {
    match heat {
        0 => key.to_string(),
        heat => format!("{key}.h{heat}"),
    }
}

/// The mode chip on the hangar, in canvas pixels, for a layout.
pub fn heat_chip(layout: &Layout) -> Rect {
    layout.hangar.chip
}

/// Where the FULL button sits on the field (left, top, width, height):
/// its lower right corner, clear of the title and the waiting fighter.
pub const FULL_BUTTON: (i32, i32, i32, i32) = (180, 268, 56, 44);

/// The FULL button at `FULL_BUTTON` on a field whose top left is
/// `field`.
fn full_button(field: (i32, i32)) -> Rect {
    let (x, y, w, h) = FULL_BUTTON;
    Rect::new(field.0 + x, field.1 + y, w, h)
}

impl Layout {
    pub fn field_rect(&self) -> Rect {
        Rect::new(self.field.0, self.field.1, FIELD_W as i32, FIELD_H as i32)
    }

    /// The same layout with the field drawn `(dx, dy)` off (a shake).
    pub fn shifted(&self, dx: i32, dy: i32) -> Layout {
        Layout {
            field: (self.field.0 + dx, self.field.1 + dy),
            ..self.clone()
        }
    }

    /// A field point in canvas pixels.
    pub fn to_canvas(&self, (x, y): (f32, f32)) -> (i32, i32) {
        (
            self.field.0 + x.round() as i32,
            self.field.1 + y.round() as i32,
        )
    }
}

/// Sideways: scores and help (the items held, once a game is on) left of
/// the field, PAUSE and big ACTIVE and BOMB buttons right of it for the
/// right thumb.
pub fn landscape() -> Layout {
    Layout {
        size: (560, 336),
        field: (160, 8),
        title_pos: Some((484, 22)),
        stat_boxes: vec![
            ("SCORE", Rect::new(4, 12, 144, 44)),
            ("BEST", Rect::new(4, 64, 70, 44)),
            // The zone's depth and multiplier (round sixteen).
            ("DEPTH", Rect::new(78, 64, 70, 44)),
            ("ZONE", Rect::new(4, 116, 46, 44)),
            ("LIVES", Rect::new(54, 116, 46, 44)),
            ("SCRAP", Rect::new(102, 116, 46, 44)),
            ("CHAIN", Rect::new(4, 168, 70, 40)),
            ("DANGER", Rect::new(78, 168, 70, 40)),
        ],
        buttons: vec![
            Button::new("pause", "PAUSE", Rect::new(460, 64, 96, 44)),
            Button::new("active", "ACTIVE", Rect::new(412, 120, 144, 100)),
            Button::new("bomb", "BOMB", Rect::new(412, 228, 144, 100)),
            sound_button(Rect::new(412, 64, 44, 44)),
        ],
        help: &KEY_HELP,
        help_pos: (8, 218),
        cargo: Some(Rect::new(4, 212, 144, 116)),
        full: full_button((160, 8)),
        hangar: hub::landscape_hangar(),
    }
}

/// The upright CHAIN and DANGER strips' height: scale 2 text (14 px)
/// between the frame's lines (3 px each side).
pub const STRIP_H: i32 = 20;

/// Upright, the zone, its depth and multiplier, and the fractures
/// (round sixteen): a strip of its own between the meters and the
/// field (`("DEPTH", PORTRAIT_DEPTH)` in the stat boxes).
pub const PORTRAIT_DEPTH: Rect = Rect::new(4, 62, 248, STRIP_H);

/// Upright: scores on top, the field, ACTIVE and BOMB side by side under
/// it.
pub fn portrait() -> Layout {
    Layout {
        size: (256, 504),
        field: (8, 108),
        title_pos: None,
        stat_boxes: vec![
            // Nine digits at scale 2: the sector is on its banner, the
            // route, the tally, the pause box and the game over instead.
            ("SCORE", Rect::new(4, 3, 120, 36)),
            ("LIVES", Rect::new(128, 3, 36, 36)),
            // A strip of meters between the boxes and the field: 14 px
            // of scale 2 text inside the frame's two lines.
            ("CHAIN", Rect::new(4, 40, 124, STRIP_H)),
            ("DANGER", Rect::new(128, 40, 124, STRIP_H)),
            // Round sixteen's zone, multiplier and fractures: a strip
            // of its own, the canvas 22 px taller for it (at 390 CSS px
            // wide the width still sets the scale).
            ("DEPTH", PORTRAIT_DEPTH),
        ],
        buttons: vec![
            // Touch targets keep `SOUND_MIN` (40): from the top edge, so
            // they end with the boxes.
            Button::new("pause", "II", Rect::new(212, 0, 40, 40)),
            Button::new("active", "ACTIVE", Rect::new(8, 436, 116, 60)),
            Button::new("bomb", "BOMB", Rect::new(132, 436, 116, 60)),
            sound_button(Rect::new(168, 0, 40, 40)),
        ],
        help: &[],
        help_pos: (0, 0),
        cargo: None,
        full: full_button((8, 108)),
        hangar: hub::portrait_hangar(),
    }
}

/// A finger (or mouse button) flying the ship: the ship follows the
/// finger's motion from where both were when it went down.
#[derive(Clone, Copy, Debug)]
struct Drag {
    id: PointerId,
    /// Where the finger went down (moved along when the ship meets an
    /// edge, so turning back moves it at once).
    start: (i32, i32),
    pos: (i32, i32),
    /// Where the ship was then.
    ship: (f32, f32),
}

impl Drag {
    fn target(&self) -> (f32, f32) {
        (
            self.ship.0 + (self.pos.0 - self.start.0) as f32,
            self.ship.1 + (self.pos.1 - self.start.1) as f32,
        )
    }
}

/// A screen shake: `px` at its start, decaying over `steps`, with
/// `left` to go.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shake {
    pub px: u32,
    pub steps: u32,
    pub left: u32,
}

impl Shake {
    /// How far the field is jolted now (0 once over).
    pub fn reach(&self) -> u32 {
        (self.px * self.left).div_ceil(self.steps.max(1))
    }
}

/// The bombs' sky flash (drawing only): the step the last flash began
/// ([`Game::steps`]), and whether the bomb going off now flashes. A
/// bomb within [`BOMB_FLASH_GAP`] steps of the last flash does not.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BombFlash {
    pub at: Option<u64>,
    pub lit: bool,
}

impl BombFlash {
    /// A bomb went off at `step`: it flashes unless the last flash began
    /// under [`BOMB_FLASH_GAP`] steps ago.
    pub fn bomb(&mut self, step: u64) {
        self.lit = self
            .at
            .is_none_or(|at| step.saturating_sub(at) >= BOMB_FLASH_GAP);
        if self.lit {
            self.at = Some(step);
        }
    }
}

/// The chain's tier changed: the new multiplier, up or down, and the
/// step it changed ([`Game::steps`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Callout {
    pub mul: u32,
    pub up: bool,
    pub step: u64,
}

/// A wipe (round fourteen): its award (`skyfire_core::Award`), where
/// the formation's last enemy fell (field px) and the step
/// ([`Game::steps`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wipe {
    pub award: Award,
    pub x: f32,
    pub y: f32,
    pub step: u64,
}

/// A wipe's `WIPE` rises off the formation's last kill this long (the
/// size and life of a QUICK): it says why the drops there came. The
/// drops (scrap, a bomb, a shield) are the award itself.
pub const WIPE_POP_STEPS: u64 = 40;
/// A wipe's charge goes into the active at once: the ACTIVE plate's
/// rim pulses gold this long, on `ITEM_PULSE_BEAT` and off (2 flashes
/// a second, as an item's).
pub const WIPE_PULSE_STEPS: u64 = 60;
/// A wipe's sound: the tally's tick of a bonus counted, until
/// `game-music` gives it its own.
pub const WIPE_SOUND: &str = "tally";
/// The word that rises off a wiped formation's last kill.
pub const WIPE_WORD: &str = "WIPE";

/// A shield broke: where the ship was (field px) and the step it broke
/// ([`Game::steps`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shatter {
    pub x: f32,
    pub y: f32,
    pub step: u64,
}

/// A boss going up in explosions, from where it fell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wreck {
    pub x: f32,
    pub y: f32,
    /// When it fell ([`Game::steps`]).
    pub step: u64,
    pub theme: Theme,
    pub kind: BossKind,
    /// The zone it fell in (its colours).
    pub lap: u32,
    /// A warden's own hull, the attack it fired last (a warden's one
    /// part) and a champion's tint, so it burns as it flew.
    pub warden: Option<Warden>,
    pub attack: Attack,
    pub champion: Option<Tint>,
}

/// Which mark a run's game over judges it against ([`Yardstick`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// The mode's best, as ever (`Game::old_best`, beaten: `new_best`).
    Best,
    /// The bare best (`Progress::bare`): a run without rookie shields
    /// while that is under the NORMAL best.
    Bare,
    /// The pilot's first run without rookie shields: it sets the bare
    /// best.
    BareSet,
}

/// What a run's game over measures it against ([`Game::yardstick`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Yardstick {
    pub mark: Mark,
    /// The number to beat as the run started (the best, or the bare
    /// best); for `BareSet`, the bare best this run set (its score).
    pub value: u64,
    /// The run's score passed `value` (`BareSet`: always).
    pub beaten: bool,
}

pub struct Game {
    pub web: bool,
    pub phase: Phase,
    pub field: Field,
    /// The best score, live once this run has passed it.
    pub best: u64,
    /// This run has beaten the best it started with.
    pub new_best: bool,
    /// The best score when this run started.
    pub old_best: u64,
    /// This run's score at the end of each sector (run order), the best
    /// run's (to save), and the one this run races (its pace).
    pub splits: Vec<u64>,
    pub best_splits: Vec<u64>,
    pub rival: Vec<u64>,
    /// Steps since the start, for banners and blinking.
    pub steps: u64,
    /// The banner up now and the messages waiting for it.
    pub banners: Banners,
    pub sound_on: bool,
    /// The music's level, 0 (OFF) to 3 (full); saved.
    pub music_level: u8,
    /// Scanlines over the screen: a setting, off by default (the hi-bit
    /// look); `main` passes it to the display each frame.
    pub scanlines: bool,
    /// The look the game draws in (`plans/claude/skyfire-retro8.md`):
    /// draw-only, the retro 8-bit look by default.
    pub look: Look,
    /// Calm motion (the player's "reduce motion"): no decorative motion
    /// such as the logo's sheen. Off by default; a shell may set it.
    pub reduced_motion: bool,
    /// The step the music's level last changed, for its note.
    music_changed: Option<u64>,
    /// Seeds the next game's field.
    seed: u64,
    /// Sounds to play, oldest first ([`Game::take_sounds`]).
    sounds: Vec<&'static str>,
    /// Jingles to play, oldest first ([`Game::take_jingles`]).
    jingles: Vec<&'static str>,
    /// A bomb press waiting for the next step.
    bomb_queued: bool,
    /// An active press waiting for the next step.
    active_queued: bool,
    pub(crate) over_step: u64,
    drags: Vec<Drag>,
    /// How far the fighter has flown, in steps of normal flight (the
    /// stars drift by it; a jump between sectors adds a lot).
    pub travel: f32,
    /// -1 banking left, 1 right, 0 level.
    pub bank: i32,
    /// The ship's drawn pose, -2 to 2 (hard left to hard right): one
    /// step into a bank at once, the second after `LEAN_STEPS` of it,
    /// back to level a step a step. Drawing only.
    pub lean: i32,
    lean_held: u32,
    pub wreck: Option<Wreck>,
    /// The map's choice under the keyboard cursor, left to right.
    pub route_cursor: usize,
    /// Banners asked while the map or the gate was up, to show once play
    /// is back.
    pub held_banners: Vec<String>,
    /// The gate's cursor: a boon row, then BANK (0) or DIVE (1).
    pub gate_cursor: usize,
    /// When the gate's boon was taken: BANK and DIVE wait
    /// `GATE_ARM_STEPS` from it.
    pub boon_at: Option<u64>,
    /// Steps the field stays frozen (hit-stop).
    pub stop: u32,
    pub shake: Shake,
    /// The bombs' sky flash, kept under 3 a second.
    pub bomb_flash: BombFlash,
    /// Steps the DANGER meter still flashes after a rise.
    pub danger_flash: u32,
    /// The sky's mood ([`palette::mood`]): the last change, from and to,
    /// and the step it came.
    pub sky: SkyChange,
    /// The last change of the chain's tier, called out over the ship.
    pub callout: Option<Callout>,
    /// The last shield break, for its shatter (and `SHIELD GONE`).
    pub shatter: Option<Shatter>,
    /// The last wipe award, for its `WIPE` and the pulse on the gear.
    pub wipe: Option<Wipe>,
    /// The last synergy formed and the step it did, for its banner
    /// (`Field::take_synergies`; the HUD's sigils read
    /// `Field::synergies`).
    pub synergy: Option<(Synergy, u64)>,
    /// The boss fights ended on this run screen (`Field::take_boss_ends`,
    /// drained every step) and the step each ended, oldest first: for
    /// the tally and the pops (round seventeen).
    pub boss_ends: Vec<(BossEnd, u64)>,
    /// The gun's family as last seen: a change is a swap.
    held: Family,
    /// The last gun swap: the new family and the step, for its callout.
    pub swap: Option<(Family, u64)>,
    /// The last pod that paid points instead: where the ship took it and
    /// the step, for its `+500`.
    pub bonus: Option<(f32, f32, u64)>,
    /// Where a quick kill's points ended and the step they did: its
    /// `QUICK` stays there until `QUICK_STEPS` in all.
    pub quick_echoes: Vec<(f32, f32, u64)>,
    /// Plated hits still throwing sparks.
    pub sparks: Vec<Spark>,
    /// What the pilot has done over all runs.
    pub progress: Progress,
    /// First-time hints shown this run, a bit each.
    hints: u8,
    /// This lap's boss twist (`BOSS_TWISTS`), told on its first
    /// WARNING's second line; taken as that warning comes.
    boss_twist: Option<&'static str>,
    /// The second line of the WARNING up now, if it tells a twist.
    warning_twist: Option<&'static str>,
    /// `SHIELD_NEWS` waits for this lap's first free shield.
    shield_news: bool,
    /// A finger or a key has flown the ship this run.
    flown: bool,
    /// The hangar's screen state (the ready screen).
    pub hub: Hub,
    /// DAILY's record of its day, and whether the run under way (or just
    /// over) is the DAILY run.
    pub daily: Daily,
    pub daily_run: bool,
    /// The wall clock (ms since the epoch) as `main` last set it: the
    /// day for DAILY.
    pub clock_ms: u64,
    /// The step the run's first enemy came in, for the drag hint.
    wave_at: Option<u64>,
    /// Something to keep came up: the next outcome is a save.
    saving: bool,
    /// Medals first earned in this run, a bit each.
    pub run_medals: u32,
    /// What this run did towards the medals.
    pub facts: RunFacts,
    /// The highest heat open when this run started (a heat opened since
    /// is NEW on the game over screen).
    heat_before: u32,
    /// The run under way is a new pilot's NORMAL run, with rookie
    /// shields (`launch_shielded` as it started).
    pub rookie_run: bool,
    /// The bare best (`Progress::bare`) as the run under way started.
    bare_before: Option<u64>,
    /// The heat picked for the next run, and each heat's best score and
    /// splits, then CADET's (the picked one's mirror `best` and
    /// `best_splits`).
    pub heat: u32,
    /// CADET is picked for the next run (the enemy world at
    /// `CADET_RATE`, its own best, no medals, no heat opened).
    pub cadet: bool,
    /// The assist options picked in SETUP for the next run
    /// ([`Game::set_assist`]).
    pub assist: Assist,
    /// Runs in a row lost in the first sector at the normal pace.
    short_runs: u32,
    records: Vec<(u64, Vec<u64>)>,
    /// The rules round 8 bests by slot, as `records` (0: none), read
    /// only, for the LOG.
    r8_bests: Vec<u64>,
    /// The rules round 9 bests by slot, as `records` (0: none), read
    /// only, for the LOG.
    r9_bests: Vec<u64>,
    /// The rules round 10 bests by slot, as `records` (0: none), read
    /// only, for the LOG.
    r10_bests: Vec<u64>,
    /// A rules round 10 gate save was found ([`R10_RUN_KEY`]): it is
    /// dropped, and cleared with the next saves.
    old_run: bool,
    /// The code of the SEEDED run flying or over ([`Game::launch_seeded`]),
    /// and the code typed last (saved under [`SEED_KEY`]).
    pub seeded: Option<SeedCode>,
    pub typed_code: Option<SeedCode>,
    /// What a SEEDED run put aside.
    kept: Option<Box<Kept>>,
    /// The gate save in hand, with the run's splits: written at each
    /// gate and on DIVE, gone when the run ends ([`RUN_KEY`]).
    saved_run: Option<(RunSave, Vec<u64>)>,
    /// A gate save was found unreadable (another version) and dropped:
    /// the title may say so once.
    pub dropped_save: bool,
    /// The mode chip's half last tapped (`true` the left) and the step
    /// it was tapped on, for its flash.
    chip_tap: Option<(bool, u64)>,
    /// The step of the last tap in the chip's moat, for the nudge.
    nudge: Option<u64>,
    /// The step END RUN was armed on, while the pause waits for the
    /// second tap.
    end_armed: Option<u64>,
    /// Where and when the last tap that changed the screen landed: a
    /// press near it soon after is its echo (`ECHO_STEPS`).
    echo: Option<((i32, i32), u64)>,
    /// The item last taken and the step, for its pulse in the item row.
    item_taken: Option<(Item, u64)>,
    /// Items taken in a fight, whose plate named them only: what they
    /// do is told at the next calm, if still held.
    owed_lines: Vec<Item>,
    /// The page can go full screen (the FULL button and key work).
    pub fullscreen: bool,
    /// A full screen toggle asked for, waiting for `main`.
    full_asked: bool,
    /// The last sector tally, the step it came and the pace then (the
    /// score less the best run's at that sector).
    pub tally: Option<(Tally, u64, Option<i64>)>,
    /// The medals the last clear won, rows of its tally (decision 2 A).
    pub tally_medals: Vec<&'static str>,
    /// The music's loop and the tempo heard in it ([`Game::music`]).
    tempo: Option<(MusicLoop, TempoFollow)>,
    /// The run sector whose waves last asked the music for a stage
    /// step, and that step: the floor of its boss's tempo.
    stage_asked: Option<(u32, u8)>,
    /// The step this run launched: the rail falls away under the ship
    /// for `draw::RAIL_STEPS` (round eleven, D4 B).
    pub launched: Option<u64>,
}

impl Game {
    pub fn new(web: bool, seed: u64, best: u64) -> Self {
        // Every run's seed has a code: its low bits only.
        let seed = run_seed(seed);
        Self {
            web,
            phase: Phase::Ready,
            field: Field::new(seed),
            best,
            new_best: false,
            old_best: best,
            splits: Vec::new(),
            best_splits: Vec::new(),
            rival: Vec::new(),
            steps: 0,
            banners: Banners::default(),
            sound_on: true,
            music_level: MUSIC_LEVELS - 1,
            scanlines: false,
            look: Look::default(),
            reduced_motion: false,
            music_changed: None,
            seed,
            sounds: Vec::new(),
            jingles: Vec::new(),
            bomb_queued: false,
            active_queued: false,
            over_step: 0,
            drags: Vec::new(),
            travel: 0.0,
            bank: 0,
            lean: 0,
            lean_held: 0,
            wreck: None,
            route_cursor: 0,
            held_banners: Vec::new(),
            gate_cursor: 0,
            boon_at: None,
            stop: 0,
            shake: Shake::default(),
            bomb_flash: BombFlash::default(),
            danger_flash: 0,
            sky: SkyChange::default(),
            callout: None,
            shatter: None,
            wipe: None,
            synergy: None,
            boss_ends: Vec::new(),
            held: Family::Fan,
            swap: None,
            bonus: None,
            quick_echoes: Vec::new(),
            sparks: Vec::new(),
            tally: None,
            tally_medals: Vec::new(),
            tempo: None,
            stage_asked: None,
            launched: None,
            progress: Progress::default(),
            hints: 0,
            boss_twist: None,
            warning_twist: None,
            shield_news: false,
            hub: Hub::default(),
            daily: Daily::default(),
            daily_run: false,
            clock_ms: 0,
            flown: false,
            wave_at: None,
            saving: false,
            fullscreen: false,
            full_asked: false,
            run_medals: 0,
            facts: RunFacts::default(),
            heat_before: 0,
            rookie_run: false,
            bare_before: None,
            heat: 0,
            cadet: false,
            assist: Assist::OFF,
            short_runs: 0,
            chip_tap: None,
            nudge: None,
            end_armed: None,
            echo: None,
            item_taken: None,
            owed_lines: Vec::new(),
            records: vec![(0, Vec::new()); ASSIST_SLOT + 1],
            r8_bests: vec![0; ASSIST_SLOT + 1],
            r9_bests: vec![0; ASSIST_SLOT + 1],
            r10_bests: vec![0; ASSIST_SLOT + 1],
            old_run: false,
            seeded: None,
            typed_code: None,
            kept: None,
            saved_run: None,
            dropped_save: false,
        }
    }

    /// The mode chip (CADET, NORMAL, the heats open) is up: on the
    /// ready screen, and on the game over screen once it takes taps.
    pub fn heat_offered(&self) -> bool {
        // A DAILY run's game over flies the same day again: no chip.
        let over = self.phase == Phase::Over
            && self.restart_open()
            && !self.daily_run
            && self.seeded.is_none();
        self.phase == Phase::Ready || over
    }

    /// The mode chip's text: `< CADET >`, `< NORMAL >` or `< HEAT 2 >`.
    pub fn mode_label(&self) -> String {
        if self.hub.locked && self.phase == Phase::Ready {
            return format!("< HEAT {} >", self.progress.heat + 1);
        }
        match (self.cadet, self.heat) {
            (true, _) => "< CADET >".to_string(),
            (false, 0) => "< NORMAL >".to_string(),
            (false, heat) => format!("< HEAT {heat} >"),
        }
    }

    /// The run under way (or just over) is a CADET run.
    pub fn cadet_run(&self) -> bool {
        self.field.pace() == Pace::Cadet
    }

    /// The record picked for the next run.
    fn slot(&self) -> usize {
        if self.assist != Assist::OFF {
            ASSIST_SLOT
        } else if self.cadet {
            CADET_SLOT
        } else {
            self.heat as usize
        }
    }

    /// The record of the run under way (or just over).
    fn run_slot(&self) -> usize {
        if self.field.assisted() {
            ASSIST_SLOT
        } else if self.cadet_run() {
            CADET_SLOT
        } else {
            self.field.heat as usize
        }
    }

    /// A heat was opened in this run.
    pub fn heat_opened(&self) -> bool {
        self.progress.heat > self.heat_before
    }

    /// The HEAT chip where it shows now: on the ready screen, or in the
    /// game over box.
    pub fn heat_chip_at(&self, layout: &Layout) -> Rect {
        match self.phase {
            Phase::Over => self.summary_chip(layout.field_rect()),
            _ => heat_chip(layout),
        }
    }

    /// Where the mode chip takes taps now: the chip and its slop.
    pub fn heat_target_at(&self, layout: &Layout) -> Rect {
        chip_target(self.heat_chip_at(layout))
    }

    /// Where a tap near the mode chip does nothing now: `CHIP_MOAT`
    /// round its target, on the field.
    pub fn heat_moat_at(&self, layout: &Layout) -> Rect {
        let target = self.heat_target_at(layout);
        if self.phase == Phase::Ready {
            // The hangar's chip: its moat on the canvas.
            return hub::grow(target, CHIP_MOAT, layout);
        }
        let m = CHIP_MOAT;
        let field = layout.field_rect();
        let left = (target.x - m).max(field.x);
        let top = (target.y - m).max(field.y);
        let right = (target.x + target.w + m).min(field.x + field.w);
        let bottom = (target.y + target.h + m).min(field.y + field.h);
        Rect::new(left, top, right - left, bottom - top)
    }

    /// A tap in the moat lit the call to start, for `MOAT_NUDGE_STEPS`.
    pub fn nudged(&self) -> bool {
        self.nudge
            .is_some_and(|at| self.steps < at + MOAT_NUDGE_STEPS)
    }

    /// The game over screen takes a new press now.
    fn restart_open(&self) -> bool {
        self.steps >= self.over_step + RESTART_STEPS
    }

    /// Pick heat `heat` (within those open) for the next run at the
    /// normal pace.
    #[cfg(test)]
    pub fn pick_heat(&mut self, heat: u32) {
        self.pick_mode(false, heat);
    }

    /// Pick CADET, or heat `heat` (within those open), for the next run:
    /// its own best and pace. On the game over screen the run's numbers
    /// stay up; the mode's best comes in when the next run starts.
    pub fn pick_mode(&mut self, cadet: bool, heat: u32) {
        let heat = if cadet {
            0
        } else {
            heat.min(self.progress.heat)
        };
        self.progress.pick = heat;
        self.progress.cadet = cadet;
        if !cadet && heat > 0 {
            // A new heat's NEW tag goes once it is picked.
            hangar::see(&mut self.progress, &[Part::Heat(heat)]);
        }
        if self.phase == Phase::Over {
            (self.cadet, self.heat) = (cadet, heat);
            self.saving = true;
            return;
        }
        let slot = self.slot();
        self.records[slot] = (self.best, self.best_splits.clone());
        (self.cadet, self.heat) = (cadet, heat);
        self.load_heat();
        // The waiting field shows the mode's danger and pace.
        self.field = self.new_field();
    }

    /// A field for the next run, at the mode picked.
    fn new_field(&self) -> Field {
        if self.daily_run {
            // The day's seed, NORMAL pace, heat 0, the docks open.
            let setup = Setup {
                heat: 0,
                ..self.setup()
            };
            // DAILY banks itself at FIRST LIGHT.
            let mut field = Field::with(hangar::daily_seed(self.daily.day), setup);
            field.bank_at = Some(skyfire_core::FIRST_LIGHT);
            return field;
        }
        let mut field = match self.seeded {
            Some(code) => Field::seeded(code, self.setup()),
            None => Field::with(self.seed, self.setup()),
        };
        if self.cadet {
            field.set_pace(Pace::Cadet);
        }
        // DAILY flies as it is for everyone: no assist.
        field.set_assist(self.assist);
        field
    }

    /// Take the picked mode's best and pace as the ones to beat.
    fn load_heat(&mut self) {
        (self.best, self.best_splits) = self.records[self.slot()].clone();
        self.old_best = self.best;
        self.rival = self.best_splits.clone();
    }

    /// How the next run starts: the docks the progress opens, the heat
    /// picked.
    fn setup(&self) -> Setup {
        Setup {
            unlocks: self.progress.unlocks(),
            heat: self.heat,
        }
    }

    /// The next mode on the chip, `step` along CADET, NORMAL and the
    /// heats open, round to the other end. On the hangar from the second
    /// run, the next heat not yet open comes last (design rule 3): it
    /// shows its condition and never flies.
    fn next_heat(&mut self, step: i32) {
        let open = self.progress.heat as i32 + 2;
        let locked = self.phase == Phase::Ready
            && self.progress.runs >= 2
            && self.progress.heat < HEAT_LEVELS;
        let count = open + i32::from(locked);
        let at = match (self.hub.locked, self.cadet) {
            (true, _) => open,
            (false, true) => 0,
            (false, false) => self.heat as i32 + 1,
        };
        let to = (at + step).rem_euclid(count);
        self.hub.locked = to == open;
        match to {
            _ if self.hub.locked => {}
            0 => self.pick_mode(true, 0),
            n => self.pick_mode(false, n as u32 - 1),
        }
    }

    /// Whether the FULL button shows: full screen is offered and the
    /// ready or pause screen is up.
    pub fn full_shown(&self) -> bool {
        self.fullscreen && matches!(self.phase, Phase::Ready | Phase::Paused)
    }

    /// Whether a full screen toggle was asked for since the last call
    /// (`main` does it, inside the tap's user gesture).
    pub fn take_fullscreen(&mut self) -> bool {
        std::mem::take(&mut self.full_asked)
    }

    /// The page was hidden or the window lost focus: a game in play
    /// pauses (quietly), anything else stays.
    pub fn focus_lost(&mut self) {
        if self.phase == Phase::Playing {
            self.pause();
            self.sounds.retain(|&s| s != "pause");
        }
    }

    /// The sounds to play since the last call, by name.
    pub fn take_sounds(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.sounds)
    }

    /// What is held: the keys, plus the latest finger flying the ship
    /// (which also fires).
    pub fn held(&self, keys: Held) -> Held {
        Held {
            fire: keys.fire || !self.drags.is_empty(),
            target: self.drags.last().map(Drag::target),
            ..keys
        }
    }

    /// One 1/60 s step.
    pub fn step(&mut self, keys: Held) -> Outcome {
        self.steps += 1;
        if self.phase != Phase::Playing {
            // The stars drift on behind the ready and game over screens.
            if self.phase != Phase::Paused {
                self.travel += 1.0;
            }
            self.bank = 0;
            (self.lean, self.lean_held) = (0, 0);
            if self.phase == Phase::Ready {
                self.hangar_step();
                // A light-up recorded on entry is kept at once.
                return self.outcome();
            }
            return Outcome::Continue;
        }
        let moved = keys.left || keys.right || keys.up || keys.down || keys.fire;
        if moved || keys.target.is_some() || !self.drags.is_empty() {
            self.flown = true;
        }
        self.shake.left = self.shake.left.saturating_sub(1);
        self.danger_flash = self.danger_flash.saturating_sub(1);
        // The sky follows the danger shown on the meter (a lost ship's
        // ease cools it too).
        let mood = palette::mood(self.field.difficulty());
        if mood != self.sky.to {
            self.sky = SkyChange {
                from: self.sky.to,
                to: mood,
                at: self.steps,
            };
        }
        // So does the music's tempo, hit-stops included.
        self.follow_tempo();
        if self.stop > 0 {
            // Hit-stop: the whole field waits, bullets included.
            self.stop -= 1;
            return Outcome::Continue;
        }
        self.tell_owed_lines();
        let now = banner_now(&self.field, self.steps, self.banner_sees());
        self.banners.step(&now);
        // Where the boss is before a bomb or an active can down it.
        let boss = self.field.boss;
        let theme = self.field.theme();
        if std::mem::take(&mut self.bomb_queued) {
            self.field.bomb();
        }
        if std::mem::take(&mut self.active_queued) {
            self.field.use_active();
        }
        let x = self.field.ship.x;
        let ship = &self.field.ship;
        let gear = (ship.level, ship.shield, self.field.bombs);
        let event = self.field.step(self.held(keys));
        if let Some(wipe) = self.field.take_wipes().pop() {
            // A formation shot down whole: WIPE off its last kill, and a
            // charge on the ACTIVE plate (drops show themselves).
            self.wipe = Some(Wipe {
                award: wipe.award,
                x: wipe.x,
                y: wipe.y,
                step: self.steps,
            });
            self.sounds.push(WIPE_SOUND);
        }
        // A synergy formed (the field sounds it): the last one's banner,
        // asked after the item's own (below).
        let formed = self.field.take_synergies().last().copied();
        if let Some(formed) = formed {
            self.synergy = Some((formed, self.steps));
        }
        // One drain feeds the NO-HIT and TIME UP callouts.
        let ends = self.field.take_phases();
        self.banners.phase_ended(&ends, self.steps);
        // The surges that ended this step pop their pots.
        let surges = self.field.take_surge_ends();
        self.banners.surge_ended(&surges, self.steps);
        let steps = self.steps;
        let fights = self.field.take_boss_ends();
        self.boss_ends
            .extend(fights.into_iter().map(|end| (end, steps)));
        if self.wave_at.is_none() && !self.field.enemies.is_empty() {
            self.wave_at = Some(self.steps);
        }
        // A quick kill's points go now: its QUICK stays a while.
        let hold = QUICK_STEPS - u64::from(skyfire_core::POP_STEPS);
        self.quick_echoes.retain(|e| self.steps <= e.2 + hold);
        for pop in self.field.pops.iter().filter(|p| p.quick && p.steps == 1) {
            self.quick_echoes.push((pop.x, pop.y, self.steps));
        }
        let dx = self.field.ship.x - x;
        self.bank = if dx < -BANK_SPEED {
            -1
        } else if dx > BANK_SPEED {
            1
        } else {
            0
        };
        self.lean_into_bank();
        self.travel += 1.0 + backdrop::warp(&self.field);
        // A boss can fall on the step a ship is lost, which the step
        // reports instead: the clear still counts.
        let cleared = self.field.cleared();
        if let (true, Some(boss)) = (cleared, boss) {
            self.wreck = Some(Wreck {
                x: boss.x,
                y: boss.y,
                step: self.steps,
                theme,
                kind: boss.kind,
                lap: boss.zone,
                warden: boss.warden,
                attack: boss.attack,
                champion: boss.champion,
            });
        }
        if !self.field.ship.in_play() {
            // The next ship comes in at the start: fingers fly it from there.
            for drag in &mut self.drags {
                drag.start = drag.pos;
                drag.ship = SHIP_START;
            }
        }
        if let Some(age) = self.tally_age()
            && age < TALLY_STEPS
            && age.is_multiple_of(TALLY_TICK)
        {
            self.sounds.push("tally");
        }
        // The time bonus's run, once, as the count climbs (round 17).
        self.sounds.extend(self.tally_cue());
        self.gather_facts(event);
        if let Some(left) = self.countdown()
            && left > 0
            && left <= COUNTDOWN_STEPS
            && left.is_multiple_of(60)
        {
            self.sounds.push("countdown");
        }
        let over = event == FieldEvent::GameOver;
        let sounds = self.field.take_sounds();
        // A surge's warning sound brings its banner.
        if sounds.contains(&Sound::Surge) {
            self.show(banners::SURGE_WORD);
        }
        self.juice(&sounds);
        self.gun_news(gear, &sounds);
        // The game over jingle stands in for the last ship's crash.
        let sounds = sounds
            .into_iter()
            .filter(|&s| !(over && s == Sound::PlayerHit));
        self.sounds
            .extend(sounds.filter_map(|s| crate::sounds::field_sound(s, &self.field)));
        match event {
            FieldEvent::Nothing => {}
            FieldEvent::ExtraLife => self.show("EXTRA SHIP".to_string()),
            FieldEvent::ItemTaken => {
                if let Some(item) = self.field.taken {
                    self.item_news(item);
                }
            }
            // The map says how to pick on its own foot (`MAP_HELP`): no
            // banner could read over it (round fifteen).
            FieldEvent::RouteOpen => {}
            FieldEvent::StageStart => {
                // A dock has no clear: its split is the score as it ends.
                let done = self.field.run_sector() as usize - 1;
                if self.splits.len() < done {
                    self.splits.resize(done, self.field.score);
                }
                self.show(self.sector_name());
                self.reach();
                match self.field.node {
                    Node::Shop => self.hint(HINT_SHOP, "PODS COST SCRAP"),
                    node if !node.fights() => self.hint(HINT_DOCK, "FLY INTO A POD"),
                    _ => {}
                }
            }
            FieldEvent::BossWarning => {
                self.warning_twist = self.boss_twist.take();
                self.show("WARNING".to_string());
            }
            FieldEvent::StageClear => {
                self.show("LEG CLEAR".to_string());
                self.cleared();
                self.clear_jingle();
            }
            FieldEvent::BossEscaped => {
                // A warden's escape (to its salvage) says so; a zone
                // boss's goes straight to the gate, whose panel says it,
                // and a banner held there would show in the next zone.
                if self.field.leg != Leg::Gate {
                    self.show("ESCAPED".to_string());
                }
                // Its tally holds the share it paid (`Tally::escaped`);
                // no medals and no fastest boss for an escape.
                let pace = self.split();
                self.tally = self.field.tally.map(|t| (t, self.steps, pace));
                self.tally_medals.clear();
            }
            FieldEvent::GateOpen => {
                // FIRST LIGHT is kept at once: the best, the splits, a
                // win (the lap 1 win before round fifteen).
                // No banner of its own: the gate's panel names the gate
                // and its rung.
                let first = self.field.zone() == skyfire_core::FIRST_LIGHT;
                if first {
                    self.jingles.push(JINGLE_VICTORY);
                }
                if first && self.ladder_run() {
                    self.progress.wins = self.progress.wins.saturating_add(1);
                    // A win at a heat opens the next.
                    let next = (self.heat + 1).min(HEAT_LEVELS);
                    if next > self.progress.heat {
                        self.progress.heat = next;
                        self.show(format!("HEAT {next} OPEN"));
                    }
                }
                self.reach();
                self.pass_best();
                self.keep_gate_save();
                self.saving = true;
            }
            FieldEvent::ZoneStart => {
                // The wave twist rides on the title (`second_line`); the
                // boss twist and scarce shields wait for their moment.
                let lap = self.field.zone();
                self.boss_twist = lap_twist(lap, &BOSS_TWISTS);
                self.shield_news = lap_banners(lap).contains(&SHIELD_NEWS);
                self.show(self.sector_name());
                self.reach();
            }
            FieldEvent::ShipLost => {
                self.show(SHIP_DOWN.to_string());
                if cleared {
                    self.show("LEG CLEAR");
                    self.cleared();
                    self.clear_jingle();
                    self.award(FieldEvent::StageClear);
                }
            }
            FieldEvent::GameOver => {
                if cleared {
                    // Its tally, split and medals are kept with the run.
                    self.cleared();
                    self.award(FieldEvent::StageClear);
                }
                return self.finish();
            }
        }
        if let Some(formed) = formed {
            self.show(draw::synergy::banner_key(formed));
        }
        self.release_held();
        self.keep_flight_save();
        self.award(event);
        self.chain_hint();
        if self.shield_news && self.field.free_shields > 0 {
            self.shield_news = false;
            self.show(SHIELD_NEWS);
        }
        let ended = matches!(event, FieldEvent::StageClear | FieldEvent::BossEscaped);
        if self.pass_best() || (ended && self.new_best) {
            return Outcome::Save;
        }
        self.outcome()
    }

    /// The leg's banner: `ZONE 2` at a zone's leg A, `ZONE 2-B` after.
    pub fn sector_name(&self) -> String {
        let (zone, leg) = (self.field.zone(), self.field.zone_leg());
        match leg {
            1 => format!("ZONE {zone}"),
            _ => format!("ZONE {}", lanes::zone_leg(zone, leg)),
        }
    }

    /// The zone and leg for the ZONE box and the pause box: `2-B`.
    pub fn sector_label(&self) -> String {
        lanes::zone_leg(self.field.zone(), self.field.zone_leg())
    }

    /// A boss fell: the sector's split and its tally (counting up), and
    /// what the clear did towards the medals.
    fn cleared(&mut self) {
        let pace = self.split();
        self.tally = self.field.tally.map(|t| (t, self.steps, pace));
        self.tally_medals.clear();
        let field = &self.field;
        let facts = &mut self.facts;
        let least = |was: Option<u32>, now: u32| Some(was.map_or(now, |w| w.min(now)));
        if let Some(tally) = field.tally {
            facts.fastest_boss = least(facts.fastest_boss, tally.steps);
        }
        facts.cleanest = least(facts.cleanest, field.sector_losses + field.sector_bombs);
        if field.node == Node::Hard {
            facts.hard_cleanest = least(facts.hard_cleanest, field.sector_losses);
        }
    }

    /// The run's facts that move every step: its chain, its sector, the
    /// nodes it has fought.
    fn gather_facts(&mut self, event: FieldEvent) {
        let field = &self.field;
        let facts = &mut self.facts;
        facts.best_chain = field.chain.best;
        facts.run_sector = field.run_sector();
        facts.lap = field.lap();
        facts.quick |= field.pops.iter().any(|pop| pop.quick);
        if event == FieldEvent::StageStart {
            facts.hard_fought |= field.node == Node::Hard;
            facts.nest_fought |= field.node == Node::Nest;
        }
    }

    /// The clear jingle when a boss falls, but not the final's (the
    /// victory jingle follows it).
    fn clear_jingle(&mut self) {
        if !self.field.is_final() {
            self.jingles.push(JINGLE_CLEAR);
        }
    }

    /// Save if something to keep came up, else go on.
    fn outcome(&mut self) -> Outcome {
        if std::mem::take(&mut self.saving) {
            Outcome::Save
        } else {
            Outcome::Continue
        }
    }

    /// Medals the field now shows earned for the first time: a banner and
    /// a jingle each, kept in the progress (and saved).
    fn award(&mut self, event: FieldEvent) {
        // CADET earns none: the medals mean the normal pace; a seeded
        // or assisted run keeps none (decision 6).
        if !self.ladder_run() {
            return;
        }
        let new = medals::earned(&self.field, event) & !self.progress.medals;
        if new == 0 {
            return;
        }
        // With the tally up (a clear), a row of it; else a plate.
        let tally = self.tally_age().is_some();
        for (i, medal) in MEDALS.iter().enumerate() {
            if new & (1 << i) == 0 {
                continue;
            }
            if tally && self.tally_medals.len() < draw::TALLY_MEDALS {
                self.tally_medals.push(medal.name);
                #[cfg(test)]
                self.banners.log_in_tally(medal.name, self.steps);
            } else {
                self.show(format!("MEDAL: {}", medal.name));
            }
        }
        self.sounds.push("medal");
        self.progress.medals |= new;
        self.run_medals |= new;
        self.saving = true;
    }

    /// The furthest sector reached over all runs moves on with this one.
    fn reach(&mut self) {
        let sector = self.field.run_sector();
        if self.field.assisted() {
            // An assisted run lights nothing on the ladder (decision 6).
            return;
        }
        self.progress.sector = self.progress.sector.max(sector);
        if !self.cadet_run() {
            self.progress.normal = self.progress.normal.max(sector);
            self.progress.depth = self.progress.depth.max(sector);
        }
    }

    /// The drag hint shows now: in a first run, in play, the ship never
    /// flown, `DRAG_HINT_STEPS` after the first wave came in.
    pub fn drag_hint_shown(&self) -> bool {
        let late = |at: u64| self.steps >= at + DRAG_HINT_STEPS;
        self.phase == Phase::Playing
            && self.progress.hints()
            && !self.flown
            && self.wave_at.is_some_and(late)
    }

    /// A pilot who flew before this round's rules has not yet flown a
    /// run under them: the title says `NEW RULES`.
    pub fn new_rules(&self) -> bool {
        self.progress.runs > 0 && self.progress.rules < RULES
    }

    /// The next NORMAL run comes with help ([`Game::help_level`] above
    /// 0): its first ships launch shielded in zone 1.
    pub fn launch_shielded(&self) -> bool {
        self.help_level() > 0
    }

    /// The run under way (or just over) was helped and took the help to
    /// 0 as it ended: the rookie shields are over (the wings).
    pub fn rookie_days_over(&self) -> bool {
        self.rookie_run && self.phase == Phase::Over && self.progress.help == 0
    }

    /// The run under way (or just over) counts for the ladder: medals,
    /// wins, heats, the depth and the nearest medal. Not CADET, SEEDED
    /// or assisted (decision 6).
    fn ladder_run(&self) -> bool {
        !self.cadet_run() && self.seeded.is_none() && !self.field.assisted()
    }

    /// The saved run the title offers to resume: the zone it flies next,
    /// and whether resuming costs a ship (it was saved in flight, with
    /// a ship to spare; with one left it resumes at the gate for free).
    /// Only on the ready screen.
    pub fn resume_offer(&self) -> Option<(u32, bool)> {
        if self.phase != Phase::Ready {
            return None;
        }
        let (save, _) = self.saved_run.as_ref()?;
        Some((save.gate + 1, save.flight && save.lives > 1))
    }

    /// Fly the saved run on from its gate (or into the next zone, less
    /// a ship, if it was saved in flight); `resume` is the pause's. A
    /// SEEDED run comes back as one (it still keeps nothing); the mode,
    /// heat and assist are the save's.
    pub fn resume_run(&mut self) {
        if self.resume_offer().is_none() {
            return;
        }
        let Some((save, splits)) = self.saved_run.clone() else {
            return;
        };
        let slot = self.slot();
        self.records[slot] = (self.best, self.best_splits.clone());
        self.cadet = save.pace == Pace::Cadet;
        self.heat = save.heat;
        self.assist = save.assist;
        self.load_heat();
        if save.seeded {
            self.seed_aside(SeedCode::from_seed(save.seed));
        }
        self.daily_run = false;
        self.start(Field::resume(&save), false);
        self.splits = splits;
    }

    /// Forget the saved run (`DROP SAVED RUN?`): its key is emptied on
    /// the next save. Safe to call with none, and twice.
    pub fn drop_save(&mut self) {
        if self.saved_run.take().is_some() {
            self.saving = true;
        }
    }

    /// Pick the assist options for the next run (SETUP's rows): an
    /// assisted run has its own best and pace to beat.
    pub fn set_assist(&mut self, assist: Assist) {
        if assist == self.assist {
            return;
        }
        let slot = self.slot();
        self.records[slot] = (self.best, self.best_splits.clone());
        self.assist = assist;
        // Kept as a setting, as the scanlines are.
        self.progress.assist = assist;
        self.saving = true;
        if self.phase == Phase::Over {
            return;
        }
        self.load_heat();
        self.field = self.new_field();
    }

    /// The best of the assisted runs (0 for none): the LOG shows it once
    /// there is one.
    pub fn assist_best(&self) -> u64 {
        if self.slot() == ASSIST_SLOT {
            self.best
        } else {
            self.records[ASSIST_SLOT].0
        }
    }

    /// The pilot's help level for the next run: ships launched shielded
    /// in zone 1 (`Progress::help`; none in CADET, which shields every
    /// ship, nor under THIN HULL, which the core enforces). It moves as
    /// a run ends; the run's own is `Field::help_ships`.
    pub fn help_level(&self) -> u32 {
        if self.cadet { 0 } else { self.progress.help }
    }

    /// Keep the gate save of the gate just reached (none where the run
    /// banks itself).
    fn keep_gate_save(&mut self) {
        if let Some(save) = self.field.gate_save() {
            self.saved_run = Some((save, self.splits.clone()));
        }
    }

    /// Mark the save in flight once the ship has dived from its gate:
    /// the boon and the fracture applied.
    fn keep_flight_save(&mut self) {
        let flying = self.saved_run.as_ref().is_some_and(|(s, _)| s.flight);
        if flying || self.phase != Phase::Playing {
            return;
        }
        if let Some(save) = self.field.flight_save() {
            self.saved_run = Some((save, self.splits.clone()));
            self.saving = true;
        }
    }

    /// The gate save's text, splits added (empty for none).
    fn run_save_text(&self) -> String {
        self.saved_run
            .as_ref()
            .map_or(String::new(), |(save, splits)| {
                format!("{}splits={};", save.to_text(), splits_text(splits))
            })
    }

    /// Read a gate save written by [`Game::run_save_text`]; an unreadable
    /// one (another version) is dropped and noted.
    fn read_run_save(&mut self, text: Option<String>) {
        let text = text.unwrap_or_default();
        if text.trim().is_empty() {
            self.saved_run = None;
            return;
        }
        let splits = text
            .split(';')
            .find_map(|part| part.trim().strip_prefix("splits="))
            .map(parse_splits)
            .unwrap_or_default();
        self.saved_run = RunSave::parse(&text).map(|save| (save, splits));
        self.dropped_save = self.saved_run.is_none();
    }

    /// The next launch is the pilot's first without rookie shields
    /// (NORMAL, heat 0, no bare best yet): the title and hangar say so
    /// until that run starts.
    pub fn first_bare_launch(&self) -> bool {
        !self.cadet && self.heat == 0 && !self.launch_shielded() && self.progress.bare.is_none()
    }

    /// The run under way (or just over) counts for the bare best: no
    /// rookie shields, NORMAL, heat 0, not DAILY.
    fn bare_run(&self) -> bool {
        !self.rookie_run
            && !self.daily_run
            && self.seeded.is_none()
            && !self.cadet_run()
            && self.field.heat == 0
    }

    /// Keep the bare best live in a run that counts for it (the first
    /// such run sets it as it starts).
    fn pass_bare(&mut self) {
        if self.bare_run() {
            let bare = self.progress.bare.unwrap_or(0).max(self.field.score);
            self.progress.bare = Some(bare);
        }
    }

    /// What the game over judges the run under way (or just over)
    /// against: the mode's best as ever; for a run that counts for the
    /// bare best while that was under the NORMAL best as it started, the
    /// bare best (`Bare`), or `BareSet` if it had none. A new best of
    /// the mode is always judged as one.
    pub fn yardstick(&self) -> Yardstick {
        let best = Yardstick {
            mark: Mark::Best,
            value: self.old_best,
            beaten: self.new_best,
        };
        if !self.bare_run() || self.new_best {
            return best;
        }
        let score = self.field.score;
        match self.bare_before {
            None => Yardstick {
                mark: Mark::BareSet,
                value: score,
                beaten: true,
            },
            Some(bare) if bare < self.old_best => Yardstick {
                mark: Mark::Bare,
                value: bare,
                beaten: score > bare,
            },
            Some(_) => best,
        }
    }

    /// A first-time hint (bit `which`), in the first runs only, after the
    /// banner up now.
    fn hint(&mut self, which: u8, text: &str) {
        if self.progress.hints() {
            self.hint_once(which, text);
        }
    }

    /// A hint (bit `which`) once a run, after the banner up now.
    fn hint_once(&mut self, which: u8, text: &str) {
        if self.hints & which == 0 {
            self.hints |= which;
            self.show(text);
        }
    }

    /// The chain hints, the first time in a run the chain is on in a
    /// lull: in CADET once its gauge holds, in a rookie's NORMAL run as
    /// it drains.
    fn chain_hint(&mut self) {
        let field = &self.field;
        if field.chain.links == 0 || !field.in_lull() {
            return;
        }
        if self.cadet_run() {
            if field.gauge_holding() {
                self.hint_once(HINT_HOLD, CHAIN_WAITS_HINT);
            }
        } else if self.rookie_run {
            self.hint_once(HINT_NO_HOLD, CHAIN_NEVER_WAITS_HINT);
        }
    }

    /// Record this sector's split (the score now); the pace against the
    /// best run's, if it got this far.
    fn split(&mut self) -> Option<i64> {
        let sector = self.field.run_sector() as usize;
        let score = self.field.score;
        self.splits.resize(sector - 1, score);
        self.splits.push(score);
        let rival = *self.rival.get(sector - 1)?;
        Some(score.cast_signed().saturating_sub(rival.cast_signed()))
    }

    /// Keep the best live once the score passes it; the moment it first
    /// passes a best of the last runs, NEW BEST with a jingle. True when
    /// that moment came (time to save).
    fn pass_best(&mut self) -> bool {
        if self.seeded.is_some() {
            // A seeded run keeps no best.
            return false;
        }
        self.pass_bare();
        if self.field.score <= self.best {
            return false;
        }
        self.best = self.field.score;
        self.best_splits = self.splits.clone();
        let first = !self.new_best;
        self.new_best = true;
        if first && self.old_best > 0 {
            // After the banner up now (LEG CLEAR).
            self.show("NEW BEST".to_string());
            // A clear, a victory or the game over waiting says more.
            if self.jingles.is_empty() {
                self.jingles.push(JINGLE_BEST);
            }
            return true;
        }
        false
    }

    /// The rules round 10 gate save cleared, once one was found.
    fn old_run_cleared(&self) -> Option<(String, String)> {
        self.old_run
            .then(|| (R10_RUN_KEY.to_string(), String::new()))
    }

    /// What to keep, as storage keys and texts: the best score and the
    /// best run's splits.
    pub fn saves(&self) -> Vec<(String, String)> {
        let code = self.typed_code.map(|c| (SEED_KEY.to_string(), c.text()));
        if let Some(kept) = &self.kept {
            // A SEEDED run saves nothing of its own: the progress as it
            // launched, the music, the code.
            let mut saves = vec![
                (PROGRESS_KEY.to_string(), kept.progress.to_text()),
                (MUSIC_KEY.to_string(), self.music_level.to_string()),
                (RUN_KEY.to_string(), self.run_save_text()),
            ];
            saves.extend(code);
            saves.extend(self.old_run_cleared());
            return saves;
        }
        let mut saves = vec![
            (PROGRESS_KEY.to_string(), self.progress.to_text()),
            (MUSIC_KEY.to_string(), self.music_level.to_string()),
            (RUN_KEY.to_string(), self.run_save_text()),
        ];
        saves.extend(code);
        saves.extend(self.old_run_cleared());
        if self.progress.depth > 0 {
            saves.push((
                DEPTH_KEY.to_string(),
                progress::depth_text(self.progress.depth),
            ));
        }
        if self.daily_run {
            // A DAILY run's score is the day's best only.
            let daily = Daily {
                best: self.daily.best.max(self.best),
                ..self.daily
            };
            saves.push((DAILY_KEY.to_string(), daily.to_text()));
            return saves;
        }
        // The best held is the run's mode's (a mode picked on the game
        // over screen takes over when the next run starts).
        let slot = self.run_slot();
        saves.splice(
            0..0,
            [
                (slot_key(STORAGE_KEY, slot), self.best.to_string()),
                (slot_key(SPLITS_KEY, slot), splits_text(&self.best_splits)),
            ],
        );
        saves.push((DAILY_KEY.to_string(), self.daily.to_text()));
        saves
    }

    /// Read what [`Game::saves`] wrote, through `load` (a storage key to
    /// its text, if any).
    pub fn load(&mut self, load: impl Fn(&str) -> Option<String>) {
        let saved = load(PROGRESS_KEY).unwrap_or_default();
        self.progress = Progress::parse(&saved);
        self.scanlines = self.progress.scanlines;
        self.progress.heat = self.progress.heat.min(HEAT_LEVELS);
        // A save from before the hangar (or none): what it has earned is
        // seen, so a veteran's first visit lights nothing up.
        if self.progress.seen.is_none() {
            self.progress.seen = Some(hangar::lit_mask(&self.progress));
        }
        // What is seen has lit up (a save from before `lit`).
        if self.progress.lit.is_none() {
            self.progress.lit = self.progress.seen;
        }
        self.music_level = load(MUSIC_KEY)
            .and_then(|t| t.trim().parse().ok())
            .filter(|&level| level < MUSIC_LEVELS)
            .unwrap_or(MUSIC_LEVELS - 1);
        for (slot, record) in self.records.iter_mut().enumerate() {
            let best = load(&slot_key(STORAGE_KEY, slot))
                .and_then(|t| t.trim().parse().ok())
                .unwrap_or(0);
            let splits = load(&slot_key(SPLITS_KEY, slot))
                .map(|t| parse_splits(&t))
                .unwrap_or_default();
            *record = (best, splits);
        }
        for (key, bests) in [
            (R8_BEST_KEY, &mut self.r8_bests),
            (R9_BEST_KEY, &mut self.r9_bests),
            (R10_BEST_KEY, &mut self.r10_bests),
        ] {
            for (slot, best) in bests.iter_mut().enumerate() {
                *best = load(&slot_key(key, slot))
                    .and_then(|t| t.trim().parse().ok())
                    .unwrap_or(0);
            }
        }
        // The records' depth key may be ahead of the progress (a save
        // written before the progress caught up).
        let depth = load(DEPTH_KEY).and_then(|t| progress::parse_depth(&t));
        self.progress.depth = self.progress.depth.max(depth.unwrap_or(0));
        self.typed_code = load(SEED_KEY).and_then(|t| SeedCode::parse(&t).ok());
        // A round 10 save (another version) is read only to be dropped
        // with the notice, when no round 11 one is there.
        let old = load(R10_RUN_KEY).filter(|t| !t.trim().is_empty());
        let run = load(RUN_KEY).filter(|t| !t.trim().is_empty());
        self.old_run = old.is_some();
        self.read_run_save(run.or(old));
        (self.best, self.best_splits) = self.records[0].clone();
        self.progress.settle_bare(&saved, self.best);
        (self.cadet, self.heat) = (false, 0);
        self.assist = Assist::OFF;
        self.set_assist(self.progress.assist);
        self.pick_mode(self.progress.cadet, self.progress.pick);
        let today = self.today();
        self.daily = load(DAILY_KEY).map_or(Daily::default().on(today), |text| {
            Daily::parse(&text, today)
        });
        self.enter_hangar();
    }

    /// Steps left before a salvage (once its pods rest) or a dock
    /// closes, if one is open.
    pub fn countdown(&self) -> Option<u32> {
        match self.field.leg {
            Leg::Dock(left) => Some(left),
            _ => self.field.salvage_left(),
        }
    }

    /// Steps since the last tally came, while it shows: until its count
    /// is done and held (the full count shows from `TALLY_STEPS`, for at
    /// least `TALLY_HOLD`) and the salvage's pods have come to rest, at
    /// most `TALLY_SHOW`. Not once the route,
    /// the gate or the next sector is up: a zone boss's escape goes
    /// straight to the gate, whose panel shows the share itself.
    pub fn tally_age(&self) -> Option<u64> {
        let (_, step, _) = self.tally?;
        let age = self.steps - step;
        let shown = !matches!(
            self.field.leg,
            Leg::Route(_) | Leg::Waves | Leg::Dock(_) | Leg::Gate
        );
        let falling = self.field.leg == Leg::Salvage && self.field.salvage_left().is_none();
        let wanted = age <= TALLY_STEPS + TALLY_HOLD || falling;
        (shown && wanted && age < TALLY_SHOW).then_some(age)
    }

    /// Freeze and shake for the big events among this step's sounds.
    fn juice(&mut self, sounds: &[Sound]) {
        for &sound in sounds {
            let (stop, shake) = match sound {
                Sound::PlayerHit => {
                    // The next ship's blink is no shield's: no SHIELD GONE.
                    self.shatter = None;
                    (HITSTOP_SHIP, SHAKE_SHIP)
                }
                Sound::BossDown => (HITSTOP_BOSS, SHAKE_BOSS),
                Sound::EliteDown => (HITSTOP_ELITE, SHAKE_ELITE),
                Sound::Bomb => {
                    self.bomb_flash.bomb(self.steps);
                    (0, SHAKE_BOMB)
                }
                Sound::DangerUp => {
                    self.danger_flash = DANGER_FLASH;
                    continue;
                }
                Sound::ShieldHit => {
                    let (x, y) = self.field.ship.pos();
                    let step = self.steps;
                    self.shatter = Some(Shatter { x, y, step });
                    (HITSTOP_SHIELD, SHAKE_SHIELD)
                }
                Sound::ChainUp(mul) | Sound::ChainDrop(mul) => {
                    let up = matches!(sound, Sound::ChainUp(_));
                    let step = self.steps;
                    self.callout = Some(Callout { mul, up, step });
                    continue;
                }
                _ => continue,
            };
            self.stop = self.stop.max(stop).min(HITSTOP_MAX);
            if shake.0 >= self.shake.reach() {
                self.shake = Shake {
                    px: shake.0,
                    steps: shake.1,
                    left: shake.1,
                };
            }
        }
    }

    /// What the gun did this step: a swap calls out (and, the first in a
    /// run, says its family's flavour); a pod that changed nothing of
    /// `gear` before the step (level, shield, bombs) and kept the family
    /// paid points; plated hits throw sparks, and the first off any gun
    /// but the RAY says the RAY is the answer, once a run.
    fn gun_news(&mut self, gear: (u32, bool, u32), sounds: &[Sound]) {
        let ship = self.field.ship;
        let family = ship.family;
        let swapped = family != self.held;
        if swapped {
            self.held = family;
            self.swap = Some((family, self.steps));
            self.hint_once(HINT_SWAP, flavour(family));
        }
        let now = (ship.level, ship.shield, self.field.bombs);
        if sounds.contains(&Sound::PowerUp) && !swapped && now == gear {
            self.bonus = Some((ship.x, ship.y, self.steps));
        }
        let step = self.steps;
        self.sparks.retain(|s| step - s.step < SPARK_STEPS);
        let hits = self.field.plate_sparks();
        self.sparks
            .extend(hits.iter().map(|&(x, y)| Spark { x, y, step }));
        if family != Family::Ray && !hits.is_empty() {
            self.hint_once(HINT_PLATE, RAY_HINT);
        }
    }

    /// The map or the gate covers the field.
    fn picking(&self) -> bool {
        self.phase == Phase::Playing && matches!(self.field.leg, Leg::Route(_) | Leg::Gate)
    }

    /// The banners held under the map or the gate, asked now that a leg
    /// is under way (its title first: it was asked as the leg started).
    fn release_held(&mut self) {
        let jumping = matches!(self.field.leg, Leg::Clear(_));
        if self.picking() || jumping || self.held_banners.is_empty() {
            return;
        }
        for text in std::mem::take(&mut self.held_banners) {
            self.show(text);
        }
    }

    /// Picking the next sector on the route.
    fn on_route(&self) -> bool {
        self.phase == Phase::Playing && matches!(self.field.leg, Leg::Route(_))
    }

    /// Take the map's choice `index` (left to right), once the map
    /// takes picks.
    fn pick(&mut self, index: usize) {
        self.route_cursor = index;
        if self.field.choose(index) {
            self.route_cursor = 0;
        }
    }

    /// The map's cursor a choice left (-1) or right (1), held at the
    /// ends.
    fn step_cursor(&mut self, by: i32) {
        let last = self.field.choices().len().saturating_sub(1) as i32;
        self.route_cursor = (self.route_cursor as i32 + by).clamp(0, last) as usize;
    }

    /// The map's choice whose plate is at `pos`, if the map is up.
    fn card_at(&self, pos: (i32, i32), layout: &Layout) -> Option<usize> {
        if !self.on_route() {
            return None;
        }
        let next = self.field.zone_leg() + 1;
        self.field.choices().iter().position(|&(lane, _)| {
            full_hit(lanes::on_canvas(lanes::plate(next, lane), layout), pos)
        })
    }

    /// A fight is on: waves, a warning or a boss.
    fn fighting(&self) -> bool {
        matches!(self.field.leg, Leg::Waves | Leg::Warning(_) | Leg::Boss)
    }

    /// `item` taken: its icon pulses in the item row and its plate is
    /// asked (in a fight, its name alone; what it does is owed to the
    /// calm). A service is used up as taken: its plate keeps both lines.
    fn item_news(&mut self, item: Item) {
        self.item_taken = Some((item, self.steps));
        if self.fighting() && !item.is_service() {
            self.owed_lines.push(item);
        }
        self.show(item.info().name.to_string());
    }

    /// At the calm after a fight, the items taken in it and still held
    /// come back on the banner with what they do.
    fn tell_owed_lines(&mut self) {
        if self.fighting() {
            return;
        }
        for item in std::mem::take(&mut self.owed_lines) {
            let held = self.field.items.contains(&item) || self.field.active == Some(item);
            if held {
                self.show(item.info().name.to_string());
            }
        }
    }

    /// A wipe's charge pulses the ACTIVE plate's rim now.
    pub fn wipe_pulse(&self) -> bool {
        self.wipe_age(WIPE_PULSE_STEPS)
            .zip(self.wipe)
            .is_some_and(|(age, wipe)| {
                matches!(wipe.award, Award::Charge(_)) && (age / ITEM_PULSE_BEAT).is_multiple_of(2)
            })
    }

    /// The last wipe's age in steps, while under `steps`.
    pub fn wipe_age(&self, steps: u64) -> Option<u64> {
        let age = self.steps.saturating_sub(self.wipe?.step);
        (age < steps).then_some(age)
    }

    /// Whether `item`'s icon shows its pulse's rim now.
    pub fn item_pulse(&self, item: Item) -> bool {
        self.item_taken.is_some_and(|(taken, at)| {
            let age = self.steps.saturating_sub(at);
            taken == item && age < ITEM_PULSE_STEPS && (age / ITEM_PULSE_BEAT).is_multiple_of(2)
        })
    }

    /// Ask for `text` on the banner, with its rank and expiry from
    /// [`Game::plan`]: it shows now if it may, else it waits
    /// ([`Banners`]).
    fn show(&mut self, text: impl Into<String>) {
        let text = text.into();
        if self.picking() {
            // Under the map or the gate no banner reads: it waits until
            // the next leg's title is up (`release_held`).
            self.held_banners.push(text);
            return;
        }
        let message = self.message(text);
        let now = banner_now(&self.field, self.steps, self.banner_sees());
        self.banners.ask(message, &now);
    }

    /// `text` as a banner message asked now.
    pub fn message(&self, text: String) -> Message {
        debug_assert!(self.plan(&text).is_some(), "{text} has no rank");
        let (rank, expiry, lines) = self.plan(&text).unwrap_or((Rank::News, Expiry::Never, 1));
        let message = Message::new(text, rank, expiry, self.steps);
        if lines == 2 {
            message.two_lines()
        } else {
            message
        }
    }

    /// The banner's text while one shows.
    #[cfg(test)]
    pub fn banner(&self) -> Option<&str> {
        self.banners
            .shown(self.steps)
            .map(|live| live.message.text.as_str())
    }

    /// The texts waiting for the banner, the next first among equal
    /// ranks.
    #[cfg(test)]
    pub fn waiting(&self) -> Vec<&str> {
        self.banners.waiting()
    }

    /// What the banners see beyond the field: an enemy over the live
    /// banner's words, the tally box up under it.
    fn banner_sees(&self) -> (bool, bool) {
        (self.words_crossed(), self.tally_age().is_some())
    }

    /// An enemy covers the live banner's words in a fight (section 5.1:
    /// the read is counted on words the player can see).
    fn words_crossed(&self) -> bool {
        let fight = matches!(self.field.leg, Leg::Waves | Leg::Warning(_) | Leg::Boss);
        let Some(live) = self.banners.shown(self.steps).filter(|_| fight) else {
            return false;
        };
        let words = self.banner_words(&live.message.text, live.more.as_deref());
        self.field.enemies.iter().any(|enemy| {
            let r = enemy.rect();
            words.iter().any(|w| {
                w.w > 0
                    && r.x < (w.x + w.w) as f32
                    && r.x + r.w > w.x as f32
                    && r.y < (w.y + w.h) as f32
                    && r.y + r.h > w.y as f32
            })
        })
    }

    /// How `text` is shown (`plans/claude/ui/skyfire-banners.md`, 3.1):
    /// its rank, when it stops being true, its lines; `None` for a text
    /// the table does not know.
    pub fn plan(&self, text: &str) -> Option<(Rank, Expiry, u8)> {
        let field = &self.field;
        let sector = Expiry::RunSector(field.run_sector());
        let lap = Expiry::Lap(field.zone());
        let families = [Family::Fan, Family::Ray, Family::Hound];
        let item = Item::ALL
            .into_iter()
            .chain(Item::SERVICES)
            .find(|i| i.info().name == text);
        let family = families.into_iter().find(|&f| flavour(f) == text);
        Some(match text {
            "WARNING" => (
                Rank::Alert,
                Expiry::WarningLeg,
                1 + u8::from(self.warning_twist.is_some()),
            ),
            SHIP_DOWN => (Rank::Alert, Expiry::Steps(SHIP_DOWN_FRESH), 1),
            "LEG CLEAR" => (Rank::Place, sector, 1),
            // Two lines' read time (1.5 s): a boss that got away is news.
            "ESCAPED" => (Rank::Place, sector, 2),
            // A prompt kind the banner tests keep using (no longer asked:
            // the map has its own help).
            "PICK NEXT SECTOR" => (Rank::Prompt, Expiry::Route, 1),
            _ if sector_title(text) => (Rank::Place, sector, 2),
            "FLY INTO A POD" => (Rank::Prompt, Expiry::DockOrSalvage, 1),
            "PODS COST SCRAP" => (Rank::Prompt, Expiry::Dock, 1),
            CHAIN_WAITS_HINT | CHAIN_NEVER_WAITS_HINT => {
                (Rank::Prompt, Expiry::Steps(CHAIN_HINT_FRESH), 1)
            }
            RAY_HINT => (Rank::Prompt, Expiry::NotFamily(Family::Ray), 1),
            _ if family.is_some() => (
                Rank::Prompt,
                family.map_or(Expiry::Never, Expiry::Family),
                1,
            ),
            "EXTRA SHIP" => (Rank::News, Expiry::Never, 1),
            SHIELD_NEWS => (Rank::News, lap, 1),
            _ if item.is_some() => {
                let held = item.filter(|i| !i.is_service());
                // In a fight a kept item's plate names it alone, read
                // in a second (round thirteen, D2 B).
                let lines = if held.is_some() && self.fighting() {
                    1
                } else {
                    2
                };
                (Rank::News, held.map_or(Expiry::Never, Expiry::Held), lines)
            }
            _ if draw::synergy::from_banner(text).is_some() => (
                Rank::News,
                Expiry::Never,
                if self.fighting() { 1 } else { 2 },
            ),
            // The surge's warning and its first seconds (round 17, 2.4).
            banners::SURGE_WORD => (
                Rank::Alert,
                Expiry::Steps(u64::from(skyfire_core::SURGE_WARN) + 30),
                1,
            ),
            "NEW BEST" => (Rank::Record, Expiry::Never, 1),
            _ if MEDALS
                .iter()
                .any(|m| text.strip_prefix("MEDAL: ") == Some(m.name)) =>
            {
                (Rank::Record, Expiry::Never, 1)
            }
            _ if heat_news(text) => (Rank::Record, Expiry::Never, 1),
            _ => return None,
        })
    }

    /// M or the sound button: sound off, or back on with a chime.
    fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        if self.sound_on {
            self.sounds.push("start");
        }
    }

    /// SETUP's SCANLINES row: scanlines on or off, kept in the progress
    /// at once.
    pub(crate) fn toggle_scanlines(&mut self) {
        self.scanlines = !self.scanlines;
        self.progress.scanlines = self.scanlines;
        if let Some(kept) = self.kept.as_mut() {
            // A code run saves its launch progress: the setting rides on it.
            kept.progress.scanlines = self.scanlines;
        }
        self.sounds.push("pick");
        self.saving = true;
    }

    /// N or the MUSIC chip: the music a step quieter, OFF back to full;
    /// kept at once.
    fn step_music(&mut self) {
        self.music_level = match self.music_level {
            0 => MUSIC_LEVELS - 1,
            level => level - 1,
        };
        self.music_changed = Some(self.steps);
        self.saving = true;
    }

    /// The music's level on the foot status line: `MUSIC 2` for a while
    /// after a change, `MUSIC OFF` while off.
    pub fn music_note(&self) -> Option<String> {
        let fresh = self
            .music_changed
            .is_some_and(|step| self.steps < step + MUSIC_NOTE_STEPS);
        match self.music_level {
            0 => Some("MUSIC OFF".to_string()),
            level if fresh => Some(format!("MUSIC {level}")),
            _ => None,
        }
    }

    /// The MUSIC chip in the pause box on the field `area`.
    pub fn music_chip(area: Rect) -> Rect {
        let pause = Self::pause_rect(area);
        let (w, h) = MUSIC_CHIP;
        let y = pause.y + draw::PAUSE_LINES;
        Rect::new(pause.x + (pause.w - w) / 2, y, w, h)
    }

    /// END RUN is armed: a second tap (or Q) within `END_RUN_STEPS`
    /// ends the run.
    pub fn end_armed(&self) -> bool {
        self.end_armed
            .is_some_and(|at| self.steps < at + END_RUN_STEPS)
    }

    /// The END RUN chip in the pause box on the field `area`, at its foot.
    pub fn end_chip(area: Rect) -> Rect {
        let pause = Self::pause_rect(area);
        let (w, h) = END_CHIP;
        Rect::new(pause.x + (pause.w - w) / 2, pause.y + pause.h - h - 8, w, h)
    }

    pub fn handle(&mut self, event: Event, layout: &Layout) -> Outcome {
        let Event::Press { id, pos } = event else {
            return self.handle_now(event, layout);
        };
        if id == PointerId::MouseRight {
            return self.handle_now(event, layout);
        }
        if self.echoes(pos) {
            return self.echo_press(id, pos);
        }
        let before = self.screen();
        let outcome = self.handle_now(event, layout);
        if self.screen() != before {
            self.echo = Some((pos, self.steps));
        }
        outcome
    }

    /// What a tap can change that a second tap must not act on: the
    /// phase, a panel open, the seed entry open, END RUN armed, the map
    /// or the gate's step.
    fn screen(&self) -> (Phase, bool, bool, bool, u8) {
        (
            self.phase,
            self.hub.open.is_some(),
            self.hub.entry.is_some(),
            self.end_armed(),
            self.stop_screen(),
        )
    }

    /// Which pick screen is up: none, the map, the gate's boons, or
    /// BANK and DIVE. A tap that moves between them leaves an echo.
    fn stop_screen(&self) -> u8 {
        if self.on_route() {
            1
        } else if let Some(gate) = self.at_gate() {
            if gate.open() { 3 } else { 2 }
        } else {
            0
        }
    }

    /// A press at `pos` is the echo of the last tap that changed the
    /// screen.
    fn echoes(&self, (x, y): (i32, i32)) -> bool {
        self.echo.is_some_and(|((ex, ey), at)| {
            self.steps < at + ECHO_STEPS
                && (x - ex).abs() <= ECHO_REACH
                && (y - ey).abs() <= ECHO_REACH
        })
    }

    /// An echo presses nothing: no plate, bay, rail or button, no skip
    /// of a light-up, no sound. In play it still flies the ship.
    fn echo_press(&mut self, id: PointerId, pos: (i32, i32)) -> Outcome {
        if self.phase == Phase::Playing {
            self.drags.retain(|d| d.id != id);
            self.drags.push(Drag {
                id,
                start: pos,
                pos,
                ship: self.field.ship.pos(),
            });
        }
        self.outcome()
    }

    /// Input as it acts, echoes aside.
    fn handle_now(&mut self, event: Event, layout: &Layout) -> Outcome {
        // END RUN waits for its second tap or Q; any other press or key
        // disarms it.
        let armed = self.end_armed();
        if matches!(event, Event::Key(_) | Event::Press { .. }) {
            self.end_armed = None;
        }
        let screen = match self.phase {
            Phase::Ready => self.hangar_event(event, layout),
            Phase::Over => self.over_event(event, layout),
            _ => None,
        };
        if let Some(outcome) = screen {
            return outcome;
        }
        match event {
            Event::Key(Key::End) => return self.end_tap(armed),
            Event::Key(Key::Escape) if !self.web => return self.quit(),
            Event::Key(Key::Escape) => self.pause(),
            Event::Key(Key::Pause) => self.toggle_pause(),
            Event::Key(Key::Sound) => self.toggle_sound(),
            Event::Key(Key::Music) => self.step_music(),
            Event::Key(Key::Full) => self.full_asked = self.fullscreen,
            Event::Key(Key::Start | Key::Fire) if self.phase != Phase::Playing => self.go(),
            Event::Key(Key::Start | Key::Fire) if self.on_route() => self.pick(self.route_cursor),
            Event::Key(Key::Left) if self.on_route() => self.step_cursor(-1),
            Event::Key(Key::Right) if self.on_route() => self.step_cursor(1),
            Event::Key(key) if self.at_gate().is_some() && self.gate_key(key) => {}
            Event::Key(Key::Left) if self.heat_offered() => self.next_heat(-1),
            Event::Key(Key::Right) if self.heat_offered() => self.next_heat(1),
            Event::Key(Key::Bomb) => self.bomb_queued = self.phase == Phase::Playing,
            Event::Key(Key::Active) => self.active_queued = self.phase == Phase::Playing,
            Event::Key(_) => {}
            Event::Press { id, pos } => {
                if id == PointerId::MouseRight {
                    return Outcome::Continue;
                }
                self.drags.retain(|d| d.id != id);
                if self.full_shown() && full_hit(self.full_rect(layout), pos) {
                    self.full_asked = true;
                    return self.outcome();
                }
                let paused = self.phase == Phase::Paused;
                if paused && full_hit(Self::music_chip(layout.field_rect()), pos) {
                    self.step_music();
                    return self.outcome();
                }
                if paused && full_hit(Self::end_chip(layout.field_rect()), pos) {
                    return self.end_tap(armed);
                }
                if self.heat_offered() && full_hit(self.heat_target_at(layout), pos) {
                    // The left half steps back, the right half on.
                    let (middle, _) = center(self.heat_chip_at(layout));
                    let left = pos.0 < middle;
                    self.next_heat(if left { -1 } else { 1 });
                    self.chip_tap = Some((left, self.steps));
                    return self.outcome();
                }
                match button_at(&layout.buttons, pos) {
                    Some("pause") => self.toggle_pause(),
                    Some(SOUND) => self.toggle_sound(),
                    Some("bomb") if self.phase == Phase::Playing => self.bomb_queued = true,
                    Some("active") if self.phase == Phase::Playing => self.active_queued = true,
                    // A near miss on the mode chip: no start, a nudge.
                    _ if self.heat_offered() && full_hit(self.heat_moat_at(layout), pos) => {
                        self.nudge = Some(self.steps);
                        self.sounds.push("nudge");
                    }
                    _ if self.phase != Phase::Playing => self.go(),
                    _ if self.gate_tap(pos, layout) => {}
                    _ => match self.card_at(pos, layout) {
                        Some(card) => self.pick(card),
                        None => self.drags.push(Drag {
                            id,
                            start: pos,
                            pos,
                            ship: self.field.ship.pos(),
                        }),
                    },
                }
            }
            Event::Move { id, pos } => {
                if let Some(drag) = self.drags.iter_mut().find(|d| d.id == id) {
                    drag.pos = pos;
                    // Past an edge the ship waits there; keep the finger's
                    // offset from that edge so turning back works at once.
                    let (x, y) = drag.target();
                    drag.ship.0 += x.clamp(SHIP_LEFT, SHIP_RIGHT) - x;
                    drag.ship.1 += y.clamp(PLAYER_TOP, SHIP_BOTTOM) - y;
                }
            }
            Event::Release { id } => self.drags.retain(|d| d.id != id),
        }
        self.outcome()
    }

    /// Start, go on or play again, whichever fits the screen.
    fn go(&mut self) {
        match self.phase {
            Phase::Ready => self.begin(),
            Phase::Paused => self.resume(),
            Phase::Playing => {}
            Phase::Over if self.restart_open() => {
                self.seed = run_seed(self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15));
                if let Some(code) = self.seeded {
                    // FLY AGAIN after a SEEDED run flies the same code.
                    self.put_run_away();
                    self.launch_seeded(code);
                    return;
                }
                if self.daily_run {
                    // FLY AGAIN after a DAILY run flies the same day.
                    self.put_run_away();
                    self.fly_daily();
                    return;
                }
                self.put_run_away();
                self.begin();
            }
            Phase::Over => {}
        }
    }

    /// The run over is put away: its mode keeps its best (DAILY its
    /// day's), the picked mode's comes in, and its screen's leftovers go.
    fn put_run_away(&mut self) {
        self.new_best = false;
        if let Some(kept) = self.kept.take() {
            // A SEEDED run leaves no trace: what it put aside comes back.
            let kept = *kept;
            self.progress = kept.progress;
            self.records = kept.records;
            self.daily = kept.daily;
            (self.best, self.best_splits, self.old_best, self.rival) = kept.best;
            self.seeded = None;
            self.daily_run = false;
            self.clear_run_screen();
            return;
        }
        if self.daily_run {
            self.daily.best = self.daily.best.max(self.best);
            self.daily_run = false;
        } else {
            // The run's heat keeps its best; the picked heat's comes in.
            let slot = self.run_slot();
            self.records[slot] = (self.best, self.best_splits.clone());
        }
        self.load_heat();
        self.clear_run_screen();
    }

    /// A run's screen leftovers go.
    fn clear_run_screen(&mut self) {
        self.splits.clear();
        self.wreck = None;
        self.route_cursor = 0;
        self.held_banners.clear();
        self.gate_cursor = 0;
        self.boon_at = None;
        self.stop = 0;
        self.shake = Shake::default();
        self.danger_flash = 0;
        self.callout = None;
        self.shatter = None;
        self.wipe = None;
        self.synergy = None;
        self.boss_ends.clear();
        self.swap = None;
        self.bonus = None;
        self.quick_echoes.clear();
        self.sparks.clear();
        self.tally = None;
        self.tally_medals.clear();
        self.banners.clear();
    }

    /// The run's seed code: shown on pause, game over and the DAILY card.
    // The screens that show it are the ui-expert's (round fourteen's UI
    // branch); until they land only the tests read it.
    pub fn run_code(&self) -> SeedCode {
        self.field.code()
    }

    /// Whether the run flying (or over) is a SEEDED one.
    // Read by the ui-expert's SEEDED labels (round fourteen's UI branch).
    pub fn seeded_run(&self) -> bool {
        self.kept.is_some()
    }

    /// The rules round 8 best of the mode picked (CADET's, or the heat's),
    /// if one was set (the LOG showed it as `R8` before round sixteen).
    // The LOG reads `r9_best` from round sixteen; tests still check the
    // `.r8` keys load.
    #[cfg(test)]
    pub fn r8_best(&self) -> Option<u64> {
        Some(self.r8_bests[self.slot()]).filter(|&best| best > 0)
    }

    /// The rules round 10 best of the mode picked (CADET's, the heat's
    /// or the assisted runs'), if one was set: the LOG shows it as `R10`
    /// (round seventeen).
    pub fn r10_best(&self) -> Option<u64> {
        Some(self.r10_bests[self.slot()]).filter(|&best| best > 0)
    }

    /// The rules round 9 best of the mode picked (CADET's, or the heat's),
    /// if one was set: the LOG showed it as `R9` (round sixteen).
    // The LOG reads `r10_best` from round seventeen; tests still check
    // the `.r9` keys load.
    #[cfg(test)]
    pub fn r9_best(&self) -> Option<u64> {
        Some(self.r9_bests[self.slot()]).filter(|&best| best > 0)
    }

    /// SEEDED launch (decision 3): fly `code`'s run at the mode picked,
    /// with every dock open; it saves nothing (no best, medals, bare
    /// best, ladder or progress), so all it changes comes back as it is
    /// put away. The code is kept as the last typed ([`SEED_KEY`]).
    pub fn launch_seeded(&mut self, code: SeedCode) {
        self.seed_aside(code);
        self.begin();
    }

    /// Put aside what a SEEDED run of `code` must not change, and set it
    /// up to fly (nothing to beat).
    fn seed_aside(&mut self, code: SeedCode) {
        if self.phase == Phase::Over {
            self.put_run_away();
        }
        self.typed_code = Some(code);
        self.kept = Some(Box::new(Kept {
            progress: self.progress,
            records: self.records.clone(),
            daily: self.daily,
            best: (
                self.best,
                self.best_splits.clone(),
                self.old_best,
                self.rival.clone(),
            ),
        }));
        self.seeded = Some(code);
        self.daily_run = false;
        // Nothing to beat: the run's score is its own.
        self.best = 0;
        self.old_best = 0;
        self.best_splits.clear();
        self.rival.clear();
    }

    /// A run starts: counted (and saved), with the docks and heat the
    /// progress opens. A DAILY or SEEDED launch drops a saved run; any
    /// other start with one saved resumes it, so nothing starts twice:
    /// the hangar's NEW RUN asks `DROP SAVED RUN?` and drops it
    /// ([`Game::drop_save`]) before it gets here.
    fn begin(&mut self) {
        if self.daily_run || self.seeded.is_some() {
            self.drop_save();
        } else if self.resume_offer().is_some() {
            return self.resume_run();
        }
        // Saturating: a save edited by hand may hold any number.
        self.progress.runs = self.progress.runs.saturating_add(1);
        let field = self.new_field();
        self.start(field, true);
    }

    /// Fly `field`: a new run's (`fresh`, given its help), or a resumed
    /// one's.
    fn start(&mut self, field: Field, fresh: bool) {
        self.progress.rules = RULES;
        // The heats open are no longer news once a run flies.
        let heats: Vec<Part> = (1..=self.progress.heat).map(Part::Heat).collect();
        hangar::see(&mut self.progress, &heats);
        self.hub.open = None;
        self.hub.locked = false;
        self.progress.pick = self.heat;
        self.progress.cadet = self.cadet;
        self.field = field;
        self.held = self.field.ship.family;
        if fresh {
            self.field.set_help(self.help_level());
        }
        self.rookie_run = self.field.helped();
        self.splits.clear();
        self.bare_before = self.progress.bare;
        self.pass_bare();
        self.run_medals = 0;
        self.item_taken = None;
        self.owed_lines.clear();
        self.facts = RunFacts::default();
        self.heat_before = self.progress.heat;
        self.hints = 0;
        self.boss_twist = None;
        self.warning_twist = None;
        self.shield_news = false;
        self.flown = false;
        self.wave_at = None;
        // The last run's loop and hold go with it.
        self.tempo = None;
        self.stage_asked = None;
        self.saving = true;
        self.phase = Phase::Playing;
        self.launched = Some(self.steps);
        self.show(self.sector_name());
        self.sounds.push("start");
    }

    /// P or the pause button: pause, go on, or start from the ready screen.
    fn toggle_pause(&mut self) {
        match self.phase {
            Phase::Playing => self.pause(),
            Phase::Paused | Phase::Ready => self.go(),
            Phase::Over => {}
        }
    }

    /// Pause a game in play, with a blip down; anything else stays.
    fn pause(&mut self) {
        if self.phase == Phase::Playing {
            self.phase = Phase::Paused;
            self.drags.clear();
            self.bomb_queued = false;
            self.active_queued = false;
            self.sounds.push("pause");
        }
    }

    /// Go on from a pause, with a blip up.
    fn resume(&mut self) {
        if self.phase == Phase::Paused {
            self.phase = Phase::Playing;
            self.sounds.push("resume");
        }
    }

    /// Q or the END RUN chip in the pause: arm it, or end the run if it
    /// was `armed`. Anywhere else it does nothing.
    fn end_tap(&mut self, armed: bool) -> Outcome {
        match (self.phase, armed) {
            (Phase::Paused, true) => self.end_run(),
            (Phase::Paused, false) => {
                self.end_armed = Some(self.steps);
                self.outcome()
            }
            _ => self.outcome(),
        }
    }

    /// END RUN: a game over like a lost last ship (the score, the best
    /// and splits kept if beaten, the over jingle), but no first-sector
    /// loss towards the TRY CADET tip, nor a break in their streak.
    fn end_run(&mut self) -> Outcome {
        let short_runs = self.short_runs;
        let outcome = self.finish();
        self.short_runs = short_runs;
        outcome
    }

    /// Esc on the desktop: keep a new best from the game in progress
    /// (`main` saves it when [`Game::new_best`] is set), then quit.
    fn quit(&mut self) -> Outcome {
        self.pass_best();
        Outcome::Quit
    }

    /// The run is over: its last ship is down.
    fn finish(&mut self) -> Outcome {
        self.phase = Phase::Over;
        self.over_step = self.steps;
        self.banners.live = None;
        self.drags.clear();
        // A kill in the crash may still finish a medal.
        self.award(FieldEvent::GameOver);
        self.keep_nearest();
        self.pass_best();
        // The game over jingle, whatever came before it this step; a
        // CADET clear has had its victory jingle.
        self.jingles
            .retain(|&j| j != JINGLE_BEST && j != JINGLE_CLEAR);
        if !self.field.cadet_clear() {
            self.jingles.push(JINGLE_OVER);
        }
        self.reach();
        // The run is over: its save goes, and the help grows or tapers
        // (CADET, SEEDED and assisted runs leave it alone).
        self.saved_run = None;
        let normal = self.ladder_run() && !self.daily_run;
        self.progress.help = next_help(
            self.progress.help,
            self.field.run_sector(),
            normal && !self.cadet_run(),
        );
        if self.rookie_days_over() {
            // The wings: the medal chime, no new sound (round thirteen,
            // decision 2 C).
            self.sounds.push("medal");
        }
        // Lost in the first sector at the normal pace, again: CADET is
        // suggested.
        if !self.cadet_run() && self.field.run_sector() <= 1 {
            self.short_runs = self.short_runs.saturating_add(1);
        } else {
            self.short_runs = 0;
        }
        if self.new_best && !self.daily_run {
            // The run's splits, to the end, are the pace to beat.
            self.best_splits = self.splits.clone();
        }
        if self.daily_run {
            self.daily.best = self.daily.best.max(self.best);
        }
        if self.cadet_graduated() {
            // CADET is cleared losing at most two ships: the chip offers
            // NORMAL next (after more losses it stays on CADET).
            self.pick_mode(false, 0);
        }
        Outcome::Save
    }

    /// Keep the medal this run came nearest to (as the game over screen
    /// names it) and the pilot's number for it: the hangar's pinned goal.
    /// A CADET run earns no medals and keeps the last NORMAL run's.
    fn keep_nearest(&mut self) {
        if self.cadet_run() || self.seeded.is_some() {
            return;
        }
        let nearest = medals::nearest(&self.facts, self.progress.medals);
        let index = nearest.and_then(|(medal, _)| MEDALS.iter().position(|m| m.name == medal.name));
        self.progress.near = index.map_or(0, |i| i as u32 + 1);
        self.progress.mark = nearest
            .and_then(|(_, number)| number)
            .map_or(0, |(you, _)| you);
    }

    /// The run cleared CADET losing at most `CADET_GRADUATE_LOSSES`
    /// ships: ready for NORMAL.
    pub fn cadet_graduated(&self) -> bool {
        self.field.cadet_clear() && self.field.ships_lost() <= CADET_GRADUATE_LOSSES
    }
}

#[cfg(test)]
mod tests;
