//! The claims of the supervision of a backend, each tested through the crate's public API against
//! the test backend, a real process, `path@protocol@src/bin/test-backend.rs`, whose modes its module
//! doc lists.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{json, Map, Value};
use ventus_protocol::{
    BackendCommand, OptionValue, OptionValues, RestartBound, Role, StopStep, SupervisionConfig,
    SupervisionErrorKind, Supervisor, PROTOCOL_VERSION,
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
        options: OptionValues::new(),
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

fn params(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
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
    assert!(reply.version.starts_with("1.2.3+"), "{}", reply.version);
    assert_eq!(reply.role, Role::Project);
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
    let command = command("silent-start", &["silent"]);
    let mut supervisor = Supervisor::new(
        command.clone(),
        SupervisionConfig {
            start_timeout: Duration::from_millis(500),
            ..config()
        },
    );
    let error = supervisor.start().expect_err("the start times out");
    assert_eq!(error.backend, "backend-silent-start");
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

// Slice 4: the supervision sends the option values in `initialize`, and a value the backend
// refuses reaches the caller with the code -32003 and its data.
#[test]
fn refused_option_value_reaches_the_caller_with_its_data() {
    let mut command = command("option-refused", &["normal"]);
    command.options.insert(
        "refuse".to_owned(),
        OptionValue::String("too large".to_owned()),
    );
    let mut supervisor = Supervisor::new(command, config());
    let error = supervisor.start().expect_err("the option is refused");
    match error.kind {
        SupervisionErrorKind::InitializeRefused(refusal) => {
            assert_eq!(refusal.code, -32003);
            assert_eq!(refusal.message, "Option refused");
            assert_eq!(
                refusal.data,
                Some(serde_json::json!({"option": "refuse", "reason": "too large"}))
            );
        }
        other => panic!("not a refusal of an option: {other:?}"),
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
    // The reply is the new instance's, not the first one's.
    let started = started_pids(&command);
    assert_eq!(started.len(), 2, "{started:?}");
    assert_eq!(
        supervisor
            .initialize_result()
            .map(|reply| reply.version.clone()),
        Some(format!("1.2.3+{}", started[1]))
    );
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

// The option values reach every instance, a restarted one included
// (`design@protocol@option-values-in-initialize`).
#[test]
fn options_reach_a_restarted_instance() {
    let mut command = command("options-restart", &["crash", "2"]);
    command
        .options
        .insert("solver".to_owned(), OptionValue::String("solve".to_owned()));
    command
        .options
        .insert("jobs".to_owned(), OptionValue::Integer(4));
    let mut supervisor = Supervisor::new(command, config());
    let expected = json!({"jobs": 4, "solver": "solve"});
    assert_eq!(
        supervisor
            .request("options", Map::new())
            .expect("the first instance answers"),
        expected
    );
    supervisor
        .request("options", Map::new())
        .expect_err("the first instance crashes on its second request");
    assert_eq!(
        supervisor
            .request("options", Map::new())
            .expect("a new instance answers"),
        expected,
        "the restarted instance received the same values"
    );
}

// An empty map is sent as `"params":{}`, never as absent params: the test backend's `echo` answers
// null for a request with no params.
#[test]
fn empty_params_are_sent_as_an_empty_object() {
    let mut supervisor = Supervisor::new(command("empty-params", &["normal"]), config());
    assert_eq!(
        supervisor
            .request("echo", Map::new())
            .expect("the backend answers"),
        json!({})
    );
}

// Claim 8: a line on standard output that is no message is reported, naming the backend and
// quoting the line, and the next request is served by a new instance.
#[test]
fn line_not_a_message_is_reported_with_the_line() {
    let command = command("garbage", &["normal"]);
    let mut supervisor = Supervisor::new(command, config());
    let first = supervisor
        .request("pid", Map::new())
        .expect("the backend answers");
    let error = supervisor
        .request("garbage", Map::new())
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
        .request("pid", Map::new())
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
            .request("echo", Map::new())
            .expect_err("the start times out");
        assert!(
            matches!(error.kind, SupervisionErrorKind::StartTimeout(_)),
            "{error}"
        );
    }
    assert!(supervisor.is_failed());
    let error = supervisor
        .request("echo", Map::new())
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
    kill_child(&command);
    assert_eq!(step, Some(StopStep::EndOfInput));
    assert!(
        elapsed < Duration::from_secs(5),
        "the stop took {elapsed:?}"
    );
    assert!(lines.iter().any(|line| line == "own line"), "{lines:?}");
}

/// Kills the process the test backend wrote as `child <pid>` in the log.
#[cfg(unix)]
fn kill_child(command: &BackendCommand) {
    let child: i32 = log_lines(command)
        .iter()
        .find_map(|line| line.strip_prefix("child "))
        .expect("the backend wrote its child's pid")
        .parse()
        .expect("a pid");
    let _ = nix::sys::signal::kill(
        nix::unistd::Pid::from_raw(child),
        nix::sys::signal::Signal::SIGKILL,
    );
}

/// Runs `call` on a thread of its own and returns its result, or `None` when it has not returned
/// within `bound`, so that a test of a bound cannot hang.
fn within<T: Send + 'static>(
    bound: Duration,
    call: impl FnOnce() -> T + Send + 'static,
) -> Option<T> {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(call());
    });
    receiver.recv_timeout(bound).ok()
}

// Claim 11: dropping the supervision stops its instance.
#[cfg(unix)]
#[test]
fn dropped_supervision_stops_its_instance() {
    let command = command("dropped", &["ignore-eof"]);
    let mut supervisor = Supervisor::new(command.clone(), config());
    supervisor.start().expect("the backend starts");
    drop(supervisor);
    let pids = started_pids(&command);
    assert!(!process_exists(pids[0]), "the process has ended");
}

// Claim 12: the restart bound counts the failures within its window only.
#[test]
fn failures_spaced_past_the_window_do_not_fail_the_backend() {
    let command = command("window", &["crash", "1"]);
    let mut supervisor = Supervisor::new(
        command,
        SupervisionConfig {
            restart_bound: RestartBound {
                failures: 2,
                window: Duration::from_millis(300),
            },
            ..config()
        },
    );
    for _ in 0..2 {
        let error = supervisor
            .request("echo", Map::new())
            .expect_err("each instance crashes");
        assert!(
            matches!(error.kind, SupervisionErrorKind::Crashed(_)),
            "{error}"
        );
        std::thread::sleep(Duration::from_millis(500));
    }
    assert!(!supervisor.is_failed());
}

// Claim 13: an instance that fails while a request is in flight is stopped.
#[cfg(unix)]
#[test]
fn instance_failed_during_a_request_is_stopped() {
    let command = command("failed-stopped", &["ignore-eof"]);
    let mut supervisor = Supervisor::new(command.clone(), config());
    let error = supervisor
        .request("garbage", Map::new())
        .expect_err("the line is no answer");
    assert!(
        matches!(error.kind, SupervisionErrorKind::NotAnAnswer { .. }),
        "{error}"
    );
    let pids = started_pids(&command);
    assert!(!process_exists(pids[0]), "the process has ended");
}

// Claim 14: a line written on standard error at the end of the input is in the log when the stop
// returns.
#[test]
fn stderr_written_at_exit_is_in_the_log_after_the_stop() {
    let command = command("eof-log", &["eof-log"]);
    let mut supervisor = Supervisor::new(command.clone(), config());
    supervisor.start().expect("the backend starts");
    assert_eq!(supervisor.stop(), Some(StopStep::EndOfInput));
    let lines = log_lines(&command);
    assert_eq!(lines.iter().filter(|line| *line == "x").count(), 100_000);
    assert_eq!(lines.last().map(String::as_str), Some("end of input"));
}

// Claim 15: an error answer reaches the caller with its code, its message and its data, and counts
// nothing toward the restart bound.
#[test]
fn error_answer_reaches_the_caller_and_counts_nothing() {
    let command = command("error-answer", &["normal"]);
    let mut supervisor = Supervisor::new(
        command,
        SupervisionConfig {
            restart_bound: RestartBound {
                failures: 1,
                window: Duration::from_secs(180),
            },
            ..config()
        },
    );
    let pid = supervisor
        .request("pid", Map::new())
        .expect("the backend answers");
    for _ in 0..2 {
        let error = supervisor
            .request("fail", Map::new())
            .expect_err("the backend answers an error");
        assert_eq!(error.backend, "backend-error-answer");
        match error.kind {
            SupervisionErrorKind::ErrorAnswer(error) => {
                assert_eq!(error.code, -32603);
                assert_eq!(error.message, "Internal error");
                assert_eq!(error.data, Some(json!("failed on demand")));
            }
            other => panic!("not an error answer: {other:?}"),
        }
    }
    assert!(!supervisor.is_failed());
    assert_eq!(
        supervisor
            .request("pid", Map::new())
            .expect("the same instance"),
        pid
    );
}

// Claim 16: a reply to `initialize` that is no reply of the protocol is reported as such.
#[test]
fn invalid_initialize_reply_is_reported() {
    let command = command("bad-reply", &["bad-reply"]);
    let mut supervisor = Supervisor::new(command, config());
    let error = supervisor.start().expect_err("the reply is invalid");
    assert_eq!(error.backend, "backend-bad-reply");
    assert!(
        matches!(error.kind, SupervisionErrorKind::InvalidReply(_)),
        "{error}"
    );
}

// Slice 3, claim 2: a reply to `initialize` of the shape before one role per process, a list
// `roles` and no member `role`, or one whose `role` is `comparator`, is reported as invalid; so are
// the earlier member's name with one role as its value, and a role in another case than lowercase.
#[cfg(unix)]
#[test]
fn reply_without_one_known_role_is_invalid() {
    for (test, reply) in [
        (
            "roles-list",
            r#"{"jsonrpc":"2.0","id":0,"result":{"name":"sh","version":"0","roles":["project"],"capabilities":{},"options":[]}}"#,
        ),
        (
            "role-named-comparator",
            r#"{"jsonrpc":"2.0","id":0,"result":{"name":"sh","version":"0","role":"comparator","capabilities":{},"options":[]}}"#,
        ),
        (
            "roles-one-value",
            r#"{"jsonrpc":"2.0","id":0,"result":{"name":"sh","version":"0","roles":"project","capabilities":{},"options":[]}}"#,
        ),
        (
            "role-capitalised",
            r#"{"jsonrpc":"2.0","id":0,"result":{"name":"sh","version":"0","role":"Project","capabilities":{},"options":[]}}"#,
        ),
    ] {
        let mut supervisor = Supervisor::new(sh_backend(test, reply, "cat >/dev/null"), config());
        let error = supervisor.start().expect_err("the reply is invalid");
        assert!(
            matches!(error.kind, SupervisionErrorKind::InvalidReply(_)),
            "{test}: {error}"
        );
    }
}

// Slice 3, claim 4, and claim 1 on the side that reads the reply: a valid reply of each role starts
// a backend written in `sh`, and the supervision passes its role, read from its lowercase name, to
// its caller. It also shows that the test above fails on the reply's shape alone.
#[cfg(unix)]
#[test]
fn reply_of_each_role_is_read_by_its_lowercase_name() {
    for (role, name) in [(Role::Project, "project"), (Role::Executor, "executor")] {
        let reply = SH_REPLY.replace(r#""role":"project""#, &format!(r#""role":"{name}""#));
        let mut supervisor = Supervisor::new(
            sh_backend(&format!("valid-reply-{name}"), &reply, "cat >/dev/null"),
            config(),
        );
        assert_eq!(
            supervisor.start().expect("the backend starts").role,
            role,
            "{name}"
        );
    }
}

// A reply to `initialize` holding a member the protocol does not declare, here in an object it
// holds, is an invalid reply that names the member's path; the same reply without it starts.
#[cfg(unix)]
#[test]
fn reply_holding_an_undeclared_member_is_invalid_and_names_it() {
    let reply = SH_REPLY.replace(
        r#""capabilities":{}"#,
        r#""capabilities":{"referense":true}"#,
    );
    assert_ne!(reply, SH_REPLY, "the member was added");
    let mut supervisor = Supervisor::new(
        sh_backend("undeclared-member", &reply, "cat >/dev/null"),
        config(),
    );
    match supervisor.start().expect_err("the reply is invalid").kind {
        SupervisionErrorKind::InvalidReply(why) => {
            assert!(why.contains("`capabilities.referense`"), "{why}");
        }
        other => panic!("not an invalid reply: {other:?}"),
    }
}

// Claim 17: every request an instance is sent carries an id of its own.
#[test]
fn request_ids_are_distinct() {
    let command = command("ids", &["checking"]);
    let mut supervisor = Supervisor::new(command, config());
    for n in 0..3 {
        supervisor
            .request("echo", params(json!({ "n": n })))
            .expect("no id was used twice");
    }
}

// Claim 18: a crash is seen when the backend's process ends, while a process it started holds its
// standard output open, within the drain after the end and one watch slice, well under 1.5 s.
#[cfg(unix)]
#[test]
fn crash_is_seen_while_a_child_holds_stdout() {
    let command = command("stdout-holder", &["stdout-holder"]);
    let mut supervisor = Supervisor::new(command.clone(), config());
    supervisor.start().expect("the backend starts");
    let outcome = within(Duration::from_secs(5), move || {
        let begun = std::time::Instant::now();
        let outcome = supervisor
            .request("echo", Map::new())
            .map_err(|error| error.kind);
        (outcome, begun.elapsed(), supervisor)
    });
    kill_child(&command);
    let (outcome, elapsed, _supervisor) = outcome.expect("the request returns within 5 s");
    assert!(
        matches!(outcome, Err(SupervisionErrorKind::Crashed(_))),
        "{outcome:?}"
    );
    assert!(
        elapsed < Duration::from_millis(1400),
        "seen after {elapsed:?}"
    );
}

// Claim 19: the start timeout bounds a handshake while the backend writes empty lines without end.
#[test]
fn handshake_is_bounded_under_a_flood_of_empty_lines() {
    let command = command("flood", &["flood"]);
    let mut supervisor = Supervisor::new(
        command,
        SupervisionConfig {
            start_timeout: Duration::from_millis(300),
            ..config()
        },
    );
    let kind = within(Duration::from_secs(5), move || {
        supervisor.start().map(|_| ()).map_err(|error| error.kind)
    })
    .expect("the start returns within 5 s");
    assert!(
        matches!(kind, Err(SupervisionErrorKind::StartTimeout(_))),
        "{kind:?}"
    );
}

// Claim 20: a line written while no request is in flight fails the next request, which is not
// written, and the instance is stopped. This holds for a line that has reached the supervision when
// the request is about to be written, hence the sleep; a line still in the pipe then is judged
// after the request is written, as a line of that request.
#[test]
fn line_between_requests_fails_the_next_one_unwritten() {
    let command = command("stray", &["normal"]);
    let mut supervisor = Supervisor::new(command.clone(), config());
    supervisor
        .request("stray-after", Map::new())
        .expect("the backend answers");
    std::thread::sleep(Duration::from_millis(400));
    let error = supervisor
        .request("log", params(json!({ "lines": ["must not be written"] })))
        .expect_err("the stray line fails the request");
    match &error.kind {
        SupervisionErrorKind::NotAnAnswer { line, reason } => {
            assert_eq!(line, b"stray line");
            assert!(reason.contains("no request was in flight"), "{reason}");
        }
        other => panic!("not a line that is no answer: {other:?}"),
    }
    assert!(
        supervisor.initialize_result().is_none(),
        "the instance was stopped"
    );
    assert!(
        !log_lines(&command)
            .iter()
            .any(|line| line == "must not be written"),
        "the request was not written"
    );
}

// Claim 21: a duration too large to add to an instant bounds nothing, and panics nowhere.
#[test]
fn durations_too_large_bound_nothing() {
    let command = command("max-durations", &["normal"]);
    let mut supervisor = Supervisor::new(
        command.clone(),
        SupervisionConfig {
            start_timeout: Duration::MAX,
            end_of_input_wait: Duration::MAX,
            terminate_wait: Duration::MAX,
            ..config()
        },
    );
    supervisor.start().expect("the backend starts");
    assert_eq!(supervisor.stop(), Some(StopStep::EndOfInput));
    #[cfg(unix)]
    assert!(
        !process_exists(started_pids(&command)[0]),
        "the process has ended and was reaped"
    );
}

/// A valid answer to `initialize`, for a backend written in `sh`.
#[cfg(unix)]
const SH_REPLY: &str = r#"{"jsonrpc":"2.0","id":0,"result":{"name":"sh","version":"0","role":"project","capabilities":{},"options":[]}}"#;

/// A backend written in `sh`: it answers `initialize` with the line `reply`, then runs `then`.
#[cfg(unix)]
fn sh_backend(test: &str, reply: &str, then: &str) -> BackendCommand {
    let mut command = command(test, &[]);
    command.program = OsString::from("sh");
    command.args = [
        "-c",
        &format!(r#"read line; printf '%s\n' "$1"; {then}"#),
        "sh",
        reply,
    ]
    .iter()
    .map(OsString::from)
    .collect();
    command
}

// Claim 22: a crash is seen while a process the backend started holds its standard input and its
// standard output, and the request is larger than the pipe's buffer, so that its write stays
// pending.
#[cfg(unix)]
#[test]
fn crash_is_seen_while_a_child_holds_stdin_and_a_write_is_pending() {
    let command = command("stdin-holder", &["exit-holding-stdin"]);
    let mut supervisor = Supervisor::new(command.clone(), config());
    supervisor.start().expect("the backend starts");
    let large = "x".repeat(1_000_000);
    let outcome = within(Duration::from_secs(5), move || {
        let outcome = supervisor
            .request("echo", params(json!({ "s": large })))
            .map_err(|error| error.kind);
        (outcome, supervisor)
    });
    kill_child(&command);
    let (outcome, _supervisor) = outcome.expect("the request returns within 5 s");
    assert!(
        matches!(outcome, Err(SupervisionErrorKind::Crashed(_))),
        "{outcome:?}"
    );
}

// Claim 23: a backend's process seen ended before the start timeout is a crash, not a timeout,
// though the drain of its output ends past the timeout.
#[cfg(unix)]
#[test]
fn crash_before_the_start_timeout_wins_over_it() {
    let mut command = command("exit-late", &[]);
    command.program = OsString::from("sh");
    command.args = ["-c", "sleep 5 & sleep 1.2; exit 3"]
        .iter()
        .map(OsString::from)
        .collect();
    let mut supervisor = Supervisor::new(
        command,
        SupervisionConfig {
            start_timeout: Duration::from_millis(1500),
            ..config()
        },
    );
    let error = supervisor.start().expect_err("the backend ends");
    assert!(
        matches!(error.kind, SupervisionErrorKind::Crashed(_)),
        "{error}"
    );
}

// Claim 24: an empty line written while no request is in flight is skipped.
#[test]
fn empty_line_between_requests_is_skipped() {
    let command = command("empty-between", &["normal"]);
    let mut supervisor = Supervisor::new(command, config());
    supervisor
        .request("empty-after", Map::new())
        .expect("the backend answers");
    std::thread::sleep(Duration::from_millis(400));
    assert_eq!(
        supervisor
            .request("echo", params(json!({ "n": 1 })))
            .expect("the empty line is skipped"),
        json!({ "n": 1 })
    );
}

// Claim 25: the end of the standard output while a request is in flight and the process runs is a
// crash.
#[cfg(unix)]
#[test]
fn end_of_stdout_while_the_process_runs_is_a_crash() {
    // The output closes once the request is read, so that it ends while the request is in flight.
    let command = sh_backend(
        "stdout-closed",
        SH_REPLY,
        "read line; exec 1>&-; exec sleep 30",
    );
    let mut supervisor = Supervisor::new(command, config());
    supervisor.start().expect("the backend starts");
    let outcome = within(Duration::from_secs(5), move || {
        let outcome = supervisor
            .request("echo", Map::new())
            .map_err(|error| error.kind);
        (outcome, supervisor)
    });
    let (outcome, _supervisor) = outcome.expect("the request returns within 5 s");
    assert!(
        matches!(&outcome, Err(SupervisionErrorKind::Crashed(why)) if why.contains("standard output ended")),
        "{outcome:?}"
    );
}

// Claim 26: an answer that a process the backend started writes after the backend's end, within
// the drain, is the answer.
#[cfg(unix)]
#[test]
fn answer_written_within_the_drain_after_the_end_is_read() {
    let command = command("late-answer", &["late-answer"]);
    let mut supervisor = Supervisor::new(command, config());
    assert_eq!(
        supervisor
            .request("echo", Map::new())
            .expect("the late answer is read"),
        json!("late")
    );
}

// Claim 27: a log that cannot be opened, and a program that cannot be spawned, are errors of the
// start that count toward the restart bound.
#[test]
fn log_and_spawn_errors_count_toward_the_bound() {
    let bound = SupervisionConfig {
        restart_bound: RestartBound {
            failures: 1,
            window: Duration::from_secs(180),
        },
        ..config()
    };
    let mut log = command("log-error", &["normal"]);
    log.log = log.working_dir.join("missing").join("log");
    let mut supervisor = Supervisor::new(log, bound);
    let error = supervisor.start().expect_err("the log cannot be opened");
    assert!(
        matches!(error.kind, SupervisionErrorKind::Log(_)),
        "{error}"
    );
    assert!(supervisor.is_failed());

    let mut spawn = command("spawn-error", &[]);
    spawn.program = OsString::from(spawn.working_dir.join("missing-program"));
    let mut supervisor = Supervisor::new(spawn, bound);
    let error = supervisor
        .start()
        .expect_err("the program cannot be spawned");
    assert!(
        matches!(error.kind, SupervisionErrorKind::Spawn(_)),
        "{error}"
    );
    assert!(supervisor.is_failed());
}
