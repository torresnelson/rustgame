//! Round sixteen's sounds (`plans/claude/skyfire-round16.md`, 2.4):
//! every sound the game plays exists and is audible, and (from phase 1)
//! the key moments carry on a phone speaker; from phase 2 the long
//! boss's sounds too, and the armour tick stays a quiet patter.

use super::*;
use crate::sounds::{GATE_SOUNDS, field_sound, gate_sound};
use sfx::{SAMPLE_RATE, band_rms, crossings_per_second, db, peak, rms};
use skyfire_core::zone::Gate;

#[test]
fn every_sound_the_game_plays_exists_and_is_audible() {
    let sounds = crate::sounds::sounds();
    let names: Vec<&str> = sounds.iter().map(|(name, _)| *name).collect();
    let table = [
        Sound::Shot,
        Sound::Hit,
        Sound::Explosion,
        Sound::EliteDown,
        Sound::PowerUp,
        Sound::ShieldHit,
        Sound::Bomb,
        Sound::BossWarning,
        Sound::BossDown,
        Sound::PlayerHit,
        Sound::ExtraLife,
        Sound::Item,
        Sound::Active,
        Sound::Charged,
        Sound::Scrap,
        Sound::Route,
        Sound::Pick,
        Sound::Gate,
        Sound::Boon,
        Sound::Bank,
        Sound::Dive,
        Sound::Fracture,
        Sound::ChainUp(2),
        Sound::ChainUp(3),
        Sound::ChainUp(4),
        Sound::ChainBreak,
        Sound::ChainDrop(1),
        Sound::ChainDrop(3),
        Sound::DangerUp,
        Sound::BossEscaped,
        Sound::Ray,
        Sound::Hound,
        Sound::Clink,
        Sound::PhaseBreak,
        Sound::NoHit,
        Sound::Armour,
        Sound::WardenWarning,
        Sound::Tell,
        Sound::Synergy,
        Sound::NoHitLost,
        Sound::TimeBonus,
        Sound::Surge,
        Sound::SurgeEnd,
    ];
    let played = table.map(|sound| sound_name(sound).unwrap());
    // Each key moment has its own sound, none borrowed (round sixteen:
    // the gate was silent, BANK borrowed `life` and DIVE `pick`).
    for (sound, name) in [
        (Sound::Gate, "gate"),
        (Sound::Bank, "bank"),
        (Sound::Dive, "dive"),
        (Sound::Fracture, "fracture"),
        (Sound::BossWarning, "warning"),
        (Sound::PhaseBreak, "phase"),
        (Sound::NoHit, "nohit"),
        (Sound::Armour, "armour"),
        (Sound::WardenWarning, "warden"),
        (Sound::Tell, "tell"),
        (Sound::Synergy, "synergy"),
    ] {
        assert_eq!(sound_name(sound), Some(name), "{sound:?}");
    }
    for name in played
        .iter()
        .chain(&[
            "start",
            "pause",
            "resume",
            "tally",
            "medal",
            "countdown",
            "nudge",
        ])
        .chain(&GATE_SOUNDS)
    {
        assert!(names.contains(name), "no sound called {name}");
    }
    for (i, (name, samples)) in sounds.iter().enumerate() {
        assert!(!names[i + 1..].contains(name), "{name} twice");
        assert!(samples.iter().all(|s| s.abs() <= 1.0), "{name} clips");
        assert!(samples.iter().any(|s| s.abs() > 0.1), "{name} is silent");
        assert!(
            samples.len() < sfx::SAMPLE_RATE as usize,
            "{name} is too long"
        );
    }
    // The shot plays ten times a second: it is over before the next.
    let shot = &sounds[names.iter().position(|&n| n == "shot").unwrap()].1;
    let gap = skyfire_core::FIRE_COOLDOWN as f32 / 60.0;
    assert!(shot.len() as f32 / (sfx::SAMPLE_RATE as f32) < gap);
}

/// Round sixteen's key moments (G17), every gate's rung included, the
/// long boss's (phase 2; the armour tick apart, see
/// `the_armour_tick_patters_and_never_drones`) and the synergy (phase
/// 5).
fn key_moments() -> Vec<&'static str> {
    [
        "bank", "dive", "fracture", "warning", "phase", "nohit", "warden", "tell", "synergy",
    ]
    .into_iter()
    .chain(GATE_SOUNDS)
    .collect()
}

/// A sound's samples by name.
fn get(name: &str) -> Vec<f32> {
    crate::sounds::sounds()
        .into_iter()
        .find(|&(n, _)| n == name)
        .map(|(_, samples)| samples)
        .unwrap_or_else(|| panic!("no sound {name}"))
}

/// The share of `samples`' energy above `hz` (through `sfx::band_rms`'s
/// high-pass).
fn share_above(samples: &[f32], hz: f32) -> f32 {
    (band_rms(samples, hz) / rms(samples)).powi(2)
}

/// The phone band (RMS above 300 Hz) in dBFS, as the older sound
/// tests and `sound_probe.sh` measure it.
fn phone(samples: &[f32]) -> f32 {
    db(band_rms(samples, 300.0))
}

/// The stage loop at tempo step 3 at full volume, before any ducking.
fn stage3() -> Vec<f32> {
    let (song, mix) = crate::music::stage(3);
    sfx::music::render_mixed(&song, &mix)
}

#[test]
fn the_key_moments_carry_on_a_phone_speaker() {
    // G17: at least 60 % of the energy above 500 Hz, at most 5 % below
    // 120 Hz (the deep part a phone speaker drops), and an RMS of at
    // least -16 dBFS. DIVE borrowed `pick` before: 75 % below 120 Hz
    // (its pulse's DC) at -17.3 dB.
    for name in key_moments() {
        let x = get(name);
        let above = share_above(&x, 500.0);
        let deep = 1.0 - share_above(&x, 120.0);
        let level = db(rms(&x));
        assert!(above >= 0.6, "{name}: {:.0} % above 500 Hz", 100.0 * above);
        assert!(deep <= 0.05, "{name}: {:.1} % below 120 Hz", 100.0 * deep);
        assert!(level >= -16.0, "{name}: RMS {level:.1} dBFS");
    }
}

#[test]
fn the_key_moments_sit_over_the_music_and_never_clip() {
    // Each is short (the plan's lengths, give or take a frame), ends at
    // rest, peaks no higher than the bomb (0.45), so played over
    // stage@3 at full volume (no ducking) the mix stays under full
    // scale; and on a phone it is at least 6 dB over stage@3, like the
    // gameplay cues.
    let longest = [
        ("bank", 0.6),
        ("dive", 0.35),
        ("fracture", 0.3),
        ("warning", 0.8),
        ("phase", 0.2),
        ("nohit", 0.3),
        ("warden", 0.4),
        ("tell", 0.15),
        ("synergy", 0.35),
    ];
    let music = stage3();
    let band = phone(&music);
    for name in key_moments() {
        let x = get(name);
        let seconds = x.len() as f32 / SAMPLE_RATE as f32;
        let most = longest
            .iter()
            .find(|(n, _)| *n == name)
            .map_or(0.45, |&(_, s)| s);
        assert!(seconds <= most + 0.02, "{name} lasts {seconds:.3} s");
        assert!(x[x.len() - 1].abs() < 1e-3, "{name} ends at rest");
        assert!(peak(&x) <= 0.45, "{name} peak {:.3}", peak(&x));
        let beat = SAMPLE_RATE as usize / 2;
        for start in (0..music.len() - x.len()).step_by(beat) {
            let mixed = music[start..].iter().zip(&x).map(|(m, s)| m + s);
            let top = mixed.fold(0.0f32, |top, s| top.max(s.abs()));
            assert!(top < 1.0, "{name} over stage@3 at {start} peaks {top:.2}");
        }
        assert!(
            phone(&x) - band >= 6.0,
            "{name} {:+.1} dB over stage@3",
            phone(&x) - band
        );
        assert!(crate::music::ducks(name), "{name} ducks the music");
    }
}

/// Pitch movement: zero crossings per second of the second half over
/// the first's (over 1 rises, under 1 falls).
fn glide(samples: &[f32]) -> f32 {
    let (first, second) = samples.split_at(samples.len() / 2);
    crossings_per_second(second) / crossings_per_second(first)
}

#[test]
fn the_gate_stinger_climbs_a_semitone_a_gate_to_an_octave() {
    // The pitch ladder: gate 1 plays `gate`, each gate a semitone over
    // the last (its crossings 2^(1/12) as many, within a few percent:
    // the pulse on top shares them), the thirteenth an octave up, and
    // deeper gates stay there.
    assert_eq!(gate_sound(1), "gate");
    assert_eq!(gate_sound(0), "gate", "no gate 0, but no panic");
    assert_eq!(gate_sound(2), "gate2");
    assert_eq!(gate_sound(13), "gate13");
    assert_eq!(gate_sound(40), "gate13");
    let bright: Vec<f32> = GATE_SOUNDS
        .iter()
        .map(|name| crossings_per_second(&get(name)))
        .collect();
    let semitone = 2f32.powf(1.0 / 12.0);
    for (pair, names) in bright.windows(2).zip(GATE_SOUNDS.windows(2)) {
        let step = pair[1] / pair[0];
        assert!(
            (step / semitone - 1.0).abs() < 0.03,
            "{} over {}: {step:.3}",
            names[1],
            names[0]
        );
    }
    let octave = bright[12] / bright[0];
    assert!((octave / 2.0 - 1.0).abs() < 0.03, "octave {octave:.3}");
    // It rises within itself too: good news.
    assert!(glide(&get("gate")) > 1.1, "gate {}", glide(&get("gate")));
}

#[test]
fn the_field_picks_the_gate_s_rung() {
    let mut field = Field::new(7);
    assert_eq!(
        field_sound(Sound::Gate, &field),
        Some("gate"),
        "no gate yet"
    );
    for (number, name) in [(1, "gate"), (5, "gate5"), (20, "gate13")] {
        field.gate = Some(Gate {
            number,
            rung: None,
            boons: Vec::new(),
            boon: None,
        });
        assert_eq!(field_sound(Sound::Gate, &field), Some(name));
    }
    // Everything else as `sound_name` says.
    for sound in [Sound::Dive, Sound::Bank, Sound::Shot, Sound::PhaseBreak] {
        assert_eq!(field_sound(sound, &field), sound_name(sound));
    }
}

#[test]
fn the_key_moments_sound_apart() {
    // Heard with eyes closed (human check 4): DIVE falls where the gate
    // and BANK rise, and DIVE no longer sounds like the card pick it
    // borrowed (the pick slides up, thin and short).
    // (The sweep, before the noise tail's hiss.)
    let sweep = &get("dive")[..(0.24 * SAMPLE_RATE as f32) as usize];
    assert!(glide(sweep) < 0.9, "dive {}", glide(sweep));
    assert!(glide(&get("pick")) > 1.1, "pick {}", glide(&get("pick")));
    assert!(get("dive").len() > 3 * get("pick").len());
    // BANK ends on a long bell, the gate on a short pulse: BANK is the
    // longer, and its last third the softer.
    let tail = |x: &[f32]| rms(&x[2 * x.len() / 3..]) / rms(x);
    assert!(get("bank").len() > get("gate").len());
    // The fracture's minor second falls (after its crack, 0.05 s); the
    // siren keeps going.
    let fracture = get("fracture");
    let at = |s: f32| (s * SAMPLE_RATE as f32) as usize;
    let fall = crossings_per_second(&fracture[at(0.17)..at(0.28)])
        / crossings_per_second(&fracture[at(0.06)..at(0.14)]);
    assert!(
        (fall - 830.6 / 880.0).abs() < 0.02,
        "fracture falls {fall:.3}"
    );
    assert!(tail(&get("warning")) > 0.5, "the siren holds to its end");
}

#[test]
fn the_armour_tick_patters_and_never_drones() {
    // A capped hit can come on every volley (ten a second), so the tick
    // is over in under a third of the gap between volleys, quiet on
    // purpose (its RMS under G17's -16 dBFS, its peak under every key
    // moment's), still shaped for a phone (G17's bands), and it does not
    // duck the music, which it would hold down the whole fight.
    let x = get("armour");
    let gap = skyfire_core::FIRE_COOLDOWN as f32 / 60.0;
    let seconds = x.len() as f32 / SAMPLE_RATE as f32;
    assert!(seconds <= gap / 3.0, "armour lasts {seconds:.3} s");
    assert!(x[x.len() - 1].abs() < 1e-3, "armour ends at rest");
    assert!(peak(&x) <= 0.13, "armour peak {:.3}", peak(&x));
    for name in key_moments() {
        assert!(peak(&get(name)) > peak(&x), "armour over {name}");
    }
    let above = share_above(&x, 500.0);
    let deep = 1.0 - share_above(&x, 120.0);
    assert!(above >= 0.6, "armour {:.0} % above 500 Hz", 100.0 * above);
    assert!(deep <= 0.05, "armour {:.1} % below 120 Hz", 100.0 * deep);
    // Under the plate's clink and the hit's knock on a phone, so the
    // cap reads as the duller news, but over stage@3 there.
    let own = phone(&x);
    for louder in ["clink", "hit"] {
        let other = phone(&get(louder));
        assert!(other > own, "armour {own:.1} dB over {louder} {other:.1}");
    }
    assert!(own > phone(&stage3()), "armour {own:.1} dB under stage@3");
    assert!(!crate::music::ducks("armour"), "armour ducks the music");
    // Held fire: ten ticks a second leave silence between them.
    let every = (gap * SAMPLE_RATE as f32) as usize;
    let mut held = vec![0.0f32; 10 * every];
    for start in (0..held.len()).step_by(every) {
        for (out, s) in held[start..].iter_mut().zip(&x) {
            *out += s;
        }
    }
    let quiet = held.iter().filter(|s| s.abs() < 1e-3).count();
    assert!(
        quiet as f32 >= 0.6 * held.len() as f32,
        "held fire is quiet only {quiet} of {} samples",
        held.len()
    );
}

#[test]
fn the_long_boss_s_sounds_go_their_way() {
    // Heard with eyes closed: the phase break and NO-HIT rise (good
    // news, the boss's fire stops), the tell rises too, and the
    // warden's siren is the boss siren's first half, so it reads as a
    // smaller one.
    for name in ["phase", "nohit", "tell"] {
        let x = get(name);
        assert!(glide(&x) > 1.1, "{name} rises {:.2}", glide(&x));
    }
    let (warden, warning) = (get("warden"), get("warning"));
    let half = warning.len() / 2;
    assert!(warden.len().abs_diff(half) < SAMPLE_RATE as usize / 100);
    let first = crossings_per_second(&warden[..half * 3 / 4]);
    let theirs = crossings_per_second(&warning[..half * 3 / 4]);
    assert!((first / theirs - 1.0).abs() < 0.02, "{first} {theirs}");
    // The tell cuts through the guns: at least 6 dB over the shot on a
    // phone.
    let (tell, shot) = (phone(&get("tell")), phone(&get("shot")));
    assert!(tell - shot >= 6.0, "tell {tell:.1} dB, shot {shot:.1}");
    // NO-HIT is the brightest of them: the clean phase's reward.
    let bright = |name: &str| crossings_per_second(&get(name));
    for other in ["phase", "tell", "warden"] {
        assert!(bright("nohit") > bright(other), "nohit under {other}");
    }
}

#[test]
fn the_synergy_is_two_chimes_that_meet_in_a_fifth() {
    // A reward stinger of its own (plan 2.4: two item chimes a fifth
    // apart, 0.35 s). Heard with eyes closed it must not pass for the
    // rewards it can come with or near: the boon's item climb, the
    // card pick's blip, BANK's run to a bell and NO-HIT's arpeggio.
    let x = get("synergy");
    let at = |s: f32| (s * SAMPLE_RATE as f32) as usize;
    // Two strikes: the first chime alone (A5), then both (A5 and E6
    // together, more crossings), so it rises, like the good news it is.
    let first = crossings_per_second(&x[at(0.03)..at(0.09)]);
    let both = crossings_per_second(&x[at(0.13)..at(0.25)]);
    // (A pure tone crosses zero twice a cycle.)
    assert!(
        (first / 1760.0 - 1.0).abs() < 0.05,
        "first chime {first:.0}"
    );
    assert!(both > 1.2 * first, "the second chime joins: {both:.0}");
    // ... and the first still rings under the second: the fifth, while
    // both fade, is louder than one chime at its strike.
    let (one, two) = (rms(&x[at(0.03)..at(0.09)]), rms(&x[at(0.13)..at(0.25)]));
    assert!(two > 1.05 * one, "the fifth {two:.3}, one chime {one:.3}");
    // Apart from each neighbour by its length or its brightness (at
    // least 15 % either way), and from NO-HIT, the other bright clean
    // reward, by both.
    let seconds = |x: &[f32]| x.len() as f32 / SAMPLE_RATE as f32;
    let apart = |a: f32, b: f32| (a / b - 1.0).abs() >= 0.15;
    let own = (seconds(&x), crossings_per_second(&x));
    for name in ["item", "pick", "bank", "nohit"] {
        let other = get(name);
        let theirs = (seconds(&other), crossings_per_second(&other));
        let by_length = apart(own.0, theirs.0);
        let by_pitch = apart(own.1, theirs.1);
        assert!(
            by_length || by_pitch,
            "synergy {own:?} like {name} {theirs:?}"
        );
        if name == "nohit" {
            assert!(
                by_length && by_pitch,
                "synergy {own:?} like nohit {theirs:?}"
            );
        }
    }
    // Over a pod's item chime (they may come in one frame) the two stay
    // under full scale.
    let item = get("item");
    let top = item
        .iter()
        .zip(x.iter().chain(std::iter::repeat(&0.0)))
        .fold(0.0f32, |top, (a, b)| top.max((a + b).abs()));
    assert!(top < 1.0, "synergy over item peaks {top:.2}");
}
