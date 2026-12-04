//! The test backend of the supervision's tests, `path@protocol@tests/supervision.rs`: a real
//! process whose misbehaviours are chosen from its argv. It uses the crate's public API alone.
//!
//! Every mode first writes `started <pid>` on its standard error. Every mode that runs the serving
//! loop refuses, with -32003, an option named `refuse` whose value is a string, that string being
//! the reason. The first argument is the mode:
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
//! - `flood`: writes empty lines on its standard output without end, and answers nothing;
//! - `exit-holding-stdin`: answers `initialize`, sleeps 300 ms, reading nothing more, then starts
//!   a child, this binary in the mode `sleep`, which inherits its standard input and its standard
//!   output, writes `child <pid>` on its standard error, and exits with status 3;
//! - `late-answer`: answers `initialize`; on any other request, starts a child, this binary in the
//!   mode `write-answer <id>` with the request's `id`, which inherits its standard output and its
//!   standard error, writes `child <pid>` on its standard error, and exits with status 3;
//! - `write-answer <id>`: sleeps 300 ms, then writes on its standard output the answer to `<id>`,
//!   the result `"late"`.
//!
//! The modes `silent`, `refuse`, `bad-reply`, `checking`, `sleep`, `flood`, `exit-holding-stdin`,
//! `late-answer` and `write-answer` do not run the serving loop. Every other mode serves these methods: `echo`, which answers its params, null where the request
//! has none; `options`, which answers the option values its `initialize` carried; `pid`,
//! which answers the process's id; `log`, which writes each string of its param `lines` as a line
//! on standard error and answers null; `garbage`, which writes the line `this is not a message` on
//! standard output before it answers null; `fail`, which answers the error -32603 with the data
//! `failed on demand`; `stray-after`, which answers null, then writes the line `stray line` on
//! standard output 100 ms later; and `empty-after`, which answers null, then writes an empty line
//! on standard output 100 ms later.

use std::collections::HashSet;
use std::io::{self, BufRead, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, TryRecvError};
use std::thread;
use std::time::Duration;

use serde_json::{json, Value};
use ventus_protocol::message::{write_message, ErrorCode, ErrorObject, Request, Response};
use ventus_protocol::{
    serve, Backend, Capabilities, HandlerError, InitializeParams, InitializeResult, OptionRefusal,
    OptionValue, OptionValues, Role,
};

/// The line the mode `garbage`'s method writes on standard output.
const GARBAGE: &str = "this is not a message";

struct TestBackend {
    /// The number of the request, after `initialize`, on which the process exits.
    crash_on: Option<u64>,
    handled: u64,
    /// The option values the successful `initialize` carried.
    options: OptionValues,
}

fn reply() -> InitializeResult {
    InitializeResult {
        name: "test-backend".to_owned(),
        // The process's id makes the reply of each instance its own, so that a test tells the
        // reply of a restarted instance from the first one's.
        version: format!("1.2.3+{}", std::process::id()),
        role: Role::Project,
        capabilities: Capabilities::default(),
        options: Vec::new(),
        executor: None,
    }
}

impl Backend for TestBackend {
    // An option named `refuse`, whatever the backend declares, is refused with its value as the
    // reason, so that a test sees the values the supervision sends and the refusal -32003.
    fn initialize(&mut self, params: InitializeParams) -> Result<InitializeResult, OptionRefusal> {
        if let Some(OptionValue::String(reason)) = params.options.get("refuse") {
            return Err(OptionRefusal {
                option: "refuse".to_owned(),
                reason: reason.clone(),
            });
        }
        self.options = params.options;
        Ok(reply())
    }

    fn handle(&mut self, method: &str, params: Value) -> Result<Value, HandlerError> {
        self.handled += 1;
        if self.crash_on == Some(self.handled) {
            std::process::exit(3);
        }
        match method {
            "echo" => Ok(params),
            "options" => serde_json::to_value(&self.options)
                .map_err(|e| HandlerError::Internal(e.to_string())),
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
            "empty-after" => {
                thread::spawn(|| {
                    thread::sleep(Duration::from_millis(100));
                    let mut stdout = io::stdout().lock();
                    let _ = writeln!(stdout).and_then(|()| stdout.flush());
                });
                Ok(Value::Null)
            }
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
        "exit-holding-stdin" => {
            answer_initialize();
            // The next request arrives meanwhile, and stays unread.
            thread::sleep(Duration::from_millis(300));
            let child = spawn_sleeper(Stdio::inherit(), Stdio::inherit(), Stdio::null());
            eprintln!("child {}", child.id());
            std::process::exit(3);
        }
        "late-answer" => after_initialize(|request| {
            let id = request.id.clone().unwrap_or(Value::Null);
            let child = Command::new(std::env::current_exe().expect("the binary's path"))
                .args(["write-answer", &id.to_string()])
                .stdin(Stdio::null())
                .stdout(Stdio::inherit())
                .stderr(Stdio::inherit())
                .spawn()
                .expect("spawning the child");
            eprintln!("child {}", child.id());
            std::process::exit(3);
        }),
        "write-answer" => {
            let id: Value = args
                .get(1)
                .and_then(|id| serde_json::from_str(id).ok())
                .expect("write-answer takes the id it answers");
            thread::sleep(Duration::from_millis(300));
            let response = Response {
                id,
                outcome: Ok(json!("late")),
            };
            write_message(&mut io::stdout().lock(), &response).expect("writing");
        }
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
        options: OptionValues::new(),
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

/// Starts this binary in the mode `sleep`, with the given standard streams, and never waits for it:
/// it is meant to outlive this process, holding the streams it inherits.
fn spawn_sleeper(stdin: Stdio, stdout: Stdio, stderr: Stdio) -> std::process::Child {
    Command::new(std::env::current_exe().expect("the binary's path"))
        .arg("sleep")
        .stdin(stdin)
        .stdout(stdout)
        .stderr(stderr)
        .spawn()
        .expect("spawning the child")
}

/// Reads one line, `initialize`, and answers it with the test backend's reply, reading nothing more.
fn answer_initialize() {
    let mut line = String::new();
    io::stdin().read_line(&mut line).expect("reading stdin");
    let request = serde_json::from_str(&line)
        .ok()
        .and_then(Request::from_value)
        .expect("a request");
    let response = Response {
        id: request.id.unwrap_or(Value::Null),
        outcome: Ok(serde_json::to_value(reply()).expect("the reply serialises")),
    };
    write_message(&mut io::stdout().lock(), &response).expect("writing");
}

/// Answers `initialize` with the test backend's reply, and calls `then` with every other request,
/// until the end of the input.
fn after_initialize(then: impl Fn(&Request)) {
    let mut stdout = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let line = line.expect("reading stdin");
        let Some(request) = serde_json::from_str(&line)
            .ok()
            .and_then(Request::from_value)
        else {
            continue;
        };
        if request.method != "initialize" {
            then(&request);
            continue;
        }
        let response = Response {
            id: request.id.unwrap_or(Value::Null),
            outcome: Ok(serde_json::to_value(reply()).expect("the reply serialises")),
        };
        write_message(&mut stdout, &response).expect("writing");
    }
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
