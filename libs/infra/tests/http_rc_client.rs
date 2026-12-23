//! Behavioural tests for the stubbed HTTP RC adapter.
//!
//! Landing 1 captures the assertion RED: `query_status` answers `Unavailable`,
//! so the success, 401, invalid-config and empty-path cases fail until the
//! transport lands. No async runtime or HTTP dependency is needed: the fake
//! servers are loopback `TcpListener`s and futures are polled locally.

use std::future::Future;
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use rclone_domain::{BindMode, CanonicalState, ManagedPath, RcClient, RcConfig, StatusError};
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

#[test]
fn http_rc_client_query_status_returns_canonical_fork_statuses() {
    let payload = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/contract/status_fork.json"
    ));
    let (endpoint, server) = fake_server(http_response("200 OK", payload));
    let config = RcConfig::new(endpoint, BindMode::AuthenticatedLoopback, true);
    let client = HttpRcClient::new(config, "u", "p", RcContractConfig::Fork);

    let paths = [ManagedPath::new("/mnt/rclone/a/local-available.txt")];
    let statuses = block_on(client.query_status(&paths))
        .expect("fork payload should decode into canonical statuses");

    let request =
        String::from_utf8(server.join().expect("fake server thread")).expect("UTF-8 request");
    assert!(request.starts_with("POST /vfs/file-status "), "{request}");
    assert!(request.contains("Authorization: Basic dTpw"), "{request}");
    assert!(request.contains("\"paths\""), "{request}");

    assert_eq!(statuses.len(), 20, "{statuses:?}");
    assert_eq!(statuses[0].state(), CanonicalState::LocalAvailable);
}

#[test]
fn http_rc_client_maps_401_to_unauthorized() {
    let (endpoint, _server) = fake_server(http_response("401 Unauthorized", "{}"));
    let config = RcConfig::new(endpoint, BindMode::AuthenticatedLoopback, true);
    let client = HttpRcClient::new(config, "u", "wrong", RcContractConfig::Fork);

    let paths = [ManagedPath::new("/mnt/rclone/a/local-available.txt")];
    let result = block_on(client.query_status(&paths));
    assert_eq!(result, Err(StatusError::Unauthorized));
}

#[test]
fn http_rc_client_rejects_non_loopback_without_auth_without_connecting() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback listener");
    listener.set_nonblocking(true).expect("set nonblocking");
    let port = listener.local_addr().expect("local address").port();
    let config = RcConfig::new(
        format!("http://192.0.2.1:{port}"),
        BindMode::Loopback,
        false,
    );
    let client = HttpRcClient::new(config, "u", "p", RcContractConfig::Fork);

    assert!(matches!(
        client.validate(),
        Err(StatusError::InvalidConfig { .. })
    ));

    let paths = [ManagedPath::new("/mnt/rclone/a/local-available.txt")];
    let result = block_on(client.query_status(&paths));
    assert!(
        matches!(result, Err(StatusError::InvalidConfig { .. })),
        "invalid config must be rejected before IO, got {result:?}"
    );
    assert!(
        matches!(&listener.accept(), Err(error) if error.kind() == io::ErrorKind::WouldBlock),
        "no connection should be attempted"
    );
}

#[test]
fn http_rc_client_debug_redacts_credential() {
    let config = RcConfig::new(
        "http://127.0.0.1:5572",
        BindMode::AuthenticatedLoopback,
        true,
    );
    let client = HttpRcClient::new(config, "u", "p", RcContractConfig::Fork);

    let debug = format!("{client:?}");
    assert!(debug.contains("HttpRcClient"), "{debug}");
    assert!(!debug.contains("u:p"), "{debug}");
    assert!(!debug.contains("dTpw"), "{debug}");
}

#[test]
fn http_rc_client_query_status_with_empty_paths_sends_empty_array() {
    let (endpoint, server) = fake_server(http_response("200 OK", "{\"paths\": []}"));
    let config = RcConfig::new(endpoint, BindMode::AuthenticatedLoopback, true);
    let client = HttpRcClient::new(config, "u", "p", RcContractConfig::Fork);

    let statuses = block_on(client.query_status(&[])).expect("empty payload should decode");
    assert!(statuses.is_empty(), "{statuses:?}");

    let request =
        String::from_utf8(server.join().expect("fake server thread")).expect("UTF-8 request");
    assert!(
        request.contains("\"paths\":[]") || request.contains("\"paths\": []"),
        "{request}"
    );
}
