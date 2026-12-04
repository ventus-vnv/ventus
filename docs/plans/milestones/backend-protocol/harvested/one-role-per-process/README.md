# Slice 3 of the backend protocol: one role per process

The spec of slice 3 of `milestone@plans@backend-protocol`. Read the milestone document whole
before this spec, as `skill@knowledge-architect-planning@working-a-slice` says. The threads,
arguments and decided design it cites are items and sections of the milestone document. This spec
is harvested when its slice lands: its directory moves under the milestone's harvested/
directory, frozen there, and leaves with the milestone.

The slice was added by the second design discussion of the milestone, on the owner's question of
discussion 2, round 11, which the session adopted on its argument and the owner confirmed by name
after the review of the revision (`thread@backend-protocol@role-removal-slice`): it lands the removal of the
comparator role and the change to one role per process, in the code and in the design homes,
before slice 4 drafts the role messages.

## Builds

The change of the reply to `initialize` that `thread@backend-protocol@roles-per-program` and
`thread@backend-protocol@builtin-comparators-only` decide, in the protocol crate, and the design
heads that state it. Each site below was read in the tree on the commit "Carry the ruled goals into
the issue entries, and delete the goal review's record".

- **`Role` loses its variant `Comparator`**, in `path@protocol@src/initialize.rs`: it keeps
  `Project` and `Executor`, each written as its lowercase name. Its doc comment and the doc comments
  of its variants say what each role adapts, a project or computing resources, as
  `design@ventus@backend-term` says.
- **`InitializeResult` carries `role: Role`**, one value, in place of `roles: Vec<Role>`, in the same
  file; the doc comment of the field `role`, which replaces that of `roles`, "One program may hold
  several", says that a backend process holds exactly one role, and that one program may serve
  either role, one per process. Its JSON member is `role`, written as the role's lowercase name,
  such as `"role": "project"`. A reply that carries no member `role` does not decode, so a reply of
  the earlier shape, `roles` alone, is refused as an invalid reply.
- **`PROTOCOL_VERSION` moves**, in `path@protocol@src/lib.rs`, from "0.1" to a string the slice
  chooses, other than "0.1", and states in its commit, since the change of shape requires it
  (`design@protocol@version-exchange`). No schema exists yet to guard it: the rule is applied by
  hand, as the milestone document's "Version exchange" says until slice 4's guard.
- **The test backend holds one role**, `Project`, in its function `reply`, in
  `path@protocol@src/bin/test-backend.rs`. The modes that run the serving loop, and the modes `checking`,
  `exit-holding-stdin` and `late-answer`, all reply through that function, in `initialize`, `checking`,
  `answer_initialize` and `after_initialize`, so the one change covers every mode that answers
  `initialize`; the mode `bad-reply` and the test `invalid_initialize_reply_is_reported` of
  `path@protocol@tests/supervision.rs` already exercise `InvalidReply` beside the route through
  `sh_backend` that claim 2 takes.
- **The tests follow**, with no test kept for the earlier shape (`instructions@no-compatibility`):
  - in `path@protocol@tests/serve.rs`: the in-process `TestBackend` replies with the one role that
    a field of it holds, which each test sets: it loses `#[derive(Default)]` for a constructor that
    takes the role, since giving `Role` a `Default` would add a trait implementation to a type of
    the crate's interface that only this test would use. `TestBackend::default()` is built at ten
    sites today, one of them the helper `answers`, through which most tests reach the backend, so
    the role is set there for those tests; the function `init_reply`, which takes no role and which
    the file calls 32 times as the expected reply, expects `"role"`; the test `each_role_is_written_as_its_lowercase_name`
    and the comment above it, which cites the former head of `protocol` on backend roles (reversed by `design@protocol@one-role-per-backend-process`), are rewritten for the two
    roles and the one value, and the comment cites the head this slice's harvest writes; the
    constant `INIT` and every other request line whose member `protocol` writes the version "0.1"
    as a literal write the new version, or build it from `PROTOCOL_VERSION`; the two lines whose
    params are no object, `"0.1"` in the test of params of the wrong type and `["0.1"]` in the test
    of params given by position, carry no member `protocol` and are refused before any version is
    compared (`design@protocol@initialize-refusal-order`), so they stay as they are; the test
    `row_8_version_must_equal_exactly` builds its near misses of the version, written by hand for
    "0.1" today, from `PROTOCOL_VERSION`, so that it still tests exact equality with the current
    version;
  - in `path@protocol@tests/supervision.rs`: the test
    `started_backend_is_handshaken_in_its_working_directory` asserts the one role of the test
    backend; the function `sh_backend` takes as a parameter the reply line it writes, the
    parameter its doc comment already calls `reply`, and its existing caller passes a valid reply
    carrying `"role":"project"`. `sh_backend` is `#[cfg(unix)]`, so the tests of claim 2 run on
    Unix only; what they test, the decoding of the reply, has no part that depends on the
    platform.
- **The issue entry `issue@protocol@initialize-result-members`**, whose "What" names the four
  members of `InitializeResult` as `name`, `version`, `roles` and `capabilities`, names `role` in
  place of `roles`, in the change that renames the member; the question it records stays open, and
  this slice relies on no answer to it, since a reply carrying `role` and an extra member `roles`
  decodes today.
- **The example of `path@protocol@README.md`** builds its `InitializeResult` with `role:
  Role::Project`, and its comment "answer the methods of the roles the backend holds here" names
  the one role of the process.

Beyond these sites, only `path@protocol@src/lib.rs` names `Role`, which it re-exports unchanged:
`path@protocol@src/serve.rs` and `path@protocol@src/supervision.rs` pass the reply through as a
whole. No message of a role exists
yet; slice 4 drafts them.

## Claims

1. **The reply to `initialize` carries one role, written as its lowercase name.** Test: in
   `path@protocol@tests/serve.rs`, `TestBackend` set to each of the two roles answers `initialize` with
   `"role": "project"` or `"role": "executor"`, and with no member `roles`. Shown to fail: mutate
   the serialised name of the field back to `roles`, or the case of a variant; the test fails.
2. **A reply of the earlier shape is refused.** Test: in `path@protocol@tests/supervision.rs`, a
   backend written in `sh`, through `sh_backend`, whose reply carries `"roles": ["project"]` alone
   and no member `role`, fails to start with `SupervisionErrorKind::InvalidReply`; so does one whose `role` is
   `"comparator"`. Shown to fail: mutate the field to accept a missing role with a default, or add a
   variant back under the name `comparator`; the test passes the start and fails.
3. **The protocol version moved.** Test: in `path@protocol@tests/serve.rs`, an `initialize` that
   carries "0.1" is refused with -32001, its data carrying the new `PROTOCOL_VERSION` as `supported`
   and "0.1" as `requested`. Shown to fail: leave `PROTOCOL_VERSION` at "0.1"; the request is
   accepted and the test fails.
4. **The supervision passes the one role to its caller.** Test: in
   `path@protocol@tests/supervision.rs`, `started_backend_is_handshaken_in_its_working_directory`
   asserts that the reply holds the role `Project`. Shown to fail: mutate the test backend's role to
   `Executor`; the test fails. That mutation changes the fixture, not the logic: the review before
   the merge took `reply_of_each_role_is_read_by_its_lowercase_name` for this claim too, whose
   recorded mutation of the logic, `#[serde(rename(deserialize = "EXECUTOR"))]` on `Executor`, it
   catches.
5. **No text of the crate states the comparator role or several roles per process.** Tested by
   reading the crate's sources, tests, `path@protocol@README.md`, `path@protocol@CLAUDE.md` and its
   design and `rejected` homes after the harvest, at the slice's review; a search for "comparator",
   "roles" and "several" is a lead only, which misses a phrase split over a line break.

## Audit subjects

- the former head of `protocol` on backend roles (reversed by `design@protocol@one-role-per-backend-process`), `design@protocol@version-exchange`,
  `design@protocol@backend-name-and-version`, `one-program-per-role`, and the root heads `design@ventus@backend-term`,
  `comparator-backend-term`, `design@ventus@artifact-term`,
  `design@ventus@builtin-through-protocol` and `rejected@ventus@adaptation-term`: the milestone
  document's "What is already decided" says what this slice's harvest does to each.
- The milestone document's "Decided design", subsections "One role per process", "No comparator a
  project brings" and "Built-in comparisons", and the threads they cite.
- The doc comment of the field `roles` of `InitializeResult`, "One program may hold several", and
  that of the variant `Comparator` of `Role`, in `path@protocol@src/initialize.rs`;
  `path@protocol@src/lib.rs`, which re-exports `Role`.
- `issue@ventus@testing-architecture`, whose shared mock backend and fixtures the test backend's one
  role bears on.
- The three grounding files that name "a comparator backend" in the survey's implications,
  `path@ventus@docs/grounding/bsp.md`, `path@ventus@docs/grounding/lsp.md` and
  `path@ventus@docs/grounding/drmaa2.md`: the milestone document judges them unchanged, since a
  grounding file is rewritten only by a later survey of its project (`instructions@knowledge-rows`).

## Fails alone on

- The shape of the reply to `initialize`: a reply that carries a list of roles and no member
  `role`, or a role `comparator`, accepted by the supervision, or a reply of one role refused.
- A request carrying "0.1" accepted once the slice has landed.

## Premises that expire

- No message of a role exists while this slice lands, so the one role of a process bears only on
  the reply to `initialize`. Slice 4 adds the messages, each served by the backend process that holds
  its role. The guard: slice 4's reference document states which role serves each message, and
  its claim 1 tests each message's JSON against that document.
- The version this slice chooses is moved again by slice 4, whose messages change the shape again,
  under the guard that slice 4 lands.

## What is already decided

The decisions this slice's harvest reverses or rewrites, and every text that references each, are
in the milestone document's "What is already decided", its table "What the second discussion
reverses or rewrites": the former head of `protocol` on backend roles (reversed by `design@protocol@one-role-per-backend-process`), `comparator-backend-term`,
`design@ventus@backend-term`, `design@ventus@artifact-term`,
`design@protocol@backend-name-and-version`, `design@ventus@builtin-through-protocol`,
`one-program-per-role` and `rejected@ventus@adaptation-term`. The heads this
slice's harvest touches without reversing or rewriting them: none, by the search that the milestone
document's same section names. `design@protocol@version-exchange` is respected, not touched.

## Implementation sequence

1. **The reply of one role.** The changes of "Builds" to `Role`, `InitializeResult`,
   `PROTOCOL_VERSION`, the test backend, the two test files and the README's example, with the
   tests of claims 1 to 4. They land in one commit, since the crate's tests do not compile against
   the new type until each site follows it. Fails alone on: claims 1 to 4.
2. **The harvest.** The design homes, and the texts the milestone document's table lists, per the
   section "Harvest", read whole against claim 5. The citations of
   `thread@backend-protocol@builtin-comparators-only` and `thread@backend-protocol@roles-per-program`
   in issue entries stay until the milestone document leaves, whose harvest row re-points each to
   the head it names. Fails alone on: claim 5.

## Order rationale

- Step 1 before step 2: the harvest records the built intent, so it is written once the code it
  states exists (`skill@knowledge-architect-decision-recording@when-recording-happens`).

## Harvest

At this slice's landing, under `skill@knowledge-architect-decision-recording`, its reversal check
first:

- **In the design home of `protocol`**, `register@protocol@design`: the former head of `protocol` on backend roles (reversed by `design@protocol@one-role-per-backend-process`)
  is reversed by two heads for `thread@backend-protocol@roles-per-program`, since its two statements
  lose to different nearest rivals, and the thread's name speaks of programs where the first
  decision is per process. The first, under the slug `design@protocol@one-role-per-backend-process`
  (`#roles-per-program → one-role-per-backend-process`), states that a backend process declares
  exactly one role, `project` or `executor`, as the value `role` of its reply to `initialize`; its
  rival is several roles per process, whose one argument left with the comparator role
  (`argument@backend-protocol@arg-162`), with the owner's report that the two remaining roles seem
  fairly orthogonal as a premise (`argument@backend-protocol@arg-164`). The second, under the slug
  `design@protocol@program-may-serve-either-role` (`#roles-per-program → program-may-serve-either-role`), states
  that one program may serve either role, chosen by its argv, one role per process; its rival is one
  program per role, a constraint no check needs, since the protocol sees processes, not programs,
  of which ventus's own built-ins are one instance (`argument@backend-protocol@arg-171`). Both
  arguments are the milestone document's "One role per process". `design@protocol@backend-name-and-version` keeps its
  rule, and its argument is rewritten on the project backend's declarations
  (`argument@backend-protocol@arg-172`).
- **In the `rejected` home of `protocol`**, `register@protocol@rejected`: under D2 of the milestone
  document, which the owner ruled for the default, `one-program-per-role`
  leaves, since under one role per process it meets no recording test, and the head
  `design@protocol@program-may-serve-either-role` names it as its rival in its body.
  "Several roles per process", the reversed decision, is written as an entry if a test of
  `skill@knowledge-architect-decision-recording@losing-alternatives` admits it, as test 1 does for a
  change to the reply to `initialize`; the head `design@protocol@one-role-per-backend-process` cites it.
- **In the root's design home**, `register@ventus@design`: a head for
  `thread@backend-protocol@builtin-comparators-only`, under the thread's slug: kinds of artifacts
  and their comparators belong to ventus, and a project brings none; its argument is the milestone
  document's "No comparator a project brings", with the owner's concern over the security of a
  project's code run on a shared service as a premise attributed to the owner with its hedges, and,
  over the parked `thread@backend-protocol@sandboxed-comparators`, the session's ranking in the weak
  form that section gives. That the exclusion is a design decision and not a goal, the session's
  default G1 of the goal review, which the owner approved, is no ground of the head: the harvest's
  commit message records it, citing the commit "Record the goal review of the shared service, with
  the goals the owner ruled", which kept G1. Its rivals, `thread@backend-protocol@client-side-comparators` and the reversed
  `thread@backend-protocol@comparator-role`, go to `register@ventus@rejected` where a recording
  test admits them; `thread@backend-protocol@sandboxed-comparators` is parked, and its re-entry is
  named in the head. `comparator-backend-term` is removed. `design@ventus@backend-term`
  already says that a backend adapts ventus to a project or to computing resources, since the
  commit "Repair the findings of the review before the merge of the shared service's goals"
  corrected its quotation of the goals' head; this harvest brings its argument to the bullet on
  attributions below. `design@ventus@artifact-term` is rewritten: the kind and the
  comparator of an artifact are ones ventus provides; that an artifact of the `verdict` kind is
  declared like any other waits for that kind's head, at the milestone's last landing, since this
  slice builds no such kind. `design@ventus@builtin-through-protocol` keeps
  its rule; "a built-in comparator" leaves its examples, and its argument is rewritten as the
  milestone document's "Built-ins through the protocol" states it
  (`argument@backend-protocol@arg-173`).
- **In the root's `rejected` home**: `rejected@ventus@adaptation-term` already reads "to a project
  or to computing resources", corrected by the same commit; its reason stands, and this harvest
  changes nothing of it.
- **Every text that the milestone document's table lists** beside each decision is updated or
  judged as that table says, and the commit names each.
- **Each head this harvest writes or rewrites** states its argument on its merits and names no one as
  the source of an argument or of an approval (`primer@design-heads`): what the milestone document
  attributes to the owner as an argument, such as the owner's argument on upstreaming in "Built-ins
  through the protocol", the owner's argument that dropping the comparator backend removes a large
  part of the protocol (`argument@backend-protocol@arg-145`), and "On the owner's argument" in
  `design@ventus@backend-term` and `design@ventus@artifact-term`, is stated as an argument; the
  owner's reports and a ranking at a fork keep their attribution.
- **The premortem's causes P1 and P2**, which stress `thread@backend-protocol@builtin-comparators-only`,
  are judged as `skill@knowledge-architect-decision-recording@ruled-tripwires` says, against its
  head; P1 arrives as a request, so it fails the first condition.
- **No tripwire** guards a reversed decision: `cargo klarch tripwires --guarding` returns no entry
  for any of them, so none is deleted.
