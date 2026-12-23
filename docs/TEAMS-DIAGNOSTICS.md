# Audio from Teams or from the chosen output — preview 0.1.18

If you hear the voice but NotchLite receives silence, the point to check is the capture before ASR recognition. 0.1.18 adds a direct choice for the Windows output, as the user requested on 1 December 2026: **Audio output · device name**. No active Teams session is needed. This mode sits alongside the per-process sources and does not become an automatic fallback for them.

## Using the headphones' audio

1. Turn on **Settings > Call assistant** and open the panel by hand, then **Controls**. If it is listening, press **Stop** first.
2. In the same menu as the apps choose **Audio output · device name**. The **default/communications** markers are information about the Windows roles: choose the output on which you actually hear the call.
3. Check the scope shown: **all apps on this output**, microphone excluded. Notifications, other tabs, your own audio played back and a remote echo can come in; speakers are not separated.
4. Confirm **Transcribe** and check the text while a voice is being played. NotchLite does not move Teams audio and does not change the output of other apps: a call played on a different device does not enter the choice.
5. After Stop, you can confirm **Transcribe + AI**. At the end of the question, **Answer** or **Ctrl+Caps Lock** asks for the review and the answer; transcription continues for the following question.

The source stays tied to the exact ID of the chosen device. The name is not a rule for finding another one: a rename does not select a different device, and a change of default does not make it follow another output. Stop, disconnection, invalidation or an error interrupt the work. Restarting needs a new consent, on the same output if available or on another choice made explicitly. The microphone is not opened, the Windows audio settings are not changed and there is no automatic switch from a per-app source to an output source.

## Per-process sources, still available

The initial proposal for a possible call remains the exact process of the render session. If you want to keep this scope, check app, PID and counters. After Stop you can choose **Microsoft Teams · whole app**, when available, and confirm **Transcribe** again. This variant uses a verified Teams ancestor and its children; it is not the mix of the output.

Two entries with the same PID and the same scope apply the same process+children filter, even if they represent different native sessions. Moving only from one to the other does not change what the loopback captures.

## Scope of the whole app choice

The variant uses a Teams ancestor distinct from the exact owner, and its subtree. The Teams/WebView2 chain is limited and verified through creation times; the Teams processes crossed must have the same full executable path. The handles of the processes in the verified prefix stay open to check that they are alive. A launcher outside the prefix does not enter the capture: there is no promise of finding the topmost Windows process or every separate Teams instance.

The option does not appear if no distinct ancestor is verified. A change of owner or identity, or the end of a required process, stops the old listening and needs a new confirmation. There is no implicit switch to a sibling, to another Teams instance or to the whole PC mix.

The scope includes content played by the child processes, which can comprise other Teams sounds. The microphone stays excluded; your own audio played by the app or a remote echo can come in. There is no automatic separation of speakers.

## Reading the counters

In **Controls** you find the session's process and the captured process, maxima since consent, packets and samples. Maxima are on a 0–32768 scale:

| Value | Interpretation and limit |
| --- | --- |
| Source maximum | Meter of the session or output read at refresh, about every two seconds; it can miss a short voice and may not be available |
| PCM maximum | Peak of the samples received from the confirmed filter since the start of the session |
| Last PCM peak | Last packet, which can be silent during a pause |
| Reported silent by Windows | Number of packets with the SILENT flag returned by Windows; distinct from a merely low peak |
| Packets/samples | Capture activity, not proof that it contains the wanted voice |

A level does not identify the voice and does not demonstrate ASR accuracy. Meter and PCM can refer to different instants or volume stages: their ratio is not a calibrated measure of signal loss. A later reading close to zero does not disprove that the voice was audible during the problem.

A positive source maximum with PCM stuck at zero points the check towards filter, scope or conversion, without proving a cause by itself. PCM present without words points instead to the following steps: language, voice threshold, segments and STT results. The maximum since the start does not prove that a voice is arriving at that very instant.

After **Stop**, the last numeric diagnosis stays in memory in Controls until the next consent. This diagnostic memory contains only numbers; the transcriber's temporary files follow the rules described in [CALL-TRANSCRIPTION.md](CALL-TRANSCRIPTION.md). Closing the process also ends the diagnostic memory.

| Message or value | Meaning |
| --- | --- |
| Listening off | Detection has not started a capture |
| No audio received after 12 s | No packets arrive from the confirmed source |
| Silent samples for at least 12 s | No PCM peak above the small signal limit in the window; it can be a pause or a capture problem |
| Audio received, but below threshold | The voice gate has not yet detected enough samples for a spoken segment |
| Segments > 0, results still missing | The local engine is processing; errors and timeouts are reported |
| Empty results | The engine returns empty text; check source, language and profile |
| Session not available | Owner or identity changed: choose again and confirm |

## Command-line diagnostics

The three diagnostics have different purposes:

| Command | What it opens and returns |
| --- | --- |
| `--call-audio-check` | Only metadata and catalogue counts, without capture or printed identifiers |
| `--call-output-list` | Only the list of active render outputs, with exact ID and local name; no capture client |
| `--call-output-check --output-id ID [--seconds 2..30]` | Deliberately opens the loopback of the indicated output for a level check; discards the samples without saving or transcribing them |

The level check sets the requested limit (default: 10 s), then requests Stop. It opens no windows or microphone and does not invoke Whisper or AI. It must receive an ID from the list: it does not choose the first output by itself, does not follow the default and does not move to another output if the ID is not available. The list contains names and local identifiers of the PC: keep them out of Git and remove them from public reports.

Use separate arguments, without interpolating the ID into a shell string. This Python example lists the outputs and asks for an explicit selection; the second command opens the capture only after that choice:

```python
import json
import subprocess
from pathlib import Path

exe = Path(r"C:\path\to\NotchLite\notchlite.exe")

def run_json(args):
    result = subprocess.run(
        [str(exe), *args], shell=False, capture_output=True,
        encoding="utf-8", check=True, timeout=45,
        creationflags=subprocess.CREATE_NO_WINDOW,
    )
    return json.loads(result.stdout)

outputs = run_json(["--call-output-list"])["outputs"]
if not outputs:
    raise RuntimeError("No active output available")
for index, output in enumerate(outputs):
    print(index, output["label"])
index = int(input("Index of the output to check: "))
if not 0 <= index < len(outputs):
    raise ValueError("No valid output selected")
selected = outputs[index]
report = run_json([
    "--call-output-check", "--output-id", selected["id"],
    "--seconds", "10",
])
print(report)
```

Read `completed`, `error`, `listeningObserved`, `packets`, `samples`, `peakPcm` and `silentPackets`. A positive `aboveDigitalSilence` only indicates a PCM peak above the small digital limit, not a recognised word or a correct transcript. A completed technical outcome does not certify that the wanted voice was present. The check's JSON contains only data and counters, not PCM samples; the local name of the output should also be removed before publishing the report.

Source counts are distinct from sessions. For the published catalogue, `selectableSources` is the sum of `activeRenderSessions`, `teamsTreeOptions` and `outputDevices`. Two native sessions, two Teams variants and three outputs make seven choices, not seven native sessions.

Render sessions and communications/ducking events remain clues of a possible call, not consent to listen. The presence of a headset or a speaker does not by itself propose a call and does not start capture.

## Status of the checks

0.1.18 prepares direct capture of the chosen output, but a new menu entry does not demonstrate that the reported Teams call is solved. Build, checks and actual limits are recorded by the coordinator in [output19/STATUS.md](loops/output19/STATUS.md). The coordinator reported **226 local tests and a GNU release build** on still sources, plus a metadata-only check with seven outputs and one native session, without Teams sessions. That check verified the list, without opening a capture. The rejection of a non-existent ID was verified before confirmation, without opening audio.

Later, after the user's explicit choice, the coordinator ran `--call-output-check` on the exact ID of the selected output for 12 seconds. The [sanitised report](loops/output19/OUTPUT-LEVEL.json) records:

| Result | Observed value |
| --- | --- |
| Completed / error | true / none |
| Listening observed | true |
| Elapsed time | 12016 ms |
| Packets / samples | 1198 / 191649 |
| PCM peak | 3977 / 32768 |
| Packets reported silent | 0 |
| Above digital silence | true |

It is real evidence that PCM arrives from the output chosen by the user. The samples were discarded without saving them; microphone, Whisper, AI and GUI were not opened. It is not a test of headphones, of a Teams conversation or of ASR accuracy. The device's name and ID are not included in the public reports. The cause of the earlier silent Teams capture remains distinct from this successful check of the output path.

On this PC the closed copy was updated from 0.1.17 to 0.1.18 with verified backup and hashes; Whisper profile and settings stayed unchanged, without starting the GUI. This local update does not automatically apply to other PCs.

The original call ended before the coordinated diagnosis: hearing the voice while the notice was showing remains the user's report, not disproved by the later almost-zero peaks outside that interval. The record of 0.1.17, with 220 tests and the new Teams source, is [teams18/STATUS.md](loops/teams18/STATUS.md); it is not a test of the output mode of 0.1.18. The earlier ASR and AI replays remain historical.

Sources: [Microsoft render device loopback](https://learn.microsoft.com/en-us/windows/win32/coreaudio/loopback-recording), [Microsoft process loopback sample](https://learn.microsoft.com/en-us/samples/microsoft/windows-classic-samples/applicationloopbackaudio-sample/), [GetProcessId and stream switching](https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nf-audiopolicy-iaudiosessioncontrol2-getprocessid).

## Discontinuities and levels — 0.1.24

Audio reading comes before the device catalogue; while starting, listening or stopping, the catalogue is postponed and its meter is not sampled. PCM counters and levels stay up to date. A 200 ms render buffer is requested without added waiting; a real loss after the first packet still stops the session and needs confirmation, without an alternative source.

0.1.21 stopped with the same error on Realtek after 5079 ms; the 0.1.22/0.1.23 probes completed 12 s. A simultaneous check read the same peak of 39 from the Windows meter and from the PCM. These are not evidence of voice accuracy. Weak PCM is prepared for transcription with gain≤32, without altering these raw levels or the Windows volume. [Current record and limits](loops/capsule23/STATUS.md).
