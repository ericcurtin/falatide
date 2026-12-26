# Falatide

A language-learning game set in a seaside town. A big tide took every word in town. You wash up on
the beach, and each word you learn brings a piece of the town back.

English, European Portuguese, Brazilian Portuguese and Spanish, each from any of the others. No
account, no adverts, no tracking, no server.

> **In development.** The game is being rebuilt as a real-time 3D world: the town as a handmade
> miniature that you walk through, use and bring back to life. There is nothing to install yet.
>
> Ready and staying: the text of the A1 course, 24 units and about 700 words in all four languages;
> grammar tips for European and Brazilian Portuguese; spaced repetition; round building, points, streaks,
> quests and saves. The flat version in `crates/app` can be played with `cargo run` and will be
> replaced by the 3D game.
>
> Still missing: the 3D world, voices, the other grammar tips, a full check of the texts, and packages.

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
| `crates/app` | The flat version, in [Dioxus](https://dioxuslabs.com), until the 3D game replaces it |
| `crates/xtask` | Packaging, icon drawing, voice packs and repository checks |

No native speaker has reviewed the course yet. If something reads wrong, please
[open an issue](https://github.com/ericcurtin/falatide/issues) with the sentence and what you would say.

## Licence

[Apache-2.0](LICENSE)
