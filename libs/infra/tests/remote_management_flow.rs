//! RED flow tests for remote management over the rclone RC endpoint.
//!
//! Both cases use a loopback `TcpListener` fake server and a local `block_on`
//! with `Waker::noop()`: no async runtime, HTTP client or new dependency is
//! needed. The current stubs answer `Unavailable` before connecting, so both
//! assertions fail until the RC binding lands.

use std::collections::BTreeMap;
use std::future::Future;
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use rclone_domain::{BindMode, RcClient, RcConfig};
use rclone_infra::{HttpRcClient, RcContractConfig, RemoteConfig};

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
/// The thread gives up after one second so a client that never connects
/// cannot leave it blocked forever.
fn fake_server(response: Vec<u8>) -> (String, JoinHandle<Vec<u8>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback listener");
    listener.set_nonblocking(true).expect("set nonblocking");
    let address = listener.local_addr().expect("local address");
    let endpoint = format!("http://{address}");
    let handle = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(1);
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
        // some platforms (macOS); the reader expects a blocking socket.
        stream.set_nonblocking(false).expect("set blocking");
        stream
            .set_read_timeout(Some(Duration::from_secs(1)))
            .expect("set read timeout");
        let request = read_request(&mut stream);
        stream.write_all(&response).expect("write response");
        request
    });
    (endpoint, handle)
}

/// Builds a client bound to the fake server's loopback endpoint.
fn client_for(endpoint: String) -> HttpRcClient {
    let config = RcConfig::new(endpoint, BindMode::AuthenticatedLoopback, true);
    HttpRcClient::new(config, "u", "p", RcContractConfig::Fork)
}

#[test]
fn list_remotes_parses_config_listremotes_payload() {
    let body = "{\"remotes\":[\"a\",\"b\"]}";
    let (endpoint, server) = fake_server(http_response("200 OK", body));
    let client = client_for(endpoint);

    let remotes = block_on(client.list_remotes()).expect("listremotes should decode");
    assert_eq!(remotes, vec!["a".to_owned(), "b".to_owned()]);

    let request =
        String::from_utf8(server.join().expect("fake server thread")).expect("UTF-8 request");
    assert!(
        request.starts_with("POST /config/listremotes "),
        "{request}"
    );
    assert!(request.contains("Authorization: Basic dTpw"), "{request}");
}

#[test]
fn add_remote_posts_name_type_and_parameters_to_config_create() {
    let (endpoint, server) = fake_server(http_response("200 OK", "{}"));
    let client = client_for(endpoint);
    let parameters = BTreeMap::from([("scope".to_owned(), "drive".to_owned())]);
    let remote = RemoteConfig::new("a".to_owned(), "drive".to_owned(), parameters);

    block_on(client.add_remote(&remote)).expect("config/create should succeed");

    let request =
        String::from_utf8(server.join().expect("fake server thread")).expect("UTF-8 request");
    assert!(request.starts_with("POST /config/create "), "{request}");
    assert!(request.contains("Authorization: Basic dTpw"), "{request}");
    assert!(request.contains("\"name\":\"a\""), "{request}");
    assert!(request.contains("\"type\":\"drive\""), "{request}");
    assert!(request.contains("\"scope\":\"drive\""), "{request}");
}
