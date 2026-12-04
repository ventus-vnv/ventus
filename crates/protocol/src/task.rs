//! The description of a task: what a project backend returns for ventus to run, and what an
//! executor backend receives to run it.
//!
//! A task is the one unit of work that can take time: a study's preparation, its runs, and any work
//! a project would otherwise do inside its backend (`design@protocol@heavy-work-as-tasks`),
//! so that the scheduler places it and a stop reaches it.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What a task runs, where, with which files and which resources.
///
/// Every path is relative to the run's directory, which every host where a task runs sees at the
/// same place, so that the task's files land in the run's record.
// The description and its relative paths: `design@protocol@task-description`; its processes and
// the command that launches them: `design@protocol@parallel-launch`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct TaskDescription {
    /// The command, the program first, then its arguments. The project's command launches its own
    /// processes: a task of several processes starts them itself, `mpirun` for instance.
    pub argv: Vec<String>,
    /// The environment variables the task adds to the executor's environment, by name. A task
    /// unsets none: a task that needs a clean environment wraps its command, in `env -i` for
    /// instance.
    // A member that unsets variables was not kept: `rejected@protocol@env-unset`.
    pub env: BTreeMap<String, String>,
    /// The directory the task runs in, relative to the run's directory.
    pub working_dir: String,
    /// The file the task's standard output is written to, relative to the run's directory.
    pub stdout: String,
    /// The file the task's standard error is written to, relative to the run's directory.
    pub stderr: String,
    /// The longest time the task may run, in seconds, counted from its start, not from its wait in
    /// a queue. Absent when the task asks for none; what an executor applies then is not yet
    /// specified. It must be finite: serde_json writes a value that is not as null, which this
    /// type reads as absent, and nothing in this crate checks it.
    // A duration is a number of seconds (`design@protocol@durations-in-seconds`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        description = "The longest time the task may run, in seconds, counted from its start, not from its wait in a queue. Absent when the task asks for none; what an executor applies then is not yet specified."
    )]
    pub walltime_s: Option<f64>,
    /// The resources the task needs.
    pub resources: Resources,
}

/// The resources a task needs: a dictionary of amounts, each a non-negative integer.
///
/// `cores` is required, `processes` is 1 where absent, and any other name is a resource that an
/// executor declares among its capacities under the same name, a number of GPUs for instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Resources {
    /// The cores each process of the task uses.
    pub cores: u64,
    /// The processes the task starts, its ranks, each using `cores` cores.
    #[serde(default = "one")]
    pub processes: u64,
    /// Any other resource, by the name an executor declares it under, and its amount.
    #[serde(flatten)]
    pub other: BTreeMap<String, u64>,
}

fn one() -> u64 {
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    // `processes` is 1 where absent, and any other member is a resource of its own.
    #[test]
    fn resources_default_processes_and_keep_other_names() {
        let read: Resources =
            serde_json::from_str(r#"{"cores":2,"gpus":1}"#).expect("the resources decode");
        assert_eq!(
            read,
            Resources {
                cores: 2,
                processes: 1,
                other: [("gpus".to_owned(), 1)].into_iter().collect(),
            }
        );
    }
}
