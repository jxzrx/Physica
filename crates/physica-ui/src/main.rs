mod app;
mod catalog;
mod education_panel;
mod plot_panel;
mod scene_view;
mod theme;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Physica · Scientific Workbench")
            .with_inner_size([1420.0, 920.0])
            .with_min_inner_size([980.0, 680.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Physica",
        options,
        Box::new(|creation_context| Ok(Box::new(app::PhysicaApp::new(creation_context)))),
    )
}
