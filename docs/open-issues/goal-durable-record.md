---
kind: todo
---
# No campaign record exists yet that is self-contained and opens without a server

## Summary

A campaign's record must stay complete when moved or archived, and its report open in a web browser with no server and no project environment.

## Details

### What

The goal `goal@durable-record` states that the record of a campaign stays complete and readable when moved, copied or archived, and its report opens in a web browser with no server running and without the project's environment.

The work that serves it:

- `issue@ventus@run-record-and-provenance`
- `issue@ventus@checks-and-references`
- `issue@ventus@campaign-report`

### Why it matters

`goal@durable-record` is unmet until the work listed above lands.

### What would close it

The goal is met once the work listed above has landed and this test holds: a campaign's record, moved to another directory and another machine without the project's environment, opens in a web browser and shows every result and verdict.
