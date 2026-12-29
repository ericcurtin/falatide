# SPDX-License-Identifier: Apache-2.0
"""Makes every sound: python3 tools/sound/make.py [out=DIR] [only=NAME,NAME] [wav=DIR]."""
import os
os.environ.setdefault("OMP_NUM_THREADS", "1")
import sys
from multiprocessing import Pool

import numpy as np

import ambience
import effects
import tune
from dsp import db, loudest, lufs, true_peak, write_ogg, write_wav

# Loudness over the whole loop in LUFS as heard from two speakers, chosen so that the five together come out near -17.
MUSIC = {"music-1": -22.5, "music-2": -24.5, "music-3": -27.5, "music-4": -26.0, "music-5": -22.5}
AMBIENCE = {"ambience-grey": (ambience.grey, -30.0), "ambience-life": (ambience.life, -29.0)}
# The loudest 0.4 s of a short sound.
SHORT = {"button": -27.0, "wrong": -23.0, "lamp-on": -24.0, "bottle-sink": -23.0, "wave-of-colour": -20.5, "finish": -17.5,
         "tram-bell": -21.0, "school-bell": -21.0, "tower-bell": -20.0, "till": -21.0, "tile": -21.0, "fountain": -24.0,
         "gramophone": -23.0}
MOST = 349_000
PEAK = -1.5


def make(job):
    name, out, wav = job
    most, quality = None, 4.0
    if name in MUSIC:
        x = tune.even_out(tune.stem(name))
        x = x * db(MUSIC[name] - lufs(np.broadcast_to(x, (2, x.shape[1]))))
        most, quality = MOST, 8.0
    elif name in AMBIENCE:
        play, level = AMBIENCE[name]
        x = play()
        x = x * db(level - lufs(x))
        quality = 2.0
    else:
        x = effects.EFFECTS[name](np.random.default_rng(sum(map(ord, name))))
        x = x * db(SHORT.get(name, -20.0) - loudest(x))
        # Nothing of a horn needs more.
        quality = 1.0 if name == "gramophone" else quality
    over = true_peak(x) - PEAK
    if over > 0:
        x = x * db(-over)
    path = os.path.join(out, name + ".ogg")
    quality = write_ogg(path, x, quality, most)
    if wav:
        write_wav(os.path.join(wav, name + ".wav"), x)
    return f"{name:15} {np.atleast_2d(x).shape[1] / 44100:7.3f} s  {lufs(x):6.1f} LUFS  peak {true_peak(x):5.1f}" \
           f"  q {quality:4.1f}  {os.path.getsize(path) / 1000:6.1f} kB{'  turned down %.1f dB' % over if over > 0 else ''}"


def main():
    args = dict(a.split("=", 1) for a in sys.argv[1:])
    here = os.path.dirname(os.path.abspath(__file__))
    out = args.get("out", os.path.join(here, "../../generated/sound"))
    wav = args.get("wav")
    for d in filter(None, (out, wav)):
        os.makedirs(d, exist_ok=True)
    names = args["only"].split(",") if "only" in args else [*MUSIC, *AMBIENCE, *effects.EFFECTS]
    with Pool(8) as pool:
        for line in pool.imap(make, [(n, out, wav) for n in names]):
            print(line, flush=True)


if __name__ == "__main__":
    main()
