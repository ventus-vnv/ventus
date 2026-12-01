---
kind: todo
---
# No shared way yet to test ventus across its parts

## Summary

Decide, for the whole project, how ventus is tested across its parts: beside unit tests, at least fuzz testing of the protocols and servers, and one integrated test suite that holds the shared fixtures, a mock adaptation among them.

## Details

### What

ventus is made of parts that interact over several kinds of interfaces: a protocol between the core and adaptations that are separate programs, a run record on disk that the report reads, and later a server that campaigns report to. The owner stated that such a project needs its testing decided once for all of its parts, taking every part into account, rather than unit tests written in each part along its development, each with its own copies of fixtures, mocks and logic to run things. Beside the unit tests local to each part, the owner expects at least two kinds of testing above them:

- fuzz testing of the protocols and of the servers;
- one integrated test suite that holds the fixtures needed to centralise testing, such as a mock adaptation, which might be a crate of its own, and whatever else integrated tests need to run.

For its own tests, the owner stated, ventus would need a mock adaptation with various convenient capabilities to simulate various situations and setups.

The main open design questions:

- where the integrated suite and its fixtures live in the workspace, and whether the mock adaptation is a crate of its own;
- what the mock adaptation can simulate, on each axis: for a project, studies whose preparation adds tasks, results present, missing or changed, failures at each step; for computing resources, tasks that hang, die, or outlive ventus, a reboot, a queue; what a test declares to get each one;
- which protocol messages and which server endpoints are fuzzed, against which properties, and with which tool;
- how a test drives ventus: through its public interfaces only, or also inside the core;
- which of these runs in the gates of `design@xtask@one-gates-verdict`, and which runs apart because of its cost.

This item designs a first shape; most of it is built by the items after it, not upfront. On the owner's word: fuzzing applies only to protocols and untrusted boundaries that exist, and should probably wait until a protocol has converged somewhat, so as not to fuzz an unfinished state; and, as the owner thinks, the integrated suite with the mock adaptation cannot run in full before ventus reaches an end-to-end usable state, though parts of it might be built along the rest of the work. In the session's reading, not the owner's word, that state is first reached at the end of `issue@ventus@campaign-report`, which states that its end is the first state of ventus usable end to end. Each later item builds the part of the testing its own work needs, reopens the shapes of this design that its own design meets, and may change them (`instructions@no-compatibility`).

Inputs from the earlier tool, located by `issue@ventus@vnv-pipeline-inventory`: its mock backend, `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/mock/`, which follows the real backend's contracts wherever the core can observe them, and its demonstration trees in `demo.py` there; section 11 of its design document and `#trust-integration`, on tests that run the real program instead of a stand-in.

It depends on `milestone@plans@adaptation-protocol`, since the mock adaptation speaks that protocol.

### Why it matters

Without it, each later item writes its own fixtures, mocks and runner logic, and the copies drift apart. The tests that show several goals met need a setup that no single part holds: a stop that reaches running and queued tasks (`goal@complete-stop`), a resume after a crash or a reboot (`goal@resumable-campaigns`), a campaign that outlives the session that started it (`goal@unattended-campaigns`), and adaptations in any language exchanging messages with ventus (`goal@easy-adaptation`). It bears on `design@xtask@one-gates-verdict`, which lists the tests among the gates.

### What would close it

On the owner's word, this item is discussed here and implemented as part of the milestones that follow it, each reopening the shapes it meets when it is designed. So this entry closes when a plan document records the design session's outcome and schedules the first part of the testing work, and each other part is written into the entry of the later item that builds it, as a lead its own design session takes up again, not as a decided design. Adding that plan document closes this entry, per `skill@knowledge-architect-planning@spec-or-milestone`.
