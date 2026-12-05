"""Shared causal onset detection and few-take classification for the trigger experiments. Throwaway."""
import csv
import numpy as np
from scipy.io import wavfile

SR = 44100
HOP = 64            # 1.45 ms
EW = 128            # envelope window, 2.9 ms
PRE = int(0.003 * SR)
CLASSES = ["kd", "sd", "hhc", "hho"]
FILES = {"kd": "Kick", "sd": "Snare", "hhc": "HHclosed", "hho": "HHopened"}


def load(path):
    sr, x = wavfile.read(path)
    assert sr == SR
    x = x.astype(np.float64) / 32768.0
    return x if x.ndim == 1 else x.mean(axis=1)


def load_ann(path):
    out = []
    for r in csv.reader(open(path, encoding="utf-8", errors="ignore")):
        if len(r) >= 2:
            out.append((float(r[0]), r[1].strip()))
    return out


def envelope(x):
    n = len(x) // HOP
    pad = np.concatenate([np.zeros(EW), x])
    cs = np.concatenate([[0.0], np.cumsum(pad ** 2)])
    ends = (np.arange(n) + 1) * HOP + EW
    return np.sqrt((cs[ends] - cs[ends - EW]) / EW)


def detect(x, thr, refractory=0.050, rise=2.0, look=4, release_ms=40.0):
    """Causal onset detector. The short-time level must cross thr and be at
    least `rise` times a peak-held level from 5.8 ms earlier. The peak hold
    (40 ms release) stops the pitch pulses in a voiced tail from re-triggering.
    Returns sample indices (frame ends)."""
    e = envelope(x)
    decay = np.exp(-HOP / SR / (release_ms / 1000))
    held = np.zeros(len(e))
    h = 0.0
    for k in range(len(e)):
        h = max(e[k], h * decay); held[k] = h
    on = []
    last = -10 ** 9
    for k in range(look, len(e)):
        if e[k] > thr and e[k] > rise * held[k - look] and (k - last) * HOP > refractory * SR:
            on.append((k + 1) * HOP); last = k
    return np.array(on, dtype=int), e


NB = 24
EDGES = np.geomspace(100, 16000, NB + 1)
NFFT = 2048
FREQ = np.fft.rfftfreq(NFFT, 1 / SR)
BINS = [np.nonzero((FREQ >= a) & (FREQ < b))[0] for a, b in zip(EDGES[:-1], EDGES[1:])]


def bands(seg):
    if len(seg) < 16:
        return np.zeros(NB)
    w = np.hanning(len(seg) * 2)[: len(seg)] if len(seg) < 256 else np.hanning(len(seg))
    S = np.abs(np.fft.rfft(seg * w, NFFT)) ** 2
    b = np.array([S[i].sum() if len(i) else 0.0 for i in BINS])
    lb = 10 * np.log10(b + 1e-12)
    return lb - lb.mean()


def features(x, t, L):
    """Audio from 3 ms before the detection to L ms after it. Nothing later."""
    a = max(0, t - PRE); b = min(len(x), t + int(L * SR / 1000))
    seg = x[a:b]
    f = [bands(seg)]
    if L >= 10:
        h = len(seg) // 2
        f.append(bands(seg[h:]) - bands(seg[:h]))
    zc = np.mean(np.abs(np.diff(np.sign(seg)))) / 2 if len(seg) > 2 else 0.0
    return np.concatenate(f + [[20 * zc]])


def acoustic_start(e, ann_s, noise):
    """Where the hit's attack begins: walking back from its peak, the last frame
    still above 10% of that peak. Searched around the dataset's labelled onset."""
    k0 = max(0, int((ann_s - 0.02) * SR / HOP)); k1 = min(len(e), int((ann_s + 0.06) * SR / HOP))
    if k1 - k0 < 4:
        return None
    kp = k0 + int(np.argmax(e[k0:k1])); pk = e[kp]
    k = kp
    while k > k0 and e[k - 1] > 0.1 * pk:
        k -= 1
    return (k + 1) * HOP


def match(on, anns, lo=0.03, hi=0.06):
    """Greedy one-to-one match of detections to labelled onsets."""
    used = set(); pairs = []
    for ai, (t, lab) in enumerate(anns):
        best, bd = None, 1e9
        for di, s in enumerate(on):
            dt = s / SR - t
            if -lo <= dt <= hi and di not in used and abs(dt) < bd:
                best, bd = di, abs(dt)
        if best is not None:
            used.add(best)
        pairs.append((ai, best))
    extras = [di for di in range(len(on)) if di not in used]
    return pairs, extras


def take_windows(anns, end_s, lead=0.03, cap=0.5):
    """The stretch of time that belongs to each labelled take: from 30 ms
    before its label to 30 ms before the next label, at most 0.5 s."""
    out = []
    for i, (t, lab) in enumerate(anns):
        nxt = anns[i + 1][0] if i + 1 < len(anns) else end_s
        out.append((t - lead, max(t - lead, min(nxt - lead, t + cap))))
    return out


def fired(on, win):
    """Indices of the detections that fall in one take's window."""
    a, b = win
    return [i for i, s in enumerate(on) if a <= s / SR < b]


class Model:
    def __init__(self, X, y):
        self.cls = sorted(set(y))
        self.mu = np.array([X[np.array(y) == c].mean(axis=0) for c in self.cls])
        res = np.concatenate([X[np.array(y) == c] - self.mu[i] for i, c in enumerate(self.cls)])
        self.sd = np.sqrt((res ** 2).mean(axis=0) + 4.0)   # shared spread per feature, regularised

    def dist(self, f):
        return np.sqrt((((f - self.mu) / self.sd) ** 2).mean(axis=1))

    def predict(self, f):
        d = self.dist(f)
        return self.cls[int(np.argmin(d))], float(d.min())




def person_threshold(data, noise, n=5):
    """Detection level for one person, from the takes a training session would
    see: a fraction of the quietest trained sound's typical peak."""
    meds = []
    for c in CLASSES:
        x, ann = data[c]; e = envelope(x); pk = []
        for t, _ in ann[:n]:
            k = int(t * SR / HOP); pk.append(e[max(0, k - 20):k + 60].max())
        meds.append(np.median(pk))
    return max(4 * noise, 0.2 * min(meds)), float(np.median(meds))
