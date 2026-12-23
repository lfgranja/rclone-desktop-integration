//! Behavioural tests for `/options/info` and `/mount/mount` with options in
//! the HTTP RC adapter (spec 014).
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

use rclone_domain::{
    set_option, BindMode, MountBlock, MountGuards, MountOptionType, MountOptionsDraft, RcClient,
    RcConfig, StatusError,
};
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

const SCHEMA: &str = r#"{
  "mount": [
    {"Name":"allow-other","FieldName":"AllowOther","Type":"bool","Default":false,"DefaultStr":"false","Help":"Allow access by other users","Advanced":false,"Sensitive":false},
    {"Name":"read-only","FieldName":"ReadOnly","Type":"bool","Default":false,"DefaultStr":"false","Help":"Mount read only","Advanced":false,"Sensitive":false},
    {"Name":"debug-fuse","FieldName":"DebugFUSE","Type":"bool","Default":false,"DefaultStr":"false","Help":"Debug","Advanced":true,"Sensitive":false}
  ],
  "vfs": [
    {"Name":"vfs_cache_mode","FieldName":"CacheMode","Type":"CacheMode","Default":0,"DefaultStr":"off","Help":"Cache mode","Advanced":false,"Sensitive":false,"Examples":[{"Value":"off","Help":""},{"Value":"minimal","Help":""},{"Value":"writes","Help":""},{"Value":"full","Help":""}]},
    {"Name":"vfs-cache-max-size","FieldName":"CacheMaxSize","Type":"SizeSuffix","Default":"off","DefaultStr":"off","Help":"Max cache size","Advanced":false,"Sensitive":false},
    {"Name":"vfs-cache-poll-interval","FieldName":"CachePollInterval","Type":"Duration","Default":"1m0s","DefaultStr":"1m0s","Help":"Poll interval","Advanced":true,"Sensitive":false},
    {"Name":"vfs-read-chunk-size-limit","FieldName":"ChunkSizeLimit","Type":"Weird","Default":0,"DefaultStr":"0","Help":"Unknown type","Advanced":true,"Sensitive":false},
    {"Name":"vfs-password","FieldName":"Password","Type":"string","Default":"","DefaultStr":"","Help":"Secret","Advanced":true,"Sensitive":true}
  ]
}"#;

#[test]
fn schema_decodes_both_blocks_with_types_and_flags() {
    let (endpoint, server) = fake_server(http_response("200 OK", SCHEMA));

    let schema = block_on(client(endpoint).mount_options_schema()).expect("schema decodes");

    let request =
        String::from_utf8(server.join().expect("fake server thread")).expect("UTF-8 request");
    assert!(request.starts_with("POST /options/info "), "{request}");
    assert!(request.contains("\"blocks\":\"vfs,mount\""), "{request}");

    assert_eq!(schema.vfs().len(), 5);
    assert_eq!(schema.mount().len(), 3);
    let cache = &schema.vfs()[0];
    assert_eq!(cache.name(), "vfs_cache_mode");
    assert_eq!(cache.field_name(), "CacheMode");
    assert_eq!(cache.kind(), MountOptionType::Enum);
    assert_eq!(cache.examples(), ["off", "minimal", "writes", "full"]);
    assert_eq!(schema.vfs()[2].kind(), MountOptionType::Duration);
    assert_eq!(schema.vfs()[3].kind(), MountOptionType::Unknown);
    assert!(schema.vfs()[4].sensitive());
    assert!(!schema.vfs()[4].is_exposable());
    assert!(schema.mount()[2].advanced());
    assert!(
        !schema.mount()[2].is_exposable(),
        "debug-fuse is never exposed"
    );
}

#[test]
fn schema_without_a_block_is_unavailable() {
    let (endpoint, _server) = fake_server(http_response("200 OK", r#"{"vfs":[]}"#));

    assert_eq!(
        block_on(client(endpoint).mount_options_schema()),
        Err(StatusError::Unavailable)
    );
}

#[test]
fn schema_option_without_field_name_is_unavailable() {
    let (endpoint, _server) = fake_server(http_response(
        "200 OK",
        r#"{"vfs":[{"Name":"x","Type":"bool"}],"mount":[]}"#,
    ));

    assert_eq!(
        block_on(client(endpoint).mount_options_schema()),
        Err(StatusError::Unavailable)
    );
}

#[test]
fn mount_with_options_sends_field_names_only_in_the_nested_blocks() {
    let (endpoint, server) = fake_server(http_response("200 OK", "{}"));
    let http = client(endpoint);
    let schema = {
        let (schema_endpoint, _s) = fake_server(http_response("200 OK", SCHEMA));
        block_on(client(schema_endpoint).mount_options_schema()).expect("schema")
    };
    let cache = schema
        .vfs()
        .iter()
        .find(|option| option.field_name() == "CacheMode")
        .expect("cache mode");
    let mut draft = MountOptionsDraft::new();
    set_option(
        &mut draft,
        MountBlock::Vfs,
        cache,
        "writes",
        MountGuards::default(),
    )
    .expect("valid cache mode");

    block_on(http.mount_remote_with_options("gdrive", "/mnt/g", &draft)).expect("mount accepted");

    let request =
        String::from_utf8(server.join().expect("fake server thread")).expect("UTF-8 request");
    assert!(request.starts_with("POST /mount/mount "), "{request}");
    assert!(
        request.contains("\"vfsOpt\":{\"CacheMode\":\"writes\"}"),
        "{request}"
    );
    assert!(
        !request.contains("mountOpt"),
        "empty block is not sent: {request}"
    );
    assert!(
        !request.contains("vfs_cache_mode"),
        "CLI name never sent: {request}"
    );
}

#[test]
fn mount_with_empty_draft_sends_no_option_blocks() {
    let (endpoint, server) = fake_server(http_response("200 OK", "{}"));

    block_on(client(endpoint).mount_remote_with_options(
        "gdrive",
        "/mnt/g",
        &MountOptionsDraft::new(),
    ))
    .expect("mount accepted");

    let request =
        String::from_utf8(server.join().expect("fake server thread")).expect("UTF-8 request");
    assert!(!request.contains("vfsOpt"), "{request}");
    assert!(!request.contains("mountOpt"), "{request}");
}
