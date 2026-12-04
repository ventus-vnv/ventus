# Slice 3 of the backend protocol: one role per process

The spec of slice 3 of `milestone@plans@backend-protocol`. Read the milestone document whole
before this spec, as `skill@knowledge-architect-planning@working-a-slice` says. The threads,
arguments and decided design it cites are items and sections of the milestone document. This spec
is harvested when its slice lands: its directory moves under the milestone's harvested/
directory, frozen there, and leaves with the milestone.

The slice was added by the second design discussion of the milestone, on the owner's proposal of
discussion 2, round 11 (`thread@backend-protocol@role-removal-slice`): it lands the removal of the
comparator role and the change to one role per process, in the code and in the design homes,
before slice 4 drafts the role messages.

## Builds

The change of the reply to `initialize` that `thread@backend-protocol@roles-per-program` and
`thread@backend-protocol@builtin-comparators-only` decide, in the protocol crate, and the design
heads that state it. Each site below was read in the tree on the commit "Carry the ruled goals into
the issue entries, and delete the goal review's record".

- **`Role` loses its variant `Comparator`**, in `path@protocol@src/initialize.rs`: it keeps
  `Project` and `Executor`, each written as its lowercase name. Its doc comment and the doc comments
  of its variants say what each role adapts, as `design@ventus@backend-term` will after this slice's
  harvest.
- **`InitializeResult` carries `role: Role`**, one value, in place of `roles: Vec<Role>`, in the same
  file; its doc comment says that a backend process holds exactly one role, and that one program may
  serve either role, one per process. Its JSON member is `role`, written as the role's lowercase
  name, such as `"role": "project"`. A reply that carries no member `role` does not decode, so a
  reply of the earlier shape, `roles` alone, is refused as an invalid reply; a member `roles` beside
  a valid `role` is not judged (`design@protocol@unknown-members-not-judged`).
- **`PROTOCOL_VERSION` moves**, in `path@protocol@src/lib.rs`, from "0.1" to a string the slice
  chooses, other than "0.1", and states in its commit, since the change of shape requires it
  (`design@protocol@version-exchange`). No schema exists yet to guard it: the rule is applied by
  hand, as the milestone document's "Version exchange" says until slice 4's guard.
- **The test backend holds one role**, `Project`, in its function `reply`, in
  `path@protocol@src/bin/test-backend.rs`.
- **The tests follow**, with no test kept for the earlier shape (`instructions@no-compatibility`):
  - in `path@protocol@tests/serve.rs`: the in-process `TestBackend` replies with one role; the
    function `init_reply` expects `"role"`; the test `each_role_is_written_as_its_lowercase_name`
    and the comment above it, which cites `design@protocol@backend-roles`, are rewritten for the two
    roles and the one value, and the comment cites the head this slice's harvest writes; the
    constant `INIT` and every other request line that writes the version "0.1" as a literal write
    the new version, or build it from `PROTOCOL_VERSION`;
  - in `path@protocol@tests/supervision.rs`: the test
    `started_backend_is_handshaken_in_its_working_directory` asserts the one role of the test
    backend; the function `sh_backend` writes a reply with a member `role`.
- **The example of `path@protocol@README.md`** builds its `InitializeResult` with `role:
  Role::Project`.

Nothing else of the crate names a role: `path@protocol@src/serve.rs` and
`path@protocol@src/supervision.rs` pass the reply through as a whole. No message of a role exists
yet; slice 4 drafts them.

## Claims

1. **The reply to `initialize` carries one role, written as its lowercase name.** Test: in
   `path@protocol@tests/serve.rs`, a backend's reply with each of the two roles is answered with
   `"role": "project"` or `"role": "executor"`, and with no member `roles`. Shown to fail: mutate
   the serialised name of the field back to `roles`, or the case of a variant; the test fails.
2. **A reply of the earlier shape is refused.** Test: in `path@protocol@tests/supervision.rs`, a
   backend written in `sh`, through `sh_backend`, whose reply carries `"roles": ["project"]` and no
   `role`, fails to start with `SupervisionErrorKind::InvalidReply`; so does one whose `role` is
   `"comparator"`. Shown to fail: mutate the field to accept a missing role with a default, or add a
   variant back under the name `comparator`; the test passes the start and fails.
3. **The protocol version moved.** Test: in `path@protocol@tests/serve.rs`, an `initialize` that
   carries "0.1" is refused with -32001, its data carrying the new `PROTOCOL_VERSION` as `supported`
   and "0.1" as `requested`. Shown to fail: leave `PROTOCOL_VERSION` at "0.1"; the request is
   accepted and the test fails.
4. **The supervision passes the one role to its caller.** Test: in
   `path@protocol@tests/supervision.rs`, `started_backend_is_handshaken_in_its_working_directory`
   asserts that the reply holds the role `Project`. Shown to fail: mutate the test backend's role to
   `Executor`; the test fails.
5. **No text of the crate states the comparator role or several roles per process.** Tested by
   reading the crate's sources, tests, `path@protocol@README.md`, `path@protocol@CLAUDE.md` and its
   design and `rejected` homes after the harvest, at the slice's review; a search for "comparator",
   "roles" and "several" is a lead only, which misses a phrase split over a line break.

## Audit subjects

- `design@protocol@backend-roles`, `design@protocol@version-exchange`,
  `design@protocol@backend-name-and-version`, `design@protocol@unknown-members-not-judged`,
  `rejected@protocol@one-program-per-role`, and the root heads `design@ventus@backend-term`,
  `design@ventus@comparator-backend-term`, `design@ventus@artifact-term`,
  `design@ventus@builtin-through-protocol` and `rejected@ventus@adaptation-term`: the milestone
  document's "What is already decided" says what this slice's harvest does to each.
- The milestone document's "Decided design", subsections "One role per process", "No comparator a
  project brings" and "Built-in comparisons", and the threads they cite.
- The doc comments of `Role` and of `InitializeResult`, which say "One program may hold several";
  `path@protocol@src/lib.rs`, which re-exports `Role`.
- `issue@ventus@testing-architecture`, whose shared mock backend and fixtures the test backend's one
  role bears on.
- The three grounding files that name "a comparator backend" in the survey's implications,
  `path@ventus@docs/grounding/bsp.md`, `path@ventus@docs/grounding/lsp.md` and
  `path@ventus@docs/grounding/drmaa2.md`: the milestone document judges them unchanged, since a
  grounding file is rewritten only by a later survey of its project (`instructions@knowledge-rows`).

## Fails alone on

- The shape of the reply to `initialize`: a reply that carries a list of roles, or a role
  `comparator`, accepted by the supervision, or a reply of one role refused.
- A request carrying "0.1" accepted once the slice has landed.

## Premises that expire

- No message of a role exists while this slice lands, so the one role of a process bears only on
  the reply to `initialize`. Slice 4 adds the messages, each served by the backend process that holds
  its role; its claims and its reference document state which role serves which message.
- The version this slice chooses is moved again by slice 4, whose messages change the shape again,
  under the guard that slice 4 lands.

## What is already decided

The decisions this slice's harvest reverses or rewrites, and every text that references each, are
in the milestone document's "What is already decided", its table "What the second discussion
reverses or rewrites": `design@protocol@backend-roles`, `design@ventus@comparator-backend-term`,
`design@ventus@backend-term`, `design@ventus@artifact-term`,
`design@protocol@backend-name-and-version`, `design@ventus@builtin-through-protocol`,
`rejected@protocol@one-program-per-role` and `rejected@ventus@adaptation-term`. The heads this
slice's harvest touches without reversing or rewriting them: none, by the search that the milestone
document's same section names. `design@protocol@version-exchange` is respected, not touched.

## Implementation sequence

1. **The reply of one role.** The changes of "Builds" to `Role`, `InitializeResult`,
   `PROTOCOL_VERSION`, the test backend, the two test files and the README's example, with the
   tests of claims 1 to 4. They land in one commit at least, since the crate's tests do not compile
   against the new type until each site follows it. Fails alone on: claims 1 to 4.
2. **The harvest.** The design homes and the issue entries, per the section "Harvest", read whole
   against claim 5.

## Order rationale

- Step 1 before step 2: the harvest records the built intent, so it is written once the code it
  states exists (`skill@knowledge-architect-decision-recording@when-recording-happens`).

## Harvest

At this slice's landing, under `skill@knowledge-architect-decision-recording`, its reversal check
first:

- **In the design home of `protocol`**, `register@protocol@design`: `design@protocol@backend-roles`
  is reversed by a head for `thread@backend-protocol@roles-per-program`, under the slug
  `one-role-per-backend-process`, since the thread's name speaks of programs and the decision is per
  process: `#roles-per-program → one-role-per-backend-process`. The head states that a backend process
  declares exactly one role, `project` or `executor`, as the value `role` of its reply to
  `initialize`, and that one program may serve either role by its argv; its argument is the
  milestone document's "One role per process". `design@protocol@backend-name-and-version` keeps its
  rule, and its argument is rewritten on the project backend's declarations
  (`argument@backend-protocol@arg-172`).
- **In the `rejected` home of `protocol`**, `register@protocol@rejected`:
  `rejected@protocol@one-program-per-role` stays `live`, its reason rewritten: ventus's built-ins
  ship in one binary that serves either role by its argv (`design@ventus@builtin-through-protocol`),
  so one program per role would split it. "Several roles per process", the reversed decision, is
  written as an entry if a test of `skill@knowledge-architect-decision-recording@losing-alternatives`
  admits it, as test 1 does for a change to the reply to `initialize`; the successor head cites both.
- **In the root's design home**, `register@ventus@design`: a head for
  `thread@backend-protocol@builtin-comparators-only`, under the thread's slug: kinds of artifacts
  and their comparators belong to ventus, and a project brings none; its argument is the milestone
  document's "No comparator a project brings", with the owner's report of a security surface as a
  premise attributed to the owner, and the owner's ruling G1 that it is a design decision, not a
  goal. Its rivals, `thread@backend-protocol@client-side-comparators` and the reversed
  `thread@backend-protocol@comparator-role`, go to `register@ventus@rejected` where a recording
  test admits them; `thread@backend-protocol@sandboxed-comparators` is parked, and its re-entry is
  named in the head. `design@ventus@comparator-backend-term` is removed. `design@ventus@backend-term`
  is rewritten: a backend adapts ventus to a project or to computing resources, and "a kind of
  result" leaves both of its sentences. `design@ventus@artifact-term` is rewritten: the kind and the
  comparator of an artifact are ones ventus provides. `design@ventus@builtin-through-protocol` keeps
  its rule; "a built-in comparator" leaves its examples, and its argument is rewritten as the
  milestone document's "Built-ins through the protocol" states it
  (`argument@backend-protocol@arg-173`).
- **In the root's `rejected` home**: `rejected@ventus@adaptation-term` loses "or to a kind of
  result" from its reason, which otherwise stands.
- **Every text that the milestone document's table lists** beside each decision is updated or
  judged as that table says, and the commit names each.
- **The premortem's causes P1 and P2**, which stress `thread@backend-protocol@builtin-comparators-only`,
  are judged as `skill@knowledge-architect-decision-recording@ruled-tripwires` says, against its
  head; P1 arrives as a request, so it fails the first condition.
- **No tripwire** guards a reversed decision: `cargo klarch tripwires --guarding` returns no entry
  for any of them, so none is deleted.
