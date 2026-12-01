---
kind: todo
---
# Nothing yet brings a campaign's failures to light early

## Summary

A user must learn early how much of a campaign is failing, as far as that does not delay the campaign's end.

## Details

### What

The goal `goal@early-results` states that a user learns early in a campaign how much of it is failing, as far as that does not delay its end.

The work that serves it:

- `issue@ventus@campaign-report`
- `issue@ventus@scheduling-policy`

### Why it matters

`goal@early-results` is unmet until the work listed above lands.

### What would close it

The goal is met once the work listed above has landed and this test holds: the scheduler of `issue@ventus@scheduling-policy` breaks ties toward results that show failures early, and a measurement on a recorded campaign shows it does not delay the end.
