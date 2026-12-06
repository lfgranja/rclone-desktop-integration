//! Wire-level batching and latency proof (cycle 051, SC-001/SC-007).
//!
//! The domain tests prove the batching *plan* against a fake source. This
//! suite proves the same invariant at the HTTP boundary: a counting fake
//! server observes the real `HttpRcClient` requests issued by
//! `StatusService`, asserting that 10,000 visible paths collapse to exactly
//! four requests of 50 (never one per file) and that a 100-path cycle
//! completes well inside the 5 s budget. The fake answers instantly on
//! loopback, so latencies here are a transport floor — p95 against a real
//! VFS change remains unverified and is not claimed.

use std::future::Future;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use rclone_domain::service::{BatchCoalescer, RetryPolicy, StatusService};
use rclone_domain::{BindMode, ManagedPath, PathClassifier, RcConfig};
use rclone_infra::{HttpRcClient, RcContractConfig};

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

fn drive_paths(count: usize) -> Vec<ManagedPath> {
    (0..count)
        .map(|i| ManagedPath::new(format!("/mnt/drive/file-{i:05}.txt")))
        .collect()
}

/// Builds one fork-contract response body covering exactly `paths`.
fn fork_payload(paths: &[String]) -> String {
    let entries: Vec<String> = paths
        .iter()
        .map(|path| {
            format!(
                "{{\"path\":\"{path}\",\"mount_id\":\"drive\",\
                 \"statuses\":{{\"local\":true}},\"stale\":false,\"observed_at\":1,\"generation\":1}}"
            )
        })
        .collect();
    format!("{{\"paths\":[{}]}}", entries.join(","))
}

/// Extracts the requested `/mnt/...` path strings from a request body.
/// Test-only scan: the client sends a flat JSON array of path strings.
fn requested_paths(request: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(request);
    let mut paths = Vec::new();
    let mut rest = text.as_ref();
    while let Some(start) = rest.find("\"/mnt/") {
        let after = &rest[start + 1..];
        if let Some(end) = after.find('"') {
            paths.push(after[..end].to_owned());
            rest = &after[end + 1..];
        } else {
            break;
        }
    }
    paths
}

/// Reads one HTTP request (headers plus Content-Length body) best-effort.
fn read_request(stream: &mut TcpStream) -> Vec<u8> {
    let mut buf = vec![0u8; 8192];
    let mut request = Vec::new();
    loop {
        match stream.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                request.extend_from_slice(&buf[..n]);
                if let Some(header_end) =
                    request.windows(4).position(|window| window == b"\r\n\r\n")
                {
                    let headers = String::from_utf8_lossy(&request[..header_end]);
                    let expected = headers.lines().find_map(|line| {
                        let (name, value) = line.split_once(':')?;
                        if name.trim().eq_ignore_ascii_case("content-length") {
                            value.trim().parse::<usize>().ok()
                        } else {
                            None
                        }
                    });
                    if let Some(body_len) = expected {
                        if request.len() >= header_end + 4 + body_len {
                            break;
                        }
                    }
                }
            }
        }
    }
    request
}

/// Starts a fake fork-contract server answering `expected` requests, each
/// time echoing statuses only for the paths that request asked about.
/// Returns the endpoint, the observed-request counter and the server thread.
type CountingServer = (
    String,
    Arc<AtomicUsize>,
    Arc<Mutex<Vec<usize>>>,
    JoinHandle<()>,
);

fn counting_server(expected: usize) -> CountingServer {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind fake server");
    let endpoint = format!(
        "http://127.0.0.1:{}",
        listener.local_addr().expect("local addr").port()
    );
    listener
        .set_nonblocking(true)
        .expect("nonblocking listener");
    let counter = Arc::new(AtomicUsize::new(0));
    let server_counter = Arc::clone(&counter);
    let batch_sizes = Arc::new(Mutex::new(Vec::new()));
    let server_sizes = Arc::clone(&batch_sizes);
    let handle = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut served = 0usize;
        while served < expected && Instant::now() < deadline {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                    let request = read_request(&mut stream);
                    server_counter.fetch_add(1, Ordering::SeqCst);
                    let asked = requested_paths(&request);
                    if let Ok(mut sizes) = server_sizes.lock() {
                        sizes.push(asked.len());
                    }
                    let payload = fork_payload(&asked);
                    let response = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\
                         Content-Length: {}\r\nConnection: close\r\n\r\n{}",
                        payload.len(),
                        payload
                    );
                    let _ = stream.write_all(response.as_bytes());
                    served += 1;
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }
    });
    (endpoint, counter, batch_sizes, handle)
}

fn service_for(endpoint: &str) -> (HttpRcClient, PathClassifier) {
    let client = HttpRcClient::new(
        RcConfig::new(endpoint.to_owned(), BindMode::AuthenticatedLoopback, true),
        "u",
        "p",
        RcContractConfig::Fork,
    );
    let classifier = PathClassifier::new(vec![(PathBuf::from("/mnt/drive"), "drive".to_owned())]);
    (client, classifier)
}

#[test]
fn wire_batching_ten_thousand_paths_is_four_requests() {
    let paths = drive_paths(10_000);
    let (endpoint, counter, batch_sizes, server) = counting_server(4);
    let (client, classifier) = service_for(&endpoint);
    let service = StatusService::new(
        &client,
        &classifier,
        BatchCoalescer::default(),
        RetryPolicy::default(),
    );

    let started = Instant::now();
    let report = block_on(service.query(&paths, 10));
    let elapsed = started.elapsed();
    server.join().expect("fake server thread");

    assert_eq!(
        counter.load(Ordering::SeqCst),
        4,
        "10k visible paths must collapse to four batched HTTP requests"
    );
    assert_eq!(
        batch_sizes.lock().expect("batch sizes lock").as_slice(),
        [50, 50, 50, 50],
        "every wire request must carry exactly one 50-path batch"
    );
    assert_eq!(
        report.statuses().len(),
        200,
        "at most 4×50 statuses are presented per cycle"
    );
    assert!(
        elapsed < Duration::from_secs(5),
        "10k-path cycle exceeded the 5s budget against an instant fake: {elapsed:?}"
    );
    println!("wire_batching 10k paths: requests=4 presented=200 elapsed={elapsed:?}");
}

#[test]
fn wire_latency_hundred_paths_three_repetitions() {
    let paths = drive_paths(100);
    // 100 paths = 2 batches per cycle, three cycles.
    let (endpoint, counter, batch_sizes, server) = counting_server(6);
    let (client, classifier) = service_for(&endpoint);
    let service = StatusService::new(
        &client,
        &classifier,
        BatchCoalescer::default(),
        RetryPolicy::default(),
    );

    for rep in 0..3 {
        let started = Instant::now();
        let report = block_on(service.query(&paths, 10));
        let elapsed = started.elapsed();
        assert_eq!(
            report.statuses().len(),
            100,
            "rep {rep} must present every queried path"
        );
        assert_eq!(
            report.retry_delays_ms().len(),
            0,
            "rep {rep} must be served by real responses, not retry synthetics"
        );
        assert!(
            elapsed < Duration::from_secs(5),
            "rep {rep} exceeded the 5s transport budget: {elapsed:?}"
        );
        println!("wire_latency rep {rep}: presented=100 elapsed={elapsed:?}");
    }
    server.join().expect("fake server thread");

    assert_eq!(
        counter.load(Ordering::SeqCst),
        6,
        "three cycles of 100 paths must be two batched requests each"
    );
    assert_eq!(
        batch_sizes.lock().expect("batch sizes lock").as_slice(),
        [50, 50, 50, 50, 50, 50],
        "every wire request must carry exactly one 50-path batch"
    );
}
