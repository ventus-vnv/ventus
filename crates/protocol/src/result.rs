//! How ventus reads a backend's result: decoded into its type, and refused where it, or an object it
//! holds, holds a member its type does not read.
//!
//! The rule, its exceptions and its argument are `design@protocol@result-members-refused`. A type's
//! own `Deserialize` ignores such a member, as serde does by default, so that the params of a
//! request, which a backend decodes with the same types, keep being read as if it were absent
//! (`design@protocol@unknown-members-not-judged`).

use std::fmt::{self, Write as _};

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};

/// Why [`decode_result`] refused a result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultError {
    /// The result does not decode into its type; the string says why.
    Invalid(String),
    /// The result, or an object it holds, holds a member its type does not read: one the type
    /// does not declare, or one of an alternative the type did not take, such as `signal` beside
    /// `exit_code`. The string is the member's path, such as `studies[1].skip_reson`.
    Undeclared(String),
}

impl fmt::Display for ResultError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResultError::Invalid(why) => write!(f, "{why}"),
            ResultError::Undeclared(path) => {
                write!(f, "the member `{path}` is not read by the result's type")
            }
        }
    }
}

impl std::error::Error for ResultError {}

/// Decodes a result into its type `T`, and refuses it where it, or any object it holds, holds a
/// member that `T` does not read.
///
/// The keys of the open dictionaries are names, not members: a task's env and resources, an
/// executor's capacities, the `resolved` of provenance, a comparator's options, and a handle,
/// which is any JSON value, may hold any key. A declared member written with the value its type
/// writes as absent, `"detail": null` or `"reference": false` for instance, is no undeclared
/// member. A member is refused that the type reads in no way, such as `signal` beside `exit_code`
/// in an `ended` state, or `reason` beside `path` in a produced artifact: the type takes one of
/// the two alternatives and drops the other's member.
///
/// `T`'s `PartialEq` must tell apart two values that differ in any member `T` reads: a member
/// absent from what `T` writes back is counted as read only where replacing its value makes the
/// input fail to decode, or decode to a value that `PartialEq` finds different. A member whose type
/// decodes an object, and that `PartialEq` ignores, is therefore refused where it is written with
/// the value its type writes as absent.
/// The time it takes grows with the square of the number of such members written with their absent
/// value (`issue@protocol@decode-result-quadratic`).
///
/// # Errors
///
/// [`ResultError::Invalid`] where `value` does not decode into `T`; [`ResultError::Undeclared`]
/// where it decodes but holds a member `T` does not read, naming the first such member's path in
/// the order the members of an object are walked: the order of `serde_json::Map`, sorted by key,
/// or the input's order where a crate of the build enables serde_json's feature
/// `preserve_order`.
pub fn decode_result<T>(value: Value) -> Result<T, ResultError>
where
    T: DeserializeOwned + Serialize + PartialEq,
{
    let decoded: T = serde_json::from_value(value.clone())
        .map_err(|error| ResultError::Invalid(error.to_string()))?;
    let written =
        serde_json::to_value(&decoded).map_err(|error| ResultError::Invalid(error.to_string()))?;
    let mut path = Vec::new();
    match first_dropped(&value, &written, &decoded, &value, &mut path) {
        Some(path) => Err(ResultError::Undeclared(path)),
        None => Ok(decoded),
    }
}

/// One step of a path into a JSON value.
#[derive(Debug, Clone)]
enum Step {
    Member(String),
    Index(usize),
}

/// Walks `input` and `written`, the decoded value written back, together, and returns the path of
/// the first member of `input` that `T` does not read.
// Every member `T` reads is written back, or, where its value is the one its type writes as absent,
// is not; a member present in `input` and absent from `written` is therefore either such a declared
// member or one `T` does not read. So the types need no rule of their own: a type read both as a
// result and as params, as the task description is, keeps ignoring such a member as params
// (`design@protocol@unknown-members-not-judged`). The probe tells the two apart: the member's value
// is replaced by an object holding one key no type of the protocol declares, and the whole input
// decoded again. A member `T` reads then fails to decode or decodes to another value, while one it
// does not read leaves the decoded value unchanged. Each probe decodes the whole input again
// (`issue@protocol@decode-result-quadratic`).
fn first_dropped<T>(
    input: &Value,
    written: &Value,
    decoded: &T,
    root: &Value,
    path: &mut Vec<Step>,
) -> Option<String>
where
    T: DeserializeOwned + PartialEq,
{
    match (input, written) {
        (Value::Object(input), Value::Object(written)) => {
            for (key, value) in input {
                path.push(Step::Member(key.clone()));
                let found = match written.get(key) {
                    Some(written) => first_dropped(value, written, decoded, root, path),
                    None if is_read(root, path, decoded) => None,
                    None => Some(display(path)),
                };
                path.pop();
                if found.is_some() {
                    return found;
                }
            }
            None
        }
        (Value::Array(input), Value::Array(written)) => {
            for (index, (value, written)) in input.iter().zip(written).enumerate() {
                path.push(Step::Index(index));
                let found = first_dropped(value, written, decoded, root, path);
                path.pop();
                if found.is_some() {
                    return found;
                }
            }
            None
        }
        _ => None,
    }
}

/// Whether the member at `path` of `root` is read by `T`: replacing its value by the probe makes
/// `root` fail to decode, or decode to another value than `decoded`.
fn is_read<T>(root: &Value, path: &[Step], decoded: &T) -> bool
where
    T: DeserializeOwned + PartialEq,
{
    let mut probed = root.clone();
    let mut slot = &mut probed;
    for step in path {
        slot = match (step, slot) {
            (Step::Member(key), Value::Object(object)) => object
                .get_mut(key)
                .expect("the path was walked in this value"),
            (Step::Index(index), Value::Array(array)) => array
                .get_mut(*index)
                .expect("the path was walked in this value"),
            _ => unreachable!("the path was walked in this value"),
        };
    }
    *slot = json!({ "ventus probe of an undeclared member": true });
    serde_json::from_value::<T>(probed).map_or(true, |probed| probed != *decoded)
}

/// A path written as `studies[1].skip_reason`.
fn display(path: &[Step]) -> String {
    let mut text = String::new();
    for step in path {
        match step {
            Step::Member(key) => {
                if !text.is_empty() {
                    text.push('.');
                }
                text.push_str(key);
            }
            Step::Index(index) => {
                let _ = write!(text, "[{index}]");
            }
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::executor::{StartResult, StatesResult, TaskEnd, TaskState};
    use crate::initialize::{Capabilities, InitializeResult};
    use crate::project::{ArtifactsResult, ProvenanceResult, StudiesResult, TasksResult};

    // An undeclared member at depth, inside an element of a list, is refused, naming its path.
    #[test]
    fn undeclared_member_at_depth_is_refused_with_its_path() {
        let result = json!({"studies": [
            {"id": "a", "labels": []},
            {"id": "b", "labels": [], "skip_reson": "not built"},
        ]});
        assert_eq!(
            decode_result::<StudiesResult>(result),
            Err(ResultError::Undeclared("studies[1].skip_reson".to_owned()))
        );
    }

    // A member at the top of the result is named by its name alone.
    #[test]
    fn undeclared_member_at_the_top_is_named_alone() {
        let result = json!({"name": "b", "version": "0", "role": "project", "roles": ["project"],
            "capabilities": {}, "options": []});
        assert_eq!(
            decode_result::<InitializeResult>(result),
            Err(ResultError::Undeclared("roles".to_owned()))
        );
    }

    // An `ended` state holding both `exit_code` and `signal` is refused: the type takes one and
    // drops the other.
    #[test]
    fn ended_state_with_both_exit_code_and_signal_is_refused() {
        let result = json!({"states": [{"state": "ended", "exit_code": 0, "signal": 9}]});
        assert_eq!(
            decode_result::<StatesResult>(result),
            Err(ResultError::Undeclared("states[0].signal".to_owned()))
        );
        let one = json!({"states": [{"state": "ended", "signal": 9}]});
        assert_eq!(
            decode_result::<StatesResult>(one),
            Ok(StatesResult {
                states: vec![TaskState::Ended {
                    end: TaskEnd::Signalled { signal: 9 },
                    detail: None
                }]
            })
        );
    }

    // The open dictionaries accept any key: a task's env and resources, the capacities of an
    // executor, the `resolved` of provenance, a comparator's options and a handle.
    #[test]
    fn open_dictionaries_accept_any_key() {
        let task = json!({"argv": ["x"], "env": {"ANY_NAME": "1"}, "working_dir": ".",
            "stdout": "o", "stderr": "e", "resources": {"cores": 1, "gpus": 2, "licences": 1}});
        decode_result::<TasksResult>(
            json!({"tasks": [{"id": "t", "depends_on": [], "description": task}]}),
        )
        .expect("resources hold any name");
        decode_result::<InitializeResult>(json!({"name": "e", "version": "0", "role": "executor",
            "capabilities": {}, "options": [], "executor": {"capacities": {
                "cores": {"amount": 4, "oversubscribable": true},
                "any-name": {"amount": 1, "oversubscribable": false}},
            "polling_interval_s": 1.0}}))
        .expect("capacities hold any name");
        decode_result::<ProvenanceResult>(
            json!({"project_version": "v", "resolved": {"any.name": "x"}}),
        )
        .expect("resolved holds any name");
        decode_result::<ArtifactsResult>(json!({"artifacts": [{"name": "a", "kind": "k",
            "optional": false, "comparator": {"name": "c", "options": {"any": {"nested": 1}}},
            "status": "produced", "path": "p", "warnings": []}], "attachments": []}))
        .expect("a comparator's options hold any name");
        decode_result::<StartResult>(json!({"handle": {"any": {"nested": [1, {"key": 2}]}}}))
            .expect("a handle is any JSON value");
    }

    // A declared member written with the value its type writes as absent is no undeclared
    // member.
    #[test]
    fn declared_member_with_its_absent_value_is_accepted() {
        let result = json!({"name": "b", "version": "0", "role": "project",
            "capabilities": {"reference": false}, "options": [], "executor": null});
        assert_eq!(
            decode_result::<InitializeResult>(result).map(|r| r.capabilities),
            Ok(Capabilities { reference: false })
        );
        let states = json!({"states": [{"state": "running", "detail": null}]});
        decode_result::<StatesResult>(states).expect("a null detail is absent");
        let studies = json!({"studies": [{"id": "a", "labels": [], "skip_reason": null}]});
        decode_result::<StudiesResult>(studies).expect("a null skip_reason is absent");
    }

    // A type local to these tests, whose member `names` is written as absent when it is empty and
    // decodes from any object, as an open dictionary does.
    #[derive(Debug, PartialEq, Serialize, serde::Deserialize)]
    struct WithNames {
        id: String,
        #[serde(default, skip_serializing_if = "serde_json::Map::is_empty")]
        names: serde_json::Map<String, Value>,
    }

    // A declared member that decodes from the probe, written with the value its type writes as
    // absent, is read: the probe decodes to another value, and the member is accepted.
    #[test]
    fn declared_member_that_decodes_the_probe_is_accepted() {
        assert_eq!(
            decode_result::<WithNames>(json!({"id": "a", "names": {}})),
            Ok(WithNames {
                id: "a".to_owned(),
                names: serde_json::Map::new()
            })
        );
        assert_eq!(
            decode_result::<WithNames>(json!({"id": "a", "nmes": {}})),
            Err(ResultError::Undeclared("nmes".to_owned()))
        );
    }

    // A result that does not decode is invalid, not undeclared.
    #[test]
    fn result_that_does_not_decode_is_invalid() {
        assert!(matches!(
            decode_result::<StudiesResult>(json!({"studies": [{"id": 1}]})),
            Err(ResultError::Invalid(_))
        ));
    }
}
