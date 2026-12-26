# SPDX-License-Identifier: Apache-2.0
"""How the puppets move: every clip is a short script of numbers that change with time."""

import math

import numpy as np

from parts import ARM, SHOULDER
from puppet import *  # noqa: F403

FPS = 30


class Actor:
    """Turns a few numbers for each moment into a pose: hands and feet are led, the rest follows."""

    def __init__(self, rig, person):
        self.rig, self.person, self.prop = rig, person, person.carries
        self.rest_hand = {}
        for s, side in ((1, '.L'), (-1, '.R')):
            d = ARM * np.array([s, 1, 1])
            self.rest_hand[side] = np.stack([unit(np.cross(d, unit([-s * 0.766, -0.643, 0]))), d, unit([-s * 0.766, -0.643, 0])], axis=1)

    def stand(self):
        """The quiet pose every clip starts from and comes back to."""
        v = dict(
            lift=np.array([0.012, -0.007, 0.0]), hips=np.array([3.0, -4, 2.5]), spine=np.array([-4.0, 2, -3.0]), chest=np.array([1.0, 2, -1.5]),
            neck=np.array([1.0, 0, 1.0]), head=np.array([-2.0, 1, 4.0]),
            shrug_l=0.0, shrug_r=0.0,
            hand_l=np.array([0.212, 0.442, 0.040]), hand_r=np.array([-0.166, 0.428, 0.040]),
            pole_l=np.array([0.5, 0, -1.0]), pole_r=np.array([-0.5, 0, -1.0]),
            finger_l=np.array([0.12, -1, 0.14]), palm_l=np.array([-1.0, -0.12, 0.0]),
            finger_r=np.array([-0.10, -1, 0.22]), palm_r=np.array([1.0, -0.1, -0.25]),
            foot_l=np.array([0.060, 0.052, -0.010]), foot_r=np.array([-0.066, 0.052, 0.016]),
            toe_l=np.array([0, 14.0, 0]), toe_r=np.array([0, 4.0, 0]),
            near_l=0.0, near_r=0.0)
        v.update({k: np.array(x, float) for k, x in self.person.stand.items()})
        return v

    def lift(self, v):
        return v['lift'] * self.person.leg

    def hand(self, q, s, near):
        """The goal of a hand, given for a child of 1.2 m, for this person: led by the shoulder or by the head."""
        m = np.array([s, 1, 1.0])
        by_arm = self.person.shoulder * m + (q - SHOULDER * m) * self.person.reach
        return mix(by_arm, self.person.skullward(q), near) if near else by_arm

    def ankle(self, q, turned, s):
        """Rolls the foot on heel or toes, which stay where they are."""
        who = self.person
        base = np.array([q[0] * np.interp(0.1, who.WIDE, who.wide), who.heights[1] + (q[1] - 0.052) * who.leg, q[2] * who.leg])
        pivot = np.array([0, -0.0510, -who.heel]) if turned[0] < 0 else np.array([0, -0.0505, who.toes])
        return base + qmat(quat([0, 1, 0], turned[1])) @ (pivot - qmat(turn(x=turned[0])) @ pivot) * who.foot

    def pose(self, v):
        rig, p = self.rig, {}
        lift = self.lift(v)
        for n in ('hips', 'spine', 'chest', 'neck', 'head'):
            p[n] = turn(*v[n])
        p['shoulder.L'], p['shoulder.R'] = turn(z=v['shrug_l']), turn(z=-v['shrug_r'])
        place, spin = rig.world(p, lift)
        i = rig.names.index('chest')
        c = qmat(spin[i])
        for side, k, s in (('.L', '_l', 1), ('.R', '_r', -1)):
            goal = place[i] + c @ (self.hand(v['hand' + k], s, v['near' + k]) - rig.rest[i])
            f, n = c @ unit(v['finger' + k]), c @ unit(v['palm' + k])
            n = unit(n - f * np.dot(n, f))
            want = np.stack([unit(np.cross(f, n)), f, n], axis=1)
            rig.limb(p, lift, 'upperarm' + side, 'lowerarm' + side, 'hand' + side, goal, c @ unit(v['pole' + k]),
                     matq(want @ self.rest_hand[side].T), 0.55)
            t = turn(*v['toe' + k])
            rig.limb(p, lift, 'upperleg' + side, 'lowerleg' + side, 'foot' + side, self.ankle(v['foot' + k], v['toe' + k], s), qmat(quat([0, 1, 0], v['toe' + k][1] * 0.8)) @ np.array([0, 0, 1.0]), t)
        return p

    def film(self, seconds, script, loop):
        """Plays `script(t)` through springs for hair and prop."""
        n = int(round(seconds * FPS))
        hair, drop, frames = Spring(110, 9), Spring(75, 5), []
        last, known = None, {}
        for i in range(-2 * n if loop else -FPS, n + 1):
            t = (i % n if loop else max(i, 0)) / FPS
            key = i % n if loop else max(i, 0)
            if key not in known:
                v = script(t)
                p = self.pose(v)
                known[key] = v, p, self.rig.world(p, self.lift(v))
            v, p, (place, spin) = known[key]
            h, g = self.rig.names.index('head'), self.rig.names.index('hand.L')
            here = np.array([place[h], place[g]])
            move = np.zeros((2, 3)) if last is None else (here - last) * FPS
            last = here
            # Moving things lag behind; what hangs stays upright.
            lag = hair.step(np.concatenate([move[0], spin[h][:3] * 2]), 1 / FPS)
            swing = drop.step(move[1], 1 / FPS)
            if i >= 0:
                p = dict(p)
                head_turn = spin[h]
                loose = qmul(turn(x=np.clip(lag[2] * 55, -30, 30), z=np.clip(-lag[0] * 55, -30, 30)), turn())
                up = np.clip(lag[1] * 45, -38, 38)
                for side, s in (('.L', 1), ('.R', -1)):
                    back = slerp(np.array([0, 0, 0, 1.0]), qinv(head_turn), 0.45)
                    p['hair' + side] = qmul(qmul(back, loose), turn(z=-s * up))
                if self.prop:
                    hang = turn(x=np.clip(swing[2] * 50, -40, 40), z=np.clip(-swing[0] * 50, -40, 40))
                    p['prop'] = qmul(qinv(spin[g]), hang)
                right = spin[self.rig.names.index('hand.R')]
                p['item'] = qinv(right)
                frames.append((p, self.lift(v)))
        if loop:
            frames[-1] = frames[0]
        return frames


def wave_of(t, seconds, times=1, shift=0.0):
    return math.sin(2 * math.pi * (t / seconds * times + shift))


def alive(v, t, seconds, much=1.0):
    """Breath and small shifts of weight, whole times within `seconds`."""
    breaths = round(seconds / 3)
    b = wave_of(t, seconds, breaths)
    late = wave_of(t, seconds, breaths, -0.10)
    sway = wave_of(t, seconds, 1) * much
    v['lift'] = v['lift'] + np.array([0.011 * sway, 0.0022 * b - 0.002 * abs(sway), 0.0])
    v['hips'] = v['hips'] + np.array([0, 1.5 * sway, 1.6 * sway])
    v['spine'] = v['spine'] + np.array([-1.0 * b, 0, -1.8 * sway])
    v['chest'] = v['chest'] + np.array([-1.3 * b, -1.0 * sway, -1.4 * sway])
    v['head'] = v['head'] + np.array([1.6 * late, 0, 1.2 * wave_of(t, seconds, 1, -0.12) * much])
    v['shrug_l'] += 2.2 * late
    v['shrug_r'] += 2.2 * late
    for k in ('hand_l', 'hand_r'):
        v[k] = v[k] + np.array([0, 0.004 * late, 0.003 * wave_of(t, seconds, 1, -0.2)])
    return v


def idle(a):
    def script(t):
        v = alive(a.stand(), t, 6)
        v['head'] = v['head'] + keys([(0, (0, 0, 0)), (1.2, (1, 3, 2)), (2.2, (-2, -9, -4)), (3.6, (-1, -8, -5)), (4.5, (2, 5, 3)), (5.4, (0, 2, 1))], t, 6)
        v['neck'] = v['neck'] + v['head'] * 0.3
        v['head'] = v['head'] * 0.8
        r = keys([(0, 0), (2.6, 0), (3.3, 1), (3.7, 0.55), (4.1, 1), (4.9, 0)], t, 6)
        v['hand_r'] = v['hand_r'] + np.array([0.012, 0.012, 0.024]) * r
        return v
    return a.film(6, script, True)


def talk(a):
    def script(t):
        v = alive(a.stand(), t, 4, 0.8)
        k = lambda table, late=0.0: keys(table, t - late, 4)
        v['head'] = v['head'] + k([(0, (0, 0, 0)), (0.45, (6, 2, 3)), (0.9, (-3, 4, 5)), (1.5, (4, -5, -2)), (2.1, (-4, -7, -5)), (2.6, (6, -2, -3)), (3.2, (-1, 5, 3)), (3.6, (3, 3, 2))])
        v['neck'] = v['neck'] + v['head'] * 0.3
        v['head'] = v['head'] * 0.8
        v['chest'] = v['chest'] + k([(0, (0, 0, 0)), (0.6, (2, 4, 1)), (1.4, (-1, -4, -1)), (2.2, (0, -7, -2)), (2.8, (3, -2, 0)), (3.4, (0, 3, 1))], 0.0)
        v['hand_r'] = k([(0, (-0.165, 0.530, 0.120)), (0.45, (-0.150, 0.585, 0.155)), (0.75, (-0.155, 0.545, 0.160)), (1.15, (-0.205, 0.590, 0.140)), (1.55, (-0.235, 0.560, 0.120)),
                         (2.0, (-0.165, 0.610, 0.150)), (2.35, (-0.150, 0.560, 0.165)), (2.75, (-0.160, 0.600, 0.155)), (3.3, (-0.190, 0.545, 0.130))], 0.05)
        v['finger_r'] = k([(0, (-0.1, 0.35, 1)), (0.45, (0.2, 0.9, 0.9)), (0.75, (0.2, 0.3, 1)), (1.15, (-0.5, 0.6, 0.8)), (1.55, (-0.9, 0.2, 0.7)), (2.0, (0.1, 1.0, 0.6)), (2.35, (0.2, 0.4, 1)),
                           (2.75, (0.0, 0.9, 0.7)), (3.3, (-0.4, 0.2, 1))], 0.12)
        v['palm_r'] = k([(0, (0.7, 0.7, 0)), (0.45, (0.9, 0.2, 0.3)), (1.15, (0.5, 0.8, 0.3)), (1.55, (0.3, 1.0, 0.3)), (2.0, (0.9, 0.1, 0.4)), (2.75, (0.8, 0.5, 0.2)), (3.3, (0.5, 0.9, 0.1))], 0.12)
        v['pole_r'] = np.array([-0.8, -0.8, -0.5])
        v['hand_l'] = v['hand_l'] + k([(0, (0, 0, 0)), (0.7, (0.008, 0.018, 0.02)), (1.4, (0.0, 0.0, 0.0)), (2.4, (0.012, 0.022, 0.012)), (3.2, (0, 0, 0))])
        return v
    return a.film(4, script, True)


def wave(a):
    def script(t):
        v = a.stand()
        k = lambda table, late=0.0: keys(table, t - late)
        on = k([(0, 0), (0.12, -0.06), (0.55, 1.06), (0.7, 1), (1.95, 1), (2.45, 0), (2.7, 0)])
        flap = math.sin((t - 0.55) * 2 * math.pi * 2.3) * float(ramp(t, 0.45, 0.65) * (1 - ramp(t, 1.8, 2.0)))
        late = math.sin((t - 0.61) * 2 * math.pi * 2.3) * float(ramp(t, 0.5, 0.7) * (1 - ramp(t, 1.8, 2.05)))
        up = np.array([-0.268 - 0.028 * flap, 0.790 - 0.006 * abs(flap), 0.085])
        via = np.array([-0.31, 0.60, 0.13])
        b = float(np.clip(on, -0.1, 1.1))
        v['hand_r'] = v['hand_r'] * (1 - b) ** 2 + via * 2 * b * (1 - b) + up * b * b if 0 <= b <= 1 else mix(v['hand_r'], up, b)
        v['finger_r'] = mix(v['finger_r'], np.array([-0.16 - 0.55 * late, 1, 0.05]), np.clip(b, 0, 1))
        v['palm_r'] = mix(v['palm_r'], np.array([0.05, 0, 1.0]), ramp(b, 0.1, 0.8))
        v['pole_r'] = mix(v['pole_r'], np.array([-0.8, -0.8, -0.35]), np.clip(b * 1.5, 0, 1))
        v['shrug_r'] = 9 * b
        v['spine'] = v['spine'] + np.array([0, 0, 3.0]) * b + np.array([0, 0, 0.8]) * flap
        v['chest'] = v['chest'] + np.array([-2, -5, 3.0]) * b + np.array([0, 0, 0.8]) * flap
        v['lift'] = v['lift'] + np.array([0.012 * b, 0.006 * b, 0]) + np.array([0, 0.003, 0]) * abs(flap)
        h = k([(0, 0), (0.15, 0.3), (0.65, 1), (1.9, 1), (2.55, 0)], 0.06)
        v['neck'] = v['neck'] + np.array([-1.0, 2, -3.0]) * h
        v['head'] = v['head'] + np.array([-3.0, 3, -9.0 + 1.5 * late]) * h
        v['hand_l'] = v['hand_l'] + np.array([0.014, 0.01, 0.0]) * h
        return v
    return a.film(2.7, script, False)


def cheer(a):
    def script(t):
        v = a.stand()
        k = lambda table, late=0.0: keys(table, t - late)
        off, land = 0.46, 0.94
        air = 0.0
        if off < t < land:
            f = (t - off) / (land - off)
            air = 4 * f * (1 - f) * 0.17
        low = k([(0, 0), (0.30, 1), (0.40, 0.5), (off, -0.15), (land, 0.0), (1.06, 0.95), (1.30, 0.05), (1.45, 0.12), (1.65, 0), (2.4, 0)])
        calm = 1 - k([(0, 0), (0.3, 1), (1.7, 1), (2.3, 0)])
        v['lift'] = v['lift'] * np.array([calm, 1, 1]) + np.array([0, -0.062 * low + air + 0.006 * (off < t < land), -0.012 * low])
        v['hips'] = v['hips'] * calm + np.array([13 * low, 0, 0])
        v['spine'] = v['spine'] * calm + np.array([10 * low, 0, 0])
        v['chest'] = v['chest'] * calm + np.array([8 * low - 7 * k([(0, 0), (0.35, 0), (0.55, 1), (1.7, 0.8), (2.2, 0)]), 0, 0])
        v['neck'] = v['neck'] * calm + np.array([-8 * low, 0, 0])
        v['head'] = v['head'] * calm + np.array([-11 * k([(0, 0), (0.3, -0.5), (0.6, 1), (0.98, 0.7), (1.1, -0.2), (1.35, 0.8), (1.8, 0.6), (2.3, 0)], 0.04), 0, 5 * k([(0, 0), (1.2, 0), (1.5, 1), (1.8, -0.6), (2.2, 0)])])
        arms = k([(0, 0), (0.28, -0.35), (0.52, 1.05), (0.70, 1), (1.0, 0.82), (1.12, 0.9), (1.3, 1.02), (1.7, 1), (2.25, 0), (2.4, 0)])
        pump = k([(0, 0), (1.1, 0), (1.28, 1), (1.42, -0.4), (1.56, 0.8), (1.72, 0)])
        for s, q in ((1, '_l'), (-1, '_r')):
            up = np.array([s * 0.292, 0.800 + 0.022 * pump, 0.065])
            via = np.array([s * 0.36, 0.60, 0.10])
            back = np.array([s * 0.185, 0.470, -0.075])
            h = v['hand' + q]
            if arms < 0:
                v['hand' + q] = mix(h, back, -arms / 0.35)
            else:
                b = min(arms, 1.0)
                v['hand' + q] = h * (1 - b) ** 2 + via * 2 * b * (1 - b) + up * b * b + np.array([0, 0.05, 0]) * (arms - b)
            b = float(np.clip(arms, 0, 1))
            v['finger' + q] = mix(v['finger' + q], np.array([s * 0.55, 1, 0.05]), b)
            v['palm' + q] = mix(v['palm' + q], np.array([-s * 0.35, 0, 1.0]), ramp(b, 0.05, 0.7))
            v['pole' + q] = mix(v['pole' + q], np.array([s * 0.9, -0.5, -0.2]), np.clip(b * 2, 0, 1))
            v['shrug' + q] = 12 * b
            f = v['foot' + q].copy()
            tuck = float(np.clip(air / 0.17, 0, 1))
            tip = k([(0, 0), (0.38, 0), (off, 1), (0.60, 0.9), (0.86, 0.15), (land, 0.0), (2.4, 0)])
            tilt = 24 * tip
            f += np.array([0, air * 0.95 + 0.012 * tuck, -0.030 * tuck])
            v['foot' + q] = f
            v['toe' + q] = v['toe' + q] + np.array([tilt, 0, 0])
        return v
    return a.film(2.4, script, False)


def hold(seconds, enter=0.6, leave=0.6, over=0.06):
    """Goes to 1 with a small wind-up and overshoot, stays, and comes back."""
    return [(0, 0), (0.14, -over), (enter, 1 + over), (enter + 0.22, 1), (seconds - leave - 0.15, 1), (seconds - 0.12, 0), (seconds, 0)]


def lead_hand(v, q, on, up, via, finger, palm, pole):
    """Leads a hand on an arc from the quiet pose to a place."""
    b = float(np.clip(on, 0, 1))
    h = v['hand' + q]
    v['hand' + q] = h * (1 - b) ** 2 + np.asarray(via) * 2 * b * (1 - b) + np.asarray(up) * b * b + (np.asarray(up) - h) * (on - b)
    v['finger' + q] = mix(v['finger' + q], np.asarray(finger, float), ramp(b, 0.15, 1))
    v['palm' + q] = mix(v['palm' + q], np.asarray(palm, float), ramp(b, 0.1, 0.85))
    v['pole' + q] = mix(v['pole' + q], np.asarray(pole, float), min(b * 1.6, 1))


def think(a):
    """A hand at the chin, the eyes would go up; tips the fingers twice."""
    def script(t):
        v = alive(a.stand(), t, 4, 0.5)
        on, late = keys(hold(4), t), keys(hold(4, 0.75, 0.5), t - 0.08)
        tap = keys([(0, 0), (1.5, 0), (1.62, 1), (1.76, 0), (1.90, 1), (2.06, 0), (4, 0)], t)
        lead_hand(v, '_r', on, (-0.072, 0.694 + 0.004 * tap, 0.176), (-0.22, 0.54, 0.22), (0.16, 1, 0.02 + 0.22 * tap), (0.55, 0.1, -1.0), (-0.7, -1, 0.1))
        v['near_r'] = float(np.clip(on, 0, 1))
        v['hand_l'] = v['hand_l'] + np.array([-0.006, 0.020, 0.030]) * late
        v['shrug_r'] += 5 * on
        v['spine'] = v['spine'] + np.array([-2, 3, 2.5]) * on
        v['chest'] = v['chest'] + np.array([1, 4, 2.0]) * on
        look = keys([(0, 0), (0.7, 1), (2.2, 1), (2.8, -0.6), (3.3, -0.4), (3.8, 0)], t, None)
        v['neck'] = v['neck'] + np.array([-1.0, 3 * look, 2]) * late
        v['head'] = v['head'] + np.array([-5.0, 8 * look, -8 * look]) * late
        v['lift'] = v['lift'] + np.array([0.006, 0, 0]) * on
        return v
    return a.film(4, script, False)


def listen(a):
    """Leans over and holds a hand behind the ear."""
    def script(t):
        v = alive(a.stand(), t, 2.6, 0.4)
        on, late = keys(hold(2.6, 0.5, 0.5), t), keys(hold(2.6, 0.65, 0.42), t - 0.07)
        nod = keys([(0, 0), (1.15, 0), (1.35, 1), (1.58, 0), (1.76, 0.7), (1.98, 0), (2.6, 0)], t)
        lead_hand(v, '_r', on, (-0.262, 0.822, 0.030), (-0.34, 0.60, 0.13), (0.10, 1, -0.02), (0.55, 0, 0.9), (-1, -0.5, -0.1))
        v['near_r'] = float(np.clip(on, 0, 1))
        v['shrug_r'] += 13 * on
        v['hips'] = v['hips'] + np.array([4, 0, -2]) * on
        v['lift'] = v['lift'] + np.array([-0.020, -0.004, 0]) * on
        v['spine'] = v['spine'] + np.array([4, 5, 4]) * on
        v['chest'] = v['chest'] + np.array([3, 6, 3]) * on
        v['neck'] = v['neck'] + np.array([2, 5, 0]) * late
        v['head'] = v['head'] + np.array([1 + 4 * nod, 9, -11]) * late
        v['hand_l'] = v['hand_l'] + np.array([0.022, 0.016, -0.02]) * late
        return v
    return a.film(2.6, script, False)


def give(a):
    """Hands a thing forward on the open hand, waits, and takes the hand back."""
    def script(t):
        v = alive(a.stand(), t, 3, 0.3)
        on = keys([(0, 0), (0.22, 0.30), (0.42, 0.24), (0.80, 1.05), (1.0, 1), (1.95, 1), (2.15, 0.96), (2.85, 0), (3, 0)], t)
        near_ = keys([(0, 0), (0.22, 0.6), (0.42, 1), (0.75, 0), (3, 0)], t)
        late = keys([(0, 0), (0.35, -0.25), (0.90, 1), (2.0, 1), (2.8, 0), (3, 0)], t)
        dip = keys([(0, 0), (0.95, 0), (1.12, 1), (1.32, 0), (3, 0)], t)
        lead_hand(v, '_r', on, (-0.075, 0.612 - 0.008 * dip, 0.228), (-0.185, 0.47, 0.10), (0.12, 0.10, 1), (0.05, 1, -0.05), (-0.8, -1, -0.2))
        v['hand_r'] = v['hand_r'] + np.array([0.0, 0.035, -0.02]) * near_
        v['hips'] = v['hips'] + np.array([5, 3, 0]) * late
        v['lift'] = v['lift'] + np.array([-0.010, -0.004, 0.012]) * late
        v['spine'] = v['spine'] + np.array([5, 5, 0]) * late
        v['chest'] = v['chest'] + np.array([4, 6, 1]) * late
        v['neck'] = v['neck'] + np.array([-3, -4, 0]) * late
        v['head'] = v['head'] + np.array([-6 + 6 * dip + 7 * near_, -6, 5]) * keys([(0, 0), (1.0, 1), (2.1, 1), (2.8, 0), (3, 0)], t) + np.array([6, -4, 0]) * near_
        v['hand_l'] = v['hand_l'] + np.array([0.010, 0.010, -0.035]) * late
        return v
    return a.film(3, script, False)


def sad(a):
    """Everything sinks, one long sigh, then up again."""
    def script(t):
        v = alive(a.stand(), t, 4, 0.4)
        on = keys([(0, 0), (0.35, -0.10), (1.1, 1), (3.1, 1), (3.85, 0), (4, 0)], t)
        late = keys([(0, 0), (0.45, -0.12), (1.35, 1), (3.15, 1), (3.9, 0), (4, 0)], t)
        sigh = keys([(0, 0), (1.5, 0), (1.95, 1), (2.6, -0.25), (3.0, 0), (4, 0)], t)
        v['lift'] = v['lift'] + np.array([0, -0.016 + 0.006 * sigh, -0.006]) * on
        v['hips'] = v['hips'] + np.array([-3, 0, 0]) * on
        v['spine'] = v['spine'] + np.array([10 - 4 * sigh, 0, 1]) * on
        v['chest'] = v['chest'] + np.array([9 - 6 * sigh, 0, 1]) * on
        v['shrug_l'] += (-5 + 12 * sigh) * on
        v['shrug_r'] += (-5 + 12 * sigh) * on
        v['neck'] = v['neck'] + np.array([7, 0, 0]) * late
        v['head'] = v['head'] + np.array([13 - 4 * sigh, 6 * keys([(0, 0), (1.6, 0), (2.2, -1), (2.9, 1), (3.9, 0), (4, 0)], t), 3]) * late
        for q, s in (('_l', 1), ('_r', -1)):
            v['hand' + q] = v['hand' + q] + np.array([-0.012 * s, -0.006 + 0.010 * sigh, 0.034]) * on
            v['finger' + q] = v['finger' + q] + np.array([0, 0, -0.10]) * on
        v['toe_r'] = v['toe_r'] + np.array([0, 12, 0]) * 0
        return v
    return a.film(4, script, False)


def point(a, s):
    """Shows to the puppet's own left (1) or right (-1), looks there and back at the player."""
    across = s > 0 and a.prop

    def script(t):
        v = alive(a.stand(), t, 2.6, 0.3)
        q = '_r' if across or s < 0 else '_l'
        on, late = keys(hold(2.6, 0.48, 0.55, 0.10), t), keys(hold(2.6, 0.62, 0.45, 0.04), t - 0.05)
        jab = keys([(0, 0), (1.05, 0), (1.18, -1), (1.34, 0.6), (1.5, 0), (2.6, 0)], t)
        look = keys([(0, 0), (0.32, 1), (1.05, 1), (1.4, 0.05), (1.9, 0.05), (2.5, 0), (2.6, 0)], t)
        if across:
            lead_hand(v, q, on, (0.075 + 0.014 * jab, 0.640, 0.185), (-0.17, 0.58, 0.24), (1, 0.12, 0.05), (0.05, 0.25, -1), (-0.5, -1, 0.5))
        else:
            lead_hand(v, q, on, (s * (0.318 + 0.012 * jab), 0.705, 0.090), (s * 0.24, 0.56, 0.24), (s * 1, 0.12, 0.22), (0.1 * s, -0.75, 0.6), (s * 0.3, -1, -0.5))
        other = '_l' if q == '_r' else '_r'
        v['hand' + other] = v['hand' + other] + np.array([0.0, 0.010, -0.018]) * late
        v['lift'] = v['lift'] + np.array([s * 0.014, 0.002, 0]) * on
        v['hips'] = v['hips'] + np.array([0, 5 * s, -1.5 * s]) * on
        v['spine'] = v['spine'] + np.array([-1, 6 * s, -2 * s]) * on
        v['chest'] = v['chest'] + np.array([-1, 8 * s, -2 * s]) * on
        v['shrug' + q] += 7 * on
        v['neck'] = v['neck'] + np.array([0, 12 * s, 0]) * look - np.array([0, 5 * s, 0]) * (late - look)
        v['head'] = v['head'] + np.array([-2, 20 * s, 2 * s]) * look - np.array([0, 8 * s, 0]) * (late - look) + np.array([5, 0, 0]) * abs(jab)
        return v
    return a.film(2.6, script, False)


def take(a):
    """Reaches out, takes a thing, draws it to the chest and looks at it with a nod of thanks. The hand is out at 0.75."""
    def script(t):
        v = alive(a.stand(), t, 2.4, 0.3)
        k = lambda table, late=0.0: keys([(0, 0), *table, (2.4, 0)], t - late)
        on = k([(0.12, -0.05), (0.62, 1.05), (0.80, 1), (1.85, 1), (2.32, 0)])
        near_ = k([(0.80, 0), (1.18, 1.05), (1.35, 1), (1.85, 0.9), (2.25, 0)])
        lead_hand(v, '_r', on, mix(np.array([-0.060, 0.618, 0.236]), np.array([-0.058, 0.585, 0.150]), near_), (-0.20, 0.50, 0.14), (0.16, 0.12, 1),
                  mix(np.array([0.10, 1, -0.05]), np.array([0.45, 1, -0.30]), near_), (-0.8, -1, -0.2))
        out = k([(0.66, 1), (0.85, 1), (1.25, -0.15), (1.5, 0)], 0.03)
        thanks = k([(1.20, 0), (1.42, 1), (1.66, 0)])
        v['hips'] = v['hips'] + np.array([6, 4, 0]) * out
        v['lift'] = v['lift'] + np.array([-0.008, -0.004, 0.014]) * out
        v['spine'] = v['spine'] + np.array([6, 6, 0]) * out
        v['chest'] = v['chest'] + np.array([5, 7, 1]) * out
        v['shrug_r'] += 5 * out + 3 * near_
        v['neck'] = v['neck'] + np.array([-3 * out + 5 * near_ + 4 * thanks, -5 * out, 0])
        v['head'] = v['head'] + np.array([-5 * out + 7 * near_ + 9 * thanks, -6 * out - 7 * near_, 5 * near_])
        v['hand_l'] = v['hand_l'] + np.array([0.012, 0.012, -0.03]) * out
        return v
    return a.film(2.4, script, False)


def laugh(a):
    """The head goes back, a hand to the belly, and everything shakes, less and less."""
    def script(t):
        v = alive(a.stand(), t, 2.4, 0.3)
        k = lambda table, late=0.0: keys([(0, 0), *table, (2.4, 0)], t - late)
        on = k([(0.12, -0.12), (0.42, 1.08), (0.60, 1), (1.75, 1), (2.30, 0)])
        back = k([(0.14, -0.5), (0.42, 1), (0.95, 0.9), (1.25, -0.55), (1.60, -0.35), (1.95, 0.25), (2.3, 0)], 0.03)
        much = k([(0.34, 0), (0.46, 1), (1.15, 0.95), (1.70, 0.5), (2.05, 0)])
        beat = math.sin(2 * math.pi * 4.6 * (t - 0.36)) * much
        late = math.sin(2 * math.pi * 4.6 * (t - 0.41)) * much
        lead_hand(v, '_r', on, (-0.050, 0.500 + 0.006 * late, 0.158), (-0.235, 0.48, 0.16), (1, 0.05, 0.10), (0.10, 0.05, -1), (-1, -0.45, 0.1))
        v['shrug_l'] += 7 * on + 5 * beat
        v['shrug_r'] += 7 * on + 5 * beat
        v['lift'] = v['lift'] + np.array([0, -0.006 * on + 0.005 * beat, -0.008 * back])
        v['hips'] = v['hips'] + np.array([-2 * back, 0, 0])
        v['spine'] = v['spine'] + np.array([-4.5 * back - 1.5 * beat, 0, 2 * on])
        v['chest'] = v['chest'] + np.array([-4.5 * back - 2.2 * beat, 0, 2 * on])
        v['neck'] = v['neck'] + np.array([-3 * back + 1.5 * late, 0, 3 * on])
        v['head'] = v['head'] + np.array([-6 * back + 3.5 * late, 4 * on, 7 * on])
        v['hand_l'] = v['hand_l'] + np.array([0.020 * on, 0.014 * on + 0.006 * late, 0.016 * on])
        return v
    return a.film(2.4, script, False)


def sorry(a):
    """A hand on the heart, a small bow with the head aside, then a look up from below."""
    def script(t):
        v = alive(a.stand(), t, 2.4, 0.3)
        k = lambda table, late=0.0: keys([(0, 0), *table, (2.4, 0)], t - late)
        on = k([(0.12, -0.05), (0.52, 1.04), (0.72, 1), (1.80, 1), (2.30, 0)])
        bow = k([(0.14, -0.08), (0.72, 1), (1.20, 1), (1.60, 0.45), (1.85, 0.45), (2.3, 0)], 0.03)
        up = k([(1.15, 0), (1.55, 1), (1.85, 1), (2.25, 0)], 0.03)
        lead_hand(v, '_r', on, (0.012, 0.622, 0.142), (-0.21, 0.52, 0.18), (1, 0.42, 0.05), (0.12, -0.10, -1), (-1, -0.7, 0.0))
        v['shrug_l'] += 8 * on
        v['shrug_r'] += 8 * on
        v['hips'] = v['hips'] + np.array([5, 0, 0]) * bow
        v['lift'] = v['lift'] + np.array([0, -0.006, -0.006]) * bow
        v['spine'] = v['spine'] + np.array([7, 0, 0]) * bow
        v['chest'] = v['chest'] + np.array([5, 0, -1]) * bow
        v['neck'] = v['neck'] + np.array([8 * bow - 7 * up, 0, -3 * on])
        v['head'] = v['head'] + np.array([13 * bow - 12 * up, -3 * on, -11 * on])
        v['hand_l'] = v['hand_l'] + np.array([-0.010, 0.004, 0.022]) * bow
        return v
    return a.film(2.4, script, False)


def nod(a):
    """Yes: once with all the head, once more lightly."""
    def script(t):
        v = alive(a.stand(), t, 1.3, 0.2)
        k = lambda table, late=0.0: keys([(0, 0), *table, (1.3, 0)], t - late)
        down = k([(0.13, -0.40), (0.34, 1), (0.56, -0.22), (0.78, 0.66), (1.00, -0.06), (1.18, 0)])
        late = k([(0.17, -0.35), (0.40, 1), (0.63, -0.1), (0.85, 0.6), (1.10, 0)])
        v['spine'] = v['spine'] + np.array([2.0, 0, 0]) * late
        v['chest'] = v['chest'] + np.array([3.5, 0, 0]) * late
        v['lift'] = v['lift'] + np.array([0, -0.003, 0]) * late
        v['neck'] = v['neck'] + np.array([8, 0, 0]) * down
        v['head'] = v['head'] + np.array([17, 0, 0]) * down
        for q in ('hand_l', 'hand_r'):
            v[q] = v[q] + np.array([0, -0.003, 0.004]) * late
        return v
    return a.film(1.3, script, False)


def shake_head(a):
    """No: the head goes left, right and left again, and the shoulders answer a little."""
    def script(t):
        v = alive(a.stand(), t, 1.5, 0.2)
        k = lambda table, late=0.0: keys([(0, 0), *table, (1.5, 0)], t - late)
        turned = k([(0.24, 1), (0.54, -1), (0.84, 0.80), (1.10, -0.32), (1.32, 0)])
        late = k([(0.30, 1), (0.60, -1), (0.90, 0.80), (1.16, -0.3), (1.38, 0)])
        on = k([(0.25, 1), (1.05, 1), (1.40, 0)])
        v['chest'] = v['chest'] + np.array([-1 * on, -3.5 * late, 0])
        v['spine'] = v['spine'] + np.array([-1 * on, -1.5 * late, 0])
        v['neck'] = v['neck'] + np.array([2 * on, 9 * turned, 0])
        v['head'] = v['head'] + np.array([3 * on, 21 * turned, -2.5 * late])
        v['shrug_l'] += 3 * on
        v['shrug_r'] += 3 * on
        for q, s in (('hand_l', 1), ('hand_r', -1)):
            v[q] = v[q] + np.array([0.008 * s * on, 0.006 * on, 0.004 * s * late])
        return v
    return a.film(1.5, script, False)


STEP, PACE = 28 / FPS, 0.42


def walk(a):
    """In place: the ground goes back at PACE metres a second."""
    stance = 0.60
    way = PACE * STEP * stance

    def step(u):
        """Ankle height and place, and tilt of the foot, u from 0 to 1 beginning when the heel comes down."""
        def on_ground(u):
            ground = way / 2 - way * u / stance
            tilt = float(keys([(0, -17), (0.10, 0), (0.36, 0), (0.60, 30)], u))
            return np.array([0, 0.052, ground]), tilt
        if u <= stance:
            return on_ground(u)
        (p0, a0), (p1, a1) = on_ground(stance), on_ground(0)
        f = (u - stance) / (1 - stance)
        # Leaves with the speed of the ground, swings through, comes down with it.
        back = -PACE * STEP * (1 - stance)
        z = (p0[2] * (2 * f ** 3 - 3 * f ** 2 + 1) + back * (f ** 3 - 2 * f ** 2 + f) + p1[2] * (3 * f ** 2 - 2 * f ** 3) + back * (f ** 3 - f ** 2))
        y = 0.052 + 0.034 * math.sin(math.pi * f) ** 1.2 * (1 - 0.3 * f)
        return np.array([0, y, z]), float(keys([(0, a0), (0.20, 27), (0.62, -4), (1, a1)], f))

    def script(t):
        v = a.stand()
        u = (t / STEP) % 1
        w = lambda shift, times=1: math.sin(2 * math.pi * (u * times + shift))
        for q, s, shift in (('_l', 1, 0.0), ('_r', -1, 0.5)):
            p, tilt = step((u + shift) % 1)
            v['foot' + q] = np.array([s * 0.046, 0, 0]) + p
            v['toe' + q] = np.array([tilt, s * 7.0, 0])
        # The left heel comes down at u = 0: the hips are low just after, high when the leg is upright.
        v['lift'] = np.array([0.013 * w(-0.05), -0.016 - 0.010 * w(0.13, 2), 0.004 * w(0.3, 2)])
        v['hips'] = np.array([3.0, 7 * w(-0.25) * -1, 2.8 * w(0.0)])
        v['spine'] = np.array([1.5 + 1.0 * w(0.05, 2), 5 * w(-0.25), -2.2 * w(-0.03)])
        v['chest'] = np.array([1.0 + 1.2 * w(0.0, 2), 7 * w(-0.27), -2.0 * w(-0.05)])
        v['neck'] = np.array([-1.5 - 1.2 * w(-0.04, 2), -3 * w(-0.27), 0.4 * w(-0.1)])
        v['head'] = np.array([-3.0 - 1.8 * w(-0.10, 2), -3 * w(-0.30), 2.4 * w(-0.10)])
        v['shrug_l'] = v['shrug_r'] = 1.5 + 1.8 * w(-0.05, 2)
        for q, s, shift, much in (('_l', 1, 0.0, 0.45 if a.prop else 1.0), ('_r', -1, 0.5, 1.0)):
            swing = -math.cos(2 * math.pi * (u + shift - 0.04)) * much
            lag = -math.cos(2 * math.pi * (u + shift - 0.13)) * much
            v['hand' + q] = np.array([s * ((0.212 if a.prop and s > 0 else 0.180) - 0.012 * swing), 0.442 + 0.030 * max(swing, 0) + 0.012 * max(-swing, 0), 0.026 + 0.105 * swing])
            v['finger' + q] = np.array([s * 0.10, -1, 0.18 + 0.55 * lag])
        return v
    return a.film(STEP, script, True)


CLIPS = {'idle': idle, 'talk': talk, 'wave': wave, 'cheer': cheer, 'think': think, 'sad': sad, 'listen': listen, 'give': give,
         'point-left': lambda a: point(a, 1), 'point-right': lambda a: point(a, -1), 'walk': walk,
         'take': take, 'laugh': laugh, 'sorry': sorry, 'nod': nod, 'shake-head': shake_head}


def clips(a):
    return dict(zip(CLIPS, many(lambda name: CLIPS[name](a), list(CLIPS))))
