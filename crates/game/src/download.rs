// SPDX-License-Identifier: Apache-2.0
//! The rest of a language's voices, for programs that carry only the first ones. The player asks for
//! it once, and it stays beside the saves.

use crate::{
    book::{self, Book},
    frame::tr,
    ui::{Fonts, INK, PAPER, QUIET, SEA, SUN, Tap, label},
    voice::{Effect, heard},
};
use bevy::{prelude::*, tasks::IoTaskPool, window::AppLifecycle};
use falatide_core::{
    Lang,
    content::a1,
    path::stops,
    voice::{self, EARLY, Remote, remote, take_over},
};
use falatide_fetch::{Download, Rules, State, Trouble, Wanted, begun};
use std::{
    fs,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering::Relaxed},
    },
};

/// Whether the whole pack of a language is on the device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum Here {
    /// Nobody has looked yet.
    Unknown,
    /// It is being looked for or read.
    Reading,
    No,
    Yes,
}

#[derive(Resource, Default)]
pub struct Voices {
    here: Arc<[AtomicU8; 4]>,
    job: Option<(Lang, Download)>,
    /// What ended the last one.
    trouble: Option<(Lang, Trouble)>,
    /// Called off by the player, whose wish counts until the button is pressed again.
    unwanted: Option<Lang>,
    /// Arrived since the start of the game.
    new: Option<Lang>,
}

impl Voices {
    fn here(&self, lang: Lang) -> Here {
        [Here::Unknown, Here::Reading, Here::No, Here::Yes][usize::from(self.here[lang as usize].load(Relaxed).min(3))]
    }

    /// Reads a complete pack beside the game, because it takes longer than a frame.
    fn read(&self, lang: Lang, from: &'static str) {
        let (here, path) = (self.here.clone(), place(lang, from));
        here[lang as usize].store(Here::Reading as u8, Relaxed);
        IoTaskPool::get()
            .spawn(async move {
                let pack = fs::read(&path).ok();
                let there = pack.is_some();
                let found = if pack.is_some_and(|p| take_over(lang, p)) { Here::Yes } else { Here::No };
                if there && found == Here::No {
                    // It cannot be used, so it can be fetched again.
                    let _ = fs::remove_file(&path);
                }
                here[lang as usize].store(found as u8, Relaxed);
            })
            .detach();
    }

    fn start(&mut self, lang: Lang, from: Remote) {
        let wanted = Wanted {
            url: from.url.into(),
            sha256: from.sha256.into(),
            bytes: from.bytes,
            to: place(lang, from.sha256),
        };
        (self.trouble, self.unwanted) = (None, None);
        self.job = Some((lang, Download::start(wanted, Rules::default())));
    }

    /// Whether a language that has no voices in the program has none beside it either, and nothing was said yet.
    pub fn none(&self, book: &Book) -> bool {
        let new = book.save.journey().is_none_or(|j| j.stages.is_empty());
        EARLY == 0 && new && book.save.settings.voices && !matches!(self.view(book.to()), View::Nothing | View::Done)
    }

    fn view(&self, lang: Lang) -> View {
        if remote(lang).is_none() {
            return View::Nothing;
        }
        match (self.here(lang), &self.job, self.trouble) {
            (Here::Yes, ..) if self.new == Some(lang) => View::Done,
            (Here::Yes, ..) => View::Nothing,
            (_, Some((l, job)), _) if *l == lang => match job.state() {
                State::Waiting => View::Waiting,
                State::Checking | State::Done => View::Checking,
                _ => View::Loading,
            },
            (Here::Unknown | Here::Reading, ..) => View::Nothing,
            (_, _, Some((l, trouble))) if l == lang => View::Failed(trouble),
            _ => View::Offer,
        }
    }
}

fn folder() -> PathBuf {
    book::folder().join("voices")
}

/// The name holds the checksum, so a newer pack never meets an older one.
fn place(lang: Lang, sha256: &str) -> PathBuf {
    folder().join(format!("{}-{}.bin", lang.key(), sha256.get(..16).unwrap_or(sha256)))
}

/// What the row shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum View {
    #[default]
    Nothing,
    Offer,
    Loading,
    Waiting,
    Checking,
    Done,
    Failed(Trouble),
}

/// A place for the offer, the progress or the end, whatever there is to say.
#[derive(Component, Default)]
struct Row(View);

#[derive(Component)]
struct Bar;

#[derive(Component)]
struct Count;

#[derive(Component, Clone, Copy)]
enum Act {
    Get,
    CallOff,
}

pub struct DownloadPlugin;

impl Plugin for DownloadPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Voices>()
            .add_systems(Startup, tidy)
            .add_systems(Update, (look, act, follow, fill, count).chain());
    }
}

/// Deletes packs that this version of the game does not use.
fn tidy() {
    IoTaskPool::get()
        .spawn(async {
            let used: Vec<PathBuf> = Lang::ALL.into_iter().filter_map(|l| Some(place(l, remote(l)?.sha256))).collect();
            for file in fs::read_dir(folder()).into_iter().flatten().flatten().map(|e| e.path()) {
                if !used.iter().any(|u| file == *u || file.to_string_lossy() == format!("{}.part", u.display())) {
                    let _ = fs::remove_file(file);
                }
            }
        })
        .detach();
}

/// Takes a pack that is there, and goes on with a download that the player began earlier.
fn look(book: Res<Book>, mut voices: ResMut<Voices>, mut news: MessageReader<AppLifecycle>) {
    let lang = book.to();
    let back = news.read().any(|n| *n == AppLifecycle::Running);
    let Some(from) = remote(lang) else {
        // Reading it takes longer than a frame, so it is done before the first word.
        if voices.here(lang) == Here::Unknown {
            voices.here[lang as usize].store(Here::Yes as u8, Relaxed);
            IoTaskPool::get().spawn(async move { _ = voice::pack(lang) }).detach();
        }
        return;
    };
    match voices.here(lang) {
        Here::Unknown => voices.read(lang, from.sha256),
        Here::No if voices.job.is_none() && voices.unwanted != Some(lang) && begun(&place(lang, from.sha256)) => {
            let given_up = voices.trouble.is_some_and(|(l, _)| l == lang);
            if !given_up || (back && voices.trouble == Some((lang, Trouble::Network))) {
                voices.start(lang, from);
            }
        }
        _ => {}
    }
}

fn act(taps: Query<(&Tap, &Act)>, book: Res<Book>, mut voices: ResMut<Voices>, mut effects: MessageWriter<Effect>) {
    let Some((_, act)) = taps.iter().find(|(t, _)| t.hit) else { return };
    effects.write(Effect::Tap);
    match (act, remote(book.to())) {
        (Act::Get, Some(from)) => {
            // Another language may be on its way. Its part stays for later.
            voices.start(book.to(), from);
        }
        (Act::CallOff, _) => {
            if let Some((_, job)) = voices.job.take() {
                job.call_off();
                voices.unwanted = Some(book.to());
            }
        }
        _ => {}
    }
}

fn follow(mut voices: ResMut<Voices>) {
    let Some((lang, state)) = voices.job.as_ref().map(|(l, job)| (*l, job.state())) else { return };
    match state {
        State::Done => {
            voices.job = None;
            voices.new = Some(lang);
            if let Some(from) = remote(lang) {
                voices.read(lang, from.sha256);
            }
        }
        State::Failed(trouble) => {
            voices.job = None;
            voices.trouble = Some((lang, trouble));
        }
        _ => {}
    }
}

/// The new words that come next, and whether one of them cannot be heard.
pub fn missed(book: &Book) -> bool {
    let (blank, journey) = (Default::default(), book.save.journey());
    let journey = journey.unwrap_or(&blank);
    let all = stops(a1(), book.direction());
    let next = all.iter().flat_map(|s| &s.words).filter(|w| !journey.knows(&w.id)).take(10);
    book.save.settings.voices && next.into_iter().any(|w| !heard(book.to(), &w.id))
}

/// Says that more voices can be had, when that is so. The rest happens by itself.
pub fn row(p: &mut ChildSpawnerCommands) {
    p.spawn((
        Row::default(),
        Node {
            width: percent(100),
            flex_direction: FlexDirection::Column,
            row_gap: px(8),
            display: Display::None,
            ..default()
        },
        Pickable::IGNORE,
    ));
}

/// Megabytes, as people count them.
fn mb(bytes: u64) -> String {
    ((bytes + 500_000) / 1_000_000).to_string()
}

fn fill(
    mut commands: Commands,
    fonts: Res<Fonts>,
    book: Res<Book>,
    voices: Res<Voices>,
    mut rows: Query<(Entity, &mut Row, &mut Node)>,
) {
    let lang = book.to();
    for (e, mut row, mut node) in &mut rows {
        let view = voices.view(lang);
        if row.0 == view {
            continue;
        }
        row.0 = view;
        node.display = if view == View::Nothing { Display::None } else { Display::Flex };
        node.margin = UiRect::vertical(px(8));
        let all = mb(remote(lang).map_or(0, |r| r.bytes));
        let say = |key: &str| tr(&book, key).replace("{n}", &all);
        commands.entity(e).despawn_related::<Children>().with_children(|p| {
            p.spawn(label(say(if EARLY == 0 { "set.voices" } else { "more" }), &fonts.bold, 18.0, INK));
            let text = |p: &mut ChildSpawnerCommands, key: &str| {
                p.spawn(label(say(key), &fonts.text, 15.0, QUIET));
            };
            match view {
                View::Nothing => {}
                View::Offer => {
                    text(p, if EARLY == 0 { "more.none" } else { "more.text" });
                    button(p, &fonts, &say("more.get"), Act::Get);
                }
                View::Loading | View::Waiting | View::Checking => {
                    bar(p);
                    match view {
                        View::Waiting => text(p, "more.wait"),
                        View::Checking => text(p, "more.check"),
                        _ => _ = p.spawn((Count, label("", &fonts.text, 15.0, QUIET))),
                    }
                    if view != View::Checking {
                        button(p, &fonts, &say("more.cancel"), Act::CallOff);
                    }
                }
                View::Done => text(p, "more.done"),
                View::Failed(trouble) => {
                    text(
                        p,
                        match trouble {
                            Trouble::Network => "more.network",
                            Trouble::Gone => "more.gone",
                            Trouble::Damaged => "more.damaged",
                            Trouble::Space => "more.space",
                            Trouble::Disk => "more.disk",
                        },
                    );
                    button(p, &fonts, &say("say.again"), Act::Get);
                }
            }
        });
    }
}

fn button(p: &mut ChildSpawnerCommands, fonts: &Fonts, text: &str, act: Act) {
    let main = matches!(act, Act::Get);
    p.spawn((
        act,
        Tap::default(),
        UiTransform::default(),
        BackgroundColor(if main { SUN } else { PAPER }),
        BorderColor::all(QUIET),
        Node {
            min_height: px(48),
            border: UiRect::all(px(if main { 0 } else { 2 })),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(24)),
            ..default()
        },
    ))
    .with_child(label(text, &fonts.bold, 18.0, INK));
}

fn bar(p: &mut ChildSpawnerCommands) {
    let round = BorderRadius::all(px(6));
    p.spawn((
        BackgroundColor(QUIET.with_alpha(0.22)),
        Node { width: percent(100), height: px(12), border_radius: round, ..default() },
        Pickable::IGNORE,
    ))
    .with_child((
        Bar,
        BackgroundColor(SEA),
        Node { width: percent(0), height: percent(100), border_radius: round, ..default() },
    ));
}

fn count(
    book: Res<Book>,
    voices: Res<Voices>,
    mut bars: Query<&mut Node, With<Bar>>,
    mut counts: Query<&mut Text, With<Count>>,
) {
    let Some((_, job)) = &voices.job else { return };
    let (done, all) = job.progress();
    // A step for each half percent, so the page is not laid out anew in every frame.
    let width = percent((done * 200 / all.max(1)) as f32 / 2.0);
    for mut b in &mut bars {
        if b.width != width {
            b.width = width;
        }
    }
    for mut t in &mut counts {
        let now = tr(&book, "more.progress").replace("{n}", &mb(done)).replace("{all}", &mb(all));
        if t.0 != now {
            t.0 = now;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::Args;

    #[test]
    fn a_newer_pack_has_a_place_of_its_own() {
        let (a, b) = (place(Lang::Es, &"a".repeat(64)), place(Lang::Es, &"b".repeat(64)));
        assert!(a != b && a.ends_with("voices/es-aaaaaaaaaaaaaaaa.bin"));
        assert_eq!((mb(13_253_569), mb(499_999)), ("13".into(), "0".into()));
    }

    #[test]
    fn every_end_has_words() {
        for from in Lang::ALL {
            let book = Book::open(&Args { auto: true, from: Some(from), ..default() });
            for key in [
                "more",
                "more.text",
                "more.none",
                "more.without",
                "set.voices",
                "more.get",
                "more.progress",
                "more.cancel",
                "more.wait",
                "more.check",
                "more.done",
                "more.network",
                "more.gone",
                "more.damaged",
                "more.space",
                "more.disk",
                "say.again",
            ] {
                assert!(!tr(&book, key).is_empty(), "{key}");
            }
        }
    }

    #[test]
    fn nothing_is_offered_without_a_need() {
        let mut book = Book::open(&Args { auto: true, ..default() });
        let missing = remote(book.to()).is_some();
        // A program with all voices has nothing to offer, and neither has one whose player wants none.
        assert!(missing || !missed(&book) || a1().words().any(|w| !heard(book.to(), &w.id)));
        book.save.settings.voices = false;
        assert!(!missed(&book));
        let voices = Voices::default();
        assert_eq!(voices.view(book.to()), View::Nothing, "it has not looked yet");
        voices.here[book.to() as usize].store(Here::No as u8, Relaxed);
        assert_eq!(voices.view(book.to()), if missing { View::Offer } else { View::Nothing });
    }
}
