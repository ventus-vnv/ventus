@.claude/knowledge-architect/PRIMER.md

# ventus

## The project's own files in the harness directories `##own-files`

The project's own skills, agents and saved workflows under `path@ventus@.claude/` are named with the prefix
`ventus-`.

## The project's rows of the knowledge table `##knowledge-rows`

| the statement is about | home | it leaves when |
| --- | --- | --- |
| what another project does on a question ventus faces, as a prior-art survey established it, with its sources and what was not read; the implications the survey drew for ventus, labelled as the survey's; and a measurement of that project's behaviour, with the command that takes it again | `path@ventus@docs/grounding/`, one file per project | a later survey of the same project rewrites its file in place; the file does not leave otherwise |
| what an author of a backend, in any language, must respect to speak the protocol | the design heads of `protocol`, delivered whole by the generated reference document `path@protocol@reference/protocol.md`, each copy in `path@protocol@src/reference.rs` or in a doc comment or a schemars description of a type of the crate carrying, in a comment beside it, a pointer to its head | the head changes: the copy is rewritten in the same change |

The second row lets the reference document copy heads whole because its reader, a backend's author,
reads it outside the repository, where no pointer resolves: the document is the product's text for
that reader.

## No compatibility before the first release `##no-compatibility`

While no version of ventus is released, `design@ventus@no-compatibility-before-release` holds. A
change that alters a format, a protocol or an interface of ventus:

- changes every producer and every consumer of it in the tree, in the same change;
- leaves no code that reads, accepts or converts the earlier shape: no migration, no fallback
  reader, no deprecated alias, no shim, no branch kept for the earlier shape;
- adds no version field, flag or negotiation whose only use is to accept an earlier shape; where a
  version is exchanged, a mismatch is refused;
- rewrites the tests, fixtures and recorded outputs to the new shape, rather than keeping the old
  ones passing.

On the owner's report, agents tend to build compatibility when nothing tells them otherwise. An
interface a roadmap item designs may be redesigned by a later one.

## Consumer projects `##consumer-projects`

A project that adopts ventus, TrioCFD included, writes its own backend and migrates by itself:
the work of ventus never includes writing or migrating one, and no issue or plan document of ventus
plans it. This is the owner's ruling on the scope of ventus's work. A project holding outputs of
vnv-pipeline, the tool ventus comes from, brings them through its own backend: nothing ventus
ships reads them (`design@ventus@no-reader-for-earlier-tool-records`).

## The earlier tool, read before design work `##earlier-tool`

Before any design work in ventus (a design discussion, the design audit of a slice or of a spec, a
plan document), read what vnv-pipeline, the tool ventus comes from, does on the subject: its design
document, its specs under `path@elsewhere@tools/vnv-pipeline/docs/specs/`, its open issues and its
code on that subject. It lives in TrioCFD's repository
(`git@gitlab.com:cea-trust-platform/triocfd/triocfd-code.git`), under
`path@elsewhere@tools/vnv-pipeline/`, on the branch `next`, which always holds its current state.
Read it from a fresh fetch of `next`, with `git show origin/next:<path>` or a worktree in your
scratch directory. The leads that issue entries of ventus already record from it are a starting
point, not a substitute. A design that read the earlier tool only in part carried a generic word
of the goals into its own vocabulary, where the earlier tool had settled a precise one. This holds until TrioCFD drops vnv-pipeline and uses
ventus: when `next` no longer holds that directory, tell the owner, who removes this section.

## Leads from design work `##design-leads`

Everything the investigations of a design work surface (a prior-art survey, a comparison with the
earlier tool, a record search, a review) that bears on later work is recorded, with its source, as
a lead in the issue entry of each later item it bears on, in the commit that closes that design
work. On the owner's report, a later design would otherwise run the same analysis again.

## Merging a branch `##merging-a-branch`

While no item whose ruling by the owner must be recorded in the project before the branch lands
awaits that ruling, the session acts without asking, since no branch is opened only to record a
ruling:

- it dispatches the review before the merge (`skill@knowledge-architect-review@review-axes`) once
  the branch's work is done;
- once every item of that review has its outcome, it runs `cargo x gates --require-rebased`, the
  one verdict on whether a branch may merge (`design@xtask@one-gates-verdict`), and on a pass merges
  the branch into `main` by a fast-forward, `git merge --ff-only <branch>`, then pushes `main` with
  `git push origin main`.

This section is the owner's standing request to merge and push: the harness's default is to push
only when asked.
