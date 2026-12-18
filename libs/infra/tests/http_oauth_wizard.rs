//! Behavioural tests for the OAuth wizard plumbing in the HTTP RC
//! adapter (spec 010 tranche 2). The fake daemon is a loopback
//! `TcpListener` scripted to the measured state machine: pre-OAuth
//! questions, then a blocking `*oauth-islocal` continuation that only
//! ends on provider completion (timeout) or `/config/oauthstop`.

use std::collections::BTreeMap;
use std::future::Future;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::pin::Pin;
use std::sync::{Arc, Condvar, Mutex};
use std::task::{Context, Poll, Waker};
use std::thread;
use std::time::Duration;

use rclone_domain::{BindMode, OAuthError, OAuthWizard, RcConfig, WizardStatus};
use rclone_infra::{HttpRcClient, RcContractConfig};

const FAKE_AUTH_URL: &str = "http://127.0.0.1:53682/auth?state=fake";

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

fn step_body(state: &str, option: &str) -> String {
    format!(r#"{{"State":"{state}","Option":{{"Name":"{option}"}},"Result":"","Error":""}}"#)
}

#[derive(Default)]
#[allow(clippy::struct_excessive_bools)] // scripted fake switches, test-only
struct FakeState {
    cancelled: bool,
    pending: bool,
    unsupported: bool,
    delay_first_create: bool,
    delayed_done: bool,
    delay_entered: bool,
    fail_oauth_do: bool,
    requests: Vec<String>,
}

struct Fake {
    state: Mutex<FakeState>,
    released: Condvar,
}

impl Fake {
    fn record(&self, text: String) {
        let mut state = self.state.lock().expect("fake lock");
        state.requests.push(text);
    }

    fn handle(&self, mut stream: TcpStream) {
        let raw = read_request(&mut stream);
        let text = String::from_utf8_lossy(&raw).into_owned();
        self.record(text.clone());
        let response = if text.contains("POST /config/oauthstop") {
            let mut state = self.state.lock().expect("fake lock");
            state.cancelled = true;
            self.released.notify_all();
            http_response("200 OK", "{}")
        } else if text.contains("POST /config/listremotes") {
            http_response("200 OK", r#"{"remotes":["taken"]}"#)
        } else if text.contains("POST /config/oauthstatus") {
            let pending = self.state.lock().expect("fake lock").pending;
            if pending {
                http_response(
                    "200 OK",
                    &format!(r#"{{"status":"running","authUrl":"{FAKE_AUTH_URL}"}}"#),
                )
            } else {
                http_response("200 OK", r#"{"status":"stopped"}"#)
            }
        } else if text.contains("POST /config/delete") {
            http_response("200 OK", "{}")
        } else if text.contains("oauth-islocal") && text.contains("\"continue\":true") {
            {
                let mut state = self.state.lock().expect("fake lock");
                state.pending = true;
            }
            let state = self.state.lock().expect("fake lock");
            let (guard, _) = self
                .released
                .wait_timeout(state, Duration::from_millis(1500))
                .expect("fake condvar");
            let cancelled = guard.cancelled;
            drop(guard);
            let mut state = self.state.lock().expect("fake lock");
            state.pending = false;
            if cancelled {
                http_response(
                    "500 Internal Server Error",
                    r#"{"error":"oauth authentication was cancelled"}"#,
                )
            } else if state.fail_oauth_do {
                http_response("500 Internal Server Error", r#"{"error":"oauth failed"}"#)
            } else {
                http_response("200 OK", "{}")
            }
        } else if text.contains("\"continue\":true") {
            if text.contains("client_id_warning") {
                http_response("200 OK", &step_body("client_id_set", "client_id"))
            } else if text.contains("client_id_set") {
                http_response("200 OK", &step_body("client_secret_set", "client_secret"))
            } else if text.contains("client_secret_set") {
                http_response(
                    "200 OK",
                    &step_body("*oauth-islocal,teamdrive,oauth,", "config_is_local"),
                )
            } else {
                http_response(
                    "200 OK",
                    &step_body("client_id_warning", "config_shared_client_id"),
                )
            }
        } else if text.contains("POST /config/create") {
            let should_delay = {
                let mut state = self.state.lock().expect("fake lock");
                let delayed = state.delay_first_create && !state.delayed_done;
                if delayed {
                    state.delayed_done = true;
                }
                delayed
            };
            if should_delay {
                self.state.lock().expect("fake lock").delay_entered = true;
                thread::sleep(Duration::from_millis(800));
            }
            let unsupported = self.state.lock().expect("fake lock").unsupported;
            if unsupported {
                http_response("200 OK", &step_body("mystery", "unknown_question"))
            } else {
                http_response(
                    "200 OK",
                    &step_body("client_id_warning", "config_shared_client_id"),
                )
            }
        } else {
            http_response("404 Not Found", "{}")
        };
        let _ = stream.write_all(&response);
    }
}

fn serve(fake: Arc<Fake>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind fake daemon");
    let port = listener.local_addr().expect("fake addr").port();
    thread::spawn(move || {
        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    let fake = Arc::clone(&fake);
                    thread::spawn(move || fake.handle(stream));
                }
                Err(_) => break,
            }
        }
    });
    port
}

fn client(port: u16) -> HttpRcClient {
    HttpRcClient::new(
        RcConfig::new(
            format!("http://127.0.0.1:{port}"),
            BindMode::AuthenticatedLoopback,
            true,
        ),
        "user",
        "pass",
        RcContractConfig::Fork,
    )
}

fn empty_params() -> BTreeMap<String, String> {
    BTreeMap::new()
}

#[test]
fn wizard_runs_then_done_and_goes_idle() {
    let fake = Arc::new(Fake {
        state: Mutex::new(FakeState::default()),
        released: Condvar::new(),
    });
    let client = client(serve(Arc::clone(&fake)));

    let url =
        block_on(client.wizard_start("drive1", "drive", &empty_params())).expect("wizard start");
    assert_eq!(url, FAKE_AUTH_URL);

    let recorded = fake.state.lock().expect("fake lock").requests.clone();
    assert!(
        recorded.iter().any(|r| r.contains("config_auth_no_browser")
            && r.contains("oauth-islocal")
            && r.contains("\"continue\":true")),
        "the oauth-do continue body must suppress the daemon-side browser attempt (B2)"
    );

    let status = block_on(client.wizard_status()).expect("wizard status");
    assert_eq!(
        status,
        WizardStatus::Running {
            auth_url: Some(FAKE_AUTH_URL.to_owned())
        }
    );

    let mut final_status = WizardStatus::Running { auth_url: None };
    for _ in 0..80 {
        final_status = block_on(client.wizard_status()).expect("wizard status");
        if !matches!(final_status, WizardStatus::Running { .. }) {
            break;
        }
        thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(final_status, WizardStatus::Done);
    assert_eq!(
        block_on(client.wizard_status()).expect("idle after done"),
        WizardStatus::Idle
    );
}

#[test]
fn wizard_cancel_ends_flow_and_second_cancel_reports_not_running() {
    let fake = Arc::new(Fake {
        state: Mutex::new(FakeState::default()),
        released: Condvar::new(),
    });
    let client = client(serve(Arc::clone(&fake)));

    block_on(client.wizard_start("drive2", "drive", &empty_params())).expect("wizard start");
    block_on(client.wizard_cancel()).expect("wizard cancel");
    assert_eq!(
        block_on(client.wizard_status()).expect("status after cancel"),
        WizardStatus::Idle
    );
    assert_eq!(
        block_on(client.wizard_cancel()),
        Err(OAuthError::NotRunning)
    );
    let recorded = fake.state.lock().expect("fake lock").requests.clone();
    assert!(
        recorded.iter().any(|r| r.contains("POST /config/delete")),
        "cancel must remove the half-created remote section (B3)"
    );
}

#[test]
fn wizard_start_refuses_second_concurrent_flow() {
    let fake = Arc::new(Fake {
        state: Mutex::new(FakeState::default()),
        released: Condvar::new(),
    });
    let client = client(serve(Arc::clone(&fake)));

    block_on(client.wizard_start("drive3", "drive", &empty_params())).expect("wizard start");
    assert_eq!(
        block_on(client.wizard_start("drive4", "drive", &empty_params())),
        Err(OAuthError::AlreadyRunning)
    );
    block_on(client.wizard_cancel()).expect("cleanup cancel");
}

#[test]
fn wizard_unsupported_step_cleans_up_the_half_created_remote() {
    let fake = Arc::new(Fake {
        state: Mutex::new(FakeState {
            unsupported: true,
            ..FakeState::default()
        }),
        released: Condvar::new(),
    });
    let client = client(serve(Arc::clone(&fake)));

    assert_eq!(
        block_on(client.wizard_start("drive5", "drive", &empty_params())),
        Err(OAuthError::UnsupportedStep)
    );
    let recorded = fake.state.lock().expect("fake lock").requests.clone();
    assert!(
        recorded.iter().any(|r| r.contains("POST /config/delete")),
        "unsupported step must delete the half-created remote"
    );
}

#[test]
fn wizard_start_refuses_an_existing_remote_name_without_touching_it() {
    let fake = Arc::new(Fake {
        state: Mutex::new(FakeState::default()),
        released: Condvar::new(),
    });
    let client = client(serve(Arc::clone(&fake)));

    assert_eq!(
        block_on(client.wizard_start("taken", "drive", &empty_params())),
        Err(OAuthError::NameExists)
    );
    let recorded = fake.state.lock().expect("fake lock").requests.clone();
    assert!(
        recorded.iter().all(|r| !r.contains("POST /config/create")),
        "existence refusal must happen before any create call (B3)"
    );
}

#[test]
fn wizard_second_start_during_drive_is_refused() {
    let fake = Arc::new(Fake {
        state: Mutex::new(FakeState {
            delay_first_create: true,
            ..FakeState::default()
        }),
        released: Condvar::new(),
    });
    let client = Arc::new(client(serve(Arc::clone(&fake))));

    let first_client = Arc::clone(&client);
    let first = thread::spawn(move || {
        block_on(first_client.wizard_start("driveX", "drive", &empty_params()))
    });
    // The first start is inside its pre-OAuth drive (delayed create);
    // the slot was reserved before driving, so this must refuse.
    // Rendezvous on the fake's entered flag instead of a fixed sleep.
    for _ in 0..100 {
        if fake.state.lock().expect("fake lock").delay_entered {
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    assert!(fake.state.lock().expect("fake lock").delay_entered);
    assert_eq!(
        block_on(client.wizard_start("driveY", "drive", &empty_params())),
        Err(OAuthError::AlreadyRunning)
    );
    let url = first.join().expect("first start thread");
    assert_eq!(url.expect("first start"), FAKE_AUTH_URL);
    block_on(client.wizard_cancel()).expect("cleanup cancel");
}

#[test]
fn wizard_failed_flow_stops_the_oauth_server_and_removes_the_partial_remote() {
    let fake = Arc::new(Fake {
        state: Mutex::new(FakeState {
            fail_oauth_do: true,
            ..FakeState::default()
        }),
        released: Condvar::new(),
    });
    let client = client(serve(Arc::clone(&fake)));

    block_on(client.wizard_start("drive6", "drive", &empty_params())).expect("wizard start");
    let mut final_status = None;
    for _ in 0..80 {
        match block_on(client.wizard_status()) {
            Ok(WizardStatus::Running { .. }) => thread::sleep(Duration::from_millis(100)),
            Ok(status) => {
                final_status = Some(status);
                break;
            }
            // Port classification when the host happens to hold 53682;
            // the cleanup assertions below still apply.
            Err(_) => break,
        }
    }
    if let Some(status) = final_status {
        assert_eq!(status, WizardStatus::Failed);
    }
    let recorded = fake.state.lock().expect("fake lock").requests.clone();
    assert!(
        recorded
            .iter()
            .any(|r| r.contains("POST /config/oauthstop")),
        "a failed flow must stop the daemon-side OAuth server (spec 011 US2)"
    );
    assert!(
        recorded.iter().any(|r| r.contains("POST /config/delete")),
        "a failed flow must remove the half-created remote (spec 011 US2)"
    );
}
