# Slice 1 of the adaptation protocol: framing and handshake

The spec of slice 1 of `milestone@plans@adaptation-protocol`. Read the milestone document whole
before this spec, as `skill@knowledge-architect-planning@working-a-slice` says. The threads,
arguments and decided design it cites are items and sections of the milestone document. This spec
leaves when its slice lands.

## Builds

- **The Component `protocol`**, at `planned@ventus@protocol/`, created under
  `skill@knowledge-architect-component-creation@creation-procedure`: declared in
  `path@ventus@knowledge-architect.toml` under `components`, a member of the workspace in
  `path@ventus@Cargo.toml`, with the documents and register homes every Component carries,
  `planned@ventus@protocol/README.md`, `planned@ventus@protocol/CLAUDE.md`,
  `planned@ventus@protocol/docs/design.md`, `planned@ventus@protocol/docs/rejected.md`,
  `planned@ventus@protocol/docs/tripwires.md` and `planned@ventus@protocol/docs/open-issues/README.md`,
  with its generated `index.md` written by `cargo klarch check --fix`. The homes start with no entry,
  as `register@xtask@rejected` does.
- **The crate**, package `ventus-protocol`, `planned@ventus@protocol/Cargo.toml`, a library. Its
  package name takes the prefix `ventus-`, apart from the prefix of the project's own skills that
  `instructions@own-files` sets.
- **The line framing** (`thread@adaptation-protocol@transport-framing`): reading one line as one
  JSON-RPC 2.0 message, and writing one message as one line of compact JSON ended by a newline; a
  batch refused; a line that is not one JSON value reported with the line quoted.
- **The JSON-RPC envelope and the error codes** of the first table of the milestone document's
  "Mapping tables": request, response, error object, with -32001 carrying `supported` and
  `requested`.
- **The types of the `initialize` exchange** (`thread@adaptation-protocol@version-exchange`,
  `thread@adaptation-protocol@adaptation-roles`): the request with the protocol version; the reply
  with the adaptation's name, its version, its roles, its capabilities and its declared options; the
  refusal of a version. The protocol version is one constant of the crate. Roles, capabilities and
  options are declared as types here, with no role message.
- **The serving loop** (`thread@adaptation-protocol@one-request-at-a-time`,
  `thread@adaptation-protocol@builtin-through-protocol`, `thread@adaptation-protocol@protocol-crate`):
  a function of the crate's public API that takes a reader, a writer and the adaptation's handlers;
  reads one line, answers it and flushes the answer, then reads the next; refuses every request
  before a successful `initialize`; and returns when its input ends. A Rust adaptation, a built-in
  included, serves the protocol through it alone.

No role message exists at this slice: the mechanism lands empty. Its tests run in-process, over
byte streams.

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
3. **A line that is not one JSON value is reported with the line quoted.** It is answered by one
   error -32700 with a null id, whose data holds the line as received. Test: a stream holding such a
   line then a valid request; the answer's data equals the line. Shown to fail: mutate the error to
   drop its data.
4. **Nothing is accepted before `initialize`.** A request of any other method before a successful
   `initialize` is answered -32002 and never reaches a handler. Test: a stream with a request before
   `initialize`, then `initialize`, then the same request. Shown to fail: mutate the loop to skip the
   check.
5. **A version mismatch is refused with both versions.** `initialize` with a protocol version other
   than the crate's constant is answered -32001 with `supported` and `requested`, and the loop stays
   uninitialised. Test: `initialize` with another version, then a request, answered -32002. Shown to
   fail: mutate the comparison to accept a prefix match.
6. **Each other error has its code.** An unknown method is answered -32601, params of the wrong type
   -32602, a handler's failure -32603. Test: one stream per case. Shown to fail: swap two codes.
7. **One request at a time.** The loop writes and flushes the answer to a request before it reads the
   next line. Test: a reader that, when asked for line n+1, checks that the writer already holds n
   flushed answers. Shown to fail: mutate the loop to read every line before answering.
8. **The loop ends at end of input.** When its input ends, the loop returns without error, so an
   adaptation exits when ventus closes its stdin. Test: a stream that ends after `initialize`. Shown
   to fail: mutate the loop to wait for a further line.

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
- `design@ventus@maintenance-crate`, since the crate joins the workspace beside `xtask`.
- `issue@ventus@testing-architecture`, which may move the tests' fixtures.

## Fails alone on

- A message that does not survive a write and a read as one line.
- An error answered with a code other than the first mapping table's.

## Premises that expire

- The protocol version constant is the one version this slice knows. Every later change to a message
  under `instructions@no-compatibility` changes the messages and every producer and consumer in the
  tree in the same change; whether a change also moves the constant is the changing slice's to
  state. Nothing watches this beyond the review of each slice.

## Harvest

At this slice's landing, under `skill@knowledge-architect-decision-recording`:

- **The root design home**, `register@ventus@design`: the head that argues the Component
  `protocol` exists, from `thread@adaptation-protocol@protocol-crate`.
- **The design home of the Component `protocol`**: heads for
  `thread@adaptation-protocol@transport-framing`, `thread@adaptation-protocol@version-exchange`,
  `thread@adaptation-protocol@adaptation-roles` and
  `thread@adaptation-protocol@one-request-at-a-time` with the serving loop, each with its standing
  argument, and the readings of JSON-RPC 2.0 and RFC 8259 of the milestone document's "Readings".
- **The root design home or the Component `protocol`'s**, as
  `skill@knowledge-architect-decision-recording@owning-component` decides: the part of
  `thread@adaptation-protocol@builtin-through-protocol` that built-ins use the crate's public
  adaptation API only.
- Each `planned` citation of this milestone's documents whose target this slice created is converted
  to a `path` citation in the same change.
