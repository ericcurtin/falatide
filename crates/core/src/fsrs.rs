// SPDX-License-Identifier: Apache-2.0
//! The FSRS-5 memory model: how well something is remembered now, and when to ask again.
//! Formulas and default weights are those published by the open-spaced-repetition project.

use serde::{Deserialize, Serialize};

const W: [f64; 19] = [
    0.40255, 1.18385, 3.173, 15.69105, 7.1949, 0.5345, 1.4604, 0.0046, 1.54575, 0.1192, 1.01925, 1.9395, 0.11, 0.29605,
    2.2698, 0.2315, 2.9898, 0.51655, 0.6621,
];
const DECAY: f64 = -0.5;
const FACTOR: f64 = 19.0 / 81.0;
const SHORTEST: f64 = 0.01;
const LONGEST: f64 = 36_500.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Grade {
    Again = 1,
    Hard = 2,
    Good = 3,
    Easy = 4,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Memory {
    /// Days until recall falls to 90%.
    pub stability: f64,
    /// From 1, easy, to 10, hard.
    pub difficulty: f64,
}

fn first_difficulty(grade: Grade) -> f64 {
    W[4] - (W[5] * (grade as u8 as f64 - 1.0)).exp() + 1.0
}

impl Memory {
    pub fn first(grade: Grade) -> Memory {
        Memory { stability: W[grade as usize - 1], difficulty: first_difficulty(grade).clamp(1.0, 10.0) }
    }

    /// The chance of recall after `days`.
    pub fn recall(&self, days: f64) -> f64 {
        (1.0 + FACTOR * days.max(0.0) / self.stability).powf(DECAY)
    }

    /// Days until recall falls to `wanted`.
    pub fn interval(&self, wanted: f64) -> f64 {
        self.stability / FACTOR * (wanted.clamp(0.5, 0.99).powf(1.0 / DECAY) - 1.0)
    }

    /// The memory after an answer given `days` after the last one.
    pub fn review(&self, grade: Grade, days: f64) -> Memory {
        let g = grade as u8 as f64;
        let (s, d) = (self.stability, self.difficulty);
        let stability = if days < 1.0 {
            s * (W[17] * (g - 3.0 + W[18])).exp()
        } else {
            let r = self.recall(days);
            if grade == Grade::Again {
                let lapsed = W[11] * d.powf(-W[12]) * ((s + 1.0).powf(W[13]) - 1.0) * (W[14] * (1.0 - r)).exp();
                lapsed.min(s)
            } else {
                let hard = if grade == Grade::Hard { W[15] } else { 1.0 };
                let easy = if grade == Grade::Easy { W[16] } else { 1.0 };
                let growth = W[8].exp() * (11.0 - d) * s.powf(-W[9]) * ((W[10] * (1.0 - r)).exp() - 1.0);
                s * (1.0 + growth * hard * easy)
            }
        };
        let step = -W[6] * (g - 3.0) * (10.0 - d) / 9.0;
        let difficulty = W[7] * first_difficulty(Grade::Easy) + (1.0 - W[7]) * (d + step);
        Memory { stability: stability.clamp(SHORTEST, LONGEST), difficulty: difficulty.clamp(1.0, 10.0) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Grade::*;

    #[test]
    fn stability_is_the_time_to_ninety_percent() {
        for grade in [Again, Hard, Good, Easy] {
            let m = Memory::first(grade);
            assert!((m.recall(m.stability) - 0.9).abs() < 1e-9);
            assert!((m.interval(0.9) - m.stability).abs() < 1e-9);
            assert_eq!(m.recall(0.0), 1.0);
        }
    }

    #[test]
    fn better_answers_last_longer() {
        let m = Memory::first(Good);
        let after = [Again, Hard, Good, Easy].map(|g| m.review(g, 3.0));
        assert!(after.windows(2).all(|w| w[0].stability < w[1].stability));
        assert!(after.windows(2).all(|w| w[0].difficulty > w[1].difficulty));
        assert!(after[0].stability < m.stability && after[1].stability > m.stability);
    }

    #[test]
    fn remembering_after_a_longer_gap_teaches_more() {
        let m = Memory::first(Good);
        assert!(m.review(Good, 6.0).stability > m.review(Good, 2.0).stability);
    }

    #[test]
    fn on_time_reviews_spread_out() {
        let mut m = Memory::first(Good);
        let mut gaps = Vec::new();
        for _ in 0..6 {
            let gap = m.interval(0.9).round().max(1.0);
            gaps.push(gap);
            m = m.review(Good, gap);
        }
        assert!(gaps.windows(2).all(|w| w[1] > w[0]), "{gaps:?}");
        assert!(gaps[5] > 100.0, "{gaps:?}");
    }

    #[test]
    fn values_stay_in_range_whatever_the_answers() {
        for pattern in 0..256u32 {
            let mut m = Memory::first(Again);
            for i in 0..40 {
                let grade = [Again, Hard, Good, Easy][(pattern >> (i % 4 * 2) & 3) as usize];
                m = m.review(grade, f64::from(i % 5) * 9.0);
                assert!(m.stability.is_finite() && (SHORTEST..=LONGEST).contains(&m.stability));
                assert!((1.0..=10.0).contains(&m.difficulty));
            }
        }
    }
}
