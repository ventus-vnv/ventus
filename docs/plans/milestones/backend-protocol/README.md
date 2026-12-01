# The protocol between ventus and its backends: framing, handshake, supervision, role messages and an independent test backend

## Status and audience

This milestone document plans the first work on the protocol between ventus and the programs, each
run in a process of its own, that adapt it: a project, the computing resources that run its tasks,
and a kind of artifact. It also records the whole design of that protocol as the design discussion
decided it, including the parts whose behaviour later items build. It is written for a session that
did not witness that discussion.

- It leaves the repository, its directory whole, in a commit of its own, once its last slice has
  landed and its own harvest row is carried out, per
  `skill@knowledge-architect-planning@plan-document-leaves`. The spec of each slice leaves when its
  slice lands.
- Where this document, or the spec of one of its slices, and a design home disagree on a point that
  "What is already decided" does not list as reversed or rewritten, the design home wins, and the
  disagreement is a defect of this document.
- Every name it uses is defined in it, under Names or under New names, or exists in the tree.
- Where the owner's word is awaited, `skill@knowledge-architect-planning@working-a-slice` says what
  waits. D1 was ruled in round 20 (section "Defaults awaiting the owner"). Two questions await the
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
`kind`; this document says "backend", and names the roles the project backend, the executor backend
and the comparator backend**, on the owner's word of round 9 (`thread@backend-protocol@backend-term`).
Quotations of the discussion keep its words and its slugs. Each slug renamed with the term, the old
one as the discussion wrote it and the new one as this document defines it:

| the discussion's slug | this document's slug |
| --- | --- |
| `adaptation-protocol`, this milestone | `milestone@plans@backend-protocol` |
| `adaptation-supervision`, slice 2 | `spec@backend-protocol@backend-supervision` |
| `python-test-adaptation`, slice 4 | `spec@backend-protocol@independent-test-backend` |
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
  The two terms are design heads since the commit "Record the vocabulary of backends and artifacts
  as design heads": `design@ventus@backend-term`, `design@ventus@comparator-backend-term` and
  `design@ventus@artifact-term`.
- The review of the goals before the merge found that the goals used "backend" without defining it,
  that the head's "names ... the results it expects" and the "declared results" of
  `goal@durable-record` read as two acts, and that `goal@campaign-history` reached every output
  (`argument@backend-protocol@arg-141`). The session proposed three rewordings. In round 17 the
  owner agreed that the definitions enter the goals, at the beginning of the file, outside any goal
  (`argument@backend-protocol@arg-142`), and in round 18 approved the third rewording. The goals'
  head defines a backend and says that the project declares the results it expects, and
  `goal@campaign-history` shows the history of each study's declared results.

## How the work is done

Each slice is worked as `skill@knowledge-architect-planning@working-a-slice` says: read it whole
before each slice. Additions this milestone's work needs:

- This milestone document merges to the main branch on its own, before slice 1 starts. Each slice
  is then one branch from the main branch, one pull request and one merge, in the order of
  "Implementation sequence", each merged before the next slice begins.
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
  `knowledge-architect-gates` 0.10.0, which `path@xtask@Cargo.toml` pins: the function at line 98,
  the gate `test` at lines 173 to 179). The milestone adds no gate, per `design@xtask@one-gates-verdict`.
- The behaviour of most messages this design specifies is built by later items, not by this
  milestone (section "Mapping tables", the third table). A slice that finds it needs one of those
  behaviours to test its own claims raises it at its design audit as a change to the slices.

## Names

- **ventus, the core**: the Rust program of this project that runs campaigns and starts the
  backends. It does not exist yet. In this milestone, the core's side of the protocol is the
  supervision of slice 2, in the protocol crate.
- **a backend**: a program that speaks the protocol with ventus over its standard input and output,
  run in a process of its own. It holds one or more roles. A built-in is no program of its own: it
  is the `ventus` binary, self-spawned in a backend mode.
- **a role**: what a backend adapts, one of three: `project` (a project's studies, how they are
  prepared and run, and what they produce), `executor` (the computing resources that run tasks), and
  `comparator` (comparators for kinds of artifacts: how an artifact is compared and shown). The three
  are the three things `goal@easy-adaptation` lists.
- **a project backend**, **an executor backend**, **a comparator backend**: a backend that holds the
  role `project`, `executor` or `comparator`. One program that holds several roles is each of them.
- **the protocol crate**: the Rust package `ventus-protocol`, at `path@ventus@crates/protocol/`, which
  slice 1 creates. **The Component `protocol`** is the Component of the same directory.
- **the serving loop**: the function `serve` of the protocol crate's public API that a backend
  written in Rust calls to serve the protocol: it reads one request, answers it, then reads the next.
  Its shape is in `path@protocol@src/serve.rs`, and its names under "New names, in one place".
- **the supervision**: the part of the protocol crate that the core uses to start a backend,
  exchange messages with it and stop it, built by slice 2.
- **the schema** and **the reference document**: the JSON Schema and the document describing every
  message, both generated from the Rust types of the protocol crate and committed, built by slice 3.
- **the test backend**: the small Rust program of slice 2's tests, which a test tells to crash,
  hang, print a line that is not a message, or refuse the version.
- **the independent test backend**: the Rust program of slice 4, in a package of its own that does
  not depend on the protocol crate, using Rust's standard library and `serde_json` through
  `serde_json::Value` only, written from the reference document alone.
- **a built-in**: a backend that ventus itself ships, such as the local executor, the comparators
  ventus supports for kinds of artifacts, or the generic study backend. It speaks the protocol, ships inside the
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
  kind and its comparator: a checked result of the goals, as the project backend declares it; where
  it declares no comparator, ventus compares bytes (`thread@backend-protocol@identity-in-core`).
  Outputs the project backend does not declare for checking are not checked
  (`thread@backend-protocol@artifact-term`, `design@ventus@artifact-term`).
- **a kind**: the name under which comparators are declared. A kind carries nothing but its name, and
  exists as soon as one comparator names it (`thread@backend-protocol@comparator-role`).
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
  holds the framing, the handshake and the serving loop, which slice 1 built. The tree holds no core
  and no backend but the one that the tests of `protocol` define.
- **The README.** `path@ventus@README.md` holds a section "Support before the first release", added
  by the branch's first commit, "Rest the pre-release policy on announced lack of support, not on no
  consumer".
- **The issue this document closes.** The issue entry `adaptation-protocol`, named as this milestone
  was before its rename, asked to design the message format and the transport, how ventus starts and
  stops a backend and what happens when one dies, the exchange of protocol version and capabilities,
  the description of a task, drafts of the messages of a project backend and of an executor backend,
  how a kind of artifact is adapted, and whether a project backend supplies a reference. It recorded
  that the owner expects a project's own kinds of artifacts and comparisons not to be very hard to
  support if they are planned for early on. The commit that adds this document closes it; the
  designs it asked for are the threads below.
- **The earlier tool**, source material and never copied (`design@ventus@no-code-from-vnv-pipeline`):
  the method list of its `Backend` protocol in
  `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/base.py`, as the inventory of what a
  project answers; its decisions `#backend-seam` and `#executable-choice`; section 4.1 of the split
  spec and its premortem item 1, on a protocol that misses a message and breaks every backend; and
  its open issue `backend-profiles`, which lists where it hard-codes one project.

What the work builds: the Component `protocol` and its crate; the line framing, the JSON-RPC
envelope, the error codes and the `initialize` exchange, with the serving loop; the supervision of a
backend process by the core; the types of every message of the three roles, with the schema and
the reference document generated from them; and the independent test backend, a Rust program that
links no crate of ventus, which checks that the protocol can be served from the reference document
alone with a language's standard library and a general JSON library. Section "Implementation
sequence" cuts it into four slices.

Outside the work, each with the work or the decision that owns it:

- **The behaviour of the role messages**: what ventus does with each answer, and what a built-in
  answers. The later items build it, each message's owner named in the third table of "Mapping
  tables". This milestone specifies the messages as types and in the reference document only, as
  thread `thread@backend-protocol@milestone-scope` decided.
- **The manifest's reader and ventus's command line**: the graph-engine item, which builds ventus's
  first command line (`thread@backend-protocol@project-manifest`). The tests of this milestone
  pass a backend's argv directly.
- **The built-ins and self-spawn**: the local executor in the graph-engine item, ventus's own kinds
  in the checks item, the generic study backend in the generic-study item
  (`thread@backend-protocol@builtin-through-protocol`).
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

**The verdicts of the record search.** Every entry a search graded with a verdict other than
`unrelated`, with its verdict and its action per search (first, second, third, fourth; a dash where
that search did not grade it), and its outcome. The fourth search's outcome is stated where it adds
to the first three's.

| entry | verdicts and actions | outcome |
| --- | --- | --- |
| `design@ventus@maintenance-crate` | constrains, none; constrains, none; -; - | respected, and unchanged: the protocol crate joins the workspace beside `xtask`, and `xtask` gains no dependency on it; the command `cargo x protocol-reference` that slice 3 adds rests on `design@ventus@mechanical-tasks-as-commands`, not on this head, whose argument is the pin of the checker; `path@xtask@README.md` lists the command |
| `design@ventus@mechanical-tasks-as-commands` | constrains, respect; -; -; - | respected: regenerating the schema and the reference document is a command of xtask (slice 3) |
| `design@ventus@no-compatibility-before-release` | conflicts, check-reversal; constrains, respect; constrains, respect; constrains, respect | rewritten, as above; `thread@backend-protocol@version-exchange` refuses a mismatch, and the manifest has no version field; the fourth search: the renames keep no alias, and slice 3 moves the protocol version |
| `design@ventus@no-reader-for-earlier-tool-records` | constrains, respect; constrains, none; constrains, none; constrains, none | respected: `thread@backend-protocol@reference-supply` builds the route its premise needs, and nothing this milestone writes reads the earlier tool's formats; this document's commit re-points its citation of the closed issue to this document |
| `design@ventus@no-code-from-vnv-pipeline` | constrains, respect; constrains, respect; constrains, respect; constrains, respect | respected: backends run as separate processes, built-ins too, each self-spawned from the `ventus` binary in a backend mode rather than installed as a program of its own; the test backends are written from no code of the earlier tool; the fourth search: the threads from the comparison with the earlier tool take its concepts as source material, and slice 3 writes the types from "Decided design" |
| `design@xtask@one-gates-verdict` | constrains, respect; -; -; - | respected: the check that the generated files are current is a test of the protocol crate, inside the gate `test` (slice 3) |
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
| `issue@ventus@goal-easy-adaptation` | touches, respect; touches, respect; touches, none; touches, respect | respected: it stays open, since no campaign runs at the end of this milestone; this document's commit re-points its citations of the closed issue; the fourth search: its sentence on a project's own kinds is re-pointed to the head of `thread@backend-protocol@comparator-role` at slice 3's harvest |
| `issue@ventus@goal-resumable-campaigns` | touches, none; touches, respect; touches, none; - | respected: a resume uses the recorded manifest, the recorded options and the recorded resolved list of studies, and compares the reported provenance |
| `issue@ventus@goal-reuse-across-projects` | touches, respect; touches, respect; touches, none; - | the stop sequence is restated for Windows (`argument@backend-protocol@arg-73`); the manifest's search and argv must work there; this document's commit re-points its citation of the closed issue |
| `issue@ventus@goal-strict-verdicts` | touches, respect; -; -; touches, respect | respected: `thread@backend-protocol@identity-in-core` |
| `issue@ventus@goal-traceable-verdicts` | touches, respect; touches, none; touches, none; touches, respect | respected: names and versions of backends and comparisons, and `ventus/bytes`, are recorded |
| `issue@ventus@readme-presentation` | touches, respect; -; -; - | respected: the README section on support was added; that entry stays open |
| `issue@ventus@testing-architecture` | touches, respect; touches, respect; -; touches, none | respected: the test backends are fixtures of this milestone's tests, which it may move; tests isolate themselves from a stray manifest with `--manifest` once the reader exists |
| `issue@ventus@history-and-approval-server` | -; -; -; touches, respect | respected: `comparator/compare` carries no status of an artifact added or removed, which its lead keeps with the comparison layer between campaigns, and attachments enter no comparison between campaigns |
| `goal@reuse-across-projects` | constrains, respect; constrains, respect; constrains, respect; conflicts, goal-setting | met, section "Criteria"; the fourth search's conflict, the noun "backend" in the goal since the commit "Rename the programs ventus talks to from adaptations to backends", was put to the owner under `skill@knowledge-architect-goal-setting`: in round 16 the owner ruled that the goals keep "backend", a generic term with a meaning that holds without this project, so that the goal standard's rule that a goal names no part of the design is met in the owner's reading (`design@ventus@backend-term`); the goals axis of the review before the merge judges it again. The goal also gained "and which of them are checked" in round 16 |
| `goal@easy-adaptation` | constrains, respect; constrains, respect; constrains, respect; conflicts, goal-setting | met, section "Criteria"; the fourth search's conflict, the noun "backend" in the goal, was ruled with that of `goal@reuse-across-projects`: the goal keeps "backend", unchanged |
| `goal@strict-verdicts` | constrains, respect; -; conflicts, goal-setting; conflicts, goal-setting | the conflict, a comparator backend's campaign option loosening a comparison, is removed by a change of shape, `thread@backend-protocol@kind-campaign-options`, with no change of the goal for it. Two readings that the protocol's shape does not depend on were put to the owner after this document's review: Q1 and Q2 of `issue@ventus@checks-and-references`, their one home. The fourth search's conflict, the goals' "result", each checked, beside this design's artifacts, the outputs a project backend declares for checking, was put to the owner as Q3 under `skill@knowledge-architect-goal-setting`, and ruled in rounds 15 and 16: the goal binds only the checked results, those the project selects, which the design calls artifacts (`design@ventus@artifact-term`). The readings that the project selects them for each study, that no campaign option removes one, and that a result the reference checked and this campaign no longer checks is shown as no longer checked, are the heads `design@ventus@checks-selected-per-study` and `design@ventus@campaign-selection-decides`, which the owner approved by name in round 19 |
| `goal@traceable-verdicts` | constrains, respect; constrains, respect; constrains, respect; constrains, respect | met, under the words of round 16 too, "how each checked result was judged"; the gap on the reference side's project version is repaired (`argument@backend-protocol@arg-59`); a fact a comparison depends on and its comparator cannot choose, such as an external tool's version, is reported in the comparison's result file (section "Messages of the comparator role") |
| `goal@durable-record` | constrains, respect; constrains, respect; constrains, respect; constrains, respect | met, section "Criteria" |
| `goal@unattended-campaigns` | constrains, respect; -; -; - | met, section "Criteria" |
| `goal@complete-stop` | constrains, respect; -; -; - | met, section "Criteria" |
| `goal@resumable-campaigns` | constrains, respect; constrains, respect; constrains, respect; - | met; also through the recorded manifest, the recorded options, the recorded resolved list of studies, which a resume runs without resolving the selection again, and the comparison of provenance |
| `goal@campaign-ends-early` | constrains, respect; -; -; - | met through `executor/wait`; the reading that the polling delay is outside the goal is not taken |
| `goal@early-results` | constrains, respect; -; -; - | respected: a study's checks can run as soon as its artifacts exist (`argument@backend-protocol@arg-63`) |
| `goal@trust-before-time` | constrains, respect; -; -; - | respected: no shape trades a verdict's trust or the record for time |
| `goal@campaign-history` | constrains, respect; -; constrains, respect; constrains, respect | respected, under the words of round 16 too, "keeps the records of the campaigns": `comparator/compare` works outside a run, and study identities are stable across campaigns |
| `goal@human-approval` | -; -; constrains, respect; - | respected, under the words of round 16 too, "one checked result at a time": study identities are stable across campaigns |

## Criteria

### The protocol uses no project's vocabulary `##no-project-vocabulary`

Binding. Source: `goal@reuse-across-projects`. Satisfaction, as the round-3 checkpoint states it:
"met: transport-framing, task-description, parallel-launch, project-messages".

### Projects, computing resources and kinds of results are all adaptable, in any language, with no change to ventus `##adaptable-in-any-language`

Binding. Source: `goal@easy-adaptation`. Satisfaction: "met: kind-adaptation, adaptation-roles,
builtin-through-protocol, one-request-at-a-time".

### No check is looser than the project declared `##no-check-looser-than-declared`

Binding. Source: `goal@strict-verdicts`. Satisfaction: "met: identity-in-core, kind-adaptation".
The record search of round 6 graded this goal `conflicts` against
`thread@backend-protocol@backend-options`, and the session removed the conflict by a change of
shape, `thread@backend-protocol@kind-campaign-options`, before stating that every criterion stands
met.

### A check names the comparison, its version and its options `##check-names-comparison`

Binding. Source: `goal@traceable-verdicts`. Satisfaction: "met: version-exchange, identity-in-core,
reference-supply (repaired)".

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

## Threads

**How the threads closed.** In round 2 the owner wrote "This design  looks right overall. I have
nothing to contest ." The session replied that no thread can close before the record search runs,
and marked the threads the owner did not contest `presumed-settled`. Each later checkpoint table was
put "Contest any of these. A word given against this table confirms it as a whole." The round-6
checkpoint table was the last; in round 7 the owner answered it "agreed on this table". That word
closes every thread of that table, after all three record searches had run: each thread in the
table's bucket `presumed-settled` closes `approved` on it; the three threads of the bucket
"approved, your word" stay `approved`, each with its own words, which the item quotes; and the two
rows of the bucket `ruled-out` close `ruled-out`. Below, "the round-7 word" names this closure.
Rounds 8 and 9 came after it: the owner's word of round 8 reopened
`thread@backend-protocol@milestone-scope` and closed it again, and
`thread@backend-protocol@backend-term` closed on the owner's word of round 9. The owner's message of
round 10 reopened `thread@backend-protocol@comparator-role` and proposed
`thread@backend-protocol@artifact-term`; the owner's word of round 11, "agreed on these changes",
closed both; it was first read as ruling D1, which round 20 ruled by name. The comparison with the
earlier tool, run in round 11, gave three threads that the session closed `argued`, on goals the
comparison quotes. Each item cites its arguments from section "Arguments".

### JSON-RPC 2.0, one message per line, over the backend's standard input and output; stderr for logs; no batches; no task inherits the executor's stdio `##transport-framing`

- Proposed by the session, round 1.
- Final state: `approved`, by the round-7 word. States before it: in discussion until the survey
  (round 2), then presumed settled.
- Arguments: `argument@backend-protocol@arg-1`, `argument@backend-protocol@arg-2`,
  `argument@backend-protocol@arg-3`, `argument@backend-protocol@arg-4`,
  `argument@backend-protocol@arg-5`, `argument@backend-protocol@arg-21`,
  `argument@backend-protocol@arg-26`, `argument@backend-protocol@arg-33`,
  `argument@backend-protocol@arg-34`, `argument@backend-protocol@arg-35`,
  `argument@backend-protocol@arg-53`.
- Shape: "Decided design", "Transport and framing"; the first table of "Mapping tables"; "Readings".
- Harvest: the design home of the Component `protocol`, at slice 1's harvest, with its readings.
- The owner's words that bear on it, round 2: "Beside python, I would discourage adapters written in
  shell scripts, but not rule them out either." This weakened `argument@backend-protocol@arg-2`,
  and the session argued the thread again on Python, Rust and C++.
- Relations: `acceptance@backend-protocol@a1-standard-library-only` reopens it; premortem cause 5
  stresses it.

### ventus sends the exact protocol version in `initialize`; any other version is refused with the supported and the requested one; nothing is accepted before `initialize`; the reply carries name, version, roles, capabilities and options `##version-exchange`

- Proposed by the session, round 1.
- Final state: `approved`, by the round-7 word. In discussion until the survey; presumed settled
  from round 2. "options" joined the reply in round 6, from
  `thread@backend-protocol@backend-options`.
- Arguments: `argument@backend-protocol@arg-6`, `argument@backend-protocol@arg-7`,
  `argument@backend-protocol@arg-8`, `argument@backend-protocol@arg-36`,
  `argument@backend-protocol@arg-37`, `argument@backend-protocol@arg-48`,
  `argument@backend-protocol@arg-64`.
- Shape: "Decided design", "Version exchange"; the first table of "Mapping tables".
- Harvest: the design home of the Component `protocol`, at slice 1's harvest.
- Relations: the first record search graded `design@ventus@no-compatibility-before-release`
  `conflicts` against it and `thread@backend-protocol@no-support-before-release`; the conflict
  was with the head's premise, which the branch's first commit rewrote, and the rule this thread
  applies stands.

### A backend declares its roles in `initialize`, and one program may hold several `##backend-roles`

- Proposed by the session, round 1.
- Final state: `approved`, by the round-7 word. Presumed settled from round 2, on the owner's answer
  that a project ships its own kinds.
- Arguments: `argument@backend-protocol@arg-9`, `argument@backend-protocol@arg-24`.
- Shape: "Decided design", "Roles".
- Harvest: the design home of the Component `protocol`, at slice 1's harvest.
- The owner's words, round 2: "For kinds: the plan is more that a specific project can ship its own
  ways to compare artifacts that have very specific constraints or formats." and "Reusing a
  comparator of another project is something a project has to decide by itself though. I do not see
  how this bears on our design."
- Relations: rival, one program per role, in "Losing alternatives".

### ventus starts a backend from an argv, under a start timeout; stops it by closing stdin, then asking it to terminate, then ending it forcibly; it exits at end of input; a crashed one is restarted up to a bound; stderr goes into the record `##backend-lifecycle`

- Proposed by the session, round 1.
- Final state: `approved`, by the round-7 word. In discussion through rounds 1 to 3: the survey
  removed the `shutdown` request (round 2), the first record search had the stop sequence restated
  for Windows (round 3), and in round 4 the "configuration" that names the command line became
  `thread@backend-protocol@project-manifest`.
- Arguments: `argument@backend-protocol@arg-10`, `argument@backend-protocol@arg-38`,
  `argument@backend-protocol@arg-39`, `argument@backend-protocol@arg-65`,
  `argument@backend-protocol@arg-73`, `argument@backend-protocol@arg-91`.
- Shape: "Decided design", "Lifecycle of a backend process"; the second table of "Mapping
  tables".
- Harvest: the design home of the Component `protocol`, at slice 2's harvest.
- Relations: premortem cause 6 stresses it.

### A backend keeps no state in memory that ventus relies on between requests; any file it writes for a task is found from the request and the handle `##stateless-backends`

- Proposed by the session, round 1.
- Final state: `approved`, by the round-7 word. Its rule was refined by the survey in round 2.
- Arguments: `argument@backend-protocol@arg-11`, `argument@backend-protocol@arg-40`.
- Shape: "Decided design", "Statelessness".
- Harvest: the design home of the Component `protocol`, at slice 2's harvest, as far as the
  supervision's restart relies on it; the reference document states the rule to authors (slice 3).
- Relations: it lets `thread@backend-protocol@one-request-at-a-time` cancel by a kill and
  `thread@backend-protocol@executor-messages` wait on one instance while another starts tasks.
  Premortem cause 2 stresses it.

### Preparation, finalisation and comparison are tasks the executor runs, never work inside a backend `##heavy-work-as-tasks`

- Proposed by the session, round 1.
- Final state: `approved`, by the round-7 word; presumed settled from round 2.
- Arguments: `argument@backend-protocol@arg-12`, `argument@backend-protocol@arg-63`.
- Shape: "Decided design", "Heavy work as tasks".
- Harvest: the design home of the Component `protocol`, at slice 3's harvest, as part of the
  interface of `project/prepare` and `comparator/compare`, which return task descriptions.
- Relations: `thread@backend-protocol@comparison-as-task` follows from it.

### The project role answers `project/studies`, `project/prepare`, `project/tasks`, `project/artifacts` and `project/provenance`, as drafts later items complete `##project-messages`

- Proposed by the session, round 1, as "A first draft, which later items complete".
- Final state: `approved`, by the round-7 word; presumed settled from round 2.
- Arguments: none names it alone. `argument@backend-protocol@arg-47` bears on every protocol
  thread, and `argument@backend-protocol@arg-61` adds to `project/artifacts` whether an artifact is
  optional.
- Shape: "Decided design", "Messages of the project role"; the third table of "Mapping tables".
- Harvest: the design home of the Component `protocol`, at slice 3's harvest, as an interface
  decision.
- Relations: completed in part by `thread@backend-protocol@study-selection` and
  `thread@backend-protocol@backend-diagnostics`, in round 5.

### Supplying a reference is an optional capability of the project role, `project/reference`, which also returns the version of the project that produced the reference's side `##reference-supply`

- Proposed by the session, round 1.
- Final state: `approved`, by the round-7 word. The first record search found its gap on the
  reference side's project version, repaired in round 3.
- Arguments: `argument@backend-protocol@arg-13`, `argument@backend-protocol@arg-59`,
  `argument@backend-protocol@arg-66`, `argument@backend-protocol@arg-76`.
- Shape: "Decided design", "Messages of the project role".
- Harvest: the design home of the Component `protocol`, at slice 3's harvest. How a reference is
  matched to a campaign stays with the checks item.
- Relations: it builds the route that the premise of
  `design@ventus@no-reader-for-earlier-tool-records` needs.

### The executor role declares capacities with an oversubscribable flag and a polling interval; `executor/start` returns an opaque handle; `executor/status`, `executor/kill` and `executor/wait` take lists of handles; states are named; a kill is a request; any instance reads a task's state from its handle `##executor-messages`

- Proposed by the session, round 1.
- Final state: `approved`, by the round-7 word. In discussion through round 3: the survey replaced
  the notification `executor/ended` by polling (absorbed by
  `thread@backend-protocol@one-request-at-a-time`), and in round 3 `executor/wait` was added in
  place of a reading of `goal@campaign-ends-early`.
- Arguments: `argument@backend-protocol@arg-42`, `argument@backend-protocol@arg-43`,
  `argument@backend-protocol@arg-44`, `argument@backend-protocol@arg-48`,
  `argument@backend-protocol@arg-50`, `argument@backend-protocol@arg-60`,
  `argument@backend-protocol@arg-67`, `argument@backend-protocol@arg-72`,
  `argument@backend-protocol@arg-75`, `argument@backend-protocol@arg-77`.
- Shape: "Decided design", "Messages of the executor role".
- Harvest: the design home of the Component `protocol`, at slice 3's harvest. What a handle holds
  stays with the graph-engine and resume items (`durable-handles`); how the oversubscribable flag is
  used stays with the scheduling item.
- Relations: premortem cause 7 stresses it.

### A task is described by its argv, added environment, a run-relative working directory, its stdout and stderr files, a walltime and a dictionary of resources with `cores` required; the run directory is visible wherever a task runs `##task-description`

- Proposed by the session, round 1.
- Final state: `approved`, by the round-7 word. In discussion through round 3: the survey added the
  stdout and stderr files, the walltime and the stated filesystem rule (round 2); the first record
  search turned "refused at campaign creation" for an unknown resource name into "reported at
  creation under the outcome the scheduling item decides" (round 3).
- Arguments: `argument@backend-protocol@arg-14`, `argument@backend-protocol@arg-45`,
  `argument@backend-protocol@arg-51`, `argument@backend-protocol@arg-67`,
  `argument@backend-protocol@arg-75`.
- Shape: "Decided design", "The description of a task".
- Harvest: the design home of the Component `protocol`, at slice 3's harvest. File staging stays
  with the cluster item.

### A task declares `processes` and `cores` per process; the project's command launches its own ranks `##parallel-launch`

- Proposed by the session, round 2, from the survey's finding
  (`argument@backend-protocol@arg-46`).
- Final state: `approved`, by the round-7 word; still open in round 3, presumed settled from the
  round-3 checkpoint.
- Arguments: `argument@backend-protocol@arg-46`, `argument@backend-protocol@arg-52`.
- Shape: "Decided design", "The description of a task".
- Harvest: the design home of the Component `protocol`, at slice 3's harvest.
- Relations: rival, the executor owns the launcher, in "Losing alternatives".

### Kinds of artifacts are adapted over the same protocol, as a third role that declares comparators, each under a kind name, with name, version and options; a kind exists once a comparator names it; no default comparator; no campaign options `##comparator-role`

- Proposed by the session, round 1.
- Final state: `approved`, on the owner's word of round 11. It first closed by the round-7 word,
  with a backend declaring kinds and, for each, its comparators; presumed settled from round 2, after
  the session withdrew its argument from reuse (`thread@backend-protocol@reuse-argument-for-kinds`).
  "no default comparator" was added in round 3 and "no campaign options" in round 6
  (`thread@backend-protocol@kind-campaign-options`). The owner's message of round 10 reopened it:
  what a project provides is comparators, and a kind is implicit in them. The session's answer of
  round 10 changed the shape: a backend declares comparators, each under a kind name; a kind
  carries nothing but its name and exists once one comparator names it; two comparators with the
  same kind and the same name are refused at start, both named; a project may add a comparator to an
  existing kind, a built-in's or another backend's. The owner's word of round 11 closed it.
- Arguments: `argument@backend-protocol@arg-15`, `argument@backend-protocol@arg-16`,
  `argument@backend-protocol@arg-23`, `argument@backend-protocol@arg-24`,
  `argument@backend-protocol@arg-27`, `argument@backend-protocol@arg-37`,
  `argument@backend-protocol@arg-74`, `argument@backend-protocol@arg-114`,
  `argument@backend-protocol@arg-127`, `argument@backend-protocol@arg-128`,
  `argument@backend-protocol@arg-130`, `argument@backend-protocol@arg-131`,
  `argument@backend-protocol@arg-133`.
- Shape: "Decided design", "Messages of the comparator role".
- Harvest: the design home of the Component `protocol`, at slice 3's harvest, with, as a premise
  attributed to the owner, the owner's expectation that a project's own kinds of artifacts and
  comparisons are not very hard to support if they are planned for early on (section "What the work
  is"), and the rule on what a comparison depends on (section "Messages of the comparator role"). The
  rest of a kind's contract stays with the checks item.
- The owner's words, round 2: "For kinds: the plan is more that a specific project can ship its own
  ways to compare artifacts that have very specific constraints or formats." and "Our own kinds and
  adapters should probably make use of the same protocol as externally provided ones, if possible
  (though this might make installation more complicated, so I'm not sure)."; round 10: "So you also changed the "artifact" term to "result" ? Result is too wide. The whole point here
  is that a project backend does not compare every result, but a selected set of artifacts of
  specific kinds and using specific comparators.
  I agree the goal should use a generic "result", but the design and the project should keep the
  "artifact" term, they are not the same.
  I would not use just "comparator backend", since the backend a project can provide cover 2 sets
  of distinct things: artefact kinds, and comparators, which can be added to either an existing
  artefact kind (builtin or not).
  An artefact kind always comes with at least one comparator kind though. Maybe it is right that
  what the project provide is always a comparator, and kinds are implicit  by what was provided in
  comparators. Since declaring a kind with no comparator makes little sense."; round 11: "agreed on these changes. The terminology I had in mind got lost when writing the goals, which we
  did in this session before compaction and designing this milestone.
  Probably happened because goal standard asks to use generic terms and avoid refering to design
  decisions."
- Relations: the collision rule of `thread@backend-protocol@project-manifest` follows it, and
  `thread@backend-protocol@one-sided-check` adds to each comparator whether it needs a reference.

### `comparator/compare` takes two paths and an output directory and returns a task that writes a result file `##comparison-as-task`

- Proposed by the session, round 1.
- Final state: `approved`, by the round-7 word. "two paths and an output directory, not a run" was
  added in round 3.
- Arguments: `argument@backend-protocol@arg-17`, `argument@backend-protocol@arg-62`,
  `argument@backend-protocol@arg-63`, `argument@backend-protocol@arg-66`,
  `argument@backend-protocol@arg-76`, `argument@backend-protocol@arg-78`.
- Shape: "Decided design", "Messages of the comparator role".
- Harvest: the design home of the Component `protocol`, at slice 3's harvest. The result file's
  format and the verdict rule stay with the checks item; a comparison outside a run, with the
  history item.
- Relations: `thread@backend-protocol@one-sided-check`, closed in round 11, lets either of the two
  paths be absent.

### A comparison's display is written into the record as static files when the check runs `##display-at-check`

- Proposed by the session, round 1.
- Final state: `approved`, by the round-7 word; presumed settled from round 2.
- Arguments: `argument@backend-protocol@arg-18`.
- Shape: "Decided design", "Display at check time".
- Harvest: the root design home, at the milestone's last landing (this document's harvest row);
  the issue entries of the checks item and of the report item cite the head.
- **Assumption**: its argument rests on the claim that Chromium refuses `fetch` of `file://` URLs by
  default, which the session labelled "an assumption from the browser's documented behaviour, not
  measured here", and which no one measured later in the discussion. The report item checks it.

### An artifact whose project declared no comparator is compared by ventus as byte identity, recorded as `ventus/bytes` at ventus's version `##identity-in-core`

- Proposed by the session, round 1, which first said it "rests on a reading of
  `goal@strict-verdicts`"; in round 3 the session found that no reading is taken, since the goal's
  words rule out the rival (`argument@backend-protocol@arg-74`).
- Final state: `approved`, by the round-7 word.
- Arguments: `argument@backend-protocol@arg-19`, `argument@backend-protocol@arg-32`,
  `argument@backend-protocol@arg-61`, `argument@backend-protocol@arg-66`,
  `argument@backend-protocol@arg-71`, `argument@backend-protocol@arg-74`,
  `argument@backend-protocol@arg-76`.
- Shape: "Decided design", "Byte identity in ventus".
- Harvest: that a kind has no default comparator, at slice 3's harvest, in the head of
  `thread@backend-protocol@comparator-role`, since the declaration types carry none; the byte
  identity in ventus, recorded as `ventus/bytes`, in the root design home at the milestone's last
  landing (this document's harvest row), which the checks item's issue entry cites.
- Relations: it stays in ventus under `thread@backend-protocol@builtin-through-protocol`; premortem
  cause 1 stresses it.

### The Rust types are the source of the protocol: a JSON Schema and a reference document are generated from them, committed, and checked current by the tests `##protocol-source`

- Proposed by the session, round 1.
- Final state: `approved`, by the round-7 word; presumed settled from round 2.
- Arguments: `argument@backend-protocol@arg-68`.
- Shape: "Decided design", "The source of the protocol"; slice 3.
- Harvest: the design home of the Component `protocol`, at slice 3's harvest.
- Relations: `acceptance@backend-protocol@a2-reference-document-alone` reopens it; premortem
  cause 4 stresses it.

### One library crate holds the protocol, its core side and its backend side, and other projects' Rust backends may link it, unsupported before the first release `##protocol-crate`

- Proposed by the session, round 1.
- Final state: `approved`, by the round-7 word. It waited in round 2 on the session's question
  whether projects linking the crate would adopt it only after the first release, which the owner
  answered in round 3 (`thread@backend-protocol@no-support-before-release`).
- Arguments: `argument@backend-protocol@arg-22`, `argument@backend-protocol@arg-25`,
  `argument@backend-protocol@arg-28`, `argument@backend-protocol@arg-54`.
- Shape: "Decided design", "The protocol crate and its Component"; slice 1.
- Harvest: the root design home, at slice 1's harvest: the head that argues the Component `protocol`
  exists.
- The owner's words, round 2: "I plan on using this tool in other rust projects which would write an
  adapter in rust (so they could be even easier to write by linking to our own crates shipping the
  protocol serializer/deserializers and types)."; round 3: "obviously, no project starts using
  ventus before release."

### This milestone builds the crate, the handshake and its refusal, the supervision, the schema and the reference document with every message specified there, and an independent test backend in Rust that links no crate of ventus; the four round-5 threads and the manifest's reader are built by the items that first need them `##milestone-scope`

- Proposed by the session, round 1.
- Final state: `approved`. It closed by the round-7 word with a test backend in Python, using
  Python's standard library alone; its round-6 position had added "(every message above specified
  there)" and the sentence on the four round-5 threads and the reader. The owner's word of round 8
  reopened it, and closed it again on the same word, with the test backend in Rust in a package that
  does not depend on the protocol crate, using `serde_json::Value` only, and written by an agent
  given only a copy of the generated reference outside the repository.
- Arguments: `argument@backend-protocol@arg-20`, `argument@backend-protocol@arg-124`,
  `argument@backend-protocol@arg-125`.
- Shape: "Implementation sequence" and the slice specs, slice 4's
  `spec@backend-protocol@independent-test-backend`; acceptance criteria A1 and A2.
- Harvest: none: the scope of this milestone leaves with this document, and the history keeps it.
- The owner's words, round 6: "agreed those four threads. They might not be in scope of what is
  needed in the current milestone yet, I mostly wanted to make sure they were considered."; round
  8: "wait a second, why is there a test adapation in python ? Do you think writing a test
  adaptation in another language is necessary ?
  If possible, I'd keep the project full rust. But since we aim at being usable by other languages,
  such a test can be warranted. However, having a rust adaptation that does not link the crates of
  this project would achieve pretty much the same."
- Relations: rivals, design only and build nothing until the graph-engine item, and the test
  backend in Python, in "Losing alternatives".

### A survey of prior art ran on the owner's word before the task description and the executor messages settled `##prior-art-survey`

- Proposed by the session, round 1, as running "only on your word".
- Final state: `approved`, the owner's word, round 2: "Agreed on the survey." The round-7 word
  confirmed it.
- Arguments: no argument bears on it; its findings are `argument@backend-protocol@arg-33` to
  `argument@backend-protocol@arg-47`.
- Shape: "Decided design", "Prior art"; its findings are in the threads they changed.
- Its record: the survey's report is kept in `path@ventus@docs/grounding/`, one file per project it
  read, on the owner's word of round 14: "The prior art survey results should go into
  docs/grounding/ directory, as one file per investigated project". The root `path@ventus@CLAUDE.md`
  gives that directory its row of the knowledge table, `instructions@knowledge-rows`.
- Harvest: none of its own: each finding lands with the thread it changed, and the findings for
  later items are leads in their issue entries (section "Later consequences").

### ventus's own backends speak the protocol through the crate's public backend API only, ship inside the `ventus` binary and are started by self-spawn `##builtin-through-protocol`

- Proposed by the session, round 2, from the owner's point on built-ins and installation.
- Final state: `approved`, the owner's words, round 3: "builtin-through-protocol looks right." and
  the argument that follows them, quoted below. The round-7 word confirmed it.
- Arguments: `argument@backend-protocol@arg-23`, `argument@backend-protocol@arg-29`,
  `argument@backend-protocol@arg-30`, `argument@backend-protocol@arg-31`,
  `argument@backend-protocol@arg-32`, `argument@backend-protocol@arg-55`,
  `argument@backend-protocol@arg-57`, `argument@backend-protocol@arg-68`,
  `argument@backend-protocol@arg-94`.
- Shape: "Decided design", "Built-ins through the protocol".
- Harvest: at slice 1's harvest, the part that the crate's public backend API is what built-ins
  use, in the root design home, since it is a rule on how other Components depend on `protocol`;
  at the milestone's last landing, the shipping in the binary and the self-spawn, in the root design
  home (this document's harvest row), which the graph-engine item's issue entry cites.
- The owner's words, round 3: "The main idea behind this is that upstreaming a kind or comparator
  stays as simple as possible. A project might choose to add such comparators and kind for generic
  objects that are not yet built-in. If built-ins speak the same protocol,two advantages:" / "any
  custom protocol can use any protocol feature we build for a builtin kind" / "upstreaming a kind is
  nearly no work if the adapter was already in rust, and it is a near 1 to 1 port if in another
  language, which is still considerably simpler than reimplementing with a different logic." /
  "Shipping inside the same binary solves the installation pain that could have occured."
- Relations: it keeps `thread@backend-protocol@identity-in-core` inside ventus and grounds
  `thread@backend-protocol@comparator-role` after the withdrawal. Premortem cause 3 stresses it.

### ventus has at most one request in flight per backend process, only ventus sends requests, a request is cancelled by killing the process, and parallel work uses more instances `##one-request-at-a-time`

- Proposed by the session, round 2, from the survey's finding on cancellation
  (`argument@backend-protocol@arg-41`).
- Final state: `approved`, by the round-7 word; presumed settled from round 3.
- Arguments: `argument@backend-protocol@arg-41`, `argument@backend-protocol@arg-49`,
  `argument@backend-protocol@arg-58`, `argument@backend-protocol@arg-60`,
  `argument@backend-protocol@arg-72`.
- Shape: "Decided design", "One request at a time".
- Harvest: the design home of the Component `protocol`, at slice 1's harvest, with the serving loop.
- The owner's words, round 3, a question: "one-request-at-a-time is meant to simplify writing an
  adapter as I understand it ?" The session answered yes in the same round.
- Relations: it absorbed the notification `executor/ended` of
  `thread@backend-protocol@executor-messages`; its polling cost is answered by `executor/wait`.
  `acceptance@backend-protocol@a1-standard-library-only` reopens it; premortem cause 7 stresses
  it.

### Nothing built against ventus before its first release is supported; the level of support is announced at the release; the README says so `##no-support-before-release`

- Proposed by the owner's word, round 3; the session minted the slug.
- Final state: `approved`, the owner's words, round 3, quoted below. The round-7 word confirmed it.
- Arguments: `argument@backend-protocol@arg-54`, `argument@backend-protocol@arg-56`,
  `argument@backend-protocol@arg-64`, `argument@backend-protocol@arg-69`,
  `argument@backend-protocol@arg-70`.
- Shape: "What is already decided".
- Harvest: done before this document, by the branch's first commit, "Rest the pre-release policy on
  announced lack of support, not on no consumer": the rewritten premise of
  `design@ventus@no-compatibility-before-release` and the README section.
- The owner's words, round 3: "obviously, no project starts using ventus before release. Obviously
  again, we cannot restrict the actions of other people. The correct solution is that even if one
  did, we offer no support for anything that was built against ventus before a first official
  release, from which point we will announce some level of support over new versions and for
  migrations.
  This should be stated in the repo README.md clearly."
- Relations: it unblocked `thread@backend-protocol@protocol-crate`.

### A project names its backends in a TOML manifest, `ventus.toml`, found in the nearest parent directory or named by `--manifest`, recorded resolved in the run, and reused at resume `##project-manifest`

- Proposed by the owner, round 4; the session minted the slug and filled the shape's gaps.
- Final state: `approved`, by the round-7 word. Its own record search, the second, changed it in
  round 4: an optional `root`, backends run in the root, a resume uses the recorded copy, and
  built-in kinds are always present with collisions refused. Its collision rule changed with
  `thread@backend-protocol@comparator-role` in rounds 10 and 11: a collision is two comparators
  with the same kind and the same name, and a project may add a comparator to a built-in kind.
- Arguments: `argument@backend-protocol@arg-79` to `argument@backend-protocol@arg-95`,
  `argument@backend-protocol@arg-97` and `argument@backend-protocol@arg-131`.
- Shape: "Decided design", "The project manifest".
- Harvest: the root design home, at the milestone's last landing (this document's harvest row),
  which the graph-engine item's issue entry cites; the manifest's format is an interface consumers
  write (`argument@backend-protocol@arg-86`).
- The owner's words, round 4: "There's one thing which I'm not sure has been decided, or maybe I
  missed it in the discussion. How does a consumer project declares which adapters to use to ventus
  ?
  My idea for this was to use a toml manifest, which an invocation of ventus would look for in
  parent directories. A project would then be able to write one at project root or in any path, or
  create one in a scratch die when needed.
  This would keep each invocation in a project simple, with the manifest declaring where to find any
  adapter executable and maybe other options coming later, such as controlling scheduling policies,
  for instance."
- Relations: it absorbed the configuration part of `thread@backend-protocol@backend-lifecycle`;
  it gained `[options.<role>]` from `thread@backend-protocol@backend-options`. Premortem cause
  8 stresses it.

### The project and executor roles declare options in `initialize`; values come from the manifest, overridden by `-o`; ventus checks them, then the backend; they travel in `initialize`, are recorded, reused at resume, and resolved in provenance `##backend-options`

- Proposed by the owner's request, round 5; the session minted the slug and proposed the shape.
- Final state: `approved`, by the round-7 word. Its record search, the third, graded
  `goal@strict-verdicts` `conflicts` against it; the session removed the conflict in round 6 by
  restricting options to the project and executor roles
  (`thread@backend-protocol@kind-campaign-options`). The owner was not asked the reading the
  search raised during the discussion; after this document's review, it was put to the owner for the
  checks item, whether a project backend may derive a declared comparison from a campaign option:
  Q1 of `issue@ventus@checks-and-references`.
- Arguments: `argument@backend-protocol@arg-98` to `argument@backend-protocol@arg-104`,
  `argument@backend-protocol@arg-108`, `argument@backend-protocol@arg-110`,
  `argument@backend-protocol@arg-112`, `argument@backend-protocol@arg-114`,
  `argument@backend-protocol@arg-116`.
- Shape: "Decided design", "Options a backend declares".
- Harvest: the design home of the Component `protocol`, at slice 3's harvest, for the declaration
  and the passing in `initialize`; the root design home, at the milestone's last landing (this
  document's harvest row), for the validation, `-o`, `ventus options`, the recording and the reuse
  at resume, which the issue entries of the graph-engine item and of the resume item cite.
- The owner's words, round 5: "I think there's a few other items we did not discuss, which need to
  enter the protocol.
  in particular, a project should be able to define its own runtime options that the adapter would
  use. For example, the triocfd adapter would choose which triocfd build to use between optim
  (default) and semi_optim.
  How could that be passed in to ventus then to the adapter ?"; round 6: "agreed those four threads.
  They might not be in scope of what is needed in the current milestone yet, I mostly wanted to make
  sure they were considered."
- Relations: it generalises the earlier tool's `#executable-choice`.

### A backend inherits ventus's environment, which is not recorded; provenance reports what was used, and a resume compares provenance `##backend-environment`

- Proposed by the session, round 5, "my proposal".
- Final state: `approved`, by the round-7 word. "a resume compares provenance" was added in round 6.
- Arguments: `argument@backend-protocol@arg-105`, `argument@backend-protocol@arg-109`,
  `argument@backend-protocol@arg-112`, `argument@backend-protocol@arg-116`.
- Shape: "Decided design", "The environment of a backend".
- Harvest: the design home of the Component `protocol`, at slice 2's harvest, for the inheritance:
  the supervision spawns a backend with ventus's environment. The root design home, at the
  milestone's last landing (this document's harvest row), for the rest: the environment is not
  recorded, the backend reports what it used, and a resume compares that provenance, which the
  issue entries of the graph-engine item and of the resume item cite. What follows a difference
  stays with the resume item.
- The owner's words, round 6: "agreed those four threads. They might not be in scope of what is
  needed in the current milestone yet, I mostly wanted to make sure they were considered." In round 6
  the session wrote "I've recorded the four threads as agreed", while its round-6 checkpoint listed
  them `presumed-settled`; the round-7 word closed them.

### `project/studies` returns every study with a stable identity, labels and a skip reason; ventus filters them by patterns; the selection as given and the resolved list are recorded `##study-selection`

- Proposed by the session, round 5, "my proposal".
- Final state: `approved`, by the round-7 word. "identities stable across campaigns" was added in
  round 6.
- Arguments: `argument@backend-protocol@arg-106`, `argument@backend-protocol@arg-109`,
  `argument@backend-protocol@arg-111`, `argument@backend-protocol@arg-113`,
  `argument@backend-protocol@arg-115`, `argument@backend-protocol@arg-117`,
  `argument@backend-protocol@arg-118`.
- Shape: "Decided design", "Selection of studies".
- Harvest: the design home of the Component `protocol`, at slice 3's harvest, for the answer of
  `project/studies`, stable identities included, which the history item's issue entry cites; the
  root design home, at the milestone's last landing (this document's harvest row), for the filtering
  by patterns and the recording of the selection, which the issue entries of the graph-engine item
  and of the run-record item cite. This document's commit rewrites the part of
  `issue@ventus@run-record-and-provenance` that this thread decides.
- The owner's words, round 6: as for `thread@backend-protocol@backend-environment`.
- Relations: premortem cause 9 stresses it.

### Warnings and skip reasons travel in the answers; stderr stays the log; a skipped study is shown, and its verdict is the checks item's `##backend-diagnostics`

- Proposed by the session, round 5, "my proposal".
- Final state: `approved`, by the round-7 word. "a skipped study shown, its verdict for the checks
  item" was added in round 6.
- Arguments: `argument@backend-protocol@arg-107`, `argument@backend-protocol@arg-111`,
  `argument@backend-protocol@arg-115`.
- Shape: "Decided design", "Diagnostics in answers".
- Harvest: the design home of the Component `protocol`, at slice 3's harvest. The verdict of a
  skipped study is no decision of this milestone: it stays with the checks item, whose issue entry
  holds it as Q2.
- The owner's words, round 6: as for `thread@backend-protocol@backend-environment`.

### The argument from reuse for the comparator role, that a kind must be adaptable apart from a project so that other projects can reuse it, is ruled out `##reuse-argument-for-kinds`

- Proposed by the session, round 1, as the ground of `thread@backend-protocol@comparator-role`
  (`argument@backend-protocol@arg-15`). It is a checkpoint row with no slug of its own in the
  discussion; this document gives it this slug.
- Final state: `ruled-out`, by the round-7 word. The session withdrew it in round 2 on the owner's
  answer, and every checkpoint from round 3 listed it `ruled-out`, "withdrawn on your word".
- Arguments: `argument@backend-protocol@arg-15`, `argument@backend-protocol@arg-24`,
  `argument@backend-protocol@arg-27`.
- Shape: "Losing alternatives".
- Harvest: judged at slice 3's harvest under
  `skill@knowledge-architect-decision-recording@losing-alternatives`.
- The fact that decided it, the owner's words, round 2: "Reusing a comparator of another project is
  something a project has to decide by itself though. I do not see how this bears on our design."

### Campaign options declared by the comparator role are ruled out, since they would loosen checks that no artifact declared `##kind-campaign-options`

- Proposed by the session, round 5, in the shape of `thread@backend-protocol@backend-options`,
  which let any role declare options. It is a checkpoint row with no slug of its own in the
  discussion; this document gives it this slug.
- Final state: `ruled-out`, by the round-7 word. The round-6 checkpoint listed it: "defeated by
  `goal@strict-verdicts`: they would loosen checks that no result declared".
- Arguments: `argument@backend-protocol@arg-108`, `argument@backend-protocol@arg-110`,
  `argument@backend-protocol@arg-114`.
- Shape: "Losing alternatives".
- Harvest: the `rejected` home of the Component `protocol`, at slice 3's harvest, where
  `skill@knowledge-architect-decision-recording@losing-alternatives` admits it.
- The argument that closed it: `goal@strict-verdicts` admits a looser comparison only where "the
  project declared [it] for that result" (`argument@backend-protocol@arg-114`); a campaign
  option set by `-o` is no declaration for an artifact.

### "backend" names every program that ventus talks to: the project backend, the executor backend and the comparator backend `##backend-term`

- Proposed by the owner, round 8, as a question on the term; the session minted the slug.
- Final state: `approved`, on the owner's word of round 9, for "backend" everywhere. The name of the
  third role, "comparator backend", is the session's choice among the owner's options, put to the
  owner as D1 and approved by the owner by name in round 20, "D1 agreed on the term. I defended it
  myself after refusing it initially." (section "Defaults awaiting the owner"). In
  round 10 the owner wrote that "comparator backend" alone left out kinds; the session answered that
  once a backend declares only comparators, the name fits (`argument@backend-protocol@arg-132`).
- Arguments: `argument@backend-protocol@arg-119`, `argument@backend-protocol@arg-120`,
  `argument@backend-protocol@arg-121`, `argument@backend-protocol@arg-122`,
  `argument@backend-protocol@arg-123`, `argument@backend-protocol@arg-127`,
  `argument@backend-protocol@arg-132`, `argument@backend-protocol@arg-139`,
  `argument@backend-protocol@arg-140`, `argument@backend-protocol@arg-141`,
  `argument@backend-protocol@arg-142`.
- Shape: "Decided design", "The term backend".
- Harvest: done for the term, by the commit "Record the vocabulary of backends and artifacts as
  design heads": `design@ventus@backend-term`, and, for the name of the third role, #backend-term →
  `design@ventus@comparator-backend-term`. Their rivals are judged as `rejected` entries at the
  harvest of the slice that builds the names they would rename, as the document's harvest says.
  The vocabulary of every head harvested from this milestone follows them, at each slice's harvest.
  The goals home, `register@goal`, keeps "backend" on the owner's word of round 16, and defines it
  in its head, in its general meaning, on the owner's word of round 17; the owner's words of rounds
  17 and 18 are in `thread@backend-protocol@artifact-term`.
- The owner's words, round 8: "Also, this is a bit late, but where does the term "adapter" comes
  from ? I was using backend in the previous tool, it seemed a bit more explicit to me"; round 9:
  "Is the term "adapter" one that someone with average background in software dev understand at a
  read ? I don't think so, I never met it before in such context. I'd keep backend everywhere. I
  only started using adapter by mimicing you, but I don't think it is a general term.
  FOr artefacts, kind backend reads poorly, but artefact backend or comparator backend looks clear
  to me. Or artifact provider.
  The lsp standard uses provider for these kind of things too."; round 10: "I would not use just
  "comparator backend", since the backend a project can provide cover 2 sets of distinct things:
  artefact kinds, and comparators, which can be added to either an existing artefact kind (builtin or
  not)."; round 11: "agreed on these changes."; round 16, on "backend" in the goals: "I think the
  goals should use the backend term too. It is a term generic enough that it has a definition
  without this project existing, which is sufficient justification to use it here IMO."
- Relations: its rivals, "adaptation", "adapter", "plugin", and for the third role "kind backend",
  "artifact backend" and "artifact provider", in "Losing alternatives".

### What a project backend declares for checking is an "artifact"; the goals say "result" for any output of a study, and "checked result" for one the project selects `##artifact-term`

- Proposed by the owner, round 10; the session minted the slug.
- Final state: `approved`, on the owner's word of round 11. Its goals' side, how the goals name
  what a project checks, was put to the owner as Q3 after round 14 and ruled in rounds 15 and 16.
- Arguments: `argument@backend-protocol@arg-126`, `argument@backend-protocol@arg-129`,
  `argument@backend-protocol@arg-133`, `argument@backend-protocol@arg-138`,
  `argument@backend-protocol@arg-139`, `argument@backend-protocol@arg-141`,
  `argument@backend-protocol@arg-142`.
- Shape: section "Names", "an artifact"; "Decided design", "The term artifact".
- Harvest: done for the term, by the commit "Record the vocabulary of backends and artifacts as
  design heads": `design@ventus@artifact-term`; its rival is judged as a `rejected` entry at slice
  3's harvest, as the document's harvest says. The vocabulary of every head harvested from this
  milestone follows it, at each slice's harvest; the issue entries of the later items were reworded
  by the commit that recorded this thread, where "result" meant what a project backend declares for
  checking. The goals home says "result" and
  "checked result", as the owner ruled in rounds 15 and 16, and "declares" and "declared results",
  as the owner ruled in rounds 17 and 18.
- The owner's words, round 10: "So you also changed the "artifact" term to "result" ? Result is too
  wide. The whole point here is that a project backend does not compare every result, but a selected
  set of artifacts of specific kinds and using specific comparators.
  I agree the goal should use a generic "result", but the design and the project should keep the
  "artifact" term, they are not the same."; round 11: "agreed on these changes. The terminology I
  had in mind got lost when writing the goals, which we did in this session before compaction and
  designing this milestone.
  Probably happened because goal standard asks to use generic terms and avoid refering to design
  decisions."; Q3, as the session put it after round 14: "(A) No goal changes: in the goals, a
  result is already what a project declares for checking, and the rest are outputs; the design's
  artifact is how the protocol carries a result. (B) The goals change: a result is any output, and a
  project selects which ones are checked. The goals' head becomes "A study produces results, and the
  project declares which of them are checked; each declared result is checked: …".
  goal@strict-verdicts binds only declared results."; round 15: "Q3: I would go for B. Otherwise
  the goal is not clear enough I think"; round 16, answering the session's draft of the goals'
  rewording: "Agreed on the vocabulary changes for results and backends."; round 17, answering the
  session's three rewordings of the goals, the definition of a backend and "declares" in the goals'
  head, and "declared results" in `goal@campaign-history`: "The definitions can enter the goals. But
  they should probably be given outside any specific goal, at the begining of the file, no ?"; round
  18, after the session answered that both definitions go in the head's paragraph of shared words,
  before any goal, and asked for the third rewording: "yes to the las one too"
- Relations: it renames `project/results` to `project/artifacts`; its rival, "result" in the
  design, in "Losing alternatives".

### `project/artifacts` also lists attachments: files the record keeps and the report links, which no comparator checks, each a run-relative path or an error saying why it was not produced `##study-attachments`

- Proposed by the session, round 11, from the comparison with the earlier tool.
- Final state: `argued`, closed by the argument below.
- Arguments: `argument@backend-protocol@arg-134`.
- Shape: "Decided design", "Messages of the project role"; slice 3's message drafts.
- Harvest: the design home of the Component `protocol`, at slice 3's harvest, as part of the
  interface of `project/artifacts`; the keeping of attachments in the record, in the root design
  home at the milestone's last landing (this document's harvest row), which the run-record item's
  issue entry cites. How the report links them stays with the report item, a lead in its entry.
- The argument that closed it: `goal@durable-record` says "The record holds ventus's own logs and
  those the project declares", and the protocol had no field to declare a file kept but never
  checked; declared as an artifact, a file whose bytes change on every run, such as an archive,
  would fail byte identity.

### `project/artifacts` is asked also after a study's task failed, and each declared artifact may carry "not produced", with its reason `##artifacts-after-failure`

- Proposed by the session, round 11, from the comparison with the earlier tool.
- Final state: `argued`, closed by the argument below.
- Arguments: `argument@backend-protocol@arg-135`.
- Shape: "Decided design", "Messages of the project role"; slice 3's message drafts.
- Harvest: the design home of the Component `protocol`, at slice 3's harvest; that ventus asks
  `project/artifacts` after a failed task too, in the root design home at the milestone's last
  landing (this document's harvest row), which the graph-engine item's issue entry cites. How an
  artifact not produced enters the verdict stays with the checks item, a lead in its entry.
- The argument that closed it: `goal@strict-verdicts` says "A checked result missing on either side
  is shown, never passed over". A study whose task failed still has artifacts to show, and an artifact
  missing for a reason the project backend knows must say so.

### `comparator/compare` takes the campaign side and the reference side, either one absent; a comparator declares whether it needs a reference or judges one side alone; every comparator accepts an absent side and still writes its display `##one-sided-check`

- Proposed by the session, round 11, from the comparison with the earlier tool.
- Final state: `argued`, closed by the argument below.
- Arguments: `argument@backend-protocol@arg-136`.
- Shape: "Decided design", "Messages of the comparator role"; slice 3's message drafts.
- Harvest: the design home of the Component `protocol`, at slice 3's harvest, as part of the
  interface of `comparator/compare` and of a comparator's declaration. The verdict of a one-sided
  check stays with the checks item, and the display of a side absent with the report item, each a
  lead in its entry.
- The argument that closed it: the goals' head says each checked result is compared with the
  matching result of a reference "or judged by a criterion the project declares, such as an error
  bound", and `goal@strict-verdicts` says a checked result "missing from the reference is shown as
  new". A comparison
  that takes two paths can neither judge a criterion on one artifact nor show an artifact with no
  reference side.
- Relations: it changes the two paths of `thread@backend-protocol@comparison-as-task`, and adds a
  declaration to each comparator of `thread@backend-protocol@comparator-role`.

## Arguments

Each argument as given. Its round follows the numbering of "Status and audience". The key words are
verbatim; a label before them, such as "Rival:", is the extraction's. From
`argument@backend-protocol@arg-119` on, the arguments of rounds 8 to 11 are grouped by thread, not
in order of appearance: `argument@backend-protocol@arg-124` and `argument@backend-protocol@arg-125`,
of round 8, follow the arguments of round 9 on the term, and `argument@backend-protocol@arg-140`, of
round 8, follows those of round 16, since it was extracted after them, and
`argument@backend-protocol@arg-141`, of round 16, follows it for the same reason. In rounds 8 to 11
the owner's key words are verbatim, and the session's are its answer as it reported it, not
verbatim, since those rounds were recorded without the transcript.

### Compact JSON holds no raw newline, so one line can carry one message `##arg-1`

Round 1, the session. Threads: `thread@backend-protocol@transport-framing`.

Key words: "compact JSON never contains a raw newline, since RFC 8259 §7 requires control characters inside strings to be escaped."

### Reading one message per line needs only the standard library of a language `##arg-2`

Round 1, the session. Threads: `thread@backend-protocol@transport-framing`, `criterion@backend-protocol@no-sdk-needed`.

Key words: "reading a message becomes `for line in sys.stdin`, or `read -r` in a shell. That serves #no-sdk-needed."

### LSP framing makes each author write a header parser `##arg-3`

Round 1, the session. Threads: `thread@backend-protocol@transport-framing` (against LSP framing).

Key words: "works in any language, but each author has to write a header parser."

### gRPC needs code generation in every language and fails the standard-library criterion `##arg-4`

Round 1, the session. Threads: `thread@backend-protocol@transport-framing` (against gRPC, go-plugin).

Key words: "needs code generation in every language, so it fails #no-sdk-needed."

### One process per call makes every task end a poll, since only a parent receives an exit status `##arg-5`

Round 1, the session. Threads: `thread@backend-protocol@transport-framing` (against one process per call).

Key words: "only a process's parent receives its exit status (POSIX `waitpid`), so a local executor built this way needs a wrapper around every task to write that status to a file. Every end of a task becomes a poll."

### Any version difference is refused, and capabilities never exist to accept an earlier version `##arg-6`

Round 1, the session. Threads: `thread@backend-protocol@version-exchange`.

Key words: "Any difference is refused, as `instructions@no-compatibility` requires." / "They never exist to accept an earlier version."

### A capability the campaign needs and a backend lacks is refused when the campaign is created `##arg-7`

Round 1, the session. Threads: `thread@backend-protocol@version-exchange`.

Key words: "A capability the campaign needs and an adaptation lacks is refused when the campaign is created, not days into it."

### The backend gives its own name and version, which the record keeps `##arg-8`

Round 1, the session. Threads: `thread@backend-protocol@version-exchange`.

Key words: "The adaptation also gives its own name and version, which the record keeps for `goal@traceable-verdicts`."

### One program may hold several roles, so a project's own kinds need no second program `##arg-9`

Round 1, the session. Threads: `thread@backend-protocol@backend-roles`.

Key words: "One program can then serve a project and its own kinds of results." Rival: "one program per role, which is simpler to check. Its cost is that a project's own kinds need a second program."

### stderr goes into the run's log, and an executor's death leaves its tasks running `##arg-10`

Round 1, the session. Threads: `thread@backend-protocol@backend-lifecycle`.

Key words: "stderr goes into the run's log for that adaptation (`goal@durable-record`)." / "Death of an executor adaptation leaves its tasks running."

### Statelessness makes restart, reattach and resume need no new messages `##arg-11`

Round 1, the session. Threads: `thread@backend-protocol@stateless-backends`.

Key words: "What it enables: the restart after a death in #adaptation-lifecycle, the reattach of a restarted ventus, and resume, all without new messages." Cost: "an adaptation may re-read its files on each request." Rival: "That rival makes every restart of ventus or of an adaptation a protocol problem."

### Work done inside a backend can be neither placed by the scheduler nor reached by a stop `##arg-12`

Round 1, the session. Threads: `thread@backend-protocol@heavy-work-as-tasks`.

Key words: "work done inside the adaptation, on the core's host, cannot be placed by the scheduler (`goal@campaign-ends-early`), and a stop cannot reach it through a handle (`goal@complete-stop`)."

### Reference supply keeps the premise of the no-reader decision alive `##arg-13`

Round 1, the session. Threads: `thread@backend-protocol@reference-supply`.

Key words: "This keeps alive the premise of `design@ventus@no-reader-for-earlier-tool-records`: TrioCFD can bring vnv-pipeline's outputs through its own adaptation."

### An undeclared resource name is refused at campaign creation `##arg-14`

Round 1, the session. Threads: `thread@backend-protocol@task-description`.

Key words: "A resource name the executor does not declare is refused when the campaign is created, which closes what remained of the spec's premortem item 5." (Reworded in round 3, `argument@backend-protocol@arg-75`.)

### A kind declared by the project backend alone would be written again for each project `##arg-15`

Round 1, the session. Threads: `thread@backend-protocol@comparator-role` (against a kind declared by the project backend alone), `thread@backend-protocol@reuse-argument-for-kinds`.

Key words: "A CGNS kind would then have to be written again for each project, which `goal@reuse-across-projects` argues against." (Withdrawn in round 2, `argument@backend-protocol@arg-27`.)

### WebAssembly plug-ins would restrict backends to languages that compile to WebAssembly `##arg-16`

Round 1, the session. Threads: `thread@backend-protocol@comparator-role` (against WebAssembly plug-ins).

Key words: ""Any language" then means only languages that compile to WebAssembly, which fails `goal@easy-adaptation` for Python, for example."

### A comparison inside the comparator backend's process escapes the scheduler and the stop `##arg-17`

Round 1, the session. Threads: `thread@backend-protocol@comparison-as-task`.

Key words: Rival: "That is simpler, but a comparison of large fields would escape the scheduler and the stop." Cost: "a result-file format besides the messages."

### A report opened from disk cannot fetch result files, so a viewer run at view time would embed data anyway `##arg-18`

Round 1, the session. Threads: `thread@backend-protocol@display-at-check`.

Key words: "A report opened from disk cannot load the result files: Chromium refuses `fetch` of `file://` URLs by default. So the rival would have to embed the data at check time anyway." / "This is an assumption from the browser's documented behaviour, not measured here."

### "Identical" read as the same bytes; a kind's own default comparator would be a claim ventus cannot check `##arg-19`

Round 1, the session. Threads: `thread@backend-protocol@identity-in-core`.

Key words: "Reading of `goal@strict-verdicts`: "identical" means the same bytes." Rival: "ventus trusts a claim made by an adaptation it cannot check." Cost: "a project must declare a comparison for every result whose bytes change from run to run, a PDF with a date for example."

### A minimal Python test backend checks the standard-library criterion against the real thing `##arg-20`

Round 1, the session. Threads: `thread@backend-protocol@milestone-scope`, `criterion@backend-protocol@no-sdk-needed`.

Key words: "a minimal test adaptation in Python with only the standard library, which checks #no-sdk-needed against the real thing."

### Backends are expected in Python, Rust and maybe C++; shell discouraged, not ruled out `##arg-21`

Round 2, the owner. Threads: `thread@backend-protocol@transport-framing`, `criterion@backend-protocol@no-sdk-needed` (a fact asked in round 1).

Key words: "Beside python, I would discourage adapters written in shell scripts, but not rule them out either." / "I also expect that some written  in c++ might happen."

### Other Rust projects plan backends that link ventus's protocol crates `##arg-22`

Round 2, the owner. Threads: `thread@backend-protocol@protocol-crate`.

Key words: "I plan on using this tool in other rust projects which would write an adapter in rust (so they could be even easier to write by linking to our own crates shipping the protocol serializer/deserializers and types)."

### A project ships comparisons for its own formats; ventus's own kinds should use the same protocol `##arg-23`

Round 2, the owner. Threads: `thread@backend-protocol@comparator-role`, (later also `thread@backend-protocol@builtin-through-protocol`).

Key words: "a specific project can ship its own ways to compare artifacts that have very specific constraints or formats." / "Our own kinds and adapters should probably make use of the same protocol as externally provided ones, if possible (though this might make installation more complicated, so I'm not sure)."

### Reusing another project's comparator is that project's decision and does not bear on the design `##arg-24`

Round 2, the owner. Threads: `thread@backend-protocol@comparator-role`, `thread@backend-protocol@backend-roles`, `thread@backend-protocol@reuse-argument-for-kinds`.

Key words: "Reusing a comparator of another project is something a project has to decide by itself though. I do not see how this bears on our design."

### A Rust project linking the crate before the first release would be a consumer, failing a premise of the pre-release decision `##arg-25`

Round 2, the session. Threads: `thread@backend-protocol@protocol-crate`, `design@ventus@no-compatibility-before-release`.

Key words: "A Rust project that links the crate before the first release is a consumer, so that premise would fail for the crate."

### Python, Rust and C++ read a line with their standard library; LSP libraries would bring LSP's own types `##arg-26`

Round 2, the session. Threads: `thread@backend-protocol@transport-framing`.

Key words: "Python, Rust and C++ can all read a line with their standard library (`sys.stdin`, `BufRead::lines`, `std::getline`). A `Content-Length` header is a parser every author writes. The rival keeps one advantage: existing LSP libraries. They come with LSP's own types, though, so all ventus would reuse is the framing."

### The reuse argument for the comparator role is withdrawn; the thread rests on ventus's own kinds instead `##arg-27`

Round 2, the session. Threads: `thread@backend-protocol@comparator-role` (withdraws `argument@backend-protocol@arg-15`), `thread@backend-protocol@reuse-argument-for-kinds`.

Key words: "I withdraw the argument I gave for #kind-adaptation from `goal@reuse-across-projects`." New ground: "ventus's own kinds have no project to belong to, and you want them to use the same protocol as external ones."

### The crate becomes an interface others consume, so it earns a design head when built `##arg-28`

Round 2, the session. Threads: `thread@backend-protocol@protocol-crate`.

Key words: "The crate becomes an interface others consume, so it earns a design head when it is built."

### Built-ins that speak the protocol exercise it from the first campaign `##arg-29`

Round 2, the session. Threads: `thread@backend-protocol@builtin-through-protocol`.

Key words: "every built-in exercises the protocol from the first campaign. A message the protocol lacks then shows up in ventus's own work, not first in an external author's. That is the failure of premortem item 1 of the split spec."

### Built-ins ship inside the ventus binary, so installing ventus stays one binary `##arg-30`

Round 2, the session. Threads: `thread@backend-protocol@builtin-through-protocol`.

Key words: "**To avoid the installation cost you raised,** they ship inside the `ventus` binary." / "Installing ventus is then still one binary." Cost: "a process and serialisation for every built-in. A built-in kind's comparison is already a task under #comparison-as-task, so it gets a process of its own either way."

### In-process built-ins never exercise the protocol; one program per built-in costs installation `##arg-31`

Round 2, the session. Threads: `thread@backend-protocol@builtin-through-protocol` (rivals).

Key words: Rival A: "Calls are cheaper, but the built-ins never exercise the protocol, which defeats the reason above." Rival B: "It works, but it is the installation cost you raised."

### Byte identity is no kind: it stays in ventus itself `##arg-32`

Round 2, the session. Threads: `thread@backend-protocol@identity-in-core`, `thread@backend-protocol@builtin-through-protocol`.

Key words: "**#identity-in-core is not a kind:** it is the check that applies when no comparison is declared. It stays in ventus itself under this thread."

### MCP stdio already runs JSON-RPC with newline framing `##arg-33`

Round 2, the prior-art survey agent, relayed by the session. Threads: `thread@backend-protocol@transport-framing`. Grounding: `path@ventus@docs/grounding/mcp.md`, `path@ventus@docs/grounding/json-rpc.md`.

Key words: "**MCP stdio** uses JSON-RPC with newline framing: "Messages are delimited by newlines, and MUST NOT contain embedded newlines."" / "**Confirms** one JSON message per line".

### Anything printing to stdout corrupts the stream, so no task inherits the executor's stdio `##arg-34`

Round 2, the prior-art survey agent, relayed by the session. Threads: `thread@backend-protocol@transport-framing`. Grounding: `path@ventus@docs/grounding/mcp.md`, `path@ventus@docs/grounding/go-plugin.md`.

Key words: "A library inside an adaptation that prints to stdout corrupts the stream. So does a task process that inherits the executor adaptation's stdout (inference). The executor adaptation must never let a task inherit its stdin or stdout."

### MCP removed JSON-RPC batching, so batches are banned `##arg-35`

Round 2, the prior-art survey agent, relayed by the session. Threads: `thread@backend-protocol@transport-framing`. Grounding: `path@ventus@docs/grounding/mcp.md`, `path@ventus@docs/grounding/json-rpc.md`.

Key words: "MCP 2025-06-18 removed JSON-RPC batching" / "**Adds** a ban on JSON-RPC batches."

### Exact version refusal with supported and requested; nothing accepted before initialize `##arg-36`

Round 2, the prior-art survey agent, relayed by the session. Threads: `thread@backend-protocol@version-exchange`. Grounding: `path@ventus@docs/grounding/go-plugin.md`, `path@ventus@docs/grounding/ctest.md`, `path@ventus@docs/grounding/mcp.md`, `path@ventus@docs/grounding/lsp.md`, `path@ventus@docs/grounding/dap.md`.

Key words: "go-plugin and CTest refuse any version they do not know. MCP's error shape (`supported`, `requested`) gives the user both versions" / "Requests sent before `initialize` get -32002." / "DAP and LSP chose flags over versions so that old clients keep working. ventus rejects that goal before its first release."

### A comparator backend must report its name and version, which the core records with each verdict `##arg-37`

Round 2, the prior-art survey agent, relayed by the session. Threads: `thread@backend-protocol@version-exchange`, `thread@backend-protocol@comparator-role`. Grounding: `path@ventus@docs/grounding/lsp.md`, `path@ventus@docs/grounding/bsp.md`, `path@ventus@docs/grounding/drmaa2.md`.

Key words: "`goal@traceable-verdicts` requires the comparison to be named "at which version". So a kind adaptation must report its name and version at `initialize`, and the core records them with each verdict (inference)."

### Stop by closing stdin, then SIGTERM, then SIGKILL; a stateless backend needs no shutdown request `##arg-38`

Round 2, the prior-art survey agent, relayed by the session. Threads: `thread@backend-protocol@backend-lifecycle`. Grounding: `path@ventus@docs/grounding/mcp.md`, `path@ventus@docs/grounding/go-plugin.md`, `path@ventus@docs/grounding/lsp.md`.

Key words: "MCP's sequence is the simplest that works in any language: close stdin, wait, SIGTERM, wait, SIGKILL." / "That rule also covers the death of the core, which closes the pipe, so no `processId` watch is needed (inference)." / "An LSP-style `shutdown` request helps only if an adaptation has work to finish before it exits. A stateless adaptation has none (inference)."

### Prior art bounds start time and restarts `##arg-39`

Round 2, the prior-art survey agent, relayed by the session. Threads: `thread@backend-protocol@backend-lifecycle`. Grounding: `path@ventus@docs/grounding/go-plugin.md`, `path@ventus@docs/grounding/lsp.md`.

Key words: "Start times out after 1 minute by default (`StartTimeout`)." / "VS Code stops after 5 crashes in 180 seconds"

### The host owning the list of jobs is established practice; persisted sessions are a cost `##arg-40`

Round 2, the prior-art survey agent, relayed by the session. Threads: `thread@backend-protocol@stateless-backends`. Grounding: `path@ventus@docs/grounding/snakemake-executor-plugins.md`, `path@ventus@docs/grounding/parsl.md`, `path@ventus@docs/grounding/psij.md`, `path@ventus@docs/grounding/drmaa2.md`.

Key words: "Snakemake and Parsl already work this way: the host owns the list of jobs and passes it in at every status call." / "PSI/J needs an exit-code file to report a result after it reattaches, and DRMAA2 needs a persisted session."

### Cancellation requires reading stdin during a request, which a single-threaded loop cannot `##arg-41`

Round 2, the prior-art survey agent, relayed by the session. Threads: `thread@backend-protocol@one-request-at-a-time` (minted after this argument). Grounding: `path@ventus@docs/grounding/lsp.md`, `path@ventus@docs/grounding/dap.md`.

Key words: "cancellation and progress require the adaptation to read stdin while it works on a request. A single-threaded adaptation that reads one line, works, then answers cannot see a cancel." / "If it may, cancellation falls back to killing the adaptation process (inference)."

### Scheduler-facing tools poll and batch their status and cancel calls `##arg-42`

Round 2, the prior-art survey agent, relayed by the session. Threads: `thread@backend-protocol@executor-messages`. Grounding: `path@ventus@docs/grounding/psij.md`, `path@ventus@docs/grounding/parsl.md`, `path@ventus@docs/grounding/snakemake-executor-plugins.md`, `path@ventus@docs/grounding/nextflow.md`, `path@ventus@docs/grounding/drmaa2.md`.

Key words: "Every scheduler-facing tool read here polls, and DRMAA2 lets notifications drop events. A notification can be at most a hint to poll early." / "PSI/J, Parsl, Snakemake and Nextflow all batch their status and cancel calls, to spare the scheduler."

### A handle that keeps only a PID loses the exit code after a reattach `##arg-43`

Round 2, the prior-art survey agent, relayed by the session. Threads: `thread@backend-protocol@executor-messages`. Grounding: `path@ventus@docs/grounding/psij.md`, `path@ventus@docs/grounding/nextflow.md`.

Key words: "A local executor that keeps only a PID reproduces PSI/J's known defect, and that breaks `goal@resumable-campaigns`: a task must not be taken as passed when its exit code is lost."

### A kill is a request; a task may start twice; timed out is apart from failed `##arg-44`

Round 2, the prior-art survey agent, relayed by the session. Threads: `thread@backend-protocol@executor-messages`. Grounding: `path@ventus@docs/grounding/psij.md`, `path@ventus@docs/grounding/drmaa2.md`, `path@ventus@docs/grounding/parsl.md`.

Key words: "a kill is a request, not a result (PSI/J)" / "DRMAA2 has REQUEUED, so a scheduler may start a task twice." / "timed out, kept apart from failed (Parsl)"

### The task description needs stdout and stderr files, a walltime, a filesystem rule and room for new fields `##arg-45`

Round 2, the prior-art survey agent, relayed by the session. Threads: `thread@backend-protocol@task-description`. Grounding: `path@ventus@docs/grounding/psij.md`, `path@ventus@docs/grounding/drmaa2.md`, `path@ventus@docs/grounding/flux-jobspec.md`, `path@ventus@docs/grounding/snakemake-executor-plugins.md`, `path@ventus@docs/grounding/nextflow.md`.

Key words: stdout/stderr: "ventus needs them in the record (`goal@durable-record`)"; walltime: ""specifying a walltime is often necessary to prevent LRMs from prematurely terminating a job""; shared filesystem: "ventus must decide whether the run directory is visible from every host."; free keys: "PSI/J needed a new field later (`memory`, added in 2025)."

### A core count alone does not say threads or MPI ranks `##arg-46`

Round 2, the prior-art survey agent, relayed by the session. Threads: `thread@backend-protocol@parallel-launch` (minted after this argument). Grounding: `path@ventus@docs/grounding/psij.md`, `path@ventus@docs/grounding/flux-jobspec.md`.

Key words: "A `cores` count alone does not say whether a task is one process with 8 threads or 8 MPI ranks, and a Slurm executor needs to know (inference)."

### What came late to other protocols changed interfaces others consume `##arg-47`

Round 2, the prior-art survey agent, relayed by the session. Threads: all protocol threads. Grounding: `path@ventus@docs/grounding/lsp.md`, `path@ventus@docs/grounding/jupyter-messaging.md`, `path@ventus@docs/grounding/mcp.md`, `path@ventus@docs/grounding/go-plugin.md`, `path@ventus@docs/grounding/psij.md`, `path@ventus@docs/grounding/snakemake-executor-plugins.md`.

Key words: "The first version should carry items 1, 3, 5 and 6, at least as stated rules. Each changed an interface others consume when it came late."

### Measured: PSI/J reports exit code 0 after reattach; go-plugin refuses inexact versions `##arg-48`

Round 2, the session, a measurement on the sources the survey downloaded. Threads: `thread@backend-protocol@executor-messages`, `thread@backend-protocol@version-exchange`. Grounding: `path@ventus@docs/grounding/psij.md`, `path@ventus@docs/grounding/go-plugin.md`.

Key words: "**PSI/J:** after a reattach, its local executor reports exit code 0 for every job (`psij-local.py:212` and `:380`)." / "**go-plugin:** it refuses any plugin whose version is not an exact match (`goplugin-client.go:1051`)."

The corpus, what each file states at the lines cited, and the command that shows each again are in
the section "A measurement of the design session" of `path@ventus@docs/grounding/psij.md` and of
`path@ventus@docs/grounding/go-plugin.md`, their one home.

### One request at a time makes a backend a read-work-write loop with no concurrency `##arg-49`

Round 2, the session. Threads: `thread@backend-protocol@one-request-at-a-time`.

Key words: "a loop that reads a line, works, and writes a line. It needs no threads and no asynchronous I/O, in Python, C++ or shell." / "Under #stateless-adaptations, that loses only the request in flight." Cost: "A dependent task can start up to one polling interval after its dependency ends." Rival: "Every author would then write concurrent code."

### ventus must not count a task as passed when its exit code is lost `##arg-50`

Round 2, the session. Threads: `thread@backend-protocol@executor-messages`.

Key words: "ventus must not count a task as passed when its exit code is lost (`goal@resumable-campaigns`, `goal@strict-verdicts`)."

### No unsetting of variables: a project wraps its command to clear the environment `##arg-51`

Round 2, the session. Threads: `thread@backend-protocol@task-description`.

Key words: "**No unsetting of variables:** a project that needs a clean environment wraps its command in `env -i …`."

### The project's command launches its own ranks; an executor-owned launcher fights projects with their own `##arg-52`

Round 2, the session. Threads: `thread@backend-protocol@parallel-launch`.

Key words: "The project's command launches its own ranks, as TrioCFD's `trust` launches `mpirun` itself, and inside a Slurm allocation `mpirun` takes the allocation it is given." Rival: "That is more portable, but it fights a project that has its own launcher."

### LSP framing has no advantage left once MCP confirms line framing `##arg-53`

Round 2, the session. Threads: `thread@backend-protocol@transport-framing`. Grounding: `path@ventus@docs/grounding/mcp.md`, `path@ventus@docs/grounding/lsp.md`.

Key words: delta note: "confirmed by MCP; LSP framing has no advantage left"

### No support for anything built on ventus before its first release `##arg-54`

Round 3, the owner. Threads: `thread@backend-protocol@no-support-before-release`, `thread@backend-protocol@protocol-crate`.

Key words: "obviously, no project starts using ventus before release. Obviously again, we cannot restrict the actions of other people. The correct solution is that even if one did, we offer no support for anything that was built against ventus before a first official release"

### Built-ins speak the protocol so that upstreaming a kind stays cheap, and one binary removes installation pain `##arg-55`

Round 3, the owner. Threads: `thread@backend-protocol@builtin-through-protocol`.

Key words: "The main idea behind this is that upstreaming a kind or comparator stays as simple as possible." / "any custom protocol can use any protocol feature we build for a builtin kind" / "upstreaming a kind is nearly no work if the adapter was already in rust, and it is a near 1 to 1 port if in another language" / "Shipping inside the same binary solves the installation pain that could have occured."

### The pre-release decision rests on the announced policy, true even if someone builds on ventus `##arg-56`

Round 3, the session. Threads: `thread@backend-protocol@no-support-before-release`.

Key words: "On your word it rests instead on this announced policy, and it stays true even if someone builds on ventus anyway."

### Built-ins use only the crate's public backend API, so a Rust kind moves upstream unchanged `##arg-57`

Round 3, the session. Threads: `thread@backend-protocol@builtin-through-protocol`.

Key words: "ventus's built-ins are written only against the crate's public adaptation API, never against the core's internals. Otherwise a Rust kind could not move upstream unchanged."

### The polling delay is small for long tasks and large for many short ones `##arg-58`

Round 3, the session. Threads: `thread@backend-protocol@one-request-at-a-time`.

Key words: "With the local executor at about one second and tasks that run for minutes, that delay is small. With many tasks of a few seconds each, it would not be. That is a premise the premortem will look at."

### project/reference must return the reference side's project version `##arg-59`

Round 3, agent 2 of the first record search. Threads: `thread@backend-protocol@reference-supply`.

Key words: "`project/reference` must also return the version of the project that produced the reference side. The byte-identity comparison must be named with ventus's version."

### Polling delay is the speed of a step, which the goal leaves out (reading not taken) `##arg-60`

Round 3, agent 2 of the first record search. Threads: `thread@backend-protocol@one-request-at-a-time`, `thread@backend-protocol@executor-messages`.

Key words: "Polling delays a dependent task by at most the executor's declared interval per dependency. That is the speed of a step, which the goal's body puts outside the goal" (reading of `goal@campaign-ends-early`; rejected by the session, `argument@backend-protocol@arg-72`)

### "Identical" means byte identity; project/artifacts carries whether an artifact is optional `##arg-61`

Round 3, agent 2 of the first record search. Threads: `thread@backend-protocol@identity-in-core`.

Key words: ""identical" means byte identity" (Decided) / "`project/results` must carry whether each result is optional."

### comparator/compare must work between two kept campaigns outside a run `##arg-62`

Round 3, agent 2 of the first record search. Threads: `thread@backend-protocol@comparison-as-task`.

Key words: "`kind/compare` must also work when comparing two kept campaigns outside a run." (`goal@campaign-history`)

### A study's checks must be able to run during the campaign as soon as its artifacts exist `##arg-63`

Round 3, agent 2 of the first record search. Threads: `thread@backend-protocol@comparison-as-task`, `thread@backend-protocol@heavy-work-as-tasks`.

Key words: "the protocol must let a study's checks run during the campaign, as soon as its results exist." (`goal@early-results`)

### The owner's word replaces the premise and argument of the pre-release head; its rule stands `##arg-64`

Round 3, agent 1 of the first record search. Threads: `thread@backend-protocol@no-support-before-release`, `thread@backend-protocol@version-exchange`.

Key words: "The owner's word replaces the head's premise "no consumer depends on ventus" and its argument "no consumer exists yet". The rule stands"

### Windows is in scope, so the stop sequence needs a meaning there `##arg-65`

Round 3, agent 1 of the first record search. Threads: `thread@backend-protocol@backend-lifecycle`.

Key words: "That issue records the owner's word that Windows is not out of scope, so the stop sequence needs a meaning on Windows."

### Byte identity, the result file and the reference copy are parts of a kind's contract held by the checks item `##arg-66`

Round 3, agent 1 of the first record search. Threads: `thread@backend-protocol@identity-in-core`, `thread@backend-protocol@comparison-as-task`, `thread@backend-protocol@reference-supply`.

Key words: "This sits against the draft's own line that the contract of kinds is outside the work."

### Two unruled details of unschedulable-modes are settled; policy-placement must stay open `##arg-67`

Round 3, agent 1 of the first record search. Threads: `thread@backend-protocol@executor-messages`, `thread@backend-protocol@task-description`.

Key words: "Two details that this issue lists as unruled in unschedulable-modes are settled by executor-messages and task-description" / "executor-messages must not close the thread policy-placement"

### Schema generation and its check are xtask commands within the gates; built-ins stay separate processes `##arg-68`

Round 3, agent 1 of the first record search. Threads: `thread@backend-protocol@protocol-source`, `thread@backend-protocol@builtin-through-protocol`.

Key words: "generating the schema and checking it is current are xtask commands." / "the schema currency check joins `cargo x gates`" / "built-ins stay separate processes."

### The README announcement must not fix the policy the release adopts `##arg-69`

Round 3, agent 1 of the first record search. Threads: `thread@backend-protocol@no-support-before-release`.

Key words: "the README announcement must not fix the policy the release adopts."

### The README announces only that a level of support will be stated at the release `##arg-70`

Round 3, the session. Threads: `thread@backend-protocol@no-support-before-release`.

Key words: "the README announces only that a level of support will be stated at the first release. It does not fix what that level is, since the release decides it."

### ventus's byte identity is named in the record as ventus/bytes at ventus's version `##arg-71`

Round 3, the session. Threads: `thread@backend-protocol@identity-in-core`.

Key words: "The byte identity that ventus applies itself must be named in the record like any comparison: `ventus/bytes`, at ventus's version."

### executor/wait removes the polling delay instead of reading it out of the goal `##arg-72`

Round 3, the session. Threads: `thread@backend-protocol@executor-messages`, `thread@backend-protocol@one-request-at-a-time`.

Key words: "I don't take that reading. A core left idle until the next poll is a loss of placement, which the goal covers." / "The delay is then each executor's own, not a delay ventus imposes. It also stays compatible with #one-request-at-a-time: ventus sends `start` and `kill` to another instance while one instance waits, which #stateless-adaptations allows."

### The stop sequence restated without Unix signals, since closing stdin works on both platforms `##arg-73`

Round 3, the session. Threads: `thread@backend-protocol@backend-lifecycle`.

Key words: stop sequence restated without Unix signals: "Closing stdin works the same way on both."

### The goal's words rule out identity in a kind's terms, so no kind declares a default comparator `##arg-74`

Round 3, the session. Threads: `thread@backend-protocol@identity-in-core`, `thread@backend-protocol@comparator-role`.

Key words: "The rival reading, identical in a kind's own terms, would let two results with different bytes agree with no looser comparison declared. The goal's sentence rules that out." / "So no reading is taken here, and a kind declares no default comparator."

### An unknown resource name is reported at creation under the scheduling item's outcome; the flag travels in capacities `##arg-75`

Round 3, the session. Threads: `thread@backend-protocol@task-description`, `thread@backend-protocol@executor-messages`.

Key words: "The draft's line "refused at campaign creation" becomes "reported at campaign creation, under the outcome that item decides"." / "The protocol carries the flag in the declared capacities."

### The milestone fixes kind-contract items only as protocol messages, a first shape `##arg-76`

Round 3, the session. Threads: `thread@backend-protocol@identity-in-core`, `thread@backend-protocol@comparison-as-task`, `thread@backend-protocol@reference-supply`.

Key words: "this milestone fixes them only as protocol messages, as a first shape. The verdict rule, the roles of results and the rest of a kind's contract stay with that item, which may change the messages (`instructions@no-compatibility`)."

### A scheduler-executor accepts tasks beyond capacity as queued; holding back is the cluster item's decision `##arg-77`

Round 3, the session. Threads: `thread@backend-protocol@executor-messages`.

Key words: "an executor that is itself a scheduler accepts tasks beyond its capacity and reports them `queued`;" / "whether ventus then holds tasks back is that item's decision."

### comparator/compare takes two paths and an output directory, not a run `##arg-78`

Round 3, the session. Threads: `thread@backend-protocol@comparison-as-task`.

Key words: "`kind/compare` takes two paths and an output directory, not a run, so its task can run on the local executor."

### A TOML manifest found in parent directories keeps each invocation simple `##arg-79`

Round 4, the owner. Threads: `thread@backend-protocol@project-manifest`.

Key words: "My idea for this was to use a toml manifest, which an invocation of ventus would look for in parent directories. A project would then be able to write one at project root or in any path, or create one in a scratch die when needed." / "This would keep each invocation in a project simple"

### Each invocation stays one short command inside the project, as with Cargo or git `##arg-80`

Round 4, the session. Threads: `thread@backend-protocol@project-manifest`.

Key words: "Each invocation stays one short command inside the project, as with Cargo or git."

### Relative paths are read from the manifest's directory, wherever the user stands `##arg-81`

Round 4, the session. Threads: `thread@backend-protocol@project-manifest`.

Key words: paths from the manifest's directory: "Without this rule, the same manifest would start different programs depending on where the user stands."

### Layered manifests need tracing and a merge rule; a complete scratch manifest serves the scratch case `##arg-82`

Round 4, the session. Threads: `thread@backend-protocol@project-manifest`.

Key words: against layered manifests: "which setting came from which file must then be traced, and a merge rule written and tested." / "**The fact that defeats it for now:** your scratch-directory case is served by a small complete manifest in the scratch directory."

### ventus prints the path of the manifest it uses, against a stray manifest `##arg-83`

Round 4, the session. Threads: `thread@backend-protocol@project-manifest`.

Key words: "A forgotten `ventus.toml` in a parent directory, `~` for example, would be picked up without the user knowing. So ventus prints the path of the manifest it uses before it starts anything."

### The resolved manifest is copied into the record `##arg-84`

Round 4, the session. Threads: `thread@backend-protocol@project-manifest`.

Key words: "The record then says which adaptations ran, whatever happens to the file later." (`goal@traceable-verdicts`, `goal@durable-record`)

### Two comparator backends declaring the same kind are refused `##arg-85`

Round 4, the session. Threads: `thread@backend-protocol@project-manifest`.

Key words: duplicate kinds: "Choosing silently would make a verdict depend on the order of a list."

### The manifest format is an interface consumers write; its reader is not built in this milestone `##arg-86`

Round 4, the session. Threads: `thread@backend-protocol@project-manifest`.

Key words: "The file format is an interface consumers write, so it gets a design head when it is built. It falls under #no-support-before-release until the first release." / "this milestone builds no `ventus` command for it to serve."

### Flags, environment variables and a fixed path each fail a stated need `##arg-87`

Round 4, the session. Threads: `thread@backend-protocol@project-manifest` (rivals).

Key words: flags: "fails the simple invocation you want"; environment variables: "invisible in the project's files, and lost from one shell to the next"; one fixed path: "fails your scratch-directory case."

### A resume from elsewhere or after an edit could pick other backends (reading not taken) `##arg-88`

Round 4, agent 2 of the record search on #project-manifest. Threads: `thread@backend-protocol@project-manifest`.

Key words: "a resume invoked from another directory, or after the manifest was edited, could pick other adaptations or another project root" / reading: a changed manifest "is a change of the project in the goal's "where the project changed"" (rejected by the session, `argument@backend-protocol@arg-93`)

### The record keeps a copy of the resolved manifest with each backend's resolved argv `##arg-89`

Round 4, agent 2 of the record search on #project-manifest. Threads: `thread@backend-protocol@project-manifest`.

Key words: "the copy must hold the resolved argv of each adaptation" / "the record keeps a copy of the resolved manifest rather than a pointer to the project's `ventus.toml`"

### The manifest has no version field; tests need --manifest; the search must work on Windows `##arg-90`

Round 4, agent 1 of the record search on #project-manifest. Threads: `thread@backend-protocol@project-manifest`.

Key words: "`ventus.toml` is a public format, so it gets no version field and no reader for an earlier shape." / "tests need `--manifest` or another way to isolate themselves." / "Windows is in scope, so the search, the argv and the relative paths must work there."

### A scratch manifest would become the project root; built-in kinds are unaddressed; the draft's scope contradicts itself `##arg-91`

Round 4, agent 1 of the record search on #project-manifest. Threads: `thread@backend-protocol@project-manifest`, `thread@backend-protocol@backend-lifecycle`.

Key words: "Together these pass the scratch directory as the project root" / "The thread does not say whether ventus's built-in kinds are always present" / "The draft contradicts itself on scope."

### An optional root keeps a scratch manifest from handing the project backend an empty directory `##arg-92`

Round 4, the session. Threads: `thread@backend-protocol@project-manifest`.

Key words: "Your scratch-directory case would then hand the project adaptation an empty directory." → optional `root`.

### A resume never looks for a manifest: it uses the recorded copy `##arg-93`

Round 4, the session. Threads: `thread@backend-protocol@project-manifest`.

Key words: "I don't take it: this shape removes the question instead." / "**A resume never looks for a manifest.** It uses the copy of the resolved manifest kept in the run's record."

### Built-in kinds are always present and collisions refused, so upstreaming keeps kind names `##arg-94`

Round 4, the session. Threads: `thread@backend-protocol@project-manifest`, `thread@backend-protocol@builtin-through-protocol`.

Key words: "When a project's kind moves into ventus, the project removes its own copy, and its result declarations keep the same kind name." Rival namespace: "upstreaming a kind renames it and changes every declaration that uses it."

### "Later options" in the owner's message means manifest options, not a pluggable policy `##arg-95`

Round 4, the session. Threads: `thread@backend-protocol@project-manifest`.

Key words: ""later options such as the scheduling policy" means options in the manifest, not a pluggable policy."

### A search agent's claim that the earlier tool's tree is absent is false; its verdict stands `##arg-96`

Round 4, the session. Threads: none: met outside the task.

Key words: "That is false: the tree is at `path@elsewhere@tools/vnv-pipeline/` in the TrioCFD repository" / "the earlier tool chose its executable with `--exec` and had no configuration file."

### A stray manifest is a visible failure, so it is no tripwire `##arg-97`

Round 4, the session. Threads: `thread@backend-protocol@project-manifest` (premortem 8).

Key words: "The failure is visible, since ventus prints the manifest's path before starting, so it is no tripwire."

### A project needs runtime options its backend uses, such as which TrioCFD build `##arg-98`

Round 5, the owner. Threads: `thread@backend-protocol@backend-options`.

Key words: "a project should be able to define its own runtime options that the adapter would use. For example, the triocfd adapter would choose which triocfd build to use between optim (default) and semi_optim."

### The earlier tool's executable choice, made generic, since ventus knows no option by name `##arg-99`

Round 5, the session. Threads: `thread@backend-protocol@backend-options`.

Key words: earlier tool `#executable-choice`: "That worked, but only for one option the tool's core knew by name." / "ventus knows no option by name, which `goal@reuse-across-projects` requires."

### Option values travel in initialize, so every instance and restart gets them `##arg-100`

Round 5, the session. Threads: `thread@backend-protocol@backend-options`.

Key words: values in `initialize`: "Under #stateless-adaptations, every instance and every restart gets them again, at no cost." Rival, per request: "It is redundant, and it lets two requests of one campaign carry different values."

### Options are recorded and reused at resume, and provenance reports what they resolved to `##arg-101`

Round 5, the session. Threads: `thread@backend-protocol@backend-options`.

Key words: "A different build is effectively another version of the project, which `goal@resumable-campaigns` forbids mixing into one run." / "The record then says what ran, not only the word `semi_optim`."

### ventus options lists what an author can set `##arg-102`

Round 5, the session. Threads: `thread@backend-protocol@backend-options`.

Key words: `ventus options`: "Without it, an author would have to read the adaptation's code to know what to set."

### Options apply to the whole campaign and hold no secret `##arg-103`

Round 5, the session. Threads: `thread@backend-protocol@backend-options`.

Key words: "Per-study choices would vary the project's version inside one run." / "Options are recorded, so they are no place for a secret"

### Free arguments could be neither checked, listed nor recorded by name `##arg-104`

Round 5, the session. Threads: `thread@backend-protocol@backend-options` (rival).

Key words: free arguments: "ventus can then neither check, nor list, nor record them by name."

### Backends inherit ventus's environment, which is not recorded `##arg-105`

Round 5, the session. Threads: `thread@backend-protocol@backend-environment`.

Key words: "TrioCFD's adaptation needs the variables TRUST sets, and a secret travels this way." / "The environment itself is not recorded, since it may hold secrets."

### ventus filters studies by patterns, so selection works the same in every project `##arg-106`

Round 5, the session. Threads: `thread@backend-protocol@study-selection`.

Key words: "The selection then works the same way in every project" Rival: "That is faster if listing every study of a very large project is slow, but each project would then invent its own syntax."

### Warnings travel in answers, apart from the stderr log `##arg-107`

Round 5, the session. Threads: `thread@backend-protocol@backend-diagnostics`.

Key words: "Without this, a warning that matters is lost among the debug lines."

### Nothing stops a campaign option from loosening a comparison (graded conflicts) `##arg-108`

Round 6, agent 2 of the record search on the four round-5 threads. Threads: `thread@backend-protocol@backend-options`, `thread@backend-protocol@kind-campaign-options`.

Key words: "Nothing stops such an option from loosening a comparison. The goal allows a looser check only where the project declared it for that result." (graded `conflicts`, owner question with readings (a) and (b))

### A changed environment is caught only by comparing provenance; study identities key history `##arg-109`

Round 6, agent 2 of the record search on the four round-5 threads. Threads: `thread@backend-protocol@backend-environment`, `thread@backend-protocol@study-selection`.

Key words: "a changed environment (such as TRUST variables pointing at another build) is caught only by comparing the provenance reported at resume with the recorded one" / "the study identity returned by project/studies is what keys a study's history across campaigns, so it must stay stable"

### A tolerance set from the command line is no declaration for an artifact `##arg-110`

Round 6, agent 1 of the record search on the four round-5 threads. Threads: `thread@backend-protocol@backend-options`, `thread@backend-protocol@kind-campaign-options`.

Key words: "A tolerance set for every result from the command line is not that, under the reading I took"

### A skipped study must not pass its verdict `##arg-111`

Round 6, agent 1 of the record search on the four round-5 threads. Threads: `thread@backend-protocol@study-selection`, `thread@backend-protocol@backend-diagnostics`.

Key words: "A skipped study must not pass its verdict." / "they fail the verdict unless declared optional"

### The earlier tool took the binary from the record, never from the environment `##arg-112`

Round 6, agent 1 of the record search on the four round-5 threads. Threads: `thread@backend-protocol@backend-environment`, `thread@backend-protocol@backend-options`.

Key words: "The earlier tool's `#executable-choice` prevented this: its runner took the binary from the run's record, never from its own environment"

### The run-record issue goes stale on selection `##arg-113`

Round 6, agent 1 of the record search on the four round-5 threads. Threads: `thread@backend-protocol@study-selection`.

Key words: "issue@ventus@run-record-and-provenance goes stale."

### The comparator role declares no campaign options `##arg-114`

Round 6, the session. Threads: `thread@backend-protocol@backend-options`, `thread@backend-protocol@comparator-role`, `thread@backend-protocol@kind-campaign-options`.

Key words: "A change of shape removes the need for either: **the kind role declares no campaign options.**" Cost: "a kind adaptation cannot take a global setting through options. It takes it from the environment instead". Rival: "It would need you to rule on a reading of the goal, and it would let one `-o` loosen every check of a kind at once."

The cost as the decided design bounds it: a comparator backend takes no setting that can loosen a comparison from anywhere but the options declared for the artifact, the environment included; a fact a comparison depends on and its comparator cannot choose is reported in the comparison's result file and recorded with the check (section "Messages of the comparator role").

### No reading of the goal on strict verdicts is taken on skipped studies, since the protocol is the same either way `##arg-115`

Round 6, the session. Threads: `thread@backend-protocol@study-selection`, `thread@backend-protocol@backend-diagnostics`.

Key words: "I don't take a reading here, because the protocol's shape is the same either way."

### A resume compares the provenance the backend reports, binary path and sha256 included `##arg-116`

Round 6, the session. Threads: `thread@backend-protocol@backend-environment`, `thread@backend-protocol@backend-options`.

Key words: "the protocol's reference states that a resume compares the provenance the adaptation reports, including the resolved binary's path and sha256" / "ventus cannot force a project adaptation to use a binary it resolved earlier, but it can refuse to mix the two."

### A study identity names the same study from one campaign to the next `##arg-117`

Round 6, the session. Threads: `thread@backend-protocol@study-selection`.

Key words: "an identity names the same study from one campaign to the next" (`goal@campaign-history`, `goal@human-approval`)

### The run-record issue's selection part is rewritten, else it duplicates the selection thread `##arg-118`

Round 6, the session. Threads: `thread@backend-protocol@study-selection`.

Key words: "Ground: its selection part would otherwise duplicate what #study-selection decides." (rewrite of `issue@ventus@run-record-and-provenance`)

### "backend", the earlier tool's word, is more explicit than "adapter" `##arg-119`

Round 8, the owner. Threads: `thread@backend-protocol@backend-term`.

Key words: "where does the term "adapter" comes from ? I was using backend in the previous tool, it seemed a bit more explicit to me"

### "adaptation" was the session's word, chosen to cover three roles; the session recommended "adapter" `##arg-120`

Round 8, the session. Threads: `thread@backend-protocol@backend-term`.

Key words, as reported: "adaptation" was the session's, introduced while drafting the goals (`goal@easy-adaptation`), because one word had to cover three roles, and a comparison of a kind of result is no "backend" in the usual sense; the session recommended "adapter".

### "adapter" is no term a developer with an average background understands at a read; "backend" everywhere `##arg-121`

Round 9, the owner. Threads: `thread@backend-protocol@backend-term`.

Key words: "Is the term "adapter" one that someone with average background in software dev understand at a read ? I don't think so, I never met it before in such context. I'd keep backend everywhere. I only started using adapter by mimicing you, but I don't think it is a general term."

### For the third role, "kind backend" reads poorly; "artefact backend", "comparator backend" or "artifact provider" read clearly `##arg-122`

Round 9, the owner. Threads: `thread@backend-protocol@backend-term`.

Key words: "FOr artefacts, kind backend reads poorly, but artefact backend or comparator backend looks clear to me. Or artifact provider." / "The lsp standard uses provider for these kind of things too."

### "comparator backend" names what the program does; "artifact backend" and "artifact provider" each mislead `##arg-123`

Round 9, the session. Threads: `thread@backend-protocol@backend-term`.

Key words, as reported: "comparator backend" names what the program does: it declares kinds of results and their comparators, runs comparisons, and writes their displays. "artifact backend" reads as a program that produces artifacts, and the goals say "results". In LSP a provider is a capability inside one server (`completionProvider`), not a separate program, and two words for one concept would follow.

### A Rust test backend that links no crate of ventus does nearly what a Python one does, and keeps the project in Rust `##arg-124`

Round 8, the owner. Threads: `thread@backend-protocol@milestone-scope`.

Key words: "If possible, I'd keep the project full rust. But since we aim at being usable by other languages, such a test can be warranted. However, having a rust adaptation that does not link the crates of this project would achieve pretty much the same."

### A Rust test backend tests A1 and A2 almost as well, if it uses `serde_json::Value` only and is written from a copy of the reference outside the repository `##arg-125`

Round 8, the session. Threads: `thread@backend-protocol@milestone-scope`, `criterion@backend-protocol@no-sdk-needed`.

Key words, as reported: a Rust test backend that does not link ventus's crates tests A1 and A2 almost as well. A1 is reworded to "no library from ventus; the language's standard library plus a general JSON library where it has none", since the standard libraries of Rust and C++ have no JSON parser, so the earlier wording was too strict for two of the three languages the owner named. A2's risk: a Rust author using serde derives may reproduce serde's conventions without knowing it, so that a reference only a serde user understands would pass. Mitigation: the Rust test backend uses `serde_json::Value` only, with no derive and no type that mirrors a type of ventus, so that it follows the JSON shapes the document writes; and it is written by an agent given only a copy of the generated reference outside the repository. Gain: one toolchain, and no Python interpreter in the gates.

### "result" is too wide: a project backend checks a selected set of artifacts of given kinds with given comparators; the goals keep "result", the design says "artifact" `##arg-126`

Round 10, the owner. Threads: `thread@backend-protocol@artifact-term`.

Key words: "Result is too wide. The whole point here is that a project backend does not compare every result, but a selected set of artifacts of specific kinds and using specific comparators." / "I agree the goal should use a generic "result", but the design and the project should keep the "artifact" term, they are not the same."

### What a project's backend provides is two things, kinds and comparators, and a comparator can be added to an existing kind `##arg-127`

Round 10, the owner. Threads: `thread@backend-protocol@comparator-role`, `thread@backend-protocol@backend-term`.

Key words: "I would not use just "comparator backend", since the backend a project can provide cover 2 sets of distinct things: artefact kinds, and comparators, which can be added to either an existing artefact kind (builtin or not)."

### A kind always comes with a comparator, so a project may provide only comparators, the kinds implicit in them `##arg-128`

Round 10, the owner. Threads: `thread@backend-protocol@comparator-role`.

Key words: "An artefact kind always comes with at least one comparator kind though. Maybe it is right that what the project provide is always a comparator, and kinds are implicit  by what was provided in comparators. Since declaring a kind with no comparator makes little sense."

### The design took "result" from the goals, which conflated two things; "artifact" is what a project backend declares for checking `##arg-129`

Round 10, the session. Threads: `thread@backend-protocol@artifact-term`.

Key words, as reported: the design always said "result", taken from the goals, and that conflated two things. The goals keep "result"; the design, the protocol, this document and the issue entries say "artifact", defined as an output of a study that its project backend declares for checking, with its kind and its comparator, the way a project names a result of the goals; outputs it does not declare are not checked.

### A kind carries nothing but a name, so a backend declares comparators, each under a kind name `##arg-130`

Round 10, the session. Threads: `thread@backend-protocol@comparator-role`.

Key words, as reported: a kind carries nothing but a name once `thread@backend-protocol@identity-in-core` (no default comparator) and `thread@backend-protocol@display-at-check` (the display is part of each comparison) stand, and roles such as decisive and context belong to the artifact's declaration, in the checks item. So a backend declares comparators, each under a kind name, with its name, version and options, and a kind exists as soon as one comparator names it.

### A collision is two comparators with the same kind and name; a project may add a comparator to an existing kind; upstreaming keeps kind and name `##arg-131`

Round 10, the session. Threads: `thread@backend-protocol@comparator-role`, `thread@backend-protocol@project-manifest`.

Key words, as reported: the collision rule of `thread@backend-protocol@project-manifest`, built-in kinds always present and collisions refused, changes: two comparators with the same kind and the same name are refused at start, both named; a project may add a comparator to an existing kind, built-in or another backend's. Upstreaming keeps its argument: a comparator moved into ventus keeps its kind and its name.

### A backend that provides only comparators is named by them: "comparator backend" stays `##arg-132`

Round 10, the session. Threads: `thread@backend-protocol@backend-term`.

Key words, as reported: under the refinement the backend provides only comparators, so "comparator backend" fits; "artifact backend" reads as a program producing artifacts. D1 kept "comparator backend".

### The owner agrees; the intended terminology was lost when the goals were written in generic terms `##arg-133`

Round 11, the owner. Threads: `thread@backend-protocol@artifact-term`, `thread@backend-protocol@comparator-role`, `thread@backend-protocol@backend-term`.

Key words: "agreed on these changes. The terminology I had in mind got lost when writing the goals, which we did in this session before compaction and designing this milestone." / "Probably happened because goal standard asks to use generic terms and avoid refering to design decisions."

### The record holds the logs and files a project declares, and an archive whose bytes change on every run cannot be a checked artifact `##arg-134`

Round 11, the session, from the comparison with the earlier tool. Threads: `thread@backend-protocol@study-attachments`.

Key words, as reported: `goal@durable-record` says "The record holds ventus's own logs and those the project declares", and `project/results`, as drafted, declared only results that are checked, with byte identity where no comparison is declared. Byte identity would fail a file whose bytes change on every run, such as an archive. The earlier tool kept such files as attachments, linked and never compared: its archive "is an attachment, not an artifact" since "its bytes differ on every run" (`#archive-attached`, `path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 234 to 244 on branch `next`). It declared a missing attachment with its error, since otherwise "a study whose archive is missing would read as one that has none to make" (`#attachment-failure`, the same file, lines 209 to 220 on `next`).

### A missing result is shown, never passed over, so a study whose task failed is still asked its artifacts, and a declared artifact not produced says why `##arg-135`

Round 11, the session, from the comparison with the earlier tool. Threads: `thread@backend-protocol@artifacts-after-failure`.

Key words, as reported: `goal@strict-verdicts` says "A result missing on either side is shown, never passed over". The draft asked `project/results` "after the study's tasks" and did not say whether it was asked when a task failed, and no field carried "not produced, because". The earlier tool viewed a failed study with its artifacts, "what explains the failure" (`#failed-viewed`, `path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 1041 to 1043 on `next`), and declared an artifact not produced with its reason (`#generation-failure`, the same file, line 364 on `next`).

### A check may judge one side by a criterion, and an artifact missing from the reference is shown as new, so a comparison accepts an absent side `##arg-136`

Round 11, the session, from the comparison with the earlier tool. Threads: `thread@backend-protocol@one-sided-check`.

Key words, as reported: the goals' head says each result is "compared with the matching result of a reference, such as an earlier campaign, or judged by a criterion the project declares, such as an error bound", and `goal@strict-verdicts` says a result "missing from the reference is shown as new". The draft's `comparator/compare` took two paths, so it could neither judge one artifact by a criterion nor show one with no reference side. In the earlier tool every comparator's `compare` and `render` accept `None` for one side, and a run without a reference shows every artifact against an empty side (`#missing-side` and `#view-dir`, `path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 1278 to 1308 and 343 to 349 on `next`); its open issue on comparators lists "the criteria and verdicts of the study methodology" (`path@elsewhere@tools/vnv-pipeline/open-issues/comparators-beyond-pixels.md`, lines 22 and 23 on `next`).

### The comparison's other gaps rest on no goal: they become leads for the later items, not decisions `##arg-137`

Round 11, the session, from the comparison with the earlier tool. Threads: none: they go to the later items ("Later consequences").

Key words, as reported: seven needs the comparison found have no place in the protocol, and no goal establishes a need for them, so this milestone decides none of them; each becomes a lead in the issue entry of each item the comparison names for it.

### The goals change, so that a result is any output and the project selects which are checked, since the goal is otherwise not clear enough `##arg-138`

Round 15, the owner, answering Q3. Threads: `thread@backend-protocol@artifact-term`.

Key words: "Q3: I would go for B. Otherwise the goal is not clear enough I think"

### "backend" has a definition without this project, so the goals use it too `##arg-139`

Round 16, the owner, answering the session's draft of the goals' rewording. Threads: `thread@backend-protocol@backend-term`, `thread@backend-protocol@artifact-term`.

Key words: "I think the goals should use the backend term too. It is a term generic enough that it has a definition without this project existing, which is sufficient justification to use it here IMO." / "Agreed on the vocabulary changes for results and backends."

### "plugin" suggests code loaded inside ventus's process, which the design rejects `##arg-140`

Round 8, the session. Threads: `thread@backend-protocol@backend-term`.

Key words, as reported: "plugin" suggests code loaded inside ventus's process, which the design rejects.

### The goals use "backend" without defining it, name the results a study is expected to produce apart from the declared results, and reach every output in the history `##arg-141`

Round 16, the session, putting to the owner the findings of the review of the goals before the merge. Threads: `thread@backend-protocol@backend-term`, `thread@backend-protocol@artifact-term`.

Key words, as reported: the design gives "backend" a meaning of its own, a program ventus talks to over its protocol, and the goals home defines neither meaning, so a reader of the goals could take the design's; "The project names, for each study, the results it expects" beside the "declared results" of `goal@durable-record` reads as two acts of the project; "the history of each study's results" reaches every output once a result is any output. The rewordings: the head defines "A **backend** is what adapts ventus to a project, to computing resources or to a kind of result, serving ventus behind an interface."; "names" becomes "declares"; `goal@campaign-history` says "each study's declared results".

### Definitions the goals share are given at the beginning of the goals home, outside any goal `##arg-142`

Round 17, the owner, answering the session's rewordings. Threads: `thread@backend-protocol@backend-term`, `thread@backend-protocol@artifact-term`.

Key words: "The definitions can enter the goals. But they should probably be given outside any specific goal, at the begining of the file, no ?"

## New names, in one place

The names the design fixes, with the file each goes in. A name of a Rust item that only one slice
uses is that slice's to choose, and its spec names where. Field names that the discussion did not
fix are slice 3's to choose, and the reference document names them. So are the types and the units
that the discussion did not fix, which the reference document states: those of the walltime, of the
polling interval and of the capacities' values, and how the state `ended` carries an exit code or a
signal. Slice 3 also chooses the value it moves `PROTOCOL_VERSION` to, any string other than "0.1".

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
                              `planned@protocol@src/bin/test-backend.rs`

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
                              `path@protocol@src/initialize.rs`
  the envelope and the error object
                              `path@protocol@src/message.rs`

methods, in the types of `path@protocol@src/`
  initialize
  project/studies  project/prepare  project/tasks  project/artifacts  project/provenance
  project/reference
  executor/start  executor/status  executor/kill  executor/wait
  comparator/compare

fields and values fixed by the discussion
  protocol                    the protocol version, in the request of initialize
  name, version, roles, capabilities
                              in the reply of initialize, slice 1; capabilities is an
                              object of named flags, a flag absent meaning unsupported,
                              empty at slice 1
  options                     the declarations of options in the reply of initialize,
                              keyed by role, and their values in its request, slice 3
  project, executor, comparator
                              the three roles
  supported, requested        the data of the refusal of a version, -32001
  option, reason              the data of the refusal of an option, -32003, slice 3
  cores, processes            resources of a task; cores is required
  oversubscribable            the flag of a declared capacity
  queued, running, ended, timed-out, undetermined
                              the states of a task, each with a free sub-state
  ventus/bytes                the name of the byte identity ventus applies itself
  builtin:<name>              a built-in, in the manifest

error codes (first table of "Mapping tables")
  -32700 -32600 -32601 -32602 -32603 -32002 -32001 -32004, slice 1; -32003, slice 3

generated files, slice 3
  `planned@protocol@reference/protocol.schema.json`   the schema
  `planned@protocol@reference/protocol.md`            the reference document
  cargo x protocol-reference  the xtask command that regenerates both,
                              a subcommand in `path@xtask@src/main.rs`, running the
                              generator through cargo

the independent test backend, slice 4
  a package of the workspace, its directory and its name, with the prefix ventus-,
                              chosen and stated by slice 4's spec

decided here, built by later items
  ventus.toml                 the manifest; keys root, [backends], [options.<role>]
  --manifest <path>           names the manifest, skipping the search
  -o <role>.<name>=<value>    overrides an option for one campaign
  ventus options              lists the options of the manifest's backends
```

## Decided design

One subsection per thread closed `approved` or `argued`, except that three subsections cover several
threads each, whose shapes are one: "Messages of the project role" covers four, "The description of
a task" two and "Messages of the comparator role" three. Each gives the shape, its argument, the nearest rival and the fact that defeated it,
except the last three subsections, which hold no shape of their own: "Prior art" lists the survey's
sources and its notes for later items, and "Scope of the milestone" and "Support before the first
release" point to the sections that hold their threads' shapes. Section "Losing alternatives" lists
every rival.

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
the backend's name and version, its roles, its capabilities and its declared options; the record
keeps the name and version. Capabilities exist only for features a backend may lack by its
nature, such as supplying references; never to accept an earlier version. They are an object of
named flags, a flag absent meaning that the feature is unsupported. A capability a campaign needs
and a backend lacks is refused when the campaign is created.

The protocol version is one string constant of the protocol crate, "0.1" at slice 1. Every change
to the shape of a message moves the constant in the same change, so that a backend built
against the earlier shape is refused at `initialize`, as `instructions@no-compatibility` asks of an
exchanged version. Slice 3 adds the guard: the committed reference holds the version beside a hash
of the generated schema, and a test fails when the schema's hash changed and the version did not.
Until then, slices 1 and 2, which generate no schema, apply the rule by hand.

- Argument: `instructions@no-compatibility` refuses a mismatch and forbids negotiation kept for an
  earlier shape; the refusal carrying both versions tells the user what to fix; the name and version
  of a comparator backend are the version of the comparison that `goal@traceable-verdicts` requires.
- Nearest rival: flags over versions, as DAP and LSP chose so that old clients keep working
  (`path@ventus@docs/grounding/dap.md`, `path@ventus@docs/grounding/lsp.md`).
  Defeated: that goal is the one `design@ventus@no-compatibility-before-release` rejects before the
  first release.

### Roles

Thread `thread@backend-protocol@backend-roles`. The reply to `initialize` lists the roles the
backend holds, among `project`, `executor` and `comparator`. One program may hold several.

- Argument: a project ships comparisons for its own formats, so its own program can hold the
  `project` and `comparator` roles together.
- Nearest rival: one program per role, simpler to check. Defeated: a project's own kinds would need
  a second program.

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
ventus relies on between two requests. Each request carries what it needs: the study's identity, the
run directory, the handles. Any file a backend writes for a task is found from the request and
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
study's preparation, the earlier tool's finalisation steps such as an archive, and a comparison. The
project backend answers only cheap questions about metadata.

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

### Messages of the comparator role

Threads `thread@backend-protocol@comparator-role`, `thread@backend-protocol@comparison-as-task` and
`thread@backend-protocol@one-sided-check`. Kinds of artifacts are adapted over the same protocol, as
the third role. In `initialize`, a comparator backend declares its comparators, each under a kind
name: the kind, the comparator's name, its version, its options and their types, and whether it
needs a reference side or can judge one side alone, by a criterion such as an error bound. A kind
carries nothing but its name, and exists as soon as one comparator names it; a backend may declare
a comparator under an existing kind, a built-in's or another backend's. Two comparators with the
same kind and the same name are refused at start, both named (section "The project manifest"). A
kind has no default comparator. The comparator role declares no campaign options.
`comparator/compare(campaign side, reference side, output directory)` takes the path of the
campaign's artifact and the path of the reference's, either one absent, and an output directory,
not a run, and returns the description of a task that compares the two, or judges the one present,
and writes a result file: a verdict, a summary and a display. Every comparator accepts an absent
side and still writes its display, showing the present side against an empty one. A comparison
depends only on the comparator, its version and the options declared for the artifact: a comparator
backend takes no setting that can loosen a comparison from anywhere else, its environment and its
own files included. A fact a comparison depends on and the comparator cannot choose, an external
tool's version for instance, is reported in the comparison's result file, and recorded with the
check.

- Argument: ventus's own kinds have no project to belong to, and they use the same protocol as
  external ones (`thread@backend-protocol@builtin-through-protocol`); a project ships its own
  comparators, for its own kinds or for existing ones. A kind carries nothing but a name, since it
  has no default comparator and the display is part of each comparison, and the roles of artifacts
  belong to their declaration; declaring comparators alone leaves no kind without one
  (`argument@backend-protocol@arg-130`). A check may judge one artifact by a criterion the project
  declares, and an artifact missing from the reference is shown as new, so a comparison accepts an
  absent side (`argument@backend-protocol@arg-136`). A comparison is a task so that a comparison of large fields is placed and stopped like any
  task. Taking paths, not a run, lets a comparison run between two kept campaigns
  (`goal@campaign-history`). This milestone fixes these only as protocol messages, a first shape:
  the verdict rule, the roles of artifacts and the rest of a kind's contract stay with the checks
  item, which may change the messages (`argument@backend-protocol@arg-76`). `goal@strict-verdicts`
  admits a looser check only where the project declared it, so no setting from outside the
  artifact's declaration may loosen one. A fact the comparison depends on and cannot choose is
  reported, since `goal@traceable-verdicts` asks that the check name the comparison, its version and
  its options so that it can be reproduced, and the comparator role has no `project/provenance` to
  report it.
- Cost: a comparator backend takes no campaign option and no setting from its environment or its
  own files that can loosen a comparison, so a setting a comparison needs is declared as an option
  for each artifact it applies to; a fact the comparator cannot choose, such as an external tool's
  version, is only reported in the result file.
- Nearest rival: WebAssembly plug-ins run inside ventus. Defeated: "any language" would then mean
  only languages that compile to WebAssembly, which fails `goal@easy-adaptation` for Python. A
  comparison inside the comparator backend's process is defeated by the scheduler and the stop.
  Kinds declared apart from their comparators, with a collision refused per kind, are defeated: a
  kind with no comparator checks nothing, and a project could not add a comparator to a built-in
  kind. A second request that judges one path is defeated: one request with an absent side serves
  both the criterion and the display of an artifact with no reference.

### Display at check time

Thread `thread@backend-protocol@display-at-check`. A comparison's display is produced when the
check runs, as static files written into the record: an HTML fragment and its files. ventus places
it in the report.

- Argument: a report opened from disk cannot load the result files, since Chromium refuses `fetch`
  of `file://` URLs by default; so a viewer run when the report is viewed would have to embed the
  data at check time anyway. **This is an assumption from the browser's documented behaviour, never
  measured in the discussion; the report item checks it.**
- Nearest rival: a viewer shipped by the comparator backend, run by the browser when the report is
  viewed. Defeated by the assumption above.

### Byte identity in ventus

Thread `thread@backend-protocol@identity-in-core`. An artifact whose project declared no
comparator is compared by ventus itself, as byte identity, recorded as `ventus/bytes` at ventus's
version. A comparator backend's comparators are used only when the project's declaration names one.

- Argument: `goal@strict-verdicts` says a checked result agrees with its reference only when identical,
  unless the project declared a looser comparison for that result. Identity in a kind's own terms
  would let two artifacts with different bytes agree with no looser comparison declared, which the
  goal's sentence rules out; so no reading of the goal is taken. Byte identity is no kind: it is the
  check that applies when none is declared.
- Cost: a project declares a comparator for every artifact whose bytes change from run to run, a
  PDF with a date for example, or keeps the file as an attachment, which is never checked
  (`thread@backend-protocol@study-attachments`).
- Nearest rival: a kind's default comparator that calls itself exact, as in the earlier tool.
  Defeated: ventus would trust a claim it cannot check, against the goal's sentence.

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
comparing provenance, a comparison depending only on its comparator, its version and the options
declared for the artifact, anything else it reads that can change it being reported in its result
file, `project/artifacts` asked after a failed task too, and every comparator accepting an absent
side.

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
executor, its built-in kinds and the generic study backend, speak the same protocol as external
ones. They are written only against the protocol crate's public backend API, never against the
core's internals. They ship inside the `ventus` binary; ventus starts one by spawning itself in a
backend mode, and the manifest names it `builtin:<name>`. Installing ventus stays one binary.

- Argument, the owner's: upstreaming a kind or comparator stays as simple as possible; any protocol
  feature built for a built-in serves external backends too; one binary removes the installation
  cost. The session's: every built-in exercises the protocol from the first campaign, so a missing
  message shows in ventus's own work first, the failure of premortem item 1 of the split spec.
- Cost: a process and serialisation per built-in; a built-in kind's comparison is a task anyway.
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
backends give in `initialize` with the recorded ones. Built-in comparators are always present. Two
comparators with the same kind and the same name, whether two backends or a backend and a built-in
declare them, are refused at start, both named; a project may add a comparator to an existing kind,
a built-in's or another backend's. The format has no version field. Its reader is built with
ventus's first command line, in the graph-engine item; the format earns a design head at this
milestone's last landing (section "Harvest").

- Argument: each invocation stays one short command inside the project, as with Cargo or git; a
  scratch directory holds a small complete manifest; paths read from the manifest's directory give
  the same programs wherever the user stands; the printed path makes a stray manifest visible; the
  recorded copy keeps the record traceable and a resume on the same backends. A collision is
  refused, since choosing silently would make a verdict depend on the order of a list; a comparator
  that moves into ventus keeps its kind and its name, so the project's declarations need no change
  (`argument@backend-protocol@arg-131`).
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
rerun or a refusal, stays with the resume item. A comparator backend takes no setting from its
environment that can loosen a comparison, and reports a fact a comparison depends on and cannot
choose in the comparison's result file instead (section "Messages of the comparator role").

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
backend. By its role it is a project backend, an executor backend or a comparator backend, and one
program may be several. The protocol names the roles `project`, `executor` and `comparator`, and the
method of the third role `comparator/compare`; the trait of the serving loop is `Backend`. "adapt"
stays only as a verb, for the act: anyone adapts ventus to a project, to computing resources and to a
kind of result (`goal@easy-adaptation`) by writing a backend. The goals say "backend" too, on the
owner's word of round 16. Recorded as `design@ventus@backend-term` and, for the third role,
`design@ventus@comparator-backend-term`.

- Argument, the owner's: "adapter" is no term that a developer with an average background
  understands at a read, and "backend", the earlier tool's word, is more explicit. The session's,
  for the third role: "comparator backend" names what the program does, which is to declare
  comparators under kind names, run comparisons and write their displays. That name was D1, which the
  owner approved by name in round 20 (`argument@backend-protocol@arg-132`); the role name `comparator` and
  the method `comparator/compare` follow it.
- Nearest rival: "adapter", the session's recommendation of round 8. Defeated by the owner's word of
  round 9 that it is no general term. "adaptation", the session's word since the drafting of the
  goals, lost with it.

### The term artifact

Thread `thread@backend-protocol@artifact-term`. What a project backend declares for checking is an
artifact: an output of a study, with its kind and its comparator. The design, the protocol, this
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
declares. The data of rows 12 and 13 is a string saying why, the text of the handler's
`HandlerError` (`path@protocol@src/serve.rs`), so that ventus records why a backend refused or failed.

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
- The params of `initialize` are named, an object: params given by position, an array, do not
  decode (row 7), since the reference document names each field, and an array's meaning would
  change with every field a later slice adds.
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
| 7 | `initialize` whose params do not decode, judged before any comparison of versions | error | -32602 | `Invalid params` | none |
| 8 | `initialize` with a protocol version other than the crate's | error, and the loop stays uninitialised | -32001 | `Protocol version refused` | `supported`, `requested` |
| 9 | `initialize` with an option value the backend refuses (slice 3) | error, and the loop stays uninitialised | -32003 | `Option refused` | `option`, `reason` |
| 10 | `initialize` otherwise | the backend's reply | - | - | - |
| 11 | any other method, which the loop passes to the backend's handler: a method it does not serve | error | -32601 | `Method not found` | none |
| 12 | the same: params that do not match the method's type | error | -32602 | `Invalid params` | a string saying why |
| 13 | the same: the handler failed while answering | error | -32603 | `Internal error` | a string saying why |
| 14 | the same: the handler answered | the result | - | - | - |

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
every message, and of `initialize` the behaviour of the version, the roles, the capabilities, the
name and the version; the rest is built where this table says.

| message or declaration | the item that builds its behaviour |
| --- | --- |
| `initialize`: version, roles, capabilities, name and version | this milestone, slices 1 and 2 |
| `initialize`: the option declarations and values, as types, and a backend's refusal of a value, -32003 | this milestone, slice 3 |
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
| comparator declarations, each under a kind name | checks item, built-in comparators, and a comparator that judges one side alone; graph-engine item, the refusal of a collision at start |
| `comparator/compare` | checks item, an absent side included; history item, between kept campaigns; report item, the display, a side absent included |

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

**Ruled-out threads.**

- `thread@backend-protocol@reuse-argument-for-kinds` lost to
  `thread@backend-protocol@comparator-role`, which kept its shape on another ground. The fact that
  decided it: the owner's round-2 word that reusing another project's comparator is that project's
  decision and does not bear on the design.
- `thread@backend-protocol@kind-campaign-options` lost to
  `thread@backend-protocol@backend-options` restricted to the project and executor roles. The
  fact that decided it: `goal@strict-verdicts` admits a looser comparison only where the project
  declared it for that result.

**Rivals defeated inside a thread**, each with the thread it lost to and the fact that decided it.

| rival | lost to | the fact that decided it |
| --- | --- | --- |
| LSP's `Content-Length` framing | `thread@backend-protocol@transport-framing` | each author writes a header parser; LSP libraries would bring LSP's types |
| gRPC, as go-plugin uses | `thread@backend-protocol@transport-framing` | code generation in every language fails `criterion@backend-protocol@no-sdk-needed` |
| one process per call | `thread@backend-protocol@transport-framing` | only a process's parent receives its exit status, so every end of a task becomes a poll; the review before the merge of slice 1 found this true of the kept executor design too, and the rejected entry `rejected@protocol@process-per-call` gives the narrower reason that holds |
| JSON-RPC batches | `thread@backend-protocol@transport-framing` | MCP removed JSON-RPC batching |
| flags over versions, as DAP and LSP | `thread@backend-protocol@version-exchange` | old clients working is the goal `design@ventus@no-compatibility-before-release` rejects |
| one program per role | `thread@backend-protocol@backend-roles` | a project's own kinds would need a second program |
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
| WebAssembly plug-ins | `thread@backend-protocol@comparator-role` | "any language" would mean only languages that compile to WebAssembly |
| kinds declared apart from their comparators, a collision refused per kind | `thread@backend-protocol@comparator-role` | a kind carries nothing but a name, a kind with no comparator checks nothing, and a project could not add a comparator to a built-in kind (the owner's round 10, `argument@backend-protocol@arg-128`) |
| `comparator/compare` taking two paths, both present | `thread@backend-protocol@one-sided-check` | a criterion judges one side, and an artifact missing from the reference is shown as new |
| a second request that judges one path | `thread@backend-protocol@one-sided-check` | one request with an absent side serves both the criterion and the display with no reference |
| an attachment declared as an artifact with a role never compared | `thread@backend-protocol@study-attachments` | a role says how much a comparison counts, and an attachment is never compared; byte identity would fail an archive |
| an artifact not produced left out of the answer | `thread@backend-protocol@artifacts-after-failure` | nothing would tell an artifact that failed from one the study has none of |
| the comparison inside the comparator backend's process | `thread@backend-protocol@comparison-as-task` | a comparison of large fields would escape the scheduler and the stop |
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
| a `ventus/` namespace for built-in kinds | `thread@backend-protocol@project-manifest` | upstreaming a kind would rename it and change every declaration that uses it |
| reading a changed manifest at resume as "the project changed" | `thread@backend-protocol@project-manifest` | a resume never looks for a manifest, which removes the question |
| option values sent with every request | `thread@backend-protocol@backend-options` | redundant, and two requests of one campaign could carry different values |
| free arguments passed unparsed | `thread@backend-protocol@backend-options` | ventus could neither check, list nor record them by name |
| the backend interprets the selection | `thread@backend-protocol@study-selection` | each project would invent its own syntax |
| "adaptation", the session's word for a program ventus talks to | `thread@backend-protocol@backend-term` | the owner's word of round 9, "backend" everywhere; the owner found "backend", the earlier tool's word, more explicit; judged as a `rejected` entry at slice 1's harvest |
| "adapter", the session's recommendation of round 8 | `thread@backend-protocol@backend-term` | the owner's word of round 9: no term a developer with an average background understands at a read; judged as a `rejected` entry at slice 1's harvest |
| "plugin" | `thread@backend-protocol@backend-term` | it suggests code loaded inside ventus's process, which the design rejects (`argument@backend-protocol@arg-140`); the owner's word of round 9, "backend" everywhere; judged as a `rejected` entry at slice 1's harvest |
| "kind backend", for the third role | `thread@backend-protocol@backend-term` | the owner's word of round 9 that it reads poorly; judged as a `rejected` entry at slice 3's harvest |
| "artifact backend", for the third role | `thread@backend-protocol@backend-term` | it reads as a program that produces artifacts, while the backend declares only comparators (the session's choice, D1, approved by the owner by name in round 20); judged as a `rejected` entry at slice 3's harvest |
| "artifact provider", for the third role | `thread@backend-protocol@backend-term` | in LSP a provider is a capability inside one server, not a backend of its own, and two words for one concept would follow (the session's choice, D1, approved by the owner by name in round 20); judged as a `rejected` entry at slice 3's harvest |
| "result", the goals' word, for what a project backend declares for checking | `thread@backend-protocol@artifact-term` | the owner's word of rounds 10 and 11: a project backend checks a selected set of artifacts, not every result; judged as a `rejected` entry at slice 3's harvest |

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
fails (row 13). A second `initialize` is a valid Request object, so it is answered by a code of the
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

The causes as the session gave them, verbatim, each with the thread it stresses and its verdict.
Causes 1 to 7 are from round 3, cause 8 from round 4, cause 9 from round 6.

1. "**Byte identity becomes the reason projects declare loose comparisons everywhere.** Many results
   contain dates, so a project declares a loose comparator on most results and strictness is lost
   in practice. Stresses #identity-in-core. A cause for the harvest, to be judged as a tripwire."
   Thread: `thread@backend-protocol@identity-in-core`. Verdict: named as a cause for the harvest
   to judge as a tripwire on the head of #identity-in-core, at the milestone's last landing, where
   that head is recorded; a lead in the checks item's issue entry meanwhile.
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

## Acceptance criteria

Both are judged at slice 4, `spec@backend-protocol@independent-test-backend`, and reported in the
messages of the commits that land it.

### A1: the independent test backend passes the handshake and the messages built in this milestone with no library from ventus, using only its language's standard library and a general JSON library where the standard library has none `##a1-standard-library-only`

- Guards: `thread@backend-protocol@transport-framing` and
  `thread@backend-protocol@one-request-at-a-time`, and through them
  `criterion@backend-protocol@no-sdk-needed`.
- Judged by: slice 4.
- Fires when: the independent test backend needs anything beyond Rust's standard library and
  `serde_json` to pass the handshake and the messages built: a dependency on `ventus-protocol` or on
  another package of the workspace, another crate, a thread, or asynchronous I/O to read and answer
  its requests. Rust's standard library has no JSON parser, so `serde_json` is the general JSON
  library A1 admits (`argument@backend-protocol@arg-125`). `cargo tree` on its package shows its
  dependencies.

### A2: the independent test backend is written from the generated reference document alone, with no reading of the Rust source `##a2-reference-document-alone`

- Guards: `thread@backend-protocol@protocol-source`.
- Judged by: slice 4.
- Fires when: the independent test backend cannot be written from the generated reference document
  alone, without reading the Rust source: its writer, an agent given only a copy of the generated
  reference files in a directory outside the repository, with no access to the repository, reports a
  fact it needed that the document does not state, such as the JSON shape of an enum, or the
  backend fails a test for a reason the document does not state. The writer uses
  `serde_json::Value` only, with no derive and no type that mirrors a type of ventus, so that it
  follows the JSON shapes the document states rather than serde's conventions.

## Implementation sequence

Four slices, each one branch and one merge, in this order. Each slice's spec holds its steps, its
claims and its harvest row.

1. Framing and handshake, landed: its design is in `register@protocol@design` and in the root's
   design home, and its code in `path@ventus@crates/protocol/`. It built the Component `protocol`
   and its crate; the line framing; the JSON-RPC envelope and the error codes of the first mapping
   table; the types of the `initialize` exchange and the refusal of a version; nothing accepted
   before `initialize`; the serving loop. No role message: the mechanism lands empty, tested
   in-process over byte streams. Fails alone on: a message that does not survive a write and a read
   as one line, or an error code other than the table's.
2. [Supervision of a backend](backend-supervision.md),
   `spec@backend-protocol@backend-supervision`: the core's side: spawning from an argv in a
   working directory, the handshake under a start timeout, one request in flight, stderr into a log
   file, the stop sequence, a bounded restart, and an error naming the backend and quoting a line
   that is not a message. Fails alone on: a process left running after the stop, or a misbehaviour
   of the test backend not reported as the claim says.
3. [Role messages and the reference](role-messages-and-reference.md),
   `spec@backend-protocol@role-messages-and-reference`: the types of every message of the three
   roles, as drafts; the schema and the reference document generated from them and committed; the
   command `cargo x protocol-reference`; the test that fails when the committed files are stale.
   Fails alone on: a message whose JSON differs from what the reference document says, or a stale
   committed file that no test reports.
4. [The independent test backend](independent-test-backend.md),
   `spec@backend-protocol@independent-test-backend`: a Rust backend in a package of its own that
   does not depend on the protocol crate, using Rust's standard library and `serde_json::Value`
   only, written from the reference document alone, holding the three roles with fixed answers,
   driven through slice 2's supervision by an integration test of the protocol crate. It judges A1
   and A2. Fails alone on: the acceptance criteria firing.

## Order rationale

- Slice 1 before slice 2: the supervision speaks the framing and the handshake to a real process,
  and its test backend serves through slice 1's serving loop, so a failure of slice 2 is then a
  failure of the process handling, not of the framing.
- Slice 2 before slice 3: neither needs the other's machinery, and the mechanism the core runs on is
  proven against a process before the message vocabulary grows, as the first-step test of
  `skill@knowledge-architect-planning@cutting-steps-and-slices` asks.
- Slice 3 before slice 4: the independent test backend is written from slice 3's reference document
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
  (`argument@backend-protocol@arg-132`).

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
milestone holds to it: slice 3 specifies those threads in the reference document as types only, and
their behaviour is built by the items the third mapping table names.

## Harvest

Each slice's row is in its spec. The row of this document itself, carried out at the milestone's
last landing, in the commit that deletes this document or before it:

- **The decisions whose behaviour no slice builds** are recorded as design heads, under
  `skill@knowledge-architect-decision-recording`, in the design home of the Component that owns
  each: the root design home, `register@ventus@design`, unless a slice built that Component. From
  that landing on they are part of no spec, and no work implements them, so a design home is their
  home (`primer@intent-and-claims`). Each head carries its standing argument from this document. The
  issue entry of the item that will build it cites the head instead of carrying the decision, and a
  lead of that entry that states the decision is rewritten in place as that citation. The
  decisions, each with the entries that cite it:
  - #project-manifest: the manifest `ventus.toml`, its search, the path ventus prints, `--manifest`,
    its optional root, `builtin:<name>`, the refusal of two comparators with the same kind and name,
    and its resolved copy in the record; the graph-engine item, which builds its reader;
  - #builtin-through-protocol: the built-ins ship inside the `ventus` binary and are started by
    self-spawn; the graph-engine, checks and generic-study items;
  - #backend-environment: the environment is not recorded, and the backend reports what it used
    through `project/provenance`; the graph-engine item. The inheritance is slice 2's harvest;
  - #study-selection: ventus filters the studies by patterns, and records the selection as given
    and the resolved list; the graph-engine item. The answer of `project/studies` is slice 3's
    harvest;
  - #backend-options: values from the manifest, overridden by `-o`; ventus checks them, then the
    backend; `ventus options` lists them; they are recorded, and provenance reports what they
    resolved to; the graph-engine item. The declaration and the passing in `initialize` are slice
    3's harvest;
  - #display-at-check, with its unmeasured assumption on Chromium and `file://`; the checks and
    report items;
  - #identity-in-core: an artifact whose project declared no comparator is compared by ventus as
    byte identity, recorded as `ventus/bytes` at ventus's version; the checks item. That a kind has
    no default comparator is slice 3's harvest, since the declaration types carry none;
  - #artifacts-after-failure: ventus asks `project/artifacts` also after a study's task failed; the
    graph-engine item. The field "not produced" is slice 3's harvest;
  - #transport-framing: an executor backend never lets a task inherit its standard input or its
    standard output (`argument@backend-protocol@arg-34`); the graph-engine item, which builds the
    local executor;
  - #version-exchange: a capability a campaign needs and a backend lacks is refused when the
    campaign is created (`argument@backend-protocol@arg-7`); the graph-engine item, which creates
    the first campaign. The capabilities' place in the reply is slice 1's harvest,
    `design@protocol@backend-capabilities`;
  - the resume rules: a resume uses the recorded manifest, the recorded options and the recorded
    resolved list of studies, without resolving the selection again, and compares the provenance and
    the backends' names and versions that the backends report with the recorded ones
    (#project-manifest, #backend-options, #study-selection, #backend-environment); the resume item;
  - what the run's record keeps: the resolved manifest, the resolved options, the selection as given
    and resolved, each backend's name and version, the declared artifacts with those not produced
    and their reasons, and the attachments with their errors (#project-manifest, #backend-options,
    #study-selection, #version-exchange, #artifacts-after-failure, #study-attachments); the
    run-record item, whose record's layout stays its own.
- **What this milestone leaves open** stays a lead in the issue entry of the item that decides it,
  under "Leads from the design of the backend protocol", where it already is; no harvest writes it
  again:
  - the graph-engine item: premortem causes 2, 6 and 7 as causes, and causes 3 and 8 as claims of
    the steps that build the first built-in and the reader; the survey's notes on CTest fixtures and
    on progress tied to the request that caused it, and its finding that a scheduler may start a
    task twice (`argument@backend-protocol@arg-44`); how the local executor kills a task's process
    tree on Windows;
  - the checks item: the verdict of a skipped study, under the whole clause of
    `goal@strict-verdicts` on a missing result, with Q1 and Q2 of its entry; how an artifact not
    produced enters the verdict; the verdict of a one-sided check; the rest of a kind's contract,
    which may change the comparator messages; premortem cause 1;
  - the report item: the display of a skipped study, of an artifact with one side absent and of the
    attachments' links; the check of the assumption of #display-at-check;
  - the run-record item: the record's layout;
  - the resume item: what follows a difference found at resume;
  - the scheduling item: the use of the oversubscribable flag; the outcome for a resource name the
    executor does not declare; passing a task the ids of its instances;
  - the cluster item: file staging; `policy-placement`, which #executor-messages leaves open;
  - the history item: premortem cause 9 as a cause.
- **The citations of this document** in issue entries, in
  `design@ventus@no-reader-for-earlier-tool-records` and in `design@ventus@comparator-backend-term`
  dangle when this document leaves, and are re-pointed by what they name: a citation that names a
  decision harvested as a head, by a slice or by the first bullet above, to that head. A citation
  that names this document whole as work an entry depends on, as "It depends on
  `milestone@plans@backend-protocol`", is re-pointed to the design home of the Component `protocol`,
  which holds the protocol that work built. The sentence of `issue@ventus@goal-easy-adaptation` on
  the owner's statements about a project's own kinds is re-pointed to the head of #comparator-role,
  which records the owner's expectation as a premise (slice 3's harvest).
- **The losing alternatives** go to the `rejected` homes only where
  `skill@knowledge-architect-decision-recording@losing-alternatives` admits them, each cited by the
  head whose argument covers it. The rivals of #backend-term and #artifact-term are judged at the
  harvest of the slice that builds the names they would rename, each cited by
  `design@ventus@backend-term`, `design@ventus@comparator-backend-term` or
  `design@ventus@artifact-term`: "adaptation", "adapter" and "plugin" at slice 1's, which builds the
  trait `Backend` and the roles; "kind backend", "artifact backend", "artifact provider" and
  "result" at slice 3's, which builds the comparator role and `project/artifacts`; and, for the
  manifest key `[backends]`, at the milestone's last landing.
- **The premortem's causes** are judged as
  `skill@knowledge-architect-decision-recording@ruled-tripwires` says, against the head that holds
  the decision each stresses, at the harvest that records that head: cause 1 is judged first as a
  tripwire on the head of #identity-in-core. A cause not admitted as a tripwire stays a lead in the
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
