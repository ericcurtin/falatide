# Falatide

A language-learning game set in a seaside town. A big tide took every word in town. You wash up on
the beach, and each word you learn brings a piece of the town back.

English, European Portuguese, Brazilian Portuguese and Spanish, each from any of the others. No
account, no adverts, no tracking, no server.

Everything works without internet. Phones carry all recorded voices of European Portuguese and those of the
first three units of the other languages. The rest of a language is one file of about 13 MB, which the game
downloads from this project's releases when you press the button for it, and at no other time. It asks the
internet for nothing else and sends nothing about you.

**[See the harbour in motion](https://github.com/ericcurtin/falatide/releases/tag/progress)**

> **In development.** The town is being built as a real-time 3D miniature. The first place, the harbour,
> can be played: catch the bottle with the word you hear, while the colour comes back. Rounds go on through
> the 700 words of the A1 course, explain new words first and bring back words that begin to fade.
>
> Ready: the text of the A1 course, 24 units in all four languages, checked twice; grammar tips for every
> pair of languages; spaced repetition; a plan page that says honestly how long a level takes; settings.
> In work: voices for the whole course, more places and mini-games. No native speaker has reviewed the
> course yet, and the speed on a real phone has not been measured.

## Try it

| System | Package | Good to know |
| --- | --- | --- |
| Android 9 or later, arm64, with Vulkan | [falatide-android-preview-3d.apk](https://github.com/ericcurtin/falatide/releases/download/preview-3d/falatide-android-preview-3d.apk) | Open it on the phone and allow the installation. It does not come from a shop, so Android warns about it. Not yet tested on a real phone. |

[How to install each package](docs/install.md), and what it means that they are not signed.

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
