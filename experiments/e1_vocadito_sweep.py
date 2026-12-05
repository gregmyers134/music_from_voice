"""E1c: what recovers accuracy on real singing? Sweeps confirmation time,
stickiness/hold, the singer's tuning offset, and key lock.

Two things here are "oracle": the tuning offset and the key are both worked
out from the labels of the same recording, which the application could not do.
So these rows show the most that a perfect tuning setting and a perfectly
chosen key could give.

The answer key is never snapped to the key. A labelled note outside the key
stays as labelled, and a key-locked detector cannot get it right. Results are
also given for the in-key labelled notes alone.
Caches f0 tracks so the sweep is quick."""
import sys, os, json, glob, csv
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from scipy.io import wavfile
from pitch import track, notes_from_track, hz_to_midi
from scoring import score, pct

root, cache = sys.argv[1], sys.argv[2]
os.makedirs(cache, exist_ok=True)
HOP = 128
MAJOR = [0, 2, 4, 5, 7, 9, 11]


def load_notes(path):
    return [(float(a), float(a) + float(c), float(b)) for a, b, c in (r for r in csv.reader(open(path)) if len(r) >= 3)]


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
    tracks.append(dict(tid=tid, z=z, a1=a1, a2=a2, tune=tune, allowed=allowed))


def add(a, b):
    for k, v in b.items():
        a[k] = a.get(k, 0) + v


def run(confirm, stick, hold_ms, lock, tune):
    tot = {r: {} for r in ("spec", "slack")}; hum = {r: {} for r in ("spec", "slack")}
    inkey = {}; n_out = n_all = 0
    for t in tracks:
        z = t["z"]; rms = z["rms"]; sr = int(z["sr"])
        gate = max(3 * np.percentile(rms, 5), 0.03 * np.percentile(rms, 95))
        tc = t["tune"] if tune else 0.0
        lab = [(s, e, int(round(hz_to_midi(h) - tc / 100))) for s, e, h in t["a1"]]
        h2 = [[s, int(round(hz_to_midi(h) - tc / 100)), e] for s, e, h in t["a2"]]
        det = notes_from_track(z["f0"], z["dip"], rms, sr, HOP, gate, confirm=confirm, stick=stick,
                               hold_ms=hold_ms, allowed=t["allowed"] if lock else None, tune_cents=tc)
        for r in tot:
            add(tot[r], score(lab, det, r)[0]); add(hum[r], score(lab, h2, r)[0])
        if tune:
            lab_in = [l for l in lab if l[2] % 12 in t["allowed"]]
            n_out += len(lab) - len(lab_in); n_all += len(lab)
            add(inkey, score(lab_in, det, "spec")[0])
    row = dict(lock=lock, tuning_removed=tune, confirm_ms=round(confirm * HOP / 44.1, 1), stick=stick, hold_ms=hold_ms,
               detector={r: pct(tot[r]) for r in tot}, human={r: pct(hum[r]) for r in hum})
    if tune:
        row["detector_on_in_key_notes_only_spec"] = pct(inkey)
        row["labelled_notes_outside_the_key_pct"] = round(100 * n_out / n_all, 1)
    return row


out = dict(tuning_offsets_cents=[t["tune"] for t in tracks], rows=[])
for lock, tune in ((False, False), (False, True), (True, True)):
    for confirm in (2, 8, 16):
        for stick, hold in ((0.5, None), (1.0, None), (1.0, 150)):
            out["rows"].append(run(confirm, stick, hold, lock, tune))
print(json.dumps(out, indent=1))
