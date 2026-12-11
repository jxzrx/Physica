//! A 2D, read-only preview of the classical simple pendulum.
//!
//! The model convention is a right-handed world frame (+x right, +y up), with
//! `theta` in radians positive counterclockwise from vertically downward. The
//! bob position is therefore `(L sin(theta), -L cos(theta))` metres. This is
//! the convention of `physica_classical::PendulumModel` and
//! `docs/PHYSICS_CONVENTIONS.md`; it assumes the ideal pendulum represented by
//! that model, and does not infer position from velocity or other data.
//!
//! World coordinates are converted to egui points at the rendering boundary:
//! `screen_x = center_x + pan_x + scale * world_x` and
//! `screen_y = center_y + pan_y - scale * world_y`. Screen y is downward.
//! The trajectory is a bounded visual preview of snapshots actually received
//! by the UI; coalescing means it is not a complete scientific trajectory.
//! Straight joins between preview points are visual guides, not interpolation
//! supplied by the numerical solver. Bob and pivot glyph sizes are in points,
//! not physical radii. Scale is limited to 8–2000 points/metre; extreme lengths
//! can require panning or exceed the renderer's finite coordinate range.
//! Runtime generations clear trails across resets, including coalesced resets.

use std::{collections::VecDeque, sync::Arc};

use eframe::egui;
use eframe::egui::{
    Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2,
};
use physica_core::{DataProvenance, Dimension, ModelMetadata, ParameterSet};
use physica_runtime::{RunState, SimulationSnapshot};

const PENDULUM_MODEL_ID: &str = "classical.simple-pendulum";
const TRAIL_CAPACITY: usize = 512;
const INITIAL_POINTS_PER_METER: f32 = 140.0;
const MIN_POINTS_PER_METER: f32 = 8.0;
const MAX_POINTS_PER_METER: f32 = 2_000.0;
const MAX_PAN_POINTS: f32 = 1_000_000.0;
const MAX_SCREEN_COORDINATE: f64 = 10_000_000.0;
const MAX_GRID_LINES_PER_AXIS: f64 = 80.0;

// Inherit the app's centralized theme rather than setting panel-specific visuals.
#[derive(Clone, Copy)]
struct Palette {
    canvas: Color32,
    grid: Color32,
    text: Color32,
    muted: Color32,
    accent: Color32,
    error: Color32,
}

/// Draws the current simple-pendulum snapshot without changing simulation state.
#[derive(Debug)]
pub struct SceneView {
    generation: Option<u64>,
    points_per_meter: f32,
    pan: Vec2,
    trail: VecDeque<[f64; 2]>,
    last_revision: Option<u64>,
    last_time_s: Option<f64>,
    last_parameters: Option<Arc<ParameterSet>>,
    last_model: Option<Arc<ModelMetadata>>,
    fitted_initial_scene: bool,
}

impl Default for SceneView {
    fn default() -> Self {
        Self {
            generation: None,
            points_per_meter: INITIAL_POINTS_PER_METER,
            pan: Vec2::ZERO,
            trail: VecDeque::with_capacity(TRAIL_CAPACITY),
            last_revision: None,
            last_time_s: None,
            last_parameters: None,
            last_model: None,
            fitted_initial_scene: false,
        }
    }
}

impl SceneView {
    /// Paint the scene for the latest immutable snapshot, or an empty state.
    pub fn ui(&mut self, ui: &mut Ui, snapshot: Option<&SimulationSnapshot>) {
        let scene = snapshot.and_then(ValidatedSnapshot::from_snapshot);
        let mut fit_requested = false;
        ui.horizontal_wrapped(|ui| {
            fit_requested = ui
                .add_enabled(scene.is_some(), egui::Button::new("Fit view"))
                .on_hover_text("Center the fixed pivot and fit the pendulum's full swing")
                .clicked();
            ui.weak("+x → · +y ↑ · θ CCW from down");
            ui.weak("Drag to pan · scroll to zoom");
        });
        let available = ui.available_size();
        let width = finite_or(available.x, 480.0);
        let height = finite_or(available.y, 360.0);
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::drag());

        if let Some(scene) = scene
            && (fit_requested || !self.fitted_initial_scene)
        {
            let scale = (0.38 * f64::from(rect.width().min(rect.height())) / scene.length_m).clamp(
                f64::from(MIN_POINTS_PER_METER),
                f64::from(MAX_POINTS_PER_METER),
            );
            self.points_per_meter = scale as f32;
            self.pan = Vec2::ZERO;
            self.fitted_initial_scene = true;
        }
        self.handle_interaction(ui, rect, &response);

        match scene {
            Some(scene) => self.update_trail(scene),
            None => self.clear_trail(),
        }

        let visuals = ui.visuals();
        let palette = Palette {
            canvas: visuals.extreme_bg_color,
            grid: visuals.widgets.noninteractive.bg_stroke.color,
            text: visuals.text_color(),
            muted: visuals.weak_text_color(),
            accent: visuals.selection.stroke.color,
            error: visuals.error_fg_color,
        };
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, palette.canvas);
        self.paint_grid(&painter, rect, palette);

        if let Some(scene) = scene {
            self.paint_trail(&painter, rect, palette);
            self.paint_pendulum(&painter, rect, scene, palette);
            self.paint_status(&painter, rect, scene, palette);
        } else {
            let unavailable_message = snapshot
                .and_then(|value| value.status.as_deref())
                .map_or_else(
                    || {
                        if snapshot.is_some() {
                            "Pendulum snapshot unavailable or invalid".to_owned()
                        } else {
                            "Waiting for pendulum snapshot".to_owned()
                        }
                    },
                    |status| format!("Simulation unavailable: {status}"),
                );
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                unavailable_message,
                FontId::monospace(13.0),
                palette.text,
            );
        }

        painter.rect_stroke(
            rect,
            0.0,
            Stroke::new(1.0, palette.grid),
            StrokeKind::Inside,
        );
    }

    fn handle_interaction(&mut self, ui: &Ui, rect: Rect, response: &egui::Response) {
        if response.dragged() {
            // egui 0.38 returns the per-frame displacement in layer point units.
            let delta = response.drag_delta();
            if delta.x.is_finite() && delta.y.is_finite() {
                self.pan += delta;
                self.pan.x = self.pan.x.clamp(-MAX_PAN_POINTS, MAX_PAN_POINTS);
                self.pan.y = self.pan.y.clamp(-MAX_PAN_POINTS, MAX_PAN_POINTS);
            }
        }

        if response.hovered() {
            let (scroll_y, pointer) =
                ui.input(|input| (input.smooth_scroll_delta.y, input.pointer.hover_pos()));
            if scroll_y.is_finite()
                && scroll_y.abs() > f32::EPSILON
                && let Some(pointer) = pointer
            {
                self.zoom_at(rect, pointer, scroll_y);
            }
        }
    }

    fn zoom_at(&mut self, rect: Rect, pointer: Pos2, scroll_y: f32) {
        if !pointer.x.is_finite() || !pointer.y.is_finite() || !scroll_y.is_finite() {
            return;
        }
        let old_scale = self.points_per_meter;
        let zoom_factor = 1.1_f32.powf((scroll_y / 80.0).clamp(-20.0, 20.0));
        let new_scale = (old_scale * zoom_factor).clamp(MIN_POINTS_PER_METER, MAX_POINTS_PER_METER);
        if !new_scale.is_finite() || new_scale == old_scale {
            return;
        }

        let center = rect.center();
        let world_x = (pointer.x - center.x - self.pan.x) / old_scale;
        let world_y = -(pointer.y - center.y - self.pan.y) / old_scale;
        self.pan = vec2(
            pointer.x - center.x - world_x * new_scale,
            pointer.y - center.y + world_y * new_scale,
        );
        self.pan.x = self.pan.x.clamp(-MAX_PAN_POINTS, MAX_PAN_POINTS);
        self.pan.y = self.pan.y.clamp(-MAX_PAN_POINTS, MAX_PAN_POINTS);
        self.points_per_meter = new_scale;
    }

    fn update_trail(&mut self, scene: ValidatedSnapshot<'_>) {
        // Runtime keeps metadata/parameters in stable Arcs for a session;
        // a new session or parameter update must not connect two preview trails.
        let model_changed = self
            .last_model
            .as_ref()
            .is_some_and(|old| !Arc::ptr_eq(old, &scene.snapshot.model_metadata));
        let parameters_changed = self
            .last_parameters
            .as_ref()
            .is_some_and(|old| !Arc::ptr_eq(old, &scene.snapshot.parameters));
        let time_went_back = self
            .last_time_s
            .is_some_and(|old| scene.snapshot.time_s < old);
        let revision_went_back = self
            .last_revision
            .is_some_and(|old| scene.snapshot.revision < old);

        let same_time_new_revision = self.last_time_s == Some(scene.snapshot.time_s)
            && self.last_revision != Some(scene.snapshot.revision);
        if self
            .generation
            .is_some_and(|g| g != scene.snapshot.generation)
            || model_changed
            || parameters_changed
            || time_went_back
            || revision_went_back
            || same_time_new_revision
        {
            self.trail.clear();
            self.last_revision = None;
        }

        let is_new_revision = self
            .last_revision
            .is_none_or(|revision| scene.snapshot.revision > revision);
        if is_new_revision {
            self.push_trail(scene.bob_world_m);
            self.last_revision = Some(scene.snapshot.revision);
        }

        self.last_time_s = Some(scene.snapshot.time_s);
        self.generation = Some(scene.snapshot.generation);
        self.last_parameters = Some(Arc::clone(&scene.snapshot.parameters));
        self.last_model = Some(Arc::clone(&scene.snapshot.model_metadata));
    }

    fn push_trail(&mut self, point: [f64; 2]) {
        if self.trail.len() == TRAIL_CAPACITY {
            self.trail.pop_front();
        }
        self.trail.push_back(point);
    }

    fn clear_trail(&mut self) {
        self.trail.clear();
        self.last_revision = None;
        self.last_time_s = None;
        self.last_parameters = None;
        self.last_model = None;
    }

    fn paint_grid(&self, painter: &egui::Painter, rect: Rect, palette: Palette) {
        let scale = f64::from(self.points_per_meter);
        let center = rect.center();
        let origin_x = f64::from(center.x) + f64::from(self.pan.x);
        let origin_y = f64::from(center.y) + f64::from(self.pan.y);
        let left_m = (f64::from(rect.left()) - origin_x) / scale;
        let right_m = (f64::from(rect.right()) - origin_x) / scale;
        let bottom_m = -(f64::from(rect.bottom()) - origin_y) / scale;
        let top_m = -(f64::from(rect.top()) - origin_y) / scale;

        let minimum_step = (72.0 / scale)
            .max((right_m - left_m).abs() / MAX_GRID_LINES_PER_AXIS)
            .max((top_m - bottom_m).abs() / MAX_GRID_LINES_PER_AXIS);
        let Some(step_m) = nice_step_at_least(minimum_step) else {
            return;
        };

        let first_x = (left_m / step_m).floor();
        let last_x = (right_m / step_m).ceil();
        let first_y = (bottom_m / step_m).floor();
        let last_y = (top_m / step_m).ceil();
        let count_x = (last_x - first_x).clamp(0.0, MAX_GRID_LINES_PER_AXIS);
        let count_y = (last_y - first_y).clamp(0.0, MAX_GRID_LINES_PER_AXIS);

        for index in 0..=count_x as usize {
            let x_m = (first_x + index as f64) * step_m;
            let Some(x) = world_to_screen(rect, self.pan, self.points_per_meter, [x_m, 0.0]) else {
                continue;
            };
            painter.line_segment(
                [pos2(x.x, rect.top()), pos2(x.x, rect.bottom())],
                Stroke::new(1.0, palette.grid),
            );
        }
        for index in 0..=count_y as usize {
            let y_m = (first_y + index as f64) * step_m;
            let Some(y) = world_to_screen(rect, self.pan, self.points_per_meter, [0.0, y_m]) else {
                continue;
            };
            painter.line_segment(
                [pos2(rect.left(), y.y), pos2(rect.right(), y.y)],
                Stroke::new(1.0, palette.grid),
            );
        }

        let origin = world_to_screen(rect, self.pan, self.points_per_meter, [0.0, 0.0]);
        if let Some(origin) = origin {
            if origin.y >= rect.top() && origin.y <= rect.bottom() {
                painter.line_segment(
                    [pos2(rect.left(), origin.y), pos2(rect.right(), origin.y)],
                    Stroke::new(1.25, palette.muted),
                );
            }
            if origin.x >= rect.left() && origin.x <= rect.right() {
                painter.line_segment(
                    [pos2(origin.x, rect.top()), pos2(origin.x, rect.bottom())],
                    Stroke::new(1.25, palette.muted),
                );
            }
        }

        let label_y = rect.bottom() - 8.0;
        for index in 0..=count_x as usize {
            let x_m = (first_x + index as f64) * step_m;
            let Some(point) = world_to_screen(rect, self.pan, self.points_per_meter, [x_m, 0.0])
            else {
                continue;
            };
            if point.x >= rect.left() + 2.0 && point.x <= rect.right() - 2.0 {
                painter.text(
                    pos2(point.x + 3.0, label_y),
                    Align2::LEFT_BOTTOM,
                    format_world_value(x_m),
                    FontId::monospace(11.0),
                    palette.muted,
                );
            }
        }
        for index in 0..=count_y as usize {
            let y_m = (first_y + index as f64) * step_m;
            let Some(point) = world_to_screen(rect, self.pan, self.points_per_meter, [0.0, y_m])
            else {
                continue;
            };
            if point.y > rect.top() + 88.0 && point.y < rect.bottom() - 74.0 {
                painter.text(
                    pos2(rect.left() + 4.0, point.y - 3.0),
                    Align2::LEFT_BOTTOM,
                    format_world_value(y_m),
                    FontId::monospace(11.0),
                    palette.muted,
                );
            }
        }

        let bar_width = (step_m * scale) as f32;
        let bar_left = rect.left() + 12.0;
        let bar_y = rect.bottom() - 29.0;
        if bar_width.is_finite() && bar_width > 0.0 && bar_width < rect.width() * 0.45 {
            painter.line_segment(
                [pos2(bar_left, bar_y), pos2(bar_left + bar_width, bar_y)],
                Stroke::new(2.0, palette.text),
            );
            painter.line_segment(
                [pos2(bar_left, bar_y - 4.0), pos2(bar_left, bar_y + 4.0)],
                Stroke::new(1.0, palette.text),
            );
            painter.line_segment(
                [
                    pos2(bar_left + bar_width, bar_y - 4.0),
                    pos2(bar_left + bar_width, bar_y + 4.0),
                ],
                Stroke::new(1.0, palette.text),
            );
            painter.text(
                pos2(bar_left, bar_y - 6.0),
                Align2::LEFT_BOTTOM,
                format!("{} m", format_world_value(step_m)),
                FontId::monospace(11.0),
                palette.text,
            );
        }
    }

    fn paint_trail(&self, painter: &egui::Painter, rect: Rect, palette: Palette) {
        if self.trail.len() < 2 {
            return;
        }

        let mut previous = None;
        for point in &self.trail {
            let current = world_to_screen(rect, self.pan, self.points_per_meter, *point);
            if let (Some(start), Some(end)) = (previous, current) {
                painter.line_segment(
                    [start, end],
                    Stroke::new(1.5, palette.accent.gamma_multiply(0.5)),
                );
            }
            previous = current;
        }
    }

    fn paint_pendulum(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        scene: ValidatedSnapshot<'_>,
        palette: Palette,
    ) {
        let Some(pivot) = world_to_screen(rect, self.pan, self.points_per_meter, [0.0, 0.0]) else {
            return;
        };
        let Some(bob) = world_to_screen(rect, self.pan, self.points_per_meter, scene.bob_world_m)
        else {
            painter.text(
                pos2(rect.center().x, rect.top() + 30.0),
                Align2::CENTER_TOP,
                "Rod endpoint outside renderer range",
                FontId::monospace(11.0),
                palette.muted,
            );
            return;
        };

        painter.line_segment([pivot, bob], Stroke::new(2.0, palette.text));
        painter.circle_filled(pivot, 4.0, palette.accent);
        painter.circle_stroke(pivot, 7.0, Stroke::new(1.0, palette.text));
        painter.text(
            pivot + vec2(11.0, -10.0),
            Align2::LEFT_BOTTOM,
            "Fixed pivot (0, 0) m",
            FontId::monospace(11.0),
            palette.muted,
        );
        painter.circle_filled(bob, 10.0, palette.accent);
        painter.circle_stroke(bob, 10.0, Stroke::new(1.0, palette.text));
    }

    fn paint_status(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        scene: ValidatedSnapshot<'_>,
        palette: Palette,
    ) {
        let provenance = match scene.snapshot.metadata.provenance {
            DataProvenance::Simulated => "SIMULATED",
            DataProvenance::Experimental => "EXPERIMENTAL",
            DataProvenance::Imported => "IMPORTED",
        };
        let run_state = match scene.snapshot.run_state {
            RunState::Paused => "PAUSED",
            RunState::Running => "RUNNING",
            RunState::Completed => "COMPLETED",
            RunState::Failed => "FAILED",
        };
        painter.text(
            pos2(rect.left() + 12.0, rect.top() + 10.0),
            Align2::LEFT_TOP,
            format!(
                "{provenance} · {run_state} · t = {:.4} s\nθ = {:.4} rad · L = {} m",
                scene.snapshot.time_s,
                scene.angle_rad,
                format_world_value(scene.length_m),
            ),
            FontId::monospace(11.0),
            palette.text,
        );
        if let Some(status) = scene.snapshot.status.as_deref() {
            painter.text(
                pos2(rect.left() + 12.0, rect.top() + 48.0),
                Align2::LEFT_TOP,
                status,
                FontId::monospace(11.0),
                palette.error,
            );
        }
        if self.trail.len() > 1 {
            painter.line_segment(
                [
                    pos2(rect.right() - 215.0, rect.bottom() - 52.0),
                    pos2(rect.right() - 197.0, rect.bottom() - 52.0),
                ],
                Stroke::new(1.5, palette.accent),
            );
            painter.text(
                pos2(rect.right() - 10.0, rect.bottom() - 45.0),
                Align2::RIGHT_BOTTOM,
                "Trail: coalesced preview",
                FontId::monospace(11.0),
                palette.text,
            );
        }
    }
}

#[derive(Clone, Copy)]
struct ValidatedSnapshot<'a> {
    snapshot: &'a SimulationSnapshot,
    angle_rad: f64,
    length_m: f64,
    bob_world_m: [f64; 2],
}

impl<'a> ValidatedSnapshot<'a> {
    fn from_snapshot(snapshot: &'a SimulationSnapshot) -> Option<Self> {
        let metadata = &snapshot.model_metadata;
        if metadata.id != PENDULUM_MODEL_ID
            || metadata.version != 1
            || snapshot.metadata.model_id != metadata.id
            || snapshot.metadata.model_version != metadata.version
            || !snapshot.time_s.is_finite()
        {
            return None;
        }
        if metadata.validate_parameters(&snapshot.parameters).is_err() {
            return None;
        }

        let length_parameter = snapshot.parameters.get_typed("length")?;
        if length_parameter.dimension != Dimension::LENGTH || length_parameter.unit != "m" {
            return None;
        }
        let length_m = length_parameter.value_si;
        if !length_m.is_finite() || length_m <= 0.0 {
            return None;
        }

        let angle_index = metadata
            .state
            .iter()
            .position(|component| component.id == "angle")?;
        let angle_component = metadata.state.get(angle_index)?;
        if angle_component.dimension != Dimension::DIMENSIONLESS || angle_component.unit != "rad" {
            return None;
        }
        if snapshot.state.len() != metadata.state.len()
            || snapshot.state.iter().any(|value| !value.is_finite())
        {
            return None;
        }
        let angle_rad = *snapshot.state.get(angle_index)?;
        let bob_world_m = pendulum_bob_world_m(length_m, angle_rad)?;

        Some(Self {
            snapshot,
            angle_rad,
            length_m,
            bob_world_m,
        })
    }
}

fn pendulum_bob_world_m(length_m: f64, angle_rad: f64) -> Option<[f64; 2]> {
    if !length_m.is_finite() || length_m <= 0.0 || !angle_rad.is_finite() {
        return None;
    }
    let position = [length_m * angle_rad.sin(), -length_m * angle_rad.cos()];
    position
        .iter()
        .all(|component| component.is_finite())
        .then_some(position)
}

fn world_to_screen(
    rect: Rect,
    pan: Vec2,
    points_per_meter: f32,
    world_m: [f64; 2],
) -> Option<Pos2> {
    if !points_per_meter.is_finite()
        || points_per_meter <= 0.0
        || !pan.x.is_finite()
        || !pan.y.is_finite()
        || world_m.iter().any(|value| !value.is_finite())
    {
        return None;
    }
    let center = rect.center();
    let x = f64::from(center.x) + f64::from(pan.x) + world_m[0] * f64::from(points_per_meter);
    let y = f64::from(center.y) + f64::from(pan.y) - world_m[1] * f64::from(points_per_meter);
    if !x.is_finite()
        || !y.is_finite()
        || x.abs() > MAX_SCREEN_COORDINATE
        || y.abs() > MAX_SCREEN_COORDINATE
    {
        return None;
    }
    let point = pos2(x as f32, y as f32);
    (point.x.is_finite() && point.y.is_finite()).then_some(point)
}

fn nice_step_at_least(minimum: f64) -> Option<f64> {
    if !minimum.is_finite() || minimum <= 0.0 {
        return None;
    }
    let power = 10.0_f64.powf(minimum.log10().floor());
    if !power.is_finite() || power <= 0.0 {
        return Some(minimum);
    }
    for multiplier in [1.0, 2.0, 5.0, 10.0] {
        let step = multiplier * power;
        if step.is_finite() && step >= minimum {
            return Some(step);
        }
    }
    None
}

fn format_world_value(value: f64) -> String {
    if !value.is_finite() {
        return "—".to_owned();
    }
    let magnitude = value.abs();
    if magnitude == 0.0 {
        return "0".to_owned();
    }
    if !(0.001..1_000_000.0).contains(&magnitude) {
        return format!("{value:.2e}");
    }
    let mut formatted = format!("{value:.3}");
    while formatted.ends_with('0') {
        formatted.pop();
    }
    if formatted.ends_with('.') {
        formatted.pop();
    }
    formatted
}

fn finite_or(value: f32, fallback: f32) -> f32 {
    if value.is_finite() {
        value.max(1.0)
    } else {
        fallback
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use eframe::egui::{Rect, pos2, vec2};
    use physica_classical::{PendulumModel, PendulumParameters};
    use physica_runtime::{SimulationSession, SimulationSnapshot};

    use super::{
        INITIAL_POINTS_PER_METER, SceneView, ValidatedSnapshot, nice_step_at_least,
        pendulum_bob_world_m, world_to_screen,
    };

    fn snapshot() -> SimulationSnapshot {
        let model = PendulumModel::new(PendulumParameters::default()).expect("valid model");
        SimulationSession::new(Box::new(model), 0.01, None)
            .expect("valid session")
            .snapshot()
    }

    #[test]
    fn bob_coordinates_follow_counterclockwise_from_downward_convention() {
        let down = pendulum_bob_world_m(2.0, 0.0).expect("valid point");
        assert_eq!(down, [0.0, -2.0]);

        let right = pendulum_bob_world_m(2.0, std::f64::consts::FRAC_PI_2).expect("valid point");
        assert!((right[0] - 2.0).abs() < 1.0e-12);
        assert!(right[1].abs() < 1.0e-12);
    }

    #[test]
    fn screen_transform_flips_world_y_and_keeps_x_rightward() {
        let rect = Rect::from_min_max(pos2(10.0, 20.0), pos2(210.0, 220.0));
        let center = rect.center();
        let down = world_to_screen(rect, vec2(0.0, 0.0), 10.0, [0.0, -1.0]).expect("finite point");
        let right = world_to_screen(rect, vec2(0.0, 0.0), 10.0, [1.0, 0.0]).expect("finite point");
        assert_eq!(down, pos2(center.x, center.y + 10.0));
        assert_eq!(right, pos2(center.x + 10.0, center.y));
    }

    #[test]
    fn invalid_values_and_unrepresentable_screen_positions_are_rejected() {
        assert!(pendulum_bob_world_m(0.0, 0.0).is_none());
        assert!(pendulum_bob_world_m(1.0, f64::INFINITY).is_none());

        let rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(100.0, 100.0));
        assert!(world_to_screen(rect, vec2(0.0, 0.0), 100.0, [f64::MAX, 0.0]).is_none());
    }

    #[test]
    fn scale_step_is_nice_and_trail_is_bounded() {
        assert_eq!(nice_step_at_least(0.11), Some(0.2));
        assert_eq!(nice_step_at_least(f64::INFINITY), None);

        let mut scene = SceneView::default();
        for revision in 0..(super::TRAIL_CAPACITY as u64 + 7) {
            scene.push_trail([revision as f64, -1.0]);
        }
        assert_eq!(scene.trail.len(), super::TRAIL_CAPACITY);
        assert_eq!(scene.trail.front().copied(), Some([7.0, -1.0]));
        assert_eq!(scene.points_per_meter, INITIAL_POINTS_PER_METER);
    }

    #[test]
    fn coalescing_retains_only_received_revisions_and_reset_starts_a_new_trail() {
        let mut snapshot = snapshot();
        let mut scene = SceneView::default();
        scene.update_trail(ValidatedSnapshot::from_snapshot(&snapshot).expect("valid snapshot"));
        scene.update_trail(ValidatedSnapshot::from_snapshot(&snapshot).expect("same snapshot"));
        assert_eq!(
            scene.trail.len(),
            1,
            "repaints do not add trajectory points"
        );

        snapshot.revision = 20;
        snapshot.time_s = 0.2;
        scene
            .update_trail(ValidatedSnapshot::from_snapshot(&snapshot).expect("coalesced snapshot"));
        assert_eq!(scene.trail.len(), 2, "missing revisions are not invented");

        snapshot.revision = 21;
        snapshot.time_s = 0.0;
        scene.update_trail(ValidatedSnapshot::from_snapshot(&snapshot).expect("reset snapshot"));
        assert_eq!(scene.trail.len(), 1);

        snapshot.revision = 22;
        snapshot.time_s = 0.01;
        scene.update_trail(ValidatedSnapshot::from_snapshot(&snapshot).expect("next snapshot"));
        assert_eq!(scene.trail.len(), 2);
        snapshot.parameters = Arc::new((*snapshot.parameters).clone());
        scene.update_trail(ValidatedSnapshot::from_snapshot(&snapshot).expect("new parameters"));
        assert_eq!(
            scene.trail.len(),
            1,
            "parameter replacement breaks the trail"
        );
    }

    #[test]
    fn malformed_snapshots_do_not_supply_geometry() {
        let original = snapshot();
        let mut invalid = original.clone();
        invalid.state = Arc::from([f64::NAN, 0.0]);
        assert!(ValidatedSnapshot::from_snapshot(&invalid).is_none());
        invalid = original.clone();
        invalid.state = Arc::from([0.0]);
        assert!(ValidatedSnapshot::from_snapshot(&invalid).is_none());
        invalid = original.clone();
        invalid.time_s = f64::INFINITY;
        assert!(ValidatedSnapshot::from_snapshot(&invalid).is_none());
        invalid = original;
        Arc::make_mut(&mut invalid.model_metadata).state[0].unit = "deg".to_owned();
        assert!(ValidatedSnapshot::from_snapshot(&invalid).is_none());
    }

    #[test]
    fn zoom_preserves_the_world_point_under_the_pointer() {
        let mut scene = SceneView::default();
        let rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(800.0, 600.0));
        let world = [0.5, -0.75];
        let pointer =
            world_to_screen(rect, scene.pan, scene.points_per_meter, world).expect("visible point");
        scene.zoom_at(rect, pointer, 80.0);
        let transformed = world_to_screen(rect, scene.pan, scene.points_per_meter, world)
            .expect("visible zoomed point");
        assert!((pointer - transformed).length() < 0.001);
    }

    #[test]
    fn egui_harness_handles_valid_empty_and_invalid_snapshots() {
        let context = eframe::egui::Context::default();
        let snapshot = snapshot();
        let original_state = Arc::clone(&snapshot.state);
        let mut scene = SceneView::default();
        let painted = context.run_ui(eframe::egui::RawInput::default(), |ui| {
            scene.ui(ui, Some(&snapshot));
        });
        assert!(!painted.shapes.is_empty());
        painted.drop_without_applying_deltas();
        assert_eq!(snapshot.state, original_state);
        assert_eq!(scene.trail.len(), 1);

        context
            .run_ui(eframe::egui::RawInput::default(), |ui| scene.ui(ui, None))
            .drop_without_applying_deltas();
        assert!(scene.trail.is_empty());
        let mut invalid = snapshot;
        invalid.state = Arc::from([f64::NAN, 0.0]);
        context
            .run_ui(eframe::egui::RawInput::default(), |ui| {
                scene.ui(ui, Some(&invalid));
            })
            .drop_without_applying_deltas();
        assert!(scene.trail.is_empty());
    }
}
