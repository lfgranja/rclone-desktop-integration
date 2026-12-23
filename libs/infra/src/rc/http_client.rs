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
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

use rclone_domain::{
    BandwidthState, CheckReport, CopyOutcome, DiskUsage, HashLine, ManagedPath, MountEntry,
    MountOption, MountOptionType, MountOptionsDraft, MountOptionsSchema, OAuthError, OAuthWizard,
    PathMeasure, PathStatus, ProviderOption, ProviderOptionKind, ProviderSchema, RcClient,
    RcConfig, RemoteConfig, RemoteEntry, RemoteFeatures, RemoteQuota, StatusError, StatusSource,
    TransferHistory, TransferSnapshot, TransferView, TransferredItem, VfsCacheMode, VfsCacheStats,
    VfsQueueItem, VfsQueueSnapshot, WizardStatus,
};
use serde_json::Value;

/// Parses the four `core/bwlimit` fields; a missing one is a protocol error.
fn parse_bandwidth_state(value: &Value) -> Result<BandwidthState, StatusError> {
    let rate = value
        .get("rate")
        .and_then(Value::as_str)
        .ok_or(StatusError::Unavailable)?;
    let number = |key: &str| {
        value
            .get(key)
            .and_then(Value::as_i64)
            .ok_or(StatusError::Unavailable)
    };
    Ok(BandwidthState::new(
        rate,
        number("bytesPerSecond")?,
        number("bytesPerSecondTx")?,
        number("bytesPerSecondRx")?,
    ))
}

/// Parses one `operations/*` item; a mistyped field omits the entry.
fn parse_entry(item: &Value) -> Option<RemoteEntry> {
    let path = item.get("Path").and_then(Value::as_str)?;
    let name = item.get("Name").and_then(Value::as_str)?;
    let is_dir = match item.get("IsDir") {
        None => Some(false),
        Some(value) => value.as_bool(),
    }?;
    let size = match item.get("Size") {
        None => Some(0),
        // rclone reports -1 for synthetic directories: a directory has no
        // byte size, so it is normalized instead of dropping the entry.
        Some(value) if is_dir && value.as_i64().is_some_and(|size| size < 0) => Some(0),
        Some(value) => json_u64(value),
    }?;
    Some(RemoteEntry::new(path, name, size, is_dir))
}

use super::contract::invalid_config;
use super::{parse_contract, RcContractConfig};

const DEFAULT_PORT: u16 = 5572;
const DEFAULT_PATH: &str = "/vfs/file-status";
/// The RC transport's read timeout, in milliseconds, exposed so callers can
/// classify latency against the same budget.
pub const RC_IO_TIMEOUT_MS: u64 = 5_000;
const IO_TIMEOUT: Duration = Duration::from_millis(RC_IO_TIMEOUT_MS);
/// Read timeout for the wizard's blocking `continue` call (spec 010
/// tranche 2): the daemon holds that request open while the user
/// authorizes in the browser, so it needs minutes, not `IO_TIMEOUT`.
/// Cancellation via `/config/oauthstop` ends it immediately.
const WIZARD_READ_TIMEOUT: Duration = Duration::from_secs(600);
/// Pre-OAuth question steps driven before `*oauth-islocal` is reached.
const WIZARD_MAX_STEPS: usize = 8;
const BASE64_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
/// Bounds for app-side copy tracking (FR-005): oldest entries evict first, so
/// a long-lived client never accumulates unbounded job history.
const MAX_TRACKED_JOBS: usize = 50;
const MAX_FINISHED_JOBS: usize = 50;
const MAX_FAILED_JOBS: usize = 50;
const MAX_STOPPED_JOBS: usize = 50;
/// Per-snapshot cap on `/job/status` probes: serial loopback probes against a
/// hanging daemon must not stall one snapshot; the rest stay tracked and are
/// probed by later snapshots, oldest first.
const MAX_PROBES_PER_SNAPSHOT: usize = 8;

/// HTTP client for the rclone RC endpoint.
///
/// The Basic-auth credential is stored as `username:password` bytes for the
/// eventual request header. It is never written to logs or `Debug` output.
pub struct HttpRcClient {
    config: RcConfig,
    credential: Vec<u8>,
    contract: RcContractConfig,
    about_cache: RwLock<BTreeMap<String, (bool, Instant)>>,
    expire_proofs: RwLock<BTreeMap<String, bool>>,
    /// Canonical ids issued by this client's own copies, awaiting a
    /// completion verdict from `/job/status` (FR-005, app-side tracking).
    tracked_jobs: Mutex<Vec<String>>,
    /// Completions already observed (`finished && success`), retained
    /// locally because the daemon expires finished jobs quickly.
    finished_jobs: Mutex<Vec<String>>,
    /// Failures already observed (`finished && !success` without this
    /// client's stop), retained like completions so a failed copy does not
    /// vanish silently. Daemon error text is never stored here.
    failed_jobs: Mutex<Vec<String>>,
    /// Jobs this client stopped itself; their termination is the user's
    /// gesture, never a failure, so they settle unreported.
    stopped_jobs: Mutex<Vec<String>>,
    /// At most one OAuth wizard flow per client instance (the daemon
    /// keeps a singleton OAuth session); the blocking `continue` call
    /// runs on its own thread because this transport is synchronous.
    oauth_session: Mutex<Option<OAuthSession>>,
}

/// One running wizard flow: the shared outcome slot the background
/// thread writes exactly once. The thread is detached (its handle is
/// dropped at spawn), so cancellation never waits on a stuck daemon.
struct OAuthSession {
    result: Arc<Mutex<Option<Result<(), OAuthError>>>>,
    /// Remote name this flow is creating (cleanup target).
    name: String,
    /// Whether the flow's first `config/create` already succeeded:
    /// only then may cleanup delete the section (it was created here).
    /// Shared with the driving flow so marking survives a concurrent
    /// cancel that already took the session slot.
    created: Arc<std::sync::atomic::AtomicBool>,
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
            about_cache: RwLock::new(BTreeMap::new()),
            expire_proofs: RwLock::new(BTreeMap::new()),
            tracked_jobs: Mutex::new(Vec::new()),
            finished_jobs: Mutex::new(Vec::new()),
            failed_jobs: Mutex::new(Vec::new()),
            stopped_jobs: Mutex::new(Vec::new()),
            oauth_session: Mutex::new(None),
        }
    }

    /// A fresh client sharing only endpoint, credential and contract,
    /// for the wizard's background thread (caches stay per-instance).
    fn detached_clone(&self) -> Self {
        Self {
            config: self.config.clone(),
            credential: self.credential.clone(),
            contract: self.contract,
            about_cache: RwLock::new(BTreeMap::new()),
            expire_proofs: RwLock::new(BTreeMap::new()),
            tracked_jobs: Mutex::new(Vec::new()),
            finished_jobs: Mutex::new(Vec::new()),
            failed_jobs: Mutex::new(Vec::new()),
            stopped_jobs: Mutex::new(Vec::new()),
            oauth_session: Mutex::new(None),
        }
    }

    fn exchange(&self, endpoint: &Endpoint, body: &[u8]) -> Result<Vec<u8>, StatusError> {
        self.exchange_with_timeouts(endpoint, body, IO_TIMEOUT)
    }

    fn exchange_with_timeouts(
        &self,
        endpoint: &Endpoint,
        body: &[u8],
        read_timeout: Duration,
    ) -> Result<Vec<u8>, StatusError> {
        let address = (endpoint.connect_host.as_str(), endpoint.port)
            .to_socket_addrs()
            .ok()
            .and_then(|mut addrs| addrs.next())
            .ok_or(StatusError::Unavailable)?;
        let mut stream = TcpStream::connect_timeout(&address, IO_TIMEOUT)
            .map_err(|_| StatusError::Unavailable)?;
        stream
            .set_read_timeout(Some(read_timeout))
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
        let response = self.config_exchange(path, body)?;
        let body = response_body(&response)?;
        serde_json::from_slice::<Value>(&body).map_err(|_| StatusError::Unavailable)
    }

    /// Posts a JSON body like [`Self::config_request`] but returns the raw
    /// status code and body, letting completion probes tell a daemon
    /// "job not found" apart from a transient failure. Transport and framing
    /// failures still surface as [`StatusError`]; body bytes stay local.
    fn config_request_parts(&self, path: &str, body: &[u8]) -> Result<(u16, Vec<u8>), StatusError> {
        let response = self.config_exchange(path, body)?;
        let (status, body) = response_parts(&response)?;
        Ok((status, body.into_owned()))
    }

    /// Shared preamble of `config_request*`: endpoint validation before any
    /// socket, then the raw HTTP exchange.
    fn config_exchange(&self, path: &str, body: &[u8]) -> Result<Vec<u8>, StatusError> {
        self.config_exchange_timed(path, body, IO_TIMEOUT)
    }

    fn config_exchange_timed(
        &self,
        path: &str,
        body: &[u8],
        read_timeout: Duration,
    ) -> Result<Vec<u8>, StatusError> {
        self.validate()?;
        if !self.config.is_loopback() {
            return Err(invalid_config("RC endpoint must be on loopback"));
        }
        let mut endpoint = parse_endpoint(self.config.endpoint())?;
        path.clone_into(&mut endpoint.path);
        self.exchange_with_timeouts(&endpoint, body, read_timeout)
    }

    /// Like [`Self::config_request`] with an explicit read timeout, for
    /// the wizard's blocking `continue` call.
    fn config_request_timed(
        &self,
        path: &str,
        body: &[u8],
        read_timeout: Duration,
    ) -> Result<Value, StatusError> {
        let response = self.config_exchange_timed(path, body, read_timeout)?;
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
        self.operations_fsinfo_feature(fs, "PublicLink")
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

    /// Records, app-side, whether backend `fs` has recorded proof of
    /// honouring link expiry (spec 006, FR-009). Proof is registered by the
    /// caller that ran the lab; this client never invents it.
    pub fn record_expire_proof(&self, fs: &str, proven: bool) {
        match self.expire_proofs.write() {
            Ok(mut proofs) => {
                proofs.insert(fs.to_owned(), proven);
            }
            Err(poisoned) => {
                poisoned.into_inner().insert(fs.to_owned(), proven);
            }
        }
    }

    /// Reports whether expiry proof is recorded for `fs`.
    #[must_use]
    pub fn expire_proven(&self, fs: &str) -> bool {
        match self.expire_proofs.read() {
            Ok(proofs) => proofs.get(fs).copied().unwrap_or(false),
            Err(poisoned) => poisoned.into_inner().get(fs).copied().unwrap_or(false),
        }
    }

    /// Obtains a public link requesting `expire` via `/operations/publiclink`
    /// (spec 006, FR-009). Refused with `Unavailable` — before any RPC —
    /// unless proof for `fs` was recorded via
    /// [`Self::record_expire_proof`]. The shipped broker path never calls
    /// this. When a proven backend still ignores `expire`, the returned
    /// link simply does not expire.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint rejects the request, the
    /// response lacks a `url` string, or the JSON is invalid.
    pub fn operations_public_link_with_expire(
        &self,
        fs: &str,
        remote: &str,
        expire: &str,
    ) -> Result<String, StatusError> {
        if !self.expire_proven(fs) {
            return Err(StatusError::Unavailable);
        }
        let body = serde_json::to_vec(
            &serde_json::json!({ "fs": fs, "remote": remote, "expire": expire }),
        )
        .map_err(|_| StatusError::Unavailable)?;
        let value = self.config_request("/operations/publiclink", &body)?;
        let url = value
            .get("url")
            .and_then(Value::as_str)
            .ok_or(StatusError::Unavailable)?;
        if url.is_empty() || url.chars().any(|c| c.is_control() || c == ' ' || c == '\t') {
            return Err(StatusError::Unavailable);
        }
        Ok(url.to_owned())
    }

    /// Starts an asynchronous copy of one file via `/operations/copyfile`
    /// (spec 006). The destination filesystem is forwarded verbatim; for a
    /// local copy the caller supplies `dst_fs = "/"`. A canonical job id in
    /// the response enters this client's completion tracking (FR-005); the
    /// returned [`CopyOutcome`] is unchanged either way.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint rejects the request or the
    /// response is not valid JSON.
    pub fn operations_copy_file(
        &self,
        src_fs: &str,
        src_remote: &str,
        dst_fs: &str,
        dst_remote: &str,
    ) -> Result<CopyOutcome, StatusError> {
        let body = serde_json::to_vec(&serde_json::json!({
            "_async": true,
            "srcFs": src_fs,
            "srcRemote": src_remote,
            "dstFs": dst_fs,
            "dstRemote": dst_remote,
        }))
        .map_err(|_| StatusError::Unavailable)?;
        let value = self.config_request("/operations/copyfile", &body)?;
        let job_id = value.get("jobid").and_then(|job| match job {
            Value::Number(number) => number.as_u64().map(|id| id.to_string()),
            Value::String(text) if !text.is_empty() => Some(text.clone()),
            _ => None,
        });
        if let Some(tracked) = job_id.as_deref().and_then(canonical_job_id) {
            self.track_copy_job(&tracked);
        }
        Ok(CopyOutcome::new(job_id))
    }

    /// Snapshots in-flight transfers via `/core/stats` (spec 006). Read-only:
    /// nothing here pauses or resumes.
    ///
    /// `/job/list` is deliberately not consulted. The daemon records a job
    /// for every RC call — this snapshot's own requests included — so
    /// `runningIds` always carries the poll itself and `finishedIds` fills
    /// with RPC ids until the daemon expires them (default 1m); neither
    /// describes user transfers. The stoppable job of a transfer is its
    /// `group` (`"job/N"`), which is what the Parar gesture receives.
    ///
    /// Finished history is app-side (FR-005): this client remembers the
    /// canonical ids its own [`Self::operations_copy_file`] issued and probes
    /// `/job/status` for those not visible in `transferring` (bounded per
    /// snapshot). Only `finished && success` is reported as completed;
    /// finished-with-error is reported as failed unless this client stopped
    /// the job itself (the user's gesture is never a failure). Daemon-unknown
    /// and malformed verdicts leave tracking unreported rather than
    /// fabricate an outcome, while transient probe failures keep the job
    /// tracked for the next snapshot. The daemon's error text is never
    /// surfaced — only job identifiers. Observed outcomes are retained for
    /// this client's lifetime (bounded) because the daemon expires finished
    /// jobs quickly.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the request is rejected, the response is
    /// not valid JSON, or `transferring` is present but not an array.
    pub fn core_transfer_snapshot(&self) -> Result<TransferSnapshot, StatusError> {
        let stats = self.config_request("/core/stats", b"{}")?;
        // Upstream omits `transferring` when nothing is in flight, so only a
        // present-but-malformed value is an error (an idle daemon is empty).
        let transferring_entries: &[Value] = match stats.get("transferring") {
            Some(value) => value.as_array().ok_or(StatusError::Unavailable)?,
            None => &[],
        };
        let mut transferring = Vec::with_capacity(transferring_entries.len());
        let mut running_jobs: Vec<String> = Vec::new();
        for entry in transferring_entries {
            let Some(name) = entry.get("name").and_then(Value::as_str) else {
                continue;
            };
            let job_id = entry.get("group").and_then(job_id_from_group);
            transferring.push(
                TransferView::new_with_job_id(
                    name,
                    entry.get("percentage").and_then(json_percentage),
                    entry.get("bytes").and_then(json_u64),
                    entry.get("size").and_then(json_u64),
                    job_id.clone(),
                )
                .with_speed_and_eta(
                    entry.get("speed").and_then(json_speed_bps),
                    entry.get("eta").and_then(json_u64),
                ),
            );
            if let Some(job_id) = job_id {
                if !running_jobs.contains(&job_id) {
                    running_jobs.push(job_id);
                }
            }
        }
        let (finished_jobs, failed_jobs) = self.resolve_tracked_copies(&running_jobs);
        Ok(
            TransferSnapshot::new(transferring, running_jobs, finished_jobs)
                .with_failed_jobs(failed_jobs),
        )
    }

    /// Stops one job via `/job/stop` (spec 006). Stopping is final; this is
    /// never labelled pause or resume anywhere in the product.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint rejects the request or the
    /// response is not valid JSON.
    pub fn job_stop(&self, job_id: &str) -> Result<(), StatusError> {
        if job_id.is_empty() {
            return Err(StatusError::Unavailable);
        }
        let body = serde_json::to_vec(&serde_json::json!({ "jobid": job_value(job_id) }))
            .map_err(|_| StatusError::Unavailable)?;
        let Ok((status, _)) = self.config_request_parts("/job/stop", &body) else {
            return Err(StatusError::Unavailable);
        };
        if !(200..300).contains(&status) {
            return Err(StatusError::Unavailable);
        }
        // Remember the stop (canonical form only) so its termination settles
        // as the user's gesture, never as a failure. Bookkeeping is
        // fail-soft: a poisoned lock must not fail a stop that succeeded.
        // Accepted on any 2xx — rclone answers `{}` today, but a non-JSON
        // success body must not turn a user stop into a reported failure.
        if let Some(canonical) = canonical_job_id(job_id) {
            if let Ok(mut stopped) = self.stopped_jobs.lock() {
                if !stopped.iter().any(|id| id == &canonical) {
                    stopped.push(canonical);
                    while stopped.len() > MAX_STOPPED_JOBS {
                        stopped.remove(0);
                    }
                }
            }
        }
        Ok(())
    }

    /// Probes one tracked job via `/job/status` and classifies the verdict
    /// for completion tracking. The daemon's error text is only matched
    /// locally ("job not found") and never surfaces anywhere.
    fn job_status_probe(&self, job_id: &str) -> ProbeOutcome {
        let Ok(body) = serde_json::to_vec(&serde_json::json!({ "jobid": job_value(job_id) }))
        else {
            return ProbeOutcome::Transient;
        };
        let Ok((status, raw)) = self.config_request_parts("/job/status", &body) else {
            return ProbeOutcome::Transient;
        };
        let value: Value = serde_json::from_slice(&raw).unwrap_or(Value::Null);
        if status == 200 {
            return match (
                value.get("finished").and_then(Value::as_bool),
                value.get("success").and_then(Value::as_bool),
            ) {
                (Some(true), Some(true)) => ProbeOutcome::Completed,
                (Some(true), Some(false)) => ProbeOutcome::Terminated,
                (Some(false), _) => ProbeOutcome::StillRunning,
                // A partial verdict proves no outcome; never call it a
                // failure on a payload the daemon did not complete.
                _ => ProbeOutcome::Malformed,
            };
        }
        let gone = value
            .get("error")
            .and_then(Value::as_str)
            .is_some_and(|error| error.contains("job not found"));
        if gone {
            ProbeOutcome::Gone
        } else {
            ProbeOutcome::Transient
        }
    }

    /// Remembers one app-issued copy job for completion tracking. Tracking
    /// is fail-soft bookkeeping: a poisoned lock skips the insert instead of
    /// failing the copy that already succeeded at the daemon.
    fn track_copy_job(&self, job_id: &str) {
        {
            let Ok(mut tracked) = self.tracked_jobs.lock() else {
                return;
            };
            if !tracked.iter().any(|id| id == job_id) {
                tracked.push(job_id.to_owned());
            }
            while tracked.len() > MAX_TRACKED_JOBS {
                tracked.remove(0);
            }
        }
        // Ids are only unique per daemon lifetime: a reissued id must not
        // still read as completed or failed from before a restart.
        if let Ok(mut finished) = self.finished_jobs.lock() {
            finished.retain(|id| id != job_id);
        }
        if let Ok(mut failed) = self.failed_jobs.lock() {
            failed.retain(|id| id != job_id);
        }
        if let Ok(mut stopped) = self.stopped_jobs.lock() {
            stopped.retain(|id| id != job_id);
        }
    }

    /// Settles tracked jobs that are not visible in `transferring`: probes
    /// `/job/status` for up to [`MAX_PROBES_PER_SNAPSHOT`] of them, retains
    /// observed successes and genuine failures locally, and drops jobs this
    /// client stopped, malformed verdicts and daemon-unknown jobs
    /// unreported. Still-running and transiently-failed probes keep their
    /// job tracked for a later snapshot. Never fails the snapshot —
    /// completion bookkeeping must not mask the stats reading.
    ///
    /// Returns `(finished, failed)` session-retained lists; daemon error
    /// text is classified locally and never stored or surfaced.
    fn resolve_tracked_copies(&self, running_jobs: &[String]) -> (Vec<String>, Vec<String>) {
        let mut pending: Vec<String> = self.tracked_jobs.lock().map_or_else(
            |_| Vec::new(),
            |tracked| {
                tracked
                    .iter()
                    .filter(|id| !running_jobs.contains(id))
                    .cloned()
                    .collect()
            },
        );
        pending.truncate(MAX_PROBES_PER_SNAPSHOT);
        let mut completed: Vec<String> = Vec::new();
        let mut failed_now: Vec<String> = Vec::new();
        let mut settled: Vec<String> = Vec::new();
        for job_id in &pending {
            match self.job_status_probe(job_id) {
                ProbeOutcome::Completed => {
                    completed.push(job_id.clone());
                    settled.push(job_id.clone());
                }
                ProbeOutcome::Terminated => {
                    settled.push(job_id.clone());
                    // Decide under a fresh lock at classification time: a
                    // stop landing during the probe window must still win.
                    let was_stopped = self
                        .stopped_jobs
                        .lock()
                        .is_ok_and(|guard| guard.contains(job_id));
                    if !was_stopped {
                        failed_now.push(job_id.clone());
                    }
                }
                ProbeOutcome::Gone | ProbeOutcome::Malformed => {
                    settled.push(job_id.clone());
                }
                ProbeOutcome::StillRunning | ProbeOutcome::Transient => {}
            }
        }
        if let Ok(mut tracked) = self.tracked_jobs.lock() {
            tracked.retain(|id| !settled.contains(id));
        }
        if let Ok(mut stopped_guard) = self.stopped_jobs.lock() {
            stopped_guard.retain(|id| !settled.contains(id));
        }
        let finished = absorb_settled(&self.finished_jobs, &completed, MAX_FINISHED_JOBS);
        let failed = absorb_settled(&self.failed_jobs, &failed_now, MAX_FAILED_JOBS);
        (finished, failed)
    }

    /// Returns the quota snapshot for `fs` via `/operations/about` when the
    /// backend advertises the `About` feature, or `Ok(None)` when it does
    /// not (spec 006). `None` is explicit unavailability, never zeros.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when either request is rejected or the
    /// responses are not valid JSON.
    pub fn operations_about(&self, fs: &str) -> Result<Option<RemoteQuota>, StatusError> {
        if !self.cached_about_feature(fs)? {
            return Ok(None);
        }
        let body = serde_json::to_vec(&serde_json::json!({ "fs": fs }))
            .map_err(|_| StatusError::Unavailable)?;
        let value = self.config_request("/operations/about", &body)?;
        let measure = |key: &str| value.get(key).and_then(json_u64);
        let quota = RemoteQuota::new(
            measure("total"),
            measure("used"),
            measure("free"),
            measure("trashed"),
            measure("objects"),
        );
        // A backend advertising About but reporting no measure at all is
        // not a measurement: surface explicit unavailability, never zeros.
        if quota == RemoteQuota::default() {
            return Ok(None);
        }
        Ok(Some(quota))
    }

    /// Returns the cached `About` feature flag for `fs` (spec 006, FR-008):
    /// a live `fsinfo` probe happens only on a cache miss or expiry (300 s),
    /// never per quota call within the TTL.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when a needed probe is rejected or the
    /// in-memory cache lock is poisoned.
    fn cached_about_feature(&self, fs: &str) -> Result<bool, StatusError> {
        let now = Instant::now();
        if let Ok(cache) = self.about_cache.read() {
            if let Some(&(supported, expires)) = cache.get(fs) {
                if expires > now {
                    return Ok(supported);
                }
            }
        }
        let supported = self.operations_fsinfo_feature(fs, "About")?;
        let expires = now + Duration::from_secs(300);
        match self.about_cache.write() {
            Ok(mut cache) => {
                cache.insert(fs.to_owned(), (supported, expires));
            }
            Err(poisoned) => {
                poisoned
                    .into_inner()
                    .insert(fs.to_owned(), (supported, expires));
            }
        }
        Ok(supported)
    }

    /// Reports whether `fs` advertises `feature` via `/operations/fsinfo`.
    /// A missing feature flag reads as unsupported.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint rejects the request or its
    /// response is not valid JSON.
    pub fn operations_fsinfo_feature(&self, fs: &str, feature: &str) -> Result<bool, StatusError> {
        let body = serde_json::to_vec(&serde_json::json!({ "fs": fs }))
            .map_err(|_| StatusError::Unavailable)?;
        let value = self.config_request("/operations/fsinfo", &body)?;
        let flag = value
            .get("features")
            .and_then(|features| features.get(feature))
            .or_else(|| value.get(feature))
            .and_then(Value::as_bool)
            .unwrap_or(false);
        Ok(flag)
    }
}

impl fmt::Debug for HttpRcClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("HttpRcClient")
            .field("config", &self.config)
            .field("contract", &self.contract)
            .field("credential", &"<redacted>")
            .field("about_cache", &"<cached>")
            .field("expire_proofs", &"<registry>")
            .field("tracked_jobs", &"<tracked>")
            .field("finished_jobs", &"<finished>")
            .field("failed_jobs", &"<failed>")
            .field("stopped_jobs", &"<stopped>")
            .field("oauth_session", &"<session>")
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

    /// Copies one file via `/operations/copyfile` (spec 006).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    async fn copy_file(
        &self,
        src_fs: &str,
        src_remote: &str,
        dst_fs: &str,
        dst_remote: &str,
    ) -> Result<CopyOutcome, StatusError> {
        std::future::ready(()).await;
        self.operations_copy_file(src_fs, src_remote, dst_fs, dst_remote)
    }

    /// Snapshots in-flight transfers via `/core/stats` (spec 006).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    async fn transfer_snapshot(&self) -> Result<TransferSnapshot, StatusError> {
        std::future::ready(()).await;
        self.core_transfer_snapshot()
    }

    /// Stops one job via `/job/stop` (spec 006).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    async fn stop_job(&self, job_id: &str) -> Result<(), StatusError> {
        std::future::ready(()).await;
        self.job_stop(job_id)
    }

    /// Returns the quota for `fs` via `/operations/about`, or `Ok(None)`
    /// when the backend has no `About` feature (spec 006).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    async fn remote_quota(&self, fs: &str) -> Result<Option<RemoteQuota>, StatusError> {
        std::future::ready(()).await;
        self.operations_about(fs)
    }

    /// Lists the VFS instances from `/vfs/list` (spec 013).
    ///
    /// `mountPoints` is an object keyed by fs; `vfses` is a string array. An
    /// fs present only in `vfses` is kept with an empty mount point. A
    /// response with neither key, or with a non-string item, is
    /// [`StatusError::Unavailable`].
    async fn vfs_list(&self) -> Result<Vec<MountEntry>, StatusError> {
        std::future::ready(()).await;
        let value = self.config_request("/vfs/list", b"{}")?;
        let mount_points = value.get("mountPoints").and_then(Value::as_object);
        let vfses = value.get("vfses").and_then(Value::as_array);
        if mount_points.is_none() && vfses.is_none() {
            return Err(StatusError::Unavailable);
        }
        let mut entries: Vec<MountEntry> = Vec::new();
        if let Some(mount_points) = mount_points {
            for (fs, mount_point) in mount_points {
                let mount_point = mount_point.as_str().ok_or(StatusError::Unavailable)?;
                entries.push(MountEntry::new(fs.as_str(), mount_point));
            }
        }
        if let Some(vfses) = vfses {
            for fs in vfses {
                let fs = fs.as_str().ok_or(StatusError::Unavailable)?;
                if !entries.iter().any(|entry| entry.fs() == fs) {
                    entries.push(MountEntry::new(fs, ""));
                }
            }
        }
        Ok(entries)
    }

    /// Reads the VFS cache counters from `/vfs/stats` (spec 013).
    ///
    /// Every counter is optional on the wire and stays absent here when the
    /// endpoint omits it; a response with neither `opt` nor `diskCache` is
    /// [`StatusError::Unavailable`].
    async fn vfs_stats(&self, fs: &str) -> Result<VfsCacheStats, StatusError> {
        std::future::ready(()).await;
        let body = serde_json::to_vec(&serde_json::json!({ "fs": fs }))
            .map_err(|_| StatusError::Unavailable)?;
        let value = self.config_request("/vfs/stats", &body)?;
        let opt = value.get("opt").and_then(Value::as_object);
        let disk_cache = value.get("diskCache").and_then(Value::as_object);
        if opt.is_none() && disk_cache.is_none() {
            return Err(StatusError::Unavailable);
        }
        let metadata = value.get("metadataCache").and_then(Value::as_object);
        let option = |key: &str| opt.and_then(|opt| opt.get(key));
        let cached = |key: &str| disk_cache.and_then(|cache| cache.get(key));
        let stats = VfsCacheStats::new(
            VfsCacheMode::from_rc(option("CacheMode").and_then(Value::as_u64)),
            cached("path")
                .and_then(Value::as_str)
                .filter(|path| !path.is_empty())
                .map(str::to_owned),
        )
        .usage(
            cached("bytesUsed").and_then(json_u64),
            option("CacheMaxSize").and_then(json_u64),
        )
        .with_files(
            cached("files").and_then(json_u64),
            cached("erroredFiles").and_then(json_u64),
        )
        .uploads(
            cached("uploadsQueued").and_then(json_u64),
            cached("uploadsInProgress").and_then(json_u64),
        )
        .metadata(
            metadata
                .and_then(|cache| cache.get("dirs"))
                .and_then(json_u64),
            metadata
                .and_then(|cache| cache.get("files"))
                .and_then(json_u64),
        )
        .with_out_of_space(cached("outOfSpace").and_then(Value::as_bool));
        Ok(stats)
    }

    /// Reads one provider's options from `/config/providers` (spec 018).
    ///
    /// A response without the requested provider is [`StatusError::Unavailable`];
    /// an option without `Name` is skipped, never invented.
    async fn config_providers(&self, provider: &str) -> Result<ProviderSchema, StatusError> {
        std::future::ready(()).await;
        let body = serde_json::to_vec(&serde_json::json!({ "provider": provider }))
            .map_err(|_| StatusError::Unavailable)?;
        let value = self.config_request("/config/providers", &body)?;
        let providers = value
            .get("providers")
            .and_then(Value::as_array)
            .ok_or(StatusError::Unavailable)?;
        let provider = providers
            .iter()
            .find(|entry| entry.get("Name").and_then(Value::as_str) == Some(provider))
            .ok_or(StatusError::Unavailable)?;
        let name = provider
            .get("Name")
            .and_then(Value::as_str)
            .ok_or(StatusError::Unavailable)?;
        let prefix = provider.get("Prefix").and_then(Value::as_str).unwrap_or("");
        let options = provider
            .get("Options")
            .and_then(Value::as_array)
            .map_or_else(Vec::new, |options| {
                options
                    .iter()
                    .filter_map(|option| {
                        let name = option.get("Name").and_then(Value::as_str)?;
                        let examples: Vec<String> = option
                            .get("Examples")
                            .and_then(Value::as_array)
                            .map_or_else(Vec::new, |examples| {
                                examples
                                    .iter()
                                    .filter_map(|example| {
                                        example
                                            .get("Value")
                                            .and_then(Value::as_str)
                                            .map(str::to_owned)
                                    })
                                    .collect()
                            });
                        let kind = ProviderOptionKind::from_rc(
                            option.get("Type").and_then(Value::as_str).unwrap_or(""),
                            !examples.is_empty(),
                        );
                        Some(
                            ProviderOption::new(name, kind)
                                .with_flags(
                                    option
                                        .get("Required")
                                        .and_then(Value::as_bool)
                                        .unwrap_or(false),
                                    option
                                        .get("Advanced")
                                        .and_then(Value::as_bool)
                                        .unwrap_or(false),
                                    option
                                        .get("Sensitive")
                                        .and_then(Value::as_bool)
                                        .unwrap_or(false),
                                )
                                .with_details(
                                    option
                                        .get("DefaultStr")
                                        .and_then(Value::as_str)
                                        .unwrap_or(""),
                                    option.get("Help").and_then(Value::as_str).unwrap_or(""),
                                    examples,
                                ),
                        )
                    })
                    .collect()
            });
        Ok(ProviderSchema::new(name, prefix, options))
    }

    /// Lists the RC methods from `/rc/list` (spec 019).
    ///
    /// A response without a `commands` array is [`StatusError::Unavailable`];
    /// a command without `Path` is skipped, never invented.
    async fn rc_list_methods(&self) -> Result<Vec<String>, StatusError> {
        std::future::ready(()).await;
        let body =
            serde_json::to_vec(&serde_json::json!({})).map_err(|_| StatusError::Unavailable)?;
        let value = self.config_request("/rc/list", &body)?;
        let commands = value
            .get("commands")
            .and_then(Value::as_array)
            .ok_or(StatusError::Unavailable)?;
        Ok(commands
            .iter()
            .filter_map(|command| {
                command
                    .get("Path")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            })
            .collect())
    }

    /// Reads features and hashes from `/operations/fsinfo` (spec 019).
    ///
    /// `Features` is an object of enabled flags (only `true` counts) and
    /// `Hashes` a list of names; a response without `Name` is
    /// [`StatusError::Unavailable`].
    async fn fs_info(&self, fs: &str) -> Result<RemoteFeatures, StatusError> {
        std::future::ready(()).await;
        let body = serde_json::to_vec(&serde_json::json!({ "fs": fs }))
            .map_err(|_| StatusError::Unavailable)?;
        let value = self.config_request("/operations/fsinfo", &body)?;
        let name = value
            .get("Name")
            .and_then(Value::as_str)
            .ok_or(StatusError::Unavailable)?;
        let features = value
            .get("Features")
            .and_then(Value::as_object)
            .map_or_else(Vec::new, |features| {
                features
                    .iter()
                    .filter(|(_, enabled)| enabled.as_bool() == Some(true))
                    .map(|(name, _)| name.clone())
                    .collect::<Vec<_>>()
            });
        let hashes =
            value
                .get("Hashes")
                .and_then(Value::as_array)
                .map_or_else(Vec::new, |hashes| {
                    hashes
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect::<Vec<_>>()
                });
        Ok(RemoteFeatures::new(name, features, hashes))
    }

    /// Lists one directory from `/operations/list` (spec 020).
    ///
    /// A response without a `list` array is [`StatusError::Unavailable`];
    /// entries without `Path`/`Name` are skipped, never invented.
    async fn operations_list(
        &self,
        fs: &str,
        remote: &str,
    ) -> Result<Vec<RemoteEntry>, StatusError> {
        std::future::ready(()).await;
        let body = serde_json::to_vec(&serde_json::json!({ "fs": fs, "remote": remote }))
            .map_err(|_| StatusError::Unavailable)?;
        let value = self.config_request("/operations/list", &body)?;
        let list = value
            .get("list")
            .and_then(Value::as_array)
            .ok_or(StatusError::Unavailable)?;
        Ok(list.iter().filter_map(parse_entry).collect())
    }

    /// Inspects one item from `/operations/stat` (spec 020).
    async fn operations_stat(&self, fs: &str, remote: &str) -> Result<RemoteEntry, StatusError> {
        std::future::ready(()).await;
        let body = serde_json::to_vec(&serde_json::json!({ "fs": fs, "remote": remote }))
            .map_err(|_| StatusError::Unavailable)?;
        let value = self.config_request("/operations/stat", &body)?;
        value
            .get("item")
            .and_then(parse_entry)
            .ok_or(StatusError::Unavailable)
    }

    /// Creates a directory via `/operations/mkdir` (spec 020).
    async fn operations_mkdir(&self, fs: &str, remote: &str) -> Result<(), StatusError> {
        std::future::ready(()).await;
        let body = serde_json::to_vec(&serde_json::json!({ "fs": fs, "remote": remote }))
            .map_err(|_| StatusError::Unavailable)?;
        self.config_request("/operations/mkdir", &body)?;
        Ok(())
    }

    /// Moves one item via `/operations/movefile` (spec 020).
    async fn operations_movefile(
        &self,
        src_fs: &str,
        src: &str,
        dst_fs: &str,
        dst: &str,
    ) -> Result<(), StatusError> {
        std::future::ready(()).await;
        let body = serde_json::to_vec(&serde_json::json!({
            "srcFs": src_fs,
            "srcRemote": src,
            "dstFs": dst_fs,
            "dstRemote": dst,
        }))
        .map_err(|_| StatusError::Unavailable)?;
        self.config_request("/operations/movefile", &body)?;
        Ok(())
    }

    /// Deletes one item via `/operations/delete` (spec 020).
    async fn operations_delete(&self, fs: &str, remote: &str) -> Result<(), StatusError> {
        std::future::ready(()).await;
        let body = serde_json::to_vec(&serde_json::json!({ "fs": fs, "remote": remote }))
            .map_err(|_| StatusError::Unavailable)?;
        self.config_request("/operations/delete", &body)?;
        Ok(())
    }

    /// Starts an asynchronous copy via `/sync/copy` (spec 020).
    ///
    /// The job is followed by the transfers panel through `core/stats`.
    async fn sync_copy_async(&self, src_fs: &str, dst_fs: &str) -> Result<(), StatusError> {
        std::future::ready(()).await;
        let body = serde_json::to_vec(&serde_json::json!({
            "srcFs": src_fs,
            "dstFs": dst_fs,
            "_async": true,
        }))
        .map_err(|_| StatusError::Unavailable)?;
        self.config_request("/sync/copy", &body)?;
        Ok(())
    }

    /// Verifies two trees from `/operations/check` (spec 021).
    ///
    /// A response without `status` is [`StatusError::Unavailable`]; the lists
    /// are exactly what the daemon returned (this build has no `match`).
    async fn operations_check(
        &self,
        src_fs: &str,
        dst_fs: &str,
    ) -> Result<CheckReport, StatusError> {
        std::future::ready(()).await;
        let body = serde_json::to_vec(&serde_json::json!({
            "srcFs": src_fs,
            "dstFs": dst_fs,
        }))
        .map_err(|_| StatusError::Unavailable)?;
        let value = self.config_request("/operations/check", &body)?;
        let status = value
            .get("status")
            .and_then(Value::as_str)
            .ok_or(StatusError::Unavailable)?;
        let text_list = |key: &str| {
            value
                .get(key)
                .and_then(Value::as_array)
                .map_or_else(Vec::new, |entries| {
                    entries
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect::<Vec<_>>()
                })
        };
        Ok(CheckReport::new(
            value.get("hashType").and_then(Value::as_str).unwrap_or(""),
            value
                .get("success")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            status,
        )
        .with_lists(
            text_list("differ"),
            text_list("missingOnSrc"),
            text_list("missingOnDst"),
            text_list("error"),
        ))
    }

    /// Hashes one path from `/operations/hashsum` (spec 021).
    ///
    /// `hashsum` is an array of `"<hex>  <relpath>"` lines; malformed lines are
    /// rejected, never half-parsed.
    async fn operations_hashsum(
        &self,
        fs: &str,
        hash_type: &str,
    ) -> Result<Vec<HashLine>, StatusError> {
        std::future::ready(()).await;
        let body = serde_json::to_vec(&serde_json::json!({
            "fs": fs,
            "hashType": hash_type,
        }))
        .map_err(|_| StatusError::Unavailable)?;
        let value = self.config_request("/operations/hashsum", &body)?;
        let lines = value
            .get("hashsum")
            .and_then(Value::as_array)
            .ok_or(StatusError::Unavailable)?;
        Ok(lines
            .iter()
            .filter_map(Value::as_str)
            .filter_map(HashLine::parse)
            .collect())
    }

    /// Measures one path from `/operations/size` (spec 021).
    async fn operations_size(&self, fs: &str) -> Result<PathMeasure, StatusError> {
        std::future::ready(()).await;
        let body = serde_json::to_vec(&serde_json::json!({ "fs": fs }))
            .map_err(|_| StatusError::Unavailable)?;
        let value = self.config_request("/operations/size", &body)?;
        Ok(PathMeasure::new(
            value
                .get("count")
                .and_then(json_u64)
                .ok_or(StatusError::Unavailable)?,
            value
                .get("bytes")
                .and_then(json_u64)
                .ok_or(StatusError::Unavailable)?,
            value.get("sizeless").and_then(json_u64).unwrap_or(0),
        ))
    }

    /// Revokes one public link via `/operations/publiclink` (spec 021).
    async fn public_link_unlink(&self, fs: &str, remote: &str) -> Result<(), StatusError> {
        std::future::ready(()).await;
        let body = serde_json::to_vec(&serde_json::json!({
            "fs": fs,
            "remote": remote,
            "unlink": true,
        }))
        .map_err(|_| StatusError::Unavailable)?;
        self.config_request("/operations/publiclink", &body)?;
        Ok(())
    }

    /// Reads the daemon bandwidth limit from `/core/bwlimit` (spec 022).
    ///
    /// A response without `rate` is [`StatusError::Unavailable`]; the four
    /// fields are always read together.
    async fn bandwidth_state(&self) -> Result<BandwidthState, StatusError> {
        std::future::ready(()).await;
        let body =
            serde_json::to_vec(&serde_json::json!({})).map_err(|_| StatusError::Unavailable)?;
        let value = self.config_request("/core/bwlimit", &body)?;
        parse_bandwidth_state(&value)
    }

    /// Applies a bandwidth limit via `/core/bwlimit` (spec 022).
    async fn set_bandwidth(&self, rate: &str) -> Result<BandwidthState, StatusError> {
        std::future::ready(()).await;
        let body = serde_json::to_vec(&serde_json::json!({ "rate": rate }))
            .map_err(|_| StatusError::Unavailable)?;
        let value = self.config_request("/core/bwlimit", &body)?;
        parse_bandwidth_state(&value)
    }

    /// Reads the VFS writeback queue from `/vfs/queue` (spec 015).
    ///
    /// A response without a `queue` array is [`StatusError::Unavailable`]; an
    /// item without `id` or `name` is skipped, never invented.
    async fn vfs_queue(&self, fs: Option<&str>) -> Result<VfsQueueSnapshot, StatusError> {
        std::future::ready(()).await;
        let body = match fs {
            Some(fs) => serde_json::to_vec(&serde_json::json!({ "fs": fs })),
            None => serde_json::to_vec(&serde_json::json!({})),
        }
        .map_err(|_| StatusError::Unavailable)?;
        let value = self.config_request("/vfs/queue", &body)?;
        let queue = value
            .get("queue")
            .and_then(Value::as_array)
            .ok_or(StatusError::Unavailable)?;
        let items = queue
            .iter()
            .filter_map(|item| {
                Some(VfsQueueItem::new(
                    item.get("id").and_then(Value::as_i64)?,
                    item.get("name").and_then(Value::as_str)?,
                    item.get("size").and_then(json_u64).unwrap_or(0),
                    u32::try_from(item.get("tries").and_then(json_u64).unwrap_or(0))
                        .unwrap_or(u32::MAX),
                    item.get("uploading")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                ))
            })
            .collect();
        Ok(VfsQueueSnapshot::new(items))
    }

    /// Brings one queued upload's expiry forward (spec 015).
    async fn vfs_queue_set_expiry(&self, id: i64, expiry_secs: u64) -> Result<(), StatusError> {
        std::future::ready(()).await;
        let body = serde_json::to_vec(&serde_json::json!({ "id": id, "expiry": expiry_secs }))
            .map_err(|_| StatusError::Unavailable)?;
        self.config_request("/vfs/queue-set-expiry", &body)?;
        Ok(())
    }

    /// Reads completed transfers from `/core/transferred` (spec 016).
    ///
    /// A response without a `transferred` array is [`StatusError::Unavailable`];
    /// an item without `name` is skipped, never invented.
    async fn transferred(&self) -> Result<TransferHistory, StatusError> {
        std::future::ready(()).await;
        let body =
            serde_json::to_vec(&serde_json::json!({})).map_err(|_| StatusError::Unavailable)?;
        let value = self.config_request("/core/transferred", &body)?;
        let transferred = value
            .get("transferred")
            .and_then(Value::as_array)
            .ok_or(StatusError::Unavailable)?;
        let items = transferred
            .iter()
            .filter_map(|item| {
                let name = item.get("name").and_then(Value::as_str)?;
                // An incomplete or mistyped field omits the item: a missing
                // error must never read as success.
                let text = |key: &str| match item.get(key) {
                    None => Some(String::new()),
                    Some(Value::String(value)) => Some(value.clone()),
                    Some(_) => None,
                };
                let number = |key: &str| match item.get(key) {
                    None => Some(0),
                    Some(value) => json_u64(value),
                };
                Some(
                    TransferredItem::new(
                        name,
                        number("size")?,
                        number("bytes")?,
                        text("error")?,
                        text("what")?,
                        text("group")?,
                    )
                    .with_fs(
                        item.get("srcFs").and_then(Value::as_str).map(str::to_owned),
                        item.get("dstFs").and_then(Value::as_str).map(str::to_owned),
                    ),
                )
            })
            .collect();
        Ok(TransferHistory::new(items))
    }

    /// Resets the daemon counters via `/core/stats-reset` (spec 016).
    async fn reset_stats(&self) -> Result<(), StatusError> {
        std::future::ready(()).await;
        let body =
            serde_json::to_vec(&serde_json::json!({})).map_err(|_| StatusError::Unavailable)?;
        self.config_request("/core/stats-reset", &body)?;
        Ok(())
    }

    /// Unmounts every mount via `/mount/unmountall` (spec 016).
    async fn unmount_all(&self) -> Result<(), StatusError> {
        std::future::ready(()).await;
        let body =
            serde_json::to_vec(&serde_json::json!({})).map_err(|_| StatusError::Unavailable)?;
        self.config_request("/mount/unmountall", &body)?;
        Ok(())
    }

    /// Reads disk usage for `path` from `/core/du` (spec 013).
    ///
    /// A response without `info.Free`, `info.Available` or `info.Total` as an
    /// integer is [`StatusError::Unavailable`]: no measure defaults to zero.
    async fn disk_usage(&self, path: &str) -> Result<DiskUsage, StatusError> {
        std::future::ready(()).await;
        let body = serde_json::to_vec(&serde_json::json!({ "dir": path }))
            .map_err(|_| StatusError::Unavailable)?;
        let value = self.config_request("/core/du", &body)?;
        let info = value.get("info").ok_or(StatusError::Unavailable)?;
        let measure = |key: &str| info.get(key).and_then(json_u64);
        Ok(DiskUsage::new(
            measure("Free").ok_or(StatusError::Unavailable)?,
            measure("Available").ok_or(StatusError::Unavailable)?,
            measure("Total").ok_or(StatusError::Unavailable)?,
        ))
    }

    /// Reads the mount option schema from `/options/info` (spec 014).
    ///
    /// A block that is absent from the answer, or an option without `Name` or
    /// `FieldName`, is [`StatusError::Unavailable`]: no field is invented.
    async fn mount_options_schema(&self) -> Result<MountOptionsSchema, StatusError> {
        std::future::ready(()).await;
        let body = serde_json::to_vec(&serde_json::json!({ "blocks": "vfs,mount" }))
            .map_err(|_| StatusError::Unavailable)?;
        let value = self.config_request("/options/info", &body)?;
        let block = |name: &str| -> Result<Vec<MountOption>, StatusError> {
            let items = value
                .get(name)
                .and_then(Value::as_array)
                .ok_or(StatusError::Unavailable)?;
            items
                .iter()
                .map(|item| {
                    let text = |key: &str| item.get(key).and_then(Value::as_str);
                    let examples: Vec<String> = item
                        .get("Examples")
                        .and_then(Value::as_array)
                        .map_or_else(Vec::new, |items| {
                            items
                                .iter()
                                .filter_map(|example| example.get("Value").and_then(Value::as_str))
                                .map(str::to_owned)
                                .collect()
                        });
                    let kind = if examples.is_empty() {
                        MountOptionType::from_rc(text("Type").unwrap_or(""))
                    } else {
                        MountOptionType::Enum
                    };
                    Ok(MountOption::new(
                        text("Name").ok_or(StatusError::Unavailable)?,
                        text("FieldName").ok_or(StatusError::Unavailable)?,
                        kind,
                        text("DefaultStr").unwrap_or(""),
                        text("Help").unwrap_or(""),
                        item.get("Advanced")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                        item.get("Sensitive")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                    )
                    .with_examples(examples))
                })
                .collect()
        };
        Ok(MountOptionsSchema::new(block("vfs")?, block("mount")?))
    }

    /// Mounts with the chosen options via `/mount/mount` (spec 014).
    ///
    /// Only non-empty blocks are sent, keyed by Go field name; an empty draft
    /// produces the same request as `mount_remote`.
    async fn mount_remote_with_options(
        &self,
        name: &str,
        mount_point: &str,
        options: &MountOptionsDraft,
    ) -> Result<(), StatusError> {
        std::future::ready(()).await;
        let mut body = serde_json::json!({
            "fs": format!("{name}:"),
            "mountPoint": mount_point,
        });
        if !options.vfs().is_empty() {
            body["vfsOpt"] =
                serde_json::to_value(options.vfs()).map_err(|_| StatusError::Unavailable)?;
        }
        if !options.mount().is_empty() {
            body["mountOpt"] =
                serde_json::to_value(options.mount()).map_err(|_| StatusError::Unavailable)?;
        }
        let body = serde_json::to_vec(&body).map_err(|_| StatusError::Unavailable)?;
        self.config_request("/mount/mount", &body)?;
        Ok(())
    }
}

impl StatusSource for HttpRcClient {
    async fn query(&self, paths: &[ManagedPath]) -> Result<Vec<PathStatus>, StatusError> {
        self.query_status(paths).await
    }
}

/// Reads a non-negative integer measure from a JSON value, accepting only
/// exact integer encodings (the shape rclone's RC emits for byte counts).
fn json_u64(value: &Value) -> Option<u64> {
    match value {
        Value::Number(number) => number.as_u64().or_else(|| {
            number
                .as_i64()
                .and_then(|signed| u64::try_from(signed).ok())
        }),
        _ => None,
    }
}

/// The wire form of a daemon job id: numeric ids stay numeric, anything else
/// travels as a string so the daemon answers its own fixed error.
fn job_value(job_id: &str) -> Value {
    job_id
        .parse::<i64>()
        .map_or_else(|_| Value::String(job_id.to_owned()), Value::from)
}

/// How one `/job/status` probe settles a tracked copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProbeOutcome {
    /// `finished && success`: report as completed, retain locally.
    Completed,
    /// Finished with error: report as failed unless this client stopped it.
    Terminated,
    /// Still running at the daemon: keep tracking.
    StillRunning,
    /// The daemon no longer knows the job (expired): drop unreported.
    Gone,
    /// A 200 without a boolean verdict: drop unreported, never as failure.
    Malformed,
    /// Probe could not complete (transport or other rejection): keep
    /// tracking and retry on a later snapshot.
    Transient,
}

/// Absorbs newly settled ids into a session-retained list (deduped, FIFO
/// capped) and returns its current content; a poisoned lock reports empty
/// rather than failing the snapshot that carries it.
fn absorb_settled(list: &Mutex<Vec<String>>, settled: &[String], cap: usize) -> Vec<String> {
    let Ok(mut guard) = list.lock() else {
        return Vec::new();
    };
    for job_id in settled {
        if !guard.contains(job_id) {
            guard.push(job_id.clone());
        }
    }
    while guard.len() > cap {
        guard.remove(0);
    }
    guard.clone()
}

/// Reads the daemon job id from a transfer's `group` (`"job/42"`), the same
/// identifier `/job/stop` accepts. Only canonical positive decimal ids are
/// kept: custom groups (`mygroup`), empty ids, zero and non-numeric suffixes
/// yield `None`, so no id the daemon would reject is ever presented.
fn job_id_from_group(value: &Value) -> Option<String> {
    canonical_job_id(value.as_str()?.strip_prefix("job/")?)
}

/// Accepts only canonical positive decimal job ids, normalized without
/// leading zeros (`"007"` → `"7"`), so the same daemon job always compares
/// equal however it was spelled; empty, zero and non-numeric values yield
/// `None`.
fn canonical_job_id(raw: &str) -> Option<String> {
    if raw.is_empty() || !raw.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let normalized = raw.trim_start_matches('0');
    if normalized.is_empty() {
        return None;
    }
    Some(normalized.to_owned())
}

/// Reads a percentage from a JSON value, accepting only finite values in
/// `0..=100` and truncating any fraction without float-to-int casts.
fn json_percentage(value: &Value) -> Option<u8> {
    let number = value.as_f64()?;
    if !number.is_finite() || number < 0.0 || number > 100.0 {
        return None;
    }
    let mut whole: u8 = 0;
    let mut rest = number;
    while rest >= 1.0 {
        whole += 1;
        rest -= 1.0;
    }
    Some(whole)
}

/// Reads a transfer rate in bytes/second, accepting only finite values in
/// `0..=1e15` (a sanity ceiling no real endpoint approaches) and rounding to
/// whole B/s for display — via decimal formatting, never float-to-int casts.
fn json_speed_bps(value: &Value) -> Option<u64> {
    const MAX_PLAUSIBLE_BPS: f64 = 1.0e15;
    let number = value.as_f64()?;
    if number == 0.0 {
        return Some(0);
    }
    if !number.is_finite() || number < 0.0 || number > MAX_PLAUSIBLE_BPS {
        return None;
    }
    format!("{number:.0}").parse::<u64>().ok()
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
    let (status, body) = response_parts(response)?;
    if status == 401 || status == 403 {
        return Err(StatusError::Unauthorized);
    }
    if !(200..300).contains(&status) {
        return Err(StatusError::Unavailable);
    }
    Ok(body)
}

/// Splits a raw HTTP response into its status code and decoded body without
/// mapping error statuses: callers that probe (completion tracking) need the
/// daemon's own verdict bytes to classify the outcome themselves.
///
/// # Errors
///
/// Returns [`StatusError::Unavailable`] for a malformed header block or a
/// malformed chunk framing.
fn response_parts(response: &[u8]) -> Result<(u16, Cow<'_, [u8]>), StatusError> {
    let separator = response
        .windows(4)
        .position(|window| window == &b"\r\n\r\n"[..])
        .ok_or(StatusError::Unavailable)?;
    let headers = &response[..separator];
    let status = status_code(headers)?;
    let body = &response[separator + 4..];
    if is_chunked(headers) {
        return decode_chunked(body).map(|decoded| (status, Cow::Owned(decoded)));
    }
    Ok((status, Cow::Borrowed(body)))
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

/// Whether `url` is an authorization URL this wizard may hand to the
/// browser: exactly the rclone loopback webserver origin. Anything else
/// (a confused or malicious daemon answer) is refused fail-closed.
fn valid_oauth_auth_url(url: &str) -> bool {
    url.starts_with("http://127.0.0.1:53682/")
        && !url.chars().any(|c| c.is_whitespace() || c.is_control())
}

fn wizard_is_oauth_islocal_state(state: &str) -> bool {
    state.starts_with("*oauth-islocal")
}

/// The `opt.result` answering one pre-OAuth wizard question, measured
/// against the real daemon (spec 010 spike, 2026-12-15): ordinary
/// questions take a JSON stringified map, while the `*oauth-islocal`
/// state takes the bare answer `true` — a JSON map there is silently
/// treated as a remote (headless) flow by the daemon.
fn wizard_answer(
    state: &str,
    option_name: &str,
    parameters: &BTreeMap<String, String>,
) -> Option<String> {
    if wizard_is_oauth_islocal_state(state) {
        return Some("true".to_owned());
    }
    let value = match option_name {
        "config_shared_client_id" => "true".to_owned(),
        "client_id" => parameters.get("client_id").cloned().unwrap_or_default(),
        "client_secret" => parameters.get("client_secret").cloned().unwrap_or_default(),
        _ => return None,
    };
    let mut result = serde_json::Map::new();
    result.insert(option_name.to_owned(), Value::String(value));
    Some(Value::Object(result).to_string())
}

struct WizardStep {
    state: String,
    option_name: String,
}

fn parse_wizard_step(value: &Value) -> Option<WizardStep> {
    let state = value.get("State")?.as_str()?;
    let option_name = value
        .get("Option")
        .and_then(|option| option.get("Name"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    Some(WizardStep {
        state: state.to_owned(),
        option_name: option_name.to_owned(),
    })
}

impl OAuthWizard for HttpRcClient {
    async fn wizard_start(
        &self,
        name: &str,
        remote_type: &str,
        parameters: &BTreeMap<String, String>,
    ) -> Result<String, OAuthError> {
        std::future::ready(()).await;
        // Reserve the session slot before driving any question, so a
        // concurrent start/status/cancel observes this flow from the
        // first round-trip (B4) and status reports Running during the
        // drive instead of Idle.
        let result_slot: Arc<Mutex<Option<Result<(), OAuthError>>>> = Arc::new(Mutex::new(None));
        let created_flag = Arc::new(std::sync::atomic::AtomicBool::new(false));
        {
            let mut session = self
                .oauth_session
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some(existing) = session.as_ref() {
                let finished = existing
                    .result
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .is_some();
                if !finished {
                    return Err(OAuthError::AlreadyRunning);
                }
            }
            *session = Some(OAuthSession {
                result: Arc::clone(&result_slot),
                name: name.to_owned(),
                created: Arc::clone(&created_flag),
            });
        }
        let drive = self.wizard_drive_to_oauth_do(name, remote_type, parameters, &created_flag);
        let (state, effective_parameters) = match drive {
            Ok(pair) => pair,
            Err(error) => {
                if created_flag.load(std::sync::atomic::Ordering::SeqCst) {
                    self.wizard_cleanup(name);
                }
                self.oauth_clear_if_ours(&result_slot);
                return Err(error);
            }
        };
        // If the slot is no longer ours, the flow was cancelled while
        // driving: stop the daemon-side attempt and remove the section
        // this flow created instead of installing over the new state.
        if !self.oauth_slot_is_ours(&result_slot) {
            let _ = self.config_request(
                "/config/oauthstop",
                &serde_json::to_vec(&serde_json::json!({})).unwrap_or_default(),
            );
            if created_flag.load(std::sync::atomic::Ordering::SeqCst) {
                self.wizard_cleanup(name);
            }
            return Err(OAuthError::NotRunning);
        }
        let thread_slot = Arc::clone(&result_slot);
        let thread_client = self.detached_clone();
        let body = serde_json::to_vec(&serde_json::json!({
            "name": name,
            "type": remote_type.trim().to_ascii_lowercase(),
            "parameters": effective_parameters,
            "opt": {
                "nonInteractive": true,
                "continue": true,
                "state": state,
                "result": "true",
            },
        }))
        .map_err(|_| OAuthError::Transport)?;
        drop(std::thread::spawn(move || {
            let outcome = thread_client
                .config_request_timed("/config/create", &body, WIZARD_READ_TIMEOUT)
                .map(|_| ())
                .map_err(|_| OAuthError::Transport);
            let mut slot = thread_slot
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            *slot = Some(outcome);
        }));
        if !self.oauth_slot_is_ours(&result_slot) {
            let _ = self.config_request(
                "/config/oauthstop",
                &serde_json::to_vec(&serde_json::json!({})).unwrap_or_default(),
            );
            return Err(OAuthError::NotRunning);
        }
        // The daemon exposes the auth URL via oauthstatus shortly after
        // entering oauth-do; poll briefly instead of failing slow starts.
        for _ in 0..10 {
            if let Some(outcome) = Self::oauth_result_peek(&result_slot) {
                return match outcome {
                    Ok(()) => Err(OAuthError::AuthUrlUnavailable),
                    Err(error) => Err(self.oauth_failure(error)),
                };
            }
            match self.oauth_status_url() {
                Ok(Some(url)) => return Ok(url),
                Ok(None) => {}
                Err(error) => {
                    let _ = self.wizard_cancel_inner();
                    return Err(error);
                }
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        let _ = self.wizard_cancel_inner();
        Err(OAuthError::AuthUrlUnavailable)
    }

    async fn wizard_status(&self) -> Result<WizardStatus, OAuthError> {
        std::future::ready(()).await;
        // Peek + take in ONE acquisition (B4): a concurrent wizard_start
        // cannot slip in between observing the outcome and tearing the
        // flow down. Cleanup runs after the lock is released.
        let finished = {
            let mut session = self
                .oauth_session
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let Some(current) = session.as_ref() else {
                return Ok(WizardStatus::Idle);
            };
            let outcome = current
                .result
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .clone();
            outcome.and_then(|outcome| session.take().map(|flow| (flow, outcome)))
        };
        if let Some((flow, outcome)) = finished {
            // Symmetric teardown (spec 011 US2): stop the daemon-side flow
            // and remove the half-created section on failure (timeout
            // included); on success the remote is kept.
            let body =
                serde_json::to_vec(&serde_json::json!({})).map_err(|_| OAuthError::Transport)?;
            let _ = self.config_request("/config/oauthstop", &body);
            if flow.created.load(std::sync::atomic::Ordering::SeqCst) && outcome != Ok(()) {
                self.wizard_cleanup(&flow.name);
            }
            return match outcome {
                Ok(()) => Ok(WizardStatus::Done),
                Err(error) => match self.oauth_failure(error) {
                    OAuthError::PortUnavailable => Err(OAuthError::PortUnavailable),
                    _ => Ok(WizardStatus::Failed),
                },
            };
        }
        match self.oauth_status_url()? {
            Some(url) => Ok(WizardStatus::Running {
                auth_url: Some(url),
            }),
            None => Ok(WizardStatus::Running { auth_url: None }),
        }
    }

    async fn wizard_cancel(&self) -> Result<(), OAuthError> {
        std::future::ready(()).await;
        self.wizard_cancel_inner()
    }
}

impl HttpRcClient {
    /// Drives the pre-OAuth question loop until the daemon reaches the
    /// `*oauth-islocal` state, answering only the measured questions.
    /// On any unsupported step the half-created remote is deleted
    /// best-effort so a failed start leaves no section behind.
    fn wizard_drive_to_oauth_do(
        &self,
        name: &str,
        remote_type: &str,
        parameters: &BTreeMap<String, String>,
        created: &Arc<std::sync::atomic::AtomicBool>,
    ) -> Result<(String, Value), OAuthError> {
        // Ownership guard (B3): refuse to drive over an existing
        // remote — the first create would silently rewrite its
        // section (token included) before any question is asked.
        let list_body =
            serde_json::to_vec(&serde_json::json!({})).map_err(|_| OAuthError::Transport)?;
        let listed = self
            .config_request("/config/listremotes", &list_body)
            .map_err(|_| OAuthError::Transport)?;
        let Some(names) = listed.get("remotes").and_then(Value::as_array) else {
            // Fail closed: an unusable listing must not let the drive
            // proceed over a possibly existing name.
            return Err(OAuthError::Transport);
        };
        let exists = names.iter().any(|entry| entry.as_str() == Some(name));
        if exists {
            return Err(OAuthError::NameExists);
        }
        let remote_type = remote_type.trim().to_ascii_lowercase();
        let mut effective = parameters.clone();
        // The app opens the authorization URL itself; suppress the
        // daemon-side browser attempt so exactly one browser opens.
        // The same effective map rides on the final continue body.
        effective.insert("config_auth_no_browser".to_owned(), "true".to_owned());
        let parameters_value: Value =
            serde_json::to_value(&effective).map_err(|_| OAuthError::Transport)?;
        let mut body = serde_json::to_vec(&serde_json::json!({
            "name": name,
            "type": remote_type,
            "parameters": parameters_value,
            "opt": { "nonInteractive": true },
        }))
        .map_err(|_| OAuthError::Transport)?;
        let mut value = self
            .config_request("/config/create", &body)
            .map_err(|_| OAuthError::Transport)?;
        created.store(true, std::sync::atomic::Ordering::SeqCst);
        for _ in 0..WIZARD_MAX_STEPS {
            let Some(step) = parse_wizard_step(&value) else {
                return Err(OAuthError::UnsupportedStep);
            };
            if wizard_is_oauth_islocal_state(&step.state) {
                return Ok((step.state, parameters_value));
            }
            let Some(answer) = wizard_answer(&step.state, &step.option_name, parameters) else {
                return Err(OAuthError::UnsupportedStep);
            };
            body = serde_json::to_vec(&serde_json::json!({
                "name": name,
                "type": remote_type,
                "parameters": parameters_value,
                "opt": {
                    "nonInteractive": true,
                    "continue": true,
                    "state": step.state,
                    "result": answer,
                },
            }))
            .map_err(|_| OAuthError::Transport)?;
            value = self
                .config_request("/config/create", &body)
                .map_err(|_| OAuthError::Transport)?;
        }
        Err(OAuthError::UnsupportedStep)
    }

    fn oauth_slot_is_ours(&self, slot: &Arc<Mutex<Option<Result<(), OAuthError>>>>) -> bool {
        let session = self
            .oauth_session
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        session
            .as_ref()
            .is_some_and(|current| Arc::ptr_eq(&current.result, slot))
    }

    fn oauth_clear_if_ours(&self, slot: &Arc<Mutex<Option<Result<(), OAuthError>>>>) {
        let mut session = self
            .oauth_session
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let ours = session
            .as_ref()
            .is_some_and(|current| Arc::ptr_eq(&current.result, slot));
        if ours {
            *session = None;
        }
    }

    fn wizard_cleanup(&self, name: &str) {
        if let Ok(body) = serde_json::to_vec(&serde_json::json!({ "name": name })) {
            let _ = self.config_request("/config/delete", &body);
        }
    }

    fn wizard_cancel_inner(&self) -> Result<(), OAuthError> {
        let taken = {
            let mut session = self
                .oauth_session
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            session.take()
        };
        let Some(session) = taken else {
            return Err(OAuthError::NotRunning);
        };
        // The thread writes into the slot we just detached; oauthstop
        // ends its blocking call promptly and shutdown never waits.
        let body = serde_json::to_vec(&serde_json::json!({})).map_err(|_| OAuthError::Transport)?;
        let _ = self.config_request("/config/oauthstop", &body);
        // Symmetry (B3): cancel removes the half-created section this
        // flow made — unless the flow already completed successfully.
        let outcome = session
            .result
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        if session.created.load(std::sync::atomic::Ordering::SeqCst) && outcome != Some(Ok(())) {
            self.wizard_cleanup(&session.name);
        }
        Ok(())
    }

    fn oauth_result_peek(
        slot: &Arc<Mutex<Option<Result<(), OAuthError>>>>,
    ) -> Option<Result<(), OAuthError>> {
        slot.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// The daemon-reported authorization URL, when the flow is running
    /// and the URL is a usable loopback origin.
    fn oauth_status_url(&self) -> Result<Option<String>, OAuthError> {
        let body = serde_json::to_vec(&serde_json::json!({})).map_err(|_| OAuthError::Transport)?;
        let value = self
            .config_request("/config/oauthstatus", &body)
            .map_err(|_| OAuthError::Transport)?;
        if value.get("status").and_then(Value::as_str) != Some("running") {
            return Ok(None);
        }
        match value.get("authUrl").and_then(Value::as_str) {
            Some(url) if valid_oauth_auth_url(url) => Ok(Some(url.to_owned())),
            Some(_) => Err(OAuthError::AuthUrlUnavailable),
            None => Ok(None),
        }
    }

    /// Pure classification of a wizard failure (spec 011 US2): a generic
    /// transport error while the fixed callback port is held by another
    /// process and the daemon's own flow is stopped points at the port,
    /// not the network. rclone offers no alternative port.
    fn classify_oauth_failure(
        error: OAuthError,
        port_held: bool,
        flow_stopped: bool,
    ) -> OAuthError {
        if matches!(error, OAuthError::Transport) && port_held && flow_stopped {
            OAuthError::PortUnavailable
        } else {
            error
        }
    }

    fn oauth_port_held_by_other() -> bool {
        std::net::TcpStream::connect_timeout(
            &std::net::SocketAddr::from(([127, 0, 0, 1], 53682)),
            std::time::Duration::from_millis(200),
        )
        .is_ok()
    }

    fn oauth_failure(&self, error: OAuthError) -> OAuthError {
        let flow_stopped = matches!(self.oauth_status_url(), Ok(None));
        Self::classify_oauth_failure(error, Self::oauth_port_held_by_other(), flow_stopped)
    }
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

    #[test]
    fn json_percentage_covers_edges_without_casts() {
        assert_eq!(
            super::json_percentage(&serde_json::Value::from(0.0)),
            Some(0)
        );
        assert_eq!(
            super::json_percentage(&serde_json::Value::from(42.5)),
            Some(42)
        );
        assert_eq!(
            super::json_percentage(&serde_json::Value::from(100.0)),
            Some(100)
        );
        assert_eq!(
            super::json_percentage(&serde_json::Value::from(100.5)),
            None
        );
        assert_eq!(super::json_percentage(&serde_json::Value::from(-1.0)), None);
        assert_eq!(super::json_percentage(&serde_json::Value::Null), None);
    }

    #[test]
    fn job_id_from_group_keeps_only_canonical_positive_ids() {
        let group = |raw: &str| super::job_id_from_group(&serde_json::Value::from(raw));
        assert_eq!(group("job/42"), Some("42".to_owned()));
        assert_eq!(
            group("job/007"),
            Some("7".to_owned()),
            "leading zeros normalize to the canonical decimal id"
        );
        for rejected in [
            "job/", "job/0", "job/00", "job/1/2", "job/abc", "job/-1", "job/ 1", "mygroup", "job",
            "44",
        ] {
            assert_eq!(group(rejected), None, "{rejected} is not a stop id");
        }
        assert_eq!(
            super::job_id_from_group(&serde_json::Value::from(42)),
            None,
            "only string groups are parsed"
        );
    }

    #[test]
    fn expiring_link_requires_recorded_proof_before_any_rpc() {
        let client = super::HttpRcClient::new(
            rclone_domain::RcConfig::new(
                "http://127.0.0.1:1",
                rclone_domain::BindMode::AuthenticatedLoopback,
                true,
            ),
            "u",
            "p",
            super::RcContractConfig::Fork,
        );
        assert!(!client.expire_proven("gdrive:"));
        assert_eq!(
            client.operations_public_link_with_expire("gdrive:", "a.jpg", "168h"),
            Err(StatusError::Unavailable)
        );
        client.record_expire_proof("gdrive:", true);
        assert!(client.expire_proven("gdrive:"));
    }
}

#[cfg(test)]
mod wizard_tests {
    use std::collections::BTreeMap;

    use super::{valid_oauth_auth_url, wizard_answer, wizard_is_oauth_islocal_state};

    #[test]
    fn auth_url_must_be_the_rclone_loopback_origin() {
        assert!(valid_oauth_auth_url(
            "http://127.0.0.1:53682/auth?state=abc"
        ));
        assert!(!valid_oauth_auth_url("http://127.0.0.1:9999/auth"));
        assert!(!valid_oauth_auth_url("https://127.0.0.1:53682/auth"));
        assert!(!valid_oauth_auth_url("http://8.8.8.8:53682/auth"));
        assert!(!valid_oauth_auth_url("http://127.0.0.1:53682.evil/auth"));
    }

    #[test]
    fn islocal_state_takes_the_bare_answer() {
        assert!(wizard_is_oauth_islocal_state(
            "*oauth-islocal,teamdrive,oauth,"
        ));
        assert!(!wizard_is_oauth_islocal_state("client_id_warning"));
        let params = BTreeMap::new();
        assert_eq!(
            wizard_answer(
                "*oauth-islocal,teamdrive,oauth,",
                "config_is_local",
                &params
            ),
            Some("true".to_owned())
        );
    }

    #[test]
    fn ordinary_questions_take_json_map_answers() {
        let mut params = BTreeMap::new();
        params.insert("client_id".to_owned(), "my-id".to_owned());
        assert_eq!(
            wizard_answer("client_id_warning", "config_shared_client_id", &params),
            Some(r#"{"config_shared_client_id":"true"}"#.to_owned())
        );
        assert_eq!(
            wizard_answer("client_id_set", "client_id", &params),
            Some(r#"{"client_id":"my-id"}"#.to_owned())
        );
        assert_eq!(
            wizard_answer("client_secret_set", "client_secret", &params),
            Some(r#"{"client_secret":""}"#.to_owned())
        );
        assert_eq!(
            wizard_answer("some_state", "unknown_question", &params),
            None
        );
    }

    #[test]
    fn oauth_failure_is_classified_as_port_unavailable_only_on_a_foreign_stopped_port() {
        use super::HttpRcClient;
        use rclone_domain::OAuthError;

        assert_eq!(
            HttpRcClient::classify_oauth_failure(OAuthError::Transport, true, true),
            OAuthError::PortUnavailable
        );
        assert_eq!(
            HttpRcClient::classify_oauth_failure(OAuthError::Transport, true, false),
            OAuthError::Transport,
            "a running daemon webserver owns the port; it is not a foreign holder"
        );
        assert_eq!(
            HttpRcClient::classify_oauth_failure(OAuthError::Transport, false, true),
            OAuthError::Transport,
            "no holder on the port means the failure is not the port"
        );
        assert_eq!(
            HttpRcClient::classify_oauth_failure(OAuthError::NameExists, true, true),
            OAuthError::NameExists,
            "only generic transport failures are reclassified"
        );
    }
}
