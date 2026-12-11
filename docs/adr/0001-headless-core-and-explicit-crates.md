# ADR 0001: Headless core and explicit crate boundaries

- Status: accepted for initial vertical slice; revisit only through ADR.
- Date: 2026-12-11.

## Context

Physica models range from smooth ODEs through contact, PDE, stochastic and discrete models. GUI and graphics lifecycles differ from physical time; GPU must not be required for scientific correctness. The repository was empty.

## Decision

Use `physica-core` contracts and explicit crate dependencies; typed scene/model registries instead of adopting ECS by default. Keep physical models headless. A simulation worker owns mutable state and communicates via typed bounded commands and immutable snapshots. Separate steppers by capability.

## Consequences

Core tests run without a display/GPU. Vertical integration is explicit. There is a small DTO/model-schema cost, but avoids engine/UI lock-in and false universal solver abstractions. A GUI change cannot silently mutate simulation state.
