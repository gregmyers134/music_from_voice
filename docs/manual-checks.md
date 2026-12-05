# Checks only a real machine can do

Cloud sessions and CI have no microphone or loudspeaker (`TEST-1`), so some
things can only be checked by the owner on the reference Mac (`TEST-4`). This
file is the written checklist. It grows as features are added.

## Walking skeleton

**Before you start:** headphones on; a quiet room; `cargo run --release -p app`.

| # | Do this | Expect |
| --- | --- | --- |
| 1 | Open the Microphone and Output menus. | Every device macOS offers is listed (`SET-1`). |
| 2 | Leave Buffer at 128 frames and press Start. Allow microphone access if asked. | The "Audio health" panel appears. The input level moves when you make a sound, and no orange notice about silence stays on screen. |
| 3 | Stay silent for ten seconds. | No note appears. If one does, raise Sensitivity until it stops, and note the value. |
| 4 | Hum one steady note for a few seconds. | Its name appears, the line under it says how many cents sharp or flat you are, and you hear a tone at that pitch. |
| 5 | Stop humming. | The note name goes and the tone stops at once (`PIT-7`). |
| 6 | Sing a slow scale up and down. | Each note appears in turn, with no notes in between. |
| 7 | Sing your lowest and your highest comfortable notes. | Both are followed. Note any that are not. |
| 8 | Sing short notes and judge the delay between your voice and the tone. | Short enough to play in time. Say how it feels: this is the first real impression of latency. |
| 9 | Press Stop, choose 64, then 256, then "Let the system choose", pressing Start each time. | Each either starts or says clearly why it cannot (`SET-2`). |
| 10 | While it is running, unplug the headphones or switch the output device in macOS. | The application keeps running. It either carries on through the new output, or stops the audio and says what happened (`SET-7`). Pressing Start again works. |
| 11 | Leave it running for ten minutes at 256 frames, singing now and then. | Dropouts stays at 0 (`PERF-1`, though with no tracks playing yet). "Microphone audio skipped ... to keep the delay short" may rise slowly when the microphone and the output are separate devices, because their clocks differ slightly; write down how many times in the ten minutes. |
| 12 | In System Settings, Privacy & Security, Microphone, switch off access for the program you start it from (Terminal, for example). Start the application again and press Start. Switch access back on afterwards. | Within a few seconds an orange notice says the microphone is delivering complete silence, and names the setting. |

### Figures to write down

From the "Audio health" panel, at a 128-frame buffer, after a minute of
singing. These replace the estimates in `docs/architecture.md`, section 5.

| Figure | Value |
| --- | --- |
| Mac model, and the microphone and output used | |
| Sample rate | |
| Microphone block / Output block | |
| Processor load, average and worst (`PERF-2`) | |
| Dropouts (late blocks, microphone gaps, reported by the system) | |
| Microphone audio skipped | |
| Delay added between microphone and output | |
| Hardware delay, as the system reports it (microphone, output) | |

The round trip (`LAT-3`) is measured by loopback: a test sound played into
the input and the output recorded beside it. The skeleton does not have that
tool yet; it is listed in `TASKS.md`. Until then, the round trip on a Mac can
be estimated as the two hardware delays, plus the delay added between
microphone and output, plus the engine's own delay (about 11 ms for notes at
150 Hz and above, 28 ms below). Do not add the block sizes as well: on macOS
each hardware delay the system reports already includes one block.

### If something goes wrong

- **"The microphone is delivering complete silence"**: macOS has not allowed
  microphone access to the program you started it from (it reports no error,
  only silence), or the microphone is muted. System Settings, Privacy &
  Security, Microphone; then press Stop and Start.
- **"The microphone has stopped delivering sound"** or **"The output has
  stopped asking for sound"**: a stream has stalled. Press Stop, then Start,
  and note what you were doing when it happened.
- **"... does not offer a buffer of ... frames"**: choose another Buffer
  size, or "Let the system choose".
- **"...cannot run at ... Hz"**: the microphone and the output are set to
  different sample rates. Open Audio MIDI Setup and set both to 48,000 Hz.
- **The note never ends**: the microphone is hearing the tone. Use
  headphones, or lower Tone loudness.
