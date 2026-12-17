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

    /// Modo carpeta: seleccionar y procesar una carpeta completa.
    pub(crate) folder_mode: bool,
    /// Mostrar diálogo de opciones de carpeta.
    pub(crate) show_folder_options_dialog: bool,
    /// Filtro de extensión (ej. "pdf", "txt"). Vacío = todos.
    pub(crate) folder_filter_ext: String,
    /// Excluir archivos ocultos.
    pub(crate) folder_exclude_hidden: bool,
    /// Excluir archivos ya cifrados (.age).
    pub(crate) folder_exclude_encrypted: bool,
    /// Carpeta de origen seleccionada (cuando folder_mode).
    pub(crate) selected_folder: Option<String>,

    pub(crate) show_delete_contact_dialog: bool,
    pub(crate) contact_pending_delete: Option<usize>,

    // Nuevos diálogos modales para contactos
    pub(crate) show_add_contact_dialog: bool,
    pub(crate) add_contact_name: String,
    pub(crate) add_contact_email: String,
    pub(crate) add_contact_public_key: String,
    pub(crate) add_contact_signing_key: String,

    pub(crate) show_edit_contact_dialog: bool,
    // QR dialogs
    pub(crate) show_create_my_qr_dialog: bool,
    pub(crate) my_qr_name: String,
    pub(crate) my_qr_email: String,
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
    /// Canal para recibir el nombre del archivo que se está procesando.
    pub(crate) current_file_rx: Option<std::sync::mpsc::Receiver<String>>,
    /// Bandera de cancelación cooperativa para operaciones en segundo plano.
    pub(crate) cancel_flag: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// Archivos elegidos a la vez (uno o varios).
    pub(crate) file_queue: Vec<String>,
    /// Último archivo generado, para abrir su carpeta.
    pub(crate) last_output_path: Option<String>,
    /// Historial reciente de archivos
    pub(crate) recent_files: VecDeque<String>,

    /// Modo de sonidos (Off, ErrorsOnly, SuccessAndErrors, All)
    pub(crate) sound_mode: SoundMode,
    /// Fuente de los sonidos: Custom (rodio) o System
    pub(crate) sound_source: SoundSource,
}

use rodio::{OutputStream, Sink, Source, source::SineWave};
use std::time::Duration;

/// Modo de reproducción de sonidos.
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub enum SoundMode {
    Off,
    ErrorsOnly,
    SuccessAndErrors,
    All,
}

impl Default for SoundMode {
    fn default() -> Self { SoundMode::ErrorsOnly }
}

/// Fuente de los sonidos.
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub enum SoundSource {
    Custom,   // tonos generados con rodio
    System,   // beeps del sistema operativo
}

impl Default for SoundSource {
    fn default() -> Self { SoundSource::Custom }
}

/// Tipo de evento sonoro.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SoundKind {
    Error,
    Success,
    Complete,
}

/// Carga las preferencias de sonido desde el directorio de configuración.
fn load_sound_settings() -> (SoundMode, SoundSource) {
    let path = crypto::config_dir().join("settings.json");
    if let Ok(content) = std::fs::read_to_string(&path) {
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&content) {
            let mode = json.get("sound_mode")
                .and_then(|v| serde_json::from_value(v.clone()).ok())
                .unwrap_or(SoundMode::ErrorsOnly);
            let source = json.get("sound_source")
                .and_then(|v| serde_json::from_value(v.clone()).ok())
                .unwrap_or(SoundSource::Custom);
            return (mode, source);
        }
    }
    (SoundMode::ErrorsOnly, SoundSource::Custom)
}

/// Guarda las preferencias de sonido.
pub(crate) fn save_sound_settings(mode: SoundMode, source: SoundSource) {
    let path = crypto::config_dir().join("settings.json");
    let json = serde_json::json!({
        "sound_mode": mode,
        "sound_source": source,
    });
    let _ = std::fs::write(path, serde_json::to_string_pretty(&json).unwrap_or_default());
}

/// Reproduce un tono personalizado con rodio (no bloqueante).
fn play_custom_tone(freq: f32, duration_ms: u64, amplify: f32) {
    std::thread::spawn(move || {
        if let Ok((_stream, stream_handle)) = OutputStream::try_default() {
            if let Ok(sink) = Sink::try_new(&stream_handle) {
                let source = SineWave::new(freq)
                    .take_duration(Duration::from_millis(duration_ms))
                    .amplify(amplify);
                sink.append(source);
                sink.sleep_until_end();
            }
        }
    });
}

/// Emite el beep del sistema (comportamiento original de zumbido).
fn play_system_beep() {
    #[cfg(windows)]{
        #[link(name = "user32")]
        unsafe extern "system" {
            fn MessageBeep(ty: u32) -> i32;
        }
        unsafe { MessageBeep(0xFFFF_FFFF); }
    }

    #[cfg(target_os = "macos")]{
        #[link(name = "AppKit", kind = "framework")]
        unsafe extern "C" {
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

/// Función principal de reproducción de sonidos.
/// Respeta el modo y la fuente configurados.
pub(crate) fn play_sound(mode: SoundMode, source: SoundSource, kind: SoundKind) {
    match mode {
        SoundMode::Off => return,
        SoundMode::ErrorsOnly if kind != SoundKind::Error => return,
        SoundMode::SuccessAndErrors if kind == SoundKind::Complete => return,
        _ => {}
    }

    match source {
        SoundSource::Custom => {
            match kind {
                SoundKind::Error => {
                    // Tono bajo + breve pausa + tono bajo (doble)
                    play_custom_tone(220.0, 180, 0.25);
                    std::thread::spawn(|| {
                        std::thread::sleep(Duration::from_millis(220));
                        play_custom_tone(180.0, 220, 0.22);
                    });
                }
                SoundKind::Success => {
                    play_custom_tone(880.0, 120, 0.18);
                }
                SoundKind::Complete => {
                    play_custom_tone(660.0, 200, 0.15);
                }
            }
        }
        SoundSource::System => {
            // Los beeps del sistema no permiten variar fácilmente el tono;
            // se emite el beep estándar para cualquier tipo (salvo Off).
            play_system_beep();
        }
    }
}

/// Compatibilidad: mantiene el nombre antiguo para errores (usa configuración global temporal).
/// Preferir play_sound desde métodos de AgeGui.
#[allow(dead_code)]
pub(crate) fn zumbido() {
    // Fallback de emergencia si se llama sin contexto de preferencias.
    // En la práctica todas las llamadas se sustituyen por self.play_sound_kind.
    play_sound(SoundMode::ErrorsOnly, SoundSource::System, SoundKind::Error);
}

impl AgeGui 
{
    pub(crate) fn clear_progress(&mut self) {
        self.progress = None;
        self.progress_rx = None;
        self.job_result_rx = None;
        self.current_file_rx = None;
        self.cancel_flag.store(false, std::sync::atomic::Ordering::Relaxed);
    }

    /// Solicita la cancelación de la operación en curso.
    pub(crate) fn request_cancel(&self) {
        self.cancel_flag.store(true, std::sync::atomic::Ordering::Relaxed);
    }

    /// Reproduce un sonido según el modo y la fuente configurados.
    pub(crate) fn play_sound_kind(&self, kind: SoundKind) {
        play_sound(self.sound_mode, self.sound_source, kind);
    }

    /// Guarda las preferencias de sonido actuales.
    pub(crate) fn save_sound_preferences(&self) {
        save_sound_settings(self.sound_mode, self.sound_source);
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
                self.play_sound_kind(SoundKind::Error);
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
                self.play_sound_kind(SoundKind::Success);
                self.autoload_pending = false;
                self.show_password_dialog = false;
            }
            Err(e) => {
                self.status = format!("{}: {}", self.i18n.tr("error"), self.translate_error(&e.to_string()));
                self.play_sound_kind(SoundKind::Error);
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
            folder_mode: false,
            show_folder_options_dialog: false,
            folder_filter_ext: String::new(),
            folder_exclude_hidden: true,
            folder_exclude_encrypted: true,
            selected_folder: None,


            show_delete_contact_dialog: false,

            contact_pending_delete: None,

            show_add_contact_dialog: false,
            add_contact_name: String::new(),
            add_contact_email: String::new(),
            add_contact_public_key: String::new(),
            add_contact_signing_key: String::new(),

            show_edit_contact_dialog: false,
            show_create_my_qr_dialog: false,
            my_qr_name: String::new(),
            my_qr_email: String::new(),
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
            current_file_rx: None,

            cancel_flag: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),

            file_queue: Vec::new(),
            last_output_path: None,
            recent_files: VecDeque::new(),
            sound_mode: {
                let (m, _) = load_sound_settings();
                m
            },
            sound_source: {
                let (_, s) = load_sound_settings();
                s
            },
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
        if let Some(rx) = &self.current_file_rx {
            while let Ok(name) = rx.try_recv() {
                self.status = name;
                ctx.request_repaint();
            }
        }
        let job_result = self.job_result_rx.as_ref().and_then(|rx| rx.try_recv().ok());
        if let Some(result) = job_result {
            match result {
                Ok(output) => self.note_finished_job(&output),
                Err(e) => {
                    if e.contains("cancelled") {
                        self.status = self.i18n.tr("stat_cancelled");
                    } else {
                        self.status = format!("{}: {}", self.i18n.tr("error"), self.translate_error(&e));
                        self.play_sound_kind(SoundKind::Error);
                    }
                    self.clear_progress();
                }
            }
            self.progress_rx = None;
            self.job_result_rx = None;
            self.current_file_rx = None;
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

            let menu_bg = egui::Color32::from_rgb(245, 245, 245);
            style.visuals.window_fill = menu_bg;
            style.visuals.panel_fill = menu_bg;
            style.visuals.faint_bg_color = menu_bg;
            style.visuals.extreme_bg_color = menu_bg;

            style.visuals.widgets.noninteractive.bg_fill = menu_bg; // títulos de ventanas

            //style.visuals.override_text_color = Some(egui::Color32::BLACK);
            style.visuals.override_text_color = Some(egui::Color32::from_rgb(44, 64, 79));
            style.spacing.button_padding = egui::vec2(12.0, 5.0);

            style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(255, 228, 120);
            style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(255, 228, 120);
            style.visuals.widgets.active.bg_fill = egui::Color32::from_rgb(32, 100, 220);

            style.visuals.widgets.inactive.weak_bg_fill = egui::Color32::from_rgb(245, 245, 245);
            style.visuals.widgets.hovered.weak_bg_fill = egui::Color32::from_rgb(245, 245, 245);
            style.visuals.widgets.active.weak_bg_fill = egui::Color32::from_rgb(200, 220, 200);

            style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(8);
            style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(8);
            style.visuals.widgets.active.corner_radius = egui::CornerRadius::same(8);

            style.visuals.widgets.active.bg_stroke = egui::Stroke::new(0.5, egui::Color32::RED);
            style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, egui::Color32::GRAY);

            style.visuals.widgets.inactive.fg_stroke.color = egui::Color32::BLACK;
            style.visuals.widgets.hovered.fg_stroke.color = egui::Color32::BLACK;
            style.visuals.widgets.active.fg_stroke.color = egui::Color32::from_rgb(255, 44, 60);

            style.visuals.widgets.open.bg_fill = egui::Color32::from_rgb(52, 120, 246);
            style.visuals.widgets.open.weak_bg_fill = egui::Color32::from_rgb(210, 210, 205);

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

            let is_focused = ui.ctx().input(|i| i.focused);
            let menu_bg = if is_focused {
                egui::Color32::from_rgb(222, 224, 226)
            } else {
                // Atenuado aproximado al perder el foco (ajusta el factor a tu gusto)
                egui::Color32::from_rgb(237, 239, 241)
            };
            let menu_frame = egui::Frame::new()
                 .fill(menu_bg)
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
        if self.show_create_my_qr_dialog {
            self.show_create_my_qr_dialog(&ctx);
        }
        if self.show_folder_options_dialog {
            self.show_folder_options_dialog(&ctx);
        }
    }
}
