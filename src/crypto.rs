use crate::keys::{AgePublicKey, AgePrivateKey, SigningPublicKey, SigningPrivateKey};
use age::{ x25519, Encryptor,  Decryptor, };


use secrecy::ExposeSecret;

use std::{ fs::File, io::{Read, Write}, path::{Path, PathBuf}, str::FromStr, };

use base64::{ Engine as _, engine::general_purpose, };
use rand::RngCore;
use argon2::Argon2;
use aes_gcm::{ Aes256Gcm, KeyInit, Nonce, aead::Aead, };

use zeroize::Zeroize;
use serde::{Deserialize, Serialize};

/// Errores tipados de las operaciones criptográficas.
/// El mensaje Display usa claves i18n (err_*) para que la UI las traduzca.
#[derive(Debug, thiserror::Error)]
pub enum CryptoError {
    #[error("err_invalid_private_key: {0}")]
    InvalidPrivateKey(String),
    #[error("err_cannot_create_encryptor: {0}")]
    CannotCreateEncryptor(String),
    #[error("err_cannot_open_input: {0}")]
    CannotOpenInput(String),
    #[error("err_cannot_create_output: {0}")]
    CannotCreateOutput(String),
    #[error("err_encrypt_start: {0}")]
    EncryptStart(String),
    #[error("err_read: {0}")]
    Read(String),
    #[error("err_write: {0}")]
    Write(String),
    #[error("err_encrypt_finalize: {0}")]
    EncryptFinalize(String),
    #[error("err_cannot_create_decryptor: {0}")]
    CannotCreateDecryptor(String),
    #[error("err_no_matching_keys")]
    NoMatchingKeys,
    #[error("err_decrypt_start: {0}")]
    DecryptStart(String),
    #[error("err_read_decrypted: {0}")]
    ReadDecrypted(String),
    #[error("err_write_finalize: {0}")]
    WriteFinalize(String),
    #[error("err_invalid_signing_private: {0}")]
    InvalidSigningPrivate(String),
    #[error("err_signing_private_32")]
    SigningPrivate32,
    #[error("err_create_signing_key")]
    CreateSigningKey,
    #[error("err_invalid_signing_public: {0}")]
    InvalidSigningPublic(String),
    #[error("err_signing_public_32")]
    SigningPublic32,
    #[error("err_create_verifying_key")]
    CreateVerifyingKey,
    #[error("err_invalid_public_key: {0}")]
    InvalidPublicKey(String),
    #[error("err_invalid_signature: {0}")]
    InvalidSignature(String),
    #[error("err_invalid_sig_format: {0}")]
    InvalidSigFormat(String),
    #[error("err_verify_failed: {0}")]
    VerifyFailed(String),
    #[error("err_invalid_keys_file")]
    InvalidKeysFile,
    #[error("err_invalid_argon2: {0}")]
    InvalidArgon2(String),
    #[error("err_ciphertext_missing")]
    CiphertextMissing,
    #[error("err_signing_key_decrypt: {0}")]
    SigningKeyDecrypt(String),
    #[error("err_invalid_recipient: {0}")]
    InvalidRecipient(String),
    #[error("{0}")]
    Other(String),
}

impl From<std::io::Error> for CryptoError {
    fn from(e: std::io::Error) -> Self {
        CryptoError::Other(e.to_string())
    }
}

impl From<base64::DecodeError> for CryptoError {
    fn from(e: base64::DecodeError) -> Self {
        CryptoError::Other(e.to_string())
    }
}

impl From<serde_json::Error> for CryptoError {
    fn from(e: serde_json::Error) -> Self {
        CryptoError::Other(e.to_string())
    }
}

impl From<std::string::FromUtf8Error> for CryptoError {
    fn from(e: std::string::FromUtf8Error) -> Self {
        CryptoError::Other(e.to_string())
    }
}

pub type CryptoResult<T> = std::result::Result<T, CryptoError>;

const SIG_V2_HEADER: &str = "age-gui-sig-v2";
/// Contexto Ed25519ph. Impide que una firma nueva verifique como firma cruda antigua.
const SIG_V2_CONTEXT: &[u8] = b"age-gui-sig-v2";

/// Borra el archivo parcial si la operación no se confirma.
struct PartialOutput {
    path: PathBuf,
    keep: bool,
}

impl Drop for PartialOutput {
    fn drop(&mut self) {
        if !self.keep {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

fn partial_output_path(final_path: &Path) -> PathBuf {
    let mut name = final_path.as_os_str().to_os_string();
    name.push(".partial");
    PathBuf::from(name)
}

/// En Unix deja el archivo solo-lectura para el dueño (0600).
fn restrict_owner_only(path: &Path) -> CryptoResult<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
    Ok(())
}

/// Crea el archivo. En Unix, los secretos nacen ya con modo 0600.
fn open_output(path: &Path, owner_only: bool) -> CryptoResult<File> {
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    if owner_only {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    opts.open(path)
        .map_err(|e| CryptoError::CannotCreateOutput(e.to_string()))
}

/// Escribe `bytes` en un temporal del mismo directorio y lo renombra.
/// Así un fallo no deja un archivo definitivo a medias ni pisa otro fichero.
fn write_atomic(path: &str, bytes: &[u8], owner_only: bool) -> CryptoResult<()> {
    let target = Path::new(path);
    let file_name = target
        .file_name()
        .ok_or_else(|| CryptoError::CannotCreateOutput(path.to_string()))?;
    let mut uniq = [0u8; 4];
    rand::thread_rng().fill_bytes(&mut uniq);
    let tmp = target.with_file_name(format!(
        ".{}.{}.{:08x}.tmp",
        file_name.to_string_lossy(),
        std::process::id(),
        u32::from_le_bytes(uniq),
    ));
    let write_result = (|| -> CryptoResult<()> {
        let mut file = open_output(&tmp, owner_only)?;
        file.write_all(bytes)
            .map_err(|e| CryptoError::Write(e.to_string()))?;
        file.sync_all()
            .map_err(|e| CryptoError::WriteFinalize(e.to_string()))?;
        Ok(())
    })();
    if let Err(e) = write_result {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    if owner_only {
        if let Err(e) = restrict_owner_only(&tmp) {
            let _ = std::fs::remove_file(&tmp);
            return Err(e);
        }
    }
    if let Err(e) = std::fs::rename(&tmp, target) {
        let _ = std::fs::remove_file(&tmp);
        return Err(CryptoError::Write(e.to_string()));
    }
    if owner_only {
        restrict_owner_only(target)?;
    }
    Ok(())
}

fn hash_file_sha512(path: &str) -> CryptoResult<sha2::Sha512> {
    use sha2::{Digest, Sha512};
    let mut input = File::open(path)
        .map_err(|e| CryptoError::CannotOpenInput(format!("{}", e)))?;
    let mut hasher = Sha512::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let n = input.read(&mut buffer)
            .map_err(|e| CryptoError::Read(format!("{}", e)))?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
    }
    Ok(hasher)
}

fn nonce_from_b64(nonce_b64: &str) -> CryptoResult<[u8; 12]> {
    let bytes = general_purpose::STANDARD.decode(nonce_b64)?;
    bytes
        .as_slice()
        .try_into()
        .map_err(|_| CryptoError::Other("err_invalid_nonce".into()))
}



#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct Contact 
{
    pub name: String,
    pub email: String,
    pub public_key: String,
    #[serde(default)]
    pub signing_public_key: Option<String>,
}

#[derive(Serialize,Deserialize,Debug)]
pub struct IdentityFile 
{
    pub encrypted: bool,
    pub public_key: String,
    pub private_key: Option<String>,
    pub salt: Option<String>,
    pub nonce: Option<String>,
    pub ciphertext: Option<String>,
    #[serde(default)]
    pub signing_public_key: Option<String>,
    #[serde(default)]
    pub signing_private_key: Option<String>,
    #[serde(default)]
    pub signing_ciphertext: Option<String>,
    /// Nonce AES-GCM exclusivo de la clave de firma.
    /// Ausente en identidades antiguas, que reutilizaban `nonce` (inseguro).
    #[serde(default)]
    pub signing_nonce: Option<String>,
}


use directories::ProjectDirs;


/// Directorio de configuración portable (AppData / ~/.config / etc.).
/// Crea el directorio si no existe.
pub fn config_dir() -> PathBuf {
    if let Some(proj) = ProjectDirs::from("com", "age-gui", "age-gui") {
        let dir = proj.config_dir().to_path_buf();
        let _ = std::fs::create_dir_all(&dir);
        dir
    } else {
        // Fallback razonable
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        let dir = PathBuf::from(home).join(".age-gui");
        let _ = std::fs::create_dir_all(&dir);
        dir
    }
}

/// Alias para compatibilidad (antes había dos funciones casi idénticas).
pub fn app_dir() -> PathBuf {
    config_dir()
}

pub fn default_identity_path() 
-> String 
{
    config_dir().join("identity.agekey")
    .to_string_lossy()
    .to_string()
}
pub fn default_identity_json_path()
-> String
{
    config_dir().join("identity.agejson")
        .to_string_lossy()
        .to_string()
}
pub fn default_contacts_path() 
-> String 
{
    config_dir().join("contacts.json").to_string_lossy().to_string()
}
pub fn autosave_identity(public_key: &str, private_key: &str, signing_public: &str, signing_private: &str,) 
-> CryptoResult<()> 
{
    let path = default_identity_path();
    save_portable_identity(path.as_str(), public_key, private_key, signing_public, signing_private)?;

    let json_path = default_identity_json_path();
    if std::path::Path::new(&json_path).exists()
    {
        let _ = std::fs::remove_file(&json_path);
    }

    Ok(())
}
pub fn autosave_identity_json(public_key: &str, private_key: &str, 
    signing_public: &str, signing_private: &str,
    password: &str, )
-> CryptoResult<()>
{
    let json_path = default_identity_json_path();
    save_identity_json(&json_path, public_key, private_key, signing_public, signing_private, true,
        password, )?;
    
    let plain_path =  default_identity_path();
    if std::path::Path::new(&plain_path).exists()
    {
        let _ = std::fs::remove_file(&plain_path);
    }
    Ok(())
}
pub fn encrypted_identity_exists() -> bool
{
    std::path::Path::new(&default_identity_json_path()).exists()
}
pub fn autoload_identity() 
-> Option<(String, String, String, String)> 
{
    let path = default_identity_path();
    load_identity_any(&path).ok()
}
pub fn autoload_identity_json(password: &str,) 
-> CryptoResult<(String, String, String, String)>
{
    let path = default_identity_json_path();
    load_identity_json(&path, password,)
}
pub fn contacts_autoload_status() -> (bool, String) 
{
    let path = default_contacts_path();
    let exists = Path::new(&path).is_file();

    (exists, path)
}

pub fn autosave_contacts( contacts: &[Contact] ) 
-> CryptoResult<String>
{
    let path = default_contacts_path();
    save_contacts(&path, contacts)?;

    Ok(path)
}
pub fn autoload_contacts() 
-> Vec<Contact> 
{
    let path = default_contacts_path();
    load_contacts(&path).unwrap_or_default()
}
pub fn save_contacts(path: &str, contacts: &[Contact],) 
-> CryptoResult<()> 
{
    let json = serde_json::to_string_pretty(contacts)?;
    std::fs::write( path,json)?;
    Ok(())
}

pub fn load_contacts( path: &str,) 
-> CryptoResult<Vec<Contact>> 
{
    let json = std::fs::read_to_string(path)?;
    let contacts = serde_json::from_str( &json)?;
    Ok(contacts)
}

pub fn generate_keys() 
-> CryptoResult<(AgePublicKey, AgePrivateKey)> 
{
    let identity = x25519::Identity::generate();
    let public_key = AgePublicKey::new(identity.to_public().to_string());
    let private_key = AgePrivateKey::new(identity.to_string().expose_secret().to_string());
    Ok((public_key, private_key))
}


/// Deriva la clave pública age a partir de una clave privada AGE-SECRET-KEY.
pub fn public_from_private(private_key_str: &str) -> CryptoResult<AgePublicKey> {
    let identity = x25519::Identity::from_str(private_key_str.trim())
        .map_err(|e| CryptoError::InvalidPrivateKey(format!("{}", e)))?;
    Ok(AgePublicKey::new(identity.to_public().to_string()))
}

/// Comprueba que una pareja de claves age es coherente.
pub fn key_pair_matches(public_key: &str, private_key: &str) -> bool {
    public_from_private(private_key)
        .map(|derived| derived.as_str() == public_key.trim())
        .unwrap_or(false)
}

pub fn generate_signing_keys() 
-> CryptoResult<(SigningPublicKey, SigningPrivateKey)>
{
    use ed25519_dalek::SigningKey;
    use rand::rngs::OsRng;
    let signing_key = SigningKey::generate(&mut OsRng);
    let verifying_key = signing_key.verifying_key();
    let public_b64 = SigningPublicKey::new(base64::engine::general_purpose::STANDARD.encode(verifying_key.as_bytes()));
    let private_b64 = SigningPrivateKey::new(base64::engine::general_purpose::STANDARD.encode(signing_key.to_bytes()));
    Ok((public_b64, private_b64))
}

pub fn validate_signing_public_key(key: &str) 
-> CryptoResult<()>
{
    use base64::engine::general_purpose::STANDARD;
    let bytes = STANDARD.decode(key.trim())?;
    if bytes.len() != 32 {
        return Err(CryptoError::SigningPublic32);
    }
    Ok(())
}

pub fn validate_signing_private_key(key: &str) -> CryptoResult<()>
{
    use base64::engine::general_purpose::STANDARD;
    let bytes = STANDARD.decode(key.trim())?;
    if bytes.len() != 32 {
        return Err(CryptoError::SigningPrivate32);
    }
    Ok(())
}

pub fn validate_recipient_key( key: &str, ) 
-> CryptoResult<()> 
{
    let key = key.trim();
    if x25519::Recipient::from_str(key).is_ok()
        || age::ssh::Recipient::from_str(key).is_ok()
    {
        return Ok(());
    }
    Err(CryptoError::InvalidRecipient(key.to_string()))
}
pub fn validate_identity_key(key: &str, ) 
-> CryptoResult<()>
{
    x25519::Identity::from_str(key)
        .map(|_| ())
        .map_err(|e| CryptoError::Other(format!("{:?}", e)))
}

enum OwnedRecipient {
    X25519(x25519::Recipient),
    Ssh(age::ssh::Recipient),
}

fn parse_owned_recipient(raw: &str) -> CryptoResult<OwnedRecipient> {
    let raw = raw.trim();
    if let Ok(recipient) = x25519::Recipient::from_str(raw) {
        return Ok(OwnedRecipient::X25519(recipient));
    }
    age::ssh::Recipient::from_str(raw)
        .map(OwnedRecipient::Ssh)
        .map_err(|e| CryptoError::InvalidRecipient(format!("{e:?}")))
}

fn copy_with_progress<R: Read, W: Write>(
    input: &mut R,
    output: &mut W,
    file_len: u64,
    progress_tx: &Option<std::sync::mpsc::Sender<f32>>,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> CryptoResult<()> {
    let mut buffer = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        if cancel.map(|c| c.load(std::sync::atomic::Ordering::Relaxed)).unwrap_or(false) {
            return Err(CryptoError::Other("cancelled".into()));
        }
        let n = input.read(&mut buffer)
            .map_err(|e| CryptoError::Read(format!("{}", e)))?;
        if n == 0 {
            break;
        }
        output.write_all(&buffer[..n])
            .map_err(|e| CryptoError::Write(format!("{}", e)))?;
        total += n as u64;
        if let Some(tx) = progress_tx {
            if file_len > 0 {
                let p = (total as f32 / file_len as f32).min(0.95);
                let _ = tx.send(p);
            }
        }
    }
    Ok(())
}

fn build_encryptor(
    recipients: &[String],
    passphrase: Option<&str>,
    scrypt_log_n: Option<u8>,
) -> CryptoResult<Encryptor> {
    if let Some(pass) = passphrase {
        if pass.is_empty() {
            return Err(CryptoError::Other("err_passphrase_required".into()));
        }
        let mut recipient = age::scrypt::Recipient::new(
            age::secrecy::SecretString::from(pass.to_string()),
        );
        if let Some(log_n) = scrypt_log_n {
            recipient.set_work_factor(log_n);
        }
        return Encryptor::with_recipients(std::iter::once(&recipient as &dyn age::Recipient))
            .map_err(|e| CryptoError::CannotCreateEncryptor(format!("{}", e)));
    }

    let owned: Vec<OwnedRecipient> = recipients.iter()
        .map(|r| parse_owned_recipient(r))
        .collect::<CryptoResult<_>>()?;
    if owned.is_empty() {
        return Err(CryptoError::InvalidRecipient("empty".into()));
    }
    let refs: Vec<&dyn age::Recipient> = owned.iter().map(|r| match r {
        OwnedRecipient::X25519(v) => v as &dyn age::Recipient,
        OwnedRecipient::Ssh(v) => v as &dyn age::Recipient,
    }).collect();
    Encryptor::with_recipients(refs.into_iter())
        .map_err(|e| CryptoError::CannotCreateEncryptor(format!("{}", e)))
}

/// Cifra un archivo.
/// `passphrase` activa el destinatario scrypt de age (`age -p`) y no se puede
/// mezclar con claves públicas. `armor` escribe el `.age` en ASCII.
/// `scrypt_log_n` solo sirve para pruebas; en uso normal debe ser `None`.
pub fn encrypt_file_with_options(
    input_file: &str,
    output_file: &str,
    recipients: &[String],
    passphrase: Option<&str>,
    armor: bool,
    scrypt_log_n: Option<u8>,
    progress_tx: Option<std::sync::mpsc::Sender<f32>>,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> CryptoResult<()> {
    let encryptor = build_encryptor(recipients, passphrase, scrypt_log_n)?;

    let mut input = File::open(input_file)
        .map_err(|e| CryptoError::CannotOpenInput(format!("{}", e)))?;
    let file_len = input.metadata().map(|m| m.len()).unwrap_or(0);
    let final_path = PathBuf::from(output_file);
    let mut partial = PartialOutput {
        path: partial_output_path(&final_path),
        keep: false,
    };
    let output_file_handle = File::create(&partial.path)
        .map_err(|e| CryptoError::CannotCreateOutput(format!("{}", e)))?;

    if armor {
        let armored = age::armor::ArmoredWriter::wrap_output(
            output_file_handle,
            age::armor::Format::AsciiArmor,
        )
        .map_err(|e| CryptoError::EncryptStart(format!("{}", e)))?;
        let mut output = encryptor.wrap_output(armored)
            .map_err(|e| CryptoError::EncryptStart(format!("{}", e)))?;
        copy_with_progress(&mut input, &mut output, file_len, &progress_tx, cancel)?;
        let mut armored = output.finish()
            .map_err(|e| CryptoError::EncryptFinalize(format!("{}", e)))?;
        let mut file = armored.finish()
            .map_err(|e| CryptoError::EncryptFinalize(format!("{}", e)))?;
        file.sync_all().map_err(|e| CryptoError::WriteFinalize(format!("{}", e)))?;
    } else {
        let mut output = encryptor.wrap_output(output_file_handle)
            .map_err(|e| CryptoError::EncryptStart(format!("{}", e)))?;
        copy_with_progress(&mut input, &mut output, file_len, &progress_tx, cancel)?;
        let mut file = output.finish()
            .map_err(|e| CryptoError::EncryptFinalize(format!("{}", e)))?;
        file.sync_all().map_err(|e| CryptoError::WriteFinalize(format!("{}", e)))?;
    }

    std::fs::rename(&partial.path, &final_path)
        .map_err(|e| CryptoError::CannotCreateOutput(format!("{}", e)))?;
    partial.keep = true;
    if let Some(tx) = &progress_tx {
        let _ = tx.send(1.0);
    }
    Ok(())
}

pub fn encrypt_file_with_progress(
    input_file: &str,
    output_file: &str,
    recipients: &[String],
    progress_tx: Option<std::sync::mpsc::Sender<f32>>,
) -> CryptoResult<()> 
{
    encrypt_file_with_options(input_file, output_file, recipients, None, false, None, progress_tx, None)
}

pub fn encrypt_file( input_file: &str, output_file: &str, recipients: &[String],) 
-> CryptoResult<()> 
{
    encrypt_file_with_progress(input_file, output_file, recipients, None)
}

pub fn decrypt_file( input_file: &str, output_file: &str, private_key_str: &str, ) 
-> CryptoResult<()> 
{
    decrypt_file_with_progress(input_file, output_file, private_key_str, None)
}

/// Descifra un `.age` binario o con armor ASCII.
/// Si el archivo es de contraseña (`scrypt`), usa `passphrase`.
/// Si no, usa la identidad age X25519.
pub fn decrypt_file_auto(
    input_file: &str,
    output_file: &str,
    age_identity: Option<&str>,
    passphrase: Option<&str>,
    progress_tx: Option<std::sync::mpsc::Sender<f32>>,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> CryptoResult<()> {
    let input = File::open(input_file)
        .map_err(|e| CryptoError::CannotOpenInput(format!("{}", e)))?;
    let file_len = input.metadata().map(|m| m.len()).unwrap_or(0);
    let armored = age::armor::ArmoredReader::new(input);
    let decryptor = Decryptor::new(armored)
        .map_err(|e| CryptoError::CannotCreateDecryptor(format!("{}", e)))?;

    let map_decrypt_err = |e: age::DecryptError| {
        let msg = e.to_string();
        if msg.contains("No matching keys") || msg.contains("no matching") {
            CryptoError::NoMatchingKeys
        } else {
            CryptoError::DecryptStart(format!("{}", e))
        }
    };

    let mut reader = if decryptor.is_scrypt() {
        let pass = passphrase
            .filter(|p| !p.is_empty())
            .ok_or_else(|| CryptoError::Other("err_passphrase_required".into()))?;
        let identity = age::scrypt::Identity::new(
            age::secrecy::SecretString::from(pass.to_string()),
        );
        decryptor
            .decrypt(std::iter::once(&identity as &dyn age::Identity))
            .map_err(map_decrypt_err)?
    } else {
        let key = age_identity
            .map(str::trim)
            .filter(|k| !k.is_empty())
            .ok_or_else(|| CryptoError::InvalidPrivateKey("missing".into()))?;
        let identity = x25519::Identity::from_str(key)
            .map_err(|e| CryptoError::InvalidPrivateKey(format!("{}", e)))?;
        decryptor
            .decrypt(std::iter::once(&identity as &dyn age::Identity))
            .map_err(map_decrypt_err)?
    };

    let final_path = PathBuf::from(output_file);
    let mut partial = PartialOutput {
        path: partial_output_path(&final_path),
        keep: false,
    };
    let mut output = File::create(&partial.path)
        .map_err(|e| CryptoError::CannotCreateOutput(format!("{}", e)))?;

    let mut buffer = [0u8; 64 * 1024];
    let mut total_written = 0u64;
    loop {
        if cancel.map(|c| c.load(std::sync::atomic::Ordering::Relaxed)).unwrap_or(false) {
            return Err(CryptoError::Other("cancelled".into()));
        }
        let n = reader.read(&mut buffer)
            .map_err(|e| CryptoError::ReadDecrypted(format!("{}", e)))?;
        if n == 0 { break; }
        output.write_all(&buffer[..n])
            .map_err(|e| CryptoError::Write(format!("{}", e)))?;
        total_written += n as u64;
        if let Some(tx) = &progress_tx {
            if file_len > 0 {
                let p = (total_written as f32 / file_len as f32).min(0.95);
                let _ = tx.send(p);
            }
        }
    }
    output.flush().map_err(|e| CryptoError::WriteFinalize(format!("{}", e)))?;
    drop(output);
    std::fs::rename(&partial.path, &final_path)
        .map_err(|e| CryptoError::CannotCreateOutput(format!("{}", e)))?;
    partial.keep = true;
    if let Some(tx) = &progress_tx {
        let _ = tx.send(1.0);
    }
    Ok(())
}

pub fn decrypt_file_with_progress(
    input_file: &str,
    output_file: &str,
    private_key_str: &str,
    progress_tx: Option<std::sync::mpsc::Sender<f32>>,
) -> CryptoResult<()> 
{
    decrypt_file_auto(input_file, output_file, Some(private_key_str), None, progress_tx, None)
}

/// Firma un archivo con la clave privada de firma Ed25519 (base64).
/// Genera un archivo .sig junto al archivo firmado.
///
/// El formato nuevo (cabecera `age-gui-sig-v2`) es Ed25519ph sobre SHA-512
/// del archivo, leído por bloques. Las firmas antiguas —base64 puro de una
/// firma Ed25519 de los bytes crudos— siguen verificándose.
pub fn sign_file(file_path: &str, signing_private_key_b64: &str) -> CryptoResult<String>
{
    use ed25519_dalek::SigningKey;
    use base64::engine::general_purpose::STANDARD;

    let private_bytes = STANDARD.decode(signing_private_key_b64.trim())
        .map_err(|e| CryptoError::InvalidSigningPrivate(format!("{}", e)))?;
    if private_bytes.len() != 32 {
        return Err(CryptoError::SigningPrivate32);
    }
    let signing_key = SigningKey::from_bytes(private_bytes.as_slice().try_into()
        .map_err(|_| CryptoError::CreateSigningKey)?);

    let digest = hash_file_sha512(file_path)?;
    let signature = signing_key
        .sign_prehashed(digest, Some(SIG_V2_CONTEXT))
        .map_err(|e| CryptoError::Other(format!("err_create_signing_key: {}", e)))?;
    let body = format!("{}\n{}\n", SIG_V2_HEADER, STANDARD.encode(signature.to_bytes()));

    let sig_path = format!("{}.sig", file_path);
    write_atomic(&sig_path, body.as_bytes(), false)?;

    Ok(sig_path)
}

/// Verifica la firma de un archivo usando la clave pública de firma (base64).
pub fn verify_file(file_path: &str, sig_path: &str, signing_public_key_b64: &str) -> CryptoResult<bool>
{
    use ed25519_dalek::{VerifyingKey, Signature, Verifier};
    use base64::engine::general_purpose::STANDARD;

    let public_bytes = STANDARD.decode(signing_public_key_b64.trim())
        .map_err(|e| CryptoError::InvalidSigningPublic(format!("{}", e)))?;
    if public_bytes.len() != 32 {
        return Err(CryptoError::SigningPublic32);
    }
    let verifying_key = VerifyingKey::from_bytes(public_bytes.as_slice().try_into()
        .map_err(|_| CryptoError::CreateVerifyingKey)?)
        .map_err(|e| CryptoError::InvalidPublicKey(format!("{}", e)))?;

    let sig_text = std::fs::read_to_string(sig_path)?;
    let trimmed = sig_text.trim();
    let (prehashed, sig_b64) = if let Some(rest) = trimmed.strip_prefix(SIG_V2_HEADER) {
        (true, rest.trim())
    } else {
        (false, trimmed)
    };
    let sig_bytes = STANDARD.decode(sig_b64)
        .map_err(|e| CryptoError::InvalidSignature(format!("{}", e)))?;
    let signature = Signature::from_slice(&sig_bytes)
        .map_err(|e| CryptoError::InvalidSigFormat(format!("{}", e)))?;

    let verify_result = if prehashed {
        let digest = hash_file_sha512(file_path)?;
        verifying_key.verify_prehashed(digest, Some(SIG_V2_CONTEXT), &signature)
    } else {
        // Formato anterior: firma de los bytes crudos. Exige el archivo en memoria.
        let data = std::fs::read(file_path)?;
        verifying_key.verify(&data, &signature)
    };

    verify_result
        .map(|_| true)
        .map_err(|e| CryptoError::VerifyFailed(format!("{}", e)))
}

pub fn unique_encrypted_filename( path: &str, ) 
-> String 
{
    if !Path::new(path).exists() 
    { 
        return path.to_string(); 
    }

    let p = Path::new(path);
    let parent = p.parent().unwrap_or(Path::new(""));
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("archivo");
    let ext = p.extension().map(|e| e.to_string_lossy().to_string());

    let mut counter = 1;
    loop 
    {
        let name = if let Some(ref e) = ext {
            format!("{}_({}).{}", stem, counter, e)
        } else {
            format!("{}_({})", stem, counter)
        };
        let candidate = parent.join(name);
        if !candidate.exists() 
        {
            return candidate.to_string_lossy().to_string();
        }
        counter += 1;
    }
}

pub fn unique_decrypted_filename( path: &str,) 
-> String 
{
    let original = Path::new(path);
    if !original.exists() 
    {
        return path.to_string();
    }

    let parent = original.parent().unwrap_or(Path::new(""));
    let stem = original.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("archivo")
        .to_string();
    let extension = original.extension().map(|e| e.to_string_lossy().to_string());

    let mut counter = 1;
    loop 
    {
        let filename = match &extension 
        {
            Some(ext) => format!( "{}_({}).{}", stem, counter, ext),
            None => format!( "{}_({})",  stem, counter) 
        };

        let candidate = parent.join(filename);

        if !candidate.exists() 
        {
            return candidate .to_string_lossy().to_string();
        }
        counter += 1;
    }
}

pub fn decrypted_base_filename( encrypted_path: &str,) 
-> String {

    let filename = std::path::Path::new(encrypted_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("archivo.age")
        .to_string();

    let parent = std::path::Path::new(encrypted_path)
            .parent()
            .unwrap_or(std::path::Path::new(""));

    let restored = if let Some(pos) = filename.rfind(".age")
    {
        filename[..pos].to_string()
    } else
    {
        filename.to_string()
    };

    parent.join(restored).to_string_lossy().to_string()
}


/// Ruta del archivo de firma que acompaña a una identidad age.
pub fn signing_sidecar_path(identity_path: &str) -> String {
    format!("{identity_path}.sign")
}

/// Escribe una identidad que `age` y `age-keygen` pueden leer.
/// Devuelve la clave pública derivada de la privada.
pub fn save_age_identity(path: &str, public_key: &str, private_key: &str) -> CryptoResult<String> {
    let derived = public_from_private(private_key)?;
    if !public_key.trim().is_empty() && derived.as_str() != public_key.trim() {
        return Err(CryptoError::Other("err_key_pair_mismatch".into()));
    }
    let body = format!("# public key: {}\n{}\n", derived.as_str(), private_key.trim());
    write_atomic(path, body.as_bytes(), true)?;
    Ok(derived.to_string())
}

pub fn save_signing_sidecar(path: &str, signing_public: &str, signing_private: &str) -> CryptoResult<()> {
    let body = format!(
        "# age-gui signing keys\nSIGNING_PUBLIC_KEY={}\nSIGNING_PRIVATE_KEY={}\n",
        signing_public.trim(),
        signing_private.trim(),
    );
    write_atomic(path, body.as_bytes(), true)?;
    Ok(())
}

fn load_signing_sidecar(path: &str) -> CryptoResult<(String, String)> {
    let content = std::fs::read_to_string(path)?;
    let mut signing_public = String::new();
    let mut signing_private = String::new();
    for line in content.lines() {
        if let Some(value) = line.strip_prefix("SIGNING_PUBLIC_KEY=") {
            signing_public = value.to_string();
        }
        if let Some(value) = line.strip_prefix("SIGNING_PRIVATE_KEY=") {
            signing_private = value.to_string();
        }
    }
    if signing_public.is_empty() && signing_private.is_empty() {
        return Err(CryptoError::InvalidKeysFile);
    }
    Ok((signing_public, signing_private))
}

/// Identidad age estándar más, si existen, las claves de firma en `{ruta}.sign`.
/// También abre el formato antiguo `PUBLIC_KEY=` / `PRIVATE_KEY=`.
pub fn load_identity_any(path: &str) -> CryptoResult<(String, String, String, String)> {
    let content = std::fs::read_to_string(path)?;
    let looks_age = content.lines().any(|line| line.trim().starts_with("AGE-SECRET-KEY-"));
    if looks_age {
        let mut private_key = None;
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with("AGE-SECRET-KEY-") {
                if private_key.is_some() {
                    break;
                }
                validate_identity_key(line)?;
                private_key = Some(line.to_string());
            } else {
                return Err(CryptoError::InvalidKeysFile);
            }
        }
        let private_key = private_key.ok_or(CryptoError::InvalidKeysFile)?;
        let public_key = public_from_private(&private_key)?.to_string();
        let (signing_public, signing_private) = load_signing_sidecar(&signing_sidecar_path(path))
            .unwrap_or_else(|_| (String::new(), String::new()));
        return Ok((public_key, private_key, signing_public, signing_private));
    }

    let mut loaded = load_keys(path)?;
    if loaded.2.is_empty() && loaded.3.is_empty() {
        if let Ok((signing_public, signing_private)) = load_signing_sidecar(&signing_sidecar_path(path)) {
            loaded.2 = signing_public;
            loaded.3 = signing_private;
        }
    }
    Ok(loaded)
}

/// Guarda la identidad en formato age y las claves de firma en un archivo aparte.
pub fn save_portable_identity(
    path: &str,
    public_key: &str,
    private_key: &str,
    signing_public: &str,
    signing_private: &str,
) -> CryptoResult<()> {
    save_age_identity(path, public_key, private_key)?;
    let side = signing_sidecar_path(path);
    if signing_public.trim().is_empty() && signing_private.trim().is_empty() {
        let _ = std::fs::remove_file(&side);
        Ok(())
    } else {
        save_signing_sidecar(&side, signing_public, signing_private)
    }
}

// sistema para exportar e importar "mis_claves.agekey" en texto plano 
pub fn save_keys( path: &str, public_key: &str, private_key: &str, signing_public: &str, signing_private: &str,) 
-> CryptoResult<()> 
{
    let content = format!(
        "PUBLIC_KEY={}\nPRIVATE_KEY={}\nSIGNING_PUBLIC_KEY={}\nSIGNING_PRIVATE_KEY={}\n",
        public_key, private_key, signing_public, signing_private
    );
    write_atomic(path, content.as_bytes(), true)?;
    Ok(())
}
pub fn load_keys( path: &str, ) 
-> CryptoResult<(String, String, String, String)> 
{
    let content = std::fs::read_to_string(path)?;
    let mut public_key = String::new();
    let mut private_key = String::new();
    let mut signing_public = String::new();
    let mut signing_private = String::new();

    for line in content.lines()
    {
        if let Some(value) = line.strip_prefix( "PUBLIC_KEY=" ) {
            public_key = value.to_string();
        }
        if let Some(value) = line.strip_prefix( "PRIVATE_KEY=" ) {
            private_key = value.to_string();
        }
        if let Some(value) = line.strip_prefix( "SIGNING_PUBLIC_KEY=" ) {
            signing_public = value.to_string();
        }
        if let Some(value) = line.strip_prefix( "SIGNING_PRIVATE_KEY=" ) {
            signing_private = value.to_string();
        }
    }

    if public_key.is_empty() || private_key.is_empty()
    {
        return Err( CryptoError::InvalidKeysFile );
    }

    Ok(( public_key, private_key, signing_public, signing_private ))
}

// sistema para cifrar y descifrar la identidad emisora
pub fn generate_salt() -> String 
{
    let mut salt =  [0u8; 16];  
    rand::thread_rng().fill_bytes(&mut salt);
    general_purpose::STANDARD.encode(salt)
}
pub fn generate_nonce() -> String 
{
    let mut nonce = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut nonce);
    general_purpose::STANDARD.encode(nonce)
}
pub fn save_identity_json(
    path: &str,
    public_key: &str,
    private_key: &str,
    signing_public: &str,
    signing_private: &str,
    encrypted: bool,
    password: &str,
) -> CryptoResult<()> 
{
    let identity = if encrypted 
    {
        let salt = generate_salt();
        let nonce = generate_nonce();
        let ciphertext = encrypt_private_key(
            private_key, password, &salt, &nonce, )?;
        // Cada secreto tiene su propio nonce. Reutilizarlo con AES-GCM
        // permitiría recuperar las dos claves privadas.
        let (signing_ciphertext, signing_nonce) = if !signing_private.is_empty() {
            let signing_nonce = generate_nonce();
            let ct = encrypt_private_key(signing_private, password, &salt, &signing_nonce)?;
            (Some(ct), Some(signing_nonce))
        } else {
            (None, None)
        };
        IdentityFile 
        { 
            encrypted: true, public_key:public_key.to_string(), 
            private_key: None,
            salt: Some(salt),
            nonce: Some(nonce),
            ciphertext:  Some(ciphertext),
            signing_public_key: if signing_public.is_empty() { None } else { Some(signing_public.to_string()) },
            signing_private_key: None,
            signing_ciphertext,
            signing_nonce,
        }
    } else 
    {
        IdentityFile 
        {
            encrypted: false,
            public_key: public_key.to_string(),
            private_key: Some(private_key.to_string()),
            salt: None,
            nonce: None,
            ciphertext: None,
            signing_public_key: if signing_public.is_empty() { None } else { Some(signing_public.to_string()) },
            signing_private_key: if signing_private.is_empty() { None } else { Some(signing_private.to_string()) },
            signing_ciphertext: None,
            signing_nonce: None,
        }
    };

    let json = serde_json::to_string_pretty(&identity)?;
    write_atomic(path, json.as_bytes(), true)?;

    Ok(())
}
pub fn derive_key( password: &str, salt_b64: &str,) 
-> CryptoResult<[u8; 32]> 
{
    let salt = general_purpose::STANDARD.decode(salt_b64)?;
    let mut key = [0u8; 32];

    // Parámetros más robustos que Argon2::default()
    let params = argon2::Params::new(64 * 1024, 3, 1, Some(32))
        .map_err(|e| CryptoError::InvalidArgon2(format!("{}", e)))?;
    let argon2 = Argon2::new(
        argon2::Algorithm::Argon2id,
        argon2::Version::V0x13,
        params,
    );

    argon2.hash_password_into(
        password.as_bytes(),
        &salt,
        &mut key, ).map_err(|e| CryptoError::Other(format!("{:?}", e)))?;

    Ok(key)
}
pub fn encrypt_private_key( private_key: &str,password: &str,salt_b64: &str,nonce_b64: &str,) 
-> CryptoResult<String> 
{
    let mut key = derive_key(password,salt_b64,)?;
    let result = (|| {
        let cipher = Aes256Gcm::new_from_slice(&key)
            .map_err(|e| CryptoError::Other(format!("{:?}", e)))?;
        let nonce = Nonce::from(nonce_from_b64(nonce_b64)?);

        let ciphertext = cipher.encrypt(&nonce, private_key.as_bytes(),)
            .map_err(|e| CryptoError::Other(format!("{:?}", e)))?;

        Ok(general_purpose::STANDARD.encode(ciphertext))
    })();
    key.zeroize();
    result
}
pub fn decrypt_private_key(
    ciphertext_b64: &str,
    password: &str,
    salt_b64: &str,
    nonce_b64: &str,
) -> CryptoResult<String>
{
    let mut key = derive_key(password, salt_b64,)?;
    let result = (|| {
        let cipher = Aes256Gcm::new_from_slice(&key)
            .map_err(|e| CryptoError::Other(format!("{:?}", e)))?;
        let nonce = Nonce::from(nonce_from_b64(nonce_b64)?);

        let ciphertext = general_purpose::STANDARD.decode(ciphertext_b64)?;
        let plaintext = cipher.decrypt(&nonce, ciphertext.as_ref(),)
            .map_err(|e| CryptoError::Other(format!("{:?}", e)))?;

        String::from_utf8(plaintext).map_err(Into::into)
    })();
    key.zeroize();
    result
}

pub fn load_identity_json(
    path: &str,
    password: &str, ) 
    -> CryptoResult<(String, String, String, String)>
{
    let json =  std::fs::read_to_string(path)?;
    let identity: IdentityFile = serde_json::from_str(&json)?;
    let signing_pub = identity.signing_public_key.clone().unwrap_or_default();
    if identity.encrypted 
    {
        let private_key = decrypt_private_key(
                identity.ciphertext.as_ref()
                    .ok_or_else(|| CryptoError::CiphertextMissing)?,
                password, identity.salt.as_ref()
                    .ok_or_else(|| CryptoError::Other("salt ausente".into()))?,
                identity.nonce.as_ref()
                    .ok_or_else(|| CryptoError::Other("nonce ausente".into()))?,
            )?;
        // Identidades antiguas cifraban las dos claves con el mismo nonce.
        let legacy_shared_nonce = identity.signing_ciphertext.is_some()
            && identity.signing_nonce.is_none();
        let signing_priv = if let Some(ct) = &identity.signing_ciphertext {
            let salt = identity.salt.as_ref()
                .ok_or_else(|| CryptoError::SigningKeyDecrypt("salt ausente".into()))?;
            let nonce = identity.signing_nonce.as_ref()
                .or(identity.nonce.as_ref())
                .ok_or_else(|| CryptoError::SigningKeyDecrypt("nonce ausente".into()))?;
            decrypt_private_key(ct, password, salt, nonce)
                .map_err(|e| CryptoError::SigningKeyDecrypt(e.to_string()))?
        } else {
            String::new()
        };
        if legacy_shared_nonce {
            let _ = save_identity_json(
                path,
                &identity.public_key,
                &private_key,
                &signing_pub,
                &signing_priv,
                true,
                password,
            );
        }
        Ok((identity.public_key, private_key, signing_pub, signing_priv))
    } else 
    {
        let signing_priv = identity.signing_private_key.unwrap_or_default();
        Ok((identity.public_key, identity.private_key
                .ok_or_else(|| CryptoError::Other("private_key ausente".into()))?, signing_pub, signing_priv))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn tmp_dir(label: &str) -> PathBuf {
        let n = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("age-gui-{label}-{n}"));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn assert_owner_only(path: &Path) {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
        #[cfg(not(unix))]
        {
            let _ = path;
        }
    }

    #[test]
    fn bad_nonce_is_an_error_not_a_panic() {
        let err = nonce_from_b64("AAAA").unwrap_err();
        assert!(err.to_string().contains("err_invalid_nonce"), "{err}");
        assert!(nonce_from_b64(&generate_nonce()).is_ok());
    }

    #[test]
    fn partial_output_removed_when_not_committed() {
        let dir = tmp_dir("partial");
        let path = dir.join("out.age.partial");
        std::fs::write(&path, b"junk").unwrap();
        {
            let _guard = PartialOutput { path: path.clone(), keep: false };
        }
        assert!(!path.exists());
    }

    #[test]
    fn private_key_file_is_owner_only() {
        let dir = tmp_dir("keys");
        let path = dir.join("identity.agekey");
        save_keys(
            path.to_str().unwrap(),
            "age1public",
            "AGE-SECRET-KEY-1EXAMPLE",
            "cHVi",
            "cHJp",
        )
        .unwrap();
        assert_owner_only(&path);
        let loaded = load_keys(path.to_str().unwrap()).unwrap();
        assert_eq!(loaded.1, "AGE-SECRET-KEY-1EXAMPLE");
        assert_eq!(loaded.3, "cHJp");
    }

    #[test]
    fn encrypted_identity_uses_distinct_nonces() {
        let dir = tmp_dir("id");
        let path = dir.join("identity.agejson");
        let password = "Correct-Horse-1!";
        save_identity_json(
            path.to_str().unwrap(),
            "age1public",
            "AGE-SECRET-KEY-1EXAMPLE",
            "signing-public",
            "signing-private",
            true,
            password,
        )
        .unwrap();

        let raw = std::fs::read_to_string(&path).unwrap();
        let stored: IdentityFile = serde_json::from_str(&raw).unwrap();
        assert_ne!(stored.nonce, stored.signing_nonce);
        assert!(stored.signing_nonce.is_some());
        assert_owner_only(&path);

        let loaded = load_identity_json(path.to_str().unwrap(), password).unwrap();
        assert_eq!(loaded.1, "AGE-SECRET-KEY-1EXAMPLE");
        assert_eq!(loaded.3, "signing-private");

        let mut tampered: serde_json::Value = serde_json::from_str(&raw).unwrap();
        tampered["signing_ciphertext"] = serde_json::Value::String("AAAA".into());
        let bad = dir.join("bad.agejson");
        std::fs::write(&bad, tampered.to_string()).unwrap();
        let err = load_identity_json(bad.to_str().unwrap(), password).unwrap_err();
        assert!(
            err.to_string().starts_with("err_signing_key_decrypt"),
            "{err}"
        );
    }

    #[test]
    fn legacy_shared_nonce_still_opens_and_is_rewritten() {
        let dir = tmp_dir("legacy");
        let path = dir.join("legacy.agejson");
        let password = "Correct-Horse-1!";
        let salt = generate_salt();
        let nonce = generate_nonce();
        let identity = IdentityFile {
            encrypted: true,
            public_key: "age1public".into(),
            private_key: None,
            salt: Some(salt.clone()),
            nonce: Some(nonce.clone()),
            ciphertext: Some(encrypt_private_key("AGE-SECRET", password, &salt, &nonce).unwrap()),
            signing_public_key: Some("signing-public".into()),
            signing_private_key: None,
            signing_ciphertext: Some(
                encrypt_private_key("SIGNING-SECRET", password, &salt, &nonce).unwrap(),
            ),
            signing_nonce: None,
        };
        std::fs::write(&path, serde_json::to_string_pretty(&identity).unwrap()).unwrap();

        let loaded = load_identity_json(path.to_str().unwrap(), password).unwrap();
        assert_eq!(loaded.1, "AGE-SECRET");
        assert_eq!(loaded.3, "SIGNING-SECRET");

        let rewritten: IdentityFile =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert!(rewritten.signing_nonce.is_some());
        assert_ne!(rewritten.nonce, rewritten.signing_nonce);

        let again = load_identity_json(path.to_str().unwrap(), password).unwrap();
        assert_eq!(again.3, "SIGNING-SECRET");
    }

    #[test]
    fn encrypt_roundtrip_does_not_leave_partial_and_failure_cleans_up() {
        let dir = tmp_dir("enc");
        let input = dir.join("plain.txt");
        std::fs::write(&input, b"hello age gui").unwrap();
        let (public, private) = generate_keys().unwrap();
        let output = dir.join("plain.txt.age");
        encrypt_file(
            input.to_str().unwrap(),
            output.to_str().unwrap(),
            &[public.to_string()],
        )
        .unwrap();
        assert!(output.is_file());
        assert!(!partial_output_path(&output).exists());

        let decoded = dir.join("decoded.txt");
        decrypt_file(
            output.to_str().unwrap(),
            decoded.to_str().unwrap(),
            private.as_str(),
        )
        .unwrap();
        assert_eq!(std::fs::read(&decoded).unwrap(), b"hello age gui");
        assert!(!partial_output_path(&decoded).exists());

        let folder = dir.join("not-a-file");
        std::fs::create_dir(&folder).unwrap();
        let broken = dir.join("broken.age");
        assert!(encrypt_file(
            folder.to_str().unwrap(),
            broken.to_str().unwrap(),
            &[public.to_string()],
        )
        .is_err());
        assert!(!broken.exists());
        assert!(!partial_output_path(&broken).exists());
    }

    #[test]
    fn signatures_stream_and_legacy_files_still_verify() {
        use base64::engine::general_purpose::STANDARD;
        use ed25519_dalek::{Signer, SigningKey};

        let dir = tmp_dir("sig");
        let file = dir.join("doc.bin");
        let mut data = vec![0u8; 200_000];
        rand::thread_rng().fill_bytes(&mut data);
        std::fs::write(&file, &data).unwrap();

        let (public, private) = generate_signing_keys().unwrap();
        let sig_path = sign_file(file.to_str().unwrap(), private.as_str()).unwrap();
        let body = std::fs::read_to_string(&sig_path).unwrap();
        assert!(body.starts_with("age-gui-sig-v2\n"));
        assert!(verify_file(file.to_str().unwrap(), &sig_path, public.as_str()).unwrap());

        let raw = STANDARD
            .decode(private.as_str())
            .unwrap();
        let key = SigningKey::from_bytes(raw.as_slice().try_into().unwrap());
        let legacy = STANDARD.encode(key.sign(&data).to_bytes());
        let legacy_path = dir.join("doc.bin.legacy.sig");
        std::fs::write(&legacy_path, legacy).unwrap();
        assert!(verify_file(
            file.to_str().unwrap(),
            legacy_path.to_str().unwrap(),
            public.as_str(),
        )
        .unwrap());
    }

    #[test]
    fn age_identity_roundtrip_is_cli_compatible_and_keeps_signing_aside() {
        let dir = tmp_dir("ageid");
        let (public, private) = generate_keys().unwrap();
        let (sign_pub, sign_priv) = generate_signing_keys().unwrap();
        let path = dir.join("identity.agekey");
        save_portable_identity(
            path.to_str().unwrap(),
            public.as_str(),
            private.as_str(),
            sign_pub.as_str(),
            sign_priv.as_str(),
        )
        .unwrap();

        let body = std::fs::read_to_string(&path).unwrap();
        assert!(body.starts_with(&format!("# public key: {}\n", public.as_str())));
        assert!(body.contains(private.as_str()));
        assert!(!body.contains("SIGNING_"));
        assert_owner_only(&path);

        let parsed = age::IdentityFile::from_buffer(std::io::Cursor::new(body.as_bytes())).unwrap();
        let recipients = parsed.to_recipients().unwrap();
        assert_eq!(recipients.len(), 1);

        let side = signing_sidecar_path(path.to_str().unwrap());
        assert_owner_only(Path::new(&side));
        let loaded = load_identity_any(path.to_str().unwrap()).unwrap();
        assert_eq!(loaded.0, public.as_str());
        assert_eq!(loaded.1, private.as_str());
        assert_eq!(loaded.2, sign_pub.as_str());
        assert_eq!(loaded.3, sign_priv.as_str());

        let legacy = dir.join("legacy.agekey");
        save_keys(
            legacy.to_str().unwrap(),
            public.as_str(),
            private.as_str(),
            sign_pub.as_str(),
            sign_priv.as_str(),
        )
        .unwrap();
        let from_legacy = load_identity_any(legacy.to_str().unwrap()).unwrap();
        assert_eq!(from_legacy.1, private.as_str());
        assert_eq!(from_legacy.3, sign_priv.as_str());
    }

    #[test]
    fn armor_and_passphrase_roundtrip() {
        let dir = tmp_dir("armor");
        let input = dir.join("plain.txt");
        std::fs::write(&input, b"armored secret").unwrap();
        let (public, private) = generate_keys().unwrap();
        let output = dir.join("plain.txt.age");
        encrypt_file_with_options(
            input.to_str().unwrap(),
            output.to_str().unwrap(),
            &[public.to_string()],
            None,
            true,
            None,
            None,
            None,
        )
        .unwrap();
        let armored = std::fs::read_to_string(&output).unwrap();
        assert!(armored.contains("-----BEGIN AGE ENCRYPTED FILE-----"));
        let decoded = dir.join("decoded.txt");
        decrypt_file_auto(
            output.to_str().unwrap(),
            decoded.to_str().unwrap(),
            Some(private.as_str()),
            None,
            None,
            None,
        )
        .unwrap();
        assert_eq!(std::fs::read(&decoded).unwrap(), b"armored secret");

        let pass_out = dir.join("pass.age");
        encrypt_file_with_options(
            input.to_str().unwrap(),
            pass_out.to_str().unwrap(),
            &[],
            Some("correct horse"),
            true,
            Some(10),
            None,
            None,
        )
        .unwrap();
        let pass_decoded = dir.join("pass-decoded.txt");
        decrypt_file_auto(
            pass_out.to_str().unwrap(),
            pass_decoded.to_str().unwrap(),
            None,
            Some("correct horse"),
            None,
            None,
        )
        .unwrap();
        assert_eq!(std::fs::read(&pass_decoded).unwrap(), b"armored secret");
        assert!(decrypt_file_auto(
            pass_out.to_str().unwrap(),
            dir.join("nope.txt").to_str().unwrap(),
            None,
            None,
            None,
            None,
        )
        .is_err());
    }

    #[test]
    fn ssh_ed25519_recipient_roundtrip() {
        let dir = tmp_dir("ssh");
        let key = dir.join("id_ed25519");
        let status = std::process::Command::new("ssh-keygen")
            .args(["-t", "ed25519", "-f"])
            .arg(&key)
            .args(["-N", "", "-q"])
            .status()
            .unwrap();
        assert!(status.success());
        let public_line = std::fs::read_to_string(dir.join("id_ed25519.pub")).unwrap();
        let public_line = public_line.trim();
        assert!(validate_recipient_key(public_line).is_ok());

        let input = dir.join("plain.txt");
        std::fs::write(&input, b"for ssh").unwrap();
        let output = dir.join("plain.txt.age");
        encrypt_file(input.to_str().unwrap(), output.to_str().unwrap(), &[public_line.to_string()])
            .unwrap();

        let pem = std::fs::read_to_string(&key).unwrap();
        let ssh_identity = age::ssh::Identity::from_buffer(std::io::Cursor::new(pem.as_bytes()), None)
            .unwrap();
        let encrypted = std::fs::File::open(&output).unwrap();
        let decryptor = Decryptor::new(age::armor::ArmoredReader::new(encrypted)).unwrap();
        let mut reader = decryptor
            .decrypt(std::iter::once(&ssh_identity as &dyn age::Identity))
            .unwrap();
        use std::io::Read;
        let mut plain = Vec::new();
        reader.read_to_end(&mut plain).unwrap();
        assert_eq!(plain, b"for ssh");
    }
}


// ─── QR helpers ─────────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug)]
pub struct QrContactData {
    pub name: String,
    pub email: String,
    pub age: String,
    #[serde(default)]
    pub sign: Option<String>,
}

pub fn generate_qr_png(data: &str) -> CryptoResult<Vec<u8>> {
    use qrcode::QrCode;
    use image::Luma;
    let code = QrCode::new(data.as_bytes())
        .map_err(|e| CryptoError::Other(format!("qr_encode: {e}")))?;
    let image = code.render::<Luma<u8>>()
        .min_dimensions(384, 384)
        .build();
    let mut buf = Vec::new();
    image::DynamicImage::ImageLuma8(image)
        .write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)
        .map_err(|e| CryptoError::Other(format!("qr_png: {e}")))?;
    Ok(buf)
}

pub fn decode_qr_from_image(path: &std::path::Path) -> CryptoResult<String> {
    let img = image::open(path)
        .map_err(|e| CryptoError::Other(format!("img_open: {e}")))?
        .to_luma8();
    let mut prepared = rqrr::PreparedImage::prepare(img);
    let grids = prepared.detect_grids();
    if grids.is_empty() {
        return Err(CryptoError::Other("qr_not_found".into()));
    }
    let mut content = Vec::new();
    grids[0].decode_to(&mut content)
        .map_err(|e| CryptoError::Other(format!("qr_decode: {e:?}")))?;
    String::from_utf8(content)
        .map_err(|e| CryptoError::Other(format!("qr_utf8: {e}")))
}

pub fn parse_qr_contact(json: &str) -> CryptoResult<QrContactData> {
    serde_json::from_str(json)
        .map_err(|e| CryptoError::Other(format!("qr_json: {e}")))
}

pub fn make_qr_contact_json(name: &str, email: &str, age: &str, sign: Option<&str>) -> String {
    let data = QrContactData {
        name: name.to_string(),
        email: email.to_string(),
        age: age.to_string(),
        sign: sign.map(|s| s.to_string()),
    };
    serde_json::to_string(&data).unwrap_or_else(|_| "{}".into())
}

pub fn sanitize_filename(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' { c } else { '_' })
        .collect::<String>()
        .trim()
        .to_string()
}
