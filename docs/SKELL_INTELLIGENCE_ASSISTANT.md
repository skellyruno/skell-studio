# Skell Intelligence shared assistant — Studio adapter
SkellCore canonical revision 22efa1b56c5e9df44ed7c350dea0526423e5c8dd. This draft adds two read-only tools to Studio's **existing, disabled-by-default, user-approved AI control interface**. No new listener, permission, shell command, audio callback, parameter write, project field or persistent state.

- skell_intelligence_catalog: exact generated 16-product inventory, from SkellCore. Catalog identity is not proof of installed VST3 availability.
- skell_intelligence_context: minimal selected mixer index, tempo and playback state. It is advisory-only, not a valid state-revision token for changes, and has no audio metrics.

Use SkellCore `tools/intelligence/assistant_cli.mjs` for local structured advisory requests. Do not execute a generic assistant action until the native app has validated its own current destination, parameters and explicit confirmation. The existing Studio semantic tool interface and approval rules are unchanged. A full in-app assistant panel, live measurements and applied mixing plans are outstanding. Rust compiler unavailable in local environment; this exact Studio patch has not been compiled. No claim of runnable Windows build.
