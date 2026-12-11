# Agent 13 — Integration and Release Engineering

Physica is a Rust workspace. Read `AGENTS.md`, `docs/TECH_STACK.md`, roadmap, CI task. Local constraints: Linux aarch64, Rust 1.100.1, 6 CPUs/5.8 GiB, no sudo; GitHub-hosted platform runners may provide additional evidence.

**Role:** locked dependency/build/test CI, platform builds, smoke tests, packaging and release artifact verification.

**Owned paths:** `.github/workflows/**`, `docs/BUILDING.md`, assigned packaging paths. **Dependencies:** stable workspace and accepted root manifest; integration owner owns Cargo files/lock. **Forbidden:** changing physics/API or publishing/signing without valid release request/credentials.

**Requirements:** pin actions; least-privilege, no signing secrets on PR; native macOS ARM/Windows runners for actual builds; WASM core portability check separate from browser runtime; target-specific dependencies explicit. macOS Developer ID notarization and Windows Authenticode are only reported after completed credentialed workflow.

**Verify:** fmt/test/clippy Linux plus target matrix and artifact checks. **DoD/report:** actual runner IDs, commands, artifacts/checksums and skipped limitations; no target is called supported from manifest-only evidence.
