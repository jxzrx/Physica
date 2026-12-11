use eframe::egui;

use crate::theme;

pub fn show(ui: &mut egui::Ui) {
    theme::section_heading(ui, "Model notes");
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
