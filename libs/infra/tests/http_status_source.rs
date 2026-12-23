//! Integration coverage for `StatusSource` over the HTTP RC adapter.
//!
//! The loopback fake serves the canonical fork fixture, so these tests prove
//! that a real `StatusService` can pull current statuses through
//! `HttpRcClient`. No async runtime or HTTP dependency is needed: the server is
//! a `TcpListener` and the futures are polled locally.

use std::future::Future;
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use rclone_domain::service::{BatchCoalescer, RetryPolicy, StatusService};
use rclone_domain::{
    BindMode, CanonicalState, ManagedPath, PathClassifier, RcConfig, StatusSource,
};
use rclone_infra::{HttpRcClient, RcContractConfig};

const FORK_FIXTURE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/contract/status_fork.json"
));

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

/// Serves one request on an ephemeral loopback port and returns its bytes.
///
/// The thread gives up after two seconds so a client that never connects
/// cannot leave it blocked forever.
fn fake_server(response: Vec<u8>) -> (String, JoinHandle<Vec<u8>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback listener");
    listener.set_nonblocking(true).expect("set nonblocking");
    let address = listener.local_addr().expect("local address");
    let endpoint = format!("http://{address}");
    let handle = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut stream = loop {
            match listener.accept() {
                Ok((stream, _)) => break stream,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    if Instant::now() >= deadline {
                        return Vec::new();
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
        let request = read_request(&mut stream);
        stream.write_all(&response).expect("write response");
        request
    });
    (endpoint, handle)
}

/// All paths in the fork fixture, so a source that filters by request still
/// returns the full canonical set.
fn fork_paths() -> Vec<ManagedPath> {
    let value: serde_json::Value = serde_json::from_str(FORK_FIXTURE).expect("valid fork fixture");
    value
        .get("paths")
        .and_then(serde_json::Value::as_array)
        .expect("fork fixture has a paths array")
        .iter()
        .map(|entry| {
            ManagedPath::new(
                entry
                    .get("path")
                    .and_then(serde_json::Value::as_str)
                    .expect("fork fixture path is a string"),
            )
        })
        .collect()
}

#[test]
fn http_status_source_query_returns_canonical_fork_statuses() {
    let (endpoint, server) = fake_server(http_response("200 OK", FORK_FIXTURE));
    let config = RcConfig::new(endpoint, BindMode::AuthenticatedLoopback, true);
    let client = HttpRcClient::new(config, "u", "p", RcContractConfig::Fork);

    let paths = fork_paths();
    let statuses = match block_on(StatusSource::query(&client, &paths)) {
        Ok(statuses) => statuses,
        Err(error) => panic!("fork payload should decode into canonical statuses: {error}"),
    };

    assert_eq!(statuses.len(), 20, "{statuses:?}");
    assert_eq!(statuses[0].path(), &paths[0]);
    assert_eq!(statuses[0].state(), CanonicalState::LocalAvailable);
    assert_eq!(statuses[1].state(), CanonicalState::RemoteOnly);
    assert_eq!(statuses[4].state(), CanonicalState::Uploading);
    assert_eq!(statuses[4].percentage(), Some(75));
    assert!(statuses[6].stale(), "fork staleness must survive decoding");

    let request =
        String::from_utf8(server.join().expect("fake server thread")).expect("UTF-8 request");
    assert!(request.starts_with("POST /vfs/file-status "), "{request}");
    assert!(request.contains("Authorization: Basic dTpw"), "{request}");
}

#[test]
fn http_status_source_powers_status_service_without_retry_delay() {
    const NOW: u64 = 100;

    let (endpoint, server) = fake_server(http_response("200 OK", FORK_FIXTURE));
    let config = RcConfig::new(endpoint, BindMode::AuthenticatedLoopback, true);
    let client = HttpRcClient::new(config, "u", "p", RcContractConfig::Fork);
    let classifier =
        PathClassifier::new([(PathBuf::from("/mnt/rclone/a"), String::from("mount-a"))]);
    let service = StatusService::new(
        &client,
        &classifier,
        BatchCoalescer::default(),
        RetryPolicy::default(),
    );

    let paths = [
        ManagedPath::new("/mnt/rclone/a/local-available.txt"),
        ManagedPath::new("/mnt/rclone/a/remote-only.txt"),
        ManagedPath::new("/mnt/rclone/a/uploading.txt"),
    ];
    let report = block_on(service.query(&paths, NOW));

    assert!(report.retry_delays_ms().is_empty(), "{report:?}");
    let statuses = report.statuses();

    let expected = [
        (&paths[0], CanonicalState::LocalAvailable, None),
        (&paths[1], CanonicalState::RemoteOnly, None),
        (&paths[2], CanonicalState::Uploading, Some(75)),
    ];
    for (path, state, percentage) in expected {
        let status = statuses
            .iter()
            .find(|status| status.path() == path)
            .unwrap_or_else(|| panic!("missing requested path {path:?}: {statuses:?}"));
        assert_eq!(status.state(), state, "path={path:?}");
        assert_eq!(status.percentage(), percentage, "path={path:?}");
    }
    assert!(
        statuses.iter().all(|status| status.is_current_as_of(NOW)),
        "{statuses:?}"
    );

    let request =
        String::from_utf8(server.join().expect("fake server thread")).expect("UTF-8 request");
    assert!(request.starts_with("POST /vfs/file-status "), "{request}");
}
