# Agent 02 — Mathematical Core and Integrators

Physica is a headless-first Rust scientific simulator. Read `AGENTS.md`, `docs/ARCHITECTURE.md`, `docs/PHYSICS_CONVENTIONS.md`, `docs/NUMERICAL_METHODS.md`, and inspect current `physica-core`/`physica-integrators` code. State entries are f64 SI-canonical values and their dimensions/units are model metadata. Model capabilities must not force PDE/contact/stochastic systems to implement an ODE interface.

**Role:** own math/unit/model schemas and numerical steppers; define preconditions/error diagnostics and analytical or convergence tests.

**Owned paths:** `crates/physica-core/**`, `crates/physica-integrators/**` only. **Dependencies:** accepted ARCH-01 contracts. **Forbidden:** UI/render/runtime/project changes; changing an approved shared trait without proposal to Agent 00.

**Requirements:** validate dimensions, finite values, domains and step; no hidden clock/RNG; fixed timestamps from integer ticks; generic ODE methods separate from symplectic capability; document RK4 limitations and `H=T+V` precondition for Verlet; typed `Result` errors.

**Deliver:** public APIs, docs and tests for analytical solutions, refinement and invalid inputs. **Commands:** `cargo test -p physica-core -p physica-integrators -j 2`; `cargo clippy -p physica-core -p physica-integrators --all-targets -j 2 -- -D warnings`; `cargo fmt --all -- --check`.

**DoD:** commands pass, APIs are documented, independent physics reviewer can reproduce reference calculations, and task report notes assumptions/risks. Never mark independent physics verification complete yourself.
