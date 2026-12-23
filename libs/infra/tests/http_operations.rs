//! Behavioural tests for the `operations/*` and async copy endpoints in the HTTP
//! RC adapter (spec 020).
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

use rclone_domain::{BindMode, RcClient, RcConfig};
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
fn operations_list_decodes_entries_and_skips_mistyped_ones() {
    let (endpoint, server) = fake_server(http_response(
        "200 OK",
        r#"{"list":[
            {"Path":"a.txt","Name":"a.txt","Size":6,"IsDir":false},
            {"Path":"dir","Name":"dir","Size":0,"IsDir":true},
            {"Name":"no-path","Size":1},
            {"Path":"bad-size","Name":"bad-size","Size":-1},
            {"Path":"sub","Name":"sub","Size":-1,"IsDir":true},
            {"Path":"bad-isdir","Name":"bad-isdir","Size":1,"IsDir":"yes"}
        ]}"#,
    ));
    let client = client(endpoint);
    let entries = block_on(async { client.operations_list("demo:", "sub").await })
        .expect("a valid listing must decode");
    assert_eq!(entries.len(), 3);
    assert_eq!(entries[0].name(), "a.txt");
    assert_eq!(entries[0].size(), 6);
    assert!(entries[1].is_dir());
    assert_eq!(entries[2].name(), "sub");
    assert_eq!(entries[2].size(), 0);
    let request = server.join().expect("server must finish");
    let text = String::from_utf8_lossy(&request);
    assert!(
        text.contains("POST /operations/list "),
        "endpoint must be pinned: {text}"
    );
    assert!(text.contains("\"fs\":\"demo:\""), "fs must be sent: {text}");
    assert!(
        text.contains("\"remote\":\"sub\""),
        "remote must be sent: {text}"
    );
}

#[test]
fn operations_stat_reads_the_item() {
    let (endpoint, server) = fake_server(http_response(
        "200 OK",
        r#"{"item":{"Path":"a.txt","Name":"a.txt","Size":6,"IsDir":false}}"#,
    ));
    let client = client(endpoint);
    let entry = block_on(async { client.operations_stat("demo:", "a.txt").await })
        .expect("a valid stat must decode");
    assert_eq!(entry.path(), "a.txt");
    let request = server.join().expect("server must finish");
    let text = String::from_utf8_lossy(&request);
    assert!(
        text.contains("POST /operations/stat "),
        "endpoint must be pinned: {text}"
    );
}

#[test]
fn operations_mkdir_is_pinned() {
    let (endpoint, server) = fake_server(http_response("200 OK", "{}"));
    let client = client(endpoint);
    block_on(async { client.operations_mkdir("demo:", "new").await })
        .expect("a 200 answer must succeed");
    let request = server.join().expect("server must finish");
    let text = String::from_utf8_lossy(&request);
    assert!(
        text.contains("POST /operations/mkdir "),
        "endpoint must be pinned: {text}"
    );
    assert!(
        text.contains("\"remote\":\"new\""),
        "remote must be sent: {text}"
    );
}

#[test]
fn operations_movefile_sends_all_four_fields() {
    let (endpoint, server) = fake_server(http_response("200 OK", "{}"));
    let client = client(endpoint);
    block_on(async { client.operations_movefile("a:", "x", "b:", "y").await })
        .expect("a 200 answer must succeed");
    let request = server.join().expect("server must finish");
    let text = String::from_utf8_lossy(&request);
    assert!(
        text.contains("POST /operations/movefile "),
        "endpoint must be pinned: {text}"
    );
    for field in [
        "\"srcFs\":\"a:\"",
        "\"srcRemote\":\"x\"",
        "\"dstFs\":\"b:\"",
        "\"dstRemote\":\"y\"",
    ] {
        assert!(text.contains(field), "{field} must be sent: {text}");
    }
}

#[test]
fn operations_delete_is_pinned() {
    let (endpoint, server) = fake_server(http_response("200 OK", "{}"));
    let client = client(endpoint);
    block_on(async { client.operations_delete("demo:", "a.txt").await })
        .expect("a 200 answer must succeed");
    let request = server.join().expect("server must finish");
    let text = String::from_utf8_lossy(&request);
    assert!(
        text.contains("POST /operations/delete "),
        "endpoint must be pinned: {text}"
    );
}

#[test]
fn sync_copy_starts_an_async_job() {
    let (endpoint, server) = fake_server(http_response("200 OK", "{}"));
    let client = client(endpoint);
    block_on(async { client.sync_copy_async("demo:src", "demo:dst").await })
        .expect("a 200 answer must succeed");
    let request = server.join().expect("server must finish");
    let text = String::from_utf8_lossy(&request);
    assert!(
        text.contains("POST /sync/copy "),
        "endpoint must be pinned: {text}"
    );
    assert!(
        text.contains("\"_async\":true"),
        "the copy must be async: {text}"
    );
}
