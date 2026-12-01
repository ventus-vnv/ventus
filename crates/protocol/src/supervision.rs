//! The core's side of the protocol: the supervision of one backend process, from its spawn and its
//! handshake to its stop and its bounded restart.
//!
//! This module is the one owner of a backend's process: nothing else in the crate spawns, signals or
//! waits for one.

use std::collections::VecDeque;
use std::ffi::OsString;
use std::fmt;
use std::fs::OpenOptions;
use std::io::{self, BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Map, Value};

use crate::initialize::{InitializeParams, InitializeResult};
use crate::message::{strip_ending, write_message, ErrorCode, ErrorObject, Request, Response};
use crate::PROTOCOL_VERSION;

/// How to start a backend, and what to call it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendCommand {
    /// The name every error of the supervision carries. It is the caller's, so that an error
    /// before any reply, a start timeout for instance, still names the backend.
    pub name: String,
    /// The program, the first element of the argv.
    pub program: OsString,
    /// The arguments after the program.
    pub args: Vec<OsString>,
    /// The working directory the backend runs in.
    pub working_dir: PathBuf,
    /// The file the backend's standard error is appended to, created where it does not exist.
    /// Every instance of the backend, its restarts included, appends to it, so its lines are kept in
    /// the order they were written, each as the backend wrote it, but a last line with no newline,
    /// which is ended with one so that it is never joined to the next instance's first line. The
    /// supervision parses no line of it.
    pub log: PathBuf,
}

/// The durations and the bound of a supervision, which a caller may set, so that a test of the
/// stop sequence or of the restart does not wait for the defaults.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SupervisionConfig {
    /// How long the handshake may take, from the spawn to the reply to `initialize`. Like each
    /// duration of this type, one too large to add to the present instant is no bound: the wait
    /// has no end.
    pub start_timeout: Duration,
    /// Step 2 of the stop sequence: how long the supervision waits for the backend to exit once its
    /// standard input is closed.
    pub end_of_input_wait: Duration,
    /// Step 4 of the stop sequence, on Unix: how long the supervision waits for the backend to exit
    /// after SIGTERM, before it ends it forcibly.
    pub terminate_wait: Duration,
    /// The failures at which the backend is reported failed and no other instance is started.
    pub restart_bound: RestartBound,
}

/// The bound on restarts: the backend is failed once `failures` failures fall within `window`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RestartBound {
    /// The number of failures within the window at which the backend is failed. 0 acts as 1: the
    /// first failure fails the backend, since the count is judged only when a failure is recorded.
    pub failures: usize,
    /// The window of time over which failures are counted, ending at the latest failure.
    pub window: Duration,
}

impl Default for SupervisionConfig {
    fn default() -> Self {
        SupervisionConfig {
            // go-plugin's `StartTimeout` of 1 minute by default (`path@ventus@docs/grounding/go-plugin.md`;
            // #arg-39 of `milestone@plans@backend-protocol`).
            start_timeout: Duration::from_secs(60),
            // No prior art was read for this wait. A stateless backend has no work to finish once
            // its input ends, so it needs little time; 10 seconds is the wait before SIGKILL below,
            // taken again for want of another basis.
            end_of_input_wait: Duration::from_secs(10),
            // The earlier tool waits 10 seconds between SIGTERM and SIGKILL: `TERMINATE_GRACE_S`
            // in `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/base.py`, lines 55
            // and 56, on TrioCFD's branch `next`.
            terminate_wait: Duration::from_secs(10),
            // VS Code stops restarting a language server after 5 crashes in 180 seconds
            // (`path@ventus@docs/grounding/lsp.md`; #arg-39 of `milestone@plans@backend-protocol`).
            restart_bound: RestartBound {
                failures: 5,
                window: Duration::from_secs(180),
            },
        }
    }
}

/// The step of the stop sequence that ended a backend's process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopStep {
    /// Steps 1 and 2: the process exited once its standard input was closed, or had exited before.
    EndOfInput,
    /// Steps 3 and 4, on Unix only: the process exited after SIGTERM.
    Terminated,
    /// Step 5: the process was ended forcibly, by SIGKILL on Unix and `TerminateProcess` on
    /// Windows.
    Killed,
}

/// An error of the supervision, which names the backend it concerns.
#[derive(Debug)]
pub struct SupervisionError {
    /// The name the caller gave the backend in [`BackendCommand::name`].
    pub backend: String,
    /// What went wrong.
    pub kind: SupervisionErrorKind,
}

/// What went wrong in a supervision.
#[derive(Debug)]
pub enum SupervisionErrorKind {
    /// The log file could not be opened; no process was started. It counts toward the restart
    /// bound.
    Log(io::Error),
    /// The process could not be spawned. It counts toward the restart bound.
    Spawn(io::Error),
    /// No reply to `initialize` arrived within the start timeout. The process was stopped, and the
    /// failure counts toward the restart bound.
    StartTimeout(Duration),
    /// The backend refused the protocol version, -32001, with the version it supports and the one
    /// requested. The process was stopped, and the failure counts toward the restart bound.
    VersionRefused {
        /// The version the backend supports.
        supported: String,
        /// The version the supervision sent, [`PROTOCOL_VERSION`].
        requested: String,
    },
    /// The backend answered `initialize` with an error other than a refusal carrying both
    /// versions. The process was stopped, and the failure counts toward the restart bound.
    InitializeRefused(ErrorObject),
    /// The backend's result for `initialize` is no reply of the protocol; the string says why. The
    /// process was stopped, and the failure counts toward the restart bound.
    InvalidReply(String),
    /// The instance failed while a request was in flight, its standard output ending or its
    /// standard input refusing a write; the string says which. The instance was stopped, and the
    /// failure counts toward the restart bound.
    Crashed(String),
    /// The backend wrote on its standard output, while a request was in flight, a line that is not
    /// the answer to it. The line is kept as the backend wrote it, without its ending; the reason
    /// says why it is no answer. The instance was stopped, and the failure counts toward the
    /// restart bound.
    NotAnAnswer {
        /// The line, its ending removed, byte for byte.
        line: Vec<u8>,
        /// Why the line is not the answer.
        reason: String,
    },
    /// The backend answered the request with an error. The instance keeps running.
    ErrorAnswer(ErrorObject),
    /// The backend failed as often as the restart bound allows within its window: the supervision
    /// starts no other instance.
    Failed(RestartBound),
}

impl fmt::Display for SupervisionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "backend `{}`: ", self.backend)?;
        match &self.kind {
            SupervisionErrorKind::Log(error) => write!(f, "opening its log failed: {error}"),
            SupervisionErrorKind::Spawn(error) => write!(f, "starting it failed: {error}"),
            SupervisionErrorKind::StartTimeout(timeout) => {
                write!(f, "no reply to `initialize` within {timeout:?}")
            }
            SupervisionErrorKind::VersionRefused {
                supported,
                requested,
            } => write!(
                f,
                "it refused protocol version {requested}; it supports {supported}"
            ),
            SupervisionErrorKind::InitializeRefused(error) => {
                write!(f, "it refused `initialize`: ")?;
                write_error_object(f, error)
            }
            SupervisionErrorKind::InvalidReply(why) => {
                write!(f, "its reply to `initialize` is invalid: {why}")
            }
            SupervisionErrorKind::Crashed(why) => write!(f, "it crashed: {why}"),
            SupervisionErrorKind::NotAnAnswer { line, reason } => write!(
                f,
                "its standard output carried a line that is not the answer ({reason}): {}",
                String::from_utf8_lossy(line)
            ),
            SupervisionErrorKind::ErrorAnswer(error) => {
                write!(f, "it answered with an error: ")?;
                write_error_object(f, error)
            }
            SupervisionErrorKind::Failed(bound) => write!(
                f,
                "it failed {} times within {:?}; it is not started again",
                bound.failures, bound.window
            ),
        }
    }
}

fn write_error_object(f: &mut fmt::Formatter<'_>, error: &ErrorObject) -> fmt::Result {
    write!(f, "{} {}", error.code, error.message)?;
    if let Some(data) = &error.data {
        write!(f, ": {data}")?;
    }
    Ok(())
}

impl std::error::Error for SupervisionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.kind {
            SupervisionErrorKind::Log(error) | SupervisionErrorKind::Spawn(error) => Some(error),
            _ => None,
        }
    }
}

/// The supervision of one backend: at most one running instance of it, started when a request
/// needs it, and restarted after a failure up to the restart bound.
///
/// A request takes the supervision exclusively, `&mut self`, until its answer is read, so at most
/// one request is in flight to the backend (`design@protocol@one-request-at-a-time`). No timeout
/// bounds the answer to a request other than `initialize`. Dropping the supervision stops the
/// running instance, as [`Supervisor::stop`] does, which can take as long as both waits of the stop
/// sequence and one second more for the log, one wait only on Windows.
#[derive(Debug)]
pub struct Supervisor {
    command: BackendCommand,
    config: SupervisionConfig,
    running: Option<Running>,
    failures: Failures,
}

/// The instance running, and its reply to `initialize`.
#[derive(Debug)]
struct Running {
    instance: Instance,
    reply: InitializeResult,
}

impl Supervisor {
    /// A supervision of the backend `command` starts, with no instance running: the first request,
    /// or [`Supervisor::start`], starts one.
    #[must_use]
    pub fn new(command: BackendCommand, config: SupervisionConfig) -> Self {
        Supervisor {
            command,
            config,
            running: None,
            failures: Failures::default(),
        }
    }

    /// Starts an instance where the supervision holds none, and returns the reply to `initialize`
    /// of the instance last handshaken. That instance's process may have ended since: its end is
    /// seen at the next request.
    ///
    /// The backend is spawned with the environment of the calling process, its standard input
    /// and output piped for the protocol and its standard error appended to the log. It is sent
    /// `initialize` with [`PROTOCOL_VERSION`], and its reply must arrive within the start timeout.
    /// A start that fails blocks the caller up to the start timeout, then for the stop sequence.
    ///
    /// # Errors
    ///
    /// [`SupervisionErrorKind::Failed`] once the restart bound is reached, starting nothing and
    /// counting nothing. Otherwise, every error of a start leaves no process and counts as a
    /// failure toward the restart bound: the opening of the log or the spawn failing; and, after a
    /// spawn, a start timeout, a refusal, an invalid reply, a crash or a line that is no answer,
    /// after each of which the instance is stopped by the stop sequence before the call returns.
    pub fn start(&mut self) -> Result<&InitializeResult, SupervisionError> {
        if self.running.is_none() {
            if self.failures.failed {
                return Err(self.error(SupervisionErrorKind::Failed(self.config.restart_bound)));
            }
            // A start that fails counts as a failure, whatever its cause: a backend that never
            // answers would otherwise be started again on every request, each time waiting the
            // start timeout, without end.
            match self.handshake() {
                Ok(running) => self.running = Some(running),
                Err(kind) => return Err(self.fail(kind)),
            }
        }
        Ok(&self
            .running
            .as_ref()
            .expect("an instance runs: it was started above")
            .reply)
    }

    /// The reply to `initialize` of the instance last handshaken, which the supervision still
    /// holds, or `None` where it holds none. That instance's process may have ended since: its end
    /// is seen at the next request.
    #[must_use]
    pub fn initialize_result(&self) -> Option<&InitializeResult> {
        self.running.as_ref().map(|running| &running.reply)
    }

    /// Whether the restart bound was reached: no instance will be started again.
    #[must_use]
    pub fn is_failed(&self) -> bool {
        self.failures.failed
    }

    /// Sends one request and returns its answer, starting an instance first where none runs, as
    /// [`Supervisor::start`] does.
    ///
    /// `params` is an object or absent; `initialize` is sent by the supervision alone, and a
    /// request of that method here is sent as any other. The request's `id` is an integer.
    ///
    /// # Errors
    ///
    /// Every error of [`Supervisor::start`], each of which but [`SupervisionErrorKind::Failed`]
    /// counts toward the restart bound; [`SupervisionErrorKind::ErrorAnswer`] where the backend
    /// answered with an error, the instance running on, which counts nothing; and
    /// [`SupervisionErrorKind::Crashed`] or [`SupervisionErrorKind::NotAnAnswer`] where the
    /// instance failed: the request is lost, the instance is stopped, the failure counts toward the
    /// restart bound, and the next request starts a new instance, unless the bound is reached.
    pub fn request(
        &mut self,
        method: &str,
        params: Option<Map<String, Value>>,
    ) -> Result<Value, SupervisionError> {
        self.start()?;
        let running = self
            .running
            .as_mut()
            .expect("an instance runs: it was started above");
        match running
            .instance
            .exchange(method, params.map(Value::Object), None)
        {
            Ok(Ok(result)) => Ok(result),
            Ok(Err(error)) => Err(self.error(SupervisionErrorKind::ErrorAnswer(error))),
            Err(failure) => {
                if let Some(mut running) = self.running.take() {
                    running.instance.stop(&self.config);
                }
                let kind = failure.into_kind(self.config.start_timeout);
                Err(self.fail(kind))
            }
        }
    }

    /// Stops the running instance by the stop sequence, and returns the step that ended it, or
    /// `None` where no instance runs. A stop is no failure: the next request starts a new instance.
    ///
    /// When it returns, the backend's process has ended, and every line it wrote on its standard
    /// error is in the log, but a line whose write to the log failed, which is dropped, and unless
    /// the copy into the log has not ended within one second: a process the backend started may
    /// still hold that standard error open. The stop then returns with the copy still running, so
    /// that lines written later, by that process, are still appended to the log until it closes its
    /// standard error.
    pub fn stop(&mut self) -> Option<StopStep> {
        let mut running = self.running.take()?;
        Some(running.instance.stop(&self.config))
    }

    /// Spawns an instance and runs the handshake; on any failure after the spawn, stops it.
    fn handshake(&self) -> Result<Running, SupervisionErrorKind> {
        let mut instance = Instance::spawn(&self.command)?;
        let params = serde_json::to_value(InitializeParams {
            protocol: PROTOCOL_VERSION.to_owned(),
        })
        .expect("InitializeParams holds one string, which serde_json always writes");
        let outcome =
            instance.exchange("initialize", Some(params), Some(self.config.start_timeout));
        let kind = match outcome {
            Ok(Ok(result)) => match serde_json::from_value::<InitializeResult>(result) {
                Ok(reply) => return Ok(Running { instance, reply }),
                Err(error) => SupervisionErrorKind::InvalidReply(error.to_string()),
            },
            Ok(Err(error)) => refusal(error),
            Err(failure) => failure.into_kind(self.config.start_timeout),
        };
        instance.stop(&self.config);
        Err(kind)
    }

    /// Records a failure toward the restart bound, a start that failed or an instance that failed
    /// while a request was in flight, its process already ended, and returns its error. Every
    /// error but [`SupervisionErrorKind::Failed`] and [`SupervisionErrorKind::ErrorAnswer`] is
    /// one.
    fn fail(&mut self, kind: SupervisionErrorKind) -> SupervisionError {
        self.failures
            .record(Instant::now(), self.config.restart_bound);
        self.error(kind)
    }

    fn error(&self, kind: SupervisionErrorKind) -> SupervisionError {
        SupervisionError {
            backend: self.command.name.clone(),
            kind,
        }
    }
}

impl Drop for Supervisor {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Maps an error answered to `initialize` to the error the caller reads: -32001 with both versions
/// as strings is the refusal of the version, row 8 of `design@protocol@error-codes`.
fn refusal(error: ErrorObject) -> SupervisionErrorKind {
    if error.code == ErrorCode::ProtocolVersionRefused.code() {
        let version = |name: &str| {
            error
                .data
                .as_ref()
                .and_then(|data| data.get(name))
                .and_then(Value::as_str)
                .map(str::to_owned)
        };
        if let (Some(supported), Some(requested)) = (version("supported"), version("requested")) {
            return SupervisionErrorKind::VersionRefused {
                supported,
                requested,
            };
        }
    }
    SupervisionErrorKind::InitializeRefused(error)
}

/// The failures of a backend's instances within the restart bound's window.
#[derive(Debug, Default)]
struct Failures {
    times: VecDeque<Instant>,
    failed: bool,
}

impl Failures {
    /// Records a failure at `now`, and marks the backend failed when the failures within the
    /// window, this one included, reach the bound.
    fn record(&mut self, now: Instant, bound: RestartBound) {
        self.times.push_back(now);
        while self
            .times
            .front()
            .is_some_and(|&first| now.duration_since(first) > bound.window)
        {
            self.times.pop_front();
        }
        if self.times.len() >= bound.failures {
            self.failed = true;
        }
    }
}

/// Why an exchange got no answer: each ends the instance.
enum Failure {
    /// No answer within the timeout given.
    Timeout,
    /// The standard output ended, or the standard input refused the request.
    Crashed(String),
    /// A line that is not the answer.
    NotAnAnswer { line: Vec<u8>, reason: String },
}

impl Failure {
    /// The error the caller reads; `start_timeout` is the timeout a [`Failure::Timeout`] waited.
    fn into_kind(self, start_timeout: Duration) -> SupervisionErrorKind {
        match self {
            Failure::Timeout => SupervisionErrorKind::StartTimeout(start_timeout),
            Failure::Crashed(why) => SupervisionErrorKind::Crashed(why),
            Failure::NotAnAnswer { line, reason } => {
                SupervisionErrorKind::NotAnAnswer { line, reason }
            }
        }
    }
}

/// One running process of the backend.
#[derive(Debug)]
struct Instance {
    child: Child,
    /// `None` once step 1 of the stop sequence dropped it.
    stdin: Option<ChildStdin>,
    /// The lines of the backend's standard output, each with its ending, sent by a reader thread,
    /// which ends, disconnecting the channel, when the output ends or a read fails.
    lines: Receiver<Vec<u8>>,
    /// Disconnected when the thread that appends the backend's standard error to the log ends;
    /// the stop waits for it, within a bound.
    stderr_done: Option<Receiver<()>>,
    next_id: u64,
}

impl Instance {
    fn spawn(command: &BackendCommand) -> Result<Instance, SupervisionErrorKind> {
        let log = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&command.log)
            .map_err(SupervisionErrorKind::Log)?;
        // The environment is inherited: `Command` passes the calling process's own unless told
        // otherwise (#backend-environment of `milestone@plans@backend-protocol`).
        let mut child = Command::new(&command.program)
            .args(&command.args)
            .current_dir(&command.working_dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(SupervisionErrorKind::Spawn)?;
        let stdin = child.stdin.take().expect("stdin was piped");
        let stdout = child.stdout.take().expect("stdout was piped");
        let stderr = child.stderr.take().expect("stderr was piped");
        // Both output pipes are drained by threads of their own, so a backend that fills one while
        // the supervision waits on the other never blocks. The reader of standard output is not
        // joined: it ends when the output ends, or at its next line once its receiver is dropped.
        // Where a process the backend started holds the output open and writes nothing, it
        // outlives the stop.
        let (sender, lines) = mpsc::channel();
        thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            loop {
                let mut line = Vec::new();
                match reader.read_until(b'\n', &mut line) {
                    Ok(0) | Err(_) => return,
                    Ok(_) => {
                        if sender.send(line).is_err() {
                            return;
                        }
                    }
                }
            }
        });
        let (done, stderr_done) = mpsc::channel::<()>();
        thread::spawn(move || {
            copy_lines(stderr, log);
            // Dropping the sender, here or in a panic's unwinding, disconnects the stop's receiver.
            drop(done);
        });
        Ok(Instance {
            child,
            stdin: Some(stdin),
            lines,
            stderr_done: Some(stderr_done),
            next_id: 0,
        })
    }

    /// Writes one request and reads lines until its answer, within `timeout` where one is given,
    /// a timeout too large to add to the present instant bounding nothing. Returns the answer, a
    /// result or an error object, or the failure that ends the instance.
    fn exchange(
        &mut self,
        method: &str,
        params: Option<Value>,
        timeout: Option<Duration>,
    ) -> Result<Result<Value, ErrorObject>, Failure> {
        self.judge_queued()?;
        let deadline = timeout.and_then(|timeout| Instant::now().checked_add(timeout));
        let id = self.next_id;
        self.next_id += 1;
        let request = Request {
            id: Some(Value::from(id)),
            method: method.to_owned(),
            params,
        };
        let stdin = self
            .stdin
            .as_mut()
            .expect("stdin is dropped only by the stop, after which no request is sent");
        write_message(stdin, &request)
            .map_err(|error| Failure::Crashed(format!("writing the request failed: {error}")))?;
        // When the backend's process ended, if it did while the request was in flight. Its
        // standard output can outlive it, held open by a process it started, so its end is watched
        // as well as the end of the output.
        let mut exited: Option<Instant> = None;
        loop {
            if exited.is_none() && matches!(self.child.try_wait(), Ok(Some(_))) {
                exited = Some(Instant::now());
            }
            if exited.is_some_and(|exited| exited.elapsed() >= DRAIN_AFTER_EXIT) {
                return Err(Failure::Crashed(
                    "its process ended before the answer".to_owned(),
                ));
            }
            // Checked on every pass, so that a backend that writes lines faster than they are read,
            // empty ones that are skipped included, cannot hold the handshake past its timeout.
            if deadline.is_some_and(|deadline| Instant::now() >= deadline) {
                return Err(Failure::Timeout);
            }
            let raw = match self.lines.recv_timeout(WATCH) {
                Ok(raw) => raw,
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => {
                    return Err(Failure::Crashed(
                        "its standard output ended before the answer".to_owned(),
                    ))
                }
            };
            match judge_line(&raw, id) {
                Line::Skip => {}
                Line::Answer(outcome) => return Ok(outcome),
                Line::NotAnAnswer(reason) => {
                    return Err(Failure::NotAnAnswer {
                        line: strip_ending(&raw).to_vec(),
                        reason,
                    })
                }
            }
        }
    }

    /// Judges the lines the backend wrote while no request was in flight, before a request is
    /// written: an empty line is skipped, and any other line is no answer, since no request was
    /// there to answer, and fails the request about to be written, which is then not written.
    fn judge_queued(&mut self) -> Result<(), Failure> {
        while let Ok(raw) = self.lines.try_recv() {
            let line = strip_ending(&raw);
            if !line.is_empty() {
                return Err(Failure::NotAnAnswer {
                    line: line.to_vec(),
                    reason: "it came while no request was in flight".to_owned(),
                });
            }
        }
        Ok(())
    }

    /// Runs the stop sequence of the milestone's second mapping table, then waits, at most
    /// [`DRAIN_AFTER_EXIT`], for the copy of the standard error to end. When it returns, the process
    /// has ended, and the log holds every line it wrote on its standard error, unless a process
    /// it started holds that standard error open: the copy then goes on, detached, and appends
    /// that process's lines to the log until it closes it.
    fn stop(&mut self, config: &SupervisionConfig) -> StopStep {
        let step = self.end_process(config);
        if let Some(done) = self.stderr_done.take() {
            // The copy ends at the end of the standard error, which the process's end closes,
            // unless a process the backend started holds it open, as a task of an executor backend
            // can; a join with no bound would then wait for that process.
            let _ = done.recv_timeout(DRAIN_AFTER_EXIT);
        }
        step
    }

    fn end_process(&mut self, config: &SupervisionConfig) -> StopStep {
        // Step 1: close the standard input; a backend exits at its end
        // (`design@protocol@long-lived-backend`). Step 2: wait.
        drop(self.stdin.take());
        if wait_until(&mut self.child, config.end_of_input_wait) {
            return StopStep::EndOfInput;
        }
        // Steps 3 and 4, on Unix only: SIGTERM to the backend's process alone, never to its
        // process group, since tasks an executor backend started must outlive it; then wait.
        // Windows has no request to terminate beyond closing the standard input.
        #[cfg(unix)]
        if let Ok(pid) = i32::try_from(self.child.id()) {
            use nix::sys::signal::{kill, Signal};
            use nix::unistd::Pid;
            // An error means the process is gone already, which the wait below sees.
            let _ = kill(Pid::from_raw(pid), Signal::SIGTERM);
            if wait_until(&mut self.child, config.terminate_wait) {
                return StopStep::Terminated;
            }
        }
        // Step 5: SIGKILL on Unix, `TerminateProcess` on Windows. `kill` returns `Ok` for a
        // process that already exited; its error, from the system's call, is not acted on, and
        // `wait` reaps the process either way.
        let _ = self.child.kill();
        let _ = self.child.wait();
        StopStep::Killed
    }
}

/// How long the supervision goes on reading a pipe of a backend once its process has ended: the
/// stop waits that long for the copy of the standard error to end, and a request in flight waits
/// that long for its answer on the standard output before it is a crash. The lines the process
/// wrote are then already in the pipe, and reading them takes far less than a second, so this
/// bound loses none of the backend's own lines; it bounds only the wait for a process the backend
/// started that holds the pipe open.
const DRAIN_AFTER_EXIT: Duration = Duration::from_secs(1);

/// How long a wait for a line of the standard output lasts before the supervision checks again
/// whether the backend's process has ended.
const WATCH: Duration = Duration::from_millis(20);

/// Waits up to `wait` for the process to exit, reaping it, and returns whether it did; a `wait` too
/// large to add to the present instant waits with no bound. The standard library offers no wait
/// with a timeout, so the process is polled.
fn wait_until(child: &mut Child, wait: Duration) -> bool {
    const POLL: Duration = Duration::from_millis(10);
    let Some(deadline) = Instant::now().checked_add(wait) else {
        return child.wait().is_ok();
    };
    loop {
        // A failure to query the process is read as a process still running: the next steps end
        // it, and step 5's `wait` reaps it.
        if let Ok(Some(_)) = child.try_wait() {
            return true;
        }
        let now = Instant::now();
        if now >= deadline {
            return false;
        }
        thread::sleep(POLL.min(deadline - now));
    }
}

/// Appends each line of `stderr` to `log` as it was read, its ending included, until the stream
/// ends. A last line with no newline is ended with one, so that it is never joined to the first
/// line of the next instance in the log. A write that fails drops that line and the copy goes on,
/// so the backend never blocks on a full pipe.
fn copy_lines(stderr: impl io::Read, mut log: impl Write) {
    let mut reader = BufReader::new(stderr);
    let mut line = Vec::new();
    loop {
        line.clear();
        match reader.read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) => {
                if !line.ends_with(b"\n") {
                    line.push(b'\n');
                }
                let _ = log.write_all(&line);
            }
        }
    }
}

/// What a line of the backend's standard output is, while the request `id` is in flight.
#[derive(Debug, PartialEq)]
enum Line {
    /// An empty line, skipped as the serving loop skips one (`design@protocol@empty-line-skipped`).
    Skip,
    /// The answer to the request: its result or its error object.
    Answer(Result<Value, ErrorObject>),
    /// Any other line, with why it is no answer: the stream can no longer be trusted
    /// (`design@protocol@stdout-protocol-only`).
    NotAnAnswer(String),
}

fn judge_line(raw: &[u8], id: u64) -> Line {
    let line = strip_ending(raw);
    if line.is_empty() {
        return Line::Skip;
    }
    let Ok(text) = std::str::from_utf8(line) else {
        return Line::NotAnAnswer("it is not valid UTF-8".to_owned());
    };
    // The library's message names a limit it refused the line at, such as the depth of nesting
    // (`design@protocol@points-left-open`).
    let value = match serde_json::from_str::<Value>(text) {
        Ok(value) => value,
        Err(error) => return Line::NotAnAnswer(format!("it is not one JSON value: {error}")),
    };
    if Request::from_value(value.clone()).is_some() {
        return Line::NotAnAnswer(
            "it is a request or a notification, which a backend never sends".to_owned(),
        );
    }
    let Some(response) = Response::from_value(value) else {
        return Line::NotAnAnswer("it is no JSON-RPC 2.0 response".to_owned());
    };
    // JSON-RPC 2.0, section 5: a server that could not detect the id of a request answers its
    // error with a null id. With one request in flight, such an error can only answer that one; a
    // null id with a result answers nothing.
    let null_id_error = response.id.is_null() && response.outcome.is_err();
    if response.id != id && !null_id_error {
        return Line::NotAnAnswer(format!(
            "it answers the id {}, while the request in flight has the id {id}",
            response.id
        ));
    }
    Line::Answer(response.outcome)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn not_an_answer(line: &[u8]) -> String {
        match judge_line(line, 7) {
            Line::NotAnAnswer(reason) => reason,
            other => panic!("not refused: {other:?}"),
        }
    }

    // The core's reading of a line of standard output: an empty line is skipped.
    #[test]
    fn empty_line_is_skipped() {
        assert_eq!(judge_line(b"\n", 7), Line::Skip);
        assert_eq!(judge_line(b"\r\n", 7), Line::Skip);
    }

    // A line that is not UTF-8 is no answer.
    #[test]
    fn line_not_utf8_is_no_answer() {
        assert!(not_an_answer(b"\xff\xfe\n").contains("UTF-8"));
    }

    // A line that is not one JSON value is no answer, and a value the library refuses at its depth
    // limit says so.
    #[test]
    fn line_not_json_is_no_answer_and_the_depth_limit_says_so() {
        assert!(not_an_answer(b"not json\n").contains("not one JSON value"));
        let deep = format!(
            r#"{{"jsonrpc":"2.0","id":7,"result":{}{}}}"#,
            "[".repeat(128),
            "]".repeat(128)
        );
        assert!(not_an_answer(deep.as_bytes()).contains("recursion limit"));
    }

    // A request or a notification from the backend is no answer, with its own reason.
    #[test]
    fn request_from_the_backend_is_no_answer() {
        for line in [
            r#"{"jsonrpc":"2.0","id":7,"method":"m"}"#,
            r#"{"jsonrpc":"2.0","method":"m"}"#,
            r#"{"jsonrpc":"2.0","id":7,"method":"m","result":1}"#,
        ] {
            assert!(
                not_an_answer(line.as_bytes()).contains("request or a notification"),
                "{line}"
            );
        }
    }

    // A value that is no response is no answer.
    #[test]
    fn value_that_is_no_response_is_no_answer() {
        assert!(not_an_answer(b"[]").contains("no JSON-RPC 2.0 response"));
    }

    // A response to another id is no answer, a null id with a result included.
    #[test]
    fn response_to_another_id_is_no_answer() {
        assert!(not_an_answer(br#"{"jsonrpc":"2.0","id":8,"result":1}"#).contains("the id 8"));
        assert!(not_an_answer(br#"{"jsonrpc":"2.0","id":null,"result":1}"#).contains("id null"));
    }

    // The response with the request's id is the answer, and an error with a null id answers the
    // request in flight (JSON-RPC 2.0, section 5).
    #[test]
    fn response_with_the_id_or_a_null_id_error_is_the_answer() {
        assert_eq!(
            judge_line(br#"{"jsonrpc":"2.0","id":7,"result":1}"#, 7),
            Line::Answer(Ok(json!(1)))
        );
        assert_eq!(
            judge_line(
                br#"{"jsonrpc":"2.0","id":null,"error":{"code":-32600,"message":"Invalid Request"}}"#,
                7
            ),
            Line::Answer(Err(ErrorCode::InvalidRequest.error(None)))
        );
    }

    // The restart bound counts the failures within its window only.
    #[test]
    fn failures_outside_the_window_are_not_counted() {
        let bound = RestartBound {
            failures: 2,
            window: Duration::from_secs(10),
        };
        let start = Instant::now();
        let mut failures = Failures::default();
        failures.record(start, bound);
        failures.record(start + Duration::from_secs(11), bound);
        assert!(!failures.failed, "the first failure fell out of the window");
        failures.record(start + Duration::from_secs(12), bound);
        assert!(failures.failed);
    }

    // A -32001 without both versions as strings is a refusal of `initialize`, not of the version.
    #[test]
    fn refusal_without_both_versions_is_an_initialize_refusal() {
        let error = ErrorCode::ProtocolVersionRefused.error(Some(json!({ "supported": "1" })));
        assert!(matches!(
            refusal(error.clone()),
            SupervisionErrorKind::InitializeRefused(refused) if refused == error
        ));
        let both = ErrorCode::ProtocolVersionRefused
            .error(Some(json!({ "supported": "1", "requested": "2" })));
        assert!(matches!(
            refusal(both),
            SupervisionErrorKind::VersionRefused { supported, requested }
                if supported == "1" && requested == "2"
        ));
    }

    // A last line of standard error with no newline is ended with one in the log.
    #[test]
    fn last_stderr_line_is_ended_in_the_log() {
        let mut log = Vec::new();
        copy_lines(&b"one\ntwo"[..], &mut log);
        assert_eq!(log, b"one\ntwo\n");
    }
}
