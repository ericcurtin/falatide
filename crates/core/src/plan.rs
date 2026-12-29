// SPDX-License-Identifier: Apache-2.0
//! An honest forecast: hours a level usually takes, against the time the player really spends.

use crate::{
    progress::{Level, Now, Save},
    Direction, Lang,
};

/// Usual hours of study from nothing to a level, as schools and exam boards give them, rounded.
/// `docs/rules.md` names the source.
/// Between Spanish and Portuguese about 60% of that is a common figure. None between the two kinds
/// of Portuguese, whose speakers understand each other already.
pub fn hours(level: Level, direction: Direction) -> Option<u32> {
    if direction.is_contrast() {
        return None;
    }
    let full = match level {
        Level::A1 => 90,
        Level::A2 => 190,
        Level::B1 => 370,
        Level::B2 => 600,
        Level::C1 => 800,
        Level::C2 => 1200,
    };
    let near = direction.from() != Lang::En && direction.to() != Lang::En;
    Some(if near { full * 6 / 10 } else { full })
}

const WINDOW: i64 = 14;

/// Minutes a day over the last two weeks, or since the first day if that is more recent.
/// None until three days have passed, because one good evening is not a pace.
pub fn pace(save: &Save, now: Now) -> Option<f64> {
    let first = *save.days.keys().next()?;
    let span = (now.day - first + 1).min(WINDOW);
    if span < 3 {
        return None;
    }
    let seconds: u32 = save.days.range(now.day - span + 1..=now.day).map(|(_, d)| d.seconds).sum();
    Some(f64::from(seconds) / 60.0 / span as f64)
}

pub fn hours_done(save: &Save) -> f64 {
    save.days.values().map(|d| f64::from(d.seconds)).sum::<f64>() / 3600.0
}

/// Months until `level` at `minutes` a day. None if that would take longer than ten years.
pub fn months(level: Level, direction: Direction, done: f64, minutes: f64) -> Option<u32> {
    let left = (f64::from(hours(level, direction)?) - done).max(0.0);
    let months = (left * 60.0 / minutes / 30.4).ceil();
    (minutes > 0.0 && months <= 120.0).then_some(months as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progress::Day;

    #[test]
    fn a_year_to_b2_needs_well_over_an_hour_a_day() {
        let d = Direction::DEFAULT;
        assert_eq!(months(Level::B2, d, 0.0, 100.0), Some(12));
        assert!(months(Level::B2, d, 0.0, 20.0).unwrap() > 48);
        assert_eq!(months(Level::A1, d, 95.0, 20.0), Some(0));
        assert_eq!(months(Level::B2, d, 0.0, 0.0), None);
        let near = Direction::new(Lang::Es, Lang::Pt).unwrap();
        assert!(months(Level::B2, near, 0.0, 60.0) < months(Level::B2, d, 0.0, 60.0));
        assert_eq!(hours(Level::A2, Direction::new(Lang::Pt, Lang::Br).unwrap()), None);
    }

    #[test]
    fn the_pace_counts_missed_days() {
        let mut save = Save::default();
        let now = |day| Now { secs: day * 86_400, day };
        save.days.insert(10, Day { seconds: 3600, ..Day::default() });
        assert_eq!(pace(&save, now(11)), None);
        assert_eq!(pace(&save, now(13)), Some(15.0));
        assert_eq!(pace(&save, now(40)), Some(0.0));
    }
}
