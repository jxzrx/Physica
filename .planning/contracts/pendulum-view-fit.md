# Pendulum view fit — approved by Agent 00

User reproduction: applying length L=100 m leaves the bob outside the canvas; Fit view cannot recover because the camera is clamped to at least 8 points/m. Returning to a shorter length can leave an unusably small scene. Resolve this before SLICE-04 acceptance.

- Task VIEW-FIT-01, Agent06 owns only `crates/physica-ui/src/scene_view.rs` and `.planning/reports/pendulum-view-fit.md`.
- Fit the full swing within the current canvas with space for glyphs. Permit scale below 8 points/m; finite checks must remain. Refit automatically on an accepted length change or first valid scene. Refit when the canvas changes size while the view is fitted. A drag/zoom switches to manual view; ordinary ticks/reset with the same length must preserve that view. Fit view returns to automatic fitting.
- No physical model/runtime/parameter changes. No new dependencies. Keep metre axes, bounded previews and malformed-snapshot handling.
- Regression tests must render actual SceneView frames at narrow/wide sizes, apply a 1→100→0.5 m length sequence via runtime configuration, check pivot/bob/full-circle containment with glyph margin, window resize fitting, manual view preservation and Fit restoration. Test sufficiently large loaded lengths without arbitrary lower camera clamps. Test zoom anchoring at the new scale.
- Only Agent00 runs Cargo, serialized. Independent Agent14 reviews the final patch; source inspection is distinct from actual GUI execution.
