# GitHub prerelease — 2026-12-11

GH-RELEASE-01 packages the accepted pendulum/oscillator checkpoint as the unsigned **0.1.0 preview**. User authorization covers the public repository and prerelease. Repository: https://github.com/jxzrx/Physica. The local release gates pass. Publication is blocked by GitHub's missing `workflow` scope; an actual push was rejected for `.github/workflows/ci.yml`, leaving the repository empty.

## Exact source and carried-forward verification

The release branch starts at `19725fb`. Numerical models, runtime, UI, manifests, lockfile and all test sources are unchanged. Existing independent scientific and final source reviews remain applicable to those exact production blobs. The original checkout's uncommitted README is preserved; its SHA-256 is `baad3528f8fa0271b39669ffc38a7c11dffbc02472eec65378d8fec9ea7bdfb5`.

Completed before session recovery and recovered from their actual logs:

- Optimized native build: `cargo build -p physica-ui --release --locked -j 2`.
- Optimized workspace tests: `cargo test --workspace --release --locked -j 2`: **144 passed**, zero failures (141 unit and three integration tests).
- `cargo fmt --all -- --check` and workspace all-target Clippy with `-D warnings` passed. The recovered Clippy log ends with successful completion in 4.17 seconds.
- Prior debug workspace, targeted UI and native three-preset acceptance remain documented in [oscillator-native-acceptance.md](oscillator-native-acceptance.md).

Cargo used `/home/convulsive/Documents/Default Project/target`, with one Cargo operation at a time and `-j 2`. Completed builds/tests were not repeated after the server restart.

## Optimized native smoke test

The actual optimized application ran as PID 68102 in the previous session, opened its Wayland window, and rendered the pendulum and then an opened driven-oscillator project. The inspected capture [release-0.1.0-driven.png](../../docs/verification/release-0.1.0-driven.png) shows a running simulation at 14.665 s, the authored SI inputs, spring schematic and live displacement/energy plots. The native log is empty. The release executable SHA-256 is `d35553c0be07374e59dc160177103cc3e377df9827c6a91f042a1f2970cf2040`.

Some earlier automation attempts lost focus after closing the file chooser and stopped on assertions. Those attempts are not counted as completed journeys. The final inspected driven capture establishes optimized launch/open/run/render only; it does not establish an optimized full-horizon CSV journey. Those journeys passed separately with the debug binary and optimized integration tests.

## Package and publication

`scripts/package_release.py` assembles the Linux aarch64 executable, guides, examples, project license texts, reports, build provenance, system dependencies, third-party notices and SHA-256 checksum. The native dependency graph includes 304 third-party Rust packages including build tools. All four bundled font notice files are present. The ELF requires glibc 2.43 or newer; the build was tested on Arch Linux/Wayland. No other-platform execution, signing, universal distribution compatibility or stable-release completion is claimed.

The assembled candidate passed actual extraction into a fresh temporary directory, SHA-256 verification, binary SHA-256 comparison, executable permissions, AArch64 ELF-header inspection and linked-library resolution. Every included guide/example/report was compared byte-for-byte to its source; all three example JSON files and 304 dependency records were parsed, required files were present, and the four bundled font notices were checked. The final documentation checkpoint is packaged again into `dist/v0.1.0-final/` so BUILD_INFO identifies its exact tagged commit; run the same extraction/checksum check on that final output before upload. Source, dependency, test and example blobs remain unchanged from the accepted checkpoint. The task registry validates 27 unique tasks with acyclic dependencies, and the staged source credential-pattern scan and whitespace checks passed.

The initial push had no Git credential helper configured. An explicit per-command GitHub CLI helper reached GitHub, which rejected the push: `refusing to allow an OAuth App to create or update workflow .github/workflows/ci.yml without workflow scope`. No token is written to project files or command arguments. Authenticated account `jxzrx` currently has `repo`, `read:org` and `gist`; a renewed device authorization must grant `workflow`. This is GitHub authentication, not an additional user approval for the already requested release.

Remote branch/tag/release and downloaded asset hashes must be checked after publication. The broader RELEASE-01 stable gate remains blocked separately.

Resume from this worktree on `release/0.1.0`. A local annotated `v0.1.0` tag identifies the prepared release. With `workflow` scope available, run:

```sh
git -c credential.helper= -c 'credential.helper=!gh auth git-credential' push origin 'v0.1.0^{commit}:refs/heads/main'
git -c credential.helper= -c 'credential.helper=!gh auth git-credential' push origin refs/tags/v0.1.0
gh release create v0.1.0 --repo jxzrx/Physica --verify-tag --prerelease --title 'Physica 0.1.0 — First preview' --notes-file docs/releases/v0.1.0.md dist/v0.1.0-final/physica-0.1.0-linux-aarch64.tar.gz dist/v0.1.0-final/SHA256SUMS
```

Record the returned URL and compare freshly downloaded asset hashes before completing GH-RELEASE-01. Preserve the existing release tag and archive when adding a follow-up publication report on main.
