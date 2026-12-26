# SPDX-License-Identifier: Apache-2.0
"""The players of the band. Each function returns one note, stroke or phrase as a mono array."""
import numpy as np
from scipy import fft
from scipy.signal import lfilter

from dsp import FS, band, db, drift, ease, fade, hz, seconds, smooth, times


def _string(f, dur, t60, t60_high, pick, width, grit, rng):
    """One plucked string: a delay line that loses its high partials first (Karplus-Strong).

    t60 and t60_high are the seconds to fall 60 dB for the lowest partial and at 3 kHz; pick is the
    place of the finger along the string, width its softness in seconds."""
    w = 2 * np.pi * f / FS
    g = 10 ** (-3 / (f * t60))
    r2 = (10 ** (-3 / (f * t60_high)) / g) ** 2
    if r2 >= 0.99999:
        b = 0.0
    else:
        c = np.cos(2 * np.pi * 3000 / FS)
        b = ((1 - r2 * c) - np.sqrt((1 - r2 * c) ** 2 - (1 - r2) ** 2)) / (1 - r2)
    delay = FS / f + np.angle(1 / (1 - b * np.exp(-1j * w))) / w
    n = int(delay) - 1
    d = delay - n
    h = np.array([-(d - 1) * (d - 2) * (d - 3) / 6, d * (d - 2) * (d - 3) / 2,
                  -d * (d - 1) * (d - 3) / 2, d * (d - 1) * (d - 2) / 6])
    den = np.zeros(n + 4)
    den[0], den[1] = 1, -b
    den[n:n + 4] -= g * (1 - b) * h
    # The bridge feels a pulse as wide as the part of the string beside the finger.
    period = int(round(FS / f))
    m = max(2, int(round(pick * period)))
    e = np.full(period, -m / period)
    e[:m] += 1
    e += grit * rng.standard_normal(period)
    k = max(3, seconds(width))
    win = np.hanning(k + 2)[1:-1]
    e = np.convolve(e - e.mean(), win / win.sum())
    x = np.zeros(max(seconds(dur), len(e) + 8))
    x[:len(e)] = e
    return lfilter([1, -b], den, x)


def _note(f, dur, t60, t60_high, pick, width, grit, rng):
    """A string swings in two directions that die at different speeds."""
    a = _string(f, dur, t60, t60_high, pick, width, grit, rng)
    b = _string(f * 2 ** (rng.uniform(0.4, 1.1) / 1200), dur, t60 * 0.45, t60_high * 0.7, pick, width, grit, rng)
    return 0.6 * a + 0.4 * b


def _hold(x, held, release):
    """Let go after `held` seconds."""
    i = seconds(held)
    if i < len(x):
        x = x.copy()
        x[i:] *= np.exp(-np.arange(len(x) - i) / (release * FS))
        x = x[:min(len(x), i + seconds(release * 7))]
    return fade(x, 0.0005, 0.03)


def _nail(rng, level, low, high, t=0.006):
    n = seconds(t * 6)
    return level * band(rng.standard_normal(n), low, high) * np.exp(-times(n) / t)


def _mix(*parts):
    """Sum of (offset in samples, sound)."""
    x = np.zeros(max(o + len(s) for o, s in parts))
    for o, s in parts:
        x[o:o + len(s)] += s
    return x


def guitarra(midi, vel, held, rng, double=True):
    """Bright pear-shaped guitar: two steel strings a course, the low courses an octave apart."""
    f = hz(midi + rng.normal(0, 0.012))
    dur = min(held + 0.7, 3.4)
    t60 = np.interp(midi, [57, 69, 81, 90], [4.6, 3.6, 2.5, 1.8])
    high = t60 * 0.30
    width = 0.00046 - 0.00026 * vel + rng.uniform(-3e-5, 3e-5)
    pick = rng.uniform(0.15, 0.20)
    one = _note(f, dur, t60, high, pick, width, 0.05, rng)
    parts = [(0, one), (0, _nail(rng, 0.03 + 0.03 * vel, 1200, 4200))]
    if double:
        lag = seconds(rng.uniform(0.004, 0.011) * (1.4 - 0.6 * vel))
        up = 12 if midi < 64 else 0
        two = _note(f * 2 ** ((up * 100 + rng.uniform(2.2, 4.6)) / 1200), dur, t60 * 0.9, high, pick, width, 0.05, rng)
        parts.append((lag, two * (0.42 if up else 0.8)))
    return _hold(_mix(*parts), held, 0.09) * vel ** 1.3 * np.interp(midi, [57, 74, 86], [1.0, 0.92, 0.8])


def guitar(midi, vel, held, rng, sing=1.0):
    """Nylon strings under the flesh of the finger; sing makes them ring longer."""
    f = hz(midi + rng.normal(0, 0.012))
    t60 = np.interp(midi, [40, 52, 64, 81], [4.2, 3.4, 2.6, 1.5]) * sing
    x = _note(f, min(held + 0.6, 3.2), t60, t60 * (0.10 if sing == 1 else 0.24), rng.uniform(0.22, 0.3), 0.0013 - 0.0006 * vel, 0.03, rng)
    return _hold(_mix((0, x), (0, _nail(rng, 0.03 * vel, 500, 2200))), held, 0.11) * vel ** 1.3


def upright(midi, vel, held, rng):
    """Upright bass, played with the side of the finger."""
    f = hz(midi + rng.normal(0, 0.02))
    x = _note(f, held + 0.4, np.interp(midi, [28, 45], [5.0, 3.6]), 0.16, rng.uniform(0.2, 0.26),
              0.0024 - 0.001 * vel, 0.03, rng)
    n = seconds(0.14)
    t = times(n)
    thump = 0.22 * np.sin(2 * np.pi * (62 * t + 0.9 * np.exp(-t / 0.02))) * np.exp(-t / 0.03)
    rub = _nail(rng, 0.05, 250, 1100, 0.012)
    return _hold(_mix((0, x), (0, fade(thump, 0.003)), (0, rub)), held, 0.07) * vel ** 1.2


def body(modes, seed, air=0.35, high=5200):
    """The answer of a wooden box: named resonances (Hz, seconds, gain), then many small ones."""
    rng = np.random.default_rng(seed)
    n = seconds(0.35)
    t = times(n)
    h = np.zeros(n)
    many = [(f * rng.uniform(0.97, 1.03), rng.uniform(0.006, 0.014), air * (900 / f) ** 0.35)
            for f in np.geomspace(620, high, 34)]
    for f, tau, gain in list(modes) + many:
        h += rng.choice([-1, 1]) * gain * 2 / (tau * FS) * np.sin(2 * np.pi * f * t) * np.exp(-t / tau)
    h[0] += 0.75
    return h


BODIES = {
    "guitarra": ([(142, 0.030, 0.9), (262, 0.020, 1.0), (395, 0.016, 0.9), (510, 0.012, 0.8)], 31, 0.40, 5600),
    "guitar": ([(101, 0.045, 1.1), (207, 0.022, 0.7), (288, 0.018, 0.8), (410, 0.014, 0.7)], 32, 0.30, 4200),
    "upright": ([(62, 0.05, 0.8), (104, 0.045, 1.3), (168, 0.03, 1.1), (232, 0.022, 0.9), (480, 0.012, 0.7)], 33, 0.35, 2600),
}


def through_body(x, name):
    """Put a loop through a body, wrapping round the end."""
    h = body(*BODIES[name])
    n = x.shape[-1]
    return fft.irfft(fft.rfft(x) * fft.rfft(h, n), n)


def with_body(x, name):
    h = body(*BODIES[name])
    m = fft.next_fast_len(len(x) + len(h))
    return fft.irfft(fft.rfft(x, m) * fft.rfft(h, m), m)[:len(x)]


def concertina(midi, vel, held, rng, attack=0.09, release=0.12, swell=0.22, beat=2.2):
    """Two steel reeds a few beats apart, pushed by a bellows that breathes."""
    n = seconds(held + release * 3)
    t = times(n)
    env = np.ones(n)
    a = seconds(attack * rng.uniform(0.85, 1.2))
    env[:a] = ease(a)
    k = seconds(held)
    env[k:] *= np.exp(-np.arange(n - k) / (release * FS * 0.5))
    push = env * (1 + swell * np.sin(np.pi * np.clip(t / max(held, 0.1), 0, 1)) + 0.035 * drift(rng, n, 5))
    push = np.maximum(push * vel, 0)
    f = hz(midi)
    bend = 2 ** ((-7 * np.exp(-t / 0.05) + 1.2 * drift(rng, n, 3)) / 1200)
    out = np.zeros(n)
    for shift, level in ((-beat / 2, 1.0), (beat / 2, 0.36)):
        phase = 2 * np.pi * np.cumsum(f * bend + shift * rng.uniform(0.85, 1.15)) / FS + rng.uniform(0, 6.28)
        for h in range(1, int(min(18, 5200 / f)) + 1):
            # A reed is full of odd partials; more air brings out the high ones.
            tone = h ** -1.05 * (0.72 if h % 2 == 0 else 1.0) / (1 + (h * f / 1900) ** 2.2)
            out += level * tone * push ** (1 + 0.09 * h) * np.sin(h * phase + rng.uniform(0, 6.28))
    air = band(rng.standard_normal(n), 500, 3200) * push * 0.009
    click = np.zeros(n)
    c = _nail(rng, 0.012, 700, 2600, 0.004)
    click[:len(c)] = c
    return fade(0.3 * out + air + click, 0.004, 0.02)


def whistle(notes, rng):
    """One breath of a wooden whistle. notes: (start, length, midi, vel, ornament), seconds from the
    start of the phrase. Ornaments: '' tongued, '-' slurred, 'cut', 'roll', 'slide'."""
    end = max(s + d for s, d, *_ in notes) + 0.12
    n = seconds(end)
    pitch = np.full(n, float(notes[0][2]))
    level = np.zeros(n)
    shake = np.zeros(n)
    chiff = np.zeros(n)
    for s, d, midi, vel, orn in notes:
        i, j = seconds(s), min(seconds(s + d), n)
        m = j - i
        pitch[i:] = midi
        u = np.arange(m) / m
        long = np.clip((d - 0.35) / 0.8, 0, 1)
        arch = vel * (0.86 + 0.14 * np.sin(np.pi * np.clip(u * 1.15, 0, 1)) - 0.16 * long * u ** 2)
        if orn == "-":
            arch[:min(m, seconds(0.05))] *= 0.82
        else:
            q = min(m, seconds(0.032))
            arch[:q] *= ease(q)
            chiff[i:i + seconds(0.045)] += vel * np.exp(-times(len(chiff[i:i + seconds(0.045)])) / 0.012)
            back = min(i, seconds(0.02))
            level[i - back:i] *= ease(back)[::-1]
        level[i:j] = arch
        level[j:] = 0
        if orn == "cut":
            g = seconds(0.045)
            pitch[i:i + g] = midi + 2
        elif orn == "roll":
            g = seconds(0.055)
            o = i + int(m * 0.42)
            pitch[o:o + g] = midi + 2
            pitch[o + 2 * g:o + 3 * g] = midi - 1
        elif orn == "slide":
            g = min(seconds(0.11), m)
            pitch[i:i + g] = midi - 1.3 * (1 - ease(g))
        late = np.clip((np.arange(m) / FS - 0.28) / 0.45, 0, 1)
        shake[i:j] = late * (0.4 + 0.6 * long)
    level = smooth(level, 0.022) * (1 + 0.03 * drift(rng, n, 7))
    pitch = smooth(pitch, 0.018)
    t = times(n)
    speed = 2 * np.pi * np.cumsum(4.9 + 0.35 * drift(rng, n, 1.5)) / FS
    wave = np.sin(speed) * smooth(shake, 0.1)
    cents = 9 * wave + 2.5 * drift(rng, n, 4) + 14 * (np.clip(level, 0, 1.2) - 0.75)
    phase = 2 * np.pi * np.cumsum(hz(pitch) * 2 ** (cents / 1200)) / FS
    level = np.maximum(level * (1 + 0.09 * wave), 0)
    out = np.sin(phase)
    for h, g in ((2, 0.17), (3, 0.085), (4, 0.022), (5, 0.010)):
        out += g * level ** (0.5 * (h - 1)) * np.sin(h * phase + 0.7 * h)
    out *= level
    # Breath sings along with the pipe: noise carried by the tone itself.
    hush = band(rng.standard_normal(n), high=190)
    hush /= hush.std()
    hush2 = band(rng.standard_normal(n), high=420)
    hush2 /= hush2.std()
    air = band(rng.standard_normal(n), 1400, 6000)
    air /= air.std()
    out += level * (0.030 * hush * np.sin(phase + 1) + 0.016 * hush2 * np.sin(2 * phase)) + 0.0075 * air * level ** 1.5
    out += smooth(chiff, 0.004) * (0.09 * hush2 * np.sin(2 * phase + 2) + 0.022 * air)
    return fade(out + 0 * t, 0.003, 0.03) * 0.5


def bars(midi, vel, rng, ring=1.0, hard=0.5):
    """Glockenspiel: steel bars under a felted mallet."""
    f = hz(midi)
    n = seconds(2.2 * ring)
    t = times(n)
    out = np.zeros(n)
    for ratio, tau, g in ((1, 0.62, 1.0), (1.0018, 0.5, 0.35), (2.756, 0.20, 0.30 * hard), (5.404, 0.07, 0.10 * hard),
                          (0.502, 0.05, 0.05)):
        if f * ratio < 7000:
            out += g * np.sin(2 * np.pi * f * ratio * t + rng.uniform(-0.4, 0.4)) * np.exp(-t / (tau * ring))
    knock = _nail(rng, 0.05 * hard, 900, 3600, 0.003)
    out[:len(knock)] += knock
    return fade(out, 0.0012, 0.25 * ring) * vel ** 1.2 * 0.5


def frame_drum(vel, rng, f=88.0):
    """A square hand drum with a seed or two inside, tapped with the fingertips."""
    n = seconds(0.75)
    t = times(n)
    out = np.zeros(n)
    fall = f * (t + 0.0035 * vel * (1 - np.exp(-t / 0.03)))
    for ratio, tau, g in ((1, 0.17, 1.0), (1.52, 0.10, 0.42), (2.06, 0.07, 0.3), (2.6, 0.045, 0.18), (3.4, 0.03, 0.12)):
        out += g * np.sin(2 * np.pi * ratio * fall + rng.uniform(-0.3, 0.3)) * np.exp(-t / tau)
    slap = band(rng.standard_normal(n), 300, 2400) * np.exp(-t / 0.010) * 0.35 * vel
    seeds = band(rng.standard_normal(n) * (rng.random(n) < 0.01) * 4, 2000, 6500) * np.exp(-t / 0.06) * 0.10
    return fade(out * 0.7 + slap + seeds, 0.0022, 0.15) * vel ** 1.2


def brush(vel, rng, tone=1.0):
    """The tap of a brush on a skin."""
    n = seconds(0.32)
    t = times(n)
    wires = band(rng.standard_normal(n), 700, 5200 * tone, 1) * (1 - np.exp(-t / 0.0022))
    wires *= 0.8 * np.exp(-t / 0.028) + 0.2 * np.exp(-t / 0.09)
    skin = 0.22 * np.sin(2 * np.pi * 186 * t) * np.exp(-t / 0.045)
    return fade(0.6 * wires + skin, 0.001, 0.05) * vel ** 1.3


def swish(vel, held, rng):
    """A brush drawn over the skin."""
    n = seconds(held)
    u = np.arange(n) / n
    env = np.sin(np.pi * u ** 0.75) ** 1.6
    x = band(rng.standard_normal(n), 900, 4600, 1) * (1 + 0.25 * drift(rng, n, 60))
    return fade(x * env, 0.01, 0.03) * vel * 0.3


def shaker(vel, rng, back=False):
    """Rice in a small box: many grains in one throw."""
    n = seconds(0.17)
    t = times(n)
    peak = 0.034 if not back else 0.045
    env = np.exp(-0.5 * ((t - peak) / (0.016 if not back else 0.022)) ** 2) + 0.12 * np.exp(-t / 0.05)
    grains = rng.standard_normal(n) * (rng.random(n) < 0.12 * env + 0.004) * 2.6
    x = band(grains, 2600, 6200, 1) + 0.5 * band(grains, 3600, 4700)
    return fade(x * (0.5 + 0.5 * env), 0.003, 0.03) * vel ** 1.2


def bubble(f, rise, tau, rng):
    """Air under water: a tone that climbs while it dies."""
    n = seconds(min(tau * 7, 0.6))
    t = times(n)
    return fade(np.sin(2 * np.pi * f * (t + rise * t * t / tau * 0.07)) * np.exp(-t / tau), 0.0015, tau)


def level_of(x):
    return 20 * np.log10(np.sqrt(np.mean(x ** 2)) + 1e-12)


__all__ = [n for n in dir() if not n.startswith("_") and n not in ("np", "fft", "lfilter", "db")]
