# Oscillator integration checkpoint — 2026-12-11

Owner Agent00. In progress; no complete scenario or independent scientific acceptance claimed yet.

Recovered Agent03 model commit `3d59628` from its clean isolated worktree and integrated as `eeb6750`. Before integration `cargo test -p physica-classical --locked -j 2 -- --nocapture` passed all 38 tests (22 oscillator, 16 pendulum) on aarch64 Linux with Rust 1.100.1. Contract budgets unchanged. Unforced fixed-endpoint error ratios 15.98–17.36; resonance at h=0.005 s/T=20 s had maxima 1.290177e-7 m and 5.250735e-7 m/s. Energy drift over 10 s was 1.777685e-9 at h=0.005 s and 5.556213e-11 at h=0.0025 s. These are executed implementer-authored tests, not independent review.

After integration, serialized `cargo test -p physica-project -p physica-classical --locked -j 2` passed 25 project and 38 classical tests. Project changes add `from_json_supported` and `load_supported` without model construction or dependencies. Exact model ID/version is resolved once before existing DTO validation; duplicate supported schemas are rejected. Both existing single-model APIs retain their behavior. Tests exercise both models, unsupported IDs/versions, mismatched parameter schemas, invalid units/dimensions/provenance/unknown fields and exact/over 8 MiB boundaries.

Agent07 owns UI scenario implementation in its task worktree. Agent12 independently checks source physics/references in a separate review worktree. Agent00 owns full-preset project/worker/CSV tests, integration, native acceptance and task/state records. Complete validation and independent review evidence will be recorded here after those checks run.
