# Oscillator native acceptance — 2026-12-11

Agent00 completed the Linux aarch64/Wayland acceptance of OSC-SCENARIO-01 after the B1 fix. This report covers the local debug workbench; other platforms and stable release gates remain separate.

## Source and independent review

Production source is unchanged from `c832cc7`. Final independent source review `a3d8c9e`, integrated as `73254f6`, closes B1 for app blob `92323ca914f07250fa648ffd3709db006cf79788`; the compact plot source is blob `dd654cd6c5e20c0d0241e24724c33657d50efb56`. The independent scientific gate is recorded in [oscillator-science-review.md](oscillator-science-review.md). No numerical or production code changed during this acceptance.

The recovered full-check log was read: 144 tests (141 unit, three integration), formatting, workspace all-target Clippy with warnings denied and native build passed after B1. A fresh `CARGO_TARGET_DIR='/home/convulsive/Documents/Default Project/target' cargo test -p physica-ui --locked -j 2` passed 46 unit tests and three integration tests after integrating the final review. Those include actual egui selectors, all template workers, rejected/transactional configuration, exact optional limits, file recovery, bounded previews and the retained pendulum comparison/100 m camera regressions.

## Executed desktop journey

The final native process was PID 43324, previously launched by this task from `target/debug/physica-ui`. `/proc/43324/exe` matched the on-disk executable; its SHA-256 was `a8bf5a3dd063e4c7433478f5ab8ccc32ad8b140edd4fdfed59488aebbcf0119d`. The final native log was empty. Actual window PID/class and geometry were checked before input and capture.

Used the real OPEN chooser to load disposable copies of each hand-authored file in `examples/oscillators/`, then SAVE to the known path, run to the declared horizon and export with the real CSV save chooser. Every saved JSON was parsed and compared with the complete original example, including identity/title/description, seven typed parameters, model/version, timestep, exact step limit and simulated provenance. Each open began paused at zero and cleared the previous previews. Damped-to-harmonic-to-damped-to-driven exercised same-model acknowledged reconfiguration; the earlier pre-B1 run separately exercised pendulum-to-driven cross-model open.

An earlier completed damped run with edited `k=100 N/m` was also saved, reopened at zero and exported (2001 samples / 24012 rows). It was an edited input, not the documented `k=16 N/m` preset. The acceptance table below covers only the exact documented examples. Early automation attempts addressed the chooser's location field instead of its filename field, or captured before an open had completed; those attempts are not counted as successful saves/opens. Final results were confirmed by the actual app title/parameters and parsed output.

Native inspection covered 737×926 and 1488×926 logical-point windows. Harmonic motion, damped decay and driven transient/completed curves and spring/rail/mass were visible. Selecting Net using actual keyboard focus changed the second chart from J to W; the final `x (m)` and `Net (W)` titles fit without the reported selector-row overlap at both sizes. Narrow resizing retained the completed run and plot selection; notes appeared in the wide side panel. These captures are local layout evidence, not exhaustive accessibility/display validation:

- [Harmonic, 10 s, narrow](../../docs/verification/oscillator-harmonic-native.png)
- [Damped, 10 s, wide](../../docs/verification/oscillator-damped-native.png)
- [Driven, 20 s, narrow, separate W axis](../../docs/verification/oscillator-driven-narrow.png)
- [Driven, 20 s, wide, separate W axis](../../docs/verification/oscillator-driven-wide.png)

## Actual CSV verification

An inline Python standard-library `csv`/`json`/`math` probe parsed every row of the three actual native exports. Independently specified all twelve channel IDs, units and seven-base dimension vectors. Required one of each channel at every integer-index timestamp `i*0.005`, finite values, simulated provenance, exact model/solver versions, nonempty build identity and exact seven-parameter JSON from the original example. Initial and final samples, row/channel counts and saved documents all passed.

| Example | Samples | Data rows | Time interval (s) | CSV bytes |
| --- | ---: | ---: | --- | ---: |
| Harmonic | 2001 | 24012 | 0–10 | 18121380 |
| Damped | 2001 | 24012 | 0–10 | 18250393 |
| Driven | 4001 | 48012 | 0–20 | 36564981 |

Temporary exports are `/tmp/opencode/oscillator-acceptance-{harmonic,damped,driven}.csv`. Their SHA-256 hashes, respectively:

```text
54a076e1d6ed3a5acc055dc56ceb12dd08071810ccfdc5dfa456549acc820611
1c993c3d688a312d29ec171736a5a560a2c94d8dfd7973feee41e9e239c36322
9a85abf45278be2fe5b65fb605949519ea370de2fe7eb983b0880ddb38f3711f
```

Large temporary CSVs are not committed. Reproduction inputs, automated full-recording workflow tests, independent scientific oracle/reviews and the inspected captures are committed. The probe verifies export completeness/metadata, not an independent numerical solution.

B1's adversarial acknowledgement/old-preview schedule is covered by the deterministic Rust regression and the independent scheduling/source review, not by claiming this desktop run reproduced a timing race. No remote CI, other-OS execution, signed/release artifact, browser/WASM runtime, universal accuracy or cross-platform bitwise replay claim follows from this acceptance.

## Original-checkout integration

Checkpoint `b62e2aa` was fast-forwarded into `integrate/session-recovery` in `/home/convulsive/Documents/Default Project`. All 144 workspace tests, formatting, registry validation, workspace all-target Clippy with warnings denied and native debug build passed there afterward, as did `git diff --check`. The existing README edit was preserved byte-for-byte. Production/test blob checks match the final source review; the earlier science review's older workflow-test blob is explicitly superseded by the final UI review for that test. No production source changed during the merge or final documentation update.
