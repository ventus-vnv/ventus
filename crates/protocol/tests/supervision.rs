//! The claims of the supervision of a backend, each tested through the crate's public API against
//! the test backend, a real process, `path@protocol@src/bin/test-backend.rs`, whose modes its module
//! doc lists.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{json, Map, Value};
use ventus_protocol::{
    BackendCommand, RestartBound, Role, StopStep, SupervisionConfig, SupervisionErrorKind,
    Supervisor, PROTOCOL_VERSION,
};

/// Short durations, so that no test waits for the defaults. The stop's first wait leaves a
/// backend that exits at the end of its input ample time to do so.
fn config() -> SupervisionConfig {
    SupervisionConfig {
        start_timeout: Duration::from_secs(5),
        end_of_input_wait: Duration::from_secs(2),
        terminate_wait: Duration::from_millis(500),
        restart_bound: RestartBound {
            failures: 5,
            window: Duration::from_secs(180),
        },
    }
}

/// A directory of its own for the test `test`, emptied, under Cargo's temporary directory for
/// integration tests.
fn scratch(test: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("supervision")
        .join(test);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("the scratch directory is created");
    dir
}

/// The test backend in `mode`, named after the test, logging to `log` in the test's directory.
fn command(test: &str, mode: &[&str]) -> BackendCommand {
    let dir = scratch(test);
    BackendCommand {
        name: format!("backend-{test}"),
        program: OsString::from(env!("CARGO_BIN_EXE_test-backend")),
        args: mode.iter().map(OsString::from).collect(),
        working_dir: dir.clone(),
        log: dir.join("log"),
    }
}

fn log_lines(command: &BackendCommand) -> Vec<String> {
    fs::read_to_string(&command.log)
        .expect("the log exists")
        .lines()
        .map(str::to_owned)
        .collect()
}

/// The process ids the test backend's instances wrote in the log, in the order they started.
fn started_pids(command: &BackendCommand) -> Vec<i32> {
    log_lines(command)
        .iter()
        .filter_map(|line| line.strip_prefix("started "))
        .map(|pid| pid.parse().expect("a pid"))
        .collect()
}

/// Whether a process of that id exists, a zombie not yet reaped included.
#[cfg(unix)]
fn process_exists(pid: i32) -> bool {
    nix::sys::signal::kill(nix::unistd::Pid::from_raw(pid), None).is_ok()
}

fn params(value: Value) -> Option<Map<String, Value>> {
    match value {
        Value::Object(map) => Some(map),
        _ => panic!("params are an object"),
    }
}

// Claim 1: a started backend is handshaken, in the working directory given.
#[test]
fn started_backend_is_handshaken_in_its_working_directory() {
    let command = command("handshaken", &["cwd"]);
    let mut supervisor = Supervisor::new(command.clone(), config());
    let reply = supervisor.start().expect("the backend starts").clone();
    assert_eq!(reply.name, "test-backend");
    assert_eq!(reply.version, "1.2.3");
    assert_eq!(reply.roles, vec![Role::Project, Role::Comparator]);
    assert_eq!(supervisor.initialize_result(), Some(&reply));
    assert_eq!(supervisor.stop(), Some(StopStep::EndOfInput));
    let expected = fs::canonicalize(&command.working_dir).expect("the directory exists");
    let cwd = log_lines(&command)
        .iter()
        .find_map(|line| line.strip_prefix("cwd ").map(PathBuf::from))
        .expect("the backend wrote its working directory");
    assert_eq!(
        fs::canonicalize(cwd).expect("the directory exists"),
        expected
    );
}

// Claim 2: a start that does not answer in time fails, naming the backend, and leaves no process.
#[cfg(unix)]
#[test]
fn start_timeout_names_the_backend_and_leaves_no_process() {
    let command = command("start-timeout", &["silent"]);
    let mut supervisor = Supervisor::new(
        command.clone(),
        SupervisionConfig {
            start_timeout: Duration::from_millis(500),
            ..config()
        },
    );
    let error = supervisor.start().expect_err("the start times out");
    assert_eq!(error.backend, "backend-start-timeout");
    assert!(
        matches!(error.kind, SupervisionErrorKind::StartTimeout(_)),
        "{error}"
    );
    let pids = started_pids(&command);
    assert_eq!(pids.len(), 1, "one instance started");
    assert!(!process_exists(pids[0]), "the process has ended");
    assert!(supervisor.initialize_result().is_none());
}

// Claim 3: a refused version reaches the caller with both versions.
#[test]
fn refused_version_reaches_the_caller_with_both_versions() {
    let command = command("refused", &["refuse"]);
    let mut supervisor = Supervisor::new(command, config());
    let error = supervisor.start().expect_err("the version is refused");
    assert_eq!(error.backend, "backend-refused");
    match error.kind {
        SupervisionErrorKind::VersionRefused {
            supported,
            requested,
        } => {
            assert_eq!(supported, "0.0-test");
            assert_eq!(requested, PROTOCOL_VERSION);
        }
        other => panic!("not a refusal of the version: {other:?}"),
    }
}

// Claim 4: a request is written only once the answer to the previous one is read.
#[test]
fn one_request_in_flight() {
    let command = command("one-in-flight", &["checking"]);
    let mut supervisor = Supervisor::new(command, config());
    for n in 0..4 {
        let answer = supervisor
            .request("echo", params(json!({ "n": n })))
            .expect("no request overlapped another");
        assert_eq!(answer, json!({ "n": n }));
    }
}

// Claim 5: standard error reaches the log file, line by line, in order, complete after the stop.
#[test]
fn stderr_reaches_the_log_in_order() {
    let command = command("stderr", &["normal"]);
    let mut supervisor = Supervisor::new(command.clone(), config());
    let mut expected = Vec::new();
    for batch in [["one", "two"], ["three", "four"], ["five", "six"]] {
        let answer = supervisor
            .request("log", params(json!({ "lines": batch })))
            .expect("the backend answers");
        assert_eq!(answer, Value::Null);
        assert_eq!(
            supervisor
                .request("echo", params(json!({ "between": batch[0] })))
                .expect("the backend answers"),
            json!({ "between": batch[0] })
        );
        expected.extend(batch.map(str::to_owned));
    }
    supervisor.stop();
    let lines: Vec<String> = log_lines(&command)
        .into_iter()
        .filter(|line| !line.starts_with("started "))
        .collect();
    assert_eq!(lines, expected);
}

/// Starts the test backend in `mode` and stops it, returning the step that ended it.
#[cfg(unix)]
fn stop_step(test: &str, mode: &str) -> StopStep {
    let command = command(test, &[mode]);
    let mut supervisor = Supervisor::new(command.clone(), config());
    supervisor.start().expect("the backend starts");
    let step = supervisor.stop().expect("an instance ran");
    let pids = started_pids(&command);
    assert!(!process_exists(pids[0]), "the process has ended");
    step
}

// Claim 6: the stop ends the process at the first step that works.
#[cfg(unix)]
#[test]
fn stop_ends_a_backend_at_the_end_of_its_input() {
    assert_eq!(stop_step("stop-eof", "normal"), StopStep::EndOfInput);
}

// Claim 6.
#[cfg(unix)]
#[test]
fn stop_terminates_a_backend_that_ignores_the_end_of_its_input() {
    assert_eq!(stop_step("stop-term", "ignore-eof"), StopStep::Terminated);
}

// Claim 6.
#[cfg(unix)]
#[test]
fn stop_kills_a_backend_that_also_ignores_sigterm() {
    assert_eq!(stop_step("stop-kill", "ignore-term"), StopStep::Killed);
}

// Claim 7: a crashed backend is restarted, up to the bound.
#[test]
fn crashed_backend_is_restarted_up_to_the_bound() {
    let command = command("restart", &["crash", "2"]);
    let mut supervisor = Supervisor::new(
        command.clone(),
        SupervisionConfig {
            restart_bound: RestartBound {
                failures: 2,
                window: Duration::from_secs(180),
            },
            ..config()
        },
    );
    let echo = |supervisor: &mut Supervisor| supervisor.request("echo", params(json!({})));
    // The first instance answers its first request and crashes on its second.
    echo(&mut supervisor).expect("the first request is answered");
    let error = echo(&mut supervisor).expect_err("the instance crashes");
    assert_eq!(error.backend, "backend-restart");
    assert!(
        matches!(error.kind, SupervisionErrorKind::Crashed(_)),
        "{error}"
    );
    assert!(!supervisor.is_failed());
    // A second instance serves the next request, then crashes: the second failure reaches the
    // bound.
    echo(&mut supervisor).expect("a new instance answers");
    assert!(supervisor.initialize_result().is_some());
    let error = echo(&mut supervisor).expect_err("the second instance crashes");
    assert!(
        matches!(error.kind, SupervisionErrorKind::Crashed(_)),
        "{error}"
    );
    assert!(supervisor.is_failed());
    let error = echo(&mut supervisor).expect_err("no instance is started past the bound");
    assert_eq!(error.backend, "backend-restart");
    assert!(
        matches!(error.kind, SupervisionErrorKind::Failed(_)),
        "{error}"
    );
    assert_eq!(started_pids(&command).len(), 2, "two instances started");
}

// Claim 8: a line on standard output that is no message is reported, naming the backend and
// quoting the line, and the next request is served by a new instance.
#[test]
fn line_not_a_message_is_reported_with_the_line() {
    let command = command("garbage", &["normal"]);
    let mut supervisor = Supervisor::new(command, config());
    let first = supervisor
        .request("pid", None)
        .expect("the backend answers");
    let error = supervisor
        .request("garbage", None)
        .expect_err("the line is no answer");
    assert_eq!(error.backend, "backend-garbage");
    match &error.kind {
        SupervisionErrorKind::NotAnAnswer { line, .. } => {
            assert_eq!(line, b"this is not a message");
        }
        other => panic!("not a line that is no answer: {other:?}"),
    }
    assert!(error.to_string().contains("backend-garbage"));
    assert!(error.to_string().contains("this is not a message"));
    let second = supervisor
        .request("pid", None)
        .expect("a new instance answers");
    assert_ne!(first, second, "a new instance serves the next request");
}

// Claim 9: a start that fails counts toward the restart bound, so a backend that never answers
// `initialize` is started at most as many times as the bound allows.
#[test]
fn failed_starts_reach_the_restart_bound() {
    let command = command("failed-starts", &["silent"]);
    let mut supervisor = Supervisor::new(
        command.clone(),
        SupervisionConfig {
            start_timeout: Duration::from_millis(300),
            restart_bound: RestartBound {
                failures: 2,
                window: Duration::from_secs(180),
            },
            ..config()
        },
    );
    for _ in 0..2 {
        let error = supervisor
            .request("echo", None)
            .expect_err("the start times out");
        assert!(
            matches!(error.kind, SupervisionErrorKind::StartTimeout(_)),
            "{error}"
        );
    }
    assert!(supervisor.is_failed());
    let error = supervisor
        .request("echo", None)
        .expect_err("no instance is started past the bound");
    assert_eq!(error.backend, "backend-failed-starts");
    assert!(
        matches!(error.kind, SupervisionErrorKind::Failed(_)),
        "{error}"
    );
    assert_eq!(started_pids(&command).len(), 2, "two instances started");
}

// Claim 10: the stop returns even when a process the backend started holds its standard error
// open, and the log holds the backend's own lines.
#[cfg(unix)]
#[test]
fn stop_returns_while_a_child_holds_stderr() {
    let command = command("stderr-holder", &["holder"]);
    let mut supervisor = Supervisor::new(command.clone(), config());
    supervisor
        .request("log", params(json!({ "lines": ["own line"] })))
        .expect("the backend answers");
    let begun = std::time::Instant::now();
    let step = supervisor.stop();
    let elapsed = begun.elapsed();
    let lines = log_lines(&command);
    let child: i32 = lines
        .iter()
        .find_map(|line| line.strip_prefix("child "))
        .expect("the backend wrote its child's pid")
        .parse()
        .expect("a pid");
    let _ = nix::sys::signal::kill(
        nix::unistd::Pid::from_raw(child),
        nix::sys::signal::Signal::SIGKILL,
    );
    assert_eq!(step, Some(StopStep::EndOfInput));
    assert!(
        elapsed < Duration::from_secs(5),
        "the stop took {elapsed:?}"
    );
    assert!(lines.iter().any(|line| line == "own line"), "{lines:?}");
}
