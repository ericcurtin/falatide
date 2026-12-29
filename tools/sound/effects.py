# SPDX-License-Identifier: Apache-2.0
"""Short sounds, mono. Those with a pitch belong to D major, the key of the tune."""
import numpy as np

from dsp import FS, Loop, band, bell, curves, drift, ease, fade, high_cut, hz, low_cut, seconds, shape, smooth, tail_room, times, wrap_noise
from instruments import bars, bubble, concertina, guitar, guitarra, upright, whistle, with_body
from tune import n as note


def _place(length, parts):
    """parts: (seconds, gain, sound)."""
    x = np.zeros(seconds(length))
    for s, g, y in parts:
        i = seconds(s)
        y = y[:max(0, len(x) - i)]
        x[i:i + len(y)] += g * y
    return x


def _drops(rng, count, start, spread, low, high, gain):
    out = []
    for _ in range(count):
        f = np.exp(rng.uniform(np.log(low), np.log(high)))
        out.append((start + rng.exponential(spread), gain * rng.random() ** 1.4,
                    bubble(f, rng.uniform(.6, 2.2), rng.uniform(.010, .030), rng)))
    return out


def bottle_splash(rng):
    length = 1.1
    n = seconds(length)
    t = times(n)
    slap = band(rng.standard_normal(n), 250, 2800, 1) * np.clip(t / .004, 0, 1) * np.exp(-t / .045)
    sheet = band(rng.standard_normal(n), 900, 5200, 1) * ease(n) ** 0 * np.clip((t - .015) / .05, 0, 1) * np.exp(-t / .15)
    phase = 2 * np.pi * np.cumsum(np.interp(t, [0, .06, .10, .26], [210, 150, 230, 420])) / FS
    gulp = np.sin(phase) * np.interp(t, [0, .008, .07, .10, .15, .30], [0, .6, .25, .8, .5, 0])
    glass = np.sin(2 * np.pi * 1480 * t) * np.exp(-t / .05) + .5 * np.sin(2 * np.pi * 2310 * t) * np.exp(-t / .03)
    x = .55 * slap + .30 * sheet + .55 * gulp + .07 * glass
    x += _place(length, _drops(rng, 34, .12, .20, 500, 2400, .20))
    return tail_room(fade(x, .001, .2), .12)


def bottle_pop(rng):
    length = .5
    n = seconds(length)
    t = times(n)
    rise = 2 * np.pi * np.cumsum(np.interp(t, [0, .012, .05, .2], [340, 520, 760, 800])) / FS
    pop = np.sin(rise) * np.clip(t / .0015, 0, 1) * np.exp(-t / .022)
    neck = np.sin(2 * np.pi * 392 * t) * np.exp(-t / .07) * np.clip(t / .006, 0, 1)
    puff = band(rng.standard_normal(n), 500, 3600, 1) * np.exp(-t / .012) * np.clip(t / .001, 0, 1)
    air = band(rng.standard_normal(n), 700, 3000, 1) * np.clip((t - .01) / .03, 0, 1) * np.exp(-t / .06)
    glass = np.sin(2 * np.pi * 1870 * t) * np.exp(-t / .06)
    return tail_room(fade(pop + .30 * neck + .28 * puff + .10 * air + .04 * glass, .0006, .1), .14)


def bottle_sink(rng):
    parts, s = [], .03
    for i in range(7):
        f = 410 * .87 ** i * rng.uniform(.96, 1.04)
        g = .9 * .86 ** i
        parts.append((s, g, bubble(f, 1.6, .055 + .008 * i, rng)))
        parts.append((s + .02, g * .35, bubble(f * 1.9, 1.2, .03, rng)))
        s += .115 + .022 * i + rng.uniform(-.012, .012)
    x = _place(1.6, parts + _drops(rng, 26, .05, .40, 350, 1300, .16))
    n = len(x)
    x += .10 * band(rng.standard_normal(n), 200, 900, 1) * np.exp(-times(n) / .35)
    return tail_room(fade(band(x, high=2600), .002, .3), .16)


WORDS = ["D5", "E5", "F#5", "A5", "B5"]


def word(step, rng):
    """A quick step up to a bright note: glass, steel and a string. The five begin the tune's scale."""
    m = note(WORDS[step])
    below = {74: 69, 76: 71, 78: 74, 81: 76, 83: 78}[m]
    x = _place(1.15, [
        (0, .34, bars(below + 12, .6, rng, .5)), (.075, .62, bars(m + 12, .85, rng, .9)),
        (.075, .30, bars(m, .8, rng, .8, .3)), (0, .26, with_body(guitarra(below, .6, .12, rng), "guitarra")),
        (.073, .42, with_body(guitarra(m, .78, .9, rng), "guitarra"))])
    return tail_room(fade(x, .001, .4), .20)


def _glow(midi, length, peak, rng):
    """A rubbed glass: a pure tone that blooms."""
    n = seconds(length)
    t = times(n)
    env = np.where(t < peak, ease(n) * 0 + np.clip(t / peak, 0, 1) ** 1.8, np.exp(-(t - peak) / .22))
    f = hz(midi) * 2 ** ((3 * drift(rng, n, 5)) / 1200)
    phase = 2 * np.pi * np.cumsum(f) / FS
    return smooth(env, .03) * (np.sin(phase) + .16 * np.sin(2 * phase) + .05 * np.sin(3 * phase))


def wave_of_colour(rng):
    length = 1.5
    n = seconds(length)
    t = times(n)
    env = smooth(np.where(t < .8, np.clip(t / .8, 0, 1) ** 2, np.exp(-(t - .8) / .20)), .04)
    x = .30 * env * band(rng.standard_normal(n), 220, 1200, 1)
    x += .20 * env ** 2 * band(rng.standard_normal(n), 1200, 4800, 1)
    for i, name in enumerate(["D4", "A4", "D5", "F#5", "A5", "E6"]):
        x += [.16, .15, .14, .12, .10, .035][i] * _glow(note(name), length, .55 + .06 * i, rng)
    x += _place(length, [(.62 + .055 * i, .13, bars(note(m), .5, rng, .45)) for i, m in
                         enumerate(["D6", "E6", "F#6", "A6", "B6", "D7"])])
    return tail_room(fade(x, .02, .25), .22)


def button(rng):
    n = seconds(.14)
    t = times(n)
    x = np.sin(2 * np.pi * hz(81) * t) * np.exp(-t / .011) + .55 * np.sin(2 * np.pi * hz(69) * t) * np.exp(-t / .020)
    x += .15 * band(rng.standard_normal(n), 800, 3500, 1) * np.exp(-t / .003)
    return fade(x, .0012, .05)


def wrong(rng):
    """One kind knock on hollow wood."""
    n = seconds(.42)
    t = times(n)
    x = np.zeros(n)
    for f, tau, g in ((hz(57), .055, 1), (hz(57) * 1.004, .04, .4), (hz(57) * 2.71, .020, .40), (hz(57) * 5.1, .008, .14), (110, .035, .35)):
        x += g * np.sin(2 * np.pi * f * t) * np.exp(-t / tau)
    x += .12 * band(rng.standard_normal(n), 400, 2200, 1) * np.exp(-t / .005)
    return tail_room(fade(x, .002, .12), .14)


def finish(rng):
    """The first two bars of the tune in a hurry, and home."""
    e = .150
    run = ["D5", "E5", "F#5", "B5", "A5", "D6"]
    when = [0, e, 2 * e, 3 * e, 4.6 * e, 6 * e]
    parts = []
    for i, (m, s) in enumerate(zip(run, when)):
        last = i == 5
        parts.append((s, .50, with_body(guitarra(note(m), .85 if last else .72, 1.4 if last else .4, rng), "guitarra")))
        parts.append((s, .26, bars(note(m) + 12 * (not last), .7, rng, .9)))
    home = when[-1]
    for i, m in enumerate(["D3", "A3", "D4", "F#4", "A4"]):
        parts.append((home - .05 + .018 * i, .60, with_body(guitar(note(m), .75, 1.5, rng), "guitar")))
    parts.append((home - .02, .55, with_body(upright(note("D2") + 12, .8, 1.4, rng), "upright")))
    for m in ["D4", "F#4", "A4"]:
        parts.append((home - .05, .20, concertina(note(m), .7, 1.0, rng, .12, .25)))
    song = [(when[i] + .02, (when + [2.05])[i + 1] - when[i] - (.0 if i < 5 else .1), note(m), .8, "cut" if i == 3 else "-" if i % 3 else "")
            for i, m in enumerate(run)]
    parts.append((0, .40, whistle(song, rng)))
    for i, m in enumerate(["F#6", "A6", "D7"]):
        parts.append((home + .17 + .10 * i, .13, bars(note(m), .5, rng, .8)))
    return tail_room(fade(_place(2.5, parts), .001, .7), .22)


def lamp_on(rng):
    length = .9
    n = seconds(length)
    t = times(n)
    click = band(rng.standard_normal(n), 900, 3800, 1) * np.exp(-t / .003) + .6 * np.sin(2 * np.pi * 620 * t) * np.exp(-t / .008)
    warm = np.clip((t - .03) / .16, 0, 1) ** 1.5 * np.exp(-np.maximum(t - .19, 0) / .20)
    x = .45 * click
    for name, g in (("A3", .22), ("D4", .26), ("A4", .18), ("F#5", .08)):
        x += g * smooth(warm, .02) * np.sin(2 * np.pi * hz(note(name)) * t)
    x += .10 * warm * band(rng.standard_normal(n), 250, 1100, 1)
    x += _place(length, [(.10, .10, bars(note("A6"), .5, rng, .5, .3))])
    return tail_room(fade(x, .001, .3), .18)


def _struck(f, length, partials, rng, knock=.0):
    """Cast bronze: every partial dies at its own speed, and a pair a hair apart makes it live."""
    n = seconds(length)
    t = times(n)
    x = np.zeros(n)
    for ratio, tau, g in partials:
        if f * ratio < 9000:
            x += g * np.sin(2 * np.pi * f * ratio * t + rng.uniform(-.3, .3)) * np.exp(-t / tau)
    m = min(n, seconds(.03))
    x[:m] += knock * band(rng.standard_normal(m), 700, 3200, 1) * np.exp(-times(m) / .004)
    return fade(x, .0025, .3)


def tram_bell(rng):
    """The driver steps on it twice: a small dome under the floor."""
    f = hz(note("A5"))
    dome = ((.5, .30, .18), (1, .55, 1), (1.003, .45, .5), (2.01, .22, .30), (2.76, .12, .18), (4.1, .05, .06))
    x = _place(1.9, [(0, .9, _struck(f, 1.5, dome, rng, .10)), (.24, .7, _struck(f, 1.5, dome, rng, .08))])
    return tail_room(fade(x, .002, .4), .22)


def school_bell(rng):
    """Four swings of a hand bell in a little tower."""
    f = hz(note("F#5"))
    bronze = ((.5, .7, .22), (1, .60, .9), (1.004, .5, .45), (1.5, .30, .20), (2, .40, .55), (2.51, .16, .16), (3.01, .10, .10))
    parts, s = [], 0
    for i, v in enumerate((.75, 1, .85, .6)):
        parts.append((s, v, _struck(f * (1 if i % 2 else 1.0015), 1.8, bronze, rng, .07)))
        s += .46 + .015 * i
    return tail_room(fade(_place(3.3, parts), .002, .6), .24, length=2.2)


def tower_bell(rng):
    """Two slow strokes of a large bell with a major third, so that it is never sad."""
    f = hz(note("D4"))
    bronze = ((.5, 2.4, .45), (1, 1.5, .8), (1.0025, 1.3, .4), (1.25, 1.0, .34), (1.5, .6, .18), (2, .9, .55), (2.52, .4, .16),
              (3, .3, .14), (4.02, .16, .08))
    x = _place(5.6, [(0, .9, _struck(f, 4.6, bronze, rng, .06)), (1.75, .75, _struck(f, 3.8, bronze, rng, .05))])
    return tail_room(fade(x, .004, 1.2), .26, length=2.6)


def till(rng):
    """Keys, the bell, and the drawer that runs to its stop."""
    length = 1.25
    def clack(low, high, tau, tone):
        n = seconds(.09)
        t = times(n)
        return fade(band(rng.standard_normal(n), low, high, 1) * np.exp(-t / tau) + .7 * np.sin(2 * np.pi * tone * t) * np.exp(-t / (tau * 2)), .0008, .03)
    n = seconds(.26)
    run = band(rng.standard_normal(n), 350, 1700, 1) * np.interp(np.arange(n) / n, [0, .15, .8, 1], [0, 1, .7, 0])
    run *= 1 + .5 * np.sin(2 * np.pi * 46 * times(n))
    ring = ((1, .34, 1), (1.004, .28, .5), (2.72, .10, .22), (5.2, .04, .06))
    x = _place(length, [(0, .30, clack(700, 3000, .006, 410)), (.065, .34, clack(600, 2600, .008, 330)),
                        (.12, .85, _struck(hz(note("D6")), 1.0, ring, rng, .05)), (.14, .34, _struck(hz(note("A6")), .7, ring, rng)),
                        (.16, .22, run), (.40, .5, clack(180, 1200, .014, 165))])
    return tail_room(fade(x, .001, .3), .16)


def tile_set(rng):
    """A tile is set into the wall: it sinks into wet mortar, two soft taps with a wooden handle, and the glaze rings a little."""
    length = 1.9
    n = seconds(length)
    t = times(n)

    def tap(high, hard):
        m = seconds(.30)
        u = times(m)
        thump = np.sin(2 * np.pi * np.cumsum(118 + 60 * np.exp(-u / .012)) / FS) * np.exp(-u / .050)
        # Fired clay that lies in mortar: short, dull, and with hardly any tone.
        clay = sum(g * np.sin(2 * np.pi * f * high * u + rng.uniform(0, 6)) * np.exp(-u / d)
                   for f, g, d in ((430, .50, .028), (1015, .30, .017), (1790, .16, .010)))
        wood = band(rng.standard_normal(m), 500, 2600, 1) * np.exp(-u / .006)
        return fade(np.clip(u / .0015, 0, 1) * (.75 * thump + hard * clay + .22 * hard * wood), .001, .05)

    wet = band(rng.standard_normal(n), 160, 1100, 1) * np.clip(t / .025, 0, 1) * np.exp(-t / .055)
    # The ring is an open fifth over the key of the tune, struck so softly that it seems to come from the light.
    ring = np.zeros(n)
    for f, g, d in ((hz(note("A5")), .55, .42), (hz(note("D6")), .75, .55), (hz(note("A6")), .30, .30), (hz(note("D6")) * 2.76, .10, .12)):
        for off in (-.7, .9):
            ring += .5 * g * np.sin(2 * np.pi * (f + off) * t + rng.uniform(0, 6)) * np.exp(-t / d)
    ring *= np.clip(t / .018, 0, 1)
    x = .30 * wet + _place(length, [(.03, .85, tap(1.0, 1.0)), (.28, .62, tap(1.10, .85)), (.46, .25, ring)])
    return tail_room(fade(x, .001, .3), .16)


def fountain(rng):
    """9 s without a seam: thin jets into a bowl, and the drops between them."""
    n = 9 * FS
    out = Loop(n, 1)
    sheet = wrap_noise(rng, n, curves(low_cut(500, 1), high_cut(3800, 1.3), bell(1500, 6, .8)))
    out.x[0] += .16 * sheet * (1 + .16 * drift(rng, n, 5, True))
    out.x[0] += .10 * wrap_noise(rng, n, curves(bell(420, 18, .5), low_cut(200), high_cut(900))) * (1 + .3 * drift(rng, n, 3, True))
    for _ in range(620):
        f = np.exp(rng.uniform(np.log(480), np.log(2300)))
        out.put(bubble(f, rng.uniform(.5, 2.0), rng.uniform(.008, .026) * (800 / f) ** .3, rng), rng.uniform(0, n), .30 * rng.random() ** 2)
    return shape(out.x, curves(low_cut(160), high_cut(6000, 1.2)))[0]


# An old waltz for the gramophone, 16 bars in G major. Bar by bar: the bass, the chord above it, and the tune as
# (beat, length in beats, note).
WALTZ = [
    ("G2", "G3 B3 D4", [(0, 2, "D5"), (2, 1, "E5")]),
    ("D3", "G3 B3 D4", [(0, 2, "D5"), (2, 1, "B4")]),
    ("A2", "F#3 C4 D4", [(0, 2, "C5"), (2, .5, "D5"), (2.5, .5, "C5")]),
    ("D3", "F#3 C4 D4", [(0, 2.8, "A4")]),
    ("A2", "F#3 C4 D4", [(0, 2, "C5"), (2, 1, "D5")]),
    ("D3", "F#3 C4 D4", [(0, 1, "F#5"), (1, 1, "E5"), (2, 1, "C5")]),
    ("G2", "G3 B3 D4", [(0, 2, "B4"), (2, 1, "Bb4")]),
    ("D3", "G3 B3 D4", [(0, 2.6, "B4")]),
    ("G2", "F3 B3 D4", [(0, 2, "G5"), (2, 1, "F5")]),
    ("B2", "F3 B3 D4", [(0, 2, "D5"), (2, 1, "B4")]),
    ("C3", "G3 C4 E4", [(0, 1, "E5"), (1, 1, "D#5"), (2, 1, "E5")]),
    ("C3", "G3 C4 D#4", [(0, 2, "G5"), (2, 1, "D#5")]),
    ("D3", "G3 B3 D4", [(0, 2, "D5"), (2, 1, "B4")]),
    ("D3", "F#3 C4 D4", [(0, 1, "A4"), (1, 1, "C5"), (2, 1, "F#5")]),
    ("G2", "G3 B3 D4", [(0, 1, "G5"), (1, 1, "D5"), (2, 1, "B4")]),
    ("G2", "G3 B3 D4", [(0, 1.6, "G4")]),
]


def _bow(midi, held, rng):
    """A small salon fiddle: a bowed string whose vibrato comes late."""
    n = seconds(held + .10)
    t = times(n)
    cents = 13 * np.clip((t - .16) / .25, 0, 1) * np.sin(2 * np.pi * 5.6 * t + rng.uniform(0, 6)) - 22 * np.exp(-t / .035)
    turns = np.cumsum(hz(midi) * 2 ** (cents / 1200)) / FS
    x = sum(np.sin(2 * np.pi * k * turns) / k ** 1.15 for k in range(1, 9) if hz(midi) * k < 5000)
    x += .05 * band(rng.standard_normal(n), 1500, 4000, 1)
    push = np.clip(t / .06, 0, 1) * np.clip((held + .10 - t) / .10, 0, 1)
    return x * push * (.8 + .2 * np.exp(-((t - held * .4) / (held * .5 + .01)) ** 2))


def gramophone(rng):
    """The record from the horn: thin, a little uneven, and with some dust in the groove."""
    beat, start = .43, 1.0
    length = start + beat * 3 * len(WALTZ) + 1.3
    parts = []
    for i, (low, chord, tune) in enumerate(WALTZ):
        # Vienna is early on the second beat. The end takes its time.
        slow = max(0, i - 13) * .05
        at = start + beat * 3 * i + slow
        parts.append((at, .50, upright(note(low), .8, beat * .9, rng)))
        for b in (.94, 2) if i < 15 else (.94,):
            for k, m in enumerate(chord.split()):
                parts.append((at + beat * b + .006 * k, .20, guitar(note(m), .6, beat * .35, rng)))
        for b, held, m in tune:
            parts.append((at + beat * b, .24, _bow(note(m), beat * held * .94, rng)))
            # A second fiddle a third or a fourth below, from the chord.
            under = max((note(c) + 12 * o for c in chord.split() for o in (0, 1) if note(c) + 12 * o <= note(m) - 3))
            parts.append((at + beat * b, .11, _bow(under, beat * held * .90, rng)))
    x = _place(length + .2, parts)
    # 78 turns a minute, and the hole is never quite in the middle.
    t = times(len(x))
    turn = 78 / 60
    x = np.interp(t + .0005 * np.sin(2 * np.pi * turn * t) + .0006 * np.sin(2 * np.pi * .37 * t), t, x)
    # The needle takes no more than this, and the horn has a voice of its own.
    x = np.tanh(1.8 * x / np.abs(x).max())
    x = band(x, 420, 2900, 2)
    x = x + .7 * band(x, 760, 1050, 1) + .45 * band(x, 1700, 2200, 1)
    x /= np.abs(x).max()
    dust = .016 * band(rng.standard_normal(len(x)), 900, 3600, 1)
    for s in np.cumsum(rng.exponential(.21, 200)):
        if s < length:
            dust += _place(len(x) / FS, [(s, .10 * rng.random() ** 3 + .008, _nick(rng))])
    for k in range(int(length * turn)):
        dust += _place(len(x) / FS, [(k / turn + .05, .022, _nick(rng))])
    x = (x + dust)[:seconds(length)]
    return tail_room(fade(x, .35, .7), .10)


def _nick(rng):
    n = seconds(.004)
    return fade(band(rng.standard_normal(n), 1200, 5000, 1) * np.exp(-times(n) / .0009), .0002, .001)


EFFECTS = {"bottle-splash": bottle_splash, "bottle-pop": bottle_pop, "bottle-sink": bottle_sink,
           "wave-of-colour": wave_of_colour, "button": button, "wrong": wrong, "finish": finish, "lamp-on": lamp_on,
           "tram-bell": tram_bell, "school-bell": school_bell, "tower-bell": tower_bell, "till": till, "tile": tile_set, "fountain": fountain,
           "gramophone": gramophone}
EFFECTS.update({f"word-{i + 1}": (lambda rng, i=i: word(i, rng)) for i in range(5)})
