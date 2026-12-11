//! Local broker between file-manager plugins and the rclone RC endpoint
//! (spec 005): a verb allow-list over a per-user Unix socket. Plugins send
//! only verbs and canonical paths; credentials never leave the app process,
//! and menu gating is answered from a capability cache, never from the
//! network at menu-build time.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use rclone_domain::{
    ManagedPath, MenuActionItem, MenuVerb, MountEntry, OverlayActionBroker, OverlayActionError,
};

use crate::rc::HttpRcClient;
use crate::storage::PathValidator;

/// How long a cached backend capability stays authoritative for gating.
const CAPABILITY_TTL: Duration = Duration::from_secs(300);

/// Per-remote backend capability snapshot feeding menu gating.
///
/// Cold or expired entries read as unsupported: the menu never probes the
/// network to decide what to show.
#[derive(Debug)]
pub struct CapabilityCache {
    entries: Mutex<HashMap<String, (bool, Instant)>>,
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

    /// Returns the cached `PublicLink` support for `fs`, when fresh.
    #[must_use]
    pub fn public_link(&self, fs: &str) -> Option<bool> {
        let entries = self.entries.lock().ok()?;
        let (supported, fetched_at) = entries.get(fs)?;
        (*supported && fetched_at.elapsed() < self.ttl).then_some(*supported)
    }

    /// Records the `PublicLink` support reported for `fs` right now.
    pub fn put_public_link(&self, fs: &str, supported: bool) {
        if let Ok(mut entries) = self.entries.lock() {
            entries.insert(fs.to_owned(), (supported, Instant::now()));
        }
    }
}

/// App-side action service: resolves selections against the configured
/// mounts, gates verbs by cached backend capability and executes through
/// the validating RC client. Holds credentials only indirectly, inside the
/// [`HttpRcClient`]; nothing secret is exposed on its own surface.
#[derive(Debug)]
pub struct RcOverlayActionService {
    client: Arc<HttpRcClient>,
    mounts: Vec<(PathBuf, String)>,
    validator: PathValidator,
    cache: CapabilityCache,
}

impl RcOverlayActionService {
    /// Builds the service for the given mounts. Longest mount point wins
    /// during resolution, so nested mounts stay unambiguous.
    #[must_use]
    pub fn new(client: Arc<HttpRcClient>, mounts: Vec<MountEntry>) -> Self {
        let mut mount_pairs: Vec<(PathBuf, String)> = mounts
            .into_iter()
            .filter(|mount| !mount.mount_point().is_empty())
            .map(|mount| (PathBuf::from(mount.mount_point()), mount.fs().to_owned()))
            .collect();
        mount_pairs
            .sort_by_key(|(mount_point, _)| std::cmp::Reverse(mount_point.as_os_str().len()));
        let roots: Vec<PathBuf> = mount_pairs.iter().map(|(point, _)| point.clone()).collect();
        Self {
            client,
            mounts: mount_pairs,
            validator: PathValidator::new(&roots),
            cache: CapabilityCache::new(),
        }
    }

    fn resolve(&self, path: &Path) -> Result<(String, String), OverlayActionError> {
        let validated = self
            .validator
            .validate(path)
            .map_err(|_| OverlayActionError::InvalidRequest)?;
        for (mount_point, fs) in &self.mounts {
            if let Ok(relative) = validated.strip_prefix(mount_point) {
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
                if let Ok(supported) = self.client.operations_fsinfo_public_link(fs) {
                    self.cache.put_public_link(fs, supported);
                }
            }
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
        for path in paths {
            let (fs, _) = self.resolve(path)?;
            public_link &= self.cache.public_link(&fs).unwrap_or(false);
        }
        Ok(vec![
            MenuActionItem::new(MenuVerb::Refresh, true),
            MenuActionItem::new(MenuVerb::PublicLink, public_link),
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
            .map_err(|_| OverlayActionError::Unavailable)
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
}

/// Answers one broker protocol line against `service`.
///
/// Protocol (tab-separated, one response line per reply line):
/// `MENU_ITEMS\t<path>...`, `REFRESH\t<path>`, `PUBLICLINK\t<path>` →
/// `ITEM\t<verb>\t<enabled|disabled>`, `OK`, `OK\t<url>`, or
/// `ERR\t<invalid|unsupported|unavailable>` with fixed, secret-free tokens.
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
        _ => "ERR\tinvalid".to_owned(),
    }
}

fn error_line(error: &OverlayActionError) -> String {
    let token = match error {
        OverlayActionError::InvalidRequest => "invalid",
        OverlayActionError::Unsupported => "unsupported",
        OverlayActionError::Unavailable => "unavailable",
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
pub fn ensure_runtime_dir(dir: &Path) -> Result<(), OverlayActionError> {
    std::fs::create_dir_all(dir).map_err(|_| OverlayActionError::Unavailable)?;
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))
        .map_err(|_| OverlayActionError::Unavailable)
}

/// Running broker listener. Dropping or stopping it closes the socket and
/// removes the socket file; the listener thread never outlives the handle.
#[derive(Debug)]
pub struct BrokerServer {
    socket_path: PathBuf,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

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
        let _ = std::fs::remove_file(&socket_path);
        let listener =
            UnixListener::bind(&socket_path).map_err(|_| OverlayActionError::Unavailable)?;
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop);
        let handle = std::thread::spawn(move || {
            for stream in listener.incoming() {
                if thread_stop.load(Ordering::SeqCst) {
                    break;
                }
                let Ok(mut stream) = stream else { continue };
                let mut reader = BufReader::new(&stream);
                let mut line = String::new();
                if reader.read_line(&mut line).is_err() {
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
        let _ = std::fs::remove_file(&self.socket_path);
    }
}

impl Drop for BrokerServer {
    fn drop(&mut self) {
        self.stop_inner();
    }
}

#[cfg(test)]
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
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].verb(), MenuVerb::Refresh);
        assert!(items[0].enabled());
        assert_eq!(items[1].verb(), MenuVerb::PublicLink);
        assert!(!items[1].enabled(), "cold cache must gate the action off");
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

    #[test]
    fn socket_server_answers_and_cleans_up() {
        let dir = tempfile::tempdir().expect("tempdir");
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
}
