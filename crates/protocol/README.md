# protocol

The crate `ventus-protocol`: the protocol between ventus and its backends, JSON-RPC 2.0 with one
message per line over a backend's standard input and standard output. A backend written in Rust
links it to serve the protocol, and every backend ventus ships is to be written against its
public API alone (`design@ventus@builtin-through-protocol`).

A project that links the crate does so with no support before the first release of ventus, as the
section "Support before the first release" of `path@ventus@README.md` states. The crate is not
published to a registry: a project names the repository of ventus as its source.

```toml
[dependencies]
ventus-protocol = { git = "<the repository of ventus>" }
serde_json = "1"
```

`serde_json` is the backend's own dependency: the trait `Backend` takes and returns its `Value`.

## Writing a backend in Rust

Implement the trait `Backend` and run `serve` over standard input and standard output:

```rust
use std::io;

use serde_json::Value;
use ventus_protocol::{
    serve, Backend, Capabilities, HandlerError, InitializeParams, InitializeResult, Role,
};

struct MyBackend;

impl Backend for MyBackend {
    fn initialize(&mut self, _params: InitializeParams) -> InitializeResult {
        InitializeResult {
            name: "my-backend".to_owned(),
            version: "1.0.0".to_owned(),
            roles: vec![Role::Project],
            capabilities: Capabilities::default(),
        }
    }

    fn handle(&mut self, method: &str, _params: Value) -> Result<Value, HandlerError> {
        match method {
            // answer the methods of the roles the backend holds here, from their params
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
  before `Backend::initialize` is called;
- it calls one method at a time and writes its answer before it reads the next line, so a backend
  needs no threads;
- it answers itself, with the errors of JSON-RPC 2.0, a line that is not JSON and a value that is
  no request, and refuses a batch with -32600, a departure of ventus from JSON-RPC 2.0, which
  accepts one (`design@protocol@no-batches`);
- it returns when standard input ends, which is how ventus stops a backend, and returns an error
  when an answer cannot be written.

`handle` returns `HandlerError::MethodNotFound` for a method the backend does not serve,
`HandlerError::InvalidParams` when the params do not match the method's type, and
`HandlerError::Internal` when it fails while answering; the string of the last two is written as
the error's data, so that ventus records why.

Standard output carries the protocol's messages only. A backend writes its logs to standard error,
and never lets a library or a process it starts write to standard output.
