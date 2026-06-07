mod annotation;
mod app;
mod config;
mod error;
mod i18n;
mod ocr;
mod pdf;
mod state;
mod text;
mod ui;

fn main() -> anyhow::Result<()> {
    env_logger::init();

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("PDF Editor")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([800.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "PDF Editor",
        native_options,
        Box::new(|cc| Ok(Box::new(app::PdfEditorApp::new(cc)))),
    )
    .map_err(|e| anyhow::anyhow!("Error al iniciar la app: {e}"))?;

    Ok(())
}
