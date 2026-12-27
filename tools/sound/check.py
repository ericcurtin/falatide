# SPDX-License-Identifier: Apache-2.0
"""Measures finished sounds and draws them: python3 tools/sound/check.py [in=DIR] [pictures=DIR]."""
import os
import sys

import numpy as np
from PIL import Image, ImageDraw

import tune
from dsp import FS, hz, loudest, loudness_over_time, lufs, read_sound, true_peak

LOOPS = ["ambience-grey", "ambience-life", "fountain", *tune.STEMS]


def spectrum(x, size=4096, hop=1024):
    """Power of each frame and frequency."""
    y = np.pad(x, size // 2)
    w = np.hanning(size)
    s = np.arange(0, len(y) - size + 1, hop)
    return np.array([np.abs(np.fft.rfft(y[i:i + size] * w)) ** 2 for i in s]).T / (w.sum() / 2) ** 2


def seam(x):
    """How the join differs from the rest of the loop. 1 is ordinary, above about 3 could be heard.

    First the step from the last sample to the first against the usual step nearby; then the energy above
    2 kHz in the 10 ms across the join against the 99th of 100 such windows in the whole loop."""
    n = int(.01 * FS)
    near = np.concatenate([x[-20 * n:], x[:20 * n]])
    step = abs(x[0] - x[-1]) / (np.abs(np.diff(near)).std() + np.abs(np.diff(near)).mean() + 1e-9)
    f = np.fft.rfftfreq(n, 1 / FS) > 2000
    w = np.hanning(n)
    e = [(np.abs(np.fft.rfft(x[i:i + n] * w)) ** 2)[f].sum() for i in range(n, len(x) - 2 * n, n)]
    middle = (np.abs(np.fft.rfft(near[20 * n - n // 2:20 * n - n // 2 + n] * w)) ** 2)[f].sum()
    return step, middle / (np.quantile(e, .99) + 1e-15)


def picture(path, x, name):
    """Loudness above, spectrogram below, 60 Hz to 16 kHz, 80 dB deep."""
    mono = x.mean(axis=0)
    p = 10 * np.log10(spectrum(mono, 4096 if len(mono) > 4 * FS else 2048, max(16, len(mono) // 1400)) + 1e-12)
    rows = np.geomspace(60, 16000, 420)[::-1]
    k = np.clip((rows * 2 * (len(p) - 1) / FS).astype(int), 1, len(p) - 2)
    v = np.clip((p[k] - (p.max() - 80)) / 80, 0, 1)
    rgb = np.stack([np.clip(v * 2 - .5, 0, 1), np.clip(v * 2 - 1, 0, 1) + .25 * v, np.clip(.75 - abs(v - .4) * 1.6, 0, 1) * (v > .01)], -1)
    body = Image.fromarray((np.clip(rgb, 0, 1) * 255).astype(np.uint8)).resize((1400, 420))
    im = Image.new("RGB", (1460, 560), "white")
    im.paste(body, (50, 130))
    d = ImageDraw.Draw(im)
    d.text((50, 4), f"{name}   {x.shape[1] / FS:.3f} s   {lufs(x):.1f} LUFS   peak {true_peak(x):.1f} dB", fill="black")
    for f in (100, 200, 500, 1000, 2000, 5000, 8000):
        y = 130 + 420 * np.log(16000 / f) / np.log(16000 / 60)
        d.line([(44, y), (50, y)], fill="black")
        d.text((8, y - 6), str(f), fill="black")
    line = loudness_over_time(x, min(.4, x.shape[1] / FS / 4), x.shape[1] / FS / 500)
    top = line.max()
    points = [(50 + 1400 * i / max(1, len(line) - 1), 24 + min(100, (top - v) * 3)) for i, v in enumerate(line)]
    d.line(points, fill=(30, 90, 160), width=2)
    for g in (0, 10, 20, 30):
        d.text((14, 18 + g * 3), f"{top - g:.0f}", fill="black")
    im.save(path)


def bands(x):
    """Third-octave bands from 60 Hz to 10 kHz by frames of 23 ms."""
    p = spectrum(x)
    f = np.fft.rfftfreq(4096, 1 / FS)
    edges = 60 * 2 ** (np.arange(0, 23) / 3)
    return np.array([p[(f >= a) & (f < b)].sum(axis=0) for a, b in zip(edges, edges[1:])]) + 1e-14


def masking(stems):
    """Part of each player's sound that stands out of the others by more than -6 dB, where it matters."""
    b = {n: bands(x.mean(axis=0)) for n, x in stems.items()}
    total = sum(b.values())
    for n, own in b.items():
        heard = own > (total - own) * 10 ** -.6
        print(f"  {n}: {100 * (own * heard).sum() / own.sum():3.0f} % of its energy is heard among all five,"
              f" strongest near {60 * 2 ** ((own.sum(axis=1).argmax() + .5) / 3):.0f} Hz")


def tuning(x, notes, name):
    """Cents between what is written and what sounds."""
    off = []
    for start, long, midi in notes:
        i = int(start + .10 * FS)
        n = int(min(long * tune.BEAT - .12 * FS, .7 * FS))
        s = np.abs(np.fft.rfft(np.roll(x, -i)[:n] * np.hanning(n), 1 << 18))
        f = np.fft.rfftfreq(1 << 18, 1 / FS)
        near = (f > hz(midi - .7)) & (f < hz(midi + .7))
        off.append(1200 * np.log2(f[near][s[near].argmax()] / hz(midi)))
    off = np.array(off)
    print(f"  {name}: {len(off)} notes, middle {np.median(off):+.1f} cents, nine in ten within {np.quantile(abs(off), .9):.1f}")


def main():
    args = dict(a.split("=", 1) for a in sys.argv[1:])
    here = os.path.dirname(os.path.abspath(__file__))
    folder = args.get("in", os.path.join(here, "../../generated/sound"))
    pictures = args.get("pictures")
    sounds = {f[:-4]: read_sound(os.path.join(folder, f)) for f in sorted(os.listdir(folder)) if f.endswith(".ogg")}
    if pictures:
        os.makedirs(pictures, exist_ok=True)
    print("name             samples ch   LUFS  max.4s   peak  above 8k  centre   join: step  noise")
    for n, x in sounds.items():
        p = spectrum(x.mean(axis=0)).sum(axis=1)
        f = np.fft.rfftfreq(4096, 1 / FS)
        line = f"{n:15} {x.shape[1]:8} {len(x):2} {lufs(x):6.1f} {loudest(x):7.1f} {true_peak(x):6.1f}" \
               f" {10 * np.log10(p[f > 8000].sum() / p.sum() + 1e-12):6.1f} dB {(p * f).sum() / p.sum():6.0f}"
        if n in LOOPS:
            line += "        %5.2f  %5.2f" % seam(x.mean(axis=0))
        print(line)
        if pictures:
            picture(os.path.join(pictures, n + ".png"), x, n)
    stems = {n: sounds[n] for n in tune.STEMS if n in sounds}
    if len(stems) == 5:
        print("lengths", {x.shape[1] for x in stems.values()}, "wanted", tune.LENGTH)
        for i in range(1, 6):
            mix = sum(np.broadcast_to(x, (2, x.shape[1])) for x in list(stems.values())[:i])
            print(f"  first {i}: {lufs(mix):6.1f} LUFS, peak {true_peak(mix):5.1f} dB")
            if pictures:
                picture(os.path.join(pictures, f"first-{i}.png"), mix, f"first {i}")
        masking(stems)
        notes = [(tune.at(b, t), l, tune.n(m)) for b, bar in tune.MELODY.items() for t, l, m, _ in bar if l >= 1]
        tuning(stems["music-5"].mean(axis=0), notes, "melody")
        notes = [(tune.at(b + 1, t), l, tune.n(m)) for b, bar in enumerate(tune.BASS) for t, l, m in bar if l >= 2]
        tuning(stems["music-2"].mean(axis=0), notes, "bass")
    print("bytes", sum(os.path.getsize(os.path.join(folder, n + ".ogg")) for n in sounds))


if __name__ == "__main__":
    main()
