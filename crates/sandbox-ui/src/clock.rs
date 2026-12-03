//! Wall-clock helpers that work natively and in the browser, where
//! `std::time::SystemTime` is unavailable.

/// Logic steps per second for games that advance in fixed steps, so they
/// play at the same speed on 60, 120 and 144 Hz screens.
pub const STEPS_PER_SECOND: f32 = 60.0;
/// At most this many steps catch up after a slow frame, so a stalled tab
/// does not fast-forward the game.
pub const MAX_STEPS_PER_FRAME: u32 = 4;

/// Whole steps due after `delta` seconds, plus the `carry` left from earlier
/// frames; the remainder is carried on.
pub fn steps_due(carry: &mut f32, delta: f32) -> u32 {
    *carry += delta * STEPS_PER_SECOND;
    let steps = carry.floor();
    if steps > MAX_STEPS_PER_FRAME as f32 {
        *carry = 0.0;
        return MAX_STEPS_PER_FRAME;
    }
    *carry -= steps;
    steps as u32
}

/// [`steps_due`], but none (and the carry dropped) while `paused`, for
/// example while the page is hidden ([`crate::focus::Focus::hidden`]), so
/// the game neither runs in slow motion nor jumps ahead when it returns.
pub fn steps_due_unless(carry: &mut f32, delta: f32, paused: bool) -> u32 {
    if paused {
        *carry = 0.0;
        return 0;
    }
    steps_due(carry, delta)
}

/// Milliseconds since the Unix epoch.
pub fn unix_millis() -> u64 {
    #[cfg(target_arch = "wasm32")]
    {
        js_sys::Date::now() as u64
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_millis() as u64)
    }
}

/// A seed for random numbers that differs between runs.
pub fn seed() -> u64 {
    // Spread the bits so seeds from close timestamps still differ a lot.
    unix_millis().wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

/// Today's date (UTC) as `YYYY-MM-DD`, for the high score table.
pub fn today() -> String {
    iso_date(unix_millis() / 86_400_000)
}

/// `YYYY-MM-DD` for a day count since 1970-01-01 (civil-from-days algorithm).
pub fn iso_date(days_since_epoch: u64) -> String {
    let z = days_since_epoch as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_follow_the_clock_and_cap_slow_frames() {
        let mut carry = 0.0;
        assert_eq!(steps_due(&mut carry, 1.0 / 60.0 + 1e-4), 1);
        // A 120 Hz screen steps every other frame.
        let mut carry = 0.0;
        let frames: Vec<u32> = (0..4)
            .map(|_| steps_due(&mut carry, 1.0 / 120.0 + 1e-5))
            .collect();
        assert_eq!(frames, [0, 1, 0, 1]);
        // A 30 Hz screen steps twice a frame.
        let mut carry = 0.0;
        assert_eq!(steps_due(&mut carry, 1.0 / 30.0 + 1e-4), 2);
        // A stalled tab catches up a little, not the whole gap.
        assert_eq!(steps_due(&mut carry, 3.0), MAX_STEPS_PER_FRAME);
        assert_eq!(carry, 0.0);
    }

    #[test]
    fn paused_steps_nothing_and_drops_the_carry() {
        let mut carry = 0.9;
        assert_eq!(steps_due_unless(&mut carry, 1.0, true), 0);
        assert_eq!(carry, 0.0);
        // Not paused, it is `steps_due` exactly, frame by frame.
        let (mut a, mut b) = (0.0, 0.0);
        for delta in [0.004, 0.017, 0.03, 0.5, 0.001, 0.0167] {
            assert_eq!(
                steps_due_unless(&mut a, delta, false),
                steps_due(&mut b, delta)
            );
            assert_eq!(a, b);
        }
    }

    #[test]
    fn iso_date_converts_day_counts() {
        assert_eq!(iso_date(0), "1970-01-01");
        assert_eq!(iso_date(59), "1970-03-01");
        assert_eq!(iso_date(11_016), "2000-02-29");
        assert_eq!(iso_date(20_783), "2026-11-26");
    }

    #[test]
    fn today_looks_like_a_date() {
        let today = today();
        assert_eq!(today.len(), 10);
        assert!(today.starts_with("20"));
    }
}
