# VIEW-FIT-01 — Pendulum camera fitting

Owner: Agent06. Priority P0, Wave 2. Dependency: RENDER-01. Approved scope and ownership: `.planning/contracts/pendulum-view-fit.md`.

## Reproduction and required behavior

In the native pendulum workbench, change length from 1 to 100 m and apply. The camera was fitted only on the first scene and clamped to at least 8 points/m. Even pressing Fit view leaves a 100 m radius larger than the visible canvas. Returning to a short length can leave the pendulum tiny.

Fit the pivot and full swing with glyph margin at startup, after an accepted length change, or when the fitted canvas resizes. Drag/zoom selects manual framing, preserved across ordinary ticks and same-length resets. Fit view restores fitting. Rejected/unapplied drafts must not reframe the current simulation.

## Deliverables and restrictions

Change only `crates/physica-ui/src/scene_view.rs` and `.planning/reports/pendulum-view-fit.md`. No physics, runtime, parameter-schema, dependency or other task edits. Maintain finite coordinate validation, SI metre labels, zoom anchoring and bounded trails. Reviewer must be independent from the implementer. Agent00 owns serialized Cargo and integration/state updates.

## Verification and completion

Exercise actual egui frames with runtime configuration changes at narrow/wide sizes: 1 → 100 → 0.5 m, loaded large length, resize, manual pan/zoom and Fit recovery. Assert circle/pivot/bob containment with glyph margin. Test pointer anchoring at the new scale. Run targeted UI tests, formatting, workspace tests and clippy; inspect the corrected native 100 m scene. Report exact commands, reviewed source hash, native evidence and limitations before marking verified.

```sh
cargo test -p physica-ui --locked -j 2
cargo fmt --all -- --check
cargo test --workspace --locked -j 2
cargo clippy --workspace --all-targets --locked -j 2 -- -D warnings
cargo build -p physica-ui --locked -j 2
python3 scripts/check_planning.py
```
