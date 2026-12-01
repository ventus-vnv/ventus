# Rejected designs

The designs ventus did not keep, and why.

### "adapter" as the name of a program that ventus talks to `##adapter-term`

`live`. On the owner's report, "adapter" is no term that a developer with an average background in
software development understands at a read in this sense, while "backend", the earlier tool's word
for the same programs, is. It would rename the trait `Backend` of the protocol crate, which other
projects' Rust backends implement.

### "adaptation" as the name of a program that ventus talks to `##adaptation-term`

`live`. "adaptation" names the act of adapting ventus to a project, to computing resources or to a
kind of result, not the program that does it; the goals keep the act as the verb "adapt". It would
rename the trait `Backend` of the protocol crate, which other projects' Rust backends implement.

### "plugin" as the name of a program that ventus talks to `##plugin-term`

`live`. "plugin" suggests code loaded inside ventus's process, while a backend is a separate
program that ventus talks to over its protocol. It would rename the trait `Backend` of the protocol
crate, which other projects' Rust backends implement.
