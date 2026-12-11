# Independent oscillator UI/code review — Agent14/12

Date: 2026-12-11. Reviewer role is distinct from UI implementer Agent07. Owner: this report only, on `review/oscillator-ui` in `/tmp/opencode/physica-oscillator-ui-review`.

**Verdict: REQUEST CHANGES for one P2 acknowledgement/snapshot ordering defect in same-model open/apply.** Catalog, transactional cross-model replacement, oscillator observation-only rendering, units, preview bounds/reset handling and the inspected workflow evidence otherwise meet the reviewed scenario requirements. This is a scoped source review with independent Python presentation/concurrency probes; it is not native acceptance or a repeated scientific model verification.

## Exact scope and source identities

Read repository/user AGENTS, approved `.planning/contracts/experiment-catalog.md`, `OSC-SCENARIO-01`, Agent07's implementation report, the independent oscillator science report, the complete UI diff `18403255e98da75279d01de212a50bff931898e5..bc7635cdfbf016ff60fe5a84ef558941b39d3b54`, and the resulting production source. Also inspected runtime command/publication boundaries, supported-project dispatch, both complete UI integration test files and all three runnable oscillator examples at the latter commit. Follow-up scope includes the exact compact-axis-title diff and resulting complete plot source at `88be05b7ff3c1be3ff046f26fa19e85e03f1fbab`, read directly from the integration worktree without merging. No production file was edited.

| Path at `bc7635c` | Exact Git blob |
| --- | --- |
| `crates/physica-ui/src/app.rs` | `e79a23e7cdba102e7fb8227d331c13969bc5e21c` |
| `crates/physica-ui/src/catalog.rs` | `99454a23cb08365f88539248f5fa8a1b148eeddc` |
| `crates/physica-ui/src/education_panel.rs` | `39688f251805c3163e1a89281f58f686f61bebac` |
| `crates/physica-ui/src/main.rs` | `2e04ffa966b67d6480149f58e64326d602eb7a2a` |
| `crates/physica-ui/src/plot_panel.rs` | `ad0ee330e24378246e1fd6455e7b13bfa4a0062e` |
| `crates/physica-ui/src/scene_view.rs` | `0e8b28ad59415ebe9e8114cb0353274e6e3d3a47` |
| `crates/physica-runtime/src/worker.rs` | `00af9b5e9dbc6fb31c8038f2a490025f17fb2bf8` |
| `crates/physica-runtime/src/session.rs` | `d4d6f31d72177edac9c30ef705cadf0ba4bc0a28` |
| `crates/physica-classical/src/oscillator.rs` | `05682a725069d354c2172c9b8ff668c9dba094b3` |
| `crates/physica-project/src/lib.rs` | `13cc7e5949ee7c04d7c85164fc9ededb4fa51135` |
| `crates/physica-ui/tests/oscillator_workflow.rs` | `50d39e07a50a2aa1083ac7b43a7679a7c47d5c1b` |
| `crates/physica-ui/tests/scientific_workflow.rs` | `dd55c7c6f57c3f31b1a879dbdd2733b3e7330cc6` |
| `examples/oscillators/harmonic.physica` | `f6d3b5cfa01f489a3fc9996cfd8e7b2e253e1789` |
| `examples/oscillators/damped.physica` | `878da66571ef8706dbc1c96219f76eb85781be2a` |
| `examples/oscillators/driven.physica` | `1748c5754bb0904d7e34fe78388b751391ef93be` |
| `.planning/contracts/experiment-catalog.md` | `bfa6ee6d7e249a04b561507eebffd9e072297844` |
| `.planning/tasks/OSC-SCENARIO-01.md` | `8f797f24afb1a9567c491d60e01c5181598bf2b9` |
| `.planning/reports/oscillator-ui.md` | `880ace51dd23a928cd0aa99f58f441ea2e664e5a` |
| `.planning/reports/oscillator-science-review.md` | `2cc4fcd72473bd32f8fbe44852300b74ba864b24` |
| `docs/experiments/oscillator.md` | `6b18bc8d24beda0f0dd3690665870302550f3409` |

The oscillator, runtime-session and project-dispatch blobs match the previous independent scientific/dispatch review. This report does not reopen its reference-solution, convergence or energy-balance conclusions. Current checks of preset inputs, observable dimensions and UI data flow do not constitute independent scientific re-verification.

Additional reviewed plot source at `88be05b`: `crates/physica-ui/src/plot_panel.rs` is blob `dd654cd6c5e20c0d0241e24724c33657d50efb56`, replacing the table's baseline plot blob. App source at that commit remains exactly `e79a23e7cdba102e7fb8227d331c13969bc5e21c`, so B1 is unaffected.

## Blocker B1 — P2: an old snapshot can replace an acknowledged authoring draft

Locations in the exact blobs above: `app.rs:153`–`175` (separate snapshot/event drains and unconditional clean-draft synchronization), `app.rs:186`–`203` (acknowledgement clears pending state), `app.rs:376`–`390` (opened-project acceptance), and `app.rs:436`–`452` (same-model open). The producer sends `CommandFinished` at `worker.rs:149`–`151` **before** publishing that command's snapshot at `worker.rs:163`.

An acknowledgement identifies a successful command, but it does not identify the generation of a snapshot subsequently consumed by the UI. Once acceptance sets `parameter_dirty=false` and removes `pending_configuration`, `drain_runtime` copies parameters, timestep and optional step limit from any received snapshot. There is no minimum accepted generation, submitted-configuration match, or other barrier excluding snapshots from before that command.

Concrete deterministic scheduling reproduction for the current oscillator scenario:

1. Start a harmonic worker with `x0=0.25 m`, `dt=0.005 s`, `max_steps=Some(2000)`. Queue an open of another oscillator project with `x0=-0.7 m`, `dt=0.002 s`, `max_steps=None`; its path/identity differ. This uses the same-model `SetConfiguration` path.
2. Let UI drain A finish reading snapshots. Before its event drain, let the worker publish an old snapshot (for example from the preceding timer iteration), apply the configuration and send its successful acknowledgement. Suspend it before the post-command snapshot publication.
3. UI drain A consumes the acknowledgement and accepts the opened path, identity and submitted draft. It clears pending/dirty state.
4. UI drain B captures the still-queued old snapshot. The worker may now publish the new snapshot; drain B's already-captured snapshot remains old. Drain B copies the old parameters, `0.005 s` and `Some(2000)` into the authoring draft.
5. SAVE now has the opened project's path/identity and the previous run's numerical inputs. A later new snapshot can correct the displayed draft, but cannot undo a save or an edit captured in this window.

This is a source-proven allowed interleaving, reproduced by the reviewer scheduler probe below, **not** a native/Rust race reproduction or an occurrence-rate measurement. It requires scheduling across the acknowledgement/publication boundary. The same unguarded ordering exists at the baseline for pendulum; the new generic same-model oscillator path inherits it. It is recorded as a current-scenario acceptance blocker because exact authoring/`None` preservation and same-model acknowledgement timing are explicit review requirements, rather than attributed as a newly introduced producer regression. The clean-draft APPLY acknowledgement has the same exposure.

Required outcome: acknowledgement success must not make an earlier-generation snapshot authoritative for authoring. Keeping the authored draft independent of snapshot resynchronization, or gating synchronization until a snapshot belongs to the accepted configuration, can satisfy this within app code. Add a deterministic regression that delays post-command publication and delivers a pre-command snapshot after acknowledgement, then verifies the draft, timestep, `None`/`Some` limit and saved project. No shared contract change is requested.

The existing same-model open test (`app.rs:1237`) verifies the draft immediately after directly handling an acknowledgement and renders `inspector`, which does not drain runtime snapshots. The delayed-ack test (`app.rs:1064`) protects a deliberately newer dirty draft. Neither excludes the clean accepted-draft interleaving above. Passing those tests therefore does not resolve B1.

### Reviewer scheduler probe

Executed inline with CPython 3.14.10, using only the standard library. The full probe first asserted the reviewed source's snapshot-before-event drain, dirty/pending guard, pending removal, and producer ack-before-snapshot order. The following self-contained enumeration reproduces its result; `old/new` stand for the whole parameters/timestep/optional-limit tuple. Atomic high-level drains are a subset of allowed executions of the actual loops, so a counterexample in this subset is sufficient.

```python
import itertools

worker = ['old_snapshot', 'configure', 'ack', 'new_snapshot']
ui = ['snapshot0', 'event0', 'commit0',
      'snapshot1', 'event1', 'commit1', 'save1']
failures = []
for slots in itertools.combinations(range(11), 4):
    wi = ui_index = 0
    s = dict(queue=None, ack=False, pending=True, dirty=True,
             draft='old', identity='old', runtime='old')
    trace = []
    for index in range(11):
        if index in slots:
            action = worker[wi]
            wi += 1
            if action == 'old_snapshot': s['queue'] = 'old'
            elif action == 'configure': s['runtime'] = 'new'
            elif action == 'ack': s['ack'] = True
            else: s['queue'] = 'new'
            trace.append('worker.' + action)
        else:
            action = ui[ui_index]
            ui_index += 1
            frame = action[-1]
            if action.startswith('snapshot'):
                s['captured' + frame], s['queue'] = s['queue'], None
            elif action.startswith('event'):
                s['event' + frame], s['ack'] = s['ack'], False
            elif action.startswith('commit'):
                snap = s['captured' + frame]
                if snap is not None and not s['dirty'] and not s['pending']:
                    s['draft'] = snap
                if s['event' + frame]:
                    s.update(pending=False, dirty=False,
                             draft='new', identity='opened')
            elif s['identity'] == 'opened' and s['draft'] != 'new':
                failures.append(trace + ['ui.save1: stale draft'])
            trace.append('ui.' + action)
assert len(failures) == 4
print('330 interleavings; 4 stale-authoring counterexamples')
print('\n'.join(failures[0]))
```

Observed first counterexample: `ui.snapshot0 → worker.old_snapshot → worker.configure → worker.ack → ui.event0 → ui.commit0 → ui.snapshot1 → worker.new_snapshot → ui.event1 → ui.commit1 → ui.save1: stale draft`.

## Other source findings

- **Catalog and controls:** `catalog.rs:27`–`79` supplies all seven typed SI parameters via domain constructors. Harmonic/damped/driven values and `0.005 s`, 2000/2000/4000 steps match the approved table and model defaults. All share the exact oscillator ID/version. The template enum remains presentation state; stored project identity is ordinary project metadata. Inspector controls iterate metadata IDs, labels, units, bounds and descriptions. Existing values are not clamped during rendering. Invalid/nonfinite authoring returns a recoverable error while the separately stored draft remains available.
- **File/configuration serialization:** all template/apply/open/save/CSV entry points check `require_idle`; UI disables those controls and parameter editing during pending operations. File dialogs and I/O run on the file worker. Supported metadata is resolved before project validation. CSV awaits its matching read acknowledgement and serializes `RecordedRun`, including samples omitted by preview coalescing. Errors, cancellation and disconnection release the operation with recovery text. Run/pause/step/reset commands remain available as in the baseline.
- **Transactional candidate failures:** `replace_runtime` validates the project, applies its complete typed parameters, creates initial state/observations and successfully spawns the candidate before the first assignment to active app state. Failed candidates leave worker, snapshot, metadata, scene, plot, identity, path, template and draft intact. Success replaces the old handle; its joined/dropped worker and private receivers cannot inject old events or snapshots into the new handle. Snapshot is cleared, scene recreated and all plot histories explicitly cleared before accepting identity/path. This also handles generation/revision zero on both workers. Same-model failures keep the original draft/path and runtime configuration; B1 concerns successful acknowledgement followed by stale synchronization.
- **Identity and exact optional limits:** success copies project ID/title/description and the exact `Option<u64>` without reconstruction from slider bounds. Enabling a limit explicitly chooses a default; merely rendering/opening/saving does not. New-template selection clears the prior path. Candidate opens preserve `None`, while same-model open's intended exact-copy behavior remains subject to B1.
- **Oscillator scene boundary:** `oscillator_position` checks exact model ID/version, coherent run identity, simulated provenance, matching finite sample/snapshot time, unique position IDs, LENGTH dimensions, canonical `m` and finite coordinates. The oscillator scene ignores state indices, initial parameters, velocity, force and physical coefficients. The coil, support, rail and fixed-size glyph are screen geometry. Signed positions and support crossings remain valid. Pan/zoom/Fit write presentation state only. Existing pendulum geometric conversion from state is retained baseline behavior; no new oscillator physical-state calculation is introduced.
- **Finite geometry and bounded previews:** world conversion uses finite positive f64 scale and bounded finite screen coordinates before f32 conversion. Fitted scale divides a finite canvas radius by the largest retained observed extent, so enormous finite displacements can be represented without a f32 scale floor. Zoom uses a scale ratio, avoiding overflowing inverse world coordinates, and pan is capped. Nonrepresentable grid ticks are omitted and line counts are bounded. Scene/plot histories cap at 512/2000 points. Generation, new metadata Arc, parameter/session changes and rewind signals break old previews; explicit app replacement clears them even before a new snapshot exists. Tiny canvases below the glyph margin cannot enclose the glyph, as documented.
- **Plot dimensions and pendulum comparison:** selected position/velocity/acceleration read `position_x`/`velocity_x`/`acceleration_x` with LENGTH, L/T and L/T² and `m`, `m/s`, `m/s^2`. Energies use ML²/T²/J; powers use ML²/T³/W. Each rendered axis follows its selected series' label/unit and filters nonfinite/missing/duplicate/incompatible observations. J and W are never overlaid on one selected axis. Separate pendulum/oscillator selections preserve pendulum angle/angular-velocity, energy and small-angle-toggle choices; the pendulum reference is read from `small_angle_reference`, with its limits explained. No local energy, acceleration, reference or work calculation is added to plots.
- **Notes and real controls:** notes explain rightward sign/equilibrium, restoring/damping/drive signs, rad/s versus Hz, DC/inactive drive, initial drive phase, assumptions, finite-time/transient limits, RK4 refinement limitations, and J versus W/cumulative work. Outputs and previews are labelled simulated. There is no placeholder work or other disabled experiment control.

### Compact axis-title patch at 88be05b

The exact production diff changes only six `axis_label()` strings at `plot_panel.rs:162`–`167`: `Displacement x (m)` → `x (m)`, `Velocity x (m/s)` → `v (m/s)`, `Acceleration x (m/s^2)` → `a (m/s^2)`, `Drive power (W)` → `Drive (W)`, `Dissipated power (W)` → `Loss (W)`, and `Net power (W)` → `Net (W)`. Selected-series IDs, values, dimension checks, units, selector/legend descriptions and pendulum labels do not change. The full resulting source confirms the shortened titles still identify the appropriate quantity and unit. No new source blocker is found in this patch. Shorter rotated titles address the reported compact-height crowding mechanism; actual absence of overlap at native chart sizes remains a visual check for the integration owner, not something this source review claims to have executed.

## Independent presentation/schema probes and integration evidence

Executed an inline standard-library probe reading all three actual example JSON files. Independently specified expected values, seven SI exponent vectors/units, model identity/version, timestep, sample limits and provenance were compared with every field: **all three examples and all 21 typed parameter entries passed**. Defaults in `OscillatorParameters` and catalog overrides were separately inspected; this did not use the implementation's serializer as an oracle.

Executed a separate arithmetic probe using `random.Random(1412)`, zero and signed default/boundary positions, ±`1e100`, ±`f64::MAX`, and 3000 signed log-uniform positions with exponents in [-300,308]. For each of four canvas sizes (64×96, 320×160, 717×480, 1488×650 points), checked finite positive fit scale, float32 mass/20-coil coordinates, 12-point mass margins and a 1.1× zoom anchor. **12,036 cases passed**, minimum scale `8.900295e-308` points/m and maximum anchor rounding error `2.893620e-5` points. The expected position/anchor relations were checked in screen space, without oscillator motion/force equations. This is independent presentation arithmetic, not egui tessellation, real pointer events, or Rust execution; it does not certify all possible cameras or viewport sizes.

Inspected the entire final `oscillator_workflow.rs`, including its hand-authored example inputs, as separate integration evidence. It loads all three example projects through supported dispatch, saves/reopens real files, reconstructs workers, completes all 2000/2000/4000 steps with preview snapshots deliberately unread, and compares full recordings against a same-build synchronous session. It checks initial-inclusive sample counts, integer timestamps, provenance, IDs, finite twelve-channel data, dimensions, CSV row/channel counts and authored metadata. The rejection/reset test checks preserved recording/generation/parameters/timestep/`None` on failed reconfiguration. The retained pendulum workflow checks its full recording and published comparison channel. These comparisons check transport/replay consistency, not independent physical reference solutions; the tests do not drive the app's native dialogs or close B1.

UI unit-test source covers real worker configuration/template changes, actual headless egui experiment and plot selector clicks, narrow/wide frames, transactional cross-model failures (including valid DTO/invalid numerical initial observations), finite observed geometry with unrelated unusable state, camera interactions, bounded/reset previews, and retained pendulum camera/comparison regressions. These are implementation-authored tests, not independent verification.

**Externally supplied execution evidence:** the integration owner reported `cargo test -p physica-ui --locked -j 2` passing 45 UI unit tests and three integration tests, including real egui selectors and the retained 100 m pendulum regressions. The review-base gate records that result. The lead subsequently reported 143 workspace tests, formatting, workspace Clippy with `-D warnings` and native build passing at `bc7635c`, before the axis-label patch. Targeted checks for the later patch were still pending when this update was supplied. This reviewer neither ran those commands nor independently inspected their raw logs.

**Externally supplied native evidence, not reviewer execution:** the lead reports an actual native cross-model open of the driven example, completion through 20 s, and a real CSV export independently parsed by their Python check: 4001 samples / 48,012 data rows, all twelve observable units/dimensions/provenance and all seven SI parameters. Native narrow 717×926 and wide 1488×926 views showed schematic/curves without reported errors; ongoing native interaction checks were not declared complete. The native title-overlap finding motivated `88be05b`. These observations support the specific reported journey, not exhaustive native acceptance, and do not exercise B1's delayed same-model acknowledgement schedule. This reviewer did not inspect the native captures or exported CSV.

## Executed checks and limits

Actually executed: `pwd`, `git status --short --branch`, `git log -5 --oneline`, `git rev-parse HEAD 1840325 bc7635c`, exact diff/stat/source reads, `git ls-tree` for the blobs above, repository text searches, `git diff --check 1840325..bc7635c` (passed), `python3 --version`, and the two inline Python commands described above (scheduler probe, schema/geometry probe). The scheduler probe deliberately detects the reported defect; its assertions and expected counterexample count passed. The reproducible compact enumeration above was also executed from this report before commit. Follow-up read-only commands in the integration worktree were `git show --stat --oneline 88be05b`, the exact parent-to-commit plot diff, `git show 88be05b:crates/physica-ui/src/plot_panel.rs`, the implementation-report follow-up diff, `git rev-parse 88be05b`, `git ls-tree 88be05b` for plot/app and `git diff --check 88be05b^..88be05b -- crates/physica-ui/src/plot_panel.rs` (passed). Staging/whitespace verification and committing this report are administrative operations.

Not executed by this reviewer: Cargo/build/tests/Clippy/rustfmt, native launch/display/capture/dialog workflows, GPU/browser/WASM runtime checks, scientific reference script/model tests, installation, external network references, or subagents. Only this report is changed. Integration-owner shared state/task/nightly updates and production fixes remain with the lead.

Acceptance recommendation: resolve B1 and add deterministic acknowledgement/snapshot regression evidence, then reassess the changed app blob. The other findings above are scoped to the recorded source identities and probes. This report makes no cross-platform, native-release, exact conservation, solver accuracy, or complete scenario approval claim.
