"""E2: trainable beatbox triggers on the AVP dataset (CC BY 4.0), "Personal"
subset: 28 people, each with their own kick / snare / closed hat / open hat.

Per person: train on the first n takes of each sound, test on that person's
remaining isolated takes (same session, as TRG-6 asks) and on their
improvisation. Everything is causal: an onset is detected from the signal, and
the classifier only sees audio up to L ms after the detection.

Measures TRG-6 (accuracy), LAT-1 (latency), TRG-7 (two hits 85 ms apart)."""
import sys, os, json, glob, csv
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from scipy.io import wavfile
from triggers import *

root = sys.argv[1]
rng = np.random.default_rng(7)

people = sorted(glob.glob(os.path.join(root, "Personal", "Participant_*")), key=lambda p: int(p.split("_")[-1]))
LS = [0, 5, 10, 20, 40, 80]
NTRAIN = [3, 5, 12]
res = {(n, L): [] for n in NTRAIN for L in LS}
improv = {(n, L): [] for n in NTRAIN for L in LS}
det_delay_ann, det_delay_start = [], []
GAPS = [100, 150, 250, 10 ** 9]
ioi = [[0, 0] for _ in GAPS]             # detected, total, per gap bin
rejection = []                           # (distance, correct?) for test hits at n=5, L=10
three = {(n, L): [] for n in NTRAIN for L in LS}   # kick / snare / closed hat only
knn = {(n, L): [] for n in NTRAIN for L in LS}     # 1-nearest-neighbour instead of class averages
per_person_ready = {}

for p in people:
    pid = os.path.basename(p).split("_")[-1]
    data = {}
    for c in CLASSES:
        base = os.path.join(p, f"P{pid}_{FILES[c]}_Personal")
        x = load(base + ".wav"); ann = [a for a in load_ann(base + ".csv") if a[1] == c]
        data[c] = (x, ann)
    # per-person threshold, set only from material a calibration + training would see
    noise = np.median([np.percentile(envelope(x), 10) for x, _ in data.values()])
    thr, _typ = person_threshold(data, noise)
    dets = {}
    for c in CLASSES:
        x, ann = data[c]
        on, e = detect(x, thr)
        pr, extras = match(on, ann)
        dets[c] = (on, e, pr, extras)
        for ai, di in pr:
            if di is not None:
                det_delay_ann.append((on[di] / SR - ann[ai][0]) * 1000)
                st = acoustic_start(e, ann[ai][0], noise)
                if st is not None:
                    det_delay_start.append((on[di] - st) / SR * 1000)
    ix = load(os.path.join(p, f"P{pid}_Improvisation_Personal.wav"))
    iann = [a for a in load_ann(os.path.join(p, f"P{pid}_Improvisation_Personal.csv")) if a[1] in CLASSES]
    ion, ie = detect(ix, thr); ipr, iextras = match(ion, iann)
    per_person_ready[pid] = dict(thr=thr, noise=noise, data=data, dets=dets)
    for n in NTRAIN:
        for L in LS:
            X, y = [], []
            for c in CLASSES:
                x, ann = data[c]; on, e, pr, extras = dets[c]
                got = [on[di] for ai, di in pr[:n] if di is not None]
                for t in got:
                    X.append(features(x, t, L)); y.append(c)
            if len(set(y)) < 4:
                continue
            m = Model(np.array(X), y)
            cor = wrong = miss = extra = tot = 0
            secs = 0.0
            for c in CLASSES:
                x, ann = data[c]; on, e, pr, extras = dets[c]
                t_split = ann[n][0] - 0.03 if len(ann) > n else 1e9
                secs += max(0.0, len(x) / SR - t_split)
                extra += sum(1 for di in extras if on[di] / SR > t_split)
                for ai, di in pr[n:]:
                    tot += 1
                    if di is None:
                        miss += 1; continue
                    pred, dmin = m.predict(features(x, on[di], L))
                    cor += pred == c; wrong += pred != c
                    if n == 5 and L == 10:
                        rejection.append((dmin, pred == c))
            res[(n, L)].append(dict(pid=pid, tot=tot, cor=cor, wrong=wrong, miss=miss, extra=extra, secs=secs))
            # variant: only three, more distinct, sounds
            keep = [i for i, c in enumerate(y) if c != "hho"]
            m3 = Model(np.array(X)[keep], [y[i] for i in keep])
            Xs = (np.array(X) - np.array(X).mean(axis=0)) / m.sd; Xmean = np.array(X).mean(axis=0)
            c3 = w3 = ms3 = t3 = ck = wk = 0
            for c in CLASSES:
                x, ann = data[c]; on, e, pr, extras = dets[c]
                for ai, di in pr[n:]:
                    if di is None:
                        ms3 += (c != "hho"); t3 += (c != "hho"); continue
                    f = features(x, on[di], L)
                    j = int(np.argmin((((f - Xmean) / m.sd - Xs) ** 2).sum(axis=1)))
                    ck += (y[j] == c); wk += (y[j] != c)
                    if c != "hho":
                        t3 += 1; pred = m3.predict(f)[0]; c3 += pred == c; w3 += pred != c
            three[(n, L)].append(dict(pid=pid, tot=t3, cor=c3, wrong=w3, miss=ms3, extra=0, secs=1.0))
            knn[(n, L)].append(dict(pid=pid, tot=tot, cor=ck, wrong=wk, miss=miss, extra=0, secs=1.0))
            cor = wrong = miss = 0
            for ai, di in ipr:
                if di is None:
                    miss += 1; continue
                pred, _ = m.predict(features(ix, ion[di], L))
                cor += pred == iann[ai][1]; wrong += pred != iann[ai][1]
            improv[(n, L)].append(dict(pid=pid, tot=len(iann), cor=cor, wrong=wrong, miss=miss, extra=len(iextras), secs=len(ix) / SR))
    # TRG-7: real fast sequences. Detection of a labelled hit, by the gap since the previous labelled hit.
    for q in range(1, len(iann)):
        gap = (iann[q][0] - iann[q - 1][0]) * 1000
        b_ = next(i for i, lim in enumerate(GAPS) if gap < lim)
        ioi[b_][1] += 1; ioi[b_][0] += (ipr[q][1] is not None)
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


dd = np.array(det_delay_start); da = np.array(det_delay_ann)
out = dict(
    detection_delay_ms_after_sound_starts=dict(median=round(float(np.median(dd)), 2), p95=round(float(np.percentile(dd, 95)), 2), n=len(dd)),
    detection_time_minus_dataset_label_ms=dict(median=round(float(np.median(da)), 2), p5=round(float(np.percentile(da, 5)), 2), p95=round(float(np.percentile(da, 95)), 2)),
    isolated_same_session={f"train={n} listen_ms={L}": agg(res[(n, L)]) for n in NTRAIN for L in LS},
    improvisation={f"train={n} listen_ms={L}": agg(improv[(n, L)]) for n in (5, 12) for L in LS},
    three_sounds_only={f"train={n} listen_ms={L}": agg(three[(n, L)]) for n in NTRAIN for L in LS},
    nearest_neighbour_variant={f"train={n} listen_ms={L}": agg(knn[(n, L)]) for n in (5, 12) for L in LS},
    detection_by_gap_since_previous_hit_ms={("under_%d" % lim if lim < 10 ** 8 else "250_and_over"): dict(hits=v[1], detected_pct=round(100 * v[0] / max(v[1], 1), 1)) for lim, v in zip(GAPS, ioi)},
)
r = np.array(rejection)
out["rejection_n5_L10"] = {f"reject_if_distance_over_{q}": dict(
    test_hits_rejected_pct=round(100 * float(np.mean(r[:, 0] > q)), 1)) for q in (1.5, 2.0, 2.5, 3.0)}
print(json.dumps(out, indent=1))
