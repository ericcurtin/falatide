# SPDX-License-Identifier: Apache-2.0
"""Short sounds, mono. Those with a pitch belong to D major, the key of the tune."""
import numpy as np

from dsp import FS, band, drift, ease, fade, hz, seconds, smooth, tail_room, times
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


EFFECTS = {"bottle-splash": bottle_splash, "bottle-pop": bottle_pop, "bottle-sink": bottle_sink,
           "wave-of-colour": wave_of_colour, "button": button, "wrong": wrong, "finish": finish, "lamp-on": lamp_on}
EFFECTS.update({f"word-{i + 1}": (lambda rng, i=i: word(i, rng)) for i in range(5)})
