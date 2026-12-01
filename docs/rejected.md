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
names the act of adapting ventus to a project, to computing resources or to a kind of result, not
the program that does it, and the goals keep the act as the verb "adapt". It would rename the trait `Backend` of the protocol crate, which
other projects' Rust backends implement.

### "plugin" as the name of a program that ventus talks to `##plugin-term`

`live`. "plugin" suggests code loaded inside ventus's process, while a backend is a separate
program that ventus talks to over its protocol. It would rename the trait `Backend` of the protocol
crate, which other projects' Rust backends implement.
