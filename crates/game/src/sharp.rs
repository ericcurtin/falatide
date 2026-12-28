// SPDX-License-Identifier: Apache-2.0
//! How many pixels a computer draws. Fewer help only a graphics card that is too slow, and a picture can be late for many
//! other reasons: the screen, another program, too much for the processor. So single late pictures count for nothing here,
//! and whatever is changed is looked at afterwards and taken back if it was in vain. Phones have a quicker rule in
//! `camera.rs`: there it is nearly always the card.

use bevy::{
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        renderer::{RenderGraph, RenderGraphSystems},
    },
};
use std::{
    collections::VecDeque,
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering::Relaxed},
    },
    time::Instant,
};

/// The least share of the picture.
pub const LEAST: f32 = 0.5;
/// The pictures of so many milliseconds tell what is usual, and at least so many. The longest tenth does not count.
const LONG: f32 = 1200.0;
const SOME: usize = 10;
/// Seconds for which the usual one has to be too long, until hardly any of those before are among them.
const LASTS: f32 = 0.8;
/// Pictures after a change that were begun before it.
const OLD: usize = 4;
/// Milliseconds of a usual picture that is in time. With more a screen with 60 pictures a second shows some of them twice.
const IN_TIME: f32 = 19.0;
/// Nothing takes that long: the window was hidden, or the computer slept.
const AWAY: f32 = 1000.0;
/// A single long picture counts for no more than this, or two of them would look like a second of trouble.
const ONE: f32 = 100.0;
/// Seconds in time before more pixels are tried, and how many more.
const CALM: f32 = 5.0;
const MORE: f32 = 0.08;
/// Seconds before something is tried again: fewer pixels that did not help, and as many as were too much. Each time it
/// takes twice as long.
const VAIN: f32 = 300.0;
const MUCH: f32 = 30.0;

/// What was changed last and has not been looked at yet: the share before, and the usual picture then.
#[derive(Clone, Copy, Debug)]
enum Try {
    Fewer(f32, f32),
    More(f32),
}

/// Something that is not tried again for some seconds.
#[derive(Clone, Copy, Debug)]
struct Rest {
    /// The usual picture that fewer pixels did not help, or the share that was too much.
    from: f32,
    left: f32,
    next: f32,
}

impl Rest {
    fn new(next: f32) -> Self {
        Rest { from: 0.0, left: 0.0, next }
    }

    fn begin(&mut self, from: f32) {
        *self = Rest { from, left: self.next, next: self.next * 2.0 };
    }
}

#[derive(Debug)]
pub struct Fair {
    /// The last pictures in milliseconds, and how much of each was a wait for the card or the screen.
    seen: VecDeque<(f32, f32)>,
    sum: f32,
    old: usize,
    /// For how many seconds the usual one has been too long, or in time.
    slow: f32,
    calm: f32,
    tried: Option<Try>,
    vain: Rest,
    much: Rest,
}

impl Default for Fair {
    fn default() -> Self {
        let (vain, much) = (Rest::new(VAIN), Rest::new(MUCH));
        Fair { seen: default(), sum: 0.0, old: OLD, slow: 0.0, calm: 0.0, tried: None, vain, much }
    }
}

impl Fair {
    /// Takes the time of a picture and what of it was a wait, and tells the share of pixels for the next one.
    pub fn judge(&mut self, share: f32, ms: f32, wait: f32) -> f32 {
        let dt = ms.min(AWAY) / 1000.0;
        (self.vain.left, self.much.left) = (self.vain.left - dt, self.much.left - dt);
        if ms > AWAY {
            self.anew();
            return share;
        }
        if self.old > 0 {
            self.old -= 1;
            return share;
        }
        self.seen.push_back((ms, wait.min(ms)));
        self.sum += ms.min(ONE);
        if self.seen.len() < SOME || self.sum < LONG {
            return share;
        }
        while let Some(first) = self.seen.front().filter(|p| self.seen.len() > SOME && self.sum - p.0.min(ONE) >= LONG)
        {
            self.sum -= first.0.min(ONE);
            self.seen.pop_front();
        }
        let (usual, wait) = self.usual();
        let slow = usual > IN_TIME;
        (self.slow, self.calm) = if slow { (self.slow + dt.min(ONE / 1000.0), 0.0) } else { (0.0, self.calm + dt) };
        // Whoever waits less than half of the time has too much to do elsewhere.
        let card = slow && wait > usual * 0.5;
        let to = match self.tried.take() {
            // Where the screen has a beat, a card that is a little too slow still misses every other one.
            Some(tried @ Try::Fewer(_, before)) if slow && usual > before * 0.9 && share > LEAST => {
                self.tried = Some(tried);
                LEAST
            }
            Some(Try::Fewer(from, before)) if slow && usual > before * 0.9 => {
                self.vain.begin(before);
                from
            }
            Some(Try::More(from)) if card => {
                self.much.begin(share);
                from
            }
            other => {
                if let Some(Try::Fewer(from, _)) = other {
                    self.much.begin(from);
                }
                let again = self.vain.left <= 0.0 || usual > self.vain.from * 1.25;
                let more = (share + MORE).min(1.0);
                if card && again && share > LEAST && self.slow >= LASTS {
                    self.tried = Some(Try::Fewer(share, usual));
                    (share * (16.0 / usual).sqrt().clamp(0.7, 0.92)).max(LEAST)
                } else if self.calm > CALM && share < 1.0 && (self.much.left <= 0.0 || more < self.much.from - 0.001) {
                    self.tried = Some(Try::More(share));
                    more
                } else {
                    share
                }
            }
        };
        if to != share {
            self.anew();
        }
        to
    }

    fn anew(&mut self) {
        self.seen.clear();
        (self.sum, self.old, self.slow, self.calm) = (0.0, OLD, 0.0, 0.0);
    }

    fn usual(&self) -> (f32, f32) {
        let mut all: Vec<_> = self.seen.iter().copied().collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all.truncate(all.len() - all.len().div_ceil(10));
        let n = all.len() as f32;
        (all.iter().map(|p| p.0).sum::<f32>() / n, all.iter().map(|p| p.1).sum::<f32>() / n)
    }
}

/// How long the drawing thread waited for the screen and the card in its last picture. The bits of milliseconds.
#[derive(Resource, Clone, Default)]
pub struct Waits(Arc<AtomicU32>);

impl Waits {
    pub fn last(&self) -> f32 {
        f32::from_bits(self.0.load(Relaxed))
    }
}

#[derive(Resource)]
struct Clock {
    from: Instant,
    sum: f32,
    waits: Waits,
}

/// Looks at the watch where the drawing thread asks the screen for its next picture, and where it hands one over.
pub fn begin(app: &mut App) {
    let waits = Waits::default();
    app.insert_resource(waits.clone());
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    let start = |mut c: ResMut<Clock>| c.from = Instant::now();
    let stop = |c: &mut Clock| c.sum += c.from.elapsed().as_secs_f32() * 1000.0;
    use RenderSystems as Set;
    render
        .insert_resource(Clock { from: Instant::now(), sum: 0.0, waits })
        .add_systems(RenderGraph, start.after(RenderGraphSystems::Submit).before(RenderGraphSystems::Finish))
        .add_systems(
            Render,
            (
                start.after(Set::Specialize).before(Set::PrepareViews),
                (move |mut c: ResMut<Clock>| stop(&mut c)).after(Set::PrepareViews).before(Set::Queue),
                (move |mut c: ResMut<Clock>| {
                    stop(&mut c);
                    let sum = std::mem::take(&mut c.sum);
                    c.waits.0.store(sum.to_bits(), Relaxed);
                })
                .after(Set::Render)
                .before(Set::Cleanup),
            ),
        );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A computer: milliseconds that the card needs for the whole picture, those of the processor, and whether the screen
    /// takes a picture only every 16.7.
    struct Pc {
        card: f32,
        processor: f32,
        beat: bool,
        fair: Fair,
        share: f32,
        /// Every change: when and to which share.
        changes: Vec<(f32, f32)>,
        t: f32,
    }

    impl Pc {
        fn new(card: f32, processor: f32, beat: bool) -> Self {
            Pc { card, processor, beat, fair: default(), share: 1.0, changes: vec![], t: 0.0 }
        }

        /// Plays for some seconds. Every so many pictures one of them is late for another reason.
        fn play(&mut self, seconds: f32, hiccup: Option<(usize, f32)>) -> &mut Self {
            let until = self.t + seconds;
            for n in 1.. {
                let card = 2.0 + self.card * self.share * self.share;
                let need = card.max(self.processor);
                let mut ms = if self.beat { (need / 16.667).ceil() * 16.667 } else { need.max(16.667) };
                let mut wait = if card >= self.processor { ms - self.processor.min(6.0) } else { ms - self.processor };
                if let Some((_, long)) = hiccup.filter(|h| n % h.0 == 0) {
                    (ms, wait) = (long, long - 5.0);
                }
                self.t += ms / 1000.0;
                let to = self.fair.judge(self.share, ms, wait);
                if to != self.share {
                    self.changes.push((self.t, to));
                    self.share = to;
                }
                if self.t > until {
                    return self;
                }
            }
            unreachable!()
        }
    }

    #[test]
    fn single_late_pictures_take_nothing_away() {
        for hiccup in [(200, 170.0), (60, 170.0), (25, 36.0), (12, 40.0), (300, 2000.0)] {
            let mut pc = Pc::new(9.0, 6.0, true);
            pc.play(200.0, Some(hiccup));
            assert!(pc.changes.is_empty(), "{hiccup:?}: {:?}", pc.changes);
        }
    }

    #[test]
    fn a_slow_card_gets_fewer_pixels() {
        for beat in [false, true] {
            for card in (18..100).step_by(5).map(|c| c as f32) {
                let mut pc = Pc::new(card, 6.0, beat);
                pc.play(5.0, None);
                assert!(pc.share < 0.93, "{card} {beat}: {:?}", pc.changes);
                pc.play(400.0, Some((150, 60.0)));
                let need = 2.0 + card * pc.share * pc.share;
                // For some not even the least is enough, and they keep what helped.
                let never = 2.0 + card * LEAST * LEAST >= if beat { 16.667 } else { IN_TIME };
                assert!(need < IN_TIME || never, "{card} {beat}: {need} with {}", pc.share);
                // As sharp as it can be, but for two steps.
                assert!(2.0 + card * (pc.share + 2.0 * MORE).powi(2) > 16.6, "{card} {beat}: {}", pc.share);
                // Nobody sees it going up and down.
                let late = pc.changes.iter().filter(|c| c.0 > 120.0).count();
                assert!(late <= 4, "{card} {beat}: {:?}", pc.changes);
            }
        }
    }

    /// As when the processor has to draw: hardly 6 pictures a second, and many take much longer.
    #[test]
    fn the_slowest_card_is_not_forgotten() {
        for hiccup in [None, Some((5, 300.0)), Some((8, 700.0))] {
            let mut pc = Pc::new(170.0, 6.0, false);
            pc.play(9.0, hiccup);
            assert!(pc.share < 0.75, "{hiccup:?}: {:?}", pc.changes);
            pc.play(60.0, hiccup);
            assert_eq!(pc.share, LEAST, "{hiccup:?}: {:?}", pc.changes);
        }
    }

    #[test]
    fn two_long_ones_in_a_row_are_no_slow_card() {
        for long in [120.0, 300.0, 900.0] {
            let (mut fair, mut share) = (Fair::default(), 1.0);
            for n in 0..60 * 120 {
                let ms = if n % 300 < 2 { long } else { 16.7 };
                share = fair.judge(share, ms, ms - 5.0);
                assert_eq!(share, 1.0, "{long}");
            }
        }
    }

    #[test]
    fn what_the_processor_does_costs_no_pixels() {
        for processor in [22.0, 28.0, 40.0] {
            for beat in [false, true] {
                let mut pc = Pc::new(9.0, processor, beat);
                pc.play(200.0, Some((100, 170.0)));
                assert!(pc.changes.is_empty(), "{processor} {beat}: {:?}", pc.changes);
            }
        }
    }

    /// A television with 30 pictures a second: all are slow, all is waiting, and no pixel helps.
    #[test]
    fn what_was_in_vain_is_taken_back() {
        let (mut fair, mut share, mut changes) = (Fair::default(), 1.0, vec![]);
        for n in 0..30 * 1200 {
            let to = fair.judge(share, 33.3, 27.0);
            if to != share {
                changes.push((n as f32 / 30.0, to));
            }
            share = to;
        }
        assert_eq!(share, 1.0);
        assert_eq!(changes.len(), 9, "after 5 minutes and after 15: {changes:?}");
        assert!(changes[2].0 - changes[0].0 < 4.0 && changes[3].0 - changes[2].0 > 299.0, "{changes:?}");
    }

    #[test]
    fn a_warm_card_gets_relief_and_a_cool_one_its_pixels_back() {
        let mut pc = Pc::new(12.0, 6.0, true);
        pc.play(60.0, Some((200, 170.0)));
        assert_eq!(pc.share, 1.0);
        pc.card = 24.0;
        pc.play(3.0, None);
        assert!(pc.share < 0.8, "{:?}", pc.changes);
        pc.play(60.0, None);
        assert!((0.6..0.9).contains(&pc.share), "{:?}", pc.changes);
        // Hiccups do not hold it back.
        pc.card = 12.0;
        pc.play(150.0, Some((200, 170.0)));
        assert_eq!(pc.share, 1.0, "{:?}", pc.changes);
        // Another program needs the card for a moment.
        let before = pc.t;
        pc.card = 30.0;
        pc.play(4.0, None);
        assert!(pc.share < 0.9);
        pc.card = 12.0;
        pc.play(200.0, None);
        assert_eq!(pc.share, 1.0, "{:?}", pc.changes.iter().filter(|c| c.0 > before).collect::<Vec<_>>());
    }
}
