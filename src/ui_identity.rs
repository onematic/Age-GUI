use crate::ui::SoundKind;
use crate::keys::{AgePublicKey, AgePrivateKey, SigningPublicKey, SigningPrivateKey};
use crate::ui::IdentitySource;
use crate::ui::AgeGui;
use crate::crypto;
use secrecy::ExposeSecret;

impl AgeGui
{
    pub(crate) fn generate_identity(&mut self,)
    { // Generar claves seguras aleatorias para ENTIDAD EMISORA
        match crypto::generate_keys()
        {
            Ok((pub_key, priv_key)) => {
                // Verificación defensiva de coherencia
                if !crypto::key_pair_matches(&pub_key, &priv_key) {
                    self.status = format!("{}: {}", self.i18n.tr("error"), self.i18n.tr("err_generated_pair_incoherent"));
                    self.play_sound_kind(SoundKind::Error);
                    return;
                }
                self.public_key = pub_key;
                self.private_key = priv_key;
                self.temp_private_key.clear();

                // Generar también claves de firma
                if let Ok((sign_pub, sign_priv)) = crypto::generate_signing_keys() {
                    self.signing_public_key = sign_pub;
                    self.signing_private_key = sign_priv;
                    self.temp_signing_private_key.clear();
                }

                self.autosave_current_identity(); // tiene que ir delante 
                // o informaría 'Identidad autoload
                self.identity_source = IdentitySource::Generated;
                //self.identity_path = None;
                // he comentado esta línea para que informe que se ha guardado
                // un archivo en el directorio por defecto
            }
            Err(e) => {
                self.status = format!("{}: {}", self.i18n.tr("error"), self.translate_error(&e.to_string()));
                self.play_sound_kind(SoundKind::Error);
            }
        }
    }
    pub(crate) fn import_plain_identity(&mut self,)
    { // Cargar claves de la ENTIDAD EMISORA desde un archivo plano (sin cifrar)

        if let Some(file) = self.file_dialog()
            .add_filter("age identity",  &["agekey", "txt"])
            .pick_file()
        {
            match crypto::load_identity_any(&file.display().to_string() )
            {
                Ok((public_key, private_key, signing_pub, signing_priv)) => {
                    self.public_key = AgePublicKey::new(public_key);
                    self.private_key = AgePrivateKey::new(private_key);
                    self.temp_private_key.clear();
                    self.signing_public_key = SigningPublicKey::new(signing_pub);
                    self.signing_private_key = SigningPrivateKey::new(signing_priv);
                    self.temp_signing_private_key.clear();

                    self.autosave_current_identity(); // tiene que ir delante 
                    // o informaría 'Identidad autoload
                    self.identity_source = IdentitySource::PlainFile;
                    self.identity_path = Some(file.display().to_string());

                    self.remember_directory(file.as_path());
                }
                Err(e) => {
                    self.status = format!("{}: {}", self.i18n.tr("error"), self.translate_error(&e.to_string()));
                    self.play_sound_kind(SoundKind::Error);
                }
            }
        } else
        {
            self.status = self.i18n.tr("stat_command_cancel");
        }
    }
    pub(crate) fn export_plain_identity(&mut self,)
    { // Exportar claves de la ENTIDAD EMISORA a archivo plano (sin cifrar)

        if let Some(file) = self.file_dialog()
            .set_file_name(self.i18n.tr("default_file_identiy_txt"))
            .save_file()
        {
            match crypto::save_portable_identity(
                &file.display().to_string(),
                &self.public_key,
                self.private_key.as_str(),
                &self.signing_public_key,
                self.signing_private_key.as_str(), )
            {
                Ok(_) => {
                    self.autosave_current_identity(); // tiene que ir delante 
                    // o informaría 'Identidad autoload
                    self.identity_source = IdentitySource::PlainFile;
                    self.identity_path = Some(file.display().to_string());

                    self.remember_directory(file.as_path());
                }
                Err(e) => {
                    self.status = format!("{}: {}", self.i18n.tr("error"), self.translate_error(&e.to_string()));
                    self.play_sound_kind(SoundKind::Error);
                }
            }
        } else
        {
            self.status = self.i18n.tr("stat_command_cancel");
        }
    }
    pub(crate) fn has_loaded_identity(&self,) -> bool
    { 
        crypto::validate_recipient_key(&self.public_key).is_ok()
            &&
        crypto::validate_identity_key(self.private_key.as_str()).is_ok()
    }
    pub(crate) fn clear_loaded_identity(&mut self,)
    {
        self.last_button = self.i18n.tr("b_close_identity");
        self.public_key.clear();
        self.private_key = AgePrivateKey::new(String::new());
        self.signing_public_key.clear();
        self.signing_private_key = SigningPrivateKey::new(String::new());
        self.temp_private_key.clear();
        self.temp_signing_private_key.clear();
        self.recipient_public_key.clear();
        self.recipient_signing_public_key.clear();
        self.selected_recipient_name.clear();
        self.selected_recipient_email.clear();
        self.identity_path = None;
        self.identity_source = IdentitySource::None;
        self.status = self.i18n.tr("stat_identity_cleared_memory");
    }
    pub(crate) fn save_current_identity(&mut self) 
    {
        self.last_button = self.i18n.tr("b_save_unattend");

        match self.identity_source  {
            IdentitySource::PlainFile => {
                if let Some(path) = &self.identity_path
                {
                    match crypto::save_portable_identity(
                        path,
                        &self.public_key,
                        self.private_key.as_str(),
                        &self.signing_public_key,
                        self.signing_private_key.as_str(), )
                    {
                        Ok(_) => {
                            self.status = format!("{} {}", self.i18n.tr("stat_file_txt_updated"), path);
                        }
                        Err(e) => {
                            self.status = format!("{}: {}", self.i18n.tr("error"), self.translate_error(&e.to_string()));
                            self.play_sound_kind(SoundKind::Error);
                        }
                    }
                }
            }

            IdentitySource::EncryptedFile => {
                if !self.has_valid_master_password()
                {
                    self.status = self.i18n.tr("stat_master_password_valid_required");
                    self.play_sound_kind(SoundKind::Error);
                    return;
                }
                if let Some(path) = &self.identity_path
                {
                    match crypto::save_identity_json(
                        path,
                        &self.public_key,
                        self.private_key.as_str(),
                        &self.signing_public_key,
                        self.signing_private_key.as_str(),
                        true,
                        self.master_password.expose_secret(), )
                    {
                        Ok(_) => {
                            self.status = format!("{} {}", 
                                self.i18n.tr("stat_ecryted_file_updated"), path);
                        }

                        Err(e) => {
                            self.status = format!("{}: {}", self.i18n.tr("error"), self.translate_error(&e.to_string()));
                            self.play_sound_kind(SoundKind::Error);
                        }
                    }
                }
            }

            IdentitySource::AutoLoaded => {
                    let path = crypto::default_identity_path();
                    match crypto::save_portable_identity(
                        &path,
                        &self.public_key,
                        self.private_key.as_str(),
                        &self.signing_public_key,
                        self.signing_private_key.as_str(), )
                    {
                        Ok(_) => {
                            self.status = self.i18n.tr("stat_File_autoload_updated");
                         }
                        Err(e) => {
                            self.status = format!("{}: {}", self.i18n.tr("error"), self.translate_error(&e.to_string()));
                            self.play_sound_kind(SoundKind::Error);
                        }
                    }
                }

            IdentitySource::Generated => {
                if self.encrypt_identity && !self.has_valid_master_password()
                { 
                    self.status = self.i18n.tr("stat_master_password_valid_required");
                    self.play_sound_kind(SoundKind::Error);
                    return;
                }
                if self.encrypt_identity
                {
                    if let Some(file) = self.file_dialog()
                        .set_file_name(self.i18n.tr("default_file_identiy_encryted"))
                        .save_file()
                    {
                        let path = file.display().to_string();
                        match crypto::save_identity_json(
                            &path,
                            &self.public_key,
                            self.private_key.as_str(),
                            &self.signing_public_key,
                            self.signing_private_key.as_str(),
                            true,
                            self.master_password.expose_secret(), )
                        {
                            Ok(_) => {
                                self.identity_source = IdentitySource::EncryptedFile;
                                self.identity_path = Some(path.clone());

                                self.status = format!("{} {}",
                                    self.i18n.tr("stat_ecryted_file_updated"), path );
                                self.remember_directory(file.as_path());
                            }
                            Err(e) => {
                                self.status = format!("{}: {}", self.i18n.tr("error"), self.translate_error(&e.to_string()));
                                self.play_sound_kind(SoundKind::Error);
                            }
                        }
                    } else
                    {
                        self.status = self.i18n.tr("stat_command_cancel");
                    }
                } else
                {
                    if let Some(file) = self.file_dialog()
                        .set_file_name(self.i18n.tr("default_file_identiy_txt"))
                        .save_file()
                    {
                        let path = file.display().to_string();
                        match crypto::save_portable_identity(
                            &path,
                            &self.public_key,
                            self.private_key.as_str(),
                            &self.signing_public_key,
                            self.signing_private_key.as_str(), )
                        {
                            Ok(_) => {
                                self.identity_source = IdentitySource::PlainFile;
                                self.identity_path = Some(path.clone());

                                self.status = format!("{} {}",
                                    self.i18n.tr("stat_keys_stored_in_plain"), path);
                                self.remember_directory(file.as_path());
                            }
                            Err(e) => {
                                self.status = format!("{}: {}", self.i18n.tr("error"), self.translate_error(&e.to_string()));
                                self.play_sound_kind(SoundKind::Error);
                            }
                        }
                    } else {
                        self.status = self.i18n.tr("stat_command_cancel");
                    }
                }
            }            

            IdentitySource::None => {
                self.status = self.i18n.tr("stat_no_identity_loaded");
                self.play_sound_kind(SoundKind::Error);
            }
        }
        self.autosave_current_identity();
    }
    pub(crate) fn open_encrypted_identity(&mut self,)
    { // Cargar CLAVES CIFRADAS de la entidad emisora

        if !self.encrypt_identity
        {
            self.status = self.i18n.tr("stat_enable_master_password");
            self.play_sound_kind(SoundKind::Error);
            return;
        }

        if let Some(file) = self.file_dialog()
            .add_filter("Age Keys (encypted)", &["agejson"])
            .pick_file()
        {            
            match crypto::load_identity_json(&file.display().to_string(), 
                self.master_password.expose_secret(), )
            {
                Ok((public_key, private_key, signing_pub, signing_priv)) => {
                    self.public_key = AgePublicKey::new(public_key);
                    self.private_key = AgePrivateKey::new(private_key);
                    self.temp_private_key.clear();
                    self.signing_public_key = SigningPublicKey::new(signing_pub);
                    self.signing_private_key = SigningPrivateKey::new(signing_priv);
                    self.temp_signing_private_key.clear();

                    self.identity_source = IdentitySource::EncryptedFile;
                    self.identity_path = Some(file.display().to_string());

                    self.status = self.i18n.tr("stat_encrypted_identity_loaded");
                    self.remember_directory(file.as_path());
                    self.autosave_current_identity();
                }
                Err(e) => {
                    self.status = format!("{}: {}", self.i18n.tr("error"), self.translate_error(&e.to_string()));
                    self.play_sound_kind(SoundKind::Error);
                }
            }
        } else
        {
            self.status = self.i18n.tr("stat_command_cancel");
        }
    }
    pub(crate) fn save_encrypted_identity(&mut self,)
    { // guadar CLAVES CIFRADAS de la identidad emisora
        //self.last_button = "Guardar identidad cifrada".to_string();
        if !self.has_valid_master_password()
        {
            self.status = self.i18n.tr("stat_master_password_valid_required");
            self.play_sound_kind(SoundKind::Error);
            return;
        }
        if !self.encrypt_identity
        {
            self.status = self.i18n.tr("stat_master_password_activate");
            self.play_sound_kind(SoundKind::Error);
            return;
        }

        if let Some(file) = self.file_dialog()
            .set_file_name(self.i18n.tr("default_file_identiy_encryted"))
            .save_file()
        {            
            match crypto::save_identity_json(
            &file.display().to_string(),
            &self.public_key,
            self.private_key.as_str(),
            &self.signing_public_key,
            self.signing_private_key.as_str(),
            true,
            self.master_password.expose_secret(), )
            {
                Ok(_) => {
                    self.identity_source = IdentitySource::EncryptedFile;
                    self.identity_path = Some(file.display().to_string());

                    self.status = self.i18n.tr("stat_encrypted_identity_saved");
                    self.remember_directory(file.as_path());
                    self.autosave_current_identity();
                }
                Err(e) => {
                    self.status = format!("{}: {}", self.i18n.tr("error"), self.translate_error(&e.to_string()));
                    self.play_sound_kind(SoundKind::Error);
                }
            }
        } else
        {
            self.status = self.i18n.tr("stat_command_cancel");
        }
    }
    
    /// Guarda la identidad actual en ~/.age-gui/ según el valor de encrypt_identity.
    /// Si encrypt_identity es true y hay contraseña válida → identity.agejson
    /// En caso contrario → identity.agekey (texto plano)
    pub(crate) fn autosave_current_identity(&mut self)
    {
        if !self.has_loaded_identity()
        {
            return;
        }

        if self.encrypt_identity
        {
            if !self.has_valid_master_password()
            {
                self.status = self.i18n.tr("stat_master_password_valid_required");
                self.play_sound_kind(SoundKind::Error);
                return;
            }
            match crypto::autosave_identity_json(
                &self.public_key,
                self.private_key.as_str(),
                &self.signing_public_key,
                self.signing_private_key.as_str(),
                self.master_password.expose_secret(),
            )
            {
                Ok(_) =>
                {
                    self.identity_source = IdentitySource::EncryptedFile;
                    self.identity_path = Some(crypto::default_identity_json_path());
                    // No se modifica self.status en caso de éxito;
                    // el botón de comando que invocó este método es responsable del mensaje.
                }
                Err(e) =>
                {
                    self.status = format!("{}: {}", self.i18n.tr("error"), self.translate_error(&e.to_string()));
                    self.play_sound_kind(SoundKind::Error);
                }
            }
        }
        else
        {
            match crypto::autosave_identity(
                &self.public_key,
                self.private_key.as_str(),
                &self.signing_public_key,
                self.signing_private_key.as_str(),
            )
            {
                Ok(_) =>
                {
                    self.identity_source = IdentitySource::AutoLoaded;
                    self.identity_path = Some(crypto::default_identity_path());
                    // No se modifica self.status en caso de éxito;
                    // el botón de comando que invocó este método es responsable del mensaje.
                }
                Err(e) =>
                {
                    self.status = format!("{}: {}", self.i18n.tr("error"), self.translate_error(&e.to_string()));
                    self.play_sound_kind(SoundKind::Error);
                }
            }
        }
    }
}