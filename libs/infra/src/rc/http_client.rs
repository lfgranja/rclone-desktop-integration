//! HTTP adapter for the rclone remote-control endpoint.
//!
//! The transport uses only `std` and `serde_json`: a loopback `TcpStream`, a
//! Basic-auth header and the externally selected status contract. Credential
//! bytes are encoded for that single header; they never enter an error or
//! [`fmt::Debug`] output.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use rclone_domain::{
    ManagedPath, MountEntry, PathStatus, RcClient, RcConfig, RemoteConfig, StatusError,
    StatusSource,
};
use serde_json::Value;

use super::contract::invalid_config;
use super::{parse_contract, RcContractConfig};

const DEFAULT_PORT: u16 = 5572;
const DEFAULT_PATH: &str = "/vfs/file-status";
const IO_TIMEOUT: Duration = Duration::from_secs(5);
const BASE64_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// HTTP client for the rclone RC endpoint.
///
/// The Basic-auth credential is stored as `username:password` bytes for the
/// eventual request header. It is never written to logs or `Debug` output.
pub struct HttpRcClient {
    config: RcConfig,
    credential: Vec<u8>,
    contract: RcContractConfig,
}

/// A validated, parsed loopback endpoint.
struct Endpoint {
    connect_host: String,
    host_header: String,
    port: u16,
    path: String,
}

impl HttpRcClient {
    /// Creates a client, retaining the Basic-auth credential bytes verbatim.
    #[must_use]
    pub fn new(
        config: RcConfig,
        username: &str,
        password: &str,
        contract: RcContractConfig,
    ) -> Self {
        let mut credential = username.as_bytes().to_vec();
        credential.push(b':');
        credential.extend_from_slice(password.as_bytes());
        Self {
            config,
            credential,
            contract,
        }
    }

    fn exchange(&self, endpoint: &Endpoint, body: &[u8]) -> Result<Vec<u8>, StatusError> {
        let address = (endpoint.connect_host.as_str(), endpoint.port)
            .to_socket_addrs()
            .ok()
            .and_then(|mut addrs| addrs.next())
            .ok_or(StatusError::Unavailable)?;
        let mut stream = TcpStream::connect_timeout(&address, IO_TIMEOUT)
            .map_err(|_| StatusError::Unavailable)?;
        stream
            .set_read_timeout(Some(IO_TIMEOUT))
            .map_err(|_| StatusError::Unavailable)?;
        stream
            .set_write_timeout(Some(IO_TIMEOUT))
            .map_err(|_| StatusError::Unavailable)?;

        let head = format!(
            "POST {path} HTTP/1.1\r\n\
             Host: {host}\r\n\
             Authorization: Basic {authorization}\r\n\
             Content-Type: application/json\r\n\
             Content-Length: {length}\r\n\
             Connection: close\r\n\r\n",
            path = endpoint.path,
            host = endpoint.host_header,
            authorization = base64_encode(&self.credential),
            length = body.len(),
        );
        let mut request = head.into_bytes();
        request.extend_from_slice(body);
        stream
            .write_all(&request)
            .map_err(|_| StatusError::Unavailable)?;
        stream.flush().map_err(|_| StatusError::Unavailable)?;

        let mut response = Vec::new();
        let mut buffer = [0u8; 8192];
        loop {
            let read = stream
                .read(&mut buffer)
                .map_err(|_| StatusError::Unavailable)?;
            if read == 0 {
                return Ok(response);
            }
            response.extend_from_slice(&buffer[..read]);
        }
    }

    /// Posts a JSON body to a `/config/...` endpoint and decodes its answer.
    ///
    /// Exposure policy and loopback are checked before any socket is opened;
    /// the shared `exchange` and `response_body` helpers keep the Basic-auth
    /// header, status mapping and credential redaction unchanged.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::InvalidConfig`] for a rejected endpoint,
    /// [`StatusError::Unauthorized`] for 401/403 and [`StatusError::Unavailable`]
    /// for transport, status or JSON failures. No error detail contains the
    /// endpoint, credential or parameter values.
    fn config_request(&self, path: &str, body: &[u8]) -> Result<Value, StatusError> {
        self.validate()?;
        if !self.config.is_loopback() {
            return Err(invalid_config("RC endpoint must be on loopback"));
        }
        let mut endpoint = parse_endpoint(self.config.endpoint())?;
        path.clone_into(&mut endpoint.path);
        let response = self.exchange(&endpoint, body)?;
        let body = response_body(&response)?;
        serde_json::from_slice::<Value>(&body).map_err(|_| StatusError::Unavailable)
    }

    /// Refreshes the VFS directory listing for `dir` on `fs` via
    /// `/vfs/refresh` (spec 005). Synchronous transport, like every method
    /// here: the blocking exchange happens on the caller's thread.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint rejects the request or its
    /// response is not valid JSON. No detail carries fs/remote values.
    pub fn vfs_refresh(&self, fs: &str, dir: &str) -> Result<(), StatusError> {
        let body = serde_json::to_vec(&serde_json::json!({ "fs": fs, "dir": dir }))
            .map_err(|_| StatusError::Unavailable)?;
        self.config_request("/vfs/refresh", &body)?;
        Ok(())
    }

    /// Reports whether `fs` advertises the `PublicLink` feature, via
    /// `/operations/fsinfo`. A missing feature flag reads as unsupported.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint rejects the request or its
    /// response is not valid JSON.
    pub fn operations_fsinfo_public_link(&self, fs: &str) -> Result<bool, StatusError> {
        let body = serde_json::to_vec(&serde_json::json!({ "fs": fs }))
            .map_err(|_| StatusError::Unavailable)?;
        let value = self.config_request("/operations/fsinfo", &body)?;
        let flag = value
            .get("features")
            .and_then(|features| features.get("PublicLink"))
            .or_else(|| value.get("PublicLink"))
            .and_then(Value::as_bool)
            .unwrap_or(false);
        Ok(flag)
    }

    /// Obtains a public link for `remote` on `fs` via
    /// `/operations/publiclink`. The returned URL is public by design; no
    /// expiry is requested or promised (spec 005, FR-006).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint rejects the request, the
    /// response lacks a `url` string, or the JSON is invalid.
    pub fn operations_public_link(&self, fs: &str, remote: &str) -> Result<String, StatusError> {
        let body = serde_json::to_vec(&serde_json::json!({ "fs": fs, "remote": remote }))
            .map_err(|_| StatusError::Unavailable)?;
        let value = self.config_request("/operations/publiclink", &body)?;
        let url = value
            .get("url")
            .and_then(Value::as_str)
            .ok_or(StatusError::Unavailable)?;
        // The URL crosses a line protocol to the shell plugin: empty or
        // whitespace/control-bearing values would forge extra protocol
        // lines, so they fail closed as Unavailable.
        if url.is_empty() || url.chars().any(|c| c.is_control() || c == ' ' || c == '\t') {
            return Err(StatusError::Unavailable);
        }
        Ok(url.to_owned())
    }
}

impl fmt::Debug for HttpRcClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("HttpRcClient")
            .field("config", &self.config)
            .field("contract", &self.contract)
            .field("credential", &"<redacted>")
            .finish()
    }
}

impl RcClient for HttpRcClient {
    fn config(&self) -> &RcConfig {
        &self.config
    }

    async fn query_status(&self, paths: &[ManagedPath]) -> Result<Vec<PathStatus>, StatusError> {
        std::future::ready(()).await;
        self.validate()?;
        if !self.config.is_loopback() {
            return Err(invalid_config("RC endpoint must be on loopback"));
        }

        let endpoint = parse_endpoint(self.config.endpoint())?;
        let body = request_body(paths)?;
        let response = self.exchange(&endpoint, &body)?;
        let body = response_body(&response)?;
        let value = serde_json::from_slice::<Value>(&body).map_err(|_| StatusError::Unavailable)?;
        parse_contract(&self.contract, &value).map_err(|_| StatusError::Unavailable)
    }

    /// Lists configured remote names from `/config/listremotes`.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint rejects the request or the
    /// `{"remotes": [...]}` answer cannot be decoded.
    async fn list_remotes(&self) -> Result<Vec<String>, StatusError> {
        std::future::ready(()).await;
        let value = self.config_request("/config/listremotes", b"{}")?;
        value
            .get("remotes")
            .and_then(Value::as_array)
            .ok_or(StatusError::Unavailable)?
            .iter()
            .map(|name| {
                name.as_str()
                    .map(str::to_owned)
                    .ok_or(StatusError::Unavailable)
            })
            .collect::<Result<Vec<String>, StatusError>>()
    }

    /// Lists the mounted filesystems from `/mount/listmounts`.
    ///
    /// Each `mountPoints` item needs an `Fs` (or `fs`) string; the
    /// `MountPoint` (or `mountPoint`) string defaults to empty when absent.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when the response lacks a
    /// `mountPoints` array, an item has no `Fs` string, or the endpoint
    /// rejects the request.
    async fn list_mounts(&self) -> Result<Vec<MountEntry>, StatusError> {
        std::future::ready(()).await;
        let value = self.config_request("/mount/listmounts", b"{}")?;
        value
            .get("mountPoints")
            .and_then(Value::as_array)
            .ok_or(StatusError::Unavailable)?
            .iter()
            .map(|mount| {
                let fs = mount
                    .get("Fs")
                    .or_else(|| mount.get("fs"))
                    .and_then(Value::as_str)
                    .ok_or(StatusError::Unavailable)?;
                let mount_point = mount
                    .get("MountPoint")
                    .or_else(|| mount.get("mountPoint"))
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                Ok(MountEntry::new(fs, mount_point))
            })
            .collect()
    }

    /// Creates a remote via `/config/create`.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint rejects the request or its
    /// response is not valid JSON.
    async fn add_remote(&self, remote: &RemoteConfig) -> Result<(), StatusError> {
        std::future::ready(()).await;
        let body = serde_json::to_vec(&serde_json::json!({
            "name": remote.name(),
            "type": remote.provider(),
            "parameters": remote.parameters(),
        }))
        .map_err(|_| StatusError::Unavailable)?;
        self.config_request("/config/create", &body)?;
        Ok(())
    }

    /// Updates a remote via `/config/update`.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint rejects the request or its
    /// response is not valid JSON.
    async fn update_remote(&self, remote: &RemoteConfig) -> Result<(), StatusError> {
        std::future::ready(()).await;
        let body = serde_json::to_vec(&serde_json::json!({
            "name": remote.name(),
            "parameters": remote.parameters(),
        }))
        .map_err(|_| StatusError::Unavailable)?;
        self.config_request("/config/update", &body)?;
        Ok(())
    }

    /// Updates the parameters of the named remote via `/config/update`.
    ///
    /// The body carries only the name and the supplied parameters.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint rejects the request or its
    /// response is not valid JSON.
    async fn update_remote_parameters(
        &self,
        name: &str,
        parameters: &BTreeMap<String, String>,
    ) -> Result<(), StatusError> {
        std::future::ready(()).await;
        let body = serde_json::to_vec(&serde_json::json!({
            "name": name,
            "parameters": parameters,
        }))
        .map_err(|_| StatusError::Unavailable)?;
        self.config_request("/config/update", &body)?;
        Ok(())
    }

    /// Deletes a remote via `/config/delete`.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint rejects the request or its
    /// response is not valid JSON.
    async fn remove_remote(&self, name: &str) -> Result<(), StatusError> {
        std::future::ready(()).await;
        let body = serde_json::to_vec(&serde_json::json!({ "name": name }))
            .map_err(|_| StatusError::Unavailable)?;
        self.config_request("/config/delete", &body)?;
        Ok(())
    }

    /// Mounts a remote via `/mount/mount`.
    ///
    /// The body carries the remote as `name:` and the absolute mount point;
    /// mount options are left at rclone's defaults.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint rejects the request or its
    /// response is not valid JSON.
    async fn mount_remote(&self, name: &str, mount_point: &str) -> Result<(), StatusError> {
        std::future::ready(()).await;
        let fs = format!("{name}:");
        let body = serde_json::to_vec(&serde_json::json!({
            "fs": fs,
            "mountPoint": mount_point,
        }))
        .map_err(|_| StatusError::Unavailable)?;
        self.config_request("/mount/mount", &body)?;
        Ok(())
    }

    /// Unmounts a mount point via `/mount/unmount`.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint rejects the request or its
    /// response is not valid JSON.
    async fn unmount_remote(&self, mount_point: &str) -> Result<(), StatusError> {
        std::future::ready(()).await;
        let body = serde_json::to_vec(&serde_json::json!({ "mountPoint": mount_point }))
            .map_err(|_| StatusError::Unavailable)?;
        self.config_request("/mount/unmount", &body)?;
        Ok(())
    }
}

impl StatusSource for HttpRcClient {
    async fn query(&self, paths: &[ManagedPath]) -> Result<Vec<PathStatus>, StatusError> {
        self.query_status(paths).await
    }
}

/// Parses a loopback `http://` endpoint into connection details.
///
/// # Errors
///
/// Returns [`StatusError::InvalidConfig`] for a missing scheme, an invalid
/// authority, port or userinfo. No detail contains an endpoint or credential.
fn parse_endpoint(endpoint: &str) -> Result<Endpoint, StatusError> {
    let rest = endpoint
        .strip_prefix("http://")
        .ok_or_else(|| invalid_config("RC endpoint must use http:// on loopback"))?;
    let (authority, path) = match rest.find('/') {
        Some(index) => (&rest[..index], &rest[index..]),
        None => (rest, DEFAULT_PATH),
    };
    if authority.is_empty() || authority.contains('@') {
        return Err(invalid_config("RC endpoint authority is invalid"));
    }

    let (raw_host, raw_port) = split_authority(authority)?;
    let host = match raw_host {
        "localhost" => "127.0.0.1",
        other => other,
    };
    let port = match raw_port {
        Some("") => return Err(invalid_config("RC endpoint port is empty")),
        Some(raw) => raw
            .parse::<u16>()
            .map_err(|_| invalid_config("RC endpoint port is invalid"))?,
        None => DEFAULT_PORT,
    };
    if port == 0 {
        return Err(invalid_config("RC endpoint port is invalid"));
    }

    Ok(Endpoint {
        connect_host: host.to_owned(),
        host_header: format!("{host}:{port}"),
        port,
        path: path.to_owned(),
    })
}

/// Splits an endpoint authority into host and optional port.
///
/// # Errors
///
/// Returns [`StatusError::InvalidConfig`] when a bracketed IPv6 host is malformed.
fn split_authority(authority: &str) -> Result<(&str, Option<&str>), StatusError> {
    if let Some(inner) = authority.strip_prefix('[') {
        let close = inner
            .find(']')
            .ok_or_else(|| invalid_config("RC endpoint IPv6 host is not closed"))?;
        let host = &inner[..close];
        if host.is_empty() {
            return Err(invalid_config("RC endpoint host is empty"));
        }
        let rest = &inner[close + 1..];
        if rest.is_empty() {
            return Ok((host, None));
        }
        let port = rest
            .strip_prefix(':')
            .ok_or_else(|| invalid_config("RC endpoint authority is invalid"))?;
        return Ok((host, Some(port)));
    }
    if authority.starts_with("::") {
        return Ok((authority, None));
    }
    Ok(match authority.rsplit_once(':') {
        Some((host, port)) => (host, Some(port)),
        None => (authority, None),
    })
}

/// Builds the compact JSON request body for the selected paths.
///
/// # Errors
///
/// Returns [`StatusError::Unavailable`] for non-UTF-8 paths or serialization failures.
fn request_body(paths: &[ManagedPath]) -> Result<Vec<u8>, StatusError> {
    let rendered = paths
        .iter()
        .map(|path| path.as_path().to_str().ok_or(StatusError::Unavailable))
        .collect::<Result<Vec<_>, _>>()?;
    serde_json::to_vec(&serde_json::json!({ "paths": rendered }))
        .map_err(|_| StatusError::Unavailable)
}

/// Checks the HTTP status and returns the response body.
///
/// The real rclone daemon switches to `Transfer-Encoding: chunked` once a JSON
/// answer grows past Go's buffering threshold, so the chunk framing is removed
/// here before the caller decodes the payload. The common non-chunked case
/// borrows the input and allocates nothing.
///
/// # Errors
///
/// Returns [`StatusError::Unauthorized`] for 401/403 and
/// [`StatusError::Unavailable`] for malformed or unsuccessful responses,
/// including a malformed chunk framing.
fn response_body(response: &[u8]) -> Result<Cow<'_, [u8]>, StatusError> {
    let separator = response
        .windows(4)
        .position(|window| window == &b"\r\n\r\n"[..])
        .ok_or(StatusError::Unavailable)?;
    let headers = &response[..separator];
    let status = status_code(headers)?;
    if status == 401 || status == 403 {
        return Err(StatusError::Unauthorized);
    }
    if !(200..300).contains(&status) {
        return Err(StatusError::Unavailable);
    }
    let body = &response[separator + 4..];
    if is_chunked(headers) {
        return decode_chunked(body).map(Cow::Owned);
    }
    Ok(Cow::Borrowed(body))
}

/// Returns true when the header block declares chunked transfer encoding.
fn is_chunked(headers: &[u8]) -> bool {
    headers.split(|byte| *byte == b'\n').any(|line| {
        let line = String::from_utf8_lossy(line);
        match line.split_once(':') {
            Some((name, value)) => {
                name.trim().eq_ignore_ascii_case("transfer-encoding")
                    && value
                        .split(',')
                        .any(|coding| coding.trim().eq_ignore_ascii_case("chunked"))
            }
            None => false,
        }
    })
}

/// Removes HTTP/1.1 chunk framing (`<hex>[;ext]\r\n<data>\r\n...0\r\n\r\n`).
///
/// Chunk extensions are accepted and ignored; a missing or malformed size,
/// data shorter than declared, or a missing CRLF delimiter is rejected so a
/// truncated answer never reaches the JSON decoder as if it were complete.
fn decode_chunked(body: &[u8]) -> Result<Vec<u8>, StatusError> {
    let mut decoded = Vec::with_capacity(body.len());
    let mut offset = 0;
    loop {
        let line_end = body[offset..]
            .windows(2)
            .position(|window| window == &b"\r\n"[..])
            .ok_or(StatusError::Unavailable)?;
        let line = &body[offset..offset + line_end];
        let size_text = line
            .split(|byte| *byte == b';')
            .next()
            .and_then(|size| std::str::from_utf8(size).ok())
            .ok_or(StatusError::Unavailable)?
            .trim();
        let size = usize::from_str_radix(size_text, 16).map_err(|_| StatusError::Unavailable)?;
        offset += line_end + 2;
        if size == 0 {
            return Ok(decoded);
        }
        let end = offset.checked_add(size).ok_or(StatusError::Unavailable)?;
        if end > body.len() || body.get(end..end + 2) != Some(b"\r\n") {
            return Err(StatusError::Unavailable);
        }
        decoded.extend_from_slice(&body[offset..end]);
        offset = end + 2;
    }
}

/// Reads the three-digit code from the first HTTP header line.
///
/// # Errors
///
/// Returns [`StatusError::Unavailable`] when the status line is malformed.
fn status_code(headers: &[u8]) -> Result<u16, StatusError> {
    let end = headers
        .windows(2)
        .position(|window| window == &b"\r\n"[..])
        .unwrap_or(headers.len());
    let line = String::from_utf8_lossy(&headers[..end]);
    let mut parts = line.split_whitespace();
    let _version = parts.next().ok_or(StatusError::Unavailable)?;
    let code = parts.next().ok_or(StatusError::Unavailable)?;
    code.parse::<u16>().map_err(|_| StatusError::Unavailable)
}

/// Encodes bytes with the standard padded Base64 alphabet.
#[must_use]
fn base64_encode(input: &[u8]) -> String {
    let mut encoded = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let first = chunk[0];
        let second = chunk.get(1).copied().unwrap_or(0);
        let third = chunk.get(2).copied().unwrap_or(0);

        encoded.push(char::from(BASE64_ALPHABET[usize::from(first >> 2)]));
        encoded.push(char::from(
            BASE64_ALPHABET[usize::from(((first & 0b11) << 4) | (second >> 4))],
        ));
        if chunk.len() > 1 {
            encoded.push(char::from(
                BASE64_ALPHABET[usize::from(((second & 0x0f) << 2) | (third >> 6))],
            ));
        } else {
            encoded.push('=');
        }
        if chunk.len() > 2 {
            encoded.push(char::from(BASE64_ALPHABET[usize::from(third & 0x3f)]));
        } else {
            encoded.push('=');
        }
    }
    encoded
}

#[cfg(test)]
mod chunked_tests {
    use rclone_domain::StatusError;

    use super::{decode_chunked, is_chunked};

    #[test]
    fn decodes_hex_sizes_and_ignores_extensions() {
        assert_eq!(
            decode_chunked(b"7;ext=1\r\n{\"remot\r\na\r\nes\":[\"a\"]}\r\n0\r\n\r\n"),
            Ok(b"{\"remotes\":[\"a\"]}".to_vec())
        );
    }

    #[test]
    fn rejects_a_declared_size_larger_than_the_remaining_body() {
        assert_eq!(
            decode_chunked(b"5\r\nab\r\n0\r\n\r\n"),
            Err(StatusError::Unavailable)
        );
    }

    #[test]
    fn rejects_a_missing_crlf_after_chunk_data() {
        assert_eq!(
            decode_chunked(b"2\r\n{}xx0\r\n\r\n"),
            Err(StatusError::Unavailable)
        );
    }

    #[test]
    fn rejects_a_truncated_size_line() {
        assert_eq!(decode_chunked(b"a"), Err(StatusError::Unavailable));
    }

    #[test]
    fn detects_chunked_case_insensitively_and_in_a_coding_list() {
        assert!(is_chunked(
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: Chunked\r\n"
        ));
        assert!(is_chunked(
            b"HTTP/1.1 200 OK\r\ntransfer-encoding: gzip, chunked\r\n"
        ));
        assert!(!is_chunked(b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\n"));
    }
}
