//! Permanent integration test for the fork-only `/vfs/file-status` contract.
//!
//! These tests are `#[ignore]`d so the default gate stays hermetic and fast.
//! They mount a real FUSE filesystem with a fork `rclone` daemon and drive the
//! production [`HttpRcClient`] against it:
//!
//! ```text
//! RCLONE_BIN=/path/to/fork/rclone cargo test -p rclone-infra --locked \
//!     --test real_fork_file_status -- --ignored
//! ```
//!
//! When `RCLONE_BIN` points at stock rclone (no `vfs/file-status`), the test
//! skips with a printed note instead of failing, so `--ignored` stays usable
//! without the fork. Linux only: it needs FUSE.

#![cfg(target_os = "linux")]

use std::future::Future;
use std::net::TcpListener;
use std::path::PathBuf;
use std::pin::Pin;
use std::process::{Child, Command, Stdio};
use std::task::{Context, Poll, Waker};
use std::thread;
use std::time::{Duration, Instant};

use rclone_domain::{BindMode, CanonicalState, ManagedPath, RcClient, RcConfig};
use rclone_infra::{HttpRcClient, RcContractConfig};
use tempfile::TempDir;

const USER: &str = "lab";
const PASS: &str = "real-fork-test-password";

/// Polls a future on the current thread, yielding while it is pending.
fn block_on<F: Future>(future: F) -> F::Output {
    let waker = Waker::noop();
    let mut context = Context::from_waker(waker);
    let mut future: Pin<Box<F>> = Box::pin(future);

    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(output) => return output,
            Poll::Pending => thread::yield_now(),
        }
    }
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .expect("loopback bind for ephemeral port")
        .local_addr()
        .expect("loopback local addr has a port")
        .port()
}

fn rclone_bin() -> String {
    std::env::var("RCLONE_BIN").unwrap_or_else(|_| "rclone".to_owned())
}

/// True when the binary exposes the fork-only RC method.
fn supports_file_status(bin: &str) -> bool {
    let output = Command::new(bin)
        .args([
            "rc",
            "--loopback",
            "--config",
            "/dev/null",
            "vfs/file-status",
            "paths=[]",
        ])
        .output();
    let Ok(output) = output else {
        return false;
    };
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    !text.contains("not found")
}

/// A running fork `rclone mount` plus its throwaway source, mount and config
/// directories.
struct RealForkMount {
    child: Option<Child>,
    mount_dir: TempDir,
    _source: TempDir,
    _config: TempDir,
    log: PathBuf,
    port: u16,
}

impl RealForkMount {
    fn spawn(bin: &str) -> Result<Self, String> {
        let source = TempDir::new().map_err(|error| format!("tempdir source: {error}"))?;
        std::fs::write(source.path().join("probe.txt"), b"fork status probe")
            .map_err(|error| format!("write probe file: {error}"))?;
        let mount_dir = TempDir::new().map_err(|error| format!("tempdir mount: {error}"))?;
        let config = TempDir::new().map_err(|error| format!("tempdir config: {error}"))?;
        let config_path = config.path().join("rclone.conf");
        std::fs::write(&config_path, "").map_err(|error| format!("empty config: {error}"))?;
        let log = config.path().join("mount.log");
        let log_file =
            std::fs::File::create(&log).map_err(|error| format!("mount log: {error}"))?;

        let port = free_port();
        let address = format!("127.0.0.1:{port}");
        let child = Command::new(bin)
            .arg("mount")
            .arg(source.path())
            .arg(mount_dir.path())
            .arg("--config")
            .arg(&config_path)
            .args([
                "--rc",
                "--rc-addr",
                &address,
                "--vfs-cache-mode",
                "off",
                "--read-only",
            ])
            .env("RCLONE_RC_USER", USER)
            .env("RCLONE_RC_PASS", PASS)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::from(log_file))
            .spawn()
            .map_err(|error| format!("failed to spawn fork mount via {bin}: {error}"))?;

        Ok(Self {
            child: Some(child),
            mount_dir,
            _source: source,
            _config: config,
            log,
            port,
        })
    }

    fn client(&self) -> HttpRcClient {
        let endpoint = format!("http://127.0.0.1:{}", self.port);
        HttpRcClient::new(
            RcConfig::new(endpoint, BindMode::AuthenticatedLoopback, true),
            USER,
            PASS,
            RcContractConfig::Fork,
        )
    }

    fn log_tail(&self) -> String {
        std::fs::read_to_string(&self.log).map_or_else(
            |_| String::new(),
            |text| text.lines().rev().take(5).collect::<Vec<_>>().join(" | "),
        )
    }

    fn probe_path(&self) -> ManagedPath {
        ManagedPath::new(self.mount_dir.path().join("probe.txt"))
    }
}

impl Drop for RealForkMount {
    fn drop(&mut self) {
        for tool in ["fusermount3", "fusermount"] {
            if Command::new(tool)
                .arg("-u")
                .arg(self.mount_dir.path())
                .status()
                .is_ok()
            {
                break;
            }
        }
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[test]
#[ignore = "requires a fork rclone with vfs/file-status (RCLONE_BIN); Linux/FUSE"]
fn real_fork_file_status_reports_mounted_file() {
    let bin = rclone_bin();
    if !supports_file_status(&bin) {
        eprintln!("skipping: {bin} has no vfs/file-status (stock rclone?)");
        return;
    }

    let mut mount = RealForkMount::spawn(&bin).expect("fork mount");
    let client = mount.client();
    let path = mount.probe_path();
    let paths = std::slice::from_ref(&path);

    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        match block_on(client.list_remotes()) {
            Ok(_) => break,
            Err(error) => {
                assert!(
                    Instant::now() < deadline,
                    "fork RC did not answer within 15s: {error:?}; log: {}",
                    mount.log_tail()
                );
                thread::sleep(Duration::from_millis(100));
            }
        }
    }
    let statuses = loop {
        match block_on(client.query_status(paths)) {
            // `Unmanaged` is also what a not-yet-registered mount answers, so
            // keep polling until the path resolves to a real mounted state.
            Ok(statuses)
                if statuses
                    .first()
                    .is_some_and(|status| status.state() != CanonicalState::Unmanaged) =>
            {
                break statuses;
            }
            Ok(_) => {}
            Err(error) => {
                if let Some(child) = mount.child.as_mut() {
                    if let Ok(Some(status)) = child.try_wait() {
                        panic!("fork mount exited during startup: {status}");
                    }
                }
                assert!(
                    Instant::now() < deadline,
                    "fork file-status did not answer within 15s: {error:?}; log: {}",
                    mount.log_tail()
                );
            }
        }
        assert!(
            Instant::now() < deadline,
            "fork file-status did not resolve within 15s; log: {}",
            mount.log_tail()
        );
        thread::sleep(Duration::from_millis(100));
    };

    assert_eq!(statuses.len(), 1, "{statuses:?}");
    assert_eq!(statuses[0].path(), &path, "{statuses:?}");
    assert_eq!(
        statuses[0].state(),
        CanonicalState::RemoteOnly,
        "{statuses:?}"
    );
}
