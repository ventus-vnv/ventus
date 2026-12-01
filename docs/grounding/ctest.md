# CTest

## Sources

Read on 2026-12-01:

- the `ctest` manual, https://cmake.org/cmake/help/latest/manual/ctest.1.html (Resource
  Allocation);
- the `RESOURCE_GROUPS` test property, https://cmake.org/cmake/help/latest/prop_test/RESOURCE_GROUPS.html
- the `FIXTURES_REQUIRED` test property,
  https://cmake.org/cmake/help/latest/prop_test/FIXTURES_REQUIRED.html

## What was not read

Nothing the survey names.

## What the survey established

### Versions

CTest resource spec file: any version other than major 1, minor 0 "is an error".

### Resources

CTest has typed resources with instance ids and slots. It adds a mechanism none of the others in
the survey's table of task fields has: a resource spec file lists instances by `id` with `slots`; a
test asks for groups (`RESOURCE_GROUPS`, as `2,gpus:2;gpus:4`); CTest passes the chosen instances in
environment variables such as `CTEST_RESOURCE_GROUP_0_GPUS=id:1,slots:2`. "The test itself must
read the environment variables to determine which resources have been allocated to each group."
CTest "will not oversubscribe" slots and "has no concept of what a GPU is".

### Fixtures

CTest fixtures (`FIXTURES_SETUP`, `FIXTURES_CLEANUP`, `FIXTURES_REQUIRED`) run setup once before
the tests that need it, skip those tests if setup fails, and "always" run cleanup; a partial run
pulls in the setup and cleanup tests.

## The survey's implications for ventus

- The survey's implication: it confirms an exact version and a refusal: go-plugin and CTest refuse
  any version they do not know. MCP's error shape (`supported`, `requested`) gives the user both
  versions; ventus can carry the same two values in the refusal's `data`.
- The survey's implication: telling a task which instances it got. If ventus shares GPUs or other
  countable instances between tasks, the executor must pass the chosen instance ids to the task, as
  CTest does with environment variables. A count alone is enough only for resources no task
  addresses by id, such as cores (inference).
- The survey's implication: it confirms the resource dictionary with free keys: CTest and Flux
  treat resource types as names the core does not interpret. DRMAA2 and PSI/J instead fix the field
  list and needed a new field later (PSI/J added `memory` in 2025).
- The survey's implication, on project messages: CTest fixtures are the closest prior art to tasks
  that need others to finish first, with setup and cleanup semantics ventus may need (skip on setup
  failure, cleanup always).
- On the task description, the survey proposes: for resources addressed by instance, such as GPUs,
  have the executor pass the chosen ids to the task (CTest environment variables).
- On project messages, the survey proposes: CTest fixtures are prior art for tasks that set up and
  clean up for others: skip dependents when setup fails, always run cleanup.
