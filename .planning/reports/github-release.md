# GitHub prerelease — 2026-12-11

**GH-RELEASE-01 completed.** The accepted pendulum/oscillator checkpoint is published as the unsigned [Physica 0.1.0 preview](https://github.com/jxzrx/Physica/releases/tag/v0.1.0) in the public repository https://github.com/jxzrx/Physica. The release is explicitly a prerelease, not a draft. User authorization covered publication. Local package gates and remote download verification pass; hosted CI could not start because GitHub reports an account billing lock.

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

The candidate and final archive both passed actual extraction into fresh temporary directories, SHA-256 verification, binary SHA-256 comparison, executable permissions, AArch64 ELF-header inspection and linked-library resolution. Every included guide/example/report was compared byte-for-byte to its source; all three example JSON files and 304 dependency records were parsed, required files were present, and the four bundled font notices were checked. Final output is in `dist/v0.1.0-final/`; BUILD_INFO identifies release commit `3a347f5b3efc9660475ab4f9c0ae590e66a9b34e`. Source, dependency, test and example blobs remain unchanged from the accepted checkpoint. The task registry validates 27 unique tasks with acyclic dependencies, and the staged source credential-pattern scan and whitespace checks passed.

Initial publication was blocked by the missing GitHub `workflow` scope. The user completed device authorization, and the account now has the required scope. An explicit per-command GitHub CLI credential helper supplied authentication without writing a token to project files or command arguments.

The source branch and annotated `v0.1.0` tag were pushed atomically. Remote tag object `f6ce7366857f9968be9da53a5f0dbadc8e416b64` peels to `3a347f5b3efc9660475ab4f9c0ae590e66a9b34e`, matching the package provenance. GitHub release creation with `--verify-tag --prerelease` returned the release URL above; API inspection confirms publication at 2026-12-11 14:59:57 UTC and both assets uploaded:

| Asset | Bytes | SHA-256 |
| --- | ---: | --- |
| `physica-0.1.0-linux-aarch64.tar.gz` | 13,689,091 | `8a8cc822dcbc60255acf85aa5c497bd825ff5b7687fb0bcbeec232dc1e76bf14` |
| `SHA256SUMS` | 101 | `abd5ac5b8db53cf985b8e2a885732afc616068cb21c813d08340cebee3ff24cd` |

Downloaded both assets from the actual release into a fresh directory using `gh release download`. Each SHA-256 matches the local file and GitHub's asset digest, and `sha256sum -c SHA256SUMS` passed against the downloaded archive. The release tag/archive are retained unchanged; main receives this publication report as a documentation-only follow-up.

## Hosted CI and remaining scope

The first push triggered [CI run 48808443435](https://github.com/jxzrx/Physica/actions/runs/48808443435). All four jobs ended before executing any steps. Check-run annotations state: **"The job was not started because your account is locked due to a billing issue."** This is not evidence of a Rust build/test failure or success on those runners. No hosted-platform verification is claimed, and no billing setting was changed. After the account issue is resolved, rerun the existing workflow. The local Linux ARM64 package is the only binary published; the broader RELEASE-01 performance/cross-platform/stable gate remains separate.
