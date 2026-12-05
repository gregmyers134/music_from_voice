# Measurements: are the spec's provisional numbers reachable?

- **Date:** 2026-12-05
- **Answers:** spec section 9, Q3
- **Status:** Report for the owner's review. It changes nothing in the spec;
  section 5 lists proposed changes for the owner to accept or decline.
- **Code:** not in this branch. It is on the unmerged branch
  `claude/measure-provisional-code`, commit `b143449`, with the raw results
  under `experiments/results/`.

## 1. Bottom line

The spec has 21 provisional numbers. Short experiments on recorded audio
examined 12 of them.

- **Reachable:** pitch accuracy on clean tones, octave errors, note-off speed,
  and pitch latency. A simple detector already meets these.
- **Need rewording, not more engineering:** three criteria cannot be met, or
  cannot be measured, as written. Note accuracy on real singing is capped
  because even two human experts agree on only 63% of notes under the spec's
  scoring. Bend accuracy during vibrato ignores the detector's unavoidable
  delay. Two hits 85 ms apart hardly occur in real performances.
- **At real risk:** beatbox triggers. A simple approach reached 70% to 87%
  correct, not 90%, and gets better only by listening longer, which costs
  speed. Singing and beatboxing at the same time interfere badly: dozens of
  false triggers and false notes per minute against a target of two.
- **Borderline:** vowel detection is at the 85% target overall, comfortably
  above it below 500 Hz and well below it above 500 Hz.

The pitch-to-note core looks sound. The trigger targets and the "both at once"
requirement are where the plan needs a decision before the architecture is
chosen.

## 2. How much weight these numbers can bear

- **The detectors are simple baselines** written in one session, not the
  product's algorithms. When a baseline meets a target, the target is
  reachable. When it misses, that shows risk, not impossibility.
- **The recordings are not this product's use.** No recordings from the owner
  exist yet, so openly licensed research sets were used: expressive singing
  with lyrics, amateurs' vocal percussion, and trained singers' vowels.
  Someone using this application sings deliberate notes while hearing the
  instrument, which is an easier case than the singing set.
- **Everything is causal.** Each decision uses only audio that had already
  arrived, and times are when the decision could first be made. So the
  latencies are what a real-time engine could achieve before any sound-card
  delay is added.
- **Label timing is imprecise.** Latency on real recordings is measured against
  human-placed labels, which are themselves uncertain by tens of milliseconds.
- **No settings were tuned on one part of the data and tested on another.**
  Settings were fixed in advance or shown as a sweep.

### Recordings used

| Set | What it is | Size used | Licence |
| --- | --- | --- | --- |
| Generated tones | Voice-like tones, glides and vibrato with exactly known pitch and timing | 360 notes, E2 to C6 | Made by the experiments |
| vocadito | Solo singing with notes labelled by two annotators (Zenodo 5578807) | 40 excerpts, 14 minutes, 2,237 notes | CC BY 4.0 |
| AVP, "Personal" part | 28 amateurs each making their own kick, snare, closed and open hi-hat, plus an improvisation (Zenodo 5036529) | about 4,900 labelled hits | CC BY 4.0 |
| VocalSet | 20 trained singers singing scales, arpeggios and long tones on vowels (Zenodo 10200775) | 652 files of "ah", "ee", "oo" | CC BY 4.0 |

## 3. Results at a glance

| Criterion | Target | Measured | Verdict |
| --- | --- | --- | --- |
| `PIT-2` pitch accuracy, clean tones | within 10 cents | worst case 1.1 cents | Reachable |
| `PIT-3` notes correct, real singing | 90% | 29% as specified; 51% with key lock; humans agree on 63% to 66% | Cannot be met as written |
| `PIT-4` octave errors | 1% or less | 0.2% to 0.4% of notes | Reachable |
| `PIT-6` note ends after voice stops | 60 ms | 15 ms median, 17 ms at worst 5% (clean tones) | Reachable |
| `STK-2` stickiness has an effect | changes at 0%, one note at 100% | 16 changes at 0%, 1 at 50% and 100% | Effect shown; one stray change left |
| `BND-4`, `BND-5` bend follows the voice | within 15 / 10 cents | slides: within 8 cents. Vibrato: off by 33 to 38 cents, or under 5 cents once a 15 to 20 ms delay is allowed for | Needs rewording |
| `LAT-2` pitch latency, 150 Hz and up | 25 ms median | 14 ms median (clean tones) | Reachable |
| `LAT-2` pitch latency, 82 to 150 Hz | 40 ms median | 32 ms median (clean tones) | Reachable |
| `LAT-1` trigger latency | 10 ms median | 4.5 ms to detect, plus listening time (see 4.2) | At risk |
| `TRG-6` triggers correct from 5 takes | 90% correct, 5% missed | Listening 10 ms: 70% correct with 4 sounds, 81% with 3; 10% and 7% missed | At risk |
| `TRG-7` two hits 85 ms apart | both detected | Only 7 such hits in the data; at 100 to 150 ms apart, 79% detected | Not measurable yet |
| `TRG-8` singing and beatboxing together | 2 mistakes per minute | 12 to 36 false triggers and 63 to 129 false notes per minute | Far from target |
| `MOD-5` vowel detection | 85% | 85% overall; 90% below 500 Hz; 53% above | Borderline |

Not measured: `KEY-5` (needs melodies labelled with their key; none were to
hand), and `MID-4`, `REC-7`, `EXP-6`, `EXP-8`, which depend on how the product
is built, not on whether the signal processing is possible. `LAT-3`, `PERF-1`,
`PERF-2` and `UI-5` need the reference machine.

## 4. Findings

### 4.1 Pitch

**Clean tones.** A detector that looks at three window lengths at once, and
trusts the shortest one that can see two full cycles, was correct on all 360
notes. Using one long window instead costs about 11 ms: 26 ms median against
14 ms for notes at 150 Hz and above. This is the main thing the architecture
needs to know about pitch: speed comes from short windows for high notes.

| Pitch range | Median latency | Slowest 5% | Target (median) |
| --- | --- | --- | --- |
| 82 to 150 Hz | 32 ms | 34 ms | 40 ms |
| 150 to 300 Hz | 20 ms | 31 ms | 25 ms |
| 300 to 1047 Hz | 13 ms | 16 ms | 25 ms |

**Real singing.** On the singing set, correctly detected notes started a
median of 32 ms after the labelled start, with the slowest 5% at 87 ms or more.
Real note beginnings are softer and messier than generated ones.

**Why `PIT-3` cannot be met as written.** The spec counts a note as correct
only if exactly one note of the right pitch starts in time. Scoring the second
human annotator against the first by that same rule gives 63%. A 90% target
is above what two experts achieve on this material.

| Setup | Correct | Split into several notes | Missing | Wrong pitch |
| --- | --- | --- | --- | --- |
| Second human annotator | 63% | 7% | 13% | 16% |
| Detector as specified (chromatic, stickiness 50%) | 29% | 51% | 8% | 11% |
| Detector, waiting 23 ms before starting a note | 37% | 39% | 11% | 12% |
| Detector, key lock on, singer's tuning removed, 23 ms wait | 51% | 30% | 11% | 6% |

Three things are going on:

1. **Splitting is the main failure.** Singers scoop into notes and pass through
   others on the way, and a fast detector reports each one. Waiting longer
   before committing fixes some of it and costs latency.
2. **Key lock helps a lot** (38% to 51% at otherwise equal settings), which
   supports the spec's emphasis on it.
3. **Unaccompanied singers drift from standard tuning.** The median singer was
   20 cents off, and 29% of labelled notes sat more than 35 cents from any
   semitone. In the application the singer hears the instrument and corrects,
   so this set is harsher than real use.

For 72% of the time inside labelled notes, the right note was sounding. So the
detector is mostly on the right note, but it changes note more often than a
human labeller would.

**Bend.** A detector reports the pitch as it was about half a window ago.
During a slow slide that is invisible. During vibrato the pitch moves fast
enough that 15 to 20 ms of delay shows up as 33 to 38 cents of error. Compared
with the voice 15 to 20 ms earlier, the error is under 5 cents. The detector is
accurate; the criterion forgot the delay.

### 4.2 Triggers

Each person's model was trained on their first few takes of each sound and
tested on their remaining takes from the same session.

**Speed against accuracy.** The onset is detected a median of 4.5 ms after the
labelled start (29 ms for the slowest 5%). The classifier then needs to listen.
Total latency is roughly detection plus listening time.

| Listening time after detection | 5 ms | 10 ms | 20 ms | 40 ms | 80 ms |
| --- | --- | --- | --- | --- | --- |
| 4 sounds, 5 takes each | 67% | 70% | 72% | 78% | 79% |
| 4 sounds, 12 takes each | 70% | 71% | 75% | 79% | 81% |
| 3 sounds, 5 takes each | 80% | 81% | 84% | 86% | 87% |
| 3 sounds, 12 takes each | 83% | 85% | 86% | 87% | 88% |

(Percent of test hits classified correctly. Missed hits, 7% to 10%, are counted
as not correct.)

What this shows:

- **`LAT-1` and `TRG-6` pull against each other.** Meeting 10 ms means
  listening for about 5 ms, where accuracy is lowest.
- **Fewer, more distinct sounds matter more than more takes.** Dropping the
  open hi-hat, which differs from the closed one mainly in how long it lasts,
  adds about 10 points. Going from 5 takes to 12 adds 1 to 3.
- **People differ enormously.** With 3 sounds, 12 takes and 40 ms, the median
  person scored 91%, the best 100% and the worst 43%. 11 of 28 people met the
  spec's target.
- **Improvised playing is harder than isolated hits:** 58% to 67% with 4
  sounds.
- **The simple detector also missed 7% to 10% of hits** and fired about 10
  extra times per minute. Both are above target and are weaknesses of this
  baseline; a better onset detector should improve them.

**Fast sequences (`TRG-7`).** Hits closer than 100 ms are almost absent from
real performances (7 of 1,624). For hits 100 to 150 ms after the previous one,
79% were detected; at 250 ms and more, 96%.

**Singing and beatboxing together (`TRG-8`).** Sung melody fed to trained
trigger models fired 36 false triggers per minute. A stricter rule for
rejecting unfamiliar sounds brought that to 12, but threw away 14% of genuine
hits. Beatboxing fed to the pitch detector started 63 to 129 false notes per
minute, because many vocal drum sounds contain a short voiced, pitched part.
The singing set includes lyrics, whose consonants are percussive, so this is a
harsh test; but hummed "na-na" singing has consonants too.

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

None of these is applied. Each needs the owner's yes or no.

| # | Criterion | Proposal | Reason |
| --- | --- | --- | --- |
| 1 | `PIT-3` | Measure on recordings of deliberate singing made for the purpose ("na", "da", humming, in a stated key, with key lock on). Set the target after scoring a second human labeller on the same recordings. Keep expressive singing as a reported figure, not a pass mark. | 90% is above the 63% two experts reach on expressive singing. |
| 2 | `BND-4`, `BND-5` | Compare the instrument's pitch with the voice's pitch up to 25 ms earlier. | The detector's delay is unavoidable and is already limited by `LAT-2`. |
| 3 | `LAT-1`, `TRG-6` | Choose one: (a) keep both numbers and accept they may not be met together; (b) allow up to 25 ms for triggers; (c) keep 10 ms for a sound to start, and allow the choice of drum to be confirmed a little later. | They trade against each other. Which matters more is a product decision. |
| 4 | `TRG-6` | State the target for three or four clearly different sounds and up to 12 takes, measured on the owner's recordings. | Sound choice moves the result by about 10 points and take count by up to 3. |
| 5 | `TRG-7` | Keep, but test with purpose-made recordings. | Public data has almost no hits that close together. |
| 6 | `TRG-8` | Make each track listen for one thing: a drum track for triggers, a melodic track for pitch. Treat listening for both at once as a later, optional feature. | Measured cross-talk is between 6 and 65 times the target, and the recorder is already organised by track. |
| 7 | `MOD-5` | Apply the 85% target to sung pitches below 500 Hz; report above that without a pass mark. | Vowels are physically hard to tell apart at high pitch. |

Proposals 3 and 6 change what the product does, so they deserve the most
thought. The others only change how success is measured.

One idea for later, not a proposal: a tuning-reference setting, since real
singers sat a median of 20 cents away from standard tuning.

## 6. What the architecture phase should take from this

These are inputs, not decisions.

- Pitch detection wants several window lengths running together, with decisions
  every 3 ms or so. The engine must be able to do that work in real time.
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
3. Long notes: steady, with vibrato, and sliding slowly between two notes.
4. Each beatbox sound on its own, about two per second, 45 takes each. Then a
   30-second pattern at a slow tempo and one at a fast tempo.
5. "Ah", "ee" and "oo", held for three seconds each, at a low, a middle and a
   high note. Then gliding from one vowel to the next on one note.

A precise list, with file names and how to label them, will come with the task
that builds the test corpus.

## 8. Reproducing these numbers

On the branch `claude/measure-provisional-code`, in `experiments/`: install
with `uv sync`, download the recordings with `fetch_data.sh`, then run each
`e*.py` script. Dependency versions are locked in `uv.lock`. The generated
tones use a fixed random seed.
