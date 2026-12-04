# The protocol between ventus and its backends: framing, handshake, supervision, one role per process, role messages and an independent test backend

## Status and audience

This milestone document plans the first work on the protocol between ventus and the programs, each
run in a process of its own, that adapt it: a project, and the computing resources that run its
tasks. It also records the whole design of that protocol as two design discussions decided it,
including the parts whose behaviour later items build. It is written for a session that witnessed
neither discussion. Its Threads and its Arguments are in [deliberation](deliberation.md), beside
it. The record search of the second discussion is in
[the second discussion's search](search/discussion-1.txt), and that discussion's transcript in
[its transcript](transcripts/1.txt): both take the number 1, since the first discussion committed
neither file.

- It leaves the repository, its directory whole, in a commit of its own, once its last slice has
  landed and its own harvest row is carried out, per
  `skill@knowledge-architect-planning@plan-document-leaves`. The spec of each slice is harvested
  when its slice lands: its directory moves under this milestone's harvested/ directory, frozen
  there, and leaves with this document.
- Where this document, or the spec of one of its slices, and a design home disagree on a point that
  "What is already decided" does not list as reversed or rewritten, the design home wins, and the
  disagreement is a defect of this document.
- Every name it uses is defined in it, under Names or under New names, or exists in the tree.
- Where the owner's word is awaited, `skill@knowledge-architect-planning@working-a-slice` says what
  waits. D1 was ruled in round 20, and D2 after the review before the merge of the second
  discussion's revision, and D3 against its default at slice 4 (section "Defaults awaiting the
  owner"). Two questions await the
  owner's word, Q1 and Q2 of `issue@ventus@checks-and-references`, and no work of this milestone
  rests on them. The wording of the goals that the fourth record search graded `conflicts` was put
  to the owner as Q3, ruled in rounds 15 and 16 under `skill@knowledge-architect-goal-setting`, and
  written by the commit "Reword the goals to name the checked results among a study's results"
  (section "What is already decided").

It was assembled from one session's transcript, by an extraction of that transcript. The discussion
begins at the owner's message "Start the design discussion for adaptation-protocol". Find the
session by that message, never by a session identifier. It converged at the owner's word on the
last checkpoint table, "agreed on this table". Thirteen later messages of the owner, rounds 8 to 20
below, came after this document was written. They are recorded from the owner's words, quoted
verbatim, and from the session's answers as the session reported them, not from the transcript.

**The discussion said "adaptation" for a program that ventus talks to, and named the third role
`kind`; this document says "backend", and named the roles the project backend, the executor backend
and the comparator backend**, on the owner's word of round 9 (`thread@backend-protocol@backend-term`);
the second discussion removed the third.
Quotations of the discussion keep its words and its slugs. Each slug renamed with the term, the old
one as the discussion wrote it and the new one as this document defines it:

| the discussion's slug | this document's slug |
| --- | --- |
| `adaptation-protocol`, this milestone | `milestone@plans@backend-protocol` |
| `adaptation-supervision`, slice 2 | `spec@backend-protocol@backend-supervision` |
| `python-test-adaptation`, slice 5 | `spec@backend-protocol@independent-test-backend` |
| `adaptation-roles` | `thread@backend-protocol@backend-roles` |
| `adaptation-lifecycle` | `thread@backend-protocol@backend-lifecycle` |
| `stateless-adaptations` | `thread@backend-protocol@stateless-backends` |
| `kind-adaptation` | `thread@backend-protocol@comparator-role` |
| `adaptation-options` | `thread@backend-protocol@backend-options` |
| `adaptation-environment` | `thread@backend-protocol@backend-environment` |
| `adaptation-diagnostics` | `thread@backend-protocol@backend-diagnostics` |

This document numbers the rounds 1 to 20, one per message of the owner: a round is an owner message
and the session's replies to it.

| round | the owner's message opens | the session's own label for its replies in the round |
| --- | --- | --- |
| 1 | "Start the design discussion for adaptation-protocol" | "round 1" |
| 2 | "Agreed on the survey." | "round 2"; "the survey's round" |
| 3 | "obviously, no project starts using ventus before release." | "round 4"; "round 5: the record search" |
| 4 | "There's one thing which I'm not sure has been decided" | "round 6"; "round 7" |
| 5 | "I think there's a few other items we did not discuss" | "round 8" |
| 6 | "agreed those four threads." | an unlabelled reply; "round 9" |
| 7 | "agreed on this table" | no reply in the discussion |
| 8 | "wait a second, why is there a test adapation in python ?" | not recorded: see above |
| 9 | "Is the term "adapter" one that someone with average background in software dev understand at a read ?" | not recorded: see above |
| 10 | "So you also changed the "artifact" term to "result" ?" | not recorded: see above |
| 11 | "agreed on these changes." | not recorded: see above |
| 12 | "everything that surfaces from the investigating agents, should also get recorded as leads" | not recorded: see above |
| 13 | "This stands until triocfd drops its vnv-pipeline, and starts using ventus" | not recorded: see above |
| 14 | "The prior art survey results should go into docs/grounding/ directory" | not recorded: see above |
| 15 | "Q3: I would go for B." | not recorded: see above |
| 16 | "I think the goals should use the backend term too." | not recorded: see above |
| 17 | "The definitions can enter the goals." | not recorded: see above |
| 18 | "yes to the las one too" | not recorded: see above |
| 19 | "default approved" | not recorded: see above |
| 20 | "D1 agreed on the term." | not recorded: see above |

The session labelled its own replies "round 1", "round 2", "the survey's round", then "round 4" to
"round 9": it counted its reply to the report of the prior-art survey as a round of its own, the
third, which it labelled "the survey's round" rather than "round 3". A quotation of the session in this document
that names a round, such as "the criteria of round 5", uses the session's label; every other
mention of a round uses the numbering of the first column.

**Rounds 10 to 18, after the term "backend".**

- **The discussion said "result" for what a project backend declares for checking; this document
  says "artifact"**, and names the message `project/artifacts`, on the owner's word of rounds 10 and
  11 (`thread@backend-protocol@artifact-term`). In the goals, since rounds 15 and 16, a result is
  any output of a study, and a checked result is one the project selects for checking: an artifact
  is a checked result as a project backend declares it. Quotations of the discussion keep their
  words, `project/results` included.
- Round 10 also reopened `thread@backend-protocol@comparator-role`, which round 11 closed again: a
  comparator backend declares comparators, each under a kind name, and a kind is implicit. Round
  11's word was first read as ruling D1, which round 20 ruled by name.
- In round 11 the owner asked whether the earlier tool had been read again for this design. The
  session answered that its grounding read only part of it, and ran the comparison with the earlier
  tool (section "Names"). Its three findings that a goal requires are the threads
  `thread@backend-protocol@study-attachments`, `thread@backend-protocol@artifacts-after-failure`
  and `thread@backend-protocol@one-sided-check`, closed `argued`.
- Rounds 12 and 13 asked for two things. An instruction that every design session reads the earlier
  tool on TrioCFD's branch `next` first: done, by the commit "Ground design work in the earlier tool
  on TrioCFD's next branch", which added `instructions@earlier-tool`. And every finding of the
  investigations of this design recorded as a lead in the open issue entry of each later item it
  bears on, under a subsection "Leads from the design of the backend protocol": done, in 16 entries
  (section "Later consequences"); the rule stands for later design work as
  `instructions@design-leads`.
- Round 14 gave the prior-art survey's findings their home: `path@ventus@docs/grounding/`, one
  file per project (`thread@backend-protocol@prior-art-survey`).
- After round 14 the session put Q3 to the owner, on the goals' vocabulary: whether the goals stay
  as they are, or change so that a result is any output and the project selects which results are
  checked. Round 15 answered it: the goals change (`argument@backend-protocol@arg-138`). In round
  16 the owner approved the session's draft of the rewording, and ruled that the goals keep
  "backend" (`argument@backend-protocol@arg-139`). The batch was worked under
  `skill@knowledge-architect-goal-setting`: the commit "Keep the record of the goal batch on
  results, checked results and backends" kept its three rounds of review and the owner's answers,
  and the commit "Reword the goals to name the checked results among a study's results" wrote it.
  The terms were design heads since the commit "Record the vocabulary of backends and artifacts
  as design heads": `design@ventus@backend-term`, `comparator-backend-term` and
  `design@ventus@artifact-term`; slice 3's harvest removed `comparator-backend-term`.
- The review of the goals before the merge found that the goals used "backend" without defining it,
  that the head's "names ... the results it expects" and the "declared results" of
  `goal@durable-record` read as two acts, and that `goal@campaign-history` reached every output
  (`argument@backend-protocol@arg-141`). The session proposed three rewordings. In round 17 the
  owner agreed that the definitions enter the goals, at the beginning of the file, outside any goal
  (`argument@backend-protocol@arg-142`), and in round 18 approved the third rewording. The goals'
  head defines a backend and says that the project declares the results it expects, and
  `goal@campaign-history` shows the history of each study's declared results.

**The second discussion: a shared service, and no comparator a project brings.** After slices 1
and 2 had landed, a second design discussion revised this milestone. It begins at the owner's
message "Hey, before going much in this project, I'd like to rediscuss its exact scope and goals"
and converged at the owner's word on its last checkpoint table, "agreed on this table". Find the
session by its opening message, never by a session identifier. This document was revised from an
extraction of that session's transcript, committed as [its transcript](transcripts/1.txt).

Its rounds are named "discussion 2, round <n>", one per message of the owner, so that they are never
read as rounds 1 to 20 of the first discussion, which this document names "round <n>" alone.

| round | the owner's message opens | what the round settled |
| --- | --- | --- |
| discussion 2, round 1 | "Hey, before going much in this project, I'd like to rediscuss its exact scope and goals" | the owner's proposal: a deployable service with users, groups and projects, and no comparator a project brings |
| discussion 2, round 2 | "I agree having an hosted-instance is not a goal of the software itself." | #hosted-instance, #ingest-sources, #project-verdict-kind, #sandboxed-comparators parked, #client-side-comparators ruled out; the milestone is revised first |
| discussion 2, round 3 | "okay, declarative-displays does seem useful" | #declarative-displays parked, #roles-per-program, the roadmap position of the server item, the goal drafting |
| discussion 2, round 4 | "A agreed on design head." | G1 to G4 of the goal review: #builtin-comparators-only is a design head, not a goal |
| discussion 2, round 5 | "agreed on all defaults here" | G5 of the goal review |
| discussion 2, round 6 | "F4.1: durable-record applies to fnished campaigns that could be reported in full only." | G6 of the goal review, and the lead of a retried upload |
| discussion 2, round 7 | "F5.1 default, F5.2 default" | G7 of the goal review |
| discussion 2, round 8 | "agreed to stop here. All items approved" | G8: the goals ruled |
| discussion 2, round 9 | "proceed to the milestone revision." | the draft of this revision and its record search |
| discussion 2, round 10 | "agreed on this table" | convergence |
| discussion 2, round 11 | "actually maybe the revision should take the shape of adding an intermediate slice before slice 3, no ?" | #role-removal-slice |

Rounds 4 to 8 worked the goals under `skill@knowledge-architect-goal-setting`. Their record is the
commits "Record the goal review of the shared service, with the goals the owner ruled", which kept
the review and the owner's answers G1 to G8, and "Carry the ruled goals into the issue entries, and
delete the goal review's record": `goal@shared-service` is new, `goal@easy-adaptation` adapts ventus
to a project and to computing resources only, and the head of `register@goal` defines a backend as
what adapts ventus to a project or to computing resources. This document cites those goals and does
not record their review again. Round 11 came after the convergence and is in no transcript: its
attribution in `thread@backend-protocol@role-removal-slice` is its whole record. Its "slice 3" is
the role-messages slice as numbered before this revision.

What the second discussion changed in this milestone, each part in the section that carries it:

- The comparator role leaves the protocol: kinds of artifacts and their comparators belong to
  ventus, and a project brings none (`thread@backend-protocol@builtin-comparators-only`). Every
  section that described the third role is rewritten; `thread@backend-protocol@comparator-role`
  is reversed, and the decisions on comparisons that outlive it become properties of ventus's
  built-in comparisons, whose design moves to the checks item (section "Decided design", "Built-in
  comparisons").
- Each backend process holds exactly one role, declared as one value
  (`thread@backend-protocol@roles-per-program`), which reverses
  `thread@backend-protocol@backend-roles`.
- A new slice 3, `spec@backend-protocol@one-role-per-process`, lands both changes in the code and
  in the design homes before the role messages are drafted
  (`thread@backend-protocol@role-removal-slice`); the role-messages slice becomes slice 4, and the
  independent test backend slice 5. Each mention of a slice in this document and in the live slice
  specs uses the new numbers; quotations of the first discussion keep theirs, and the harvested
  slice 2 is frozen.
- The other threads of the second discussion bear on later items: they are recorded in
  [deliberation](deliberation.md), with their shapes in "Decided design" where this milestone
  carries them, and as leads in the issue entries of the items they bear on (section "Later
  consequences").

## How the work is done

Each slice is worked as `skill@knowledge-architect-planning@working-a-slice` says: read it whole
before each slice. Additions this milestone's work needs:

- This milestone document merges to the main branch on its own, before slice 1 starts. Each slice
  is then one branch from the main branch, one pull request and one merge, in the order of
  "Implementation sequence", each merged before the next slice begins.
- The revision of the second discussion merges to the main branch on its own, before slice 3
  branches from it: until that merge, slice 3's spec exists only on the revision's branch. Slice 3
  is then worked on a branch of its own, as every slice is.
- At slice 1, the Component `protocol` does not exist yet, so the grounding reads the homes of the
  root and of `xtask`: their `CLAUDE.md`, their design homes and their `rejected` homes.
- Each slice that adds a dependency commits the matching change of `path@ventus@Cargo.lock` in the
  same change: the continuous integration runs `cargo --locked x gates --locked`
  (`path@ventus@.github/workflows/ci.yml`), which refuses a lock file that does not match.
- Slice 1 creates the Component `protocol`. Before it writes the Component's files, read whole
  `skill@knowledge-architect-component-creation@creation-procedure` and
  `skill@knowledge-architect-setup@components-and-locations`.
- Every slice changes Rust code, so each is worked under `skill@knowledge-architect-development`,
  loaded whole at the slice's start.
- Every test this milestone adds runs in the gate `test` of `cargo x gates`, which runs
  `cargo test --workspace` (the function `rust_project` of the source file gates.rs of the package
  `knowledge-architect-gates` 0.11.0, which `path@xtask@Cargo.toml` pins: the function at line 111,
  the gate `test` at lines 207 to 213). The milestone adds no gate, per `design@xtask@one-gates-verdict`.
- The behaviour of most messages this design specifies is built by later items, not by this
  milestone (section "Mapping tables", the third table). A slice that finds it needs one of those
  behaviours to test its own claims raises it at its design audit as a change to the slices.

## Names

- **ventus, the core**: the Rust program of this project that runs campaigns and starts the
  backends. It does not exist yet. In this milestone, the core's side of the protocol is the
  supervision of slice 2, in the protocol crate.
- **a backend**: a program that speaks the protocol with ventus over its standard input and output,
  run in a process of its own. Each process holds exactly one role
  (`thread@backend-protocol@roles-per-program`). A built-in is no program of its own: it is the
  `ventus` binary, self-spawned in a backend mode.
- **a role**: what a backend adapts, one of two: `project` (a project's studies, how they are
  prepared and run, and which results they produce) and `executor` (the computing resources that run
  tasks). The two are the two things `goal@easy-adaptation` lists.
- **a project backend**, **an executor backend**: a backend process that holds the role `project`
  or `executor`. One program may serve either role, one per process, chosen by its argv, as the
  `ventus` binary is designed to do for its built-ins (section "Built-ins through the protocol"),
  once the core exists.
- **the protocol crate**: the Rust package `ventus-protocol`, at `path@ventus@crates/protocol/`, which
  slice 1 creates. **The Component `protocol`** is the Component of the same directory.
- **the serving loop**: the function `serve` of the protocol crate's public API that a backend
  written in Rust calls to serve the protocol: it reads one request, answers it, then reads the next.
  Its shape is in `path@protocol@src/serve.rs`, and its names under "New names, in one place".
- **the supervision**: the part of the protocol crate that the core uses to start a backend,
  exchange messages with it and stop it, built by slice 2.
- **the schema** and **the reference document**: the JSON Schema and the document describing every
  message, both generated from the Rust types of the protocol crate and committed, built by slice 4.
- **the test backend**: the small Rust program of slice 2's tests, `path@protocol@src/bin/test-backend.rs`,
  which a test tells to crash, hang, print a line that is not a message, or refuse the version. It
  declares one role, `project`, since slice 3.
- **the independent test backend**: the Rust program of slice 5, in a package of its own that does
  not depend on the protocol crate, using Rust's standard library and `serde_json` through
  `serde_json::Value` only, written from the reference document alone; its package holds one
  binary per role.
- **a built-in**: a backend that ventus itself ships, such as the local executor or the generic
  study backend. It speaks the protocol, ships inside the
  `ventus` binary and is started by **self-spawn**: ventus starts its own binary in a backend
  mode. The manifest names one as `builtin:<name>`.
- **the manifest**: the file `ventus.toml` that names a project's backends
  (`thread@backend-protocol@project-manifest`). Its reader is not built in this milestone.
- **the earlier tool**: vnv-pipeline, the Python tool inside TrioCFD that ventus comes from, at
  `path@elsewhere@tools/vnv-pipeline/` in the TrioCFD repository.
- **the split spec**: the earlier tool's spec of its split into a standalone project,
  `path@elsewhere@tools/vnv-pipeline/docs/specs/task-graph-core.md`, on the branch `next` of the
  TrioCFD repository, where the owner reported in round 12 that it was merged.
- **the survey**: the prior-art survey of `thread@backend-protocol@prior-art-survey`, run by one
  agent in round 2. Its findings are kept in `path@ventus@docs/grounding/`, one file per project
  it read, and the arguments `argument@backend-protocol@arg-33` to
  `argument@backend-protocol@arg-47` relay them, each naming its grounding files.
- **the record search**: each of the four searches of the whole record run against a draft of this
  design, under `skill@knowledge-architect-design@discussion-loop`: the first over the threads of
  rounds 1 to 3, the second over `thread@backend-protocol@project-manifest`, the third over the four
  threads of round 5, and the fourth, after rounds 9 to 11, over the six threads they added or
  reopened: `thread@backend-protocol@backend-term`, `thread@backend-protocol@artifact-term`,
  `thread@backend-protocol@comparator-role`, `thread@backend-protocol@study-attachments`,
  `thread@backend-protocol@artifacts-after-failure` and `thread@backend-protocol@one-sided-check`.
  None of the four left a file in this document's directory.
- **the second discussion's search**: the search of the whole record run in discussion 2, round 9,
  against a draft of this revision, over the eleven threads of the second discussion that the draft
  held; its generated lines are [the second discussion's search](search/discussion-1.txt).
- **the four round-5 threads**: `thread@backend-protocol@backend-options`,
  `thread@backend-protocol@backend-environment`,
  `thread@backend-protocol@study-selection` and
  `thread@backend-protocol@backend-diagnostics`. The session called them "the four round-8
  threads", in its own labels.
- **the later items**, by their issue entries: the graph-engine item,
  `issue@ventus@graph-engine-and-local-executor`; the run-record item,
  `issue@ventus@run-record-and-provenance`; the checks item, `issue@ventus@checks-and-references`;
  the report item, `issue@ventus@campaign-report`; the generic-study item,
  `issue@ventus@generic-study-backend`; the testing tool item,
  `issue@ventus@backend-testing-tool`; the resume item, `issue@ventus@detach-stop-resume`; the
  scheduling item, `issue@ventus@scheduling-policy`; the cluster item,
  `issue@ventus@cluster-executor`; the history item, `issue@ventus@history-and-approval-server`; the
  testing item, `issue@ventus@testing-architecture`.
- **campaign, study, task, result, checked result, check, verdict, reference, computing
  resources**: as the goals home defines them, `register@goal`.
- **an artifact**: an output of a study that its project backend declares for checking, with its
  kind and its comparator, both of which ventus provides: a checked result of the goals, as the
  project backend declares it; where it declares no comparator, ventus compares bytes
  (`thread@backend-protocol@identity-in-core`). Outputs the project backend does not declare for
  checking are not checked (`thread@backend-protocol@artifact-term`, `design@ventus@artifact-term`).
- **a kind**: a kind of artifact that ventus provides, with the comparators ventus provides for it
  (`thread@backend-protocol@builtin-comparators-only`). Which kinds ventus ships, and the contract
  of a kind, are the checks item's.
- **a built-in comparison**: the comparison of one artifact by a comparator of ventus, run as a task
  whose command starts the `ventus` binary in a comparison mode; no backend and no role takes part
  (`thread@backend-protocol@comparators-in-core`).
- **the `verdict` kind**: a kind of ventus through which a project reports the outcome of a check of
  its own, run on its side, with the check's name, version and options and an optional details file
  (`thread@backend-protocol@project-verdict-kind`). Its contract is the checks item's.
- **the service**: a deployment of ventus serving many projects and their people, as
  `goal@shared-service` describes it; the history item designs it.
- **an attachment**: a file a study produced that the record keeps and the report links, and that no
  comparator checks (`thread@backend-protocol@study-attachments`).
- **the comparison with the earlier tool**: the comparison, run by one agent in round 11, of the
  earlier tool's backend boundary with this design, concept by concept. Its findings that a goal
  requires are the threads `thread@backend-protocol@study-attachments`,
  `thread@backend-protocol@artifacts-after-failure` and `thread@backend-protocol@one-sided-check`;
  the others are leads in the issue entries of the later items ("Later consequences"). Its report
  was a scratch file of the session and is not kept: each argument that rests on it quotes the
  earlier tool's text it read, with the file and the lines on the branch `next`, and
  `instructions@earlier-tool` sends a later design to the earlier tool's current source.

## What the work is

What exists today at each site the work touches:

- **The workspace.** `path@ventus@Cargo.toml` lists two members, `path@ventus@xtask/` and
  `path@ventus@crates/protocol/`, and the manifest, `path@ventus@knowledge-architect.toml`, declares
  them as two Components, `xtask` and `protocol`. `path@xtask@src/main.rs` serves the checker, the gates and the mutation tool
  (`design@ventus@maintenance-crate`). The Component `protocol`, at `path@ventus@crates/protocol/`,
  holds the framing, the handshake and the serving loop, which slice 1 built, and the supervision,
  `path@protocol@src/supervision.rs`, which slice 2 built. The tree holds no core, and no backend but
  the test backends of `protocol`: the binary target `path@protocol@src/bin/test-backend.rs`, which
  Cargo builds with the package and the supervision's tests start, the in-process `TestBackend` of
  `path@protocol@tests/serve.rs`, and the backends written in `sh` by
  `path@protocol@tests/supervision.rs`.
- **The roles, as slice 1 built them, until slice 3 landed.** Slice 3 replaced what this bullet
  describes by one role per process (`design@protocol@one-role-per-backend-process`), and moved
  `PROTOCOL_VERSION` to "0.2"; the bullet keeps the state slice 3 started from. In `path@protocol@src/initialize.rs`, the enum `Role` has
  three variants, `Project`, `Executor` and `Comparator`, each written as its lowercase name, and
  `InitializeResult` carries `roles: Vec<Role>`, documented as "One program may hold several".
  `PROTOCOL_VERSION`, in `path@protocol@src/lib.rs`, is "0.1". The test backend,
  `path@protocol@src/bin/test-backend.rs`, replies with the roles `Project` and `Comparator` in its
  function `reply`. In `path@protocol@tests/serve.rs`, the in-process `TestBackend` replies with the
  three roles, the function `init_reply` expects `"roles": ["project", "executor", "comparator"]`,
  the test `each_role_is_written_as_its_lowercase_name` asserts that list and cites
  the former head of `protocol` on backend roles (reversed by `design@protocol@one-role-per-backend-process`), and the constant `INIT` and other request lines write the version
  "0.1" as a literal. In `path@protocol@tests/supervision.rs`, the test
  `started_backend_is_handshaken_in_its_working_directory` asserts the roles `Project` and
  `Comparator`, and the function `sh_backend` writes a reply with `"roles":[]`. The example of
  `path@protocol@README.md` builds an `InitializeResult` with `roles: vec![Role::Project]`. The
  design homes state the comparator role: the former head of `protocol` on backend roles (reversed by `design@protocol@one-role-per-backend-process`),
  `comparator-backend-term`, and the texts "What is already decided" lists.
- **The README.** `path@ventus@README.md` holds a section "Support before the first release", added
  by the branch's first commit, "Rest the pre-release policy on announced lack of support, not on no
  consumer".
- **The issue this document closes.** The issue entry `adaptation-protocol`, named as this milestone
  was before its rename, asked to design the message format and the transport, how ventus starts and
  stops a backend and what happens when one dies, the exchange of protocol version and capabilities,
  the description of a task, drafts of the messages of a project backend and of an executor backend,
  how a kind of artifact is adapted, and whether a project backend supplies a reference. It recorded
  that the owner expects a project's own kinds of artifacts and comparisons not to be very hard to
  support if they are planned for early on; the owner's proposal of the second discussion replaced
  that expectation (`thread@backend-protocol@builtin-comparators-only`). The commit that adds this
  document closes it; the designs it asked for are the threads of [deliberation](deliberation.md).
- **The earlier tool**, source material and never copied (`design@ventus@no-code-from-vnv-pipeline`):
  the method list of its `Backend` protocol in
  `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/base.py`, as the inventory of what a
  project answers; its decisions `#backend-seam` and `#executable-choice`; section 4.1 of the split
  spec and its premortem item 1, on a protocol that misses a message and breaks every backend; and
  its open issue `backend-profiles`, which lists where it hard-codes one project.

What the work builds: the Component `protocol` and its crate; the line framing, the JSON-RPC
envelope, the error codes and the `initialize` exchange, with the serving loop; the supervision of a
backend process by the core; one role per backend process, the comparator role removed from the
code and from the design homes; the types of every message of the two roles, with the schema and
the reference document generated from them; and the independent test backend, a Rust program that
links no crate of ventus, which checks that the protocol can be served from the reference document
alone with a language's standard library and a general JSON library. Section "Implementation
sequence" cuts it into five slices.

Outside the work, each with the work or the decision that owns it:

- **The behaviour of the role messages**: what ventus does with each answer, and what a built-in
  answers. The later items build it, each message's owner named in the third table of "Mapping
  tables". This milestone specifies the messages as types and in the reference document only, as
  thread `thread@backend-protocol@milestone-scope` decided.
- **The manifest's reader and ventus's command line**: the graph-engine item, which builds ventus's
  first command line (`thread@backend-protocol@project-manifest`). The tests of this milestone
  pass a backend's argv directly.
- **The built-ins and self-spawn**: the local executor in the graph-engine item, the generic study
  backend in the generic-study item (`thread@backend-protocol@builtin-through-protocol`).
- **ventus's kinds of artifacts and its comparators**, the library the core and a service link, the
  comparison mode of the `ventus` binary, the properties of a built-in comparison that the first
  discussion decided as protocol messages, and the `verdict` kind: the checks item
  (`thread@backend-protocol@comparators-in-core`, `thread@backend-protocol@project-verdict-kind`;
  section "Decided design", "Built-in comparisons").
- **The service**: the history item, which the roadmap places after the generic-study item
  (`thread@backend-protocol@early-archive-server`).
- **Displays a project ships as data**: parked until the report's displays are designed, in the
  report item (`thread@backend-protocol@declarative-displays`).
- **The shared mock backend, the integrated test suite and fuzzing**: the testing item. On the
  owner's word recorded there, fuzzing should probably wait until a protocol has converged somewhat,
  so as not to fuzz an unfinished state. The test backend and
  the independent test backend are fixtures of this milestone's tests, which the testing item may
  move.
- **The backend-testing tool**: the testing tool item.
- **Any consumer project's backend, TrioCFD's included**: never ventus's work
  (`instructions@consumer-projects`).
- **A reader of what the earlier tool wrote**: none is shipped
  (`design@ventus@no-reader-for-earlier-tool-records`); a project brings such outputs through
  `thread@backend-protocol@reference-supply`.
- **The level of support ventus gives after its first release**: the release decides it
  (`issue@ventus@first-release-ends-no-compatibility`).

## What is already decided

**Decisions the design rests on and does not argue again**: `design@ventus@maintenance-crate`,
`design@ventus@mechanical-tasks-as-commands`, `design@ventus@no-reader-for-earlier-tool-records`,
`design@ventus@no-code-from-vnv-pipeline`, `design@xtask@one-gates-verdict`,
`instructions@no-compatibility` and `instructions@consumer-projects`; and the goals, `register@goal`,
against which section "Criteria" judges the design.

**A decision this work rewrote**: `design@ventus@no-compatibility-before-release`. The branch's first
commit, "Rest the pre-release policy on announced lack of support, not on no consumer", rewrote in
place its argument and its premise that no consumer depends on ventus: the head now rests on an
announced policy, that nothing built against ventus before its first release is supported
(`thread@backend-protocol@no-support-before-release`). Its rule is unchanged. The same commit
added the README section "Support before the first release". Every text that `cargo klarch show`
lists as referencing the head, at that commit, and what judged or updated each:

| text | what judged or updated it |
| --- | --- |
| `path@ventus@CLAUDE.md`, the section `instructions@no-compatibility` | judged unchanged by that commit's reversal check: it states what a change owes and names no consumer outside the tree |
| `register@ventus@design`, the head `design@ventus@no-reader-for-earlier-tool-records` | unaffected: it cites the head to set its own lifetime, which does not end at the first release, against the head's, which does; the rewrite changed neither |
| `issue@ventus@first-release-ends-no-compatibility`, its summary, its "What" and its trigger | its trigger updated by that commit, to also replace the README section at the release; its summary and its "What" updated by the commit that repaired the review of this document, to name the README section as the third text that states the condition |
| `issue@ventus@run-record-and-provenance`, its "Why it matters" | unaffected: it says the record keeps no compatibility with earlier shapes, which the rule still says; this document's commit rewrites another part of that entry |
| the issue entry this document closes, its "Why it matters" | removed with the entry by this document's commit |

**The verdicts of the record search.** Every entry a search of the first discussion graded with a
verdict other than `unrelated`, with its verdict and its action per search (first, second, third,
fourth; a dash where that search did not grade it), and its outcome. The fourth search's outcome is
stated where it adds to the first three's. Where an outcome below rests on the comparator role, the
second discussion replaced it: the section's last two tables say how.

| entry | verdicts and actions | outcome |
| --- | --- | --- |
| `design@ventus@maintenance-crate` | constrains, none; constrains, none; -; - | respected, and unchanged: the protocol crate joins the workspace beside `xtask`, and `xtask` gains no dependency on it; the command `cargo x protocol-reference` that slice 4 adds rests on `design@ventus@mechanical-tasks-as-commands`, not on this head, whose argument is the pin of the checker; slice 4 adds the command to the list of `path@xtask@README.md` |
| `design@ventus@mechanical-tasks-as-commands` | constrains, respect; -; -; - | respected: regenerating the schema and the reference document is a command of xtask (slice 4) |
| `design@ventus@no-compatibility-before-release` | conflicts, check-reversal; constrains, respect; constrains, respect; constrains, respect | rewritten, as above; `thread@backend-protocol@version-exchange` refuses a mismatch, and the manifest has no version field; the fourth search: the renames keep no alias, and slice 4 moves the protocol version |
| `design@ventus@no-reader-for-earlier-tool-records` | constrains, respect; constrains, none; constrains, none; constrains, none | respected: `thread@backend-protocol@reference-supply` builds the route its premise needs, and nothing this milestone writes reads the earlier tool's formats; this document's commit re-points its citation of the closed issue to this document |
| `design@ventus@no-code-from-vnv-pipeline` | constrains, respect; constrains, respect; constrains, respect; constrains, respect | respected: backends run as separate processes, built-ins too, each self-spawned from the `ventus` binary in a backend mode rather than installed as a program of its own; the test backends are written from no code of the earlier tool; the fourth search: the threads from the comparison with the earlier tool take its concepts as source material, and slice 4 writes the types from "Decided design" |
| `design@xtask@one-gates-verdict` | constrains, respect; -; -; - | respected: the check that the generated files are current is a test of the protocol crate, inside the gate `test` (slice 4) |
| the issue entry this document closes | closes, close-with-the-work; touches, respect; closes, close-with-the-work; - | closed by the commit that adds this document |
| `issue@ventus@first-release-ends-no-compatibility` | touches, respect; constrains, none; constrains, none; constrains, none | respected: the README announces only that a level of support will be stated at the first release (`argument@backend-protocol@arg-70`) |
| `issue@ventus@run-record-and-provenance` | touches, respect; touches, respect; touches, respect; touches, respect | its part on the selection of studies is rewritten by this document's commit, since `thread@backend-protocol@study-selection` decides it; the record's layout stays with it; the fourth search: the threads fix only the fields of `project/artifacts` that the record keeps; where the record keeps them stays with it |
| `issue@ventus@graph-engine-and-local-executor` | touches, respect; touches, respect; touches, none; touches, respect | respected: what the handle holds and who supervises tasks when the core dies stay with it; its entry cites the heads this document's harvest row records for the decisions it builds; the fourth search: when ventus asks `project/artifacts` is decided here, its scheduling stays with it |
| `issue@ventus@checks-and-references` | touches, respect; touches, respect; touches, respect; touches, respect | respected: byte identity, the result file and the reference copy are fixed only as protocol messages, a first shape (`argument@backend-protocol@arg-76`); the verdict of a skipped study stays with it; the fourth search: the verdict rule, a one-sided verdict and the status of an artifact not produced stay with it |
| `issue@ventus@scheduling-policy` | touches, respect; touches, respect; -; - | respected: the oversubscribable flag travels in the declared capacities, and its use and the outcome for an unknown resource name stay with it; options in the manifest are no pluggable policy (`argument@backend-protocol@arg-95`) |
| `issue@ventus@vnv-pipeline-inventory` | touches, respect; -; touches, respect; touches, respect | answered by the fourth table of "Mapping tables": where each thread of the split spec now stands; the fourth search: the destinations its lead lists for the earlier tool's concepts stay proposed until the harvest re-points its citation |
| `issue@ventus@backend-testing-tool` | touches, respect; -; -; touches, none | respected: the design settles none of its open questions; the tool may link the protocol crate |
| `issue@ventus@campaign-report` | touches, respect; -; -; touches, respect | respected: `thread@backend-protocol@display-at-check` answers how a kind's display reaches the report, which that item builds on; the fourth search: what the report shows of attachments, of a failed study and of an absent side stays with it |
| `issue@ventus@cluster-executor` | touches, respect; -; -; - | respected: `policy-placement` stays open (`argument@backend-protocol@arg-77`), and file staging stays with it |
| `issue@ventus@detach-stop-resume` | touches, respect; touches, respect; touches, respect; - | respected: what a handle holds stays with it; what follows a difference found at resume stays with it |
| `issue@ventus@generic-study-backend` | touches, respect; touches, none; -; touches, none | respected: it ships as a built-in under `thread@backend-protocol@builtin-through-protocol`; its description format stays with it |
| `issue@ventus@goal-campaign-ends-early` | touches, respect; -; -; - | respected: `executor/wait` removes the polling delay rather than reading it out of the goal (`argument@backend-protocol@arg-72`) |
| `issue@ventus@goal-complete-stop` | touches, respect; -; -; - | respected: `executor/kill` takes lists of handles and reaches queued tasks |
| `issue@ventus@goal-durable-record` | touches, respect; touches, none; -; touches, none | respected: displays are static files in the record, and a reference is copied into the run |
| `issue@ventus@goal-easy-adaptation` | touches, respect; touches, respect; touches, none; touches, respect | respected: it stays open, since no campaign runs at the end of this milestone; this document's commit re-points its citations of the closed issue; the fourth search's outcome, its sentence on a project's own kinds re-pointed to the head of `thread@backend-protocol@comparator-role`, is void: the commit "Carry the ruled goals into the issue entries, and delete the goal review's record" removed that sentence with the goal's third bullet |
| `issue@ventus@goal-resumable-campaigns` | touches, none; touches, respect; touches, none; - | respected: a resume uses the recorded manifest, the recorded options and the recorded resolved list of studies, and compares the reported provenance |
| `issue@ventus@goal-reuse-across-projects` | touches, respect; touches, respect; touches, none; - | the stop sequence is restated for Windows (`argument@backend-protocol@arg-73`); the manifest's search and argv must work there; this document's commit re-points its citation of the closed issue |
| `issue@ventus@goal-strict-verdicts` | touches, respect; -; -; touches, respect | respected: `thread@backend-protocol@identity-in-core` |
| `issue@ventus@goal-traceable-verdicts` | touches, respect; touches, none; touches, none; touches, respect | respected: names and versions of backends and comparisons, and `ventus/bytes`, are recorded |
| `issue@ventus@readme-presentation` | touches, respect; -; -; - | respected: the README section on support was added; that entry stays open |
| `issue@ventus@testing-architecture` | touches, respect; touches, respect; -; touches, none | respected: the test backends are fixtures of this milestone's tests, which it may move; tests isolate themselves from a stray manifest with `--manifest` once the reader exists |
| `issue@ventus@history-and-approval-server` | -; -; -; touches, respect | respected: `comparator/compare` carries no status of an artifact added or removed, which its lead keeps with the comparison layer between campaigns, and attachments enter no comparison between campaigns; since the second discussion no `comparator/compare` exists, and a built-in comparison, which takes either side absent (section "Decided design", "Built-in comparisons"), carries no such status either |
| `goal@reuse-across-projects` | constrains, respect; constrains, respect; constrains, respect; conflicts, goal-setting | met, section "Criteria"; the fourth search's conflict, the noun "backend" in the goal since the commit "Rename the programs ventus talks to from adaptations to backends", was put to the owner under `skill@knowledge-architect-goal-setting`: in round 16 the owner ruled that the goals keep "backend", a generic term with a meaning that holds without this project, so that the goal standard's rule that a goal names no part of the design is met in the owner's reading (`design@ventus@backend-term`); the goals axis of the review before the merge judges it again. The goal also gained "and which of them are checked" in round 16 |
| `goal@easy-adaptation` | constrains, respect; constrains, respect; constrains, respect; conflicts, goal-setting | met, section "Criteria"; the fourth search's conflict, the noun "backend" in the goal, was ruled with that of `goal@reuse-across-projects`: the goal keeps "backend", unchanged |
| `goal@strict-verdicts` | constrains, respect; -; conflicts, goal-setting; conflicts, goal-setting | the conflict, a comparator backend's campaign option loosening a comparison, is removed by a change of shape, `thread@backend-protocol@kind-campaign-options`, with no change of the goal for it. Two readings that the protocol's shape does not depend on were put to the owner after this document's review: Q1 and Q2 of `issue@ventus@checks-and-references`, their one home. The fourth search's conflict, the goals' "result", each checked, beside this design's artifacts, the outputs a project backend declares for checking, was put to the owner as Q3 under `skill@knowledge-architect-goal-setting`, and ruled in rounds 15 and 16: the goal binds only the checked results, those the project selects, which the design calls artifacts (`design@ventus@artifact-term`). The readings that the project selects them for each study, that no campaign option removes one, and that a result the reference checked and this campaign no longer checks is shown as no longer checked, are the heads `design@ventus@checks-selected-per-study` and `design@ventus@campaign-selection-decides`, which the owner approved by name in round 19 |
| `goal@traceable-verdicts` | constrains, respect; constrains, respect; constrains, respect; constrains, respect | met, under the words of round 16 too, "how each checked result was judged"; the gap on the reference side's project version is repaired (`argument@backend-protocol@arg-59`); a fact a comparison depends on and its comparator cannot choose, such as an external tool's version, is reported in the comparison's result file, now a property of ventus's built-in comparisons (section "Decided design", "Built-in comparisons") |
| `goal@durable-record` | constrains, respect; constrains, respect; constrains, respect; constrains, respect | met, section "Criteria" |
| `goal@unattended-campaigns` | constrains, respect; -; -; - | met, section "Criteria" |
| `goal@complete-stop` | constrains, respect; -; -; - | met, section "Criteria" |
| `goal@resumable-campaigns` | constrains, respect; constrains, respect; constrains, respect; - | met; also through the recorded manifest, the recorded options, the recorded resolved list of studies, which a resume runs without resolving the selection again, and the comparison of provenance |
| `goal@campaign-ends-early` | constrains, respect; -; -; - | met through `executor/wait`; the reading that the polling delay is outside the goal is not taken |
| `goal@early-results` | constrains, respect; -; -; - | respected: a study's checks can run as soon as its artifacts exist (`argument@backend-protocol@arg-63`) |
| `goal@trust-before-time` | constrains, respect; -; -; - | respected: no shape trades a verdict's trust or the record for time |
| `goal@campaign-history` | constrains, respect; -; constrains, respect; constrains, respect | respected, under the words of round 16 too, "keeps the records of the campaigns": `comparator/compare` works outside a run, and study identities are stable across campaigns; since the second discussion no `comparator/compare` exists, and the goal is met through `criterion@backend-protocol@compares-any-two`, a built-in comparison taking paths and not a run |
| `goal@human-approval` | -; -; constrains, respect; - | respected, under the words of round 16 too, "one checked result at a time": study identities are stable across campaigns |

**What the second discussion reverses or rewrites.** Each recorded decision below changes at the
harvest of slice 3, `spec@backend-protocol@one-role-per-process`, which lands the code they
describe. The texts that reference each were found by `cargo klarch show` on it and by a grep of the
tree, outside this milestone's directory, for "comparator backend", "comparator role", "third
role", "kind of result", "several roles", "Role::Comparator" and "comparator", on the commit
"Carry the ruled goals into the issue entries, and delete the goal review's record", and again on
the commit "Revise the milestone of the backend protocol after the discussion of the shared
service", for the two texts that commit added. This milestone's own documents, which this revision
rewrites, are left out of the table.

| decision | what changes | each text that references it or states its wording, and what judges or updates it |
| --- | --- | --- |
| the former head of `protocol` on backend roles (reversed by `design@protocol@one-role-per-backend-process`) | reversed by `thread@backend-protocol@roles-per-program`: each backend process holds exactly one role, declared as one value `role`; the head's slug names the rival, so its successor takes the slug `design@protocol@one-role-per-backend-process`, `#roles-per-program → one-role-per-backend-process` | the comment that cites it in `path@protocol@tests/serve.rs`, above the test `each_role_is_written_as_its_lowercase_name`: rewritten by slice 3 with the test; the doc comment of the field `roles` of `InitializeResult` ("One program may hold several") and that of the variant `Comparator` of `Role`, in `path@protocol@src/initialize.rs`: slice 3; the example of `path@protocol@README.md`, its comment on "the roles the backend holds" included: slice 3; code that states the comparator role without citing the head, which the grep for "Role::Comparator" and "comparator" returns: the function `reply` of `path@protocol@src/bin/test-backend.rs`, the `TestBackend` of `path@protocol@tests/serve.rs`, which replies with the three roles, with the function `init_reply` and the test above that expect them, and the assertion of the test `started_backend_is_handshaken_in_its_working_directory` in `path@protocol@tests/supervision.rs`: slice 3, whose section "Builds" lists each |
| `comparator-backend-term` | removed: its premise, the comparator role, is gone (`thread@backend-protocol@builtin-comparators-only`); no backend of the role exists to name | its citation in the former head of `protocol` on backend roles (reversed by `design@protocol@one-role-per-backend-process`), which slice 3's harvest replaces; the survey's implications in `path@ventus@docs/grounding/bsp.md`, `path@ventus@docs/grounding/lsp.md` and `path@ventus@docs/grounding/drmaa2.md`, which name "a comparator backend": unchanged, since each is labelled as the survey's and `instructions@knowledge-rows` rewrites a grounding file only at a later survey of the same project; `issue@ventus@cluster-executor`, whose lead on cause P5 says that a comparator backend built into ventus had the same need: unchanged, since it states what the removed role needed, as history |
| `design@ventus@backend-term` | its quotation of the goals' head, "to a project or to computing resources", corrected by the commit "Repair the findings of the review before the merge of the shared service's goals", which changed no decision; at slice 3's harvest, its argument is stated on its merits, as that slice's harvest says of each head it rewrites | `rejected@ventus@adaptation-term`, which repeated "to a kind of result": corrected by the same commit; its citation in the former head of `protocol` on backend roles (reversed by `design@protocol@one-role-per-backend-process`): replaced at slice 3's harvest |
| `design@ventus@artifact-term` | rewritten at slice 3's harvest: an artifact is declared with its kind and its comparator, both of which ventus provides; that an artifact of the `verdict` kind is declared like any other is recorded with that kind's head at the milestone's last landing (section "The `verdict` kind"), since a design home holds built intent (`primer@intent-and-claims`) and slice 3 builds no such kind; the review before slice 3's merge moved it there | none outside this milestone |
| `design@protocol@backend-name-and-version` | its rule stands, its argument rewritten at slice 3's harvest: the project backend declares each artifact's kind, comparator and options, and `goal@traceable-verdicts` asks for the comparison "with which options", so the project backend's name and version are part of how a check is reproduced; an executor backend gives the same reply, and its name and version are recorded with the run | `issue@ventus@detach-stop-resume`, which says a resume check reads the name and version: unaffected, the rule stands; the survey's implications in the three grounding files above: unchanged, for the reason given there |
| `design@ventus@builtin-through-protocol` | its rule stands, its argument rewritten at slice 3's harvest: "a built-in comparator" leaves its examples, since ventus's comparators are a library and no backend (`thread@backend-protocol@comparators-in-core`); the owner's argument on upstreaming loses its subject, a kind or a comparator, and the session's rewrite keeps it in a project's Rust backend, such as an executor for Slurm, which moves into ventus unchanged; the session's own argument, that every built-in exercises the protocol from the first campaign, stands; the last sentence on "a project's Rust kind" becomes a project's Rust backend | `path@protocol@README.md`, `design@ventus@protocol-crate`, `issue@ventus@graph-engine-and-local-executor` (premortem cause 3), `issue@ventus@checks-and-references` (its lead on `thread@backend-protocol@comparators-in-core`): unaffected, each cites the rule, which stands; the bullet of slice 4's harvest that would have added the mitigation "a built-in kind's comparison is a task anyway": removed by this revision, since no built-in kind is a backend |
| `one-program-per-role` | D2, ruled by the owner, who took the session's default: removed at slice 3's harvest, since under one role per process it meets no recording test of `skill@knowledge-architect-decision-recording@losing-alternatives`, and the head for "one program may serve either role" states it as its rival; if the owner rules otherwise, it stays rejected with a new reason, at slice 3's harvest: requiring one program per role would forbid a backend's author to ship one binary that serves either role, chosen by its argv, a constraint no check needs, since the protocol sees processes, not programs; ventus's own built-ins, one binary self-spawned in a backend mode (section "Built-ins through the protocol"), are one instance of such a binary; the reason "a project's own comparators would need a second program" is gone, and so is the entry's sentence on "the roles a reply to `initialize` declares" | its citation in the former head of `protocol` on backend roles (reversed by `design@protocol@one-role-per-backend-process`): it leaves with the reversed head; under the other ruling of D2, the head `design@protocol@program-may-serve-either-role` cites it |
| `rejected@ventus@adaptation-term` | corrected by the commit "Repair the findings of the review before the merge of the shared service's goals": "to a project, to computing resources or to a kind of result" became "to a project or to computing resources"; its reason stands | its citation in `design@ventus@backend-term`, rewritten at slice 3's harvest |

No tripwire guards any of these decisions: `cargo klarch tripwires --guarding` returns no entry for
each of the six heads.

**What slice 3's harvest writes besides.** A head of the root's design home for
`thread@backend-protocol@builtin-comparators-only`: kinds of artifacts and their comparators belong
to ventus, and a project brings none. The decision of `thread@backend-protocol@roles-per-program`
is two heads of `protocol`, one role per backend process and one program that may serve either
role, since each loses to a rival of its own. "Several roles per process", the reversed decision of
the former head of `protocol` on backend roles (reversed by `design@protocol@one-role-per-backend-process`), goes to the `rejected` home of `protocol` if it meets a recording
test of `skill@knowledge-architect-decision-recording@losing-alternatives`: it would change the
reply to `initialize`, an interface others consume, so test 1 admits it.

**Heads slice 3's harvest touches without reversing or rewriting them.** `design@protocol@version-exchange`
is respected, not touched: slice 3 moves `PROTOCOL_VERSION` as its rule asks, and changes none of its
text. The search for heads to touch read every head that `cargo klarch show` lists as citing one of
the decisions above, and the heads a grep for "roles" and "comparator" returns in the design homes
of the root, of `protocol` and of `xtask`: none outside the table needs its text changed.

**Heads that state what the goals no longer hold.** Since the commit "Record the goal review of the
shared service, with the goals the owner ruled", the goals define a backend as what adapts ventus to
a project or to computing resources. Five entries stated a third thing adapted.
`design@ventus@backend-term` and `rejected@ventus@adaptation-term` quoted the goals' head with "to a
kind of result": the commit "Repair the findings of the review before the merge of the shared
service's goals" corrected both quotations to "to a project or to computing resources", since a
correction of a quotation changes no decision. Three stated it until slice 3's harvest, since each
described the comparator role that the code held until slice 3: the former head of `protocol` on backend roles (reversed by `design@protocol@one-role-per-backend-process`) said that
`goal@easy-adaptation` asks that a project can declare kinds of results, comparisons and displays of
its own; `comparator-backend-term` named the backend that adapts a kind of artifact;
and `design@ventus@builtin-through-protocol` counted a built-in comparator among ventus's backends.
Each of the three was a divergence between a head and a goal, in which the goal prevails
(`primer@goals-bind`). Slice 3's harvest closed it, as the table above schedules for each.

**The verdicts of the second discussion's search that changed something.** The search read the
draft of this revision; its generated lines are [the second discussion's search](search/discussion-1.txt),
whose other verdicts changed nothing. Two verdicts of `touches, none` are listed below although
their action was none, since this revision's commit changed their entries.

| entry | verdict, action | outcome |
| --- | --- | --- |
| `design@protocol@version-exchange` | constrains, respect | changing `roles` to `role` and removing `Comparator` change the shape of the reply to `initialize`, so slice 3 moves `PROTOCOL_VERSION` in the same change; the draft had missed it |
| `one-program-per-role` | brings-back, new-argument-needed | what was chosen is one role per process, not one program per role, so nothing rejected comes back; the reversed "several roles per process" is the losing alternative; whether the entry stays, with a new reason, or leaves, as meeting no recording test, is D2 |
| `design@protocol@backend-name-and-version` | conflicts, check-reversal | its only argument, the comparator backend's version, is gone; the head stands on the new argument in the table above |
| `design@ventus@builtin-through-protocol` | conflicts, check-reversal | rewritten as the table above says; the draft had it touched only |
| the former head of `protocol` on backend roles (reversed by `design@protocol@one-role-per-backend-process`), `design@ventus@backend-term`, `comparator-backend-term`, `design@ventus@artifact-term` | conflicts, check-reversal | reversed, rewritten or removed at slice 3's harvest, as the table above says |
| `issue@ventus@testing-architecture`, `issue@ventus@backend-testing-tool`, `issue@ventus@history-and-approval-server` | touches, respect | each held a lead on a comparator of a project: rewritten by this revision's commit |
| `issue@ventus@checks-and-references`, `issue@ventus@campaign-report`, `issue@ventus@generic-study-backend` | touches, respect | each described a kind adapted as the third role, or a lead on `thread@backend-protocol@one-sided-check` as a protocol message: rewritten by this revision's commit, and the leads of the second discussion added |
| `issue@ventus@vnv-pipeline-inventory` | touches, none | its lead that gives the earlier tool's `#missing-side` and `#view-dir` the destination `thread@backend-protocol@one-sided-check` was rewritten by this revision's commit: that thread is a property of ventus's built-in comparisons, which the checks item builds |
| `issue@ventus@run-record-and-provenance` | touches, none | it gained a lead of the second discussion, a record uploaded to a service in parts while its campaign runs (section "Later consequences") |
| `issue@ventus@goal-strict-verdicts` | touches, respect | the owner's kind holding pairs of a criterion and a boolean outcome, which this entry records, is close to the `verdict` kind: a lead for the checks item, which designs both |

## Criteria

### The protocol uses no project's vocabulary `##no-project-vocabulary`

Binding. Source: `goal@reuse-across-projects`. Satisfaction, as the round-3 checkpoint states it:
"met: transport-framing, task-description, parallel-launch, project-messages".

### Projects and computing resources are adaptable, in any language, with no change to ventus `##adaptable-in-any-language`

Binding. Source: `goal@easy-adaptation`. Satisfaction in the first discussion: "met: kind-adaptation,
adaptation-roles, builtin-through-protocol, one-request-at-a-time". Since the second discussion the
goal adapts ventus to a project and to computing resources only, and the criterion follows it: met
by the project and executor roles, `thread@backend-protocol@roles-per-program`,
`thread@backend-protocol@builtin-through-protocol` and `thread@backend-protocol@one-request-at-a-time`.
The second discussion's search graded the goal `constrains`: removing the comparator role narrows no
adapted thing, since the goal no longer names a kind of result.

### No check is looser than the project declared `##no-check-looser-than-declared`

Binding. Source: `goal@strict-verdicts`. Satisfaction: "met: identity-in-core, kind-adaptation".
Since the second discussion, no comparator a project brings exists, and a project declares a looser
comparison by naming a comparator of ventus and its options for an artifact; the rest of the
satisfaction moves with the built-in comparisons to the checks item (section "Decided design",
"Built-in comparisons").
The record search of round 6 graded this goal `conflicts` against
`thread@backend-protocol@backend-options`, and the session removed the conflict by a change of
shape, `thread@backend-protocol@kind-campaign-options`, before stating that every criterion stands
met.

### A check names the comparison, its version and its options `##check-names-comparison`

Binding. Source: `goal@traceable-verdicts`. Satisfaction: "met: version-exchange, identity-in-core,
reference-supply (repaired)". In the second discussion's checkpoint: met by
`thread@backend-protocol@project-verdict-kind`, which names a project's own check and its version,
and by the new argument of `design@protocol@backend-name-and-version`.

### The report opens with no server; the backends' logs are in the record; paths are relative to the run `##record-opens-without-server`

Binding. Source: `goal@durable-record`. Satisfaction: "met: display-at-check, adaptation-lifecycle,
task-description".

### A stop reaches every task; a restarted ventus finds its tasks again `##stop-and-resume-reach-every-task`

Binding. Sources: `goal@complete-stop`, `goal@resumable-campaigns`, `goal@unattended-campaigns`.
Satisfaction: "met: executor-messages, stateless-adaptations, heavy-work-as-tasks"; in round 4,
"`goal@resumable-campaigns` is now also met by #project-manifest, through the recorded copy."

### Every expensive step can be placed by the scheduler `##expensive-steps-placed`

Binding. Source: `goal@campaign-ends-early`. Satisfaction: "met: heavy-work-as-tasks,
executor-messages (wait)".

### No version negotiation exists to accept an earlier shape, and a version mismatch is refused `##mismatch-refused`

Binding, as a presumption. Source: `design@ventus@no-compatibility-before-release`. Satisfaction:
"met: version-exchange".

### A backend can be written with only its language's standard library, JSON and standard input and output `##no-sdk-needed`

Weighed. Source: proposed by the session in round 1 as "the checkable form of "easy"", the word
of `goal@easy-adaptation`. Satisfaction: "met: transport-framing, one-request-at-a-time; checked by
A1", that is `acceptance@backend-protocol@a1-standard-library-only`.

In round 6 the session stated, of every criterion: "The criteria of round 5 stand, all met, with no
binding criterion unmet."

The criteria below were added by the second discussion, at its checkpoint of discussion 2, round 9.

### Any two kept campaigns can be compared, every artifact included `##compares-any-two`

Binding. Source: `goal@campaign-history`, "compares any two of them". Satisfaction: met by
`thread@backend-protocol@builtin-comparators-only` and `thread@backend-protocol@comparators-in-core`,
and by `thread@backend-protocol@project-verdict-kind` under the reading below; failed by
`thread@backend-protocol@client-side-comparators`, which is ruled out on it.

Reading, the session's: two kept campaigns are compared, for an artifact of the `verdict` kind, by
their recorded outcomes, which ventus compares like any artifact; the project's own check is not
run again. The rival reading, that the project's check must itself be applicable between any two
campaigns, would make the `verdict` kind fail as client-side comparators do. It is defeated by the
owner's acceptance, in discussion 2, round 1, that a service cannot apply such a check again to an
older campaign (`argument@backend-protocol@arg-144`), and by the owner's answer G2 of the goal
review, in discussion 2, round 4, that artifacts are data of kinds ventus knows and compares
(`argument@backend-protocol@arg-167`).

### No code a project provides runs on a shared service `##no-project-code-on-service`

Weighed. Source: the owner's concern, in discussion 2, round 1, hedged as a fear and with the owner
saying the owner is no expert of such projects, that letting public users run the code of their own
comparators on a shared service might be a security risk hard to manage without a dedicated
maintenance team. The checkpoint of discussion 2,
round 9, listed it as binding under `goal@shared-service`; the goal's words do not state it, and
under the session's default G1 of the goal review, which the owner approved, the exclusion of a
project's comparators is a design head, not a goal, so this document holds the criterion as
weighed. Satisfaction: met by
`thread@backend-protocol@builtin-comparators-only`; `thread@backend-protocol@sandboxed-comparators`,
parked, would weigh it again.

### The protocol offers a built-in nothing it does not offer an external backend `##builtins-get-nothing-more`

Binding, as a presumption. Source: `design@ventus@builtin-through-protocol`. Satisfaction: met by
`thread@backend-protocol@comparators-in-core`, whose rival, a comparator role only ventus's
built-ins hold, fails it.

### A change of a message's shape moves the protocol version `##shape-change-moves-version`

Binding, as a presumption. Source: `design@protocol@version-exchange`. Satisfaction: met, slice 3
moves `PROTOCOL_VERSION` with the change of `roles` to `role`, and slice 4 with the role messages.

### One developer can carry the operations `##operations-one-developer-can-carry`

Weighed. Source: the owner's report, in discussion 2, round 1, of developing ventus alone at first.
Satisfaction: met, running a public hosted instance stays the owner's plan, not a goal
(`thread@backend-protocol@hosted-instance`).

## New names, in one place

The names the design fixes, with the file each goes in. A name of a Rust item that only one slice
uses is that slice's to choose, and its spec names where. Field names that the discussion did not
fix are slice 4's to choose, and the reference document names them. So are the types and the units
that the discussion did not fix, which the reference document states: those of the walltime, of the
polling interval and of the capacities' values, and how the state `ended` carries an exit code or a
signal. Slice 3 chooses the value it moves `PROTOCOL_VERSION` to, any string other than "0.1", and
slice 4 the value it moves it to next, any string other than those before it.

```
the Component and its crate
  protocol                    Component, declared in `path@ventus@knowledge-architect.toml`
                              and a member of the workspace in `path@ventus@Cargo.toml`
  ventus-protocol             package, `path@protocol@Cargo.toml`
  the Component's documents   `path@protocol@README.md`, `path@protocol@CLAUDE.md`,
                              `register@protocol@design`,
                              `register@protocol@rejected`,
                              `register@protocol@tripwire`,
                              `path@protocol@docs/open-issues/README.md`
  test-backend                binary target of the package, slice 2's fixture,
                              `path@protocol@src/bin/test-backend.rs`

the public API of slice 1, as built in `path@ventus@crates/protocol/`
  PROTOCOL_VERSION            the protocol version, a string constant, "0.1" at slice 1,
                              `path@protocol@src/lib.rs`
  serve                       the serving loop: serve(reader, writer, backend),
                              `path@protocol@src/serve.rs`
  Backend                     the trait a backend implements: initialize, handle,
                              `path@protocol@src/serve.rs`
  HandlerError                what handle returns on failure: MethodNotFound,
                              InvalidParams, Internal, `path@protocol@src/serve.rs`
  ServeError                  what serve returns when a write or a read fails,
                              `path@protocol@src/serve.rs`
  InitializeParams, InitializeResult, Capabilities, Role
                              the types of the initialize exchange,
                              `path@protocol@src/initialize.rs`; slice 3 removed the
                              variant Role::Comparator and replaced the field
                              roles of InitializeResult by role, one Role
  the envelope and the error object
                              `path@protocol@src/message.rs`

methods, in the types of `path@protocol@src/`
  initialize
  project/studies  project/prepare  project/tasks  project/artifacts  project/provenance
  project/reference
  executor/start  executor/status  executor/kill  executor/wait

fields and values fixed by the discussion
  protocol                    the protocol version, in the request of initialize
  name, version, role, capabilities
                              in the reply of initialize: slice 1 built roles, a list,
                              which slice 3 replaced by role, one value; capabilities
                              is an object of named flags, a flag absent meaning
                              unsupported, empty at slice 1
  options                     the declarations of the options of the process's one
                              role in the reply of initialize, and their values in
                              its request, slice 4
  project, executor           the two roles, the values of role
  supported, requested        the data of the refusal of a version, -32001
  option, reason              the data of the refusal of an option, -32003, slice 4
  cores, processes            resources of a task; cores is required
  oversubscribable            the flag of a declared capacity
  queued, running, ended, timed-out, undetermined
                              the states of a task, each with a free sub-state
  ventus/bytes                the name of the byte identity ventus applies itself
  builtin:<name>              a built-in, in the manifest

error codes (first table of "Mapping tables")
  -32700 -32600 -32601 -32602 -32603 -32002 -32001 -32004, slice 1; -32003, slice 4

generated files, slice 4
  `path@protocol@reference/protocol.schema.json`   the schema
  `path@protocol@reference/protocol.md`            the reference document
  cargo x protocol-reference  the xtask command that regenerates both,
                              a subcommand in `path@xtask@src/main.rs`, running the
                              generator through cargo

the independent test backend, slice 5
  a package of the workspace, its directory and its name, whether its name takes
                              the prefix ventus- included, chosen and stated by slice 5's spec

decided here, built by later items
  ventus.toml                 the manifest; keys root, [backends], [options.<role>]
  --manifest <path>           names the manifest, skipping the search
  -o <role>.<name>=<value>    overrides an option for one campaign
  ventus options              lists the options of the manifest's backends
```

## Decided design

One subsection per thread closed `approved` or `argued`, except that four subsections cover several
threads each, whose shapes are one: "Messages of the project role" covers four, "The description of
a task" two, "Built-in comparisons" six and "The shared service" four. Each gives the shape, its
argument, the nearest rival and the fact that defeated it, except the subsections that hold no
shape of their own: "Prior art" lists the survey's sources and its notes for later items, and "Scope
of the milestone", "Support before the first release" and "The slice that lands one role per
process" point to the sections that hold their threads' shapes. Section "Losing alternatives" lists
every rival. The subsections from "No comparator a project brings" on are the second discussion's,
with "One role per process" and "Built-in comparisons", which replace the first discussion's
"Roles" and "Messages of the comparator role".

### Transport and framing

Thread `thread@backend-protocol@transport-framing`. Messages are JSON-RPC 2.0, one compact JSON
message per line, on the backend's standard input (from ventus) and standard output (to ventus).
stdout and stdin carry protocol messages only. stderr is free for logs. JSON-RPC batches are never
used. An executor backend never lets a task inherit its stdin or its stdout.

- Argument: compact JSON holds no raw newline, since RFC 8259 section 7 requires control characters
  in strings to be escaped, so a line is a message. Python, Rust and C++ read a line with their
  standard library (`sys.stdin`, `BufRead::lines`, `std::getline`), which serves
  `criterion@backend-protocol@no-sdk-needed`. MCP's stdio transport already uses this framing
  (`path@ventus@docs/grounding/mcp.md`).
  A library or a task printing to stdout would corrupt the stream, hence the stdio rules.
- Nearest rival: LSP's `Content-Length` header framing. Defeated: every author writes a header
  parser, and the one advantage left, existing LSP libraries, brings LSP's own types, so all ventus
  would reuse is the framing.

### Version exchange

Thread `thread@backend-protocol@version-exchange`. ventus sends its exact protocol version in the
request `initialize`. The backend accepts it, or refuses with an error whose data carries the
version it supports and the one requested. Nothing is accepted before `initialize`. The reply carries
the backend's name and version, its role, its capabilities and its declared options; the record
keeps the name and version. Capabilities exist only for features a backend may lack by its
nature, such as supplying references; never to accept an earlier version. They are an object of
named flags, a flag absent meaning that the feature is unsupported. A capability a campaign needs
and a backend lacks is refused when the campaign is created.

The protocol version is one string constant of the protocol crate, "0.1" at slice 1. Every change
to the shape of a message moves the constant in the same change, so that a backend built
against the earlier shape is refused at `initialize`, as `instructions@no-compatibility` asks of an
exchanged version. Slice 4 adds the guard: the committed reference holds the version beside a hash
of the generated schema, and a test fails when the schema's hash changed and the version did not.
Until then, slices 1 to 3, which generate no schema, apply the rule by hand: slice 3 moves the
version with the change of `roles` to `role`.

- Argument: `instructions@no-compatibility` refuses a mismatch and forbids negotiation kept for an
  earlier shape; the refusal carrying both versions tells the user what to fix. The name and version
  of a project backend are part of how a check is reproduced, which `goal@traceable-verdicts`
  requires: the project backend declares each artifact's kind, comparator and options, and the goal
  asks for the comparison "with which options"; an executor backend gives the same reply, and its
  name and version are recorded with the run. The first discussion argued them from a comparator
  backend's version, which the second discussion removed with the role (section "What is already
  decided").
- Nearest rival: flags over versions, as DAP and LSP chose so that old clients keep working
  (`path@ventus@docs/grounding/dap.md`, `path@ventus@docs/grounding/lsp.md`).
  Defeated: that goal is the one `design@ventus@no-compatibility-before-release` rejects before the
  first release.

### One role per process

Thread `thread@backend-protocol@roles-per-program`, which reverses
`thread@backend-protocol@backend-roles`. Each backend process holds exactly one role, `project` or
`executor`, and declares it in its reply to `initialize` as one value, `role`, in place of the list
`roles`. The enum `Role` has the variants `Project` and `Executor`. One program may serve either
role, one per process, chosen by its argv: the `ventus` binary is designed to do so for its
built-ins, which it starts by self-spawn in a backend mode (section "Built-ins through the
protocol"). ventus starts one process per role it needs from a backend. The independent test backend
of slice 5 serves each role from a binary of its own, two binaries of its one package, so no
convention of argv exists for the reference document to state.
The change of shape moves `PROTOCOL_VERSION` (`design@protocol@version-exchange`). Slice 3 builds it.

- Argument: the one argument for several roles in one program was a project shipping comparisons
  beside its project backend, which `thread@backend-protocol@builtin-comparators-only` removes. The
  owner saw little reason to bundle the two remaining roles in one program, finding them fairly
  orthogonal, in discussion 2, round 3 (`argument@backend-protocol@arg-164`). Without a case of one process serving both, one role per
  process is the simpler shape (`argument@backend-protocol@arg-162`).
- Nearest rival: several roles per process, the first discussion's shape. Defeated: its argument is
  gone, and no case of one process serving both a project and computing resources was found
  (`argument@backend-protocol@arg-162`, `argument@backend-protocol@arg-164`). One program per
  role, the earlier rival, stays defeated on another ground: requiring it would forbid a backend's
  author to ship one binary that serves either role, chosen by its argv, a constraint no check
  needs, since the protocol sees processes, not programs. ventus's own built-ins, one binary
  self-spawned in a backend mode (section "Built-ins through the protocol"), are one instance of
  such a binary (`argument@backend-protocol@arg-171`).

### Lifecycle of a backend process

Thread `thread@backend-protocol@backend-lifecycle`. ventus starts a backend from an argv,
or a built-in by self-spawn, in the project root. The handshake has a start timeout. stderr is
captured into the run's record for that backend, as free text or one JSON object per line. ventus
stops a backend by the sequence of the second table of "Mapping tables": close stdin, wait, ask
it to terminate, wait, end it forcibly. A backend has one rule: it exits when its stdin reaches
end of file, which also covers a ventus that dies. A crashed backend is restarted, up to a bound;
its request in flight fails. The death of an executor backend leaves its tasks running.

- Argument: the sequence is MCP's (`path@ventus@docs/grounding/mcp.md`), the simplest that works
  in any language; closing stdin works the same on Unix and on Windows, which is in scope
  (`issue@ventus@goal-reuse-across-projects`). The
  start timeout and the restart bound have prior art: a start timeout of 1 minute by default, and a
  stop after 5 crashes in 180 seconds (`argument@backend-protocol@arg-39`).
- Nearest rival: an LSP-style `shutdown` request. Defeated: it helps only a backend with work to
  finish before it exits, and a stateless backend has none.

### Statelessness

Thread `thread@backend-protocol@stateless-backends`. A backend keeps no state in memory that
ventus relies on between two requests, beyond what `initialize` gives every process of it: the
protocol version and the option values. Each other request carries what it needs: the study's
identity, the run directory, the handles. Any file a backend writes for a task is found from the request and
the handle. A backend may keep a cache, but must not need it. ventus passes the list of handles
at each call.

- Argument: restart after a death, reattach of a restarted ventus, resume, cancellation by a kill and
  parallel instances all work with no new message. Snakemake and Parsl already pass the job list at
  each status call (`path@ventus@docs/grounding/snakemake-executor-plugins.md`,
  `path@ventus@docs/grounding/parsl.md`).
- Nearest rival: sessions with state, as LSP has with its open documents. Defeated: every restart of
  ventus or of a backend becomes a protocol problem.

### One request at a time

Thread `thread@backend-protocol@one-request-at-a-time`. ventus has at most one request in flight
to one backend process. Only ventus sends requests; a backend sends no notification. A
backend is a loop that reads one line, answers it, and reads the next. ventus cancels a request
by killing the process and starting another. ventus runs several instances of a stateless
backend for parallel work.

- Argument: a backend needs no threads, no asynchronous I/O and no handling of a cancellation
  arriving mid-request, in Python, C++ or shell. Its purpose is to make a backend simple to
  write, as the owner asked in round 3 and the session confirmed. Under statelessness, a kill loses
  only the request in flight.
- Cost: executors never notify, so they are polled; `executor/wait` answers it.
- Nearest rival: concurrent requests with LSP's cancellation and notifications. Defeated: every
  author would write concurrent code.

### Heavy work as tasks

Thread `thread@backend-protocol@heavy-work-as-tasks`. Work that can take time is never done inside
a backend's process: the backend describes it as a task, which an executor runs. This covers a
study's preparation and the earlier tool's finalisation steps such as an archive. The project
backend answers only cheap questions about metadata. A comparison is a task too, run by ventus
rather than described by a backend (section "Built-in comparisons").

- Argument: work done inside a backend, on the core's host, can be neither placed by the
  scheduler (`goal@campaign-ends-early`) nor reached by a stop through a handle
  (`goal@complete-stop`).
- Nearest rival: the earlier tool's shape, where `prepare` and `finalize` run inside the backend.
  Defeated by the same two goals.

### Messages of the project role

Threads `thread@backend-protocol@project-messages`, `thread@backend-protocol@reference-supply`,
`thread@backend-protocol@study-attachments` and `thread@backend-protocol@artifacts-after-failure`.
A first draft, which later items complete:

| request | answer | when |
| --- | --- | --- |
| `project/studies` | every study: its identity, its labels, and for a skipped study its reason | once per campaign |
| `project/prepare` | the description of the study's preparation task, or none | per study |
| `project/tasks` | the study's tasks, their dependencies and resources: the graph's one dynamic operation | after the preparation |
| `project/artifacts` | the declared artifacts: name, kind, path relative to the run, optional or not, declared comparator and its options, or "not produced" with its reason; and the attachments: name, and a path relative to the run or an error saying why it was not produced | after the study's tasks, a failed task included |
| `project/provenance` | the project's version, and what the options resolved to, such as a binary's path and sha256 | per study |
| `project/reference` | a study's artifacts in a reference the user named, and the version of the project that produced them; ventus copies them into the run | optional capability |

- Argument: the session drafted them in round 1 from the method list of the earlier tool's
  `Backend` protocol, which the closed issue named as the inventory of what a project answers, with
  every expensive step returned as a task (`thread@backend-protocol@heavy-work-as-tasks`). `project/reference` keeps alive the premise of
  `design@ventus@no-reader-for-earlier-tool-records`: a project brings old outputs through its own
  backend. `goal@traceable-verdicts` asks the version of the project that produced each side, so
  the reference side's version comes with it.
- An attachment is a file the record keeps and the report links, and no comparator checks it. One
  the project backend expected and could not find is declared with its error, never left out.
- `project/artifacts` is asked also after a task of the study failed. A declared artifact the study
  did not produce carries "not produced" and its reason; whether that fails the verdict is the
  checks item's verdict rule.
- Argument for the attachments: `goal@durable-record` says "The record holds ventus's own logs and
  those the project declares", and a file whose bytes change on every run, such as an archive, would
  fail byte identity if declared as an artifact. An attachment left out of the answer would leave
  nothing to say it was expected (`argument@backend-protocol@arg-134`).
- Argument for asking after a failure: `goal@strict-verdicts` says "A checked result missing on
  either side is shown, never passed over"; a study whose task failed still has artifacts that explain the
  failure, and an artifact missing for a reason the project backend knows says so
  (`argument@backend-protocol@arg-135`).
- Nearest rival of `project/reference`: none was proposed; how a reference is matched to a campaign
  stays with the checks item. Nearest rival of the attachments: an artifact with a role that is never
  compared. Defeated: a role says how much a comparison counts, and an attachment is never compared,
  the earlier tool's argument (`#archive-attached`). Nearest rival of the "not produced" status: an
  artifact left out of the answer. Defeated: nothing would then tell an artifact that failed from one
  the study has none of.

### Messages of the executor role

Thread `thread@backend-protocol@executor-messages`.

- In `initialize`: capacities per resource, each with a flag saying whether it is oversubscribable,
  and a polling interval, such as 1 second for the local executor and 30 seconds for Slurm.
- `executor/start(task)` returns an opaque handle, any JSON value, which ventus stores.
- `executor/status(handles)`, `executor/kill(handles)` and `executor/wait(handles, timeout)` take
  lists of handles. `executor/wait` answers as soon as any of the handles changes state, or when the
  timeout passes; the simplest executor sleeps, then returns the states.
- States: `queued`, `running`, `ended` with an exit code or a signal, `timed-out`, `undetermined`,
  each with a free sub-state.
- A kill is a request: ventus polls until a final state.
- Any instance must be able to read a task's state from its handle, exit status included; a local
  executor cannot rely on being the task's parent, so a wrapper writes the exit status to a file the
  handle names, for example. What a handle holds stays with `durable-handles`.
- An executor that is itself a scheduler accepts tasks beyond its capacity and reports them
  `queued`; whether ventus then holds tasks back is the cluster item's decision.
- Argument: every scheduler-facing tool the survey read polls and batches its calls
  (`path@ventus@docs/grounding/psij.md`, `path@ventus@docs/grounding/parsl.md`,
  `path@ventus@docs/grounding/snakemake-executor-plugins.md`,
  `path@ventus@docs/grounding/nextflow.md`); PSI/J's local
  executor reports exit code 0 for every reattached job (`argument@backend-protocol@arg-48`),
  and ventus must not count a task as passed when its exit code is lost. `executor/wait` makes the
  delay each executor's own: ventus sends `start` and `kill` to another instance while one waits.
- Nearest rival: an `executor/ended` notification. Defeated by one request at a time, and DRMAA2
  lets notifications drop events, so a notification could be at most a hint to poll.

### The description of a task

Threads `thread@backend-protocol@task-description` and
`thread@backend-protocol@parallel-launch`. A task is described by:

- its argv; the environment variables it adds, with no unsetting: a project that needs a clean
  environment wraps its command, for example in `env -i`;
- its working directory, relative to the run; its stdout and stderr files, relative to the run, so
  they land in the record;
- a walltime;
- its resources, a dictionary with `cores` required, and `processes`, the number of ranks, 1 by
  default, with `cores` counted per process. The project's command launches its own ranks.

A resource name the executor does not declare is reported when the campaign is created, under the
outcome the scheduling item decides. In this first shape, the run directory is visible from every
host where a task runs; file staging becomes a capability of an executor later, decided by the
cluster item.

- Argument: the survey read the need for each field in its sources: the stdout and stderr files
  for the record, a walltime that schedulers need, a stated rule on shared filesystems, and room for
  resource names added later (`argument@backend-protocol@arg-45`). A count of cores does not say whether a task is 8 threads or 8 MPI ranks, and a Slurm executor needs to know. TrioCFD's
  `trust` launches `mpirun` itself, and inside a Slurm allocation `mpirun` takes the allocation it
  is given: an assumption of the session, which the review of this document could not check against
  TRUST's sources.
- Nearest rival: the executor owns the launcher, `mpirun` locally and `srun` on Slurm. Defeated: it
  fights a project that has its own launcher.

### Built-in comparisons

Threads `thread@backend-protocol@comparators-in-core`, `thread@backend-protocol@comparison-as-task`,
`thread@backend-protocol@one-sided-check`, `thread@backend-protocol@display-at-check`,
`thread@backend-protocol@identity-in-core` and, as a rival it keeps ruled out,
`thread@backend-protocol@kind-campaign-options`. ventus's comparators are a library of ventus,
which the core and a service both link. No backend and no role of the protocol takes part in a
comparison: a comparison runs as a task, which an executor runs, whose command starts the `ventus`
binary in a comparison mode. The rules the first discussion decided as protocol messages stay
decisions, as properties of ventus's built-in comparisons:

- a comparison is a task, so that a comparison of large fields is placed by the scheduler and
  reached by a stop (#comparison-as-task);
- it takes the paths of the campaign's side and of the reference's side, either one absent, and an
  output directory, not a run, so that it runs between two kept campaigns; a comparator says
  whether it needs a reference or judges one side alone by a criterion, and every comparator
  accepts an absent side and still writes its display, showing the present side against an empty
  one (#one-sided-check);
- it writes a result file holding a verdict, a summary and a display, the display as static files
  written into the record when the check runs, an HTML fragment and its files, which ventus places
  in the report (#display-at-check);
- an artifact whose project declared no comparator is compared by ventus as byte identity, recorded
  as `ventus/bytes` at ventus's version; a kind has no default comparator (#identity-in-core);
- a comparison depends only on its comparator, its version and the options declared for the
  artifact; no campaign option and no setting from elsewhere loosens it, and a fact it depends on and
  cannot choose, such as an external tool's version, is reported in its result file
  (#kind-campaign-options, ruled out as a campaign option).

This milestone builds none of it. Each of these threads is a decision that no slice builds: the
milestone's last landing records it as a head of the root design home, with its standing argument,
its cost and its nearest rival below (section "Harvest"), and the checks item,
`issue@ventus@checks-and-references`, builds the comparisons and cites the heads; the report item
checks the assumption below.

- Argument for the library: a service compares any two kept campaigns (`goal@campaign-history`,
  `goal@shared-service`), so it needs ventus's comparators as code it links, not as a program a run
  spawns (`argument@backend-protocol@arg-159`, `argument@backend-protocol@arg-168`). A comparison stays a task for the scheduler and the
  stop, as `thread@backend-protocol@heavy-work-as-tasks` argues: a comparison run inside a
  long-lived process would escape both (`argument@backend-protocol@arg-17`).
- Argument for a comparison on paths with either side absent, kept from the first discussion:
  taking paths, not a run, lets a comparison run between two kept campaigns
  (`goal@campaign-history`); the goals' head says each checked result is compared with a reference
  "or judged by a criterion the project declares", and `goal@strict-verdicts` says a checked result
  missing from the reference is shown as new, so a comparison judges one side alone and shows an
  artifact with no reference side (`argument@backend-protocol@arg-136`).
- Argument for display at check time, kept from the first discussion: a report opened from disk
  cannot load the result files, since Chromium refuses `fetch` of `file://` URLs by default; so a
  viewer run when the report is viewed would have to embed the data at check time anyway. **This is
  an assumption from the browser's documented behaviour, never measured in either discussion; the
  report item checks it.** The display is an HTML fragment and its files, which ventus places in
  the report.
- Argument for byte identity in ventus, kept from the first discussion: `goal@strict-verdicts` says
  a checked result agrees with its reference only when identical, unless the project declared a
  looser comparison for that result. Identity in a kind's own terms would let two artifacts with
  different bytes agree with no looser comparison declared, which the goal's sentence rules out; so
  no reading of the goal is taken, and no kind has a default comparator
  (`argument@backend-protocol@arg-74`). Byte identity is no kind: it is the check that applies when
  none is declared. Its cost: a project declares a comparator for every artifact whose bytes change
  from run to run, a PDF with a date for example, or keeps the file as an attachment, which is never
  checked (`thread@backend-protocol@study-attachments`).
- Argument for no setting outside the declaration, kept from the first discussion:
  `goal@strict-verdicts` admits a looser check only where the project declared it for that result,
  so no campaign option and no setting from elsewhere may loosen one; a fact the comparison depends
  on and cannot choose is reported, since `goal@traceable-verdicts` asks that the check name the
  comparison, its version and its options so that it can be reproduced. Its cost: a setting a
  comparison needs is declared as an option for each artifact it applies to, and a fact the
  comparison cannot choose, such as an external tool's version, is only reported in the result
  file.
- Nearest rival of the library: a comparator role kept in the protocol and held by ventus's
  built-ins alone. Defeated: `design@ventus@builtin-through-protocol` says the protocol offers a
  backend of ventus nothing it does not offer an external one, and a role no external backend may
  hold contradicts it (`argument@backend-protocol@arg-168`). Nearest rival of display at check time:
  a viewer run when the report is viewed, defeated by the assumption above. Nearest rival of byte
  identity in ventus: a kind's default comparator that calls itself exact, as in the earlier tool;
  defeated, ventus would trust a claim it cannot check, against the goal's sentence. Nearest rival
  of the rule on settings: campaign options that loosen a comparison
  (`thread@backend-protocol@kind-campaign-options`), defeated, since a campaign option set by `-o`
  is no declaration for an artifact (`argument@backend-protocol@arg-114`). Nearest rival of a
  comparison with either side absent: a comparison of two paths, both present, defeated by the
  criterion that judges one side and the artifact missing from the reference; a second comparison
  that judges one path is defeated, since one comparison with an absent side serves both.

### The source of the protocol

Thread `thread@backend-protocol@protocol-source`. The Rust types of the protocol crate are the
source of the protocol. A JSON Schema and a reference document are generated from them and
committed. Authors in other languages read those; a C++ author can generate types from the schema.
A command of xtask regenerates both (`design@ventus@mechanical-tasks-as-commands`); it runs the
generator through cargo, so that `xtask` does not depend on the protocol crate. A test of
the protocol crate fails when the committed files differ from what the types generate, so the check
runs in the gate `test` (`design@xtask@one-gates-verdict`). The reference document states each
message's meaning as decided, including the rules no type can carry: statelessness, stable study
identities, a handle readable by any instance, no task inheriting the executor's stdio, a resume
comparing provenance, and `project/artifacts` asked after a failed task too.

- Argument: the session proposed the shape in round 1 with no argument beyond it; the record search
  added that generating and checking the files are commands of xtask within the gates
  (`argument@backend-protocol@arg-68`).
- Nearest rivals: a hand-written schema from which the Rust types are generated, or prose only. The
  discussion named them and stated no fact against them; the shape closed on the round-7 word with
  them standing, so a fact that ranks them reopens the thread.

### The protocol crate and its Component

Thread `thread@backend-protocol@protocol-crate`. One library crate, `ventus-protocol`, holds the
messages, the framing, the handshake, the serving loop a backend runs and the supervision the
core runs. The core, the local executor, the shared mock backend and the backend-testing tool use it, as
the session proposed in round 1.
Other projects' Rust backends may link it, with no support before the first release
(`thread@backend-protocol@no-support-before-release`). It is the Component `protocol`, the first
Component besides `xtask`.

- Argument: the owner plans Rust backends in other projects that link ventus's protocol crates;
  one crate gives them the types, the serialisation and a request loop. It becomes an interface
  others consume, so it earns a design head when it is built (`argument@backend-protocol@arg-28`).
- Nearest rival: none was proposed against one crate. Its compatibility question was settled by the
  owner's round-3 word.

### Built-ins through the protocol

Thread `thread@backend-protocol@builtin-through-protocol`. ventus's own backends, the local
executor and the generic study backend, speak the same protocol as external ones. They are written
only against the protocol crate's public backend API, never against the core's internals. They ship
inside the `ventus` binary; ventus starts one by spawning itself in a backend mode, and the manifest
names it `builtin:<name>`. Installing ventus stays one binary. ventus's comparators are no backend
(section "Built-in comparisons").

- Argument, the owner's: upstreaming stays as simple as possible, a Rust backend moving into ventus
  with nearly no work; any protocol feature built for a built-in serves external backends too; one
  binary removes the installation cost. The owner's argument of the first discussion named a kind
  or a comparator as what is upstreamed: since the second discussion a project brings neither, and
  the session's rewrite keeps the argument's subject in a backend, such as a project's executor for
  Slurm written in Rust (`argument@backend-protocol@arg-173`). The session's: every built-in exercises
  the protocol from the first campaign, so a missing message shows in ventus's own work first, the
  failure of premortem item 1 of the split spec.
- Cost: a process and serialisation per built-in.
- Nearest rival: built-ins called in-process through a Rust trait, external backends wrapped to
  fit it. Defeated: the built-ins would never exercise the protocol. One installed program per
  built-in is defeated by the installation cost the owner raised.

### The project manifest

Thread `thread@backend-protocol@project-manifest`. A project names its backends in a TOML
manifest, `ventus.toml`. ventus looks for it in the current directory, then each parent directory;
the nearest one is used, whole, with no merging; `--manifest <path>` names one and skips the search.
ventus prints the path of the manifest it uses before it starts anything. A backend is an argv or
`builtin:<name>`. Relative paths in the manifest are read from the manifest's directory. An optional
key `root` names the project's directory, by default the manifest's; each backend runs in the
project root. ventus copies the manifest as resolved, with its path, into the run's record. A resume
never looks for a manifest: it uses the recorded copy, and compares the names and versions the
backends give in `initialize` with the recorded ones. The format has no version field. Its reader is built with
ventus's first command line, in the graph-engine item; the format earns a design head at this
milestone's last landing (section "Harvest").

- Argument: each invocation stays one short command inside the project, as with Cargo or git; a
  scratch directory holds a small complete manifest; paths read from the manifest's directory give
  the same programs wherever the user stands; the printed path makes a stray manifest visible; the
  recorded copy keeps the record traceable and a resume on the same backends. The first discussion
  also refused two comparators with the same kind and name at start
  (`argument@backend-protocol@arg-131`); since the second discussion no backend declares a
  comparator, and the rule has nothing to judge (`thread@backend-protocol@builtin-comparators-only`).
- Nearest rival: layered manifests merged from several directories. Defeated for now: which setting
  came from which file must be traced, and a merge rule written and tested, while the owner's scratch
  case is served by a small complete manifest; a real need can reopen it.

### Options a backend declares

Thread `thread@backend-protocol@backend-options`. A backend of the project or the executor
role may declare options in its `initialize` reply: each with a name, a type (string, integer,
number, boolean, or a choice among listed values), a default and a one-line description. ventus knows
no option by name. The user sets values in the manifest, `[options.<role>]`, and overrides one for a
campaign with `-o <role>.<name>=<value>`; an option set nowhere takes its default. ventus checks each
value against the declaration before the campaign starts; the backend checks what only it can
know, and refuses at `initialize` with a reason. The values travel in `initialize`. The resolved
values are recorded in the run, defaults included; a resume reuses them and accepts no new ones.
`project/provenance` reports what an option resolved to, such as a binary's path and sha256.
`ventus options` lists the options of the manifest's backends. Options apply to the whole
campaign, never to one study, and hold no secret.

- Argument: the earlier tool's `#executable-choice` worked for one option its core knew by name;
  this is its generic form, which `goal@reuse-across-projects` requires. In `initialize`, every
  instance and every restart gets the values again at no cost.
- Nearest rival: free arguments passed to the backend unparsed. Defeated: ventus could then
  neither check, nor list, nor record them by name. Sending values with every request is defeated:
  it is redundant and lets two requests of one campaign carry different values.

### The environment of a backend

Thread `thread@backend-protocol@backend-environment`. A backend inherits ventus's
environment. The environment is not recorded, since it may hold secrets. The backend reports what
it used through `project/provenance`, and a resume compares the provenance the backend reports,
including a resolved binary's path and sha256, with the recorded one. What follows a difference, a
rerun or a refusal, stays with the resume item. The first discussion's rule that a comparator
backend takes no setting from its environment that can loosen a comparison is now a property of
ventus's built-in comparisons (section "Built-in comparisons").

- Argument: TrioCFD's backend needs the variables TRUST sets, and a secret travels this way.
  ventus cannot force a project backend to use a binary it resolved earlier, but it can refuse to
  mix the two, which replaces the earlier tool's guard of taking the binary from its record.
- Nearest rival: none was proposed beyond the earlier tool's guard, which needs ventus to know the
  binary by name.

### Selection of studies

Thread `thread@backend-protocol@study-selection`. `project/studies` returns every study with an
identity, its labels and, for a skipped study, its reason. An identity names the same study from one
campaign to the next, and the reference document says so to authors. ventus filters the studies by
the user's patterns on identities and labels. The record states both the selection as given and the
resolved list. A resume runs the recorded resolved list, and never resolves the selection again.

- Argument: the selection then works the same way in every project; the history of a study and its
  approvals are keyed by its identity (`goal@campaign-history`, `goal@human-approval`). A selection
  resolved again at resume could pick other studies from a changed project, and
  `goal@resumable-campaigns` asks that a resume never mixes work done on two versions of the project.
- Nearest rival: the backend interprets the selection itself. Defeated: each project would invent
  its own syntax.

### Diagnostics in answers

Thread `thread@backend-protocol@backend-diagnostics`. What a backend tells the user that is not a
failure travels in its answers: a skipped study's reason in `project/studies`, a `warnings` list
beside an artifact in `project/artifacts`. These two are the only sites the discussion decided; a
warning about a study as a whole is a lead for the report item ("Later consequences"). stderr stays
the log, kept in the record. A skipped study is shown in the record and the report with its reason;
whether "skipped" is a verdict of its own or a failure is the checks item's verdict rule, which must
respect the whole clause of `goal@strict-verdicts`: a checked result missing on either side is
"shown, never passed over: one missing from the campaign fails the verdict, unless the project declared it
optional". Whether a skipped study's declared artifacts count as missing from the campaign is Q2 of
`issue@ventus@checks-and-references`, put to the owner.

- Argument: without this, a warning that matters is lost among the debug lines.
- Nearest rival: diagnostics on stderr only, which the argument defeats.

### The term backend

Thread `thread@backend-protocol@backend-term`. A program that ventus talks to over the protocol is a
backend. By the role of its process it is a project backend or an executor backend. The protocol
names the roles `project` and `executor`; the trait of the serving loop is `Backend`. "adapt" stays
only as a verb, for the act: anyone adapts ventus to a project or to computing resources
(`goal@easy-adaptation`) by writing a backend. The goals say "backend" too, on the owner's word of
round 16. Recorded as `design@ventus@backend-term`, which slice 3's harvest rewrote to drop "a kind
of result". The first discussion named a third role, the comparator backend, recorded as
`comparator-backend-term`; the second discussion removed the role, and slice 3's
harvest removed that head (`thread@backend-protocol@builtin-comparators-only`).

- Argument, the owner's: "adapter" is no term that a developer with an average background
  understands at a read, and "backend", the earlier tool's word, is more explicit. The session's
  argument for "comparator backend", D1, approved by the owner by name in round 20
  (`argument@backend-protocol@arg-132`), has no subject since the role left.
- Nearest rival: "adapter", the session's recommendation of round 8. Defeated by the owner's word of
  round 9 that it is no general term. "adaptation", the session's word since the drafting of the
  goals, lost with it.

### The term artifact

Thread `thread@backend-protocol@artifact-term`. What a project backend declares for checking is an
artifact: an output of a study, with its kind and its comparator, both of which ventus provides
(`thread@backend-protocol@builtin-comparators-only`); an artifact of the `verdict` kind is declared
like any other. Slice 3's harvest writes that into `design@ventus@artifact-term`. The design, the protocol, this
document and the issue entries of ventus say "artifact", and the message is `project/artifacts`. The
goals keep the general words: a study produces results, its outputs, and the project declares which of
them are checked; an artifact is a checked result as the project backend declares it. Outputs the
project backend does not declare for checking are not checked. Recorded as
`design@ventus@artifact-term`.

- Argument: the owner's, "result" is too wide, since a project backend does not compare every
  result, but a selected set of artifacts of given kinds with given comparators
  (`argument@backend-protocol@arg-126`). The session's: the design took "result" from the goals,
  which conflated the two (`argument@backend-protocol@arg-129`).
- Nearest rival: "result" in the design too, as the goals say. Defeated by the owner's word of round
  11: they are not the same thing.

### Prior art

Thread `thread@backend-protocol@prior-art-survey`. The projects the survey read are listed in
`path@ventus@docs/grounding/README.md`; it added MCP as the closest prior art to the framing. Its
findings are in `path@ventus@docs/grounding/`, one file per project, and the arguments
`argument@backend-protocol@arg-33` to `argument@backend-protocol@arg-47` relay them. Its notes
for later items: CTest fixtures as prior art for setup and cleanup tasks, for the graph-engine item;
passing a task the ids of the instances it was given, such as GPUs, for the scheduling item;
progress tied to the request that caused it, a capability for later, for the graph-engine item.

### Scope of the milestone

Thread `thread@backend-protocol@milestone-scope`: section "Implementation sequence".

### Support before the first release

Thread `thread@backend-protocol@no-support-before-release`: already recorded, section "What is
already decided".

### No comparator a project brings

Thread `thread@backend-protocol@builtin-comparators-only`. Kinds of artifacts and their comparators
belong to ventus; a project brings none. The comparator role leaves the protocol: no message
declares a comparator, and none asks a backend to compare. A project backend declares each artifact
of a kind ventus provides, and may name one of that kind's comparators and its options. A project's
data that no kind of ventus covers is reduced by its backend to a kind ventus provides; a check that
only the project can run, such as a classifier that is not deterministic, is run on the project's
side and reported through the `verdict` kind (next subsection). Which kinds ventus ships, and the
contract of a kind, are the checks item's. Slice 3's harvest records it as a head of the root's
design home, on the argument below. That it is a design decision and not a goal was the session's
default G1 of the goal review, which the owner approved: no ground of the head, it goes in the
harvest's commit message (`primer@design-heads`).

- Argument: `goal@campaign-history` asks ventus to compare any two kept campaigns; a comparator that
  only the project holds cannot run between two campaigns kept on a service, so every artifact of a
  project's own kind would escape that goal (`argument@backend-protocol@arg-148`). The argument
  covers a comparator run only in a project's local campaigns too, as soon as a service keeps them,
  which is why the head binds both sides (`argument@backend-protocol@arg-166`). The owner feared,
  as no expert of such projects, that letting public users run the code of their own comparators on
  a shared service might be a security risk hard to manage without a dedicated maintenance team
  (`argument@backend-protocol@arg-143`), and argued that dropping the comparator backend
  removes a large part of the protocol, server side and project side
  (`argument@backend-protocol@arg-145`). The earlier tool made the same choice: its kinds and
  comparators belong to it, "it never brings its own"
  (`path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 1447 to 1450 on `next`), and its four
  kinds cover what TrioCFD checks today (`argument@backend-protocol@arg-147`).
- Cost: a project whose data no kind of ventus covers reduces it locally, and a comparison against a
  much older campaign then needs the reduced form to have been kept then. The owner judged that the
  kinds of ventus can be varied enough that most data reduces to one of them without a significant
  loss (`argument@backend-protocol@arg-144`): the owner's report, open to challenge, and the
  re-entry of `thread@backend-protocol@sandboxed-comparators`.
- Nearest rival: comparators a project brings, run only in its local campaigns, their results
  stored and shown by a service (`thread@backend-protocol@client-side-comparators`). Defeated: a
  pair of kept campaigns that no local run compared can never be compared, which fails
  `goal@campaign-history`. The first discussion's shape, `thread@backend-protocol@comparator-role`,
  is reversed by this thread. Comparators of a project compiled to WebAssembly and run in a sandbox
  are parked, not defeated (`thread@backend-protocol@sandboxed-comparators`): they meet both
  "compares any two" and a project's comparisons of its own, at the cost of languages that compile
  to WebAssembly only, of comparators of field formats that link C libraries, such as MED or VTK,
  being hard to port, and of a sandbox, a security surface maintained alone
  (`argument@backend-protocol@arg-152`). No comparator a project brings, over that shape, is a
  fork's choice: the session ranked the cost of maintaining that sandbox alone above the cost of a
  project reducing its data locally, which no goal ranks, and the owner approved parking it, in
  discussion 2, round 2. The cost of the sandbox rests on the owner's report, which judged a
  project's code run on the service too large a security surface to maintain alone, and found the
  WebAssembly refinement probably to reduce it significantly (`argument@backend-protocol@arg-143`,
  `argument@backend-protocol@arg-156`). The head states the choice in this weak form, and names the
  re-entry, cause P1.

### The `verdict` kind

Thread `thread@backend-protocol@project-verdict-kind`. ventus provides a kind, `verdict`, through
which a project reports the outcome of a check of its own, run on the project's side: the outcome,
the name, the version and the options of the check that produced it, and an optional details file.
A service cannot apply such a check again to an older campaign: it shows the recorded verdict and
the check that gave it. Two kept campaigns are compared, for a `verdict` artifact, by their
recorded outcomes, as `criterion@backend-protocol@compares-any-two` reads that criterion. A
project backend declares an artifact of the `verdict` kind like any other. This milestone builds
nothing of it: its last landing records it as a head of the root design home
(section "Harvest"), and its contract stays the checks item's, a lead in its entry.

- Argument: a bare boolean would fail `goal@traceable-verdicts`, which asks for the criterion used
  "at which version and with which options"; naming the check, its version and its options restores
  them, with no project code run by ventus (`argument@backend-protocol@arg-149`, which quoted the
  goal up to "at which version"; the options were added at the review of this revision, on the
  goal's words). The owner approved it as the shape the owner had in
  mind, in discussion 2, round 2. The earlier tool recorded the same need as missing: "the criteria
  and verdicts of the study methodology: a study's own statement of what it checks, and whether that
  check passes" (`path@elsewhere@tools/vnv-pipeline/open-issues/comparators-beyond-pixels.md`, lines
  22 to 23 on `next`).
- Nearest rival: a plain boolean artifact, the owner's first wording in discussion 2, round 1.
  Defeated by `goal@traceable-verdicts`, as above.

### The shared service

Threads `thread@backend-protocol@server-tenancy`, `thread@backend-protocol@hosted-instance`,
`thread@backend-protocol@ingest-sources` and `thread@backend-protocol@early-archive-server`. Their
shapes are not this milestone's to build, and each has its home:

- one deployment of ventus serves many projects, people and groups, each person acting only within
  their access: `goal@shared-service`, written by the goal review of discussion 2, rounds 4 to 8;
- running a public hosted instance, with quotas and subscriptions, is the owner's plan, undecided,
  and no goal of the software: a lead in `issue@ventus@history-and-approval-server`;
- only the ventus runner uploads to a service, started by CI or by hand with a token given as a
  secret; the upload interface is not documented for other tools: a decision no work implements,
  which the milestone's last landing records as a head of the root design home (section "Harvest"),
  and which the same entry cites;
- the service gets no plan document now; its issue entry holds the leads, and the roadmap moves it
  to right after `issue@ventus@generic-study-backend`, once a local campaign runs end to end with
  real checks and a report.

- Argument for the hosted instance as a plan: a goal binds every later design decision, and
  subscriptions as a goal would make billing a requirement of the software
  (`argument@backend-protocol@arg-146`, `argument@backend-protocol@arg-154`). Argument for no
  service now: what it stores, the record, the checks and the report, is not designed yet, a spec
  written now would be written again, and what is useful now is the constraints a service puts on
  the earlier items, written as leads (`argument@backend-protocol@arg-158`). The earlier tool refused
  an archive server "before the shape of a campaign's data has settled"
  (`path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 77 to 80 on `next`).
- Nearest rivals: the hosted instance as a goal, defeated as above; a documented upload interface,
  which would be a second product with a public interface of its own, against the owner's answer of
  discussion 2, round 2 (`argument@backend-protocol@arg-153`, `argument@backend-protocol@arg-155`);
  a spec of the service written now, defeated as above.

### The slice that lands one role per process

Thread `thread@backend-protocol@role-removal-slice`: section "Implementation sequence", slice 3, and
section "Order rationale".

## Mapping tables

**What the serving loop does with each line it reads.** A total function over every line a
backend can receive, judged in the order of the rows: the first row that matches applies. Before
the rows, the line's ending is removed: its newline, then one carriage return before it, since
Windows is in scope and Python's text mode there writes CRLF. Codes -32700 and -32600 to -32603 are
the ones JSON-RPC 2.0 defines, with the `message` that its specification names, and each is used in
the meaning the specification gives it: -32600 for a value that is no valid Request object, and
-32603, "Internal JSON-RPC error", for an internal error of the server, the backend (section
"Readings"). -32002 is LSP's ServerNotInitialized, as the survey reported
(`argument@backend-protocol@arg-36`). -32001 is the session's choice at assembly, -32003 the
session's choice at the repair of this document's review, and -32004 the session's choice at slice
1's design audit, all within the range -32000 to -32099 that JSON-RPC 2.0 leaves to
implementation-defined server errors; the discussion fixed only the data of -32001. Each `message`
is the fixed phrase of the table. An error answers with the request's `id`, or with a null `id`
where the line yields none.

A line is empty when nothing is left once its ending is removed; a line of whitespace only is not
one JSON value, since RFC 8259 reads a JSON text as one value between optional whitespace, and
falls under row 2. A last line that ends at the end of the input with no newline is judged like
any other. A request envelope is a JSON object that JSON-RPC 2.0 reads as a Request object: the
member `jsonrpc` exactly "2.0", `method` a string, `params` absent, an object or an array, and `id`,
where present, a string, a number or null; a value that misses any of these is no request envelope
(row 3). An `id` of null makes a request, not a notification, since the specification calls a
notification a Request object with no `id` member. Members beyond these are not judged, the
session's choice, and neither are members of the params of `initialize` beyond those its type
declares. The data of rows 13 and 14 is a string saying why, the text of the handler's
`HandlerError` (`path@protocol@src/serve.rs`), so that ventus records why a backend refused or failed.
Rows 9 and 10 are slice 4's, which `design@protocol@error-codes` now holds, row 9 split from row 7
when the version came to be compared before the rest of the params
(`design@protocol@version-before-params`); the comments of
`path@protocol@src/serve.rs` and the names of the tests of `path@protocol@tests/serve.rs` follow
this table's numbering.

Points the table decides beyond its rows, set at slice 1's design audit and its review. Two follow
from the specification's words; the others are points the specifications leave open, each the
session's choice, since ventus is the one client and none of them, but its integer ids, is a case
it sends:

- `params` of null is no request envelope (row 3): JSON-RPC 2.0 section 4.2 asks a structured value
  where `params` is present, and null is none.
- A handler's result of null is written as the member `result` with the value null: section 5
  requires `result` on success, and `id` in every response.
- An `id` is answered with the JSON value the loop read. ventus sends integer ids, which are echoed
  exactly; a number the JSON library reads with a loss of precision is echoed as read, which RFC
  8259 section 9 permits by letting a parser limit the range and precision of numbers.
- A line the JSON library refuses at one of its limits, a value nested 128 levels deep or more,
  the request object counting as one, or a number beyond the range it reads, is refused as row 2: RFC 8259 section 9 lets a
  parser set such limits. A result the backend returns is written at any depth, so a result nested
  that deep cannot be read back by a reader with the same limit.
- The params of `initialize` are named, an object: params given by position, an array, hold no
  member `protocol` (row 7), since the reference document names each field, and an array's meaning
  would change with every field a later slice adds.
- A member named twice in one object takes its last value, as the JSON library reads it; RFC 8259
  leaves the behaviour open.
- A byte order mark before a line, and a string holding an escaped lone surrogate, are refused as row
  2: RFC 8259 forbids a sender to add the first and lets a parser refuse the second, and ventus
  sends neither.
- An object of JSON-RPC 1.0, with no member `jsonrpc`, is no request envelope (row 3), since the
  envelope asks `jsonrpc` to be exactly "2.0"; section 3 of JSON-RPC 2.0 only suggests that a server
  consider handling one.
- A method whose name begins with `rpc.` is judged like any other method.
- A line has no bound on its length; row 2 quotes it whole.

| order | the line | answer | code | `message` | data |
| --- | --- | --- | --- | --- | --- |
| 1 | empty | none: the line is skipped | - | - | - |
| 2 | not valid UTF-8, or not one JSON value | error, null `id` | -32700 | `Parse error` | the line without its ending, as a string, decoded with U+FFFD replacing each invalid sequence |
| 3 | a JSON array, a batch; or a value that is no request envelope, a response object included | error, null `id` | -32600 | `Invalid Request` | none |
| 4 | a notification, a request with no `id` | none: neither answered nor passed to the backend, since no message of the protocol is a notification | - | - | - |
| 5 | before a successful `initialize`, any method but `initialize`, an unknown one included | error | -32002 | `Not initialized` | none |
| 6 | `initialize` after a successful one | error | -32004 | `Already initialized` | none |
| 7 | `initialize` whose params are not an object holding a string member `protocol`, judged before any comparison of versions | error | -32602 | `Invalid params` | none |
| 8 | `initialize` with a protocol version other than the crate's | error, and the loop stays uninitialised | -32001 | `Protocol version refused` | `supported`, `requested` |
| 9 | `initialize` whose params do not otherwise decode (slice 4) | error | -32602 | `Invalid params` | none |
| 10 | `initialize` with an option value the backend refuses (slice 4) | error, and the loop stays uninitialised | -32003 | `Option refused` | `option`, `reason` |
| 11 | `initialize` otherwise | the backend's reply | - | - | - |
| 12 | any other method, which the loop passes to the backend's handler: a method it does not serve | error | -32601 | `Method not found` | none |
| 13 | the same: params that do not match the method's type | error | -32602 | `Invalid params` | a string saying why |
| 14 | the same: the handler failed while answering | error | -32603 | `Internal error` | a string saying why |
| 15 | the same: the handler answered | the result | - | - | - |

A write that fails, a broken pipe for instance, ends the loop, which returns an error; nothing is
answered.

**The stop sequence, per platform.** The waits are durations slice 2 chooses and states.

| step | Unix | Windows |
| --- | --- | --- |
| 1 | close stdin | close stdin |
| 2 | wait | wait |
| 3 | ask to terminate: SIGTERM | skipped: no request exists beyond closing stdin |
| 4 | wait | skipped with step 3 |
| 5 | end forcibly: SIGKILL | end forcibly: TerminateProcess |

**Each message, and the later item that builds its behaviour.** This milestone builds the types of
every message, and of `initialize` the behaviour of the version, the role, the capabilities, the
name and the version; the rest is built where this table says. No message carries a comparison:
ventus's built-in comparisons are the checks item's (section "Decided design", "Built-in
comparisons").

| message or declaration | the item that builds its behaviour |
| --- | --- |
| `initialize`: version, capabilities, name and version | this milestone, slices 1 and 2 |
| `initialize`: one role per process, the value `role` | this milestone, slice 3 |
| `initialize`: the option declarations and values, as types, and a backend's refusal of a value, -32003 | this milestone, slice 4 |
| `initialize`: options checked by ventus, `-o`, `ventus options` | graph-engine item |
| `project/studies`, the filtering by patterns | graph-engine item |
| `project/studies`, stable identities | history item |
| `project/studies`, skip reasons: the verdict of a skipped study | checks item; its display, report item |
| `project/prepare`, `project/tasks` | graph-engine item |
| `project/artifacts` | run-record item, for the declarations and the attachments recorded; checks item, for their comparisons, optional artifacts and artifacts not produced; graph-engine item, for asking it after a failed task too; report item, for linking the attachments |
| `project/provenance` | run-record item, for the version recorded; resume item, for its comparison at resume |
| `project/reference` | checks item |
| the answers of a built-in project backend | generic-study item |
| executor capacities and polling interval | graph-engine item; scheduling item, for the use of the oversubscribable flag and the outcome for an unknown resource name |
| `executor/start`, `executor/wait` | graph-engine item, local executor; cluster item, Slurm |
| `executor/status` | graph-engine item; resume item, for the reattach |
| `executor/kill` | graph-engine item, stop from the terminal; resume item, the stop of every task; cluster item, queued jobs |
| the task description | graph-engine item; cluster item, file staging; scheduling item, resources |

**Each thread of the split spec this design settles or carries, and where it now stands**, for
`issue@ventus@vnv-pipeline-inventory`.

| split spec thread | where it now stands |
| --- | --- |
| `lsp-like-protocol` | settled by `thread@backend-protocol@transport-framing`: JSON-RPC over stdin and stdout with an `initialize` exchange, framed one message per line instead of LSP's header |
| `version-negotiation` | settled by `thread@backend-protocol@version-exchange`: no negotiation, an exact version refused otherwise |
| `command-description` | settled by `thread@backend-protocol@task-description` for a first shape, the run directory visible from every host; declared files stay with the cluster item |
| `resource-vector` | settled by `thread@backend-protocol@task-description` and `thread@backend-protocol@parallel-launch`: a dictionary with `cores` required, and `processes` |
| its survey thread, of the same name as this document's | ran: `thread@backend-protocol@prior-art-survey` |
| `process-backends` | carried: backends run as separate processes (`thread@backend-protocol@backend-lifecycle`), built-ins included (`thread@backend-protocol@builtin-through-protocol`) |
| `durable-handles` | its requirement settled by `thread@backend-protocol@executor-messages`: any instance reads a task's state, exit status included, from its handle; what a handle holds stays with the graph-engine and resume items |
| `unschedulable-modes`, its two unruled details | the first, oversubscription per resource declared by the executor: the protocol carries only the oversubscribable flag in the declared capacities, and its use stays with the scheduling item; the second, an oversized task runs alone on that resource, is untouched and stays with the scheduling item |
| the split spec's premortem item 5, its remainder | a resource name the executor does not declare is reported at creation, under the outcome the scheduling item decides |
| `policy-placement` | stays open with the cluster item: `thread@backend-protocol@executor-messages` lets an executor that schedules report tasks `queued` and decides nothing more |

## Losing alternatives

**Reversed threads**, each reversed by a thread of the second discussion.

- `thread@backend-protocol@comparator-role`, kinds of artifacts adapted as a third role of the
  protocol, reversed by `thread@backend-protocol@builtin-comparators-only`. The fact that decided
  it: a comparator only the project holds cannot run between two campaigns kept on a service, which
  fails "compares any two" of `goal@campaign-history`; with the owner's hedged concern over the
  security of a project's code run on a shared service.
- `thread@backend-protocol@backend-roles`, several roles per process, reversed by
  `thread@backend-protocol@roles-per-program`. The fact that decided it: its one argument, a
  project's comparators held beside its project backend, left with the comparator role, and the
  owner saw little reason to bundle the two remaining roles, finding them fairly orthogonal.

**Ruled-out threads.**

- `thread@backend-protocol@reuse-argument-for-kinds` lost to
  `thread@backend-protocol@comparator-role`, which kept its shape on another ground. The fact that
  decided it: the owner's round-2 word that reusing another project's comparator is that project's
  decision and does not bear on the design. Since the second discussion the role it argued for is
  reversed, so the thread has no subject left: it stays in the deliberation only.
- `thread@backend-protocol@kind-campaign-options` lost to
  `thread@backend-protocol@backend-options` restricted to the project and executor roles. The
  fact that decided it: `goal@strict-verdicts` admits a looser comparison only where the project
  declared it for that result. Since the second discussion it stands as a property of ventus's
  built-in comparisons: no campaign option loosens one (section "Decided design", "Built-in
  comparisons"), and it is judged with them by the checks item.
- `thread@backend-protocol@client-side-comparators`, comparators a project brings run only in its
  local campaigns, lost to `thread@backend-protocol@builtin-comparators-only`. The fact that decided
  it: a pair of kept campaigns that no local run compared together can never be compared, which
  fails `goal@campaign-history`; it would also keep the comparator role in the protocol.

**Rivals defeated inside a thread**, each with the thread it lost to and the fact that decided it.

| rival | lost to | the fact that decided it |
| --- | --- | --- |
| LSP's `Content-Length` framing | `thread@backend-protocol@transport-framing` | each author writes a header parser; LSP libraries would bring LSP's types |
| gRPC, as go-plugin uses | `thread@backend-protocol@transport-framing` | code generation in every language fails `criterion@backend-protocol@no-sdk-needed` |
| one process per call | `thread@backend-protocol@transport-framing` | only a process's parent receives its exit status, so every end of a task becomes a poll; the review before the merge of slice 1 found this true of the kept executor design too, and the rejected entry `rejected@protocol@process-per-call` gives the narrower reason that holds |
| JSON-RPC batches | `thread@backend-protocol@transport-framing` | MCP removed JSON-RPC batching |
| flags over versions, as DAP and LSP | `thread@backend-protocol@version-exchange` | old clients working is the goal `design@ventus@no-compatibility-before-release` rejects |
| one program per role | `thread@backend-protocol@roles-per-program` | it would forbid a backend's author to ship one binary that serves either role, chosen by its argv, a constraint no check needs, since the protocol sees processes, not programs; ventus's own built-ins, one binary self-spawned in a backend mode (section "Built-ins through the protocol"), are one instance; the first discussion's ground, that a project's own kinds would need a second program, left with the comparator role; whether its `rejected` entry stays or leaves is D2 |
| several roles per process | `thread@backend-protocol@roles-per-program` | its one argument, a project's comparators beside its project backend, left with the comparator role, and the owner saw little reason to bundle the two remaining roles, finding them fairly orthogonal; judged as a `rejected` entry at slice 3's harvest |
| an LSP-style `shutdown` request | `thread@backend-protocol@backend-lifecycle` | a stateless backend has no work to finish before it exits |
| the stop by SIGTERM and SIGKILL only | `thread@backend-protocol@backend-lifecycle` | Windows is in scope and has no SIGTERM |
| sessions with state | `thread@backend-protocol@stateless-backends` | every restart of ventus or of a backend becomes a protocol problem |
| concurrent requests with cancellation and notifications | `thread@backend-protocol@one-request-at-a-time` | every author would write concurrent code |
| a local executor whose handle keeps only a PID | `thread@backend-protocol@executor-messages` | after a reattach it loses the exit code: PSI/J's local executor, which keeps only a PID, reports exit code 0 for every reattached job (`argument@backend-protocol@arg-43`, measured by `argument@backend-protocol@arg-48`) |
| `executor/status` and `executor/kill` taking one handle each | `thread@backend-protocol@executor-messages` | PSI/J, Parsl, Snakemake and Nextflow all batch their status and cancel calls, to spare the scheduler (`argument@backend-protocol@arg-42`) |
| the notification `executor/ended` | `thread@backend-protocol@executor-messages`, absorbed by `thread@backend-protocol@one-request-at-a-time` | backends send no notification; DRMAA2 lets notifications drop events |
| reading the polling delay as outside `goal@campaign-ends-early` | `executor/wait` in `thread@backend-protocol@executor-messages` | a core idle until the next poll is a loss of placement; `executor/wait` removes the delay |
| `prepare` and `finalize` run inside the backend | `thread@backend-protocol@heavy-work-as-tasks` | such work escapes the scheduler and the stop |
| unsetting environment variables | `thread@backend-protocol@task-description` | a project wraps its command, for example in `env -i` |
| refusing an unknown resource name at creation | `thread@backend-protocol@task-description` | the outcome is the scheduling item's to decide among those of `unschedulable-modes` |
| the executor owns the launcher | `thread@backend-protocol@parallel-launch` | it fights a project that has its own launcher |
| WebAssembly plug-ins | `thread@backend-protocol@comparator-role`, then none | in the first discussion, "any language" of `goal@easy-adaptation` would have meant only languages that compile to WebAssembly; that goal no longer covers comparisons, so the defeat no longer holds, and the shape is parked as `thread@backend-protocol@sandboxed-comparators` |
| kinds declared apart from their comparators, a collision refused per kind | `thread@backend-protocol@comparator-role` | a kind carries nothing but a name, a kind with no comparator checks nothing, and a project could not add a comparator to a built-in kind (the owner's round 10, `argument@backend-protocol@arg-128`); without a subject since the second discussion, since no project declares a kind or a comparator |
| a comparison taking two paths, both present | `thread@backend-protocol@one-sided-check` | a criterion judges one side, and an artifact missing from the reference is shown as new; a property of built-in comparisons since the second discussion |
| a second comparison that judges one path | `thread@backend-protocol@one-sided-check` | one comparison with an absent side serves both the criterion and the display with no reference |
| an attachment declared as an artifact with a role never compared | `thread@backend-protocol@study-attachments` | a role says how much a comparison counts, and an attachment is never compared; byte identity would fail an archive |
| an artifact not produced left out of the answer | `thread@backend-protocol@artifacts-after-failure` | nothing would tell an artifact that failed from one the study has none of |
| the comparison run inside a long-lived process, a comparator backend's in the first discussion, not as a task | `thread@backend-protocol@comparison-as-task` | a comparison of large fields would escape the scheduler and the stop |
| a viewer run when the report is viewed | `thread@backend-protocol@display-at-check` | a report opened from disk cannot fetch result files (an assumption, unmeasured) |
| a kind's default comparator that calls itself exact | `thread@backend-protocol@identity-in-core` | `goal@strict-verdicts` lets checked results agree only when identical unless a looser comparison is declared |
| a hand-written schema, or prose only | `thread@backend-protocol@protocol-source` | no fact was stated against them; the shape closed on the round-7 word |
| design only, building nothing until the graph-engine item | `thread@backend-protocol@milestone-scope` | the independent test backend checks `criterion@backend-protocol@no-sdk-needed` against real code only if the crate is built |
| a test backend in Python, using Python's standard library alone | `thread@backend-protocol@milestone-scope` | the owner's word of round 8: the project is kept in Rust, and a Rust backend that links no crate of ventus achieves nearly the same. On one point it discriminated better: a Python author knows no serde convention, so a reference that only a serde user understands could not pass A2 through its author's habits; the Rust backend's use of `serde_json::Value` only is the mitigation |
| built-ins in-process through a Rust trait | `thread@backend-protocol@builtin-through-protocol` | the built-ins would never exercise the protocol |
| one installed program per built-in | `thread@backend-protocol@builtin-through-protocol` | the installation cost the owner raised |
| flags on every invocation | `thread@backend-protocol@project-manifest` | fails the simple invocation the owner wants |
| environment variables naming the backends | `thread@backend-protocol@project-manifest` | invisible in the project's files, lost from one shell to the next |
| a manifest at one fixed path, the project root | `thread@backend-protocol@project-manifest` | fails the owner's scratch-directory case |
| layered manifests, merged | `thread@backend-protocol@project-manifest` | tracing and a merge rule, while a complete scratch manifest serves the case; reopened by a real need |
| a `ventus/` namespace for built-in kinds | `thread@backend-protocol@project-manifest` | upstreaming a kind would rename it and change every declaration that uses it; without a subject since the second discussion, since every kind is ventus's |
| reading a changed manifest at resume as "the project changed" | `thread@backend-protocol@project-manifest` | a resume never looks for a manifest, which removes the question |
| option values sent with every request | `thread@backend-protocol@backend-options` | redundant, and two requests of one campaign could carry different values |
| free arguments passed unparsed | `thread@backend-protocol@backend-options` | ventus could neither check, list nor record them by name |
| the backend interprets the selection | `thread@backend-protocol@study-selection` | each project would invent its own syntax |
| "adaptation", the session's word for a program ventus talks to | `thread@backend-protocol@backend-term` | the owner's word of round 9, "backend" everywhere; the owner found "backend", the earlier tool's word, more explicit; judged as a `rejected` entry at slice 1's harvest |
| "adapter", the session's recommendation of round 8 | `thread@backend-protocol@backend-term` | the owner's word of round 9: no term a developer with an average background understands at a read; judged as a `rejected` entry at slice 1's harvest |
| "plugin" | `thread@backend-protocol@backend-term` | it suggests code loaded inside ventus's process, which the design rejects (`argument@backend-protocol@arg-140`); the owner's word of round 9, "backend" everywhere; judged as a `rejected` entry at slice 1's harvest |
| "kind backend", for the third role | `thread@backend-protocol@backend-term` | the owner's word of round 9 that it reads poorly; without a subject since the second discussion removed the third role, so no harvest judges it |
| "artifact backend", for the third role | `thread@backend-protocol@backend-term` | it reads as a program that produces artifacts, while the backend declares only comparators (the session's choice, D1, approved by the owner by name in round 20); without a subject since the second discussion removed the third role, so no harvest judges it |
| "artifact provider", for the third role | `thread@backend-protocol@backend-term` | in LSP a provider is a capability inside one server, not a backend of its own, and two words for one concept would follow (the session's choice, D1, approved by the owner by name in round 20); without a subject since the second discussion removed the third role, so no harvest judges it |
| "result", the goals' word, for what a project backend declares for checking | `thread@backend-protocol@artifact-term` | the owner's word of rounds 10 and 11: a project backend checks a selected set of artifacts, not every result; judged as a `rejected` entry at slice 4's harvest |
| a comparator role held only by ventus's built-ins | `thread@backend-protocol@comparators-in-core` | `design@ventus@builtin-through-protocol`: the protocol offers a backend of ventus nothing it does not offer an external one |
| a plain boolean artifact for a project's own check | `thread@backend-protocol@project-verdict-kind` | `goal@traceable-verdicts` asks for the criterion used and its version |
| running a public hosted instance as a goal of the software | `thread@backend-protocol@hosted-instance` | a goal binds every later decision, and subscriptions would make billing a requirement of the software |
| an upload interface documented for any tool | `thread@backend-protocol@ingest-sources` | the owner's answer of discussion 2, round 2: only the ventus runner uploads; a documented interface would be a second product with a public interface of its own |
| a spec of the service written now | `thread@backend-protocol@early-archive-server` | what the service stores is not designed yet, so the spec would be written again |
| the role change folded into the role-messages slice, the session's first draft | `thread@backend-protocol@role-removal-slice` | the design homes would state the comparator role for the whole of the largest slice, in divergence from this document |

## Readings

The work implements JSON-RPC 2.0, as its specification at https://www.jsonrpc.org/specification
states it: the request, the response, the notification, the error object, and the error codes it
defines, -32700, -32600, -32601, -32602 and -32603, with -32000 to -32099 left to implementation-defined
server errors. Its departure from that specification: no batch is accepted; a batch that is not
empty is answered by one error -32600, where section 6 asks for an array of responses
(`thread@backend-protocol@transport-framing`). Beside it, a restriction on a point the
specification leaves open: a backend sends no notification and no request
(`thread@backend-protocol@one-request-at-a-time`). The discussion did not decide whether ventus
sends notifications; no message of this design is one. The serving loop neither answers one, as
section 4.1 asks: "The Server MUST NOT reply to a Notification", nor passes one to the backend (the
first table of "Mapping tables", row 4): the second half is the protocol's own restriction, since
section 4.1 forbids only the reply, and the protocol defines no notification for a backend to act
on. The code -32603 is read as an internal error of the server, which a backend is:
section 5.1 calls it "Internal JSON-RPC error", words that admit an error inside the JSON-RPC server
as well as one of its JSON-RPC layer alone; the serving loop answers it when the backend's handler
fails (row 14). A second `initialize` is a valid Request object, so it is answered by a code of the
implementation-defined range, -32004, not by -32600, which section 5.1 defines as "The JSON sent is
not a valid Request object." (row 6).

RFC 8259, section 7: the control characters U+0000 to U+001F inside a string must be escaped, so a
string holds no raw newline; and section 2 lets a writer put no whitespace between tokens. A message
written with no insignificant whitespace, compact JSON, therefore holds no raw newline, and in
UTF-8 the byte 0x0A encodes only U+000A. The line framing rests on these two readings together: a
line is split on the byte 0x0A alone.

Each reading is recorded in the design home of the Component `protocol` at the harvest of the slice
that builds it: every one of them at slice 1's.

## Premortem

The causes of the first discussion as the session gave them, verbatim, each with the thread it
stresses and its verdict. Causes 1 to 7 are from round 3, cause 8 from round 4, cause 9 from round
6. The causes of the second discussion, P1 to P5, follow them.

1. "**Byte identity becomes the reason projects declare loose comparisons everywhere.** Many results
   contain dates, so a project declares a loose comparator on most results and strictness is lost
   in practice. Stresses #identity-in-core. A cause for the harvest, to be judged as a tripwire."
   Thread: `thread@backend-protocol@identity-in-core`. Verdict: named as a cause to judge as a
   tripwire on the head of #identity-in-core, at the harvest that records that head. Since the
   second discussion that harvest is the checks item's, which designs ventus's built-in comparisons;
   the cause is a lead in its issue entry.
2. "**Statelessness is too costly for a large project.** TrioCFD's adaptation re-reads hundreds of
   studies on every request. Stresses #stateless-adaptations. A cause for the graph-engine item,
   which first measures a real adaptation." Thread:
   `thread@backend-protocol@stateless-backends`. Verdict: a cause for the graph-engine item,
   a lead in its issue entry.
3. "**Built-ins drift from the protocol,** through shortcuts into ventus's internals. Stresses
   #builtin-through-protocol. Becomes a check of the step that builds the first built-in: its crate
   depends on the protocol crate only, as `cargo tree` shows." Thread:
   `thread@backend-protocol@builtin-through-protocol`. Verdict: a claim of the step that builds
   the first built-in, in the graph-engine item; recorded in "Later consequences" and a lead in
   that item's issue entry.
4. "**The generated schema cannot be used outside Rust:** the way serde encodes enums is unreadable
   to a C++ or Python author. Stresses #protocol-source. Acceptance criterion A2 below." Thread:
   `thread@backend-protocol@protocol-source`. Verdict: becomes the acceptance criterion
   `acceptance@backend-protocol@a2-reference-document-alone`. Since round 8, its author writes in
   Rust, where a serde user could read serde's encoding of an enum out of habit: the independent test
   backend uses `serde_json::Value` only, with no derive and no type that mirrors a type of ventus,
   so that an encoding the reference document does not state fires A2 as it would for a C++ or
   Python author (`argument@backend-protocol@arg-125`).
5. "**An adaptation prints to stdout by mistake,** a debug `print` for example, and the stream is
   corrupt. Stresses #transport-framing. This failure is loud, not silent: it becomes a claim of the
   step that builds the supervision, an error that names the adaptation and quotes the offending
   line." Thread: `thread@backend-protocol@transport-framing`. Verdict: a claim of slice 2,
   `spec@backend-protocol@backend-supervision`.
6. "**The stop does not work on Windows.** Stresses #adaptation-lifecycle. A cause for the
   graph-engine item." Thread: `thread@backend-protocol@backend-lifecycle`. Verdict: a cause
   for the graph-engine item, a lead in its issue entry.
7. "**Waiting dominates campaigns of many short tasks.** Stresses #executor-messages and
   #one-request-at-a-time. A cause for the graph-engine item, which can measure the delay between a
   task's end and its dependent's start." Threads: `thread@backend-protocol@executor-messages`,
   `thread@backend-protocol@one-request-at-a-time`. Verdict: a cause for the graph-engine item,
   a lead in its issue entry.
8. "**A stray `ventus.toml` in a parent directory is picked up.** It stresses #project-manifest. The
   failure is visible, since ventus prints the manifest's path before starting, so it is no
   tripwire. It is a claim of the step that builds the reader, in the graph-engine item." Thread:
   `thread@backend-protocol@project-manifest`. Verdict: a claim of the step that builds the
   reader, in the graph-engine item, a lead in its issue entry.
9. "Premortem cause 9 follows: a project renames its studies and their history breaks. It stresses
   #study-selection, and is left for `issue@ventus@history-and-approval-server`." Thread:
   `thread@backend-protocol@study-selection`. Verdict: a cause for the history item, a lead in
   its issue entry.

The causes of the second discussion, as the session gave them in discussion 2, round 9, after
the search: "Suppose this shipped and failed. These are the most plausible causes". None becomes a
tripwire now: the decisions they stress are not built, and the harvest that records each judges it.

- **P1.** "A project needs a kind no built-in covers (field data in MED or lata), and reducing it
  locally loses a comparison it needs." Thread: `thread@backend-protocol@builtin-comparators-only`.
  Verdict: it arrives as a request, so it is not silent and needs no tripwire; it is the re-entry of
  the parked `thread@backend-protocol@sandboxed-comparators`.
- **P2.** "Projects push every format upstream, and the built-in kinds become a maintenance load."
  Thread: `thread@backend-protocol@builtin-comparators-only`. Verdict: it arrives as requests; a
  lead in the checks item's issue entry: its kinds need a stated bar for admission.
- **P3.** "Projects route most checks through the `verdict` kind, which hides comparisons from
  "compares any two"." Thread: `thread@backend-protocol@project-verdict-kind`. Verdict: a lead in the
  checks item's issue entry, which designs the kind's contract; judged as a tripwire at the
  milestone's last landing, which records the head of the thread.
- **P4.** "A service and a runner at different comparator versions read each other's stored
  comparisons." Thread: `thread@backend-protocol@comparators-in-core`. Verdict: a lead for the
  history item, the earlier tool's rule that a stored result is read only by the comparator, at the
  version, that wrote it; `issue@ventus@history-and-approval-server` already holds it.
- **P5.** "A comparison task must start `ventus` on the executor's host, such as a cluster node."
  Thread: `thread@backend-protocol@comparators-in-core`. Verdict: not new, since a built-in
  comparator backend had the same need; a lead in the cluster item's issue entry.

## Acceptance criteria

Both are judged at slice 5, `spec@backend-protocol@independent-test-backend`, and reported in the
messages of the commits that land it.

### A1: the independent test backend passes the handshake and the messages built in this milestone with no library from ventus, using only its language's standard library and a general JSON library where the standard library has none `##a1-standard-library-only`

- Guards: `thread@backend-protocol@transport-framing` and
  `thread@backend-protocol@one-request-at-a-time`, and through them
  `criterion@backend-protocol@no-sdk-needed`.
- Judged by: slice 5.
- Fires when: the independent test backend needs anything beyond Rust's standard library and
  `serde_json` to pass the handshake and the messages built: a dependency on `ventus-protocol` or on
  another package of the workspace, another crate, a thread, or asynchronous I/O to read and answer
  its requests. Rust's standard library has no JSON parser, so `serde_json` is the general JSON
  library A1 admits (`argument@backend-protocol@arg-125`). `cargo tree` on its package shows its
  dependencies.

### A2: the independent test backend is written from the generated reference document alone, with no reading of the Rust source `##a2-reference-document-alone`

- Guards: `thread@backend-protocol@protocol-source`.
- Judged by: slice 5.
- Fires when: the independent test backend cannot be written from the generated reference document
  alone, without reading the Rust source: its writer, an agent given only a copy of the generated
  reference files in a directory outside the repository, with no access to the repository, reports a
  fact it needed that the document does not state, such as the JSON shape of an enum, or the
  backend fails a test for a reason the document does not state. The writer uses
  `serde_json::Value` only, with no derive and no type that mirrors a type of ventus, so that it
  follows the JSON shapes the document states rather than serde's conventions.

## Implementation sequence

Five slices, each one branch and one merge, in this order. Each slice's spec holds its steps, its
claims and its harvest row.

1. Framing and handshake, landed: its design is in `register@protocol@design` and in the root's
   design home, and its code in `path@ventus@crates/protocol/`. It built the Component `protocol`
   and its crate; the line framing; the JSON-RPC envelope and the error codes of the first mapping
   table; the types of the `initialize` exchange and the refusal of a version; nothing accepted
   before `initialize`; the serving loop. No role message: the mechanism lands empty, tested
   in-process over byte streams. Fails alone on: a message that does not survive a write and a read
   as one line, or an error code other than the table's.
2. [Supervision of a backend](harvested/backend-supervision/README.md),
   `spec@backend-protocol@backend-supervision`, landed: its design is in `register@protocol@design`,
   subject "Supervision of a backend", and its code in `path@protocol@src/supervision.rs`. The
   core's side: spawning from an argv in a
   working directory, the handshake under a start timeout, one request in flight, stderr into a log
   file, the stop sequence, a bounded restart, and an error naming the backend and quoting a line
   that is not a message. Fails alone on: a process left running after the stop, or a misbehaviour
   of the test backend not reported as the claim says.
3. [One role per process](harvested/one-role-per-process/README.md),
   `spec@backend-protocol@one-role-per-process`, landed: its design is in `register@protocol@design`,
   subject "Handshake", and in the root's design home, subject "Checks and verdicts". The enum `Role` loses `Comparator`; the reply to
   `initialize` carries one `role` in place of the list `roles`; `PROTOCOL_VERSION` moves; the test
   backend holds one role; the tests and the example of the crate's README follow. Its harvest
   writes the reversals and the rewrites that "What is already decided" lists, and the root head of
   `thread@backend-protocol@builtin-comparators-only`. Fails alone on: the shape of the reply to
   `initialize`, one `role` and no `comparator`, or a reply of the old shape accepted.
4. [Role messages and the reference](harvested/role-messages-and-reference/README.md),
   `spec@backend-protocol@role-messages-and-reference`, landed: its design is in
   `register@protocol@design`, and the generated reference in `path@protocol@reference/`: the types of every message of the two
   roles, as drafts; the schema and the reference document generated from them and committed; the
   command `cargo x protocol-reference`; the test that fails when the committed files are stale.
   Fails alone on: a message whose JSON differs from what the reference document says, or a stale
   committed file that no test reports.
5. [The independent test backend](independent-test-backend/README.md),
   `spec@backend-protocol@independent-test-backend`: a Rust backend in a package of its own that
   does not depend on the protocol crate, using Rust's standard library and `serde_json::Value`
   only, written from the reference document alone, serving the two roles with fixed answers, one
   role per process, from one binary of its package per role, driven through slice 2's supervision by an integration test
   of the protocol crate. It judges A1 and A2. Fails alone on: the acceptance criteria firing.

## Order rationale

- Slice 1 before slice 2: the supervision speaks the framing and the handshake to a real process,
  and its test backend serves through slice 1's serving loop, so a failure of slice 2 is then a
  failure of the process handling, not of the framing.
- Slice 2 before slice 3: slice 3 changes the reply to `initialize` that slice 2's supervision
  passes to its caller, and the supervision's tests assert it; with slice 2 landed, a failure of
  slice 3 is a failure of the reply's shape, not of the process handling.
- Slice 3 before slice 4: the role messages are drafted for the two roles that slice 3 leaves, and
  the design homes stop stating the comparator role before the largest slice starts, so that no
  slice is worked while a design home and this document disagree
  (`thread@backend-protocol@role-removal-slice`). Slice 3 lands the change of the reply alone, and
  slice 4 the messages and the reference, so each fails on its own observation. Slice 2 before slice
  4 holds through slice 3: the mechanism the core runs on is proven against a process before the
  message vocabulary grows, as the first-step test of
  `skill@knowledge-architect-planning@cutting-steps-and-slices` asks.
- Slice 4 before slice 5: the independent test backend is written from slice 4's reference document
  and driven through slice 2's supervision, so it consumes both and comes last.

## Defaults awaiting the owner

- **D1: the third role is named "comparator backend"**, and the protocol's role `comparator`, with
  the method `comparator/compare`. It is the session's choice among the options the owner gave in
  round 9, "artefact backend", "comparator backend" and "artifact provider", on
  `argument@backend-protocol@arg-123`. Thread: `thread@backend-protocol@backend-term`. **Ruled**:
  the owner approved it by name in round 20: "D1 agreed on the term. I defended it myself after
  refusing it initially." The session had first read the owner's round-11 "agreed on these changes"
  as ruling it; that word answered a message whose list of changes did not name D1, so the
  transcript review of the branch put it to the owner by name
  (`argument@backend-protocol@arg-132`). Since the second discussion the third role is removed
  (`thread@backend-protocol@builtin-comparators-only`), so the name it ruled names nothing, and
  slice 3's harvest removed `comparator-backend-term`.

Two questions on readings of `goal@strict-verdicts` were put to the owner after this document's
review, and await the owner's word: Q1 and Q2 of `issue@ventus@checks-and-references`, their one
home. No work of this milestone rests on them.

Q3, on the goals' vocabulary, was put to the owner after round 14 (thread
`thread@backend-protocol@artifact-term`). **Ruled**: the owner chose in round 15 that the goals
change, a result being any output and the project selecting which results are checked; in round 16
the owner approved the rewording and ruled that the goals keep "backend". The commit "Reword the
goals to name the checked results among a study's results" wrote it.

The owner's hedge of round 6, on the four round-5 threads: "They might not be in scope of what
is needed in the current milestone yet, I mostly wanted to make sure they were considered." This
milestone holds to it: slice 4 specifies those threads in the reference document as types only, and
their behaviour is built by the items the third mapping table names.

Each thread of the second discussion closed on the owner's word, on an argument, or in the
checkpoint table the owner agreed in discussion 2, round 10, which held the outcomes of its record
search. Slice 3 answers the owner's question of discussion 2, round 11, on the session's argument,
and the owner confirmed it by name in answer to Q4, after the review of this revision
(`thread@backend-protocol@role-removal-slice`).

- **D2: `one-program-per-role` leaves the `rejected` home of `protocol` at slice
  3's harvest**, since under one role per process it meets no recording test of
  `skill@knowledge-architect-decision-recording@losing-alternatives`. Thread:
  `thread@backend-protocol@roles-per-program`. Ground: requiring one program per role would change
  no interface others consume, since the protocol sees processes, not programs, and the reply to
  `initialize` carries one role whatever program sends it (test 1); its reason rests on no external
  specification (test 2); it was refuted by an argument any reader rebuilds, not by evidence that
  cost work (test 3); and no doubt is recorded that the shape kept meets every goal (test 4). An
  entry leaves on the owner's ruling that it fails every recording test, so this is put to the
  owner; slice 3 builds the default, the head of "one program may serve either role" stating the
  rival in its body. Under the other ruling the entry would have stayed `live` with the reason the
  table of "What is already decided" gives. Ruled: the owner took the default, after the review
  before the merge of the second discussion's revision.

- **D3: a member of a result beyond those the protocol declares is not judged**, in the reply of
  `initialize`, in the result of every role message, and in every object a result holds, as
  `design@protocol@response-members-not-judged` already rules for the envelope of a response.
  Thread: `thread@backend-protocol@result-members`, in slice 4's deliberation, which states both
  shapes and their costs. Put to the owner at slice 4's design audit, on the question of
  `initialize-result-members`; slice 4 builds the default, and its branch merges once
  the owner has ruled. **Ruled**: the owner ruled against the default: a member of a result beyond those the protocol declares is refused, as an
  error, the envelope's members and the open dictionaries whose keys are names excepted. The
  owner argued that ignoring a member a backend of the same version writes against the protocol
  leaves a mistake of the backend unreported, and asked for at least a warning, leaning toward an
  error. The session added that, since ventus and a backend speak exactly the same version, such a
  member is never a newer version's legitimate member, only a mistake, and proposed the error,
  which the owner approved; the one advantage of a warning, letting an author add a member of its own, is
  served by standard error and by `warnings`. Slice 4 builds the ruling, recorded in
  `design@protocol@result-members-refused`.

## Harvest

Each slice's row is in its spec. The row of this document itself, carried out at the milestone's
last landing, in the commit that deletes this document or before it:

- **The decisions whose behaviour no slice builds** are recorded as design heads, under
  `skill@knowledge-architect-decision-recording`, in the design home of the Component that owns
  each: the root design home, `register@ventus@design`, unless a slice built that Component. From
  that landing on they are part of no spec, and no work implements them, so a design home is their
  home (`primer@intent-and-claims`). Each head carries its standing argument from this document,
  with its cost and its nearest rival, stated on its merits: a head names no one as the source of an
  argument or of an approval, and attributes only the owner's reports and a ranking at a fork
  (`primer@design-heads`). The issue entry of the item that will build it cites the head instead of carrying the decision, and a
  lead of that entry that states the decision is rewritten in place as that citation. The
  decisions, each with the entries that cite it:
  - #project-manifest: the manifest `ventus.toml`, its search, the path ventus prints, `--manifest`,
    its optional root, in which each backend runs, `builtin:<name>`, and its resolved copy in the
    record; the graph-engine item, which builds its reader;
  - #builtin-through-protocol: the built-ins ship inside the `ventus` binary and are started by
    self-spawn, one role per process; the graph-engine and generic-study items. Its rule and its
    rewritten argument are slice 3's harvest;
  - #backend-environment: the environment is not recorded, and the backend reports what it used
    through `project/provenance`; the graph-engine item. The inheritance is slice 2's harvest;
  - #study-selection: ventus filters the studies by patterns, and records the selection as given
    and the resolved list; the graph-engine item. The answer of `project/studies` is slice 4's
    harvest;
  - #backend-options: values from the manifest, overridden by `-o`; ventus checks them, then the
    backend; `ventus options` lists them; they are recorded, and provenance reports what they
    resolved to; the graph-engine item. The declaration and the passing in `initialize` are slice
    4's harvest;
  - #artifacts-after-failure: no head of the root. That `project/artifacts` is asked after a
    study's task failed too is stated to a backend's author by the reference document, so slice 4's
    harvest records it in `design@protocol@not-produced-declared`, with the field "not produced";
    the graph-engine item, which schedules the request, cites that head;
  - #transport-framing: an executor backend never lets a task inherit its standard input or its
    standard output (`argument@backend-protocol@arg-34`); the graph-engine item, which builds the
    local executor;
  - #version-exchange: a capability a campaign needs and a backend lacks is refused when the
    campaign is created (`argument@backend-protocol@arg-7`); the graph-engine item, which creates
    the first campaign. The capabilities' place in the reply is slice 1's harvest,
    `design@protocol@backend-capabilities`;
  - the resume rules: a resume uses the recorded manifest, the recorded options and the recorded
    resolved list of studies, without resolving the selection again, and compares the backends'
    names and versions that the backends report with the recorded ones (#project-manifest,
    #backend-options, #study-selection); the resume item. That a resume compares the provenance a
    backend reports with the recorded one is stated to a backend's author by the reference
    document, so slice 4's harvest records it in `design@protocol@project-messages`, which the
    resume item cites;
  - what the run's record keeps: the resolved manifest, the resolved options, the selection as given
    and resolved, each backend's name and version, the declared artifacts with those not produced
    and their reasons, and the attachments with their errors (#project-manifest, #backend-options,
    #study-selection, #version-exchange, #artifacts-after-failure, #study-attachments); the
    run-record item, whose record's layout stays its own;
  - the properties of ventus's built-in comparisons, section "Decided design", "Built-in
    comparisons", one head per decision as `skill@knowledge-architect-decision-recording@head-shape`
    cuts them: #comparators-in-core, ventus's comparators a library that the core and a service
    link; #comparison-as-task, a comparison run as a task; #one-sided-check, a comparison on paths,
    either side absent, every comparator writing its display against an empty side;
    #display-at-check, with its unmeasured assumption on Chromium and `file://`; #identity-in-core,
    byte identity in ventus, recorded as `ventus/bytes`, and no default comparator for a kind; and
    the rule of #kind-campaign-options, that no setting outside an artifact's declaration loosens a
    comparison and that a fact a comparison cannot choose is reported; the checks item, and the
    report item for #display-at-check;
  - #project-verdict-kind: the `verdict` kind, with the check's name, version and options; the
    checks item, which designs its contract;
  - #ingest-sources: only the ventus runner uploads to a service, and the upload interface is
    documented for no other tool; the history item.
- **What this milestone leaves open** stays a lead in the issue entry of the item that decides it,
  where it already is: under "Leads from the design of the backend protocol" for the first
  discussion, and under "Leads from the discussion of the shared service" for the second; no
  harvest writes it again:
  - the graph-engine item: premortem causes 2, 6 and 7 as causes, and causes 3 and 8 as claims of
    the steps that build the first built-in and the reader; the survey's notes on CTest fixtures and
    on progress tied to the request that caused it, and its finding that a scheduler may start a
    task twice (`argument@backend-protocol@arg-44`); how the local executor kills a task's process
    tree on Windows;
  - the checks item: the verdict of a skipped study, under the whole clause of
    `goal@strict-verdicts` on a missing result, with Q1 and Q2 of its entry; how an artifact not
    produced enters the verdict; the verdict of a one-sided check; the contract of a kind, the
    `verdict` kind's included; which kinds ventus ships; premortem cause 1; and causes P2 and P3;
  - the report item: the display of a skipped study, of an artifact with one side absent and of the
    attachments' links; the check of the assumption of #display-at-check; #declarative-displays,
    parked;
  - the run-record item: the record's layout;
  - the resume item: what follows a difference found at resume;
  - the scheduling item: the use of the oversubscribable flag; the outcome for a resource name the
    executor does not declare; passing a task the ids of its instances;
  - the cluster item: file staging; `policy-placement`, which #executor-messages leaves open; cause
    P5;
  - the history item: premortem cause 9 as a cause; cause P4; the leads of #hosted-instance and
    #early-archive-server.
- **The citations of this document** in issue entries and in design heads dangle when this
  document leaves, and are re-pointed by what they name: a citation that names a
  decision harvested as a head, by a slice or by the first bullet above, to that head. A citation
  that names this document whole as work an entry depends on, as "It depends on
  `milestone@plans@backend-protocol`", is re-pointed to the design home of the Component `protocol`,
  which holds the protocol that work built.
- **The losing alternatives** go to the `rejected` homes only where
  `skill@knowledge-architect-decision-recording@losing-alternatives` admits them, each cited by the
  head whose argument covers it. The rivals of #backend-term and #artifact-term are judged at the
  harvest of the slice that builds the names they would rename, each cited by
  `design@ventus@backend-term` or `design@ventus@artifact-term`: "adaptation", "adapter" and
  "plugin" at slice 1's, which builds the trait `Backend` and the roles; "result" at slice 4's,
  which builds `project/artifacts`; and, for the manifest key `[backends]`, at the milestone's last
  landing. "kind backend", "artifact backend" and "artifact provider", rivals for the name of the
  third role, are judged at no harvest, since the role left.
- **The premortem's causes** are judged as
  `skill@knowledge-architect-decision-recording@ruled-tripwires` says, against the head that holds
  the decision each stresses, at the harvest that records that head: cause 1 is judged first as a
  tripwire on the head of #identity-in-core, at the milestone's last landing. Causes P1 to P5 are
  judged so too, each at the harvest that records the head of the thread it stresses: P1 and P2 at
  slice 3's, for #builtin-comparators-only, where P1 fails the first condition, since it arrives as
  a request; P3, P4 and P5 at the milestone's last landing, for #project-verdict-kind and
  #comparators-in-core. A cause not admitted as a tripwire stays a lead in the
  issue entry of its later item, as a cause.
- **The acceptance criteria** are reported once more, as
  `skill@knowledge-architect-planning@acceptance-criteria` says.

## Later consequences

- **Every finding of this design's investigations** that bears on a later item is a lead in that
  item's issue entry, under "Leads from the design of the backend protocol": the survey, the
  comparison with the earlier tool, the record searches, the reviews of this document and the
  premortem causes left to later items. Each entry that carries them holds a subsection of that
  title, and `cargo klarch show milestone@plans@backend-protocol` lists every entry that cites this
  document.
- **The graph-engine item** reads the manifest, builds ventus's first command line, ships the local
  executor as a built-in started by self-spawn, and builds the behaviour of the project and executor
  messages that the third mapping table gives it. The step that builds the first built-in has a claim that its crate depends on the
  protocol crate only, as `cargo tree` shows (premortem cause 3); the step that builds the reader has
  a claim that ventus prints the manifest's path before starting (cause 8). It measures a real
  backend's cost of statelessness and the delay between a task's end and its dependent's start.
- **The testing item** may move the test backend and the independent test backend into its shared
  suite, and decides what the shared mock backend simulates; on the owner's word, fuzzing should
  probably wait until the protocol has converged somewhat.
- **The checks item** answers two readings of `goal@strict-verdicts` put to the owner after this
  document's review, Q1 and Q2 of `issue@ventus@checks-and-references`, their one home; the
  protocol's shape is the same under either.
- **The run-record, checks, report, resume, scheduling, cluster and history items** build the
  behaviour the third mapping table gives them, and may change the messages as a first shape, under
  `instructions@no-compatibility`.
- **The comparison with the earlier tool** found seven needs that no goal establishes, which this
  milestone decides nothing on (`argument@backend-protocol@arg-137`). Each is a lead in the issue
  entry of each item named beside it:
  - a failure message from the project backend for a study that ended badly: run-record, report;
  - facts a comparator gives the report beyond its verdict, such as a timing ratio: report;
  - reference entries that match no current study, and ambiguous ones: checks, report, history;
  - a task whose failure is a problem of the study, not its failure: run-record, checks, report;
  - a cleanup after the checks of a fully successful study: graph-engine, resume;
  - an executor saying that its scheduler accepts no work, so that the queue pauses: graph-engine,
    resume, cluster, scheduling;
  - a warning about a study as a whole in `project/studies`: report.
- **The generic-study item** ships the generic project backend as a built-in speaking these
  messages.
- **The backend-testing tool** may link the protocol crate.
- **At the first release**, the protocol crate becomes an interface with the level of support the
  release announces (`issue@ventus@first-release-ends-no-compatibility`).
- **The second discussion's findings that bear on later items** are leads in their issue entries,
  under a subsection "Leads from the discussion of the shared service":
  - the checks item: ventus's comparators as a library the core and a service link, run as a task
    that starts `ventus` in a comparison mode; the properties of built-in comparisons of section
    "Decided design", "Built-in comparisons", which it builds, recorded as heads at the milestone's
    last landing; the contract of the `verdict` kind; an unknown kind or comparator refused at its
    declaration; the earlier tool's closed set of kinds and its recorded gaps; causes P2 and P3;
  - the run-record item: a record uploaded to a service in parts while its campaign runs, for
    `goal@shared-service`;
  - the report item: #declarative-displays, parked, with its purpose and its costs;
  - the cluster item: cause P5;
  - the history item: what the commit "Carry the ruled goals into the issue entries, and delete the
    goal review's record" wrote there already, cause P4 among it; and the head of
    #builtin-comparators-only, written at slice 3's harvest.
- **The manifest's reader**, in the graph-engine item, names a backend for each role it starts,
  since a process holds one role (`thread@backend-protocol@roles-per-program`); how the manifest's
  `[backends]` says which argv serves which role is that item's.
- **The parked threads** come back at their re-entry: #sandboxed-comparators when a project's data
  fits no kind of ventus and reducing it locally loses a comparison the project needs, cause P1,
  which arrives as a request; #declarative-displays when the report's displays are designed.
