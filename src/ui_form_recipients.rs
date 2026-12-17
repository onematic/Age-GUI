use crate::ui::SoundKind;
use crate::keys::{AgePublicKey, SigningPublicKey};
use crate::ui::AgeGui;
use eframe::egui;
use crate::crypto;

//use secrecy::{SecretString, ExposeSecret};

impl AgeGui {
    pub(crate) fn draw_recipients_section(&mut self, ui: &mut egui::Ui) 
    {
        /*
        ─────────────────────────────────────────────
                    LIBRETA DE CONTACTOS
        ─────────────────────────────────────────────
        */
        let recipient_frame = egui::Frame {
            fill: egui::Color32::from_rgb(255, 255, 255),
            stroke: egui::Stroke::new(1.0, egui::Color32::from_rgb(220, 220, 220)),
            inner_margin: egui::Margin::symmetric(12, 8),
            outer_margin: egui::Margin::same(6),
            ..Default::default()
        };
        recipient_frame.show(ui, |ui| 
        {//inicio del marco para contactos y destinatarios
            ui.set_min_width(ui.available_width());
            ui.add_space(8.0);
            ui.horizontal(|ui| { // Fila para sección de libreta de contactos
                ui.label(format!("{}"," ".repeat(6)));
                ui.label( egui::RichText::new(self.i18n.tr("contacts_section"))
                    .heading()
                    .strong()
                    .color(egui::Color32::BLACK)
                    .size(16.0) );
                ui.label(format!("{}"," ".repeat(46)));
                ui.label(self.i18n.tr("view_contact_keys"));
                ui.radio_value(&mut self.show_contact_signing, false, 
                    self.i18n.tr("encryp_key_contact") );
                ui.radio_value(&mut self.show_contact_signing, true, 
                    self.i18n.tr("sig_key_contact") );
            });
            ui.add(egui::Separator::default().spacing(1.0).shrink(20.0) );
            ui.add_space(6.0);

            ui.horizontal(|ui| { // -------- Inicio de Añadir y Abrir
                if ui.add( egui::Button::new(self.i18n.tr("b_add_contact"))
                    //.fill(egui::Color32::from_rgb(195,221,195)) ).clicked()
                    ).clicked()
                {// Abrir diálogo de añadir contacto 
                    self.add_contact_name.clear();
                    self.add_contact_email.clear();
                    self.add_contact_public_key.clear();
                    self.add_contact_signing_key.clear();
                    self.show_add_contact_dialog = true;
                }
                if ui.button(self.i18n.tr("b_import_qr")).clicked()
                {
                    self.last_button = self.i18n.tr("b_import_qr");
                    self.status = self.i18n.tr("stat_import_qr_start");
                    self.import_contact_from_qr();
                }
                if ui.button( self.i18n.tr("b_open_contacts")).clicked()
                { // abrir libreta destinatarios
                    self.last_button = self.i18n.tr("b_open_contacts");
                    self.open_contacts_book();
                }
            } );// -------- Final de Añadir y Abrir

            ui.add_space(4.0);
            ui.horizontal(|ui| { // --- Inicio de trabajos con el Combo Box
                ui.label(" ");
                ui.colored_label(egui::Color32::from_rgb(4,105,173),
                    self.i18n.tr("select_contacts") );
                ui.scope(|ui| 
                { // con el combo tuneado
                    let color = egui::Color32::from_rgb(255,210,90);
                    ui.visuals_mut().widgets.inactive.weak_bg_fill = color;
                    ui.visuals_mut().widgets.hovered.weak_bg_fill = color;
                    ui.visuals_mut().widgets.active.weak_bg_fill = color;
                    ui.visuals_mut().widgets.open.weak_bg_fill = color;
                    //ui.visuals_mut().selection.bg_fill = color;
                    //ui.visuals_mut().selection.stroke.color = color;

                    let combo_response = egui::ComboBox::from_id_salt("recipients_combo")
                        //.close_behavior(egui::PopupCloseBehavior::IgnoreClicks)
                        .close_behavior(if self.multiple_recipients { 
                            egui::PopupCloseBehavior::CloseOnClickOutside//IgnoreClicks
                        } else { 
                            egui::PopupCloseBehavior::CloseOnClick
                        } )
                        .selected_text( // nombre en el combo
                            if self.contacts.is_empty() 
                            {self.i18n.tr("no_recipients")
                            } else if self.multiple_recipients {
                                let n = self.selected_recipient_indices.len();
                                let label = if n == 1 {self.i18n.tr("recipient")
                                } else {self.i18n.tr("recipients")};
                                format!("{} {}", n, label)
                            } else if self.selected_contact == usize::MAX || 
                                self.selected_contact >= self.contacts.len() 
                            {self.i18n.tr("manual_mode")
                            } else {
                                self.contacts[self.selected_contact].name.clone()
                                
                            }
                        )
                        .show_ui(ui, |ui| 
                    {
                        ui.visuals_mut().selection.bg_fill = egui::Color32::from_rgb(160, 210, 160);
                        // Recoger datos necesarios antes para evitar problemas de borrow
                        let contacts_data: Vec<(usize, String, String, String, bool)> = self.contacts.iter().enumerate()
                            .map(|(index, contact)| {
                                let valid = crypto::validate_recipient_key(&contact.public_key).is_ok();
                                (index, contact.name.clone(), contact.email.clone(), contact.public_key.clone(), valid)
                            } )
                            .collect();

                        if !self.multiple_recipients 
                        {
                            if ui.selectable_value(&mut self.selected_contact, usize::MAX, self.i18n.tr("manual_mode"))
                            .clicked() {
                                self.last_button.clear();
                                self.status = self.i18n.tr("info_manual_mode");
                                self.selected_recipient_name.clear();
                                self.selected_recipient_email.clear();
                                self.recipient_public_key.clear();
                                self.recipient_signing_public_key.clear();
                            }
                        }
                        for (index, name, email, pubkey, valid) in contacts_data {
                            let icon = if valid { "👤" } else { "⚠️ 👤" };
                            let texto = format!("{} {}", icon, name);
                            if self.multiple_recipients 
                            { // cuando trabajamos conmúltiples destinatarios
                                let mut selected = self.selected_recipient_indices.contains(&index);
                                let enabled = valid;
                                let changed = ui.add_enabled_ui(enabled, |ui| {
                                    ui.checkbox(&mut selected, texto).changed()
                                }).inner;
                                if changed {
                                    if selected {
                                        if !self.selected_recipient_indices.contains(&index) {
                                            self.selected_recipient_indices.push(index);
                                        }
                                    } else {
                                        self.selected_recipient_indices.retain(|&i| i != index);
                                    }
                                    self.selected_recipient_name = name;
                                    self.selected_recipient_email = email;
                                    self.recipient_public_key = AgePublicKey::new(pubkey);
                                    // Also set signing key if available
                                    if let Some(contact) = self.contacts.get(index) {
                                        self.recipient_signing_public_key = SigningPublicKey::new(contact.signing_public_key.clone().unwrap_or_default());
                                    }
                                    self.last_button.clear();
                                    self.update_multi_status();
                                }
                            } else {
                                if ui.selectable_value(&mut self.selected_contact, index, texto).clicked() {
                                    self.last_button.clear();
                                    self.status = self.i18n.tr("status_recipient").replace("{}", &name);
                                }
                            }
                        }
                        if self.passphrase_mode{
                            egui::Popup::close_all(ui.ctx());
                            ui.ctx().request_repaint();   // fuerza el siguiente frame
                        } 
                    });
                    // Detectar clic en el botón del combo
                    if combo_response.response.clicked() {
                        let is_manual_mode = !self.multiple_recipients  && (self.selected_contact == usize::MAX
                                || self.selected_contact >= self.contacts.len());
                        if is_manual_mode {// El usuario ha pulsado el combo cuando muestra "Modo manual"
                            self.status = self.i18n.tr("info_manual_mode");
                            self.passphrase_mode = false; //desmarca el cifrado por contraseña
                        }
                    }
                    // fuerza cierre de la lista desplegable del combo cuando se cifra por contraseña
                    /*if self.selected_contact != usize::MAX && self.passphrase_mode{
                        egui::Popup::close_all(ui.ctx());
                        ui.ctx().request_repaint();   // fuerza el siguiente frame
                        self.passphrase_mode = false; //desmarca el cifrado por contraseña
                    }*/

                    if !self.passphrase_mode
                        && !self.contacts.is_empty() && !self.multiple_recipients
                        && self.selected_contact < self.contacts.len()
                    { // rellena las cajas en modo único (solo si hay selección válida)
                        let contact =  &self.contacts[self.selected_contact];
                        self.selected_recipient_name = contact.name.clone();
                        self.selected_recipient_email = contact.email.clone();
                        self.recipient_public_key = AgePublicKey::new(contact.public_key.clone());
                        self.recipient_signing_public_key = SigningPublicKey::new(contact.signing_public_key.clone().unwrap_or_default());
                    }

                    if ui.add_enabled(self.can_save_contacts() && self.has_valid_contacts(),
                        egui::Button::new(self.i18n.tr("b_export_qr")) ).clicked()
                    {
                        self.last_button = self.i18n.tr("b_export_qr");
                        self.status = self.i18n.tr("stat_export_qr_start");
                        self.export_contact_qr();
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| 
                    { // inicio de editar y eliminar contactos de la libreta
                        if ui.add( // eliminar contacto
                            egui::Button::new(self.i18n.tr("b_delet_contact") )
                                .fill(egui::Color32::from_rgb(255,210,90)) )
                                .clicked()
                        {
                            if self.contacts.is_empty()
                            { // nada que eliminar
                                self.last_button = self.i18n.tr("b_delet_contact");
                                self.status = self.i18n.tr("info_delet_nothing");
                                self.play_sound_kind(SoundKind::Error);
                            } else
                            {
                                self.contact_pending_delete = Some(self.selected_contact);
                                self.show_delete_contact_dialog = true;
                            }
                        }
                        if ui.add( // modificar contacto
                            egui::Button::new(self.i18n.tr("b_edit_contact"))
                            .fill(egui::Color32::from_rgb(255,210,90)) )
                            .clicked()
                        {// Abrir diálogo de edición si hay un contacto válido seleccionado
                            if self.contacts.is_empty()
                                || self.selected_contact == usize::MAX
                                || self.selected_contact >= self.contacts.len()
                            { //Seleccione un destinatario válido para editar 
                                self.last_button = self.i18n.tr("b_edit_contact");
                                self.status = self.i18n.tr("info_edit_nothing");
                                self.play_sound_kind(SoundKind::Error);
                            } else {
                                let c = &self.contacts[self.selected_contact];
                                self.edit_dlg_name = c.name.clone();
                                self.edit_dlg_email = c.email.clone();
                                self.edit_dlg_public_key = c.public_key.clone();
                                self.edit_dlg_signing_key = c.signing_public_key.clone().unwrap_or_default();
                                self.edit_contact_had_signing = c.signing_public_key.as_ref()
                                    .map(|s| !s.is_empty()).unwrap_or(false);
                                self.edit_contact_index = Some(self.selected_contact);
                                self.show_edit_contact_dialog = true;
                            }
                        }
                    } ); // final de editar y eliminar contactos de la libreta

                });
            });// ------------------- Final de trabajos con el Combo Box
                    
            if self.contacts.is_empty()
            {// libreta vacía
                ui.colored_label(egui::Color32::RED,
                    format!("  {}", self.i18n.tr("empty_book")) );
            } else if self.has_valid_contacts()
            {// control de claves válidas
                ui.colored_label(egui::Color32::DARK_GREEN,
                    format!("  {}", self.i18n.tr("keys_are_valid")) );
            } else {// mesaje de error
                ui.horizontal(|ui|
                { //"  ⚠ Error en contactos: "
                    ui.colored_label(egui::Color32::RED, 
                        format!("  {}", self.i18n.tr("err_contact")));
                    if let Some(contact) = self.first_invalid_contact()
                    {ui.colored_label(egui::Color32::RED, 
                        format!("Clave inválida en '{}'",contact.name) );
                    }
                } );
            }
            ui.horizontal(|ui| {// --- Inicio de Guardar y Exportar libreta ---
                if ui.add_enabled(self.can_save_contacts(),
                    egui::Button::new(self.i18n.tr("b_save_current_book")) ).clicked()
                {// guardar libreta destinatarios
                    self.last_button = self.i18n.tr("b_save_current_book");
                    self.status = format!( "{} {}", self.i18n.tr("stat_book_updated"),
                        self.contacts_path.as_deref().unwrap_or("[no file]") );
                    
                    self.save_current_contacts();// si da error superpondrá el status
                }
                if ui.add_enabled(self.can_save_contacts()
                        && self.has_valid_contacts(),
                    egui::Button::new(self.i18n.tr("b_export_book")) ).clicked()
                { // exportar libreta destinatarios
                    self.last_button = self.i18n.tr("b_export_book");
                    self.status = format!( "{} {}", self.i18n.tr("stat_book_exported"),
                        self.contacts_path.as_deref().unwrap_or("[no file]") );
                    

                    self.save_contacts_book();// si da error superpondrá el status
                }
            } );// --- Final de Guardar y Exportar libreta ---

            // muestra si existe contacts.json en el directorio de autoload
            let (exists, path) = crypto::contacts_autoload_status();
            let (msg, color) = if exists {
                (self.i18n.tr("stat_contact_book_autoload"), egui::Color32::DARK_GREEN)
            } else {
                (self.i18n.tr("stat_no_contact_book"), egui::Color32::RED)
            };
            ui.horizontal(|ui| {
                ui.colored_label(color, msg);
                if exists {
                    ui.label(format!("{}:", self.i18n.tr("label_path")));
                    ui.label(egui::RichText::new(&path)
                        .italics()
                        .color(egui::Color32::DARK_GRAY), );
                }
            });

            /* 
            ─────────────────────────────────────────────
                DESTINATARIO DEL PRÓXIMO CIFRADO
            ─────────────────────────────────────────────
            */
            ui.add_space(8.0);// separador vertical (interlineado)
            ui.horizontal(|ui| { //Fila para cabecera de la sección del destinatario
                ui.label("     ");
                ui.label( egui::RichText::new(self.i18n.tr("recipients_section"))
                    .heading()
                    .strong()
                    .color(egui::Color32::BLACK)
                    .size(16.0) );
                ui.label("     "); // 5 espacios aprox.
                ui.scope(|ui| { // inicio de múltiples destinatarios + con copia a mí
                    // Mismo estilo que el checkbox de identity
                    ui.style_mut().spacing.icon_width = 18.0;
                    ui.style_mut().spacing.icon_width_inner = 12.0;
                    ui.style_mut().spacing.icon_spacing = 8.0;
                    let visuals = ui.visuals_mut();
                    visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(87,146,227);
                    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(0.5, egui::Color32::from_rgb(90, 255, 90));
                    visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(255, 200, 145);
                    visuals.widgets.active.bg_fill = egui::Color32::from_rgb(30, 100, 180);
                    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(2.0, egui::Color32::WHITE);
                    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(2.0, egui::Color32::BLACK);
                    visuals.widgets.active.fg_stroke = egui::Stroke::new(2.0, egui::Color32::WHITE);
                    ui.visuals_mut().override_text_color = Some(egui::Color32::from_rgb(70,110,170));

                    let old_multi = self.multiple_recipients;
                    ui.checkbox(&mut self.multiple_recipients, self.i18n.tr("multiple_recipients"));
                    if old_multi != self.multiple_recipients {
                        self.last_button.clear();
                        if !self.multiple_recipients {
                            self.include_self = false;
                            self.selected_recipient_indices.clear();
                            self.status = "-".to_string();
                        } else {
                            self.status = self.i18n.tr("encrypted_multi");
                            self.passphrase_mode = false; //desmarca el cifrado por contraseña
                        }
                        self.update_multi_status();
                    }
                        if self.multiple_recipients {
                        ui.label("  ");

                        let old_self = self.include_self;
                        ui.checkbox(&mut self.include_self, self.i18n.tr("include_self"));
                        if old_self != self.include_self {
                            self.last_button.clear();
                            self.passphrase_mode = false;//desmarca el cifrado por contraseña
                            self.status = if self.include_self {
                                self.i18n.tr("encrypted_multi_self").to_string()
                            } else {
                                self.i18n.tr("encrypted_multi").to_string()
                            };
                            self.update_multi_status();
                        }
                    }
                });// final de múltiples destinatarios + con copia a mí
            });
            ui.add(egui::Separator::default().spacing(2.0).shrink(20.0));
            ui.horizontal(|ui| { // nombre destinatario
                ui.label("  ");
                ui.label(self.i18n.tr("to_name"));
                ui.colored_label( egui::Color32::from_rgb(4,105,173),
                    &self.selected_recipient_name );
            });
            ui.horizontal(|ui| { // correo destinatario
                ui.label("  ");
                ui.label(self.i18n.tr("to_email"));
                ui.colored_label( egui::Color32::from_rgb(4,105,173),
                    &self.selected_recipient_email );
            });
            ui.horizontal(|ui|  { // clave pública destinatario
                ui.label("  ");
                ui.label(self.i18n.tr("with_puclic_key"));
                if self.show_contact_signing {
                    let response = ui.add( egui::TextEdit::singleline(
                            self.recipient_signing_public_key.as_mut_string())
                        .background_color(egui::Color32::from_rgb(245, 245, 220))
                        .desired_width(470.0)
                        .min_size(egui::vec2(0.0, 22.0)) );
                    let ok = crypto::validate_signing_public_key(&self.recipient_signing_public_key).is_ok();
                    ui.colored_label(if ok { egui::Color32::DARK_GREEN } else { egui::Color32::RED },
                        if ok { "✓ ok" } else { "⚠ ✗" });
                    if self.passphrase_mode && response.gained_focus() {
                        self.passphrase_mode = false;
                        self.play_sound_kind(SoundKind::Error);
                        self.status = self.i18n.tr("stat_change_manual_mode");
                        self.recipient_public_key.clear();
                        self.recipient_signing_public_key.clear();
                    }
                    if self.multiple_recipients && response.changed(){
                        self.recipient_signing_public_key.clear();
                    }

                } else {
                    let response = ui.add( egui::TextEdit::singleline(
                            self.recipient_public_key.as_mut_string())
                        .background_color(egui::Color32::from_rgb(226, 240, 254))
                        .desired_width(470.0)
                        .min_size(egui::vec2(0.0, 22.0)) );
                    let ok = crypto::validate_recipient_key(&self.recipient_public_key).is_ok();
                    ui.colored_label(if ok { egui::Color32::DARK_GREEN } else { egui::Color32::RED },
                        if ok { "✓ ok" } else { "⚠ ✗" });
                    if self.passphrase_mode && response.gained_focus() {
                        self.passphrase_mode = false;
                        self.play_sound_kind(SoundKind::Error);
                        self.status = self.i18n.tr("stat_change_manual_mode");
                        self.recipient_public_key.clear();
                        self.recipient_signing_public_key.clear();
                    }
                    if self.multiple_recipients && response.changed(){
                        self.recipient_public_key.clear();
                    }
                }

            });
        }); // final del marco de contactos y destinatarios
    }
    pub(crate) fn import_contact_from_qr(&mut self) {
        if let Some(path) = self.file_dialog()
            .add_filter("Images", &["png", "jpg", "jpeg", "bmp"])
            .pick_file()
        {
            match crypto::decode_qr_from_image(&path) {
                Ok(content) => {
                    match crypto::parse_qr_contact(&content) {
                        Ok(data) => {
                            if crypto::validate_recipient_key(&data.age).is_err() {
                                self.status = self.i18n.tr("err_invalid_public_key");
                                self.play_sound_kind(SoundKind::Error);
                                return;
                            }
                            let contact = crypto::Contact {
                                name: data.name.clone(),
                                email: data.email,
                                public_key: data.age,
                                signing_public_key: data.sign.filter(|s| !s.is_empty()),
                            };
                            self.contacts.push(contact);
                            self.status = format!("{} {}", self.i18n.tr("stat_qr_contact_loaded"), data.name);
                        }
                        Err(_) => {
                            self.status = self.i18n.tr("err_qr_invalid");
                            self.play_sound_kind(SoundKind::Error);
                        }
                    }
                }
                Err(_) => {
                    self.status = self.i18n.tr("err_qr_decode");
                    self.play_sound_kind(SoundKind::Error);
                }
            }
        } else {
            self.status = self.i18n.tr("stat_command_cancel");
        }
    }

    pub(crate) fn export_contact_qr(&mut self) {
        if self.selected_contact == usize::MAX || self.selected_contact >= self.contacts.len() {
            self.status = self.i18n.tr("info_edit_nothing");
            self.play_sound_kind(SoundKind::Error);
            return;
        }
        let c = &self.contacts[self.selected_contact];
        let json = crypto::make_qr_contact_json(
            &c.name,
            &c.email,
            &c.public_key,
            c.signing_public_key.as_deref(),
        );
        match crypto::generate_qr_png(&json) {
            Ok(png) => {
                let default_name = format!("{}.png", crypto::sanitize_filename(&c.name));
                if let Some(path) = self.file_dialog()
                    .set_file_name(&default_name)
                    .add_filter("PNG", &["png"])
                    .save_file()
                {
                    if std::fs::write(&path, png).is_ok() {
                        self.status = format!("{} {}", self.i18n.tr("stat_qr_contact_created"), c.name);
                    } else {
                        self.status = self.i18n.tr("err_write");
                        self.play_sound_kind(SoundKind::Error);
                    }
                } else {
                    self.status = self.i18n.tr("stat_command_cancel");
                }
            }
            Err(e) => {
                self.status = format!("{}: {}", self.i18n.tr("error"), e);
                self.play_sound_kind(SoundKind::Error);
            }
        }
}
}
