"""E2: trainable beatbox triggers on the AVP dataset (CC BY 4.0), "Personal"
subset: 28 people, each with their own kick / snare / closed hat / open hat.

Per person: train on the first n takes of each sound in which something was
detected (a training screen would ask again after a take it did not hear),
test on that person's later isolated takes (same session, as TRG-6 asks) and
on their improvisation. Every decision is causal: an onset is detected from
the signal, and the classifier sees audio only up to L ms after the detection.

Scored by the spec's rule. Each labelled take owns a window of time (see
triggers.take_windows). Correct: exactly one detection in it, classified as the
right sound. Missed: no detection. Wrong: anything else, including more than
one detection.

Measures TRG-6 (accuracy), LAT-1 (latency), TRG-7 (hits close together)."""
import sys, os, json, glob
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from triggers import *

root = sys.argv[1]
people = sorted(glob.glob(os.path.join(root, "Personal", "Participant_*")), key=lambda p: int(p.split("_")[-1]))
LS = [0, 5, 10, 20, 40, 80]
NTRAIN = [3, 5, 12]
res = {(n, L): [] for n in NTRAIN for L in LS}
three = {(n, L): [] for n in NTRAIN for L in LS}     # kick / snare / closed hat only
improv = {(n, L): [] for n in NTRAIN for L in LS}
delay = []                                # first detection minus label, every isolated take with a detection
n_det = {0: 0, 1: 0, 2: 0}                # isolated takes with 0, 1, 2+ detections
GAPS = [100, 150, 250, 10 ** 9]
ioi = [[0, 0] for _ in GAPS]              # detected, total, per gap bin
rejection = []                            # (distance, correct?) for single-detection test takes at n=5, L=10
test_takes_per_sound = []

for p in people:
    pid = os.path.basename(p).split("_")[-1]
    data = {}
    for c in CLASSES:
        base = os.path.join(p, f"P{pid}_{FILES[c]}_Personal")
        x = load(base + ".wav"); ann = [a for a in load_ann(base + ".csv") if a[1] == c]
        data[c] = (x, ann)
    # noise floor from the quiet parts of the whole file: stands in for the calibration step (SET-3)
    noise = np.median([np.percentile(envelope(x), 10) for x, _ in data.values()])
    thr, _typ = person_threshold(data, noise)
    iso = {}
    for c in CLASSES:
        x, ann = data[c]
        on, e = detect(x, thr)
        wins = take_windows(ann, len(x) / SR)
        hits = [fired(on, w) for w in wins]
        iso[c] = (x, ann, on, wins, hits)
        for (t, _), h in zip(ann, hits):
            n_det[min(len(h), 2)] += 1
            if h:
                delay.append((on[h[0]] / SR - t) * 1000)
    ix = load(os.path.join(p, f"P{pid}_Improvisation_Personal.wav"))
    iann = [a for a in load_ann(os.path.join(p, f"P{pid}_Improvisation_Personal.csv")) if a[1] in CLASSES]
    ion, ie = detect(ix, thr)
    iwins = take_windows(iann, len(ix) / SR); ihits = [fired(ion, w) for w in iwins]
    iowned = set(i for h in ihits for i in h)
    for n in NTRAIN:
        split = {}
        for c in CLASSES:                # index of the take after the n-th one that was heard
            heard = [i for i, h in enumerate(iso[c][4]) if h]
            split[c] = heard[n - 1] + 1 if len(heard) >= n else None
        if any(v is None for v in split.values()):
            continue
        if n == 5:
            test_takes_per_sound += [len(iso[c][1]) - split[c] for c in CLASSES]
        for L in LS:
            X, y = [], []
            for c in CLASSES:
                x, ann, on, wins, hits = iso[c]
                for h in [h for h in hits[:split[c]] if h]:
                    X.append(features(x, on[h[0]], L)); y.append(c)
            X = np.array(X)
            m = Model(X, y)
            keep = [i for i, c in enumerate(y) if c != "hho"]
            m3 = Model(X[keep], [y[i] for i in keep])
            r4 = dict(pid=pid, tot=0, cor=0, wrong=0, miss=0, extra=0, secs=0.0)
            r3 = dict(pid=pid, tot=0, cor=0, wrong=0, miss=0, extra=0, secs=0.0)
            for c in CLASSES:
                x, ann, on, wins, hits = iso[c]
                k = split[c]
                if k >= len(ann):
                    continue
                t0 = wins[k][0]; owned = set(i for h in hits[k:] for i in h)
                for r in (r4, r3) if c != "hho" else (r4,):
                    r["secs"] += len(x) / SR - t0
                    r["extra"] += sum(1 for i, s in enumerate(on) if s / SR >= t0 and i not in owned)
                for h in hits[k:]:
                    for r, mod in ((r4, m), (r3, m3)) if c != "hho" else ((r4, m),):
                        r["tot"] += 1
                        if not h:
                            r["miss"] += 1
                        elif len(h) > 1:
                            r["wrong"] += 1
                        else:
                            pred, dmin = mod.predict(features(x, on[h[0]], L))
                            r["cor"] += pred == c; r["wrong"] += pred != c
                            if mod is m and n == 5 and L == 10:
                                rejection.append((dmin, pred == c))
            res[(n, L)].append(r4); three[(n, L)].append(r3)
            ri = dict(pid=pid, tot=len(iann), cor=0, wrong=0, miss=0,
                      extra=sum(1 for i in range(len(ion)) if i not in iowned), secs=len(ix) / SR)
            for (t, lab), h in zip(iann, ihits):
                if not h:
                    ri["miss"] += 1
                elif len(h) > 1:
                    ri["wrong"] += 1
                else:
                    pred, _ = m.predict(features(ix, ion[h[0]], L))
                    ri["cor"] += pred == lab; ri["wrong"] += pred != lab
            improv[(n, L)].append(ri)
    # TRG-7: real fast sequences. Is a labelled hit detected at all, by the gap since the previous labelled hit?
    for q in range(1, len(iann)):
        gap = (iann[q][0] - iann[q - 1][0]) * 1000
        b_ = next(i for i, lim in enumerate(GAPS) if gap < lim)
        ioi[b_][1] += 1; ioi[b_][0] += bool(ihits[q])
    print("participant", pid, "done", file=sys.stderr, flush=True)


def agg(rows):
    tot = sum(r["tot"] for r in rows)
    pc = [100 * r["cor"] / r["tot"] for r in rows]; pm = [100 * r["miss"] / r["tot"] for r in rows]
    return dict(people=len(rows), takes=tot,
                correct_pct=round(100 * sum(r["cor"] for r in rows) / tot, 1),
                wrong_pct=round(100 * sum(r["wrong"] for r in rows) / tot, 1),
                missed_pct=round(100 * sum(r["miss"] for r in rows) / tot, 1),
                extra_per_min=round(60 * sum(r["extra"] for r in rows) / sum(r["secs"] for r in rows), 2),
                people_meeting_90_correct_5_missed=sum(1 for c, m_ in zip(pc, pm) if c >= 90 and m_ <= 5),
                correct_pct_worst_median_best=[round(float(np.min(pc)), 1), round(float(np.median(pc)), 1), round(float(np.max(pc)), 1)])


da = np.array(delay); tk = sum(n_det.values())
out = dict(
    isolated_takes=dict(total=tk, no_detection_pct=round(100 * n_det[0] / tk, 1), one_detection_pct=round(100 * n_det[1] / tk, 1),
                        more_than_one_detection_pct=round(100 * n_det[2] / tk, 1)),
    first_detection_minus_dataset_label_ms=dict(n=len(da), median=round(float(np.median(da)), 2), p5=round(float(np.percentile(da, 5)), 2),
                                                 p95=round(float(np.percentile(da, 95)), 2), over_15ms_pct=round(100 * float(np.mean(da > 15)), 1)),
    test_takes_per_sound_at_5_training_takes=dict(median=float(np.median(test_takes_per_sound)), min=int(np.min(test_takes_per_sound)),
                                                  sounds_with_40_or_more=int(np.sum(np.array(test_takes_per_sound) >= 40)), sounds=len(test_takes_per_sound)),
    isolated_same_session={f"train={n} listen_ms={L}": agg(res[(n, L)]) for n in NTRAIN for L in LS},
    three_sounds_only={f"train={n} listen_ms={L}": agg(three[(n, L)]) for n in NTRAIN for L in LS},
    improvisation={f"train={n} listen_ms={L}": agg(improv[(n, L)]) for n in (5, 12) for L in LS},
    detection_by_gap_since_previous_hit_ms={("under_%d" % lim if lim < 10 ** 8 else "250_and_over"): dict(hits=v[1], detected_pct=round(100 * v[0] / max(v[1], 1), 1)) for lim, v in zip(GAPS, ioi)},
)
r = np.array(rejection)
out["rejection_n5_L10"] = {f"reject_if_distance_over_{q}": dict(
    single_detection_test_takes_rejected_pct=round(100 * float(np.mean(r[:, 0] > q)), 1)) for q in (1.5, 2.0, 2.5, 3.0)}
print(json.dumps(out, indent=1))
