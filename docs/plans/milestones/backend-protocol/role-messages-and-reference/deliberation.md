# The deliberation of slice 4 of the backend protocol

The threads of slice 4's design audit, for `spec@backend-protocol@role-messages-and-reference`. The
spec's `README.md` holds the shapes; this file holds their argument.

## Threads

### A member of a result beyond those the protocol declares is refused, as the owner ruled against the default `##result-members`

Proposed by the session at slice 4's design audit, on the question of
`initialize-result-members`, which slice 3's revision review opened for this audit.
State: closed, ruled by the owner on D3 of the milestone document: shape B, a refusal as an error,
over shape A and over a warning, the owner's other option. Recorded in
`design@protocol@result-members-refused`, with shape A as `rejected@protocol@result-members-not-judged`
and the warning as `rejected@protocol@result-members-warned`. The owner argued that ignoring a
member a backend of the same version writes against the protocol leaves a mistake of the backend
unreported, asking for at least a warning and leaning toward an error. The session added that,
since ventus and a backend speak exactly the same protocol version
(`design@protocol@version-exchange`), an undeclared member is never a newer version's legitimate
member, only a mistake, and proposed the error, which the owner approved. A warning's one advantage, letting an author add a member of
its own, is served by standard error and by `warnings`. The cost argued against shape B below falls
to its mechanism: a result is decoded, written back, and compared with its input, so the types keep
one rule and params stay unjudged.

- **Shape A, the default: not judged.** A member of a result, of the reply of `initialize` or of a
  role message, or of an object a result holds, that the protocol does not declare is read as if it
  were absent, as `design@protocol@response-members-not-judged` rules for the envelope of a response
  and `design@protocol@unknown-members-not-judged` for params. The crate's types carry no rule per
  direction: the task description is a member of the result of `project/tasks` and the params of
  `executor/start`, and the dictionary of resources holds members of any name. Its cost: a member a
  backend misspells in a result is read as absent, at its default, and nothing reports it; a
  misspelled `skip_reason` reads a skipped study as one to run, and a misspelled flag `reference`
  reads as unsupported; a misspelled `processes` is no case of it, since the open dictionary of
  resources reads it as a resource of that name, as `{"cores": 2, "procesess": 4}` decodes to the
  other resource `procesess` of 4 beside one process, under either shape; a misspelled member with no
  default, such as `optional` or `warnings` of an artifact, fails to decode, since the member it
  names is then missing.
- **Shape B: refused.** A result holding such a member is an invalid reply, reported with the
  member's name. Its cost: a type read in both directions takes the reader's rule, so either the
  task description refuses a member in the params of `executor/start` that a Rust backend decodes,
  which `design@protocol@unknown-members-not-judged` rules against, and that head is reopened, or
  the crate keeps a type per direction; and serde's `deny_unknown_fields` does not combine with
  `flatten`, which the open dictionary of resources would use, so that type is written by hand.
- The argument of `design@protocol@response-members-not-judged`, a backend whose JSON library adds
  a member to its responses, does not cover the members of a result, which the backend's author
  writes: so the question is not answered by that head, and no goal ranks a misspelling found late
  against the mechanism shape B needs. The session ranks the simpler mechanism first, as the
  default.

## Arguments

None of its own: the thread above carries its argument whole.
