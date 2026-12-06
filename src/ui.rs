use crate::keys::{AgePublicKey, AgePrivateKey, SigningPublicKey, SigningPrivateKey};
use crate::crypto;
use crate::i18n::I18n;

use eframe::egui;
use secrecy::{SecretString, ExposeSecret};
use std::collections::VecDeque;
//use std::path::Path;

#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
)]
pub enum IdentitySource
{
    None,
    Generated,
    AutoLoaded,
    PlainFile,
    EncryptedFile,
}
pub(crate) enum PasswordDialogMode
{
    Create,
    UnlockIdentity,
}
pub struct AgeGui 
{
    pub(crate) public_key: AgePublicKey,
    pub(crate) private_key: AgePrivateKey,
    pub(crate) signing_public_key: SigningPublicKey,
    pub(crate) signing_private_key: SigningPrivateKey,
    pub(crate) show_signing_keys: bool,   // true = mostrar claves de firma
    pub(crate) show_private_key: bool,
    pub(crate) show_modal_textbox: bool,

    pub(crate) recipient_public_key: AgePublicKey,
    pub(crate) recipient_signing_public_key: SigningPublicKey,

    pub(crate) selected_file: String,

    pub(crate) status: String,
    pub(crate) last_button: String,
  
    pub(crate) contacts: Vec<crypto::Contact>,

    pub(crate) edit_contact_name: String,
    pub(crate) edit_contact_email: String,
    pub(crate) edit_contact_public_key: String,
    pub(crate) edit_contact_signing_key: String,
    pub(crate) show_contact_signing: bool,  // true = editar clave de firma del contacto

    pub(crate) selected_contact: usize,
    pub(crate) selected_recipient_name: String,
    pub(crate) selected_recipient_email: String,
    pub(crate) multiple_recipients: bool,
    pub(crate) include_self: bool,
    pub(crate) selected_recipient_indices: Vec<usize>,
    /// Cifrar con contraseña (age -p) en lugar de claves públicas.
    pub(crate) passphrase_mode: bool,
    pub(crate) file_passphrase: String,
    /// Escribir el .age en ASCII armor.
    pub(crate) ascii_armor: bool,

    pub(crate) show_delete_contact_dialog: bool,
    pub(crate) contact_pending_delete: Option<usize>,

    // Nuevos diálogos modales para contactos
    pub(crate) show_add_contact_dialog: bool,
    pub(crate) add_contact_name: String,
    pub(crate) add_contact_email: String,
    pub(crate) add_contact_public_key: String,
    pub(crate) add_contact_signing_key: String,

    pub(crate) show_edit_contact_dialog: bool,
    pub(crate) edit_contact_index: Option<usize>,
    pub(crate) edit_contact_had_signing: bool,
    pub(crate) edit_dlg_name: String,
    pub(crate) edit_dlg_email: String,
    pub(crate) edit_dlg_public_key: String,
    pub(crate) edit_dlg_signing_key: String,

    pub(crate) encrypt_identity: bool,
    pub(crate) show_password_dialog: bool,
    /// Contraseña maestra confirmada (secreta, se zeroiza al drop).
    pub(crate) master_password: SecretString,
    /// Entrada temporal del diálogo de contraseña (se limpia tras usar).
    pub(crate) password_input: String,
    pub(crate) confirm_password_input: String,

    pub(crate) identity_source: IdentitySource,
    pub(crate) identity_path: Option<String>,
    pub(crate) contacts_path: Option<String>,

    pub(crate) show_clear_autoload_dialog: bool,
    pub(crate) show_exit_dialog: bool,
    pub(crate) autoload_pending: bool,
    pub(crate) autoload_identity_file: Option<String>,

    pub(crate) last_directory: Option<String>,

    /// Buffers temporales para revelar/editar claves privadas.
    pub(crate) temp_private_key: String,
    pub(crate) temp_signing_private_key: String,

    /// Internacionalización
    pub(crate) i18n: I18n,
    
    /// Progreso de operaciones (0.0 - 1.0). None = inactivo.
    pub(crate) progress: Option<f32>,
    /// Canal para recibir actualizaciones de progreso desde hilos en segundo plano.
    pub(crate) progress_rx: Option<std::sync::mpsc::Receiver<f32>>,
    /// Canal para recibir el resultado de la operación en segundo plano.
    pub(crate) job_result_rx: Option<std::sync::mpsc::Receiver<Result<String, String>>>,
    /// Archivos elegidos a la vez (uno o varios).
    pub(crate) file_queue: Vec<String>,
    /// Último archivo generado, para abrir su carpeta.
    pub(crate) last_output_path: Option<String>,
    /// Historial reciente de archivos
    pub(crate) recent_files: VecDeque<String>,
}

use rodio::{OutputStream, Sink, source::SineWave};
use std::time::Duration;
use rodio::Source;

/// Emite un breve tono de error sin bloquear la interfaz.
/// Falla silenciosamente si no hay dispositivo de audio.
pub(crate) fn zumbido() {
    /*std::thread::spawn(|| {
        if let Ok((_stream, stream_handle)) = OutputStream::try_default() {
            if let Ok(sink) = Sink::try_new(&stream_handle) {
                let fuente = SineWave::new(440.0)
                    .take_duration(Duration::from_millis(300))
                    .amplify(0.20);
                sink.append(fuente);
                sink.sleep_until_end();
            }
        }
    });*/
    #[cfg(windows)]{
        #[link(name = "user32")]
        extern "system" {
            fn MessageBeep(ty: u32) -> i32;
        }
        unsafe { MessageBeep(0xFFFF_FFFF); }
    }

    #[cfg(target_os = "macos")]{
        #[link(name = "AppKit", kind = "framework")]
        extern "C" {
            fn NSBeep();
        }
        unsafe { NSBeep(); }
    }

    #[cfg(all(unix, not(target_os = "macos")))]{
        use std::io::{IsTerminal, Write};
        use std::process::{Command, Stdio};

        let mut out = std::io::stdout();
        if out.is_terminal() {
            let _ = write!(out, "\x07");
            let _ = out.flush();
            return;
        }
        for (cmd, args) in [
            ("canberra-gtk-play", &["-i", "bell"][..]),
            ("paplay", &["/usr/share/sounds/freedesktop/stereo/bell.oga"][..]),
        ] {
            if Command::new(cmd)
                .args(args)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .is_ok()
            {
                return;
            }
        }
        let _ = write!(out, "\x07");
        let _ = out.flush();
    }
}

impl AgeGui 
{
    pub(crate) fn clear_progress(&mut self) {
        self.progress = None;
        self.progress_rx = None;
        self.job_result_rx = None;
    }

    pub(crate) fn password_meets_requirements(pw: &str) -> bool
    {
        pw.len() >= 8
        && pw.chars().any(|c| c.is_ascii_lowercase())
        && pw.chars().any(|c| c.is_ascii_uppercase())
        && pw.chars().any(|c| c.is_ascii_digit())
        && pw.chars().any(|c| !c.is_ascii_alphanumeric())
    }

    /// Comprueba la contraseña maestra ya confirmada (almacenada en master_password).
    pub(crate) fn has_valid_master_password(&self) -> bool
    {
        Self::password_meets_requirements(self.master_password.expose_secret())
    }

    /// Comprueba la entrada temporal del diálogo (antes de confirmar).
    pub(crate) fn has_valid_password_input(&self) -> bool
    {
        Self::password_meets_requirements(&self.password_input)
    }
    pub(crate) fn mostrar_requisito(ui: &mut egui::Ui, cumplido: bool, texto: &str,)
    { //requisitos de la contraseña maestra
        if cumplido {
            ui.colored_label(egui::Color32::DARK_GREEN, format!("   ✓ {}", texto),);
        } else {
            ui.colored_label(egui::Color32::RED, format!("   ✗ {}", texto),);
        }
    }

    pub(crate) fn clear_autoload_data( &mut self,)
    {
        self.last_button = self.i18n.tr("b_clear_local_content");
        let age_dir = crypto::app_dir();
        match std::fs::remove_dir_all(&age_dir)
        {
            Ok(_) => {   
                self.public_key.clear();
                self.private_key = AgePrivateKey::new(String::new());
                self.signing_public_key.clear();
                self.signing_private_key = SigningPrivateKey::new(String::new());
                self.temp_private_key.clear();
                self.temp_signing_private_key.clear();
                self.contacts.clear();
                self.identity_source = IdentitySource::None;
                self.identity_path = None;
                self.contacts_path = None;
                self.selected_contact = usize::MAX;
                self.selected_recipient_indices.clear();
                self.selected_recipient_name.clear();
                self.selected_recipient_email.clear();
                self.recipient_public_key.clear();
                self.recipient_signing_public_key.clear();
                self.multiple_recipients = false;
                self.include_self = false;
                self.status = self.i18n.tr("stat_local_data_deleted")
            }
            Err(e) => {
                self.status = format!("{}: {}", self.i18n.tr("error"), self.translate_error(&e.to_string()));
                zumbido();
            }
        }
    }

    fn check_autoload_identity(&mut self,)
    { //detecta si existe identidad cifrada
        let file = crypto::app_dir().join("identity.agejson");
        if file.exists()
        {
            self.autoload_pending = true;
            self.autoload_identity_file = Some(file.display().to_string());
            self.show_password_dialog = true;
            self.encrypt_identity = true;
        }
    }
    pub(crate) fn load_autoload_identity(&mut self,)
    {
        let Some(path) = &self.autoload_identity_file
        else {
            return;
        };
        match crypto::load_identity_json( path,
            self.password_input.as_str(), )
        {
            Ok((public_key, private_key, signing_pub, signing_priv)) => {
                self.public_key = AgePublicKey::new(public_key);
                self.private_key = AgePrivateKey::new(private_key);
                self.temp_private_key.clear();
                self.signing_public_key = SigningPublicKey::new(signing_pub);
                self.signing_private_key = SigningPrivateKey::new(signing_priv);
                self.temp_signing_private_key.clear();
                let plain_path = crypto::default_identity_path();
                if std::path::Path::new(&plain_path).exists()
                {
                    let _ = std::fs::remove_file(&plain_path);
                }
                self.identity_source = IdentitySource::EncryptedFile;
                self.identity_path = Some(path.clone());
                self.status = self.i18n.tr("stat_encrypted_identity_loaded");
                self.autoload_pending = false;
                self.show_password_dialog = false;
            }
            Err(e) => {
                self.status = format!("{}: {}", self.i18n.tr("error"), self.translate_error(&e.to_string()));
                zumbido();
            }
        }
    }
}

impl Default for AgeGui
{ 
    fn default() -> Self
    {
        let encrypted_identity_exists = crypto::encrypted_identity_exists();

        let mut signing_public_key = SigningPublicKey::new(String::new());
        let mut signing_private_key = SigningPrivateKey::new(String::new());
        let (public_key, private_key, identity_source, identity_path, ) 
            = if encrypted_identity_exists 
        {
            ( AgePublicKey::new(String::new()),
             AgePrivateKey::new(String::new()),
             IdentitySource::None,
             None, )
        }
        else {
            let identity = crypto::autoload_identity();

            if let Some((public_key, private_key, signing_pub, signing_priv, )) = identity 
            {
                signing_public_key = SigningPublicKey::new(signing_pub);
                signing_private_key = SigningPrivateKey::new(signing_priv);
                ( AgePublicKey::new(public_key),
                AgePrivateKey::new(private_key),
                IdentitySource::AutoLoaded,
                Some(crypto::default_identity_path()), )
            } else {
                (AgePublicKey::new(String::new()),
                AgePrivateKey::new(String::new()),
                IdentitySource::None,
                None, )
            }
        };

        Self
        {
            public_key,
            private_key,
            signing_public_key,
            signing_private_key,
            show_signing_keys: false,

            show_private_key: false,
            show_modal_textbox: false,

            recipient_public_key: AgePublicKey::new(String::new()),
            recipient_signing_public_key: SigningPublicKey::new(String::new()),

            selected_file: String::new(),

            status: String::new(),

            contacts: crypto::autoload_contacts(),

            edit_contact_name: String::new(),
            edit_contact_email: String::new(),
            edit_contact_public_key: String::new(),
            edit_contact_signing_key: String::new(),
            show_contact_signing: false,

            selected_contact: 0,

            selected_recipient_name: String::new(),

            selected_recipient_email: String::new(),

            multiple_recipients: false,
            include_self: false,
            selected_recipient_indices: Vec::new(),
            passphrase_mode: false,
            file_passphrase: String::new(),
            ascii_armor: false,

            show_delete_contact_dialog: false,

            contact_pending_delete: None,

            show_add_contact_dialog: false,
            add_contact_name: String::new(),
            add_contact_email: String::new(),
            add_contact_public_key: String::new(),
            add_contact_signing_key: String::new(),

            show_edit_contact_dialog: false,
            edit_contact_index: None,
            edit_contact_had_signing: false,
            edit_dlg_name: String::new(),
            edit_dlg_email: String::new(),
            edit_dlg_public_key: String::new(),
            edit_dlg_signing_key: String::new(),

            encrypt_identity: false,

            show_password_dialog: encrypted_identity_exists,

            master_password: SecretString::new(String::new().into()),
            password_input: String::new(),
            confirm_password_input: String::new(),

            identity_source,
            identity_path,

            contacts_path: None,

            show_clear_autoload_dialog: false,
            show_exit_dialog: false,

            autoload_pending: encrypted_identity_exists,

            autoload_identity_file: if encrypted_identity_exists
            { Some(crypto::default_identity_json_path())
            } else { None
            },

            last_button: String::new(),

            last_directory: None,
            temp_private_key: String::new(),
            temp_signing_private_key: String::new(),
            i18n: I18n::default(),
            progress: None,
            progress_rx: None,
            job_result_rx: None,
            file_queue: Vec::new(),
            last_output_path: None,
            recent_files: VecDeque::new(),
        }
    }
} 

impl eframe::App for AgeGui 
{
    fn ui( // contiene anterior update
        &mut self, 
        ui: &mut egui::Ui,  
        _frame: &mut eframe::Frame, ) 
    { 
        let ctx = ui.ctx().clone();

        // Actualizar progreso desde el hilo en segundo plano
        if let Some(rx) = &self.progress_rx {
            while let Ok(p) = rx.try_recv() {
                self.progress = Some(p);
                ctx.request_repaint();
            }
        }
        let job_result = self.job_result_rx.as_ref().and_then(|rx| rx.try_recv().ok());
        if let Some(result) = job_result {
            match result {
                Ok(output) => self.note_finished_job(&output),
                Err(e) => {
                    self.status = format!("{}: {}", self.i18n.tr("error"), self.translate_error(&e));
                    zumbido();
                    self.clear_progress();
                }
            }
            self.progress_rx = None;
            self.job_result_rx = None;
            ctx.request_repaint();
        }

        self.handle_dropped_file(&ctx);
        if self.progress_rx.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
            //ctx.request_repaint_after(std::time::Duration::from_secs(1));
        } else {
            ctx.request_repaint_after(std::time::Duration::from_secs(10));
        }

        ctx.global_style_mut(|style| 
        { // inicio del estilo principal
            style.visuals.override_text_color = Some(
                egui::Color32::BLACK);
            style.spacing.button_padding = 
                egui::vec2(12.0, 5.0);
            style.visuals.widgets.inactive.bg_fill = 
                egui::Color32::from_rgb(255, 228, 120);//(52, 120, 246);
            style.visuals.widgets.hovered.bg_fill =
                egui::Color32::from_rgb(255, 228, 120);//(72, 140, 245);
            style.visuals.widgets.active.bg_fill =
                egui::Color32::from_rgb(32, 100, 220);

            style.visuals.widgets.inactive.corner_radius =
                egui::CornerRadius::same(8);
            style.visuals.widgets.hovered.corner_radius =
                egui::CornerRadius::same(8);
            style.visuals.widgets.active.corner_radius =
                egui::CornerRadius::same(8);

            style.visuals.widgets.active.bg_stroke =
                egui::Stroke::new(0.5, egui::Color32::GREEN);
            style.visuals.widgets.inactive.bg_stroke =
                egui::Stroke::new(1.0, egui::Color32::GRAY);

            style.visuals.widgets.inactive.fg_stroke.color =
                egui::Color32::BLACK;
            style.visuals.widgets.hovered.fg_stroke.color =
                egui::Color32::BLACK;
            style.visuals.widgets.active.fg_stroke.color =
               egui::Color32::from_rgb(255, 44, 60);
        }); // final de estilo global

        // Forzar fondo claro de la ventana para evitar franjas
        ui.ctx().style_mut_of(egui::Theme::Light, |style| {
            style.visuals.panel_fill = egui::Color32::from_rgb(245, 245, 245);
            style.visuals.window_fill = egui::Color32::from_rgb(245, 245, 245);
        });

        egui::CentralPanel::default()
            .frame(egui::Frame::new()
            .fill(egui::Color32::from_rgb(245, 245, 245)))
            .show(ui, |ui| 
        { 

            let menu_frame = egui::Frame::new()
                 .fill(egui::Color32::from_rgb(245, 245, 245))
                 .inner_margin(egui::Margin::symmetric(4, 2));
            menu_frame.show(ui, |ui| {
                self.draw_menu(ui);
            });

             let status_bar_height = 32.0;
             let available = ui.available_size();
             egui::ScrollArea::vertical()
                .max_height(available.y - status_bar_height)
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                .show(ui, |ui| 
            {
            egui::ScrollArea::horizontal()
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                .show(ui, |ui| 
            {
                egui::Frame {inner_margin: egui::Margin { left: 0, right: 0, top: 0, bottom: 0,},
                    ..Default::default() }.show(ui, |ui| 
                { //   ======== inicio del área para el formulario ========
                    
                    ui.add(egui::Separator::default().spacing(1.0).grow(8.0));
                    ui.add(egui::Separator::default().spacing(1.0).grow(8.0));

                    self.draw_identity_section(ui);
                    
                    ui.add(egui::Separator::default().spacing(1.0).grow(8.0));
                    ui.add(egui::Separator::default().spacing(1.0).grow(8.0));
                    ui.add_space(4.0);//separador vertical (interlineado)
                    ui.horizontal(|ui| {//----- mantenimiento de identidad actual
                        ui.label("    ");
                        if ui.add_enabled(self.can_save_identity(),
                            egui::Button::new(self.i18n.tr("b_save_unattend")) )
                            .clicked()
                        {
                            self.save_current_identity();
                        }
                        ui.label(" (✍️ ⊕ 🔐)");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| 
                        {
                            ui.label("    ");
                            if ui.add_enabled(self.has_loaded_identity(),
                                egui::Button::new(self.i18n.tr("b_close_identity")) ).clicked()
                            {
                                self.clear_loaded_identity();
                            }
                            if ui.button(self.i18n.tr("b_clear_local_content")).clicked()
                            {
                                self.show_clear_autoload_dialog = true;
                            }
                        } );    
                    } );
                    //ui.add_space(4.0);
                    ui.add(egui::Separator::default().spacing(1.0).grow(8.0));
                    ui.add(egui::Separator::default().spacing(1.0).grow(8.0));

                    self.draw_recipients_section(ui);

                    ui.add( egui::Separator::default().spacing(1.0).grow(8.0));
                    ui.add( egui::Separator::default().spacing(1.0).grow(8.0));

                    self.draw_doc_process_section(ui);
                } ); // ======== final del área para el formulario  ========
            });
            }); 

            // ── Barra de estado (fija en la parte inferior) ──
            self.draw_status_bar(ui);

        } ); // final del panel

        if self.show_password_dialog 
        {//---- Ventana modal para pedir contraseña maestra ----
            let _ = egui::Window::new(self.i18n.tr("password_dialog_title"));
            self.show_master_password_dialog(&ctx);
        }
        if self.show_delete_contact_dialog
        {//---- Diálogo para confirmar eliminación de contacto ----
            self.show_delete_contact_dialog(&ctx);
        }
        if self.show_clear_autoload_dialog
        {
            self.show_clear_autoload_dialog(&ctx);
        }
        if self.show_exit_dialog
        {
            self.show_exit_dialog(&ctx);
        }
        if self.show_add_contact_dialog
        {//---- Diálogo para añadir contacto
            self.show_add_contact_dialog(&ctx);
        }
        if self.show_edit_contact_dialog
        {//---- Diálogo para editar contacto existente
            self.show_edit_contact_dialog(&ctx);
        }
    }
}