# Pendulum integration checkpoint — 2026-12-11

## Recovered comparison / selector checkpoint

Continuation worktree: `/tmp/opencode/physica-wave3-completion`, branch `integrate/wave3-completion`, recovered product `0ddfae0`. The original `/home/convulsive/Documents/Default Project` and its uncommitted README edit were preserved. Independent review `7e67159` was recovered from its reviewer branch and integrated as `9a76f2d`. All 15 source SHA-256 values in `pendulum-comparison-review.md` were checked against this continuation and matched.

- `CARGO_TARGET_DIR='/home/convulsive/Documents/Default Project/target' cargo test --workspace --locked -j 2`: 99 unit tests + 1 scientific-workflow integration test passed.
- Workspace clippy with `--all-targets --locked -j 2 -- -D warnings` and `cargo fmt --all -- --check` passed. Cargo compilation is serialized across worktrees.
- Native Wayland execution of the recovered debug binary displayed both angle/reference curves over simulated time; `/tmp/opencode/physica-wave2-angle.png` was inspected. Angular-velocity selection with rad/s axes and separate energy graph also rendered. This does not yet certify every control interaction or layout.
- User then reported the 100 m pendulum does not fit. Source confirms a minimum of 8 points/m and fit-only-once behavior; pressing Fit cannot overcome that floor. VIEW-FIT-01 is the approved correction, with native long/short-length acceptance still required. This concrete defect keeps SLICE-04 in progress.

The records below remain historical evidence for the previous file-workflow checkpoint. Temporary screenshot/project paths can disappear after host cleanup; source and reports are retained in Git.

Owner: Agent 00. Reviewed source: UI `f281521`, runtime/model `ecb165c`, plus the analysis/export corrections identified by hashes in `recovery-final-review.md`. Independent review `932bb03` was integrated as `30b41db`.

## Accepted evidence

- `cargo test --workspace --locked -j 2`: 86 unit tests and one scientific workflow integration test passed.
- `cargo fmt --all -- --check`, workspace clippy with `-D warnings`, and native debug UI build passed.
- WASM compilation of core, integrators, classical and analysis passed. This is numerical-kernel compilation, not a browser application.
- Independent Agent 12/14 closed REC-01–05 for the named reproductions and found no new blocker in the file workflow. Its source hashes and limits are recorded in `recovery-final-review.md`.
- Actual Wayland window: pendulum, trail and separate angle/energy graphs inspected at 717×926 logical pixels. Save through the native chooser created `/tmp/opencode/physica-live-recovery.physica`; reopening it reset the run to t=0 with one initial observation and preserved parameters.
- Actual Ctrl+Shift+E export created `/tmp/opencode/physica-live-recovery.csv`. Python's CSV parser verified 1473 timestamps, 7365 variable rows, t=0 through 14.72 s, five variables, parameter JSON and simulated provenance.
- While a second Open chooser remained visible, the displayed simulation advanced from t=32.58 to 61.05 s and plots changed. The egui event loop remained responsive. Dialog cancellation returned control. No compositor unresponsive warning occurred in this run.

Screenshots inspected: `/tmp/opencode/physica-recovery-saved.png`, `physica-recovery-reopened.png`, and `physica-recovery-running-dialog-{a,b}.png`. Temporary captures are local evidence and may not survive host cleanup. The attempted wide capture showed a different terminal and is **not** visual evidence for a maximized Physica window. The test application subsequently exited successfully during the server restart.

## Gate scope and remaining work

Physics/architecture/integration and the tested file workflow pass for this pendulum checkpoint. No release, Windows/macOS execution, signing, general error guarantee, full-process memory bound or browser UI is claimed. Plot variable selection and a visible numerical/analytical comparison remain before the full Wave 2 exit; `SLICE-04` remains in progress. Oscillator implementation stays behind that exit. The spring-oscillator and cooling contracts remain specifications only.
