@.claude/knowledge-architect/PRIMER.md

# ventus

## The project's own files in the harness directories `##own-files`

The project's own skills, agents and saved workflows under `path@ventus@.claude/` are named with the prefix
`ventus-`.

## No compatibility before the first release `##no-compatibility`

While no version of ventus is released, `design@ventus@no-compatibility-before-release` holds. A
change that alters a format, a protocol or an interface of ventus:

- changes every producer and every consumer of it in the tree, in the same change;
- leaves no code that reads, accepts or converts the earlier shape: no migration, no fallback
  reader, no deprecated alias, no shim, no branch kept for the earlier shape;
- adds no version field, flag or negotiation whose only use is to accept an earlier shape; where a
  version is exchanged, a mismatch is refused;
- rewrites the tests, fixtures and recorded outputs to the new shape, rather than keeping the old
  ones passing;
- puts nothing in what ventus ships that reads what vnv-pipeline, the tool ventus comes from,
  wrote. A measurement over its records, kept apart from what ventus ships, keeps nothing compatible
  and is not concerned.

An agent adds compatibility by default when nothing tells it otherwise; this section is that
instruction. An interface a roadmap item designs may be redesigned by a later one.

## Consumer projects `##consumer-projects`

A project that adopts ventus, TrioCFD included, writes its own adaptation and migrates by itself:
the work of ventus never includes writing or migrating one, and no issue or plan document of ventus
plans it.
