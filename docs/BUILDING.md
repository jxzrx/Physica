# Building Physica

## Local prerequisites

- Stable Rust with the workspace's `rust-version` floor; CI uses the committed `Cargo.lock`.
- A C compiler/linker for native Rust targets.
- On Linux, X11/Wayland development libraries and a working WGPU-capable graphics stack for launching the desktop UI. Headless core tests do not need a display or GPU.
- Native macOS/Windows builds must run on their target platforms or suitable CI runners. A Linux ARM build does not prove macOS, Windows, or signing support.

## Checks

Use one Cargo build at a time on the baseline VM:

```sh
cargo fmt --all -- --check
python3 scripts/check_planning.py
cargo test --workspace --locked -j 2
cargo clippy --workspace --all-targets --locked -j 2 -- -D warnings
cargo tree -d
cargo tree -i wgpu
cargo build --workspace --release --locked -j 2
```

## UI smoke test

```sh
cargo run -p physica-ui --locked -j 2
```

The command must be run from an active display session to verify a native window. A successful `cargo check` is not visual acceptance. Record whether the run used Wayland or X11, which renderer was selected, and any driver errors.

## Cross-platform and release checks

CI should run headless tests on Linux, Windows, and macOS runners, and native UI compile/smoke checks where a display strategy exists. WASM core compilation is a portability check, not browser UI acceptance. macOS Developer ID signing/notarization and Windows Authenticode signing belong only to protected release workflows with real credentials; never put signing secrets in pull-request jobs.

The checked-in CI matrix and manually triggered native build workflow use pinned
action revisions with read-only repository permissions. They have not been run
remotely. Artifacts are explicitly labelled unsigned; the workflow uploads test
artifacts without publishing a release. `rustc -vV` records the actual runner
architecture instead of assuming it from a macOS image name.
