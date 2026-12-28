//! Configuration persistence: JSON, written atomically, with one backup generation.

use crate::model::{Config, SCHEMA_VERSION};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("not a valid Jink configuration: {0}")]
    Format(#[from] serde_json::Error),
    #[error("this configuration was written by a newer version of Jink (schema {0})")]
    TooNew(u32),
}

pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    fn file(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }

    /// `Ok(None)` means there is no configuration yet. An unreadable file is
    /// recovered from the backup; if that fails too, the original error is returned.
    pub fn load(&self) -> Result<Option<Config>, StoreError> {
        let backup = self.file("config.json.bak");
        match read(&self.file("config.json")) {
            Ok(config) => Ok(Some(config)),
            Err(StoreError::Io(e)) if e.kind() == io::ErrorKind::NotFound => Ok(read(&backup).ok()),
            Err(e) => read(&backup).map(Some).map_err(|_| e),
        }
    }

    pub fn save(&self, config: &Config) -> Result<(), StoreError> {
        fs::create_dir_all(&self.dir)?;
        let current = self.file("config.json");
        let temp = self.file("config.json.tmp");
        let mut file = File::create(&temp)?;
        file.write_all(&serde_json::to_vec_pretty(config)?)?;
        file.sync_all()?;
        drop(file);
        // Only a readable file may replace the backup.
        if read(&current).is_ok() {
            fs::copy(&current, self.file("config.json.bak"))?;
        }
        fs::rename(&temp, &current)?;
        Ok(())
    }

    /// Moves an unreadable configuration aside instead of overwriting it.
    pub fn quarantine(&self) -> Result<PathBuf, StoreError> {
        let seconds =
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let to = self.file(&format!("config.unreadable-{seconds}.json"));
        fs::rename(self.file("config.json"), &to)?;
        Ok(to)
    }
}

pub fn parse(bytes: &[u8]) -> Result<Config, StoreError> {
    #[derive(serde::Deserialize)]
    struct Header {
        schema_version: u32,
    }
    let header: Header = serde_json::from_slice(bytes)?;
    if header.schema_version > SCHEMA_VERSION {
        return Err(StoreError::TooNew(header.schema_version));
    }
    // Future schema migrations go here, keyed on `header.schema_version`.
    Ok(serde_json::from_slice(bytes)?)
}

pub fn read(path: &Path) -> Result<Config, StoreError> {
    parse(&fs::read(path)?)
}
