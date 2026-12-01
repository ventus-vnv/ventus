# Slice 3 of the adaptation protocol: role messages and the reference

The spec of slice 3 of `milestone@plans@adaptation-protocol`. Read the milestone document whole
before this spec, as `skill@knowledge-architect-planning@working-a-slice` says. The threads,
arguments and decided design it cites are items and sections of the milestone document. This spec
leaves when its slice lands.

## Builds

- **The types of every message of the three roles**, as drafts, in the protocol crate, per the
  milestone document's "Decided design":
  - project (`thread@adaptation-protocol@project-messages`,
    `thread@adaptation-protocol@study-selection`, `thread@adaptation-protocol@reference-supply`):
    `project/studies` with stable identities, labels and skip reasons; `project/prepare`;
    `project/tasks`; `project/results`; `project/provenance`; the optional `project/reference`, with
    the reference side's project version;
  - executor (`thread@adaptation-protocol@executor-messages`): capacities with the oversubscribable
    flag and a polling interval in `initialize`; `executor/start` returning an opaque handle;
    `executor/status`, `executor/kill` and `executor/wait` on lists of handles; the named states;
  - kind (`thread@adaptation-protocol@kind-adaptation`,
    `thread@adaptation-protocol@comparison-as-task`): declared kinds and comparators with name,
    version and options, no default comparator and no campaign options; `kind/compare` returning a
    task description;
  - the task description (`thread@adaptation-protocol@task-description`,
    `thread@adaptation-protocol@parallel-launch`): argv, added environment, run-relative directory,
    stdout and stderr files, walltime, resources with `cores`, `processes` and cores per process;
  - the declarations of options for the project and executor roles
    (`thread@adaptation-protocol@adaptation-options`);
  - warnings in answers (`thread@adaptation-protocol@adaptation-diagnostics`).
- **The schema and the reference document**, generated from those types and committed:
  `planned@ventus@protocol/reference/protocol.schema.json` and
  `planned@ventus@protocol/reference/protocol.md` (`thread@adaptation-protocol@protocol-source`).
  The reference states each message's meaning as decided, including the rules no type can carry:
  statelessness; stable study identities; a handle readable by any instance, exit status included;
  no task inherits the executor's stdin or stdout; a resume compares the provenance the adaptation
  reports; the one-line framing and the error codes of slice 1; the stop an adaptation must obey.
- **A command of xtask**, `cargo x protocol-reference`, a subcommand in `path@xtask@src/main.rs`,
  that regenerates both files (`design@ventus@mechanical-tasks-as-commands`).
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
4. **The reference document states every rule listed under Builds.** Tested by reading the generated
   document against the list, rule by rule, at the slice's review; a phrase search is a lead only.
5. **The JSON of an enum is readable without Rust.** Each enum of the messages is encoded in a shape
   the reference document states in plain JSON terms, such as an object with a named tag field, so
   that an author in Python or C++ can read it (premortem cause 4). Tested by
   `acceptance@adaptation-protocol@a2-reference-document-alone` at slice 4, and by reading the
   document at this slice's review.

## Audit subjects

- The milestone document's "Decided design", every subsection of a message, and the third table of
  "Mapping tables".
- `design@ventus@mechanical-tasks-as-commands` and `design@xtask@one-gates-verdict`.
- `path@xtask@src/main.rs`, where the subcommand goes, and `design@ventus@maintenance-crate`, since
  xtask then depends on the protocol crate.
- `issue@ventus@checks-and-references`, `issue@ventus@run-record-and-provenance` and
  `issue@ventus@scheduling-policy`, whose items may change the messages as a first shape.
- The crates the slice chooses for generating a JSON Schema from Rust types, read for how they encode
  enums.

## Fails alone on

- A message whose JSON differs from what the reference document shows.
- A committed file that is stale while every test passes.

## Premises that expire

- Every message is a draft: the items of the milestone document's third mapping table may change
  them, under `instructions@no-compatibility`, regenerating both files in the same change. The test
  of claim 2 watches that the files follow.

## Harvest

At this slice's landing, under `skill@knowledge-architect-decision-recording`, into the design home
of the Component `protocol`, as interface decisions (test 1 of what earns a head, an interface others
consume): `thread@adaptation-protocol@project-messages`,
`thread@adaptation-protocol@reference-supply`, `thread@adaptation-protocol@executor-messages`,
`thread@adaptation-protocol@task-description`, `thread@adaptation-protocol@parallel-launch`,
`thread@adaptation-protocol@kind-adaptation`, `thread@adaptation-protocol@comparison-as-task`,
`thread@adaptation-protocol@heavy-work-as-tasks`, `thread@adaptation-protocol@adaptation-options`,
`thread@adaptation-protocol@study-selection`, `thread@adaptation-protocol@adaptation-diagnostics`;
and `thread@adaptation-protocol@protocol-source`. The losing alternatives of these threads, among
them `thread@adaptation-protocol@kind-campaign-options` and
`thread@adaptation-protocol@reuse-argument-for-kinds`, go to the Component's `rejected` home where
`skill@knowledge-architect-decision-recording@losing-alternatives` admits them.
