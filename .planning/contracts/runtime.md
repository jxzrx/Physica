# Runtime contract — integrated Wave 2

Owner: Agent 00 for shared API decisions, Agent 05 for implementation. Current
source of truth: `physica-runtime` public exports. This contract records actual
behavior; future PDE/contact/checkpoint capabilities are not implemented.

## Worker commands and completion

`RuntimeHandle::try_command(RuntimeCommand) -> Result<u64, CommandError>` queues
one command and returns its request ID. `Busy` and `Closed` mean no command was
accepted. For each processed command the worker emits a reliable
`RuntimeEvent::CommandFinished { request_id, result: Result<(), String> }`.
Enqueue success is not completion. Shutdown may cancel unprocessed requests.
Simulation failures between commands emit `Error`; worker exit emits best-effort
`Stopped`. Consumers must drain events to avoid intentional worker backpressure.

Commands: Start, Pause, StepOnce, Reset, SetParameters, SetConfiguration, and
ReadObservations. Configuration validates timestep, limit, parameters, initial
state and observation before replacing a run. Parameters cannot change the
model schema. A rejected configuration/reset preserves scientific state and
recorded history. Start on Completed/Failed returns an actionable error.

## Snapshots and recordings

Snapshots contain shared immutable state/model/parameters/latest observation,
run metadata, time, observation count, revision, lifecycle state and step limit.
Only the latest snapshot is retained in a capacity-one channel; consumers may
skip revisions. Generation increments on reset/reconfiguration so previews can
clear even if the initial snapshot was skipped. UI must not use previews as a
scientific archive or calculate evolved state.

`ReadObservations(Sender<RecordedRun>)` copies all accepted observations plus
their run metadata, parameters and generation at one worker command boundary.
Use a fresh empty capacity-one reply channel per request. A full/disconnected
reply returns a command error without blocking the worker. Copying a recording
can temporarily duplicate retained memory; it does not claim streaming export
or a total-process memory bound. CSV serialization and disk writing happen away
from the UI thread. A running export is a snapshot of the recorded prefix.

## Time, memory and failure scope

Fixed time is `initial_time + tick_index * dt`; representability/finite failures
are errors. UI cadence and wall-clock rate do not define simulation time. RK4
is explicit, fixed step and not symplectic; no adaptive error control is claimed.

One run retains at most 100000 observations and 64 MiB of accounted observation
payload (vector/string capacities included). One sample has at most 256 values
and 16 KiB logical metadata text. State is limited to 4096 variables. Limits do
not include model internals, allocator overhead, user-held snapshots or exported
copies. Model callbacks may allocate before validation; generic models are
trusted Rust code, not sandboxed processes.

Snapshot and reply publication never waits for UI consumption. Shutdown has a
separate priority channel and interrupts event backpressure; it cannot interrupt
an arbitrary blocking model callback. There is one local Cargo build at a time.
