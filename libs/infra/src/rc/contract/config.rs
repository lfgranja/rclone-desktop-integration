//! External selection of the per-file status contract.
//!
//! The choice lives outside the presentation layer: callers read it from the
//! environment once and pass the resulting value to
//! [`super::parse_contract`]. No UI component ever inspects a raw RC payload.

use std::fmt;
use std::str::FromStr;

use rclone_domain::StatusError;

/// Environment variable read by [`RcContractConfig::from_env`].
pub const RCLONE_RC_CONTRACT_ENV: &str = "RCLONE_RC_CONTRACT";

/// The RC payload shape a status adapter decodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RcContractConfig {
    /// rclone fork shape: `paths` entries carrying a `statuses` object.
    #[default]
    Fork,
    /// Upstream proposal shape: `cases` entries carrying a `status` string.
    Upstream,
}

impl RcContractConfig {
    /// Stable external name used by `RCLONE_RC_CONTRACT`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Fork => "fork",
            Self::Upstream => "upstream",
        }
    }

    /// Reads the contract selection from [`RCLONE_RC_CONTRACT_ENV`].
    ///
    /// An unset, empty or unrecognized value selects [`Self::Fork`], so a
    /// partially configured environment can never break status decoding.
    /// Use [`Self::try_from_env`] when an invalid value must be reported.
    #[must_use]
    pub fn from_env() -> Self {
        Self::try_from_env().unwrap_or(Self::Fork)
    }

    /// Reads [`RCLONE_RC_CONTRACT_ENV`], rejecting an invalid value.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::InvalidConfig`] for a non-UTF-8 or unknown value.
    pub fn try_from_env() -> Result<Self, StatusError> {
        match std::env::var(RCLONE_RC_CONTRACT_ENV) {
            Ok(raw) if raw.trim().is_empty() => Ok(Self::Fork),
            Ok(raw) => Self::from_str(&raw),
            Err(std::env::VarError::NotPresent) => Ok(Self::Fork),
            Err(std::env::VarError::NotUnicode(_)) => Err(StatusError::InvalidConfig {
                detail: format!("{RCLONE_RC_CONTRACT_ENV} must be valid UTF-8"),
            }),
        }
    }
}

impl FromStr for RcContractConfig {
    type Err = StatusError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "fork" | "" => Ok(Self::Fork),
            "upstream" => Ok(Self::Upstream),
            _ => Err(StatusError::InvalidConfig {
                detail: format!("unknown RC contract '{raw}'"),
            }),
        }
    }
}

impl fmt::Display for RcContractConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::RcContractConfig;

    #[test]
    fn parses_both_names_case_insensitively() {
        assert_eq!(
            "fork".parse::<RcContractConfig>(),
            Ok(RcContractConfig::Fork)
        );
        assert_eq!(
            " UPSTREAM ".parse::<RcContractConfig>(),
            Ok(RcContractConfig::Upstream)
        );
        assert!("sideways".parse::<RcContractConfig>().is_err());
    }
}
