//! App-local mount intent profile store (spec 017).
//!
//! The file holds the app's intent, never the operational truth: rclone stays
//! authoritative for what is mounted (constitution VII). Writes are atomic and
//! `0600` on Unix (elsewhere the user profile ACL applies); unknown keys reject
//! the whole document instead of a partial read.

use std::fs;
use std::io::Write;
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use rclone_domain::{MountIntent, MountProfile, StoreError};
use serde_json::{Map, Value};

/// Version of the on-disk document.
const PROFILE_VERSION: u64 = 1;

fn invalid(detail: &str) -> StoreError {
    StoreError::Serialization(detail.to_owned())
}

fn exact_keys(object: &Map<String, Value>, expected: &[&str]) -> bool {
    object.len() == expected.len() && expected.iter().all(|key| object.contains_key(*key))
}

fn parse(text: &str) -> Result<MountProfile, StoreError> {
    let value: Value = serde_json::from_str(text).map_err(|error| invalid(&error.to_string()))?;
    let object = value
        .as_object()
        .ok_or_else(|| invalid("profile must be an object"))?;
    if !exact_keys(object, &["version", "mounts"]) {
        return Err(invalid("unexpected profile keys"));
    }
    if object.get("version").and_then(Value::as_u64) != Some(PROFILE_VERSION) {
        return Err(invalid("unsupported profile version"));
    }
    let mounts = object
        .get("mounts")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid("mounts must be an array"))?;
    let mut intents = Vec::new();
    for entry in mounts {
        let entry = entry
            .as_object()
            .ok_or_else(|| invalid("mount entry must be an object"))?;
        if !exact_keys(entry, &["remote", "desired", "updatedAt"]) {
            return Err(invalid("unexpected mount entry keys"));
        }
        let remote = entry
            .get("remote")
            .and_then(Value::as_str)
            .filter(|remote| !remote.is_empty())
            .ok_or_else(|| invalid("remote must be a non-empty string"))?;
        let desired = entry
            .get("desired")
            .and_then(Value::as_bool)
            .ok_or_else(|| invalid("desired must be a boolean"))?;
        let updated_at = entry
            .get("updatedAt")
            .and_then(Value::as_u64)
            .ok_or_else(|| invalid("updatedAt must be an integer"))?;
        intents.push(MountIntent::new(remote, desired, updated_at));
    }
    Ok(MountProfile::new(intents))
}

fn render(profile: &MountProfile) -> Result<Vec<u8>, StoreError> {
    let mounts: Vec<Value> = profile
        .entries()
        .iter()
        .filter(|entry| !entry.remote().is_empty())
        .map(|entry| {
            serde_json::json!({
                "remote": entry.remote(),
                "desired": entry.desired(),
                "updatedAt": entry.updated_at(),
            })
        })
        .collect();
    let mut document = Map::new();
    document.insert("version".to_owned(), Value::from(PROFILE_VERSION));
    document.insert("mounts".to_owned(), Value::Array(mounts));
    serde_json::to_vec_pretty(&Value::Object(document)).map_err(|error| invalid(&error.to_string()))
}

/// File-backed store of the mount intent profile.
#[derive(Debug, Clone)]
pub struct MountProfileStore {
    path: PathBuf,
}

impl MountProfileStore {
    /// Builds a store for one profile file.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// The profile file path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Reads the profile; a missing file is an empty profile.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Io`] when the file cannot be read and
    /// [`StoreError::Serialization`] when it is not a valid profile document
    /// (unknown keys reject the whole file).
    pub fn load(&self) -> Result<MountProfile, StoreError> {
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(MountProfile::default());
            }
            Err(error) => return Err(StoreError::Io(error.to_string())),
        };
        parse(&text)
    }

    /// Writes the profile atomically with `0600` permissions on Unix
    /// (default user-profile ACLs elsewhere).
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::InvalidPath`] without a parent directory,
    /// [`StoreError::Io`] when the directory or file cannot be written and
    /// [`StoreError::Serialization`] when the profile cannot be encoded.
    pub fn save(&self, profile: &MountProfile) -> Result<(), StoreError> {
        let Some(parent) = self.path.parent() else {
            return Err(StoreError::InvalidPath(self.path.display().to_string()));
        };
        #[cfg(unix)]
        {
            fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(parent)
                .map_err(|error| StoreError::Io(error.to_string()))?;
        }
        #[cfg(not(unix))]
        {
            // Windows has no Unix mode bits; the user profile directory is
            // already owner-scoped by its ACLs.
            fs::create_dir_all(parent).map_err(|error| StoreError::Io(error.to_string()))?;
        }
        let payload = render(profile)?;
        let temporary = self.path.with_extension("json.tmp");
        {
            let mut options = fs::OpenOptions::new();
            options.write(true).create(true).truncate(true);
            #[cfg(unix)]
            {
                options.mode(0o600);
            }
            let mut handle = options
                .open(&temporary)
                .map_err(|error| StoreError::Io(error.to_string()))?;
            handle
                .write_all(&payload)
                .map_err(|error| StoreError::Io(error.to_string()))?;
            handle
                .sync_all()
                .map_err(|error| StoreError::Io(error.to_string()))?;
        }
        fs::rename(&temporary, &self.path).map_err(|error| StoreError::Io(error.to_string()))
    }
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;

    use rclone_domain::MountIntent;

    use super::*;

    fn temp_path() -> PathBuf {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        std::env::temp_dir().join(format!(
            "rclone-profile-{}-{unique}/mounts.json",
            std::process::id()
        ))
    }

    #[test]
    fn missing_file_is_an_empty_profile() {
        let store = MountProfileStore::new(temp_path());
        assert_eq!(
            store.load().expect("missing file loads"),
            MountProfile::default()
        );
    }

    #[test]
    fn round_trip_preserves_the_newest_intent_and_mode() {
        let path = temp_path();
        let store = MountProfileStore::new(&path);
        let mut profile = MountProfile::default();
        profile.set("demo", true, 10);
        profile.set("demo", false, 20);
        store.save(&profile).expect("profile saves");
        let loaded = store.load().expect("profile loads");
        assert_eq!(loaded.get("demo").map(MountIntent::desired), Some(false));
        #[cfg(unix)]
        {
            let mode = fs::metadata(&path)
                .expect("file exists")
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o600);
        }
        if let Some(parent) = path.parent() {
            let _ = fs::remove_dir_all(parent);
        }
    }

    #[test]
    fn unknown_or_invalid_documents_are_rejected_whole() {
        let path = temp_path();
        let store = MountProfileStore::new(&path);
        if let Some(parent) = path.parent() {
            fs::DirBuilder::new()
                .recursive(true)
                .create(parent)
                .expect("dir");
        }
        for payload in [
            r#"{"version":1,"mounts":[],"extra":true}"#,
            r#"{"version":1,"mounts":[{"remote":"a","desired":true,"updatedAt":1,"x":2}]}"#,
            r#"{"version":99,"mounts":[]}"#,
            "not json",
        ] {
            fs::write(&path, payload).expect("fixture writes");
            assert!(store.load().is_err(), "must reject: {payload}");
        }
        if let Some(parent) = path.parent() {
            let _ = fs::remove_dir_all(parent);
        }
    }
}
