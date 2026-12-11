# Technology research — verified metadata snapshot

**Research date:** 2026-12-11. **Evidence:** official documentation and crates.io published metadata/dependency JSON. No dependency combination has yet been compiled as a whole; the non-UI crates passed local tests after the snapshot was captured.

| Package | Candidate | Verified manifest relationship / note |
|---|---|---|
| Rust stable | 1.100.1 | Installed on host; release notes dated 2026-11-27. |
| eframe / egui / egui-wgpu | 0.38.0 | eframe dependency manifest asks `egui ^0.38.0`; egui-wgpu also uses egui 0.38 and `wgpu ^30.0`; eframe declares Rust 1.95. |
| egui_plot | 0.39.0 | Manifest asks `egui ^0.38.0`, Rust 1.95. **Upstream crate page requests a maintainer**; hide behind a small Physica adapter. |
| WGPU | 30.x via eframe | eframe/egui-wgpu 0.38 uses WGPU 30; latest 31.x is outside the dependency requirement. Avoid duplicate direct WGPU dependency; eframe reexports its WGPU type when enabled. |
| nalgebra | 0.35 | Rapier 0.36.1 requires nalgebra `^0.35`; nalgebra 0.35 metadata declares Rust 1.89. |
| Rapier | 0.36.1 | Distinct `rapier2d`, `rapier3d`, `rapier2d-f64`, `rapier3d-f64`; dependencies include nalgebra ^0.35, Parry, simba, `thiserror 2`; each declares Rust 1.86. Select only variants actually used. |
| rustfft | 6.4.1 | Rust 1.61; pure Rust; Apache-2.0 OR MIT; normalize and document FFT convention in Physica. |
| serde / serde_json | 1.x | Typed DTO schema; apply user-input limits before parse and validate after. |
| rfd | 0.18.0 | Rust 1.92; MIT; default Linux XDG portal + Wayland features, platform behavior must be tested. Browser dialog API is async. |
| uom | 0.38.0 | Apache-2.0 OR MIT; Rust 1.68; compile-time quantity types candidate, but do not persist third-party structs directly. Current core instead carries explicit SI value and dimensions. |
| meval / Rhai / evalexpr / exmex | alternatives | meval 0.2 is f64 mathematical expression only and old; Rhai is a general script engine with limits but broader than a formula parser; evalexpr 14 is AGPL-3.0-only; exmex is a parser candidate requiring grammar/limiter review. No arbitrary Rust evaluation. |

## Platform facts

- WGPU docs list Vulkan, Metal, D3D12 and GLES/WebGL2/browser WebGPU backends. Backend features do not guarantee a host adapter/driver or matching performance.
- Rust `aarch64-apple-darwin` is Tier 1; a Linux host cannot run/test Apple code signing or macOS runtime behavior.
- Windows requires its native MSVC/toolchain/runtime checks. Linux eframe has X11/Wayland integration; native library availability is a host fact, not crate-manifest evidence.
- `wasm32-unknown-unknown` standard library lacks normal filesystem access and thread spawning; browser shared threads require cross-origin isolation and toolchain/runtime setup. Keep browser work nonblocking; core can be portability checked separately.
- Outside the Mac App Store, Apple distribution uses Developer ID and notarization. Do not simulate/claim signed release artifacts without credentials and the target host.

## Evidence vs hypothesis

**Verified from metadata:** candidate version numbers, declared MSRVs/features/license strings, and direct manifest constraints above. **Not verified:** Cargo resolution for the full workspace at the time the report was made, native macOS/Windows builds, WGPU runtime, `rfd` behavior on clean portals, or target browser deployment. Non-UI Rust tests run after this report's initial metadata review.

## Spikes

1. `cargo tree -d`, `cargo tree -i wgpu`; verify no duplicate incompatible WGPU types on eframe path.
2. `cargo check --workspace -j 2`; native Linux display run under both available protocols.
3. Native macOS ARM and Windows CI build+launch. Manifest compatibility alone cannot pass this gate.
4. WASM core compile first; then a browser worker/storage spike if web becomes a required product target.
5. Exercise native `rfd` on XDG portal and a clean Wayland environment.
6. For user math, test grammar, dimensional typing, bounded AST/node count/operation budget and nonfinite/domain errors before release scope acceptance.
