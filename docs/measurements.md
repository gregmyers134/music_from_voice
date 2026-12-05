# Measurements: are the spec's provisional numbers reachable?

- **Date:** 2026-12-05
- **Answers:** spec section 9, Q3
- **Status:** Reviewed. The owner accepted all seven proposals in section 5 on
  2026-12-05, choosing option (c) for proposal 3. They are applied in
  `docs/spec.md`, section 9, M1 to M7.
- **Code:** not in this branch. It is on the unmerged branch
  `claude/measure-provisional-code`, commit `59de138`, with the raw results
  under `experiments/results/`.

## 1. Bottom line

The spec has 21 provisional numbers. Short experiments on recorded audio
examined 12 of them.

- **Reachable:** pitch accuracy on clean tones, note-off speed, and pitch
  latency on clean tones. A simple detector already meets these.
- **Close, not met:** octave errors. The simple detector made them on 2% to 3%
  of notes in expressive singing, against a target of 1%.
- **Need rewording, not only engineering:** three criteria cannot be met, or
  cannot be measured, as written. Note accuracy on real singing is capped
  because two human experts agree on only 52% of notes under the spec's
  scoring (63% if label timing is given some slack). Bend accuracy during
  vibrato ignores the detector's delay. Two hits 85 ms apart hardly occur in
  real performances.
- **At real risk:** beatbox triggers. A simple approach reached 65% to 84%
  correct, not 90%, and gets better mainly by listening longer, which costs
  speed. Singing and beatboxing at the same time interfere badly: dozens of
  false triggers and false notes per minute against a target of two.
- **Borderline:** vowel detection is at the 85% target overall, comfortably
  above it below 500 Hz and well below it above 500 Hz.

The pitch-to-note core looks sound on clean input and needs care on real
singing. The trigger targets and the "both at once" requirement are where the
plan needs a decision before the architecture is chosen.

## 2. How much weight these numbers can bear

- **The detectors are simple baselines** written in one session, not the
  product's algorithms. When a baseline meets a target, the target is
  reachable. When it misses, that shows risk, not impossibility.
- **The recordings are not this product's use.** No recordings from the owner
  exist yet, so openly licensed research sets were used: expressive singing
  with lyrics, amateurs' vocal percussion, and trained singers' vowels.
  Someone using this application sings deliberate notes while hearing the
  instrument, which is an easier case than the singing set.
- **Every decision is causal.** Each note, trigger and vowel decision uses only
  audio that had already arrived, and times are when the decision could first
  be made. So the latencies are what a real-time engine could achieve before
  any sound-card delay is added. One exception: loudness levels (the noise
  floor and the level below which sound is ignored) were set from each whole
  file, standing in for the calibration step.
- **Label timing is imprecise.** Latency on real recordings is measured against
  human-placed labels, which are themselves uncertain by tens of milliseconds.
- **Settings were not tuned.** They were fixed in advance or shown as a sweep.
  Where a sweep is shown, its best row is the best case on this data, not a
  prediction for new data.
- **These figures were checked independently.** A separate review of the code
  found no use of future audio and no test data leaking into training, but it
  found that the first draft scored several experiments more generously than
  the spec's rules. The scoring was corrected and every experiment re-run. The
  figures below are the corrected ones.

### Recordings used

| Set | What it is | Size used | Licence |
| --- | --- | --- | --- |
| Generated tones | Voice-like tones, glides and vibrato with exactly known pitch and timing | 360 notes, E2 to C6 | Made by the experiments |
| vocadito | Solo singing with notes labelled by two annotators (Zenodo 5578807) | 40 excerpts, 14 minutes, 2,237 notes | CC BY 4.0 |
| AVP, "Personal" part | 28 amateurs each making their own kick, snare, closed and open hi-hat, plus an improvisation (Zenodo 5036529) | about 4,900 labelled hits | CC BY 4.0 |
| VocalSet | 20 trained singers singing scales, arpeggios and long tones on vowels (Zenodo 10200775) | 646 files of "ah", "ee", "oo" | CC BY 4.0 |

## 3. Results at a glance

| Criterion | Target | Measured | Verdict |
| --- | --- | --- | --- |
| `PIT-2` pitch accuracy, clean tones | within 10 cents | worst case 1.1 cents | Reachable |
| `PIT-3` notes correct, real singing | 90% | 32% as specified; 42% at best; two humans agree on 52% | Cannot be met as written |
| `PIT-4` octave errors | 1% or less | 2% to 3% of notes; 1.0% to 1.2% of sounding time | Close, not met |
| `PIT-6` note ends after voice stops | 60 ms | 15 ms median, 17 ms at worst 5% (clean tones) | Reachable |
| `STK-2` stickiness has an effect | changes at 0%, one note at 100% | 16 changes at 0%, none at 50% and 100% | Effect shown |
| `BND-4`, `BND-5` bend follows the voice | within 15 / 10 cents | slides: within 8 cents. Vibrato: off by 9 to 38 cents depending on pitch and method, under 5 cents once the detector's delay is allowed for | Needs rewording |
| `LAT-2` pitch latency, 150 Hz and up | 25 ms median | 14 ms median (clean tones) | Reachable |
| `LAT-2` pitch latency, 82 to 150 Hz | 40 ms median | 32 ms median (clean tones) | Reachable |
| `LAT-1` trigger latency | 10 ms median, 15 ms for 95% | 4.7 ms median to detect, 33 ms for 95%, plus listening time (see 4.2) | At risk |
| `TRG-6` triggers correct from 5 takes | 90% correct, 5% missed | Listening 10 ms: 67% correct with 4 sounds, 78% with 3; 8% and 5% missed | At risk |
| `TRG-7` two hits 85 ms apart | both detected | Only 7 such hits in the data; at 100 to 150 ms apart, 79% detected | Not measurable yet |
| `TRG-8` singing and beatboxing together | 2 mistakes per minute | 15 to 60 false triggers and 63 to 129 false notes per minute | Far from target |
| `MOD-5` vowel detection | 85% | 85% overall; 90% below 500 Hz; 53% above | Borderline |

Not measured: `KEY-5` (needs melodies labelled with their key; none were to
hand), and `MID-4`, `REC-7`, `EXP-6`, `EXP-8`, which depend on how the product
is built, not on whether the signal processing is possible. `LAT-3`, `PERF-1`,
`PERF-2` and `UI-5` need the reference machine.

## 4. Findings

### 4.1 Pitch

**Clean tones.** The detector looks at three window lengths at once. A short
window can name a high note early; a longer window takes over once it has
heard enough. It was correct on all 360 notes. Using one long window instead
costs about 11 ms: 26 ms median against 14 ms for notes at 150 Hz and above.
This is the main thing the architecture needs to know about pitch: speed comes
from short windows for high notes.

| Pitch range | Median latency | Slowest 5% | Target (median) |
| --- | --- | --- | --- |
| 82 to 150 Hz | 32 ms | 34 ms | 40 ms |
| 150 to 300 Hz | 20 ms | 31 ms | 25 ms |
| 300 to 1047 Hz | 13 ms | 16 ms | 25 ms |

These figures are for a detector that starts a note after agreeing with itself
for 6 ms. Some rows in the next table wait 23 ms instead, which adds 17 ms:
32 ms at 150 Hz and above and 49 ms below, both over the `LAT-2` targets. The
accuracy gained by waiting is paid for in latency.

**Why `PIT-3` cannot be met as written.** The spec counts a note as correct
only if exactly one note of the right pitch starts within 100 ms after the
labelled start. Scoring the second human annotator against the first by that
same rule gives 52%. A 90% target is above what two experts achieve on this
material.

| Setup | Correct | Split into several notes | Missing | Wrong pitch | Late |
| --- | --- | --- | --- | --- | --- |
| Second human annotator | 52% | 7% | 33% | 7% | 2% |
| Detector as specified (chromatic, stickiness 50%) | 32% | 40% | 16% | 10% | 3% |
| Detector, waiting 23 ms before starting a note | 38% | 32% | 19% | 8% | 3% |
| The same, with the singer's tuning removed | 39% | 32% | 18% | 7% | 4% |
| The same, with key lock on | 42% | 23% | 20% | 13% | 2% |

Four things are going on:

1. **The rule is sensitive to label timing.** A third of the second annotator's
   notes count as "missing", most of them only because that annotator placed
   the start a little earlier than the first. Allowing a start up to 50 ms
   before the label lifts the human figure from 52% to 63%. The detector's figures barely
   move (32% becomes 29%, and 38% becomes 37%).
2. **Splitting is the detector's main failure.** Singers scoop into notes and
   pass through others on the way, and a fast detector reports each one.
   Waiting longer before committing fixes some of it and costs latency.
3. **Key lock helps on notes that are in the key, and cannot help on the
   rest.** On notes inside the key it lifted accuracy from 40% to 56%. But a
   quarter of the labelled notes fell outside the best-fitting major key,
   and a locked detector can never get those right, so over all notes the
   gain was 3 points (39% to 42%). The key and the tuning correction were
   worked out from each recording's own labels, so these rows are a best
   case.
4. **Unaccompanied singers drift from standard tuning.** The median singer was
   20 cents off, and 29% of labelled notes sat more than 35 cents from any
   semitone. In the application the singer hears the instrument and corrects,
   so this set is harsher than real use.

For 72% of the time inside labelled notes, the right note was sounding. So the
detector is mostly on the right note, but it changes note more often than a
human labeller would. Notes it got right started a median of 38 ms after the
labelled start; that figure leaves out every note it got wrong, so it flatters
the detector.

**Octave errors (`PIT-4`).** A note of the right name in the wrong octave
started inside 2.8% of labelled notes with the settings as specified, and 1.9%
when waiting 23 ms. Measured by time, the wrong octave was sounding for 1.0%
to 1.2% of the time. Either way the simple detector is at or above the 1%
target on this material. Clean tones had no octave errors.

**Bend.** A detector reports the pitch as it was about half a window ago.
During a slow slide that is invisible: the error stayed within 8 cents. During
vibrato the pitch moves fast enough for the delay to show.

| Vibrato of ±60 cents at | Longer window preferred | Shorter window preferred | Once the delay is allowed for |
| --- | --- | --- | --- |
| 131 Hz | 33 cents | 33 cents | 3 cents (15 ms) |
| 262 Hz | 37 cents | 17 cents | 4 cents (10 to 20 ms) |
| 523 Hz | 38 cents | 9 cents | 3 cents (5 to 20 ms) |

(Error exceeded 5% of the time. Typical error is about a third lower.)

So the detector is accurate, and most of the vibrato error is delay. How much
delay is partly a design choice. Preferring the shortest window cut the error
at high pitch from 38 cents to 9, but it also made occasional gross errors on
low clean tones (single readings more than an octave out), which is why the
baseline preferred longer windows. Matching the window to the note being sung
is the thing to design for.

### 4.2 Triggers

Each person's model was trained on their first few takes of each sound and
tested on their later takes from the same session. A take is correct when
exactly one trigger fires and it is the right one, as the spec's scoring says.

**Speed against accuracy.** The onset is detected a median of 4.7 ms after the
labelled start. The slowest 5% take 33 ms or more, and one detection in five
comes more than 15 ms after the label, so the `LAT-1` limit for 95% of hits is
missed before the classifier has listened at all. (Label timing is uncertain,
and the 8% of takes that were not detected are left out of these delays.) The
classifier then needs to listen. Total latency is roughly detection plus
listening time.

| Listening time after detection | 5 ms | 10 ms | 20 ms | 40 ms | 80 ms |
| --- | --- | --- | --- | --- | --- |
| 4 sounds, 5 takes each | 65% | 67% | 69% | 74% | 75% |
| 4 sounds, 12 takes each | 69% | 70% | 74% | 77% | 80% |
| 3 sounds, 5 takes each | 76% | 78% | 79% | 82% | 82% |
| 3 sounds, 12 takes each | 80% | 81% | 83% | 83% | 84% |

(Percent of test takes that were correct. Missed takes, 4% to 8%, and takes
where the detector fired twice, about 5%, both count as not correct. Two of
the 28 people did not have enough takes for the 12-take rows.)

What this shows:

- **`LAT-1` and `TRG-6` pull against each other.** Meeting 10 ms means
  listening for about 5 ms, where accuracy is lowest.
- **Fewer, more distinct sounds matter more than more takes.** Dropping the
  open hi-hat, which differs from the closed one mainly in how long it lasts,
  adds 4 to 11 points. Going from 5 takes to 12 adds 1 to 5.
- **People differ enormously.** With 3 sounds, 12 takes and 80 ms, the median
  person scored 90%, the best 96% and the worst 54%, and 10 of 26 people met
  the spec's target. With the spec's own setup (4 sounds, 5 takes) nobody met
  it at 10 ms, and 4 of 28 did at 40 ms.
- **Improvised playing is harder than isolated hits:** 55% to 65% with 4
  sounds.
- **The simple onset detector is itself a weakness.** It missed 8% of takes
  and fired twice on another 5%. A better onset detector should improve both,
  and would lift every figure in the table.
- **The test is smaller than `TRG-6` asks.** The spec wants 40 test takes per
  sound; this data gave a median of about 22 per person and sound.

**Fast sequences (`TRG-7`).** Hits closer than 100 ms are almost absent from
real performances (7 of 1,624). For hits 100 to 150 ms after the previous one,
79% were detected; at 250 ms and more, 96%.

**Singing and beatboxing together (`TRG-8`).** Sung melody fed to trained
trigger models fired 60 false triggers per minute. Rejecting sounds unlike any
trained one brought that to 40 at almost no cost, and a stricter rule brought
it to 15 but threw away 11% of genuine hits. Beatboxing fed to the pitch
detector started 129 false notes per minute as specified, and 63 when waiting
23 ms, because many vocal drum sounds contain a short voiced, pitched part.

This was a smaller test than the others: 8 people's trigger models, each fed
12 singing excerpts made as loud as that person's hits. The singing set
includes lyrics, whose consonants are percussive, so it is a harsh test; but
hummed "na-na" singing has consonants too.

### 4.3 Vowels

Classifying each 23 ms of sound as "ah", "ee" or "oo":

| | All pitches | Below 500 Hz | Above 500 Hz |
| --- | --- | --- | --- |
| Never heard this singer | 85% | 90% | 53% |
| After hearing one long tone per vowel from this singer | 86% | 88% | 72% |

- At high pitch the voice's harmonics are too far apart to show the mouth
  shape, so vowels blur together. This is a property of the voice, not of the
  method.
- The quick calibration in `MOD-6` helped high and very low notes and hurt the
  middle, because one calibration note per vowel does not cover other pitches.
  A calibration that samples several pitches would be the thing to try.
- These are trained singers in a studio. Half of them (10 of 20) reached 85%
  without calibration.

## 5. Proposed changes to the spec

The owner accepted all seven on 2026-12-05, with option (c) for proposal 3.
The spec's own wording is in `docs/spec.md`, section 9, M1 to M7.

| # | Criterion | Proposal | Reason |
| --- | --- | --- | --- |
| 1 | `PIT-3` | Measure on recordings of deliberate singing made for the purpose ("na", "da", humming, in a stated key, with key lock on). Let a note start up to 50 ms before its label. Set the target after scoring a second human labeller on the same recordings. Keep expressive singing as a reported figure, not a pass mark. | 90% is above the 52% two experts reach on expressive singing, and part of their disagreement is only label timing. |
| 2 | `BND-4`, `BND-5` | Compare the instrument's pitch with the voice's pitch up to 25 ms earlier. | A detector always lags a little, and `LAT-2` already limits how much. The architecture should aim for less at high pitch. |
| 3 | `LAT-1`, `TRG-6` | Choose one: (a) keep both numbers and accept they may not be met together; (b) allow up to 25 ms for triggers; (c) keep 10 ms for a sound to start, and allow the choice of drum to be confirmed a little later. | They trade against each other. Which matters more is a product decision. |
| 4 | `TRG-6` | State the target for three or four clearly different sounds and up to 12 takes, measured on the owner's recordings. | Sound choice moves the result by 4 to 11 points and take count by up to 5. |
| 5 | `TRG-7` | Keep, but test with purpose-made recordings. | Public data has almost no hits that close together. |
| 6 | `TRG-8` | Make each track listen for one thing: a drum track for triggers, a melodic track for pitch. Treat listening for both at once as a later, optional feature. | Measured cross-talk is between 7 and 65 times the target, and the recorder is already organised by track. |
| 7 | `MOD-5` | Apply the 85% target to sung pitches below 500 Hz; report above that without a pass mark. | Vowels are physically hard to tell apart at high pitch. |

Proposals 3 and 6 change what the product does, so they deserve the most
thought. The others only change how success is measured.

No change is proposed for `PIT-4`. The baseline missed it on expressive
singing, but not by much, and it should be measured again on deliberate
singing before anyone decides the 1% target is wrong.

One idea for later, not a proposal: a tuning-reference setting, since real
singers sat a median of 20 cents away from standard tuning.

## 6. What the architecture phase should take from this

These are inputs, not decisions.

- Pitch detection wants several window lengths running together, with decisions
  every 3 ms or so, and a way to choose the window that suits the note being
  sung. The engine must be able to do that work in real time.
- A note should not be started on the first reading. How long to wait is a
  direct trade between split notes and latency, so it should be adjustable.
- Trigger detection needs a classifier that learns from a handful of examples,
  on the user's machine, in a moment. Its accuracy is the largest technical
  risk in the product.
- The engine should be able to switch what it listens for per track.
- Every figure here came from running detectors over files with no microphone,
  which is the arrangement `TEST-1` asks for. It worked well and should be kept.

## 7. Recordings needed from the owner

Agreed in spec section 9, Q6. About 15 minutes of recording, with the
microphone that will be used, saved as unprocessed WAV files:

1. 30 seconds of the room with nobody making a sound.
2. A scale up and down, one note per beat at 90 beats per minute, three times:
   on "na", on "da", and hummed. Then a simple tune sung the same three ways.
   Note down the key of each.
3. Long notes: steady, with vibrato, and sliding slowly between two notes.
4. Three or four clearly different beatbox sounds, each on its own, about two
   per second, 55 takes each (12 to train on and at least 40 to test with).
   Then a 30-second pattern at a slow tempo and one as fast as is
   comfortable, for the hits that come close together.
5. "Ah", "ee" and "oo", held for three seconds each, at a low, a middle and a
   high note. Then gliding from one vowel to the next on one note.

A precise list, with file names and how to label them, will come with the task
that builds the test corpus.

## 8. Reproducing these numbers

On the branch `claude/measure-provisional-code`, in `experiments/`: install
with `uv sync`, download the recordings with `fetch_data.sh`, then run each
`e*.py` script. Dependency versions are locked in `uv.lock`. The generated
tones use a fixed random seed.
