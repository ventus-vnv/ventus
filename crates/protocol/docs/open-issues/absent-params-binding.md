---
kind: question
---
# Whether a backend must read absent params as `{}`, as the crate does, is not settled

## Summary

`design@protocol@absent-params-read-as-empty` states how the crate's `decode_params` reads a request
with no params, and `rejected@protocol@absent-params-refused` says that refusing them "would change
which requests a backend answers". The record does not say whether that rule binds every backend,
and the generated reference does not state it, while its row 13 reads as asking a backend to refuse
absent params.

## Details

### What

The head's body states its rule for `decode_params` only, while its title speaks of "the params of
a message". Row 13 of the table "How a backend answers each line" of
`path@protocol@reference/protocol.md` answers -32602 for "params that are not an object of the
method's type", and absent params are no object. The rule "Params are an object" of the same
document says ventus always sends params as an object, `{}` where a message has none, so the
difference reaches no exchange with ventus. The independent test backend,
`path@ventus@tools/independent-test-backend/`, written from the document alone, refuses absent
params with -32602 on every method but `initialize`, the shape the rejected entry records as not
kept for the crate.

### Why it matters

The root `CLAUDE.md` makes the design heads of `protocol` the home of what a backend's author must
respect, delivered by the reference document (`instructions@knowledge-rows`). If the rule binds
every backend, the reference misstates it to that author; if it binds the crate alone, the head's
title and the rejected entry's reason read wider than the decision. A tool that judges a backend
against the protocol, `issue@ventus@backend-testing-tool`, needs the answer.

### What would close it

A decision on the head's scope, under `skill@knowledge-architect-design`: either the reference
states that absent params are read as `{}`, row 13 says so, and the reference is regenerated; or the
head and the rejected entry are narrowed to the crate, saying that a backend may answer absent
params either way since ventus never sends them.
