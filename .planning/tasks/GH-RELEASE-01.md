# GH-RELEASE-01 — Publish the first GitHub prerelease

Owner: Agent00 acting as release integrator. User explicitly requested publication on GitHub and selected a new public repository. Work in `release/0.1.0` at `/tmp/opencode/physica-release-0.1.0`; preserve the original checkout's README edit.

Own README/changelog, license files matching the manifest's existing MIT OR Apache-2.0 declaration, `docs/releases/`, `scripts/package_release.py`, release report, and shared state/registry/nightly integration. Do not change numerical models, runtime, UI source or dependency versions for packaging.

Prepare tag `v0.1.0` as an explicitly marked prerelease: tested pendulum and three oscillator scenarios, Linux ARM64 native package with examples/guides/licenses/notices/checksums and GitHub source archives. Wider v1 product scope and RELEASE-01 stable/performance/cross-platform gates remain open. Run an optimized build and native smoke test before shipping that binary; carry forward exact-source independent reviews and workspace checks. Verify archive extraction, required contents, executable architecture and checksum.

Publication requires GitHub device sign-in to finish and the authenticated account to determine `OWNER/Physica`. Create a new public repository without replacing an existing one, push the reviewed release commit as main, create a tag and prerelease with the exact release notes/assets, then verify the returned repository/release URLs and remote assets. Never print/store authentication tokens in project files. If external sign-in is unavailable, finish the local commit/package and record publication as blocked with precise resume commands.

Definition of done: reviewable local release package and notes, successful required checks, public repository and prerelease URLs verified, records reflect actual results. No claim of other-platform execution or a completed stable release.
