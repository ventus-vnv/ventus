---
kind: todo
---
# ventus ships no backend that lets a project describe its studies

## Summary

Design and ship a generic project backend, part of ventus, with which a project describes its studies and tasks and runs them under ventus without writing a backend of its own.

## Details

### What

The owner would also like ventus to ship a backend ready for real use, so as to make demonstrations: a generic way in which a project writes its own studies and tasks and has them run under ventus, without writing a backend, which the owner sees as useful for a new project that does not yet have many specific needs. On the owner's word, it need not cover everything a project might want to do: its aim is rather a smoke test under a backend more realistic than the mock one of `issue@ventus@testing-architecture`, demonstrations more realistic than the mock's, and help for newer projects to adopt ventus.

It is a backend that ventus ships for any project, not the backend of a consumer project (`instructions@consumer-projects`).

The main open questions:

- the format in which a project describes its studies, its tasks, their dependencies and resources, and the artifacts each study declares; the split spec's criterion `simple-authoring` asks that what an author sees stays narrow, and its thread `generic-dag-core` leaves the authoring format to the backend, which translates it into the graph;
- how a study finds its version of the project, for `goal@traceable-verdicts`;
- which kinds of artifacts and comparators a description can use;
- where it stops, so that a project that outgrows it writes its own backend;
- which demonstrations ship with it.

What it can describe depends on the protocol and the contracts of the items it depends on, each a first shape (`instructions@no-compatibility`): it changes with them.

Inputs from the earlier tool, located by `issue@ventus@vnv-pipeline-inventory`: its mock backend's study description, a `mock.json` per study, and its demonstration trees, both under `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/mock/`.

It depends on `milestone@plans@backend-protocol`, `issue@ventus@graph-engine-and-local-executor`, `issue@ventus@run-record-and-provenance` and `issue@ventus@checks-and-references`, and its demonstrations on `issue@ventus@campaign-report`.

### Why it matters

It serves the clause of `goal@reuse-across-projects` under which a project provides what ventus asks of it by describing its studies rather than by writing a backend; until it exists, every project must write one. It also gives ventus a smoke test under a backend closer to real use than the mock one.

### What would close it

A milestone document that schedules this work. Adding that document closes this entry, per `skill@knowledge-architect-planning@spec-or-milestone`.
