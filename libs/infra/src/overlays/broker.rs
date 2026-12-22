//! Local broker between file-manager plugins and the rclone RC endpoint
//! (spec 005): a verb allow-list over a per-user Unix socket. Plugins send
//! only verbs and canonical paths; credentials never leave the app process,
//! and menu gating is answered from a capability cache, never from the
//! network at menu-build time.
//!
//! Threat model (same-UID, as ADR 0005 for the projection): another local
//! user is excluded by the owner-only runtime directory; a same-UID process
//! can still forge requests, so the service treats every caller as
//! untrusted-for-authority — verb allow-list, root containment, and no
//! credential material is ever returned.

use std::collections::HashMap;
#[cfg(unix)]
use std::io::{BufRead, BufReader, Write};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Component, Path, PathBuf};
#[cfg(unix)]
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
#[cfg(unix)]
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use rclone_domain::{
    CopyOutcome, ManagedPath, MenuActionItem, MenuVerb, MountEntry, OverlayActionBroker,
    OverlayActionError,
};

use crate::rc::HttpRcClient;
use crate::storage::PathValidator;

/// How long a cached backend capability stays authoritative for gating.
const CAPABILITY_TTL: Duration = Duration::from_secs(300);

/// How long a parked download-copy request stays confirmable in the app
/// (spec 006): the shell plugin parks the source selection, then leaves;
/// the destination is chosen app-side within this window.
const PENDING_COPY_TTL: Duration = Duration::from_secs(120);

/// A parked download-copy source selection awaiting an app-side destination.
#[derive(Debug)]
struct PendingCopy {
    source: PathBuf,
    requested_at: Instant,
}

/// Canonicalizes the deepest existing ancestor of a mount point and
/// re-appends the remaining components, mirroring how [`PathValidator`]
/// normalizes roots, so prefix stripping in `resolve` compares canonical
/// paths with canonical paths.
fn canonical_mount_point(mount_point: &Path) -> PathBuf {
    let mut missing: Vec<std::ffi::OsString> = Vec::new();
    let mut current = mount_point.to_path_buf();
    loop {
        if let Ok(mut canonical) = current.canonicalize() {
            // `missing` accumulated leaf-first; re-append root-first so the
            // nonexistent tail keeps its original order.
            for name in missing.iter().rev() {
                canonical.push(name);
            }
            return canonical;
        }
        match current.file_name() {
            Some(name) => {
                missing.push(name.to_os_string());
                if !current.pop() {
                    return mount_point.to_path_buf();
                }
            }
            None => return mount_point.to_path_buf(),
        }
    }
}

/// One fresh-or-expired capability snapshot for a single backend, with an
/// independent timestamp per field so priming one capability never extends
/// the freshness of another.
#[derive(Debug, Default)]
struct CapabilityEntry {
    public_link: Option<(bool, Instant)>,
    copy: Option<(bool, Instant)>,
}

/// Per-remote backend capability snapshot feeding menu gating.
///
/// Cold or expired entries read as unsupported: the menu never probes the
/// network to decide what to show.
#[derive(Debug)]
pub struct CapabilityCache {
    entries: Mutex<HashMap<String, CapabilityEntry>>,
    ttl: Duration,
}

impl Default for CapabilityCache {
    fn default() -> Self {
        Self::new()
    }
}

impl CapabilityCache {
    /// Builds an empty cache with the default TTL.
    #[must_use]
    pub fn new() -> Self {
        Self {
            entries: Mutex::new(HashMap::new()),
            ttl: CAPABILITY_TTL,
        }
    }

    fn fresh_value(
        &self,
        fs: &str,
        pick: impl Fn(&CapabilityEntry) -> Option<(bool, Instant)>,
    ) -> Option<bool> {
        let entries = self.entries.lock().ok()?;
        let (supported, fetched_at) = pick(entries.get(fs)?)?;
        (fetched_at.elapsed() < self.ttl).then_some(supported)
    }

    /// Returns the cached `PublicLink` support for `fs`, when fresh and
    /// true. A fresh `false` reads as `None` exactly as before this cache
    /// carried more than one field: menu gating only ever asked "supported
    /// or not", and execution re-probes live on a miss.
    #[must_use]
    pub fn public_link(&self, fs: &str) -> Option<bool> {
        self.fresh_value(fs, |entry| entry.public_link)
            .filter(|supported| *supported)
    }

    /// Records the `PublicLink` support reported for `fs` right now.
    pub fn put_public_link(&self, fs: &str, supported: bool) {
        if let Ok(mut entries) = self.entries.lock() {
            let entry = entries.entry(fs.to_owned()).or_default();
            entry.public_link = Some((supported, Instant::now()));
        }
    }

    /// Returns the cached server-side `Copy` support for `fs`, when fresh.
    /// This flag only signals server-side acceleration; a download-copy to
    /// a local destination always works by transfer, so menu gating uses
    /// [`Self::known`] rather than this flag.
    #[must_use]
    pub fn copy(&self, fs: &str) -> Option<bool> {
        self.fresh_value(fs, |entry| entry.copy)
    }

    /// Records the `Copy` support reported for `fs` right now.
    pub fn put_copy(&self, fs: &str, supported: bool) {
        if let Ok(mut entries) = self.entries.lock() {
            let entry = entries.entry(fs.to_owned()).or_default();
            entry.copy = Some((supported, Instant::now()));
        }
    }

    /// Reports whether any capability for `fs` was primed while fresh: the
    /// backend answered `fsinfo` recently, so endpoint-level actions (whose
    /// availability is a daemon property, e.g. copyfile) may be offered.
    #[must_use]
    pub fn known(&self, fs: &str) -> bool {
        let Ok(entries) = self.entries.lock() else {
            return false;
        };
        let Some(entry) = entries.get(fs) else {
            return false;
        };
        [entry.public_link, entry.copy]
            .iter()
            .flatten()
            .any(|(_, fetched_at)| fetched_at.elapsed() < self.ttl)
    }
}

/// App-side action service: resolves selections against the configured
/// mounts, gates verbs by cached backend capability and executes through
/// the validating RC client. Holds credentials only indirectly, inside the
/// [`HttpRcClient`]; nothing secret is exposed on its own surface.
/// Post-refresh hook invoked on the broker thread after a successful
/// `REFRESH` (the Tauri layer republishes the projection through it).
pub type RefreshHook = Arc<dyn Fn(&Path) + Send + Sync>;

pub struct RcOverlayActionService {
    client: Arc<HttpRcClient>,
    mounts: Vec<(PathBuf, String)>,
    validator: PathValidator,
    cache: CapabilityCache,
    refresh_hook: Option<RefreshHook>,
    pending_copy: Mutex<Option<PendingCopy>>,
}

impl std::fmt::Debug for RcOverlayActionService {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RcOverlayActionService")
            .field("mounts", &self.mounts)
            .field("refresh_hook", &self.refresh_hook.is_some())
            .field(
                "pending_copy",
                &self
                    .pending_copy
                    .lock()
                    .is_ok_and(|pending| pending.is_some()),
            )
            .finish_non_exhaustive()
    }
}

impl RcOverlayActionService {
    /// Builds the service for the given mounts. Longest mount point wins
    /// during resolution, so nested mounts stay unambiguous.
    #[must_use]
    pub fn new(client: Arc<HttpRcClient>, mounts: Vec<MountEntry>) -> Self {
        let mut mount_pairs: Vec<(PathBuf, String)> = mounts
            .into_iter()
            .filter(|mount| !mount.mount_point().is_empty())
            .map(|mount| {
                (
                    canonical_mount_point(Path::new(mount.mount_point())),
                    mount.fs().to_owned(),
                )
            })
            .collect();
        mount_pairs
            .sort_by_key(|(mount_point, _)| std::cmp::Reverse(mount_point.as_os_str().len()));
        let roots: Vec<PathBuf> = mount_pairs.iter().map(|(point, _)| point.clone()).collect();
        Self {
            client,
            mounts: mount_pairs,
            validator: PathValidator::new(&roots),
            cache: CapabilityCache::new(),
            refresh_hook: None,
            pending_copy: Mutex::new(None),
        }
    }

    /// Attaches the post-refresh hook invoked (on the broker thread) after
    /// every successful `REFRESH`: the Tauri layer uses it to re-query
    /// status and republish the projection with the shared generation
    /// allocator (spec 005, T006/T007). Hook failures cannot fail the
    /// action; by contract the hook itself swallows its own errors.
    #[must_use]
    pub fn with_refresh_hook(mut self, hook: RefreshHook) -> Self {
        self.refresh_hook = Some(hook);
        self
    }

    fn resolve(&self, path: &Path) -> Result<(String, String), OverlayActionError> {
        let validated = self
            .validator
            .validate(path)
            .map_err(|_| OverlayActionError::InvalidRequest)?;
        for (mount_point, fs) in &self.mounts {
            if let Ok(relative) = validated.strip_prefix(mount_point) {
                // Lossy on non-UTF8 names by design: such paths fail
                // closed downstream instead of reaching the backend mangled.
                let remote = relative.to_string_lossy().replace('\\', "/");
                return Ok((
                    fs.clone(),
                    if remote.is_empty() {
                        ".".to_owned()
                    } else {
                        remote
                    },
                ));
            }
        }
        Err(OverlayActionError::InvalidRequest)
    }

    /// Refreshes every distinct backend capability into the cache.
    ///
    /// Best-effort by design: failures leave the previous (or cold) entry in
    /// place, which gates actions off rather than guessing.
    pub fn prime_capabilities(&self) {
        let mut seen = std::collections::HashSet::new();
        for (_, fs) in &self.mounts {
            if seen.insert(fs.clone()) {
                self.prime_fs(fs);
            }
        }
    }

    fn prime_fs(&self, fs: &str) {
        if let Ok(supported) = self.client.operations_fsinfo_public_link(fs) {
            self.cache.put_public_link(fs, supported);
        }
        if let Ok(supported) = self.client.operations_fsinfo_feature(fs, "Copy") {
            self.cache.put_copy(fs, supported);
        }
    }

    /// Synchronous core of [`Self::menu_items_sync`]; see the port docs.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayActionError::InvalidRequest`] for an empty selection
    /// or any path escaping the mount roots.
    pub fn menu_items_sync(
        &self,
        paths: &[PathBuf],
    ) -> Result<Vec<MenuActionItem>, OverlayActionError> {
        if paths.is_empty() {
            return Err(OverlayActionError::InvalidRequest);
        }
        let mut public_link = true;
        let mut download_copy = paths.len() == 1;
        for path in paths {
            let (fs, remote) = self.resolve(path)?;
            // Execution rejects mount roots for PUBLICLINK; the menu must
            // not advertise what execution would refuse.
            public_link &= remote != "." && self.cache.public_link(&fs).unwrap_or(false);
            // Copy is a single-file action gated on the backend being
            // known from cache (endpoint-level availability); the
            // server-side `Copy` flag alone never gates it, since copyfile
            // always works by transfer.
            download_copy &= remote != "." && self.cache.known(&fs) && path.is_file();
        }
        Ok(vec![
            MenuActionItem::new(MenuVerb::Refresh, true),
            MenuActionItem::new(MenuVerb::PublicLink, public_link),
            MenuActionItem::new(MenuVerb::DownloadCopy, download_copy),
        ])
    }

    /// Synchronous core of [`Self::refresh_sync`]; see the port docs.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayActionError`] when the path escapes the roots or the
    /// backend refresh fails.
    pub fn refresh_sync(&self, path: &Path) -> Result<(), OverlayActionError> {
        let (fs, remote) = self.resolve(path)?;
        let dir = Path::new(&remote)
            .parent()
            .map(|parent| parent.to_string_lossy().replace('\\', "/"))
            .filter(|parent| !parent.is_empty())
            .unwrap_or_else(|| ".".to_owned());
        self.client
            .vfs_refresh(&fs, &dir)
            .map_err(|_| OverlayActionError::Unavailable)?;
        // The refresh action is one of the cache-refresh triggers (with
        // broker startup and TTL expiry on next access); menu building
        // itself never probes.
        self.prime_fs(&fs);
        if let Some(hook) = &self.refresh_hook {
            hook(path);
        }
        Ok(())
    }

    /// Synchronous core of [`Self::public_link_sync`]; see the port docs.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayActionError::Unsupported`] when the backend does not
    /// advertise `PublicLink`, [`OverlayActionError::InvalidRequest`] when
    /// the path escapes the roots or names a mount root, and
    /// [`OverlayActionError::Unavailable`] when the backend call fails.
    pub fn public_link_sync(&self, path: &Path) -> Result<String, OverlayActionError> {
        let (fs, remote) = self.resolve(path)?;
        if remote == "." {
            return Err(OverlayActionError::InvalidRequest);
        }
        if self.cache.public_link(&fs) == Some(false) {
            return Err(OverlayActionError::Unsupported);
        }
        let supported = self
            .client
            .operations_fsinfo_public_link(&fs)
            .map_err(|_| OverlayActionError::Unavailable)?;
        self.cache.put_public_link(&fs, supported);
        if !supported {
            return Err(OverlayActionError::Unsupported);
        }
        self.client
            .operations_public_link(&fs, &remote)
            .map_err(|_| OverlayActionError::Unavailable)
    }

    /// Validates an app-chosen copy destination: it must be absolute and
    /// must not lie under any configured mount root (copying back into the
    /// mount would loop source and destination into each other).
    fn validate_destination(&self, destination: &Path) -> Result<PathBuf, OverlayActionError> {
        if !destination.is_absolute()
            || destination
                .components()
                .any(|component| matches!(component, Component::ParentDir))
        {
            return Err(OverlayActionError::InvalidRequest);
        }
        let canonical = canonical_mount_point(destination);
        if self
            .mounts
            .iter()
            .any(|(root, _)| canonical == *root || canonical.starts_with(root))
        {
            return Err(OverlayActionError::InvalidRequest);
        }
        Ok(canonical)
    }

    /// Synchronous core of [`Self::download_copy_sync`]; see the port docs.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayActionError::InvalidRequest`] when the source
    /// escapes the roots, names a mount root, or the destination is
    /// relative or under a mount root; [`OverlayActionError::Unavailable`]
    /// when the backend copy fails.
    pub fn download_copy_sync(
        &self,
        path: &Path,
        destination: &Path,
        allow_overwrite: bool,
    ) -> Result<CopyOutcome, OverlayActionError> {
        let (fs, remote) = self.resolve(path)?;
        if remote == "." || !path.is_file() {
            return Err(OverlayActionError::InvalidRequest);
        }
        let destination = self.validate_destination(destination)?;
        if destination.exists() && !allow_overwrite {
            return Err(OverlayActionError::OverwriteConfirmationRequired);
        }
        let dst_remote = destination.to_string_lossy().replace('\\', "/");
        self.client
            .operations_copy_file(&fs, &remote, "/", &dst_remote)
            .map_err(|_| OverlayActionError::Unavailable)
    }

    /// Parks a download-copy source selection for app-side destination
    /// picking (spec 006): the plugin sends only the source path, the
    /// destination is chosen later inside the app via
    /// [`Self::confirm_download_copy`]. A new request replaces any parked
    /// one (single slot).
    ///
    /// # Errors
    ///
    /// Returns [`OverlayActionError::InvalidRequest`] when the path escapes
    /// the roots or names a mount root.
    pub fn request_download_copy(&self, path: &Path) -> Result<(), OverlayActionError> {
        let (_fs, remote) = self.resolve(path)?;
        if remote == "." || !path.is_file() {
            return Err(OverlayActionError::InvalidRequest);
        }
        let mut slot = self
            .pending_copy
            .lock()
            .map_err(|_| OverlayActionError::Unavailable)?;
        *slot = Some(PendingCopy {
            source: path.to_path_buf(),
            requested_at: Instant::now(),
        });
        Ok(())
    }

    /// Returns the parked download-copy source while it is fresh.
    #[must_use]
    pub fn pending_download(&self) -> Option<PathBuf> {
        let mut slot = self.pending_copy.lock().ok()?;
        let expired = slot
            .as_ref()
            .is_some_and(|pending| pending.requested_at.elapsed() > PENDING_COPY_TTL);
        if expired {
            *slot = None;
            return None;
        }
        slot.as_ref().map(|pending| pending.source.clone())
    }

    /// Discards any parked download-copy request.
    pub fn cancel_download_copy(&self) {
        if let Ok(mut slot) = self.pending_copy.lock() {
            *slot = None;
        }
    }

    /// Executes the parked download-copy against an app-chosen destination.
    /// The destination is validated before the parked request is consumed,
    /// so an invalid destination leaves the request confirmable.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayActionError::InvalidRequest`] when no fresh request
    /// is parked or the destination fails validation;
    /// [`OverlayActionError::Unavailable`] when the backend copy fails.
    pub fn confirm_download_copy(
        &self,
        destination: &Path,
        allow_overwrite: bool,
    ) -> Result<CopyOutcome, OverlayActionError> {
        let destination = self.validate_destination(destination)?;
        if destination.exists() && !allow_overwrite {
            return Err(OverlayActionError::OverwriteConfirmationRequired);
        }
        let pending = {
            let mut slot = self
                .pending_copy
                .lock()
                .map_err(|_| OverlayActionError::Unavailable)?;
            let current = slot.take();
            match current {
                Some(pending) if pending.requested_at.elapsed() <= PENDING_COPY_TTL => {
                    Some(pending)
                }
                _ => None,
            }
        };
        let pending = pending.ok_or(OverlayActionError::InvalidRequest)?;
        self.download_copy_sync(&pending.source, &destination, allow_overwrite)
    }
}

impl OverlayActionBroker for RcOverlayActionService {
    async fn menu_items(
        &self,
        paths: &[ManagedPath],
    ) -> Result<Vec<MenuActionItem>, OverlayActionError> {
        std::future::ready(()).await;
        let buffers: Vec<PathBuf> = paths
            .iter()
            .map(|path| path.as_path().to_path_buf())
            .collect();
        self.menu_items_sync(&buffers)
    }

    async fn refresh(&self, path: &ManagedPath) -> Result<(), OverlayActionError> {
        std::future::ready(()).await;
        self.refresh_sync(path.as_path())
    }

    async fn public_link(&self, path: &ManagedPath) -> Result<String, OverlayActionError> {
        std::future::ready(()).await;
        self.public_link_sync(path.as_path())
    }

    async fn download_copy(
        &self,
        path: &ManagedPath,
        destination: &ManagedPath,
        allow_overwrite: bool,
    ) -> Result<CopyOutcome, OverlayActionError> {
        std::future::ready(()).await;
        self.download_copy_sync(path.as_path(), destination.as_path(), allow_overwrite)
    }
}

/// Answers one broker protocol line against `service`.
///
/// Protocol (tab-separated, one response line per reply line):
/// `MENU_ITEMS\t<path>...`, `REFRESH\t<path>`, `PUBLICLINK\t<path>`,
/// `DOWNLOAD_COPY\t<path>` →
/// `ITEM\t<verb>\t<enabled|disabled>`, `OK`, `OK\t<url>`,
/// `PICKER_REQUIRED`, or
/// `ERR\t<invalid|unsupported|unavailable>` with fixed, secret-free tokens.
/// `DOWNLOAD_COPY` only parks the source selection (the destination is
/// chosen inside the app, never sent by the plugin) and answers
/// `PICKER_REQUIRED` immediately; execution happens app-side via
/// [`RcOverlayActionService::confirm_download_copy`].
#[must_use]
pub fn dispatch_line(service: &RcOverlayActionService, line: &str) -> String {
    let mut fields = line.split('\t');
    let verb = fields.next().unwrap_or_default();
    let paths: Vec<PathBuf> = fields
        .filter(|field| !field.is_empty())
        .map(PathBuf::from)
        .collect();
    match verb {
        "MENU_ITEMS" => match service.menu_items_sync(&paths) {
            Ok(items) => items
                .iter()
                .map(|item| {
                    let state = if item.enabled() {
                        "enabled"
                    } else {
                        "disabled"
                    };
                    format!("ITEM\t{}\t{state}", item.verb().as_str())
                })
                .collect::<Vec<_>>()
                .join("\n"),
            Err(error) => error_line(&error),
        },
        "REFRESH" if paths.len() == 1 => match service.refresh_sync(&paths[0]) {
            Ok(()) => "OK".to_owned(),
            Err(error) => error_line(&error),
        },
        "PUBLICLINK" if paths.len() == 1 => match service.public_link_sync(&paths[0]) {
            Ok(url) => format!("OK\t{url}"),
            Err(error) => error_line(&error),
        },
        "DOWNLOAD_COPY" if paths.len() == 1 => match service.request_download_copy(&paths[0]) {
            Ok(()) => "PICKER_REQUIRED".to_owned(),
            Err(error) => error_line(&error),
        },
        _ => "ERR\tinvalid".to_owned(),
    }
}

fn error_line(error: &OverlayActionError) -> String {
    let token = match error {
        OverlayActionError::InvalidRequest => "invalid",
        OverlayActionError::Unsupported => "unsupported",
        OverlayActionError::Unavailable => "unavailable",
        OverlayActionError::OverwriteConfirmationRequired => "overwrite_required",
    };
    format!("ERR\t{token}")
}

/// Socket path of the broker under a per-user runtime directory.
#[must_use]
pub fn broker_socket_path(runtime_dir: &Path) -> PathBuf {
    runtime_dir
        .join("rclone-desktop-integration")
        .join("broker.sock")
}

/// Creates `dir` (and parents) with owner-only `0700` permissions: the
/// runtime directory holding the socket must not be group/world usable.
///
/// # Errors
///
/// Returns [`OverlayActionError::Unavailable`] when the directory cannot be
/// created or its permissions cannot be tightened.
#[cfg(unix)]
pub fn ensure_runtime_dir(dir: &Path) -> Result<(), OverlayActionError> {
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)
        .map_err(|_| OverlayActionError::Unavailable)?;
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))
        .map_err(|_| OverlayActionError::Unavailable)
}

/// Non-Unix platforms have no Unix socket: the broker is unavailable there.
#[cfg(not(unix))]
pub fn ensure_runtime_dir(dir: &Path) -> Result<(), OverlayActionError> {
    let _ = dir;
    Err(OverlayActionError::Unavailable)
}

/// Running broker listener. Dropping or stopping it closes the socket and
/// removes the socket file; the listener thread never outlives the handle.
#[cfg(unix)]
#[derive(Debug)]
pub struct BrokerServer {
    socket_path: PathBuf,
    socket_inode: u64,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

#[cfg(unix)]
impl BrokerServer {
    /// Binds the broker socket at `socket_path` and serves on a background
    /// thread until [`Self::stop`] or drop.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayActionError::Unavailable`] when the runtime
    /// directory or the socket cannot be set up.
    pub fn serve(
        socket_path: PathBuf,
        service: Arc<RcOverlayActionService>,
    ) -> Result<Self, OverlayActionError> {
        if let Some(parent) = socket_path.parent() {
            ensure_runtime_dir(parent)?;
        }
        if UnixStream::connect(&socket_path).is_ok() {
            // A live broker owns this path; never steal it from a peer.
            return Err(OverlayActionError::Unavailable);
        }
        let _ = std::fs::remove_file(&socket_path);
        let listener =
            UnixListener::bind(&socket_path).map_err(|_| OverlayActionError::Unavailable)?;
        let socket_inode = std::fs::metadata(&socket_path).map_or(0, |meta| {
            use std::os::unix::fs::MetadataExt;
            meta.ino()
        });
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop);
        let handle = std::thread::spawn(move || {
            service.prime_capabilities();
            for stream in listener.incoming() {
                if thread_stop.load(Ordering::SeqCst) {
                    break;
                }
                let Ok(mut stream) = stream else { continue };
                let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                let mut reader = BufReader::new(&stream);
                let mut line = String::new();
                // Bounded read: a silent or flooding same-UID client must
                // not wedge the single serving thread (or shutdown joins).
                if std::io::Read::take(&mut reader, 64 * 1024)
                    .read_line(&mut line)
                    .is_err()
                {
                    continue;
                }
                let response = dispatch_line(&service, line.trim_end_matches(['\r', '\n']));
                let _ = stream.write_all(response.as_bytes());
                let _ = stream.write_all(b"\n");
                let _ = stream.flush();
            }
        });
        Ok(Self {
            socket_path,
            socket_inode,
            stop,
            handle: Some(handle),
        })
    }

    /// Socket path this server is listening on.
    #[must_use]
    pub fn socket_path(&self) -> &Path {
        &self.socket_path
    }

    /// Stops the listener thread and removes the socket file.
    pub fn stop(mut self) {
        self.stop_inner();
    }

    fn stop_inner(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = UnixStream::connect(&self.socket_path);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
        // Remove only our own socket inode: if a peer replaced the path,
        // deleting it would break the live owner.
        let current_inode = std::fs::metadata(&self.socket_path).map_or(0, |meta| {
            use std::os::unix::fs::MetadataExt;
            meta.ino()
        });
        if current_inode == self.socket_inode && self.socket_inode != 0 {
            let _ = std::fs::remove_file(&self.socket_path);
        }
    }
}

#[cfg(unix)]
impl Drop for BrokerServer {
    fn drop(&mut self) {
        self.stop_inner();
    }
}

/// Non-Unix stub: keeps the call sites compiling while the Unix socket
/// broker is unavailable on the platform.
#[cfg(not(unix))]
#[derive(Debug)]
pub struct BrokerServer {
    socket_path: PathBuf,
}

#[cfg(not(unix))]
impl BrokerServer {
    /// Always unavailable: the broker speaks over a Unix socket.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayActionError::Unavailable`] on non-Unix platforms.
    pub fn serve(
        socket_path: PathBuf,
        service: Arc<RcOverlayActionService>,
    ) -> Result<Self, OverlayActionError> {
        let _ = service;
        let _ = socket_path;
        Err(OverlayActionError::Unavailable)
    }

    /// Socket path this server would listen on.
    #[must_use]
    pub fn socket_path(&self) -> &Path {
        &self.socket_path
    }

    /// No listener exists to stop on non-Unix platforms.
    pub fn stop(self) {}
}

// The broker is a Unix-socket service over Unix paths; its tests are
// Unix-only by design (the non-Unix stub reports Unavailable).
#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::RcContractConfig;
    use rclone_domain::{BindMode, RcConfig};

    fn service_with_mount(mount_root: &Path) -> RcOverlayActionService {
        let config = RcConfig::new("http://127.0.0.1:1", BindMode::AuthenticatedLoopback, true);
        let client = Arc::new(HttpRcClient::new(config, "u", "p", RcContractConfig::Fork));
        let mount = MountEntry::new("memory:", mount_root.to_string_lossy());
        RcOverlayActionService::new(client, vec![mount])
    }

    #[test]
    fn cold_cache_disables_public_link_but_enables_refresh() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("a.txt");
        std::fs::write(&file, b"x").expect("seed file");
        let service = service_with_mount(dir.path());

        let items = service.menu_items_sync(&[file]).expect("menu items");
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].verb(), MenuVerb::Refresh);
        assert!(items[0].enabled());
        assert_eq!(items[1].verb(), MenuVerb::PublicLink);
        assert!(!items[1].enabled(), "cold cache must gate the action off");
        assert_eq!(items[2].verb(), MenuVerb::DownloadCopy);
        assert!(!items[2].enabled(), "cold cache must gate copying off too");
    }

    #[test]
    fn primed_cache_enables_public_link() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("a.txt");
        std::fs::write(&file, b"x").expect("seed file");
        let service = service_with_mount(dir.path());
        service.cache.put_public_link("memory:", true);

        let items = service.menu_items_sync(&[file]).expect("menu items");
        assert!(items[1].enabled());
        assert_eq!(items[2].verb(), MenuVerb::DownloadCopy);
        assert!(
            items[2].enabled(),
            "primed backend enables single-file copy"
        );
    }

    #[test]
    fn outside_root_and_empty_selection_are_invalid() {
        let dir = tempfile::tempdir().expect("tempdir");
        let outside = tempfile::tempdir().expect("outside tempdir");
        let service = service_with_mount(dir.path());

        assert_eq!(
            service.menu_items_sync(&[outside.path().join("x")]),
            Err(OverlayActionError::InvalidRequest)
        );
        assert_eq!(
            service.menu_items_sync(&[]),
            Err(OverlayActionError::InvalidRequest)
        );
        assert_eq!(
            service.public_link_sync(dir.path()),
            Err(OverlayActionError::InvalidRequest)
        );
    }

    #[test]
    fn dispatch_rejects_unknown_verbs_and_bad_arity() {
        let dir = tempfile::tempdir().expect("tempdir");
        let service = service_with_mount(dir.path());
        assert_eq!(dispatch_line(&service, "NUKE\t/x"), "ERR\tinvalid");
        assert_eq!(dispatch_line(&service, "REFRESH"), "ERR\tinvalid");
        assert_eq!(dispatch_line(&service, "MENU_ITEMS"), "ERR\tinvalid");
    }

    #[test]
    fn public_link_without_backend_is_unavailable_not_unsupported() {
        // The fake endpoint is unreachable, so the live fsinfo probe fails
        // closed as Unavailable instead of pretending support.
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("a.txt");
        std::fs::write(&file, b"x").expect("seed file");
        let service = service_with_mount(dir.path());
        assert_eq!(
            service.public_link_sync(&file),
            Err(OverlayActionError::Unavailable)
        );
    }

    #[cfg(unix)]
    #[test]
    fn socket_server_answers_and_cleans_up() {
        // Keep the runtime path short: `sun_path` is capped at ~104 bytes on
        // macOS, and the default tempdir under /var/folders already eats most
        // of that budget.
        let dir = tempfile::Builder::new()
            .prefix("rdi-broker")
            .tempdir_in("/tmp")
            .expect("tempdir");
        let file = dir.path().join("a.txt");
        std::fs::write(&file, b"x").expect("seed file");
        let runtime = dir.path().join("runtime");
        let socket = broker_socket_path(&runtime);
        let service = Arc::new(service_with_mount(dir.path()));
        let server = BrokerServer::serve(socket.clone(), service).expect("broker serves");
        assert!(socket.exists());

        let mode = std::fs::metadata(socket.parent().expect("parent"))
            .expect("runtime dir metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o700);

        let mut stream = UnixStream::connect(&socket).expect("connect broker");
        writeln!(stream, "MENU_ITEMS\t{}", file.display()).expect("write request");
        stream.flush().expect("flush request");
        let mut reader = BufReader::new(stream);
        let mut first = String::new();
        reader.read_line(&mut first).expect("read first reply");
        assert_eq!(first.trim_end(), "ITEM\tREFRESH\tenabled");

        server.stop();
        assert!(!socket.exists(), "socket file removed on stop");
    }

    #[cfg(unix)]
    #[test]
    fn overlong_socket_path_fails_closed() {
        let dir = tempfile::tempdir().expect("tempdir");
        // A path beyond `sun_path` never binds: the broker must report
        // Unavailable instead of panicking or serving elsewhere.
        let runtime = dir.path().join("x".repeat(120));
        let socket = broker_socket_path(&runtime);
        let service = Arc::new(service_with_mount(dir.path()));
        assert_eq!(
            BrokerServer::serve(socket, service).err(),
            Some(OverlayActionError::Unavailable)
        );
    }

    fn http_response(body: &str) -> Vec<u8> {
        format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .into_bytes()
    }

    /// Serves `responses` in order on one loopback listener and returns the
    /// captured request bytes per accepted connection.
    fn fake_rc_server(responses: Vec<Vec<u8>>) -> (String, std::thread::JoinHandle<Vec<Vec<u8>>>) {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind loopback");
        let address = listener.local_addr().expect("local address");
        let handle = std::thread::spawn(move || {
            let mut captured = Vec::new();
            for response in responses {
                let (mut stream, _) = listener.accept().expect("accept rc request");
                stream
                    .set_read_timeout(Some(Duration::from_secs(2)))
                    .expect("read timeout");
                let mut request = Vec::new();
                let mut buffer = [0u8; 1024];
                loop {
                    match stream.read(&mut buffer) {
                        Ok(0) | Err(_) => break,
                        Ok(read) => {
                            request.extend_from_slice(&buffer[..read]);
                            let text = String::from_utf8_lossy(&request);
                            if text.contains("\r\n\r\n") && request.len() > 64 {
                                // Headers plus a small JSON body always
                                // arrive together from our client, which
                                // writes the whole request before reading.
                                break;
                            }
                        }
                    }
                }
                captured.push(request);
                stream.write_all(&response).expect("write response");
            }
            captured
        });
        (format!("http://{address}"), handle)
    }

    fn service_with_endpoint(mount_root: &Path, endpoint: String) -> RcOverlayActionService {
        let config = RcConfig::new(endpoint, BindMode::AuthenticatedLoopback, true);
        let client = Arc::new(HttpRcClient::new(config, "u", "p", RcContractConfig::Fork));
        let mount = MountEntry::new("memory:", mount_root.to_string_lossy());
        RcOverlayActionService::new(client, vec![mount])
    }

    #[test]
    fn refresh_ok_derives_parent_dir() {
        let dir = tempfile::tempdir().expect("tempdir");
        let sub = dir.path().join("sub");
        std::fs::create_dir(&sub).expect("subdir");
        let file = sub.join("a.txt");
        std::fs::write(&file, b"x").expect("seed file");
        let (endpoint, server) = fake_rc_server(vec![http_response("{}")]);
        let service = service_with_endpoint(dir.path(), endpoint);

        service.refresh_sync(&file).expect("refresh succeeds");
        let captured = server.join().expect("server thread");
        let request = String::from_utf8_lossy(&captured[0]);
        assert!(request.contains("\"dir\":\"sub\""), "{request}");
    }

    #[test]
    fn public_link_ok_primes_cache_and_returns_url() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("a.txt");
        std::fs::write(&file, b"x").expect("seed file");
        let (endpoint, server) = fake_rc_server(vec![
            http_response(r#"{"features":{"PublicLink":true}}"#),
            http_response(r#"{"url":"https://example.invalid/x"}"#),
        ]);
        let service = service_with_endpoint(dir.path(), endpoint);

        let url = service
            .public_link_sync(&file)
            .expect("public link succeeds");
        assert_eq!(url, "https://example.invalid/x");
        assert_eq!(service.cache.public_link("memory:"), Some(true));
        let captured = server.join().expect("server thread");
        assert_eq!(captured.len(), 2);
    }

    #[test]
    fn public_link_unsupported_when_backend_lacks_feature() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("a.txt");
        std::fs::write(&file, b"x").expect("seed file");
        let (endpoint, server) =
            fake_rc_server(vec![http_response(r#"{"features":{"About":true}}"#)]);
        let service = service_with_endpoint(dir.path(), endpoint);

        assert_eq!(
            service.public_link_sync(&file),
            Err(OverlayActionError::Unsupported)
        );
        server.join().expect("server thread");
    }

    #[test]
    fn cache_ttl_expiry_reads_as_cold() {
        let cache = CapabilityCache {
            entries: Mutex::new(HashMap::new()),
            ttl: Duration::ZERO,
        };
        cache.put_public_link("memory:", true);
        assert_eq!(cache.public_link("memory:"), None);
    }

    #[test]
    fn multi_mount_public_link_requires_every_mount_supported() {
        let dir_a = tempfile::tempdir().expect("tempdir a");
        let dir_b = tempfile::tempdir().expect("tempdir b");
        let file_a = dir_a.path().join("a.txt");
        let file_b = dir_b.path().join("b.txt");
        std::fs::write(&file_a, b"x").expect("seed a");
        std::fs::write(&file_b, b"x").expect("seed b");
        let config = RcConfig::new("http://127.0.0.1:1", BindMode::AuthenticatedLoopback, true);
        let client = Arc::new(HttpRcClient::new(config, "u", "p", RcContractConfig::Fork));
        let service = RcOverlayActionService::new(
            client,
            vec![
                MountEntry::new("memory:", dir_a.path().to_string_lossy()),
                MountEntry::new("local:", dir_b.path().to_string_lossy()),
            ],
        );
        service.cache.put_public_link("memory:", true);

        let items = service
            .menu_items_sync(&[file_a.clone(), file_b])
            .expect("menu items");
        assert!(!items[1].enabled(), "one cold mount disables the action");
        let _ = file_a;
    }

    #[test]
    fn download_copy_confirm_copies_to_local_destination() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("a.txt");
        std::fs::write(&file, b"x").expect("seed file");
        let outside = tempfile::tempdir().expect("outside tempdir");
        let destination = outside.path().join("copy.txt");
        let (endpoint, server) = fake_rc_server(vec![http_response(r#"{"jobid":9}"#)]);
        let service = service_with_endpoint(dir.path(), endpoint);

        service.request_download_copy(&file).expect("request parks");
        assert_eq!(service.pending_download(), Some(file.clone()));

        let outcome = service
            .confirm_download_copy(&destination, false)
            .expect("confirm copies");
        assert_eq!(outcome.job_id(), Some("9"));
        assert_eq!(
            service.pending_download(),
            None,
            "confirm consumes the request"
        );

        let captured = server.join().expect("server thread");
        let request = String::from_utf8_lossy(&captured[0]);
        assert!(request.contains("POST /operations/copyfile"), "{request}");
        assert!(request.contains("\"dstFs\":\"/\""), "{request}");
        assert!(request.contains("\"srcRemote\":\"a.txt\""), "{request}");
        assert!(request.contains("copy.txt"), "{request}");
    }

    #[test]
    fn download_copy_rejects_root_bad_destination_and_missing_pending() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("a.txt");
        std::fs::write(&file, b"x").expect("seed file");
        let outside = tempfile::tempdir().expect("outside tempdir");
        let service = service_with_mount(dir.path());

        assert_eq!(
            service.request_download_copy(dir.path()),
            Err(OverlayActionError::InvalidRequest),
            "mount root itself is not copyable"
        );
        assert_eq!(
            service.confirm_download_copy(&outside.path().join("copy.txt"), false),
            Err(OverlayActionError::InvalidRequest),
            "confirm without a parked request is invalid"
        );

        service.request_download_copy(&file).expect("request parks");
        assert_eq!(
            service.confirm_download_copy(&dir.path().join("inside.txt"), false),
            Err(OverlayActionError::InvalidRequest),
            "destination under a mount root is rejected before any RPC"
        );
        assert_eq!(
            service.pending_download(),
            Some(file.clone()),
            "invalid destination keeps the request confirmable"
        );
        assert_eq!(
            service.confirm_download_copy(Path::new("relative.txt"), false),
            Err(OverlayActionError::InvalidRequest),
            "relative destination is rejected"
        );

        service.cancel_download_copy();
        assert_eq!(service.pending_download(), None);
        assert_eq!(
            service.confirm_download_copy(&outside.path().join("copy.txt"), false),
            Err(OverlayActionError::InvalidRequest),
        );
    }

    #[test]
    fn dispatch_download_copy_parks_pending_and_rejects_bad_arity() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("a.txt");
        std::fs::write(&file, b"x").expect("seed file");
        let service = service_with_mount(dir.path());

        let line = format!("DOWNLOAD_COPY\t{}", file.display());
        assert_eq!(dispatch_line(&service, &line), "PICKER_REQUIRED");
        assert_eq!(service.pending_download(), Some(file.clone()));

        let two = format!("DOWNLOAD_COPY\t{}\t{}", file.display(), file.display());
        assert_eq!(dispatch_line(&service, &two), "ERR\tinvalid");
        let root_line = format!("DOWNLOAD_COPY\t{}", dir.path().display());
        assert_eq!(dispatch_line(&service, &root_line), "ERR\tinvalid");
    }

    #[test]
    fn download_copy_confirm_preserves_deep_nonexistent_destination_order() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("a.txt");
        std::fs::write(&file, b"x").expect("seed file");
        let outside = tempfile::tempdir().expect("outside tempdir");
        let destination = outside.path().join("a/b/copy.txt");
        let (endpoint, server) = fake_rc_server(vec![http_response(r#"{"jobid":9}"#)]);
        let service = service_with_endpoint(dir.path(), endpoint);

        service.request_download_copy(&file).expect("request parks");
        let outcome = service
            .confirm_download_copy(&destination, false)
            .expect("confirm copies");
        assert_eq!(outcome.job_id(), Some("9"));

        let captured = server.join().expect("server thread");
        let request = String::from_utf8_lossy(&captured[0]);
        assert!(request.contains("a/b/copy.txt"), "{request}");
        assert!(
            !request.contains("copy.txt/b/a"),
            "nonexistent tail must keep its order: {request}"
        );
    }

    #[test]
    fn download_copy_rejects_parent_dir_destination_and_preserves_pending() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("a.txt");
        std::fs::write(&file, b"x").expect("seed file");
        let outside = tempfile::tempdir().expect("outside tempdir");
        let service = service_with_mount(dir.path());

        service.request_download_copy(&file).expect("request parks");
        let escaping = outside.path().join("sub/../copy.txt");
        assert_eq!(
            service.confirm_download_copy(&escaping, false),
            Err(OverlayActionError::InvalidRequest)
        );
        assert_eq!(
            service.pending_download(),
            Some(file),
            "rejected destination keeps the request confirmable"
        );
    }

    #[test]
    fn cache_public_link_fresh_false_reads_as_none() {
        let cache = CapabilityCache::new();
        cache.put_public_link("memory:", false);
        assert_eq!(
            cache.public_link("memory:"),
            None,
            "fresh false keeps the shipped semantics: menu reads unsupported, execution re-probes"
        );
        assert!(
            cache.known("memory:"),
            "a primed false still proves the backend answered"
        );
        cache.put_public_link("memory:", true);
        assert_eq!(cache.public_link("memory:"), Some(true));
    }

    #[test]
    fn download_copy_existing_destination_requires_overwrite_confirmation() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("a.txt");
        std::fs::write(&file, b"x").expect("seed file");
        let outside = tempfile::tempdir().expect("outside tempdir");
        let destination = outside.path().join("copy.txt");
        std::fs::write(&destination, b"old").expect("seed destination");
        let (endpoint, server) = fake_rc_server(vec![http_response(r#"{"jobid":5}"#)]);
        let service = service_with_endpoint(dir.path(), endpoint);

        service.request_download_copy(&file).expect("request parks");
        assert_eq!(
            service.confirm_download_copy(&destination, false),
            Err(OverlayActionError::OverwriteConfirmationRequired)
        );
        assert_eq!(
            service.pending_download(),
            Some(file.clone()),
            "refused overwrite keeps the request confirmable"
        );

        let outcome = service
            .confirm_download_copy(&destination, true)
            .expect("explicit overwrite copies");
        assert_eq!(outcome.job_id(), Some("5"));
        let captured = server.join().expect("server thread");
        let request = String::from_utf8_lossy(&captured[0]);
        assert!(request.contains("POST /operations/copyfile"), "{request}");
    }

    #[test]
    fn menu_items_never_calls_rc() {
        // SC-002 (spec 006): menu construction reads only the capability
        // cache. The client points at a real loopback listener, and any
        // connection attempted during the synchronous menu build would be
        // sitting in the accept backlog afterwards -- deterministic,
        // thread-free counting.
        use std::io;
        use std::net::TcpListener;

        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("a.txt");
        std::fs::write(&file, b"x").expect("seed file");

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind RC listener");
        listener
            .set_nonblocking(true)
            .expect("nonblocking listener");
        let address = listener.local_addr().expect("local address");
        let config = RcConfig::new(
            format!("http://{address}"),
            BindMode::AuthenticatedLoopback,
            true,
        );
        let client = Arc::new(HttpRcClient::new(config, "u", "p", RcContractConfig::Fork));
        let mount = MountEntry::new("memory:", dir.path().to_string_lossy());
        let service = RcOverlayActionService::new(client.clone(), vec![mount]);
        service.cache.put_public_link("memory:", true);
        service.cache.put_copy("memory:", true);

        let items = service
            .menu_items_sync(std::slice::from_ref(&file))
            .expect("menu items from primed cache");
        assert!(
            items.iter().all(MenuActionItem::enabled),
            "primed cache enables all"
        );

        // The cold-cache path is the natural regression ("probe on miss"):
        // a second, unprimed service over the same listener must also
        // build its menu without touching RC (gated off, never probed).
        let cold_mount = MountEntry::new("memory:", dir.path().to_string_lossy());
        let cold_service = RcOverlayActionService::new(client.clone(), vec![cold_mount]);
        let cold_items = cold_service
            .menu_items_sync(std::slice::from_ref(&file))
            .expect("menu items from cold cache");
        assert!(
            cold_items.iter().filter(|item| item.enabled()).count() == 1,
            "cold cache enables only refresh: {cold_items:?}"
        );

        let mut connections = 0_usize;
        loop {
            match listener.accept() {
                Ok(_) => connections += 1,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) => panic!("accept failed: {error}"),
            }
        }
        assert_eq!(connections, 0, "menu construction must make zero RC calls");
    }

    #[test]
    fn download_copy_menu_gating_covers_multi_root_and_directory() {
        let dir = tempfile::tempdir().expect("tempdir");
        let sub = dir.path().join("sub");
        std::fs::create_dir(&sub).expect("subdir");
        let file = dir.path().join("a.txt");
        std::fs::write(&file, b"x").expect("seed file");
        let service = service_with_mount(dir.path());
        service.cache.put_copy("memory:", true);

        let single = service
            .menu_items_sync(std::slice::from_ref(&file))
            .expect("menu items");
        assert!(single[2].enabled(), "single primed file enables copy");

        let both = vec![file.clone(), file.clone()];
        let multi = service.menu_items_sync(&both).expect("menu items");
        assert!(
            !multi[2].enabled(),
            "multi-selection disables single-file copy"
        );

        let root = service
            .menu_items_sync(&[dir.path().to_path_buf()])
            .expect("menu items");
        assert!(!root[2].enabled(), "mount root disables copy");

        let subdir = service
            .menu_items_sync(std::slice::from_ref(&sub))
            .expect("menu items");
        assert!(!subdir[2].enabled(), "directory disables copy");

        assert_eq!(
            service.request_download_copy(&sub),
            Err(OverlayActionError::InvalidRequest),
            "parking a directory is refused before any picker"
        );
        assert_eq!(
            service.download_copy_sync(&sub, &dir.path().join("copy.txt"), false),
            Err(OverlayActionError::InvalidRequest),
            "executing a copy of a directory is refused before any RPC"
        );
    }
}
