# Slice 1 of the backend protocol: framing and handshake

The spec of slice 1 of `milestone@plans@backend-protocol`. Read the milestone document whole
before this spec, as `skill@knowledge-architect-planning@working-a-slice` says. The threads,
arguments and decided design it cites are items and sections of the milestone document. This spec
leaves when its slice lands.

## Builds

- **The Component `protocol`**, at `planned@ventus@crates/protocol/`, created under
  `skill@knowledge-architect-component-creation@creation-procedure`: declared in
  `path@ventus@knowledge-architect.toml` under `components`, a member of the workspace in
  `path@ventus@Cargo.toml`, with the documents and register homes every Component carries,
  `planned@ventus@crates/protocol/README.md`, `planned@ventus@crates/protocol/CLAUDE.md`,
  `planned@ventus@crates/protocol/docs/design.md`, `planned@ventus@crates/protocol/docs/rejected.md`,
  `planned@ventus@crates/protocol/docs/tripwires.md` and `planned@ventus@crates/protocol/docs/open-issues/README.md`,
  with its generated `index.md` written by `cargo klarch check --fix`. The homes start with no entry,
  as `register@xtask@rejected` does. The Component's README says that a backend links the crate with
  no support before the first release by a pointer to the section "Support before the first release"
  of `path@ventus@README.md`, never by a restatement of it: that section is one of the three texts
  `issue@ventus@first-release-ends-no-compatibility` names for the release to remove or replace, and
  a restatement would be a fourth.
- **The crate**, package `ventus-protocol`, `planned@ventus@crates/protocol/Cargo.toml`, a library. Its
  package name takes the prefix `ventus-`, chosen here for the project's packages;
  `instructions@own-files` sets the same word as the prefix of the project's own skills, agents and
  saved workflows. Its library root, `planned@ventus@crates/protocol/src/lib.rs`, reads
  `const _: Option<&str> = option_env!("VENTUS_CHECKOUT");`, which
  `skill@knowledge-architect-setup@rust-project` requires of every library root of the workspace,
  `path@ventus@.cargo/config.toml` setting the variable. The slice commits the change of
  `path@ventus@Cargo.lock` that its dependencies make. `planned@ventus@crates/protocol/Cargo.toml` sets
  `publish = false`, as `path@xtask@Cargo.toml` does: a publication to a registry cannot be undone,
  so it waits for the owner's word, and a project that links the crate before then names the
  repository as its source.
- **The line framing** (`thread@backend-protocol@transport-framing`): reading one line as one
  JSON-RPC 2.0 message, and writing one message as one line of compact JSON ended by a newline; the
  judgement of each line read, in the order of the first table of the milestone document's "Mapping
  tables", every row but row 9, which is slice 3's.
- **The JSON-RPC envelope and the error codes** of that table: request, response, error object, each
  error with the table's fixed `message`, -32001 carrying `supported` and `requested`.
- **The types of the `initialize` exchange** (`thread@backend-protocol@version-exchange`,
  `thread@backend-protocol@backend-roles`): the request with the protocol version; the reply
  with the backend's name, its version, its roles and its capabilities, an object of named flags,
  a flag absent meaning unsupported, empty at this slice; the refusal of a version. The protocol
  version is the string constant `PROTOCOL_VERSION`, "0.1" at this slice. The option declarations,
  keyed by role, in the reply, and the option values, in the request, are slice 3's, with the refusal
  of an option, -32003; so are the executor capacities and the comparator declarations.
- **The serving loop** (`thread@backend-protocol@one-request-at-a-time`,
  `thread@backend-protocol@builtin-through-protocol`, `thread@backend-protocol@protocol-crate`):
  a function of the crate's public API, `serve`, that takes a reader, a writer and the backend's
  handler; reads one line, answers it as the first mapping table says and flushes the answer, then
  reads the next; and returns when its input ends, or with an error when a write fails. A Rust
  backend, a built-in included, serves the protocol through it alone.

**The shape of the public API**, an illustration of shape, not code to copy: the slice's audit may
adjust the names and the signatures, and states what it changed. The names and their files are listed
under "New names, in one place" of the milestone document.

```rust
// the library root (New names)
pub const PROTOCOL_VERSION: &str = "0.1";

// the module of the serving loop (New names)
pub trait Backend {
    /// Called only once the loop has checked the protocol version (rows 7 and 8).
    /// Returns the reply's content; slice 3 adds the refusal of an option (row 9).
    fn initialize(&mut self, params: InitializeParams) -> InitializeResult;
    /// Every other request, after a successful `initialize` (rows 11 to 14).
    fn handle(&mut self, method: &str, params: serde_json::Value)
        -> Result<serde_json::Value, HandlerError>;
}

pub enum HandlerError {
    MethodNotFound,        // -32601
    InvalidParams(String), // -32602
    Internal(String),      // -32603
}

pub fn serve(reader: impl BufRead, writer: impl Write, handler: &mut impl Backend)
    -> Result<(), ServeError>;
```

The string that `InvalidParams` and `Internal` carry is the data of the error the loop answers,
rows 12 and 13 of the first mapping table; the `message` stays the table's fixed phrase.

Slice 3 adds, on top of `handle`, a typed dispatch per role, whose names it chooses.

No role message exists at this slice: the mechanism lands empty. Its tests run in-process, over
byte streams, with a test-only `Backend` whose methods exist only in the tests.

## Claims

Each claim's test is written first and shown to fail against a wrong implementation with
`cargo x mutate`, as `skill@knowledge-architect-development` says.

1. **A message written is one line, and reads back equal.** A response whose strings hold a newline,
   a tab and other control characters is written as one line with no raw control character, ended
   by one newline, and reads back as the same message. Test: a round trip over such messages. Shown
   to fail: mutate the writer to pretty-print, or to omit the final newline.
2. **A batch is refused.** A line holding a JSON array is answered by one error -32600 with a null
   id, and the loop goes on to the next line. Test: a stream holding a batch then a valid request.
   Shown to fail: mutate the loop to dispatch the array's first element.
3. **A line that is not one JSON value is reported with the line.** It is answered by one error
   -32700 with a null id, whose data holds the line without its ending, decoded with U+FFFD
   replacing each invalid UTF-8 sequence. Test: a stream holding a line of text, then a line that is
   not valid UTF-8, then a valid request; each answer's data equals its line so decoded. Shown to
   fail: mutate the error to drop its data, or to keep the newline.
4. **Nothing is accepted before `initialize`.** A request of any other method before a successful
   `initialize` is answered -32002 and never reaches a handler. Test: a stream with a request before
   `initialize`, then `initialize`, then the same request. Shown to fail: mutate the loop to skip the
   check.
5. **A version mismatch is refused with both versions.** `initialize` with a protocol version other
   than the crate's constant is answered -32001 with `supported` and `requested`, and the loop stays
   uninitialised. Test: `initialize` with another version, then a request, answered -32002. Shown to
   fail: mutate the comparison to accept a prefix match.
6. **Each other row of the table has its answer, in the table's order.** An empty line and a
   notification get no answer; a line ended by CRLF is read as the same message as with LF; a
   response object gets -32600; a second `initialize` gets -32004; an `initialize` whose params do
   not decode gets -32602, even when its version also differs; after `initialize`, an unknown method
   gets -32601, params of the wrong type -32602 and a handler's failure -32603, through a test-only
   method of the test's `Backend` whose params are typed and which fails on demand, each carrying
   the handler's string as its data. A line of spaces only gets -32700, and so does a line that
   begins with a byte order mark; a request whose `id` is null is answered, not ignored; a value
   that is no request envelope, such as one whose `jsonrpc` is not "2.0", one with no `jsonrpc`, or
   one whose `params` is null, gets -32600; a handler's result of null is written as `"result":null`;
   a last line with no newline before the end of the input is answered. Each error carries the
   table's `message`. Test: one stream per row. Shown to fail: swap two codes, judge the version
   before the params, read a `params` of null as absent, or leave out a null `result`.
7. **One request at a time.** The loop writes and flushes the answer to a request before it reads the
   next line. Test: a reader that, when asked for line n+1, checks that the writer already holds n
   flushed answers. Shown to fail: mutate the loop to read every line before answering.
8. **The loop ends at end of input.** When its input ends, the loop returns without error, so a
   backend exits when ventus closes its stdin. Test: a stream that ends after `initialize`. Shown
   to fail: mutate the loop to wait for a further line.
9. **A failed write ends the loop with an error.** Test: a writer that fails on its first write; the
   loop returns an error and reads no further line. Shown to fail: mutate the loop to ignore the
   write's result.

## Audit subjects

- The milestone document's sections "Decided design", subsections "Transport and framing", "Version
  exchange", "Roles", "One request at a time", "The protocol crate and its Component" and "Built-ins
  through the protocol"; the first table of "Mapping tables"; "Readings".
- JSON-RPC 2.0, https://www.jsonrpc.org/specification, read whole: the request, the response, the
  error object and the reserved codes.
- RFC 8259, section 7.
- `skill@knowledge-architect-component-creation@creation-procedure`,
  `skill@knowledge-architect-component-creation@component-naming` and
  `skill@knowledge-architect-setup@components-and-locations`.
- `design@ventus@maintenance-crate`, since the crate joins the workspace beside `xtask`; and, since
  the Component `protocol` does not exist before this slice, the homes of the root and of `xtask`:
  `path@ventus@CLAUDE.md`, `register@ventus@design`, `register@ventus@rejected`,
  `path@xtask@CLAUDE.md`, `register@xtask@design` and `register@xtask@rejected`.
- `skill@knowledge-architect-setup@rust-project`, for the tie of the library root to its checkout.
- The earlier tool, as `instructions@earlier-tool` says: the method list of its `Backend` protocol,
  `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/base.py`, and what it does on
  framing and on the handshake.
- `issue@ventus@testing-architecture`, which may move the tests' fixtures.

## Fails alone on

- A message that does not survive a write and a read as one line.
- An error answered with a code other than the first mapping table's.

## Premises that expire

- The protocol version constant is the one version this slice knows. Every change to the shape of a
  message moves it in the same change, as the milestone document's "Version exchange" states. Until
  slice 3 adds the test that fails when the schema changed and the version did not, the rule is
  applied by hand, and the review of each slice watches it.

## Harvest

At this slice's landing, under `skill@knowledge-architect-decision-recording`:

- **The root design home**, `register@ventus@design`: the head that argues the Component
  `protocol` exists, from `thread@backend-protocol@protocol-crate`.
- **The design home of the Component `protocol`**: heads for
  `thread@backend-protocol@transport-framing`, `thread@backend-protocol@version-exchange`,
  `thread@backend-protocol@backend-roles` and
  `thread@backend-protocol@one-request-at-a-time` with the serving loop, each with its standing
  argument, and the readings of JSON-RPC 2.0 and RFC 8259 of the milestone document's "Readings".
  The head of `thread@backend-protocol@version-exchange` cites the measurement of go-plugin's
  refusal in its one home, `path@ventus@docs/grounding/go-plugin.md`.
- **The root design home**: the part of `thread@backend-protocol@builtin-through-protocol` that
  built-ins use the crate's public backend API only, a rule on how other Components depend on
  `protocol`.
- **The losing alternatives of these threads**, from the milestone document's "Losing
  alternatives", judged under `skill@knowledge-architect-decision-recording@losing-alternatives`
  and written into the `rejected` home of the Component that holds the citing head, with the heads
  that cite them, in the same change.
- **The rivals of `thread@backend-protocol@backend-term` whose names this slice builds**,
  "adaptation", "adapter" and "plugin", which would rename the trait `Backend` and the roles, from
  the milestone document's "Losing alternatives", judged under
  `skill@knowledge-architect-decision-recording@losing-alternatives` and written into the root's
  `rejected` home, `register@ventus@rejected`, each cited by `design@ventus@backend-term`, in the
  same change, as the milestone document's harvest says.
- In the commit that declares the Component `protocol`, every `planned` citation of this milestone's
  documents whose target lies under `protocol/` changes, since a reference names the deepest anchor
  that holds its target: one whose target this slice created becomes a `path` citation under the
  anchor `protocol`, and one whose target a later slice creates is anchored at `protocol` as a
  `planned` citation. `cargo klarch check` names each of them, as a citation of a path that now
  exists or one that reaches inside the anchor `protocol`.
