//! Behavioural tests for the file-maintenance endpoints in the HTTP RC
//! adapter (spec 021).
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

use rclone_domain::{BindMode, RcClient, RcConfig, StatusError};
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

fn http_response(status: &str, body: &str) -> Vec<u8> {
    format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
    .into_bytes()
}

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

fn client(endpoint: String) -> HttpRcClient {
    let config = RcConfig::new(endpoint, BindMode::AuthenticatedLoopback, true);
    HttpRcClient::new(config, "u", "p", RcContractConfig::Fork)
}

#[test]
fn check_reports_the_daemon_lists_and_pins_the_endpoint() {
    let (endpoint, server) = fake_server(http_response(
        "200 OK",
        r#"{"hashType":"md5","success":false,"status":"1 differences found","differ":["a.txt"],"missingOnSrc":["b.txt"],"missingOnDst":["c.txt"],"error":[]}"#,
    ));
    let client = client(endpoint);
    let report = block_on(async { client.operations_check("demo:src", "demo:dst").await })
        .expect("a valid report must decode");
    assert_eq!(report.hash_type(), "md5");
    assert!(!report.success());
    assert_eq!(report.differ(), ["a.txt"]);
    assert_eq!(report.missing_on_src(), ["b.txt"]);
    assert_eq!(report.missing_on_dst(), ["c.txt"]);
    assert!(!report.is_clean());
    let request = server.join().expect("server must finish");
    let text = String::from_utf8_lossy(&request);
    assert!(
        text.contains("POST /operations/check "),
        "endpoint must be pinned: {text}"
    );
    assert!(
        text.contains("\"srcFs\":\"demo:src\""),
        "srcFs must be sent: {text}"
    );
    assert!(
        text.contains("\"dstFs\":\"demo:dst\""),
        "dstFs must be sent: {text}"
    );
}

#[test]
fn check_without_status_is_unavailable() {
    let (endpoint, server) = fake_server(http_response("200 OK", "{}"));
    let client = client(endpoint);
    let result = block_on(async { client.operations_check("a:", "b:").await });
    assert!(matches!(result, Err(StatusError::Unavailable)));
    let _ = server.join();
}

#[test]
fn hashsum_parses_lines_and_rejects_malformed_ones() {
    let (endpoint, server) = fake_server(http_response(
        "200 OK",
        r#"{"hashType":"md5","hashsum":["d41d8cd98f00b204e9800998ecf8427e  a.txt","malformed","   b.txt"]}"#,
    ));
    let client = client(endpoint);
    let lines = block_on(async { client.operations_hashsum("demo:", "md5").await })
        .expect("a valid hashsum must decode");
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].hash(), "d41d8cd98f00b204e9800998ecf8427e");
    assert_eq!(lines[0].path(), "a.txt");
    let request = server.join().expect("server must finish");
    let text = String::from_utf8_lossy(&request);
    assert!(
        text.contains("POST /operations/hashsum "),
        "endpoint must be pinned: {text}"
    );
    assert!(
        text.contains("\"hashType\":\"md5\""),
        "hashType must be sent: {text}"
    );
}

#[test]
fn size_reports_totals() {
    let (endpoint, server) = fake_server(http_response(
        "200 OK",
        r#"{"count":4,"bytes":51,"sizeless":2}"#,
    ));
    let client = client(endpoint);
    let measure = block_on(async { client.operations_size("demo:").await })
        .expect("a valid size must decode");
    assert_eq!(measure.count(), 4);
    assert_eq!(measure.bytes(), 51);
    assert_eq!(measure.sizeless(), 2);
    let request = server.join().expect("server must finish");
    let text = String::from_utf8_lossy(&request);
    assert!(
        text.contains("POST /operations/size "),
        "endpoint must be pinned: {text}"
    );
}

#[test]
fn public_link_unlink_asks_for_unlink() {
    let (endpoint, server) = fake_server(http_response("200 OK", "{}"));
    let client = client(endpoint);
    block_on(async { client.public_link_unlink("demo:", "a.txt").await })
        .expect("a 200 answer must succeed");
    let request = server.join().expect("server must finish");
    let text = String::from_utf8_lossy(&request);
    assert!(
        text.contains("POST /operations/publiclink "),
        "endpoint must be pinned: {text}"
    );
    assert!(
        text.contains("\"unlink\":true"),
        "unlink must be requested: {text}"
    );
}
