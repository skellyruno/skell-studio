# Skell Studio — Windows DAW acceptance gates

Status: Engineering checklist, not a declaration of passing tests. Updated 2026-11-12.

## Verified by GitHub Actions

- [x] Core Skell theme and settings-profile unit tests (most recent Windows-check workflow's core-tests job).
- [x] Shared playlist/piano-roll/mixer toolbar migration is committed and source-tested (Skellification v3 workflow).
- [x] Skell labeled workspace navigation is committed and source-tested.
- [x] `os-flp` unit tests passed **123/123**, including container round-trip behavior; integration tests compiled (FLP compatibility workflow).

## Build gate — required before a Windows alpha is shared

- [ ] `cargo check --locked -p os-app --bin skell-studio` succeeds in Windows CI.
- [ ] `cargo build --locked --release -p os-app --bin skell-studio` succeeds with all required bundled instruments.
- [ ] Standalone `skell-studio.exe` opens and renders the original Skell icon, splash and workspace.
- [ ] GPL / third-party notices bundled, with source and license links.

The first confirmed compilation blocker was a non-exhaustive host command match in `plugins/smith/src/editor.rs` (BrowseSample / SampleFit). Fixed by explicitly returning 'unsupported' rather than disabling the instrument. The Windows check is being rerun; additional blockers may remain.

## Workflow and UI smoke checks

| Area | Expected acceptance behavior |
| --- | --- |
| UI resize | 800, 1280, 1920, and 2560 px window widths; 100, 125, 150, 200% DPI; no clipped labels or overlapping click targets |
| Toolbar | ARR / KEYS / RACK / MIX / FILES and F5/F7/F6/F9 shortcuts still act on the right windows |
| Playlist | Drag/trim/stretch clips, scroll, zoom, folder tracks, mute/solo, automation, and track-header renaming |
| Piano roll | Draw, paint, move, resize, duplicate and delete notes; velocity lane, scale highlight and keyboard audition |
| Mixer | Select tracks, move faders, pan, mute/solo, audio meter peak/hold, insert/reorder/remove FX |
| Plug-ins | Load a known VST3, save/reopen, automate parameter, and compare rendered audio with a bypass reference |
| FLP import | Open a **copy** of an actual FL Studio project, inspect MIDI/audio/arrangement, resolve missing assets, save to `.lmn`, reopen |
| Recording | Select device and input, record vocal/audio, inspect resulting clip, monitor latency and audible glitches |
| Export | Render 10 s silence, 10 s sine test and real project; measure peak, channels, sample count and duration |
| Startup safety | Fresh profile, existing upstream profile, missing device, missing plugin, corrupt project: no silent data deletion or upstream update prompt |

## Audio metrics (not yet measured)

- PCM is finite for every processed sample (no NaNs/infinities), and no unexplained clipping or denormals under test.
- Transport seek/loop and buffer change must avoid pops/glitches.
- For playback/recording, report actual configured sample rate, buffer length, total reported latency, and observed CPU.
- Test 44.1 kHz / 48 kHz and multiple buffer sizes on Windows hardware; do not promise 1–4 ms latency without measurement.

## Project safety

- Never overwrite an original `.flp` when importing; save Skell work to a separate `.lmn` path.
- Preserve project model, plug-in IDs, and inherited file-format identifiers until migration is deliberately tested.
- Do not reassign old built-in vendor IDs or rename project extensions solely as cosmetic branding.
- Every commercial release must resolve inherited GPL and third-party obligations first.

## Next implementation order

1. Resolve Windows compiler diagnostics without dropping bundled instruments.
2. Produce a dev executable and collect actual screenshots at multiple sizes.
3. Fix layout defects based on real rendering and interaction.
4. Run audio/FLP/VST3 regression matrix and log baseline failures.
5. Replace remaining inherited identity where not compatibility-sensitive, then ship an internal alpha.

## 2026-11-24 continuation (pending exact-commit CI)

- Input-device generation boundary prevents replay of the previous device's buffered frames; regression covers mono to stereo reopening and closing. Physical ASIO/WASAPI latency and dropout testing remain required.
- Beat slot parser clamps extreme integer values; Tune initializes with restored voice-range settings before publishing PDC; the shared wrapper publishes process-time latency changes in the same callback. Retune remains 0–400 ms with unchanged automation mapping (0 ms = fastest, 100 ms = raw 500). No plugin IDs or state schema intentionally changed.
- FLP unit tests now run as part of the candidate plugin bundle gate and the dedicated workflow responds to relevant PR updates. Recording/FST gates remain independent of a physical audio device.
- Visual acceptance: inspect full-resolution native mixer, piano roll, playlist, rack and browser at 100/125/150/200% scale; verify small labels, inactive controls, meter contrast and pointer interactions. Do not substitute a passing capture job for visual inspection. Preserve approved arrangement and mixer layout.
- Additional Skelly plugins: qualify as external VST3s first. For each candidate require exact source/build provenance, a distinct stable class ID, pluginval, scan/open/close, save/reopen, automation, latency/CPU and audio tests. Do not replace existing stock IDs or add duplicate pitch engines by default. Distribution remains VST3-only; preserve legacy CLAP host support and project loading. Licensing and actual external host testing still open.

## 2026-11-24 visual and packaging follow-up (pending new CI)

- Baseline `35b2fc4`: Windows engineering EXE, full 33-module VST3 suite, pluginval v1.0.4 strictness 5 (GUI tests skipped), three-rate priority host stress, dedicated FLP compatibility workflow and hosted editor compile succeeded. Windows-check recording/FST and new DAW screenshot runs were still in progress when reviewed. The archive-first retirement dry run succeeded without deletion.
- Real baseline native editor images showed no persistent values on Beat, Tune and Compressor knobs and abrupt clipping of Beat bank names. Added opt-in value rendering only for these three, leaving old layouts/parameter IDs/state/DSP intact; cached ellipsized Beat names and clearer thumbnail lines. Capture default and edited controls at 100/150% and 13 stock editors at 100/200%. Inspect actual resulting pixels before accepting visual polish.
- Distribution gate checks AMD64 headers on all 33 VST3 bundles, not only nine priority modules; copies and checks the two previously omitted vendored ML EQ and Skell Tune AGPL notices. This is packaging completeness, not legal clearance.
- Windows preview and full release UI capture still need visual review. Real external DAW editor interactions, recording hardware, actual audio A/B and full FL Studio session reopen remain unverified.

## 2026-11-28 native visual inspection follow-up

- Baseline `317a06c`: exact-source Windows native editor captures (46 PNGs), DAW preview (seven PNGs), VST3 package, hosted editor, FLP and engineering EXE passed. Inspected the actual Beat, Tune and Compressor default/edited views and DAW mixer, playlist and palette; new readouts were visible, but Tune had unused vertical space, Compressor lacked separate grouping, Beat bank names were hidden without hovering and plugin wordmarks were low contrast.
- Compact Tune vertical spacing; grouped Compressor dynamics/knee/routing and explicit sidechain/PDC labels; shared recessed readouts and brighter wordmark; persistent Beat bank label; palette hit clipping; mixer value alignment and track/piano labels. Changes preserve DSP/IDs and existing control order. Exact new visuals require capture and inspection before acceptance.
- Windows input reopen test failed at the first expected nonzero sample because a single 512-frame test push increased its observed block size (priming then requires 1088 frames). Use successive 64-frame callbacks, as declared by the test. Keep old-device silence and new-device stereo assertions; no production input algorithm change in this batch. Recording/FST remain pending until the exact new gates succeed.
- Quick4 offline kit recovered and SHA256 verified; it contains JUCE 8.0.12 and a C++/Debian offline kit, not a Rust toolchain/dependency cache for this DAW. Studio's bundled Master Assistant pins JUCE 8.0.9. Do not substitute the newer version or claim local Rust capture. Use existing native Studio CI capture route for this project.

## 2026-11-28 Skelly stock brand migration (engineering candidate)

- Public stock names use the literal Skelly prefix (36 catalog identities), source-backed Rust plugin metadata and shared wordmarks use Skelly Audio/SKELLY. Existing DSP, CLAP IDs, VST3 class IDs, FL file IDs and state formats are intentionally untouched. Linked descriptors retain their legacy internal names so the existing FL adapters and built-in state code continue to work; public catalog labels, mixer and rack names use the explicit alias table. Historical and new names resolve to the same internal identity. Third-party plugins retain their names.
- All 33 standalone bundle filenames now use Skelly. Renamed output replaces stale generated names only in the build directory. Installation refuses to remove previous installed versions; move backed-up legacy bundles outside the scan folder before installing, because two modules with one class ID may conflict. Never delete CLAP. Host stress and round-trip tests use the new filenames.
- Master Assistant uses the JUCE PLUGIN_NAME property and new editor branding while retaining its existing bundle filename and manufacturer/plugin codes for embedded loading. Plasma is a verified precompiled CLAP payload: its Studio-facing label is renamed but its embedded vendor/name and native editor remain unchanged until original source is available. Original licensing and credits remain intact.
- Exact new Windows builds, full editor captures, alias tests, FLP/FST roundtrips and third-party DAW relocation/recall are required before release; no claim of verified new pixels or external compatibility yet.

- Brand follow-up: Wave, Drum Sampler and Slicer have explicit Skelly editor text; existing stock screenshot assets are retained on disk but not shown as current branded previews (neutral category fallback; user custom pictures unchanged). Factory fixture tests resolve historical Lemon paths and FST adapter selection accepts known renamed instrument descriptors. Master Assistant retains its historical company/bundle metadata to avoid changing embedded identity; its public plugin name and editor brand are Skelly. Full recapture remains required.
