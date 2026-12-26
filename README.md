# Falatide

**[Install it](INSTALL.md)** on Android, Windows, macOS or Linux · **[See it in motion](https://github.com/ericcurtin/falatide/releases/tag/progress)**

A language-learning game set in a seaside town. A big tide took every word in town. You wash up on
the beach, and each word you learn brings a piece of the town back.

English, European Portuguese, Brazilian Portuguese and Spanish, each from any of the others. No
account, no adverts, no tracking, no server.

Everything works without internet. Phones carry all recorded voices of European Portuguese and those of the
first three units of the other languages. The rest of a language is one file, which the game downloads from
this project's releases when you press the button for it, and at no other time. It asks the internet for
nothing else and sends nothing about you.

> **In development.** The town is being built as a real-time 3D miniature. The first place, the harbour,
> can be played: catch the bottle with the word you hear, while the colour comes back. Rounds go on through
> the 700 words of the A1 course, explain new words first and bring back words that begin to fade.
>
> Ready: the text of the A1 course, 24 units in all four languages, checked twice; grammar tips for every
> pair of languages; spaced repetition; a plan page that says honestly how long a level takes; settings.
> In work: more places and mini-games, and the voices. Every person gets a voice of their own, a woman's for women
> and a man's for men. In European Portuguese Lia, who says all the words, has hers. Whoever has none yet is shown as
> text, and in the other languages that is still most of the course. No native speaker has reviewed the course yet.
>
> Measured on a real phone, a Redmi 13: 55 to 58 pictures a second on average, also over fifteen minutes. About
> two in a thousand still take longer than a thirtieth of a second. The goal is none.

## Build it

You need Rust 1.97 or later. On Ubuntu or Debian, first install
`libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev`.

```sh
cargo test --workspace
cargo xtask assets fetch   # models, music and font, by checksum
cargo xtask voices fetch   # recorded voices
cargo run
```

Models and music are made by the scripts in [`tools/models`](tools/models/README.md) and
[`tools/sound`](tools/sound/README.md), not by hand, and are published as a bundle.

| Folder | What it holds |
| --- | --- |
| `content` | The course and the interface texts, as text files. [How to write them](docs/content.md), [what they cover](docs/can-do.md) |
| `crates/core` | Course, memory model, rounds and [their rules](docs/rules.md), progress, saves and voice packs |
| `crates/fetch` | The download of voices, the only part that uses the network |
| `crates/game` | The 3D game, with [Bevy](https://bevy.org) |
| `crates/xtask` | Packages, icon, voice and model bundles, repository checks |

No native speaker has reviewed the course yet. If something reads wrong, please
[open an issue](https://github.com/ericcurtin/falatide/issues) with the sentence and what you would say.

## Licence

[Apache-2.0](LICENSE)
