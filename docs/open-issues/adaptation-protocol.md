---
kind: todo
---
# No protocol yet connects ventus to its adaptations

## Summary

Design the protocol between ventus and the separate programs that adapt it: messages, transport, lifecycle, version and capability exchange, and the description of a task; and decide how a kind of result is adapted: as a third axis of the protocol, or by another means.

## Details

### What

ventus reaches a project and its computing resources through adaptations that are separate programs. Nothing defines how ventus talks to them. This item designs:

- the message format and the transport between ventus and an adaptation;
- how ventus starts and stops an adaptation, and what happens when one dies;
- the exchange of protocol version and capabilities when an adaptation starts;
- the description of a task as an adaptation of computing resources receives it: argv, environment, working directory relative to the run, and resources;
- a draft of the messages of a project adaptation (find studies, prepare one, add its tasks, collect its results) and of an adaptation of computing resources (capacities, start a task and return a handle, query, kill), which later items complete;
- how a kind of result, its comparison and its display, is adapted: as a third axis of the protocol, or by another means;
- whether the messages of a project adaptation supply a reference: a project brings its old outputs, those of the earlier tool included, or any reference of its own, through its own adaptation (`design@ventus@no-reader-for-earlier-tool-records`).

`goal@easy-adaptation` settles that a kind of result is adapted: it lists a kind of result as one of three things anyone can adapt, in any language and with no change to ventus. What stays open is how. The earlier tool's binding criterion `core-agnostic` stated the opposite of the goal: kinds, comparators and viewers belong to the tool, and a backend only declares artifacts (section 12 of its design document). The goal prevails (`primer@goals-bind`); the split spec has no thread on it. The owner expects a project's own kinds of results and comparisons not to be very hard to support if they are planned for early on.

The main open questions are the split spec's threads `lsp-like-protocol` (JSON-RPC over stdin and stdout with an `initialize` exchange, in discussion; the owner keeps it open while expecting it to be the shape that wins), `version-negotiation`, `command-description` (including whether tasks on several machines share a filesystem or declare their input and output files), `resource-vector` (a dictionary of resources with `cores` required) and `prior-art-survey` (which runs only on the owner's word). The thread `process-backends`, adaptations as separate executables speaking a fixed protocol, is the owner's decision in that spec. The opaque handle a task's start returns is carried from this item; what it holds is `durable-handles`, settled by `issue@ventus@graph-engine-and-local-executor` and `issue@ventus@detach-stop-resume`.

Before the first release, a version mismatch is refused, and no field or negotiation exists only to accept an earlier shape (`instructions@no-compatibility`). The protocol this item designs is a first shape: later items are expected to change it as they meet what it lacks, and may redesign it.

Inputs from the earlier tool, located by `issue@ventus@vnv-pipeline-inventory`: the method list of its `Backend` protocol in `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/base.py`, as the inventory of what a project answers; `#backend-seam`, `#executable-choice`; section 4.1 of the split spec and its premortem item 1, on a protocol that misses a message and breaks every backend; and its open issue `backend-profiles`, which lists where it hard-codes one project.

It depends on no other item.

### Why it matters

Every other item exchanges messages with an adaptation, so each waits on this one. It serves `goal@easy-adaptation`, which needs adaptations in any language with no change to ventus, and `goal@reuse-across-projects`, which needs a project to be served without ventus knowing it. It bears on `design@ventus@no-code-from-vnv-pipeline`, whose argument rests on adaptations that run as separate programs, and on `design@ventus@no-compatibility-before-release`, which shapes the version exchange.

### What would close it

A milestone document that schedules this work. Adding that document closes this entry, per `skill@knowledge-architect-planning@spec-or-milestone`.
