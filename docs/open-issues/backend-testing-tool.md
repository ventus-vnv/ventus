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

- which axes it tests: a project backend and an executor backend, each process holding one role, as `milestone@plans@backend-protocol` decides (#roles-per-program); a project brings no comparator, so the tool tests none (#builtin-comparators-only);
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
- Under `milestone@plans@backend-protocol` #artifacts-after-failure `project/artifacts` is asked
  after a failed task, and each artifact may carry "not produced" with its reason. Source:
  `milestone@plans@backend-protocol` #artifacts-after-failure. It is a contract the tool can
  exercise on a project backend asked for its artifacts after its task failed.
- Under `milestone@plans@backend-protocol` #builtin-comparators-only a project backend declares
  each artifact of a kind ventus provides, naming a comparator of ventus, and an unknown kind or
  comparator is refused at its declaration (a lead of `issue@ventus@checks-and-references`). Source:
  `milestone@plans@backend-protocol` #builtin-comparators-only. The tool can report such a
  declaration to an author before a campaign starts and refuses it.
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

### Leads from the independent test backend

- The writer of the independent test backend, `path@ventus@tools/independent-test-backend/`, an
  agent given only the generated reference files, `path@protocol@reference/protocol.md` and
  `path@protocol@reference/protocol.schema.json`, listed
  the inputs whose answer the document leaves to the backend. A tool that judges a backend against
  the protocol must either leave each unjudged or have the protocol state its answer first:
  - absent params on a method other than `initialize`: the writer answers -32602, while the crate's
    `decode_params` reads them as `{}` (`design@protocol@absent-params-read-as-empty`); ventus never
    sends them;
  - an option the backend does not declare, which the writer ignores, and a value of the wrong type
    for a declared option, which it refuses with -32003 rather than -32602; checking each value
    against its declaration is ventus's (`design@protocol@backend-options`), a check that
    `issue@ventus@graph-engine-and-local-executor` builds and the supervision does not make;
  - a study the backend did not list, or a handle the executor never issued: no error code of the
    document names the case; the writer answers -32602 for a study, and its fixed executor reads
    any handle as ended with exit code 0, while `design@protocol@task-states` says a task whose
    exit status is lost is `undetermined`, never ended with 0;
  - how deep row 13 checks params, a nested `TaskDescription` included;
  - `executor/wait` answering at once when every task is final, which `design@protocol@executor-wait`
    does not name, since it measures no change against a state the request does not carry; and a
    zero or negative `timeout_s`.

  The schema, `path@protocol@reference/protocol.schema.json`, marks no result type as refusing
  undeclared members, which the rule "Members beyond those declared" of the document refuses
  (`design@protocol@result-members-refused`): a tool that validates a result against the schema
  alone does not report a misspelled optional member, while a misspelled required member is
  reported as missing (`issue@protocol@schema-admits-undeclared-result-members`).
  Source: the writer's report, kept in the message of the commit "Add the independent test backend
  and drive it through the supervision", slice #independent-test-backend of
  `milestone@plans@backend-protocol`; each answer the writer chose is in its code,
  `path@ventus@tools/independent-test-backend/`.
