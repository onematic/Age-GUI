use crate::ui::SoundKind;
use crate::ui::AgeGui;
use crate::crypto;

impl AgeGui
{
    pub(crate) fn open_contacts_book(&mut self,)
    { //cargar un archivo *.json con contactos/destinatarios  
        if let Some(file) = self.file_dialog()
            .add_filter("Address Book",&["json"])
            .pick_file()
        {
            match crypto::load_contacts(&file.display().to_string(),)
            {
                Ok(contacts) => {
                    self.contacts = contacts;
                    self.contacts_path = Some(file.display().to_string());
                    self.status = self.i18n.tr("stat_contacts_loaded");
                    self.play_sound_kind(SoundKind::Success);
                    self.remember_directory(file.as_path());

                    let _ = crypto::autosave_contacts(&self.contacts);
                }
                Err(e) => {
                    self.status = format!("{}: {}", self.i18n.tr("error"), self.translate_error(&e.to_string()));
                    self.play_sound_kind(SoundKind::Error);
                }
            }
        }
        else
        {
            self.status = self.i18n.tr("stat_command_cancel");
        }
    }
    pub(crate) fn save_contacts_book(&mut self,)
    { //guarda un archivo *.json con contactos/destinatarios
        //self.last_button = "Guardar libreta".to_string();
        if let Some(file) = self.file_dialog()
            .set_file_name(self.i18n.tr("default_contact_book"))
            .save_file()
        {
            match crypto::save_contacts(
                &file.display().to_string(),
                &self.contacts, )
            {
                Ok(_) => {
                    //self.status = self.i18n.tr("stat_book_updated");
                    // o
                    //self.status = self.i18n.tr("stat_book_exported");
                    // en la llamada
                    self.contacts_path =Some(file.display().to_string());
                    self.remember_directory(file.as_path());

                    let _ = crypto::autosave_contacts(&self.contacts);
                }
                Err(e) => {
                    self.status = format!("{}: {}", self.i18n.tr("error"), self.translate_error(&e.to_string()));
                    self.play_sound_kind(SoundKind::Error);
                }
            }
        }
        else {
            self.status = self.i18n.tr("stat_command_cancel");
        }
    }
    pub(crate) fn add_contact( &mut self,)
    { // añadir un nuevo contacto a la libreta de contactos/destinatarios
        
        self.last_button = self.i18n.tr("stat_button_add");
        if !self.edit_contact_name.trim().is_empty()
            && !self.edit_contact_public_key.trim().is_empty()
        {
            self.contacts.push(crypto::Contact {
                name:self.edit_contact_name.clone(),
                email:self.edit_contact_email.clone(),
                public_key:self.edit_contact_public_key.clone(),
                signing_public_key: if self.edit_contact_signing_key.is_empty() { None } else { Some(self.edit_contact_signing_key.clone()) },
            } );

            let _ = crypto::autosave_contacts(&self.contacts);
            self.edit_contact_name.clear();
            self.edit_contact_email.clear();
            self.edit_contact_public_key.clear();

            self.status = self.i18n.tr("status_contact_added");
        }
        else {
            self.status = self.i18n.tr("status_nothing");
            self.play_sound_kind(SoundKind::Error);
        }
    }
/*      función duplicada; 
        lógica ya incluida integramente en accept_edit_contact(
        que es la llamada que hace el diálogo modal
    pub(crate) fn modify_contact( &mut self,)
    { // modificar un contacto existente en la libreta de destinatarios
        self.last_button = self.i18n.tr("stat_button_edit");
        if self.contacts.is_empty()
        {
            self.status = self.i18n.tr("stat_button_nothing");
            self.play_sound_kind(SoundKind::Error);
            return;
        }
        if !self.edit_contact_name.is_empty()
        {
            self.contacts[self.selected_contact]
                .name = self.edit_contact_name.clone();
        }
        if !self.edit_contact_email.is_empty()
        {
            self.contacts[self.selected_contact]
                .email = self.edit_contact_email.clone();
        }
        if !self.show_contact_signing && !self.edit_contact_public_key.is_empty()
        {
            self.contacts[self.selected_contact]
            .public_key = self.edit_contact_public_key.clone();
        }
        if self.show_contact_signing && !self.edit_contact_signing_key.is_empty()
        {
            self.contacts[self.selected_contact]
            .signing_public_key = Some(self.edit_contact_signing_key.clone());
        }
        if !self.edit_contact_name.is_empty()
            || !self.edit_contact_email.is_empty()
            || (!self.show_contact_signing && !self.edit_contact_public_key.is_empty())
            || (self.show_contact_signing && !self.edit_contact_signing_key.is_empty())
        {
            self.edit_contact_name.clear();
            self.edit_contact_email.clear();
            self.edit_contact_public_key.clear();
            self.edit_contact_signing_key.clear();
            let _ = crypto::autosave_contacts( &self.contacts);

            self.status ="Contacto actualizado".to_string();
        }
        else
        {
            self.status = "¿nombre, correo o clave? (al menos uno)".to_string();
            self.play_sound_kind(SoundKind::Error);
        }
    }
*/

    pub(crate) fn delete_contact(&mut self, index: usize) {
        self.last_button = self.i18n.tr("b_delet_contact");
        if index >= self.contacts.len() {
            self.status = self.i18n.tr("stat_delet_nothing");
            self.play_sound_kind(SoundKind::Error);
            return;
        }

        let nombre = self.contacts[index].name.clone();
        self.contacts.remove(index);
        self.status = format!("{} {}", self.i18n.tr("stat_delet_contact"), nombre);

        let _ = crypto::autosave_contacts(&self.contacts);
        if !self.contacts.is_empty() {
            self.selected_contact =
                self.selected_contact.min(self.contacts.len() - 1);
        } else {
            self.selected_contact = 0;
            self.selected_recipient_name.clear();
            self.selected_recipient_email.clear();
            self.recipient_public_key.clear();
        }
    }
    pub(crate) fn has_valid_contacts(&self,) -> bool
    {
        self.contacts.iter().all(|contact|
        {
            crypto::validate_recipient_key(&contact.public_key).is_ok()
        } )
    }
    pub(crate) fn first_invalid_contact(&self,) -> Option<&crypto::Contact>
    {
        self.contacts.iter().find(|contact|
        {
            crypto::validate_recipient_key(&contact.public_key).is_err()
        })
    }
    pub(crate) fn save_current_contacts(&mut self,)
    { 
        if let Some(path) = &self.contacts_path
        {//guarda la libreta sin preguntar por el camino destino
            match crypto::save_contacts(
                path,
                &self.contacts, )
            {
                Ok(_) => {
                    //self.status = self.i18n.tr("stat_book_updated");
                    // o
                    //self.status = self.i18n.tr("stat_book_exported");
                    // en la llamada
                let _ = crypto::autosave_contacts(&self.contacts);
                }
                Err(e) => {
                    self.status = format!("Error: {}", e);
                    self.play_sound_kind(SoundKind::Error);
                }
            }
        }
        else {// guarda la primera vez o exporta 
            self.save_contacts_book();
        }
    }
}