<!-- SPDX-License-Identifier: Apache-2.0 -->
# Sound

Every sound of the game is computed here; nothing is recorded or sampled. The results go to `generated/sound`,
which is not part of the repository.

    python3 tools/sound/make.py [out=DIR] [only=NAME,NAME] [wav=DIR]
    python3 tools/sound/check.py [in=DIR] [pictures=DIR]

Needs Python 3 with numpy, scipy and Pillow, and ffmpeg with libvorbis. The same scripts give the same sound.

| File | What it holds |
|---|---|
| `dsp.py` | Loops that wrap, filters, the room, loudness (BS.1770), files |
| `instruments.py` | Guitarra, guitar, upright bass, hand drum, brushes, shaker, concertina, whistle, glockenspiel |
| `tune.py` | Score and arrangement: 32 bars of 3/4 in D major at 91.875 beats a minute |
| `ambience.py` | Wind, water, rigging, gulls, voices |
| `effects.py` | Short sounds |
| `make.py` | Renders, sets loudness, writes Ogg Vorbis |
| `check.py` | Measures the finished files and draws them |

## For the game

- `music-1` to `music-5` (strings, bass, drums, concertina, melody) have 2,764,800 samples each, 28,800 a beat.
  Start all five in the same moment and change only their volume. Any first few of them make a complete arrangement.
- `ambience-grey` (24 s) is wind and water, `ambience-life` (40 s) the living harbour with its own water: fade from
  one to the other.
- `word-1` to `word-5` rise D E F# A B. They fit every chord of the tune, and `finish` answers them.
- Loudness is part of the files. All five together reach about -17 LUFS at volume 1; turned down to a third they lie
  about 10 dB below a voice.
- `tram-bell`, `school-bell`, `tower-bell` and `till` belong to pieces of the town and are heard once those are won.
  `fountain` is a loop of 9 s.
- `gramophone` (23 s) is an old waltz of its own in G major, `WALTZ` in `effects.py`: two fiddles, chords and bass from
  the horn of a worn record. The tune of the town steps back while it plays.
