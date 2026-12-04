//! The messages of the role `executor`: what an executor backend declares in its reply to
//! `initialize`, and the requests that start, read, end and wait for tasks
//! (`design@protocol@executor-declaration`, `design@protocol@task-states`,
//! `design@protocol@batched-handle-calls`, `design@protocol@kill-is-a-request`,
//! `design@protocol@executor-wait`).
//!
//! These are types only: what ventus does with each answer is built by later items.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::task::TaskDescription;

/// The method that starts a task.
pub const START: &str = "executor/start";
/// The method that reads the states of tasks.
pub const STATUS: &str = "executor/status";
/// The method that asks tasks to end.
pub const KILL: &str = "executor/kill";
/// The method that waits for a change of state of any of the tasks.
pub const WAIT: &str = "executor/wait";

/// What an executor backend declares in its reply to `initialize`, as its member `executor`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ExecutorDeclaration {
    /// The capacity of each resource, by the name a task's resources use, `cores` among them.
    pub capacities: BTreeMap<String, Capacity>,
    /// How long ventus waits between two reads of its tasks' states, in seconds: 1 suits a local
    /// executor, 30 a cluster's scheduler. It must be finite: serde_json writes a value that is
    /// not as null, which this type does not read, and nothing in this crate checks it.
    #[schemars(
        description = "How long ventus waits between two reads of its tasks' states, in seconds: 1 suits a local executor, 30 a cluster's scheduler."
    )]
    pub polling_interval_s: f64,
}

/// The capacity of one resource.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Capacity {
    /// How much of the resource the executor has.
    pub amount: u64,
    /// Whether tasks may together ask more of the resource than `amount`: true for cores that a
    /// scheduler shares, false for memory.
    pub oversubscribable: bool,
}

/// The params of `executor/start`: the task, and the run it belongs to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct StartParams {
    /// The absolute path of the run's directory, which every path of the task is relative to.
    pub run: String,
    /// The task to start.
    pub task: TaskDescription,
}

/// The result of `executor/start`.
// The handle and who reads it: `design@protocol@handle-read-by-any-process`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct StartResult {
    /// The task's handle: any JSON value, which ventus stores and passes back unchanged. Any
    /// process of the executor backend, started later, reads the task's state from it, its exit
    /// status included, with no memory of the process that started it.
    pub handle: Value,
}

/// The params of `executor/status` and `executor/kill`: the handles of the tasks, as
/// `executor/start` returned them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct HandlesParams {
    /// The handles, in any order, each as `executor/start` returned it.
    pub handles: Vec<Value>,
}

/// The params of `executor/wait`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct WaitParams {
    /// The handles of the tasks waited for.
    pub handles: Vec<Value>,
    /// The longest time to wait, in seconds, before answering with the states as they are. It
    /// must be finite: serde_json writes a value that is not as null, which this type does not
    /// read, and nothing in this crate checks it.
    // A duration is a number of seconds (`design@protocol@durations-in-seconds`).
    #[schemars(
        description = "The longest time to wait, in seconds, before answering with the states as they are."
    )]
    pub timeout_s: f64,
}

/// The result of `executor/status` and `executor/wait`: one state per handle, in the order of the
/// handles of the request.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct StatesResult {
    /// The state of each task, in the order of the request's handles.
    pub states: Vec<TaskState>,
}

/// The result of `executor/kill`: an empty object. A kill is a request, and a task ends later:
/// ventus reads its state until it is final.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct KillResult {}

/// The state of a task, an object whose member `state` names it: `queued`, `running`, `ended`,
/// `timed-out` or `undetermined`. Each may carry a member `detail`, a free sub-state in the
/// executor's words, such as a scheduler's own state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum TaskState {
    /// Waiting to start, in the executor or its scheduler's queue.
    Queued {
        /// A free sub-state.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
    },
    /// Running.
    Running {
        /// A free sub-state.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
    },
    /// Ended, by its own exit or by a signal: the object then holds exactly one of `exit_code` and
    /// `signal`. This type's own `Deserialize` reads an object holding both as an exit, and drops
    /// `signal`; [`crate::decode_result`], which ventus reads a result with, refuses it.
    // A copy of `design@protocol@result-members-refused` for a backend's author.
    #[schemars(
        description = "Ended, by its own exit or by a signal: the object then holds exactly one of `exit_code` and `signal`; ventus refuses one that holds both."
    )]
    Ended {
        /// How the task ended.
        #[serde(flatten)]
        end: TaskEnd,
        /// A free sub-state.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
    },
    /// Ended by the executor at the end of its walltime.
    TimedOut {
        /// A free sub-state.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
    },
    /// The executor cannot tell: a task it lost track of. ventus never counts such a task as
    /// passed.
    Undetermined {
        /// A free sub-state, saying why.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
    },
}

/// How an ended task ended: the member `exit_code` or the member `signal`.
// schemars writes an untagged enum as an `anyOf`, which a value matching both alternatives
// satisfies; exactly one holds, and `crate::decode_result` refuses an object holding both
// (`design@protocol@result-members-refused`), so the schema states it as a `oneOf`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
#[schemars(transform = exactly_one_alternative)]
pub enum TaskEnd {
    /// The task exited.
    Exited {
        /// Its exit code.
        exit_code: i32,
    },
    /// The task was ended by a signal.
    Signalled {
        /// The signal's number.
        signal: i32,
    },
}

/// Turns the `anyOf` of a schema into a `oneOf`, for an enum whose alternatives exclude each other.
fn exactly_one_alternative(schema: &mut schemars::Schema) {
    if let Some(alternatives) = schema.remove("anyOf") {
        schema.insert("oneOf".to_owned(), alternatives);
    }
}
