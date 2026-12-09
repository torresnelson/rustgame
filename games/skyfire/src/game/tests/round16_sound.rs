//! Round sixteen's sounds (`plans/claude/skyfire-round16.md`, 2.4):
//! every sound the game plays exists and is audible, and (from phase 1)
//! the key moments carry on a phone speaker.

use super::*;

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
    ];
    let played = table.map(|sound| sound_name(sound).unwrap());
    // The gate's jingle plays instead of an effect.
    assert_eq!(sound_name(Sound::Gate), None);
    for name in played.iter().chain(&[
        "start",
        "pause",
        "resume",
        "tally",
        "medal",
        "countdown",
        "nudge",
    ]) {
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
