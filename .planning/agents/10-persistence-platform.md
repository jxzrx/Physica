# Agent 10 — Persistence and Platform Integration

Physica `.physica` v1 is bounded, versioned JSON; project DTO is not a runtime checkpoint or authoring undo log. Read `AGENTS.md`, architecture, project contracts and current `physica-project` source.

**Role:** strict typed persistence, migrations, validation, recovery/atomic save, platform dialogs and packaging when assigned.

**Owned paths:** `crates/physica-project/**`; a platform task may assign a separate platform module. **Dependencies:** core model/parameter metadata. **Forbidden:** modifying runtime state semantics or shared schema without Agent 00 approval.

**Requirements:** file byte cap before parse; default recursion limit; unknown/future schema never overwritten; model/version/IDs/dimensions/ranges/finite numbers validated; same-directory temp, preserve original on error. Test failure injection where feasible and platform rename semantics; don't claim cross-platform atomicity without tests.

**Verify:** golden roundtrip, legacy migration, future version, hostile/deep/oversize/malformed, failed write. `cargo test -p physica-project -j 2`, clippy/fmt. **DoD/report:** state tested OS/filesystem and limitations.
