use crate::ui::AgeGui;
use crate::ui::zumbido;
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
        }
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
        self.last_button = self.i18n.tr("encrypt");
        if self.selected_file.is_empty()
        {
            self.status = self.i18n.tr("select_file_first");
            zumbido();
            self.clear_progress();
            return;
        }
        let passphrase = if self.passphrase_mode {
            if self.file_passphrase.is_empty() {
                self.status = self.i18n.tr("err_passphrase_required");
                zumbido();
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
                zumbido();
                self.clear_progress();
                return;
            }
            vec![self.recipient_public_key.to_string()]
        };
        if passphrase.is_none() && recipients.is_empty() {
            self.status = self.i18n.tr("select_recipient_first");
            zumbido();
            self.clear_progress();
            return;
        }

        let inputs = self.paths_to_process();
        let armor = self.ascii_armor;
        let (progress_tx, progress_rx) = std::sync::mpsc::channel();
        let (result_tx, result_rx) = std::sync::mpsc::channel();

        self.progress = Some(0.0);
        self.progress_rx = Some(progress_rx);
        self.job_result_rx = Some(result_rx);
        self.status = self.i18n.tr("progress_encrypting");

        std::thread::spawn(move || {
            if inputs.len() <= 1 {
                let input = inputs.first().map(|s| s.as_str()).unwrap_or("");
                let output = crypto::unique_encrypted_filename(&format!("{}.age", input));
                match crypto::encrypt_file_with_options(input, &output, &recipients, passphrase.as_deref(), armor, None, Some(progress_tx))
                {
                    Ok(_) => { let _ = result_tx.send(Ok(output)); }
                    Err(e) => { let _ = result_tx.send(Err(format!("{}: {}", input, e))); }
                }
                return;
            }
            let total = inputs.len();
            let mut outputs = Vec::new();
            for (i, input) in inputs.iter().enumerate() {
                let _ = progress_tx.send(i as f32 / total as f32);
                let output = crypto::unique_encrypted_filename(&format!("{}.age", input));
                match crypto::encrypt_file_with_options(input, &output, &recipients, passphrase.as_deref(), armor, None, None)
                {
                    Ok(_) => outputs.push(output),
                    Err(e) => {
                        let _ = result_tx.send(Err(format!("{}: {}", input, e)));
                        return;
                    }
                }
            }
            let _ = progress_tx.send(1.0);
            let _ = result_tx.send(Ok(batch_result(&outputs)));
        });
    }

    pub(crate) fn decrypt_selected_file(&mut self,)
    {
        self.last_button = self.i18n.tr("decrypt");
        if self.selected_file.is_empty()
        {
            self.status = self.i18n.tr("select_file_first");
            zumbido();
            self.clear_progress();
            return;
        }
        let inputs = self.paths_to_process();
        let private_key = self.private_key.as_str().to_string();
        let passphrase = if self.file_passphrase.is_empty() {
            None
        } else {
            Some(self.file_passphrase.clone())
        };

        let (progress_tx, progress_rx) = std::sync::mpsc::channel();
        let (result_tx, result_rx) = std::sync::mpsc::channel();

        self.progress = Some(0.0);
        self.progress_rx = Some(progress_rx);
        self.job_result_rx = Some(result_rx);
        self.status = self.i18n.tr("progress_decrypting");

        std::thread::spawn(move || {
            if inputs.len() <= 1 {
                let input = inputs.first().map(|s| s.as_str()).unwrap_or("");
                let base_output = crypto::decrypted_base_filename(input);
                let output = crypto::unique_decrypted_filename(&base_output);
                match crypto::decrypt_file_auto(input, &output, Some(&private_key), passphrase.as_deref(), Some(progress_tx))
                {
                    Ok(_) => { let _ = result_tx.send(Ok(output)); }
                    Err(e) => { let _ = result_tx.send(Err(format!("{}: {}", input, e))); }
                }
                return;
            }
            let total = inputs.len();
            let mut outputs = Vec::new();
            for (i, input) in inputs.iter().enumerate() {
                let _ = progress_tx.send(i as f32 / total as f32);
                let base_output = crypto::decrypted_base_filename(input);
                let output = crypto::unique_decrypted_filename(&base_output);
                match crypto::decrypt_file_auto(input, &output, Some(&private_key), passphrase.as_deref(), None)
                {
                    Ok(_) => outputs.push(output),
                    Err(e) => {
                        let _ = result_tx.send(Err(format!("{}: {}", input, e)));
                        return;
                    }
                }
            }
            let _ = progress_tx.send(1.0);
            let _ = result_tx.send(Ok(batch_result(&outputs)));
        });
    }


    pub(crate) fn encrypt_and_sign_selected_file(&mut self)
    {
        self.last_button = self.i18n.tr("encrypt_and_sign");
        if self.selected_file.is_empty()
        {
            self.status = self.i18n.tr("select_file_first");
            zumbido();
            self.clear_progress();
            return;
        }
        if self.signing_private_key.as_str().is_empty()
        {
            self.status = self.i18n.tr("no_signing_key");
            zumbido();
            self.clear_progress();
            return;
        }

        let passphrase = if self.passphrase_mode {
            if self.file_passphrase.is_empty() {
                self.status = self.i18n.tr("err_passphrase_required");
                zumbido();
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
                zumbido();
                self.clear_progress();
                return;
            }
            vec![self.recipient_public_key.to_string()]
        };
        if passphrase.is_none() && recipients.is_empty() {
            self.status = self.i18n.tr("select_recipient_first");
            zumbido();
            self.clear_progress();
            return;
        }

        let inputs = self.paths_to_process();
        let signing_key = self.signing_private_key.as_str().to_string();
        let armor = self.ascii_armor;

        let (progress_tx, progress_rx) = std::sync::mpsc::channel();
        let (result_tx, result_rx) = std::sync::mpsc::channel();

        self.progress = Some(0.0);
        self.progress_rx = Some(progress_rx);
        self.job_result_rx = Some(result_rx);
        self.status = self.i18n.tr("progress_encrypting");

        std::thread::spawn(move || {
            if inputs.len() <= 1 {
                let input = inputs.first().map(|s| s.as_str()).unwrap_or("");
                let output = crypto::unique_encrypted_filename(&format!("{}.age", input));
                match crypto::encrypt_file_with_options(input, &output, &recipients, passphrase.as_deref(), armor, None, Some(progress_tx))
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
                let _ = progress_tx.send(i as f32 / total as f32);
                let output = crypto::unique_encrypted_filename(&format!("{}.age", input));
                match crypto::encrypt_file_with_options(input, &output, &recipients, passphrase.as_deref(), armor, None, None)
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
            let _ = progress_tx.send(1.0);
            let _ = result_tx.send(Ok(batch_result(&outputs)));
        });
    }

    pub(crate) fn sign_only_selected_file(&mut self)
    {
        self.last_button = self.i18n.tr("sign_only");
        if self.selected_file.is_empty()
        {
            self.status = self.i18n.tr("select_file_first");
            zumbido();
            return;
        }
        if self.signing_private_key.as_str().is_empty()
        {
            self.status = self.i18n.tr("no_signing_key");
            zumbido();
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
                    zumbido();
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
        self.last_button = self.i18n.tr("verify_signature");
        if self.selected_file.is_empty()
        {
            self.status = self.i18n.tr("select_file_first");
            zumbido();
            return;
        }
        let key = if !self.recipient_signing_public_key.is_empty() {
            self.recipient_signing_public_key.clone()
        } else {
            self.signing_public_key.clone()
        };
        if key.is_empty() {
            self.status = self.i18n.tr("no_signing_key");
            zumbido();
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
                    zumbido();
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
                    zumbido();
                    return;
                }
                Err(e) => {
                    self.status = format!("{}: {}",
                        self.i18n.tr("error"),
                        self.i18n.tr("err_verify_details")
                            .replacen("{}", &e.to_string(), 1)
                            .replacen("{}", &data_path, 1)
                            .replacen("{}", &sig_path, 1));
                    zumbido();
                    return;
                }
            }
        }
        self.status = if verified <= 1 {
            format!("{}: {}", self.i18n.tr("signature_valid"), self.selected_file)
        } else {
            self.i18n.tr("stat_batch_done").replace("{}", &verified.to_string())
        };
    }

    pub(crate) fn select_file(&mut self,)
    {
        self.last_button = self.i18n.tr("select_file");
        if let Some(files) = self.file_dialog().pick_files() {
            self.set_input_files(files);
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
