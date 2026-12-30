# Voices

Every word, line, order, notice and talk step is spoken at normal speed, and in Portuguese of Portugal and English again
slowly. The clips are made before a release and never by the program. They are not in git: `content/voices.toml` names the
packs of each language, and a build without packs simply has no voices.

| Command | Does |
| --- | --- |
| `cargo xtask voices list` | Prints what has to be spoken: id, language, text and speaker, tab-separated |
| `cargo xtask voices pack DIR` | Packs `DIR/LANG/ID.opus` and `ID.slow.opus` into `generated/voices-a1-LANG.bin` |
| `cargo xtask voices publish NUMBER` | Makes the files of the release `assets-NUMBER` from `generated/` in `dist/assets-NUMBER/`, and names them in `content/voices.toml` |
| `cargo xtask voices check DIR` | Measures finished packs `DIR/voices-a1-LANG.bin` and names clips that do not fit their speaker |
| `cargo xtask voices fetch` | Downloads the packs named in `content/voices.toml` and checks their SHA-256 |

Packs in `generated/` are built into the program. `voices pack` names clips that are not recorded in
`generated/voices-a1-LANG.missing.txt`.

## Who speaks

`content/cast.toml` says which voice each person has in each language, with its source and licence. A voice has the
sex of the person and belongs to nobody else in that language. Lia says the single words. `you` is the player, who can
be anybody, and also reads notices that nobody signs. While a person has no fitting voice in a language, the clips stay
out of the pack and the game shows the text.

The right name in a list is not enough, because a single clip can come out far too high. So `voices pack` decodes and
measures every clip and refuses a pack in which one lies more than 1.35 times above or below the median of its speaker,
a man's above 170 Hz, a woman's below 150 Hz, or in which one cannot be measured. Such a clip is recorded again or left
out; no voice is ever lifted or lowered afterwards.

A pitch that fits can still sound like the other sex. So a model that tells men from women listens to every clip, and must
be 95 percent sure that a man speaks as a man and a woman as a woman; only `you` may sound like anybody. The model is too
big to run here. The voice build leaves `DIR/heard.tsv` beside the recordings: the SHA-256 of each file, a tab, and how
likely a man speaks in it, from 0 to 1. `voices pack` refuses a pack with a recording that is not in the list or is less sure.

What was measured goes into `content/voices-made.toml`: the lowest, the highest and the least sure clip of everybody, and
the checksum of the pack. A test compares that with the cast, the limits and `content/voices.toml`, so publish the three
together.

## Clips

- Ogg Opus, mono, encoded from 24 kHz with 60 ms frames for speech at 13 to 14 kbit/s.
- About -18 LUFS, peaks below -1.5 dBFS, silence trimmed.
- Normal speed is about five syllables a second, which is unhurried. The slow reading is made
  slow while it is spoken, not by stretching the finished sound.
- European Portuguese is spoken by a European voice, never a Brazilian one.

## Downloads

Phones carry the first units, and the rest is fetched while the player is in the game. For that, the clips of each unit
are one block, packed with `zstd --ultra -22` and a window of at most 4 MB, and named by the SHA-256 of what is in it. The
blocks of a language lie one behind the other in one file. A new clip changes the block of its unit and no other, so an
update fetches that one only. Opus hardly shrinks, and xz makes it no smaller than zstd. All blocks of A1 together:

| | bytes |
| --- | --- |
| Not packed | 49,730,625 |
| `zstd --ultra -22`, a frame for each block | 48,606,407 |
| `xz -9e` without a checksum, a stream for each block | 49,096,112 |

The game fetches the block of the next unit first, over Wi-Fi by itself and where the connection costs money only if the
player says yes. A block is checked, put into its place and never fetched again, so a break costs at most a part of one.
Blocks are files in the folder `voices` beside the saves, each with a list of what it says. After an update the old ones
go on playing whatever still has the same text, until the new ones are here. The pack that versions until 0.1.82 fetched
as a whole is cut into blocks on the device, and only what changed since is fetched.

`voices publish` needs the program `zstd`. A language whose voices are still the same stays in the release where it is
and is not made again. Upload the files before a program that names them: the release
job stops when one is not there.

The pack format is described at the top of `crates/core/src/voice.rs`. The voices are credited in `NOTICE`.
