#![allow(clippy::module_name_repetitions)]
//! Pure validation of mount options (spec 014).
//!
//! The service never performs IO: guards (fuse.conf) arrive as data, and the
//! draft only stores values that passed the type and allowlist checks, keyed
//! by the Go field name the nested `vfsOpt`/`mountOpt` blocks require.

use crate::error::MountOptionError;
use crate::model::{MountBlock, MountGuards, MountOption, MountOptionType, MountOptionsDraft};

/// Validates one chosen value and records it in the draft.
///
/// An empty value clears the option back to the daemon default. Errors are
/// typed and carry no value or option text.
///
/// # Errors
///
/// Returns [`MountOptionError`] when the option is not exposable, its type is
/// unsupported or the value does not parse, or `allow-other` is requested
/// while the system does not permit it.
pub fn set_option(
    draft: &mut MountOptionsDraft,
    block: MountBlock,
    option: &MountOption,
    raw: &str,
    guards: MountGuards,
) -> Result<(), MountOptionError> {
    if !option.is_exposable() {
        return Err(if option.sensitive() {
            MountOptionError::Sensitive
        } else {
            MountOptionError::NotAllowed
        });
    }
    let raw = raw.trim();
    if raw.is_empty() {
        draft.values_mut(block).remove(option.field_name());
        return Ok(());
    }
    if option.kind() == MountOptionType::Unknown {
        return Err(MountOptionError::UnsupportedType);
    }
    if !valid_value(option, raw) {
        return Err(MountOptionError::InvalidValue);
    }
    if matches!(option.field_name(), "AllowOther" | "AllowRoot")
        && truthy(raw)
        && !guards.user_allow_other()
    {
        return Err(MountOptionError::AllowOtherNotPermitted);
    }
    draft
        .values_mut(block)
        .insert(option.field_name().to_owned(), raw.to_owned());
    Ok(())
}

/// Whether `raw` parses as the option's announced type.
fn valid_value(option: &MountOption, raw: &str) -> bool {
    match option.kind() {
        MountOptionType::Bool => matches!(raw, "true" | "false"),
        MountOptionType::Int => raw.parse::<i64>().is_ok(),
        MountOptionType::String => true,
        MountOptionType::Duration => is_duration(raw),
        MountOptionType::Size => is_size(raw),
        MountOptionType::Enum => option.examples().iter().any(|example| example == raw),
        MountOptionType::Unknown => false,
    }
}

/// Whether `raw` is a value Go would parse as true (`true`, `1`, `t`).
fn truthy(raw: &str) -> bool {
    matches!(raw.to_ascii_lowercase().as_str(), "true" | "1" | "t")
}

/// Go-style duration with rclone's day/week/year units (`1h30m`, `500ms`, `2d`).
fn is_duration(raw: &str) -> bool {
    if raw == "0" || raw.eq_ignore_ascii_case("off") {
        return true;
    }
    let bytes = raw.as_bytes();
    let mut index = 0;
    let units = ["ns", "µs", "us", "ms", "s", "m", "h", "d", "w", "y"];
    while index < bytes.len() {
        let start = index;
        while index < bytes.len() && (bytes[index].is_ascii_digit() || bytes[index] == b'.') {
            index += 1;
        }
        if index == start || raw[start..index].parse::<f64>().is_err() {
            return false;
        }
        let rest = &raw[index..];
        let matched = units.iter().find(|unit| rest.starts_with(**unit));
        match matched {
            Some(unit) => index += unit.len(),
            None => return false,
        }
    }
    true
}

/// rclone size suffix (`10M`, `512k`, `1G`, `2Gi`; `off` means unlimited).
fn is_size(raw: &str) -> bool {
    if raw.eq_ignore_ascii_case("off") {
        return true;
    }
    let bytes = raw.as_bytes();
    let mut index = 0;
    while index < bytes.len() && (bytes[index].is_ascii_digit() || bytes[index] == b'.') {
        index += 1;
    }
    if index == 0 || raw[..index].parse::<f64>().is_err() {
        return false;
    }
    let mut chars = raw[index..].chars();
    match chars.next() {
        None => true,
        Some(first) if "bBkKmMgGtTpPeE".contains(first) => {
            let rest: String = chars.collect();
            rest.is_empty() || rest == "i" || rest == "iB" || rest == "B"
        }
        Some(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::MountOption;

    fn option(name: &str, field: &str, kind: MountOptionType) -> MountOption {
        MountOption::new(name, field, kind, "", "", false, false)
    }

    #[test]
    fn stores_only_the_field_name() {
        let mut draft = MountOptionsDraft::new();
        let cache = option("vfs-cache-mode", "CacheMode", MountOptionType::Int);
        set_option(
            &mut draft,
            MountBlock::Vfs,
            &cache,
            "2",
            MountGuards::default(),
        )
        .expect("valid int");
        assert_eq!(draft.vfs().get("CacheMode"), Some(&"2".to_owned()));
        assert!(!draft.vfs().contains_key("vfs-cache-mode"));
    }

    #[test]
    fn empty_value_clears_back_to_default() {
        let mut draft = MountOptionsDraft::new();
        let cache = option("vfs-cache-mode", "CacheMode", MountOptionType::Int);
        set_option(
            &mut draft,
            MountBlock::Vfs,
            &cache,
            "2",
            MountGuards::default(),
        )
        .expect("set");
        set_option(
            &mut draft,
            MountBlock::Vfs,
            &cache,
            "  ",
            MountGuards::default(),
        )
        .expect("clear");
        assert!(draft.is_empty());
    }

    #[test]
    fn invalid_values_are_rejected_per_type() {
        let mut draft = MountOptionsDraft::new();
        let bool_opt = option("read-only", "ReadOnly", MountOptionType::Bool);
        assert_eq!(
            set_option(
                &mut draft,
                MountBlock::Mount,
                &bool_opt,
                "yes",
                MountGuards::default()
            ),
            Err(MountOptionError::InvalidValue)
        );
        let duration = option("dir-cache-time", "DirCacheTime", MountOptionType::Duration);
        assert!(set_option(
            &mut draft,
            MountBlock::Vfs,
            &duration,
            "1h30m",
            MountGuards::default()
        )
        .is_ok());
        assert_eq!(
            set_option(
                &mut draft,
                MountBlock::Vfs,
                &duration,
                "soon",
                MountGuards::default()
            ),
            Err(MountOptionError::InvalidValue)
        );
        let size = option("vfs-cache-max-size", "CacheMaxSize", MountOptionType::Size);
        assert!(set_option(
            &mut draft,
            MountBlock::Vfs,
            &size,
            "10Gi",
            MountGuards::default()
        )
        .is_ok());
        assert_eq!(
            set_option(
                &mut draft,
                MountBlock::Vfs,
                &size,
                "10 bananas",
                MountGuards::default()
            ),
            Err(MountOptionError::InvalidValue)
        );
        assert!(draft.vfs().contains_key("CacheMaxSize"));
        assert!(draft.vfs().contains_key("DirCacheTime"));
    }

    #[test]
    fn forbidden_and_sensitive_options_never_enter() {
        let mut draft = MountOptionsDraft::new();
        for (name, field) in [
            ("daemon-timeout", "DaemonTimeout"),
            ("debug-fuse", "DebugFUSE"),
            ("option", "Option"),
            ("fuse-flag", "FuseFlag"),
        ] {
            let forbidden = option(name, field, MountOptionType::String);
            assert_eq!(
                set_option(
                    &mut draft,
                    MountBlock::Mount,
                    &forbidden,
                    "x",
                    MountGuards::default()
                ),
                Err(MountOptionError::NotAllowed)
            );
        }
        let sensitive = MountOption::new(
            "password",
            "Password",
            MountOptionType::String,
            "",
            "",
            false,
            true,
        );
        assert_eq!(
            set_option(
                &mut draft,
                MountBlock::Mount,
                &sensitive,
                "x",
                MountGuards::default()
            ),
            Err(MountOptionError::Sensitive)
        );
        assert!(draft.is_empty());
    }

    #[test]
    fn unknown_type_is_omitted_not_freetext() {
        let mut draft = MountOptionsDraft::new();
        let weird = option("some-list", "SomeList", MountOptionType::Unknown);
        assert_eq!(
            set_option(
                &mut draft,
                MountBlock::Mount,
                &weird,
                "a,b",
                MountGuards::default()
            ),
            Err(MountOptionError::UnsupportedType)
        );
        assert!(draft.is_empty());
    }

    #[test]
    fn allow_other_needs_the_system_guard() {
        let mut draft = MountOptionsDraft::new();
        let allow = option("allow-other", "AllowOther", MountOptionType::Bool);
        assert_eq!(
            set_option(
                &mut draft,
                MountBlock::Mount,
                &allow,
                "true",
                MountGuards::default()
            ),
            Err(MountOptionError::AllowOtherNotPermitted)
        );
        assert!(set_option(
            &mut draft,
            MountBlock::Mount,
            &allow,
            "true",
            MountGuards::new(true)
        )
        .is_ok());
        assert_eq!(draft.mount().get("AllowOther"), Some(&"true".to_owned()));
        let allow_root = option("allow-root", "AllowRoot", MountOptionType::Bool);
        assert_eq!(
            set_option(
                &mut draft,
                MountBlock::Mount,
                &allow_root,
                "true",
                MountGuards::default()
            ),
            Err(MountOptionError::AllowOtherNotPermitted)
        );
        assert!(set_option(
            &mut draft,
            MountBlock::Mount,
            &allow_root,
            "true",
            MountGuards::new(true)
        )
        .is_ok());
    }

    #[test]
    fn enum_accepts_only_the_announced_examples() {
        let mut draft = MountOptionsDraft::new();
        let cache_mode = option("vfs-cache-mode", "CacheMode", MountOptionType::Enum)
            .with_examples(vec!["off".to_owned(), "writes".to_owned()]);
        assert!(set_option(
            &mut draft,
            MountBlock::Vfs,
            &cache_mode,
            "writes",
            MountGuards::default()
        )
        .is_ok());
        assert_eq!(
            set_option(
                &mut draft,
                MountBlock::Vfs,
                &cache_mode,
                "2",
                MountGuards::default()
            ),
            Err(MountOptionError::InvalidValue)
        );
        assert_eq!(draft.vfs().get("CacheMode"), Some(&"writes".to_owned()));
    }

    #[test]
    fn off_is_a_valid_duration_and_size() {
        let mut draft = MountOptionsDraft::new();
        let duration = option("dir-cache-time", "DirCacheTime", MountOptionType::Duration);
        assert!(set_option(
            &mut draft,
            MountBlock::Vfs,
            &duration,
            "off",
            MountGuards::default()
        )
        .is_ok());
        let size = option("vfs-cache-max-size", "CacheMaxSize", MountOptionType::Size);
        assert!(set_option(
            &mut draft,
            MountBlock::Vfs,
            &size,
            "off",
            MountGuards::default()
        )
        .is_ok());
    }
}
