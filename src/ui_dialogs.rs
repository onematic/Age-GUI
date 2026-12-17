use crate::ui::SoundKind;
use crate::ui::AgeGui;
use crate::crypto;

impl AgeGui
{
    fn accept_master_password(&mut self,)
    { //comando aceptar de la ventana modal
        if self.autoload_pending
        {
            if !self.password_input.trim().is_empty()
            {
                self.load_autoload_identity();
                return;
            }
        }
        self.last_button = self.i18n.tr("b_accept");

        if self.password_input.trim().is_empty()
            || self.confirm_password_input.trim().is_empty()
        {
            self.status = self.i18n.tr("status_input_pwm");
            self.play_sound_kind(SoundKind::Error);
            return;
        }
        if self.password_input
            != self.confirm_password_input
        {
            self.status = self.i18n.tr("status_no_match");
            self.play_sound_kind(SoundKind::Error);
            return;
        }
        if !self.has_valid_password_input()
        {
            self.status = self.i18n.tr("staus_no_requirements");
            self.play_sound_kind(SoundKind::Error);
            return;
        }
        // Confirmar y mover a SecretString; limpiar entradas temporales
        self.master_password = secrecy::SecretString::new(self.password_input.clone().into());
        self.password_input.clear();
        self.confirm_password_input.clear();
        self.show_password_dialog = false;
        self.status = self.i18n.tr("status_pasword_config");
        self.autosave_current_identity();
    }
    fn cancel_master_password( &mut self,)
    { // comando cancelar de la ventana modal
        self.last_button = self.i18n.tr("b_cancel");
        self.status.clear();
        self.encrypt_identity = false;
        self.password_input.clear();
        self.confirm_password_input.clear();
        self.master_password = secrecy::SecretString::new(String::new().into());
        self.show_password_dialog = false;
    }
    pub(crate) fn show_master_password_dialog(&mut self, ctx: &egui::Context,)
    { // muestra una ventana modal para introducir la contraseña maestra
        if ctx.input(|i| i.key_pressed(egui::Key::Escape))
        { // Escape se comporta como el comando cerrar
            self.cancel_master_password();
            return;
        }
        /*if ctx.input(|i| i.key_pressed(egui::Key::Enter))
        { // Enter se comporta como el comando aceptar
            self.accept_master_password();
            return;
        }*/
        egui::Window::new(self.i18n.tr("password_dialog_title"))
            .collapsible(false)
            .resizable(false)
            .anchor(
                egui::Align2::CENTER_CENTER,
                egui::vec2(0.0, 0.0), )
            .show(ctx, |ui|
        {
            ui.label(self.i18n.tr("password_prompt"));
            
            ui.separator();
            ui.checkbox(&mut self.show_modal_textbox, self.i18n.tr("show_master_key"));

            ui.colored_label(egui::Color32::DARK_GREEN, self.i18n.tr("password_label"),);
            ui.add( egui::TextEdit::singleline(
                 &mut self.password_input )                     
                 .background_color(egui::Color32::from_rgb(220, 255, 220))
                 .min_size(egui::vec2(0.0, 22.0)) 
                 .password(!self.show_modal_textbox) );
            ui.colored_label(egui::Color32::DARK_BLUE, self.i18n.tr("confirm_password") );
            ui.add( egui::TextEdit::singleline(
                &mut self.confirm_password_input )
                .background_color(egui::Color32::from_rgb(200, 230, 255))
                .min_size(egui::vec2(0.0, 22.0)) 
                .password(!self.show_modal_textbox) );

            ui.separator();
            // requisitos de la contraseña
            let has_length = self.password_input.len() >= 8;
            let has_lower = self.password_input.chars()
                .any(|c| c.is_ascii_lowercase());
            let has_upper = self.password_input.chars()
                .any(|c| c.is_ascii_uppercase());
            let has_digit = self.password_input.chars()
                .any(|c| c.is_ascii_digit());
            let has_symbol = self.password_input.chars()
                .any(|c| !c.is_ascii_alphanumeric());
            ui.label(self.i18n.tr("requirements"));
            Self::mostrar_requisito(ui, has_length, &self.i18n.tr("req_length"));
            Self::mostrar_requisito(ui, has_lower, &self.i18n.tr("req_lower"));
            Self::mostrar_requisito(ui, has_upper, &self.i18n.tr("req_upper"));
            Self::mostrar_requisito(ui, has_digit, &self.i18n.tr("req_digit"));
            Self::mostrar_requisito(ui, has_symbol, &self.i18n.tr("req_symbol"));

            ui.separator();
            ui.horizontal(|ui|
            {
                let enter_pressed = ctx.input(|i| 
                    i.key_pressed(egui::Key::Enter) );
                if ui.button(self.i18n.tr("b_accept")).clicked() || enter_pressed
                { self.accept_master_password();
                }
                if ui.button(self.i18n.tr("b_cancel")).clicked()
                { self.cancel_master_password();
                }
            });
        });
    }

    pub(crate) fn show_delete_contact_dialog(&mut self, ctx: &egui::Context,)
    { // diálogo para borrar destinatarios de la libreta
        if ctx.input(|i| i.key_pressed(egui::Key::Escape))
        {
            self.last_button = self.i18n.tr("b_no_delet_contact");
            self.status ="-".to_string();
            self.contact_pending_delete = None;
            self.show_delete_contact_dialog = false;
            return;
        }
        let enter_pressed = ctx.input(|i|
            i.key_pressed(egui::Key::Enter) );

        egui::Window::new(self.i18n.tr("contact_dialog_deletion") )
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0), )
            .show(ctx, |ui|
        {
            let nombre = self.contact_pending_delete
                .and_then(|i| self.contacts.get(i))
                .map(|c| c.name.clone())
                .unwrap_or_default();
            ui.horizontal(|ui|
            {
                ui.label(self.i18n.tr("do_you_want"));
                ui.colored_label(egui::Color32::RED, &nombre);
                ui.label("?");
            });

            ui.separator();
            ui.horizontal(|ui|
            {
                if ui.button(self.i18n.tr("b_yes_delet_contact")).clicked() || enter_pressed
                {
                    if let Some(index) = self.contact_pending_delete
                    {
                        self.delete_contact(index);
                    }
                    self.contact_pending_delete = None;
                    self.show_delete_contact_dialog = false;
                }
                if ui.button(self.i18n.tr("b_no_delet_contact")).clicked()
                {
                    self.last_button = self.i18n.tr("b_no_delet_contact");
                    self.status ="-".to_string();                    
                    self.contact_pending_delete = None;
                    self.show_delete_contact_dialog = false;
                }
            });
        });
    }

    pub(crate) fn show_clear_autoload_dialog(&mut self, ctx: &egui::Context,)
    {
        if ctx.input(|i|
            i.key_pressed(egui::Key::Escape) )
        {
            self.show_clear_autoload_dialog = false;
            return;
        }

        let enter_pressed = ctx.input(|i|
            i.key_pressed(egui::Key::Enter ));
        egui::Window::new(self.i18n.tr("local_contentent_dialog_deletion"))
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0),)
        .show(ctx, |ui|
        {
            ui.label(self.i18n.tr("delet_local_content"));
            ui.separator();
            ui.label(self.i18n.tr("delet_identity"));
            ui.label(self.i18n.tr("delet_address_book"));
            ui.label(self.i18n.tr("delet_local_config"));
            ui.separator();
            ui.horizontal(|ui|
            {
                if ui.button(self.i18n.tr("b_yes")).clicked()
                    || enter_pressed
                {
                    self.clear_autoload_data();
                    self.show_clear_autoload_dialog = false;
                }
                if ui.button(self.i18n.tr("b_no")).clicked()
                {
                    self.show_clear_autoload_dialog = false;
                }
            });
        });
    }

    pub(crate) fn show_add_contact_dialog(&mut self, ctx: &egui::Context)
    {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.last_button = self.i18n.tr("b_new_cancel");
            self.status ="-".to_string();
            self.show_add_contact_dialog = false;
            return;
        }
        let enter_pressed = ctx.input(|i| i.key_pressed(egui::Key::Enter));

        egui::Window::new(self.i18n.tr("add_contact_dialog"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.label(self.i18n.tr("lbl_add_new_contact"));
                ui.separator();

                const LABEL_WIDTH: f32 = 110.0;
                ui.horizontal(|ui| {
                    //ui.label("Nombre           ");
                    ui.add_sized([LABEL_WIDTH, 18.0], egui::Label::new(self.i18n.tr("lbl_new_name")));
                    ui.add(egui::TextEdit::singleline(&mut self.add_contact_name)
                        .background_color(egui::Color32::from_rgb(253, 243, 212))
                        .desired_width(400.0)
                        .min_size(egui::vec2(0.0, 22.0)));
                });
                ui.horizontal(|ui| {
                    //ui.label("Correo             ");
                    ui.add_sized([LABEL_WIDTH, 18.0], egui::Label::new(self.i18n.tr("lbl_new_email")));
                    ui.add(egui::TextEdit::singleline(&mut self.add_contact_email)
                        .background_color(egui::Color32::from_rgb(253, 243, 212))
                        .desired_width(400.0)
                        .min_size(egui::vec2(0.0, 22.0)));
                });
                ui.horizontal(|ui| {
                    //ui.label("Clave pública ");
                    ui.add_sized([LABEL_WIDTH, 18.0], egui::Label::new(self.i18n.tr("lbl_new_key_public")));
                    ui.add(egui::TextEdit::singleline(&mut self.add_contact_public_key)
                        .background_color(egui::Color32::from_rgb(253, 243, 212))
                        .desired_width(400.0)
                        .min_size(egui::vec2(0.0, 22.0)));
                    let ok = crypto::validate_recipient_key(&self.add_contact_public_key).is_ok();
                    ui.colored_label(if ok { egui::Color32::DARK_GREEN } else { egui::Color32::RED },
                        if ok { "✓ ok" } else { "⚠ ✗" });
                });
                ui.horizontal(|ui| {
                    //ui.label("Firma               ");
                    ui.add_sized([LABEL_WIDTH, 18.0], egui::Label::new(self.i18n.tr("lbl_new_sig")));
                    ui.add(egui::TextEdit::singleline(&mut self.add_contact_signing_key)
                        .background_color(egui::Color32::from_rgb(253, 243, 212))
                        .desired_width(400.0)
                        .min_size(egui::vec2(0.0, 22.0)));
                    if !self.add_contact_signing_key.trim().is_empty() {
                        let ok = crypto::validate_signing_public_key(&self.add_contact_signing_key).is_ok();
                        ui.colored_label(if ok { egui::Color32::DARK_GREEN } else { egui::Color32::RED },
                            if ok { "✓ ok" } else { "⚠ ✗" });
                    }
                });

                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button(self.i18n.tr("b_new_add")).clicked() || enter_pressed {
                        self.accept_add_contact();
                    }
                    if ui.button(self.i18n.tr("b_new_cancel")).clicked() {
                        self.last_button = self.i18n.tr("b_new_cancel");
                        self.status ="-".to_string();
                        self.show_add_contact_dialog = false;
                    }
                });
            });
    }

    fn accept_add_contact(&mut self) {
        self.last_button = self.i18n.tr("stat_button_add");

        if self.add_contact_name.trim().is_empty()
            && self.add_contact_email.trim().is_empty()
            && self.add_contact_public_key.trim().is_empty()
            && self.add_contact_signing_key.trim().is_empty()
        {
            self.status = self.i18n.tr("status_nothing");
            self.play_sound_kind(SoundKind::Error);
            return;
        }
        if self.add_contact_name.trim().is_empty() {
            self.status = self.i18n.tr("status_name_required");
            self.play_sound_kind(SoundKind::Error);
            return;
        }
        if !crypto::validate_recipient_key(&self.add_contact_public_key).is_ok() {
            self.status = self.i18n.tr("status_key_public_invalid");
            self.play_sound_kind(SoundKind::Error);
            return;
        }
        if !self.add_contact_signing_key.trim().is_empty()
            && !crypto::validate_signing_public_key(&self.add_contact_signing_key).is_ok()
        {
            self.status = self.i18n.tr("status_key_sig_invalid");
            self.play_sound_kind(SoundKind::Error);
            return;
        }

        self.contacts.push(crypto::Contact {
            name: self.add_contact_name.clone(),
            email: self.add_contact_email.clone(),
            public_key: self.add_contact_public_key.clone(),
            signing_public_key: if self.add_contact_signing_key.trim().is_empty() {
                None
            } else {
                Some(self.add_contact_signing_key.clone())
            },
        });
        let _ = crypto::autosave_contacts(&self.contacts);
        self.status = self.i18n.tr("status_contact_added");
        self.show_add_contact_dialog = false;
    }

    pub(crate) fn show_edit_contact_dialog(&mut self, ctx: &egui::Context)
    {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.last_button = self.i18n.tr("b_edit_cancel");
            self.status ="-".to_string();
            self.show_edit_contact_dialog = false;
            return;
        }
        let enter_pressed = ctx.input(|i| i.key_pressed(egui::Key::Enter));

        egui::Window::new(self.i18n.tr("edit_contact_dialog"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.label(self.i18n.tr("lbl_edit_contact"));
                ui.separator();

                const LABEL_WIDTH: f32 = 110.0;
                ui.horizontal(|ui| {
                    //ui.label("Nombre           ");
                    ui.add_sized([LABEL_WIDTH, 18.0], egui::Label::new(self.i18n.tr("lbl_edit_name")));
                    ui.add(egui::TextEdit::singleline(&mut self.edit_dlg_name)
                        .background_color(egui::Color32::from_rgb(253, 243, 212))
                        .desired_width(400.0)
                        .min_size(egui::vec2(0.0, 22.0)));
                });
                ui.horizontal(|ui| {
                    //ui.label("Correo             ");
                    ui.add_sized([LABEL_WIDTH, 18.0], egui::Label::new(self.i18n.tr("lbl_edit_email")));
                    ui.add(egui::TextEdit::singleline(&mut self.edit_dlg_email)
                        .background_color(egui::Color32::from_rgb(253, 243, 212))
                        .desired_width(400.0)
                        .min_size(egui::vec2(0.0, 22.0)));
                });
                ui.horizontal(|ui| {
                    //ui.label("Clave pública ");
                    ui.add_sized([LABEL_WIDTH, 18.0], egui::Label::new(self.i18n.tr("lbl_edit_key_public")));
                    ui.add(egui::TextEdit::singleline(&mut self.edit_dlg_public_key)
                        .background_color(egui::Color32::from_rgb(253, 243, 212))
                        .desired_width(400.0)
                        .min_size(egui::vec2(0.0, 22.0)));
                    let ok = crypto::validate_recipient_key(&self.edit_dlg_public_key).is_ok();
                    ui.colored_label(if ok { egui::Color32::DARK_GREEN } else { egui::Color32::RED },
                        if ok { "✓ ok" } else { "⚠ ✗" });
                });
                ui.horizontal(|ui| {
                    //ui.label("Firma               ");
                    ui.add_sized([LABEL_WIDTH, 18.0], egui::Label::new(self.i18n.tr("lbl_edit_sig")));
                    ui.add(egui::TextEdit::singleline(&mut self.edit_dlg_signing_key)
                        .background_color(egui::Color32::from_rgb(253, 243, 212))
                        .desired_width(400.0)
                        .min_size(egui::vec2(0.0, 22.0)));
                    if !self.edit_dlg_signing_key.trim().is_empty() {
                        let ok = crypto::validate_signing_public_key(&self.edit_dlg_signing_key).is_ok();
                        ui.colored_label(if ok { egui::Color32::DARK_GREEN } else { egui::Color32::RED },
                            if ok { "✓ ok" } else { "⚠ ✗" });
                    }
                });

                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button(self.i18n.tr("b_edit_update")).clicked() || enter_pressed {
                        self.accept_edit_contact();
                    }
                    if ui.button(self.i18n.tr("b_edit_cancel")).clicked() {
                        self.last_button = self.i18n.tr("b_edit_cancel");
                        self.status ="-".to_string();
                        self.show_edit_contact_dialog = false;
                    }
                });
            });
    }

    fn accept_edit_contact(&mut self) {
        self.last_button = self.i18n.tr("stat_button_edit");

        let Some(idx) = self.edit_contact_index else {
            self.show_edit_contact_dialog = false;
            return;
        };
        if idx >= self.contacts.len() {
            self.show_edit_contact_dialog = false;
            return;
        }

        if self.edit_dlg_name.trim().is_empty()
            && self.edit_dlg_email.trim().is_empty()
            && self.edit_dlg_public_key.trim().is_empty()
            && self.edit_dlg_signing_key.trim().is_empty()
        {
            self.status = self.i18n.tr("status_edit_delet");
            self.play_sound_kind(SoundKind::Error);
            return;
        }
        if self.edit_dlg_name.trim().is_empty() {
            self.status = self.i18n.tr("status_edit_name_required");
            self.play_sound_kind(SoundKind::Error);
            return;
        }
        if !crypto::validate_recipient_key(&self.edit_dlg_public_key).is_ok() {
            self.status = self.i18n.tr("status_edit_key_public_invalid");
            self.play_sound_kind(SoundKind::Error);
            return;
        }

        let signing_empty = self.edit_dlg_signing_key.trim().is_empty();
        if self.edit_contact_had_signing && signing_empty {
            self.status = self.i18n.tr("status_edit_key_sig_absent");
            self.play_sound_kind(SoundKind::Error);
            return;
        }
        if !signing_empty && !crypto::validate_signing_public_key(&self.edit_dlg_signing_key).is_ok() {
            self.status = self.i18n.tr("status_edit_key_sig_invalid");
            self.play_sound_kind(SoundKind::Error);
            return;
        }

        let c = &mut self.contacts[idx];
        c.name = self.edit_dlg_name.clone();
        c.email = self.edit_dlg_email.clone();
        c.public_key = self.edit_dlg_public_key.clone();
        c.signing_public_key = if signing_empty { None } else { Some(self.edit_dlg_signing_key.clone()) };

        let _ = crypto::autosave_contacts(&self.contacts);
        self.status = self.i18n.tr("status_edit_contact_updated");
        self.show_edit_contact_dialog = false;
    }

    pub(crate) fn show_exit_dialog(&mut self, ctx: &egui::Context)
    {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.show_exit_dialog = false;
            return;
        }
        let enter_pressed = ctx.input(|i| i.key_pressed(egui::Key::Enter));
        egui::Window::new(self.i18n.tr("exit_dialog_title"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.label(self.i18n.tr("exit_dialog_hint"));
                ui.add_space(8.0);
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button(self.i18n.tr("b_exit")).clicked() || enter_pressed {
                        self.show_exit_dialog = false;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    if ui.button(self.i18n.tr("b_cancel")).clicked() {
                        self.show_exit_dialog = false;
                    }
                });
            });
    }

    pub(crate) fn show_create_my_qr_dialog(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.last_button = self.i18n.tr("b_cancel");
            self.status = "-".to_string();
            self.show_create_my_qr_dialog = false;
            return;
        }
        let enter_pressed = ctx.input(|i| i.key_pressed(egui::Key::Enter));

        egui::Window::new(self.i18n.tr("create_my_qr_dialog"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.label(self.i18n.tr("lbl_create_my_qr"));
                ui.separator();

                const LABEL_WIDTH: f32 = 110.0;
                ui.horizontal(|ui| {
                    ui.add_sized([LABEL_WIDTH, 18.0], egui::Label::new(self.i18n.tr("lbl_new_name")));
                    ui.add(egui::TextEdit::singleline(&mut self.my_qr_name)
                        .desired_width(400.0)
                        .min_size(egui::vec2(0.0, 22.0)));
                });
                ui.horizontal(|ui| {
                    ui.add_sized([LABEL_WIDTH, 18.0], egui::Label::new(self.i18n.tr("lbl_new_email")));
                    ui.add(egui::TextEdit::singleline(&mut self.my_qr_email)
                        .desired_width(400.0)
                        .min_size(egui::vec2(0.0, 22.0)));
                });

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button(self.i18n.tr("b_accept")).clicked() || enter_pressed {
                        self.do_create_my_qr();
                        self.show_create_my_qr_dialog = false;
                    }
                    if ui.button(self.i18n.tr("b_cancel")).clicked() {
                        self.show_create_my_qr_dialog = false;
                        //self.status = "-".to_string();
                        self.status = self.i18n.tr("stat_command_cancel");
                    }
                });
            });
    }

    fn do_create_my_qr(&mut self) {
        let name = self.my_qr_name.trim().to_string();
        let email = self.my_qr_email.trim().to_string();
        if name.is_empty() {
            self.status = self.i18n.tr("err_name_required");
            self.play_sound_kind(SoundKind::Error);
            return;
        }
        let age = self.public_key.as_str().to_string();
        let sign = if self.signing_public_key.is_empty() { None } else { Some(self.signing_public_key.as_str()) };
        let json = crypto::make_qr_contact_json(&name, &email, &age, sign);
        match crypto::generate_qr_png(&json) {
            Ok(png) => {
                let default_name = format!("{}.png", crypto::sanitize_filename(&name));
                if let Some(path) = self.file_dialog()
                    .set_file_name(&default_name)
                    .add_filter("PNG", &["png"])
                    .save_file()
                {
                    if std::fs::write(&path, png).is_ok() {
                        self.status = self.i18n.tr("stat_qr_identity_created");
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

    pub(crate) fn show_folder_options_dialog(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.last_button = self.i18n.tr("b_cancel");
            self.folder_mode = false;
            self.show_folder_options_dialog = false;
            self.status = self.i18n.tr("folder_mode_off");
            return;
        }
        let enter_pressed = ctx.input(|i| i.key_pressed(egui::Key::Enter));

        egui::Window::new(self.i18n.tr("folder_options_title"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.label(self.i18n.tr("folder_filter_label"));
                ui.add(
                    egui::TextEdit::singleline(&mut self.folder_filter_ext)
                        .hint_text("pdf")
                        .desired_width(140.0),
                );
                ui.add_space(6.0);
                ui.checkbox(
                    &mut self.folder_exclude_hidden,
                    self.i18n.tr("folder_exclude_hidden"),
                );
                ui.checkbox(
                    &mut self.folder_exclude_encrypted,
                    self.i18n.tr("folder_exclude_encrypted"),
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui.button(self.i18n.tr("b_accept")).clicked() || enter_pressed {
                        self.show_folder_options_dialog = false;
                    }
                    if ui.button(self.i18n.tr("b_cancel")).clicked() {
                        self.folder_mode = false;
                        self.show_folder_options_dialog = false;
                        self.status = self.i18n.tr("folder_mode_off");
                    }
                });
            });
    }
}
