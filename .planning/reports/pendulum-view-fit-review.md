# Pendulum view fit independent review — Agent14

Verdict: **PASS for source review and independent Python numerical checks. No concrete blocking defect found in the reviewed camera change.** This verdict does not assert compilation, passing Rust tests, or native GUI acceptance; those checks belong to Agent00 and were not available to this reviewer when the report was finalized.

## Scope and exact source

- Reviewer: Agent14, independent of implementation Agent06. Branch/worktree: `review/pendulum-view-fit`, `/tmp/opencode/physica-camera-review`.
- Stable integrated commit reviewed: `6794291d5ba2eaaa1118ac47c620b18aecb44ef2`.
- Implementation commit: `4f6124481b2fb09b41a351487bdc0226d4173b4a`. Its scene source, implementation report, contract, and app are identical to the corresponding files at the integrated commit.
- Reviewed `crates/physica-ui/src/scene_view.rs` source blob: `2cc152d6346ed1c347c18cb02897c3403ed8de49`. All scene line references below refer to this blob.
- Approved contract blob: `d89ea0c1dd628a0ab33e2ad1f3b76273750d87a5`; reviewed implementation report blob: `2873bf8d51bb256c81b871c736f1e9800e230766`.
- Baseline: `fde890f7f14dd0da4e51c78850d715086dc41d29`; baseline scene blob: `1a4d9322ab7d099874bbbbf1e5a9c4e292d941e6`. App blob remains `07bd24404413fd04c7e63f19fe3064a9d97a6766`, as inspected during the baseline flow review.
- Final patch review was limited to the pinned scene source, approved contract, and implementation report. No in-progress implementation worktree files were inspected. The original scientific comparison review is outside this presentation review.
- Owned change: this report only. No Cargo commands, builds, installs, product edits, subagents, or native GUI execution. Registry/state/nightly integration records remain Agent00's responsibility.

## Baseline defect and geometry result

The baseline clamps Fit to at least 8 points/m, so L=100 m has at least an 800-point full-circle radius. It also fits only initially or on a button click; accepted length changes and canvas resizing do not refit. After fitting 100 m at that floor, returning to 0.5 m leaves a 4-point rod. These causes match the user reproduction.

The patch fits the allocated canvas after its wrapped toolbar, using positive finite f64 points/metre without an artificial lower floor (lines 99–120). For shortest canvas side d, its proposed circle radius is `min(0.38*d, d/2 - 16)` points. Capping scale at 2000 can only reduce the radius. With the pivot centered, the independent geometric acceptance condition is `L*scale + 10.5 <= d/2`, where 10.5 is the bob's 10-point radius plus half its 1-point outline. Both terms have units of points. The patch's 16-point clearance exceeds this requirement and also encloses the pivot's 7-point outline plus half its stroke (lines 467–478).

The four cardinal extrema bound every angle of the full circle, independently of the current release angle. The world-to-screen mapping preserves +x right and flips world +y to screen up; the bob remains `(L*sin(theta), -L*cos(theta))` metres. Snapshot validation, positive finite length checks, finite world/screen checks, the 512-point preview bound, generation/trail clearing, and simulated provenance labeling remain intact. No model, runtime, parameter, or dependency change is introduced by this patch.

No additional requirement is imposed for canvases too small to enclose the glyph margin. The documented retention of the previous finite camera when the fit radius is nonpositive is consistent with the stated limitation.

## Camera lifecycle and pointer math

| Requirement | Source-review result |
| --- | --- |
| Accepted length and first valid scene | `last_length_m != Some(scene.length_m)` operates only on validated snapshot geometry; its initial `None` restores fitting on the first valid scene (lines 89, 104–120). Empty/invalid snapshots never replace the tracked length. |
| Arc/generation independence | Camera mode does not inspect parameter Arc identity, runtime generation, revision, or simulation time. Those values continue to clear trails independently. Same-length ticks, resets, and unrelated configuration changes preserve a manual camera. |
| Fitted resize | Every fitted frame recomputes scale from the newly allocated canvas and resets pan to zero. This also accounts for toolbar wrapping and panel-driven canvas changes without a stale size cache. |
| Manual resize | Finite drag and accepted nonzero scroll select manual mode (lines 176–229). Subsequent same-length frames skip fitting, including after resize. |
| Fit restoration/new length | The actual Fit button or a changed accepted length restores fitted mode; later resizing continues to fit. |
| Zoom at small scale | The camera uses a new/old scale ratio with screen offsets, avoiding an intermediate inverse-world coordinate. For pointer offset q and old pan p, `p_new = q - (q-p)*(scale_new/scale_old)`, so the same world anchor maps back to q before screen rounding or the existing pan limit. Both screen axes use the same identity despite the world-y sign flip. |

Zoom retains the existing upper scale and pan limits; underflow/nonfinite candidate scales are rejected. The finite positive camera invariant is maintained by initialization, checked fitting, and checked zoom. Pointer anchoring is scoped to cases where the existing pan bound does not clip the requested pan; all independent cases below remain within it.

Grid axes are drawn before tick generation (lines 294–328). Extreme world bounds are clamped to representable values, unrepresentable nice intervals return before painting ticks, and at most 81 candidates per axis are visited. Nonfinite tick products are rejected by `world_to_screen`. Omitted extreme ticks therefore do not remove the axes or impose a new camera floor.

## Independent Python numerical evidence

Executed Python 3 standard-library checks against the pinned constants and formulas, using separate geometric acceptance inequalities, sampled full-circle positions, f32 screen/pan rounding via `struct`, and a 100-digit `decimal` inverse/projection oracle for pointer anchoring. This is arithmetic verification, not execution or type checking of the Rust implementation.

- Representative **canvas** sizes: 240×320, 900×500, 304×400, 1184×650, and 96×180 points. These are numerical cases, not measured native rectangles; 96 points exercises the explicit margin branch.
- Lengths: 1, 100, 0.5, 500, 10⁶, 10¹², 10¹⁰⁰, 10²⁰⁰, and `f64::MAX` metres. The last three are explicitly named by the patch's regressions/report.
- Geometry: 5 canvases × 9 lengths × 4096 equally spaced circle angles = **184,320 projected points**. All scales were finite and positive. All projected bob centers retained at least **16 points** of edge clearance after f32 projection, exceeding the independently required 10.5 points. A high-precision `L*scale + 10.5 <= d/2` check also passed for every canvas/length pair.
- Zoom: **720 checks** covering two off-center anchor positions, zero/nonzero initial pan, and scroll values +80, −80, +1600, −1600. Independently reconstructing the old world anchor in Decimal and projecting with the new camera gave maximum error **0.0000152587890625 points**, below 0.001. This includes `f64::MAX` fits and avoids using the implementation's ratio formula as the acceptance oracle.
- Grid: 35 fitted cases over the same canvases and lengths 100, 500, 10⁶, 10¹², 10¹⁰⁰, 10²⁰⁰, `f64::MAX`. 32 yielded finite nice tick intervals; 3 extreme cases omitted unrepresentable ticks. The largest candidate count was 13 per axis, within the source's cap of 81. Axis preservation was confirmed statically from paint order, not by executing a painter.

Selected fitted scales, independently checked against the geometric bound:

| Length (m) | 240×320 canvas, points/m | 900×500 canvas, points/m |
| --- | ---: | ---: |
| 100 | 0.912 | 1.9 |
| 10¹⁰⁰ | 9.12e-99 | 1.9e-98 |
| 10²⁰⁰ | 9.12e-199 | 1.9e-198 |
| `f64::MAX` | 5.0731683974e-307 | 1.05691008279e-306 |

## Regression source assessment and execution limits

The added tests establish observable properties rather than merely asserting the implementation's fit formula:

- `render_frame` inspects actual egui output shapes for canvas, pivot, bob, axes, and grid bounds (lines 728–815). Assertions check containment of the painted bob and a 21×21-point glyph rectangle, plus transformed full-circle extrema. Reusing the transform helper for extrema is supplemented by existing hard-coded transform/convention checks and the independent Python geometry oracle above.
- Runtime `SimulationSession::configure` produces 1→100→0.5 m snapshots at 320×480 and 1200×720 test frame sizes; four cardinal release angles inspect painted bob positions. Length changes after manual zoom must restore fitting (lines 936–976).
- Actual egui drag events verify manual displacement and preservation through tick, reset, unrelated parameter changes and resize. Actual Fit-button press/release restores fitting; the following resize refits (lines 978–1040).
- Actual wheel input at 100 m checks pointer anchoring and manual preservation. First-valid rendering after empty/invalid frames and accepted 10¹⁰⁰, 10²⁰⁰, `f64::MAX` configurations check full-circle containment and large-scale anchoring (lines 1042–1147).

These are meaningful regression sources; this reviewer did **not** compile or run them. The implementation report correctly distinguishes formatting from Rust/native execution. Agent00 reported targeted tests in progress when assigning final review; no test result was supplied to this reviewer. Workspace tests, clippy/format checks, and the native 100 m→0.5 m Apply/Fit/resize workflow therefore remain separate integration evidence. No acceptance is inferred from baseline screenshots.

The extreme runtime test configurations use zero release angle to keep energy finite. This review accepts their camera/renderer arithmetic evidence only; it makes no claim about physical applicability, long-horizon dynamics, or universal numerical behavior outside the named cases.
