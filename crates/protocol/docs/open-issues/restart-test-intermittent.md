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

The adversarial reviewer of slice 3 of the milestone of the backend protocol reported the assertion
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

### Leads from the review before the merge of slice 4

- A reviewer of slice 4 of the milestone of the backend protocol reported, under
  `cargo x mutate run` over the whole package suite, the test `handshake_is_bounded_under_a_flood_of_empty_lines` of
  `path@protocol@tests/supervision.rs` failing at its bound of 5.00 s in 2 of 2 runs, and
  `crashed_backend_is_restarted_up_to_the_bound` failing once. Not reproduced by the session that
  writes this lead.
- Run alone, `cargo test -q -p ventus-protocol --test supervision -- --exact
  handshake_is_bounded_under_a_flood_of_empty_lines` took 2.76 s, 2.75 s, 2.77 s and 2.77 s in 4
  runs on the machine telmon, 32 logical CPUs, with no other load stated, against a start timeout
  of 300 ms in the test and a bound of 5 s on the whole start. The start under a flood takes about
  9 times its start timeout, so a load that slows it by a factor of 1.8 crosses the bound; where the
  time goes beyond the start timeout is not established. Both tests failing under a full-package
  mutation run suggests one cause, load, for this entry and for the flood test: an assumption.
- The repair of slice 4's review ran `cargo x gates` 10 times on its branch:
  `crashed_backend_is_restarted_up_to_the_bound` failed in 2 of them, both with `left: 1, right: 2`
  on the count of started processes, and passed 15 runs in a row of its file alone. This is the
  reproduction under load that "What would close it" asks for, reported by that agent; its logs
  were kept outside the tree and the proposed cause is not yet checked against them.

### Leads from the review before the merge of slice 5

- An adversarial reviewer of slice 5 of the milestone of the backend protocol, the independent test
  backend, reported `handshake_is_bounded_under_a_flood_of_empty_lines` of
  `path@protocol@tests/supervision.rs` failing once in the baseline of `cargo x mutate run`, over
  the unmutated tree; the retry passed its baseline. The load on the machine meanwhile is not
  stated. The commit "Bound the wait of the version test of the independent test backend" reports
  it. The entry stays an `observation`: "What would close it" promotes it to a `defect` once the
  proposed cause is checked, and the logs of the reproduction under load are not yet read against
  it.
