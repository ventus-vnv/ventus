# Slice 3 of the backend protocol: role messages and the reference

The spec of slice 3 of `milestone@plans@backend-protocol`. Read the milestone document whole
before this spec, as `skill@knowledge-architect-planning@working-a-slice` says. The threads,
arguments and decided design it cites are items and sections of the milestone document. This spec
is harvested when its slice lands: its directory moves under the milestone's harvested/
directory, frozen there, and leaves with the milestone.

## Builds

- **The types of every message of the three roles**, as drafts, in the protocol crate, per the
  milestone document's "Decided design":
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
  - comparator (`thread@backend-protocol@comparator-role`,
    `thread@backend-protocol@comparison-as-task`, `thread@backend-protocol@one-sided-check`):
    declared comparators, each under a kind name, with name, version, options and whether it needs a
    reference side, no default comparator and no campaign options; `comparator/compare` taking the
    campaign side and the reference side, either one absent, and an output directory, and returning
    a task description;
  - the task description (`thread@backend-protocol@task-description`,
    `thread@backend-protocol@parallel-launch`): argv, added environment, run-relative directory,
    stdout and stderr files, walltime, resources with `cores`, `processes` and cores per process;
  - the options of the project and executor roles
    (`thread@backend-protocol@backend-options`): their declarations in the reply of
    `initialize`, keyed by role; their values in its request; and the refusal of a value by the
    backend, the error -32003 with `option` and `reason`, row 9 of the milestone document's first
    mapping table, which the serving loop gains here: `initialize` of slice 1's `Backend` returns
    the reply's content or that refusal;
  - the executor capacities and the comparator declarations, also in the reply of `initialize`;
  - warnings in answers (`thread@backend-protocol@backend-diagnostics`).
- **The schema and the reference document**, generated from those types and committed:
  `planned@protocol@reference/protocol.schema.json` and
  `planned@protocol@reference/protocol.md` (`thread@backend-protocol@protocol-source`). The
  reference states each message's meaning as decided, including the rules no type can carry:
  statelessness; stable study identities; a handle readable by any instance, exit status included;
  no task inherits the executor's stdin or stdout; a resume compares the provenance the backend
  reports; `project/artifacts` is asked after a failed task too; an attachment is never checked;
  every comparator accepts an absent side and still writes its display; a comparison depends only on
  its comparator, its version and the options declared for the artifact, and a comparator backend
  takes no setting that can loosen it from anywhere else, its environment and its own files
  included; a fact a comparison depends on and the comparator cannot choose, an external tool's
  version for instance, is reported in the comparison's result file; the one-line framing and the
  first mapping table, with its order and its fixed messages; the stop a backend must obey.
- **The guard on the protocol version.** The committed reference holds `PROTOCOL_VERSION` beside a
  hash of the generated schema, and a test fails when the schema's hash changed and the version did
  not, naming the rule of the milestone document's "Version exchange". The slice chooses the hash
  function and names its dependency, if any. This slice changes the shape of messages, so it moves
  the version, as that rule asks.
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
   `acceptance@backend-protocol@a2-reference-document-alone` at slice 4, and by reading the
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
  line 1684 on `next`), which `thread@backend-protocol@comparator-role` departs from: the head this
  slice's harvest writes for that thread names it as a rival, with the owner's ground of round 2
  that a project ships comparisons for its own formats. Found by the comparison with the earlier
  tool at slice 1's design audit.
- The reference document states that a line is split on the byte 0x0A alone (section "Readings" of
  the milestone document). A splitting function that also splits on U+0085, U+2028 or U+2029, which
  a JSON string may hold raw, as Python's `str.splitlines` does, would cut a message: an
  observation of the specification reading at slice 1's design audit, from Python's documentation,
  not measured.
- The `expect` in the method `initialize` of `Session`, in `path@protocol@src/serve.rs`, rests on
  the reply of `initialize` serialising whatever its fields hold; the option declarations, the
  executor capacities and the comparator declarations this slice adds to the reply are read against
  that premise, so that the `expect` stays unreachable. Found by the review of slice 1.
- The typed dispatch per role refuses params given by position, as the serving loop does for
  `initialize` (`design@protocol@initialize-params-by-name`): the JSON library decodes a structure
  from an array of its fields in order, so a role message accepts params by position unless its
  dispatch refuses them. Found by the review of slice 1.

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
`thread@backend-protocol@comparator-role`, `thread@backend-protocol@comparison-as-task`,
`thread@backend-protocol@heavy-work-as-tasks`, `thread@backend-protocol@backend-options`,
`thread@backend-protocol@study-selection`, `thread@backend-protocol@backend-diagnostics`,
`thread@backend-protocol@study-attachments`, `thread@backend-protocol@artifacts-after-failure`,
`thread@backend-protocol@one-sided-check`; and `thread@backend-protocol@protocol-source`. The head
of `thread@backend-protocol@comparator-role` records, as a premise attributed to the owner, the
owner's expectation that a project's own kinds of artifacts and comparisons are not very hard to
support if they are planned for early on; the rule that a comparison depends only on its comparator,
its version and the options declared for the artifact; and that a kind has no default comparator,
the part of `thread@backend-protocol@identity-in-core` this slice builds, since the declaration
types carry none. The head of `thread@backend-protocol@executor-messages` cites the measurement of
PSI/J's reattached jobs in its one home, `path@ventus@docs/grounding/psij.md`. The losing
alternatives of these threads, among them `thread@backend-protocol@kind-campaign-options` and
`thread@backend-protocol@reuse-argument-for-kinds`, go to the Component's `rejected` home where
`skill@knowledge-architect-decision-recording@losing-alternatives` admits them.

The rivals whose names this slice builds, from the milestone document's "Losing alternatives",
are judged under `skill@knowledge-architect-decision-recording@losing-alternatives` and written
into the root's `rejected` home, `register@ventus@rejected`, where it admits them, as the milestone
document's harvest says: the rivals of `thread@backend-protocol@backend-term` for the name of the
comparator role, "kind backend", "artifact backend" and "artifact provider", each cited by
`design@ventus@comparator-backend-term`; and the rival of `thread@backend-protocol@artifact-term`,
"result" in the design, which would rename `project/artifacts`, cited by
`design@ventus@artifact-term`.

The heads of `protocol` that this slice's work changes, rewritten in the same change:

- `design@protocol@error-codes` gains the row of the refusal of an option value, -32003 with
  `option` and `reason`, after row 8, and the rows after it are renumbered; its sentence on the codes
  the session chose names -32003 beside -32001 and -32004. The comments that cite a row of the table
  by its number, in `path@protocol@src/serve.rs` and `path@protocol@tests/serve.rs`, and the names
  of the tests that carry a row number from 9 on, follow the new numbering.
- When the guard on the protocol version lands, the paragraph of `design@protocol@version-exchange`
  that says no test checks that a change of shape moved the version, and the bullet of
  `path@protocol@CLAUDE.md` that says the same, are rewritten to cite the guard's test.
- When `thread@backend-protocol@comparison-as-task` is harvested,
  `design@ventus@builtin-through-protocol` gains the mitigation of its cost that the milestone
  document's "Decided design" gives: a built-in kind's comparison is a task anyway, so it gets a
  process of its own either way.
- The sentence of `design@protocol@one-request-at-a-time` on its cost, that an executor backend is
  polled for the end of its tasks, gains that `executor/wait` answers it, citing the head this
  slice writes for `thread@backend-protocol@executor-messages`, as the milestone document's
  "Decided design", "One request at a time", says.
- When the optional capability of `project/reference` lands as a flag of the reply to `initialize`
  (`thread@backend-protocol@reference-supply`), the sentence of
  `design@protocol@backend-capabilities` that says no flag exists in this version of the protocol
  is rewritten to name it.

`design@ventus@maintenance-crate` is unchanged: the command `cargo x protocol-reference` rests on
`design@ventus@mechanical-tasks-as-commands`, and `path@xtask@README.md` lists it beside the
others.
