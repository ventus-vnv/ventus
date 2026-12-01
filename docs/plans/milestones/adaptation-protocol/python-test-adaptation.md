# Slice 4 of the adaptation protocol: the Python test adaptation

The spec of slice 4 of `milestone@plans@adaptation-protocol`. Read the milestone document whole
before this spec, as `skill@knowledge-architect-planning@working-a-slice` says. The threads,
arguments, decided design and acceptance criteria it cites are items and sections of the milestone
document. This spec leaves when its slice lands.

## Builds

- **The Python test adaptation**, `planned@ventus@protocol/tests/python/test_adaptation.py`, using
  only Python's standard library. It holds the `project`, `executor` and `kind` roles at the level the
  drafts of slice 3 allow: it answers each message with a fixed valid answer.
- **It is written from the generated reference document alone.** Its writer is an agent the
  implementing session dispatches with only a copy of the generated reference files,
  `planned@ventus@protocol/reference/protocol.md` and
  `planned@ventus@protocol/reference/protocol.schema.json`, placed in a directory outside the
  repository, and Python's documentation; the agent works in that directory and has no access to
  the repository. The writer reports every fact it needed that the document did not state.
- **An integration test of the protocol crate** that runs it as `python3 -I -S` and drives it
  through slice 2's supervision: the handshake; one request of each role; the stop. The refusal of a
  wrong version is tested apart: slice 2's supervision sends only the crate's version, so that test
  writes a raw `initialize` with another version to the Python process's stdin directly and reads
  its answer from its stdout.

Where the Python test adaptation lives, a fixture of the protocol crate's tests, may be moved by
`issue@ventus@testing-architecture`.

## Claims

1. **The handshake succeeds and names the three roles.** Test: the integration test's `initialize`
   gets a reply with the adaptation's name, its version and the roles `project`, `executor` and
   `kind`. Shown to fail: mutate the Python adaptation's reply to omit a role.
2. **One request of each role is answered with a value of its type.** Test: one request of
   `project/studies`, of `executor/start` and of `kind/compare`, each answer parsed by the Rust types.
   Shown to fail: mutate one answer's field name in the Python adaptation.
3. **A wrong version is refused with both versions.** Test: a raw `initialize` with another version,
   written to the Python process directly, bypassing slice 2's supervision, gets the error -32001
   with `supported` and `requested`. Shown to fail: mutate the Python adaptation to
   accept any version.
4. **The stop ends it at the first step.** Test: the stop sequence reports that closing stdin ended
   the process. Shown to fail: mutate the Python adaptation to keep running at end of input.
5. **It uses only the standard library.** Test: it runs as `python3 -I -S`, which loads no
   site-packages, and its imports are read against the list of Python's standard library modules at
   the slice's review.

The acceptance criteria `acceptance@adaptation-protocol@a1-standard-library-only` and
`acceptance@adaptation-protocol@a2-reference-document-alone` are judged at this slice, and reported
in the messages of the commits that land it, as
`skill@knowledge-architect-planning@acceptance-criteria` says.

## Fixtures

The Python test adaptation above, written in the vocabulary of the reference document that slice 3
generates; it needs nothing the vocabulary cannot express, or A2 fires.

## Audit subjects

- The milestone document's acceptance criteria A1 and A2, and `criterion@adaptation-protocol@no-sdk-needed`.
- The generated reference document of slice 3, read whole.
- `path@ventus@.github/workflows/ci.yml`, whose runner `ubuntu-latest` must provide `python3`; that
  it does is an assumption this slice checks at its audit.
- `issue@ventus@testing-architecture`.

## Fails alone on

- `acceptance@adaptation-protocol@a1-standard-library-only` or
  `acceptance@adaptation-protocol@a2-reference-document-alone` firing.

## Premises that expire

- The test runs where `python3` is on the path. A gate environment without it fails the test loudly;
  nothing silent depends on it.

## Harvest

At this slice's landing:

- The reports on `acceptance@adaptation-protocol@a1-standard-library-only` and
  `acceptance@adaptation-protocol@a2-reference-document-alone`, in the landing commits.
- The satisfaction of `criterion@adaptation-protocol@no-sdk-needed`, reported beside A1.
- No design head: this slice decides nothing the earlier slices' heads do not hold.
