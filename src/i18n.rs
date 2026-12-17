use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct I18n {
    strings: HashMap<String, String>,
    pub current_lang: String,
}

impl I18n {
    fn candidate_paths(lang: &str) -> Vec<PathBuf> {
        let filename = format!("{}.json", lang);
        let mut paths = vec![
            PathBuf::from("assets/i18n").join(&filename),
            PathBuf::from("../assets/i18n").join(&filename),
        ];
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                paths.push(dir.join("assets/i18n").join(&filename));
                paths.push(dir.join("../assets/i18n").join(&filename));
                paths.push(dir.join("../../assets/i18n").join(&filename));
            }
        }
        // Instalación de sistema
        paths.push(PathBuf::from("/usr/share/age-gui/assets/i18n").join(&filename));
        paths.push(PathBuf::from("/usr/local/share/age-gui/assets/i18n").join(&filename));
        paths
    }

    fn language_file_exists(lang: &str) -> bool {
        Self::candidate_paths(lang).iter().any(|path| path.is_file())
    }

    pub fn load(lang: &str) -> Self {
        for path in Self::candidate_paths(lang) {
            if path.is_file() {
                return Self::load_from_path(&path.to_string_lossy(), lang);
            }
        }
        if lang != "eo" {
            return Self::load("eo");
        }
        Self {
            strings: HashMap::new(),
            current_lang: lang.to_string(),
        }
    }

    pub fn load_from_path(path: &str, lang: &str) -> Self {
        let mut strings = HashMap::new();
        if let Ok(content) = std::fs::read_to_string(path) {
            if let Ok(map) = serde_json::from_str::<HashMap<String, String>>(&content) {
                strings = map;
            }
        }
        if strings.is_empty() && lang != "eo" {
            return Self::load("eo");
        }
        Self {
            strings,
            current_lang: lang.to_string(),
        }
    }

    pub fn tr(&self, key: &str) -> String {
        self.strings
            .get(key)
            .cloned()
            .unwrap_or_else(|| key.to_string())
    }

    pub fn set_language(&mut self, lang: &str) {
        *self = Self::load(lang);
    }

    pub fn load_custom(&mut self, path: &Path) {
        if let Some(name) = path.file_stem().and_then(|s| s.to_str()) {
            *self = Self::load_from_path(&path.to_string_lossy(), name);
        }
    }

    fn startup_language() -> String {
        let raw = Self::system_locale();
        let code = raw
            .split(['_', '-', '.'])
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        if !code.is_empty()
            && code != "c"
            && code != "posix"
            && Self::language_file_exists(&code)
        {
            code
        } else {
            "eo".to_string()
        }
    }

    fn system_locale() -> String {
        #[cfg(target_os = "macos")]
        {
            if let Some(lang) = macos_user_language() {
                return lang;
            }
        }

        #[cfg(windows)]
        {
            #[link(name = "kernel32")]
            unsafe extern "system" {
                fn GetUserDefaultLocaleName(buf: *mut u16, size: i32) -> i32;
            }
            let mut buf = [0u16; 85];
            let n = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
            if n > 1 {
                return String::from_utf16_lossy(&buf[..n as usize - 1]);
            }
            return String::new();
        }

        #[cfg(not(windows))]
        {
            for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
                if let Ok(value) = std::env::var(key) {
                    let value = value.trim();
                    if value.is_empty()
                        || value == "C"
                        || value == "POSIX"
                        || value.starts_with("C.")
                    {
                        continue;
                    }
                    return value.to_string();
                }
            }
            String::new()
        }
    }
}

#[cfg(target_os = "macos")]
fn macos_user_language() -> Option<String> {
    let output = std::process::Command::new("defaults")
        .args(["read", "-g", "AppleLanguages"])
        .output()
        .ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    for token in text.split('"') {
        let token = token.trim();
        if token.len() >= 2 && token.chars().next()?.is_ascii_alphabetic() {
            return Some(token.to_string());
        }
    }
    let output = std::process::Command::new("defaults")
        .args(["read", "-g", "AppleLocale"])
        .output()
        .ok()?;
    let text = String::from_utf8(output.stdout).ok()?.trim().to_string();
    if text.is_empty() { None } else { Some(text) }
}

impl Default for I18n {
    fn default() -> Self {
        Self::load(&Self::startup_language())
    }
}