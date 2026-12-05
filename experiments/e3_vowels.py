"""E3: can "ah", "ee", "oo" be told apart frame by frame (MOD-5)?
VocalSet (CC BY 4.0), sung vowels a / i / u from 20 trained singers.
(A) no calibration: the model has never heard the singer (leave one singer out).
(B) with calibration (MOD-6): the model hears that singer's three long tones
    first, then is tested on their scales and arpeggios at other pitches."""
import sys, os, json, glob, re
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from scipy.io import wavfile
from scipy.fft import dct
from pitch import yin_frames

root = sys.argv[1]
W, HOP = 1024, 512
VOW = {"a": 0, "i": 1, "u": 2}
NB = 22

def feats(x, sr):
    n = (len(x) - W) // HOP
    if n < 4:
        return None
    idx = np.arange(W)[None, :] + HOP * np.arange(n)[:, None]
    fr = x[idx] * np.hanning(W)
    S = np.abs(np.fft.rfft(fr, axis=1)) ** 2
    freq = np.fft.rfftfreq(W, 1 / sr)
    edges = np.geomspace(200, 5000, NB + 1)
    B = np.stack([S[:, (freq >= a) & (freq < b)].sum(axis=1) for a, b in zip(edges[:-1], edges[1:])], axis=1)
    lb = 10 * np.log10(B + 1e-12)
    c = dct(lb, type=2, norm="ortho", axis=1)[:, 1:11]       # envelope shape, level removed
    rms = np.sqrt((fr ** 2).mean(axis=1))
    f0, dip, _ = yin_frames(x[: (n * HOP + W)], sr, HOP, 75.0)
    # frame k of feats ends at k*HOP+W; yin frame j ends at (j+1)*HOP  ->  j = k + W/HOP - 1
    j = np.clip(np.arange(n) + W // HOP - 1, 0, len(f0) - 1)
    keep = (rms > 0.1 * np.percentile(rms, 95)) & (dip[j] < 0.2)
    return c[keep], f0[j][keep]

data = {}   # singer -> context -> list of (vowel, feats, f0)
for wav in sorted(glob.glob(os.path.join(root, "*.wav"))):
    name = os.path.basename(wav)[:-4]
    m = re.match(r"([fm]\d+)_(long|scales|arpeggios)_.*_([aiu])$", name)
    if not m:
        continue
    sr, x = wavfile.read(wav)
    x = x.astype(np.float64); x = x if x.ndim == 1 else x.mean(axis=1)
    x /= (np.max(np.abs(x)) + 1e-9)
    r = feats(x, sr)
    if r is None or len(r[0]) < 5:
        continue
    data.setdefault(m.group(1), {}).setdefault(m.group(2), []).append((VOW[m.group(3)], r[0], r[1]))
singers = sorted(data)
print("singers", len(singers), "sample rate", sr, file=sys.stderr)

def stack(items):
    X = np.concatenate([f for _, f, _ in items]); y = np.concatenate([np.full(len(f), v) for v, f, _ in items])
    p = np.concatenate([q for _, _, q in items]); return X, y, p

def fit(X, y):
    mu = np.array([X[y == k].mean(axis=0) for k in range(3)])
    sd = np.sqrt(np.mean([(X[y == k] - mu[k]).var(axis=0) for k in range(3)], axis=0) + 1e-6)
    return mu, sd

def predict(X, mu, sd):
    d = (((X[:, None, :] - mu[None]) / sd) ** 2).sum(axis=2)
    return d.argmin(axis=1)

BANDS = [(0, 200), (200, 350), (350, 500), (500, 5000)]
def report(rows):
    acc = [r["acc"] for r in rows]
    tot = {b: [0, 0] for b in BANDS}
    for r in rows:
        for b in BANDS:
            sel = (r["p"] >= b[0]) & (r["p"] < b[1])
            tot[b][0] += int(np.sum(r["ok"][sel])); tot[b][1] += int(np.sum(sel))
    allok = sum(int(r["ok"].sum()) for r in rows); alln = sum(len(r["ok"]) for r in rows)
    return dict(singers=len(rows), frames=alln, correct_pct=round(100 * allok / alln, 1),
                singers_at_85_or_more=int(sum(a >= 85 for a in acc)),
                per_singer_worst_median_best=[round(min(acc), 1), round(float(np.median(acc)), 1), round(max(acc), 1)],
                by_sung_pitch={f"{b[0]}-{b[1]}Hz": dict(frames=tot[b][1], correct_pct=round(100 * tot[b][0] / max(tot[b][1], 1), 1)) for b in BANDS})

A, Bc, Bn = [], [], []
for s in singers:
    test_items = data[s].get("scales", []) + data[s].get("arpeggios", [])
    if not test_items:
        continue
    Xt, yt, pt = stack(test_items)
    others = [it for o in singers if o != s for ctx in data[o].values() for it in ctx]
    Xo, yo, _ = stack(others)
    mu, sd = fit(Xo, yo)
    ok = predict(Xt, mu, sd) == yt
    A.append(dict(acc=100 * ok.mean(), ok=ok, p=pt))
    cal = data[s].get("long", [])
    if len(set(v for v, _, _ in cal)) == 3:
        Xc, yc, _ = stack(cal)
        mu_c = np.array([Xc[yc == k].mean(axis=0) for k in range(3)])
        ok2 = predict(Xt, mu_c, sd) == yt          # singer's own vowel centres, spread borrowed from others
        Bc.append(dict(acc=100 * ok2.mean(), ok=ok2, p=pt))
        Bn.append(dict(acc=100 * ok.mean(), ok=ok, p=pt))
out = dict(no_calibration=report(A), with_calibration=report(Bc), same_singers_without_calibration=report(Bn))
print(json.dumps(out, indent=1))
