---
kind: todo
---
# No campaign yet runs without the user's session

## Summary

A campaign of days must run to its end after the user logs out.

## Details

### What

The goal `goal@unattended-campaigns` states that a campaign that takes days runs to its end without the user's session staying open.

The work that serves it:

- `issue@ventus@testing-architecture`
- `issue@ventus@detach-stop-resume`

### Why it matters

`goal@unattended-campaigns` is unmet until the work listed above lands.

### What would close it

The goal is met once the work listed above has landed and this test holds: a campaign started over a session that then closes runs to its end, shown by a test that closes the starting session.
