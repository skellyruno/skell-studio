# Stock editor hardware identities — second milestone

Extends the initial 18 profiles with 13 additional ones. Custom EQ, Wave, Beat and Plasma layouts are deliberately not replaced by a generic layout. Existing parameter IDs, state, window size and hit regions are unchanged. New physical dials, switches and fader caps are paint-only. Limiter outlines use the existing measured peak history. No new audio-thread work. Delay's About menu test now matches the branded text.

- CITRUS: Analog FM console, accent #dcba93
- TRIO: Three-oscillator synthesizer, accent #bcd2f0
- CHOP: Sampling workstation, accent #f2c6a0
- DROP: Spectral analysis workstation, accent #b6e7e7
- DRUM SAMPLER: Drum-machine chassis, accent #f5c49f
- SAMPLER: Vintage sampler, accent #afccae
- SLICER: Editing console, accent #f1b9d0
- PRESS: Optical dynamics rack, accent #e4c69b
- PULP: Filter module, accent #d8e6a0
- SMITH: Additive synthesizer, accent #c8b9f0
- TESLA: Audio editing workstation, accent #a0d8fb
- COMPRESSOR: Analog compressor, accent #f6bdad
- TUNE: Pitch processor, accent #a6f0d4

Added a four-DPI canvas paint regression test (100/125/150/200%). It is not visual inspection of full editors. Run core tests, Windows VST3 bundle and native editor verification before merging. The recovered JUCE offline kit does not supply the Rust compiler, Cargo registry or Windows runtime required by Skell Studio. No screenshots are claimed for this commit.
