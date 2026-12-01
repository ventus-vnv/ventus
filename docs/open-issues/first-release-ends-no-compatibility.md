---
kind: deferred
---
# The first release must end the decision to keep no compatibility

## Summary

`design@ventus@no-compatibility-before-release` and `instructions@no-compatibility` hold only while no version of ventus is released; the release that ends them must remove or replace both.

## Details

### What

While no version is released, no change keeps compatibility with earlier states of ventus. Both the design head and the root CLAUDE.md section state that condition, and nothing removes them when it stops holding.

### Why it matters

After a release, sessions that still load `instructions@no-compatibility` would break consumers that now depend on a released shape, against `goal@easy-adaptation` and `goal@reuse-across-projects`.

### Trigger

The owner decides to release a first version of ventus. The work of preparing that release removes `design@ventus@no-compatibility-before-release` and `instructions@no-compatibility`, or replaces them with the compatibility policy the release adopts, and replaces the README's section on support before the first release with the level of support the release announces. `design@ventus@no-reader-for-earlier-tool-records` stays: it does not end at the release.
