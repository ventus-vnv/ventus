---
kind: todo
---
# No deployable service yet serves several projects and their people

## Summary

ventus must be deployable as one lasting service that keeps the history and the approvals of many projects, each person acting only within the access they hold, with a storage bound per project.

## Details

### What

The goal `goal@shared-service` states that one deployment of ventus can serve many projects and the people who work on them: it keeps their campaigns' history and their approvals, receives what a campaign sends it while it runs and once it has ended, gives people and groups access to projects, and lets a project be read by anyone with no account; that the people who run a deployment can bound the storage of each project, the bound coming first where it competes with keeping what people chose to keep, but never stopping an approval or a removal, and the service never dropping on its own what it has kept; and that a campaign needs no service, sending to one only when it is given one and the means to prove it may.

The work that serves it:

- `issue@ventus@history-and-approval-server`

### Why it matters

`goal@shared-service` is unmet until the work listed above lands.

### What would close it

The goal is met once the work listed above has landed and this test holds: two projects on one deployment, where a member of one cannot see or approve the other's results; a campaign started by CI with a token held as a secret sends to the service while it runs; a project at its storage bound keeps no new campaign, still takes approvals and removals, and loses none it kept; and a campaign with no service configured runs to its end.
