# Contributing to Falatide

Thank you for wanting to help. You do not have to be a programmer.

## What is needed most

Native speakers of European Portuguese, Brazilian Portuguese, Spanish and English. No native speaker has reviewed the
course yet, so your ear for your own language is worth more than any code.

## Review one unit

The course has 24 units. Each is one text file, from [u01.toml](content/a1/units/u01.toml) to
[u24.toml](content/a1/units/u24.toml), and you can read them all in the browser. This is a line from the first one:

```toml
{ id = "u01-l15", who = "marta", uses = ["to-be", "my", "boat"], point = "be-name", en = "It is my boat.|It's my boat.", pt = "É o meu barco.", br = "É o meu barco.|É meu barco.", es = "Es mi barco." }
```

- `en` is English, `pt` European Portuguese, `br` Brazilian Portuguese and `es` Spanish.
- `|` separates the answers. The first one is the model text, which the game shows and speaks. The others are also
  accepted as right. Here a Brazilian may leave out the `o`.
- `id` is the name of the line, and `who` says it. You can ignore the rest.
- Some lines have a `hint`. It says who is meant, for example `friend`, `polite` or `group`.

The English uses British spelling, and the Spanish is from Spain. Please look for anything that is:

- wrong
- correct, but not what people say
- too formal or too informal for the situation
- from the wrong variety of Portuguese
- missing: a correct answer that is not in the list

Then [open an issue](https://github.com/ericcurtin/falatide/issues) with:

- the unit, and the `id` if you have it
- the sentence
- what you would say
- which variety you speak natively, such as Brazilian Portuguese

You need not finish a unit. One sentence is already useful.

## Listen to the voices

The recorded voices are generated, and no person has listened to all of them. If a word is pronounced wrongly, please
open an issue with the unit, the sentence, the language and what sounds wrong.

## Try the game on your device

[INSTALL.md](INSTALL.md) explains how to install it. If something goes wrong, open an issue with:

- your device, such as the model of the phone
- its system and the version of that, such as Android 14
- the version of Falatide, which is at the bottom of the game's settings
- what you did, what happened and what you expected

## Work on the code

You need Rust 1.97 or later. The [README](README.md#build-it) names the packages to install first on Ubuntu or Debian.

```sh
cargo test --workspace
cargo xtask assets fetch   # models, music and font
cargo xtask voices fetch   # recorded voices
cargo run
```

These checks also run on every pull request:

```sh
cargo xtask check-binaries
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
```

[docs/content.md](docs/content.md) says how to write course texts, and [docs/rules.md](docs/rules.md) how the exercises work.

## Pull requests

- Keep it small: one change, in one commit.
- The tests are green.
- Put no binaries, pictures or sound into the repository. `cargo xtask check-binaries` checks this. Such files go into
  releases.

The game is built largely with AI tools. Contributions made with such tools are welcome too, if you have checked them
yourself.

## Licence

Contributions are under [Apache-2.0](LICENSE), like the rest of the project.
