---
kind: todo
---
# No campaign yet runs without the user's session

## Summary

A campaign of days must run to its end after the user logs out.

## Details

### What

The goal asks that a campaign taking days runs to its end without the user's session staying open. The earlier tool detached its runner from the session; nothing of ventus exists yet. The earlier tool and its split spec are located in `issue@ventus@vnv-pipeline-inventory`.

### Why it matters

`goal@unattended-campaigns` is unmet until this work exists, and no plan document schedules it.

### What would close it

A campaign started over a session that then closes runs to its end, shown by a test that closes the starting session.
