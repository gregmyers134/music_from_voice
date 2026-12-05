"""E2b: cross-talk (TRG-8). (a) Singing fed to trained trigger models: how many
triggers fire by mistake. (b) Beatboxing fed to the pitch tracker: how many
notes start by mistake.

Scope of (a): the trigger models of participants 1 to 8, each fed the first 12
singing excerpts. Each excerpt is scaled so that its loud passages (95th
percentile level) are as loud as that person's typical hit. "No rejection" is
the figure comparable with E2, whose accuracy figures reject nothing."""
import sys, os, json, glob
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from triggers import *
from pitch import track, notes_from_track

avp, voc = sys.argv[1], sys.argv[2]
people = sorted(glob.glob(os.path.join(avp, "Personal", "Participant_*")), key=lambda p: int(p.split("_")[-1]))
L = 10
sing = sorted(glob.glob(os.path.join(voc, "Audio", "*.wav")))[:12]
sing_x = [load(w) for w in sing]
a = dict(seconds=0.0, detections=0, after_reject_2_0=0, after_reject_1_5=0)
b = {c: dict(seconds=0.0, notes=0, hits=0, hits_followed_by_note=0) for c in (2, 8)}
for p in people:
    pid = os.path.basename(p).split("_")[-1]
    data = {c: (load(os.path.join(p, f"P{pid}_{FILES[c]}_Personal.wav")),
                [q for q in load_ann(os.path.join(p, f"P{pid}_{FILES[c]}_Personal.csv")) if q[1] == c]) for c in CLASSES}
    noise = np.median([np.percentile(envelope(x), 10) for x, _ in data.values()])
    thr, typ = person_threshold(data, noise)
    if int(pid) <= 8:
        X, y = [], []
        for c in CLASSES:
            x, ann = data[c]; on, e = detect(x, thr)
            heard = [h for h in (fired(on, w) for w in take_windows(ann, len(x) / SR)) if h]
            for h in heard[:5]:                       # the first 5 takes in which something was detected
                X.append(features(x, on[h[0]], L)); y.append(c)
        m = Model(np.array(X), y)
        for x in sing_x:
            g = typ / np.percentile(envelope(x), 95)      # as loud as this person's typical hit
            xs = x * g
            on, e = detect(xs, thr)
            d = np.array([m.predict(features(xs, t, L))[1] for t in on]) if len(on) else np.zeros(0)
            a["seconds"] += len(x) / SR; a["detections"] += len(on)
            a["after_reject_2_0"] += int(np.sum(d <= 2.0)); a["after_reject_1_5"] += int(np.sum(d <= 1.5))
    ix = load(os.path.join(p, f"P{pid}_Improvisation_Personal.wav"))
    iann = [q for q in load_ann(os.path.join(p, f"P{pid}_Improvisation_Personal.csv")) if q[1] in CLASSES]
    f0, dip, rms, used = track(ix, SR, 128, "multi")
    gate = max(3 * np.percentile(rms, 5), 0.03 * np.percentile(rms, 95))
    for c in (2, 8):
        notes = notes_from_track(f0, dip, rms, SR, 128, gate, confirm=c, stick=0.5)
        on = np.array([n[0] for n in notes]) if notes else np.zeros(0)
        b[c]["seconds"] += len(ix) / SR; b[c]["notes"] += len(notes); b[c]["hits"] += len(iann)
        b[c]["hits_followed_by_note"] += sum(1 for t, _ in iann if np.any((on >= t) & (on < t + 0.15)))
    print(pid, file=sys.stderr, flush=True)
out = dict(
    singing_into_triggers=dict(minutes=round(a["seconds"] / 60, 1),
        triggers_per_min_no_rejection=round(60 * a["detections"] / a["seconds"], 1),
        triggers_per_min_rejecting_unlike_sounds=round(60 * a["after_reject_2_0"] / a["seconds"], 1),
        triggers_per_min_stricter_rejection=round(60 * a["after_reject_1_5"] / a["seconds"], 1),
        note="what rejection levels 2.0 and 1.5 cost in genuine hits is in e2_triggers.json, rejection_n5_L10"),
    beatbox_into_pitch={f"confirm_{round(c * 128 / 44.1, 1)}ms": dict(minutes=round(v["seconds"] / 60, 1),
        notes_per_min=round(60 * v["notes"] / v["seconds"], 1),
        hits_followed_by_a_note_pct=round(100 * v["hits_followed_by_note"] / v["hits"], 1)) for c, v in b.items()})
print(json.dumps(out, indent=1))
