//! Behavioural tests for the spec-005 RC action endpoints in the HTTP
//! adapter: `/vfs/refresh`, `/operations/fsinfo` and `/operations/publiclink`.
//! Fake servers are loopback `TcpListener`s, mirroring `http_mounts.rs`.

use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use rclone_domain::{BindMode, RcConfig, StatusError};
use rclone_infra::{HttpRcClient, RcContractConfig};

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
fn vfs_refresh_posts_fs_and_dir() {
    let (endpoint, server) = fake_server(http_response("200 OK", "{}"));
    client(endpoint)
        .vfs_refresh("gdrive:photos", "2026")
        .expect("refresh should succeed");
    let request =
        String::from_utf8(server.join().expect("fake server thread")).expect("UTF-8 request");
    assert!(request.starts_with("POST /vfs/refresh "), "{request}");
    assert!(request.contains("\"fs\":\"gdrive:photos\""), "{request}");
    assert!(request.contains("\"dir\":\"2026\""), "{request}");
}

#[test]
fn fsinfo_reads_public_link_feature() {
    let payload = r#"{"name":"gdrive:","features":{"PublicLink":true}}"#;
    let (endpoint, server) = fake_server(http_response("200 OK", payload));
    let supported = client(endpoint)
        .operations_fsinfo_public_link("gdrive:")
        .expect("fsinfo should decode");
    assert!(supported);
    let request =
        String::from_utf8(server.join().expect("fake server thread")).expect("UTF-8 request");
    assert!(request.starts_with("POST /operations/fsinfo "), "{request}");
}

#[test]
fn fsinfo_without_feature_reads_as_unsupported() {
    let payload = r#"{"name":"local:","features":{"About":true}}"#;
    let (endpoint, server) = fake_server(http_response("200 OK", payload));
    let supported = client(endpoint)
        .operations_fsinfo_public_link("local:")
        .expect("fsinfo should decode");
    assert!(!supported);
    server.join().expect("fake server thread");
}

#[test]
fn public_link_returns_url() {
    let payload = r#"{"url":"https://example.invalid/shared/abc"}"#;
    let (endpoint, server) = fake_server(http_response("200 OK", payload));
    let url = client(endpoint)
        .operations_public_link("gdrive:", "2026/a.txt")
        .expect("public link should decode");
    assert_eq!(url, "https://example.invalid/shared/abc");
    let request =
        String::from_utf8(server.join().expect("fake server thread")).expect("UTF-8 request");
    assert!(
        request.starts_with("POST /operations/publiclink "),
        "{request}"
    );
    assert!(request.contains("\"remote\":\"2026/a.txt\""), "{request}");
}

#[test]
fn public_link_with_control_chars_is_unavailable() {
    // A newline inside the URL would forge extra protocol lines on the
    // broker socket; the client must reject it instead of returning it.
    let payload = r#"{"url":"https://example.invalid/x\nINJECT"}"#;
    let (endpoint, server) = fake_server(http_response("200 OK", payload));
    let result = client(endpoint).operations_public_link("gdrive:", "a.txt");
    assert_eq!(result, Err(StatusError::Unavailable));
    server.join().expect("fake server thread");
}

#[test]
fn public_link_without_url_is_unavailable() {
    let (endpoint, server) = fake_server(http_response("200 OK", "{}"));
    let result = client(endpoint).operations_public_link("gdrive:", "a.txt");
    assert_eq!(result, Err(StatusError::Unavailable));
    server.join().expect("fake server thread");
}
