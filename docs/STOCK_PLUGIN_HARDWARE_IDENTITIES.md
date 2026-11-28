# Stock plugin hardware identities — visual milestone

This batch is restricted to stock editor drawing. It does not change plugin IDs, automation, saved states, DSP, layouts, or hit regions. The existing Skelly mark remains shared. Existing curves, meters and room displays retain their meaning. Decorative rails and fasteners are static, not audio measurements.

| Editor | Hardware direction | Accent |
|---|---|---|
| BALANCE | Studio console | #c9d1c5 |
| CHORUS | Dual BBD module | #83c9e8 |
| FAST DISTORTION | Overdrive pedal | #ff925c |
| FILTER | Voltage-controlled filter | #c7df8a |
| FLANGER | Tape flange machine | #65dfd1 |
| FORMULA CONTROLLER | Programmable control module | #b1b8ff |
| PEAK CONTROLLER | Envelope detector | #bceba5 |
| PHASER | All-pass modulation rack | #c7a6f5 |
| SOFT CLIPPER | Valve saturation chassis | #f0bd7a |
| STEREO ENHANCER | Stereo console | #8dd5ff |
| STEREO SHAPER | Matrix patchbay | #9dd8c0 |
| TRANSIENT PROCESSOR | Envelope dynamics rack | #f5d77e |
| VOCODER | Speech filter bank | #b9e792 |
| TAPE | Reel-to-reel chassis | #dca780 |
| HALL | Digital hall processor | #9bbaff |
| DELAY | Echo rack | #e2b376 |
| REVERB | Space processor | #91cbb9 |
| LIMITER | Broadcast peak limiter | #f3b2aa |

## Verification

- Added profile uniqueness and legacy fallback unit test in os-ui.
- Run `cargo test --locked -p os-ui` and the affected plugin tests; use exact-commit Windows build for actual editor captures at 100%, 125%, 150% and 200% DPI, then inspect and correct the native pixels. Keep PR #22 draft until verified.
- QuickView is for the DAW production renderer; stock VST3 editor capture requires the plugin editor check/local native host rather than relying on the DAW gallery.
- This is the first batch of distinct identities; remaining bespoke instruments/effects need their own visual pass. No new screenshot or runtime evidence is claimed by this source change.
