# Independent final oscillator UI review — B1 reassessment

Date: 2026-12-11. Reviewer: Agent14, distinct from original UI implementer Agent07 and B1 implementer/integration owner Agent00. Owned path: this new report only, on `review/oscillator-ui`. The [historical review](oscillator-ui-review.md), commit `5f1d4b84a794a9e27d85493f766dc29050ad4948`, is preserved unchanged.

**Verdict: scoped PASS for the oscillator UI source at `c832cc7d4d9c1d774d86ecada136c6a6da2438e4`, including the unchanged compact-label patch from `88be05b`. B1 is resolved; no remaining source blocker was found in this reassessment.** Final native acceptance remains with the integration owner. This is independent source and scheduling review, not reviewer-run Rust/native testing or scientific re-verification.

## Exact reviewed source

Read the fixed commit directly with `git show` in `/tmp/opencode/physica-oscillator-integration`, without merging or changing production files. Compared it with the historical review baseline `bc7635cdfbf016ff60fe5a84ef558941b39d3b54` and the previously reviewed label patch `88be05b7ff3c1be3ff046f26fa19e85e03f1fbab`. Re-read repository AGENTS and the task's ownership/acceptance follow-up. Inspected the full fixed production `app.rs`, the new regression and relevant existing worker/file/draft regressions, catalog constructors, worker acknowledgement/publication code, and all fixed-commit documentation/status changes.

| Path at `c832cc7` | Git blob | Relation to previous review |
| --- | --- | --- |
| `crates/physica-ui/src/app.rs` | `92323ca914f07250fa648ffd3709db006cf79788` | B1 fix and one regression; replaces `e79a23e7cdba102e7fb8227d331c13969bc5e21c` |
| `crates/physica-ui/src/plot_panel.rs` | `dd654cd6c5e20c0d0241e24724c33657d50efb56` | Identical to reviewed `88be05b` label patch |
| `crates/physica-ui/src/catalog.rs` | `99454a23cb08365f88539248f5fa8a1b148eeddc` | Unchanged |
| `crates/physica-ui/src/scene_view.rs` | `0e8b28ad59415ebe9e8114cb0353274e6e3d3a47` | Unchanged |
| `crates/physica-ui/src/education_panel.rs` | `39688f251805c3163e1a89281f58f686f61bebac` | Unchanged |
| `crates/physica-ui/src/main.rs` | `2e04ffa966b67d6480149f58e64326d602eb7a2a` | Unchanged |
| `crates/physica-runtime/src/worker.rs` | `00af9b5e9dbc6fb31c8038f2a490025f17fb2bf8` | Unchanged |
| `crates/physica-runtime/src/session.rs` | `d4d6f31d72177edac9c30ef705cadf0ba4bc0a28` | Unchanged |
| `crates/physica-project/src/lib.rs` | `13cc7e5949ee7c04d7c85164fc9ededb4fa51135` | Unchanged |
| `crates/physica-classical/src/oscillator.rs` | `05682a725069d354c2172c9b8ff668c9dba094b3` | Unchanged |
| `crates/physica-ui/tests/oscillator_workflow.rs` | `50d39e07a50a2aa1083ac7b43a7679a7c47d5c1b` | Unchanged |
| `crates/physica-ui/tests/scientific_workflow.rs` | `dd55c7c6f57c3f31b1a879dbdd2733b3e7330cc6` | Unchanged |
| `docs/experiments/oscillator.md` | `322ac5aba4374b8f369434034000df85f9b180f9` | Three status/evidence paragraphs updated; experiment equations/presets/limits unchanged |

The historical findings on presets, typed observation-only oscillator geometry, finite scaling, preview bounds/resets, transactional candidate failures, asynchronous file serialization, pendulum comparison and unit-correct plots continue to apply to their identical source blobs. Their previous arithmetic/schema probes were not rerun. The final plot blob still uses `x (m)`, `v (m/s)`, `a (m/s^2)`, `Drive (W)`, `Loss (W)`, `Net (W)`; its observable IDs, dimensions, values, units and descriptive legends are unchanged. No new scientific-source or native-layout claim follows from this reassessment.

## Why B1 is resolved

In fixed `app.rs:153`–`178`, `drain_runtime` passes received previews to `accept_snapshot`, whose only executable statement is `self.snapshot = Some(snapshot);`. The old clean-draft copy from `snapshot.parameters`, `snapshot.metadata.dt_s` and `snapshot.max_steps` is removed entirely. A source probe verified that exact helper body and that the production drain calls it.

Let A be the authored parameters, timestep, optional limit, identity/path and dirty flag. Receiving any snapshot now changes only the presentation snapshot: A is invariant. Consequently an old preview delivered before or after the matching acknowledgement cannot undo that acknowledgement's authored result. The worker's unchanged ack-before-post-command-snapshot order is still permitted; safety no longer depends on which snapshot accompanies an event drain. Preview freshness follows asynchronous publication, while project construction/save reads authoring independently (`app.rs:273`–`322`, `325`–`357`).

I traced all current authoring initialization and update paths; none needs the removed synchronization:

| Path | Fixed source and authoring behavior |
| --- | --- |
| Initial application | `with_context:97`–`121` explicitly selects Pendulum. Successful candidate creation installs model metadata and `select_experiment:417`–`430` calls `accept_project`; parameters/timestep/limit/identity exist before any initial preview arrives. Failed creation leaves a recoverable error and can be retried by selecting a template. |
| Any new template, including same-model presets | Both candidate validation and worker creation precede active replacement; success calls `accept_project:385`–`392`, which copies the complete typed parameter set, exact timestep/optional limit and project identity. The previous path is then cleared. |
| Cross-model open | `apply_opened_project:456`–`459` creates the candidate first, then `accept_opened_project:378`–`382` accepts authoring and path. Failure preserves the previous authored state. |
| Same-model open | `438`–`454` submits the validated DTO without changing authoring. Only its matching successful acknowledgement (`180`–`213`) accepts the submitted project/path. A rejected command retains the previous draft/path. |
| Explicit editing | Metadata controls mutate retained draft entries; timestep/optional-limit controls edit retained fields and set dirty (`654`–`741`). Rendering preserves existing out-of-drag-range values and exact `None`/`Some`. |
| Apply acknowledgement | Apply already submits the authored DTO. Success only recomputes dirty against submitted parameters/timestep/limit (`194`–`204`); it neither reconstructs nor overwrites the draft. A newer draft remains dirty; rejection keeps editable values. |
| Run/pause/step/reset, errors, cancellation, CSV | These paths do not author a new configuration. Retaining current authored inputs is appropriate; reset acts on the worker's accepted configuration, and an unapplied draft remains separate. Save snapshots its DTO from the authored fields; save completion changes only the path/status. |

The production assignment audit found one whole-draft assignment and one direct timestep assignment, both in `accept_project`; the two direct optional-limit assignments are accepted-project copy and the user's checkbox action. Mutable editor references are the additional explicit input paths above. There are exactly two production `SetConfiguration` construction sites (apply and same-model open), no production UI `SetParameters` call, and both `replace_runtime` callers subsequently accept the corresponding project on success. No hidden external configuration or constructor path requires snapshot-based initialization in this scenario.

## Regression assessment and independent scheduling probe

Inspected `old_snapshot_after_open_or_apply_ack_cannot_replace_authored_values_or_saved_project` at fixed `app.rs:1582`–`1634`, plus its real worker-ack and file-worker helpers. It captures an initial harmonic preview, opens a different oscillator configuration through the actual same-model command/ack path, then deterministically delivers that captured preview through the same helper used by runtime draining. It checks the complete authored DTO, path and clean flag, performs an actual known-path save and supported-model reload, and repeats for `None` and `Some(37)` limits. It then exercises clean APPLY with different position/timestep and the opposite optional-limit form, checking complete DTO preservation after the stale preview and a subsequent drain. Complete DTO comparison includes ID/title/description/model identity and all seven typed parameters.

This is meaningful coverage of the reported consumer ordering, without depending on winning a native scheduling race. The actual save/reload is in the OPEN branch; the APPLY branch checks the DTO used by the same save path. The final drain does not explicitly wait for or identify a fresh preview, so it should be described as preservation across a subsequent drain, rather than proof of receipt of a particular post-command snapshot. Neither limitation prevents this regression from detecting B1's authoring write.

The integration owner reports first extracting the old synchronization into the helper and observing this test fail on its `after stale snapshot` assertion: old `x0=0.25`, `h=0.005`, `Some(2000)` replaced accepted `x0=-0.7`, `h=0.002`, `None`. They then removed that block and ran the passing suite. This red/green execution is externally supplied evidence; I did not execute Rust or inspect its raw logs. Existing newer-draft, rejected-configuration, identity/large-optional-limit, candidate failure and full-recording regressions remain in the source.

Independently reran the original source-backed scheduling analysis with two operations (OPEN/APPLY), both `None`/`Some(37)` and all 330 order-preserving interleavings of four worker actions and seven consumer actions. For each operation/limit pair, the worker actions were old-preview publication, configuration, acknowledgement, new-preview publication; consumer actions were snapshot drain/event drain/commit for two frames, then SAVE. The oracle checks accepted authoring at save independently of whichever preview was captured. The probe asserted the exact original synchronization block is present in `bc7635c` and absent from fixed production source, and that the fixed helper writes only presentation state.

```text
Source-backed independent scheduling probe, open/apply x None/Some(37):
  baseline: 1320 interleavings; 16 stale saved-authoring counterexamples
  fixed:    1320 interleavings; 0 stale saved-authoring counterexamples
```

These are reviewer-executed Python 3.14.10 standard-library control-flow probes, not execution of Rust channels, serializers or native windows. The broader source argument is stronger than the finite schedule set: the snapshot transition has no authoring write, regardless of preview payload, pending state or dirty flag. No numerical physics or cumulative work was calculated.

## Execution evidence and limits

Reviewer executed read-only fixed-commit `git show`/diff/stat/line searches, `git ls-tree` for the exact blobs above, full revision resolution, production authoring-site/command searches, the inline Python source/scheduler probe, and `git diff --check bc7635c..c832cc7` (passed). Exact comparisons confirm the historical report is unchanged between `5f1d4b8` and `c832cc7`, and plot/runtime/project/model files are unchanged from the reviewed `88be05b` checkpoint. One malformed read-only Git comparison used a nonexistent path and failed; the corrected revision/path comparisons passed. Staged whitespace/scope checks and this new report's commit are administrative operations. No integration-worktree file was written or merged.

**Lead-supplied results, not reviewer execution:** at `c832cc7`, all 144 workspace tests (141 unit + three integration), formatting, workspace Clippy with `-D warnings` and native build passed. The fixed-commit integration report records those results and the regression's red/green sequence. Earlier native driven cross-model open/run/20 s completion/CSV evidence remains scoped to its earlier binary, as in the historical review. Rebuilt final native verification is underway with the lead; no result is inferred here.

No Cargo/build/tests/Clippy/rustfmt, native launch/dialog/capture, CSV/file workflow, geometry probe, scientific model/reference check, installation, network lookup or subagent was executed by this reviewer in the reassessment. No production/shared-contract/state/task/nightly file or historical review was changed. The recommendation closes B1 for the exact app blob above and retains the earlier source review for unchanged files; it does not claim complete native, release, cross-platform or scientific validation.
