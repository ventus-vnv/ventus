# protocol

The crate `ventus-protocol`: the protocol between ventus and its backends, JSON-RPC 2.0 with one
message per line over a backend's standard input and standard output. A backend written in Rust
links it to serve the protocol, and every backend ventus ships is to be written against its
public API alone (`design@ventus@builtin-through-protocol`). It also holds the supervision of a
backend process, for ventus's core, which is not built yet.

A project that links the crate does so with no support before the first release of ventus, as the
section "Support before the first release" of `path@ventus@README.md` states. The crate is not
published to a registry: a project names the repository of ventus as its source.

```toml
[dependencies]
ventus-protocol = { git = "<the repository of ventus>" }
serde_json = "1"
```

`serde_json` is the backend's own dependency: the trait `Backend` takes and returns its `Value`.

A backend in any other language is written from the reference document,
`path@protocol@reference/protocol.md`, and the JSON Schema beside it,
`path@protocol@reference/protocol.schema.json`: both are generated from this crate's types by
`cargo x protocol-reference`, and a test fails when either differs from what the types generate.

## Writing a backend in Rust

Implement the trait `Backend` and run `serve` over standard input and standard output:

```rust
use std::io;

use serde_json::Value;
use ventus_protocol::project::{self, StudiesParams, StudiesResult};
use ventus_protocol::{
    decode_params, serve, Backend, Capabilities, HandlerError, InitializeParams,
    InitializeResult, OptionRefusal, Role,
};

struct MyBackend;

impl Backend for MyBackend {
    fn initialize(&mut self, _params: InitializeParams) -> Result<InitializeResult, OptionRefusal> {
        Ok(InitializeResult {
            name: "my-backend".to_owned(),
            version: "1.0.0".to_owned(),
            role: Role::Project,
            capabilities: Capabilities::default(),
            options: Vec::new(),
            executor: None,
        })
    }

    fn handle(&mut self, method: &str, params: Value) -> Result<Value, HandlerError> {
        match method {
            project::STUDIES => {
                let _: StudiesParams = decode_params(params)?;
                let result = StudiesResult { studies: Vec::new() };
                serde_json::to_value(result).map_err(|e| HandlerError::Internal(e.to_string()))
            }
            // answer the other methods of the one role this process holds here
            _ => Err(HandlerError::MethodNotFound),
        }
    }
}

fn main() {
    let stdin = io::stdin().lock();
    let stdout = io::stdout().lock();
    if let Err(error) = serve(stdin, stdout, &mut MyBackend) {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
```

What `serve` does for the backend:

- it refuses every request with an `id` before `initialize`, ignores every notification, and
  refuses `initialize` when its protocol version differs from the crate's `PROTOCOL_VERSION`,
  before `Backend::initialize` is called; where `Backend::initialize` refuses an option value, with
  an `OptionRefusal`, it answers the error -32003 with it as data, and stays uninitialised;
- it calls one method at a time and writes its answer before it reads the next line, so a backend
  needs no threads;
- it answers itself, with the errors of JSON-RPC 2.0, a line that is not JSON and a value that is
  no request, and refuses a batch with -32600, a departure of ventus from JSON-RPC 2.0, which
  accepts one (`design@protocol@no-batches`);
- it returns when standard input ends, which is how ventus stops a backend, and returns an error
  when an answer cannot be written.

`decode_params` decodes a request's params into the type of its message: it reads absent params as
`{}` (`design@protocol@absent-params-read-as-empty`), and refuses params that are an array, or any
other value that is not an object (`design@protocol@initialize-params-by-name`). `handle` returns
`HandlerError::MethodNotFound` for a method the backend does not serve,
`HandlerError::InvalidParams` when the params do not match the method's type, and
`HandlerError::Internal` when it fails while answering; the string of the last two is written as
the error's data, so that ventus records why.

Standard output carries the protocol's messages only. A backend writes its logs to standard error,
and never lets a library or a process it starts write to standard output.

## Supervising a backend: the core's side

ventus runs each backend process under a `Supervisor`, built from a `BackendCommand` (the
backend's name, its argv as a program and its arguments, its working directory, its log file and
the values of its options)
and a `SupervisionConfig`:

```rust
use std::time::Duration;

use ventus_protocol::{BackendCommand, SupervisionConfig, Supervisor};

fn ask(command: BackendCommand) -> Result<(), ventus_protocol::SupervisionError> {
    let mut supervisor = Supervisor::new(
        command,
        SupervisionConfig {
            start_timeout: Duration::from_secs(5),
            ..SupervisionConfig::default()
        },
    );
    let reply = supervisor.start()?;
    println!("{} {}", reply.name, reply.version);
    let answer = supervisor.request("some/method", serde_json::Map::new())?;
    println!("{answer}");
    supervisor.stop();
    Ok(())
}
```

What the supervision does:

- it spawns the backend with the environment of the calling process
  (`design@protocol@backend-environment`), its standard input and output piped for the protocol,
  and appends each line of its standard error to the log file, for every instance of the backend in
  turn, ending a last line that has no newline with one; it parses no line of the log
  (`design@protocol@logs-on-stderr`);
- `start` sends `initialize` with `PROTOCOL_VERSION` and the option values, and returns the reply of the instance last
  handshaken, which must arrive within the start timeout (`design@protocol@start-timeout`); that
  instance's end is seen at the next request. Where the backend's process is seen ended before the
  timeout, the start fails as a crash, after the lines already written are read for one second,
  even past the timeout. A refusal -32001 whose data carries the versions supported and requested
  as strings is the error `SupervisionErrorKind::VersionRefused`, with both; any other error
  answered to `initialize` is `SupervisionErrorKind::InitializeRefused`, with the error object;
- `request` starts an instance where none runs, sends one request, its params an object,
  and returns its result; it takes the supervisor exclusively, so one request at most is in flight,
  and no timeout bounds its answer. An error the backend answers is
  `SupervisionErrorKind::ErrorAnswer`, with the error object, a `data` of null kept as
  `Some(Value::Null)`; it counts nothing, and the instance runs on. An error answered with a null
  `id` is the answer to the request in flight, as JSON-RPC 2.0, section 5, has a server answer a
  request whose id it could not read;
- a line on the backend's standard output that is not the answer is
  `SupervisionErrorKind::NotAnAnswer`, with the line
  (`design@protocol@stray-line-stops-the-process`). A line written while no request was in flight is
  one too, and fails the next request before it is written, where the line has reached the
  supervision by then; a line still in the pipe when the request is written is judged after it, as a
  line of that request. The end of the backend's output or of its process, or a refused write, while
  a request is in flight, is `SupervisionErrorKind::Crashed`. Either fails the request, which is not
  sent again (`design@protocol@lost-request-not-resent`), stops the instance, and counts as a
  failure; the next request starts a new instance, until the failures
  within the window of the restart bound reach the bound: the backend is then failed, and no
  instance is started again. A start that fails, whatever its cause, leaves no process and counts as
  a failure too (`design@protocol@bounded-restart`);
- `stop`, and dropping the supervisor, end the instance by the stop sequence
  (`design@protocol@stop-sequence`): close its standard input and wait; on Unix, send SIGTERM to its
  process alone (`design@protocol@signal-the-process-alone`) and wait; then kill it. `stop` returns the step that ended it, as a `StopStep`, once
  the log holds every line the instance wrote. Where a process the backend started still holds its
  standard error open, `stop` waits at most one second for the log, and that process's later lines
  are still appended to it.

Every error is a `SupervisionError`, which carries the backend's name. The defaults of
`SupervisionConfig` are a start timeout of 60 seconds, a wait of 2 seconds after the standard input
is closed and one of 10 seconds after SIGTERM, and a restart bound of 5 failures within 180
seconds. A duration too large to add to the present instant bounds nothing: that wait has no end.
