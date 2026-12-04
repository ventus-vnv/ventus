---
kind: question
---
# A backend that refuses `initialize` is started again for the next request, up to the restart bound

## Summary

A refusal of `initialize`, of the protocol version (-32001) or of an option value (-32003), gives
the same answer at every start of the same backend with the same values, yet the supervision
counts it as one failure toward the restart bound and starts the backend again for the next
request. Whether such a refusal should fail the backend at once is not decided.

## Details

### What

In `path@protocol@src/supervision.rs`, the method `start` of `Supervisor` calls `handshake`, and
every error it returns goes through `fail`, which records a failure toward the restart bound: the
function `refusal` maps -32001 with both versions to `SupervisionErrorKind::VersionRefused`, and any
other error answer, -32003 included, to `SupervisionErrorKind::InitializeRefused`, and neither is
told apart from a crash or a start timeout there. The method `request` calls `start` first, so with
the default bound of 5 failures within 180 seconds a backend that refuses its version is spawned,
handshaken and stopped once per request, up to 5 times within the window, before
`SupervisionErrorKind::Failed` is returned. Read from the code, not measured.

The refusal depends only on the backend's program, the protocol version and the option values,
which the supervision sends unchanged to every process
(`design@protocol@option-values-in-initialize`). A version or an option refused once is refused at
the next start, unless the backend's program changed between the two starts. A reply to
`initialize` that `decode_result` refuses, `SupervisionErrorKind::InvalidReply` for a member its type
does not read (`design@protocol@result-members-refused`), depends on the backend's program alone,
and `handshake` returns it to `start` like the two refusals, so it is as deterministic, and is
counted toward the bound and retried the same way. Read from the code, not measured. Whether a refusal can
ever succeed on a later start is the question; not established.

### Why it matters

`design@protocol@bounded-restart` counts a failed start as a failure so that a backend that fails at
every start is not started without end; for a deterministic refusal, the bound's further starts each
pay a spawn and a handshake for an answer already known, and the caller sees the refusal 5 times
before the backend is failed. A caller that retries a request after an error answer to `start`,
which the graph-engine item will write, meets the same refusal again before the bound ends it.

### What would close it

A decision, under `skill@knowledge-architect-design`, by the item that writes the first caller of
the supervision, `issue@ventus@graph-engine-and-local-executor`: either a refusal at `initialize`,
-32001, -32003 or a reply `decode_result` refuses, fails the backend at once, with a test, for each
of the three, that the second request after it returns `SupervisionErrorKind::Failed` without
spawning a process, or it keeps counting toward the bound,
with the argument recorded in `design@protocol@bounded-restart`.
