---
kind: question
---
# The generated schema admits a member of a result that ventus refuses

## Summary

`path@protocol@reference/protocol.schema.json` marks no result type as refusing a member it does
not declare, while ventus refuses such a member (`design@protocol@result-members-refused`). Should
the schema state the refusal?

## Details

### What

A search of the generated schema for `"additionalProperties": false` returns nothing: each of its six
`additionalProperties` is on an open dictionary, a comparator's options, an executor's
capacities, the options of `initialize`, the `resolved` of `project/provenance`, a task's
resources and its env, and gives the schema of the dictionary's values, `true` for a comparator's
options. The
rule is stated only in the prose of `path@protocol@reference/protocol.md`, under "Members beyond
those declared", which the reference generates from `path@protocol@src/reference.rs`. The crate
applies it in `decode_result`, not in the types schemars derives the schema from, which is why the
schema does not show it. The writer of the independent test backend, given both files, noted the
difference; it wrote no undeclared member, so the difference cost it nothing.

### Why it matters

`design@protocol@protocol-source` offers the schema to a backend's author, who can generate types or
a validator from it. Such types or such a validator accept a misspelled optional member of a result,
which ventus then refuses, while the schema's `required` already reports a misspelled required
member as missing, so the author learns of the mistake only from ventus's refusal, which is the
report `design@protocol@result-members-refused` exists to give, later than a check against the
schema could. It bears on `goal@easy-adaptation`.

### What would close it

A reading of what JSON Schema can express here and a decision: either the result types are written
with `additionalProperties: false`, the open dictionaries excepted, which changes the schema and so
moves `PROTOCOL_VERSION` (`design@protocol@version-exchange`); or the head of the protocol's source
states that the schema leaves the rule to the document, with the reason.
