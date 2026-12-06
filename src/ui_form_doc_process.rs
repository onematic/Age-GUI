use crate::ui::AgeGui;
use crate::ui_file_ops::FileCommand;
use eframe::egui;
//use crate::crypto;
// use crate::ui::zumbido;

impl AgeGui {
    pub(crate) fn draw_doc_process_section(&mut self, ui: &mut egui::Ui) {
        /*
        ─────────────────────────────────────────────
                        DOCUMENTO
        ─────────────────────────────────────────────
        */
        let doc_process_frame = egui::Frame {
            fill: egui::Color32::from_rgb(255, 255, 255),
            stroke: egui::Stroke::new(1.0, egui::Color32::from_rgb(220, 220, 220)),
            inner_margin: egui::Margin::symmetric(12, 8),
            outer_margin: egui::Margin::same(6),
            ..Default::default()
        };
        doc_process_frame.show(ui, |ui| {
            //marco para el cocumento a procesar
            ui.set_min_width(ui.available_width());
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                // cabecera de la sección para el documento a procesar
                ui.label(
                    egui::RichText::new(format!("      {}", self.i18n.tr("document_section")))
                        .heading()
                        .strong()
                        .color(egui::Color32::BLACK)
                        .size(16.0),
                );
                ui.label("   ");
                ui.label(
                    egui::RichText::new(self.i18n.tr("encryted_with_recipiente"))
                        .italics()
                        .color(egui::Color32::from_rgb(20, 80, 140)),
                );
                ui.label(
                    egui::RichText::new(self.i18n.tr("decryted_with_Primary_identity"))
                        .italics()
                        .color(egui::Color32::from_rgb(220, 80, 80)),
                );
            });
            ui.add(egui::Separator::default().spacing(1.0).shrink(20.0));
            ui.add_space(4.0);

            // Área de drop más visible y ancha
            let hovering = ui.ctx().input(|i| !i.raw.hovered_files.is_empty());
            let drop_bg = if hovering {
                egui::Color32::from_rgb(200, 230, 255)
            } else {
                egui::Color32::from_rgb(245, 245, 245)
            };
            let drop_stroke = if hovering {
                egui::Stroke::new(2.0, egui::Color32::from_rgb(0, 120, 215))
            } else {
                egui::Stroke::new(1.0, egui::Color32::GRAY)
            };
            ui.add_space(4.0);
            let available_width = ui.available_width();
            egui::Frame::new()
                .fill(drop_bg)
                .stroke(drop_stroke)
                .inner_margin(egui::Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.set_min_width(available_width - 24.0);
                    ui.horizontal(|ui| {
                        let hint = if hovering {
                            self.i18n.tr("drop_to_select")
                        } else {
                            self.i18n.tr("drop_hint")
                        };
                        ui.label(format!("📥 {}", hint));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .button(format!("📂 {}", self.i18n.tr("b_select_file")))
                                .clicked()
                            {
                                self.select_file();
                            }
                        });
                    });
                });
            let selection_text = self.selection_label();
            ui.horizontal(|ui| {
                // el nombre del documento a tratar
                ui.label(format!("  {}: ", self.i18n.tr("selection")));
                ui.colored_label(egui::Color32::from_rgb(4, 105, 173), selection_text);
            });
            ui.horizontal(|ui| {
                let passphrase_toggled = ui
                    .checkbox(&mut self.passphrase_mode, self.i18n.tr("passphrase_mode"))
                    .changed();
                if passphrase_toggled { 
                    if self.passphrase_mode {
                        self.drop_recipients_for_passphrase();
                    } else {
                        self.status.clear();
                    }
                    self.recipient_public_key.clear();
                    self.recipient_signing_public_key.clear();
                }
                if self.passphrase_mode {
                    let hint = self.i18n.tr("file_passphrase_hint");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.file_passphrase)
                            .password(true)
                            .desired_width(260.0)
                            .hint_text(hint),
                    );
                }
                ui.label("  ");
                ui.checkbox(&mut self.ascii_armor, self.i18n.tr("ascii_armor"));
            });

            ui.horizontal(|ui| {
                //   inicio de comandos para cifrar y descifrar
                if ui
                    .add_enabled(
                        self.can_encrypt(),
                        egui::Button::new(format!("🔒 {}", self.i18n.tr("encrypt")))
                            .fill(egui::Color32::from_rgb(226, 240, 254)),
                    )
                    .clicked()
                {
                    self.execute_file_command(FileCommand::Encrypt);
                }
                if ui
                    .add_enabled(
                        self.can_encrypt() && !self.signing_private_key.as_str().is_empty(),
                        egui::Button::new(format!("✍️ {}", self.i18n.tr("encrypt_and_sign")))
                            .fill(egui::Color32::from_rgb(254, 242, 233)),
                    )
                    .clicked()
                {
                    self.execute_file_command(FileCommand::EncryptAndSign);
                }
                if ui
                    .add_enabled(
                        self.can_decrypt(),
                        egui::Button::new(format!("🔓 {}", self.i18n.tr("decrypt")))
                            .fill(egui::Color32::from_rgb(255, 230, 230)),
                    )
                    .clicked()
                {
                    self.execute_file_command(FileCommand::Decrypt);
                }
                if ui
                    .add_enabled(
                        self.progress.is_none()
                            && !self.selected_file.is_empty()
                            && !self.signing_private_key.as_str().is_empty(),
                        egui::Button::new(format!("✒️ {}", self.i18n.tr("sign_only")))
                            .fill(egui::Color32::from_rgb(245, 245, 220)),
                    )
                    .clicked()
                {
                    self.execute_file_command(FileCommand::SignOnly);
                }
                if ui
                    .add_enabled(
                        self.progress.is_none()
                            && !self.selected_file.is_empty()
                            && (!self.recipient_signing_public_key.is_empty()
                                || !self.signing_public_key.is_empty()),
                        egui::Button::new(format!("✅ {}", self.i18n.tr("verify_signature")))
                            .fill(egui::Color32::from_rgb(255, 255, 255)),
                    )
                    .clicked()
                {
                    self.execute_file_command(FileCommand::Verify);
                }
                let can_verify = !self.selected_file.is_empty()
                    && (!self.recipient_signing_public_key.is_empty()
                        || !self.signing_public_key.is_empty());
                if ui
                    .add_enabled(
                        can_verify,
                        egui::Button::new(self.i18n.tr("b_find_signing_contact"))
                            .fill(egui::Color32::from_rgb(255, 255, 255)),
                    )
                    .clicked()
                {
                    self.find_signing_contact();
                }
            }); // final de comandos para cifrar y descifrar
        }); // final del marco de documento a tratar        
    }

    /// age -p no lleva destinatarios. Un contacto pasa a modo manual;
    /// la selección múltiple queda en 0.
    fn drop_recipients_for_passphrase(&mut self) {
        if self.multiple_recipients {
            self.selected_recipient_indices.clear();
            self.update_multi_status();
            self.last_button.clear();
            self.multiple_recipients =false;
            self.manual_mode_auto();
        } else if self.selected_contact != usize::MAX && self.selected_contact < self.contacts.len()
        {
            self.manual_mode_auto();
        } 
         self.status = self.i18n.tr("stat_passphrase_mode");
    }
    
    pub fn manual_mode_auto(&mut self) {
        if self.selected_contact != usize::MAX && self.selected_contact < self.contacts.len()
        {
            self.selected_contact = usize::MAX;
            self.selected_recipient_name.clear();
            self.selected_recipient_email.clear();
            self.recipient_public_key.clear();
            self.recipient_signing_public_key.clear();
            self.last_button.clear();
        }
    }
}
