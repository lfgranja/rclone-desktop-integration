//! Behavioural tests for the spec-006 RC primitives in the HTTP adapter:
//! `/operations/copyfile`, `/core/stats` + `/job/list`, `/job/stop`,
//! `/operations/about` (gated by the `About` fsinfo feature) and the dormant
//! expire-aware public-link variant. Fake servers are loopback
//! `TcpListener`s, mirroring `http_overlay_actions.rs`.

use std::future::Future;
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::task::{Context, Poll, Waker};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use rclone_domain::{BindMode, RcClient, RcConfig, RemoteQuota, TransferSnapshot, TransferView};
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
fn transfer_snapshot_merges_stats_and_jobs() {
    let stats = r#"{"transferring":[{"name":"a.jpg","percentage":42.5,"bytes":420,"size":1000}]}"#;
    let jobs = r#"{"running":[7],"finished":[3,"x"]}"#;
    let (endpoint, server) = fake_server_multi(vec![
        http_response("200 OK", stats),
        http_response("200 OK", jobs),
    ]);
    let snapshot = client(endpoint)
        .core_transfer_snapshot()
        .expect("snapshot should decode");
    assert_eq!(
        snapshot.transferring(),
        [TransferView::new("a.jpg", Some(42), Some(420), Some(1000))].as_slice()
    );
    assert_eq!(snapshot.running_jobs(), ["7".to_owned()].as_slice());
    assert_eq!(
        snapshot.finished_jobs(),
        ["3".to_owned(), "x".to_owned()].as_slice()
    );
    let requests = server.join().expect("fake server thread");
    assert_eq!(requests.len(), 2);
    let first = String::from_utf8(requests[0].clone()).expect("UTF-8 request");
    let second = String::from_utf8(requests[1].clone()).expect("UTF-8 request");
    assert!(first.starts_with("POST /core/stats "), "{first}");
    assert!(second.starts_with("POST /job/list "), "{second}");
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
