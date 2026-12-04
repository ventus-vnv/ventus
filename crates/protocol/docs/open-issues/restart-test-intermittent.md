---
kind: observation
---
# The supervision test of the restart bound was seen failing on its count of started instances

## Summary

The test `crashed_backend_is_restarted_up_to_the_bound` of `path@protocol@tests/supervision.rs` was
reported failing on its assertion that two instances had started, with one instance counted. It did
not fail in 24 runs made to reproduce it.

## Details

### What

The adversarial reviewer of slice 3 of `milestone@plans@backend-protocol` reported the assertion
`assert_eq!(started.len(), 2, "{started:?}")` of the test failing with `left: 1`, `right: 2`, a
list of one pid, on the tree of the commit "Hold one role per backend process in the reply to
initialize", with no change to the code. It reported the failure in 1 of 3 runs of
`cargo test -q -p ventus-protocol --test supervision` made right after
`touch crates/protocol/src/initialize.rs`, in 0 of 6 runs without the rebuild, and twice during
runs of `cargo x mutate run` over the whole package suite, one of them in the tool's baseline over
the unmutated tree. Those runs were in a worktree of its own; the machine was the one the session
ran on, with other builds and test runs possibly running beside them: not established.

The session that dispatched the review then ran, on the same machine and on the same commit's
code: the test alone, filtered with `--exact`, 6 times each after the same `touch` and 10 times
without it, and the whole supervision suite 8 times. None failed.

The test counts the lines `started <pid>` that the test backend writes on its standard error, read
from the log file by the function `started_pids`, after the second instance has answered a request.
The supervision copies a backend's standard error into the log on a thread of its own. The cause
the reviewer proposed, an assumption not established: the line of the second instance has not
reached the log file yet when the test reads it, since nothing orders the copy of standard error
before the answer read on standard output.

### Why it matters

A test that fails without a defect turns a mutation run over the supervision suite into a false
`caught`, or makes the tool's baseline refuse the run, and a gate run that meets it fails a branch
for nothing. If the proposed cause holds, every test that reads `started_pids` or the log right
after an answer can fail the same way.

### What would close it

A reproduction: run the test under load, for instance the whole workspace's tests in parallel with
it, until it fails, keeping the log file of the failing run. If it reproduces, check the proposed
cause by reading whether the log holds the second `started` line once the test has waited for the
copy of standard error, then make the test wait for the line, and promote this entry to a `defect`
until that change lands. If a run of a stated size under load does not reproduce it, delete the
entry, naming the runs.
