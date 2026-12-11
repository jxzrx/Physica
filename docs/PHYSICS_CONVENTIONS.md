# Physics conventions

- SI is the user-facing and persistence convention; stored canonical parameter values are f64 SI unless precision loss or a specialized model is explicitly documented. Angles are radians.
- Seven SI base dimensions are represented in order `(length, mass, time, current, temperature, amount, luminous_intensity)`. Unit display strings are not a substitute for the machine-readable dimension.
- Time is increasing in seconds. Every model names its independent variables and initial-time convention.
- In 2D, use a right-handed Cartesian scene coordinate frame, +x right, +y up; in 3D, right-handed +x right, +y up, +z toward the observer/viewer is the initial rendering convention. Physics models explicitly declare coordinate dimension and basis; no implicit screen-coordinate inversion.
- Vectors are column vectors; matrices multiply on the left. Rotations are active right-handed rotations. Any transform crossing to WGPU must document the handedness/depth conversion; WGPU depth clip is `[0,1]`.
- Generalized coordinate `q` and canonical momentum `p` are distinct; do not identify `p=m v` outside the assumptions where it holds.
- Newtonian mechanics uses inertial frames unless model metadata says otherwise. Forces are applied with signs written in model documentation; positive displacement/angle conventions are diagrammed in the experiment.
- SI constants require source and release value (e.g. CODATA year); “exact” versus experimentally measured is recorded. Defaults are instructional values, not claims of authoritative measurement.
- Quantities carry dimension and unit metadata through observations and graph axes. Dimension mismatch is an error. Non-finite values are errors and never valid data points.
- Every method lists assumptions: smoothness, separability, stiffness, boundary conditions, collisions/events, noise distribution, and valid parameter range.
- Generated readings, randomized initial conditions, virtual instruments and model predictions carry a `simulated` provenance marker. Measured external data is not silently mixed with generated data.
