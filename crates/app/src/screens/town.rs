// SPDX-License-Identifier: Apache-2.0
use crate::{
    art::{
        icons::{Glyph, Icon},
        people::Nipper,
        places::Place,
    },
    state::App,
    text::{fill, tr},
};
use dioxus::prelude::*;
use falatide_core::path::{Game, CHECKPOINT, STAGES};

pub fn game_name(game: Game) -> &'static str {
    tr(match game {
        Game::Catch => "game.catch",
        Game::Lookout => "game.lookout",
        Game::Causeway => "game.causeway",
        Game::Counter => "game.counter",
        Game::Odd => "game.odd",
        Game::Talk => "game.talk",
        Game::Echo => "game.echo",
        Game::Letter => "game.letter",
        Game::Checkpoint => "game.checkpoint",
        Game::HighTide => "game.tide",
        Game::Exam => "game.exam",
    })
}

/// The town as it stands, from the beach up to the lighthouse, and the place chosen on it.
#[component]
pub fn Town() -> Element {
    let mut app = use_context::<App>();
    let stops = app.stops.read();
    let save = app.save.read();
    let from = save.settings.from;
    let blank = Default::default();
    let journey = save.journey().unwrap_or(&blank);
    let open = app.open_stops();
    let chosen = app.stop.read().to_owned().min(stops.len() - 1);
    use_effect(|| {
        document::eval("document.querySelector('.plot[aria-current]')?.scrollIntoView({ block: 'center' });");
    });
    rsx! {
        div { class: "town",
            ol { class: "map",
                for (i, stop) in stops.iter().enumerate() {
                    li { key: "{stop.id}", class: "side-{i % 4}",
                        button {
                            class: if i >= open { "plot shut" } else { "plot" },
                            "aria-current": (i == chosen).then_some("true"),
                            onclick: move |_| app.stop.set(i),
                            Place {
                                id: stop.units[0].place.clone(),
                                life: if stop.is_passed(journey) { 1.0 } else {
                                    (0..CHECKPOINT).filter(|s| journey.finished(stop.id, *s)).count() as f64 / STAGES as f64
                                }
                            }
                            span { class: "plot-name",
                                if i >= open { Glyph { icon: Icon::Lock } }
                                if stop.is_passed(journey) { Glyph { icon: Icon::Star } }
                                {stop.units[0].title.get(from).to_string()}
                            }
                        }
                    }
                }
            }
            Plot { key: "{chosen}", at: chosen }
        }
    }
}

/// The stages of one place and the way into the next round.
#[component]
fn Plot(at: usize) -> Element {
    let mut app = use_context::<App>();
    let stops = app.stops.read();
    let stop = &stops[at];
    let save = app.save.read();
    let from = save.settings.from;
    let blank = Default::default();
    let journey = save.journey().unwrap_or(&blank);
    let is_open = at < app.open_stops();
    let next = stop.next_stage(journey);
    let games = stop.games();
    let play = next.unwrap_or(0);
    let story = if stop.is_passed(journey) { &stop.units[0].story } else { &stop.units[0].goal };
    rsx! {
        section { class: "plot-card", "aria-label": stop.units[0].title.get(from).to_string(),
            div { class: "plot-text",
                h2 { {stop.units[0].title.get(from).to_string()} }
                p { {story.get(from).to_string()} }
            }
            if is_open {
                ol { class: "stages",
                    for (i, game) in games.into_iter().enumerate() {
                        li { key: "{i}",
                            button {
                                class: match (journey.finished(stop.id, i), next == Some(i)) {
                                    (true, _) => "stage finished",
                                    (_, true) => "stage now",
                                    _ => "stage",
                                },
                                disabled: !stop.is_open(journey, i),
                                title: game_name(game), "aria-label": game_name(game),
                                onclick: move |_| app.play_stage(at, i),
                                Glyph { icon: if journey.finished(stop.id, i) { Icon::Check } else if i == CHECKPOINT { Icon::Flag } else { Icon::Wave } }
                            }
                        }
                    }
                }
                button { class: "button main wide play", "data-enter": "true", onclick: move |_| app.play_stage(at, play),
                    b { {tr("play")} }
                    span { {game_name(games[play])} " · " {fill(tr("minutes"), "n", 3)} }
                }
                if next.is_some_and(|n| n == 0) && at > 0 {
                    button { class: "text-button", onclick: move |_| app.play_stage(at, CHECKPOINT), {tr("place.skip")} }
                }
            } else {
                p { class: "quiet locked", Nipper {} {tr("place.locked")} }
            }
        }
    }
}
