use std::{path::PathBuf, sync::Arc, time::Duration};

use eframe::egui;
use physica_classical::{PendulumModel, PendulumParameters};
use physica_core::{DataProvenance, ParameterSet};
use physica_project::{PhysicaProject, load, save_atomic, save_observations_csv};
use physica_runtime::{RunState, RuntimeCommand, RuntimeEvent, SimulationSnapshot, spawn_runtime};

use crate::{education_panel, plot_panel::PlotPanel, scene_view::SceneView, theme};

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
    pending_configuration: Option<u64>,
    pending_export: Option<(
        PathBuf,
        crossbeam_channel::Receiver<physica_runtime::RecordedRun>,
    )>,
    export_result: Option<crossbeam_channel::Receiver<Result<usize, String>>>,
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
            pending_configuration: None,
            pending_export: None,
            export_result: None,
            show_notes: false,
        }
    }

    fn command(&mut self, command: RuntimeCommand) -> Option<u64> {
        if let Some(runtime) = &self.runtime {
            match runtime.try_command(command) {
                Ok(id) => return Some(id),
                Err(error) => self.set_error(format!("command unavailable: {error:?}")),
            }
        } else {
            self.set_error("simulation worker is unavailable".into());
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
            match event {
                RuntimeEvent::CommandFinished { request_id, result } => {
                    if self.pending_configuration == Some(request_id) {
                        self.pending_configuration = None;
                        if result.is_ok() {
                            self.parameter_dirty = false;
                        }
                    }
                    match result {
                        Ok(()) => self
                            .set_status(format!("Command {request_id} applied · simulated data")),
                        Err(error) => self.set_error(error),
                    }
                }
                RuntimeEvent::Error(error) => self.set_error(error),
                RuntimeEvent::Stopped => self.set_status("Worker stopped"),
            }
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
        let Some(parameters) = self.current_parameters() else {
            self.set_error(
                "parameter values are invalid or the model metadata is unavailable".into(),
            );
            return;
        };
        let queued = self.command(RuntimeCommand::SetConfiguration {
            parameters,
            dt_s: self.dt_s,
            max_steps: self.max_steps,
        });
        if let Some(id) = queued {
            self.pending_configuration = Some(id);
            self.set_status("Applying parameters · simulated data");
        }
    }

    fn project(&self) -> Option<PhysicaProject> {
        let snapshot = self.snapshot.as_ref()?;
        let parameters = self.current_parameters()?;
        Some(PhysicaProject {
            format: "physica".into(),
            schema_version: 1,
            project_id: "pendulum-workbench".into(),
            title: "Nonlinear simple pendulum".into(),
            description: "Physica vertical-slice pendulum experiment".into(),
            model_id: snapshot.model_metadata.id.clone(),
            model_version: snapshot.model_metadata.version,
            parameters,
            dt_s: self.dt_s,
            max_steps: self.max_steps,
            data_provenance: DataProvenance::Simulated,
        })
    }

    fn save_project(&mut self) {
        let Some(model_metadata) = self
            .snapshot
            .as_ref()
            .map(|snapshot| Arc::clone(&snapshot.model_metadata))
        else {
            self.set_error("model metadata is not ready".into());
            return;
        };
        let Some(project) = self.project() else {
            self.set_error("cannot construct a valid project".into());
            return;
        };
        let path = self.project_path.clone().or_else(|| {
            rfd::FileDialog::new()
                .add_filter("Physica project", &["physica"])
                .set_file_name("pendulum.physica")
                .save_file()
        });
        let Some(path) = path else {
            return;
        };
        match save_atomic(&path, &project, &model_metadata) {
            Ok(()) => {
                self.project_path = Some(path.clone());
                self.set_status(format!("Saved {} · simulated data", path.display()));
            }
            Err(error) => self.set_error(error.to_string()),
        }
    }

    fn open_project(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Physica project", &["physica"])
            .pick_file()
        else {
            return;
        };
        let Some(model_metadata) = self
            .snapshot
            .as_ref()
            .map(|snapshot| Arc::clone(&snapshot.model_metadata))
        else {
            self.set_error("model metadata is not ready".into());
            return;
        };
        match load(&path, &model_metadata) {
            Ok(project) => {
                self.length_m = project.parameters.get("length").unwrap_or(self.length_m);
                self.mass_kg = project.parameters.get("bob_mass").unwrap_or(self.mass_kg);
                self.gravity_m_s2 = project
                    .parameters
                    .get("gravity")
                    .unwrap_or(self.gravity_m_s2);
                self.initial_angle_rad = project
                    .parameters
                    .get("initial_angle")
                    .unwrap_or(self.initial_angle_rad);
                self.dt_s = project.dt_s;
                self.max_steps = project.max_steps;
                self.parameter_dirty = false;
                let queued = self.command(RuntimeCommand::SetConfiguration {
                    parameters: project.parameters,
                    dt_s: project.dt_s,
                    max_steps: project.max_steps,
                });
                if let Some(id) = queued {
                    self.pending_configuration = Some(id);
                    self.parameter_dirty = true;
                    self.project_path = Some(path.clone());
                    self.set_status(format!("Opening {} · simulated data", path.display()));
                }
            }
            Err(error) => self.set_error(error.to_string()),
        }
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
                .add_enabled(
                    self.pending_export.is_none() && self.export_result.is_none(),
                    egui::Button::new("CSV"),
                )
                .clicked()
            {
                self.export_csv();
            }
            if ui.button("OPEN").clicked() {
                self.open_project();
            }
            if ui.button("SAVE").clicked() {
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
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Simulated observations", &["csv"])
            .set_file_name("physica-observations.csv")
            .save_file()
        else {
            return;
        };
        let (tx, rx) = crossbeam_channel::bounded(1);
        if self.command(RuntimeCommand::ReadObservations(tx)).is_some() {
            self.pending_export = Some((path, rx));
            self.set_status("Reading retained scientific observations…");
        }
    }

    fn poll_export(&mut self) {
        if let Some((path, receiver)) = self.pending_export.take() {
            match receiver.try_recv() {
                Ok(run) => {
                    let (tx, rx) = crossbeam_channel::bounded(1);
                    self.export_result = Some(rx);
                    std::thread::spawn(move || {
                        let result = save_observations_csv(
                            &path,
                            &run.metadata,
                            &run.parameters,
                            &run.samples,
                        )
                        .map(|()| run.samples.len())
                        .map_err(|e| e.to_string());
                        let _ = tx.send(result);
                    });
                }
                Err(crossbeam_channel::TryRecvError::Empty) => {
                    self.pending_export = Some((path, receiver))
                }
                Err(_) => self.set_error("Scientific output request failed".into()),
            }
        }
        if let Some(receiver) = self.export_result.take() {
            match receiver.try_recv() {
                Ok(Ok(count)) => self.set_status(format!(
                    "Exported all {count} retained samples · simulated data"
                )),
                Ok(Err(error)) => self.set_error(error),
                Err(crossbeam_channel::TryRecvError::Empty) => self.export_result = Some(receiver),
                Err(_) => self.set_error("CSV export worker stopped".into()),
            }
        }
    }

    fn inspector(&mut self, ui: &mut egui::Ui) {
        theme::section_heading(ui, "Parameters · SI canonical");
        ui.label("Ideal point mass / massless rod");
        ui.add_space(4.0);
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
                        .speed(0.001),
                )
                .changed()
            {
                self.parameter_dirty = true;
            }
            ui.label("s");
        });
        if self.parameter_dirty && ui.button("APPLY PARAMETERS").clicked() {
            self.apply_parameters();
        }
        if self.pending_configuration.is_some() {
            ui.spinner();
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
            "Space: run/pause · →: step\nCtrl+S: save · Ctrl+O: open",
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
            .add(egui::DragValue::new(value).range(range).speed(0.01))
            .changed();
        ui.colored_label(theme::MUTED, unit);
        changed
    })
    .inner
}

impl PhysicaApp {
    fn show(&mut self, ui: &mut egui::Ui) {
        self.drain_runtime();
        self.poll_export();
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

    #[test]
    fn workbench_renders_narrow_and_wide_and_configuration_reaches_worker() {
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
    }
}
