"""Causal pitch tracking used by the measurement experiments.

Throwaway code. Everything here only ever looks at samples that have already
arrived: a frame ending at sample e uses samples [e - W, e). Decision times are
reported as the frame end, so "latency" is the algorithmic delay a real-time
implementation could not beat, before any sound-card buffering.
"""
import numpy as np
from numpy.lib.stride_tricks import sliding_window_view

FMAX = 1100.0


def hz_to_midi(f):
    return 69.0 + 12.0 * np.log2(np.maximum(f, 1e-9) / 440.0)


def midi_to_hz(m):
    return 440.0 * 2.0 ** ((np.asarray(m) - 69.0) / 12.0)


def yin_frames(x, sr, hop, fmin, thr=0.15):
    """YIN over frames that END at (k+1)*hop. Returns f0 (0 if none) and the
    normalised difference value at the chosen lag (lower = more periodic)."""
    T = int(np.ceil(sr / fmin))
    W = 2 * T
    tau_min = max(2, int(sr / FMAX))
    n = len(x) // hop
    f0 = np.zeros(n)
    dip = np.ones(n)
    pad = np.concatenate([np.zeros(W), x])
    # frame k covers pad[(k+1)*hop : (k+1)*hop + W]  == x[(k+1)*hop - W : (k+1)*hop]
    win = sliding_window_view(pad, W)[hop::hop][:n]
    nfft = 1 << int(np.ceil(np.log2(W + T)))
    B = 4096
    for s in range(0, n, B):
        fr = win[s:s + B].astype(np.float64)
        a = fr[:, :T]
        Fa = np.fft.rfft(a, nfft)
        Fx = np.fft.rfft(fr, nfft)
        corr = np.fft.irfft(np.conj(Fa) * Fx, nfft)[:, :T + 1]
        cs = np.concatenate([np.zeros((fr.shape[0], 1)), np.cumsum(fr ** 2, axis=1)], axis=1)
        e = cs[:, T:2 * T + 1] - cs[:, 0:T + 1]  # energy of fr[tau:tau+T]
        d = e[:, :1] + e - 2 * corr
        d = np.maximum(d, 0)
        csum = np.cumsum(d[:, 1:], axis=1)
        taus = np.arange(1, T + 1)
        cm = np.ones_like(d)
        cm[:, 1:] = d[:, 1:] * taus / np.maximum(csum, 1e-12)
        for i in range(fr.shape[0]):
            c = cm[i]
            seg = c[tau_min:T]
            below = np.nonzero(seg < thr)[0]
            if below.size:
                t = below[0] + tau_min
                while t + 1 < T and c[t + 1] < c[t]:
                    t += 1
            else:
                t = int(np.argmin(seg)) + tau_min
            if 1 <= t < T:
                y0, y1, y2 = c[t - 1], c[t], c[t + 1]
                den = y0 - 2 * y1 + y2
                off = 0.5 * (y0 - y2) / den if abs(den) > 1e-12 else 0.0
                off = float(np.clip(off, -1, 1))
            else:
                off = 0.0
            f0[s + i] = sr / (t + off)
            dip[s + i] = c[t]
    return f0, dip, W


def frame_rms(x, hop, win):
    n = len(x) // hop
    pad = np.concatenate([np.zeros(win), x.astype(np.float64)])
    cs = np.concatenate([[0.0], np.cumsum(pad ** 2)])
    ends = (np.arange(n) + 1) * hop + win
    return np.sqrt((cs[ends] - cs[ends - win]) / win)


def track(x, sr, hop=128, mode="multi", thr=0.15):
    """Frame-level causal f0. mode 'long': one 75 Hz-capable window.
    mode 'multi': three window lengths; the LONGEST confident one wins, so
    short windows give early answers that longer windows later confirm and
    take over. mode 'multi_short': the SHORTEST confident one wins, which
    follows fast pitch movement more closely but trusts less evidence."""
    bands = [75.0] if mode == "long" else [300.0, 150.0, 75.0]
    if mode == "multi_short":
        bands = bands[::-1]          # later entries overwrite earlier ones below
    res = [yin_frames(x, sr, hop, fm, thr) for fm in bands]
    n = len(res[0][0])
    f0 = np.zeros(n)
    dip = np.ones(n)
    used = np.full(n, -1)
    for bi, (f, d, W) in enumerate(res):
        # a window can only vouch for pitches it can see at least two periods of
        ok = (d < thr) & (f > bands[bi] * 1.05)
        f0 = np.where(ok, f, f0)
        dip = np.where(ok, d, dip)
        used = np.where(ok, bi, used)
    rms = frame_rms(x, hop, int(0.005 * sr))
    return f0, dip, rms, used


def nearest_allowed(m, allowed):
    """Nearest MIDI note whose pitch class is in `allowed` (None = chromatic)."""
    if allowed is None:
        return int(round(m))
    base = int(np.floor(m))
    best, bd = None, 1e9
    for c in range(base - 6, base + 8):
        if c % 12 in allowed and abs(m - c) < bd:
            best, bd = c, abs(m - c)
    return best


def notes_from_track(f0, dip, rms, sr, hop, gate, confirm=2, stick=0.5,
                     off_frames=5, allowed=None, tune_cents=0.0, hold_ms=None):
    """Turn a causal f0 track into note events with a causal state machine.
    stick in [0,1]: how much closer to another note the pitch must be, and for
    how long, before a new note starts. allowed: set of pitch classes (scale
    lock). tune_cents: the singer's offset from A440 tuning. Returns list of
    [t_on, midi, t_off] in seconds; times are when the decision was available."""
    n = len(f0)
    midi = hz_to_midi(np.where(f0 > 0, f0, 1.0)) - tune_cents / 100.0
    voiced = (f0 > 0) & (rms > gate)
    notes = []
    cur = None
    cand = None
    cand_n = 0
    silent = 0
    margin = 0.8 * stick
    leave_n = 2 + int(round(20 * stick)) if hold_ms is None else max(1, int(round(hold_ms / 1000 * sr / hop)))
    away = 0
    away_note = None
    for k in range(n):
        t = (k + 1) * hop / sr
        if voiced[k]:
            m = midi[k]
            q = nearest_allowed(m, allowed)
            silent = 0
            if cur is None:
                if cand == q:
                    cand_n += 1
                else:
                    cand, cand_n = q, 1
                if cand_n >= confirm:
                    cur = [t, q, None]
                    notes.append(cur)
                    cand, cand_n, away = None, 0, 0
            else:
                if q != cur[1] and (abs(m - cur[1]) - abs(m - q)) > margin:
                    if away_note == q:
                        away += 1
                    else:
                        away_note, away = q, 1
                    if away >= leave_n:
                        cur[2] = t
                        cur = [t, q, None]
                        notes.append(cur)
                        away, away_note = 0, None
                else:
                    away, away_note = 0, None
        else:
            cand, cand_n = None, 0
            if cur is not None:
                silent += 1
                if silent >= off_frames:
                    cur[2] = t
                    cur = None
                    away, away_note = 0, None
    if cur is not None:
        cur[2] = n * hop / sr
    return notes
