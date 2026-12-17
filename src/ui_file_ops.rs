use crate::ui::SoundKind;
use crate::ui::AgeGui;
use crate::crypto;

fn batch_result(outputs: &[String]) -> String {
    if outputs.len() <= 1 {
        outputs.first().cloned().unwrap_or_default()
    } else {
        format!(
            "batch\n{}\n{}",
            outputs.len(),
            outputs.last().cloned().unwrap_or_default()
        )
    }
}

/// Crea un emisor de progreso que escala el avance de un archivo individual
/// al rango global [start, end] del lote.
fn scaled_progress(
    overall: std::sync::mpsc::Sender<f32>,
    index: usize,
    total: usize,
) -> std::sync::mpsc::Sender<f32> {
    let (tx, rx) = std::sync::mpsc::channel();
    let start = index as f32 / total as f32;
    let end = (index + 1) as f32 / total as f32;
    std::thread::spawn(move || {
        while let Ok(p) = rx.recv() {
            let scaled: f32 = start + p * (end - start);
            let _ = overall.send(scaled.min(0.99));
        }
    });
    tx
}

/// Calcula la ruta de salida en la carpeta `nombre_age` (función libre para uso en hilos).
fn folder_mode_output(input: &str, src_folder: &str, is_encrypt: bool) -> String {
    let src = std::path::Path::new(src_folder);
    let input_path = std::path::Path::new(input);
    if let Ok(rel) = input_path.strip_prefix(src) {
        let parent = src.parent().unwrap_or(std::path::Path::new(""));
        let folder_name = src.file_name().and_then(|n| n.to_str()).unwrap_or("output");
        let dest_root = parent.join(format!("{}_age", folder_name));
        let dest = dest_root.join(rel);
        if is_encrypt {
            let with_age = format!("{}.age", dest.display());
            if let Some(parent_dir) = std::path::Path::new(&with_age).parent() {
                let _ = std::fs::create_dir_all(parent_dir);
            }
            return with_age;
        } else {
            let base = if dest.extension().and_then(|e| e.to_str()) == Some("age") {
                dest.with_extension("")
            } else {
                dest
            };
            if let Some(parent_dir) = base.parent() {
                let _ = std::fs::create_dir_all(parent_dir);
            }
            return base.display().to_string();
        }
    }
    if is_encrypt {
        crypto::unique_encrypted_filename(&format!("{}.age", input))
    } else {
        let base = crypto::decrypted_base_filename(input);
        crypto::unique_decrypted_filename(&base)
    }
}

/// Comando de operación sobre el archivo seleccionado (patrón Command).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FileCommand {
    Encrypt,
    Decrypt,
    EncryptAndSign,
    SignOnly,
    Verify,
}

impl FileCommand {
    /// Clave i18n del nombre del comando.
    pub fn label_key(self) -> &'static str {
        match self {
            FileCommand::Encrypt => "encrypt",
            FileCommand::Decrypt => "decrypt",
            FileCommand::EncryptAndSign => "encrypt_and_sign",
            FileCommand::SignOnly => "sign_only",
            FileCommand::Verify => "verify_signature",
        }
    }
}

impl AgeGui {
    /// Ejecuta un comando de archivo (punto de entrada único del patrón Command).
    pub(crate) fn execute_file_command(&mut self, cmd: FileCommand) {
        self.last_button = self.i18n.tr(cmd.label_key());
        match cmd {
            FileCommand::Encrypt => self.encrypt_selected_file(),
            FileCommand::Decrypt => self.decrypt_selected_file(),
            FileCommand::EncryptAndSign => self.encrypt_and_sign_selected_file(),
            FileCommand::SignOnly => self.sign_only_selected_file(),
            FileCommand::Verify => self.verify_selected_file(),
        }
    }


    pub(crate) fn update_multi_status(&mut self)
    {
        //self.last_button.clear();
        let count = self.selected_recipient_indices.len();
        if count == 0 {
            self.selected_recipient_name.clear();
            self.selected_recipient_email.clear();
            self.recipient_public_key.clear();
            self.recipient_signing_public_key.clear();
        }
    }

    pub(crate) fn push_recent(&mut self, path: &str) {
        if path.is_empty() { return; }
        self.recent_files.retain(|p| p != path);
        self.recent_files.push_front(path.to_string());
        while self.recent_files.len() > 8 {
            self.recent_files.pop_back();
        }
    }

    pub(crate) fn paths_to_process(&self) -> Vec<String> {
        if self.file_queue.len() > 1 {
            self.file_queue.clone()
        } else if !self.selected_file.is_empty() {
            vec![self.selected_file.clone()]
        } else {
            self.file_queue.clone()
        }
    }

    pub(crate) fn set_input_files(&mut self, files: Vec<std::path::PathBuf>) {
        let files: Vec<String> = files
            .into_iter()
            .map(|p| p.display().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if files.is_empty() {
            return;
        }
        if let Some(first) = files.first() {
            self.remember_directory(std::path::Path::new(first));
        }
        self.selected_file = files[0].clone();
        self.file_queue = files;
        let n = self.file_queue.len();
        self.status = if n == 1 {
            format!("{}: {}", self.i18n.tr("ok"), self.selected_file)
        } else {
            self.i18n.tr("files_selected").replace("{}", &n.to_string())
        };
    }

    pub(crate) fn selection_label(&self) -> String {
        if self.file_queue.len() > 1 {
            let names = self.file_queue.iter().map(|p| {
                std::path::Path::new(p)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(p)
            }).collect::<Vec<_>>().join(" · ");
            format!(
                "{} — {}",
                self.i18n.tr("files_selected").replace("{}", &self.file_queue.len().to_string()),
                names
            )
        } else {
            self.selected_file.clone()
        }
    }

    pub(crate) fn note_finished_job(&mut self, raw: &str) {
        if let Some(rest) = raw.strip_prefix("batch\n") {
            let mut lines = rest.splitn(2, '\n');
            let n = lines.next().unwrap_or("0").to_string();
            let path = lines.next().unwrap_or("").to_string();
            self.last_output_path = if path.is_empty() { None } else { Some(path.clone()) };
            self.status = format!(
                "{}: {}",
                self.i18n.tr("stat_batch_done").replace("{}", &n),
                path
            );
        } else {
            let path = raw.split(" (+ ").next().unwrap_or(raw).trim().to_string();
            if !path.is_empty() {
                self.last_output_path = Some(path);
            }
            self.status = format!("{}: {}", self.i18n.tr("ok"), raw);
            // Mensaje más detallado si es un solo archivo
            if let Some(path) = self.last_output_path.as_ref() {
                if let Ok(meta) = std::fs::metadata(path) {
                    let size_kb = meta.len() as f64 / 1024.0;
                    self.status = format!("{}: {} ({:.1} KB)", self.i18n.tr("ok"), path, size_kb);
                }
            }
        }
        self.play_sound_kind(SoundKind::Success);
        for p in self.file_queue.clone() {
            self.push_recent(&p);
        }
        if let Some(path) = self.last_output_path.clone() {
            self.push_recent(&path);
        }
        self.clear_progress();
    }

    pub(crate) fn encrypt_selected_file(&mut self)
    {
        self.last_button = self.i18n.tr("b_encrypt");
        if self.selected_file.is_empty()
        {
            self.status = self.i18n.tr("select_file_first");
            self.play_sound_kind(SoundKind::Error);
            self.clear_progress();
            return;
        }
        let passphrase = if self.passphrase_mode {
            if self.file_passphrase.is_empty() {
                self.status = self.i18n.tr("err_passphrase_required");
                self.play_sound_kind(SoundKind::Error);
                self.clear_progress();
                return;
            }
            Some(self.file_passphrase.clone())
        } else {
            None
        };
        let recipients = if passphrase.is_some() {
            Vec::new()
        } else if self.multiple_recipients 
        {
            let mut keys: Vec<String> = self.selected_recipient_indices.iter()
                .filter_map(|&i| self.contacts.get(i))
                .map(|c| c.public_key.clone())
                .collect();
            if self.include_self && !self.public_key.is_empty() {
                keys.push(self.public_key.to_string());
            }
            keys
        } else {
            if self.recipient_public_key.is_empty() {
                self.status = self.i18n.tr("select_recipient_first");
                self.play_sound_kind(SoundKind::Error);
                self.clear_progress();
                return;
            }
            vec![self.recipient_public_key.to_string()]
        };
        if passphrase.is_none() && recipients.is_empty() {
            self.status = self.i18n.tr("select_recipient_first");
            self.play_sound_kind(SoundKind::Error);
            self.clear_progress();
            return;
        }

        let inputs = self.paths_to_process();
        let folder_src = self.selected_folder.clone();
        let armor = self.ascii_armor;
        let (progress_tx, progress_rx) = std::sync::mpsc::channel();
        let (result_tx, result_rx) = std::sync::mpsc::channel();
        let (file_tx, file_rx) = std::sync::mpsc::channel();

        self.progress = Some(0.0);
        self.progress_rx = Some(progress_rx);
        self.job_result_rx = Some(result_rx);
        self.current_file_rx = Some(file_rx);
        let cancel = self.cancel_flag.clone();
        cancel.store(false, std::sync::atomic::Ordering::Relaxed);
        let n_files = inputs.len();
        let n_recips = recipients.len();
        let armor_note = if armor { format!(" ({})", self.i18n.tr("ascii_armor")) } else { String::new() };
        self.status = if n_files > 1 {
            format!("{} {} {} {}",
                self.i18n.tr("progress_encrypting"),
                n_files,
                self.i18n.tr("files_selected").replace("{}", ""),
                if n_recips > 0 { format!("({} dest.){}", n_recips, armor_note) } else { armor_note }
            )
        } else {
            self.i18n.tr("progress_encrypting")
        };

        let encrypt_text =
            self.i18n.tr("stat_encryting").to_string();

        std::thread::spawn(move || {
            if inputs.len() <= 1 {
                let input = inputs.first().map(|s| s.as_str()).unwrap_or("");
                let output = if let Some(ref src) = folder_src {
                    folder_mode_output(input, src, true)
                } else {
                    crypto::unique_encrypted_filename(&format!("{}.age", input))
                };
                match crypto::encrypt_file_with_options(input, &output, &recipients, passphrase.as_deref(), armor, None, Some(progress_tx), Some(&cancel))
                {
                    Ok(_) => { let _ = result_tx.send(Ok(output)); }
                    Err(e) => { let _ = result_tx.send(Err(format!("{}: {}", input, e))); }
                }
                return;
            }
            let total = inputs.len();
            let mut outputs = Vec::new();
            for (i, input) in inputs.iter().enumerate() {
                if cancel.load(std::sync::atomic::Ordering::Relaxed) {
                    let _ = result_tx.send(Err("cancelled".into()));
                    return;
                }
                let file_name = std::path::Path::new(input)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(input);
                //let _ = file_tx.send(format!("Cifrando {}/{}: {}", i + 1, total, file_name));
                let _ = file_tx.send(format!("{} {}/{}: {}", 
                    encrypt_text, i + 1, total, file_name));
                let _ = progress_tx.send(i as f32 / total as f32);
                let per_file_tx = scaled_progress(progress_tx.clone(), i, total);
                let output = if let Some(ref src) = folder_src {
                    folder_mode_output(input, src, true)
                } else {
                    crypto::unique_encrypted_filename(&format!("{}.age", input))
                };
                match crypto::encrypt_file_with_options(input, &output, &recipients, passphrase.as_deref(), armor, None, Some(per_file_tx), Some(&cancel))
                {
                    Ok(_) => outputs.push(output),
                    Err(e) => {
                        let _ = result_tx.send(Err(format!("{}: {}", input, e)));
                        return;
                    }
                }
            }
            let _ = result_tx.send(Ok(batch_result(&outputs)));
            let _ = progress_tx.send(1.0);
            
        });
    }

    pub(crate) fn decrypt_selected_file(&mut self,)
    {
        self.last_button = self.i18n.tr("b_decrypt");
        if self.selected_file.is_empty()
        {
            self.status = self.i18n.tr("select_file_first");
            self.play_sound_kind(SoundKind::Error);
            self.clear_progress();
            return;
        }
        let inputs = self.paths_to_process();
        let folder_src = self.selected_folder.clone();
        let private_key = self.private_key.as_str().to_string();
        let passphrase = if self.file_passphrase.is_empty() {
            None
        } else {
            Some(self.file_passphrase.clone())
        };

        let (progress_tx, progress_rx) = std::sync::mpsc::channel();
        let (result_tx, result_rx) = std::sync::mpsc::channel();
        let (file_tx, file_rx) = std::sync::mpsc::channel();

        self.progress = Some(0.0);
        self.progress_rx = Some(progress_rx);
        self.job_result_rx = Some(result_rx);
        self.current_file_rx = Some(file_rx);
        let cancel = self.cancel_flag.clone();
        cancel.store(false, std::sync::atomic::Ordering::Relaxed);
        let n_files = inputs.len();
        self.status = if n_files > 1 {
            format!("{} {}", self.i18n.tr("progress_decrypting"), n_files)
        } else {
            self.i18n.tr("progress_decrypting")
        };

        let decrypt_text =
            self.i18n.tr("stat_decryting").to_string();

        std::thread::spawn(move || {
            if inputs.len() <= 1 {
                let input = inputs.first().map(|s| s.as_str()).unwrap_or("");
                let base_output = crypto::decrypted_base_filename(input);
                let output = crypto::unique_decrypted_filename(&base_output);
                match crypto::decrypt_file_auto(input, &output, Some(&private_key), passphrase.as_deref(), Some(progress_tx), Some(&cancel))
                {
                    Ok(_) => { let _ = result_tx.send(Ok(output)); }
                    Err(e) => { let _ = result_tx.send(Err(format!("{}: {}", input, e))); }
                }
                return;
            }
            let total = inputs.len();
            let mut outputs = Vec::new();
            for (i, input) in inputs.iter().enumerate() {
                if cancel.load(std::sync::atomic::Ordering::Relaxed) {
                    let _ = result_tx.send(Err("cancelled".into()));
                    return;
                }
                let file_name = std::path::Path::new(input)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(input);
                //let _ = file_tx.send(format!("Descifrando {}/{}: {}", i + 1, total, file_name));
                let _ = file_tx.send(format!("{} {}/{}: {}", 
                    decrypt_text, i + 1, total, file_name));
                let _ = progress_tx.send(i as f32 / total as f32);
                let per_file_tx = scaled_progress(progress_tx.clone(), i, total);
                let base_output = crypto::decrypted_base_filename(input);
                let output = crypto::unique_decrypted_filename(&base_output);
                match crypto::decrypt_file_auto(input, &output, Some(&private_key), passphrase.as_deref(), Some(per_file_tx), Some(&cancel))
                {
                    Ok(_) => outputs.push(output),
                    Err(e) => {
                        let _ = result_tx.send(Err(format!("{}: {}", input, e)));
                        return;
                    }
                }
            }
            let _ = result_tx.send(Ok(batch_result(&outputs)));
            let _ = progress_tx.send(1.0);
            
        });
    }


    pub(crate) fn encrypt_and_sign_selected_file(&mut self)
    {
        self.last_button = self.i18n.tr("b_encrypt_and_sign");
        if self.selected_file.is_empty()
        {
            self.status = self.i18n.tr("select_file_first");
            self.play_sound_kind(SoundKind::Error);
            self.clear_progress();
            return;
        }
        if self.signing_private_key.as_str().is_empty()
        {
            self.status = self.i18n.tr("no_signing_key");
            self.play_sound_kind(SoundKind::Error);
            self.clear_progress();
            return;
        }

        let passphrase = if self.passphrase_mode {
            if self.file_passphrase.is_empty() {
                self.status = self.i18n.tr("err_passphrase_required");
                self.play_sound_kind(SoundKind::Error);
                self.clear_progress();
                return;
            }
            Some(self.file_passphrase.clone())
        } else {
            None
        };
        let recipients = if passphrase.is_some() {
            Vec::new()
        } else if self.multiple_recipients 
        {
            let mut keys: Vec<String> = self.selected_recipient_indices.iter()
                .filter_map(|&i| self.contacts.get(i))
                .map(|c| c.public_key.clone())
                .collect();
            if self.include_self && !self.public_key.is_empty() {
                keys.push(self.public_key.to_string());
            }
            keys
        } else {
            if self.recipient_public_key.is_empty() {
                self.status = self.i18n.tr("select_recipient_first");
                self.play_sound_kind(SoundKind::Error);
                self.clear_progress();
                return;
            }
            vec![self.recipient_public_key.to_string()]
        };
        if passphrase.is_none() && recipients.is_empty() {
            self.status = self.i18n.tr("select_recipient_first");
            self.play_sound_kind(SoundKind::Error);
            self.clear_progress();
            return;
        }

        let inputs = self.paths_to_process();
        let folder_src = self.selected_folder.clone();
        let signing_key = self.signing_private_key.as_str().to_string();
        let armor = self.ascii_armor;

        let (progress_tx, progress_rx) = std::sync::mpsc::channel();
        let (result_tx, result_rx) = std::sync::mpsc::channel();
        let (file_tx, file_rx) = std::sync::mpsc::channel();

        self.progress = Some(0.0);
        self.progress_rx = Some(progress_rx);
        self.job_result_rx = Some(result_rx);
        self.current_file_rx = Some(file_rx);
        let cancel = self.cancel_flag.clone();
        cancel.store(false, std::sync::atomic::Ordering::Relaxed);
        self.status = self.i18n.tr("progress_encrypting");

        let encrypt_sign_text =
            self.i18n.tr("stat_encrytint_signing").to_string();

        std::thread::spawn(move || {
            if inputs.len() <= 1 {
                let input = inputs.first().map(|s| s.as_str()).unwrap_or("");
                let output = if let Some(ref src) = folder_src {
                    folder_mode_output(input, src, true)
                } else {
                    crypto::unique_encrypted_filename(&format!("{}.age", input))
                };
                match crypto::encrypt_file_with_options(input, &output, &recipients, passphrase.as_deref(), armor, None, Some(progress_tx), Some(&cancel))
                {
                    Ok(_) => {
                        match crypto::sign_file(&output, &signing_key) {
                            Ok(sig_path) => {
                                let _ = result_tx.send(Ok(format!("{} (+ {})", output, sig_path)));
                            }
                            Err(e) => {
                                let _ = result_tx.send(Err(format!("err_encrypt_ok_sign_fail: {}", e)));
                            }
                        }
                    }
                    Err(e) => { let _ = result_tx.send(Err(format!("{}: {}", input, e))); }
                }
                return;
            }
            let total = inputs.len();
            let mut outputs = Vec::new();
            for (i, input) in inputs.iter().enumerate() {
                if cancel.load(std::sync::atomic::Ordering::Relaxed) {
                    let _ = result_tx.send(Err("cancelled".into()));
                    return;
                }
                let file_name = std::path::Path::new(input)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(input);
                //let _ = file_tx.send(format!("Cifrando+firmando {}/{}: {}", i + 1, total, file_name));
                let _ = file_tx.send(format!("{} {}/{}: {}", 
                    encrypt_sign_text, i + 1, total, file_name));
                let _ = progress_tx.send(i as f32 / total as f32);
                let per_file_tx = scaled_progress(progress_tx.clone(), i, total);
                let output = if let Some(ref src) = folder_src {
                    folder_mode_output(input, src, true)
                } else {
                    crypto::unique_encrypted_filename(&format!("{}.age", input))
                };
                match crypto::encrypt_file_with_options(input, &output, &recipients, passphrase.as_deref(), armor, None, Some(per_file_tx), Some(&cancel))
                {
                    Ok(_) => {
                        match crypto::sign_file(&output, &signing_key) {
                            Ok(_sig_path) => outputs.push(output),
                            Err(e) => {
                                let _ = result_tx.send(Err(format!("err_encrypt_ok_sign_fail: {}", e)));
                                return;
                            }
                        }
                    }
                    Err(e) => {
                        let _ = result_tx.send(Err(format!("{}: {}", input, e)));
                        return;
                    }
                }
            }
            let _ = result_tx.send(Ok(batch_result(&outputs)));
            let _ = progress_tx.send(1.0);
            
        });
    }

    pub(crate) fn sign_only_selected_file(&mut self)
    {
        self.last_button = self.i18n.tr("b_sign_only");
        if self.selected_file.is_empty()
        {
            self.status = self.i18n.tr("select_file_first");
            self.play_sound_kind(SoundKind::Error);
            return;
        }
        if self.signing_private_key.as_str().is_empty()
        {
            self.status = self.i18n.tr("no_signing_key");
            self.play_sound_kind(SoundKind::Error);
            return;
        }

        let inputs = self.paths_to_process();
        let signing_key = self.signing_private_key.as_str().to_string();
        let mut sigs = Vec::new();
        for input in &inputs {
            match crypto::sign_file(input, &signing_key) {
                Ok(sig_path) => sigs.push(sig_path),
                Err(e) => {
                    self.status = format!(
                        "{}: {}",
                        self.i18n.tr("error"),
                        self.translate_error(&e.to_string())
                    );
                    self.play_sound_kind(SoundKind::Error);
                    return;
                }
            }
        }
        if let Some(last) = sigs.last() {
            self.last_output_path = Some(last.clone());
        }
        self.status = if sigs.len() <= 1 {
            format!("{}: {}", self.i18n.tr("ok"), sigs.first().cloned().unwrap_or_default())
        } else {
            format!(
                "{}: {}",
                self.i18n.tr("stat_batch_done").replace("{}", &sigs.len().to_string()),
                sigs.last().cloned().unwrap_or_default()
            )
        };
        for input in &inputs {
            self.push_recent(input);
        }
        for sig in &sigs {
            self.push_recent(sig);
        }
    }

    pub(crate) fn verify_selected_file(&mut self)
    {
        self.last_button = self.i18n.tr("b_verify_signature");
        if self.selected_file.is_empty()
        {
            self.status = self.i18n.tr("select_file_first");
            self.play_sound_kind(SoundKind::Error);
            return;
        }
        let key = if !self.recipient_signing_public_key.is_empty() {
            self.recipient_signing_public_key.clone()
        } else {
            self.signing_public_key.clone()
        };
        if key.is_empty() {
            self.status = self.i18n.tr("no_signing_key");
            self.play_sound_kind(SoundKind::Error);
            return;
        }
        let inputs = self.paths_to_process();
        let mut verified = 0usize;
        for selected_file in inputs {
            let selected = std::path::Path::new(&selected_file);
            let (data_path, sig_path) = if selected_file.ends_with(".sig") {
                let data = selected_file.trim_end_matches(".sig").to_string();
                if !std::path::Path::new(&data).exists() {
                    self.status = format!("{}: {}",
                        self.i18n.tr("error"),
                        self.i18n.tr("err_data_file_not_found").replace("{}", &data));
                    self.play_sound_kind(SoundKind::Error);
                    return;
                }
                (data, selected_file.clone())
            } else {
                let primary_sig = format!("{}.sig", selected_file);
                let sig = if std::path::Path::new(&primary_sig).exists() {
                    primary_sig
                } else {
                    let parent = selected.parent().unwrap_or(std::path::Path::new(""));
                    let stem = selected.file_stem().and_then(|s| s.to_str()).unwrap_or("");
                    let alt1 = parent.join(format!("{}.sig", stem));
                    let alt2 = parent.join(format!("{}.age.sig", stem));
                    if alt1.exists() {
                        alt1.to_string_lossy().to_string()
                    } else if alt2.exists() {
                        alt2.to_string_lossy().to_string()
                    } else {
                        primary_sig
                    }
                };
                (selected_file.clone(), sig)
            };

            match crypto::verify_file(&data_path, &sig_path, &key) {
                Ok(true) => verified += 1,
                Ok(false) => {
                    self.status = format!("{}: {}", self.i18n.tr("signature_invalid"), data_path);
                    self.play_sound_kind(SoundKind::Error);
                    return;
                }
                Err(e) => {
                    self.status = format!("{}: {}",
                        self.i18n.tr("error"),
                        self.i18n.tr("err_verify_details")
                            .replacen("{}", &e.to_string(), 1)
                            .replacen("{}", &data_path, 1)
                            .replacen("{}", &sig_path, 1));
                    self.play_sound_kind(SoundKind::Error);
                    return;
                }
            }
        }
        self.status = if verified <= 1 {
            format!("{}: {}", self.i18n.tr("signature_valid"), self.selected_file)
        } else {
            self.i18n.tr("stat_batch_done").replace("{}", &verified.to_string())
        };
        self.play_sound_kind(SoundKind::Success);
    }

    pub(crate) fn select_file(&mut self,)
    {
        self.last_button = self.i18n.tr("b_select_file");
        if self.folder_mode {
            if let Some(folder) = self.file_dialog().pick_folder() {
                self.selected_folder = Some(folder.display().to_string());
                let files = self.collect_folder_files(&folder);
                if files.is_empty() {
                    self.status = self.i18n.tr("folder_no_files");
                    self.play_sound_kind(SoundKind::Error);
                } else {
                    self.set_input_files(files);
                    let out_name = format!("{}_age", folder.file_name().and_then(|n| n.to_str()).unwrap_or("output"));
                    self.status = format!(
                        "{}: {} — {}",
                        self.i18n.tr("folder_selected"),
                        folder.display(),
                        self.i18n.tr("folder_output_note").replace("{}", &out_name)
                    );
                }
            }
        } else if let Some(files) = self.file_dialog().pick_files() {
            self.selected_folder = None;
            self.set_input_files(files);
        }
    }

    /// Recorre la carpeta y devuelve los archivos que cumplen los filtros.
    fn collect_folder_files(&self, folder: &std::path::Path) -> Vec<std::path::PathBuf> {
        let mut result = Vec::new();
        let filter = self.folder_filter_ext.trim().trim_start_matches('.').to_lowercase();
        if let Ok(entries) = std::fs::read_dir(folder) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    // Recursión simple (un nivel adicional opcional; aquí recursivo completo)
                    result.extend(self.collect_folder_files(&path));
                    continue;
                }
                if !path.is_file() {
                    continue;
                }
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if self.folder_exclude_hidden && name.starts_with('.') {
                    continue;
                }
                if self.folder_exclude_encrypted && name.ends_with(".age") {
                    continue;
                }
                if !filter.is_empty() {
                    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                        if ext.to_lowercase() != filter {
                            continue;
                        }
                    } else {
                        continue;
                    }
                }
                result.push(path);
            }
        }
        result
    }

    /// Calcula la ruta de salida dentro de la carpeta `nombre_age` preservando la estructura relativa.
    pub(crate) fn folder_output_path(&self, input: &str, is_encrypt: bool) -> String {
        if let Some(src_folder) = &self.selected_folder {
            let src = std::path::Path::new(src_folder);
            let input_path = std::path::Path::new(input);
            if let Ok(rel) = input_path.strip_prefix(src) {
                let parent = src.parent().unwrap_or(std::path::Path::new(""));
                let folder_name = src.file_name().and_then(|n| n.to_str()).unwrap_or("output");
                let dest_root = parent.join(format!("{}_age", folder_name));
                let dest = dest_root.join(rel);
                if is_encrypt {
                    let with_age = format!("{}.age", dest.display());
                    // Crear directorios intermedios
                    if let Some(parent_dir) = std::path::Path::new(&with_age).parent() {
                        let _ = std::fs::create_dir_all(parent_dir);
                    }
                    return with_age;
                } else {
                    // Para descifrado, quitar .age si existe
                    let base = if dest.extension().and_then(|e| e.to_str()) == Some("age") {
                        dest.with_extension("")
                    } else {
                        dest
                    };
                    if let Some(parent_dir) = base.parent() {
                        let _ = std::fs::create_dir_all(parent_dir);
                    }
                    return base.display().to_string();
                }
            }
        }
        // Fallback al comportamiento normal
        if is_encrypt {
            crypto::unique_encrypted_filename(&format!("{}.age", input))
        } else {
            let base = crypto::decrypted_base_filename(input);
            crypto::unique_decrypted_filename(&base)
        }
    }

    pub(crate) fn handle_dropped_file(&mut self, ctx: &egui::Context,)
    {
        let paths: Vec<std::path::PathBuf> = ctx.input(|i| {
            i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect()
        });
        if !paths.is_empty() {
            self.set_input_files(paths);
        }
    }
}
