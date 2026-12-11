# Project persistence recovery — Agent10

Owner: Agent10. Branch: `task/project-recovery`. Integration base: `d3df57c`.

Owned paths:

- `crates/physica-project/src/lib.rs`
- `.planning/reports/project-recovery.md`

Dependencies: existing `physica-core` parameter dimension/unit validation and typed
`DataProvenance`; existing `serde`/`serde_json`; the standard library filesystem
API. No manifest, lockfile, other crate, task state, or external module changed.
The supplied uncommitted `lib.rs` was the starting point, including its typed
provenance and tentative exclusive-temp/bounded-read changes.

## Result and acceptance criteria

- Removed the ambiguous `File::by_ref()` call (both `Read` and `Write` were in
  scope). `load` now consumes the opened file through
  `Read::take(MAX_PROJECT_BYTES + 1)` before parsing. There is no unbounded
  `fs::read` or separate metadata-size check in the load path.
- Imported `DataProvenance` explicitly in the test module.
- Exclusive `create_new(true)` is the ownership boundary. No cleanup is reached
  unless this operation successfully created its temporary file. Existing files,
  directories, and symlinks encountered as candidates are never removed or
  truncated. `AlreadyExists` retries another PID/atomic-sequence name, with a
  bounded 128-attempt failure; a failed creation never cleans up its candidate.
- Temporary names have a fixed short ASCII prefix, independent of destination
  filename length/encoding. The candidate is skipped if it names the destination
  itself, including a destination that happens to have the temporary naming form.
- Full writing and `sync_all` precede replacement; the file handle is closed
  before rename or failure cleanup, including write/sync failure. Only the
  successfully created sibling is eligible for best-effort cleanup. Destination
  deletion is never used as an overwrite fallback.
- Concurrent saves share an atomic naming sequence but write separate files.
  Successful replacement order determines the final complete document.
- `to_json` validates both the project and the encoded 8 MiB limit. `save_atomic`
  delegates its validated/limited bytes to the shared writer.
- Per the integration owner's follow-up, provided exactly
  `pub(crate) fn save_bytes_atomic(path: &Path, bytes: &[u8]) -> Result<()>`.
  It intentionally has no project-size cap or JSON validation; CSV/export callers
  must enforce their own limits before invoking it. It reports filesystem errors
  through the existing `physica_core::Result` and includes the destination path.
  The integration owner will add `export.rs`, its module declaration and exports;
  none were added here.
- Removed the stale public `sibling_temp_path`: an `rg --hidden` search across
  `/home/convulsive/Documents/Default Project`, excluding `.git`, `target`, and
  `node_modules`, found only its own declaration and no consumers. Its old stable
  filename does not describe the new writer; legacy files with that name are
  preserved and explicitly covered by a regression test.

## Windows replacement: official documentation check

Checked the current official Rust documentation, served as Rust **1.100.1**
(`20ddd0171`, 2026-11-25), on 2026-12-11:

- <https://doc.rust-lang.org/std/fs/fn.rename.html> states:
  “Renames a file or directory to a new name, replacing the original file if `to`
  already exists.” Its platform section names Unix `rename`, and Windows
  `MoveFileExW` with fallback to `SetFileInformationByHandle`. For Windows 10 1607+
  with `FileRenameInfoEx` filesystem support it describes the Unix behavior;
  otherwise the Windows destination must not be a directory.
- <https://doc.rust-lang.org/std/fs/struct.OpenOptions.html#method.create_new>
  documents atomic exclusive creation, rejection of existing entries including
  dangling symlinks, and a guaranteed new returned file after success.

Therefore the previous blanket claim that `std::fs::rename` cannot replace an
existing file on Windows is incorrect. Retained the safe standard-library
replacement mechanism; added neither `unsafe` nor dependencies. Ordinary
permission, sharing, filesystem and other OS errors remain possible and are
reported. A supplementary Microsoft documentation fetch failed, so it was not
used as evidence; the quoted Rust documentation is the verified source.

The API documentation explicitly avoids claiming universal power-loss/crash
durability: the parent directory is not synced, and neither Windows behavior nor
crash recovery was exercised in this task.

## Regression tests authored

There are **21 test functions** (20 portable, one Unix-only symlink case). Their
assertions cover observable results and preservation of original/foreign bytes:

- JSON round trip plus a handwritten external schema-1 document with independently
  specified pendulum SI dimensions, units, and simulated provenance.
- Exact emitted `simulated` provenance and `{value_si, dimension, unit}` encoding;
  unknown fields; unsupported schema/format/model/version; missing, unknown,
  imported and experimental provenance; both incompatible dimensions and units;
  omitted unit metadata, scalar legacy parameters, missing/unknown/out-of-domain
  parameters; nonfinite/nonpositive timestep and zero step count.
- Exactly 8 MiB of otherwise valid JSON (using trailing whitespace) accepted,
  one extra whitespace byte rejected, and a larger sparse file rejected by load.
  The source-level bounded-read check additionally verifies `MAX + 1`; the tests
  do not instrument actual filesystem read counts.
- Existing project overwritten twice and loaded after each overwrite, with only
  the destination remaining in its directory.
- Four simultaneous writers (four saves each) plus concurrent loads: each
  observed project must equal a full known version; the final project must equal
  one writer's version. Fixtures remain within the 16 KiB description limit.
- A preexisting candidate preserved while another is used; all 128 candidates
  occupied, preserving every foreign file and the original project on failure;
  a legacy temporary filename preserved by the public API; Unix temporary
  symlink and its target both preserved.
- Temporary-style destination kept distinct from the newly created sibling,
  before replacement, and successfully saved/replaced.
- A real rename failure against a nonempty directory removes only the owned
  sibling, preserving the foreign candidate and existing directory contents.
- Invalid and oversized project saves preserve the original file byte for byte.
- The shared byte writer accepts non-JSON bytes larger than the project cap,
  replaces those bytes, and leaves no temporary file behind.
- Open/load errors identify the requested path.

Collision tests use an internal sequence-injected writer to force collisions
deterministically without altering global naming state or assuming test order.
Black-box overwrite/concurrency/legacy-file tests use the public save/load API.
These tests were authored by the implementer; they are **not independent reviewer
verification** under `AGENTS.md`. No physical model equation or numerical method
was changed.

## Verification actually performed

- `rustfmt --edition 2024 crates/physica-project/src/lib.rs` — passed.
- `rustfmt --edition 2024 --check crates/physica-project/src/lib.rs` — passed.
- `git diff --check` — passed before committing.
- Python static checks parsed the handwritten JSON independently, checked its SI
  dimensions/provenance, checked concurrent fixture description lengths, checked
  the exact shared-helper signature, and confirmed `MAX+1` reading and removal of
  `by_ref`/the stale helper — passed.
- Reviewed current official Rust `rename` and `create_new` documentation above.

**Not run:** Cargo commands, compilation, the 21 Rust tests, workspace tests,
clippy, any Windows execution, disk-full/write/sync fault injection, or crash/
power-loss tests. Cargo was explicitly forbidden for this task because the
integration owner serializes all builds. Consequently no compilation, test-pass,
cross-platform atomicity, or durability claim is made here. The integration owner
must run targeted `cargo test -p physica-project -j 2`, workspace checks and clippy
serially before integration acceptance, and arrange independent review. Windows
tests require a Windows runner.
