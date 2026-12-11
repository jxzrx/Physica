use std::collections::VecDeque;
use std::sync::Arc;

use eframe::egui;
use egui_plot::{Legend, Line, Plot, Points};
use physica_core::{
    DataProvenance, Dimension, ModelMetadata, ObservationSample, ParameterSet, RunMetadata,
};
use physica_runtime::SimulationSnapshot;

const MAX_PREVIEW_POINTS: usize = 2_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PrimaryVariable {
    Angle,
    AngularVelocity,
    Position,
    Velocity,
    Acceleration,
}

impl PrimaryVariable {
    fn series(self) -> PreviewSeries {
        match self {
            Self::Angle => PreviewSeries::Angle,
            Self::AngularVelocity => PreviewSeries::AngularVelocity,
            Self::Position => PreviewSeries::Position,
            Self::Velocity => PreviewSeries::Velocity,
            Self::Acceleration => PreviewSeries::Acceleration,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum EnergyVariable {
    Total,
    Kinetic,
    Potential,
    DrivePower,
    DissipatedPower,
    NetPower,
}

impl EnergyVariable {
    fn series(self) -> PreviewSeries {
        match self {
            Self::Total => PreviewSeries::TotalEnergy,
            Self::Kinetic => PreviewSeries::KineticEnergy,
            Self::Potential => PreviewSeries::PotentialEnergy,
            Self::DrivePower => PreviewSeries::DrivePower,
            Self::DissipatedPower => PreviewSeries::DissipatedPower,
            Self::NetPower => PreviewSeries::NetPower,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PreviewSeries {
    Angle,
    AngularVelocity,
    KineticEnergy,
    PotentialEnergy,
    TotalEnergy,
    SmallAngleReference,
    Position,
    Velocity,
    Acceleration,
    DrivePower,
    DissipatedPower,
    NetPower,
}

impl PreviewSeries {
    const ALL: [Self; 6] = [
        Self::Angle,
        Self::AngularVelocity,
        Self::KineticEnergy,
        Self::PotentialEnergy,
        Self::TotalEnergy,
        Self::SmallAngleReference,
    ];

    const OSCILLATOR: [Self; 9] = [
        Self::Position,
        Self::Velocity,
        Self::Acceleration,
        Self::KineticEnergy,
        Self::PotentialEnergy,
        Self::TotalEnergy,
        Self::DrivePower,
        Self::DissipatedPower,
        Self::NetPower,
    ];

    fn id(self) -> &'static str {
        match self {
            Self::Angle => "angle",
            Self::AngularVelocity => "angular_velocity",
            Self::KineticEnergy => "kinetic_energy",
            Self::PotentialEnergy => "potential_energy",
            Self::TotalEnergy => "total_energy",
            Self::SmallAngleReference => "small_angle_reference",
            Self::Position => "position_x",
            Self::Velocity => "velocity_x",
            Self::Acceleration => "acceleration_x",
            Self::DrivePower => "drive_power",
            Self::DissipatedPower => "dissipated_power",
            Self::NetPower => "net_power",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Angle => "Angle θ",
            Self::AngularVelocity => "Angular velocity ω",
            Self::KineticEnergy => "Kinetic energy",
            Self::PotentialEnergy => "Potential energy",
            Self::TotalEnergy => "Total energy",
            Self::SmallAngleReference => "Small-angle approximation",
            Self::Position => "Displacement x",
            Self::Velocity => "Velocity x",
            Self::Acceleration => "Acceleration x",
            Self::DrivePower => "Drive power",
            Self::DissipatedPower => "Dissipated power",
            Self::NetPower => "Net power",
        }
    }

    fn unit(self) -> &'static str {
        match self {
            Self::Angle | Self::SmallAngleReference => "rad",
            Self::AngularVelocity => "rad/s",
            Self::KineticEnergy | Self::PotentialEnergy | Self::TotalEnergy => "J",
            Self::Position => "m",
            Self::Velocity => "m/s",
            Self::Acceleration => "m/s^2",
            Self::DrivePower | Self::DissipatedPower | Self::NetPower => "W",
        }
    }

    fn dimension(self) -> Dimension {
        match self {
            Self::Angle | Self::SmallAngleReference => Dimension::DIMENSIONLESS,
            Self::AngularVelocity => Dimension::inverse_time(),
            Self::KineticEnergy | Self::PotentialEnergy | Self::TotalEnergy => Dimension::energy(),
            Self::Position => Dimension::LENGTH,
            Self::Velocity => Dimension::velocity(),
            Self::Acceleration => Dimension::acceleration(),
            Self::DrivePower | Self::DissipatedPower | Self::NetPower => {
                Dimension([2, 1, -3, 0, 0, 0, 0])
            }
        }
    }

    fn axis_label(self) -> &'static str {
        match self {
            Self::Angle | Self::SmallAngleReference => "Angle θ (rad)",
            Self::AngularVelocity => "Angular velocity ω (rad/s)",
            Self::KineticEnergy => "Kinetic energy (J)",
            Self::PotentialEnergy => "Potential energy (J)",
            Self::TotalEnergy => "Total energy (J)",
            Self::Position => "Displacement x (m)",
            Self::Velocity => "Velocity x (m/s)",
            Self::Acceleration => "Acceleration x (m/s^2)",
            Self::DrivePower => "Drive power (W)",
            Self::DissipatedPower => "Dissipated power (W)",
            Self::NetPower => "Net power (W)",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SeriesIssue {
    Missing,
    Duplicate,
    NonFinite,
    WrongDimension,
    WrongUnit,
}

impl SeriesIssue {
    fn description(self) -> &'static str {
        match self {
            Self::Missing => "observable is absent from the latest sample",
            Self::Duplicate => "skipped duplicate observable ID",
            Self::NonFinite => "skipped nonfinite value",
            Self::WrongDimension => "skipped incompatible SI dimension",
            Self::WrongUnit => "skipped incompatible unit",
        }
    }
}

#[derive(Default)]
struct SeriesHistory {
    points: VecDeque<[f64; 2]>,
    issue: Option<SeriesIssue>,
}

/// Bounded, coalesced previews of simulated observations.
///
/// Every supported observable has its own history, regardless of selection, so
/// switching variables displays already-received points without mixing units.
/// At most one latest sample is appended per received snapshot revision. Missing
/// revisions are not reconstructed; scientific export uses the full recording.
/// The optional linearized reference is read only from `small_angle_reference`
/// (rad, SI dimensionless). No equations or physical state are evaluated here.
/// Runtime generation changes clear every history even if reset snapshots coalesce.
pub struct PlotPanel {
    generation: Option<u64>,
    histories: [SeriesHistory; 12],
    primary: PrimaryVariable,
    oscillator_primary: PrimaryVariable,
    energy: EnergyVariable,
    oscillator_energy: EnergyVariable,
    oscillator: bool,
    show_small_angle: bool,
    last_revision: Option<u64>,
    last_time_s: Option<f64>,
    last_observation_count: usize,
    parameters: Option<Arc<ParameterSet>>,
    metadata: Option<RunMetadata>,
    model: Option<Arc<ModelMetadata>>,
    notice: Option<&'static str>,
}

impl Default for PlotPanel {
    fn default() -> Self {
        Self {
            generation: None,
            histories: Default::default(),
            primary: PrimaryVariable::Angle,
            oscillator_primary: PrimaryVariable::Position,
            energy: EnergyVariable::Total,
            oscillator_energy: EnergyVariable::Total,
            oscillator: false,
            show_small_angle: true,
            last_revision: None,
            last_time_s: None,
            last_observation_count: 0,
            parameters: None,
            metadata: None,
            model: None,
            notice: None,
        }
    }
}

impl PlotPanel {
    /// Render selected observations; each axis has one matching dimension/unit.
    pub fn ui(&mut self, ui: &mut egui::Ui, snapshot: Option<&SimulationSnapshot>) {
        let was_empty = self
            .histories
            .iter()
            .all(|history| history.points.is_empty());
        let reset_view = if let Some(snapshot) = snapshot {
            self.append_latest(snapshot)
        } else {
            false
        } || was_empty;

        ui.heading("Simulated observations · preview");
        ui.label(format!(
            "Up to {MAX_PREVIEW_POINTS} most recently received points per series. Updates may skip simulation samples."
        ));
        ui.label("Scientific CSV export uses the full recording, including samples skipped here.");

        let mut reset_primary = reset_view;
        ui.horizontal_wrapped(|ui| {
            ui.label("Primary:");
            if self.oscillator {
                for (variable, label) in [(PrimaryVariable::Position, "Position (m)"),
                    (PrimaryVariable::Velocity, "Velocity (m/s)"),
                    (PrimaryVariable::Acceleration, "Acceleration (m/s^2)")] {
                    reset_primary |= ui.selectable_value(&mut self.oscillator_primary, variable, label).changed();
                }
                return;
            }
            reset_primary |= ui
                .selectable_value(&mut self.primary, PrimaryVariable::Angle, "Angle (rad)")
                .changed();
            reset_primary |= ui
                .selectable_value(
                    &mut self.primary,
                    PrimaryVariable::AngularVelocity,
                    "Angular velocity (rad/s)",
                )
                .changed();
            if self.primary == PrimaryVariable::Angle {
                reset_primary |= ui
                    .checkbox(&mut self.show_small_angle, "Small-angle approximation")
                    .on_hover_text(
                        "Linearized analytical reference from model observations. Valid in the small-angle regime; phase may diverge over time. Differences from the nonlinear trajectory are not a solver accuracy estimate.",
                    )
                    .changed();
            }
        });

        let mut reset_energy = reset_view;
        ui.horizontal_wrapped(|ui| {
            ui.label("Energy (J):");
            let selection = if self.oscillator {
                &mut self.oscillator_energy
            } else {
                &mut self.energy
            };
            for (variable, label) in [
                (EnergyVariable::Total, "Total"),
                (EnergyVariable::Kinetic, "Kinetic"),
                (EnergyVariable::Potential, "Potential"),
            ] {
                reset_energy |= ui.selectable_value(selection, variable, label).changed();
            }
            if self.oscillator {
                ui.label("Power (W):");
                for (variable, label) in [
                    (EnergyVariable::DrivePower, "Drive"),
                    (EnergyVariable::DissipatedPower, "Dissipated"),
                    (EnergyVariable::NetPower, "Net"),
                ] {
                    reset_energy |= ui.selectable_value(selection, variable, label).changed();
                }
            }
        });

        if let Some(notice) = self.notice {
            ui.colored_label(crate::theme::WARNING, notice);
        }
        self.show_issue(ui, self.primary_series());
        self.show_issue(ui, self.energy_series());
        if self.overlay_points().is_some() {
            self.show_issue(ui, PreviewSeries::SmallAngleReference);
        }
        if self
            .histories
            .iter()
            .all(|history| history.points.is_empty())
        {
            ui.label(
                "No simulated plot data yet. Run or step the simulation to preview observations.",
            );
            return;
        }

        let height =
            ((ui.available_height() - ui.spacing().item_spacing.y) * 0.5).clamp(100.0, 200.0);
        show_series(
            ui,
            "physica-primary-preview",
            self.primary_series(),
            self.primary_points(),
            self.overlay_points(),
            height,
            reset_primary,
        );
        show_series(
            ui,
            "physica-energy-preview",
            self.energy_series(),
            self.energy_points(),
            None,
            height,
            reset_energy,
        );
    }

    fn history(&self, series: PreviewSeries) -> &SeriesHistory {
        &self.histories[series as usize]
    }

    fn primary_points(&self) -> &VecDeque<[f64; 2]> {
        &self.history(self.primary_series()).points
    }

    fn energy_points(&self) -> &VecDeque<[f64; 2]> {
        &self.history(self.energy_series()).points
    }

    fn overlay_points(&self) -> Option<&VecDeque<[f64; 2]>> {
        (!self.oscillator && self.primary == PrimaryVariable::Angle && self.show_small_angle)
            .then(|| &self.history(PreviewSeries::SmallAngleReference).points)
    }

    fn primary_series(&self) -> PreviewSeries {
        if self.oscillator {
            self.oscillator_primary.series()
        } else {
            self.primary.series()
        }
    }

    fn energy_series(&self) -> PreviewSeries {
        if self.oscillator {
            self.oscillator_energy.series()
        } else {
            self.energy.series()
        }
    }

    /// Clear presentation samples on session replacement, preserving plot choices.
    pub(crate) fn clear_session(&mut self, model_id: &str) {
        self.clear_histories();
        self.oscillator = model_id == physica_classical::OscillatorModel::ID;
        self.generation = None;
        self.last_revision = None;
        self.last_observation_count = 0;
        self.parameters = None;
        self.metadata = None;
        self.model = None;
        self.notice = None;
    }

    fn show_issue(&self, ui: &mut egui::Ui, series: PreviewSeries) {
        if let Some(issue) = self.history(series).issue {
            ui.colored_label(
                crate::theme::WARNING,
                format!(
                    "{} preview (`{}`): {}. Expected {} with matching SI dimensions.",
                    series.label(),
                    series.id(),
                    issue.description(),
                    series.unit(),
                ),
            );
        }
    }

    fn clear_histories(&mut self) {
        for history in &mut self.histories {
            history.points.clear();
            history.issue = None;
        }
        self.last_time_s = None;
    }

    fn append_latest(&mut self, snapshot: &SimulationSnapshot) -> bool {
        let reset = self.generation.is_some_and(|g| g != snapshot.generation)
            || self
                .model
                .as_ref()
                .is_some_and(|old| !Arc::ptr_eq(old, &snapshot.model_metadata))
            || self
                .last_revision
                .is_some_and(|revision| snapshot.revision < revision)
            || snapshot.observation_count < self.last_observation_count
            || self
                .parameters
                .as_ref()
                .is_some_and(|parameters| parameters.as_ref() != snapshot.parameters.as_ref())
            || self
                .metadata
                .as_ref()
                .is_some_and(|metadata| metadata != &snapshot.metadata);
        if reset {
            self.clear_histories();
        }
        self.generation = Some(snapshot.generation);
        self.oscillator = snapshot.model_metadata.id == physica_classical::OscillatorModel::ID;
        if !reset && self.last_revision == Some(snapshot.revision) {
            return false;
        }

        self.last_revision = Some(snapshot.revision);
        self.last_observation_count = snapshot.observation_count;
        self.parameters = Some(Arc::clone(&snapshot.parameters));
        self.metadata = Some(snapshot.metadata.clone());
        self.model = Some(Arc::clone(&snapshot.model_metadata));
        self.notice = None;
        for history in &mut self.histories {
            history.issue = None;
        }

        let Some(sample) = snapshot.latest_sample.as_deref() else {
            self.notice = Some("The latest snapshot has no observation sample.");
            return reset;
        };
        if snapshot.metadata.provenance != DataProvenance::Simulated
            || sample.provenance != DataProvenance::Simulated
        {
            self.notice = Some("This preview requires observations labelled as simulated.");
            return reset;
        }
        if !sample.time_s.is_finite() {
            self.notice = Some("Skipped observation: simulation time must be finite (s).");
            return reset;
        }

        let rewind = self
            .last_time_s
            .is_some_and(|time_s| sample.time_s <= time_s);
        if rewind {
            self.clear_histories();
        }

        let series = if self.oscillator {
            &PreviewSeries::OSCILLATOR[..]
        } else {
            &PreviewSeries::ALL[..]
        };
        for &series in series {
            let history = &mut self.histories[series as usize];
            match preview_value(sample, series) {
                Ok(value) => push_bounded(&mut history.points, [sample.time_s, value]),
                Err(issue) => history.issue = Some(issue),
            }
        }
        self.last_time_s = Some(sample.time_s);
        reset || rewind
    }
}

fn preview_value(sample: &ObservationSample, series: PreviewSeries) -> Result<f64, SeriesIssue> {
    let mut matches = sample.values.iter().filter(|value| value.id == series.id());
    let value = matches.next().ok_or(SeriesIssue::Missing)?;
    if matches.next().is_some() {
        return Err(SeriesIssue::Duplicate);
    }
    if !value.value_si.is_finite() {
        return Err(SeriesIssue::NonFinite);
    }
    if value.dimension != series.dimension() {
        return Err(SeriesIssue::WrongDimension);
    }
    if value.unit != series.unit() {
        return Err(SeriesIssue::WrongUnit);
    }
    Ok(value.value_si)
}

fn push_bounded(points: &mut VecDeque<[f64; 2]>, point: [f64; 2]) {
    if points.len() == MAX_PREVIEW_POINTS {
        points.pop_front();
    }
    points.push_back(point);
}

fn show_series(
    ui: &mut egui::Ui,
    id: &str,
    series: PreviewSeries,
    points: &VecDeque<[f64; 2]>,
    overlay: Option<&VecDeque<[f64; 2]>>,
    height: f32,
    reset: bool,
) {
    if points.is_empty() && overlay.is_none_or(|points| points.is_empty()) {
        ui.label(format!("No {} preview points yet.", series.label()));
        return;
    }
    let color = match series {
        PreviewSeries::KineticEnergy
        | PreviewSeries::PotentialEnergy
        | PreviewSeries::TotalEnergy => crate::theme::WARNING,
        _ => crate::theme::ACCENT,
    };
    let mut plot = Plot::new(id)
        .height(height)
        .legend(Legend::default())
        .x_axis_label("Simulation time t (s)")
        .y_axis_label(series.axis_label());
    if reset {
        plot = plot.reset();
    }
    plot.show(ui, |plot_ui| {
        for (series, points, color) in [
            (series, Some(points), color),
            (
                PreviewSeries::SmallAngleReference,
                overlay,
                crate::theme::WARNING,
            ),
        ] {
            let Some(points) = points.filter(|points| !points.is_empty()) else {
                continue;
            };
            let label = format!("{} ({}) · simulated", series.label(), series.unit());
            plot_ui.line(
                Line::new(label.clone(), points.iter().copied().collect::<Vec<_>>()).color(color),
            );
            // A marker also makes the initial one-sample preview visible.
            if let Some(latest) = points.back() {
                plot_ui.points(Points::new(label, vec![*latest]).radius(2.5).color(color));
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use physica_classical::{PendulumModel, PendulumParameters};
    use physica_core::{DataProvenance, Dimension, Observable, ObservationSample};
    use physica_runtime::{SimulationSession, SimulationSnapshot};

    use super::{
        EnergyVariable, MAX_PREVIEW_POINTS, PlotPanel, PreviewSeries, PrimaryVariable, SeriesIssue,
    };

    fn session() -> SimulationSession {
        let model = PendulumModel::new(PendulumParameters::default()).expect("valid model");
        SimulationSession::new(Box::new(model), 0.01, None).expect("valid session")
    }

    fn sample_mut(snapshot: &mut SimulationSnapshot) -> &mut ObservationSample {
        Arc::make_mut(snapshot.latest_sample.as_mut().expect("observation sample"))
    }

    // Use a distinctive fixture value so the test checks observation transport,
    // not a reference recomputed from angle, parameters, state, or time in UI.
    // This also works before the independently-owned sixth observable lands.
    fn with_reference(session: &SimulationSession, value: f64) -> SimulationSnapshot {
        let mut snapshot = session.snapshot();
        let sample = sample_mut(&mut snapshot);
        sample
            .values
            .retain(|value| value.id != "small_angle_reference");
        sample.values.push(Observable {
            id: "small_angle_reference".into(),
            label: "Small-angle approximation".into(),
            value_si: value,
            dimension: Dimension::DIMENSIONLESS,
            unit: "rad".into(),
        });
        snapshot
    }

    fn observed_point(snapshot: &SimulationSnapshot, series: PreviewSeries) -> [f64; 2] {
        observed_id_point(snapshot, series.id())
    }

    fn observed_id_point(snapshot: &SimulationSnapshot, id: &str) -> [f64; 2] {
        let sample = snapshot.latest_sample.as_ref().expect("sample");
        let value = sample
            .values
            .iter()
            .find(|value| value.id == id)
            .expect("observable");
        [sample.time_s, value.value_si]
    }

    #[test]
    fn snapshot_history_coalesces_revisions_without_inventing_scientific_samples() {
        let mut session = session();
        let first = with_reference(&session, 17.25);
        let mut panel = PlotPanel::default();
        panel.append_latest(&first);
        panel.append_latest(&first);
        for _ in 0..10 {
            session.step_once().expect("step");
        }
        let mut latest = with_reference(&session, -32.5);
        sample_mut(&mut latest).values.reverse();
        panel.append_latest(&latest);
        panel.append_latest(&latest);

        assert_eq!(session.observations().len(), 11);
        for series in PreviewSeries::ALL {
            assert_eq!(
                panel.history(series).points,
                [
                    observed_point(&first, series),
                    observed_point(&latest, series)
                ],
                "{series:?} must retain exactly the two received samples by ID"
            );
            assert_eq!(panel.history(series).issue, None);
        }
        assert!(panel.notice.is_none());
    }

    #[test]
    fn selections_immediately_use_retained_histories_with_matching_axes() {
        let mut session = session();
        let mut panel = PlotPanel::default();
        let mut snapshots = Vec::new();
        for reference in [17.25, -32.5, 8.75] {
            let snapshot = with_reference(&session, reference);
            panel.append_latest(&snapshot);
            snapshots.push(snapshot);
            session.step_once().expect("step");
        }
        let revision = panel.last_revision;
        assert_eq!(panel.primary, PrimaryVariable::Angle);
        assert_eq!(panel.energy, EnergyVariable::Total);
        assert!(panel.show_small_angle);

        for (primary, id, axis) in [
            (
                PrimaryVariable::AngularVelocity,
                "angular_velocity",
                "Angular velocity ω (rad/s)",
            ),
            (PrimaryVariable::Angle, "angle", "Angle θ (rad)"),
        ] {
            panel.primary = primary;
            let expected: Vec<_> = snapshots
                .iter()
                .map(|snapshot| observed_id_point(snapshot, id))
                .collect();
            assert_eq!(
                panel.primary_points().iter().copied().collect::<Vec<_>>(),
                expected
            );
            assert_eq!(primary.series().id(), id);
            assert_eq!(primary.series().axis_label(), axis);
            assert_eq!(
                panel.overlay_points().is_some(),
                primary == PrimaryVariable::Angle
            );
        }
        for (energy, id, axis) in [
            (
                EnergyVariable::Kinetic,
                "kinetic_energy",
                "Kinetic energy (J)",
            ),
            (
                EnergyVariable::Potential,
                "potential_energy",
                "Potential energy (J)",
            ),
            (EnergyVariable::Total, "total_energy", "Total energy (J)"),
        ] {
            panel.energy = energy;
            let expected: Vec<_> = snapshots
                .iter()
                .map(|snapshot| observed_id_point(snapshot, id))
                .collect();
            assert_eq!(
                panel.energy_points().iter().copied().collect::<Vec<_>>(),
                expected
            );
            assert_eq!(energy.series().id(), id);
            assert_eq!(energy.series().unit(), "J");
            assert_eq!(energy.series().axis_label(), axis);
        }
        let reference_points = panel
            .overlay_points()
            .expect("default-on angle overlay")
            .clone();
        assert_eq!(reference_points[0], [0.0, 17.25]);
        panel.show_small_angle = false;
        assert!(panel.overlay_points().is_none());
        panel.show_small_angle = true;
        assert_eq!(panel.overlay_points(), Some(&reference_points));
        assert_eq!(
            panel.last_revision, revision,
            "selection needs no new snapshot"
        );
    }

    #[test]
    fn every_series_evicts_oldest_received_points_at_capacity() {
        let mut session = session();
        let mut panel = PlotPanel::default();
        let mut first_retained = None;
        let mut last = None;
        for index in 0..(MAX_PREVIEW_POINTS + 7) {
            let snapshot = with_reference(&session, index as f64);
            panel.append_latest(&snapshot);
            if index == 7 {
                first_retained = Some(snapshot.clone());
            }
            last = Some(snapshot);
            session.step_once().expect("step");
        }
        let first_retained = first_retained.expect("first retained snapshot");
        let last = last.expect("last received snapshot");
        for series in PreviewSeries::ALL {
            let history = panel.history(series);
            assert_eq!(history.points.len(), MAX_PREVIEW_POINTS, "{series:?}");
            assert_eq!(
                history.points.front(),
                Some(&observed_point(&first_retained, series))
            );
            assert_eq!(history.points.back(), Some(&observed_point(&last, series)));
        }
    }

    #[test]
    fn generation_reset_clears_all_histories_when_initial_reset_snapshot_was_coalesced() {
        let mut session = session();
        let mut panel = PlotPanel::default();
        panel.append_latest(&with_reference(&session, 1.25));
        for _ in 0..2 {
            session.step_once().expect("step");
        }
        let before = with_reference(&session, 2.5);
        panel.append_latest(&before);
        panel.primary = PrimaryVariable::AngularVelocity;
        panel.energy = EnergyVariable::Potential;
        panel.show_small_angle = false;

        session.reset().expect("reset");
        for _ in 0..5 {
            session.step_once().expect("step after reset");
        }
        let after = with_reference(&session, -5.75);
        assert!(after.time_s > before.time_s);
        assert!(after.observation_count > before.observation_count);
        assert!(after.revision > before.revision);
        assert_ne!(after.generation, before.generation);
        assert!(panel.append_latest(&after));
        assert!(!panel.append_latest(&after));
        for series in PreviewSeries::ALL {
            assert_eq!(
                panel.history(series).points,
                [observed_point(&after, series)]
            );
        }
        assert_eq!(panel.primary, PrimaryVariable::AngularVelocity);
        assert_eq!(panel.energy, EnergyVariable::Potential);
        assert!(!panel.show_small_angle, "reset preserves display choices");
    }

    #[test]
    fn fallback_reset_signals_clear_every_history() {
        let mut session = session();
        let first = with_reference(&session, 1.25);
        for _ in 0..2 {
            session.step_once().expect("step");
        }
        let latest = with_reference(&session, 2.5);
        for signal in ["revision", "count", "parameters", "metadata", "time"] {
            let mut panel = PlotPanel::default();
            panel.append_latest(&first);
            panel.append_latest(&latest);
            let mut changed = latest.clone();
            changed.revision += 1;
            changed.observation_count += 1;
            changed.time_s += 0.01;
            sample_mut(&mut changed).time_s += 0.01;
            match signal {
                "revision" => changed.revision = latest.revision - 1,
                "count" => changed.observation_count = 1,
                "parameters" => Arc::make_mut(&mut changed.parameters)
                    .set_from_metadata(&changed.model_metadata, "initial_angle", 0.75)
                    .expect("valid changed parameter"),
                "metadata" => changed.metadata.solver_version = "different".into(),
                "time" => sample_mut(&mut changed).time_s = first.time_s,
                _ => unreachable!(),
            }
            assert!(panel.append_latest(&changed), "{signal} resets the view");
            for series in PreviewSeries::ALL {
                assert_eq!(
                    panel.history(series).points,
                    [observed_point(&changed, series)],
                    "{signal} must clear {series:?}"
                );
            }
        }
    }

    #[test]
    fn malformed_series_are_skipped_independently_with_specific_cached_notices() {
        let mut session = session();
        let first = with_reference(&session, 1.25);
        session.step_once().expect("step");
        let latest = with_reference(&session, 2.5);
        session.step_once().expect("recovery step");
        let recovered = with_reference(&session, -3.75);
        for series in PreviewSeries::ALL {
            for issue in [
                SeriesIssue::Missing,
                SeriesIssue::Duplicate,
                SeriesIssue::NonFinite,
                SeriesIssue::WrongDimension,
                SeriesIssue::WrongUnit,
            ] {
                let mut invalid = latest.clone();
                let values = &mut sample_mut(&mut invalid).values;
                let index = values
                    .iter()
                    .position(|value| value.id == series.id())
                    .expect("value");
                match issue {
                    SeriesIssue::Missing => {
                        values.remove(index);
                    }
                    SeriesIssue::Duplicate => values.push(values[index].clone()),
                    SeriesIssue::NonFinite => values[index].value_si = f64::NAN,
                    SeriesIssue::WrongDimension => values[index].dimension = Dimension::LENGTH,
                    SeriesIssue::WrongUnit => values[index].unit = "incompatible".into(),
                }
                let mut panel = PlotPanel::default();
                panel.append_latest(&first);
                panel.append_latest(&invalid);
                assert_eq!(panel.history(series).issue, Some(issue), "{series:?}");
                assert_eq!(
                    panel.history(series).points,
                    [observed_point(&first, series)]
                );
                for other in PreviewSeries::ALL
                    .into_iter()
                    .filter(|other| *other != series)
                {
                    assert_eq!(
                        panel.history(other).points.len(),
                        2,
                        "{other:?} remains usable"
                    );
                    assert_eq!(panel.history(other).issue, None);
                }
                // Selecting a previously hidden invalid value uses its cached
                // issue/history immediately, without receiving another snapshot.
                match series {
                    PreviewSeries::Angle => panel.primary = PrimaryVariable::Angle,
                    PreviewSeries::AngularVelocity => {
                        panel.primary = PrimaryVariable::AngularVelocity
                    }
                    PreviewSeries::KineticEnergy => panel.energy = EnergyVariable::Kinetic,
                    PreviewSeries::PotentialEnergy => panel.energy = EnergyVariable::Potential,
                    PreviewSeries::TotalEnergy => panel.energy = EnergyVariable::Total,
                    PreviewSeries::SmallAngleReference => panel.show_small_angle = true,
                    _ => unreachable!("pendulum series"),
                }
                assert_eq!(panel.history(series).issue, Some(issue));
                panel.append_latest(&latest);
                assert_eq!(
                    panel.history(series).issue,
                    Some(issue),
                    "same revision is immutable"
                );
                panel.append_latest(&recovered);
                assert_eq!(
                    panel.history(series).issue,
                    None,
                    "new valid sample clears the notice"
                );
                assert_eq!(
                    panel.history(series).points,
                    [
                        observed_point(&first, series),
                        observed_point(&recovered, series)
                    ],
                    "recovery preserves the previous valid history"
                );
            }
        }
    }

    #[test]
    fn missing_optional_reference_keeps_original_five_observables_available() {
        let mut snapshot = with_reference(&session(), 1.25);
        sample_mut(&mut snapshot)
            .values
            .retain(|value| value.id != "small_angle_reference");
        let mut panel = PlotPanel::default();
        panel.append_latest(&snapshot);
        for series in PreviewSeries::ALL
            .into_iter()
            .filter(|series| *series != PreviewSeries::SmallAngleReference)
        {
            assert_eq!(
                panel.history(series).points,
                [observed_point(&snapshot, series)]
            );
            assert_eq!(panel.history(series).issue, None);
        }
        let reference = panel.history(PreviewSeries::SmallAngleReference);
        assert!(reference.points.is_empty());
        assert_eq!(reference.issue, Some(SeriesIssue::Missing));
        assert!(panel.overlay_points().is_some());
        panel.primary = PrimaryVariable::AngularVelocity;
        assert!(panel.overlay_points().is_none());
    }

    #[test]
    fn absent_sample_nonfinite_time_and_unsimulated_data_do_not_append_points() {
        let mut session = session();
        let first = with_reference(&session, 1.25);
        session.step_once().expect("step");
        let latest = with_reference(&session, 2.5);
        for invalidity in [
            "absent",
            "nan-time",
            "infinite-time",
            "metadata-provenance",
            "sample-provenance",
        ] {
            let mut invalid = latest.clone();
            match invalidity {
                "absent" => invalid.latest_sample = None,
                "nan-time" => sample_mut(&mut invalid).time_s = f64::NAN,
                "infinite-time" => sample_mut(&mut invalid).time_s = f64::INFINITY,
                "metadata-provenance" => invalid.metadata.provenance = DataProvenance::Imported,
                "sample-provenance" => {
                    sample_mut(&mut invalid).provenance = DataProvenance::Experimental
                }
                _ => unreachable!(),
            }
            let mut panel = PlotPanel::default();
            panel.append_latest(&first);
            panel.append_latest(&invalid);
            assert!(
                panel.notice.is_some(),
                "{invalidity} must explain why data is unavailable"
            );
            for series in PreviewSeries::ALL {
                if invalidity == "metadata-provenance" {
                    assert!(
                        panel.history(series).points.is_empty(),
                        "metadata change clears old run"
                    );
                } else {
                    assert_eq!(
                        panel.history(series).points,
                        [observed_point(&first, series)]
                    );
                }
            }
        }
    }

    #[test]
    fn infinite_values_never_enter_any_series_history() {
        for value in [f64::INFINITY, f64::NEG_INFINITY] {
            let mut snapshot = with_reference(&session(), value);
            for observable in &mut sample_mut(&mut snapshot).values {
                observable.value_si = value;
            }
            let mut panel = PlotPanel::default();
            panel.append_latest(&snapshot);
            for series in PreviewSeries::ALL {
                assert!(panel.history(series).points.is_empty());
                assert_eq!(panel.history(series).issue, Some(SeriesIssue::NonFinite));
            }
        }
    }

    fn oscillator_session() -> SimulationSession {
        let model =
            physica_classical::OscillatorModel::new(physica_classical::OscillatorParameters {
                damping_coefficient_n_s_m: 0.8,
                drive_amplitude_n: 0.8,
                drive_angular_frequency_rad_s: 4.0,
                ..Default::default()
            })
            .expect("oscillator");
        SimulationSession::new(Box::new(model), 0.005, None).expect("session")
    }

    #[test]
    fn oscillator_selections_use_observed_values_and_separate_joule_and_watt_axes() {
        let mut session = oscillator_session();
        let mut panel = PlotPanel::default();
        let mut snapshots = Vec::new();
        for _ in 0..3 {
            let snapshot = session.snapshot();
            panel.append_latest(&snapshot);
            snapshots.push(snapshot);
            session.step_once().expect("step");
        }
        assert!(panel.oscillator);
        assert!(panel.overlay_points().is_none());
        for (selection, series) in [
            (PrimaryVariable::Position, PreviewSeries::Position),
            (PrimaryVariable::Velocity, PreviewSeries::Velocity),
            (PrimaryVariable::Acceleration, PreviewSeries::Acceleration),
        ] {
            panel.oscillator_primary = selection;
            assert_eq!(panel.primary_series(), series);
            assert_eq!(
                panel.primary_points().iter().copied().collect::<Vec<_>>(),
                snapshots
                    .iter()
                    .map(|snapshot| observed_point(snapshot, series))
                    .collect::<Vec<_>>()
            );
        }
        for (selection, series, unit) in [
            (EnergyVariable::Total, PreviewSeries::TotalEnergy, "J"),
            (EnergyVariable::Kinetic, PreviewSeries::KineticEnergy, "J"),
            (
                EnergyVariable::Potential,
                PreviewSeries::PotentialEnergy,
                "J",
            ),
            (EnergyVariable::DrivePower, PreviewSeries::DrivePower, "W"),
            (
                EnergyVariable::DissipatedPower,
                PreviewSeries::DissipatedPower,
                "W",
            ),
            (EnergyVariable::NetPower, PreviewSeries::NetPower, "W"),
        ] {
            panel.oscillator_energy = selection;
            assert_eq!(panel.energy_series(), series);
            assert_eq!(series.unit(), unit);
            assert!(series.axis_label().ends_with(&format!("({unit})")));
            assert_eq!(
                panel.energy_points().iter().copied().collect::<Vec<_>>(),
                snapshots
                    .iter()
                    .map(|snapshot| observed_point(snapshot, series))
                    .collect::<Vec<_>>()
            );
        }
        let revision = panel.last_revision;
        let ctx = eframe::egui::Context::default();
        for width in [500.0, 1400.0] {
            ctx.run_ui(
                eframe::egui::RawInput {
                    screen_rect: Some(eframe::egui::Rect::from_min_size(
                        eframe::egui::Pos2::ZERO,
                        eframe::egui::vec2(width, 600.0),
                    )),
                    ..Default::default()
                },
                |ui| panel.ui(ui, snapshots.last()),
            )
            .drop_without_applying_deltas();
        }
        assert_eq!(panel.last_revision, revision);
    }

    #[test]
    fn model_and_session_replacements_clear_equal_generation_previews_and_preserve_pendulum_choices()
     {
        let pendulum = with_reference(&session(), 17.25);
        let oscillator = oscillator_session().snapshot();
        assert_eq!(pendulum.generation, oscillator.generation);
        assert_eq!(pendulum.revision, oscillator.revision);
        let mut panel = PlotPanel::default();
        panel.append_latest(&pendulum);
        panel.primary = PrimaryVariable::AngularVelocity;
        panel.energy = EnergyVariable::Potential;
        panel.show_small_angle = false;
        assert!(panel.append_latest(&oscillator));
        for series in PreviewSeries::OSCILLATOR {
            assert_eq!(
                panel.history(series).points,
                [observed_point(&oscillator, series)]
            );
            assert_eq!(panel.history(series).issue, None);
        }
        assert!(panel.history(PreviewSeries::Angle).points.is_empty());
        // Identical authored inputs and generation/revision still denote a new
        // session when the immutable model metadata Arc changes.
        let replacement = oscillator_session().snapshot();
        assert!(panel.append_latest(&replacement));
        assert_eq!(panel.primary_points().len(), 1);
        panel.clear_session(physica_classical::PendulumModel::ID);
        assert!(
            panel
                .histories
                .iter()
                .all(|history| history.points.is_empty())
        );
        panel.append_latest(&pendulum);
        assert_eq!(panel.primary, PrimaryVariable::AngularVelocity);
        assert_eq!(panel.energy, EnergyVariable::Potential);
        assert!(!panel.show_small_angle);
        assert_eq!(
            panel.primary_points(),
            &panel.history(PreviewSeries::AngularVelocity).points
        );
    }

    #[test]
    fn oscillator_histories_remain_bounded_and_reject_malformed_observables() {
        let mut session = oscillator_session();
        let mut panel = PlotPanel::default();
        for _ in 0..MAX_PREVIEW_POINTS + 3 {
            panel.append_latest(&session.snapshot());
            session.step_once().expect("step");
        }
        for series in PreviewSeries::OSCILLATOR {
            assert_eq!(panel.history(series).points.len(), MAX_PREVIEW_POINTS);
            assert!(
                panel
                    .history(series)
                    .points
                    .iter()
                    .flatten()
                    .all(|value| value.is_finite())
            );
        }
        for series in PreviewSeries::OSCILLATOR {
            for issue in [
                SeriesIssue::Missing,
                SeriesIssue::Duplicate,
                SeriesIssue::NonFinite,
                SeriesIssue::WrongDimension,
                SeriesIssue::WrongUnit,
            ] {
                let mut invalid = session.snapshot();
                let values = &mut sample_mut(&mut invalid).values;
                let index = values
                    .iter()
                    .position(|value| value.id == series.id())
                    .expect("observable");
                match issue {
                    SeriesIssue::Missing => {
                        values.remove(index);
                    }
                    SeriesIssue::Duplicate => values.push(values[index].clone()),
                    SeriesIssue::NonFinite => values[index].value_si = f64::INFINITY,
                    SeriesIssue::WrongDimension => values[index].dimension = Dimension::TIME,
                    SeriesIssue::WrongUnit => values[index].unit = "wrong".into(),
                }
                let mut panel = PlotPanel::default();
                panel.append_latest(&invalid);
                assert_eq!(panel.history(series).issue, Some(issue));
                assert!(panel.history(series).points.is_empty());
                for other in PreviewSeries::OSCILLATOR
                    .into_iter()
                    .filter(|other| *other != series)
                {
                    assert_eq!(
                        panel.history(other).points,
                        [observed_point(&invalid, other)]
                    );
                }
            }
        }
    }

    fn plot_frame(
        ctx: &eframe::egui::Context,
        panel: &mut PlotPanel,
        snapshot: &SimulationSnapshot,
        events: Vec<eframe::egui::Event>,
    ) -> Vec<(String, eframe::egui::Pos2)> {
        let output = ctx.run_ui(
            eframe::egui::RawInput {
                screen_rect: Some(eframe::egui::Rect::from_min_size(
                    eframe::egui::Pos2::ZERO,
                    eframe::egui::vec2(1200.0, 700.0),
                )),
                events,
                ..Default::default()
            },
            |ui| panel.ui(ui, Some(snapshot)),
        );
        let text = output
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                eframe::egui::Shape::Text(text) => Some((
                    text.galley.text().into(),
                    text.pos + text.galley.size() * 0.5,
                )),
                _ => None,
            })
            .collect();
        output.drop_without_applying_deltas();
        text
    }

    #[test]
    fn actual_egui_plot_selectors_switch_position_velocity_acceleration_and_energy_power() {
        use eframe::egui::{Event, Modifiers, PointerButton};
        let ctx = eframe::egui::Context::default();
        let snapshot = oscillator_session().snapshot();
        let mut panel = PlotPanel::default();
        for (label, series) in [
            ("Velocity (m/s)", PreviewSeries::Velocity),
            ("Acceleration (m/s^2)", PreviewSeries::Acceleration),
            ("Position (m)", PreviewSeries::Position),
            ("Drive", PreviewSeries::DrivePower),
            ("Dissipated", PreviewSeries::DissipatedPower),
            ("Net", PreviewSeries::NetPower),
            ("Kinetic", PreviewSeries::KineticEnergy),
        ] {
            let frame = plot_frame(&ctx, &mut panel, &snapshot, vec![]);
            let position = frame
                .iter()
                .find(|(text, _)| text == label)
                .expect("selector label")
                .1;
            for pressed in [true, false] {
                plot_frame(
                    &ctx,
                    &mut panel,
                    &snapshot,
                    vec![
                        Event::PointerMoved(position),
                        Event::PointerButton {
                            pos: position,
                            button: PointerButton::Primary,
                            pressed,
                            modifiers: Modifiers::NONE,
                        },
                    ],
                );
            }
            assert!(panel.primary_series() == series || panel.energy_series() == series);
            assert_eq!(
                panel.history(series).points,
                [observed_point(&snapshot, series)]
            );
        }
    }
}
