---
kind: todo
---
# The tripwires have not been audited against the rules of knowledge-architect 0.11.0

## Summary

Run a pass of the tripwire axis over every tripwire of ventus, since the pin move to knowledge-architect 0.11.0 changed the rules they must meet.

## Details

### What

The changelog of 0.11.0, as `cargo klarch changelog knowledge-architect --from 0.10.0` prints it, holds two Migration entries of `knowledge-architect-agent-skills` that name the section "The tripwire axis" of `skill@knowledge-architect-project-audit`:

- a tripwire names no one as the source of an argument or of an approval, and records a fork's choice with whose ranking it was;
- a tripwire's clause on how sessions follow an instruction no longer fires on a slip recurring in separate pieces of work, only on a failure that passed the procedures of its own work and that a later procedure reports; a clause that counts recurring slips is struck.

The audit runs as `skill@knowledge-architect-project-audit@tripwire-axis` says, in a branch of its own started from the main branch once the pin move has merged, per `skill@knowledge-architect-setup@moving-the-pin`.

### Why it matters

Until the audit runs, a tripwire written under the rules of 0.10.0 may fire on slips the new rule excludes, or attribute its ground to the owner, and a later session acts on it as it stands.

### What would close it

The commit of the audit that applies its last outcome closes this entry.
