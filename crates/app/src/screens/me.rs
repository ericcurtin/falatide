// SPDX-License-Identifier: Apache-2.0
use crate::{
    art::icons::{Glyph, Icon},
    state::{now, App},
    text::{fill, tr},
};
use dioxus::prelude::*;
use falatide_core::{
    plan,
    progress::{level, Level, Look, Settings},
    Lang,
};

type Switch = (&'static str, fn(&mut Settings) -> &mut bool);

const SWITCHES: [Switch; 4] = [
    ("set.effects", |s| &mut s.effects),
    ("set.voices", |s| &mut s.voices),
    ("set.slow", |s| &mut s.slow),
    ("set.calm", |s| &mut s.calm),
];

#[component]
pub fn Me() -> Element {
    let mut app = use_context::<App>();
    let save = app.save.read().clone();
    let (number, into, span) = level(save.xp);
    let days = save.streak.standing(now().day);
    let settings = save.settings.clone();
    rsx! {
        div { class: "column",
            h1 { {tr("tab.me")} }
            section { class: "panel",
                h2 { {fill(tr("level"), "n", number)} }
                div { class: "bar", "aria-hidden": "true", div { style: "transform:scaleX({into as f64 / span as f64})" } }
                p { class: "quiet", "{into} / {span} XP" }
                p { class: "news", Glyph { icon: Icon::Flame }
                    span { b { if days == 1 { {tr("streak.one")} } else { {fill(tr("streak.day"), "n", days)} } } {tr("streak")} }
                }
                p { b { {fill(tr("calm"), "n", save.streak.calm)} } }
                p { class: "quiet", {tr("calm.text")} }
            }
            Plan {}
            section { class: "panel",
                h2 { {tr("settings")} }
                fieldset { legend { {tr("set.look")} }
                    div { class: "three",
                        for (look, key) in [(Look::System, "set.system"), (Look::Light, "set.light"), (Look::Dark, "set.dark")] {
                            button { key: "{key}", class: "button", "aria-pressed": settings.look == look,
                                onclick: move |_| { app.theme.set(None); app.change(|s| s.settings.look = look); }, {tr(key)}
                            }
                        }
                    }
                }
                for (key, field) in SWITCHES {
                    button {
                        key: "{key}", class: "switch", role: "switch", "aria-checked": *field(&mut settings.clone()),
                        onclick: move |_| app.change(|s| { let on = field(&mut s.settings); *on = !*on; }),
                        span { {tr(key)} } i { "aria-hidden": "true" }
                    }
                }
                for (speak, key, chosen) in [(true, "speak", settings.from), (false, "learn", settings.to)] {
                    fieldset { key: "{key}", legend { {tr(key)} }
                        div { class: "langs",
                            for lang in Lang::ALL {
                                button {
                                    key: "{lang.key()}", class: "button", lang: lang.tag(), "aria-pressed": lang == chosen,
                                    onclick: move |_| {
                                        app.change(|save| {
                                            let s = &mut save.settings;
                                            let (one, other) = if speak { (&mut s.from, &mut s.to) } else { (&mut s.to, &mut s.from) };
                                            if *other == lang { *other = *one; }
                                            *one = lang;
                                        });
                                        let last = app.open_stops() - 1;
                                        app.stop.set(last);
                                    },
                                    {lang.name()}
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The way to a level: what it usually takes, and what the player's own pace makes of it.
#[component]
fn Plan() -> Element {
    let mut app = use_context::<App>();
    let save = app.save.read();
    let direction = save.direction();
    let (target, minutes) = (save.settings.target, save.settings.minutes);
    let done = plan::hours_done(&save);
    let pace = plan::pace(&save, now());
    let when = plan::months(target, direction, done, pace.unwrap_or(f64::from(minutes)));
    rsx! {
        section { class: "panel",
            h2 { {tr("plan")} }
            if let Some(hours) = plan::hours(target, direction) {
                fieldset { legend { {tr("plan.goal")} }
                    div { class: "four",
                        for level in [Level::A1, Level::A2, Level::B1, Level::B2] {
                            button { key: "{level:?}", class: "button", "aria-pressed": level == target,
                                onclick: move |_| app.change(|s| s.settings.target = level), "{level:?}"
                            }
                        }
                    }
                }
                fieldset { legend { {tr("plan.minutes")} }
                    div { class: "four",
                        for n in [10, 20, 45, 90] {
                            button { key: "{n}", class: "button", "aria-pressed": n == minutes,
                                onclick: move |_| app.change(|s| s.settings.minutes = n), "{n}"
                            }
                        }
                    }
                }
                p { {fill(&fill(tr("plan.need"), "level", format!("{target:?}")), "n", hours)} }
                if let Some(pace) = pace { p { {fill(tr("plan.real"), "n", pace.round())} } }
                p { b { {match when {
                    Some(months) => fill(tr("plan.when"), "n", months.max(1)),
                    None => tr("plan.long").to_string(),
                }} } }
                p { class: "quiet", {tr("plan.truth")} }
            } else {
                p { {tr("plan.contrast")} }
            }
        }
    }
}
