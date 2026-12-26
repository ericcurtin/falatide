# Falatide

A language-learning game set in a seaside town. A big tide took every word in town. You wash up on
the beach, and each word you learn brings a piece of the town back.

English, European Portuguese, Brazilian Portuguese and Spanish, each from any of the others. No
account, no adverts, no tracking, no server.

> **In development.** The town is being built as a real-time 3D miniature that you walk through, use
> and bring back to life. The first place, the harbour, is on its way. There is nothing to install yet.
>
> Ready: the text of the A1 course, 24 units and about 700 words in all four languages, checked twice;
> grammar tips for every pair of languages; spaced repetition; round building, points, streaks, quests and
> saves. In work: the harbour, the first person and the first mini-game in 3D, voices, packages.

## Build it

You need Rust 1.97 or later. On Ubuntu or Debian, first install
`libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev`.

```sh
cargo test --workspace
cargo run
```

The models are made by the scripts in `tools/models` and are not part of the repository; until the
first bundle is published the window stays empty.

| Folder | What it holds |
| --- | --- |
| `content` | The course and the interface texts, as text files. [How to write them](docs/content.md), [what they cover](docs/can-do.md) |
| `crates/core` | Course, memory model, rounds, progress, saves and voice packs |
| `crates/game` | The 3D game, with [Bevy](https://bevy.org) |
| `crates/xtask` | Packages, icon, voice and model bundles, repository checks |

No native speaker has reviewed the course yet. If something reads wrong, please
[open an issue](https://github.com/ericcurtin/falatide/issues) with the sentence and what you would say.

## Licence

[Apache-2.0](LICENSE)
