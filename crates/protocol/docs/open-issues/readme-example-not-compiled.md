---
kind: todo
---
# The example of the crate's README is not compiled by any build or test

## Summary

The Rust example in `path@protocol@README.md`, a backend that implements `Backend` and runs
`serve`, is no doc-test: nothing compiles it, so a change to the crate's public API can leave it
false with every gate passing.

## Details

### What

`path@protocol@src/lib.rs` does not include the README, by `#![doc = include_str!("../README.md")]`
or otherwise, and no test reads the file. `cargo test -p ventus-protocol --doc` runs no test of
it. Slice 3 of the milestone of the backend protocol changed the example by hand, from `roles` to
`role: Role::Project`, and only a reading checked that edit. The adversarial reviewer of that
slice reported it.

### Why it matters

The README is how a backend's author starts using the crate (`design@ventus@protocol-crate`), and
`goal@easy-adaptation` asks that anyone can write a backend. An example that no longer compiles
costs each such author the time to find what changed, and each later change to the public API
needs a reading of the README that no gate asks for.

### What would close it

The example compiled by the gates: the README included as the crate's documentation, so that its
example runs as a doc-test, or an example under `examples/` that the README's text is taken from.
Whichever is chosen, a change to the public API that breaks the example fails `cargo x gates`.
