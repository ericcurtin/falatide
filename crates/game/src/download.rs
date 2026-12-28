// SPDX-License-Identifier: Apache-2.0
//! The rest of a language's voices, for programs that carry only the first ones. The player asks for
//! it once, and it stays beside the saves. When a new version of the game has a newer pack, the old one goes on playing
//! what has not changed until the new one is asked for and complete.

use crate::{
    book::{self, Book},
    frame::{GoOn, Scene, tr},
    ui::{Fonts, INK, PAPER, QUIET, SEA, SUN, Tap, label},
    voice::Effect,
};
use bevy::{prelude::*, tasks::IoTaskPool, window::AppLifecycle};
use falatide_core::{
    Lang,
    content::a1,
    packs::{self, Found, place, short},
    path::{all_stops, reached},
    voice::{self, Remote, inside, remote},
};
use falatide_fetch::{Download, Rules, State, Trouble, Wanted, begun};
use std::{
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
    /// Not this one, but one of an older version, which plays what has not changed.
    Older,
}

#[derive(Resource, Default)]
pub struct Voices {
    /// What a test wants to see.
    #[cfg(test)]
    shown: Option<(View, usize)>,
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
        let all = [Here::Unknown, Here::Reading, Here::No, Here::Yes, Here::Older];
        all[usize::from(self.here[lang as usize].load(Relaxed)) % all.len()]
    }

    /// Opens a pack beside the game, because it takes longer than a frame.
    fn read(&self, lang: Lang, from: &'static str) {
        let here = self.here.clone();
        here[lang as usize].store(Here::Reading as u8, Relaxed);
        IoTaskPool::get()
            .spawn(async move {
                let found = match packs::settle(&folder(), lang, from) {
                    Found::Nothing => Here::No,
                    Found::New => Here::Yes,
                    Found::Older => Here::Older,
                };
                here[lang as usize].store(found as u8, Relaxed);
            })
            .detach();
    }

    fn start(&mut self, lang: Lang, from: Remote) {
        let wanted = Wanted {
            url: from.url.into(),
            sha256: from.sha256.into(),
            bytes: from.bytes,
            to: place(&folder(), lang, from.sha256),
        };
        (self.trouble, self.unwanted) = (None, None);
        self.job = Some((lang, Download::start(wanted, Rules::default())));
    }

    /// Whether the player should be asked now, between two rounds.
    pub fn asks(&self, book: &Book) -> bool {
        self.may_ask(book) && self.is_due(book)
    }

    /// Whether it is time to ask. That goes through the course, and only changes with the save and with
    /// [`Voices::has_older`].
    pub fn is_due(&self, book: &Book) -> bool {
        if self.has_older(book) {
            return is_news(book, remote(book.to()));
        }
        due(book, inside(book.to()))
    }

    /// Whether the voices of an older version are played.
    pub fn has_older(&self, book: &Book) -> bool {
        self.here(book.to()) == Here::Older
    }

    /// Remembers that the player goes on without the rest for now.
    fn put_off(&self, book: &mut Book) {
        self.note(book);
        book.keep();
    }

    /// The answer counts for the newer pack where an older one is here, and otherwise for as long as [`due`] says.
    fn note(&self, book: &mut Book) {
        let to = book.to();
        match remote(to).filter(|_| self.has_older(book)) {
            Some(from) => _ = book.save.newer.insert(to, short(from.sha256).into()),
            None => _ = book.save.later.insert(to, unit(book)),
        }
    }

    /// Whether there is something to ask for. Cheap, unlike [`Voices::is_due`].
    pub fn may_ask(&self, book: &Book) -> bool {
        !matches!(self.view(book.to()), View::Nothing | View::Done)
    }

    /// How many units have voices in the program.
    fn units(&self, lang: Lang) -> usize {
        #[cfg(test)]
        if let Some((_, units)) = self.shown {
            return units;
        }
        inside(lang).unwrap_or(0)
    }

    fn view(&self, lang: Lang) -> View {
        #[cfg(test)]
        if let Some((view, _)) = self.shown {
            return view;
        }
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
            (Here::Older, ..) => View::Newer,
            _ => View::Offer,
        }
    }
}

fn folder() -> PathBuf {
    book::folder().join("voices")
}

/// What the row shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum View {
    #[default]
    Nothing,
    Offer,
    /// There is a newer pack than the one that is here.
    Newer,
    Loading,
    Waiting,
    Checking,
    Done,
    Failed(Trouble),
}

/// A place for the offer, the progress or the end, whatever there is to say.
#[derive(Component)]
struct Row {
    view: View,
    on: On,
}

#[derive(Component)]
struct Bar;

#[derive(Component)]
struct Count;

#[derive(Component, Clone, Copy)]
enum Act {
    Get,
    CallOff,
    /// Go on without the rest, or while it arrives.
    Later,
}

/// The rows are filled. A page that is taken away has to go after that, or what was just put into it stays behind.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rows;

pub struct DownloadPlugin;

impl Plugin for DownloadPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Voices>()
            .add_systems(Startup, tidy)
            .add_systems(Update, (look, act, follow, fill, count).chain().in_set(Rows))
            .add_systems(OnExit(Scene::Festival), leave);
    }
}

/// Deletes what this version of the game does not use.
fn tidy() {
    let new = |l: Lang| Some((l, place(&folder(), l, remote(l)?.sha256)));
    IoTaskPool::get().spawn(async move { packs::clear(&folder(), &Lang::ALL.map(new)) }).detach();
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
        Here::No | Here::Older
            if voices.job.is_none() && voices.unwanted != Some(lang) && begun(&place(&folder(), lang, from.sha256)) =>
        {
            let given_up = voices.trouble.is_some_and(|(l, _)| l == lang);
            if !given_up || (back && voices.trouble == Some((lang, Trouble::Network))) {
                voices.start(lang, from);
            }
        }
        _ => {}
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
        (Act::Later, _) => voices.put_off(&mut book),
        _ => {}
    }
}

/// Who goes on after a round without an answer gave one, too.
fn leave(mut book: ResMut<Book>, voices: Res<Voices>, rows: Query<&Row>) {
    if voices.asks(&book) && rows.iter().any(|r| r.on == On::Festival) {
        voices.put_off(&mut book);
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

/// The last unit that the player has come to.
fn unit(book: &Book) -> usize {
    let blank = Default::default();
    reached(a1(), all_stops(book.direction()), book.save.journey().unwrap_or(&blank))
}

/// Whether nobody has answered yet that this newer pack can wait. There is no hurry, so once is enough.
fn is_news(book: &Book, from: Option<Remote>) -> bool {
    let answered = book.save.newer.get(&book.to()).map(String::as_str);
    book.save.settings.voices && from.is_some_and(|f| answered != Some(short(f.sha256)))
}

/// Whether it is time to ask for the rest, when the first units are `inside` the program: once when the last of them
/// begins, and once more in the first unit without voices when the answer was "later". The settings offer it always.
fn due(book: &Book, inside: Option<usize>) -> bool {
    let (Some(units), now) = (inside, unit(book)) else { return false };
    let later = book.save.later.get(&book.to());
    book.save.settings.voices && now >= units && later.is_none_or(|l| *l <= units && now > units)
}

/// Where the row stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum On {
    Settings,
    /// A question of its own, with an answer that goes on.
    Title,
    /// The end of a round, where the answer leads to the way.
    Festival,
}

/// What is said beside the offer, when so many units are here already.
fn offer(units: usize) -> &'static str {
    match units {
        0 => "more.none",
        1 => "more.text.one",
        _ => "more.text",
    }
}

/// Says that more voices can be had, when that is so. The rest happens by itself.
pub fn row(p: &mut ChildSpawnerCommands, on: On, width: Val) {
    p.spawn((
        Row { view: View::Nothing, on },
        Node { width, flex_direction: FlexDirection::Column, row_gap: px(8), display: Display::None, ..default() },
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
        if row.view == view {
            continue;
        }
        row.view = view;
        let on = row.on;
        // The end of a round always needs a way on.
        let empty = view == View::Nothing && on != On::Festival;
        node.display = if empty { Display::None } else { Display::Flex };
        node.margin = UiRect::vertical(px(8));
        let all = mb(remote(lang).map_or(0, |r| r.bytes));
        let units = voices.units(lang);
        let say = |key: &str| tr(&book, key).replace("{n}", &all).replace("{units}", &units.to_string());
        commands.entity(e).despawn_related::<Children>().with_children(|p| {
            if view != View::Nothing {
                let head = if units == 0 { say("set.voices") } else { say("more") };
                let head = if view == View::Newer { say("newer") } else { head };
                p.spawn(label(head, &fonts.bold, 18.0, INK));
            }
            let text = |p: &mut ChildSpawnerCommands, key: &str| {
                p.spawn(label(say(key), &fonts.text, 15.0, QUIET));
            };
            // The answer that goes on.
            let on_with = |p: &mut ChildSpawnerCommands, key: &str, main: bool| match on {
                On::Settings => {}
                On::Title => _ = button(p, &fonts, &say(key), Act::Later, main),
                On::Festival => _ = button(p, &fonts, &say(key), Act::Later, main).insert(GoOn),
            };
            match view {
                View::Nothing => on_with(p, "go-on", true),
                View::Offer => {
                    text(p, offer(units));
                    button(p, &fonts, &say("more.get"), Act::Get, true);
                    on_with(p, if units == 0 { "more.without" } else { "more.later" }, false);
                }
                View::Newer => {
                    text(p, "newer.text");
                    button(p, &fonts, &say("more.get"), Act::Get, true);
                    on_with(p, "more.later", false);
                }
                View::Loading | View::Waiting | View::Checking => {
                    bar(p);
                    match view {
                        View::Waiting => text(p, "more.wait"),
                        View::Checking => text(p, "more.check"),
                        _ => _ = p.spawn((Count, label("", &fonts.text, 15.0, QUIET))),
                    }
                    if on == On::Settings && view != View::Checking {
                        button(p, &fonts, &say("more.cancel"), Act::CallOff, false);
                    }
                    on_with(p, "go-on", true);
                }
                View::Done => {
                    text(p, "more.done");
                    on_with(p, "go-on", true);
                }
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
                    button(p, &fonts, &say("say.again"), Act::Get, true);
                    on_with(p, "more.later", false);
                }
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

/// What puts something into a row, for tests that look how large it gets.
#[cfg(test)]
pub fn fills(app: &mut App) {
    app.init_resource::<Voices>().add_systems(Update, fill);
}

/// Shows the next thing that a row can say, and tells which, or nothing after the last one.
#[cfg(test)]
pub fn show(app: &mut App, n: usize) -> Option<String> {
    use Trouble::*;
    let failed = [Network, Gone, Damaged, Space, Disk].map(|t| (View::Failed(t), 9));
    let all = [View::Nothing, View::Newer, View::Loading, View::Waiting, View::Checking, View::Done].map(|v| (v, 9));
    let offers = [(View::Offer, 0), (View::Offer, 1), (View::Offer, 9)];
    let shown = *all.iter().chain(&offers).chain(&failed).nth(n)?;
    app.insert_resource(Voices { shown: Some(shown), ..default() });
    Some(format!("{shown:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::Args;
    use falatide_core::Direction;
    use falatide_core::path::stops;

    #[test]
    fn a_newer_pack_has_a_place_of_its_own() {
        let (a, b) = (place(&folder(), Lang::Es, &"a".repeat(64)), place(&folder(), Lang::Es, &"b".repeat(64)));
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
                "more.text.one",
                "more.none",
                "newer",
                "newer.text",
                "more.later",
                "more.without",
                "go-on",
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
            assert!(!tr(&book, offer(1)).contains('{') && tr(&book, offer(2)).contains("{units}"));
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

    #[test]
    fn the_question_comes_at_the_edge_and_twice_at_most() {
        for (from, to) in Lang::ALL.into_iter().flat_map(|f| Lang::ALL.map(|t| (f, t))).filter(|(f, t)| f != t) {
            for units in [0, 3, 12] {
                let mut asked = Vec::new();
                let mut later: std::collections::BTreeMap<Lang, usize> = Default::default();
                for at in 1..=a1().units.len() {
                    let mut book = player(from, to, at);
                    let now = unit(&book);
                    book.save.later = later.clone();
                    assert!(!due(&book, None), "all voices are here");
                    if due(&book, Some(units)) {
                        asked.push(now);
                        book.save.later.insert(to, now);
                        later = book.save.later.clone();
                        assert!(!due(&book, Some(units)), "asked twice in a row");
                    }
                    book.save.settings.voices = false;
                    book.save.later.clear();
                    assert!(!due(&book, Some(units)), "asked somebody who wants no voices");
                }
                // The way between the two kinds of Portuguese goes three units at a time.
                let step = if Direction::new(from, to).unwrap().is_contrast() { 3 } else { 1 };
                let first = units.max(1).next_multiple_of(step);
                let want = if units == 0 { vec![first] } else { vec![first, first + step] };
                let want = if first > units && units > 0 { vec![first] } else { want };
                assert_eq!(asked, want, "{from:?} to {to:?} with {units} units");
            }
        }
    }

    #[test]
    fn who_had_all_voices_in_an_older_version_is_asked_at_once() {
        let mut book = player(Lang::En, Lang::Pt, 20);
        assert!(due(&book, Some(12)));
        book.save.later.insert(Lang::Pt, 20);
        assert!(!due(&book, Some(12)), "after that only the settings offer it");
        // Another language has an answer of its own.
        book.save.later = [(Lang::Es, 20)].into();
        assert!(due(&book, Some(12)));
    }

    #[test]
    fn a_newer_pack_is_offered_once_whatever_was_answered_before() {
        let pack = |c: char| {
            let sha256: &'static str = c.to_string().repeat(64).leak();
            Some(Remote { url: "https://example.org", sha256, bytes: 1 })
        };
        let mut book = player(Lang::En, Lang::Es, 20);
        book.save.later.insert(Lang::Es, 20);
        assert!(!due(&book, Some(3)) && is_news(&book, pack('a')));
        book.save.newer.insert(Lang::Es, short(pack('a').unwrap().sha256).into());
        assert!(!is_news(&book, pack('a')), "asked twice");
        assert!(is_news(&book, pack('b')), "the next one is another");
        assert!(!is_news(&book, None));
        book.save.settings.voices = false;
        assert!(!is_news(&book, pack('b')), "asked somebody who wants no voices");
        // Also who has only begun, but asked for all the voices in the settings.
        let book = player(Lang::En, Lang::Es, 1);
        assert!(!due(&book, Some(3)) && is_news(&book, pack('a')));

        let mut book = player(Lang::En, Lang::Es, 20);
        let voices = Voices::default();
        voices.here[Lang::Es as usize].store(Here::Older as u8, Relaxed);
        assert!(voices.has_older(&book));
        voices.note(&mut book);
        match remote(Lang::Es) {
            // On a phone the answer counts for this pack only.
            Some(from) => assert!(book.save.later.is_empty() && !is_news(&book, Some(from))),
            None => assert_eq!(voices.view(Lang::Es), View::Nothing),
        }
    }

    #[test]
    fn nothing_is_asked_while_or_after_it_arrives() {
        let book = player(Lang::En, Lang::Pt, 12);
        let voices = Voices::default();
        assert!(!voices.asks(&book), "it has not looked yet");
        voices.here[Lang::Pt as usize].store(Here::Yes as u8, Relaxed);
        assert!(!voices.asks(&book), "everything is here");
    }

    #[test]
    fn nothing_is_offered_without_a_need() {
        let book = Book::open(&Args { auto: true, ..default() });
        let missing = remote(book.to()).is_some();
        let voices = Voices::default();
        assert_eq!(voices.view(book.to()), View::Nothing, "it has not looked yet");
        voices.here[book.to() as usize].store(Here::No as u8, Relaxed);
        assert_eq!(voices.view(book.to()), if missing { View::Offer } else { View::Nothing });
    }
}
