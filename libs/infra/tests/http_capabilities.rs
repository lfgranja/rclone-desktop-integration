//! Behavioural tests for `/rc/list` and `/operations/fsinfo` in the HTTP RC
//! adapter (spec 019).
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
fn rc_list_reads_the_method_paths_and_pins_the_endpoint() {
    let (endpoint, server) = fake_server(http_response(
        "200 OK",
        r#"{"commands":[{"Path":"core/transferred","Title":"x"},{"Path":"mount/unmountall"},{"Title":"no-path"}]}"#,
    ));
    let client = client(endpoint);
    let methods =
        block_on(async { client.rc_list_methods().await }).expect("a valid list must decode");
    assert_eq!(
        methods,
        vec!["core/transferred".to_owned(), "mount/unmountall".to_owned()]
    );
    let request = server.join().expect("server must finish");
    let text = String::from_utf8_lossy(&request);
    assert!(
        text.contains("POST /rc/list "),
        "endpoint must be pinned: {text}"
    );
    assert!(text.trim_end().ends_with("{}"), "no parameters: {text}");
}

#[test]
fn rc_list_without_commands_is_unavailable() {
    let (endpoint, server) = fake_server(http_response("200 OK", "{}"));
    let client = client(endpoint);
    let result = block_on(async { client.rc_list_methods().await });
    assert!(matches!(result, Err(StatusError::Unavailable)));
    let _ = server.join();
}

#[test]
fn fsinfo_keeps_only_enabled_features_and_the_hashes() {
    let (endpoint, server) = fake_server(http_response(
        "200 OK",
        r#"{"Name":"local","Root":"/tmp","Features":{"Move":true,"Copy":false,"IsLocal":true},"Hashes":["md5","sha1"]}"#,
    ));
    let client = client(endpoint);
    let features =
        block_on(async { client.fs_info("/tmp").await }).expect("valid fsinfo must decode");
    assert_eq!(features.name(), "local");
    assert!(features.has_feature("Move"));
    assert!(!features.has_feature("Copy"));
    assert!(features.features().contains("IsLocal"));
    assert!(features.hashes().contains("sha1"));
    let request = server.join().expect("server must finish");
    let text = String::from_utf8_lossy(&request);
    assert!(
        text.contains("POST /operations/fsinfo "),
        "endpoint must be pinned: {text}"
    );
    assert!(text.contains("\"fs\":\"/tmp\""), "fs must be sent: {text}");
}

#[test]
fn fsinfo_without_name_is_unavailable() {
    let (endpoint, server) = fake_server(http_response("200 OK", "{}"));
    let client = client(endpoint);
    let result = block_on(async { client.fs_info("/tmp").await });
    assert!(matches!(result, Err(StatusError::Unavailable)));
    let _ = server.join();
}
