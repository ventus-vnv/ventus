//! The test backend of the supervision's tests, `path@protocol@tests/supervision.rs`: a real
//! process whose misbehaviours are chosen from its argv. It uses the crate's public API alone.
//!
//! Every mode first writes `started <pid>` on its standard error. The first argument is the mode:
//!
//! - `normal`: serves the protocol, and exits at the end of its input;
//! - `cwd`: writes `cwd <its working directory>` on its standard error, then serves as `normal`;
//! - `silent`: never answers `initialize`; reads its input to its end, then exits;
//! - `refuse`: answers every request, whatever its method, with -32001, `supported` being
//!   `0.0-test`, since the serving loop, built with the supervision's own protocol version, never
//!   refuses it;
//! - `bad-reply`: answers every request, whatever its method, with the result `{"name": 1}`, which
//!   is no reply to `initialize`;
//! - `crash <n>`: serves as `normal`, and exits with status 3 on reading its `n`th request after
//!   `initialize`;
//! - `ignore-eof`: serves as `normal`, then keeps running after the end of its input;
//! - `ignore-term`: blocks SIGTERM on Unix, then behaves as `ignore-eof`;
//! - `checking`: reads its input on a thread of its own; after reading a request it waits 100 ms
//!   and answers with the error -32603 if another request arrived meanwhile, or if its `id` was
//!   already used; otherwise it answers `initialize` with its reply, and any other request with
//!   its params;
//! - `holder`: starts a child, this binary in the mode `sleep`, which inherits its standard error
//!   alone, writes `child <pid>` on its standard error, then serves as `normal`;
//! - `stdout-holder`: starts a child, this binary in the mode `sleep`, which inherits its standard
//!   output alone, writes `child <pid>` on its standard error, then serves as `crash 1`;
//! - `sleep`: sleeps 30 seconds, then exits;
//! - `eof-log`: serves as `normal`, then writes 100 000 lines `x`, then `end of input`, on its
//!   standard error and exits;
//! - `flood`: writes empty lines on its standard output without end, and answers nothing.
//!
//! The modes `silent`, `refuse`, `bad-reply`, `checking`, `sleep` and `flood` do not run the
//! serving loop. Every other mode serves these methods: `echo`, which answers its params; `pid`,
//! which answers the process's id; `log`, which writes each string of its param `lines` as a line
//! on standard error and answers null; `garbage`, which writes the line `this is not a message` on
//! standard output before it answers null; `fail`, which answers the error -32603 with the data
//! `failed on demand`; and `stray-after`, which answers null, then writes the line `stray line` on
//! standard output 100 ms later.

use std::collections::HashSet;
use std::io::{self, BufRead, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, TryRecvError};
use std::thread;
use std::time::Duration;

use serde_json::{json, Value};
use ventus_protocol::message::{write_message, ErrorCode, ErrorObject, Request, Response};
use ventus_protocol::{
    serve, Backend, Capabilities, HandlerError, InitializeParams, InitializeResult, Role,
};

/// The line the mode `garbage`'s method writes on standard output.
const GARBAGE: &str = "this is not a message";

struct TestBackend {
    /// The number of the request, after `initialize`, on which the process exits.
    crash_on: Option<u64>,
    handled: u64,
}

fn reply() -> InitializeResult {
    InitializeResult {
        name: "test-backend".to_owned(),
        version: "1.2.3".to_owned(),
        roles: vec![Role::Project, Role::Comparator],
        capabilities: Capabilities::default(),
    }
}

impl Backend for TestBackend {
    fn initialize(&mut self, _params: InitializeParams) -> InitializeResult {
        reply()
    }

    fn handle(&mut self, method: &str, params: Value) -> Result<Value, HandlerError> {
        self.handled += 1;
        if self.crash_on == Some(self.handled) {
            std::process::exit(3);
        }
        match method {
            "echo" => Ok(params),
            "pid" => Ok(json!(std::process::id())),
            "log" => {
                let mut stderr = io::stderr().lock();
                for line in params["lines"].as_array().into_iter().flatten() {
                    let line = line.as_str().unwrap_or_default();
                    writeln!(stderr, "{line}")
                        .map_err(|e| HandlerError::Internal(e.to_string()))?;
                }
                Ok(Value::Null)
            }
            "garbage" => {
                let mut stdout = io::stdout().lock();
                writeln!(stdout, "{GARBAGE}")
                    .and_then(|()| stdout.flush())
                    .map_err(|e| HandlerError::Internal(e.to_string()))?;
                Ok(Value::Null)
            }
            "fail" => Err(HandlerError::Internal("failed on demand".to_owned())),
            "stray-after" => {
                thread::spawn(|| {
                    thread::sleep(Duration::from_millis(100));
                    let mut stdout = io::stdout().lock();
                    let _ = writeln!(stdout, "stray line").and_then(|()| stdout.flush());
                });
                Ok(Value::Null)
            }
            _ => Err(HandlerError::MethodNotFound),
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = args.first().map_or("normal", String::as_str);
    eprintln!("started {}", std::process::id());
    match mode {
        "holder" => {
            // The child is meant to outlive this process, holding its standard error open, so
            // it is never waited for.
            #[expect(clippy::zombie_processes, reason = "the child outlives the backend")]
            let child = Command::new(std::env::current_exe().expect("the binary's path"))
                .arg("sleep")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::inherit())
                .spawn()
                .expect("spawning the child");
            eprintln!("child {}", child.id());
            run_serve(None);
        }
        "stdout-holder" => {
            // As in `holder`, the child outlives this process, here holding its standard output.
            #[expect(clippy::zombie_processes, reason = "the child outlives the backend")]
            let child = Command::new(std::env::current_exe().expect("the binary's path"))
                .arg("sleep")
                .stdin(Stdio::null())
                .stdout(Stdio::inherit())
                .stderr(Stdio::null())
                .spawn()
                .expect("spawning the child");
            eprintln!("child {}", child.id());
            run_serve(Some(1));
        }
        "sleep" => thread::sleep(Duration::from_secs(30)),
        "eof-log" => {
            run_serve(None);
            // Many short lines fill the pipe, so that copying what is left in it once the process
            // has ended takes some time, then the last line.
            let mut stderr = io::stderr().lock();
            for _ in 0..100_000 {
                let _ = stderr.write_all(b"x\n");
            }
            let _ = writeln!(stderr, "end of input");
        }
        "flood" => {
            let mut stdout = io::stdout().lock();
            while stdout.write_all(&[b'\n'; 4096]).is_ok() {}
        }
        "bad-reply" => answer_each(|_| Ok(json!({ "name": 1 }))),
        "silent" => {
            // Reads to the end of the input, answering nothing.
            io::copy(&mut io::stdin().lock(), &mut io::sink()).expect("reading stdin");
        }
        "refuse" => refuse(),
        "checking" => checking(),
        "cwd" => {
            let cwd = std::env::current_dir().expect("the working directory is readable");
            eprintln!("cwd {}", cwd.display());
            run_serve(None);
        }
        "crash" => {
            let n = args
                .get(1)
                .and_then(|n| n.parse().ok())
                .expect("crash takes the number of the request it exits on");
            run_serve(Some(n));
        }
        "ignore-eof" => {
            run_serve(None);
            sleep_forever();
        }
        "ignore-term" => {
            #[cfg(unix)]
            {
                use nix::sys::signal::{SigSet, Signal};
                let mut set = SigSet::empty();
                set.add(Signal::SIGTERM);
                // The process has one thread, so SIGTERM stays pending and never ends it.
                set.thread_block().expect("blocking SIGTERM");
            }
            run_serve(None);
            sleep_forever();
        }
        _ => run_serve(None),
    }
}

fn run_serve(crash_on: Option<u64>) {
    let mut backend = TestBackend {
        crash_on,
        handled: 0,
    };
    // `io::stdout()` unlocked, so that the method `garbage` can write on it between answers.
    serve(io::stdin().lock(), io::stdout(), &mut backend).expect("serving");
}

fn sleep_forever() -> ! {
    loop {
        thread::sleep(Duration::from_secs(3600));
    }
}

/// Answers every request with -32001, as a backend of another protocol version would.
fn refuse() {
    answer_each(|request| {
        let requested = request
            .params
            .as_ref()
            .and_then(|params| params.get("protocol"))
            .cloned()
            .unwrap_or(Value::Null);
        let data = json!({ "supported": "0.0-test", "requested": requested });
        Err(ErrorCode::ProtocolVersionRefused.error(Some(data)))
    });
}

/// Answers every line that is a request, whatever its method, with what `answer` gives, until the
/// end of the input.
fn answer_each(answer: impl Fn(&Request) -> Result<Value, ErrorObject>) {
    let mut stdout = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let line = line.expect("reading stdin");
        let Some(request) = serde_json::from_str(&line)
            .ok()
            .and_then(Request::from_value)
        else {
            continue;
        };
        let outcome = answer(&request);
        let response = Response {
            id: request.id.unwrap_or(Value::Null),
            outcome,
        };
        write_message(&mut stdout, &response).expect("writing");
    }
}

/// The checking mode: answers each request after 100 ms, with an error if another request arrived
/// in that time, or if its `id` was already used.
fn checking() {
    let (sender, lines) = mpsc::channel();
    thread::spawn(move || {
        for line in io::stdin().lock().lines() {
            let Ok(line) = line else { return };
            if sender.send(line).is_err() {
                return;
            }
        }
    });
    let mut stdout = io::stdout().lock();
    let mut pending = None;
    let mut ids = HashSet::new();
    loop {
        let line = match pending.take() {
            Some(line) => line,
            None => match lines.recv() {
                Ok(line) => line,
                Err(_) => return,
            },
        };
        let Some(request) = serde_json::from_str(&line)
            .ok()
            .and_then(Request::from_value)
        else {
            continue;
        };
        thread::sleep(Duration::from_millis(100));
        let overlapped = match lines.try_recv() {
            Ok(next) => {
                pending = Some(next);
                true
            }
            Err(TryRecvError::Empty | TryRecvError::Disconnected) => false,
        };
        let id = request.id.clone().unwrap_or(Value::Null);
        let reused = !ids.insert(id.to_string());
        let outcome = if overlapped {
            Err(ErrorCode::InternalError.error(Some(json!(
                "a second request arrived while one was in flight"
            ))))
        } else if reused {
            Err(ErrorCode::InternalError.error(Some(json!("an id was used twice"))))
        } else if request.method == "initialize" {
            Ok(serde_json::to_value(reply()).expect("the reply serialises"))
        } else {
            Ok(request.params.unwrap_or(Value::Null))
        };
        let response = Response {
            id: request.id.unwrap_or(Value::Null),
            outcome,
        };
        write_message(&mut stdout, &response).expect("writing");
    }
}
