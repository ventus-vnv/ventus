# Rejected designs

The designs ventus did not keep, and why.

### "adapter" as the name of a program that ventus talks to `##adapter-term`

`live`. The owner judged that "adapter" is no general term for these programs, on the owner's
report of never meeting it in that sense, and chose "backend", the earlier tool's word for the same
programs, for every text of ventus. It would rename the trait `Backend` of the protocol crate,
which other projects' Rust backends implement.

### "adaptation" as the name of a program that ventus talks to `##adaptation-term`

`live`. On the owner's word, "backend" is kept for every text of ventus, where "adaptation" was the
session's word since the drafting of the goals, and "adapter" its recommendation. "adaptation" also
names the act of adapting ventus to a project or to computing resources, not
the program that does it, and the goals keep the act as the verb "adapt". It would rename the trait `Backend` of the protocol crate, which
other projects' Rust backends implement.

### "plugin" as the name of a program that ventus talks to `##plugin-term`

`live`. "plugin" suggests code loaded inside ventus's process, while a backend is a separate
program that ventus talks to over its protocol. It would rename the trait `Backend` of the protocol
crate, which other projects' Rust backends implement.

### A comparator role of the protocol, through which a project brings comparators of its own kinds `##comparator-role`

`live`. A comparator that only a project holds cannot compare two campaigns kept by a service, so
`goal@campaign-history`, which asks ventus to compare any two kept campaigns, would hold for some
artifacts and not for others. It would add a role and its messages to the protocol.

### Comparators a project runs only in its local campaigns, their results kept and shown by a service `##client-side-comparators`

`live`. A pair of kept campaigns that no local run compared could never be compared, which fails
`goal@campaign-history`, since it asks ventus to compare any two kept campaigns. It would keep the
comparator role in the protocol, and change what a campaign sends a service and what a service can
compare.
