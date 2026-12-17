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
                self.last_button = format!("⬇︎ {}",self.i18n.tr("app_title"));
                self.status.clear();
                if ui.button(self.i18n.tr("menu_about")).clicked() {
                    self.status = format!(
                        "{} - v{}",
                        self.i18n.tr("about_text"),
                        env!("CARGO_PKG_VERSION")
                    );
                }
                ui.separator();
                // ---- menú preferencias -----
                ui.menu_button(self.i18n.tr("menu_preferences"), |ui| {
                    self.last_button = format!("⬇︎ {}", self.i18n.tr("menu_preferences"));
                    self.status.clear();
                    ui.menu_button(self.i18n.tr("sound_source"), |ui| {
                        if ui.button(self.i18n.tr("sound_custom")).clicked() {
                            self.sound_source = crate::ui::SoundSource::Custom;
                            self.save_sound_preferences();
                            self.status = self.i18n.tr("stat_sound_mode_changed");
                        }
                        if ui.button(self.i18n.tr("sound_system")).clicked() {
                            self.sound_source = crate::ui::SoundSource::System;
                            self.save_sound_preferences();
                            self.status = self.i18n.tr("stat_sound_mode_changed");
                        }
                    });

                    ui.menu_button(self.i18n.tr("m_sounds"), |ui| {
                        let sound_label = match self.sound_mode {
                            crate::ui::SoundMode::Off => format!("🔇 {}",
                                self.i18n.tr("sound_off")),
                            crate::ui::SoundMode::ErrorsOnly => format!("⚠️  {}",
                                self.i18n.tr("sound_errors_only")),
                            crate::ui::SoundMode::SuccessAndErrors => format!("✅⚠️  {}",
                                self.i18n.tr("sound_success_and_errors")),
                            crate::ui::SoundMode::All => format!("🔊 {}",
                                self.i18n.tr("sound_all")),
                        };
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(sound_label)
                                    .italics()
                                    .weak()
                                    .strong()
                            )
                        );
                        ui.separator();
                        if ui.button(self.i18n.tr("sound_off")).clicked() {
                            self.sound_mode = crate::ui::SoundMode::Off;
                            self.save_sound_preferences();
                            self.status = self.i18n.tr("stat_sound_mode_changed");
                        }
                        if ui.button(self.i18n.tr("sound_errors_only")).clicked() {
                            self.sound_mode = crate::ui::SoundMode::ErrorsOnly;
                            self.save_sound_preferences();
                            self.status = self.i18n.tr("stat_sound_mode_changed");
                        }
                        if ui.button(self.i18n.tr("sound_success_and_errors")).clicked() {
                            self.sound_mode = crate::ui::SoundMode::SuccessAndErrors;
                            self.save_sound_preferences();
                            self.status = self.i18n.tr("stat_sound_mode_changed");
                        }
                        if ui.button(self.i18n.tr("sound_all")).clicked() {
                            self.sound_mode = crate::ui::SoundMode::All;
                            self.save_sound_preferences();
                            self.status = self.i18n.tr("stat_sound_mode_changed");
                        }
                    });
                });
                // lenguaje
                ui.menu_button(self.i18n.tr("menu_language"), |ui| {
                    self.last_button = format!("⬇︎ {}",self.i18n.tr("menu_language"));
                    self.status.clear();
                    if ui.button(self.i18n.tr("m_spanish")).clicked() {
                        self.i18n.set_language("es");
                    }
                    if ui.button(self.i18n.tr("m_esperanto")).clicked() {
                        self.i18n.set_language("eo");
                    }
                    if ui.button(self.i18n.tr("m_english")).clicked() {
                        self.i18n.set_language("en");
                    }
                    if ui.button(self.i18n.tr("m_load_json")).clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("JSON", &["json"])
                            .pick_file()
                        {
                            self.i18n.load_custom(&path);
                        }
                    }
                });
                ui.separator();
                if ui.button(self.i18n.tr("menu_exit")).clicked() {
                    self.show_exit_dialog = true;
                }
            });
            paint_menu_underline(ui, &r.response);
            // ---- menú archivo
            let r = ui.menu_button(self.i18n.tr("menu_file"), |ui| {
                self.last_button = format!("⬇︎ {}",self.i18n.tr("menu_file"));
                self.status.clear();
                if ui.button(self.i18n.tr("m_select_file")).clicked() {
                    self.select_file();
                    self.clear_progress();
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
                            }
                        }
                    }
                });
                ui.separator();
                if ui.button(self.i18n.tr("m_import_keys")).clicked() {
                    self.import_plain_identity();
                    self.clear_progress();
                }
                if ui.add_enabled(self.can_save_identity(),
                    egui::Button::new(self.i18n.tr("m_export_keys"))
                    ).clicked() {
                    self.export_plain_identity();
                    self.clear_progress();
                }
                ui.separator();
                if ui.button(self.i18n.tr("m_import_contacts")).clicked() {
                    self.open_contacts_book();
                    self.clear_progress();
                }
                if ui.button(self.i18n.tr("m_export_contacts")).clicked() {
                    self.save_contacts_book();
                    self.clear_progress();
                }
            });
            paint_menu_underline(ui, &r.response);

            // ---- menú identidad
            let r = ui.menu_button(self.i18n.tr("menu_identity"), |ui| {
                self.last_button = format!("⬇︎ {}",self.i18n.tr("menu_identity"));
                self.status.clear();
                if ui.button(self.i18n.tr("m_generate_keys")).clicked() {
                    self.generate_identity();
                    self.status = self.i18n.tr("stat_keys_generated");
                    self.clear_progress();
                }
                if ui.add_enabled(self.can_save_identity(),
                    egui::Button::new(self.i18n.tr("m_create_my_qr")) ).clicked()
                {
                    self.my_qr_name.clear();
                    self.my_qr_email.clear();
                    self.show_create_my_qr_dialog = true;
                    self.clear_progress();
                }
                ui.separator();
                if ui.button(self.i18n.tr("m_open_encrypted_identity"))
                    .clicked()
                {
                    self.open_encrypted_identity();
                    self.clear_progress();
                }
                if ui.add_enabled(self.can_save_identity(),
                    egui::Button::new(self.i18n.tr("m_save_encrypted_identity"))
                    ).clicked()
                {
                    self.save_encrypted_identity();
                    self.clear_progress();
                }
                ui.separator();
                if ui.button(self.i18n.tr("m_close_identity")).clicked() {
                    self.clear_loaded_identity();
                    self.clear_progress();
                }
            });
            paint_menu_underline(ui, &r.response);

            // ---- menú contactos
            let r = ui.menu_button(self.i18n.tr("menu_contacts"), |ui| {
                self.last_button = format!("⬇︎ {}",self.i18n.tr("menu_contacts"));
                self.status.clear();
                if ui.button(self.i18n.tr("m_add_contact")).clicked() {
                    self.show_add_contact_dialog = true;
                    self.clear_progress();
                }
                if ui.button(self.i18n.tr("m_from_QR")).clicked() {
                    self.import_contact_from_qr();
                    self.clear_progress();
                }
                ui.separator();
                if ui.button(self.i18n.tr("m_open_contacts")).clicked() {
                    self.open_contacts_book();
                    self.clear_progress();
                }
                if ui.add_enabled(self.can_save_contacts(),
                    egui::Button::new(self.i18n.tr("m_save_contacts")) ).clicked() {
                    self.save_current_contacts();
                    self.clear_progress();
                }
                ui.separator();
                let texto_qr = if self.selected_contact != usize::MAX
                    && self.selected_contact < self.contacts.len() {
                    format!("{}: {}",
                        self.i18n.tr("m_create_contact_qr"),
                        self.contacts[self.selected_contact].name )
                } else {
                    self.i18n.tr("m_create_contact_qr")
                };
                if ui.add_enabled(self.can_save_contacts() && self.has_valid_contacts(),
                    egui::Button::new(texto_qr)).clicked() {
                    self.export_contact_qr();
                    self.clear_progress();
                }
            });
            paint_menu_underline(ui, &r.response);

            // ---- menú ver
            let r = ui.menu_button(self.i18n.tr("menu_view"), |ui| {
                self.last_button = format!("⬇︎ {}",self.i18n.tr("menu_view"));
                self.status.clear();
                ui.menu_button(self.i18n.tr("m_opction_identity"), |ui| {
                    if ui.button(self.i18n.tr("m_show_password")).clicked() {
                        let old_value = self.encrypt_identity;
                        self.encrypt_identity = !old_value;
                        if !old_value && self.encrypt_identity { //diálogo que pide clave maestra
                            self.show_password_dialog = true;
                        }
                        else if old_value && !self.encrypt_identity {
                            self.autosave_current_identity();
                        }
                    }
                    if ui.button(self.i18n.tr("m_show_private_key")).clicked() {
                        let old_value = self.show_private_key;
                        self.show_private_key = !old_value;
                    }
                    ui.separator();
                    if ui.button(self.i18n.tr("m_encryption_key")).clicked() {
                        self.show_signing_keys = false;
                    }
                    if ui.button(self.i18n.tr("m_signing_key")).clicked() {
                        self.show_signing_keys = true;
                    }  
                });
                ui.menu_button(self.i18n.tr("m_option_recipient"), |ui| {
                    if ui.button(self.i18n.tr("m_encryption_key")).clicked() {
                        self.show_contact_signing = false;
                    }
                    if ui.button(self.i18n.tr("m_signing_key")).clicked() {
                        self.show_contact_signing = true;
                    }  
                });
            });
            paint_menu_underline(ui, &r.response);

            // ---- menú cifrar
            let r = ui.menu_button(self.i18n.tr("menu_encrypt"), |ui| {
                self.last_button = format!("⬇︎ {}",self.i18n.tr("menu_encrypt"));
                self.status.clear();
                ui.menu_button(self.i18n.tr("m_opction_encrypt"), |ui| {
                    let passphrase_toggled = ui
                        .checkbox(&mut self.passphrase_mode, self.i18n.tr("passphrase_mode"))
                        .changed();
                    if passphrase_toggled { self.passphrase_mm_mr(); }
                    
                    ui.checkbox(&mut self.ascii_armor, self.i18n.tr("ascii_armor"));
                });
                ui.separator();
                ui.menu_button(self.i18n.tr("m_actions"), |ui| {
                    if ui.add_enabled(
                        self.can_encrypt_action(),
                        egui::Button::new(self.i18n.tr("b_encrypt")),
                    ).clicked(){
                        self.do_encrypt();
                        self.clear_progress();
                    }
                    if ui.add_enabled(
                        self.can_decrypt_action(),
                        egui::Button::new(self.i18n.tr("b_decrypt")),
                    ).clicked(){
                        self.do_decrypt();
                        self.clear_progress();
                    }
                    ui.separator();
                    if ui.add_enabled(
                        self.can_encrypt_and_sign_action(),
                        egui::Button::new(self.i18n.tr("b_encrypt_and_sign")),
                    ).clicked(){
                        self.do_encrypt_and_sign();
                        self.clear_progress();
                    }
                    if ui.add_enabled(
                        self.can_sign_only_action(),
                        egui::Button::new(self.i18n.tr("b_sign_only")),
                    ).clicked(){
                        self.do_sign_only();
                        self.clear_progress();
                    }
                    ui.separator();
                    if ui.add_enabled(
                        self.can_verify_action(),
                        egui::Button::new(self.i18n.tr("b_verify_signature")),
                    ).clicked(){
                        self.do_verify();
                        self.clear_progress();
                    }
                    if ui.add_enabled(
                        self.can_find_signing_contact_action(),
                        egui::Button::new(self.i18n.tr("b_find_signing_contact")),
                    ).clicked(){
                        self.do_find_signing_contact();
                        self.clear_progress();
                    }
                });
            });
            paint_menu_underline(ui, &r.response);

 
            // ---- menú ayuda -----
            let r = ui.menu_button(self.i18n.tr("menu_help"), |ui| {
                self.last_button = format!("⬇︎ {}",self.i18n.tr("menu_help"));
                self.status.clear();
                let txt_manual = format!("📖 {}", self.i18n.tr("menu_manual"));
                if ui.button(txt_manual).clicked() {
                    self.open_user_manual();
                }
                ui.separator();
                let txt_license = format!("📜 {}", self.i18n.tr("menu_license"));
                if ui.button(txt_license).clicked() {
                    self.open_license();
                }
                let txt_code = format!("🌐 {}", self.i18n.tr("menu_source_code"));
                if ui.button(txt_code).clicked() {
                    self.open_url("https://github.com/onematic/Age-GUI");
                }
            });
            paint_menu_underline(ui, &r.response);
        });
    }

    pub fn open_url(&self, url: &str) {
        if cfg!(target_os = "macos") {
            let _ = std::process::Command::new("open")
                .arg(url)
                .spawn();
        } else if cfg!(target_os = "windows") {
            let _ = std::process::Command::new("cmd")
                .args(["/C", "start", url])
                .spawn();
        } else {
            let _ = std::process::Command::new("xdg-open")
                .arg(url)
                .spawn();
        }
    }

}

