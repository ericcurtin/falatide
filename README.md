# Falatide

A language-learning game set in a seaside town. A big tide took every word in town. You wash up on
the beach, and each word you learn brings a piece of the town back.

English, European Portuguese, Brazilian Portuguese and Spanish, each from any of the others. No
account, no adverts, no tracking, no server.

> **In development.** There is nothing to install yet, but you can build it and play the first rounds.
>
> Works so far: the text of the A1 course, 24 units and about 700 words in all four languages; eight
> mini-games; spaced repetition; points, streaks, quests and saves that survive a crash.
>
> Still missing: voices, most of the art, grammar tips, a full check of the texts, and packages for
> Android, iPhone, macOS, Windows and Linux.

## Build it

You need Rust 1.88 or later. On Ubuntu or Debian, first install
`libwebkit2gtk-4.1-dev libgtk-3-dev libxdo-dev libssl-dev`.

```sh
cargo run
cargo test --workspace
```

| Folder | What it holds |
| --- | --- |
| `content` | The course and the interface texts, as text files. [How to write them](docs/content.md) |
| `crates/core` | Course, memory model, rounds, progress and saves |
| `crates/app` | The interface, in [Dioxus](https://dioxuslabs.com) |

No native speaker has reviewed the course yet. If something reads wrong, please
[open an issue](https://github.com/ericcurtin/falatide/issues) with the sentence and what you would say.

## Licence

[Apache-2.0](LICENSE)
