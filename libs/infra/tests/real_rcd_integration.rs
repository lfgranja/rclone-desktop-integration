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
        self.spawn_with(&[])
    }

    fn spawn_with(&mut self, extra_args: &[&str]) -> Result<(), String> {
        let bin = std::env::var("RCLONE_BIN").unwrap_or_else(|_| "rclone".to_owned());
        let child = Command::new(&bin)
            .args([
                "rcd",
                "--rc-addr",
                &format!("127.0.0.1:{}", self.port),
                "--config",
            ])
            .arg(self.config_path())
            .args(extra_args)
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
    start_rcd_with(&[])
}

fn start_rcd_with(extra_args: &[&str]) -> RealRcd {
    // The ephemeral port is released before rcd binds it, so another process
    // can win the race. Retry with a fresh port instead of asserting. Each
    // attempt owns its config directory for the whole life of the daemon.
    let mut last_error = String::new();
    for _ in 0..3 {
        let mut rcd = RealRcd {
            child: None,
            dir: tempdir().expect("tempdir for rcd config"),
            port: free_port(),
        };
        std::fs::write(rcd.config_path(), "").expect("empty rclone config");
        match rcd.spawn_with(extra_args) {
            Ok(()) => return rcd,
            Err(error) => {
                last_error = error;
                rcd.stop();
            }
        }
    }
    panic!("rclone rcd failed to start after 3 attempts: {last_error}")
}

/// Major/minor version of the rclone binary the tests will spawn, if it answers.
fn rclone_version(bin: &str) -> Option<(u64, u64)> {
    let output = Command::new(bin).arg("version").output().ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    let version = text.lines().next()?.split_whitespace().nth(1)?;
    let mut parts = version.trim_start_matches('v').split('.');
    Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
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

#[test]
#[ignore = "requires the real rclone binary (RCLONE_BIN or PATH); runs in CI"]
fn real_rcd_transfer_snapshot_tracks_only_real_transfers() {
    // The bandwidth cap keeps the async copy observable long enough for a
    // snapshot; an uncapped local copy can finish before the first poll.
    let rcd = start_rcd_with(&["--bwlimit", "1M"]);
    let client = rcd.client(PASS);
    let data = tempdir().expect("tempdir for transfer fixture");
    let src = data.path().join("src");
    let dst = data.path().join("dst");
    std::fs::create_dir_all(&src).expect("create source dir");
    std::fs::create_dir_all(&dst).expect("create destination dir");
    std::fs::write(src.join("big.bin"), vec![0_u8; 16 * 1024 * 1024]).expect("write fixture");

    // Ordinary RC calls are daemon jobs too; none may surface as a transfer.
    block_on(client.list_remotes()).expect("seed an RC job before the snapshot");
    let idle = block_on(client.transfer_snapshot()).expect("idle snapshot on real rcd");
    assert!(
        idle.transferring().is_empty(),
        "idle daemon must report no transfers: {:?}",
        idle.transferring()
    );
    assert!(
        idle.running_jobs().is_empty(),
        "RC calls are not transfers: {:?}",
        idle.running_jobs()
    );
    assert!(
        idle.finished_jobs().is_empty(),
        "no finished jobs are promised without app-side tracking: {:?}",
        idle.finished_jobs()
    );

    let src_fs = src.to_string_lossy().into_owned();
    let dst_fs = dst.to_string_lossy().into_owned();
    let outcome = block_on(client.copy_file(&src_fs, "big.bin", &dst_fs, "big.bin"))
        .expect("async copy on real rcd");
    let job_id = outcome
        .job_id()
        .expect("real rclone returns a job id")
        .to_owned();

    let deadline = Instant::now() + Duration::from_secs(10);
    let mut running = None;
    while Instant::now() < deadline {
        let snapshot = block_on(client.transfer_snapshot()).expect("snapshot during copy");
        // Wait until the sampled row carries the job link and the daemon's
        // rate measures; the first transferring sample can precede them.
        let linked = snapshot.transferring().iter().any(|entry| {
            entry.name() == "big.bin"
                && entry.job_id() == Some(job_id.as_str())
                && entry.speed_bps().is_some_and(|speed| speed > 0)
                && entry.eta_seconds().is_some()
        });
        if snapshot.running_jobs().iter().any(|id| id == &job_id) && linked {
            running = Some(snapshot);
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    let running = running.expect("the copy job must appear as a running transfer");
    assert!(
        running
            .transferring()
            .iter()
            .any(|entry| entry.name() == "big.bin" && entry.job_id() == Some(job_id.as_str())),
        "the in-flight file must be listed under its daemon job: {:?}",
        running.transferring()
    );
    assert!(
        running.transferring().iter().any(|entry| {
            entry.speed_bps().is_some_and(|speed| speed > 0) && entry.eta_seconds().is_some()
        }),
        "a throttled in-flight transfer reports positive speed and an eta: {:?}",
        running.transferring()
    );
    assert!(
        running.finished_jobs().is_empty(),
        "a running copy is not a finished job: {:?}",
        running.finished_jobs()
    );

    block_on(client.stop_job(&job_id)).expect("stop the copy job");
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let snapshot = block_on(client.transfer_snapshot()).expect("snapshot after stop");
        if !snapshot.running_jobs().iter().any(|id| id == &job_id) {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "stopped job must leave the snapshot"
        );
        thread::sleep(Duration::from_millis(50));
    }
    let settled = block_on(client.transfer_snapshot()).expect("snapshot after stop settles");
    assert!(
        !settled.finished_jobs().iter().any(|id| id == &job_id),
        "a stopped copy is terminated, never a completion: {:?}",
        settled.finished_jobs()
    );
    assert!(
        !settled.failed_jobs().iter().any(|id| id == &job_id),
        "a copy stopped through this client is the user's gesture, never a failure: {:?}",
        settled.failed_jobs()
    );
}

#[test]
#[ignore = "requires the real rclone binary (RCLONE_BIN or PATH); runs in CI"]
fn real_rcd_completed_copy_appears_as_finished() {
    // The bandwidth cap keeps the copy observable; without it a small local
    // copy can finish before the first snapshot and never show as running.
    let rcd = start_rcd_with(&["--bwlimit", "1M"]);
    let client = rcd.client(PASS);
    let data = tempdir().expect("tempdir for completion fixture");
    let src = data.path().join("src");
    let dst = data.path().join("dst");
    std::fs::create_dir_all(&src).expect("create source dir");
    std::fs::create_dir_all(&dst).expect("create destination dir");
    std::fs::write(src.join("small.bin"), vec![0_u8; 4 * 1024 * 1024]).expect("write fixture");

    let idle = block_on(client.transfer_snapshot()).expect("idle snapshot on real rcd");
    assert!(
        idle.finished_jobs().is_empty(),
        "nothing issued yet, nothing completed: {:?}",
        idle.finished_jobs()
    );

    let src_fs = src.to_string_lossy().into_owned();
    let dst_fs = dst.to_string_lossy().into_owned();
    let outcome = block_on(client.copy_file(&src_fs, "small.bin", &dst_fs, "small.bin"))
        .expect("async copy on real rcd");
    let job_id = outcome
        .job_id()
        .expect("real rclone returns a job id")
        .to_owned();

    let deadline = Instant::now() + Duration::from_secs(10);
    let mut finished = None;
    while Instant::now() < deadline {
        let snapshot = block_on(client.transfer_snapshot()).expect("snapshot during copy");
        if snapshot.finished_jobs().iter().any(|id| id == &job_id) {
            assert!(
                !snapshot.running_jobs().iter().any(|id| id == &job_id),
                "a completed job is no longer running"
            );
            finished = Some(snapshot);
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    let finished = finished.expect("the finished copy must be reported as completed");
    assert_eq!(finished.finished_jobs(), [job_id.clone()].as_slice());

    let again = block_on(client.transfer_snapshot()).expect("snapshot after completion");
    assert_eq!(
        again.finished_jobs(),
        [job_id].as_slice(),
        "the completion stays reported after the daemon would expire the job"
    );
}

#[test]
#[ignore = "requires the real rclone binary (RCLONE_BIN or PATH); runs in CI"]
fn real_rcd_failed_copy_appears_as_failed() {
    let rcd = start_rcd();
    let client = rcd.client(PASS);
    let data = tempdir().expect("tempdir for failure fixture");
    let dst = data.path().join("dst");
    std::fs::create_dir_all(&dst).expect("create destination dir");
    let missing_src = data.path().join("nope").to_string_lossy().into_owned();
    let dst_fs = dst.to_string_lossy().into_owned();

    let idle = block_on(client.transfer_snapshot()).expect("idle snapshot on real rcd");
    assert!(
        idle.failed_jobs().is_empty(),
        "nothing issued yet, nothing failed: {:?}",
        idle.failed_jobs()
    );

    // A missing source object fails the async job on the daemon; the client
    // learns of it only through /job/status, without any error text.
    let outcome = block_on(client.copy_file(&missing_src, "missing.bin", &dst_fs, "missing.bin"))
        .expect("async copy of a missing object starts");
    let job_id = outcome
        .job_id()
        .expect("real rclone returns a job id")
        .to_owned();

    let deadline = Instant::now() + Duration::from_secs(10);
    let mut failed = None;
    while Instant::now() < deadline {
        let snapshot = block_on(client.transfer_snapshot()).expect("snapshot after failure");
        if snapshot.failed_jobs().iter().any(|id| id == &job_id) {
            assert!(
                !snapshot.finished_jobs().iter().any(|id| id == &job_id),
                "a failed job is not a completion"
            );
            failed = Some(snapshot);
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    let failed = failed.expect("the failed copy must be reported as failed");
    assert_eq!(failed.failed_jobs(), [job_id.clone()].as_slice());
    assert!(
        !format!("{:?}", failed.failed_jobs()).contains("object not found"),
        "daemon error text never surfaces in the snapshot"
    );

    let again = block_on(client.transfer_snapshot()).expect("snapshot after failure settles");
    assert_eq!(
        again.failed_jobs(),
        [job_id].as_slice(),
        "the failure stays reported after the daemon would expire the job"
    );
}

#[test]
#[ignore = "requires the real rclone binary (RCLONE_BIN or PATH); runs in CI"]
fn real_rcd_vfs_health_reads_stats_and_disk_for_a_mount() {
    use rclone_domain::{set_option, MountBlock, MountGuards, MountOptionsDraft, VfsCacheMode};

    let rcd = start_rcd();
    let client = rcd.client(PASS);
    let data = tempdir().expect("tempdir for local remote root");
    let mnt = tempdir().expect("tempdir for mount point");
    let root = data.path().to_string_lossy().into_owned();
    let mount_point = mnt.path().to_string_lossy().into_owned();

    block_on(client.add_remote(&RemoteConfig::new(
        "probe013",
        "local",
        params(&[("root", &root)]),
    )))
    .expect("create local remote on real rcd");

    // options/info and mount options with vfsOpt exist in newer rclone only:
    // verified absent in v1.60.1 (the apt version CI used to install). Gate on
    // the version and say so instead of failing.
    let bin = std::env::var("RCLONE_BIN").unwrap_or_else(|_| "rclone".to_owned());
    let has_options = rclone_version(&bin).is_some_and(|(major, minor)| (major, minor) >= (1, 76));

    let mounted = if has_options {
        let schema = block_on(client.mount_options_schema()).expect("options/info on real rcd");
        let cache = schema
            .vfs()
            .iter()
            .find(|option| option.field_name() == "CacheMode")
            .expect("CacheMode is announced");
        let mut draft = MountOptionsDraft::new();
        set_option(
            &mut draft,
            MountBlock::Vfs,
            cache,
            "writes",
            MountGuards::default(),
        )
        .expect("CacheMode=writes is a valid choice");
        block_on(client.mount_remote_with_options("probe013", &mount_point, &draft))
    } else {
        eprintln!("skipping mount options: {bin} predates them (verified absent in v1.60.1)");
        block_on(client.mount_remote("probe013", &mount_point))
    };
    if mounted.is_err() {
        // No FUSE in this environment: skip without faking a result.
        eprintln!("skipping: this environment cannot mount (no FUSE)");
        return;
    }

    let vfs = block_on(client.vfs_list()).expect("vfs/list on real rcd");
    let entry = vfs
        .iter()
        .find(|entry| entry.fs().starts_with("probe013"))
        .expect("the mounted fs appears in vfs/list");
    // vfs/list may omit mountPoints entirely (upstream 1.76.1 does); the
    // mount point is authoritative in mount/listmounts.
    let mounts = block_on(client.list_mounts()).expect("mount/listmounts on real rcd");
    let mount = mounts
        .iter()
        .find(|mount| mount.fs() == entry.fs())
        .expect("the mounted fs appears in mount/listmounts");
    assert_eq!(mount.mount_point(), mount_point);

    let stats = block_on(client.vfs_stats(entry.fs())).expect("vfs/stats on real rcd");
    if has_options {
        assert_eq!(
            stats.cache_mode(),
            VfsCacheMode::Writes,
            "the chosen option was applied, not silently ignored"
        );
        let path = stats
            .disk_cache_path()
            .expect("a writes cache reports its disk path");
        let usage = block_on(client.disk_usage(path)).expect("core/du on the cache path");
        assert!(usage.total() > 0, "the cache filesystem has a size");
    } else if stats.cache_mode() == VfsCacheMode::Off {
        assert!(
            stats.disk_cache_path().is_none(),
            "a disabled cache reports no disk path"
        );
    }

    if has_options {
        let usage = block_on(client.disk_usage(&root)).expect("core/du on a real path");
        assert!(usage.total() > 0, "the filesystem has a size");
        assert!(usage.available() <= usage.total());
    }

    block_on(client.unmount_remote(&mount_point)).expect("unmount on real rcd");
}
