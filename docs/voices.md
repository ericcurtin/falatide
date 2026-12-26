# Voices

Every word, line, order, notice and talk step is spoken, at normal speed and again slowly. The clips are
made before a release and never by the program. They are not in git: `content/voices.toml` names one
pack for each language, and a build without packs simply has no voices.

| Command | Does |
| --- | --- |
| `cargo xtask voices list` | Prints what has to be spoken: id, language, text and speaker, tab-separated |
| `cargo xtask voices pack DIR` | Packs `DIR/LANG/ID.opus` and `ID.slow.opus` into `generated/voices-a1-LANG.bin` |
| `cargo xtask voices fetch` | Downloads the packs named in `content/voices.toml` and checks their SHA-256 |

Packs in `generated/` are built into the program. `voices pack` names clips that are not recorded in
`generated/voices-a1-LANG.missing.txt`.

## Who speaks

`content/cast.toml` says which voice each person has in each language, with its source and licence. A voice has the
sex of the person and belongs to nobody else in that language. Lia says the single words. `you` is the player, who can
be anybody, and also reads notices that nobody signs. While a person has no fitting voice in a language, the clips stay
out of the pack and the game shows the text.

`voices pack` counts who speaks what in the finished packs into `content/voices-made.toml`, with the median pitch and the
checksum of the pack. A test compares that with the cast and with `content/voices.toml`, so publish the three together.

## Clips

- Ogg Opus, mono, encoded from 24 kHz with 60 ms frames for speech at 13 to 14 kbit/s.
- About -18 LUFS, peaks below -1.5 dBFS, silence trimmed.
- Normal speed is about five syllables a second, which is unhurried. The slow reading is made
  slow while it is spoken, not by stretching the finished sound.
- European Portuguese is spoken by a European voice, never a Brazilian one.

The pack format is described at the top of `crates/core/src/voice.rs`. The voices are credited in `NOTICE`.
