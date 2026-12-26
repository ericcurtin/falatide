# SPDX-License-Identifier: Apache-2.0
"""Buffers, filters, room, loudness and files. Sounds are float arrays at 44.1 kHz, about -1..1."""
import os
import subprocess
import wave

import numpy as np
from scipy import fft
from scipy.signal import butter, lfilter, sosfilt

FS = 44100


def hz(midi):
    return 440.0 * 2 ** ((midi - 69) / 12)


def db(x):
    return 10 ** (x / 20)


def seconds(t):
    return int(round(t * FS))


def times(n):
    return np.arange(n) / FS


def ease(n):
    """A smooth rise from 0 to 1 over n samples."""
    return 0.5 - 0.5 * np.cos(np.pi * (np.arange(n) + 0.5) / max(n, 1))


def fade(x, rise=0.002, fall=0.02):
    """Start and end in silence."""
    x = np.array(x, float)
    a, b = min(seconds(rise), len(x)), min(seconds(fall), len(x))
    x[:a] *= ease(a)
    x[len(x) - b:] *= ease(b)[::-1]
    return x


def band(x, low=None, high=None, order=2):
    if low and high:
        sos = butter(order, [low, high], "bandpass", fs=FS, output="sos")
    elif low:
        sos = butter(order, low, "highpass", fs=FS, output="sos")
    else:
        sos = butter(order, high, "lowpass", fs=FS, output="sos")
    return sosfilt(sos, x)


def smooth(x, t):
    """Average over a Hann window of t seconds, without delay."""
    n = max(3, seconds(t) | 1)
    w = np.hanning(n + 2)[1:-1]
    pad = np.concatenate([np.full(n // 2, x[0]), x, np.full(n // 2, x[-1])])
    m = fft.next_fast_len(len(pad) + n)
    return fft.irfft(fft.rfft(pad, m) * fft.rfft(w / w.sum(), m), m)[n - 1:n - 1 + len(x)]


def drift(rng, n, rate, circular=False):
    """Slow random movement around 0, spread about 1, changing `rate` times a second."""
    k = max(4, int(round(n / FS * rate)))
    p = rng.standard_normal(k)
    if circular:
        x = np.arange(n) * k / n
        i = x.astype(int)
        f = 0.5 - 0.5 * np.cos(np.pi * (x - i))
        return p[i % k] * (1 - f) + p[(i + 1) % k] * f
    return np.interp(np.linspace(0, k - 1, n), np.arange(k), p)


def shape(x, curve):
    """Filter a loop by a gain that depends on frequency; the end flows into the start."""
    n = x.shape[-1]
    f = fft.rfftfreq(n, 1 / FS)
    return fft.irfft(fft.rfft(x) * curve(np.maximum(f, 1e-3)), n)


def low_cut(f0, slope=2):
    return lambda f: 1 / np.sqrt(1 + (f0 / f) ** (2 * slope))


def high_cut(f0, slope=2):
    return lambda f: 1 / np.sqrt(1 + (f / f0) ** (2 * slope))


def bell(f0, gain_db, octaves):
    return lambda f: db(gain_db * np.exp(-0.5 * (np.log2(f / f0) / octaves) ** 2))


def curves(*parts):
    def total(f):
        g = np.ones_like(f)
        for p in parts:
            g = g * p(f)
        return g
    return total


def wrap_noise(rng, n, curve):
    """Noise of a given colour that loops without a seam, spread 1."""
    f = np.maximum(fft.rfftfreq(n, 1 / FS), 1e-3)
    s = curve(f) * np.exp(2j * np.pi * rng.random(len(f)))
    s[0] = 0
    x = fft.irfft(s, n)
    return x / x.std()


class Loop:
    """A stereo or mono loop: what rings past the end comes back at the start."""

    def __init__(self, n, channels=2):
        self.n = n
        self.x = np.zeros((channels, n))

    def put(self, sound, start, gain=1.0, pan=0.0):
        """pan runs from -1 (left) to 1 (right)."""
        a = (pan + 1) * np.pi / 4
        sides = [1.0] if len(self.x) == 1 else [np.cos(a) * 2 ** 0.25, np.sin(a) * 2 ** 0.25]
        i, done = int(start) % self.n, 0
        while done < len(sound):
            m = min(self.n - i, len(sound) - done)
            for c, g in enumerate(sides):
                self.x[c, i:i + m] += sound[done:done + m] * gain * g
            i, done = 0, done + m


def room(seed=7, length=1.6, low=1.15, high=0.45, gap=0.011):
    """The answer of a small tiled room with an open door: early echoes, then a soft tail."""
    rng = np.random.default_rng(seed)
    n = seconds(length)
    t = times(n)
    out = np.zeros((2, n))
    edges = [90, 250, 600, 1400, 3000, 6000, 11000]
    for c in range(2):
        for i, (a, b) in enumerate(zip(edges, edges[1:])):
            t60 = low + (high - low) * i / (len(edges) - 2)
            level = [0.5, 0.9, 1.0, 0.8, 0.5, 0.22][i]
            out[c] += level * band(rng.standard_normal(n), a, b) * 10 ** (-3 * t / t60)
        out[c] *= np.clip((t - gap) / 0.03, 0, 1) ** 0.7
        out[c] /= np.sqrt((out[c] ** 2).sum())
        for _ in range(9):
            d = gap + 0.055 * rng.random() ** 1.3
            k = seconds(d)
            out[c][k:k + 24] += 0.25 * rng.choice([-1, 1]) * np.exp(-d * 28) * np.hanning(24) / 3
    return out


def in_room(x, send, answer=None):
    """Add the room to a loop, wrapping round the end."""
    answer = room() if answer is None else answer
    n = x.shape[-1]
    wet = np.zeros_like(x)
    source = x.mean(axis=0)
    for c in range(len(x)):
        h = np.zeros(n)
        h[:answer.shape[1]] = answer[c]
        # A little of the near side stays on its side.
        wet[c] = fft.irfft(fft.rfft(0.6 * source + 0.4 * x[c]) * fft.rfft(h), n)
    return x + send * wet


def tail_room(x, send, seed=7, **kind):
    """Add a room to one short mono sound; the result keeps its length."""
    h = room(seed, **kind)[0]
    m = fft.next_fast_len(len(x) + len(h))
    return x + send * fft.irfft(fft.rfft(x, m) * fft.rfft(h, m), m)[:len(x)]


def _weighted(x):
    """The K curve of ITU-R BS.1770."""
    def biquad(b, a):
        return lambda y: lfilter(np.array(b) / a[0], np.array(a) / a[0], y)
    k, q, g = np.tan(np.pi * 1681.974 / FS), 0.7071752, 10 ** (3.99984 / 20)
    v = g ** 0.4996667
    s1 = biquad([g + v * k / q + k * k, 2 * (k * k - g), g - v * k / q + k * k],
                [1 + k / q + k * k, 2 * (k * k - 1), 1 - k / q + k * k])
    k, q = np.tan(np.pi * 38.13547 / FS), 0.5003270
    s2 = biquad([1, -2, 1], [1 + k / q + k * k, 2 * (k * k - 1), 1 - k / q + k * k])
    s2n = 1 + k / q + k * k
    return s2(s1(x)) * s2n


def _powers(x, window, hop):
    x = np.atleast_2d(x)
    n = seconds(window)
    if x.shape[1] < n:
        x = np.pad(x, ((0, 0), (0, n - x.shape[1])))
    c = np.cumsum(np.pad((_weighted(x) ** 2).sum(axis=0), (1, 0)))
    s = np.arange(0, x.shape[1] - n + 1, seconds(hop))
    return (c[s + n] - c[s]) / n


def lufs(x):
    """Integrated loudness with both gates. One channel counts once."""
    p = _powers(x, 0.4, 0.1)
    p = p[p > 10 ** ((-70 + 0.691) / 10)]
    if not len(p):
        return -120.0
    p = p[p > p.mean() * 0.1]
    return -0.691 + 10 * np.log10(p.mean())


def loudest(x, window=0.4):
    return -0.691 + 10 * np.log10(_powers(x, window, 0.01).max() + 1e-12)


def loudness_over_time(x, window=0.4, hop=0.1):
    return -0.691 + 10 * np.log10(_powers(x, window, hop) + 1e-12)


def true_peak(x):
    """Peak in dB between the samples too."""
    x = np.atleast_2d(x)
    best = 0.0
    for c in x:
        m = len(c) * 4
        s = np.zeros(m // 2 + 1, complex)
        r = fft.rfft(c)
        s[:len(r)] = r
        best = max(best, np.abs(fft.irfft(s, m) * 4).max())
    return 20 * np.log10(best + 1e-12)


def write_wav(path, x):
    x = np.atleast_2d(x)
    dither = np.random.default_rng(1).triangular(-1, 0, 1, x.shape)
    with wave.open(path, "wb") as w:
        w.setnchannels(len(x))
        w.setsampwidth(2)
        w.setframerate(FS)
        w.writeframes(np.clip(np.round(x.T * 32767 + dither.T), -32768, 32767).astype("<i2").tobytes())


def read_sound(path):
    """Decode a file to an array of channels by samples."""
    n = subprocess.run(["ffprobe", "-v", "error", "-show_entries", "stream=channels", "-of", "csv=p=0", path],
                       check=True, capture_output=True, text=True).stdout
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", path, "-f", "f32le", "-"], check=True, capture_output=True)
    return np.frombuffer(raw.stdout, "<f4").reshape(-1, int(n)).T.astype(float)


def write_ogg(path, x, quality=3.0, most=None):
    """Ogg Vorbis at this quality, or at the best one that stays within `most` bytes."""
    x = np.atleast_2d(x)
    raw = x.T.astype("<f4").tobytes()

    def encode(q):
        # Below 0 the encoder takes a wanted rate instead.
        rate = (48 + 16 * q, 64 + 19 * q)[len(x) - 1]
        how = ["-q:a", f"{q:.2f}"] if q >= 0 else ["-b:a", f"{rate:.1f}k"]
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(FS), "-ac", str(len(x)), "-i", "-",
                        "-map_metadata", "-1", "-fflags", "+bitexact", "-flags:a", "+bitexact",
                        "-c:a", "libvorbis", *how, path], input=raw, check=True)
        return os.path.getsize(path)

    if not most or encode(quality) <= most:
        if not most:
            encode(quality)
        return quality
    # Files grow in a jump at 0, so look on the better side first.
    low, high = (0.0, quality) if quality > 0 and encode(0.0) <= most else (-1.0, min(quality, 0.0))
    while high - low > 0.15:
        middle = (low + high) / 2
        low, high = (middle, high) if encode(middle) <= most else (low, middle)
    encode(low)
    return low
