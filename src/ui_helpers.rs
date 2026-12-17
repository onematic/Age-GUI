use crate::ui::SoundKind;
use crate::ui::IdentitySource;
use crate::ui::AgeGui;
use crate::crypto;
use rfd::FileDialog;

impl AgeGui
{
    pub(crate) fn can_encrypt(&self,) -> bool
    {
        if self.progress.is_some() || self.selected_file.is_empty() {
            return false;
        }
        if self.passphrase_mode {
            return !self.file_passphrase.is_empty();
        }
        if self.multiple_recipients {
            let has_selected = !self.selected_recipient_indices.is_empty()
                || (self.include_self && !self.public_key.is_empty());
            has_selected
        } else {
            crypto::validate_recipient_key(&self.recipient_public_key).is_ok()
        }
    }
    pub(crate) fn can_decrypt(&self,) -> bool
    {
        self.progress.is_none()
            && !self.selected_file.is_empty()
            && (crypto::validate_identity_key(self.private_key.as_str()).is_ok()
                || !self.file_passphrase.is_empty())
    }

    pub(crate) fn can_save_identity(&self,) -> bool
    {
        self.has_loaded_identity()
    }

    pub(crate) fn can_save_contacts(&self,) -> bool
    {
        !self.contacts.is_empty()
    }

    pub(crate) fn file_dialog(&self, ) -> FileDialog
    {
        let dialog = FileDialog::new();
        if let Some(path) = &self.last_directory
        {
            dialog.set_directory(path)
        } else
        {
            dialog
        }
    }
    pub(crate) fn remember_directory(&mut self, path: &std::path::Path,)
    {
        if let Some(parent) = path.parent()
        {
            self.last_directory = Some(parent.display().to_string());
        }
    }


pub(crate) fn identity_source_text(
    &self,
) -> (String, egui::Color32)
{
    let no_identity          = self.i18n.tr("no_identity");
    let generated_identity   = self.i18n.tr("generated_identity");
    let autoloaded_identity  = self.i18n.tr("autoloaded_identity");
    let plaintext_identity   = self.i18n.tr("plaintext_identity");
    let encrypted_identity   = self.i18n.tr("encrypted_identity");

    match self.identity_source {
        IdentitySource::None => (no_identity, egui::Color32::RED),
        IdentitySource::Generated => (generated_identity, egui::Color32::DARK_GREEN),
        IdentitySource::AutoLoaded => (autoloaded_identity, egui::Color32::DARK_BLUE),
        IdentitySource::PlainFile => (plaintext_identity, egui::Color32::ORANGE),
        IdentitySource::EncryptedFile => (encrypted_identity, egui::Color32::DARK_GREEN),
    }
}

    pub(crate) fn open_user_manual(&mut self)
    {
        // Select manual filename according to the currently selected language
        let manual_name = match self.i18n.current_lang.as_str() {
            "es" => "MANUAL_DE_USO.md",
            "en" => "USER_MANUAL.md",
            "eo" => "MANUALO.md",
            _ => "MANUAL_DE_USO.md", // fallback
        };

        // Prefer language-specific, then common fallbacks
        let mut search_names = vec![manual_name.to_string()];
        if manual_name != "MANUAL_DE_USO.md" {
            search_names.push("MANUAL_DE_USO.md".to_string());
        }
        if manual_name != "USER_MANUAL.md" {
            search_names.push("USER_MANUAL.md".to_string());
        }
        if manual_name != "MANUALO.md" {
            search_names.push("MANUALO.md".to_string());
        }

        let mut found: Option<std::path::PathBuf> = None;

        // 1. Relative to current working directory
        for name in &search_names {
            let candidates = [
                name.clone(),
                format!("assets/{}", name),
                format!("../{}", name),
            ];
            for c in &candidates {
                let p = std::path::Path::new(c);
                if p.exists() {
                    found = Some(p.to_path_buf());
                    break;
                }
            }
            if found.is_some() { break; }
        }

        // 2. Relative to the executable
        if found.is_none() {
            if let Ok(exe) = std::env::current_exe() {
                if let Some(dir) = exe.parent() {
                    for name in &search_names {
                        let p1 = dir.join(name);
                        let p2 = dir.join("assets").join(name);
                        let p3 = dir.join("..").join(name);
                        if p1.exists() { found = Some(p1); break; }
                        else if p2.exists() { found = Some(p2); break; }
                        else if p3.exists() { found = Some(p3); break; }
                    }
                }
            }
        }

        // 3. System installation paths
        if found.is_none() {
            for name in &search_names {
                let p1 = std::path::PathBuf::from("/usr/share/age-gui").join(name);
                let p2 = std::path::PathBuf::from("/usr/share/age-gui/assets").join(name);
                let p3 = std::path::PathBuf::from("/usr/local/share/age-gui").join(name);
                if p1.exists() { found = Some(p1); break; }
                else if p2.exists() { found = Some(p2); break; }
                else if p3.exists() { found = Some(p3); break; }
            }
        }

        match found {
            Some(path) => {
                let result = if cfg!(target_os = "macos") {
                    std::process::Command::new("open").arg(&path).status()
                } else if cfg!(target_os = "windows") {
                    std::process::Command::new("cmd").args(["/C", "start", ""]).arg(&path).status()
                } else {
                    std::process::Command::new("xdg-open").arg(&path).status()
                };
                match result {
                    Ok(status) if status.success() => {
                        self.status = format!("{}: {}", self.i18n.tr("ok"), path.display());
                    }
                    _ => {
                        self.status = format!("{}: {}", self.i18n.tr("error"), self.i18n.tr("err_cannot_open_manual"));
                        self.play_sound_kind(SoundKind::Error);
                    }
                }
            }
            None => {
                self.status = format!("{}: {} ({})", 
                    self.i18n.tr("error"), 
                    self.i18n.tr("err_manual_not_found"),
                    manual_name);
                self.play_sound_kind(SoundKind::Error);
            }
        }
    }

    pub(crate) fn open_license(&mut self) {
        let search_names = ["LICENSE.md", "COPYING.md"];

        let mut found: Option<std::path::PathBuf> = None;

        // 1. Relative to current working directory
        for name in &search_names {
            let candidates = [
                name.to_string(),
                format!("assets/{}", name),
                format!("../{}", name),
            ];

            for c in &candidates {
                let p = std::path::Path::new(c);
                if p.exists() {
                    found = Some(p.to_path_buf());
                    break;
                }
            }

            if found.is_some() {
                break;
            }
        }

        // 2. Relative to executable
        if found.is_none() {
            if let Ok(exe) = std::env::current_exe() {
                if let Some(dir) = exe.parent() {
                    for name in &search_names {
                        let p1 = dir.join(name);
                        let p2 = dir.join("assets").join(name);

                        if p1.exists() {
                            found = Some(p1);
                            break;
                        } else if p2.exists() {
                            found = Some(p2);
                            break;
                        }
                    }
                }
            }
        }

        match found {
            Some(path) => {
                let result = if cfg!(target_os = "macos") {
                    std::process::Command::new("open").arg(&path).status()
                } else if cfg!(target_os = "windows") {
                    std::process::Command::new("cmd")
                        .args(["/C", "start", ""])
                        .arg(&path)
                        .status()
                } else {
                    std::process::Command::new("xdg-open").arg(&path).status()
                };

                if result.is_ok() {
                    self.status = format!("{}: {}", self.i18n.tr("ok"), path.display());
                }
            }
            None => {
                self.status = self.i18n.tr("err_license_not_found");
                self.play_sound_kind(SoundKind::Error);
            }
        }
    }

    /// Traduce un mensaje de error que puede contener una clave i18n.
    /// Formatos soportados: "err_key", "err_key: detalle", o texto libre.
    pub(crate) fn translate_error(&self, raw: &str) -> String {
        let raw = raw.trim();
        if let Some((key, rest)) = raw.split_once(": ") {
            if key.starts_with("err_") {
                let translated = self.i18n.tr(key);
                if translated != key {
                    return format!("{}: {}", translated, rest);
                }
            }
        }
        if raw.starts_with("err_") {
            let translated = self.i18n.tr(raw);
            if translated != raw {
                return translated;
            }
        }
        raw.to_string()
    }
}
