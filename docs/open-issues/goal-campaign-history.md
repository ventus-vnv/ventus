---
kind: todo
---
# No history of a project's campaigns exists yet

## Summary

ventus must keep the campaigns a project chooses to keep, compare any two, and show each study's history to the people of the project.

## Details

### What

The goal asks that ventus keeps the results of the campaigns the people working on a project choose to keep, compares any two of them, and shows them the history of each study's results over time. Nothing of this exists.

The owner sketched an architecture for it, as design not yet decided, and said they were not sure how it holds up overall:

- a permanent server, probably with identity management, reusing an existing system if possible, since building that alone seems too large a task;
- a campaign started on any machine does not serve its own report: it reports its events, progress and artifacts to the server, where it is seen as a run in progress, and the server displays the results; the campaign still writes its full record locally, as `goal@durable-record` asks, and a local run directory can still be served, which the owner keeps since it costs little and is convenient;
- a finished campaign can be moved between states, and compared with an older one through the server's site;
- a campaign can be declared as validating a state of the project's history and join a timeline of campaigns, or stay a side campaign, run on a partial branch, that can be deleted.

The last two items are examples of what the architecture allows, not decided. The server becomes the main place to view results, gathering reporting, display, archiving, and the manual approval of results by maintainers (`goal@human-approval`).

Prior art the owner named as working the same way: conbench, Argos and Visual Regression Tracker. On the owner's report from an earlier survey of similar tools, as far as the owner knows, most appear shaped for images or for performance, and none offers the flexibility on kinds of results the owner wants; not established by a survey of this project. The earlier tool and its split spec are located in `issue@ventus@vnv-pipeline-inventory`.

### Why it matters

`goal@campaign-history` is unmet until this work exists, and no plan document schedules it.

### What would close it

People of a project read, on a shared service, the history of a study across the campaigns they kept, and compare two campaigns.
