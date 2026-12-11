use std::collections::VecDeque;
use std::sync::Arc;

use eframe::egui;
use egui_plot::{Legend, Line, Plot, Points};
use physica_core::{DataProvenance, Dimension, ObservationSample, ParameterSet, RunMetadata};
use physica_runtime::SimulationSnapshot;

const MAX_PREVIEW_POINTS: usize = 2_000;

/// Bounded theta(t) and total-energy(t) previews of simulated observations.
///
/// One latest sample is appended per received snapshot revision, using its
/// simulation timestamp and f64 SI values directly. Coalesced revisions are not
/// reconstructed; the oldest points are evicted at the preview limit. These
/// traces are neither a scientific observation archive nor an export source.
/// No equations or physical state are evaluated here. The pendulum's observable
/// IDs and units are `angle` (rad, SI dimensionless) and `total_energy` (J).
///
/// Runtime generation changes clear traces even when restart snapshots coalesce.
#[derive(Default)]
pub struct PlotPanel {
    generation: Option<u64>,
    theta_points: VecDeque<[f64; 2]>,
    energy_points: VecDeque<[f64; 2]>,
    last_revision: Option<u64>,
    last_time_s: Option<f64>,
    last_observation_count: usize,
    parameters: Option<Arc<ParameterSet>>,
    metadata: Option<RunMetadata>,
    notice: Option<&'static str>,
}

impl PlotPanel {
    /// Render simulated previews, accepting only finite observations in rad/J.
    pub fn ui(&mut self, ui: &mut egui::Ui, snapshot: Option<&SimulationSnapshot>) {
        let was_empty = self.theta_points.is_empty();
        let reset_view = if let Some(snapshot) = snapshot {
            self.append_latest(snapshot)
        } else {
            false
        } || was_empty;

        ui.heading("Simulated observations · preview");
        ui.label(format!(
            "Up to {MAX_PREVIEW_POINTS} recent displayed points per series. Updates may skip simulation samples."
        ));
        if let Some(notice) = self.notice {
            ui.label(notice);
        }
        if self.theta_points.is_empty() {
            ui.label(
                "No simulated plot data yet. Run or step the simulation to preview observations.",
            );
            return;
        }

        let height =
            ((ui.available_height() - ui.spacing().item_spacing.y) * 0.5).clamp(100.0, 200.0);
        show_series(
            ui,
            "physica-theta-preview",
            "Angle θ (rad)",
            &self.theta_points,
            height,
            reset_view,
        );
        show_series(
            ui,
            "physica-energy-preview",
            "Total energy (J)",
            &self.energy_points,
            height,
            reset_view,
        );
    }

    fn append_latest(&mut self, snapshot: &SimulationSnapshot) -> bool {
        let reset = self.generation.is_some_and(|g| g != snapshot.generation)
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
            *self = Self::default();
        }
        self.generation = Some(snapshot.generation);
        if !reset && self.last_revision == Some(snapshot.revision) {
            return reset;
        }

        self.last_revision = Some(snapshot.revision);
        self.last_observation_count = snapshot.observation_count;
        self.parameters = Some(Arc::clone(&snapshot.parameters));
        self.metadata = Some(snapshot.metadata.clone());
        self.notice = None;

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
            self.theta_points.clear();
            self.energy_points.clear();
            self.last_time_s = None;
        }

        let theta = preview_value(sample, "angle", Dimension::DIMENSIONLESS, "rad");
        let energy = preview_value(sample, "total_energy", Dimension::energy(), "J");
        let (Some(theta), Some(energy)) = (theta, energy) else {
            self.notice = Some(
                "Skipped observation: expected finite angle (rad) and total energy (J) with matching SI dimensions.",
            );
            return reset || rewind;
        };

        push_bounded(&mut self.theta_points, [sample.time_s, theta]);
        push_bounded(&mut self.energy_points, [sample.time_s, energy]);
        self.last_time_s = Some(sample.time_s);
        reset || rewind
    }
}

fn preview_value(
    sample: &ObservationSample,
    id: &str,
    dimension: Dimension,
    unit: &str,
) -> Option<f64> {
    let value = sample.values.iter().find(|value| value.id == id)?;
    (value.value_si.is_finite() && value.dimension == dimension && value.unit == unit)
        .then_some(value.value_si)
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
    axis: &str,
    points: &VecDeque<[f64; 2]>,
    height: f32,
    reset: bool,
) {
    let color = if axis.contains("(J)") {
        crate::theme::WARNING
    } else {
        crate::theme::ACCENT
    };
    let series = format!("{axis} · simulated");
    let mut plot = Plot::new(id)
        .height(height)
        .legend(Legend::default())
        .x_axis_label("Simulation time t (s)")
        .y_axis_label(axis);
    if reset {
        plot = plot.reset();
    }
    plot.show(ui, |plot_ui| {
        plot_ui.line(
            Line::new(series.clone(), points.iter().copied().collect::<Vec<_>>()).color(color),
        );
        // A marker also makes the initial one-sample preview visible.
        if let Some(latest) = points.back() {
            plot_ui.points(Points::new(series, vec![*latest]).radius(2.5).color(color));
        }
    });
}

#[cfg(test)]
mod tests {
    use physica_core::{DataProvenance, Dimension, Observable, ObservationSample};

    use super::{MAX_PREVIEW_POINTS, preview_value, push_bounded};
    use std::collections::VecDeque;

    #[test]
    fn preview_rejects_non_finite_and_dimensionally_invalid_values() {
        let sample = ObservationSample {
            time_s: 0.0,
            values: vec![Observable {
                id: "angle".into(),
                label: "Angle".into(),
                value_si: 1.0,
                dimension: Dimension::LENGTH,
                unit: "rad".into(),
            }],
            provenance: DataProvenance::Simulated,
        };
        assert_eq!(
            preview_value(&sample, "angle", Dimension::DIMENSIONLESS, "rad"),
            None
        );

        let mut non_finite = sample;
        non_finite.values[0].dimension = Dimension::DIMENSIONLESS;
        non_finite.values[0].value_si = f64::NAN;
        assert_eq!(
            preview_value(&non_finite, "angle", Dimension::DIMENSIONLESS, "rad"),
            None
        );
    }

    #[test]
    fn preview_buffer_evicts_oldest_point_at_capacity() {
        let mut points = VecDeque::new();
        for index in 0..=MAX_PREVIEW_POINTS {
            push_bounded(&mut points, [index as f64, index as f64]);
        }
        assert_eq!(points.len(), MAX_PREVIEW_POINTS);
        assert_eq!(points.front(), Some(&[1.0, 1.0]));
        assert_eq!(points.back(), Some(&[MAX_PREVIEW_POINTS as f64; 2]));
    }
}
