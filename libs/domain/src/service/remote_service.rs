//! Validates and delegates remote-management commands to an [`RcClient`].
//!
//! The service owns no connection: it checks the caller-supplied name and
//! provider, then hands each operation to the injected client.

use crate::error::StatusError;
use crate::model::RemoteConfig;
use crate::ports::RcClient;

/// Validates remote commands and delegates them to an injected RC client.
pub struct RemoteService<'a, C: RcClient> {
    client: &'a C,
}

impl<'a, C: RcClient> RemoteService<'a, C> {
    /// Builds a service over an injected RC client.
    #[must_use]
    pub fn new(client: &'a C) -> Self {
        Self { client }
    }

    /// Lists the names of all configured remotes.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the injected client cannot list remotes.
    pub async fn list(&self) -> Result<Vec<String>, StatusError> {
        self.client.list_remotes().await
    }

    /// Adds the remote described by `config` after validating its identity.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::InvalidConfig`] when the name or provider is
    /// empty, and otherwise forwards the client's error.
    pub async fn add(&self, config: &RemoteConfig) -> Result<(), StatusError> {
        validate(config)?;
        self.client.add_remote(config).await
    }

    /// Updates the remote described by `config` after validating its identity.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::InvalidConfig`] when the name or provider is
    /// empty, and otherwise forwards the client's error.
    pub async fn update(&self, config: &RemoteConfig) -> Result<(), StatusError> {
        validate(config)?;
        self.client.update_remote(config).await
    }

    /// Removes the remote named `name` after validating the name.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::InvalidConfig`] when the name is empty, and
    /// otherwise forwards the client's error.
    pub async fn remove(&self, name: &str) -> Result<(), StatusError> {
        if name.is_empty() {
            return Err(StatusError::InvalidConfig {
                detail: "remote name must not be empty".to_owned(),
            });
        }
        self.client.remove_remote(name).await
    }
}

/// Rejects configurations with an empty name or provider.
fn validate(config: &RemoteConfig) -> Result<(), StatusError> {
    if config.name().is_empty() {
        return Err(StatusError::InvalidConfig {
            detail: "remote name must not be empty".to_owned(),
        });
    }
    if config.provider().is_empty() {
        return Err(StatusError::InvalidConfig {
            detail: "remote provider must not be empty".to_owned(),
        });
    }
    Ok(())
}
