use crate::ui::SoundKind;
use crate::crypto;
use crate::ui::AgeGui;

impl AgeGui {
    /// Prueba la identidad principal y cada contacto que tenga clave de firma.
    pub(crate) fn find_signing_contact(&mut self) {
        self.last_button = self.i18n.tr("b_find_signing_contact");
        if self.selected_file.is_empty() {
            self.status = self.i18n.tr("select_file_first");
            self.play_sound_kind(SoundKind::Error);
            return;
        }

        let mut candidates: Vec<(String, String)> = Vec::new();
        let own = self.signing_public_key.as_str().trim().to_string();
        if !own.is_empty() {
            candidates.push((self.i18n.tr("own_identity_signer"), own));
        }
        for contact in &self.contacts {
            if let Some(key) = contact.signing_public_key.as_ref() {
                let key = key.trim();
                if !key.is_empty() {
                    candidates.push((contact.name.clone(), key.to_string()));
                }
            }
        }
        if candidates.is_empty() {
            self.status = self.i18n.tr("no_signing_key");
            self.play_sound_kind(SoundKind::Error);
            return;
        }

        match signers_of(&self.selected_file, &candidates) {
            Err(LocateFail::MissingData(data)) => {
                self.status = format!(
                    "{}: {}",
                    self.i18n.tr("error"),
                    self.i18n.tr("err_data_file_not_found").replace("{}", &data)
                );
                self.play_sound_kind(SoundKind::Error);
            }
            Err(LocateFail::MissingSig(sig)) => {
                self.status = format!(
                    "{}: {}",
                    self.i18n.tr("error"),
                    self.i18n.tr("err_sig_not_found").replace("{}", &sig)
                );
                self.play_sound_kind(SoundKind::Error);
            }
            Ok(names) if names.is_empty() => {
                self.status = self.i18n.tr("signer_not_found");
                self.play_sound_kind(SoundKind::Error);
            }
            Ok(names) => {
                let file = std::path::Path::new(&self.selected_file)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(self.selected_file.as_str());
                self.status = format!(
                    "{}: {} — {}",
                    self.i18n.tr("signature_valid"),
                    names.join(", "),
                    file
                );
                self.play_sound_kind(SoundKind::Success);
            }
        }
    }
}

enum LocateFail {
    MissingData(String),
    MissingSig(String),
}

fn signers_of(
    selected_file: &str,
    candidates: &[(String, String)],
) -> Result<Vec<String>, LocateFail> {
    let (data_path, sig_path) = locate_sig(selected_file)?;
    let mut names = Vec::new();
    for (name, key) in candidates {
        if crypto::validate_signing_public_key(key).is_err() {
            continue;
        }
        if crypto::verify_file(&data_path, &sig_path, key).ok() == Some(true) {
            names.push(name.clone());
        }
    }
    Ok(names)
}

fn locate_sig(selected_file: &str) -> Result<(String, String), LocateFail> {
    let selected = std::path::Path::new(selected_file);
    if selected_file.ends_with(".sig") {
        let data = selected_file.trim_end_matches(".sig").to_string();
        if !std::path::Path::new(&data).is_file() {
            return Err(LocateFail::MissingData(data));
        }
        return Ok((data, selected_file.to_string()));
    }
    let primary_sig = format!("{}.sig", selected_file);
    if std::path::Path::new(&primary_sig).is_file() {
        return Ok((selected_file.to_string(), primary_sig));
    }
    let parent = selected.parent().unwrap_or(std::path::Path::new(""));
    let stem = selected.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let alt1 = parent.join(format!("{}.sig", stem));
    let alt2 = parent.join(format!("{}.age.sig", stem));
    if alt1.is_file() {
        return Ok((
            selected_file.to_string(),
            alt1.to_string_lossy().into_owned(),
        ));
    }
    if alt2.is_file() {
        return Ok((
            selected_file.to_string(),
            alt2.to_string_lossy().into_owned(),
        ));
    }
    Err(LocateFail::MissingSig(primary_sig))
}
