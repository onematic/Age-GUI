mod crypto;
mod i18n;
mod keys;
mod ui;
mod ui_contacts;
mod ui_dialogs;
mod ui_file_ops;
mod ui_find_signer;
mod ui_form_doc_process;
mod ui_form_identity;
mod ui_form_menu;
mod ui_form_recipients;
mod ui_form_status;
mod ui_helpers;
mod ui_identity;

use ui::AgeGui;

fn main() -> eframe::Result<()> {
    let icon = load_icon();

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([720.0, 885.0])
        .with_min_inner_size([400.0, 600.0])
        .with_resizable(true);

    if let Some(icon) = icon {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        persist_window: true,
        ..Default::default()
    };

    eframe::run_native(
        "Age GUI",
        options,
        Box::new(|_| Ok(Box::new(AgeGui::default()))),
    )
}

fn load_icon() -> Option<egui::IconData> {
    let path = "assets/icon-256.png";
    let img = image::open(path).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width: w,
        height: h,
    })
}
