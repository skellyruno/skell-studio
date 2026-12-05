# Skell Studio repository consolidation — 2026-12-01

## Verified release-candidate baseline

PR #22 was fast-forwarded from a747ac304e1c3830a0d906b85f367305ce5480ec to 9dd00d4a36c5a5d69d9498582a11f4ce71d74487, preserving the ten commits from the performance/engine/theme work. PR #24 is merged by ancestry; PR #25 and PR #26 are closed and their commits remain in the candidate. No main merge or history rewrite. Preview run 46599942622 succeeded; 32 distinct native renderer screenshots reviewed, PE SHA-256 b58e0d3bb87ac97e711d600c1d2a0224c467a03cff09c7296f0358625552073e. Full release-candidate gates are separate; physical devices and interactive performance still require testing.

## Active-tree cleanup proposal

- Remove the retired ML Plasma source subtree and unused picker artwork, about 64.6 MiB of uncompressed files from the earlier locked source archive. This reduces the active checkout/source package, not historical Git storage.
- Keep legacy missing-plugin identity and saved project bytes; do not substitute or erase the old plugin state. The last verified pre-cleanup tree is 9dd00d4a36c5a5d69d9498582a11f4ce71d74487; original licences, attribution and source are preserved there.
- Remove four one-shot workflows that pushed directly to main, and the five transformation/import scripts used only by those retired workflows. Historical workflow and script contents remain recoverable at the baseline commit.
- Remove obsolete Plasma bundle build configuration and its active marketing card; preserve dated changelog, archived research and attribution.
- Keep Master Assistant, native plugin SDKs, factory assets, compatibility tests, documentation and all currently used DSP.
- Consolidate the already-tested offline Rust recovery workflow from PR #23 into this cleanup. Keep the full release and manual engineering workflows, avoid automatic duplicate engineering EXE builds on candidate pushes, and cancel only superseded PR preview checks.
- Extend the archive-first branch-retirement allowlist with exact verified December branch tips. No deletion is automatic, no divergent refs are touched, and any retirement requires current ancestry and verified archive tags.

## Merge conditions

Run the source hygiene checks, locked workspace metadata, build and regression gates on the actual cleanup revision before moving the release candidate again. Keep main and release builds protected. Do not rewrite historical commits, delete unrelated branches, or erase licences or user project files. This is an active-tree cleanup, not a claim of reclaimed remote Git history storage.
