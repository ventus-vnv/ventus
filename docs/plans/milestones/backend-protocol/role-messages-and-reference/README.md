# Slice 4 of the backend protocol: role messages and the reference

The spec of slice 4 of `milestone@plans@backend-protocol`. Read the milestone document whole
before this spec, as `skill@knowledge-architect-planning@working-a-slice` says. The threads,
arguments and decided design it cites are items and sections of the milestone document. This spec
is harvested when its slice lands: its directory moves under the milestone's harvested/
directory, frozen there, and leaves with the milestone. The threads of its design audit are in
[its deliberation](deliberation.md), and the audit's fit lines in
[the design audit's search](search/design-audit-1.txt).

The second design discussion of the milestone revised this spec: it drafts the messages of the two
roles that slice 3, `spec@backend-protocol@one-role-per-process`, leaves, and no message of a
comparator (`thread@backend-protocol@builtin-comparators-only`); the reversals that discussion
decided are slice 3's harvest, not this slice's.

## Builds

- **The types of every message of the two roles**, as drafts, in the protocol crate, per the
  milestone document's "Decided design". A backend process holds one role
  (`thread@backend-protocol@roles-per-program`), and serves the messages of that role alone:
  - project (`thread@backend-protocol@project-messages`,
    `thread@backend-protocol@study-selection`, `thread@backend-protocol@reference-supply`,
    `thread@backend-protocol@study-attachments`, `thread@backend-protocol@artifacts-after-failure`):
    `project/studies` with stable identities, labels and skip reasons; `project/prepare`;
    `project/tasks`; `project/artifacts`, with each declared artifact or its status "not produced"
    and its reason, and the attachments, each a run-relative path or an error saying why it was not
    produced; `project/provenance`; the optional `project/reference`, with the reference side's
    project version;
  - executor (`thread@backend-protocol@executor-messages`): capacities with the oversubscribable
    flag and a polling interval in `initialize`; `executor/start` returning an opaque handle;
    `executor/status`, `executor/kill` and `executor/wait` on lists of handles; the named states;
  - the task description (`thread@backend-protocol@task-description`,
    `thread@backend-protocol@parallel-launch`): argv, added environment, run-relative directory,
    stdout and stderr files, walltime, resources with `cores`, `processes` and cores per process;
  - the options of the project and executor roles
    (`thread@backend-protocol@backend-options`): the declarations of the options of the
    process's one role in the reply of `initialize`, a list with no key of role; their values in
    its request; and the refusal of a value by the
    backend, the error -32003 with `option` and `reason`, row 10 of the milestone document's first
    mapping table, which the serving loop gains here: `initialize` of slice 1's `Backend` returns
    the reply's content or that refusal;
  - the executor capacities, also in the reply of `initialize`;
  - warnings in answers (`thread@backend-protocol@backend-diagnostics`).
- **The schema and the reference document**, generated from those types and committed:
  `path@protocol@reference/protocol.schema.json` and
  `path@protocol@reference/protocol.md` (`thread@backend-protocol@protocol-source`). The
  reference states each message's meaning as decided, including the rules no type can carry:
  statelessness; stable study identities; a handle readable by any instance, exit status included;
  no task inherits the executor's stdin or stdout; a resume compares the provenance the backend
  reports; `project/artifacts` is asked after a failed task too; an attachment is never checked;
  an artifact is declared of a kind ventus provides, with a comparator of ventus where it names one;
  a backend process holds one role and serves that role's messages; the one-line framing and the
  first mapping table, with its order and its fixed messages; the stop a backend must obey.
- **The guard on the protocol version.** The committed reference holds `PROTOCOL_VERSION` beside a
  hash of the generated schema, and a test fails when the schema's hash changed and the version did
  not, naming the rule of the milestone document's "Version exchange". The slice chooses the hash
  function and names its dependency, if any. This slice changes the shape of messages, so it moves
  the version again, from the value slice 3 chose, as that rule asks.
- **A command of xtask**, `cargo x protocol-reference`, a subcommand in `path@xtask@src/main.rs`,
  that regenerates both files (`design@ventus@mechanical-tasks-as-commands`). `xtask` does not
  depend on the protocol crate: the command runs the generator through cargo, either as a test of
  the protocol crate that rewrites the committed files when an environment variable is set, or as a
  binary of the crate run by `cargo run -p ventus-protocol`. The slice chooses one and states it in
  the command's doc comment. `path@xtask@README.md` lists the command beside the others; the command
  is no member of `design@ventus@maintenance-crate`, whose argument is the pin of the checker.
- **The lock file**: the change of `path@ventus@Cargo.lock` that the slice's dependencies make, such
  as the JSON Schema generator, committed with them.
- **A test of the protocol crate** that fails when the committed files differ from what the types
  generate, naming the command that repairs them. It runs in the gate `test` of `cargo x gates`, so
  the check needs no new gate (`design@xtask@one-gates-verdict`).

The behaviour of these messages is built by later items, as the milestone document's third mapping
table says. This slice builds types, their serialisation and their documentation only.

What the slice's design audit settled, each applied here and named in the audit's commit:

- **Where each part goes.** The project messages in `path@protocol@src/project.rs`, the executor
  messages and the capacities in `path@protocol@src/executor.rs`, the task description, which
  both roles read, in `path@protocol@src/task.rs`, the option declarations, values and refusal in
  `path@protocol@src/options.rs`, and the generator of the two files in
  `path@protocol@src/reference.rs`; the round trips, the staleness test and the guard in
  `path@protocol@tests/reference.rs`. `path@protocol@src/initialize.rs` keeps the `initialize`
  exchange and gains the members that cite those modules, and the flag of `project/reference` in
  `Capabilities`, which `design@protocol@backend-capabilities` already admits ("such as supplying a
  reference").
- **The supervision sends the option values.** `BackendCommand`, in
  `path@protocol@src/supervision.rs`, gains the values its `initialize` carries, sent to every
  instance, its restarts included; a refusal -32003 reaches the caller as
  `SupervisionErrorKind::InitializeRefused`, with its data. The function `handshake` builds the
  request, so the slice writes there; checking a value against its declaration stays the
  graph-engine item's.
- **Params are given by name, for every message.** Each request carries its params as an object,
  `{}` where the message has none. A public function of `path@protocol@src/serve.rs`,
  `decode_params`, decodes a message's params into its type for a Rust backend's `handle`, reads
  absent params as `{}`, and refuses params given by position, or any other value that is no
  object, as `HandlerError::InvalidParams`, -32602. No typed
  dispatch per role is built: the trait `Backend` keeps its one method `handle`, since dispatching a
  role's messages is behaviour, which the third mapping table gives to later items. The argument of
  `design@protocol@initialize-params-by-name` covers every message, whose array would change meaning
  with every field a later version adds; its harvest widens that head and the sentence of
  `design@protocol@points-left-open` that makes `initialize` the one exception.
- **A member beyond those a message's params declare is not judged**, for every message as for
  `initialize`: the params' types ignore it, as `design@protocol@unknown-members-not-judged` chose
  for `initialize`, a choice of the session's whose rule covers any params a backend reads; its
  harvest widens that head to name them. A member beyond those a result declares is refused, as the
  owner ruled D3 of the milestone document against its default, except in the envelope and in the
  open dictionaries whose keys are names: the function `decode_result` of the
  crate decodes a result, and refuses the first member of the input its type does not read,
  naming its path; a declared member written with the value its type writes as absent is read.
- **Durations are in seconds, as JSON numbers, each name ending in `_s`**: the earlier tool's
  convention (`TERMINATE_GRACE_S` in `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/base.py`,
  line 56, and `poll_s` in its runner, on `next` at e28f21a5). They are the task's `walltime_s`, the
  executor's `polling_interval_s` and the `timeout_s` of `executor/wait`. The walltime counts the
  task's run, not its wait in a queue, as a scheduler's walltime does; it is optional, and its
  absence means that the task asks for none: what an executor applies then, and any timeout of ventus
  on a task, stay `issue@ventus@detach-stop-resume`'s.
- **The resources are an open dictionary of non-negative integers**: `cores` required, counted per
  process; `processes`, 1 where absent; and any other name, which an executor declares among its
  capacities under the same name, as the milestone document's "The description of a task" says, and
  as the earlier tool's split spec settled it (`resource-vector`). The outcome for a name the
  executor does not declare stays `issue@ventus@scheduling-policy`'s.
- **The reference document also states** that an option value never removes an artifact from what a
  backend declares for a study, since an option a backend declares is given to a campaign, and no
  option given to a campaign removes an artifact from the checks (`design@ventus@checks-selected-per-study`).
- **The generator.** The schema is generated by the crate `schemars`, a normal dependency of the
  protocol crate, the slice's reason stated at its line of `path@protocol@Cargo.toml`. The hash is
  SHA-256 of the committed schema's bytes, by the crate `sha2`, so that `sha256sum` on the schema
  reproduces it. The command runs a test of the crate: `cargo x protocol-reference` runs
  `cargo test -p ventus-protocol --test reference` with the environment variable
  `VENTUS_PROTOCOL_REFERENCE` set to `write`, which makes the test write the files rather than
  compare them. The pair of the version and the hash in the reference document is written anew only
  when `PROTOCOL_VERSION` differs from the committed one: a schema that changed under an unchanged
  version keeps the committed pair, so that the guard of claim 4 still fails after the files are
  regenerated.
- **A step before the harvest conforms two heads the harvest touches**, which the design-record
  auditor found holding two decisions each, to `skill@knowledge-architect-decision-recording@head-shape`:
  `design@protocol@error-codes` keeps the codes and its table, and its rule that an error's data
  says why the backend refused or failed becomes a head of its own, whose nearest rival, an error
  that carries its code alone and leaves the reason to the backend's standard error, is argued in
  the step's commit, on the in-change path of `skill@knowledge-architect-design`;
  `design@protocol@one-request-at-a-time` keeps at most one request in flight, loses the clause on
  how `serve` calls the trait, which the doc comment of `serve` states, and its rule that a backend
  sends no request and no notification becomes a head of its own, with the rival the milestone
  document records, the notification `executor/ended`, defeated since DRMAA2 lets notifications
  drop events (`path@ventus@docs/grounding/drmaa2.md`), and the cost of polling that rule carries.
  Each citation of the two heads is re-pointed to the head that holds what it cites.
- **The example of `path@protocol@README.md`** changes with `Backend::initialize`, by hand, since no
  build compiles it (`issue@protocol@readme-example-not-compiled`).

## Claims

1. **Each message's JSON is the one the reference document shows.** For each message, an example
   value serialises to the JSON the reference document prints for it, and that JSON parses back to
   the same value. The examples in the document are produced from the types, so they cannot drift.
   Test: a round trip per message. Shown to fail: mutate one field's serialised name.
2. **A stale committed file fails a test.** Test: the test compares the committed schema and
   reference document with what the types generate. Shown to fail: change a field of one type
   without running the command; the test fails and names `cargo x protocol-reference`.
3. **The command regenerates exactly the committed files.** Run on a tree whose files are current,
   `cargo x protocol-reference` changes nothing (`git status` shows no change). Test: run in the
   slice's commit. Shown to fail: mutate the generator's output order.
4. **A changed schema with an unchanged version fails a test.** Test: the test of the guard compares
   the committed hash and version with the generated schema's hash and `PROTOCOL_VERSION`. Shown to
   fail: change a field of one type and regenerate the files without moving the version; the test
   fails and names the rule.
5. **The reference document states every rule listed under Builds.** Tested by reading the generated
   document against the list, rule by rule, at the slice's review; a phrase search is a lead only.
6. **The JSON of an enum is readable without Rust.** Each enum of the messages is encoded in a shape
   the reference document states in plain JSON terms, such as an object with a named tag field, so
   that an author in Python or C++ can read it (premortem cause 4). Tested by
   `acceptance@backend-protocol@a2-reference-document-alone` at slice 5, and by reading the
   document at this slice's review.

## Audit subjects

- The milestone document's "Decided design", every subsection of a message, and the third table of
  "Mapping tables".
- Adding the code -32003 touches four sites by hand: the enum `ErrorCode`, its `code` and its
  `message` in `path@protocol@src/message.rs`, and the table of `design@protocol@error-codes`; the
  compiler checks only the two matches. Found by the review before the merge of slice 1.
- `design@ventus@mechanical-tasks-as-commands` and `design@xtask@one-gates-verdict`.
- `path@xtask@src/main.rs`, where the subcommand goes, and `path@xtask@README.md`, which lists the
  commands of `xtask` and gains this one.
- `issue@ventus@checks-and-references`, `issue@ventus@run-record-and-provenance` and
  `issue@ventus@scheduling-policy`, whose items may change the messages as a first shape.
- The crates the slice chooses for generating a JSON Schema from Rust types, read for how they encode
  enums.
- The earlier tool's binding criterion `core-agnostic`, "kinds, comparators and viewers belong to
  `vnv`; a backend only declares artifacts" (`path@elsewhere@tools/vnv-pipeline/docs/design.md`,
  line 1684 on `next`), which `thread@backend-protocol@builtin-comparators-only` now agrees with:
  `project/artifacts` declares artifacts of kinds ventus provides. Found by the comparison with the
  earlier tool at slice 1's design audit.
- The reference document states that a line is split on the byte 0x0A alone (section "Readings" of
  the milestone document). A splitting function that also splits on U+0085, U+2028 or U+2029, which
  a JSON string may hold raw, as Python's `str.splitlines` does, would cut a message: an
  observation of the specification reading at slice 1's design audit, from Python's documentation,
  not measured.
- The `expect` in the method `initialize` of `Session`, in `path@protocol@src/serve.rs`, rests on
  the reply of `initialize` serialising whatever its fields hold; the option declarations and the
  executor capacities this slice adds to the reply are read against that premise, so that the `expect` stays unreachable. Found by the review of slice 1.
- Settled by D3 of the milestone document, ruled by the owner:
  `initialize-result-members`, whether a member of the reply of `initialize` beyond
  those `InitializeResult` declares is judged. This slice adds members to that reply, the option
  declarations and the executor capacities, so a reply that misspells one meets the question.
- Settled by the design audit, since no typed dispatch is built (Builds): params given by position
  are refused by `decode_params` for every message but `initialize`, as the serving loop refuses
  them for `initialize` (`design@protocol@initialize-params-by-name`): the JSON library decodes a
  structure from an array of its fields in order, so a role message would accept params by position
  unless they were refused. Found by the review of slice 1.

## Fails alone on

- A message whose JSON differs from what the reference document shows.
- A committed file that is stale while every test passes.

## Premises that expire

- Every message is a draft: the items of the milestone document's third mapping table may change
  them, under `instructions@no-compatibility`, regenerating both files in the same change. The test
  of claim 2 watches that the files follow.

## Harvest

At this slice's landing, under `skill@knowledge-architect-decision-recording`, into the design home
of the Component `protocol`, as interface decisions (test 1 of what earns a head, an interface
others consume): `thread@backend-protocol@project-messages`,
`thread@backend-protocol@reference-supply`, `thread@backend-protocol@executor-messages`,
`thread@backend-protocol@task-description`, `thread@backend-protocol@parallel-launch`,
`thread@backend-protocol@heavy-work-as-tasks`, `thread@backend-protocol@backend-options`,
`thread@backend-protocol@study-selection`, `thread@backend-protocol@backend-diagnostics`,
`thread@backend-protocol@study-attachments`, `thread@backend-protocol@artifacts-after-failure`;
and `thread@backend-protocol@protocol-source`. The head of
`thread@backend-protocol@executor-messages` cites the measurement of PSI/J's reattached jobs in its
one home, `path@ventus@docs/grounding/psij.md`. The losing alternatives of these threads go to the
Component's `rejected` home where `skill@knowledge-architect-decision-recording@losing-alternatives`
admits them. The threads of comparisons, `thread@backend-protocol@comparison-as-task`,
`thread@backend-protocol@one-sided-check`, `thread@backend-protocol@identity-in-core` and
`thread@backend-protocol@kind-campaign-options`, are no longer this slice's: the second discussion
moved their design and their harvest to the checks item. The reversal of
`thread@backend-protocol@comparator-role` and the heads it touches are slice 3's harvest.

The rival whose name this slice builds, from the milestone document's "Losing alternatives", is
judged under `skill@knowledge-architect-decision-recording@losing-alternatives` and written into the
root's `rejected` home, `register@ventus@rejected`, where it admits it, as the milestone document's
harvest says: the rival of `thread@backend-protocol@artifact-term`, "result" in the design, which
would rename `project/artifacts`, cited by `design@ventus@artifact-term`.

The heads of `protocol` that this slice's work changes, rewritten in the same change:

- `design@protocol@error-codes` gains the row of the refusal of an option value, -32003 with
  `option` and `reason`, row 10, and the row of params of `initialize` that do not decode once the
  version is compared, row 9 (`design@protocol@version-before-params`), and the rows after them are
  renumbered; its sentence on the codes
  the session chose names -32003 beside -32001 and -32004. The comments that cite a row of the table
  by its number, in `path@protocol@src/serve.rs` and `path@protocol@tests/serve.rs`, and the names
  of the tests that carry a row number from 9 on, follow the new numbering.
- When the guard on the protocol version lands, the paragraph of `design@protocol@version-exchange`
  that says no test checks that a change of shape moved the version, and the bullet of
  `path@protocol@CLAUDE.md` that says the same, are rewritten to cite the guard's test.
- The sentence of `design@protocol@only-ventus-initiates`, split from `design@protocol@one-request-at-a-time` by the conforming step, on its cost, that an executor backend is
  polled for the end of its tasks, gains that `executor/wait` answers it, citing the head this
  slice writes for `thread@backend-protocol@executor-messages`, as the milestone document's
  "Decided design", "One request at a time", says.
- When the optional capability of `project/reference` lands as a flag of the reply to `initialize`
  (`thread@backend-protocol@reference-supply`), the sentence of
  `design@protocol@backend-capabilities` that says no flag exists in this version of the protocol
  is rewritten to name it.

- With the row -32003, the sentence that names the rows whose data says why, rows 2, 11 and 12,
  names rows 2, 10, 13 and 14, wherever the conforming step above leaves it; the cost of polling,
  that a dependent task can start up to one polling interval after its dependency ends, is
  rewritten in the head that carries it after the conforming step, since `executor/wait` makes the
  delay each executor's own; and the rewrite of `design@protocol@version-exchange` that cites the
  guard keeps its limit: the guard sees what the schema shows, so a change of a message's meaning
  that the schema does not show still moves the version by hand.
- `design@protocol@initialize-params-by-name` is widened to the params of every message, which
  `decode_params` refuses when given by position, and the sentence of
  `design@protocol@points-left-open` that names the params of `initialize` as the one exception
  names the params of every message; `design@protocol@unknown-members-not-judged` is widened to the
  params of every message. Each is a member its argument or its choice covers, found by the slice's
  design audit.
- Under D3 of the milestone document, which the owner ruled against its default,
  `design@protocol@result-members-refused` records the refusal, with its two rivals in the
  `rejected` home, and `design@protocol@response-members-not-judged` keeps the envelope and the
  error object alone; `initialize-result-members` closes.

`design@ventus@maintenance-crate` is unchanged: the command `cargo x protocol-reference` rests on
`design@ventus@mechanical-tasks-as-commands`, and `path@xtask@README.md` lists it beside the
others.
