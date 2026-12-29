// SPDX-License-Identifier: Apache-2.0
//! The voices that the program lacks. They come by themselves, block by block and the next units first, and stay beside the
//! saves. Where the connection costs money the player is asked once. When a new version of the game has other clips, the old
//! ones go on playing what has not changed until the new ones are here.

use crate::{
    book::{self, Book},
    frame::{GoOn, tr},
    line::{self, Line},
    ui::{Fonts, INK, PAPER, QUIET, SEA, SUN, Tap, label},
    voice::Effect,
};
use bevy::{prelude::*, tasks::IoTaskPool, window::AppLifecycle};
use falatide_core::{
    Lang,
    content::a1,
    packs::{self, Found, place},
    path::{all_stops, reached},
    progress::Settings,
    voice::{self, Remote, inside, remote},
};
use falatide_fetch::{Block, Download, Rules, State, Trouble, Wanted};
use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicU8, AtomicUsize, Ordering::Relaxed},
    },
};

/// Nothing comes by itself so soon after the start. The town is still being built then.
const FIRST: f32 = 60.0;
/// How often the connection is looked at while something is missing, and how long a failed download rests.
const LOOKS: f32 = 5.0;
const RESTS: f32 = 600.0;
/// The player is asked when this many units are left before the first that is missing.
const AHEAD: usize = 3;

/// What is known about the folder of voices.
#[derive(Default)]
struct Known {
    /// What each language lacks, once somebody has looked.
    lacks: [Option<Found>; 4],
    /// Bytes that each has there.
    stored: [u64; 4],
}

#[derive(Resource, Default)]
pub struct Voices {
    /// What a test wants to see.
    #[cfg(test)]
    shown: Option<(View, usize)>,
    known: Arc<Mutex<Known>>,
    /// How many are looking at the folder now, one after the other.
    looking: Arc<AtomicUsize>,
    line: Arc<AtomicU8>,
    job: Option<Job>,
    /// What ended the last one, and when.
    trouble: Option<(Lang, Trouble, f32)>,
    /// The player pressed the button for it, whatever the connection costs.
    wish: Option<Lang>,
    /// Called off by the player, whose wish counts until the button is pressed or the game starts again.
    unwanted: Option<Lang>,
    /// Whether what is missing comes soon in the course.
    near: bool,
}

struct Job {
    lang: Lang,
    load: Download,
    /// Blocks that are in use already.
    used: usize,
}

/// What to do about voices that are missing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Plan {
    Wait,
    /// Say once that they come by themselves, and that this can be turned off.
    Tell,
    Ask,
    Fetch,
}

fn plan(settings: &Settings, line: Line, near: bool) -> Plan {
    if !settings.voices || !settings.fetch {
        return Plan::Wait;
    }
    match line {
        Line::None => Plan::Wait,
        Line::Free if settings.told => Plan::Fetch,
        Line::Free => Plan::Tell,
        Line::Costs if settings.mobile => Plan::Fetch,
        Line::Costs if near && !settings.asked => Plan::Ask,
        Line::Costs => Plan::Wait,
    }
}

impl Voices {
    fn known(&self) -> std::sync::MutexGuard<'_, Known> {
        self.known.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Something about what a language lacks, once that is known.
    fn about<T>(&self, lang: Lang, tell: impl Fn(&Found) -> T) -> Option<T> {
        self.known().lacks[lang as usize].as_ref().map(tell)
    }

    /// Opens the voices beside the game, because it takes longer than a frame. The `first` time those of older versions
    /// are taken over too.
    fn read(&self, lang: Lang, from: Remote, first: bool) {
        // What is found last has to be what counts.
        static ONE: Mutex<()> = Mutex::new(());
        let (known, looking) = (self.known.clone(), self.looking.clone());
        looking.fetch_add(1, Relaxed);
        IoTaskPool::get()
            .spawn(async move {
                let one = ONE.lock();
                if first {
                    packs::rescue(&folder(), lang, &from);
                }
                let found = packs::settle(&folder(), lang, &from);
                let stored = Lang::ALL.map(|l| packs::stored(&folder(), l));
                let mut known = known.lock().unwrap_or_else(PoisonError::into_inner);
                known.lacks[lang as usize] = Some(found);
                known.stored = stored;
                drop(known);
                drop(one);
                looking.fetch_sub(1, Relaxed);
            })
            .detach();
    }

    fn plan(&self, book: &Book) -> Plan {
        let lang = book.to();
        let lacks = self.about(lang, |f| !f.missing.is_empty()).unwrap_or(false);
        if self.unwanted == Some(lang) || remote(lang).is_none() || !lacks {
            return Plan::Wait;
        }
        plan(&book.save.settings, Line::from(self.line.load(Relaxed)), self.near)
    }

    /// Whether the player should be asked now, between two rounds.
    pub fn asks(&self, book: &Book) -> bool {
        self.job.is_none() && self.wish.is_none() && self.plan(book) == Plan::Ask
    }

    /// What the player should be told once, in one line.
    pub fn tells(&self, book: &Book) -> Option<String> {
        if !book.save.started || self.plan(book) != Plan::Tell {
            return None;
        }
        // Who has those of an older version had all of them already.
        let older = self.about(book.to(), |f| f.older).unwrap_or(false);
        let text = tr(book, if older { "newer.tells" } else { "more.tells" });
        Some(text.replace("{n}", &mb(self.bytes(book.to()))))
    }

    /// Bytes that are still to be fetched.
    fn bytes(&self, lang: Lang) -> u64 {
        self.about(lang, Found::bytes).unwrap_or(0)
    }

    /// How many units can be heard whole.
    fn units(&self, lang: Lang) -> usize {
        #[cfg(test)]
        if let Some((_, units)) = self.shown {
            return units;
        }
        let all = a1().units.len();
        self.about(lang, |f| all - f.missing.len()).or(inside(lang)).unwrap_or(all)
    }

    fn view(&self, lang: Lang) -> View {
        #[cfg(test)]
        if let Some((view, _)) = self.shown {
            return view;
        }
        let Some((lacks, older)) = remote(lang).and_then(|_| self.about(lang, |f| (f.missing.len(), f.older))) else {
            return View::Nothing;
        };
        if lacks == 0 {
            return View::Done;
        }
        match (&self.job, self.trouble) {
            (Some(job), _) if job.lang == lang => match job.load.state() {
                State::Waiting => View::Waiting,
                _ => View::Loading,
            },
            (_, Some((l, trouble, _))) if l == lang => View::Failed(trouble),
            _ if older => View::Newer,
            _ => View::Offer,
        }
    }
}

/// That was said, and need not be said again.
pub fn told(book: &mut Book) {
    book.save.settings.told = true;
    book.keep();
}

fn folder() -> PathBuf {
    book::folder().join("voices")
}

/// What there is to say about the voices of a language.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum View {
    #[default]
    Nothing,
    Offer,
    /// There are newer ones than those that are here.
    Newer,
    Loading,
    Waiting,
    Done,
    Failed(Trouble),
}

/// A place for the question or for how far it is.
#[derive(Component)]
struct Row {
    view: Option<View>,
    on: On,
}

#[derive(Component)]
struct Bar;

#[derive(Component)]
struct Count;

/// The languages whose voices take room on the device, as they are shown.
#[derive(Component, Default)]
struct Stored(Option<[u64; 4]>);

#[derive(Component, Clone, Copy)]
enum Act {
    Get,
    CallOff,
    /// Not where the connection costs money.
    Later,
    Remove(Lang),
}

/// The rows are filled. A page that is taken away has to go after that, or what was just put into it stays behind.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rows;

pub struct DownloadPlugin;

impl Plugin for DownloadPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Voices>()
            .add_systems(Startup, tidy)
            .add_systems(Update, (look, act, fetch, fill, store, count).chain().in_set(Rows));
    }
}

/// Deletes what this version of the game does not use.
fn tidy() {
    IoTaskPool::get().spawn(async move { packs::clear(&folder(), remote) }).detach();
}

/// Uses what is there, and looks at the connection while something is missing.
fn look(book: Res<Book>, time: Res<Time<Real>>, mut voices: ResMut<Voices>, mut next: Local<f32>) {
    let lang = book.to();
    let Some(first) = voices.about(lang, |f| f.missing.first().map(|b| b.unit)) else {
        match remote(lang) {
            Some(from) if voices.looking.load(Relaxed) == 0 => voices.read(lang, from, true),
            Some(_) => {}
            // Reading it takes longer than a frame, so it is done before the first word.
            None => {
                voices.known().lacks[lang as usize] = Some(Found::default());
                IoTaskPool::get().spawn(async move { _ = voice::pack(lang) }).detach();
            }
        }
        return;
    };
    let Some(first) = first else { return };
    // It goes through the course, so not in every picture.
    let now = time.elapsed_secs();
    if now >= *next {
        *next = now + LOOKS;
        voices.near = first <= unit(&book) + AHEAD;
        let line = voices.line.clone();
        IoTaskPool::get().spawn(async move { line.store(line::look() as u8, Relaxed) }).detach();
    }
}

fn act(
    taps: Query<(&Tap, &Act)>,
    mut book: ResMut<Book>,
    mut voices: ResMut<Voices>,
    mut effects: MessageWriter<Effect>,
) {
    let Some((_, act)) = taps.iter().find(|(t, _)| t.hit) else { return };
    effects.write(Effect::Tap);
    let lang = book.to();
    match *act {
        Act::Get => {
            (voices.wish, voices.unwanted, voices.trouble) = (Some(lang), None, None);
            // The answer to the question counts for all that comes later.
            if voices.plan(&book) == Plan::Ask {
                (book.save.settings.asked, book.save.settings.mobile) = (true, true);
                book.keep();
            }
        }
        Act::CallOff => (voices.job, voices.wish, voices.unwanted) = (None, None, Some(lang)),
        Act::Later if voices.plan(&book) == Plan::Ask => {
            book.save.settings.asked = true;
            book.keep();
        }
        Act::Later => {}
        Act::Remove(gone) => {
            if gone == lang {
                (voices.job, voices.wish, voices.unwanted) = (None, None, Some(lang));
                // Otherwise they would be back with the next start.
                book.save.settings.fetch = false;
                book.keep();
            }
            packs::forget(&folder(), gone);
            voices.known().stored[gone as usize] = 0;
            match remote(gone) {
                Some(from) if gone == lang => voices.read(gone, from, false),
                _ => voices.known().lacks[gone as usize] = None,
            }
        }
    }
}

/// Begins a download when its time has come, uses what arrives, and stops where it would cost money unasked.
fn fetch(book: Res<Book>, time: Res<Time<Real>>, mut voices: ResMut<Voices>, mut news: MessageReader<AppLifecycle>) {
    let (lang, now) = (book.to(), time.elapsed_secs());
    let back = news.read().any(|n| *n == AppLifecycle::Running);
    let Some(from) = remote(lang) else { return };
    let may = voices.wish == Some(lang) || now >= FIRST && voices.plan(&book) == Plan::Fetch;
    if let Some(job) = &mut voices.job {
        let (state, arrived) = (job.load.state(), job.load.arrived());
        let comes = arrived > std::mem::replace(&mut job.used, arrived);
        let (whose, stays) = (job.lang, job.lang == lang && may);
        if comes && let Some(from) = remote(whose) {
            voices.read(whose, from, false);
        }
        match state {
            State::Failed(trouble) => {
                warn!("the voices of {} did not come: {trouble:?}", whose.key());
                voices.trouble = Some((whose, trouble, now));
            }
            // Everything lies there, and yet something is missing.
            State::Done if arrived == 0 => voices.trouble = Some((whose, Trouble::Disk, now)),
            State::Done => voices.wish = voices.wish.filter(|l| *l != whose),
            _ if stays => return,
            // The part that was cut off is small.
            _ => {}
        }
        voices.job = None;
        return;
    }
    if !may || voices.looking.load(Relaxed) > 0 {
        return;
    }
    if let Some((_, trouble, when)) = voices.trouble.filter(|t| t.0 == lang) {
        let again = match trouble {
            Trouble::Network | Trouble::Space => back || now - when > RESTS,
            Trouble::Gone => now - when > RESTS,
            // With the next start, or when the player wants it.
            Trouble::Damaged | Trouble::Disk => false,
        };
        if !again {
            return;
        }
    }
    let Some(found) = voices.about(lang, Found::clone).filter(|f| !f.missing.is_empty()) else { return };
    voices.trouble = None;
    info!("{} blocks of {} are fetched, {} bytes", found.missing.len(), lang.key(), found.bytes());
    let load = Download::start(wanted(lang, from, found, unit(&book)), Rules::default());
    voices.job = Some(Job { lang, load, used: 0 });
}

/// What is missing, from the unit where the player is to the end, and then what lies before.
fn wanted(lang: Lang, from: Remote, mut found: Found, unit: usize) -> Wanted {
    found.missing.sort_by_key(|b| (b.unit < unit, b.unit));
    let block = |b: voice::Block| Block {
        at: b.at,
        packed: b.packed,
        bytes: b.bytes,
        sha256: b.sha256.into(),
        to: place(&folder(), lang, b.sha256),
    };
    Wanted { url: from.url.into(), bytes: from.bytes, blocks: found.missing.into_iter().map(block).collect() }
}

/// The last unit that the player has come to.
fn unit(book: &Book) -> usize {
    let blank = Default::default();
    reached(a1(), all_stops(book.direction()), book.save.journey().unwrap_or(&blank))
}

/// Where the row stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum On {
    /// The page of what is stored.
    Settings,
    /// The question, on the title page.
    Title,
    /// The question after a round, where an answer goes on to the way.
    Festival,
}

/// Asks, or says how far it is. The rest happens by itself.
pub fn row(p: &mut ChildSpawnerCommands, on: On, width: Val) {
    p.spawn((
        Row { view: None, on },
        Node { width, flex_direction: FlexDirection::Column, row_gap: px(8), ..default() },
        Pickable::IGNORE,
    ));
}

/// The languages whose voices were fetched, each with its size and a button that removes them.
pub fn list(p: &mut ChildSpawnerCommands, width: Val) {
    p.spawn((Stored::default(), Node { width, flex_direction: FlexDirection::Column, ..default() }, Pickable::IGNORE));
}

/// Whether there is anything to say about voices on the device. Computers have them all in the program.
pub fn has_store() -> bool {
    cfg!(test) || Lang::ALL.into_iter().any(|l| remote(l).is_some())
}

/// Megabytes, as people count them.
fn mb(bytes: u64) -> String {
    ((bytes + 500_000) / 1_000_000).max(u64::from(bytes > 0)).to_string()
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
        if row.view == Some(view) {
            continue;
        }
        row.view = Some(view);
        let on = row.on;
        // The end of a round always needs a way on.
        let empty = view == View::Nothing && on != On::Festival;
        node.display = if empty { Display::None } else { Display::Flex };
        node.margin = UiRect::vertical(px(if on == On::Settings { 4 } else { 8 }));
        let (left, units) = (mb(voices.bytes(lang)), voices.units(lang));
        let all = a1().units.len();
        let say = |key: &str| {
            let text = tr(&book, key).replace("{n}", &left);
            text.replace("{units}", &units.to_string()).replace("{all}", &all.to_string())
        };
        commands.entity(e).despawn_related::<Children>().with_children(|p| {
            if view != View::Nothing {
                let head = if on == On::Settings {
                    lang.name().into()
                } else {
                    say(if view == View::Newer { "newer" } else { "more" })
                };
                p.spawn(label(head, &fonts.bold, 18.0, INK));
            }
            let text = |p: &mut ChildSpawnerCommands, key: &str| {
                p.spawn(label(say(key), &fonts.text, 15.0, QUIET));
            };
            // Both answers go on after a round.
            let answer = |p: &mut ChildSpawnerCommands, key: &str, act: Act, main: bool| {
                let mut b = button(p, &fonts, &say(key), act, main);
                if on == On::Festival {
                    b.insert(GoOn);
                }
            };
            match (view, on) {
                (View::Offer | View::Newer, On::Settings) => {
                    text(p, if view == View::Newer { "newer.text" } else { "store.units" });
                    answer(p, "more.get", Act::Get, true);
                }
                (View::Offer | View::Newer, _) => {
                    text(p, if view == View::Newer { "newer.ask" } else { "more.text" });
                    // The answer is remembered, and nobody should find that out later.
                    text(p, "ask.note");
                    answer(p, "more.get", Act::Get, true);
                    answer(p, "more.wifi", Act::Later, false);
                }
                (View::Loading | View::Waiting, On::Settings) => {
                    bar(p);
                    match view {
                        View::Waiting => text(p, "more.wait"),
                        _ => _ = p.spawn((Count, label("", &fonts.text, 15.0, QUIET))),
                    }
                    answer(p, "more.cancel", Act::CallOff, false);
                }
                (View::Failed(trouble), On::Settings) => {
                    text(p, reason(trouble));
                    answer(p, "say.again", Act::Get, true);
                }
                (View::Done, On::Settings) => text(p, "more.done"),
                // The question was answered elsewhere, or needs no answer any more.
                (_, On::Festival) => answer(p, "go-on", Act::Later, true),
                _ => {}
            }
        });
    }
}

fn reason(trouble: Trouble) -> &'static str {
    match trouble {
        Trouble::Network => "more.network",
        Trouble::Gone => "more.gone",
        Trouble::Damaged => "more.damaged",
        Trouble::Space => "more.space",
        Trouble::Disk => "more.disk",
    }
}

fn store(
    mut commands: Commands,
    fonts: Res<Fonts>,
    book: Res<Book>,
    voices: Res<Voices>,
    mut lists: Query<(Entity, &mut Stored)>,
) {
    for (e, mut list) in &mut lists {
        #[cfg(not(test))]
        let now = voices.known().stored;
        // As much as there can be.
        #[cfg(test)]
        let now = if voices.shown.is_some() { [15_100_000; 4] } else { voices.known().stored };
        if list.0.replace(now) == Some(now) {
            continue;
        }
        commands.entity(e).despawn_related::<Children>().with_children(|p| {
            for (lang, bytes) in Lang::ALL.into_iter().zip(now).filter(|l| l.1 > 0) {
                let row = Node {
                    min_height: px(48),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: px(8),
                    ..default()
                };
                p.spawn((row, Pickable::IGNORE)).with_children(|p| {
                    let size = format!("{}, {} MB", lang.name(), mb(bytes));
                    p.spawn(label(size, &fonts.text, 15.0, INK));
                    button(p, &fonts, tr(&book, "store.remove"), Act::Remove(lang), false);
                });
            }
        });
    }
}

fn button<'a>(p: &'a mut ChildSpawnerCommands, fonts: &Fonts, text: &str, act: Act, main: bool) -> EntityCommands<'a> {
    let mut b = p.spawn((
        act,
        Tap::default(),
        UiTransform::default(),
        BackgroundColor(if main { SUN } else { PAPER }),
        BorderColor::all(QUIET),
        Node {
            min_height: px(48),
            padding: UiRect::horizontal(px(16)),
            border: UiRect::all(px(if main { 0 } else { 2 })),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(24)),
            ..default()
        },
    ));
    b.with_child(label(text, &fonts.bold, 18.0, INK));
    b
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
    let Some(job) = &voices.job else { return };
    let (done, all) = job.load.progress();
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

/// What puts something into a row, for tests that look how large it gets.
#[cfg(test)]
pub fn fills(app: &mut App) {
    app.init_resource::<Voices>().add_systems(Update, (fill, store));
}

/// Shows the next thing that a row can say, and tells which, or nothing after the last one.
#[cfg(test)]
pub fn show(app: &mut App, n: usize) -> Option<String> {
    use Trouble::*;
    let failed = [Network, Gone, Damaged, Space, Disk].map(View::Failed);
    let all = [View::Nothing, View::Offer, View::Newer, View::Loading, View::Waiting, View::Done];
    let view = *all.iter().chain(&failed).nth(n)?;
    app.insert_resource(Voices { shown: Some((view, 12)), ..default() });
    Some(format!("{view:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::Args;
    use falatide_core::path::stops;

    #[test]
    fn everything_has_words() {
        assert_eq!((mb(13_253_569), mb(499_999), mb(0)), ("13".into(), "1".into(), "0".into()));
        let troubles = [Trouble::Network, Trouble::Gone, Trouble::Damaged, Trouble::Space, Trouble::Disk].map(reason);
        for from in Lang::ALL {
            let book = Book::open(&Args { auto: true, from: Some(from), ..default() });
            for key in [
                "more",
                "more.text",
                "more.tells",
                "newer.tells",
                "more.wifi",
                "newer",
                "newer.text",
                "newer.ask",
                "ask.note",
                "go-on",
                "store.units",
            ]
            .into_iter()
            .chain(["more.get", "more.progress", "more.cancel", "more.wait", "more.done", "say.again"])
            .chain(["store", "store.remove", "set.fetch", "set.mobile"])
            .chain(troubles)
            {
                assert!(!tr(&book, key).is_empty(), "{key}");
            }
            assert!(
                ["more.tells", "newer.tells", "more.get", "more.space"].iter().all(|k| tr(&book, k).contains("{n}"))
            );
            assert!(["more.text", "store.units"].iter().all(|k| tr(&book, k).contains("{units}")));
        }
    }

    #[test]
    fn nothing_costs_money_unasked() {
        let new = Settings::default();
        let with = |change: fn(&mut Settings)| {
            let mut s = Settings::default();
            change(&mut s);
            s
        };
        // Over Wi-Fi it is said once, and then it comes.
        assert_eq!(plan(&new, Line::Free, false), Plan::Tell);
        assert_eq!(plan(&with(|s| s.told = true), Line::Free, false), Plan::Fetch);
        // Where it costs, there is one question, and not before it matters.
        assert_eq!(plan(&with(|s| s.told = true), Line::Costs, false), Plan::Wait);
        assert_eq!(plan(&new, Line::Costs, true), Plan::Ask);
        for near in [false, true] {
            assert_eq!(plan(&with(|s| s.asked = true), Line::Costs, near), Plan::Wait);
            assert_eq!(plan(&with(|s| (s.asked, s.mobile) = (true, true)), Line::Costs, near), Plan::Fetch);
            for line in [Line::None, Line::Free, Line::Costs] {
                // Who wants no voices, or not by themselves, gets and hears nothing of them.
                assert_eq!(plan(&with(|s| (s.told, s.mobile, s.voices) = (true, true, false)), line, near), Plan::Wait);
                assert_eq!(plan(&with(|s| (s.told, s.mobile, s.fetch) = (true, true, false)), line, near), Plan::Wait);
                assert_ne!(plan(&new, line, near), Plan::Fetch, "nothing unsaid");
            }
            assert_eq!(plan(&with(|s| (s.told, s.mobile) = (true, true)), Line::None, near), Plan::Wait);
        }
    }

    /// A player who has passed all stops before the one with this unit.
    fn player(from: Lang, to: Lang, at: usize) -> Book {
        let mut book = Book::open(&Args { auto: true, from: Some(from), to: Some(to), ..default() });
        let all = stops(a1(), book.direction());
        let number = |id: &str| a1().units.iter().position(|u| u.id == id).unwrap() + 1;
        for stop in all.iter().filter(|s| number(&s.units.last().unwrap().id) < at) {
            book.save.journey_mut().passed.insert(stop.id.into(), 100);
        }
        book
    }

    fn block(unit: usize) -> voice::Block {
        voice::Block { unit, sha256: "0123456789abcdef", at: unit as u64 * 10, packed: 10, bytes: 20 }
    }

    #[test]
    fn the_next_units_come_first() {
        let from = Remote { url: "https://example.org", bytes: 240, blocks: &[] };
        let found = Found { missing: (7..=24).map(block).collect(), older: false };
        for (at, want) in [(1, 7), (6, 7), (7, 7), (12, 12), (24, 24)] {
            let book = player(Lang::En, Lang::Es, at);
            let wanted = wanted(Lang::Es, from, found.clone(), unit(&book));
            assert_eq!((wanted.blocks.len(), wanted.blocks[0].at), (18, want * 10), "in unit {at}");
            let turn = wanted.blocks.windows(2).filter(|w| w[1].at < w[0].at).count();
            assert!(turn <= 1, "the rest in the order of the course");
        }
    }

    #[test]
    fn nothing_is_said_before_it_is_known() {
        let mut book = player(Lang::En, Lang::Es, 12);
        book.save.started = true;
        let mut voices = Voices { near: true, ..default() };
        let on = |voices: &Voices, line: Line| {
            voices.line.store(line as u8, Relaxed);
            (voices.asks(&book), voices.tells(&book).is_some())
        };
        assert_eq!(on(&voices, Line::Costs), (false, false), "nobody has looked");
        assert_eq!(voices.view(Lang::Es), View::Nothing);
        voices.known().lacks[Lang::Es as usize] = Some(Found { missing: vec![block(13)], older: false });
        // Computers have them all.
        let missing = remote(Lang::Es).is_some();
        assert_eq!(on(&voices, Line::Costs), (missing, false));
        assert_eq!(on(&voices, Line::Free), (false, missing));
        assert_eq!(on(&voices, Line::None), (false, false));
        assert_eq!(voices.view(Lang::Es), if missing { View::Offer } else { View::Nothing });
        voices.unwanted = Some(Lang::Es);
        assert_eq!((on(&voices, Line::Costs), on(&voices, Line::Free)), ((false, false), (false, false)));
        voices.unwanted = None;
        voices.known().lacks[Lang::Es as usize] = Some(Found::default());
        assert_eq!((on(&voices, Line::Costs), on(&voices, Line::Free)), ((false, false), (false, false)));
    }
}
