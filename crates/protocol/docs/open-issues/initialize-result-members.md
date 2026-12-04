---
kind: question
---
# No head says whether a member of the reply to initialize beyond those its type declares is judged

## Summary

The supervision ignores a member of the result of `initialize` that `InitializeResult` does not
declare, by serde's default, and no design head of `protocol` states that rule or its rival.

## Details

### What

The supervision decodes the result of a backend's reply to `initialize` into `InitializeResult`
(`path@protocol@src/initialize.rs`) with `serde_json::from_value`, in the function `handshake` of
`path@protocol@src/supervision.rs`; a failure to decode is `SupervisionErrorKind::InvalidReply`. The
type carries no `#[serde(deny_unknown_fields)]`: a search for `deny_unknown` in
`path@protocol@src/` returns nothing. So a member of the result beyond those the type declares is
read as if it were absent, and a misspelled optional member is not reported.

Two heads state neighbouring rules, and neither names the members of a result:

- `design@protocol@unknown-members-not-judged` covers the envelope of a request and the params of
  `initialize`, which a backend reads. Its argument is a fork's choice: the rival's cost is that
  every backend, in every language, checks the members of each message it reads. ventus reading a
  reply is not that case.
- `design@protocol@response-members-not-judged` covers the envelope of a response and its error
  object, which ventus reads. Its argument is that a backend whose JSON library or framework adds a
  member to its responses would be stopped at each answer under the rival.

The question: does the argument of `design@protocol@response-members-not-judged` cover the members
of a result, so that the head is widened to name them; or does the result of `initialize`, and of
each role message slice 4 of `milestone@plans@backend-protocol` drafts, need a rule of its own,
argued against its rival, refusing such a member as an invalid reply?

Found by the review of that milestone's revision after its second design discussion: slice 3 had
cited `design@protocol@unknown-members-not-judged` for a member `roles` beside a valid `role`, which
that head does not cover; slice 3 no longer relies on it.

### Why it matters

The behaviour is part of the interface a backend author consumes, and it stands on no recorded
decision: a later change, such as adding `deny_unknown_fields` to a type of a result, would change
it with no argument to weigh. Slice 4 adds members to the reply of `initialize`, the option
declarations and the executor capacities, where a misspelled member would be ignored under the
present behaviour. It bears on `goal@easy-adaptation`, from which
`design@protocol@response-members-not-judged` derives its rule.

### What would close it

The derivation: read the argument of `design@protocol@response-members-not-judged` against a member
of a result, and record the answer under `skill@knowledge-architect-decision-recording`, either as
a widening of that head that names the members of a result, or as a head of its own with its rival.
Slice 4's design audit reads this entry, among its audit subjects.
