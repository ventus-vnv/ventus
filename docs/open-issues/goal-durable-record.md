---
kind: todo
---
# No campaign record exists yet that is self-contained and opens without a server

## Summary

A campaign's record must stay complete when moved or archived, and its report open in a web browser with no server and no project environment.

## Details

### What

The goal `goal@durable-record` states that the record of a campaign that has ended stays complete and readable when moved, copied or archived, save the parts the people who manage the project removed, shown as removed, that a copy a service received only in part is shown as incomplete, and that its report opens in a web browser with no server running and without the project's environment.

The work that serves it:

- `issue@ventus@run-record-and-provenance`
- `issue@ventus@checks-and-references`
- `issue@ventus@campaign-report`
- `issue@ventus@history-and-approval-server`

### Why it matters

`goal@durable-record` is unmet until the work listed above lands.

### What would close it

The goal is met once the work listed above has landed and this test holds: a campaign's record, moved to another directory and another machine without the project's environment, opens in a web browser and shows every result and verdict.

### Leads from the design of the backend protocol

- The closing test opens a moved record's report in a web browser. The decision of
  `milestone@plans@backend-protocol` #display-at-check rests on an assumption no one measured: that
  Chromium refuses `fetch` of `file://` URLs by default, so a report opened from disk cannot load
  result files. Source: `milestone@plans@backend-protocol` #display-at-check, which leaves the check
  to `issue@ventus@campaign-report`. The test exercises the same browser behaviour.
