use eframe::egui;

use crate::theme;

pub fn show(ui: &mut egui::Ui, oscillator: bool) {
    theme::section_heading(ui, "Model notes");
    if oscillator {
        oscillator_notes(ui);
        return;
    }
    ui.label(egui::RichText::new("Nonlinear simple pendulum").strong());
    ui.label("An ideal point-mass bob is attached to a massless, inextensible rod in a uniform gravitational field.");
    ui.add_space(4.0);
    ui.monospace("dθ/dt = ω");
    ui.monospace("dω/dt = −(g/L) sin(θ)");
    ui.monospace("small angle: θlin(t) = θ₀ cos(√(g/L) t)");
    theme::muted(
        ui,
        "The optional plot overlay is the analytical linearized approximation for release from rest. Its difference from the nonlinear trajectory includes model approximation and phase drift; it is not a solver error estimate.",
    );
    ui.add_space(4.0);
    theme::muted(
        ui,
        "θ is measured in radians from the downward vertical; positive is counterclockwise.",
    );
    theme::muted(
        ui,
        "The fixed-step RK4 run is a numerical simulation. It is not a symplectic method and does not exactly conserve energy.",
    );
    ui.add_space(4.0);
    ui.collapsing("Period references", |ui| {
        ui.monospace("small angle: T₀ = 2π √(L/g)");
        ui.monospace("finite angle: T = 4 √(L/g) K(sin(|θ₀|/2))");
        theme::muted(ui, "K is the complete elliptic integral of the first kind; the finite-amplitude expression applies below the separatrix.");
    });
}

fn oscillator_notes(ui: &mut egui::Ui) {
    ui.label(egui::RichText::new("Spring oscillator · simulated").strong());
    ui.label("A point mass on a horizontal rail, with a massless Hooke spring, linear viscous damper and prescribed external drive. The drawing is schematic.");
    ui.monospace("dx/dt = v");
    ui.monospace("m dv/dt = F₀ cos(Ωt) − cv − kx");
    theme::muted(
        ui,
        "x is positive right from the unforced equilibrium (m). The restoring force is −kx; damping opposes velocity. The cosine drive starts at +F₀ at t = 0. Ω is angular frequency in rad/s, not Hz. Ω = 0 gives constant force; F₀ = 0 disables driving.",
    );
    ui.collapsing("Templates and damping", |ui| {
        ui.label("Harmonic: no damping or drive. Damped: c = 0.8 N*s/m. Driven: c = 0.8 N*s/m, F₀ = 0.8 N, Ω = 4 rad/s, initially at rest at equilibrium.");
        ui.label("With m = 1 kg and k = 16 N/m, try c = 8 N*s/m for critical damping or c = 10 N*s/m for overdamping. Apply starts a fresh run. Arbitrary initial velocity can produce a crossing or initial motion away from equilibrium.");
        ui.label("Driven response includes a transient. A finite-time peak is not automatically a steady amplitude; displacement resonance and peak mean absorbed power need not occur at the same frequency.");
    });
    ui.collapsing("Energy and power", |ui| {
        ui.monospace("E = K + U · joules (J)");
        ui.monospace("dE/dt = Pdrive − Pdiss · watts (W)");
        ui.monospace("E(t) − E(0) = ∫Pdrive dt − ∫Pdiss dt");
        ui.label("Mechanical energy includes the mass and spring; actuator energy and dissipated heat are excluded. Potential zero is the unforced equilibrium, also with constant forcing. Drive power can have either sign; dissipated power is nonnegative. Power is an instantaneous rate, not cumulative work.");
        theme::muted(ui, "The preview only reads published observations. Work integrals require full recordings with a declared integration origin and quadrature error.");
    });
    theme::muted(
        ui,
        "Fixed-step RK4 does not exactly conserve energy and is not symplectic. Strong damping or rapid driving may require smaller timesteps. Refine the timestep for the chosen horizon; finite inputs alone do not certify accuracy.",
    );
    theme::muted(
        ui,
        "Assumptions: one translational degree of freedom, constant coefficients, horizontal support cancelling weight, no collisions/stops, dry friction, spring mass, nonlinear elasticity or actuator back reaction. Educational input bounds do not establish real material limits.",
    );
    ui.collapsing("Sources", |ui| {
        ui.hyperlink_to("OpenStax · University Physics, §§15.1, 15.5", "https://openstax.org/books/university-physics-volume-1/pages/15-5-damped-oscillations");
        ui.hyperlink_to("Douglas Cline · Linear oscillators, §§3.5–3.6", "https://phys.libretexts.org/Bookshelves/Classical_Mechanics/Variational_Principles_in_Classical_Mechanics_(Cline)/03%3A_Linear_Oscillators/3.06%3A_Sinusoidally-driven_linearly-damped_linear_oscillator");
    });
}
