use super::Dialog;

/// Help ▸ About: the program, its version and what it is based on. COFI: the original's
/// contributor, model and project-link tabs describe another project's team, so they are not shown.
pub(super) fn about(ui: &mut egui::Ui, d: &mut Dialog) {
    d.tab = "About".to_string();
    ui.heading(crate::channel::name());
    ui.label(format!("Versión {}", crate::channel::version()));
    ui.add_space(4.0);
    ui.label("Hoja de cálculo de la suite de oficina de COFI Telecomunicaciones.");
    ui.add_space(4.0);
    ui.label("Basado en GridCraft, software libre del equipo ArtCraft y sus colaboradores (licencia MIT o Apache-2.0).");
}
