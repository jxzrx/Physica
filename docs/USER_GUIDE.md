# Physica workbench

Launch with `cargo run -p physica-ui --locked -j 2` or the built `physica-ui`
binary. The current workbench opens a nonlinear simple pendulum released from
rest. All displayed and exported data are simulated.

## Run and inspect

Edit length (m), bob mass (kg), gravity (m/s²), initial angle (rad), or fixed
timestep (s), then apply the configuration. Applying starts a new paused run
and clears the old run's recorded observations. Save or export results first if
you need them. The mass changes energies but cancels out of the ideal pendulum's
angular acceleration.

RUN/PAUSE or Space controls the worker. STEP or Right Arrow advances one
numerical tick. RESET returns to the authored initial conditions. A completed
or failed run must be reset before starting again. Numerical time uses the
chosen timestep; its speed relative to wall-clock time is not an accuracy claim.

Drag the world view to pan; scroll to zoom around the pointer. Fit view centers
the pivot and fits the full swing, including long pendulums such as 100 m. The
fitted view adapts to window and panel resizing. Applying or opening a changed
length fits it automatically; manual pan/zoom otherwise remains in place until
you choose Fit view. The angle and energy graphs use separate axes and units. Their
bounded previews can skip worker samples. Select angle or angular velocity and
total, kinetic or potential energy in the plot controls. The optional small-angle
overlay compares the nonlinear numerical angle with the analytical linearized
approximation for release from rest. Differences include approximation and phase
drift; they are not an estimate of solver error. NOTES explains the equations and
assumptions, including RK4's lack of exact energy conservation. Narrow windows
show notes in a separate window to leave space for the scene.

## Projects and results

SAVE/Ctrl+S stores a versioned `.physica` JSON project. OPEN/Ctrl+O validates a
project before applying it. Projects store authored parameters and solver
configuration; they do not resume the instantaneous physical state or preserve
the run history.

CSV exports every currently retained sample from the worker, including the
initial sample, regardless of how many points the preview displayed. Exporting
while running captures the recorded prefix at the time the worker processes
the request. CSV rows contain time, variable ID, canonical SI value, unit,
seven-base dimension exponents, simulated provenance, model/solver versions,
timestep, build version and parameter JSON. Quoted fields follow standard CSV
escaping. Import numerical columns as numbers in a spreadsheet or analysis tool.

The runtime stops before silently discarding scientific samples: one run is
limited to 100000 observations and a 64 MiB accounted observation payload.
Export has a separate 256 MiB encoding limit. These are data limits, not a bound
on total process memory. Export and reset before beginning another long run.

The available scientific checks cover named cases and finite horizons. Compare
results at successively smaller timesteps for a new parameter regime. Values
that produce a numerical range error require rescaling or a different method;
there is no claim of arbitrary-precision calculation or universal solver accuracy.
