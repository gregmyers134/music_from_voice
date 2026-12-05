"""Note scoring shared by the real-singing experiments.

rule "spec": the spec's wording, read literally. A labelled note is correct
when exactly one detected note starts between the labelled start and the
labelled end, it has the labelled pitch, and it starts within 100 ms.
rule "slack": the same, but a detected start may come up to 50 ms BEFORE the
label and the last 20 ms of the labelled note are ignored. Human-placed labels
are uncertain by tens of milliseconds; this shows how much that matters.

Octave errors are counted separately from the correct/incorrect classes: a
labelled note has one when ANY detected note starting inside it has the right
note name in the wrong octave."""
import numpy as np

POST = 0.10


def score(labels, det, rule="spec", post=POST):
    """labels: (start, end, midi_int). det: [t_on, midi, t_off]."""
    on = np.array([d[0] for d in det]) if det else np.zeros(0)
    r = dict(n=0, correct=0, missing=0, split=0, wrong=0, late=0, octave=0)
    lat = []
    for s, e, q in labels:
        r["n"] += 1
        if rule == "spec":
            idx = np.nonzero((on >= s) & (on < e))[0]
        else:
            idx = np.nonzero((on >= s - 0.05) & (on < max(e - 0.02, s + post)))[0]
        inside = np.nonzero((on >= s) & (on < e))[0]
        r["octave"] += any(det[i][1] != q and (det[i][1] - q) % 12 == 0 for i in inside)
        if len(idx) == 0:
            r["missing"] += 1
        elif len(idx) > 1:
            r["split"] += 1
        elif det[idx[0]][1] != q:
            r["wrong"] += 1
        elif det[idx[0]][0] > s + post:
            r["late"] += 1
        else:
            r["correct"] += 1; lat.append((det[idx[0]][0] - s) * 1000)
    return r, lat


def pct(r):
    return {k: round(100 * r[k] / r["n"], 1) for k in ("correct", "split", "missing", "wrong", "late", "octave")}
