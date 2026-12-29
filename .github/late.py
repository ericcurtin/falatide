#!/usr/bin/env python3
"""late.py LOG : each late picture after the mist: scene, second, length, and what the game says about it"""
import re, sys
s = [re.sub(r'\x1b\[[0-9;]*m', '', l.rstrip()) for l in open(sys.argv[1], errors='replace')]
gone, whys, rows, counts, n = False, {}, [], [], 0
for l in s:
    if ' pictures start: ' in l: gone = True
    m = re.search(r'why, at ([\d.]+) s: (.*)', l)
    if m: whys[float(m[1])] = m[2]
    m = re.search(r'late (\w+): ([\d.]+) ms at ([\d.]+) s', l)
    if m and gone: rows.append((float(m[3]), float(m[2]), m[1]))
    m = re.search(r'pace (\w+): (\d+) frames.*?(\d+) over 33.4', l)
    if m: counts.append(f'{m[1]} {m[2]}/{m[3]}')
print(f'{len(rows)} late after the mist, longest {max([r[1] for r in rows], default=0)} ms; pictures/late by 20 s: {", ".join(counts)}')
used = set()
for at, ms, scene in rows:
    near = min((w for w in whys if w not in used and abs(w - at) < 0.3), key=lambda w: abs(w - at), default=None)
    if near is not None: used.add(near)
    print(f'{scene}\t{at:.2f} s\t{ms:.1f} ms\t{whys.get(near, "")}')
