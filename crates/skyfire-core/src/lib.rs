//! Skyfire rules with no engine code: a small fighter flies up over space
//! stations that scroll down beneath it (an outpost, a refinery, a
//! fortress; see [`station`]), shooting
//! the enemy waves each stage's script sends in (generated from the seed;
//! see [`stages`]), picking up the items marked enemies drop, and meeting
//! a boss at the end of every stage.
//! The ship's gun is one of three families ([`Family`]: the FAN, the
//! RAY, the HOUND) at level 0 or 1 ([`MAX_LEVEL`]); a gun pod carries a
//! fixed letter, and one of another family swaps the gun; a lost ship
//! drops a level at full pace (CADET's keep it). A HOUND dart seeks
//! small fliers first, and only for [`HOUND_SEEK_STEPS`] when fired from
//! the [`QUICK_LINE`] or above, [`HOUND_SEEK_LOW`] from below. From sector
//! [`PLATE_FROM`] at full pace, heavies are plated: each hit does
//! [`PLATE`] tenths less, except a RAY bolt's.
//! Some waves are led by an elite ([`Elite`]: armoured, shielded or an
//! extra gun) that always drops a pickup or scrap. Bosses come in kinds
//! ([`BossKind`]: a core, a carrier, a lancer), each with two attacks
//! (three in its second form, from zone 3);
//! the first is always the core, then [`boss_kind`] picks by the seed.
//! A fallen zone boss leaves [`ZONE_BOSS_PODS`] item pods: the fighter
//! takes one, and that item ([`items`]) changes its gun for the rest of
//! the run, or becomes its one active, which kills charge and a full
//! charge fires. A zone boss's armour caps its damage for a least fight
//! time that falls with the build ([`armour_steps_for`]), down to
//! [`ARMOR_FLOOR_STEPS`]; a fall under it pays a time bonus, a fall
//! with no hit and no bomb pays [`NO_HIT_POINTS`], and an escape pays
//! the share the pilot destroyed ([`escape_share`]). Shot-down
//! enemies sometimes drop scrap, a count apart from the score; a cargo
//! freighter that crosses some stages drops scrap and an item pod.
//! A run is endless, zone after zone ([`zone`]) of [`ZONE_LEGS`] legs:
//! leg A is a fight, legs B and C are picked on the zone's lane map
//! ([`route`]: a fight, a harder one, a nest of elites, or a dock with
//! no enemies: treasure, a shop, a derelict, repairs), and leg D is a
//! short fight and the zone boss. After it the ship reaches a gate: a
//! boon, then BANK (the run ends as a clear with a bonus) or DIVE (the
//! next zone, every point worth a quarter more). From gate 3 a DIVE
//! takes a fracture ([`fracture`]): a run-wide rule that makes the run
//! harder and multiplies every point by 1.5 more. From zone 4 every
//! fight leg brings a SURGE ([`surge`]).
//! Kills build a chain ([`Chain`]) whose gauge drains while the sector
//! fights (twice as fast with the ship low; in CADET's lulls, with the
//! ship high, five times slower); an empty gauge, a shield
//! hit or a bomb drops it a tier, a lost ship breaks it; its tiers pay
//! x2, x3 and x5; quick kills score triple, whatever the gun. A danger level (0 to
//! [`DANGER_MAX`]) drives every live curve: each leg's base from its
//! zone and leg ([`zone_danger`]), and node, plus a ramp with combat
//! time and the ship's gear past its free power ([`Field::gear_free`],
//! more of it in the run's first two legs), less a level through act
//! two's first fight ([`ACT_TWO_EASE`]) ([`Field::difficulty`]).
//! All speeds are per 1/60 s step; positions are field pixels with the
//! origin top-left, and things are placed by their centre.

use fastrand::Rng;
use std::f32::consts::{PI, TAU};

pub mod fracture;
pub mod help;
pub mod items;
pub mod route;
pub mod save;
pub mod seed;
pub mod stages;
pub mod station;
pub mod surge;
pub mod synergy;
pub mod zone;

pub use fracture::{FRACTURE_GATE, Fracture, Fractures, heat_fractures};
pub use help::{
    ASSIST_SHIELDS, ASSIST_SPEEDS, Assist, HELP_MAX, HELP_START, HELP_TAPER_LEG, next_help,
};
pub use items::{
    Award, Item, ItemInfo, Pedestal, Pool, SALVAGE_AWARD, ShotMods, Slot, Stats, scrap_roll,
    wipe_award,
};
pub use route::{LANES, MIDDLE, Map, Node, RUN_STAGES, Unlocks, ZONE_LEGS};
pub use save::{RUN_SAVE_VERSION, RunSave};
pub use seed::{CodeError, SeedCode, run_seed};
pub use stages::{Cue, Guns, Wave, generate, generate_at, generate_for, plan_rng};
pub use station::{Station, Theme, Tile};
// `surge::SURGE_STEPS` stays in its module: the crate root's
// `SURGE_STEPS` is the in-sector danger ramp's.
pub use surge::{
    SURGE_EXTRA, SURGE_POINTS, SURGE_RING, SURGE_START, SURGE_WARN, SURGE_ZONE, Surge, SurgeEnd,
    surge_legs, surge_rings,
};
pub use synergy::{Half, Synergy};
pub use zone::{
    BOSS_LEG_STEPS, Boon, FIRST_LIGHT, Gate, PLATEAU_ZONE, Rung, bank_bonus, depth_label,
    depth_quarters, zone_boss_hp, zone_danger,
};

pub const WIDTH: f32 = 240.0;
pub const HEIGHT: f32 = 320.0;
/// Sprites are made of square pixels this big.
pub const PX: f32 = 2.0;
/// Everything moves in this many equal parts per step, with collisions
/// checked after each part, so nothing passes through anything.
pub const SUBSTEPS: u32 = 4;

/// The stations scroll down this fast (30 px a second).
pub const SCROLL_SPEED: f32 = 0.5;
/// Station tiles are this many pixels square.
pub const TILE: f32 = 8.0;

/// The ship's sprite.
pub const SHIP_W: f32 = 16.0;
pub const SHIP_H: f32 = 16.0;
/// The ship's hit core: a circle this big round its centre.
pub const SHIP_HIT: f32 = 3.0;
/// Held keys move the ship this far on each axis (the field's width in
/// 1.6 s).
pub const SHIP_SPEED: f32 = 2.5;
/// A dragging finger moves the ship towards its target at most this far
/// on each axis: a 40 px dodge in 8 steps, a 120 px flick in 24, twice
/// the keys' pace. The cap keeps a flick from overshooting into
/// bullets and dodging fair (no jump through a bullet between substeps):
/// with `items::DRAG_MAX` it stays under the thinnest contact
/// (`per_part_motion_is_well_under_the_thinnest_contact`).
pub const DRAG_SPEED: f32 = 5.0;
/// The ship's centre stays inside these bounds: the lower part of the
/// field.
pub const SHIP_LEFT: f32 = 8.0;
pub const SHIP_RIGHT: f32 = WIDTH - 8.0;
pub const PLAYER_TOP: f32 = 140.0;
pub const SHIP_BOTTOM: f32 = HEIGHT - 10.0;
/// Where a new ship comes in.
pub const SHIP_START: (f32, f32) = (WIDTH / 2.0, 280.0);

/// A plain shot's size (items change it, see [`Stats`]).
pub const SHOT_W: f32 = 2.0;
pub const SHOT_H: f32 = 8.0;
/// Plain shots cross the field in 40 steps.
pub const SHOT_SPEED: f32 = 8.0;
/// At most this many of the ship's shots are on the field at once.
pub const MAX_SHOTS: usize = 128;
/// Fragments fly off this far (radians) either side of their shot.
pub const SPLIT_ANGLE: f32 = 0.5;
/// Seeking shots look for enemies this close.
pub const HOMING_RANGE: f32 = 100.0;
/// Hit points and damage count in tenths, so items can add half a hit.
pub const HP_UNIT: u32 = 10;
/// What a shot that hits the boss remembers as its last hit.
pub const BOSS_ID: u32 = u32::MAX;
/// Steps between volleys while fire is held (ten a second).
pub const FIRE_COOLDOWN: u32 = 6;
/// The gun level's cap (round eight: 3 -> 1); level `n` of the FAN fires
/// `1 + 2n` shots.
pub const MAX_LEVEL: u32 = 1;
/// Sideways speed between neighbouring shots of the FAN (0.9 -> 0.6):
/// its outer shots fly about 4.3 degrees off centre, about 42 px apart
/// 280 px up.
pub const SPREAD_DX: f32 = 0.6;
/// The FAN's shots leave the nose this far apart.
pub const FAN_GAP: f32 = 3.0;
/// The RAY: each bolt does this many tenths of the gun's damage (x1.8;
/// probed at 16, 18 and 20, 18 lands it at 0.88 to 1.00 of the FAN) ...
pub const RAY_DAMAGE: u32 = 18;
/// ... passes through this many more enemies than the items let it ...
pub const RAY_PIERCE: u32 = 3;
/// ... and at level 1 fires two bolts this far apart, straight up (8 px
/// left it at 12 of 100 greedy wins).
pub const RAY_GAP: f32 = 12.0;
/// Its bolts fly this many times the gun's speed (at most
/// `items::SHOT_SPEED_MAX`) and are this many times as long.
pub const RAY_SPEED: f32 = 1.4;
pub const RAY_LENGTH: f32 = 1.75;
/// The HOUND: level 1's two darts each do this many tenths of the gun's
/// damage (x0.6) ...
pub const HOUND_DAMAGE: u32 = 6;
/// ... and level 0's lone dart this many (x1.0), so it downs the
/// toughest short-fuse boss as the plain gun does.
pub const HOUND_LONE_DAMAGE: u32 = 10;
/// Level 1's darts turn at least this far a step (radians) towards the
/// nearest target within `HOMING_RANGE` (0.08 gave the hanging-back
/// pilot 1.50 times the FAN's score; 0.06 gives 1.36) ...
pub const HOUND_HOMING: f32 = 0.06;
/// ... and the lone dart only this far: a full-damage dart that homes
/// hard outclasses the FAN after every lost ship (probed on the real
/// rules, a HOUND held from its first pod, 200 seeds, against the
/// FAN's 45 greedy, 53 safe and 48 aiming wins: 0.06 gave 45, 81 and
/// 62; 0.03 gave 52, 73 and 62; 0.01 gives 42, 61 and 53; 0 gave 34,
/// 55 and 43). It also keeps the lone dart on a short-fuse carrier
/// rather than on its launches.
pub const HOUND_LONE_HOMING: f32 = 0.01;
/// A HOUND dart fired with the ship at or above `QUICK_LINE` seeks for
/// this many steps (150 px at its 6 px a step), then flies straight:
/// from the line that reaches the gunships' row (round nine: 30 left
/// the hanging-back pilot 1.39 times the FAN's score, 20 took his wins
/// out of the band).
pub const HOUND_SEEK_STEPS: u32 = 25;
/// A HOUND dart fired with the ship's centre below `QUICK_LINE` seeks
/// this many steps (132 px): from the floor it stops short of the
/// ship's zone's top (round ten: 25 left the low pilot 1.23 times the
/// FAN's median score, 22 gives 0.92; 20 took his wins to the band's
/// edge, 0.75 of the FAN's).
pub const HOUND_SEEK_LOW: u32 = 22;
/// ... leave this far apart at the nose, at this sideways speed ...
pub const HOUND_GAP: f32 = 10.0;
pub const HOUND_SPREAD: f32 = 0.7;
/// ... and fly this many times the gun's speed.
pub const HOUND_SPEED: f32 = 0.75;
/// Plating: each hit on a plated heavy ([`Kind::plated`]) does this many
/// tenths less, at least 1 (a RAY bolt's hits are not plated).
pub const PLATE: u32 = 5;
/// Salts the shuffle of the gun pods' letters from sector 3
/// ([`stages::PLAN_SALT`] too), apart from the plan's own draws.
pub const GUN_SALT: u64 = 0x6A9E_F00D_F4A1_1E5D;
/// Heavies are plated from this run sector on, at full pace (CADET has
/// no plating): sectors 1 and 2 teach the guns first.
pub const PLATE_FROM: u32 = 3;
/// Plating clinks at most once in this many steps (the FAN can plate-hit
/// 30 times a second).
pub const CLINK_GAP: u32 = 4;

/// Enemy bullets are circles this big.
pub const BULLET_R: f32 = 2.0;
/// The danger: one level, 0 to `DANGER_MAX`, drives every live curve
/// below (each a row of the danger table, rising level by level). A
/// sector's base level comes from its number, its node, the lap and the
/// heat; time in combat adds to it ([`Field::difficulty`]). Rows 0 to
/// `MAX_DIFFICULTY` are the curves of the first version; every row is
/// proven fair by the dodge tests.
pub const DANGER_MAX: u32 = 10;
/// Levels in the danger table.
pub const LEVELS: usize = DANGER_MAX as usize + 1;
/// Bullet speed by danger level; the cap is just over the ship's own
/// speed, and the nearest gun (`SAFE_FIRE_DISTANCE`) leaves 23 steps to
/// react.
pub const BULLET_SPEEDS: [f32; LEVELS] = [1.6, 1.8, 2.0, 2.2, 2.4, 2.6, 2.8, 2.8, 2.8, 2.8, 2.8];
pub const BULLET_SPEED_MAX: f32 = BULLET_SPEEDS[DANGER_MAX as usize];
/// Steps between a turret's or a gunship's volleys by danger level; at
/// the floor one gun's volleys fly 106 px apart, a third of the field.
pub const FIRE_GAPS: [u32; LEVELS] = [100, 90, 80, 70, 60, 50, 50, 46, 43, 40, 38];
pub const FIRE_GAP_FLOOR: u32 = FIRE_GAPS[DANGER_MAX as usize];
/// The quickest a player reacts, in steps (a third of a second).
pub const REACTION_STEPS: f32 = 20.0;
/// The most enemy bullets on the field at once that still read (about
/// one per 1 600 square px).
pub const BULLETS_READABLE: usize = 48;
/// Nothing fires from closer than this to the ship: the fastest bullet
/// needs 23 steps to cover it.
pub const SAFE_FIRE_DISTANCE: f32 = 64.0;
/// Turrets only fire while this far above the ship's zone.
pub const TURRET_FIRE_LINE: f32 = PLAYER_TOP - 20.0;

/// The multiplier on every enemy's speed by danger level: at the cap a
/// dart still takes 48 steps from the top to the ship's zone.
pub const ENEMY_SPEEDS: [f32; LEVELS] =
    [1.0, 1.05, 1.1, 1.15, 1.2, 1.25, 1.3, 1.34, 1.38, 1.42, 1.45];
pub const ENEMY_SPEED_MAX: f32 = ENEMY_SPEEDS[DANGER_MAX as usize];
/// Enemies added to each column, sweep and V arm, by danger level.
pub const EXTRAS: [u32; LEVELS] = [0, 0, 1, 1, 2, 2, 2, 2, 3, 3, 3];
pub const EXTRA_MAX: u32 = EXTRAS[DANGER_MAX as usize];
/// The run-long ramp: combat time adds up to `RISE_MAX` levels, half of
/// it after `RISE_HALF` steps (120 s); it never goes back in a run.
pub const RISE_MAX: f32 = 1.5;
pub const RISE_HALF: f32 = 7200.0;
/// The in-sector ramp: up to `SURGE_MAX` level, full after
/// `SURGE_STEPS` (60 s) of combat in the sector; each sector starts it
/// afresh (the breather).
pub const SURGE_MAX: f32 = 1.0;
pub const SURGE_STEPS: f32 = 3600.0;
/// After a ship is lost the danger eases this much for this many steps
/// (respawn, blinking and 3 s to settle), never below the sector's base.
pub const EASE_AMOUNT: f32 = 1.0;
pub const EASE_STEPS: u32 = 360;
/// Act two's first fight (lap 1 at full pace, the first fight sector
/// at or past [`PLATE_FROM`]: sector 3, or sector 4 after a dock) counts
/// this many levels less danger, never below the sector's base; its
/// script, boss and route card read the base and are unchanged
/// ([`Field::act_two_opening`]). Round ten: the meter stepped 2 -> 5
/// where the grace, the rookie shields and the plates all end; 1 brings
/// it to round seven's 2 -> 4 with lap 1 wins unchanged (2 levels, with
/// 1 on the second fight, raised the safe bot's wins 47 -> 61).
pub const ACT_TWO_EASE: f32 = 1.0;
/// Gear draws danger: the ship's power ([`Field::power`]: gun level,
/// passives held, one for an active) past the free power
/// ([`Field::gear_free`]: `GEAR_FREE` at full pace) adds `GEAR_STEP`
/// levels each to the live danger, at most `GEAR_MAX_BY_ZONE` (zones 1
/// and 2, then zone `GEAR_LATE_ZONE` and later). A level 1 gun costs nothing; each item is three
/// quarters of a level (round eight: `GEAR_FREE` 3 -> 1, the harshest
/// option, with the gun capped at level 1). The meter shows it, so it
/// is no hidden rank. Before run leg `GEAR_EARLY_UNTIL` the free power
/// is `GEAR_FREE_EARLY` instead.
pub const GEAR_FREE: u32 = 1;
/// Run legs before `GEAR_EARLY_UNTIL` count this much power free:
/// a level 1 gun and two items cost nothing (round seven's value, the
/// one sector 2 was tuned for). Round nine: with `GEAR_FREE` there,
/// the first boss's item tipped sector 2 a level up (greedy hits a
/// minute 1.36 -> 1.88, runs ending there 56 -> 82 of 200).
pub const GEAR_FREE_EARLY: u32 = 3;
/// The grace ends at this run leg, with the plates
/// ([`PLATE_FROM`]) and a new pilot's rookie runs ([`ROOKIE_GRADUATE`];
/// their shields end a sector sooner, [`LAUNCH_SHIELD_UNTIL`]): sectors
/// 1 and 2 teach, sector 3 on tests.
pub const GEAR_EARLY_UNTIL: u32 = 3;
/// CADET's free power: a level 1 gun and two items cost nothing
/// (decision 1, C2: the training lap keeps round seven's gear).
pub const CADET_GEAR_FREE: u32 = 3;
pub const GEAR_STEP: f32 = 0.75;
pub const GEAR_MAX_BY_ZONE: [f32; 2] = [2.0, 3.0];
/// From this zone the second `GEAR_MAX_BY_ZONE` holds.
pub const GEAR_LATE_ZONE: u32 = 3;
/// A boss of a strong ship has this many tenths more hit points per
/// power past the free power, counting at most `GEAR_HP_OVER_MAX` of them
/// (half again at most). The hardest boss so made (240 hits times 1.5)
/// falls to the plain gun (10 hits a second) in 36 s, under
/// `BOSS_TIMEOUT`.
pub const GEAR_HP_DIV: u32 = 10;
pub const GEAR_HP_OVER_MAX: u32 = 5;
/// Heat levels, earned by winning. Heat `n` starts the run with `n`
/// fractures at rank I ([`heat_fractures`]), so it adds no danger level
/// of its own any more (round sixteen: `HEAT_STEP` 1 -> 0).
pub const HEAT_LEVELS: u32 = 3;
pub const HEAT_STEP: u32 = 0;
/// A boss under this fraction of its hit points rages: its volleys come
/// `RAGE_BONUS` levels harder.
pub const RAGE_HP: (u32, u32) = (1, 3);
pub const RAGE_BONUS: u32 = 1;
/// A wave with no elite is led by one with this chance per level the
/// danger stands over the base, up to the cap, within the sector's
/// elites (rolled with [`promote_roll`]).
pub const HEAT_ELITE_STEP: f32 = 0.1;
pub const HEAT_ELITE_MAX: f32 = 0.2;
/// Salts the seed for those rolls.
pub const PROMOTE_SALT: u64 = 0xE117_E5EE_D000_0005;

/// Darts fly straight down this fast (times the stage's speed).
pub const DART_SPEED: f32 = 2.0;
/// Steps between darts of a column.
pub const COLUMN_DELAY: u32 = 11;
/// From this difficulty on, each dart fires one aimed bullet at this age.
pub const DART_FIRE_FROM: u32 = 2;
pub const DART_FIRE_AGE: u32 = 30;
/// A V's darts trail the leader by this much on each axis.
pub const VEE_DX: f32 = 16.0;
pub const VEE_DY: f32 = 14.0;
/// The widest vee that fits the field, wing tip to wing tip: arms of
/// this many darts (7 x 16 + 8 = 120 px each side of the leader); the
/// extras past it go to columns and sweeps only.
pub const VEE_ARM_MAX: u32 = ((WIDTH / 2.0 - 8.0) / VEE_DX) as u32;
/// Sweepers cross this fast, dipping this far down and back.
pub const SWEEP_SPEED: f32 = 1.8;
pub const SWEEP_DIP: f32 = 60.0;
/// Steps between sweepers of a wave.
pub const SWEEP_DELAY: u32 = 12;
/// From this difficulty on, a sweeper fires one aimed bullet half way.
pub const SWEEP_FIRE_FROM: u32 = 1;
/// A gunship comes down this fast to this height, hovers this many steps
/// and goes back up.
pub const GUNSHIP_SPEED: f32 = 1.0;
pub const GUNSHIP_STOP: f32 = 56.0;
pub const GUNSHIP_WAIT: f32 = 240.0;
/// A gunship's volley: three aimed bullets this far apart (radians).
pub const GUNSHIP_SPREAD: f32 = 0.3;
/// Mine layers cross this fast (times the stage's speed), dipping this
/// far, `LAYER_DELAY` steps apart; each leaves a mine every `MINE_GAP`
/// steps of its flight.
pub const LAYER_SPEED: f32 = 1.0;
pub const LAYER_DIP: f32 = 20.0;
pub const LAYER_DELAY: u32 = 40;
pub const MINE_GAP: u32 = 50;
/// A mine rides down with the station and is gone after this many steps.
pub const MINE_STEPS: u32 = 400;
/// Hunters come down this fast and turn towards the ship's x at most
/// this fast (both times the stage's speed), `HUNTER_DELAY` steps apart.
/// The turn stays under the ship's speed, so a hunter can be dodged.
pub const HUNTER_SPEED: f32 = 1.2;
pub const HUNTER_TURN: f32 = 0.8;
pub const HUNTER_DELAY: u32 = 24;
/// STACKER (round sixteen, 2.7): it dives this fast (times the stage's
/// speed) to `STACK_Y`, its nose glows for `STACK_LEAD` steps, it fires
/// one stack aimed once (three bullets on one line at `STACK_SPEEDS`,
/// px a step), holds `STACK_HOLD` steps and climbs away. A wave's
/// stackers come `STACK_DELAY` steps apart, `STACK_DX` px apart across.
pub const STACKER_SPEED: f32 = 2.0;
pub const STACK_Y: f32 = 60.0;
pub const STACK_LEAD: u32 = 40;
pub const STACK_HOLD: u32 = 20;
pub const STACK_SPEEDS: [f32; 3] = [1.6, 2.0, 2.4];
pub const STACK_DELAY: u32 = 30;
pub const STACK_DX: f32 = 40.0;
/// WALLER (round sixteen, 2.7): it crosses high at `WALL_Y` this fast
/// (times the stage's speed). Its first wall comes `WALL_FIRST` world
/// steps after it enters, then one every `WALL_GAP_STEPS`, each fixed and
/// shown `WALL_LEAD` steps ahead ([`Field::wall_marks`]).
pub const WALLER_SPEED: f32 = 0.6;
pub const WALL_Y: f32 = 32.0;
pub const WALL_FIRST: u32 = 60;
pub const WALL_GAP_STEPS: u32 = 150;
pub const WALL_LEAD: u32 = 45;
/// A wall: bullets `WALL_SPACING` px apart across the field (closer than
/// the `2 * (HIT_MIN + BULLET_R)` = 8 px even a MICRO HULL needs between
/// two; 28 to 30 bullets a wall), falling at `WALL_SPEED` px a step (so one waller's walls never
/// overlap: 290 px take 145 steps), with one gap `WALL_GAP` px clear
/// between its flanking bullets' edges. The gap's centre stays
/// `WALL_EDGE` px or more from either side and moves at most
/// `WALL_SHIFT` px from the last gap fixed.
pub const WALL_SPACING: f32 = 7.5;
pub const WALL_SPEED: f32 = 2.0;
pub const WALL_GAP: f32 = 28.0;
pub const WALL_EDGE: f32 = 28.0;
pub const WALL_SHIFT: f32 = 40.0;
/// Mixed into the run's seed for a wall's gap roll.
pub const WALL_SALT: u64 = 0x3A11_6A90_57AC_0016;
/// REGROUP (round sixteen, 2.7): from this zone a sweeper that crosses
/// the field alive re-forms off the side it left, at `REGROUP_Y`, and
/// sweeps back once more.
pub const REGROUP_ZONE: u32 = 8;
pub const REGROUP_Y: f32 = 30.0;
/// An armoured elite has this many times its kind's hit points ...
pub const ELITE_HP_MUL: u32 = 3;
/// ... a shielded one a ward that takes this much damage first ...
pub const ELITE_WARD: u32 = 2 * HP_UNIT;
/// ... and a gunner fires one more aimed bullet this far (radians) off
/// each volley. An elite that carries no pickup drops this much scrap.
pub const GUNNER_TURN: f32 = 0.2;
pub const ELITE_SCRAP: u32 = 3;
/// Enemies start this far above the top edge.
pub const ENTRY: f32 = 12.0;

/// A boss's hit points by its sector's base danger, in whole hits
/// (`boss_hp` gives tenths); even the hardest falls to the plain gun in
/// 24 s.
pub const BOSS_HPS: [u32; LEVELS] = [80, 100, 120, 140, 160, 180, 200, 210, 220, 230, 240];
pub const BOSS_HP_MAX: u32 = BOSS_HPS[DANGER_MAX as usize];
/// The core's size (each [`BossKind`] has its own).
pub const BOSS_W: f32 = 64.0;
pub const BOSS_H: f32 = 32.0;
/// The boss comes down to this height this fast, then sways from side to
/// side this far, once every `BOSS_SWAY_STEPS`.
pub const BOSS_Y: f32 = 52.0;
pub const BOSS_ENTER_SPEED: f32 = 0.6;
pub const BOSS_SWAY: f32 = 64.0;
pub const BOSS_SWAY_STEPS: f32 = 420.0;
/// Each attack lasts this many steps, then the other one starts.
pub const ATTACK_STEPS: u32 = 300;
/// An attack's first volley comes this many steps after it starts.
pub const ATTACK_LEAD: u32 = 30;
/// The fan: this many bullets (odd) by danger level, spread evenly over
/// `FAN_ANGLE` radians. Nine would leave gaps under 7 px near the boss,
/// so the cap holds at seven.
pub const FAN_COUNTS: [u32; LEVELS] = [5, 5, 5, 7, 7, 7, 7, 7, 7, 7, 7];
pub const FAN_MAX: u32 = FAN_COUNTS[DANGER_MAX as usize];
pub const FAN_ANGLE: f32 = 1.2;
/// Steps between fans by danger level.
pub const FAN_GAPS: [u32; LEVELS] = [72, 68, 64, 60, 56, 52, 48, 46, 44, 42, 40];
pub const FAN_GAP_FLOOR: u32 = FAN_GAPS[DANGER_MAX as usize];
/// The stream: this many aimed bullets, each aimed afresh, this many
/// steps apart; streams start every `stream_gap` steps.
pub const STREAM_SHOTS: u32 = 4;
pub const STREAM_SPACING: u32 = 8;
pub const STREAM_GAPS: [u32; LEVELS] = [90, 84, 78, 72, 66, 60, 60, 57, 54, 51, 48];
pub const STREAM_GAP_FLOOR: u32 = STREAM_GAPS[DANGER_MAX as usize];
/// The ring: this many bullets evenly round by danger level, every
/// `RING_GAP` steps, every other ring turned half a gap.
pub const RING_COUNTS: [u32; LEVELS] = [16, 16, 16, 16, 18, 18, 18, 18, 18, 18, 18];
pub const RING_COUNT: u32 = RING_COUNTS[0];
pub const RING_COUNT_MAX: u32 = RING_COUNTS[DANGER_MAX as usize];
pub const RING_GAP: u32 = 80;
/// The boss's sweep: this many bullets, this many steps apart, swinging
/// across `SWEEP_ARC` radians either side of straight down (back and
/// forth on alternate sweeps); sweeps start every `SWEEP_GAP` steps.
pub const SWEEP_SHOTS: u32 = 12;
pub const SWEEP_SPACING: u32 = 6;
pub const SWEEP_ARC: f32 = 0.7;
pub const SWEEP_GAP: u32 = 120;
/// The carrier launches this many darts every `SPAWN_GAP` steps, this far
/// either side of its middle, while fewer than `MINIONS_MAX` enemies are
/// on the field. They carry nothing.
pub const SPAWN_COUNT: usize = 2;
pub const SPAWN_GAP: u32 = 240;
pub const SPAWN_DX: f32 = 20.0;
pub const MINIONS_MAX: usize = 6;
/// From this zone every boss comes in its second form: a third attack,
/// ` II` on its name, new colours (a stand-in until champion tints and
/// traits, phase 6).
pub const SECOND_FORM_ZONE: u32 = 3;
/// Salts the seed for the choice of boss kinds.
pub const BOSS_SALT: u64 = 0xB055_C0DE_5EED_0003;
/// A boss is worth this much, and this much more per level of its
/// sector's base danger.
pub const BOSS_POINTS: u64 = 5000;
pub const BOSS_POINTS_STEP: u64 = 1000;
/// A plain boss (one made by [`Boss::in_zone`], no longer met in a
/// run) not downed this many steps (50 s) after it arrives escapes with
/// the share of it the pilot destroyed ([`escape_share`]) and one pod.
/// Round sixteen's bosses run on their phase clocks instead
/// ([`WARDEN_TIMEOUT`], [`PHASE_STEPS`]).
pub const BOSS_TIMEOUT: u32 = 3_000;
/// A zone boss stalled this many steps overloads, its attacks at
/// `DANGER_MAX`, its hits no longer feeding the chain and its minions
/// worth nothing. Round sixteen's phase clocks end every zone boss
/// before it (3 x `PHASE_STEPS` + 2 x `PHASE_BREAK_STEPS` = 2 790), so
/// it stays only as a guard.
pub const FINAL_OVERLOAD: u32 = 3_600;
/// The damage cap (round sixteen, 2.2): a boss's armour budget refills
/// at `max_hp / ARMOR_MIN_STEPS` a step, up to `ARMOR_WINDOW` steps'
/// worth, and starts full. A hit spends the budget first; the rest of
/// it deals `ARMOR_FLOOR` (numerator, denominator) of itself, never
/// under 1. So no gun downs a zone boss much under `ARMOR_MIN_STEPS` (30 s),
/// `ARMOR_MIN_EARLY` (26 s) up to zone `ARMOR_EARLY_UNTIL`. (Round
/// sixteen, phase 6: the early 24 s -> 26 s, as zone 1 and 2 bosses fell
/// just under G5's 20 s.)
pub const ARMOR_WINDOW: u32 = 180;
pub const ARMOR_MIN_STEPS: u32 = 1_800;
pub const ARMOR_MIN_EARLY: u32 = 1_560;
pub const ARMOR_EARLY_UNTIL: u32 = 2;
pub const ARMOR_FLOOR: (u32, u32) = (1, 10);
/// A CADET boss's cap holds this share (numerator, denominator) of the
/// NORMAL one's steps, a warden's too (round sixteen, decision 8): a
/// CADET zone boss lasts about 18 s (15.6 s in zones 1 and 2), not 30 s,
/// and still breaks through its three phases.
pub const CADET_ARMOR: (u32, u32) = (3, 5);
/// Round seventeen (`plans/claude/skyfire-round17.md`, 2.1): the build
/// rank ([`Field::build_rank`]) counts each synergy this many times on
/// top of the power.
pub const RANK_SYNERGY: u32 = 2;
/// A zone boss's cap yields to the build ([`armour_steps_for`]): every
/// rank past `ARMOR_RANK_FREE` takes `ARMOR_RANK_STEP` steps (0.67 s)
/// off its least fight time, down to `ARMOR_FLOOR_STEPS` (12 s). A
/// champion keeps the zone's full cap.
pub const ARMOR_RANK_FREE: u32 = 6;
pub const ARMOR_RANK_STEP: u32 = 40;
pub const ARMOR_FLOOR_STEPS: u32 = 720;
/// At most one `Sound::Armour` this many steps (6 a second).
pub const ARMOUR_SOUND_GAP: u32 = 10;
/// A zone boss's phases, at its hit point thirds; each fires one attack
/// of [`BossKind::attacks`] (a first form alternates both in the
/// third).
pub const PHASES: u8 = 3;
/// A phase's clock: one not cleared in this many steps (15 s) sheds to
/// its line with no bonus (the shed hit points, [`Boss::shed`], are
/// not the pilot's); the last one's, and the boss escapes with the
/// share the pilot destroyed (round seventeen, 2.2).
pub const PHASE_STEPS: u32 = 900;
/// A phase line crossed: every enemy bullet clears and the boss holds
/// fire this many steps before its next attack.
pub const PHASE_BREAK_STEPS: u32 = 45;
/// A warden's single phase cleared with NO-HIT (no hit on the ship,
/// shield hits included, and no bomb) pays this, times the depth
/// multiplier. (Round seventeen: a zone boss's phases no longer pay
/// one by one; its whole fight pays [`NO_HIT_POINTS`].)
pub const WARDEN_NO_HIT: u64 = 1_000;
/// Round seventeen (2.1): a zone boss downed with no hit and no bomb
/// from its arrival ([`Boss::no_hit_lit`]) pays this, times the depth
/// multiplier (twice for a champion), and each whole second under its
/// par ([`Boss::par_steps`]) pays `BOSS_TIME_POINTS`, times the depth
/// multiplier. An escape pays neither.
pub const NO_HIT_POINTS: u64 = 10_000;
pub const BOSS_TIME_POINTS: u64 = 250;
/// A warden (fight legs A to C; round sixteen, 2.2) has this share
/// (numerator, denominator) of [`boss_hp`], its own cap of
/// `WARDEN_ARMOR_STEPS` (10 s), and escapes after `WARDEN_TIMEOUT`
/// steps (25 s) with one pod and the share of its points the pilot
/// destroyed ([`escape_share`], round seventeen). (Phase 4: 3/5 -> 1/2, as
/// wardens took their own, narrower hulls: the bots' shots missed the
/// swaying SKIFF and PICKET more, and zone 1 grew harder.)
pub const WARDEN_HP_SHARE: (u32, u32) = (1, 2);
pub const WARDEN_ARMOR_STEPS: u32 = 600;
pub const WARDEN_TIMEOUT: u32 = 1_500;
/// Salts the seed for a warden's hull and attack.
pub const WARDEN_SALT: u64 = 0x3A2D_E25E_ED00_0016;
/// The zone boss leaves this many pods, the first of quality 2 or more.
pub const ZONE_BOSS_PODS: u32 = 3;
/// A champion zone boss (the boss challenge beacon, round sixteen 2.7)
/// leaves `CHAMPION_PODS` more pods, each of quality 2 or more too, and
/// `CHAMPION_PAY` times the scrap and NO-HIT bonuses.
pub const CHAMPION_PODS: u32 = 1;
pub const CHAMPION_PAY: u32 = 2;
/// EMBER: its attacks this many danger levels harder (to `DANGER_MAX`).
pub const EMBER_DANGER: u32 = 1;
/// QUICK: its volley gaps are this share (numerator, denominator) of
/// the usual, never under a gap table's floor (`FAN_GAP_FLOOR`,
/// `STREAM_GAP_FLOOR`; the ring, sweep and dart gaps have no table).
pub const QUICK_GAP: (u32, u32) = (4, 5);
/// GILT: this share (numerator, denominator) of the hit points, with
/// the cap, the phase clocks and the overload guard scaled alike, so
/// the fight runs about half again as long.
pub const GILT_HP: (u32, u32) = (3, 2);
/// Salts the seed for a zone's champion tint.
pub const TINT_SALT: u64 = 0x7147_C4A3_9100_0016;
/// An escaping boss climbs away this fast.
pub const BOSS_LEAVE_SPEED: f32 = 1.2;
/// A leg cleared with no ship lost pays this much per leg number
/// over the run (zone 3 leg B is 10), twice on a hard node or a nest;
/// with no bomb dropped, this much.
pub const NO_MISS_POINTS: u64 = 1_000;
pub const NO_MISS_HARD_MUL: u32 = 2;
pub const NO_BOMB_POINTS: u64 = 500;

/// Late rules step up every this many zones (a lap before round
/// fifteen was two zones' worth of legs).
pub const LATE_STEP_ZONES: u32 = 2;

/// Steps a late rule has taken by zone `zone` since it began at `from`:
/// 0 in `from` and the zone after, 1 in the two after them, and so on.
pub fn late_steps(zone: u32, from: u32) -> u32 {
    zone.saturating_sub(from) / LATE_STEP_ZONES
}

/// Late twists: from these zones on, one rule each joins the run and
/// stays. From `REVENGE_ZONE` (with the bosses' second form), a
/// shot-down air enemy (not a turret, a
/// freighter, a minion or the boss, nor in a bomb) fires one aimed
/// bullet as it dies, at the danger's bullet speed (at most
/// `REVENGE_SPEED_MAX`), unless it dies within `SAFE_FIRE_DISTANCE` of
/// the ship (point-blank kills stay the brave answer) or `REVENGE_MAX`
/// such bullets are flying: a wiped vee sends a volley to sidestep,
/// never a wall. From 64 px at 2.8 px a step it takes 23 steps to
/// arrive, over `REACTION_STEPS`.
pub const REVENGE_ZONE: u32 = 3;
pub const REVENGE_SPEED_MAX: f32 = 2.8;
pub const REVENGE_MAX: usize = 6;
/// Deep zones end runs: every `LATE_STEP_ZONES` past `REVENGE_ZONE` adds
/// `REVENGE_SPEEDUP` px a step to a revenge bullet, up to
/// `REVENGE_SPEED_LATE_MAX` (zones 5 and 6 3.0, 7 and 8 3.2, 9 on 3.4).
/// A faster bullet keeps its warning: it never fires from closer than
/// [`revenge_distance`], so it always takes at least
/// `REVENGE_WARN_STEPS` to arrive (64 px at 2.8: 22.9 steps, a reaction
/// of `REACTION_STEPS` 20 plus 2 to sidestep its width, `SHIP_HIT` +
/// `BULLET_R` 5 px at `SHIP_SPEED` 2.5; at 3.4 the point-blank zone
/// grows to 78 px).
pub const REVENGE_SPEEDUP: f32 = 0.2;
pub const REVENGE_SPEED_LATE_MAX: f32 = 3.4;
pub const REVENGE_WARN_STEPS: f32 = SAFE_FIRE_DISTANCE / REVENGE_SPEED_MAX;
/// A flier's core goes dark ([`Field::fires_back_now`]) this far inside
/// [`revenge_distance`], so a core drawn dark cannot fire on the next
/// step: the most a ship and a flier close in one step. The ship drags
/// at most `items::DRAG_MAX` (6) px on each axis, 8.5 px on a diagonal
/// (keys at most 3.5 on each, 4.9); the fastest flier at the top danger
/// is a sweeper, 1.8 x 1.45 across while dipping 1.9, 3.2 px (a dart 2.9,
/// a hunter 2.1). 8.5 + 3.2 = 11.7, rounded up. (Round thirteen,
/// decision 3 B: the plan's first guess, 8, counted a straight drag at
/// `DRAG_SPEED`.) In zone 3 the dark zone is 52 px round the ship, 66
/// from zone 9.
pub const DEFUSE_MARGIN: f32 = 12.0;
/// Zones 1 and 2 teach revenge fire on a few marked fliers: from run leg
/// 4, this share of the air enemies that could fire it (by run leg) are
/// spite enemies ([`Enemy::spite`]), rolled with [`spite_roll`]: shot
/// down, one fires its revenge bullet under every rule of
/// [`REVENGE_ZONE`]. Alone and rare in leg 4, nearly half of them in legs
/// 6 to 8; from `REVENGE_ZONE` every flier fires. (Probed on 240 seeds in
/// round eleven; round fifteen gives leg 7, docks only before, leg 6's
/// share.)
pub const SPITE_SHARES: [f32; RUN_STAGES as usize] = [0.0, 0.0, 0.0, 0.15, 0.35, 0.45, 0.45, 0.4];
/// Salts the seed for the spite rolls (apart from the elite rolls).
pub const SPITE_SALT: u64 = 0x5917_E0F0_C0DE_0007;
/// From `TIDE_ZONE`, waves are led by elites far more often: promotion's
/// chance is at least `TIDE_ELITE_CHANCE`, and a leg may bring
/// `TIDE_ELITES_EXTRA` more elites.
pub const TIDE_ZONE: u32 = 5;
pub const TIDE_ELITE_CHANCE: f32 = 0.4;
pub const TIDE_ELITES_EXTRA: usize = 2;
/// Deep zones end runs: from `LATE_EXTRA_ZONE` each wave of fliers
/// grows by `LATE_EXTRA_STEP` every `LATE_STEP_ZONES`, at most
/// `LATE_EXTRA_MAX` ([`late_extra`]): 3 more in zones 7 and 8, 5 from
/// zone 9. The cap is the dodge oracle's: at 5 it takes no hit on 240
/// seeds (at danger 10, firing); at 4 and at 6 it took one on 80 seeds.
pub const LATE_EXTRA_ZONE: u32 = 7;
pub const LATE_EXTRA_STEP: u32 = 3;
pub const LATE_EXTRA_MAX: u32 = 5;
/// Deep zones end runs: every `LATE_STEP_ZONES` past `TIDE_ZONE` raises
/// promotion's chance by `TIDE_ELITE_STEP`, up to
/// `TIDE_ELITE_CHANCE_MAX`, and lets a leg bring `TIDE_ELITES_STEP` more
/// elites, up to `TIDE_ELITES_EXTRA_MAX` over the plain cap.
pub const TIDE_ELITE_STEP: f32 = 0.1;
pub const TIDE_ELITE_CHANCE_MAX: f32 = 0.8;
pub const TIDE_ELITES_STEP: usize = 1;
pub const TIDE_ELITES_EXTRA_MAX: usize = 6;
/// Deep zones end runs: from `SHIELD_ZONE` free shields (a leg's shield
/// drop, the deflector rim's fresh one) are scarce, at most
/// `SHIELD_SUPPLY` a zone, `SHIELD_SUPPLY_STEP` fewer every
/// `LATE_STEP_ZONES`, never fewer than `SHIELD_SUPPLY_MIN`
/// ([`shield_supply`]). Once a zone's are gone, its shield drops come
/// as scrap. A shield bought at a repair dock, spare parts' or a gate's
/// boon is not rationed. (Round eleven's 3 a lap of eight legs, now 2 a
/// zone of four, then 1.)
pub const SHIELD_ZONE: u32 = 7;
pub const SHIELD_SUPPLY: u32 = 2;
pub const SHIELD_SUPPLY_STEP: u32 = 1;
pub const SHIELD_SUPPLY_MIN: u32 = 1;
/// Zones in which some late rule joins or rises, every
/// `LATE_STEP_ZONES` from zone 3 to zone 13 (revenge fire and its speed,
/// the tide and its elites, bigger waves, scarce shields); the shown
/// danger counts them ([`late_level`]).
pub const LATE_LEVELS: u32 = 6;

/// Each fight leg's waves take this many steps (40 s; leg D's
/// [`BOSS_LEG_STEPS`]) ...
pub const STAGE_STEPS: u32 = 2400;
/// ... then the boss comes once the field is clear, or after this long.
pub const LINGER_STEPS: u32 = 600;
/// The warning before a boss, and the pause after it falls.
pub const WARNING_STEPS: u32 = 150;
pub const CLEAR_STEPS: u32 = 180;
/// The route cards take no pick for this many steps after they show.
pub const ROUTE_WAIT: u32 = 45;
/// A dock closes after this many steps (20 s).
pub const DOCK_STEPS: u32 = 1200;
/// A salvage left alone ends this many steps (10 s) after its pods come
/// to rest ([`Field::salvage_left`]).
pub const SALVAGE_STEPS: u32 = 600;
/// The exit beacon of a dock or a salvage ([`Field::exit_open`]):
/// flying this close to it leaves, once the ship has been at least
/// `EXIT_ARM` further away (so it is never left by accident on arrival).
pub const EXIT: (f32, f32) = (120.0, 296.0);
pub const EXIT_REACH: f32 = 14.0;
pub const EXIT_ARM: f32 = 8.0;
/// A shop's shelves: pods this far across (the last is the service).
pub const SHOP_XS: [f32; 4] = [36.0, 92.0, 148.0, 204.0];
/// A restocked shop's shelves ([`Boon::Restock`]): four items and the
/// service.
pub const RESTOCK_XS: [f32; 5] = [24.0, 72.0, 120.0, 168.0, 216.0];

/// Items fall this fast and are picked up this close to the ship.
pub const ITEM_SIZE: f32 = 12.0;
pub const ITEM_SPEED: f32 = 0.8;
pub const PICKUP_DISTANCE: f32 = 12.0;
/// An item that cannot raise anything any more scores this.
pub const ITEM_POINTS: u64 = 500;
pub const START_LIVES: u32 = 3;
/// Ships held at most: a buffer, not a bank (9 refilled three times a
/// minute made late hits free; probed, 5 still left a lap 1 winner most
/// of an hour).
pub const MAX_LIVES: u32 = 4;
/// The score gives ships at doubling gaps: the first at
/// `EXTRA_SHIP_FIRST`, each gap twice the last (60 000, 180 000,
/// 420 000, 900 000, 1 860 000), so ships slow as the score explodes
/// and every run ends (a flat 80 000 gave a lap 1 winner 80 to 116 ships
/// an hour; gaps growing by 80 000 still gave late laps a ship each).
/// Round eleven brought the first from 80 000 to 60 000, in reach
/// before act two's opening fight, where three ships run out.
pub const EXTRA_SHIP_FIRST: u64 = 60_000;
/// A ship earned with the stock full pays this instead.
pub const FULL_STOCK_POINTS: u64 = 20_000;
pub const START_BOMBS: u32 = 3;
pub const MAX_BOMBS: u32 = 5;
/// A bomb's damage to every enemy on screen, and to a boss.
pub const BOMB_DAMAGE: u32 = 4 * HP_UNIT;
pub const BOMB_BOSS_DAMAGE: u32 = 10 * HP_UNIT;
/// A bomb keeps clearing bullets (and the ship cannot be hit) this long.
pub const BOMB_STEPS: u32 = 40;
/// An enemy that rams the ship takes this much damage.
pub const RAM_DAMAGE: u32 = 4 * HP_UNIT;
/// After a hit the next ship comes in after this many steps, then blinks
/// (and cannot be hit) this many.
pub const RESPAWN_STEPS: u32 = 60;
pub const INVULNERABLE_STEPS: u32 = 120;
/// After the shield takes a hit the ship blinks this many steps.
pub const SHIELD_GRACE: u32 = 60;
/// Rookie shields: a launch-shielded run's ships ([`Field::launch_shield`])
/// respawn shielded in lap 1 before this sector, so in sector 1 only.
/// (Round seven, probed on the lapsing pilot at 100 seeds: runs ending
/// in sector 1 25 -> 7, median run 86.1 -> 127.9 s. Round thirteen,
/// 3 -> 2, decision 1 B: less aid, so the learning pilot's runs 2 to 4
/// fall less after the shielded first ones, 69, 60, 50 -> 81, 76, 66 %
/// of run 1, with run 1 still ending in sector 1 for 12 pilots of 200.)
pub const LAUNCH_SHIELD_UNTIL: u32 = 2;
/// A new pilot's runs are rookie runs ([`Field::launch_shield`]) until
/// one at the normal pace reaches this sector: the game keeps the
/// count, and its title, hangar and game over name the promotion.
/// (Round thirteen: its own constant, as the rookie shields now end a
/// sector sooner inside a rookie run.)
pub const ROOKIE_GRADUATE: u32 = 3;
/// A burst shows this many steps; a hit enemy flashes this many.
pub const POP_STEPS: u32 = 18;
pub const FLASH_STEPS: u32 = 4;

/// The chance a shot-down dart or sweeper, or a turret, drops scrap
/// (rolled with [`scrap_roll`]); gunships, freighters and bosses always
/// drop this many.
pub const SCRAP_CHANCE_SMALL: f32 = 1.0 / 6.0;
pub const SCRAP_CHANCE_TURRET: f32 = 1.0 / 3.0;
pub const GUNSHIP_SCRAP: u32 = 2;
pub const FREIGHTER_SCRAP: u32 = 5;
pub const BOSS_SCRAP: u32 = 5;
/// Scrap held at most; scrap picked up at the cap scores this instead.
pub const SCRAP_MAX: u32 = 99;
pub const SCRAP_POINTS: u64 = 50;
/// Several scrap drops spread this far either side of where they fell.
pub const SCRAP_SCATTER: f32 = 6.0;
/// A scrap magnet pulls drops this close in at this speed.
pub const MAGNET_RANGE: f32 = 60.0;
pub const MAGNET_SPEED: f32 = 2.5;
/// Escort drones fire this often (while fire is held), from these places
/// round the ship, closing this share of the way to them each step.
pub const DRONE_COOLDOWN: u32 = 12;
pub const DRONE_OFFSETS: [(f32, f32); 3] = [(-18.0, 6.0), (18.0, 6.0), (0.0, 18.0)];
pub const DRONE_FOLLOW: f32 = 0.2;
/// An arcing hit jumps to the nearest other enemy this close, for this
/// share of its damage.
pub const ARC_RANGE: f32 = 50.0;
pub const ARC_SHARE: f32 = 0.5;
/// A burning enemy takes `BURN_DAMAGE` tenths every `BURN_EVERY` steps
/// for `BURN_STEPS`.
pub const BURN_STEPS: u32 = 60;
pub const BURN_EVERY: u32 = 10;
pub const BURN_DAMAGE: u32 = 2;
/// Wing shots fire straight up this far either side of the ship.
pub const WING_DX: f32 = 10.0;
/// Bombs spare parts give.
pub const SPARE_BOMBS: u32 = 2;
/// A freighter comes down this fast to this height (its bottom edge at
/// 90, well above the ship's zone), waits this long and goes back up.
pub const FREIGHTER_SPEED: f32 = 0.6;
pub const FREIGHTER_STOP: f32 = 80.0;
pub const FREIGHTER_WAIT: f32 = 360.0;

/// The pulse wave: bullets this close go, enemies this close take this
/// much; its ring shows this many steps.
pub const PULSE_RADIUS: f32 = 70.0;
pub const PULSE_DAMAGE: u32 = 2 * HP_UNIT;
pub const PULSE_STEPS: u32 = 12;
/// The dilator: enemies (not ground guns) and bullets move at this rate
/// for this many steps.
pub const DILATE_STEPS: u32 = 180;
pub const DILATE_RATE: f32 = 0.5;
/// The lance: a beam this wide up from the ship for this many steps,
/// hurting all in it every `LANCE_EVERY` steps.
pub const LANCE_W: f32 = 12.0;
pub const LANCE_STEPS: u32 = 45;
pub const LANCE_EVERY: u32 = 4;
pub const LANCE_DAMAGE: u32 = HP_UNIT;
/// The decoy stays this long where it was dropped.
pub const DECOY_STEPS: u32 = 240;
/// The missile rack: this many seeking shots, this far apart (radians).
pub const MISSILES: u32 = 6;
pub const MISSILE_HOMING: f32 = 0.08;
pub const MISSILE_FAN: f32 = 0.25;

/// The kill chain: each kill adds a link and fills the gauge to this
/// many steps (1.25 s). The gauge drains whenever the sector fights: in
/// its waves once its first enemy has come on screen, lulls between
/// waves included (40 to 90 steps plus each block's spread), and in a
/// boss fight; so keeping the multiplier means flying up to meet the
/// next wave. (Probed: 90 left 69 percent of a hunter's kill points at
/// x2 or more, 75 leaves 57, 60 cut its best chain to 18.)
pub const CHAIN_STEPS: u32 = 75;
/// An empty gauge, a shield hit or a bomb drops the chain one tier (to
/// the floor of the tier below), refilling the gauge to this many steps
/// (0.75 s) if links remain: a second chance, not a cascade. A lost
/// ship breaks the whole chain.
pub const CHAIN_DROP_GAUGE: u32 = 45;
/// A chain this long reaches tiers 1, 2 and 3: growing gaps, so the top
/// tier is earned (a fight sector has about 60 to 75 kills).
pub const CHAIN_TIERS: [u32; 3] = [8, 20, 40];
/// The multiplier on kill points at each tier, 0 (no tier) to 3: the top
/// pays more rather than being reached sooner (x4 to x5 is a quarter
/// more on the brave pilot's best kills). The cap keeps the score curve
/// mostly linear and survival first.
pub const CHAIN_MULS: [u32; 4] = [1, 2, 3, 5];
/// The top tier's multiplier.
pub const CHAIN_MAX_MUL: u32 = CHAIN_MULS[CHAIN_TIERS.len()];
/// A boss's fall adds this many links.
pub const CHAIN_BOSS_LINKS: u32 = 5;
/// At a boss's fall the chain still held pays this much per link (its
/// own 5 counted), times its multiplier, in the tally: a hunter's 34
/// links at x3 are 10 200, a timid 12 at x2 are 2 400.
pub const CHAIN_TALLY_POINTS: u64 = 100;
/// A chain at least this long sounds its break (on a lost ship).
pub const CHAIN_BREAK_SOUND: u32 = CHAIN_TIERS[0];
/// Quick kill: an enemy shot down younger than this (0.75 s from its
/// spawn), while the ship flies at or above `QUICK_LINE`, is worth
/// `QUICK_MUL` times as much, whatever gun made it (round ten: a HOUND
/// dart's too, as flying high pays every gun). Only a group's leader
/// can be quick (not the ones
/// that follow it in single file, see [`Enemy::follower`]):
/// a quick kill means meeting a wave high and early, not holding fire
/// in a column's path. Three times (was two): the timid pilot earns no
/// quick kills, so it is pure pay for flying high (probed: risk pays
/// 1.91 -> 2.13 in score a minute).
pub const QUICK_AGE: u32 = 45;
/// A wave of two or more wiped out (every enemy shot down, none away)
/// within this many world steps of its last enemy coming in rolls the
/// wipe award ([`wipe_award`]). Probed (round fourteen, 200 seeds, whole
/// runs): with no limit the greedy bot wipes 77 % of waves and the safe
/// bot 44 %; at 25 steps 48 % and 18 %, inside the plan's 30 to 60 %
/// and under 20 %. Meeting a wave as it comes in is the risk it pays.
pub const WIPE_STEPS: u32 = 25;
pub const QUICK_MUL: u32 = 3;
/// The ship's centre must be this high (field y, at most) for a quick
/// kill: the upper 60 px of its 140 to 310 zone. Up there a dart at the
/// top danger is still 30 to 40 steps away, over `REACTION_STEPS`.
pub const QUICK_LINE: f32 = 200.0;
/// Below `QUICK_LINE` (the ship's centre lower than it) the chain's
/// gauge drains this many steps a step: hanging back costs, as its
/// 75-step window becomes 38, under a typical wave gap (40 to 90).
pub const CHAIN_LOW_DRAIN: u32 = 2;
/// In CADET, in a lull (a sector's waves with no enemy on screen) with
/// the ship at or above `QUICK_LINE`, the chain's gauge drains on this
/// share of steps (numerator, denominator): CADET's lulls are about
/// twice NORMAL's, longer than any gauge, so waiting up high holds the
/// chain for the next wave. Low, it burns as in NORMAL. (Probed, greedy
/// bot: kill points at x2 or more 0.18 -> 0.64, NORMAL's 0.59; 1/4 gave
/// 0.48, 1/6.7 0.81; the safe bot, hanging back, stays at 0.14.)
pub const CADET_LULL_DRAIN: (u32, u32) = (1, 5);

/// The zone of run leg `stage` (1 first): legs 1 to 4 are zone 1.
pub fn zone_of(stage: u32) -> u32 {
    stage.saturating_sub(1) / ZONE_LEGS + 1
}

/// Run leg `stage`'s leg in its zone: 1 (A) to [`ZONE_LEGS`] (D).
pub fn leg_of(stage: u32) -> u32 {
    stage.saturating_sub(1) % ZONE_LEGS + 1
}

/// The run leg of `leg` (1 is A) of `zone`: zone 2's leg A is 5.
pub fn zone_stage(zone: u32, leg: u32) -> u32 {
    ZONE_LEGS * zone.max(1).saturating_sub(1) + leg.clamp(1, ZONE_LEGS)
}

/// Run leg `stage`'s base danger from its number alone
/// ([`zone_danger`]): 0, 1, 1, 2 in zone 1, two more each zone, the top
/// from zone [`PLATEAU_ZONE`].
pub fn difficulty(stage: u32) -> u32 {
    zone_danger(zone_of(stage), leg_of(stage))
}

/// The danger table's row for level `d` (any level past `DANGER_MAX`
/// reads its last row).
pub fn level(d: u32) -> usize {
    d.min(DANGER_MAX) as usize
}

pub fn bullet_speed(d: u32) -> f32 {
    BULLET_SPEEDS[level(d)]
}

/// Enemies added to each column, sweep and vee arm in zone `zone`, on
/// top of the danger's: `LATE_EXTRA_STEP` every `LATE_STEP_ZONES` from
/// `LATE_EXTRA_ZONE`, at most `LATE_EXTRA_MAX`.
pub fn late_extra(zone: u32) -> u32 {
    if zone < LATE_EXTRA_ZONE {
        return 0;
    }
    (LATE_EXTRA_STEP * (late_steps(zone, LATE_EXTRA_ZONE) + 1)).min(LATE_EXTRA_MAX)
}

/// The least chance a plain wave is led by an elite in zone `zone` in
/// the elite tide: `TIDE_ELITE_CHANCE`, plus `TIDE_ELITE_STEP` every
/// `LATE_STEP_ZONES` past `TIDE_ZONE`, at most `TIDE_ELITE_CHANCE_MAX`;
/// 0 before.
pub fn tide_elite_chance(zone: u32) -> f32 {
    if zone < TIDE_ZONE {
        return 0.0;
    }
    let steps = late_steps(zone, TIDE_ZONE) as f32;
    (TIDE_ELITE_CHANCE + TIDE_ELITE_STEP * steps).min(TIDE_ELITE_CHANCE_MAX)
}

/// The free shields zone `zone` gives: none rationed (`None`) before
/// `SHIELD_ZONE`, then `SHIELD_SUPPLY` less `SHIELD_SUPPLY_STEP` every
/// `LATE_STEP_ZONES`, at least `SHIELD_SUPPLY_MIN`.
pub fn shield_supply(zone: u32) -> Option<u32> {
    if zone < SHIELD_ZONE {
        return None;
    }
    let fewer = SHIELD_SUPPLY_STEP.saturating_mul(late_steps(zone, SHIELD_ZONE));
    Some(SHIELD_SUPPLY.saturating_sub(fewer).max(SHIELD_SUPPLY_MIN))
}

/// The fastest revenge bullet of zone `zone`: `REVENGE_SPEED_MAX`, plus
/// `REVENGE_SPEEDUP` every `LATE_STEP_ZONES` past `REVENGE_ZONE`, at
/// most `REVENGE_SPEED_LATE_MAX`.
pub fn revenge_speed_max(zone: u32) -> f32 {
    let steps = late_steps(zone, REVENGE_ZONE) as f32;
    (REVENGE_SPEED_MAX + REVENGE_SPEEDUP * steps).min(REVENGE_SPEED_LATE_MAX)
}

/// Nothing fires revenge from closer to the ship than this in zone
/// `zone`: `SAFE_FIRE_DISTANCE`, or the zone's fastest revenge bullet's
/// `REVENGE_WARN_STEPS` of flight if that is further.
pub fn revenge_distance(zone: u32) -> f32 {
    SAFE_FIRE_DISTANCE.max(revenge_speed_max(zone) * REVENGE_WARN_STEPS)
}

/// The late levels the shown danger adds in zone `zone`: one each
/// `LATE_STEP_ZONES` from zone 3, where a late rule joins or steps up
/// (3, 5, 7, ... 13), at most [`LATE_LEVELS`].
pub fn late_level(zone: u32) -> u32 {
    (zone.saturating_sub(1) / LATE_STEP_ZONES).min(LATE_LEVELS)
}

/// Steps between a turret's or a gunship's volleys.
pub fn fire_gap(d: u32) -> u32 {
    FIRE_GAPS[level(d)]
}

/// The multiplier on every enemy's speed.
pub fn enemy_speed(d: u32) -> f32 {
    ENEMY_SPEEDS[level(d)]
}

/// Enemies added to each column, sweep and V arm.
pub fn extra_enemies(d: u32) -> u32 {
    EXTRAS[level(d)]
}

/// The boss's hit points, in tenths (`HP_UNIT`).
pub fn boss_hp(d: u32) -> u32 {
    BOSS_HPS[level(d)] * HP_UNIT
}

/// Bullets in a boss's fan (always odd, so one goes straight down).
pub fn fan_count(d: u32) -> u32 {
    FAN_COUNTS[level(d)]
}

pub fn fan_gap(d: u32) -> u32 {
    FAN_GAPS[level(d)]
}

pub fn stream_gap(d: u32) -> u32 {
    STREAM_GAPS[level(d)]
}

pub fn boss_points(d: u32) -> u64 {
    BOSS_POINTS + BOSS_POINTS_STEP * u64::from(d.min(DANGER_MAX))
}

/// A zone boss's cap steps for a build of rank `rank`, from the zone's
/// `base` ([`ARMOR_MIN_STEPS`] or [`ARMOR_MIN_EARLY`]):
/// [`ARMOR_RANK_STEP`] fewer for each rank past [`ARMOR_RANK_FREE`],
/// never under [`ARMOR_FLOOR_STEPS`]. (CADET scales the result, floor
/// and all, by [`CADET_ARMOR`].)
pub fn armour_steps_for(base: u32, rank: u32) -> u32 {
    let over = rank.saturating_sub(ARMOR_RANK_FREE);
    base.saturating_sub(ARMOR_RANK_STEP.saturating_mul(over))
        .max(ARMOR_FLOOR_STEPS)
}

/// The share of `boss` the pilot destroyed, in tenths rounded down
/// (0 to 10): the hit points it lost less those its timed-out phases
/// shed ([`Boss::shed`]), over its whole.
pub fn escape_share(boss: &Boss) -> u8 {
    let lost = boss.max_hp.saturating_sub(boss.hp);
    let dealt = u64::from(lost.saturating_sub(boss.shed));
    (dealt * 10 / u64::from(boss.max_hp.max(1))).min(10) as u8
}

/// A zone boss's time bonus for a fight of `steps` against its par of
/// `par` steps, before the depth multiplier: [`BOSS_TIME_POINTS`] for
/// each whole second under par, none at or over it.
pub fn time_bonus_for(par: u32, steps: u32) -> u64 {
    u64::from(par.saturating_sub(steps) / 60) * BOSS_TIME_POINTS
}

/// Bullets in a boss's ring.
pub fn ring_count(d: u32) -> u32 {
    RING_COUNTS[level(d)]
}

/// The levels combat time adds to a sector's base: `RISE_MAX` over the
/// run (`run` steps of combat) and `SURGE_MAX` within the sector
/// (`sector` steps), before any easing.
pub fn ramp(run: u32, sector: u32) -> f32 {
    let run = run as f32;
    let rise = RISE_MAX * run / (run + RISE_HALF);
    let surge = (sector as f32 / SURGE_STEPS).min(SURGE_MAX);
    rise + surge
}

/// Where the elite roll of enemy `id` falls in `0..1`: a hash of the
/// run's seed and the id, like [`scrap_roll`], so it draws from no
/// generator.
pub fn promote_roll(seed: u64, id: u32) -> f32 {
    scrap_roll(seed ^ PROMOTE_SALT, id)
}

/// Where the spite roll of enemy `id` falls in `0..1`: a hash of the
/// course's seed and the id, like [`promote_roll`], so lap 1's scripts
/// and its generator stay as they were.
pub fn spite_roll(seed: u64, id: u32) -> f32 {
    scrap_roll(seed ^ SPITE_SALT, id)
}

/// The boss of `stage`: the core on stage 1, then a pick by the seed,
/// never the kind of the stage before. It draws from a plan generator of
/// its own per stage ([`stages::plan_rng`], salted apart from the
/// script's), so it depends on the seed and the stage alone.
pub fn boss_kind(seed: u64, stage: u32) -> BossKind {
    let mut kind = BossKind::Core;
    for stage in 2..=stage {
        let mut rng = stages::plan_rng(seed ^ BOSS_SALT, stage);
        let others: Vec<BossKind> = BossKind::ALL.into_iter().filter(|&k| k != kind).collect();
        kind = others[rng.usize(..others.len())];
    }
    kind
}

/// The attacks a warden of zone `zone` draws from: FAN and STREAM, with
/// RING and SWEEP from zone 3 and darts from zone 5 (round sixteen,
/// 2.6).
pub fn warden_attacks(zone: u32) -> &'static [Attack] {
    const ALL: [Attack; 5] = [
        Attack::Fan,
        Attack::Stream,
        Attack::Ring,
        Attack::Sweep,
        Attack::Spawn,
    ];
    match zone {
        ..=2 => &ALL[..2],
        3 | 4 => &ALL[..4],
        _ => &ALL,
    }
}

/// The warden ending leg `stage` (in zone `zone`) of run `seed`: its
/// hull and its one attack, from a generator of its own per leg.
pub fn warden_of(seed: u64, stage: u32, zone: u32) -> (Warden, Attack) {
    let mut rng = stages::plan_rng(seed ^ WARDEN_SALT, stage);
    let hull = [Warden::Skiff, Warden::Picket][rng.usize(..2)];
    let attacks = warden_attacks(zone);
    (hull, attacks[rng.usize(..attacks.len())])
}

/// A rectangle by its top-left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl FRect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    /// A `w` x `h` rectangle centred on `(x, y)`.
    pub fn centred((x, y): (f32, f32), w: f32, h: f32) -> Self {
        Self::new(x - w / 2.0, y - h / 2.0, w, h)
    }

    pub fn overlaps(&self, other: &FRect) -> bool {
        self.x < other.x + other.w
            && other.x < self.x + self.w
            && self.y < other.y + other.h
            && other.y < self.y + self.h
    }

    /// Whether a circle of radius `r` round `(x, y)` touches it.
    pub fn touches_circle(&self, (x, y): (f32, f32), r: f32) -> bool {
        let nx = x.clamp(self.x, self.x + self.w);
        let ny = y.clamp(self.y, self.y + self.h);
        (x - nx).powi(2) + (y - ny).powi(2) < r * r
    }
}

fn distance(a: (f32, f32), b: (f32, f32)) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// The gun the ship holds: one of three families, each at a level from
/// 0 to `MAX_LEVEL`. A gun pod of another family swaps the gun and keeps
/// the level; a lost ship keeps its family.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Family {
    /// The fan: straight shots fanned out, the gun a run starts with.
    Fan,
    /// The ray: long fast bolts straight up that pierce and pass plating.
    Ray,
    /// The hound: slower darts that turn towards the nearest target.
    Hound,
}

impl Family {
    pub const ALL: [Family; 3] = [Family::Fan, Family::Ray, Family::Hound];

    /// The pod letter: 'F', 'R', 'H'.
    pub fn letter(self) -> char {
        match self {
            Family::Fan => 'F',
            Family::Ray => 'R',
            Family::Hound => 'H',
        }
    }

    /// The name shown in the callout and the pause: "FAN", "RAY", "HOUND".
    pub fn name(self) -> &'static str {
        match self {
            Family::Fan => "FAN",
            Family::Ray => "RAY",
            Family::Hound => "HOUND",
        }
    }

    /// The gun this family makes at `level` from the items' `stats`: its
    /// factors apply after the items' sums and clamps.
    pub fn gun(self, stats: &Stats, level: u32) -> Stats {
        let mut gun = *stats;
        match self {
            Family::Fan => {}
            Family::Ray => {
                gun.damage = stats.damage * RAY_DAMAGE / 10;
                gun.mods.pierce += RAY_PIERCE;
                gun.mods.keen = true;
                gun.shot_speed = (stats.shot_speed * RAY_SPEED).min(items::SHOT_SPEED_MAX);
                gun.shot_h = (stats.shot_h * RAY_LENGTH).min(items::SHOT_H_MAX);
            }
            Family::Hound => {
                let (share, homing) = if level == 0 {
                    (HOUND_LONE_DAMAGE, HOUND_LONE_HOMING)
                } else {
                    (HOUND_DAMAGE, HOUND_HOMING)
                };
                gun.damage = (stats.damage * share / 10).max(1);
                gun.mods.homing = stats.mods.homing.max(homing).min(items::HOMING_MAX);
                gun.shot_speed = (stats.shot_speed * HOUND_SPEED).max(items::SHOT_SPEED_MIN);
            }
        }
        gun
    }

    /// The volley at `level`: each shot's offset from the ship's x at
    /// the nose and its sideways speed.
    pub fn volley(self, level: u32) -> Vec<(f32, f32)> {
        match (self, level) {
            (Family::Fan, _) => {
                let n = level as i32;
                (-n..=n)
                    .map(|k| (k as f32 * FAN_GAP, k as f32 * SPREAD_DX))
                    .collect()
            }
            (_, 0) => vec![(0.0, 0.0)],
            (Family::Ray, _) => vec![(-RAY_GAP / 2.0, 0.0), (RAY_GAP / 2.0, 0.0)],
            (Family::Hound, _) => vec![
                (-HOUND_GAP / 2.0, -HOUND_SPREAD),
                (HOUND_GAP / 2.0, HOUND_SPREAD),
            ],
        }
    }

    /// What its volley sounds like.
    pub fn sound(self) -> Sound {
        match self {
            Family::Fan => Sound::Shot,
            Family::Ray => Sound::Ray,
            Family::Hound => Sound::Hound,
        }
    }
}

/// What a marked enemy drops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pickup {
    /// A gun pod of a family: one more level, up to `MAX_LEVEL`.
    Gun(Family),
    /// Absorbs one hit.
    Shield,
    /// One more bomb, up to `MAX_BOMBS`.
    Bomb,
    /// One more scrap, up to `SCRAP_MAX`.
    Scrap,
}

/// The kinds of enemy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A small fighter flying in straight lines.
    Dart,
    /// A fighter crossing from a side with a dip.
    Sweeper,
    /// A heavy plane that hovers and fires volleys.
    Gunship,
    /// A gun built into a station's hull, carried down by the scroll.
    Turret,
    /// An unarmed cargo ship: scrap and an item pod when shot down.
    Freighter,
    /// A slow craft crossing high up and leaving mines behind it.
    Layer,
    /// A small drone coming down and steering towards the ship.
    Hunter,
    /// A diver that fires one aimed stack of three bullets (round
    /// sixteen, from zone `stages::STACKER_ZONE`).
    Stacker,
    /// A plated crosser that drops walls of bullets with one gap
    /// (round sixteen, from zone `stages::WALLER_ZONE`).
    Waller,
}

impl Kind {
    /// The hit box (and sprite) size.
    pub fn size(self) -> (f32, f32) {
        match self {
            Kind::Dart | Kind::Sweeper => (14.0, 12.0),
            Kind::Gunship => (28.0, 20.0),
            Kind::Turret => (16.0, 16.0),
            Kind::Freighter => (32.0, 20.0),
            Kind::Layer => (16.0, 14.0),
            Kind::Hunter => (12.0, 12.0),
            Kind::Stacker => (16.0, 16.0),
            Kind::Waller => (32.0, 16.0),
        }
    }

    /// Hit points, in tenths (`HP_UNIT`).
    pub fn hp(self) -> u32 {
        HP_UNIT
            * match self {
                Kind::Dart | Kind::Sweeper => 1,
                Kind::Gunship => 8,
                Kind::Turret | Kind::Layer => 3,
                Kind::Freighter => 12,
                Kind::Hunter => 2,
                Kind::Stacker => 3,
                Kind::Waller => 12,
            }
    }

    pub fn points(self) -> u64 {
        match self {
            Kind::Dart => 100,
            Kind::Sweeper => 150,
            Kind::Gunship => 600,
            Kind::Turret => 300,
            Kind::Freighter => 800,
            Kind::Layer => 400,
            Kind::Hunter => 200,
            Kind::Stacker => 300,
            Kind::Waller => 800,
        }
    }

    /// Ground targets cannot run into the ship.
    pub fn on_ground(self) -> bool {
        self == Kind::Turret
    }

    /// A heavy: plated from sector `PLATE_FROM` at full pace
    /// ([`Field::is_plated`]).
    pub fn plated(self) -> bool {
        matches!(
            self,
            Kind::Gunship | Kind::Turret | Kind::Layer | Kind::Freighter | Kind::Waller
        )
    }
}

/// How an enemy moves, from where it came in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Path {
    /// Straight on.
    Line { vx: f32, vy: f32 },
    /// Across the field at `vx`, dipping `dip` px down and back up.
    Sweep { vx: f32, dip: f32 },
    /// Down at `vy` to `stop`, still for `wait` steps, then back up.
    Hover { vy: f32, stop: f32, wait: f32 },
    /// Down at `vy`, turning towards the ship at most `max_vx` a step. Only
    /// `y` follows from the time; the field moves `x` step by step.
    Chase { vy: f32, max_vx: f32 },
}

/// What makes an elite, the last enemy of some waves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Elite {
    /// `ELITE_HP_MUL` times the hit points.
    Armoured,
    /// A ward of `ELITE_WARD` that takes damage first.
    Shielded,
    /// One more bullet in each volley, and darts and sweepers fire on any
    /// stage.
    Gunner,
}

/// Steps a sweep takes to cross the field from `ENTRY` off one side to
/// `ENTRY` off the other.
fn sweep_span(vx: f32) -> f32 {
    (WIDTH + 2.0 * ENTRY) / vx.abs()
}

impl Path {
    /// Where it is `t` steps after leaving `origin`.
    pub fn at(self, (x, y): (f32, f32), t: f32) -> (f32, f32) {
        match self {
            Path::Line { vx, vy } => (x + vx * t, y + vy * t),
            Path::Sweep { vx, dip } => {
                let progress = (t / sweep_span(vx)).min(1.0);
                (x + vx * t, y + dip * (PI * progress).sin())
            }
            Path::Chase { vy, .. } => (x, y + vy * t),
            Path::Hover { vy, stop, wait } => {
                let down = (stop - y) / vy;
                if t <= down {
                    (x, y + vy * t)
                } else if t <= down + wait {
                    (x, stop)
                } else {
                    (x, stop - vy * (t - down - wait))
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Enemy {
    /// Tells it apart, so a piercing shot hits it only once (0 for one
    /// put on the field by hand).
    pub id: u32,
    pub kind: Kind,
    pub x: f32,
    pub y: f32,
    pub hp: u32,
    /// Steps of its path flown, whole (fewer than steps since it came in
    /// while dilated).
    pub age: u32,
    /// Steps of its path flown.
    time: f32,
    /// Whether `age` moved on in the last step (guns count only then).
    ticked: bool,
    origin: (f32, f32),
    path: Path,
    /// Marked: drops this when shot down.
    pub carries: Option<Pickup>,
    pub elite: Option<Elite>,
    /// A shielded elite's ward left, in tenths: it takes damage first.
    pub ward: u32,
    /// A hunter's sideways speed this step.
    vx: f32,
    /// Launched by a boss: it drops nothing, not even scrap.
    minion: bool,
    /// The wave it came in with (0: none, or a wave of one): shoot the
    /// whole wave down for a wipe award ([`Field::take_wipes`]).
    pub wave: u32,
    /// Comes in after its group's leader, in single file (a column's,
    /// a sweep's, a layer line's or a hunter pack's later ones): never
    /// quick.
    pub follower: bool,
    /// Launched by an overloaded final: it scores nothing.
    worthless: bool,
    /// A lap 1 spite enemy ([`SPITE_SHARES`]): it fires revenge as it
    /// dies.
    pub spite: bool,
    fire_timer: u32,
    /// Steps it still flashes after a hit.
    pub flash: u32,
    /// Steps it still burns.
    pub burn: u32,
    /// A WALLER's coming wall: its gap's centre once fixed
    /// (`WALL_LEAD` steps ahead).
    pub gap: Option<f32>,
    /// A sweeper that has re-formed once (REGROUP).
    pub regrouped: bool,
}

impl Enemy {
    fn new(kind: Kind, origin: (f32, f32), path: Path) -> Self {
        Self {
            id: 0,
            kind,
            x: origin.0,
            y: origin.1,
            hp: kind.hp(),
            age: 0,
            time: 0.0,
            ticked: true,
            origin,
            path,
            carries: None,
            elite: None,
            ward: 0,
            vx: 0.0,
            minion: false,
            wave: 0,
            follower: false,
            worthless: false,
            spite: false,
            fire_timer: 0,
            flash: 0,
            burn: 0,
            gap: None,
            regrouped: false,
        }
    }

    /// A STACKER about to fire: true while it holds at `STACK_Y` with
    /// its stack still to come (its nose glows).
    pub fn stack_lead(&self) -> bool {
        self.stack_left().is_some()
    }

    /// A glowing STACKER's steps before its stack fires (`None` before it
    /// holds at `STACK_Y` and once it has fired).
    pub fn stack_left(&self) -> Option<u32> {
        (self.kind == Kind::Stacker && self.hovering() && self.fire_timer > 0)
            .then_some(self.fire_timer)
    }

    /// Make it an elite.
    fn promote(&mut self, elite: Elite) {
        self.elite = Some(elite);
        match elite {
            Elite::Armoured => self.hp *= ELITE_HP_MUL,
            Elite::Shielded => self.ward = ELITE_WARD,
            Elite::Gunner => {}
        }
    }

    /// Move to path time `time`, `part` of a step (times its rate) on
    /// from the last place: a hunter's `x` moves by its turn, the rest
    /// follow their paths.
    fn advance(&mut self, time: f32, part: f32) {
        let (x, y) = self.path.at(self.origin, time);
        self.x = match self.path {
            Path::Chase { .. } => self.x + self.vx * part,
            _ => x,
        };
        self.y = y;
    }

    pub fn rect(&self) -> FRect {
        let (w, h) = self.kind.size();
        FRect::centred((self.x, self.y), w, h)
    }

    /// Whether it can fire revenge as it dies: a flier (not a ground
    /// gun, a freighter or a boss's minion).
    pub fn avenges(&self) -> bool {
        !self.kind.on_ground() && self.kind != Kind::Freighter && !self.minion
    }

    /// Whether any of it is on the field.
    pub fn on_screen(&self) -> bool {
        self.rect().overlaps(&FRect::new(0.0, 0.0, WIDTH, HEIGHT))
    }

    /// Stopped at its height, between coming down and going back up.
    fn hovering(&self) -> bool {
        match self.path {
            Path::Hover { vy, stop, wait } => {
                let down = (stop - self.origin.1) / vy;
                let t = self.time;
                t > down && t <= down + wait
            }
            _ => false,
        }
    }

    /// REGROUP: a sweeper gone off a side for the first time re-forms
    /// just off it at `REGROUP_Y` and sweeps back across.
    fn regroup(&mut self) {
        let Path::Sweep { vx, dip } = self.path else {
            return;
        };
        let off_side = self.x < 0.0 || self.x > WIDTH;
        if self.kind != Kind::Sweeper || self.regrouped || !self.gone() || !off_side {
            return;
        }
        let x = if vx > 0.0 { WIDTH + ENTRY } else { -ENTRY };
        self.regrouped = true;
        self.origin = (x, REGROUP_Y);
        self.path = Path::Sweep { vx: -vx, dip };
        (self.x, self.y) = self.origin;
        self.time = 0.0;
        self.age = 0;
        self.ticked = false;
    }

    /// Off the field and never coming back.
    fn gone(&self) -> bool {
        let margin = 40.0;
        self.y > HEIGHT + margin
            || self.y < -margin - ENTRY
            || self.x < -margin
            || self.x > WIDTH + margin
    }
}

/// A shot from the ship, by its centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub x: f32,
    pub y: f32,
    /// Its speed on each axis (a FAN's shots fan out, seeking ones turn).
    pub vx: f32,
    pub vy: f32,
    /// Its hit box.
    pub w: f32,
    pub h: f32,
    /// In tenths of a hit point.
    pub damage: u32,
    pub mods: ShotMods,
    /// The enemy (or `BOSS_ID`) it last hit, which it passes through.
    pub last_hit: Option<u32>,
    /// The gun family that fired it (`None` for wing, drone and
    /// fragment shots).
    pub from: Option<Family>,
    /// Steps of a HOUND dart's seek left (`HOUND_SEEK_STEPS` when fired
    /// from the `QUICK_LINE` or above, `HOUND_SEEK_LOW` from below it;
    /// its shards keep what is left), 0 on every other shot.
    pub seek: u32,
}

impl Shot {
    /// A shot from the gun `stats` make, at `at`, going up with sideways
    /// speed `vx`.
    pub fn fired(stats: &Stats, at: (f32, f32), vx: f32) -> Self {
        Self {
            x: at.0,
            y: at.1,
            vx,
            vy: -stats.shot_speed,
            w: stats.shot_w,
            h: stats.shot_h,
            damage: stats.damage,
            mods: stats.mods,
            last_hit: None,
            from: None,
            seek: 0,
        }
    }

    /// A HOUND dart still seeking (`seek > 0`); false for other shots.
    pub fn seeking(&self) -> bool {
        self.seek > 0
    }

    pub fn rect(&self) -> FRect {
        FRect::centred((self.x, self.y), self.w, self.h)
    }

    /// The gun family that fired it, for its look: `None` for wing,
    /// drone and fragment shots.
    pub fn family(&self) -> Option<Family> {
        self.from
    }

    /// The fragments it bursts into after hitting `hit`: half its size and
    /// damage, turned `SPLIT_ANGLE` either way, with its other behaviours
    /// (a seeking shot throws seeking shards) but no further burst. A
    /// RAY bolt's shards keep neither its pierce nor its plating pass.
    pub fn fragments(&self, hit: u32) -> Vec<Shot> {
        let keen = self.mods.keen;
        let speed = self.vx.hypot(self.vy);
        let heading = self.vy.atan2(self.vx);
        (0..self.mods.split)
            .map(|k| {
                let side = if k % 2 == 0 { -1.0 } else { 1.0 };
                let angle = heading + side * (k / 2 + 1) as f32 * SPLIT_ANGLE;
                Shot {
                    vx: speed * angle.cos(),
                    vy: speed * angle.sin(),
                    w: (self.w / 2.0).max(items::SHOT_W_MIN),
                    h: (self.h / 2.0).max(items::SHOT_H_MIN),
                    damage: (self.damage / 2).max(1),
                    mods: ShotMods {
                        split: 0,
                        pierce: if keen { 0 } else { self.mods.pierce },
                        keen: false,
                        ..self.mods
                    },
                    last_hit: Some(hit),
                    from: None,
                    ..*self
                }
            })
            .collect()
    }
}

/// An enemy bullet, or a mine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bullet {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    /// A mine's steps left (`None` for a bullet, which lasts until it
    /// leaves the field).
    pub ttl: Option<u32>,
    /// Fired by a dying enemy ([`REVENGE_ZONE`], [`SPITE_SHARES`]).
    pub revenge: bool,
}

/// A falling item.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drop {
    pub item: Pickup,
    pub x: f32,
    pub y: f32,
}

/// A burst where something blew up, shown for `POP_STEPS`, with the
/// points it scored.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pop {
    pub x: f32,
    pub y: f32,
    pub steps: u32,
    /// A gunship, a boss or the ship.
    pub big: bool,
    /// The points scored (0 for none), at the chain's multiplier `mul`
    /// (0 for none), and whether the kill was quick.
    pub points: u64,
    pub mul: u32,
    pub quick: bool,
    /// A ship earned with the stock full ([`FULL_STOCK_POINTS`]).
    pub full: bool,
}

/// The kill chain ([`CHAIN_STEPS`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Chain {
    /// Kills in a row.
    pub links: u32,
    /// Steps left before it breaks.
    pub gauge: u32,
    /// The run's longest chain.
    pub best: u32,
}

impl Chain {
    /// The tier reached, 0 (none) to 3 (the top).
    pub fn tier(&self) -> usize {
        CHAIN_TIERS.iter().filter(|&&t| self.links >= t).count()
    }

    /// The multiplier on kill points at its tier ([`CHAIN_MULS`]).
    pub fn mul(&self) -> u32 {
        CHAIN_MULS[self.tier()]
    }

    /// The links a drop of one tier leaves: the floor of the tier below
    /// (x5 to 20, x3 to 8, x2 and x1 to none).
    pub fn floor_below(&self) -> u32 {
        match self.tier() {
            0 | 1 => 0,
            tier => CHAIN_TIERS[tier - 2],
        }
    }

    /// Add `links`, filling the gauge if `refill`.
    fn add(&mut self, links: u32, refill: bool) {
        self.links += links;
        self.best = self.best.max(self.links);
        if refill {
            self.gauge = CHAIN_STEPS;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ship {
    pub x: f32,
    pub y: f32,
    /// The gun's level, 0 (one shot) to `MAX_LEVEL`.
    pub level: u32,
    /// The gun's family ([`Family::Fan`] at a run's start).
    pub family: Family,
    pub shield: bool,
    /// Steps it still blinks and cannot be hit.
    pub invulnerable: u32,
    /// Steps until the next ship comes in (0 while in play).
    pub respawn: u32,
}

impl Ship {
    pub fn pos(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    pub fn in_play(&self) -> bool {
        self.respawn == 0
    }
}

/// A boss's attacks, two per kind (three in its second form, from zone
/// [`SECOND_FORM_ZONE`]), taken in turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attack {
    /// Fans of bullets with even gaps.
    Fan,
    /// Streams of bullets aimed at the ship.
    Stream,
    /// Rings of bullets all round, every other one turned half a gap.
    Ring,
    /// A line of bullets swinging from one side to the other.
    Sweep,
    /// Darts launched from its sides.
    Spawn,
}

impl Attack {
    /// Its name on the phase plate (`PHASE 2: STREAM`).
    pub fn name(self) -> &'static str {
        match self {
            Attack::Fan => "FAN",
            Attack::Stream => "STREAM",
            Attack::Ring => "RING",
            Attack::Sweep => "SWEEP",
            Attack::Spawn => "DARTS",
        }
    }
}

/// A warden: the small boss ending a fight leg (round sixteen, 2.2),
/// one part, one attack, one phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Warden {
    /// A low hull with a chin socket.
    Skiff,
    /// A tall hull with a crown socket.
    Picket,
}

impl Warden {
    /// The hit box (and sprite) size.
    pub fn size(self) -> (f32, f32) {
        match self {
            Warden::Skiff => (40.0, 20.0),
            Warden::Picket => (32.0, 28.0),
        }
    }
}

/// A champion zone boss's tint, lit by the boss challenge beacon
/// (round sixteen, 2.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tint {
    /// Its attacks a danger level harder.
    Ember,
    /// Shorter gaps between its volleys.
    Quick,
    /// More hit points, its cap scaled too.
    Gilt,
}

impl Tint {
    pub const ALL: [Tint; 3] = [Tint::Ember, Tint::Quick, Tint::Gilt];

    /// The champion tint of zone `zone` in run `seed`: one of three, from
    /// a generator of the zone alone, so the map and the gate can show
    /// it before the beacon is flown.
    pub fn of(seed: u64, zone: u32) -> Tint {
        let mut rng = Rng::with_seed(seed ^ TINT_SALT ^ u64::from(zone).wrapping_mul(0x9E37_79B9));
        Tint::ALL[rng.usize(..Tint::ALL.len())]
    }

    /// Its name on the champion plate: at most 5 characters.
    pub fn name(self) -> &'static str {
        match self {
            Tint::Ember => "EMBER",
            Tint::Quick => "QUICK",
            Tint::Gilt => "GILT",
        }
    }

    /// What it changes, for the plate or the map: at most 20 characters.
    pub fn about(self) -> &'static str {
        match self {
            Tint::Ember => "HOTTER ATTACKS",
            Tint::Quick => "FASTER VOLLEYS",
            Tint::Gilt => "HALF AGAIN THE HULL",
        }
    }
}

/// A boss phase that ended, drained by [`Field::take_phases`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PhaseEnd {
    /// The phase that ended, 1 first.
    pub phase: u8,
    /// Its clock ran out before its line was crossed.
    pub timed_out: bool,
    /// Cleared with no hit on the ship and no bomb.
    pub no_hit: bool,
    /// What NO-HIT paid (0 for none), and where to pop it.
    pub bonus: u64,
    pub x: f32,
    pub y: f32,
}

/// A boss fight that ended, drained by [`Field::take_boss_ends`]: for
/// the tally and the pops (round seventeen, 2.1 and 2.2).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BossEnd {
    /// It fell, or it got away on its clock.
    pub fell: bool,
    pub escaped: bool,
    /// Steps from its arrival to its end.
    pub steps: u32,
    /// What its time under par ([`BOSS_TIME_POINTS`]) and its NO-HIT
    /// paid: a zone boss's whole fight ([`NO_HIT_POINTS`]), a warden's
    /// one phase ([`WARDEN_NO_HIT`]). Both 0 for an escape.
    pub time_bonus: u64,
    pub no_hit_bonus: u64,
    /// The share of it the pilot destroyed, in tenths rounded down: 10
    /// for a fall; for an escape the damage dealt, hit points shed by
    /// timed-out phases ([`Boss::shed`]) left out.
    pub share_tenths: u8,
    /// Its own points and scrap paid: a fall's points at the chain's
    /// multiplier and its scrap drops; an escape's `share_tenths` of
    /// [`boss_points`] and of the scrap, banked at once.
    pub points: u64,
    pub scrap: u32,
    /// Where it ended.
    pub x: f32,
    pub y: f32,
}

/// The kinds of boss.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossKind {
    /// An armoured station core: fans and streams.
    Core,
    /// A wide carrier: rings and darts.
    Carrier,
    /// A tall gun platform: sweeps and streams.
    Lancer,
}

impl BossKind {
    pub const ALL: [BossKind; 3] = [BossKind::Core, BossKind::Carrier, BossKind::Lancer];

    /// The hit box (and sprite) size.
    pub fn size(self) -> (f32, f32) {
        match self {
            BossKind::Core => (BOSS_W, BOSS_H),
            BossKind::Carrier => (72.0, 28.0),
            BossKind::Lancer => (48.0, 40.0),
        }
    }

    /// Its name over the health bar in zone `zone`: ` II` for its
    /// second form, from [`SECOND_FORM_ZONE`].
    pub fn label(self, zone: u32) -> &'static str {
        match (self, zone >= SECOND_FORM_ZONE) {
            (BossKind::Core, false) => "CORE",
            (BossKind::Carrier, false) => "CARRIER",
            (BossKind::Lancer, false) => "LANCER",
            (BossKind::Core, true) => "CORE II",
            (BossKind::Carrier, true) => "CARRIER II",
            (BossKind::Lancer, true) => "LANCER II",
        }
    }

    /// Its attacks in zone `zone`, the first first: two, and a third
    /// borrowed from its kin in its second form (no new bullet patterns,
    /// only new company).
    pub fn attacks(self, zone: u32) -> &'static [Attack] {
        const CORE: [Attack; 3] = [Attack::Fan, Attack::Stream, Attack::Ring];
        const CARRIER: [Attack; 3] = [Attack::Ring, Attack::Spawn, Attack::Sweep];
        const LANCER: [Attack; 3] = [Attack::Sweep, Attack::Stream, Attack::Fan];
        let all: &'static [Attack; 3] = match self {
            BossKind::Core => &CORE,
            BossKind::Carrier => &CARRIER,
            BossKind::Lancer => &LANCER,
        };
        if zone >= SECOND_FORM_ZONE {
            all
        } else {
            &all[..2]
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Boss {
    pub kind: BossKind,
    /// The zone it was met in: from `SECOND_FORM_ZONE`, its second form.
    pub zone: u32,
    pub x: f32,
    pub y: f32,
    pub hp: u32,
    pub max_hp: u32,
    pub attack: Attack,
    /// Steps since it reached its height (0 while coming down).
    pub sway: u32,
    attack_left: u32,
    volley_timer: u32,
    volleys: u32,
    stream_left: u32,
    stream_timer: u32,
    /// Steps it still flashes after a hit.
    pub flash: u32,
    /// Steps it still burns.
    pub burn: u32,
    /// Escaping: it climbs away, firing nothing, out of reach.
    pub leaving: bool,
    /// The phase in play, 1 first ([`Boss::phases`]).
    pub phase: u8,
    /// Steps of the phase break left (no fire, bullets cleared).
    pub breaking: u32,
    /// The last hit's point, as an offset from its centre in px: held
    /// while it flashes (`flash`), moved by the next hit that has one.
    pub struck: Option<(i16, i16)>,
    /// Steps since a hit the damage cap took some of (`u32::MAX`:
    /// none yet).
    pub armoured: u32,
    /// Damage the cap took off hits this fight, in tenths (for the
    /// probes).
    pub capped: u32,
    /// A warden (a fight leg's small boss), or a full boss.
    pub warden: Option<Warden>,
    /// A champion's tint, or none.
    pub champion: Option<Tint>,
    /// Its phases ([`Boss::phases`]).
    phase_count: u8,
    /// Each phase's clock, in steps at its height ([`PHASE_STEPS`],
    /// [`WARDEN_TIMEOUT`], or [`BOSS_TIMEOUT`] for a plain boss).
    phase_limit: u32,
    /// `sway` when this phase's clock started (after its break).
    phase_start: u32,
    /// The ship was hit or a bomb dropped this phase: no NO-HIT.
    spoiled: bool,
    /// Phases cleared with NO-HIT so far, and what they paid (round
    /// seventeen: only a warden's phase pays).
    clean: u8,
    paid: u64,
    /// The cap's refill: steps of `max_hp` it takes to refill a whole
    /// `max_hp` (0: no cap, a plain boss).
    armor_steps: u32,
    /// The armour budget, in tenths times `armor_steps`.
    budget: u64,
    /// Steps since the last `Sound::Armour`.
    armour_sound: u32,
    /// Hit points removed by phases that ran out their clocks (not by
    /// the pilot): left out of an escape's share.
    pub shed: u32,
    /// No hit on the ship (shield hits count) and no bomb since it
    /// reached its height ([`Boss::no_hit_lit`]).
    lit: bool,
    /// Its par for the time bonus, in steps ([`Boss::par_steps`]).
    par: u32,
}

/// As derived, except that the round sixteen fields show only once they
/// leave a plain full boss's values: a boss of today's rules prints as
/// it did, so `full_pace_is_unchanged`'s hash of the fights still pins
/// the play.
impl std::fmt::Debug for Boss {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut out = f.debug_struct("Boss");
        out.field("kind", &self.kind)
            .field("zone", &self.zone)
            .field("x", &self.x)
            .field("y", &self.y)
            .field("hp", &self.hp)
            .field("max_hp", &self.max_hp)
            .field("attack", &self.attack)
            .field("sway", &self.sway)
            .field("attack_left", &self.attack_left)
            .field("volley_timer", &self.volley_timer)
            .field("volleys", &self.volleys)
            .field("stream_left", &self.stream_left)
            .field("stream_timer", &self.stream_timer)
            .field("flash", &self.flash)
            .field("burn", &self.burn)
            .field("leaving", &self.leaving);
        if self.phase != 1 {
            out.field("phase", &self.phase);
        }
        if self.breaking != 0 {
            out.field("breaking", &self.breaking);
        }
        if self.struck.is_some() {
            out.field("struck", &self.struck);
        }
        if self.armoured != u32::MAX {
            out.field("armoured", &self.armoured);
        }
        if self.capped != 0 {
            out.field("capped", &self.capped);
        }
        if self.warden.is_some() {
            out.field("warden", &self.warden);
        }
        if self.champion.is_some() {
            out.field("champion", &self.champion);
        }
        out.finish()
    }
}

impl Boss {
    /// A boss of `kind` for difficulty `d`, coming down from above.
    pub fn new(d: u32, kind: BossKind) -> Self {
        Self::in_zone(d, kind, 1)
    }

    /// A boss of `kind` for difficulty `d` met in zone `zone` (its second
    /// form from `SECOND_FORM_ZONE`).
    pub fn in_zone(d: u32, kind: BossKind, zone: u32) -> Self {
        let hp = boss_hp(d);
        Self {
            kind,
            zone,
            x: WIDTH / 2.0,
            y: -kind.size().1,
            hp,
            max_hp: hp,
            attack: kind.attacks(zone)[0],
            sway: 0,
            attack_left: ATTACK_STEPS,
            volley_timer: ATTACK_LEAD,
            volleys: 0,
            stream_left: 0,
            stream_timer: 0,
            flash: 0,
            burn: 0,
            leaving: false,
            phase: 1,
            breaking: 0,
            struck: None,
            armoured: u32::MAX,
            capped: 0,
            warden: None,
            champion: None,
            phase_count: 1,
            phase_limit: BOSS_TIMEOUT,
            phase_start: 0,
            spoiled: false,
            clean: 0,
            paid: 0,
            armor_steps: 0,
            budget: 0,
            armour_sound: ARMOUR_SOUND_GAP,
            shed: 0,
            lit: true,
            par: 0,
        }
    }

    /// The zone boss of zone `zone` (leg D): three phases, each with
    /// its clock, and the damage cap ([`ARMOR_MIN_STEPS`]).
    pub fn zone_boss(d: u32, kind: BossKind, zone: u32) -> Self {
        let mut boss = Self::in_zone(d, kind, zone);
        boss.phase_count = PHASES;
        boss.phase_limit = PHASE_STEPS;
        boss.armor_steps = if zone <= ARMOR_EARLY_UNTIL {
            ARMOR_MIN_EARLY
        } else {
            ARMOR_MIN_STEPS
        };
        boss.par = boss.armor_steps;
        boss.budget = boss.budget_max();
        boss
    }

    /// A warden of a fight leg in zone `zone`: drawn as `kind`'s hull
    /// with one part, firing `attack` alone, one phase on
    /// [`WARDEN_TIMEOUT`], capped at [`WARDEN_ARMOR_STEPS`]. Its hit
    /// points are [`WARDEN_HP_SHARE`] of [`boss_hp`].
    pub fn warden(d: u32, kind: BossKind, zone: u32, (warden, attack): (Warden, Attack)) -> Self {
        let mut boss = Self::in_zone(d, kind, zone);
        boss.warden = Some(warden);
        boss.y = -warden.size().1;
        boss.attack = attack;
        boss.phase_limit = WARDEN_TIMEOUT;
        boss.armor_steps = WARDEN_ARMOR_STEPS;
        boss.set_hp((boss.hp * WARDEN_HP_SHARE.0 / WARDEN_HP_SHARE.1).max(1));
        boss
    }

    /// Set its hit points (whole and left) to `hp`, and fill its
    /// armour budget to match.
    fn set_hp(&mut self, hp: u32) {
        self.hp = hp;
        self.max_hp = hp;
        self.budget = self.budget_max();
    }

    /// The fullest its armour budget gets: `ARMOR_WINDOW` steps of
    /// refill.
    fn budget_max(&self) -> u64 {
        u64::from(self.max_hp) * u64::from(ARMOR_WINDOW)
    }

    /// A step of the cap's refill.
    fn refill(&mut self) {
        if self.armor_steps > 0 {
            self.budget = (self.budget + u64::from(self.max_hp)).min(self.budget_max());
        }
    }

    /// What a hit of `amount` deals under the cap, and what the cap
    /// takes off it: the budget first, then `ARMOR_FLOOR` of the rest
    /// (at least 1).
    fn armour(&mut self, amount: u32) -> (u32, u32) {
        if self.armor_steps == 0 || amount == 0 {
            return (amount, 0);
        }
        let cost = u64::from(self.armor_steps);
        let free = ((self.budget / cost) as u32).min(amount);
        self.budget -= u64::from(free) * cost;
        let rest = amount - free;
        if rest == 0 {
            return (amount, 0);
        }
        let floor = (rest * ARMOR_FLOOR.0 / ARMOR_FLOOR.1).max(1);
        (free + floor, rest - floor)
    }

    /// The hit points this phase ends at: its line, 0 on the last.
    pub fn phase_line(&self) -> u32 {
        let count = u64::from(self.phase_count);
        let left = count - u64::from(self.phase.min(self.phase_count));
        (u64::from(self.max_hp) * left / count) as u32
    }

    /// The phase its hit points put it in (for a boss whose hit points
    /// were set from outside the fight).
    fn phase_of_hp(&self) -> u8 {
        let mut phase = self.phase;
        while phase < self.phase_count {
            let left = u64::from(self.phase_count - phase);
            let line = u64::from(self.max_hp) * left / u64::from(self.phase_count);
            if u64::from(self.hp) > line {
                break;
            }
            phase += 1;
        }
        phase
    }

    /// Whether its attacks take turns ([`ATTACK_STEPS`] each): a plain
    /// boss's, and a first form's in its third phase.
    fn rotates(&self) -> bool {
        let attacks = self.kind.attacks(self.zone);
        if self.warden.is_some() {
            return false;
        }
        self.phase_count == 1 || usize::from(self.phase) > attacks.len()
    }

    /// Whether `attack` opens a part first (a tell): bays before darts,
    /// a second form's part before its third attack.
    fn posed(&self, attack: Attack) -> bool {
        let attacks = self.kind.attacks(self.zone);
        attack == Attack::Spawn || (attacks.len() > 2 && attack == attacks[2])
    }

    /// The hit box (and sprite) size: a warden's own hull, else its
    /// kind's.
    pub fn size(&self) -> (f32, f32) {
        self.warden.map_or(self.kind.size(), Warden::size)
    }

    pub fn rect(&self) -> FRect {
        let (w, h) = self.size();
        FRect::centred((self.x, self.y), w, h)
    }

    /// Its name over the health bar.
    pub fn label(&self) -> &'static str {
        self.kind.label(self.zone)
    }

    /// Still coming down (or escaping): it cannot be hit and does not
    /// fire.
    pub fn entering(&self) -> bool {
        self.y < BOSS_Y || self.leaving
    }

    /// Under `RAGE_HP` of its hit points: its volleys come `RAGE_BONUS`
    /// levels harder (and the music brings its final layer).
    pub fn raging(&self) -> bool {
        u64::from(self.hp) * u64::from(RAGE_HP.1) < u64::from(self.max_hp) * u64::from(RAGE_HP.0)
    }

    /// Steps until `attack` fires its first volley: 0 while it runs, or
    /// the rest of the attack now and `ATTACK_LEAD` when it comes next;
    /// `None` when it is not next (or the boss is coming or going).
    /// Read-only, for drawing a pose before it.
    pub fn steps_to(&self, attack: Attack) -> Option<u32> {
        if self.entering() {
            return None;
        }
        if self.breaking > 0 {
            return (self.attack == attack).then_some(self.breaking + ATTACK_LEAD);
        }
        if self.attack == attack {
            return Some(0);
        }
        if !self.rotates() {
            return None;
        }
        let attacks = self.kind.attacks(self.zone);
        let now = attacks.iter().position(|&a| a == self.attack)?;
        let next = attacks[(now + 1) % attacks.len()];
        (next == attack).then_some(self.attack_left + ATTACK_LEAD)
    }

    /// Its phases: [`PHASES`] for a zone boss, 1 for a warden (and a
    /// plain boss, whose attacks take turns).
    pub fn phases(&self) -> u8 {
        self.phase_count
    }

    /// Steps left on this phase's clock (at its end the phase sheds, or
    /// on the last the boss escapes); `None` while it comes down, leaves
    /// or breaks between phases.
    pub fn phase_left(&self) -> Option<u32> {
        if self.entering() || self.breaking > 0 {
            return None;
        }
        Some(self.phase_limit.saturating_sub(self.phase_steps()))
    }

    /// Steps this phase's clock has run (0 in its break).
    fn phase_steps(&self) -> u32 {
        self.sway.saturating_sub(self.phase_start)
    }

    /// The attack this phase fires: attack `phase` of its kind's in a
    /// zone boss's phases (a first form alternates both in its third,
    /// so it is the one in turn), a warden's one attack, a plain boss's
    /// attack in turn.
    pub fn phase_attack(&self) -> Attack {
        let attacks = self.kind.attacks(self.zone);
        match usize::from(self.phase) {
            k if self.phase_count > 1 && k <= attacks.len() => attacks[k - 1],
            _ => self.attack,
        }
    }

    /// NO-HIT phases cleared so far.
    pub fn phases_clean(&self) -> u8 {
        self.clean
    }

    /// Its cap's least fight time in steps, for the plate's `ARMOUR`
    /// (0 for a boss with no cap).
    pub fn armour_steps(&self) -> u32 {
        self.armor_steps
    }

    /// A zone boss's par for the time bonus, in steps: its zone's cap
    /// before the build ([`ARMOR_MIN_STEPS`], [`ARMOR_MIN_EARLY`];
    /// GILT's [`GILT_HP`] of it; CADET's [`CADET_ARMOR`] of it); 0 for a
    /// warden or a plain boss.
    pub fn par_steps(&self) -> u32 {
        self.par
    }

    /// The NO-HIT lamp: no hit on the ship (shield hits count) and no
    /// bomb since it reached its height.
    pub fn no_hit_lit(&self) -> bool {
        self.lit
    }

    /// Where its bullets come from.
    fn muzzle(&self) -> (f32, f32) {
        (self.x, self.y + self.size().1 / 2.0)
    }

    /// Make it a champion of `tint` (after its hit points are set): a
    /// GILT one has [`GILT_HP`] of them, its cap, phase clocks and
    /// overload guard scaled alike.
    pub fn crown(&mut self, tint: Tint) {
        self.champion = Some(tint);
        if tint == Tint::Gilt {
            let gilt = |n: u32| n * GILT_HP.0 / GILT_HP.1;
            self.armor_steps = gilt(self.armor_steps);
            self.par = gilt(self.par);
            self.phase_limit = gilt(self.phase_limit);
            self.set_hp(gilt(self.max_hp).max(1));
        }
    }

    /// The steps at its height after which a zone boss overloads:
    /// [`FINAL_OVERLOAD`], half again for a GILT champion.
    pub fn overload_at(&self) -> u32 {
        match self.champion {
            Some(Tint::Gilt) => FINAL_OVERLOAD * GILT_HP.0 / GILT_HP.1,
            _ => FINAL_OVERLOAD,
        }
    }

    /// Danger levels its attacks gain as a champion ([`EMBER_DANGER`]).
    fn tint_danger(&self) -> u32 {
        if self.champion == Some(Tint::Ember) {
            EMBER_DANGER
        } else {
            0
        }
    }

    /// The gap before its next volley: `gap`, or for a QUICK champion
    /// [`QUICK_GAP`] of it, never under `floor` (nor over `gap`).
    fn gap(&self, gap: u32, floor: u32) -> u32 {
        if self.champion == Some(Tint::Quick) {
            (gap * QUICK_GAP.0 / QUICK_GAP.1).max(floor.min(gap))
        } else {
            gap
        }
    }

    /// What a champion pays on top: [`CHAMPION_PAY`] times, else once.
    fn pay(&self) -> u32 {
        if self.champion.is_some() {
            CHAMPION_PAY
        } else {
            1
        }
    }
}

/// Where a stage is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leg {
    /// The script's waves.
    Waves,
    /// The warning before the boss, with the steps left.
    Warning(u32),
    Boss,
    /// The boss fell and left item pods: the stage goes on once one is
    /// taken, by the exit beacon, or `SALVAGE_STEPS` after the pods rest.
    Salvage,
    /// Picking the next leg on the map, with the steps shown.
    Route(u32),
    /// The pause after the boss falls (or the pick), with the steps left;
    /// the jump to the next sector at its end.
    Clear(u32),
    /// A dock with no enemies, with the steps left.
    Dock(u32),
    /// The zone boss has fallen: the ship waits at the gate
    /// ([`Field::gate`]) for a boon, then BANK or DIVE. Nothing is timed.
    Gate,
}

/// Things to hear, drained by [`Field::take_sounds`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    /// A volley of the FAN.
    Shot,
    /// A volley of the RAY.
    Ray,
    /// A volley of the HOUND.
    Hound,
    /// Plating ate some of a hit's damage.
    Clink,
    /// An enemy was hit but holds on.
    Hit,
    /// An enemy blew up.
    Explosion,
    /// An elite blew up (in place of `Explosion`).
    EliteDown,
    PowerUp,
    /// The shield took a hit.
    ShieldHit,
    Bomb,
    BossWarning,
    BossDown,
    /// The ship was lost.
    PlayerHit,
    ExtraLife,
    /// An item was taken from its pod.
    Item,
    /// The active went off.
    Active,
    /// The active is fully charged.
    Charged,
    /// Scrap was picked up.
    Scrap,
    /// The route cards open.
    Route,
    /// A route card was picked.
    Pick,
    /// The ship reached a gate.
    Gate,
    /// A gate's boon was taken.
    Boon,
    /// The run was banked.
    Bank,
    /// The ship dove on to the next zone.
    Dive,
    /// A fracture was taken at the gate.
    Fracture,
    /// The chain reached a tier: its multiplier (2, 3 or `CHAIN_MAX_MUL`).
    ChainUp(u32),
    /// A chain of `CHAIN_BREAK_SOUND` or more broke (a lost ship).
    ChainBreak,
    /// The chain dropped a tier: its multiplier now (1 to 3).
    ChainDrop(u32),
    /// The danger rose past its highest this leg, or a zone started a
    /// new late level ([`Field::late_level`]).
    DangerUp,
    /// The boss got away.
    BossEscaped,
    /// A boss crossed a phase line: the break before its next attack.
    PhaseBreak,
    /// A phase was cleared with no hit and no bomb.
    NoHit,
    /// The damage cap took some of a hit.
    Armour,
    /// A warden is coming.
    WardenWarning,
    /// A boss's tell: a bay or the core opens.
    Tell,
    /// Two held pieces formed a synergy.
    Synergy,
    /// The NO-HIT lamp went out: the first hit or bomb of a zone boss
    /// fight (round seventeen).
    NoHitLost,
    /// The tally counts the time bonus (once).
    TimeBonus,
    /// A SURGE is coming ([`surge`]).
    Surge,
    /// A SURGE ended and paid its pot.
    SurgeEnd,
}

/// What a sector's fallen boss paid on top of its own points, credited at
/// once (the count-up is only drawing).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    /// The run's leg number (zone 3 leg C is 11).
    pub sector: u32,
    /// The boss's own points, times the chain.
    pub boss: u64,
    /// NO MISS and NO BOMB (0 for none).
    pub no_miss: u64,
    pub no_bomb: u64,
    /// The chain when the boss fell (its own links counted), its
    /// multiplier then, and what it paid ([`CHAIN_TALLY_POINTS`]).
    pub chain: u32,
    pub chain_mul: u32,
    pub chain_bonus: u64,
    /// Steps from the boss's arrival to its fall (or its escape).
    pub steps: u32,
    /// Round seventeen: what the time under par paid
    /// ([`BOSS_TIME_POINTS`]), and what NO-HIT paid: a zone boss's
    /// whole fight ([`NO_HIT_POINTS`]), a warden's one phase
    /// ([`WARDEN_NO_HIT`]). (They replace round sixteen's NO-HIT
    /// phases and their pay.)
    pub time_bonus: u64,
    pub no_hit: u64,
    /// An escape: the share of the boss the pilot destroyed, in
    /// tenths; `boss` is then that share of its points, and every
    /// bonus is 0. `None` for a fall.
    pub escaped: Option<u8>,
}

impl Tally {
    /// The bonuses: everything but the boss's own points.
    pub fn bonus(&self) -> u64 {
        [
            self.no_miss,
            self.no_bomb,
            self.chain_bonus,
            self.time_bonus,
            self.no_hit,
        ]
        .into_iter()
        .fold(0, u64::saturating_add)
    }
}

/// What a step brought, the most important first: a step that brings two
/// reports the later one in this list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Event {
    Nothing,
    ExtraLife,
    /// An item was taken ([`Field::taken`]).
    ItemTaken,
    /// The route cards take picks now.
    RouteOpen,
    /// A new stage begins (the stage number is [`Field::stage`], what it
    /// holds [`Field::node`]).
    StageStart,
    BossWarning,
    /// The boss got away ([`BOSS_TIMEOUT`]).
    BossEscaped,
    /// The boss fell ([`Field::tally`] says what it paid).
    StageClear,
    /// The zone boss fell and its salvage ended: the ship is at a gate
    /// ([`Field::gate`]).
    GateOpen,
    /// The next zone begins at its leg A ([`Field::zone`]).
    ZoneStart,
    /// The ship was lost; the next comes after `RESPAWN_STEPS`.
    ShipLost,
    GameOver,
}

/// How a run starts: the docks open and the heat (how many fractures
/// the run starts with, [`heat_fractures`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Setup {
    pub unlocks: Unlocks,
    pub heat: u32,
}

/// How fast the enemy world runs: `Full`, or `Cadet` (the easier way
/// in) at [`CADET_RATE`]. Only the threats slow down: enemies, their
/// bullets and mines, ground guns' and the boss's beats, the wave
/// script's clock and the danger's combat-time ramp. The ship, its
/// shots, the scroll and the timers (chain gauge, docks, salvage,
/// blinking, the bomb) keep full speed; but between waves, with the
/// ship up high, the chain's gauge holds ([`CADET_LULL_DRAIN`]).
///
/// CADET is also a training run: half the waves ([`CADET_BUDGET`]),
/// every ship shielded, bosses at [`CADET_BOSS_HP`], and the run banks
/// itself at FIRST LIGHT ([`Field::bank_at`], [`Field::cadet_clear`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pace {
    #[default]
    Full,
    Cadet,
}

/// The enemy world's speed in CADET (the Dilator multiplies with it).
pub const CADET_RATE: f32 = 0.75;
/// A CADET sector plans on this share (numerator, denominator) of the
/// budget its full pace plan spends, at least 1: half the waves, spaced
/// twice as far apart. (From sector 3 a full pace plan runs out of
/// stage before it spends all of [`stages::budget`], so a share of the
/// table's budget would leave CADET more than half the waves there.)
pub const CADET_BUDGET: (u32, u32) = (1, 2);
/// A CADET boss (the final too) has this share of its hit points
/// (numerator, denominator), after the gear's: with half the waves the
/// boss's bullets became a newcomer's main killer.
pub const CADET_BOSS_HP: (u32, u32) = (1, 2);

impl Pace {
    /// The enemy world's speed: 1 at `Full`, [`CADET_RATE`] in `Cadet`.
    pub fn rate(self) -> f32 {
        match self {
            Pace::Full => 1.0,
            Pace::Cadet => CADET_RATE,
        }
    }

    /// The wave clock after `steps` steps of a stage's waves: `steps` at
    /// `Full`, whole steps of the slower world in `Cadet`.
    pub fn clock_at(self, steps: u32) -> u32 {
        clock_at_rate(self.rate(), steps)
    }

    /// The step of a stage's waves on which the wave clock reaches
    /// `clock` (the first `s` with `clock_at(s) >= clock`).
    pub fn steps_to(self, clock: u32) -> u32 {
        steps_to_rate(self.rate(), clock)
    }
}

/// The wave clock after `steps` steps of a stage's waves with the enemy
/// world at `rate` ([`Field::world_rate`]): `steps` at full speed, whole
/// steps of the slower world below it.
pub fn clock_at_rate(rate: f32, steps: u32) -> u32 {
    if rate >= 1.0 {
        steps
    } else {
        (steps as f32 * rate) as u32
    }
}

/// The step of a stage's waves on which the wave clock at `rate`
/// reaches `clock` (the first `s` with `clock_at_rate(rate, s) >=
/// clock`).
pub fn steps_to_rate(rate: f32, clock: u32) -> u32 {
    let mut s = (clock as f32 / rate).ceil() as u32;
    while clock_at_rate(rate, s) < clock {
        s += 1;
    }
    while s > 0 && clock_at_rate(rate, s - 1) >= clock {
        s -= 1;
    }
    s
}

/// A wave of two or more enemies on the field or still to come.
#[derive(Clone, Copy, Debug)]
struct Formation {
    /// Its number ([`Enemy::wave`]).
    wave: u32,
    /// Enemies of it not yet shot down or gone.
    left: u32,
    /// One got away: no award.
    escaped: bool,
    /// World steps since it was sent.
    age: u32,
    /// The world step its last enemy comes in, from when it was sent.
    spread: u32,
}

/// A wave shot down whole: where its last enemy fell and what it
/// brought (also [`Award::Nothing`]: the wipe-out itself is news).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wipe {
    pub x: f32,
    pub y: f32,
    pub award: Award,
    /// World steps from its last enemy coming in to its fall.
    pub steps: u32,
}

/// What is held during a step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Held {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub fire: bool,
    /// Where a dragging finger wants the ship (keys take precedence).
    pub target: Option<(f32, f32)>,
}

#[derive(Clone, Debug)]
pub struct Field {
    rng: Rng,
    /// The run's leg in play, 1 first, counted over the zones (zone 2's
    /// leg A is 5): [`Field::zone`] and [`Field::zone_leg`] split it.
    pub stage: u32,
    pub leg: Leg,
    /// Steps into the stage's waves.
    pub clock: u32,
    /// This stage's waves, in order ([`generate`]).
    pub script: Vec<Cue>,
    /// The next cue of the script to come in.
    pub next_cue: usize,
    pub score: u64,
    pub lives: u32,
    pub bombs: u32,
    next_extra: u64,
    /// Ships the score has given (with the stock full or not).
    pub ships_earned: u32,
    pub ship: Ship,
    pub shots: Vec<Shot>,
    pub bullets: Vec<Bullet>,
    pub enemies: Vec<Enemy>,
    /// Enemies waiting to come in, with the steps left.
    pending: Vec<(u32, Enemy)>,
    pub drops: Vec<Drop>,
    pub boss: Option<Boss>,
    /// Item pods on offer after a boss; taking one takes the others away.
    pub pedestals: Vec<Pedestal>,
    /// The passives held, oldest first, and the gun they make.
    pub items: Vec<Item>,
    /// This zone's lane map, the lane of the leg in play, and what the
    /// leg holds.
    pub map: Map,
    pub lane: usize,
    pub node: Node,
    /// The node picked for the next leg (and its lane): it becomes
    /// `node` when that leg starts, so the danger moves with the jump,
    /// not the pick.
    pub next_node: Option<Node>,
    next_lane: Option<usize>,
    /// The boss challenge beacon was flown this zone
    /// ([`Field::beacon_lit`]).
    beacon: bool,
    /// The gate the ship waits at ([`Leg::Gate`]), or the last one passed.
    pub gate: Option<Gate>,
    /// The bonus the run banked ([`Field::bank`]): the run is over.
    pub banked: Option<u64>,
    /// The gate where the run banks itself on arrival, with no boon
    /// (CADET and DAILY: FIRST LIGHT); `None` to let the pilot choose.
    pub bank_at: Option<u32>,
    /// The next shop has [`zone::RESTOCK_SHELVES`] item shelves.
    pub restock: bool,
    /// The exit beacon takes the ship (it has been away from it).
    exit_armed: bool,
    /// Steps the salvage's pods have been at rest.
    salvage_rest: u32,
    pub stats: Stats,
    /// The active held, and its charge (full at its [`Slot::Active`]).
    pub active: Option<Item>,
    pub charge: u32,
    /// The item (or service) taken last.
    pub taken: Option<Item>,
    /// Scrap held (apart from the score).
    pub scrap: u32,
    /// A pulse going off: its centre and the steps it still shows.
    pub pulse: Option<(f32, f32, u32)>,
    /// Steps the dilator and the lance still run.
    pub dilate: u32,
    pub lance: u32,
    /// The decoy: where it is and the steps it stays.
    pub decoy: Option<(f32, f32, u32)>,
    /// Where the escort drones are.
    pub drones: Vec<(f32, f32)>,
    drone_cooldown: u32,
    /// The last set of pods offered ([`Pedestal::set`]), and the set
    /// whose pick ends the salvage or a choose-one dock (0: none).
    next_set: u32,
    closing_set: u32,
    /// This stage's cargo item, drawn at the stage's start so the offers
    /// do not depend on whether the freighter falls.
    cargo: Option<Item>,
    /// Items offered this zone, and every item taken this run
    /// ([`Item::bit`]): none of them is offered again this zone.
    pub seen: u64,
    /// Items taken this run ([`Item::bit`], services left out): never
    /// offered again. An item offered but left comes back next zone.
    pub claimed: u64,
    /// This sector's boss pods, drawn as the sector starts (from its own
    /// loot stream, [`Field::loot`]) so the offers do not depend on the
    /// fight, for the node they were drawn for; `None` once offered.
    boss_offer: Option<(Node, Vec<Item>)>,
    /// The next enemy's id.
    next_id: u32,
    /// The waves of two or more on the field or coming, the last wave's
    /// number, and the wipe-outs not yet taken by the game
    /// ([`Field::take_wipes`]).
    formations: Vec<Formation>,
    next_wave: u32,
    wipes: Vec<Wipe>,
    /// Boss phases ended and not yet taken by the game
    /// ([`Field::take_phases`]).
    phase_ends: Vec<PhaseEnd>,
    /// Boss fights ended and not yet taken by the game
    /// ([`Field::take_boss_ends`]).
    boss_ends: Vec<BossEnd>,
    /// The leg's SURGE and the ends not yet taken ([`surge`]).
    surge_run: surge::SurgeRun,
    /// The last wall gap fixed this leg (WALLER), for the next one's
    /// shift.
    wall_gap: Option<f32>,
    /// Synergies formed and not yet taken by the game
    /// ([`Field::take_synergies`]).
    formed: Vec<Synergy>,
    /// The ship's pulse reaches twice as far (BACKLASH's plating pulse).
    pulse_wide: bool,
    /// Items held when the gun last changed family: orders the
    /// synergies a gun half forms ([`Field::synergies`]).
    gun_at: usize,
    /// Waves of two or more that came in this run, and those wiped out.
    pub waves: u32,
    pub wipe_count: u32,
    pub pops: Vec<Pop>,
    /// Steps a bomb still clears bullets.
    pub bomb_steps: u32,
    /// How far the stations have scrolled.
    pub scroll: f32,
    /// Seeds the stations' plans.
    seed: u64,
    /// A run flown from a typed seed code ([`Field::seeded`]).
    seeded: bool,
    /// This stage's station, its row 0 at world row `origin`; open space
    /// below (the fighter jumped there from the last stage).
    station: Station,
    origin: i64,
    cooldown: u32,
    /// Hits the ship has taken, shielded or not (for tests and records).
    pub hits: u32,
    pub chain: Chain,
    /// The sector's first enemy has come on screen: the chain's gauge
    /// drains in its waves from now on.
    engaged: bool,
    /// A new pilot's run ([`Field::launch_shield`]): its ships respawn
    /// shielded in lap 1 before [`LAUNCH_SHIELD_UNTIL`].
    rookie: bool,
    /// The help level the run launched with ([`Field::set_help`]), and
    /// the ships launched so far (the first is 1).
    help: u32,
    launched: u32,
    /// The zone EXTRA SHIELD last gave its shield in (0: none yet).
    assist_zone: u32,
    /// The fracture the last dive took, for its flight save.
    dive_card: Option<Fracture>,
    /// Each kill's revenge check, its enemy's id and whether it fired
    /// (for the tests that hold [`Field::fires_back_now`] to its word).
    #[cfg(test)]
    avenged: Vec<(u32, bool)>,
    /// Steps of combat this run (waves, warnings and bosses with the ship
    /// in play), and this sector: they drive the danger's ramp.
    pub combat: u32,
    pub sector_combat: u32,
    /// Steps the danger still eases after a lost ship.
    pub ease: u32,
    /// The run's heat: it started with this many fractures.
    pub heat: u32,
    /// The fractures taken this run ([`fracture`]).
    pub fractures: Fractures,
    /// Dives that did not raise the depth (a probe's clean dive past
    /// offered cards; 0 in play, where every dive raises it).
    flat_dives: u32,
    /// A probe's counterfactual: clean dives open past offered cards
    /// (round sixteen's `DIVE CLEAN` row; decision 2 closed them).
    #[cfg(test)]
    pub(crate) clean_dive: bool,
    /// Levels a test or tool lifts every base by, as heat did before
    /// round sixteen (to reach the top danger early); 0 in play.
    pub lift: u32,
    /// Free shields taken this zone (only counted against a deep zone's
    /// [`shield_supply`]).
    pub free_shields: u32,
    /// The docks open in this run.
    pub unlocks: Unlocks,
    /// The highest danger this sector so far (a rise past it sounds).
    danger_peak: u32,
    /// Elites that came in this sector, scripted or promoted.
    sector_elites: usize,
    /// Ships lost and bombs dropped this sector.
    pub sector_losses: u32,
    /// Ships lost this run ([`Field::ships_lost`]).
    ships_lost: u32,
    /// Shares of a gauge step gathered while held
    /// ([`CADET_LULL_DRAIN`]); 0 out of a hold.
    lull: u32,
    pub sector_bombs: u32,
    /// Fight legs started in zones 1 and 2 at or past [`PLATE_FROM`]:
    /// the first is act two's opening ([`Field::act_two_opening`]).
    act_two_fights: u32,
    /// What the last fallen boss paid.
    pub tally: Option<Tally>,
    /// The boss fell in this step (whatever event the step reports).
    cleared: bool,
    /// What a bomb between steps brought, reported by the next step.
    queued: Event,
    sounds: Vec<Sound>,
    /// Plated hits this step, where they landed ([`Field::plate_sparks`]).
    sparks: Vec<(f32, f32)>,
    /// Steps before plating may clink again ([`CLINK_GAP`]).
    clink_wait: u32,
    /// The assist options flown with ([`Field::set_assist`]).
    assist: Assist,
    /// How fast the enemy world runs ([`Field::set_pace`]); in `Cadet`,
    /// the share of a beat (guns, the boss) and of a world step (waiting
    /// enemies, combat time) gathered so far, and the steps of this
    /// stage's waves (the wave clock runs from them).
    pace: Pace,
    beats: f32,
    world: f32,
    wave_steps: u32,
}

impl Field {
    /// A run with everything open, at heat 0.
    pub fn new(seed: u64) -> Self {
        Self::with(seed, Setup::default())
    }

    /// A run set up as `setup` says.
    pub fn with(seed: u64, setup: Setup) -> Self {
        let mut field = Self {
            rng: Rng::with_seed(seed),
            stage: 1,
            leg: Leg::Waves,
            clock: 0,
            script: Vec::new(),
            next_cue: 0,
            score: 0,
            lives: START_LIVES,
            bombs: START_BOMBS,
            next_extra: EXTRA_SHIP_FIRST,
            ships_earned: 0,
            ship: Ship {
                x: SHIP_START.0,
                y: SHIP_START.1,
                level: 0,
                family: Family::Fan,
                shield: false,
                invulnerable: 0,
                respawn: 0,
            },
            shots: Vec::new(),
            bullets: Vec::new(),
            enemies: Vec::new(),
            pending: Vec::new(),
            drops: Vec::new(),
            boss: None,
            pedestals: Vec::new(),
            items: Vec::new(),
            map: Map::with(seed, 1, setup.unlocks),
            lane: MIDDLE,
            node: Node::Normal,
            next_node: None,
            beacon: false,
            next_lane: None,
            gate: None,
            banked: None,
            bank_at: None,
            restock: false,
            exit_armed: false,
            salvage_rest: 0,
            stats: Stats::default(),
            active: None,
            charge: 0,
            taken: None,
            scrap: 0,
            pulse: None,
            dilate: 0,
            lance: 0,
            decoy: None,
            drones: Vec::new(),
            drone_cooldown: 0,
            next_set: 0,
            closing_set: 0,
            cargo: None,
            seen: 0,
            claimed: 0,
            boss_offer: None,
            next_id: 1,
            formations: Vec::new(),
            next_wave: 0,
            wipes: Vec::new(),
            phase_ends: Vec::new(),
            boss_ends: Vec::new(),
            surge_run: surge::SurgeRun::default(),
            wall_gap: None,
            formed: Vec::new(),
            pulse_wide: false,
            gun_at: 0,
            waves: 0,
            wipe_count: 0,
            pops: Vec::new(),
            bomb_steps: 0,
            scroll: HEIGHT,
            seed,
            seeded: false,
            station: Station::new(Theme::Outpost, seed, &[]),
            origin: 0,
            cooldown: 0,
            hits: 0,
            chain: Chain::default(),
            engaged: false,
            rookie: false,
            help: 0,
            launched: 1,
            assist_zone: 0,
            dive_card: None,
            #[cfg(test)]
            avenged: Vec::new(),
            combat: 0,
            sector_combat: 0,
            ease: 0,
            heat: setup.heat,
            fractures: Fractures::default(),
            flat_dives: 0,
            #[cfg(test)]
            clean_dive: false,
            lift: 0,
            free_shields: 0,
            unlocks: setup.unlocks,
            danger_peak: 0,
            sector_elites: 0,
            sector_losses: 0,
            ships_lost: 0,
            lull: 0,
            sector_bombs: 0,
            act_two_fights: 0,
            tally: None,
            cleared: false,
            queued: Event::Nothing,
            sounds: Vec::new(),
            sparks: Vec::new(),
            clink_wait: 0,
            assist: Assist::OFF,
            pace: Pace::Full,
            beats: 0.0,
            world: 0.0,
            wave_steps: 0,
        };
        if setup.heat > 0 {
            field.fractures = heat_fractures(seed, setup.heat);
            field.restat();
            field.bombs = (field.bombs
                + fracture::HEAVY_BOMBS * u32::from(field.fractures.rank(Fracture::HeavySky)))
            .min(field.stats.bombs_max);
        }
        field.start_stage(1);
        field
    }

    /// A SEEDED run: the run of `code`, with every dock open whatever
    /// the progress (so a code shared flies the same route for everyone)
    /// and `setup`'s heat. The rules are a normal run's; the game saves
    /// nothing from it ([`Field::is_seeded`]).
    pub fn seeded(code: SeedCode, setup: Setup) -> Self {
        let setup = Setup {
            unlocks: Unlocks::ALL,
            ..setup
        };
        let mut field = Self::with(code.seed(), setup);
        field.seeded = true;
        field
    }

    /// Whether this run was flown from a typed code ([`Field::seeded`]).
    pub fn is_seeded(&self) -> bool {
        self.seeded
    }

    /// The run's seed code (of its seed's low [`seed::SEED_BITS`] bits:
    /// the game's seeds have no more).
    pub fn code(&self) -> SeedCode {
        SeedCode::from_seed(self.seed)
    }

    /// Whether the boss fell in the last step (or by a bomb or an active
    /// just before it), even when the step reports a lost ship, which
    /// outranks [`Event::StageClear`].
    pub fn cleared(&self) -> bool {
        self.cleared
    }

    /// The enemy is plated now: its kind ([`Kind::plated`]), at full
    /// pace, and the run sector is at or past `PLATE_FROM`.
    pub fn is_plated(&self, enemy: &Enemy) -> bool {
        enemy.kind.plated() && self.pace == Pace::Full && self.run_sector() >= PLATE_FROM
    }

    /// Plated hits this step, as (x, y), for the sparks (cleared each
    /// step).
    pub fn plate_sparks(&self) -> &[(f32, f32)] {
        &self.sparks
    }

    /// The sounds since the last call, oldest first.
    pub fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }

    /// Queue a sound, once per kind per step (`from` is where this step's
    /// sounds start).
    fn sound(&mut self, sound: Sound, from: usize) {
        if !self.sounds[from.min(self.sounds.len())..].contains(&sound) {
            self.sounds.push(sound);
        }
    }

    /// The base danger of run leg `stage` holding `node` at this heat:
    /// its zone and leg's ([`zone_danger`]), one more on a hard node or a
    /// nest.
    pub fn base_for(&self, stage: u32, node: Node) -> u32 {
        let harder = u32::from(matches!(node, Node::Hard | Node::Nest));
        (difficulty(stage) + harder + HEAT_STEP * self.heat + self.lift).min(DANGER_MAX)
    }

    /// The zone in play, 1 first.
    pub fn zone(&self) -> u32 {
        zone_of(self.stage)
    }

    /// The rung span in play: two zones, the legs to a rung (zones 1
    /// and 2 are 1). It stands for the lap of the records, medals and
    /// music before round fifteen, which counted eight sectors a lap.
    pub fn lap(&self) -> u32 {
        self.zone().div_ceil(RUN_STAGES / ZONE_LEGS)
    }

    /// Move the run to zone `zone`, at the same leg of it, with that
    /// zone's map (for tests and tools: nothing else is set up; start a
    /// leg after it with [`Field::start_stage`]).
    pub fn set_zone(&mut self, zone: u32) {
        self.flat_dives = 0;
        self.stage = zone_stage(zone, self.zone_leg());
        self.map = Map::with(self.seed, self.zone(), self.unlocks);
    }

    /// The leg in play within its zone: 1 (A) to [`ZONE_LEGS`] (D).
    pub fn zone_leg(&self) -> u32 {
        leg_of(self.stage)
    }

    /// The depth multiplier on every point, in quarters
    /// ([`depth_quarters`]: 4 is x1.0): a quarter more for every dive.
    pub fn depth_quarters(&self) -> u32 {
        fracture::quarters_after(self.zone(), self.flat_dives)
    }

    /// `points` at the multiplier now: the depth's and the fractures'
    /// ([`Field::multiplier_milli`]). Scores are 64-bit (round
    /// sixteen, decision 7): ten fractures deep is about x58, far from
    /// `u64::MAX`; the multiply still saturates, as it costs nothing.
    fn deep(&self, points: impl Into<u64>) -> u64 {
        points
            .into()
            .saturating_mul(u64::from(self.multiplier_milli()))
            / 1000
    }

    /// What banking now would pay: the bonus of this zone's gate with the
    /// ships in stock ([`bank_bonus`]), at the multiplier now (round
    /// sixteen: with compounding fractures a flat bonus was under 1 % of
    /// a banked score).
    pub fn bank_bonus(&self) -> u64 {
        self.deep(bank_bonus(self.zone(), self.lives))
    }

    /// The ship's stats again: its items' ([`Stats::from_items`]), then
    /// the fractures': HEAVY SKY's speed and bombs, THIN HULL's shields.
    fn restat(&mut self) {
        let mut stats = Stats::from_items(&self.items);
        let heavy = self.fractures.rank(Fracture::HeavySky);
        if heavy > 0 {
            let mul = fracture::HEAVY_SPEED_MUL.powi(i32::from(heavy));
            stats.speed = (stats.speed * mul).max(fracture::HEAVY_SPEED_MIN);
            stats.drag = (stats.drag * mul).max(fracture::HEAVY_SPEED_MIN);
            stats.bombs_max += fracture::HEAVY_BOMBS * u32::from(heavy);
        }
        stats.no_shield |= self.thin_hull();
        self.stats = stats;
        self.bombs = self.bombs.min(self.stats.bombs_max);
        // EXTRA SHIELD's shield is the player's: THIN HULL leaves it.
        if self.stats.no_shield && !self.assist.shield {
            self.ship.shield = false;
        }
    }

    /// The late levels the shown danger adds in this zone
    /// ([`late_level`]).
    pub fn late_level(&self) -> u32 {
        late_level(self.zone())
    }

    /// The danger the meter shows: the table's ([`Field::difficulty`],
    /// which the curves read) plus the late levels, 0 to
    /// `DANGER_MAX + LATE_LEVELS`.
    pub fn shown_danger(&self) -> u32 {
        self.difficulty() + self.late_level()
    }

    /// [`Field::base_for`] as the route cards show it, with the late
    /// levels.
    pub fn shown_base_for(&self, stage: u32, node: Node) -> u32 {
        self.base_for(stage, node) + self.late_level()
    }

    /// Set how fast the enemy world runs; call before the first step
    /// (`Full` unless set). The waiting stage's script is planned again
    /// for the pace's budget ([`CADET_BUDGET`]), from the seed, setup and
    /// pace alone; in CADET the ship comes shielded (every new ship
    /// does) and the run banks itself at FIRST LIGHT; and the station is
    /// laid again, so its gun emplacements
    /// meet the turrets at this pace's wave clock.
    pub fn set_pace(&mut self, pace: Pace) {
        if pace != self.pace {
            self.pace = pace;
            self.script = self.plan_script();
            if pace == Pace::Cadet {
                self.shield_on();
                self.bank_at = Some(FIRST_LIGHT);
            }
            self.station = self.plan_station(self.scroll);
        }
    }

    /// A launch shield for a new pilot: call before the first step at
    /// full pace, and the first ship comes shielded, as does each new
    /// ship in lap 1 before [`LAUNCH_SHIELD_UNTIL`] (rookie shields; a
    /// curse that forbids shields still does). The game decides who is
    /// new (until the pilot's NORMAL runs have reached
    /// [`ROOKIE_GRADUATE`]). (Probed,
    /// the lapsing pilot at 100 seeds: runs ending in sector 1 51 -> 25
    /// with the first ship alone (round six), 7 with rookie shields.)
    pub fn launch_shield(&mut self) {
        self.rookie = true;
        self.shield_on();
    }

    pub fn pace(&self) -> Pace {
        self.pace
    }

    /// A CADET run that banked (itself, at FIRST LIGHT): over (its last
    /// step reported [`Event::GameOver`] with ships left), and won.
    pub fn cadet_clear(&self) -> bool {
        self.pace == Pace::Cadet && self.banked.is_some()
    }

    /// Ships lost so far this run (a shield's hit costs none).
    pub fn ships_lost(&self) -> u32 {
        self.ships_lost
    }

    /// Steps left before a salvage left alone ends, once all its pods are
    /// at rest; `None` before that and out of a salvage.
    pub fn salvage_left(&self) -> Option<u32> {
        (self.leg == Leg::Salvage && self.salvage_resting())
            .then(|| SALVAGE_STEPS.saturating_sub(self.salvage_rest))
    }

    /// Whether the salvage's own pods have all come to rest.
    fn salvage_resting(&self) -> bool {
        self.pedestals
            .iter()
            .filter(|p| p.set == self.closing_set)
            .all(Pedestal::stopped)
    }

    /// The boss left pods: the salvage starts, its beacon unarmed.
    fn open_salvage(&mut self) {
        self.leg = Leg::Salvage;
        self.salvage_rest = 0;
        self.exit_armed = false;
    }

    /// Whether the exit beacon is out: in a dock or a salvage.
    pub fn exit_open(&self) -> bool {
        matches!(self.leg, Leg::Dock(_) | Leg::Salvage)
    }

    /// This sector's base danger: its script, its boss's hit points and
    /// points come from it.
    pub fn base(&self) -> u32 {
        self.base_for(self.stage, self.node)
    }

    /// The ship's power: its gun level, the passives it holds (not
    /// curses) and one for an active.
    pub fn power(&self) -> u32 {
        let passives = self
            .items
            .iter()
            .filter(|i| i.info().slot == Slot::Passive)
            .count() as u32;
        self.ship.level + passives + u32::from(self.active.is_some())
    }

    /// The build rank a zone boss's cap yields to (round seventeen,
    /// 2.1): the [`Field::power`] plus [`RANK_SYNERGY`] a synergy held.
    pub fn build_rank(&self) -> u32 {
        let synergies = self.synergies().len() as u32;
        self.power() + RANK_SYNERGY * synergies
    }

    /// The power that costs no danger: `GEAR_FREE` at full pace
    /// (`GEAR_FREE_EARLY` before run leg `GEAR_EARLY_UNTIL`),
    /// `CADET_GEAR_FREE` in CADET.
    pub fn gear_free(&self) -> u32 {
        match self.pace {
            Pace::Full if self.stage < GEAR_EARLY_UNTIL => GEAR_FREE_EARLY,
            Pace::Full => GEAR_FREE,
            Pace::Cadet => CADET_GEAR_FREE,
        }
    }

    /// The levels the ship's power adds to the danger: `GEAR_STEP` a
    /// power past [`Field::gear_free`], at most the zone's
    /// [`GEAR_MAX_BY_ZONE`].
    pub fn gear(&self) -> f32 {
        let most = GEAR_MAX_BY_ZONE[usize::from(self.zone() >= GEAR_LATE_ZONE)];
        let over = self.power().saturating_sub(self.gear_free());
        (GEAR_STEP * over as f32).min(most)
    }

    /// Whether this leg is act two's opening: zones 1 and 2 at full
    /// pace, the first fight leg at or past [`PLATE_FROM`]. Its live
    /// danger counts [`ACT_TWO_EASE`] levels less.
    pub fn act_two_opening(&self) -> bool {
        self.pace == Pace::Full
            && self.stage <= RUN_STAGES
            && self.act_two_fights == 1
            && self.node.fights()
    }

    /// The danger before rounding: the base, the ramp of combat time and
    /// the ship's gear, less the easing after a lost ship and at act
    /// two's opening ([`Field::act_two_opening`]).
    pub fn danger_raw(&self) -> f32 {
        let mut ease = if self.ease > 0 { EASE_AMOUNT } else { 0.0 };
        if self.act_two_opening() {
            ease += ACT_TWO_EASE;
        }
        self.base() as f32 + ramp(self.combat, self.sector_combat) + self.gear() - ease
    }

    /// The danger now, which every live curve reads: whole levels of
    /// [`Field::danger_raw`], never under the base nor over
    /// `DANGER_MAX`.
    pub fn difficulty(&self) -> u32 {
        let base = self.base();
        (self.danger_raw().max(0.0).floor() as u32).clamp(base, DANGER_MAX)
    }

    /// How far the danger is towards its next level, 0 to 1 (1 at the
    /// cap).
    pub fn danger_fraction(&self) -> f32 {
        if self.difficulty() >= DANGER_MAX {
            return 1.0;
        }
        let raw = self.danger_raw().max(self.base() as f32);
        raw - raw.floor()
    }

    /// The highest danger this sector so far: it starts at each
    /// sector's first danger and never falls within the sector, even
    /// when a lost ship eases the live danger.
    pub fn danger_peak(&self) -> u32 {
        self.danger_peak
    }

    /// Whether combat time counts now: a fight's waves, warning or boss
    /// with the ship in play.
    pub fn in_combat(&self) -> bool {
        matches!(self.leg, Leg::Waves | Leg::Warning(_) | Leg::Boss) && self.ship.in_play()
    }

    /// Count combat time and easing; a danger past the sector's highest
    /// sounds, in a fight or out of one (an ease can wear off in the
    /// salvage or on the route).
    fn ramp_danger(&mut self, from: usize, world: bool) {
        self.ease = self.ease.saturating_sub(1);
        if world && self.in_combat() {
            self.combat += 1;
            self.sector_combat += 1;
        }
        self.raise_peak(from);
    }

    /// A danger past the sector's highest becomes the highest, and
    /// sounds.
    fn raise_peak(&mut self, from: usize) {
        let d = self.difficulty();
        if d > self.danger_peak {
            self.danger_peak = d;
            self.sound(Sound::DangerUp, from);
        }
    }

    /// The most elites a sector may bring (more in the elite tide).
    fn elites_cap(&self) -> usize {
        let cap = if self.node == Node::Nest {
            stages::NEST_ELITES_MAX
        } else {
            stages::elites_max(self.base())
        };
        if self.zone() >= TIDE_ZONE {
            let steps = late_steps(self.zone(), TIDE_ZONE) as usize;
            cap + (TIDE_ELITES_EXTRA + TIDE_ELITES_STEP * steps).min(TIDE_ELITES_EXTRA_MAX)
        } else {
            cap
        }
    }

    /// Steps a warden stays before it escapes: [`WARDEN_TIMEOUT`].
    pub fn boss_timeout(&self) -> u32 {
        WARDEN_TIMEOUT
    }

    /// Steps the boss in play has before it escapes (its last phase's
    /// clock, 0 once it leaves); `None` with no boss, and for a zone boss
    /// before its last phase, which sheds rather than escapes.
    /// Read-only, for the music's alarm.
    pub fn boss_steps_left(&self) -> Option<u32> {
        let boss = self.boss?;
        if boss.leaving {
            return Some(0);
        }
        if boss.phase < boss.phases() {
            return None;
        }
        Some(boss.phase_limit.saturating_sub(boss.phase_steps()))
    }

    /// An elite to lead a wave the script left plain: rolled
    /// ([`promote_roll`] on the wave's first id) with a chance that grows
    /// with the whole levels of danger over the base, counted before the
    /// `DANGER_MAX` cap (gear and time at the top still bring elites),
    /// within the sector's elites.
    fn promotion(&self) -> Option<Elite> {
        let raw = self.danger_raw().max(0.0).floor() as u32;
        let over = raw.saturating_sub(self.base());
        let mut chance = (HEAT_ELITE_STEP * over as f32).min(HEAT_ELITE_MAX);
        chance = chance.max(tide_elite_chance(self.zone()));
        if chance <= 0.0 || self.sector_elites >= self.elites_cap() {
            return None;
        }
        let roll = promote_roll(self.seed, self.next_id);
        if roll >= chance {
            return None;
        }
        let kinds = if self.base() >= stages::GUNNER_FROM {
            3
        } else {
            2
        };
        let kind = ((roll / chance * kinds as f32) as usize).min(kinds - 1);
        Some([Elite::Armoured, Elite::Shielded, Elite::Gunner][kind])
    }

    /// The share of this leg's fliers that are spite enemies: zones 1
    /// and 2's [`SPITE_SHARES`], none from `REVENGE_ZONE` (all fire back
    /// there).
    pub fn spite_share(&self) -> f32 {
        if self.zone() >= REVENGE_ZONE {
            return 0.0;
        }
        let index = self.stage.clamp(1, RUN_STAGES) as usize - 1;
        SPITE_SHARES[index]
    }

    /// The run's leg number over the zones ([`Field::stage`]; the name
    /// is the sector's of the records before round fifteen).
    pub fn run_sector(&self) -> u32 {
        self.stage
    }

    /// A zone boss has stalled past its overload guard
    /// ([`Boss::overload_at`]).
    pub fn overloaded(&self) -> bool {
        self.is_final() && self.boss.is_some_and(|b| b.sway >= b.overload_at())
    }

    /// The zone's last leg, D: a short fight and the zone boss.
    pub fn is_final(&self) -> bool {
        self.zone_leg() == ZONE_LEGS
    }

    /// On the route, at a dock or at a gate: nothing fires and the ship
    /// cannot be hit.
    pub fn safe(&self) -> bool {
        matches!(self.leg, Leg::Route(_) | Leg::Dock(_) | Leg::Gate)
    }

    /// Whether the ship can be hit now.
    pub fn vulnerable(&self) -> bool {
        self.ship.in_play() && self.ship.invulnerable == 0 && self.bomb_steps == 0 && !self.safe()
    }

    /// The station tile at `column`, world tile `row` (rows count up the
    /// course; screen `y` shows world `scroll - y`).
    pub fn tile_at(&self, column: i32, row: i64) -> Tile {
        self.station.tile(column, row - self.origin)
    }

    /// This stage's kind of station.
    pub fn theme(&self) -> Theme {
        self.station.theme
    }

    /// Lay out this stage's station from here (the scroll at the stage's
    /// clock 0), with an emplacement under every turret its script sends.
    fn lay_station(&mut self) {
        let start = self.scroll;
        self.origin = (start / TILE).ceil() as i64;
        self.station = self.plan_station(start);
        let freighter = self
            .script
            .iter()
            .any(|cue| matches!(cue.wave, Wave::Freighter { .. }));
        self.cargo = if freighter {
            items::roll(
                &mut self.loot(items::LOOT_CARGO),
                &mut self.seen,
                Pool::Cargo,
            )
        } else {
            None
        };
    }

    /// This stage's station from `start` (the scroll at the stage's
    /// clock 0, its row 0 at `origin`), with an emplacement under every
    /// turret its script sends.
    fn plan_station(&self, start: f32) -> Station {
        let base = self.origin as f32 * TILE;
        // A turret coming in at clock `at` does so on step
        // `steps_to(at)` (`at` at full pace) and rides at world y
        // `start + SCROLL_SPEED * (step - 1) + ENTRY` (see `spawn`).
        let rate = self.world_rate();
        let guns: Vec<(f32, f32)> = self
            .script
            .iter()
            .filter_map(|cue| match cue.wave {
                Wave::Turrets(guns) => Some((cue.at, guns)),
                _ => None,
            })
            .flat_map(|(at, guns)| {
                let step = steps_to_rate(rate, at) as f32;
                let y = start + SCROLL_SPEED * (step - 1.0) + ENTRY - base;
                (0..guns.len as usize).map(move |i| (guns.xs[i], y))
            })
            .collect();
        let seed = self.seed ^ (self.stage as u64).wrapping_mul(0xA076_1D64_78BD_642F);
        let theme = if self.is_final() {
            Theme::Fortress
        } else {
            Theme::of_stage(self.stage)
        };
        Station::new(theme, seed, &guns)
    }

    /// One 1/60 s step.
    pub fn step(&mut self, held: Held) -> Event {
        let from = self.sounds.len();
        // A fall between steps (a bomb, an active) counts for this one.
        self.cleared = self.queued == Event::StageClear;
        self.sparks.clear();
        self.clink_wait = self.clink_wait.saturating_sub(1);
        // Enemies in the air and bullets run at this rate (slow while
        // dilated, and in CADET); ground guns and the boss act on beats:
        // every step at full rate, every other one while dilated.
        let dilated = if self.dilate > 0 { DILATE_RATE } else { 1.0 };
        let rate = dilated * self.world_rate();
        self.scroll += SCROLL_SPEED;
        let world = self.world_step();
        self.tick(world);
        let combat = self.sector_combat;
        self.ramp_danger(from, world);
        let ticked = self.sector_combat != combat;
        self.drain_chain(from);
        let beat = if self.full_world() {
            rate == 1.0 || self.dilate.is_multiple_of(2)
        } else {
            self.beats += rate;
            let beat = self.beats >= 1.0;
            if beat {
                self.beats -= 1.0;
            }
            beat
        };
        let mut event = std::mem::replace(&mut self.queued, Event::Nothing);
        event = event.max(self.advance_stage(from));
        self.run_surge(ticked, from);
        self.cooldown = self.cooldown.saturating_sub(1);
        if held.fire {
            self.fire(from);
        }
        self.drones_fire(held.fire);
        self.enemies_fire(beat);
        if beat {
            event = event.max(self.boss_act(from));
        }
        self.follow_drones();
        self.magnet();
        self.steer();
        event = event.max(self.lance_tick(from));
        event = event.max(self.burn_tick(from));
        self.chase();
        let (dx, dy) = self.ship_motion(&held);
        let part = 1.0 / SUBSTEPS as f32;
        let enemy_rate = |enemy: &Enemy| if enemy.kind.on_ground() { 1.0 } else { rate };
        for k in 1..=SUBSTEPS {
            self.ship.x += dx * part;
            self.ship.y += dy * part;
            for shot in &mut self.shots {
                shot.x += shot.vx * part;
                shot.y += shot.vy * part;
            }
            for bullet in &mut self.bullets {
                bullet.x += bullet.vx * part * rate;
                bullet.y += bullet.vy * part * rate;
            }
            let t = k as f32 * part;
            for enemy in &mut self.enemies {
                let rate = enemy_rate(enemy);
                enemy.advance(enemy.time + t * rate, part * rate);
            }
            for drop in &mut self.drops {
                drop.y += ITEM_SPEED * part;
            }
            for pod in self.pedestals.iter_mut().filter(|p| !p.stopped()) {
                pod.y = (pod.y + items::PEDESTAL_SPEED * part).min(items::PEDESTAL_Y);
            }
            event = event.max(self.collide(from));
        }
        for enemy in &mut self.enemies {
            enemy.time += enemy_rate(enemy);
            let age = enemy.time as u32;
            enemy.ticked = age != enemy.age;
            enemy.age = age;
        }
        self.clean_up();
        if self.bomb_steps > 0 {
            self.bullets.clear();
        }
        event.max(self.check_extra_life(from))
    }

    /// Whether the enemy world takes a whole step now: always at full
    /// pace, `CADET_RATE` of the steps in CADET.
    fn world_step(&mut self) -> bool {
        if self.full_world() {
            return true;
        }
        self.world += self.world_rate();
        let step = self.world >= 1.0;
        if step {
            self.world -= 1.0;
        }
        step
    }

    /// Count down timers; bring in a new ship (shielded in CADET) and, on
    /// a `world` step,
    /// waiting enemies.
    fn tick(&mut self, world: bool) {
        for pop in &mut self.pops {
            pop.steps -= 1;
        }
        self.pops.retain(|p| p.steps > 0);
        for enemy in &mut self.enemies {
            enemy.flash = enemy.flash.saturating_sub(1);
        }
        for mine in self.bullets.iter_mut().filter_map(|b| b.ttl.as_mut()) {
            *mine = mine.saturating_sub(1);
        }
        self.bullets.retain(|b| b.ttl != Some(0));
        if let Some(boss) = &mut self.boss {
            boss.flash = boss.flash.saturating_sub(1);
            // The hit point holds while the hit flashes (track D's part
            // flash), or until the next hit moves it.
            if boss.flash == 0 {
                boss.struck = None;
            }
            if boss.armoured != u32::MAX {
                boss.armoured = boss.armoured.saturating_add(1).min(u32::MAX - 1);
            }
            boss.armour_sound = boss.armour_sound.saturating_add(1);
            boss.refill();
        }
        self.bomb_steps = self.bomb_steps.saturating_sub(1);
        self.dilate = self.dilate.saturating_sub(1);
        self.lance = self.lance.saturating_sub(1);
        for timed in [&mut self.decoy, &mut self.pulse] {
            if let Some((_, _, steps)) = timed {
                *steps -= 1;
            }
            *timed = timed.filter(|t| t.2 > 0);
        }
        let grace = self.stats.grace;
        let rookie = self.rookie && self.stage < LAUNCH_SHIELD_UNTIL;
        let arriving = self.ship.respawn == 1 && self.lives > 0;
        if arriving {
            self.launched = self.launched.saturating_add(1);
        }
        let helped = self.help_shields(self.launched);
        let shielded = (self.pace == Pace::Cadet || rookie || helped) && !self.stats.no_shield;
        let ship = &mut self.ship;
        ship.invulnerable = ship.invulnerable.saturating_sub(1);
        if ship.respawn > 0 && self.lives > 0 {
            ship.respawn -= 1;
            if ship.respawn == 0 {
                (ship.x, ship.y) = SHIP_START;
                ship.invulnerable = INVULNERABLE_STEPS + grace;
                // A CADET ship comes shielded, and a helped one in zone 1.
                ship.shield |= shielded;
            }
        }
        if !world {
            return;
        }
        for formation in &mut self.formations {
            formation.age += 1;
        }
        let mut waiting = std::mem::take(&mut self.pending);
        for (steps, enemy) in &mut waiting {
            *steps = steps.saturating_sub(1);
            if *steps == 0 {
                self.enemies.push(*enemy);
            }
        }
        waiting.retain(|(steps, _)| *steps > 0);
        self.pending = waiting;
    }

    /// Run the leg's script, the warning, the boss and the pause after,
    /// the route, a dock's clock; the gate waits.
    fn advance_stage(&mut self, from: usize) -> Event {
        match self.leg {
            Leg::Waves => {
                self.wave_steps += 1;
                let rate = self.world_rate();
                self.clock +=
                    clock_at_rate(rate, self.wave_steps) - clock_at_rate(rate, self.wave_steps - 1);
                while let Some(&cue) = self
                    .script
                    .get(self.next_cue)
                    .filter(|c| c.at <= self.clock)
                {
                    let elite = cue.elite.or_else(|| self.promotion());
                    self.sector_elites += usize::from(elite.is_some());
                    self.spawn_led(cue.wave, cue.drop, elite);
                    self.next_cue += 1;
                }
                let clear = self.enemies.is_empty() && self.pending.is_empty();
                let steps = self.stage_steps();
                if self.clock >= steps && (clear || self.clock >= steps + LINGER_STEPS) {
                    self.leg = Leg::Warning(WARNING_STEPS);
                    // A warden's siren is half the zone boss's.
                    let siren = if self.is_final() {
                        Sound::BossWarning
                    } else {
                        Sound::WardenWarning
                    };
                    self.sound(siren, from);
                    return Event::BossWarning;
                }
            }
            Leg::Warning(steps) if steps > 1 => self.leg = Leg::Warning(steps - 1),
            Leg::Warning(_) => self.start_boss(),
            Leg::Boss => {}
            Leg::Salvage => {
                if self.salvage_resting() {
                    self.salvage_rest += 1;
                    if self.salvage_rest >= SALVAGE_STEPS {
                        self.leave_stage();
                    }
                }
            }
            Leg::Route(steps) => {
                let shown = steps.saturating_add(1);
                self.leg = Leg::Route(shown);
                if shown == ROUTE_WAIT {
                    self.sound(Sound::Route, from);
                    return Event::RouteOpen;
                }
            }
            Leg::Clear(steps) if steps > 1 => self.leg = Leg::Clear(steps - 1),
            Leg::Clear(_) => {
                self.start_stage(self.stage + 1);
                return if self.zone_leg() == 1 {
                    Event::ZoneStart
                } else {
                    Event::StageStart
                };
            }
            Leg::Dock(steps) if steps > 1 => self.leg = Leg::Dock(steps - 1),
            Leg::Dock(_) => self.leave_stage(),
            // The gate waits for the pilot (`pick_boon`, `bank`, `dive`),
            // or banks the run on the step after its news.
            Leg::Gate if self.banks_itself() && self.banked.is_none() => self.bank_now(),
            Leg::Gate => {}
        }
        Event::Nothing
    }

    /// The free shields left this zone: `None` while not rationed.
    pub fn free_shields_left(&self) -> Option<u32> {
        shield_supply(self.zone()).map(|supply| supply.saturating_sub(self.free_shields))
    }

    /// A free shield (a drop's, the rim's): on, if the ship has none, a
    /// curse allows it and the lap has one left.
    fn free_shield(&mut self) -> bool {
        if self.ship.shield || self.stats.no_shield || self.free_shields_left() == Some(0) {
            return false;
        }
        self.free_shields += 1;
        self.ship.shield = true;
        true
    }

    /// The shield on, unless a curse forbids it.
    fn shield_on(&mut self) {
        self.ship.shield = !self.stats.no_shield;
    }

    /// This leg's boss kind ([`boss_kind`]); leg C's is redrawn as the
    /// one kind that is neither leg B's nor the zone boss's, so the zone
    /// boss never meets the same kind twice in a row; leg D's is the
    /// map's ([`Map::boss`]).
    pub fn boss_kind(&self) -> BossKind {
        let last = self.map.boss;
        if self.is_final() {
            return last;
        }
        let kind = boss_kind(self.seed, self.stage);
        if self.zone_leg() + 1 != ZONE_LEGS || kind != last {
            return kind;
        }
        let before = boss_kind(self.seed, self.stage - 1);
        BossKind::ALL
            .into_iter()
            .find(|&k| k != last && k != before)
            .unwrap_or(kind)
    }

    /// Bring the leg's boss in now: on leg D the zone boss
    /// ([`Boss::zone_boss`], its hit points the zone's,
    /// [`zone_boss_hp`]), on a fight leg a warden ([`Boss::warden`],
    /// [`warden_of`]) from the leg's base danger; more for a strong ship
    /// (`GEAR_HP_DIV`); in CADET [`CADET_BOSS_HP`] of that.
    ///
    /// A plain zone boss's cap yields to the build rank read now
    /// ([`armour_steps_for`]); a champion keeps the zone's full cap. In
    /// CADET the cap and the par are [`CADET_ARMOR`] of NORMAL's, floor
    /// included: the time bonus pays for the build, not for the mode.
    pub fn start_boss(&mut self) {
        let (d, kind, zone) = (self.base(), self.boss_kind(), self.zone());
        let tint = self.champion_tint().filter(|_| self.is_final());
        let mut boss = if self.is_final() {
            let mut boss = Boss::zone_boss(d, kind, zone);
            boss.hp = zone_boss_hp(zone);
            if tint.is_none() {
                boss.armor_steps = armour_steps_for(boss.armor_steps, self.build_rank());
            }
            boss
        } else {
            Boss::warden(d, kind, zone, warden_of(self.seed, self.stage, zone))
        };
        let over = self
            .power()
            .saturating_sub(self.gear_free())
            .min(GEAR_HP_OVER_MAX);
        let mut hp = boss.hp * (GEAR_HP_DIV + over) / GEAR_HP_DIV;
        if self.pace == Pace::Cadet {
            hp = (hp * CADET_BOSS_HP.0 / CADET_BOSS_HP.1).max(1);
            boss.armor_steps = boss.armor_steps * CADET_ARMOR.0 / CADET_ARMOR.1;
            boss.par = boss.par * CADET_ARMOR.0 / CADET_ARMOR.1;
        }
        boss.set_hp(hp);
        if let Some(tint) = tint {
            boss.crown(tint);
        }
        self.boss = Some(boss);
        self.leg = Leg::Boss;
    }

    /// The nodes the next leg can be, left to right, with their lanes:
    /// after leg A every node of leg B, after leg B those its lane links
    /// to; empty after leg C (the boss follows) and past it.
    pub fn choices(&self) -> Vec<(usize, Node)> {
        if self.zone_leg() >= ZONE_LEGS - 1 {
            return Vec::new();
        }
        self.map.next(self.zone_leg(), self.lane)
    }

    /// Pick choice `index` of [`Field::choices`] (0 the leftmost) for
    /// the next leg: only on the route once it has shown `ROUTE_WAIT`
    /// steps ([`Field::choose_lane`]).
    pub fn choose(&mut self, index: usize) -> bool {
        match self.choices().get(index) {
            Some(&(lane, _)) => self.choose_lane(lane),
            None => false,
        }
    }

    /// Pick the next leg's node in `lane`, if the lane in play links to
    /// it: only on the route once it has shown `ROUTE_WAIT` steps. The
    /// jump follows; the pick ([`Field::next_node`]) holds until the next
    /// leg starts.
    pub fn choose_lane(&mut self, lane: usize) -> bool {
        let Leg::Route(shown) = self.leg else {
            return false;
        };
        if shown < ROUTE_WAIT {
            return false;
        }
        let Some(&(lane, node)) = self.choices().iter().find(|c| c.0 == lane) else {
            return false;
        };
        let from = self.sounds.len();
        self.next_node = Some(node);
        self.next_lane = Some(lane);
        self.leg = Leg::Clear(CLEAR_STEPS);
        self.sound(Sound::Pick, from);
        true
    }

    /// The leg is done: on to the route after legs A and B, straight to
    /// the jump after leg C (the boss comes next), to the gate after the
    /// zone boss.
    ///
    /// The closing set's pods and a shop's shelves go; a free pod of its
    /// own (a freighter's cargo, a swapped active) stays until the jump.
    fn leave_stage(&mut self) {
        let closing = self.closing_set;
        self.pedestals.retain(|p| p.price == 0 && p.set != closing);
        if self.is_final() {
            self.open_gate();
        } else if self.choices().is_empty() {
            self.next_node = Some(Node::Boss);
            self.next_lane = Some(MIDDLE);
            self.leg = Leg::Clear(CLEAR_STEPS);
        } else {
            self.leg = Leg::Route(0);
        }
    }

    /// The ship reaches the zone's gate: the boons on offer. Where the
    /// run banks itself ([`Field::bank_at`]) the next step banks it.
    fn open_gate(&mut self) {
        let from = self.sounds.len();
        let number = self.zone();
        self.pedestals.clear();
        self.bullets.clear();
        self.beacon = false;
        self.leg = Leg::Gate;
        let mut boons = Boon::offer(self.seed, number, self.lives);
        // THIN HULL takes the shields: no SHIELD REFIT card.
        if self.thin_hull() {
            boons.retain(|&b| b != Boon::ShieldRefit);
        }
        self.gate = Some(Gate {
            number,
            rung: Rung::at(number),
            boons,
            boon: None,
        });
        self.sound(Sound::Gate, from);
        self.queued = self.queued.max(Event::GateOpen);
    }

    /// The gate is one where the run banks itself: no boon, no choice.
    fn banks_itself(&self) -> bool {
        self.gate.as_ref().map(|g| g.number) == self.bank_at && self.bank_at.is_some()
    }

    /// Take boon `index` of the gate's: only at a gate, once. Then BANK
    /// and DIVE are open.
    pub fn pick_boon(&mut self, index: usize) -> bool {
        let Some(gate) = self.gate.as_mut().filter(|_| self.leg == Leg::Gate) else {
            return false;
        };
        if gate.boon.is_some() || self.banked.is_some() || self.bank_at == Some(gate.number) {
            return false;
        }
        let Some(&boon) = gate.boons.get(index) else {
            return false;
        };
        gate.boon = Some(boon);
        let from = self.sounds.len();
        match boon {
            Boon::ShieldRefit => self.shield_on(),
            Boon::Bombs => self.bombs = (self.bombs + zone::BOON_BOMBS).min(self.stats.bombs_max),
            Boon::Restock => self.restock = true,
            Boon::Ship => self.lives = (self.lives + 1).min(MAX_LIVES),
        }
        self.sound(Sound::Boon, from);
        true
    }

    /// BANK: end the run here as a clear, the score plus
    /// [`Field::bank_bonus`]. Only at a gate, once its boon is taken; the
    /// next step reports [`Event::GameOver`].
    pub fn bank(&mut self) -> bool {
        let open = self.gate.as_ref().is_some_and(Gate::open);
        if self.leg != Leg::Gate || !open || self.banked.is_some() {
            return false;
        }
        self.bank_now();
        true
    }

    /// Bank the run now.
    fn bank_now(&mut self) {
        let from = self.sounds.len();
        let bonus = self.bank_bonus();
        self.score = self.score.saturating_add(bonus);
        self.banked = Some(bonus);
        self.queued = Event::GameOver;
        self.sound(Sound::Bank, from);
    }

    /// A new zone begins (its leg A is starting): its own map (the same
    /// docks open), its pools (what was offered and left comes back; what
    /// was taken never), its free shields. A new late level sounds the
    /// danger up.
    fn enter_zone(&mut self, from: usize) {
        let zone = self.zone();
        if zone_of(self.stage - 1) == zone {
            return;
        }
        if late_level(zone) > late_level(zone - 1) {
            self.sound(Sound::DangerUp, from);
        }
        self.free_shields = 0;
        self.beacon = false;
        self.seen = self.claimed;
        self.map = Map::with(self.seed, zone, self.unlocks);
    }

    /// Start run leg `stage` from here, as [`Field::next_node`] (the
    /// node picked) or else [`Field::node`] says (leg D is always the
    /// zone boss): its waves (from the seed, the leg and its base danger
    /// alone), or a dock with no script; its station and clock. The
    /// in-leg ramp starts afresh. A new zone's leg A brings its map.
    pub fn start_stage(&mut self, stage: u32) {
        let from = self.sounds.len();
        self.stage = stage.max(1);
        if self.stage > 1 {
            self.enter_zone(from);
        }
        if let Some(node) = self.next_node.take() {
            self.node = node;
        }
        self.lane = self.next_lane.take().unwrap_or(match self.zone_leg() {
            1 | ZONE_LEGS => MIDDLE,
            _ => self.lane,
        });
        if self.is_final() {
            self.node = Node::Boss;
        } else if self.node == Node::Boss {
            self.node = self
                .map
                .node(self.zone_leg(), self.lane)
                .unwrap_or(Node::Normal);
        }
        // Flying the beacon lights it: this zone's boss comes as a
        // champion.
        self.beacon |= self.node == Node::Beacon;
        if self.stage <= RUN_STAGES && self.stage >= PLATE_FROM && self.node.fights() {
            self.act_two_fights += 1;
        }
        self.script = self.plan_script();
        self.wall_gap = None;
        self.reset_surge(from);
        self.sector_combat = 0;
        self.engaged = false;
        self.sector_elites = 0;
        self.sector_losses = 0;
        self.sector_bombs = 0;
        self.danger_peak = self.difficulty();
        self.clock = 0;
        self.wave_steps = 0;
        self.next_cue = 0;
        self.pedestals.clear();
        if self.stats.mantle {
            self.free_shield();
        }
        self.assist_shield();
        self.exit_armed = false;
        self.closing_set = 0;
        self.lay_station();
        // The boss's pods are drawn now, after the cargo, whatever the
        // fight brings.
        self.boss_offer = None;
        if self.node.fights() {
            self.boss_offer = Some((self.node, self.roll_boss_pods(self.boss_pods())));
        }
        if self.node.fights() {
            self.leg = Leg::Waves;
        } else {
            self.leg = Leg::Dock(DOCK_STEPS);
            self.open_dock();
        }
    }

    /// Steps of this leg's waves: [`STAGE_STEPS`], leg D's
    /// [`BOSS_LEG_STEPS`].
    pub fn stage_steps(&self) -> u32 {
        if self.is_final() {
            BOSS_LEG_STEPS
        } else {
            STAGE_STEPS
        }
    }

    /// The script of the leg at hand: its waves on the pace's budget
    /// (from the seed, the leg, its base danger and the pace alone), or
    /// none for a dock. Leg D keeps the waves that come before its
    /// [`BOSS_LEG_STEPS`] end.
    fn plan_script(&self) -> Vec<Cue> {
        if !self.node.fights() {
            return Vec::new();
        }
        let nest = self.node == Node::Nest;
        let rng = || plan_rng(self.seed, self.stage);
        let d = self.base();
        let (zone, leg) = (self.zone(), self.zone_leg());
        let full = stages::budget(d);
        let budget = match self.pace {
            Pace::Full => full,
            Pace::Cadet => {
                let full = stages::plan_leg(d, &mut rng(), zone, leg, full);
                let spent: u32 = full.iter().map(|p| p.block.cost).sum();
                (spent * CADET_BUDGET.0 / CADET_BUDGET.1).max(1)
            }
        };
        let mut cues = stages::generate_leg(d, &mut rng(), nest, zone, leg, budget);
        if self.is_final() {
            let last = BOSS_LEG_STEPS.saturating_sub(STAGE_STEPS - stages::LAST_CUE);
            cues.retain(|c| c.at <= last);
        }
        let guns = cues
            .iter_mut()
            .filter(|c| matches!(c.drop, Some(Pickup::Gun(_))));
        for (cue, family) in guns.zip(self.gun_pods()) {
            cue.drop = Some(Pickup::Gun(family));
        }
        cues
    }

    /// The letters of this sector's gun pods, in order, fixed from the
    /// start: teach, test, twist. Run sector 1 has the FAN first (the
    /// plain upgrade) and meets the RAY once; sector 2 meets the HOUND;
    /// from sector 3 every family comes once, shuffled from the seed and
    /// the sector alone ([`GUN_SALT`]).
    fn gun_pods(&self) -> [Family; 3] {
        use Family::{Fan, Hound, Ray};
        match self.run_sector() {
            1 => [Fan, Ray, Fan],
            2 => [Fan, Hound, Ray],
            sector => {
                let mut all = Family::ALL;
                let salt = u64::from(sector).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                Rng::with_seed(self.seed ^ stages::PLAN_SALT ^ GUN_SALT ^ salt).shuffle(&mut all);
                all
            }
        }
    }

    /// Bring in a dock's pods: a free pair to choose from (treasure from
    /// the cargo pool, the derelict's curses), a shop's shelves (three
    /// items and a service, each priced, each its own set), or both
    /// services to choose from (repair).
    fn open_dock(&mut self) {
        let middle = WIDTH / 2.0;
        let pair = [middle - items::PEDESTAL_GAP, middle + items::PEDESTAL_GAP];
        let mut pods: Vec<(Item, f32, u32)> = Vec::new();
        match self.node {
            Node::Treasure | Node::Derelict => {
                let pool = if self.node == Node::Treasure {
                    Pool::Cargo
                } else {
                    Pool::Derelict
                };
                let set = self.new_set();
                self.closing_set = set;
                let mut loot = self.loot(items::LOOT_DOCK);
                for x in pair {
                    if let Some(item) = items::roll(&mut loot, &mut self.seen, pool) {
                        pods.push((item, x, set));
                    }
                }
            }
            Node::Shop => {
                // A gate's RE-STOCK fills a fourth item shelf, once.
                let xs: &[f32] = if std::mem::take(&mut self.restock) {
                    &RESTOCK_XS
                } else {
                    &SHOP_XS
                };
                let (shelves, service_x) = xs.split_at(xs.len() - 1);
                let mut loot = self.loot(items::LOOT_DOCK);
                for &x in shelves {
                    if let Some(item) = items::roll(&mut loot, &mut self.seen, Pool::Shop) {
                        let set = self.new_set();
                        pods.push((item, x, set));
                    }
                }
                let mut loot = self.loot(items::LOOT_SERVICE);
                let service = Item::SERVICES[loot.usize(..Item::SERVICES.len())];
                let set = self.new_set();
                pods.push((service, service_x[0], set));
            }
            Node::Repair => {
                let set = self.new_set();
                self.closing_set = set;
                for (item, x) in Item::SERVICES.into_iter().zip(pair) {
                    pods.push((item, x, set));
                }
            }
            Node::Normal | Node::Hard | Node::Nest | Node::Beacon | Node::Boss => {}
        }
        let shop = self.node == Node::Shop;
        for (item, x, set) in pods {
            let mut pod = Pedestal::new(item, x, BOSS_Y, set);
            if shop {
                pod.price = items::price(item, self.stats.market);
            }
            self.pedestals.push(pod);
        }
    }

    /// Bring in a wave; its last enemy carries `drop`.
    pub fn spawn(&mut self, wave: Wave, drop: Option<Pickup>) {
        self.spawn_led(wave, drop, None);
    }

    /// Bring in a wave; its last enemy carries `drop` (scrap for a
    /// shield once a late lap's free shields are gone) and is an `elite`
    /// if there is one.
    pub fn spawn_led(&mut self, wave: Wave, drop: Option<Pickup>, elite: Option<Elite>) {
        // A late lap with no free shield left drops scrap instead.
        let drop = match drop {
            Some(Pickup::Shield) if self.free_shields_left() == Some(0) || self.thin_hull() => {
                Some(Pickup::Scrap)
            }
            drop => drop,
        };
        let d = self.difficulty();
        let speed = enemy_speed(d);
        let extra =
            extra_enemies(d) + late_extra(self.zone()) + self.crowded_extra() + self.surge_extra();
        let mut group: Vec<(u32, Enemy)> = Vec::new();
        match wave {
            Wave::Column { x, count } => {
                let path = Path::Line {
                    vx: 0.0,
                    vy: DART_SPEED * speed,
                };
                for i in 0..count + extra {
                    group.push((i * COLUMN_DELAY, Enemy::new(Kind::Dart, (x, -ENTRY), path)));
                }
            }
            Wave::Vee { x, arm } => {
                let arm = (arm + extra).min(VEE_ARM_MAX);
                let half = arm as f32 * VEE_DX + 8.0;
                let x = x.clamp(half.min(WIDTH / 2.0), (WIDTH - half).max(WIDTH / 2.0));
                let path = Path::Line {
                    vx: 0.0,
                    vy: DART_SPEED * speed,
                };
                group.push((0, Enemy::new(Kind::Dart, (x, -ENTRY), path)));
                for i in 1..=arm {
                    let (dx, y) = (i as f32 * VEE_DX, -ENTRY - i as f32 * VEE_DY);
                    group.push((0, Enemy::new(Kind::Dart, (x - dx, y), path)));
                    group.push((0, Enemy::new(Kind::Dart, (x + dx, y), path)));
                }
            }
            Wave::Sweep { left, y, count } => {
                let vx = SWEEP_SPEED * speed * if left { 1.0 } else { -1.0 };
                let x = if left { -ENTRY } else { WIDTH + ENTRY };
                let path = Path::Sweep { vx, dip: SWEEP_DIP };
                for i in 0..count + extra {
                    group.push((i * SWEEP_DELAY, Enemy::new(Kind::Sweeper, (x, y), path)));
                }
            }
            Wave::Turrets(guns) => {
                let path = Path::Line {
                    vx: 0.0,
                    vy: SCROLL_SPEED,
                };
                for &x in guns.xs() {
                    let mut turret = Enemy::new(Kind::Turret, (x, -ENTRY), path);
                    turret.fire_timer = fire_gap(d) / 2 + self.rng.u32(0..=fire_gap(d) / 2);
                    group.push((0, turret));
                }
            }
            Wave::Gunship { x } => {
                let path = Path::Hover {
                    vy: GUNSHIP_SPEED * speed,
                    stop: GUNSHIP_STOP,
                    wait: GUNSHIP_WAIT,
                };
                let mut gunship = Enemy::new(Kind::Gunship, (x, -ENTRY - 4.0), path);
                gunship.fire_timer = fire_gap(d) / 2;
                group.push((0, gunship));
            }
            Wave::Freighter { x } => {
                let path = Path::Hover {
                    vy: FREIGHTER_SPEED,
                    stop: FREIGHTER_STOP,
                    wait: FREIGHTER_WAIT,
                };
                group.push((0, Enemy::new(Kind::Freighter, (x, -ENTRY - 4.0), path)));
            }
            Wave::Layers { left, y, count } => {
                let vx = LAYER_SPEED * speed * if left { 1.0 } else { -1.0 };
                let x = if left { -ENTRY } else { WIDTH + ENTRY };
                let path = Path::Sweep { vx, dip: LAYER_DIP };
                for i in 0..count {
                    group.push((i * LAYER_DELAY, Enemy::new(Kind::Layer, (x, y), path)));
                }
            }
            Wave::Hunters { x, count } => {
                let path = Path::Chase {
                    vy: HUNTER_SPEED * speed,
                    max_vx: HUNTER_TURN * speed,
                };
                for i in 0..count {
                    group.push((
                        i * HUNTER_DELAY,
                        Enemy::new(Kind::Hunter, (x, -ENTRY), path),
                    ));
                }
            }
            Wave::Stackers { x, count } => {
                let path = Path::Hover {
                    vy: STACKER_SPEED * speed,
                    stop: STACK_Y,
                    wait: (STACK_LEAD + STACK_HOLD) as f32,
                };
                for i in 0..count {
                    // 0, +1, -1, +2, ... steps of `STACK_DX` from `x`.
                    let side = if i % 2 == 1 { 1.0 } else { -1.0 };
                    let dx = side * STACK_DX * i.div_ceil(2) as f32;
                    let at = ((x + dx).clamp(stages::X_MIN, stages::X_MAX), -ENTRY);
                    let mut stacker = Enemy::new(Kind::Stacker, at, path);
                    stacker.fire_timer = STACK_LEAD;
                    group.push((i * STACK_DELAY, stacker));
                }
            }
            Wave::Waller { left, y } => {
                let (w, _) = Kind::Waller.size();
                let vx = WALLER_SPEED * speed * if left { 1.0 } else { -1.0 };
                let x = if left {
                    -ENTRY - w / 2.0
                } else {
                    WIDTH + ENTRY + w / 2.0
                };
                let mut waller = Enemy::new(Kind::Waller, (x, y), Path::Line { vx, vy: 0.0 });
                waller.fire_timer = WALL_FIRST;
                group.push((0, waller));
            }
        }
        if let Some((_, last)) = group.last_mut() {
            last.carries = drop;
            if let Some(elite) = elite {
                last.promote(elite);
            }
        }
        let single_file = matches!(
            wave,
            Wave::Column { .. } | Wave::Sweep { .. } | Wave::Layers { .. } | Wave::Hunters { .. }
        );
        let spite = self.spite_share();
        let seed = self.seed;
        // A wave of two or more can be wiped out.
        let wave = if group.len() >= 2 {
            self.next_wave += 1;
            self.formations.push(Formation {
                wave: self.next_wave,
                left: group.len() as u32,
                escaped: false,
                age: 0,
                spread: group.iter().map(|g| g.0).max().unwrap_or(0),
            });
            self.waves += 1;
            self.next_wave
        } else {
            0
        };
        for (delay, enemy) in &mut group {
            enemy.wave = wave;
            enemy.id = self.next_id;
            self.next_id += 1;
            enemy.follower = single_file && *delay > 0;
            enemy.spite = enemy.avenges() && spite_roll(seed, enemy.id) < spite;
        }
        for (delay, enemy) in group {
            if delay == 0 {
                self.enemies.push(enemy);
            } else {
                self.pending.push((delay, enemy));
            }
        }
    }

    /// The ship's move this step, kept inside its bounds.
    fn ship_motion(&self, held: &Held) -> (f32, f32) {
        if !self.ship.in_play() {
            return (0.0, 0.0);
        }
        let axis = |minus: bool, plus: bool| match (minus, plus) {
            (true, false) => -1.0,
            (false, true) => 1.0,
            _ => 0.0,
        };
        let keys = (axis(held.left, held.right), axis(held.up, held.down));
        let (x, y) = self.ship.pos();
        let (speed, drag) = (self.stats.speed, self.stats.drag);
        let (dx, dy) = match held.target {
            Some((tx, ty)) if keys == (0.0, 0.0) => {
                ((tx - x).clamp(-drag, drag), (ty - y).clamp(-drag, drag))
            }
            _ => (keys.0 * speed, keys.1 * speed),
        };
        (
            (x + dx).clamp(SHIP_LEFT, SHIP_RIGHT) - x,
            (y + dy).clamp(PLAYER_TOP, SHIP_BOTTOM) - y,
        )
    }

    /// The seek a HOUND dart fired now carries: `HOUND_SEEK_STEPS` with
    /// the ship at or above `QUICK_LINE`, `HOUND_SEEK_LOW` below it.
    fn hound_seek(&self) -> u32 {
        if self.ship.y <= QUICK_LINE {
            HOUND_SEEK_STEPS
        } else {
            HOUND_SEEK_LOW
        }
    }

    /// A volley when the gun is ready: the held family's shots at its
    /// level ([`Family::volley`], made by [`Family::gun`] from the items'
    /// [`Field::stats`]), then plain wing shots straight up, at most
    /// `MAX_VOLLEY` in all.
    fn fire(&mut self, from: usize) {
        if self.cooldown > 0 || !self.ship.in_play() {
            return;
        }
        self.cooldown = self.stats.cooldown;
        let (family, level) = (self.ship.family, self.ship.level);
        let mut gun = family.gun(&self.stats, level);
        if self.has(Synergy::Skewer) {
            gun.mods.pierce += synergy::SKEWER_PIERCE;
        }
        let halo = self.has(Synergy::Halo);
        let volley = family.volley(level);
        let nose = self.ship.y - SHIP_H / 2.0;
        for &(dx, vx) in &volley {
            let mut shot = Shot::fired(&gun, (self.ship.x + dx, nose), vx);
            shot.from = Some(family);
            if family == Family::Hound {
                shot.seek = self.hound_seek();
            }
            self.add_shot(shot);
        }
        let wings = self
            .stats
            .wings
            .min(items::MAX_VOLLEY.saturating_sub(volley.len() as u32));
        for i in 0..wings {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let x = self.ship.x + side * WING_DX * (i / 2 + 1) as f32;
            let mut shot = Shot::fired(&self.stats, (x, nose + 4.0), 0.0);
            if halo {
                // HALO: the wing shots fan out, keeping their speed.
                let speed = self.stats.shot_speed;
                let angle = side * synergy::HALO_ANGLE;
                (shot.vx, shot.vy) = (speed * angle.sin(), -speed * angle.cos());
            }
            self.add_shot(shot);
        }
        self.sound(family.sound(), from);
    }

    /// The escort drones fire with the gun, every `DRONE_COOLDOWN` steps.
    fn drones_fire(&mut self, fire: bool) {
        self.drone_cooldown = self.drone_cooldown.saturating_sub(1);
        if !fire || self.drone_cooldown > 0 || !self.ship.in_play() || self.drones.is_empty() {
            return;
        }
        self.drone_cooldown = DRONE_COOLDOWN;
        for k in 0..self.drones.len() {
            let (x, y) = self.drones[k];
            self.add_shot(Shot::fired(&self.stats, (x, y - 4.0), 0.0));
        }
    }

    /// One drone for each the items give, each closing on its place
    /// beside the ship.
    fn follow_drones(&mut self) {
        let ship = self.ship.pos();
        self.drones.resize(self.stats.drones as usize, ship);
        for (drone, (dx, dy)) in self.drones.iter_mut().zip(DRONE_OFFSETS) {
            drone.0 += (ship.0 + dx - drone.0) * DRONE_FOLLOW;
            drone.1 += (ship.1 + dy - drone.1) * DRONE_FOLLOW;
        }
    }

    /// With a scrap magnet, drops near the ship move towards it.
    fn magnet(&mut self) {
        if !self.stats.magnet || !self.ship.in_play() {
            return;
        }
        let ship = self.ship.pos();
        for drop in &mut self.drops {
            let d = distance((drop.x, drop.y), ship);
            if d > 0.0 && d < MAGNET_RANGE {
                let step = MAGNET_SPEED.min(d);
                drop.x += (ship.0 - drop.x) / d * step;
                drop.y += (ship.1 - drop.y) / d * step;
            }
        }
    }

    /// Put a shot on the field unless `MAX_SHOTS` are there already.
    fn add_shot(&mut self, shot: Shot) {
        if self.shots.len() < MAX_SHOTS {
            self.shots.push(shot);
        }
    }

    /// Turn every seeking shot towards the nearest target within
    /// `HOMING_RANGE` (not the one it just hit), at most its `homing`
    /// angle a step, keeping its speed. A HOUND dart still seeking
    /// ([`Shot::seeking`], its shards too) takes the nearest small
    /// flier, and a heavy ([`Kind::plated`]) or the boss only when no
    /// small one is in range; when its seek runs out it turns at the
    /// items' own rate alone (with no SEEKER CHIP it flies straight).
    fn steer(&mut self) {
        let boss = self
            .boss
            .filter(|b| !b.entering())
            .map(|b| (BOSS_ID, (b.x, b.y), true));
        let targets: Vec<(u32, (f32, f32), bool)> = self
            .enemies
            .iter()
            .filter(|e| e.on_screen())
            .map(|e| (e.id, (e.x, e.y), e.kind.plated()))
            .chain(boss)
            .collect();
        let own = self.stats.mods.homing;
        // PACK: a seeking dart takes the boss as soon as a small flier.
        let pack = self.has(Synergy::Pack);
        for shot in self.shots.iter_mut().filter(|s| s.mods.homing > 0.0) {
            let seeking = shot.seeking();
            let nearest = |small: bool| {
                targets
                    .iter()
                    .filter(|&&(id, _, big)| {
                        let big = big && !(pack && id == BOSS_ID);
                        shot.last_hit != Some(id) && !(small && big)
                    })
                    .map(|&(_, at, _)| (distance(at, (shot.x, shot.y)), at))
                    .filter(|&(d, _)| d < HOMING_RANGE)
                    .min_by(|a, b| a.0.total_cmp(&b.0))
            };
            let near = if seeking {
                nearest(true).or_else(|| nearest(false))
            } else {
                nearest(false)
            };
            if let Some((_, (tx, ty))) = near {
                let heading = shot.vy.atan2(shot.vx);
                let wanted = (ty - shot.y).atan2(tx - shot.x);
                let off = (wanted - heading + PI).rem_euclid(TAU) - PI;
                let turned = heading + off.clamp(-shot.mods.homing, shot.mods.homing);
                let speed = shot.vx.hypot(shot.vy);
                (shot.vx, shot.vy) = (speed * turned.cos(), speed * turned.sin());
            }
            if seeking {
                shot.seek -= 1;
                if shot.seek == 0 {
                    shot.mods.homing = own;
                }
            }
        }
    }

    /// Turn every hunter above the aim point (the ship, or a decoy)
    /// towards it, at most its turn a step; past it (or with no ship) it
    /// goes straight on.
    fn chase(&mut self) {
        let playing = self.ship.in_play();
        let (x, y) = self.aim_point();
        for enemy in &mut self.enemies {
            if let Path::Chase { max_vx, .. } = enemy.path {
                enemy.vx = if playing && enemy.y < y {
                    (x - enemy.x).clamp(-max_vx, max_vx)
                } else {
                    0.0
                };
            }
        }
    }

    /// Whether a gun at `from` may fire: the ship is in play and not too
    /// close, no bomb is going off, the leg is not a safe one, and the gun
    /// is on the field.
    fn may_fire(&self, from: (f32, f32)) -> bool {
        self.ship.in_play()
            && self.bomb_steps == 0
            && !self.safe()
            && (0.0..=WIDTH).contains(&from.0)
            && (0.0..=HEIGHT).contains(&from.1)
            && distance(from, self.ship.pos()) >= SAFE_FIRE_DISTANCE
    }

    /// A bullet from `from` at the stage's speed, `turn` radians off the
    /// line to the ship.
    fn aimed(&mut self, from: (f32, f32), turn: f32) {
        let (x, y) = self.aim_point();
        let (dx, dy) = (x - from.0, y - from.1);
        let angle = dx.atan2(dy) + turn;
        self.shoot(from, angle);
    }

    /// A bullet from `from` at the stage's speed, `angle` radians from
    /// straight down (positive to the right).
    fn shoot(&mut self, from: (f32, f32), angle: f32) {
        let speed = bullet_speed(self.difficulty()) * self.stats.bullet_mul;
        self.bullets.push(Bullet {
            x: from.0,
            y: from.1,
            vx: speed * angle.sin(),
            vy: speed * angle.cos(),
            ttl: None,
            revenge: false,
        });
    }

    /// Where enemy guns aim: the decoy while one is out, else the ship.
    pub fn aim_point(&self) -> (f32, f32) {
        match self.decoy {
            Some((x, y, _)) => (x, y),
            None => self.ship.pos(),
        }
    }

    /// Aimed bullets from `enemy`, these `turns` off the line to the aim
    /// point, and one more `GUNNER_TURN` off it (to a side of its own)
    /// from a gunner.
    fn volley(&mut self, enemy: &Enemy, turns: &[f32]) {
        let from = (enemy.x, enemy.y);
        for &turn in turns {
            self.aimed(from, turn);
        }
        if enemy.elite == Some(Elite::Gunner) {
            let side = if enemy.id.is_multiple_of(2) {
                -1.0
            } else {
                1.0
            };
            self.aimed(from, side * GUNNER_TURN);
        }
    }

    /// Every enemy whose gun is due fires. Guns count on the steps their
    /// enemy's path moved on a whole step (ground guns on each `beat`).
    fn enemies_fire(&mut self, beat: bool) {
        let d = self.difficulty();
        for i in 0..self.enemies.len() {
            let enemy = self.enemies[i];
            let from = (enemy.x, enemy.y);
            let due = |age: u32| enemy.ticked && enemy.age == age;
            let gunner = enemy.elite == Some(Elite::Gunner);
            match enemy.kind {
                Kind::Dart => {
                    let armed = d >= DART_FIRE_FROM || gunner;
                    if armed && due(DART_FIRE_AGE) && self.may_fire(from) {
                        self.volley(&enemy, &[0.0]);
                    }
                }
                Kind::Sweeper => {
                    let Path::Sweep { vx, .. } = enemy.path else {
                        continue;
                    };
                    let half = (sweep_span(vx) / 2.0) as u32;
                    let armed = d >= SWEEP_FIRE_FROM || gunner;
                    if armed && due(half) && self.may_fire(from) {
                        self.volley(&enemy, &[0.0]);
                    }
                }
                Kind::Freighter | Kind::Hunter => {}
                Kind::Stacker => self.stacker_fire(i),
                Kind::Waller => self.waller_fire(i),
                Kind::Layer => {
                    let laying = enemy.age > 0 && enemy.age.is_multiple_of(MINE_GAP);
                    if enemy.ticked && laying && self.may_fire(from) {
                        self.bullets.push(Bullet {
                            x: from.0,
                            y: from.1,
                            vx: 0.0,
                            vy: SCROLL_SPEED,
                            ttl: Some(MINE_STEPS),
                            revenge: false,
                        });
                    }
                }
                Kind::Gunship | Kind::Turret => {
                    let ready = match enemy.kind {
                        Kind::Gunship => enemy.hovering(),
                        _ => enemy.y < TURRET_FIRE_LINE,
                    };
                    let counts = if enemy.kind.on_ground() {
                        beat
                    } else {
                        enemy.ticked
                    };
                    if !ready || !self.may_fire(from) || !counts {
                        continue;
                    }
                    let timer = &mut self.enemies[i].fire_timer;
                    *timer = timer.saturating_sub(1);
                    if *timer > 0 {
                        continue;
                    }
                    *timer = fire_gap(d);
                    if enemy.kind == Kind::Gunship {
                        self.volley(&enemy, &[-GUNSHIP_SPREAD, 0.0, GUNSHIP_SPREAD]);
                    } else {
                        self.volley(&enemy, &[0.0]);
                    }
                }
            }
        }
    }

    /// A STACKER holding at `STACK_Y` counts its glow down and then fires
    /// its one stack: three bullets on the line to the aim point at
    /// `STACK_SPEEDS`, aimed once (a gunner adds one more at the middle
    /// speed, `GUNNER_TURN` off). Where a gun may not fire (too near the
    /// ship, a bomb) the stack is lost, never fired late.
    fn stacker_fire(&mut self, i: usize) {
        let enemy = self.enemies[i];
        if !enemy.ticked || !enemy.hovering() || enemy.fire_timer == 0 {
            return;
        }
        self.enemies[i].fire_timer -= 1;
        let from = (enemy.x, enemy.y);
        if self.enemies[i].fire_timer > 0 || !self.may_fire(from) {
            return;
        }
        let (x, y) = self.aim_point();
        let angle = (x - from.0).atan2(y - from.1);
        let mul = self.stats.bullet_mul;
        let mut stack: Vec<(f32, f32)> = STACK_SPEEDS.iter().map(|&v| (angle, v)).collect();
        if enemy.elite == Some(Elite::Gunner) {
            let side = if enemy.id.is_multiple_of(2) {
                -1.0
            } else {
                1.0
            };
            stack.push((angle + side * GUNNER_TURN, STACK_SPEEDS[1]));
        }
        for (angle, speed) in stack {
            self.bullets.push(Bullet {
                x: from.0,
                y: from.1,
                vx: speed * mul * angle.sin(),
                vy: speed * mul * angle.cos(),
                ttl: None,
                revenge: false,
            });
        }
    }

    /// A WALLER on the field counts down to its next wall: `WALL_LEAD`
    /// steps ahead it fixes the gap (at most `WALL_SHIFT` px from the last
    /// gap fixed, `WALL_EDGE` px or more from either side, from a hash so
    /// it draws on no generator); at 0 the wall drops where a gun may fire
    /// (else it is lost), and only while the field stays within
    /// `BULLETS_READABLE` (else it waits a step).
    fn waller_fire(&mut self, i: usize) {
        let enemy = self.enemies[i];
        let on_field = (0.0..=WIDTH).contains(&enemy.x);
        if !enemy.ticked || !on_field {
            return;
        }
        let timer = enemy.fire_timer.saturating_sub(1);
        self.enemies[i].fire_timer = timer;
        if timer == WALL_LEAD || (timer < WALL_LEAD && enemy.gap.is_none()) {
            let roll = scrap_roll(
                self.seed ^ WALL_SALT,
                enemy.id.wrapping_mul(4_099) ^ enemy.age,
            );
            let last = self.wall_gap.unwrap_or(WIDTH / 2.0);
            let gap = (last + WALL_SHIFT * (2.0 * roll - 1.0)).clamp(WALL_EDGE, WIDTH - WALL_EDGE);
            self.enemies[i].gap = Some(gap);
            self.wall_gap = Some(gap);
        }
        if timer > 0 {
            return;
        }
        let gap = self.enemies[i].gap.unwrap_or(WIDTH / 2.0);
        let wall = wall_xs(gap);
        if self.may_fire((enemy.x, enemy.y)) && self.bullets.len() + wall.len() > BULLETS_READABLE {
            // Too many bullets to read: the wall waits.
            self.enemies[i].fire_timer = 1;
            return;
        }
        self.enemies[i].fire_timer = WALL_GAP_STEPS;
        self.enemies[i].gap = None;
        if !self.may_fire((enemy.x, enemy.y)) {
            return;
        }
        let speed = WALL_SPEED * self.stats.bullet_mul;
        for x in wall {
            self.bullets.push(Bullet {
                x,
                y: enemy.y,
                vx: 0.0,
                vy: speed,
                ttl: None,
                revenge: false,
            });
        }
    }

    /// Move the boss and fire its attack, a level harder once it rages
    /// (at `DANGER_MAX` once the final overloads), holding fire in a
    /// phase break; a phase past its clock sheds to its line, and the
    /// last one's boss escapes.
    fn boss_act(&mut self, from: usize) -> Event {
        let Some(mut boss) = self.boss else {
            return Event::Nothing;
        };
        if boss.leaving {
            boss.y -= BOSS_LEAVE_SPEED;
            self.boss = Some(boss);
            if boss.y < -boss.size().1 {
                return self.escaped(from);
            }
            return Event::Nothing;
        }
        let d = if self.overloaded() {
            DANGER_MAX
        } else {
            let rage = if boss.raging() { RAGE_BONUS } else { 0 };
            (self.difficulty() + rage + boss.tint_danger()).min(DANGER_MAX)
        };
        if boss.entering() {
            boss.y = (boss.y + BOSS_ENTER_SPEED).min(BOSS_Y);
            if !boss.entering() {
                // At its height: the phase's count starts clean, and the
                // core (or a posed attack's part) opens.
                boss.spoiled = false;
                boss.lit = true;
                if boss.kind == BossKind::Core || boss.posed(boss.attack) {
                    self.sound(Sound::Tell, from);
                }
            }
            self.boss = Some(boss);
            return Event::Nothing;
        }
        if boss.breaking == 0 && boss.phase_steps() >= boss.phase_limit {
            self.boss = Some(boss);
            self.phase_timed_out(from);
            return Event::Nothing;
        }
        boss.sway += 1;
        boss.x = WIDTH / 2.0 + BOSS_SWAY * (TAU * boss.sway as f32 / BOSS_SWAY_STEPS).sin();
        if boss.breaking > 0 {
            // The break: no fire and no clock; the next attack's tell as
            // it ends.
            boss.breaking -= 1;
            if boss.breaking == 0 && boss.posed(boss.attack) {
                self.sound(Sound::Tell, from);
            }
            self.boss = Some(boss);
            return Event::Nothing;
        }
        if boss.rotates() {
            boss.attack_left = boss.attack_left.saturating_sub(1);
        }
        if boss.attack_left == 0 {
            let attacks = boss.kind.attacks(boss.zone);
            let now = attacks.iter().position(|&a| a == boss.attack);
            boss.attack = attacks[now.map_or(0, |i| (i + 1) % attacks.len())];
            boss.attack_left = ATTACK_STEPS;
            boss.volley_timer = ATTACK_LEAD;
            boss.stream_left = 0;
            if boss.posed(boss.attack) {
                self.sound(Sound::Tell, from);
            }
        }
        boss.volley_timer = boss.volley_timer.saturating_sub(1);
        let muzzle = boss.muzzle();
        if boss.volley_timer == 0 {
            boss.volleys += 1;
            match boss.attack {
                Attack::Fan => {
                    boss.volley_timer = boss.gap(fan_gap(d), FAN_GAP_FLOOR);
                    if self.may_fire(muzzle) {
                        let turn = if boss.volleys.is_multiple_of(2) {
                            0.5
                        } else {
                            0.0
                        };
                        for angle in fan_angles(fan_count(d), turn) {
                            self.shoot(muzzle, angle);
                        }
                    }
                }
                Attack::Stream => {
                    boss.volley_timer = boss.gap(stream_gap(d), STREAM_GAP_FLOOR);
                    boss.stream_left = STREAM_SHOTS;
                    boss.stream_timer = 0;
                }
                Attack::Sweep => {
                    boss.volley_timer = boss.gap(SWEEP_GAP, 0);
                    boss.stream_left = SWEEP_SHOTS;
                    boss.stream_timer = 0;
                }
                Attack::Ring => {
                    boss.volley_timer = boss.gap(RING_GAP, 0);
                    if self.may_fire(muzzle) {
                        let turn = if boss.volleys.is_multiple_of(2) {
                            0.5
                        } else {
                            0.0
                        };
                        for angle in ring_angles(ring_count(d), turn) {
                            self.shoot(muzzle, angle);
                        }
                    }
                }
                Attack::Spawn => {
                    boss.volley_timer = boss.gap(SPAWN_GAP, 0);
                    if self.may_fire(muzzle) {
                        self.launch(&boss);
                    }
                }
            }
        }
        if boss.stream_left > 0 {
            boss.stream_timer = boss.stream_timer.saturating_sub(1);
            if boss.stream_timer == 0 {
                boss.stream_left -= 1;
                let sweep = boss.attack == Attack::Sweep;
                boss.stream_timer = if sweep { SWEEP_SPACING } else { STREAM_SPACING };
                if self.may_fire(muzzle) && sweep {
                    let shot = SWEEP_SHOTS - 1 - boss.stream_left;
                    let back = boss.volleys.is_multiple_of(2);
                    self.shoot(muzzle, sweep_angle(shot, back));
                } else if self.may_fire(muzzle) {
                    self.aimed(muzzle, 0.0);
                }
            }
        }
        self.boss = Some(boss);
        Event::Nothing
    }

    /// The boss got away: it pays the share of it the pilot destroyed
    /// ([`escape_share`]) of its points (no chain) and of its scrap,
    /// banked at once, with a tally that says so; no NO-HIT, no time
    /// bonus. A warden leaves one pod (or the route, when none is
    /// left), a zone boss none, and its leg still ends, at the gate
    /// (round sixteen decision 4; round seventeen 2.2 and decision 4).
    fn escaped(&mut self, _from: usize) -> Event {
        let Some(boss) = self.boss.take() else {
            return Event::BossEscaped;
        };
        let zone_boss = boss.phase_count > 1;
        let share = escape_share(&boss);
        let tenths = |n: u64| n * u64::from(share) / 10;
        let points = self.deep(tenths(boss_points(self.base())));
        let scrap = tenths(u64::from(BOSS_SCRAP * boss.pay())) as u32;
        self.score = self.score.saturating_add(points);
        for _ in 0..scrap {
            self.gain_scrap();
        }
        self.boss_ends.push(BossEnd {
            escaped: true,
            steps: boss.sway,
            share_tenths: share,
            points,
            scrap,
            x: boss.x,
            y: boss.y,
            ..BossEnd::default()
        });
        self.tally = Some(Tally {
            sector: self.run_sector(),
            boss: points,
            steps: boss.sway,
            escaped: Some(share),
            ..Tally::default()
        });
        if !zone_boss && self.offer_pods(1, true) {
            self.open_salvage();
        } else {
            self.leave_stage();
        }
        Event::BossEscaped
    }

    /// The phase in play ran out its clock: an earlier phase sheds to
    /// its line and breaks, with no bonus; on the last the boss climbs
    /// away.
    fn phase_timed_out(&mut self, from: usize) {
        let Some(boss) = self.boss.as_mut() else {
            return;
        };
        self.phase_ends.push(PhaseEnd {
            phase: boss.phase,
            timed_out: true,
            no_hit: false,
            bonus: 0,
            x: boss.x,
            y: boss.y,
        });
        if boss.phase >= boss.phase_count {
            boss.leaving = true;
            self.sound(Sound::BossEscaped, from);
        } else {
            let line = boss.phase_line();
            boss.shed = boss.shed.saturating_add(boss.hp.saturating_sub(line));
            boss.hp = boss.hp.min(line);
            self.next_phase(from);
        }
    }

    /// The boss crosses into its next phase: every enemy bullet clears,
    /// it holds fire `PHASE_BREAK_STEPS`, then fires the phase's attack.
    fn next_phase(&mut self, from: usize) {
        let Some(boss) = self.boss.as_mut() else {
            return;
        };
        boss.phase += 1;
        boss.breaking = PHASE_BREAK_STEPS;
        boss.phase_start = boss.sway + PHASE_BREAK_STEPS;
        boss.spoiled = false;
        // A first form's third phase starts its turns at its first.
        boss.attack = boss.kind.attacks(boss.zone)[0];
        boss.attack = boss.phase_attack();
        boss.attack_left = ATTACK_STEPS;
        boss.volley_timer = ATTACK_LEAD;
        boss.stream_left = 0;
        self.bullets.clear();
        self.sound(Sound::PhaseBreak, from);
    }

    /// What NO-HIT pays for the phase in play if it is cleared now: a
    /// warden's [`WARDEN_NO_HIT`] at the depth multiplier, or 0 after a
    /// hit or a bomb. A zone boss's phases pay nothing (round
    /// seventeen): its whole fight pays [`NO_HIT_POINTS`] as it falls.
    fn no_hit_bonus(&self, boss: &Boss) -> u64 {
        if boss.spoiled || boss.phase_count > 1 {
            return 0;
        }
        self.deep(WARDEN_NO_HIT * u64::from(boss.pay()))
    }

    /// The phase in play was cleared by damage: its end is reported
    /// (`no_hit` true for a phase with no hit and no bomb, whatever it
    /// paid), and a warden's NO-HIT counted and sounded. What it pays is
    /// returned, for the caller to score.
    fn phase_cleared(&mut self, from: usize) -> u64 {
        let Some(boss) = self.boss else {
            return 0;
        };
        let bonus = self.no_hit_bonus(&boss);
        self.phase_ends.push(PhaseEnd {
            phase: boss.phase,
            timed_out: false,
            no_hit: !boss.spoiled,
            bonus,
            x: boss.x,
            y: boss.y,
        });
        if !boss.spoiled && bonus > 0 {
            self.sound(Sound::NoHit, from);
            if let Some(boss) = self.boss.as_mut() {
                boss.clean += 1;
                boss.paid = boss.paid.saturating_add(bonus);
            }
        }
        bonus
    }

    /// The carrier launches up to `SPAWN_COUNT` darts from its sides, as
    /// long as fewer than `MINIONS_MAX` enemies are on the field.
    fn launch(&mut self, boss: &Boss) {
        let path = Path::Line {
            vx: 0.0,
            vy: DART_SPEED * enemy_speed(self.difficulty()),
        };
        let room = MINIONS_MAX.saturating_sub(self.enemies.len());
        let (_, y) = boss.muzzle();
        let worthless = self.overloaded();
        for side in [-1.0, 1.0].into_iter().take(SPAWN_COUNT.min(room)) {
            let mut dart = Enemy::new(Kind::Dart, (boss.x + side * SPAWN_DX, y), path);
            dart.minion = true;
            dart.worthless = worthless;
            dart.id = self.next_id;
            self.next_id += 1;
            self.enemies.push(dart);
        }
    }

    /// Drop a bomb: clear the bullets, hurt everything on the field. False
    /// (and nothing happens) without bombs or a ship.
    pub fn bomb(&mut self) -> bool {
        if self.bombs == 0 || !self.ship.in_play() || self.lives == 0 {
            return false;
        }
        let from = self.sounds.len();
        self.bombs -= 1;
        self.sector_bombs += 1;
        self.bomb_steps = BOMB_STEPS;
        self.bullets.clear();
        self.sound(Sound::Bomb, from);
        // No NO-HIT for a phase a bomb helped.
        self.spoil_no_hit(from);
        let mut i = 0;
        while i < self.enemies.len() {
            if self.enemies[i].on_screen() && self.damage(i, BOMB_DAMAGE, from) {
                continue;
            }
            i += 1;
        }
        if self.boss.is_some_and(|b| !b.entering()) {
            let event = self.hurt_boss(BOMB_BOSS_DAMAGE, None, from);
            self.queued = self.queued.max(event);
        }
        // Its kills score at the chain's multiplier, then it drops a
        // tier.
        self.drop_tier(from);
        true
    }

    /// The charge that fills the active held, if one is.
    pub fn full_charge(&self) -> Option<u32> {
        match self.active?.info().slot {
            Slot::Active { charge } => Some(charge),
            _ => None,
        }
    }

    /// Fire the active: false (and nothing happens) without an active, a
    /// full charge or a ship. What it brings is reported by the next step.
    pub fn use_active(&mut self) -> bool {
        let (Some(item), Some(full)) = (self.active, self.full_charge()) else {
            return false;
        };
        if self.charge < full || !self.ship.in_play() || self.lives == 0 {
            return false;
        }
        let from = self.sounds.len();
        self.charge = 0;
        self.sound(Sound::Active, from);
        let (x, y) = self.ship.pos();
        match item {
            Item::PulseWave => self.pulse_at((x, y), PULSE_RADIUS, from),
            Item::Dilator => self.dilate = DILATE_STEPS,
            Item::Lance => self.lance = LANCE_STEPS,
            Item::Decoy => self.decoy = Some((x, y, DECOY_STEPS)),
            Item::MissileRack => self.missiles(),
            _ => {}
        }
        true
    }

    /// Kills charge the active, with a chime once it is full.
    fn gain_charge(&mut self, amount: u32, from: usize) {
        let Some(full) = self.full_charge() else {
            return;
        };
        if self.charge < full {
            self.charge = (self.charge + amount).min(full);
            if self.charge == full {
                self.sound(Sound::Charged, from);
            }
        }
    }

    /// A ring of `radius` from `at`: bullets inside it go, enemies it
    /// reaches (and the boss) take `PULSE_DAMAGE`.
    fn pulse_at(&mut self, at: (f32, f32), radius: f32, from: usize) {
        self.pulse = Some((at.0, at.1, PULSE_STEPS));
        self.pulse_wide = radius > PULSE_RADIUS;
        self.bullets.retain(|b| distance((b.x, b.y), at) >= radius);
        let mut i = 0;
        while i < self.enemies.len() {
            let enemy = &self.enemies[i];
            let reached = enemy.on_screen() && enemy.rect().touches_circle(at, radius);
            if reached && self.damage(i, PULSE_DAMAGE, from) {
                continue;
            }
            i += 1;
        }
        if self
            .boss
            .is_some_and(|b| !b.entering() && b.rect().touches_circle(at, radius))
        {
            let rect = self.boss.map(|b| b.rect());
            let near = rect.map(|r| (at.0.clamp(r.x, r.x + r.w), at.1.clamp(r.y, r.y + r.h)));
            let event = self.hurt_boss(PULSE_DAMAGE, near, from);
            self.queued = self.queued.max(event);
        }
    }

    /// A fan of `MISSILES` seeking shots from the gun the items make.
    fn missiles(&mut self) {
        let at = (self.ship.x, self.ship.y - SHIP_H / 2.0);
        let speed = self.stats.shot_speed;
        let first = -MISSILE_FAN * (MISSILES - 1) as f32 / 2.0;
        for k in 0..MISSILES {
            let heading = first + k as f32 * MISSILE_FAN;
            let mut shot = Shot::fired(&self.stats, at, speed * heading.sin());
            shot.vy = -speed * heading.cos();
            shot.mods.homing = shot.mods.homing.max(MISSILE_HOMING);
            self.add_shot(shot);
        }
    }

    /// The lance's beam: from the ship's nose to the top of the field.
    pub fn lance_beam(&self) -> FRect {
        let (x, y) = self.ship.pos();
        FRect::new(x - LANCE_W / 2.0, 0.0, LANCE_W, y - SHIP_H / 2.0)
    }

    /// While the lance runs, every `LANCE_EVERY` steps it hurts everything
    /// in its beam, the boss too.
    fn lance_tick(&mut self, from: usize) -> Event {
        if self.lance == 0 || !self.lance.is_multiple_of(LANCE_EVERY) || !self.ship.in_play() {
            return Event::Nothing;
        }
        let beam = self.lance_beam();
        let mut i = 0;
        while i < self.enemies.len() {
            if self.enemies[i].rect().overlaps(&beam) && self.damage(i, LANCE_DAMAGE, from) {
                continue;
            }
            i += 1;
        }
        if self
            .boss
            .is_some_and(|b| !b.entering() && b.rect().overlaps(&beam))
        {
            let bottom = self.boss.map(|b| b.rect().y + b.rect().h);
            let at = bottom.map(|y| (self.ship.x, y));
            return self.hurt_boss(LANCE_DAMAGE, at, from);
        }
        Event::Nothing
    }

    /// Burning enemies (and the boss) take `BURN_DAMAGE` every
    /// `BURN_EVERY` steps.
    fn burn_tick(&mut self, from: usize) -> Event {
        let mut i = 0;
        while i < self.enemies.len() {
            let enemy = &mut self.enemies[i];
            if enemy.burn > 0 {
                enemy.burn -= 1;
                if enemy.burn.is_multiple_of(BURN_EVERY) && self.damage(i, BURN_DAMAGE, from) {
                    continue;
                }
            }
            i += 1;
        }
        if let Some(boss) = &mut self.boss
            && boss.burn > 0
        {
            boss.burn -= 1;
            if boss.burn.is_multiple_of(BURN_EVERY) {
                return self.hurt_boss(BURN_DAMAGE, None, from);
            }
        }
        Event::Nothing
    }

    /// `count` scrap drops round `at`, spread `SCRAP_SCATTER` either side.
    fn drop_scrap(&mut self, at: (f32, f32), count: u32) {
        for k in 0..count {
            let dx = if count > 1 {
                SCRAP_SCATTER * (2.0 * k as f32 / (count - 1) as f32 - 1.0)
            } else {
                0.0
            };
            let dy = if k % 2 == 1 { -4.0 } else { 0.0 };
            self.drops.push(Drop {
                item: Pickup::Scrap,
                x: (at.0 + dx).clamp(ITEM_SIZE, WIDTH - ITEM_SIZE),
                y: at.1 + dy,
            });
        }
    }

    /// A fresh id for a set of pods.
    fn new_set(&mut self) -> u32 {
        self.next_set += 1;
        self.next_set
    }

    /// One of wave `wave`'s enemies is gone: shot down at `at`, or away
    /// (`None`). The last one shot down of a wave none got away from,
    /// within [`WIPE_STEPS`] of its last enemy coming in, wipes it out:
    /// its award ([`wipe_award`]) comes where it fell.
    fn leave_wave(&mut self, wave: u32, at: Option<(f32, f32)>, from: usize) {
        let Some(k) = self.formations.iter().position(|f| f.wave == wave) else {
            return;
        };
        let formation = &mut self.formations[k];
        formation.left = formation.left.saturating_sub(1);
        formation.escaped |= at.is_none();
        if formation.left > 0 {
            return;
        }
        let formation = self.formations.remove(k);
        let steps = formation.age.saturating_sub(formation.spread);
        let Some(at) = at.filter(|_| !formation.escaped && steps <= WIPE_STEPS) else {
            return;
        };
        let award = match wipe_award(self.seed, wave, self.stats.salvage) {
            // Charge with no active held would be lost: scrap instead.
            Award::Charge(_) if self.active.is_none() => SALVAGE_AWARD,
            award => award,
        };
        self.wipe_count += 1;
        self.wipes.push(Wipe {
            x: at.0,
            y: at.1,
            award,
            steps,
        });
        let drop = |item| Drop {
            item,
            x: at.0.clamp(ITEM_SIZE, WIDTH - ITEM_SIZE),
            y: at.1,
        };
        match award {
            Award::Nothing => {}
            Award::Scrap(count) => self.drop_scrap(at, count),
            Award::Charge(amount) => self.gain_charge(amount, from),
            Award::Bomb => self.drops.push(drop(Pickup::Bomb)),
            Award::Shield if self.free_shields_left() == Some(0) || self.thin_hull() => {
                self.drop_scrap(at, 2);
            }
            Award::Shield => self.drops.push(drop(Pickup::Shield)),
        }
    }

    /// The waves wiped out since the last call, for the game to show.
    pub fn take_wipes(&mut self) -> Vec<Wipe> {
        std::mem::take(&mut self.wipes)
    }

    /// The boss phases ended since the last call, for the game to show.
    pub fn take_phases(&mut self) -> Vec<PhaseEnd> {
        std::mem::take(&mut self.phase_ends)
    }

    /// The boss fights ended (fallen or escaped) since the last call,
    /// for the game's tally and pops.
    pub fn take_boss_ends(&mut self) -> Vec<BossEnd> {
        std::mem::take(&mut self.boss_ends)
    }

    /// The synergies formed since the last call, for the game's banner.
    pub fn take_synergies(&mut self) -> Vec<Synergy> {
        std::mem::take(&mut self.formed)
    }

    /// The reach of the pulse showing ([`Field::pulse`]): `PULSE_RADIUS`,
    /// twice that for BACKLASH's plating pulse.
    pub fn pulse_radius(&self) -> f32 {
        if self.pulse_wide {
            PULSE_RADIUS * synergy::BACKLASH_REACH
        } else {
            PULSE_RADIUS
        }
    }

    /// Note the synergies formed since `before` (the ones held then):
    /// they wait for the game's banner. Whether any formed: the pickup
    /// then sounds [`Sound::Synergy`] in place of its own sound.
    fn note_synergies(&mut self, before: &[Synergy]) -> bool {
        let new: Vec<Synergy> = self
            .synergies()
            .into_iter()
            .filter(|s| !before.contains(s))
            .collect();
        let formed = !new.is_empty();
        self.formed.extend(new);
        formed
    }

    /// Each coming wall of a WALLER whose gap is fixed (`WALL_LEAD` steps
    /// ahead): its gap's centre (field x) and the world steps before it
    /// drops, for the dotted marker.
    pub fn wall_marks(&self) -> Vec<(f32, u32)> {
        self.enemies
            .iter()
            .filter(|e| e.kind == Kind::Waller)
            .filter_map(|e| e.gap.map(|gap| (gap, e.fire_timer)))
            .collect()
    }

    /// The boss challenge beacon was lit this zone (its leg C node
    /// flown): the zone boss comes as a champion of
    /// [`Field::champion_tint`]. It goes out at the gate.
    pub fn beacon_lit(&self) -> bool {
        self.beacon
    }

    /// Light this zone's beacon as flying its node does (for tests and
    /// tools; play lights it as the beacon leg starts).
    pub fn light_beacon(&mut self) {
        self.beacon = true;
    }

    /// The tint this zone's boss comes in, readable before it spawns:
    /// `None` while the beacon is unlit.
    pub fn champion_tint(&self) -> Option<Tint> {
        self.beacon.then(|| Tint::of(self.seed, self.zone()))
    }

    /// This zone's beacon, for the lane map: the tint its champion
    /// would wear, if its map offers one (lit or not).
    pub fn zone_beacon(&self) -> Option<Tint> {
        self.map.beacon().map(|_| Tint::of(self.seed, self.zone()))
    }

    /// The next zone's beacon, for the gate's DIVE card: the tint its
    /// champion would wear, if its map offers one.
    pub fn next_zone_beacon(&self) -> Option<Tint> {
        let zone = self.zone() + 1;
        Map::new(self.seed, zone)
            .beacon()
            .map(|_| Tint::of(self.seed, zone))
    }

    /// The next zone's boss, for the gate's DIVE card: its kind and its
    /// plate label in that zone.
    pub fn next_zone_boss(&self) -> (BossKind, &'static str) {
        let zone = self.zone() + 1;
        let kind = Map::new(self.seed, zone).boss;
        (kind, kind.label(zone))
    }

    /// Hit enemy `index` for `amount`; true if it blew up (and is gone).
    fn damage(&mut self, index: usize, amount: u32, from: usize) -> bool {
        self.damage_by(index, amount, from, None)
    }

    /// What `amount` leaves after plated enemy `index`'s plate: `PLATE`
    /// less, at least 1. When the plate ate some, a spark at its bottom
    /// edge (at `x`, or its middle) and a clink, at most one in
    /// `CLINK_GAP` steps.
    fn plate(&mut self, index: usize, amount: u32, x: Option<f32>, from: usize) -> u32 {
        let eaten = PLATE.min(amount.saturating_sub(1));
        if eaten > 0 {
            let enemy = &self.enemies[index];
            let rect = enemy.rect();
            let x = x.unwrap_or(enemy.x).clamp(rect.x, rect.x + rect.w);
            self.sparks.push((x, rect.y + rect.h));
            if self.clink_wait == 0 {
                self.clink_wait = CLINK_GAP;
                self.sound(Sound::Clink, from);
            }
        }
        amount - eaten
    }

    /// [`Field::damage`] by a shot `by` (it passes plating if keen; its
    /// x places the sparks), or by anything else (`None`).
    fn damage_by(&mut self, index: usize, amount: u32, from: usize, by: Option<&Shot>) -> bool {
        let keen = by.is_some_and(|s| s.mods.keen);
        let amount = if self.is_plated(&self.enemies[index]) && !keen {
            self.plate(index, amount, by.map(|s| s.x), from)
        } else {
            amount
        };
        let enemy = &mut self.enemies[index];
        let warded = amount.min(enemy.ward);
        enemy.ward -= warded;
        enemy.hp = enemy.hp.saturating_sub(amount - warded);
        enemy.flash = FLASH_STEPS;
        if enemy.hp > 0 {
            self.sound(Sound::Hit, from);
            return false;
        }
        let enemy = self.enemies.remove(index);
        // A boss's minions add links but never fill the gauge, so a
        // carrier's launches cannot be farmed; they are never quick.
        let mul = self.link(1, !enemy.minion, from);
        // Every gun's kills can be quick, a HOUND dart's too (round ten:
        // its low seek, `HOUND_SEEK_LOW`, keeps the low pilot's edge off).
        let quick = self.quick(&enemy);
        let points = if enemy.worthless {
            0
        } else {
            self.deep(enemy.kind.points() * u64::from(mul * if quick { QUICK_MUL } else { 1 }))
        };
        self.score = self.score.saturating_add(points);
        self.pops.push(Pop {
            x: enemy.x,
            y: enemy.y,
            steps: POP_STEPS,
            big: matches!(enemy.kind, Kind::Gunship | Kind::Freighter),
            points,
            mul,
            quick,
            full: false,
        });
        let at = (enemy.x, enemy.y);
        self.revenge(&enemy);
        self.surge_kill(&enemy);
        if enemy.elite.is_some() {
            self.second_wind(at);
        }
        self.leave_wave(enemy.wave, Some(at), from);
        if let Some(item) = enemy.carries {
            self.drops.push(Drop {
                item,
                x: enemy.x.clamp(ITEM_SIZE, WIDTH - ITEM_SIZE),
                y: enemy.y,
            });
        } else if enemy.elite.is_some() {
            // An elite always drops something.
            self.drop_scrap(at, ELITE_SCRAP);
        }
        self.gain_charge(self.stats.charge_gain, from);
        match enemy.kind {
            _ if enemy.minion => {}
            Kind::Gunship => self.drop_scrap(at, GUNSHIP_SCRAP),
            Kind::Freighter => {
                self.drop_scrap(at, FREIGHTER_SCRAP);
                self.offer_cargo(at);
            }
            kind => {
                let chance = if kind == Kind::Turret {
                    SCRAP_CHANCE_TURRET
                } else {
                    SCRAP_CHANCE_SMALL
                };
                if scrap_roll(self.seed, enemy.id) < chance {
                    self.drop_scrap(at, 1);
                }
            }
        }
        let blast = if enemy.elite.is_some() {
            Sound::EliteDown
        } else {
            Sound::Explosion
        };
        self.sound(blast, from);
        true
    }

    /// From `REVENGE_ZONE`, or a spite enemy on lap 1, a dying flier
    /// fires one aimed bullet, within the rules of [`REVENGE_ZONE`],
    /// faster on later laps ([`REVENGE_SPEEDUP`]).
    fn revenge(&mut self, enemy: &Enemy) {
        let flying = self.bullets.iter().filter(|b| b.revenge).count();
        let from = (enemy.x, enemy.y);
        let silent = !self.avenging(enemy)
            || flying >= REVENGE_MAX
            || !self.may_fire(from)
            || distance(from, self.ship.pos()) < revenge_distance(self.zone());
        #[cfg(test)]
        self.avenged.push((enemy.id, !silent));
        if silent {
            return;
        }
        let late = revenge_speed_max(self.zone()) - REVENGE_SPEED_MAX;
        let speed =
            (bullet_speed(self.difficulty()) * self.stats.bullet_mul).min(REVENGE_SPEED_MAX) + late;
        let (x, y) = self.aim_point();
        let angle = (x - from.0).atan2(y - from.1);
        self.bullets.push(Bullet {
            x: from.0,
            y: from.1,
            vx: speed * angle.sin(),
            vy: speed * angle.cos(),
            ttl: None,
            revenge: true,
        });
    }

    /// SECOND WIND: a shot-down elite at `at` fires a ring
    /// ([`Field::wind_ring`] bullets, or a SURGE's ring when larger) at
    /// [`fracture::WIND_SPEED`] of the leg's bullet speed, where a gun
    /// may fire (never within `SAFE_FIRE_DISTANCE` of the ship, nor in a
    /// bomb) and only while the ring keeps the field under
    /// `BULLETS_READABLE`.
    fn second_wind(&mut self, at: (f32, f32)) {
        let count = self.wind_ring().max(self.surge_ring());
        if count == 0
            || !self.may_fire(at)
            || self.bullets.len() + count as usize > BULLETS_READABLE
        {
            return;
        }
        let speed = bullet_speed(self.difficulty()) * self.stats.bullet_mul * fracture::WIND_SPEED;
        for angle in ring_angles(count, 0.5) {
            self.bullets.push(Bullet {
                x: at.0,
                y: at.1,
                vx: speed * angle.sin(),
                vy: speed * angle.cos(),
                ttl: None,
                revenge: false,
            });
        }
    }

    /// Whether `enemy` fires revenge as it dies, for its kind, the lap
    /// and its spite flag (from [`REVENGE_ZONE`] every flier, before it
    /// the spite fliers), whatever the distance and the moment.
    fn avenging(&self, enemy: &Enemy) -> bool {
        (self.zone() >= REVENGE_ZONE || enemy.spite) && enemy.avenges()
    }

    /// Whether a kill of `enemy` fires back, as its core shows (lit: it
    /// may; dark: it never does). True for a flier that fires revenge
    /// (`Field::revenge`'s kind, lap and spite rules) at least
    /// [`revenge_distance`] less [`DEFUSE_MARGIN`] from the ship, or
    /// from where the next ship comes in ([`SHIP_START`]) while it is
    /// away. The moment's silences (`REVENGE_MAX` flying, a bomb, a
    /// lull, the ship away) do not show: they would flicker every core
    /// at once. So a lit core is a warning that may not fire, and a dark
    /// one a promise that holds through the next step.
    pub fn fires_back_now(&self, enemy: &Enemy) -> bool {
        let ship = if self.ship.in_play() {
            self.ship.pos()
        } else {
            SHIP_START
        };
        let near = revenge_distance(self.zone()) - DEFUSE_MARGIN;
        self.avenging(enemy) && distance((enemy.x, enemy.y), ship) >= near
    }

    /// Whether shooting `enemy` down now is a quick kill: young, the
    /// ship in play at or above `QUICK_LINE`, not a minion nor a
    /// follower.
    fn quick(&self, enemy: &Enemy) -> bool {
        !enemy.minion
            && !enemy.follower
            && enemy.age < QUICK_AGE
            && self.ship.in_play()
            && self.ship.y <= QUICK_LINE
    }

    /// Add `links` to the chain (filling its gauge if `refill`), with a
    /// sound at a new tier; the multiplier to score with. Nothing while
    /// the ship is out of play: a lost ship's chain stays broken.
    fn link(&mut self, links: u32, refill: bool, from: usize) -> u32 {
        let before = self.chain.mul();
        if !self.ship.in_play() {
            // Kills by what a lost ship left behind (shots in flight,
            // burns, missiles) wait out its respawn with no chain.
            return before;
        }
        let tier = self.chain.tier();
        self.chain.add(links, refill);
        let mul = self.chain.mul();
        if self.chain.tier() > tier {
            self.sound(Sound::ChainUp(mul), from);
        }
        mul
    }

    /// The chain breaks: no links, an empty gauge.
    fn break_chain(&mut self, from: usize) {
        if self.chain.links >= CHAIN_BREAK_SOUND {
            self.sound(Sound::ChainBreak, from);
        }
        self.chain.links = 0;
        self.chain.gauge = 0;
    }

    /// The chain drops one tier ([`Chain::floor_below`]), its gauge
    /// refilled to `CHAIN_DROP_GAUGE` if links remain; a multiplier lost
    /// sounds.
    fn drop_tier(&mut self, from: usize) {
        let tier = self.chain.tier();
        self.chain.links = self.chain.floor_below();
        self.chain.gauge = if self.chain.links > 0 {
            CHAIN_DROP_GAUGE
        } else {
            0
        };
        if tier >= 1 {
            self.sound(Sound::ChainDrop(self.chain.mul()), from);
        }
    }

    /// Whether the chain's gauge drains now: in the sector's waves once
    /// its first enemy has come on screen, and in a boss fight while the
    /// boss is not coming down; never in the warning, the salvage, the
    /// route, the jump, a dock or the victory.
    pub fn chain_draining(&self) -> bool {
        match self.leg {
            Leg::Waves => self.engaged,
            Leg::Boss => self.boss.is_some_and(|b| !b.entering()),
            _ => false,
        }
    }

    /// Steps the chain's gauge loses a step while it drains: one, or
    /// `CHAIN_LOW_DRAIN` with the ship below `QUICK_LINE`.
    pub fn chain_drain(&self) -> u32 {
        if self.ship.y > QUICK_LINE {
            CHAIN_LOW_DRAIN
        } else {
            1
        }
    }

    /// The gauge burns: a chain is on and draining at the low rate (the
    /// ship below `QUICK_LINE`).
    pub fn gauge_burning(&self) -> bool {
        self.chain.links > 0 && self.chain_draining() && self.chain_drain() > 1
    }

    /// The chain is on and its gauge held by [`CADET_LULL_DRAIN`].
    pub fn gauge_holding(&self) -> bool {
        self.chain.links > 0 && self.chain_draining() && self.lull_hold()
    }

    /// A lull: in the sector's waves, engaged (its first enemy has come
    /// on screen), with no enemy on screen. At any pace and height, so
    /// the game can say when CADET's gauge waits and NORMAL's does not.
    pub fn in_lull(&self) -> bool {
        self.leg == Leg::Waves && self.engaged && !self.enemies.iter().any(Enemy::on_screen)
    }

    /// Whether [`CADET_LULL_DRAIN`] holds the gauge now: in CADET, in a
    /// lull ([`Field::in_lull`]), the ship at or above `QUICK_LINE`.
    fn lull_hold(&self) -> bool {
        self.pace == Pace::Cadet && self.ship.y <= QUICK_LINE && self.in_lull()
    }

    /// The chain's gauge drains a step ([`Field::chain_drain`]; in a
    /// CADET lull up high only on [`CADET_LULL_DRAIN`]'s share of steps);
    /// empty, the chain drops a tier.
    fn drain_chain(&mut self, from: usize) {
        if !self.engaged && self.leg == Leg::Waves && self.enemies.iter().any(Enemy::on_screen) {
            self.engaged = true;
        }
        if self.chain.links == 0 || !self.chain_draining() {
            self.lull = 0;
            return;
        }
        if self.lull_hold() {
            // Drain on `n` steps in `d`: the `d`-th held step costs one.
            let (n, d) = CADET_LULL_DRAIN;
            self.lull += n;
            if self.lull < d {
                return;
            }
            self.lull -= d;
        } else {
            self.lull = 0;
        }
        self.chain.gauge = self.chain.gauge.saturating_sub(self.chain_drain());
        if self.chain.gauge == 0 {
            self.drop_tier(from);
        }
    }

    /// Hit the boss for `amount` at `at` (a field point, `None` for a
    /// bomb or a burn), under its damage cap; damage past its phase's
    /// line is lost, and crossing the line breaks to the next phase.
    /// When it falls the stage is clear.
    fn hurt_boss(&mut self, amount: u32, at: Option<(f32, f32)>, from: usize) -> Event {
        let Some(boss) = self.boss.as_mut().filter(|b| !b.leaving) else {
            return Event::Nothing;
        };
        if let Some((x, y)) = at {
            let offset = |d: f32| d.round().clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16;
            boss.struck = Some((offset(x - boss.x), offset(y - boss.y)));
        }
        boss.flash = FLASH_STEPS;
        // Hit points set from outside a fight (tests) put it in its
        // phase at once.
        boss.phase = boss.phase_of_hp();
        let (dealt, capped) = boss.armour(amount);
        let mut armour = false;
        if capped > 0 {
            boss.capped = boss.capped.saturating_add(capped);
            boss.armoured = 0;
            if boss.armour_sound >= ARMOUR_SOUND_GAP {
                boss.armour_sound = 0;
                armour = true;
            }
        }
        let line = boss.phase_line();
        boss.hp = boss.hp.saturating_sub(dealt).max(line);
        let crossed = line > 0 && boss.hp == line && boss.phase < boss.phase_count;
        let hp = boss.hp;
        if armour {
            self.sound(Sound::Armour, from);
        }
        if crossed {
            let bonus = self.phase_cleared(from);
            self.score = self.score.saturating_add(bonus);
            self.next_phase(from);
        }
        if hp > 0 {
            self.sound(Sound::Hit, from);
            return Event::Nothing;
        }
        let last_bonus = self.phase_cleared(from);
        let Some(boss) = self.boss.take() else {
            return Event::Nothing;
        };
        self.cleared = true;
        let mul = self.link(CHAIN_BOSS_LINKS, true, from);
        let points = self.deep(boss_points(self.base()) * u64::from(mul));
        let tally = self.tally_for(&boss, points);
        // The earlier phases' NO-HIT scored as they ended.
        let owed = tally
            .bonus()
            .saturating_sub(boss.paid.saturating_sub(last_bonus));
        self.score = self.score.saturating_add(points.saturating_add(owed));
        self.tally = Some(tally);
        self.bullets.clear();
        for (i, (dx, dy)) in [
            (0.0, 0.0),
            (-20.0, -6.0),
            (20.0, 4.0),
            (-8.0, 10.0),
            (12.0, -10.0),
        ]
        .into_iter()
        .enumerate()
        {
            // The first carries the boss's points.
            let first = i == 0;
            self.pops.push(Pop {
                x: boss.x + dx,
                y: boss.y + dy,
                steps: POP_STEPS * 2,
                big: true,
                points: if first { points } else { 0 },
                mul: if first { mul } else { 0 },
                quick: false,
                full: false,
            });
        }
        if let Some(full) = self.full_charge()
            && self.charge < full
        {
            self.charge = full;
            self.sound(Sound::Charged, from);
        }
        let scrap = BOSS_SCRAP * boss.pay();
        self.drop_scrap((boss.x, boss.y), scrap);
        self.boss_ends.push(BossEnd {
            fell: true,
            escaped: false,
            steps: boss.sway,
            time_bonus: tally.time_bonus,
            no_hit_bonus: tally.no_hit,
            share_tenths: 10,
            points,
            scrap,
            x: boss.x,
            y: boss.y,
        });
        // A zone boss's whole-fight NO-HIT sounds as it pays (a warden's
        // sounded with its phase).
        if boss.phase_count > 1 && tally.no_hit > 0 {
            self.sound(Sound::NoHit, from);
        }
        // A pool run short is topped up with refits: a boss always leaves
        // pods (round fourteen; the gun pod it left before is gone). The
        // zone boss's salvage leads to the gate.
        self.offer_pods(self.boss_pods(), true);
        self.open_salvage();
        self.sound(Sound::BossDown, from);
        Event::StageClear
    }

    /// What the fall of `boss`, worth `points`, pays on top: NO MISS (no
    /// ship lost this sector; double on a hard node or a nest) and NO
    /// BOMB, by the run's sector number, the chain held (none after a
    /// lost ship: its chain is broken), its NO-HIT (a zone boss's whole
    /// fight, [`NO_HIT_POINTS`]; a warden's phase) and its time under
    /// par ([`time_bonus_for`]; round seventeen).
    fn tally_for(&self, boss: &Boss, points: u64) -> Tally {
        let warden = boss.phase_count == 1;
        let sector = self.run_sector();
        let hard = matches!(self.node, Node::Hard | Node::Nest);
        let no_miss = NO_MISS_POINTS * u64::from(sector * if hard { NO_MISS_HARD_MUL } else { 1 });
        Tally {
            sector,
            boss: points,
            no_miss: if self.sector_losses == 0 {
                self.deep(no_miss)
            } else {
                0
            },
            no_bomb: if self.sector_bombs == 0 {
                self.deep(NO_BOMB_POINTS * u64::from(sector))
            } else {
                0
            },
            chain: self.chain.links,
            chain_mul: self.chain.mul(),
            chain_bonus: self.deep(
                u64::from(self.chain.links) * CHAIN_TALLY_POINTS * u64::from(self.chain.mul()),
            ),
            steps: boss.sway,
            time_bonus: self.deep(time_bonus_for(boss.par, boss.sway)),
            // A warden's one phase paid as it ended (just now).
            no_hit: if warden {
                boss.paid
            } else if boss.lit {
                self.deep(NO_HIT_POINTS * u64::from(boss.pay()))
            } else {
                0
            },
            escaped: None,
        }
    }

    /// This sector's loot stream for draw site `site` ([`items::LOOT_BOSS`]
    /// and the rest): from the lap's seed, the sector and the site alone,
    /// so what a sector offers never depends on what came before it in
    /// the fights, only on the seed and the items already offered.
    pub(crate) fn loot(&self, site: u64) -> Rng {
        let stage = u64::from(self.stage).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let site = site.wrapping_mul(0xD1B5_4A32_D192_ED03);
        Rng::with_seed(self.seed ^ items::LOOT_SALT ^ stage ^ site)
    }

    /// How many pods this sector's boss leaves: a warden two, three on
    /// a hard node; the zone boss [`ZONE_BOSS_PODS`], and a champion
    /// [`CHAMPION_PODS`] more.
    fn boss_pods(&self) -> u32 {
        match self.node {
            Node::Boss if self.beacon => ZONE_BOSS_PODS + CHAMPION_PODS,
            Node::Boss => ZONE_BOSS_PODS,
            Node::Hard => 3,
            _ => 2,
        }
    }

    /// The zone boss's pods of quality 2 or more: one, and a champion's
    /// [`CHAMPION_PODS`] more.
    fn zone_boss_rare(&self) -> u32 {
        1 + if self.beacon { CHAMPION_PODS } else { 0 }
    }

    /// Draw `count` items from the boss pool (the rare ones first in a
    /// nest) from this sector's boss stream, marked seen.
    fn roll_boss_pods(&mut self, count: u32) -> Vec<Item> {
        let mut loot = self.loot(items::LOOT_BOSS);
        let rare_boss = self.zone_boss_rare() as usize;
        let mut offers = Vec::new();
        for _ in 0..count {
            let seen = &mut self.seen;
            // A nest's pods are rare; the zone boss's first is quality 2
            // or more (a champion's extra pods too).
            let rare = match self.node {
                Node::Nest => {
                    items::roll_where(&mut loot, seen, Pool::Boss, |i| i.info().quality == 3)
                }
                Node::Boss if offers.len() < rare_boss => {
                    items::roll_where(&mut loot, seen, Pool::Boss, |i| i.info().quality >= 2)
                }
                _ => None,
            };
            offers.extend(rare.or_else(|| items::roll(&mut loot, seen, Pool::Boss)));
        }
        offers
    }

    /// Leave the boss's pods where the boss fell, one set to take one
    /// from: two, three on a hard node. False when the pool is used up.
    /// (The boss's fall tops its pods up: [`Field::offer_pods`].)
    #[cfg(test)]
    fn offer_items(&mut self) -> bool {
        self.offer_pods(self.boss_pods(), false)
    }

    /// Leave up to `count` of the boss's pods (the ones drawn as the
    /// sector started, or fresh ones from its stream once those are
    /// offered), one set to take one from; with `top_up`, a pool run short
    /// (a late lap, most items taken) fills the set with refits
    /// ([`Item::SERVICES`], never marked seen) up to `count`, at most one
    /// of each. False when nothing is left.
    fn offer_pods(&mut self, count: u32, top_up: bool) -> bool {
        let mut offers = match self.boss_offer.take() {
            Some((node, offers)) if node == self.node => offers,
            _ => self.roll_boss_pods(count),
        };
        offers.truncate(count as usize);
        if top_up {
            let mut refits = Item::SERVICES;
            self.loot(items::LOOT_SERVICE).shuffle(&mut refits);
            let short = (count as usize).saturating_sub(offers.len());
            offers.extend(refits.into_iter().take(short));
        }
        let (middle, gap) = (WIDTH / 2.0, items::PEDESTAL_GAP);
        let xs: &[f32] = match offers.len() {
            1 => &[middle],
            2 => &[middle - gap, middle + gap],
            3 => &[middle - gap, middle, middle + gap],
            _ => &[
                middle - 1.5 * gap,
                middle - 0.5 * gap,
                middle + 0.5 * gap,
                middle + 1.5 * gap,
            ],
        };
        let set = self.new_set();
        self.closing_set = set;
        for (&item, &x) in offers.iter().zip(xs) {
            self.pedestals.push(Pedestal::new(item, x, BOSS_Y, set));
        }
        !offers.is_empty()
    }

    /// A shot-down freighter's pod, with this stage's cargo item, coming
    /// down from `at`; a bomb when the cargo pool was used up.
    fn offer_cargo(&mut self, (x, y): (f32, f32)) {
        match self.cargo.take() {
            Some(item) => {
                let set = self.new_set();
                let half = items::PEDESTAL_SIZE;
                let x = x.clamp(half, WIDTH - half);
                self.pedestals.push(Pedestal::new(item, x, y, set));
            }
            None => self.drops.push(Drop {
                item: Pickup::Bomb,
                x: x.clamp(ITEM_SIZE, WIDTH - ITEM_SIZE),
                y,
            }),
        }
    }

    /// Take an item: a passive or a curse for the rest of the run (the gun
    /// changes at once), a service used now, or the active, fully charged, leaving the one held before in
    /// a pod where the ship is, so it can be taken back.
    pub fn take_item(&mut self, item: Item) {
        let from = self.sounds.len();
        let before = self.synergies();
        if !item.is_service() {
            self.seen |= item.bit();
            self.claimed |= item.bit();
        }
        match item.info().slot {
            Slot::Active { charge } => {
                if let Some(old) = self.active.replace(item) {
                    let set = self.new_set();
                    let (x, y) = self.ship.pos();
                    self.pedestals.push(Pedestal::new(old, x, y, set));
                }
                self.charge = charge;
            }
            Slot::Passive | Slot::Curse => {
                self.items.push(item);
                self.restat();
            }
            Slot::Service => {}
        }
        match item {
            Item::SpareParts => {
                self.bombs = (self.bombs + SPARE_BOMBS).min(self.stats.bombs_max);
                self.shield_on();
            }
            Item::ShieldRefit => self.shield_on(),
            Item::BombRefill => self.bombs = self.bombs.max(START_BOMBS).min(self.stats.bombs_max),
            _ => {}
        }
        // A curse's cap holds at once.
        self.bombs = self.bombs.min(self.stats.bombs_max);
        if self.stats.no_shield {
            self.ship.shield = false;
        }
        self.taken = Some(item);
        // A synergy formed sounds in place of the item (as EliteDown
        // does of Explosion).
        let sound = if self.note_synergies(&before) {
            Sound::Synergy
        } else {
            Sound::Item
        };
        self.sound(sound, from);
        // More power can raise the danger: it sounds.
        self.raise_peak(from);
    }

    /// An arcing hit on `target` jumps to the nearest other enemy within
    /// `ARC_RANGE` for `ARC_SHARE` of `damage` (FORK STORM: to the two
    /// nearest; WILDFIRE: setting each burning).
    fn arc_from(&mut self, target: &Enemy, damage: u32, from: usize) {
        let mut near: Vec<(u32, f32)> = self
            .enemies
            .iter()
            .filter(|e| e.id != target.id && e.on_screen())
            .map(|e| (e.id, distance((e.x, e.y), (target.x, target.y))))
            .filter(|&(_, d)| d < ARC_RANGE)
            .collect();
        near.sort_by(|a, b| a.1.total_cmp(&b.1));
        let forks = if self.has(Synergy::ForkStorm) { 2 } else { 1 };
        let burns = self.has(Synergy::Wildfire);
        let share = ((damage as f32 * ARC_SHARE).round() as u32).max(1);
        for &(id, _) in near.iter().take(forks) {
            // By id: the first jump may have shot an enemy down.
            let Some(k) = self.enemies.iter().position(|e| e.id == id) else {
                continue;
            };
            if burns {
                self.enemies[k].burn = BURN_STEPS;
            }
            self.damage(k, share, from);
        }
    }

    /// Everything that meets after a part of a step.
    fn collide(&mut self, from: usize) -> Event {
        let mut event = Event::Nothing;
        let mut fragments = Vec::new();
        let mut i = 0;
        while i < self.shots.len() {
            let shot = self.shots[i];
            let rect = shot.rect();
            if let Some(j) = self
                .enemies
                .iter()
                .position(|e| shot.last_hit != Some(e.id) && e.rect().overlaps(&rect))
            {
                let target = self.enemies[j];
                let id = target.id;
                if shot.mods.burn {
                    self.enemies[j].burn = BURN_STEPS;
                }
                self.damage_by(j, shot.damage, from, Some(&shot));
                if shot.mods.arc {
                    self.arc_from(&target, shot.damage, from);
                }
                fragments.extend(shot.fragments(id));
                if shot.mods.pierce > 0 {
                    let shot = &mut self.shots[i];
                    shot.mods.pierce -= 1;
                    shot.last_hit = Some(id);
                    i += 1;
                } else {
                    self.shots.remove(i);
                }
                continue;
            }
            if shot.last_hit != Some(BOSS_ID)
                && self
                    .boss
                    .is_some_and(|b| !b.entering() && b.rect().overlaps(&rect))
            {
                self.shots.remove(i);
                if shot.mods.burn
                    && let Some(boss) = &mut self.boss
                {
                    boss.burn = BURN_STEPS;
                }
                fragments.extend(shot.fragments(BOSS_ID));
                // Hitting the boss keeps the chain alive (not once the
                // final overloads).
                if self.chain.links > 0 && !self.overloaded() {
                    self.chain.gauge = CHAIN_STEPS;
                }
                event = event.max(self.hurt_boss(shot.damage, Some((shot.x, shot.y)), from));
                continue;
            }
            i += 1;
        }
        for shot in fragments {
            self.add_shot(shot);
        }
        if !self.ship.in_play() {
            return event;
        }
        let ship = self.ship.pos();
        if let Some(i) = self
            .drops
            .iter()
            .position(|d| distance((d.x, d.y), ship) < PICKUP_DISTANCE)
        {
            let drop = self.drops.remove(i);
            self.collect(drop.item, from);
        }
        // A pod at rest, armed and paid for: taking it takes its set away
        // and spends its price; taking the boss's pair, or a choose-one
        // dock's, ends the salvage or the dock (so does buying a shop out).
        let scrap = self.scrap;
        if let Some(&pod) = self.pedestals.iter().find(|p| {
            p.stopped()
                && p.armed
                && p.price <= scrap
                && distance((p.x, p.y), ship) < items::PEDESTAL_REACH
        }) {
            self.scrap -= pod.price;
            self.pedestals.retain(|p| p.set != pod.set);
            self.take_item(pod.item);
            let closing = pod.set == self.closing_set;
            let sold_out = matches!(self.leg, Leg::Dock(_)) && self.pedestals.is_empty();
            if matches!(self.leg, Leg::Salvage | Leg::Dock(_)) && (closing || sold_out) {
                self.leave_stage();
            }
            event = event.max(Event::ItemTaken);
        }
        for pod in &mut self.pedestals {
            pod.armed |= distance((pod.x, pod.y), ship) > items::PEDESTAL_ARM;
        }
        if self.exit_open() {
            let away = distance(ship, EXIT);
            if away > EXIT_REACH + EXIT_ARM {
                self.exit_armed = true;
            } else if self.exit_armed && away < EXIT_REACH {
                self.leave_stage();
            }
        }
        if !self.vulnerable() {
            return event;
        }
        let hit = self.stats.hit;
        let reach = hit + BULLET_R;
        if let Some(i) = self
            .bullets
            .iter()
            .position(|b| distance((b.x, b.y), ship) < reach)
        {
            self.bullets.remove(i);
            return event.max(self.hit_ship(from));
        }
        if let Some(i) = self
            .enemies
            .iter()
            .position(|e| !e.kind.on_ground() && e.rect().touches_circle(ship, hit))
        {
            self.damage(i, RAM_DAMAGE, from);
            return event.max(self.hit_ship(from));
        }
        if self
            .boss
            .is_some_and(|b| b.rect().touches_circle(ship, hit))
        {
            return event.max(self.hit_ship(from));
        }
        event
    }

    /// One scrap drop's worth: `scrap_per_drop` more, up to
    /// `SCRAP_MAX`, past which it pays `SCRAP_POINTS`.
    fn gain_scrap(&mut self) {
        if self.scrap < SCRAP_MAX {
            self.scrap = (self.scrap + self.stats.scrap_per_drop).min(SCRAP_MAX);
        } else {
            self.score = self.score.saturating_add(self.deep(SCRAP_POINTS));
        }
    }

    /// Take a pickup: a gun pod, a shield, a bomb or scrap (one that
    /// raises nothing pays `ITEM_POINTS`).
    fn collect(&mut self, item: Pickup, from: usize) {
        if item == Pickup::Scrap {
            self.gain_scrap();
            self.sound(Sound::Scrap, from);
            return;
        }
        let mut sound = Sound::PowerUp;
        let raised = match item {
            // Another family swaps the gun, one level up (never down);
            // the held one goes up a level, and at the cap pays points.
            Pickup::Gun(family) if family != self.ship.family => {
                let before = self.synergies();
                self.ship.family = family;
                self.gun_at = self.items.len();
                self.ship.level = (self.ship.level + 1).min(MAX_LEVEL);
                if self.note_synergies(&before) {
                    sound = Sound::Synergy;
                }
                true
            }
            Pickup::Gun(_) if self.ship.level < MAX_LEVEL => {
                self.ship.level += 1;
                true
            }
            Pickup::Shield => self.free_shield(),
            Pickup::Bomb if self.bombs < self.stats.bombs_max => {
                self.bombs += 1;
                true
            }
            _ => false,
        };
        if !raised {
            self.score = self.score.saturating_add(self.deep(ITEM_POINTS));
        }
        self.sound(sound, from);
        self.raise_peak(from);
    }

    /// A hit on the ship or a bomb: the boss's phase in play pays no
    /// NO-HIT, and a zone boss at its height puts out its NO-HIT lamp
    /// for the rest of the fight, with `Sound::NoHitLost` the once it
    /// goes out. (Before it reaches its height the lamp is not yet
    /// lit: it lights as the boss arrives.)
    fn spoil_no_hit(&mut self, from: usize) {
        let Some(boss) = self.boss.as_mut() else {
            return;
        };
        boss.spoiled = true;
        if boss.entering() || !boss.lit {
            return;
        }
        boss.lit = false;
        if boss.phase_count > 1 {
            self.sound(Sound::NoHitLost, from);
        }
    }

    /// The ship is hit: the shield takes it (the chain drops a tier), or
    /// a life is lost (the chain breaks, and at full pace the gun drops
    /// a level). Reactive plating sends out a pulse either way.
    fn hit_ship(&mut self, from: usize) -> Event {
        self.hits += 1;
        // No NO-HIT for this phase (a shield hit counts too).
        self.spoil_no_hit(from);
        if self.ship.shield {
            self.drop_tier(from);
        }
        if self.stats.plating {
            let reach = if self.has(Synergy::Backlash) {
                PULSE_RADIUS * synergy::BACKLASH_REACH
            } else {
                PULSE_RADIUS
            };
            self.pulse_at(self.ship.pos(), reach, from);
        }
        if !self.ship.shield {
            // After the plating's kills, which score at the chain as it
            // was (as a bomb's do): the next ship starts with none.
            self.break_chain(from);
        }
        let grace = self.stats.grace;
        let ship = &mut self.ship;
        if ship.shield {
            ship.shield = false;
            ship.invulnerable = SHIELD_GRACE + grace;
            self.sound(Sound::ShieldHit, from);
            return Event::Nothing;
        }
        self.lives = self.lives.saturating_sub(1);
        self.ease = EASE_STEPS;
        self.sector_losses += 1;
        self.ships_lost += 1;
        // CADET's ships keep their gun, as they come shielded (round
        // nine: lapsing clears 63 -> 93 of 200).
        if self.pace == Pace::Full {
            ship.level = ship.level.saturating_sub(1);
        }
        ship.respawn = RESPAWN_STEPS;
        self.pops.push(Pop {
            x: ship.x,
            y: ship.y,
            steps: POP_STEPS * 2,
            big: true,
            ..Pop::default()
        });
        self.bullets.clear();
        self.surge_ship_lost();
        self.sound(Sound::PlayerHit, from);
        if self.lives == 0 {
            Event::GameOver
        } else {
            Event::ShipLost
        }
    }

    /// Drop what has left the field.
    fn clean_up(&mut self) {
        let inside = |x: f32, y: f32, margin: f32| {
            (-margin..=WIDTH + margin).contains(&x) && (-margin..=HEIGHT + margin).contains(&y)
        };
        self.shots.retain(|s| inside(s.x, s.y, SHOT_H));
        self.bullets.retain(|b| inside(b.x, b.y, BULLET_R));
        self.drops.retain(|d| d.y < HEIGHT + ITEM_SIZE);
        if self.zone() >= REGROUP_ZONE {
            for enemy in self.enemies.iter_mut() {
                enemy.regroup();
            }
        }
        let away: Vec<u32> = self
            .enemies
            .iter()
            .filter(|e| e.gone())
            .map(|e| e.wave)
            .collect();
        for wave in away {
            self.leave_wave(wave, None, 0);
        }
        self.enemies.retain(|e| !e.gone());
    }

    /// The score at which the next ship comes ([`EXTRA_SHIP_FIRST`],
    /// the gaps doubling).
    pub fn next_ship_at(&self) -> u64 {
        self.next_extra
    }

    /// A ship when the score reaches the next one's mark (one a step at
    /// most), or `FULL_STOCK_POINTS` with a FULL pop over the ship when
    /// the stock is full; none once the run has banked.
    fn check_extra_life(&mut self, from: usize) -> Event {
        // A banked run is over: its bonus buys no ship.
        if self.score < self.next_extra || self.banked.is_some() {
            return Event::Nothing;
        }
        self.ships_earned += 1;
        self.next_extra = self
            .next_extra
            .saturating_add(EXTRA_SHIP_FIRST << self.ships_earned.min(40));
        if self.lives >= MAX_LIVES {
            self.score = self.score.saturating_add(self.deep(FULL_STOCK_POINTS));
            self.pops.push(Pop {
                x: self.ship.x,
                y: self.ship.y,
                steps: POP_STEPS * 2,
                full: true,
                ..Pop::default()
            });
        } else {
            self.lives += 1;
        }
        self.sound(Sound::ExtraLife, from);
        Event::ExtraLife
    }
}

/// The x of each bullet of a wall whose gap is centred on `gap`: the two
/// flanking ones `WALL_GAP` px apart edge to edge, then every
/// `WALL_SPACING` px out to both sides of the field.
pub fn wall_xs(gap: f32) -> Vec<f32> {
    let flank = WALL_GAP / 2.0 + BULLET_R;
    let left = (0..)
        .map(|k| gap - flank - k as f32 * WALL_SPACING)
        .take_while(|&x| x >= 0.0);
    let right = (0..)
        .map(|k| gap + flank + k as f32 * WALL_SPACING)
        .take_while(|&x| x <= WIDTH);
    left.chain(right).collect()
}

/// The angles of a ring of `count` bullets evenly round, turned by `turn`
/// gaps (0 is straight down).
pub fn ring_angles(count: u32, turn: f32) -> Vec<f32> {
    (0..count)
        .map(|i| TAU * (i as f32 + turn) / count as f32)
        .collect()
}

/// The angle of shot `shot` (0 first) of a boss's sweep: from
/// `-SWEEP_ARC` to `SWEEP_ARC` in equal steps, or the other way round
/// when `back`.
pub fn sweep_angle(shot: u32, back: bool) -> f32 {
    let angle = -SWEEP_ARC + 2.0 * SWEEP_ARC * shot as f32 / (SWEEP_SHOTS - 1) as f32;
    if back { -angle } else { angle }
}

/// The angles of a fan of `count` bullets spread evenly over `FAN_ANGLE`
/// round straight down, turned by `turn` gaps.
pub fn fan_angles(count: u32, turn: f32) -> Vec<f32> {
    let gap = FAN_ANGLE / (count - 1) as f32;
    (0..count)
        .map(|i| -FAN_ANGLE / 2.0 + (i as f32 + turn) * gap)
        .collect()
}

#[cfg(test)]
mod tests;
