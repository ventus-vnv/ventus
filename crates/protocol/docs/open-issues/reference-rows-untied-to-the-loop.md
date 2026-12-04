---
kind: todo
---
# No test ties the table of answers the reference writes to the order the serving loop judges a line in

## Summary

The order of the reference's table of answers has two homes, `rows()` and the serving loop, and no
test compares them.

## Details

### What

`rows()` in `path@protocol@src/reference.rs` writes by hand the 15 rows of
`design@protocol@error-codes`, in the order the serving loop of `path@protocol@src/serve.rs`
judges a line. The tests of `path@protocol@tests/serve.rs` check each row's answer, one row at a
time, and the test of the committed reference checks that `protocol.md` is what `rows()` writes. No
test checks that the order `rows()` writes is the order the loop applies: a change of the loop's
order, such as the one slice 4 made between the version and the params of `initialize`, leaves
`path@protocol@reference/protocol.md` false while every test passes.

### Why it matters

A backend's author reads `protocol.md` as true of the protocol (`design@protocol@protocol-source`).
A row in the wrong order tells the author to answer a line with the code of a row the loop never
reaches for that line.

### What would close it

A test that, for each row, sends the serving loop a line meeting that row's condition and the
conditions of every later row, and checks the answer is the row's own: the earliest matching row
wins. Or one table, read both by the loop's tests and by `rows()`, so the order has one home.
Source: the code-shape review before the merge of slice 4 of the milestone of the backend protocol.
