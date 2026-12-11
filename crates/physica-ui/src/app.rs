use std::{path::PathBuf, sync::Arc, time::Duration};

use eframe::egui;
use physica_classical::{PendulumModel, PendulumParameters};
use physica_core::{DataProvenance, ParameterSet};
use physica_project::{PhysicaProject, load, save_atomic, save_observations_csv};
use physica_runtime::{RunState, RuntimeCommand, RuntimeEvent, SimulationSnapshot, spawn_runtime};

use crate::{education_panel, plot_panel::PlotPanel, scene_view::SceneView, theme};

struct PendingConfiguration {
    request_id: u64,
    submitted: PhysicaProject,
    opened_path: Option<PathBuf>,
}

#[derive(Clone, Copy)]
enum FileAction {
    Open,
    Save,
    Csv,
}

impl FileAction {
    fn name(self) -> &'static str {
        match self {
            Self::Open => "Open",
            Self::Save => "Save",
            Self::Csv => "CSV export",
        }
    }

    fn recovery(self) -> &'static str {
        match self {
            Self::Open => "Choose a valid .physica project and retry OPEN.",
            Self::Save => "Check the destination and permissions, then retry SAVE.",
            Self::Csv => "Check the destination and simulation worker, then retry CSV.",
        }
    }
}

enum FileCompletion {
    Cancelled,
    Opened(PathBuf, PhysicaProject),
    Saved(PathBuf),
    CsvDestination(PathBuf),
    Exported(PathBuf, usize),
}

type FileResult = Result<FileCompletion, String>;

enum FileOperation {
    Worker {
        action: FileAction,
        receiver: crossbeam_channel::Receiver<FileResult>,
    },
    ReadingObservations {
        request_id: u64,
        path: PathBuf,
        receiver: crossbeam_channel::Receiver<physica_runtime::RecordedRun>,
        acknowledged: bool,
    },
}

pub struct PhysicaApp {
    runtime: Option<physica_runtime::RuntimeHandle>,
    snapshot: Option<SimulationSnapshot>,
    scene: SceneView,
    plot: PlotPanel,
    length_m: f64,
    mass_kg: f64,
    gravity_m_s2: f64,
    initial_angle_rad: f64,
    dt_s: f64,
    max_steps: Option<u64>,
    parameter_dirty: bool,
    status: String,
    status_is_error: bool,
    project_path: Option<PathBuf>,
    project_id: String,
    project_title: String,
    project_description: String,
    pending_configuration: Option<PendingConfiguration>,
    file_operation: Option<FileOperation>,
    show_notes: bool,
}

impl PhysicaApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self::with_context(&cc.egui_ctx)
    }

    fn with_context(ctx: &egui::Context) -> Self {
        theme::apply(ctx);
        let parameters = PendulumParameters::default();
        let result = PendulumModel::new(parameters)
            .and_then(|model| spawn_runtime(Box::new(model), 0.01, Some(20_000)));
        let (runtime, status, status_is_error) = match result {
            Ok(runtime) => (Some(runtime), "Ready · simulated data".into(), false),
            Err(error) => (None, format!("Cannot start simulation: {error}"), true),
        };
        Self {
            runtime,
            snapshot: None,
            scene: SceneView::default(),
            plot: PlotPanel::default(),
            length_m: parameters.length_m,
            mass_kg: parameters.bob_mass_kg,
            gravity_m_s2: parameters.gravitational_acceleration_m_s2,
            initial_angle_rad: parameters.initial_angle_rad,
            dt_s: 0.01,
            max_steps: Some(20_000),
            parameter_dirty: false,
            status,
            status_is_error,
            project_path: None,
            project_id: "pendulum-workbench".into(),
            project_title: "Nonlinear simple pendulum".into(),
            project_description: "Physica vertical-slice pendulum experiment".into(),
            pending_configuration: None,
            file_operation: None,
            show_notes: false,
        }
    }

    fn command(&mut self, command: RuntimeCommand) -> Option<u64> {
        if let Some(runtime) = &self.runtime {
            match runtime.try_command(command) {
                Ok(id) => return Some(id),
                Err(physica_runtime::CommandError::Busy) => {
                    self.set_error("Simulation command queue is busy; wait and retry.".into());
                }
                Err(physica_runtime::CommandError::Closed) => {
                    self.set_error(
                        "Simulation worker stopped; restart Physica to continue.".into(),
                    );
                }
            }
        } else {
            self.set_error("Simulation worker is unavailable; restart Physica to continue.".into());
        }
        None
    }

    fn set_error(&mut self, message: String) {
        self.status = message;
        self.status_is_error = true;
    }

    fn set_status(&mut self, message: impl Into<String>) {
        self.status = message.into();
        self.status_is_error = false;
    }

    fn drain_runtime(&mut self) {
        let Some(runtime) = &self.runtime else {
            return;
        };
        let mut latest_snapshot = None;
        let mut queued_events = Vec::new();
        while let Ok(snapshot) = runtime.snapshots().try_recv() {
            latest_snapshot = Some(snapshot);
        }
        while let Ok(event) = runtime.events().try_recv() {
            queued_events.push(event);
        }
        if let Some(snapshot) = latest_snapshot {
            if !self.parameter_dirty && self.pending_configuration.is_none() {
                if let Some(value) = snapshot.parameters.get("length") {
                    self.length_m = value;
                }
                if let Some(value) = snapshot.parameters.get("bob_mass") {
                    self.mass_kg = value;
                }
                if let Some(value) = snapshot.parameters.get("gravity") {
                    self.gravity_m_s2 = value;
                }
                if let Some(value) = snapshot.parameters.get("initial_angle") {
                    self.initial_angle_rad = value;
                }
                self.dt_s = snapshot.metadata.dt_s;
                self.max_steps = snapshot.max_steps;
            }
            self.snapshot = Some(snapshot);
        }
        for event in queued_events {
            self.handle_runtime_event(event);
        }
    }

    fn handle_runtime_event(&mut self, event: RuntimeEvent) {
        match event {
            RuntimeEvent::CommandFinished { request_id, result } => {
                if self
                    .pending_configuration
                    .as_ref()
                    .is_some_and(|pending| pending.request_id == request_id)
                {
                    if let Some(pending) = self.pending_configuration.take() {
                        match result {
                            Ok(()) => {
                                if let Some(path) = pending.opened_path {
                                    self.accept_opened_project(path, pending.submitted);
                                } else {
                                    // Correlate success with the submitted draft, even if a
                                    // future caller changes values while the inspector is locked.
                                    self.parameter_dirty = self.current_parameters().as_ref()
                                        != Some(&pending.submitted.parameters)
                                        || self.dt_s != pending.submitted.dt_s
                                        || self.max_steps != pending.submitted.max_steps;
                                    self.set_status(if self.parameter_dirty {
                                        "Submitted parameters applied; apply the newer draft to use it."
                                    } else {
                                        "Parameters applied · simulated data"
                                    });
                                }
                            }
                            Err(error) => self.set_error(format!(
                                "Configuration rejected: {error}. Edit parameters or retry OPEN."
                            )),
                        }
                    }
                    return;
                }
                if let Some(FileOperation::ReadingObservations {
                    request_id: pending_id,
                    acknowledged,
                    ..
                }) = self.file_operation.as_mut()
                    && *pending_id == request_id
                {
                    match result {
                        Ok(()) => *acknowledged = true,
                        Err(error) => {
                            self.file_operation = None;
                            self.file_error(FileAction::Csv, error);
                        }
                    }
                    return;
                }
                match result {
                    Ok(()) if !self.operation_pending() => {
                        self.set_status(format!("Command {request_id} applied · simulated data"))
                    }
                    Ok(()) => {}
                    Err(error) => self.set_error(error),
                }
            }
            RuntimeEvent::Error(error) => self.set_error(error),
            RuntimeEvent::Stopped => {
                self.pending_configuration = None;
                if matches!(
                    self.file_operation,
                    Some(FileOperation::ReadingObservations { .. })
                ) {
                    self.file_operation = None;
                }
                self.set_error("Simulation worker stopped; restart Physica to continue.".into());
            }
        }
    }

    fn operation_pending(&self) -> bool {
        self.pending_configuration.is_some() || self.file_operation.is_some()
    }

    fn require_idle(&mut self) -> bool {
        if self.pending_configuration.is_some() {
            self.set_error(
                "Configuration is awaiting the simulation worker; wait and retry.".into(),
            );
            false
        } else if self.file_operation.is_some() {
            self.set_error(
                "A file operation is in progress; finish or cancel its dialog if open, then retry."
                    .into(),
            );
            false
        } else {
            true
        }
    }

    fn current_parameters(&self) -> Option<ParameterSet> {
        let snapshot = self.snapshot.as_ref()?;
        ParameterSet::from_metadata(
            &snapshot.model_metadata,
            [
                ("length".into(), self.length_m),
                ("bob_mass".into(), self.mass_kg),
                ("gravity".into(), self.gravity_m_s2),
                ("initial_angle".into(), self.initial_angle_rad),
            ],
        )
        .ok()
    }

    fn apply_parameters(&mut self) {
        if !self.require_idle() {
            return;
        }
        let Some(submitted) = self.project() else {
            self.set_error(
                "Parameters are invalid or not ready; check the SI values and retry APPLY PARAMETERS."
                    .into(),
            );
            return;
        };
        let queued = self.command(RuntimeCommand::SetConfiguration {
            parameters: submitted.parameters.clone(),
            dt_s: submitted.dt_s,
            max_steps: submitted.max_steps,
        });
        if let Some(id) = queued {
            self.pending_configuration = Some(PendingConfiguration {
                request_id: id,
                submitted,
                opened_path: None,
            });
            self.set_status("Applying parameters · simulated data");
        }
    }

    fn project(&self) -> Option<PhysicaProject> {
        let snapshot = self.snapshot.as_ref()?;
        let parameters = self.current_parameters()?;
        Some(PhysicaProject {
            format: "physica".into(),
            schema_version: 1,
            project_id: self.project_id.clone(),
            title: self.project_title.clone(),
            description: self.project_description.clone(),
            model_id: snapshot.model_metadata.id.clone(),
            model_version: snapshot.model_metadata.version,
            parameters,
            dt_s: self.dt_s,
            max_steps: self.max_steps,
            data_provenance: DataProvenance::Simulated,
        })
    }

    fn save_project(&mut self) {
        if !self.require_idle() {
            return;
        }
        let Some(model_metadata) = self
            .snapshot
            .as_ref()
            .map(|snapshot| Arc::clone(&snapshot.model_metadata))
        else {
            self.set_error(
                "Model metadata is not ready; wait for the simulation and retry SAVE.".into(),
            );
            return;
        };
        let Some(project) = self.project() else {
            self.set_error(
                "Cannot save these parameters; check the SI values and retry SAVE.".into(),
            );
            return;
        };
        let path = self.project_path.clone();
        self.start_file_worker(FileAction::Save, "Saving project…", move || {
            let Some(path) = path.or_else(|| {
                rfd::FileDialog::new()
                    .add_filter("Physica project", &["physica"])
                    .set_file_name("pendulum.physica")
                    .save_file()
            }) else {
                return Ok(FileCompletion::Cancelled);
            };
            save_atomic(&path, &project, &model_metadata).map_err(|error| error.to_string())?;
            Ok(FileCompletion::Saved(path))
        });
    }

    fn open_project(&mut self) {
        if !self.require_idle() {
            return;
        }
        let Some(model_metadata) = self
            .snapshot
            .as_ref()
            .map(|snapshot| Arc::clone(&snapshot.model_metadata))
        else {
            self.set_error(
                "Model metadata is not ready; wait for the simulation and retry OPEN.".into(),
            );
            return;
        };
        self.start_file_worker(FileAction::Open, "Choose a project to open…", move || {
            let Some(path) = rfd::FileDialog::new()
                .add_filter("Physica project", &["physica"])
                .pick_file()
            else {
                return Ok(FileCompletion::Cancelled);
            };
            let project = load(&path, &model_metadata).map_err(|error| error.to_string())?;
            Ok(FileCompletion::Opened(path, project))
        });
    }

    fn accept_opened_project(&mut self, path: PathBuf, project: PhysicaProject) {
        // The file worker validated this model's required parameters before enqueue.
        if let Some(value) = project.parameters.get("length") {
            self.length_m = value;
        }
        if let Some(value) = project.parameters.get("bob_mass") {
            self.mass_kg = value;
        }
        if let Some(value) = project.parameters.get("gravity") {
            self.gravity_m_s2 = value;
        }
        if let Some(value) = project.parameters.get("initial_angle") {
            self.initial_angle_rad = value;
        }
        self.dt_s = project.dt_s;
        self.max_steps = project.max_steps;
        self.project_id = project.project_id;
        self.project_title = project.title;
        self.project_description = project.description;
        self.parameter_dirty = false;
        self.project_path = Some(path.clone());
        self.set_status(format!("Opened {} · simulated data", path.display()));
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.heading(
                egui::RichText::new("PHYSICA")
                    .monospace()
                    .color(theme::ACCENT),
            );
            ui.separator();
            if ui.available_width() > 400.0 {
                ui.label(
                    egui::RichText::new("NONLINEAR SIMPLE PENDULUM")
                        .monospace()
                        .strong(),
                );
            }
        });
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(!self.operation_pending(), egui::Button::new("CSV"))
                .clicked()
            {
                self.export_csv();
            }
            if ui
                .add_enabled(!self.operation_pending(), egui::Button::new("OPEN"))
                .clicked()
            {
                self.open_project();
            }
            if ui
                .add_enabled(!self.operation_pending(), egui::Button::new("SAVE"))
                .clicked()
            {
                self.save_project();
            }
            ui.separator();
            let run_state = self.snapshot.as_ref().map(|snapshot| snapshot.run_state);
            if run_state == Some(RunState::Running) {
                if ui.button("PAUSE").clicked() {
                    self.command(RuntimeCommand::Pause);
                }
            } else if ui.button("RUN").clicked() {
                self.command(RuntimeCommand::Start);
            }
            if ui.button("STEP").clicked() {
                self.command(RuntimeCommand::StepOnce);
            }
            if ui.button("RESET").clicked() {
                self.command(RuntimeCommand::Reset);
            }
            if ui.button("NOTES").clicked() {
                self.show_notes = !self.show_notes;
            }
        });
    }

    fn export_csv(&mut self) {
        if !self.require_idle() {
            return;
        }
        self.start_file_worker(FileAction::Csv, "Choose CSV destination…", move || {
            Ok(rfd::FileDialog::new()
                .add_filter("Simulated observations", &["csv"])
                .set_file_name("physica-observations.csv")
                .save_file()
                .map_or(FileCompletion::Cancelled, FileCompletion::CsvDestination))
        });
    }

    fn start_file_worker(
        &mut self,
        action: FileAction,
        status: &str,
        task: impl FnOnce() -> FileResult + Send + 'static,
    ) {
        if !self.require_idle() {
            return;
        }
        let (sender, receiver) = crossbeam_channel::bounded(1);
        // rfd 0.18 supports background dialogs in a windowed application.
        // Neither dialogs nor disk/serialization work may occupy the egui thread.
        match std::thread::Builder::new()
            .name("physica-file".into())
            .spawn(move || {
                let _ = sender.send(task());
            }) {
            Ok(_) => {
                self.file_operation = Some(FileOperation::Worker { action, receiver });
                self.set_status(status);
            }
            Err(error) => self.file_error(action, format!("Cannot start file worker: {error}")),
        }
    }

    fn file_error(&mut self, action: FileAction, error: String) {
        self.set_error(format!(
            "{} failed: {error}. {}",
            action.name(),
            action.recovery()
        ));
    }

    fn poll_file_operation(&mut self) {
        let Some(operation) = self.file_operation.take() else {
            return;
        };
        match operation {
            FileOperation::Worker { action, receiver } => match receiver.try_recv() {
                Ok(Ok(FileCompletion::Cancelled)) => {
                    self.set_status(format!("{} cancelled; ready to retry.", action.name()));
                }
                Ok(Ok(FileCompletion::Saved(path))) => {
                    self.project_path = Some(path.clone());
                    self.set_status(format!("Saved {} · simulated data", path.display()));
                }
                Ok(Ok(FileCompletion::Opened(path, project))) => {
                    let queued = self.command(RuntimeCommand::SetConfiguration {
                        parameters: project.parameters.clone(),
                        dt_s: project.dt_s,
                        max_steps: project.max_steps,
                    });
                    if let Some(request_id) = queued {
                        self.set_status(format!("Applying {} to the simulation…", path.display()));
                        self.pending_configuration = Some(PendingConfiguration {
                            request_id,
                            submitted: project,
                            opened_path: Some(path),
                        });
                    }
                }
                Ok(Ok(FileCompletion::CsvDestination(path))) => {
                    let (sender, receiver) = crossbeam_channel::bounded(1);
                    if let Some(request_id) = self.command(RuntimeCommand::ReadObservations(sender))
                    {
                        self.file_operation = Some(FileOperation::ReadingObservations {
                            request_id,
                            path,
                            receiver,
                            acknowledged: false,
                        });
                        self.set_status("Reading all retained scientific observations…");
                    }
                }
                Ok(Ok(FileCompletion::Exported(path, count))) => self.set_status(format!(
                    "Exported all {count} retained samples to {} · simulated data",
                    path.display()
                )),
                Ok(Err(error)) => self.file_error(action, error),
                Err(crossbeam_channel::TryRecvError::Empty) => {
                    self.file_operation = Some(FileOperation::Worker { action, receiver });
                }
                Err(crossbeam_channel::TryRecvError::Disconnected) => {
                    self.file_error(action, "File worker stopped without a result".into());
                }
            },
            FileOperation::ReadingObservations {
                request_id,
                path,
                receiver,
                acknowledged,
            } => {
                if !acknowledged {
                    self.file_operation = Some(FileOperation::ReadingObservations {
                        request_id,
                        path,
                        receiver,
                        acknowledged,
                    });
                    return;
                }
                match receiver.try_recv() {
                    Ok(run) => self.start_file_worker(
                        FileAction::Csv,
                        "Writing all retained simulated observations…",
                        move || {
                            save_observations_csv(
                                &path,
                                &run.metadata,
                                &run.parameters,
                                &run.samples,
                            )
                            .map_err(|error| error.to_string())?;
                            Ok(FileCompletion::Exported(path, run.samples.len()))
                        },
                    ),
                    Err(crossbeam_channel::TryRecvError::Empty) => {
                        self.file_operation = Some(FileOperation::ReadingObservations {
                            request_id,
                            path,
                            receiver,
                            acknowledged,
                        });
                    }
                    Err(crossbeam_channel::TryRecvError::Disconnected) => self.file_error(
                        FileAction::Csv,
                        "Scientific observation reply was not delivered".into(),
                    ),
                }
            }
        }
    }

    fn inspector(&mut self, ui: &mut egui::Ui) {
        theme::section_heading(ui, "Parameters · SI canonical");
        ui.label("Ideal point mass / massless rod");
        ui.add_space(4.0);
        ui.add_enabled_ui(!self.operation_pending(), |ui| {
            self.parameter_dirty |=
                parameter_control(ui, "Length", "m", &mut self.length_m, 0.001..=100.0);
            self.parameter_dirty |=
                parameter_control(ui, "Bob mass", "kg", &mut self.mass_kg, 0.001..=1_000.0);
            self.parameter_dirty |=
                parameter_control(ui, "Gravity", "m/s²", &mut self.gravity_m_s2, 0.001..=100.0);
            self.parameter_dirty |= parameter_control(
                ui,
                "Initial angle",
                "rad",
                &mut self.initial_angle_rad,
                -3.13..=3.13,
            );
            theme::section_heading(ui, "Numerical method");
            ui.horizontal(|ui| {
                ui.label("Fixed step");
                if ui
                    .add(
                        egui::DragValue::new(&mut self.dt_s)
                            .range(0.00001..=1.0)
                            .clamp_existing_to_range(false)
                            .speed(0.001),
                    )
                    .changed()
                {
                    self.parameter_dirty = true;
                }
                ui.label("s");
            });
            let mut limited = self.max_steps.is_some();
            if ui
                .checkbox(&mut limited, "Limit simulation steps")
                .changed()
            {
                // A default is chosen only when the user explicitly enables the limit.
                // Loading, rendering, applying and saving preserve None exactly.
                self.max_steps = limited.then_some(20_000);
                self.parameter_dirty = true;
            }
            if let Some(max_steps) = &mut self.max_steps {
                ui.horizontal(|ui| {
                    ui.label("Maximum steps");
                    self.parameter_dirty |= ui
                        .add(
                            egui::DragValue::new(max_steps)
                                .range(1..=u64::MAX)
                                .clamp_existing_to_range(false),
                        )
                        .changed();
                });
            } else {
                theme::muted(ui, "No step limit; recording memory limits still apply.");
            }
            if self.parameter_dirty && ui.button("APPLY PARAMETERS").clicked() {
                self.apply_parameters();
            }
        });
        if self.operation_pending() {
            ui.spinner();
            theme::muted(ui, "Parameters unlock when the pending operation finishes.");
        }
        theme::section_heading(ui, "Run status");
        let (time, state, count) = self
            .snapshot
            .as_ref()
            .map(|snapshot| {
                (
                    snapshot.time_s,
                    format!("{:?}", snapshot.run_state).to_uppercase(),
                    snapshot.observation_count,
                )
            })
            .unwrap_or((0.0, "STARTING".into(), 0));
        ui.monospace(format!("t = {time:.5} s"));
        ui.monospace(format!("state = {state}"));
        ui.monospace(format!("samples = {count}"));
        let status_color = if self.status_is_error {
            theme::ERROR
        } else {
            theme::MUTED
        };
        ui.colored_label(status_color, &self.status);
        theme::muted(
            ui,
            "Space: run/pause · →: step\nCtrl+S: save · Ctrl+O: open\nCtrl+Shift+E: export CSV",
        );
    }
}

fn parameter_control(
    ui: &mut egui::Ui,
    label: &str,
    unit: &str,
    value: &mut f64,
    range: std::ops::RangeInclusive<f64>,
) -> bool {
    ui.horizontal(|ui| {
        ui.label(label);
        let changed = ui
            .add(
                egui::DragValue::new(value)
                    .range(range)
                    .clamp_existing_to_range(false)
                    .speed(0.01),
            )
            .changed();
        ui.colored_label(theme::MUTED, unit);
        changed
    })
    .inner
}

fn consume_exact_key(
    input: &mut egui::InputState,
    modifiers: egui::Modifiers,
    key: egui::Key,
) -> bool {
    let mut consumed = false;
    input.events.retain(|event| {
        let matches = matches!(event, egui::Event::Key {
            key: event_key, modifiers: event_modifiers, pressed: true, ..
        } if *event_key == key && event_modifiers.matches_exact(modifiers));
        consumed |= matches;
        !matches
    });
    consumed
}

impl PhysicaApp {
    fn show(&mut self, ui: &mut egui::Ui) {
        self.drain_runtime();
        self.poll_file_operation();
        if !ui.ctx().egui_wants_keyboard_input() {
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Space)) {
                let running = self
                    .snapshot
                    .as_ref()
                    .is_some_and(|s| s.run_state == RunState::Running);
                self.command(if running {
                    RuntimeCommand::Pause
                } else {
                    RuntimeCommand::Start
                });
            }
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight)) {
                self.command(RuntimeCommand::StepOnce);
            }
        }
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::S)) {
            self.save_project();
        }
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::O)) {
            self.open_project();
        }
        if ui.input_mut(|input| {
            consume_exact_key(
                input,
                egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                egui::Key::E,
            )
        }) {
            self.export_csv();
        }
        ui.ctx().request_repaint_after(Duration::from_millis(16));
        egui::Panel::top("top-bar")
            .frame(egui::Frame::NONE.fill(theme::SURFACE).inner_margin(10.0))
            .show(ui, |ui| self.top_bar(ui));
        egui::Panel::bottom("analysis")
            .resizable(true)
            .default_size(330.0)
            .show(ui, |ui| self.plot.ui(ui, self.snapshot.as_ref()));
        egui::Panel::left("inspector")
            .resizable(true)
            .default_size(275.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| self.inspector(ui));
            });
        if ui.available_width() >= 900.0 {
            egui::Panel::right("education")
                .resizable(true)
                .default_size(285.0)
                .show(ui, |ui| {
                    egui::ScrollArea::vertical().show(ui, education_panel::show);
                });
        }
        if self.show_notes {
            egui::Window::new("Model notes")
                .open(&mut self.show_notes)
                .default_width(320.0)
                .show(ui.ctx(), education_panel::show);
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme::BG).inner_margin(8.0))
            .show(ui, |ui| self.scene.ui(ui, self.snapshot.as_ref()));
    }
}

impl eframe::App for PhysicaApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ready_app() -> (egui::Context, PhysicaApp) {
        let ctx = egui::Context::default();
        let mut app = PhysicaApp::with_context(&ctx);
        app.snapshot = Some(
            app.runtime
                .as_ref()
                .expect("runtime")
                .snapshots()
                .recv_timeout(Duration::from_secs(2))
                .expect("initial snapshot"),
        );
        (ctx, app)
    }

    fn receive_ack(app: &PhysicaApp) -> RuntimeEvent {
        app.runtime
            .as_ref()
            .expect("runtime")
            .events()
            .recv_timeout(Duration::from_secs(2))
            .expect("runtime acknowledgement")
    }

    fn finish_file_worker(app: &mut PhysicaApp) {
        assert!(matches!(
            app.file_operation,
            Some(FileOperation::Worker { .. })
        ));
        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        loop {
            {
                let Some(FileOperation::Worker { receiver, .. }) = &app.file_operation else {
                    return;
                };
                // Readiness can be spurious; poll consumes the result under one deadline.
                let mut select = crossbeam_channel::Select::new();
                select.recv(receiver);
                select
                    .ready_deadline(deadline)
                    .expect("file completion ready");
            }
            app.poll_file_operation();
        }
    }

    fn deliver_file_result(app: &mut PhysicaApp, action: FileAction, result: FileResult) {
        assert!(!app.operation_pending());
        let (sender, receiver) = crossbeam_channel::bounded(1);
        assert!(sender.send(result).is_ok());
        app.file_operation = Some(FileOperation::Worker { action, receiver });
        app.poll_file_operation();
    }

    fn load_without_dialog(app: &mut PhysicaApp, path: PathBuf) {
        let metadata = Arc::clone(&app.snapshot.as_ref().expect("snapshot").model_metadata);
        app.start_file_worker(FileAction::Open, "Loading test project…", move || {
            let project = load(&path, &metadata).map_err(|error| error.to_string())?;
            Ok(FileCompletion::Opened(path, project))
        });
        finish_file_worker(app);
    }

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            static SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            loop {
                let index = SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let path = std::env::temp_dir()
                    .join(format!("physica-ui-files-{}-{index}", std::process::id()));
                match std::fs::create_dir(&path) {
                    Ok(()) => return Self(path),
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                    Err(error) => panic!("cannot create test directory: {error}"),
                }
            }
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            if let Ok(entries) = std::fs::read_dir(&self.0) {
                for entry in entries.flatten() {
                    let _ = std::fs::remove_file(entry.path());
                }
            }
            let _ = std::fs::remove_dir(&self.0);
        }
    }

    #[test]
    fn workbench_renders_narrow_and_wide_and_configuration_reaches_worker() {
        let (ctx, mut app) = ready_app();
        for width in [717.0, 1488.0] {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(width, 926.0),
                )),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| app.show(ui));
            assert!(!output.shapes.is_empty());
            output.textures_delta.clear();
        }
        app.length_m = 2.0;
        app.dt_s = 0.005;
        app.parameter_dirty = true;
        app.apply_parameters();
        let runtime = app.runtime.as_ref().expect("runtime");
        let event = runtime
            .events()
            .recv_timeout(Duration::from_secs(2))
            .expect("ack");
        assert!(matches!(
            event,
            RuntimeEvent::CommandFinished { result: Ok(()), .. }
        ));
        // A read command is ordered after the configuration by the worker.
        let (tx, rx) = crossbeam_channel::bounded(1);
        runtime
            .try_command(RuntimeCommand::ReadObservations(tx))
            .expect("read");
        let run = rx
            .recv_timeout(Duration::from_secs(2))
            .expect("recorded run");
        assert_eq!(run.parameters.get("length"), Some(2.0));
        assert_eq!(run.metadata.dt_s, 0.005);
        assert_eq!(run.samples.len(), 1);
        app.handle_runtime_event(event);
        assert!(!app.parameter_dirty);
        assert!(!app.operation_pending());
    }

    #[test]
    fn delayed_configuration_ack_preserves_newer_draft_and_blocks_other_operations() {
        let (_, mut app) = ready_app();
        app.length_m = 2.0;
        app.parameter_dirty = true;
        app.apply_parameters();
        let request_id = app
            .pending_configuration
            .as_ref()
            .expect("pending")
            .request_id;
        let delayed_ack = receive_ack(&app);
        assert!(app.parameter_dirty, "enqueue is not success");

        // None of these entry points may enqueue another operation or open a dialog.
        app.apply_parameters();
        app.open_project();
        app.save_project();
        app.export_csv();
        assert_eq!(
            app.pending_configuration
                .as_ref()
                .expect("pending")
                .request_id,
            request_id
        );
        assert!(app.file_operation.is_none());

        // The inspector is disabled, but future programmatic edits must also be safe.
        app.length_m = 3.0;
        app.dt_s = 0.003;
        app.max_steps = None;
        app.handle_runtime_event(RuntimeEvent::CommandFinished {
            request_id: request_id + 100,
            result: Ok(()),
        });
        assert!(app.pending_configuration.is_some());
        app.handle_runtime_event(delayed_ack);
        app.drain_runtime();
        assert!(app.pending_configuration.is_none());
        assert!(app.parameter_dirty);
        assert_eq!(app.length_m, 3.0);
        assert_eq!(app.dt_s, 0.003);
        assert_eq!(app.max_steps, None);
        assert!(app.status.contains("newer draft"));

        app.apply_parameters();
        app.handle_runtime_event(receive_ack(&app));
        assert!(!app.parameter_dirty);
        assert!(!app.operation_pending());
    }

    #[test]
    fn rejected_configuration_keeps_draft_available_for_correction() {
        let (_, mut app) = ready_app();
        app.length_m = 2.0;
        app.dt_s = -0.01;
        app.parameter_dirty = true;
        app.apply_parameters();
        let event = receive_ack(&app);
        assert!(matches!(
            event,
            RuntimeEvent::CommandFinished { result: Err(_), .. }
        ));
        app.handle_runtime_event(event);
        app.drain_runtime();
        assert!(!app.operation_pending());
        assert!(app.parameter_dirty);
        assert_eq!(app.length_m, 2.0);
        assert_eq!(app.dt_s, -0.01);
        assert!(app.status_is_error);
        assert!(app.status.contains("Edit parameters"));
    }

    #[test]
    fn pending_file_worker_allows_frames_and_only_one_operation() {
        let (ctx, mut app) = ready_app();
        let ui_thread = std::thread::current().id();
        let (started_sender, started_receiver) = crossbeam_channel::bounded(1);
        let (release_sender, release_receiver) = crossbeam_channel::bounded(1);
        app.start_file_worker(
            FileAction::Save,
            "Waiting for test file operation…",
            move || {
                let _ = started_sender.send(std::thread::current().id());
                release_receiver
                    .recv_timeout(Duration::from_secs(10))
                    .map_err(|error| error.to_string())?;
                Ok(FileCompletion::Cancelled)
            },
        );
        assert_ne!(
            started_receiver
                .recv_timeout(Duration::from_secs(2))
                .expect("file thread started"),
            ui_thread
        );
        let draft = app.project().expect("draft");
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| app.show(ui));
        assert!(!output.shapes.is_empty());
        output.textures_delta.clear();
        assert!(app.file_operation.is_some());
        assert_eq!(app.project().expect("unchanged draft"), draft);

        app.open_project();
        app.save_project();
        app.export_csv();
        app.apply_parameters();
        let (unexpected_sender, unexpected_receiver) = crossbeam_channel::bounded(1);
        app.start_file_worker(FileAction::Open, "Must not start", move || {
            let _ = unexpected_sender.send(());
            Ok(FileCompletion::Cancelled)
        });
        assert!(matches!(
            app.file_operation,
            Some(FileOperation::Worker {
                action: FileAction::Save,
                ..
            })
        ));
        assert!(unexpected_receiver.try_recv().is_err());
        assert!(app.pending_configuration.is_none());
        release_sender.send(()).expect("release file thread");
        finish_file_worker(&mut app);
        assert!(!app.operation_pending());
        assert!(!app.status_is_error);
        assert!(app.status.contains("cancelled"));
    }

    #[test]
    fn file_poll_handles_empty_error_cancel_and_disconnection_without_losing_project() {
        let (_, mut app) = ready_app();
        app.project_path = Some(PathBuf::from("original.physica"));
        app.length_m = 2.5;
        app.parameter_dirty = true;
        let draft = app.project().expect("draft");
        let (sender, receiver) = crossbeam_channel::bounded(1);
        app.file_operation = Some(FileOperation::Worker {
            action: FileAction::Save,
            receiver,
        });
        app.poll_file_operation();
        assert!(app.operation_pending());
        assert!(sender.send(Err("disk full".into())).is_ok());
        app.poll_file_operation();
        assert!(!app.operation_pending());
        assert!(app.status_is_error);
        assert!(app.status.contains("disk full"));
        assert!(app.status.contains("retry SAVE"));

        for action in [FileAction::Open, FileAction::Save, FileAction::Csv] {
            deliver_file_result(&mut app, action, Ok(FileCompletion::Cancelled));
            assert!(!app.operation_pending());
            assert!(!app.status_is_error);
            assert!(app.status.contains("cancelled"));
        }
        let (sender, receiver) = crossbeam_channel::bounded(1);
        drop(sender);
        app.file_operation = Some(FileOperation::Worker {
            action: FileAction::Open,
            receiver,
        });
        app.poll_file_operation();
        assert!(!app.operation_pending());
        assert!(app.status_is_error);
        assert!(app.status.contains("retry OPEN"));
        assert_eq!(app.project_path, Some(PathBuf::from("original.physica")));
        assert_eq!(app.project().expect("preserved draft"), draft);
        assert!(app.parameter_dirty);
    }

    #[test]
    fn open_ack_and_save_known_path_preserve_identity_and_optional_step_limit() {
        let directory = TestDirectory::new();
        let (ctx, mut app) = ready_app();
        for (index, max_steps) in [None, Some(37), Some(u64::MAX - 1)].into_iter().enumerate() {
            let previous_path = app.project_path.clone();
            let previous_draft = app.project().expect("previous draft");
            let path = directory.0.join(format!("project-{index}.physica"));
            let mut project = previous_draft.clone();
            project.project_id = format!("external-{index}");
            project.title = format!("Simulated маятник {index}");
            project.description = "Imported description\nPreserve on save.".into();
            project.max_steps = max_steps;
            project.dt_s = 0.005;
            project
                .parameters
                .set_from_metadata(
                    &app.snapshot.as_ref().expect("snapshot").model_metadata,
                    "length",
                    500.0 + index as f64,
                )
                .expect("valid length outside the inspector's drag range");
            let metadata = Arc::clone(&app.snapshot.as_ref().expect("snapshot").model_metadata);
            save_atomic(&path, &project, &metadata).expect("external project");
            load_without_dialog(&mut app, path.clone());
            assert!(app.pending_configuration.is_some());
            assert_eq!(app.project_path, previous_path);
            assert_eq!(app.project().expect("not yet applied"), previous_draft);
            assert!(!app.status.starts_with("Opened"));
            app.handle_runtime_event(receive_ack(&app));
            assert_eq!(app.project_path, Some(path.clone()));
            assert_eq!(app.project().expect("opened project"), project);
            assert!(!app.parameter_dirty);
            assert!(app.status.starts_with("Opened"));

            // Rendering must not clamp loaded values or replace None with a default.
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| app.inspector(ui));
            output.textures_delta.clear();
            assert_eq!(app.project().expect("rendered project"), project);
            app.save_project();
            assert!(app.file_operation.is_some());
            assert!(!app.status.starts_with("Saved"));
            finish_file_worker(&mut app);
            assert!(!app.operation_pending());
            assert!(!app.status_is_error, "{}", app.status);
            assert!(app.status.starts_with("Saved"));
            assert_eq!(load(&path, &metadata).expect("saved project"), project);
        }
    }

    #[test]
    fn failed_open_configuration_and_unavailable_worker_preserve_path_and_draft() {
        let directory = TestDirectory::new();
        let (_, mut app) = ready_app();
        app.project_path = Some(PathBuf::from("original.physica"));
        app.length_m = 3.0;
        app.parameter_dirty = true;
        let original = app.project().expect("original draft");
        let mut project = original.clone();
        let metadata = Arc::clone(&app.snapshot.as_ref().expect("snapshot").model_metadata);
        project
            .parameters
            .set_from_metadata(&metadata, "bob_mass", f64::MAX)
            .expect("finite mass");
        project
            .parameters
            .set_from_metadata(&metadata, "length", 1000.0)
            .expect("finite length");
        let path = directory.0.join("overflow-energy.physica");
        // The project DTO is valid; constructing its initial observation fails.
        save_atomic(&path, &project, &metadata).expect("valid project document");
        load_without_dialog(&mut app, path.clone());
        let event = receive_ack(&app);
        assert!(matches!(
            event,
            RuntimeEvent::CommandFinished { result: Err(_), .. }
        ));
        app.handle_runtime_event(event);
        assert!(!app.operation_pending());
        assert!(app.status_is_error);
        assert_eq!(app.project_path, Some(PathBuf::from("original.physica")));
        assert_eq!(app.project().expect("preserved draft"), original);
        assert!(app.parameter_dirty);

        drop(app.runtime.take());
        deliver_file_result(
            &mut app,
            FileAction::Open,
            Ok(FileCompletion::Opened(path, project)),
        );
        assert!(!app.operation_pending());
        assert!(app.status_is_error);
        assert!(app.status.contains("restart Physica"));
        assert_eq!(app.project_path, Some(PathBuf::from("original.physica")));
        assert_eq!(app.project().expect("preserved draft"), original);
    }

    #[test]
    fn failed_save_known_path_can_retry_without_dialog_or_draft_loss() {
        let directory = TestDirectory::new();
        let (_, mut app) = ready_app();
        app.max_steps = None;
        app.parameter_dirty = true;
        let draft = app.project().expect("draft");
        let missing_parent = directory.0.join("missing").join("project.physica");
        app.project_path = Some(missing_parent.clone());
        app.save_project();
        finish_file_worker(&mut app);
        assert!(!app.operation_pending());
        assert!(app.status_is_error);
        assert!(app.status.contains("retry SAVE"));
        assert_eq!(app.project_path, Some(missing_parent));
        assert_eq!(app.project().expect("preserved draft"), draft);

        let path = directory.0.join("retry.physica");
        app.project_path = Some(path.clone());
        app.save_project();
        finish_file_worker(&mut app);
        assert!(!app.operation_pending());
        assert!(!app.status_is_error, "{}", app.status);
        assert!(app.status.starts_with("Saved"));
        assert!(app.parameter_dirty, "saving does not apply a runtime draft");
        let metadata = &app.snapshot.as_ref().expect("snapshot").model_metadata;
        assert_eq!(load(&path, metadata).expect("retried save"), draft);
    }

    #[test]
    fn csv_waits_for_read_ack_and_exports_full_recording_instead_of_stale_ui_snapshot() {
        let directory = TestDirectory::new();
        let (_, mut app) = ready_app();
        for _ in 0..12 {
            app.command(RuntimeCommand::StepOnce).expect("step queued");
            assert!(matches!(
                receive_ack(&app),
                RuntimeEvent::CommandFinished { result: Ok(()), .. }
            ));
        }
        assert_eq!(
            app.snapshot
                .as_ref()
                .expect("stale snapshot")
                .observation_count,
            1
        );
        let path = directory.0.join("observations.csv");
        deliver_file_result(
            &mut app,
            FileAction::Csv,
            Ok(FileCompletion::CsvDestination(path.clone())),
        );
        let event = receive_ack(&app);
        app.poll_file_operation();
        assert!(matches!(
            app.file_operation,
            Some(FileOperation::ReadingObservations {
                acknowledged: false,
                ..
            })
        ));
        assert!(!path.exists(), "no write before runtime acknowledgement");
        assert!(!app.status.starts_with("Exported"));
        app.handle_runtime_event(event);
        app.poll_file_operation();
        assert!(matches!(
            app.file_operation,
            Some(FileOperation::Worker { .. })
        ));
        assert!(!app.status.starts_with("Exported"));
        finish_file_worker(&mut app);
        assert!(!app.operation_pending());
        assert!(!app.status_is_error, "{}", app.status);
        assert!(app.status.contains("all 13 retained samples"));
        assert!(app.status.contains("simulated data"));
        let csv = std::fs::read_to_string(&path).expect("CSV output");
        assert_eq!(
            csv.lines()
                .filter(|line| line.contains(",\"angle\","))
                .count(),
            13
        );
        assert!(csv.contains("\"0.12\",\"angle\""));
        assert!(csv.contains("\"simulated\""));
    }

    #[test]
    fn csv_read_failure_releases_operation_for_retry() {
        let (_, mut app) = ready_app();
        let (sender, receiver) = crossbeam_channel::bounded(1);
        app.file_operation = Some(FileOperation::ReadingObservations {
            request_id: 77,
            path: PathBuf::from("unused.csv"),
            receiver,
            acknowledged: false,
        });
        app.handle_runtime_event(RuntimeEvent::CommandFinished {
            request_id: 78,
            result: Ok(()),
        });
        assert!(matches!(
            app.file_operation,
            Some(FileOperation::ReadingObservations {
                acknowledged: false,
                ..
            })
        ));
        app.handle_runtime_event(RuntimeEvent::CommandFinished {
            request_id: 77,
            result: Err("observation request rejected".into()),
        });
        assert!(!app.operation_pending());
        assert!(app.status_is_error);
        assert!(app.status.contains("retry CSV"));

        drop(sender);
        let (sender, receiver) = crossbeam_channel::bounded(1);
        drop(sender);
        app.file_operation = Some(FileOperation::ReadingObservations {
            request_id: 79,
            path: PathBuf::from("unused.csv"),
            receiver,
            acknowledged: true,
        });
        app.poll_file_operation();
        assert!(!app.operation_pending());
        assert!(app.status_is_error);
        assert!(app.status.contains("not delivered"));
    }

    #[test]
    fn csv_export_shortcut_requires_exact_command_shift_e() {
        for (modifiers, expected) in [
            (egui::Modifiers::NONE, false),
            (egui::Modifiers::COMMAND, false),
            (egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, true),
            (
                egui::Modifiers::COMMAND | egui::Modifiers::SHIFT | egui::Modifiers::ALT,
                false,
            ),
            (
                egui::Modifiers::CTRL | egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                true,
            ),
        ] {
            let mut input = egui::InputState::default();
            input.events.push(egui::Event::Key {
                key: egui::Key::E,
                physical_key: Some(egui::Key::E),
                pressed: true,
                repeat: false,
                modifiers,
            });
            assert_eq!(
                consume_exact_key(
                    &mut input,
                    egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                    egui::Key::E,
                ),
                expected
            );
            assert_eq!(input.events.is_empty(), expected);
        }
    }
}
