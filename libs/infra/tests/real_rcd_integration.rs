//! Permanent integration tests against a real `rclone rcd` binary.
//!
//! These tests are `#[ignore]`d because the default gate must stay hermetic
//! and fast: they spawn the real rclone RC daemon on loopback with Basic
//! auth and drive the production [`HttpRcClient`] against it. Run them with:
//!
//! ```text
//! cargo test -p rclone-infra --locked --test real_rcd_integration -- --ignored
//! ```
//!
//! CI installs rclone and runs exactly that command. The credentials below
//! are throwaway values for an ephemeral loopback server whose config lives
//! in a temporary directory; they are never asserted on in output.

use std::collections::BTreeMap;
use std::future::Future;
use std::net::TcpListener;
use std::pin::Pin;
use std::process::{Child, Command, Stdio};
use std::task::{Context, Poll, Waker};
use std::thread;
use std::time::{Duration, Instant};

use rclone_domain::{BindMode, RcClient, RcConfig, RemoteConfig, StatusError};
use rclone_infra::{HttpRcClient, RcContractConfig};
use tempfile::{tempdir, TempDir};

const USER: &str = "lab";
const PASS: &str = "real-rcd-test-password";
const WRONG_PASS: &str = "real-rcd-wrong-password";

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

/// A running real `rclone rcd` plus its throwaway config directory.
struct RealRcd {
    child: Option<Child>,
    dir: TempDir,
    port: u16,
}

impl RealRcd {
    fn config_path(&self) -> std::path::PathBuf {
        self.dir.path().join("rclone.conf")
    }

    fn client(&self, password: &str) -> HttpRcClient {
        let config = RcConfig::new(
            format!("http://127.0.0.1:{}", self.port),
            BindMode::AuthenticatedLoopback,
            true,
        );
        HttpRcClient::new(config, USER, password, RcContractConfig::Upstream)
    }

    fn spawn(&mut self) -> Result<(), String> {
        let bin = std::env::var("RCLONE_BIN").unwrap_or_else(|_| "rclone".to_owned());
        let child = Command::new(&bin)
            .args([
                "rcd",
                "--rc-addr",
                &format!("127.0.0.1:{}", self.port),
                "--config",
            ])
            .arg(self.config_path())
            .env("RCLONE_RC_USER", USER)
            .env("RCLONE_RC_PASS", PASS)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| format!("failed to spawn real rclone rcd via {bin}: {error}"))?;
        self.child = Some(child);

        // Ready means the product client itself answers, auth included.
        // Fail fast when the child exits during startup (e.g. it lost the
        // ephemeral-port race) instead of burning the whole deadline.
        let client = self.client(PASS);
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if block_on(client.list_remotes()).is_ok() {
                return Ok(());
            }
            if let Some(child) = self.child.as_mut() {
                match child.try_wait() {
                    Ok(Some(status)) => {
                        return Err(format!("rclone rcd exited during startup: {status}"));
                    }
                    Ok(None) => {}
                    Err(error) => return Err(format!("failed to poll rclone rcd: {error}")),
                }
            }
            if Instant::now() >= deadline {
                return Err("rclone rcd did not become ready within 10s".to_owned());
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl Drop for RealRcd {
    fn drop(&mut self) {
        self.stop();
    }
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .expect("loopback bind for ephemeral port")
        .local_addr()
        .expect("loopback local addr has a port")
        .port()
}

fn start_rcd() -> RealRcd {
    let dir = tempdir().expect("tempdir for rcd config");
    std::fs::write(dir.path().join("rclone.conf"), "").expect("empty rclone config");
    // The ephemeral port is released before rcd binds it, so another process
    // can win the race. Retry with a fresh port instead of asserting.
    let mut last_error = String::new();
    for _ in 0..3 {
        let mut rcd = RealRcd {
            child: None,
            dir: TempDir::new_in(dir.path()).expect("tempdir for rcd config retry"),
            port: free_port(),
        };
        std::fs::write(rcd.config_path(), "").expect("empty rclone config");
        match rcd.spawn() {
            Ok(()) => return rcd,
            Err(error) => {
                last_error = error;
                rcd.stop();
            }
        }
    }
    panic!("rclone rcd failed to start after 3 attempts: {last_error}")
}

fn params(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

#[test]
#[ignore = "requires the real rclone binary (RCLONE_BIN or PATH); runs in CI"]
fn real_rcd_config_crud_roundtrip() {
    let rcd = start_rcd();
    let client = rcd.client(PASS);
    let data = tempdir().expect("tempdir for local remote root");
    let root = data.path().to_string_lossy().into_owned();

    block_on(client.add_remote(&RemoteConfig::new(
        "probe043",
        "local",
        params(&[("root", &root)]),
    )))
    .expect("create local remote on real rcd");

    let remotes = block_on(client.list_remotes()).expect("list remotes on real rcd");
    assert_eq!(remotes, ["probe043"]);

    block_on(client.update_remote_parameters("probe043", &params(&[("nounc", "true")])))
        .expect("update remote parameters on real rcd");

    let mounts = block_on(client.list_mounts()).expect("list mounts on real rcd");
    assert!(mounts.is_empty(), "fresh rcd config must have no mounts");

    block_on(client.remove_remote("probe043")).expect("remove remote on real rcd");
    let remotes = block_on(client.list_remotes()).expect("list remotes after remove");
    assert!(
        remotes.is_empty(),
        "probe remote must be gone, got {remotes:?}"
    );
}

#[test]
#[ignore = "requires the real rclone binary (RCLONE_BIN or PATH); runs in CI"]
fn real_rcd_wrong_password_is_unauthorized() {
    let rcd = start_rcd();
    let client = rcd.client(WRONG_PASS);

    let error = block_on(client.list_remotes()).expect_err("wrong password must be rejected");
    assert_eq!(error, StatusError::Unauthorized);
    assert!(
        !format!("{error:?}").contains(WRONG_PASS),
        "error must never carry the credential"
    );
}

#[test]
#[ignore = "requires the real rclone binary (RCLONE_BIN or PATH); runs in CI"]
fn real_rcd_disconnect_degrades_then_reconnect_recovers() {
    let mut rcd = start_rcd();
    let client = rcd.client(PASS);

    block_on(client.add_remote(&RemoteConfig::new("probe043", "local", params(&[]))))
        .expect("seed remote before disconnect");

    rcd.stop();
    let error = block_on(client.list_remotes()).expect_err("dead rcd must error, not answer stale");
    assert!(
        !format!("{error:?}").contains(PASS),
        "error must never carry the credential"
    );
    rcd.spawn()
        .expect("rcd restarts on the same config and port");
    let remotes = block_on(client.list_remotes()).expect("rcd answers again after reconnect");
    assert_eq!(remotes, ["probe043"], "config must survive the restart");
}
