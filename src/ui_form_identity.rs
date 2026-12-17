use crate::ui::SoundKind;
use crate::keys::{AgePrivateKey, SigningPrivateKey};
use crate::ui::AgeGui;
use eframe::egui;
use crate::crypto;


impl AgeGui {
    pub(crate) fn draw_identity_section(&mut self, ui: &mut egui::Ui ) 
    {
        /*
        ─────────────────────────────────────────────
                IDENTIDAD EMISORA/RECEPTORA
        ─────────────────────────────────────────────
        */
        let identity_frame = egui::Frame {
            fill: egui::Color32::from_rgb(255, 255, 255),
            stroke: egui::Stroke::new(1.0, egui::Color32::from_rgb(220, 220, 220)),
            inner_margin: egui::Margin::symmetric(12, 8),
            outer_margin: egui::Margin::same(6),
            ..Default::default()
        };
        identity_frame.show(ui, |ui| 
        { //inicio del marco para sección identidad principal
            ui.set_min_width(ui.available_width());
            ui.add_space(8.0);
            ui.horizontal(|ui| { // fila para la cabecera de la sección de identidad
                ui.label(format!("{}"," ".repeat(6)));
                ui.label(egui::RichText::new(self.i18n.tr("identity_section"))
                    .heading()
                    .strong()
                    .color(egui::Color32::BLACK)
                    .size(16.0) );
                ui.label(format!("{}"," ".repeat(24)));
                ui.label(self.i18n.tr("view_keys"));
                ui.radio_value(&mut self.show_signing_keys, false, 
                    self.i18n.tr("encryption_key"));
                ui.radio_value(&mut self.show_signing_keys, true, 
                    self.i18n.tr("signing_key"));
            });
            ui.add(egui::Separator::default().spacing(1.0).shrink(20.0));
            ui.scope(|ui| {// inicio del contexto temporal para tunear el checkbox identiti.agekey
                // Tamaño de la caja y del checkmark
                ui.style_mut().spacing.icon_width = 18.0;
                ui.style_mut().spacing.icon_width_inner = 12.0;
                ui.style_mut().spacing.icon_spacing = 8.0;
                // Colores (opcional)
                let visuals = ui.visuals_mut();
                visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(87,146,227);//120, 120, 255);
                visuals.widgets.inactive.bg_stroke = egui::Stroke::new(0.5, egui::Color32::from_rgb(90, 255, 90));
                visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(255, 200, 145);
                visuals.widgets.active.bg_fill = egui::Color32::from_rgb(30, 100, 180);
                // Color del checkmark (usa el fg_stroke del estado)
                visuals.widgets.inactive.fg_stroke = egui::Stroke::new(2.0, egui::Color32::WHITE);
                visuals.widgets.hovered.fg_stroke = egui::Stroke::new(2.0, egui::Color32::BLACK);
                visuals.widgets.active.fg_stroke = egui::Stroke::new(2.0, egui::Color32::WHITE);
                // Color del texto
                ui.visuals_mut().override_text_color = Some(egui::Color32::from_rgb(70,110,170));

                // Ahora el checkbox y una ventana modal para recibir la contraseña maestra
                let old_value = self.encrypt_identity;
                ui.checkbox( &mut self.encrypt_identity, self.i18n.tr("encrypt_identity_checkbox"));
                if !old_value && self.encrypt_identity 
                { //diálogo que pide clave maestra
                    self.show_password_dialog = true;
                }
                else if old_value && !self.encrypt_identity
                {
                    self.autosave_current_identity();
                }
            } );// final del contexto temporal para tunear el checkbox identiti.agekey

            ui.horizontal(|ui| // fila para comandos de claves del emisor
            { // ----- Generar, importar y exportar (en texto plano) -----
                if ui.button(self.i18n.tr("b_generate_keys")).clicked()
                {// Generar claves seguras aleatorias para ENTIDAD EMISORA
                    self.last_button = self.i18n.tr("b_generate_keys");
                    self.status = self.i18n.tr("stat_keys_generated");
                    self.generate_identity();// si hay error cambiará el status
                }
                //ui.label(format!("{}"," ".repeat(14)));
                if ui.button(self.i18n.tr("b_import_keys")).clicked()
                {// Cargar claves de la ENTIDAD EMISORA desde un archivo plano (sin cifrar)
                    self.last_button = self.i18n.tr("b_import_keys");
                    self.status = self.i18n.tr("stat_keys_loaded");
                    self.import_plain_identity();// si hay error cambiará el status
                }
                if ui.add_enabled(self.can_save_identity(),
                    egui::Button::new(self.i18n.tr("b_export_keys"))
                    ).clicked()
                {// Exportar claves de la ENTIDAD EMISORA a archivo plano (sin cifrar)
                    self.last_button = self.i18n.tr("b_export_keys");
                    self.status = self.i18n.tr("stat_keys_exported");
                    self.play_sound_kind(SoundKind::Error);
                    self.export_plain_identity();
                }
                if ui.add_enabled(self.can_save_identity(),
                    egui::Button::new(self.i18n.tr("b_create_my_qr")) ).clicked()
                {
                    self.last_button = self.i18n.tr("b_create_my_qr");
                    self.status = self.i18n.tr("stat_create_my_qr_start");
                    self.my_qr_name.clear();
                    self.my_qr_email.clear();
                    self.show_create_my_qr_dialog = true;
                }
            } );// final de la fila de comandos para claves del emisor
            ui.add_space(6.0);
            // Advertencia si la pareja de claves de cifrado no es coherente
            if !self.public_key.is_empty() && !self.private_key.as_str().is_empty() {
                if !crypto::key_pair_matches(&self.public_key, self.private_key.as_str()) {
                    ui.horizontal(|ui| {
                        ui.colored_label(egui::Color32::RED, 
                            self.i18n.tr("warn_key_pair_mismatch"));
                    });
                    ui.add_space(4.0);
                }
            }

            ui.horizontal(|ui| 
            { // mi clave pública
                ui.label(self.i18n.tr("my_public_key"));
                ui.label(" ");
                if self.show_signing_keys {
                    ui.add( egui::TextEdit::singleline(self.signing_public_key.as_mut_string())
                        .background_color(egui::Color32::from_rgb(245, 245, 220))
                        .desired_width(470.0)
                        .min_size(egui::vec2(0.0, 22.0)) );
                    let ok = crypto::validate_signing_public_key(&self.signing_public_key).is_ok();
                    ui.colored_label(if ok { egui::Color32::DARK_GREEN } else { egui::Color32::RED },
                        if ok { "✓ ok" } else { "⚠ ✗" });
                } else {
                    ui.add( egui::TextEdit::singleline(self.public_key.as_mut_string())
                        .background_color(egui::Color32::from_rgb(253, 243, 212))
                        .desired_width(470.0)
                        .min_size(egui::vec2(0.0, 22.0)) );
                    let ok = crypto::validate_recipient_key(&self.public_key).is_ok();
                    ui.colored_label(if ok { egui::Color32::DARK_GREEN } else { egui::Color32::RED },
                        if ok { "✓ ok" } else { "⚠ ✗" });
                }
            } );
            ui.horizontal(|ui| 
            { // decide si revelar la clave privada
                ui.label(self.i18n.tr("my_private_key"));
                ui.label(" ");
                ui.scope(|ui| 
                {
                    // Tamaño de la caja y del checkmark
                    ui.style_mut().spacing.icon_width = 18.0;
                    ui.style_mut().spacing.icon_width_inner = 12.0;
                    ui.style_mut().spacing.icon_spacing = 8.0;
                    // Colores (opcional)
                    let visuals = ui.visuals_mut();
                    visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(255, 225, 225);
                    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(0.5, egui::Color32::BLACK);
                    visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(255, 200, 145);
                    visuals.widgets.active.bg_fill = egui::Color32::from_rgb(30, 100, 180);
                    // Color del checkmark (usa el fg_stroke del estado)
                    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(2.0, egui::Color32::BLACK);
                    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(2.0, egui::Color32::WHITE);
                    visuals.widgets.active.fg_stroke = egui::Stroke::new(2.0, egui::Color32::BLACK);
                    // Color del texto
                    ui.visuals_mut().override_text_color = Some(egui::Color32::RED);

                    // Ahora el checkbox
                        ui.checkbox(&mut self.show_private_key, self.i18n.tr("show_password"));
                } );// final del contexto temporal para tunear el checkbox revelar
            });
            if self.show_private_key {// mostrar clave privada
                ui.horizontal(|ui| {
                    if self.show_signing_keys {
                        // Sync temp buffer from secret if empty
                        if self.temp_signing_private_key.is_empty() {
                            self.temp_signing_private_key = self.signing_private_key.as_str().to_string();
                        }
                        ui.add( egui::TextEdit::singleline(&mut self.temp_signing_private_key)
                            .background_color(egui::Color32::from_rgb(255, 230, 230))
                            .desired_width(581.0)
                            .min_size(egui::vec2(0.0, 22.0)) );
                        // Persist changes back to secret
                        self.signing_private_key = SigningPrivateKey::new(self.temp_signing_private_key.clone());
                        let ok = crypto::validate_signing_private_key(self.signing_private_key.as_str()).is_ok();
                        ui.colored_label(if ok { egui::Color32::DARK_GREEN } else { egui::Color32::RED },
                            if ok { "✓ ok" } else { "⚠ ✗" });
                    } else {
                        if self.temp_private_key.is_empty() {
                            self.temp_private_key = self.private_key.as_str().to_string();
                        }
                        ui.add( egui::TextEdit::singleline(&mut self.temp_private_key)
                            .background_color(egui::Color32::from_rgb(255, 230, 230))
                            .desired_width(581.0)
                            .min_size(egui::vec2(0.0, 22.0)) );
                        self.private_key = AgePrivateKey::new(self.temp_private_key.clone());
                        let ok = crypto::validate_identity_key(self.private_key.as_str()).is_ok();
                        ui.colored_label(if ok { egui::Color32::DARK_GREEN } else { egui::Color32::RED },
                            if ok { "✓ ok" } else { "⚠ ✗" });
                    }
                });
            } else { // ocultar clave privada
                // Clear temporary buffers when hidden
                self.temp_private_key.clear();
                self.temp_signing_private_key.clear();
                let mut hidden = String::new();
                let source = if self.show_signing_keys 
                    { self.signing_private_key.as_str() 
                    } else { self.private_key.as_str() };
                for _ in source.chars() 
                    { hidden.push('•'); }
                ui.horizontal(|ui| {
                    ui.add( egui::TextEdit::singleline(&mut hidden)
                        .background_color(egui::Color32::from_rgb(255, 230, 230))
                        .desired_width(581.0)
                        .min_size(egui::vec2(0.0, 22.0)) );
                    let ok = if self.show_signing_keys {
                        crypto::validate_signing_private_key(self.signing_private_key.as_str()).is_ok()
                    } else {
                        crypto::validate_identity_key(self.private_key.as_str()).is_ok()
                    };
                    ui.colored_label(if ok { egui::Color32::DARK_GREEN } else { egui::Color32::RED },
                        if ok { "✓ ok" } else { "⚠ ✗" });
                });
            }
            ui.horizontal(|ui| { // muestra de dónde procede la identidad (y su ruta)
                let (texto, color) = self.identity_source_text();
                ui.colored_label(color,texto,);
                if let Some(path) = &self.identity_path {
                    ui.horizontal(|ui| {
                        ui.label(format!("{}:", self.i18n.tr("label_path")));
                        ui.label(egui::RichText::new(path).italics()
                            .color(egui::Color32::DARK_GRAY) );
                    });
                }
            } );
            ui.horizontal(|ui| {  // --- Abrir y guardar identidad cifrada ----
                ui.label(format!("{}"," ".repeat(26)));
                if ui.add(egui::Button::new(self.i18n.tr("b_open_encrypted_identity"))
                    .fill(egui::Color32::from_rgb(90,190,210)))//60, 180, 80)) )
                    .clicked()
                { // Cargar claves cifradas de la entidad emisora
                    self.last_button = self.i18n.tr("b_open_encrypted_identity");
                    self.open_encrypted_identity();
                }
                ui.label(format!("{}"," ".repeat(8)));
                if ui.add_enabled(self.can_save_identity(),
                    egui::Button::new(self.i18n.tr("b_save_encrypted_identity"))
                    .fill(egui::Color32::from_rgb(90,190,210)))//70, 140, 225)) )
                    .clicked()
                { // guadar identidad emisora cifrada
                    self.last_button = self.i18n.tr("b_save_encrypted_identity");
                    self.save_encrypted_identity();
                }
            } );
        } ); // final del marco de identidad principal
    }
}
