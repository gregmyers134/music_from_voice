"""E1b: the causal pitch tracker on real solo singing (vocadito, CC BY 4.0).
Measures PIT-3 and PIT-4 with the spec's settings (chromatic, stickiness 50%)
and the spec's scoring, plus a human reference: the second annotator scored
against the first by the same rule. Also shows window priority and confirm
time, which trade accuracy against latency."""
import sys, os, json, glob, csv
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from scipy.io import wavfile
from pitch import track, notes_from_track, hz_to_midi
from scoring import score, pct

root = sys.argv[1]
HOP = 128


def load_notes(path):
    rows = [r for r in csv.reader(open(path)) if len(r) >= 3]
    return [(float(a), float(a) + float(c), float(b)) for a, b, c in rows]


def sounding(labels, det, grid=200):
    """Share of labelled note time during which the sounding detected note has
    the labelled pitch, or the right note name in the wrong octave."""
    good = tot = octv = 0
    for s, e, q in labels:
        for t in np.arange(s + 0.05, e, 1.0 / grid):
            cur = None
            for d in det:
                if d[0] <= t < d[2]:
                    cur = d[1]
            tot += 1; good += (cur == q)
            octv += (cur is not None and cur != q and (cur - q) % 12 == 0)
    return np.array([good, tot, octv])


def add(a, b):
    for k, v in b.items():
        a[k] = a.get(k, 0) + v


configs = [("multi", 0.5, 2), ("multi", 0.5, 8), ("multi_short", 0.5, 2), ("long", 0.5, 2),
           ("multi", 0.25, 2), ("multi", 0.75, 2)]
RULES = ("spec", "slack")
tot = {(c, r): {} for c in configs for r in RULES}
lats = {c: [] for c in configs}
snd = {c: np.zeros(3) for c in configs}
human = {r: {} for r in RULES}
n_tracks = 0; dur = 0.0; edge = n_notes = 0
for wav in sorted(glob.glob(os.path.join(root, "Audio", "*.wav"))):
    tid = os.path.basename(wav)[:-4]
    sr, x = wavfile.read(wav)
    x = x.astype(np.float64) / 32768.0
    if x.ndim > 1:
        x = x.mean(axis=1)
    a1 = load_notes(os.path.join(root, "Annotations", "Notes", tid + "_notesA1.csv"))
    a2 = load_notes(os.path.join(root, "Annotations", "Notes", tid + "_notesA2.csv"))
    m1 = np.array([hz_to_midi(h) for _, _, h in a1])
    edge += int(np.sum(np.abs(m1 - np.round(m1)) > 0.35)); n_notes += len(a1)
    lab = [(s, e, int(round(hz_to_midi(h)))) for s, e, h in a1]
    hum = [[s, int(round(hz_to_midi(h))), e] for s, e, h in a2]
    n_tracks += 1; dur += len(x) / sr
    for r in RULES:
        add(human[r], score(lab, hum, r)[0])
    cache = {}
    for c in configs:
        mode, stick, confirm = c
        if mode not in cache:
            cache[mode] = track(x, sr, HOP, mode)
        f0, dip, rms, used = cache[mode]
        # level gate from the whole file: stands in for the calibration step (SET-3)
        gate = max(3 * np.percentile(rms, 5), 0.03 * np.percentile(rms, 95))
        det = notes_from_track(f0, dip, rms, sr, HOP, gate, confirm=confirm, stick=stick)
        for r in RULES:
            res, lat = score(lab, det, r); add(tot[(c, r)], res)
            if r == "spec":
                lats[c] += lat
        snd[c] += sounding(lab, det)
    print(tid, "done", file=sys.stderr, flush=True)

out = dict(tracks=n_tracks, seconds=round(dur), notes=n_notes,
           labelled_notes_over_35c_from_a_semitone_pct=round(100 * edge / n_notes, 1),
           human_second_annotator_vs_first={r: pct(human[r]) for r in RULES}, detector={})
for c in configs:
    l = np.array(lats[c])
    d = {r: pct(tot[(c, r)]) for r in RULES}
    d["confirm_ms"] = round(c[2] * HOP / 44.1, 1)
    d["correct_notes_start_minus_label_ms_median_p95"] = [round(float(np.median(l)), 1), round(float(np.percentile(l, 95)), 1)]
    d["time_with_right_note_sounding_pct"] = round(100 * snd[c][0] / snd[c][1], 1)
    d["time_with_octave_error_pct"] = round(100 * snd[c][2] / snd[c][1], 2)
    out["detector"]["mode=%s stick=%s confirm_frames=%s" % c] = d
print(json.dumps(out, indent=1))
