use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, ErrorKind, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

const SETTINGS_VERSION: u32 = 1;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct AppSettings {
    pub version: u32,
    pub recent_projects: Vec<PathBuf>,
    pub editor: EditorSettings,
    pub tools: ToolSettings,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            version: SETTINGS_VERSION,
            recent_projects: Vec::new(),
            editor: EditorSettings::default(),
            tools: ToolSettings::default(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct EditorSettings {
    pub tab_width: u8,
    pub insert_spaces: bool,
    pub font_size: u8,
}

impl Default for EditorSettings {
    fn default() -> Self {
        Self {
            tab_width: 4,
            insert_spaces: true,
            font_size: 14,
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct ToolSettings {
    pub c_compiler: Option<PathBuf>,
    pub clangd: Option<PathBuf>,
    pub clang_format: Option<PathBuf>,
    pub clang_tidy: Option<PathBuf>,
}

impl AppSettings {
    pub fn validate(&self) -> Result<(), String> {
        if self.version != SETTINGS_VERSION {
            return Err(format!(
                "unsupported settings version {}; expected {SETTINGS_VERSION}",
                self.version
            ));
        }
        if !(1..=16).contains(&self.editor.tab_width) {
            return Err("editor.tab_width must be between 1 and 16".to_owned());
        }
        if !(8..=48).contains(&self.editor.font_size) {
            return Err("editor.font_size must be between 8 and 48".to_owned());
        }
        Ok(())
    }

    pub fn remember_project(&mut self, path: impl AsRef<Path>, limit: usize) {
        let path = path.as_ref().to_path_buf();
        self.recent_projects.retain(|recent| recent != &path);
        self.recent_projects.insert(0, path);
        self.recent_projects.truncate(limit);
    }
}

pub struct SettingsStore {
    path: PathBuf,
}

impl SettingsStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn load(&self) -> io::Result<AppSettings> {
        let content = match fs::read_to_string(&self.path) {
            Ok(content) => content,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Ok(AppSettings::default());
            }
            Err(error) => return Err(error),
        };
        let settings: AppSettings = toml::from_str(&content)
            .map_err(|error| io::Error::new(ErrorKind::InvalidData, error))?;
        settings
            .validate()
            .map_err(|error| io::Error::new(ErrorKind::InvalidData, error))?;
        Ok(settings)
    }

    pub fn save(&self, settings: &AppSettings) -> io::Result<()> {
        settings
            .validate()
            .map_err(|error| io::Error::new(ErrorKind::InvalidInput, error))?;
        let content = toml::to_string_pretty(settings)
            .map_err(|error| io::Error::new(ErrorKind::InvalidData, error))?;
        let parent = self
            .path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent)?;

        let mut temporary_file = NamedTempFile::new_in(parent)?;
        temporary_file.write_all(content.as_bytes())?;
        temporary_file.as_file().sync_all()?;
        temporary_file
            .persist(&self.path)
            .map_err(|error| error.error)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_settings_path() -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after the Unix epoch")
            .as_nanos();
        std::env::temp_dir()
            .join(format!("cforge-settings-{}-{nonce}", std::process::id()))
            .join("settings.toml")
    }

    #[test]
    fn missing_settings_default_and_saved_settings_round_trip() {
        let path = temporary_settings_path();
        let store = SettingsStore::new(&path);
        assert_eq!(store.load().unwrap(), AppSettings::default());

        let mut settings = AppSettings::default();
        settings.remember_project("/workspace/one", 3);
        settings.remember_project("/workspace/two", 3);
        settings.remember_project("/workspace/one", 2);
        assert_eq!(
            settings.recent_projects,
            vec![
                PathBuf::from("/workspace/one"),
                PathBuf::from("/workspace/two")
            ]
        );
        store.save(&settings).unwrap();
        settings.editor.font_size = 16;
        store.save(&settings).unwrap();
        assert_eq!(store.load().unwrap(), settings);

        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn rejects_invalid_settings() {
        let mut settings = AppSettings::default();
        settings.editor.tab_width = 0;
        assert!(settings.validate().is_err());
    }
}
