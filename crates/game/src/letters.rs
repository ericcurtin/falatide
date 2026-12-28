// SPDX-License-Identifier: Apache-2.0
//! Which letters are drawn for the first time, and when. A new one is worked out and its whole texture goes to the card
//! again, so all of them belong to the start, see `warm.rs`. With `--pace` it is told which one came late.
//!
//! In debug builds the game stops where something like that, or a search through the whole course, happens while somebody
//! plays. On a fast computer nobody would notice it.

use crate::{
    args::Args,
    frame::Exercise,
    paint::Paint,
    ui::Fonts,
    warm::{BOLD, Letters, NAME, PLAIN},
};
use bevy::{
    prelude::*,
    text::{FontAtlasKey, FontAtlasSet, FontSize, FontSource, TextLayoutInfo},
    ui::{UiSystems, widget::text_system},
};
use falatide_core::content::asked;
use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};

pub struct LettersPlugin;

impl Plugin for LettersPlugin {
    fn build(&self, app: &mut App) {
        if app.world().get_resource::<Args>().is_some_and(|a| a.pace) {
            let around = (begin.after(UiSystems::Layout).before(text_system), tell.after(text_system));
            app.init_resource::<Known>().add_systems(PostUpdate, around);
        }
        if cfg!(debug_assertions) {
            app.add_systems(Last, (sizes, late.after(sizes), course, paints));
        }
    }
}

/// The engine catches what goes wrong in a system and plays on, so this ends the program itself.
fn stop(why: &str) {
    if cfg!(test) {
        panic!("{why}");
    }
    error!("stopped: {why}");
    std::process::abort();
}

/// Whether letters of this size are made at the start, bold or plain, or in a test either of them.
pub fn is_ready(size: f32, bold: Option<bool>) -> bool {
    let (in_bold, in_plain) = (BOLD.contains(&size) || size == NAME, PLAIN.contains(&size));
    bold.map_or(in_bold || in_plain, |bold| if bold { in_bold } else { in_plain })
}

/// No text has letters of another size.
pub fn sizes(
    fonts: Res<Fonts>,
    texts: Query<(&Text, &TextFont), Or<(Changed<TextFont>, Changed<Text>)>>,
    spans: Query<(&TextSpan, &TextFont), Or<(Changed<TextFont>, Changed<TextSpan>)>>,
) {
    let all = texts.iter().map(|(t, f)| (&t.0, f)).chain(spans.iter().map(|(t, f)| (&t.0, f)));
    for (text, font) in all {
        let (FontSource::Handle(f), FontSize::Px(size)) = (&font.font, font.font_size) else { continue };
        let bold = (fonts.bold != fonts.text).then(|| *f == fonts.bold);
        let known = *f == fonts.bold || *f == fonts.text;
        if known && !text.is_empty() && !is_ready(size, bold) {
            stop(&format!("no letters of {size} are ready for {text:?}"));
        }
    }
}

/// Once the first letters are made, none is new in their sizes. What the player types may be anything.
fn late(
    atlases: Res<FontAtlasSet>,
    first: Query<(), With<Letters>>,
    exercise: Option<Res<State<Exercise>>>,
    mut known: Local<HashMap<FontAtlasKey, usize>>,
) {
    let typed = exercise.is_some_and(|e| *e.get() == Exercise::Letter);
    for (key, all) in atlases.iter() {
        let count = all.iter().map(|a| a.glyph_to_atlas_index.len()).sum::<usize>();
        if !first.is_empty() {
            known.insert(*key, count);
            continue;
        }
        // In a window of another size all letters are others.
        let Some(old) = known.get_mut(key) else { continue };
        let new = count - std::mem::replace(old, count);
        let size = f32::from_bits(key.font_size_bits);
        if new > 0 && !typed {
            stop(&format!("{new} letters of {size} are drawn for the first time in the middle of the game"));
        }
    }
}

/// How many pictures in a row may ask for the course. A round that begins asks in a few.
pub const ROW: usize = 20;

/// Counts pictures in a row in which somebody asks for something.
#[derive(Default)]
pub struct Row {
    asked: usize,
    long: usize,
}

impl Row {
    /// Whether it has gone on for too long.
    pub fn is_too_long(&mut self, asked: usize, most: usize) -> bool {
        self.long = if asked > self.asked { self.long + 1 } else { 0 };
        self.asked = asked;
        self.long > most
    }
}

/// Pictures in a row in which a paint may change. A colour that spreads, or a thing on its way home, needs some seconds.
const SPREADS: usize = 1200;

fn paints(mut news: MessageReader<AssetEvent<Paint>>, mut row: Local<Row>, mut count: Local<usize>) {
    *count += news.read().filter(|n| matches!(n, AssetEvent::Modified { .. })).count();
    if row.is_too_long(*count, SPREADS) {
        stop("some paint is new in every picture");
    }
}

fn course(mut row: Local<Row>) {
    let (count, who) = asked::count();
    if row.is_too_long(count, ROW) {
        stop(&format!("somebody goes through the course in every picture: {who:?}"));
    }
}

#[derive(Resource)]
struct Known {
    all: HashMap<FontAtlasKey, HashSet<u16>>,
    began: Instant,
}

impl Default for Known {
    fn default() -> Self {
        Known { all: HashMap::new(), began: Instant::now() }
    }
}

fn begin(mut known: ResMut<Known>) {
    known.began = Instant::now();
}

fn tell(
    mut known: ResMut<Known>,
    time: Res<Time<Real>>,
    atlases: Res<FontAtlasSet>,
    texts: Query<(&Text, &TextFont, Ref<TextLayoutInfo>)>,
) {
    let ms = known.began.elapsed().as_secs_f32() * 1000.0;
    let mut new = vec![];
    for (key, all) in atlases.iter() {
        let known = known.all.entry(*key).or_default();
        for glyph in all.iter().flat_map(|a| a.glyph_to_atlas_index.keys()).filter(|g| !known.contains(&g.glyph_id)) {
            new.push((f32::from_bits(key.font_size_bits), key.id, glyph.glyph_id));
        }
        known.extend(all.iter().flat_map(|a| a.glyph_to_atlas_index.keys()).map(|g| g.glyph_id));
    }
    if new.is_empty() && ms < 2.0 {
        return;
    }
    let laid: Vec<_> = texts
        .iter()
        .filter(|t| t.2.is_changed())
        .map(|(t, f, _)| format!("{:?} {:?}", f.font_size, t.0.chars().take(40).collect::<String>()))
        .collect();
    new.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let some: Vec<_> = new.iter().take(12).collect();
    info!(
        "letters at {:.2} s: {ms:.1} ms, {} new {some:?}, {} texts laid out: {}",
        time.elapsed_secs(),
        new.len(),
        laid.len(),
        laid.join(" | ")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sizes that are written in the code, also of texts that no test ever shows.
    #[test]
    fn every_size_in_the_code_is_made_at_the_start() {
        let mut count = 0;
        for file in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap() {
            let file = file.unwrap().path();
            let Ok(text) = std::fs::read_to_string(&file) else { continue };
            for (name, bold) in [("fonts.bold, ", true), ("fonts.text, ", false)] {
                for (_, rest) in text.match_indices(name).map(|(i, _)| text.split_at(i + name.len())) {
                    let end = rest.find([',', ')']).unwrap_or(0);
                    let Ok(size) = rest[..end].trim().parse::<f32>() else { continue };
                    count += 1;
                    assert!(is_ready(size, Some(bold)), "{size} in {file:?}, bold: {bold}");
                }
            }
        }
        assert!(count > 40, "{count}");
        // The buttons of the title page are bold, and get their size as a number of their own.
        let title = include_str!("arrival.rs");
        let pills: Vec<f32> = (title.lines().filter(|l| l.trim_start().starts_with("pill(p, ")))
            .map(|l| l.split(", ").find_map(|part| part.parse().ok()).expect(l))
            .collect();
        assert!(pills.len() > 6 && pills.iter().all(|size| is_ready(*size, Some(true))), "{pills:?}");
    }

    #[test]
    fn a_row_ends_with_a_picture_without_a_question() {
        let mut row = Row::default();
        let mut asked = 0;
        for i in 0..200 {
            asked += usize::from(i % 5 != 0);
            assert!(!row.is_too_long(asked, 4), "{i}");
        }
        assert!((0..6).any(|i| row.is_too_long(asked + 1 + i, 4)));
    }
}
