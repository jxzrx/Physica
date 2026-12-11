# Dependency DAG and task graph

The recovery integration checked the actual normal-dependency graph from
`cargo metadata --no-deps --format-version 1 --locked --offline`: it is acyclic.
Core/integrators/classical/analysis have no UI, GPU, runtime-worker or project-I/O
dependency. Runtime's classical dependency is test-only; the graph below uses a
dotted edge for it. Analysis UI integration remains a future feature.

## Crate DAG

```mermaid
graph TD
  core[physica-core]
  integ[physica-integrators]
  classical[physica-classical]
  runtime[physica-runtime]
  analysis[physica-analysis]
  project[physica-project]
  ui[physica-ui]
  integ --> core
  classical --> core
  runtime --> core
  runtime --> integ
  runtime -. tests .-> classical
  analysis --> core
  project --> core
  ui --> core
  ui --> runtime
  ui --> classical
  ui --> project
```

## First implementation DAG

```mermaid
graph TD
  D0[DISC-01: toolchain / repo baseline]
  D1[DISC-02: resolve and compile candidate stack]
  A1[ARCH-01: contracts and crate skeleton]
  F1[FOUND-01: core schemas and validation]
  F2[FOUND-02: RK4 and reference tests]
  F3[FOUND-03: nonlinear pendulum + independent review]
  F4[FOUND-04: worker lifecycle and channel tests]
  F5[FOUND-05: project schema / safe save]
  V1[SLICE-01: UI workbench and visualization]
  V2[SLICE-02: graph/analysis panel]
  V3[SLICE-03: educational text and project round-trip]
  V4[SLICE-04: whole-slice QA/review]
  CI[CI-01: CI / platform checks]
  PC[PEND-COMP-01: analytical comparison]
  PS[PLOT-SELECT-01: variable selection]
  VF[VIEW-FIT-01: length / camera correction]
  D0 --> D1 --> A1 --> F1
  F1 --> F2 --> F3
  F1 --> F4
  F1 --> F5
  F2 --> F3
  F3 --> V1
  F4 --> V1
  F5 --> V3
  V1 --> V2 --> V3 --> V4
  A1 --> CI
  D1 --> CI
  F3 --> V4
  F3 --> PC --> V4
  V2 --> PS --> V4
  V1 --> VF --> V4
```

Wave 2 path `VIEW-FIT-01 + PLOT-SELECT-01 → SLICE-04` is accepted for the documented native Linux workflow. Next prepared model task: `SLICE-04 → OSC-MODEL-01`, followed by its own scientific/UI/project acceptance. CI-01 is independent of the slice; release artifacts additionally depend on performance and release gates. Validate the machine-readable registry with `python3 scripts/check_planning.py`. Independent analysis/project work begins after core contract approval. A numerical gate or missing dependency must not block unrelated documentation, accessibility design, or reference-test review.
