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

### "result", the goals' word, as the design's name for what a project backend declares for checking `##result-term`

`live`. In the goals, a result is any output of a study, and the project declares which results are
checked; a project backend declares a selected set of its outputs for checking, each of a kind and
with a comparator, so "result" in the design would name the outputs that are not checked as well as
those that are. It would rename the message `project/artifacts` and its types, which every project
backend answers.

### The backends named by flags on every invocation of ventus `##backends-as-flags`

`live`. Every invocation inside a project would repeat the argv of each backend, where a manifest
names them once in the project's files and keeps each invocation one short command. It would
change ventus's command line, which every user of a project types.

### The backends named by environment variables `##backends-in-environment`

`live`. The backends would be named in no file of the project, invisible to a reader of it, and lost
from one shell to the next. It would change how every project names its backends to ventus.

### A manifest at one fixed path, the project's root `##manifest-at-fixed-path`

`live`. A manifest written in a scratch directory, a use the owner reported, would not be found. It
would change where every project writes its manifest.

### Layered manifests, merged from several directories `##layered-manifests`

`live`. Every setting would need to be traced to the file it came from, and a merge rule written and
tested, while a small complete manifest serves the scratch directory the owner reported. A need
that a complete manifest does not serve reopens it.
It would change which files an invocation of ventus reads.

### A comparator role of the protocol held by ventus's own backends alone `##builtin-comparator-role`

`live`. A role that no external backend may hold is something the protocol offers a backend of
ventus and not an external one, which `design@ventus@builtin-through-protocol` rules out. It would
add a role and its messages to the protocol.

### A kind's default comparator that calls itself exact `##kind-default-comparator`

`live`. `goal@strict-verdicts` lets a checked result agree with its reference only when they are
identical, unless the project declared a looser comparison for that result; a kind's own notion of
exact would let two artifacts with different bytes agree with no looser comparison declared, on a
claim ventus cannot check. It would change what an artifact declared with no comparator is
checked by, in every project.

### Campaign options that set how ventus's comparators compare `##kind-campaign-options`

`live`. `goal@strict-verdicts` admits a looser comparison only where the project declared it for
that result, and a campaign option set with `-o` is no declaration for an artifact, so such an
option would loosen checks that no artifact declared. It would add options to ventus's command line.

### A plain boolean artifact for the outcome of a project's own check `##boolean-verdict-artifact`

`live`. A bare boolean names neither the check that gave it, nor its version, nor its options,
which `goal@traceable-verdicts` asks every verdict to name. It would change the kind through which
every project reports a check of its own.

### An upload interface to a service documented for any tool `##documented-upload-interface`

`live`. A service usable without the ventus runner is a second product, with a goal of its own, and
its upload format an interface others consume: the session ranked that cost above the cost of no
tool but the runner using the service as documented, which no goal ranks
(`design@ventus@ingest-sources`). It would make the upload format a documented interface of ventus.
