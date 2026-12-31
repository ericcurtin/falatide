# Falatide

**[Install it](INSTALL.md)** on Android, Windows, macOS or Linux · **[See it in motion](https://github.com/ericcurtin/falatide/releases/tag/progress)**

A language-learning game set in a seaside town. A big tide took every word in town. You wash up on
the beach, and each word you learn brings a piece of the town back.

English, European Portuguese, Brazilian Portuguese and Spanish, each from any of the others. No
account, no adverts, no tracking, no server.

**Levels.** Only the first level of the CEFR, A1, exists so far: simple everyday talk with people who speak slowly. A2 to
C2 are planned, one after the other, and are not there yet. No native speaker has reviewed the course. The game trains
listening, reading and writing short sentences; you judge your speaking yourself, and nothing in it replaces talking
with people.

Everything works without internet. The packages for computers have all recorded voices that are ready so far. Phones
carry those of the first half of the course in European Portuguese and of the first six units of the other languages. The
game fetches the others of the language you learn from this project's releases: over Wi-Fi by itself, and where the
connection may cost money only if you say yes. It tells you before the first time, and in the settings you can turn it
off, see what is stored and remove it. It asks the internet for nothing else and sends nothing about you.

> **In development.** The town is a real-time 3D miniature with eight places, from the harbour to the island. Every place
> has 24 pieces, and each stage wins one of them back with its colours: the water, the crab, the bakery, the tram. Every
> right answer paints a part of it, and what is won stays, whatever happens later. Rounds go on through the 700 words of
> the A1 course, explain new words first and bring back words that begin to fade.
>
> Ready: the text of the A1 course, 24 units in all four languages, checked twice; grammar tips for every
> pair of languages; spaced repetition; a plan page that says honestly how long a level takes; settings.
>
> Every unit has a test, for people who know it already or want to be sure, and at the end of the course there is an
> exam in five parts. Who passes it wins the badge of the level: a painted tile in the wall of the town. What the badge
> rests on, and what it does not say, is in [docs/exam.md](docs/exam.md). It is not an official certificate.
>
> In European Portuguese and in English everybody speaks: each person has a voice of their own, a woman's for women and a
> man's for men, and every recording is measured for that before a release. 14 of 4,034 recordings are missing in
> European Portuguese and one in English. In Brazilian Portuguese and Spanish everybody speaks too: at the usual speed 4
> of 2,017 recordings are missing in Brazilian Portuguese and none in Spanish, and slow ones exist for only some lines.
> Lia is modelled on native speakers
> there. What has no recording is shown as text. The voices are
> generated; most of the Portuguese ones are modelled on speakers of other languages. No person has listened to all
> recordings, and no native speaker has reviewed the course yet.
>
> Measured in the harbour on a real phone, a Redmi 13, with version 0.1.67: 56 pictures a second on average over one
> round, and 531 MB of memory. 3 of 5,217 pictures took longer than a thirtieth of a second, all of them in the first six
> seconds. The goal is none. The other places have not been measured on a phone yet. After each release GitHub starts the
> game in Apple's iPhone simulator too; nobody has tried a real iPhone.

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
| `crates/fetch` | The downloads, the only part that uses the network |
| `crates/game` | The 3D game, with [Bevy](https://bevy.org) |
| `crates/xtask` | Packages, icon, voice and model bundles, repository checks |

No native speaker has reviewed the course yet. If something reads wrong, please
[open an issue](https://github.com/ericcurtin/falatide/issues) with the sentence and what you would say.
[CONTRIBUTING.md](CONTRIBUTING.md) shows how to review a unit without programming.

## Licence

[Apache-2.0](LICENSE)
