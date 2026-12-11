use std::{thread, time::Duration};

use crossbeam_channel::{Receiver, Sender, TrySendError, bounded, select_biased, tick};
use physica_core::{OdeModel, ParameterSet};

use crate::{RunState, SimulationSession, SimulationSnapshot};

#[derive(Clone, Debug)]
pub enum RuntimeCommand {
    Start,
    Pause,
    StepOnce,
    Reset,
    SetParameters(ParameterSet),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CommandError {
    Busy,
    Closed,
}

#[derive(Clone, Debug)]
pub enum RuntimeEvent {
    Error(String),
    Stopped,
}

pub struct RuntimeHandle {
    commands: Sender<RuntimeCommand>,
    events: Receiver<RuntimeEvent>,
    snapshots: Receiver<SimulationSnapshot>,
    shutdown: Sender<()>,
    thread: Option<thread::JoinHandle<()>>,
}

impl RuntimeHandle {
    pub fn try_command(&self, command: RuntimeCommand) -> Result<(), CommandError> {
        match self.commands.try_send(command) {
            Ok(()) => Ok(()),
            Err(TrySendError::Full(_)) => Err(CommandError::Busy),
            Err(TrySendError::Disconnected(_)) => Err(CommandError::Closed),
        }
    }

    pub fn events(&self) -> &Receiver<RuntimeEvent> {
        &self.events
    }
    pub fn snapshots(&self) -> &Receiver<SimulationSnapshot> {
        &self.snapshots
    }

    pub fn shutdown(mut self) {
        // Shutdown has its own best-effort route; never block the UI on a full queue.
        let _ = self.shutdown.try_send(());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

pub fn spawn_runtime(
    model: Box<dyn OdeModel>,
    dt_s: f64,
    max_steps: Option<u64>,
) -> physica_core::Result<RuntimeHandle> {
    let session = SimulationSession::new(model, dt_s, max_steps)?;
    let (commands_tx, commands_rx) = bounded(32);
    // Presentation may coalesce stale snapshots. Scientific observations remain
    // owned by the session and are not dropped because the UI is behind.
    let (snapshots_tx, snapshots_rx) = bounded(1);
    let snapshot_drain = snapshots_rx.clone();
    let (events_tx, events_rx) = bounded(32);
    let (shutdown_tx, shutdown_rx) = bounded(1);
    let thread = thread::Builder::new()
        .name("physica-simulation".into())
        .spawn(move || {
            worker_loop(
                session,
                commands_rx,
                snapshots_tx,
                snapshot_drain,
                events_tx,
                shutdown_rx,
            )
        })
        .map_err(|error| {
            physica_core::PhysicsError::Model(format!("cannot start simulation worker: {error}"))
        })?;
    Ok(RuntimeHandle {
        commands: commands_tx,
        events: events_rx,
        snapshots: snapshots_rx,
        shutdown: shutdown_tx,
        thread: Some(thread),
    })
}

fn worker_loop(
    mut session: SimulationSession,
    commands: Receiver<RuntimeCommand>,
    snapshots: Sender<SimulationSnapshot>,
    snapshot_drain: Receiver<SimulationSnapshot>,
    events: Sender<RuntimeEvent>,
    shutdown: Receiver<()>,
) {
    let timer = tick(Duration::from_millis(8));
    publish_latest(&snapshots, &snapshot_drain, session.snapshot());
    loop {
        select_biased! {
            recv(shutdown) -> _ => break,
            recv(commands) -> command => match command {
                Err(_) => break,
                Ok(RuntimeCommand::Start) => session.start(),
                Ok(RuntimeCommand::Pause) => session.pause(),
                Ok(RuntimeCommand::StepOnce) => {
                    if let Err(error) = session.step_once() {
                        session.fail(error.to_string());
                        if !send_reliable_event(&events, &shutdown, RuntimeEvent::Error(error.to_string())) { break; }
                    }
                }
                Ok(RuntimeCommand::Reset) => {
                    if let Err(error) = session.reset()
                        && !send_reliable_event(&events, &shutdown, RuntimeEvent::Error(error.to_string()))
                    {
                        break;
                    }
                }
                Ok(RuntimeCommand::SetParameters(parameters)) => {
                    if let Err(error) = session.update_parameters(parameters)
                        && !send_reliable_event(&events, &shutdown, RuntimeEvent::Error(error.to_string()))
                    {
                        break;
                    }
                }
            },
            recv(timer) -> _ => {
                if session.state() == RunState::Running
                    && let Err(error) = session.step_once()
                {
                    session.fail(error.to_string());
                    if !send_reliable_event(&events, &shutdown, RuntimeEvent::Error(error.to_string())) { break; }
                }
            }
        }
        publish_latest(&snapshots, &snapshot_drain, session.snapshot());
    }
    // Never wait for UI consumption while shutting down. The caller can also
    // observe thread termination by joining RuntimeHandle.
    let _ = events.try_send(RuntimeEvent::Stopped);
}

fn publish_latest(
    snapshots: &Sender<SimulationSnapshot>,
    drain: &Receiver<SimulationSnapshot>,
    snapshot: SimulationSnapshot,
) {
    match snapshots.try_send(snapshot) {
        Ok(()) => {}
        Err(TrySendError::Full(snapshot)) => {
            let _ = drain.try_recv();
            let _ = snapshots.try_send(snapshot);
        }
        Err(TrySendError::Disconnected(_)) => {}
    }
}

/// Reliable event delivery applies backpressure to the worker, but polls the
/// independent shutdown channel so a disconnected UI cannot deadlock join.
fn send_reliable_event(
    events: &Sender<RuntimeEvent>,
    shutdown: &Receiver<()>,
    event: RuntimeEvent,
) -> bool {
    loop {
        select_biased! {
            recv(shutdown) -> _ => return false,
            send(events, event.clone()) -> result => return result.is_ok(),
            default(Duration::from_millis(25)) => {},
        }
    }
}
