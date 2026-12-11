# OLED Dark Mono design system (initial specification)

## Visual direction

An instrument panel for a laboratory, not a default widget demo: near-black canvas, graphite work surfaces, crisp monochrome typography, thin separators, restrained single accent, dense but legible numeric controls, precise axes, and explicit physical-unit labels. Use color to encode semantic status/quantity, never as the only distinction.

## Tokens

- Background: OLED black `#07090C`; work surface `#0E1116`; elevated surface `#151A21`; separators `#252C35`.
- Text: primary `#E9EDF2`; secondary `#9AA5B2`; disabled `#68727F`.
- Accent: cyan/ice `#72D9F5`, sparingly for selected/active controls and run indicator.
- Semantic: measured/simulated identity always labelled; warning amber `#F2B95B`; error coral `#FF6B70`; success mint `#83D7AE`.
- Plot series: fixed semantic palette, contrast checked against dark surfaces; use line style/markers in addition to hue.

## Typography and scale

- Monospaced numerals for values, units, axes, solver status and IDs; proportional font for explanatory copy.
- Text tiers: micro labels 11–12 px, body/control 13–14 px, section headings 16–18 px, experiment title 21–24 px. Never put critical status only in microcopy.
- HiDPI uses egui point sizing and scale factor, not hand-multiplied framebuffer pixels. Preserve at least 44-point hit regions for primary controls where layout permits.

## Workbench composition

- Header: project/experiment breadcrumb, save state, run/pause/step/reset, simulation time and status.
- Left rail: experiment library and focused object/model list.
- Main canvas: largest area, model view/diagram with pan/zoom and overlaid scale/grid.
- Right inspector: selected object parameters with unit-aware inputs, range validation and explanation.
- Bottom analysis dock: resizable plots, variable selection, legend, axes with units, measurement/provenance marker.
- Empty, invalid, running, paused, completed, and error states are designed deliberately.

## Interaction and accessibility

- Run, pause, single-step, reset, save, fit view and command palette are keyboard accessible with discoverable shortcuts.
- Every input has a visible/programmatic label; errors are adjacent and announced; selected state is conveyed by outline/icon/text in addition to color.
- Keep egui `Visuals`, spacing, typography, fonts and widget states centralized in one design-system module; no ad hoc one-off styling in scientific panels.
- Use egui/AccessKit widget info and UI smoke tests; do not claim a complete accessibility audit without assistive-technology testing.

## UX acceptance

The user can identify model, units, time, solver state and data provenance without opening a secondary dialog; controls have visible consequences; graph bounds and units are readable at 100% and scaled display; all error states recover without discarding the project.
