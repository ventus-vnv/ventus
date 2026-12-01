---
kind: todo
---
# No check yet guarantees a verdict is never looser than the project declared

## Summary

Checks of the checked results are missing: exact comparison by default, looser ones only when declared, missing checked results shown, optional ones declared.

## Details

### What

The goal `goal@strict-verdicts` states that no check is looser than the project declared, that a checked result agrees with its reference only when identical unless a looser comparison is declared, and that a checked result missing on either side is shown, failing the verdict when it is missing from the campaign and not declared optional.

The work that serves it:

- `issue@ventus@checks-and-references`
- `issue@ventus@campaign-report`

### Why it matters

`goal@strict-verdicts` is unmet until the work listed above lands.

### What would close it

The goal is met once the work listed above has landed and this test holds: ventus checks the checked results with comparisons that are exact unless the project declared otherwise, and a test shows each case the goal names: a declared tolerance, a missing checked result on each side, an optional result.

### The owner's kind of result with criteria

The owner described a kind of result holding pairs of a criterion and a boolean outcome, which passes when true and is still compared with earlier campaigns, since a study can exist, for instance, to show a missing or failing capability until it is fixed.
