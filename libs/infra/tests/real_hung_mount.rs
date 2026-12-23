//! A real, stopped mount must fail the VFS probe within the transport bound.
//!
//! `#[ignore]`: needs rclone + FUSE. Run with:
//!
//! ```text
//! RCLONE_BIN=/path/to/rclone cargo test -p rclone-infra --locked \
//!   --test real_hung_mount -- --ignored
//! ```
//!
//! The mount process is frozen with `SIGSTOP`: it keeps the RC socket open
//! (the kernel accepts connections) but can never answer, which is exactly
//! the "mounted but not answering" case spec 024 must detect.

#![allow(clippy::expect_used)]

use std::future::Future;
use std::net::TcpListener;
use std::pin::Pin;
use std::process::{Child, Command, Stdio};
use std::task::{Context, Poll, Waker};
use std::thread;
use std::time::{Duration, Instant};

use rclone_domain::{BindMode, RcClient, RcConfig};
use rclone_infra::{HttpRcClient, RcContractConfig};
use tempfile::TempDir;

const USER: &str = "lab";
const PASS: &str = "hung-mount-probe-password";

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

fn rclone_bin() -> String {
    std::env::var("RCLONE_BIN").unwrap_or_else(|_| "rclone".to_owned())
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .expect("loopback bind")
        .local_addr()
        .expect("local addr")
        .port()
}

struct HungMount {
    child: Child,
    _source: TempDir,
    mount: TempDir,
    _config: TempDir,
    port: u16,
}

impl HungMount {
    fn spawn(bin: &str) -> Self {
        let source = TempDir::new().expect("source");
        std::fs::write(source.path().join("probe.txt"), b"probe").expect("probe file");
        let mount = TempDir::new().expect("mount");
        let config = TempDir::new().expect("config");
        let config_path = config.path().join("rclone.conf");
        std::fs::write(&config_path, "").expect("empty config");
        let port = free_port();
        let child = Command::new(bin)
            .arg("mount")
            .arg(source.path())
            .arg(mount.path())
            .arg("--config")
            .arg(&config_path)
            .args([
                "--rc",
                "--rc-addr",
                &format!("127.0.0.1:{port}"),
                "--rc-user",
                USER,
                "--rc-pass",
                PASS,
                "--vfs-cache-mode",
                "off",
                "--read-only",
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn rclone mount");
        Self {
            child,
            _source: source,
            mount,
            _config: config,
            port,
        }
    }

    fn client(&self) -> HttpRcClient {
        HttpRcClient::new(
            RcConfig::new(
                format!("http://127.0.0.1:{}", self.port),
                BindMode::AuthenticatedLoopback,
                true,
            ),
            USER,
            PASS,
            RcContractConfig::Upstream,
        )
    }

    fn signal(&self, signal: &str) {
        let _ = Command::new("kill")
            .arg(signal)
            .arg(self.child.id().to_string())
            .status();
    }
}

impl Drop for HungMount {
    fn drop(&mut self) {
        self.signal("-CONT");
        let _ = self.child.kill();
        let _ = self.child.wait();
        // A killed FUSE mount can linger; lazily unmount our own mount only.
        for tool in ["fusermount3", "fusermount"] {
            if Command::new(tool)
                .arg("-uz")
                .arg(self.mount.path())
                .status()
                .is_ok_and(|status| status.success())
            {
                break;
            }
        }
    }
}

#[test]
#[ignore = "requires rclone + FUSE (Linux)"]
fn a_stopped_mount_fails_the_probe_within_the_transport_bound() {
    let mount = HungMount::spawn(&rclone_bin());
    let client = mount.client();

    // Wait for the RC to answer while the mount is healthy.
    let deadline = Instant::now() + Duration::from_secs(15);
    let fs = loop {
        match block_on(client.vfs_list()) {
            Ok(vfs) if !vfs.is_empty() => break vfs[0].fs().to_owned(),
            Ok(_) | Err(_) if Instant::now() < deadline => {
                thread::sleep(Duration::from_millis(100));
            }
            other => panic!("rclone mount RC not ready: {other:?}"),
        }
    };
    assert!(
        block_on(client.vfs_stats(&fs)).is_ok(),
        "healthy mount answers"
    );

    mount.signal("-STOP");
    let started = Instant::now();
    let result = block_on(client.vfs_stats(&fs));
    let elapsed = started.elapsed();

    assert!(result.is_err(), "a stopped mount cannot answer: {result:?}");
    assert!(
        elapsed < Duration::from_secs(8),
        "probe must stay bounded by the transport timeout, took {elapsed:?}"
    );
}
