//! Preference-only state store backed by one atomic JSON file.
//!
//! No remote, VFS-cache, upload or credential state is duplicated here:
//! rclone remains the single source of truth (ADR 0002). Every filesystem
//! access is preceded by [`PathValidator::validate`] and writes go through
//! [`SecureFileCreator::write_atomic`]; no unbuffered file write is used.

use std::path::PathBuf;

use rclone_domain::{Preference, StateStore};
use serde_json::{json, Map, Value};

use super::{PathValidator, SecureFileCreator, StoreError};

/// The single preferences file inside the store root.
const PREFERENCES_FILE: &str = "preferences.json";

/// Exactly the serializable [`Preference`] fields; nothing else is stored.
const PREFERENCE_KEYS: [&str; 6] = [
    "theme",
    "rclone_config_path",
    "overlay_enabled",
    "last_remote_id",
    "contract",
    "credential_ref",
];

/// Local store for GUI [`Preference`] values only.
///
/// The public surface is deliberately limited to construction, loading and
/// saving preferences. Operational state has no accessor here.
#[derive(Debug, Clone)]
pub struct FileStateStore {
    root: PathBuf,
}

impl FileStateStore {
    /// Builds a store rooted at `root`; the directory is secured on write.
    #[must_use]
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    /// Loads preferences from the validated file, or defaults when absent.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::InvalidPath`] if the resolved file escapes the
    /// root, [`StoreError::Io`] on failed reads and
    /// [`StoreError::Serialization`] for a malformed or foreign payload.
    pub fn load_preferences(&self) -> Result<Preference, StoreError> {
        let path = self.root.join(PREFERENCES_FILE);
        let validated = PathValidator::new(std::slice::from_ref(&self.root)).validate(&path)?;
        let bytes = match std::fs::read(&validated) {
            Ok(bytes) => bytes,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Preference::default());
            }
            Err(err) => return Err(io_error(&err)),
        };
        let value = serde_json::from_slice(&bytes).map_err(|err| serialization_error(&err))?;
        preference_from_value(&value)
    }

    /// Atomically persists only the six preference fields.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::InvalidPath`] if the target escapes the root,
    /// [`StoreError::Permission`] if the directory cannot be secured,
    /// [`StoreError::Io`] on failed writes and
    /// [`StoreError::Serialization`] if encoding fails.
    pub fn save_preferences(&self, preferences: &Preference) -> Result<(), StoreError> {
        SecureFileCreator::ensure_secure_dir(&self.root)?;
        let path = self.root.join(PREFERENCES_FILE);
        let validated = PathValidator::new(std::slice::from_ref(&self.root)).validate(&path)?;
        let bytes = serde_json::to_vec(&preference_value(preferences))
            .map_err(|err| serialization_error(&err))?;
        SecureFileCreator::write_atomic(&validated, &bytes)
    }
}

impl StateStore for FileStateStore {
    fn load_preferences(&self) -> Result<Preference, StoreError> {
        FileStateStore::load_preferences(self)
    }

    fn save_preferences(&self, preferences: &Preference) -> Result<(), StoreError> {
        FileStateStore::save_preferences(self, preferences)
    }
}

#[must_use]
fn preference_value(preferences: &Preference) -> Value {
    json!({
        "theme": preferences.theme.as_str(),
        "rclone_config_path": preferences.rclone_config_path.to_string_lossy(),
        "overlay_enabled": preferences.overlay_enabled,
        "last_remote_id": preferences.last_remote_id.as_deref(),
        "contract": preferences.contract.as_str(),
        "credential_ref": preferences.credential_ref.as_deref(),
    })
}

fn preference_from_value(value: &Value) -> Result<Preference, StoreError> {
    let object = value.as_object().ok_or_else(|| {
        StoreError::Serialization("preferences payload must be a JSON object".to_owned())
    })?;
    ensure_preference_keys(object)?;
    Ok(Preference {
        theme: string_field(object, "theme")?.to_owned(),
        rclone_config_path: PathBuf::from(string_field(object, "rclone_config_path")?),
        overlay_enabled: bool_field(object, "overlay_enabled")?,
        last_remote_id: optional_string(object, "last_remote_id")?.map(str::to_owned),
        contract: string_field(object, "contract")?.to_owned(),
        credential_ref: optional_string(object, "credential_ref")?.map(str::to_owned),
    })
}

/// Rejects foreign fields so no operational state can be smuggled into the file.
fn ensure_preference_keys(object: &Map<String, Value>) -> Result<(), StoreError> {
    for key in object.keys() {
        if !PREFERENCE_KEYS.contains(&key.as_str()) {
            return Err(StoreError::Serialization(format!(
                "unexpected preference field '{key}'"
            )));
        }
    }
    Ok(())
}

fn string_field<'a>(object: &'a Map<String, Value>, key: &str) -> Result<&'a str, StoreError> {
    match object.get(key) {
        Some(Value::String(value)) => Ok(value),
        _ => Err(StoreError::Serialization(format!(
            "preference field '{key}' must be a string"
        ))),
    }
}

fn optional_string<'a>(
    object: &'a Map<String, Value>,
    key: &str,
) -> Result<Option<&'a str>, StoreError> {
    match object.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(value)) => Ok(Some(value)),
        Some(_) => Err(StoreError::Serialization(format!(
            "preference field '{key}' must be a string or null"
        ))),
    }
}

fn bool_field(object: &Map<String, Value>, key: &str) -> Result<bool, StoreError> {
    match object.get(key) {
        Some(Value::Bool(value)) => Ok(*value),
        _ => Err(StoreError::Serialization(format!(
            "preference field '{key}' must be a boolean"
        ))),
    }
}

#[must_use]
fn io_error(err: &std::io::Error) -> StoreError {
    StoreError::Io(err.to_string())
}

#[must_use]
fn serialization_error(err: &serde_json::Error) -> StoreError {
    StoreError::Serialization(err.to_string())
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    use std::error::Error;
    #[cfg(unix)]
    use std::path::{Path, PathBuf};
    #[cfg(unix)]
    use std::time::{SystemTime, UNIX_EPOCH};

    #[cfg(unix)]
    use rclone_domain::Preference;
    #[cfg(unix)]
    use serde_json::Value;

    #[cfg(unix)]
    use super::{FileStateStore, PREFERENCE_KEYS};

    /// Unique temporary directory removed on every exit path.
    #[cfg(unix)]
    struct TestDir {
        path: PathBuf,
    }

    #[cfg(unix)]
    impl TestDir {
        fn new(tag: &str) -> Result<Self, Box<dyn Error>> {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_nanos());
            for attempt in 0..64_u32 {
                let path = std::env::temp_dir().join(format!(
                    "rclone-store-{tag}-{}-{nanos}-{attempt}",
                    std::process::id()
                ));
                match std::fs::create_dir(&path) {
                    Ok(()) => return Ok(Self { path }),
                    Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {}
                    Err(err) => return Err(Box::new(err)),
                }
            }
            Err(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                "no unused temporary directory name available",
            )
            .into())
        }

        fn path(&self) -> &Path {
            &self.path
        }
    }

    #[cfg(unix)]
    impl Drop for TestDir {
        fn drop(&mut self) {
            let _cleanup = std::fs::remove_dir_all(&self.path);
        }
    }

    // The store's secure writes are Unix-only, so its round-trip tests are
    // too; non-Unix callers get StoreError::Permission from the adapter.
    #[cfg(unix)]
    #[test]
    fn round_trip_preference() -> Result<(), Box<dyn Error>> {
        let dir = TestDir::new("round-trip")?;
        let store = FileStateStore::new(dir.path().to_path_buf());
        let expected = Preference {
            theme: "dark".to_owned(),
            rclone_config_path: dir.path().join("rclone.conf"),
            overlay_enabled: true,
            last_remote_id: Some("remote-a".to_owned()),
            contract: "upstream".to_owned(),
            credential_ref: Some(".tokens/rc.ref".to_owned()),
        };

        store.save_preferences(&expected)?;

        assert_eq!(store.load_preferences()?, expected);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn serialized_file_contains_no_operational_state() -> Result<(), Box<dyn Error>> {
        // Same Unix-only secure write path as the round-trip test above.
        let dir = TestDir::new("fields")?;
        let store = FileStateStore::new(dir.path().to_path_buf());
        let preference = Preference {
            theme: "light".to_owned(),
            rclone_config_path: PathBuf::from("/tmp/rclone.conf"),
            overlay_enabled: false,
            last_remote_id: Some("remote-id".to_owned()),
            contract: "fork".to_owned(),
            credential_ref: Some("tokens/rc.ref".to_owned()),
        };

        store.save_preferences(&preference)?;

        let bytes = std::fs::read(dir.path().join("preferences.json"))?;
        let text = String::from_utf8(bytes)?;
        let value: Value = serde_json::from_str(&text)?;
        let object = value.as_object().ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "preferences must be an object",
            )
        })?;
        let mut keys: Vec<&str> = object.keys().map(String::as_str).collect();
        keys.sort_unstable();
        let mut expected = PREFERENCE_KEYS.to_vec();
        expected.sort_unstable();
        assert_eq!(keys, expected);
        for forbidden in [
            "remotes",
            "remote",
            "cache",
            "upload",
            "uploads",
            "credentials",
            "token",
            "password",
            "secret",
        ] {
            assert!(!keys.contains(&forbidden), "forbidden field: {forbidden}");
        }
        assert!(
            !text.contains("hunter2"),
            "credential text leaked into the preferences file"
        );
        Ok(())
    }

    #[test]
    fn public_api_exposes_no_operational_state() {
        let source = include_str!("file_state_store.rs");
        let signatures: Vec<&str> = source
            .lines()
            .filter_map(|line| line.trim_start().strip_prefix("pub fn "))
            .collect();
        let mut names: Vec<&str> = signatures
            .iter()
            .map(|signature| match signature.split_once('(') {
                Some((name, _)) => name,
                None => signature,
            })
            .collect();
        names.sort_unstable();
        assert_eq!(names, ["load_preferences", "new", "save_preferences"]);
        for signature in signatures {
            let lowered = signature.to_ascii_lowercase();
            for forbidden in [
                "remote",
                "cache",
                "upload",
                "credential",
                "token",
                "secret",
                "password",
                "sql",
            ] {
                assert!(
                    !lowered.contains(forbidden),
                    "public API exposes operational state: {signature}"
                );
            }
        }
    }
}
