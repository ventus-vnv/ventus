//! The claims of slice 5 of the backend protocol: the independent test backend, the package
//! `path@ventus@tools/independent-test-backend/`, written from the generated reference document
//! alone and linking no package of ventus, is served through the crate's supervision, one process
//! per role, and each of its answers decodes into the crate's types.
//!
//! Cargo sets `CARGO_BIN_EXE_<name>` only for the binary targets of the package under test, so
//! the test builds the other package's two binaries itself, with the cargo that builds this test,
//! once per run of this file. It builds them into a target directory of its own, under
//! `CARGO_TARGET_TMPDIR`, which lies inside whatever target directory the outer cargo uses, where a
//! path to the workspace's `target/` would miss a target directory set elsewhere and would build
//! into another one than the outer cargo's. This file holds these tests alone, so that the build does not load the machine beside the
//! timing-bound tests of `path@protocol@tests/supervision.rs` (`issue@protocol@restart-test-intermittent`):
//! cargo runs one test binary at a time.

use std::ffi::OsString;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Map, Value};
use ventus_protocol::executor::{self, KillResult, StartResult, StatesResult};
use ventus_protocol::project::{
    self, ArtifactsResult, PrepareResult, ProvenanceResult, ReferenceResult, StudiesResult,
    TasksResult,
};
use ventus_protocol::{
    decode_result, BackendCommand, InitializeResult, OptionValues, RestartBound, Role, StopStep,
    SupervisionConfig, Supervisor, VersionRefusal, PROTOCOL_VERSION,
};

/// The package of the independent test backend, and its version, which its replies to
/// `initialize` carry.
const PACKAGE: &str = "ventus-independent-test-backend";
const PACKAGE_VERSION: &str = "0.1.0";

/// The directory the binaries are built into, once for every test of this file.
fn binaries() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let target = Path::new(env!("CARGO_TARGET_TMPDIR")).join("independent-backend-binaries");
        let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.toml");
        let status = Command::new(env!("CARGO"))
            .args([
                "build",
                "--quiet",
                "--bins",
                "-p",
                PACKAGE,
                "--manifest-path",
            ])
            .arg(&workspace)
            .arg("--target-dir")
            .arg(&target)
            .status()
            .expect("cargo starts");
        assert!(status.success(), "cargo builds {PACKAGE}: {status}");
        target.join("debug")
    })
}

/// The binary of the independent test backend that serves `role`.
fn binary(role: Role) -> PathBuf {
    let name = match role {
        Role::Project => "independent-test-backend-project",
        Role::Executor => "independent-test-backend-executor",
    };
    binaries().join(format!("{name}{}", std::env::consts::EXE_SUFFIX))
}

/// A supervisor of the binary that serves `role`, named after the test, in a directory of its
/// own under `CARGO_TARGET_TMPDIR`.
fn supervisor(test: &str, role: Role) -> Supervisor {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("independent_backend")
        .join(test);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("the test's directory is created");
    let command = BackendCommand {
        name: format!("independent-{test}"),
        program: OsString::from(binary(role)),
        args: Vec::new(),
        working_dir: dir.clone(),
        log: dir.join("log"),
        options: OptionValues::new(),
    };
    let config = SupervisionConfig {
        start_timeout: Duration::from_secs(5),
        end_of_input_wait: Duration::from_secs(5),
        terminate_wait: Duration::from_millis(500),
        restart_bound: RestartBound {
            failures: 1,
            window: Duration::from_secs(60),
        },
    };
    Supervisor::new(command, config)
}

fn params(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        other => panic!("params are an object, not {other}"),
    }
}

/// Sends one request and decodes its answer into `T` as the crate decodes a result, refusing a
/// member that `T` does not declare (`design@protocol@result-members-refused`).
fn ask<T: DeserializeOwned + Serialize + PartialEq>(
    backend: &mut Supervisor,
    method: &str,
    value: Value,
) -> T {
    let result = backend
        .request(method, params(value))
        .unwrap_or_else(|error| panic!("{method} is answered: {error}"));
    decode_result::<T>(result.clone())
        .unwrap_or_else(|error| panic!("the answer to {method}, {result}, decodes: {error}"))
}

/// Claim 1: the handshake of each process names the role its binary serves, with the backend's
/// name and version.
#[test]
fn handshake_names_each_binary_role() {
    for (role, name) in [
        (Role::Project, "independent-test-backend-project"),
        (Role::Executor, "independent-test-backend-executor"),
    ] {
        let mut backend = supervisor(&format!("handshake-{name}"), role);
        let reply: InitializeResult = backend
            .start()
            .unwrap_or_else(|error| panic!("{name} is handshaken: {error}"))
            .clone();
        assert_eq!(reply.role, role, "{name}");
        assert_eq!(reply.name, name);
        assert_eq!(reply.version, PACKAGE_VERSION, "{name}");
        assert_eq!(reply.executor.is_some(), role == Role::Executor, "{name}");
        backend.stop();
    }
}

/// Claim 2, the project role: each message of the role is answered with a value of its type.
/// `project/reference` is asked since the backend declares the capability `reference`.
#[test]
fn each_project_message_is_answered_with_its_type() {
    let mut backend = supervisor("project-role-messages", Role::Project);
    let reply = backend.start().expect("the project backend is handshaken");
    assert!(reply.capabilities.reference, "it declares `reference`");

    let studies: StudiesResult = ask(&mut backend, project::STUDIES, json!({}));
    let study = studies.studies.first().expect("one study").id.clone();
    let run = "/runs/one";
    let of_study = json!({ "study": study, "run": run });
    let _: PrepareResult = ask(&mut backend, project::PREPARE, of_study.clone());
    let tasks: TasksResult = ask(&mut backend, project::TASKS, of_study.clone());
    assert!(!tasks.tasks.is_empty(), "the study has a task");
    let artifacts: ArtifactsResult = ask(&mut backend, project::ARTIFACTS, of_study.clone());
    assert!(
        !artifacts.artifacts.is_empty(),
        "the study declares an artifact"
    );
    let _: ProvenanceResult = ask(&mut backend, project::PROVENANCE, of_study);
    let reference: ReferenceResult = ask(
        &mut backend,
        project::REFERENCE,
        json!({ "study": study, "reference": "previous" }),
    );
    assert!(
        !reference.artifacts.is_empty(),
        "the reference holds an artifact"
    );
    backend.stop();
}

/// Claim 2, the executor role: each message of the role is answered with a value of its type,
/// the handle `executor/start` returns passed back as it came.
#[test]
fn each_executor_message_is_answered_with_its_type() {
    let mut backend = supervisor("executor-role-messages", Role::Executor);
    backend.start().expect("the executor backend is handshaken");

    let task = json!({
        "argv": ["true"],
        "env": {},
        "resources": { "cores": 1 },
        "stdout": "one/run.out",
        "stderr": "one/run.err",
        "working_dir": "one",
    });
    let started: StartResult = ask(
        &mut backend,
        executor::START,
        json!({ "run": "/runs/one", "task": task }),
    );
    let handles = json!({ "handles": [started.handle] });
    let states: StatesResult = ask(&mut backend, executor::STATUS, handles.clone());
    assert_eq!(states.states.len(), 1, "one state per handle");
    let mut wait = handles.clone();
    wait["timeout_s"] = json!(1);
    let states: StatesResult = ask(&mut backend, executor::WAIT, wait);
    assert_eq!(states.states.len(), 1, "one state per handle");
    let _: KillResult = ask(&mut backend, executor::KILL, handles);
    backend.stop();
}

/// Claim 3: a raw `initialize` with another version, written to the process directly, bypassing
/// the supervision, which sends only the crate's version, is refused with -32001 and both versions.
#[test]
fn another_version_is_refused_with_both_versions() {
    for role in [Role::Project, Role::Executor] {
        let mut child = Command::new(binary(role))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("the backend starts");
        let requested = format!("{PROTOCOL_VERSION}.9");
        let request = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": { "protocol": requested, "options": {} },
        });
        let mut stdin = child.stdin.take().expect("stdin is piped");
        writeln!(stdin, "{request}").expect("the request is written");
        drop(stdin);
        let mut line = String::new();
        BufReader::new(child.stdout.take().expect("stdout is piped"))
            .read_line(&mut line)
            .expect("the answer is read");
        child
            .wait()
            .expect("the backend exits at the end of its input");

        let answer: Value = serde_json::from_str(&line).expect("the answer is JSON");
        assert_eq!(answer["id"], json!(1), "{role:?}: {answer}");
        assert_eq!(answer["error"]["code"], json!(-32001), "{role:?}: {answer}");
        let refusal: VersionRefusal = serde_json::from_value(answer["error"]["data"].clone())
            .unwrap_or_else(|error| panic!("{role:?}: the data is a VersionRefusal: {error}"));
        assert_eq!(
            refusal,
            VersionRefusal {
                supported: PROTOCOL_VERSION.to_owned(),
                requested,
            },
            "{role:?}"
        );
    }
}

/// Claim 4: the stop sequence ends each process at its first step, the end of its input.
#[test]
fn stop_ends_each_process_at_end_of_input() {
    for role in [Role::Project, Role::Executor] {
        let mut backend = supervisor(&format!("stop-{role:?}"), role);
        backend.start().expect("the backend is handshaken");
        assert_eq!(backend.stop(), Some(StopStep::EndOfInput), "{role:?}");
    }
}
