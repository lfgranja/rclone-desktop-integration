//! Regression: the real rclone RC daemon answers `/config/listremotes` with
//! `Transfer-Encoding: chunked` once the JSON grows past Go's buffering
//! threshold (~2 KiB), which is an ordinary configuration with many remotes.
//! The adapter must de-frame the chunked body before decoding JSON.
//!
//! The fake servers are loopback `TcpListener`s and the futures are polled
//! locally, so the test needs no runtime or HTTP dependency.

use std::future::Future;
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use rclone_domain::{BindMode, ManagedPath, RcClient, RcConfig, StatusError};
use rclone_infra::{HttpRcClient, RcContractConfig};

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

/// Reads the request headers and exactly `Content-Length` body bytes so the
/// client never blocks on a full socket buffer.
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

/// Mirrors rclone's Go HTTP server: no `Content-Length`, chunked framing with
/// a small chunk per write.
fn chunked_response(payload: &str) -> Vec<u8> {
    let mut response = b"HTTP/1.1 200 OK\r\n\
Content-Type: application/json\r\n\
Transfer-Encoding: chunked\r\n\
Connection: close\r\n\r\n"
        .to_vec();
    for chunk in payload.as_bytes().chunks(7) {
        response.extend_from_slice(format!("{:x}\r\n", chunk.len()).as_bytes());
        response.extend_from_slice(chunk);
        response.extend_from_slice(b"\r\n");
    }
    response.extend_from_slice(b"0\r\n\r\n");
    response
}

fn client_for(endpoint: String) -> HttpRcClient {
    HttpRcClient::new(
        RcConfig::new(endpoint, BindMode::AuthenticatedLoopback, true),
        "u",
        "p",
        RcContractConfig::Fork,
    )
}

#[test]
fn list_remotes_decodes_a_chunked_response() {
    let payload = r#"{"remotes":["alpha","beta","gamma"]}"#;
    let (endpoint, server) = fake_server(chunked_response(payload));
    let client = client_for(endpoint);

    let remotes = block_on(client.list_remotes()).expect("chunked listremotes should decode");
    assert_eq!(remotes, ["alpha", "beta", "gamma"]);

    let request =
        String::from_utf8(server.join().expect("fake server thread")).expect("UTF-8 request");
    assert!(
        request.starts_with("POST /config/listremotes "),
        "{request}"
    );
}

#[test]
fn query_status_decodes_a_chunked_response() {
    let payload = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/contract/status_fork.json"
    ));
    let (endpoint, server) = fake_server(chunked_response(payload));
    let client = client_for(endpoint);

    let paths = [ManagedPath::new("/mnt/rclone/a/local-available.txt")];
    let statuses = block_on(client.query_status(&paths)).expect("chunked status should decode");
    assert_eq!(statuses.len(), 20);
    server.join().expect("fake server thread");
}

#[test]
fn chunk_extensions_are_accepted() {
    let mut response = b"HTTP/1.1 200 OK\r\n\
Transfer-Encoding: chunked\r\n\
Connection: close\r\n\r\n"
        .to_vec();
    response.extend_from_slice(b"7;name=value\r\n{\"remot\r\n");
    response.extend_from_slice(b"e\r\nes\":[\"alpha\"]}\r\n");
    response.extend_from_slice(b"0\r\n\r\n");
    let (endpoint, _server) = fake_server(response);
    let client = client_for(endpoint);

    let remotes = block_on(client.list_remotes()).expect("chunk extensions should decode");
    assert_eq!(remotes, ["alpha"]);
}

#[test]
fn malformed_chunk_size_is_unavailable() {
    let response = b"HTTP/1.1 200 OK\r\n\
Transfer-Encoding: chunked\r\n\
Connection: close\r\n\r\n\
zz\r\n{}\r\n0\r\n\r\n"
        .to_vec();
    let (endpoint, _server) = fake_server(response);
    let client = client_for(endpoint);

    assert_eq!(
        block_on(client.list_remotes()),
        Err(StatusError::Unavailable)
    );
}
