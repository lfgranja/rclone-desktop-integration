//! Behavioural tests for the spec-006 RC primitives in the HTTP adapter:
//! `/operations/copyfile`, `/core/stats`, `/job/status`, `/job/stop`,
//! `/operations/about` (gated by the `About` fsinfo feature) and the dormant
//! expire-aware public-link variant. Fake servers are loopback
//! `TcpListener`s, mirroring `http_overlay_actions.rs`.

use std::future::Future;
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::task::{Context, Poll, Waker};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use rclone_domain::{
    BindMode, RcClient, RcConfig, RemoteQuota, StatusError, TransferSnapshot, TransferView,
};
use rclone_infra::{HttpRcClient, InMemoryRcClient, RcContractConfig};

/// Drives an immediately-ready future without a runtime dependency.
fn block_on<F: Future>(future: F) -> F::Output {
    let waker = Waker::noop();
    let mut context = Context::from_waker(waker);
    let mut future = std::pin::pin!(future);
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(output) => return output,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

/// Builds a minimal HTTP/1.1 response with an explicit body length.
fn http_response(status: &str, body: &str) -> Vec<u8> {
    format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
    .into_bytes()
}

/// Reads the request headers and exactly `Content-Length` body bytes.
fn read_request(stream: &mut TcpStream) -> Vec<u8> {
    let mut request = Vec::new();
    let mut buffer = [0u8; 1024];
    let header_end = loop {
        match stream.read(&mut buffer) {
            Ok(0) | Err(_) => break request.len(),
            Ok(read) => {
                request.extend_from_slice(&buffer[..read]);
                if let Some(position) = request.windows(4).position(|w| w == &b"\r\n\r\n"[..]) {
                    break position + 4;
                }
            }
        }
    };
    let expected = header_end + content_length(&request[..header_end]);
    while request.len() < expected {
        match stream.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(read) => request.extend_from_slice(&buffer[..read]),
        }
    }
    request
}

/// Extracts the declared body length from raw request headers.
fn content_length(headers: &[u8]) -> usize {
    String::from_utf8_lossy(headers)
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            (name.trim().eq_ignore_ascii_case("content-length"))
                .then(|| value.trim().parse::<usize>().unwrap_or(0))
        })
        .unwrap_or(0)
}

/// Serves `responses` in order on an ephemeral loopback port and returns
/// every request received.
fn fake_server_multi(responses: Vec<Vec<u8>>) -> (String, JoinHandle<Vec<Vec<u8>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback listener");
    listener.set_nonblocking(true).expect("set nonblocking");
    let address = listener.local_addr().expect("local address");
    let endpoint = format!("http://{address}");
    let handle = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut requests = Vec::new();
        for response in &responses {
            let mut stream = loop {
                match listener.accept() {
                    Ok((stream, _)) => break stream,
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                        if Instant::now() >= deadline {
                            return requests;
                        }
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(error) => panic!("accept failed: {error}"),
                }
            };
            stream.set_nonblocking(false).expect("set blocking");
            stream
                .set_read_timeout(Some(Duration::from_secs(2)))
                .expect("set read timeout");
            requests.push(read_request(&mut stream));
            stream.write_all(response).expect("write response");
        }
        requests
    });
    (endpoint, handle)
}

/// Builds a client pointed at the fake endpoint.
fn client(endpoint: String) -> HttpRcClient {
    let config = RcConfig::new(endpoint, BindMode::AuthenticatedLoopback, true);
    HttpRcClient::new(config, "u", "p", RcContractConfig::Fork)
}

#[test]
fn copy_file_posts_async_and_returns_job_id() {
    let (endpoint, server) = fake_server_multi(vec![http_response("200 OK", r#"{"jobid":42}"#)]);
    let outcome = client(endpoint)
        .operations_copy_file("gdrive:", "photos/a.jpg", "/", "dest/a.jpg")
        .expect("copy should succeed");
    assert_eq!(outcome.job_id(), Some("42"));
    let requests = server.join().expect("fake server thread");
    let request = String::from_utf8(requests[0].clone()).expect("UTF-8 request");
    assert!(
        request.starts_with("POST /operations/copyfile "),
        "{request}"
    );
    assert!(request.contains("\"_async\":true"), "{request}");
    assert!(request.contains("\"srcFs\":\"gdrive:\""), "{request}");
    assert!(
        request.contains("\"srcRemote\":\"photos/a.jpg\""),
        "{request}"
    );
    assert!(request.contains("\"dstFs\":\"/\""), "{request}");
    assert!(
        request.contains("\"dstRemote\":\"dest/a.jpg\""),
        "{request}"
    );
}

#[test]
fn transfer_snapshot_reads_real_stats_and_derives_running_jobs() {
    // Captured verbatim from rclone v1.75.2 against a loopback rcd during an
    // async copy (8 MiB fixture, `--bwlimit 1M`); upstream omits
    // `transferring` entirely when the daemon is idle.
    let stats = r#"{"speed":1666715.3279199712,"transferring":[{"bytes":2093056,"dstFs":"/tmp/rcd/dst","eta":3,"group":"job/2","name":"big.bin","percentage":24,"size":8388608,"speed":1546640.458455357,"speedAvg":1666711.0237264812,"srcFs":"/tmp/rcd/src"}],"transfers":0}"#;
    let (endpoint, server) = fake_server_multi(vec![http_response("200 OK", stats)]);
    let snapshot = client(endpoint)
        .core_transfer_snapshot()
        .expect("real stats payload should decode");
    assert_eq!(
        snapshot.transferring(),
        [TransferView::new_with_job_id(
            "big.bin",
            Some(24),
            Some(2_093_056),
            Some(8_388_608),
            Some("2".to_owned()),
        )
        .with_speed_and_eta(Some(1_546_640), Some(3))]
        .as_slice(),
        "each row carries its canonical job id and reported rate measures"
    );
    assert_eq!(snapshot.running_jobs(), ["2".to_owned()].as_slice());
    assert!(
        snapshot.finished_jobs().is_empty(),
        "finished history requires app-side tracking"
    );
    let requests = server.join().expect("fake server thread");
    assert_eq!(requests.len(), 1, "no /job/list request may be issued");
    let request = String::from_utf8(requests[0].clone()).expect("UTF-8 request");
    assert!(request.starts_with("POST /core/stats "), "{request}");
}

#[test]
fn transfer_snapshot_tolerates_absent_transferring() {
    let stats = r#"{"bytes":0,"checks":0,"errors":0,"eta":null,"speed":0,"transfers":0}"#;
    let (endpoint, server) = fake_server_multi(vec![http_response("200 OK", stats)]);
    let snapshot = client(endpoint)
        .core_transfer_snapshot()
        .expect("an idle daemon omits transferring");
    assert_eq!(snapshot, TransferSnapshot::default());
    assert_eq!(server.join().expect("fake server thread").len(), 1);
}

#[test]
fn transfer_snapshot_rejects_malformed_transferring() {
    let (endpoint, server) = fake_server_multi(vec![http_response(
        "200 OK",
        r#"{"transferring":{"name":"a.jpg"}}"#,
    )]);
    assert_eq!(
        client(endpoint)
            .core_transfer_snapshot()
            .expect_err("non-array transferring is malformed"),
        StatusError::Unavailable
    );
    assert_eq!(server.join().expect("fake server thread").len(), 1);
}

#[test]
fn transfer_snapshot_drops_malformed_speed_and_eta() {
    let stats = r#"{"transferring":[{"name":"ok.bin","speed":12.9,"eta":7},{"name":"str.bin","speed":"fast","eta":"3"},{"name":"neg.bin","speed":-5,"eta":1.5},{"name":"huge.bin","speed":2e18,"eta":0},{"name":"zero.bin","speed":0,"eta":0},{"name":"negzero.bin","speed":-0.0,"eta":0},{"name":"none.bin"}]}"#;
    let (endpoint, server) = fake_server_multi(vec![http_response("200 OK", stats)]);
    let snapshot = client(endpoint)
        .core_transfer_snapshot()
        .expect("malformed rate measures degrade to absent, never errors");
    let rates: Vec<(Option<u64>, Option<u64>)> = snapshot
        .transferring()
        .iter()
        .map(|entry| (entry.speed_bps(), entry.eta_seconds()))
        .collect();
    assert_eq!(
        rates,
        [
            (Some(13), Some(7)),
            (None, None),
            (None, None),
            (None, Some(0)),
            (Some(0), Some(0)),
            (Some(0), Some(0)),
            (None, None)
        ],
        "speed rounds to whole B/s under the sanity ceiling (-0.0 normalizes to 0); eta stays integer-only"
    );
    assert_eq!(server.join().expect("fake server thread").len(), 1);
}

#[test]
fn transfer_snapshot_dedupes_jobs_in_arrival_order_and_ignores_non_stop_groups() {
    let stats = r#"{"transferring":[{"name":"a.bin","group":"job/7"},{"name":"b.bin","group":"job/5"},{"name":"c.bin","group":"job/5"},{"name":"d.bin","group":"mygroup"},{"name":"e.bin","group":"job/"},{"name":"f.bin","group":"job/abc"},{"name":"g.bin","group":"job/0"},{"name":"h.bin","group":"job/1/2"},{"name":"i.bin"},{"name":"j.bin","group":"job/009"}]}"#;
    let (endpoint, server) = fake_server_multi(vec![http_response("200 OK", stats)]);
    let snapshot = client(endpoint)
        .core_transfer_snapshot()
        .expect("only canonical job/N groups are stoppable ids");
    assert_eq!(snapshot.transferring().len(), 10);
    assert_eq!(
        snapshot
            .transferring()
            .iter()
            .map(|entry| entry.job_id().map(ToOwned::to_owned))
            .collect::<Vec<_>>(),
        [
            Some("7".to_owned()),
            Some("5".to_owned()),
            Some("5".to_owned()),
            None,
            None,
            None,
            None,
            None,
            None,
            Some("9".to_owned())
        ],
        "only canonical job/N groups link a row to a stoppable job; 009 normalizes to 9"
    );
    assert_eq!(
        snapshot.running_jobs(),
        ["7".to_owned(), "5".to_owned(), "9".to_owned()].as_slice(),
        "first-seen order is preserved and repeats collapse"
    );
    assert_eq!(server.join().expect("fake server thread").len(), 1);
}

fn request_paths(requests: &[Vec<u8>]) -> Vec<String> {
    requests
        .iter()
        .map(|raw| {
            let text = String::from_utf8_lossy(raw);
            text.lines()
                .next()
                .unwrap_or_default()
                .split_whitespace()
                .nth(1)
                .unwrap_or_default()
                .to_owned()
        })
        .collect()
}

#[test]
fn tracked_copy_completion_appears_finished_and_is_retained_locally() {
    let idle_stats = r#"{"bytes":0,"checks":0,"errors":0,"eta":null,"speed":0,"transfers":0}"#;
    let (endpoint, server) = fake_server_multi(vec![
        http_response("200 OK", r#"{"jobid":2}"#),
        http_response("200 OK", idle_stats),
        http_response(
            "200 OK",
            r#"{"finished":true,"success":true,"error":"","id":2,"group":"job/2"}"#,
        ),
        http_response("200 OK", idle_stats),
    ]);
    let http = client(endpoint);
    let outcome = http
        .operations_copy_file("src:", "a.bin", "/", "dest/a.bin")
        .expect("copy should start");
    assert_eq!(outcome.job_id(), Some("2"));

    let snapshot = http.core_transfer_snapshot().expect("snapshot should read");
    assert_eq!(snapshot.finished_jobs(), ["2".to_owned()].as_slice());
    assert!(
        snapshot.running_jobs().is_empty(),
        "no transferring rows means no running jobs"
    );

    let again = http
        .core_transfer_snapshot()
        .expect("second snapshot reads");
    assert_eq!(
        again.finished_jobs(),
        ["2".to_owned()].as_slice(),
        "an observed completion stays reported without re-asking the daemon"
    );

    let requests = server.join().expect("fake server thread");
    assert_eq!(
        request_paths(&requests),
        [
            "/operations/copyfile",
            "/core/stats",
            "/job/status",
            "/core/stats"
        ]
    );
    let probe = String::from_utf8_lossy(&requests[2]);
    assert!(
        probe.contains("\"jobid\":2"),
        "the probe must ask about the issued job: {probe}"
    );
}

#[test]
fn tracked_copy_still_running_is_not_finished() {
    let (endpoint, server) = fake_server_multi(vec![
        http_response("200 OK", r#"{"jobid":3}"#),
        http_response("200 OK", r#"{"transfers":0}"#),
        http_response(
            "200 OK",
            r#"{"finished":false,"success":false,"error":"","id":3,"group":"job/3"}"#,
        ),
    ]);
    let http = client(endpoint);
    http.operations_copy_file("src:", "a.bin", "/", "dest/a.bin")
        .expect("copy should start");
    let snapshot = http.core_transfer_snapshot().expect("snapshot should read");
    assert!(
        snapshot.finished_jobs().is_empty(),
        "running work is reported through transferring, not as finished"
    );
    let requests = server.join().expect("fake server thread");
    assert_eq!(
        request_paths(&requests),
        ["/operations/copyfile", "/core/stats", "/job/status"]
    );
}

#[test]
fn tracked_copy_finished_with_error_is_reported_failed_and_retained() {
    let (endpoint, server) = fake_server_multi(vec![
        http_response("200 OK", r#"{"jobid":4}"#),
        http_response("200 OK", r#"{"transfers":0}"#),
        http_response(
            "200 OK",
            r#"{"finished":true,"success":false,"error":"object not found","id":4,"group":"job/4"}"#,
        ),
        http_response("200 OK", r#"{"transfers":0}"#),
    ]);
    let http = client(endpoint);
    http.operations_copy_file("src:", "a.bin", "/", "dest/a.bin")
        .expect("copy should start");
    let snapshot = http.core_transfer_snapshot().expect("snapshot should read");
    assert!(
        snapshot.finished_jobs().is_empty(),
        "a failed job is not a completion"
    );
    assert_eq!(
        snapshot.failed_jobs(),
        ["4".to_owned()].as_slice(),
        "the genuine failure is reported as failed, by id only"
    );
    assert!(
        !format!("{:?}", snapshot.failed_jobs()).contains("object not found"),
        "daemon error text never surfaces in the snapshot"
    );
    let again = http
        .core_transfer_snapshot()
        .expect("second snapshot reads");
    assert_eq!(
        again.failed_jobs(),
        ["4".to_owned()].as_slice(),
        "an observed failure stays reported without re-asking the daemon"
    );
    let requests = server.join().expect("fake server thread");
    assert_eq!(
        request_paths(&requests),
        [
            "/operations/copyfile",
            "/core/stats",
            "/job/status",
            "/core/stats"
        ],
        "the settled job must not be polled again"
    );
}

#[test]
fn partial_finished_verdict_drops_job_unreported() {
    let (endpoint, server) = fake_server_multi(vec![
        http_response("200 OK", r#"{"jobid":8}"#),
        http_response("200 OK", r#"{"transfers":0}"#),
        http_response("200 OK", r#"{"finished":true,"error":"boom"}"#),
        http_response("200 OK", r#"{"transfers":0}"#),
    ]);
    let http = client(endpoint);
    http.operations_copy_file("src:", "a.bin", "/", "dest/a.bin")
        .expect("copy should start");
    let snapshot = http.core_transfer_snapshot().expect("snapshot should read");
    assert!(
        snapshot.finished_jobs().is_empty() && snapshot.failed_jobs().is_empty(),
        "finished without a boolean success proves no outcome, never a failure"
    );
    assert_eq!(server.join().expect("fake server thread").len(), 3);
}

#[test]
fn non_json_stop_success_still_records_the_stop() {
    let (endpoint, server) = fake_server_multi(vec![
        http_response("200 OK", r#"{"jobid":9}"#),
        http_response("200 OK", "not-json-but-success"),
        http_response("200 OK", r#"{"transfers":0}"#),
        http_response(
            "200 OK",
            r#"{"finished":true,"success":false,"error":"context canceled"}"#,
        ),
    ]);
    let http = client(endpoint);
    http.operations_copy_file("src:", "a.bin", "/", "dest/a.bin")
        .expect("copy should start");
    http.job_stop("9").expect("2xx stop succeeds");
    let snapshot = http.core_transfer_snapshot().expect("snapshot should read");
    assert!(
        snapshot.failed_jobs().is_empty(),
        "a stop accepted with a non-JSON body is still the user's gesture"
    );
    assert_eq!(server.join().expect("fake server thread").len(), 4);
}

#[test]
fn reissued_id_clears_previous_stop_record() {
    let (endpoint, server) = fake_server_multi(vec![
        http_response("200 OK", r#"{"jobid":10}"#),
        http_response("200 OK", r"{}"),
        http_response("200 OK", r#"{"jobid":10}"#),
        http_response("200 OK", r#"{"transfers":0}"#),
        http_response(
            "200 OK",
            r#"{"finished":true,"success":false,"error":"object not found"}"#,
        ),
    ]);
    let http = client(endpoint);
    http.operations_copy_file("src:", "a.bin", "/", "dest/a.bin")
        .expect("first copy starts");
    http.job_stop("10").expect("first job stopped");
    // Daemon restart reissues the same canonical id to a new copy that fails.
    http.operations_copy_file("src:", "b.bin", "/", "dest/b.bin")
        .expect("second copy starts");
    let snapshot = http.core_transfer_snapshot().expect("snapshot should read");
    assert_eq!(
        snapshot.failed_jobs(),
        ["10".to_owned()].as_slice(),
        "a reissued id must not inherit the previous stop record"
    );
    assert_eq!(server.join().expect("fake server thread").len(), 5);
}

#[test]
fn client_stopped_copy_is_neither_finished_nor_failed() {
    let (endpoint, server) = fake_server_multi(vec![
        http_response("200 OK", r#"{"jobid":4}"#),
        http_response("200 OK", r"{}"),
        http_response("200 OK", r#"{"transfers":0}"#),
        http_response(
            "200 OK",
            r#"{"finished":true,"success":false,"error":"context canceled","id":4,"group":"job/4"}"#,
        ),
        http_response("200 OK", r#"{"transfers":0}"#),
    ]);
    let http = client(endpoint);
    http.operations_copy_file("src:", "a.bin", "/", "dest/a.bin")
        .expect("copy should start");
    http.job_stop("4").expect("stop should succeed");
    let snapshot = http.core_transfer_snapshot().expect("snapshot should read");
    assert!(
        snapshot.finished_jobs().is_empty(),
        "the user's stop is not a completion"
    );
    assert!(
        snapshot.failed_jobs().is_empty(),
        "the user's stop is not a failure either"
    );
    let again = http
        .core_transfer_snapshot()
        .expect("second snapshot reads");
    assert!(
        again.failed_jobs().is_empty() && again.finished_jobs().is_empty(),
        "the stopped job settles completely unreported"
    );
    let requests = server.join().expect("fake server thread");
    assert_eq!(
        request_paths(&requests),
        [
            "/operations/copyfile",
            "/job/stop",
            "/core/stats",
            "/job/status",
            "/core/stats"
        ],
        "the stopped job must not be polled again after settling"
    );
}

#[test]
fn tracked_copy_unknown_to_daemon_is_dropped_without_failing_snapshot() {
    let (endpoint, server) = fake_server_multi(vec![
        http_response("200 OK", r#"{"jobid":9}"#),
        http_response("200 OK", r#"{"transfers":0}"#),
        http_response("500 Internal Server Error", r#"{"error":"job not found"}"#),
        http_response("200 OK", r#"{"transfers":0}"#),
    ]);
    let http = client(endpoint);
    http.operations_copy_file("src:", "a.bin", "/", "dest/a.bin")
        .expect("copy should start");
    let snapshot = http
        .core_transfer_snapshot()
        .expect("an expired daemon job must not fail the snapshot");
    assert!(
        snapshot.finished_jobs().is_empty(),
        "no completion is reported for this job"
    );
    let again = http
        .core_transfer_snapshot()
        .expect("second snapshot reads");
    assert!(
        again.finished_jobs().is_empty(),
        "terminated or unknown jobs stay unreported"
    );
    let requests = server.join().expect("fake server thread");
    assert_eq!(
        request_paths(&requests),
        [
            "/operations/copyfile",
            "/core/stats",
            "/job/status",
            "/core/stats"
        ]
    );
}

#[test]
fn running_tracked_copy_is_not_polled_for_completion() {
    let stats = r#"{"transferring":[{"name":"big.bin","group":"job/2","percentage":50,"bytes":5,"size":10}],"transfers":1}"#;
    let (endpoint, server) = fake_server_multi(vec![
        http_response("200 OK", r#"{"jobid":2}"#),
        http_response("200 OK", stats),
    ]);
    let http = client(endpoint);
    http.operations_copy_file("src:", "big.bin", "/", "dest/big.bin")
        .expect("copy should start");
    let snapshot = http.core_transfer_snapshot().expect("snapshot should read");
    assert_eq!(snapshot.running_jobs(), ["2".to_owned()].as_slice());
    assert!(
        snapshot.finished_jobs().is_empty(),
        "no completion is reported for this job"
    );
    let requests = server.join().expect("fake server thread");
    assert_eq!(
        request_paths(&requests),
        ["/operations/copyfile", "/core/stats"],
        "a job visible in transferring needs no status probe"
    );
}

#[test]
fn non_canonical_copy_job_id_is_not_tracked() {
    let (endpoint, server) = fake_server_multi(vec![
        http_response("200 OK", r#"{"jobid":"abc"}"#),
        http_response("200 OK", r#"{"transfers":0}"#),
    ]);
    let http = client(endpoint);
    let outcome = http
        .operations_copy_file("src:", "a.bin", "/", "dest/a.bin")
        .expect("copy should start");
    assert_eq!(
        outcome.job_id(),
        Some("abc"),
        "the outcome echoes the daemon id"
    );
    let snapshot = http.core_transfer_snapshot().expect("snapshot should read");
    assert!(
        snapshot.finished_jobs().is_empty(),
        "no completion is reported for this job"
    );
    let requests = server.join().expect("fake server thread");
    assert_eq!(
        request_paths(&requests),
        ["/operations/copyfile", "/core/stats"],
        "only canonical positive ids enter completion tracking"
    );
}

#[test]
fn transient_probe_failure_keeps_job_tracked_for_next_snapshot() {
    let (endpoint, server) = fake_server_multi(vec![
        http_response("200 OK", r#"{"jobid":5}"#),
        http_response("200 OK", r#"{"transfers":0}"#),
        http_response("500 Internal Server Error", r#"{"error":"boom"}"#),
        http_response("200 OK", r#"{"transfers":0}"#),
        http_response(
            "200 OK",
            r#"{"finished":true,"success":true,"error":"","id":5,"group":"job/5"}"#,
        ),
    ]);
    let http = client(endpoint);
    http.operations_copy_file("src:", "a.bin", "/", "dest/a.bin")
        .expect("copy should start");
    let first = http.core_transfer_snapshot().expect("snapshot should read");
    assert!(
        first.finished_jobs().is_empty(),
        "a failed probe proves nothing either way"
    );
    let second = http
        .core_transfer_snapshot()
        .expect("second snapshot reads");
    assert_eq!(
        second.finished_jobs(),
        ["5".to_owned()].as_slice(),
        "the job stayed tracked and completed on the retry"
    );
    let requests = server.join().expect("fake server thread");
    assert_eq!(
        request_paths(&requests),
        [
            "/operations/copyfile",
            "/core/stats",
            "/job/status",
            "/core/stats",
            "/job/status"
        ]
    );
}

#[test]
fn malformed_status_verdict_drops_job_unreported() {
    let (endpoint, server) = fake_server_multi(vec![
        http_response("200 OK", r#"{"jobid":6}"#),
        http_response("200 OK", r#"{"transfers":0}"#),
        http_response("200 OK", r#"{"success":true}"#),
        http_response("200 OK", r#"{"transfers":0}"#),
    ]);
    let http = client(endpoint);
    http.operations_copy_file("src:", "a.bin", "/", "dest/a.bin")
        .expect("copy should start");
    let snapshot = http.core_transfer_snapshot().expect("snapshot should read");
    assert!(
        snapshot.finished_jobs().is_empty() && snapshot.failed_jobs().is_empty(),
        "a verdict without a boolean finished proves no outcome at all"
    );
    let again = http
        .core_transfer_snapshot()
        .expect("second snapshot reads");
    assert!(
        again.finished_jobs().is_empty(),
        "the malformed job left tracking and is not probed again"
    );
    let requests = server.join().expect("fake server thread");
    assert_eq!(
        request_paths(&requests),
        [
            "/operations/copyfile",
            "/core/stats",
            "/job/status",
            "/core/stats"
        ]
    );
}

#[test]
fn probe_budget_settles_oldest_tracked_jobs_first() {
    let idle_stats = r#"{"transfers":0}"#;
    let finished_ok = r#"{"finished":true,"success":true,"error":""}"#;
    let mut responses: Vec<Vec<u8>> = (11..=20)
        .map(|id| http_response("200 OK", &format!(r#"{{"jobid":{id}}}"#)))
        .collect();
    responses.push(http_response("200 OK", idle_stats));
    for _ in 0..8 {
        responses.push(http_response("200 OK", finished_ok));
    }
    responses.push(http_response("200 OK", idle_stats));
    for _ in 0..2 {
        responses.push(http_response("200 OK", finished_ok));
    }
    let (endpoint, server) = fake_server_multi(responses);
    let http = client(endpoint);
    for _ in 11..=20 {
        http.operations_copy_file("src:", "a.bin", "/", "dest/a.bin")
            .expect("copy should start");
    }
    let first = http.core_transfer_snapshot().expect("first snapshot reads");
    assert_eq!(
        first.finished_jobs(),
        ["11", "12", "13", "14", "15", "16", "17", "18"]
            .map(ToOwned::to_owned)
            .as_slice(),
        "one snapshot probes at most the budget, oldest first"
    );
    let second = http
        .core_transfer_snapshot()
        .expect("second snapshot reads");
    assert_eq!(second.finished_jobs().len(), 10);
    assert_eq!(second.finished_jobs()[9], "20");
    let requests = server.join().expect("fake server thread");
    assert_eq!(requests.len(), 22, "10 copies + 2 stats + 10 probes");
    assert_eq!(
        request_paths(&requests)
            .iter()
            .filter(|path| path.as_str() == "/job/status")
            .count(),
        10
    );
}

#[test]
fn leading_zero_copy_id_normalizes_and_reissue_clears_completion() {
    let transferring = r#"{"transferring":[{"name":"a.bin","group":"job/7","percentage":10,"bytes":1,"size":10}],"transfers":1}"#;
    let (endpoint, server) = fake_server_multi(vec![
        http_response("200 OK", r#"{"jobid":"007"}"#),
        http_response("200 OK", r#"{"transfers":0}"#),
        http_response(
            "200 OK",
            r#"{"finished":true,"success":true,"error":"","id":7,"group":"job/7"}"#,
        ),
        http_response("200 OK", r#"{"jobid":7}"#),
        http_response("200 OK", transferring),
    ]);
    let http = client(endpoint);
    http.operations_copy_file("src:", "a.bin", "/", "dest/a.bin")
        .expect("copy should start");
    let snapshot = http.core_transfer_snapshot().expect("snapshot should read");
    assert_eq!(
        snapshot.finished_jobs(),
        ["7".to_owned()].as_slice(),
        "the leading-zero spelling is the same job as 7"
    );

    // The daemon restarted and reissued id 7 to a new copy: it is running
    // again, so the earlier completion must no longer be reported.
    http.operations_copy_file("src:", "a.bin", "/", "dest/a.bin")
        .expect("second copy should start");
    let again = http
        .core_transfer_snapshot()
        .expect("second snapshot reads");
    assert_eq!(again.running_jobs(), ["7".to_owned()].as_slice());
    assert!(
        again.finished_jobs().is_empty(),
        "a reissued id is not still completed"
    );

    let requests = server.join().expect("fake server thread");
    let probe = String::from_utf8_lossy(&requests[2]);
    assert!(
        probe.contains("\"jobid\":7"),
        "normalized probe id: {probe}"
    );
    assert_eq!(
        request_paths(&requests),
        [
            "/operations/copyfile",
            "/core/stats",
            "/job/status",
            "/operations/copyfile",
            "/core/stats"
        ]
    );
}

#[test]
fn job_stop_posts_numeric_job_id() {
    let (endpoint, server) = fake_server_multi(vec![http_response("200 OK", "{}")]);
    client(endpoint).job_stop("7").expect("stop should succeed");
    let requests = server.join().expect("fake server thread");
    let request = String::from_utf8(requests[0].clone()).expect("UTF-8 request");
    assert!(request.starts_with("POST /job/stop "), "{request}");
    assert!(request.contains("\"jobid\":7"), "{request}");
}

#[test]
fn about_returns_none_without_feature_and_never_calls_about() {
    let (endpoint, server) = fake_server_multi(vec![http_response(
        "200 OK",
        r#"{"name":"gdrive:","features":{"About":false}}"#,
    )]);
    let quota = client(endpoint)
        .operations_about("gdrive:")
        .expect("about gate should decode");
    assert_eq!(quota, None);
    let requests = server.join().expect("fake server thread");
    assert_eq!(
        requests.len(),
        1,
        "about must not be called without the feature"
    );
}

#[test]
fn about_returns_measures_when_feature_present() {
    let (endpoint, server) = fake_server_multi(vec![
        http_response("200 OK", r#"{"name":"gdrive:","features":{"About":true}}"#),
        http_response(
            "200 OK",
            r#"{"total":1000,"used":400,"free":600,"trashed":10,"objects":3}"#,
        ),
    ]);
    let quota = client(endpoint)
        .operations_about("gdrive:")
        .expect("about should decode")
        .expect("quota present when feature exists");
    assert_eq!(
        quota,
        RemoteQuota::new(Some(1000), Some(400), Some(600), Some(10), Some(3))
    );
    let requests = server.join().expect("fake server thread");
    assert_eq!(requests.len(), 2);
    let second = String::from_utf8(requests[1].clone()).expect("UTF-8 request");
    assert!(second.starts_with("POST /operations/about "), "{second}");
}

#[test]
fn about_feature_does_not_leak_across_remotes() {
    // SC-004 (spec 006): a successful quota read for one remote must never
    // lend its About feature to another remote backed by the same client.
    let (endpoint, server) = fake_server_multi(vec![
        http_response("200 OK", r#"{"name":"gdrive:","features":{"About":true}}"#),
        http_response("200 OK", r#"{"total":1000,"used":400}"#),
        http_response("200 OK", r#"{"name":"local:","features":{"About":false}}"#),
    ]);
    let client = client(endpoint);
    let first = client
        .operations_about("gdrive:")
        .expect("first about should decode")
        .expect("gdrive: has the About feature");
    assert_eq!(first.total(), Some(1000));
    let second = client
        .operations_about("local:")
        .expect("second about gate should decode");
    assert_eq!(second, None, "local: has no About feature");
    let requests = server.join().expect("fake server thread");
    assert_eq!(
        requests.len(),
        3,
        "fsinfo+about for gdrive:, fsinfo only for local:"
    );
    let joined = String::from_utf8_lossy(&requests.concat()).into_owned();
    assert_eq!(
        joined.matches("/operations/about ").count(),
        1,
        "about endpoint must be called for gdrive: only: {joined}"
    );
    assert_eq!(
        joined.matches("local:").count(),
        1,
        "local: must appear only in its fsinfo probe: {joined}"
    );
}

#[test]
fn public_link_with_expire_forwards_expire_field() {
    let (endpoint, server) = fake_server_multi(vec![http_response(
        "200 OK",
        r#"{"url":"https://example.invalid/x"}"#,
    )]);
    let client = client(endpoint);
    client.record_expire_proof("gdrive:", true);
    let url = client
        .operations_public_link_with_expire("gdrive:", "a.jpg", "168h")
        .expect("expiring link should decode");
    assert_eq!(url, "https://example.invalid/x");
    let requests = server.join().expect("fake server thread");
    let request = String::from_utf8(requests[0].clone()).expect("UTF-8 request");
    assert!(request.contains("\"expire\":\"168h\""), "{request}");
}

#[test]
fn in_memory_parity_surface_records_and_reports() {
    let config = RcConfig::new(
        "http://127.0.0.1:5572",
        BindMode::AuthenticatedLoopback,
        true,
    );
    let mut client = InMemoryRcClient::new(config, Vec::new());
    client.set_transfer_snapshot(TransferSnapshot::new(
        vec![TransferView::new("a.jpg", Some(10), Some(1), Some(10))],
        vec!["1".to_owned()],
        Vec::new(),
    ));
    client.set_quota(
        "gdrive:",
        RemoteQuota::new(Some(10), Some(4), Some(6), None, Some(2)),
    );

    let first = block_on(client.copy_file("gdrive:", "a.jpg", "/", "dest/a.jpg"))
        .expect("copy should record");
    let second = block_on(client.copy_file("gdrive:", "b.jpg", "/", "dest/b.jpg"))
        .expect("copy should record");
    assert_eq!(first.job_id(), Some("1"));
    assert_eq!(second.job_id(), Some("2"));
    assert_eq!(client.copy_requests().len(), 2);

    let snapshot = block_on(client.transfer_snapshot()).expect("snapshot should read");
    assert_eq!(snapshot.running_jobs(), ["1".to_owned()].as_slice());

    block_on(client.stop_job("1")).expect("stop should record");
    assert_eq!(client.stopped_jobs(), ["1".to_owned()]);
    assert_eq!(
        block_on(client.stop_job("zzz")),
        Err(rclone_domain::StatusError::Unavailable),
        "unknown job must be refused by the fake"
    );
    let cloned = client.clone();
    assert_eq!(cloned.copy_requests().len(), 2);
    assert_eq!(cloned.stopped_jobs(), ["1".to_owned()]);

    let quota = block_on(client.remote_quota("gdrive:")).expect("quota should read");
    assert_eq!(quota.as_ref().map(RemoteQuota::total), Some(Some(10)));
    let missing = block_on(client.remote_quota("local:")).expect("quota should read");
    assert_eq!(missing, None);
}

#[test]
fn about_feature_is_cached_across_calls() {
    let about_body = r#"{"total":1000,"used":400,"free":600,"trashed":10,"objects":3}"#;
    let (endpoint, server) = fake_server_multi(vec![
        http_response("200 OK", r#"{"name":"gdrive:","features":{"About":true}}"#),
        http_response("200 OK", about_body),
        http_response("200 OK", about_body),
    ]);
    let client = client(endpoint);
    let first = client
        .operations_about("gdrive:")
        .expect("first about should decode");
    let second = client
        .operations_about("gdrive:")
        .expect("second about should decode");
    assert_eq!(first, second);
    let requests = server.join().expect("fake server thread");
    assert_eq!(
        requests.len(),
        3,
        "second about call must reuse the cached fsinfo feature"
    );
    let first_request = String::from_utf8(requests[0].clone()).expect("UTF-8 request");
    assert!(
        first_request.starts_with("POST /operations/fsinfo "),
        "{first_request}"
    );
}

#[test]
fn job_stop_posts_string_job_id_verbatim() {
    let (endpoint, server) = fake_server_multi(vec![http_response("200 OK", "{}")]);
    client(endpoint)
        .job_stop("abc")
        .expect("stop should succeed");
    let requests = server.join().expect("fake server thread");
    let request = String::from_utf8(requests[0].clone()).expect("UTF-8 request");
    assert!(request.contains("\"jobid\":\"abc\""), "{request}");
}

#[test]
fn job_stop_rejects_empty_id_without_rpc() {
    let config = RcConfig::new("http://127.0.0.1:1", BindMode::AuthenticatedLoopback, true);
    let client = HttpRcClient::new(config, "u", "p", RcContractConfig::Fork);
    assert_eq!(
        client.job_stop(""),
        Err(rclone_domain::StatusError::Unavailable)
    );
}
