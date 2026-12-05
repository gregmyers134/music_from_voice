"""E1b: the causal pitch tracker on real solo singing (vocadito, CC BY 4.0).
Measures PIT-3 and PIT-4 with the spec's scoring, plus a human ceiling: the
second annotator scored against the first with the same rule."""
import sys, os, json, glob, csv
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from scipy.io import wavfile
from pitch import track, notes_from_track, hz_to_midi

root = sys.argv[1]
HOP = 128
PRE, POST = 0.05, 0.10   # a detected start may be up to 50 ms before / 100 ms after the label


def load_notes(path):
    rows = [r for r in csv.reader(open(path)) if len(r) >= 3]
    return [(float(a), float(a) + float(c), float(b)) for a, b, c in rows]


def score(labels, det):
    """labels: (start, end, hz). det: [t_on, midi, t_off]. Spec scoring."""
    on = np.array([d[0] for d in det]) if det else np.zeros(0)
    res = dict(n=0, correct=0, missing=0, wrong_pitch=0, split=0, late=0, octave=0, boundary=0, correct_nb=0, n_nb=0)
    lat = []
    for s, e, hz in labels:
        m = hz_to_midi(hz); q = int(round(m))
        near_edge = abs(m - q) > 0.35
        res["n"] += 1; res["boundary"] += near_edge
        if not near_edge:
            res["n_nb"] += 1
        idx = np.nonzero((on >= s - PRE) & (on < max(e - 0.02, s + POST)))[0]
        if len(idx) == 0:
            res["missing"] += 1; continue
        if len(idx) > 1:
            res["split"] += 1; continue
        d = det[idx[0]]
        if d[1] != q:
            res["wrong_pitch"] += 1
            if (d[1] - q) % 12 == 0:
                res["octave"] += 1
            continue
        if d[0] > s + POST:
            res["late"] += 1; continue
        res["correct"] += 1; lat.append((d[0] - s) * 1000)
        if not near_edge:
            res["correct_nb"] += 1
    return res, lat


def sounding_accuracy(labels, det, sr_grid=200):
    """Share of labelled note time during which the detected sounding note has the labelled pitch."""
    good = tot = octv = 0
    for s, e, hz in labels:
        q = int(round(hz_to_midi(hz)))
        ts = np.arange(s + 0.05, e, 1.0 / sr_grid)
        for t in ts:
            cur = None
            for d in det:
                if d[0] <= t < d[2]:
                    cur = d[1]
            tot += 1
            good += (cur == q)
            octv += (cur is not None and cur != q and (cur - q) % 12 == 0)
    return good, tot, octv


def add(a, b):
    for k, v in b.items():
        a[k] = a.get(k, 0) + v


configs = [("multi", 0.5, 2), ("long", 0.5, 2), ("multi", 0.25, 2), ("multi", 0.75, 2), ("multi", 0.5, 4)]
tot = {str(c): {} for c in configs}; lats = {str(c): [] for c in configs}
snd = {str(c): [0, 0, 0] for c in configs}
human = {}; n_tracks = 0; dur = 0.0
for wav in sorted(glob.glob(os.path.join(root, "Audio", "*.wav"))):
    tid = os.path.basename(wav)[:-4]
    sr, x = wavfile.read(wav)
    x = x.astype(np.float64) / 32768.0
    if x.ndim > 1:
        x = x.mean(axis=1)
    a1 = load_notes(os.path.join(root, "Annotations", "Notes", tid + "_notesA1.csv"))
    a2 = load_notes(os.path.join(root, "Annotations", "Notes", tid + "_notesA2.csv"))
    n_tracks += 1; dur += len(x) / sr
    h, _ = score(a1, [[s, int(round(hz_to_midi(hz))), e] for s, e, hz in a2]); add(human, h)
    cache = {}
    for c in configs:
        mode, stick, confirm = c
        if mode not in cache:
            cache[mode] = track(x, sr, HOP, mode)
        f0, dip, rms, used = cache[mode]
        gate = max(3 * np.percentile(rms, 5), 0.03 * np.percentile(rms, 95))
        det = notes_from_track(f0, dip, rms, sr, HOP, gate, confirm=confirm, stick=stick)
        r, lat = score(a1, det); add(tot[str(c)], r); lats[str(c)] += lat
        g, t, o = sounding_accuracy(a1, det)
        snd[str(c)][0] += g; snd[str(c)][1] += t; snd[str(c)][2] += o
    print(tid, "done", file=sys.stderr, flush=True)


def summary(r):
    n = r["n"]
    return dict(notes=n, correct_pct=round(100 * r["correct"] / n, 1),
                correct_pct_excluding_in_between_notes=round(100 * r["correct_nb"] / max(r["n_nb"], 1), 1),
                missing_pct=round(100 * r["missing"] / n, 1), split_pct=round(100 * r["split"] / n, 1),
                wrong_pitch_pct=round(100 * r["wrong_pitch"] / n, 1), late_pct=round(100 * r["late"] / n, 1),
                octave_pct=round(100 * r["octave"] / n, 2),
                labelled_notes_over_35c_from_a_semitone_pct=round(100 * r["boundary"] / n, 1))


out = dict(tracks=n_tracks, seconds=round(dur), human_second_annotator_vs_first=summary(human), detector={})
for c in configs:
    k = str(c); s = summary(tot[k])
    l = np.array(lats[k])
    s["start_minus_label_ms_median_p95"] = [round(float(np.median(l)), 1), round(float(np.percentile(l, 95)), 1)]
    s["time_with_right_note_sounding_pct"] = round(100 * snd[k][0] / snd[k][1], 1)
    s["time_with_octave_error_pct"] = round(100 * snd[k][2] / snd[k][1], 2)
    out["detector"]["mode=%s stick=%s confirm_frames=%s" % c] = s
print(json.dumps(out, indent=1))
