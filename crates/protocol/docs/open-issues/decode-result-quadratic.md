---
kind: defect
---
# `decode_result` takes a time that grows with the square of the members written with their absent value

## Summary

`decode_result` decodes the whole result again once for each member the decoded value does not
write back. A result whose list repeats such a member in every element, `"skip_reason": null` in
each study for instance, takes a time quadratic in the length of the list: 27.4 s for 16000 studies,
4.6 ms for the same list without the member, in a release build.

## Details

### What

The function `decode_result` of `path@protocol@src/result.rs` decodes a result into its type,
writes the decoded value back, and walks the two together in `first_dropped`. For each member of the
input absent from what is written back, `is_read` clones the whole input, replaces the member's
value by a probe object, and decodes the whole input again. A declared member written with the
value its type writes as absent, such as `"skip_reason": null` of a `Study` or `"detail": null` of a
task's state, is such a member: a list of n elements that each hold one costs n decodings of an
input of size proportional to n.

Measured on telmon, 32 cores, in a release build, decoding a `StudiesResult` whose n studies are
each `{"id": "s<i>", "labels": []}`, with and without `"skip_reason": null`:

| n | without the member | with `"skip_reason": null` |
| --- | --- | --- |
| 1000 | 0.29 ms | 109 ms |
| 4000 | 1.2 ms | 1.67 s |
| 16000 | 4.6 ms | 27.4 s |

Each fourfold growth of n multiplies the time with the member by 15 to 17, and the time without it by
about 4. To take it again, write this program as `path@elsewhere@crates/protocol/examples/decode_result_timing.rs`
and run `cargo run --release -p ventus-protocol --example decode_result_timing`:

```rust
use std::time::Instant;
use serde_json::{json, Value};
use ventus_protocol::project::StudiesResult;
use ventus_protocol::result::decode_result;

fn studies(n: usize, with_null: bool) -> Value {
    let studies: Vec<Value> = (0..n)
        .map(|i| {
            if with_null {
                json!({"id": format!("s{i}"), "labels": [], "skip_reason": null})
            } else {
                json!({"id": format!("s{i}"), "labels": []})
            }
        })
        .collect();
    json!({ "studies": studies })
}

fn main() {
    for n in [1000usize, 4000, 16000] {
        for with_null in [false, true] {
            let value = studies(n, with_null);
            let start = Instant::now();
            decode_result::<StudiesResult>(value).expect("decodes");
            println!("{n} studies, skip_reason null: {with_null}: {:?}", start.elapsed());
        }
    }
}
```

Ruled out: the cost is not the walk itself, since the same list without the member, walked the same
way, takes 4.6 ms for 16000 studies. A cache of the probe's verdict per path with the indices
erased, so that `studies[*].skip_reason` is probed once, is not sound as it stands: the elements of
one list may take different alternatives of an enum, as the states of `executor/status` do, and a
member read in one alternative is not read in another.

### Why it matters

`design@protocol@result-members-refused` has ventus read every result with `decode_result`. Today
only the reply to `initialize` is read with it, which holds no long list. The items that build the
behaviour of the role messages will read with it the result of `project/studies`, `project/tasks`,
`project/artifacts`, `executor/status` and `executor/wait`, whose lists grow with the project and the
campaign; a backend that writes its absent members as null, as a Python backend that serialises `None`
does, then makes ventus spend seconds to minutes reading one answer, inside the time ventus waits for it.

### What would close it

`decode_result` taking a time linear in the size of the result where its lists repeat a member
written with its absent value: the program above, run for 16000 studies, reading the list with
`"skip_reason": null` within ten times the time of the list without it, with a test that keeps
refusing an undeclared member in each alternative of an enum inside a list. Or a decision, under
`skill@knowledge-architect-design`, that changes how `design@protocol@result-members-refused` is
read by the crate.
