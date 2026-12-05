"""E1a: pitch tracking on generated, voice-like tones with known ground truth.
Measures PIT-2 (cents), LAT-2 (note-on latency), PIT-6 (note-off), STK-2,
BND-4/BND-5 (glide and vibrato following)."""
import sys, os, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from pitch import track, notes_from_track, hz_to_midi, midi_to_hz

SR = 44100
HOP = 128
rng = np.random.default_rng(1)


def voice(f_inst, sr=SR, formants=((700, 130), (1220, 150), (2600, 200)), noise_db=-40.0, amp=0.3):
    """Harmonic source with 1/h roll-off shaped by vowel-like formant bumps.
    f_inst: array of instantaneous frequency per sample."""
    ph = 2 * np.pi * np.cumsum(f_inst) / sr + rng.uniform(0, 2 * np.pi)
    y = np.zeros(len(f_inst))
    fmax = float(np.max(f_inst))
    H = int(min(40, 8000 // fmax))
    for h in range(1, H + 1):
        fh = h * f_inst
        g = sum(np.exp(-0.5 * ((fh - fc) / bw) ** 2) for fc, bw in formants) + 0.08
        y += g / h * np.sin(h * ph + rng.uniform(0, 2 * np.pi))
    y *= amp / (np.max(np.abs(y)) + 1e-9)
    return y


def envelope(n, on, off, attack=0.010, release=0.010, sr=SR):
    e = np.zeros(n)
    a = int(attack * sr); r = int(release * sr)
    e[on:off] = 1.0
    e[on:on + a] = 0.5 - 0.5 * np.cos(np.pi * np.arange(a) / a)
    e[off - r:off] = 0.5 + 0.5 * np.cos(np.pi * np.arange(r) / r)
    return e


def add_noise(y, db=-45.0):
    return y + 10 ** (db / 20) * rng.standard_normal(len(y))


def pct(a, q):
    return float(np.percentile(a, q)) if len(a) else float("nan")


out = {}

# ---- steady notes: accuracy, onset latency, note-off ----
for mode, confirm in (("multi", 2), ("multi_short", 2), ("long", 2), ("multi", 8)):
    rows = []
    for m in range(40, 85):
        for trial in range(8):
            det = rng.uniform(-0.2, 0.2)
            f = float(midi_to_hz(m + det))
            n = int(1.0 * SR)
            on = int(rng.uniform(0.20, 0.25) * SR); off = on + int(0.5 * SR)
            y = add_noise(voice(np.full(n, f)) * envelope(n, on, off))
            f0, dip, rms, used = track(y, SR, HOP, mode)
            notes = notes_from_track(f0, dip, rms, SR, HOP, gate=0.01, confirm=confirm, stick=0.5)
            t_on, t_off = on / SR, off / SR
            k0 = int((t_on + 0.10) * SR / HOP); k1 = int((t_off - 0.05) * SR / HOP)
            v = f0[k0:k1]
            cents = 1200 * np.log2(v[v > 0] / f) if np.any(v > 0) else np.array([np.nan])
            first = notes[0] if notes else None
            rows.append(dict(m=m, f=f,
                             lat=(first[0] - t_on) * 1000 if first else np.nan,
                             ok=bool(first and first[1] == m),
                             n_notes=len(notes),
                             off=(first[2] - t_off) * 1000 if first else np.nan,
                             cents_abs_max=float(np.max(np.abs(cents))),
                             cents_abs_med=float(np.median(np.abs(cents))),
                             voiced_frac=float(np.mean(v > 0))))
    R = {}
    for name, lo, hi in (("82-150Hz", 0, 150), ("150-300Hz", 150, 300), ("300-1047Hz", 300, 2000), (">=150Hz", 150, 2000)):
        sel = [r for r in rows if lo <= r["f"] < hi]
        lat = [r["lat"] for r in sel if not np.isnan(r["lat"])]
        R[name] = dict(n=len(sel), first_note_correct=float(np.mean([r["ok"] for r in sel])),
                       exactly_one_note=float(np.mean([r["n_notes"] == 1 for r in sel])),
                       lat_ms_median=pct(lat, 50), lat_ms_p95=pct(lat, 95), lat_ms_max=pct(lat, 100),
                       off_ms_median=pct([r["off"] for r in sel if not np.isnan(r["off"])], 50),
                       off_ms_p95=pct([r["off"] for r in sel if not np.isnan(r["off"])], 95),
                       cents_abs_median=float(np.median([r["cents_abs_med"] for r in sel])),
                       cents_abs_worst=float(np.max([r["cents_abs_max"] for r in sel])))
    out[f"steady_{mode}_confirm{confirm}"] = R

# ---- stickiness: a +/-70 cent slow wobble ----
stk = {}
for s in (0.0, 0.5, 1.0):
    changes = []
    for m in (48, 55, 60, 67, 72):
        n = int(2.2 * SR); t = np.arange(n) / SR
        f = midi_to_hz(m + 0.70 * np.sin(2 * np.pi * 2.0 * (t - 0.1)))   # starts on the note, where the tone starts
        y = add_noise(voice(f) * envelope(n, int(0.1 * SR), int(2.1 * SR)))
        f0, dip, rms, used = track(y, SR, HOP, "multi")
        notes = notes_from_track(f0, dip, rms, SR, HOP, gate=0.01, stick=s)
        changes.append(len(notes) - 1)
    stk[f"stick_{s}"] = changes
out["stickiness_wobble70c_note_changes"] = stk

# ---- bend following: glide and vibrato ----
def follow_error(fm_midi, mode):
    n = len(fm_midi)
    f = midi_to_hz(fm_midi)
    y = add_noise(voice(f) * envelope(n, int(0.1 * SR), n - int(0.1 * SR)))
    f0, dip, rms, used = track(y, SR, HOP, mode)
    k = np.arange(len(f0)); ends = (k + 1) * HOP
    sel = (ends > 0.25 * SR) & (ends < n - 0.25 * SR) & (f0 > 0)
    res = {}
    for delay_ms in (0, 5, 10, 15, 20, 30):
        idx = np.clip(ends - 1 - int(delay_ms * SR / 1000), 0, n - 1)
        err = 100 * (hz_to_midi(f0) - fm_midi[idx])
        e = np.abs(err[sel])
        res[delay_ms] = (float(np.median(e)), float(np.percentile(e, 95)))
    return res, float(np.mean(f0[(ends > 0.25 * SR) & (ends < n - 0.25 * SR)] > 0))

bend = {}
for mode in ("multi", "multi_short", "long"):
    for base in (48, 60, 72):
        n = int(1.5 * SR); t = np.arange(n) / SR
        glide = base + np.clip((t - 0.5) / 0.5, 0, 1) * 2.0           # 2 semitones in 0.5 s
        vib = base + 0.60 * np.sin(2 * np.pi * 5.5 * t)               # +/-60 cents at 5.5 Hz
        for name, fm in (("glide", glide), ("vibrato60", vib)):
            res, vf = follow_error(fm, mode)
            best = min(res, key=lambda d: res[d][1])
            bend[f"{mode}_{name}_midi{base}"] = dict(
                no_alignment_med_p95=[round(v, 1) for v in res[0]],
                best_delay_ms=best, best_med_p95=[round(v, 1) for v in res[best]], voiced=round(vf, 3))
out["bend_follow_cents"] = bend

print(json.dumps(out, indent=1))
