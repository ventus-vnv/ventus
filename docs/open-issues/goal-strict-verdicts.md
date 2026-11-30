---
kind: todo
---
# No check yet guarantees a verdict is never looser than the project declared

## Summary

Checks of results are missing: exact comparison by default, looser ones only when declared, missing results shown, optional ones declared.

## Details

### What

The goal asks that no check is looser than declared, that a result missing from the campaign fails its verdict unless declared optional, and that one missing from the reference is shown as new. The owner described a kind of result holding pairs of a criterion and a boolean outcome, which passes when true and is still compared with earlier campaigns, so that a study can show a missing capability until it is fixed. The TrioCFD repository holds the earlier Python tool, vnv-pipeline, under `path@elsewhere@tools/vnv-pipeline/`, and the spec of its split into a standalone project, `path@elsewhere@tools/vnv-pipeline/docs/specs/task-graph-core.md`, on the owner's branch `teo/vnv`; both are source material, not ventus's record.

### Why it matters

`goal@strict-verdicts` is unmet until this work exists, and no plan document schedules it.

### What would close it

ventus checks results with comparisons that are exact unless the project declared otherwise, and a test shows each case the goal names: a declared tolerance, a missing result on each side, an optional result.
