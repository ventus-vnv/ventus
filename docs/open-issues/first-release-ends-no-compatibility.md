---
kind: deferred
---
# The first release must end the decision to keep no compatibility

## Summary

`design@ventus@no-compatibility-before-release`, `instructions@no-compatibility` and the section "Support before the first release" of `path@ventus@README.md` hold only while no version of ventus is released; the release that ends them must remove or replace all three.

## Details

### What

While no version is released, no change keeps compatibility with earlier states of ventus. Three texts state that condition, the design head, the root CLAUDE.md section and the README's section on support before the first release, and nothing removes them when it stops holding.

### Why it matters

After a release, sessions that still load `instructions@no-compatibility` would break consumers that now depend on a released shape, against `goal@easy-adaptation` and `goal@reuse-across-projects`.

### Trigger

The owner decides to release a first version of ventus. The work of preparing that release removes `design@ventus@no-compatibility-before-release` and `instructions@no-compatibility`, or replaces them with the compatibility policy the release adopts, and replaces the section on support before the first release of `path@ventus@README.md` with the level of support the release announces. `design@ventus@no-reader-for-earlier-tool-records` stays: it does not end at the release.

### Leads from the design of the backend protocol

- At the first release, the protocol crate becomes an interface with the level of support the
  release announces; before it, other projects' Rust backends may link it, with no support. The
  manifest `ventus.toml` is a format consumers write, with no version field. Source:
  the section "Later consequences" of the milestone of the backend protocol;
  `design@ventus@project-manifest`; `design@ventus@protocol-crate`. The work this entry's trigger starts states the support of these interfaces
  too, beside the three texts the entry names.
- The package `ventus-protocol` is built with `publish = false`, so a project that links it before
  the release names the repository as its source; a publication to a registry cannot be undone, so
  it waits for the owner's word (`design@ventus@crates-directory`). The work this entry's trigger
  starts decides whether the release publishes the crate. Source: the record search of the design audit of slice
  1, the framing and the handshake, of the milestone of the backend protocol, its verdict on this
  entry.
- The JSON Schema and the reference document of the protocol, generated and committed under the
  protocol crate (`design@protocol@protocol-source`), are interfaces that authors of backends in other languages read, beside
  the crate's types: the release's statement of support covers them too, and says whether a backend
  written from them before the release is supported. Source: the record search of the design audit
  of slice 4, the role messages and the reference, of the milestone of the backend protocol, a
  finding beside its verdict on this entry.
- The work this entry's trigger starts makes again the check of
  `design@protocol@reference-shown-sufficient`: a new writer, given only the two generated
  reference files and told to read nothing of ventus, its tool calls checked afterwards, writes a
  backend that depends on a JSON library alone, and the crate's supervision serves it in each role,
  each answer decoded into the crate's types. A fact the writer needed to answer what ventus sends
  and that the files do not state is a defect of the files, repaired before the release. Source:
  the owner's ruling on the independent test backend, recorded in that head.
