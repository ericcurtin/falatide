# SPDX-License-Identifier: Apache-2.0
"""The tune of the town and its five players: 32 bars of three beats in D major, as a loop.

The first bar climbs D E F#, the second leans on B before it rests on A. That sigh comes back all through
the tune, and turns minor over the borrowed chord of G minor.
"""
import numpy as np

from dsp import FS, Loop, bell, curves, high_cut, in_room, low_cut, shape, smooth
from instruments import (bars, brush, concertina, frame_drum, guitar, guitarra, shaker, swish, through_body, upright,
                         whistle)

BEAT = 28800                    # samples, 91.875 beats a minute
BARS, METER = 32, 3
LENGTH = BEAT * BARS * METER

NAMES = {n: i for i, n in enumerate(["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "Bb", "B"])}


def n(name):
    """Midi number: n('A4') is 69."""
    return NAMES[name[:-1]] + 12 * (int(name[-1]) + 1)


# Bar, then (beat, length in beats, note, ornament).
MELODY = {
    1: [(0, 1.5, "D5", ""), (1.5, .5, "E5", "-"), (2, 1, "F#5", "-")],
    2: [(0, 1, "B5", "cut"), (1, 2, "A5", "-")],
    3: [(0, 1.5, "G5", ""), (1.5, .5, "F#5", "-"), (2, 1, "E5", "-")],
    4: [(0, 1, "F#5", ""), (1, 1.8, "E5", "-")],
    5: [(0, 1.5, "D5", ""), (1.5, .5, "E5", "-"), (2, 1, "F#5", "-")],
    6: [(0, 1, "D6", "slide"), (1, 2, "C#6", "-")],
    7: [(0, 1.5, "B5", ""), (1.5, .5, "A5", "-"), (2, 1, "G5", "-")],
    8: [(0, 1, "B5", "cut"), (1, 1.7, "A5", "-")],
    9: [(0, 1.5, "D5", ""), (1.5, .5, "E5", "-"), (2, 1, "F#5", "-")],
    10: [(0, 1, "B5", "cut"), (1, 2, "A5", "roll")],
    11: [(0, 1.5, "G5", ""), (1.5, .5, "A5", "-"), (2, 1, "B5", "-")],
    12: [(0, 1, "D6", "slide"), (1, 1.9, "Bb5", "-")],
    13: [(0, 1.5, "A5", ""), (1.5, .5, "G5", "-"), (2, 1, "F#5", "-")],
    14: [(0, 1.5, "E5", ""), (1.5, .5, "F#5", "-"), (2, 1, "G5", "-")],
    15: [(0, 1, "E5", "cut"), (1, 2.6, "D5", "-")],
    16: [(2, .5, "F#5", ""), (2.5, .5, "A5", "-")],
    17: [(0, 2, "B5", ""), (2, 1, "D6", "")],
    18: [(0, 1.5, "C#6", ""), (1.5, .5, "B5", ""), (2, 1, "A5", "")],
    19: [(0, 2, "A5", ""), (2, 1, "C#6", "")],
    20: [(0, 1.5, "B5", ""), (1.5, .5, "A5", ""), (2, 1, "F#5", "")],
    21: [(0, 2, "G5", ""), (2, 1, "B5", "")],
    22: [(0, 1.5, "A5", ""), (1.5, .5, "G5", ""), (2, 1, "E5", "")],
    23: [(0, 2, "G#5", ""), (2, 1, "B5", "")],
    24: [(0, 2, "A5", ""), (2, .5, "F#5", ""), (2.5, .5, "E5", "")],
    25: [(0, 1.5, "D5", ""), (1.5, .5, "E5", "-"), (2, 1, "F#5", "-")],
    26: [(0, 1, "B5", "cut"), (1, 2, "A5", "roll")],
    27: [(0, 1.5, "G5", ""), (1.5, .5, "F#5", "-"), (2, 1, "E5", "-")],
    28: [(0, 1, "F#5", "cut"), (1, 1.8, "E5", "-")],
    29: [(0, 1.5, "D5", ""), (1.5, .5, "E5", "-"), (2, 1, "F#5", "-")],
    30: [(0, 1, "D6", "slide"), (1, 1.9, "Bb5", "-")],
    31: [(0, 1, "A5", ""), (1, 1, "F#5", "-"), (2, 1, "E5", "cut")],
    32: [(0, 2.3, "D5", "")],
}
PHRASES = [(1, 2), (3, 4), (5, 6), (7, 8), (9, 10), (11, 12), (13, 15), (16, 16), (25, 26), (27, 28), (29, 30), (31, 32)]

BASS = [
    [(0, 2, "D2"), (2, 1, "A1")], [(0, 2, "F#2"), (2, 1, "A2")], [(0, 2, "G2"), (2, 1, "D2")],
    [(0, 2, "A2"), (2, .5, "A1"), (2.5, .5, "C#2")], [(0, 2, "B1"), (2, 1, "F#2")], [(0, 2, "F#2"), (2, 1, "A2")],
    [(0, 2, "G2"), (2, 1, "E2")], [(0, 1, "A1"), (1, 1, "E2"), (2, 1, "C#2")],
    [(0, 2, "D2"), (2, 1, "A1")], [(0, 1.5, "F#2"), (1.5, .5, "A2"), (2, 1, "F#2")], [(0, 2, "G2"), (2, 1, "B1")],
    [(0, 2, "G2"), (2, 1, "Bb1")], [(0, 2, "A1"), (2, 1, "D2")], [(0, 1.5, "A1"), (1.5, .5, "B1"), (2, 1, "C#2")],
    [(0, 2.8, "D2")], [(0, 1, "D2"), (1, 1, "A2"), (2, 1, "C2")],
    [(0, 2, "B1"), (2, 1, "G2")], [(0, 2, "C#2"), (2, 1, "A2")], [(0, 2, "F#2"), (2, 1, "C#2")],
    [(0, 1, "B1"), (1, 1, "F#2"), (2, 1, "B2")], [(0, 2, "E2"), (2, 1, "G2")], [(0, 2, "A2"), (2, 1, "C#2")],
    [(0, 2, "G#2"), (2, 1, "E2")], [(0, 1, "A2"), (1, 1, "E2"), (2, .5, "A1"), (2.5, .5, "C#2")],
    [(0, 2, "D2"), (2, 1, "A1")], [(0, 1.5, "F#2"), (1.5, .5, "A2"), (2, 1, "F#2")], [(0, 2, "G2"), (2, 1, "D2")],
    [(0, 2, "A2"), (2, .5, "A1"), (2.5, .5, "C#2")], [(0, 2, "B1"), (2, 1, "F#2")], [(0, 2, "Bb1"), (2, 1, "G2")],
    [(0, 2, "A1"), (2, 1, "A2")], [(0, 2, "D2"), (2, .5, "A1"), (2.5, .5, "C#2")],
]

# What the guitars have under their fingers, low to high.
CHORDS = """D3 A3 D4 F#4|F#3 A3 D4 F#4|G3 B3 D4 G4|A3 C#4 E4 A4|B3 D4 F#4 B4|F#3 C#4 F#4 A4|G3 B3 D4 G4|A3 D4 E4 A4
D3 A3 D4 F#4|F#3 A3 D4 A4|G3 B3 D4 G4|G3 Bb3 D4 G4|A3 D4 F#4 A4|A3 C#4 E4 G4|D3 A3 D4 F#4|C4 D4 F#4 A4
B3 D4 G4 B4|C#4 E4 A4 C#5|F#3 C#4 F#4 A4|B3 D4 F#4 B4|E3 B3 E4 G4|A3 C#4 E4 G4|G#3 B3 E4 G#4|A3 D4 E4 A4
D3 A3 D4 F#4|F#3 A3 D4 F#4|G3 B3 D4 G4|A3 C#4 E4 A4|B3 D4 F#4 B4|Bb3 D4 E4 G4|A3 D4 F#4 A4|D3 A3 D4 F#4"""
CHORDS = [[n(x) for x in c.split()] for c in CHORDS.replace("\n", "|").split("|")]
# Bars where the hand moves: bar, beat, new chord.
MOVES = {8: (1, "A3 C#4 E4 A4"), 24: (1.5, "A3 C#4 E4 G4"), 31: (2, "A3 C#4 E4 G4")}

# Bellows: (beat, length, notes).
REEDS = [
    [(0, 3, "D4 F#4 A4")], [(0, 1, "D4 F#4 A4"), (1, 2, "D4 F#4 D5")], [(0, 3, "D4 G4 B4")],
    [(0, 1, "C#4 E4 A4"), (1, 2, "C#4 G4 A4")], [(0, 2, "D4 F#4 B4"), (2, 1, "D4 F#4 A4")], [(0, 3, "C#4 F#4 A4")],
    [(0, 2, "B3 D4 G4"), (2, 1, "B3 D4 B4")], [(0, 1, "D4 E4 A4"), (1, 2, "C#4 E4 A4")],
    [(0, 3, "D4 F#4 A4")], [(0, 2, "D4 F#4 A4"), (2, 1, "D4 A4 D5")], [(0, 2, "D4 G4 B4"), (2, 1, "D4 G4 D5")],
    [(0, 1, "D4 G4 D5"), (1, 2, "D4 G4 Bb4")], [(0, 2, "D4 F#4 A4"), (2, 1, "D4 F#4")],
    [(0, 1.5, "C#4 E4 G4"), (1.5, 1.5, "C#4 E4 A4")], [(0, 1, "D4 E4 A4"), (1, 2, "D4 F#4 A4")],
    [(0, 3, "C4 F#4 A4")],
    [(0, 1, "B3 G4"), (1, 1, "D4 G4 B4"), (2, 1, "D4 G4 B4")], [(0, 1, "C#4 A4"), (1, 1, "E4 A4 C#5"), (2, 1, "E4 A4 C#5")],
    [(0, 1, "C#4 A4"), (1, 1, "F#4 A4 C#5"), (2, 1, "F#4 A4 C#5")], [(0, 1, "D4 F#4"), (1, 1, "D4 F#4 B4"), (2, 1, "D4 F#4 B4")],
    [(0, 1, "B3 G4"), (1, 1, "E4 G4 B4"), (2, 1, "E4 G4 B4")], [(0, 1, "C#4 G4"), (1, 1, "C#4 G4 A4"), (2, 1, "C#4 G4 A4")],
    [(0, 2, "D4 E4 G#4"), (2, 1, "D4 E4 B4")], [(0, 1.5, "D4 E4 A4"), (1.5, 1.5, "C#4 G4 A4")],
    [(0, 3, "D4 F#4 A4")], [(0, 1, "D4 F#4 A4"), (1, 2, "D4 F#4 D5")], [(0, 3, "D4 G4 B4")],
    [(0, 1, "C#4 E4 A4"), (1, 2, "C#4 G4 A4")], [(0, 2, "D4 F#4 B4"), (2, 1, "D4 F#4 A4")],
    [(0, 1, "D4 E4 G4"), (1, 2, "D4 E4 Bb4")], [(0, 2, "D4 F#4 A4"), (2, 1, "C#4 G4 A4")], [(0, 2.2, "D4 F#4 A4")],
]


def _sway():
    """All players lean on the same uneven beat: seconds early or late, at each eighth."""
    rng = np.random.default_rng(92)
    k = BARS * METER * 2
    x = np.arange(k) / k * BARS
    y = 0.006 * np.sin(2 * np.pi * x / 8 + 0.6) + 0.004 * np.sin(2 * np.pi * x / 4 + 2)
    y += rng.normal(0, 0.0035, k)
    for end in (8, 16, 24, 32):                 # take a breath before a new part
        y += 0.024 * np.exp(-0.5 * ((x - end + 0.18) / 0.22) ** 2)
    y[1::2] += 0.006                            # the second half of a beat comes a little late
    return y


SWAY = _sway()


def at(bar, beat):
    """Sample at which a beat falls; bars count from 1."""
    b = ((bar - 1) * METER + beat) * 2
    k = len(SWAY)
    i = int(np.floor(b))
    late = SWAY[i % k] + (b - i) * (SWAY[(i + 1) % k] - SWAY[i % k])
    return ((bar - 1) * METER + beat) * BEAT + late * FS


def lift(bar, beat=0.0):
    """How strongly everybody plays: phrases of four bars rise and fall, the third part opens up."""
    x = (bar - 1) + beat / METER
    part = np.interp(x % 32, [0, 8, 15, 17, 23, 25, 30, 32], [.90, .95, .94, 1.04, 1.08, 1.0, 1.02, .90])
    return part * (0.95 + 0.08 * np.sin(np.pi * ((x % 4) / 4) ** 0.9))


def fingers(bar, beat):
    move = MOVES.get(bar)
    return [n(x) for x in move[1].split()] if move and beat >= move[0] else CHORDS[bar - 1]


def strings(rng):
    """Stem 1. The low guitar rocks; the bright one sings the bones of the tune, then ripples."""
    low, high = Loop(LENGTH), Loop(LENGTH)

    def bright(bar, beat, midi, vel, beats, pan=0.18):
        vel = np.clip(vel * lift(bar, beat) + rng.normal(0, 0.035), 0.2, 1)
        high.put(guitarra(midi, vel, beats * BEAT / FS, rng), at(bar, beat) + rng.normal(0, 0.004) * FS, 0.55, pan)

    def soft(bar, beat, midi, vel, beats):
        vel = np.clip(vel * lift(bar, beat) + rng.normal(0, 0.04), 0.2, 1)
        low.put(guitar(midi, vel, beats * BEAT / FS, rng), at(bar, beat) + rng.normal(0.002, 0.005) * FS, 0.62, -0.22)

    for bar in range(1, BARS + 1):
        c = CHORDS[bar - 1]
        order = [[0, 2, 3, 1, 2, 3], [0, 1, 3, 2, 3, 2], [0, 2, 1, 3, 2, 1], [0, 3, 2, 1, 3, 2]][rng.integers(4)]
        for i, k in enumerate(order):
            if bar in (16, 32) and i > 3:
                continue
            soft(bar, i / 2, fingers(bar, i / 2)[k], [.80, .46, .60, .44, .58, .45][i], 3.2 if k == 0 else 1.0 if bar in MOVES else 1.7)
        if 1 <= bar <= 8 or 25 <= bar <= 32:
            tune = MELODY[bar]
            for j, (beat, long, name, _) in enumerate(tune):
                bright(bar, beat, n(name) - 12, .80 if beat == 0 else .66, long + 1.2)
            if tune[-1][1] >= 1.7 and bar % 8:
                # Fill the long note with a ripple upwards.
                top = [x for x in sorted({y + o for y in c for o in (0, 12)}) if n("D4") <= x <= n("A5")]
                start = rng.integers(0, 2)
                for i, m in enumerate(top[start:start + 3]):
                    bright(bar, 1.5 + i / 2, m, .40 + .05 * i, 2.0, 0.32)
            if bar == 32:
                for i, name in enumerate(["A4", "C#5"]):
                    bright(bar, 2 + i / 2, n(name), .5, 1.2)
        else:
            def high_four(beat):
                return sorted({x + o for x in fingers(bar, beat) for o in (0, 12) if n("C4") <= x + o <= n("F#5")})[-4:]

            ring = high_four(0)
            line = [3, 1, 2, 0, 2, 1] if bar % 2 else [0, 1, 2, 3, 1, 2]
            if bar in (12, 16, 24):
                # Roll the chord with the thumb and let it ring.
                for i, m in enumerate(ring):
                    high.put(guitarra(m, .46 + .04 * i, (1.5 if bar in MOVES else 2.6) * BEAT / FS, rng),
                             at(bar, 0) + (i * 0.028 + rng.normal(0, .002)) * FS, 0.55, 0.18)
                line = [None, None, None, 1, 2, 3]
            for i, k in enumerate(line):
                if k is not None:
                    bright(bar, i / 2, high_four(i / 2)[k], [.72, .46, .56, .50, .60, .48][i], 2.2)
    x = through_body(low.x, "guitar") * 0.9 + through_body(high.x, "guitarra")
    x = shape(x, curves(low_cut(85), high_cut(7200, 1.5), bell(200, -2.0, .5), bell(3000, 3.0, .8)))
    return in_room(x, 0.23)


def bass(rng):
    """Stem 2."""
    out = Loop(LENGTH)
    for i, bar in enumerate(BASS):
        for beat, long, name in bar:
            vel = np.clip((.86 if beat == 0 else .68) * lift(i + 1, beat) + rng.normal(0, .035), .3, 1)
            out.put(upright(n(name), vel, (long - 0.06) * BEAT / FS, rng), at(i + 1, beat) + rng.normal(-.002, .004) * FS)
    x = through_body(out.x, "upright")
    x = shape(x, curves(low_cut(42), high_cut(3000, 1), bell(75, -2.0, .5), bell(330, 3, .7), bell(850, 6, .7)))
    return in_room(x, 0.10).mean(axis=0, keepdims=True)


def drums(rng):
    """Stem 3. Hand drum on one, brushes on two and three, rice between."""
    out = Loop(LENGTH)

    def hit(sound, bar, beat, gain, pan, late=0.0):
        out.put(sound, at(bar, beat) + (rng.normal(0, 0.004) + late) * FS, gain, pan)

    for bar in range(1, BARS + 1):
        full = lift(bar)
        turn = bar % 8 == 0
        hit(frame_drum(.85 * full + rng.normal(0, .04), rng), bar, 0, .80, -.08)
        if bar % 2 == 0:
            hit(frame_drum(.42 * full, rng, 104), bar, 2.5, .62, -.02)
        hit(swish(.9 * full, 1.55, rng), bar, 0.1, .40, .22)
        hit(swish(.7 * full, .95, rng), bar, 1.9, .36, .30)
        for beat, v in ((1, .66), (2, .56)):
            hit(brush(np.clip(v * full + rng.normal(0, .05), .2, 1), rng, rng.uniform(.85, 1.05)), bar, beat, .62, .16)
        if bar % 4 == 2:
            hit(brush(.3, rng), bar, 1.5, .6, .2)
        for i in range(6):
            v = [.42, .30, .74, .34, .66, .36][i]
            if turn and i == 5:
                continue
            hit(shaker(np.clip(v * full + rng.normal(0, .05), .15, 1), rng, i % 2 == 1), bar, i / 2, .80, -.34, -.028)
        if turn:
            for i, v in enumerate((.34, .42, .52)):
                hit(frame_drum(v, rng, 112 - 6 * i), bar, 2 + i / 3, .7, -.1 + .1 * i)
    x = shape(out.x, curves(low_cut(55), high_cut(5600, 2.5), bell(190, -1.5, .4)))
    return in_room(x, 0.13).mean(axis=0, keepdims=True)


def reeds(rng):
    """Stem 4."""
    out = Loop(LENGTH)
    for i, bar in enumerate(REEDS):
        for beat, long, names in bar:
            waltz = 17 <= i + 1 <= 22
            chord = names.split()
            for j, name in enumerate(chord):
                top = j == len(chord) - 1
                vel = (.80 if top else .60) * lift(i + 1, beat) * (.86 if waltz and beat else 1) + rng.normal(0, .02)
                held = long * BEAT / FS * (.62 if waltz and beat else .97) + rng.normal(0, .012)
                sound = concertina(n(name), vel, held, rng, attack=.05 if waltz and beat else .10,
                                   beat=rng.uniform(1.6, 3.2))
                out.put(sound, at(i + 1, beat) + (rng.normal(0, .006) - .025) * FS, .5, -.30 + .22 * j)
    x = shape(out.x, curves(low_cut(170, 3), high_cut(3400, 2), bell(800, -2.5, .7), bell(420, -1, .5)))
    return in_room(x, 0.26)


def melody(rng):
    """Stem 5. The whistle, a guitar in the third part, and glockenspiel for the light on the water."""
    pipe, lead, steel = Loop(LENGTH), Loop(LENGTH), Loop(LENGTH)
    for first, last in PHRASES:
        start = at(first, MELODY[first][0][0])
        notes = []
        for bar in range(first, last + 1):
            for beat, long, name, orn in MELODY[bar]:
                a = at(bar, beat) + rng.normal(0, .005) * FS
                b = at(bar, beat + long)
                vel = .80 * lift(bar, beat) + (.05 if beat == 0 else 0) + rng.normal(0, .02)
                notes.append([(a - start) / FS, (b - a) / FS, n(name), vel, orn])
        early = min(0, notes[0][0])
        for x, y in zip(notes, notes[1:]):
            if y[4] == "-":
                x[1] = y[0] - x[0]              # slurred: no gap before the next note
            else:
                x[1] = min(x[1], y[0] - x[0] - .03)
        notes = [(s - early + .03, d, m, v, o) for s, d, m, v, o in notes]
        pipe.put(whistle(notes, rng), start + (early - .03) * FS, .62, -.06)
    for bar in range(17, 25):
        for beat, long, name, _ in MELODY[bar]:
            vel = np.clip((.86 if beat == 0 else .74) * lift(bar, beat) + rng.normal(0, .03), .3, 1)
            t = at(bar, beat) + rng.normal(0, .005) * FS
            lead.put(guitar(n(name), vel, long * BEAT / FS + .25, rng, 2.2), t, 1.9, .10)
            if beat == 0:                       # a third or sixth below, just before the tune
                under = max(m for m in (x + o for x in CHORDS[bar - 1] for o in (0, 12)) if m <= n(name) - 3)
                lead.put(guitar(under, vel * .7, long * BEAT / FS + .3, rng, 1.6), t - .016 * FS, 1.2, .16)
    ring = {9: [(0, "D6")], 10: [(1, "A6")], 11: [(0, "G6")], 12: [(1, "Bb6")], 13: [(0, "A6")], 14: [(2, "G6")],
            15: [(1, "D6"), (1.5, "F#6"), (2, "A6")], 17: [(1, "D6"), (1.5, "G6")], 18: [(2, "E6")],
            19: [(1, "C#6"), (1.5, "F#6")], 20: [(2, "D6")], 21: [(1, "E6"), (1.5, "G6")], 22: [(2, "C#6")],
            23: [(1, "E6"), (1.5, "G#6")], 24: [(1, "E6"), (1.5, "A6")],
            25: [(0, "D6"), (1.5, "E6"), (2, "F#6")], 26: [(1, "A6")], 27: [(0, "G6")], 28: [(1, "E6"), (2, "A6")],
            29: [(0, "D6"), (1.5, "E6"), (2, "F#6")], 30: [(1, "Bb6")], 31: [(0, "A6"), (1, "F#6"), (2, "E6")],
            32: [(0, "D6"), (.5, "F#6"), (1, "A6"), (1.5, "D7")]}
    for bar, notes in ring.items():
        for beat, name in notes:
            steel.put(bars(n(name), np.clip(.55 * lift(bar, beat) + rng.normal(0, .03), .2, 1), rng),
                      at(bar, beat) + rng.normal(.003, .004) * FS, .26, .34)
    x = shape(pipe.x, curves(low_cut(460, 3), high_cut(6000, 2), bell(1150, -1.5, .5)))
    x = x + through_body(lead.x, "guitar") + steel.x
    x = shape(x, curves(low_cut(150), high_cut(7500, 1.5)))
    return in_room(x, 0.30).mean(axis=0, keepdims=True)


STEMS = {"music-1": (strings, 11), "music-2": (bass, 12), "music-3": (drums, 13), "music-4": (reeds, 14), "music-5": (melody, 15)}


def stem(name):
    play, seed = STEMS[name]
    x = play(np.random.default_rng(seed))
    return x - x.mean(axis=1, keepdims=True)


def even_out(x, amount=0.35, window=1.2):
    """Bring loud and soft bars a little closer, without a seam."""
    p = np.sqrt((x ** 2).mean(axis=0))
    k = 3 * FS
    e = smooth(np.concatenate([p[-k:], p, p[:k]]), window)[k:-k]
    return x * (np.maximum(e, e.mean() * 0.3) / e.mean()) ** -amount
