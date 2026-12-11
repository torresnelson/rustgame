use super::*;
use crate::fx::centred;
use crate::{Note, Wave, render};

#[test]
fn an_effect_peaks_inside_the_house_range() {
    const { assert!(AUDIBLE < PEAK_MIN && PEAK_MIN < PEAK_MAX && PEAK_MAX < 1.0) };
    const { assert!(SUB_HZ < PHONE_HZ) };
    const { assert!(EDGE < AUDIBLE) };
}

const PULSE: Wave = Wave::Square { duty: 0.25 };

fn blip(volume: f32, seconds: f32) -> Vec<f32> {
    render(&[Note::new(PULSE, (880.0, 660.0), seconds, (volume, 0.0))])
}

/// A good effect set: a short pulse, a centred chime, a long fanfare.
fn good() -> Vec<(&'static str, Vec<f32>)> {
    vec![
        ("blip", blip(0.3, 0.06)),
        (
            "chime",
            centred(&[Note::new(PULSE, (1320.0, 1320.0), 0.2, (0.25, 0.0))]),
        ),
        (
            "fanfare",
            render(&[
                Note::new(Wave::Square { duty: 0.5 }, (523.0, 523.0), 0.6, (0.3, 0.3)),
                Note::new(Wave::Square { duty: 0.5 }, (784.0, 784.0), 0.6, (0.3, 0.0)),
            ]),
        ),
    ]
}

fn misses_of(sounds: &[(&str, Vec<f32>)]) -> Vec<String> {
    check_effects(sounds, &["fanfare"])
}

#[test]
fn a_good_set_has_no_misses() {
    let misses = misses_of(&good());
    assert!(misses.is_empty(), "{misses:#?}");
}

/// The single miss of `sounds` with `bad` added, which must name it and
/// say `what`.
fn one_miss(bad: (&'static str, Vec<f32>), what: &str) {
    let mut sounds = good();
    sounds.push(bad);
    let misses = misses_of(&sounds);
    assert_eq!(misses.len(), 1, "{misses:#?}");
    assert!(misses[0].starts_with("bad:"), "{misses:#?}");
    assert!(misses[0].contains(what), "{misses:#?}");
}

#[test]
fn check_effects_flags_a_silent_effect() {
    one_miss(("bad", vec![0.0; 2000]), "silent");
    one_miss(("bad", blip(0.01, 0.1)), "silent");
}

#[test]
fn check_effects_flags_a_quiet_effect() {
    one_miss(("bad", blip(0.06, 0.1)), "too quiet");
}

#[test]
fn check_effects_flags_a_clipped_effect() {
    let mut loud = blip(1.0, 0.1);
    for s in &mut loud {
        *s *= 1.3;
    }
    one_miss(("bad", loud), "clips");
    one_miss(("bad", blip(0.6, 0.1)), "too loud");
}

#[test]
fn check_effects_flags_a_clicking_effect() {
    // A tone cut out of a longer one, starting mid-wave.
    let cut = blip(0.3, 0.2)[500..2000].to_vec();
    let mut sounds = good();
    sounds.push(("bad", cut));
    let misses = misses_of(&sounds);
    assert!(
        misses.iter().all(|m| m.starts_with("bad: clicks")),
        "{misses:#?}"
    );
    assert!(!misses.is_empty());
    let mut stops = blip(0.3, 0.1);
    stops.push(0.25);
    one_miss(("bad", stops), "clicks as it stops");
}

#[test]
fn check_effects_flags_a_long_effect_unless_named() {
    one_miss(("bad", blip(0.3, 1.2)), "named long");
    let mut sounds = good();
    sounds.push(("bad", blip(0.3, 1.2)));
    assert!(check_effects(&sounds, &["fanfare", "bad"]).is_empty());
    let misses = check_effects(&good(), &["fanfare", "ghost"]);
    assert_eq!(misses, ["ghost: named long but not an effect"]);
}

#[test]
fn check_effects_flags_twins_empties_and_nans() {
    one_miss(("bad", Vec::new()), "no samples");
    let mut nan = blip(0.3, 0.1);
    nan[40] = f32::NAN;
    one_miss(("bad", nan), "not a number");
    let mut sounds = good();
    sounds.push(("blip", blip(0.3, 0.05)));
    assert_eq!(misses_of(&sounds), ["blip: named twice"]);
}

#[test]
fn check_played_names_the_missing() {
    assert!(check_played(&good(), &["blip", "chime"]).is_empty());
    assert_eq!(
        check_played(&good(), &["blip", "boom"]),
        ["boom: played but not in sounds()"]
    );
}

#[test]
fn audible_is_the_peak_over_the_floor() {
    assert!(!audible(&[]));
    assert!(!audible(&[0.0, 0.019, -0.019]));
    assert!(audible(&[0.0, -0.02]));
}

#[test]
fn ends_silent_looks_only_at_the_tail() {
    let mut x = blip(0.3, 0.1);
    x.extend(vec![0.0; 2205]);
    assert!(ends_silent(&x, 0.1, 1e-3));
    assert!(!ends_silent(&x, 0.11, 1e-3));
    assert!(ends_silent(&[], 0.05, 1e-3));
    assert!(!ends_silent(&[0.5], 0.05, 1e-3));
}

#[test]
fn largest_step_finds_the_jump() {
    assert_eq!(largest_step(&[]), 0.0);
    assert_eq!(largest_step(&[0.3]), 0.0);
    assert_eq!(largest_step(&[0.0, 0.1, -0.4, -0.3]), 0.5);
}

#[test]
fn shares_place_a_tone_by_its_pitch() {
    let tone = |hz: f32| render(&[Note::new(Wave::Triangle, (hz, hz), 1.0, (0.4, 0.4))]);
    // A 60 Hz triangle is nearly all deep; a 1 kHz one nearly none.
    let low = tone(60.0);
    let high = tone(1000.0);
    assert!(sub_share(&low) > -1.0, "{}", sub_share(&low));
    assert!(sub_share(&high) < -40.0, "{}", sub_share(&high));
    assert!(phone_share(&high) > -0.5, "{}", phone_share(&high));
    assert!(phone_share(&low) < -20.0, "{}", phone_share(&low));
    assert_eq!(phone_share(&[0.0; 100]), f32::NEG_INFINITY);
    assert_eq!(sub_share(&[]), f32::NEG_INFINITY);
}

#[test]
fn shares_match_skyfire_arithmetic() {
    // Skyfire's music tests: db(band_rms(x, 300) / rms(x)) and the deep
    // part from 120 Hz.
    let x = centred(&[
        Note::new(PULSE, (110.0, 440.0), 0.4, (0.3, 0.1)),
        Note::new(Wave::Noise, (2000.0, 2000.0), 0.1, (0.2, 0.0)),
    ]);
    let all = rms(&x);
    let phone = db(band_rms(&x, 300.0) / all);
    let deep = db((all * all - band_rms(&x, 120.0).powi(2)).max(0.0).sqrt() / all);
    assert_eq!(phone_share(&x).to_bits(), phone.to_bits());
    assert_eq!(sub_share(&x).to_bits(), deep.to_bits());
}
