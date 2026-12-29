// SPDX-License-Identifier: Apache-2.0
//! Badges: one for each level of a language learned, won by passing its exam in the game and by nothing else. They belong to
//! the language learned, whatever it was learned from. The two courses between the kinds of Portuguese teach only
//! differences, so each has a badge of its own kind, without a level.
//!
//! What was won stays. A worse exam changes nothing, and a badge that this version does not know is kept as it is. Versions up
//! to 0.1.79 leave out of a save what they do not know, so each badge is also written down as a mark among the things that
//! the player was told: a list that they keep.

use crate::{
    level::Level,
    progress::{Now, Save},
    Direction, Lang,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// What a badge stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Badge {
    /// A level of a language learned.
    Level(Lang, Level),
    /// The differences between the two kinds of Portuguese, for who speaks one and learns the other.
    Between(Direction),
}

impl Badge {
    /// The badge that the exam of a level gives in this direction.
    pub fn of(direction: Direction, level: Level) -> Badge {
        if direction.is_contrast() {
            Badge::Between(direction)
        } else {
            Badge::Level(direction.to(), level)
        }
    }

    /// All there will ever be, the levels without a course too: language after language, and at last the two between the
    /// kinds of Portuguese.
    pub fn all() -> impl Iterator<Item = Badge> {
        let levels = Lang::ALL.into_iter().flat_map(|to| Level::ALL.map(|level| Badge::Level(to, level)));
        levels.chain(Direction::all().filter(|d| d.is_contrast()).map(Badge::Between))
    }

    /// The language that was learned for it.
    pub fn to(self) -> Lang {
        match self {
            Badge::Level(to, _) => to,
            Badge::Between(direction) => direction.to(),
        }
    }

    /// Whether there is a course that leads to it.
    pub fn is_there(self) -> bool {
        match self {
            Badge::Level(_, level) => level.has_course(),
            Badge::Between(_) => true,
        }
    }

    /// The key in the save, such as `pt-A1` or `pt-br`.
    pub fn key(self) -> String {
        match self {
            Badge::Level(to, level) => format!("{}-{level:?}", to.key()),
            Badge::Between(direction) => direction.key(),
        }
    }

    pub fn from_key(key: &str) -> Option<Badge> {
        Badge::all().find(|b| b.key() == key)
    }
}

/// How a badge was won.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Won {
    /// The day of the first passed exam, as in [`Now`].
    pub day: i64,
    /// The language it was learned from then.
    pub from: Lang,
    /// The best result of all exams.
    pub percent: u8,
    /// The player has seen the moment in which it is given.
    #[serde(default)]
    pub shown: bool,
}

/// Badges by key. What cannot be read is kept, because a newer version may have written it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Badges(BTreeMap<String, Value>);

const MARK: &str = "badge ";

fn mark(key: &str, won: &Won) -> String {
    format!("{MARK}{key} {} {} {} {}", won.day, won.from.key(), won.percent, u8::from(won.shown))
}

fn read(mark: &str) -> Option<(Badge, Won)> {
    let mut parts = mark.strip_prefix(MARK)?.split(' ');
    let badge = Badge::from_key(parts.next()?)?;
    let (day, from) = (parts.next()?.parse().ok()?, Lang::from_key(parts.next()?)?);
    let percent = parts.next()?.parse().ok().filter(|p| *p <= 100)?;
    Some((badge, Won { day, from, percent, shown: parts.next() == Some("1") }))
}

impl Badges {
    pub fn get(&self, badge: Badge) -> Option<Won> {
        Won::deserialize(self.0.get(&badge.key())?).ok()
    }

    /// Adds one, or what is better in it. Returns whether it is a new one.
    fn add(&mut self, badge: Badge, won: Won) -> bool {
        let old = self.get(badge);
        let won = old.map_or(won, |old| Won {
            percent: old.percent.max(won.percent),
            shown: old.shown || won.shown,
            // The first time counts.
            ..if won.day < old.day { won } else { old }
        });
        if let Ok(value) = serde_json::to_value(won) {
            self.0.insert(badge.key(), value);
        }
        old.is_none()
    }

    /// Brings the badges and the marks together: each has what the other lost.
    fn settle(&mut self, told: &mut BTreeSet<String>) {
        told.iter().filter_map(|t| read(t)).for_each(|(badge, won)| _ = self.add(badge, won));
        for (badge, won) in Badge::all().filter_map(|b| Some((b, self.get(b)?))) {
            let key = badge.key();
            told.retain(|t| !t.strip_prefix(MARK).is_some_and(|t| t.split(' ').next() == Some(&key)));
            told.insert(mark(&key, &won));
        }
    }
}

impl Save {
    pub fn badge(&self, badge: Badge) -> Option<Won> {
        self.badges.get(badge)
    }

    /// Those that were won, in the order of [`Badge::all`].
    pub fn badges_won(&self) -> Vec<(Badge, Won)> {
        Badge::all().filter_map(|b| Some((b, self.badge(b)?))).collect()
    }

    /// Books a passed exam. Returns whether the badge is a new one.
    pub(crate) fn win(&mut self, badge: Badge, from: Lang, percent: u8, now: Now) -> bool {
        let new = self.badges.add(badge, Won { day: now.day, from, percent, shown: false });
        self.badges.settle(&mut self.told);
        new
    }

    /// The badge whose moment the player has not seen yet.
    pub fn badge_to_show(&self) -> Option<(Badge, Won)> {
        self.badges_won().into_iter().find(|(_, won)| !won.shown)
    }

    /// The player has seen how this one was given.
    pub fn badge_shown(&mut self, badge: Badge) {
        if let Some(won) = self.badge(badge) {
            self.badges.add(badge, Won { shown: true, ..won });
            self.badges.settle(&mut self.told);
        }
    }

    /// Call it once after loading. Brings back a badge that only its mark still knows, and gives one for each exam that was
    /// passed before there were badges. Returns whether anything is new.
    pub fn settle_badges(&mut self, now: Now) -> bool {
        let before = self.badges_won().len();
        self.badges.settle(&mut self.told);
        let passed = |d: Direction| Some((d, self.journeys.get(&d.key())?.exam?));
        // The best of those from which the same language was learned comes first.
        let mut exams: Vec<_> = Direction::all().filter_map(passed).collect();
        exams.sort_by_key(|(_, percent)| std::cmp::Reverse(*percent));
        for (direction, percent) in exams {
            // Up to 0.1.79 there was only this one.
            let badge = Badge::of(direction, Level::A1);
            if self.badge(badge).is_none() {
                self.win(badge, direction.from(), percent, now);
            }
        }
        self.badges_won().len() > before
    }
}
