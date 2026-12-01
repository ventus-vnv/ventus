---
kind: todo
---
# The design record has not been audited against the rules of knowledge-architect 0.11.0

## Summary

Run a pass of the design-record axis over every design head and `rejected` entry of ventus, since the pin move to knowledge-architect 0.11.0 changed the rules they must meet.

## Details

### What

The changelog of 0.11.0, as `cargo klarch changelog knowledge-architect --from 0.10.0` prints it, holds three Migration entries of `knowledge-architect-agent-skills` that name the section "The design-record axis" of `skill@knowledge-architect-project-audit`:

- the head that argues a Component's existence, in the root's design home, reasons over each default criterion of `skill@knowledge-architect-component-creation` and over the signals against a split;
- a head and a `rejected` entry name no one as the source of an argument or of an approval, and record a fork's choice with whose ranking it was;
- a head's title and slug must not mislead, a rule that replaces the earlier tests on a title's scope.

Each rule is in `skill@knowledge-architect-decision-recording@head-shape`. The audit runs as `skill@knowledge-architect-project-audit@design-record-axis` says, in a branch of its own started from the main branch once the pin move has merged, per `skill@knowledge-architect-setup@moving-the-pin`.

### Why it matters

Until the audit runs, heads written under the rules of 0.10.0 may attribute arguments to the owner, carry titles the new rule judges misleading, or argue a Component's existence without the criteria. A later session reads them as conformant and builds on them.

### What would close it

The commit of the audit that applies its last outcome closes this entry.
