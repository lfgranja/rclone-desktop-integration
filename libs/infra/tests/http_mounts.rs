//! Behavioural tests for `/mount/listmounts` decoding in the HTTP RC adapter.
//!
//! The fake servers are loopback `TcpListener`s and futures are polled
//! locally, mirroring `http_rc_client.rs`, so no async runtime or HTTP
//! dependency is needed.

use std::future::Future;
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use rclone_domain::{BindMode, RcClient, RcConfig, StatusError};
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

/// Builds a client pointed at the fake endpoint.
fn client(endpoint: String) -> HttpRcClient {
    let config = RcConfig::new(endpoint, BindMode::AuthenticatedLoopback, true);
    HttpRcClient::new(config, "u", "p", RcContractConfig::Fork)
}

#[test]
fn list_mounts_decodes_capitalised_payload() {
    let payload = r#"{"mountPoints":[{"Fs":"gdrive:photos","MountPoint":"/mnt/photos"},{"Fs":"s3:bucket","MountPoint":"/mnt/bucket"}]}"#;
    let (endpoint, server) = fake_server(http_response("200 OK", payload));

    let mounts = block_on(client(endpoint).list_mounts()).expect("payload should decode");

    let request =
        String::from_utf8(server.join().expect("fake server thread")).expect("UTF-8 request");
    assert!(request.starts_with("POST /mount/listmounts "), "{request}");

    assert_eq!(mounts.len(), 2, "{mounts:?}");
    assert_eq!(mounts[0].fs(), "gdrive:photos");
    assert_eq!(mounts[0].mount_point(), "/mnt/photos");
    assert_eq!(mounts[0].remote_name(), "gdrive");
    assert_eq!(mounts[1].fs(), "s3:bucket");
    assert_eq!(mounts[1].mount_point(), "/mnt/bucket");
    assert_eq!(mounts[1].remote_name(), "s3");
}

#[test]
fn list_mounts_with_empty_array_returns_no_entries() {
    let (endpoint, server) = fake_server(http_response("200 OK", r#"{"mountPoints":[]}"#));

    let mounts = block_on(client(endpoint).list_mounts()).expect("empty array should decode");
    assert!(mounts.is_empty(), "{mounts:?}");

    let request =
        String::from_utf8(server.join().expect("fake server thread")).expect("UTF-8 request");
    assert!(request.starts_with("POST /mount/listmounts "), "{request}");
}

#[test]
fn list_mounts_without_fs_is_unavailable() {
    let (endpoint, _server) = fake_server(http_response(
        "200 OK",
        r#"{"mountPoints":[{"MountPoint":"/mnt/x"}]}"#,
    ));

    let result = block_on(client(endpoint).list_mounts());
    assert_eq!(result, Err(StatusError::Unavailable));
}

#[test]
fn list_mounts_decodes_lowercase_keys_and_defaults_mount_point() {
    let payload =
        r#"{"mountPoints":[{"fs":"gdrive:photos","mountPoint":"/mnt/photos"},{"fs":"s3:bucket"}]}"#;
    let (endpoint, _server) = fake_server(http_response("200 OK", payload));

    let mounts = block_on(client(endpoint).list_mounts()).expect("lowercase keys should decode");

    assert_eq!(mounts.len(), 2, "{mounts:?}");
    assert_eq!(mounts[0].fs(), "gdrive:photos");
    assert_eq!(mounts[0].mount_point(), "/mnt/photos");
    assert_eq!(mounts[1].fs(), "s3:bucket");
    assert!(mounts[1].mount_point().is_empty(), "{mounts:?}");
}
