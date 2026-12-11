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
//! not physical radii. The fitted camera encloses the full swing with glyph
//! margin; dragging/zooming selects a manual camera until Fit view or a changed
//! accepted length restores fitting. Scale uses positive finite f64 points/metre
//! with an upper limit of 2000 and no artificial lower limit. A canvas smaller
//! than the glyph margin cannot enclose the glyphs. Unrepresentable grid ticks
//! are omitted; finite screen-coordinate limits still apply in manual views.
//! Runtime generations clear trails across resets, including coalesced resets.
//!
//! The oscillator schematic reads only `position_x` and `position_y` published
//! in metres with LENGTH dimensions. Support/rail/coil/glyph dimensions are
//! decorative screen geometry, not rest length, stops or physical radii. Its
//! camera fits observed positions; it evaluates no oscillator equations.

use std::{collections::VecDeque, sync::Arc};

use eframe::egui;
use eframe::egui::{
    Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2,
};
use physica_core::{DataProvenance, Dimension, ModelMetadata, ParameterSet};
use physica_runtime::{RunState, SimulationSnapshot};

const PENDULUM_MODEL_ID: &str = "classical.simple-pendulum";
const TRAIL_CAPACITY: usize = 512;
const INITIAL_POINTS_PER_METER: f64 = 140.0;
const MAX_POINTS_PER_METER: f64 = 2_000.0;
const FIT_GLYPH_MARGIN_POINTS: f64 = 16.0;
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
    oscillator: bool,
    generation: Option<u64>,
    points_per_meter: f64,
    pan: Vec2,
    trail: VecDeque<[f64; 2]>,
    last_revision: Option<u64>,
    last_time_s: Option<f64>,
    last_parameters: Option<Arc<ParameterSet>>,
    last_model: Option<Arc<ModelMetadata>>,
    fitted: bool,
    last_length_m: Option<f64>,
}

impl Default for SceneView {
    fn default() -> Self {
        Self {
            oscillator: false,
            generation: None,
            points_per_meter: INITIAL_POINTS_PER_METER,
            pan: Vec2::ZERO,
            trail: VecDeque::with_capacity(TRAIL_CAPACITY),
            last_revision: None,
            last_time_s: None,
            last_parameters: None,
            last_model: None,
            fitted: true,
            last_length_m: None,
        }
    }
}

impl SceneView {
    pub(crate) fn for_model(model_id: &str) -> Self {
        Self {
            oscillator: model_id == physica_classical::OscillatorModel::ID,
            ..Default::default()
        }
    }

    /// Paint the scene for the latest immutable snapshot, or an empty state.
    pub fn ui(&mut self, ui: &mut Ui, snapshot: Option<&SimulationSnapshot>) {
        if let Some(snapshot) = snapshot {
            self.oscillator = snapshot.model_metadata.id == physica_classical::OscillatorModel::ID;
        }
        if self.oscillator {
            self.oscillator_ui(ui, snapshot);
            return;
        }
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

        if let Some(scene) = scene {
            if fit_requested || self.last_length_m != Some(scene.length_m) {
                self.fitted = true;
            }
            if self.fitted {
                // Recompute from the actual canvas every frame in fit mode, so
                // a resize needs no separate size cache or invalidation path.
                let shortest_side = f64::from(rect.width().min(rect.height()));
                let radius_points =
                    (0.38 * shortest_side).min(0.5 * shortest_side - FIT_GLYPH_MARGIN_POINTS);
                let scale = (radius_points / scene.length_m).min(MAX_POINTS_PER_METER);
                if scale.is_finite() && scale > 0.0 {
                    self.points_per_meter = scale;
                    self.pan = Vec2::ZERO;
                }
            }
            self.last_length_m = Some(scene.length_m);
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
                            "Waiting for simulation snapshot".to_owned()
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
                self.fitted = false;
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
        let zoom_factor = 1.1_f64.powf((f64::from(scroll_y) / 80.0).clamp(-20.0, 20.0));
        let new_scale = (old_scale * zoom_factor).min(MAX_POINTS_PER_METER);
        if !new_scale.is_finite() || new_scale <= 0.0 || scroll_y == 0.0 {
            return;
        }
        self.fitted = false;
        if new_scale == old_scale {
            return;
        }

        let center = rect.center();
        // Use the scale ratio rather than an inverse world transform: at very
        // small scales the world coordinate under the pointer may overflow f64,
        // even though its screen offset and the zoomed offset are both finite.
        let ratio = new_scale / old_scale;
        let offset_x = f64::from(pointer.x) - f64::from(center.x);
        let offset_y = f64::from(pointer.y) - f64::from(center.y);
        let pan_limit = f64::from(MAX_PAN_POINTS);
        self.pan = vec2(
            (offset_x - (offset_x - f64::from(self.pan.x)) * ratio).clamp(-pan_limit, pan_limit)
                as f32,
            (offset_y - (offset_y - f64::from(self.pan.y)) * ratio).clamp(-pan_limit, pan_limit)
                as f32,
        );
        self.points_per_meter = new_scale;
    }

    fn update_trail(&mut self, scene: ValidatedSnapshot<'_>) {
        self.update_position_trail(scene.snapshot, scene.bob_world_m);
    }

    fn update_position_trail(&mut self, snapshot: &SimulationSnapshot, world_m: [f64; 2]) {
        // Runtime keeps metadata/parameters in stable Arcs for a session;
        // a new session or parameter update must not connect two preview trails.
        let model_changed = self
            .last_model
            .as_ref()
            .is_some_and(|old| !Arc::ptr_eq(old, &snapshot.model_metadata));
        let parameters_changed = self
            .last_parameters
            .as_ref()
            .is_some_and(|old| !Arc::ptr_eq(old, &snapshot.parameters));
        let time_went_back = self.last_time_s.is_some_and(|old| snapshot.time_s < old);
        let revision_went_back = self
            .last_revision
            .is_some_and(|old| snapshot.revision < old);

        let same_time_new_revision = self.last_time_s == Some(snapshot.time_s)
            && self.last_revision != Some(snapshot.revision);
        if self.generation.is_some_and(|g| g != snapshot.generation)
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
            .is_none_or(|revision| snapshot.revision > revision);
        if is_new_revision {
            self.push_trail(world_m);
            self.last_revision = Some(snapshot.revision);
        }

        self.last_time_s = Some(snapshot.time_s);
        self.generation = Some(snapshot.generation);
        self.last_parameters = Some(Arc::clone(&snapshot.parameters));
        self.last_model = Some(Arc::clone(&snapshot.model_metadata));
    }

    fn oscillator_ui(&mut self, ui: &mut Ui, snapshot: Option<&SimulationSnapshot>) {
        let position = snapshot.and_then(oscillator_position);
        let mut fit = false;
        ui.horizontal_wrapped(|ui| {
            fit = ui
                .add_enabled(position.is_some(), egui::Button::new("Fit view"))
                .on_hover_text("Fit the equilibrium and received positions; changes framing only")
                .clicked();
            ui.weak("+x → · displacement from equilibrium (m)");
            ui.weak("Schematic · drag to pan · scroll to zoom");
        });
        let available = ui.available_size();
        let (rect, response) = ui.allocate_exact_size(
            vec2(finite_or(available.x, 480.0), finite_or(available.y, 360.0)),
            Sense::drag(),
        );
        if let (Some(snapshot), Some(position)) = (snapshot, position) {
            self.update_position_trail(snapshot, position);
        } else {
            self.clear_trail();
        }
        if fit {
            self.fitted = true;
        }
        if self.fitted && position.is_some() {
            let extent = self
                .trail
                .iter()
                .flat_map(|point| point.iter())
                .fold(0.5_f64, |extent, value| extent.max(value.abs()));
            let shortest = f64::from(rect.width().min(rect.height()));
            let scale = ((0.35 * shortest).min(0.5 * shortest - FIT_GLYPH_MARGIN_POINTS) / extent)
                .min(MAX_POINTS_PER_METER);
            if scale.is_finite() && scale > 0.0 {
                self.points_per_meter = scale;
                self.pan = Vec2::ZERO;
            }
        }
        self.handle_interaction(ui, rect, &response);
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
        self.paint_trail(&painter, rect, palette);
        if let (Some(snapshot), Some(position)) = (snapshot, position) {
            self.paint_oscillator(&painter, rect, position, palette);
            painter.text(
                pos2(rect.left() + 12.0, rect.top() + 10.0),
                Align2::LEFT_TOP,
                format!(
                    "SIMULATED · {:?} · t = {:.4} s\nx = {} m · schematic rail / spring / mass",
                    snapshot.run_state,
                    snapshot.time_s,
                    format_world_value(position[0])
                ),
                FontId::monospace(11.0),
                palette.text,
            );
            if let Some(status) = snapshot.status.as_deref() {
                painter.text(
                    pos2(rect.left() + 12.0, rect.top() + 48.0),
                    Align2::LEFT_TOP,
                    status,
                    FontId::monospace(11.0),
                    palette.error,
                );
            }
            if self.trail.len() > 1 {
                painter.text(
                    pos2(rect.right() - 10.0, rect.bottom() - 45.0),
                    Align2::RIGHT_BOTTOM,
                    "Trail: coalesced preview",
                    FontId::monospace(11.0),
                    palette.text,
                );
            }
        } else {
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                "Oscillator position unavailable or invalid",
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

    fn paint_oscillator(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        position: [f64; 2],
        palette: Palette,
    ) {
        let Some(mass) = world_to_screen(rect, self.pan, self.points_per_meter, position) else {
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                "Mass outside renderer range · Fit view",
                FontId::monospace(11.0),
                palette.muted,
            );
            return;
        };
        let support = pos2(rect.left() + 18.0, mass.y);
        painter.line_segment(
            [
                pos2(rect.left(), mass.y + 14.0),
                pos2(rect.right(), mass.y + 14.0),
            ],
            Stroke::new(2.0, palette.muted),
        );
        painter.line_segment(
            [support - vec2(0.0, 22.0), support + vec2(0.0, 22.0)],
            Stroke::new(3.0, palette.text),
        );
        // A fixed coil count interpolates only decorative screen geometry.
        // Negative x and support crossings remain valid; no physical stops exist.
        let end = mass - vec2(12.0, 0.0);
        let mut previous = support;
        for index in 1..=20 {
            let fraction = index as f32 / 20.0;
            let offset = if index == 20 {
                0.0
            } else if index % 2 == 0 {
                -6.0
            } else {
                6.0
            };
            let point = pos2(support.x + (end.x - support.x) * fraction, mass.y + offset);
            painter.line_segment([previous, point], Stroke::new(1.5, palette.text));
            previous = point;
        }
        painter.rect_filled(
            Rect::from_center_size(mass, vec2(24.0, 24.0)),
            2.0,
            palette.accent,
        );
        if let Some(origin) = world_to_screen(rect, self.pan, self.points_per_meter, [0.0, 0.0]) {
            painter.line_segment(
                [origin - vec2(0.0, 20.0), origin + vec2(0.0, 20.0)],
                Stroke::new(2.0, palette.accent),
            );
            painter.text(
                origin + vec2(4.0, 25.0),
                Align2::LEFT_TOP,
                "Equilibrium · x = 0 m",
                FontId::monospace(11.0),
                palette.muted,
            );
        }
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
        let scale = self.points_per_meter;
        let center = rect.center();
        let origin_x = f64::from(center.x) + f64::from(self.pan.x);
        let origin_y = f64::from(center.y) + f64::from(self.pan.y);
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

        // A very large fitted swing can put viewport edges outside f64's world
        // range. Bound tick coordinates, not the camera scale, and keep axes
        // visible even if no finite metre interval can be represented.
        let left_m = ((f64::from(rect.left()) - origin_x) / scale).clamp(-f64::MAX, f64::MAX);
        let right_m = ((f64::from(rect.right()) - origin_x) / scale).clamp(-f64::MAX, f64::MAX);
        let bottom_m = (-(f64::from(rect.bottom()) - origin_y) / scale).clamp(-f64::MAX, f64::MAX);
        let top_m = (-(f64::from(rect.top()) - origin_y) / scale).clamp(-f64::MAX, f64::MAX);

        let minimum_step = (72.0 / scale)
            .max((f64::from(rect.width()) / MAX_GRID_LINES_PER_AXIS) / scale)
            .max((f64::from(rect.height()) / MAX_GRID_LINES_PER_AXIS) / scale);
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
            if x_m == 0.0 {
                continue; // Keep the stronger axis stroke drawn above.
            }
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
            if y_m == 0.0 {
                continue;
            }
            let Some(y) = world_to_screen(rect, self.pan, self.points_per_meter, [0.0, y_m]) else {
                continue;
            };
            painter.line_segment(
                [pos2(rect.left(), y.y), pos2(rect.right(), y.y)],
                Stroke::new(1.0, palette.grid),
            );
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

fn oscillator_position(snapshot: &SimulationSnapshot) -> Option<[f64; 2]> {
    if snapshot.model_metadata.id != physica_classical::OscillatorModel::ID
        || snapshot.model_metadata.version != 1
        || snapshot.metadata.model_id != snapshot.model_metadata.id
        || snapshot.metadata.model_version != snapshot.model_metadata.version
        || snapshot.metadata.provenance != DataProvenance::Simulated
        || !snapshot.time_s.is_finite()
    {
        return None;
    }
    let sample = snapshot.latest_sample.as_ref()?;
    if !sample.time_s.is_finite()
        || sample.time_s != snapshot.time_s
        || sample.provenance != DataProvenance::Simulated
    {
        return None;
    }
    let mut position = [0.0; 2];
    for (index, id) in ["position_x", "position_y"].into_iter().enumerate() {
        let mut matches = sample.values.iter().filter(|value| value.id == id);
        let value = matches.next()?;
        if matches.next().is_some()
            || value.dimension != Dimension::LENGTH
            || value.unit != "m"
            || !value.value_si.is_finite()
        {
            return None;
        }
        position[index] = value.value_si;
    }
    Some(position)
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
    points_per_meter: f64,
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
    let x = f64::from(center.x) + f64::from(pan.x) + world_m[0] * points_per_meter;
    let y = f64::from(center.y) + f64::from(pan.y) - world_m[1] * points_per_meter;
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

    use eframe::egui::{
        self, Context, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, Vec2, pos2,
        vec2,
    };
    use physica_classical::{PendulumModel, PendulumParameters};
    use physica_runtime::{SimulationSession, SimulationSnapshot};

    use super::{
        INITIAL_POINTS_PER_METER, SceneView, ValidatedSnapshot, nice_step_at_least,
        pendulum_bob_world_m, world_to_screen,
    };

    fn snapshot() -> SimulationSnapshot {
        session().snapshot()
    }

    fn session() -> SimulationSession {
        let model = PendulumModel::new(PendulumParameters::default()).expect("valid model");
        SimulationSession::new(Box::new(model), 0.01, None).expect("valid session")
    }

    fn configure(session: &mut SimulationSession, values: &[(&str, f64)]) {
        let snapshot = session.snapshot();
        let mut parameters = (*snapshot.parameters).clone();
        for &(key, value) in values {
            parameters
                .set_from_metadata(&snapshot.model_metadata, key, value)
                .expect("valid test parameter");
        }
        session
            .configure(parameters, 0.01, None)
            .expect("accepted runtime configuration");
    }

    struct SceneFrame {
        canvas: Rect,
        fit_button: Pos2,
        pivot: Pos2,
        bob: Pos2,
        axes: usize,
        grid_lines: usize,
    }

    fn render_frame(
        context: &Context,
        scene: &mut SceneView,
        snapshot: &SimulationSnapshot,
        size: Vec2,
        events: Vec<Event>,
    ) -> SceneFrame {
        let output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events,
                ..Default::default()
            },
            |ui| scene.ui(ui, Some(snapshot)),
        );
        let mut canvas = None;
        let mut fit_button = None;
        let mut pivot = None;
        let mut bob = None;
        let mut axes = 0;
        let mut grid_lines = 0;
        for clipped in &output.shapes {
            match &clipped.shape {
                // The canvas border is the last rectangle painted by SceneView.
                Shape::Rect(rect) => canvas = Some(rect.rect),
                Shape::Text(text) if text.galley.text() == "Fit view" => {
                    fit_button = Some(text.pos + text.galley.size() * 0.5);
                }
                Shape::Circle(circle) if circle.radius == 4.0 => pivot = Some(circle.center),
                Shape::Circle(circle) if circle.radius == 10.0 => bob = Some(circle.center),
                Shape::LineSegment { points, stroke } => {
                    assert!(
                        points
                            .iter()
                            .all(|point| point.x.is_finite() && point.y.is_finite())
                    );
                    if stroke.width == 1.25 {
                        axes += 1;
                    }
                    if stroke.width == 1.0 {
                        grid_lines += 1;
                    }
                }
                _ => {}
            }
        }
        output.drop_without_applying_deltas();
        SceneFrame {
            canvas: canvas.expect("painted canvas"),
            fit_button: fit_button.expect("painted Fit view button"),
            pivot: pivot.expect("painted pivot glyph"),
            bob: bob.expect("painted bob glyph"),
            axes,
            grid_lines,
        }
    }

    fn assert_full_swing_fits(scene: &SceneView, frame: &SceneFrame, length_m: f64) {
        assert!(scene.points_per_meter.is_finite() && scene.points_per_meter > 0.0);
        assert_eq!(scene.pan, Vec2::ZERO);
        assert_eq!(frame.pivot, frame.canvas.center());
        let safe = frame
            .canvas
            .shrink(super::FIT_GLYPH_MARGIN_POINTS as f32 - 0.01);
        assert!(safe.contains(frame.pivot));
        assert!(safe.contains(frame.bob), "bob outside glyph margin");
        // These four extrema bound every point on the full swing circle,
        // including angles beyond the particular snapshot being rendered.
        for world in [
            [length_m, 0.0],
            [-length_m, 0.0],
            [0.0, length_m],
            [0.0, -length_m],
        ] {
            let point = world_to_screen(frame.canvas, scene.pan, scene.points_per_meter, world)
                .expect("finite full-circle extremum");
            assert!(
                safe.contains(point),
                "full swing extremum {point:?} outside {safe:?}"
            );
        }
        assert!(
            frame
                .canvas
                .contains_rect(Rect::from_center_size(frame.bob, vec2(21.0, 21.0)))
        );
        assert_eq!(frame.axes, 2, "both metre axes remain visible");
        assert!(frame.grid_lines <= 2 * (super::MAX_GRID_LINES_PER_AXIS as usize + 1) + 2);
    }

    fn pointer_button(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::default(),
        }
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
    fn runtime_length_sequence_fits_full_swing_in_narrow_and_wide_egui_frames() {
        for size in [vec2(320.0, 480.0), vec2(1200.0, 720.0)] {
            let context = Context::default();
            let mut runtime = session();
            let mut scene = SceneView::default();
            let mut frame = render_frame(&context, &mut scene, &runtime.snapshot(), size, vec![]);
            assert_full_swing_fits(&scene, &frame, 1.0);
            for length in [1.0, 100.0, 0.5] {
                if length != 1.0 {
                    scene.zoom_at(frame.canvas, frame.canvas.center() + vec2(21.0, 9.0), 80.0);
                    assert!(!scene.fitted);
                }
                for angle in [
                    0.0,
                    std::f64::consts::FRAC_PI_2,
                    std::f64::consts::PI,
                    -std::f64::consts::FRAC_PI_2,
                ] {
                    configure(
                        &mut runtime,
                        &[("length", length), ("initial_angle", angle)],
                    );
                    frame = render_frame(&context, &mut scene, &runtime.snapshot(), size, vec![]);
                    assert!(scene.fitted, "accepted length changes restore fitting");
                    assert_full_swing_fits(&scene, &frame, length);
                    let expected_bob = world_to_screen(
                        frame.canvas,
                        scene.pan,
                        scene.points_per_meter,
                        [length * angle.sin(), -length * angle.cos()],
                    )
                    .expect("finite bob");
                    assert!((frame.bob - expected_bob).length() < 0.001);
                    if length == 100.0 {
                        assert!(scene.points_per_meter < 8.0);
                    }
                }
            }
        }
    }

    #[test]
    fn fitted_resize_and_manual_drag_lifecycle_use_actual_egui_input() {
        let context = Context::default();
        let mut runtime = session();
        configure(&mut runtime, &[("length", 100.0)]);
        let mut scene = SceneView::default();
        let wide = vec2(1200.0, 720.0);
        let narrow = vec2(320.0, 480.0);
        let wide_frame = render_frame(&context, &mut scene, &runtime.snapshot(), wide, vec![]);
        assert_full_swing_fits(&scene, &wide_frame, 100.0);
        let wide_scale = scene.points_per_meter;
        let frame = render_frame(&context, &mut scene, &runtime.snapshot(), narrow, vec![]);
        assert_full_swing_fits(&scene, &frame, 100.0);
        assert!(scene.points_per_meter < wide_scale);

        let start = frame.canvas.center();
        let end = start + vec2(32.0, 24.0);
        for events in [
            vec![Event::PointerMoved(start), pointer_button(start, true)],
            vec![Event::PointerMoved(end)],
            vec![pointer_button(end, false)],
        ] {
            render_frame(&context, &mut scene, &runtime.snapshot(), narrow, events);
        }
        assert!(!scene.fitted, "a real canvas drag selects manual view");
        assert!((scene.pan - vec2(32.0, 24.0)).length() < 0.001);
        let manual = (scene.points_per_meter, scene.pan);

        runtime.step_once().expect("one runtime step");
        render_frame(&context, &mut scene, &runtime.snapshot(), narrow, vec![]);
        assert_eq!((scene.points_per_meter, scene.pan), manual);
        runtime.reset().expect("reset");
        render_frame(&context, &mut scene, &runtime.snapshot(), narrow, vec![]);
        assert_eq!((scene.points_per_meter, scene.pan), manual);
        configure(&mut runtime, &[("bob_mass", 2.0), ("initial_angle", 0.3)]);
        render_frame(&context, &mut scene, &runtime.snapshot(), narrow, vec![]);
        assert_eq!((scene.points_per_meter, scene.pan), manual);
        let resized = render_frame(&context, &mut scene, &runtime.snapshot(), wide, vec![]);
        assert_eq!((scene.points_per_meter, scene.pan), manual);
        assert!(!scene.fitted);

        // Activate the actual toolbar button, then verify automatic resize fits.
        let button = resized.fit_button;
        render_frame(
            &context,
            &mut scene,
            &runtime.snapshot(),
            wide,
            vec![Event::PointerMoved(button), pointer_button(button, true)],
        );
        let restored = render_frame(
            &context,
            &mut scene,
            &runtime.snapshot(),
            wide,
            vec![pointer_button(button, false)],
        );
        assert!(scene.fitted, "Fit view restores automatic fitting");
        assert_full_swing_fits(&scene, &restored, 100.0);
        assert_eq!(scene.points_per_meter, wide_scale);
        let resized = render_frame(&context, &mut scene, &runtime.snapshot(), narrow, vec![]);
        assert_full_swing_fits(&scene, &resized, 100.0);
    }

    #[test]
    fn scrolling_a_hundred_metre_scene_keeps_the_pointer_anchor_and_selects_manual_view() {
        let context = Context::default();
        let mut runtime = session();
        configure(&mut runtime, &[("length", 100.0)]);
        let mut scene = SceneView::default();
        let size = vec2(320.0, 480.0);
        let frame = render_frame(&context, &mut scene, &runtime.snapshot(), size, vec![]);
        let world = [25.0, -30.0];
        let pointer = world_to_screen(frame.canvas, scene.pan, scene.points_per_meter, world)
            .expect("visible pointer anchor");
        let fitted_scale = scene.points_per_meter;
        let zoomed = render_frame(
            &context,
            &mut scene,
            &runtime.snapshot(),
            size,
            vec![
                Event::PointerMoved(pointer),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: vec2(0.0, 80.0),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                    modifiers: Modifiers::default(),
                },
            ],
        );
        assert!(!scene.fitted, "real scrolling selects manual view");
        assert!(scene.points_per_meter > fitted_scale);
        let anchored = world_to_screen(zoomed.canvas, scene.pan, scene.points_per_meter, world)
            .expect("visible zoomed anchor");
        assert!((anchored - pointer).length() < 0.001);
        let manual = (scene.points_per_meter, scene.pan);
        runtime.step_once().expect("one runtime step");
        // Moving away from the canvas prevents further smoothed wheel input.
        render_frame(
            &context,
            &mut scene,
            &runtime.snapshot(),
            size,
            vec![Event::PointerMoved(Pos2::ZERO)],
        );
        assert_eq!((scene.points_per_meter, scene.pan), manual);
        runtime.reset().expect("reset");
        render_frame(&context, &mut scene, &runtime.snapshot(), size, vec![]);
        assert_eq!((scene.points_per_meter, scene.pan), manual);
        render_frame(
            &context,
            &mut scene,
            &runtime.snapshot(),
            vec2(1200.0, 720.0),
            vec![],
        );
        assert_eq!((scene.points_per_meter, scene.pan), manual);
    }

    #[test]
    fn first_valid_frame_and_loaded_lengths_beyond_f32_range_fit_without_a_scale_floor() {
        let context = Context::default();
        let mut runtime = session();
        let mut scene = SceneView::default();
        context
            .run_ui(RawInput::default(), |ui| scene.ui(ui, None))
            .drop_without_applying_deltas();
        let mut invalid = runtime.snapshot();
        invalid.state = Arc::from([f64::NAN, 0.0]);
        context
            .run_ui(RawInput::default(), |ui| scene.ui(ui, Some(&invalid)))
            .drop_without_applying_deltas();
        assert_eq!(scene.last_length_m, None);

        for length in [100.0, 1.0e100, 1.0e200, f64::MAX] {
            // Zero release angle keeps runtime energy finite at the largest
            // length. Geometry is still checked over the complete swing.
            configure(&mut runtime, &[("length", length), ("initial_angle", 0.0)]);
            let frame = render_frame(
                &context,
                &mut scene,
                &runtime.snapshot(),
                vec2(320.0, 480.0),
                vec![],
            );
            assert_full_swing_fits(&scene, &frame, length);
            assert!(scene.points_per_meter < 8.0);
            if length >= 1.0e100 {
                assert!(scene.points_per_meter < f64::from(f32::MIN_POSITIVE));
            }
            let pointer = world_to_screen(
                frame.canvas,
                scene.pan,
                scene.points_per_meter,
                [0.25 * length, 0.0],
            )
            .expect("finite large-length pointer");
            scene.zoom_at(frame.canvas, pointer, 80.0);
            let anchored = world_to_screen(
                frame.canvas,
                scene.pan,
                scene.points_per_meter,
                [0.25 * length, 0.0],
            )
            .expect("finite large-length zoom anchor");
            assert!((anchored - pointer).length() < 0.001);
        }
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

    fn oscillator_snapshot(x: f64, velocity: f64) -> SimulationSnapshot {
        let model =
            physica_classical::OscillatorModel::new(physica_classical::OscillatorParameters {
                initial_position_m: x,
                initial_velocity_m_s: velocity,
                ..Default::default()
            })
            .expect("oscillator model");
        SimulationSession::new(Box::new(model), 0.005, None)
            .expect("oscillator session")
            .snapshot()
    }

    fn oscillator_frame(
        ctx: &Context,
        scene: &mut SceneView,
        snapshot: &SimulationSnapshot,
        size: Vec2,
        events: Vec<Event>,
    ) -> (Rect, Option<Pos2>, Option<Pos2>) {
        let output = ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events,
                ..Default::default()
            },
            |ui| scene.ui(ui, Some(snapshot)),
        );
        let mut canvas = None;
        let mut mass = None;
        let mut fit = None;
        let mut coil_segments = 0;
        for clipped in &output.shapes {
            match &clipped.shape {
                Shape::Rect(shape) => {
                    assert!(shape.rect.is_finite());
                    canvas = Some(shape.rect);
                    if shape.rect.size() == vec2(24.0, 24.0) {
                        mass = Some(shape.rect.center());
                    }
                }
                Shape::LineSegment { points, stroke } => {
                    assert!(
                        points
                            .iter()
                            .all(|point| point.x.is_finite() && point.y.is_finite())
                    );
                    if stroke.width == 1.5 {
                        coil_segments += 1;
                    }
                }
                Shape::Text(text) => {
                    assert!(text.pos.x.is_finite() && text.pos.y.is_finite());
                    if text.galley.text() == "Fit view" {
                        fit = Some(text.pos + text.galley.size() * 0.5);
                    }
                }
                _ => {}
            }
        }
        if mass.is_some() {
            assert!(coil_segments >= 20, "schematic coil segments");
        }
        output.drop_without_applying_deltas();
        (canvas.expect("canvas"), mass, fit)
    }

    #[test]
    fn oscillator_geometry_reads_only_finite_typed_position_observations() {
        let original = oscillator_snapshot(0.25, 0.0);
        assert_eq!(super::oscillator_position(&original), Some([0.25, 0.0]));
        let changed_velocity = oscillator_snapshot(0.25, 3.0);
        assert_eq!(
            super::oscillator_position(&changed_velocity),
            Some([0.25, 0.0])
        );

        // Distinct observation values prove this path does not infer coordinates
        // from parameters or state-vector entries, even when state is unusable.
        let mut observed = original.clone();
        observed.state = Arc::from([f64::NAN]);
        let sample = Arc::make_mut(observed.latest_sample.as_mut().expect("sample"));
        sample
            .values
            .iter_mut()
            .find(|value| value.id == "position_x")
            .expect("x")
            .value_si = -0.375;
        sample.values.reverse();
        assert_eq!(super::oscillator_position(&observed), Some([-0.375, 0.0]));

        for id in ["position_x", "position_y"] {
            for invalidity in [
                "missing",
                "duplicate",
                "nan",
                "infinite",
                "dimension",
                "unit",
            ] {
                let mut invalid = original.clone();
                let values =
                    &mut Arc::make_mut(invalid.latest_sample.as_mut().expect("sample")).values;
                let index = values
                    .iter()
                    .position(|value| value.id == id)
                    .expect("position");
                match invalidity {
                    "missing" => {
                        values.remove(index);
                    }
                    "duplicate" => values.push(values[index].clone()),
                    "nan" => values[index].value_si = f64::NAN,
                    "infinite" => values[index].value_si = f64::INFINITY,
                    "dimension" => values[index].dimension = physica_core::Dimension::TIME,
                    "unit" => values[index].unit = "cm".into(),
                    _ => unreachable!(),
                }
                assert!(
                    super::oscillator_position(&invalid).is_none(),
                    "{id} {invalidity}"
                );
                let mut scene = SceneView::default();
                let (_, mass, _) = oscillator_frame(
                    &Context::default(),
                    &mut scene,
                    &invalid,
                    vec2(320.0, 480.0),
                    vec![],
                );
                assert!(mass.is_none(), "invalid data must show unavailable state");
                assert!(scene.trail.is_empty());
            }
        }
    }

    #[test]
    fn oscillator_schematic_renders_signed_positions_and_manual_pan_zoom_fit_without_mutation() {
        for size in [vec2(320.0, 480.0), vec2(1200.0, 720.0)] {
            let ctx = Context::default();
            let mut scene = SceneView::default();
            for x in [0.25, -0.25] {
                let snapshot = oscillator_snapshot(x, 0.0);
                let original = snapshot.clone();
                let (rect, mass, _) = oscillator_frame(&ctx, &mut scene, &snapshot, size, vec![]);
                let mass = mass.expect("mass glyph");
                let expected = world_to_screen(rect, scene.pan, scene.points_per_meter, [x, 0.0])
                    .expect("position");
                assert!((mass - expected).length() < 0.001);
                assert_eq!(mass.x > rect.center().x, x > 0.0);
                assert!(rect.contains_rect(Rect::from_center_size(mass, vec2(24.0, 24.0))));
                assert_eq!(snapshot.state, original.state);
                assert_eq!(snapshot.parameters, original.parameters);
                assert_eq!(snapshot.latest_sample, original.latest_sample);
            }
            let snapshot = oscillator_snapshot(-0.25, 1.0);
            let (rect, _, _) = oscillator_frame(&ctx, &mut scene, &snapshot, size, vec![]);
            let start = rect.center();
            let end = start + vec2(26.0, 18.0);
            for events in [
                vec![Event::PointerMoved(start), pointer_button(start, true)],
                vec![Event::PointerMoved(end)],
                vec![pointer_button(end, false)],
            ] {
                oscillator_frame(&ctx, &mut scene, &snapshot, size, events);
            }
            assert!(!scene.fitted);
            assert!((scene.pan - vec2(26.0, 18.0)).length() < 0.001);
            let pointer = world_to_screen(rect, scene.pan, scene.points_per_meter, [-0.1, 0.0])
                .expect("pointer");
            scene.zoom_at(rect, pointer, 80.0);
            let after = world_to_screen(rect, scene.pan, scene.points_per_meter, [-0.1, 0.0])
                .expect("zoom anchor");
            assert!((after - pointer).length() < 0.001);
            let (_, _, fit) = oscillator_frame(&ctx, &mut scene, &snapshot, size, vec![]);
            let button = fit.expect("Fit view");
            for pressed in [true, false] {
                oscillator_frame(
                    &ctx,
                    &mut scene,
                    &snapshot,
                    size,
                    vec![Event::PointerMoved(button), pointer_button(button, pressed)],
                );
            }
            assert!(scene.fitted);
            assert_eq!(scene.pan, Vec2::ZERO);
        }
    }

    #[test]
    fn oscillator_trail_resets_on_model_session_and_generation_changes_including_equal_generation()
    {
        let mut scene = SceneView::default();
        let pendulum = snapshot();
        scene.update_trail(ValidatedSnapshot::from_snapshot(&pendulum).expect("pendulum"));
        let mut oscillator = oscillator_snapshot(0.25, 0.0);
        assert_eq!(oscillator.generation, pendulum.generation);
        scene.update_position_trail(
            &oscillator,
            super::oscillator_position(&oscillator).expect("position"),
        );
        assert_eq!(
            scene.trail.iter().copied().collect::<Vec<_>>(),
            vec![[0.25, 0.0]]
        );
        oscillator.revision += 1;
        oscillator.time_s = 0.005;
        scene.update_position_trail(&oscillator, [0.2, 0.0]);
        assert_eq!(scene.trail.len(), 2);
        let replacement = oscillator_snapshot(-0.5, 0.0);
        scene.update_position_trail(&replacement, [-0.5, 0.0]);
        assert_eq!(
            scene.trail.iter().copied().collect::<Vec<_>>(),
            vec![[-0.5, 0.0]]
        );
        let mut reset = replacement.clone();
        reset.revision += 5;
        reset.generation += 1;
        reset.time_s = 0.02;
        scene.update_position_trail(&reset, [-0.4, 0.0]);
        assert_eq!(
            scene.trail.iter().copied().collect::<Vec<_>>(),
            vec![[-0.4, 0.0]]
        );
    }

    #[test]
    fn oscillator_fit_handles_large_finite_observed_displacement_without_nonfinite_geometry() {
        let ctx = Context::default();
        let mut scene = SceneView::default();
        for x in [1.0e100, f64::MAX] {
            let mut snapshot = oscillator_snapshot(0.0, 0.0);
            Arc::make_mut(snapshot.latest_sample.as_mut().expect("sample"))
                .values
                .iter_mut()
                .find(|value| value.id == "position_x")
                .expect("x")
                .value_si = x;
            let (rect, mass, _) =
                oscillator_frame(&ctx, &mut scene, &snapshot, vec2(320.0, 480.0), vec![]);
            assert!(scene.points_per_meter.is_finite() && scene.points_per_meter > 0.0);
            assert!(rect.contains(mass.expect("finite fitted mass")));
        }
    }
}
