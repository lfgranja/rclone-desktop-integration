//! Behavioural tests for `/vfs/list`, `/vfs/stats` and `/core/du` decoding in
//! the HTTP RC adapter (spec 013).
//!
//! The fake servers are loopback `TcpListener`s and futures are polled
//! locally, mirroring `http_mounts.rs`, so no async runtime or HTTP
//! dependency is needed.

use std::future::Future;
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use rclone_domain::{BindMode, RcClient, RcConfig, StatusError, VfsCacheMode};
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
        // Accepted sockets can inherit the listener's non-blocking flag on
        // some platforms (macOS); the reader below expects a blocking socket
        // with a read timeout.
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

/// Builds a client pointed at the fake endpoint.
fn client(endpoint: String) -> HttpRcClient {
    let config = RcConfig::new(endpoint, BindMode::AuthenticatedLoopback, true);
    HttpRcClient::new(config, "u", "p", RcContractConfig::Fork)
}

#[test]
fn vfs_list_decodes_object_and_dedupes_vfses() {
    let payload =
        r#"{"mountPoints":{"gdrive:photos":"/mnt/photos"},"vfses":["gdrive:photos","s3:bucket"]}"#;
    let (endpoint, server) = fake_server(http_response("200 OK", payload));

    let entries = block_on(client(endpoint).vfs_list()).expect("payload should decode");

    let request =
        String::from_utf8(server.join().expect("fake server thread")).expect("UTF-8 request");
    assert!(request.starts_with("POST /vfs/list "), "{request}");

    assert_eq!(entries.len(), 2, "{entries:?}");
    assert_eq!(entries[0].fs(), "gdrive:photos");
    assert_eq!(entries[0].mount_point(), "/mnt/photos");
    assert_eq!(entries[1].fs(), "s3:bucket");
    assert_eq!(entries[1].mount_point(), "");
}

#[test]
fn vfs_list_without_known_keys_is_unavailable() {
    let (endpoint, _server) = fake_server(http_response("200 OK", r#"{"other":1}"#));

    assert_eq!(
        block_on(client(endpoint).vfs_list()),
        Err(StatusError::Unavailable)
    );
}

#[test]
fn vfs_list_with_non_string_mount_point_is_unavailable() {
    let (endpoint, _server) =
        fake_server(http_response("200 OK", r#"{"mountPoints":{"gdrive:":7}}"#));

    assert_eq!(
        block_on(client(endpoint).vfs_list()),
        Err(StatusError::Unavailable)
    );
}

#[test]
fn vfs_stats_maps_every_reported_counter() {
    let payload = r#"{
        "opt": {"CacheMode": 2, "CacheMaxSize": 1048576},
        "metadataCache": {"dirs": 4, "files": 5},
        "diskCache": {
            "path": "/home/u/.cache/rclone/vfs/gdrive",
            "bytesUsed": 2048,
            "files": 3,
            "erroredFiles": 1,
            "uploadsQueued": 2,
            "uploadsInProgress": 1,
            "outOfSpace": false
        }
    }"#;
    let (endpoint, server) = fake_server(http_response("200 OK", payload));

    let stats = block_on(client(endpoint).vfs_stats("gdrive:")).expect("payload should decode");

    let request =
        String::from_utf8(server.join().expect("fake server thread")).expect("UTF-8 request");
    assert!(request.starts_with("POST /vfs/stats "), "{request}");
    assert!(request.contains("\"fs\":\"gdrive:\""), "{request}");

    assert_eq!(stats.cache_mode(), VfsCacheMode::Writes);
    assert_eq!(
        stats.disk_cache_path(),
        Some("/home/u/.cache/rclone/vfs/gdrive")
    );
    assert_eq!(stats.bytes_used(), Some(2048));
    assert_eq!(stats.max_size(), Some(1_048_576));
    assert_eq!(stats.files(), Some(3));
    assert_eq!(stats.errored_files(), Some(1));
    assert_eq!(stats.uploads_queued(), Some(2));
    assert_eq!(stats.uploads_in_progress(), Some(1));
    assert_eq!(stats.metadata_dirs(), Some(4));
    assert_eq!(stats.metadata_files(), Some(5));
    assert_eq!(stats.out_of_space(), Some(false));
}

#[test]
fn vfs_stats_keeps_absent_fields_absent() {
    let (endpoint, _server) = fake_server(http_response("200 OK", r#"{"opt":{}}"#));

    let stats = block_on(client(endpoint).vfs_stats("gdrive:")).expect("empty opt is valid");

    assert_eq!(stats.cache_mode(), VfsCacheMode::Unknown);
    assert_eq!(stats.disk_cache_path(), None);
    assert_eq!(stats.bytes_used(), None);
    assert_eq!(stats.metadata_files(), None);
}

#[test]
fn vfs_stats_without_known_blocks_is_unavailable() {
    let (endpoint, _server) = fake_server(http_response("200 OK", r#"{"inUse":1}"#));

    assert_eq!(
        block_on(client(endpoint).vfs_stats("gdrive:")),
        Err(StatusError::Unavailable)
    );
}

#[test]
fn disk_usage_decodes_the_info_block() {
    let payload = r#"{"dir":"/var/cache","info":{"Free":589,"Available":400,"Total":1024}}"#;
    let (endpoint, server) = fake_server(http_response("200 OK", payload));

    let usage = block_on(client(endpoint).disk_usage("/var/cache")).expect("payload should decode");

    let request =
        String::from_utf8(server.join().expect("fake server thread")).expect("UTF-8 request");
    assert!(request.starts_with("POST /core/du "), "{request}");
    assert!(request.contains("\"dir\":\"/var/cache\""), "{request}");

    assert_eq!(usage.free(), 589);
    assert_eq!(usage.available(), 400);
    assert_eq!(usage.total(), 1024);
}

#[test]
fn disk_usage_with_incomplete_info_is_unavailable() {
    let (endpoint, _server) = fake_server(http_response(
        "200 OK",
        r#"{"info":{"Free":1,"Available":2}}"#,
    ));

    assert_eq!(
        block_on(client(endpoint).disk_usage("/var/cache")),
        Err(StatusError::Unavailable)
    );
}
