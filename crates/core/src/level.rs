// SPDX-License-Identifier: Apache-2.0
//! The six levels of the Common European Framework, and which of them can be learned here.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Level {
    A1,
    A2,
    B1,
    B2,
    C1,
    C2,
}

impl Level {
    pub const ALL: [Level; 6] = [Level::A1, Level::A2, Level::B1, Level::B2, Level::C1, Level::C2];

    /// Whether there is a course with an exam. This is the only place that says so. A level without one is shown as not
    /// there yet and never as open.
    pub fn has_course(self) -> bool {
        match self {
            Level::A1 => true,
            Level::A2 | Level::B1 | Level::B2 | Level::C1 | Level::C2 => false,
        }
    }
}
