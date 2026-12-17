use crate::ui::AgeGui;
use eframe::egui;

impl AgeGui {
    pub(crate) fn draw_status_bar(&mut self, ui: &mut egui::Ui) {
        let status_frame = egui::Frame {
            fill: egui::Color32::from_rgb(236, 236, 236),
            stroke: egui::Stroke::new(1.0, egui::Color32::from_rgb(150, 150, 150)),
            corner_radius: egui::CornerRadius::same(8),
            inner_margin: egui::Margin {left: 10, right: 10, top: 3, bottom: 3,}, 
            //egui::Margin::symmetric(10, 3),
            outer_margin: egui::Margin {left: 6, right: 8, top: 2, bottom: 8,},
            //egui::Margin::same(10),
            ..Default::default()
        };
        status_frame.show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(if self.last_button.is_empty() {
                        "—".to_string()
                    } else {
                        format!("{} {}", self.i18n.tr("status_button"), self.last_button)
                    })
                    .size(13.0)
                    .color(egui::Color32::from_rgb(40, 40, 40)),
                );
                ui.separator();
                ui.label(
                    egui::RichText::new(&self.status)
                        .size(13.0)
                        .color(egui::Color32::from_rgb(20, 80, 140)),
                );
                let reveal_owners = [
                    self.i18n.tr("encrypt"),
                    self.i18n.tr("decrypt"),
                    self.i18n.tr("encrypt_and_sign"),
                    self.i18n.tr("sign_only"),
                ];
                let has_output = self.last_output_path.as_ref().is_some_and(|p| !p.is_empty());
                let show_reveal = has_output && reveal_owners.iter().any(|owner| owner == &self.last_button);
                if show_reveal && ui.button(self.i18n.tr("b_reveal_folder")).clicked()
                {
                    if let Some(path) = self.last_output_path.clone() {
                        reveal_in_folder(&path);
                    }
                }

                // Barra de progreso y botón de cancelar
                if let Some(p) = self.progress {
                    ui.separator();
                    ui.add(
                        egui::ProgressBar::new(p)
                            .show_percentage()
                            .desired_width(140.0),
                    );
                    if ui.button(self.i18n.tr("b_cancel")).clicked() {
                        self.request_cancel();
                        self.status = self.i18n.tr("stat_cancelling");
                    }
                }
            });
        });
    }
}

fn reveal_in_folder(path: &str) {
    let file = std::path::Path::new(path);
    let dir = file
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(file);
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("explorer").arg(dir).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(dir).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
}
