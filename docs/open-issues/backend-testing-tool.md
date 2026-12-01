---
kind: todo
---
# No tool yet lets a project test its backend for ventus

## Summary

Design and ship a tool with which the author of a backend tests it against what ventus expects of it, before a campaign depends on it.

## Details

### What

Projects that adopt ventus write their own backends, which the owner considers fairly hard. The owner would like to try designing and shipping a tool dedicated to testing the backend of a project, since a campaign that goes wrong because of a defect in a backend can be fairly problematic. In the owner's view, this serves the goal that adopting ventus is easy.

The main open design questions:

- which axes it tests: a project backend, an executor backend, and the comparators of a kind of artifact, adapted as the third role of the protocol, as `milestone@plans@backend-protocol` decides (#comparator-role);
- what it checks beyond the messages' form: for an executor backend, for instance, that a killed task stops and that a handle still reaches a task after ventus restarts; for a project backend, that a study's declared artifacts are found after its tasks end;
- how much it shares with the fuzz testing and the mock backend of `issue@ventus@testing-architecture`;
- how it reports a failure to an author who does not know ventus's internals;
- whether it is a command of ventus or a separate program.

It tests backends that consumer projects write; ventus writes none of them (`instructions@consumer-projects`). What it checks follows the protocol and the contracts as they stand, each a first shape that later items may redesign (`instructions@no-compatibility`).

Inputs from the earlier tool, located by `issue@ventus@vnv-pipeline-inventory`: it has no such tool: its backend tests, under `path@elsewhere@tools/vnv-pipeline/tests/backends/`, test its own backends and their shared base, and a search for `conformance` or `contract` under its `tests/` directory returns nothing. Its mock backend, under `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/mock/`, follows the real backend's contracts wherever the core can observe them, and the docstring of its `backend.py` lists those contracts. Premortem item 1 of the split spec, a protocol that lacks a message a real executor needs, names one failure the tool can expose.

It depends on `milestone@plans@backend-protocol` and `issue@ventus@testing-architecture`, and, for each axis it tests, on the item that designs that axis's messages: `issue@ventus@graph-engine-and-local-executor`, `issue@ventus@run-record-and-provenance` and `issue@ventus@checks-and-references`.

### Why it matters

No goal is named after the ease of adoption, which the owner said the tool serves. The owner's words fit `goal@easy-adaptation`, under which anyone can adapt ventus in any language, and `goal@reuse-across-projects`, under which what ventus asks of a project, a backend included, is easy to provide. A defect in a backend can also lead a campaign to a wrong outcome, which the tool lets its author find before a campaign does.

### What would close it

A milestone document that schedules this work. Adding that document closes this entry, per `skill@knowledge-architect-planning@spec-or-milestone`.

### Leads from the design of the backend protocol

- PSI/J's local executor reports exit code 0 for every job it reattached to, since it keeps only a
  process id. Source: `path@ventus@docs/grounding/psij.md`; `milestone@plans@backend-protocol`
  #executor-messages, which requires that any instance read a task's exit status from its handle.
  The tool can check, for an executor backend, that a fresh instance reads back a non-zero exit code
  of a task it did not start, not only that a handle still reaches the task.
- A kill is a request, not a result: PSI/J's `cancel` succeeding means that the request was sent,
  and a scheduler may start a task twice (DRMAA2 `REQUEUED`). Source:
  `path@ventus@docs/grounding/psij.md`, `path@ventus@docs/grounding/drmaa2.md`;
  `milestone@plans@backend-protocol` #executor-messages. A check that a killed task stops reads its
  state until a final one, and meets a task that a scheduler started again.
- MCP requires that a server write nothing to its stdout that is not a protocol message; go-plugin
  redirects a plugin's stdout after its handshake, so that library output cannot corrupt the
  channel. Source: `path@ventus@docs/grounding/mcp.md`, `path@ventus@docs/grounding/go-plugin.md`.
  Premortem cause 5 of `milestone@plans@backend-protocol` is a backend that prints to stdout by
  mistake; the supervision reports it loudly, and the tool can find it before a campaign does.
- Under `milestone@plans@backend-protocol` #one-sided-check every comparator accepts an absent side
  and still writes its display, and declares whether it needs a reference; under
  #artifacts-after-failure `project/artifacts` is asked after a failed task, and each artifact may
  carry "not produced" with its reason. Source: `milestone@plans@backend-protocol` #one-sided-check,
  #artifacts-after-failure. Each is a contract the tool can exercise on a backend: a comparator
  given one side, a project backend asked for its artifacts after its task failed.
- Under `milestone@plans@backend-protocol` #comparator-role two comparators of the same kind and
  name are refused at start, and a project may add a comparator to an existing kind, built-in or
  another backend's. Source: `milestone@plans@backend-protocol` #comparator-role. The tool can
  report such a collision to an author before a campaign starts and refuses it.
- ventus does not judge a member of a response, or of its error object, beyond those the protocol
  declares (`design@protocol@response-members-not-judged`), so a member a backend adds by mistake,
  or misspells beside a well-formed `result` or `error`, reaches its author through no error of
  ventus: the tool is where such a member can be reported. Source: the record search of the decision on the members of a response, at the slice
  #backend-supervision of `milestone@plans@backend-protocol`.
- A backend that echoes the integer `id` of a request as a number with a fraction, `7.0` for `7`, or
  writes an error `code` so, has its answer read as no answer, and its process stopped
  (`design@protocol@stray-line-stops-the-process`): JSON-RPC 2.0, section 5, asks the same value,
  and neither it nor RFC 8259 says whether the two numbers are one. No JSON library known to write
  them so was measured; the tool is where such a backend learns why. Source: the review of the
  slice #backend-supervision of `milestone@plans@backend-protocol`, its spec-first axis.
