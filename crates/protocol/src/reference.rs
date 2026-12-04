//! The generator of the protocol's two committed files: the JSON Schema of every message, and the
//! reference document that authors of backends in any language read.
//!
//! The Rust types of this crate are the source of the protocol; both files are generated from them
//! (`design@protocol@protocol-source`). `cargo x protocol-reference` writes
//! them, and the tests of `path@protocol@tests/reference.rs` fail when the committed files differ
//! from what the types generate, or when the schema changed under an unchanged
//! [`PROTOCOL_VERSION`].

use std::fmt::Write as _;

use schemars::{JsonSchema, SchemaGenerator};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::executor::{
    Capacity, ExecutorDeclaration, HandlesParams, KillResult, StartParams, StartResult,
    StatesResult, TaskEnd, TaskState, WaitParams,
};
use crate::initialize::{Capabilities, InitializeParams, InitializeResult, Role, VersionRefusal};
use crate::message::ErrorCode;
use crate::options::{OptionDeclaration, OptionKind, OptionRefusal, OptionValue};
use crate::project::{
    Artifact, ArtifactsResult, Attachment, Comparator, PrepareResult, Produced, ProvenanceResult,
    ReferenceArtifact, ReferenceParams, ReferenceResult, StudiesParams, StudiesResult, Study,
    StudyParams, StudyTask, TasksResult,
};
use crate::task::{Resources, TaskDescription};
use crate::{executor, project, PROTOCOL_VERSION};

/// The path of the schema, relative to the protocol crate's directory.
pub const SCHEMA_PATH: &str = "reference/protocol.schema.json";
/// The path of the reference document, relative to the protocol crate's directory.
pub const DOCUMENT_PATH: &str = "reference/protocol.md";
/// The command that writes both files.
pub const COMMAND: &str = "cargo x protocol-reference";

/// The opening of the line of the reference document that holds the guard's pair.
const GUARD_PREFIX: &str = "Protocol version: `";

/// The two generated files, as text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Generated {
    /// The JSON Schema, at [`SCHEMA_PATH`].
    pub schema: String,
    /// The reference document, at [`DOCUMENT_PATH`].
    pub document: String,
}

/// The pair the reference document records: a protocol version, and the SHA-256 of the schema
/// generated under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guard {
    /// The protocol version.
    pub version: String,
    /// The SHA-256 of the schema's bytes, in lowercase hexadecimal.
    pub schema_sha256: String,
}

/// Reads the guard's pair from a reference document, or `None` where it holds no such line.
#[must_use]
pub fn read_guard(document: &str) -> Option<Guard> {
    let line = document
        .lines()
        .find_map(|l| l.strip_prefix(GUARD_PREFIX))?;
    let (version, rest) = line.split_once('`')?;
    let hash = rest.split('`').nth(1)?;
    Some(Guard {
        version: version.to_owned(),
        schema_sha256: hash.to_owned(),
    })
}

/// The SHA-256 of a schema's text, as `sha256sum` prints it for the committed file.
#[must_use]
pub fn schema_sha256(schema: &str) -> String {
    Sha256::digest(schema.as_bytes())
        .iter()
        .fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

/// Generates both files from the types.
///
/// The reference document records the pair of [`PROTOCOL_VERSION`] and the schema's hash. Where
/// `committed`, the pair the committed document holds, has the same version, it is kept as it is,
/// whatever the schema's hash now: a schema that changed under an unchanged version then keeps the
/// committed hash, so that the guard's test still fails after the files are written again. A new
/// pair, of [`PROTOCOL_VERSION`] and the schema's hash, is written where `committed` holds another
/// version, or is `None`, as where no document is committed.
#[must_use]
pub fn generate(committed: Option<&Guard>) -> Generated {
    let schema = schema();
    let guard = match committed {
        Some(guard) if guard.version == PROTOCOL_VERSION => guard.clone(),
        _ => Guard {
            version: PROTOCOL_VERSION.to_owned(),
            schema_sha256: schema_sha256(&schema),
        },
    };
    let document = document(&schema, &guard);
    Generated { schema, document }
}

/// Decodes a JSON value into an example's type and compares it with the example.
type ReadsBack = dyn Fn(&Value) -> Result<(), String>;

/// One example of a message's params or result: its JSON, and a check that a JSON value reads back
/// as the same example.
pub struct Example {
    /// The name of the example's type in the schema's `$defs`.
    pub type_name: String,
    /// The example, written as JSON.
    pub json: Value,
    reads_back: Box<ReadsBack>,
}

impl Example {
    fn of<T>(generator: &mut SchemaGenerator, value: T) -> Example
    where
        T: Serialize + DeserializeOwned + JsonSchema + PartialEq + std::fmt::Debug + 'static,
    {
        let _ = generator.subschema_for::<T>();
        let json = serde_json::to_value(&value).expect("an example serialises");
        Example {
            type_name: T::schema_name().into_owned(),
            json,
            reads_back: Box::new(move |read| {
                let read: T = serde_json::from_value(read.clone()).map_err(|e| e.to_string())?;
                if read == value {
                    Ok(())
                } else {
                    Err(format!("read back as {read:?}, not {value:?}"))
                }
            }),
        }
    }

    /// Checks that `json` decodes into the example's type and equals the example.
    ///
    /// # Errors
    ///
    /// Returns why where it does not decode, or decodes to another value.
    pub fn reads_back(&self, json: &Value) -> Result<(), String> {
        (self.reads_back)(json)
    }
}

/// A message of the protocol: a method, the role that serves it, and an example of its params and
/// of its result.
pub struct Message {
    /// The method's name.
    pub method: &'static str,
    /// The role whose backends serve it, or `None` for `initialize`, which every backend serves.
    pub role: Option<Role>,
    /// When ventus sends it, and what it asks.
    pub summary: &'static str,
    /// An example of its params.
    pub params: Example,
    /// An example of its result.
    pub result: Example,
}

/// Every message, in the order of the reference document, each with its examples; the types of
/// the examples are registered in `generator`.
pub fn messages(generator: &mut SchemaGenerator) -> Vec<Message> {
    let task = example_task();
    let study = || StudyParams {
        study: "channel/laminar".to_owned(),
        run: "/data/runs/2026-12-04T10-00".to_owned(),
    };
    let handles = vec![
        json!({"pid": 4242, "status_file": "tasks/run-1.status"}),
        json!(4243),
    ];
    vec![
        Message {
            method: "initialize",
            role: None,
            // The first request to every process (`design@protocol@version-exchange`).
            summary: "The first request ventus sends a backend process. It carries the protocol version and the values of the backend's options; the result names the backend, its role, its capabilities and its options, and for an executor its capacities.",
            params: Example::of(
                generator,
                InitializeParams {
                    protocol: PROTOCOL_VERSION.to_owned(),
                    options: [
                        ("solver".to_owned(), OptionValue::String("/opt/solver/bin/solve".to_owned())),
                        ("jobs".to_owned(), OptionValue::Integer(4)),
                    ]
                    .into_iter()
                    .collect(),
                },
            ),
            result: Example::of(
                generator,
                InitializeResult {
                    name: "example-project".to_owned(),
                    version: "1.4.0".to_owned(),
                    role: Role::Project,
                    capabilities: Capabilities { reference: true },
                    options: vec![
                        OptionDeclaration {
                            name: "solver".to_owned(),
                            kind: OptionKind::String,
                            default: OptionValue::String("solve".to_owned()),
                            description: "The solver program the studies run.".to_owned(),
                        },
                        OptionDeclaration {
                            name: "jobs".to_owned(),
                            kind: OptionKind::Integer,
                            default: OptionValue::Integer(1),
                            description: "The processes of each study's run.".to_owned(),
                        },
                        OptionDeclaration {
                            name: "mesh".to_owned(),
                            kind: OptionKind::Choice {
                                values: vec!["coarse".to_owned(), "fine".to_owned()],
                            },
                            default: OptionValue::String("coarse".to_owned()),
                            description: "The mesh the studies use.".to_owned(),
                        },
                    ],
                    executor: None,
                },
            ),
        },
        Message {
            method: "initialize",
            role: Some(Role::Executor),
            summary: "The same request, answered by an executor backend: its result adds `executor`, the capacities of its resources and its polling interval.",
            params: Example::of(
                generator,
                InitializeParams {
                    protocol: PROTOCOL_VERSION.to_owned(),
                    options: Default::default(),
                },
            ),
            result: Example::of(
                generator,
                InitializeResult {
                    name: "example-executor".to_owned(),
                    version: "0.9.1".to_owned(),
                    role: Role::Executor,
                    capabilities: Capabilities::default(),
                    options: Vec::new(),
                    executor: Some(ExecutorDeclaration {
                        capacities: [
                            ("cores".to_owned(), Capacity { amount: 16, oversubscribable: true }),
                            ("gpus".to_owned(), Capacity { amount: 2, oversubscribable: false }),
                        ]
                        .into_iter()
                        .collect(),
                        polling_interval_s: 1.0,
                    }),
                },
            ),
        },
        Message {
            method: project::STUDIES,
            role: Some(Role::Project),
            summary: "Lists every study of the project, once per campaign, skipped studies included. ventus selects among them by the user's patterns on their identities and labels.",
            params: Example::of(generator, StudiesParams {}),
            result: Example::of(
                generator,
                StudiesResult {
                    studies: vec![
                        Study {
                            id: "channel/laminar".to_owned(),
                            labels: vec!["fast".to_owned(), "2d".to_owned()],
                            skip_reason: None,
                        },
                        Study {
                            id: "channel/turbulent".to_owned(),
                            labels: vec!["slow".to_owned()],
                            skip_reason: Some("the turbulence module is not built".to_owned()),
                        },
                    ],
                },
            ),
        },
        Message {
            method: project::PREPARE,
            role: Some(Role::Project),
            summary: "Describes the task that prepares a study in the run, such as a copy of its files, or none.",
            params: Example::of(generator, study()),
            result: Example::of(generator, PrepareResult { task: Some(example_copy()) }),
        },
        Message {
            method: project::TASKS,
            role: Some(Role::Project),
            summary: "Describes a study's tasks and their dependencies, once its preparation has ended.",
            params: Example::of(generator, study()),
            result: Example::of(
                generator,
                TasksResult {
                    tasks: vec![
                        StudyTask {
                            id: "mesh".to_owned(),
                            depends_on: Vec::new(),
                            description: TaskDescription {
                                argv: vec!["make-mesh".to_owned(), "--fine".to_owned()],
                                stdout: "channel/laminar/mesh.out".to_owned(),
                                stderr: "channel/laminar/mesh.err".to_owned(),
                                walltime_s: None,
                                resources: Resources {
                                    cores: 1,
                                    processes: 1,
                                    other: Default::default(),
                                },
                                ..task.clone()
                            },
                        },
                        StudyTask {
                            id: "run".to_owned(),
                            depends_on: vec!["mesh".to_owned()],
                            description: task.clone(),
                        },
                    ],
                },
            ),
        },
        Message {
            method: project::ARTIFACTS,
            role: Some(Role::Project),
            summary: "Declares a study's artifacts and attachments, once its tasks have ended, a failed task included.",
            params: Example::of(generator, study()),
            result: Example::of(
                generator,
                ArtifactsResult {
                    artifacts: vec![
                        Artifact {
                            name: "profile.csv".to_owned(),
                            kind: "table".to_owned(),
                            optional: false,
                            comparator: Some(Comparator {
                                name: "relative".to_owned(),
                                options: [("tolerance".to_owned(), json!(1e-6))]
                                    .into_iter()
                                    .collect::<Map<_, _>>(),
                            }),
                            produced: Produced::Produced {
                                path: "channel/laminar/profile.csv".to_owned(),
                            },
                            warnings: vec!["2 of 400 points are extrapolated".to_owned()],
                        },
                        Artifact {
                            name: "residuals.txt".to_owned(),
                            kind: "text".to_owned(),
                            optional: true,
                            comparator: None,
                            produced: Produced::NotProduced {
                                reason: "the run ended before its first iteration".to_owned(),
                            },
                            warnings: Vec::new(),
                        },
                    ],
                    attachments: vec![
                        Attachment {
                            name: "report.pdf".to_owned(),
                            produced: Produced::Produced {
                                path: "channel/laminar/report.pdf".to_owned(),
                            },
                        },
                        Attachment {
                            name: "archive.tar".to_owned(),
                            produced: Produced::NotProduced {
                                reason: "the disk was full".to_owned(),
                            },
                        },
                    ],
                },
            ),
        },
        Message {
            method: project::PROVENANCE,
            role: Some(Role::Project),
            summary: "Reports what a study was produced with: the project's version, and what the options and the environment resolved to.",
            params: Example::of(generator, study()),
            result: Example::of(
                generator,
                ProvenanceResult {
                    project_version: "a1b2c3d".to_owned(),
                    resolved: [
                        ("solver.path".to_owned(), "/opt/solver/bin/solve".to_owned()),
                        (
                            "solver.sha256".to_owned(),
                            "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08".to_owned(),
                        ),
                    ]
                    .into_iter()
                    .collect(),
                },
            ),
        },
        Message {
            method: project::REFERENCE,
            role: Some(Role::Project),
            summary: "Supplies a study's artifacts from a reference the user named, with the version of the project that produced them; ventus copies them into the run. Sent only to a backend that declares the capability `reference`.",
            params: Example::of(
                generator,
                ReferenceParams {
                    study: "channel/laminar".to_owned(),
                    reference: "v1.3-results".to_owned(),
                },
            ),
            result: Example::of(
                generator,
                ReferenceResult {
                    project_version: "v1.3".to_owned(),
                    artifacts: vec![ReferenceArtifact {
                        name: "profile.csv".to_owned(),
                        path: "/data/references/v1.3/channel/laminar/profile.csv".to_owned(),
                    }],
                },
            ),
        },
        Message {
            method: executor::START,
            role: Some(Role::Executor),
            summary: "Starts a task, and returns its handle.",
            params: Example::of(
                generator,
                StartParams {
                    run: "/data/runs/2026-12-04T10-00".to_owned(),
                    task: task.clone(),
                },
            ),
            result: Example::of(generator, StartResult { handle: handles[0].clone() }),
        },
        Message {
            method: executor::STATUS,
            role: Some(Role::Executor),
            summary: "Reads the state of each task, at once.",
            params: Example::of(generator, HandlesParams { handles: handles.clone() }),
            result: Example::of(
                generator,
                StatesResult {
                    states: vec![
                        TaskState::Running { detail: None },
                        TaskState::Ended {
                            end: TaskEnd::Exited { exit_code: 0 },
                            detail: None,
                        },
                    ],
                },
            ),
        },
        Message {
            method: executor::KILL,
            role: Some(Role::Executor),
            summary: "Asks each task to end, queued tasks included, and answers at once; ventus then reads their states until each is final.",
            params: Example::of(generator, HandlesParams { handles: handles.clone() }),
            result: Example::of(generator, KillResult {}),
        },
        Message {
            method: executor::WAIT,
            role: Some(Role::Executor),
            summary: "Answers as soon as any of the tasks changes state, or when the timeout has passed, with the state of each task. The simplest executor sleeps for the timeout, then answers.",
            params: Example::of(
                generator,
                WaitParams {
                    handles: handles.clone(),
                    timeout_s: 30.0,
                },
            ),
            result: Example::of(
                generator,
                StatesResult {
                    states: vec![
                        TaskState::Ended {
                            end: TaskEnd::Signalled { signal: 9 },
                            detail: Some("killed".to_owned()),
                        },
                        TaskState::Queued {
                            detail: Some("PENDING (Resources)".to_owned()),
                        },
                    ],
                },
            ),
        },
    ]
}

fn example_task() -> TaskDescription {
    TaskDescription {
        argv: vec!["solve".to_owned(), "channel.data".to_owned()],
        env: [("OMP_NUM_THREADS".to_owned(), "2".to_owned())]
            .into_iter()
            .collect(),
        working_dir: "channel/laminar".to_owned(),
        stdout: "channel/laminar/run.out".to_owned(),
        stderr: "channel/laminar/run.err".to_owned(),
        walltime_s: Some(3600.0),
        resources: Resources {
            cores: 2,
            processes: 4,
            other: [("gpus".to_owned(), 1)].into_iter().collect(),
        },
    }
}

fn example_copy() -> TaskDescription {
    TaskDescription {
        argv: vec![
            "cp".to_owned(),
            "-r".to_owned(),
            "/srv/project/studies/channel/laminar".to_owned(),
            "channel/".to_owned(),
        ],
        env: Default::default(),
        working_dir: ".".to_owned(),
        stdout: "channel/laminar/prepare.out".to_owned(),
        stderr: "channel/laminar/prepare.err".to_owned(),
        walltime_s: Some(600.0),
        resources: Resources {
            cores: 1,
            processes: 1,
            other: Default::default(),
        },
    }
}

/// The schema of every type the messages use, and of the data of the errors, as one JSON Schema
/// document whose `$defs` holds each type under its name, pretty-printed and ended by a newline.
fn schema() -> String {
    let mut generator = SchemaGenerator::default();
    let _ = messages(&mut generator);
    let _ = generator.subschema_for::<VersionRefusal>();
    let _ = generator.subschema_for::<OptionRefusal>();
    let definitions = generator.take_definitions(true);
    let schema = json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "title": "The protocol between ventus and its backends",
        "description": format!("The types of the params and results of every message of protocol version {PROTOCOL_VERSION}, and of the data of its errors. The reference document protocol.md names the type of each message."),
        "$defs": definitions,
    });
    let mut text = serde_json::to_string_pretty(&schema).expect("a JSON value serialises");
    text.push('\n');
    text
}

/// One row of the table of what the serving loop answers, in the order it judges them
/// (`design@protocol@error-codes`).
struct Row {
    line: &'static str,
    answer: &'static str,
    code: Option<ErrorCode>,
    data: &'static str,
}

fn rows() -> [Row; 15] {
    [
        Row {
            line: "empty, once its ending is removed",
            answer: "none: the line is skipped",
            code: None,
            data: "",
        },
        Row {
            line: "not valid UTF-8, or not one JSON value (a line of spaces included)",
            answer: "an error, with a null `id`",
            code: Some(ErrorCode::ParseError),
            data: "the line without its ending, as a string",
        },
        Row {
            line: "a JSON array, a batch; or a value that is no request, a response included",
            answer: "an error, with a null `id`",
            code: Some(ErrorCode::InvalidRequest),
            data: "",
        },
        Row {
            line: "a notification, a request with no `id`",
            answer: "none: it is neither answered nor acted on",
            code: None,
            data: "",
        },
        Row {
            line: "before a successful `initialize`, any method but `initialize`",
            answer: "an error",
            code: Some(ErrorCode::NotInitialized),
            data: "",
        },
        Row {
            line: "`initialize` after a successful one",
            answer: "an error",
            code: Some(ErrorCode::AlreadyInitialized),
            data: "",
        },
        Row {
            line: "`initialize` whose params are not an object holding a string member `protocol`",
            answer: "an error",
            code: Some(ErrorCode::InvalidParams),
            data: "",
        },
        Row {
            line: "`initialize` whose `protocol` differs from the backend's version",
            answer: "an error; the backend stays uninitialised",
            code: Some(ErrorCode::ProtocolVersionRefused),
            data: "`VersionRefusal`",
        },
        Row {
            line: "`initialize` whose params do not otherwise decode into its type",
            answer: "an error",
            code: Some(ErrorCode::InvalidParams),
            data: "",
        },
        Row {
            line: "`initialize` with an option value the backend refuses",
            answer: "an error; the backend stays uninitialised",
            code: Some(ErrorCode::OptionRefused),
            data: "`OptionRefusal`",
        },
        Row {
            line: "`initialize` otherwise",
            answer: "its result",
            code: None,
            data: "",
        },
        Row {
            line: "any other method: one the backend does not serve",
            answer: "an error",
            code: Some(ErrorCode::MethodNotFound),
            data: "",
        },
        Row {
            line: "the same: params that are not an object of the method's type",
            answer: "an error",
            code: Some(ErrorCode::InvalidParams),
            data: "a string saying why",
        },
        Row {
            line: "the same: the backend failed while answering",
            answer: "an error",
            code: Some(ErrorCode::InternalError),
            data: "a string saying why",
        },
        Row {
            line: "the same: the backend answered",
            answer: "its result, written as the member `result`, a null included",
            code: None,
            data: "",
        },
    ]
}

/// The rules no type carries, each stated for an author of a backend. The comment above each names
/// the decision it states.
fn rules() -> Vec<&'static str> {
    vec![
        // `design@protocol@transport-framing`, `design@protocol@stdout-protocol-only`
        "**Framing.** Requests arrive on the backend's standard input, and answers go to its standard output. Each message is one line: compact JSON, with no newline inside it, ended by a newline. Split lines on the byte 0x0A alone, and remove one carriage return before it if present. Do not split on any other character: a JSON string may hold U+0085, U+2028 or U+2029 raw, and a function that also splits on them, such as Python's `str.splitlines`, cuts a message; in Python, read lines with `sys.stdin.buffer.readline()` or iterate over `sys.stdin`, which splits on newlines only.",
        // `design@protocol@stdout-protocol-only`, `design@protocol@logs-on-stderr`
        "**Standard output carries answers only.** Write nothing else to it, and let no library and no process you start write to it: ventus stops a backend that writes a line that is no answer. Write your logs to standard error, which ventus keeps in the run's record.",
        // `design@protocol@jsonrpc-messages`, `design@protocol@request-envelope`
        "**JSON-RPC 2.0.** A request is an object with `\"jsonrpc\": \"2.0\"`, an `id`, a `method` and `params`. Answer it with an object holding `\"jsonrpc\": \"2.0\"`, the same `id`, and either `result` or `error`; an error is an object with an integer `code`, a string `message` and, for some codes, `data`.",
        // `design@protocol@one-request-at-a-time`
        "**One request at a time.** ventus sends a request only once the previous one is answered. A backend is a loop that reads one line, answers it, and reads the next: it needs no threads. ventus cancels a request by ending the process.",
        // `design@protocol@only-ventus-initiates`, `design@protocol@notification-not-served`
        "**Only ventus starts an exchange.** A backend sends no request and no notification. A line with no `id` is a notification: answer nothing, and do nothing.",
        // `design@protocol@no-batches`
        "**No batch.** ventus sends no JSON array. Answer an array with one error -32600 and a null `id`.",
        // `design@protocol@initialize-params-by-name`
        "**Params are an object.** ventus gives the params of every message by name, as an object, `{}` where the message has none, never as an array.",
        // `design@protocol@unknown-members-not-judged`, `design@protocol@response-members-not-judged`
        "**Members beyond those declared.** A member of a request or of its params that this document does not declare is read as if it were absent: a backend ignores it. A result that holds such a member, itself or in any object it holds, is refused by ventus as an invalid reply, which names the member, so a member you misspell is reported. The open dictionaries are the exception, since their keys are names rather than members: a task's `resources`, whose keys other than `cores` and `processes` are the names of resources, an executor's `capacities`, the `resolved` of `project/provenance`, a comparator's `options`, and a handle, which is any JSON value.",
        // `design@protocol@version-exchange`
        "**The version is exact.** The first request is `initialize`, which carries the protocol version as its member `protocol`. Read that member and compare it before the other params, whose shape may differ between versions: accept the request only when it equals yours exactly, otherwise answer -32001 with both versions. Before a successful `initialize`, answer any other request with an `id` -32002; a notification gets no answer, before `initialize` as after it, as the table below orders.",
        // `design@protocol@one-role-per-backend-process`, `design@protocol@program-may-serve-either-role`
        "**One role per process.** A backend process holds one role, `project` or `executor`, which its reply to `initialize` names, and serves the messages of that role alone. One program may serve either role, in separate processes, chosen by the command line ventus starts it with.",
        // `design@protocol@long-lived-backend`, `design@protocol@stop-sequence`
        "**Exit at the end of your input.** A backend process answers requests until its standard input ends, then exits. That is how ventus stops it; one that does not exit is then asked to terminate, by SIGTERM on Unix, and ended by force after a wait.",
        // `design@protocol@stateless-backends`
        "**Keep no state between requests.** Each request carries what you need to answer it: the study, the run's directory, the handles. You may keep a cache, but never need it: any process of your backend, started at any time, must answer any request. ventus restarts a backend that failed, runs several processes of one backend for parallel work, and resumes a campaign with new processes.",
        // `design@protocol@stable-study-identity`
        "**A study's identity is stable.** The `id` of a study names the same study from one campaign to the next: its history and its approvals are kept under it. Never derive it from anything that changes between campaigns.",
        // `design@protocol@heavy-work-as-tasks`
        "**Work that takes time is a task.** A project backend answers only questions that are cheap to answer. A study's preparation, its runs and any other long work, an archive for instance, are tasks it describes, which an executor runs, so that the scheduler places them and a stop reaches them.",
        // `design@protocol@handle-read-by-any-process`
        "**A handle is readable by any process.** Any process of an executor backend reads a task's state from its handle, exit status included, without being the process that started it and without being the task's parent: a local executor's handle names, for instance, a file where a wrapper writes the task's exit status. A task whose exit status is lost is `undetermined`, never `ended` with 0.",
        // #transport-framing of `milestone@plans@backend-protocol`, harvested by the graph-engine item
        "**A task never inherits the executor's standard input or standard output**, which carry the protocol: its standard output and standard error go to the files its description names.",
        // `design@protocol@not-produced-declared`
        "**`project/artifacts` is asked after a failed task too.** Declare every artifact the study declares; one the study did not produce has the status `not-produced` and its reason, and is never left out.",
        // `design@protocol@study-attachments`
        "**An attachment is never checked.** It is a file ventus keeps in the record and the report links. One you expected and could not find is declared with its reason, never left out.",
        // `design@ventus@builtin-comparators-only`
        "**Kinds and comparators are ventus's.** Declare each artifact of a kind ventus provides, and name, where you name one, a comparator ventus provides for that kind, with its options. With no comparator named, ventus checks that the artifact's bytes are identical to the reference's.",
        // `design@ventus@checks-selected-per-study`
        "**An option never removes an artifact.** The artifacts a study declares are part of the project's declaration for that study: no option value removes an artifact from what you declare.",
        // `design@protocol@backend-options`
        "**Options apply to the whole campaign.** ventus sends the same values in every `initialize` of a campaign, to every process; an option holds no secret. Refuse a value only for what ventus cannot check against your declaration, with -32003, naming the option and the reason.",
        // `design@protocol@project-messages`
        "**A resume compares provenance.** ventus records what `project/provenance` reports, and a resumed campaign compares what the backend reports then with the record: report every fact a study's result depends on that ventus cannot see, a program's path and its SHA-256 for instance.",
        // `design@protocol@task-description`
        "**Paths are relative to the run's directory**, which every host where a task runs sees at the same place, except the run's own path in the params and the paths of a reference, which are absolute.",
    ]
}

/// The reference document.
fn document(schema_text: &str, guard: &Guard) -> String {
    let schema: Value = serde_json::from_str(schema_text).expect("the schema is JSON");
    let defs = schema["$defs"].as_object().cloned().unwrap_or_default();
    let mut generator = SchemaGenerator::default();
    let messages = messages(&mut generator);
    let mut out = String::new();
    let mut put = |text: &str| {
        out.push_str(text);
        out.push('\n');
    };
    put("# The protocol between ventus and its backends");
    put("");
    put(&format!(
        "Generated by `{COMMAND}` from the types of the Rust package `ventus-protocol`, with the JSON Schema `protocol.schema.json` beside it. Do not edit it by hand."
    ));
    put("");
    put(&format!(
        "{GUARD_PREFIX}{}`. SHA-256 of the schema generated under that version: `{}`.",
        guard.version, guard.schema_sha256
    ));
    put("");
    put("A backend is a program that adapts ventus to a project, or to the computing resources that run its tasks. ventus starts it, in a process of its own, and speaks to it over its standard input and output. This document states everything a backend's author needs, in any language: the rules, each message with an example, the errors, and every type as plain JSON.");
    put("");
    put("## Rules");
    put("");
    for rule in rules() {
        put(&format!("- {rule}"));
    }
    put("");
    put("## How a backend answers each line");
    put("");
    put("Judge each line by the first row that matches it, in this order. An error answers with the request's `id`, or with a null `id` where the line yields none, and its `message` is the fixed phrase of its code.");
    put("");
    put("| order | the line | answer | code | `message` | `data` |");
    put("| --- | --- | --- | --- | --- | --- |");
    for (index, row) in rows().iter().enumerate() {
        let (code, message) = match row.code {
            Some(code) => (code.code().to_string(), format!("`{}`", code.message())),
            None => ("-".to_owned(), "-".to_owned()),
        };
        let data = if row.data.is_empty() {
            "none"
        } else {
            row.data
        };
        put(&format!(
            "| {} | {} | {} | {} | {} | {} |",
            index + 1,
            row.line,
            row.answer,
            code,
            message,
            data
        ));
    }
    put("");
    put("## Messages");
    put("");
    put("Each example below is a value of the message's type as ventus writes it, and reads back as the same value. The params are the member `params` of the request, and the result the member `result` of the answer.");
    for message in &messages {
        put("");
        let role = match message.role {
            None => "every backend".to_owned(),
            Some(role) => format!("the role `{}`", role_name(role)),
        };
        put(&format!("### `{}`, served by {role}", message.method));
        put("");
        put(message.summary);
        put("");
        for (what, example) in [("params", &message.params), ("result", &message.result)] {
            put(&format!(
                "The {what}, of the type [`{}`](#{}):",
                example.type_name,
                example.type_name.to_lowercase()
            ));
            put("");
            put(&format!("<!-- example {} {what} -->", message.method));
            put("```json");
            put(&serde_json::to_string_pretty(&example.json).expect("JSON serialises"));
            put("```");
            put("");
        }
    }
    put("## Types");
    put("");
    put("Every type, as `protocol.schema.json` defines it under `$defs`. A member marked optional may be absent; where its type admits null, null reads as absent.");
    for (name, def) in &defs {
        put("");
        put(&format!("### {name}"));
        put("");
        render_type(def, &mut put);
    }
    out
}

fn role_name(role: Role) -> &'static str {
    match role {
        Role::Project => "project",
        Role::Executor => "executor",
    }
}

/// Writes a type's description and its members, as tables in plain JSON terms.
fn render_type(def: &Value, put: &mut dyn FnMut(&str)) {
    if let Some(description) = def.get("description").and_then(Value::as_str) {
        put(&one_paragraph(description));
        put("");
    }
    if def.get("properties").is_none() && def.get("oneOf").is_none() && def.get("anyOf").is_none() {
        put(&format!("A JSON value of type {}.", type_of(def)));
        put("");
        return;
    }
    shape(def, put);
}

/// Writes the members of an object schema, then its alternatives, each alternative's own
/// alternatives nested under it, as a flattened enum inside a tagged one is.
fn shape(def: &Value, put: &mut dyn FnMut(&str)) {
    let has_members = def.get("properties").is_some();
    if has_members {
        members(def, put);
    }
    if let Some(extra) = def.get("additionalProperties").filter(|v| v.is_object()) {
        put(&format!(
            "Any other member, under any name, is of type {}.",
            type_of(extra)
        ));
        put("");
    }
    for key in ["oneOf", "anyOf"] {
        let Some(alternatives) = def.get(key).and_then(Value::as_array) else {
            continue;
        };
        put(if has_members {
            "Beside those members, the object holds the members of exactly one of these:"
        } else {
            "Exactly one of these:"
        });
        put("");
        for alternative in alternatives {
            let description = alternative
                .get("description")
                .and_then(Value::as_str)
                .map(one_paragraph)
                .unwrap_or_default();
            if alternative.get("properties").is_some() || alternative.get("anyOf").is_some() {
                put(&format!("- {description}"));
                put("");
                let mut indented = |line: &str| {
                    if line.is_empty() {
                        put("");
                    } else {
                        put(&format!("  {line}"));
                    }
                };
                shape(alternative, &mut indented);
            } else {
                put(&format!("- {}: {description}", type_of(alternative)));
            }
        }
        put("");
    }
}

/// Writes the table of an object schema's members.
fn members(def: &Value, put: &mut dyn FnMut(&str)) {
    let required: Vec<&str> = def
        .get("required")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    put("An object with these members:");
    put("");
    put("| member | JSON type | required | meaning |");
    put("| --- | --- | --- | --- |");
    for (name, property) in def["properties"].as_object().into_iter().flatten() {
        let description = property
            .get("description")
            .and_then(Value::as_str)
            .map(one_paragraph)
            .unwrap_or_default();
        let mut meaning = description;
        if let Some(default) = property.get("default") {
            let _ = write!(meaning, " Absent: `{default}`.");
        }
        put(&format!(
            "| `{name}` | {} | {} | {} |",
            type_of(property),
            if required.contains(&name.as_str()) {
                "yes"
            } else {
                "no, optional"
            },
            meaning.trim()
        ));
    }
    put("");
}

/// A schema's JSON type, in plain words.
fn type_of(schema: &Value) -> String {
    if let Some(constant) = schema.get("const") {
        return format!("the string `{constant}`");
    }
    if let Some(reference) = schema.get("$ref").and_then(Value::as_str) {
        let name = reference.rsplit('/').next().unwrap_or(reference);
        return format!("[`{name}`](#{})", name.to_lowercase());
    }
    if let Some(alternatives) = schema.get("anyOf").and_then(Value::as_array) {
        return alternatives
            .iter()
            .map(type_of)
            .collect::<Vec<_>>()
            .join(" or ");
    }
    match schema.get("type") {
        Some(Value::String(kind)) => match kind.as_str() {
            "array" => format!(
                "array of {}",
                schema
                    .get("items")
                    .map_or_else(|| "any JSON value".to_owned(), type_of)
            ),
            "object" => match schema.get("additionalProperties") {
                Some(values @ Value::Object(_)) => {
                    format!("object, each member {}", type_of(values))
                }
                _ => "object".to_owned(),
            },
            "integer" => {
                if schema.get("minimum") == Some(&json!(0)) {
                    "non-negative integer".to_owned()
                } else {
                    "integer".to_owned()
                }
            }
            other => other.to_owned(),
        },
        Some(Value::Array(kinds)) => kinds
            .iter()
            .filter_map(Value::as_str)
            .map(|kind| type_of(&json!({ "type": kind })))
            .collect::<Vec<_>>()
            .join(" or "),
        _ => "any JSON value".to_owned(),
    }
}

/// A doc comment's text as one paragraph per blank line, its wrapped lines joined.
fn one_paragraph(text: &str) -> String {
    text.split("\n\n")
        .map(|paragraph| paragraph.split('\n').collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>()
        .join(" ")
}
