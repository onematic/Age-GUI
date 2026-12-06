use crate::ui::AgeGui;
use eframe::egui;

fn paint_menu_underline(ui: &egui::Ui, resp: &egui::Response) {
    // En egui 0.37 is_popup_open es privado; usamos hovered/clicked como indicador
    if resp.hovered() || resp.clicked() {
        let y = resp.rect.bottom() - 1.0;
        ui.painter().hline(
            resp.rect.x_range(),
            y,
            egui::Stroke::new(2.0, egui::Color32::from_rgb(0x00, 0x90, 0x00)),
        );
    }
}

impl AgeGui {
    pub(crate) fn draw_menu(&mut self, ui: &mut egui::Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            let r = ui.menu_button(self.i18n.tr("app_title"), |ui| {
                ui.menu_button(self.i18n.tr("menu_language"), |ui| {
                    if ui.button(self.i18n.tr("m_spanish")).clicked() {
                        self.i18n.set_language("es");
                        self.clear_progress();
                        ui.close();
                    }
                    if ui.button(self.i18n.tr("m_esperanto")).clicked() {
                        self.i18n.set_language("eo");
                        self.clear_progress();
                        ui.close();
                    }
                    if ui.button(self.i18n.tr("m_english")).clicked() {
                        self.i18n.set_language("en");
                        self.clear_progress();
                        ui.close();
                    }
                    if ui.button(self.i18n.tr("m_load_json")).clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("JSON", &["json"])
                            .pick_file()
                        {
                            self.i18n.load_custom(&path);
                        }
                        self.clear_progress();
                        ui.close();
                    }
                });
                ui.separator();
                if ui.button(self.i18n.tr("menu_exit")).clicked() {
                    self.show_exit_dialog = true;
                    ui.close();
                }
            });
            paint_menu_underline(ui, &r.response);
            // ---- menú archivo
            let r = ui.menu_button(self.i18n.tr("menu_file"), |ui| {
                if ui.button(self.i18n.tr("m_select_file")).clicked() {
                    self.select_file();
                    self.clear_progress();
                    ui.close();
                }
                ui.menu_button(self.i18n.tr("m_recent_files"), |ui| {
                    if self.recent_files.is_empty() {
                        ui.label("—");
                    } else {
                        for path in self.recent_files.clone() {
                            if ui.button(&path).clicked() {
                                if std::path::Path::new(&path).exists() {
                                    self.set_input_files(vec![std::path::PathBuf::from(&path)]);
                                }
                                ui.close();
                            }
                        }
                    }
                });
                ui.separator();
                if ui.button(self.i18n.tr("m_import_keys")).clicked() {
                    self.import_plain_identity();
                    self.clear_progress();
                    ui.close();
                }
                if ui.button(self.i18n.tr("m_export_keys")).clicked() {
                    self.export_plain_identity();
                    self.clear_progress();
                    ui.close();
                }
                ui.separator();
                if ui.button(self.i18n.tr("m_import_contacts")).clicked() {
                    self.open_contacts_book();
                    self.clear_progress();
                    ui.close();
                }
                if ui.button(self.i18n.tr("m_export_contacts")).clicked() {
                    self.save_contacts_book();
                    self.clear_progress();
                    ui.close();
                }
            });
            paint_menu_underline(ui, &r.response);
            // ---- menú identidad
            let r = ui.menu_button(self.i18n.tr("menu_identity"), |ui| {
                if ui.button(self.i18n.tr("m_generate_keys")).clicked() {
                    self.generate_identity();
                    self.clear_progress();
                    ui.close();
                }
                if ui
                    .button(self.i18n.tr("m_open_encrypted_identity"))
                    .clicked()
                {
                    self.open_encrypted_identity();
                    self.clear_progress();
                    ui.close();
                }
                if ui
                    .button(self.i18n.tr("m_save_encrypted_identity"))
                    .clicked()
                {
                    self.save_encrypted_identity();
                    self.clear_progress();
                    ui.close();
                }
                if ui.button(self.i18n.tr("m_close_identity")).clicked() {
                    self.clear_loaded_identity();
                    self.clear_progress();
                    ui.close();
                }
            });
            paint_menu_underline(ui, &r.response);
            // ---- menú contactos
            let r = ui.menu_button(self.i18n.tr("menu_contacts"), |ui| {
                if ui.button(self.i18n.tr("m_add_contact")).clicked() {
                    self.show_add_contact_dialog = true;
                    self.clear_progress();
                    ui.close();
                }
                if ui.button(self.i18n.tr("m_open_contacts")).clicked() {
                    self.open_contacts_book();
                    self.clear_progress();
                    ui.close();
                }
                if ui.button(self.i18n.tr("m_save_contacts")).clicked() {
                    self.save_current_contacts();
                    self.clear_progress();
                    ui.close();
                }
            });
            paint_menu_underline(ui, &r.response);
            // ---- menú ayuda ===>>> por ahora vacío
            let r = ui.menu_button(self.i18n.tr("menu_help"), |ui| {
                if ui.button(self.i18n.tr("menu_manual")).clicked() {
                    self.open_user_manual();
                    ui.close();
                }
                ui.separator();
                if ui.button(self.i18n.tr("menu_about")).clicked() {
                    self.status = format!(
                        "{} - v{}",
                        self.i18n.tr("about_text"),
                        env!("CARGO_PKG_VERSION")
                    );
                    self.clear_progress();
                    ui.close();
                }
            });
            paint_menu_underline(ui, &r.response);
        });
    }
}
