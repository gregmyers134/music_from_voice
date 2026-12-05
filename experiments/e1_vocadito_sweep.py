"""E1c: what recovers accuracy on real singing? Sweeps confirmation time,
stickiness/hold, and an oracle key lock with the singer's tuning offset removed.
Caches f0 tracks so the sweep is quick."""
import sys, os, json, glob, csv
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from scipy.io import wavfile
from pitch import track, notes_from_track, hz_to_midi, nearest_allowed

root, cache = sys.argv[1], sys.argv[2]
os.makedirs(cache, exist_ok=True)
HOP = 128; PRE, POST = 0.05, 0.10
MAJOR = [0, 2, 4, 5, 7, 9, 11]

def load_notes(path):
    return [(float(a), float(a) + float(c), float(b)) for a, b, c in (r for r in csv.reader(open(path)) if len(r) >= 3)]

def score(labels, det, post=POST):
    """labels: (start, end, midi_int). Spec scoring. Returns counts."""
    on = np.array([d[0] for d in det]) if det else np.zeros(0)
    r = dict(n=0, correct=0, missing=0, split=0, wrong=0, late=0, octave=0)
    for s, e, q in labels:
        r["n"] += 1
        idx = np.nonzero((on >= s - PRE) & (on < max(e - 0.02, s + post)))[0]
        if len(idx) == 0: r["missing"] += 1
        elif len(idx) > 1: r["split"] += 1
        elif det[idx[0]][1] != q:
            r["wrong"] += 1; r["octave"] += ((det[idx[0]][1] - q) % 12 == 0)
        elif det[idx[0]][0] > s + post: r["late"] += 1
        else: r["correct"] += 1
    return r

tracks = []
for wav in sorted(glob.glob(os.path.join(root, "Audio", "*.wav"))):
    tid = os.path.basename(wav)[:-4]
    cf = os.path.join(cache, tid + ".npz")
    if not os.path.exists(cf):
        sr, x = wavfile.read(wav); x = x.astype(np.float64) / 32768.0
        f0, dip, rms, used = track(x, sr, HOP, "multi")
        np.savez(cf, f0=f0, dip=dip, rms=rms, sr=sr)
    z = np.load(cf)
    a1 = load_notes(os.path.join(root, "Annotations", "Notes", tid + "_notesA1.csv"))
    a2 = load_notes(os.path.join(root, "Annotations", "Notes", tid + "_notesA2.csv"))
    m = np.array([hz_to_midi(h) for _, _, h in a1]); d = np.array([e - s for s, e, _ in a1])
    # singer's tuning offset from A440: the shift that puts their notes closest to semitones
    offs = np.arange(-50, 50, 2.0)
    cost = [np.sum(d * np.abs(((m - o / 100) + 0.5) % 1 - 0.5)) for o in offs]
    tune = float(offs[int(np.argmin(cost))])
    # best-fitting major scale (oracle key), by labelled time covered
    pcs = np.round(m - tune / 100).astype(int) % 12
    cover = [sum(d[np.isin(pcs, [(r + i) % 12 for i in MAJOR])]) for r in range(12)]
    root_pc = int(np.argmax(cover)); allowed = set((root_pc + i) % 12 for i in MAJOR)
    tracks.append(dict(tid=tid, z=z, a1=a1, a2=a2, tune=tune, allowed=allowed, key_cover=max(cover) / d.sum()))

def run(name, confirm, stick, hold_ms, lock, tune, post=POST):
    tot = {}; hum = {}
    for t in tracks:
        z = t["z"]; rms = z["rms"]; sr = int(z["sr"])
        gate = max(3 * np.percentile(rms, 5), 0.03 * np.percentile(rms, 95))
        al = t["allowed"] if lock else None; tc = t["tune"] if tune else 0.0
        lab = lambda notes: [(s, e, nearest_allowed(hz_to_midi(h) - tc / 100, al)) for s, e, h in notes]
        det = notes_from_track(z["f0"], z["dip"], rms, sr, HOP, gate, confirm=confirm, stick=stick,
                               hold_ms=hold_ms, allowed=al, tune_cents=tc)
        for k, v in score(lab(t["a1"]), det, post).items(): tot[k] = tot.get(k, 0) + v
        h = [[s, q, e] for s, e, q in lab(t["a2"])]
        for k, v in score(lab(t["a1"]), h, post).items(): hum[k] = hum.get(k, 0) + v
    f = lambda r: {k: round(100 * r[k] / r["n"], 1) for k in ("correct", "missing", "split", "wrong", "late", "octave")}
    return dict(setting=name, confirm_ms=round(confirm * HOP / 44.1, 1), detector=f(tot), human=f(hum))

out = dict(mean_key_coverage=round(float(np.mean([t["key_cover"] for t in tracks])), 3),
           tuning_offsets_cents=[t["tune"] for t in tracks], rows=[])
for lock, tune in ((False, False), (False, True), (True, True)):
    for confirm in (2, 8, 16):
        for stick, hold in ((0.5, None), (1.0, None), (1.0, 100), (1.0, 150)):
            name = f"lock={lock} tuned={tune} confirm={confirm} stick={stick} hold_ms={hold}"
            out["rows"].append(run(name, confirm, stick, hold, lock, tune))
# the same best settings with a looser start tolerance, to show how much "late" costs
out["rows"].append(run("lock=True tuned=True confirm=16 stick=1.0 hold_ms=150 post=200ms", 16, 1.0, 150, True, True, post=0.2))
print(json.dumps(out, indent=1))
