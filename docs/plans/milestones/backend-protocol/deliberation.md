# The deliberation of the backend protocol

This file holds the Threads and the Arguments of the design discussion of the backend protocol,
`milestone@plans@backend-protocol`, whose `README.md` holds every other section.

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

**The second discussion.** A second design discussion revised this milestone after slices 1 and 2
had landed: it begins at the owner's message "Hey, before going much in this project, I'd like to
rediscuss its exact scope and goals", and its rounds are named "discussion 2, round <n>", as the
milestone document's "Status and audience" numbers them. Its checkpoint table of discussion 2, round
9, was put to the owner with "I propose convergence on this table. Your word on it closes the
discussion."; in discussion 2, round 10, the owner answered it "agreed on this table", which closes
every thread of that table in the state it gave: this is "the convergence word of discussion 2"
below. Its threads follow the first discussion's, from
`thread@backend-protocol@hosted-instance` on, and its arguments from
`argument@backend-protocol@arg-143` on. It reversed two threads of the first discussion,
`thread@backend-protocol@backend-roles` and `thread@backend-protocol@comparator-role`, and moved
the design and the harvest of five others, the properties of a comparison, to the checks item;
each such item says so. Thread `thread@backend-protocol@role-removal-slice` closed after the
convergence word, in discussion 2, round 11.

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

### ventus sends the exact protocol version in `initialize`; any other version is refused with the supported and the requested one; nothing is accepted before `initialize`; the reply carries name, version, role, capabilities and options `##version-exchange`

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
  applies stands. In the second discussion `thread@backend-protocol@roles-per-program` changed the
  reply's `roles` to one `role`, which moves the version at slice 3
  (`argument@backend-protocol@arg-170`), and the argument for the backend's name and version, first
  a comparator backend's (`argument@backend-protocol@arg-37`), stands on the project backend's
  declarations since (`argument@backend-protocol@arg-172`); slice 3's harvest rewrites
  `design@protocol@backend-name-and-version` on it.

### A backend declares its roles in `initialize`, and one program may hold several `##backend-roles`

- Proposed by the session, round 1.
- Final state: `approved`, by the round-7 word, then reversed in the second discussion by
  `thread@backend-protocol@roles-per-program`, closed by the convergence word of discussion 2. It
  was presumed settled from round 2, on the owner's answer that a project ships its own kinds.
- Arguments: `argument@backend-protocol@arg-9`, `argument@backend-protocol@arg-24`.
- Shape: "Losing alternatives", "Reversed threads"; the rival "several roles per process".
- Harvest: done at slice 1's harvest, the head of `thread@backend-protocol@backend-roles` (reversed by `design@protocol@one-role-per-backend-process`); reversed at slice 3's
  harvest, the head replaced by the successor of `thread@backend-protocol@roles-per-program`.
- The owner's words, round 2: "For kinds: the plan is more that a specific project can ship its own
  ways to compare artifacts that have very specific constraints or formats." and "Reusing a
  comparator of another project is something a project has to decide by itself though. I do not see
  how this bears on our design."
- Relations: rival, one program per role, in "Losing alternatives", which stays defeated on another
  ground since the second discussion.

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
  supervision's restart relies on it; the reference document states the rule to authors (slice 4).
- Relations: it lets `thread@backend-protocol@one-request-at-a-time` cancel by a kill and
  `thread@backend-protocol@executor-messages` wait on one instance while another starts tasks.
  Premortem cause 2 stresses it.

### Preparation, finalisation and comparison are tasks the executor runs, never work inside a backend `##heavy-work-as-tasks`

- Proposed by the session, round 1.
- Final state: `approved`, by the round-7 word; presumed settled from round 2.
- Arguments: `argument@backend-protocol@arg-12`, `argument@backend-protocol@arg-63`.
- Shape: "Decided design", "Heavy work as tasks".
- Harvest: the design home of the Component `protocol`, at slice 4's harvest, as part of the
  interface of `project/prepare`, which returns a task description. A comparison is a task run by
  ventus since the second discussion, no message of the protocol
  (`thread@backend-protocol@comparators-in-core`).
- Relations: `thread@backend-protocol@comparison-as-task` follows from it.

### The project role answers `project/studies`, `project/prepare`, `project/tasks`, `project/artifacts` and `project/provenance`, as drafts later items complete `##project-messages`

- Proposed by the session, round 1, as "A first draft, which later items complete".
- Final state: `approved`, by the round-7 word; presumed settled from round 2.
- Arguments: none names it alone. `argument@backend-protocol@arg-47` bears on every protocol
  thread, and `argument@backend-protocol@arg-61` adds to `project/artifacts` whether an artifact is
  optional.
- Shape: "Decided design", "Messages of the project role"; the third table of "Mapping tables".
- Harvest: the design home of the Component `protocol`, at slice 4's harvest, as an interface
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
- Harvest: the design home of the Component `protocol`, at slice 4's harvest. How a reference is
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
- Harvest: the design home of the Component `protocol`, at slice 4's harvest. What a handle holds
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
- Harvest: the design home of the Component `protocol`, at slice 4's harvest. File staging stays
  with the cluster item.

### A task declares `processes` and `cores` per process; the project's command launches its own ranks `##parallel-launch`

- Proposed by the session, round 2, from the survey's finding
  (`argument@backend-protocol@arg-46`).
- Final state: `approved`, by the round-7 word; still open in round 3, presumed settled from the
  round-3 checkpoint.
- Arguments: `argument@backend-protocol@arg-46`, `argument@backend-protocol@arg-52`.
- Shape: "Decided design", "The description of a task".
- Harvest: the design home of the Component `protocol`, at slice 4's harvest.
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
  existing kind, a built-in's or another backend's. The owner's word of round 11 closed it. The
  second discussion reversed it: `thread@backend-protocol@builtin-comparators-only`, the owner's
  proposal of discussion 2, round 1, closed by the convergence word of discussion 2, takes the
  comparator role out of the protocol.
- Arguments: `argument@backend-protocol@arg-15`, `argument@backend-protocol@arg-16`,
  `argument@backend-protocol@arg-23`, `argument@backend-protocol@arg-24`,
  `argument@backend-protocol@arg-27`, `argument@backend-protocol@arg-37`,
  `argument@backend-protocol@arg-74`, `argument@backend-protocol@arg-114`,
  `argument@backend-protocol@arg-127`, `argument@backend-protocol@arg-128`,
  `argument@backend-protocol@arg-130`, `argument@backend-protocol@arg-131`,
  `argument@backend-protocol@arg-133`.
- Shape: "Losing alternatives", "Reversed threads".
- Harvest: since the second discussion, the reversed thread is judged at slice 3's harvest under
  `skill@knowledge-architect-decision-recording@losing-alternatives`, as a rival of the head of
  `thread@backend-protocol@builtin-comparators-only`, and written into `register@ventus@rejected`
  where a recording test admits it. The rule on what a comparison
  depends on is a property of ventus's built-in comparisons, a lead in the checks item's entry
  (milestone document, "Decided design", "Built-in comparisons"). The owner's expectation that a
  project's own kinds are not very hard to support was replaced by the owner's proposal of
  discussion 2, round 1.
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
- Relations: the collision rule of `thread@backend-protocol@project-manifest` followed it and leaves
  with it, and `thread@backend-protocol@one-sided-check` adds to each comparator whether it needs a
  reference. Reversed by `thread@backend-protocol@builtin-comparators-only`.

### `comparator/compare` takes two paths and an output directory and returns a task that writes a result file `##comparison-as-task`

- Proposed by the session, round 1.
- Final state: `approved`, by the round-7 word. "two paths and an output directory, not a run" was
  added in round 3.
- Arguments: `argument@backend-protocol@arg-17`, `argument@backend-protocol@arg-62`,
  `argument@backend-protocol@arg-63`, `argument@backend-protocol@arg-66`,
  `argument@backend-protocol@arg-76`, `argument@backend-protocol@arg-78`.
- Shape: "Decided design", "Built-in comparisons", since the second discussion: a property of
  ventus's built-in comparisons, no protocol message (`thread@backend-protocol@comparators-in-core`).
- Harvest: the root design home, at the milestone's last landing (this document's harvest row), as
  a property of ventus's built-in comparisons since the second discussion; the checks item's issue
  entry cites the head. The result file's format and the verdict rule stay with the checks item; a
  comparison outside a run, with the history item.
- Relations: `thread@backend-protocol@one-sided-check`, closed in round 11, lets either of the two
  paths be absent.

### A comparison's display is written into the record as static files when the check runs `##display-at-check`

- Proposed by the session, round 1.
- Final state: `approved`, by the round-7 word; presumed settled from round 2.
- Arguments: `argument@backend-protocol@arg-18`.
- Shape: "Decided design", "Built-in comparisons", since the second discussion.
- Harvest: the root design home, at the milestone's last landing (this document's harvest row);
  the issue entries of the checks item and of the report item, which checks the assumption below,
  cite the head.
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
- Shape: "Decided design", "Built-in comparisons", since the second discussion.
- Harvest: the root design home, at the milestone's last landing (this document's harvest row): the
  byte identity in ventus, recorded as `ventus/bytes`, and that a kind has no default comparator,
  which the head of `thread@backend-protocol@comparator-role` was to hold before the second
  discussion reversed that thread (`argument@backend-protocol@arg-74`); the checks item's issue
  entry cites the head, and premortem cause 1 is judged against it.
- Relations: it stays in ventus under `thread@backend-protocol@builtin-through-protocol`; premortem
  cause 1 stresses it.

### The Rust types are the source of the protocol: a JSON Schema and a reference document are generated from them, committed, and checked current by the tests `##protocol-source`

- Proposed by the session, round 1.
- Final state: `approved`, by the round-7 word; presumed settled from round 2.
- Arguments: `argument@backend-protocol@arg-68`.
- Shape: "Decided design", "The source of the protocol"; slice 4.
- Harvest: the design home of the Component `protocol`, at slice 4's harvest.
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
- Shape: "Implementation sequence" and the slice specs, slice 5's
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
  home (this document's harvest row), which the graph-engine item's issue entry cites. At slice 3's
  harvest, `design@ventus@builtin-through-protocol` loses "a built-in comparator" from its examples,
  and its argument is rewritten (`argument@backend-protocol@arg-173`).
- The owner's words, round 3: "The main idea behind this is that upstreaming a kind or comparator
  stays as simple as possible. A project might choose to add such comparators and kind for generic
  objects that are not yet built-in. If built-ins speak the same protocol,two advantages:" / "any
  custom protocol can use any protocol feature we build for a builtin kind" / "upstreaming a kind is
  nearly no work if the adapter was already in rust, and it is a near 1 to 1 port if in another
  language, which is still considerably simpler than reimplementing with a different logic." /
  "Shipping inside the same binary solves the installation pain that could have occured."
- Relations: it keeps `thread@backend-protocol@identity-in-core` inside ventus and grounded
  `thread@backend-protocol@comparator-role` after the withdrawal, until the second discussion
  reversed that thread. It decides `thread@backend-protocol@comparators-in-core` against its rival,
  and its single binary is one instance in the new reason of the rival one program per role.
  Premortem cause 3 stresses it.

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
  with the same kind and the same name, and a project may add a comparator to a built-in kind. The
  second discussion removed the collision rule with the comparator role: no backend declares a
  comparator (`thread@backend-protocol@builtin-comparators-only`).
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
- Harvest: the design home of the Component `protocol`, at slice 4's harvest, for the declaration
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
- Harvest: the design home of the Component `protocol`, at slice 4's harvest, for the answer of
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
- Harvest: the design home of the Component `protocol`, at slice 4's harvest. The verdict of a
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
- Harvest: none since the second discussion, which reversed the role it argued for
  (`thread@backend-protocol@builtin-comparators-only`): it has no subject left, and stays in this
  deliberation only.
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
- Harvest: since the second discussion, its rule, that no campaign option and no setting from
  outside an artifact's declaration loosens a comparison, is a property of ventus's built-in
  comparisons (milestone document, "Decided design", "Built-in comparisons"), recorded as a head of
  the root design home at the milestone's last landing (this document's harvest row); the ruled-out
  campaign options are judged at the same landing under
  `skill@knowledge-architect-decision-recording@losing-alternatives`, as a rival of that head.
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
  `comparator-backend-term`. Their rivals are judged as `rejected` entries at the
  harvest of the slice that builds the names they would rename, as the document's harvest says. The
  second discussion removed the third role (`thread@backend-protocol@builtin-comparators-only`):
  slice 3's harvest removes `comparator-backend-term`, rewrites
  `design@ventus@backend-term` without "a kind of result", and the rivals for the third role's name
  are judged at no harvest.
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
  4's harvest, as the document's harvest says. At slice 3's harvest the head says that an
  artifact's kind and comparator are ones ventus provides
  (`thread@backend-protocol@builtin-comparators-only`). The vocabulary of every head harvested from this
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
- Shape: "Decided design", "Messages of the project role"; slice 4's message drafts.
- Harvest: the design home of the Component `protocol`, at slice 4's harvest, as part of the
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
- Shape: "Decided design", "Messages of the project role"; slice 4's message drafts.
- Harvest: the design home of the Component `protocol`, at slice 4's harvest; that ventus asks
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
- Shape: "Decided design", "Built-in comparisons", since the second discussion: a property of
  ventus's built-in comparisons, no protocol message.
- Harvest: the root design home, at the milestone's last landing (this document's harvest row), as
  a property of ventus's built-in comparisons since the second discussion; the checks item's issue
  entry cites the head. The verdict of a one-sided check stays with the checks item, and the display
  of a side absent with the report item, each a lead in its entry.
- The argument that closed it: the goals' head says each checked result is compared with the
  matching result of a reference "or judged by a criterion the project declares, such as an error
  bound", and `goal@strict-verdicts` says a checked result "missing from the reference is shown as
  new". A comparison
  that takes two paths can neither judge a criterion on one artifact nor show an artifact with no
  reference side.
- Relations: it changes the two paths of `thread@backend-protocol@comparison-as-task`, and adds a
  declaration to each comparator of `thread@backend-protocol@comparator-role`.

### Running a public hosted instance is the owner's plan, undecided, and no goal of the software `##hosted-instance`

- Proposed by the session, discussion 2, round 1, against the owner's framing of that round, whose
  aim included a public showcase instance with bounded storage and paid subscriptions.
- Final state: `approved`. In discussion 2, round 2, the owner agreed that a hosted instance is no
  goal of the software, and reported that whether the owner runs one is undecided; the convergence
  word of discussion 2 closed it.
- Arguments: `argument@backend-protocol@arg-146`, `argument@backend-protocol@arg-154`.
- Shape: milestone document, "Decided design", "The shared service".
- Harvest: none in this milestone: a lead in `issue@ventus@history-and-approval-server`, written by
  the commit "Carry the ruled goals into the issue entries, and delete the goal review's record".
- Relations: what the owner wanted of the instance in the software is
  `thread@backend-protocol@server-tenancy`.

### ventus is built so that one deployment serves many projects, people and groups, each person acting within their access: `goal@shared-service` `##server-tenancy`

- Proposed by the owner, discussion 2, round 1: a deployable instance with users, groups and
  projects; the session minted the slug.
- Final state: `approved`. In discussion 2, round 2, the owner asked that ventus be built with this
  capability in mind, and judged that it should enter the goals; it was drafted and reviewed under
  `skill@knowledge-architect-goal-setting` in rounds 3 to 8 of discussion 2, and the owner approved
  the goal in round 8. The convergence word of discussion 2 closed it.
- Arguments: `argument@backend-protocol@arg-154`, `argument@backend-protocol@arg-165`.
- Shape: `goal@shared-service`; milestone document, "Decided design", "The shared service".
- Harvest: done: the commit "Record the goal review of the shared service, with the goals the
  owner ruled" wrote `goal@shared-service`.

### Only the ventus runner uploads to a service, started by CI or by hand with a token given as a secret; the upload interface is documented for no other tool `##ingest-sources`

- Proposed by the session, discussion 2, round 1, as a question only the owner could answer, with
  the default that only ventus campaigns upload.
- Final state: `approved`, on the owner's answer of discussion 2, round 2: the runner uploads, CI or
  another means starts the runner with tokens given as secrets, and no upload API is documented,
  though nothing prevents someone from using one that exists. The convergence word of discussion 2
  closed it.
- Arguments: `argument@backend-protocol@arg-153`, `argument@backend-protocol@arg-155`.
- Shape: milestone document, "Decided design", "The shared service".
- Harvest: the root design home, at the milestone's last landing (this document's harvest row), a
  decision no work implements, which `issue@ventus@history-and-approval-server` cites in place of
  its lead.

### Kinds of artifacts and their comparators belong to ventus; a project brings none, and the comparator role leaves the protocol `##builtin-comparators-only`

- Proposed by the owner, discussion 2, round 1.
- Final state: `approved`. In discussion 2, round 2, the owner named it the main point of the
  discussion, and asked that the part already built be reversed and the milestone revised first. In
  discussion 2, round 4, the owner approved the session's default G1 of the goal review: the
  exclusion is a design head, not a goal. The convergence word of discussion 2 closed it.
- Arguments: `argument@backend-protocol@arg-143`, `argument@backend-protocol@arg-144`,
  `argument@backend-protocol@arg-145`, `argument@backend-protocol@arg-147`,
  `argument@backend-protocol@arg-148`, `argument@backend-protocol@arg-157`,
  `argument@backend-protocol@arg-160`, `argument@backend-protocol@arg-166`,
  `argument@backend-protocol@arg-167`, `argument@backend-protocol@arg-172`,
  `argument@backend-protocol@arg-173`.
- Shape: milestone document, "Decided design", "No comparator a project brings".
- Harvest: the root design home, at slice 3's harvest, a head under the thread's slug, with the
  owner's concern over the security of a project's code run on a shared service as a premise
  attributed to the owner with its hedges: a fear, of a risk that might be hard to manage without a
  dedicated maintenance team, from an owner who is no expert of such projects. The head stands on
  its argument and names no one as the source of an argument; the approval of G1 is no ground, and
  goes in the harvest's commit message. Over the parked
  `thread@backend-protocol@sandboxed-comparators`, the head states the session's ranking in the weak
  form, as the milestone document's "No comparator a project brings" gives it. The same harvest
  writes the reversals and rewrites the milestone document's "What is already decided" lists.
- Relations: it reverses `thread@backend-protocol@comparator-role` and leaves
  `thread@backend-protocol@reuse-argument-for-kinds` without a subject;
  `thread@backend-protocol@project-verdict-kind` completes it;
  `thread@backend-protocol@client-side-comparators` lost to it;
  `thread@backend-protocol@sandboxed-comparators` is parked against it, with cause P1 as its
  re-entry; causes P1 and P2 stress it.

### ventus provides a kind `verdict`, through which a project reports the outcome of a check run on its side, with the check's name, version and options and an optional details file `##project-verdict-kind`

- Proposed by the session, discussion 2, round 1, completing
  `thread@backend-protocol@builtin-comparators-only` from the owner's boolean verdict computed
  locally.
- Final state: `approved`. In discussion 2, round 2, the owner called it the shape the owner had in
  mind; the convergence word of discussion 2 closed it. The options of the check were added at the
  review of this revision, on the words of `goal@traceable-verdicts`, "with which options", which
  `argument@backend-protocol@arg-149` had not quoted.
- Arguments: `argument@backend-protocol@arg-144`, `argument@backend-protocol@arg-149`.
- Shape: milestone document, "Decided design", "The `verdict` kind".
- Harvest: the root design home, at the milestone's last landing (this document's harvest row);
  the checks item's issue entry cites the head, and the kind's contract stays the checks item's.
- Relations: cause P3 stresses it.

### Each backend process holds exactly one role, declared as one value `role`; one program may serve either role, chosen by its argv `##roles-per-program`

- Proposed by the session, discussion 2, round 2, as a question: with two roles left, does one
  program still hold several? In discussion 2, round 9, the session made it precise as one role per
  process, so that one binary may serve either role.
- Final state: `approved`. In discussion 2, round 3, the owner saw little reason to bundle the two
  roles in one program, finding them fairly orthogonal; the checkpoint of discussion 2, round 9, listed it "your word; made precise as one
  role per *process*", and the convergence word of discussion 2 closed it.
- Arguments: `argument@backend-protocol@arg-162`, `argument@backend-protocol@arg-164`,
  `argument@backend-protocol@arg-169`, `argument@backend-protocol@arg-170`,
  `argument@backend-protocol@arg-171`.
- Shape: milestone document, "Decided design", "One role per process"; slice 3,
  `spec@backend-protocol@one-role-per-process`.
- Harvest: the design home of the Component `protocol`, at slice 3's harvest, reversing
  the head of `thread@backend-protocol@backend-roles` (reversed by `design@protocol@one-role-per-backend-process`), in two heads, since its two statements lose to different nearest
  rivals: one role per backend process, against several roles per process; and one program that may
  serve either role, against one program per role. The thread's name speaks of programs, so each
  head takes a slug that names its decision: `#roles-per-program → one-role-per-backend-process` and
  `#roles-per-program → program-may-serve-either-role`. "Several roles per process" goes to the
  `rejected` home of `protocol` where a recording test admits it;
  `one-program-per-role` leaves it under D2 of the milestone document, which the
  owner ruled for the session's default.
- Relations: it reverses `thread@backend-protocol@backend-roles`, and moves the protocol version,
  as `thread@backend-protocol@version-exchange` asks.

### No plan document of the service now: its issue entry holds the leads, and the roadmap places it right after the generic-study item `##early-archive-server`

- Proposed by the session, discussion 2, round 2, answering the owner's question whether an early
  archive server is useful; its rival was a spec of the service written now.
- Final state: `approved`. In discussion 2, round 3, the owner agreed on the position after item 7
  of the roadmap, `issue@ventus@generic-study-backend`, and on the session's plan; the convergence
  word of discussion 2 closed it.
- Arguments: `argument@backend-protocol@arg-157`, `argument@backend-protocol@arg-158`,
  `argument@backend-protocol@arg-159`, `argument@backend-protocol@arg-165`.
- Shape: milestone document, "Decided design", "The shared service"; `path@ventus@docs/roadmap.md`.
- Harvest: none: the leads are in `issue@ventus@history-and-approval-server`, and the roadmap moves
  the item in this revision's commit, on the owner's word.

### ventus's comparators are a library that the core and a service link; a comparison runs as a task whose command starts `ventus` in a comparison mode, with no backend and no role `##comparators-in-core`

- Proposed by the session, discussion 2, round 9, in the draft of this revision, from its lead of
  discussion 2, round 2, on the checks item.
- Final state: `argued`, closed by the argument below, in the convergence word of discussion 2.
- Arguments: `argument@backend-protocol@arg-159`, `argument@backend-protocol@arg-168`,
  `argument@backend-protocol@arg-173`.
- Shape: milestone document, "Decided design", "Built-in comparisons".
- Harvest: the root design home, at the milestone's last landing (this document's harvest row); the
  checks item's issue entry cites the head, and builds the comparisons.
- The argument that closed it: its only rival, a comparator role held by ventus's built-ins alone,
  contradicts `design@ventus@builtin-through-protocol`, which says the protocol offers a backend of
  ventus nothing it does not offer an external one.
- Relations: `thread@backend-protocol@comparison-as-task`, `thread@backend-protocol@one-sided-check`,
  `thread@backend-protocol@display-at-check`, `thread@backend-protocol@identity-in-core` and
  `thread@backend-protocol@kind-campaign-options` stay as properties of the comparisons it shapes;
  causes P4 and P5 stress it.

### Comparators a project brings, run only in its local campaigns, their results stored and shown by a service `##client-side-comparators`

- Proposed by the session, discussion 2, round 1, as a rival it expected to lose, so that its
  defeat is on the record.
- Final state: `ruled-out`. In discussion 2, round 2, the owner agreed it is not a good solution;
  the convergence word of discussion 2 closed it.
- Arguments: `argument@backend-protocol@arg-148`, `argument@backend-protocol@arg-151`.
- Shape: milestone document, "Losing alternatives".
- Harvest: judged at slice 3's harvest under
  `skill@knowledge-architect-decision-recording@losing-alternatives`, as a rival of the head of
  `thread@backend-protocol@builtin-comparators-only`.
- The fact that decided it: a pair of kept campaigns that no local run compared together can never
  be compared, which fails "compares any two" of `goal@campaign-history`.

### Comparators of a project compiled to WebAssembly, run in a sandbox with bounded memory and time `##sandboxed-comparators`

- Proposed by the session, discussion 2, round 1, as a rival of
  `thread@backend-protocol@builtin-comparators-only`.
- Final state: `parked`, as the session proposed. In discussion 2, round 2, the owner agreed to park
  it, called it the second shape the owner had in mind, which the owner had thought too large a
  security surface to maintain alone, and judged the WebAssembly sandbox probably to reduce that
  surface significantly;
  the owner reported, unsure, having built MED for WebAssembly, which is not established. The
  convergence word of discussion 2 confirmed it parked.
- Arguments: `argument@backend-protocol@arg-152`, `argument@backend-protocol@arg-156`.
- Shape: milestone document, "Losing alternatives", the row "WebAssembly plug-ins", and "Later
  consequences".
- Harvest: none: a parked thread. Its re-entry, cause P1, is a lead in
  `issue@ventus@history-and-approval-server`.
- Re-entry: a project's data fits no kind of ventus, and reducing it locally loses a comparison the
  project needs (cause P1).

### A project ships a display as data, such as a chart specification over a table artifact, which ventus renders with no project code run `##declarative-displays`

- Proposed by the session, discussion 2, round 1.
- Final state: `parked`. In discussion 2, round 2, the owner asked what purpose it serves and what it
  costs; the session answered in its reply; in discussion 2, round 3, the owner judged it useful and
  asked that it stay parked until much later, not as a priority, unless the session judged it
  important to consider in early designs; the session raised no such reason. The convergence word of discussion 2 confirmed it
  parked.
- Arguments: `argument@backend-protocol@arg-150`, `argument@backend-protocol@arg-161`,
  `argument@backend-protocol@arg-163`.
- Shape: milestone document, "Later consequences".
- Harvest: none: a parked thread, a lead in `issue@ventus@campaign-report`.
- Re-entry: the design of the report's displays, in `issue@ventus@campaign-report`.

### The removal of the comparator role and the change to one role per process land in a slice of their own, before the role messages `##role-removal-slice`

- Proposed by the owner as a question, hedged with a "maybe", in discussion 2, round 11, after the
  convergence word: whether the revision should add an intermediate slice before the role-messages
  slice, then numbered 3, rather than fold the change into it.
- Final state: `approved`. The session adopted the owner's question on its own argument,
  `argument@backend-protocol@arg-175`; the owner's question was no ruling. After the review of this
  revision the session put the slice to the owner by name, as Q4, and the owner confirmed it. The
  round and that answer are after the last checkpoint and in no committed transcript: this item and
  `argument@backend-protocol@arg-174` and `argument@backend-protocol@arg-175` are their whole
  record.
- Arguments: `argument@backend-protocol@arg-174`, `argument@backend-protocol@arg-175`.
- Shape: milestone document, "Implementation sequence", slice 3, and "Order rationale";
  `spec@backend-protocol@one-role-per-process`.
- Harvest: none: the cut of the slices leaves with this document.
- The session's argument: a slice of its own corrects the design homes before the largest
  slice starts, lets each slice fail on its own observation, and costs one more branch and review.
- Rival: the change folded into the role-messages slice, the session's draft. Defeated: the design
  homes would state the comparator role through the whole of the largest slice, in divergence from
  this document.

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

From `argument@backend-protocol@arg-143` on, the arguments are the second discussion's, in order of
appearance, each with its round named "discussion 2, round <n>". Their key words follow the rule of
`skill@knowledge-architect-planning@spec-contents` as it stands: the session's verbatim, from the
committed transcript, and the owner's attributed, the owner's verbatim words being in the
transcript. The arguments of the goal review, discussion 2, rounds 4 to 8, are recorded in the
commit "Record the goal review of the shared service, with the goals the owner ruled", except those
that bear on a thread of this document.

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

### A comparator run by a shared service would be the service's own, and the owner feared that a project's code run there might be a security risk hard to manage without a dedicated maintenance team `##arg-143`

Discussion 2, round 1, the owner. Threads: `thread@backend-protocol@builtin-comparators-only`, `thread@backend-protocol@sandboxed-comparators`.

Key words, attributed: the owner wrote that a shared server that runs comparators for the displays of differences may have to own them, and that letting public users run the code of their own comparators on it may be a security risk hard to manage without a dedicated maintenance team, adding that the owner is no expert of such projects.

### The built-in kinds can be varied enough that most data reduces to one of them, and a project's own check can run locally and be reported as a verdict `##arg-144`

Discussion 2, round 1, the owner. Threads: `thread@backend-protocol@builtin-comparators-only`, `thread@backend-protocol@project-verdict-kind`.

Key words, attributed: the owner saw no use case that the built-in kinds and comparators would not cover, if varied enough that most data reduces to one of them without a significant loss; a classifier that is not deterministic would run locally in the project's backend, its result registered as a boolean verdict or as other artifacts, with the one issue that the server cannot apply it again to compare with an older validation.

### Removing the comparator backend removes a large part of the protocol, server side and project side `##arg-145`

Discussion 2, round 1, the owner. Threads: `thread@backend-protocol@builtin-comparators-only`.

Key words, attributed: the owner judged that getting rid of the comparator backend simplifies the project a lot, server side and project side, by removing a large part of the protocol, and removes the situation where a server cannot render on the fly for lack of a project's comparators.

### A goal binds every later design decision, so a hosted instance with subscriptions is a plan, not a goal `##arg-146`

Discussion 2, round 1, the session. Threads: `thread@backend-protocol@hosted-instance`.

Key words: "Argument: a goal binds every later design decision. "Subscriptions" as a goal would make billing a requirement of the software." / "Rival: your framing, with the public instance as a goal. It would put the legal and abuse work of §2 into the project's scope."

### The earlier tool already closed its set of kinds, and its four kinds cover what TrioCFD checks today `##arg-147`

Discussion 2, round 1, the session, from one agent's reading of the earlier tool on `next`. Threads: `thread@backend-protocol@builtin-comparators-only`.

Key words: "vnv-pipeline already made your choice. Its kinds are a closed set" / "Its four kinds cover everything TrioCFD checks today" / "The gaps it records are a comparator per image, tables of numbers, and "a study's own statement of what it checks, and whether that check passes" (comparators-beyond-pixels.md:107-112). The proposed fix there is a new built-in kind, not a project-defined comparator." The lines the session cited in that file are lines 18 to 23 on `next`, as read again at assembly; the kinds are `path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 1428 to 1450 on `next`.

### A comparator only the project holds cannot compare two campaigns kept on a service, which fails "compares any two" `##arg-148`

Discussion 2, round 1, the session. Threads: `thread@backend-protocol@builtin-comparators-only`, `thread@backend-protocol@client-side-comparators`.

Key words: "`goal@campaign-history` asks ventus to compare **any two** kept campaigns. A comparator that only the project holds cannot run between two archived campaigns on the server. So keeping custom comparators means that goal is met for some artifacts and not for others. That fact ranks the shapes below. It is not only a cost to weigh."

### A bare boolean names neither the criterion nor its version; a `verdict` kind carrying both meets `goal@traceable-verdicts` `##arg-149`

Discussion 2, round 1, the session. Threads: `thread@backend-protocol@project-verdict-kind`.

Key words: "your plain boolean artifact would break `goal@traceable-verdicts`, which needs "the comparison or criterion used, at which version". A bare boolean carries neither the criterion nor its version. This kind restores both without any project code on the server." / "What it gives up, as you said: the server cannot apply the criterion again to an older campaign. It shows the recorded verdict and its criterion."

### A display shipped as data keeps a project's own displays with no project code run `##arg-150`

Discussion 2, round 1, the session. Threads: `thread@backend-protocol@declarative-displays`.

Key words: "Argument: it keeps the "displays of its own" part of `goal@easy-adaptation` with no security cost. The server runs a fixed renderer and the project's input is data." / "Rival: no project displays at all, which is simpler. This is a fork on cost; I would build it later, not in the first server work."

### Comparators run only in local campaigns leave pairs of kept campaigns that can never be compared, and keep the comparator role `##arg-151`

Discussion 2, round 1, the session. Threads: `thread@backend-protocol@client-side-comparators`.

Key words: "Defeated by: an archived pair that no local run compared together can never be compared, so `goal@campaign-history` is met only in part. It also keeps the whole comparator role in the protocol."

### Sandboxed WebAssembly comparators meet both goals, at the cost of languages, of ported C libraries and of a sandbox to maintain `##arg-152`

Discussion 2, round 1, the session. Threads: `thread@backend-protocol@sandboxed-comparators`.

Key words: "For: it meets both "compares any two" and "comparisons of its own"." / "Cost: "any language" shrinks to languages that compile to WASI. Comparators of field formats that link C libraries (MED, VTK) are hard to port. The sandbox becomes a security surface that you would maintain alone." / "Proposed state: parked, with its re-entry as a cause."

### An upload interface documented for any tool would be a second product with a public interface `##arg-153`

Discussion 2, round 1, the session. Threads: `thread@backend-protocol@ingest-sources`.

Key words: "**(ii)** Any tool can upload, through a documented API. The server then becomes usable without the ventus runner. That would be a second product with its own goal, and its upload format becomes a public interface." / "My default is (i), since the goals describe the runner and the record as one product."

### The hosted instance is no goal of the software, whose running is undecided; the software is built with that capability in mind `##arg-154`

Discussion 2, round 2, the owner. Threads: `thread@backend-protocol@hosted-instance`, `thread@backend-protocol@server-tenancy`.

Key words, attributed: the owner agreed that a hosted instance is no goal of the software itself, reported that whether the owner runs one is still undecided and that others could run one, wanted the project built with this capability in mind, which is the tenancy thread, and judged that it might need to enter the goals.

### Only the ventus runner uploads, started by CI or by hand with tokens; no upload API is documented `##arg-155`

Discussion 2, round 2, the owner. Threads: `thread@backend-protocol@ingest-sources`.

Key words, attributed: the owner meant that the ventus runner uploads, CI or other means starting it with tokens given as secrets or otherwise, as the intended use; no API for the upload itself is documented, and if one exists nothing prevents someone from using it, outside the intended and documented use.

### WebAssembly reduces the security surface of a project's comparators, which stay parked `##arg-156`

Discussion 2, round 2, the owner. Threads: `thread@backend-protocol@sandboxed-comparators`.

Key words, attributed: the owner agreed to park the thread, said it was the second shape the owner had in mind, judged too large a surface to maintain alone, found the WebAssembly refinement probably to reduce that surface significantly, and recalled, without being sure, having built MED for WebAssembly.

### The main point is to drop the comparator backend, reverse what was built of it and revise this milestone first `##arg-157`

Discussion 2, round 2, the owner. Threads: `thread@backend-protocol@builtin-comparators-only`, `thread@backend-protocol@early-archive-server`.

Key words, attributed: the owner started the discussion to revise the milestone in progress and record refined goals, not to design the server; its main point is that the plan for a custom comparator backend is dropped, its built part reversed and the milestone revised before the roadmap goes on; for the server, the owner offered a survey and a spec implemented later, or a `todo` issue with the survey still open, and asked whether an early archive server is useful. The owner also agreed that client-side comparators are no good solution.

### An archive server before a local runner is not useful: what it stores is not designed, a spec now would be written again, and the useful part is leads `##arg-158`

Discussion 2, round 2, the session. Threads: `thread@backend-protocol@early-archive-server`.

Key words: "1. **What it stores is not designed yet.**" / "vnv-pipeline refused an early archive server for this reason. It would "have to be an application with state before the shape of a campaign's data has settled" (design.md:77-80 on `next`)." / "2. **A spec written now would be rewritten.**" / "3. **What is useful now is cheap.** It is the constraints that a future server puts on the earlier items, written as leads in their issues"

### The built-in comparators are a library both the runner and a server can link `##arg-159`

Discussion 2, round 2, the session. Threads: `thread@backend-protocol@early-archive-server`, `thread@backend-protocol@comparators-in-core`.

Key words: "**The checks item:** the built-in comparators are a library that both the runner and a server can link, not code inside the runner binary. A comparison is deterministic given the comparator, its version and the options."

### The backend's name and version stay needed, on the project backend's version `##arg-160`

Discussion 2, round 2, the session. Threads: `thread@backend-protocol@builtin-comparators-only`, `thread@backend-protocol@version-exchange`.

Key words: "**`design@protocol@backend-name-and-version`.** It derives the need for the backend's name and version from the comparator's version. The head survives on another ground: the project backend's version is part of how a verdict was reached. But its argument has to be rewritten."

### Displays shipped as data serve a project's own charts, at the cost of an interface, an embedded renderer and refused remote data `##arg-161`

Discussion 2, round 2, the session, answering the owner's question. Threads: `thread@backend-protocol@declarative-displays`.

Key words: "**What it serves:** a project shows data in a chart of its own, with no new code in ventus." / "The specification format becomes an interface that projects consume." / "The renderer has to be embedded in every report so that it opens offline (`goal@durable-record`)." / "Vega can fetch remote data, so the renderer has to be configured to refuse that." / "It only displays. It never compares and never produces a verdict."

### With two roles left, the argument for several roles in one program is gone `##arg-162`

Discussion 2, round 2, the session. Threads: `thread@backend-protocol@roles-per-program`.

Key words: "Its whole argument is that a project ships comparators, so one program holds `project` and `comparator` together. With only `project` and `executor` left, that argument is gone. Should one program still hold several roles?" / "do you know of a case where one program would be both a project backend and an executor backend? Without one, I will argue for one role per program, the simpler shape."

### Displays shipped as data are useful, and parked until much later `##arg-163`

Discussion 2, round 3, the owner. Threads: `thread@backend-protocol@declarative-displays`.

Key words, attributed: the owner found the thread useful, and asked to keep it parked until much later, not as a priority, unless the session judged it important for early designs.

### The project role and the executor role seem fairly orthogonal, so one program has little reason to hold both `##arg-164`

Discussion 2, round 3, the owner. Threads: `thread@backend-protocol@roles-per-program`.

Key words, attributed: the owner saw little reason to bundle both roles into the same program, finding them fairly orthogonal.

### The server item goes right after item 7 of the roadmap, and the goal drafting and the plan go on `##arg-165`

Discussion 2, round 3, the owner. Threads: `thread@backend-protocol@early-archive-server`, `thread@backend-protocol@server-tenancy`.

Key words, attributed: the owner agreed on the roadmap position after item 7, and on the session's goal drafting and overall plan.

### The exclusion of a project's comparators is a design head: its argument covers the local case too `##arg-166`

Discussion 2, round 3, the session, putting point A of the goal drafts to the owner. Threads: `thread@backend-protocol@builtin-comparators-only`.

Key words: "**A design head (my default):** it is argued from "compares any two" in `goal@campaign-history`, plus the security cost. Reopening WASM is then an ordinary design reopening." / "My recommendation is the design head. Its argument covers the local case too: a comparator that only local runs have breaks "compares any two" as soon as the server holds those campaigns. That is the argument that ruled out #client-side-comparators."

### A design head, and artifacts are data of fixed kinds that ventus knows, a subset of a project's outputs `##arg-167`

Discussion 2, round 4, the owner. Threads: `thread@backend-protocol@builtin-comparators-only`.

Key words, attributed: the owner agreed on a design head for point A, approving the session's default, G1 of the goal review, and on point B took the reading that a project says which results it produces and its backend converts them; the owner described artifacts as data of fixed kinds that ventus knows, which a project and its backend produce and declare so that ventus compares them and sends them to the shared service when asked, a subset of a project's results.

### ventus's comparators are a library, and a comparison a task that spawns ventus; a comparator role held only by built-ins would contradict `design@ventus@builtin-through-protocol` `##arg-168`

Discussion 2, round 9, the session. Threads: `thread@backend-protocol@comparators-in-core`.

Key words: "**#comparators-in-core (new):** ventus's built-in comparators become a library of ventus that both the runner and a future service link. A comparison still runs as a task: ventus spawns itself in a comparison mode, with no backend and no protocol role involved." / "Its rival is keeping a comparator role that only ventus's own built-ins may hold. That rival contradicts `design@ventus@builtin-through-protocol`, which says the protocol offers ventus's built-ins nothing it does not offer an external backend."

### One role per process, so one binary may serve either role by its arguments `##arg-169`

Discussion 2, round 9, the session. Threads: `thread@backend-protocol@roles-per-program`.

Key words: "**#roles-per-program, made precise:** each backend *process* holds exactly one role. One binary may still serve either role, chosen by its arguments, as ventus's own built-ins already do when ventus spawns itself." / "The reply to `initialize` then carries one `role` instead of a `roles` list."

### Changing `roles` to `role` moves the protocol version `##arg-170`

Discussion 2, round 9, the session, from the record search. Threads: `thread@backend-protocol@roles-per-program`, `thread@backend-protocol@version-exchange`.

Key words: "**Changing `roles` to `role` changes the shape of a message.** `design@protocol@version-exchange` requires `PROTOCOL_VERSION` to move in the same change. The draft missed this, so slice 3 now moves the version with that change." Its "slice 3" is the role-messages slice, numbered before `thread@backend-protocol@role-removal-slice`.

### One role per process is not one program per role, which stays rejected on the single binary of the built-ins `##arg-171`

Discussion 2, round 9, the session, from the record search. Threads: `thread@backend-protocol@roles-per-program`.

Key words: "What we chose is *one role per process*: one binary may still serve either role, chosen by its arguments. That is not "one program per role". So the rejected entry stays, with a new reason. A strict one program per role would split ventus's own built-ins, which ship in the single `ventus` binary (`design@ventus@builtin-through-protocol`). The reversed head, "several roles per process", becomes the losing alternative."
Its premise that the built-ins ship in one binary is the milestone document's decided design,
"Built-ins through the protocol", which `design@ventus@builtin-through-protocol` does not state: the
reason slice 3's harvest writes into the rejected entry rests instead on the argument of the
milestone document's "One role per process", that one program per role is a constraint no check
needs, of which the built-ins are one instance.

### The backend's name and version stand on the project backend's declarations and "with which options" `##arg-172`

Discussion 2, round 9, the session, from the record search. Threads: `thread@backend-protocol@builtin-comparators-only`, `thread@backend-protocol@version-exchange`.

Key words: "**`design@protocol@backend-name-and-version` loses its only argument**, the comparator's version. The head itself stands on a new argument. The project backend declares each artifact's kind, comparator and options, and `goal@traceable-verdicts` asks for "which options", so reproducing a check needs that backend's name and version. The executor backend keeps the same reply shape for uniformity, and its version is recorded with the run."

### The built-ins' rule stands; its argument keeps upstreaming a backend and the protocol exercised from the first campaign `##arg-173`

Discussion 2, round 9, the session, from the record search. Threads: `thread@backend-protocol@comparators-in-core`, `thread@backend-protocol@builtin-comparators-only`, `thread@backend-protocol@builtin-through-protocol`.

Key words: "**`design@ventus@builtin-through-protocol` keeps its rule, but its argument is rewritten.** Your argument about upstreaming kinds loses its subject. Upstreaming a project's Rust *backend*, a Slurm executor for example, still holds. So does the argument that ventus's own backends exercise the protocol from the first campaign. "A built-in comparator" leaves its examples."

### An intermediate slice before the role messages carries the revision `##arg-174`

Discussion 2, round 11, the owner, after the convergence word. Threads: `thread@backend-protocol@role-removal-slice`.

Key words, attributed: the owner asked whether the revision should rather add an intermediate slice before slice 3, the role-messages slice as then numbered.

### A slice of its own keeps the design homes and this document in step, lets each slice fail alone, and costs one more branch `##arg-175`

Discussion 2, round 11, the session. Threads: `thread@backend-protocol@role-removal-slice`.

Key words: "**It keeps the design record and the plan in step.** The design record still states the comparator role today, in the head of `thread@backend-protocol@backend-roles` (reversed by `design@protocol@one-role-per-backend-process`) and `comparator-backend-term`. Folded into slice 3, that record would only be corrected at slice 3's harvest. Slice 3 is the largest slice, so the record and the plan would disagree for all of it. A small slice first corrects the record early." / "**Each slice can fail on its own.** The new slice fails only on the shape of the reply to `initialize`: one `role`, no `Comparator`, and `PROTOCOL_VERSION` moved. The role-messages slice fails only on its messages and the generated reference." / "**The cost is small:** one more branch and review, over about five code files." Its "slice 3" is the role-messages slice, numbered before this thread; the code files it touches are counted in `spec@backend-protocol@one-role-per-process`.
